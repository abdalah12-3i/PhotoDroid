//! File › Automate › Contact Sheet II and Create Droplet, File › Scripts › Statistics, Browse
//! and Script Events Manager, plus the session state the File-menu commands share
//! ([`FileMenuState`]).
//!
//! "Scripts" are PhotoCraft action scripts: JSON (`[[id, params], …]`, `{"steps": …}` or a
//! droplet) or a plain-text list with one `command.id {json params}` per line (`#` comments).
//! Droplets are JSON files (`.pcdroplet`) holding an action plus batch options; `photocraft-cli
//! droplet <file> <inputs…>` runs one, and on Unix a `.command` shim makes it
//! double-clickable / drop-target-able from the shell.
//!
//! Script events (Start Application, New / Open / Save / Close Document, Print, Export) are
//! bound in Preferences (`scriptEvents`) and fired by [`fire_event`]: the engine fires New,
//! Close, Print and Export itself; the app shell fires Start, Open and Save.

use photocraft_doc::{DocId, Layer, LayerContent};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::commands::CommandSpec;
use crate::file_cmds::{file_name, import, join, list_images, read_file, stem, write_file};
use crate::{EngineError, Result, Session};

fn bad(cmd: &str, msg: impl Into<String>) -> EngineError {
    EngineError::BadParams { cmd: cmd.into(), msg: msg.into() }
}

/// Photoshop ExtendScript / UXP script suffixes — not PhotoCraft JSON or command lists.
fn extendscript_ext(path: &str) -> Option<&str> {
    let name = path.rsplit(['/', '\\']).next().unwrap_or(path);
    let dot = name.rfind('.')?;
    let ext = &name[dot + 1..];
    let lower = ext.to_ascii_lowercase();
    matches!(lower.as_str(), "js" | "jsx" | "jsxbin" | "psjs" | "ccjs").then_some(ext)
}

fn reject_extendscript(cmd: &str, path: &str) -> Result<()> {
    match extendscript_ext(path) {
        Some(_) => Err(bad(cmd, "PhotoCraft scripts are JSON or command lists (one command.id {json} per line), not Photoshop ExtendScript (.js/.jsx)")),
        None => Ok(()),
    }
}

/// Session state of the File-menu commands (not saved, not history).
#[derive(Clone, Debug, Default)]
pub struct FileMenuState {
    /// View › Lock Slices.
    pub slices_locked: bool,
    /// Documents with File › Generate › Image Assets on.
    pub image_assets: Vec<DocId>,
    /// File › Print settings used last (Print One Copy repeats them).
    pub last_print: Option<Value>,
    /// Save for Web settings used last.
    pub last_web: Option<Value>,
    /// Results of the most recent script event (for inspection), newest last, capped.
    pub event_log: Vec<Value>,
    /// Set while event scripts run, so their commands don't fire events recursively.
    pub firing: bool,
}

// ---------- scripts ----------

/// Parses an action script: JSON (array of steps, `{"steps"|"action": …}`, a droplet) or one
/// `command.id {json}` per line.
pub fn parse_script(text: &str) -> Result<Vec<(String, Value)>> {
    let cmd = "file.scripts.browse";
    let t = text.trim_start_matches('\u{feff}').trim();
    if t.starts_with('[') || t.starts_with('{') {
        let v: Value = serde_json::from_str(t).map_err(|e| bad(cmd, format!("script JSON: {e}")))?;
        return parse_action(&v, cmd);
    }
    let mut out = Vec::new();
    for (n, line) in t.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') || line.starts_with("//") {
            continue;
        }
        let (id, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(a, b)| (a, b.trim()));
        let params = if rest.is_empty() { json!({}) } else { serde_json::from_str(rest).map_err(|e| bad(cmd, format!("line {}: {e}", n + 1)))? };
        out.push((id.to_string(), params));
    }
    Ok(out)
}

/// The steps of a JSON action: an array of steps (`[id, params]`, `{"command", "params"}` or a
/// bare id), `{"steps"|"action": …}` (a recorded action) or a droplet. `cmd` names the caller in
/// errors.
pub fn parse_action(v: &Value, cmd: &str) -> Result<Vec<(String, Value)>> {
    let steps = match v {
        Value::Array(_) => v,
        Value::Object(o) => {
            o.get("steps").or_else(|| o.get("action").and_then(|a| a.get("steps").or(Some(a)))).ok_or_else(|| bad(cmd, "an action object needs \"steps\""))?
        }
        _ => return Err(bad(cmd, "an action must be an array of steps or an object")),
    };
    parse_steps(steps, cmd)
}

fn parse_steps(v: &Value, cmd: &str) -> Result<Vec<(String, Value)>> {
    let arr = v.as_array().ok_or_else(|| bad(cmd, "steps must be an array"))?;
    arr.iter()
        .map(|st| match st {
            Value::Array(a) if !a.is_empty() => {
                Ok((a[0].as_str().ok_or_else(|| bad(cmd, "step id must be a string"))?.to_string(), a.get(1).cloned().unwrap_or(json!({}))))
            }
            Value::Object(o) => {
                let id = o.get("command").or_else(|| o.get("id")).and_then(Value::as_str).ok_or_else(|| bad(cmd, "step needs \"command\""))?;
                Ok((id.to_string(), o.get("params").cloned().unwrap_or(json!({}))))
            }
            Value::String(id) => Ok((id.clone(), json!({}))),
            _ => Err(bad(cmd, "each step is [id, params], {\"command\", \"params\"} or an id")),
        })
        .collect()
}

