//! Window › Clone Source: five clone source slots for Clone Stamp and Healing Brush, each with
//! a sample point, an offset, W/H scale, rotation and flips, plus the overlay options.
//!
//! `paint.cloneStamp` / `paint.healingBrush` read the active slot when the call names no
//! `source`/`offset`, and always take its transform unless the call gives its own
//! (`scale`, `rotation`, `flipH`, `flipV`). The transform maps the destination around the
//! anchor (where the stroke started after the source was set) onto the source around the
//! sample point: a 200 % width paints the source twice as wide, a 30° rotation paints it turned
//! 30° counter-clockwise on screen (Photoshop's sense).

use photocraft_geom::Rect;
use photocraft_paint::retouch::Region;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use super::{always, bad};
use crate::commands::CommandSpec;
use crate::{Result, Session};

pub const SLOTS: usize = 5;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloneSource {
    /// Sample point (document px) set by ⌥-click.
    pub source: Option<[f64; 2]>,
    /// Destination point paired with `source` (first aligned stroke after setting it).
    pub anchor: Option<[f64; 2]>,
    /// Layer the source was set on (informational, like the panel's document/layer line).
    pub layer: Option<u64>,
    /// W and H in percent.
    pub scale: [f64; 2],
    /// Degrees, counter-clockwise.
    pub rotation: f64,
    pub flip_h: bool,
    pub flip_v: bool,
    /// The panel's W/H link (Maintain aspect ratio): setting one of W and H scales the other
    /// by the same factor.
    #[serde(default)]
    pub linked: bool,
}

impl Default for CloneSource {
    fn default() -> Self {
        CloneSource { source: None, anchor: None, layer: None, scale: [100.0, 100.0], rotation: 0.0, flip_h: false, flip_v: false, linked: false }
    }
}

