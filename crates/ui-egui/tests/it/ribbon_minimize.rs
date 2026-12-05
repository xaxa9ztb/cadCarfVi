//! A minimized ribbon still reaches every tool: clicking a tab (minimized to tabs) or a panel
//! button opens its tools over the drawing, and starting one closes them.

use cadcraft_engine::Session;
use cadcraft_ui_egui::ribbon::Flyout;
use cadcraft_ui_egui::{CadApp, Services};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

fn harness(state: &str) -> Harness<'static, CadApp> {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.ui.show_ribbon = true;
    app.run("ui.ribbon.state", json!({ "state": state })).unwrap();
    Harness::builder().with_context_setup(cadcraft_ui_egui::framework::install_headless).with_size(egui::vec2(1400.0, 900.0)).build_ui_state(
        |ui, app: &mut CadApp| {
            app.logic(ui.ctx());
            app.ui(ui);
        },
        app,
    )
}

#[test]
fn a_tab_opens_a_flyout_of_its_tools() {
    let mut h = harness("tabs");
    h.run();
    let before = h.query_all_by_label("Multiple Point").count();
    h.get_by_label("Home").click();
    h.run();
    assert_eq!(h.state().ui.ribbon_flyout, Some(Flyout::Tab));
    assert!(h.query_all_by_label("Multiple Point").count() > before, "the Home tools show");
    h.query_all_by_label("Multiple Point").last().unwrap().click();
    h.run();
    assert_eq!(h.state().ui.ribbon_flyout, None, "a tool closes the flyout");
    assert!(h.state().session.running.is_some(), "and starts");
}

#[test]
fn a_panel_button_opens_that_panel_only() {
    let mut h = harness("panelButtons");
    h.run();
    let count = |h: &Harness<'_, CadApp>, label: &str| h.query_all_by_label(label).count();
    let (utilities, draw) = (count(&h, "Quick Select"), count(&h, "Multiple Point"));
    h.get_by_label("Utilities").click();
    h.run();
    assert!(matches!(h.state().ui.ribbon_flyout, Some(Flyout::Panel(_))));
    assert!(count(&h, "Quick Select") > utilities, "the Utilities panel's tools show");
    assert_eq!(count(&h, "Multiple Point"), draw, "the Draw panel's don't");
    h.key_press(egui::Key::Escape);
    h.run();
    assert_eq!(h.state().ui.ribbon_flyout, None, "Escape closes it");
}
