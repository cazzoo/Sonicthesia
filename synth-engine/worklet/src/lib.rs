//! The synth as the browser's AudioWorklet runs it: a plain C ABI over
//! [`synth_engine::host::Host`], so that the module has no imports and can be instantiated
//! there. `web/synth-worklet.js` is the caller.
//!
//! All calls come from the audio thread. A panic (the decoder unwraps on a corrupt bank)
//! traps, and the caller then throws this instance away.

use std::cell::RefCell;

use synth_engine::host::Host;

thread_local! {
    static HOST: RefCell<Option<Host>> = const { RefCell::new(None) };
    static ERROR: RefCell<String> = const { RefCell::new(String::new()) };
}

fn with<R: Default>(f: impl FnOnce(&mut Host) -> R) -> R {
    HOST.with_borrow_mut(|host| host.as_mut().map(f).unwrap_or_default())
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn host_new(sample_rate: f32) {
    HOST.set(Some(Host::new(sample_rate)));
}

/// A byte buffer of `len` for the caller to fill, freed with [`dealloc`] and the same `len`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `ptr` must come from [`alloc`] with this `len`, and must not be used or freed again.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn dealloc(ptr: *mut u8, len: usize) {
    // SAFETY: the contract above gives back the boxed slice made by `alloc`.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// Applies one encoded command.
///
/// # Safety
/// `ptr` must point to `len` initialised bytes; they are not kept.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn command(ptr: *const u8, len: usize) {
    // SAFETY: guaranteed by the caller.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    with(|host| {
        host.command(bytes);
    });
}

/// Parses a bank under `ticket`. Returns 0, or 1 with the reason in [`error_ptr`].
///
/// # Safety
/// `ptr` must point to `len` initialised bytes; they are not kept.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn load(ticket: u32, ptr: *const u8, len: usize) -> i32 {
    // SAFETY: guaranteed by the caller.
    let bytes = unsafe { std::slice::from_raw_parts(ptr, len) };
    match with(|host| Some(host.load(ticket, bytes))) {
        Some(Ok(())) => 0,
        other => {
            let reason = other.and_then(Result::err).unwrap_or_default();
            ERROR.set(reason);
            1
        }
    }
}

/// The reason of the last failed [`load`], as [`error_len`] bytes of UTF-8.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn error_ptr() -> *const u8 {
    ERROR.with_borrow(|e| e.as_ptr())
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn error_len() -> usize {
    ERROR.with_borrow(String::len)
}

#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn silence() {
    with(Host::silence);
}

/// Renders `frames` and returns `2 * frames` floats: left channel, then right. The pointer
/// is valid until the next call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn render(frames: usize) -> *const f32 {
    HOST.with_borrow_mut(|host| {
        host.as_mut()
            .map_or(std::ptr::null(), |host| host.render(frames).as_ptr())
    })
}