impl CloneSource {
    pub fn is_identity(&self) -> bool {
        (self.scale[0] - 100.0).abs() < 1e-9
            && (self.scale[1] - 100.0).abs() < 1e-9
            && self.rotation.rem_euclid(360.0).abs() < 1e-9
            && !self.flip_h
            && !self.flip_v
    }
    /// The panel's Offset X/Y: source − anchor (once a stroke paired them).
    pub fn offset(&self) -> Option<[f64; 2]> {
        Some([self.source?[0] - self.anchor?[0], self.source?[1] - self.anchor?[1]])
    }
    fn to_json(&self, i: usize) -> Value {
        json!({
            "index": i, "source": self.source, "anchor": self.anchor, "offset": self.offset(), "layer": self.layer,
            "width": self.scale[0], "height": self.scale[1], "linked": self.linked, "rotation": self.rotation, "flipH": self.flip_h, "flipV": self.flip_v,
        })
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloneOverlay {
    pub show: bool,
    /// Percent.
    pub opacity: f32,
    /// Clipped to the brush.
    pub clipped: bool,
    pub auto_hide: bool,
    pub invert: bool,
    /// normal | darken | lighten | difference
    pub blend: String,
}

impl Default for CloneOverlay {
    fn default() -> Self {
        CloneOverlay { show: true, opacity: 100.0, clipped: true, auto_hide: true, invert: false, blend: "normal".into() }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CloneSources {
    pub slots: [CloneSource; SLOTS],
    pub active: usize,
    pub overlay: CloneOverlay,
}

impl CloneSources {
    pub fn active(&self) -> &CloneSource {
        &self.slots[self.active.min(SLOTS - 1)]
    }
    pub fn active_mut(&mut self) -> &mut CloneSource {
        &mut self.slots[self.active.min(SLOTS - 1)]
    }
}

/// How a clone stroke samples: destination `d` reads the source at
/// `source + m · (d − anchor)` (`m` row-major 2 × 2).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mapping {
    pub source: (f64, f64),
    pub anchor: (f64, f64),
    pub m: [f64; 4],
}

impl Mapping {
    pub fn is_translation(&self) -> bool {
        (self.m[0] - 1.0).abs() < 1e-12 && self.m[1].abs() < 1e-12 && self.m[2].abs() < 1e-12 && (self.m[3] - 1.0).abs() < 1e-12
    }
    /// Integer translation (identity transform).
    pub fn offset(&self) -> (i32, i32) {
        ((self.source.0 - self.anchor.0).round() as i32, (self.source.1 - self.anchor.1).round() as i32)
    }
    pub fn map(&self, x: f64, y: f64) -> (f64, f64) {
        let (dx, dy) = (x - self.anchor.0, y - self.anchor.1);
        (self.source.0 + self.m[0] * dx + self.m[1] * dy, self.source.1 + self.m[2] * dx + self.m[3] * dy)
    }
    /// Source pixels needed to resample `dst` (with a one-pixel apron for bilinear).
    pub fn source_rect(&self, dst: Rect) -> Rect {
        let pts = [(dst.x0, dst.y0), (dst.x1, dst.y0), (dst.x0, dst.y1), (dst.x1, dst.y1)].map(|(x, y)| self.map(x as f64, y as f64));
        let (mut x0, mut y0, mut x1, mut y1) = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
        for (x, y) in pts {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        // Input-derived coordinates can be arbitrarily large (issue #716): clamp to the
        // i32 range before casting (an out-of-range `as` cast saturates, and the apron
        // add would then overflow), and apply the apron with saturating arithmetic.
        let apron = |v: f64, pad: i32| {
            let v = v.clamp(i32::MIN as f64, i32::MAX as f64);
            (v as i32).saturating_add(pad)
        };
        Rect::new(apron(x0.floor(), -2), apron(y0.floor(), -2), apron(x1.ceil(), 2), apron(y1.ceil(), 2))
    }
}

/// Matrix taking destination offsets to source offsets for a slot's W/H, rotation and flips.
pub fn transform_matrix(scale: [f64; 2], rotation_deg: f64, flip_h: bool, flip_v: bool) -> [f64; 4] {
    let sx = (scale[0] / 100.0).max(1e-3) * if flip_h { -1.0 } else { 1.0 };
    let sy = (scale[1] / 100.0).max(1e-3) * if flip_v { -1.0 } else { 1.0 };
    // Forward (source → destination): rotate after scaling. Rotation is counter-clockwise on
    // screen, which is clockwise in y-down maths.
    let (s, c) = (-rotation_deg.to_radians()).sin_cos();
    let f = [c * sx, -s * sy, s * sx, c * sy];
    let det = f[0] * f[3] - f[1] * f[2];
    [f[3] / det, -f[1] / det, -f[2] / det, f[0] / det]
}

fn checked_pt(p: &Value, k: &str, cmd: &str) -> Result<Option<(f64, f64)>> {
    let Some(value) = p.get(k) else { return Ok(None) };
    let a = value.as_array().ok_or_else(|| bad(cmd, format!("{k} must be [x, y]")))?;
    if a.len() != 2 {
        return Err(bad(cmd, format!("{k} must contain exactly two coordinates")));
    }
    let x = a[0].as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, format!("{k} x must be finite")))?;
    let y = a[1].as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, format!("{k} y must be finite")))?;
    if x.abs() > 1_000_000.0 || y.abs() > 1_000_000.0 {
        return Err(bad(cmd, format!("{k} coordinates must be within ±1000000")));
    }
    Ok(Some((x, y)))
}

fn pt(p: &Value, k: &str) -> Option<(f64, f64)> {
    let a = p.get(k)?.as_array()?;
    Some((a.first()?.as_f64()?, a.get(1)?.as_f64()?))
}

fn checked_number(p: &Value, key: &str, cmd: &str, min: f64, max: f64) -> Result<Option<f64>> {
    let Some(value) = p.get(key) else { return Ok(None) };
    let number = value.as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, format!("{key} must be a finite number")))?;
    if !(min..=max).contains(&number) {
        return Err(bad(cmd, format!("{key} must be between {min} and {max}")));
    }
    Ok(Some(number))
}

fn checked_scale(value: &Value, cmd: &str) -> Result<[f64; 2]> {
    let a = value.as_array().ok_or_else(|| bad(cmd, "scale must be [width, height]"))?;
    if a.len() != 2 {
        return Err(bad(cmd, "scale must contain exactly two values"));
    }
    let x = a[0].as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, "scale width must be finite"))?;
    let y = a[1].as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, "scale height must be finite"))?;
    if !(1.0..=1000.0).contains(&x) || !(1.0..=1000.0).contains(&y) {
        return Err(bad(cmd, "scale values must be between 1 and 1000 percent"));
    }
    Ok([x, y])
}

