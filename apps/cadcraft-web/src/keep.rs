//! What the browser keeps of the user's drawings, decided apart from the browser APIs that keep
//! it (`browser_files.rs`), so it is testable natively: which opened files keep their name for
//! Save and Open Recent, when the open drawings are autosaved into the browser's storage, and how
//! an autosaved drawing comes back as an unsaved copy.

use std::collections::HashMap;
use std::sync::Arc;

use cadcraft_ui_egui::CadApp;

/// Whether `name` is a drawing file that Save writes back under the same name: DXF and DWG. A
/// PDF or an image opened as a drawing has no writer of its own, so Save asks for a name.
pub fn is_drawing_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".dxf") || lower.ends_with(".dwg")
}

/// After OPEN from a file's contents (the browser's file picker, a dropped file, a recent file):
/// the drawing that opened keeps the file's name as its path, so Save writes it back under that
/// name (over the file itself where the browser gave access to it) instead of asking for one,
/// and the file is listed under File ▸ Open Recent and on the Start page. `before` holds the
/// drawings open before OPEN ran. Returns the new drawing, or `None` when nothing opened or the
/// file is not a drawing file.
pub fn adopt_opened(app: &mut CadApp, before: &[u64], name: &str) -> Option<u64> {
    if !is_drawing_name(name) {
        return None;
    }
    let doc = app.session.docs.iter_mut().find(|d| !before.contains(&d.uid) && d.path.is_none())?;
    doc.path = Some(name.to_string());
    let uid = doc.uid;
    app.remember_recent(name.to_string());
    Some(uid)
}

/// Make the drawing `uid` unsaved again: its last save did not reach a file after all.
pub fn mark_unsaved(app: &mut CadApp, uid: u64) {
    if let Some(doc) = app.session.docs.iter_mut().find(|d| d.uid == uid) {
        // A drawing is unsaved while it is not the very drawing that was saved.
        doc.saved = Arc::new((*doc.saved).clone());
    }
}

/// Open an autosaved drawing (`bytes`, DXF) as an unsaved copy: it has no file name, so the
/// first Save asks for one, and it shows as changed until then. Returns the new drawing.
pub fn open_recovered(app: &mut CadApp, title: &str, bytes: &[u8]) -> Option<u64> {
    let before: Vec<u64> = app.session.docs.iter().map(|d| d.uid).collect();
    app.open_bytes(&dxf_name(title), bytes);
    let uid = app.session.docs.iter().find(|d| !before.contains(&d.uid))?.uid;
    mark_unsaved(app, uid);
    Some(uid)
}

/// The name an autosave copy opens under: the drawing's own name as DXF (`plan.dwg` → `plan.dxf`),
/// since autosave writes DXF.
pub fn dxf_name(title: &str) -> String {
    let stem = match title.rfind('.') {
        Some(dot) if dot > 0 => &title[..dot],
        _ => title,
    };
    let stem = if stem.trim().is_empty() { "Drawing" } else { stem };
    format!("{stem}.dxf")
}

/// What to do in the browser's storage this frame.
#[derive(Debug, Default, PartialEq)]
pub struct Plan {
    /// Drawings to autosave now, each with the record it goes to.
    pub write: Vec<(u64, String)>,
    /// Records no drawing needs any more: theirs was saved or closed.
    pub drop: Vec<String>,
}

/// Autosave into the browser's storage: every SAVETIME minutes, and when the page is hidden (the
/// tab is switched away or closed, the phone locks), each drawing with unsaved changes it has not
/// written yet. A drawing's copy is removed once it is saved or closed without saving.
#[derive(Debug)]
pub struct Autosave {
    /// This page load's own prefix for its records, so a copy left by an earlier visit is never
    /// overwritten before it was offered for recovery.
    session: String,
    /// The drawings written, with the revision written and the record it went to.
    written: HashMap<u64, (u64, String)>,
    /// When the next timed autosave is due, in milliseconds (0: not yet scheduled).
    next_due: f64,
}

