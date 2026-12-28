//! The key of each bar: from the file, else estimated once for the song.

use course_model::bars::BarMap;
use midi_file::MidiFile;

use crate::{Source, Span};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Key {
    /// Sharps when positive, flats when negative.
    pub fifths: i8,
    pub minor: bool,
}

const C_MAJOR: Key = Key {
    fifths: 0,
    minor: false,
};

/// Krumhansl-Kessler key profiles, from the tonic up.
const MAJOR: [f32; 12] = [
    6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88,
];
const MINOR: [f32; 12] = [
    6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17,
];
/// The weight of a note of no length, in seconds.
const MIN_WEIGHT: f32 = 0.001;

/// Pearson correlation of `weights` with `profile` rotated to `tonic`.
fn correlation(weights: &[f32; 12], profile: &[f32; 12], tonic: usize) -> f32 {
    let mean = |v: &[f32; 12]| v.iter().sum::<f32>() / 12.0;
    let (mw, mp) = (mean(weights), mean(profile));
    let (mut top, mut w2, mut p2) = (0.0, 0.0, 0.0);
    for (pc, weight) in weights.iter().enumerate() {
        let w = weight - mw;
        let p = profile[(pc + 12 - tonic) % 12] - mp;
        top += w * p;
        w2 += w * w;
        p2 += p * p;
    }
    if w2 > 0.0 {
        top / (w2 * p2).sqrt()
    } else {
        0.0
    }
}

/// The signature of the major key on pitch class `tonic`: -5 (D flat) to 6 (F sharp).
fn major_fifths(tonic: usize) -> i8 {
    let fifths = (tonic * 7 % 12) as i8;
    if fifths > 6 { fifths - 12 } else { fifths }
}

/// The best of the 24 keys for the time spent on each pitch class.
fn estimate(weights: &[f32; 12]) -> Key {
    let mut best = (0.0, C_MAJOR);
    for tonic in 0..12 {
        for (profile, minor) in [(&MAJOR, false), (&MINOR, true)] {
            let score = correlation(weights, profile, tonic);
            if score > best.0 {
                let major = if minor { (tonic + 3) % 12 } else { tonic };
                let fifths = major_fifths(major);
                best = (score, Key { fifths, minor });
            }
        }
    }
    best.1
}

/// The key in force in each of `spans`. A change takes effect from the next bar line.
pub(crate) fn per_bar(file: &MidiFile, map: &BarMap, spans: &[Span], notes: &[Source]) -> Vec<Key> {
    let signatures = &file.key_signatures;
    // A lone C major at the start is what many programs write when they know nothing.
    let stated = signatures.len() > 1
        || signatures
            .iter()
            .any(|s| s.fifths != 0 || s.minor || s.absolute_pulses != 0);
    if !stated {
        let mut weights = [0.0; 12];
        for n in notes {
            weights[usize::from(n.id.note % 12)] += n.secs.max(MIN_WEIGHT);
        }
        return vec![estimate(&weights); spans.len()];
    }
    let ppq = f64::from(file.tempo_track.pulses_per_quarter_note().max(1));
    spans
        .iter()
        .map(|span| {
            let pulse = map.bar_start_quarters(span.number) * ppq + 0.5;
            let n = signatures.partition_point(|s| (s.absolute_pulses as f64) <= pulse);
            n.checked_sub(1).map_or(C_MAJOR, |i| Key {
                fifths: signatures[i].fifths,
                minor: signatures[i].minor,
            })
        })
        .collect()
}
