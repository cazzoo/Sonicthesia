//! Positions of everything on a scrolling grand staff, in staff spaces (1.0 is the distance
//! between two staff lines), y down. No colours and no pixels. The staff lines themselves
//! are left to the renderer: five from [`TREBLE_TOP`] and five from
//! [`Engraving::bass_top`].
//!
//! Glyph items are at their SMuFL origin. Items are sorted by `x`, which is where each one
//! starts.

use std::collections::HashMap;

use crate::{Accidental, Bar, Base, Event, Head, NoteId, Sheet, Staff, TPQ};

#[cfg(test)]
mod tests;

/// The top staff line of the treble staff.
pub const TREBLE_TOP: f32 = 0.0;
/// The least and the most the top line of the bass staff is put down.
const BASS_NEAR: f32 = 8.5;
const BASS_FAR: f32 = 14.0;
/// The room wanted between the signs of the two staves,
const CLEARANCE: f32 = 1.5;
/// in this share of the columns.
const CLEAR_PERCENT: usize = 98;

/// Where everything is laid out; the bass staff is moved down afterwards.
const TOPS: [f32; 2] = [TREBLE_TOP, BASS_NEAR];
/// The diatonic step of the top line of each staff: F5 and A3.
const TOP_STEPS: [i32; 2] = [38, 26];
const STAVES: [Staff; 2] = [Staff::Treble, Staff::Bass];
/// A treble chord wholly under this step may be drawn on the bass staff (below G3),
const TREBLE_CROSSES: i32 = 25;
/// and a bass chord wholly over this one on the treble staff (above F4).
const BASS_CROSSES: i32 = 31;

/// Least distance between two columns: that of a sixteenth note. Longer notes take more, by
/// the usual power of their length.
const MIN_GAP: f32 = 2.5;
const SIXTEENTH: f32 = 12.0;
const SPACING_POWER: f32 = 0.57;
const AFTER_BAR: f32 = 1.5;

/// Width of a black or half head, and of a whole one.
const HEAD: f32 = 1.18;
const WHOLE_HEAD: f32 = 1.69;
const STEM_WIDTH: f32 = 0.12;
const STEM: f32 = 3.5;
const BEAMED_STEM: f32 = 2.7;
/// Where a stem leaves its head, from the head's centre.
const STEM_FOOT: f32 = 0.17;
const BEAM_THICK: f32 = 0.5;
const BEAM_STEP: f32 = 0.75;
const BEAM_SLOPE: f32 = 0.12;
const BEAM_RISE: f32 = 1.0;
const STUB: f32 = 1.1;
const LEDGER_OUT: f32 = 0.4;
const LEDGER_WIDTH: f32 = 0.16;
const BAR_WIDTH: f32 = 0.16;
const DOT_GAP: f32 = 0.25;
const DOT: f32 = 0.4;
/// Between two columns of accidentals, and between accidentals and heads.
const ACCIDENTAL_GAP: f32 = 0.2;
/// Accidentals closer than this many steps (3 spaces) take different columns.
const ACCIDENTAL_STEPS: i32 = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glyph {
    TrebleClef,
    BassClef,
    Flat,
    Natural,
    Sharp,
    DoubleSharp,
    DoubleFlat,
    HeadBlack,
    HeadHalf,
    HeadWhole,
    /// The number of flags, 1 to 3.
    FlagUp(u8),
    FlagDown(u8),
    Rest(Base),
    Digit(u8),
    Dot,
}

impl Glyph {
    /// The SMuFL code point.
    pub fn codepoint(self) -> char {
        let code = match self {
            Glyph::TrebleClef => 0xE050,
            Glyph::BassClef => 0xE062,
            Glyph::Flat => 0xE260,
            Glyph::Natural => 0xE261,
            Glyph::Sharp => 0xE262,
            Glyph::DoubleSharp => 0xE263,
            Glyph::DoubleFlat => 0xE264,
            Glyph::HeadWhole => 0xE0A2,
            Glyph::HeadHalf => 0xE0A3,
            Glyph::HeadBlack => 0xE0A4,
            Glyph::FlagUp(n) => 0xE240 + 2 * u32::from(n.clamp(1, 3) - 1),
            Glyph::FlagDown(n) => 0xE241 + 2 * u32::from(n.clamp(1, 3) - 1),
            Glyph::Rest(base) => 0xE4E3 + base as u32,
            Glyph::Digit(n) => 0xE080 + u32::from(n.min(9)),
            Glyph::Dot => 0xE1E7,
        };
        char::from_u32(code).unwrap_or(' ')
    }

    /// The width in staff spaces, as drawn by Bravura.
    pub fn width(self) -> f32 {
        match self {
            Glyph::TrebleClef => 2.69,
            Glyph::BassClef => 2.75,
            Glyph::Flat => 0.91,
            Glyph::Natural => 0.68,
            Glyph::Sharp | Glyph::DoubleSharp => 1.0,
            Glyph::DoubleFlat => 1.66,
            Glyph::HeadBlack | Glyph::HeadHalf => HEAD,
            Glyph::HeadWhole => WHOLE_HEAD,
            Glyph::FlagUp(_) => 1.13,
            Glyph::FlagDown(_) => 1.22,
            Glyph::Rest(Base::Whole | Base::Half) => 1.13,
            Glyph::Rest(Base::Quarter) => 1.08,
            Glyph::Rest(Base::Eighth) => 1.0,
            Glyph::Rest(Base::Sixteenth) => 1.28,
            Glyph::Rest(Base::ThirtySecond) => 1.45,
            Glyph::Digit(1) => 1.34,
            Glyph::Digit(_) => 1.8,
            Glyph::Dot => DOT,
        }
    }