fn check_known(steps: &[(String, Value)], cmd: &str) -> Result<()> {
    match steps.iter().find(|(id, _)| crate::commands::find(id).is_none()) {
        Some((id, _)) => Err(bad(cmd, format!("unknown command `{id}` in the script"))),
        None => Ok(()),
    }
}

/// Scripts nested in scripts, and steps one top-level script (with everything it calls) may run:
/// a script can name others, so a graph that calls each of the previous ones twice is exponential.
const MAX_SCRIPT_DEPTH: u8 = 16;
pub(crate) const MAX_SCRIPT_STEPS: u64 = crate::actions_cmds::MAX_PLAYBACK_STEPS;

/// Direct Batch file errors remain script results; called action failures stop later script steps.
fn run_steps(s: &mut Session, steps: &[(String, Value)]) -> Vec<Value> {
    let mut results = Vec::new();
    for (id, params) in steps {
        s.actions.script_steps = s.actions.script_steps.saturating_add(1);
        if s.actions.script_steps > MAX_SCRIPT_STEPS {
            results.push(json!({"command": id, "error": format!("the script ran more than {MAX_SCRIPT_STEPS} steps in all (scripts calling scripts)")}));
            break;
        }
        match s.execute(id, params.clone()) {
            Ok(r) => {
                // Direct Batch calls report file errors successfully to scripts, but running out of
                // script steps, a cancel or a failed error log stops it. Called actions still fail it.
                let failure = if id == "file.automate.batch" { crate::actions_cmds::batch_stop(&r) } else { crate::actions_cmds::nested_failure(id, &r) };
                match failure {
                    Some(error) => {
                        results.push(json!({"command": id, "result": r, "error": error}));
                        break;
                    }
                    None => results.push(json!({"command": id, "result": r})),
                }
            }
            Err(e) => {
                results.push(json!({"command": id, "error": e.to_string()}));
                break;
            }
        }
    }
    results
}

/// File › Scripts › Browse…: run a script file on the session.
fn browse(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.scripts.browse";
    let path = match p.get("path") {
        None | Some(Value::Null) => None,
        Some(Value::String(path)) if !path.trim().is_empty() => Some(path.as_str()),
        Some(_) => return Err(bad(cmd, "`path` must be a non-empty script file path")),
    };
    let script = match p.get("script") {
        None | Some(Value::Null) => None,
        Some(Value::String(text)) => Some(text.as_str()),
        Some(_) => return Err(bad(cmd, "`script` must be text")),
    };
    if let Some(name) = p.get("name") {
        let name = name.as_str().ok_or_else(|| bad(cmd, "`name` must be a string"))?;
        reject_extendscript(cmd, name)?;
    }
    if let Some(path) = path {
        reject_extendscript(cmd, path)?;
    }
    let has_steps = p.get("steps").is_some_and(|value| !value.is_null());
    if (path.is_some() as usize) + (script.is_some() as usize) + (has_steps as usize) != 1 {
        return Err(bad(cmd, "give exactly one of `path` (a script file), `script` (its text) or `steps`"));
    }
    let steps = match (path, script, p.get("steps")) {
        (Some(path), None, _) => {
            let bytes = read_file(path)?;
            let text = std::str::from_utf8(&bytes).map_err(|e| bad(cmd, format!("script file must be UTF-8: {e}")))?;
            parse_script(text)?
        },
        (None, Some(text), _) => parse_script(text)?,
        (None, None, Some(v)) => parse_steps(v, cmd)?,
        _ => return Err(bad(cmd, "give exactly one script source")),
    };
    check_known(&steps, cmd)?;
    if s.actions.script_depth >= MAX_SCRIPT_DEPTH {
        return Err(bad(cmd, format!("scripts are nested more than {MAX_SCRIPT_DEPTH} deep")));
    }
    if s.actions.script_depth == 0 {
        s.actions.script_steps = 0;
    }
    s.actions.script_depth += 1;
    let results = run_steps(s, &steps);
    s.actions.script_depth -= 1;
    let ok = results.iter().all(|r| r.get("error").is_none());
    Ok(json!({"steps": steps.len(), "ok": ok, "results": results}))
}

// ---------- Script Events Manager ----------

/// Events a script can be bound to (Photoshop's Script Events Manager list).
pub const EVENTS: [(&str, &str); 8] = [
    ("startApplication", "Start Application"),
    ("newDocument", "New Document"),
    ("openDocument", "Open Document"),
    ("saveDocument", "Save Document"),
    ("closeDocument", "Close Document"),
    ("print", "Print Document"),
    ("export", "Export Document"),
    ("everything", "Everything"),
];

/// One event → script binding.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScriptBinding {
    pub event: String,
    /// A script file (see [`parse_script`]).
    pub script: Option<String>,
    /// Or inline steps (an action).
    pub steps: Option<Value>,
    /// Display name (the action's name).
    pub name: String,
}

/// Preferences › Script Events Manager.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ScriptEvents {
    /// "Enable Events to Run Scripts/Actions".
    pub enabled: bool,
    pub bindings: Vec<ScriptBinding>,
}

