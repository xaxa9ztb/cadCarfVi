//! Additional text tools: TEXTALIGN (line texts up and space them evenly), JUSTIFYTEXT (change
//! the justification of texts without moving them), TXTEXP (explode texts into lines and
//! polylines), TCIRCLE (enclose texts in a circle, slot or rectangle) and TCOUNT (number texts in
//! order).
//!
//! Each text is measured in its own frame: the object turned back to rotation 0 about the point
//! it is placed by, so a rotated text gets a frame that follows its baseline.

use cadcraft_doc::{Circle, Common, Drawing, Entity, EntityKind, HAlign, Handle, Text, VAlign, entity_bounds, mtext_literal};
use cadcraft_geom::{Bounds2, Mat3, PolyVertex, Vec2};
use serde_json::{Value, json};

use super::helpers::{lwpoly, v3};
use super::machines::{Ask, SelectAsk, SelectRun};
use super::curves::handle_value;
use super::{CommandSpec, bad, str_param, targets};
use crate::{EngineError, Result, Session};

const MENU: &str = "Additional Tools";

pub fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("textalign", "Align Text", run_textalign)
            .menu(&["Tools", MENU, "Text", "Align Text"])
            .alias(&["ta"])
            .params(
                "{handles (TEXT, MTEXT, ATTDEF), alignTo? (handle of the text the others line up with; default the first), \
                 direction?: \"vertical\" (default: a column) | \"horizontal\" (a row), align?: \"left\" (default) | \"center\" | \"right\" \
                 (a row: left = bottom, center = middle, right = top), spacing? (a column: distance between the bottoms of successive texts; \
                 a row: gap between texts; default: spread evenly between the first and the last)} → {moved}",
            )
            .interactive(|_| {
                Ok(Box::new(SelectAsk::new(
                    "textalign",
                    "TEXTALIGN",
                    vec![
                        Ask::Object { key: "alignTo", msg: "Select text to align to <first selected>" },
                        Ask::Choice { key: "direction", msg: "Arrange texts in a", options: &[("Column", "vertical"), ("Row", "horizontal")] },
                        Ask::Choice {
                            key: "align",
                            msg: "Line texts up by their (a row: Left = bottom, Right = top)",
                            options: &[("Left", "left"), ("Center", "center"), ("Right", "right")],
                        },
                        Ask::Number { key: "spacing", msg: "Spacing <spread evenly>" },
                    ],
                )))
            }),
        CommandSpec::new("justifytext", "Justify Text", run_justifytext)
            .menu(&["Tools", MENU, "Text", "Justify Text"])
            .params(
                "{handles (TEXT, MTEXT, ATTDEF), justify: Left|Center|Right|Middle|TL|TC|TR|ML|MC|MR|BL|BC|BR} → {changed, skipped}: \
                 the texts stay where they are; aligned and fit texts are skipped",
            )
            .interactive(|_| {
                Ok(Box::new(SelectAsk::new(
                    "justifytext",
                    "JUSTIFYTEXT",
                    vec![Ask::Choice {
                        key: "justify",
                        msg: "Enter a justification option",
                        options: &[
                            ("Left", "Left"),
                            ("Center", "Center"),
                            ("Right", "Right"),
                            ("Middle", "Middle"),
                            ("TL", "TL"),
                            ("TC", "TC"),
                            ("TR", "TR"),
                            ("ML", "ML"),
                            ("MC", "MC"),
                            ("MR", "MR"),
                            ("BL", "BL"),
                            ("BC", "BC"),
                            ("BR", "BR"),
                        ],
                    }],
                )))
            }),
        CommandSpec::new("txtexp", "Explode Text", run_txtexp)
            .menu(&["Tools", MENU, "Text", "Explode Text"])
            .params("{handles (TEXT, MTEXT, ATTDEF)} → {handles}: each text becomes the lines and polylines it is drawn with")
            .interactive(|_| Ok(Box::new(SelectRun::new("txtexp", "TXTEXP")))),
        CommandSpec::new("tcircle", "Enclose Text", run_tcircle)
            .menu(&["Tools", MENU, "Text", "Enclose Text with Object"])
            .params(
                "{handles (TEXT, MTEXT, ATTDEF), shape?: \"circle\" (default) | \"slot\" | \"rectangle\", offset? (gap as a factor of the text \
                 height, 0..10, default 0.35), size?: \"variable\" (default: each fits its text) | \"constant\" (all as large as the largest)} → {handles}",
            )
            .interactive(|_| {
                Ok(Box::new(SelectAsk::new(
                    "tcircle",
                    "TCIRCLE",
                    vec![
                        Ask::Number { key: "offset", msg: "Enter distance offset factor <0.35>" },
                        Ask::Choice { key: "shape", msg: "Enclose text with", options: &[("Circle", "circle"), ("Slot", "slot"), ("Rectangle", "rectangle")] },
                        Ask::Choice { key: "size", msg: "Create circles, slots or rectangles of", options: &[("Variable", "variable"), ("Constant", "constant")] },
                    ],
                )))
            }),
        CommandSpec::new("tcount", "Number Text", run_tcount)
            .menu(&["Tools", MENU, "Text", "Auto Number"])
            .params(
                "{handles (TEXT, MTEXT), sort?: \"y\" (default: top to bottom) | \"x\" (left to right) | \"select\" (as given), start? (default 1), \
                 step? (default 1), mode?: \"overwrite\" (default) | \"prefix\" | \"suffix\" | \"replace\" (puts the number in place of `find`), \
                 find?, separator? (prefix/suffix, default \" \")} → {numbered}",
            )
            .interactive(|_| {
                Ok(Box::new(SelectAsk::new(
                    "tcount",
                    "TCOUNT",
                    vec![
                        Ask::Choice { key: "sort", msg: "Sort selected objects by", options: &[("Y", "y"), ("X", "x"), ("Select-order", "select")] },
                        Ask::Number { key: "start", msg: "Specify starting number <1>" },
                        Ask::Number { key: "step", msg: "Specify increment <1>" },
                        Ask::Choice {
                            key: "mode",
                            msg: "Placement of numbers in text",
                            options: &[("Overwrite", "overwrite"), ("Prefix", "prefix"), ("Suffix", "suffix")],
                        },
                    ],
                )))
            }),
    ]
}

