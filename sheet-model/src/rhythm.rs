//! Lengths into written values: split at bar lines and beats, tie what was split.

use crate::{
    Bar, Base, Event, Head, Source, Span, TPQ, Value,
    quantise::{Chord, Quantised},
};

const BASES: [Base; 6] = [
    Base::Whole,
    Base::Half,
    Base::Quarter,
    Base::Eighth,
    Base::Sixteenth,
    Base::ThirtySecond,
];
/// The beat of compound time: a dotted quarter.
pub(crate) const COMPOUND_BEAT: u32 = TPQ * 3 / 2;
const HALF_NOTE: u32 = TPQ * 2;
/// Positions that are not multiples of this belong to a triplet.
const STRAIGHT: u32 = 6;

/// 3/8, 6/8, 9/8 and 12/8.
pub(crate) fn is_compound(time_sig: (u8, u8)) -> bool {
    time_sig.1 == 8 && matches!(time_sig.0, 3 | 6 | 9 | 12)
}

/// Where a triplet of quarters starts in its half note.
const QUARTER_TRIPLET: [u32; 2] = [32, 64];

/// How one quarter-note window of a bar is divided.
#[derive(Clone, Copy, PartialEq)]
enum Division {
    Straight,
    /// In triplets of its own.
    Triplet,
    /// Part of the triplet of quarters that fills the half note from this tick.
    Quarters(u32),
}

/// What the splitting of a stretch of one bar depends on.
struct Meter<'a> {
    time_sig: (u8, u8),
    ticks: u32,
    /// Per quarter-note window of the bar, for this staff.
    divisions: &'a [Division],
}

impl Meter<'_> {
    fn division(&self, window: u32) -> Division {
        let found = self.divisions.get(window as usize);
        found.copied().unwrap_or(Division::Straight)
    }

    /// Can a value from outside end at `tick`?
    fn may_end(&self, tick: u32) -> bool {
        match self.division(tick / TPQ) {
            Division::Straight => true,
            Division::Triplet => (tick % TPQ).is_multiple_of(8),
            Division::Quarters(from) => tick == from,
        }
    }

    /// May the plain or dotted value of `len` ticks start at `at`, in a stretch up to
    /// `stop`?
    fn allows(&self, at: u32, len: u32, dotted: bool, rest: bool, stop: u32) -> bool {
        let end = at + len;
        if is_compound(self.time_sig) {
            let beat = COMPOUND_BEAT;
            return if at / beat != (end - 1) / beat {
                // Only whole beats: dotted halves and dotted wholes.
                at.is_multiple_of(beat) && len.is_multiple_of(beat * 2) && dotted
            } else if rest {
                (!dotted && (at % beat).is_multiple_of(len))
                    || (len == beat && at.is_multiple_of(beat))
            } else {
                true
            };
        }
        let beat = (TPQ * 4 / u32::from(self.time_sig.1.max(1))).max(1);
        if rest {
            let aligned = if len <= beat { at % beat } else { at };
            return !dotted && aligned % len == 0;
        }
        if at / beat == (end - 1) / beat {
            return true;
        }
        // Four beats and more, in pairs: the middle of the bar stays visible.
        let halves = self.time_sig.0 >= 4 && self.time_sig.0.is_multiple_of(2);
        let middle = self.ticks / 2;
        if halves && at < middle && middle < end && len < HALF_NOTE {
            return false;
        }
        let inside_half = !halves || at / middle.max(1) == (end - 1) / middle.max(1);
        // A syncopation ends the note or ends on a beat: no offbeat value tied onwards.
        let whole = end == stop || end.is_multiple_of(beat);
        at.is_multiple_of(beat) || (!dotted && inside_half && whole && at.is_multiple_of(len / 2))
    }

    /// The first value of the stretch `at..end`.
    fn first_value(&self, at: u32, end: u32, rest: bool) -> Option<Value> {
        let window = at / TPQ;
        let start = window * TPQ;
        let stop = self.ticks.min(start + TPQ);
        let triplet = |base| Value {
            base,
            dots: 0,
            triplet: true,
        };
        match self.division(window) {
            Division::Quarters(from) if at > from || end < from + HALF_NOTE => {
                let limit = end.min(from + HALF_NOTE);
                return [Base::Half, Base::Quarter]
                    .map(triplet)
                    .into_iter()
                    .find(|v| {
                        let grid = if rest { v.ticks() } else { v.ticks().min(32) };
                        at + v.ticks() <= limit && (at - from).is_multiple_of(grid)
                    });
            }
            Division::Triplet if at > start || end < stop => {
                let limit = end.min(stop);
                return BASES.map(triplet).into_iter().find(|v| {
                    let len = v.ticks();
                    let grid = if rest { len } else { len / 2 };
                    // A triplet 32nd is on no grid.
                    v.base != Base::ThirtySecond
                        && at + len <= limit
                        && (at - start).is_multiple_of(grid)
                });
            }
            _ => {}
        }
        // Stop before a triplet that the stretch only enters.
        let last = (end - 1) / TPQ;
        let limit = match self.division(last) {
            Division::Quarters(from) if end < from + HALF_NOTE => from,
            Division::Triplet if end < self.ticks.min(last * TPQ + TPQ) => last * TPQ,
            _ => end,
        };
        BASES
            .iter()
            .flat_map(|&base| {
                [1, 0].map(|dots| Value {
                    base,
                    dots,
                    triplet: false,
                })
            })
            // A dotted 32nd is on no grid.
            .filter(|v| !(v.dots == 1 && v.base == Base::ThirtySecond))
            .find(|v| {
                let len = v.ticks();
                at + len <= limit
                    && self.may_end(at + len)
                    && self.allows(at, len, v.dots > 0, rest, end)
            })
    }

    /// The values filling `at..end`, with their positions.
    fn split(&self, mut at: u32, end: u32, rest: bool) -> Vec<(u32, Value)> {
        let mut out = Vec::new();
        while at < end {
            let value = self.first_value(at, end, rest).unwrap_or_else(|| {
                debug_assert!(false, "no value fits {at}..{end} in {:?}", self.time_sig);
                filler(end - at)
            });
            out.push((at, value));
            at += value.ticks();
        }
        out
    }
}

