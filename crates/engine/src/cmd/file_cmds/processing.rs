use super::batch_run::{batch_inputs_tree, process_tree};
use super::open::import_opened;
use super::paths::{file_name, list_images, read_file, stem};
use super::save::SaveOpts;
use super::{
    ColorMode, Document, EngineError, Layer, LayerContent, LayerId, Result, Session, Surface, Value, buffer_surface, flattened_checked, json,
    str_param,
};

// ---------- Automate ----------

pub(super) fn fit_image(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.automate.fitImage";
    let d = s.active().ok_or(EngineError::NoDocument)?;
    let (w, h) = (d.doc.size.width as f64, d.doc.size.height as f64);
    let dimension = |key: &str, current: f64| -> Result<f64> {
        let Some(value) = p.get(key) else { return Ok(current) };
        let n = value.as_f64().filter(|n| n.is_finite() && *n > 0.0 && *n <= 1_000_000.0)
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.into(), msg: format!("`{key}` must be a finite positive number no greater than 1000000") })?;
        Ok(n)
    };
    let bw = dimension("width", w)?;
    let bh = dimension("height", h)?;
    let dont_enlarge = match p.get("dontEnlarge") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`dontEnlarge` must be true or false".into() }),
    };
    let k = (bw / w).min(bh / h);
    if (k > 1.0 && dont_enlarge) || ((w * k).round() == w && (h * k).round() == h) {
        return Ok(json!({"width": w, "height": h, "changed": false}));
    }
    let (nw, nh) = ((w * k).round().max(1.0), (h * k).round().max(1.0));
    let resample = match p.get("resample") {
        None => "bicubic",
        Some(Value::String(value)) if !value.trim().is_empty() => value.as_str(),
        Some(_) => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`resample` must be a non-empty interpolation name".into() }),
    };
    s.execute("image.imageSize", json!({"width": nw, "height": nh, "resample": resample}))?;
    Ok(json!({"width": nw, "height": nh, "changed": true}))
}

fn mode_name(m: ColorMode) -> &'static str {
    match m {
        ColorMode::Bitmap => "bitmap",
        ColorMode::Grayscale => "grayscale",
        ColorMode::Duotone => "duotone",
        ColorMode::Indexed => "indexed",
        ColorMode::Rgb => "rgb",
        ColorMode::Cmyk => "cmyk",
        ColorMode::Lab => "lab",
        ColorMode::Multichannel => "multichannel",
    }
}

pub(super) fn conditional_mode_change(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.automate.conditionalModeChange";
    let to = str_param(p, "to", cmd)?.to_ascii_lowercase();
    let to = match to.as_str() {
        "gray" | "grayscale" => "grayscale",
        "rgb" => "rgb",
        "cmyk" => "cmyk",
        "lab" => "lab",
        other => return Err(EngineError::BadParams { cmd: cmd.into(), msg: format!("unsupported target mode \"{other}\" (rgb, grayscale, cmyk, lab)") }),
    };
    let cur = mode_name(s.active().ok_or(EngineError::NoDocument)?.doc.mode);
    // One spelling per source mode, for the array and the single-string forms alike (#7042).
    let norm = |v: &str| {
        let v = v.to_ascii_lowercase();
        if v == "gray" { "grayscale".to_string() } else { v }
    };
    let allowed = ["any", "rgb", "gray", "grayscale", "cmyk", "lab", "indexed", "bitmap", "duotone", "multichannel"];
    let from: Vec<String> = match p.get("from") {
        None => vec!["any".into()],
        Some(Value::Array(a)) => a.iter().enumerate().map(|(index, value)| {
            let mode = value.as_str().filter(|mode| !mode.trim().is_empty())
                .ok_or_else(|| EngineError::BadParams { cmd: cmd.into(), msg: format!("from[{index}] must be a non-empty color mode") })?;
            if !allowed.contains(&mode.to_ascii_lowercase().as_str()) {
                return Err(EngineError::BadParams { cmd: cmd.into(), msg: format!("from[{index}] has unsupported color mode `{mode}`") });
            }
            Ok(norm(mode))
        }).collect::<Result<Vec<_>>>()?,
        Some(Value::String(v)) if allowed.contains(&v.to_ascii_lowercase().as_str()) => vec![norm(v)],
        Some(_) => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`from` must be a supported color mode or an array of modes".into() }),
    };
    if cur == to || !(from.iter().any(|f| f == "any" || f == cur)) {
        return Ok(json!({"changed": false, "mode": cur}));
    }
    s.execute(&format!("image.mode.{to}"), json!({}))?;
    Ok(json!({"changed": true, "mode": to}))
}

