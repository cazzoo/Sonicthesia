//! Onsets onto a grid, one quarter-note window at a time, and notes into chords.

use std::collections::HashMap;

use crate::{Source, Span, Staff, TPQ};

/// (grid step in ticks, penalty): 16ths, triplet 8ths, triplet 16ths, 32nds.
const GRIDS: [(u32, f64); 4] = [(12, 0.0), (16, 0.02), (8, 0.035), (6, 0.05)];
/// Onsets of one pitch this close (in ticks) are one onset, played twice.
const SAME_ONSET: f64 = 3.0;
/// A gap before the next chord shorter than this is closed: a 16th.
const REST_MIN: u64 = 12;
/// So is a gap of at most one part in `GAP_SHARE` of the time to the next chord,
const GAP_SHARE: u64 = 4;
/// and a gap of a 16th when the next chord is at most this far: an eighth.
const SHORT_NOTE: u64 = 24;

/// Part of a bar, at most a quarter note long.
struct Window {
    start: u64,
    len: u32,
    /// The grid step, `None` when no note starts here.
    grid: Option<u32>,
}

pub(crate) struct Quantised {
    /// Per note: start and end in ticks.
    pub times: Vec<(u64, u64)>,
    pub fit: f32,
}

/// The notes of one staff that start together.
pub(crate) struct Chord {
    pub start: u64,
    pub end: u64,
    /// Indices into the notes.
    pub notes: Vec<usize>,
}

fn windows(spans: &[Span]) -> Vec<Window> {
    spans
        .iter()
        .flat_map(|s| {
            (0..s.ticks.div_ceil(TPQ)).map(move |k| Window {
                start: s.start + u64::from(k * TPQ),
                len: TPQ.min(s.ticks - k * TPQ),
                grid: None,
            })
        })
        .collect()
}

/// The window holding `tick`.
fn window_at(windows: &[Window], tick: f64) -> usize {
    windows
        .partition_point(|w| (w.start as f64) <= tick)
        .saturating_sub(1)
}

fn round_to(offset: f64, step: u32) -> u32 {
    ((offset / f64::from(step)).round().max(0.0) as u32).saturating_mul(step)
}

/// The positions of the onsets `offsets` (ticks in the window, pitch; in time order) on the
/// grid `step`, after the positions already taken. `None` when two onsets of one pitch
/// cannot be kept apart.
fn place(
    offsets: &[(f64, u8)],
    step: u32,
    len: u32,
    taken: &HashMap<u8, (u32, f64)>,
) -> Option<Vec<u32>> {
    let mut taken = taken.clone();
    let mut out = Vec::with_capacity(offsets.len());
    for &(offset, pitch) in offsets {
        let mut at = round_to(offset, step).min(len);
        if let Some(&(last, raw)) = taken.get(&pitch)
            && at <= last
        {
            if offset - raw <= SAME_ONSET {
                at = last;
            } else {
                at = last + step;
                if at >= len {
                    return None;
                }
            }
        }
        taken.insert(pitch, (at, offset));
        out.push(at);
    }
    Some(out)
}

pub(crate) fn quantise(spans: &[Span], notes: &[Source]) -> Quantised {
    let mut windows = windows(spans);
    let mut times = vec![(0u64, 0u64); notes.len()];
    let mut steps = vec![0u32; notes.len()];
    let mut error = 0.0f64;
    let mut taken: HashMap<u8, (u32, f64)> = HashMap::new();
    let mut offsets: Vec<(f64, u8)> = Vec::new();
    let mut next = 0;
    let count = windows.len();
    for (w, window) in windows.iter_mut().enumerate() {
        let start = window.start as f64;
        let len = window.len;
        let first = next;
        // Notes are sorted by onset. The last window takes whatever is left.
        while next < notes.len() && (w + 1 == count || notes[next].onset < start + f64::from(len)) {
            next += 1;
        }
        if first == next {
            taken.clear();
            continue;
        }
        offsets.clear();
        offsets.extend(
            notes[first..next]
                .iter()
                .map(|n| (n.onset - start, n.id.note)),
        );

        let mut ranked: Vec<(f64, u32)> = GRIDS
            .iter()
            .filter(|g| len % g.0 == 0)
            .map(|&(step, penalty)| {
                let sum: f64 = offsets
                    .iter()
                    .map(|o| (o.0 - f64::from(round_to(o.0, step))).abs())
                    .sum();
                (sum / offsets.len() as f64 / f64::from(TPQ) + penalty, step)
            })
            .collect();
        ranked.sort_by(|a, b| a.0.total_cmp(&b.0));
        // An odd window of an odd meter holds one position.
        let best = ranked.first().map_or(len, |r| r.1);
        let (step, positions) = std::iter::once(best)
            .chain(ranked.iter().map(|r| r.1).filter(|&s| s < best))
            .find_map(|step| Some((step, place(&offsets, step, len, &taken)?)))
            .unwrap_or_else(|| {
                let merged = offsets.iter().map(|o| round_to(o.0, best).min(len));
                (best, merged.collect())
            });

        window.grid = Some(step);
        // What rounded up to the end is the next window's first position.
        taken.clear();
        for (i, (&at, &(offset, pitch))) in positions.iter().zip(&offsets).enumerate() {
            times[first + i].0 = window.start + u64::from(at);
            steps[first + i] = step;
            error += (offset - f64::from(at)).abs() / f64::from(TPQ);
            if at == len {
                taken.insert(pitch, (0, offset - f64::from(len)));
            }
        }
    }

    // Releases, on the grid of the window they fall in; at least one step long.
    for (i, note) in notes.iter().enumerate() {
        let (start, step) = (times[i].0, steps[i]);
        let window = &windows[window_at(&windows, note.end)];
        let grid = window.grid.unwrap_or(if window.len.is_multiple_of(step) {
            step
        } else {
            GRIDS[0].0.min(window.len)
        });
        let offset = (note.end - window.start as f64).min(f64::from(window.len));
        let end = window.start + u64::from(round_to(offset, grid).min(window.len));
        times[i].1 = end.max(start + u64::from(step));
    }

    let mean = error / notes.len().max(1) as f64;
    Quantised {
        times,
        fit: 1.0 - (4.0 * mean).clamp(0.0, 1.0) as f32,
    }
}

/// The chords of each staff (treble, bass), with their final lengths.
pub(crate) fn chords(notes: &[Source], quantised: &Quantised) -> [Vec<Chord>; 2] {
    let mut staves: [Vec<Chord>; 2] = Default::default();
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by_key(|&i| (quantised.times[i].0, notes[i].id.note));
    for i in order {
        let staff = match notes[i].staff {
            Staff::Treble => &mut staves[0],
            Staff::Bass => &mut staves[1],
        };
        let (start, end) = quantised.times[i];
        match staff.last_mut() {
            Some(chord) if chord.start == start => {
                chord.end = chord.end.max(end);
                chord.notes.push(i);
            }
            _ => staff.push(Chord {
                start,
                end,
                notes: vec![i],
            }),
        }
    }
    for staff in &mut staves {
        for i in 1..staff.len() {
            let next = staff[i].start;
            let chord = &mut staff[i - 1];
            let span = next - chord.start;
            let gap = next.saturating_sub(chord.end);
            if chord.end > next
                || gap < REST_MIN
                || gap * GAP_SHARE <= span
                || (gap == REST_MIN && span <= SHORT_NOTE)
            {
                chord.end = next;
            }
        }
    }
    staves
}
