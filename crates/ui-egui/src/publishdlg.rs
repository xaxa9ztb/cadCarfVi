//! The Batch Publish and Export to PDF dialog: choose the sheets (Model and the layouts, in tab
//! order) of any of the open drawings, and whether they go into one multi-page PDF or one PDF
//! each, then pick where to save. Add Drawings... opens more drawings, which join the list ticked.
//! It runs the engine's PUBLISH (`{path, layouts, combine}` for the active drawing alone, else
//! `{path, drawings: [{index, layouts}], combine}`), so a script or an agent gets the same output
//! with the same parameters; JSON calls never open it.

use serde_json::{Value, json};

use crate::{CadApp, Pick};

/// Which menu item opened the dialog: they differ in their title and the sheets ticked at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// File ▸ Batch Publish: every sheet of the active drawing ticked, one file per sheet.
    Publish,
    /// File ▸ Export to PDF: the sheet shown ticked.
    ExportPdf,
}

/// One open drawing in the list.
struct Doc {
    /// The drawing (`DocState::uid`).
    uid: u64,
    title: String,
    /// (sheet name, ticked), Model first, then the layouts in tab order.
    sheets: Vec<(String, bool)>,
}

/// The dialog's state while it is open.
pub struct State {
    mode: Mode,
    /// The open drawings, in tab order.
    docs: Vec<Doc>,
    /// One multi-page PDF instead of one PDF per sheet.
    combine: bool,
    error: Option<String>,
}

thread_local! {
    static STATE: std::cell::RefCell<Option<State>> = const { std::cell::RefCell::new(None) };
}

/// A drawing's sheets in tab order: Model (when it has objects, or when it is shown), then the layouts.
fn sheets(st: &cadcraft_engine::DocState) -> Vec<String> {
    let d = &st.doc;
    let mut layouts: Vec<_> = d.layouts.iter().collect();
    layouts.sort_by_key(|l| l.tab_order);
    let shown_model = matches!(st.space, cadcraft_engine::doc::Space::Model);
    let model = (!d.model.is_empty() || shown_model).then(|| "Model".to_string());
    model.into_iter().chain(layouts.iter().map(|l| l.name.clone())).collect()
}

/// Bring the list in step with the open drawings: closed ones leave it, drawings opened since
/// (Add Drawings...) join it with every sheet ticked, and new layouts join unticked.
fn sync(app: &CadApp, st: &mut State) {
    let mut docs = Vec::with_capacity(app.session.docs.len());
    for d in &app.session.docs {
        let names = sheets(d);
        let doc = match st.docs.iter().position(|o| o.uid == d.uid) {
            Some(i) => {
                let old = st.docs.swap_remove(i);
                let ticked = |n: &String| old.sheets.iter().any(|(o, on)| *on && o == n);
                Doc { uid: d.uid, title: d.title.clone(), sheets: names.into_iter().map(|n| (n.clone(), ticked(&n))).collect() }
            }
            None => Doc { uid: d.uid, title: d.title.clone(), sheets: names.into_iter().map(|n| (n, true)).collect() },
        };
        docs.push(doc);
    }
    st.docs = docs;
}

/// Open the dialog for `mode` on the open drawings, the active one's sheets ticked as `mode` says.
pub fn open(app: &mut CadApp, mode: Mode) -> Result<Value, String> {
    let active = app.session.state().map_err(|e| e.to_string())?.uid;
    let shown = app.session.layout_space().tab_name().to_string();
    let docs = app
        .session
        .docs
        .iter()
        .map(|d| {
            let sheets = sheets(d)
                .into_iter()
                .map(|n| {
                    let on = d.uid == active
                        && match mode {
                            Mode::Publish => true,
                            Mode::ExportPdf => n.eq_ignore_ascii_case(&shown),
                        };
                    (n, on)
                })
                .collect();
            Doc { uid: d.uid, title: d.title.clone(), sheets }
        })
        .collect();
    STATE.with(|s| *s.borrow_mut() = Some(State { mode, docs, combine: mode == Mode::ExportPdf, error: None }));
    app.ui.dialog = Some("publish".into());
    Ok(Value::Null)
}

/// The ticked sheets of one drawing.
fn ticked(d: &Doc) -> Vec<&str> {
    d.sheets.iter().filter(|(_, on)| *on).map(|(n, _)| n.as_str()).collect()
}

