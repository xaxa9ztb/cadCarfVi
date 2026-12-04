//! Block management: the Block Manager's list of the drawing's block definitions with their
//! properties and reference counts (BLOCKMANAGER), changing a definition's properties
//! (`blocks.set`), deleting a definition (`blocks.delete`, optionally erasing its references) and
//! selecting a block's references in the current space (`blocks.select`). Renaming is RENAME's
//! (`rename {table: "block"}`) and editing the objects is the Block Editor's (BEDIT).
//!
//! Every command here is reachable with JSON, so the Block Manager dialog does nothing a script
//! or an agent can't.

use std::collections::HashMap;
use std::sync::Arc;

use cadcraft_doc::{Drawing, EntityKind, EntityStore, Handle};
use cadcraft_geom::Vec3;
use serde_json::{Value, json};

use super::{library, purge, referenced_block};
use crate::cmd::{CommandSpec, bad, bool_or, has_doc, str_param};
use crate::{Result, Session};

/// Highest drawing-units code (INSUNITS) a block takes: 0 unitless … 20 parsecs.
const MAX_UNITS: u64 = 20;

pub(super) fn specs() -> Vec<CommandSpec> {
    vec![
        CommandSpec::new("blockmanager", "Block Manager...", run_manager)
            .menu(&["Draw", "Block", "Block Manager..."])
            .alias(&["bmanager", "bm"])
            .params("{} → {blocks: [{name, description, references, entities, base: [x,y,z], units, explodable, scaleUniformly, annotative, dynamic}], truncated} (the app opens the Block Manager instead)")
            .enabled(has_doc)
            .noundo(),
        CommandSpec::new("blocks.set", "Block Properties", run_set)
            .params("{name, description? (one line, up to 255 characters), base?: [x,y] or [x,y,z] (the definition's base point, in block coordinates; references keep their insertion points, so their objects shift), units?: 0..20 (INSUNITS code), explodable?: bool, scaleUniformly?: bool, annotative?: bool} → {block, changed: [property]}")
            .enabled(has_doc),
        CommandSpec::new("blocks.delete", "Delete Block", run_delete)
            .params("{name, references?: \"refuse\"|\"erase\" (default \"refuse\": a block with references is not deleted; \"erase\" erases its references in model space, the layouts and other blocks first)} → {block, erased}")
            .enabled(has_doc),
        CommandSpec::new("blocks.select", "Select Block References", run_select)
            .params("{name, add?: bool} → {block, selected}: selects the references to block `name` in the current space")
            .enabled(has_doc)
            .noundo(),
    ]
}

/// References to each block (lower-case name) in model space, the layouts and other blocks.
fn reference_counts(d: &Drawing) -> HashMap<String, usize> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    let mut count = |store: &EntityStore| {
        for e in store.iter() {
            if let Some(block) = referenced_block(e) {
                let n = counts.entry(block.to_ascii_lowercase()).or_insert(0);
                *n = n.saturating_add(1);
            }
        }
    };
    count(&d.model);
    d.layouts.iter().for_each(|l| count(&l.entities));
    d.blocks.values().for_each(|b| count(&b.entities));
    counts
}

fn run_manager(s: &mut Session, _p: &Value) -> Result<Value> {
    let d = s.doc()?;
    let counts = reference_counts(d);
    let objects = cadcraft_doc::dynblock::ObjectIndex::new(d);
    let (blocks, truncated) = library::library_blocks(d);
    let list: Vec<Value> = blocks
        .iter()
        .map(|b| {
            json!({
                "name": b.name,
                "description": b.description,
                "references": counts.get(&b.name.to_ascii_lowercase()).copied().unwrap_or(0),
                "entities": b.entities.len(),
                "base": [b.base.x, b.base.y, b.base.z],
                "units": b.units,
                "explodable": b.explodable,
                "scaleUniformly": b.scale_uniformly,
                "annotative": b.annotative,
                "dynamic": cadcraft_doc::dynblock::is_dynamic_block_in(d, &objects, &b.name),
            })
        })
        .collect();
    Ok(json!({ "blocks": list, "truncated": truncated }))
}