fn script_events(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.scripts.scriptEventsManager";
    let mut ev = s.prefs().script_events.clone();
    if let Some(value) = p.get("enabled") {
        ev.enabled = value.as_bool().ok_or_else(|| bad(cmd, "\"enabled\" must be a boolean"))?;
    }
    if let Some(value) = p.get("removeAll") {
        let remove_all = value.as_bool().ok_or_else(|| bad(cmd, "\"removeAll\" must be a boolean"))?;
        if remove_all {
            ev.bindings.clear();
        }
    }
    if let Some(value) = p.get("remove") {
        let i = value.as_u64().ok_or_else(|| bad(cmd, "\"remove\" must be a non-negative integer"))?;
        if i as usize >= ev.bindings.len() {
            return Err(bad(cmd, format!("no binding {i}")));
        }
        ev.bindings.remove(i as usize);
    }
    // The dialog's flat form: "event" + "script" at the top level means add. An empty
    // script field is the dialog's default and means no new binding.
    let flat_script = match p.get("script") {
        None | Some(Value::Null) => None,
        Some(Value::String(value)) if value.trim().is_empty() => None,
        Some(Value::String(value)) => Some(value.as_str()),
        Some(_) => return Err(bad(cmd, "flat form `script` must be a file path string")),
    };
    let flat = if let Some(script) = flat_script {
        if p.get("add").is_some() {
            return Err(bad(cmd, "use either `add` or the flat `event`/`script` fields, not both"));
        }
        let event = p.get("event").and_then(Value::as_str).ok_or_else(|| bad(cmd, "flat form needs a string `event`"))?;
        let name = match p.get("name") {
            None | Some(Value::Null) => Value::Null,
            Some(Value::String(value)) => json!(value),
            Some(_) => return Err(bad(cmd, "`name` must be a string")),
        };
        Some(json!({"event": event, "script": script, "name": name}))
    } else {
        None
    };
    if let Some(a) = p.get("add").cloned().or(flat).as_ref() {
        let event = a.get("event").and_then(Value::as_str).ok_or_else(|| bad(cmd, "add needs \"event\""))?;
        if !EVENTS.iter().any(|(id, _)| *id == event) {
            return Err(bad(cmd, format!("unknown event `{event}` ({})", EVENTS.map(|e| e.0).join("|"))));
        }
        let script = match a.get("script") {
            Some(value) => {
                let path = value.as_str().filter(|path| !path.trim().is_empty())
                    .ok_or_else(|| bad(cmd, "\"script\" must be a non-empty file path"))?;
                reject_extendscript(cmd, path)?;
                Some(path.to_string())
            }
            None => None,
        };
        let steps = a.get("steps").cloned();
        if script.is_some() == steps.is_some() {
            return Err(bad(cmd, "add needs exactly one of \"script\" (a file) or \"steps\" (an action)"));
        }
        if let Some(st) = &steps {
            check_known(&parse_steps(st, cmd)?, cmd)?;
        }
        let name = match a.get("name") {
            None | Some(Value::Null) => None,
            Some(Value::String(value)) if !value.is_empty() => Some(value.clone()),
            Some(Value::String(_)) => None,
            Some(_) => return Err(bad(cmd, "`name` must be a string")),
        }.unwrap_or_else(|| script.as_deref().map(file_name).unwrap_or_else(|| "Action".into()));
        ev.bindings.push(ScriptBinding { event: event.into(), script, steps, name });
        let enable = a.get("enable").map(|value| value.as_bool().ok_or_else(|| bad(cmd, "\"enable\" must be a boolean"))).transpose()?.unwrap_or(true);
        if enable {
            ev.enabled = true;
        }
    }
    let changed = ev != s.prefs().script_events;
    if changed {
        s.edit_prefs(|pr| pr.script_events = ev.clone());
    }
    let events: Vec<Value> = EVENTS.iter().map(|(id, label)| json!({"id": id, "label": label})).collect();
    Ok(json!({"enabled": ev.enabled, "bindings": ev.bindings, "events": events}))
}

/// Runs the scripts bound to `event` (when Script Events are enabled). Returns how many ran.
pub fn fire_event(s: &mut Session, event: &str) -> usize {
    if s.file_menu.firing {
        return 0;
    }
    let ev = &s.prefs().script_events;
    if !ev.enabled {
        return 0;
    }
    let jobs: Vec<ScriptBinding> = ev.bindings.iter().filter(|b| b.event == event || b.event == "everything").cloned().collect();
    if jobs.is_empty() {
        return 0;
    }
    s.file_menu.firing = true;
    for b in &jobs {
        let steps = match (&b.steps, &b.script) {
            (Some(st), _) => parse_steps(st, "scriptEvent"),
            (None, Some(path)) => read_file(path).and_then(|bytes| {
                let text = std::str::from_utf8(&bytes).map_err(|e| bad("scriptEvent", format!("script file must be UTF-8: {e}")))?;
                parse_script(text)
            }),
            _ => Ok(Vec::new()),
        };
        let entry = match steps {
            Ok(steps) => json!({"event": event, "binding": b.name, "results": run_steps(s, &steps)}),
            Err(e) => json!({"event": event, "binding": b.name, "error": e.to_string()}),
        };
        s.file_menu.event_log.push(entry);
    }
    let n = s.file_menu.event_log.len();
    if n > 32 {
        s.file_menu.event_log.drain(..n - 32);
    }
    s.file_menu.firing = false;
    jobs.len()
}