/// One `[id, params]` / `{command, params}` / `{id, params}` step of an action.
pub(super) fn parse_steps(v: &Value) -> Result<Vec<(String, Value)>> {
    let bad = |m: &str| EngineError::BadParams { cmd: "file.automate.batch".into(), msg: m.into() };
    let arr = v.as_array().ok_or_else(|| bad("\"steps\" must be an array"))?;
    arr.iter()
        .map(|st| match st {
            Value::Array(a) if !a.is_empty() => {
                Ok((a[0].as_str().ok_or_else(|| bad("step id must be a string"))?.to_string(), a.get(1).cloned().unwrap_or(json!({}))))
            }
            Value::Object(o) => {
                let id = o.get("command").or_else(|| o.get("id")).and_then(Value::as_str).ok_or_else(|| bad("step needs \"command\""))?;
                Ok((id.to_string(), o.get("params").cloned().unwrap_or(json!({}))))
            }
            Value::String(id) => Ok((id.clone(), json!({}))),
            _ => Err(bad("each step is [id, params] or {\"command\", \"params\"}")),
        })
        .collect()
}

pub(super) fn image_processor(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.scripts.imageProcessor";
    let output = str_param(p, "output", cmd)?.to_string();
    if output.trim().is_empty() {
        return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`output` must be a non-empty folder path".into() });
    }
    let inputs = batch_inputs_tree(p, cmd, &output)?;
    let format = match p.get("format") {
        None => "jpg".to_string(),
        Some(Value::String(value)) if !value.trim().is_empty() => value.trim_start_matches('.').to_ascii_lowercase(),
        Some(_) => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`format` must be a non-empty file format".into() }),
    };
    if !["jpg", "jpeg", "png", "psd", "tif", "tiff", "webp"].contains(&format.as_str()) {
        return Err(EngineError::BadParams { cmd: cmd.into(), msg: format!("`format` must be jpg, png, psd, tiff or webp (got {format})") });
    }
    let dimension = |key: &str| -> Result<Option<f64>> {
        let Some(value) = p.get(key) else { return Ok(None) };
        let n = value.as_f64().filter(|n| n.is_finite() && (0.0..=1_000_000.0).contains(n))
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.into(), msg: format!("`{key}` must be a finite number from 0 to 1000000") })?;
        // The Image Processor dialog uses zero to mean that no bound was selected.
        Ok((n > 0.0).then_some(n))
    };
    let width = dimension("width")?;
    let height = dimension("height")?;
    let fit = match (width, height) {
        (None, None) => None,
        (w, h) => Some(json!({"width": w.unwrap_or(1e9), "height": h.unwrap_or(1e9), "dontEnlarge": true})),
    };
    let to_srgb = match p.get("convertToSrgb") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "`convertToSrgb` must be true or false".into() }),
    };
    if let Some(quality) = p.get("quality").filter(|value| !value.is_null()) {
        quality.as_f64().filter(|q| q.is_finite() && (0.0..=12.0).contains(q))
            .ok_or_else(|| EngineError::BadParams { cmd: cmd.into(), msg: "`quality` must be a finite number from 0 to 12".into() })?;
    }
    let r = process_tree(s, &inputs, &output, &format, SaveOpts::from_params(s, p, cmd)?.or_quality(8.0), "", &|scratch, _| {
        if to_srgb && scratch.active().is_some_and(|d| d.doc.mode != ColorMode::Rgb) {
            scratch.execute("image.mode.rgb", json!({}))?;
        }
        if let Some(fp) = &fit {
            fit_image(scratch, fp)?;
        }
        Ok(false)
    });
    Ok(r)
}

