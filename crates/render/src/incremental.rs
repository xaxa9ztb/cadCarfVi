//! Model-space display lists rebuilt only where the drawing changed.
//!
//! Every edit used to rebuild the whole list: drawing one line in a 7,600-object drawing froze the
//! canvas for about 200 ms while every object was drawn again. A [`BuildCache`] keeps, for each
//! chunk of the model-space entity store ([`cadcraft_doc::EntityStore::chunk_slices`]), the list
//! built for it and where each of its objects' primitives lie. The next build reuses a chunk the
//! store still shares and, in a chunk that changed, copies the primitives of every object that is
//! still the same `Arc` there; only new and changed objects are drawn again.
//!
//! What it reuses is drawn exactly as a full build would draw it: the cache is dropped and every
//! object drawn again whenever anything besides the model-space objects that a model-space
//! object draws from changed ([`Drawing::draws_model_like`]), or the options did. The cache holds
//! a copy of the entity store it was built from (a copy of chunk pointers), so the chunks and
//! objects it compares by address stay alive, their addresses cannot be reused by others, and an
//! edit of the drawing, even in place, copies the chunk and the object it changes. It holds the
//! rest of the drawing apart, not the drawing itself, which stays editable in place. A list near the build's budgets
//! ([`MAX_DISPLAY_POINTS`], [`MAX_DISPLAY_PRIMS`], [`MAX_BLOCK_EXPANSION`], [`MAX_DASH_ELEMENTS`]),
//! where what one object draws can depend on what the others spent, is built the usual way.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

use super::display::{DisplayList, Kind};
use super::draw::entity;
use super::pipeline::{style_table, top_ctx, with_point_view};
use super::{
    Bounds2, Builder, Drawing, Entity, Fade, MAX_BLOCK_EXPANSION, MAX_DASH_ELEMENTS, MAX_DISPLAY_POINTS, MAX_DISPLAY_PRIMS, Mat3, Options, Space,
    point,
};

/// What a [`build_cached`] keeps between builds (empty until the first).
#[derive(Default)]
pub struct BuildCache {
    inner: Option<Inner>,
    /// How the last build went, for the canvas's performance counters and the tests.
    pub last: Reuse,
}

/// How much of the last [`build_cached`] list was reused.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reuse {
    /// Objects drawn again.
    pub drawn: usize,
    /// Objects whose primitives were copied from the previous list.
    pub reused: usize,
    /// The list was built the usual way, without the cache (a layout, plot styles, a list near
    /// the budgets, a cancelled build).
    pub full: bool,
}

impl BuildCache {
    /// Forget what was built (a new font folder changes how text is drawn).
    pub fn clear(&mut self) {
        self.inner = None;
    }
}

struct Inner {
    /// The drawing built from, without its model-space objects (they are in `model`).
    tables: Drawing,
    model: cadcraft_doc::EntityStore,
    opts: Options,
    parts: Vec<Part>,
    /// The list last handed out: each part's serial and where it ended there (primitives, points,
    /// triangle corners, images). The next build into that list keeps the parts that did not
    /// change at its start and rewrites it from the first that did.
    joined: Vec<(u64, [usize; 4])>,
}

/// Numbers parts as they are made: a part kept whole keeps its number.
static NEXT_PART: AtomicU64 = AtomicU64::new(1);

/// The list of one store chunk and where each of its objects' primitives end.
struct Part {
    serial: u64,
    key: usize,
    list: DisplayList,
    spans: Vec<Span>,
}

/// One object's share of a [`Part`]: the ends of its primitives, points, triangle corners and
/// images (exclusive; it starts where the previous object ends), what it spent of the build's
/// budgets and the box round what it drew.
#[derive(Clone, Copy)]
struct Span {
    ent: usize,
    prims: u32,
    verts: u32,
    tris: u32,
    images: u32,
    expanded: usize,
    dashes: usize,
    undashed: usize,
    truncated: bool,
    bounds: Bounds2,
}

