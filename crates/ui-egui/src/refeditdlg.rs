//! The Reference Edit dialog: REFEDIT typed, or chosen from a menu or the right-click menu (Edit
//! Block In-place), with one block reference selected. It lists the reference and the references
//! nested in it with a preview of the block chosen, and asks whether the whole block goes into
//! the working set ("Automatically select all nested objects") or the block stands faded and the
//! objects to edit are picked ("Prompt to select nested objects", which starts REFSET Add). OK runs
//! REFEDIT; the dialog itself never changes the drawing. JSON calls (`refedit {handle}`) and REFEDIT
//! with nothing selected (it asks for the reference, then the nesting level, at the command line)
//! skip it, and so does `-REFEDIT`.

use cadcraft_engine::Input;
use cadcraft_engine::doc::{EntityKind, Handle};
use egui::{RichText, vec2};
use serde_json::{Value, json};

use crate::CadApp;
use crate::theme::Tokens;

/// One reference the dialog offers: the picked one first, then the ones nested in it.
#[derive(Clone, Debug)]
pub struct Level {
    pub name: String,
    /// Handles of the nested references leading to it, outermost first (empty for the picked one).
    pub path: Vec<String>,
    pub xref: bool,
}

/// The dialog's state while it is open.
#[derive(Default)]
pub struct State {
    /// The picked reference.
    pub handle: Option<Handle>,
    pub levels: Vec<Level>,
    /// The level chosen.
    pub at: usize,
    /// "Prompt to select nested objects" rather than all of them.
    pub prompt: bool,
    /// Why the last OK failed.
    pub error: Option<String>,
}

/// REFEDIT typed or chosen with exactly one block reference selected opens the dialog.
pub fn route(app: &mut CadApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if id != "refedit" || !params.is_null() {
        return None;
    }
    let st = app.session.state().ok()?;
    if st.block_edit.is_some() || st.doc.refedit.is_some() {
        return None;
    }
    let selection = st.shown_selection();
    let [h] = selection.as_slice() else { return None };
    let h = *h;
    if !st.doc.entity(h).is_some_and(|e| matches!(e.kind, EntityKind::Insert(_))) {
        return None;
    }
    // A reference that can't be edited in place: the command says why.
    let r = app.session.execute("refedit.levels", &json!({ "handle": h.hex() })).ok()?;
    let levels: Vec<Level> = r["levels"]
        .as_array()?
        .iter()
        .map(|l| Level {
            name: l["name"].as_str().unwrap_or_default().to_string(),
            path: l["path"].as_array().map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect()).unwrap_or_default(),
            xref: l["xref"].as_bool().unwrap_or(false),
        })
        .collect();
    if levels.is_empty() {
        return None;
    }
    let prompt = app.refedit_dlg.prompt;
    app.refedit_dlg = State { handle: Some(h), levels, at: 0, prompt, error: None };
    app.ui.dialog = Some("refedit".into());
    Some(Ok(Value::Null))
}

/// What OK starts: REFEDIT on the chosen level, then, with "Prompt to select nested objects",
/// REFSET Add to pick the objects to edit from the faded block.
fn start(app: &mut CadApp) -> Result<(), String> {
    let dlg = &app.refedit_dlg;
    let h = dlg.handle.ok_or_else(|| crate::i18n::t("Select a block reference.").to_string())?;
    let path = dlg.levels.get(dlg.at).map(|l| l.path.clone()).unwrap_or_default();
    let prompt = dlg.prompt;
    let mut p = json!({ "handle": h.hex(), "path": path });
    if prompt {
        p["objects"] = json!("none");
    }
    app.session.echo("Command: REFEDIT".to_string());
    let r = app.run("refedit", p)?;
    app.session.set_selection(Vec::new());
    if prompt {
        app.start("refset");
        if app.session.prompting() {
            app.session.input(Input::Keyword("Add".into())).map_err(|e| e.to_string())?;
        }
    } else {
        let n = r["working"].as_array().map_or(0, Vec::len);
        app.session.echo(format!("{n} object(s) in the working set. Use REFCLOSE to save or discard the changes."));
    }
    Ok(())
}

