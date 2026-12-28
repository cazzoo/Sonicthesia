//! One frame of input, captured from `gfx` (or injected by tests and the gallery).

use std::cell::{Cell, RefCell};

use crate::gfx::{self, EditEvent, KeyCode, MouseButton};

#[derive(Clone, Default, Debug)]
pub struct FrameInput {
    /// Virtual canvas px.
    pub pointer: (f32, f32),
    /// Went down this frame.
    pub primary_pressed: bool,
    pub primary_down: bool,
    pub primary_released: bool,
    /// Pressed this frame, no repeat.
    pub keys: Vec<KeyCode>,
    pub shift: bool,
    /// Notches.
    pub wheel: (f32, f32),
    pub typed: String,
    pub backspaces: usize,
    /// Text, clipboard and key events in order, for multi-line editing.
    pub edits: Vec<EditEvent>,
    /// Seconds.
    pub now: f64,
    /// The window lost focus this frame.
    pub focus_lost: bool,
}

/// The pointer part of the frame, `Copy` so hot paths do not clone the whole input.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pointer {
    pub pos: (f32, f32),
    pub pressed: bool,
    pub down: bool,
    pub released: bool,
}

pub(super) const ALL_KEYS: [KeyCode; 21] = [
    KeyCode::Escape,
    KeyCode::Enter,
    KeyCode::Space,
    KeyCode::Up,
    KeyCode::Down,
    KeyCode::F3,
    KeyCode::R,
    KeyCode::Left,
    KeyCode::Right,
    KeyCode::L,
    KeyCode::W,
    KeyCode::M,
    KeyCode::Delete,
    KeyCode::Backspace,
    KeyCode::Z,
    KeyCode::Tab,
    KeyCode::Home,
    KeyCode::End,
    KeyCode::PageUp,
    KeyCode::PageDown,
    KeyCode::T,
];

thread_local! {
    static INPUT: RefCell<FrameInput> = RefCell::new(FrameInput::default());
    static PREV_DOWN: Cell<bool> = const { Cell::new(false) };
}

/// A clone of this frame's input. Kit queries are valid only between `kit::begin_frame`
/// and `kit::end_frame` (a scene's render).
pub fn input() -> FrameInput {
    debug_assert!(
        in_frame(),
        "kit::input() called outside begin_frame/end_frame"
    );
    INPUT.with_borrow(|i| i.clone())
}

thread_local! {
    static IN_FRAME: Cell<bool> = const { Cell::new(false) };
}

pub(super) fn in_frame() -> bool {
    IN_FRAME.with(|f| f.get())
}

pub(super) fn set_in_frame(on: bool) {
    IN_FRAME.with(|f| f.set(on));
}

pub(super) fn set(input: FrameInput) {
    INPUT.with_borrow_mut(|i| *i = input);
}

/// Read this frame's input from `gfx`; "released" comes from the previous frame's `down`.
pub(super) fn capture() -> FrameInput {
    let down = gfx::raw_mouse_button_down(MouseButton::Left);
    let pressed = gfx::raw_mouse_button_pressed(MouseButton::Left);
    let released = released(PREV_DOWN.with(|p| p.replace(down)), pressed, down);
    FrameInput {
        pointer: crate::virtual_resolution::vmouse(),
        primary_pressed: pressed,
        primary_down: down,
        primary_released: released,
        keys: ALL_KEYS
            .into_iter()
            .filter(|k| gfx::is_key_pressed(*k))
            .collect(),
        shift: gfx::shift_down(),
        wheel: gfx::mouse_wheel(),
        typed: gfx::typed_text(),
        backspaces: gfx::backspaces(),
        edits: gfx::edit_events(),
        now: gfx::get_time(),
        focus_lost: gfx::window_focus_lost(),
    }
}

pub(super) fn pointer() -> Pointer {
    INPUT.with_borrow(|i| Pointer {
        pos: i.pointer,
        pressed: i.primary_pressed,
        down: i.primary_down,
        released: i.primary_released,
    })
}

pub(super) fn wheel() -> (f32, f32) {
    INPUT.with_borrow(|i| i.wheel)
}

pub(crate) fn now() -> f64 {
    INPUT.with_borrow(|i| i.now)
}

pub(super) fn key_pressed(key: KeyCode) -> bool {
    INPUT.with_borrow(|i| i.keys.contains(&key))
}

pub(super) fn shift() -> bool {
    INPUT.with_borrow(|i| i.shift)
}

/// A tap can press and release within one frame (`pressed` but not `down`).
fn released(prev_down: bool, pressed: bool, down: bool) -> bool {
    (prev_down || pressed) && !down
}

#[cfg(test)]
mod tests {
    use super::released;

    #[test]
    fn release_includes_same_frame_tap() {
        assert!(released(true, false, false));
        assert!(released(false, true, false));
        assert!(!released(false, false, false));
        assert!(!released(true, false, true));
        assert!(!released(false, true, true));
    }
}
