//! Touch screens (iPad, Android tablets, touch laptops): finger input that stands in for the
//! mouse and keyboard a CAD program expects.
//!
//! - **Two fingers** pan and pinch-zoom the drawing together ([`crate::canvas`] reads
//!   [`egui::InputState::multi_touch`]). While two fingers are down the pointer stays still, so
//!   the gesture neither picks objects nor drags a selection window.
//! - **A long press** (a finger resting for [`LONG_PRESS_SECS`]) is a right-click held long
//!   enough to open the shortcut menu, or the command menu while a command runs.
//! - **The touch bar** ([`bar`]): Enter, Esc, Undo and Object Snap as large buttons over the
//!   drawing, for the keys a tablet doesn't have.
//! - **A larger interface**: the Options interface scale times [`SCALE`], so controls are big
//!   enough for a finger.
//! - **A compact layout** ([`compact_layout`], [`tool_strip`]): the first time touch mode turns
//!   on, the Ribbon, Tool Sets and palettes close, and one column of the common tools
//!   ([`TOOLS`]) stands at the left of the drawing instead, so a tablet's screen is the drawing's
//!   and each frame has less to draw. Window ▸ Ribbon, Tool Sets and the palettes open them
//!   again, and that choice is kept.
//!
//! - **A phone layout** ([`phone`]): when the window's shorter side is under [`PHONE`] points,
//!   the tool column lies along the bottom of the window in portrait (a phone's width is the
//!   drawing's), the ViewCube is left out (two fingers pan and zoom), the menu bar scrolls
//!   sideways and the touch bar's buttons narrow to fit.
//!
//! [`TouchPref::Auto`], the default, turns touch mode on once the screen reports a touch (or the
//! host knows the main pointer is a finger, as a browser does through `(pointer: coarse)`);
//! View ▸ Accessibility ▸ Touch Mode turns it on or off for good.
//!
//! A finger press reaches egui as a press of the primary button. To tell a tap from a drag or a
//! long press, [`Touch::translate`] holds that press back: a release before
//! [`LONG_PRESS_SECS`] passes the press and release on together (a click), moving more than
//! [`SLOP`] passes the press on where it began (a drag), and resting turns it into the right
//! button. A mouse used while touch mode is on is held back the same way, but a mouse button
//! held still is passed on as a press, not a right-click, as no finger is down.

use egui::{Event, Modifiers, PointerButton, Pos2};
use serde::{Deserialize, Serialize};

use crate::CadApp;

/// Whether the interface is in touch mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TouchPref {
    /// The default: on once a touch screen is seen.
    #[default]
    Auto,
    On,
    Off,
}

impl TouchPref {
    pub const ALL: [TouchPref; 3] = [TouchPref::Auto, TouchPref::On, TouchPref::Off];

    pub fn as_str(self) -> &'static str {
        match self {
            TouchPref::Auto => "auto",
            TouchPref::On => "on",
            TouchPref::Off => "off",
        }
    }

    pub fn parse(s: &str) -> Option<TouchPref> {
        TouchPref::ALL.into_iter().find(|p| p.as_str().eq_ignore_ascii_case(s.trim()))
    }

    /// Whether touch mode is on, given whether a touch screen has been seen.
    pub fn resolve(self, seen: bool) -> bool {
        match self {
            TouchPref::Auto => seen,
            TouchPref::On => true,
            TouchPref::Off => false,
        }
    }
}

/// How long a finger rests, in seconds, before the press becomes a right-click.
pub const LONG_PRESS_SECS: f64 = 0.5;
/// How far a finger may move, in points, and still tap or long-press.
pub const SLOP: f32 = 10.0;
/// How much larger the interface draws in touch mode than the Options interface scale says.
pub const SCALE: f32 = 1.25;
/// The longest a long press keeps the right button down: egui counts a longer press as no click.
const MAX_SECONDARY_SECS: f64 = 0.7;