/// Block `name` as the drawing spells it, when command `cmd` may change it: a named block of
/// this drawing (not an xref, not anonymous), with the Block Editor closed.
fn editable(s: &Session, cmd: &str, name: &str) -> Result<String> {
    if s.state()?.block_editor().is_some() {
        return Err(bad(cmd, "close the Block Editor (BCLOSE) first"));
    }
    let name = name.trim();
    match s.doc()?.block(name) {
        None => Err(bad(cmd, format!("Block \"{name}\" not found."))),
        Some(b) if b.xref_path.is_some() => Err(bad(cmd, format!("\"{}\" is an external reference; manage it with XREF.", b.name))),
        Some(b) if b.anonymous || b.name.starts_with('*') => {
            Err(bad(cmd, format!("\"{}\" is an anonymous block made by another object; it can't be changed here.", b.name)))
        }
        Some(b) => Ok(b.name.clone()),
    }
}

fn run_set(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "blocks.set";
    let name = str_param(p, "name").ok_or_else(|| bad(CMD, "`name` is required"))?;
    let name = editable(s, CMD, name)?;
    let description = str_param(p, "description");
    if let Some(text) = description {
        super::description::check_text(CMD, text)?;
    }
    let base = match p.get("base") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let a = v.as_array().filter(|a| a.len() == 2 || a.len() == 3);
            let xyz: Option<Vec<f64>> = a.map(|a| a.iter().filter_map(Value::as_f64).filter(|x| x.is_finite()).collect());
            match xyz {
                Some(c) if c.len() == a.map_or(0, Vec::len) => Some(Vec3::new(c[0], c[1], c.get(2).copied().unwrap_or(0.0))),
                _ => return Err(bad(CMD, "`base` must be [x, y] or [x, y, z] with finite numbers")),
            }
        }
    };
    let units = match p.get("units") {
        None | Some(Value::Null) => None,
        Some(v) => Some(v.as_u64().filter(|u| *u <= MAX_UNITS).ok_or_else(|| bad(CMD, format!("`units` must be an INSUNITS code from 0 to {MAX_UNITS}")))?),
    };
    let flag = |k: &str| -> Result<Option<bool>> {
        match p.get(k) {
            None | Some(Value::Null) => Ok(None),
            Some(Value::Bool(b)) => Ok(Some(*b)),
            Some(_) => Err(bad(CMD, format!("`{k}` must be true or false"))),
        }
    };
    let (explodable, uniform, annotative) = (flag("explodable")?, flag("scaleUniformly")?, flag("annotative")?);

    let current = s.doc()?.block(&name).cloned().ok_or_else(|| bad(CMD, format!("Block \"{name}\" not found.")))?;
    let mut b = (*current).clone();
    let mut changed = Vec::new();
    if let Some(text) = description
        && b.description != text
    {
        b.description = text.to_string();
        changed.push("description");
    }
    if let Some(at) = base
        && b.base != at
    {
        b.base = at;
        changed.push("base");
    }
    if let Some(u) = units
        && u64::from(b.units) != u
    {
        b.units = u8::try_from(u).unwrap_or(0);
        changed.push("units");
    }
    if let Some(v) = explodable
        && b.explodable != v
    {
        b.explodable = v;
        changed.push("explodable");
    }
    if let Some(v) = uniform
        && b.scale_uniformly != v
    {
        b.scale_uniformly = v;
        changed.push("scaleUniformly");
    }
    if let Some(v) = annotative
        && b.annotative != v
    {
        b.annotative = v;
        changed.push("annotative");
    }
    if !changed.is_empty() {
        let doc = s.doc_mut()?;
        if let Some((_, slot)) = doc.blocks.iter_mut().find(|(k, _)| k.eq_ignore_ascii_case(&name)) {
            *slot = Arc::new(b);
        }
        s.echo(format!("Block \"{name}\": {} changed.", changed.join(", ")));
    }
    Ok(json!({ "block": name, "changed": changed }))
}

