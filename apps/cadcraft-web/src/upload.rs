//! Browser uploads: File > Open… on the web, through web-sys only. There is no file system to pick
//! a path from, so the picker is a hidden `<input type="file">`; the chosen file (or one dropped on
//! the page) is read in the background and handed to the app on its next frame, which opens it
//! with OPEN `{data, name}` ([`CadApp::open_bytes`]).
//!
//! SHX fonts (text fonts, big fonts, shape files) chosen or dropped with a drawing are the web
//! build's font folder: they are registered with the font table
//! ([`cadcraft_fonts::shx::register`]) under their file name, so the styles and linetypes that
//! name them draw with them, and the drawings are regenerated. TrueType and OpenType fonts
//! (`.ttf`, `.otf`, `.ttc`) are registered the same way ([`cadcraft_fonts::ttf::register`]), so a
//! style naming a font the browser can't offer (Arial Unicode MS) draws with the user's own copy.
//! Format ▸ Load Fonts... picks fonts alone ([`Inbox::pick_fonts`]). Fonts the user chose or
//! dropped are kept in the browser ([`crate::font_store`]) and loaded again on the next visit.

use std::cell::Cell;
use std::rc::Rc;

use cadcraft_ui_egui::CadApp;
use wasm_bindgen::JsCast as _;
use web_sys::js_sys;

/// The hidden file input (one at a time; a cancelled pick leaves it until the next one).
const INPUT_ID: &str = "cadcraft_open_input";
/// The panel with a "Choose files..." button, where the browser would not show its picker from
/// the app's own click ([`picker_needs_a_tap`]).
const OVERLAY_ID: &str = "cadcraft_open_overlay";
/// What the picker offers: the formats OPEN reads, and the fonts drawings name.
pub const ACCEPT: &str = ".dxf,.dwg,.pdf,.shx,.ttf,.otf,.ttc";
/// What Format ▸ Load Fonts... offers.
const FONTS_ACCEPT: &str = ".ttf,.otf,.ttc,.shx";

/// Most files taken from one pick.
pub const MAX_PICKED: u32 = 64;
/// Most bytes being read at once, all files together: a large pick must not exhaust the page's
/// memory (each file is copied once more into the app).
const MAX_READING_BYTES: u64 = 512 << 20;

/// A file read in the browser (name, contents), or why it couldn't be read.
type Upload = Result<(String, Vec<u8>), String>;

/// Files read in the background, waiting for the app's next frame.
#[derive(Clone)]
pub struct Inbox {
    files: Rc<Cell<Vec<Upload>>>,
    /// Fonts kept from an earlier visit ([`crate::font_store`]), to register without keeping again.
    kept: Rc<Cell<Vec<(String, Vec<u8>)>>>,
    /// Bytes of the files being read now.
    reading: Rc<Cell<u64>>,
    /// Opened drawing files keep their name for Save and Open Recent, and the browser keeps
    /// them to open again (`browser_files.rs`); off while a host page stores the files.
    keep: Rc<Cell<bool>>,
    ctx: egui::Context,
}

impl Inbox {
    pub fn new(ctx: &egui::Context) -> Self {
        Inbox { files: Rc::default(), kept: Rc::default(), reading: Rc::default(), keep: Rc::default(), ctx: ctx.clone() }
    }

    /// Keep what opens from here in the browser (`browser_files.rs`).
    pub fn keep_opened(&self) {
        self.keep.set(true);
    }

    /// Show the browser's file picker and return at once. A chosen file arrives through
    /// [`Self::drain`]; cancelling the picker does nothing.
    pub fn pick(&self) {
        if let Err(e) = self.show_picker(ACCEPT) {
            self.push(Err(format!("Open: the browser's file picker is not available ({e})")));
        }
    }

    /// Show the browser's file picker for fonts alone (Format ▸ Load Fonts...).
    pub fn pick_fonts(&self) {
        if let Err(e) = self.show_picker(FONTS_ACCEPT) {
            self.push(Err(format!("Load Fonts: the browser's file picker is not available ({e})")));
        }
    }

    /// Fonts read back from the browser's storage, registered on the next frame.
    pub fn keep_loaded(&self, fonts: Vec<(String, Vec<u8>)>) {
        let mut kept = self.kept.take();
        kept.extend(fonts);
        self.kept.set(kept);
        self.ctx.request_repaint();
    }

