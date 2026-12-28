//! Note names and accidentals. Spellings are positions on the line of fifths: F is -1,
//! C 0, G 1, F sharp 6, B flat -2.

use std::collections::HashMap;

use crate::{Accidental, Event, Head, key::Key};

/// F flat to B sharp: every spelling within one accidental.
const SPELLINGS: std::ops::RangeInclusive<i32> = -8..=12;

/// The pitch class of a position on the line of fifths.
fn pitch_class(position: i32) -> i32 {
    (position * 7).rem_euclid(12)
}

/// The position that writes `pitch` in `key`.
fn position(pitch: u8, key: Key) -> i32 {
    let pc = i32::from(pitch % 12);
    let fifths = i32::from(key.fifths);
    let writes = |p: &i32| pitch_class(*p) == pc;
    // The scale (natural minor for a minor key).
    if let Some(p) = (fifths - 1..=fifths + 5).find(writes) {
        return p;
    }
    // Minor: the raised 6th and 7th are sharps of their degree, double sharps if need be.
    if key.minor
        && let Some(p) = [fifths + 6, fifths + 8].into_iter().find(writes)
    {
        return p;
    }
    // The nearest to the middle of the scale; a minor key leans one step to the sharps, so
    // that A minor has D sharp.
    let centre = fifths + if key.minor { 3 } else { 2 };
    SPELLINGS
        .filter(writes)
        .min_by_key(|&p| ((p - centre).abs(), if fifths >= 0 { -p } else { p }))
        .unwrap_or(0)
}

/// Diatonic step (C4 = 28) and alteration in semitones of `pitch` in `key`.
fn spelled(pitch: u8, key: Key) -> (i32, i32) {
    // C D E F G A B as diatonic steps, in the order F C G D A E B.
    const LETTERS: [i32; 7] = [3, 0, 4, 1, 5, 2, 6];
    let p = position(pitch, key);
    let letter = LETTERS[(p + 1).rem_euclid(7) as usize];
    let alter = (p + 1).div_euclid(7);
    let octave = (i32::from(pitch) - alter).div_euclid(12) - 1;
    (octave * 7 + letter, alter)
}

/// The alteration the key signature gives to `step`.
fn signature_alter(step: i32, fifths: i8) -> i32 {
    // The place of C D E F G A B in the order of the sharps (F C G D A E B).
    const ORDER: [i32; 7] = [1, 3, 5, 0, 2, 4, 6];
    let order = ORDER[step.rem_euclid(7) as usize];
    let fifths = i32::from(fifths);
    if order < fifths {
        1
    } else if 6 - order < -fifths {
        -1
    } else {
        0
    }
}

fn accidental(alter: i32) -> Accidental {
    match alter {
        ..=-2 => Accidental::DoubleFlat,
        -1 => Accidental::Flat,
        0 => Accidental::Natural,
        1 => Accidental::Sharp,
        _ => Accidental::DoubleSharp,
    }
}

/// Spell the heads of one staff of one bar, and sort each chord by step.
pub(crate) fn spell(events: &mut [Event], key: Key) {
    // The last alteration written on each step of this bar.
    let mut written: HashMap<i32, i32> = HashMap::new();
    for event in events {
        for head in &mut event.heads {
            head.step = spelled(head.id.note, key).0;
        }
        event.heads.sort_by_key(|h: &Head| (h.step, h.id.note));
        let alters: Vec<i32> = event
            .heads
            .iter()
            .map(|h| spelled(h.id.note, key).1)
            .collect();
        // Two heads on one step with different alterations: both say which they are.
        let steps: Vec<i32> = event.heads.iter().map(|h| h.step).collect();
        let differs =
            |i: usize| (0..steps.len()).any(|k| steps[k] == steps[i] && alters[k] != alters[i]);
        for (i, head) in event.heads.iter_mut().enumerate() {
            if head.tie_in {
                continue;
            }
            let alter = alters[i];
            let last = written
                .get(&head.step)
                .copied()
                .unwrap_or_else(|| signature_alter(head.step, key.fifths));
            if alter != last || differs(i) {
                head.accidental = Some(accidental(alter));
                written.insert(head.step, alter);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn step_of(pitch: u8, fifths: i8, minor: bool) -> (i32, i32) {
        spelled(pitch, Key { fifths, minor })
    }

    #[test]
    fn spellings() {
        // A minor: D sharp, G sharp, F sharp, B flat.
        assert_eq!(step_of(63, 0, true), (29, 1));
        assert_eq!(step_of(68, 0, true), (32, 1));
        assert_eq!(step_of(66, 0, true), (31, 1));
        assert_eq!(step_of(70, 0, true), (34, -1));
        // C major: E flat, C sharp. B flat major: F sharp's flat twin.
        assert_eq!(step_of(63, 0, false), (30, -1));
        assert_eq!(step_of(61, 0, false), (28, 1));
        assert_eq!(step_of(66, -2, false), (32, -1));
        // B sharp is written below the C it sounds as; G sharp minor has F double sharp.
        assert_eq!(step_of(60, 7, false), (27, 1));
        assert_eq!(step_of(67, 5, true), (31, 2));
    }

    #[test]
    fn signatures_alter_their_steps() {
        // F is sharp in G major, B flat in F major, C natural in both.
        assert_eq!(signature_alter(31, 1), 1);
        assert_eq!(signature_alter(34, -1), -1);
        assert_eq!(signature_alter(28, 1), 0);
        assert_eq!(signature_alter(28, -1), 0);
    }

    #[test]
    fn both_heads_of_an_altered_unison_show_their_sign() {
        let key = Key {
            fifths: 0,
            minor: false,
        };
        let head = |note| Head {
            id: crate::NoteId {
                track_id: 0,
                start: std::time::Duration::ZERO,
                note,
                channel: 0,
            },
            step: 0,
            accidental: None,
            tie_in: false,
            tie_out: false,
        };
        let mut events = [Event {
            tick: 0,
            value: crate::Value {
                base: crate::Base::Quarter,
                dots: 0,
                triplet: false,
            },
            heads: vec![head(60), head(61)],
            beam: None,
            full_bar_rest: false,
        }];
        spell(&mut events, key);
        let signs: Vec<_> = events[0].heads.iter().map(|h| h.accidental).collect();
        assert_eq!(signs, [Some(Accidental::Natural), Some(Accidental::Sharp)]);
    }
}
