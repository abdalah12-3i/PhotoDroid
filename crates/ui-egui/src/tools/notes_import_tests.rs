use super::*;
use crate::file_dialog::{FileDialogAnswer, FileDialogRequest};

#[test]
fn notes_import_uses_a_filtered_picker_and_restores_the_requesting_document() {
    let mut source = photocraft_engine::Session::new();
    source.execute("file.new", json!({"width": 24, "height": 24})).unwrap();
    source.execute("notes.add", json!({"x": 4, "y": 5, "text": "imported note"})).unwrap();
    let bytes = photocraft_format::save_to_bytes(&source.active().unwrap().doc, &Default::default()).unwrap();

    let (show, asked) = crate::file_dialog::fake(vec![Some(FileDialogAnswer::Contents("source.pcraft".into(), bytes))]);
    let mut target = photocraft_engine::Session::new();
    target.execute("file.new", json!({"width": 32, "height": 32})).unwrap();
    let mut app = PhotocraftApp::new(target, crate::Services { file_dialog: Some(show), ..Default::default() });
    let requesting_doc = app.session.active().unwrap().doc.id;
    let ctx = egui::Context::default();

    let result = menu(&mut app, "file.import.notes", &json!({})).unwrap().unwrap();
    assert_eq!(result["fileDialog"], "open");
    app.poll_file_dialog(&ctx, None);

    assert!(matches!(
        asked.borrow().as_slice(),
        [FileDialogRequest::Open { multiple: false, extensions: Some(ext), .. }]
            if ext == &vec!["psd".to_string(), "psb".to_string(), "pcraft".to_string()]
    ));
    let active = app.session.active().unwrap();
    assert_eq!(active.doc.id, requesting_doc);
    assert_eq!(active.doc.notes.len(), 1);
    assert_eq!(active.doc.notes[0].text, "imported note");
    assert!(app.ui.analysis.notes, "successful import opens the Notes panel");
}

#[test]
fn notes_import_rejects_a_malformed_explicit_path_before_opening_a_picker() {
    let mut session = photocraft_engine::Session::new();
    session.execute("file.new", json!({"width": 16, "height": 16})).unwrap();
    let mut app = PhotocraftApp::new(session, crate::Services::default());
    let result = menu(&mut app, "file.import.notes", &json!({ "path": 42 }));
    assert!(result.is_none(), "explicit arguments are left for the engine command validator");
    assert!(!app.file_dialog_open());
}
