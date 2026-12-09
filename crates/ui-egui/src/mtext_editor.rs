//! The in-place MTEXT editor: while MTEXT asks for its text, a text box opens on the canvas at
//! the text's insertion point and width, with the letters at the text's own height on screen
//! (they grow and shrink with the zoom, as the finished text will) and a ruler on top for the
//! paragraph's indents and tab stops. The formatting tools (font, height, bold, italic,
//! underline, overline, colour, alignment, lists, tabs, symbols) and Close / Cancel sit apart, on
//! a Text Editor tab of the ribbon ([`ribbon_tools`]), or just above the box when no ribbon is
//! shown. A click on the drawing outside the box keeps the text, as Ctrl+Enter and Close do; Esc
//! cancels.
//!
//! The letters are egui text, and egui keeps every glyph it draws, per size, in one font atlas
//! that it throws away and rebuilds whenever it gets 80% full. Letters as big as a close zoom
//! makes them, in a new size for every zoom step, filled it in a few frames and then rebuilt it
//! every frame, which froze the app (#46). So the size follows the zoom in steps
//! ([`font_size`]: quarter octaves, at most [`MAX_PX`]): a zoom back and forth reuses the
//! glyphs it already made, and the biggest ones stay a small part of the atlas. The text and its formats live in the engine's
//! [`cadcraft_engine::mtext_edit::Formatted`]; this file only draws and forwards edits. TEXTEDIT
//! (and so a double-click) on an existing MTEXT opens it here with its contents (#842).

use std::sync::Arc;

use cadcraft_engine::mtext_edit::{CharFmt, Flag, Formatted, ListStyle, MTextColor, ParaAlign, TabKind};
use egui::text::{CCursor, CCursorRange, LayoutJob};
use egui::{Align2, Color32, FontId, Rect, RichText, Sense, Shape, Stroke, TextFormat, pos2, vec2};

use crate::CadApp;
use crate::theme::Tokens;

/// Smallest and largest font size of the text in the box, in points. In between the letters
/// follow the text's own size on screen (in [`STEPS`] steps per octave). Below the smallest a text
/// would be unreadable to edit; above the largest its glyphs take too much of egui's font atlas.
const MIN_PX: f32 = 10.0;
/// The smallest size of a text's own letters in the box, in points: a text drawn smaller than this
/// on screen (a small height or a far zoom) is edited at this size, so it stays easy to read. The
/// drawing keeps the text's real height.
const READABLE_PX: f32 = 16.0;
const MAX_PX: f32 = 96.0;
/// Font sizes per doubling: the letters are within 9% of the text's size on screen.
const STEPS: f32 = 4.0;
/// Capital letters' height in the editor's face, in ems: a drawing text's height is the height of
/// its capitals, so a font of `height / CAP_EM` points shows capitals `height` points tall.
const CAP_EM: f32 = 0.7;
/// Height of the ruler above the text, in points.
const RULER_H: f32 = 16.0;
/// Space between the box's edge and the text, in points.
const MARGIN: f32 = 2.0;
/// Families the font list offers besides the one set in the text.
const FAMILIES: [&str; 6] = ["Arial", "Times New Roman", "Courier New", "Verdana", "Georgia", "Calibri"];
/// The standard colours (ACI 1..=7) of the colour menu.
const SWATCHES: [u16; 7] = [1, 2, 3, 4, 5, 6, 7];
/// Ruler snap, in text heights.
const SNAP: f64 = 0.25;

/// Keep the actual diameter character in editable text even without optional fonts.
/// This original circle-and-slash rasterizer is a last fallback, after installed fonts.
pub(crate) fn install_diameter_glyph(ctx: &egui::Context) {
    ctx.add_glyph_rasterizer(egui::GlyphRasterizer::new("cadcraft::diameter", |request| {
        if request.cluster != "⌀" || !request.font_size_px.is_finite() || !(1.0..=1024.0).contains(&request.font_size_px) {
            return None;
        }
        let size = request.font_size_px;
        let side = (size * 0.8).ceil() as usize + 2;
        let center = vec2(1.0 + size * 0.4, 1.0 + size * 0.4);
        let radius = size * 0.3;
        let half_stroke = (size * 0.05).max(1.0) * 0.5;
        let start = center + vec2(-radius, radius);
        let segment = vec2(2.0 * radius, -2.0 * radius);
        let mut pixels = Vec::with_capacity(side * side);
        for y in 0..side {
            for x in 0..side {
                let point = vec2(x as f32 + 0.5, y as f32 + 0.5);
                let ring_distance = ((point - center).length() - radius).abs();
                let along = ((point - start).dot(segment) / segment.length_sq()).clamp(0.0, 1.0);
                let slash_distance = (point - (start + segment * along)).length();
                let alpha = ((half_stroke + 0.5 - ring_distance.min(slash_distance)).clamp(0.0, 1.0) * 255.0).round() as u8;
                pixels.push(Color32::from_white_alpha(alpha));
            }
        }
        Some(egui::RasterizedGlyph {
            bitmap: egui::GlyphBitmap {
                image: egui::ColorImage::new([side, side], pixels),
                offset_px: vec2(0.0, -size * 0.8 - 1.0),
                is_color: false,
            },
            advance_px: size * 0.85 + 2.0,
        })
    }));
}

#[derive(Clone)]
struct State {
    fmt: Formatted,
    /// Format of the next typed character when nothing is selected.
    typing: CharFmt,
    /// Caret the `typing` format was set for.
    typing_at: usize,
    /// Size of the laid-out text (last frame): places a middle or bottom justified text and sizes
    /// a box with no set width.
    size: egui::Vec2,
    /// Height of the toolbar above the box when the ribbon doesn't hold the tools (last frame).
    strip: f32,
    /// Close or Cancel pressed on the ribbon's Text Editor tab, for the editor to act on.
    pending: Option<Done>,
    /// The pass in which the ribbon last drew the tools: in that pass the box shows none.
    hosted: u64,
    /// The text's justification (1-9): lines with no alignment of their own follow its column.
    attach: u8,
    /// Selection (characters) of the last frame, for toolbar actions of this one.
    sel: (usize, usize),
    /// A caret position to set on the text box in the next frame (after a toolbar insertion).
    caret: Option<usize>,
    /// The text box has had keyboard focus: it takes it once when the editor opens, so typing
    /// goes into the text, not to the command line.
    focused: bool,
    /// The MTEXT the state was made for (its insertion point and contents when it opened): a
    /// state kept for another one is not reused, so one MTEXT's text never goes to the next.
    target: Option<(cadcraft_engine::geom::Vec3, String)>,
}

fn state_id() -> egui::Id {
    egui::Id::unique("mtext_editor_state")
}

fn edit_id() -> egui::Id {
    egui::Id::unique("mtext_editor_text")
}

/// The ACI index or true colour as a screen colour.
fn color32(c: MTextColor) -> Color32 {
    let rgb = match c {
        MTextColor::Aci(v) => cadcraft_color::aci_rgb(u8::try_from(v).unwrap_or(7)),
        MTextColor::Rgb(v) => cadcraft_color::Rgb((v >> 16) as u8, (v >> 8) as u8, v as u8),
    };
    Color32::from_rgb(rgb.0, rgb.1, rgb.2)
}

