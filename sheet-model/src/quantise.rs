//! Onsets onto a grid per quarter-note window, and notes into chords.

use std::collections::HashMap;

use crate::{Source, Span, Staff, TPQ};

/// (grid step in ticks, penalty): 16ths, triplet 8ths, triplet 16ths, 32nds.
const GRIDS: [(u32, f64); 4] = [(12, 0.0), (16, 0.02), (8, 0.035), (6, 0.05)];
/// The cost of going from straight to triplet grids, or back, from one window to the next
/// that has onsets off the beat. It keeps a loosely played passage in one reading.
const SWITCH: f64 = 0.02;
/// An onset at most this far (in ticks) from a beat is on it.
const ON_BEAT: f64 = 3.0;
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
    /// The grid step of every tick that lands here.
    step: u32,
    /// The notes that start here, as a range of the sorted notes.
    notes: (usize, usize),
}

impl Window {
    /// The grids that fit, as (step, penalty).
    fn grids(&self) -> impl Iterator<Item = (u32, f64)> + use<> {
        let len = self.len;
        GRIDS.into_iter().filter(move |g| len.is_multiple_of(g.0))
    }
}

fn is_triplet(step: u32) -> bool {
    step == 8 || step == 16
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

fn windows(spans: &[Span], notes: &[Source]) -> Vec<Window> {
    let mut windows: Vec<Window> = spans
        .iter()
        .flat_map(|s| {
            (0..s.ticks.div_ceil(TPQ)).map(move |k| Window {
                start: s.start + u64::from(k * TPQ),
                len: TPQ.min(s.ticks - k * TPQ),
                step: 0,
                notes: (0, 0),
            })
        })
        .collect();
    let count = windows.len();
    let mut next = 0;
    for (w, window) in windows.iter_mut().enumerate() {
        // Odd windows of odd meters hold one position.
        window.step = window.grids().next().map_or(window.len, |g| g.0);
        let first = next;
        // An onset a hair before the next beat belongs there. The last window takes
        // whatever is left.
        let end = (window.start + u64::from(window.len)) as f64 - ON_BEAT;
        while next < notes.len() && (w + 1 == count || notes[next].onset < end) {
            next += 1;
        }
        window.notes = (first, next);
    }
    windows
}

/// Onsets (ticks from the window's start, pitch) of the window's notes.
fn offsets<'a>(window: &Window, notes: &'a [Source]) -> impl Iterator<Item = (f64, u8)> + 'a {
    let start = window.start as f64;
    notes[window.notes.0..window.notes.1]
        .iter()
        .map(move |n| (n.onset - start, n.id.note))
}

/// How badly `offsets` sit on the grid: their root mean square distance to it, in quarters.
fn misfit(offsets: &[f64], step: u32) -> f64 {
    let sum: f64 = offsets
        .iter()
        .map(|&o| (o - f64::from(round_to(o, step))).powi(2))
        .sum();
    (sum / offsets.len().max(1) as f64).sqrt() / f64::from(TPQ)
}

