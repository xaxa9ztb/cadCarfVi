//! A layout's plot window taken from a block it places on its sheet, such as a title block or a
//! drawing frame: pick the block once and every chosen layout plots the window its own reference
//! to that block covers (`pagesetup.blockwindow`, the Page Setup Manager's "Window from block").

use cadcraft_doc::{Drawing, EntityKind, Layout};
use cadcraft_geom::Bounds2;
use serde_json::{Value, json};

use super::{CommandSpec, bad, str_param};
use crate::{Result, Session};

pub fn specs() -> Vec<CommandSpec> {
    vec![CommandSpec::new("pagesetup.blockwindow", "Plot Window from Block", run).params(
        "{block?: block name (a dynamic block's own name also matches its references), layouts?: [layout] | \"all\" (default: the current layout)}: each layout's page setup plots the window its reference to the block covers (plotArea window); layouts without one are listed in `missing` and keep their page setup. Without `block`: the blocks placed on layouts, with the layouts that place each",
    )]
}

/// The name a reference shows for its block: a dynamic block's own name for its anonymous copies.
fn block_name(d: &Drawing, e: &cadcraft_doc::Entity) -> Option<String> {
    let EntityKind::Insert(ins) = &e.kind else { return None };
    if ins.block.starts_with('*')
        && let Some(r) = cadcraft_doc::dynblock::reference(d, e.handle)
    {
        return Some(r.definition);
    }
    Some(d.block(&ins.block).map_or_else(|| ins.block.clone(), |b| b.name.clone()))
}

fn usable(b: &Bounds2) -> bool {
    b.min.is_finite() && b.max.is_finite() && b.width() > 1e-9 && b.height() > 1e-9
}

/// The window `layout`'s references to `block` cover: the largest one when the sheet places it
/// more than once, `None` when it places none (or only empty ones).
pub fn block_window(d: &Drawing, layout: &Layout, block: &str) -> Option<Bounds2> {
    layout
        .entities
        .iter()
        .filter(|e| block_name(d, e).is_some_and(|n| n.eq_ignore_ascii_case(block)))
        .map(|e| cadcraft_doc::entity_bounds(d, e, 0))
        .filter(usable)
        .max_by(|a, b| (a.width() * a.height()).total_cmp(&(b.width() * b.height())))
}

/// The blocks placed on the drawing's layouts (named blocks only, sorted without case), each with
/// the layouts that place it, in tab order.
pub fn layout_blocks(d: &Drawing) -> Vec<(String, Vec<String>)> {
    let mut layouts: Vec<&Layout> = d.layouts.iter().collect();
    layouts.sort_by_key(|l| l.tab_order);
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for l in layouts {
        for e in l.entities.iter() {
            let Some(name) = block_name(d, e).filter(|n| !n.starts_with('*')) else { continue };
            match out.iter_mut().find(|(n, _)| n.eq_ignore_ascii_case(&name)) {
                Some((_, ls)) if ls.last() != Some(&l.name) => ls.push(l.name.clone()),
                Some(_) => {}
                None => out.push((name, vec![l.name.clone()])),
            }
        }
    }
    out.sort_by_key(|(n, _)| n.to_lowercase());
    out
}

fn run(s: &mut Session, p: &Value) -> Result<Value> {
    let cmd = "pagesetup.blockwindow";
    let d = s.doc()?;
    let Some(block) = str_param(p, "block") else {
        if p.get("layouts").is_some() {
            return Err(bad(cmd, "`layouts` goes with `block`"));
        }
        let blocks: Vec<Value> = layout_blocks(d).into_iter().map(|(name, layouts)| json!({ "name": name, "layouts": layouts })).collect();
        return Ok(json!({ "blocks": blocks }));
    };
    let names: Vec<String> = match p.get("layouts") {
        None | Some(Value::Null) => {
            let current = s.space().layout().map(str::to_string);
            vec![current.ok_or_else(|| bad(cmd, "pass `layouts`: Model has no page setup window from a block"))?]
        }
        Some(Value::String(a)) if a.eq_ignore_ascii_case("all") => {
            let mut ls: Vec<&Layout> = d.layouts.iter().collect();
            ls.sort_by_key(|l| l.tab_order);
            ls.iter().map(|l| l.name.clone()).collect()
        }
        Some(Value::Array(a)) => a
            .iter()
            .map(|n| {
                let n = n.as_str().ok_or_else(|| bad(cmd, "`layouts` must be a list of layout names or \"all\""))?;
                d.layout(n).map(|l| l.name.clone()).ok_or_else(|| bad(cmd, format!("no layout `{n}`")))
            })
            .collect::<Result<_>>()?,
        _ => return Err(bad(cmd, "`layouts` must be a list of layout names or \"all\"")),
    };
    if names.is_empty() {
        return Err(bad(cmd, "no layouts chosen"));
    }
    let mut found = Vec::new();
    let mut missing = Vec::new();
    for name in &names {
        match d.layout(name).and_then(|l| block_window(d, l, block)) {
            Some(w) => found.push((name.clone(), w)),
            None => missing.push(name.clone()),
        }
    }
    if found.is_empty() {
        return Err(bad(cmd, format!("none of the chosen layouts places block `{block}`: their page setups are unchanged")));
    }
    let mut changed = false;
    let doc = s.doc_mut()?;
    for (name, w) in &found {
        if let Some(l) = doc.layouts.iter_mut().find(|l| l.name == *name) {
            let window = [w.min.x, w.min.y, w.max.x, w.max.y];
            if l.page.plot_area != "window" || l.page.plot_window != window {
                l.page.plot_area = "window".into();
                l.page.plot_window = window;
                changed = true;
            }
        }
    }
    if changed {
        s.touch();
    }
    let applied: Vec<Value> = found.iter().map(|(n, w)| json!({ "layout": n, "window": [[w.min.x, w.min.y], [w.max.x, w.max.y]] })).collect();
    Ok(json!({ "block": block, "applied": applied, "missing": missing }))
}

#[cfg(test)]
mod tests;
