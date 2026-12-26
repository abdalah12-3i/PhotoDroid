//! Image › Variables and Data Sets, and the File menu's data-set import/export — Photoshop's
//! data-driven graphics. Define variables that bind a layer's visibility, text or pixels to named
//! data slots, then apply a data set (a row of values) to render a variation. Everything is
//! headless and scriptable, so an agent can bind a template once and batch-render many files over
//! the CLI/MCP (`file.export.dataSetsAsFiles`).

use std::sync::Arc;

use photocraft_algo::resample::{Resample, resize_surface, translate_surface};
use photocraft_doc::text::{ParagraphRun, TextRun};
use photocraft_doc::variables::Value as VarValue;
use photocraft_doc::{DataSet, DataValue, Document, LayerContent, LayerId, PixelAlign, PixelMethod, VarKind, VariableDef, Variables};
use serde_json::{Value, json};

use crate::commands::CommandSpec;
use crate::{EngineError, Result, Session};

fn has_doc(s: &Session) -> std::result::Result<(), String> {
    s.active().map(|_| ()).ok_or_else(|| "no document".into())
}

fn has_data_sets(s: &Session) -> std::result::Result<(), String> {
    let st = s.active().ok_or_else(|| "no document".to_string())?;
    if st.doc.variables.data_sets.is_empty() {
        return Err("no data sets in document".into());
    }
    Ok(())
}

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.into(), msg: msg.into() }
}

// --------------------------------------------------------------------------- parse helpers

fn parse_kind(v: &Value, cmd: &str) -> Result<VarKind> {
    let kind = v.get("type").and_then(Value::as_str).ok_or_else(|| bad(cmd, "a variable needs a string type"))?;
    match kind {
        "visibility" => Ok(VarKind::Visibility),
        "textReplacement" | "text" => Ok(VarKind::TextReplacement),
        "pixelReplacement" | "pixel" => {
            let method = match v.get("method") {
                None | Some(Value::Null) => PixelMethod::Fit,
                Some(Value::String(method)) => match method.as_str() {
                    "fit" => PixelMethod::Fit,
                    "fill" => PixelMethod::Fill,
                    "asIs" => PixelMethod::AsIs,
                    "conform" => PixelMethod::Conform,
                    _ => return Err(bad(cmd, "pixel replacement method must be fit, fill, asIs or conform")),
                },
                Some(_) => return Err(bad(cmd, "pixel replacement method must be a string")),
            };
            let align = match v.get("align") {
                None | Some(Value::Null) => PixelAlign::Center,
                Some(Value::String(align)) => match align.as_str() {
                    "topLeft" => PixelAlign::TopLeft,
                    "topCenter" => PixelAlign::TopCenter,
                    "topRight" => PixelAlign::TopRight,
                    "centerLeft" => PixelAlign::CenterLeft,
                    "center" => PixelAlign::Center,
                    "centerRight" => PixelAlign::CenterRight,
                    "bottomLeft" => PixelAlign::BottomLeft,
                    "bottomCenter" => PixelAlign::BottomCenter,
                    "bottomRight" => PixelAlign::BottomRight,
                    _ => return Err(bad(cmd, "pixel replacement align must be a supported anchor")),
                },
                Some(_) => return Err(bad(cmd, "pixel replacement align must be a string")),
            };
            let clip = match v.get("clip") {
                None | Some(Value::Null) => false,
                Some(Value::Bool(value)) => *value,
                Some(_) => return Err(bad(cmd, "pixel replacement clip must be true or false")),
            };
            Ok(VarKind::PixelReplacement { method, align, clip })
        }
        _ => Err(bad(cmd, format!("unknown variable type {kind}"))),
    }
}

fn validate_definition_target(doc: &Document, layer: LayerId, kind: &VarKind, cmd: &str) -> Result<()> {
    let target = doc.layer(layer).ok_or(EngineError::NoLayer(layer))?;
    let compatible = match kind {
        VarKind::Visibility => true,
        VarKind::TextReplacement => matches!(&target.content, LayerContent::Text(_)),
        VarKind::PixelReplacement { .. } => matches!(&target.content, LayerContent::Raster(_)),
    };
    if !compatible {
        let expected = match kind {
            VarKind::Visibility => "any layer",
            VarKind::TextReplacement => "a text layer",
            VarKind::PixelReplacement { .. } => "a pixel layer",
        };
        return Err(bad(cmd, format!("variable target layer {} must be {expected}", layer.0)));
    }
    Ok(())
}