/// Show the editor while MTEXT, or TEXTEDIT on an MTEXT, collects its text; clears its state
/// when neither is running.
pub fn show(app: &mut CadApp, ctx: &egui::Context) {
    let mtext = app.session.editing_mtext();
    let asking = app.session.current_prompt().is_some_and(|p| p.accept.text && !p.accept.point);
    let (Some(mt), true) = (mtext, asking) else {
        ctx.data_mut(|d| d.remove::<State>(state_id()));
        return;
    };
    let t = Tokens::get();
    let (rect, scale) = app.canvas.xf.map_or((ctx.content_rect(), 20.0), |x| (x.rect, x.scale.max(1e-6)));
    let target = (mt.insert, mt.contents.clone());
    let kept = ctx.data_mut(|d| d.get_temp::<State>(state_id())).filter(|st| st.target.as_ref() == Some(&target));
    let mut st = kept.unwrap_or_else(|| {
        // An existing MTEXT (TEXTEDIT) starts with its contents and their formats.
        let mut fmt = if mt.contents.is_empty() { Formatted::default() } else { Formatted::from_contents_with_height(&mt.contents, Some(mt.height)) };
        if let Some(f) = app.session.doc().ok().and_then(|d| d.text_style(&mt.style).map(|s| s.font.clone())) {
            // A family name, not a font file (`txt.shx`, `arial.ttf`).
            if !f.is_empty() && !f.contains('.') {
                fmt.base_font = f;
            }
        }
        // An existing text opens with the caret at its end.
        let caret = (!fmt.is_empty()).then(|| fmt.len());
        State {
            fmt,
            typing: CharFmt::default(),
            typing_at: 0,
            size: egui::Vec2::ZERO,
            strip: 0.0,
            pending: None,
            hosted: u64::MAX,
            attach: 1,
            sel: (0, 0),
            caret,
            focused: false,
            target: Some(target.clone()),
        }
    });
    // A click outside counts from the frame after the box opened (not the click that opened it).
    let armed = st.focused;
    st.attach = mt.attach;
    let base_h = if mt.height > 0.0 && mt.height.is_finite() { mt.height } else { 0.2 };
    // A text too small on screen to read is edited enlarged: the box, its wrapping width and the
    // ruler grow with the letters, so lines break where they do in the drawing.
    let scale = scale.max(f64::from(READABLE_PX * CAP_EM) / base_h);
    let font_px = font_size(base_h, scale);
    // Points per text height, for the ruler: the capitals' height on screen.
    let px = font_px * CAP_EM;
    // A set width is the text's own; with none the box follows the typed text, as wide as the
    // longest line.
    let fixed = mt.width > 0.0 && mt.width.is_finite();
    let width = if fixed {
        ((mt.width * scale) as f32).clamp(2.0 * px, 8000.0)
    } else {
        (st.size.x + font_px).max(4.0 * font_px).clamp(40.0, 8000.0)
    };
    // The text's top-left corner on screen, from its insertion point and justification (rotation
    // is ignored while editing). A middle or bottom justified text grows upward from it.
    let code = usize::from(mt.attach.clamp(1, 9) - 1);
    let (col, row) = ((code % 3) as f32, (code / 3) as f32);
    let anchor = app.canvas.xf.map_or(rect.center(), |x| x.to_screen(mt.insert.xy()));
    let text_h = st.size.y.max(font_px);
    let left = anchor.x - col * width / 2.0 - MARGIN;
    let top = anchor.y - row * text_h / 2.0 - MARGIN - RULER_H;
    // Kept on screen far enough to see and type in; inside it the box is where the text is.
    let keep = 60.0_f32.min(width);
    let left = left.clamp(rect.left() - width + keep, (rect.right() - keep).max(rect.left()));
    let top = top.clamp(rect.top(), (rect.bottom() - RULER_H - text_h.min(80.0)).max(rect.top()));
    let (bg, ink) = drawing_colors(app, &t);

    let mut done = st.pending.take().unwrap_or(Done::No);
    // With no ribbon (closed, or the compact touch layout) the tools sit just above the box, or
    // under it when the box is at the top of the drawing area.
    let ribbon = st.hosted == ctx.cumulative_pass_nr();
    let mut tools_rect = Rect::NOTHING;
    if !ribbon {
        let above = top - st.strip - 2.0;
        let y = if above >= rect.top() { above } else { top + RULER_H + text_h + 2.0 * MARGIN + 4.0 };
        let strip = egui::Area::new(egui::Id::unique("mtext_editor_strip")).order(egui::Order::Foreground).fade_in(false).fixed_pos(pos2(left.max(rect.left()), y)).show(ctx, |ui| {
            egui::Frame::NONE.fill(t.panel).stroke(Stroke::new(1.0, t.border)).inner_margin(egui::Margin::symmetric(4, 3)).show(ui, |ui| {
                ui.set_max_width((rect.right() - left.max(rect.left()) - 12.0).clamp(200.0, 760.0));
                close_buttons(ui, &mut done, &t);
                toolbar(ui, &mut st, base_h);
            });
        });
        tools_rect = strip.response.rect;
        st.strip = tools_rect.height();
    }
    let boxed = egui::Area::new(egui::Id::unique("mtext_editor_area")).order(egui::Order::Foreground).fade_in(false).constrain(false).fixed_pos(pos2(left, top)).show(ctx, |ui| {
        // Only the part over the drawing area shows, as with the drawn text it stands for.
        ui.set_clip_rect(rect);
        egui::Frame::NONE.fill(bg).stroke(Stroke::new(1.0, t.accent)).show(ui, |ui| {
            ui.set_width(width + 2.0 * MARGIN);
            ruler(ui, &mut st, px, width + 2.0 * MARGIN, base_h);
            text_box(ui, &mut st, base_h, font_px, width, fixed, (bg, ink));
        });
    });
    // The press is read first and the layer looked up after: `layer_id_at` takes the context's
    // lock, which `ctx.input` already holds, so calling it inside froze the app (#57).
    let pressed_at = ctx.input(|i| i.pointer.interact_pos().filter(|_| i.pointer.primary_pressed()));
    let outside = pressed_at.is_some_and(|p| {
        rect.contains(p)
            && !boxed.response.rect.contains(p)
            && !tools_rect.contains(p)
            && ctx.layer_id_at(p).is_none_or(|l| l.order == egui::Order::Background)
    });
    if crate::framework::escape_pressed(ctx) {
        done = Done::Cancel;
    } else if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Enter)) || (armed && outside && !egui::Popup::is_any_open(ctx)) {
        done = Done::Ok;
    }
    match done {
        Done::No => {
            ctx.data_mut(|d| d.insert_temp(state_id(), st));
        }
        Done::Ok => {
            ctx.data_mut(|d| d.remove::<State>(state_id()));
            // The editor holds the whole contents: one input, then Enter ends MTEXT's text entry.
            // Emptied while editing an existing MTEXT: it keeps its text (Enter), as TEXTEDIT
            // keeps it for an empty answer, and for one left unchanged (no undo step).
            let textedit = app.session.running.as_ref().is_some_and(|r| r.id == "textedit");
            let contents = st.fmt.to_contents();
            let unchanged = textedit && Formatted::leaves_unchanged(&mt.contents, Some(mt.height), &contents);
            if !st.fmt.is_empty() && !unchanged {
                let _ = app.session.input(cadcraft_engine::Input::Text(contents));
            } else if textedit {
                let _ = app.session.input(cadcraft_engine::Input::Enter);
            }
            if app.session.running.as_ref().is_some_and(|r| r.id == "mtext") {
                let _ = app.session.input(cadcraft_engine::Input::Enter);
            }
        }
        Done::Cancel => {
            ctx.data_mut(|d| d.remove::<State>(state_id()));
            app.session.cancel();
        }
    }
}

/// The editor's font size for a text `height` drawing units tall at `scale` points per unit: its
/// capitals are as tall on screen as the drawn text's.
pub(crate) fn font_size(height: f64, scale: f64) -> f32 {
    stepped(((height * scale) as f32 / CAP_EM).max(READABLE_PX))
}