/// [`crate::build`] for the screen, reusing what `cache` kept from the previous build. Model
/// space without a plot style table goes through the cache; anything else is built the usual way.
pub fn build_cached(d: &Drawing, space: &Space, opts: &Options, cache: &mut BuildCache) -> DisplayList {
    let mut list = DisplayList::default();
    build_cached_into(d, space, opts, cache, &mut list);
    list
}

/// [`build_cached`] into `list`, the list the last build with `cache` made (or any other list,
/// which is then replaced): the primitives at its start that the build did not change stay where
/// they are, and the rest is written again. Returns where the list changed: the index of its
/// first primitive that is not as it was (0 when it is a new list).
pub fn build_cached_into(d: &Drawing, space: &Space, opts: &Options, cache: &mut BuildCache, list: &mut DisplayList) -> usize {
    if *space != Space::Model || style_table(d, space, opts, false).is_some() || opts.cancelled() {
        cache.clear();
        cache.last = Reuse { full: true, ..Reuse::default() };
        *list = crate::build(d, space, opts);
        return 0;
    }
    let opts = with_point_view(d, space, opts);
    let old = cache.inner.take().filter(|i| same_options(d, &i.opts, &opts) && i.tables.draws_model_like(d));
    let joined = old.as_ref().map(|i| i.joined.clone()).unwrap_or_default();
    if let Some((mut inner, reuse)) = build_parts(d, &opts, old).filter(|_| !opts.cancelled())
        && let Some((from, joined)) = join_into(&inner.parts, &joined, list)
    {
        inner.joined = joined;
        cache.inner = Some(inner);
        cache.last = reuse;
        return from;
    }
    cache.last = Reuse { full: true, ..Reuse::default() };
    *list = crate::build(d, space, &opts);
    0
}

/// A [`build_cached`] done a slice at a time ([`SteppedBuild::step`]), for a caller without
/// threads (the web build): each slice draws objects until it runs out of time, so the window
/// stays responsive while a large drawing is drawn for a new view.
pub struct SteppedBuild {
    doc: Arc<Drawing>,
    space: Space,
    opts: Options,
    cache: BuildCache,
    /// `None` when the list is built the usual way, in one step (see [`build_cached`]).
    plan: Option<Plan>,
    pieces: Vec<(DisplayList, usize)>,
}

/// Objects [`SteppedBuild::step`] draws between two looks at the clock.
const DRAWN_PER_ASK: usize = 16;

impl SteppedBuild {
    /// A build of `doc`'s `space` with `opts`, reusing what `cache` kept (as [`build_cached`]).
    pub fn new(doc: Arc<Drawing>, space: Space, opts: &Options, mut cache: BuildCache) -> Self {
        let cached = space == Space::Model && style_table(&doc, &space, opts, false).is_none();
        let opts = if cached { with_point_view(&doc, &space, opts) } else { opts.clone() };
        let plan = cached
            .then(|| cache.inner.take().filter(|i| same_options(&doc, &i.opts, &opts) && i.tables.draws_model_like(&doc)))
            .map(|old| plan(&doc, old));
        if !cached {
            cache.clear();
        }
        SteppedBuild { doc, space, opts, cache, plan, pieces: Vec::new() }
    }

    /// The options the build draws with.
    pub fn options(&self) -> &Options {
        &self.opts
    }

    /// Objects still to draw, and how many there are in all.
    pub fn progress(&self) -> (usize, usize) {
        self.plan.as_ref().map_or((0, 0), |p| (p.to_draw.len().saturating_sub(self.pieces.len()), p.to_draw.len()))
    }

