use std::{cell::{Cell, RefCell}, rc::Rc};

use cadcraft_engine::{Session, cmd::file::{IoHooks, set_io, set_write_as}, doc::Drawing};
use cadcraft_ui_egui::{CadApp, Services, browser_save::Outcome, closing::Choice};
use serde_json::{Value, json};

fn app_with_writer(services: Services) -> CadApp {
    // Match the other interface fixtures, whichever of them sets the shared writers first.
    const DXF: &[u8] = b"0\nSECTION\n0\nENDSEC\n0\nEOF\n";
    set_io(IoHooks { read: |_, _| Ok(Drawing::new_metric()), write: |_, _| Ok(DXF.to_vec()), plot: None });
    set_write_as(|_, _, _| Ok(DXF.to_vec()));
    CadApp::new(Session::new(), services)
}

#[test]
fn cancelled_browser_save_keeps_the_drawing_open_and_dirty() {
    let mut app = app_with_writer(Services::default());
    let queued = Rc::new(RefCell::new(Vec::new()));
    let issued = queued.clone();
    app.set_browser_save(move |request| issued.borrow_mut().push(request));
    app.run("line", json!({"points":[[0,0],[10,0]]})).unwrap();
    app.request_close(None);
    app.answer_close(Choice::Save);
    assert!(app.browser_save_pending());
    assert_eq!(queued.borrow().len(), 1);
    assert_eq!(app.session.docs.len(), 1, "Save and close must wait for the browser");
    app.finish_browser_save(Outcome::Cancelled);
    assert!(!app.browser_save_pending());
    let doc = app.session.state().unwrap();
    assert!(doc.is_dirty(), "cancelling the picker must leave the document unsaved");
    assert!(doc.path.is_none(), "a cancelled write cannot adopt a filename");

    let name = "Plan (1).dxf";
    app.run("ui.saveas", Value::Null).unwrap();
    assert!(!queued.borrow()[1].reuse, "Save As must ask for a destination");
    app.run("line", json!({"points":[[0,0],[20,0]]})).unwrap();
    app.finish_browser_save(Outcome::File { name: name.into(), suggested_name: None, displaced: None });
    assert!(app.session.state().unwrap().is_dirty(), "the older write cannot clean the newer edit");
    app.request_close(None);
    app.answer_close(Choice::Save);
    assert!(app.browser_save_pending());
    assert!(queued.borrow()[2].reuse);
    assert_eq!(queued.borrow()[2].name, name);
    app.finish_browser_save(Outcome::File { name: name.into(), suggested_name: None, displaced: None });
    assert!(app.session.docs.is_empty(), "a confirmed write of the current drawing finishes closing");
}

#[test]
fn failed_browser_write_does_not_finish_save_and_close() {
    let mut app = app_with_writer(Services::default());
    app.set_browser_save(|_| {});
    app.run("line", json!({"points":[[0,0],[10,0]]})).unwrap();
    let uid = app.session.state().unwrap().uid;
    app.request_close(None);
    app.answer_close(Choice::Save);
    assert!(app.browser_save_pending());
    app.finish_browser_save(Outcome::Failed("The file could not be written.".into()));
    assert!(!app.browser_save_pending());
    let doc = app.session.state().unwrap();
    assert_eq!(doc.uid, uid, "the drawing was not closed");
    assert!(doc.is_dirty());
    assert!(doc.path.is_none(), "the failed write never named the drawing");
}

#[test]
fn new_waits_for_the_pending_browser_write() {
    let mut app = app_with_writer(Services::default());
    app.set_browser_save(|_| {});
    let original = app.session.state().unwrap().uid;
    app.run("ui.saveas", Value::Null).unwrap();
    assert!(app.browser_save_pending());
    app.start("new");
    assert_eq!(app.session.docs.len(), 1, "New must wait for the browser write");
    assert_eq!(app.session.state().unwrap().uid, original);

    app.finish_browser_save(Outcome::File { name: "Original.dxf".into(), suggested_name: None, displaced: None });
    app.start("new");
    assert_eq!(app.session.docs.len(), 2);
    assert_ne!(app.session.state().unwrap().uid, original);
    assert_eq!(app.session.docs[0].path.as_deref(), Some("Original.dxf"));
}

#[test]
fn open_waits_for_the_pending_browser_write() {
    let picked = Rc::new(Cell::new(false));
    let record_pick = picked.clone();
    let mut app = app_with_writer(Services {
        pick_open: Some(Box::new(move || {
            record_pick.set(true);
            None
        })),
        no_file_system: true,
        ..Services::default()
    });
    app.set_browser_save(|_| {});
    app.run("ui.saveas", Value::Null).unwrap();
    assert!(app.browser_save_pending());
    app.start("ui.open");
    assert!(!picked.get(), "Open must wait before showing another picker");

    app.finish_browser_save(Outcome::Cancelled);
    app.start("ui.open");
    assert!(picked.get(), "the picker is available after the save settles");
}