/// The primary button as the translation sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
enum Primary {
    /// Up, as egui sees it too.
    #[default]
    Up,
    /// Pressed and held back: a tap, a drag or a long press.
    Pending { pos: Pos2, at: f64, modifiers: Modifiers },
    /// Passed on: egui sees the button down at `pos`, the pointer's last place.
    Down { pos: Pos2 },
    /// A long press: egui sees the right button down until `release_at`. `lifted`: the finger
    /// already left the screen.
    Secondary { pos: Pos2, release_at: f64, lifted: bool },
    /// After a long press, until the finger lifts: its moves and release go nowhere.
    Swallow,
}

/// What [`Touch::translate`] keeps between frames.
#[derive(Clone, Debug, Default)]
pub struct Touch {
    /// Whether a touch screen has been seen (a touch event, or the host's word).
    pub seen: bool,
    /// The fingers on the screen: (device, touch id).
    fingers: Vec<(u64, u64)>,
    primary: Primary,
    /// Two or more fingers went down; the pointer stays still until every finger has lifted.
    gesture: bool,
}

fn press(pos: Pos2, button: PointerButton, pressed: bool, modifiers: Modifiers) -> Event {
    Event::PointerButton { pos, button, pressed, modifiers }
}

impl Touch {
    /// Whether touch mode is on for `pref`.
    pub fn active(&self, pref: TouchPref) -> bool {
        pref.resolve(self.seen)
    }

