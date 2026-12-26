//! Magic Wand rejects malformed explicit parameters before starting a selection job.

use serde_json::{json, Value};

use crate::Session;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 32, "height": 24, "background": "white"})).unwrap();
    s
}

#[test]
fn magic_wand_rejects_malformed_parameters_without_history_changes() {
    let cases: Vec<(&str, Value)> = vec![
        ("x", json!("left")),
        ("x", Value::Null),
        ("y", json!([])),
        ("y", json!(1_000_001)),
        ("tolerance", json!("32")),
        ("tolerance", Value::Null),
        ("tolerance", json!(-0.1)),
        ("tolerance", json!(255.1)),
        ("contiguous", json!("yes")),
        ("antiAlias", json!(0)),
        ("sampleAllLayers", Value::Null),
    ];
    for (key, value) in cases {
        let mut s = session();
        let before = s.active().unwrap().history.past_len();
        let mut params = json!({"x": 8, "y": 8});
        params.as_object_mut().unwrap().insert(key.into(), value);
        let error = s.execute("select.magicWand", params).unwrap_err();
        assert!(error.to_string().contains(key), "unexpected error for {key}: {error}");
        assert_eq!(s.active().unwrap().history.past_len(), before, "{key} must not create history");
        assert!(s.active().unwrap().doc.selection.is_none(), "{key} must not create a selection");
    }
}

#[test]
fn magic_wand_accepts_documented_parameter_boundaries() {
    for tolerance in [0.0, 255.0] {
        let mut s = session();
        s.execute("select.magicWand", json!({
            "x": 8.0,
            "y": 8.0,
            "tolerance": tolerance,
            "contiguous": true,
            "antiAlias": false,
            "sampleAllLayers": false,
            "mode": "replace"
        })).unwrap();
    }
}
