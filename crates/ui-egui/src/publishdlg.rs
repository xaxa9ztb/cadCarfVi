//! The Batch Publish and Export to PDF dialog: choose the sheets (Model and the layouts, in tab
//! order) and whether they go into one multi-page PDF or one PDF each, then pick where to save.
//! It runs the engine's PUBLISH (`{path, layouts, combine}`), so a script or an agent gets the
//! same output with the same parameters; JSON calls never open it.

use serde_json::{Value, json};

use crate::{CadApp, Pick};

/// Which menu item opened the dialog: they differ in their title and the sheets ticked at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// File ▸ Batch Publish: every sheet ticked, one file per sheet.
    Publish,
    /// File ▸ Export to PDF: the sheet shown ticked.
    ExportPdf,
}

/// The dialog's state while it is open.
pub struct State {
    mode: Mode,
    /// The drawing it was opened on; it closes once another drawing is active.
    uid: u64,
    /// (sheet name, ticked), Model first, then the layouts in tab order.
    sheets: Vec<(String, bool)>,
    /// One multi-page PDF instead of one PDF per sheet.
    combine: bool,
    error: Option<String>,
}

thread_local! {
    static STATE: std::cell::RefCell<Option<State>> = const { std::cell::RefCell::new(None) };
}

/// The drawing's sheets in tab order: Model (when it has objects, or when it is shown), then the layouts.
fn sheets(app: &CadApp) -> Vec<String> {
    let Ok(d) = app.session.doc() else { return Vec::new() };
    let mut layouts: Vec<_> = d.layouts.iter().collect();
    layouts.sort_by_key(|l| l.tab_order);
    let shown_model = matches!(app.session.layout_space(), cadcraft_engine::doc::Space::Model);
    let model = (!d.model.is_empty() || shown_model).then(|| "Model".to_string());
    model.into_iter().chain(layouts.iter().map(|l| l.name.clone())).collect()
}

/// Open the dialog for `mode` on the active drawing.
pub fn open(app: &mut CadApp, mode: Mode) -> Result<Value, String> {
    let uid = app.session.state().map_err(|e| e.to_string())?.uid;
    let shown = app.session.layout_space().tab_name().to_string();
    let list = sheets(app);
    let sheets = list
        .into_iter()
        .map(|n| {
            let on = match mode {
                Mode::Publish => true,
                Mode::ExportPdf => n.eq_ignore_ascii_case(&shown),
            };
            (n, on)
        })
        .collect();
    STATE.with(|s| *s.borrow_mut() = Some(State { mode, uid, sheets, combine: mode == Mode::ExportPdf, error: None }));
    app.ui.dialog = Some("publish".into());
    Ok(Value::Null)
}

/// The PUBLISH parameters for the ticked sheets, written to `path`.
fn params(sheets: &[(String, bool)], combine: bool, path: &str) -> Value {
    let layouts: Vec<&str> = sheets.iter().filter(|(_, on)| *on).map(|(n, _)| n.as_str()).collect();
    json!({ "path": path, "layouts": layouts, "combine": combine })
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
    let (sheets, combine) = (st.sheets.clone(), st.combine);
    if !sheets.iter().any(|(_, on)| *on) {
        return Err(crate::tl!("Select at least one sheet.").to_string());
    }
    let picked = app.pick_then(Pick::Save(suggested(app)), move |app, path| {
        let r = app.run("publish", params(&sheets, combine, &path));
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

/// The dialog's Publish button: closes it once the save dialog is up, else keeps it open with the reason.
pub(crate) fn confirm(app: &mut CadApp) -> Result<Value, String> {
    let Some(mut st) = STATE.with(|s| s.borrow_mut().take()) else { return Err("the Publish dialog is not open".into()) };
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

pub fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) {
    let Some(mut st) = STATE.with(|s| s.borrow_mut().take()) else {
        *open = false;
        return;
    };
    if app.session.state().map(|s| s.uid).ok() != Some(st.uid) {
        *open = false;
        return;
    }
    let title = match st.mode {
        Mode::Publish => crate::tl!("Batch Publish"),
        Mode::ExportPdf => crate::tl!("Export to PDF"),
    };
    let (mut go, mut cancel) = (false, false);
    egui::Window::new(title)
        .id(egui::Id::unique("cc_publish"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            ui.set_min_width(340.0);
            ui.strong(crate::tl!("Sheets to publish"));
            egui::ScrollArea::vertical().max_height(260.0).show(ui, |ui| {
                for (name, on) in &mut st.sheets {
                    let label = if name == "Model" { crate::tl!("Model").to_string() } else { name.clone() };
                    ui.checkbox(on, label);
                }
            });
            ui.horizontal(|ui| {
                if ui.button(crate::tl!("Select All")).clicked() {
                    st.sheets.iter_mut().for_each(|(_, on)| *on = true);
                }
                if ui.button(crate::tl!("Select None")).clicked() {
                    st.sheets.iter_mut().for_each(|(_, on)| *on = false);
                }
                if ui.button(crate::tl!("Layouts Only")).clicked() {
                    st.sheets.iter_mut().for_each(|(n, on)| *on = n != "Model");
                }
            });
            ui.separator();
            ui.strong(crate::tl!("Output"));
            ui.radio_value(&mut st.combine, true, crate::tl!("One multi-page PDF file (one page per sheet)"));
            ui.radio_value(&mut st.combine, false, crate::tl!("A separate PDF file for each sheet (NAME-sheet.pdf)"));
            let n = st.sheets.iter().filter(|(_, on)| *on).count();
            ui.label(crate::tf!("{n} sheet(s) selected", n = n));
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

    #[test]
    fn only_ticked_sheets_are_published_in_tab_order() {
        let sheets = vec![("Model".to_string(), false), ("A1".to_string(), true), ("A2".to_string(), true)];
        let p = params(&sheets, true, "x.pdf");
        assert_eq!(p["layouts"], json!(["A1", "A2"]));
        assert_eq!(p["combine"], true);
        assert_eq!(params(&sheets, false, "x.pdf")["combine"], false);
    }
}
