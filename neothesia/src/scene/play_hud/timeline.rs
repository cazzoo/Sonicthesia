//! The vertical timeline on the left: the note map, seeking and the loop region.
//!
//! Pure helpers (`y_to_time`, `time_to_y`, `pick_handle`) turn pointer positions into song
//! times; [`Timeline`] owns the drag state and draws.

use std::cell::RefCell;
use std::sync::Arc;

use crate::gfx::{draw_circle, draw_rectangle, draw_styled, with_opacity};
use crate::ui::kit::button::with_alpha;
use crate::ui::kit::overlay::{paint_tooltip_at, tooltip_rect};
use crate::ui::layout::Rect as KitRect;
use crate::ui::theme::{c, hand_color, theme};
use midi_file::HandMap;
use neothesia_core::design::studio::TextStyle;

use super::layout::Rect;
use super::logic::{self, LoopHandle, Modal, drag_loop_handle};
use super::note_map::{self, MapSource, NoteMap, ROW_H};
use super::pointer::Pointer;
use super::{HudAction, HudView};

/// How close (px) a press must be to a loop handle to grab it.
const HANDLE_REACH: f32 = 14.0;
/// The playhead and the handles reach past the track ends, so the hit area does too.
const END_SLACK: f32 = 12.0;
/// The loop bracket's handles stick out on the right of the track by this much.
const SIDE_SLACK: f32 = 8.0;
/// Opacity of a note still to come and of a note already played, for a hand the player
/// plays and for one the game plays.
const PLAYED_HAND: (f32, f32) = (0.95, 0.35);
const OTHER_HAND: (f32, f32) = (0.2, 0.1);
/// The playhead's thickness, and how far it sticks out past the lanes on each side.
const PLAYHEAD_H: f32 = 2.0;
const PLAYHEAD_OUT: f32 = 4.0;
/// Opacity of the band that shows what is on screen, and of the loop bracket.
const SCREEN_ALPHA: f32 = 0.14;
const LOOP_ALPHA: f32 = 0.7;
/// Space between the track's ends and the time labels.
const LABEL_GAP: f32 = 6.0;

/// The song time at height `y` (the bottom of the track is the start); clamped to the song.
pub fn y_to_time(track: &Rect, song_len: f32, y: f32) -> f32 {
    if track.h <= 0.0 || song_len <= 0.0 {
        return 0.0;
    }
    ((track.bottom() - y) / track.h).clamp(0.0, 1.0) * song_len
}

/// The height of song time `t` on the track; clamped to the track.
pub fn time_to_y(track: &Rect, song_len: f32, t: f32) -> f32 {
    if song_len <= 0.0 {
        return track.bottom();
    }
    track.bottom() - (t / song_len).clamp(0.0, 1.0) * track.h
}

/// The loop handle a press at height `y` grabs: the nearer one, if within reach.
pub fn pick_handle(track: &Rect, song_len: f32, region: (f32, f32), y: f32) -> Option<LoopHandle> {
    let to_start = (y - time_to_y(track, song_len, region.0)).abs();
    let to_end = (y - time_to_y(track, song_len, region.1)).abs();
    let (handle, dist) = if to_end <= to_start {
        (LoopHandle::End, to_end)
    } else {
        (LoopHandle::Start, to_start)
    };
    (dist <= HANDLE_REACH).then_some(handle)
}