    /// Draw on until `out_of_time` says to stop (it is asked every few objects; at least one
    /// batch is drawn), or the build is done: then the list, with the cache for the next build.
    pub fn step(&mut self, out_of_time: &dyn Fn() -> bool) -> Option<(DisplayList, BuildCache)> {
        if let Some(plan) = &self.plan {
            while self.pieces.len() < plan.to_draw.len() {
                let from = self.pieces.len();
                let ents: Vec<&Entity> = plan.to_draw.iter().skip(from).take(DRAWN_PER_ASK).map(|e| &**e).collect();
                self.pieces.extend(draw_each(&self.doc, &self.opts, &ents));
                if self.pieces.len() < plan.to_draw.len() && out_of_time() {
                    return None;
                }
            }
        }
        let mut cache = std::mem::take(&mut self.cache);
        let mut list = DisplayList::default();
        let built = self.plan.take().and_then(|plan| finish(&self.doc, &self.opts, plan, std::mem::take(&mut self.pieces)));
        match built {
            Some((mut inner, reuse)) => {
                if let Some((_, joined)) = join_into(&inner.parts, &[], &mut list) {
                    inner.joined = joined;
                    cache.inner = Some(inner);
                    cache.last = reuse;
                    return Some((list, cache));
                }
                cache.clear();
            }
            None => cache.clear(),
        }
        cache.last = Reuse { full: true, ..Reuse::default() };
        Some((crate::build(&self.doc, &self.space, &self.opts), cache))
    }
}

/// Whether two builds' options draw model-space objects the same. The view height only counts
/// while points are sized relative to it.
fn same_options(d: &Drawing, a: &Options, b: &Options) -> bool {
    let relative = d.header.f64("PDSIZE", 0.0) <= 0.0 && point::sized(d.header.i64("PDMODE", 0));
    a.tolerance.to_bits() == b.tolerance.to_bits()
        && a.min_dash.to_bits() == b.min_dash.to_bits()
        && a.text == b.text
        && a.linetypes == b.linetypes
        && a.fill == b.fill
        && a.lineweights == b.lineweights
        && a.view == b.view
        && a.transparency == b.transparency
        && a.on_screen == b.on_screen
        && a.skip_viewport == b.skip_viewport
        && (!relative || a.view_height.to_bits() == b.view_height.to_bits())
}

/// Where an object of the new store gets its primitives from.
#[derive(Clone, Copy)]
enum Source {
    /// The span at this index of this old part.
    Old(usize, usize),
    /// The piece at this index of the objects drawn again.
    New(usize),
}

/// The parts of the new list: chunks the store still shares are taken whole, others are put
/// together from copied and newly drawn objects. `None` when the list would come near the
/// build's budgets.
fn build_parts(d: &Drawing, opts: &Options, old: Option<Inner>) -> Option<(Inner, Reuse)> {
    let plan = plan(d, old);
    let ents: Vec<&Entity> = plan.to_draw.iter().map(|e| &**e).collect();
    let pieces = draw_all(d, opts, &ents)?;
    finish(d, opts, plan, pieces)
}

/// What [`plan`] found: the old parts to take whole or copy from, and the objects to draw again.
struct Plan {
    /// The old store, alive until the new parts are made: while it is, an address the old parts
    /// recorded can only belong to the same chunk or object.
    _old_model: Option<cadcraft_doc::EntityStore>,
    old_parts: Vec<Option<Part>>,
    /// For each chunk of the new store: its old part, when the store still shares the chunk.
    whole: Vec<Option<Part>>,
    /// For each chunk not taken whole: where each of its objects comes from.
    plans: Vec<Option<Vec<Source>>>,
    to_draw: Vec<Arc<Entity>>,
    reuse: Reuse,
}