    fn show_picker(&self, accept: &str) -> Result<(), String> {
        let document = web_sys::window().and_then(|w| w.document()).ok_or("no browser document")?;
        let body = document.body().ok_or("the page has no body")?;
        if let Some(old) = document.get_element_by_id(INPUT_ID) {
            old.remove();
        }
        let input = document
            .create_element("input")
            .map_err(js_error)?
            .dyn_into::<web_sys::HtmlInputElement>()
            .map_err(|_| "could not create a file input".to_string())?;
        input.set_type("file");
        // Phone and tablet pickers filter by file type, not by extension: iPadOS and iOS grey out
        // every file whose type they don't know (a drawing's .dwg and .dxf among them), and
        // Android's pickers can too. There the picker offers all files (#60); OPEN reports a file
        // it can't read.
        if !is_ios() && !is_android() {
            input.set_accept(accept);
        }
        // A drawing and the fonts it uses can be chosen together.
        input.set_multiple(true);
        input.set_id(INPUT_ID);
        if let Some(old) = document.get_element_by_id(OVERLAY_ID) {
            old.remove();
        }
        let tap = picker_needs_a_tap();
        if !tap {
            input.set_attribute("style", "display:none").map_err(js_error)?;
        }
        let (inbox, chosen) = (self.clone(), input.clone());
        // Called once, when files were chosen (browsers don't fire `change` on cancel).
        let on_change = wasm_bindgen::closure::Closure::once_into_js(move || {
            if let Some(files) = chosen.files() {
                for i in 0..files.length().min(MAX_PICKED) {
                    if let Some(file) = files.get(i) {
                        inbox.read(file);
                    }
                }
                let skipped: Vec<String> = (MAX_PICKED..files.length()).filter_map(|i| files.get(i)).map(|f| f.name()).collect();
                if !skipped.is_empty() {
                    inbox.push(Err(format!("Open: at most {MAX_PICKED} files at a time; not opened: {}", skipped.join(", "))));
                }
            }
            chosen.remove();
            remove_overlay();
        });
        input.set_onchange(Some(on_change.unchecked_ref()));
        if tap {
            return show_overlay(&document, &body, &input);
        }
        body.append_child(&input).map_err(js_error)?;
        input.click();
        Ok(())
    }

    /// Read the files dropped on the page this frame (eframe hands them over unread on the web).
    /// The list is taken, not cloned: a later pass or hidden tick must not read the same drop.
    pub fn take_dropped(&self, ctx: &egui::Context) {
        for f in ctx.input_mut(|i| std::mem::take(&mut i.raw.dropped_files)) {
            if let Some(file) = f.web_file() {
                self.read(file.clone());
            }
        }
    }

    /// Read `file` in the background; it arrives through [`Self::drain`]. A file too large to
    /// open is refused before it is read.
    pub fn read(&self, file: web_sys::File) {
        let name = file.name();
        // `File.size` is a whole number of bytes; anything else counts as too large.
        let size = file.size();
        let len = if size.is_finite() && size >= 0.0 { size as u64 } else { u64::MAX };
        if let Some(e) = CadApp::open_size_error(&name, len) {
            return self.push(Err(e));
        }
        let reading = self.reading.get();
        if reading.saturating_add(len) > MAX_READING_BYTES {
            return self.push(Err(format!("Open: {name} was not read: the files being read together are too large; open it on its own")));
        }
        self.reading.set(reading.saturating_add(len));
        let inbox = self.clone();
        wasm_bindgen_futures::spawn_local(async move {
            let r = match wasm_bindgen_futures::JsFuture::from(file.array_buffer()).await {
                Ok(buf) => Ok((name, js_sys::Uint8Array::new(&buf).to_vec())),
                Err(e) => Err(format!("Open: could not read {name}: {}", js_error(e))),
            };
            inbox.reading.set(inbox.reading.get().saturating_sub(len));
            inbox.push(r);
        });
    }

    /// A file read elsewhere (sent by the page embedding CADCraft): opened on the next frame like
    /// a picked file, or refused when too large to open.
    pub fn receive(&self, name: String, bytes: Vec<u8>) {
        match CadApp::open_size_error(&name, bytes.len() as u64) {
            Some(e) => self.push(Err(e)),
            None => self.push(Ok((name, bytes))),
        }
    }

    /// A file from elsewhere refused before it was read (`error` says why).
    pub fn refuse(&self, error: String) {
        self.push(Err(error));
    }

    fn push(&self, upload: Upload) {
        let mut files = self.files.take();
        files.push(upload);
        self.files.set(files);
        self.ctx.request_repaint();
    }

