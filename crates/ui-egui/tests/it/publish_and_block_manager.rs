//! The Batch Publish dialog (chosen sheets, one combined PDF or one per sheet) and the Block
//! Manager (list, delete with references, purge unused), driven through their widgets.

use cadcraft_engine::Session;
use cadcraft_engine::cmd::file::{IoHooks, io, set_io};
use cadcraft_engine::doc::{Drawing, EntityKind, Space};
use cadcraft_ui_egui::{CadApp, Services};
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::{Value, json};

fn fake_plot(_: &Drawing, space: &Space, opts: &Value) -> Result<Vec<u8>, String> {
    Ok(format!("%PDF-1.4 fake {space:?} {opts}").into_bytes())
}

/// A harness that draws the app's dialogs only.
fn harness(app: CadApp) -> Harness<'static, CadApp> {
    let mut h = Harness::builder().with_size(vec2(1200.0, 900.0)).build_ui_state(
        |ui, app: &mut CadApp| {
            app.logic(&ui.ctx().clone());
            cadcraft_ui_egui::dialogs::show(app, &ui.ctx().clone());
        },
        app,
    );
    h.run_steps(3);
    h
}

#[test]
fn batch_publish_writes_the_chosen_sheets_into_one_file() {
    set_io(IoHooks { read: |_, _| Err("no reader in tests".into()), write: |_, _| Err("no writer in tests".into()), plot: Some(fake_plot) });
    if io().and_then(|h| h.plot).is_none() {
        return; // another test installed hooks without a plotter first
    }
    let dir = std::env::temp_dir().join(format!("cadcraft-publish-dlg-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("set.pdf").to_string_lossy().to_string();
    let answer = path.clone();
    let services = Services { pick_save: Some(Box::new(move |_| Some(answer.clone()))), ..Services::default() };
    let mut app = CadApp::new(Session::new(), services);
    app.run("line", json!({ "points": [[0, 0], [10, 0]] })).unwrap();
    app.cmdline("PUBLISH");
    assert_eq!(app.ui.dialog.as_deref(), Some("publish"));
    let mut h = harness(app);

    // Only Layout2, into one file.
    h.get_by_label("Select None").click();
    h.run_steps(2);
    h.get_by_label("Layout2").click();
    h.get_by_label("One multi-page PDF file (one page per sheet)").click();
    h.run_steps(2);
    h.get_by_label("Publish...").click();
    h.run_steps(4);

    assert!(h.state().ui.dialog.is_none(), "the dialog closes once published");
    let text = String::from_utf8(std::fs::read(&path).expect("the combined file is written")).unwrap();
    assert!(text.contains("Layout2") && !text.contains("Layout1"), "only the chosen sheet: {text}");
    assert!(!dir.join("set-Layout2.pdf").exists(), "no per-sheet file");
    let _ = std::fs::remove_dir_all(&dir);
}

fn fake_plot_many(parts: &[(&Drawing, &Space, &Value)]) -> Result<(Vec<u8>, Vec<String>), String> {
    let mut out = String::from("%PDF-1.4 many");
    for (d, _, o) in parts {
        out.push_str(&format!(" [{} {}]", d.model.len(), o["layouts"]));
    }
    Ok((out.into_bytes(), Vec::new()))
}

#[test]
fn batch_publish_lists_every_open_drawing() {
    set_io(IoHooks { read: |_, _| Err("no reader in tests".into()), write: |_, _| Err("no writer in tests".into()), plot: Some(fake_plot) });
    cadcraft_engine::cmd::file::set_plot_many(fake_plot_many);
    if io().and_then(|h| h.plot).is_none() {
        return; // another test installed hooks without a plotter first
    }
    let dir = std::env::temp_dir().join(format!("cadcraft-publish-many-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("set.pdf").to_string_lossy().to_string();
    let answer = path.clone();
    let services = Services { pick_save: Some(Box::new(move |_| Some(answer.clone()))), ..Services::default() };
    let mut app = CadApp::new(Session::new(), services);
    app.run("line", json!({ "points": [[0, 0], [10, 0]] })).unwrap();
    app.run("line", json!({ "points": [[0, 5], [10, 5]] })).unwrap();
    let first = app.session.state().unwrap().title.clone();
    app.run("new", json!({})).unwrap();
    app.run("line", json!({ "points": [[0, 0], [3, 3]] })).unwrap();
    app.cmdline("PUBLISH");
    assert_eq!(app.ui.dialog.as_deref(), Some("publish"));
    let mut h = harness(app);

    // The active (second) drawing's sheets start ticked; tick all of the first drawing too,
    // through its own box, into one file.
    h.get_by_label(&first).click();
    h.run_steps(2);
    h.get_by_label("One multi-page PDF file (one page per sheet)").click();
    h.run_steps(2);
    h.get_by_label("Publish...").click();
    h.run_steps(4);

    assert!(h.state().ui.dialog.is_none(), "the dialog closes once published");
    let text = String::from_utf8(std::fs::read(&path).expect("the combined file is written")).unwrap();
    assert!(text.contains(r#"[2 ["Model","Layout1","Layout2"]] [1 ["Model","Layout1","Layout2"]]"#), "both drawings, in tab order: {text}");
    assert_eq!(h.state().session.active, 1, "the active drawing stays active");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Block DOOR placed twice and block TREE not placed.
fn app_with_blocks() -> CadApp {
    let mut app = CadApp::new(Session::new(), Services::default());
    let l = app.run("line", json!({ "points": [[0, 0], [2, 0]] })).unwrap();
    app.run("block", json!({ "name": "DOOR", "base": [0, 0], "handles": l["handles"], "keep": "delete" })).unwrap();
    app.run("insert", json!({ "name": "DOOR", "at": [0, 0] })).unwrap();
    app.run("insert", json!({ "name": "DOOR", "at": [10, 0] })).unwrap();
    let c = app.run("circle", json!({ "center": [0, 0], "radius": 1 })).unwrap();
    let hs = c.get("handles").cloned().unwrap_or_else(|| json!([c["handle"]]));
    app.run("block", json!({ "name": "TREE", "base": [0, 0], "handles": hs, "keep": "delete" })).unwrap();
    app
}

fn inserts(app: &CadApp) -> usize {
    app.session.doc().unwrap().model.iter().filter(|e| matches!(e.kind, EntityKind::Insert(_))).count()
}

#[test]
fn block_manager_deletes_a_block_with_its_references_and_purges_unused_ones() {
    let mut app = app_with_blocks();
    assert!(inserts(&app) > 0);
    app.cmdline("BLOCKMANAGER");
    assert_eq!(app.ui.dialog.as_deref(), Some("blockmanager"));
    let mut h = harness(app);

    h.get_by_label("DOOR").click();
    h.run_steps(2);
    h.get_by_label("Delete...").click();
    h.run_steps(2);
    // DOOR has references: the dialog asks before erasing them too.
    assert!(h.state().session.doc().unwrap().block("DOOR").is_some());
    h.get_by_label("Delete with References").click();
    h.run_steps(3);
    assert!(h.state().session.doc().unwrap().block("DOOR").is_none());
    assert_eq!(inserts(h.state()), 0, "its references went with it");

    h.get_by_label("Purge Unused (1)").click();
    h.run_steps(3);
    assert!(h.state().session.doc().unwrap().block("TREE").is_none(), "the unused block is purged");
    assert_eq!(h.state().ui.dialog.as_deref(), Some("blockmanager"), "the manager stays open");
}