fn plan(d: &Drawing, old: Option<Inner>) -> Plan {
    let (old_model, mut old_parts): (Option<cadcraft_doc::EntityStore>, Vec<Option<Part>>) = match old {
        Some(Inner { model, parts, .. }) => (Some(model), parts.into_iter().map(Some).collect()),
        None => (None, Vec::new()),
    };
    let by_key: HashMap<usize, usize> = old_parts.iter().enumerate().filter_map(|(i, p)| Some((p.as_ref()?.key, i))).collect();
    let chunks: Vec<(usize, &[Arc<Entity>])> = d.model.chunk_slices().collect();
    // Chunks still shared come over whole; the objects of the others are looked up among the
    // old parts that are not.
    let whole: Vec<Option<Part>> = chunks.iter().map(|(key, _)| by_key.get(key).and_then(|i| old_parts.get_mut(*i)?.take())).collect();
    let mut old_spans: HashMap<usize, (usize, usize)> = HashMap::new();
    for (pi, part) in old_parts.iter().enumerate() {
        for (si, s) in part.iter().flat_map(|p| p.spans.iter().enumerate()) {
            old_spans.insert(s.ent, (pi, si));
        }
    }
    let mut to_draw: Vec<Arc<Entity>> = Vec::new();
    let mut plans: Vec<Option<Vec<Source>>> = Vec::with_capacity(chunks.len());
    let mut reuse = Reuse::default();
    for ((_, items), kept) in chunks.iter().zip(&whole) {
        if let Some(p) = kept {
            reuse.reused += p.spans.len();
            plans.push(None);
            continue;
        }
        let plan = items
            .iter()
            .map(|e| match old_spans.get(&(Arc::as_ptr(e) as usize)) {
                Some(&(pi, si)) => {
                    reuse.reused += 1;
                    Source::Old(pi, si)
                }
                None => {
                    to_draw.push(Arc::clone(e));
                    Source::New(to_draw.len() - 1)
                }
            })
            .collect();
        plans.push(Some(plan));
    }
    reuse.drawn = to_draw.len();
    Plan { _old_model: old_model, old_parts, whole, plans, to_draw, reuse }
}

/// The parts of the new list from `plan` and `pieces`, the objects it drew again.
fn finish(d: &Drawing, opts: &Options, plan: Plan, pieces: Vec<(DisplayList, usize)>) -> Option<(Inner, Reuse)> {
    if !pieces.iter().all(|(l, _)| l.pens.is_empty() && l.texts.is_empty() && l.prim_layers.is_empty()) {
        return None;
    }
    let Plan { _old_model, old_parts, mut whole, plans, reuse, .. } = plan;
    let chunks: Vec<(usize, &[Arc<Entity>])> = d.model.chunk_slices().collect();
    let mut parts = Vec::with_capacity(chunks.len());
    for (((key, items), kept), plan) in chunks.iter().zip(whole.iter_mut()).zip(plans) {
        if let Some(p) = kept.take() {
            parts.push(p);
            continue;
        }
        let serial = NEXT_PART.fetch_add(1, Ordering::Relaxed);
        let mut part = Part { serial, key: *key, list: DisplayList::default(), spans: Vec::with_capacity(items.len()) };
        for (e, src) in items.iter().zip(plan.unwrap_or_default()) {
            let ent = Arc::as_ptr(e) as usize;
            match src {
                Source::Old(pi, si) => {
                    let from = old_parts.get(pi).and_then(Option::as_ref)?;
                    copy_span(&mut part, from, si, ent)?;
                }
                Source::New(i) => {
                    let (piece, dashes) = pieces.get(i)?;
                    push_piece(&mut part, piece, *dashes, ent)?;
                }
            }
        }
        parts.push(part);
    }
    // Near a budget, what an object draws may depend on what the others spent: build as usual.
    let (mut points, mut prims, mut expanded, mut dashes) = (0usize, 0usize, 0usize, 0usize);
    for p in &parts {
        points = points.saturating_add(p.list.verts.len()).saturating_add(p.list.tris.len());
        prims = prims.saturating_add(p.list.prims.len());
        for s in &p.spans {
            expanded = expanded.saturating_add(s.expanded);
            dashes = dashes.saturating_add(s.dashes);
        }
    }
    if points >= MAX_DISPLAY_POINTS / 2 || prims >= MAX_DISPLAY_PRIMS / 2 || expanded >= MAX_BLOCK_EXPANSION / 2 || dashes >= MAX_DASH_ELEMENTS / 2 {
        return None;
    }
    let mut tables = d.clone();
    let model = std::mem::take(&mut tables.model);
    Some((Inner { tables, model, opts: opts.clone(), parts, joined: Vec::new() }, reuse))
}