    /// Open what arrived since the last frame (or report why it couldn't be read). Fonts are
    /// registered first, so drawings opened with them draw with them; the ones the user chose or
    /// dropped are kept in the browser for the next visit.
    pub fn drain(&self, app: &mut CadApp) {
        let (fonts, files): (Vec<Upload>, Vec<Upload>) = self.files.take().into_iter().partition(|u| u.as_ref().is_ok_and(|(n, _)| is_font(n)));
        let mut registered = false;
        for (name, bytes) in self.kept.take() {
            match register_font(&name, bytes) {
                Ok(()) => registered = true,
                Err(e) => log::warn!("a font kept in the browser was not loaded: {e}"),
            }
        }
        let mut loaded = Vec::new();
        for (name, bytes) in fonts.into_iter().flatten() {
            crate::font_store::keep(&name, &bytes);
            match register_font(&name, bytes) {
                Ok(()) => {
                    registered = true;
                    loaded.push(name);
                }
                Err(e) => {
                    crate::font_store::forget(&name);
                    app.open_failed(e);
                }
            }
        }
        if !loaded.is_empty() {
            app.set_status(format!("Fonts loaded and kept in this browser: {}", loaded.join(", ")));
        }
        if registered {
            let _ = app.run("regenall", serde_json::json!({}));
        }
        for upload in files {
            match upload {
                Ok((name, bytes)) => {
                    let before: Vec<u64> = app.session.docs.iter().map(|d| d.uid).collect();
                    app.open_bytes(&name, &bytes);
                    if self.keep.get() {
                        crate::browser_files::opened(app, &before, &name, &bytes);
                    }
                }
                Err(e) => app.open_failed(e),
            }
        }
    }
}

/// Whether `name` is an SHX font or shape file.
fn is_shx(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".shx")
}

/// Whether `name` is a TrueType or OpenType font (or collection).
fn is_outline_font(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [".ttf", ".otf", ".ttc", ".otc"].iter().any(|x| n.ends_with(x))
}

/// Whether `name` is a font file CADCraft registers rather than opens.
pub(crate) fn is_font(name: &str) -> bool {
    is_shx(name) || is_outline_font(name)
}

/// Register the font file `name` for drawing text, or say why it can't be.
fn register_font(name: &str, bytes: Vec<u8>) -> Result<(), String> {
    if is_shx(name) {
        return cadcraft_fonts::shx::register(name, &bytes).map_err(|e| format!("{name}: {e}"));
    }
    let bytes = std::sync::Arc::new(bytes);
    if cadcraft_fonts::ttf::faces(&bytes).is_empty() {
        return Err(format!("{name}: not a TrueType or OpenType font CADCraft can read"));
    }
    // The faces checked above are gone, so the bytes are this function's alone again.
    cadcraft_fonts::ttf::register(name, std::sync::Arc::try_unwrap(bytes).unwrap_or_else(|shared| shared.as_ref().clone()));
    Ok(())
}

/// Whether the page runs on an iPad, iPhone or iPod. iPadOS names itself a Mac, one with a touch
/// screen.
fn is_ios() -> bool {
    let Some(navigator) = web_sys::window().map(|w| w.navigator()) else { return false };
    let agent = navigator.user_agent().unwrap_or_default();
    ["iPad", "iPhone", "iPod"].iter().any(|d| agent.contains(d)) || (agent.contains("Macintosh") && navigator.max_touch_points() > 1)
}

/// Whether the page runs on Android (a phone, a tablet, or a Chromebook's Android browser).
fn is_android() -> bool {
    web_sys::window().and_then(|w| w.navigator().user_agent().ok()).is_some_and(|a| a.contains("Android"))
}

/// Whether the file picker must be opened by a tap on a real page button. A browser shows it only
/// while handling the user's click, and the app acts on a click a frame later: Safari on iPadOS
/// and iOS (every browser there) then ignores the request without a word (#60), as others do when
/// the click is too long ago or the command came from a script.
fn picker_needs_a_tap() -> bool {
    is_ios() || user_activation() == Some(false)
}

/// `navigator.userActivation.isActive`: whether a click is recent enough for the page to open a
/// picker; `None` where the browser doesn't say.
fn user_activation() -> Option<bool> {
    let navigator = web_sys::window()?.navigator();
    let activation = js_sys::Reflect::get(&navigator, &"userActivation".into()).ok().filter(|v| v.is_object())?;
    js_sys::Reflect::get(&activation, &"isActive".into()).ok()?.as_bool()
}

