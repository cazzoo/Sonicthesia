//! A road in perspective: notes come from far away and grow until they reach the keys.
//!
//! `z` is the distance along the road, 0 at the keys. A point at `z` is shrunk towards the
//! middle of the road's far end by `scale(z)`.

use midi_file::MidiNote;
use neothesia_core::design::studio::TextStyle;

use super::{KeySpan, ViewFrame};
use crate::gfx::{
    Color, Vec2, draw_convex, draw_gradient_rect, draw_line, draw_note_name,
    draw_rounded_rectangle, note_name_width, with_opacity,
};
use crate::note_style::{NoteLook, NoteName};
use crate::ui::kit::button::with_alpha;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// How fast things shrink with distance.
const PERSPECTIVE: f32 = 0.13;
/// Nothing is drawn further than this.
const FAR_Z: f32 = 26.0;
/// Notes fade in over the last part of the road.
const FADE_Z: f32 = 8.0;
/// The road's surface runs past the farthest note.
const ROAD_Z: f32 = 80.0;
/// The far end of the road, as a share of the canvas height above its top.
const HORIZON: f32 = 0.14;
/// A note's height, as a share of its width.
const LIFT: f32 = 0.5;
/// Left between two notes on one key, in px at the keys.
const NOTE_GAP: f32 = 3.0;
/// The shortest note drawn, in z.
const MIN_DEPTH: f32 = 0.08;
/// How much of a note's colour is left on its front and on its side.
const FRONT_SHADE: f32 = 0.7;
const SIDE_SHADE: f32 = 0.5;
/// A side face narrower than this, in px, is not drawn.
const MIN_SIDE_W: f32 = 3.0;
/// The dark fade at the top, as a share of the canvas height.
const TOP_FADE: f32 = 0.22;
/// The outline of a hollow note, in px at the keys.
const HOLLOW_BORDER: f32 = 4.0;
const BAR_LINE_Z: f32 = 0.12;
const BAR_LINE_ALPHA: f32 = 0.22;

/// The perspective of the road on this canvas.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Road {
    /// The line everything converges on.
    cx: f32,
    horizon: f32,
    /// The top of the keys.
    hit: f32,
    /// `z` per second.
    k: f32,
}

impl Road {
    /// Near the keys a note moves at `fall_speed` px a second, as when it falls.
    fn new(canvas: (f32, f32), keyboard: Rect, fall_speed: f32) -> Self {
        let horizon = -HORIZON * canvas.1;
        let hit = keyboard.y;
        let k = fall_speed.abs().max(1.0) / (PERSPECTIVE * (hit - horizon).max(1.0));
        Self {
            cx: keyboard.x + keyboard.w / 2.0,
            horizon,
            hit,
            k,
        }
    }

    fn scale(z: f32) -> f32 {
        1.0 / (1.0 + PERSPECTIVE * z.max(0.0))
    }

    /// Where the point `x` of the keys' line is at `z`.
    fn project(&self, x: f32, z: f32) -> Vec2 {
        let s = Self::scale(z);
        Vec2::new(
            self.cx + (x - self.cx) * s,
            self.horizon + (self.hit - self.horizon) * s,
        )
    }

    /// A stretch of the road's surface.
    fn strip(&self, x0: f32, x1: f32, z0: f32, z1: f32) -> [Vec2; 4] {
        [
            self.project(x0, z0),
            self.project(x1, z0),
            self.project(x1, z1),
            self.project(x0, z1),
        ]
    }

    /// Px at the keys as a length in `z` there.
    fn z_of_px(&self, px: f32) -> f32 {
        px / (PERSPECTIVE * (self.hit - self.horizon).max(1.0))
    }

    fn seconds_shown(&self) -> f32 {
        FAR_Z / self.k
    }

    /// The part of the road a note covers, `start` and `end` in seconds from now; `None` once
    /// it is over or while it is too far. A held note is cut at the keys.
    fn span(&self, start: f32, end: f32) -> Option<(f32, f32)> {
        let (from, to) = (start * self.k, end * self.k);
        if !(to > 0.0 && from < FAR_Z) {
            return None;
        }
        let near = from.max(0.0);
        let far = (to - self.z_of_px(NOTE_GAP))
            .max(near + MIN_DEPTH)
            .min(FAR_Z);
        Some((near, far.max(near)))
    }

