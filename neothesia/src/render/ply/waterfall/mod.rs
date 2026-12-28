use crate::gfx::{
    self, Color, draw_note_name, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    note_name_width,
};
use crate::note_style::{NoteLook, NoteName, NoteStyle};
use crate::virtual_resolution::{vh, vw};
use midi_file::{Hand, MidiNote, MidiTrack};
use neothesia_core::config;
use neothesia_core::design::studio::TextStyle;
use neothesia_core::waterfall::{NoteList, TrackChannelConfig};
use piano_layout::KeyboardLayout;
use std::rc::Rc;
use std::time::Duration;

pub mod renderer_2d;

pub use renderer_2d::Waterfall2D;

/// Represents a note that should be rendered in the waterfall
#[derive(Clone, Debug)]
pub struct WaterfallNote {
    pub note: u8,
    pub start: f32,
    pub end: f32,
    pub velocity: u8,
    pub channel: u8,
    pub track_id: usize,
    pub track_color_id: usize,
}

impl From<&MidiNote> for WaterfallNote {
    fn from(n: &MidiNote) -> Self {
        Self {
            note: n.note,
            start: n.start.as_secs_f32(),
            end: n.end.as_secs_f32(),
            velocity: n.velocity,
            channel: n.channel,
            track_id: n.track_id,
            track_color_id: n.track_color_id,
        }
    }
}

/// Visual state of a note in the waterfall
#[derive(Clone, Debug)]
pub struct NoteVisual {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub color: (u8, u8, u8, u8),
    pub is_sharp: bool,
    pub progress: f32,
}

/// Configuration for waterfall rendering
#[derive(Clone, Debug)]
pub struct WaterfallConfig {
    pub animation_speed: f32,
    pub note_spacing: f32,
    pub colors: Vec<(u8, u8, u8)>,
}

impl Default for WaterfallConfig {
    fn default() -> Self {
        Self {
            animation_speed: 1.0,
            note_spacing: 2.0,
            colors: vec![(255, 80, 80), (80, 80, 255), (80, 255, 80), (255, 255, 80)],
        }
    }
}

/// Generic trait for waterfall rendering techniques
pub trait WaterfallRenderer {
    fn update(&mut self, time: f32, layout: &KeyboardLayout);
    fn render(&self);
    fn get_active_notes(&self) -> Vec<&WaterfallNote>;
    fn should_be_pressed(&self, note: u8) -> bool;
    fn get_pressed_keys(&self) -> Vec<u8>;
}

/// Main waterfall manager that coordinates rendering
pub struct Waterfall {
    notes: Vec<WaterfallNote>,
    config: WaterfallConfig,
    layout: KeyboardLayout,
    current_time: f32,
    renderer: Box<dyn WaterfallRenderer>,
}

impl Waterfall {
    pub fn new(notes: &[MidiNote], config: WaterfallConfig, layout: KeyboardLayout) -> Self {
        let waterfall_notes: Vec<WaterfallNote> = notes.iter().map(|n| n.into()).collect();
        let renderer = Box::new(Waterfall2D::new(&waterfall_notes, &config, &layout));

        Self {
            notes: waterfall_notes,
            config,
            layout,
            current_time: 0.0,
            renderer,
        }
    }

    pub fn update(&mut self, time: f32) {
        self.current_time = time;
        self.renderer.update(time, &self.layout);
    }

    pub fn render(&self) {
        self.renderer.render();
    }

    pub fn should_be_pressed(&self, note: u8) -> bool {
        self.renderer.should_be_pressed(note)
    }

    pub fn get_pressed_keys(&self) -> Vec<u8> {
        self.renderer.get_pressed_keys()
    }
}

/// Says whether a note is drawn dimmed.
pub type DimNote = Box<dyn Fn(&MidiNote) -> bool>;

/// Says which hand plays a note (`None`: the accompaniment).
pub type HandLookup = Box<dyn Fn(&MidiNote) -> Option<Hand>>;

