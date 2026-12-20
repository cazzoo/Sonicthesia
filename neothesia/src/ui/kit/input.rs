//! One frame of input, captured from `gfx` (or injected by tests and the gallery).

use std::cell::{Cell, RefCell};

use crate::gfx::{self, KeyCode, MouseButton};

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
    /// Seconds.
    pub now: f64,
}

/// The pointer part of the frame, `Copy` so hot paths do not clone the whole input.
#[derive(Clone, Copy, Debug)]
pub(super) struct Pointer {
    pub pos: (f32, f32),
    pub pressed: bool,
    pub down: bool,
    pub released: bool,
}

const ALL_KEYS: [KeyCode; 21] = [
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

/// A clone of this frame's input.
pub fn input() -> FrameInput {
    INPUT.with_borrow(|i| i.clone())
}

pub(super) fn set(input: FrameInput) {
    INPUT.with_borrow_mut(|i| *i = input);
}

/// Read this frame's input from `gfx`; "released" comes from the previous frame's `down`.
pub(super) fn capture() -> FrameInput {
    let down = gfx::is_mouse_button_down(MouseButton::Left);
    let released = PREV_DOWN.with(|p| p.replace(down)) && !down;
    FrameInput {
        pointer: crate::virtual_resolution::vmouse(),
        primary_pressed: gfx::is_mouse_button_pressed(MouseButton::Left),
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
        now: gfx::get_time(),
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

pub(super) fn now() -> f64 {
    INPUT.with_borrow(|i| i.now)
}

pub(super) fn key_pressed(key: KeyCode) -> bool {
    INPUT.with_borrow(|i| i.keys.contains(&key))
}

pub(super) fn shift() -> bool {
    INPUT.with_borrow(|i| i.shift)
}