    /// The faces of the box of a note on `key` from `z0` to `z1`.
    fn note_box(&self, key: &KeySpan, z0: f32, z1: f32) -> NoteBox {
        let (x0, x1) = (key.x, key.x + key.w - 1.0);
        let [a, b, c, d] = self.strip(x0, x1, z0, z1);
        let lift = (x1 - x0) * LIFT;
        let up = |p: Vec2, z: f32| Vec2::new(p.x, p.y - lift * Self::scale(z));
        let (ua, ub, uc, ud) = (up(a, z0), up(b, z0), up(c, z1), up(d, z1));
        // Only the side turned to the middle of the road is seen.
        let side = if a.x > self.cx {
            [a, d, ud, ua]
        } else {
            [b, c, uc, ub]
        };
        NoteBox {
            top: [ua, ub, uc, ud],
            front: [a, b, ub, ua],
            side,
        }
    }
}

#[derive(Clone, Copy, Debug)]
struct NoteBox {
    /// Near left, near right, far right, far left.
    top: [Vec2; 4],
    /// Bottom left, bottom right, top right, top left.
    front: [Vec2; 4],
    side: [Vec2; 4],
}

fn fade(from_z: f32) -> f32 {
    ((FAR_Z - from_z) / FADE_Z).clamp(0.0, 1.0)
}

struct Placed<'a> {
    note: &'a MidiNote,
    key: KeySpan,
    z0: f32,
    z1: f32,
    fade: f32,
}

/// The notes on the road, farthest first. At one distance the outer lanes come first and the
/// black keys last, so that what is nearer to the middle and on top covers the rest.
fn placed<'a>(
    road: &Road,
    now: f32,
    notes: impl Iterator<Item = &'a MidiNote>,
    key: impl Fn(u8) -> Option<KeySpan>,
) -> Vec<Placed<'a>> {
    let mut out: Vec<Placed> = notes
        .filter_map(|note| {
            let start = note.start.as_secs_f32() - now;
            let (z0, z1) = road.span(start, start + note.duration.as_secs_f32())?;
            Some(Placed {
                note,
                key: key(note.note)?,
                z0,
                z1,
                fade: fade(start * road.k),
            })
        })
        .collect();
    let off_centre = |k: &KeySpan| (k.x + k.w / 2.0 - road.cx).abs();
    out.sort_by(|a, b| {
        b.z0.total_cmp(&a.z0)
            .then(a.key.sharp.cmp(&b.key.sharp))
            .then(off_centre(&b.key).total_cmp(&off_centre(&a.key)))
    });
    out
}

fn shade(fill: [u8; 3], keep: f32) -> Color {
    let v = fill.map(|v| (f32::from(v) * keep).round() as u8);
    Color::from_rgba(v[0], v[1], v[2], 255)
}

fn draw_box(b: &NoteBox, look: &NoteLook, scale: f32) {
    // A side seen almost edge on would only leave spikes of anti-aliasing at its corners.
    if (b.side[1].x - b.side[0].x).abs() >= MIN_SIDE_W {
        draw_convex(&b.side, shade(look.fill, SIDE_SHADE));
    }
    draw_convex(&b.front, shade(look.fill, FRONT_SHADE));
    let fill = shade(look.fill, 1.0);
    if look.hollow {
        draw_convex(&b.top, c(theme().bg));
        draw_convex(&b.top, with_alpha(fill, 0.25));
        let width = (HOLLOW_BORDER * scale).max(1.5);
        for i in 0..4 {
            let (p, q) = (b.top[i], b.top[(i + 1) % 4]);
            draw_line(p.x, p.y, q.x, q.y, width, fill);
        }
    } else {
        draw_convex(&b.top, fill);
    }
}

/// The text style of a name on a note shrunk by `scale`; `None` once it would be smaller
/// than Caption.
fn name_style(scale: f32) -> Option<TextStyle> {
    let size = TextStyle::H3.spec().size * scale;
    [TextStyle::BodyStrong, TextStyle::Caption]
        .into_iter()
        .find(|s| s.spec().size <= size)
}