/// Corner radius of a note bar.
const NOTE_RADIUS: f32 = 6.0;
/// Space left under a bar, so that repeated notes stay apart.
const NOTE_GAP: f32 = 3.0;
/// Border of a hollow bar.
const HOLLOW_BORDER: f32 = 4.0;
/// Opacity of the notes the player does not play.
const DIMMED_OPACITY: f32 = 0.35;
/// Space between a name and the bottom of its bar.
const LABEL_BOTTOM: f32 = 8.0;
/// Side padding of the tag under a name that is wider than its bar.
const TAG_PAD: f32 = 5.0;
const TAG_RADIUS: f32 = 6.0;

fn rgb(c: [u8; 3], alpha: u8) -> Color {
    Color::from_rgba(c[0], c[1], c[2], alpha)
}

/// One note bar with its faint glow. `w` and `h` are its visible size.
pub fn draw_note_bar(x: f32, y: f32, w: f32, h: f32, look: &NoteLook) {
    let radius = NOTE_RADIUS.min(w / 2.0).min(h / 2.0);
    let glow = rgb(look.fill, 40);
    if look.hollow {
        // The glow stays outside, so the inside of the bar keeps its faint fill.
        draw_rounded_rectangle_lines(x - 2.0, y - 2.0, w + 4.0, h + 4.0, radius + 2.0, 2.0, glow);
        draw_rounded_rectangle(x, y, w, h, radius, rgb(look.fill, 64));
        draw_rounded_rectangle_lines(x, y, w, h, radius, HOLLOW_BORDER, rgb(look.fill, 255));
    } else {
        draw_rounded_rectangle(x - 2.0, y - 2.0, w + 4.0, h + 4.0, radius + 2.0, glow);
        draw_rounded_rectangle(x, y, w, h, radius, rgb(look.fill, 255));
    }
}

/// Room left clear on each side of a name inside its bar.
const NAME_CLEAR: f32 = 2.0;

/// Whether a name needs its own tag: wider than the bar (black keys mostly), or the visible
/// bar is too short to hold it. A hollow bar holds a name only inside its border.
fn label_needs_tag(name_w: f32, bar_w: f32, bar_h: f32, hollow: bool) -> bool {
    let border = if hollow { HOLLOW_BORDER } else { 0.0 };
    name_w > bar_w - 2.0 * (border + NAME_CLEAR)
        || bar_h < LABEL_BOTTOM + TextStyle::Caption.spec().line_height
}

/// The name of the note whose bar is at `x, y, w, h`, just above the bar's bottom.
pub fn draw_note_label(name: &NoteName, x: f32, y: f32, w: f32, h: f32, look: &NoteLook) {
    let style = TextStyle::Caption;
    let line = style.spec().line_height;
    let name_w = note_name_width(name, style);
    let cx = x + w / 2.0;
    let top = y + h - LABEL_BOTTOM - line;
    let ink = if label_needs_tag(name_w, w, h, look.hollow) {
        draw_rounded_rectangle(
            cx - name_w / 2.0 - TAG_PAD,
            top - 1.0,
            name_w + 2.0 * TAG_PAD,
            line + 2.0,
            TAG_RADIUS,
            rgb(look.fill, 255),
        );
        rgb(look.ink, 255)
    } else if look.hollow {
        gfx::WHITE
    } else {
        rgb(look.ink, 255)
    };
    // The capitals sit in the middle of the line box.
    let baseline = top + line / 2.0 + style.spec().size * 0.36;
    draw_note_name(name, cx, baseline, style, ink);
}

pub struct PlyWaterfallRenderer {
    notes: NoteList,
    config: RenderConfig,
    layout: Option<KeyboardLayout>,
    current_time: f32,
    initialized: bool,
    /// With a song's hands: which notes are drawn dimmed, instead of the default
    /// channel-based dimming.
    dimmed: Option<DimNote>,
    /// Tracks the player hid on the song's page: not drawn (they still sound and still count).
    hidden_tracks: Vec<usize>,
    style: NoteStyle,
    /// Whether names are written on the notes.
    labels: bool,
    hands: Option<HandLookup>,
    /// The longest note's length in seconds, which says how far back a note may have
    /// started and still be on screen.
    longest: f32,
    /// The lowest and highest pitch drawn, for the song and its hidden tracks.
    pitches: Option<(u8, u8)>,
}

