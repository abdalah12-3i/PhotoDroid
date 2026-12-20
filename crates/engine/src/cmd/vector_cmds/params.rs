use super::{
    Color, Fill, FillRule, GradientStyle, Knot, LayerId, LineCap, LineJoin, LiveShape, Path, PathOp, Point, Result, Session, ShapeStroke, StrokeAlign, Subpath,
    Value, bad, json,
};

pub(crate) fn layer_id(s: &Session, p: &Value) -> Result<LayerId> {
    crate::commands::layer_param(s, p)
}

pub(super) fn f64p(p: &Value, k: &str) -> Option<f64> {
    p.get(k).and_then(Value::as_f64)
}

pub(crate) fn pt(v: &Value) -> Option<Point> {
    let (x, y) = match v {
        Value::Array(a) if a.len() == 2 => (a[0].as_f64()?, a[1].as_f64()?),
        Value::Object(_) => (v.get("x")?.as_f64()?, v.get("y")?.as_f64()?),
        _ => return None,
    };
    (x.is_finite() && y.is_finite() && x.abs() <= 1_000_000.0 && y.abs() <= 1_000_000.0).then(|| Point::new(x, y))
}

pub(crate) fn nums<const N: usize>(p: &Value, k: &str) -> Option<[f64; N]> {
    let a = p.get(k)?.as_array()?;
    if a.len() < N {
        return None;
    }
    let mut out = [0.0; N];
    for (o, v) in out.iter_mut().zip(a) {
        *o = v.as_f64()?;
    }
    Some(out)
}

/// `[tl, tr, br, bl]` from an array or a single number.
pub(super) fn radii(p: &Value) -> Option<[f64; 4]> {
    match p.get("radii").or_else(|| p.get("radius"))? {
        Value::Number(n) => n.as_f64().map(|r| [r; 4]),
        _ => nums::<4>(p, "radii"),
    }
}

pub(crate) fn color(v: &Value) -> Option<Color> {
    match v {
        Value::Array(a) if (3..=4).contains(&a.len()) && a.iter().all(|x| x.as_f64().is_some_and(|n| n.is_finite() && (0.0..=1.0).contains(&n))) => {
            let c: Vec<f32> = a.iter().map(|x| x.as_f64().unwrap_or(0.0) as f32).collect();
            Some(Color::rgba(c[0], c[1], c[2], c.get(3).copied().unwrap_or(1.0)))
        }
        Value::String(s) => {
            let s = s.trim_start_matches('#');
            let h = |i: usize| s.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).map(|v| f32::from(v) / 255.0);
            match s.len() {
                6 => Some(Color::rgb(h(0)?, h(2)?, h(4)?)),
                8 => Some(Color::rgba(h(0)?, h(2)?, h(4)?, h(6)?)),
                _ => None,
            }
        }
        // A stored `Color` (mode + components), so a CMYK or Lab gradient stop survives a
        // read-modify-write through the shape swatches.
        Value::Object(_) => serde_json::from_value::<Color>(v.clone())
            .ok()
            .filter(|c| c.c.iter().all(|x| x.is_finite()) && c.alpha.is_finite() && (0.0..=1.0).contains(&c.alpha)),
        _ => None,
    }
}

fn hex(c: &Color) -> String {
    let [r, g, b] = c.to_rgb();
    let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    if c.alpha < 1.0 { format!("#{:02x}{:02x}{:02x}{:02x}", q(r), q(g), q(b), q(c.alpha)) } else { format!("#{:02x}{:02x}{:02x}", q(r), q(g), q(b)) }
}

pub(crate) fn op_from(s: &str) -> Option<PathOp> {
    Some(match s.to_ascii_lowercase().as_str() {
        "combine" | "add" | "union" => PathOp::Combine,
        "subtract" | "minus" => PathOp::Subtract,
        "intersect" => PathOp::Intersect,
        "exclude" | "xor" => PathOp::Exclude,
        "join" => PathOp::Join,
        _ => return None,
    })
}