fn parse_values(value: Option<&Value>, defs: &[VariableDef], cmd: &str) -> Result<Vec<DataValue>> {
    let items = match value {
        None | Some(Value::Null) => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(bad(cmd, "values must be an array")),
    };
    let mut values = Vec::with_capacity(items.len());
    let mut seen = std::collections::HashSet::new();
    for (index, item) in items.iter().enumerate() {
        let variable = item.get("variable").and_then(Value::as_str)
            .ok_or_else(|| bad(cmd, format!("values[{index}] needs a variable name")))?;
        let definition = defs.iter().find(|definition| definition.name == variable)
            .ok_or_else(|| bad(cmd, format!("values[{index}] refers to unknown variable {variable}")))?;
        if !seen.insert(variable) {
            return Err(bad(cmd, format!("values[{index}] repeats variable {variable}")));
        }
        let parsed = parse_value(item).ok_or_else(|| bad(cmd, format!("values[{index}] needs a valid kind and value")))?;
        let matches = matches!(
            (&definition.kind, &parsed),
            (VarKind::Visibility, VarValue::Visibility(_))
                | (VarKind::TextReplacement, VarValue::Text(_))
                | (VarKind::PixelReplacement { .. }, VarValue::Pixels(_))
        );
        if !matches {
            return Err(bad(cmd, format!("values[{index}] kind does not match variable {variable}")));
        }
        values.push(DataValue { variable: variable.to_string(), value: parsed });
    }
    Ok(values)
}

fn kind_json(k: &VarKind) -> Value {
    match k {
        VarKind::Visibility => json!({"type": "visibility"}),
        VarKind::TextReplacement => json!({"type": "textReplacement"}),
        VarKind::PixelReplacement { method, align, clip } => {
            let a = format!("{align:?}");
            let align = a[..1].to_lowercase() + &a[1..];
            json!({
                "type": "pixelReplacement",
                "method": method,
                "align": align,
                "clip": clip,
            })
        }
    }
}

/// `a` with `b`'s fields added (both are JSON objects).
fn merged(mut a: Value, b: Value) -> Value {
    if let (Some(ao), Value::Object(bo)) = (a.as_object_mut(), b) {
        ao.extend(bo);
    }
    a
}

fn value_json(v: &VarValue) -> Value {
    match v {
        VarValue::Visibility(b) => json!({"kind": "visibility", "value": b}),
        VarValue::Text(t) => json!({"kind": "text", "value": t}),
        VarValue::Pixels(p) => json!({"kind": "pixels", "value": p}),
    }
}

fn parse_value(v: &Value) -> Option<VarValue> {
    match v.get("kind").and_then(Value::as_str) {
        Some("visibility") => Some(VarValue::Visibility(v.get("value").and_then(Value::as_bool)?)),
        Some("text") => Some(VarValue::Text(v.get("value").and_then(Value::as_str)?.to_string())),
        Some("pixels") => Some(VarValue::Pixels(v.get("value").and_then(Value::as_str).filter(|path| !path.trim().is_empty())?.to_string())),
        _ => None,
    }
}

/// Mutate the document's variables without a history step (config, not a canvas edit).
fn set_vars(s: &mut Session, f: impl FnOnce(&mut Variables)) -> Result<()> {
    let st = s.active_mut().ok_or(EngineError::NoDocument)?;
    let mut doc = (*st.doc).clone();
    f(&mut doc.variables);
    st.doc = Arc::new(doc);
    st.revision += 1;
    Ok(())
}

// --------------------------------------------------------------------------- commands

fn define(s: &mut Session, p: &Value) -> Result<Value> {
    let defs_in = p.get("defs").and_then(Value::as_array).ok_or_else(|| bad("image.variables.define", "need `defs`"))?;
    let doc = s.active().ok_or(EngineError::NoDocument)?.doc.clone();
    let mut defs = Vec::with_capacity(defs_in.len());
    for d in defs_in {
        let name = d.get("name").and_then(Value::as_str).filter(|name| !name.trim().is_empty()).ok_or_else(|| bad("image.variables.define", "a def needs a non-empty name"))?;
        let layer = LayerId(d.get("layer").and_then(Value::as_u64).ok_or_else(|| bad("image.variables.define", "a def needs `layer`"))?);
        if doc.layer(layer).is_none() {
            return Err(EngineError::NoLayer(layer));
        }
        let kind = parse_kind(d, "image.variables.define")?;
        validate_definition_target(&doc, layer, &kind, "image.variables.define")?;
        if defs.iter().any(|e: &VariableDef| e.name == name) {
            return Err(bad("image.variables.define", format!("duplicate variable `{name}`")));
        }
        defs.push(VariableDef { name: name.to_string(), layer, kind });
    }
    set_vars(s, |v| v.defs = defs)?;
    list(s)
}

