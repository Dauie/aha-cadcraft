//! Standalone browser Save / Save As. Only the host's file completion advances the baseline.
use std::{collections::BTreeMap, path::Path, sync::Arc};

use cadcraft_engine::cmd::file::browser_save::{self, BrowserSnapshot};
use serde_json::{Value, json};

use crate::{CadApp, SaveFormat};

pub struct Request {
    pub uid: u64,
    pub name: String,
    pub reuse: bool,
    pub bytes: Vec<u8>,
}

pub enum Outcome {
    File { name: String, suggested_name: Option<String>, displaced: Option<u64> },
    Downloaded,
    Cancelled,
    Failed(String),
}

#[derive(Default)]
pub(crate) struct BrowserSave {
    pub submit: Option<Box<dyn Fn(Request)>>,
    pending: Option<BrowserSnapshot>,
    // Save As can select a version while a later edit still has the drawing's old header.
    versions: BTreeMap<u64, crate::SaveVersion>,
}

impl CadApp {
    /// Inject the standalone browser's write queue. Embedded and native hosts do not install it.
    pub fn set_browser_save(&mut self, submit: impl Fn(Request) + 'static) {
        self.browser_save.submit = Some(Box::new(submit));
    }

    pub fn browser_save_pending(&self) -> bool {
        self.browser_save.pending.is_some()
    }

    pub(crate) fn begin_browser_save(&mut self, format: Option<SaveFormat>) -> Option<Result<Value, String>> {
        let submit = self.browser_save.submit.as_ref()?;
        if self.browser_save_pending() {
            return Some(Err("Answer the Save dialog first.".into()));
        }
        let result = (|| -> Result<Value, String> {
            let st = self.session.state().map_err(|e| e.to_string())?;
            let own = st.path.as_deref().and_then(|p| Path::new(p).file_name()?.to_str());
            // Reuse the exact name returned by the picker, including punctuation. Save As or an
            // unnamed drawing needs a new suggestion and the UI's drawing format/version.
            let (name, reuse) = match (format, own) {
                (None, Some(name)) => (name.to_owned(), true),
                (format, _) => {
                    let format = format.unwrap_or(self.ui.save_format);
                    let title = st.title.replace(['/', '\\'], "_");
                    let mut name = format.suggested_name(Some(&title));
                    if !Path::new(&name).extension().is_some_and(|ext| ext.eq_ignore_ascii_case(format.as_str())) {
                        name.push('.');
                        name.push_str(format.as_str());
                    }
                    (name, false)
                }
            };
            let params = (!reuse).then(|| crate::exchange::version_params(&self.ui, &name));
            let kept_version = self.browser_save.versions.get(&st.uid).copied();
            let (snapshot, bytes) = browser_save::capture(&self.session, &name, params.as_ref(), kept_version).map_err(|e| e.to_string())?;
            let uid = snapshot.uid;
            self.browser_save.pending = Some(snapshot);
            submit(Request { uid, name, reuse, bytes });
            Ok(json!({"pending":"browserSave"}))
        })();
        if let Err(error) = &result {
            self.set_status(error.clone());
        }
        Some(result)
    }

    pub fn finish_browser_save(&mut self, outcome: Outcome) {
        let Some(snapshot) = self.browser_save.pending.take() else { return };
        let uid = snapshot.uid;
        let (written, status) = match outcome {
            Outcome::File { name, suggested_name, displaced } => {
                if let Some(old) = displaced.filter(|old| *old != uid)
                    && let Some(doc) = self.session.docs.iter_mut().find(|doc| doc.uid == old)
                {
                    // The other drawing's file now contains this drawing. It no longer has a
                    // saved baseline, even if it had not been edited since the previous write.
                    doc.saved = Arc::new((*doc.saved).clone());
                }
                snapshot.report(&mut self.session);
                self.browser_save.versions.retain(|uid, _| self.session.docs.iter().any(|doc| doc.uid == *uid));
                if let Some(doc) = self.session.docs.iter_mut().find(|doc| doc.uid == uid) {
                    match snapshot.version() {
                        Some(version) => {
                            self.browser_save.versions.insert(uid, version);
                        }
                        None => {
                            self.browser_save.versions.remove(&uid);
                        }
                    }
                    snapshot.written(doc, name.clone(), suggested_name);
                }
                (true, format!("Saved {name}"))
            }
            Outcome::Downloaded => {
                snapshot.report(&mut self.session);
                (false, "Drawing downloaded; the browser did not confirm a save.".to_owned())
            }
            Outcome::Cancelled => (false, "Save cancelled.".to_owned()),
            Outcome::Failed(error) => (false, error),
        };
        self.set_status(status);
        self.finish_browser_close(uid, written);
    }
}
