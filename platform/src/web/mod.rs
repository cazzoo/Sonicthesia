//! The browser side.

pub mod dialog;
pub mod fs;
pub mod host;
pub mod http;
pub mod storage;
pub mod task;

/// What to tell the player when [`open_url`] fails.
pub const OPEN_URL_FAILED: &str = "Your browser blocked the new tab. Use the link above.";

/// The origin the page was served from (`https://host:port`).
pub fn page_origin() -> Option<String> {
    web_sys::window()?.location().origin().ok()
}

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
