//! The pointer on a text: its rollover highlight dashed (and thickened) every glyph outline,
//! which blurred the text into a fuzzy glow. Text now gets a solid highlight, so it paints no
//! more pieces than the text itself does.

use cadcraft_engine::Session;
use cadcraft_ui_egui::{CadApp, Services};
use serde_json::json;

/// One frame of the app; the number of dashes (single segments) it painted.
fn frame(app: &mut CadApp, ctx: &egui::Context, events: Vec<egui::Event>) -> usize {
    let raw =
        egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 800.0))), events, ..Default::default() };
    let mut out = ctx.run_ui(raw, |ui| {
        app.logic(ui.ctx());
        app.ui(ui);
    });
    out.textures_delta.clear();
    out.shapes.iter().filter(|c| matches!(c.shape, egui::Shape::LineSegment { .. })).count()
}

/// The most dashes in a few frames with the pointer at `at`.
fn shapes_at(app: &mut CadApp, ctx: &egui::Context, at: egui::Pos2) -> usize {
    (0..3).map(|_| frame(app, ctx, vec![egui::Event::PointerMoved(at)])).max().unwrap_or(0)
}

#[test]
fn hovered_text_is_highlighted_without_dashing_its_glyphs() {
    let mut app = CadApp::new(Session::new(), Services::default());
    let ctx = egui::Context::default();
    cadcraft_ui_egui::framework::install_headless(&ctx);
    frame(&mut app, &ctx, Vec::new());
    app.run("view.set", json!({"center": [30, 2], "height": 20})).unwrap();
    let canvas = app.canvas.rect.unwrap();
    let (over, away) = (canvas.center(), canvas.left_top() + egui::vec2(20.0, 20.0));
    app.run("text", json!({"at": [0, 0], "text": "Thong gio tren dinh ho thang", "height": 4})).unwrap();
    let plain = shapes_at(&mut app, &ctx, away);
    assert!(app.canvas.hover.is_none(), "nothing is hovered away from the text");
    let hovered = shapes_at(&mut app, &ctx, over);
    assert!(app.canvas.hover.is_some(), "the text is hovered");
    assert!(hovered <= plain, "the highlight adds {} dashes", hovered - plain);
    // The same check sees a dashed rollover: a line keeps it.
    app.run("u", json!({})).unwrap();
    app.run("line", json!({"points": [[0, 2], [60, 2]]})).unwrap();
    let hovered = shapes_at(&mut app, &ctx, over);
    assert!(app.canvas.hover.is_some(), "the line is hovered");
    assert!(hovered > plain, "a hovered line is dashed");
}