impl PlyWaterfallRenderer {
    pub fn new() -> Self {
        Self {
            notes: NoteList::empty(),
            config: RenderConfig::default(),
            layout: None,
            current_time: 0.0,
            initialized: false,
            dimmed: None,
            hidden_tracks: Vec::new(),
            style: NoteStyle::default(),
            labels: false,
            hands: None,
            longest: 0.0,
            pitches: None,
        }
    }

    /// Whether a note is drawn: not on the drum channel and not on a track the player hid.
    fn is_drawn(&self, note: &MidiNote) -> bool {
        note.channel != 9 && !self.hidden_tracks.contains(&note.track_id)
    }

    pub fn set_hidden_tracks(&mut self, tracks: Vec<usize>) {
        self.hidden_tracks = tracks;
        self.measure();
    }

    /// Read the song once, so that no frame has to.
    fn measure(&mut self) {
        self.longest = self
            .notes
            .inner()
            .iter()
            .map(|n| n.duration.as_secs_f32())
            .fold(0.0, f32::max);
        self.pitches = self.drawn_notes().fold(None, |found, n| {
            let (lo, hi) = found.unwrap_or((n.note, n.note));
            Some((lo.min(n.note), hi.max(n.note)))
        });
    }

    /// The lowest and highest pitch drawn.
    pub fn pitch_range(&self) -> Option<(u8, u8)> {
        self.pitches
    }

    /// The drawn notes that start by `until` and may still sound at `from` or later: those
    /// that started up to the longest note's length before it. Found by search, so the cost
    /// does not grow with the song.
    pub fn drawn_notes_near(&self, from: f32, until: f32) -> impl Iterator<Item = &MidiNote> {
        let notes = self.notes.inner();
        // A millisecond of slack for the rounding of the seconds.
        let earliest = from - self.longest - 0.001;
        let first = notes.partition_point(|n| n.start.as_secs_f32() < earliest);
        let past = notes.partition_point(|n| n.start.as_secs_f32() <= until);
        self.drawn(&notes[first..past.max(first)])
    }

    pub fn set_dimmed_notes(&mut self, dimmed: Option<DimNote>) {
        self.dimmed = dimmed;
    }

    pub fn set_note_style(&mut self, style: NoteStyle) {
        self.style = style;
    }

    pub fn set_note_labels(&mut self, labels: bool) {
        self.labels = labels;
    }

    pub fn set_hands(&mut self, hands: Option<HandLookup>) {
        self.hands = hands;
    }

    /// The hand of a note, as the lookup says now.
    pub fn hand_of(&self, note: &MidiNote) -> Option<Hand> {
        self.hands.as_ref().and_then(|hands| hands(note))
    }

    /// Whether a note is drawn bright.
    pub(crate) fn is_bright(&self, note: &MidiNote) -> bool {
        match &self.dimmed {
            Some(dimmed) => !dimmed(note),
            None => note.channel == 0,
        }
    }

    /// The notes a view draws: on the keyboard's range, without drums and hidden tracks.
    pub fn drawn_notes(&self) -> impl Iterator<Item = &MidiNote> {
        self.drawn(self.notes.inner())
    }

    fn drawn<'a>(&'a self, notes: &'a [MidiNote]) -> impl Iterator<Item = &'a MidiNote> {
        let range = self.layout.as_ref().map(|l| l.range.clone());
        notes
            .iter()
            .filter(move |n| self.is_drawn(n) && range.as_ref().is_some_and(|r| r.contains(n.note)))
    }

    /// The colours of a note, as the settings and its hand say.
    pub fn look_of(&self, note: &MidiNote) -> NoteLook {
        self.style.look(note.note, self.hand_of(note))
    }

