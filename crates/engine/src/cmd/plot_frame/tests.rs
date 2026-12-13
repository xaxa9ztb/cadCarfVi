use super::*;
use cadcraft_doc::{Common, Insert, Space};
use cadcraft_geom::{Vec2, Vec3};

/// A drawing whose block FRAME is a 400 x 280 rectangle, placed on layout A at (0,0), on layout B
/// at (1000,500) at half size, and not at all on layout C.
fn frames() -> Session {
    let mut s = Session::new();
    s.cmdline("line 0,0 400,0 400,280 0,280 c").unwrap();
    let handles: Vec<String> = s.doc().unwrap().model.iter().map(|e| e.handle.hex()).collect();
    s.execute("block", &json!({"name": "FRAME", "base": [0, 0], "handles": handles})).unwrap();
    let d = s.doc_mut().unwrap();
    for (name, order) in [("A", 10), ("B", 11), ("C", 12)] {
        d.layouts.push(cadcraft_doc::Layout::new(name, order));
    }
    for (layout, at, scale) in [("A", Vec3::new(0.0, 0.0, 0.0), 1.0), ("B", Vec3::new(1000.0, 500.0, 0.0), 0.5)] {
        let ins = Insert { block: "FRAME".into(), insert: at, scale: Vec3::new(scale, scale, 1.0), ..Default::default() };
        d.add(&Space::Paper(layout.into()), Common::default(), EntityKind::Insert(ins)).unwrap();
    }
    s
}

fn page(s: &Session, layout: &str) -> cadcraft_doc::PageSetup {
    s.doc().unwrap().layout(layout).unwrap().page.clone()
}

#[test]
fn each_layout_plots_the_window_its_own_frame_covers() {
    let mut s = frames();
    let before_c = page(&s, "C");
    let r = s.execute("pagesetup.blockwindow", &json!({"block": "frame", "layouts": ["A", "B", "C"]})).unwrap();
    assert_eq!(r["missing"], json!(["C"]));
    let (a, b) = (page(&s, "A"), page(&s, "B"));
    assert_eq!((a.plot_area.as_str(), b.plot_area.as_str()), ("window", "window"));
    let wa = Bounds2::new(Vec2::new(a.plot_window[0], a.plot_window[1]), Vec2::new(a.plot_window[2], a.plot_window[3]));
    let wb = Bounds2::new(Vec2::new(b.plot_window[0], b.plot_window[1]), Vec2::new(b.plot_window[2], b.plot_window[3]));
    // Each window sits on its own frame: B's is where B placed it and smaller, as B scaled it.
    assert!(wa.contains(Vec2::new(200.0, 140.0)) && !wa.contains(Vec2::new(1100.0, 570.0)));
    assert!(wb.contains(Vec2::new(1100.0, 570.0)) && !wb.contains(Vec2::new(200.0, 140.0)));
    assert!(wb.width() < wa.width() && wb.height() < wa.height());
    // A layout without the block keeps its page setup.
    assert_eq!(page(&s, "C"), before_c);
    // One undo step puts every layout back.
    s.undo().unwrap();
    assert_ne!(page(&s, "A").plot_area, "window");
}

#[test]
fn no_layout_with_the_block_is_an_error_that_changes_nothing() {
    let mut s = frames();
    let before = page(&s, "C");
    assert!(s.execute("pagesetup.blockwindow", &json!({"block": "FRAME", "layouts": ["C"]})).is_err());
    assert!(s.execute("pagesetup.blockwindow", &json!({"block": "NOPE", "layouts": "all"})).is_err());
    assert_eq!(page(&s, "C"), before);
}

#[test]
fn the_listing_names_the_layouts_that_place_each_block() {
    let mut s = frames();
    let r = s.execute("pagesetup.blockwindow", &json!({})).unwrap();
    let frame = r["blocks"].as_array().unwrap().iter().find(|b| b["name"] == "FRAME").cloned().unwrap();
    assert_eq!(frame["layouts"], json!(["A", "B"]));
}