    /// Rewrites one frame's input events as described in the module docs. `now` is the frame's
    /// time in seconds, `hold` how long the right button must be held to count as held (Options
    /// ▸ Right-Click Customization). Returns how many seconds from now the next frame is needed
    /// for a press that is still being decided.
    pub fn translate(&mut self, events: &mut Vec<Event>, now: f64, pref: TouchPref, hold: f64) -> Option<f64> {
        let mut out = Vec::with_capacity(events.len() + 2);
        for event in events.drain(..) {
            if let Event::Touch { device_id, id, phase, .. } = &event {
                self.seen = true;
                let finger = (device_id.0, id.0);
                match phase {
                    egui::TouchPhase::Start => {
                        if !self.fingers.contains(&finger) {
                            self.fingers.push(finger);
                        }
                    }
                    egui::TouchPhase::Move => {}
                    egui::TouchPhase::End | egui::TouchPhase::Cancel => self.fingers.retain(|f| *f != finger),
                }
                if self.fingers.len() >= 2 && !self.gesture && self.active(pref) {
                    self.start_gesture(&mut out);
                } else if self.fingers.is_empty() && self.gesture {
                    self.gesture = false;
                }
                out.push(event);
                continue;
            }
            if !self.active(pref) {
                self.follow(&event);
                out.push(event);
                continue;
            }
            match event {
                Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers } => {
                    if self.gesture {
                        // The gesture's fingers press and lift; the pointer stays still.
                        continue;
                    }
                    self.primary_button(&mut out, pos, pressed, modifiers);
                }
                Event::PointerMoved(pos) => {
                    if self.gesture {
                        continue;
                    }
                    match self.primary {
                        Primary::Pending { pos: from, modifiers, .. } if pos.distance(from) > SLOP => {
                            out.push(press(from, PointerButton::Primary, true, modifiers));
                            out.push(event);
                            self.primary = Primary::Down { pos };
                        }
                        Primary::Secondary { .. } | Primary::Swallow => {}
                        Primary::Down { .. } => {
                            out.push(event);
                            self.primary = Primary::Down { pos };
                        }
                        _ => out.push(event),
                    }
                }
                other => out.push(other),
            }
        }
        let wake = if self.active(pref) && !self.gesture { self.timers(&mut out, now, hold) } else { None };
        *events = out;
        wake
    }

    /// Outside touch mode: keep track of what egui sees, so a press that began there ends
    /// normally in touch mode.
    fn follow(&mut self, event: &Event) {
        match event {
            Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. } => self.primary = Primary::Down { pos: *pos },
            Event::PointerButton { button: PointerButton::Primary, pressed: false, .. } => self.primary = Primary::Up,
            Event::PointerMoved(pos) if matches!(self.primary, Primary::Down { .. }) => self.primary = Primary::Down { pos: *pos },
            _ => {}
        }
    }

    fn primary_button(&mut self, out: &mut Vec<Event>, pos: Pos2, pressed: bool, modifiers: Modifiers) {
        // A browser reports a finger twice, as a pointer and as a touch: the second press or
        // release of the pair goes nowhere.
        if pressed {
            if self.primary == Primary::Up {
                self.primary = Primary::Pending { pos, at: f64::NAN, modifiers };
                // The pointer is there, only not pressed yet: hover shows, and egui's two-finger
                // gesture, which starts from the pointer's place, can begin.
                out.push(Event::PointerMoved(pos));
            }
            return;
        }
        match self.primary {
            Primary::Pending { pos: from, modifiers: held, .. } => {
                // A tap: the press and release together, a click where the finger went down.
                out.push(Event::PointerMoved(from));
                out.push(press(from, PointerButton::Primary, true, held));
                out.push(press(from, PointerButton::Primary, false, modifiers));
                self.primary = Primary::Up;
            }
            Primary::Down { .. } => {
                out.push(press(pos, PointerButton::Primary, false, modifiers));
                self.primary = Primary::Up;
            }
            Primary::Secondary { pos, release_at, .. } => self.primary = Primary::Secondary { pos, release_at, lifted: true },
            Primary::Swallow | Primary::Up => self.primary = Primary::Up,
        }
    }

    /// A second finger: a press still being decided goes nowhere, and one already passed on is
    /// released where it is.
    fn start_gesture(&mut self, out: &mut Vec<Event>) {
        self.gesture = true;
        match self.primary {
            Primary::Down { pos } => out.push(press(pos, PointerButton::Primary, false, Modifiers::NONE)),
            Primary::Secondary { pos, .. } => out.push(press(pos, PointerButton::Secondary, false, Modifiers::NONE)),
            _ => {}
        }
        self.primary = Primary::Up;
    }

    fn timers(&mut self, out: &mut Vec<Event>, now: f64, hold: f64) -> Option<f64> {
        match self.primary {
            Primary::Pending { pos, at, modifiers } => {
                // The press's time is the first frame that sees it.
                let at = if at.is_nan() { now } else { at };
                self.primary = Primary::Pending { pos, at, modifiers };
                let left = at + LONG_PRESS_SECS - now;
                if left > 0.0 {
                    return Some(left);
                }
                if self.fingers.is_empty() {
                    // A mouse button held still: a press after all.
                    out.push(press(pos, PointerButton::Primary, true, modifiers));
                    self.primary = Primary::Down { pos };
                    return None;
                }
                out.push(Event::PointerMoved(pos));
                out.push(press(pos, PointerButton::Secondary, true, modifiers));
                let release_at = now + (hold + 0.05).clamp(0.05, MAX_SECONDARY_SECS);
                self.primary = Primary::Secondary { pos, release_at, lifted: false };
                Some(release_at - now)
            }
            Primary::Secondary { pos, release_at, lifted } => {
                if now < release_at {
                    return Some(release_at - now);
                }
                out.push(press(pos, PointerButton::Secondary, false, Modifiers::NONE));
                self.primary = if lifted || self.fingers.is_empty() { Primary::Up } else { Primary::Swallow };
                None
            }
            _ => None,
        }
    }
}

impl CadApp {
    /// Whether the interface is in touch mode now ([`TouchPref`] resolved against whether a touch
    /// screen has been seen).
    pub fn touch_mode(&self) -> bool {
        self.touch.active(self.ui.touch)
    }

    /// The interface scale the window draws at: the Options value, larger in touch mode.
    pub fn shown_interface_scale(&self) -> f32 {
        let scale = self.options.interface_scale;
        if self.touch_mode() { scale * SCALE } else { scale }
    }

