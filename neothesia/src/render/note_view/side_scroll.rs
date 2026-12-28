//! A roll running sideways: the keyboard stands on the left, low notes at the bottom, and
//! every semitone has a lane of its own. Notes come from the right.

use midi_file::MidiNote;
use neothesia_core::design::studio::TextStyle;

use super::ViewFrame;
use crate::gfx::{
    Color, draw_note_name, draw_rectangle, note_name_width, pop_clip, push_clip, with_opacity,
};
use crate::note_style::{NoteLook, NoteName};
use crate::render::ply::piano_keyboard::upright_row;
use crate::render::ply::waterfall::draw_note_bar;
use crate::ui::kit::button::with_alpha;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// The width of the upright keyboard.
pub(super) const KEYBOARD_W: f32 = 200.0;
/// Semitones kept clear under the lowest note and over the highest,
const MARGIN: u8 = 2;
/// and the fewest shown.
const MIN_KEYS: u8 = 25;
/// The range shown for a song without notes.
const EMPTY_RANGE: (u8, u8) = (48, 72);
/// A bar is this much higher than its lane, to be read.
const BAR_HEIGHT: f32 = 1.2;
/// Left between two notes of one lane.
const NOTE_GAP: f32 = 2.0;
/// Between a note's start and its name.
const NAME_PAD: f32 = 6.0;
const LINE_W: f32 = 2.0;
const BAR_LINE_ALPHA: f32 = 0.2;
/// The most bar lines looked at, which ends a broken file's list.
const MAX_BARS: usize = 256;

fn is_black(note: u8) -> bool {
    [1, 3, 6, 8, 10].contains(&(note % 12))
}

/// The lowest and highest key shown for a song of `pitches`: its own range and two
/// semitones each side, at least 25 of them, and a white key at both ends.
pub fn range(pitches: impl Iterator<Item = u8>) -> (u8, u8) {
    let found = pitches.fold(None, |found: Option<(u8, u8)>, p| {
        let p = p.min(127);
        Some(found.map_or((p, p), |(lo, hi)| (lo.min(p), hi.max(p))))
    });
    let Some((low, high)) = found else {
        return EMPTY_RANGE;
    };
    let (mut low, mut high) = (low.saturating_sub(MARGIN), (high + MARGIN).min(127));
    while high - low + 1 < MIN_KEYS {
        low = low.saturating_sub(1);
        if high - low + 1 < MIN_KEYS {
            high = (high + 1).min(127);
        }
    }
    // 0 and 127 are both white.
    if is_black(low) {
        low -= 1;
    }
    if is_black(high) {
        high += 1;
    }
    (low, high)
}

/// The lanes: right of the keys to the canvas' edge, over the keys' height.
fn lanes(frame: &ViewFrame) -> Rect {
    let kb = frame.keyboard;
    Rect::new(
        kb.right(),
        kb.y,
        (frame.canvas.0 - kb.right()).max(0.0),
        kb.h,
    )
}

/// Where the bar of a note stands: `None` once it is over, not there yet or out of range.
fn note_rect(
    lanes: Rect,
    (low, high): (u8, u8),
    note: &MidiNote,
    now: f32,
    speed: f32,
) -> Option<Rect> {
    if !(low..=high).contains(&note.note) {
        return None;
    }
    let start = note.start.as_secs_f32() - now;
    let x = lanes.x + start * speed + NOTE_GAP / 2.0;
    let w = (note.duration.as_secs_f32() * speed - NOTE_GAP).max(NOTE_GAP);
    if x + w <= lanes.x || x >= lanes.right() {
        return None;
    }
    let (top, row) = upright_row(lanes, low, high, note.note);
    let h = row * BAR_HEIGHT;
    Some(Rect::new(x, top - (h - row) / 2.0, w, h))
}

fn draw_lanes(frame: &ViewFrame, lanes: Rect, (low, high): (u8, u8)) {
    let pal = theme();
    for note in low..=high {
        let (top, row) = upright_row(lanes, low, high, note);
        let colour = if is_black(note) { pal.bg } else { pal.surface };
        draw_rectangle(lanes.x, top, lanes.w, row - 0.5, c(colour));
    }
    let (now, speed) = (frame.time(), frame.fall_speed());
    let until = now + lanes.w / speed;
    for start in (frame.bars.bar_at(now)..)
        .take(MAX_BARS)
        .map(|bar| frame.bars.bar_range_secs(bar, bar).0)
        .take_while(|start| *start < until)
        .filter(|start| *start >= now)
    {
        let x = lanes.x + (start - now) * speed;
        draw_rectangle(
            x,
            lanes.y,
            LINE_W,
            lanes.h,
            with_alpha(c(pal.text), BAR_LINE_ALPHA),
        );
    }
}