/// Called by `Session::execute` after every successful command: keeps layer-based slices on
/// their layers and fires the engine-side script events.
pub(crate) fn after_command(s: &mut Session, id: &str) {
    crate::slice_cmds::refresh(s);
    let event = match id {
        "file.new" => "newDocument",
        "file.close" | "file.closeAll" | "file.closeOthers" => "closeDocument",
        _ => return,
    };
    fire_event(s, event);
}

/// App shell hooks for the events only it sees.
pub fn document_opened(s: &mut Session) {
    fire_event(s, "openDocument");
}

/// After the shell saved document `doc`: Save Document scripts and Image Assets.
/// The script runs first and may close or reorder tabs, so asset generation resolves the saved
/// document's identity again: a script that closed a different tab must not skip its assets, and
/// one that closed the saved document must not generate a replacement tab's (#11121).
pub fn document_saved(s: &mut Session, doc: photocraft_doc::DocId) -> Option<Value> {
    fire_event(s, "saveDocument");
    let index = s.documents().iter().position(|st| st.doc.id == doc)?;
    crate::web_cmds::on_saved(s, index)
}

// ---------- Create Droplet ----------

/// Resolve the enabled steps of the saved action chosen for a droplet: by name within `set` when
/// one is given (a loaded library can hold one name in two sets), else by name or index.
pub(crate) fn named_action_steps(s: &Session, p: &Value, cmd: &str) -> Result<Vec<(String, Value)>> {
    let index = match p.get("set").filter(|v| !v.is_null()) {
        Some(set) => {
            let set = set.as_str().ok_or_else(|| bad(cmd, "\"set\" must be a string"))?;
            let name = p.get("action").and_then(Value::as_str).ok_or_else(|| bad(cmd, "a set needs a named action"))?;
            s.actions
                .list
                .iter()
                .position(|a| a.name == name && a.set.as_deref() == Some(set))
                .ok_or_else(|| bad(cmd, format!("no action named `{name}` in set `{set}`")))?
        }
        None => crate::actions_cmds::resolve(&s.actions.list, p, cmd)?,
    };
    let action = s.actions.list.get(index).ok_or_else(|| bad(cmd, "the selected action no longer exists"))?;
    Ok(action.enabled_steps().map(|(_, step)| step.clone()).collect())
}

/// Save the chosen action's enabled steps and dependencies as a runnable droplet.
fn create_droplet(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.automate.createDroplet";
    let path = p.get("path").and_then(Value::as_str).filter(|v| !v.trim().is_empty()).ok_or_else(|| bad(cmd, "missing or empty \"path\" (where to save the droplet)"))?;
    let mut steps = match p.get("steps").or_else(|| p.get("action").filter(|v| v.is_array())) {
        Some(steps) => parse_steps(steps, cmd)?,
        None => named_action_steps(s, p, cmd)?,
    };
    // As in batch, the droplet's output folder replaces recorded saves, which are kept to mark the
    // result, and view steps don't apply.
    steps.retain(|(id, _)| crate::file_cmds::batch_keeps_step(id));
    let commands: Vec<_> = steps.iter().filter(|(id, _)| !crate::file_cmds::batch_save_point(id)).cloned().collect();
    check_known(&commands, cmd)?;
    // Play Action steps need their actions when the droplet runs on its own (#2794). Not under
    // `actions`: the CLI reads that key as an action set.
    let called = crate::actions_cmds::called_actions(&s.actions.list, &mut steps);
    let path = if path.ends_with(".pcdroplet") || path.ends_with(".json") { path.to_string() } else { format!("{path}.pcdroplet") };
    let name = match p.get("name") {
        None => stem(&path),
        Some(Value::String(value)) if !value.trim().is_empty() => value.clone(),
        Some(_) => return Err(bad(cmd, "`name` must be a non-empty string")),
    };
    let shim = match p.get("shim") {
        None => cfg!(unix),
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(bad(cmd, "`shim` must be true or false")),
    };
    if p.get("suffix").is_some() {
        return Err(bad(cmd, "`suffix` is not supported; use Batch naming settings instead"));
    }
    let mut options = serde_json::Map::new();
    for key in ["output", "format"] {
        if let Some(value) = p.get(key) {
            let text = value.as_str().filter(|text| !text.trim().is_empty())
                .ok_or_else(|| bad(cmd, format!("`{key}` must be a non-empty string")))?;
            options.insert(key.into(), json!(text));
        }
    }
    if let Some(value) = p.get("quality") {
        if !value.is_null() {
            let quality = value.as_f64().filter(|q| q.is_finite() && (0.0..=12.0).contains(q))
                .ok_or_else(|| bad(cmd, "`quality` must be a finite number from 0 to 12"))?;
            options.insert("quality".into(), json!(quality));
        }
    }
    if let Some(value) = p.get("overrideOpen") {
        let enabled = value.as_bool().ok_or_else(|| bad(cmd, "`overrideOpen` must be true or false"))?;
        options.insert("overrideOpen".into(), json!(enabled));
    }
    let steps_json: Vec<Value> = steps.iter().map(|(id, pr)| json!([id, pr])).collect();
    let mut droplet = json!({"photocraftDroplet": 1, "name": name, "action": {"name": name, "steps": steps_json}, "options": options});
    if !called.is_empty() {
        droplet["calledActions"] = json!(called);
    }
    let text = serde_json::to_string_pretty(&droplet).unwrap_or_default();
    write_file(&path, text.as_bytes())?;
    let shim_path = if shim { Some(write_shim(&path)?) } else { None };
    Ok(json!({"path": path, "shim": shim_path, "steps": steps.len()}))
}

