//! The browser side.

pub mod dialog;
pub mod fs;
pub mod host;
pub mod storage;
pub mod task;

/// Opens `url` in a new tab. When the browser blocks that, the page shows the link and
/// this is an error.
pub fn open_url(url: &str) -> std::io::Result<()> {
    if host::open_url(url) {
        Ok(())
    } else {
        Err(std::io::Error::other("the browser did not open the page"))
    }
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