/// `px` on the editor's size steps: the nearest of [`STEPS`] sizes per octave, within
/// [`MIN_PX`]..=[`MAX_PX`]. Every size the editor draws goes through this, so the atlas only ever
/// holds a few sizes of the edited text.
fn stepped(px: f32) -> f32 {
    if !px.is_finite() {
        return MIN_PX;
    }
    let px = px.clamp(MIN_PX, MAX_PX);
    (2.0_f32).powf((px.log2() * STEPS).round() / STEPS).clamp(MIN_PX, MAX_PX)
}

/// The drawing area's background where a text is edited and the ink for it: an in-place box
/// shows the drawing's background (hiding the text being edited) with letters as they will look.
pub(crate) fn drawing_colors(app: &CadApp, t: &Tokens) -> (Color32, Color32) {
    let paper = app.canvas.list.as_ref().is_some_and(|l| l.sheet.is_some());
    let bg = if paper { t.paper } else { t.canvas };
    (bg, ink_on(bg))
}

/// Black or white, whichever reads on `bg`, as colour 7 is drawn (`t.canvas_ink` is a dimmed
/// grey for marks on the drawing area, too faint for the text itself).
fn ink_on(bg: Color32) -> Color32 {
    let light = u32::from(bg.r()) * 299 + u32::from(bg.g()) * 587 + u32::from(bg.b()) * 114 > 128_000;
    if light { Color32::BLACK } else { Color32::WHITE }
}

/// A run's colour as the editor shows it on `bg` (#84): colour 7 takes `ink`, black on paper and
/// white on a dark drawing area, as the drawing shows it; any other colour too close to `bg` to
/// read (white text on white paper) is also shown in `ink`. The drawing keeps the real colour.
fn readable(c: MTextColor, bg: Color32, ink: Color32) -> Color32 {
    if c == MTextColor::Aci(7) {
        return ink;
    }
    let shown = color32(c);
    if contrast(shown, bg) < MIN_CONTRAST { ink } else { shown }
}

/// The least contrast ratio a coloured run keeps against the editor's background.
const MIN_CONTRAST: f32 = 1.5;

/// The WCAG contrast ratio of two colours, 1 (the same) to 21 (black on white).
fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.040_45 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Close (keep the text) and Cancel, with the Ctrl+Enter hint.
fn close_buttons(ui: &mut egui::Ui, done: &mut Done, t: &Tokens) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(crate::tl!("Text Editor")).strong().color(t.accent));
        ui.separator();
        if ui.button(crate::tl!("Close Text Editor")).on_hover_text(crate::tl!("Keep the text and close the editor")).clicked() {
            *done = Done::Ok;
        }
        if ui.button(crate::tl!("Cancel")).clicked() {
            *done = Done::Cancel;
        }
        let finish = if ui.ctx().os().is_mac() { crate::tl!("⌘↩ to finish") } else { crate::tl!("Ctrl+Enter to finish") };
        ui.label(RichText::new(finish).small().color(t.text_dim));
    });
}

/// Whether the in-place MTEXT editor is open: the ribbon then shows its Text Editor tab.
pub fn active(app: &CadApp) -> bool {
    app.session.editing_mtext().is_some() && app.session.current_prompt().is_some_and(|p| p.accept.text && !p.accept.point)
}

/// The ribbon's Text Editor tab: the editor's tools, Close and Cancel, drawn in `ui` (the
/// ribbon's body). Acts on the editor's state of the last frame; the box then shows no tools of
/// its own in this pass.
pub fn ribbon_tools(app: &CadApp, ui: &mut egui::Ui) {
    let Some(mt) = app.session.editing_mtext() else { return };
    let Some(mut st) = ui.ctx().data_mut(|d| d.get_temp::<State>(state_id())) else { return };
    let t = Tokens::get();
    let base_h = if mt.height > 0.0 && mt.height.is_finite() { mt.height } else { 0.2 };
    let mut done = Done::No;
    ui.vertical(|ui| {
        ui.add_space(4.0);
        close_buttons(ui, &mut done, &t);
        toolbar(ui, &mut st, base_h);
    });
    if done != Done::No {
        st.pending = Some(done);
    }
    st.hosted = ui.ctx().cumulative_pass_nr();
    ui.ctx().data_mut(|d| d.insert_temp(state_id(), st));
}

#[derive(Clone, Copy, PartialEq)]
enum Done {
    No,
    Ok,
    Cancel,
}

/// Change the selected characters' format, or the next typed ones' when nothing is selected.
fn change(st: &mut State, f: impl Fn(&mut CharFmt)) {
    let (a, b) = st.sel;
    if a == b {
        f(&mut st.typing);
    } else {
        st.fmt.edit(a.min(b)..a.max(b), f);
    }
}

fn current(st: &State) -> CharFmt {
    let (a, b) = st.sel;
    if a == b { st.typing.clone() } else { st.fmt.fmt_at(a.min(b)) }
}

fn toggle(st: &mut State, flag: Flag) {
    let (a, b) = st.sel;
    if a == b {
        let on = !flag_of(&st.typing, flag);
        change(st, |c| set_flag(c, flag, on));
    } else {
        st.fmt.toggle(a.min(b)..a.max(b), flag);
    }
}

fn flag_of(c: &CharFmt, f: Flag) -> bool {
    match f {
        Flag::Bold => c.bold,
        Flag::Italic => c.italic,
        Flag::Underline => c.underline,
        Flag::Overline => c.overline,
    }
}

fn set_flag(c: &mut CharFmt, f: Flag, on: bool) {
    match f {
        Flag::Bold => c.bold = on,
        Flag::Italic => c.italic = on,
        Flag::Underline => c.underline = on,
        Flag::Overline => c.overline = on,
    }
}

