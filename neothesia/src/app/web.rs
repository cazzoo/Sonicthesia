//! What the page calls to run the app in a browser: open the saved files, mount the bundled
//! ones, start. A child of `app` so that it can reach the app inside eframe.

use eframe::WebRunner;
use wasm_bindgen::prelude::*;

use super::{EguiApp, create_app};

/// Loads the saved files. Answers `"ok"`, `"unavailable"` (nothing will be kept), `"newer"`
/// or `"unreadable"`; the saved files are left as they are in all cases.
#[wasm_bindgen]
pub async fn open_storage() -> String {
    use platform::storage::OpenError;
    match platform::storage::open().await {
        Ok(()) => "ok",
        Err(e) => {
            log::error!("saved files: {e:?}");
            match e {
                OpenError::Unavailable(_) => "unavailable",
                OpenError::Newer => "newer",
                OpenError::Unreadable(_) => "unreadable",
            }
        }
    }
    .to_string()
}

/// Puts a file shipped with the game at `path`, read-only and never saved.
#[wasm_bindgen]
pub fn mount_file(path: String, data: Vec<u8>) -> Result<(), JsValue> {
    platform::memfs::global()
        .mount(&path, data)
        .map_err(|e| JsValue::from_str(&format!("{path}: {e}")))
}

/// Runs the app on `canvas`.
#[wasm_bindgen]
pub async fn start(canvas: web_sys::HtmlCanvasElement) -> Result<(), JsValue> {
    // Once per page: a second call would find a logger in place, which is fine.
    let _ = eframe::WebLogger::init(log::LevelFilter::Warn);
    let runner = WebRunner::new();
    // After eframe's own hook, which it chains to: nothing is saved past this point.
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        platform::host::crashed(&info.to_string());
        previous(info);
    }));

    // Before the app is made: it asks for its account at once.
    if let Some(origin) = platform::page_origin() {
        crate::community::server_url::use_page_origin(origin).await;
    }

    let options = eframe::WebOptions {
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    runner
        .start(canvas, options, Box::new(|cc| Ok(Box::new(create_app(cc)))))
        .await?;

    // The runner lives as long as the page: these closures keep it. Closing the page is a
    // quit: the app is dropped as natively, so that drafts and settings are written.
    platform::storage::start(move || {
        if let Some(mut app) = runner.app_mut::<EguiApp>() {
            app.drop_app();
        }
    })
}

/// For the smoke test of the crash page: a panic as the game would have one.
#[wasm_bindgen]
pub fn panic_for_tests() {
    let _ = platform::task::spawn("panic", || panic!("a panic asked for by the test"));
}