// ---------------------------------------------------------------- measuring texts

/// A text measured in its own frame: `b` is its box with the text turned back to rotation 0
/// about `origin`; a point `p` of that frame is `p.rotate_about(origin, rot)` in the drawing.
struct Frame {
    origin: Vec2,
    rot: f64,
    b: Bounds2,
    height: f64,
}

impl Frame {
    fn world(&self, p: Vec2) -> Vec2 {
        p.rotate_about(self.origin, self.rot)
    }
}

/// The text inside a TEXT or ATTDEF.
fn text_of(k: &mut EntityKind) -> Option<&mut Text> {
    match k {
        EntityKind::Text(t) => Some(t),
        EntityKind::AttDef(a) => Some(&mut a.text),
        _ => None,
    }
}

fn is_text(k: &EntityKind) -> bool {
    matches!(k, EntityKind::Text(_) | EntityKind::AttDef(_) | EntityKind::MText(_))
}

fn frame(d: &Drawing, e: &Entity) -> Option<Frame> {
    let mut flat = e.clone();
    let (origin, rot, height) = if let Some(t) = text_of(&mut flat.kind) {
        let origin = t.justify_point();
        let second = t.align_pt.map(|p| p.xy()).filter(|p| matches!(t.halign, HAlign::Aligned | HAlign::Fit) && !p.near(origin, 1e-12));
        match second {
            Some(p) => {
                let rot = origin.angle_to(p);
                let back = p.rotate_about(origin, -rot);
                if let Some(a) = &mut t.align_pt {
                    (a.x, a.y) = (back.x, back.y);
                }
                (origin, rot, t.height)
            }
            None => {
                let rot = t.rotation;
                t.rotation = 0.0;
                (origin, rot, t.height)
            }
        }
    } else if let EntityKind::MText(m) = &mut flat.kind {
        let rot = m.rotation;
        m.rotation = 0.0;
        (m.insert.xy(), rot, m.height)
    } else {
        return None;
    };
    let b = entity_bounds(d, &flat, 0);
    (!b.is_empty() && rot.is_finite()).then_some(Frame { origin, rot, b, height })
}

/// Moves an object by `v`.
fn shift(e: &mut Entity, v: Vec2) {
    e.kind.transform(&Mat3::translate(v));
}

