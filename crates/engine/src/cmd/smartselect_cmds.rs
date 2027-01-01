//! Smart selection commands: Quick Selection, Object Selection, Select Subject, Select and Mask
//! (Refine Edge) and Focus Area. The algorithms live in `photocraft_algo::segment` and
//! `photocraft_algo::matting`; these commands pick the pixels to analyse (active layer or
//! composite), run them, and store the result as the selection (or a mask / new layer).

use photocraft_algo::matting::{self, RefineParams};
use photocraft_algo::segment::{Sampler, SurfaceSampler, focus, grabcut, quick, subject};
use photocraft_algo::selection::{Region, SelectionMode, combine_region};
use photocraft_doc::{Document, Layer, LayerContent, LayerId, LayerMask};
use photocraft_geom::Rect;
use serde_json::{Value, json};

use crate::commands::CommandSpec;
use crate::select_mask_edits;
use crate::{EngineError, Result, Session};

fn has_doc(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document open".into())
}
fn has_selection_or_mask(s: &Session) -> std::result::Result<(), String> {
    let d = s.active().ok_or_else(|| "no document open".to_string())?;
    if d.doc.selection.is_some() {
        return Ok(());
    }
    if let Some(l) = d.active_layer.and_then(|id| d.doc.layer(id))
        && l.mask.is_some()
    {
        return Ok(());
    }
    Err("no selection or layer mask".into())
}

fn f(p: &Value, k: &str, d: f32) -> f32 {
    p.get(k).and_then(Value::as_f64).map_or(d, |v| v as f32)
}
fn b(p: &Value, k: &str, d: bool) -> bool {
    p.get(k).and_then(Value::as_bool).unwrap_or(d)
}
fn mode(p: &Value, default: &str) -> SelectionMode {
    let m = p.get("mode").and_then(Value::as_str).unwrap_or(default);
    SelectionMode::parse(if m == "new" { "replace" } else { m })
}
fn bad(cmd: &str, msg: &str) -> EngineError {
    EngineError::BadParams { cmd: cmd.into(), msg: msg.into() }
}

/// Composite of all visible layers.
struct CompositeSampler<'a>(&'a Document);

impl Sampler for CompositeSampler<'_> {
    fn rgba(&self, r: Rect) -> Vec<[f32; 4]> {
        photocraft_compose::render(self.0, r).into_px()
    }
}

/// Runs `f` with a sampler over the active layer (or the composite with `all_layers`, or when the
/// active layer has no pixels).
fn with_sampler<R>(s: &Session, all_layers: bool, f: impl FnOnce(&dyn Sampler, &Document) -> R) -> Result<R> {
    let d = s.active().ok_or(EngineError::NoDocument)?;
    Ok(with_doc_sampler(&d.doc, d.active_layer, all_layers, f))
}

/// Runs `f` with a sampler over `layer`'s pixels in `doc` (or the composite with `all_layers`, or
/// when the layer has no pixels).
pub(crate) fn with_doc_sampler<R>(doc: &Document, layer: Option<LayerId>, all_layers: bool, f: impl FnOnce(&dyn Sampler, &Document) -> R) -> R {
    match (all_layers, layer.and_then(|id| doc.layer(id)).and_then(Layer::surface)) {
        (false, Some(surf)) => f(&SurfaceSampler(surf), doc),
        _ => f(&CompositeSampler(doc), doc),
    }
}

/// Stores `region` combined with the current selection by `m` as one history step.
/// Finding nothing never destroys work: the selection (and history) is left alone and the
/// caller gets `changed: false`, whatever the mode. (Select Subject and Object Selection run
/// heuristics that often find nothing on busy photos; clearing the selection then looks like
/// a dead button.)
fn apply(s: &mut Session, label: &str, region: Option<&Region>, m: SelectionMode) -> Result<Value> {
    if region.is_none() {
        // Nothing found: leave the selection (and history) alone.
        let selected = s.active().ok_or(EngineError::NoDocument)?.doc.selection.is_some();
        return Ok(json!({ "selected": selected, "changed": false }));
    }
    let bbox = region.map(|r| r.bbox);
    let selected = s.edit(label, |doc, _| {
        doc.selection = combine_region(doc.selection.as_ref(), region, m);
        Ok(doc.selection.is_some())
    })?;
    Ok(json!({ "selected": selected, "changed": true, "bounds": bbox.map(|r| [r.x0, r.y0, r.width() as i32, r.height() as i32]) }))
}

fn points(p: &Value, cmd: &str) -> Result<Vec<(f32, f32)>> {
    const MAX_POINTS: usize = 100_000;
    let bad = |message: &str| bad(cmd, message);
    let input = p.get("points").and_then(Value::as_array).ok_or_else(|| bad("points must be an array"))?;
    if input.is_empty() || input.len() > MAX_POINTS {
        return Err(bad("points must contain 1..100000 samples"));
    }
    input.iter().map(|point| {
        let pair = point.as_array().filter(|values| values.len() == 2)
            .ok_or_else(|| bad("each point must be an [x, y] pair"))?;
        let (x, y) = (pair[0].as_f64().ok_or_else(|| bad("point x must be numeric"))?,
                      pair[1].as_f64().ok_or_else(|| bad("point y must be numeric"))?);
        if !x.is_finite() || !y.is_finite() || x.abs() > crate::brush_cmds::MAX_COORD || y.abs() > crate::brush_cmds::MAX_COORD {
            return Err(bad("point coordinates must be finite and within ±1000000"));
        }
        Ok((x as f32, y as f32))
    }).collect()
}