/// Erase from `store` the block references to `name`; how many were erased.
fn erase_references(store: &mut EntityStore, name: &str) -> usize {
    let hs: Vec<Handle> = store
        .iter()
        .filter(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(name)))
        .map(|e| e.handle)
        .collect();
    hs.iter().filter(|h| store.remove(**h).is_some()).count()
}

fn run_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "blocks.delete";
    let name = str_param(p, "name").ok_or_else(|| bad(CMD, "`name` is required"))?;
    let name = editable(s, CMD, name)?;
    let erase = match str_param(p, "references") {
        None => false,
        Some(r) if r.eq_ignore_ascii_case("refuse") => false,
        Some(r) if r.eq_ignore_ascii_case("erase") => true,
        Some(r) => return Err(bad(CMD, format!("`references` must be \"refuse\" or \"erase\", not `{r}`"))),
    };
    let upper = name.to_ascii_uppercase();
    // Work on a copy (the entity stores are copy-on-write), so a refusal leaves the drawing as it was.
    let mut d = s.doc()?.clone();
    let mut erased = 0usize;
    if erase {
        erased += erase_references(&mut d.model, &name);
        for l in d.layouts.iter_mut() {
            erased += erase_references(&mut l.entities, &name);
        }
        let keys: Vec<String> = d.blocks.keys().filter(|k| !k.eq_ignore_ascii_case(&name)).cloned().collect();
        for k in keys {
            let holds = d.blocks.get(&k).is_some_and(|b| b.entities.iter().any(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(&name))));
            if holds && let Some(b) = d.blocks.get_mut(&k) {
                erased += erase_references(&mut Arc::make_mut(b).entities, &name);
            }
        }
    }
    let counts = reference_counts(&d);
    let left = counts.get(&name.to_ascii_lowercase()).copied().unwrap_or(0);
    if left > 0 || purge::used_blocks(&d).contains(&upper) {
        let why = if erase {
            format!("Block \"{name}\" is still used (by a dimension style, a dimension or a multileader) and was not deleted.")
        } else {
            format!("Block \"{name}\" has {left} reference(s) and was not deleted; erase them first or pass references: \"erase\".")
        };
        return Err(bad(CMD, why));
    }
    let key = d.blocks.keys().find(|k| k.eq_ignore_ascii_case(&name)).cloned();
    if key.is_none_or(|k| d.blocks.remove(&k).is_none()) {
        return Err(bad(CMD, format!("Block \"{name}\" not found.")));
    }
    *s.doc_mut()? = d;
    // Erased references can't stay selected.
    let sel: Vec<Handle> = s.stored_selection();
    let kept: Vec<Handle> = {
        let doc = s.doc()?;
        sel.iter().copied().filter(|h| doc.entity(*h).is_some()).collect()
    };
    if kept.len() != sel.len() {
        s.set_selection(kept);
    }
    s.echo(match erased {
        0 => format!("Block \"{name}\" deleted."),
        n => format!("Block \"{name}\" deleted with {n} reference(s)."),
    });
    Ok(json!({ "block": name, "erased": erased }))
}