/// The PUBLISH parameters for the ticked sheets, written to `path`: the active drawing's alone
/// (`active` is its uid) as `layouts`, else every drawing with a ticked sheet, by its index among
/// `open` (the open drawings' uids), as `drawings`.
fn params(docs: &[Doc], active: u64, open: &[u64], combine: bool, path: &str) -> Result<Value, String> {
    let chosen: Vec<&Doc> = docs.iter().filter(|d| !ticked(d).is_empty()).collect();
    if let [only] = chosen.as_slice()
        && only.uid == active
    {
        return Ok(json!({ "path": path, "layouts": ticked(only), "combine": combine }));
    }
    let drawings = chosen
        .iter()
        .map(|d| {
            let index = open.iter().position(|u| *u == d.uid).ok_or_else(|| crate::tf!("{title} was closed.", title = d.title.as_str()).to_string())?;
            Ok(json!({ "index": index, "layouts": ticked(d) }))
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(json!({ "path": path, "drawings": drawings, "combine": combine }))
}

/// The file name the save dialog suggests: the drawing's (separate files add `-<sheet>` to it).
fn suggested(app: &CadApp) -> String {
    let title = app.session.state().map(|s| s.title.clone()).unwrap_or_default();
    let stem = std::path::Path::new(&title).file_stem().map(|s| s.to_string_lossy().to_string()).filter(|s| !s.is_empty());
    format!("{}.pdf", stem.unwrap_or_else(|| "Drawing".into()))
}

/// Publish: ask where to save the ticked sheets, then run PUBLISH with them. Ok once the save
/// dialog is up (or answered); Err (also shown in the dialog) when it can't be.
fn start(app: &mut CadApp, st: &State) -> Result<Value, String> {
    let chosen: Vec<(u64, Vec<String>)> =
        st.docs.iter().map(|d| (d.uid, ticked(d).into_iter().map(str::to_string).collect::<Vec<_>>())).filter(|(_, t)| !t.is_empty()).collect();
    if chosen.is_empty() {
        return Err(crate::tl!("Select at least one sheet.").to_string());
    }
    let combine = st.combine;
    let picked = app.pick_then(Pick::Save(suggested(app)), move |app, path| {
        // Indices are looked up when the answer comes: a drawing may have closed meanwhile.
        let docs: Vec<Doc> = chosen.into_iter().map(|(uid, names)| Doc { uid, title: title_of(app, uid), sheets: names.into_iter().map(|n| (n, true)).collect() }).collect();
        let active = app.session.state().map(|s| s.uid).unwrap_or_default();
        let open: Vec<u64> = app.session.docs.iter().map(|d| d.uid).collect();
        let r = params(&docs, active, &open, combine, &path).and_then(|p| app.run("publish", p));
        match &r {
            Ok(v) => {
                let msg = v["message"].as_str().map(str::to_string).unwrap_or_else(|| format!("Published to {path}"));
                app.session.echo(msg);
            }
            Err(e) => app.session.echo(e.clone()),
        }
        r
    });
    match picked {
        Some(r) => r,
        None => Err(crate::tl!("There is no file dialog here; run PUBLISH with parameters, e.g. publish {\"path\": \"set.pdf\", \"layouts\": [\"Layout1\"], \"combine\": true}").to_string()),
    }
}

/// The title of the open drawing `uid` (empty when it is closed).
fn title_of(app: &CadApp, uid: u64) -> String {
    app.session.docs.iter().find(|d| d.uid == uid).map(|d| d.title.clone()).unwrap_or_default()
}

/// The dialog's Publish button: closes it once the save dialog is up, else keeps it open with the reason.
pub(crate) fn confirm(app: &mut CadApp) -> Result<Value, String> {
    let Some(mut st) = STATE.with(|s| s.borrow_mut().take()) else { return Err("the Publish dialog is not open".into()) };
    sync(app, &mut st);
    let r = start(app, &st);
    match &r {
        Ok(_) => {
            if app.ui.dialog.as_deref() == Some("publish") {
                app.ui.dialog = None;
            }
        }
        Err(e) => {
            st.error = Some(e.clone());
            STATE.with(|s| *s.borrow_mut() = Some(st));
        }
    }
    r
}

/// Add Drawings...: open more drawings with the file dialog; each joins the list ticked once it is open.
fn add_drawings(app: &mut CadApp) -> Option<String> {
    let picked = app.pick_then_open(Pick::Open, |app, p| {
        app.open_path(std::path::Path::new(&p));
        Ok(Value::Null)
    });
    match picked {
        None => Some(crate::tl!("There is no file dialog here; open the drawings first, then tick them here.").to_string()),
        Some(Err(e)) => Some(e),
        Some(Ok(_)) => None,
    }
}

pub fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) {
    let Some(mut st) = STATE.with(|s| s.borrow_mut().take()) else {
        *open = false;
        return;
    };
    sync(app, &mut st);
    if st.docs.is_empty() {
        *open = false;
        return;
    }
    let title = match st.mode {
        Mode::Publish => crate::tl!("Batch Publish"),
        Mode::ExportPdf => crate::tl!("Export to PDF"),
    };
    let (mut go, mut cancel, mut add) = (false, false, false);
    egui::Window::new(title)
        .id(egui::Id::unique("cc_publish"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            ui.set_min_width(360.0);
            ui.strong(crate::tl!("Sheets to publish"));
            let several = st.docs.len() > 1;
            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for d in &mut st.docs {
                    if several {
                        // The drawing's own box ticks or clears all its sheets; it is half-ticked
                        // while only some are.
                        let n = d.sheets.iter().filter(|(_, on)| *on).count();
                        let mut all = n > 0 && n == d.sheets.len();
                        let r = ui.add(egui::Checkbox::new(&mut all, d.title.as_str()).indeterminate(n > 0 && n < d.sheets.len()));
                        if r.changed() {
                            d.sheets.iter_mut().for_each(|(_, on)| *on = all);
                        }
                    }
                    ui.indent(("cc_publish_doc", d.uid), |ui| {
                        if several && d.sheets.is_empty() {
                            ui.weak(crate::tl!("No sheets to publish"));
                        }
                        for (name, on) in &mut d.sheets {
                            let label = if name == "Model" { crate::tl!("Model").to_string() } else { name.clone() };
                            ui.checkbox(on, label);
                        }
                    });
                }
            });
            ui.horizontal_wrapped(|ui| {
                if ui.button(crate::tl!("Select All")).clicked() {
                    st.docs.iter_mut().flat_map(|d| d.sheets.iter_mut()).for_each(|(_, on)| *on = true);
                }
                if ui.button(crate::tl!("Select None")).clicked() {
                    st.docs.iter_mut().flat_map(|d| d.sheets.iter_mut()).for_each(|(_, on)| *on = false);
                }
                if ui.button(crate::tl!("Layouts Only")).clicked() {
                    st.docs.iter_mut().flat_map(|d| d.sheets.iter_mut()).for_each(|(n, on)| *on = n != "Model");
                }
                add = ui.button(crate::tl!("Add Drawings...")).on_hover_text(crate::tl!("Open more drawings to publish with these")).clicked();
            });
            ui.separator();
            ui.strong(crate::tl!("Output"));
            ui.radio_value(&mut st.combine, true, crate::tl!("One multi-page PDF file (one page per sheet)"));
            ui.radio_value(&mut st.combine, false, crate::tl!("A separate PDF file for each sheet (NAME-sheet.pdf)"));
            let chosen = st.docs.iter().filter(|d| d.sheets.iter().any(|(_, on)| *on)).count();
            if chosen > 1 && !st.combine {
                ui.weak(crate::tl!("With several drawings, each file is named after its drawing: DRAWING-sheet.pdf in the chosen folder."));
            }
            let n: usize = st.docs.iter().map(|d| d.sheets.iter().filter(|(_, on)| *on).count()).sum();
            if chosen > 1 {
                ui.label(crate::tf!("{n} sheet(s) from {d} drawing(s) selected", n = n, d = chosen));
            } else {
                ui.label(crate::tf!("{n} sheet(s) selected", n = n));
            }
            if let Some(error) = &st.error {
                let t = crate::theme::Tokens::get();
                let shown = ui.label(egui::RichText::new(error.as_str()).color(t.warn));
                ui.ctx().accesskit_node_builder(shown.id, |node| node.set_live(egui::accesskit::Live::Assertive));
            }
            ui.separator();
            ui.horizontal(|ui| {
                go = ui.add_enabled(n > 0, egui::Button::new(crate::tl!("Publish..."))).clicked();
                cancel = ui.button(crate::tl!("Cancel")).clicked();
            });
        });
    if crate::framework::escape_pressed(ctx) {
        cancel = true;
    }
    if cancel {
        *open = false;
        return;
    }
    if add {
        st.error = add_drawings(app);
    }
    if *open {
        STATE.with(|s| *s.borrow_mut() = Some(st));
    }
    // Once the save dialog is up this one closes; otherwise it stays with the reason.
    if go && confirm(app).is_ok() {
        *open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc(uid: u64, sheets: &[(&str, bool)]) -> Doc {
        Doc { uid, title: format!("D{uid}.dwg"), sheets: sheets.iter().map(|(n, on)| (n.to_string(), *on)).collect() }
    }

    #[test]
    fn only_ticked_sheets_are_published_in_tab_order() {
        let docs = [doc(7, &[("Model", false), ("A1", true), ("A2", true)])];
        let p = params(&docs, 7, &[7], true, "x.pdf").unwrap();
        assert_eq!(p["layouts"], json!(["A1", "A2"]));
        assert_eq!(p["combine"], true);
        assert!(p.get("drawings").is_none(), "the active drawing alone keeps the one-drawing form");
        assert_eq!(params(&docs, 7, &[7], false, "x.pdf").unwrap()["combine"], false);
    }

    #[test]
    fn several_drawings_are_named_by_their_place_among_the_open_ones() {
        // Drawing 9 is active, 5 has nothing ticked; 7 is the third open drawing.
        let docs = [doc(9, &[("Model", true)]), doc(5, &[("L", false)]), doc(7, &[("A1", false), ("A2", true)])];
        let p = params(&docs, 9, &[9, 5, 7], true, "x.pdf").unwrap();
        assert_eq!(p["drawings"], json!([{ "index": 0, "layouts": ["Model"] }, { "index": 2, "layouts": ["A2"] }]));
        // Another drawing's sheets alone also name it, whichever is active.
        let p = params(&docs[2..], 9, &[9, 5, 7], false, "x.pdf").unwrap();
        assert_eq!(p["drawings"], json!([{ "index": 2, "layouts": ["A2"] }]));
        // A drawing closed meanwhile is refused, not swapped for another.
        assert!(params(&docs, 9, &[9, 5], true, "x.pdf").is_err());
    }
}
