//! Saving in the browser, beyond downloads: what the page itself keeps of the user's drawings.
//!
//! - **Save over the file that was opened.** Where the browser has the File System Access API
//!   (Chrome, Edge), File ▸ Open uses the browser's own open dialog, which gives the page a handle
//!   on the file; Save then writes over that file instead of downloading a new copy, and Save As
//!   asks where to save with the browser's save dialog. Elsewhere (Firefox, Safari) saving
//!   downloads the drawing, as before. A write that fails downloads a copy instead and says so.
//! - **Open Recent.** Opened and saved drawing files are listed under File ▸ Open Recent and on
//!   the Start page; the browser keeps the file's handle (or, without the API, a copy of the file,
//!   up to [`MAX_COPY`]) in IndexedDB to open it again.
//! - **Autosave.** Drawings with unsaved changes are written into IndexedDB every SAVETIME minutes
//!   and when the page is hidden ([`crate::keep::Autosave`]); the next visit offers them back.
//! - **Leaving the page** with unsaved changes asks first (the browser's own `beforeunload`
//!   prompt).
//!
//! None of this runs when a host page embeds CADCraft (`host.rs`): that page stores the files.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use cadcraft_ui_egui::{CadApp, Pick, StartPick, tf, tl};
use js_sys::{Array, Function, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{JsCast as _, JsValue, closure::Closure};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use web_sys::{IdbDatabase, IdbRequest, IdbTransactionMode};

use crate::keep;
use crate::upload::Inbox;

/// The IndexedDB database and its stores: recent files by name, autosave copies by record id.
const DB: &str = "cadcraft-files";
const DB_VERSION: u32 = 1;
const RECENT: &str = "recent";
const AUTOSAVE: &str = "autosave";
/// The largest file kept as a copy for Open Recent where the browser gives no file handle.
const MAX_COPY: usize = 32 << 20;
/// The browser's open and save dialogs start in the folder last used with this id.
const PICKER_ID: &str = "cadcraft-drawings";

/// What happened in the background, for the app's next frame.
enum Note {
    /// Says what happened (status bar only).
    Status(String),
    /// Says what went wrong (command line and status bar).
    Failed(String),
    /// List this drawing file first under Open Recent.
    Recent(String),
    /// This recent file can't be opened again: take it off the list.
    Forget(String),
    /// Nothing reached a file for this drawing's save: show it as unsaved again.
    Unsaved(String),
    /// Writing this drawing's autosave copy failed.
    AutosaveFailed(u64, String),
    /// An autosave copy to open as an unsaved drawing: record id, title, DXF bytes.
    Recovered(String, String, Vec<u8>),
}

thread_local! {
    /// File handles by file name: the files the browser's dialogs gave access to.
    static HANDLES: RefCell<HashMap<String, JsValue>> = RefCell::new(HashMap::new());
    static NOTES: RefCell<Vec<Note>> = const { RefCell::new(Vec::new()) };
    static CTX: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
    static DATABASE: RefCell<Option<IdbDatabase>> = const { RefCell::new(None) };
}

fn note(n: Note) {
    NOTES.with(|notes| notes.borrow_mut().push(n));
    CTX.with(|ctx| {
        if let Some(ctx) = ctx.borrow().as_ref() {
            ctx.request_repaint();
        }
    });
}

fn handle(name: &str) -> Option<JsValue> {
    HANDLES.with(|h| h.borrow().get(name).cloned())
}

fn js_error(e: &JsValue) -> String {
    if let Some(s) = e.as_string() {
        return s;
    }
    let field = |key: &str| Reflect::get(e, &key.into()).ok().and_then(|v| v.as_string()).filter(|s| !s.is_empty());
    match (field("name"), field("message")) {
        (Some(name), Some(message)) => format!("{name}: {message}"),
        (Some(text), None) | (None, Some(text)) => text,
        (None, None) => format!("{e:?}"),
    }
}

/// The user closed the browser's dialog (or turned down its permission prompt).
fn is_abort(e: &JsValue) -> bool {
    Reflect::get(e, &"name".into()).ok().and_then(|v| v.as_string()).is_some_and(|n| n == "AbortError")
}

fn set(target: &JsValue, key: &str, value: &JsValue) {
    let _ = Reflect::set(target, &key.into(), value);
}

fn method(target: &JsValue, name: &str) -> Option<Function> {
    Reflect::get(target, &name.into()).ok()?.dyn_into::<Function>().ok()
}

/// Call `target.name(...args)` and wait for the promise it returns.
async fn call(target: &JsValue, name: &str, args: &[JsValue]) -> Result<JsValue, JsValue> {
    let f = method(target, name).ok_or_else(|| JsValue::from_str(&format!("{name} is not available in this browser")))?;
    let promise = f.apply(target, &args.iter().collect::<Array>())?.dyn_into::<Promise>()?;
    JsFuture::from(promise).await
}

/// Whether the browser has the open and save dialogs that give file handles.
pub fn has_file_dialogs() -> bool {
    web_sys::window().is_some_and(|w| method(&w, "showOpenFilePicker").is_some() && method(&w, "showSaveFilePicker").is_some())
}

// ---------- the browser's open and save dialogs ----------

/// The app's file dialogs ([`cadcraft_ui_egui::Services::start_pick`]) where the browser has the
/// File System Access API: Open shows the browser's open dialog and opens what was chosen; Save
/// shows its save dialog and answers with the name chosen, whose file the save then writes.
pub fn start_pick(inbox: Inbox) -> Option<StartPick> {
    if !has_file_dialogs() {
        return None;
    }
    Some(Box::new(move |pick, done| match pick {
        Pick::Save(name) => spawn_local(async move { done(save_dialog(&name).await) }),
        Pick::Open => {
            // The chosen files arrive through the inbox, like the file input's.
            open_dialog(inbox.clone());
            done(None);
        }
        // There is no file system for APPLOAD's or ALIASEDIT's own pickers on the web.
        Pick::Lisp(_) | Pick::Pgp(_) => done(None),
    }))
}

fn file_types(description: &str, mime: &str, extensions: &[&str]) -> JsValue {
    let accept = Object::new();
    set(&accept, mime, &extensions.iter().map(|e| JsValue::from_str(e)).collect::<Array>());
    let kind = Object::new();
    set(&kind, "description", &description.into());
    set(&kind, "accept", &accept);
    Array::of1(&kind).into()
}

fn open_dialog(inbox: Inbox) {
    spawn_local(async move {
        let Some(window) = web_sys::window() else { return };
        let options = Object::new();
        set(&options, "id", &PICKER_ID.into());
        set(&options, "multiple", &true.into());
        let extensions: Vec<&str> = crate::upload::ACCEPT.split(',').collect();
        set(&options, "types", &file_types(tl!("Drawings and SHX fonts"), "application/octet-stream", &extensions));
        let handles = match call(&window, "showOpenFilePicker", &[options.into()]).await {
            Ok(handles) => Array::from(&handles),
            Err(e) if is_abort(&e) => return,
            // Refused (no click to answer, say): the file input instead.
            Err(e) => {
                log::warn!("the browser's open dialog was refused ({}); using the file input", js_error(&e));
                inbox.pick();
                return;
            }
        };
        for handle in handles.iter().take(crate::upload::MAX_PICKED as usize) {
            match call(&handle, "getFile", &[]).await.and_then(|f| f.dyn_into::<web_sys::File>()) {
                Ok(file) => {
                    HANDLES.with(|h| h.borrow_mut().insert(file.name(), handle.clone()));
                    inbox.read(file);
                }
                Err(e) => inbox.refuse(tf!("Open: the file could not be read ({why})", why = js_error(&e))),
            }
        }
    });
}

/// The browser's save dialog, starting at `name`. The name chosen, whose file the save writes;
/// `None` when the dialog was closed. Where the browser refuses to show it (no click to answer,
/// as for a command from a script), the drawing downloads under `name` as before.
async fn save_dialog(name: &str) -> Option<String> {
    let window = web_sys::window()?;
    let options = Object::new();
    set(&options, "id", &PICKER_ID.into());
    set(&options, "suggestedName", &name.into());
    if let Some(dot) = name.rfind('.') {
        let extension = name[dot..].to_ascii_lowercase();
        let mime = match extension.as_str() {
            ".pdf" => "application/pdf",
            ".svg" => "image/svg+xml",
            ".png" => "image/png",
            _ => "application/octet-stream",
        };
        let label = tf!("{kind} file", kind = extension[1..].to_ascii_uppercase());
        set(&options, "types", &file_types(&label, mime, &[extension.as_str()]));
    }
    if let Some(start) = handle(name) {
        set(&options, "startIn", &start);
    }
    match call(&window, "showSaveFilePicker", &[options.into()]).await {
        Ok(chosen) => {
            let picked = Reflect::get(&chosen, &"name".into()).ok()?.as_string()?;
            HANDLES.with(|h| h.borrow_mut().insert(picked.clone(), chosen));
            Some(picked)
        }
        Err(e) if is_abort(&e) => None,
        Err(e) => {
            log::warn!("the browser's save dialog was refused ({}); downloading instead", js_error(&e));
            // This was Save As: it must not write over the file of the same name opened before.
            HANDLES.with(|h| h.borrow_mut().remove(name));
            Some(name.to_string())
        }
    }
}

// ---------- saving ----------

/// The engine's file delivery ([`cadcraft_engine::cmd::file::set_deliver`]) on the web: written
/// over the file the browser gave access to under that name, else downloaded.
pub fn deliver(name: &str, mime: &str, bytes: &[u8]) -> Result<(), String> {
    let Some(target) = handle(name) else {
        crate::download::download(name, mime, bytes)?;
        if keep::is_drawing_name(name) {
            keep_recent(name.to_string(), None, Some(bytes));
            note(Note::Recent(name.to_string()));
        }
        return Ok(());
    };
    // Copied now: the engine's buffer is gone once this returns.
    let data = Uint8Array::from(bytes);
    let (name, mime) = (name.to_string(), mime.to_string());
    spawn_local(async move {
        match write(&target, &data).await {
            Ok(()) => {
                note(Note::Status(tf!("Saved over {name} on this device.", name = name.as_str())));
                if keep::is_drawing_name(&name) {
                    keep_recent(name.clone(), Some(target), None);
                    note(Note::Recent(name));
                }
            }
            Err(e) => {
                let why = js_error(&e);
                match crate::download::download(&name, &mime, &data.to_vec()) {
                    Ok(()) => note(Note::Failed(tf!(
                        "{name} could not be written over ({why}); a copy was downloaded instead.",
                        name = name.as_str(),
                        why = why.as_str()
                    ))),
                    Err(d) => {
                        note(Note::Failed(tf!(
                            "{name} was not saved: {why}; downloading it failed too ({d}).",
                            name = name.as_str(),
                            why = why.as_str(),
                            d = d.as_str()
                        )));
                        note(Note::Unsaved(name));
                    }
                }
            }
        }
    });
    Ok(())
}

/// Ask for `mode` ("read" or "readwrite") access to the file `handle`, where the browser asks.
async fn permission(handle: &JsValue, mode: &str) -> Result<(), JsValue> {
    if method(handle, "queryPermission").is_none() {
        return Ok(());
    }
    let options = Object::new();
    set(&options, "mode", &mode.into());
    if call(handle, "queryPermission", &[options.clone().into()]).await?.as_string().as_deref() == Some("granted") {
        return Ok(());
    }
    match call(handle, "requestPermission", &[options.into()]).await?.as_string().as_deref() {
        Some("granted") => Ok(()),
        _ => Err(JsValue::from_str(tl!("the browser did not allow it"))),
    }
}

async fn write(handle: &JsValue, data: &Uint8Array) -> Result<(), JsValue> {
    permission(handle, "readwrite").await?;
    let writable = call(handle, "createWritable", &[]).await?;
    let written = async {
        call(&writable, "write", &[data.clone().into()]).await?;
        call(&writable, "close", &[]).await
    }
    .await;
    if let Err(e) = written {
        // The file keeps what it had.
        let _ = call(&writable, "abort", &[]).await;
        return Err(e);
    }
    Ok(())
}

// ---------- IndexedDB ----------

/// Wait for an IndexedDB request: its result, or its error.
async fn wait(request: &IdbRequest) -> Result<JsValue, JsValue> {
    let promise = Promise::new(&mut |resolve, reject| {
        let done = request.clone();
        let ok = Closure::once_into_js(move || {
            let _ = resolve.call1(&JsValue::NULL, &done.result().unwrap_or(JsValue::UNDEFINED));
        });
        let failed = request.clone();
        let fail = Closure::once_into_js(move || {
            let error = Reflect::get(&failed, &"error".into()).unwrap_or(JsValue::UNDEFINED);
            let _ = reject.call1(&JsValue::NULL, &error);
        });
        request.set_onsuccess(Some(ok.unchecked_ref()));
        request.set_onerror(Some(fail.unchecked_ref()));
    });
    JsFuture::from(promise).await
}

async fn database() -> Result<IdbDatabase, JsValue> {
    if let Some(db) = DATABASE.with(|d| d.borrow().clone()) {
        return Ok(db);
    }
    let factory = web_sys::window()
        .and_then(|w| w.indexed_db().ok().flatten())
        .ok_or_else(|| JsValue::from_str(tl!("this browser keeps no files for the page (IndexedDB is off)")))?;
    let request = factory.open_with_u32(DB, DB_VERSION)?;
    let upgrading = request.clone();
    let upgrade = Closure::once_into_js(move || {
        if let Ok(db) = upgrading.result().and_then(|r| r.dyn_into::<IdbDatabase>()) {
            for store in [RECENT, AUTOSAVE] {
                if !db.object_store_names().contains(store) {
                    let _ = db.create_object_store(store);
                }
            }
        }
    });
    request.set_onupgradeneeded(Some(upgrade.unchecked_ref()));
    let db = wait(&request).await?.dyn_into::<IdbDatabase>()?;
    DATABASE.with(|d| *d.borrow_mut() = Some(db.clone()));
    Ok(db)
}

fn store(db: &IdbDatabase, name: &str, mode: IdbTransactionMode) -> Result<web_sys::IdbObjectStore, JsValue> {
    db.transaction_with_str_and_mode(name, mode)?.object_store(name)
}

async fn put(store_name: &str, key: &str, value: &JsValue) -> Result<(), JsValue> {
    let db = database().await?;
    wait(&store(&db, store_name, IdbTransactionMode::Readwrite)?.put_with_key(value, &key.into())?).await.map(|_| ())
}

async fn get(store_name: &str, key: &str) -> Result<JsValue, JsValue> {
    let db = database().await?;
    wait(&store(&db, store_name, IdbTransactionMode::Readonly)?.get(&key.into())?).await
}

async fn delete(store_name: &str, key: &str) -> Result<(), JsValue> {
    let db = database().await?;
    wait(&store(&db, store_name, IdbTransactionMode::Readwrite)?.delete(&key.into())?).await.map(|_| ())
}

async fn keys(store_name: &str) -> Result<Vec<String>, JsValue> {
    let db = database().await?;
    let keys = wait(&store(&db, store_name, IdbTransactionMode::Readonly)?.get_all_keys()?).await?;
    Ok(Array::from(&keys).iter().filter_map(|k| k.as_string()).collect())
}

// ---------- recent files ----------

/// Keep what opens the drawing file `name` again: its handle, or else a copy of `bytes`.
fn keep_recent(name: String, handle: Option<JsValue>, bytes: Option<&[u8]>) {
    let record = Object::new();
    set(&record, "name", &name.as_str().into());
    set(&record, "keptAt", &js_sys::Date::now().into());
    match (handle, bytes) {
        (Some(handle), _) => set(&record, "handle", &handle),
        (None, Some(bytes)) if bytes.len() <= MAX_COPY => set(&record, "bytes", &Uint8Array::from(bytes)),
        // Too large to keep a copy of: nothing to open it again with.
        _ => {
            spawn_local(async move {
                let _ = delete(RECENT, &name).await;
            });
            return;
        }
    }
    spawn_local(async move {
        if let Err(e) = put(RECENT, &name, &record).await {
            log::warn!("{name} is not kept for Open Recent: {}", js_error(&e));
        }
    });
}

/// Remove what the browser keeps for recent files that are no longer on the list.
fn prune_recent(listed: Vec<String>) {
    spawn_local(async move {
        if let Ok(kept) = keys(RECENT).await {
            for name in kept.into_iter().filter(|k| !listed.contains(k)) {
                let _ = delete(RECENT, &name).await;
            }
        }
    });
}

/// File ▸ Open Recent and the Start page's recent files ([`cadcraft_ui_egui::Services::reopen`]):
/// open the file again from its kept handle (asking the browser for access again where it asks)
/// or from its kept copy. The drawing arrives through `inbox`.
pub fn reopen(inbox: Inbox) -> Box<dyn Fn(&str) -> bool> {
    Box::new(move |name: &str| {
        let (inbox, name) = (inbox.clone(), name.to_string());
        spawn_local(async move {
            match reopen_bytes(&name).await {
                Ok(bytes) => inbox.receive(name, bytes),
                Err(why) => {
                    inbox.refuse(tf!(
                        "Open: {name} can't be opened again from this browser ({why}). Open it with File ▸ Open.",
                        name = name.as_str(),
                        why = why.as_str()
                    ));
                    note(Note::Forget(name));
                }
            }
        });
        true
    })
}

async fn reopen_bytes(name: &str) -> Result<Vec<u8>, String> {
    let record = get(RECENT, name).await.map_err(|e| js_error(&e))?;
    if record.is_undefined() || record.is_null() {
        return Err(tl!("the browser no longer keeps it").to_string());
    }
    let kept = Reflect::get(&record, &"handle".into()).unwrap_or(JsValue::UNDEFINED);
    if kept.is_object() {
        permission(&kept, "read").await.map_err(|e| js_error(&e))?;
        let file = call(&kept, "getFile", &[]).await.and_then(|f| f.dyn_into::<web_sys::File>()).map_err(|e| js_error(&e))?;
        let size = file.size();
        if size.is_finite() && size > CadApp::MAX_OPEN_BYTES as f64 {
            return Err(tl!("the file is too large").to_string());
        }
        let buffer = JsFuture::from(file.array_buffer()).await.map_err(|e| js_error(&e))?;
        HANDLES.with(|h| h.borrow_mut().insert(name.to_string(), kept));
        return Ok(Uint8Array::new(&buffer).to_vec());
    }
    Reflect::get(&record, &"bytes".into())
        .ok()
        .and_then(|b| b.dyn_into::<Uint8Array>().ok())
        .map(|b| b.to_vec())
        .ok_or_else(|| tl!("the browser no longer keeps it").to_string())
}

/// A file from the inbox opened: a drawing file keeps its name for Save and Open Recent
/// ([`keep::adopt_opened`]), and the browser keeps its handle or a copy to open it again.
pub fn opened(app: &mut CadApp, before: &[u64], name: &str, bytes: &[u8]) {
    if keep::adopt_opened(app, before, name).is_none() {
        return;
    }
    match handle(name) {
        Some(h) => keep_recent(name.to_string(), Some(h), None),
        None => keep_recent(name.to_string(), None, Some(bytes)),
    }
    prune_recent(app.ui.recent_files.clone());
}

// ---------- autosave, recovery and leaving the page ----------

/// An autosave copy a previous visit left, offered back at start.
struct Recoverable {
    id: String,
    title: String,
    kept_at: f64,
    size: usize,
}

/// Autosave into the browser, Drawing Recovery from it, and the prompt on leaving the page with
/// unsaved changes. Runs once per frame ([`Self::tick`], [`Self::show`]).
pub struct BrowserFiles {
    autosave: keep::Autosave,
    hidden: bool,
    /// Whether a drawing has unsaved changes, for the `beforeunload` prompt.
    unsaved: Rc<Cell<bool>>,
    recovery: Rc<RefCell<Vec<Recoverable>>>,
}

impl BrowserFiles {
    pub fn install(ctx: &egui::Context) -> Self {
        CTX.with(|c| *c.borrow_mut() = Some(ctx.clone()));
        let unsaved = Rc::new(Cell::new(false));
        if let Some(window) = web_sys::window() {
            let ask = unsaved.clone();
            let on_leave = Closure::<dyn FnMut(web_sys::BeforeUnloadEvent)>::new(move |event: web_sys::BeforeUnloadEvent| {
                if ask.get() {
                    // The browser shows its own "Leave site?" prompt; the text is its own.
                    event.prevent_default();
                    event.set_return_value("unsaved");
                }
            });
            if window.add_event_listener_with_callback("beforeunload", on_leave.as_ref().unchecked_ref()).is_ok() {
                on_leave.forget();
            }
        }
        let session = format!("{:x}-{:x}", js_sys::Date::now() as u64, (js_sys::Math::random() * f64::from(u32::MAX)) as u64);
        let recovery = Rc::new(RefCell::new(Vec::new()));
        let found = recovery.clone();
        let wake = ctx.clone();
        spawn_local(async move {
            match list_autosaved().await {
                Ok(items) if !items.is_empty() => {
                    *found.borrow_mut() = items;
                    wake.request_repaint();
                }
                Ok(_) => {}
                Err(e) => log::warn!("autosave copies could not be listed: {}", js_error(&e)),
            }
        });
        BrowserFiles { autosave: keep::Autosave::new(session), hidden: false, unsaved, recovery }
    }

    /// Every frame: act on what finished in the background, autosave what is due, and keep the
    /// leave-the-page prompt in step with unsaved changes.
    pub fn tick(&mut self, app: &mut CadApp, ctx: &egui::Context) {
        for n in NOTES.with(|notes| std::mem::take(&mut *notes.borrow_mut())) {
            match n {
                Note::Status(s) => app.set_status(s),
                Note::Failed(s) => app.open_failed(s),
                Note::Recent(name) => {
                    app.remember_recent(name);
                    prune_recent(app.ui.recent_files.clone());
                }
                Note::Forget(name) => {
                    app.ui.recent_files.retain(|n| *n != name);
                    spawn_local(async move {
                        let _ = delete(RECENT, &name).await;
                    });
                }
                Note::Unsaved(name) => {
                    if let Some(uid) = app.session.docs.iter().find(|d| d.path.as_deref() == Some(name.as_str())).map(|d| d.uid) {
                        keep::mark_unsaved(app, uid);
                    }
                }
                Note::AutosaveFailed(uid, why) => {
                    self.autosave.failed(uid);
                    app.open_failed(tf!("Autosave in this browser failed: {why}", why = why.as_str()));
                }
                Note::Recovered(id, title, bytes) => match keep::open_recovered(app, &title, &bytes) {
                    Some(uid) => {
                        let revision = app.session.docs.iter().find(|d| d.uid == uid).map_or(0, |d| d.revision);
                        self.autosave.adopt(uid, revision, id);
                    }
                    None => app.open_failed(tf!("{title} could not be recovered.", title = title.as_str())),
                },
            }
        }
        self.unsaved.set(app.session.docs.iter().any(|d| d.is_dirty()));
        let hidden = web_sys::window().and_then(|w| w.document()).is_some_and(|d| d.hidden());
        let just_hidden = hidden && !self.hidden;
        self.hidden = hidden;
        let docs: Vec<(u64, u64, bool)> = app.session.docs.iter().map(|d| (d.uid, d.revision, d.is_dirty())).collect();
        let plan = self.autosave.plan(&docs, js_sys::Date::now(), cadcraft_engine::autosave::savetime(), just_hidden);
        for id in plan.drop {
            spawn_local(async move {
                let _ = delete(AUTOSAVE, &id).await;
            });
        }
        for (uid, id) in plan.write {
            let Some(doc) = app.session.docs.iter().find(|d| d.uid == uid) else { continue };
            match cadcraft_io::write(doc.drawing(), "autosave.dxf") {
                Ok(bytes) => {
                    let record = Object::new();
                    set(&record, "title", &doc.title.as_str().into());
                    set(&record, "keptAt", &js_sys::Date::now().into());
                    set(&record, "bytes", &Uint8Array::from(bytes.as_slice()));
                    spawn_local(async move {
                        if let Err(e) = put(AUTOSAVE, &id, &record).await {
                            note(Note::AutosaveFailed(uid, js_error(&e)));
                        }
                    });
                }
                Err(e) => note(Note::AutosaveFailed(uid, e.to_string())),
            }
        }
        if !self.hidden && cadcraft_engine::autosave::savetime() > 0 {
            // Wake for the next autosave even when nothing else repaints.
            ctx.request_repaint_after(std::time::Duration::from_secs(30));
        }
    }

    /// Drawing Recovery: the autosave copies a previous visit left, each to open as an unsaved
    /// drawing or to discard, until answered or put off.
    pub fn show(&mut self, ctx: &egui::Context) {
        if self.recovery.borrow().is_empty() {
            return;
        }
        let mut open = None;
        let mut discard = None;
        let mut later = false;
        egui::Window::new(tl!("Drawing Recovery"))
            .id(egui::Id::unique("cc_browser_recovery"))
            .collapsible(false)
            .resizable(false)
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                ui.set_width(460.0);
                ui.label(tl!("These drawings had unsaved changes when the page was last closed. This browser kept a copy of each:"));
                ui.add_space(6.0);
                egui::Grid::new("cc_browser_recovery_list").num_columns(4).spacing(egui::vec2(12.0, 6.0)).show(ui, |ui| {
                    for (i, item) in self.recovery.borrow().iter().enumerate() {
                        ui.label(&item.title);
                        let when = js_sys::Date::new(&item.kept_at.into()).to_locale_string("default", &JsValue::UNDEFINED);
                        ui.weak(format!("{} · {} KB", String::from(when), item.size.div_ceil(1024)));
                        if ui.button(tl!("Open")).clicked() {
                            open = Some(i);
                        }
                        if ui.button(tl!("Discard")).clicked() {
                            discard = Some(i);
                        }
                        ui.end_row();
                    }
                });
                ui.add_space(6.0);
                ui.weak(tl!("Opened drawings have no file name: save them to keep them."));
                ui.add_space(8.0);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button(tl!("Later")).on_hover_text(tl!("Keep the copies and ask again next time")).clicked() {
                        later = true;
                    }
                });
            });
        if let Some(i) = open {
            let item = self.recovery.borrow_mut().remove(i);
            spawn_local(async move {
                let bytes = get(AUTOSAVE, &item.id)
                    .await
                    .ok()
                    .and_then(|r| Reflect::get(&r, &"bytes".into()).ok())
                    .and_then(|b| b.dyn_into::<Uint8Array>().ok())
                    .map(|b| b.to_vec());
                match bytes {
                    Some(bytes) => note(Note::Recovered(item.id, item.title, bytes)),
                    None => note(Note::Failed(tf!("{title} could not be recovered.", title = item.title.as_str()))),
                }
            });
        }
        if let Some(i) = discard {
            let item = self.recovery.borrow_mut().remove(i);
            spawn_local(async move {
                let _ = delete(AUTOSAVE, &item.id).await;
            });
        }
        if later {
            self.recovery.borrow_mut().clear();
        }
        if open.is_some() || discard.is_some() || later {
            ctx.request_repaint();
        }
    }
}

/// The autosave copies kept now: at start, all of them are from earlier visits.
async fn list_autosaved() -> Result<Vec<Recoverable>, JsValue> {
    let mut items = Vec::new();
    for id in keys(AUTOSAVE).await? {
        let record = get(AUTOSAVE, &id).await?;
        let title = Reflect::get(&record, &"title".into())?.as_string().unwrap_or_else(|| "Drawing".into());
        let kept_at = Reflect::get(&record, &"keptAt".into())?.as_f64().unwrap_or(0.0);
        let size = Reflect::get(&record, &"bytes".into())?.dyn_into::<Uint8Array>().map_or(0, |b| b.length() as usize);
        items.push(Recoverable { id, title, kept_at, size });
    }
    items.sort_by(|a, b| b.kept_at.total_cmp(&a.kept_at));
    Ok(items)
}