fn data_sets(s: &mut Session, p: &Value) -> Result<Value> {
    let rows = p.get("dataSets").and_then(Value::as_array).ok_or_else(|| bad("image.variables.dataSets", "need `dataSets`"))?;
    let defs = s.active().ok_or(EngineError::NoDocument)?.doc.variables.defs.clone();
    let mut sets = Vec::with_capacity(rows.len());
    for (index, row) in rows.iter().enumerate() {
        let name = row.get("name").and_then(Value::as_str).filter(|name| !name.trim().is_empty())
            .ok_or_else(|| bad("image.variables.dataSets", format!("dataSets[{index}] needs a non-empty name")))?;
        let values = parse_values(row.get("values"), &defs, "image.variables.dataSets")?;
        sets.push(DataSet { name: name.to_string(), values });
    }
    let append = match p.get("append") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(bad("image.variables.dataSets", "append must be true or false")),
    };
    let existing = if append {
        s.active().ok_or(EngineError::NoDocument)?.doc.variables.data_sets.clone()
    } else {
        Vec::new()
    };
    let mut names: std::collections::HashSet<String> = existing.iter().map(|set| set.name.clone()).collect();
    for set in &sets {
        if !names.insert(set.name.clone()) {
            return Err(bad("image.variables.dataSets", format!("duplicate data-set name {}", set.name)));
        }
    }
    set_vars(s, |v| {
        if append {
            v.data_sets.extend(sets);
        } else {
            v.data_sets = sets;
        }
    })?;
    list(s)
}

/// Replace the Variables dialog's definitions and data sets as one operation. When a
/// data set is requested, its file reads and layer replacements are validated/applied inside the
/// same document transaction, so a bad image path cannot leave half of the dialog committed.
fn commit_dialog(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "image.variables.commit";
    let st = s.active().ok_or(EngineError::NoDocument)?;
    let doc = st.doc.clone();

    let defs_in = p.get("defs").and_then(Value::as_array).ok_or_else(|| bad(cmd, "need `defs`"))?;
    let mut defs = Vec::with_capacity(defs_in.len());
    for d in defs_in {
        let name = d.get("name").and_then(Value::as_str).filter(|name| !name.trim().is_empty()).ok_or_else(|| bad(cmd, "a def needs a non-empty name"))?;
        let layer = LayerId(d.get("layer").and_then(Value::as_u64).ok_or_else(|| bad(cmd, "a def needs `layer`"))?);
        if doc.layer(layer).is_none() {
            return Err(EngineError::NoLayer(layer));
        }
        let kind = parse_kind(d, cmd)?;
        validate_definition_target(&doc, layer, &kind, cmd)?;
        if defs.iter().any(|entry: &VariableDef| entry.name == name) {
            return Err(bad(cmd, format!("duplicate variable `{name}`")));
        }
        defs.push(VariableDef { name: name.to_string(), layer, kind });
    }

    let rows = p.get("dataSets").and_then(Value::as_array).ok_or_else(|| bad(cmd, "need `dataSets`"))?;
    let mut sets = Vec::with_capacity(rows.len());
    let mut names = std::collections::HashSet::new();
    for (index, row) in rows.iter().enumerate() {
        let name = row.get("name").and_then(Value::as_str).filter(|name| !name.trim().is_empty())
            .ok_or_else(|| bad(cmd, format!("dataSets[{index}] needs a non-empty name")))?;
        if !names.insert(name.to_string()) {
            return Err(bad(cmd, format!("duplicate data-set name {name}")));
        }
        let values = parse_values(row.get("values"), &defs, cmd)?;
        sets.push(DataSet { name: name.to_string(), values });
    }

    let mut staged = doc.variables.clone();
    staged.defs = defs;
    staged.data_sets = sets;
    if staged.active.is_some_and(|index| index >= staged.data_sets.len()) {
        staged.active = None;
    }

    let apply_name = match p.get("apply") {
        None | Some(Value::Null) => None,
        Some(Value::String(name)) => Some(name.as_str()),
        Some(_) => return Err(bad(cmd, "`apply` must be a data-set name")),
    };

    if let Some(name) = apply_name {
        let index = staged.data_set_index(name).ok_or_else(|| bad(cmd, format!("no data set `{name}`")))?;
        let set = staged.data_sets[index].clone();
        authorize_pixel_paths(s, &set)?;
        staged.active = Some(index);
        s.edit(&format!("Apply Data Set \"{}\"", set.name), |document, _| {
            document.variables = staged.clone();
            apply_to_doc(document, &staged, &set, cmd)
        })?;
        Ok(json!({"defined": true, "applied": set.name, "index": index}))
    } else {
        set_vars(s, |variables| *variables = staged)?;
        Ok(json!({"defined": true}))
    }
}