fn run_select(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "blocks.select";
    let name = str_param(p, "name").ok_or_else(|| bad(CMD, "`name` is required"))?.trim().to_string();
    let space = s.space();
    let frozen = s.viewport_frozen();
    let d = s.doc()?;
    let block = d.block(&name).map(|b| b.name.clone()).ok_or_else(|| bad(CMD, format!("Block \"{name}\" not found.")))?;
    let mut hs: Vec<Handle> = d
        .space(&space)
        .map(|st| {
            st.iter()
                .filter(|e| matches!(&e.kind, EntityKind::Insert(i) if i.block.eq_ignore_ascii_case(&block)))
                .filter(|e| crate::select::selectable(d, e, frozen) && d.layer(&e.common.layer).is_none_or(|l| !l.locked))
                .map(|e| e.handle)
                .collect()
        })
        .unwrap_or_default();
    let n = hs.len();
    if bool_or(p, "add", false) {
        let mut all = s.stored_selection();
        all.retain(|h| !hs.contains(h));
        all.append(&mut hs);
        s.set_selection(all);
    } else {
        s.set_selection(hs);
    }
    s.echo(format!("{n} reference(s) to block \"{block}\" selected."));
    Ok(json!({ "block": block, "selected": n }))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use crate::Session;

    /// A drawing with block `DOOR` placed twice and block `TREE` defined but not placed.
    fn session() -> Session {
        let mut s = Session::new();
        s.cmdline("line 0,0 10,0").unwrap();
        s.cmdline("").unwrap();
        let h = s.doc().unwrap().model.handles();
        let hs: Vec<String> = h.iter().map(|h| h.hex()).collect();
        s.execute("block", &json!({ "name": "DOOR", "base": [0, 0], "handles": hs, "keep": "delete" })).unwrap();
        s.execute("insert", &json!({ "name": "DOOR", "at": [0, 0] })).unwrap();
        s.execute("insert", &json!({ "name": "DOOR", "at": [20, 0] })).unwrap();
        s.cmdline("circle 0,0 1").unwrap();
        let c: Vec<String> = s.doc().unwrap().model.iter().filter(|e| matches!(e.kind, cadcraft_doc::EntityKind::Circle(_))).map(|e| e.handle.hex()).collect();
        s.execute("block", &json!({ "name": "TREE", "base": [0, 0], "handles": c, "keep": "delete" })).unwrap();
        s
    }

    fn listed<'a>(r: &'a serde_json::Value, name: &str) -> &'a serde_json::Value {
        r["blocks"].as_array().unwrap().iter().find(|b| b["name"] == name).unwrap()
    }

    #[test]
    fn manager_counts_references_per_block() {
        let mut s = session();
        let r = s.execute("blockmanager", &json!({})).unwrap();
        assert!(listed(&r, "DOOR")["references"].as_u64() > listed(&r, "TREE")["references"].as_u64());
    }

    #[test]
    fn a_block_with_references_is_kept_unless_they_are_erased() {
        let mut s = session();
        assert!(s.execute("blocks.delete", &json!({ "name": "DOOR" })).is_err());
        assert!(s.doc().unwrap().block("DOOR").is_some(), "a refused delete leaves the block");
        let r = s.execute("blocks.delete", &json!({ "name": "DOOR", "references": "erase" })).unwrap();
        assert!(r["erased"].as_u64() > Some(0));
        assert!(s.doc().unwrap().block("DOOR").is_none());
        assert!(!s.doc().unwrap().model.iter().any(|e| matches!(&e.kind, cadcraft_doc::EntityKind::Insert(i) if i.block == "DOOR")));
        s.cmdline("u").unwrap();
        assert!(s.doc().unwrap().block("DOOR").is_some(), "undo brings the block back");
    }

    #[test]
    fn an_unused_block_is_deleted() {
        let mut s = session();
        s.execute("blocks.delete", &json!({ "name": "tree" })).unwrap();
        assert!(s.doc().unwrap().block("TREE").is_none());
    }

    #[test]
    fn select_takes_only_that_blocks_references() {
        let mut s = session();
        s.execute("insert", &json!({ "name": "TREE", "at": [5, 5] })).unwrap();
        let r = s.execute("blocks.select", &json!({ "name": "DOOR" })).unwrap();
        let sel = s.stored_selection();
        assert_eq!(r["selected"].as_u64(), Some(sel.len() as u64));
        let d = s.doc().unwrap();
        assert!(sel.iter().all(|h| matches!(&d.entity(*h).unwrap().kind, cadcraft_doc::EntityKind::Insert(i) if i.block == "DOOR")));
    }

    #[test]
    fn set_changes_only_what_is_given() {
        let mut s = session();
        let r = s.execute("blocks.set", &json!({ "name": "DOOR", "base": [1, 2], "explodable": false })).unwrap();
        assert!(r["changed"].as_array().unwrap().len() == 2);
        let b = s.doc().unwrap().block("DOOR").unwrap().clone();
        assert!(b.base.x != 0.0 && !b.explodable);
        assert!(s.execute("blocks.set", &json!({ "name": "DOOR", "units": 99 })).is_err());
    }
}