/// The longest value of any kind for a gap of `left` ticks that the rules could not fill,
/// leaving no rest too short to write.
fn filler(left: u32) -> Value {
    let all = BASES.iter().flat_map(|&base| {
        [(0, false), (1, false), (0, true)].map(|(dots, triplet)| Value {
            base,
            dots,
            triplet,
        })
    });
    // A dotted 32nd is 9 ticks: it would leave an odd rest.
    all.filter(|v| v.ticks() % 2 == 0 && v.ticks() <= left && left - v.ticks() != 2)
        .max_by_key(|v| v.ticks())
        // Under 4 ticks nothing fits; no grid makes such a gap.
        .unwrap_or(Value {
            base: Base::ThirtySecond,
            dots: 0,
            triplet: true,
        })
}

/// How each window of each bar is divided, from the ticks where the chords start and end.
fn divisions(bars: &[Bar], spans: &[Span], chords: &[Chord]) -> Vec<Vec<Division>> {
    let mut inside: Vec<Vec<u32>> = vec![Vec::new(); spans.len()];
    for tick in chords.iter().flat_map(|c| [c.start, c.end]) {
        let bar = bar_at(spans, tick);
        let Some(span) = spans.get(bar) else { continue };
        let offset = tick.saturating_sub(span.start) as u32;
        if offset < span.ticks {
            inside[bar].push(offset);
        }
    }
    let of_bar = |(i, span): (usize, &Span)| {
        let mut found = vec![Division::Straight; span.ticks.div_ceil(TPQ) as usize];
        for &tick in &inside[i] {
            if !tick.is_multiple_of(STRAIGHT) {
                found[(tick / TPQ) as usize] = Division::Triplet;
            }
        }
        if !is_compound(bars[i].time_sig) {
            // Half notes from the bar's start in which nothing happens but on their thirds.
            for from in (0..span.ticks / HALF_NOTE).map(|k| k * HALF_NOTE) {
                let mut ticks = inside[i]
                    .iter()
                    .filter(|&&t| t > from && t < from + HALF_NOTE)
                    .map(|t| t - from)
                    .peekable();
                if ticks.peek().is_some() && ticks.all(|t| QUARTER_TRIPLET.contains(&t)) {
                    let window = (from / TPQ) as usize;
                    found[window..window + 2].fill(Division::Quarters(from));
                }
            }
        }
        found
    };
    spans.iter().enumerate().map(of_bar).collect()
}

/// The bar holding `tick`.
fn bar_at(spans: &[Span], tick: u64) -> usize {
    spans.partition_point(|s| s.start <= tick).saturating_sub(1)
}

/// Write the chords of one staff, and the rests between them, into `bars`. Heads get their
/// `step` and accidental later.
pub(crate) fn write_staff(
    bars: &mut [Bar],
    spans: &[Span],
    staff: usize,
    chords: &[Chord],
    notes: &[Source],
    quantised: &Quantised,
) {
    let divisions = divisions(bars, spans, chords);

    // Chords and the rests between them, covering the song.
    let total = spans.last().map_or(0, |s| s.start + u64::from(s.ticks));
    let mut stretches: Vec<(u64, u64, Option<&Chord>)> = Vec::with_capacity(chords.len() * 2);
    let mut at = 0;
    for chord in chords {
        if chord.start > at {
            stretches.push((at, chord.start, None));
        }
        stretches.push((chord.start, chord.end, Some(chord)));
        at = chord.end;
    }
    if total > at {
        stretches.push((at, total, None));
    }

    for (start, end, chord) in stretches {
        for i in bar_at(spans, start)..spans.len() {
            let span = &spans[i];
            let span_end = span.start + u64::from(span.ticks);
            if span.start >= end {
                break;
            }
            let from = start.max(span.start);
            let to = end.min(span_end);
            if from >= to {
                continue;
            }
            let meter = Meter {
                time_sig: bars[i].time_sig,
                ticks: span.ticks,
                divisions: &divisions[i],
            };
            if chord.is_none() && from == span.start && to == span_end {
                bars[i].staves[staff].push(Event {
                    tick: 0,
                    value: Value {
                        base: Base::Whole,
                        dots: 0,
                        triplet: false,
                    },
                    heads: Vec::new(),
                    beam: None,
                    full_bar_rest: true,
                });
                continue;
            }
            let pieces = meter.split(
                (from - span.start) as u32,
                (to - span.start) as u32,
                chord.is_none(),
            );
            for (tick, value) in pieces {
                let at = span.start + u64::from(tick);
                let heads = chord.map_or_else(Vec::new, |c| {
                    c.notes
                        .iter()
                        .map(|&n| Head {
                            id: notes[n].id,
                            step: 0,
                            accidental: None,
                            tie_in: at > quantised.times[n].0,
                            tie_out: at + u64::from(value.ticks()) < end,
                        })
                        .collect()
                });
                bars[i].staves[staff].push(Event {
                    tick,
                    value,
                    heads,
                    beam: None,
                    full_bar_rest: false,
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filler_leaves_nothing_out() {
        for gap in (4..=400).step_by(2) {
            let mut left = gap;
            while left > 0 {
                left -= filler(left).ticks();
            }
        }
    }
}