/// The name on the front part of the top face, on a tag where the face is narrower.
fn draw_name(name: &NoteName, b: &NoteBox, look: &NoteLook, scale: f32) {
    let Some(style) = name_style(scale) else {
        return;
    };
    let [left, right, ..] = b.top;
    let (cx, front) = ((left.x + right.x) / 2.0, left.y);
    let width = note_name_width(name, style);
    let line = style.spec().line_height;
    let baseline = front - line / 2.0 + style.spec().size * 0.36;
    let ink = |c: [u8; 3]| Color::from_rgba(c[0], c[1], c[2], 255);
    if width > right.x - left.x - 4.0 {
        draw_rounded_rectangle(
            cx - width / 2.0 - 3.0,
            front - line,
            width + 6.0,
            line,
            5.0,
            ink(look.fill),
        );
        draw_note_name(name, cx, baseline, style, ink(look.ink));
    } else if look.hollow {
        draw_note_name(name, cx, baseline, style, c(theme().text));
    } else {
        draw_note_name(name, cx, baseline, style, ink(look.ink));
    }
}

/// The road: a tint per octave, a line at each bar and the line the notes are played on.
fn draw_road(road: &Road, frame: &ViewFrame) {
    let pal = theme();
    let (left, right) = (frame.keyboard.x, frame.keyboard.right());
    draw_convex(&road.strip(left, right, 0.0, ROAD_Z), c(pal.surface));
    let mut edges = vec![left];
    edges.extend(
        frame
            .keys
            .iter()
            .filter(|k| k.note % 12 == 0 && k.x > left + 1.0)
            .map(|k| k.x),
    );
    edges.push(right);
    for octave in edges.windows(2).skip(1).step_by(2) {
        draw_convex(
            &road.strip(octave[0], octave[1], 0.0, ROAD_Z),
            c(pal.surface_raised),
        );
    }
    let now = frame.time();
    for z in bar_lines(road, frame, now) {
        draw_convex(
            &road.strip(left, right, z, z + BAR_LINE_Z),
            with_alpha(c(pal.text), BAR_LINE_ALPHA * fade(z)),
        );
    }
}

/// How far the bar lines ahead are.
fn bar_lines(road: &Road, frame: &ViewFrame, now: f32) -> Vec<f32> {
    let until = now + road.seconds_shown();
    // Each bar is at least a fraction of a second long; the cap ends a broken file's list.
    (frame.bars.bar_at(now)..)
        .take(256)
        .map(|bar| frame.bars.bar_range_secs(bar, bar).0)
        .take_while(|start| *start < until)
        .filter(|start| *start >= now)
        .map(|start| (start - now) * road.k)
        .collect()
}

pub(super) fn render(frame: &ViewFrame) {
    let road = Road::new(frame.canvas, frame.keyboard, frame.fall_speed());
    draw_road(&road, frame);
    let song = frame.song;
    let notes = placed(&road, frame.time(), song.drawn_notes(), |n| {
        frame.key(n).copied()
    });
    for p in &notes {
        let look = song.look_of(p.note);
        let shape = road.note_box(&p.key, p.z0, p.z1);
        with_opacity(song.opacity_of(p.note) * p.fade, || {
            let scale = Road::scale(p.z0);
            draw_box(&shape, &look, scale);
            if song.labels() {
                draw_name(&song.name_of(p.note.note), &shape, &look, scale);
            }
        });
    }
    let bg = c(theme().bg);
    let (w, h) = frame.canvas;
    draw_gradient_rect(
        Rect::new(0.0, 0.0, w, h * TOP_FADE),
        bg,
        with_alpha(bg, 0.0),
    );
    draw_line(
        frame.keyboard.x,
        road.hit - 1.0,
        frame.keyboard.right(),
        road.hit - 1.0,
        2.0,
        c(theme().border),
    );
}