/// Draw each of `ents` into a list of its own, with the dash pattern elements it laid out.
/// `None` when one drew something only plots carry (a plot style's pens, plotted text, layers).
fn draw_all(d: &Drawing, opts: &Options, ents: &[&Entity]) -> Option<Vec<(DisplayList, usize)>> {
    let pieces = draw_each(d, opts, ents);
    pieces.iter().all(|(l, _)| l.pens.is_empty() && l.texts.is_empty() && l.prim_layers.is_empty()).then_some(pieces)
}

/// Each of `ents` drawn into a list of its own, with the dash pattern elements it laid out.
fn draw_each(d: &Drawing, opts: &Options, ents: &[&Entity]) -> Vec<(DisplayList, usize)> {
    let loops = std::sync::OnceLock::new();
    let fade = Fade::of(d);
    let one = |e: &Entity| {
        let (points, prims, dashes) = (AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0));
        let mut b = Builder {
            list: DisplayList::default(),
            opts,
            plotting: false,
            styles: None,
            named: None,
            shared_budget: None,
            transparency: 0,
            points: &points,
            max_points: MAX_DISPLAY_POINTS,
            prims: &prims,
            max_prims: MAX_DISPLAY_PRIMS,
            dashes: &dashes,
            max_dashes: MAX_DASH_ELEMENTS,
            loops: &loops,
            fade: fade.as_ref(),
        };
        entity(&mut b, &top_ctx(d, Mat3::IDENTITY, e.handle, &[], &[]), e);
        (b.list, dashes.load(Ordering::Relaxed))
    };
    #[cfg(not(target_arch = "wasm32"))]
    let pieces: Vec<(DisplayList, usize)> = {
        use rayon::prelude::*;
        ents.par_iter().map(|e| one(e)).collect()
    };
    #[cfg(target_arch = "wasm32")]
    let pieces: Vec<(DisplayList, usize)> = ents.iter().map(|e| one(e)).collect();
    pieces
}

/// The span `ent` ends with once `part` holds its primitives.
fn close_span(part: &DisplayList, ent: usize, expanded: usize, dashes: usize, undashed: usize, truncated: bool, bounds: Bounds2) -> Option<Span> {
    Some(Span {
        ent,
        prims: u32::try_from(part.prims.len()).ok()?,
        verts: u32::try_from(part.verts.len()).ok()?,
        tris: u32::try_from(part.tris.len()).ok()?,
        images: u32::try_from(part.images.len()).ok()?,
        expanded,
        dashes,
        undashed,
        truncated,
        bounds,
    })
}

/// Append a newly drawn object to `part`.
fn push_piece(part: &mut Part, piece: &DisplayList, dashes: usize, ent: usize) -> Option<()> {
    let (expanded, undashed, truncated, bounds) = (piece.expanded, piece.undashed, piece.truncated, piece.bounds);
    append_prims(&mut part.list, piece, (0, piece.prims.len()), (0, 0, 0))?;
    part.list.verts.extend_from_slice(&piece.verts);
    part.list.tris.extend_from_slice(&piece.tris);
    part.list.images.extend(piece.images.iter().cloned());
    part.spans.push(close_span(&part.list, ent, expanded, dashes, undashed, truncated, bounds)?);
    Some(())
}