    /// How opaque a note is drawn: faint when the player does not play it.
    pub fn opacity_of(&self, note: &MidiNote) -> f32 {
        if self.is_bright(note) {
            1.0
        } else {
            DIMMED_OPACITY
        }
    }

    /// The name of a pitch in the player's naming.
    pub fn name_of(&self, pitch: u8) -> NoteName {
        self.style.name(pitch)
    }

    /// Whether names are written on the notes.
    pub fn labels(&self) -> bool {
        self.labels
    }

    pub fn initialize(
        &mut self,
        tracks: &[MidiTrack],
        hidden_tracks: &[usize],
        track_channel_configs: &[TrackChannelConfig],
        config: &neothesia_core::config::Config,
        layout: &KeyboardLayout,
    ) {
        log::debug!(
            "[WATERFALL INIT] Initializing with {} tracks, range={:?}",
            tracks.len(),
            layout.range
        );

        self.notes = NoteList::new(tracks, hidden_tracks, track_channel_configs);

        log::debug!(
            "[WATERFALL INIT] Loaded {} notes after filtering",
            self.notes.len()
        );

        // Log first few notes for debugging
        for (i, note) in self.notes.inner().iter().take(5).enumerate() {
            log::debug!(
                "[WATERFALL INIT] Note {}: midi={}, start={:?}, duration={:?}, channel={}, track={}",
                i,
                note.note,
                note.start,
                note.duration,
                note.channel,
                note.track_id
            );
        }

        self.config = RenderConfig::from_neothesia_config(config, layout);
        self.style = NoteStyle::from_config(config);
        self.labels = config.note_labels();
        self.layout = Some(layout.clone());
        self.initialized = true;
        self.measure();

        log::debug!(
            "[WATERFALL INIT] Initialized with animation_speed={}",
            self.config.animation_speed
        );
    }

    pub fn update(&mut self, time: f32) {
        if !self.initialized {
            return;
        }
        self.current_time = time;
    }

    pub fn notes(&self) -> &NoteList {
        &self.notes
    }

    pub fn current_time(&self) -> f32 {
        self.current_time
    }

    pub fn animation_speed(&self) -> f32 {
        self.config.animation_speed
    }

    /// Change how fast the notes fall without rebuilding the waterfall.
    pub fn set_animation_speed(&mut self, speed: f32) {
        self.config.animation_speed = speed;
    }

    pub fn is_initialized(&self) -> bool {
        self.initialized
    }

    pub fn layout(&self) -> Option<&KeyboardLayout> {
        self.layout.as_ref()
    }

    /// Get notes that should be playing right now (current_time is between start and end)
    pub fn get_active_notes(&self) -> Vec<(u8, u8)> {
        self.get_active_notes_where(|_| true)
    }

    /// Like `get_active_notes`, limited to notes accepted by `keep`.
    pub fn get_active_notes_where(&self, keep: impl Fn(&MidiNote) -> bool) -> Vec<(u8, u8)> {
        self.active_where(keep)
            .map(|note| (note.note, note.velocity))
            .collect()
    }

    /// The notes due now as (pitch, start in microseconds), limited to notes accepted by `keep`.
    /// The start tells two back-to-back notes on one key apart.
    pub fn get_due_notes_where(&self, keep: impl Fn(&MidiNote) -> bool) -> Vec<(u8, u64)> {
        self.active_where(keep)
            .map(|note| (note.note, note.start.as_micros() as u64))
            .collect()
    }