pub(super) fn window_secs(frame: &ViewFrame) -> (f32, f32) {
    let road = Road::new(frame.canvas, frame.keyboard, frame.fall_speed());
    (0.0, road.seconds_shown())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    fn road() -> Road {
        Road::new(
            (1920.0, 1080.0),
            Rect::new(48.0, 844.0, 1824.0, 216.0),
            400.0,
        )
    }

    fn key(note: u8, x: f32, sharp: bool) -> KeySpan {
        KeySpan {
            note,
            x,
            w: if sharp { 20.0 } else { 35.0 },
            sharp,
        }
    }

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
    fn the_near_edge_meets_the_keys() {
        let road = road();
        for k in [key(21, 48.0, false), key(61, 900.0, true)] {
            let shape = road.note_box(&k, 0.0, 2.0);
            let [left, right, ..] = shape.front;
            assert!((left.x - k.x).abs() < 1e-3);
            assert!((right.x - (k.x + k.w - 1.0)).abs() < 1e-3);
            assert!((left.y - 844.0).abs() < 1e-3);
            // The top face is half a key width above.
            assert!((shape.top[0].y - (844.0 - (k.w - 1.0) / 2.0)).abs() < 1e-3);
        }
    }

    #[test]
    fn near_the_keys_a_note_moves_at_the_fall_speed() {
        let road = road();
        let at = |secs: f32| road.project(100.0, secs * road.k).y;
        let speed = (at(0.0) - at(0.001)) / 0.001;
        assert!((speed - 400.0).abs() < 1.0, "{speed}");
    }

    #[test]
    fn farther_is_higher_smaller_and_towards_the_middle() {
        let road = road();
        let mut last = road.project(100.0, 0.0);
        for i in 1..=80 {
            let p = road.project(100.0, i as f32);
            assert!(p.y < last.y, "{i}");
            assert!(p.x > last.x && p.x < road.cx, "{i}");
            assert!(p.y > road.horizon);
            last = p;
        }
    }

    #[test]
    fn past_and_far_notes_are_left_out_and_held_ones_cut_at_the_keys() {
        let road = road();
        assert_eq!(road.span(-5.0, -1.0), None);
        assert_eq!(road.span(1000.0, 1001.0), None);
        let (near, far) = road.span(-2.0, 1.0).unwrap();
        assert_eq!(near, 0.0);
        assert!(far > 0.0 && far < road.k);
        // A very long note ends with the road, a very short one still shows.
        assert_eq!(road.span(1.0, 10_000.0).unwrap().1, FAR_Z);
        let (near, far) = road.span(1.0, 1.0001).unwrap();
        assert!(far > near);
    }

    #[test]
    fn no_point_is_ever_not_a_number() {
        for speed in [0.0, -400.0, 100.0, 1000.0] {
            let road = Road::new(
                (1440.0, 1080.0),
                Rect::new(36.0, 844.0, 1368.0, 216.0),
                speed,
            );
            assert!(road.seconds_shown().is_finite());
            for (start, end) in [(-1e6, 1e6), (0.0, 0.0), (-3.0, 0.01), (2.0, 1e9)] {
                let Some((z0, z1)) = road.span(start, end) else {
                    continue;
                };
                let shape = road.note_box(&key(60, 700.0, false), z0, z1);
                for p in shape.top.iter().chain(&shape.front).chain(&shape.side) {
                    assert!(p.x.is_finite() && p.y.is_finite(), "{start} {end} {speed}");
                }
            }
            assert!(road.project(0.0, -10.0).y.is_finite());
        }
    }

    #[test]
    fn notes_are_drawn_far_to_near_with_black_keys_over_white() {
        let road = road();
        let notes = [
            note(60, 1.0, 0.5),
            note(61, 3.0, 0.5),
            note(62, 3.0, 0.5),
            note(64, 2.0, 0.5),
            note(65, 100.0, 0.5),
        ];
        let order: Vec<u8> = placed(&road, 0.0, notes.iter(), |n| {
            Some(key(n, f32::from(n) * 30.0 - 900.0, n == 61))
        })
        .iter()
        .map(|p| p.note.note)
        .collect();
        assert_eq!(order, [62, 61, 64, 60]);
    }

    #[test]
    fn the_side_face_looks_to_the_middle() {
        let road = road();
        let left = road.note_box(&key(40, 200.0, false), 1.0, 3.0);
        assert!(
            left.side[0].x == left.front[1].x,
            "a left lane shows its right side"
        );
        let right = road.note_box(&key(90, 1600.0, false), 1.0, 3.0);
        assert!(right.side[0].x == right.front[0].x);
    }

    #[test]
    fn far_notes_fade_and_small_names_are_not_written() {
        assert_eq!(fade(0.0), 1.0);
        assert_eq!(fade(FAR_Z - FADE_Z / 2.0), 0.5);
        assert_eq!(fade(FAR_Z + 1.0), 0.0);
        assert_eq!(name_style(1.0), Some(TextStyle::BodyStrong));
        assert_eq!(name_style(Road::scale(20.0)), None);
    }
}