/// Copy span `si` of the old part `from` (the object `ent`) to the end of `part`.
fn copy_span(part: &mut Part, from: &Part, si: usize, ent: usize) -> Option<()> {
    let s = *from.spans.get(si)?;
    let start = si.checked_sub(1).and_then(|i| from.spans.get(i)).map_or((0, 0, 0, 0), |p| (p.prims, p.verts, p.tris, p.images));
    let src = &from.list;
    let (p0, v0, t0, i0) = (start.0 as usize, start.1 as usize, start.2 as usize, start.3 as usize);
    append_prims(&mut part.list, src, (p0, s.prims as usize), (v0, t0, i0))?;
    part.list.verts.extend_from_slice(src.verts.get(v0..s.verts as usize)?);
    part.list.tris.extend_from_slice(src.tris.get(t0..s.tris as usize)?);
    part.list.images.extend(src.images.get(i0..s.images as usize)?.iter().cloned());
    part.spans.push(close_span(&part.list, ent, s.expanded, s.dashes, s.undashed, s.truncated, s.bounds)?);
    Some(())
}

/// Append `src.prims[range]` to `dst`, moving their starts from where their points begin in `src`
/// (`base`: points, triangle corners, images) to the ends of `dst`'s arrays. Call before the
/// points are appended.
fn append_prims(dst: &mut DisplayList, src: &DisplayList, range: (usize, usize), base: (usize, usize, usize)) -> Option<()> {
    let verts = i64::try_from(dst.verts.len()).ok()? - i64::try_from(base.0).ok()?;
    let tris = i64::try_from(dst.tris.len()).ok()? - i64::try_from(base.1).ok()?;
    let images = i64::try_from(dst.images.len()).ok()? - i64::try_from(base.2).ok()?;
    let shift = |v: u32, by: i64| u32::try_from(i64::from(v) + by).ok();
    for p in src.prims.get(range.0..range.1)? {
        let mut p = *p;
        p.start = shift(p.start, if matches!(p.kind, Kind::Tris | Kind::Mask) { tris } else { verts })?;
        if let Kind::Image { index } = &mut p.kind {
            *index = shift(*index, images)?;
        }
        dst.prims.push(p);
    }
    Some(())
}

