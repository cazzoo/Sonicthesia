//! The key-test panel: two octaves from C3 that light up as notes arrive. Pure of `Context`.

use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, space};

use crate::gfx::{
    Color, draw_rounded_rectangle, draw_rounded_rectangle_corners, draw_styled, text_width,
};
use crate::ui::kit::button::with_alpha;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use neothesia_core::design::studio::{Palette, Rgba};

/// C3.
pub const FIRST_NOTE: u8 = 48;
/// Two octaves.
pub const NOTE_COUNT: u8 = 24;
pub const WHITE_KEYS: usize = 14;

/// Whether `note` is a black key.
pub fn is_black(note: u8) -> bool {
    matches!(note % 12, 1 | 3 | 6 | 8 | 10)
}

/// The key's place among all 24 keys (C3 is 0), if it is on the panel.
pub fn key_index(note: u8) -> Option<usize> {
    (FIRST_NOTE..FIRST_NOTE + NOTE_COUNT)
        .contains(&note)
        .then(|| (note - FIRST_NOTE) as usize)
}

/// The place among the 14 white keys (C3 is 0, C4 is 7); `None` for black or off-panel notes.
pub fn white_index(note: u8) -> Option<usize> {
    if is_black(note) {
        return None;
    }
    let i = key_index(note)?;
    // White keys before this one: 7 per octave, then the ones in this octave.
    let (octave, pc) = (i / 12, i % 12);
    let within = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6][pc];
    Some(octave * 7 + within)
}

/// "C4", "F#3": MIDI note 60 is C4.
pub fn note_name(note: u8) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!("{}{}", NAMES[(note % 12) as usize], note as i32 / 12 - 1)
}

/// "Last note C4 \u{b7} velocity 82", or a prompt before the first note.
pub fn last_note_text(last: Option<(u8, u8)>) -> String {
    match last {
        Some((note, vel)) => format!("Last note {} \u{b7} velocity {vel}", note_name(note)),
        None => "No notes yet".to_string(),
    }
}

/// Where a black key starts, as a fraction of the panel width: it straddles the boundary
/// after the white key below it.
pub fn black_x_fraction(note: u8) -> Option<f32> {
    if !is_black(note) {
        return None;
    }
    let below = white_index(note - 1)?;
    Some((below + 1) as f32 / WHITE_KEYS as f32)
}

fn lit_color(note: u8) -> Color {
    c(NOTE_PALETTE[(note % 12) as usize % NOTE_PALETTE.len()])
}

/// The notes held and the last one played, fed from MIDI messages.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Played {
    pub lit: Vec<u8>,
    /// Note and velocity.
    pub last: Option<(u8, u8)>,
}

impl Played {
    pub fn on_message(&mut self, message: &midi_file::midly::MidiMessage) {
        use midi_file::midly::MidiMessage as M;
        match message {
            M::NoteOn { key, vel } if vel.as_int() > 0 => {
                let (note, vel) = (key.as_int(), vel.as_int());
                if !self.lit.contains(&note) {
                    self.lit.push(note);
                }
                self.last = Some((note, vel));
            }
            // A NoteOn with velocity 0 is a release.
            M::NoteOn { key, .. } | M::NoteOff { key, .. } => {
                self.lit.retain(|n| *n != key.as_int());
            }
            _ => {}
        }
    }
}

fn luma(t: Rgba) -> f32 {
    0.2126 * t.r as f32 + 0.7152 * t.g as f32 + 0.0722 * t.b as f32
}

/// Resting fills of the white and the black keys. The theme's text and page colours are one
/// light and one dark in every theme, so the lighter is the white key and the darker the
/// black key, whichever way the theme runs.
pub fn key_fills(p: &Palette) -> (Rgba, Rgba) {
    if luma(p.text) >= luma(p.bg) {
        (p.text, p.bg)
    } else {
        (p.bg, p.text)
    }
}

const KEYS_H: f32 = 160.0;
const KEY_GAP: f32 = 3.0;

/// Where the last-note label goes: at the top right, level with a title `title_w` wide at the
/// top left; or, when the two would meet, left-aligned under the title (`title_h` tall).
pub fn label_origin(rect: Rect, label_w: f32, title_w: f32, title_h: f32) -> (f32, f32) {
    const GAP: f32 = 16.0;
    if title_w + GAP + label_w <= rect.w {
        (rect.right() - label_w, rect.y + 4.0)
    } else {
        (rect.x, rect.y + title_h + 4.0)
    }
}