fn checked_transform(p: &Value, cmd: &str) -> Result<[f64; 4]> {
    for key in ["flipH", "flipV"] {
        if p.get(key).is_some_and(|v| !v.is_boolean()) {
            return Err(bad(cmd, format!("{key} must be a boolean")));
        }
    }
    let scale = p.get("scale").map_or(Ok([100.0, 100.0]), |v| checked_scale(v, cmd))?;
    let rotation = match p.get("rotation") {
        None => 0.0,
        Some(value) => {
            let angle = value.as_f64().filter(|v| v.is_finite()).ok_or_else(|| bad(cmd, "rotation must be finite"))?;
            if angle.abs() > 360_000.0 {
                return Err(bad(cmd, "rotation exceeds 360000 degrees"));
            }
            angle
        }
    };
    Ok(transform_matrix(scale, rotation, p.get("flipH").and_then(Value::as_bool).unwrap_or(false), p.get("flipV").and_then(Value::as_bool).unwrap_or(false)))
}

/// Resolve a clone stroke's mapping from its params and the active slot. `first` is the
/// stroke's first point. With `"aligned"` strokes the slot remembers the anchor so later
/// strokes keep sampling relative to the original pairing.
pub fn mapping(s: &mut Session, p: &Value, first: (f64, f64), cmd: &str) -> Result<Mapping> {
    let (m, anchor) = resolve(s, p, first, cmd)?;
    if let Some(a) = anchor {
        s.presets.clone.active_mut().anchor = Some(a);
    }
    Ok(m)
}

/// [`mapping`] without remembering anything: the mapping, and the anchor an aligned stroke from
/// the slot stores (a live preview resolves the same mapping the commit will).
pub fn resolve(s: &Session, p: &Value, first: (f64, f64), cmd: &str) -> Result<(Mapping, Option<[f64; 2]>)> {
    if p.get("aligned").is_some_and(|v| !v.is_boolean()) {
        return Err(bad(cmd, "aligned must be a boolean"));
    }
    let aligned = p.get("aligned").and_then(Value::as_bool).unwrap_or(true);
    let slot = s.presets.clone.active().clone();
    let explicit_tf = ["scale", "rotation", "flipH", "flipV"].iter().any(|k| p.get(*k).is_some());
    let m = if explicit_tf { checked_transform(p, cmd)? } else { transform_matrix(slot.scale, slot.rotation, slot.flip_h, slot.flip_v) };
    let anchor_param = checked_pt(p, "anchor", cmd)?;
    let offset = checked_pt(p, "offset", cmd)?;
    let source = checked_pt(p, "source", cmd)?;
    if offset.is_some() && source.is_some() {
        return Err(bad(cmd, "provide either source or offset, not both"));
    }
    if let Some(off) = offset {
        let a = anchor_param.unwrap_or(first);
        return Ok((Mapping { source: (a.0 + off.0, a.1 + off.1), anchor: a, m }, None));
    }
    if let Some(src) = source {
        return Ok((Mapping { source: src, anchor: anchor_param.unwrap_or(first), m }, None));
    }
    if anchor_param.is_some() {
        return Err(bad(cmd, "anchor requires an explicit source or offset"));
    }
    let Some(src) = slot.source else { return Err(bad(cmd, "missing `source` ([x,y]) or `offset` ([dx,dy]); or set one with cloneSource.set")) };
    let src = (src[0], src[1]);
    let anchor = match (aligned, slot.anchor) {
        (true, Some(a)) => (a[0], a[1]),
        _ => first,
    };
    Ok((Mapping { source: src, anchor, m }, aligned.then_some([anchor.0, anchor.1])))
}

