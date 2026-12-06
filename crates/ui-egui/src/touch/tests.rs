use egui::{Event, Modifiers, PointerButton, Pos2, TouchDeviceId, TouchId, TouchPhase, pos2};

use super::*;

const HOLD: f64 = 0.25;

fn finger(id: u64, phase: TouchPhase, pos: Pos2) -> Event {
    Event::Touch { device_id: TouchDeviceId(0), id: TouchId(id), phase, pos, force: None }
}

fn button(button: PointerButton, pressed: bool, pos: Pos2) -> Event {
    Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE }
}

/// What a browser sends for a finger going down: the pointer's press, then the touch's own press
/// and the touch.
fn down(id: u64, pos: Pos2) -> Vec<Event> {
    vec![button(PointerButton::Primary, true, pos), button(PointerButton::Primary, true, pos), finger(id, TouchPhase::Start, pos)]
}

/// ... and for it lifting: the release twice, the pointer leaving, and the touch.
fn up(id: u64, pos: Pos2) -> Vec<Event> {
    vec![button(PointerButton::Primary, false, pos), button(PointerButton::Primary, false, pos), Event::PointerGone, finger(id, TouchPhase::End, pos)]
}

fn run(touch: &mut Touch, mut events: Vec<Event>, now: f64) -> (Vec<Event>, Option<f64>) {
    let wake = touch.translate(&mut events, now, TouchPref::Auto, HOLD);
    (events, wake)
}

fn presses(events: &[Event]) -> Vec<(PointerButton, bool)> {
    events
        .iter()
        .filter_map(|e| match e {
            Event::PointerButton { button, pressed, .. } => Some((*button, *pressed)),
            _ => None,
        })
        .collect()
}

fn touched() -> Touch {
    Touch { seen: true, ..Touch::default() }
}

#[test]
fn the_choice_parses_and_turns_on_with_a_touch_screen() {
    for p in TouchPref::ALL {
        assert_eq!(TouchPref::parse(p.as_str()), Some(p));
    }
    assert_eq!(TouchPref::parse(" ON "), Some(TouchPref::On));
    assert_eq!(TouchPref::parse("sometimes"), None);
    assert!(!TouchPref::Auto.resolve(false) && TouchPref::Auto.resolve(true));
    assert!(TouchPref::On.resolve(false) && !TouchPref::Off.resolve(true));
}

#[test]
fn without_touch_mode_the_input_is_left_alone() {
    let at = pos2(100.0, 100.0);
    let events = vec![button(PointerButton::Primary, true, at), Event::PointerMoved(at), button(PointerButton::Primary, false, at)];
    let mut mouse = Touch::default();
    assert_eq!(run(&mut mouse, events.clone(), 0.0).0, events, "no touch screen seen: a mouse click as it came");
    let mut off = touched();
    let mut copy = events.clone();
    off.translate(&mut copy, 0.0, TouchPref::Off, HOLD);
    assert_eq!(copy, events, "touch mode turned off");
}

#[test]
fn a_tap_is_one_click_where_the_finger_went_down() {
    let mut t = touched();
    let at = pos2(200.0, 150.0);
    let (first, wake) = run(&mut t, down(1, at), 0.0);
    assert!(presses(&first).is_empty(), "the press waits to see what the finger does");
    assert!(wake.is_some(), "a frame is asked for to decide on a long press");
    let (last, _) = run(&mut t, up(1, pos2(203.0, 151.0)), 0.1);
    assert_eq!(presses(&last), vec![(PointerButton::Primary, true), (PointerButton::Primary, false)], "once, though the browser said it twice");
    assert!(last.iter().any(|e| matches!(e, Event::Touch { .. })), "the touches still reach egui");
}

#[test]
fn a_finger_that_moves_drags_from_where_it_began() {
    let mut t = touched();
    let from = pos2(50.0, 50.0);
    run(&mut t, down(1, from), 0.0);
    let (near, _) = run(&mut t, vec![Event::PointerMoved(pos2(53.0, 52.0))], 0.05);
    assert!(presses(&near).is_empty(), "a small wobble is still a tap");
    let (moved, _) = run(&mut t, vec![Event::PointerMoved(pos2(120.0, 90.0))], 0.1);
    let press_at = moved.iter().find_map(|e| match e {
        Event::PointerButton { pos, pressed: true, .. } => Some(*pos),
        _ => None,
    });
    assert_eq!(press_at, Some(from), "the drag starts where the finger went down");
    // A long rest later on doesn't turn the drag into a right-click.
    let (later, _) = run(&mut t, Vec::new(), 2.0);
    assert!(presses(&later).is_empty());
    let (lifted, _) = run(&mut t, up(1, pos2(120.0, 90.0)), 2.1);
    assert_eq!(presses(&lifted), vec![(PointerButton::Primary, false)]);
}