/// Write `parts` into `list`, the list `joined` describes (else a list to replace): the parts at
/// its start that are the same as there stay, the others are written after them. Returns the
/// index of the first primitive written and where each part ends now.
fn join_into(parts: &[Part], joined: &[(u64, [usize; 4])], list: &mut DisplayList) -> Option<(usize, Vec<(u64, [usize; 4])>)> {
    let ends = |l: &DisplayList| [l.prims.len(), l.verts.len(), l.tris.len(), l.images.len()];
    let mut kept = 0;
    if joined.last().map_or(list.prims.is_empty() && list.verts.is_empty() && list.tris.is_empty(), |(_, e)| *e == ends(list)) {
        kept = parts.iter().zip(joined).take_while(|(p, (serial, _))| p.serial == *serial).count();
    }
    let base = kept.checked_sub(1).and_then(|i| joined.get(i)).map_or([0; 4], |(_, e)| *e);
    if kept == 0 {
        *list = DisplayList::default();
    } else {
        list.prims.truncate(base[0]);
        list.verts.truncate(base[1]);
        list.tris.truncate(base[2]);
        list.images.truncate(base[3]);
    }
    let mut out: Vec<(u64, [usize; 4])> = joined.get(..kept)?.to_vec();
    let rest = parts.get(kept..)?;
    list.prims.reserve(rest.iter().map(|p| p.list.prims.len()).sum());
    list.verts.reserve(rest.iter().map(|p| p.list.verts.len()).sum());
    list.tris.reserve(rest.iter().map(|p| p.list.tris.len()).sum());
    for p in rest {
        append_prims(list, &p.list, (0, p.list.prims.len()), (0, 0, 0))?;
        list.verts.extend_from_slice(&p.list.verts);
        list.tris.extend_from_slice(&p.list.tris);
        list.images.extend(p.list.images.iter().cloned());
        out.push((p.serial, ends(list)));
    }
    // What the whole list says of itself comes from every part, kept or written.
    (list.bounds, list.expanded, list.undashed, list.truncated) = (Bounds2::EMPTY, 0, 0, false);
    for s in parts.iter().flat_map(|p| &p.spans) {
        list.bounds = list.bounds.union(&s.bounds);
        list.expanded = list.expanded.saturating_add(s.expanded);
        list.undashed = list.undashed.saturating_add(s.undashed);
        list.truncated |= s.truncated;
    }
    Some((base[0], out))
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
    use super::*;
    use cadcraft_doc::{Circle, Common, EntityKind, Handle, Line, Text};
    use cadcraft_geom::Vec3;

    /// More objects than one store chunk holds, of a few kinds, and the handle of the first.
    fn drawing() -> (Drawing, Handle) {
        let mut d = Drawing::new_imperial();
        let line = |i: f64| EntityKind::Line(Line { a: Vec3::new(i, 0.0, 0.0), b: Vec3::new(i + 0.5, 3.0, 0.0) });
        let first = d.add(&Space::Model, Common::default(), line(0.0)).unwrap();
        for i in 1..2500 {
            d.add(&Space::Model, Common::default(), line(f64::from(i))).unwrap();
        }
        d.add(&Space::Model, Common::default(), EntityKind::Circle(Circle { center: Vec3::new(5.0, 5.0, 0.0), radius: 2.0 })).unwrap();
        let text = Text {
            insert: Vec3::new(0.0, 8.0, 0.0),
            align_pt: None,
            height: 1.0,
            value: "CAD".into(),
            rotation: 0.0,
            width_factor: 1.0,
            oblique: 0.0,
            style: "Standard".into(),
            halign: Default::default(),
            valign: Default::default(),
            backwards: false,
            upside_down: false,
        };
        d.add(&Space::Model, Common::default(), EntityKind::Text(text)).unwrap();
        (d, first)
    }

    fn opts() -> Options {
        Options { tolerance: 0.01, min_dash: 0.02, on_screen: true, ..Options::default() }
    }

    /// The cached build of `d` is the list a full build makes; how much it drew again.
    fn check(d: &Arc<Drawing>, cache: &mut BuildCache) -> Reuse {
        let cached = build_cached(d, &Space::Model, &opts(), cache);
        let full = crate::build(d, &Space::Model, &opts());
        assert_eq!(cached.prims, full.prims);
        assert_eq!(cached.verts, full.verts);
        assert_eq!(cached.tris, full.tris);
        assert_eq!(cached.bounds, full.bounds);
        assert_eq!((cached.truncated, cached.undashed, cached.expanded), (full.truncated, full.undashed, full.expanded));
        cache.last
    }

    #[test]
    fn an_edit_redraws_only_the_objects_it_changed() {
        let (d, first) = drawing();
        let total = d.model.len();
        let mut cache = BuildCache::default();
        let start = Arc::new(d);
        assert_eq!(check(&start, &mut cache).drawn, total);
        let edits: [(&str, fn(&mut Drawing, Handle)); 5] = [
            ("a new line", |d, _| {
                d.add(&Space::Model, Common::default(), EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(-4.0, -4.0, 0.0) })).unwrap();
            }),
            ("a moved line in the first chunk", |d, h| {
                d.model.modify(h, |e| {
                    if let EntityKind::Line(l) = &mut e.kind {
                        l.b = Vec3::new(9.0, -2.0, 0.0);
                    }
                });
            }),
            ("an erased line", |d, h| {
                d.model.remove(h);
            }),
            ("a line brought to the front", |d, h| {
                d.model.bring_to_front(h);
            }),
            ("a new colour", |d, h| {
                d.model.modify(h, |e| e.common.color = crate::Color::Index(1));
            }),
        ];
        let mut doc = start.clone();
        for (what, edit) in edits {
            let mut next = (*doc).clone();
            edit(&mut next, first);
            doc = Arc::new(next);
            let r = check(&doc, &mut cache);
            assert!(!r.full && r.drawn <= 1 && r.reused + 1 >= doc.model.len(), "{what}: {r:?}");
        }
        // Undo back to the first state: its objects are still in the cache's drawing's chunks or not;
        // either way the list is the one a full build makes.
        let r = check(&start, &mut cache);
        assert!(!r.full && r.drawn < total, "undo: {r:?}");
    }

    #[test]
    fn a_list_built_in_place_keeps_what_comes_before_an_edit() {
        let (d, _) = drawing();
        let mut cache = BuildCache::default();
        let mut list = DisplayList::default();
        assert_eq!(build_cached_into(&d, &Space::Model, &opts(), &mut cache, &mut list), 0);
        // An object added at the end leaves the start of the list as it was.
        let mut next = d.clone();
        next.add(&Space::Model, Common::default(), EntityKind::Line(Line { a: Vec3::ZERO, b: Vec3::new(-4.0, -4.0, 0.0) })).unwrap();
        let before = list.prims.len();
        let from = build_cached_into(&next, &Space::Model, &opts(), &mut cache, &mut list);
        assert!(from > 0 && from <= before, "{from} of {before}");
        let full = crate::build(&next, &Space::Model, &opts());
        assert_eq!((&list.prims, &list.verts, &list.tris, list.bounds), (&full.prims, &full.verts, &full.tris, full.bounds));
        // A list that is not the one the cache made is replaced whole.
        let mut other = DisplayList::default();
        assert_eq!(build_cached_into(&d, &Space::Model, &opts(), &mut cache, &mut other), 0);
        assert_eq!(other.verts, crate::build(&d, &Space::Model, &opts()).verts);
    }

    #[test]
    fn a_build_in_slices_is_the_build_made_at_once() {
        let (d, first) = drawing();
        let doc = Arc::new(d);
        let mut build = SteppedBuild::new(doc.clone(), Space::Model, &opts(), BuildCache::default());
        let mut slices = 1;
        let (list, mut cache) = loop {
            match build.step(&|| true) {
                Some(done) => break done,
                None => slices += 1,
            }
        };
        assert!(slices > 1, "a slice that runs out of time stops early");
        let full = crate::build(&doc, &Space::Model, &opts());
        assert_eq!((&list.prims, &list.verts, &list.tris, list.bounds), (&full.prims, &full.verts, &full.tris, full.bounds));
        // What it kept serves the next edit.
        let mut next = (*doc).clone();
        next.model.remove(first);
        let next = Arc::new(next);
        assert!(check(&next, &mut cache).drawn == 0);
    }

    #[test]
    fn an_edit_in_place_is_seen() {
        // The drawing is edited where it is, not copied as undo copies it: the object changed is
        // still drawn again, and the drawing's own address does not change for the cache.
        let (mut d, first) = drawing();
        let mut cache = BuildCache::default();
        build_cached(&d, &Space::Model, &opts(), &mut cache);
        let at = std::ptr::addr_of!(d) as usize;
        d.model.modify(first, |e| {
            if let EntityKind::Line(l) = &mut e.kind {
                l.b = Vec3::new(-7.0, 1.0, 0.0);
            }
        });
        assert_eq!(std::ptr::addr_of!(d) as usize, at);
        let cached = build_cached(&d, &Space::Model, &opts(), &mut cache);
        assert_eq!(cache.last.drawn, 1);
        assert_eq!(cached.verts, crate::build(&d, &Space::Model, &opts()).verts);
    }

    #[test]
    fn a_change_outside_the_objects_redraws_them_all() {
        let (d, _) = drawing();
        let mut cache = BuildCache::default();
        let doc = Arc::new(d);
        check(&doc, &mut cache);
        let mut next = (*doc).clone();
        next.layer_mut("0").unwrap().color = crate::Color::Index(3);
        let next = Arc::new(next);
        assert_eq!(check(&next, &mut cache).drawn, next.model.len());
        // Other options (another zoom band) too.
        let coarse = Options { tolerance: 0.5, ..opts() };
        build_cached(&next, &Space::Model, &coarse, &mut cache);
        assert_eq!(cache.last.drawn, next.model.len());
    }
}