/// MTEXT formatting toolbar for the current selection: font, height, bold/italic/underline/overline, colour, alignment, lists, tab, degree/plus-minus and Diameter. Font, bold/italic/underline/overline, ByLayer/palette colour, alignment, list, tab and special-character changes refocus the editor; height and custom RGB colour changes do not.
fn toolbar(ui: &mut egui::Ui, st: &mut State, base_h: f64) {
    let cur = current(st);
    let range = st.sel.0.min(st.sel.1)..st.sel.0.max(st.sel.1);
    let mut refocus = false;
    ui.horizontal_wrapped(|ui| {
        ui.add_space(4.0);
        // Font
        let shown = cur.font.clone().unwrap_or_else(|| st.fmt.base_font.clone());
        egui::ComboBox::from_id_salt("mtext_font")
            .width(120.0)
            .selected_text(shown.clone())
            .show_ui(ui, |ui| {
                for fam in FAMILIES.iter().map(ToString::to_string).chain(cur.font.clone().filter(|f| !FAMILIES.contains(&f.as_str()))) {
                    if ui.selectable_label(shown == fam, &fam).clicked() {
                        change(st, |c| c.font = Some(fam.clone()));
                        refocus = true;
                    }
                }
            })
            .response
            .accessible_name(crate::tl!("Font"));
        // Height
        let mut h = cur.height.unwrap_or(base_h);
        if height_field(ui, &mut h, base_h) {
            let none = (h - base_h).abs() < 1e-9;
            change(st, |c| {
                c.height = (!none).then_some(h);
                c.height_rel = None;
            });
        }
        ui.separator();
        for (flag, label, tip) in [
            (Flag::Bold, RichText::new("B").strong(), crate::tl!("Bold")),
            (Flag::Italic, RichText::new("I").italics(), crate::tl!("Italic")),
            (Flag::Underline, RichText::new("U").underline(), crate::tl!("Underline")),
            (Flag::Overline, RichText::new("O").strikethrough(), crate::tl!("Overline")),
        ] {
            if ui.selectable_label(flag_of(&cur, flag), label).on_hover_text(tip).clicked() {
                toggle(st, flag);
                refocus = true;
            }
        }
        // Colour
        let swatch = cur.color.map_or(ui.visuals().text_color(), color32);
        ui.menu_button(RichText::new("A").color(swatch).strong(), |ui| {
            if ui.button(crate::tl!("ByLayer")).clicked() {
                change(st, |c| c.color = None);
                refocus = true;
                ui.close();
            }
            ui.horizontal(|ui| {
                for v in SWATCHES {
                    let (r, resp) = ui.allocate_exact_size(vec2(18.0, 18.0), Sense::click());
                    ui.painter().rect_filled(r, 2.0, color32(MTextColor::Aci(v)));
                    if resp.clicked() {
                        change(st, |c| c.color = Some(MTextColor::Aci(v)));
                        refocus = true;
                        ui.close();
                    }
                }
            });
            let mut rgb = cur.color.map_or([255, 255, 255], |c| {
                let k = color32(c);
                [k.r(), k.g(), k.b()]
            });
            if ui.color_edit_button_srgb(&mut rgb).changed() {
                let v = (u32::from(rgb[0]) << 16) | (u32::from(rgb[1]) << 8) | u32::from(rgb[2]);
                change(st, |c| c.color = Some(MTextColor::Rgb(v)));
            }
        })
        .response
        .accessible_name(crate::tl!("Text color"))
        .on_hover_text(crate::tl!("Text color"));
        ui.separator();
        // Paragraph alignment
        let para = st.fmt.para(st.fmt.paragraph_of(range.start));
        for (al, tip) in [
            (ParaAlign::Left, crate::tl!("Left")),
            (ParaAlign::Center, crate::tl!("Center")),
            (ParaAlign::Right, crate::tl!("Right")),
            (ParaAlign::Justify, crate::tl!("Justify")),
        ] {
            let on = para.align == al;
            if formatting_button(ui, FormattingIcon::Align(al), tip, on) {
                st.fmt.edit_paras(range.clone(), |p| p.align = if on { ParaAlign::Default } else { al });
                refocus = true;
            }
        }
        ui.separator();
        // Lists and special characters
        if formatting_button(ui, FormattingIcon::Bullets, crate::tl!("Bulleted list"), false) {
            st.fmt.make_list(range.clone(), ListStyle::Bullet, 3.0 * base_h);
            refocus = true;
        }
        if formatting_button(ui, FormattingIcon::Numbers, crate::tl!("Numbered list"), false) {
            st.fmt.make_list(range.clone(), ListStyle::Number, 3.0 * base_h);
            refocus = true;
        }
        if formatting_button(ui, FormattingIcon::Tab, crate::tl!("Insert tab"), false) {
            insert(st, "\t");
            refocus = true;
        }
        for (glyph, tip, code) in [("°", crate::tl!("Degree"), "°"), ("±", crate::tl!("Plus/minus"), "±")] {
            if ui.button(glyph).on_hover_text(tip).clicked() {
                insert(st, code);
                refocus = true;
            }
        }
        if diameter_button(ui) {
            insert(st, "⌀");
            refocus = true;
        }
    });
    if refocus {
        ui.ctx().memory_mut(|m| m.request_focus(edit_id()));
    }
}

/// Formatting marks use geometry so the toolbar works with the bundled font stack on web too.
enum FormattingIcon {
    Align(ParaAlign),
    Bullets,
    Numbers,
    Tab,
}

/// Glyph-only MTEXT toolbar button: paints `icon`, exposes `label` as its accessible name and tooltip, and returns whether it was clicked.
fn formatting_button(ui: &mut egui::Ui, icon: FormattingIcon, label: &str, selected: bool) -> bool {
    let response = ui
        .add(egui::Button::new(" ").selected(selected).min_size(vec2(22.0, ui.spacing().interact_size.y)))
        .accessible_name(label)
        .on_hover_text(label);
    let painter = ui.painter();
    let c = response.rect.center();
    let color = if response.enabled() { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let stroke = Stroke::new(1.2, color);
    match icon {
        FormattingIcon::Align(align) => {
            for row in 0..3 {
                let width = if row == 1 && align != ParaAlign::Justify { 8.0 } else { 14.0 };
                let x = match align {
                    ParaAlign::Center => -width / 2.0,
                    ParaAlign::Right => 7.0 - width,
                    _ => -7.0,
                };
                let y = (row as f32 - 1.0) * 4.0;
                painter.line_segment([c + vec2(x, y), c + vec2(x + width, y)], stroke);
            }
        }
        FormattingIcon::Bullets | FormattingIcon::Numbers => {
            for row in 0..3 {
                let y = (row as f32 - 1.0) * 5.0;
                if matches!(icon, FormattingIcon::Bullets) {
                    painter.circle_filled(c + vec2(-6.0, y), 1.2, color);
                } else {
                    painter.text(c + vec2(-6.0, y), Align2::CENTER_CENTER, (row + 1).to_string(), FontId::proportional(7.0), color);
                }
                painter.line_segment([c + vec2(-2.0, y), c + vec2(7.0, y)], stroke);
            }
        }
        FormattingIcon::Tab => {
            for [a, b] in [
                [vec2(-7.0, 0.0), vec2(4.0, 0.0)],
                [vec2(0.0, -4.0), vec2(4.0, 0.0)],
                [vec2(0.0, 4.0), vec2(4.0, 0.0)],
                [vec2(7.0, -5.0), vec2(7.0, 5.0)],
            ] {
                painter.line_segment([c + a, c + b], stroke);
            }
        }
    }
    response.clicked()
}

/// The MTEXT toolbar's height field. It has no visible caption, so the AccessKit label carries
/// the meaning of its hover tooltip; a tooltip alone leaves an unnamed spin button.
fn height_field(ui: &mut egui::Ui, height: &mut f64, base_h: f64) -> bool {
    ui.add(egui::DragValue::new(height).speed(base_h * 0.02).range(base_h * 0.05..=base_h * 50.0).max_decimals(4))
        .on_hover_text(crate::tl!("Text height"))
        .accessible_name(crate::tl!("Text height"))
        .changed()
}

/// The MTEXT Diameter button. U+2300 is absent from every bundled face (including the
/// monochrome and emoji fallbacks) and the web build has no system fonts, so the sign is painted
/// rather than shaped from text. The semantic button name keeps the glyph-only control
/// discoverable to accessibility tools.
fn diameter_button(ui: &mut egui::Ui) -> bool {
    let min_size = vec2(22.0, ui.spacing().interact_size.y);
    let resp = ui.add(egui::Button::new(" ").min_size(min_size)).on_hover_text(crate::tl!("Diameter"));
    let color = if resp.enabled() { ui.visuals().text_color() } else { ui.visuals().weak_text_color() };
    let stroke = Stroke::new(1.4, color);
    let center = resp.rect.center();
    let radius = resp.rect.height() * 0.3;
    let diagonal = radius * std::f32::consts::FRAC_1_SQRT_2;
    let painter = ui.painter();
    painter.circle_stroke(center, radius, stroke);
    painter.line_segment([center + vec2(-diagonal, diagonal), center + vec2(diagonal, -diagonal)], stroke);
    // Name the node directly as well as through `WidgetInfo`: on a clicked frame `widget_info`
    // emits an output event and does not update the AccessKit node, which would leave the
    // glyph-only button unnamed for that frame.
    let resp = resp.accessible_name(crate::tl!("Diameter"));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, resp.enabled(), crate::tl!("Diameter")));
    resp.clicked()
}

/// Insert `s` at the caret (over the selection).
fn insert(st: &mut State, s: &str) {
    let (a, b) = (st.sel.0.min(st.sel.1), st.sel.0.max(st.sel.1));
    let chars: Vec<char> = st.fmt.text().chars().collect();
    let new: String = chars.iter().take(a).chain(s.chars().collect::<Vec<_>>().iter()).chain(chars.iter().skip(b)).collect();
    if st.fmt.set_text(&new, &st.typing.clone()) {
        let at = a + s.chars().count();
        st.sel = (at, at);
        st.typing_at = at;
        st.caret = Some(at);
    }
}

