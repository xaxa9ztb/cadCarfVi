//! The Block Manager (BLOCKMANAGER typed or Draw ▸ Block ▸ Block Manager...): the drawing's block
//! definitions in one list, with how many references each has, a preview and their properties,
//! and the actions on a definition in one place: edit it in the Block Editor, insert it, select
//! its references, rename it, change its description, base point, units and behaviour, delete it
//! (with or without its references), purge the unused ones, make a new block and write one to a
//! file.
//!
//! A thin view over the engine: the list is BLOCKMANAGER's, and every change runs a command
//! (`blocks.set`, `blocks.delete`, `blocks.select`, `rename`, `purge`, `bedit`, `insert`), so each
//! is one undo step and an agent or a script can do all of it without the dialog.

use serde_json::{Value, json};

use crate::CadApp;

/// INSUNITS codes and their names, as the list offers them.
const UNITS: [(u8, &str); 21] = [
    (0, "Unitless"),
    (1, "Inches"),
    (2, "Feet"),
    (3, "Miles"),
    (4, "Millimeters"),
    (5, "Centimeters"),
    (6, "Meters"),
    (7, "Kilometers"),
    (8, "Microinches"),
    (9, "Mils"),
    (10, "Yards"),
    (11, "Angstroms"),
    (12, "Nanometers"),
    (13, "Microns"),
    (14, "Decimeters"),
    (15, "Dekameters"),
    (16, "Hectometers"),
    (17, "Gigameters"),
    (18, "Astronomical units"),
    (19, "Light years"),
    (20, "Parsecs"),
];

/// One block definition as BLOCKMANAGER lists it.
#[derive(Clone, Debug, Default)]
struct Row {
    name: String,
    description: String,
    references: u64,
    entities: u64,
    base: [f64; 2],
    units: u8,
    explodable: bool,
    uniform: bool,
    annotative: bool,
    dynamic: bool,
}

impl Row {
    fn from_json(v: &Value) -> Option<Row> {
        let base = v["base"].as_array();
        let at = |i: usize| base.and_then(|b| b.get(i)).and_then(Value::as_f64).unwrap_or(0.0);
        Some(Row {
            name: v["name"].as_str()?.to_string(),
            description: v["description"].as_str().unwrap_or_default().to_string(),
            references: v["references"].as_u64().unwrap_or(0),
            entities: v["entities"].as_u64().unwrap_or(0),
            base: [at(0), at(1)],
            units: v["units"].as_u64().and_then(|u| u8::try_from(u).ok()).unwrap_or(0),
            explodable: v["explodable"].as_bool().unwrap_or(true),
            uniform: v["scaleUniformly"].as_bool().unwrap_or(false),
            annotative: v["annotative"].as_bool().unwrap_or(false),
            dynamic: v["dynamic"].as_bool().unwrap_or(false),
        })
    }
}

/// The properties being edited for the selected block, applied with Apply.
#[derive(Clone, Debug, Default, PartialEq)]
struct Edit {
    name: String,
    description: String,
    base: [f64; 2],
    units: u8,
    explodable: bool,
    uniform: bool,
    annotative: bool,
}

impl Edit {
    fn of(r: &Row) -> Edit {
        Edit {
            name: r.name.clone(),
            description: r.description.clone(),
            base: r.base,
            units: r.units,
            explodable: r.explodable,
            uniform: r.uniform,
            annotative: r.annotative,
        }
    }
}

/// The dialog's state while it is open.
#[derive(Default)]
pub struct State {
    /// The drawing (uid) and its revision the list was read for.
    read_for: Option<(u64, u64)>,
    uid: Option<u64>,
    rows: Vec<Row>,
    truncated: bool,
    filter: String,
    /// Only blocks with no references.
    unused_only: bool,
    selected: Option<String>,
    edit: Edit,
    /// Delete was pressed: asking whether to erase the references too.
    confirm_delete: bool,
    /// The last action's outcome (`Err` shown as a warning).
    status: Option<Result<String, String>>,
}