/// The Clone Source overlay's blend mode applied to one pixel: the source `src` over the image
/// under the brush `dst`, both straight RGBA. Where the image is transparent the source shows
/// unchanged; the result keeps the source's alpha (the overlay's opacity applies on top).
/// Unknown modes draw as Normal.
pub fn overlay_blend(mode: &str, src: [f32; 4], dst: [f32; 4]) -> [f32; 4] {
    let f: fn(f32, f32) -> f32 = match mode {
        "darken" => f32::min,
        "lighten" => f32::max,
        "difference" => |s, d| (s - d).abs(),
        _ => return src,
    };
    let a = dst[3].clamp(0.0, 1.0);
    let mut out = src;
    for (o, (&s, &d)) in out.iter_mut().zip(src.iter().zip(&dst)).take(3) {
        *o = s + (f(s, d) - s) * a;
    }
    out
}

/// Bilinear resample of `src` (covering [`Mapping::source_rect`]) onto `dst`, interpolating
/// premultiplied by the alpha channel `alpha` when there is one. Outside `src` is transparent.
pub fn resample(src: &Region, dst: Rect, map: &Mapping, alpha: Option<usize>) -> Region {
    let n = src.ch;
    let mut out = Region::new(dst, n);
    let w = dst.width() as usize;
    let fetch = |x: i32, y: i32, buf: &mut [f32]| {
        if x < src.rect.x0 || y < src.rect.y0 || x >= src.rect.x1 || y >= src.rect.y1 {
            buf.fill(0.0);
            return;
        }
        buf.copy_from_slice(src.px(x, y));
        if let Some(a) = alpha {
            let av = buf[a];
            for (c, v) in buf.iter_mut().enumerate() {
                if c != a {
                    *v *= av;
                }
            }
        }
    };
    let mut q = [vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n], vec![0.0f32; n]];
    for (i, px) in out.data.chunks_exact_mut(n).enumerate() {
        let (x, y) = (dst.x0 + (i % w) as i32, dst.y0 + (i / w) as i32);
        let (sx, sy) = map.map(x as f64 + 0.5, y as f64 + 0.5);
        let (fx, fy) = (sx - 0.5, sy - 0.5);
        let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
        let (tx, ty) = ((fx - x0 as f64) as f32, (fy - y0 as f64) as f32);
        fetch(x0, y0, &mut q[0]);
        fetch(x0 + 1, y0, &mut q[1]);
        fetch(x0, y0 + 1, &mut q[2]);
        fetch(x0 + 1, y0 + 1, &mut q[3]);
        for c in 0..n {
            let top = q[0][c] + (q[1][c] - q[0][c]) * tx;
            let bot = q[2][c] + (q[3][c] - q[2][c]) * tx;
            px[c] = top + (bot - top) * ty;
        }
        if let Some(a) = alpha {
            let av = px[a];
            for (c, v) in px.iter_mut().enumerate() {
                if c != a {
                    *v = if av > 1e-6 { *v / av } else { 0.0 };
                }
            }
        }
    }
    out
}

// ------------------------------------------------------------------ commands

fn index(s: &Session, p: &Value, cmd: &str) -> Result<usize> {
    match p.get("index").and_then(Value::as_u64) {
        Some(i) if (i as usize) < SLOTS => Ok(i as usize),
        Some(i) => Err(bad(cmd, format!("index {i} out of range (0..{SLOTS})"))),
        None => Ok(s.presets.clone.active),
    }
}

fn list(s: &mut Session, _: &Value) -> Result<Value> {
    let c = &s.presets.clone;
    Ok(
        json!({"active": c.active, "sources": c.slots.iter().enumerate().map(|(i, x)| x.to_json(i)).collect::<Vec<_>>(), "overlay": serde_json::to_value(&c.overlay).unwrap_or(Value::Null)}),
    )
}

fn select(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "cloneSource.select";
    let i = p.get("index").and_then(Value::as_u64).ok_or_else(|| bad(CMD, "missing `index`"))? as usize;
    if i >= SLOTS {
        return Err(bad(CMD, format!("index {i} out of range (0..{SLOTS})")));
    }
    s.presets.clone.active = i;
    Ok(s.presets.clone.active().to_json(i))
}

fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "cloneSource.set";
    let i = index(s, p, CMD)?;
    for key in ["linked", "flipH", "flipV", "clear", "select"] {
        if p.get(key).is_some_and(|v| !v.is_boolean()) {
            return Err(bad(CMD, format!("{key} must be a boolean")));
        }
    }
    if p.get("layer").is_some_and(|v| v.as_u64().is_none()) {
        return Err(bad(CMD, "layer must be a non-negative integer"));
    }
    let source = checked_pt(p, "source", CMD)?;
    let offset = checked_pt(p, "offset", CMD)?;
    let scale = p.get("scale").map(|v| checked_scale(v, CMD)).transpose()?;
    let width = checked_number(p, "width", CMD, 1.0, 1000.0)?;
    let height = checked_number(p, "height", CMD, 1.0, 1000.0)?;
    let rotation = checked_number(p, "rotation", CMD, -360_000.0, 360_000.0)?;
    if scale.is_some() && (width.is_some() || height.is_some()) {
        return Err(bad(CMD, "provide scale or width/height, not both"));
    }
    let active_layer = s.active().and_then(|d| d.active_layer).map(|l| l.0);
    // Edit a copy so a later validation failure (for example, source + offset overflow) cannot
    // leave half of a Clone Source slot updated.
    let mut slot = s.presets.clone.slots[i].clone();
    if let Some((x, y)) = source {
        slot.source = Some([x, y]);
        slot.anchor = None;
        slot.layer = p.get("layer").and_then(Value::as_u64).or(active_layer);
    }
    if let Some((dx, dy)) = offset {
        let a = slot.anchor.or(slot.source).ok_or_else(|| bad(CMD, "set a source before an offset"))?;
        let next = [a[0] + dx, a[1] + dy];
        if next.iter().any(|v| !v.is_finite() || v.abs() > 1_000_000.0) {
            return Err(bad(CMD, "the resulting source coordinates exceed ±1000000"));
        }
        slot.anchor = Some(a);
        slot.source = Some(next);
    }
    if let Some(scale) = scale {
        slot.scale = scale;
    }
    let before = slot.scale;
    if let Some(w) = width {
        slot.scale[0] = w;
    }
    if let Some(h) = height {
        slot.scale[1] = h;
    }
    if let Some(linked) = p.get("linked").and_then(Value::as_bool) {
        slot.linked = linked;
    }
    if slot.linked {
        match (width, height) {
            (Some(w), None) if before[0].abs() > 1e-9 => slot.scale[1] = before[1] * w / before[0],
            (None, Some(h)) if before[1].abs() > 1e-9 => slot.scale[0] = before[0] * h / before[1],
            _ => {}
        }
    }
    // A linked partner is derived from the other dimension; keep it within the panel's range.
    slot.scale = slot.scale.map(|v| v.clamp(1.0, 1000.0));
    if let Some(r) = rotation {
        slot.rotation = (r + 180.0).rem_euclid(360.0) - 180.0;
    }
    if let Some(b) = p.get("flipH").and_then(Value::as_bool) {
        slot.flip_h = b;
    }
    if let Some(b) = p.get("flipV").and_then(Value::as_bool) {
        slot.flip_v = b;
    }
    if p.get("clear").and_then(Value::as_bool) == Some(true) {
        slot = CloneSource::default();
    }
    s.presets.clone.slots[i] = slot;
    if p.get("select").and_then(Value::as_bool).unwrap_or(true) {
        s.presets.clone.active = i;
    }
    Ok(s.presets.clone.slots[i].to_json(i))
}

fn reset_transform(s: &mut Session, p: &Value) -> Result<Value> {
    let i = index(s, p, "cloneSource.resetTransform")?;
    let slot = &mut s.presets.clone.slots[i];
    (slot.scale, slot.rotation, slot.flip_h, slot.flip_v) = ([100.0, 100.0], 0.0, false, false);
    Ok(slot.to_json(i))
}