/// The texts among `hs` that can be changed (not on a locked layer), in the order given, and
/// how many were left alone because their layer is locked.
fn texts(s: &Session, hs: &[Handle]) -> Result<(Vec<Handle>, usize)> {
    let d = s.doc()?;
    let mut out = Vec::new();
    let mut locked = 0;
    for h in hs {
        let Some(e) = d.entity(*h) else { continue };
        if !is_text(&e.kind) || out.contains(h) {
            continue;
        }
        if super::curves::is_locked(s, *h) {
            locked += 1;
            continue;
        }
        out.push(*h);
    }
    Ok((out, locked))
}

fn no_texts(cmd: &str, locked: usize) -> EngineError {
    if locked > 0 { bad(cmd, format!("the {locked} text(s) selected are on locked layers")) } else { bad(cmd, "select TEXT, MTEXT or ATTDEF objects") }
}

// ---------------------------------------------------------------- TEXTALIGN

fn run_textalign(s: &mut Session, p: &Value) -> Result<Value> {
    let hs = targets(s, p)?;
    let (hs, locked) = texts(s, &hs)?;
    if hs.is_empty() {
        return Err(no_texts("textalign", locked));
    }
    let vertical = match str_param(p, "direction") {
        None | Some("vertical") => true,
        Some("horizontal") => false,
        Some(v) => return Err(bad("textalign", format!("`direction` must be \"vertical\" or \"horizontal\", got \"{v}\""))),
    };
    // 0 = left (bottom), 1 = center (middle), 2 = right (top).
    let side = match str_param(p, "align") {
        None | Some("left" | "bottom") => 0,
        Some("center" | "middle") => 1,
        Some("right" | "top") => 2,
        Some(v) => return Err(bad("textalign", format!("`align` must be left, center or right, got \"{v}\""))),
    };
    let spacing = match p.get("spacing") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_f64().filter(|x| x.is_finite() && x.abs() < 1e9).ok_or_else(|| bad("textalign", "`spacing` must be a number"))?),
    };
    let anchor = match p.get("alignTo") {
        None | Some(Value::Null) => None,
        Some(v) => Some(handle_value(v).ok_or_else(|| bad("textalign", "`alignTo` must be an object handle"))?),
    };
    let d = s.doc()?;
    let mut items: Vec<(Handle, Bounds2)> = hs.iter().filter_map(|h| d.entity(*h).map(|e| (*h, entity_bounds(d, e, 0)))).filter(|(_, b)| !b.is_empty()).collect();
    let anchor_box = match anchor {
        Some(a) => {
            let e = d.entity(a).filter(|e| is_text(&e.kind)).ok_or_else(|| bad("textalign", "`alignTo` must be a TEXT, MTEXT or ATTDEF"))?;
            entity_bounds(d, e, 0)
        }
        None => items.first().map(|(_, b)| *b).unwrap_or(Bounds2::EMPTY),
    };
    if anchor_box.is_empty() {
        return Err(bad("textalign", "the text to align to draws nothing"));
    }
    if vertical {
        // A column reads from the top down.
        items.sort_by(|a, b| b.1.center().y.total_cmp(&a.1.center().y).then(a.1.min.x.total_cmp(&b.1.min.x)));
    } else {
        items.sort_by(|a, b| a.1.center().x.total_cmp(&b.1.center().x).then(b.1.min.y.total_cmp(&a.1.min.y)));
    }
    // Across: every text lines up with the anchor's left / center / right (bottom / middle / top).
    let pick = |b: &Bounds2, horiz: bool| {
        let (lo, hi) = if horiz { (b.min.x, b.max.x) } else { (b.min.y, b.max.y) };
        [lo, (lo + hi) / 2.0, hi][side]
    };
    let target = pick(&anchor_box, vertical);
    // Along: the start (bottom of a column's texts, left of a row's) of each text.
    let n = items.len();
    let k = anchor.and_then(|a| items.iter().position(|(h, _)| *h == a)).unwrap_or(0);
    let starts: Vec<f64> = if vertical {
        let bottoms: Vec<f64> = items.iter().map(|(_, b)| b.min.y).collect();
        match spacing {
            Some(sp) => (0..n).map(|i| bottoms[k] - (i as f64 - k as f64) * sp).collect(),
            None if n > 2 => {
                let (first, last) = (bottoms[0], bottoms[n - 1]);
                (0..n).map(|i| first + (last - first) * i as f64 / (n - 1) as f64).collect()
            }
            None => bottoms,
        }
    } else {
        let widths: Vec<f64> = items.iter().map(|(_, b)| b.width()).collect();
        let lefts: Vec<f64> = items.iter().map(|(_, b)| b.min.x).collect();
        let gap = match spacing {
            Some(sp) => Some(sp),
            None if n > 2 => Some((items[n - 1].1.max.x - lefts[0] - widths.iter().sum::<f64>()) / (n - 1) as f64),
            None => None,
        };
        match gap {
            Some(g) => {
                // The anchor stays; the others follow it out to each side (evenly: from the first).
                let k = if spacing.is_some() { k } else { 0 };
                let mut out = lefts.clone();
                for i in k + 1..n {
                    out[i] = out[i - 1] + widths[i - 1] + g;
                }
                for i in (0..k).rev() {
                    out[i] = out[i + 1] - g - widths[i];
                }
                out
            }
            None => lefts,
        }
    };
    let mut moved = 0;
    let d = s.doc_mut()?;
    for (i, (h, b)) in items.iter().enumerate() {
        let v = if vertical {
            Vec2::new(target - pick(b, true), starts[i] - b.min.y)
        } else {
            Vec2::new(starts[i] - b.min.x, target - pick(b, false))
        };
        if v.x.abs() > 1e-12 || v.y.abs() > 1e-12 {
            d.modify_entity(*h, |e| shift(e, v))?;
            moved += 1;
        }
    }
    let mut r = json!({ "moved": moved });
    if locked > 0 {
        r["message"] = json!(format!("{locked} text(s) on locked layers were left alone."));
    }
    Ok(r)
}

