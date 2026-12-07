use super::{CadApp, Handle, Input, Vec2};

/// The vertical wheel scroll this frame that zooms, in points, read from the raw wheel events so
/// each notch zooms by its whole step at once, as in standard CAD (#660). egui's smoothed delta
/// spreads a notch over several frames, so quick notches lag behind the wheel. Units convert to
/// points as egui does (a line is `line_scroll_speed` points, a page the view's height), and
/// events egui turns into a pinch zoom (⌘/Ctrl) or a sideways scroll (⇧) are left out, as it does.
pub(super) fn wheel_zoom_points(events: &[egui::Event], opts: &egui::InputOptions, page: f32) -> f32 {
    let points: f32 = events
        .iter()
        .filter_map(|e| match e {
            egui::Event::MouseWheel { unit, delta, modifiers, .. }
                if !modifiers.matches_any(opts.zoom_modifier) && !modifiers.matches_any(opts.horizontal_scroll_modifier) =>
            {
                let per = match unit {
                    egui::MouseWheelUnit::Point => 1.0,
                    egui::MouseWheelUnit::Line => opts.line_scroll_speed,
                    egui::MouseWheelUnit::Page => page,
                };
                Some(delta.y * per)
            }
            _ => None,
        })
        .sum();
    if points.is_finite() { points } else { 0.0 }
}

/// The model space tiles on screen (none without tiling): each tile's rectangle in `full`.
/// Start TEXTEDIT on the text, mtext, attribute definition, dimension or multileader text at `p`
/// (the objects its shortcut menu offers Edit Text for, multileaders, #1081, and dimensions, #842);
/// false when there is none.
pub(super) fn edit_text_at(app: &mut CadApp, p: Vec2) -> bool {
    use cadcraft_engine::doc::EntityKind;
    let is_text = cadcraft_engine::cmd::curves::pick_at(&app.session, p).and_then(|h| {
        app.session.doc().ok()?.entity(h).map(|e| match &e.kind {
            EntityKind::Text(_) | EntityKind::MText(_) | EntityKind::AttDef(_) | EntityKind::Dimension(_) => true,
            EntityKind::MLeader(m) => m.text.is_some(),
            _ => false,
        })
    });
    if is_text != Some(true) {
        return false;
    }
    app.start("textedit");
    if let Err(e) = app.session.input(Input::Point(p)) {
        app.session.echo(e.to_string());
    }
    true
}

/// The hatch under world point `w` within the pick aperture (PICKBOX × 1.5 pixels at `scale`
/// pixels per unit), if any.
pub(super) fn hatch_at(app: &CadApp, w: Vec2, scale: f64) -> Option<Handle> {
    let st = app.session.state().ok()?;
    let aperture = app.session.settings.pickbox.max(1.0) * 1.5 / scale.max(1e-12);
    let h = cadcraft_engine::select::pick_in(&st.doc, &st.edit_space(), st.viewport_frozen(), w, aperture)?;
    matches!(st.doc.entity(h)?.kind, cadcraft_doc::EntityKind::Hatch(_)).then_some(h)
}

/// Double-click a block reference to edit it: a reference with attributes to change opens the
/// Attribute Editor, any other reference (a block or an xref) is edited in place in the drawing
/// (REFEDIT). Nothing happens inside the Block Editor or while a reference is already edited in
/// place. True when the double-click was used (a refusal, such as an anonymous block, is said on
/// the command line).
pub(super) fn edit_block_at(app: &mut CadApp, w: Vec2, scale: f64) -> bool {
    let Ok(st) = app.session.state() else { return false };
    if st.block_edit.is_some() || st.doc.refedit.is_some() {
        return false;
    }
    let aperture = app.session.settings.pickbox.max(1.0) * 1.5 / scale.max(1e-12);
    let Some(h) = cadcraft_engine::select::pick_in(&st.doc, &st.edit_space(), st.viewport_frozen(), w, aperture) else { return false };
    let Some(cadcraft_doc::EntityKind::Insert(ins)) = st.doc.entity(h).map(|e| &e.kind) else { return false };
    let xref = st.doc.block(&ins.block).is_some_and(|b| b.xref_path.is_some());
    let attributes = cadcraft_engine::attributes(&st.doc, h).iter().any(|a| a.editable);
    app.session.set_selection(vec![h]);
    if attributes && !xref {
        app.session.echo("Command: EATTEDIT".to_string());
        return crate::attedit::open(app, h, None);
    }
    app.session.echo("Command: REFEDIT".to_string());
    // `run` says a refusal on the command line itself.
    if app.run("refedit", serde_json::json!({ "handle": h.hex() })).is_ok() {
        app.session.set_selection(Vec::new());
    }
    true
}