thread_local! {
    static STATE: std::cell::RefCell<Option<State>> = const { std::cell::RefCell::new(None) };
}

/// BLOCKMANAGER typed or from the menu opens the dialog; JSON calls run the engine's command.
pub fn route(app: &mut CadApp, id: &str, params: &Value) -> Option<Result<Value, String>> {
    if !matches!(id, "blockmanager" | "bmanager") || !params.is_null() {
        return None;
    }
    Some(open(app))
}

pub fn open(app: &mut CadApp) -> Result<Value, String> {
    let uid = app.session.state().map_err(|e| e.to_string())?.uid;
    // A block reference selected names the block shown first.
    let selected = app.session.doc().ok().and_then(|d| {
        let sel = app.session.selection();
        match sel.as_slice() {
            [h] => match &d.entity(*h)?.kind {
                cadcraft_engine::doc::EntityKind::Insert(i) => Some(i.block.clone()),
                _ => None,
            },
            _ => None,
        }
    });
    STATE.with(|s| *s.borrow_mut() = Some(State { uid: Some(uid), selected, ..State::default() }));
    app.ui.dialog = Some("blockmanager".into());
    Ok(Value::Null)
}

/// Read the list again when the drawing changed since it was read.
fn refresh(app: &mut CadApp, st: &mut State) {
    let Ok(ds) = app.session.state() else { return };
    let key = (ds.uid, ds.revision);
    if st.read_for == Some(key) {
        return;
    }
    st.read_for = Some(key);
    match app.session.execute("blockmanager", &json!({})) {
        Ok(v) => {
            st.rows = v["blocks"].as_array().map(|a| a.iter().filter_map(Row::from_json).collect()).unwrap_or_default();
            st.truncated = v["truncated"].as_bool().unwrap_or(false);
        }
        Err(e) => {
            st.rows.clear();
            st.status = Some(Err(e.to_string()));
        }
    }
    // The selection follows a renamed or deleted block: keep it only while the block is listed.
    let selected = st.selected.as_deref().and_then(|n| st.rows.iter().find(|r| r.name.eq_ignore_ascii_case(n))).cloned();
    match selected {
        Some(r) => {
            st.selected = Some(r.name.clone());
            st.edit = Edit::of(&r);
        }
        None => {
            st.selected = None;
            st.edit = Edit::default();
        }
    }
}

/// What a button asked for, done after the window is drawn.
enum Act {
    Select(String),
    Apply,
    Edit,
    Insert,
    SelectReferences,
    Delete { erase: bool },
    PurgeUnused,
    NewBlock,
    WriteBlock,
}

/// The parameters `blocks.set` takes to bring `row` to `edit`; None when nothing changed.
fn set_params(row: &Row, edit: &Edit) -> Option<Value> {
    let mut p = json!({ "name": row.name });
    let mut any = false;
    if edit.description != row.description {
        p["description"] = json!(edit.description);
        any = true;
    }
    if edit.base != row.base {
        p["base"] = json!(edit.base);
        any = true;
    }
    if edit.units != row.units {
        p["units"] = json!(edit.units);
        any = true;
    }
    if edit.explodable != row.explodable {
        p["explodable"] = json!(edit.explodable);
        any = true;
    }
    if edit.uniform != row.uniform {
        p["scaleUniformly"] = json!(edit.uniform);
        any = true;
    }
    if edit.annotative != row.annotative {
        p["annotative"] = json!(edit.annotative);
        any = true;
    }
    any.then_some(p)
}

fn units_name(u: u8) -> &'static str {
    UNITS.iter().find(|(c, _)| *c == u).map_or("Unitless", |(_, n)| n)
}

