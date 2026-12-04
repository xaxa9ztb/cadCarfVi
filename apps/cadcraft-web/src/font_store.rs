//! Fonts the user loaded on the web (Format ▸ Load Fonts..., or picked or dropped with a drawing),
//! kept in the browser's private storage for this site (the origin private file system, folder
//! `fonts/`), so the next visit loads them again without asking ([`load`]). The browser can't
//! read the computer's fonts, so a font a drawing names that no open font stands in for (Arial
//! Unicode MS, say) comes from here: the user's own licensed copy, never shipped with CADCraft.
//! Storage failures (a private window, storage turned off or full) are logged and change nothing
//! else: the font is still loaded for this visit.

use wasm_bindgen::JsCast as _;
use wasm_bindgen_futures::JsFuture;
use web_sys::js_sys;

/// The folder fonts are kept in.
const DIR: &str = "fonts";
/// Most fonts and bytes read back on a visit: a full store can't exhaust the page's memory.
const MAX_LOAD_FILES: usize = 64;
const MAX_LOAD_BYTES: u64 = 256 << 20;
/// Longest file name kept.
const MAX_NAME_CHARS: usize = 128;

fn js_error(e: wasm_bindgen::JsValue) -> String {
    e.as_string().unwrap_or_else(|| format!("{e:?}"))
}

/// The name a font is kept under: its file name, without any folder, or `None` when there is none
/// (the storage rejects names with separators, and `.` and `..` are no files).
fn stored_name(name: &str) -> Option<String> {
    let base = name.rsplit(['/', '\\']).next().unwrap_or("").trim();
    (!base.is_empty() && base != "." && base != "..").then(|| base.chars().take(MAX_NAME_CHARS).collect())
}

/// The `fonts/` folder, made when missing.
async fn folder() -> Result<web_sys::FileSystemDirectoryHandle, String> {
    let storage = web_sys::window().ok_or("no browser window")?.navigator().storage();
    let root: web_sys::FileSystemDirectoryHandle =
        JsFuture::from(storage.get_directory()).await.map_err(js_error)?.dyn_into().map_err(|_| "no storage folder".to_string())?;
    let options = web_sys::FileSystemGetDirectoryOptions::new();
    options.set_create(true);
    JsFuture::from(root.get_directory_handle_with_options(DIR, &options))
        .await
        .map_err(js_error)?
        .dyn_into()
        .map_err(|_| "no fonts folder".to_string())
}

/// Keep the font `name` with `bytes` for later visits, in the background (a kept font of the
/// same name is replaced).
pub fn keep(name: &str, bytes: &[u8]) {
    let Some(name) = stored_name(name) else { return };
    let data = js_sys::Uint8Array::from(bytes);
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(e) = write(&name, &data).await {
            log::warn!("font {name} was not kept in the browser: {e}");
        }
    });
}

async fn write(name: &str, data: &js_sys::Uint8Array) -> Result<(), String> {
    let dir = folder().await?;
    let options = web_sys::FileSystemGetFileOptions::new();
    options.set_create(true);
    let file: web_sys::FileSystemFileHandle =
        JsFuture::from(dir.get_file_handle_with_options(name, &options)).await.map_err(js_error)?.dyn_into().map_err(|_| "not a file".to_string())?;
    let stream: web_sys::FileSystemWritableFileStream =
        JsFuture::from(file.create_writable()).await.map_err(js_error)?.dyn_into().map_err(|_| "not writable".to_string())?;
    JsFuture::from(stream.write_with_buffer_source(data).map_err(js_error)?).await.map_err(js_error)?;
    JsFuture::from(stream.close()).await.map_err(js_error)?;
    Ok(())
}

/// Stop keeping the font `name` (it could not be loaded), in the background.
pub fn forget(name: &str) {
    let Some(name) = stored_name(name) else { return };
    wasm_bindgen_futures::spawn_local(async move {
        let removed = async {
            let dir = folder().await?;
            JsFuture::from(dir.remove_entry(&name)).await.map_err(js_error)
        };
        if let Err(e) = removed.await {
            log::warn!("font {name} was not removed from the browser: {e}");
        }
    });
}

/// Read the kept fonts in the background and hand them to `inbox`, which registers them on its
/// next frame.
pub fn load(inbox: crate::upload::Inbox) {
    wasm_bindgen_futures::spawn_local(async move {
        match read_all().await {
            Ok(fonts) if !fonts.is_empty() => inbox.keep_loaded(fonts),
            Ok(_) => {}
            Err(e) => log::warn!("fonts kept in the browser were not read: {e}"),
        }
    });
}

async fn read_all() -> Result<Vec<(String, Vec<u8>)>, String> {
    let dir = folder().await?;
    let entries = dir.values();
    let (mut fonts, mut bytes) = (Vec::new(), 0u64);
    while fonts.len() < MAX_LOAD_FILES {
        let next = JsFuture::from(entries.next().map_err(js_error)?).await.map_err(js_error)?;
        if js_sys::Reflect::get(&next, &"done".into()).is_ok_and(|d| d.as_bool() == Some(true)) {
            break;
        }
        let Ok(handle) = js_sys::Reflect::get(&next, &"value".into()).map_err(js_error)?.dyn_into::<web_sys::FileSystemFileHandle>() else { continue };
        let name = handle.name();
        if !crate::upload::is_font(&name) {
            continue;
        }
        let file: web_sys::File = JsFuture::from(handle.get_file()).await.map_err(js_error)?.dyn_into().map_err(|_| "not a file".to_string())?;
        let size = file.size();
        let len = if size.is_finite() && size >= 0.0 { size as u64 } else { u64::MAX };
        if bytes.saturating_add(len) > MAX_LOAD_BYTES {
            log::warn!("font {name} kept in the browser was not loaded: the kept fonts are too large together");
            continue;
        }
        bytes = bytes.saturating_add(len);
        let buffer = JsFuture::from(file.array_buffer()).await.map_err(js_error)?;
        fonts.push((name, js_sys::Uint8Array::new(&buffer).to_vec()));
    }
    Ok(fonts)
}