/// Draw the panel's keyboard at the bottom of `rect` and the last-note label (see
/// [`label_origin`]; the title is `title` wide and tall). `lit` holds the notes held right now.
pub fn paint(rect: Rect, lit: &[u8], last: Option<(u8, u8)>, title: (f32, f32)) {
    let p = theme();
    let label = last_note_text(last);
    let w = text_width(&label, TextStyle::Small);
    let (label_x, label_y) = label_origin(rect, w, title.0, title.1);
    draw_styled(
        &label,
        label_x,
        label_y,
        TextStyle::Small,
        if last.is_some() {
            c(p.text)
        } else {
            c(p.text_muted)
        },
    );

    let keys = Rect::new(rect.x, rect.bottom() - KEYS_H, rect.w, KEYS_H);
    let white_w = keys.w / WHITE_KEYS as f32;
    let (white_fill, black_fill) = key_fills(p);
    let unlit = c(white_fill);
    for note in FIRST_NOTE..FIRST_NOTE + NOTE_COUNT {
        let Some(wi) = white_index(note) else {
            continue;
        };
        let on = lit.contains(&note);
        let x = keys.x + wi as f32 * white_w;
        draw_rounded_rectangle_corners(
            x + KEY_GAP / 2.0,
            keys.y,
            white_w - KEY_GAP,
            keys.h,
            [0.0, 0.0, radius::CHIP, radius::CHIP],
            if on { lit_color(note) } else { unlit },
        );
        if note % 12 == 0 {
            let name = note_name(note);
            let tw = text_width(&name, TextStyle::Caption);
            draw_styled(
                &name,
                x + (white_w - tw) / 2.0,
                keys.bottom() - space::S8 - 20.0,
                TextStyle::Caption,
                c(p.on_accent),
            );
        }
    }
    let black_w = white_w * 0.6;
    let black_h = keys.h * 0.62;
    for note in FIRST_NOTE..FIRST_NOTE + NOTE_COUNT {
        let Some(f) = black_x_fraction(note) else {
            continue;
        };
        let on = lit.contains(&note);
        let ink = if on { lit_color(note) } else { c(black_fill) };
        draw_rounded_rectangle_corners(
            keys.x + f * keys.w - black_w / 2.0,
            keys.y,
            black_w,
            black_h,
            [0.0, 0.0, 6.0, 6.0],
            ink,
        );
        if !on {
            // A hairline keeps black keys readable on the dark panel.
            draw_rounded_rectangle(
                keys.x + f * keys.w - black_w / 2.0,
                keys.y + black_h - 3.0,
                black_w,
                3.0,
                1.5,
                with_alpha(c(p.border), 0.8),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn c3_is_key_zero_and_c4_is_white_key_seven() {
        assert_eq!(key_index(48), Some(0));
        assert_eq!(white_index(48), Some(0));
        assert_eq!(white_index(60), Some(7));
        assert_eq!(white_index(71), Some(13));
        assert_eq!(key_index(71), Some(23));
        assert_eq!(key_index(47), None);
        assert_eq!(key_index(72), None);
        assert_eq!(white_index(72), None);
    }

    #[test]
    fn white_keys_count_up_without_gaps() {
        let whites: Vec<usize> = (48u8..72).filter_map(white_index).collect();
        assert_eq!(whites, (0..14).collect::<Vec<_>>());
    }

    #[test]
    fn black_keys_are_detected_and_sit_between_whites() {
        let blacks: Vec<u8> = (48u8..72).filter(|n| is_black(*n)).collect();
        assert_eq!(blacks.len(), 10);
        assert!(is_black(61)); // C#4
        assert!(!is_black(60));
        assert_eq!(white_index(61), None);
        // C#3 straddles the line after C3, F#3 the one after F3.
        assert_eq!(black_x_fraction(49), Some(1.0 / 14.0));
        assert_eq!(black_x_fraction(54), Some(4.0 / 14.0));
        assert_eq!(black_x_fraction(60), None);
    }

    #[test]
    fn played_tracks_held_notes_and_the_last_one() {
        use midi_file::midly::{MidiMessage as M, num::u7};
        let on = |k, v| M::NoteOn {
            key: u7::new(k),
            vel: u7::new(v),
        };
        let off = |k| M::NoteOff {
            key: u7::new(k),
            vel: u7::new(0),
        };
        let mut p = Played::default();
        p.on_message(&on(60, 82));
        p.on_message(&on(64, 70));
        assert_eq!(p.lit, vec![60, 64]);
        assert_eq!(p.last, Some((64, 70)));
        p.on_message(&off(60));
        p.on_message(&on(64, 0));
        assert!(p.lit.is_empty());
        // The label stays after release.
        assert_eq!(p.last, Some((64, 70)));
    }

    #[test]
    fn black_keys_are_darker_than_white_keys_in_every_theme() {
        use neothesia_core::design::studio::ThemeKind;
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            let (white, black) = key_fills(kind.palette());
            assert!(
                luma(black) < luma(white),
                "{kind:?}: black key {black:?} is not darker than white key {white:?}"
            );
            // Clearly apart, not merely ordered.
            assert!(luma(white) - luma(black) > 128.0, "{kind:?}");
        }
    }

    #[test]
    fn the_last_note_label_drops_under_a_title_it_would_meet() {
        let panel = Rect::new(100.0, 50.0, 400.0, 300.0);
        // Room for both: right-aligned, level with the title.
        assert_eq!(label_origin(panel, 150.0, 120.0, 28.0), (350.0, 54.0));
        // 200 + 16 + 200 > 400: left-aligned below the title.
        assert_eq!(label_origin(panel, 200.0, 200.0, 36.0), (100.0, 90.0));
    }

    #[test]
    fn labels() {
        assert_eq!(note_name(60), "C4");
        assert_eq!(note_name(48), "C3");
        assert_eq!(note_name(61), "C#4");
        assert_eq!(
            last_note_text(Some((60, 82))),
            "Last note C4 \u{b7} velocity 82"
        );
        assert_eq!(last_note_text(None), "No notes yet");
    }
}
