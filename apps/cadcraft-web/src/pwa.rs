//! The installable web app: "Add to Home Screen" on an iPad or phone, "Install" in a desktop
//! browser. `index.html` links the manifest and icons (`pwa/`); this registers the service worker
//! (`pwa/sw.js`) that keeps the app's files so it starts offline. The service worker only caches
//! the site's own files: drawings, autosaves and browser storage are not its business.
//!
//! It also tells the app whether the main pointer is a finger (`(pointer: coarse)`: a tablet or
//! phone, not a laptop that merely has a touch screen), so touch mode is on from the first frame.

use wasm_bindgen::JsCast as _;

/// The service worker's file, beside `index.html`.
const SERVICE_WORKER: &str = "sw.js";

/// Register the service worker, where the browser has them (a secure context: https or
/// localhost). Not inside a host page (`embedded`): that page decides about caching.
pub fn register(embedded: bool) {
    if embedded {
        return;
    }
    let Some(window) = web_sys::window() else { return };
    if !window.is_secure_context() {
        return;
    }
    let navigator = window.navigator();
    // `navigator.serviceWorker` is missing in some private modes and webviews.
    if !js_sys::Reflect::has(&navigator, &"serviceWorker".into()).unwrap_or(false) {
        return;
    }
    let Ok(container) = js_sys::Reflect::get(&navigator, &"serviceWorker".into()) else { return };
    let Ok(container) = container.dyn_into::<web_sys::ServiceWorkerContainer>() else { return };
    let promise = container.register(SERVICE_WORKER);
    wasm_bindgen_futures::spawn_local(async move {
        if let Err(error) = wasm_bindgen_futures::JsFuture::from(promise).await {
            log::warn!("the offline copy is not available: {error:?}");
        }
    });
}

/// Whether the browser says the main pointer is a finger.
pub fn coarse_pointer() -> bool {
    web_sys::window().and_then(|w| w.match_media("(pointer: coarse)").ok().flatten()).is_some_and(|q| q.matches())
}