/// Apply one data set's values to the document (visibility, text, pixels). A history step.
fn apply_to_doc(doc: &mut Document, vars: &Variables, set: &DataSet, cmd: &str) -> Result<()> {
    // Validate every target before changing any layer: deleted or converted variable targets
    // must not turn a successful data-set apply into a partial no-op.
    for dv in &set.values {
        let def = vars.def(&dv.variable).ok_or_else(|| bad(cmd, format!("unknown variable {}", dv.variable)))?;
        let target = doc.layer(def.layer).ok_or(EngineError::NoLayer(def.layer))?;
        let compatible = match (&def.kind, &dv.value, &target.content) {
            (VarKind::Visibility, VarValue::Visibility(_), _) => true,
            (VarKind::TextReplacement, VarValue::Text(_), LayerContent::Text(_)) => true,
            (VarKind::PixelReplacement { .. }, VarValue::Pixels(_), LayerContent::Raster(_)) => true,
            _ => false,
        };
        if !compatible {
            return Err(bad(cmd, format!("variable {} no longer matches its target layer", dv.variable)));
        }
    }
    for dv in &set.values {
        let def = vars.def(&dv.variable).ok_or_else(|| bad("image.applyDataSet", format!("unknown variable {}", dv.variable)))?;
        match (&def.kind, &dv.value) {
            (VarKind::Visibility, VarValue::Visibility(show)) => {
                if let Some(l) = doc.layer_mut(def.layer) {
                    l.visible = *show;
                }
            }
            (VarKind::TextReplacement, VarValue::Text(text)) => {
                let (dpi, format) = (doc.resolution_dpi, doc.pixel_format());
                if let Some(l) = doc.layer_mut(def.layer)
                    && let LayerContent::Text(t) = &mut l.content
                {
                    // As in Photoshop, the new text takes the style of the first character it
                    // replaces (and its paragraph's settings): clearing the runs fell back to the
                    // summary style and lost weight, italic, tracking, caps… (#2742).
                    let style = t.char_runs().into_iter().next().map(|r| r.style).unwrap_or_default();
                    let para = t.paragraph_runs().into_iter().next().map(|r| r.style).unwrap_or_default();
                    t.text = text.clone();
                    t.runs = vec![TextRun { len: t.text.len(), style }];
                    t.paragraphs = vec![ParagraphRun { len: t.text.len(), style: para }];
                    t.sync_summary();
                    // The compositor draws a type layer from its cache: clearing it left the
                    // layer blank until some other edit re-rendered it (#990).
                    crate::type_cmds::refresh_at(dpi, format, t);
                }
            }
            (VarKind::PixelReplacement { method, align, clip }, VarValue::Pixels(path)) => {
                replace_pixels(doc, def.layer, path, *method, *align, *clip)?;
            }
            _ => {} // value type doesn't match the variable kind: skip
        }
    }
    Ok(())
}

/// Replace a pixel layer's content with an image file, scaled (method) and aligned.
fn replace_pixels(doc: &mut Document, layer: LayerId, path: &str, method: PixelMethod, align: PixelAlign, clip: bool) -> Result<()> {
    let target = doc.layer(layer).and_then(|l| l.surface()).map(|s| s.content_bounds()).filter(|r| !r.is_empty()).unwrap_or_else(|| doc.bounds());
    if target.is_empty() {
        return Ok(());
    }
    let fmt = doc.pixel_format();
    // The path is stored in the document's data sets.
    let file = crate::doc_path::resolve(path).map_err(|why| crate::doc_path::refusal("the image", path, why))?;
    let bytes = std::fs::read(&file).map_err(|e| EngineError::Other(format!("read `{path}`: {e}")))?;
    let src = crate::file_cmds::import(path, &bytes)?;
    let img = crate::file_cmds::flattened(&src, fmt);
    let (iw, ih) = (src.size.width.max(1) as f64, src.size.height.max(1) as f64);
    let (tw, th) = (target.width() as f64, target.height() as f64);
    let (sx, sy) = match method {
        PixelMethod::Fit => {
            let k = (tw / iw).min(th / ih);
            (k, k)
        }
        PixelMethod::Fill => {
            let k = (tw / iw).max(th / ih);
            (k, k)
        }
        PixelMethod::Conform => (tw / iw, th / ih),
        PixelMethod::AsIs => (1.0, 1.0),
    };
    let scaled = if (sx - 1.0).abs() > 1e-9 || (sy - 1.0).abs() > 1e-9 { resize_surface(&img, sx, sy, Resample::Bicubic) } else { img };
    let (sw, sh) = (iw * sx, ih * sy);
    // Aligned placement within the target rect.
    let fx = match align {
        PixelAlign::TopLeft | PixelAlign::CenterLeft | PixelAlign::BottomLeft => 0.0,
        PixelAlign::TopRight | PixelAlign::CenterRight | PixelAlign::BottomRight => 1.0,
        _ => 0.5,
    };
    let fy = match align {
        PixelAlign::TopLeft | PixelAlign::TopCenter | PixelAlign::TopRight => 0.0,
        PixelAlign::BottomLeft | PixelAlign::BottomCenter | PixelAlign::BottomRight => 1.0,
        _ => 0.5,
    };
    let dx = (target.x0 as f64 + (tw - sw) * fx).round() as i32;
    let dy = (target.y0 as f64 + (th - sh) * fy).round() as i32;
    let placed = translate_surface(&scaled, dx, dy);
    let placed = if clip { photocraft_algo::resample::crop_surface(&placed, target) } else { placed };
    if let Some(l) = doc.layer_mut(layer)
        && let LayerContent::Raster(sfc) = &mut l.content
    {
        *sfc = placed;
    }
    Ok(())
}

