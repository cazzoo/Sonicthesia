//! The piano roll: a time grid with a keyboard, the notes of a take, and mouse editing.
//!
//! The mapping from pointer to note, edge or empty space ([`hit_test`]) and the playback
//! schedule ([`Playback`]) are pure; the rest draws and reads the mouse.

use std::collections::BTreeSet;
use std::time::Instant;

use course_model::smf::{Hand, LessonNote};
use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, ThemeKind, radius};

use crate::create::doc::{Command, EditDoc, Editor, Grid};
use crate::gfx::prelude::*;
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_corners, draw_rounded_rectangle_lines,
    draw_styled, pop_clip, push_clip, text_width,
};
use crate::scene::courses::ui::hit;
use crate::ui::kit::button::with_alpha;
use crate::ui::kit::display::{ChipTone, tone_color, tone_fill};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind, with_theme};

/// Width of the keyboard strip left of the grid.
pub const KEY_W: f32 = 64.0;
/// Height of the ruler above the grid.
pub const RULER_H: f32 = 36.0;
/// The grab zone at a note's right end, in pixels.
pub const EDGE_PX: f32 = 8.0;
const MIN_PX_PER_BEAT: f32 = 16.0;
const MAX_PX_PER_BEAT: f32 = 480.0;
const LOW_PITCH: i32 = 21;
const HIGH_PITCH: i32 = 108;
/// The theme the roll is drawn in: a dark stage in every theme, and High contrast when the app
/// is in High contrast. The page around it follows the app theme.
pub fn roll_theme(app: ThemeKind) -> ThemeKind {
    if app == ThemeKind::HighContrast {
        ThemeKind::HighContrast
    } else {
        ThemeKind::Dark
    }
}

/// The note palette entry of a hand: amber for the right hand, blue for the left.
pub fn hand_color(hand: Hand) -> neothesia_core::design::studio::Rgba {
    match hand {
        Hand::Right => NOTE_PALETTE[0],
        Hand::Left => NOTE_PALETTE[1],
    }
}

/// The channel notes sound on: right hand 0, left hand 1 (the normal piano channels).
pub fn channel_of(hand: Hand) -> u8 {
    match hand {
        Hand::Right => 0,
        Hand::Left => 1,
    }
}

/// Where the roll is on screen and what part of the song it shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// The grid area (below the ruler, right of the keyboard).
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub px_per_beat: f32,
    pub scroll_beats: f32,
    /// The pitch at the top edge of the grid.
    pub top_pitch: f32,
    pub row_h: f32,
}

impl View {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self {
            x,
            y,
            w,
            h,
            px_per_beat: 80.0,
            scroll_beats: 0.0,
            top_pitch: 84.0,
            row_h: 16.0,
        }
    }

    pub fn beat_to_x(&self, beat: f32) -> f32 {
        self.x + (beat - self.scroll_beats) * self.px_per_beat
    }

    pub fn x_to_beat(&self, x: f32) -> f32 {
        (x - self.x) / self.px_per_beat + self.scroll_beats
    }

    /// Top edge of a pitch's row.
    pub fn pitch_to_y(&self, pitch: i32) -> f32 {
        self.y + (self.top_pitch - pitch as f32 - 1.0) * self.row_h
    }

    pub fn y_to_pitch(&self, y: f32) -> i32 {
        (self.top_pitch - (y - self.y) / self.row_h).ceil() as i32 - 1
    }

    pub fn visible_rows(&self) -> f32 {
        self.h / self.row_h
    }

    /// Screen rectangle `(x, y, w, h)` of a note.
    pub fn note_rect(&self, n: &LessonNote) -> (f32, f32, f32, f32) {
        let x = self.beat_to_x(n.start_beats);
        let w = (n.len_beats * self.px_per_beat).max(3.0);
        (x, self.pitch_to_y(n.pitch as i32), w, self.row_h)
    }

    /// Scale the time axis around the beat under `anchor_x`.
    pub fn zoom(&mut self, factor: f32, anchor_x: f32) {
        let at = self.x_to_beat(anchor_x);
        self.px_per_beat = (self.px_per_beat * factor).clamp(MIN_PX_PER_BEAT, MAX_PX_PER_BEAT);
        self.scroll_beats = (at - (anchor_x - self.x) / self.px_per_beat).max(0.0);
    }

    pub fn scroll_time(&mut self, d_beats: f32) {
        self.scroll_beats = (self.scroll_beats + d_beats).max(0.0);
    }

    pub fn scroll_pitch(&mut self, d_rows: f32) {
        let lo = LOW_PITCH as f32 + self.visible_rows();
        self.top_pitch =
            (self.top_pitch + d_rows).clamp(lo.min(HIGH_PITCH as f32), HIGH_PITCH as f32 + 1.0);
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        hit(x, y, self.x, self.y, self.w, self.h)
    }
}

/// What a pointer position is over.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hit {
    /// The body of a note.
    Note(usize),
    /// The right end of a note, where it can be stretched.
    Edge(usize),
    Empty,
}

