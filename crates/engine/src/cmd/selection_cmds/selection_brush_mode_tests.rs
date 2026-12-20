//! Regression coverage for Selection Brush combine modes and checked mode validation.

use serde_json::json;

use crate::Session;

fn session_with_selection() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
    s.execute("select.rect", json!({"x": 2, "y": 2, "width": 10, "height": 10})).unwrap();
    s
}

fn brush(s: &mut Session, x: f64, y: f64, mode: &str) {
    s.execute("select.brush", json!({
        "points": [[x, y, 1.0]],
        "size": 8.0,
        "hardness": 1.0,
        "opacity": 1.0,
        "mode": mode
    })).unwrap();
}

fn coverage(s: &Session, x: i32, y: i32) -> f32 {
    s.active().unwrap().doc.selection.as_ref()
        .map_or(0.0, |mask| mask.sample_channel(x, y, 0))
}

#[test]
fn selection_brush_add_preserves_existing_selection_and_adds_new_area() {
    let mut s = session_with_selection();
    brush(&mut s, 40.0, 20.0, "add");
    assert!(coverage(&s, 5, 5) >= 0.5, "Add must preserve the prior selection");
    assert!(coverage(&s, 40, 20) >= 0.5, "Add must include the brush stroke");
}

#[test]
fn selection_brush_replace_replaces_existing_selection() {
    let mut s = session_with_selection();
    brush(&mut s, 40.0, 20.0, "replace");
    assert!(coverage(&s, 5, 5) < 0.5, "Replace must discard the prior selection");
    assert!(coverage(&s, 40, 20) >= 0.5, "Replace must include the brush stroke");
}

#[test]
fn selection_brush_rejects_invalid_combine_modes_without_history_changes() {
    for mode in [json!("union"), json!(2), json!(null)] {
        let mut s = session_with_selection();
        let before = s.active().unwrap().history.past_len();
        let error = s.execute("select.brush", json!({
            "points": [[40.0, 20.0, 1.0]],
            "size": 8.0,
            "mode": mode
        })).unwrap_err();
        assert!(error.to_string().contains("mode"), "unexpected error: {error}");
        assert_eq!(s.active().unwrap().history.past_len(), before, "invalid mode must not create history");
        assert!(coverage(&s, 5, 5) >= 0.5, "invalid mode must not alter the existing selection");
        assert!(coverage(&s, 40, 20) < 0.5, "invalid mode must not apply the stroke");
    }
}

#[test]
fn selection_brush_rejects_explicit_non_numeric_pressure_without_history_changes() {
    let malformed = [
        json!([[40.0, 20.0, "firm"]]),
        json!([[40.0, 20.0, null]]),
        json!([{"x": 40.0, "y": 20.0, "pressure": "firm"}]),
        json!([{"x": 40.0, "y": 20.0, "pressure": null}]),
    ];
    for points in malformed {
        let mut s = session_with_selection();
        let before = s.active().unwrap().history.past_len();
        let error = s.execute("select.brush", json!({
            "points": points,
            "size": 8.0,
            "mode": "add"
        })).unwrap_err();
        assert!(error.to_string().contains("pressure"), "unexpected error: {error}");
        assert_eq!(s.active().unwrap().history.past_len(), before, "malformed pressure must not create history");
        assert!(coverage(&s, 5, 5) >= 0.5, "malformed pressure must preserve the existing selection");
        assert!(coverage(&s, 40, 20) < 0.5, "malformed pressure must not apply a stroke");
    }
}