impl Autosave {
    pub fn new(session: String) -> Self {
        Autosave { session, written: HashMap::new(), next_due: 0.0 }
    }

    fn record(&self, uid: u64) -> String {
        self.written.get(&uid).map_or_else(|| format!("{}-{uid}", self.session), |(_, id)| id.clone())
    }

    /// The drawing `uid` (a recovered copy, at `revision`) is the one already in record `id`: it
    /// keeps that record, so the copy stays until the drawing is saved.
    pub fn adopt(&mut self, uid: u64, revision: u64, id: String) {
        self.written.insert(uid, (revision, id));
    }

    /// Writing the drawing `uid` failed: write it again next time.
    pub fn failed(&mut self, uid: u64) {
        if let Some((revision, _)) = self.written.get_mut(&uid) {
            *revision = 0;
        }
    }

    /// What to write and remove, given the open drawings (`uid`, `revision`, unsaved changes),
    /// the time `now` in milliseconds, SAVETIME in minutes (0: autosave is off) and whether the
    /// page was just hidden.
    pub fn plan(&mut self, docs: &[(u64, u64, bool)], now: f64, savetime: u32, hidden: bool) -> Plan {
        let mut plan = Plan::default();
        // Saved or closed: its copy has done its job.
        let gone: Vec<u64> = self.written.keys().copied().filter(|uid| !docs.iter().any(|(d, _, dirty)| d == uid && *dirty)).collect();
        for uid in gone {
            if let Some((_, id)) = self.written.remove(&uid) {
                plan.drop.push(id);
            }
        }
        if savetime == 0 {
            self.next_due = 0.0;
            return plan;
        }
        let interval = f64::from(savetime) * 60_000.0;
        if self.next_due == 0.0 {
            self.next_due = now + interval;
        }
        if !hidden && now < self.next_due {
            return plan;
        }
        self.next_due = now + interval;
        for &(uid, revision, dirty) in docs {
            if dirty && self.written.get(&uid).is_none_or(|(written, _)| *written != revision) {
                let id = self.record(uid);
                self.written.insert(uid, (revision, id.clone()));
                plan.write.push((uid, id));
            }
        }
        plan
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_engine::Session;
    use cadcraft_ui_egui::Services;

    const MINUTE: f64 = 60_000.0;

    fn app() -> CadApp {
        cadcraft_engine::cmd::file::set_io(cadcraft_engine::cmd::file::IoHooks {
            read: |b, name| cadcraft_io::read(b, name).map_err(|e| e.to_string()),
            write: |d, name| cadcraft_io::write(d, name).map_err(|e| e.to_string()),
            plot: None,
        });
        CadApp::new(Session::default(), Services::default())
    }

    fn dxf() -> Vec<u8> {
        let mut source = app();
        source.run("line", serde_json::json!({"points": [[0, 0], [10, 10]]})).expect("a line");
        cadcraft_io::write(source.session.doc().expect("a drawing"), "a.dxf").expect("DXF")
    }

    /// Guards Save on the web: a drawing opened from a file keeps its name, so Save writes it
    /// back (over the file itself where the browser allows) instead of asking for a name, and the
    /// file is offered again under Open Recent. A PDF opened as a drawing keeps asking.
    #[test]
    fn an_opened_drawing_file_keeps_its_name_for_save_and_recent_files() {
        let mut app = app();
        let before: Vec<u64> = app.session.docs.iter().map(|d| d.uid).collect();
        app.open_bytes("plan.dxf", &dxf());
        let uid = adopt_opened(&mut app, &before, "plan.dxf").expect("the opened drawing");
        let doc = app.session.docs.iter().find(|d| d.uid == uid).expect("open");
        assert_eq!(doc.path.as_deref(), Some("plan.dxf"));
        assert!(!doc.is_dirty());
        assert_eq!(app.ui.recent_files.first().map(String::as_str), Some("plan.dxf"));
        // The drawings that were already open keep theirs.
        assert!(app.session.docs.iter().filter(|d| d.uid != uid).all(|d| d.path.is_none()));

        let before: Vec<u64> = app.session.docs.iter().map(|d| d.uid).collect();
        assert_eq!(adopt_opened(&mut app, &before, "scan.pdf"), None);
        // A failed open adopts nothing.
        assert_eq!(adopt_opened(&mut app, &before, "missing.dxf"), None);
    }

    /// Guards recovery: an autosaved copy opens with its contents, unsaved and without a file
    /// name, so it can't be mistaken for the file it came from.
    #[test]
    fn a_recovered_drawing_opens_unsaved_without_a_file_name() {
        let mut app = app();
        let uid = open_recovered(&mut app, "plan.dwg", &dxf()).expect("opened");
        let doc = app.session.docs.iter().find(|d| d.uid == uid).expect("open");
        assert!(doc.is_dirty());
        assert_eq!(doc.path, None);
        assert!(doc.drawing().entity_count() > 0);
    }

    /// Guards when autosave writes: not at once, then each unsaved drawing once per SAVETIME,
    /// again only after it changed, at once when the page is hidden, and never with SAVETIME 0.
    #[test]
    fn autosave_writes_changed_drawings_when_due_or_hidden() {
        let mut a = Autosave::new("s".into());
        let docs = [(1, 5, true), (2, 3, false)];
        assert!(a.plan(&docs, 0.0, 10, false).write.is_empty(), "nothing is written as the page opens");
        assert!(a.plan(&docs, 9.0 * MINUTE, 10, false).write.is_empty());
        let due = a.plan(&docs, 10.0 * MINUTE, 10, false);
        assert_eq!(due.write.iter().map(|w| w.0).collect::<Vec<_>>(), [1], "only the unsaved drawing");
        assert!(a.plan(&docs, 20.0 * MINUTE, 10, false).write.is_empty(), "unchanged since it was written");
        assert_eq!(a.plan(&[(1, 6, true), (2, 3, false)], 21.0 * MINUTE, 10, true).write.len(), 1, "hidden: written before the interval");
        assert!(Autosave::new("s".into()).plan(&docs, 0.0, 0, true).write.is_empty(), "SAVETIME 0 turns it off");
        // A failed write is tried again.
        a.failed(1);
        assert_eq!(a.plan(&[(1, 6, true)], 22.0 * MINUTE, 10, true).write.len(), 1);
    }

    /// Guards the copies: one record per drawing, removed once the drawing is saved or closed;
    /// a recovered drawing goes on in the record it came from.
    #[test]
    fn autosave_copies_follow_their_drawing_and_go_once_it_is_saved_or_closed() {
        let mut a = Autosave::new("s".into());
        a.plan(&[], 0.0, 1, false);
        let first = a.plan(&[(1, 2, true), (2, 2, true)], 0.0, 1, true);
        let again = a.plan(&[(1, 3, true), (2, 3, true)], 0.0, 1, true);
        assert_eq!(first.write, again.write.iter().map(|(uid, id)| (*uid, id.clone())).collect::<Vec<_>>());
        assert_ne!(first.write[0].1, first.write[1].1);
        // Drawing 1 was saved, drawing 2 closed.
        let plan = a.plan(&[(1, 3, false)], 0.0, 1, false);
        let mut dropped = plan.drop.clone();
        dropped.sort();
        let mut ids: Vec<String> = first.write.iter().map(|w| w.1.clone()).collect();
        ids.sort();
        assert_eq!(dropped, ids);
        assert!(a.plan(&[(1, 3, false)], 0.0, 1, false).drop.is_empty(), "each copy is removed once");

        a.adopt(7, 4, "old-3".into());
        assert!(a.plan(&[(7, 4, true)], 0.0, 1, true).write.is_empty(), "the recovered copy is already stored");
        assert_eq!(a.plan(&[(7, 5, true)], 0.0, 1, true).write, [(7, "old-3".to_string())]);
    }
}