/// The note (topmost first) under the pointer. A note's right end is its stretch edge.
pub fn hit_test(notes: &[LessonNote], view: &View, x: f32, y: f32) -> Hit {
    for (i, n) in notes.iter().enumerate().rev() {
        let (nx, ny, nw, nh) = view.note_rect(n);
        if y < ny || y > ny + nh || x < nx || x > nx + nw {
            continue;
        }
        let zone = EDGE_PX.min(nw / 2.0);
        return if x >= nx + nw - zone {
            Hit::Edge(i)
        } else {
            Hit::Note(i)
        };
    }
    Hit::Empty
}

/// Notes whose rectangle meets the box `(x0, y0)` to `(x1, y1)`.
pub fn notes_in_box(
    notes: &[LessonNote],
    view: &View,
    a: (f32, f32),
    b: (f32, f32),
) -> BTreeSet<usize> {
    let (lx, hx) = (a.0.min(b.0), a.0.max(b.0));
    let (ly, hy) = (a.1.min(b.1), a.1.max(b.1));
    notes
        .iter()
        .enumerate()
        .filter(|(_, n)| {
            let (x, y, w, h) = view.note_rect(n);
            x <= hx && x + w >= lx && y <= hy && y + h >= ly
        })
        .map(|(i, _)| i)
        .collect()
}

fn snap(value: f32, grid: f32) -> f32 {
    (value / grid).round() * grid
}

/// Notes to sound, in time order, from a cursor position.
pub struct Playback {
    /// `(beat, on, hand, pitch, velocity)`
    events: Vec<(f32, bool, Hand, u8, u8)>,
    next: usize,
    started: Instant,
    from_beat: f32,
    bpm: f32,
    end_beat: f32,
    sounding: Vec<(Hand, u8)>,
}

impl Playback {
    pub fn new(doc: &EditDoc, from_beat: f32, now: Instant) -> Self {
        let end = doc.end_marker.unwrap_or(f32::INFINITY);
        let mut events = Vec::new();
        let mut last = from_beat;
        for n in doc
            .notes
            .iter()
            .filter(|n| n.start_beats >= from_beat && n.start_beats < end)
        {
            let stop = (n.start_beats + n.len_beats).min(end);
            events.push((n.start_beats, true, n.hand, n.pitch, n.velocity));
            events.push((stop, false, n.hand, n.pitch, 0));
            last = last.max(stop);
        }
        events.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        Self {
            events,
            next: 0,
            started: now,
            from_beat,
            bpm: doc.bpm,
            end_beat: last,
            sounding: Vec::new(),
        }
    }

    pub fn beat_at(&self, now: Instant) -> f32 {
        self.from_beat + now.saturating_duration_since(self.started).as_secs_f32() * self.bpm / 60.0
    }

    /// Events due by `now`: `(on, hand, pitch, velocity)`.
    pub fn due(&mut self, now: Instant) -> Vec<(bool, Hand, u8, u8)> {
        let beat = self.beat_at(now);
        let mut out = Vec::new();
        while let Some(&(b, on, hand, pitch, vel)) = self.events.get(self.next) {
            if b > beat {
                break;
            }
            self.next += 1;
            if on {
                self.sounding.push((hand, pitch));
            } else if let Some(i) = self.sounding.iter().position(|s| *s == (hand, pitch)) {
                self.sounding.remove(i);
            }
            out.push((on, hand, pitch, vel));
        }
        out
    }

    pub fn finished(&self, now: Instant) -> bool {
        self.next >= self.events.len() && self.beat_at(now) >= self.end_beat
    }

    /// Notes still sounding, to release when playback stops.
    pub fn release_all(&mut self) -> Vec<(Hand, u8)> {
        std::mem::take(&mut self.sounding)
    }
}

/// Pixels the pointer must travel before a press on a note becomes a move or stretch.
pub const DRAG_THRESHOLD: f32 = 4.0;

/// Tells a click (select only) from a drag (move or stretch).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DragGate {
    origin: (f32, f32),
    started: bool,
}

impl DragGate {
    pub fn new(origin: (f32, f32)) -> Self {
        Self {
            origin,
            started: false,
        }
    }

    /// Feed the pointer; true once it has gone past the threshold (and for the rest of the drag).
    pub fn update(&mut self, mx: f32, my: f32) -> bool {
        if (mx - self.origin.0).abs() > DRAG_THRESHOLD
            || (my - self.origin.1).abs() > DRAG_THRESHOLD
        {
            self.started = true;
        }
        self.started
    }
}

