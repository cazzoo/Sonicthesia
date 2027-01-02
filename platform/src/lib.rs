//! Everything that differs between the desktop app and the browser one.
//!
//! Native code gets thin re-exports of `std` (and `rfd`, `ureq`, `webbrowser`): behaviour
//! is unchanged. The browser build (`wasm32-unknown-unknown`, one thread) gets the same
//! signatures over an in-memory file tree ([`memfs`]) and the browser's own APIs.
//!
//! Shared code must reach the file system, clocks, threads, dialogs and the network only
//! through this crate; `tests/web_safe_sources.rs` enforces it.

#[cfg(any(target_arch = "wasm32", test))]
pub mod flush_schedule;
mod http_types;
pub mod memfs;
pub mod pick;
#[cfg(any(target_arch = "wasm32", test))]
pub mod sqlite_vfs;

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(all(not(target_arch = "wasm32"), feature = "desktop"))]
pub use native::{OPEN_URL_FAILED, dialog, http, open_url};
#[cfg(not(target_arch = "wasm32"))]
pub use native::{fs, process, task};

#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{
    OPEN_URL_FAILED, dialog, fs, host, http, open_url, page_origin, process, storage, task,
};

/// Saving the player's files: the disk does it natively.
#[cfg(not(target_arch = "wasm32"))]
pub mod storage {
    /// A message for the player about saving, once. Never one natively.
    pub fn take_notice() -> Option<&'static str> {
        None
    }
}

/// Clocks: `std::time` natively, the browser's clocks on the web.
pub mod time {
    pub use std::time::Duration;
    pub use web_time::{Instant, SystemTime, SystemTimeError, UNIX_EPOCH};

    /// For libraries that only take `std`'s type. Only its arithmetic works on the web:
    /// never ask it for the time.
    pub fn to_std(time: SystemTime) -> std::time::SystemTime {
        #[cfg(not(target_arch = "wasm32"))]
        return time;
        #[cfg(target_arch = "wasm32")]
        return match time.duration_since(UNIX_EPOCH) {
            Ok(after) => std::time::UNIX_EPOCH + after,
            Err(before) => std::time::UNIX_EPOCH - before.duration(),
        };
    }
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
    /// Typing may need an on-screen keyboard that the game has to ask for, and text then
    /// arrives composed, as from an input method.
    pub soft_keyboard: bool,
    /// A key should sound from the input's own callback: waiting for a frame is heard.
    pub sound_keys_on_arrival: bool,
}

pub const fn caps() -> Caps {
    let desktop = !cfg!(target_arch = "wasm32");
    Caps {
        folders: desktop,
        audio_device_choice: desktop,
        desktop_launch_args: desktop,
        soft_keyboard: !desktop,
        sound_keys_on_arrival: !desktop,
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

/// Sends log messages to stderr, warnings and above unless `RUST_LOG` says otherwise.
#[cfg(feature = "desktop")]
pub fn init_logging() {
    #[cfg(not(target_arch = "wasm32"))]
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("warn")).init();
}
