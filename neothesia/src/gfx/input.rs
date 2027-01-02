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

/// One thing a text editor reacts to, in the order it happened.
#[derive(Clone, Debug, PartialEq)]
pub enum EditEvent {
    Text(String),
    /// Clipboard text, line breaks included.
    Paste(String),
    Copy,
    Cut,
    /// A key press, repeats included. `command` is Ctrl (Cmd on macOS).
    Key {
        key: Key,
        shift: bool,
        command: bool,
    },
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
    /// The key position (physical key, or the logical one when the platform gives none) of
    /// each entry of `pressed`, in the same order.
    pressed_pos: Vec<Key>,
    /// Keys that went up this frame.
    released: Vec<Key>,
    /// Key positions that went up this frame.
    released_pos: Vec<Key>,
    /// Keys currently held.
    keys_down: Vec<Key>,
    /// The window lost focus this frame.
    focus_lost: bool,
    /// Key positions currently held; cleared when the window loses focus.
    pos_down: Vec<Key>,
    /// The piano key positions held when `piano_keys` last ran, for the release diff.
    prev_piano_down: Vec<Key>,
    pointer: egui::Pos2,
    /// Wheel movement in notches (+y is away from the user).
    wheel: egui::Vec2,
    /// Text typed this frame (printable characters, pasted text).
    typed: String,
    /// Backspace presses this frame, key repeat included.
    backspaces: usize,
    /// What a multi-line editor reads.
    edits: Vec<EditEvent>,
    fps: f32,
    shift: bool,
    command: bool,
    ctrl: bool,
    /// Learns the keyboard layout from the presses; it only observes them.
    layout_detector: crate::computer_keyboard::LayoutDetector,
    /// A layout decided and not yet taken by [`take_detected_layout`].
    detected_layout: Option<neothesia_core::config::ComputerKeyboardLayout>,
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
            s.pressed_pos.clear();
            s.released.clear();
            s.released_pos.clear();
            s.pointer_suppressed = false;
            s.focus_lost = false;
            s.buttons_pressed.clear();
            s.wheel = egui::Vec2::ZERO;
            s.typed.clear();
            s.backspaces = 0;
            s.edits.clear();
            for event in &i.events {
                if let Event::Key {
                    key,
                    physical_key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                } = event
                    && let Some(layout) =
                        s.layout_detector
                            .observe_press(*physical_key, *key, *modifiers)
                {
                    s.detected_layout = Some(layout);
                }
                match event {
                    Event::Text(t) => s.edits.push(EditEvent::Text(t.clone())),
                    Event::Paste(t) => s.edits.push(EditEvent::Paste(t.clone())),
                    Event::Copy => s.edits.push(EditEvent::Copy),
                    Event::Cut => s.edits.push(EditEvent::Cut),
                    Event::Key {
                        key,
                        pressed: true,
                        modifiers,
                        ..
                    } => s.edits.push(EditEvent::Key {
                        key: *key,
                        shift: modifiers.shift,
                        command: modifiers.command,
                    }),
                    // An on-screen keyboard composes words and corrects them.
                    Event::Ime(egui::ImeEvent::Commit(t)) if platform::caps().soft_keyboard => {
                        s.edits.push(EditEvent::Text(t.clone()));
                        s.typed.extend(t.chars().filter(|c| !c.is_control()));
                    }
                    Event::Ime(egui::ImeEvent::DeleteSurrounding { before_chars, .. })
                        if platform::caps().soft_keyboard =>
                    {
                        s.backspaces += before_chars;
                        let backspace = EditEvent::Key {
                            key: Key::Backspace,
                            shift: false,
                            command: false,
                        };
                        s.edits
                            .extend(std::iter::repeat_n(backspace, *before_chars));
                    }
                    _ => {}
                }
                match event {
                    Event::Key {
                        key: Key::Backspace,
                        pressed: true,
                        ..
                    } => s.backspaces += 1,
                    Event::Key {
                        key,
                        physical_key,
                        pressed: true,
                        repeat: false,
                        ..
                    } => {
                        let pos = physical_key.unwrap_or(*key);
                        s.pressed.push(*key);
                        s.pressed_pos.push(pos);
                        if !s.pos_down.contains(&pos) {
                            s.pos_down.push(pos);
                        }
                    }
                    Event::Key {
                        key,
                        physical_key,
                        pressed: false,
                        ..
                    } => {
                        let pos = physical_key.unwrap_or(*key);
                        s.released.push(*key);
                        s.released_pos.push(pos);
                        s.pos_down.retain(|k| *k != pos);
                    }
                    Event::WindowFocused(false) => {
                        s.pos_down.clear();
                        s.focus_lost = true;
                    }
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

/// The computer-keyboard piano keys (the QWERTY letters A W S E D F T G Y H U J K, and Z and
/// X) pressed and released this frame, by key position: a QWERTZ or AZERTY keyboard has the
/// same physical layout. Releases also come from the held-keys diff, so a key let go while
/// another window had the focus is not missed. With `consume`, the pressed keys are hidden
/// from [`is_key_pressed`]. Call it once per frame, before the scene reads keys.
pub fn piano_keys(consume: bool) -> (Vec<Key>, Vec<Key>) {
    INPUT.with_borrow_mut(|s| {
        let is_piano = |k: &Key| crate::computer_keyboard::is_piano_key(*k);
        let pressed: Vec<Key> = s.pressed_pos.iter().copied().filter(is_piano).collect();
        let mut released: Vec<Key> = s.released_pos.iter().copied().filter(is_piano).collect();
        for k in &s.prev_piano_down {
            if !s.pos_down.contains(k) && !released.contains(k) {
                released.push(*k);
            }
        }
        s.prev_piano_down = s.pos_down.iter().copied().filter(is_piano).collect();
        if consume {
            let hidden: Vec<bool> = s.pressed_pos.iter().map(is_piano).collect();
            let mut i = 0;
            s.pressed.retain(|_| {
                i += 1;
                !hidden[i - 1]
            });
            s.pressed_pos.retain(|k| !is_piano(k));
        }
        (pressed, released)
    })
}

/// The layout that key presses decided since the last call, when it is a new one. Every press
/// counts, typing in a text field included.
pub fn take_detected_layout() -> Option<neothesia_core::config::ComputerKeyboardLayout> {
    INPUT.with_borrow_mut(|s| s.detected_layout.take())
}

/// The key is held down right now (key repeat does not matter).
pub fn is_key_down(key: KeyCode) -> bool {
    INPUT.with_borrow(|s| s.keys_down.contains(&key.to_egui()))
}

/// Printable text typed (or pasted) this frame.
pub fn typed_text() -> String {
    INPUT.with_borrow(|s| s.typed.clone())
}

/// Text, clipboard and key events of this frame, in order.
pub fn edit_events() -> Vec<EditEvent> {
    INPUT.with_borrow(|s| s.edits.clone())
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

/// The window lost focus this frame: a drag in progress will not see its release.
pub fn window_focus_lost() -> bool {
    INPUT.with_borrow(|s| s.focus_lost)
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

    /// One egui pass with these key events, read through `capture` like the app does. A key is
    /// `(logical, physical, pressed)`; `Context::run_ui` returns after the pass, so the input
    /// is the pass that saw the events.
    fn feed(keys: &[(Key, Option<Key>, bool)]) {
        let events = keys
            .iter()
            .map(|&(key, physical_key, pressed)| Event::Key {
                key,
                physical_key,
                pressed,
                repeat: false,
                modifiers: Default::default(),
            })
            .collect();
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| capture(ui.ctx()),
        );
        out.textures_delta.clear();
    }

    fn down(key: Key) -> (Key, Option<Key>, bool) {
        (key, Some(key), true)
    }

    #[test]
    fn consuming_hides_piano_letters_from_is_key_pressed() {
        feed(&[down(Key::W), down(Key::Escape), down(Key::Z)]);
        let (pressed, _) = piano_keys(true);
        assert_eq!(pressed, [Key::W, Key::Z]);
        assert!(!is_key_pressed(KeyCode::W));
        assert!(!is_key_pressed(KeyCode::Z));
        assert!(is_key_pressed(KeyCode::Escape));
    }

    #[test]
    fn not_consuming_leaves_shortcuts_alone() {
        feed(&[down(Key::W)]);
        let (pressed, _) = piano_keys(false);
        assert_eq!(pressed, [Key::W]);
        assert!(is_key_pressed(KeyCode::W));
    }

    #[test]
    fn releases_come_from_the_down_diff_and_release_events_once() {
        feed(&[down(Key::A), down(Key::D), down(Key::Escape)]);
        piano_keys(true);
        // A let go while another window had the focus (the diff), D let go by an event.
        INPUT.with_borrow_mut(|s| s.pos_down.retain(|k| *k != Key::A));
        feed(&[(Key::D, Some(Key::D), false)]);
        let (_, released) = piano_keys(true);
        assert_eq!(released, [Key::D, Key::A]);
        feed(&[]);
        assert!(piano_keys(true).1.is_empty());
    }

    #[test]
    fn a_qwertz_keyboard_plays_by_position_so_its_z_is_not_an_octave_key() {
        // The key where QWERTY has Y types Z on QWERTZ.
        feed(&[(Key::Z, Some(Key::Y), true)]);
        let (pressed, _) = piano_keys(true);
        assert_eq!(pressed, [Key::Y]);
        assert_eq!(crate::computer_keyboard::key_note(pressed[0], 0), Some(68));
        assert!(
            !is_key_pressed(KeyCode::Z),
            "the letter it types is hidden too"
        );
    }

    #[test]
    fn an_azerty_keyboard_plays_c4_from_the_key_in_the_a_position() {
        feed(&[(Key::Q, Some(Key::A), true)]);
        let (pressed, _) = piano_keys(true);
        assert_eq!(crate::computer_keyboard::key_note(pressed[0], 0), Some(60));
        // The key that types W on a non-QWERTY layout but sits where QWERTY has Q: not a piano
        // key, so its letter stays visible to the shortcuts.
        feed(&[(Key::W, Some(Key::Q), true)]);
        assert!(piano_keys(true).0.is_empty());
        assert!(is_key_pressed(KeyCode::W));
    }

    /// What one press of `logical` at `position` sounds, through capture, `piano_keys` and the
    /// computer keyboard, after the octave keys in `before` (positions) were pressed.
    fn sounds(before: &[Key], logical: Key, position: Key) -> Vec<u8> {
        use crate::computer_keyboard::ComputerKeyboard;
        let mut kb = ComputerKeyboard::default();
        for &pos in before {
            feed(&[(pos, Some(pos), true)]);
            let (pressed, released) = piano_keys(true);
            kb.frame(&pressed, &released, false, true);
        }
        feed(&[(logical, Some(position), true)]);
        let (pressed, released) = piano_keys(true);
        kb.frame(&pressed, &released, false, true)
            .into_iter()
            .filter_map(|m| match m {
                midly::MidiMessage::NoteOn { key, .. } => Some(key.as_int()),
                _ => None,
            })
            .collect()
    }

    // The tests below pin what the player's layout does: the notes follow the key position,
    // whatever letter the layout prints there. They passed when written.

    #[test]
    fn azerty_keys_play_by_position_not_by_letter() {
        // On AZERTY the key at the QWERTY Q position types A, the one at A types Q.
        assert!(
            sounds(&[], Key::A, Key::Q).is_empty(),
            "the A letter is not a piano key"
        );
        assert_eq!(sounds(&[], Key::Q, Key::A), [60]);
        assert_eq!(sounds(&[], Key::Z, Key::W), [61]);
        // The key at the Z position types W: the octave key.
        assert!(sounds(&[Key::Z], Key::W, Key::Z).is_empty());
        assert_eq!(sounds(&[Key::Z], Key::Q, Key::A), [48]);
    }

    #[test]
    fn qwertz_keys_play_by_position_not_by_letter() {
        // The key at the Y position types Z on QWERTZ; the one at Z types Y.
        assert_eq!(sounds(&[], Key::Z, Key::Y), [68]);
        assert!(sounds(&[], Key::Y, Key::Z).is_empty());
        assert_eq!(
            sounds(&[Key::Z], Key::A, Key::A),
            [48],
            "the key at Z is the octave-down key"
        );
    }

    #[test]
    fn qwerty_keys_play_where_they_are_printed() {
        assert_eq!(sounds(&[], Key::A, Key::A), [60]);
    }

    #[test]
    fn the_labels_of_every_layout_are_the_letters_on_the_keys_that_play() {
        use crate::computer_keyboard::key_labels;
        use neothesia_core::config::ComputerKeyboardLayout::{Azerty, Qwerty, Qwertz};
        let piano = [
            Key::A,
            Key::W,
            Key::S,
            Key::E,
            Key::D,
            Key::F,
            Key::T,
            Key::G,
            Key::Y,
            Key::H,
            Key::U,
            Key::J,
            Key::K,
        ];
        for (layout, swaps) in [
            (Qwerty, &[][..]),
            (
                Azerty,
                &[
                    (Key::Q, Key::A),
                    (Key::A, Key::Q),
                    (Key::W, Key::Z),
                    (Key::Z, Key::W),
                ][..],
            ),
            (Qwertz, &[(Key::Y, Key::Z), (Key::Z, Key::Y)][..]),
        ] {
            // The letter the layout types at a position.
            let typed = |pos: Key| {
                swaps
                    .iter()
                    .find(|(p, _)| *p == pos)
                    .map_or(pos, |(_, l)| *l)
            };
            let (labels, octave) = key_labels(layout);
            for (i, pos) in piano.into_iter().enumerate() {
                assert_eq!(
                    labels[i],
                    format!("{:?}", typed(pos)),
                    "{layout:?} at {pos:?}"
                );
                assert_eq!(sounds(&[], typed(pos), pos), [60 + i as u8]);
            }
            assert_eq!(
                octave,
                [
                    format!("{:?}", typed(Key::Z)),
                    format!("{:?}", typed(Key::X))
                ]
            );
        }
    }

    /// One pass with these key presses (logical, position, modifiers); `Context::run_ui` and
    /// `capture` as in `feed`.
    fn feed_with(keys: &[(Key, Option<Key>, egui::Modifiers)]) {
        let events = keys
            .iter()
            .map(|&(key, physical_key, modifiers)| Event::Key {
                key,
                physical_key,
                pressed: true,
                repeat: false,
                modifiers,
            })
            .collect();
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| capture(ui.ctx()),
        );
        out.textures_delta.clear();
    }

    #[test]
    fn every_key_press_feeds_the_layout_detector_without_consuming_it() {
        use neothesia_core::config::ComputerKeyboardLayout::{Azerty, Qwertz};
        // The first key is not a piano key by position and the second is.
        feed(&[(Key::A, Some(Key::Q), true), (Key::Q, Some(Key::A), true)]);
        assert_eq!(take_detected_layout(), Some(Azerty));
        assert_eq!(take_detected_layout(), None, "reported once");
        assert_eq!(piano_keys(false).0, [Key::A], "observing does not consume");
        feed(&[(Key::Z, Some(Key::Y), true)]);
        assert_eq!(take_detected_layout(), Some(Qwertz));
    }

    #[test]
    fn releases_shortcuts_and_keys_without_a_position_do_not_feed_the_detector() {
        let cmd = egui::Modifiers::COMMAND;
        feed_with(&[
            (Key::A, Some(Key::Q), cmd),
            (Key::A, Some(Key::Q), egui::Modifiers::ALT),
        ]);
        feed_with(&[(Key::A, None, egui::Modifiers::NONE)]);
        let release = Event::Key {
            key: Key::A,
            physical_key: Some(Key::Q),
            pressed: false,
            repeat: false,
            modifiers: Default::default(),
        };
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(
            egui::RawInput {
                events: vec![release],
                ..Default::default()
            },
            |ui| capture(ui.ctx()),
        );
        out.textures_delta.clear();
        assert_eq!(take_detected_layout(), None);
    }

    #[test]
    fn edit_events_keep_order_repeats_and_line_breaks() {
        let key = |key, repeat| Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat,
            modifiers: egui::Modifiers::SHIFT,
        };
        let events = vec![
            Event::Text("a".into()),
            key(Key::ArrowLeft, false),
            key(Key::ArrowLeft, true),
            Event::Paste("x\ny".into()),
            Event::Copy,
            Event::Cut,
        ];
        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(
            egui::RawInput {
                events,
                ..Default::default()
            },
            |ui| capture(ui.ctx()),
        );
        out.textures_delta.clear();
        let left = EditEvent::Key {
            key: Key::ArrowLeft,
            shift: true,
            command: false,
        };
        assert_eq!(
            edit_events(),
            [
                EditEvent::Text("a".into()),
                left.clone(),
                left,
                EditEvent::Paste("x\ny".into()),
                EditEvent::Copy,
                EditEvent::Cut,
            ]
        );
    }

    #[test]
    fn a_key_without_a_physical_key_falls_back_to_the_logical_one() {
        feed(&[(Key::G, None, true)]);
        assert_eq!(piano_keys(true).0, [Key::G]);
        feed(&[(Key::G, None, false)]);
        assert_eq!(piano_keys(true).1, [Key::G]);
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
