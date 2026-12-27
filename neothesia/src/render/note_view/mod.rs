//! The ways to show the notes of a song in play. Each view draws from a [`ViewFrame`] and
//! says how much of the song it shows.

mod falling;
mod highway;
mod keys_only;
mod sheet;
mod sheet_layout;
mod side_scroll;

use neothesia_core::config::NoteView;
use sheet_layout::SheetLayout;
pub use sheet_layout::SheetLoader;

use crate::coach::bars::BarMap;
use crate::render::ply::PlyWaterfallRenderer;
use crate::render::ply::piano_keyboard::{KeyFills, KeyboardFrame};
use crate::scene::play_hud::layout::hud_layout;
use crate::ui::layout::Rect;

/// A window at least this high, in points, is large.
const LARGE_WINDOW: f32 = 900.0;
/// The keys' height on a large window, as a share of the canvas,
const LARGE_KEYS: f32 = 0.36;
/// their width as a share of it,
const KEYS_WIDTH: f32 = 0.95;
/// and the room under them.
const BOTTOM: f32 = 20.0;
/// Under the Hands control, and right of the note map.
const UNDER_HANDS: f32 = 22.0;
const BESIDE_MAP: f32 = 32.0;

pub fn is_large(window_h: f32) -> bool {
    window_h >= LARGE_WINDOW
}

/// Where a view wants the keyboard; `None` leaves it along the bottom. `range` is the
/// song's, for the upright keyboard.
pub fn keyboard_frame(
    view: NoteView,
    (w, h): (f32, f32),
    window_h: f32,
    text_scale: f32,
    range: (u8, u8),
) -> Option<KeyboardFrame> {
    let hud = hud_layout(w, h, h, text_scale);
    let top = hud.hands[0].bottom() + UNDER_HANDS;
    let left = hud.timeline_track.right() + BESIDE_MAP;
    let tall = (h - BOTTOM - top).max(0.0);
    let margin = w * (1.0 - KEYS_WIDTH) / 2.0;
    match view {
        NoteView::SideScroll => Some(KeyboardFrame::Upright {
            rect: Rect::new(left, top, side_scroll::KEYBOARD_W, tall),
            low: range.0,
            high: range.1,
        }),
        NoteView::KeysOnly if is_large(window_h) => {
            let kh = h * LARGE_KEYS;
            Some(KeyboardFrame::Horizontal {
                rect: Rect::new(margin, h - BOTTOM - kh, w * KEYS_WIDTH, kh),
            })
        }
        NoteView::KeysOnly => Some(KeyboardFrame::Horizontal {
            rect: Rect::new(left, top, w - margin - left, tall),
        }),
        _ => None,
    }
}

/// Where the keyboard goes for `view` with this song: the upright one is as wide in range
/// as the song, which the song knows already.
pub fn place_keys(
    view: NoteView,
    song: Option<&PlyWaterfallRenderer>,
    canvas: (f32, f32),
    window_h: f32,
    text_scale: f32,
) -> Option<KeyboardFrame> {
    let pitches = song.and_then(PlyWaterfallRenderer::pitch_range);
    let range = side_scroll::range(pitches.into_iter().flat_map(|(lo, hi)| [lo, hi]));
    keyboard_frame(view, canvas, window_h, text_scale, range)
}

/// What the keys show of the notes to come, in the view that fills them.
pub fn key_fills(view: NoteView, frame: &ViewFrame) -> Option<KeyFills> {
    (view == NoteView::KeysOnly).then(|| keys_only::fills(frame))
}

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
    /// The song as a staff, once built; the sheet views fall back to falling notes without.
    pub sheet: Option<&'a SheetLayout>,
    pub reduce_motion: bool,
    /// The lowest and highest key of an upright keyboard.
    pub range: Option<(u8, u8)>,
    /// A large window, which has room for a visualiser.
    pub large: bool,
    /// The keys the song waits for, in Wait mode.
    pub waiting: &'a [u8],
    pub wait_mode: bool,
    /// The clock of effects that go on while the song waits.
    pub wobble_secs: f32,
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

/// Whether a view needs the song engraved.
pub fn needs_sheet(view: NoteView) -> bool {
    matches!(view.shown(), NoteView::Sheet | NoteView::SheetFalling)
}

pub fn render(view: NoteView, frame: &ViewFrame) {
    match (view.shown(), frame.sheet) {
        (NoteView::Highway, _) => highway::render(frame),
        (NoteView::SideScroll, _) => side_scroll::render(frame),
        (NoteView::KeysOnly, _) => keys_only::render(frame),
        (NoteView::Sheet, Some(sheet)) => sheet::render(frame, sheet),
        (NoteView::SheetFalling, Some(sheet)) => sheet::render_duo(frame, sheet),
        _ => falling::render(frame),
    }
}

/// The seconds of the song on screen: before the current time and after it.
pub fn window_secs(view: NoteView, frame: &ViewFrame) -> (f32, f32) {
    match (view.shown(), frame.sheet) {
        (NoteView::Highway, _) => highway::window_secs(frame),
        (NoteView::SideScroll, _) => side_scroll::window_secs(frame),
        (NoteView::KeysOnly, _) => (0.0, keys_only::FILL_SECS),
        (NoteView::Sheet, Some(sheet)) => sheet::window_secs(frame, sheet),
        (NoteView::SheetFalling, Some(_)) => sheet::duo_window_secs(frame),
        _ => falling::window_secs(frame),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_view_places_the_keyboard() {
        let canvas = (1920.0, 1080.0);
        let at = |view, window_h| keyboard_frame(view, canvas, window_h, 1.0, (48, 72));
        for view in [NoteView::Falling, NoteView::Highway, NoteView::Sheet] {
            assert_eq!(at(view, 1080.0), None);
        }
        assert_eq!(
            at(NoteView::SideScroll, 720.0),
            Some(KeyboardFrame::Upright {
                rect: Rect::new(112.0, 290.0, 200.0, 770.0),
                low: 48,
                high: 72
            })
        );
        let Some(KeyboardFrame::Horizontal { rect }) = at(NoteView::KeysOnly, 900.0) else {
            panic!("keys only");
        };
        assert!((rect.h - 388.8).abs() < 0.1 && (rect.x - 48.0).abs() < 0.1);
        assert!((rect.bottom() - 1060.0).abs() < 0.1);
        let Some(KeyboardFrame::Horizontal { rect }) = at(NoteView::KeysOnly, 899.0) else {
            panic!("keys only");
        };
        assert_eq!((rect.x, rect.y, rect.bottom()), (112.0, 290.0, 1060.0));
        assert!((rect.right() - 1872.0).abs() < 0.1);
    }
}