// ---------------------------------------------------------------- JUSTIFYTEXT

/// A justification code as TEXT's (halign, valign) and as MTEXT's attachment (1–9).
fn justification(code: &str) -> Option<((HAlign, VAlign), u8)> {
    let j = super::draw::justify(code)?;
    let attach = match j {
        (HAlign::Aligned | HAlign::Fit, _) => return None,
        (HAlign::Middle, _) => 5,
        (h, v) => {
            let col = match h {
                HAlign::Center => 1,
                HAlign::Right => 2,
                _ => 0,
            };
            let row = match v {
                VAlign::Top => 0,
                VAlign::Middle => 1,
                _ => 2,
            };
            row * 3 + col + 1
        }
    };
    Some((j, attach))
}

/// Puts a TEXT's justification point at `p` with justification `j`.
fn place(t: &mut Text, (h, v): (HAlign, VAlign), p: Vec2) {
    let z = t.insert.z;
    t.halign = h;
    t.valign = v;
    t.insert = p.to3(z);
    t.align_pt = ((h, v) != (HAlign::Left, VAlign::Baseline)).then(|| p.to3(z));
}

/// `e` justified by `j` / `attach` with its text where it was; `None` for aligned and fit text.
fn rejustified(d: &Drawing, e: &Entity, j: (HAlign, VAlign), attach: u8) -> Option<Entity> {
    let before = frame(d, e)?;
    let mut out = e.clone();
    if let Some(t) = text_of(&mut out.kind) {
        if matches!(t.halign, HAlign::Aligned | HAlign::Fit) {
            return None;
        }
        let at = t.justify_point();
        place(t, j, at);
    } else if let EntityKind::MText(m) = &mut out.kind {
        m.attach = attach;
    }
    let after = frame(d, &out)?;
    // The same box, hung from the same point by another of its corners: move it back.
    let v = (before.b.min - after.b.min).rotate(before.rot);
    shift(&mut out, v);
    Some(out)
}

fn run_justifytext(s: &mut Session, p: &Value) -> Result<Value> {
    let code = str_param(p, "justify").ok_or_else(|| bad("justifytext", "`justify` is required"))?;
    let (j, attach) = justification(code).ok_or_else(|| bad("justifytext", format!("unknown justification \"{code}\" (Left, Center, Right, Middle, TL … BR)")))?;
    let hs = targets(s, p)?;
    let (hs, locked) = texts(s, &hs)?;
    if hs.is_empty() {
        return Err(no_texts("justifytext", locked));
    }
    let mut changed = 0;
    let mut skipped = 0;
    for h in hs {
        let d = s.doc()?;
        let Some(e) = d.entity(h) else { continue };
        match rejustified(d, e, j, attach) {
            Some(new) => {
                s.doc_mut()?.modify_entity(h, |e| e.kind = new.kind)?;
                changed += 1;
            }
            None => skipped += 1,
        }
    }
    let mut r = json!({ "changed": changed, "skipped": skipped });
    if skipped > 0 {
        r["message"] = json!(format!("{skipped} aligned, fit or empty text(s) were not changed."));
    }
    Ok(r)
}

