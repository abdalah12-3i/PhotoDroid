//! Malformed Polygonal Lasso points must be rejected rather than silently discarded.

use serde_json::json;

use crate::Session;

fn session_with_selection() -> Session {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
    s.execute("select.rect", json!({"x": 2, "y": 2, "width": 10, "height": 10})).unwrap();
    s
}

#[test]
fn lasso_rejects_malformed_points_without_mutating_document_or_history() {
    let invalid_points = [
        json!([[5, 5], [20, 5], "not-a-point", [10, 20]]),
        json!([[5, 5], [20], [10, 20]]),
        json!([[5, 5], ["x", 5], [10, 20]]),
        json!([[5, 5], [20, 5], [1_000_001, 20]]),
        json!([[5, 5], [20, 5]]),
    ];
    for points in invalid_points {
        let mut s = session_with_selection();
        let before = s.active().unwrap().history.past_len();
        let error = super::lasso(&mut s, &json!({"points": points})).unwrap_err();
        assert!(error.to_string().contains("point"), "unexpected error: {error}");
        assert_eq!(s.active().unwrap().history.past_len(), before);
        assert!(s.active().unwrap().doc.selection.is_some(), "the prior selection must remain");
    }
}

#[test]
fn lasso_accepts_valid_two_coordinate_samples() {
    let mut s = Session::new();
    s.execute("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
    let result = super::lasso(
        &mut s,
        &json!({"points": [[10, 10], [40, 10], [25, 35]]}),
    ).unwrap();
    assert_eq!(result["selected"], true);
}

#[test]
fn lasso_rejects_malformed_option_types_without_creating_history() {
    let invalid_options = [
        json!({"antiAlias": "yes"}),
        json!({"feather": "soft"}),
        json!({"polygonal": 1}),
    ];
    for options in invalid_options {
        let mut s = Session::new();
        s.execute("file.new", json!({"width": 64, "height": 48, "background": "white"})).unwrap();
        let before = s.active().unwrap().history.past_len();
        let mut params = json!({"points": [[10, 10], [40, 10], [25, 35]]});
        for (key, value) in options.as_object().unwrap() {
            params[key] = value.clone();
        }
        let error = super::lasso(&mut s, &params).unwrap_err();
        assert!(error.to_string().contains("boolean") || error.to_string().contains("numeric"));
        assert_eq!(s.active().unwrap().history.past_len(), before);
        assert!(s.active().unwrap().doc.selection.is_none());
    }
}