fn checked_mode(p: &Value, cmd: &str, default: &str) -> Result<SelectionMode> {
    let name = match p.get("mode") {
        None => default,
        Some(Value::String(name)) if matches!(name.as_str(), "new" | "replace" | "add" | "subtract" | "intersect") => name,
        Some(_) => return Err(bad(cmd, "mode must be replace|add|subtract|intersect")),
    };
    Ok(SelectionMode::parse(if name == "new" { "replace" } else { name }))
}

fn checked_bool(p: &Value, key: &str, default: bool, cmd: &str) -> Result<bool> {
    match p.get(key) {
        None => Ok(default),
        Some(value) => value.as_bool().ok_or_else(|| bad(cmd, &format!("{key} must be a boolean"))),
    }
}

fn checked_number(p: &Value, key: &str, default: f32, min: f32, max: f32, cmd: &str) -> Result<f32> {
    let value = match p.get(key) {
        None => default,
        Some(value) => value.as_f64().ok_or_else(|| bad(cmd, &format!("{key} must be numeric")))? as f32,
    };
    if !value.is_finite() || !(min..=max).contains(&value) {
        return Err(bad(cmd, &format!("{key} must be finite and between {min} and {max}")));
    }
    Ok(value)
}

/// Auto-Enhance for Quick Selection: a light edge refinement that flows the edge towards image
/// edges and removes blockiness.
const ENHANCE: RefineParams = RefineParams { radius: 4.0, smart_radius: true, smooth: 15.0, feather: 0.0, contrast: 25.0, shift_edge: 0.0 };

/// Expands a selection around sampled points using image gradients, optionally enhancing edges.
fn quick_selection(s: &mut Session, p: &Value) -> Result<Value> {
    let pts = points(p, "select.quick")?;
    let size = checked_number(p, "size", 30.0, 1.0, 5000.0, "select.quick")?;
    let m = checked_mode(p, "select.quick", "add")?;
    let enhance = checked_bool(p, "enhanceEdge", false, "select.quick")?;
    let all_layers = checked_bool(p, "sampleAllLayers", false, "select.quick")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&d.doc);
    let layer = d.active_layer;
    crate::jobs::run(
        s,
        "Quick Selection",
        true,
        move |ctx| {
            let region = with_doc_sampler(&doc, layer, all_layers, |sampler, source| {
                let canvas = source.bounds();
                let Some(found) = ctx.stage(0.0, if enhance { 0.78 } else { 1.0 }, "Quick Selection", |interrupt| {
                    quick::quick_select_with_interrupt(sampler, canvas, &pts, size, interrupt).map_err(|_| EngineError::Cancelled)
                })? else {
                    return Ok(None);
                };
                let surface = matting::region_surface(&found);
                if enhance {
                    ctx.stage(0.78, 1.0, "Refining selection edge", |interrupt| {
                        matting::refine_surface_with_interrupt(sampler, &surface, canvas, &ENHANCE, None, interrupt)
                            .map_err(|error| EngineError::Other(error.to_string()))
                    })
                } else {
                    Ok(Some(surface))
                }
            })?;
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            Ok(region)
        },
        move |s, region| {
            let Some(region) = region else { return apply(s, "Quick Selection", None, m) };
            let bounds = region.content_bounds();
            let selected = s.edit("Quick Selection", |doc, _| {
                let empty = photocraft_raster::Surface::new(photocraft_color::PixelFormat::GRAY8);
                let old = doc.selection.as_ref().unwrap_or(&empty);
                let area = old.content_bounds().union(&bounds).intersect(&doc.bounds());
                let out = match m {
                    SelectionMode::Replace => region.clone(),
                    SelectionMode::Add => photocraft_algo::selection::combine_sparse(old, &region, area, f32::max),
                    SelectionMode::Subtract => photocraft_algo::selection::combine_sparse(old, &region, area, |a, b| (a - b).max(0.0)),
                    SelectionMode::Intersect => photocraft_algo::selection::combine_surfaces(old, &region, area, f32::min),
                };
                doc.selection = (!out.content_bounds().is_empty()).then_some(out);
                Ok(doc.selection.is_some())
            })?;
            Ok(json!({"selected": selected, "changed": true, "bounds": [bounds.x0, bounds.y0, bounds.width(), bounds.height()]}))
        },
    )
}

fn rect_param(p: &Value, cmd: &str) -> Result<Option<Rect>> {
    let Some(value) = p.get("rect") else { return Ok(None) };
    let bad_rect = || bad(cmd, "rect must be [x, y, width, height] with finite coordinates");
    let a = value.as_array().filter(|a| a.len() == 4).ok_or_else(bad_rect)?;
    let v = a.iter().map(|value| value.as_f64().filter(|v| v.is_finite()).ok_or_else(bad_rect))
        .collect::<Result<Vec<_>>>()?;
    let (x, y, w, h) = (v[0], v[1], v[2], v[3]);
    let (x0, x1) = (x.min(x + w), x.max(x + w));
    let (y0, y1) = (y.min(y + h), y.max(y + h));
    if [x0, x1, y0, y1].iter().any(|v| v.abs() > crate::brush_cmds::MAX_COORD) {
        return Err(bad_rect());
    }
    Ok(Some(Rect::new(x0.floor() as i32, y0.floor() as i32, x1.ceil() as i32, y1.ceil() as i32)))
}