// ---------------------------------------------------------------- TXTEXP

/// The lines and polylines a text is drawn with, each with the text's properties.
fn exploded(d: &Drawing, e: &Entity) -> Option<Vec<Entity>> {
    if !is_text(&e.kind) {
        return None;
    }
    let height = frame(d, e).map_or(1.0, |f| f.height);
    let tolerance = (height.abs() * 0.01).max(1e-9);
    let opts = cadcraft_render::Options { tolerance, text: true, fill: false, linetypes: false, ..Default::default() };
    let list = cadcraft_render::build_entities(d, [e], &opts);
    let mut common: Common = e.common.clone();
    common.xdata.clear();
    let mut out = Vec::new();
    for prim in list.prims.iter().filter(|p| p.kind == cadcraft_render::Kind::Polyline) {
        let mut pts = super::distinct_points(list.points(prim));
        if pts.len() < 2 {
            continue;
        }
        let kind = if pts.len() == 2 {
            EntityKind::Line(cadcraft_doc::Line { a: v3(pts[0]), b: v3(pts[1]) })
        } else {
            let closed = pts.len() > 3 && pts.first().zip(pts.last()).is_some_and(|(a, b)| a.near(*b, tolerance * 1e-3));
            if closed {
                pts.pop();
            }
            lwpoly(pts.into_iter().map(PolyVertex::new).collect(), closed)
        };
        out.push(Entity { handle: e.handle, common: common.clone(), kind });
    }
    Some(out)
}

fn run_txtexp(s: &mut Session, p: &Value) -> Result<Value> {
    let hs = targets(s, p)?;
    let (hs, locked) = texts(s, &hs)?;
    if hs.is_empty() {
        return Err(no_texts("txtexp", locked));
    }
    let made = super::modify::explode_with(s, &hs, exploded)?;
    s.set_selection(Vec::new());
    Ok(json!({ "handles": made.iter().map(|h| h.hex()).collect::<Vec<_>>() }))
}

// ---------------------------------------------------------------- TCIRCLE

fn run_tcircle(s: &mut Session, p: &Value) -> Result<Value> {
    let shape = str_param(p, "shape").unwrap_or("circle");
    if !matches!(shape, "circle" | "slot" | "rectangle") {
        return Err(bad("tcircle", format!("`shape` must be circle, slot or rectangle, got \"{shape}\"")));
    }
    let constant = match str_param(p, "size") {
        None | Some("variable") => false,
        Some("constant") => true,
        Some(v) => return Err(bad("tcircle", format!("`size` must be variable or constant, got \"{v}\""))),
    };
    let offset = match p.get("offset") {
        None | Some(Value::Null) => 0.35,
        Some(v) => v.as_f64().filter(|x| (0.0..=10.0).contains(x)).ok_or_else(|| bad("tcircle", "`offset` must be a number from 0 to 10"))?,
    };
    let hs = targets(s, p)?;
    let (hs, locked) = texts(s, &hs)?;
    let d = s.doc()?;
    let frames: Vec<(Handle, Frame)> = hs.iter().filter_map(|h| Some((*h, frame(d, d.entity(*h)?)?))).collect();
    if frames.is_empty() {
        return Err(no_texts("tcircle", locked));
    }
    let (most_w, most_h) = frames.iter().fold((0.0_f64, 0.0_f64), |(w, h), (_, f)| (w.max(f.b.width()), h.max(f.b.height())));
    let space = s.space();
    let mut made = Vec::new();
    for (h, f) in &frames {
        let (w, ht) = if constant { (most_w, most_h) } else { (f.b.width(), f.b.height()) };
        let gap = offset * f.height.abs();
        let c = f.b.center();
        let kind = match shape {
            "circle" => EntityKind::Circle(Circle { center: v3(f.world(c)), radius: 0.5 * w.hypot(ht) + gap }),
            _ => {
                let (hw, hh) = (w / 2.0 + gap, ht / 2.0 + gap);
                let (lo, hi) = (Vec2::new(c.x - hw, c.y - hh), Vec2::new(c.x + hw, c.y + hh));
                let r = hh;
                let corners: Vec<(Vec2, f64)> = if shape == "rectangle" {
                    vec![(lo, 0.0), (Vec2::new(hi.x, lo.y), 0.0), (hi, 0.0), (Vec2::new(lo.x, hi.y), 0.0)]
                } else if hw <= hh {
                    // Too short for straight sides: two half circles.
                    vec![(Vec2::new(c.x, lo.y), 1.0), (Vec2::new(c.x, hi.y), 1.0)]
                } else {
                    vec![(Vec2::new(lo.x + r, lo.y), 0.0), (Vec2::new(hi.x - r, lo.y), 1.0), (Vec2::new(hi.x - r, hi.y), 0.0), (Vec2::new(lo.x + r, hi.y), 1.0)]
                };
                lwpoly(corners.into_iter().map(|(q, bulge)| PolyVertex { bulge, ..PolyVertex::new(f.world(q)) }).collect(), true)
            }
        };
        let Some(e) = s.doc()?.entity(*h) else { continue };
        let common = Common { layer: e.common.layer.clone(), ..s.current_common() };
        made.push(s.doc_mut()?.add(&space, common, kind)?);
    }
    Ok(json!({ "handles": made.iter().map(|h| h.hex()).collect::<Vec<_>>() }))
}

