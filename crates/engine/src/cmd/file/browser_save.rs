//! Prepare one drawing file without advancing the saved baseline. The web host acknowledges it.
use std::sync::Arc;

use super::*;
use crate::DocState;

pub struct BrowserSnapshot {
    pub uid: u64,
    drawing: Arc<Drawing>,
    stored: Arc<Drawing>,
    opts: SaveAs,
    notes: Vec<String>,
    fonts: Vec<(String, String)>,
}

/// QSAVE keeps the drawing's format; SAVEAS supplies the chosen options.
pub fn capture(s: &Session, name: &str, params: Option<&Value>, kept_version: Option<Version>) -> Result<(BrowserSnapshot, Vec<u8>)> {
    let st = s.state()?;
    if st.drawing().refedit.is_some() {
        return Err(bad("save", "A block reference is being edited in place: finish with REFCLOSE (Save or Discard) before saving."));
    }
    if !is_drawing_file(name) {
        return Err(bad("save", "Choose a DXF or DWG drawing file."));
    }
    let opts = match params {
        Some(p) => save_options("saveas", p)?,
        None => SaveAs { version: kept_version, binary: st.binary_dxf && is_dxf(name), ..SaveAs::default() },
    };
    let drawing = st.drawing().clone();
    let mut stored = drawing.clone();
    // Keep the plot styles and file version in the written copy, not the open drawing until
    // the browser actually acknowledges it. The opening view is never an edit.
    if !super::super::layout::keep_used_folder_copies(Arc::make_mut(&mut stored)) {
        stored = drawing.clone();
    }
    let copy = drawing_with_opening_view(s, stored.clone());
    let (bytes, mut notes) = write_bytes(&copy, "save", name, &opts)?;
    let version = opts.version.unwrap_or_else(|| drawing_version(s, name));
    if drops_unknown(name) {
        notes.extend(not_saved_message(&not_saved_as(&drawing, version)));
        notes.extend(dwg_notes(&drawing));
    } else if is_dxf(name) {
        notes.extend(lost_message("drawing.dxf", version, &host_dxf_lost(s, version)));
    }
    if let Some(v) = opts.version
        && stored.header.get("ACADVER").and_then(cadcraft_doc::HVal::as_str) != Some(v.code())
    {
        Arc::make_mut(&mut stored).header.set_str("ACADVER", v.code());
    }
    let fonts = missing_save_fonts(&drawing, opts.portable_fonts);
    Ok((BrowserSnapshot { uid: st.uid, drawing, stored, opts, notes, fonts }, bytes))
}

impl BrowserSnapshot {
    pub fn version(&self) -> Option<Version> {
        self.opts.version
    }

    pub fn report(&self, session: &mut Session) {
        for note in &self.notes {
            session.echo(note.clone());
        }
        let list = font_list(&self.fonts);
        if let Some(doc) = session.docs.iter_mut().find(|doc| doc.uid == self.uid) {
            let old = std::mem::replace(&mut doc.fonts_noted, list.clone());
            if list != old && !self.fonts.is_empty() {
                session.echo(font_message(&self.fonts, &list));
            }
        }
    }

    pub fn written(self, doc: &mut DocState, name: String, next: Option<String>) {
        // Do not replace a later edit. If the user undoes it, the captured drawing version is
        // still the saved baseline. Never compare by revision alone: Undo can restore this Arc.
        if Arc::ptr_eq(doc.drawing(), &self.drawing) {
            *doc.drawing_arc_mut() = self.stored.clone();
            doc.saved = self.stored;
            doc.end_undo_group();
        } else {
            doc.saved = self.drawing;
        }
        doc.binary_dxf = self.opts.binary;
        doc.path = Some(next.unwrap_or_else(|| name.clone()));
        doc.title = name;
    }
}