/// Pixel Replacement reads image files, so an untrusted session's gate judges each path a data
/// set would read: whether it is applied or exported, the path is document data.
fn authorize_pixel_paths(s: &Session, set: &DataSet) -> Result<()> {
    if let Some(auth) = s.authorize {
        for dv in &set.values {
            if let VarValue::Pixels(path) = &dv.value {
                auth("image.applyDataSet", &json!({"path": path}))?;
            }
        }
    }
    Ok(())
}

fn apply_data_set(s: &mut Session, p: &Value) -> Result<Value> {
    let (set, idx) = resolve_set(s, p, "image.applyDataSet")?;
    let vars = s.active().ok_or(EngineError::NoDocument)?.doc.variables.clone();
    authorize_pixel_paths(s, &set)?;
    s.edit(&format!("Apply Data Set \"{}\"", set.name), |doc, _| apply_to_doc(doc, &vars, &set, "image.applyDataSet"))?;
    set_vars(s, |v| v.active = Some(idx))?;
    Ok(json!({"applied": set.name, "index": idx}))
}

/// Resolve a data set from `{name}` or `{index}`.
fn resolve_set(s: &Session, p: &Value, cmd: &str) -> Result<(DataSet, usize)> {
    let vars = &s.active().ok_or(EngineError::NoDocument)?.doc.variables;
    if let Some(value) = p.get("name").filter(|value| !value.is_null()) {
        let name = value.as_str().filter(|name| !name.trim().is_empty()).ok_or_else(|| bad(cmd, "name must be a non-empty string"))?;
        let i = vars.data_set_index(name).ok_or_else(|| bad(cmd, format!("no data set `{name}`")))?;
        Ok((vars.data_sets[i].clone(), i))
    } else if let Some(value) = p.get("index").filter(|value| !value.is_null()) {
        let i = value.as_u64().and_then(|i| usize::try_from(i).ok()).ok_or_else(|| bad(cmd, "index must be a valid non-negative integer"))?;
        vars.data_sets.get(i).map(|d| (d.clone(), i)).ok_or_else(|| bad(cmd, format!("no data set at index {i}")))
    } else {
        Err(bad(cmd, "need name or index"))
    }
}

/// Import data sets from a CSV: the header row holds variable names, each later row is a data set.
/// A value is a boolean (true/false) for a Visibility variable, a path for a Pixel Replacement
/// variable, else text. The first column may be a data-set name (header empty or `DataSet`).
fn import_data_sets(s: &mut Session, p: &Value) -> Result<Value> {
    let path = p.get("path").and_then(Value::as_str).ok_or_else(|| bad("file.import.variableDataSets", "need `path`"))?;
    let text = std::fs::read_to_string(path).map_err(|e| EngineError::Other(format!("read `{path}`: {e}")))?;
    import_data_sets_text(s, &text, p)
}