    /// Touch input for this frame, before egui reads it ([`Touch::translate`]).
    pub(crate) fn translate_touch(&mut self, ctx: &egui::Context, raw: &mut egui::RawInput) {
        let now = raw.time.unwrap_or_else(|| ctx.input(|i| i.time));
        let hold = f64::from(self.options.right_click_hold_ms) / 1000.0;
        let was = self.touch_mode();
        if let Some(left) = self.touch.translate(&mut raw.events, now, self.ui.touch, hold) {
            ctx.request_repaint_after(std::time::Duration::from_secs_f64(left.clamp(0.0, 1.0)));
        }
        if self.touch_mode() != was {
            // The larger interface and the touch bar show from the next frame.
            ctx.request_repaint();
        }
    }
}

/// The shorter side, in points, below which a touch screen is laid out as a phone's ([`phone`]).
/// A phone held either way is under it (about 330 points at the touch scale); a tablet is over.
pub const PHONE: f32 = 500.0;

/// Whether a window of `size` points is a phone's ([`PHONE`]).
pub fn phone_size(size: egui::Vec2) -> bool {
    size.x.min(size.y) < PHONE
}

/// Whether the window is laid out as a phone's: touch mode on a small screen ([`PHONE`]).
pub fn phone(app: &CadApp, ctx: &egui::Context) -> bool {
    app.touch_mode() && phone_size(ctx.content_rect().size())
}

/// Whether the tool column lies along the bottom: a phone held upright, where width is short.
fn tools_at_bottom(app: &CadApp, ctx: &egui::Context) -> bool {
    let size = ctx.content_rect().size();
    phone(app, ctx) && size.x < size.y
}

/// The tool column of the compact layout, in groups: files, drawing, editing, then measuring and
/// viewing. (icon, command, label)
pub const TOOLS: &[&[(crate::icons::Icon, &str, &str)]] = {
    use crate::icons::Icon;
    &[
        &[(Icon::Open, "open", "Open"), (Icon::Save, "qsave", "Save"), (Icon::ExportPdf, "exportpdf", "Export to PDF...")],
        &[
            (Icon::Line, "line", "Line"),
            (Icon::Polyline, "pline", "Polyline"),
            (Icon::Circle, "circle", "Circle"),
            (Icon::Arc, "arc", "Arc"),
            (Icon::Rectangle, "rectang", "Rectangle"),
            (Icon::Text, "text", "Single Line Text"),
        ],
        &[
            (Icon::Move, "move", "Move"),
            (Icon::Copy, "copy", "Copy"),
            (Icon::Rotate, "rotate", "Rotate"),
            (Icon::Mirror, "mirror", "Mirror"),
            (Icon::Offset, "offset", "Offset"),
            (Icon::Trim, "trim", "Trim"),
            (Icon::Erase, "erase", "Erase"),
        ],
        &[
            (Icon::Distance, "dist", "Distance"),
            (Icon::ZoomExtents, "zoom.extents", "Zoom Extents"),
            (Icon::Layers, "ui.panel.layers", "Layers Palette"),
        ],
    ]
};

/// The first time touch mode is on: close the Ribbon, Tool Sets and palettes for the tool column
/// ([`TOOLS`]). Once only, so what the user opens again stays open.
pub fn compact_layout(app: &mut CadApp) {
    if app.ui.touch_layout_applied || !app.touch_mode() {
        return;
    }
    app.ui.touch_layout_applied = true;
    app.ui.show_ribbon = false;
    app.ui.show_toolsets = false;
    app.ui.show_palettes = false;
}

