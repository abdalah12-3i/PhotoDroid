//! Select menu and selection tools: Magic Wand, Color Range, Modify
//! (expand/contract/border/smooth/feather), Grow, Similar, Lasso.
//! Selections are grayscale coverage surfaces clipped to the canvas.

use photocraft_algo::selection::{self as sel, SelectionMode};
use photocraft_doc::{Document, LayerId};
use photocraft_geom::Rect;
use photocraft_raster::{Interrupt, Surface};
use serde_json::{Value, json};

use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};

mod modify_window;

#[cfg(test)]
mod color_range_performance;
#[cfg(test)]
mod color_range_window_tests;
#[cfg(test)]
mod magic_wand_parameter_tests;
#[cfg(test)]
mod wand_seed_outside_tests;
#[cfg(test)]
mod selection_brush_mode_tests;
#[cfg(test)]
mod polygon_selection_mode_tests;
#[cfg(test)]
mod lasso_input_validation_tests;

fn has_doc(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document open".into())
}
fn has_selection(s: &Session) -> std::result::Result<(), String> {
    s.active().filter(|d| d.doc.selection.is_some()).map(|_| ()).ok_or_else(|| "no selection".into())
}

fn f(p: &Value, k: &str, d: f32) -> f32 {
    p.get(k).and_then(Value::as_f64).map_or(d, |v| v as f32)
}
fn b(p: &Value, k: &str, d: bool) -> bool {
    p.get(k).and_then(Value::as_bool).unwrap_or(d)
}
fn mode(p: &Value) -> SelectionMode {
    SelectionMode::parse(p.get("mode").and_then(Value::as_str).unwrap_or("replace"))
}

/// Parse an explicit selection-combine mode without silently replacing malformed values.
fn checked_mode(p: &Value, cmd: &str) -> Result<SelectionMode> {
    if let Some(value) = p.get("mode") {
        let name = value.as_str().ok_or_else(|| EngineError::BadParams {
            cmd: cmd.into(), msg: "`mode` must be a string".into(),
        })?;
        if !matches!(name, "replace" | "add" | "subtract" | "intersect") {
            return Err(EngineError::BadParams {
                cmd: cmd.into(), msg: format!("unknown selection mode `{name}` (replace|add|subtract|intersect)"),
            });
        }
    }
    Ok(mode(p))
}

/// A Color Range replacement is scoped to the selection that was active when it opened.
/// Explicit add/subtract/intersect operations retain their normal selection-combine semantics.
fn scope_color_range(mask: &mut [f32], doc: &Document, area: Rect, m: SelectionMode) {
    if m != SelectionMode::Replace {
        return;
    }
    if let Some(selection) = doc.selection.as_ref() {
        let previous = sel::mask_from_surface(Some(selection), area);
        for (value, bound) in mask.iter_mut().zip(previous) {
            *value = value.min(bound);
        }
    }
}

fn scope_color_range_with_interrupt(
    mask: &mut [f32],
    doc: &Document,
    area: Rect,
    m: SelectionMode,
    interrupt: &Interrupt,
) -> std::result::Result<(), photocraft_raster::Cancelled> {
    if m != SelectionMode::Replace {
        return Ok(());
    }
    if let Some(selection) = doc.selection.as_ref() {
        let previous = sel::mask_from_surface(Some(selection), area);
        for (index, (value, bound)) in mask.iter_mut().zip(previous).enumerate() {
            if index & 16_383 == 0 {
                interrupt.check()?;
            }
            *value = value.min(bound);
        }
    }
    interrupt.check()?;
    Ok(())
}

fn color_range_map_chunks(
    px: &[[f32; 4]],
    interrupt: &Interrupt,
    mut map: impl FnMut(&[[f32; 4]]) -> Vec<f32>,
) -> std::result::Result<Vec<f32>, photocraft_raster::Cancelled> {
    const CHUNK: usize = 32_768;
    let mut out = Vec::with_capacity(px.len());
    for (index, chunk) in px.chunks(CHUNK).enumerate() {
        interrupt.check()?;
        let values = map(chunk);
        if values.len() != chunk.len() {
            return Err(photocraft_raster::Cancelled);
        }
        out.extend(values);
        interrupt.progress((index + 1) as f32 / px.len().div_ceil(CHUNK).max(1) as f32 * 0.75);
    }
    interrupt.check()?;
    Ok(out)
}

/// RGBA pixels the tools sample: the composite, or the active layer.
fn sample_pixels_doc(doc: &Document, active_layer: Option<LayerId>, all_layers: bool, window: Option<Rect>) -> Result<(Rect, Vec<[f32; 4]>)> {
    let area = window.map_or(doc.bounds(), |r| r.intersect(&doc.bounds()));
    // Match the decoders' raster budget before either the layer or composite path allocates.
    let len = area.size().area();
    let max_bytes: u64 = if cfg!(target_pointer_width = "64") { 8 << 30 } else { 2 << 30 };
    if len > max_bytes / std::mem::size_of::<[f32; 4]>() as u64 {
        return Err(EngineError::Other("the canvas is too large to sample for a selection".into()));
    }
    if area.is_empty() {
        return Ok((area, Vec::new()));
    }
    let layer = active_layer.and_then(|id| doc.layer(id)).and_then(|layer| layer.surface());
    match (all_layers, layer) {
        (false, Some(surface)) => {
            let len = usize::try_from(len).map_err(|_| EngineError::Other("the canvas is too large to sample for a selection".into()))?;
            let mut pixels = crate::allocation::filled(len, [0.0f32; 4], "sampling pixels for a selection")?;
            surface.read_rgba_into(area, &mut pixels);
            Ok((area, pixels))
        }
        _ => {
            // The composite allocates inside compose; report a failure at its boundary.
            crate::allocation::checkpoint("sampling pixels for a selection")?;
            Ok((area, photocraft_compose::render(doc, area).into_px()))
        }
    }
}

fn sample_pixels(s: &Session, all_layers: bool, window: Option<Rect>) -> Result<(Rect, Vec<[f32; 4]>)> {
    let state = s.active().ok_or(EngineError::NoDocument)?;
    sample_pixels_doc(&state.doc, state.active_layer, all_layers, window)
}

fn set_selection(s: &mut Session, label: &str, area: Rect, mask: Vec<f32>, m: SelectionMode) -> Result<Value> {
    let selected = s.edit(label, |doc, _| {
        doc.selection = sel::combine(doc.selection.as_ref(), &mask, area, m);
        Ok(doc.selection.is_some())
    })?;
    Ok(json!({ "selected": selected }))
}

fn current_mask(doc: &Document) -> (Rect, Vec<f32>) {
    let area = doc.bounds();
    (area, sel::mask_from_surface(doc.selection.as_ref(), area))
}

/// Read one grayscale surface as opaque RGBA8, with the engine's allocation guard.
fn gray_surface_rgba8(surface: &Surface, area: Rect) -> Result<Vec<[u8; 4]>> {
    let w = area.width() as usize;
    let h = area.height() as usize;
    let len = w.checked_mul(h).ok_or_else(|| EngineError::Other("Magic Wand image dimensions overflow".into()))?;
    let mut pixels = crate::allocation::filled(len, [0u8; 4], "sampling pixels for Magic Wand")?;
    surface.read_rgba8_into(area, &mut pixels);
    Ok(pixels)
}

/// Grayscale the canvas is actually showing, as opaque RGBA, when that is not the colour
/// composite: a gray layer-mask view, or — with every colour channel hidden — the first
/// visible alpha, Quick Mask, or the active layer's mask.
fn shown_gray_doc(
    doc: &Document,
    view: &crate::channel_cmds::ChannelView,
    active_layer: Option<LayerId>,
) -> Result<Option<(Rect, Vec<[u8; 4]>)>> {
    let area = doc.bounds();
    let colors_off = view.visible_colors(crate::channel_cmds::color_count(doc)) == 0;
    let surface = if let Some((mask, crate::mask_view_cmds::MaskViewMode::Gray)) = view.shown_layer_mask(doc) {
        Some(&mask.surface)
    } else if colors_off {
        if let Some(i) = (0..doc.channels.len()).find(|i| view.alpha_shown(*i)) {
            Some(&doc.channels[i].surface)
        } else if let Some(q) = doc.quick_mask.as_ref().filter(|_| !view.quick_mask_hidden) {
            Some(&q.surface)
        } else if let Some((mask, _)) = view.shown_layer_mask(doc) {
            Some(&mask.surface)
        } else {
            active_layer.and_then(|id| doc.layer(id)).and_then(|layer| layer.mask.as_ref()).map(|mask| &mask.surface)
        }
    } else {
        None
    };
    surface.map(|surface| gray_surface_rgba8(surface, area).map(|pixels| (area, pixels))).transpose()
}