/// The ruler: `px` points per text height (`base_h` drawing units); paragraph indents and tab
/// stops are in drawing units, as `\p` codes are.
fn ruler(ui: &mut egui::Ui, st: &mut State, px: f32, width: f32, base_h: f64) {
    let t = Tokens::get();
    let range = st.sel.0.min(st.sel.1)..st.sel.0.max(st.sel.1);
    let p = st.fmt.para(st.fmt.paragraph_of(range.start));
    let (rect, bg) = ui.allocate_exact_size(vec2(width, RULER_H), Sense::click());
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, t.control);
    // Zero is where the text starts, one tick per text height.
    let origin = rect.left() + MARGIN;
    let px = px.max(1e-3);
    let tick = |u: f64| origin + (u as f32) * px;
    let x_of = |v: f64| tick(v / base_h);
    let units = (f64::from(width) / f64::from(px)).floor() as i32;
    // At a far zoom the ticks would run together: only every fifth (and its number) where they fit.
    let (minor, labels) = (px >= 4.0, px * 5.0 >= 14.0);
    for u in 0..=units.clamp(0, 400) {
        let x = tick(f64::from(u));
        let major = u % 5 == 0;
        if !major && !minor {
            continue;
        }
        painter.line_segment([pos2(x, rect.bottom() - if major { 6.0 } else { 3.0 }), pos2(x, rect.bottom())], Stroke::new(1.0, t.text_faint));
        if major && u > 0 && labels {
            painter.text(pos2(x + 2.0, rect.top() + 1.0), Align2::LEFT_TOP, u.to_string(), FontId::proportional(8.0), t.text_faint);
        }
    }
    let to_units = |x: f32| ((f64::from(x - origin) / f64::from(px) / SNAP).round() * SNAP).clamp(0.0, 400.0) * base_h;
    // Tab stops: an L at the stop; a right-click removes one.
    for (pos, _kind) in &p.tabs {
        let x = x_of(*pos);
        painter.add(Shape::line(
            vec![pos2(x, rect.bottom() - 9.0), pos2(x, rect.bottom() - 2.0), pos2(x + 4.0, rect.bottom() - 2.0)],
            Stroke::new(1.5, t.accent),
        ));
    }
    let hover = bg.hover_pos();
    // Indent markers: the first line's above, the left indent's below.
    let first_abs = p.left + p.first;
    let mut drag = None;
    for (k, (u, up)) in [(first_abs, false), (p.left, true)].into_iter().enumerate() {
        let x = x_of(u);
        let y = if up { rect.bottom() - 1.0 } else { rect.top() + 1.0 };
        let dir = if up { -1.0 } else { 1.0 };
        let hit = Rect::from_center_size(pos2(x, y + dir * 4.0), vec2(10.0, 10.0));
        let r = ui.interact(hit, ui.scope_id().with(("mtext_indent", k)), Sense::drag());
        let col = if r.hovered() || r.dragged() { t.accent } else { t.icon };
        painter.add(Shape::convex_polygon(vec![pos2(x - 4.0, y), pos2(x + 4.0, y), pos2(x, y + dir * 8.0)], col, Stroke::NONE));
        if r.dragged()
            && let Some(m) = r.interact_pointer_pos()
        {
            drag = Some((k, to_units(m.x)));
        }
    }
    if let Some((k, u)) = drag {
        if k == 0 {
            st.fmt.set_indents(range.clone(), u - p.left, p.left);
        } else {
            st.fmt.set_indents(range.clone(), p.first, u);
        }
    } else if bg.clicked()
        && let Some(m) = hover
    {
        st.fmt.add_tab(range.clone(), to_units(m.x), TabKind::Left);
    } else if bg.secondary_clicked()
        && let Some(m) = hover
    {
        st.fmt.remove_tab(range, to_units(m.x), 0.6 * base_h);
    }
    bg.on_hover_text(crate::tl!("Click the ruler to add a tab stop, right-click to remove one"));
}

/// MTEXT editor area with the formatted preview, `px` points per em for a `base_h` text, in
/// `ink`; restores a pending caret position first. A `fixed` box wraps lines at `width`; otherwise
/// lines run on and the box follows them (the laid-out size goes to `st.size`).
fn text_box(ui: &mut egui::Ui, st: &mut State, base_h: f64, px: f32, width: f32, fixed: bool, (bg, ink): (Color32, Color32)) {
    let id = edit_id();
    if let Some(at) = st.caret.take() {
        let mut s = egui::TextEdit::load_state(ui.ctx(), id).unwrap_or_default();
        s.cursor.set_char_range(Some(CCursorRange::one(CCursor::new(at))));
        s.store(ui.ctx(), id);
    }
    let fmt = st.fmt.clone();
    let attach = st.attach;
    let default_color = ink;
    let mut layouter = move |ui: &egui::Ui, text: &dyn egui::TextBuffer, wrap: f32| -> Arc<egui::Galley> {
        let mut job = LayoutJob::default();
        job.wrap.max_width = if fixed { wrap } else { f32::INFINITY };
        let s = text.as_str();
        let mut run = String::new();
        let mut cur: Option<CharFmt> = None;
        let flush = |job: &mut LayoutJob, run: &mut String, f: &CharFmt| {
            if run.is_empty() {
                return;
            }
            let size = f.height.map_or(px, |h| stepped(px * (h / base_h) as f32));
            let color = f.color.map_or(default_color, |c| readable(c, bg, ink));
            job.append(
                run,
                0.0,
                TextFormat {
                    font_id: FontId::proportional(size),
                    color,
                    italics: f.italic,
                    underline: if f.underline { Stroke::new(1.0, color) } else { Stroke::NONE },
                    // The editor has one weight of each font: bold is shown wider.
                    extra_letter_spacing: if f.bold { size * 0.06 } else { 0.0 },
                    ..TextFormat::default()
                },
            );
            run.clear();
        };
        for (i, c) in s.chars().enumerate() {
            let f = fmt.fmt_at(i);
            if cur.as_ref() != Some(&f) {
                if let Some(p) = &cur {
                    flush(&mut job, &mut run, p);
                }
                cur = Some(f);
            }
            run.push(c);
        }
        if let Some(p) = &cur {
            flush(&mut job, &mut run, p);
        }
        let galley = ui.fonts_mut(|f| f.layout_job(job));
        align_rows(galley, &fmt, attach, if fixed { wrap } else { f32::INFINITY })
    };
    let mut buf = st.fmt.text().to_string();
    let out = egui::TextEdit::multiline(&mut buf)
        .id(id)
        .desired_width(width)
        .desired_rows(1)
        .frame(egui::Frame::NONE)
        .margin(egui::Margin::same(MARGIN as i8))
        .text_color(ink)
        .lock_focus(true)
        .char_limit(cadcraft_engine::mtext_edit::MAX_CHARS)
        .layouter(&mut layouter)
        .show(ui);
    out.response.response.clone().accessible_name(crate::tl!("Text"));
    let size = out.galley.size();
    if (size - st.size).length() > 0.5 {
        // A box with no set width follows the text: lay it out again at its new size.
        st.size = size;
        ui.ctx().request_repaint();
    }
    // On opening, and while the text is empty, the editor takes the focus; a field of the toolbar
    // the user clicked keeps it.
    let free = !crate::framework::widget_has_keyboard(ui.ctx());
    if !out.response.has_focus() && (!st.focused || (buf.is_empty() && st.fmt.is_empty() && free)) {
        out.response.request_focus();
    }
    st.focused = true;
    if out.response.changed() {
        let typing = st.typing.clone();
        st.fmt.set_text(&buf, &typing);
    }
    if let Some(r) = out.cursor_range {
        let (a, b) = (r.primary.index.0, r.secondary.index.0);
        st.sel = (a, b);
        if a == b {
            if out.response.changed() {
                st.typing_at = a;
            } else if a != st.typing_at {
                // The caret moved: typing continues the formatting of the character before it.
                st.typing = st.fmt.fmt_at(a.saturating_sub(1));
                st.typing_at = a;
            }
        }
    }
}