/// The body of `file.import.variableDataSets` over CSV text already read: automation reads the
/// file beneath its read root and hands the text over (#3216).
pub fn import_data_sets_text(s: &mut Session, text: &str, p: &Value) -> Result<Value> {
    let delim = match p.get("delimiter") {
        None | Some(Value::Null) => b',',
        Some(Value::String(delimiter)) if delimiter.len() == 1 && delimiter.is_ascii() => delimiter.as_bytes()[0],
        Some(_) => return Err(bad("file.import.variableDataSets", "delimiter must be one ASCII character")),
    };
    // Excel's "CSV UTF-8" starts with a byte order mark that is not part of the first header cell.
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let vars = s.active().ok_or(EngineError::NoDocument)?.doc.variables.clone();
    let mut records = csv_records(text, "file.import.variableDataSets")?.into_iter().filter(|r| !r.trim().is_empty());
    let header: Vec<String> = records.next().map(|h| split_csv(h, delim, "file.import.variableDataSets")).transpose()?.unwrap_or_default();
    if header.is_empty() {
        return Err(bad("file.import.variableDataSets", "empty CSV"));
    }
    let named = header[0].trim().is_empty() || header[0].eq_ignore_ascii_case("dataset");
    let start = if named { 1 } else { 0 };
    let mut columns = std::collections::HashSet::new();
    for var in header.iter().skip(start).filter(|var| vars.def(var).is_some()) {
        if !columns.insert(var.as_str()) {
            return Err(bad("file.import.variableDataSets", format!("duplicate variable column {var}")));
        }
    }
    let mut set_names = std::collections::HashSet::new();
    let mut sets = Vec::new();
    for (row, record) in records.enumerate() {
        let cells = split_csv(record, delim, "file.import.variableDataSets")?;
        if cells.len() != header.len() {
            return Err(bad("file.import.variableDataSets", format!("row {} has {} fields; expected {}", row + 2, cells.len(), header.len())));
        }
        let name = if named {
            cells.first().cloned().filter(|c| !c.trim().is_empty()).unwrap_or_else(|| format!("Data Set {}", row + 1))
        } else {
            format!("Data Set {}", row + 1)
        };
        if !set_names.insert(name.clone()) {
            return Err(bad("file.import.variableDataSets", format!("row {} duplicates data-set name {name}", row + 2)));
        }
        let mut values = Vec::new();
        for (ci, var) in header.iter().enumerate().skip(start) {
            let Some(cell) = cells.get(ci) else { continue };
            let Some(def) = vars.def(var) else { continue };
            if matches!(def.kind, VarKind::PixelReplacement { .. }) && cell.trim().is_empty() {
                continue;
            }
            let value = match def.kind {
                VarKind::Visibility => {
                    let visible = match cell.trim().to_ascii_lowercase().as_str() {
                        "" | "false" | "0" | "no" | "hidden" | "off" => false,
                        "true" | "1" | "yes" | "visible" | "on" => true,
                        _ => return Err(bad("file.import.variableDataSets", format!("row {} has an invalid visibility value for {}", row + 2, var))),
                    };
                    VarValue::Visibility(visible)
                }
                VarKind::PixelReplacement { .. } => VarValue::Pixels(cell.clone()),
                VarKind::TextReplacement => VarValue::Text(cell.clone()),
            };
            values.push(DataValue { variable: var.clone(), value });
        }
        sets.push(DataSet { name, values });
    }
    let n = sets.len();
    set_vars(s, |v| v.data_sets = sets)?;
    Ok(json!({"imported": n}))
}

/// Split logical CSV records without changing line endings inside quoted fields.
fn csv_records<'a>(text: &'a str, cmd: &str) -> Result<Vec<&'a str>> {
    let mut chars = text.char_indices().peekable();
    let mut records = Vec::new();
    let mut start = 0;
    let mut quoted = false;
    while let Some((end, c)) = chars.next() {
        if c == '"' {
            if quoted && chars.peek().is_some_and(|(_, next)| *next == '"') {
                // Escaped quote pair inside a quoted field.
                chars.next();
            } else {
                quoted = !quoted;
            }
        } else if c == '\n' && !quoted {
            let record = text.get(start..end).ok_or_else(|| bad(cmd, "invalid CSV character boundary"))?;
            records.push(record.strip_suffix('\r').unwrap_or(record));
            start = end.saturating_add(1);
        }
    }
    if quoted {
        return Err(bad(cmd, "CSV ends inside an unterminated quoted field"));
    }
    if let Some(record) = text.get(start..) {
        if !record.is_empty() {
            records.push(record.strip_suffix('\r').unwrap_or(record));
        }
    }
    Ok(records)
}

/// Split one logical CSV record, rejecting quotes in unquoted fields and junk after a closing quote.
fn split_csv(line: &str, delim: u8, cmd: &str) -> Result<Vec<String>> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_q = false;
    let mut after_quote = false;
    let delim = char::from(delim);
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if in_q {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cur.push('"');
                    chars.next();
                } else {
                    in_q = false;
                    after_quote = true;
                }
            } else {
                cur.push(c);
            }
        } else if after_quote {
            if c == delim {
                out.push(std::mem::take(&mut cur));
                after_quote = false;
            } else if c.is_ascii_whitespace() {
                cur.push(c);
            } else {
                return Err(bad(cmd, "unexpected character after a closing CSV quote"));
            }
        } else if c == delim {
            out.push(std::mem::take(&mut cur));
        } else if c == '"' {
            if cur.is_empty() {
                in_q = true;
            } else {
                return Err(bad(cmd, "quote inside an unquoted CSV field"));
            }
        } else {
            cur.push(c);
        }
    }
    if in_q {
        return Err(bad(cmd, "CSV field has an unterminated quote"));
    }
    out.push(cur);
    Ok(out)
}