fn point_param(p: &Value, cmd: &str) -> Result<Option<(f32, f32)>> {
    let Some(value) = p.get("point") else { return Ok(None) };
    let bad_point = || bad(cmd, "point must be [x, y] with finite coordinates within ±1000000");
    let a = value.as_array().filter(|a| a.len() == 2).ok_or_else(bad_point)?;
    let (x, y) = (a[0].as_f64().ok_or_else(bad_point)?, a[1].as_f64().ok_or_else(bad_point)?);
    if !x.is_finite() || !y.is_finite() || x.abs() > crate::brush_cmds::MAX_COORD || y.abs() > crate::brush_cmds::MAX_COORD {
        return Err(bad_point());
    }
    Ok(Some((x as f32, y as f32)))
}

/// The layer [`with_doc_sampler`] samples for `layer` / `all_layers`: `None` = the composite.
pub fn sampled_target(doc: &Document, layer: Option<LayerId>, all_layers: bool) -> Option<LayerId> {
    layer.filter(|id| !all_layers && doc.layer(*id).and_then(Layer::surface).is_some())
}

/// Object Finder (#4087): the object Object Selection would select at document point `(x, y)`,
/// sampling `layer` (or the composite). Pure, so the UI can run it on a worker thread while the
/// pointer hovers; `select.object` with `"point"` commits the same result.
pub fn find_object(doc: &Document, layer: Option<LayerId>, all_layers: bool, x: f32, y: f32) -> Option<Region> {
    with_doc_sampler(doc, layer, all_layers, |smp, doc| grabcut::object_at(smp, doc.bounds(), x, y, grabcut::OBJECT_AT_WORK_PX))
}

/// Most objects remembered by [`ObjectFinderCache`].
pub const OBJECT_FINDER_ENTRIES: usize = 12;

/// Object Finder results for one document's pixels (#4087): hovering over an object already
/// found, or clicking it, answers at once. Keyed like [`SubjectCache`] (valid while the pixels
/// are the same, the document held weakly) plus the sampled layer; a lookup hits any cached
/// object that covers the point, so one computation serves the whole object.
#[derive(Debug, Default)]
pub struct ObjectFinderCache {
    doc: std::sync::Weak<Document>,
    doc_id: Option<photocraft_doc::DocId>,
    target: Option<LayerId>,
    regions: Vec<std::sync::Arc<Region>>,
}

impl ObjectFinderCache {
    fn valid(&self, doc: &Document, target: Option<LayerId>) -> bool {
        self.doc_id == Some(doc.id) && self.target == target && self.doc.upgrade().is_some_and(|old| crate::layer_multi_cmds::same_pixels(&old, doc))
    }

    /// A cached object of `doc` (sampling `target`) covering `(x, y)`.
    pub fn lookup(&self, doc: &Document, target: Option<LayerId>, x: f32, y: f32) -> Option<std::sync::Arc<Region>> {
        if !x.is_finite() || !y.is_finite() || !self.valid(doc, target) {
            return None;
        }
        let (px, py) = (x.floor() as i32, y.floor() as i32);
        self.regions.iter().find(|r| r.at(px, py) >= 0.5).cloned()
    }

    /// Remembers `region`, found in `doc` sampling `target`. A different document or pixels
    /// start over; the oldest object is dropped beyond [`OBJECT_FINDER_ENTRIES`].
    pub fn insert(&mut self, doc: &std::sync::Arc<Document>, target: Option<LayerId>, region: std::sync::Arc<Region>) {
        if !self.valid(doc, target) {
            self.regions.clear();
        }
        self.doc = std::sync::Arc::downgrade(doc);
        self.doc_id = Some(doc.id);
        self.target = target;
        if self.regions.len() >= OBJECT_FINDER_ENTRIES {
            self.regions.remove(0);
        }
        self.regions.push(region);
    }

    /// Number of remembered objects.
    pub fn len(&self) -> usize {
        self.regions.len()
    }

    /// Whether nothing is remembered.
    pub fn is_empty(&self) -> bool {
        self.regions.is_empty()
    }

    /// Forget the results if they were computed from the document `id` (it is closing).
    pub(crate) fn forget_doc(&mut self, id: photocraft_doc::DocId) {
        if self.doc_id == Some(id) {
            *self = Self::default();
        }
    }

    /// Follows `doc` past a selection-only edit (same pixels), so the next lookup still hits.
    fn follow(&mut self, doc: &std::sync::Arc<Document>) {
        if self.doc_id == Some(doc.id) && self.doc.upgrade().is_some_and(|old| crate::layer_multi_cmds::same_pixels(&old, doc)) {
            self.doc = std::sync::Arc::downgrade(doc);
        }
    }
}

