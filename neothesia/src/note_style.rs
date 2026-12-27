//! How a note looks and what it is called: its colour by hand, by pitch or by piano theme,
//! and its name in the player's naming system. No sizes, positions or drawing, so that every
//! way of showing notes can share it.

use midi_file::Hand;
use neothesia_core::config::{Accidentals, Config, LumiSongColours, NoteColours, NoteNaming};
use neothesia_core::design::studio::{
    DARK, HAND_LEFT_SHADES, HAND_RIGHT_SHADES, NOTE_PALETTE, Rgba,
};

use crate::render::ply::KeyboardTheme;

/// The pitch below which a note with no hand counts as the left hand's.
const SPLIT_PITCH: u8 = 60;
/// Sharps with one colour per note: this much of the natural below.
const SHARP_SHADE: f32 = 0.62;
/// Fills brighter than this relative luminance take dark ink.
const DARK_INK_ABOVE: f32 = 0.175;

/// The naming and colouring the player chose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoteStyle {
    pub naming: NoteNaming,
    pub accidentals: Accidentals,
    pub colours: NoteColours,
    /// The piano theme's pressed colours, by pitch class.
    pub theme: [[u8; 3]; 12],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Accidental {
    Natural,
    Sharp,
    Flat,
}

/// A note's name without the octave. German spells the black keys as whole words, so its
/// accidental is always `Natural`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteName {
    pub letter: &'static str,
    pub accidental: Accidental,
}

/// The colours of a note.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NoteLook {
    pub fill: [u8; 3],
    /// Text drawn on the fill.
    pub ink: [u8; 3],
    /// Drawn as an outline: the left hand with one colour per note.
    pub hollow: bool,
}

/// The hand of a note, with `None` split at middle C.
pub fn hand_or_split(hand: Option<Hand>, pitch: u8) -> Hand {
    hand.unwrap_or(if pitch < SPLIT_PITCH {
        Hand::Left
    } else {
        Hand::Right
    })
}

fn rgb(c: Rgba) -> [u8; 3] {
    [c.r, c.g, c.b]
}