fn overlay(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "cloneSource.overlay";
    for key in ["show", "clipped", "autoHide", "invert"] {
        if p.get(key).is_some_and(|v| !v.is_boolean()) {
            return Err(bad(CMD, format!("{key} must be a boolean")));
        }
    }
    let opacity = checked_number(p, "opacity", CMD, 0.0, 100.0)?;
    let blend = match p.get("blend") {
        None => None,
        Some(value) => {
            let mode = value.as_str().ok_or_else(|| bad(CMD, "blend must be a string"))?;
            if !matches!(mode, "normal" | "darken" | "lighten" | "difference") {
                return Err(bad(CMD, format!("unknown overlay mode {mode} (normal|darken|lighten|difference)")));
            }
            Some(mode)
        }
    };
    let o = &mut s.presets.clone.overlay;
    if let Some(b) = p.get("show").and_then(Value::as_bool) {
        o.show = b;
    }
    if let Some(v) = opacity {
        o.opacity = v as f32;
    }
    if let Some(b) = p.get("clipped").and_then(Value::as_bool) {
        o.clipped = b;
    }
    if let Some(b) = p.get("autoHide").and_then(Value::as_bool) {
        o.auto_hide = b;
    }
    if let Some(b) = p.get("invert").and_then(Value::as_bool) {
        o.invert = b;
    }
    if let Some(mode) = blend {
        o.blend = mode.into();
    }
    Ok(serde_json::to_value(&*o).unwrap_or(Value::Null))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "cloneSource.list",
            label: "Clone Sources",
            menu: &[],
            shortcut: None,
            params: "{} → {active,sources:[{index,source,anchor,offset,layer,width,height,linked,rotation,flipH,flipV}],overlay}",
            enabled: always,
            run: list,
            journal: false,
        },
        CommandSpec {
            id: "cloneSource.select",
            label: "Select Clone Source",
            menu: &[],
            shortcut: None,
            params: r##"{"index":0..4}"##,
            enabled: always,
            run: select,
            journal: true,
        },
        CommandSpec {
            id: "cloneSource.set",
            label: "Set Clone Source",
            menu: &[],
            shortcut: None,
            params: r##"{"index":0..4?=active,"source":[x,y]? (⌥-click; re-pairs with the next stroke),"offset":[dx,dy]?,"width":%?,"height":%?|"scale":[w%,h%]?,"linked":bool? (W/H link: a lone width or height scales the other by the same factor),"rotation":deg?,"flipH":bool?,"flipV":bool?,"layer":id?,"clear":bool?,"select":bool=true}"##,
            enabled: always,
            run: set,
            journal: true,
        },
        CommandSpec {
            id: "cloneSource.resetTransform",
            label: "Reset Transform",
            menu: &[],
            shortcut: None,
            params: r##"{"index":0..4?=active}"##,
            enabled: always,
            run: reset_transform,
            journal: true,
        },
        CommandSpec {
            id: "cloneSource.overlay",
            label: "Clone Source Overlay",
            menu: &[],
            shortcut: None,
            params: r##"{"show":bool?,"opacity":0..100?,"clipped":bool?,"autoHide":bool?,"invert":bool?,"blend":"normal|darken|lighten|difference"?}"##,
            enabled: always,
            run: overlay,
            journal: true,
        },
    ]
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn source_rect_clamps_huge_sources() {
        // Issue repro: a 3e9 source with a rotation makes the mapping a resample,
        // so source_rect sees mapped coordinates far outside i32. Must clamp, not
        // overflow (debug panic) or wrap (release, inverted rect).
        let m = Mapping { source: (3_000_000_000.0, 0.0), anchor: (10.0, 10.0), m: transform_matrix([100.0, 100.0], 45.0, false, false) };
        let r = m.source_rect(Rect::new(0, 0, 24, 16));
        assert!(r.x0 <= r.x1 && r.y0 <= r.y1, "rect must stay ordered: {r:?}");
        // A negative source must clamp the same way.
        let m = Mapping { source: (-3_000_000_000.0, 0.0), anchor: (10.0, 10.0), m: transform_matrix([100.0, 100.0], 45.0, false, false) };
        let r = m.source_rect(Rect::new(0, 0, 24, 16));
        assert!(r.x0 <= r.x1 && r.y0 <= r.y1, "rect must stay ordered: {r:?}");
    }

    #[test]
    fn resolve_rejects_malformed_clone_mapping_options() {
        let s = Session::new();
        let malformed = [
            json!({"aligned": "yes", "source": [10, 10]}),
            json!({"source": [10]}),
            json!({"offset": [1, "bad"]}),
            json!({"source": [10, 10], "offset": [1, 1]}),
            json!({"source": [10, 10], "scale": [100]}),
            json!({"source": [10, 10], "scale": [100, "200"]}),
            json!({"source": [10, 10], "scale": [0, 100]}),
            json!({"source": [10, 10], "rotation": "90"}),
            json!({"source": [10, 10], "flipH": "true"}),
            json!({"anchor": [10, 10]}),
        ];
        for params in malformed {
            assert!(resolve(&s, &params, (5.0, 5.0), "paint.cloneStamp").is_err(), "{params}");
        }
    }

    #[test]
    fn linked_width_and_height_keep_their_ratio() {
        let mut s = Session::new();
        s.execute("cloneSource.set", json!({"width": 50, "height": 200})).unwrap();
        s.execute("cloneSource.set", json!({"width": 100})).unwrap();
        assert_eq!(s.presets.clone.active().scale, [100.0, 200.0], "unlinked: H stays");
        let r = s.execute("cloneSource.set", json!({"linked": true, "width": 150})).unwrap();
        assert_eq!((r["width"].as_f64(), r["height"].as_f64(), r["linked"].as_bool()), (Some(150.0), Some(300.0), Some(true)));
        s.execute("cloneSource.set", json!({"height": 60})).unwrap();
        assert_eq!(s.presets.clone.active().scale, [30.0, 60.0], "linked: W follows H");
    }

    #[test]
    fn clone_source_set_rejects_malformed_values_without_changing_the_slot() {
        let mut s = Session::new();
        let before = s.presets.clone.clone();
        let malformed = [
            json!({"source": [10]}),
            json!({"source": ["x", 10]}),
            json!({"offset": [1, 2]}),
            json!({"source": [1000000, 1000000], "offset": [1, 1]}),
            json!({"scale": [100]}),
            json!({"scale": [100, "200"]}),
            json!({"width": "200"}),
            json!({"height": 0}),
            json!({"rotation": "90"}),
            json!({"linked": "yes"}),
            json!({"flipH": 1}),
            json!({"clear": "true"}),
            json!({"select": 0}),
        ];
        for params in malformed {
            assert!(s.execute("cloneSource.set", params.clone()).is_err(), "{params}");
            assert_eq!(s.presets.clone, before, "failed updates must be atomic: {params}");
        }
    }

    #[test]
    fn clone_source_overlay_rejects_malformed_values_atomically() {
        let mut s = Session::new();
        let before = s.presets.clone.overlay.clone();
        let malformed = [
            json!({"show": "yes"}),
            json!({"opacity": "50"}),
            json!({"opacity": 101}),
            json!({"clipped": 1}),
            json!({"autoHide": null}),
            json!({"blend": 4}),
            json!({"blend": "multiply"}),
        ];
        for params in malformed {
            assert!(s.execute("cloneSource.overlay", params.clone()).is_err(), "{params}");
            assert_eq!(s.presets.clone.overlay, before, "failed overlay update must be atomic: {params}");
        }
    }

    #[test]
    fn overlay_blend_modes_mix_with_the_image_under_the_brush() {
        let (src, dst) = ([0.8, 0.2, 0.5, 1.0], [0.3, 0.6, 0.5, 1.0]);
        let close = |a: [f32; 4], b: [f32; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6);
        assert_eq!(overlay_blend("normal", src, dst), src);
        assert!(close(overlay_blend("darken", src, dst), [0.3, 0.2, 0.5, 1.0]));
        assert!(close(overlay_blend("lighten", src, dst), [0.8, 0.6, 0.5, 1.0]));
        assert!(close(overlay_blend("difference", src, dst), [0.5, 0.4, 0.0, 1.0]));
        assert_eq!(overlay_blend("difference", src, [0.3, 0.6, 0.5, 0.0]), src, "a transparent image leaves the source as is");
    }

    #[test]
    fn source_rect_normal_case_unchanged() {
        let m = Mapping { source: (200.0, 0.0), anchor: (10.0, 10.0), m: [1.0, 0.0, 0.0, 1.0] };
        assert_eq!(m.source_rect(Rect::new(0, 0, 24, 16)), Rect::new(188, -12, 216, 8));
    }
}
