//! The object snaps of Drafting Settings: opened by OSNAP on a short screen they scroll into
//! view, and Select All / Clear All tick and clear every mode without touching the on/off state.

use cadcraft_engine::Session;
use cadcraft_engine::snap::mode;
use cadcraft_ui_egui::{CadApp, Services, dialogs, theme};
use egui::accesskit::Role;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

fn harness() -> Harness<'static, CadApp> {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.cmdline("OS");
    let mut h = Harness::builder().with_size(egui::vec2(900.0, 560.0)).build_ui_state(
        |ui, app: &mut CadApp| {
            theme::apply(ui.ctx(), egui::Theme::Dark, false);
            dialogs::show(app, ui.ctx());
        },
        app,
    );
    h.run_steps(5);
    h
}

#[test]
fn osnap_opens_drafting_settings_at_the_object_snaps() {
    let h = harness();
    let w = h.get_by_role_and_label(Role::Window, "Drafting Settings").rect();
    let modes = h.get_by_label("Object snap modes").rect();
    assert!(w.contains_rect(modes), "the object snap modes are scrolled out of the dialog: {modes:?} outside {w:?}");
}

#[test]
fn select_all_and_clear_all_set_every_mode() {
    let mut h = harness();
    let every = mode::ALL.iter().fold(0, |acc, (bit, _)| acc | bit);
    h.get_by_label("Clear All").click();
    h.run_steps(3);
    assert_eq!(h.state().session.settings.osmode & every, 0, "Clear All left modes ticked");
    assert_eq!(h.state().session.settings.osmode & mode::OFF, 0, "Clear All turned the snaps off");
    h.get_by_label("Select All").click();
    h.run_steps(3);
    assert_eq!(h.state().session.settings.osmode & every, every, "Select All missed modes");
}
