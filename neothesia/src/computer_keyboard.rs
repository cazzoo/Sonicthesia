//! The computer keyboard as a piano: letter keys play notes through the MIDI routing.

use egui::Key;
use midly::{MidiMessage, num::u7};
use neothesia_core::config::ComputerKeyboardLayout;

pub const COMPUTER_KEYBOARD_ID: &str = "Computer keyboard";

const VELOCITY: u8 = 100;
const OCTAVE_RANGE: i8 = 3;

/// The note a key plays at `octave`: A is middle C and K the C above, with the sharps on the
/// row over them. `None` for any other key.
pub fn key_note(key: Key, octave: i8) -> Option<u8> {
    let base: i16 = match key {
        Key::A => 60,
        Key::W => 61,
        Key::S => 62,
        Key::E => 63,
        Key::D => 64,
        Key::F => 65,
        Key::T => 66,
        Key::G => 67,
        Key::Y => 68,
        Key::H => 69,
        Key::U => 70,
        Key::J => 71,
        Key::K => 72,
        _ => return None,
    };
    Some((base + 12 * i16::from(octave)).clamp(0, 127) as u8)
}

/// The letters printed on the keys that play C to C and on the octave keys (down, up) in
/// `layout`. The keys are found by position (see [`key_note`]), so only these labels follow
/// the layout.
pub fn key_labels(layout: ComputerKeyboardLayout) -> ([&'static str; 13], [&'static str; 2]) {
    match layout {
        ComputerKeyboardLayout::Qwerty => (
            ["A", "W", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K"],
            ["Z", "X"],
        ),
        ComputerKeyboardLayout::Azerty => (
            ["Q", "Z", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K"],
            ["W", "X"],
        ),
        ComputerKeyboardLayout::Qwertz => (
            ["A", "W", "S", "E", "D", "F", "T", "G", "Z", "H", "U", "J", "K"],
            ["Y", "X"],
        ),
    }
}

/// A key this module owns: a piano letter, or Z and X for the octave.
pub fn is_piano_key(key: Key) -> bool {
    matches!(key, Key::Z | Key::X) || key_note(key, 0).is_some()
}

#[derive(Default)]
pub struct ComputerKeyboard {
    octave: i8,
    /// Keys held, with the note that was sent for each (the octave may change meanwhile).
    held: Vec<(Key, u8)>,
}

impl ComputerKeyboard {
    /// One frame of key changes, as the messages to play. `blocked` is true while a text field
    /// has focus or Command or Ctrl is down. Disabled or blocked, every held note is released
    /// and nothing new starts.
    pub fn frame(
        &mut self,
        pressed: &[Key],
        released: &[Key],
        blocked: bool,
        enabled: bool,
    ) -> Vec<MidiMessage> {
        let mut out = Vec::new();
        if blocked || !enabled {
            self.release_all(&mut out);
            return out;
        }
        for &key in pressed {
            match key {
                Key::Z | Key::X => {
                    self.release_all(&mut out);
                    let step = if key == Key::X { 1 } else { -1 };
                    self.octave = (self.octave + step).clamp(-OCTAVE_RANGE, OCTAVE_RANGE);
                }
                _ => {
                    if self.held.iter().any(|(k, _)| *k == key) {
                        continue;
                    }
                    if let Some(note) = key_note(key, self.octave) {
                        self.held.push((key, note));
                        out.push(MidiMessage::NoteOn {
                            key: u7::new(note),
                            vel: u7::new(VELOCITY),
                        });
                    }
                }
            }
        }
        for key in released {
            if let Some(i) = self.held.iter().position(|(k, _)| k == key) {
                let (_, note) = self.held.remove(i);
                out.push(note_off(note));
            }
        }
        out
    }

    fn release_all(&mut self, out: &mut Vec<MidiMessage>) {
        out.extend(self.held.drain(..).map(|(_, note)| note_off(note)));
    }
}

fn note_off(note: u8) -> MidiMessage {
    MidiMessage::NoteOff {
        key: u7::new(note),
        vel: u7::new(0),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn on(note: u8) -> MidiMessage {
        MidiMessage::NoteOn {
            key: u7::new(note),
            vel: u7::new(100),
        }
    }

    #[test]
    fn keys_map_to_notes() {
        assert_eq!(key_note(Key::A, 0), Some(60));
        assert_eq!(key_note(Key::K, 0), Some(72));
        assert_eq!(key_note(Key::W, 1), Some(73));
        assert_eq!(key_note(Key::Q, 0), None);
        assert_eq!(key_note(Key::Z, 0), None);
    }

    #[test]
    fn key_labels_follow_the_layout_by_position() {
        use ComputerKeyboardLayout::{Azerty, Qwerty, Qwertz};
        assert_eq!(
            key_labels(Qwerty),
            (["A", "W", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K"], ["Z", "X"])
        );
        assert_eq!(
            key_labels(Azerty),
            (["Q", "Z", "S", "E", "D", "F", "T", "G", "Y", "H", "U", "J", "K"], ["W", "X"])
        );
        assert_eq!(
            key_labels(Qwertz),
            (["A", "W", "S", "E", "D", "F", "T", "G", "Z", "H", "U", "J", "K"], ["Y", "X"])
        );
    }

    #[test]
    fn octave_stops_at_three_either_way() {
        let mut kb = ComputerKeyboard::default();
        for _ in 0..5 {
            kb.frame(&[Key::X], &[], false, true);
        }
        assert_eq!(kb.frame(&[Key::A], &[], false, true), [on(96)]);
        kb.frame(&[], &[Key::A], false, true);
        for _ in 0..9 {
            kb.frame(&[Key::Z], &[], false, true);
        }
        assert_eq!(kb.frame(&[Key::A], &[], false, true), [on(24)]);
    }

    #[test]
    fn press_then_release_is_note_on_then_note_off() {
        let mut kb = ComputerKeyboard::default();
        assert_eq!(kb.frame(&[Key::A], &[], false, true), [on(60)]);
        // Key repeat is not a new press.
        assert!(kb.frame(&[Key::A], &[], false, true).is_empty());
        assert_eq!(kb.frame(&[], &[Key::A], false, true), [note_off(60)]);
        assert!(kb.frame(&[], &[Key::A], false, true).is_empty());
    }

    #[test]
    fn octave_change_releases_the_sent_note_before_later_notes() {
        let mut kb = ComputerKeyboard::default();
        kb.frame(&[Key::A], &[], false, true);
        assert_eq!(kb.frame(&[Key::X], &[], false, true), [note_off(60)]);
        assert_eq!(kb.frame(&[Key::A], &[], false, true), [on(72)]);
        // The late release of the first press is ignored; the new note is still held.
        assert_eq!(kb.frame(&[], &[Key::A], false, true), [note_off(72)]);
    }

    #[test]
    fn same_frame_press_and_octave_key_keep_order() {
        let mut kb = ComputerKeyboard::default();
        kb.frame(&[Key::A], &[], false, true);
        assert_eq!(
            kb.frame(&[Key::X, Key::K], &[], false, true),
            [note_off(60), on(84)]
        );
    }

    #[test]
    fn blocked_or_disabled_releases_everything_and_plays_nothing() {
        for (blocked, enabled) in [(true, true), (false, false)] {
            let mut kb = ComputerKeyboard::default();
            kb.frame(&[Key::A, Key::D], &[], false, true);
            let out = kb.frame(&[Key::K], &[], blocked, enabled);
            assert_eq!(out, [note_off(60), note_off(64)]);
            assert!(kb.frame(&[Key::K], &[], blocked, enabled).is_empty());
            assert!(kb.held.is_empty());
        }
    }

    #[test]
    fn a_tap_inside_one_frame_sounds_and_stops() {
        let mut kb = ComputerKeyboard::default();
        assert_eq!(
            kb.frame(&[Key::G], &[Key::G], false, true),
            [on(67), note_off(67)]
        );
    }
}
