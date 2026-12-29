//! Keep the standalone browser's picked drawing handles in the shared write queue.
use std::{cell::RefCell, rc::Rc};

use cadcraft_ui_egui::browser_save::{Outcome, Request as Drawing};

use crate::browser_write_queue::{self, Destination, DownloadBaseline, Error, Intent, Request, SaveMode};

pub type Completions = Rc<RefCell<Option<Outcome>>>;

pub fn submit(drawing: Drawing, done: Completions, ctx: egui::Context) {
    craft_quit::web::hold_leave(true);
    let request = Request {
        ticket: (),
        intent: Intent::Save {
            document: drawing.uid,
            mode: if drawing.reuse { SaveMode::Save } else { SaveMode::SaveAs },
            download_baseline: DownloadBaseline::KeepLastFile,
        },
        destination: Destination::Pick,
        name: drawing.name,
        kind: "Aha Datum drawing".into(),
        bytes: drawing.bytes,
    };
    browser_write_queue::submit(
        request,
        |name, bytes| crate::download::download(name, "application/octet-stream", bytes),
        move |(), result| {
            use browser_write_queue::Outcome as Saved;
            let result = match result {
                Saved::File { name, suggested_name, displaced } => Outcome::File { name, suggested_name, displaced },
                Saved::Downloaded(_) => Outcome::Downloaded,
                Saved::Cancelled => Outcome::Cancelled,
                Saved::Failed(error) => Outcome::Failed(match error {
                    Error::IdentityUnknown => "The browser could not verify which file was chosen.".into(),
                    Error::FileChanged => "The document's file changed. Please save again.".into(),
                    Error::Browser(reason) => reason,
                }),
            };
            let _ = done.replace(Some(result));
            ctx.request_repaint();
        },
    );
}
