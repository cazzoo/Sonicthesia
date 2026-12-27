//! From a MIDI file to a grand staff: bars, chords, rests, spelled heads and beams. No
//! drawing and no interface. One voice per staff: a chord ends where the next one starts.

mod beams;
pub mod engrave;
mod key;
mod quantise;
mod rhythm;
mod spell;

use std::time::Duration;

use course_model::bars::BarMap;
use midi_file::{Hand, HandMap, MidiFile};

/// Ticks per quarter note: holds 32nds, dotted 16ths and 16th triplets.
pub const TPQ: u32 = 48;

/// A file that runs past this many bars is cut there.
const MAX_BARS: u32 = 100_000;
/// The General MIDI percussion channel (0-based): never written.
const DRUM_CHANNEL: u8 = 9;
const MIDDLE_C: u8 = 60;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Staff {
    Treble,
    Bass,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Base {
    Whole,
    Half,
    Quarter,
    Eighth,
    Sixteenth,
    ThirtySecond,
}

impl Base {
    fn ticks(self) -> u32 {
        (TPQ * 4) >> self as u32
    }
}

/// A written duration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Value {
    pub base: Base,
    /// 0 or 1.
    pub dots: u8,
    pub triplet: bool,
}

impl Value {
    pub fn ticks(self) -> u32 {
        let mut ticks = self.base.ticks();
        if self.dots > 0 {
            ticks += ticks / 2;
        }
        if self.triplet {
            ticks = ticks * 2 / 3;
        }
        ticks
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accidental {
    Flat,
    Natural,
    Sharp,
    DoubleSharp,
    DoubleFlat,
}

/// Finds the [`midi_file::MidiNote`] of a head again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NoteId {
    pub track_id: usize,
    pub start: Duration,
    pub note: u8,
    pub channel: u8,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Head {
    pub id: NoteId,
    /// Diatonic position, C4 = 28.
    pub step: i32,
    pub accidental: Option<Accidental>,
    pub tie_in: bool,
    pub tie_out: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    /// Ticks from the start of the bar.
    pub tick: u32,
    pub value: Value,
    /// Empty: a rest. Sorted by step.
    pub heads: Vec<Head>,
    pub beam: Option<u32>,
    /// The rest of an empty bar: it lasts the whole bar, whatever `value` says.
    pub full_bar_rest: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Bar {
    /// 1-based, as in [`BarMap`].
    pub number: u32,
    pub ticks: u32,
    /// Seconds.
    pub start: f32,
    pub end: f32,
    /// Seconds at each quarter from the bar's start, so that a change of tempo inside the
    /// bar is followed.
    pub beats: Vec<f32>,
    pub time_sig: (u8, u8),
    /// Sharps when positive, flats when negative.
    pub key: i8,
    pub show_time_sig: bool,
    pub show_key: bool,
    /// Treble, then bass.
    pub staves: [Vec<Event>; 2],
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub bars: Vec<Bar>,
    /// 0 to 1: how well the file sits on the grid.
    pub fit: f32,
}

/// A note to write, with its times in ticks from the start of the song (not yet quantised).
struct Source {
    id: NoteId,
    staff: Staff,
    onset: f64,
    end: f64,
    secs: f32,
}

/// A bar in ticks.
struct Span {
    number: u32,
    start: u64,
    ticks: u32,
}

/// The notes of the hands (of every track but the drums when no hand has any), by onset.
fn sources(file: &MidiFile, hands: &HandMap, map: &BarMap) -> Vec<Source> {
    let ticks = |d: Duration| map.secs_to_quarters(d.as_secs_f64()) * f64::from(TPQ);
    let by_hand = hands.has_hand_notes();
    let mut found: Vec<Source> = file
        .tracks
        .iter()
        .flat_map(|t| t.notes.iter())
        .filter(|n| n.channel != DRUM_CHANNEL)
        .filter_map(|n| {
            let staff = match hands.hand_of(n) {
                Some(Hand::Right) => Staff::Treble,
                Some(Hand::Left) => Staff::Bass,
                None if by_hand => return None,
                None if n.note >= MIDDLE_C => Staff::Treble,
                None => Staff::Bass,
            };
            Some(Source {
                id: NoteId {
                    track_id: n.track_id,
                    start: n.start,
                    note: n.note,
                    channel: n.channel,
                },
                staff,
                onset: ticks(n.start),
                end: ticks(n.start + n.duration),
                secs: n.duration.as_secs_f32(),
            })
        })
        .collect();
    found.sort_by(|a, b| a.onset.total_cmp(&b.onset).then(a.id.note.cmp(&b.id.note)));
    found
}

/// The shortest value, a 32nd. Bar lines are kept on this lattice, so that written values
/// always fill a bar, also after a signature change in the middle of one.
const LATTICE: u32 = TPQ / 8;

fn bar_tick(map: &BarMap, bar: u32) -> u64 {
    let steps = map.bar_start_quarters(bar) * f64::from(TPQ / LATTICE);
    steps.round() as u64 * u64::from(LATTICE)
}

/// The bars from the start until one starts at or after `until`.
fn spans(map: &BarMap, until: u64) -> Vec<Span> {
    let mut spans = Vec::new();
    let mut start = 0;
    for number in 1..=MAX_BARS {
        let next = bar_tick(map, number + 1);
        // A signature change a hair after a bar line leaves a bar of no length: skip it.
        if next > start {
            spans.push(Span {
                number,
                start,
                ticks: (next - start) as u32,
            });
        }
        start = next;
        if start >= until {
            break;
        }
    }
    spans
}

/// The time signature in force at `quarters`.
fn time_sig(file: &MidiFile, quarters: f64) -> (u8, u8) {
    let ppq = f64::from(file.tempo_track.pulses_per_quarter_note().max(1));
    let pulse = quarters * ppq + 0.5;
    let n = file
        .time_signatures
        .partition_point(|s| (s.absolute_pulses as f64) <= pulse);
    match n.checked_sub(1) {
        Some(i) => {
            let s = file.time_signatures[i];
            (s.numerator, s.denominator)
        }
        None => (4, 4),
    }
}

/// Write `file` on a grand staff, the right hand above and the left hand below.
pub fn build(file: &MidiFile, hands: &HandMap) -> Sheet {
    let map = BarMap::from_file(file);
    let notes = sources(file, hands, &map);
    if notes.is_empty() {
        return Sheet {
            bars: Vec::new(),
            fit: 1.0,
        };
    }

    // One spare beat: rounding may move an onset or a release past the last one.
    let until = notes.iter().fold(0.0f64, |m, n| m.max(n.end).max(n.onset));
    let mut spans = spans(&map, until as u64 + u64::from(TPQ));
    let quantised = quantise::quantise(&spans, &notes);
    let chords = quantise::chords(&notes, &quantised);

    let last = chords.iter().flatten().fold(0, |m, c| m.max(c.end));
    spans.retain(|s| s.start < last);
    let keys = key::per_bar(file, &map, &spans, &notes);

    let mut bars: Vec<Bar> = Vec::with_capacity(spans.len());
    for (span, key) in spans.iter().zip(&keys) {
        let time_sig = time_sig(file, map.bar_start_quarters(span.number));
        let secs = |tick: u64| map.quarters_to_secs(tick as f64 / f64::from(TPQ)) as f32;
        let previous = bars.last();
        bars.push(Bar {
            number: span.number,
            ticks: span.ticks,
            start: secs(span.start),
            end: secs(span.start + u64::from(span.ticks)),
            beats: (0..span.ticks.div_ceil(TPQ))
                .map(|k| secs(span.start + u64::from(k * TPQ)))
                .collect(),
            time_sig,
            key: key.fifths,
            show_time_sig: previous.is_none_or(|b| b.time_sig != time_sig),
            show_key: previous.is_none_or(|b| b.key != key.fifths),
            staves: Default::default(),
        });
    }

    for (staff, chords) in chords.iter().enumerate() {
        rhythm::write_staff(&mut bars, &spans, staff, chords, &notes, &quantised);
    }
    let mut next_beam = 0;
    for (bar, key) in bars.iter_mut().zip(&keys) {
        for events in &mut bar.staves {
            spell::spell(events, *key);
            beams::beam(events, bar.time_sig, &mut next_beam);
        }
    }
    Sheet {
        bars,
        fit: quantised.fit,
    }
}

#[cfg(test)]
mod tests;