/// Active-layer RGBA8 pixels, or the composite, captured from an immutable document snapshot.
pub(crate) fn sample_rgba8_doc(doc: &Document, active_layer: Option<LayerId>, all_layers: bool) -> Result<(Rect, Vec<[u8; 4]>)> {
    let area = doc.bounds();
    let surface = active_layer.and_then(|id| doc.layer(id)).and_then(|layer| layer.surface());
    match (all_layers, surface) {
        (false, Some(surface)) => Ok((area, gray_surface_rgba8(surface, area)?)),
        _ => {
            crate::allocation::checkpoint("sampling pixels for Magic Wand")?;
            let q = |v: f32| (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
            Ok((area, photocraft_compose::render(doc, area).px.iter().map(|pixel| pixel.map(q)).collect()))
        }
    }
}

fn magic_wand(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "select.magicWand";
    let bad = |msg: String| EngineError::BadParams { cmd: CMD.into(), msg };
    let coordinate = |key: &str| -> Result<i32> {
        let value = match p.get(key) {
            None => 0.0,
            Some(value) => value.as_f64().ok_or_else(|| bad(format!("{key} must be numeric")))?,
        };
        if !value.is_finite() || value.abs() > crate::brush_cmds::MAX_COORD {
            return Err(bad(format!("{key} must be finite and within ±1000000")));
        }
        Ok(value.floor() as i32)
    };
    let boolean = |key: &str, default: bool| -> Result<bool> {
        match p.get(key) {
            None => Ok(default),
            Some(value) => value.as_bool().ok_or_else(|| bad(format!("{key} must be a boolean"))),
        }
    };
    let (x, y) = (coordinate("x")?, coordinate("y")?);
    let all_layers = boolean("sampleAllLayers", false)?;
    let contiguous = boolean("contiguous", true)?;
    let tolerance = match p.get("tolerance") {
        None => 32.0,
        Some(value) => value.as_f64().ok_or_else(|| bad("tolerance must be numeric".into()))? as f32,
    };
    if !tolerance.is_finite() || !(0.0..=255.0).contains(&tolerance) {
        return Err(bad("tolerance must be finite and between 0 and 255".into()));
    }
    let anti_alias = boolean("antiAlias", true)?;
    let selection_mode = checked_mode(p, CMD)?;
    let st = s.active().cloned().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&st.doc);
    let layer = st.active_layer;
    let channel_view = st.channel_view.clone();
    let selection = st.doc.selection.clone();
    // Subtract and Intersect grow the region from the seed through the selection only (#11779).
    // A global match (Contiguous off) ignores the limit, so it skips the full-area mask.
    crate::jobs::run(
        s,
        "Magic Wand",
        true,
        move |ctx| {
            ctx.check()?;
            let (area, image) = match shown_gray_doc(&doc, &channel_view, layer)? {
                Some(plane) => plane,
                None => sample_rgba8_doc(&doc, layer, all_layers)?,
            };
            let within = (contiguous && matches!(selection_mode, SelectionMode::Subtract | SelectionMode::Intersect))
                .then(|| selection.as_ref().map(|mask| sel::mask_from_surface(Some(mask), area)))
                .flatten();
            let region = ctx.stage(0.0, 1.0, "Magic Wand", |interrupt| {
                sel::wand_region_by_with_interrupt(
                    &image,
                    area,
                    (x, y),
                    tolerance,
                    contiguous,
                    anti_alias,
                    within.as_deref(),
                    sel::ColorDistance::LargestChannel,
                    interrupt,
                )
                .map_err(|_| EngineError::Cancelled)
            })?;
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            Ok(region)
        },
        move |s, region| {
            let selected = s.edit("Magic Wand", |doc, _| {
                doc.selection = sel::combine_region(doc.selection.as_ref(), region.as_ref(), selection_mode);
                Ok(doc.selection.is_some())
            })?;
            Ok(json!({ "selected": selected }))
        },
    )
}
/// Brush a grayscale coverage mask into the active selection without touching paint pixels.
/// Each segment is rasterised as a pressure-scaled soft disk swept along the pointer path.
fn selection_brush(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "select.brush";
    const MAX_POINTS: usize = 10_000;
    const MAX_PIXELS: u64 = if cfg!(target_pointer_width = "32") { 1_000_000 } else { 8_000_000 };
    // A long, highly segmented path must not multiply the canvas-sized raster cost without bound.
    const MAX_RASTER_WORK: u64 = 32_000_000;
    let bad = |msg: String| EngineError::BadParams { cmd: CMD.into(), msg };
    let input = p.get("points").and_then(Value::as_array).ok_or_else(|| bad("missing points array".into()))?;
    if input.is_empty() || input.len() > MAX_POINTS {
        return Err(bad(format!("points must contain 1..{MAX_POINTS} samples")));
    }
    let mut points = Vec::with_capacity(input.len());
    for value in input {
        let pair = match value {
            Value::Array(values) if values.len() >= 2 => {
                let x = values[0].as_f64().ok_or_else(|| bad("point x must be numeric".into()))?;
                let y = values[1].as_f64().ok_or_else(|| bad("point y must be numeric".into()))?;
                let pressure = match values.get(2) {
                    None => 1.0,
                    Some(value) => value.as_f64().ok_or_else(|| bad("point pressure must be numeric".into()))?,
                };
                (x, y, pressure)
            }
            Value::Object(object) => {
                let x = object.get("x").and_then(Value::as_f64).ok_or_else(|| bad("point x must be numeric".into()))?;
                let y = object.get("y").and_then(Value::as_f64).ok_or_else(|| bad("point y must be numeric".into()))?;
                let pressure = match object.get("pressure") {
                    None => 1.0,
                    Some(value) => value.as_f64().ok_or_else(|| bad("point pressure must be numeric".into()))?,
                };
                (x, y, pressure)
            }
            _ => return Err(bad("each point must be [x,y,pressure?] or an object".into())),
        };
        if !pair.0.is_finite() || !pair.1.is_finite() || !pair.2.is_finite()
            || pair.0.abs() > crate::brush_cmds::MAX_COORD
            || pair.1.abs() > crate::brush_cmds::MAX_COORD
        {
            return Err(bad("point coordinates and pressure must be finite; coordinates must be within ±1000000".into()));
        }
        points.push((pair.0 as f32, pair.1 as f32, pair.2.clamp(0.0, 1.0) as f32));
    }

    let size = f(p, "size", 32.0);
    let hardness = f(p, "hardness", 0.8);
    let opacity = f(p, "opacity", 1.0);
    if !size.is_finite() || !(0.5..=10_000.0).contains(&size) {
        return Err(bad("size must be between 0.5 and 10000 px".into()));
    }
    if !hardness.is_finite() || !(0.0..=1.0).contains(&hardness) {
        return Err(bad("hardness must be between 0 and 1".into()));
    }
    if !opacity.is_finite() || !(0.0..=1.0).contains(&opacity) {
        return Err(bad("opacity must be between 0 and 1".into()));
    }

    let selection_mode = checked_mode(p, CMD)?;
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    let canvas = doc.bounds();
    let radius = size * 0.5;
    let (min_x, min_y, max_x, max_y) = points.iter().fold(
        (f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY),
        |(lx, ly, hx, hy), (x, y, _)| (lx.min(*x), ly.min(*y), hx.max(*x), hy.max(*y)),
    );
    let clamp_x = |value: f32| value.clamp(canvas.x0 as f32, canvas.x1 as f32) as i32;
    let clamp_y = |value: f32| value.clamp(canvas.y0 as f32, canvas.y1 as f32) as i32;
    let bounds = Rect::new(
        clamp_x((min_x - radius - 1.0).floor()),
        clamp_y((min_y - radius - 1.0).floor()),
        clamp_x((max_x + radius + 1.0).ceil()),
        clamp_y((max_y + radius + 1.0).ceil()),
    );
    if bounds.is_empty() {
        let selected = s.edit("Selection Brush", |doc, _| {
            doc.selection = sel::combine_band(doc.selection.as_ref(), &[], Rect::EMPTY, selection_mode);
            Ok(doc.selection.is_some())
        })?;
        return Ok(json!({ "selected": selected }));
    }
    if bounds.size().area() > MAX_PIXELS {
        return Err(EngineError::Other(format!("Selection Brush area exceeds this device's safe memory budget ({MAX_PIXELS} pixels)")));
    }
    let width = bounds.width() as usize;
    let len = width.checked_mul(bounds.height() as usize).ok_or_else(|| bad("selection mask dimensions overflow".into()))?;
    let mut mask = crate::allocation::filled(len, 0.0f32, "rasterising Selection Brush")?;

    let segments: Vec<((f32, f32, f32), (f32, f32, f32))> = if points.len() == 1 {
        vec![(points[0], points[0])]
    } else {
        points.windows(2).map(|pair| (pair[0], pair[1])).collect()
    };
    let mut raster_work = 0u64;
    for (a, b) in segments {
        let segment_radius = radius * a.2.max(b.2).max(0.05);
        let x0 = (a.0.min(b.0) - segment_radius - 1.0).floor().max(bounds.x0 as f32) as i32;
        let y0 = (a.1.min(b.1) - segment_radius - 1.0).floor().max(bounds.y0 as f32) as i32;
        let x1 = (a.0.max(b.0) + segment_radius + 1.0).ceil().min(bounds.x1 as f32) as i32;
        let y1 = (a.1.max(b.1) + segment_radius + 1.0).ceil().min(bounds.y1 as f32) as i32;
        let segment_work = (x1 - x0).max(0) as u64 * (y1 - y0).max(0) as u64;
        raster_work = raster_work.saturating_add(segment_work);
        if raster_work > MAX_RASTER_WORK {
            return Err(EngineError::Other(format!("Selection Brush stroke exceeds the safe raster work budget ({MAX_RASTER_WORK} samples)")));
        }
        let dx = b.0 - a.0;
        let dy = b.1 - a.1;
        let length_sq = dx * dx + dy * dy;
        for y in y0..y1 {
            for x in x0..x1 {
                let t = if length_sq > f32::EPSILON {
                    (((x as f32 + 0.5 - a.0) * dx + (y as f32 + 0.5 - a.1) * dy) / length_sq).clamp(0.0, 1.0)
                } else { 0.0 };
                let cx = a.0 + dx * t;
                let cy = a.1 + dy * t;
                let pressure = a.2 + (b.2 - a.2) * t;
                let outer = radius * pressure.max(0.05);
                let distance = ((x as f32 + 0.5 - cx).powi(2) + (y as f32 + 0.5 - cy).powi(2)).sqrt();
                let softness = (outer * (1.0 - hardness)).max(0.5);
                let inner = (outer - softness).max(0.0);
                let edge = ((outer - distance) / (outer - inner).max(0.001)).clamp(0.0, 1.0);
                let coverage = if distance <= inner { 1.0 } else { edge * edge * (3.0 - 2.0 * edge) };
                let index = (y - bounds.y0) as usize * width + (x - bounds.x0) as usize;
                if let Some(value) = mask.get_mut(index) {
                    *value = value.max(coverage * opacity * pressure);
                }
            }
        }
    }
    let selected = s.edit("Selection Brush", |doc, _| {
        doc.selection = sel::combine_band(doc.selection.as_ref(), &mask, bounds, selection_mode);
        Ok(doc.selection.is_some())
    })?;
    Ok(json!({ "selected": selected }))
}