/// `galley` with each line placed as the drawing places it: by its paragraph's alignment, or
/// with none set by the column of the text's justification `attach` (left, centre or right), within
/// `width` (the widest line where it is not finite). Justified lines stay left aligned.
fn align_rows(galley: Arc<egui::Galley>, fmt: &Formatted, attach: u8, width: f32) -> Arc<egui::Galley> {
    let width = if width.is_finite() { width } else { galley.rows.iter().map(|r| r.row.size.x).fold(0.0, f32::max) };
    let by_attach = [ParaAlign::Left, ParaAlign::Center, ParaAlign::Right][usize::from((attach.clamp(1, 9) - 1) % 3)];
    let mut para = 0;
    let shifts: Vec<f32> = galley
        .rows
        .iter()
        .map(|r| {
            let align = match fmt.para(para).align {
                ParaAlign::Default => by_attach,
                a => a,
            };
            if r.ends_with_newline {
                para += 1;
            }
            let free = (width - r.row.size.x).max(0.0);
            match align {
                ParaAlign::Center if !r.row.rtl_paragraph => (free / 2.0).round(),
                ParaAlign::Right if !r.row.rtl_paragraph => free.round(),
                _ => 0.0,
            }
        })
        .collect();
    if shifts.iter().all(|d| *d == 0.0) {
        return galley;
    }
    let mut g = (*galley).clone();
    for (row, dx) in g.rows.iter_mut().zip(shifts) {
        row.pos.x += dx;
    }
    let rows = g.rows.iter().fold(g.rect, |acc, r| acc.union(r.rect()));
    g.rect = rows;
    g.mesh_bounds = g.mesh_bounds.union(rows);
    Arc::new(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cadcraft_engine::Session;

    /// #84: white set inside the text (colour 7, or white as a true colour) was drawn white on a
    /// layout's white paper. It reads on either background now; other colours keep theirs.
    #[test]
    fn inline_colours_stay_readable_on_paper_and_on_a_dark_drawing_area() {
        let white = MTextColor::Rgb(0x00ff_ffff);
        for (bg, ink) in [(Color32::WHITE, Color32::BLACK), (Color32::from_rgb(0x21, 0x28, 0x30), Color32::WHITE)] {
            assert_eq!(readable(MTextColor::Aci(7), bg, ink), ink, "colour 7 is drawn as the drawing shows it");
            assert!(contrast(readable(white, bg, ink), bg) >= MIN_CONTRAST);
            assert!(contrast(readable(MTextColor::Rgb(0), bg, ink), bg) >= MIN_CONTRAST);
            let red = readable(MTextColor::Aci(1), bg, ink);
            assert_eq!(red, color32(MTextColor::Aci(1)), "a colour that reads keeps its colour");
        }
    }
    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::{NodeT, Queryable};

    use crate::Services;

    /// Clicking Diameter inserts U+2300 into both the formatted text and `to_contents()`, selects it, and leaves no unnamed widget.
    #[test]
    fn diameter_insertion_keeps_real_text_and_renders_without_optional_fonts() {
        let state = State {
            fmt: Formatted::default(),
            typing: CharFmt::default(),
            typing_at: 0,
            size: egui::Vec2::ZERO,
            strip: 0.0,
            pending: None,
            hosted: u64::MAX,
            attach: 1,
            sel: (0, 0),
            caret: None,
            focused: false,
            target: None,
        };
        let mut harness = Harness::builder().with_size(vec2(1100.0, 300.0)).with_context_setup(install_diameter_glyph).build_ui_state(
            |ui, state| {
                toolbar(ui, state, 2.5);
                text_box(ui, state, 2.5, 20.0, 1000.0, true, (Color32::WHITE, Color32::BLACK));
            },
            state,
        );
        harness.run();
        harness.get_by_role_and_label(Role::Button, "Diameter").click();
        harness.run();
        assert_eq!(harness.state().fmt.text(), "⌀");
        assert_eq!(harness.state().fmt.to_contents(), "⌀");
        assert_eq!(harness.state().sel, (1, 1));
        assert!(harness.unnamed_widgets().is_empty());
    }

    /// With the text empty, a click on the height field keeps the focus there; the editor doesn't
    /// take it back.
    #[test]
    fn an_empty_editor_leaves_the_focus_on_the_height_field() {
        let state = State {
            fmt: Formatted::default(),
            typing: CharFmt::default(),
            typing_at: 0,
            size: egui::Vec2::ZERO,
            strip: 0.0,
            pending: None,
            hosted: u64::MAX,
            attach: 1,
            sel: (0, 0),
            caret: None,
            focused: false,
            target: None,
        };
        let mut harness = Harness::builder().with_size(vec2(1100.0, 300.0)).build_ui_state(
            |ui, state| {
                toolbar(ui, state, 2.5);
                text_box(ui, state, 2.5, 20.0, 1000.0, true, (Color32::WHITE, Color32::BLACK));
            },
            state,
        );
        harness.run();
        assert!(harness.ctx.memory(|m| m.has_focus(edit_id())), "the editor opens with the focus");
        harness.get_by_role_and_label(Role::SpinButton, "Text height").click();
        harness.run();
        harness.run();
        assert!(!harness.ctx.memory(|m| m.has_focus(edit_id())), "the height field keeps the focus");
    }

    /// The ten toolbar controls listed in the test are found by semantic name under the harness's default bundled fonts, and no toolbar widget is unnamed.
    #[test]
    fn the_whole_toolbar_uses_bundled_glyphs_and_names_its_controls() {
        let mut state = State {
            fmt: Formatted::default(),
            typing: CharFmt::default(),
            typing_at: 0,
            size: egui::Vec2::ZERO,
            strip: 0.0,
            pending: None,
            hosted: u64::MAX,
            attach: 1,
            sel: (0, 0),
            caret: None,
            focused: false,
            target: None,
        };
        let mut harness = Harness::builder().with_size(vec2(1100.0, 120.0)).build_ui(move |ui| toolbar(ui, &mut state, 2.5));
        harness.run();
        for name in ["Left", "Center", "Right", "Justify", "Bulleted list", "Numbered list", "Insert tab", "Diameter", "Text color", "Font"] {
            assert!(harness.query_by_label(name).is_some(), "missing semantic control {name}");
        }
        assert!(harness.unnamed_widgets().is_empty(), "unnamed controls: {:?}", harness.unnamed_widgets());
    }

    /// Strict bundled-font and accessibility regression for the glyph-only Diameter button: the
    /// test context uses egui's bundled faces only (no `theme::install_fonts` system prepend),
    /// and the harness panics on a missing glyph by default. The sign must be painted, not
    /// shaped from U+2300.
    #[test]
    fn diameter_button_is_painted_and_named_under_bundled_fonts() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        ctx.set_missing_glyph_policy(egui::MissingGlyphPolicy::Panic);
        let raw = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(120.0, 60.0))), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| {
            diameter_button(ui);
        });
        out.textures_delta.clear();
        let mut text = String::new();
        let (mut circle, mut slash) = (false, false);
        for shape in &out.shapes {
            match &shape.shape {
                Shape::Circle(_) => circle = true,
                Shape::LineSegment { .. } => slash = true,
                Shape::Text(t) => text.push_str(&t.galley.job.text),
                _ => {}
            }
        }
        assert!(circle, "the diameter sign's circle is painted");
        assert!(slash, "the diameter sign's slash is painted");
        assert!(!text.contains('\u{2300}'), "U+2300 must not be shaped from a font: {text:?}");

        let mut harness = Harness::builder().with_size(vec2(240.0, 80.0)).build_ui(|ui| {
            diameter_button(ui);
        });
        harness.run();
        let button = harness.get_by_label("Diameter");
        assert_eq!(button.accesskit_node().role(), Role::Button);
        assert!(harness.unnamed_widgets().is_empty(), "unnamed controls: {:?}", harness.unnamed_widgets());
    }

    /// The height DragValue has no visible caption, so its AccessKit label must be set explicitly.
    /// Bundled fonts only: no system face can mask a missing glyph in the harness.
    #[test]
    fn height_field_is_named_for_accessibility_under_bundled_fonts() {
        let mut harness = Harness::builder().with_size(vec2(360.0, 80.0)).build_ui(|ui| {
            let mut height = 2.5;
            height_field(ui, &mut height, 2.5);
        });
        harness.run();
        let field = harness.get_by_role_and_label(Role::SpinButton, "Text height");
        assert_eq!(field.accesskit_node().label().as_deref(), Some("Text height"));
        assert!(harness.unnamed_widgets().is_empty(), "unnamed controls: {:?}", harness.unnamed_widgets());
    }

    #[test]
    fn editor_opens_only_for_mtext_text_entry_and_finishes_with_formatted_contents() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        let frame = |app: &mut CadApp| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
            for _ in 0..2 {
                let mut out = ctx.run_ui(input.clone(), |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
        };
        frame(&mut app);
        assert!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).is_none());
        app.start("mtext");
        assert!(app.session.editing_mtext().is_none(), "no box yet");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 1.0))).unwrap();
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(6.0, 0.0))).unwrap();
        let m = app.session.editing_mtext().expect("box known");
        assert!((m.width - 5.0).abs() < 1e-9, "{}", m.width);
        frame(&mut app);
        let mut st = ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open");
        st.fmt.set_text("hello", &CharFmt::default());
        st.fmt.toggle(0..5, Flag::Bold);
        let contents = st.fmt.to_contents();
        app.session.input(cadcraft_engine::Input::Text(contents.clone())).unwrap();
        app.session.input(cadcraft_engine::Input::Enter).unwrap();
        let d = app.session.doc().unwrap();
        let found = d.model.iter().any(|e| matches!(&e.kind, cadcraft_engine::doc::EntityKind::MText(m) if m.contents == contents));
        assert!(found, "{contents}");
    }

    /// #842: TEXTEDIT on an existing MTEXT (what a double-click starts) opens it in the editor
    /// with its text and formats; finishing writes the edited contents back to that MTEXT.
    /// TEXTEDIT moving on to another MTEXT between two frames (Enter keeps the first, a point picks
    /// the next) opens the next one with its own text, never the first one's.
    #[test]
    fn textedit_on_the_next_mtext_does_not_keep_the_first_ones_text() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        let frame = |app: &mut CadApp| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
            for _ in 0..2 {
                let mut out = ctx.run_ui(input.clone(), |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
        };
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": "first one", "height": 2.5, "width": 20 })).unwrap();
        app.run("mtext", serde_json::json!({ "at": [0, 60], "text": "second one", "height": 2.5, "width": 20 })).unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 19.0))).unwrap();
        frame(&mut app);
        assert_eq!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open").fmt.text(), "first one");
        // Both inputs between two frames: the first MTEXT kept as it is, then the second picked.
        app.session.input(cadcraft_engine::Input::Enter).unwrap();
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 59.0))).unwrap();
        assert!(app.session.editing_mtext().is_some_and(|m| m.contents.contains("second")), "TEXTEDIT is on the second MTEXT");
        frame(&mut app);
        assert_eq!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open").fmt.text(), "second one");
    }

    /// The box sits where the text is and its letters follow the zoom, as the drawn text does: its
    /// text starts at the insertion point (top left justified), a closer zoom shows bigger
    /// letters, and the formatting tools are not inside the box.
    #[test]
    fn the_box_is_at_the_text_and_its_letters_follow_the_zoom() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": "Ghi chú", "height": 2.5, "width": 20 })).unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 19.0))).unwrap();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0));
        let boxed = |app: &mut CadApp, scale: f64| {
            let xf = crate::canvas::Xf { rect: screen, center: cadcraft_geom::Vec2::new(10.0, 15.0), scale, twist: 0.0 };
            app.canvas.xf = Some(xf);
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
            let area = ctx.memory(|m| m.area_rect(egui::Id::unique("mtext_editor_area"))).expect("the box");
            let strip = ctx.memory(|m| m.area_rect(egui::Id::unique("mtext_editor_strip"))).expect("the tools");
            (area, strip, xf.to_screen(cadcraft_geom::Vec2::new(0.0, 20.0)))
        };
        let (near, strip, at) = boxed(&mut app, 20.0);
        let text_top = near.top() + RULER_H + MARGIN;
        assert!((near.left() + MARGIN - at.x).abs() < 2.0 && (text_top - at.y).abs() < 2.0, "text at {at:?}, box {near:?}");
        assert!(!strip.intersects(near), "the tools are apart from the box: {strip:?} {near:?}");
        let (far, _, _) = boxed(&mut app, 10.0);
        assert!(near.height() > far.height() && near.width() > far.width(), "zooming in grows the box: {near:?} {far:?}");
    }

    /// Lines in the box sit as the drawing places them: a centred paragraph is centred in the box,
    /// and lines with no alignment of their own follow the text's justification (#57 follow-up:
    /// centring showed only once the editor closed).
    #[test]
    fn lines_are_aligned_in_the_box_as_in_the_drawing() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut fmt = Formatted::default();
        fmt.set_text("ab\na much wider line", &CharFmt::default());
        let rows = |fmt: &Formatted, attach: u8, width: f32| {
            let mut xs = Vec::new();
            let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
                let mut job = LayoutJob::simple(fmt.text().to_string(), FontId::proportional(20.0), Color32::BLACK, f32::INFINITY);
                job.wrap.max_width = width;
                let g = align_rows(ui.fonts_mut(|f| f.layout_job(job)), fmt, attach, width);
                xs = g.rows.iter().map(|r| (r.rect().left(), r.rect().right())).collect();
            });
            out.textures_delta.clear();
            xs
        };
        let left = rows(&fmt, 1, f32::INFINITY);
        assert!((left[0].0 - left[1].0).abs() < 1.0, "left justified lines start together: {left:?}");
        let right = rows(&fmt, 3, f32::INFINITY);
        assert!((right[0].1 - right[1].1).abs() < 1.0 && right[0].0 > right[1].0, "a right justified text ends its lines together: {right:?}");
        fmt.edit_paras(0..1, |p| p.align = ParaAlign::Center);
        let centred = rows(&fmt, 1, 400.0);
        let mid = (centred[0].0 + centred[0].1) / 2.0;
        assert!((mid - 200.0).abs() < 1.0, "the centred paragraph is in the middle of the box: {centred:?}");
        assert!(centred[1].0 < centred[0].0, "the other paragraph stays left: {centred:?}");
    }

    /// A text too small on screen to read (a small height, or zoomed far out) is edited at a
    /// readable size, its box wider with it, while a big one keeps its size on screen.
    #[test]
    fn a_small_text_is_edited_at_a_readable_size() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": "Ghi chú nhỏ", "height": 0.5, "width": 20 })).unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(0.2, 19.8))).unwrap();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0));
        let boxed = |app: &mut CadApp, scale: f64| {
            app.canvas.xf = Some(crate::canvas::Xf { rect: screen, center: cadcraft_geom::Vec2::new(10.0, 15.0), scale, twist: 0.0 });
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
            ctx.memory(|m| m.area_rect(egui::Id::unique("mtext_editor_area"))).expect("the box")
        };
        // 0.5 units at 10 points per unit: capitals 5 points tall on screen.
        let small = boxed(&mut app, 10.0);
        assert!(small.height() - RULER_H >= READABLE_PX, "the letters are readable: {small:?}");
        assert!(small.width() > 20.0 * 10.0, "the box grew with its letters: {small:?}");
        let tiny = boxed(&mut app, 2.0);
        assert!((tiny.size() - small.size()).length() < 1.0, "no smaller further out: {tiny:?} {small:?}");
        let big = boxed(&mut app, 200.0);
        assert!(big.height() > small.height() * 2.0, "a text big on screen keeps its size: {big:?}");
    }

    /// Zooming in and out while a text is edited must not make egui rebuild its font atlas over
    /// and over (#46 froze the app this way): once a zoom has been through its sizes, going
    /// through them again uploads no new atlas, with a small atlas (2048 px, as on the web) and
    /// letters as big as the editor makes them.
    #[test]
    fn zooming_while_editing_does_not_rebuild_the_font_atlas() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        let text = "Móc treo \"A\",\"B\" ĐÀ THÉP lắp đặt tủ thiết bị 0123456789 QWXYZ";
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": text, "height": 2.5, "width": 60 })).unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 19.0))).unwrap();
        let screen = Rect::from_min_size(pos2(0.0, 0.0), vec2(1600.0, 900.0));
        ctx.set_pixels_per_point(1.5);
        // One sweep from far (letters a few points tall) to very near (hundreds of points) and back.
        let scales: Vec<f64> = (0..48).map(|i| 0.5 * 1.12_f64.powi(i)).collect();
        let sweep: Vec<f64> = scales.iter().chain(scales.iter().rev()).copied().collect();
        let sweep_uploads = |app: &mut CadApp| {
            let mut uploads = 0;
            for &scale in &sweep {
                app.canvas.xf = Some(crate::canvas::Xf { rect: screen, center: cadcraft_geom::Vec2::new(10.0, 18.0), scale, twist: 0.0 });
                let input = egui::RawInput { screen_rect: Some(screen), max_texture_side: Some(2048), ..Default::default() };
                let mut out = ctx.run_ui(input, |ui| show(app, ui.ctx()));
                for (id, deltas) in &out.textures_delta.set {
                    uploads += deltas.iter().filter(|d| *id == egui::TextureId::default() && d.pos.is_none()).count();
                }
                out.textures_delta.clear();
            }
            uploads
        };
        let first = sweep_uploads(&mut app);
        assert!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).is_some(), "the editor stayed open");
        let again = sweep_uploads(&mut app);
        assert!(first < sweep.len() / 4, "the first sweep rebuilt the atlas {first} times in {} frames", sweep.len());
        assert_eq!(again, 0, "a second sweep through the same sizes rebuilt the atlas {again} times");
    }

    #[test]
    fn textedit_opens_an_existing_mtext_with_its_contents() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        let frame = |app: &mut CadApp| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
            for _ in 0..2 {
                let mut out = ctx.run_ui(input.clone(), |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
        };
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": "{\\fArial|b1;first}\\Psecond", "height": 2.5, "width": 20 })).unwrap();
        let h = app.session.doc().unwrap().model.last().unwrap().handle;
        app.start("textedit");
        let at = cadcraft_geom::Vec2::new(1.0, 19.0);
        app.session.input(cadcraft_engine::Input::Point(at)).unwrap();
        let m = app.session.editing_mtext().expect("an MTEXT to edit");
        assert!(m.contents.contains("second"), "{}", m.contents);
        frame(&mut app);
        let st = ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open");
        assert_eq!(st.fmt.text(), "first\nsecond");
        assert!(st.fmt.fmt_at(0).bold && !st.fmt.fmt_at(7).bold, "formats kept");
        let mut st = st;
        st.fmt.set_text("first\nsecond\nthird", &CharFmt::default());
        app.session.input(cadcraft_engine::Input::Text(st.fmt.to_contents())).unwrap();
        frame(&mut app);
        assert!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).is_none(), "editor closed");
        match &app.session.doc().unwrap().entity(h).unwrap().kind {
            cadcraft_engine::doc::EntityKind::MText(m) => assert!(m.contents.contains("third") && m.contents.contains("b1"), "{}", m.contents),
            _ => panic!(),
        }
    }

    /// A multileader's text with a relative height code (`\H2x;`) opens in the editor at twice
    /// its text height, so saving it back keeps the bigger letters.
    #[test]
    fn a_relative_height_in_a_multileaders_text_is_kept() {
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        let frame = |app: &mut CadApp| {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
            for _ in 0..2 {
                let mut out = ctx.run_ui(input.clone(), |ui| show(app, ui.ctx()));
                out.textures_delta.clear();
            }
        };
        app.run("mleader", serde_json::json!({ "points": [[16, -10], [20, -5]], "text": "{\\H2x;big} small" })).unwrap();
        let (at, height) = app
            .session
            .doc()
            .unwrap()
            .model
            .iter()
            .find_map(|e| {
                if let cadcraft_engine::doc::EntityKind::MLeader(m) = &e.kind { m.text.as_ref().map(|t| (t.insert.xy(), t.height)) } else { None }
            })
            .unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(at + cadcraft_geom::Vec2::new(0.5, -0.05))).unwrap();
        assert!(app.session.editing_mtext().is_some(), "the multileader's text is being edited");
        frame(&mut app);
        let st = ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open");
        assert_eq!(st.fmt.text(), "big small");
        let big = st.fmt.fmt_at(0).height.expect("the relative height is kept");
        assert!((big - 2.0 * height).abs() < 1e-9, "{big} for a {height} text");
        assert_eq!(st.fmt.fmt_at(5).height, None, "the rest keeps the text's height");
    }

    /// A Thai MTEXT, which the canvas draws from a Thai fallback font, opens in the editor in
    /// letters, not boxes: the app's interface fonts take the face drawing text takes for a
    /// character they lack. Both interface families do, so Thai typed at the command line or in a
    /// layer name (proportional) and a FIND result (monospace) are letters too (#2949). Runs where
    /// a Thai face is found (CI embeds craft-fonts' Noto Sans Thai).
    #[test]
    fn thai_text_opens_in_the_editor_without_boxes() {
        let thai = "แบบขยายผนังห้องน้ำ ชั้นที่ ๒";
        let letters: Vec<char> = thai.chars().filter(|c| !c.is_whitespace()).collect();
        if letters.iter().any(|c| cadcraft_fonts::ttf::fallback_for(*c).is_none()) {
            return;
        }
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let mut app = CadApp::new(Session::new(), Services::default());
        app.run("mtext", serde_json::json!({ "at": [0, 20], "text": thai, "height": 2.5, "width": 40 })).unwrap();
        app.start("textedit");
        app.session.input(cadcraft_engine::Input::Point(cadcraft_geom::Vec2::new(1.0, 19.0))).unwrap();
        // Real app frames: the fonts are the ones the app installs.
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1200.0, 800.0))), ..Default::default() };
        for _ in 0..2 {
            let mut out = ctx.run_ui(input.clone(), |ui| {
                app.logic(ui.ctx());
                app.ui(ui);
            });
            out.textures_delta.clear();
        }
        assert_eq!(ctx.data_mut(|d| d.get_temp::<State>(state_id())).expect("editor open").fmt.text(), thai);
        let mut missing = Vec::new();
        ctx.fonts_mut(|f| {
            for font in [FontId::proportional(MIN_PX), FontId::monospace(MIN_PX)] {
                missing.extend(letters.iter().filter(|c| !f.has_glyph(&font, **c)).map(|c| format!("{:?} {c}", font.family)));
            }
        });
        assert!(missing.is_empty(), "drawn as boxes: {missing:?}");
    }
}