pub(super) fn load_files_into_stack(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.scripts.loadFilesIntoStack";
    let flag = |key: &str| -> Result<bool> {
        match p.get(key) {
            None => Ok(false),
            Some(Value::Bool(value)) => Ok(*value),
            Some(_) => Err(EngineError::BadParams { cmd: cmd.into(), msg: format!("`{key}` must be true or false") }),
        }
    };
    let smart = flag("createSmartObject")?;
    let align_requested = flag("align")?;
    let paths: Vec<String> = match p.get("paths").or_else(|| p.get("input")) {
        Some(Value::Array(a)) => a.iter().enumerate().map(|(index, value)| {
            value.as_str().filter(|path| !path.trim().is_empty()).map(str::to_string)
                .ok_or_else(|| EngineError::BadParams { cmd: cmd.into(), msg: format!("paths[{index}] must be a non-empty file path") })
        }).collect::<Result<Vec<_>>>()?,
        Some(Value::String(dir)) => list_images(dir)?,
        _ => return Err(EngineError::BadParams { cmd: cmd.into(), msg: "missing \"paths\"".into() }),
    };
    if paths.is_empty() {
        return Err(EngineError::BadParams { cmd: cmd.into(), msg: "no files to load".into() });
    }
    let mut docs = Vec::new();
    for path in &paths {
        let bytes = read_file(path)?;
        docs.push((file_name(path), import_opened(s, &file_name(path), &bytes)?));
    }
    let first = &docs[0].1;
    let w = docs.iter().map(|(_, d)| d.size.width).max().unwrap_or(1);
    let h = docs.iter().map(|(_, d)| d.size.height).max().unwrap_or(1);
    let mut stack = Document::new(stem(&paths[0]), photocraft_doc::Size::new(w, h), first.mode, first.depth);
    stack.resolution_dpi = first.resolution_dpi;
    stack.icc_profile = first.icc_profile.clone();
    let fmt = stack.pixel_format();
    // First file at the bottom, like Photoshop's script.
    for (name, d) in &docs {
        stack.layers.push(Layer::new(name.clone(), LayerContent::Raster(flattened_checked(d, fmt, cmd)?)));
    }
    let n = stack.layers.len();
    // "Attempt to Automatically Align Source Images": Auto-Align Layers on the loaded layers, before
    // they go into the smart object.
    let align = align_requested && n > 1;
    if smart && !align {
        // "Create Smart Object after Loading Layers": the layers go inside one smart object, ready
        // for Layer › Smart Objects › Stack Mode. Like Photoshop, they sit at the top level of the
        // contents, with no wrapper group.
        let layers = std::mem::take(&mut stack.layers);
        let smart = crate::smart_cmds::layers_to_smart(&stack, &stem(&paths[0]), layers)?;
        stack.layers = vec![smart];
    }
    let i = s.add_document(stack, None);
    if align {
        s.execute("select.allLayers", json!({}))?;
        s.execute("edit.autoAlignLayers", json!({"projection": "auto"}))?;
        if smart {
            let name = s.active().map(|d| d.doc.name.clone()).unwrap_or_default();
            s.edit("Convert to Smart Object", |doc, active| {
                let layers = std::mem::take(&mut doc.layers);
                let smart = crate::smart_cmds::layers_to_smart(doc, &name, layers)?;
                *active = Some(smart.id);
                doc.layers = vec![smart];
                Ok(())
            })?;
            if let Some(st) = s.active_mut() {
                st.selected_layers = st.active_layer.into_iter().collect();
            }
        }
    }
    Ok(json!({"document": i, "layers": n}))
}