// ---------------------------------------------------------------- TCOUNT

fn number_text(n: f64) -> String {
    if n.fract() == 0.0 && n.abs() < 1e15 { format!("{}", n as i64) } else { format!("{n}") }
}

fn run_tcount(s: &mut Session, p: &Value) -> Result<Value> {
    let num = |key: &str, default: f64| -> Result<f64> {
        match p.get(key) {
            None | Some(Value::Null) => Ok(default),
            Some(v) => v.as_f64().filter(|x| x.is_finite() && x.abs() < 1e12).ok_or_else(|| bad("tcount", format!("`{key}` must be a number"))),
        }
    };
    let (start, step) = (num("start", 1.0)?, num("step", 1.0)?);
    let mode = str_param(p, "mode").unwrap_or("overwrite");
    let find = str_param(p, "find").unwrap_or("");
    match mode {
        "overwrite" | "prefix" | "suffix" => {}
        "replace" if !find.is_empty() => {}
        "replace" => return Err(bad("tcount", "`find` (the text the number replaces) is required with mode \"replace\"")),
        v => return Err(bad("tcount", format!("`mode` must be overwrite, prefix, suffix or replace, got \"{v}\""))),
    }
    let sep = str_param(p, "separator").unwrap_or(" ");
    let hs = targets(s, p)?;
    let (hs, locked) = texts(s, &hs)?;
    let d = s.doc()?;
    let mut items: Vec<(Handle, Vec2)> =
        hs.iter().filter(|h| d.entity(**h).is_some_and(|e| !matches!(e.kind, EntityKind::AttDef(_)))).filter_map(|h| Some((*h, entity_bounds(d, d.entity(*h)?, 0).center()))).collect();
    if items.is_empty() {
        return Err(no_texts("tcount", locked));
    }
    match str_param(p, "sort") {
        None | Some("y") => items.sort_by(|a, b| b.1.y.total_cmp(&a.1.y).then(a.1.x.total_cmp(&b.1.x))),
        Some("x") => items.sort_by(|a, b| a.1.x.total_cmp(&b.1.x).then(b.1.y.total_cmp(&a.1.y))),
        Some("select") => {}
        Some(v) => return Err(bad("tcount", format!("`sort` must be y, x or select, got \"{v}\""))),
    }
    let n = items.len();
    let d = s.doc_mut()?;
    for (i, (h, _)) in items.into_iter().enumerate() {
        let label = number_text(start + step * i as f64);
        let apply = |old: &str, literal: &dyn Fn(&str) -> String| match mode {
            "prefix" => format!("{}{}{old}", label, literal(sep)),
            "suffix" => format!("{old}{}{}", literal(sep), label),
            "replace" => old.replace(&literal(find), &label),
            _ => label.clone(),
        };
        d.modify_entity(h, |e| match &mut e.kind {
            EntityKind::Text(t) => t.value = apply(&t.value, &|x| x.to_string()),
            EntityKind::MText(m) => m.contents = apply(&m.contents, &mtext_literal),
            _ => {}
        })?;
    }
    let mut r = json!({ "numbered": n });
    if locked > 0 {
        r["message"] = json!(format!("{locked} text(s) on locked layers were left alone."));
    }
    Ok(r)
}

#[cfg(test)]
mod tests;