    fn active_where<'a>(
        &'a self,
        keep: impl Fn(&MidiNote) -> bool + 'a,
    ) -> impl Iterator<Item = &'a MidiNote> + 'a {
        let current_time = self.current_time;
        let initialized = self.initialized;
        self.notes
            .inner()
            .iter()
            .filter(move |_| initialized)
            .filter(move |note| keep(note))
            .filter(move |note| {
                let start = note.start.as_secs_f32();
                let end = start + note.duration.as_secs_f32();
                current_time >= start && current_time < end
            })
    }

    /// The pitches sounding now or starting within `ahead` seconds, with their hands. For a
    /// pitch listed twice the last wins: sounding over upcoming, a hand over accompaniment.
    pub fn key_hands(&self, ahead: f32) -> Vec<(u8, Option<Hand>)> {
        let now = self.current_time;
        let mut keys: Vec<(bool, bool, u8, Option<Hand>)> = self
            .notes
            .inner()
            .iter()
            .filter_map(|n| {
                let start = n.start.as_secs_f32();
                let end = start + n.duration.as_secs_f32();
                (self.initialized && start <= now + ahead && end > now).then(|| {
                    let hand = self.hand_of(n);
                    (start <= now, hand.is_some(), n.note, hand)
                })
            })
            .collect();
        keys.sort_by_key(|k| (k.0, k.1));
        keys.into_iter().map(|k| (k.2, k.3)).collect()
    }

    /// Notes sounding or starting between `from` and `until`, keeping those for which `keep`
    /// is true (a lesson's active hand), each in the colour `style` gives it in its hand.
    pub fn lumi_notes_where(
        &self,
        from: f32,
        until: f32,
        style: &NoteStyle,
        keep: impl Fn(&MidiNote) -> bool,
    ) -> Vec<crate::lumi_driver::UpcomingNote> {
        if !self.initialized {
            return Vec::new();
        }
        self.notes
            .inner()
            .iter()
            .filter(|n| n.channel != 9 && keep(n))
            .filter_map(|n| {
                let start = n.start.as_secs_f32();
                let end = start + n.duration.as_secs_f32();
                if end <= from || start >= until {
                    return None;
                }
                Some(crate::lumi_driver::UpcomingNote {
                    note: n.note,
                    start,
                    end,
                    colour: style.look(n.note, self.hand_of(n)).fill,
                })
            })
            .collect()
    }

    /// Get notes that should be highlighted (about to be played within threshold)
    pub fn get_upcoming_notes(&self, threshold: f32) -> Vec<u8> {
        if !self.initialized {
            return Vec::new();
        }

        self.notes
            .inner()
            .iter()
            .filter(|note| {
                let start = note.start.as_secs_f32();
                let time_until = start - self.current_time;
                time_until > 0.0 && time_until <= threshold
            })
            .map(|note| note.note)
            .collect()
    }

    pub fn render_ply(&self, cx: f32, cy: f32, cw: f32, ch: f32) {
        if !self.initialized {
            return;
        }

        let layout = match &self.layout {
            Some(l) => l,
            None => return,
        };

        let keyboard_height = ch * 0.2;
        let keyboard_top = cy + ch - keyboard_height - 20.0;
        let keyboard_width = cw * 0.95;
        let keyboard_x = cx + (cw - keyboard_width) / 2.0;
        let pixels_per_second = self.config.animation_speed;
        let scale_x = keyboard_width / layout.width;

        let range_start = layout.range.start() as usize;
        // Names come after every bar, so that no bar covers one.
        let mut labels = Vec::new();

        for note in self.notes.inner().iter() {
            if layout.range.contains(note.note) && self.is_drawn(note) {
                let key = &layout.keys[note.note as usize - range_start];

                let note_start = note.start.as_secs_f32();
                let note_duration = note.duration.as_secs_f32();
                let time_until_start = note_start - self.current_time;
                let height = note_duration * pixels_per_second;
                let y = keyboard_top - (time_until_start * pixels_per_second) - height;

                let x = keyboard_x + key.x() * scale_x;
                let w = key.width() * scale_x - 1.0;

                let note_bottom = y + height;
                if note_bottom.min(keyboard_top) <= y || y > keyboard_top {
                    continue;
                }
                let h = ((note_bottom - NOTE_GAP).min(keyboard_top) - y).max(4.0);
                if y + h < cy {
                    continue;
                }

                let look = self.look_of(note);
                let opacity = self.opacity_of(note);
                gfx::with_opacity(opacity, || draw_note_bar(x, y, w, h, &look));
                if self.labels {
                    labels.push((self.name_of(note.note), x, y, w, h, look, opacity));
                }
            }
        }
        for (name, x, y, w, h, look, opacity) in labels {
            gfx::with_opacity(opacity, || draw_note_label(&name, x, y, w, h, &look));
        }
    }
    pub fn render_ply_fullscreen(&self) {
        use crate::gfx::prelude::*;
        let sw = vw();
        let sh = vh();
        self.render_ply(0.0, 0.0, sw, sh);
    }
}

