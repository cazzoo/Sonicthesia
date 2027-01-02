//! Everything that differs between the desktop app and the browser one.
//!
//! Native code gets thin re-exports of `std` (and `rfd`, `ureq`, `webbrowser`): behaviour
//! is unchanged. The browser build (`wasm32-unknown-unknown`, one thread) gets the same
//! signatures over an in-memory file tree ([`memfs`]) and the browser's own APIs.
//!
//! Shared code must reach the file system, clocks, threads, dialogs and the network only
//! through this crate; `clippy.toml` at the workspace root enforces it.
// This crate is the one place allowed to use what `clippy.toml` bans elsewhere.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

mod http_types;
pub mod memfs;
#[cfg(any(target_arch = "wasm32", test))]
pub mod sqlite_vfs;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{dialog, fs, http, open_url, process, task};

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{dialog, fs, http, open_url, process, task};

/// Clocks: `std::time` natively, the browser's clocks on the web.
pub mod time {
    pub use std::time::Duration;
    pub use web_time::{Instant, SystemTime, SystemTimeError, UNIX_EPOCH};
}

/// What this build can do. Scenes use it to hide controls that cannot exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Caps {
    /// The player can point the game at folders of their own.
    pub folders: bool,
    /// The player can choose the audio output device.
    pub audio_device_choice: bool,
    /// Songs and options can be given on the command line.
    pub desktop_launch_args: bool,
}

pub const fn caps() -> Caps {
    let desktop = !cfg!(target_arch = "wasm32");
    Caps {
        folders: desktop,
        audio_device_choice: desktop,
        desktop_launch_args: desktop,
    }
}

/// Call once, before anything else. Natively there is nothing to set up; on the web it
/// makes SQLite keep its databases in [`memfs`].
pub fn init() {
    #[cfg(target_arch = "wasm32")]
    if let Err(code) = sqlite_vfs::register(memfs::global(), c"sonicthesia-memfs", true) {
        log::error!("could not register the SQLite file system: {code}");
    }
}
