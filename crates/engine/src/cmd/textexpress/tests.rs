use cadcraft_doc::{Entity, EntityKind, Handle, entity_bounds};
use cadcraft_geom::Bounds2;
use serde_json::{Value, json};

use crate::{Input, Session};

fn text(s: &mut Session, at: [f64; 2], value: &str, extra: Value) -> String {
    let mut p = json!({"at": at, "text": value, "height": 2.5});
    if let (Some(p), Some(x)) = (p.as_object_mut(), extra.as_object()) {
        p.extend(x.clone());
    }
    s.execute("text", &p).unwrap()["handle"].as_str().unwrap().to_string()
}

fn entity(s: &Session, h: &str) -> Entity {
    (**s.doc().unwrap().entity(Handle::parse_hex(h).unwrap()).unwrap()).clone()
}

fn bounds(s: &Session, h: &str) -> Bounds2 {
    let d = s.doc().unwrap();
    entity_bounds(d, d.entity(Handle::parse_hex(h).unwrap()).unwrap(), 0)
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn justifytext_changes_the_justification_without_moving_the_text() {
    let mut s = Session::new();
    let plain = text(&mut s, [3.0, 4.0], "Hello", json!({}));
    let turned = text(&mut s, [20.0, 4.0], "Turned", json!({"rotation": 30}));
    let (b0, t0) = (bounds(&s, &plain), bounds(&s, &turned));
    s.execute("justifytext", &json!({"handles": [plain, turned], "justify": "MC"})).unwrap();
    for (h, before) in [(&plain, b0), (&turned, t0)] {
        let EntityKind::Text(t) = entity(&s, h).kind else { panic!("still a text") };
        assert_eq!(crate::properties::text_justify(&t), "MC");
        let after = bounds(&s, h);
        assert!(near(after.min.x, before.min.x) && near(after.min.y, before.min.y) && near(after.max.x, before.max.x), "{before:?} → {after:?}");
    }
    // The point it is placed by is now inside the text, not at its start.
    let EntityKind::Text(t) = entity(&s, &plain).kind else { panic!("still a text") };
    assert!(t.justify_point().x > 3.0 + 1e-6);
}

#[test]
fn justifytext_keeps_mtext_in_place() {
    let mut s = Session::new();
    let m = s.execute("mtext", &json!({"at": [0, 0], "text": "One\\PTwo", "height": 2})).unwrap()["handle"].as_str().unwrap().to_string();
    let before = bounds(&s, &m);
    s.execute("justifytext", &json!({"handles": [m], "justify": "BR"})).unwrap();
    let EntityKind::MText(t) = entity(&s, &m).kind else { panic!() };
    assert_eq!(t.attach, 9);
    let after = bounds(&s, &m);
    assert!(near(after.min.x, before.min.x) && near(after.max.y, before.max.y), "{before:?} → {after:?}");
}

#[test]
fn textalign_lines_a_column_up_and_spreads_it_evenly() {
    let mut s = Session::new();
    let a = text(&mut s, [0.0, 30.0], "Top", json!({}));
    let b = text(&mut s, [7.0, 21.0], "Middle", json!({}));
    let c = text(&mut s, [-4.0, 0.0], "Bottom", json!({}));
    s.execute("textalign", &json!({"handles": [a, b, c], "alignTo": a})).unwrap();
    let [ba, bb, bc] = [bounds(&s, &a), bounds(&s, &b), bounds(&s, &c)];
    assert!(near(ba.min.x, bb.min.x) && near(ba.min.x, bc.min.x), "left edges line up");
    assert!(near(ba.min.y - bb.min.y, bb.min.y - bc.min.y), "even spacing");
    assert!(near(ba.min.y, bounds(&s, &a).min.y) && ba.min.y > bc.min.y, "top stays on top");
}

#[test]
fn textalign_with_spacing_keeps_the_anchor_and_stacks_the_rest() {
    let mut s = Session::new();
    let a = text(&mut s, [0.0, 10.0], "A", json!({}));
    let b = text(&mut s, [5.0, 3.0], "B", json!({}));
    let before = bounds(&s, &a);
    s.execute("textalign", &json!({"handles": [b, a], "alignTo": a, "spacing": 4, "align": "right"})).unwrap();
    let (ba, bb) = (bounds(&s, &a), bounds(&s, &b));
    assert!(near(ba.min.y, before.min.y) && near(ba.max.x, before.max.x), "the anchor stays");
    assert!(near(ba.max.x, bb.max.x), "right edges line up");
    assert!(near(ba.min.y - bb.min.y, 4.0), "spaced as asked");
}

#[test]
fn textalign_row_aligns_bottoms_and_equalizes_gaps() {
    let mut s = Session::new();
    let hs: Vec<String> = [[0.0, 0.0], [10.0, 3.0], [40.0, -2.0]].iter().map(|p| text(&mut s, *p, "Wide", json!({}))).collect();
    s.execute("textalign", &json!({"handles": hs, "direction": "horizontal"})).unwrap();
    let b: Vec<Bounds2> = hs.iter().map(|h| bounds(&s, h)).collect();
    assert!(near(b[0].min.y, b[1].min.y) && near(b[1].min.y, b[2].min.y));
    assert!(near(b[1].min.x - b[0].max.x, b[2].min.x - b[1].max.x));
}

#[test]
fn txtexp_turns_text_into_lines_and_polylines_where_it_was() {
    let mut s = Session::new();
    let t = text(&mut s, [0.0, 0.0], "AB", json!({}));
    let before = bounds(&s, &t);
    let r = s.execute("txtexp", &json!({"handles": [t]})).unwrap();
    let d = s.doc().unwrap();
    assert!(d.entity(Handle::parse_hex(&t).unwrap()).is_none(), "the text is gone");
    let made: Vec<Handle> = r["handles"].as_array().unwrap().iter().map(|h| Handle::parse_hex(h.as_str().unwrap()).unwrap()).collect();
    assert!(!made.is_empty());
    let mut all = Bounds2::EMPTY;
    for h in made {
        let e = d.entity(h).unwrap();
        assert!(matches!(e.kind, EntityKind::Line(_) | EntityKind::LwPolyline(_)), "{:?}", e.kind);
        all = all.union(&entity_bounds(d, e, 0));
    }
    assert!(all.min.x >= before.min.x - 1e-6 && all.max.x <= before.max.x + 1e-6 && all.width() > before.width() / 2.0, "{before:?} vs {all:?}");
}

#[test]
fn tcircle_encloses_each_text() {
    let mut s = Session::new();
    let a = text(&mut s, [0.0, 0.0], "12", json!({}));
    let b = text(&mut s, [30.0, 0.0], "1234567", json!({"rotation": 45}));
    let r = s.execute("tcircle", &json!({"handles": [a, b]})).unwrap();
    assert_eq!(r["handles"].as_array().unwrap().len(), 2);
    let d = s.doc().unwrap();
    let circles: Vec<_> = d.model.iter().filter_map(|e| if let EntityKind::Circle(c) = &e.kind { Some(c.clone()) } else { None }).collect();
    for (c, h) in circles.iter().zip([&a, &b]) {
        let tb = bounds(&s, h);
        assert!(tb.center().dist(c.center.xy()) < c.radius);
        assert!(c.radius > tb.width().max(tb.height()) / 2.0 * 0.7);
    }
    // Slots and rectangles are closed polylines around the text.
    let r = s.execute("tcircle", &json!({"handles": [a], "shape": "slot"})).unwrap();
    let h = r["handles"][0].as_str().unwrap();
    let (slot, tb) = (bounds(&s, h), bounds(&s, &a));
    assert!(slot.min.x < tb.min.x && slot.max.x > tb.max.x && slot.min.y < tb.min.y && slot.max.y > tb.max.y);
}

#[test]
fn tcount_numbers_texts_from_the_top() {
    let mut s = Session::new();
    let low = text(&mut s, [0.0, 0.0], "low", json!({}));
    let high = text(&mut s, [0.0, 10.0], "high", json!({}));
    s.execute("tcount", &json!({"handles": [low, high], "mode": "prefix", "start": 5, "step": 5})).unwrap();
    let value = |h: &str| match entity(&s, h).kind {
        EntityKind::Text(t) => t.value,
        _ => String::new(),
    };
    assert_eq!(value(&high), "5 high");
    assert_eq!(value(&low), "10 low");
}

#[test]
fn tcircle_runs_from_the_prompts() {
    let mut s = Session::new();
    let a = text(&mut s, [0.0, 0.0], "7", json!({}));
    s.set_selection(vec![Handle::parse_hex(&a).unwrap()]);
    s.start("tcircle").unwrap();
    s.input(Input::Enter).unwrap();
    s.input(Input::Keyword("Rectangle".into())).unwrap();
    s.input(Input::Enter).unwrap();
    let d = s.doc().unwrap();
    assert!(d.model.iter().any(|e| matches!(&e.kind, EntityKind::LwPolyline(p) if p.closed && p.vertices.len() == 4)));
}