/// A tiny shell script next to the droplet: drop files on it (or pass them) to run the droplet.
#[cfg(not(target_arch = "wasm32"))]
fn write_shim(droplet: &str) -> Result<String> {
    let abs = std::fs::canonicalize(droplet).map(|p| p.to_string_lossy().into_owned()).unwrap_or_else(|_| droplet.to_string());
    let base = abs.trim_end_matches(".pcdroplet").trim_end_matches(".json");
    let shim = format!("{base}.command");
    // Single quotes keep shell expansions inert; embedded quotes need to end the
    // quoted segment, emit a literal quote, then resume it.
    let quoted_abs = format!("'{}'", abs.replace('\'', "'\\''"));
    let body = format!(
        r#"#!/bin/sh
# PhotoCraft droplet: runs the action on the files given (or dropped).
if [ -n "${{PHOTOCRAFT_CLI:-}}" ]; then
  cli="$PHOTOCRAFT_CLI"
elif [ -x /Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli ]; then
  cli=/Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli
elif [ -x "$HOME/Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli" ]; then
  cli="$HOME/Applications/PhotoCraft.app/Contents/MacOS/photocraft-cli"
else
  cli=photocraft-cli
fi
exec "$cli" droplet {quoted_abs} "$@"
"#
    );
    crate::file_cmds::write_file(&shim, body.as_bytes())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        // The shim only has to run as the user who created it; 0o755 would also let every other
        // local account read and execute it.
        let _ = std::fs::set_permissions(&shim, std::fs::Permissions::from_mode(0o700));
    }
    Ok(shim)
}
#[cfg(target_arch = "wasm32")]
fn write_shim(_: &str) -> Result<String> {
    Err(EngineError::Other("no file system on the web".into()))
}

/// Runs a droplet file on inputs (files and/or folders).
fn run_droplet(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.automate.runDroplet";
    let path = p.get("droplet").or_else(|| p.get("path")).and_then(Value::as_str).filter(|path| !path.trim().is_empty())
        .ok_or_else(|| bad(cmd, "missing or empty \"droplet\" path"))?;
    let v: Value = serde_json::from_slice(&read_file(path)?).map_err(|e| bad(cmd, format!("{path}: {e}")))?;
    if v.get("photocraftDroplet").and_then(Value::as_u64) != Some(1) {
        return Err(bad(cmd, format!("{path} is not a supported PhotoCraft droplet version")));
    }
    let steps = v.get("action").and_then(|a| a.get("steps")).cloned().ok_or_else(|| bad(cmd, "droplet has no action"))?;
    let opts = match v.get("options") {
        None | Some(Value::Null) => json!({}),
        Some(Value::Object(_)) => v["options"].clone(),
        Some(_) => return Err(bad(cmd, "droplet options must be an object")),
    };
    if let Some(value) = opts.get("quality").filter(|value| !value.is_null()) {
        value.as_f64().filter(|quality| quality.is_finite() && (0.0..=12.0).contains(quality))
            .ok_or_else(|| bad(cmd, "droplet quality must be a finite number from 0 to 12"))?;
    }
    if let Some(value) = opts.get("overrideOpen") {
        value.as_bool().ok_or_else(|| bad(cmd, "droplet overrideOpen must be true or false"))?;
    }
    if opts.get("suffix").is_some() {
        return Err(bad(cmd, "droplet suffix is not a supported option; use the Batch naming settings instead"));
    }
    let mut inputs: Vec<String> = Vec::new();
    let raw: Vec<String> = match p.get("input").or_else(|| p.get("files")) {
        Some(Value::Array(a)) => a.iter().enumerate().map(|(index, value)| {
            value.as_str().filter(|path| !path.trim().is_empty()).map(str::to_string)
                .ok_or_else(|| bad(cmd, format!("input[{index}] must be a non-empty file path")))
        }).collect::<Result<Vec<_>>>()?,
        Some(Value::String(one)) if !one.trim().is_empty() => vec![one.clone()],
        Some(_) => return Err(bad(cmd, "`input` must be a non-empty path or an array of paths")),
        None => return Err(bad(cmd, "missing \"input\" (files or folders)")),
    };
    for i in raw {
        if std::path::Path::new(&i).is_dir() { inputs.extend(list_images(&i)?) } else { inputs.push(i) }
    }
    if inputs.is_empty() {
        return Err(bad(cmd, "no input images"));
    }
    let output_value = p.get("output").filter(|value| !value.is_null()).or_else(|| opts.get("output").filter(|value| !value.is_null()));
    let output = match output_value {
        Some(Value::String(value)) if !value.trim().is_empty() => value.clone(),
        Some(_) => return Err(bad(cmd, "`output` must be a non-empty folder path")),
        None => {
            let first = std::path::Path::new(&inputs[0]);
            join(&first.parent().map(|d| d.to_string_lossy().into_owned()).unwrap_or_default(), "droplet-output")
        }
    };
    let format = match opts.get("format") {
        None | Some(Value::Null) => json!("same"),
        Some(Value::String(value)) if !value.trim().is_empty() => json!(value),
        Some(_) => return Err(bad(cmd, "droplet format must be a non-empty string")),
    };
    let mut bp = json!({"steps": steps, "input": inputs, "output": output, "format": format});
    if let Some(name) = v.get("action").and_then(|action| action.get("name")).or_else(|| v.get("name")) {
        bp["action"] = name.clone();
    }
    // Override Open is saved with the droplet: a recorded Open then reads each dropped input.
    for key in ["quality", "overrideOpen"] {
        if let Some(value) = opts.get(key) {
            bp[key] = value.clone();
        }
    }
    if let Some(called) = v.get("calledActions") {
        bp["calledActions"] = called.clone();
    }
    let r = s.execute("file.automate.batch", bp)?;
    Ok(json!({"droplet": path, "output": output, "files": r["files"], "errors": r["errors"]}))
}