/// The name of a note at the start of what shows of its bar, when it fits there.
fn draw_name(name: &NoteName, bar: Rect, from: f32, look: &NoteLook) {
    let style = TextStyle::Caption;
    let width = note_name_width(name, style);
    let start = bar.x.max(from);
    if bar.h < style.spec().size * 0.8 || bar.right() - start < width + 2.0 * NAME_PAD {
        return;
    }
    let ink = if look.hollow {
        c(theme().text)
    } else {
        let [r, g, b] = look.ink;
        Color::from_rgba(r, g, b, 255)
    };
    let baseline = bar.y + bar.h / 2.0 + style.spec().size * 0.36;
    draw_note_name(name, start + NAME_PAD + width / 2.0, baseline, style, ink);
}

pub(super) fn render(frame: &ViewFrame) {
    let Some(range) = frame.range else { return };
    let lanes = lanes(frame);
    draw_lanes(frame, lanes, range);
    let (now, speed, song) = (frame.time(), frame.fall_speed(), frame.song);
    push_clip(lanes.x, lanes.y, lanes.w, lanes.h);
    for note in song.drawn_notes() {
        let Some(bar) = note_rect(lanes, range, note, now, speed) else {
            continue;
        };
        let look = song.look_of(note);
        with_opacity(song.opacity_of(note), || {
            draw_note_bar(bar.x, bar.y, bar.w, bar.h, &look);
            if song.labels() {
                draw_name(&song.name_of(note.note), bar, lanes.x, &look);
            }
        });
    }
    pop_clip();
    // The line the notes are played on.
    draw_rectangle(
        lanes.x - LINE_W / 2.0,
        lanes.y,
        LINE_W,
        lanes.h,
        c(theme().text),
    );
}

pub(super) fn window_secs(frame: &ViewFrame) -> (f32, f32) {
    (0.0, lanes(frame).w / frame.fall_speed())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn note(pitch: u8, start: f32, secs: f32) -> MidiNote {
        let start = Duration::from_secs_f32(start);
        let duration = Duration::from_secs_f32(secs);
        MidiNote {
            start,
            end: start + duration,
            duration,
            note: pitch,
            velocity: 80,
            channel: 0,
            track_id: 0,
            track_color_id: 0,
        }
    }

    #[test]
    fn the_range_is_the_song_with_room_around_it_and_never_small() {
        // Two semitones each side; C#2 and D#6 at the ends become C2 and E6.
        assert_eq!(range([39, 60, 85].into_iter()), (36, 88));
        // One note: 25 semitones round it, then white ends.
        let (low, high) = range([60].into_iter());
        assert!(high - low + 1 >= 25 && low <= 58 && high >= 62);
        assert!(!is_black(low) && !is_black(high));
        assert_eq!(range(std::iter::empty()), (48, 72));
        // At the ends of MIDI.
        for p in [0, 1, 126, 127, 200] {
            let (low, high) = range([p].into_iter());
            assert!(high <= 127 && high - low + 1 >= 25, "{p}: {low} {high}");
        }
        assert_eq!(range([0, 127].into_iter()), (0, 127));
    }

    #[test]
    fn a_note_stands_in_its_lane_at_its_time() {
        let lanes = Rect::new(312.0, 290.0, 1608.0, 770.0);
        let range = (48, 72);
        let bar = note_rect(lanes, range, &note(60, 3.0, 1.0), 1.0, 400.0).unwrap();
        let (top, row) = upright_row(lanes, 48, 72, 60);
        assert!((bar.x - (312.0 + 800.0 + 1.0)).abs() < 1e-3);
        assert!((bar.w - 398.0).abs() < 1e-3);
        assert!((bar.h - row * 1.2).abs() < 1e-3);
        assert!((bar.y + bar.h / 2.0 - (top + row / 2.0)).abs() < 1e-3);
        // Past, far ahead and outside the range.
        for (n, now) in [
            (note(60, 0.0, 1.0), 2.0),
            (note(60, 100.0, 1.0), 0.0),
            (note(47, 1.0, 1.0), 0.0),
            (note(73, 1.0, 1.0), 0.0),
        ] {
            assert_eq!(note_rect(lanes, range, &n, now, 400.0), None);
        }
    }
}
