//! The ways to show the notes of a song in play. Each view draws from a [`ViewFrame`] and
//! says how much of the song it shows.

mod falling;
mod highway;

use neothesia_core::config::NoteView;

use crate::coach::bars::BarMap;
use crate::render::ply::PlyWaterfallRenderer;
use crate::ui::layout::Rect;

/// Where one key of the on-screen keyboard is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KeySpan {
    pub note: u8,
    pub x: f32,
    pub w: f32,
    pub sharp: bool,
}

/// What a view draws from.
pub struct ViewFrame<'a> {
    /// The notes, the current time, the fall speed, how each note looks (colours, hand,
    /// dimming, hidden tracks) and whether names are shown.
    pub song: &'a PlyWaterfallRenderer,
    pub canvas: (f32, f32),
    pub keyboard: Rect,
    pub keys: &'a [KeySpan],
    pub bars: &'a BarMap,
    #[allow(dead_code)] // for the views with effects of their own
    pub reduce_motion: bool,
}

impl ViewFrame<'_> {
    pub fn time(&self) -> f32 {
        self.song.current_time()
    }

    /// Canvas px a second near the keyboard.
    pub fn fall_speed(&self) -> f32 {
        self.song.animation_speed().abs().max(1.0)
    }

    pub fn key(&self, note: u8) -> Option<&KeySpan> {
        self.keys.iter().find(|k| k.note == note)
    }
}

pub fn render(view: NoteView, frame: &ViewFrame) {
    match view.shown() {
        NoteView::Highway => highway::render(frame),
        _ => falling::render(frame),
    }
}

/// The seconds of the song on screen: before the current time and after it.
pub fn window_secs(view: NoteView, frame: &ViewFrame) -> (f32, f32) {
    match view.shown() {
        NoteView::Highway => highway::window_secs(frame),
        _ => falling::window_secs(frame),
    }
}
