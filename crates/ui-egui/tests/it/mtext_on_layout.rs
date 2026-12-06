//! MTEXT on a layout, picked with the mouse as a user does (#57): the click on the opposite corner
//! opens the in-place editor, and a click outside it keeps the text. The app froze there: the
//! editor looked up the layer under a press while holding egui's input lock.

use cadcraft_engine::Session;
use cadcraft_engine::doc::{EntityKind, Space};
use cadcraft_engine::geom::Vec2;
use cadcraft_ui_egui::{CadApp, Services};
use egui::{Event, Modifiers, PointerButton, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

fn click(h: &mut Harness<'_, CadApp>, at: Vec2) {
    // Far enough from the last click not to make a double-click.
    h.run_steps(40);
    let xf = h.state().canvas.xf.unwrap();
    let pos = xf.to_screen(at);
    assert!(xf.rect.contains(pos), "{at:?} is on the drawing area");
    h.event(Event::PointerMoved(pos));
    h.run_steps(2);
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(1);
    }
    h.run_steps(2);
}

fn mtexts_on_layout(h: &Harness<'_, CadApp>) -> Vec<String> {
    let d = h.state().session.doc().unwrap();
    d.layout("Layout1")
        .unwrap()
        .entities
        .iter()
        .filter_map(|e| match &e.kind {
            EntityKind::MText(m) => Some(m.contents.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn mtext_picked_on_a_layout_opens_the_editor_and_a_click_outside_keeps_it() {
    let mut app = CadApp::new(Session::new(), Services::default());
    app.session.execute("layout.set", &json!({ "name": "Layout1" })).unwrap();
    let mut h = Harness::builder()
        .with_context_setup(cadcraft_ui_egui::framework::install_headless)
        .with_size(vec2(1600.0, 1000.0))
        .with_step_dt(1.0 / 60.0)
        .build_ui_state(
            |ui, app: &mut CadApp| {
                app.logic(ui.ctx());
                app.ui(ui);
            },
            app,
        );
    h.run_steps(10);
    assert!(matches!(h.state().session.state().unwrap().space, Space::Paper(_)), "on the layout");
    h.state_mut().start("mtext");
    h.run_steps(3);
    click(&mut h, Vec2::new(2.0, 6.0));
    click(&mut h, Vec2::new(6.0, 4.0));
    assert!(h.state().session.editing_mtext().is_some(), "the editor is open");
    h.get_by_role_and_label(egui::accesskit::Role::MultilineTextInput, "Text").focus();
    h.run_steps(2);
    h.event(Event::Text("Ghi chú".into()));
    h.run_steps(3);
    click(&mut h, Vec2::new(8.0, 1.5));
    assert!(h.state().session.running.is_none(), "the click outside ended MTEXT");
    assert_eq!(mtexts_on_layout(&h), vec!["Ghi chú".to_string()]);
}
