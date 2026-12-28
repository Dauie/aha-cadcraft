use std::{cell::RefCell, rc::Rc};

use cadcraft_engine::{Session, cmd::file::{IoHooks, set_io, set_write_as}, doc::Drawing};
use cadcraft_ui_egui::{CadApp, Services, browser_save::Outcome, closing::Choice};
use serde_json::{Value, json};

#[test]
fn cancelled_browser_save_keeps_the_drawing_open_and_dirty() {
    // Match the other interface fixtures, whichever of them sets the shared writers first.
    const DXF: &[u8] = b"0\nSECTION\n0\nENDSEC\n0\nEOF\n";
    set_io(IoHooks { read: |_, _| Ok(Drawing::new_metric()), write: |_, _| Ok(DXF.to_vec()), plot: None });
    set_write_as(|_, _, _| Ok(DXF.to_vec()));
    let mut app = CadApp::new(Session::new(), Services::default());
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