fn op_name(op: PathOp) -> &'static str {
    match op {
        PathOp::Combine => "combine",
        PathOp::Subtract => "subtract",
        PathOp::Intersect => "intersect",
        PathOp::Exclude => "exclude",
        PathOp::Join => "join",
    }
}

/// Parses a path from the compact JSON form (or the serde form).
pub fn parse_path(v: &Value) -> std::result::Result<Path, String> {
    const MAX_SUBPATHS: usize = 100_000;
    const MAX_KNOTS: usize = 100_000;
    let subs = v.get("subpaths").and_then(Value::as_array).ok_or("path needs `subpaths`")?;
    if subs.len() > MAX_SUBPATHS {
        return Err(format!("path has too many subpaths (max {MAX_SUBPATHS})"));
    }
    let mut out = Vec::with_capacity(subs.len());
    for (i, s) in subs.iter().enumerate() {
        if !s.is_object() {
            return Err(format!("subpath {i} must be an object"));
        }
        let knots_v = s.get("knots").and_then(Value::as_array).ok_or(format!("subpath {i} needs `knots`"))?;
        if knots_v.len() > MAX_KNOTS {
            return Err(format!("subpath {i} has too many knots (max {MAX_KNOTS})"));
        }
        let mut knots = Vec::with_capacity(knots_v.len());
        for (j, k) in knots_v.iter().enumerate() {
            let knot = if k.is_array() {
                if k.as_array().is_some_and(|a| a.len() != 2) {
                    return Err(format!("knot {i}.{j}: expected exactly [x, y]"));
                }
                let a = pt(k).ok_or(format!("knot {i}.{j}: expected finite coordinates within ±1000000"))?;
                Knot::corner(a.x, a.y)
            } else if k.is_object() {
                let a = k.get("anchor").and_then(pt).ok_or(format!("knot {i}.{j}: missing or invalid anchor"))?;
                let parse_handle = |keys: &[&str], label: &str| -> std::result::Result<Point, String> {
                    match keys.iter().find_map(|key| k.get(*key)) {
                        None => Ok(a),
                        Some(value) => pt(value).ok_or(format!("knot {i}.{j}: {label} must be finite [x, y] coordinates")),
                    }
                };
                let smooth = match k.get("smooth") {
                    None => false,
                    Some(Value::Bool(value)) => *value,
                    Some(_) => return Err(format!("knot {i}.{j}: `smooth` must be a boolean")),
                };
                Knot {
                    anchor: a,
                    in_ctrl: parse_handle(&["in", "inCtrl", "in_ctrl"], "in handle")?,
                    out_ctrl: parse_handle(&["out", "outCtrl", "out_ctrl"], "out handle")?,
                    smooth,
                }
            } else {
                return Err(format!("knot {i}.{j}: expected [x, y] or a knot object"));
            };
            knots.push(knot);
        }
        let op = match s.get("op") {
            None => PathOp::Combine,
            Some(Value::String(o)) => op_from(o).ok_or(format!("subpath {i}: unknown op `{o}`"))?,
            Some(_) => return Err(format!("subpath {i}: `op` must be a string")),
        };
        let closed = match s.get("closed") {
            None => true,
            Some(Value::Bool(value)) => *value,
            Some(_) => return Err(format!("subpath {i}: `closed` must be a boolean")),
        };
        out.push(Subpath { closed, knots, op });
    }
    let fill_rule_value = v.get("fillRule").or_else(|| v.get("fill_rule"));
    let fill_rule = match fill_rule_value {
        None => FillRule::NonZero,
        Some(Value::String(rule)) => match rule.to_ascii_lowercase().as_str() {
            "evenodd" | "even-odd" | "even_odd" => FillRule::EvenOdd,
            "nonzero" | "non-zero" | "non_zero" => FillRule::NonZero,
            _ => return Err(format!("unknown fillRule `{rule}` (nonzero|evenodd)")),
        },
        Some(_) => return Err("`fillRule` must be a string".into()),
    };
    let inverted = match v.get("inverted") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err("`inverted` must be a boolean".into()),
    };
    Ok(Path { subpaths: out, fill_rule, inverted })
}