fn parse_color(p: &Value) -> [f32; 3] {
    match p.get("color") {
        Some(Value::Array(a)) if a.len() >= 3 => [0, 1, 2].map(|i| a[i].as_f64().unwrap_or(0.0) as f32),
        Some(Value::String(h)) => {
            let h = h.trim_start_matches('#');
            let c = |i: usize| h.get(i..i + 2).and_then(|x| u8::from_str_radix(x, 16).ok()).map_or(0.0, |v| f32::from(v) / 255.0);
            [c(0), c(2), c(4)]
        }
        _ => [0.0; 3],
    }
}

/// Composite RGB (the compositor's output profile for the document) → CIE Lab D50.
fn lab_transform_doc(doc: &Document) -> Result<std::sync::Arc<photocraft_cms::Transform>> {
    let src = crate::color_cmds::composite_profile(doc);
    photocraft_cms::cached(&src, photocraft_cms::Builtin::LabD50.profile(), photocraft_cms::TransformOptions::default())
        .map_err(|e| EngineError::Other(format!("colour management: {e}")))
}

fn lab_transform(s: &Session) -> Result<std::sync::Arc<photocraft_cms::Transform>> {
    let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
    lab_transform_doc(doc)
}

/// The Lab profile's normalised encoding (ICC v4) → L 0–100, a and b −128–127.
fn decode_lab(v: [f32; 3]) -> [f32; 3] {
    [v[0] * 100.0, v[1] * 255.0 - 128.0, v[2] * 255.0 - 128.0]
}

fn colour_to_lab(t: &photocraft_cms::Transform, rgb: [f32; 3]) -> [f32; 3] {
    let mut out = [0.0f32; 3];
    t.eval(&rgb.map(|v| v.clamp(0.0, 1.0)), &mut out);
    decode_lab(out)
}

/// RGBA pixels → Lab + alpha (L, a, b, alpha).
fn pixels_to_lab(t: &photocraft_cms::Transform, px: &[[f32; 4]]) -> Vec<[f32; 4]> {
    let src: Vec<[f32; 4]> = px.iter().map(|p| [p[0].clamp(0.0, 1.0), p[1].clamp(0.0, 1.0), p[2].clamp(0.0, 1.0), p[3]]).collect();
    let mut out = vec![[0.0f32; 4]; px.len()];
    t.convert_f32(src.as_flattened(), 4, out.as_flattened_mut(), 4, true);
    for p in &mut out {
        let [l, a, b] = decode_lab([p[0], p[1], p[2]]);
        *p = [l, a, b, p[3]];
    }
    out
}

/// Chunked colour conversion avoids keeping a second full-image RGBA scratch copy alive on ARM32.
fn pixels_to_lab_with_interrupt(
    t: &photocraft_cms::Transform,
    px: &[[f32; 4]],
    interrupt: &Interrupt,
) -> std::result::Result<Vec<[f32; 4]>, photocraft_raster::Cancelled> {
    const CHUNK: usize = 32_768;
    let mut out = Vec::with_capacity(px.len());
    for (index, chunk) in px.chunks(CHUNK).enumerate() {
        interrupt.check()?;
        let src: Vec<[f32; 4]> = chunk.iter().map(|pixel| {
            [pixel[0].clamp(0.0, 1.0), pixel[1].clamp(0.0, 1.0), pixel[2].clamp(0.0, 1.0), pixel[3]]
        }).collect();
        let mut converted = vec![[0.0f32; 4]; chunk.len()];
        t.convert_f32(src.as_flattened(), 4, converted.as_flattened_mut(), 4, true);
        for pixel in &mut converted {
            let [l, a, b] = decode_lab([pixel[0], pixel[1], pixel[2]]);
            *pixel = [l, a, b, pixel[3]];
        }
        out.extend(converted);
        interrupt.progress((index + 1) as f32 / px.len().div_ceil(CHUNK).max(1) as f32 * 0.65);
    }
    interrupt.check()?;
    Ok(out)
}

/// Prepared Sampled Colors query shared by the command and its interactive preview.
/// Samples always come from the original document; reducing an image must not change them.
pub struct ColorRangeSamples {
    to_lab: std::sync::Arc<photocraft_cms::Transform>,
    range: sel::LabRange,
    grid: bool,
    fuzziness: f32,
    localized: Option<f32>,
    plus_at: Vec<(f32, f32)>,
}

impl ColorRangeSamples {
    /// Prepare the query without allocating a full-resolution composite. Point samples use
    /// exactly the same compositor/profile as the final selection.
    pub fn new(s: &Session, p: &Value) -> Result<Self> {
        let state = s.active().ok_or(EngineError::NoDocument)?;
        let [r, g, b, _] = s.tools.foreground;
        Self::new_for_doc(&state.doc, state.active_layer, [r, g, b], p)
    }