/// Apply each data set in turn and export the flattened document, restoring the original after./// Apply each data set in turn and export the flattened document, restoring the original after.
/// `{dir, format?("png"), dataSets?[names]}` → `{files:[…],count}`.
fn export_as_files(s: &mut Session, p: &Value) -> Result<Value> {
    let dir = p.get("dir").and_then(Value::as_str).filter(|dir| !dir.trim().is_empty()).ok_or_else(|| bad("file.export.dataSetsAsFiles", "need a non-empty dir"))?.to_string();
    // The directory appears only once the batch has been planned, as it always did, so a batch
    // rejected for colliding names still leaves no directory behind.
    let mut made_dir = false;
    let names = export_data_sets_with(s, p, |name, bytes| {
        if !made_dir {
            std::fs::create_dir_all(&dir).map_err(|e| EngineError::Other(format!("mkdir `{dir}`: {e}")))?;
            made_dir = true;
        }
        crate::file_cmds::write_file(&format!("{dir}/{name}"), bytes)
    })?;
    let files: Vec<String> = names.iter().map(|name| format!("{dir}/{name}")).collect();
    let count = files.len();
    Ok(json!({"files": files, "count": count}))
}

/// The bodies of `file.export.dataSetsAsFiles`, streamed to `write` as a single-component
/// filename plus its bytes: one flattened file per data set. The whole batch is planned first,
/// so colliding names are rejected before any file is written, and automation writes exactly
/// these bytes beneath its write root (#3216) — the two paths cannot drift. Returns the
/// filenames written, in order.
pub fn export_data_sets_with(s: &Session, p: &Value, mut write: impl FnMut(&str, &[u8]) -> Result<()>) -> Result<Vec<String>> {
    let format = match p.get("format") {
        None | Some(Value::Null) => "png",
        Some(Value::String(format)) if !format.trim().is_empty() => format.as_str(),
        Some(_) => return Err(bad("file.export.dataSetsAsFiles", "format must be a non-empty string")),
    };
    let st = s.active().ok_or(EngineError::NoDocument)?;
    let original = st.doc.clone();
    let vars = original.variables.clone();
    let wanted: Option<Vec<String>> = match p.get("dataSets") {
        None | Some(Value::Null) => None,
        Some(Value::Array(items)) => {
            let mut names = Vec::with_capacity(items.len());
            for (index, item) in items.iter().enumerate() {
                let name = item.as_str().filter(|name| !name.trim().is_empty())
                    .ok_or_else(|| bad("file.export.dataSetsAsFiles", format!("dataSets[{index}] must be a non-empty name")))?;
                if names.iter().any(|existing| existing == name) {
                    return Err(bad("file.export.dataSetsAsFiles", format!("dataSets[{index}] duplicates {name}")));
                }
                names.push(name.to_string());
            }
            Some(names)
        }
        Some(_) => return Err(bad("file.export.dataSetsAsFiles", "dataSets must be an array of names")),
    };
    let sets: Vec<DataSet> = vars.data_sets.iter().filter(|d| wanted.as_ref().is_none_or(|w| w.contains(&d.name))).cloned().collect();
    if sets.is_empty() {
        return Err(bad("file.export.dataSetsAsFiles", "no data sets to export"));
    }
    // Judge every image path before anything is written, as Apply Data Set does.
    for set in &sets {
        authorize_pixel_paths(s, set)?;
    }
    // Filename template: `{name}` (sanitised data-set name), `{index}` (1-based). Default `{name}`.
    let template = match p.get("naming") {
        None | Some(Value::Null) => "{name}",
        Some(Value::String(template)) if !template.trim().is_empty() => template.as_str(),
        Some(_) => return Err(bad("file.export.dataSetsAsFiles", "naming must be a non-empty string")),
    };
    // A document name is not a path: a separator in it, or a stem of `.` / `..` before a `/` in
    // the template, must not leave `dir`.
    let doc_stem: String = original
        .name
        .rsplit_once('.')
        .map_or(original.name.as_str(), |(a, _)| a)
        .chars()
        .map(|c| if c.is_control() || "/\\<>:\"|?*".contains(c) { '_' } else { c })
        .collect();
    let doc_stem = if matches!(doc_stem.as_str(), "" | "." | "..") { "_".to_string() } else { doc_stem };
    // Plan the whole batch before writing: sanitised names or a constant template may collide.
    // Match the case-insensitive comparison used by the other batch exporters.
    let mut claimed = std::collections::HashMap::new();
    let mut names = Vec::new();
    for (n, set) in sets.iter().enumerate() {
        let safe: String = set.name.chars().map(|c| if c.is_alphanumeric() || c == '-' || c == '_' { c } else { '_' }).collect();
        let stem = template.replace("{name}", &safe).replace("{index}", &format!("{:03}", n + 1)).replace("{document}", &doc_stem);
        // Each folder the template makes is checked too: `{document}/{name}` of `nul.psd` would
        // otherwise write into the `nul` device.
        let name: String = format!("{stem}.{format}")
            .split_inclusive(['/', '\\'])
            .map(|part| {
                let sep = ["/", "\\"].into_iter().find(|s| part.ends_with(s)).unwrap_or("");
                crate::file_cmds::portable_device_name(part.strip_suffix(sep).unwrap_or(part).to_string()) + sep
            })
            .collect();
        if let Some(first) = claimed.insert(name.to_lowercase(), &set.name) {
            return Err(bad(
                "file.export.dataSetsAsFiles",
                format!("data sets `{first}` and `{}` resolve to the same output `{name}`; include {{index}} in `naming` to use distinct filenames", set.name),
            ));
        }
        names.push(name);
    }
    let mut written = Vec::new();
    for (set, name) in sets.iter().zip(&names) {
        let mut doc = (*original).clone();
        apply_to_doc(&mut doc, &vars, set, "file.export.dataSetsAsFiles")?;
        // An untrusted session's PSD export embeds no file a linked smart object names.
        let opts = photocraft_io::ExportOptions { read_linked_files: s.authorize.is_none(), ..Default::default() };
        let bytes = photocraft_io::export(&doc, format, &opts).map(|r| r.bytes).map_err(|e| EngineError::Other(format!("export `{}`: {e}", set.name)))?;
        write(name, &bytes)?;
        written.push(name.clone());
    }
    Ok(written)
}