/// Choose the grid of every window with onsets off the beat, all at once (a Viterbi pass
/// whose state is the family of the last such window): the sum of each window's misfit and
/// penalty, plus [`SWITCH`] at each change of family, is the least. `None` for the others.
fn choose(windows: &[Window], notes: &[Source]) -> Vec<Option<u32>> {
    // Per decisive window, and per family (straight, triplet): the step and the family it
    // came from.
    let mut trail: Vec<(usize, [(u32, usize); 2])> = Vec::new();
    // The least total ending in each family.
    let mut total: Option<[f64; 2]> = None;
    let none = HashMap::new();
    for (w, window) in windows.iter().enumerate() {
        let found: Vec<(f64, u8)> = offsets(window, notes).collect();
        // Onsets on the beat fit every grid alike: counting them would only water the
        // others down.
        let at: Vec<f64> = found.iter().map(|o| o.0).filter(|&o| o > ON_BEAT).collect();
        if at.is_empty() {
            continue;
        }
        let mut best = [(f64::INFINITY, window.len); 2];
        for (step, penalty) in window.grids() {
            let merges = place(&found, step, window.len, &none).is_none();
            let cost = misfit(&at, step) + penalty + if merges { 1.0 } else { 0.0 };
            let family = usize::from(is_triplet(step));
            if cost < best[family].0 {
                best[family] = (cost, step);
            }
        }
        let mut next = [0.0; 2];
        let mut back = [(window.len, 0); 2];
        for family in 0..2 {
            let (from, before) = match total {
                None => (family, 0.0),
                Some(t) if t[family] <= t[1 - family] + SWITCH => (family, t[family]),
                Some(t) => (1 - family, t[1 - family] + SWITCH),
            };
            next[family] = before + best[family].0;
            back[family] = (best[family].1, from);
        }
        total = Some(next);
        trail.push((w, back));
    }

    let mut steps = vec![None; windows.len()];
    let mut family = usize::from(total.is_some_and(|t| t[1] < t[0]));
    for (w, back) in trail.into_iter().rev() {
        steps[w] = Some(back[family].0);
        family = back[family].1;
    }
    steps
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

/// Give every window its grid. A window with no onset off the beat carries the family of
/// the last one that had: after triplets it takes triplet 8ths, unless the releases in it
/// sit clearly better on 16ths.
fn set_grids(windows: &mut [Window], notes: &[Source]) {
    let chosen = choose(windows, notes);
    let mut releases: Vec<Vec<f64>> = vec![Vec::new(); windows.len()];
    for note in notes {
        let w = window_at(windows, note.end);
        releases[w].push((note.end - windows[w].start as f64).min(f64::from(windows[w].len)));
    }
    let mut triplets = false;
    for ((window, step), releases) in windows.iter_mut().zip(chosen).zip(releases) {
        if let Some(step) = step {
            window.step = step;
            triplets = is_triplet(step);
        } else if triplets
            && window.len.is_multiple_of(GRIDS[1].0)
            && misfit(&releases, GRIDS[1].0) <= misfit(&releases, GRIDS[0].0) + SWITCH
        {
            window.step = GRIDS[1].0;
        }
    }
}

pub(crate) fn quantise(spans: &[Span], notes: &[Source]) -> Quantised {
    let mut windows = windows(spans, notes);
    set_grids(&mut windows, notes);

    // Onsets, on the grid of their window.
    let mut times = vec![(0u64, 0u64); notes.len()];
    let mut error = 0.0f64;
    let mut taken: HashMap<u8, (u32, f64)> = HashMap::new();
    for window in &mut windows {
        let found: Vec<(f64, u8)> = offsets(window, notes).collect();
        let (len, chosen) = (window.len, window.step);
        // Should two onsets of one pitch merge, a finer grid keeps them apart.
        let (step, positions) = std::iter::once(chosen)
            .chain(window.grids().map(|g| g.0).filter(|&s| s < chosen))
            .find_map(|step| Some((step, place(&found, step, len, &taken)?)))
            .unwrap_or_else(|| {
                let merged = found.iter().map(|o| round_to(o.0, chosen).min(len));
                (chosen, merged.collect())
            });
        window.step = step;
        // What rounded up to the end is the next window's first position.
        taken.clear();
        for (i, (&at, &(offset, pitch))) in positions.iter().zip(&found).enumerate() {
            times[window.notes.0 + i].0 = window.start + u64::from(at);
            error += (offset - f64::from(at)).abs() / f64::from(TPQ);
            if at == len {
                taken.insert(pitch, (0, offset - f64::from(len)));
            }
        }
    }

    // Releases, on the grid of the window they fall in; at least one step long.
    for (i, note) in notes.iter().enumerate() {
        let start = times[i].0;
        let window = &windows[window_at(&windows, note.end)];
        let offset = (note.end - window.start as f64).min(f64::from(window.len));
        let end = window.start + u64::from(round_to(offset, window.step).min(window.len));
        times[i].1 = if end > start {
            end
        } else {
            // One step of the grid where it starts, which is then where it ends.
            start + u64::from(windows[window_at(&windows, start as f64)].step)
        };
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