    /// Prepare the query against an immutable document snapshot so a final Color Range selection
    /// can be computed on a worker without reading the live Session.
    pub(crate) fn new_for_doc(doc: &Document, active_layer: Option<LayerId>, foreground: [f32; 3], p: &Value) -> Result<Self> {
        let area = doc.bounds();
        let bad = |msg: String| EngineError::BadParams { cmd: "select.colorRange".into(), msg };
        let sample = |key: &str| -> Result<Vec<sel::RangeSample>> {
            let Some(pts) = p.get(key) else { return Ok(Vec::new()) };
            let pts = pts.as_array().ok_or_else(|| bad(format!("\x60{key}\x60 must be [[x, y], …]")))?;
            let mut samples = Vec::new();
            for point in pts {
                let q = point.as_array().and_then(|v| match v.as_slice() {
                    [x, y] => Some((x.as_f64()?, y.as_f64()?)),
                    _ => None,
                });
                let Some((x, y)) = q.filter(|(x, y)| x.is_finite() && y.is_finite()) else {
                    return Err(bad(format!("bad point {point} in \x60{key}\x60 (want [x, y])")));
                };
                let (x, y) = (x.floor() as i32, y.floor() as i32);
                if !area.contains(x, y) {
                    return Err(bad(format!("point [{x}, {y}] in \x60{key}\x60 is outside the canvas")));
                }
                let r = Rect::from_xywh(x, y, 1, 1);
                let pixel = if !b(p, "sampleAllLayers", true) {
                    active_layer.and_then(|id| doc.layer(id)).and_then(|layer| layer.surface()).map(|surface| {
                        let mut px = [[0.0; 4]];
                        surface.read_rgba_into(r, &mut px);
                        px[0]
                    })
                } else {
                    None
                };
                let px = match pixel {
                    Some(px) => px,
                    None => photocraft_compose::render(doc, r).px.first().copied().unwrap_or([0.0; 4]),
                };
                samples.push(sel::RangeSample { color: [px[0], px[1], px[2]], at: Some(((x - area.x0) as f32, (y - area.y0) as f32)) });
            }
            Ok(samples)
        };
        Self::with_samples_doc(doc, foreground, p, area, &sample("points")?, &sample("subtractPoints")?)
    }

    fn with_samples(s: &Session, p: &Value, area: Rect, plus: &[sel::RangeSample], minus: &[sel::RangeSample]) -> Result<Self> {
        let [r, g, b, _] = s.tools.foreground;
        let doc = &s.active().ok_or(EngineError::NoDocument)?.doc;
        Self::with_samples_doc(doc, [r, g, b], p, area, plus, minus)
    }