#[cfg(test)]
mod hatch_pick_tests {
    use cadcraft_engine::Session;
    use cadcraft_geom::Vec2;
    use serde_json::json;

    use crate::{CadApp, Services};

    #[test]
    fn hatch_at_finds_a_hatch_under_the_cursor_only() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("rectang", &json!({ "p1": [0, 0], "p2": [10, 10] })).unwrap();
        let hx = app.session.execute("hatch", &json!({ "points": [[5, 5]], "pattern": "SOLID" })).unwrap()["handle"].as_str().unwrap().to_string();
        app.session.execute("line", &json!({ "points": [[20, 0], [30, 0]] })).unwrap();
        assert_eq!(super::hatch_at(&app, Vec2::new(5.0, 5.0), 10.0).map(|h| h.hex()), Some(hx));
        assert_eq!(super::hatch_at(&app, Vec2::new(25.0, 0.0), 10.0), None, "a line is not a hatch");
        assert_eq!(super::hatch_at(&app, Vec2::new(60.0, 60.0), 10.0), None);
    }

    /// Double-click the drawing at world point `w`, a frame at a time, as a user does.
    fn double_click(app: &mut CadApp, w: Vec2) {
        let _ = app.session.zoom_extents();
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let screen = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0)));
        let frame = |app: &mut CadApp, events: Vec<egui::Event>, time: f64| {
            app.logic(&ctx);
            let input = egui::RawInput { screen_rect: screen, events, time: Some(time), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| app.ui(ui));
            out.textures_delta.clear();
        };
        frame(app, Vec::new(), 0.0);
        let at = app.canvas.xf.unwrap().to_screen(w);
        let button =
            |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        frame(app, vec![egui::Event::PointerMoved(at)], 0.1);
        frame(app, vec![button(true), button(false)], 0.2);
        frame(app, vec![button(true), button(false)], 0.3);
        frame(app, Vec::new(), 0.4);
    }

    #[test]
    fn double_clicking_a_block_reference_edits_it_in_place() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("line", &json!({ "points": [[0, 0], [10, 10]] })).unwrap();
        let parts: Vec<String> = app.session.doc().unwrap().model.handles().iter().map(|h| h.hex()).collect();
        app.session.execute("block", &json!({ "name": "B", "base": [0, 0], "handles": parts })).unwrap();
        app.session.execute("insert", &json!({ "name": "B", "at": [0, 0] })).unwrap();
        double_click(&mut app, Vec2::new(5.0, 5.0));
        let st = app.session.state().unwrap();
        assert_eq!(st.doc.refedit.as_ref().map(|r| r.block.as_str()), Some("B"), "the block is edited in place");
        assert!(st.block_editor().is_none(), "the Block Editor stays closed");
        assert!(app.session.running.is_none(), "{:?}", app.session.running.as_ref().map(|r| r.machine.name()));
        // A second double-click while editing in place starts nothing more.
        double_click(&mut app, Vec2::new(5.0, 5.0));
        assert!(app.session.state().unwrap().block_editor().is_none());
    }

    #[test]
    fn double_clicking_a_block_reference_with_attributes_opens_the_attribute_editor() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("line", &json!({ "points": [[0, 0], [10, 10]] })).unwrap();
        app.session.execute("attdef", &json!({ "tag": "TAG", "default": "A1", "at": [0, 12], "height": 1.0 })).unwrap();
        let parts: Vec<String> = app.session.doc().unwrap().model.handles().iter().map(|h| h.hex()).collect();
        app.session.execute("block", &json!({ "name": "B", "base": [0, 0], "handles": parts })).unwrap();
        app.session.execute("insert", &json!({ "name": "B", "at": [0, 0] })).unwrap();
        double_click(&mut app, Vec2::new(5.0, 5.0));
        assert_eq!(app.ui.dialog.as_deref(), Some("attedit"));
        assert!(app.session.state().unwrap().block_editor().is_none(), "the Block Editor must stay closed");
    }

    /// On a layout's sheet (paper space) a double-click on text edits it, as in model
    /// space: the viewport switch must not take the double-click first.
    #[test]
    fn double_clicking_text_on_a_layout_sheet_starts_textedit() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("layout.set", &json!({ "name": "Layout1" })).unwrap();
        let _ = app.session.execute("pspace", &json!({}));
        app.session.execute("text", &json!({ "at": [0, 0], "text": "NOTE", "height": 5.0 })).unwrap();
        double_click(&mut app, Vec2::new(5.0, 2.0));
        assert_eq!(app.session.running.as_ref().map(|r| r.id.as_str()), Some("textedit"));
        assert!(app.session.state().unwrap().mspace.is_none(), "the double-click must not enter a viewport");
    }

    #[test]
    fn double_clicking_a_block_on_a_layout_sheet_edits_it_in_place() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("line", &json!({ "points": [[0, 0], [10, 10]] })).unwrap();
        let parts: Vec<String> = app.session.doc().unwrap().model.handles().iter().map(|h| h.hex()).collect();
        app.session.execute("block", &json!({ "name": "B", "base": [0, 0], "handles": parts })).unwrap();
        app.session.execute("layout.set", &json!({ "name": "Layout1" })).unwrap();
        let _ = app.session.execute("pspace", &json!({}));
        app.session.execute("insert", &json!({ "name": "B", "at": [0, 0] })).unwrap();
        double_click(&mut app, Vec2::new(5.0, 5.0));
        assert_eq!(app.session.state().unwrap().doc.refedit.as_ref().map(|r| r.block.as_str()), Some("B"));
    }

    #[test]
    fn double_clicking_a_hatch_opens_the_hatch_edit_dialog() {
        let mut app = CadApp::new(Session::new(), Services::default());
        app.session.execute("rectang", &json!({ "p1": [0, 0], "p2": [10, 10] })).unwrap();
        let hx = app.session.execute("hatch", &json!({ "points": [[5, 5]], "pattern": "SOLID" })).unwrap()["handle"].as_str().unwrap().to_string();
        let _ = app.session.zoom_extents();
        let ctx = egui::Context::default();
        crate::framework::install_headless(&ctx);
        let screen = Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 1000.0)));
        let frame = |app: &mut CadApp, events: Vec<egui::Event>, time: f64| {
            app.logic(&ctx);
            let input = egui::RawInput { screen_rect: screen, events, time: Some(time), ..Default::default() };
            let mut out = ctx.run_ui(input, |ui| app.ui(ui));
            out.textures_delta.clear();
        };
        frame(&mut app, Vec::new(), 0.0);
        let at = app.canvas.xf.unwrap().to_screen(Vec2::new(5.0, 5.0));
        let button =
            |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        frame(&mut app, vec![egui::Event::PointerMoved(at)], 0.1);
        frame(&mut app, vec![button(true), button(false)], 0.2);
        frame(&mut app, vec![button(true), button(false)], 0.3);
        frame(&mut app, Vec::new(), 0.4);
        assert_eq!(app.ui.dialog.as_deref(), Some("hatch"));
        assert_eq!(app.hatch_dlg.as_ref().map(|s| s.edit.iter().map(|h| h.hex()).collect::<Vec<_>>()), Some(vec![hx]));
        // The double-click (at the hatch's centre grip) only opens the dialog: no grip edit.
        assert!(app.session.running.is_none(), "{:?}", app.session.running.as_ref().map(|r| r.machine.name()));
    }
}