/// The relative luminance of an sRGB colour (WCAG).
fn luminance(c: [u8; 3]) -> f32 {
    let [r, g, b] = c.map(|v| {
        let v = f32::from(v) / 255.0;
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// Whether text on `fill` reads better dark than light.
pub fn takes_dark_ink(fill: [u8; 3]) -> bool {
    luminance(fill) > DARK_INK_ABOVE
}

/// The ink for a fill: near black or white.
pub fn ink_on(fill: [u8; 3]) -> [u8; 3] {
    if takes_dark_ink(fill) {
        rgb(DARK.bg)
    } else {
        [255, 255, 255]
    }
}

/// The colour of a pitch class when every note has its own.
fn pitch_colour(class: usize) -> [u8; 3] {
    // C D E F G A B take the first seven of the palette; a sharp darkens the one below.
    const NATURAL_INDEX: [(usize, bool); 12] = [
        (0, false),
        (0, true),
        (1, false),
        (1, true),
        (2, false),
        (3, false),
        (3, true),
        (4, false),
        (4, true),
        (5, false),
        (5, true),
        (6, false),
    ];
    let (index, sharp) = NATURAL_INDEX[class];
    let colour = rgb(NOTE_PALETTE[index]);
    if sharp {
        colour.map(|v| (f32::from(v) * SHARP_SHADE).round() as u8)
    } else {
        colour
    }
}

/// English names, sharps, coloured by hand: the settings' defaults.
impl Default for NoteStyle {
    fn default() -> Self {
        Self {
            naming: NoteNaming::default(),
            accidentals: Accidentals::default(),
            colours: NoteColours::ByHand,
            theme: theme_colours("Modern"),
        }
    }
}

fn theme_colours(name: &str) -> [[u8; 3]; 12] {
    KeyboardTheme::get_theme(name)
        .unwrap_or_else(KeyboardTheme::modern)
        .pressed_colors()
        .map(|(r, g, b)| [r, g, b])
}

impl NoteStyle {
    pub fn from_config(config: &Config) -> Self {
        let theme = theme_colours(config.piano_theme_name());
        Self {
            naming: config.note_naming(),
            accidentals: config.accidentals(),
            colours: config.note_colours(),
            theme,
        }
    }

    /// This style as the LUMI shows it: the screen's colours, or the LUMI's own choice.
    pub fn for_lumi(self, choice: LumiSongColours) -> Self {
        let colours = match choice {
            LumiSongColours::SameAsScreen => self.colours,
            LumiSongColours::ByHand => NoteColours::ByHand,
            LumiSongColours::PerNote => NoteColours::PerNote,
        };
        Self { colours, ..self }
    }

    /// The colour of every key when the keys with nothing to play are softly lit: each pitch
    /// in the hand of its side of middle C.
    pub fn rest_colours(&self) -> [[u8; 3]; 128] {
        std::array::from_fn(|p| {
            let pitch = p as u8;
            self.look(pitch, Some(hand_or_split(None, pitch))).fill
        })
    }

    /// The colours of `pitch` played by `hand`; `None` is the accompaniment.
    pub fn look(&self, pitch: u8, hand: Option<Hand>) -> NoteLook {
        let class = usize::from(pitch % 12);
        let fill = match (self.colours, hand) {
            (NoteColours::ByHand, Some(Hand::Right)) => rgb(HAND_RIGHT_SHADES[class]),
            (NoteColours::ByHand, Some(Hand::Left)) => rgb(HAND_LEFT_SHADES[class]),
            (NoteColours::ByHand, None) => rgb(DARK.text_muted),
            (NoteColours::PerNote, _) => pitch_colour(class),
            (NoteColours::PianoTheme, _) => self.theme[class],
        };
        NoteLook {
            fill,
            ink: ink_on(fill),
            hollow: self.colours == NoteColours::PerNote && hand == Some(Hand::Left),
        }
    }

    /// The name of `pitch` without its octave.
    pub fn name(&self, pitch: u8) -> NoteName {
        use Accidental::{Flat, Natural, Sharp};
        const ENGLISH: [&str; 7] = ["C", "D", "E", "F", "G", "A", "B"];
        const SOLFEGE: [&str; 7] = ["Do", "R\u{e9}", "Mi", "Fa", "Sol", "La", "Si"];
        const GERMAN_SHARPS: [&str; 12] = [
            "C", "Cis", "D", "Dis", "E", "F", "Fis", "G", "Gis", "A", "Ais", "H",
        ];
        const GERMAN_FLATS: [&str; 12] = [
            "C", "Des", "D", "Es", "E", "F", "Ges", "G", "As", "A", "B", "H",
        ];
        // The place of each pitch class among the seven letters, spelled sharp and flat.
        const SHARPS: [(usize, Accidental); 12] = [
            (0, Natural),
            (0, Sharp),
            (1, Natural),
            (1, Sharp),
            (2, Natural),
            (3, Natural),
            (3, Sharp),
            (4, Natural),
            (4, Sharp),
            (5, Natural),
            (5, Sharp),
            (6, Natural),
        ];
        const FLATS: [(usize, Accidental); 12] = [
            (0, Natural),
            (1, Flat),
            (1, Natural),
            (2, Flat),
            (2, Natural),
            (3, Natural),
            (4, Flat),
            (4, Natural),
            (5, Flat),
            (5, Natural),
            (6, Flat),
            (6, Natural),
        ];
        let class = usize::from(pitch % 12);
        let flats = self.accidentals == Accidentals::Flats;
        let (letters, (index, accidental)) = match self.naming {
            NoteNaming::German => {
                let names = if flats { GERMAN_FLATS } else { GERMAN_SHARPS };
                return NoteName {
                    letter: names[class],
                    accidental: Natural,
                };
            }
            NoteNaming::English => (ENGLISH, if flats { FLATS[class] } else { SHARPS[class] }),
            NoteNaming::Solfege => (SOLFEGE, if flats { FLATS[class] } else { SHARPS[class] }),
        };
        NoteName {
            letter: letters[index],
            accidental,
        }
    }

    /// The name as running text: "C#", "Réb", "Des". The bundled fonts have no music
    /// accidentals, so these are `#` and `b`.
    pub fn text(&self, pitch: u8) -> String {
        let name = self.name(pitch);
        let accidental = match name.accidental {
            Accidental::Natural => "",
            Accidental::Sharp => "#",
            Accidental::Flat => "b",
        };
        format!("{}{accidental}", name.letter)
    }

    /// The name with its octave: middle C (60) is "C4", and "Do3" in solfège.
    pub fn text_with_octave(&self, pitch: u8) -> String {
        let below = match self.naming {
            NoteNaming::Solfege => 2,
            NoteNaming::English | NoteNaming::German => 1,
        };
        format!("{}{}", self.text(pitch), i32::from(pitch / 12) - below)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(naming: NoteNaming, accidentals: Accidentals, colours: NoteColours) -> NoteStyle {
        NoteStyle {
            naming,
            accidentals,
            colours,
            theme: std::array::from_fn(|i| [i as u8, 100, 200]),
        }
    }

    fn names(naming: NoteNaming, accidentals: Accidentals) -> Vec<String> {
        let s = style(naming, accidentals, NoteColours::ByHand);
        (60..72).map(|p| s.text(p)).collect()
    }

    #[test]
    fn the_name_tables() {
        use Accidentals::{Flats, Sharps};
        use NoteNaming::{English, German, Solfege};
        let expect = |s: &str| s.split(' ').map(str::to_string).collect::<Vec<_>>();
        assert_eq!(
            names(English, Sharps),
            expect("C C# D D# E F F# G G# A A# B")
        );
        assert_eq!(
            names(English, Flats),
            expect("C Db D Eb E F Gb G Ab A Bb B")
        );
        assert_eq!(
            names(Solfege, Sharps),
            expect("Do Do# R\u{e9} R\u{e9}# Mi Fa Fa# Sol Sol# La La# Si")
        );
        assert_eq!(
            names(Solfege, Flats),
            expect("Do R\u{e9}b R\u{e9} Mib Mi Fa Solb Sol Lab La Sib Si")
        );
        assert_eq!(
            names(German, Sharps),
            expect("C Cis D Dis E F Fis G Gis A Ais H")
        );
        assert_eq!(
            names(German, Flats),
            expect("C Des D Es E F Ges G As A B H")
        );
        let german = style(German, Sharps, NoteColours::ByHand);
        assert_eq!(german.name(61).accidental, Accidental::Natural);
        let english = style(English, Flats, NoteColours::ByHand);
        assert_eq!(
            english.name(61),
            NoteName {
                letter: "D",
                accidental: Accidental::Flat
            }
        );
    }

    #[test]
    fn octaves() {
        let of = |naming| {
            let s = style(naming, Accidentals::Sharps, NoteColours::ByHand);
            [21, 60, 108].map(|p| s.text_with_octave(p))
        };
        assert_eq!(of(NoteNaming::English), ["A0", "C4", "C8"]);
        assert_eq!(of(NoteNaming::German), ["A0", "C4", "C8"]);
        assert_eq!(of(NoteNaming::Solfege), ["La-1", "Do3", "Do7"]);
        let s = style(
            NoteNaming::English,
            Accidentals::Sharps,
            NoteColours::ByHand,
        );
        assert_eq!(s.text_with_octave(61), "C#4");
    }

    #[test]
    fn colours_by_hand() {
        let s = style(
            NoteNaming::English,
            Accidentals::Sharps,
            NoteColours::ByHand,
        );
        assert_eq!(s.look(60, Some(Hand::Right)).fill, [0xD3, 0x6C, 0x1B]);
        assert_eq!(s.look(71, Some(Hand::Right)).fill, [0xFE, 0xE5, 0x8F]);
        assert_eq!(s.look(48, Some(Hand::Left)).fill, [0x5E, 0x75, 0xE7]);
        assert_eq!(s.look(59, Some(Hand::Left)).fill, [0xB9, 0xEA, 0xFF]);
        for p in 60..72 {
            assert_eq!(s.look(p, None).fill, [0xA3, 0xA0, 0x9A]);
            assert!(!s.look(p, Some(Hand::Left)).hollow);
        }
    }

    #[test]
    fn colours_per_note() {
        let s = style(
            NoteNaming::English,
            Accidentals::Sharps,
            NoteColours::PerNote,
        );
        for (pitch, index) in [
            (60, 0),
            (62, 1),
            (64, 2),
            (65, 3),
            (67, 4),
            (69, 5),
            (71, 6),
        ] {
            for hand in [None, Some(Hand::Left), Some(Hand::Right)] {
                assert_eq!(s.look(pitch, hand).fill, rgb(NOTE_PALETTE[index]));
            }
        }
        // C# is C at 62%: F2A93B.
        assert_eq!(s.look(61, None).fill, [150, 105, 37]);
        assert!(s.look(60, Some(Hand::Left)).hollow);
        assert!(!s.look(60, Some(Hand::Right)).hollow);
        assert!(!s.look(60, None).hollow);
    }

    #[test]
    fn colours_of_the_piano_theme() {
        let s = style(
            NoteNaming::English,
            Accidentals::Sharps,
            NoteColours::PianoTheme,
        );
        for hand in [None, Some(Hand::Left), Some(Hand::Right)] {
            assert_eq!(s.look(63, hand).fill, [3, 100, 200]);
            assert!(!s.look(63, hand).hollow);
        }
        let config = Config::for_tests();
        let from_config = NoteStyle::from_config(&config);
        assert_eq!(from_config.colours, NoteColours::ByHand);
        assert_eq!(from_config.theme[0], [76, 175, 80]);
        assert_eq!(from_config, NoteStyle::default());
    }

    #[test]
    fn ink_reads_on_both_ramps() {
        let contrast = |a: [u8; 3], b: [u8; 3]| {
            let (a, b) = (luminance(a), luminance(b));
            (a.max(b) + 0.05) / (a.min(b) + 0.05)
        };
        let s = style(
            NoteNaming::English,
            Accidentals::Sharps,
            NoteColours::ByHand,
        );
        for hand in [Hand::Left, Hand::Right] {
            for p in 60..72 {
                let look = s.look(p, Some(hand));
                let ratio = contrast(look.ink, look.fill);
                assert!(ratio >= 4.5, "{hand:?} {p}: {ratio}");
            }
        }
        assert_eq!(ink_on([0, 0, 0]), [255, 255, 255]);
        assert_eq!(ink_on([255, 255, 255]), [0x14, 0x14, 0x16]);
    }

    #[test]
    fn no_hand_splits_at_middle_c() {
        assert_eq!(hand_or_split(None, 59), Hand::Left);
        assert_eq!(hand_or_split(None, 60), Hand::Right);
        assert_eq!(hand_or_split(Some(Hand::Right), 30), Hand::Right);
    }
}
