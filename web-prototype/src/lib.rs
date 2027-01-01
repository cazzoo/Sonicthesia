//! Sound engine of the browser latency prototype: a plain C ABI over [`engine::Engine`], so
//! that the WebAssembly module has no imports and can be instantiated inside an AudioWorklet.
//!
//! All calls come from one thread. Before `engine_new`, every call does nothing and returns
//! zero or null.

pub mod engine;
pub mod song;

use std::cell::RefCell;

use engine::Engine;

thread_local! {
    static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
}

fn with<R: Default>(f: impl FnOnce(&mut Engine) -> R) -> R {
    ENGINE.with_borrow_mut(|engine| engine.as_mut().map(f).unwrap_or_default())
}

/// A byte buffer of `len` for the caller to fill.
///
/// # Safety
/// Always safe to call. The buffer must be freed with [`dealloc`] and the same `len`.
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

/// # Safety
/// Always safe to call; replaces the previous engine and invalidates its pointers.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn engine_new(sample_rate: f32) {
    ENGINE.set(Engine::new(sample_rate).ok());
}

/// Loads an SF2 bank. Returns 0 on success.
///
/// # Safety
/// `ptr` must point to `len` initialised bytes; they are copied and not kept.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn engine_load_bank(ptr: *const u8, len: usize) -> i32 {
    // SAFETY: guaranteed by the caller.
    let data = unsafe { std::slice::from_raw_parts(ptr, len) };
    ENGINE.with_borrow_mut(|e| {
        let loaded = e.as_mut().is_some_and(|e| e.load_bank(data).is_ok());
        i32::from(!loaded)
    })
}

/// Loads a MIDI file. Returns 0 on success.
///
/// # Safety
/// `ptr` must point to `len` initialised bytes; they are copied and not kept.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub unsafe extern "C" fn song_load(ptr: *const u8, len: usize) -> i32 {
    // SAFETY: guaranteed by the caller.
    let data = unsafe { std::slice::from_raw_parts(ptr, len) };
    ENGINE.with_borrow_mut(|e| {
        let loaded = e.as_mut().is_some_and(|e| e.load_song(data).is_ok());
        i32::from(!loaded)
    })
}

/// # Safety
/// Always safe to call; out-of-range keys are ignored.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn note_on(key: u32, vel: u32) {
    with(|e| e.note_on(key.min(255) as u8, vel.min(127) as u8));
}

/// # Safety
/// Always safe to call; out-of-range keys are ignored.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn note_off(key: u32) {
    with(|e| e.note_off(key.min(255) as u8));
}

/// Sustain pedal, 0 to 127.
///
/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn pedal(value: u32) {
    with(|e| e.pedal(value.min(127) as u8));
}

/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_play() {
    with(Engine::play);
}

/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_pause() {
    with(Engine::pause);
}

/// # Safety
/// Always safe to call; the target is clamped to the song.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_seek(seconds: f64) {
    with(|e| e.seek(seconds));
}

/// 1 while the song plays.
///
/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_playing() -> i32 {
    with(|e| i32::from(e.playing()))
}

/// Seconds.
///
/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_position() -> f64 {
    with(|e| e.position())
}

/// Seconds.
///
/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_duration() -> f64 {
    with(|e| e.duration())
}

/// `hand`: 0 right, 1 left.
///
/// # Safety
/// Always safe to call; other hands are ignored.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_set_hand_heard(hand: u32, on: i32) {
    with(|e| e.set_hand_heard(hand.min(255) as u8, on != 0));
}

/// Flat `start, end, key, hand` per note; [`song_notes_len`] floats.
///
/// # Safety
/// The pointer is valid until the next `song_load` or `engine_new`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_notes_ptr() -> *const f32 {
    ENGINE.with_borrow(|e| {
        e.as_ref()
            .map_or(std::ptr::null(), |e| e.song_notes().as_ptr())
    })
}

/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn song_notes_len() -> usize {
    with(|e| e.song_notes().len())
}

/// Neutral width and height, sharp width and height, then `note, x, width, height, is_sharp`
/// per key; [`layout_len`] floats.
///
/// # Safety
/// The pointer is valid until the next `engine_new`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn layout_ptr() -> *const f32 {
    ENGINE.with_borrow(|e| e.as_ref().map_or(std::ptr::null(), |e| e.layout().as_ptr()))
}

/// # Safety
/// Always safe to call.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn layout_len() -> usize {
    with(|e| e.layout().len())
}

/// Renders `frames` and returns `2 * frames` floats: left channel, then right.
///
/// # Safety
/// The pointer is valid until the next `render` or `engine_new`.
#[cfg_attr(target_arch = "wasm32", unsafe(no_mangle))]
pub extern "C" fn render(frames: usize) -> *const f32 {
    ENGINE.with_borrow_mut(|e| {
        e.as_mut()
            .map_or(std::ptr::null(), |e| e.render(frames).as_ptr())
    })
}
