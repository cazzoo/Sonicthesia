//! What the page around the game does for it: `window.sonicthesiaHost`, set by the page's
//! script. Without it (another page), these do nothing.

use wasm_bindgen::{JsCast, JsValue};

fn host() -> Option<JsValue> {
    let window = web_sys::window()?;
    js_sys::Reflect::get(&window, &"sonicthesiaHost".into())
        .ok()
        .filter(|host| host.is_object())
}

fn call(name: &str, argument: &JsValue) -> Option<JsValue> {
    let host = host()?;
    let function: js_sys::Function = js_sys::Reflect::get(&host, &name.into())
        .ok()?
        .dyn_into()
        .ok()?;
    function.call1(&host, argument).ok()
}

/// The game is over for this page: nothing it holds may be saved any more.
pub fn crashed(message: &str) {
    call("crashed", &message.into());
}

/// Whether the page saw a crash (a panic, or a trap no panic hook sees).
pub fn is_dead() -> bool {
    host()
        .and_then(|host| js_sys::Reflect::get(&host, &"dead".into()).ok())
        .is_some_and(|dead| dead.is_truthy())
}

/// A banner above the game.
pub fn banner(message: &str) {
    call("banner", &message.into());
}

/// Opens a tab, or shows the link when the browser blocks it. `false` when blocked.
pub fn open_url(url: &str) -> bool {
    call("openUrl", &url.into()).is_some_and(|opened| opened.is_truthy())
}