#[test]
fn a_long_press_is_a_held_right_click_and_nothing_else() {
    let mut t = touched();
    let at = pos2(300.0, 200.0);
    run(&mut t, down(1, at), 0.0);
    let (early, _) = run(&mut t, Vec::new(), LONG_PRESS_SECS / 2.0);
    assert!(presses(&early).is_empty());
    let (held, wake) = run(&mut t, Vec::new(), LONG_PRESS_SECS + 0.01);
    assert_eq!(presses(&held), vec![(PointerButton::Secondary, true)]);
    let wake = wake.expect("the release is timed");
    assert!(wake >= HOLD, "held long enough to count as held, not as a quick right-click (Enter)");
    let (released, _) = run(&mut t, Vec::new(), LONG_PRESS_SECS + 0.01 + wake + 1e-6);
    assert_eq!(presses(&released), vec![(PointerButton::Secondary, false)]);
    let (lifted, _) = run(&mut t, up(1, at), 3.0);
    assert!(presses(&lifted).is_empty(), "the finger lifting clicks nothing: {lifted:?}");
}

#[test]
fn two_fingers_keep_the_pointer_still() {
    let mut t = touched();
    run(&mut t, down(1, pos2(100.0, 100.0)), 0.0);
    let mut second = down(2, pos2(200.0, 100.0));
    second.push(finger(1, TouchPhase::Move, pos2(110.0, 100.0)));
    second.push(Event::PointerMoved(pos2(110.0, 100.0)));
    let (pinch, _) = run(&mut t, second, 0.1);
    assert!(presses(&pinch).is_empty(), "no click and no drag: {pinch:?}");
    assert!(!pinch.iter().any(|e| matches!(e, Event::PointerMoved(_))));
    assert_eq!(pinch.iter().filter(|e| matches!(e, Event::Touch { .. })).count(), 2, "egui still sees both fingers");
    // Resting fingers are not a long press.
    let (rest, _) = run(&mut t, Vec::new(), 2.0);
    assert!(presses(&rest).is_empty());
    let mut lift = up(2, pos2(200.0, 100.0));
    lift.extend(up(1, pos2(110.0, 100.0)));
    let (lifted, _) = run(&mut t, lift, 2.1);
    assert!(presses(&lifted).is_empty());
    // The next tap clicks again.
    run(&mut t, down(3, pos2(10.0, 10.0)), 3.0);
    let (tap, _) = run(&mut t, up(3, pos2(10.0, 10.0)), 3.1);
    assert_eq!(presses(&tap).len(), 2);
}

#[test]
fn a_drag_the_second_finger_joins_is_let_go() {
    let mut t = touched();
    run(&mut t, down(1, pos2(100.0, 100.0)), 0.0);
    run(&mut t, vec![Event::PointerMoved(pos2(150.0, 100.0))], 0.1);
    let (joined, _) = run(&mut t, down(2, pos2(300.0, 100.0)), 0.2);
    assert_eq!(presses(&joined), vec![(PointerButton::Primary, false)], "egui doesn't keep a button down for good");
}

#[test]
fn a_mouse_button_held_still_is_a_press_not_a_right_click() {
    let mut t = touched();
    let at = pos2(40.0, 40.0);
    run(&mut t, vec![button(PointerButton::Primary, true, at)], 0.0);
    let (held, _) = run(&mut t, Vec::new(), LONG_PRESS_SECS + 0.01);
    assert_eq!(presses(&held), vec![(PointerButton::Primary, true)]);
    let (released, _) = run(&mut t, vec![button(PointerButton::Primary, false, at)], 1.0);
    assert_eq!(presses(&released), vec![(PointerButton::Primary, false)]);
    // The right button passes as it is.
    let right = vec![button(PointerButton::Secondary, true, at), button(PointerButton::Secondary, false, at)];
    assert_eq!(presses(&run(&mut t, right, 2.0).0).len(), 2);
}

#[test]
fn the_first_touch_turns_touch_mode_on_and_its_press_still_ends() {
    let mut t = Touch::default();
    let at = pos2(60.0, 60.0);
    // The browser's pointer press arrives a frame before the touch that says it was a finger.
    let (first, _) = run(&mut t, vec![button(PointerButton::Primary, true, at)], 0.0);
    assert_eq!(presses(&first), vec![(PointerButton::Primary, true)]);
    run(&mut t, vec![button(PointerButton::Primary, true, at), finger(1, TouchPhase::Start, at)], 0.01);
    assert!(t.active(TouchPref::Auto));
    let (lifted, _) = run(&mut t, up(1, at), 0.1);
    assert_eq!(presses(&lifted), vec![(PointerButton::Primary, false)], "the press egui saw is released");
}