/// Object Selection samples only the active layer by default: when that layer has no pixels in
/// `area`, say so instead of quietly finding nothing (#5246; scripts often add an empty layer
/// above the photo first).
fn check_sampled_pixels(doc: &Document, layer: Option<LayerId>, all_layers: bool, area: Rect) -> Result<()> {
    match empty_sampled_area(doc, layer, all_layers, area) {
        Some(msg) => Err(bad("select.object", &format!("{msg}; set \"sampleAllLayers\": true or select a layer with pixels"))),
        None => Ok(()),
    }
}

/// Why sampling `layer` (unless `all_layers`) can find nothing in `area`: the layer is empty, or has no pixels there.
/// `None` = there is something to sample. The click path reports it as an error, the Object Finder hover as a hint.
pub fn empty_sampled_area(doc: &Document, layer: Option<LayerId>, all_layers: bool, area: Rect) -> Option<&'static str> {
    let surf = sampled_target(doc, layer, all_layers).and_then(|id| doc.layer(id)).and_then(Layer::surface)?;
    if !surf.content_bounds().intersect(&area).is_empty() {
        return None;
    }
    Some(if surf.content_bounds().is_empty() { "the active layer is empty" } else { "the active layer has no pixels in that area" })
}

/// `select.object` with `"point"`: the Object Finder's object under the point (cached).
fn object_at_point(s: &mut Session, p: &Value, (x, y): (f32, f32)) -> Result<Value> {
    let all_layers = checked_bool(p, "sampleAllLayers", false, "select.object")?;
    let selection_mode = checked_mode(p, "select.object", "replace")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    check_sampled_pixels(&d.doc, d.active_layer, all_layers, Rect::from_xywh(x.floor() as i32, y.floor() as i32, 1, 1))?;
    let target = sampled_target(&d.doc, d.active_layer, all_layers);
    if let Some(region) = s.object_finder.lookup(&d.doc, target, x, y) {
        let out = apply(s, "Object Selection", Some(&region), selection_mode)?;
        if let Some(active) = s.active() {
            let doc = std::sync::Arc::clone(&active.doc);
            s.object_finder.follow(&doc);
        }
        return Ok(out);
    }

    // A cache miss can require repeated, finer GrabCut passes over a large document.
    // Run it as a cancellable job so a tap does not freeze the UI on older phones.
    let doc = std::sync::Arc::clone(&d.doc);
    let doc_for_apply = std::sync::Arc::clone(&doc);
    let layer = d.active_layer;
    crate::jobs::run(
        s,
        "Object Selection",
        true,
        move |ctx| {
            let found = with_doc_sampler(&doc, layer, all_layers, |sampler, source| {
                ctx.stage(0.0, 1.0, "Object Selection", |interrupt| {
                    grabcut::object_at_with(sampler, source.bounds(), x, y, grabcut::OBJECT_AT_WORK_PX, interrupt)
                        .map_err(|_| EngineError::Cancelled)
                })
            })?;
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            Ok(found.map(std::sync::Arc::new))
        },
        move |s, region| {
            if let Some(region) = &region {
                s.object_finder.insert(&doc_for_apply, target, std::sync::Arc::clone(region));
            }
            let out = apply(s, "Object Selection", region.as_deref(), selection_mode)?;
            if let Some(active) = s.active() {
                let updated = std::sync::Arc::clone(&active.doc);
                s.object_finder.follow(&updated);
            }
            Ok(out)
        },
    )
}

fn object_selection(s: &mut Session, p: &Value) -> Result<Value> {
    let point = point_param(p, "select.object")?;
    if p.get("rect").is_none() {
        if let Some(pt) = point {
            return object_at_point(s, p, pt);
        }
    }
    let rect = rect_param(p, "select.object")?.ok_or_else(|| bad("select.object", "needs \"rect\": [x, y, w, h] or \"point\": [x, y]"))?;
    let all_layers = checked_bool(p, "sampleAllLayers", false, "select.object")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    check_sampled_pixels(&d.doc, d.active_layer, all_layers, rect)?;
    let doc = std::sync::Arc::clone(&d.doc);
    let layer = d.active_layer;
    let selection_mode = checked_mode(p, "select.object", "replace")?;
    crate::jobs::run(
        s,
        "Object Selection",
        true,
        move |ctx| {
            let region = with_doc_sampler(&doc, layer, all_layers, |sampler, source| {
                ctx.stage(0.0, 1.0, "Object Selection", |interrupt| {
                    grabcut::object_select_with(sampler, source.bounds(), rect, 160_000, interrupt)
                        .map_err(|_| EngineError::Cancelled)
                })
            })?;
            Ok(region)
        },
        move |s, region| apply(s, "Object Selection", region.as_ref(), selection_mode),
    )
}

