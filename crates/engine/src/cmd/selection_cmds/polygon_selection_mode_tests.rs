//! Regression coverage for the non-feathered Polygonal Lasso combine path.

use serde_json::json;

use crate::Session;

fn session_with_selection() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
    s.execute("select.rect", json!({"x": 2, "y": 2, "width": 10, "height": 10})).unwrap();
    s
}

fn coverage(s: &Session, x: i32, y: i32) -> f32 {
    s.active().unwrap().doc.selection.as_ref()
        .map_or(0.0, |mask| mask.sample_channel(x, y, 0))
}

#[test]
fn polygon_add_preserves_the_existing_selection_and_adds_the_polygon() {
    let mut s = session_with_selection();
    super::polygon_selection(
        &mut s,
        "select.lasso",
        "Polygonal Lasso",
        &[(35.0, 15.0), (50.0, 15.0), (42.0, 30.0)],
        &json!({"mode": "add"}),
    ).unwrap();
    assert!(coverage(&s, 5, 5) >= 0.5, "Add must preserve the previous selection");
    assert!(coverage(&s, 42, 20) >= 0.5, "Add must include the polygon interior");
}

#[test]
fn polygon_rejects_invalid_combine_mode_before_creating_history() {
    let mut s = session_with_selection();
    let before = s.active().unwrap().history.past_len();
    let error = super::polygon_selection(
        &mut s,
        "select.lasso",
        "Polygonal Lasso",
        &[(35.0, 15.0), (50.0, 15.0), (42.0, 30.0)],
        &json!({"mode": "union"}),
    ).unwrap_err();
    assert!(error.to_string().contains("mode"));
    assert_eq!(s.active().unwrap().history.past_len(), before);
    assert!(coverage(&s, 5, 5) >= 0.5);
    assert!(coverage(&s, 42, 20) < 0.5);
}
