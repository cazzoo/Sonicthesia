//! Keyboard and mouse state for the current frame, read from egui once per pass.

use std::cell::RefCell;

use egui::{Event, Key, MouseWheelUnit, PointerButton};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyCode {
    Escape,
    Enter,
    Space,
    Up,
    Down,
    F3,
    R,
    Left,
    Right,
    L,
    W,
    M,
    Delete,
    Backspace,
    Z,
    Tab,
    Home,
    End,
    PageUp,
    PageDown,
    T,
}

impl KeyCode {
    fn to_egui(self) -> Key {
        match self {
            KeyCode::Escape => Key::Escape,
            KeyCode::Enter => Key::Enter,
            KeyCode::Space => Key::Space,
            KeyCode::Up => Key::ArrowUp,
            KeyCode::Down => Key::ArrowDown,
            KeyCode::F3 => Key::F3,
            KeyCode::R => Key::R,
            KeyCode::Left => Key::ArrowLeft,
            KeyCode::Right => Key::ArrowRight,
            KeyCode::L => Key::L,
            KeyCode::W => Key::W,
            KeyCode::M => Key::M,
            KeyCode::Delete => Key::Delete,
            KeyCode::Backspace => Key::Backspace,
            KeyCode::Z => Key::Z,
            KeyCode::Tab => Key::Tab,
            KeyCode::Home => Key::Home,
            KeyCode::End => Key::End,
            KeyCode::PageUp => Key::PageUp,
            KeyCode::PageDown => Key::PageDown,
            KeyCode::T => Key::T,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MouseButton {
    Left,
}

impl MouseButton {
    fn to_egui(self) -> PointerButton {
        match self {
            MouseButton::Left => PointerButton::Primary,
        }
    }
}

/// What happened since the last frame.
#[derive(Default)]
struct Input {
    /// Keys that went down this frame (key repeat excluded).
    pressed: Vec<Key>,
    buttons_pressed: Vec<PointerButton>,
    buttons_down: Vec<PointerButton>,
    /// Legacy pointer getters report no buttons this frame (see `suppress_pointer`).
    pointer_suppressed: bool,
    /// Keys that went up this frame.
    released: Vec<Key>,
    /// Keys currently held.
    keys_down: Vec<Key>,
    /// The piano keys held when `piano_keys` last ran, for the release diff.
    prev_piano_down: Vec<Key>,
    pointer: egui::Pos2,
    /// Wheel movement in notches (+y is away from the user).
    wheel: egui::Vec2,
    /// Text typed this frame (printable characters, pasted text).
    typed: String,
    /// Backspace presses this frame, key repeat included.
    backspaces: usize,
    fps: f32,
    shift: bool,
    command: bool,
    ctrl: bool,
}

thread_local! {
    static INPUT: RefCell<Input> = RefCell::new(Input::default());
}

/// Points per wheel notch, for devices that report pixels.
const POINTS_PER_NOTCH: f32 = 50.0;

pub(super) fn capture(ctx: &egui::Context) {
    ctx.input(|i| {
        INPUT.with_borrow_mut(|s| {
            s.pressed.clear();
            s.released.clear();
            s.pointer_suppressed = false;
            s.buttons_pressed.clear();
            s.wheel = egui::Vec2::ZERO;
            s.typed.clear();
            s.backspaces = 0;
            for event in &i.events {
                match event {
                    Event::Key {
                        key: Key::Backspace,
                        pressed: true,
                        ..
                    } => s.backspaces += 1,
                    Event::Key {
                        key,
                        pressed: true,
                        repeat: false,
                        ..
                    } => s.pressed.push(*key),
                    Event::Key {
                        key,
                        pressed: false,
                        ..
                    } => s.released.push(*key),
                    Event::Text(t) | Event::Paste(t) => {
                        s.typed.extend(t.chars().filter(|c| !c.is_control()));
                    }
                    Event::PointerButton {
                        button, pressed, ..
                    } => {
                        if *pressed {
                            s.buttons_pressed.push(*button);
                        }
                    }
                    Event::MouseWheel { unit, delta, .. } => {
                        s.wheel += match unit {
                            MouseWheelUnit::Line => *delta,
                            MouseWheelUnit::Point => *delta / POINTS_PER_NOTCH,
                            MouseWheelUnit::Page => *delta * 3.0,
                        };
                    }
                    _ => {}
                }
            }
            s.keys_down.clear();
            s.keys_down.extend(i.keys_down.iter().copied());
            s.buttons_down.clear();
            for b in [
                PointerButton::Primary,
                PointerButton::Secondary,
                PointerButton::Middle,
            ] {
                if i.pointer.button_down(b) {
                    s.buttons_down.push(b);
                }
            }
            if let Some(p) = i.pointer.latest_pos() {
                s.pointer = p;
            }
            s.shift = i.modifiers.shift;
            s.command = i.modifiers.command;
            s.ctrl = i.modifiers.ctrl;
            if i.stable_dt > 0.0 {
                s.fps = 1.0 / i.stable_dt;
            }
        })
    });
}

pub fn is_key_pressed(key: KeyCode) -> bool {
    INPUT.with_borrow(|s| s.pressed.contains(&key.to_egui()))
}

/// The computer-keyboard piano keys (letters, Z and X) pressed and released this frame.
/// Releases also come from the held-keys diff, so a key let go while another window had the
/// focus is not missed. With `consume`, the pressed keys are hidden from [`is_key_pressed`].
/// Call it once per frame, before the scene reads keys.
pub fn piano_keys(consume: bool) -> (Vec<Key>, Vec<Key>) {
    INPUT.with_borrow_mut(|s| {
        let is_piano = |k: &Key| crate::computer_keyboard::is_piano_key(*k);
        let pressed: Vec<Key> = s.pressed.iter().copied().filter(is_piano).collect();
        let mut released: Vec<Key> = s.released.iter().copied().filter(is_piano).collect();
        for k in &s.prev_piano_down {
            if !s.keys_down.contains(k) && !released.contains(k) {
                released.push(*k);
            }
        }
        s.prev_piano_down = s.keys_down.iter().copied().filter(is_piano).collect();
        if consume {
            s.pressed.retain(|k| !is_piano(k));
        }
        (pressed, released)
    })
}

/// The key is held down right now (key repeat does not matter).
pub fn is_key_down(key: KeyCode) -> bool {
    INPUT.with_borrow(|s| s.keys_down.contains(&key.to_egui()))
}

/// Printable text typed (or pasted) this frame.
pub fn typed_text() -> String {
    INPUT.with_borrow(|s| s.typed.clone())
}

/// Backspace presses this frame.
pub fn backspaces() -> usize {
    INPUT.with_borrow(|s| s.backspaces)
}

/// Hide the pointer buttons from [`is_mouse_button_pressed`] / [`is_mouse_button_down`] for
/// the rest of this frame (a toast or overlay owns the pointer there). The kit reads the
/// `raw_` getters, which are not affected.
pub fn suppress_pointer() {
    INPUT.with_borrow_mut(|s| s.pointer_suppressed = true);
}

pub fn is_mouse_button_pressed(button: MouseButton) -> bool {
    INPUT.with_borrow(|s| !s.pointer_suppressed && s.buttons_pressed.contains(&button.to_egui()))
}

pub fn is_mouse_button_down(button: MouseButton) -> bool {
    INPUT.with_borrow(|s| !s.pointer_suppressed && s.buttons_down.contains(&button.to_egui()))
}

/// Like [`is_mouse_button_pressed`], ignoring [`suppress_pointer`].
pub fn raw_mouse_button_pressed(button: MouseButton) -> bool {
    INPUT.with_borrow(|s| s.buttons_pressed.contains(&button.to_egui()))
}

/// Like [`is_mouse_button_down`], ignoring [`suppress_pointer`].
pub fn raw_mouse_button_down(button: MouseButton) -> bool {
    INPUT.with_borrow(|s| s.buttons_down.contains(&button.to_egui()))
}

#[cfg(test)]
mod suppress_tests {
    use super::*;

    #[test]
    fn suppressed_pointer_hides_buttons_from_legacy_getters_only() {
        INPUT.with_borrow_mut(|s| {
            s.pointer_suppressed = false;
            s.buttons_pressed = vec![PointerButton::Primary];
            s.buttons_down = vec![PointerButton::Primary];
        });
        assert!(is_mouse_button_pressed(MouseButton::Left));
        suppress_pointer();
        assert!(!is_mouse_button_pressed(MouseButton::Left));
        assert!(!is_mouse_button_down(MouseButton::Left));
        assert!(raw_mouse_button_pressed(MouseButton::Left));
        assert!(raw_mouse_button_down(MouseButton::Left));
    }
}

/// Pointer position in window coordinates (egui points).
pub fn mouse_position() -> (f32, f32) {
    INPUT.with_borrow(|s| (s.pointer.x, s.pointer.y))
}

/// Wheel movement this frame, in notches.
pub fn mouse_wheel() -> (f32, f32) {
    INPUT.with_borrow(|s| (s.wheel.x, s.wheel.y))
}

/// Shift is held.
pub fn shift_down() -> bool {
    INPUT.with_borrow(|s| s.shift)
}

/// Ctrl (Cmd on macOS) is held.
pub fn command_down() -> bool {
    INPUT.with_borrow(|s| s.command)
}

/// Ctrl is held (Command on macOS does not count: see [`command_down`]).
pub fn ctrl_down() -> bool {
    INPUT.with_borrow(|s| s.ctrl)
}

pub fn get_fps() -> i32 {
    INPUT.with_borrow(|s| s.fps.round() as i32)
}

#[cfg(test)]
mod piano_tests {
    use super::*;

    fn set(pressed: &[Key], released: &[Key], down: &[Key]) {
        INPUT.with_borrow_mut(|s| {
            s.pressed = pressed.to_vec();
            s.released = released.to_vec();
            s.keys_down = down.to_vec();
        });
    }

    #[test]
    fn consuming_hides_piano_letters_from_is_key_pressed() {
        set(&[Key::W, Key::Escape, Key::Z], &[], &[Key::W, Key::Z]);
        let (pressed, _) = piano_keys(true);
        assert_eq!(pressed, [Key::W, Key::Z]);
        assert!(!is_key_pressed(KeyCode::W));
        assert!(!is_key_pressed(KeyCode::Z));
        assert!(is_key_pressed(KeyCode::Escape));
    }

    #[test]
    fn not_consuming_leaves_shortcuts_alone() {
        set(&[Key::W], &[], &[Key::W]);
        let (pressed, _) = piano_keys(false);
        assert_eq!(pressed, [Key::W]);
        assert!(is_key_pressed(KeyCode::W));
    }

    #[test]
    fn releases_come_from_the_down_diff_and_release_events_once() {
        set(&[Key::A, Key::D], &[], &[Key::A, Key::D, Key::Escape]);
        piano_keys(true);
        // A let go (diff), D let go and re-pressed-and-let-go inside the frame (event only).
        set(&[], &[Key::D], &[Key::Escape]);
        let (_, released) = piano_keys(true);
        assert_eq!(released, [Key::D, Key::A]);
        set(&[], &[], &[]);
        assert!(piano_keys(true).1.is_empty());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_keys_map_to_egui() {
        assert_eq!(KeyCode::Left.to_egui(), Key::ArrowLeft);
        assert_eq!(KeyCode::Right.to_egui(), Key::ArrowRight);
        assert_eq!(KeyCode::L.to_egui(), Key::L);
        assert_eq!(KeyCode::W.to_egui(), Key::W);
        assert_eq!(KeyCode::M.to_egui(), Key::M);
        assert_eq!(KeyCode::Tab.to_egui(), Key::Tab);
        assert_eq!(KeyCode::Home.to_egui(), Key::Home);
        assert_eq!(KeyCode::End.to_egui(), Key::End);
        assert_eq!(KeyCode::PageUp.to_egui(), Key::PageUp);
        assert_eq!(KeyCode::PageDown.to_egui(), Key::PageDown);
        assert_eq!(KeyCode::T.to_egui(), Key::T);
    }
}