// ---------- Scripts: flatten effects / masks ----------

fn has_live_effects(l: &Layer) -> bool {
    l.effects.enabled && l.effects.items.iter().any(|e| e.enabled())
}

/// The layer of `doc` rendered alone (keeping what `keep` says) with the document's Global Light,
/// patterns and canvas, as a surface in the document's format. With `apply_mask` off the layer's
/// pixel and vector masks are left out of the render, so a caller that keeps them live on the
/// baked raster does not mask the pixels twice.
fn bake(doc: &Document, l: &Layer, keep_effects: bool, apply_mask: bool) -> Surface {
    let canvas = doc.bounds();
    let mut tmp = l.clone();
    tmp.opacity = 1.0;
    tmp.blend = photocraft_color::BlendMode::Normal;
    tmp.visible = true;
    tmp.clipped = false;
    if !keep_effects {
        tmp.effects.items.clear();
        tmp.fill_opacity = 1.0;
    }
    if !apply_mask {
        tmp.mask = None;
        tmp.vector_mask = None;
    }
    // Render over the union of the canvas and the content so off-canvas pixels survive.
    let area = l.surface().map_or(canvas, |s| s.content_bounds().union(&canvas));
    let area = if keep_effects { area.inflate(256) } else { area };
    buffer_surface(&photocraft_compose::render_layer_in(doc, &tmp, area), doc.pixel_format())
}

fn walk_ids(doc: &Document) -> Vec<LayerId> {
    doc.walk().into_iter().map(|(_, _, l)| l.id).collect()
}

pub(super) fn flatten_all_effects(s: &mut Session) -> Result<Value> {
    let mut n = 0;
    s.edit("Flatten All Layer Effects", |doc, _| {
        for id in walk_ids(doc) {
            let Some(l) = doc.layer(id) else { continue };
            if !has_live_effects(l) || matches!(l.content, LayerContent::Group(_) | LayerContent::Adjustment(_)) {
                continue;
            }
            // The pixel and vector masks stay on the layer (baking must not destroy them), so the
            // pixels are baked without them and each mask then applies once to the baked raster.
            let px = bake(doc, l, true, false);
            let l = doc.layer_mut(id).ok_or(EngineError::NoLayer(id))?;
            l.content = LayerContent::Raster(px);
            l.effects = Default::default();
            l.fill_opacity = 1.0;
            l.fill_cache = None;
            l.psd_blocks.retain(|(k, _)| !matches!(k, b"TySh" | b"SoLd" | b"PlLd" | b"SoLE" | b"vmsk" | b"vsms" | b"vogk" | b"vscg" | b"vstk"));
            n += 1;
        }
        Ok(())
    })?;
    Ok(json!({"flattened": n}))
}

pub(super) fn flatten_all_masks(s: &mut Session) -> Result<Value> {
    let (mut n, mut skipped) = (0, 0);
    s.edit("Flatten All Masks", |doc, _| {
        for id in walk_ids(doc) {
            let Some(l) = doc.layer(id) else { continue };
            let masked = l.mask.as_ref().is_some_and(|m| m.enabled) || l.vector_mask.is_some();
            if !masked {
                continue;
            }
            if !matches!(l.content, LayerContent::Raster(_)) {
                // Masks on groups, adjustment, type, shape and smart layers have no pixels to
                // fold into; Photoshop's script leaves them too.
                skipped += 1;
                continue;
            }
            let px = bake(doc, l, false, true);
            let l = doc.layer_mut(id).ok_or(EngineError::NoLayer(id))?;
            l.content = LayerContent::Raster(px);
            l.mask = None;
            l.vector_mask = None;
            l.psd_blocks.retain(|(k, _)| !matches!(k, b"vmsk" | b"vsms"));
            n += 1;
        }
        Ok(())
    })?;
    Ok(json!({"flattened": n, "skipped": skipped}))
}