/// The Reference Edit window.
pub fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) {
    let t = Tokens::get();
    if app.refedit_dlg.levels.is_empty() {
        *open = false;
        return;
    }
    let at = app.refedit_dlg.at.min(app.refedit_dlg.levels.len() - 1);
    let chosen = app.refedit_dlg.levels[at].clone();
    let list = crate::bedit::preview(app, &chosen.name);
    let (mut ok, mut cancel) = (false, false);
    egui::Window::new(crate::tl!("Reference Edit"))
        .id(egui::Id::unique("Reference Edit"))
        .open(open)
        .collapsible(false)
        .resizable(false)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            ui.label(crate::tl!("Reference name"));
            ui.horizontal_top(|ui| {
                egui::Frame::new().fill(t.field).stroke(egui::Stroke::new(1.0, t.border)).corner_radius(4.0).inner_margin(4.0).show(ui, |ui| {
                    ui.set_min_size(vec2(222.0, 170.0));
                    egui::ScrollArea::vertical().id_salt("refedit-levels").max_height(170.0).show(ui, |ui| {
                        ui.set_width(222.0);
                        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
                            let levels = app.refedit_dlg.levels.clone();
                            for (i, l) in levels.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    ui.add_space(14.0 * l.path.len().min(12) as f32);
                                    let text = if l.xref { crate::tf!("{name} (xref)", name = l.name) } else { l.name.clone() };
                                    let row = ui.selectable_label(i == at, text);
                                    if row.clicked() {
                                        app.refedit_dlg.at = i;
                                        app.refedit_dlg.error = None;
                                    }
                                    if row.double_clicked() {
                                        ok = true;
                                    }
                                });
                            }
                        });
                    });
                });
                crate::bedit::draw_preview(ui, list.as_deref(), crate::tl!("No objects"));
            });
            ui.add_space(6.0);
            ui.label(RichText::new(crate::tl!("Nested objects")).strong());
            ui.radio_value(&mut app.refedit_dlg.prompt, false, crate::tl!("Automatically select all nested objects"));
            ui.radio_value(&mut app.refedit_dlg.prompt, true, crate::tl!("Prompt to select nested objects"));
            if let Some(e) = &app.refedit_dlg.error {
                ui.add_space(4.0);
                ui.label(RichText::new(e).color(t.warn));
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(crate::tl!("OK")).clicked() {
                    ok = true;
                }
                if ui.button(crate::tl!("Cancel")).clicked() {
                    cancel = true;
                }
            });
            if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                cancel = true;
            }
        });
    if ok {
        match start(app) {
            Ok(()) => *open = false,
            Err(e) => app.refedit_dlg.error = Some(e),
        }
    } else if cancel {
        *open = false;
    }
}

/// The right-click menu's actions while a reference is edited in place, as the Edit Reference
/// bar offers them: Add to / Remove from Working Set (the selection, or picked), Save or Discard
/// Reference Edits.
pub fn act(app: &mut CadApp, what: &str) {
    let sel: Vec<String> = app.session.selection().iter().map(|h| h.hex()).collect();
    let r = match what {
        "add" | "remove" if sel.is_empty() => {
            app.start("refset");
            if app.session.prompting() {
                let k = if what == "add" { "Add" } else { "Remove" };
                if let Err(e) = app.session.input(Input::Keyword(k.into())) {
                    app.session.echo(e.to_string());
                }
            }
            return;
        }
        "add" => app.run("refset", json!({ "add": sel })),
        "remove" => app.run("refset", json!({ "remove": sel })),
        "save" => app.run("refclose", json!({ "option": "save" })),
        "discard" => app.run("refclose", json!({ "option": "discard" })),
        _ => return,
    };
    if let Err(e) = r {
        app.set_status(e);
    }
}

#[cfg(test)]
mod tests {
    use cadcraft_engine::Session;
    use serde_json::json;

    use crate::{CadApp, Services};

    fn h(v: &serde_json::Value) -> String {
        v.get("handle").unwrap_or(&v["handles"][0]).as_str().unwrap().to_string()
    }

    /// A block "B" of a line and a circle, and one reference to it; its handle.
    fn app_with_reference() -> (CadApp, cadcraft_engine::doc::Handle) {
        let mut app = CadApp::new(Session::new(), Services::default());
        let l = h(&app.session.execute("line", &json!({ "points": [[0, 0], [10, 0]] })).unwrap());
        let c = h(&app.session.execute("circle", &json!({ "center": [20, 0], "radius": 2 })).unwrap());
        app.session.execute("block", &json!({ "name": "B", "base": [0, 0], "handles": [l, c], "keep": "delete" })).unwrap();
        let r = app.session.execute("insert", &json!({ "name": "B", "at": [100, 0] })).unwrap();
        (app, cadcraft_engine::doc::Handle::parse_hex(&h(&r)).unwrap())
    }

    #[test]
    fn edit_block_in_place_opens_the_dialog_only_for_one_selected_reference() {
        let (mut app, h) = app_with_reference();
        app.start("refedit");
        assert_ne!(app.ui.dialog.as_deref(), Some("refedit"), "nothing selected: the command line asks");
        app.session.cancel();
        app.session.set_selection(vec![h]);
        app.start("refedit");
        assert_eq!(app.ui.dialog.as_deref(), Some("refedit"));
        assert!(app.session.state().unwrap().doc.refedit.is_none(), "the dialog itself changes nothing");
    }

    #[test]
    fn prompting_for_nested_objects_starts_with_an_empty_working_set_and_picks() {
        let (mut app, h) = app_with_reference();
        app.session.set_selection(vec![h]);
        app.start("refedit");
        app.refedit_dlg.prompt = true;
        super::start(&mut app).unwrap();
        let st = app.session.state().unwrap();
        let r = st.doc.refedit.as_ref().expect("editing");
        assert!(r.items.is_empty() && !r.ghosts.is_empty(), "the whole block stands faded");
        assert!(app.session.prompting(), "asks for the objects to add");
    }
}