fn remove_overlay() {
    if let Some(old) = web_sys::window().and_then(|w| w.document()).and_then(|d| d.get_element_by_id(OVERLAY_ID)) {
        old.remove();
    }
}

/// CSS `rgb()` of a theme colour.
fn css(c: egui::Color32) -> String {
    format!("rgb({},{},{})", c.r(), c.g(), c.b())
}

/// A panel over the app with a "Choose files..." button that is the file `input` itself (under
/// its label), so the tap that opens the picker is the user's own; Cancel or a tap beside the
/// panel closes it.
fn show_overlay(document: &web_sys::Document, body: &web_sys::HtmlElement, input: &web_sys::HtmlInputElement) -> Result<(), String> {
    let t = cadcraft_ui_egui::theme::Tokens::get();
    let element = |tag: &str, style: &str| -> Result<web_sys::HtmlElement, String> {
        let e = document.create_element(tag).map_err(js_error)?.dyn_into::<web_sys::HtmlElement>().map_err(|_| format!("could not create a {tag}"))?;
        e.set_attribute("style", style).map_err(js_error)?;
        Ok(e)
    };
    let backdrop = element("div", "position:fixed;inset:0;z-index:1000;display:flex;align-items:center;justify-content:center;background:rgba(0,0,0,0.45)")?;
    backdrop.set_id(OVERLAY_ID);
    let panel = element(
        "div",
        &format!(
            "background:{};color:{};border:1px solid {};border-radius:8px;padding:20px 24px;max-width:min(420px,90vw);font:15px system-ui,sans-serif;display:flex;flex-direction:column;gap:14px",
            css(t.panel),
            css(t.text),
            css(t.border)
        ),
    )?;
    let title = cadcraft_ui_egui::tl!("Open");
    panel.set_attribute("role", "dialog").map_err(js_error)?;
    panel.set_attribute("aria-modal", "true").map_err(js_error)?;
    panel.set_attribute("aria-label", title).map_err(js_error)?;
    let heading = element("div", "font-weight:600;font-size:17px")?;
    heading.set_text_content(Some(title));
    let hint = element("div", &format!("color:{}", css(t.text_dim)))?;
    hint.set_text_content(Some(cadcraft_ui_egui::tl!("Tap Choose files to pick a drawing (DWG, DXF, PDF) or the fonts it uses.")));
    let buttons = element("div", "display:flex;gap:10px;justify-content:flex-end")?;
    let button = format!("padding:10px 18px;border-radius:6px;font:inherit;cursor:pointer;border:1px solid {};", css(t.border));
    // The input is laid over its label, invisible: a tap or Enter on it opens the picker.
    let choose = element("label", &format!("{button}position:relative;overflow:hidden;background:{};color:{};border-color:{}", css(t.accent), css(t.text), css(t.accent)))?;
    choose.set_text_content(Some(cadcraft_ui_egui::tl!("Choose files...")));
    input.set_attribute("style", "position:absolute;inset:0;width:100%;height:100%;opacity:0;cursor:pointer").map_err(js_error)?;
    input.set_attribute("aria-label", cadcraft_ui_egui::tl!("Choose files...")).map_err(js_error)?;
    choose.append_child(input).map_err(js_error)?;
    let cancel = element("button", &format!("{button}background:{};color:{}", css(t.control), css(t.text)))?;
    cancel.set_text_content(Some(cadcraft_ui_egui::tl!("Cancel")));
    let close = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(remove_overlay).into_js_value();
    cancel.set_onclick(Some(close.unchecked_ref()));
    // A tap beside the panel closes it too (one on the panel reaches the backdrop as well).
    let beside = wasm_bindgen::closure::Closure::<dyn FnMut(web_sys::Event)>::new(|e: web_sys::Event| {
        if e.target().is_some_and(|t| t.dyn_ref::<web_sys::Element>().is_some_and(|el| el.id() == OVERLAY_ID)) {
            remove_overlay();
        }
    })
    .into_js_value();
    backdrop.set_onclick(Some(beside.unchecked_ref()));
    buttons.append_child(&cancel).map_err(js_error)?;
    buttons.append_child(&choose).map_err(js_error)?;
    panel.append_child(&heading).map_err(js_error)?;
    panel.append_child(&hint).map_err(js_error)?;
    panel.append_child(&buttons).map_err(js_error)?;
    backdrop.append_child(&panel).map_err(js_error)?;
    body.append_child(&backdrop).map_err(js_error)?;
    let _ = input.focus();
    Ok(())
}

fn js_error(e: wasm_bindgen::JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}