/// The compact JSON form of a path.
pub fn path_json(p: &Path) -> Value {
    let a = |q: Point| json!([q.x, q.y]);
    json!({
        "subpaths": p.subpaths.iter().map(|s| json!({
            "closed": s.closed,
            "op": op_name(s.op),
            "knots": s.knots.iter().map(|k| json!({ "anchor": a(k.anchor), "in": a(k.in_ctrl), "out": a(k.out_ctrl), "smooth": k.smooth })).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "fillRule": if p.fill_rule == FillRule::EvenOdd { "evenodd" } else { "nonzero" },
        "inverted": p.inverted,
    })
}

pub(super) fn fill_json(f: &Fill) -> Value {
    match f {
        Fill::Solid(c) => json!(hex(c)),
        Fill::Gradient { stops, angle, scale, style, reverse, opacity_stops, midpoints, offset, dither, align } => json!({ "gradient": {
            "stops": stops.iter().map(|(t, c)| json!([t, hex(c)])).collect::<Vec<_>>(),
            "angle": angle, "scale": scale * 100.0, "style": format!("{style:?}").to_ascii_lowercase(), "reverse": reverse,
            "opacityStops": opacity_stops, "midpoints": midpoints, "offset": [offset.0, offset.1], "dither": dither, "align": align } }),
        Fill::Pattern { name, scale, .. } => json!({ "pattern": name, "scale": scale * 100.0 }),
    }
}

/// The most colour stops, opacity stops or midpoints a gradient fill takes, as the gradient stop
/// edits (`gradient.fill.stop`, `gradient.presets.stop`) cap them.
const MAX_GRADIENT_STOPS: usize = 1024;

/// `"#rrggbb"` / `[r,g,b,a]` / `{"gradient":{"stops":[[t,"#hex"|[r,g,b,a]],…],"angle","scale","style","reverse",
/// "opacityStops":[[t,0..1],…],"midpoints":[0..1,…],"offset":[x,y],"dither","align"}}` / `{"pattern":name,"scale"}`.
/// `null` → `Ok(None)` (no fill).
pub(super) fn parse_fill(v: &Value) -> std::result::Result<Option<Fill>, String> {
    if v.is_null() {
        return Ok(None);
    }
    if let Some(c) = color(v) {
        return Ok(Some(Fill::Solid(c)));
    }
    if let Some(g) = v.get("gradient") {
        if !g.is_object() {
            return Err("gradient must be an object".into());
        }
        let list = |key: &str, what: &str| -> std::result::Result<Option<Vec<Value>>, String> {
            match g.get(key) {
                None | Some(Value::Null) => Ok(None),
                Some(Value::Array(a)) if a.len() <= MAX_GRADIENT_STOPS => Ok(Some(a.clone())),
                Some(Value::Array(_)) => Err(format!("too many {what} (max {MAX_GRADIENT_STOPS})")),
                Some(_) => Err(format!("gradient `{key}` must be an array")),
            }
        };
        let stops = match list("stops", "colour stops")? {
            None => vec![(0.0, Color::BLACK), (1.0, Color::WHITE)],
            Some(a) => {
                if a.len() < 2 {
                    return Err("gradient needs at least two colour stops".into());
                }
                let mut out = Vec::with_capacity(a.len());
                for (i, stop) in a.iter().enumerate() {
                    let pair = stop.as_array().filter(|pair| pair.len() == 2).ok_or(format!("gradient stop {i} must be [position, color]"))?;
                    let at = pair[0].as_f64().filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or(format!("gradient stop {i} position must be 0..1"))?;
                    let c = color(&pair[1]).ok_or(format!("gradient stop {i} has an invalid color"))?;
                    out.push((at as f32, c));
                }
                out
            }
        };
        let style = match g.get("style") {
            None | Some(Value::Null) => GradientStyle::Linear,
            Some(Value::String(name)) => match name.as_str() {
                "linear" => GradientStyle::Linear,
                "radial" => GradientStyle::Radial,
                "angle" => GradientStyle::Angle,
                "reflected" => GradientStyle::Reflected,
                "diamond" => GradientStyle::Diamond,
                _ => return Err(format!("unknown gradient style `{name}`")),
            },
            Some(_) => return Err("gradient `style` must be a string".into()),
        };
        let number = |key: &str, default: f64, min: f64, max: f64| -> std::result::Result<f64, String> {
            match g.get(key) {
                None | Some(Value::Null) => Ok(default),
                Some(value) => {
                    let n = value.as_f64().filter(|n| n.is_finite() && (min..=max).contains(n))
                        .ok_or(format!("gradient `{key}` must be between {min} and {max}"))?;
                    Ok(n)
                }
            }
        };
        let boolean = |key: &str, default: bool| -> std::result::Result<bool, String> {
            match g.get(key) {
                None | Some(Value::Null) => Ok(default),
                Some(Value::Bool(value)) => Ok(*value),
                Some(_) => Err(format!("gradient `{key}` must be a boolean")),
            }
        };
        let angle = number("angle", 90.0, -360_000.0, 360_000.0)? as f32;
        let scale = number("scale", 100.0, 0.1, 10_000.0)? as f32 / 100.0;
        let reverse = boolean("reverse", false)?;
        let mut fill = Fill::gradient(stops, angle, scale, style, reverse);
        if let Fill::Gradient { opacity_stops, midpoints, offset, dither, align, .. } = &mut fill {
            if let Some(a) = list("opacityStops", "opacity stops")? {
                let mut out = Vec::with_capacity(a.len());
                for (i, stop) in a.iter().enumerate() {
                    let pair = stop.as_array().filter(|pair| pair.len() == 2).ok_or(format!("opacity stop {i} must be [position, opacity]"))?;
                    let at = pair[0].as_f64().filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or(format!("opacity stop {i} position must be 0..1"))?;
                    let alpha = pair[1].as_f64().filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or(format!("opacity stop {i} opacity must be 0..1"))?;
                    out.push((at as f32, alpha as f32));
                }
                *opacity_stops = out;
                opacity_stops.sort_by(|a, b| a.0.total_cmp(&b.0));
            }
            if let Some(a) = list("midpoints", "midpoints")? {
                let mut out = Vec::with_capacity(a.len());
                for (i, value) in a.iter().enumerate() {
                    let n = value.as_f64().filter(|n| n.is_finite() && (0.0..=1.0).contains(n)).ok_or(format!("midpoint {i} must be 0..1"))?;
                    out.push(n as f32);
                }
                *midpoints = out;
            }
            if let Some(value) = g.get("offset").filter(|v| !v.is_null()) {
                let pair = value.as_array().filter(|a| a.len() == 2).ok_or("gradient offset must be [x, y]")?;
                let x = pair[0].as_f64().filter(|n| n.is_finite() && n.abs() <= 1000.0).ok_or("gradient offset x must be finite and within ±1000")?;
                let y = pair[1].as_f64().filter(|n| n.is_finite() && n.abs() <= 1000.0).ok_or("gradient offset y must be finite and within ±1000")?;
                *offset = (x as f32, y as f32);
            }
            *dither = boolean("dither", *dither)?;
            *align = boolean("align", *align)?;
        }
        return Ok(Some(fill));
    }
    if let Some(value) = v.get("pattern") {
        let name = value.as_str().filter(|name| !name.trim().is_empty()).ok_or("pattern name must be a non-empty string")?;
        let scale = match v.get("scale") {
            None | Some(Value::Null) => 100.0,
            Some(value) => value.as_f64().filter(|n| n.is_finite() && (0.1..=10_000.0).contains(n)).ok_or("pattern scale must be between 0.1 and 10000 percent")?,
        };
        return Ok(Some(Fill::Pattern {
            name: name.into(),
            scale: scale as f32 / 100.0,
            id: String::new(),
            angle: 0.0,
            link: true,
            phase: (0.0, 0.0),
        }));
    }
    Err(format!("unrecognised fill {v}"))
}

pub(super) fn stroke_json(s: &ShapeStroke) -> Value {
    json!({
        "width": s.width, "fill": fill_json(&s.paint), "opacity": s.opacity * 100.0,
        "align": format!("{:?}", s.align).to_ascii_lowercase(), "cap": format!("{:?}", s.cap).to_ascii_lowercase(),
        "join": format!("{:?}", s.join).to_ascii_lowercase(), "miterLimit": s.miter_limit, "dashes": s.dashes, "dashOffset": s.dash_offset,
    })
}

/// Applies stroke keys onto `base` (`null` → no stroke).
pub fn parse_stroke(v: &Value, base: Option<ShapeStroke>, fg: Color) -> std::result::Result<Option<ShapeStroke>, String> {
    if v.is_null() || v.as_bool() == Some(false) {
        return Ok(None);
    }
    if !v.is_object() {
        return Err("stroke must be an object or null".into());
    }
    for (key, lo, hi) in [("width", 0.0, 1_000_000.0), ("opacity", 0.0, 100.0), ("miterLimit", 1.0, 500.0), ("dashOffset", -1_000_000.0, 1_000_000.0)] {
        if let Some(value) = v.get(key)
            && !value.as_f64().is_some_and(|n| n.is_finite() && (lo..=hi).contains(&n))
        {
            return Err(format!("`{key}` must be a finite number between {lo} and {hi}"));
        }
    }
    for key in ["align", "cap", "join"] {
        if v.get(key).is_some_and(|value| !value.is_string()) {
            return Err(format!("`{key}` must be a string"));
        }
    }
    let mut s = base.unwrap_or(ShapeStroke { paint: Fill::Solid(fg), ..Default::default() });
    if let Some(w) = f64p(v, "width") {
        s.width = w as f32;
    }
    if let Some(c) = v.get("color").or_else(|| v.get("fill")) {
        s.paint = parse_fill(c)?.ok_or("stroke colour cannot be null")?;
    }
    if let Some(o) = f64p(v, "opacity") {
        s.opacity = (o / 100.0) as f32;
    }
    if let Some(a) = v.get("align").and_then(Value::as_str) {
        s.align = match a {
            "inside" => StrokeAlign::Inside,
            "outside" => StrokeAlign::Outside,
            "center" | "centre" => StrokeAlign::Center,
            o => return Err(format!("unknown align `{o}`")),
        };
    }
    if let Some(c) = v.get("cap").and_then(Value::as_str) {
        s.cap = match c {
            "butt" => LineCap::Butt,
            "round" => LineCap::Round,
            "square" => LineCap::Square,
            o => return Err(format!("unknown cap `{o}`")),
        };
    }
    if let Some(j) = v.get("join").and_then(Value::as_str) {
        s.join = match j {
            "miter" => LineJoin::Miter,
            "round" => LineJoin::Round,
            "bevel" => LineJoin::Bevel,
            o => return Err(format!("unknown join `{o}`")),
        };
    }
    if let Some(m) = f64p(v, "miterLimit") {
        s.miter_limit = m as f32;
    }
    if let Some(d) = v.get("dashes") {
        s.dashes = match d {
            Value::Null => Vec::new(),
            Value::Array(a) if a.len() <= 32 => a
                .iter()
                .map(|x| {
                    x.as_f64()
                        .filter(|n| n.is_finite() && (0.0..=10000.0).contains(n))
                        .map(|x| x as f32)
                        .ok_or_else(|| "dash lengths must be finite numbers between 0 and 10000 widths".to_string())
                })
                .collect::<std::result::Result<Vec<_>, _>>()?,
            _ => return Err("`dashes` must be an array (multiples of the width)".into()),
        };
    }
    if let Some(o) = f64p(v, "dashOffset") {
        s.dash_offset = o as f32;
    }
    s.validate()?;
    Ok(Some(s))
}

pub(super) fn live_json(l: &LiveShape) -> Value {
    serde_json::to_value(l).unwrap_or(Value::Null)
}

fn checked_nums<const N: usize>(p: &Value, key: &str, cmd: &str) -> Result<Option<[f64; N]>> {
    let Some(value) = p.get(key).filter(|v| !v.is_null()) else { return Ok(None) };
    let a = value.as_array().filter(|a| a.len() == N).ok_or_else(|| bad(cmd, format!("`{key}` must contain exactly {N} numbers")))?;
    let mut out = [0.0; N];
    for (i, item) in a.iter().enumerate() {
        out[i] = item.as_f64().filter(|n| n.is_finite() && n.abs() <= 1_000_000.0)
            .ok_or_else(|| bad(cmd, format!("`{key}[{i}]` must be finite and within ±1000000")))?;
    }
    Ok(Some(out))
}

fn checked_radii(p: &Value, cmd: &str) -> Result<Option<[f64; 4]>> {
    let Some(value) = p.get("radii").or_else(|| p.get("radius")).filter(|v| !v.is_null()) else { return Ok(None) };
    match value {
        Value::Number(number) => {
            let radius = number.as_f64().filter(|n| n.is_finite() && (0.0..=1_000_000.0).contains(n))
                .ok_or_else(|| bad(cmd, "`radius` must be between 0 and 1000000"))?;
            Ok(Some([radius; 4]))
        }
        Value::Array(values) if values.len() == 4 => {
            let mut out = [0.0; 4];
            for (i, value) in values.iter().enumerate() {
                out[i] = value.as_f64().filter(|n| n.is_finite() && (0.0..=1_000_000.0).contains(n))
                    .ok_or_else(|| bad(cmd, format!("`radii[{i}]` must be between 0 and 1000000")))?;
            }
            Ok(Some(out))
        }
        _ => Err(bad(cmd, "`radii` must be a number or four-number array")),
    }
}

/// Builds a live shape from `kind` + geometry params.
pub(super) fn live_from_params(cmd: &str, kind: &str, p: &Value, prev: Option<&LiveShape>) -> Result<LiveShape> {
    let prev_rect = match prev {
        Some(LiveShape::Rect { rect, .. } | LiveShape::Ellipse { rect } | LiveShape::Polygon { rect, .. }) => Some(*rect),
        _ => None,
    };
    let rect = || checked_nums::<4>(p, "rect", cmd)?.or(prev_rect).ok_or_else(|| bad(cmd, "`rect`: [x, y, w, h] is required"));
    let checked_number = |key: &str, fallback: f64, min: f64, max: f64| -> Result<f64> {
        match p.get(key).filter(|v| !v.is_null()) {
            None => Ok(fallback),
            Some(value) => value.as_f64().filter(|n| n.is_finite() && (min..=max).contains(n))
                .ok_or_else(|| bad(cmd, format!("`{key}` must be between {min} and {max}"))),
        }
    };
    Ok(match kind {
        "rect" | "rectangle" => {
            let previous = match prev { Some(LiveShape::Rect { radii, .. }) => *radii, _ => [0.0; 4] };
            let radii = checked_radii(p, cmd)?.unwrap_or(previous);
            LiveShape::Rect { rect: rect()?, radii }
        }
        "roundedRect" | "roundRect" => {
            let previous = match prev {
                Some(LiveShape::Rect { radii, .. }) if radii.iter().any(|v| *v > 0.0) => *radii,
                _ => [10.0; 4],
            };
            let radii = checked_radii(p, cmd)?.unwrap_or(previous);
            LiveShape::Rect { rect: rect()?, radii }
        }
        "ellipse" => LiveShape::Ellipse { rect: rect()? },
        "polygon" | "star" => {
            let (previous_sides, previous_ratio, previous_corner) = match prev {
                Some(LiveShape::Polygon { sides, star_ratio, corner_radius, .. }) => (*sides, *star_ratio, *corner_radius),
                _ => (5, if kind == "star" { 0.5 } else { 1.0 }, 0.0),
            };
            let corner_radius = checked_number("cornerRadius", previous_corner, 0.0, 1_000_000.0)?;
            let sides_value = checked_number("sides", f64::from(previous_sides), 3.0, 100.0)?;
            let sides = sides_value.round() as u32;
            let default_ratio = if kind == "star" && previous_ratio >= 1.0 { 0.5 } else { previous_ratio };
            let ratio = checked_number("starRatio", if kind == "polygon" && p.get("starRatio").is_none() { 1.0 } else { default_ratio }, 0.01, 1.0)?;
            LiveShape::Polygon { rect: rect()?, sides, star_ratio: ratio, corner_radius }
        }
        "line" => {
            let (previous_from, previous_to, previous_weight) = match prev {
                Some(LiveShape::Line { from, to, weight }) | Some(LiveShape::ArrowLine { from, to, weight, .. }) => (Some(*from), Some(*to), *weight),
                _ => (None, None, 1.0),
            };
            let from = checked_nums::<2>(p, "from", cmd)?.or(previous_from).ok_or_else(|| bad(cmd, "`from`: [x, y] is required"))?;
            let to = checked_nums::<2>(p, "to", cmd)?.or(previous_to).ok_or_else(|| bad(cmd, "`to`: [x, y] is required"))?;
            let weight = checked_number("weight", previous_weight, 0.0, 1_000_000.0)?;
            let arrow_fields = ["arrowStart", "arrowEnd", "arrowWidth", "arrowLength", "arrowConcavity"];
            let is_arrow = matches!(prev, Some(LiveShape::ArrowLine { .. })) || arrow_fields.iter().any(|key| p.get(*key).is_some_and(|v| !v.is_null()));
            if is_arrow {
                let (previous_start, previous_end, previous_width, previous_length, previous_concavity) = match prev {
                    Some(LiveShape::ArrowLine { start, end, width, length, concavity, .. }) => (*start, *end, *width, *length, *concavity),
                    _ => (false, false, 52.0, 50.0, 0.0),
                };
                let dim = |key: &str, fallback: f64, min: f64, max: f64| -> Result<f64> {
                    let provided = p.get(key).filter(|v| !v.is_null());
                    let value = match provided {
                        None => fallback,
                        Some(value) => value.as_f64().filter(|n| n.is_finite() && (min..=max).contains(n))
                            .ok_or_else(|| bad(cmd, format!("`{key}` must be within {min}..={max}")))?,
                    };
                    // Preserve scaled arrowhead dimensions when editing unrelated properties.
                    let preserved_scaled_size = provided.is_none() && matches!(key, "arrowWidth" | "arrowLength") && value.is_finite();
                    if !value.is_finite() || (!preserved_scaled_size && !(min..=max).contains(&value)) {
                        return Err(bad(cmd, format!("`{key}` must be within {min}..={max}")));
                    }
                    Ok(if preserved_scaled_size { value.max(min) } else { value })
                };
                let flag = |key: &str, fallback: bool| -> Result<bool> {
                    match p.get(key).filter(|v| !v.is_null()) {
                        Some(Value::Bool(value)) => Ok(*value),
                        Some(_) => Err(bad(cmd, format!("`{key}` must be a boolean"))),
                        None => Ok(fallback),
                    }
                };
                LiveShape::ArrowLine {
                    from,
                    to,
                    weight,
                    start: flag("arrowStart", previous_start)?,
                    end: flag("arrowEnd", previous_end)?,
                    width: dim("arrowWidth", previous_width, 1.0, 4096.0)?,
                    length: dim("arrowLength", previous_length, 1.0, 4096.0)?,
                    concavity: dim("arrowConcavity", previous_concavity, 0.0, 100.0)?,
                }
            } else {
                LiveShape::Line { from, to, weight }
            }
        }
        other => return Err(bad(cmd, format!("unknown kind `{other}`"))),
    })
}