/// Select Subject's last result (#2865), so running it again on unchanged pixels answers at
/// once instead of recomputing superpixels, saliency and GrabCut (P29). Keyed by the pixels it
/// was computed from: valid while [`same_pixels`](crate::layer_multi_cmds::same_pixels) (a
/// tile-pointer comparison) holds against that document, so selection-only edits such as
/// Deselect keep it. One entry per session; the document is held weakly, so the cache never
/// keeps a closed or edited document's tiles alive (the session also drops it on pixel edits
/// and when its document closes). Its memory is the mask: one byte per pixel of its bounds.
#[derive(Debug, Default)]
pub struct SubjectCache {
    doc: std::sync::Weak<Document>,
    doc_id: Option<photocraft_doc::DocId>,
    /// The sampled layer; `None` = the composite.
    target: Option<LayerId>,
    region: Option<std::sync::Arc<Region>>,
}

impl SubjectCache {
    /// Forget the result if it was computed from the document `id` (it is closing).
    pub(crate) fn forget_doc(&mut self, id: photocraft_doc::DocId) {
        if self.doc_id == Some(id) {
            *self = Self::default();
        }
    }
}

fn select_subject(s: &mut Session, p: &Value) -> Result<Value> {
    // The selected layer's pixels; the composite only when no pixel layer is selected.
    let all_layers = checked_bool(p, "sampleAllLayers", false, "select.subject")?;
    let selection_mode = checked_mode(p, "select.subject", "replace")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    // What `with_doc_sampler` samples: the active layer's pixels, else the composite.
    let layer = d.active_layer;
    let target = layer.filter(|id| !all_layers && d.doc.layer(*id).and_then(Layer::surface).is_some());
    let cache = &s.subject_cache;
    let hit = cache.target == target && cache.doc.upgrade().is_some_and(|old| crate::layer_multi_cmds::same_pixels(&old, &d.doc));
    if hit {
        let region = cache.region.clone();
        let out = apply(s, "Select Subject", region.as_deref(), selection_mode)?;
        // Follow the document past the selection edit just made (same pixels), so a short history
        // dropping the older state doesn't turn the next repeat into a miss.
        if let Some(d) = s.active()
            && s.subject_cache.doc_id == Some(d.doc.id)
            && s.subject_cache.doc.upgrade().is_some_and(|old| crate::layer_multi_cmds::same_pixels(&old, &d.doc))
        {
            s.subject_cache.doc = std::sync::Arc::downgrade(&d.doc);
        }
        return Ok(out);
    }

    // Select Subject is substantially heavier than a point selection. Run it as a cancellable job
    // on native platforms; the job manager runs it inline on cooperative / wasm sessions.
    // Keep the document snapshot immutable while the working-resolution saliency and GrabCut
    // passes execute, and only publish the selection after the job succeeds.
    let doc = std::sync::Arc::clone(&d.doc);
    crate::jobs::run(
        s,
        "Select Subject",
        true,
        move |ctx| {
            let region = with_doc_sampler(&doc, layer, all_layers, |sampler, source| {
                ctx.stage(0.0, 1.0, "Select Subject", |ctl| {
                    subject::select_subject_with(sampler, source.bounds(), ctl).map_err(|_| EngineError::Cancelled)
                })
            })?;
            Ok(region.map(std::sync::Arc::new))
        },
        move |s, region| {
            let out = apply(s, "Select Subject", region.as_deref(), selection_mode)?;
            if let Some(d) = s.active() {
                s.subject_cache = SubjectCache {
                    doc: std::sync::Arc::downgrade(&d.doc),
                    doc_id: Some(d.doc.id),
                    target,
                    region,
                };
            }
            Ok(out)
        },
    )
}

fn focus_area(s: &mut Session, p: &Value) -> Result<Value> {
    let range = checked_number(p, "range", 0.5, 0.0, 1.0, "select.focusArea")?;
    let noise = checked_number(p, "noise", 0.0, 0.0, 1.0, "select.focusArea")?;
    let all_layers = checked_bool(p, "sampleAllLayers", true, "select.focusArea")?;
    let selection_mode = checked_mode(p, "select.focusArea", "replace")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let doc = std::sync::Arc::clone(&d.doc);
    let layer = d.active_layer;
    // 32-bit builds need a smaller analysis copy to keep the temporary sharpness and guided-filter
    // buffers within a practical memory budget on older mobile hardware.
    let work_px = if cfg!(target_pointer_width = "32") { 262_144 } else { focus::WORK_PX };
    crate::jobs::run(
        s,
        "Focus Area",
        true,
        move |ctx| {
            ctx.check()?;
            let region = with_doc_sampler(&doc, layer, all_layers, |sampler, source| {
                ctx.stage(0.0, 1.0, "Focus Area", |ctl| {
                    focus::focus_area_with_interrupt(sampler, source.bounds(), range, noise, work_px, ctl)
                })
            });
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }
            Ok(region)
        },
        move |s, region| apply(s, "Focus Area", region.as_ref(), selection_mode),
    )
}

fn refine_params(p: &Value) -> Result<RefineParams> {
    const CMD: &str = "select.refineEdge";
    Ok(RefineParams {
        radius: checked_number(p, "radius", 0.0, 0.0, 250.0, CMD)?,
        smart_radius: checked_bool(p, "smartRadius", false, CMD)?,
        smooth: checked_number(p, "smooth", 0.0, 0.0, 100.0, CMD)?,
        feather: checked_number(p, "feather", 0.0, 0.0, 1000.0, CMD)?,
        contrast: checked_number(p, "contrast", 0.0, 0.0, 100.0, CMD)?,
        shift_edge: checked_number(p, "shiftEdge", 0.0, -100.0, 100.0, CMD)?,
    })
}