pub fn dialog(app: &mut CadApp, ctx: &egui::Context, open: &mut bool) {
    let Some(mut st) = STATE.with(|s| s.borrow_mut().take()) else {
        *open = false;
        return;
    };
    if app.session.state().map(|s| s.uid).ok() != st.uid {
        *open = false;
        return;
    }
    refresh(app, &mut st);
    let in_editor = app.session.state().ok().and_then(|s| s.block_editor().map(str::to_string)).is_some();
    let row = st.selected.as_deref().and_then(|n| st.rows.iter().find(|r| r.name == n)).cloned();
    let list = row.as_ref().and_then(|r| crate::bedit::preview(app, &r.name));
    let mut act: Option<Act> = None;
    let t = crate::theme::Tokens::get();
    egui::Window::new(crate::tl!("Block Manager"))
        .id(egui::Id::unique("cc_block_manager"))
        .open(open)
        .collapsible(false)
        .resizable(true)
        .default_size([760.0, 520.0])
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
        .show(ctx, |ui| {
            if in_editor {
                ui.colored_label(t.warn, crate::tl!("The Block Editor is open: close it (BCLOSE) to change block definitions here."));
            }
            ui.horizontal(|ui| {
                let label = ui.label(crate::tl!("Search"));
                ui.add(egui::TextEdit::singleline(&mut st.filter).desired_width(180.0)).labelled_by(label.id);
                ui.checkbox(&mut st.unused_only, crate::tl!("Unused only"));
                ui.separator();
                if ui.button(crate::tl!("New Block...")).on_hover_text(crate::tl!("Make a block from objects (BLOCK)")).clicked() {
                    act = Some(Act::NewBlock);
                }
                if ui.button(crate::tl!("Write Block...")).on_hover_text(crate::tl!("Write a block or objects to a drawing file (WBLOCK)")).clicked() {
                    act = Some(Act::WriteBlock);
                }
                let unused = st.rows.iter().filter(|r| r.references == 0).count();
                if ui
                    .add_enabled(unused > 0 && !in_editor, egui::Button::new(crate::tf!("Purge Unused ({n})", n = unused)))
                    .on_hover_text(crate::tl!("Delete every block definition with no references"))
                    .clicked()
                {
                    act = Some(Act::PurgeUnused);
                }
            });
            ui.separator();
            ui.columns(2, |cols| {
                // The list.
                let ui = &mut cols[0];
                let needle = st.filter.trim().to_lowercase();
                egui::ScrollArea::vertical().id_salt("cc_block_manager_list").max_height(380.0).show(ui, |ui| {
                    egui::Grid::new("cc_block_manager_grid").striped(true).num_columns(3).show(ui, |ui| {
                        ui.strong(crate::tl!("Name"));
                        ui.strong(crate::tl!("References"));
                        ui.strong(crate::tl!("Objects"));
                        ui.end_row();
                        for r in st.rows.iter().filter(|r| needle.is_empty() || r.name.to_lowercase().contains(&needle)).filter(|r| !st.unused_only || r.references == 0) {
                            let on = st.selected.as_deref() == Some(r.name.as_str());
                            let label = if r.dynamic { format!("{} {}", r.name, crate::tl!("(dynamic)")) } else { r.name.clone() };
                            let resp = ui.selectable_label(on, label);
                            if resp.clicked() {
                                act = Some(Act::Select(r.name.clone()));
                            }
                            if resp.double_clicked() {
                                act = Some(Act::Edit);
                            }
                            ui.label(r.references.to_string());
                            ui.label(r.entities.to_string());
                            ui.end_row();
                        }
                    });
                    if st.rows.is_empty() {
                        ui.label(crate::tl!("This drawing has no blocks."));
                    }
                    if st.truncated {
                        ui.label(crate::tl!("Only the first blocks are listed; search to narrow the list."));
                    }
                });
                // The selected block.
                let ui = &mut cols[1];
                let Some(r) = &row else {
                    ui.label(crate::tl!("Select a block in the list."));
                    return;
                };
                crate::bedit::draw_preview(ui, list.as_deref(), crate::tl!("No objects"));
                ui.label(crate::tf!("{n} reference(s), {m} object(s)", n = r.references, m = r.entities));
                ui.add_space(4.0);
                egui::Grid::new("cc_block_manager_props").num_columns(2).show(ui, |ui| {
                    let label = ui.label(crate::tl!("Name"));
                    ui.add_enabled(!in_editor, egui::TextEdit::singleline(&mut st.edit.name)).labelled_by(label.id);
                    ui.end_row();
                    let label = ui.label(crate::tl!("Description"));
                    ui.add_enabled(!in_editor, egui::TextEdit::singleline(&mut st.edit.description).char_limit(255)).labelled_by(label.id);
                    ui.end_row();
                    ui.label(crate::tl!("Base point"));
                    ui.horizontal(|ui| {
                        let x = ui.label("X");
                        ui.add_enabled(!in_editor, egui::DragValue::new(&mut st.edit.base[0]).speed(0.1)).labelled_by(x.id);
                        let y = ui.label("Y");
                        ui.add_enabled(!in_editor, egui::DragValue::new(&mut st.edit.base[1]).speed(0.1)).labelled_by(y.id);
                    });
                    ui.end_row();
                    let label = ui.label(crate::tl!("Block unit"));
                    ui.add_enabled_ui(!in_editor, |ui| {
                        egui::ComboBox::from_id_salt("cc_block_manager_units").selected_text(crate::i18n::t(units_name(st.edit.units))).show_ui(ui, |ui| {
                            for (code, name) in UNITS {
                                ui.selectable_value(&mut st.edit.units, code, crate::i18n::t(name));
                            }
                        })
                    })
                    .response
                    .labelled_by(label.id);
                    ui.end_row();
                });
                ui.add_enabled_ui(!in_editor, |ui| {
                    ui.checkbox(&mut st.edit.explodable, crate::tl!("Allow exploding"));
                    ui.checkbox(&mut st.edit.uniform, crate::tl!("Scale uniformly"));
                    ui.checkbox(&mut st.edit.annotative, crate::tl!("Annotative"));
                });
                let changed = st.edit != Edit::of(r);
                ui.horizontal(|ui| {
                    if ui.add_enabled(changed && !in_editor, egui::Button::new(crate::tl!("Apply"))).clicked() {
                        act = Some(Act::Apply);
                    }
                    if ui.add_enabled(changed, egui::Button::new(crate::tl!("Reset"))).clicked() {
                        st.edit = Edit::of(r);
                    }
                });
                ui.separator();
                ui.horizontal_wrapped(|ui| {
                    if ui.button(crate::tl!("Edit Block")).on_hover_text(crate::tl!("Open the block in the Block Editor (BEDIT)")).clicked() {
                        act = Some(Act::Edit);
                    }
                    if ui.add_enabled(!in_editor, egui::Button::new(crate::tl!("Insert"))).clicked() {
                        act = Some(Act::Insert);
                    }
                    if ui
                        .add_enabled(r.references > 0, egui::Button::new(crate::tl!("Select References")))
                        .on_hover_text(crate::tl!("Select this block's references in the current space"))
                        .clicked()
                    {
                        act = Some(Act::SelectReferences);
                    }
                    if ui.add_enabled(!in_editor, egui::Button::new(crate::tl!("Delete..."))).clicked() {
                        if r.references == 0 {
                            act = Some(Act::Delete { erase: false });
                        } else {
                            st.confirm_delete = true;
                        }
                    }
                });
                if st.confirm_delete {
                    ui.group(|ui| {
                        ui.colored_label(t.warn, crate::tf!("\"{name}\" has {n} reference(s).", name = r.name, n = r.references));
                        ui.horizontal(|ui| {
                            if ui.button(crate::tl!("Delete with References")).clicked() {
                                act = Some(Act::Delete { erase: true });
                            }
                            if ui.button(crate::tl!("Cancel")).clicked() {
                                st.confirm_delete = false;
                            }
                        });
                    });
                }
            });
            if let Some(s) = &st.status {
                ui.separator();
                let shown = match s {
                    Ok(m) => ui.label(m.as_str()),
                    Err(e) => ui.colored_label(t.warn, e.as_str()),
                };
                ui.ctx().accesskit_node_builder(shown.id, |node| node.set_live(egui::accesskit::Live::Polite));
            }
        });
    if crate::framework::escape_pressed(ctx) && !st.confirm_delete {
        *open = false;
    }
    if let Some(a) = act {
        do_act(app, &mut st, row.as_ref(), a, open);
    }
    if *open {
        STATE.with(|s| *s.borrow_mut() = Some(st));
    }
}

