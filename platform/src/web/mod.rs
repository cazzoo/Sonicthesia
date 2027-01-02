//! The browser side.

pub mod dialog;
pub mod fs;
pub mod task;

/// Opens `url` in a new tab.
pub fn open_url(url: &str) -> std::io::Result<()> {
    let failed = || std::io::Error::other("the browser did not open the page");
    web_sys::window()
        .ok_or_else(failed)?
        .open_with_url_and_target_and_features(url, "_blank", "noopener")
        .map(drop)
        .map_err(|_| failed())
}

pub mod process {
    /// There is one process: this page.
    pub fn id() -> u32 {
        1
    }

    /// A page cannot close itself: this is fatal, and the page offers to reload.
    pub fn exit(code: i32) -> ! {
        panic!("the game stopped (code {code})")
    }
}

pub mod http {
    use std::time::Duration;

    pub use crate::http_types::{Error, Method, Response};

    /// Not built yet: every request is unreachable.
    pub async fn request(
        _method: Method,
        _url: &str,
        _headers: &[(&str, &str)],
        _body: Option<&[u8]>,
        _timeout: Duration,
    ) -> Result<Response, Error> {
        Err(Error::Unreachable(
            "no network access in the browser yet".to_string(),
        ))
    }
}