/// Most Refine Edge Brush strokes, and points across them, one Select and Mask takes.
pub const MAX_STROKES: usize = 4096;
pub const MAX_STROKE_POINTS: usize = 100_000;

/// The Refine Edge Brush strokes of `refineStrokes`:
/// `[{"points":[[x,y],…],"size":px,"mode":"add|subtract"}]`, in painting order.
fn refine_strokes(p: &Value) -> Result<Vec<matting::EdgeStroke>> {
    const CMD: &str = "select.refineEdge";
    let Some(v) = p.get("refineStrokes").filter(|v| !v.is_null()) else { return Ok(Vec::new()) };
    let list = v.as_array().ok_or_else(|| bad(CMD, "refineStrokes must be an array of strokes"))?;
    if list.len() > MAX_STROKES {
        return Err(bad(CMD, &format!("refineStrokes holds more than {MAX_STROKES} strokes")));
    }
    let mut total = 0usize;
    let mut strokes = Vec::with_capacity(list.len());
    for stroke in list {
        let o = stroke.as_object().ok_or_else(|| bad(CMD, "each refineStrokes entry must be {\"points\":[[x,y],…],\"size\":px,\"mode\":\"add|subtract\"}"))?;
        let pts = o.get("points").and_then(Value::as_array).filter(|a| !a.is_empty()).ok_or_else(|| bad(CMD, "each stroke needs a non-empty points array"))?;
        total = total.saturating_add(pts.len());
        if total > MAX_STROKE_POINTS {
            return Err(bad(CMD, &format!("refineStrokes holds more than {MAX_STROKE_POINTS} points")));
        }
        let points = pts
            .iter()
            .map(|pt| {
                let xy = pt.as_array().filter(|a| a.len() == 2)?;
                let (x, y) = (xy.first()?.as_f64()?, xy.get(1)?.as_f64()?);
                let ok = |v: f64| v.is_finite() && v.abs() <= 1e7;
                (ok(x) && ok(y)).then_some((x as f32, y as f32))
            })
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| bad(CMD, "stroke points must be [x,y] pairs of finite numbers"))?;
        let range = matting::BRUSH_SIZE_RANGE;
        let size = match o.get("size") {
            None => 30.0,
            Some(v) => v
                .as_f64()
                .filter(|s| s.is_finite() && (f64::from(*range.start())..=f64::from(*range.end())).contains(s))
                .ok_or_else(|| bad(CMD, &format!("stroke size must be {}..{} px", range.start(), range.end())))? as f32,
        };
        let add = match o.get("mode").map(|m| m.as_str()) {
            None | Some(Some("add")) => true,
            Some(Some("subtract")) => false,
            Some(_) => return Err(bad(CMD, "stroke mode must be add|subtract")),
        };
        strokes.push(matting::EdgeStroke { points, size, add });
    }
    if matting::swept_area(&strokes) > matting::MAX_SWEPT_AREA {
        return Err(bad(CMD, "refineStrokes paint too large an area"));
    }
    Ok(strokes)
}