// ---------- Statistics ----------

fn statistics(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.scripts.statistics";
    let mode = match p.get("mode").or_else(|| p.get("stackMode")) {
        None => "median",
        Some(Value::String(value)) if !value.trim().is_empty() => value.as_str(),
        Some(_) => return Err(bad(cmd, "`mode` must be a non-empty stack mode name")),
    };
    let sm = photocraft_doc::StackMode::ALL
        .into_iter()
        .find(|m| m.id().eq_ignore_ascii_case(mode))
        .ok_or_else(|| bad(cmd, format!("unknown stack mode `{mode}`")))?;
    let input = p.get("input").or_else(|| p.get("paths")).cloned().ok_or_else(|| bad(cmd, "missing \"input\" (files or a folder)"))?;
    let align = match p.get("align") {
        None => false,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(bad(cmd, "`align` must be true or false")),
    };
    let r = s.execute("file.scripts.loadFilesIntoStack", json!({"paths": input, "align": align, "createSmartObject": true}))?;
    let n = r["layers"].as_u64().unwrap_or(0);
    let id = s.active().and_then(|d| d.doc.layers.first().map(|l| l.id)).ok_or(EngineError::NoDocument)?;
    s.select_layer(id)?;
    s.execute(&format!("layer.smartObjects.stackMode.{}", sm.id()), json!({"layer": id.0}))?;
    Ok(json!({"document": s.active_index(), "layer": id.0, "images": n, "mode": sm.id()}))
}

// ---------- Contact Sheet II ----------

fn units_px(v: f64, unit: &str, res: f64) -> f64 {
    match unit {
        "cm" => v * res / 2.54,
        "mm" => v * res / 25.4,
        "px" | "pixels" => v,
        _ => v * res,
    }
}