struct RenderConfig {
    animation_speed: f32,
    background_color: Rgb255,
}

impl RenderConfig {
    fn default() -> Self {
        Self {
            animation_speed: 1.0,
            background_color: Rgb255::rgb(0.0, 0.0, 0.0),
        }
    }

    fn from_neothesia_config(
        config: &neothesia_core::config::Config,
        layout: &piano_layout::KeyboardLayout,
    ) -> Self {
        Self {
            animation_speed: config.animation_speed(),
            background_color: {
                let bg = config.background_color();
                Rgb255::u_rgba(bg.0, bg.1, bg.2, 255)
            },
        }
    }
}

/// A colour with 0–255 channels, as the keyboard themes store them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Rgb255 {
    r: f32,
    g: f32,
    b: f32,
}

impl Rgb255 {
    const fn rgb(r: f32, g: f32, b: f32) -> Self {
        Self { r, g, b }
    }

    const fn u_rgba(r: u8, g: u8, b: u8, _a: u8) -> Self {
        Self::rgb(r as f32, g as f32, b as f32)
    }
}

#[cfg(test)]
mod hidden_tests {
    use super::*;

    fn note(track_id: usize, channel: u8) -> MidiNote {
        MidiNote {
            start: Duration::ZERO,
            end: Duration::from_secs(1),
            duration: Duration::from_secs(1),
            note: 60,
            velocity: 80,
            channel,
            track_id,
            track_color_id: 0,
        }
    }

    #[test]
    fn a_focus_dims_by_note_else_the_channel_does() {
        let mut w = PlyWaterfallRenderer::new();
        assert!(w.is_bright(&note(1, 0)) && !w.is_bright(&note(0, 1)));
        // Two notes of one track, one dimmed.
        w.set_dimmed_notes(Some(Box::new(|n| n.note < 60)));
        let low = MidiNote {
            note: 40,
            ..note(0, 0)
        };
        assert!(w.is_bright(&note(0, 1)));
        assert!(!w.is_bright(&low));
    }

    #[test]
    fn a_name_takes_a_tag_when_the_bar_cannot_hold_it() {
        assert!(!label_needs_tag(20.0, 34.0, 100.0, false));
        assert!(label_needs_tag(32.0, 22.0, 100.0, false), "too narrow");
        assert!(label_needs_tag(20.0, 34.0, 12.0, false), "too short");
        assert!(!label_needs_tag(20.0, 32.0, 100.0, true));
        assert!(
            label_needs_tag(20.0, 31.0, 100.0, true),
            "no room inside the border"
        );
        assert!(!label_needs_tag(20.0, 31.0, 100.0, false));
    }

    #[test]
    fn the_hand_of_a_note_comes_from_the_lookup() {
        let mut w = PlyWaterfallRenderer::new();
        w.set_hands(Some(Box::new(|_| Some(Hand::Left))));
        assert_eq!(w.hand_of(&note(0, 0)), Some(Hand::Left));
        w.set_hands(None);
        assert_eq!(w.hand_of(&note(0, 0)), None);
    }

    #[test]
    fn hidden_tracks_are_not_drawn() {
        let mut w = PlyWaterfallRenderer::new();
        assert!(w.is_drawn(&note(0, 0)) && w.is_drawn(&note(1, 0)));
        w.set_hidden_tracks(vec![1]);
        assert!(w.is_drawn(&note(0, 0)));
        assert!(!w.is_drawn(&note(1, 0)), "a hidden track is skipped");
        assert!(!w.is_drawn(&note(0, 9)), "drums are never drawn");
    }
}