/// Two fingers moving together over the drawing pan it, through the app's own input hook.
#[test]
fn two_fingers_pan_the_drawing() {
    let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
    app.ui.touch = TouchPref::On;
    let ctx = egui::Context::default();
    crate::framework::install_headless(&ctx);
    let screen = egui::Rect::from_min_size(Pos2::ZERO, egui::vec2(1400.0, 900.0));
    let frame = |app: &mut CadApp, events: Vec<Event>, time: f64| {
        let mut raw = egui::RawInput { screen_rect: Some(screen), events, time: Some(time), ..Default::default() };
        app.raw_input_hook(&ctx, &mut raw);
        let mut out = ctx.run_ui(raw, |ui| {
            app.logic(ui.ctx());
            app.ui(ui);
        });
        out.textures_delta.clear();
    };
    frame(&mut app, Vec::new(), 0.0);
    let canvas = app.canvas.rect.expect("the drawing is shown");
    let (a, b) = (canvas.center() - egui::vec2(60.0, 0.0), canvas.center() + egui::vec2(60.0, 0.0));
    let before = app.session.state().unwrap().view();
    let mut start = down(1, a);
    start.extend(down(2, b));
    frame(&mut app, start, 0.1);
    for step in 1..=3 {
        let d = egui::vec2(30.0 * step as f32, 0.0);
        frame(&mut app, vec![finger(1, TouchPhase::Move, a + d), finger(2, TouchPhase::Move, b + d)], 0.1 + 0.05 * f64::from(step));
    }
    let after = app.session.state().unwrap().view();
    assert!(after.center.x < before.center.x, "the drawing follows the fingers to the right: {:?} → {:?}", before.center, after.center);
    assert!((after.height - before.height).abs() < before.height * 1e-3, "fingers kept apart don't zoom");
    assert!(app.session.selection().is_empty());
}

/// The first time touch mode is on the Ribbon, Tool Sets and palettes close for the tool column;
/// what the user opens again afterwards stays open, also after a restart.
#[test]
fn the_compact_layout_is_set_up_once() {
    let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
    app.ui.show_ribbon = true;
    compact_layout(&mut app);
    assert!(app.ui.show_ribbon && app.ui.show_toolsets, "no touch screen: the layout is left alone");
    app.touch.seen = true;
    compact_layout(&mut app);
    assert!(!app.ui.show_ribbon && !app.ui.show_toolsets && !app.ui.show_palettes);
    app.ui.show_ribbon = true;
    compact_layout(&mut app);
    assert!(app.ui.show_ribbon, "reopened by the user");
    let mut restarted = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
    restarted.load_prefs(&app.prefs_json());
    restarted.touch.seen = true;
    restarted.ui.show_ribbon = true;
    compact_layout(&mut restarted);
    assert!(restarted.ui.show_ribbon, "kept after a restart");
}

/// In touch mode the tool column shows each of its tools by name, and none of them is missing
/// from the command registry.
#[test]
fn the_tool_column_offers_its_tools() {
    for (_, id, _) in TOOLS.iter().flat_map(|g| g.iter()) {
        assert!(id.starts_with("ui.") || cadcraft_engine::find_command(id).is_some(), "{id} is not a command");
    }
    let mut app = CadApp::new(cadcraft_engine::Session::new(), crate::Services::default());
    app.touch.seen = true;
    let mut harness = egui_kittest::Harness::builder().with_size(egui::vec2(1180.0, 820.0)).build_ui_state(|ui, app: &mut CadApp| app.ui(ui), app);
    harness.run();
    use egui_kittest::kittest::Queryable as _;
    for label in ["Line", "Trim", "Zoom Extents"] {
        assert!(harness.query_all_by_label(label).next().is_some(), "{label} is in the tool column");
    }
    assert!(!harness.state().ui.show_ribbon);
}

/// A phone is laid out as one held either way; a tablet keeps the tablet layout.
#[test]
fn a_phone_is_told_from_a_tablet() {
    let phone = egui::vec2(330.0, 700.0);
    let tablet = egui::vec2(667.0, 950.0);
    assert!(phone_size(phone) && phone_size(egui::vec2(phone.y, phone.x)));
    assert!(!phone_size(tablet) && !phone_size(egui::vec2(tablet.y, tablet.x)));
}