/// Select and Mask: applies the workspace's tool `edits` to the selection (or layer mask), refines
/// its edge, then outputs to the selection, a layer mask on the active layer, a new layer or a new
/// document (each with or without a mask).
/// Decontaminating colours needs new pixels, so it upgrades `selection` / `layerMask` output to
/// `newLayerWithMask` (as Photoshop does). New-layer outputs hide the source layer; new-document
/// outputs leave the source document untouched.
fn refine_edge(s: &mut Session, p: &Value) -> Result<Value> {
    let params = refine_params(p)?;
    let strokes = refine_strokes(p)?;
    let decontaminate = checked_bool(p, "decontaminate", false, "select.refineEdge")?;
    let amount = checked_number(p, "amount", 100.0, 0.0, 100.0, "select.refineEdge")?;
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let active = d.active_layer.filter(|id| d.doc.layer(*id).is_some());
    let default_output =
        if d.doc.selection.is_none() && active.and_then(|id| d.doc.layer(id)).and_then(|l| l.mask.as_ref()).is_some() { "layerMask" } else { "selection" };
    let mut output = match p.get("output") {
        None => default_output.to_string(),
        Some(Value::String(value)) if matches!(value.as_str(), "selection" | "layerMask" | "newLayer" | "newLayerWithMask" | "newDocument" | "newDocumentWithMask") => value.clone(),
        Some(_) => return Err(bad("select.refineEdge", "output must be selection|layerMask|newLayer|newLayerWithMask|newDocument|newDocumentWithMask")),
    };
    if !matches!(output.as_str(), "selection" | "layerMask" | "newLayer" | "newLayerWithMask" | "newDocument" | "newDocumentWithMask") {
        return Err(bad("select.refineEdge", "output must be selection|layerMask|newLayer|newLayerWithMask|newDocument|newDocumentWithMask"));
    }
    if decontaminate && matches!(output.as_str(), "selection" | "layerMask") {
        output = "newLayerWithMask".into();
    }
    if output != "selection" && active.is_none() {
        return Err(EngineError::Other("Select and Mask output needs an active layer".into()));
    }
    if matches!(output.as_str(), "newLayer" | "newLayerWithMask" | "newDocument" | "newDocumentWithMask")
        && active.and_then(|id| d.doc.layer(id)).and_then(Layer::surface).is_none()
    {
        return Err(EngineError::Other("Select and Mask layer output needs an active pixel layer".into()));
    }

    let edits = select_mask_edits::parse(p)?;
    // Before anything is painted: a thin stroke across a huge canvas paints few pixels but many tiles.
    select_mask_edits::check_size(&edits, d.doc.bounds())?;
    select_mask_edits::check_strokes(&strokes, d.doc.bounds())?;

    let all_layers = checked_bool(p, "sampleAllLayers", false, "select.refineEdge")?;
    let target_mask = match p.get("target") {
        None => false,
        Some(Value::String(value)) if value == "selection" => false,
        Some(Value::String(value)) if value == "mask" => true,
        Some(_) => return Err(bad("select.refineEdge", "target must be selection|mask")),
    };
    let source_doc = std::sync::Arc::clone(&d.doc);
    let worker_doc = std::sync::Arc::clone(&source_doc);
    let refine_radius = params.radius;
    let output_for_worker = output.clone();
    crate::jobs::run(
        s,
        "Select and Mask",
        true,
        move |ctx| {
            let needs_pixels = !matches!(output_for_worker.as_str(), "selection" | "layerMask");
            let result = with_doc_sampler(&worker_doc, active, all_layers, |sampler, doc| {
                let mask_surface = active.and_then(|id| doc.layer(id)).and_then(|l| l.mask.as_ref()).map(|m| &m.surface);
                let start = if target_mask { mask_surface.or(doc.selection.as_ref()) } else { doc.selection.as_ref().or(mask_surface) };
                // The workspace's tool edits change the selection before its edge is refined.
                let edited = if edits.is_empty() { None } else { select_mask_edits::apply(doc, active, start.cloned(), &edits) };
                let Some(selection) = (if edits.is_empty() { start } else { edited.as_ref() }) else { return Ok(None) };
                let brush = matting::EdgeBrush::new(&strokes, doc.bounds());
                ctx.stage(0.0, if needs_pixels { 0.72 } else { 1.0 }, "Select and Mask", |interrupt| {
                    matting::refine_surface_with_interrupt(sampler, selection, doc.bounds(), &params, brush.as_ref(), interrupt)
                        .map_err(|error| EngineError::Other(error.to_string()))
                })
            })?;
            if ctx.cancelled() {
                return Err(EngineError::Cancelled);
            }

            // Decontamination and masked-pixel extraction can be as expensive as edge refinement.
            // Prepare them on the worker too; the apply closure should only publish a completed
            // output as one document/history change.
            let prepared = if needs_pixels {
                Some(ctx.stage(0.72, 1.0, "Preparing Select and Mask output", |interrupt| {
                    interrupt.check().map_err(|_| EngineError::Cancelled)?;
                    let id = active.ok_or_else(|| EngineError::Other("Select and Mask output needs an active layer".into()))?;
                    let source_layer = worker_doc.layer(id).ok_or(EngineError::NoLayer(id))?;
                    let src = source_layer.surface().ok_or_else(|| {
                        EngineError::Other(format!("the active layer is {} {} layer without pixels", source_layer.content.article(), source_layer.content.kind_name()))
                    })?;
                    let name = worker_doc.copy_name(&source_layer.name);
                    let source_name = source_layer.name.clone();
                    let empty = photocraft_raster::Surface::new(photocraft_color::PixelFormat::GRAY8);
                    let selected_region = result.as_ref().unwrap_or(&empty);
                    let pixels = if decontaminate { matting::decontaminate_surface(src, selected_region, refine_radius, amount) } else { src.clone() };
                    interrupt.check().map_err(|_| EngineError::Cancelled)?;
                    let with_mask = matches!(output_for_worker.as_str(), "newLayerWithMask" | "newDocumentWithMask");
                    let (content, mask) = if with_mask {
                        (pixels, Some(LayerMask { surface: selected_region.clone(), ..LayerMask::reveal_all() }))
                    } else {
                        (matting::masked_copy_surface(&pixels, selected_region, selected_region.content_bounds()), None)
                    };
                    interrupt.check().map_err(|_| EngineError::Cancelled)?;
                    Ok::<_, EngineError>((name, source_name, content, mask))
                })?)
            } else {
                None
            };
            Ok((result, prepared))
        },
        move |s, (region, prepared)| match output.as_str() {
            "selection" => {
                let selected = s.edit("Select and Mask", |doc, _| {
                    doc.selection = region.clone();
                    Ok(doc.selection.is_some())
                })?;
                Ok(json!({ "output": output, "selected": selected }))
            }
            "layerMask" => {
                let id = active.ok_or_else(|| EngineError::Other("no active layer".into()))?;
                s.edit("Select and Mask", |doc, _| {
                    let surface = region.clone().unwrap_or_else(|| photocraft_raster::Surface::new(photocraft_color::PixelFormat::GRAY8));
                    crate::extra_cmds::background_to_layer_for_mask(doc, id);
                    let existing = doc.layer(id).and_then(|l| l.mask.as_ref()).cloned().unwrap_or_else(LayerMask::reveal_all);
                    doc.layer_mut(id).ok_or(EngineError::NoLayer(id))?.mask = Some(LayerMask { surface, ..existing });
                    doc.selection = None;
                    Ok(())
                })?;
                Ok(json!({ "output": output, "layer": id.0, "selected": false }))
            }
            _ => {
                let id = active.ok_or_else(|| EngineError::Other("Select and Mask output needs an active layer".into()))?;
                let (name, source_name, content, mask) = prepared.ok_or_else(|| EngineError::Other("Select and Mask output preparation did not complete".into()))?;
                if output.starts_with("newDocument") {
                    // Same canvas, colour mode, depth and profile, so the pixels need no conversion.
                    let mut document = Document::new("Untitled", source_doc.size, source_doc.mode, source_doc.depth);
                    document.resolution_dpi = source_doc.resolution_dpi;
                    document.icc_profile = source_doc.icc_profile.clone();
                    document.color_table = source_doc.color_table.clone();
                    document.duotone = source_doc.duotone.clone();
                    let mut layer = Layer::new(source_name, LayerContent::Raster(content));
                    layer.mask = mask;
                    let layer_id = layer.id;
                    document.layers.push(layer);
                    let index = s.add_document(document, None);
                    return Ok(json!({ "output": output, "document": index, "layer": layer_id.0, "selected": false }));
                }
                let new_id = s.edit("Select and Mask", |doc, active_layer| {
                    let mut layer = Layer::new(name, LayerContent::Raster(content));
                    layer.mask = mask;
                    let new_id = doc.insert_above(Some(id), layer);
                    if let Some(layer) = doc.layer_mut(id) {
                        layer.visible = false;
                    }
                    doc.selection = None;
                    *active_layer = Some(new_id);
                    Ok(new_id)
                })?;
                Ok(json!({ "output": output, "layer": new_id.0, "selected": false }))
            }
        },
    )
}