/// The outcome of command `id`, as a status line.
fn outcome(r: Result<Value, String>, done: impl FnOnce(&Value) -> String) -> Result<String, String> {
    r.map(|v| v["message"].as_str().map(str::to_string).unwrap_or_else(|| done(&v)))
}

fn do_act(app: &mut CadApp, st: &mut State, row: Option<&Row>, act: Act, open: &mut bool) {
    if let Act::Select(name) = &act {
        st.confirm_delete = false;
        st.status = None;
        if let Some(r) = st.rows.iter().find(|r| &r.name == name) {
            st.edit = Edit::of(r);
        }
        st.selected = Some(name.clone());
        return;
    }
    match act {
        Act::NewBlock => {
            *open = false;
            app.start("block");
            return;
        }
        Act::WriteBlock => {
            *open = false;
            let _ = app.run("wblock", Value::Null);
            return;
        }
        Act::PurgeUnused => {
            st.status = Some(outcome(app.run("purge", json!({ "type": "blocks" })), |v| format!("Purged: {}", v["purged"])));
            return;
        }
        _ => {}
    }
    let Some(r) = row else { return };
    let name = r.name.clone();
    st.status = Some(match act {
        Act::Apply => {
            let mut result = Ok(String::new());
            // Properties first, under the old name, then the rename.
            if let Some(p) = set_params(r, &st.edit) {
                result = outcome(app.run("blocks.set", p), |v| format!("Block \"{name}\": {} changed.", v["changed"]));
            }
            let to = st.edit.name.trim().to_string();
            if result.is_ok() && !to.is_empty() && to != name {
                result = outcome(app.run("rename", json!({ "table": "block", "from": name, "to": to })), |_| format!("Block \"{name}\" renamed to \"{to}\"."));
                if result.is_ok() {
                    st.selected = Some(to);
                }
            }
            result
        }
        Act::Edit => {
            match app.run("bedit", json!({ "name": name })) {
                Ok(_) => {
                    *open = false;
                    return;
                }
                Err(e) => Err(e),
            }
        }
        Act::Insert => {
            *open = false;
            if app.session.current_prompt().is_some() {
                app.session.cancel();
            }
            if let Err(e) = app.session.start("insert").map_err(|e| e.to_string()).and_then(|_| app.session.input(cadcraft_engine::Input::Text(name.clone())).map_err(|e| e.to_string())) {
                app.set_status(e);
            }
            return;
        }
        Act::SelectReferences => {
            let r = outcome(app.run("blocks.select", json!({ "name": name })), |v| format!("{} reference(s) selected.", v["selected"]));
            if r.is_ok() {
                // The selection is on the drawing: get the dialog out of the way.
                *open = false;
                return;
            }
            r
        }
        Act::Delete { erase } => {
            st.confirm_delete = false;
            let p = json!({ "name": name, "references": if erase { "erase" } else { "refuse" } });
            outcome(app.run("blocks.delete", p), |v| match v["erased"].as_u64() {
                Some(n) if n > 0 => format!("Block \"{name}\" deleted with {n} reference(s)."),
                _ => format!("Block \"{name}\" deleted."),
            })
        }
        Act::Select(_) | Act::NewBlock | Act::WriteBlock | Act::PurgeUnused => return,
    });
    // The drawing changed: read the list again on the next frame.
    st.read_for = None;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_sends_only_the_changed_properties() {
        let row = Row { name: "DOOR".into(), explodable: true, ..Row::default() };
        assert!(set_params(&row, &Edit::of(&row)).is_none(), "nothing changed, nothing sent");
        let edit = Edit { explodable: false, units: 4, ..Edit::of(&row) };
        let p = set_params(&row, &edit).unwrap();
        assert_eq!(p["explodable"], false);
        assert_eq!(p["units"], 4);
        assert!(p.get("description").is_none() && p.get("base").is_none());
    }
}