/// `m:ss`, never negative.
pub fn format_clock(secs: f32) -> String {
    let total = secs.max(0.0) as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Drag {
    Seek,
    Handle(LoopHandle),
}

/// The note map and what it was built from.
struct CachedMap {
    hands: Arc<HandMap>,
    height: f32,
    song_len: f32,
    map: NoteMap,
}

#[derive(Default)]
pub struct Timeline {
    drag: Option<Drag>,
    /// Built on first use and kept while the hands and the height stay the same.
    map: RefCell<Option<CachedMap>>,
}

fn enabled(view: &HudView) -> bool {
    !view.locked && view.song_length > 0.0 && view.modal == Modal::None
}

fn hit_area(track: &Rect) -> Rect {
    Rect::new(
        track.x,
        track.y - END_SLACK,
        track.w + SIDE_SLACK,
        track.h + 2.0 * END_SLACK,
    )
}

impl Timeline {
    /// The player is dragging the playhead (the song holds still).
    pub fn is_scrubbing(&self) -> bool {
        self.drag == Some(Drag::Seek)
    }

    /// Presses and drags on the track become seeks or loop-region changes.
    pub fn update(
        &mut self,
        track: &Rect,
        view: &HudView,
        p: &Pointer,
        actions: &mut Vec<HudAction>,
    ) {
        if !enabled(view) || !p.down {
            self.drag = None;
            return;
        }
        if p.just_pressed && hit_area(track).contains(p.x, p.y) {
            self.drag = Some(
                view.looper
                    .and_then(|r| pick_handle(track, view.song_length, r, p.y))
                    .map_or(Drag::Seek, Drag::Handle),
            );
        }
        let t = y_to_time(track, view.song_length, p.y);
        match (self.drag, view.looper) {
            (Some(Drag::Seek), _) => actions.push(HudAction::Seek(t)),
            (Some(Drag::Handle(h)), Some(region)) => {
                let next = drag_loop_handle(view.measures, h, t, region, view.song_length);
                if next != region {
                    actions.push(HudAction::SetLoop(next.0, next.1));
                }
            }
            _ => {}
        }
    }

    /// Whether the pointer is over the track (for the lock tooltip and hover time).
    pub fn hovered(track: &Rect, p: &Pointer) -> bool {
        hit_area(track).contains(p.x, p.y)
    }

    /// The map of `source`'s notes for this track, built only when something changed.
    fn note_map(
        &self,
        track: &Rect,
        source: &MapSource,
        song_len: f32,
    ) -> std::cell::Ref<'_, NoteMap> {
        let stale = self.map.borrow().as_ref().is_none_or(|c| {
            !Arc::ptr_eq(&c.hands, source.hands) || c.height != track.h || c.song_len != song_len
        });
        if stale {
            *self.map.borrow_mut() = Some(CachedMap {
                hands: source.hands.clone(),
                height: track.h,
                song_len,
                map: note_map::build(&source.notes(), song_len, track.h),
            });
        }
        std::cell::Ref::map(self.map.borrow(), |c| &c.as_ref().expect("built above").map)
    }

    /// Draw the timeline at the HUD's `fade` opacity (a locked one reads as inactive).
    pub fn render(&self, track: &Rect, view: &HudView, p: &Pointer, fade: f32) {
        if view.song_length <= 0.0 {
            return;
        }
        let alpha = if view.locked { fade * 0.5 } else { fade };
        with_opacity(alpha, || self.paint(track, view, p, fade));
    }

    fn paint(&self, track: &Rect, view: &HudView, p: &Pointer, fade: f32) {
        let pal = theme();
        let song_len = view.song_length;
        let on = enabled(view);
        let (top, bottom) = (track.y, track.bottom());
        let now_y = time_to_y(track, song_len, view.playback_time.max(0.0));

        let map = view
            .map
            .as_ref()
            .map(|source| (source, self.note_map(track, source, song_len)));
        let (from, to) = map
            .as_ref()
            .map_or_else(|| NoteMap::default().extent(), |(_, map)| map.extent());
        let (head_x, head_w) = (
            track.x + from - PLAYHEAD_OUT,
            to - from + 2.0 * PLAYHEAD_OUT,
        );

        // What is on screen: from the playhead up, under the notes.
        let (behind, ahead) = view.window;
        if behind + ahead > 0.0 {
            let until = time_to_y(track, song_len, view.playback_time + ahead);
            let from = if behind > 0.0 {
                time_to_y(track, song_len, (view.playback_time - behind).max(0.0))
            } else {
                now_y
            };
            draw_rectangle(
                head_x,
                until,
                head_w,
                from - until,
                with_alpha(c(pal.text), SCREEN_ALPHA),
            );
        }

        if let Some((source, map)) = &map {
            for r in &map.rects {
                let x = track.x + note_map::lane_x(r.hand) + f32::from(r.col);
                let y0 = bottom - (r.row + r.rows) as f32 * ROW_H;
                let y1 = bottom - r.row as f32 * ROW_H;
                let (ahead, behind) = if source.plays(r.hand) {
                    PLAYED_HAND
                } else {
                    OTHER_HAND
                };
                let color = c(hand_color(r.hand));
                let width = f32::from(r.width);
                // A rectangle that crosses the playhead is drawn in two parts.
                if y0 < now_y {
                    let h = y1.min(now_y) - y0;
                    draw_rectangle(x, y0, width, h, with_alpha(color, ahead));
                }
                if y1 > now_y {
                    let y = y0.max(now_y);
                    draw_rectangle(x, y, width, y1 - y, with_alpha(color, behind));
                }
            }
        }

        // The loop: a bracket on the right of the lanes, with its two handles.
        if let Some((start, end)) = view.looper {
            let (sy, ey) = (
                time_to_y(track, song_len, start),
                time_to_y(track, song_len, end),
            );
            let color = with_alpha(c(pal.text), LOOP_ALPHA);
            let x = track.right() + 1.0;
            draw_rectangle(x, ey, 2.0, sy - ey, color);
            let grabbed = match self.drag {
                Some(Drag::Handle(h)) => Some(h),
                _ if on => pick_handle(track, song_len, (start, end), p.y)
                    .filter(|_| Self::hovered(track, p)),
                _ => None,
            };
            for (handle, y) in [(LoopHandle::Start, sy), (LoopHandle::End, ey)] {
                let r = if grabbed == Some(handle) { 6.0 } else { 4.0 };
                draw_rectangle(x - 4.0, y - 1.0, 6.0, 2.0, color);
                draw_circle(x + 2.0, y, r, color);
            }
        }

        draw_rectangle(
            head_x,
            now_y - PLAYHEAD_H / 2.0,
            head_w,
            PLAYHEAD_H,
            c(pal.text),
        );

        // Labels sit clear of the playhead: remaining above the track, elapsed below it.
        let line = TextStyle::Caption.spec().line_height;
        let remaining = (song_len - view.playback_time).max(0.0);
        draw_styled(
            &format_clock(remaining),
            track.x,
            top - LABEL_GAP - line,
            TextStyle::Caption,
            c(pal.text_muted),
        );
        draw_styled(
            &format_clock(view.playback_time),
            track.x,
            bottom + LABEL_GAP,
            TextStyle::Caption,
            c(pal.accent_text),
        );

        // Hover: the time under the pointer, or why the timeline does nothing.
        if logic::tooltip_alpha(fade) > 0.0 && Self::hovered(track, p) && self.drag.is_none() {
            let text = if view.locked {
                "Locked in lessons".to_string()
            } else if on {
                format_clock(y_to_time(track, song_len, p.y))
            } else {
                return;
            };
            let size = tooltip_rect(KitRect::new(0.0, 500.0, 0.0, 0.0), &text);
            let y = (p.y - size.h / 2.0).clamp(top - 10.0, (bottom - size.h).max(top - 10.0));
            let x = track.right() + SIDE_SLACK + 4.0;
            paint_tooltip_at(KitRect::new(x, y, size.w, size.h), &text, None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::play_hud::layout::Rect;
    use crate::scene::play_hud::logic::LoopHandle;

    fn track() -> Rect {
        Rect::new(40.0, 300.0, 40.0, 500.0)
    }

    #[test]
    fn format_clock_pads_seconds() {
        assert_eq!(format_clock(0.0), "0:00");
        assert_eq!(format_clock(65.9), "1:05");
        assert_eq!(format_clock(-3.0), "0:00");
    }

    #[test]
    fn y_to_time_round_trips() {
        let t = track();
        for y in [320.0, 400.0, 555.5, 799.0] {
            let back = time_to_y(&t, 120.0, y_to_time(&t, 120.0, y));
            assert!((back - y).abs() < 0.01, "{y} came back as {back}");
        }
        // Bottom is the start, top is the end; outside the track clamps.
        assert_eq!(y_to_time(&t, 120.0, 900.0), 0.0);
        assert_eq!(y_to_time(&t, 120.0, 100.0), 120.0);
        assert_eq!(time_to_y(&t, 0.0, 5.0), t.bottom());
    }

    #[test]
    fn the_map_is_built_once_and_again_for_other_hands_or_height() {
        let song = crate::scene::song_details::data::tests::song();
        let timeline = Timeline::default();
        let source = MapSource {
            tracks: &song.file.tracks,
            hands: &song.hands,
            active: crate::course::Hands::Both,
        };
        let built = |t: &Rect, source: &MapSource| {
            let map = timeline.note_map(t, source, 30.0);
            assert!(!map.rects.is_empty());
            map.rects.as_ptr()
        };
        let first = built(&track(), &source);
        // Choosing the hand in play changes the opacity, not the map.
        let right = MapSource {
            active: crate::course::Hands::Right,
            ..source
        };
        assert_eq!(built(&track(), &right), first);
        let taller = Rect::new(40.0, 300.0, 40.0, 700.0);
        let tall_map = timeline.note_map(&taller, &source, 30.0).clone();
        assert_eq!(timeline.map.borrow().as_ref().unwrap().height, 700.0);
        assert_ne!(*timeline.note_map(&track(), &source, 30.0), tall_map);
        let other = Arc::new((*song.hands).clone());
        let replaced = MapSource {
            hands: &other,
            ..source
        };
        timeline.note_map(&track(), &replaced, 30.0);
        assert!(Arc::ptr_eq(
            &timeline.map.borrow().as_ref().unwrap().hands,
            &other
        ));
    }

    #[test]
    fn a_press_on_the_loop_handle_beside_the_track_counts() {
        let area = hit_area(&track());
        assert!(area.contains(track().right() + 5.0, 500.0));
        assert!(!area.contains(track().right() + SIDE_SLACK + 1.0, 500.0));
    }

    #[test]
    fn handle_hit_prefers_nearest_handle() {
        let t = track();
        let region = (30.0, 90.0);
        let start_y = time_to_y(&t, 120.0, 30.0);
        let end_y = time_to_y(&t, 120.0, 90.0);
        assert_eq!(
            pick_handle(&t, 120.0, region, end_y - 3.0),
            Some(LoopHandle::End)
        );
        assert_eq!(
            pick_handle(&t, 120.0, region, start_y + 4.0),
            Some(LoopHandle::Start)
        );
        assert_eq!(
            pick_handle(&t, 120.0, region, (start_y + end_y) / 2.0),
            None
        );
        // A region squeezed to nothing: the press goes to the closer handle.
        let tight = (60.0, 60.5);
        let y = time_to_y(&t, 120.0, 60.5) - 1.0;
        assert_eq!(pick_handle(&t, 120.0, tight, y), Some(LoopHandle::End));
    }
}