fn list(s: &mut Session) -> Result<Value> {
    let v = &s.active().ok_or(EngineError::NoDocument)?.doc.variables;
    Ok(json!({
        "defs": v.defs.iter().map(|d| {
            merged(json!({"name": d.name, "layer": d.layer.0}), kind_json(&d.kind))
        }).collect::<Vec<_>>(),
        "dataSets": v.data_sets.iter().map(|ds| json!({
            "name": ds.name,
            "values": ds.values.iter().map(|dv| {
                merged(json!({"variable": dv.variable}), value_json(&dv.value))
            }).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "active": v.active,
    }))
}

macro_rules! spec {
    ($id:expr, $label:expr, $menu:expr, $params:expr, $run:expr) => {
        CommandSpec { id: $id, label: $label, menu: $menu, shortcut: None, params: $params, enabled: has_doc, journal: true, run: $run }
    };
    ($id:expr, $label:expr, $menu:expr, $params:expr, $enabled:expr, $run:expr) => {
        CommandSpec { id: $id, label: $label, menu: $menu, shortcut: None, params: $params, enabled: $enabled, journal: true, run: $run }
    };
}

pub fn specs() -> Vec<CommandSpec> {
    vec![
        spec!(
            "image.variables.define",
            "Define…",
            &["Image", "Variables"],
            "{defs:[{name, layer:id, type:visibility|textReplacement|pixelReplacement, method?:fit|fill|asIs|conform, align?, clip?}]} → {defs,dataSets,active}",
            |s, p| define(s, p)
        ),
        spec!(
            "image.variables.dataSets",
            "Data Sets…",
            &["Image", "Variables"],
            "{dataSets:[{name, values:[{variable, kind:visibility|text|pixels, value}]}], append?} → {defs,dataSets,active}",
            |s, p| data_sets(s, p)
        ),
        spec!(
            "image.applyDataSet",
            "Apply Data Set…",
            &["Image"],
            "{name|index} → {applied, index}: sets layer visibility/text/pixels from the data set (one history step)",
            has_data_sets,
            |s, p| apply_data_set(s, p)
        ),
        spec!(
            "image.variables.commit",
            "Commit Variables",
            &[],
            "{defs:[…], dataSets:[…], apply?:name}: replaces the dialog's variables and optionally applies one data set as a single atomic operation",
            |s, p| commit_dialog(s, p)
        ),
        spec!(
            "file.import.variableDataSets",
            "Variable Data Sets…",
            &["File", "Import"],
            "{path, delimiter?} → {imported}: CSV header = variable names, each row a data set (first column may be the data-set name)",
            |s, p| import_data_sets(s, p)
        ),
        spec!(
            "file.export.dataSetsAsFiles",
            "Data Sets as Files…",
            &["File", "Export"],
            "{dir, format?:png, dataSets?[names], naming?:\"{name}|{index}|{document}\"} → {files,count}: apply each data set and export the flattened document; colliding filenames are rejected before writing (include {index} to disambiguate)",
            has_data_sets,
            |s, p| export_as_files(s, p)
        ),
        CommandSpec {
            id: "variables.list",
            label: "List Variables",
            menu: &[],
            shortcut: None,
            journal: false,
            params: "{} → {defs,dataSets,active}",
            enabled: has_doc,
            run: |s, _| list(s),
        },
    ]
}

#[cfg(test)]
mod tests;
