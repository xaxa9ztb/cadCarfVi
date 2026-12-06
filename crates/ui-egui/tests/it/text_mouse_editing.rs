//! Creating and editing text with the mouse, as a user does, in model space and on a layout (#57):
//! the click on MTEXT's opposite corner opens the in-place editor, a double-click opens it on an
//! existing text, and a click outside keeps what was typed. The app froze there: the editor looked
//! up the layer under a press while holding egui's input lock. A freeze fails these tests (egui's
//! debug lock gives up after 10 s).

use cadcraft_engine::Session;
use cadcraft_engine::doc::{EntityKind, Space};
use cadcraft_engine::geom::Vec2;
use cadcraft_ui_egui::{CadApp, Services};
use egui::{Event, Modifiers, PointerButton, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use serde_json::json;

/// A new drawing shown in model space (zoomed on 0..10 × 0..8) or on Layout1.
fn harness(layout: bool) -> Harness<'static, CadApp> {
    let mut app = CadApp::new(Session::new(), Services::default());
    if layout {
        app.session.execute("layout.set", &json!({ "name": "Layout1" })).unwrap();
    } else {
        app.session.execute("view.set", &json!({ "center": [5, 4], "height": 10 })).unwrap();
        app.canvas.zoom_pending = false;
    }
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
    assert_eq!(matches!(h.state().session.state().unwrap().space, Space::Paper(_)), layout);
    h
}

fn press_release(h: &mut Harness<'_, CadApp>, pos: egui::Pos2) {
    for pressed in [true, false] {
        h.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        h.run_steps(1);
    }
}

/// A click (`times` 1) or double-click (2) at drawing point `at`.
fn click(h: &mut Harness<'_, CadApp>, at: Vec2, times: usize) {
    // Far enough from the last click not to make a double-click.
    h.run_steps(40);
    let xf = h.state().canvas.xf.unwrap();
    let pos = xf.to_screen(at);
    assert!(xf.rect.contains(pos), "{at:?} is on the drawing area");
    h.event(Event::PointerMoved(pos));
    h.run_steps(2);
    for _ in 0..times {
        press_release(h, pos);
    }
    h.run_steps(3);
}

fn type_in_box(h: &mut Harness<'_, CadApp>, role: egui::accesskit::Role, s: &str) {
    h.get_by_role_and_label(role, "Text").focus();
    h.run_steps(2);
    h.event(Event::Text(s.into()));
    h.run_steps(3);
}

/// Texts (TEXT values and MTEXT contents) in the space shown.
fn texts(h: &Harness<'_, CadApp>, layout: bool) -> Vec<String> {
    let d = h.state().session.doc().unwrap();
    let list: Vec<_> = if layout { d.layout("Layout1").unwrap().entities.iter().collect() } else { d.model.iter().collect() };
    list.into_iter()
        .filter_map(|e| match &e.kind {
            EntityKind::MText(m) => Some(m.contents.clone()),
            EntityKind::Text(t) => Some(t.value.clone()),
            _ => None,
        })
        .collect()
}

fn create_mtext_then_edit_it(layout: bool) {
    let mut h = harness(layout);
    h.state_mut().start("mtext");
    h.run_steps(3);
    click(&mut h, Vec2::new(2.0, 6.0), 1);
    click(&mut h, Vec2::new(6.0, 4.0), 1);
    assert!(h.state().session.editing_mtext().is_some(), "the editor is open");
    type_in_box(&mut h, egui::accesskit::Role::MultilineTextInput, "Ghi chú");
    click(&mut h, Vec2::new(8.0, 1.5), 1);
    assert!(h.state().session.running.is_none(), "the click outside ended MTEXT");
    assert_eq!(texts(&h, layout), vec!["Ghi chú".to_string()]);

    // Double-click it, add to it, click outside: kept, no freeze.
    click(&mut h, Vec2::new(2.3, 5.7), 2);
    assert_eq!(h.state().session.running.as_ref().map(|r| r.id.as_str()), Some("textedit"), "the double-click edits the MTEXT");
    type_in_box(&mut h, egui::accesskit::Role::MultilineTextInput, " mới");
    click(&mut h, Vec2::new(8.0, 1.5), 1);
    // TEXTEDIT then asks for the next object, as AutoCAD's does.
    assert!(h.state().session.text_editor().is_none(), "the click outside closed the editor");
    assert_eq!(texts(&h, layout), vec!["Ghi chú mới".to_string()]);
}

fn edit_text_by_double_click(layout: bool) {
    let mut h = harness(layout);
    h.state_mut().run("text", json!({ "at": [2, 5], "text": "HELLO", "height": 0.5 })).unwrap();
    h.run_steps(3);
    click(&mut h, Vec2::new(2.4, 5.2), 2);
    assert!(h.state().session.text_editor().is_some(), "the double-click edits the TEXT");
    // The one-line box opens focused with the whole text selected: typing replaces it.
    h.event(Event::Text("XIN CHÀO".into()));
    h.run_steps(3);
    click(&mut h, Vec2::new(8.0, 1.5), 1);
    assert!(h.state().session.text_editor().is_none(), "the click outside closed the editor");
    assert_eq!(texts(&h, layout), vec!["XIN CHÀO".to_string()]);
}

#[test]
fn mtext_created_and_edited_with_the_mouse_on_a_layout() {
    create_mtext_then_edit_it(true);
}

#[test]
fn mtext_created_and_edited_with_the_mouse_in_model_space() {
    create_mtext_then_edit_it(false);
}

#[test]
fn text_edited_with_the_mouse_on_a_layout() {
    edit_text_by_double_click(true);
}

#[test]
fn text_edited_with_the_mouse_in_model_space() {
    edit_text_by_double_click(false);
}
