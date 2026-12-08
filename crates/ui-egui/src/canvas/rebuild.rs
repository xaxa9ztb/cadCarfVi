//! Display-list rebuilds that only follow the view run on a worker thread, as AutoCAD redraws
//! instead of regenerating while you zoom and pan.
//!
//! Zooming past a 2x tessellation band or panning out of the area the list was built for used to
//! rebuild the list (and convert it to GPU vertex data) on the UI thread: on a hatched 12k-entity
//! drawing each step froze the window for 2-3 s. The current list stays valid at any view (only
//! hatch patterns are limited to its area, and curves and dashes are a band coarser or finer than
//! ideal), so the canvas keeps drawing it, scaled and moved by the view uniform, while the worker
//! builds the new one. A view that needs a different list cancels the build in flight (dropping
//! its [`Job`] sets the build's cancel flag, see `cadcraft_render::Options::cancel`) and starts
//! one for itself, so a long scroll through many zoom bands builds only for where it stops.
//! Edits still rebuild at once, so a change is never drawn late. The web build has no threads: it
//! builds a slice at a time between frames instead ([`cadcraft_render::SteppedBuild`]), so a large
//! drawing no longer freezes the page for the whole build while you zoom.

use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::atomic::{AtomicBool, Ordering};
#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, TryRecvError};

use cadcraft_color::Rgb;
use cadcraft_doc::{Drawing, Space};
use cadcraft_geom::{Bounds2, Vec2};
use cadcraft_render::{DisplayList, Kind, Options};

/// What a build needs: the drawing (shared, never copied), the space and the options.
pub(super) struct Request {
    pub doc: Arc<Drawing>,
    pub space: Space,
    pub opts: Options,
    /// Also convert the list to GPU vertex data (GPU canvas only).
    pub mesh: Option<MeshRequest>,
    /// What the canvas kept from its last build ([`cadcraft_render::build_cached`]): the build
    /// fills it for the new view, so the edits that follow redraw only what they change.
    pub cache: cadcraft_render::BuildCache,
}

/// How to convert the list for the GPU: the view the vertex origin is chosen for and the
/// background the colours resolve against (paper when the list is a layout's sheet).
pub(super) struct MeshRequest {
    pub view_center: Vec2,
    pub view_height: f64,
    pub model_bg: Rgb,
    pub paper_bg: Rgb,
    pub lwdisplay: bool,
    /// Create the GPU buffers on the worker too, so the frame that swaps the list in only swaps
    /// buffers (`None`: the paint callback uploads them).
    pub device: Option<egui_wgpu::wgpu::Device>,
}

/// A finished build.
pub(super) struct Built {
    pub list: DisplayList,
    pub build_ms: f64,
    pub mesh: Option<BuiltMesh>,
    pub cache: cadcraft_render::BuildCache,
}

pub(super) struct BuiltMesh {
    pub data: crate::gpu::MeshData,
    pub origin: Vec2,
    pub bg: Rgb,
    pub lwdisplay: bool,
    /// Indices of the infinite lines (drawn on the CPU in GPU mode).
    pub infinite: Vec<usize>,
    pub ms: f64,
}

/// A build in flight: the list key and area it is for, and where its result arrives. Dropping
/// it cancels the build.
pub(super) struct Job {
    pub key: super::ListKey,
    pub window: Option<Bounds2>,
    /// Started without a list to show meanwhile (a drawing just opened): its result is installed
    /// even though the canvas has no list.
    pub fresh: bool,
    work: Work,
}

enum Work {
    /// On a worker thread, which sends the result.
    #[cfg(not(target_arch = "wasm32"))]
    Thread { rx: Receiver<Built>, cancel: Arc<AtomicBool> },
    /// On the UI thread, a slice per frame (see [`Steps`]).
    Steps(Box<std::cell::RefCell<Steps>>),
}

/// A build done between frames: each [`Job::poll`] works for at most [`SLICE_MS`].
struct Steps {
    build: cadcraft_render::SteppedBuild,
    mesh: Option<MeshRequest>,
    /// The list, once built, with what is being made of it for the GPU.
    list: Option<(DisplayList, cadcraft_render::BuildCache)>,
    gpu: Option<GpuPhase>,
    build_ms: f64,
    ctx: egui::Context,
}

/// Making the GPU data of a built list: converting it, then creating its buffers.
struct GpuPhase {
    origin: Vec2,
    bg: Rgb,
    convert: crate::gpu::MeshSteps,
    data: Option<crate::gpu::MeshData>,
    ms: f64,
}

/// Milliseconds of each frame a build on the UI thread may take.
const SLICE_MS: f64 = 12.0;