/// Which marker handle is under `mx` (`Some(false)` start, `Some(true)` end). An unset end
/// marker sits at the end of the last note, so it can be grabbed there to set it.
pub fn marker_grab(
    start: f32,
    end: Option<f32>,
    last_note_end: f32,
    x_of: impl Fn(f32) -> f32,
    mx: f32,
) -> Option<bool> {
    let near = |beat: f32| (x_of(beat) - mx).abs() <= 8.0;
    if near(start) {
        Some(false)
    } else if near(end.unwrap_or(last_note_end)) {
        Some(true)
    } else {
        None
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Drag {
    None,
    Notes {
        stretch: bool,
        anchor: usize,
        ids: Vec<usize>,
        press: (f32, f32),
        gate: DragGate,
        d_beats: f32,
        d_pitch: i32,
        d_len: f32,
    },
    Box {
        from: (f32, f32),
        add: bool,
    },
    Marker {
        end: bool,
        beats: f32,
    },
}

/// The roll's own state: view, selection drag, snap, cursor.
pub struct PianoRoll {
    pub view: View,
    pub snap: bool,
    pub grid: Grid,
    /// Where playback starts; moves while playing.
    pub cursor: f32,
    drag: Drag,
    was_down: bool,
    last_empty_press: Option<(f64, f32, f32)>,
    /// The pointer as of the last `interact`, for the selection box.
    mouse: (f32, f32),
    /// The pitch to centre on once the roll knows its real height.
    centre: Option<f32>,
    /// A pointer position that replaces the real one (snapshots of a box in progress).
    #[cfg(test)]
    pinned_mouse: Option<(f32, f32)>,
}

/// Mouse and modifiers for one frame.
#[derive(Clone, Copy)]
pub struct RollInput {
    pub mx: f32,
    pub my: f32,
    pub pressed: bool,
    pub down: bool,
    pub wheel: f32,
    pub shift: bool,
    pub command: bool,
    /// False while something is drawn over the roll.
    pub active: bool,
}

impl PianoRoll {
    pub fn new(default_grid: Grid) -> Self {
        Self {
            view: View::new(KEY_W, RULER_H, 800.0, 600.0),
            snap: true,
            grid: default_grid,
            cursor: 0.0,
            drag: Drag::None,
            was_down: false,
            last_empty_press: None,
            mouse: (0.0, 0.0),
            centre: None,
            #[cfg(test)]
            pinned_mouse: None,
        }
    }

    /// Place the roll in its card: the keyboard and ruler take their strips, the grid the rest.
    /// Zoom and scroll stay; the pitch scroll is kept in range for the new height.
    pub fn set_rect(&mut self, card: Rect) {
        let v = &mut self.view;
        v.x = card.x + KEY_W;
        v.y = card.y + RULER_H;
        v.w = (card.w - KEY_W).max(0.0);
        v.h = (card.h - RULER_H).max(0.0);
        if let Some(mid) = self.centre.take() {
            v.top_pitch = mid + v.visible_rows() / 2.0;
        }
        v.scroll_pitch(0.0);
    }

    /// A selection box in progress from `from` to the pointer at `to` (snapshots).
    #[cfg(test)]
    pub fn show_box(&mut self, from: (f32, f32), to: (f32, f32)) {
        self.drag = Drag::Box { from, add: false };
        self.mouse = to;
        self.pinned_mouse = Some(to);
    }

    /// The card the roll fills: the keyboard and ruler included.
    pub fn card(&self) -> Rect {
        let v = &self.view;
        Rect::new(v.x - KEY_W, v.y - RULER_H, v.w + KEY_W, v.h + RULER_H)
    }

    /// Show the notes: scroll to the start and centre on their pitches.
    pub fn frame_notes(&mut self, doc: &EditDoc) {
        self.view.scroll_beats = 0.0;
        self.cursor = doc.start_marker;
        self.centre = pitch_centre(&doc.notes);
        if let Some(mid) = self.centre {
            self.view.top_pitch = mid + self.view.visible_rows() / 2.0;
            self.view.scroll_pitch(0.0);
        }
    }

    /// Abandon a drag in progress (after undo or redo changed the notes under it).
    pub fn cancel_drag(&mut self) {
        self.drag = Drag::None;
    }

    /// Where the selection would move to, for drawing the drag preview.
    fn preview(&self, i: usize, n: &LessonNote) -> LessonNote {
        let mut n = n.clone();
        if let Drag::Notes {
            stretch,
            ids,
            d_beats,
            d_pitch,
            d_len,
            ..
        } = &self.drag
            && ids.contains(&i)
        {
            if *stretch {
                n.len_beats = (n.len_beats + d_len).max(crate::create::doc::MIN_LEN);
            } else {
                n.start_beats = (n.start_beats + d_beats).max(0.0);
                n.pitch = (n.pitch as i32 + d_pitch).clamp(LOW_PITCH, HIGH_PITCH) as u8;
            }
        }
        n
    }

    fn snapped(&self, beats: f32) -> f32 {
        if self.snap {
            snap(beats, self.grid.beats())
        } else {
            beats
        }
    }

    /// Read the mouse and edit. Returns true when the document changed.
    pub fn interact(&mut self, editor: &mut Editor, input: RollInput) -> bool {
        #[cfg(test)]
        let input = self
            .pinned_mouse
            .map_or(input, |(mx, my)| RollInput { mx, my, ..input });
        let released = self.was_down && !input.down;
        self.was_down = input.down;
        self.mouse = (input.mx, input.my);
        let mut changed = false;
        let v = self.view;
        let in_grid = input.active && v.contains(input.mx, input.my);
        let in_ruler = input.active && hit(input.mx, input.my, v.x, v.y - RULER_H, v.w, RULER_H);

        if (in_grid || in_ruler) && input.wheel != 0.0 {
            if input.command {
                self.view.zoom(1.0 + input.wheel * 0.15, input.mx);
            } else if input.shift {
                self.view
                    .scroll_time(-input.wheel * 40.0 / self.view.px_per_beat);
            } else {
                self.view.scroll_pitch(input.wheel * 3.0);
            }
        }
        let v = self.view;

        if input.pressed && in_ruler {
            let doc = &editor.doc;
            let last = doc_end(doc);
            if let Some(end) = marker_grab(
                doc.start_marker,
                doc.end_marker,
                last,
                |b| v.beat_to_x(b),
                input.mx,
            ) {
                let beats = if end {
                    doc.end_marker.unwrap_or(last)
                } else {
                    doc.start_marker
                };
                self.drag = Drag::Marker { end, beats };
            } else {
                self.cursor = self.snapped(v.x_to_beat(input.mx)).max(0.0);
            }
        } else if input.pressed && in_grid {
            changed |= self.press(editor, input);
        }

        match &mut self.drag {
            Drag::Notes {
                stretch,
                anchor,
                ids,
                press,
                gate,
                d_beats,
                d_pitch,
                d_len,
            } => {
                let Some(a) = editor.doc.notes.get(*anchor).cloned() else {
                    self.drag = Drag::None;
                    return changed;
                };
                // A click only selects: nothing moves until the pointer has really dragged.
                if !gate.update(input.mx, input.my) {
                    if released {
                        self.drag = Drag::None;
                    }
                    return changed;
                }
                let raw = (input.mx - press.0) / v.px_per_beat;
                if *stretch {
                    let end = a.start_beats + a.len_beats;
                    let target = if self.snap {
                        snap(end + raw, self.grid.beats())
                    } else {
                        end + raw
                    };
                    *d_len = (target - end).max(crate::create::doc::MIN_LEN - a.len_beats);
                } else {
                    let target = if self.snap {
                        snap(a.start_beats + raw, self.grid.beats())
                    } else {
                        a.start_beats + raw
                    };
                    let earliest = ids
                        .iter()
                        .filter_map(|i| editor.doc.notes.get(*i))
                        .map(|n| n.start_beats)
                        .fold(f32::INFINITY, f32::min);
                    *d_beats = (target - a.start_beats).max(-earliest);
                    *d_pitch = v.y_to_pitch(input.my) - v.y_to_pitch(press.1);
                }
            }
            Drag::Marker { beats, .. } => {
                *beats = (if self.snap {
                    snap(v.x_to_beat(input.mx), self.grid.beats())
                } else {
                    v.x_to_beat(input.mx)
                })
                .max(0.0);
            }
            _ => {}
        }

        if released {
            changed |= self.release(editor, input);
        }
        changed
    }

    fn press(&mut self, editor: &mut Editor, input: RollInput) -> bool {
        let v = self.view;
        let found = hit_test(&editor.doc.notes, &v, input.mx, input.my);
        match found {
            Hit::Note(i) | Hit::Edge(i) => {
                self.last_empty_press = None;
                if input.command {
                    let sel = &mut editor.doc.selection;
                    if !sel.remove(&i) {
                        sel.insert(i);
                    }
                    return false;
                }
                if !editor.doc.selection.contains(&i) {
                    editor.doc.selection = BTreeSet::from([i]);
                }
                let stretch = matches!(found, Hit::Edge(_));
                let ids: Vec<usize> = editor.doc.selection.iter().copied().collect();
                self.drag = Drag::Notes {
                    stretch,
                    anchor: i,
                    ids,
                    press: (input.mx, input.my),
                    gate: DragGate::new((input.mx, input.my)),
                    d_beats: 0.0,
                    d_pitch: 0,
                    d_len: 0.0,
                };
                false
            }
            Hit::Empty => {
                let now = get_time();
                let double = self.last_empty_press.is_some_and(|(t, x, y)| {
                    now - t < 0.35 && (x - input.mx).abs() < 6.0 && (y - input.my).abs() < 6.0
                });
                if double {
                    self.last_empty_press = None;
                    let pitch = v.y_to_pitch(input.my).clamp(LOW_PITCH, HIGH_PITCH) as u8;
                    let start = self.snapped(v.x_to_beat(input.mx)).max(0.0);
                    editor.apply(Command::Add(LessonNote {
                        hand: if pitch < 60 { Hand::Left } else { Hand::Right },
                        pitch,
                        start_beats: start,
                        len_beats: self.grid.beats(),
                        velocity: 90,
                    }));
                    return true;
                }
                self.last_empty_press = Some((now, input.mx, input.my));
                self.drag = Drag::Box {
                    from: (input.mx, input.my),
                    add: input.command,
                };
                false
            }
        }
    }

    fn release(&mut self, editor: &mut Editor, input: RollInput) -> bool {
        let drag = std::mem::replace(&mut self.drag, Drag::None);
        match drag {
            Drag::None => false,
            Drag::Notes {
                stretch,
                ids,
                d_beats,
                d_pitch,
                d_len,
                ..
            } => {
                if stretch && d_len != 0.0 {
                    editor.apply(Command::Stretch { ids, d_len });
                    true
                } else if !stretch && (d_beats != 0.0 || d_pitch != 0) {
                    editor.apply(Command::Move {
                        ids,
                        d_beats,
                        d_pitch,
                    });
                    true
                } else {
                    false
                }
            }
            Drag::Box { from, add } => {
                let moved = (from.0 - input.mx).abs() > 4.0 || (from.1 - input.my).abs() > 4.0;
                if moved {
                    let hits =
                        notes_in_box(&editor.doc.notes, &self.view, from, (input.mx, input.my));
                    if add {
                        editor.doc.selection.extend(hits);
                    } else {
                        editor.doc.selection = hits;
                    }
                } else if !add {
                    editor.doc.selection.clear();
                }
                false
            }
            Drag::Marker { end, beats } => {
                let (mut s, mut e) = (editor.doc.start_marker, editor.doc.end_marker);
                if end {
                    e = Some(beats.max(s));
                } else {
                    s = beats;
                    if e.is_some_and(|e| e < s) {
                        e = Some(s);
                    }
                }
                if (s, e) != (editor.doc.start_marker, editor.doc.end_marker) {
                    editor.apply(Command::SetMarkers(s, e));
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Draw the roll on its dark stage: keyboard, ruler, grid, notes, markers and playhead.
    pub fn draw(&self, doc: &EditDoc, now_beat: Option<f32>) {
        with_theme(roll_theme(theme_kind()), || self.draw_stage(doc, now_beat));
    }

    fn draw_stage(&self, doc: &EditDoc, now_beat: Option<f32>) {
        let v = self.view;
        let pal = theme();
        let card = self.card();
        let r = radius::CARD;
        draw_rounded_rectangle(card.x, card.y, card.w, card.h, r, c(pal.surface));
        draw_rounded_rectangle_corners(
            card.x,
            card.y,
            card.w,
            RULER_H,
            [r, r, 0.0, 0.0],
            c(pal.sidebar),
        );
        draw_rounded_rectangle_corners(v.x, v.y, v.w, v.h, [0.0, 0.0, r, 0.0], c(pal.bg));
        draw_rounded_rectangle_corners(
            card.x,
            v.y,
            KEY_W - 2.0,
            v.h,
            [0.0, 0.0, 0.0, r],
            c(pal.text),
        );

        push_clip(card.x, v.y, KEY_W + v.w, v.h);
        self.draw_rows();
        self.draw_beat_lines(doc);
        push_clip(v.x, v.y, v.w, v.h);
        self.draw_dim(doc);
        self.draw_notes(doc);
        self.draw_box();
        self.draw_marker_lines(doc);
        pop_clip();
        pop_clip();

        push_clip(v.x, card.y, v.w, RULER_H);
        self.draw_ruler(doc);
        pop_clip();

        // The playhead, over ruler and grid.
        let cx = v.beat_to_x(now_beat.unwrap_or(self.cursor));
        if cx >= v.x && cx <= v.x + v.w {
            let text = c(pal.text);
            draw_line(cx, card.y + 10.0, cx, v.y + v.h, 2.0, text);
            draw_rounded_rectangle(cx - 7.0, card.y + 3.0, 14.0, 10.0, 4.0, text);
        }
    }

    /// The keyboard strip and the row shading.
    fn draw_rows(&self) {
        let v = self.view;
        let pal = theme();
        let rows = v.visible_rows().ceil() as i32 + 1;
        let top = v.top_pitch.floor() as i32;
        let key_x = v.x - KEY_W;
        for k in 0..rows {
            let pitch = top - k;
            if !(LOW_PITCH..=HIGH_PITCH).contains(&pitch) {
                continue;
            }
            let y = v.pitch_to_y(pitch);
            let degree = pitch.rem_euclid(12);
            if matches!(degree, 1 | 3 | 6 | 8 | 10) {
                draw_rectangle(v.x, y, v.w, v.row_h, c(pal.surface));
                draw_rounded_rectangle(
                    key_x,
                    y + 1.0,
                    (KEY_W - 2.0) * 0.62,
                    v.row_h - 2.0,
                    3.0,
                    c(pal.bg),
                );
            }
            // The gap between two white keys.
            if matches!(degree, 0 | 5) {
                draw_line(
                    key_x,
                    y + v.row_h,
                    v.x - 2.0,
                    y + v.row_h,
                    1.0,
                    with_alpha(c(pal.bg), 0.3),
                );
            }
            if degree == 0 {
                draw_line(v.x, y + v.row_h, v.x + v.w, y + v.row_h, 1.0, c(pal.track));
                let label = format!("C{}", pitch / 12 - 1);
                let x = v.x - 2.0 - 8.0 - text_width(&label, TextStyle::Caption);
                draw_styled(
                    &label,
                    x,
                    y + (v.row_h - TextStyle::Caption.spec().line_height) / 2.0,
                    TextStyle::Caption,
                    c(pal.bg),
                );
            }
        }
    }

    /// Beat, bar and sub-beat lines in the grid.
    fn draw_beat_lines(&self, doc: &EditDoc) {
        let v = self.view;
        let pal = theme();
        let per_bar = doc.metre.beats_per_bar();
        let first = v.scroll_beats.floor() as i32;
        let last = (v.scroll_beats + v.w / v.px_per_beat).ceil() as i32;
        let sub = self.grid.beats();
        let show_sub = sub * v.px_per_beat >= 12.0;
        for b in first..=last {
            let beat = b as f32;
            let x = v.beat_to_x(beat);
            let is_bar = is_bar_line(beat, per_bar);
            if x >= v.x && x <= v.x + v.w {
                let color = if is_bar { c(pal.border) } else { c(pal.track) };
                draw_line(x, v.y, x, v.y + v.h, if is_bar { 2.0 } else { 1.0 }, color);
            }
            if show_sub {
                let mut s = sub;
                while s < 1.0 - 1e-3 {
                    let sx = v.beat_to_x(beat + s);
                    if sx >= v.x && sx <= v.x + v.w {
                        draw_line(sx, v.y, sx, v.y + v.h, 1.0, with_alpha(c(pal.track), 0.5));
                    }
                    s += sub;
                }
            }
        }
    }

    /// Outside the markers is dimmed.
    fn draw_dim(&self, doc: &EditDoc) {
        let v = self.view;
        let dim = with_alpha(c(theme().scrim), 0.55);
        let start_x = v.beat_to_x(doc.start_marker);
        if start_x > v.x {
            draw_rectangle(v.x, v.y, (start_x - v.x).min(v.w), v.h, dim);
        }
        if let Some(end) = doc.end_marker {
            let ex = v.beat_to_x(end).max(v.x);
            if ex < v.x + v.w {
                draw_rectangle(ex, v.y, v.x + v.w - ex, v.h, dim);
            }
        }
    }

    /// Notes (selected ones follow a drag): amber for the right hand, blue for the left, the
    /// velocity as opacity, a `text` outline when selected.
    fn draw_notes(&self, doc: &EditDoc) {
        let v = self.view;
        let pal = theme();
        for (i, n) in doc.notes.iter().enumerate() {
            let shown = self.preview(i, n);
            let (x, y, w, h) = v.note_rect(&shown);
            if x + w < v.x || x > v.x + v.w || y + h < v.y || y > v.y + v.h {
                continue;
            }
            let (nw, nh) = (w.max(1.0), (h - 2.0).max(1.0));
            let rad = 3.0_f32.min(nw / 2.0);
            let alpha = 0.55 + 0.45 * (shown.velocity as f32 / 127.0);
            draw_rounded_rectangle(
                x,
                y + 1.0,
                nw,
                nh,
                rad,
                with_alpha(c(hand_color(shown.hand)), alpha),
            );
            if doc.selection.contains(&i) {
                draw_rounded_rectangle_lines(x, y + 1.0, nw, nh, rad, 2.0, c(pal.text));
            }
            // The grip at the right end, where the note stretches.
            if nw > 8.0 {
                draw_rectangle(
                    x + nw - 3.0,
                    y + 2.0,
                    2.0,
                    (nh - 2.0).max(1.0),
                    with_alpha(c(pal.bg), 0.45),
                );
            }
        }
    }

    /// The selection rectangle: a faint fill and a dashed `text` stroke.
    fn draw_box(&self) {
        let Drag::Box { from, .. } = &self.drag else {
            return;
        };
        let (mx, my) = self.mouse;
        let (x, y, w, h) = (
            from.0.min(mx),
            from.1.min(my),
            (from.0 - mx).abs(),
            (from.1 - my).abs(),
        );
        let text = c(theme().text);
        draw_rectangle(x, y, w, h, with_alpha(text, 0.08));
        dashed_rect(x, y, w, h, text);
    }

    /// The marker lines through the grid.
    fn draw_marker_lines(&self, doc: &EditDoc) {
        let v = self.view;
        let pal = theme();
        let (start, end) = self.marker_beats(doc);
        for (beat, color) in [(start, c(pal.success)), (end, c(pal.danger))] {
            let x = v.beat_to_x(beat);
            if x >= v.x - 1.0 && x <= v.x + v.w + 1.0 {
                draw_line(x, v.y, x, v.y + v.h, 2.0, color);
            }
        }
    }

    /// The start and end beats as drawn, following a marker drag.
    fn marker_beats(&self, doc: &EditDoc) -> (f32, f32) {
        let (start, end) = match &self.drag {
            Drag::Marker { end: false, beats } => (*beats, doc.end_marker),
            Drag::Marker { end: true, beats } => (doc.start_marker, Some(*beats)),
            _ => (doc.start_marker, doc.end_marker),
        };
        (start, end.unwrap_or_else(|| doc_end(doc)))
    }

    /// Bar numbers, and the start and end flags with their chips.
    fn draw_ruler(&self, doc: &EditDoc) {
        let v = self.view;
        let pal = theme();
        let top = v.y - RULER_H;
        let line = TextStyle::Caption.spec().line_height;
        let per_bar = doc.metre.beats_per_bar();
        let first = v.scroll_beats.floor() as i32;
        let last = (v.scroll_beats + v.w / v.px_per_beat).ceil() as i32;
        for b in first..=last {
            let beat = b as f32;
            if !is_bar_line(beat, per_bar) {
                continue;
            }
            let x = v.beat_to_x(beat);
            if x >= v.x && x <= v.x + v.w {
                let bar = (beat / per_bar).round() as i32 + 1;
                draw_styled(
                    &bar.to_string(),
                    x + 6.0,
                    top + (RULER_H - line) / 2.0,
                    TextStyle::Caption,
                    c(pal.text_muted),
                );
            }
        }
        let (start, end) = self.marker_beats(doc);
        self.draw_flag(start, "Start", ChipTone::Success, true);
        self.draw_flag(end, "End", ChipTone::Danger, false);
    }

    /// A marker's flag in the ruler, with its chip after it (start) or before it (end).
    fn draw_flag(&self, beat: f32, label: &str, tone: ChipTone, start: bool) {
        let v = self.view;
        let x = v.beat_to_x(beat);
        if x < v.x - 1.0 || x > v.x + v.w + 1.0 {
            return;
        }
        let color = tone_color(tone);
        let mid = v.y - RULER_H / 2.0;
        let dir = if start { 1.0 } else { -1.0 };
        draw_triangle(
            Vec2::new(x, mid - 7.0),
            Vec2::new(x, mid + 7.0),
            Vec2::new(x + dir * 10.0, mid),
            color,
        );
        let chip_h = 24.0;
        let w = text_width(label, TextStyle::Caption) + 16.0;
        let cx = if start { x + 14.0 } else { x - 14.0 - w };
        draw_rounded_rectangle(
            cx,
            mid - chip_h / 2.0,
            w,
            chip_h,
            radius::CHIP,
            tone_fill(tone),
        );
        draw_styled(
            label,
            cx + 8.0,
            mid - TextStyle::Caption.spec().line_height / 2.0,
            TextStyle::Caption,
            color,
        );
    }
}

/// Whether `beat` starts a bar.
fn is_bar_line(beat: f32, per_bar: f32) -> bool {
    let f = (beat / per_bar).fract().abs();
    f < 1e-4 || f > 0.9999
}

/// A rectangle outline in short dashes.
fn dashed_rect(x: f32, y: f32, w: f32, h: f32, color: Color) {
    dashed_line((x, y), (x + w, y), color);
    dashed_line((x, y + h), (x + w, y + h), color);
    dashed_line((x, y), (x, y + h), color);
    dashed_line((x + w, y), (x + w, y + h), color);
}

fn dashed_line(a: (f32, f32), b: (f32, f32), color: Color) {
    const DASH: f32 = 6.0;
    const GAP: f32 = 4.0;
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let len = dx.hypot(dy);
    if len <= 0.0 {
        return;
    }
    let (ux, uy) = (dx / len, dy / len);
    let mut at = 0.0;
    while at < len {
        let end = (at + DASH).min(len);
        draw_line(
            a.0 + ux * at,
            a.1 + uy * at,
            a.0 + ux * end,
            a.1 + uy * end,
            1.5,
            color,
        );
        at += DASH + GAP;
    }
}

/// Beat where the last note ends (the end handle when no end marker is set).
fn doc_end(doc: &EditDoc) -> f32 {
    doc.notes
        .iter()
        .map(|n| n.start_beats + n.len_beats)
        .fold(0.0, f32::max)
}

fn pitch_centre(notes: &[LessonNote]) -> Option<f32> {
    let lo = notes.iter().map(|n| n.pitch).min()?;
    let hi = notes.iter().map(|n| n.pitch).max()?;
    Some((lo as f32 + hi as f32) / 2.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn note(pitch: u8, start: f32, len: f32) -> LessonNote {
        LessonNote {
            hand: if pitch < 60 { Hand::Left } else { Hand::Right },
            pitch,
            start_beats: start,
            len_beats: len,
            velocity: 90,
        }
    }

    #[test]
    fn piano_roll_hit_test() {
        let mut view = View::new(100.0, 200.0, 800.0, 400.0);
        view.px_per_beat = 100.0;
        view.top_pitch = 80.0;
        let notes = [note(64, 2.0, 1.0), note(60, 0.0, 0.5)];
        // Pitch 64 sits 16 rows below the top (80 - 64 - 1 = 15 rows from the edge).
        let y = view.pitch_to_y(64) + 5.0;
        assert_eq!(view.y_to_pitch(y), 64);
        // Body, edge and empty space.
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(2.5), y),
            Hit::Note(0)
        );
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(3.0) - 3.0, y),
            Hit::Edge(0)
        );
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(3.0) + 30.0, y),
            Hit::Empty
        );
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(2.5), view.pitch_to_y(70)),
            Hit::Empty
        );
        // The same pointer, zoomed out: the note is narrower and the edge zone keeps its width.
        view.px_per_beat = 20.0;
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(3.0) - 6.0, y),
            Hit::Edge(0)
        );
        assert_eq!(
            hit_test(&notes, &view, view.beat_to_x(2.0) + 2.0, y),
            Hit::Note(0)
        );
        // A very short note is still grabbable by its body (left half).
        let tiny = [note(64, 2.0, 0.05)];
        assert!(matches!(
            hit_test(&tiny, &view, view.beat_to_x(2.0) + 0.1, y),
            Hit::Note(0)
        ));
        // Box select finds notes it touches.
        let sel = notes_in_box(
            &notes,
            &view,
            (view.beat_to_x(1.0), y - 20.0),
            (view.beat_to_x(2.5), y + 20.0),
        );
        assert_eq!(sel, BTreeSet::from([0]));
    }

    #[test]
    fn a_click_does_not_drag_but_a_real_drag_does() {
        let mut gate = DragGate::new((100.0, 100.0));
        assert!(!gate.update(103.0, 102.0));
        assert!(!gate.update(104.0, 96.0), "exactly 4 px is still a click");
        assert!(gate.update(105.0, 100.0));
        assert!(gate.update(100.0, 100.0), "once started it stays a drag");
    }

    #[test]
    fn a_click_on_an_off_grid_note_changes_nothing() {
        let mut roll = PianoRoll::new(Grid::Eighth);
        let mut editor = Editor::new(EditDoc {
            notes: vec![note(64, 1.07, 1.0)],
            bpm: 120.0,
            ..EditDoc::default()
        });
        let v = roll.view;
        let x = v.beat_to_x(1.5);
        let y = v.pitch_to_y(64) + 3.0;
        let input = |down, pressed| RollInput {
            mx: x,
            my: y,
            pressed,
            down,
            wheel: 0.0,
            shift: false,
            command: false,
            active: true,
        };
        roll.interact(&mut editor, input(true, true));
        let changed = roll.interact(&mut editor, input(false, false));
        assert!(!changed && !editor.can_undo());
        assert_eq!(editor.doc.notes[0].start_beats, 1.07);
        assert!(editor.doc.selection.contains(&0));
    }

    #[test]
    fn the_unset_end_marker_can_be_grabbed_at_the_last_note() {
        let x_of = |b: f32| 100.0 + b * 50.0;
        // Nothing set: the end handle is drawn at beat 4 (x = 300).
        assert_eq!(marker_grab(0.0, None, 4.0, x_of, 302.0), Some(true));
        assert_eq!(marker_grab(0.0, None, 4.0, x_of, 102.0), Some(false));
        assert_eq!(marker_grab(0.0, None, 4.0, x_of, 200.0), None);
        // A set end marker wins over the last note.
        assert_eq!(marker_grab(0.0, Some(2.0), 4.0, x_of, 200.0), Some(true));
        assert_eq!(marker_grab(0.0, Some(2.0), 4.0, x_of, 300.0), None);
    }

    #[test]
    fn zoom_keeps_the_anchor_beat() {
        let mut view = View::new(100.0, 200.0, 800.0, 400.0);
        view.scroll_beats = 4.0;
        let before = view.x_to_beat(400.0);
        view.zoom(1.5, 400.0);
        assert!((view.x_to_beat(400.0) - before).abs() < 1e-3);
    }

    #[test]
    fn playback_schedules_from_the_cursor() {
        let doc = EditDoc {
            notes: vec![note(60, 0.0, 1.0), note(64, 2.0, 1.0), note(48, 2.0, 0.5)],
            bpm: 120.0,
            ..EditDoc::default()
        };
        let t0 = Instant::now();
        let mut p = Playback::new(&doc, 1.0, t0);
        // Beats are half a second at 120 BPM; the first note starts before the cursor.
        assert!(p.due(t0).is_empty());
        let got = p.due(t0 + Duration::from_millis(500));
        assert_eq!(got.len(), 2, "both notes at beat 2 start together: {got:?}");
        assert!(got.iter().all(|e| e.0));
        let got = p.due(t0 + Duration::from_millis(800));
        assert_eq!(got.len(), 1, "the short one ends first");
        assert!(!p.finished(t0 + Duration::from_millis(800)));
        let got = p.due(t0 + Duration::from_millis(1100));
        assert_eq!(got.len(), 1);
        assert!(p.finished(t0 + Duration::from_millis(1100)));
        assert!(p.release_all().is_empty());
    }
}