    /// How far Bravura draws above and below the glyph's origin.
    fn reach(self) -> (f32, f32) {
        match self {
            Glyph::TrebleClef => (4.4, 2.63),
            Glyph::BassClef => (1.05, 2.54),
            Glyph::Flat | Glyph::DoubleFlat => (1.75, 0.7),
            Glyph::Sharp | Glyph::Natural => (1.4, 1.4),
            Glyph::DoubleSharp => (0.5, 0.5),
            Glyph::HeadBlack | Glyph::HeadHalf | Glyph::HeadWhole => (0.5, 0.5),
            // A flag hangs from, or rises to, the tip of its stem.
            Glyph::FlagUp(_) => (0.05, 3.25),
            Glyph::FlagDown(_) => (3.25, 0.05),
            Glyph::Rest(Base::Whole) => (0.05, 0.55),
            Glyph::Rest(Base::Half) => (0.55, 0.05),
            Glyph::Rest(Base::Quarter) => (1.5, 1.5),
            Glyph::Rest(Base::Eighth) => (0.7, 1.0),
            Glyph::Rest(Base::Sixteenth) => (0.7, 2.0),
            Glyph::Rest(Base::ThirtySecond) => (1.7, 2.0),
            Glyph::Digit(_) => (1.0, 1.0),
            Glyph::Dot => (0.2, 0.2),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    Glyph(Glyph),
    /// Stems, ledger lines and bar lines: from (x, y) to (x + dx, y + dy), centred on it.
    Line {
        dx: f32,
        dy: f32,
        width: f32,
    },
    /// From (x, y) to (x + dx, y + dy) along its middle, `thick` high.
    Beam {
        dx: f32,
        dy: f32,
        thick: f32,
    },
    /// A curve from (x, y) to (x + dx, y), bulging up or down.
    Tie {
        dx: f32,
        up: bool,
    },
    /// A "3" centred on (x + dx / 2, y), over the notes from x to x + dx.
    Triplet {
        dx: f32,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    pub x: f32,
    pub y: f32,
    pub shape: Shape,
    /// The note a head, accidental, dot or tie belongs to, with its hand.
    pub note: Option<(NoteId, Staff)>,
    /// The staff it is drawn on. `None`: it spans both.
    pub staff: Option<Staff>,
}

impl Item {
    /// Where the item ends; it starts at `x`.
    pub fn right(&self) -> f32 {
        self.x
            + match self.shape {
                Shape::Glyph(glyph) => glyph.width(),
                Shape::Line { dx, width, .. } => dx.max(width / 2.0),
                Shape::Beam { dx, .. } | Shape::Tie { dx, .. } | Shape::Triplet { dx } => dx,
            }
    }

    /// The highest and lowest y the item reaches (y down).
    fn extent(&self) -> (f32, f32) {
        let around = |above: f32, below: f32| (self.y - above, self.y + below);
        match self.shape {
            Shape::Glyph(glyph) => {
                let (above, below) = glyph.reach();
                around(above, below)
            }
            Shape::Line { dy, width, .. } => {
                // Stems end flat; level lines have their width.
                let half = if dy == 0.0 { width / 2.0 } else { 0.0 };
                around(half - dy.min(0.0), half + dy.max(0.0))
            }
            Shape::Beam { dy, thick, .. } => {
                around(thick / 2.0 - dy.min(0.0), thick / 2.0 + dy.max(0.0))
            }
            Shape::Tie { dx, up } => {
                let bulge = (0.25 + dx * 0.06).min(0.9);
                if up {
                    around(bulge, 0.0)
                } else {
                    around(0.0, bulge)
                }
            }
            Shape::Triplet { .. } => around(0.75, 0.75),
        }
    }
}

/// The key and time signature in force, for the fixed left part.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Header {
    /// Sharps when positive, flats when negative.
    pub key: i8,
    pub time_sig: (u8, u8),
    /// The engraving's [`Engraving::bass_top`].
    pub bass_top: f32,
}

impl Header {
    /// The clefs, key and time signature of both staves, from x = 0, and their width.
    pub fn items(&self) -> (Vec<Item>, f32) {
        let mut out = Vec::new();
        for (staff, clef, line) in [(0, Glyph::TrebleClef, 3.0), (1, Glyph::BassClef, 1.0)] {
            out.push(glyph(0.5, TOPS[staff] + line, clef, staff));
        }
        let mut x = 3.75;
        x += key_signature(&mut out, x, 0, self.key);
        x += time_signature(&mut out, x + 0.3, self.time_sig) + 0.3;
        lower_bass(&mut out, self.bass_top);
        (out, x + 0.5)
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Engraving {
    /// By x.
    pub items: Vec<Item>,
    pub width: f32,
    /// The top line of the bass staff: far enough down for the song's low treble and high
    /// bass notes.
    pub bass_top: f32,
    /// The highest and lowest y of all items (y down).
    pub top: f32,
    pub bottom: f32,
    /// (seconds, x) of the columns, both strictly increasing.
    columns: Vec<(f32, f32)>,
    /// Staff spaces per second before the first column and after the last one.
    rates: (f32, f32),
    /// The header from each time on.
    headers: Vec<(f32, Header)>,
    /// The longest item.
    reach: f32,
}

/// Linear between the points of `table`, as `from` to `to`.
fn interpolate(
    table: &[(f32, f32)],
    value: f32,
    from: impl Fn(&(f32, f32)) -> f32,
    to: impl Fn(&(f32, f32)) -> f32,
    rates: (f32, f32),
) -> f32 {
    let (Some(first), Some(last)) = (table.first(), table.last()) else {
        return value;
    };
    if value <= from(first) {
        return to(first) + (value - from(first)) * rates.0;
    }
    if value >= from(last) {
        return to(last) + (value - from(last)) * rates.1;
    }
    let n = table.partition_point(|p| from(p) <= value);
    let (a, b) = (&table[n - 1], &table[n]);
    to(a) + (value - from(a)) / (from(b) - from(a)) * (to(b) - to(a))
}

impl Engraving {
    pub fn x_at(&self, secs: f32) -> f32 {
        interpolate(&self.columns, secs, |p| p.0, |p| p.1, self.rates)
    }

    pub fn secs_at(&self, x: f32) -> f32 {
        let rates = (self.rates.0.recip(), self.rates.1.recip());
        interpolate(&self.columns, x, |p| p.1, |p| p.0, rates)
    }

    /// A run of items holding every one that touches `x0..=x1` (and some that may not).
    pub fn items_between(&self, x0: f32, x1: f32) -> &[Item] {
        let from = self.items.partition_point(|i| i.x < x0 - self.reach);
        let to = self.items.partition_point(|i| i.x <= x1);
        &self.items[from..to.max(from)]
    }

    pub fn header(&self, secs: f32) -> Header {
        let n = self.headers.partition_point(|h| h.0 <= secs);
        let empty = Header {
            key: 0,
            time_sig: (4, 4),
            bass_top: self.bass_top,
        };
        let found = self.headers.get(n.saturating_sub(1));
        found.map_or(empty, |h| Header {
            bass_top: self.bass_top,
            ..h.1
        })
    }
}

fn glyph(x: f32, y: f32, glyph: Glyph, staff: usize) -> Item {
    Item {
        x,
        y,
        shape: Shape::Glyph(glyph),
        note: None,
        staff: Some(STAVES[staff]),
    }
}

fn line(x: f32, y: f32, dx: f32, dy: f32, width: f32, staff: Option<usize>) -> Item {
    Item {
        x,
        y,
        shape: Shape::Line { dx, dy, width },
        note: None,
        staff: staff.map(|s| STAVES[s]),
    }
}

/// The y of a diatonic step on a staff.
fn step_y(staff: usize, step: i32) -> f32 {
    TOPS[staff] + (TOP_STEPS[staff] - step) as f32 * 0.5
}

/// Is `step` on a line (or a ledger line) of the staff?
fn on_line(staff: usize, step: i32) -> bool {
    (TOP_STEPS[staff] - step) % 2 == 0
}

/// Write the signature of `fifths` on both staves, after naturals for what `old` had and it
/// drops. Returns the width.
fn key_signature(out: &mut Vec<Item>, x: f32, old: i8, fifths: i8) -> f32 {
    // Treble steps, in the order of the sharps and of the flats; the bass is two octaves
    // lower.
    const SHARPS: [i32; 7] = [38, 35, 39, 36, 33, 37, 34];
    const FLATS: [i32; 7] = [34, 37, 33, 36, 32, 35, 31];
    let steps = |fifths: i8| {
        let table = if fifths > 0 { &SHARPS } else { &FLATS };
        &table[..usize::from(fifths.unsigned_abs().min(7))]
    };
    let kept = if i16::from(old) * i16::from(fifths) > 0 {
        usize::from(fifths.unsigned_abs())
    } else {
        0
    };
    let sign = if fifths > 0 {
        Glyph::Sharp
    } else {
        Glyph::Flat
    };
    let naturals = steps(old).iter().skip(kept).map(|&s| (s, Glyph::Natural));
    let signs: Vec<(i32, Glyph)> = naturals
        .chain(steps(fifths).iter().map(|&s| (s, sign)))
        .collect();
    let mut at = x;
    for (step, sign) in signs {
        for (staff, octaves) in [(0, 0), (1, 14)] {
            out.push(glyph(at, step_y(staff, step - octaves), sign, staff));
        }
        at += sign.width() + 0.1;
    }
    at - x
}

/// Write a time signature on both staves. Returns the width.
fn time_signature(out: &mut Vec<Item>, x: f32, (n, d): (u8, u8)) -> f32 {
    let digits = |mut v: u8| {
        let mut digits = vec![Glyph::Digit(v % 10)];
        while v >= 10 {
            v /= 10;
            digits.insert(0, Glyph::Digit(v % 10));
        }
        digits
    };
    let width = |g: &[Glyph]| g.iter().map(|g| g.width()).sum::<f32>();
    let (top, bottom) = (digits(n), digits(d));
    let widest = width(&top).max(width(&bottom));
    for (staff, top_line) in TOPS.into_iter().enumerate() {
        for (digits, y) in [(&top, 1.0), (&bottom, 3.0)] {
            let mut at = x + (widest - width(digits)) / 2.0;
            for &digit in digits {
                out.push(glyph(at, top_line + y, digit, staff));
                at += digit.width();
            }
        }
    }
    widest
}

/// One head of a chord, placed against the column's x.
struct Note<'a> {
    head: &'a Head,
    x: f32,
    accidental: Option<f32>,
}

/// One event of one staff, laid out against its column's x.
struct Chord<'a> {
    event: &'a Event,
    /// The staff it is drawn on, and the hand that plays it.
    staff: usize,
    hand: usize,
    /// A rest that notes of the other hand are drawn over.
    hidden: bool,
    bar: usize,
    /// By step, one per pitch.
    notes: Vec<Note<'a>>,
    up: bool,
    left: f32,
    right: f32,
}

fn head_width(base: Base) -> f32 {
    if base == Base::Whole {
        WHOLE_HEAD
    } else {
        HEAD
    }
}

fn flags(base: Base) -> u8 {
    (base as u8).saturating_sub(Base::Quarter as u8)
}

fn accidental_glyph(accidental: Accidental) -> Glyph {
    match accidental {
        Accidental::Flat => Glyph::Flat,
        Accidental::Natural => Glyph::Natural,
        Accidental::Sharp => Glyph::Sharp,
        Accidental::DoubleSharp => Glyph::DoubleSharp,
        Accidental::DoubleFlat => Glyph::DoubleFlat,
    }
}

/// Stem up, for notes from step `low` to `high`: the one farthest from the middle line
/// decides, and on a draw the stem goes down.
fn stem_up(staff: usize, low: i32, high: i32) -> bool {
    let middle = TOP_STEPS[staff] - 4;
    high - middle < middle - low
}

impl<'a> Chord<'a> {
    fn new(event: &'a Event, hand: usize, bar: usize) -> Self {
        // Two tracks doubling a pitch: one head, the first.
        let mut heads: Vec<&Head> = Vec::with_capacity(event.heads.len());
        for head in &event.heads {
            if !heads.iter().any(|h| h.id.note == head.id.note) {
                heads.push(head);
            }
        }
        Self {
            event,
            staff: hand,
            hand,
            hidden: false,
            bar,
            notes: heads
                .into_iter()
                .map(|head| Note {
                    head,
                    x: 0.0,
                    accidental: None,
                })
                .collect(),
            up: false,
            left: 0.0,
            right: 0.0,
        }
    }

    fn low(&self) -> i32 {
        self.notes.first().map_or(0, |n| n.head.step)
    }

    fn high(&self) -> i32 {
        self.notes.last().map_or(0, |n| n.head.step)
    }

    fn needs_ledger(&self) -> bool {
        let top = TOP_STEPS[self.staff];
        !self.notes.is_empty() && (self.high() >= top + 2 || self.low() <= top - 10)
    }

    /// Place the heads and accidentals and measure the room taken, once `up` is known.
    fn lay_out(&mut self, beamed: bool) {
        let base = self.event.value.base;
        if self.notes.is_empty() {
            if !self.event.full_bar_rest {
                self.right = Glyph::Rest(base).width();
                if self.event.value.dots > 0 {
                    self.right += DOT_GAP + DOT;
                }
            }
            return;
        }
        let width = head_width(base);
        let across = width - STEM_WIDTH;
        // A second moves one head over: the upper one right, or the lower one left. A
        // cluster with no room on either side takes a further place.
        let count = self.notes.len();
        let side = if self.up { across } else { -across };
        // The steps last taken in each place out from the stem.
        let mut taken: Vec<i32> = Vec::new();
        for i in 0..count {
            let i = if self.up { i } else { count - 1 - i };
            let step = self.notes[i].head.step;
            let free = taken.iter().position(|&s| (s - step).abs() > 1);
            let place = free.unwrap_or_else(|| {
                taken.push(step);
                taken.len() - 1
            });
            taken[place] = step;
            self.notes[i].x = side * place as f32;
        }
        let leftmost = self.notes.iter().fold(0.0f32, |m, n| m.min(n.x));
        let rightmost = self.notes.iter().fold(0.0f32, |m, n| m.max(n.x)) + width;

        // Accidentals, from the top down, each in the nearest column with room.
        let mut columns: Vec<(i32, f32)> = Vec::new(); // (lowest step so far, width)
        let mut chosen = vec![0; count];
        for i in (0..count).rev() {
            let head = self.notes[i].head;
            let Some(accidental) = head.accidental else {
                continue;
            };
            let wide = accidental_glyph(accidental).width();
            let free = columns
                .iter()
                .position(|c| c.0 - head.step >= ACCIDENTAL_STEPS);
            let column = free.unwrap_or_else(|| {
                columns.push((head.step, 0.0));
                columns.len() - 1
            });
            columns[column] = (head.step, columns[column].1.max(wide));
            chosen[i] = column;
        }
        let clear = if self.needs_ledger() { LEDGER_OUT } else { 0.0 };
        let mut edge = leftmost - clear;
        let edges: Vec<f32> = columns
            .iter()
            .map(|c| {
                edge -= ACCIDENTAL_GAP + c.1;
                edge
            })
            .collect();
        for (note, column) in self.notes.iter_mut().zip(chosen) {
            if let Some(accidental) = note.head.accidental {
                let wide = accidental_glyph(accidental).width();
                // Right aligned in its column.
                note.accidental = Some(edges[column] + columns[column].1 - wide);
            }
        }
        self.left = -edge.min(leftmost - clear);
        self.right = rightmost + clear;
        if self.event.value.dots > 0 {
            self.right = self.right.max(rightmost + DOT_GAP + DOT);
        }
        if self.up && !beamed && flags(base) > 0 {
            self.right = self.right.max(width + 1.07);
        }
    }

    fn stem_x(&self, x: f32) -> f32 {
        if self.up {
            x + HEAD - STEM_WIDTH / 2.0
        } else {
            x + STEM_WIDTH / 2.0
        }
    }

    /// The y of the head at the far end of the stem from the tip, and of the one nearest.
    fn ends(&self) -> (f32, f32) {
        let (low, high) = (
            step_y(self.staff, self.low()),
            step_y(self.staff, self.high()),
        );
        if self.up { (low, high) } else { (high, low) }
    }

    fn stem(&self, x: f32, tip: f32) -> Item {
        let (foot, _) = self.ends();
        let foot = foot + if self.up { -STEM_FOOT } else { STEM_FOOT };
        line(
            self.stem_x(x),
            foot,
            0.0,
            tip - foot,
            STEM_WIDTH,
            Some(self.staff),
        )
    }

    /// Heads, accidentals, dots and ledger lines, or the rest.
    fn draw(&self, x: f32, out: &mut Vec<Item>) {
        let staff = self.staff;
        let value = self.event.value;
        if self.notes.is_empty() {
            if self.event.full_bar_rest || self.hidden {
                return;
            }
            // Whole rests hang from the fourth line, the others sit on the middle one.
            let y = TOPS[staff] + if value.base == Base::Whole { 1.0 } else { 2.0 };
            let rest = Glyph::Rest(value.base);
            out.push(glyph(x, y, rest, staff));
            if value.dots > 0 {
                let at = x + rest.width() + DOT_GAP;
                out.push(glyph(at, TOPS[staff] + 1.5, Glyph::Dot, staff));
            }
            return;
        }
        let shape = match value.base {
            Base::Whole => Glyph::HeadWhole,
            Base::Half => Glyph::HeadHalf,
            _ => Glyph::HeadBlack,
        };
        let width = head_width(value.base);
        let dot_x = x + self.notes.iter().fold(0.0f32, |m, n| m.max(n.x)) + width + DOT_GAP;
        let mut dotted: Vec<i32> = Vec::new();
        for note in self.notes.iter().rev() {
            let step = note.head.step;
            let of_note = Some((note.head.id, STAVES[self.hand]));
            let mut push = |x: f32, y: f32, shape: Glyph| {
                out.push(Item {
                    note: of_note,
                    ..glyph(x, y, shape, staff)
                });
            };
            push(x + note.x, step_y(staff, step), shape);
            if let (Some(accidental), Some(at)) = (note.head.accidental, note.accidental) {
                push(x + at, step_y(staff, step), accidental_glyph(accidental));
            }
            if value.dots > 0 {
                // In a space: up from a line, or down when that one is taken.
                let mut space = step + i32::from(on_line(staff, step));
                while dotted.contains(&space) {
                    space -= 2;
                }
                dotted.push(space);
                push(dot_x, step_y(staff, space), Glyph::Dot);
            }
        }

        let top = TOP_STEPS[staff];
        // Lines above and below the staff, each as long as the heads that need it.
        let above = (top + 2..=self.high()).step_by(2);
        let below = (self.low()..=top - 10).rev();
        let below = below.filter(|&s| on_line(staff, s));
        for (step, over) in above.map(|s| (s, true)).chain(below.map(|s| (s, false))) {
            let reaching = self.notes.iter().filter(|n| {
                if over {
                    n.head.step >= step
                } else {
                    n.head.step <= step
                }
            });
            let (from, to) = reaching.fold((f32::MAX, f32::MIN), |(a, b), n| {
                (a.min(n.x), b.max(n.x + width))
            });
            out.push(line(
                x + from - LEDGER_OUT,
                step_y(staff, step),
                to - from + 2.0 * LEDGER_OUT,
                0.0,
                LEDGER_WIDTH,
                Some(staff),
            ));
        }
    }

    /// The stem and flag of a chord outside any beam. Returns the stem's tip.
    fn single_stem(&self, x: f32, out: &mut Vec<Item>) -> Option<f32> {
        let base = self.event.value.base;
        if self.notes.is_empty() || base == Base::Whole {
            return None;
        }
        let (_, near) = self.ends();
        let middle = TOPS[self.staff] + 2.0;
        let count = flags(base);
        // Room for the third flag.
        let length = STEM + if count > 2 { 0.75 } else { 0.0 };
        let tip = if self.up {
            (near - length).min(middle)
        } else {
            (near + length).max(middle)
        };
        out.push(self.stem(x, tip));
        if count > 0 {
            let flag = if self.up {
                Glyph::FlagUp(count)
            } else {
                Glyph::FlagDown(count)
            };
            let at = self.stem_x(x) - STEM_WIDTH / 2.0;
            out.push(glyph(at, tip, flag, self.staff));
        }
        Some(tip)
    }
}

/// The stems and beams of a beamed group. Returns the tip of each stem.
fn draw_beam(group: &[Chord], xs: &[f32], out: &mut Vec<Item>) -> Vec<f32> {
    let up = group[0].up;
    let staff = group[0].staff;
    let middle = TOPS[staff] + 2.0;
    // Towards the tips: -1 when the stems go up. In these units a larger number is farther.
    let out_sign = if up { -1.0 } else { 1.0 };
    let stems: Vec<f32> = group.iter().zip(xs).map(|(c, &x)| c.stem_x(x)).collect();
    let near: Vec<f32> = group.iter().map(|c| c.ends().1).collect();
    let count = group.len();
    let (x0, span) = (stems[0], stems[count - 1] - stems[0]);
    let (first, last) = (near[0], near[count - 1]);
    let beyond = |y: f32| (y - first) * out_sign > 0.0 && (y - last) * out_sign > 0.0;
    let rise = if near[1..count - 1].iter().any(|&y| beyond(y)) || span <= 0.0 {
        0.0
    } else {
        let limit = (BEAM_SLOPE * span).min(BEAM_RISE);
        (last - first).clamp(-limit, limit)
    };
    let slope = if span > 0.0 { rise / span } else { 0.0 };

    // The line through the stem tips, as its y at the first stem.
    let mut at_first = (first + last - rise) / 2.0 + out_sign * STEM;
    for ((chord, &x), &y) in group.iter().zip(&stems).zip(&near) {
        let shortest = BEAMED_STEM
            + if flags(chord.event.value.base) > 2 {
                0.5
            } else {
                0.0
            };
        let offset = slope * (x - x0);
        for wanted in [y + out_sign * shortest - offset, middle - offset] {
            if (wanted - at_first) * out_sign > 0.0 {
                at_first = wanted;
            }
        }
    }
    let tips: Vec<f32> = stems.iter().map(|x| at_first + slope * (x - x0)).collect();
    for ((chord, &x), &tip) in group.iter().zip(xs).zip(&tips) {
        out.push(chord.stem(x, tip));
    }

    let beam = |out: &mut Vec<Item>, from: f32, to: f32, level: u8| {
        let depth = BEAM_THICK / 2.0 + BEAM_STEP * f32::from(level);
        out.push(Item {
            x: from,
            y: at_first + slope * (from - x0) - out_sign * depth,
            shape: Shape::Beam {
                dx: to - from,
                dy: slope * (to - from),
                thick: BEAM_THICK,
            },
            note: None,
            staff: Some(STAVES[staff]),
        });
    };
    let half = STEM_WIDTH / 2.0;
    beam(out, stems[0] - half, stems[count - 1] + half, 0);
    for level in 1..3 {
        let mut i = 0;
        while i < count {
            let mut end = i;
            while end < count && flags(group[end].event.value.base) > level {
                end += 1;
            }
            if end - i > 1 {
                beam(out, stems[i] - half, stems[end - 1] + half, level);
            } else if end - i == 1 {
                // A stub towards the neighbour.
                if i == 0 {
                    beam(out, stems[i] - half, stems[i] - half + STUB, level);
                } else {
                    beam(out, stems[i] + half - STUB, stems[i] + half, level);
                }
            }
            i = end.max(i + 1);
        }
    }
    tips
}

/// The "3" of each group of triplets of one staff of one bar, with a bracket where no beam
/// holds the group together.
fn draw_triplets(chords: &[Chord], xs: &[f32], tips: &[Option<f32>], out: &mut Vec<Item>) {
    let mut i = 0;
    while i < chords.len() {
        // A group ends where its values add up to a beat: a quarter, or a half note
        // for a triplet of quarters.
        let mut end = i;
        while end < chords.len() && chords[end].event.value.triplet {
            let event = chords[end].event;
            end += 1;
            if (event.tick + event.value.ticks()).is_multiple_of(TPQ) {
                break;
            }
        }
        if end == i {
            i += 1;
            continue;
        }
        let group = &chords[i..end];
        let lead = group.iter().find(|c| !c.notes.is_empty());
        let staff = lead.map_or(group[0].staff, |c| c.staff);
        let up = lead.is_none_or(|c| c.up);
        let beam = group[0].event.beam;
        let beamed = beam.is_some() && group.iter().all(|c| c.event.beam == beam);
        let width = |c: &Chord| {
            if c.notes.is_empty() {
                Glyph::Rest(c.event.value.base).width()
            } else {
                HEAD
            }
        };
        let (from, to) = (xs[i], xs[end - 1] + width(&chords[end - 1]));
        // Clear of every stem, head and rest of the group.
        let mut y = TOPS[staff] + if up { 0.0 } else { 4.0 };
        for (k, chord) in group.iter().enumerate() {
            let mut ys = vec![tips[i + k]];
            if !chord.notes.is_empty() {
                ys.push(Some(step_y(chord.staff, chord.low())));
                ys.push(Some(step_y(chord.staff, chord.high())));
            }
            for at in ys.into_iter().flatten() {
                y = if up { y.min(at) } else { y.max(at) };
            }
        }
        if beamed {
            // By the beam itself, not by the farthest point of the group.
            let ends = (tips[i], tips[end - 1]);
            if let (Some(a), Some(b)) = ends {
                y = (a + b) / 2.0;
            }
        }
        let y = y + if up { -1.0 } else { 1.0 };
        out.push(Item {
            x: from,
            y,
            shape: Shape::Triplet { dx: to - from },
            note: None,
            staff: Some(STAVES[staff]),
        });
        if !beamed {
            let hook = if up { 0.6 } else { -0.6 };
            let side = ((to - from) / 2.0 - 0.8).max(0.0);
            for (x, dx) in [(from, side), (to - side, side)] {
                out.push(line(x, y, dx, 0.0, 0.1, Some(staff)));
            }
            for x in [from, to] {
                out.push(line(x, y, 0.0, hook, 0.1, Some(staff)));
            }
        }
        i = end;
    }
}

/// The ties from each head to the next one of its note.
fn draw_ties(chords: &[Chord], xs: &[f32], out: &mut Vec<Item>) {
    for (i, chord) in chords.iter().enumerate() {
        let Some(next) = chords.get(i + 1) else { break };
        let count = chord.notes.len();
        for (k, note) in chord.notes.iter().enumerate() {
            if !note.head.tie_out {
                continue;
            }
            let Some(to) = next.notes.iter().find(|n| n.head.id == note.head.id) else {
                continue;
            };
            // Away from the stem for one note; a chord's ties part in the middle.
            let up = if count == 1 || (count % 2 == 1 && k == count / 2) {
                !chord.up
            } else {
                k >= count / 2
            };
            let mut from = xs[i] + note.x + head_width(chord.event.value.base);
            if chord.event.value.dots > 0 {
                from += DOT_GAP + DOT;
            }
            let from = from + 0.1;
            let end = xs[i + 1] + to.x - 0.1;
            out.push(Item {
                x: from,
                y: step_y(chord.staff, note.head.step) + if up { -0.3 } else { 0.3 },
                shape: Shape::Tie {
                    dx: (end - from).max(0.4),
                    up,
                },
                note: Some((note.head.id, STAVES[chord.hand])),
                staff: Some(STAVES[chord.staff]),
            });
        }
    }
}

/// Seconds at `tick` of `bar`.
fn secs_in(bar: &Bar, tick: u32) -> f32 {
    let beat = (tick / TPQ) as usize;
    let Some(&from) = bar.beats.get(beat) else {
        return bar.end;
    };
    let to = bar.beats.get(beat + 1).copied().unwrap_or(bar.end);
    let start = beat as u32 * TPQ;
    let ticks = TPQ.min(bar.ticks.saturating_sub(start)).max(1);
    from + (to - from) * (tick - start) as f32 / ticks as f32
}

/// The signature changes written at the start of `bar`, from `x`. Returns their width.
fn signatures(previous: &Bar, bar: &Bar, x: f32, out: &mut Vec<Item>) -> f32 {
    let mut at = x;
    if bar.show_key && previous.key != bar.key {
        at += key_signature(out, at, previous.key, bar.key) + 0.4;
    }
    if bar.show_time_sig {
        at += time_signature(out, at, bar.time_sig) + 0.4;
    }
    at - x
}

/// Per hand, per event of a bar.
type Marks = [Vec<bool>; 2];

/// The events of `bar` drawn on the other hand's staff, and the rests hidden for them.
///
/// A beam group (or a chord alone) crosses when all its notes are far out on the other
/// side, the other staff has only rests all along it, and none of its notes is tied.
fn crossing(bar: &Bar) -> (Marks, Marks) {
    let marks = || {
        [
            vec![false; bar.staves[0].len()],
            vec![false; bar.staves[1].len()],
        ]
    };
    let (mut moved, mut hidden) = (marks(), marks());
    let end_of = |e: &Event| {
        e.tick
            + if e.full_bar_rest {
                bar.ticks
            } else {
                e.value.ticks()
            }
    };
    for (hand, events) in bar.staves.iter().enumerate() {
        let far = |h: &Head| {
            let out = if hand == 0 {
                h.step < TREBLE_CROSSES
            } else {
                h.step > BASS_CROSSES
            };
            out && !h.tie_in && !h.tie_out
        };
        let mut i = 0;
        while i < events.len() {
            let end = group_end(events, i);
            let group = &events[i..end];
            let (from, to) = (group[0].tick, end_of(&group[group.len() - 1]));
            let under = |e: &Event| e.tick < to && end_of(e) > from;
            let other = &bar.staves[1 - hand];
            if group.iter().any(|e| !e.heads.is_empty())
                && group.iter().all(|e| e.heads.iter().all(far))
                && other.iter().all(|e| !under(e) || e.heads.is_empty())
            {
                moved[hand][i..end].fill(true);
                for (mark, event) in hidden[1 - hand].iter_mut().zip(other) {
                    *mark |= under(event);
                }
            }
            i = end;
        }
    }
    (moved, hidden)
}

/// The index after the last event of the beam group starting at `i`.
fn group_end(events: &[Event], i: usize) -> usize {
    let beam = events[i].beam;
    let mut end = i + 1;
    while beam.is_some() && end < events.len() && events[end].beam == beam {
        end += 1;
    }
    end
}

/// Move what was laid out on the bass staff down to `bass_top`.
fn lower_bass(items: &mut [Item], bass_top: f32) {
    let by = bass_top - BASS_NEAR;
    for item in items {
        match (item.staff, &mut item.shape) {
            (Some(Staff::Bass), _) => item.y += by,
            // The bar lines reach the bottom of the bass staff.
            (None, Shape::Line { dy, .. }) => *dy += by,
            _ => {}
        }
    }
}

/// Where the bass staff goes: down until the two staves clear each other by [`CLEARANCE`]
/// wherever they share an x range, in all columns but the worst few. `items` are by x.
fn staff_distance(items: &[Item], columns: &[(f32, f32)]) -> f32 {
    // What each column asks for.
    let mut wanted = vec![0.0f32; columns.len()];
    // Per staff: (right end, the edge that faces the other staff).
    let mut open: [Vec<(f32, f32)>; 2] = Default::default();
    for item in items {
        let Some(staff) = item.staff else { continue };
        let (side, edge) = match staff {
            Staff::Treble => (0, item.extent().1),
            // Above the bass staff's top line.
            Staff::Bass => (1, item.extent().0 - BASS_NEAR),
        };
        open[1 - side].retain(|o| o.0 > item.x);
        let column = columns.partition_point(|c| c.1 <= item.x).saturating_sub(1);
        if let Some(wanted) = wanted.get_mut(column) {
            for &(_, other) in &open[1 - side] {
                let (low, high) = if side == 0 {
                    (edge, other)
                } else {
                    (other, edge)
                };
                *wanted = wanted.max(low - high + CLEARANCE);
            }
        }
        open[side].push((item.right(), edge));
    }
    wanted.sort_by(f32::total_cmp);
    let rank = (wanted.len() * CLEAR_PERCENT).div_ceil(100);
    let found = wanted.get(rank.saturating_sub(1)).copied();
    found.unwrap_or(0.0).clamp(BASS_NEAR, BASS_FAR)
}

/// The room after a column that lasts `ticks`, before what its neighbour needs.
fn spacing(ticks: u64) -> f32 {
    MIN_GAP * (ticks as f32 / SIXTEENTH).powf(SPACING_POWER)
}

/// Place every sign of `sheet`.
pub fn engrave(sheet: &Sheet) -> Engraving {
    // The chords of each hand, in order, with stems and room.
    let crossings: Vec<(Marks, Marks)> = sheet.bars.iter().map(crossing).collect();
    let mut staves: [Vec<Chord>; 2] = Default::default();
    for (hand, chords) in staves.iter_mut().enumerate() {
        for (bar, (b, (moved, hidden))) in sheet.bars.iter().zip(&crossings).enumerate() {
            let events = &b.staves[hand];
            let mut i = 0;
            while i < events.len() {
                let end = group_end(events, i);
                let first = chords.len();
                chords.extend(events[i..end].iter().map(|e| Chord::new(e, hand, bar)));
                let group = &mut chords[first..];
                let staff = if moved[hand][i] { 1 - hand } else { hand };
                let sounding = || group.iter().filter(|c| !c.notes.is_empty());
                let low = sounding().map(Chord::low).min().unwrap_or(0);
                let high = sounding().map(Chord::high).max().unwrap_or(0);
                let up = stem_up(staff, low, high);
                let beamed = group.len() > 1;
                for (chord, &hidden) in group.iter_mut().zip(&hidden[hand][i..end]) {
                    chord.staff = staff;
                    chord.hidden = hidden;
                    chord.up = up;
                    chord.lay_out(beamed);
                }
                i = end;
            }
        }
    }

    // Columns: every place where either staff has an event, with the room it takes.
    let mut room: Vec<Vec<(u32, f32, f32)>> = vec![Vec::new(); sheet.bars.len()];
    for chord in staves.iter().flatten() {
        room[chord.bar].push((chord.event.tick, chord.left, chord.right));
    }
    let mut items = Vec::new();
    let mut columns: Vec<(f32, f32)> = Vec::new();
    let mut places: Vec<HashMap<u32, f32>> = vec![HashMap::new(); sheet.bars.len()];
    // The x of the line at the start of each bar, and after the signatures there.
    let mut lines: Vec<(f32, f32)> = Vec::with_capacity(sheet.bars.len() + 1);
    let mut headers = Vec::with_capacity(sheet.bars.len());
    let mut x = 0.0;
    let mut reach_right = 0.0;
    // In ticks from the first bar: this bar's start and the last column.
    let (mut bar_start, mut last_column) = (0u64, 0u64);
    let bar_line = |x: f32| {
        line(
            x,
            TREBLE_TOP,
            0.0,
            BASS_NEAR + 4.0 - TREBLE_TOP,
            BAR_WIDTH,
            None,
        )
    };
    for (b, bar) in sheet.bars.iter().enumerate() {
        room[b].sort_by_key(|r| r.0);
        headers.push((
            bar.start,
            Header {
                key: bar.key,
                time_sig: bar.time_sig,
                bass_top: BASS_NEAR,
            },
        ));
        let mut i = 0;
        while i < room[b].len() {
            let tick = room[b][i].0;
            let (mut left, mut right) = (0.0f32, 0.0f32);
            while i < room[b].len() && room[b][i].0 == tick {
                left = left.max(room[b][i].1);
                right = right.max(room[b][i].2);
                i += 1;
            }
            let ticks = bar_start + u64::from(tick) - last_column;
            last_column += ticks;
            let apart = (MIN_GAP + left)
                .max(spacing(ticks))
                .max(reach_right + left + 0.4);
            if columns.is_empty() {
                x = 1.0 + left;
                lines.push((0.0, 0.0));
            } else if tick == 0 {
                let previous = &sheet.bars[b - 1];
                let mut signs = Vec::new();
                let wide = signatures(previous, bar, 0.0, &mut signs);
                x += apart + AFTER_BAR + wide;
                let at = x - left - wide - 1.0;
                items.push(bar_line(at));
                items.extend(signs.into_iter().map(|mut item| {
                    item.x += at + 0.5;
                    item
                }));
                lines.push((at, at + wide));
            } else {
                x += apart;
            }
            reach_right = right;
            places[b].insert(tick, x);
            // Strictly increasing, however fast the tempo.
            let secs = secs_in(bar, tick);
            let secs = columns.last().map_or(secs, |c| secs.max(c.0.next_up()));
            columns.push((secs, x));
        }
        bar_start += u64::from(bar.ticks);
    }

    // The end of the song.
    let mut width = 0.0;
    if let (Some(bar), Some(last)) = (sheet.bars.last(), columns.last().copied()) {
        let apart = MIN_GAP
            .max(spacing(bar_start - last_column))
            .max(reach_right + 0.4);
        let end = last.1 + apart;
        items.push(bar_line(end));
        lines.push((end, end));
        columns.push((bar.end.max(last.0.next_up()), end));
        width = end + 0.5;
    }

    for chords in &staves {
        let xs: Vec<f32> = chords
            .iter()
            .map(|c| places[c.bar].get(&c.event.tick).copied().unwrap_or(0.0))
            .collect();
        let mut tips: Vec<Option<f32>> = vec![None; chords.len()];
        let mut i = 0;
        while i < chords.len() {
            let chord = &chords[i];
            let mut end = i + 1;
            while chord.event.beam.is_some()
                && end < chords.len()
                && chords[end].event.beam == chord.event.beam
            {
                end += 1;
            }
            for k in i..end {
                chords[k].draw(xs[k], &mut items);
            }
            if end - i > 1 {
                let drawn = draw_beam(&chords[i..end], &xs[i..end], &mut items);
                for (tip, y) in tips[i..end].iter_mut().zip(drawn) {
                    *tip = Some(y);
                }
            } else {
                tips[i] = chord.single_stem(xs[i], &mut items);
            }
            let bar_ends = (lines.get(chord.bar), lines.get(chord.bar + 1));
            let shown = chord.event.full_bar_rest && !chord.hidden;
            if let (true, (Some(start), Some(next))) = (shown, bar_ends) {
                // In the middle of the bar.
                let rest = Glyph::Rest(Base::Whole);
                let at = (start.1 + next.0 - rest.width()) / 2.0;
                items.push(glyph(at, TOPS[chord.staff] + 1.0, rest, chord.staff));
            }
            i = end;
        }
        let mut i = 0;
        while i < chords.len() {
            let mut end = i;
            while end < chords.len() && chords[end].bar == chords[i].bar {
                end += 1;
            }
            draw_triplets(&chords[i..end], &xs[i..end], &tips[i..end], &mut items);
            i = end;
        }
        draw_ties(chords, &xs, &mut items);
    }

    items.sort_by(|a, b| a.x.total_cmp(&b.x));
    let bass_top = staff_distance(&items, &columns);
    lower_bass(&mut items, bass_top);
    let (top, bottom) = items
        .iter()
        .map(Item::extent)
        .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        .unwrap_or((TREBLE_TOP, bass_top + 4.0));
    let reach = items.iter().fold(0.0f32, |m, i| m.max(i.right() - i.x));

    let rate = |a: (f32, f32), b: (f32, f32)| (b.1 - a.1) / (b.0 - a.0).max(1e-6);
    let rates = match (sheet.bars.first(), sheet.bars.last()) {
        (Some(first), Some(last)) => {
            // The first and last bar's own speeds.
            let at = |secs: f32| {
                let n = columns.partition_point(|c| c.0 < secs);
                columns[n.min(columns.len() - 1)]
            };
            let end = columns[columns.len() - 1];
            (rate(columns[0], at(first.end)), rate(at(last.start), end))
        }
        _ => (1.0, 1.0),
    };

    Engraving {
        items,
        width,
        bass_top,
        top,
        bottom,
        columns,
        rates,
        headers,
        reach,
    }
}
