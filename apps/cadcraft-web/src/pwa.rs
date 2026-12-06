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

/// Keep the app in the part of the page that can be seen: an on-screen keyboard covers the bottom
/// of the window, where the command line is. Android's browsers shrink the page for it
/// (`interactive-widget=resizes-content` in `index.html`); Safari on iPadOS and iOS only shrinks
/// the visual viewport, so the canvas follows it here (its height and its top, as Safari may
/// also scroll the page to show the focused text field). A host page lays out its own canvas.
pub fn follow_visible_area(embedded: bool, canvas: &web_sys::HtmlCanvasElement) {
    if embedded {
        return;
    }
    let Some(window) = web_sys::window() else { return };
    let Ok(viewport) = js_sys::Reflect::get(&window, &"visualViewport".into()) else { return };
    let Ok(target) = viewport.clone().dyn_into::<web_sys::EventTarget>() else { return };
    let canvas = canvas.clone();
    let fit = move || {
        let number = |name: &str| js_sys::Reflect::get(&viewport, &name.into()).ok().and_then(|v| v.as_f64()).filter(|v| v.is_finite());
        let (Some(height), Some(top)) = (number("height"), number("offsetTop")) else { return };
        let full = window.inner_height().ok().and_then(|h| h.as_f64()).unwrap_or(height);
        let style = canvas.style();
        // The whole window again (no keyboard): back to the stylesheet's layout.
        let result = if height >= full - 1.0 && top <= 0.0 {
            style.remove_property("height").and(style.remove_property("top")).and(style.remove_property("bottom")).map(|_| ())
        } else {
            style
                .set_property("height", &format!("{height}px"))
                .and(style.set_property("top", &format!("{top}px")))
                .and(style.set_property("bottom", "auto"))
        };
        if let Err(e) = result {
            log::warn!("the drawing area could not follow the on-screen keyboard: {e:?}");
        }
    };
    let fit = wasm_bindgen::closure::Closure::<dyn FnMut()>::new(fit).into_js_value();
    for event in ["resize", "scroll"] {
        if let Err(e) = target.add_event_listener_with_callback(event, fit.unchecked_ref()) {
            log::warn!("the drawing area will not follow the on-screen keyboard: {e:?}");
        }
    }
}
