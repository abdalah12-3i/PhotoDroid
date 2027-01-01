//! File › Import › WIA Support. Windows Image Acquisition is a Windows-only API for scanners and
//! cameras; Photoshop shows this item only on Windows. The menu command is registered cross-platform
//! for parity, but device enumeration and image transfer are not wired yet, so it must report
//! unavailable even on Windows rather than implying that acquisition is implemented.

use serde_json::{Value, json};

use crate::commands::CommandSpec;
use crate::{Result, Session};

fn unavailable(_s: &Session) -> std::result::Result<(), String> {
    Err("WIA scanner/camera import is not implemented yet".into())
}

fn wia(_s: &mut Session, _p: &Value) -> Result<Value> {
    let note = if cfg!(target_os = "windows") {
        "WIA scanner/camera import is not implemented yet"
    } else {
        "WIA scanner/camera import is available on Windows only and is not implemented yet"
    };
    Ok(json!({"available": false, "devices": [], "note": note}))
}

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec {
        id: "file.import.wiaSupport",
        label: "WIA Support…",
        menu: &["File", "Import"],
        shortcut: None,
        params: r#"{} → {available, devices, note}: acquire from a scanner/camera (Windows only)"#,
        enabled: unavailable,
        journal: false,
        run: |s, p| wia(s, p),
    }]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_availability() {
        let mut s = Session::new();
        let r = s.execute("file.import.wiaSupport", json!({})).unwrap();
        assert!(!s.is_enabled("file.import.wiaSupport"), "an unimplemented acquisition route must be disabled in the menu");
        assert!(r["devices"].is_array());
        assert_eq!(r["available"], false, "the command must not claim acquisition works before WIA COM integration");
        assert!(r["note"].as_str().is_some_and(|note| note.contains("not implemented")));
    }
}
