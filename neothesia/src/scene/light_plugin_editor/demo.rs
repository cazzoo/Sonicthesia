//! "Play a test": a scale up and down, first as the right hand then as the left.

use light_plugins::Rgb;
use neothesia_core::design::studio::{NOTE_PALETTE, Rgba};

const NOTES: [u8; 8] = [60, 62, 64, 65, 67, 65, 64, 62];
pub const STEP_SECS: f64 = 0.8;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub key: u8,
    pub colour: Rgb,
}

fn rgb(c: Rgba) -> Rgb {
    [c.r, c.g, c.b]
}

/// The note lit `elapsed` seconds into the test; it loops until stopped.
pub fn note_at(elapsed: f64) -> Note {
    let step = (elapsed.max(0.0) / STEP_SECS) as usize;
    let left = (step / NOTES.len()) % 2 == 1;
    Note {
        key: NOTES[step % NOTES.len()] - if left { 12 } else { 0 },
        // Amber for the right hand, blue for the left, as in the game.
        colour: rgb(NOTE_PALETTE[usize::from(left)]),
    }
}

/// A key the player pressed: amber from middle C up, blue below.
pub fn key_note(key: u8) -> Note {
    Note {
        key,
        colour: rgb(NOTE_PALETTE[usize::from(key < 60)]),
    }
}

/// The note the boxes show while no test runs.
pub fn resting() -> Note {
    note_at(3.0 * STEP_SECS)
}

pub fn key_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C",
        "C\u{266f}",
        "D",
        "D\u{266f}",
        "E",
        "F",
        "F\u{266f}",
        "G",
        "G\u{266f}",
        "A",
        "A\u{266f}",
        "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(key % 12)],
        i32::from(key / 12) - 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_alternates_hands_and_stays_on_the_drawn_keys() {
        assert_eq!(key_name(resting().key), "F4");
        assert_eq!(note_at(0.0).key, 60);
        assert_eq!(note_at(8.0 * STEP_SECS + 0.01).key, 48);
        assert_ne!(note_at(0.0).colour, note_at(8.0 * STEP_SECS + 0.01).colour);
        for i in 0..64 {
            assert!((48..72).contains(&note_at(f64::from(i) * STEP_SECS).key));
        }
    }
}