/// The compact layout's column of common tools at the left of the window, in touch mode while
/// Tool Sets is closed; on a phone held upright, a row along the bottom that scrolls sideways.
pub fn tool_strip(app: &mut CadApp, ui: &mut egui::Ui) {
    const BUTTON: f32 = 40.0;
    let t = crate::theme::Tokens::get();
    let frame = egui::Frame::NONE.fill(t.chrome).inner_margin(6.0);
    let mut chosen = None;
    let mut tools = |ui: &mut egui::Ui| {
        for (i, group) in TOOLS.iter().enumerate() {
            if i > 0 {
                ui.separator();
            }
            for &(icon, id, label) in *group {
                if crate::icons::button(ui, icon, BUTTON, label, false).clicked() {
                    chosen = Some(id);
                }
            }
        }
    };
    let hidden = egui::scroll_area::ScrollBarVisibility::AlwaysHidden;
    if tools_at_bottom(app, ui.ctx()) {
        egui::Panel::bottom("cc_touch_tools_row").exact_size(BUTTON + 12.0).resizable(false).frame(frame).show(ui, |ui| {
            egui::ScrollArea::horizontal().auto_shrink([false, false]).scroll_bar_visibility(hidden).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    tools(ui);
                });
            });
        });
    } else {
        egui::Panel::left("cc_touch_tools").exact_size(BUTTON + 12.0).resizable(false).frame(frame).show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink([false, false]).scroll_bar_visibility(hidden).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 4.0;
                tools(ui);
            });
        });
    }
    if let Some(id) = chosen {
        app.start(id);
    }
}

/// The touch bar: Enter, Esc, Undo and Object Snap as large buttons along the bottom of the
/// drawing `rect`, shown in touch mode only. On a narrow drawing (a phone) the buttons narrow so
/// the four still fit.
pub fn bar(app: &mut CadApp, ui: &mut egui::Ui, rect: egui::Rect) {
    if !app.touch_mode() {
        return;
    }
    let t = crate::theme::Tokens::get();
    let snap_on = {
        use cadcraft_engine::snap::mode;
        let s = &app.session.settings;
        s.osmode & mode::OFF == 0 && s.osmode != 0
    };
    let gap = 6.0;
    let count = 4.0;
    let fit = (rect.width() - 16.0 - 12.0 - (count - 1.0) * gap) / count;
    let size = egui::vec2(fit.clamp(44.0, 64.0), 44.0);
    let width = count * size.x + (count - 1.0) * gap + 12.0;
    let height = size.y + 12.0;
    let at = egui::pos2(rect.center().x - width / 2.0, rect.bottom() - height - 40.0);
    let bar_rect = egui::Rect::from_min_size(at, egui::vec2(width, height));
    if !rect.contains_rect(bar_rect) {
        return;
    }
    let mut chosen = None;
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(bar_rect).layout(egui::Layout::left_to_right(egui::Align::Center)));
    egui::Frame::new().fill(t.panel.gamma_multiply(0.92)).stroke(egui::Stroke::new(1.0, t.border)).corner_radius(10.0).inner_margin(6.0).show(
        &mut child,
        |ui| {
            ui.spacing_mut().item_spacing.x = gap;
            let buttons: [(&str, &str, Option<bool>); 4] = [
                ("enter", crate::tl!("Enter"), None),
                ("esc", crate::tl!("Esc"), None),
                ("undo", crate::tl!("Undo"), None),
                ("osnap", crate::tl!("Object Snap"), Some(snap_on)),
            ];
            for (id, label, on) in buttons {
                let text = egui::RichText::new(label).color(t.text);
                let mut button = egui::Button::new(text).min_size(size).fill(t.control);
                if let Some(on) = on {
                    button = button.selected(on);
                }
                let resp = ui.add(button);
                if resp.clicked() {
                    chosen = Some(id);
                }
            }
        },
    );
    match chosen {
        Some("enter") => crate::cmdline::submit(app),
        Some("esc") => crate::cmdline::escape(app),
        Some("undo") => crate::menus::activate(app, "u"),
        // As the status bar's toggle: it doesn't cancel the running command.
        Some("osnap") => crate::menus::run_transparent(app, "osnap"),
        _ => {}
    }
}

#[cfg(test)]
mod tests;