    fn with_samples_doc(
        doc: &Document,
        foreground: [f32; 3],
        p: &Value,
        area: Rect,
        plus: &[sel::RangeSample],
        minus: &[sel::RangeSample],
    ) -> Result<Self> {
        let bad = |msg: String| EngineError::BadParams { cmd: "select.colorRange".into(), msg };
        let fuzz = |d: f32| f(p, "fuzziness", d).max(0.0);
        // The order the eyedropper clicks came in ("+" a point, "-" a subtracted point):
        // Photoshop applies them one after another. Without it, all additions come first.
        let order: Vec<bool> = match p.get("order") {
            None => std::iter::repeat_n(true, plus.len()).chain(std::iter::repeat_n(false, minus.len())).collect(),
            Some(o) => {
                let o = o.as_array().ok_or_else(|| bad(r#"`order` must be a list of "+" and "-""#.into()))?;
                let order = o
                    .iter()
                    .map(|v| match v.as_str() {
                        Some("+") => Ok(true),
                        Some("-") => Ok(false),
                        _ => Err(bad(format!(r#"bad entry {v} in `order` (want "+" or "-")"#))),
                    })
                    .collect::<Result<Vec<bool>>>()?;
                if order.iter().filter(|x| **x).count() != plus.len() || order.iter().filter(|x| !**x).count() != minus.len() {
                    return Err(bad(r#"`order` must list each of `points` ("+") and `subtractPoints` ("-") once"#.into()));
                }
                order
            }
        };
        let mut fixed: Vec<[f32; 3]> = Vec::new();
        if let Some(cs) = p.get("colors") {
            let cs = cs.as_array().ok_or_else(|| bad("`colors` must be a list of colours".into()))?;
            fixed.extend(cs.iter().map(|color| parse_color(&json!({ "color": color }))));
        }
        if p.get("color").is_some() {
            fixed.push(parse_color(p));
        }
        // Localized Color Clusters: Range is a percentage of the canvas's longer side.
        let plus_at: Vec<(f32, f32)> = plus.iter().filter_map(|x| x.at).collect();
        let localized = if b(p, "localized", false) {
            if plus_at.is_empty() {
                return Err(bad("localized clusters need eyedropper `points`".into()));
            }
            Some(f(p, "range", 100.0).clamp(0.0, 100.0) / 100.0 * area.width().max(area.height()) as f32)
        } else {
            None
        };
        // Photoshop compares colours in Lab, through the document's profile
        // (sel::lab_range_coverage). The samples span one Lab box; "Add to Sample" grows it,
        // "Subtract from Sample" reshapes it (sel::LabRange::subtract).
        let to_lab = lab_transform_doc(doc)?;
        let grid = doc.depth == photocraft_doc::SampleType::U8;
        let q = |c: [f32; 3]| if grid { sel::quantize_lab8(c) } else { c };
        let colour_to_lab = |t: &photocraft_cms::Transform, color: [f32; 3]| q(colour_to_lab(t, color));
        let foreground_range = || sel::LabRange::point(colour_to_lab(&to_lab, foreground));
        let fixed_lab: Vec<[f32; 3]> = fixed.iter().map(|color| colour_to_lab(&to_lab, *color)).collect();
        let mut range = sel::LabRange::spanning(&fixed_lab);
        let (mut pi, mut mi) = (plus.iter(), minus.iter());
        for add in order {
            if add {
                if let Some(sample) = pi.next() {
                    let color = colour_to_lab(&to_lab, sample.color);
                    range = Some(range.map_or(sel::LabRange::point(color), |r| r.grow(&color)));
                }
            } else if let Some(sample) = mi.next() {
                range = Some(range.unwrap_or_else(foreground_range).subtract(&colour_to_lab(&to_lab, sample.color), fuzz(40.0)));
            }
        }
        let range = range.unwrap_or_else(foreground_range);
        Ok(Self { to_lab, range, grid, fuzziness: fuzz(40.0), localized, plus_at })
    }

    /// Coverage of a composite rectangle. `scale` is the original document pixels represented
    /// by one input pixel; `origin` is in original document pixels (for a visible canvas crop).
    pub fn coverage(&self, px: &[[f32; 4]], width: usize, scale: f32, origin: [f32; 2]) -> Vec<f32> {
        let mut lab = pixels_to_lab(&self.to_lab, px);
        if self.grid {
            for p in &mut lab {
                let [l, a, b] = sel::quantize_lab8([p[0], p[1], p[2]]);
                *p = [l, a, b, p[3]];
            }
        }
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let points: Vec<_> = self.plus_at.iter().map(|(x, y)| ((x - origin[0]) / scale, (y - origin[1]) / scale)).collect();
        sel::color_range_lab(&lab, width, &self.range, self.fuzziness, self.grid, self.localized.map(|r| (r / scale, points.as_slice())))
    }

    pub(crate) fn coverage_with_interrupt(
        &self,
        px: &[[f32; 4]],
        width: usize,
        scale: f32,
        origin: [f32; 2],
        interrupt: &Interrupt,
    ) -> std::result::Result<Vec<f32>, photocraft_raster::Cancelled> {
        let mut lab = pixels_to_lab_with_interrupt(&self.to_lab, px, interrupt)?;
        if self.grid {
            for (index, pixel) in lab.iter_mut().enumerate() {
                if index & 8191 == 0 {
                    interrupt.check()?;
                }
                let [l, a, b] = sel::quantize_lab8([pixel[0], pixel[1], pixel[2]]);
                *pixel = [l, a, b, pixel[3]];
            }
        }
        let scale = if scale.is_finite() && scale > 0.0 { scale } else { 1.0 };
        let points: Vec<_> = self.plus_at.iter().map(|(x, y)| ((x - origin[0]) / scale, (y - origin[1]) / scale)).collect();
        interrupt.progress(0.65);
        // Lab coverage is a separate stage: map its 0..1 progress into 0.65..0.90 so
        // the outer job never jumps backwards after the chunked colour conversion.
        let cancelled = || interrupt.cancelled();
        let progress = |fraction: f32| interrupt.progress(0.65 + fraction * 0.25);
        let coverage_interrupt = Interrupt::new(&cancelled, &progress);
        sel::color_range_lab_with_interrupt(
            &lab,
            width,
            &self.range,
            self.fuzziness,
            self.grid,
            self.localized.map(|radius| (radius / scale, points.as_slice())),
            &coverage_interrupt,
        )
    }
}

/// Replace refines the existing selection; no output outside its nonzero bounds survives.
fn color_range_area(doc: &Document, m: SelectionMode) -> Rect {
    let canvas = doc.bounds();
    let Some(selection) = doc.selection.as_ref().filter(|_| m == SelectionMode::Replace) else { return canvas };
    // content_bounds describes differences from the default, not implicit selected pixels.
    if selection.default_pixel().first().is_some_and(|v| *v != 0.0) {
        return canvas;
    }
    // content_bounds orders raw tile coordinates by their differences. Reject coordinates
    // outside the pixel-addressable range before those differences can overflow.
    let valid = (i32::MIN / photocraft_geom::TILE_SIZE)..=(i32::MAX / photocraft_geom::TILE_SIZE);
    if selection.tiles().any(|(tile, _)| !valid.contains(&tile.tx) || !valid.contains(&tile.ty)) {
        return canvas;
    }
    selection.content_bounds().intersect(&canvas)
}

fn color_range(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "select.colorRange";
    const MAX_PIXELS: u64 = if cfg!(target_pointer_width = "32") { 1_000_000 } else { 8_000_000 };
    let bad = |msg: String| EngineError::BadParams { cmd: CMD.into(), msg };
    let preset = p.get("select").map_or(Some("sampledColors"), Value::as_str).ok_or_else(|| bad("`select` must be a string".into()))?.to_owned();
    for key in ["invert", "detectFaces", "sampleAllLayers", "localized"] {
        if let Some(value) = p.get(key) {
            if !value.is_boolean() {
                return Err(bad(format!("`{key}` must be a boolean")));
            }
        }
    }
    if let Some(value) = p.get("mode") {
        let mode = value.as_str().ok_or_else(|| bad("`mode` must be a string".into()))?;
        if !matches!(mode, "replace" | "add" | "subtract" | "intersect") {
            return Err(bad(format!("unknown selection mode `{mode}` (replace|add|subtract|intersect)")));
        }
    }
    if let Some(value) = p.get("fuzziness") {
        let max = if preset == "highlights" || preset == "midtones" || preset == "shadows" { 100.0 } else { 200.0 };
        if !value.as_f64().is_some_and(|n| n.is_finite() && (0.0..=max).contains(&n)) {
            return Err(bad(format!("`fuzziness` must be a finite number in 0..{max}")));
        }
    }
    if let Some(value) = p.get("range") {
        if !value.as_f64().is_some_and(|n| n.is_finite() && (0.0..=100.0).contains(&n)) {
            return Err(bad("`range` must be a finite number in 0..100".into()));
        }
    }
    for key in ["points", "subtractPoints"] {
        if let Some(value) = p.get(key) {
            let points = value.as_array().ok_or_else(|| bad(format!("`{key}` must be an array")))?;
            if points.len() > 10_000 {
                return Err(bad(format!("`{key}` cannot contain more than 10000 points")));
            }
        }
    }
    let invert = b(p, "invert", false);
    let selection_mode = checked_mode(p, CMD)?;
    let fuzziness = f(p, "fuzziness", 40.0).max(0.0);
    // Photoshop's Detect Faces needs a face detector, which there is none of yet (#4455).
    if b(p, "detectFaces", false) {
        return Err(bad("detectFaces: face detection isn't available yet; select without it".into()));
    }
    let state = s.active().cloned().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&state.doc);
    let layer = state.active_layer;
    let foreground = [s.tools.foreground[0], s.tools.foreground[1], s.tools.foreground[2]];
    let proof = s.color.proof(state.doc.id);
    let params = p.clone();
    // Parse the selected tonal preset before dispatch so invalid values fail at the command boundary.
    let tonal = if matches!(preset.as_str(), "highlights" | "midtones" | "shadows") {
        let level = |value: &Value| value.as_f64().filter(|value| (0.0..=255.0).contains(value)).map(|value| value as f32);
        let range = params.get("tonalRange");
        Some(match (preset.as_str(), range) {
            ("shadows", None) => (0.0, 65.0),
            ("highlights", None) => (190.0, 255.0),
            (_, None) => (105.0, 150.0),
            ("shadows", Some(value)) => (0.0, level(value).ok_or_else(|| bad(format!("tonalRange: want a level 0..255 (got {value})")))?),
            ("highlights", Some(value)) => (level(value).ok_or_else(|| bad(format!("tonalRange: want a level 0..255 (got {value})")))?, 255.0),
            (_, Some(value)) => value
                .as_array()
                .and_then(|values| match values.as_slice() {
                    [low, high] => Some((level(low)?, level(high)?)),
                    _ => None,
                })
                .filter(|(low, high)| low <= high)
                .ok_or_else(|| bad(format!("tonalRange: want [low, high] levels 0..255 (got {value})")))?,
        })
    } else {
        None
    };
    if !matches!(
        preset.as_str(),
        "sampledColors" | "reds" | "yellows" | "greens" | "cyans" | "blues" | "magentas" |
        "skinTones" | "highlights" | "midtones" | "shadows" | "outOfGamut"
    ) {
        return Err(bad(format!(
            "unknown select `{preset}` (sampledColors, reds, yellows, greens, cyans, blues, magentas, highlights, midtones, shadows, skinTones, outOfGamut)"
        )));
    }

    crate::jobs::run(
        s,
        "Color Range",
        true,
        move |ctx| {
            let area = if preset == "outOfGamut" { doc.bounds() } else { color_range_area(&doc, selection_mode) };
            let pixels = area.size().area();
            if pixels > MAX_PIXELS {
                return Err(EngineError::Other(format!(
                    "Color Range area exceeds this device's safe memory budget ({MAX_PIXELS} pixels); reduce the selected area or use a smaller image"
                )));
            }
            if area.is_empty() {
                return Ok((area, None));
            }
            let selection = ctx.stage(0.0, 1.0, "Color Range", |interrupt| {
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                let all_layers = b(&params, "sampleAllLayers", true);
                let mut mask = match preset.as_str() {
                    "sampledColors" => {
                        let (_, px) = sample_pixels_doc(&doc, layer, all_layers, Some(area))?;
                        let query = ColorRangeSamples::new_for_doc(&doc, layer, foreground, &params)?;
                        let width = area.width() as usize;
                        query.coverage_with_interrupt(
                            &px,
                            width,
                            1.0,
                            [area.x0 as f32, area.y0 as f32],
                            interrupt,
                        ).map_err(|_| EngineError::Cancelled)?
                    }
                    "reds" | "yellows" | "greens" | "cyans" | "blues" | "magentas" => {
                        let center = match preset.as_str() {
                            "reds" => 0.0,
                            "yellows" => 60.0,
                            "greens" => 120.0,
                            "cyans" => 180.0,
                            "blues" => 240.0,
                            _ => 300.0,
                        };
                        let (_, px) = sample_pixels_doc(&doc, layer, all_layers, Some(area))?;
                        color_range_map_chunks(&px, interrupt, |chunk| sel::hue_range(chunk, center))
                            .map_err(|_| EngineError::Cancelled)?
                    }
                    "skinTones" => {
                        let (_, px) = sample_pixels_doc(&doc, layer, all_layers, Some(area))?;
                        color_range_map_chunks(&px, interrupt, |chunk| sel::skin_tones(chunk, fuzziness.min(200.0)))
                            .map_err(|_| EngineError::Cancelled)?
                    }
                    "highlights" | "midtones" | "shadows" => {
                        let (low, high) = tonal.ok_or_else(|| bad("missing tonal range".into()))?;
                        let (_, px) = sample_pixels_doc(&doc, layer, all_layers, Some(area))?;
                        let tone_fuzziness = f(&params, "fuzziness", 20.0).max(0.0).min(100.0);
                        color_range_map_chunks(&px, interrupt, |chunk| {
                            sel::tone_range(chunk, low, high, (tone_fuzziness / 100.0) * 255.0)
                        }).map_err(|_| EngineError::Cancelled)?
                    }
                    "outOfGamut" => {
                        let cancelled = || interrupt.cancelled();
                        let progress = |fraction: f32| interrupt.progress(fraction * 0.9);
                        let gamut_interrupt = Interrupt::new(&cancelled, &progress);
                        let (mask, _) = crate::color_cmds::gamut_mask_with_interrupt(
                            &doc,
                            &proof.setup,
                            proof.gamut_threshold,
                            &gamut_interrupt,
                        )?;
                        interrupt.check().map_err(|_| EngineError::Cancelled)?;
                        interrupt.progress(0.9);
                        mask.into_iter().map(|value| f32::from(value) / 255.0).collect()
                    }
                    _ => return Err(bad(format!("unknown select `{preset}`"))),
                };
                if invert {
                    let total = mask.len().max(1);
                    for (index, value) in mask.iter_mut().enumerate() {
                        if index & 16_383 == 0 {
                            interrupt.check().map_err(|_| EngineError::Cancelled)?;
                            interrupt.progress(0.95 + 0.05 * index as f32 / total as f32);
                        }
                        *value = 1.0 - *value;
                    }
                }
                scope_color_range_with_interrupt(&mut mask, &doc, area, selection_mode, interrupt)
                    .map_err(|_| EngineError::Cancelled)?;
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                Ok(sel::combine(doc.selection.as_ref(), &mask, area, selection_mode))
            })?;
            Ok((area, selection))
        },
        move |s, (_area, selection)| {
            let selected = s.edit("Color Range", |doc, _| {
                doc.selection = selection;
                Ok(doc.selection.is_some())
            })?;
            Ok(json!({ "selected": selected }))
        },
    )
}
fn modify(s: &mut Session, p: &Value, op: &str) -> Result<Value> {
    // The dialogs' ranges (Photoshop's limits); anything else is refused, never clamped silently.
    let (min, max): (f32, f32) = match op {
        "border" => (1.0, 200.0),
        "feather" => (0.1, 1000.0),
        _ => (1.0, 500.0),
    };
    let radius = f(p, "radius", 1.0);
    if !(min..=max).contains(&radius) {
        return Err(EngineError::BadParams { cmd: format!("select.modify.{op}"), msg: format!("radius must be a number in {min}..{max}") });
    }
    let at_bounds = op == "border" || b(p, "applyAtCanvasBounds", false);
    let label: &'static str = match op {
        "expand" => "Expand Selection",
        "contract" => "Contract Selection",
        "border" => "Border Selection",
        "smooth" => "Smooth Selection",
        _ => "Feather Selection",
    };
    let op = op.to_owned();
    let state = s.active().cloned().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&state.doc);
    crate::jobs::run(
        s,
        label,
        true,
        move |ctx| {
            ctx.stage(0.0, 1.0, label, |interrupt| {
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                // Photoshop's Feather reaches ⌈3σ⌉ (σ = radius); the other operations reach ceil(r).
                let reach = if op == "feather" { sel::feather_reach(radius) } else { radius.ceil() as usize };
                let area = modify_window::area(&doc, reach as f32);
                if area.size().area() > MAX_MODIFY_PIXELS as u64 {
                    return Err(EngineError::BadParams {
                        cmd: format!("select.modify.{op}"),
                        msg: "the selected area is too large to modify on this device".into(),
                    });
                }
                let mask = sel::mask_from_surface(doc.selection.as_ref(), area);
                let (width, height) = (area.width() as usize, area.height() as usize);
                // A margin past the reach keeps the padded edge out of reach. A selection clear of
                // the canvas edge needs none: both readings agree there.
                let pad = if touches_edge(&mask, width, height, interrupt).map_err(|_| EngineError::Cancelled)? { reach.saturating_add(2) } else { 0 };
                let grown = |n: usize| pad.checked_mul(2).and_then(|p| n.checked_add(p));
                let (Some(padded_width), Some(padded_height)) = (grown(width), grown(height)) else {
                    return Err(EngineError::BadParams { cmd: format!("select.modify.{op}"), msg: "the selection is too large to modify".into() });
                };
                if padded_width.checked_mul(padded_height).is_none_or(|count| count > MAX_MODIFY_PIXELS) {
                    return Err(EngineError::BadParams { cmd: format!("select.modify.{op}"), msg: "the selection is too large to modify".into() });
                }
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                interrupt.progress(0.15);
                // Unpadded, the mask is used as-is: two serial full-canvas copies were most of a
                // 24 MP Feather or Smooth (#211).
                let padded = if pad == 0 { mask } else { pad_mask(&mask, width, height, pad, at_bounds, interrupt).map_err(|_| EngineError::Cancelled)? };
                let output = match op.as_str() {
                    "expand" => sel::expand_with_interrupt(&padded, padded_width, padded_height, radius, interrupt),
                    "contract" => sel::contract_with_interrupt(&padded, padded_width, padded_height, radius, interrupt),
                    "border" => sel::border_with_interrupt(&padded, padded_width, padded_height, radius, interrupt),
                    "smooth" => sel::smooth_with_interrupt(&padded, padded_width, padded_height, radius, interrupt),
                    _ => sel::feather_with_interrupt(&padded, padded_width, padded_height, radius, interrupt),
                }
                .map_err(|_| EngineError::Cancelled)?;
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                let output = if pad == 0 { output } else { crop_mask(&output, padded_width, pad, width, height, interrupt).map_err(|_| EngineError::Cancelled)? };
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                interrupt.progress(1.0);
                Ok((area, output))
            })
        },
        move |s, (area, output)| set_selection(s, label, area, output, SelectionMode::Replace),
    )
}

/// Maximum working mask area for Expand / Contract / Border / Smooth / Feather.
/// These filters keep multiple floating-point masks alive at once. On 32-bit phones, a 4 MP
/// ceiling keeps the temporary masks and the original document comfortably below address-space
/// pressure; 64-bit devices receive a larger but still bounded workspace.
const MAX_MODIFY_PIXELS: usize = if cfg!(target_pointer_width = "32") {
    4_000_000
} else {
    32_000_000
};

/// Whether any pixel on the outermost rows or columns of `m` (`w`×`h`) is selected.
fn touches_edge(m: &[f32], w: usize, h: usize, interrupt: &Interrupt) -> std::result::Result<bool, photocraft_raster::Cancelled> {
    if w == 0 || h == 0 { return Ok(false); }
    let row_selected = |y: usize| -> std::result::Result<bool, photocraft_raster::Cancelled> {
        let start = y.saturating_mul(w);
        let Some(row) = m.get(start..start.saturating_add(w)) else { return Ok(false) };
        for (x, value) in row.iter().enumerate() {
            if x & 4095 == 0 { interrupt.check().map_err(|_| photocraft_raster::Cancelled)?; }
            if *value > 0.0 { return Ok(true); }
        }
        Ok(false)
    };
    if row_selected(0)? || row_selected(h - 1)? { return Ok(true); }
    for y in 0..h {
        if y & 4095 == 0 { interrupt.check().map_err(|_| photocraft_raster::Cancelled)?; }
        if m.get(y * w).is_some_and(|value| *value > 0.0)
            || m.get(y * w + (w - 1)).is_some_and(|value| *value > 0.0)
        {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `m` (`w`×`h`) with a `pad`-pixel margin: unselected when `outside_empty`, else the nearest
/// edge pixel repeated (the selection continues past the canvas).
fn pad_mask(
    m: &[f32],
    w: usize,
    h: usize,
    pad: usize,
    outside_empty: bool,
    interrupt: &Interrupt,
) -> std::result::Result<Vec<f32>, photocraft_raster::Cancelled> {
    interrupt.check().map_err(|_| photocraft_raster::Cancelled)?;
    let pw = w + 2 * pad;
    let mut out = vec![0.0f32; pw * (h + 2 * pad)];
    if w == 0 || h == 0 {
        return Ok(out);
    }
    for (py, row) in out.chunks_exact_mut(pw).enumerate() {
        interrupt.check().map_err(|_| photocraft_raster::Cancelled)?;
        if outside_empty && !(pad..pad + h).contains(&py) { continue; }
        let y = py.saturating_sub(pad).min(h - 1);
        let (Some(src), Some((left, rest))) = (m.get(y * w..(y + 1) * w), row.split_at_mut_checked(pad)) else { continue };
        let Some((mid, right)) = rest.split_at_mut_checked(w) else { continue };
        for (index, destination) in mid.chunks_mut(4096).enumerate() {
            interrupt.check().map_err(|_| photocraft_raster::Cancelled)?;
            let start = index * 4096;
            let Some(source) = src.get(start..start + destination.len()) else { continue };
            destination.copy_from_slice(source);
        }
        if !outside_empty {
            left.fill(src.first().copied().unwrap_or(0.0));
            right.fill(src.last().copied().unwrap_or(0.0));
        }
    }
    Ok(out)
}

/// The `w`×`h` centre of a mask padded by `pad_mask`.
fn crop_mask(
    m: &[f32],
    pw: usize,
    pad: usize,
    w: usize,
    h: usize,
    interrupt: &Interrupt,
) -> std::result::Result<Vec<f32>, photocraft_raster::Cancelled> {
    let mut out = Vec::with_capacity(w.saturating_mul(h));
    for row in m.chunks_exact(pw.max(1)).skip(pad).take(h) {
        interrupt.check().map_err(|_| photocraft_raster::Cancelled)?;
        let Some(source) = row.get(pad..pad + w) else { continue };
        for chunk in source.chunks(4096) {
            interrupt.check().map_err(|_| photocraft_raster::Cancelled)?;
            out.extend_from_slice(chunk);
        }
    }
    Ok(out)
}

/// Pushes a pixel onto the grow frontier, reporting an allocation failure instead of aborting.
fn try_push(stack: &mut Vec<usize>, i: usize) -> Result<()> {
    crate::allocation::try_push(stack, i, "growing a selection")
}

/// Grow (contiguous) / Similar (anywhere): pixels whose colour lies within
/// tolerance of any selected pixel (indexed via ColorMatcher BVH).
fn grow_similar(s: &mut Session, p: &Value, contiguous: bool) -> Result<Value> {
    let cmd = if contiguous { "select.grow" } else { "select.similar" };
    let bad = |msg: String| EngineError::BadParams { cmd: cmd.into(), msg };
    let tolerance = match p.get("tolerance") {
        None => 32.0,
        Some(value) => value.as_f64().ok_or_else(|| bad("tolerance must be numeric".into()))? as f32,
    };
    if !tolerance.is_finite() || !(0.0..=255.0).contains(&tolerance) {
        return Err(bad("tolerance must be finite and between 0 and 255".into()));
    }
    let all_layers = match p.get("sampleAllLayers") {
        None => false,
        Some(value) => value.as_bool().ok_or_else(|| bad("sampleAllLayers must be a boolean".into()))?,
    };
    let tolerance = tolerance / 255.0;
    let state = s.active().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&state.doc);
    let layer = state.active_layer;
    let label = if contiguous { "Grow" } else { "Similar" };
    crate::jobs::run(
        s,
        label,
        true,
        move |ctx| {
            ctx.stage(0.0, 1.0, label, |interrupt| {
                let (area, pixels) = sample_pixels_doc(&doc, layer, all_layers, None)?;
                let (_, selected_mask) = current_mask(&doc);
                let matcher = sel::ColorMatcher::new(
                    pixels.iter().zip(&selected_mask).filter_map(|(pixel, coverage)| (*coverage >= 0.5).then_some(*pixel)),
                    tolerance,
                )
                .map_err(|message| EngineError::Other(message.into()))?;
                if matcher.is_empty() {
                    return Err(EngineError::Other("selection is empty".into()));
                }
                let (width, height) = (area.width() as usize, area.height() as usize);
                let mut out = crate::allocation::filled(selected_mask.len(), 0.0f32, "growing a selection")?;
                for (value, selected) in out.iter_mut().zip(&selected_mask) {
                    *value = if *selected >= 0.5 { 1.0 } else { 0.0 };
                }
                if contiguous {
                    // Frontier stack: only push selected pixels adjacent to at least one unselected pixel.
                    let mut stack: Vec<usize> = Vec::new();
                    let mut visited = 0usize;
                    for y in 0..height {
                        interrupt.check().map_err(|_| EngineError::Cancelled)?;
                        for x in 0..width {
                            let i = y * width + x;
                            if out[i] == 0.0 {
                                continue;
                            }
                            let has_unselected_neighbor =
                                (x > 0 && out[i - 1] == 0.0) || (x + 1 < width && out[i + 1] == 0.0) || (y > 0 && out[i - width] == 0.0) || (y + 1 < height && out[i + width] == 0.0);
                            if has_unselected_neighbor {
                                try_push(&mut stack, i)?;
                            }
                            visited += 1;
                            if visited & 8191 == 0 {
                                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                                interrupt.progress(0.15 * visited as f32 / (width.saturating_mul(height).max(1) as f32));
                            }
                        }
                    }
                    let mut expanded = 0usize;
                    while let Some(i) = stack.pop() {
                        if expanded & 1023 == 0 {
                            interrupt.check().map_err(|_| EngineError::Cancelled)?;
                            interrupt.progress(0.15 + 0.8 * expanded as f32 / (width.saturating_mul(height).max(1) as f32));
                        }
                        expanded += 1;
                        let (x, y) = (i % width, i / width);
                        let neighbors = [(x > 0).then(|| i - 1), (x + 1 < width).then(|| i + 1), (y > 0).then(|| i - width), (y + 1 < height).then(|| i + width)];
                        for j in neighbors.into_iter().flatten() {
                            if out[j] == 0.0 && matcher.matches(pixels[j]) {
                                out[j] = 1.0;
                                try_push(&mut stack, j)?;
                            }
                        }
                    }
                } else {
                    #[cfg(not(target_arch = "wasm32"))]
                    {
                        use rayon::prelude::*;
                        out.par_iter_mut().zip(pixels.par_iter()).for_each(|(value, pixel)| {
                            if !interrupt.cancelled() && *value == 0.0 && matcher.matches(*pixel) {
                                *value = 1.0;
                            }
                        });
                    }
                    #[cfg(target_arch = "wasm32")]
                    let total = out.len().max(1);
                    for (index, (value, pixel)) in out.iter_mut().zip(&pixels).enumerate() {
                        if index & 8191 == 0 {
                            interrupt.check().map_err(|_| EngineError::Cancelled)?;
                            interrupt.progress(index as f32 / total as f32);
                        }
                        if *value == 0.0 && matcher.matches(*pixel) {
                            *value = 1.0;
                        }
                    }
                }
                interrupt.check().map_err(|_| EngineError::Cancelled)?;
                interrupt.progress(1.0);
                Ok((area, out))
            })
        },
        move |s, (area, mask)| set_selection(s, label, area, mask, SelectionMode::Replace),
    )
}

fn lasso(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "select.lasso";
    const MAX_POINTS: usize = 10_000;
    let bad = |msg: String| EngineError::BadParams { cmd: CMD.into(), msg };
    let input = p.get("points").and_then(Value::as_array)
        .ok_or_else(|| bad("missing points array".into()))?;
    if input.len() < 3 || input.len() > MAX_POINTS {
        return Err(bad(format!("points must contain 3..{MAX_POINTS} samples")));
    }
    let mut pts = Vec::with_capacity(input.len());
    for point in input {
        let values = point.as_array().ok_or_else(|| bad("each point must be an [x, y] array".into()))?;
        if values.len() < 2 {
            return Err(bad("each point must contain x and y".into()));
        }
        let x = values[0].as_f64().ok_or_else(|| bad("point x must be numeric".into()))?;
        let y = values[1].as_f64().ok_or_else(|| bad("point y must be numeric".into()))?;
        if !x.is_finite() || !y.is_finite()
            || x.abs() > crate::brush_cmds::MAX_COORD
            || y.abs() > crate::brush_cmds::MAX_COORD
        {
            return Err(bad("point coordinates must be finite and within ±1000000".into()));
        }
        pts.push((x as f32, y as f32));
    }
    // The History step is named after the tool: the Polygonal Lasso sends `polygonal` (Photoshop).
    // The Patch and Content-Aware Move tools draw with this command and send their own name as
    // `historyName`, so the plain Lasso tool keeps "Lasso".
    // A bad name is refused even when `polygonal` picks the step's name.
    if let Some(value) = p.get("polygonal") {
        if !value.is_boolean() {
            return Err(bad("polygonal must be a boolean".into()));
        }
    }
    let named = match p.get("historyName") {
        None | Some(Value::Null) => None,
        Some(Value::String(n)) if history_name(n).is_some() => history_name(n),
        Some(_) => {
            let msg = "historyName must be 1-64 characters with a visible one, and no control, line-break or hidden format characters";
            return Err(EngineError::BadParams { cmd: "select.lasso".into(), msg: msg.into() });
        }
    };
    let step = if b(p, "polygonal", false) { "Polygonal Lasso" } else { named.unwrap_or("Lasso") };
    polygon_selection(s, "select.lasso", step, &pts, p)
}

/// The History step name for `historyName` `n`: refused when it has a control or line-break
/// character anywhere; otherwise without its invisible end padding (see
/// [`photocraft_plugins::manifest::trim_name`]), so a name that looks like "Patch Tool" is "Patch Tool",
/// and then held to the plug-in menu-label rule.
fn history_name(n: &str) -> Option<&str> {
    if n.chars().any(|c| c.is_control() || matches!(c, '\u{2028}' | '\u{2029}')) {
        return None;
    }
    let t = photocraft_plugins::manifest::trim_name(n);
    photocraft_plugins::manifest::printable_name(t).then_some(t)
}

/// Selects the polygon `pts` with the lasso tools' `mode`, `antiAlias` and `feather` params, as
/// one history step called `label`.
pub(crate) fn polygon_selection(s: &mut Session, cmd: &str, label: &str, pts: &[(f32, f32)], p: &Value) -> Result<Value> {
    let selection_mode = checked_mode(p, cmd)?;
    if let Some(value) = p.get("antiAlias") {
        if !value.is_boolean() {
            return Err(EngineError::BadParams { cmd: cmd.into(), msg: "antiAlias must be a boolean".into() });
        }
    }
    let feather = match p.get("feather") {
        None => 0.0,
        Some(value) => value.as_f64().ok_or_else(|| EngineError::BadParams {
            cmd: cmd.into(), msg: "feather must be numeric".into(),
        })? as f32,
    };
    // Select › Modify › Feather's range.
    if !(0.0..=1000.0).contains(&feather) {
        return Err(EngineError::BadParams { cmd: cmd.into(), msg: "feather must be a number in 0..1000".into() });
    }
    let area = s.active().ok_or(EngineError::NoDocument)?.doc.bounds();
    if feather > 0.0 {
        let (mut lo, mut hi) = ((f32::INFINITY, f32::INFINITY), (f32::NEG_INFINITY, f32::NEG_INFINITY));
        for &(x, y) in pts {
            if x.is_finite() && y.is_finite() {
                lo = (lo.0.min(x), lo.1.min(y));
                hi = (hi.0.max(x), hi.1.max(y));
            }
        }
        let bounds = if lo.0 <= hi.0 && lo.1 <= hi.1 {
            Rect::new(lo.0.floor() as i32, lo.1.floor() as i32, hi.0.ceil() as i32, hi.1.ceil() as i32)
        } else {
            Rect::EMPTY
        };
        let window = feather_window(bounds, area, feather);
        let mask = sel::polygon_window(pts, area, window, b(p, "antiAlias", true));
        let mask = sel::feather(&mask, window.width() as usize, window.height() as usize, feather);
        let selected = s.edit(label, |doc, _| {
            doc.selection = combine_band(doc.selection.as_ref(), &mask, window, selection_mode);
            Ok(doc.selection.is_some())
        })?;
        return Ok(json!({ "selected": selected }));
    }
    // Only the rows the polygon spans (#4532): rows outside it are empty, and full-width rows
    // keep `polygon`'s coverage bit-identical (its x arithmetic is relative to the area's left
    // edge; its y samples are whole rows plus the same sub-row fractions).
    let band = polygon_rows(pts, area);
    let mask = sel::polygon(pts, band, b(p, "antiAlias", true));
    let selected = s.edit(label, |doc, _| {
        doc.selection = combine_band(doc.selection.as_ref(), &mask, band, selection_mode);
        Ok(doc.selection.is_some())
    })?;
    Ok(json!({ "selected": selected }))
}

/// The full-width rows of `area` that points `pts` span (empty when none are finite).
fn polygon_rows(pts: &[(f32, f32)], area: Rect) -> Rect {
    let ys = pts.iter().map(|p| p.1).filter(|y| y.is_finite());
    let (lo, hi) = ys.fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), y| (lo.min(y), hi.max(y)));
    if lo > hi {
        return Rect::EMPTY;
    }
    let clamp = |v: f32| v.clamp(area.y0 as f32, area.y1 as f32) as i32;
    let (y0, y1) = (clamp(lo.floor()), clamp(hi.ceil() + 1.0));
    if y0 >= y1 { Rect::EMPTY } else { Rect::new(area.x0, y0, area.x1, y1) }
}

/// [`sel::combine`] of a mask covering only `band` (zero elsewhere), giving exactly what the
/// whole-canvas combine gives: Replace and Intersect are empty outside the band, and Add and
/// Subtract keep the old selection there.
pub(crate) fn combine_band(old: Option<&Surface>, mask: &[f32], band: Rect, m: SelectionMode) -> Option<Surface> {
    sel::combine_band(old, mask, band, m)
}

/// Keep dense feather masks local to the drawn shape. Clip before inflating: pixels outside
/// the canvas never contribute to the original full-canvas blur, even near a canvas edge.
pub(crate) fn feather_window(bounds: Rect, canvas: Rect, feather: f32) -> Rect {
    let bounds = bounds.intersect(&canvas);
    if bounds.is_empty() {
        return Rect::EMPTY;
    }
    let reach = i32::try_from(sel::feather_reach(feather)).unwrap_or(i32::MAX);
    bounds.inflate(reach.saturating_add(1)).intersect(&canvas)
}

macro_rules! spec {
    ($id:literal, $label:literal, [$($m:literal),*], $params:literal, $en:expr, $run:expr) => {
        CommandSpec { id: $id, label: $label, menu: &[$($m),*], shortcut: None, params: $params, enabled: $en, run: $run, journal: true }
    };
}

/// Selection command specs.
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec!(
            "select.magicWand",
            "Magic Wand",
            [],
            r##"{"x":px,"y":px,"tolerance":0..255=32,"contiguous":bool=true,"antiAlias":bool=true,"sampleAllLayers":bool=false,"mode":"replace|add|subtract|intersect"="replace"} (samples the visible alpha, Quick Mask, or layer mask when that is the picture)"##,
            has_doc,
            magic_wand
        ),
        spec!(
            "select.brush",
            "Selection Brush",
            [],
            r##"{"points":[[x,y,pressure?],…],"size":0.5..10000=32,"hardness":0..1=0.8,"opacity":0..1=1,"mode":"replace|add|subtract|intersect"="replace"}"##,
            has_doc,
            selection_brush
        ),
        spec!(
            "select.colorRange",
            "Color Range…",
            ["Select"],
            r##"{"select":"sampledColors|reds|yellows|greens|cyans|blues|magentas|highlights|midtones|shadows|skinTones|outOfGamut"="sampledColors","color":"#rrggbb"=foreground,"colors":["#rrggbb",…]?,"points":[[x,y],…]? (eyedropper samples),"subtractPoints":[[x,y],…]? (minus eyedropper),"order":["+"|"-",…]? (click order of points and subtractPoints; default all points first),"fuzziness":0..200=40 (tones: 0..100 %=20),"detectFaces":bool=false (not available yet: refused),"localized":bool=false,"range":0..100=100 (% of the longer side),"tonalRange":level|[lo,hi] (shadows 65, highlights 190, midtones [105,150]),"invert":bool=false,"sampleAllLayers":bool=true,"mode":"replace|add|subtract|intersect"="replace"}"##,
            has_doc,
            color_range
        ),
        spec!("select.modify.border", "Border…", ["Select", "Modify"], r##"{"radius":1..200=1}"##, has_selection, |s, p| modify(s, p, "border")),
        spec!("select.modify.smooth", "Smooth…", ["Select", "Modify"], r##"{"radius":1..500=1,"applyAtCanvasBounds":bool=false}"##, has_selection, |s, p| {
            modify(s, p, "smooth")
        }),
        spec!("select.modify.expand", "Expand…", ["Select", "Modify"], r##"{"radius":1..500=1,"applyAtCanvasBounds":bool=false}"##, has_selection, |s, p| {
            modify(s, p, "expand")
        }),
        spec!(
            "select.modify.contract",
            "Contract…",
            ["Select", "Modify"],
            r##"{"radius":1..500=1,"applyAtCanvasBounds":bool=false}"##,
            has_selection,
            |s, p| modify(s, p, "contract")
        ),
        spec!(
            "select.modify.feather",
            "Feather…",
            ["Select", "Modify"],
            r##"{"radius":0.1..1000=1,"applyAtCanvasBounds":bool=false}"##,
            has_selection,
            |s, p| modify(s, p, "feather")
        ),
        spec!("select.grow", "Grow", ["Select"], r##"{"tolerance":0..255=32,"sampleAllLayers":bool=false}"##, has_selection, |s, p| grow_similar(s, p, true)),
        spec!("select.similar", "Similar", ["Select"], r##"{"tolerance":0..255=32,"sampleAllLayers":bool=false}"##, has_selection, |s, p| grow_similar(
            s, p, false
        )),
        spec!(
            "select.lasso",
            "Lasso",
            [],
            r##"{"points":[[x,y],…],"mode":"replace|add|subtract|intersect"="replace","antiAlias":bool=true,"feather":px=0,"polygonal":bool=false,"historyName"?:text (1..64 characters with a visible one, no control, line-break or hidden format characters, invisible padding at the ends (spaces, joiners, fillers, blank Braille and other default-ignorable blanks, and selectors cut off by them) trimmed; the History step name when a tool other than the Lasso draws it, e.g. "Patch Tool"; default "Lasso")}"##,
            has_doc,
            lasso
        ),
    ]
}

#[cfg(test)]
mod tests;