fn contact_sheet(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "file.automate.contactSheetII";
    let files: Vec<String> = match p.get("input").or_else(|| p.get("files")) {
        Some(Value::Array(a)) => a.iter().enumerate().map(|(index, value)| {
            value.as_str().filter(|path| !path.trim().is_empty()).map(str::to_string)
                .ok_or_else(|| bad(cmd, format!("input[{index}] must be a non-empty file path")))
        }).collect::<Result<Vec<_>>>()?,
        Some(Value::String(dir)) => list_images(dir)?,
        _ => return Err(bad(cmd, "missing \"input\" (a folder or an array of files)")),
    };
    if files.is_empty() {
        return Err(bad(cmd, "no images to place"));
    }
    // Reject malformed dialog values instead of silently replacing them with defaults or
    // clamping them into a different layout than the user requested.
    let number = |key: &str, default: f64, min: f64, max: f64, allow_zero: bool| -> Result<f64> {
        let Some(value) = p.get(key) else { return Ok(default) };
        let value = value.as_f64().filter(|v| v.is_finite())
            .ok_or_else(|| bad(cmd, format!("`{key}` must be a finite number")))?;
        if value < min || value > max || (!allow_zero && value == 0.0) {
            return Err(bad(cmd, format!("`{key}` must be in {min}..={max}")));
        }
        Ok(value)
    };
    let boolean = |key: &str, default: bool| -> Result<bool> {
        match p.get(key) {
            None => Ok(default),
            Some(Value::Bool(value)) => Ok(*value),
            Some(_) => Err(bad(cmd, format!("`{key}` must be true or false"))),
        }
    };
    let unit = match p.get("units") {
        None => "inches",
        Some(Value::String(v)) if ["inches", "inch", "cm", "mm", "px", "pixels"].contains(&v.as_str()) => v.as_str(),
        Some(_) => return Err(bad(cmd, "`units` must be inches, cm, mm or pixels")),
    };
    let res = number("resolution", 300.0, 1.0, 10_000.0, false)?;
    let width = number("width", 8.0, 0.001, 100_000.0, false)?;
    let height = number("height", 10.0, 0.001, 100_000.0, false)?;
    let pixel_width = units_px(width, unit, res).round();
    let pixel_height = units_px(height, unit, res).round();
    if !pixel_width.is_finite() || !pixel_height.is_finite() || !(16.0..=30_000.0).contains(&pixel_width) || !(16.0..=30_000.0).contains(&pixel_height) {
        return Err(bad(cmd, "converted page width and height must each be between 16 and 30000 pixels"));
    }
    let pw = pixel_width as u32;
    let ph = pixel_height as u32;
    let integer = |key: &str, default: u32| -> Result<u32> {
        let Some(value) = p.get(key) else { return Ok(default) };
        let n = value.as_f64().filter(|n| n.is_finite() && n.fract() == 0.0 && (1.0..=100.0).contains(n))
            .ok_or_else(|| bad(cmd, format!("`{key}` must be an integer from 1 to 100")))?;
        Ok(n as u32)
    };
    let cols = integer("columns", 5)?;
    let rows = integer("rows", 6)?;
    let auto = boolean("autoSpacing", true)?;
    let gap = (f64::from(pw.min(ph)) * 0.014).max(2.0);
    let spacing = |key: &str| -> Result<f64> {
        let value = number(key, 0.0, 0.0, 100_000.0, true)?;
        let px = units_px(value, unit, res);
        if !px.is_finite() || px > 30_000.0 { return Err(bad(cmd, format!("`{key}` is outside the supported spacing range"))); }
        Ok(px)
    };
    let hs = if auto { gap } else { spacing("horizontal")? };
    let vs = if auto { gap } else { spacing("vertical")? };
    let across = boolean("placeAcrossFirst", true)?;
    let rotate = boolean("rotateForBestFit", false)?;
    let caption = boolean("caption", true)?;
    let font = match p.get("font") {
        None => photocraft_text::fonts::DEFAULT_FAMILY.to_string(),
        Some(Value::String(v)) if !v.trim().is_empty() => v.clone(),
        Some(_) => return Err(bad(cmd, "`font` must be a non-empty font family")),
    };
    let font_pt = number("fontSize", 12.0, 0.1, 512.0, false)?;
    let flatten = boolean("flatten", false)?;
    let mode = match p.get("mode") {
        None => "rgb".to_string(),
        Some(Value::String(v)) if ["rgb", "gray", "grayscale", "cmyk", "lab"].contains(&v.as_str()) => v.clone(),
        Some(_) => return Err(bad(cmd, "`mode` must be rgb, gray, cmyk or lab")),
    };
    let depth = match p.get("depth") {
        None => 8,
        Some(value) if value.as_f64().is_some_and(|n| n == 8.0 || n == 16.0) => value.as_f64().unwrap() as u8,
        Some(_) => return Err(bad(cmd, "`depth` must be 8 or 16")),
    };
    let caption_px = if caption { font_pt * res / 72.0 * 1.5 } else { 0.0 };
    if hs * f64::from(cols + 1) >= f64::from(pw) || vs * f64::from(rows + 1) >= f64::from(ph) {
        return Err(bad(cmd, "horizontal or vertical spacing leaves no room for the requested grid"));
    }
    let cell_w = (f64::from(pw) - f64::from(cols + 1) * hs) / f64::from(cols);
    let cell_h = (f64::from(ph) - f64::from(rows + 1) * vs) / f64::from(rows);
    if caption && caption_px >= cell_h {
        return Err(bad(cmd, "caption font size is too large for the selected page height and row count"));
    }
    let box_h = (cell_h - caption_px).max(1.0);
    let per_page = (cols * rows) as usize;
    let mut docs = Vec::new();
    let mut placed = 0usize;
    let mut errors = Vec::new();
    for (page, chunk) in files.chunks(per_page).enumerate() {
        let name = if files.len() > per_page { format!("ContactSheet-{:03}", page + 1) } else { "ContactSheet-001".into() };
        s.execute("file.new", json!({"width": pw, "height": ph, "mode": mode, "depth": depth, "background": "white", "name": name}))?;
        let idx = s.active_index().ok_or(EngineError::NoDocument)?;
        if let Some(st) = s.active_mut() {
            std::sync::Arc::make_mut(&mut st.doc).resolution_dpi = res as f32;
        }
        let fmt = s.active().ok_or(EngineError::NoDocument)?.doc.pixel_format();
        for (k, path) in chunk.iter().enumerate() {
            let k = k as u32;
            let (c, r) = if across { (k % cols, k / cols) } else { (k / rows, k % rows) };
            let x0 = hs + f64::from(c) * (cell_w + hs);
            let y0 = vs + f64::from(r) * (cell_h + vs);
            let thumb = (|| -> Result<photocraft_doc::Surface> {
                let bytes = read_file(path)?;
                let src = import(&file_name(path), &bytes)?;
                let mut t = Session::new();
                t.add_document(src, None);
                let (w, h) = t.active().map(|d| (f64::from(d.doc.size.width), f64::from(d.doc.size.height))).unwrap_or((1.0, 1.0));
                let fit = |w: f64, h: f64| (cell_w / w).min(box_h / h);
                if rotate && fit(h, w) > fit(w, h) * 1.001 {
                    t.execute("image.imageRotation.90cw", json!({}))?;
                }
                let (w, h) = t.active().map(|d| (f64::from(d.doc.size.width), f64::from(d.doc.size.height))).unwrap_or((1.0, 1.0));
                let k = fit(w, h);
                let (tw, th) = ((w * k).round().max(1.0), (h * k).round().max(1.0));
                t.execute("image.imageSize", json!({"width": tw, "height": th, "resample": "bicubic"}))?;
                let d = &t.active().ok_or(EngineError::NoDocument)?.doc;
                let buf = photocraft_compose::flatten(d);
                let ox = (x0 + (cell_w - tw) / 2.0).round() as i32;
                let oy = (y0 + (box_h - th) / 2.0).round() as i32;
                let n = fmt.channels();
                let mut data = vec![0.0f32; buf.px.len() * n];
                for (px, out) in buf.px.iter().zip(data.chunks_exact_mut(n)) {
                    photocraft_raster::from_rgba_into(&fmt, *px, out);
                }
                let mut surf = photocraft_doc::Surface::new(fmt);
                surf.write_region(photocraft_geom::Rect::new(ox, oy, ox + tw as i32, oy + th as i32), &data);
                Ok(surf)
            })();
            let surf = match thumb {
                Ok(s) => s,
                Err(e) => {
                    errors.push(json!({"file": path, "error": e.to_string()}));
                    continue;
                }
            };
            let label = stem(path);
            s.edit("Contact Sheet", |doc, active| {
                let l = Layer::new(label.clone(), LayerContent::Raster(surf));
                *active = Some(l.id);
                doc.layers.push(l);
                Ok(())
            })?;
            placed += 1;
            if caption {
                let size_pt = font_pt;
                let baseline = y0 + box_h + caption_px * 0.72;
                s.execute("type.create", json!({"x": x0 + cell_w / 2.0, "y": baseline, "text": label, "font": font, "size": size_pt, "align": "center", "color": [0.0, 0.0, 0.0], "name": label}))?;
            }
        }
        if flatten {
            s.execute("layer.flattenImage", json!({}))?;
        }
        docs.push(idx);
    }
    Ok(json!({"documents": docs, "pages": docs.len(), "images": placed, "errors": errors, "width": pw, "height": ph}))
}