macro_rules! spec {
    ($id:literal, $label:literal, [$($m:literal),*], $params:literal, $en:expr, $run:expr) => {
        CommandSpec { id: $id, label: $label, menu: &[$($m),*], shortcut: None, params: $params, enabled: $en, run: $run, journal: true }
    };
}

/// Smart selection command specs.
pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec!(
            "select.quick",
            "Quick Selection",
            [],
            r##"{"points":[[x,y],…],"size":px=30,"mode":"add|subtract|replace"="add","sampleAllLayers":bool=false,"enhanceEdge":bool=false}"##,
            has_doc,
            quick_selection
        ),
        spec!(
            "select.object",
            "Object Selection",
            [],
            r##"{"rect":[x,y,w,h] | "point":[x,y],"mode":"replace|add|subtract|intersect"="replace","sampleAllLayers":bool=false} (point: the Object Finder's object under the point, as hovering previews it)"##,
            has_doc,
            object_selection
        ),
        spec!(
            "select.subject",
            "Subject",
            ["Select"],
            r##"{"sampleAllLayers":bool=false,"mode":"replace|add|subtract|intersect"="replace"} (samples the selected layer; the composite when no pixel layer is selected)"##,
            has_doc,
            select_subject
        ),
        spec!(
            "select.refineEdge",
            "Refine Edge",
            [],
            r##"{"radius":px=0,"smartRadius":bool=false,"smooth":0..100=0,"feather":px=0,"contrast":0..100=0,"shiftEdge":-100..100=0,"decontaminate":bool=false,"amount":0..100=100,"output":"selection|layerMask|newLayer|newLayerWithMask|newDocument|newDocumentWithMask"="selection","sampleAllLayers":bool=false,"refineStrokes":[{"points":[[x,y],…],"size":px=30,"mode":"add|subtract"="add"},…]=[],"edits":[{"tool":"quick","points":[[x,y],…],"size":px=30,"mode":"add|subtract"="add","sampleAllLayers":bool=false} | {"tool":"brush","points":[[x,y],…],"size":px=30,"hardness":0..100=100,"mode":"add|subtract"="add"} | {"tool":"lasso","points":[[x,y],…≥3],"mode":"add|subtract"="add"} | {"tool":"object","rect":[x,y,w,h] | "point":[x,y],"mode":"add|subtract"="add","sampleAllLayers":bool=false} | {"tool":"subject","mode":"replace|add|subtract"="replace","sampleAllLayers":bool=true} | {"tool":"clear"} | {"tool":"invert"},…]=[]} (refineStrokes: the Refine Edge Brush, in painting order: add refines the painted area from the image, subtract keeps the original edge there; edits: the workspace's Quick Selection, Brush, Lasso, Object Selection, Select Subject, Clear Selection and Invert, applied in order to the selection before its edge is refined)"##,
            has_selection_or_mask,
            refine_edge
        ),
        spec!(
            "select.focusArea",
            "Focus Area…",
            ["Select"],
            r##"{"range":0..1=0.5,"noise":0..1=0,"sampleAllLayers":bool=true,"mode":"replace|add|subtract|intersect"="replace"}"##,
            has_doc,
            focus_area
        ),
    ]
}

#[cfg(test)]
mod tests;