impl Drop for Job {
    fn drop(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Work::Thread { cancel, .. } = &self.work {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// What [`Job::poll`] found.
pub(super) enum Poll {
    Pending,
    Done(Box<Built>),
    /// The worker died without a result (it panicked).
    #[cfg(not(target_arch = "wasm32"))]
    Lost,
}

impl Job {
    pub fn poll(&self) -> Poll {
        match &self.work {
            #[cfg(not(target_arch = "wasm32"))]
            Work::Thread { rx, .. } => match rx.try_recv() {
                Ok(b) => Poll::Done(Box::new(b)),
                Err(TryRecvError::Empty) => Poll::Pending,
                Err(TryRecvError::Disconnected) => Poll::Lost,
            },
            Work::Steps(steps) => match steps.try_borrow_mut() {
                Ok(mut s) => s.slice(),
                Err(_) => Poll::Pending,
            },
        }
    }

    /// Whether this build serves list `key` for the visible area `visible`.
    pub fn serves(&self, key: &super::ListKey, visible: &Bounds2) -> bool {
        self.key == *key && self.window.is_none_or(|w| visible.is_empty() || w.contains_box(visible))
    }
}

/// Build `req` on the calling thread; `None` once it has been cancelled (the partial list and
/// any vertex data made for it are thrown away).
#[cfg(not(target_arch = "wasm32"))]
fn run(req: Request) -> Option<Built> {
    run_until(req, Options::cancelled)
}

/// [`run`], asking `cancelled` whether the build has been cancelled: once the list is built (the
/// list build itself watches `req.opts`), while it is converted to vertex data (see
/// [`crate::gpu::build_mesh_until`]) and before any buffers are made from that.
#[cfg(not(target_arch = "wasm32"))]
fn run_until(mut req: Request, mut cancelled: impl FnMut(&Options) -> bool) -> Option<Built> {
    let t0 = crate::now_ms();
    let list = cadcraft_render::build_cached(&req.doc, &req.space, &req.opts, &mut req.cache);
    if cancelled(&req.opts) {
        return None;
    }
    let build_ms = crate::now_ms() - t0;
    let mesh = match &req.mesh {
        None => None,
        // Cancelled while converting: no result at all, not a list without its mesh.
        Some(m) => Some(make_mesh(&list, m, || cancelled(&req.opts))?),
    };
    Some(Built { list, build_ms, mesh, cache: req.cache })
}

/// `list` converted for the GPU as `m` asks; `None` once `cancelled` says so.
#[cfg(not(target_arch = "wasm32"))]
fn make_mesh(list: &DisplayList, m: &MeshRequest, mut cancelled: impl FnMut() -> bool) -> Option<BuiltMesh> {
    let t1 = crate::now_ms();
    let origin = crate::gpu::choose_origin(&list.bounds, m.view_center, m.view_height);
    let bg = if list.sheet.is_some() { m.paper_bg } else { m.model_bg };
    let mut data = crate::gpu::build_mesh_until(list, origin, bg, m.lwdisplay, &mut cancelled)?;
    if cancelled() {
        return None;
    }
    if let Some(device) = &m.device {
        data.upload_now(device);
    }
    let infinite = list.prims.iter().enumerate().filter(|(_, p)| matches!(p.kind, Kind::Infinite { .. })).map(|(i, _)| i).collect();
    Some(BuiltMesh { data, origin, bg, lwdisplay: m.lwdisplay, infinite, ms: crate::now_ms() - t1 })
}

impl Steps {
    fn new(req: Request, ctx: &egui::Context) -> Self {
        let build = cadcraft_render::SteppedBuild::new(req.doc, req.space, &req.opts, req.cache);
        Steps { build, mesh: req.mesh, list: None, gpu: None, build_ms: 0.0, ctx: ctx.clone() }
    }

    /// Work for one slice: draw objects; once the list is done, convert it for the GPU, then
    /// create its buffers. Each part goes on in the next slice where this one ran out of time.
    fn slice(&mut self) -> Poll {
        let t0 = crate::now_ms();
        let out_of_time = || crate::now_ms() - t0 > SLICE_MS;
        let Some((list, cache)) = self.list.take() else {
            let built = self.build.step(&out_of_time);
            self.build_ms += crate::now_ms() - t0;
            match (built, &self.mesh) {
                (None, _) => {}
                (Some((list, cache)), None) => return Poll::Done(Box::new(Built { list, build_ms: self.build_ms, mesh: None, cache })),
                (Some((list, cache)), Some(m)) => {
                    let origin = crate::gpu::choose_origin(&list.bounds, m.view_center, m.view_height);
                    let bg = if list.sheet.is_some() { m.paper_bg } else { m.model_bg };
                    self.gpu = Some(GpuPhase { origin, bg, convert: crate::gpu::MeshSteps::new(&list, origin, bg, m.lwdisplay), data: None, ms: 0.0 });
                    self.list = Some((list, cache));
                }
            }
            self.ctx.request_repaint();
            return Poll::Pending;
        };
        let (Some(m), Some(g)) = (&self.mesh, &mut self.gpu) else {
            return Poll::Done(Box::new(Built { list, build_ms: self.build_ms, mesh: None, cache }));
        };
        if g.data.is_none() {
            g.data = g.convert.step(&list, &out_of_time);
        }
        let done = match (&mut g.data, &m.device) {
            (None, _) => false,
            (Some(data), Some(device)) => !out_of_time() && data.upload_some(device, &out_of_time),
            (Some(_), None) => true,
        };
        g.ms += crate::now_ms() - t0;
        if !done {
            self.list = Some((list, cache));
            self.ctx.request_repaint();
            return Poll::Pending;
        }
        let Some(g) = self.gpu.take() else { return Poll::Done(Box::new(Built { list, build_ms: self.build_ms, mesh: None, cache })) };
        let infinite = list.prims.iter().enumerate().filter(|(_, p)| matches!(p.kind, Kind::Infinite { .. })).map(|(i, _)| i).collect();
        let mesh = g.data.map(|data| BuiltMesh { data, origin: g.origin, bg: g.bg, lwdisplay: m.lwdisplay, infinite, ms: g.ms });
        Poll::Done(Box::new(Built { list, build_ms: self.build_ms, mesh, cache }))
    }
}

/// A job that builds `req` on the UI thread, a slice each time it is polled.
fn stepped(req: Request, key: super::ListKey, window: Option<Bounds2>, ctx: &egui::Context) -> Job {
    ctx.request_repaint();
    Job { key, window, fresh: false, work: Work::Steps(Box::new(std::cell::RefCell::new(Steps::new(req, ctx)))) }
}

/// Start building `req` on a worker thread for `key` / `window`; the worker asks `ctx` for a
/// frame when it is done. Without threads (the web build), or when none could be started, the
/// job builds on the UI thread a slice per frame instead.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn spawn(mut req: Request, key: super::ListKey, window: Option<Bounds2>, ctx: &egui::Context) -> Option<Job> {
    let (tx, rx) = std::sync::mpsc::channel();
    let cancel = Arc::new(AtomicBool::new(false));
    req.opts.cancel = Some(cancel.clone());
    // Kept for the UI thread, should no thread start (the worker takes `req`).
    let fallback = Request { doc: req.doc.clone(), space: req.space.clone(), opts: Options { cancel: None, ..req.opts.clone() }, mesh: None, cache: Default::default() };
    let worker_ctx = ctx.clone();
    let spawned = std::thread::Builder::new().name("cadcraft-regen".into()).spawn(move || {
        let ctx = worker_ctx;
        // A panic drops `tx` unsent: the canvas sees the job as lost and builds on its own. A
        // cancelled build sends nothing either, but its job is gone and nobody is listening.
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| run(req))) {
            Ok(None) => {}
            Ok(Some(built)) => {
                let _ = tx.send(built);
                ctx.request_repaint();
            }
            Err(_) => {
                drop(tx);
                ctx.request_repaint();
            }
        }
    });
    match spawned {
        Ok(_) => Some(Job { key, window, fresh: false, work: Work::Thread { rx, cancel } }),
        Err(e) => {
            log::warn!("canvas: could not start a regen thread ({e}); rebuilding on the UI thread a slice per frame");
            Some(stepped(fallback, key, window, ctx))
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) fn spawn(req: Request, key: super::ListKey, window: Option<Bounds2>, ctx: &egui::Context) -> Option<Job> {
    Some(stepped(req, key, window, ctx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn worker_build_matches_a_synchronous_one() {
        use cadcraft_geom::Vec3;
        let mut d = Drawing::new_imperial();
        let line = cadcraft_doc::Line { a: Vec3::new(0.0, 0.0, 0.0), b: Vec3::new(10.0, 5.0, 0.0) };
        let Ok(_) = d.add(&Space::Model, cadcraft_doc::Common::default(), cadcraft_doc::EntityKind::Line(line)) else { panic!("add") };
        let doc = Arc::new(d);
        let opts = Options::default();
        let sync = cadcraft_render::build(&doc, &Space::Model, &opts);
        let req = Request {
            doc: doc.clone(),
            space: Space::Model,
            opts: opts.clone(),
            mesh: Some(MeshRequest {
                view_center: Vec2::ZERO,
                view_height: 20.0,
                model_bg: Rgb(0, 0, 0),
                paper_bg: Rgb(255, 255, 255),
                lwdisplay: false,
                device: None,
            }),
            cache: Default::default(),
        };
        let ctx = egui::Context::default();
        let Some(job) = spawn(req, Default::default(), None, &ctx) else { panic!("no worker") };
        let built = loop {
            match job.poll() {
                Poll::Done(b) => break b,
                Poll::Pending => std::thread::sleep(std::time::Duration::from_millis(2)),
                Poll::Lost => panic!("worker lost"),
            }
        };
        assert_eq!(built.list.prims.len(), sync.prims.len());
        assert_eq!(built.list.verts, sync.verts);
        let Some(mesh) = built.mesh else { panic!("no mesh") };
        assert_eq!(mesh.bg, Rgb(0, 0, 0));
        assert!(mesh.data.line_vertices() >= 2);
    }

    #[test]
    fn a_build_on_the_ui_thread_comes_in_slices_and_matches_a_synchronous_one() {
        use cadcraft_geom::Vec3;
        let mut d = Drawing::new_imperial();
        for i in 0..3000 {
            let line = cadcraft_doc::Line { a: Vec3::new(f64::from(i), 0.0, 0.0), b: Vec3::new(f64::from(i) + 0.5, 5.0, 0.0) };
            let Ok(_) = d.add(&Space::Model, cadcraft_doc::Common::default(), cadcraft_doc::EntityKind::Line(line)) else { panic!("add") };
        }
        let doc = Arc::new(d);
        let opts = Options { on_screen: true, ..Options::default() };
        let sync = cadcraft_render::build(&doc, &Space::Model, &opts);
        let mesh = MeshRequest { view_center: Vec2::ZERO, view_height: 20.0, model_bg: Rgb(0, 0, 0), paper_bg: Rgb(255, 255, 255), lwdisplay: false, device: None };
        let req = Request { doc, space: Space::Model, opts, mesh: Some(mesh), cache: Default::default() };
        let job = stepped(req, Default::default(), None, &egui::Context::default());
        let mut polls = 0;
        let built = loop {
            polls += 1;
            match job.poll() {
                Poll::Done(b) => break b,
                Poll::Pending => {}
                Poll::Lost => panic!("lost"),
            }
        };
        // The list in one slice at least, its GPU data in a later one.
        assert!(polls > 1);
        assert_eq!(built.list.verts, sync.verts);
        assert!(built.mesh.is_some_and(|m| m.data.line_vertices() == 2 * sync.prims.len()));
    }

    #[test]
    fn cancelled_run_makes_nothing() {
        let opts = Options { cancel: Some(Arc::new(AtomicBool::new(true))), ..Default::default() };
        let req = Request { doc: Arc::new(Drawing::new_imperial()), space: Space::Model, opts, mesh: None, cache: Default::default() };
        assert!(run(req).is_none());
    }

    #[test]
    fn a_build_cancelled_while_its_mesh_is_made_returns_nothing() {
        use cadcraft_geom::Vec3;
        let mut d = Drawing::new_imperial();
        let line = cadcraft_doc::Line { a: Vec3::new(0.0, 0.0, 0.0), b: Vec3::new(10.0, 5.0, 0.0) };
        let Ok(_) = d.add(&Space::Model, cadcraft_doc::Common::default(), cadcraft_doc::EntityKind::Line(line)) else { panic!("add") };
        let doc = Arc::new(d);
        let req = || Request {
            doc: doc.clone(),
            space: Space::Model,
            opts: Options::default(),
            mesh: Some(MeshRequest {
                view_center: Vec2::ZERO,
                view_height: 20.0,
                model_bg: Rgb(0, 0, 0),
                paper_bg: Rgb(255, 255, 255),
                lwdisplay: false,
                device: None,
            }),
            cache: Default::default(),
        };
        let list = cadcraft_render::build(&doc, &Space::Model, &Options::default());
        let mut converting = 0;
        let Some(_) = crate::gpu::build_mesh_until(&list, Vec2::ZERO, Rgb(0, 0, 0), false, || {
            converting += 1;
            false
        }) else {
            panic!("never cancelled")
        };
        // Not cancelled: asked once the list is built, as often as converting it asks, and once
        // more before the buffers would be made.
        let mut checks = 0;
        let Some(built) = run_until(req(), |_| {
            checks += 1;
            false
        }) else {
            panic!("never cancelled")
        };
        assert!(built.mesh.is_some_and(|m| m.data.line_vertices() >= 2));
        assert_eq!(checks, 1 + converting + 1);
        // Cancelled at any of them: nothing, and it is not asked again.
        for when in 1..=checks {
            let mut asked = 0;
            let cancelled = run_until(req(), |_| {
                asked += 1;
                asked == when
            });
            assert!(cancelled.is_none(), "cancelled at check {when}");
            assert_eq!(asked, when);
        }
    }

    #[test]
    fn dropping_a_job_cancels_its_build() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let cancel = Arc::new(AtomicBool::new(false));
        drop(Job { key: Default::default(), window: None, fresh: false, work: Work::Thread { rx, cancel: cancel.clone() } });
        assert!(cancel.load(Ordering::Relaxed));
    }
}
