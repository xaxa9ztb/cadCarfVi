//! File ▸ Page Setup Manager: a layout's paper units can be millimetres on an inch-family sheet
//! (an ARCH D sheet in a metric drawing, #3249), so the sheet measures 914.4 x 609.6 units.

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services};
use egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

#[test]
fn page_setup_switches_an_arch_d_sheet_to_millimetres() {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.run("units", json!({ "insunits": 4 })).unwrap();
    app.run("pagesetup", json!({ "layout": "Layout1", "paper": "ARCH D", "landscape": true })).unwrap();
    let inch = cadcraft_render::sheet(app.session.doc().unwrap(), "Layout1").unwrap();
    assert!((inch.size.x - 36.0).abs() < 1e-9, "{:?}", inch.size);
    app.start("pagesetup");
    // The dialog's existing combo boxes (device, paper, plot area, plot style) have no
    // accessible name yet; that check is not what this test is about.
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1600.0, 1000.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    h.get_by_label("Millimeters").click();
    h.run_steps(5);
    let d = h.state().session.doc().unwrap();
    assert_eq!(d.layout("Layout1").unwrap().page.paper_mm, Some(true));
    let mm = cadcraft_render::sheet(d, "Layout1").unwrap();
    assert!((mm.size.x - 914.4).abs() < 1e-9 && (mm.size.y - 609.6).abs() < 1e-9, "{:?}", mm.size);
}

#[test]
fn page_setup_switches_a_metric_drawing_sheet_to_inches() {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.run("setvar", json!({ "name": "MEASUREMENT", "value": 1 })).unwrap();
    app.run("pagesetup", json!({ "layout": "Layout1", "paper": "ARCH D", "landscape": true })).unwrap();
    let mm = cadcraft_render::sheet(app.session.doc().unwrap(), "Layout1").unwrap();
    assert!((mm.size.x - 914.4).abs() < 1e-9 && (mm.size.y - 609.6).abs() < 1e-9, "{:?}", mm.size);
    app.start("pagesetup");
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1600.0, 1000.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    h.get_by_label("Inches").click();
    h.run_steps(5);
    let d = h.state().session.doc().unwrap();
    assert_eq!(d.layout("Layout1").unwrap().page.paper_mm, Some(false));
    let inch = cadcraft_render::sheet(d, "Layout1").unwrap();
    assert!((inch.size.x - 36.0).abs() < 1e-9 && (inch.size.y - 24.0).abs() < 1e-9, "{:?}", inch.size);
}

#[test]
fn clicking_the_inherited_paper_units_records_the_choice() {
    // The layout starts with no explicit units and inherits MEASUREMENT 0 (inches). Clicking the
    // selected Inches radio must record that choice, so a later MEASUREMENT change cannot flip
    // the sheet to millimetres (#3249).
    let mut app = CadApp::new(Session::new(), Services::default());
    app.run("pagesetup", json!({ "layout": "Layout1", "paper": "ARCH D", "landscape": true })).unwrap();
    assert_eq!(app.session.doc().unwrap().layout("Layout1").unwrap().page.paper_mm, None);
    app.start("pagesetup");
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1600.0, 1000.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    h.get_by_label("Inches").click();
    h.run_steps(5);
    assert_eq!(h.state().session.doc().unwrap().layout("Layout1").unwrap().page.paper_mm, Some(false));
    h.state_mut().run("setvar", json!({ "name": "MEASUREMENT", "value": 1 })).unwrap();
    let d = h.state().session.doc().unwrap();
    assert_eq!(d.layout("Layout1").unwrap().page.paper_mm, Some(false));
    let inch = cadcraft_render::sheet(d, "Layout1").unwrap();
    assert_eq!(inch.unit_mm, 25.4);
    assert!((inch.size.x - 36.0).abs() < 1e-9 && (inch.size.y - 24.0).abs() < 1e-9, "{:?}", inch.size);
}

/// File ▸ Page Setup Manager ▸ Plot window from a block: one block chosen once sets the plot
/// window of every layout that places it, each around its own copy.
#[test]
fn page_setup_takes_each_layouts_plot_window_from_a_frame_block() {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.run("line", json!({ "points": [[0, 0], [400, 0], [400, 280], [0, 280]], "closed": true })).unwrap();
    let handles: Vec<String> = app.session.doc().unwrap().model.iter().map(|e| e.handle.hex()).collect();
    app.run("block", json!({ "name": "KHUNG", "base": [0, 0], "handles": handles })).unwrap();
    for (layout, at) in [("Layout1", [0.0, 0.0]), ("Layout2", [500.0, 300.0])] {
        app.run("layout.set", json!({ "name": layout })).unwrap();
        app.run("pspace", serde_json::Value::Null).unwrap();
        app.run("insert", json!({ "name": "KHUNG", "at": at })).unwrap();
    }
    app.start("pagesetup");
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1600.0, 1000.0))
        .with_accessibility_check(false)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(5);
    h.get_by_label("Plot window from a block").click();
    h.run_steps(5);
    h.get_by_value("Choose a block").click();
    h.run_steps(5);
    h.get_by_label("KHUNG").click();
    h.run_steps(5);
    h.get_by_label("Apply to checked layouts").click();
    h.run_steps(5);
    let d = h.state().session.doc().unwrap();
    let window = |l: &str| {
        let p = &d.layout(l).unwrap().page;
        assert_eq!(p.plot_area, "window", "{l}");
        p.plot_window
    };
    let (a, b) = (window("Layout1"), window("Layout2"));
    // Each window is around its own layout's frame.
    assert!(a[0] < 200.0 && a[2] > 200.0 && a[2] < 500.0, "{a:?}");
    assert!(b[0] > 400.0 && b[0] < 700.0 && b[2] > 700.0, "{b:?}");
}