pub fn specs() -> Vec<CommandSpec> {
    macro_rules! spec {
        ($id:expr, $label:expr, $menu:expr, $params:expr, $enabled:expr, $run:expr) => {
            CommandSpec { id: $id, label: $label, menu: $menu, shortcut: None, params: $params, enabled: $enabled, journal: true, run: $run }
        };
    }
    let native = crate::file_cmds::native;
    vec![
        spec!(
            "file.automate.contactSheetII",
            "Contact Sheet II…",
            &["File", "Automate"],
            r##"{"input":folder|[paths],"units":"inches|cm|mm|pixels"="inches","width":8,"height":10,"resolution":ppi=300,"mode":"rgb|gray|cmyk|lab"="rgb","depth":8|16=8,"columns":5,"rows":6,"placeAcrossFirst":bool=true,"autoSpacing":bool=true,"horizontal":units?,"vertical":units?,"rotateForBestFit":bool=false,"caption":bool=true (file name as caption),"font":family?,"fontSize":pt=12,"flatten":bool=false} → {documents, pages, images}"##,
            native,
            contact_sheet
        ),
        spec!(
            "file.automate.createDroplet",
            "Create Droplet…",
            &["File", "Automate"],
            r##"{"path":str (.pcdroplet),"steps":[[id,params]…]?,"action":name|index|[steps]? (used only when steps is absent; named actions exclude disabled steps),"set":str? (with a named action: that set's action of the name),"name":str?,"output":folder?,"format":"same|png|jpg|…"?,"quality":0..12?,"shim":bool=true on Unix (writes <name>.command calling `photocraft-cli droplet`)} → {path, shim} (the actions its Play Action and Conditional steps call are saved in the droplet)"##,
            native,
            create_droplet
        ),
        spec!(
            "file.automate.runDroplet",
            "Run Droplet",
            &[],
            r##"{"droplet":path,"input":[files or folders],"output":folder? (default: droplet's, else <input folder>/droplet-output)} → {files, errors} (an input whose output name was already written in the run goes to errors)"##,
            native,
            run_droplet
        ),
        spec!(
            "file.scripts.statistics",
            "Statistics…",
            &["File", "Scripts"],
            r##"{"mode":"mean|median|maximum|minimum|range|summation|variance|standardDeviation|skewness|kurtosis|entropy"="median","input":folder|[paths],"align":bool=false (Auto-Align first)} → new document with one stack-mode smart object"##,
            native,
            statistics
        ),
        spec!(
            "file.scripts.browse",
            "Browse…",
            &["File", "Scripts"],
            r##"{"path":script file | "script":text | "steps":[[id,params]…]} (JSON action, or one `command.id {json}` per line) → {steps, ok, results}"##,
            |_| Ok(()),
            browse
        ),
        spec!(
            "file.scripts.scriptEventsManager",
            "Script Events Manager…",
            &["File", "Scripts"],
            r##"{"enabled":bool?,"add":{"event":"startApplication|newDocument|openDocument|saveDocument|closeDocument|print|export|everything","script":path?|"steps":[…]?,"name":str?}?,"remove":index?,"removeAll":bool?} → {enabled, bindings, events}"##,
            |_| Ok(()),
            script_events
        ),
    ]
}

#[cfg(test)]
#[path = "automate_cmds/tests.rs"]
mod tests;
