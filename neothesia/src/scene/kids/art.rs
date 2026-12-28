//! The drawings of kids mode: the note characters and the pictures, built from polygons so
//! that they can tilt and show no seams.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use kids_pack::{Activity, Picture};

use crate::gfx::{Color, Vec2, draw_convex, draw_line, draw_rounded_rectangle, draw_triangles};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use neothesia_core::design::studio::NOTE_PALETTE;

/// The mockup's unit: 1 cqw of a 1920 wide stage.
pub const CQW: f32 = 19.2;
/// Width of a character at scale 1.
pub const BODY_W: f32 = 146.0;
/// Heights of the characters, low notes tall.
const HEIGHTS: [f32; 8] = [17.0, 16.0, 15.0, 14.0, 13.0, 12.0, 11.0, 10.0];
/// The tallest character at scale 1, crest included (its crest rises 3.5 cqw above the head).
pub const TALLEST_WITH_CREST: f32 = HEIGHTS[0] * CQW + 3.5 * CQW;

/// Door and picture colours of the mockup; they are art, the same in every theme.
pub const NIGHT_BLUE: Color = Color::from_hex(0x25365C);
pub const PLUM: Color = Color::from_hex(0x4A2740);
pub const PINE: Color = Color::from_hex(0x1F4A46);
pub const MEADOW: Color = Color::from_hex(0x2F6B45);
pub const DUSK: Color = Color::from_hex(0x4A3A78);
pub const CREAM: Color = Color::from_hex(0xF2F0EC);
/// The black keys of the editor's keyboard, and one of them pressed.
pub const EBONY: Color = Color::from_hex(0x25252A);
pub const EBONY_LIT: Color = Color::from_hex(0x3A3A41);
/// The door of the learning path.
pub const BROWN: Color = Color::from_hex(0x6B3A1E);
/// The path between the stones, a phase not current, a dot not yet played, and the icon of
/// a closed stone.
pub const TRAIL: Color = Color::from_hex(0x4A4A53);
pub const PHASE_OFF: Color = Color::from_hex(0x6B6B74);
pub const DOT_GREY: Color = Color::from_hex(0x8A8A94);
pub const CLOSED_INK: Color = Color::from_hex(0xC2BFB8);

pub fn height(i: usize) -> f32 {
    HEIGHTS[i] * CQW
}

/// The colour of character `i` (the high C is amber like the low one).
pub fn note_color(i: usize) -> Color {
    c(NOTE_PALETTE[i % 7])
}

/// `color` at `alpha` over `bg`, as an opaque colour: overlapping shapes then fade as one.
pub fn tint(color: Color, alpha: f32, bg: Color) -> Color {
    let mix = |a: f32, b: f32| b + (a - b) * alpha;
    Color::new(
        mix(color.r, bg.r),
        mix(color.g, bg.g),
        mix(color.b, bg.b),
        1.0,
    )
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Face {
    pub awake: bool,
    pub singing: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct Character {
    pub i: usize,
    /// Centre.
    pub x: f32,
    pub feet_y: f32,
    /// Height at scale 1, crest included.
    pub tall: f32,
    pub scale: f32,
    pub face: Face,
    pub alpha: f32,
    /// What it stands against, for `alpha`.
    pub bg: Color,
    /// Radians, clockwise around its middle.
    pub tilt: f32,
}

impl Character {
    pub fn standing(i: usize, x: f32, feet_y: f32, bg: Color) -> Self {
        Self {
            i,
            x,
            feet_y,
            tall: height(i),
            scale: 1.0,
            face: Face {
                awake: true,
                singing: false,
            },
            alpha: 1.0,
            bg,
            tilt: 0.0,
        }
    }
}

// ------------------------------------------------------------------------------- geometry

fn pt(x: f32, y: f32) -> Vec2 {
    Vec2::new(x, y)
}

/// Maps drawing units to the canvas, with a turn around `pivot`.
#[derive(Clone, Copy)]
struct Space {
    origin: Vec2,
    unit: f32,
    pivot: Vec2,
    sin: f32,
    cos: f32,
}

impl Space {
    fn new(origin: Vec2, unit: f32) -> Self {
        Self {
            origin,
            unit,
            pivot: pt(0.0, 0.0),
            sin: 0.0,
            cos: 1.0,
        }
    }

    fn turned(mut self, angle: f32, pivot: Vec2) -> Self {
        (self.sin, self.cos) = angle.sin_cos();
        self.pivot = pivot;
        self
    }

    fn at(&self, p: Vec2) -> Vec2 {
        let x = self.origin.x + p.x * self.unit - self.pivot.x;
        let y = self.origin.y + p.y * self.unit - self.pivot.y;
        pt(
            self.pivot.x + x * self.cos - y * self.sin,
            self.pivot.y + x * self.sin + y * self.cos,
        )
    }

    fn map(&self, points: &[Vec2]) -> Vec<Vec2> {
        points.iter().map(|&p| self.at(p)).collect()
    }

    fn convex(&self, points: &[Vec2], color: Color) {
        draw_convex(&self.map(points), color);
    }

    /// A shape that may be concave.
    fn polygon(&self, points: &[Vec2], color: Color) {
        let points = self.map(points);
        draw_triangles(&points, &triangulate(&points), color);
        for (i, a) in points.iter().enumerate() {
            let b = points[(i + 1) % points.len()];
            draw_line(a.x, a.y, b.x, b.y, 1.2, color);
        }
    }

    /// A line with round ends and joints, `width` in drawing units.
    fn stroke(&self, points: &[Vec2], width: f32, color: Color) {
        let points = self.map(points);
        let w = width * self.unit;
        for pair in points.windows(2) {
            draw_line(pair[0].x, pair[0].y, pair[1].x, pair[1].y, w, color);
        }
        for p in &points {
            draw_convex(&ellipse(*p, w / 2.0), color);
        }
    }

    fn disc(&self, x: f32, y: f32, r: f32, color: Color) {
        self.convex(&ellipse(pt(x, y), r), color);
    }
}

fn ellipse(centre: Vec2, r: f32) -> Vec<Vec2> {
    arc_around(centre, r, 0.0, TAU * 47.0 / 48.0, 47)
}

fn arc_around(centre: Vec2, r: f32, from: f32, sweep: f32, segments: usize) -> Vec<Vec2> {
    (0..=segments)
        .map(|k| {
            let a = from + sweep * k as f32 / segments as f32;
            pt(centre.x + r * a.cos(), centre.y + r * a.sin())
        })
        .collect()
}

/// A rounded rectangle, clockwise; radii are top left, top right, bottom right, bottom left.
pub fn rounded(x: f32, y: f32, w: f32, h: f32, radii: [f32; 4]) -> Vec<Vec2> {
    let [tl, tr, br, bl] = radii;
    let mut out = arc_around(pt(x + tl, y + tl), tl, PI, FRAC_PI_2, 16);
    out.extend(arc_around(
        pt(x + w - tr, y + tr),
        tr,
        -FRAC_PI_2,
        FRAC_PI_2,
        16,
    ));
    out.extend(arc_around(
        pt(x + w - br, y + h - br),
        br,
        0.0,
        FRAC_PI_2,
        12,
    ));
    out.extend(arc_around(
        pt(x + bl, y + h - bl),
        bl,
        FRAC_PI_2,
        FRAC_PI_2,
        12,
    ));
    out
}

/// The points of an SVG circular arc (`A r r 0 large sweep to`) after `from`.
fn svg_arc(from: Vec2, to: Vec2, r: f32, large: bool, sweep: bool) -> Vec<Vec2> {
    let (dx, dy) = ((from.x - to.x) / 2.0, (from.y - to.y) / 2.0);
    let d2 = dx * dx + dy * dy;
    let r = r.max(d2.sqrt());
    let sign = if large == sweep { -1.0 } else { 1.0 };
    let k = sign * ((r * r - d2).max(0.0) / d2).sqrt();
    let centre = pt(
        (from.x + to.x) / 2.0 + k * dy,
        (from.y + to.y) / 2.0 - k * dx,
    );
    let start = (from.y - centre.y).atan2(from.x - centre.x);
    let mut turn = (to.y - centre.y).atan2(to.x - centre.x) - start;
    if sweep && turn < 0.0 {
        turn += TAU;
    } else if !sweep && turn > 0.0 {
        turn -= TAU;
    }
    let mut points = arc_around(centre, r, start, turn, 48);
    points.remove(0);
    points
}

/// The points of a cubic curve after `from`.
fn cubic(from: Vec2, a: Vec2, b: Vec2, to: Vec2) -> Vec<Vec2> {
    (1..=14)
        .map(|k| {
            let t = k as f32 / 14.0;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            pt(
                w[0] * from.x + w[1] * a.x + w[2] * b.x + w[3] * to.x,
                w[0] * from.y + w[1] * a.y + w[2] * b.y + w[3] * to.y,
            )
        })
        .collect()
}

/// A quadratic curve from `from` to `to` pulled towards `by`, both ends included.
fn curve(from: Vec2, by: Vec2, to: Vec2) -> Vec<Vec2> {
    (0..=10)
        .map(|k| {
            let t = k as f32 / 10.0;
            let u = 1.0 - t;
            pt(
                u * u * from.x + 2.0 * u * t * by.x + t * t * to.x,
                u * u * from.y + 2.0 * u * t * by.y + t * t * to.y,
            )
        })
        .collect()
}

fn area2(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

/// Ear clipping of a simple polygon, in either winding.
fn triangulate(points: &[Vec2]) -> Vec<[u32; 3]> {
    let mut left: Vec<usize> = Vec::with_capacity(points.len());
    for i in 0..points.len() {
        let prev = points[(i + points.len() - 1) % points.len()];
        if (points[i].x - prev.x).abs() + (points[i].y - prev.y).abs() > 0.01 {
            left.push(i);
        }
    }
    let total: f32 = (0..left.len())
        .map(|i| {
            let (a, b) = (points[left[i]], points[left[(i + 1) % left.len()]]);
            a.x * b.y - b.x * a.y
        })
        .sum();
    let turn = total.signum();
    let mut out = Vec::new();
    while left.len() > 3 {
        let n = left.len();
        let ear = (0..n).find(|&i| {
            let [ia, ib, ic] = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            let (a, b, c) = (points[ia], points[ib], points[ic]);
            area2(a, b, c) * turn > 0.0
                && left.iter().all(|&j| {
                    let p = points[j];
                    [ia, ib, ic].contains(&j)
                        || area2(a, b, p) * turn < 0.0
                        || area2(b, c, p) * turn < 0.0
                        || area2(c, a, p) * turn < 0.0
                })
        });
        // A degenerate corner has no ear: drop a point and go on.
        let i = ear.unwrap_or(0);
        if ear.is_some() {
            let [a, b, c] = [left[(i + n - 1) % n], left[i], left[(i + 1) % n]];
            out.push([a as u32, b as u32, c as u32]);
        }
        left.remove(i);
    }
    if let [a, b, c] = left[..] {
        out.push([a as u32, b as u32, c as u32]);
    }
    out
}

// ------------------------------------------------------------------------------ characters

/// What grows on top, in the mockup's 70 x 32 box. Each crest reaches down into the body.
fn crest(space: &Space, i: usize, color: Color) {
    match i {
        // Round ears.
        0 | 7 => {
            space.disc(18.0, 19.0, 11.0, color);
            space.disc(52.0, 19.0, 11.0, color);
        }
        // Antenna.
        1 => {
            space.convex(&rounded(33.0, 13.0, 4.0, 22.0, [0.0; 4]), color);
            space.disc(35.0, 9.0, 7.0, color);
        }
        // Pointed ears.
        2 => {
            let left = [
                (8.0, 30.0),
                (14.0, 6.0),
                (32.0, 26.0),
                (30.0, 37.0),
                (10.0, 38.0),
            ];
            space.convex(&left.map(|(x, y)| pt(x, y)), color);
            let right = [
                (38.0, 26.0),
                (56.0, 6.0),
                (62.0, 30.0),
                (60.0, 38.0),
                (40.0, 37.0),
            ];
            space.convex(&right.map(|(x, y)| pt(x, y)), color);
            space.convex(&rounded(30.0, 26.5, 10.0, 9.0, [0.0; 4]), color);
        }
        // Spikes.
        3 => {
            let spikes = [
                (17.0, 30.0),
                (22.0, 10.0),
                (30.0, 22.0),
                (35.0, 4.0),
                (40.0, 22.0),
                (48.0, 10.0),
                (53.0, 30.0),
                (52.0, 34.0),
                (18.0, 34.0),
            ];
            space.polygon(&spikes.map(|(x, y)| pt(x, y)), color);
        }
        // Cone.
        4 => {
            let cone = [
                (20.0, 30.0),
                (35.0, 2.0),
                (50.0, 30.0),
                (49.0, 34.0),
                (21.0, 34.0),
            ];
            space.convex(&cone.map(|(x, y)| pt(x, y)), color);
        }
        // Two leaves on a stem.
        5 => {
            space.convex(&rounded(33.0, 16.0, 4.0, 18.0, [0.0; 4]), color);
            let join = pt(35.0, 16.0);
            let mut left = vec![pt(35.0, 18.0)];
            left.extend(cubic(
                pt(35.0, 18.0),
                pt(18.0, 18.0),
                pt(14.0, 8.0),
                pt(14.0, 4.0),
            ));
            left.extend(cubic(pt(14.0, 4.0), pt(28.0, 4.0), pt(34.0, 10.0), join));
            space.polygon(&left, color);
            let mut right = vec![join];
            right.extend(cubic(join, pt(36.0, 10.0), pt(42.0, 4.0), pt(56.0, 4.0)));
            right.extend(cubic(
                pt(56.0, 4.0),
                pt(56.0, 8.0),
                pt(52.0, 18.0),
                pt(35.0, 18.0),
            ));
            right.pop();
            space.polygon(&right, color);
        }
        // Bow, with a knot that holds it on.
        _ => {
            space.convex(&[pt(35.0, 20.0), pt(12.0, 32.0), pt(12.0, 8.0)], color);
            space.convex(&[pt(35.0, 20.0), pt(58.0, 8.0), pt(58.0, 32.0)], color);
            space.disc(35.0, 20.0, 6.0, color);
            space.convex(&rounded(31.0, 20.0, 8.0, 14.0, [0.0; 4]), color);
        }
    }
}

/// Character `i`, its feet at `feet_y`.
pub fn character(ch: &Character) {
    let s = ch.scale;
    let (w, h) = (BODY_W * s, ch.tall * s);
    let (left, top) = (ch.x - w / 2.0, ch.feet_y - h);
    let pivot = pt(ch.x, ch.feet_y - h / 2.0);
    let color = tint(note_color(ch.i), ch.alpha, ch.bg);
    let ink = tint(c(theme().on_accent), ch.alpha, ch.bg);
    let unit = w / 70.0;

    crest(
        &Space::new(pt(left, top), unit).turned(ch.tilt, pivot),
        ch.i,
        color,
    );

    let body_top = top + 59.5 * s;
    let canvas = Space::new(pt(0.0, 0.0), 1.0).turned(ch.tilt, pivot);
    let radii = [50.0 * s, 50.0 * s, 23.0 * s, 23.0 * s];
    canvas.convex(
        &rounded(left, body_top, w, ch.feet_y - body_top, radii),
        color,
    );

    let face = Space::new(pt(left, body_top + 19.2 * s), unit).turned(ch.tilt, pivot);
    if ch.face.awake {
        face.disc(22.0, 12.0, 5.0, ink);
        face.disc(48.0, 12.0, 5.0, ink);
    } else {
        face.stroke(
            &curve(pt(15.0, 12.0), pt(22.0, 18.0), pt(29.0, 12.0)),
            4.0,
            ink,
        );
        face.stroke(
            &curve(pt(41.0, 12.0), pt(48.0, 18.0), pt(55.0, 12.0)),
            4.0,
            ink,
        );
    }
    if ch.face.singing {
        face.disc(35.0, 27.0, 6.5, ink);
    } else {
        face.stroke(
            &curve(pt(27.0, 25.0), pt(35.0, 33.0), pt(43.0, 25.0)),
            4.0,
            ink,
        );
    }
}

// -------------------------------------------------------------------------------- pictures

/// A space for a picture drawn in a 100 x 100 box, `size` wide at `x`, `y`.
fn picture(x: f32, y: f32, size: f32) -> Space {
    Space::new(pt(x, y), size / 100.0)
}

/// The door of the added games and courses.
pub const VIOLET: Color = Color::from_hex(0x4B3F8F);

/// The colours of a pack's picture: (the tile behind it, the drawing).
pub fn picture_colors(which: Picture) -> (Color, Color) {
    let (bg, ink) = match which {
        Picture::Moon => (0x4A3A78, 0xF2F0EC),
        Picture::Star => (0x2F6B45, 0xF2A93B),
        Picture::Bell => (0x6B3A1E, 0xF2A93B),
        Picture::Boat => (0x25365C, 0x7AA7FF),
        Picture::House => (0x4A2740, 0xFF8FB1),
        Picture::Heart => (0x5C2A2E, 0xFF7A59),
        Picture::Fish => (0x1C3D57, 0x4FD1C5),
        Picture::Tree => (0x1F4A46, 0xB8E05A),
    };
    (Color::from_hex(bg), Color::from_hex(ink))
}

/// A pack's picture in `color`, as large as fits in the middle of `rect`.
pub fn draw_picture(rect: Rect, which: Picture, color: Color) {
    let size = rect.w.min(rect.h);
    let space = picture(
        rect.x + (rect.w - size) / 2.0,
        rect.y + (rect.h - size) / 2.0,
        size,
    );
    let fill = |points: &[(f32, f32)]| {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| pt(x, y)).collect();
        space.polygon(&points, color);
    };
    match which {
        Picture::Moon => {
            let (top, tip) = (pt(58.0, 14.0), pt(84.0, 64.0));
            let mut outline = vec![top];
            outline.extend(svg_arc(top, tip, 38.0, true, false));
            outline.extend(svg_arc(tip, top, 31.0, false, true));
            outline.pop();
            space.polygon(&outline, color);
        }
        Picture::Star => fill(&[
            (50.0, 8.0),
            (63.0, 35.0),
            (93.0, 39.0),
            (71.0, 60.0),
            (77.0, 90.0),
            (50.0, 75.0),
            (23.0, 90.0),
            (29.0, 60.0),
            (7.0, 39.0),
            (37.0, 35.0),
        ]),
        Picture::Bell => {
            let mut body = vec![pt(50.0, 12.0)];
            body.extend(svg_arc(pt(50.0, 12.0), pt(76.0, 38.0), 26.0, false, true));
            body.extend([pt(76.0, 60.0), pt(86.0, 74.0), pt(14.0, 74.0)]);
            body.extend([pt(24.0, 60.0), pt(24.0, 38.0)]);
            body.extend(svg_arc(pt(24.0, 38.0), pt(50.0, 12.0), 26.0, false, true));
            body.pop();
            space.polygon(&body, color);
            let mut clapper = vec![pt(40.0, 80.0), pt(60.0, 80.0)];
            clapper.extend(svg_arc(pt(60.0, 80.0), pt(40.0, 80.0), 10.0, false, true));
            clapper.pop();
            space.polygon(&clapper, color);
        }
        Picture::Boat => {
            fill(&[(46.0, 10.0), (46.0, 58.0), (14.0, 58.0)]);
            fill(&[(54.0, 22.0), (82.0, 58.0), (54.0, 58.0)]);
            fill(&[(10.0, 66.0), (90.0, 66.0), (76.0, 88.0), (24.0, 88.0)]);
        }
        Picture::House => fill(&[
            (50.0, 12.0),
            (90.0, 46.0),
            (78.0, 46.0),
            (78.0, 86.0),
            (58.0, 86.0),
            (58.0, 62.0),
            (42.0, 62.0),
            (42.0, 86.0),
            (22.0, 86.0),
            (22.0, 46.0),
            (10.0, 46.0),
        ]),
        Picture::Heart => {
            let mut outline = vec![pt(50.0, 86.0)];
            outline.extend(cubic(
                pt(50.0, 86.0),
                pt(10.0, 58.0),
                pt(10.0, 20.0),
                pt(34.0, 20.0),
            ));
            outline.extend(&curve(pt(34.0, 20.0), pt(46.0, 20.0), pt(50.0, 32.0))[1..]);
            outline.extend(&curve(pt(50.0, 32.0), pt(54.0, 20.0), pt(66.0, 20.0))[1..]);
            outline.extend(cubic(
                pt(66.0, 20.0),
                pt(90.0, 20.0),
                pt(90.0, 58.0),
                pt(50.0, 86.0),
            ));
            outline.pop();
            space.polygon(&outline, color);
        }
        // The tail apart from the body: they only touch at a point.
        Picture::Fish => {
            let mut body = curve(pt(12.0, 50.0), pt(42.0, 14.0), pt(70.0, 50.0));
            body.extend(&curve(pt(70.0, 50.0), pt(42.0, 86.0), pt(12.0, 50.0))[1..]);
            body.pop();
            space.polygon(&body, color);
            fill(&[(68.0, 50.0), (90.0, 30.0), (90.0, 70.0)]);
        }
        Picture::Tree => fill(&[
            (50.0, 8.0),
            (78.0, 44.0),
            (66.0, 44.0),
            (86.0, 70.0),
            (58.0, 70.0),
            (58.0, 90.0),
            (42.0, 90.0),
            (42.0, 70.0),
            (14.0, 70.0),
            (34.0, 44.0),
            (22.0, 44.0),
        ]),
    }
}

/// The pictures on the door of the added packs: a boat, a bell, a heart and a gift box.
pub fn door_gift(door: Rect) {
    let unit = door.w / 240.0;
    let at = |x: f32, y: f32, size: f32| {
        Rect::new(
            door.x + x * unit,
            door.y + y * unit,
            size * unit,
            size * unit,
        )
    };
    draw_picture(at(24.0, 26.0, 78.0), Picture::Boat, note_color(1));
    draw_picture(at(138.0, 62.0, 78.0), Picture::Bell, note_color(0));
    draw_picture(at(66.0, 112.0, 70.0), Picture::Heart, note_color(6));
    let (w, h) = (170.0 * unit, 119.0 * unit);
    let gift = Space::new(
        pt(door.x + (door.w - w) / 2.0, door.bottom() - 20.0 * unit - h),
        w / 200.0,
    );
    let lilac = note_color(4);
    for (x, y, w, h, color) in [
        (4.0, 8.0, 192.0, 36.0, lilac),
        (16.0, 52.0, 168.0, 84.0, lilac),
        (84.0, 8.0, 32.0, 36.0, CREAM),
        (84.0, 52.0, 32.0, 84.0, CREAM),
    ] {
        gift.convex(&rounded(x, y, w, h, [0.0; 4]), color);
    }
}

/// The colour of the stone at this place on a path.
pub fn stone_color(i: usize) -> Color {
    note_color(i % 8)
}

/// What a stone of a pack holds, `size` wide around `x`, `y`: two bars to tell who sang,
/// closed eyes to wake, else up to six dots that follow the notes (a plus when there is
/// none yet).
pub fn pack_stone_icon(activity: Activity, notes: &[u8], x: f32, y: f32, size: f32, color: Color) {
    let space = picture(x - size / 2.0, y - size / 2.0, size);
    match activity {
        Activity::Ear => stone_icon(0, x, y, size, color),
        Activity::Wake => {
            for (from, by, to) in [
                ((14.0, 42.0), (27.0, 56.0), (40.0, 42.0)),
                ((60.0, 42.0), (73.0, 56.0), (86.0, 42.0)),
                ((36.0, 68.0), (50.0, 80.0), (64.0, 68.0)),
            ] {
                let eye = curve(pt(from.0, from.1), pt(by.0, by.1), pt(to.0, to.1));
                space.stroke(&eye, 8.0, color);
            }
        }
        Activity::Learn | Activity::Light => {
            let notes = &notes[..notes.len().min(6)];
            if notes.is_empty() {
                space.stroke(&quad([(50.0, 32.0), (50.0, 68.0)]), 8.0, color);
                space.stroke(&quad([(32.0, 50.0), (68.0, 50.0)]), 8.0, color);
            }
            for (i, &note) in notes.iter().enumerate() {
                let x = match notes.len() {
                    1 => 50.0,
                    n => 14.0 + i as f32 * 72.0 / (n - 1) as f32,
                };
                space.disc(x, 78.0 - f32::from(note) * 8.0, 6.5, color);
            }
        }
    }
}

/// The tile of a pack: its colour and its picture.
pub fn pack_tile(rect: Rect, which: Picture, radius: f32) {
    let (bg, ink) = picture_colors(which);
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius, bg);
    let side = rect.w.min(rect.h) * 0.58;
    draw_picture(rect.centered(side, side), which, ink);
}

/// Au clair de la lune: a crescent.
pub fn moon(x: f32, y: f32, size: f32) {
    let (top, tip) = (pt(62.0, 10.0), pt(90.0, 66.0));
    let mut outline = vec![top];
    outline.extend(svg_arc(top, tip, 42.0, true, false));
    outline.extend(svg_arc(tip, top, 34.0, false, true));
    outline.pop();
    picture(x, y, size).polygon(&outline, CREAM);
}

pub fn star(x: f32, y: f32, size: f32) {
    let outline = [
        (50.0, 10.0),
        (62.0, 36.0),
        (90.0, 39.0),
        (69.0, 58.0),
        (75.0, 86.0),
        (50.0, 72.0),
        (25.0, 86.0),
        (31.0, 58.0),
        (10.0, 39.0),
        (38.0, 36.0),
    ]
    .map(|(x, y)| pt(x, y));
    let space = picture(x, y, size);
    space.polygon(&outline, CREAM);
    let mut closed = outline.to_vec();
    closed.push(outline[0]);
    space.stroke(&closed, 6.0, CREAM);
}

/// Mary's lamb.
pub fn sheep(x: f32, y: f32, size: f32) {
    let space = picture(x, y, size);
    let ink = c(theme().on_accent);
    space.stroke(&[pt(34.0, 66.0), pt(34.0, 90.0)], 8.0, ink);
    space.stroke(&[pt(62.0, 66.0), pt(62.0, 90.0)], 8.0, ink);
    for (cx, cy, r) in [
        (32.0, 50.0, 18.0),
        (48.0, 40.0, 19.0),
        (64.0, 50.0, 18.0),
        (48.0, 60.0, 19.0),
    ] {
        space.disc(cx, cy, r, CREAM);
    }
    space.convex(&rounded(66.0, 26.0, 24.0, 32.0, [12.0; 4]), ink);
    space.disc(78.0, 38.0, 3.0, CREAM);
}

// --------------------------------------------------------------------------- learning path

fn quad(p: [(f32, f32); 2]) -> [Vec2; 2] {
    p.map(|(x, y)| pt(x, y))
}

/// Round dots every `period` along `points`, as a dashed SVG line with round ends.
pub fn dotted(points: &[Vec2], period: f32, radius: f32, color: Color) {
    let mut next = 0.0;
    let mut gone = 0.0;
    for pair in points.windows(2) {
        let (dx, dy) = (pair[1].x - pair[0].x, pair[1].y - pair[0].y);
        let len = dx.hypot(dy);
        while len > 0.0 && next <= gone + len {
            let t = (next - gone) / len;
            let p = pt(pair[0].x + dx * t, pair[0].y + dy * t);
            draw_convex(&ellipse(p, radius), color);
            next += period;
        }
        gone += len;
    }
}

/// Where the path between the stones runs, on the 1920 x 1080 stage.
pub fn stone_path() -> Vec<Vec2> {
    let mut out = vec![pt(130.0, 420.0)];
    // Each segment's two controls and end, in the mockup's 1000 x 562 box.
    let segments = [
        [(210.0, 420.0), (200.0, 250.0), (290.0, 250.0)],
        [(380.0, 250.0), (390.0, 420.0), (470.0, 420.0)],
        [(550.0, 420.0), (560.0, 230.0), (640.0, 230.0)],
        [(720.0, 230.0), (730.0, 400.0), (800.0, 400.0)],
        [(870.0, 400.0), (870.0, 300.0), (870.0, 200.0)],
    ];
    for [a, b, to] in segments {
        let from = *out.last().expect("a start");
        out.extend(cubic(from, pt(a.0, a.1), pt(b.0, b.1), pt(to.0, to.1)));
    }
    out.into_iter()
        .map(|p| pt(p.x * 1.92, p.y * 1.92))
        .collect()
}

/// The path and the star drawn on the fourth door, `unit` px for each of its 210 x 300.
pub fn door_path(x: f32, y: f32, unit: f32) {
    let space = Space::new(pt(x, y), unit);
    let mut line = vec![pt(30.0, 262.0)];
    line.extend(cubic(
        pt(30.0, 262.0),
        pt(90.0, 262.0),
        pt(60.0, 190.0),
        pt(110.0, 180.0),
    ));
    line.extend(cubic(
        pt(110.0, 180.0),
        pt(160.0, 170.0),
        pt(190.0, 150.0),
        pt(170.0, 100.0),
    ));
    dotted(&space.map(&line), 25.0 * unit, 4.8 * unit, CREAM);
    let star = [
        (168.0, 26.0),
        (177.0, 45.0),
        (198.0, 48.0),
        (183.0, 62.0),
        (187.0, 83.0),
        (168.0, 73.0),
        (149.0, 83.0),
        (153.0, 62.0),
        (138.0, 48.0),
        (159.0, 45.0),
    ]
    .map(|(x, y)| pt(x, y));
    space.polygon(&star, c(theme().accent));
}

/// What a stone teaches, `size` wide around `x`, `y`.
pub fn stone_icon(stone: usize, x: f32, y: f32, size: f32, color: Color) {
    let space = picture(x - size / 2.0, y - size / 2.0, size);
    let dots = |at: &[(f32, f32)]| {
        for &(x, y) in at {
            space.disc(x, y, 6.5, color);
        }
    };
    match stone {
        // A tall one and a small one.
        0 => {
            space.stroke(&quad([(30.0, 88.0), (30.0, 30.0)]), 13.0, color);
            space.stroke(&quad([(68.0, 88.0), (68.0, 62.0)]), 13.0, color);
        }
        1 => dots(&[(50.0, 50.0)]),
        2 => dots(&[(20.0, 72.0), (50.0, 50.0), (80.0, 28.0)]),
        3 => dots(&[(14.0, 60.0), (38.0, 60.0), (62.0, 40.0), (86.0, 22.0)]),
        4 => dots(&[(14.0, 60.0), (38.0, 22.0), (62.0, 40.0), (86.0, 60.0)]),
        // Au clair de la lune.
        _ => {
            let (top, tip) = (pt(58.0, 14.0), pt(84.0, 64.0));
            let mut outline = vec![top];
            outline.extend(svg_arc(top, tip, 38.0, true, false));
            outline.extend(svg_arc(tip, top, 31.0, false, true));
            outline.pop();
            space.polygon(&outline, color);
            outline.push(top);
            space.stroke(&outline, 6.0, color);
        }
    }
}

/// The three phases of a lesson, as icons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PhaseIcon {
    Ear,
    Bulb,
    Star,
}

/// A phase's icon in dark ink, `size` wide around `x`, `y`.
pub fn phase_icon(icon: PhaseIcon, x: f32, y: f32, size: f32) {
    phase_icon_in(icon, x, y, size, c(theme().on_accent));
}

/// [`phase_icon`] in the colour `ink`.
pub fn phase_icon_in(icon: PhaseIcon, x: f32, y: f32, size: f32, ink: Color) {
    let space = Space::new(pt(x - size / 2.0, y - size / 2.0), size / 24.0);
    let line = |points: &[Vec2]| space.stroke(points, 2.4, ink);
    match icon {
        PhaseIcon::Ear => {
            let mut outer = vec![pt(7.0, 9.0)];
            outer.extend(svg_arc(pt(7.0, 9.0), pt(17.0, 9.0), 5.0, false, true));
            outer.extend(cubic(
                pt(17.0, 9.0),
                pt(17.0, 13.0),
                pt(13.0, 13.0),
                pt(13.0, 17.0),
            ));
            outer.extend(svg_arc(pt(13.0, 17.0), pt(7.5, 18.5), 3.0, false, true));
            line(&outer);
            let mut inner = vec![pt(10.0, 9.0)];
            inner.extend(svg_arc(pt(10.0, 9.0), pt(14.0, 9.0), 2.0, false, true));
            line(&inner);
        }
        PhaseIcon::Bulb => {
            line(&quad([(9.0, 18.0), (15.0, 18.0)]));
            line(&quad([(10.0, 21.0), (14.0, 21.0)]));
            let mut glass = vec![pt(12.0, 3.0)];
            glass.extend(svg_arc(pt(12.0, 3.0), pt(8.5, 13.8), 6.0, false, false));
            glass.extend([pt(8.5, 15.0), pt(15.5, 15.0), pt(15.5, 13.8)]);
            glass.extend(svg_arc(pt(15.5, 13.8), pt(12.0, 3.0), 6.0, false, false));
            line(&glass);
        }
        PhaseIcon::Star => {
            let star = [
                (12.0, 3.0),
                (14.7, 8.8),
                (21.0, 9.5),
                (16.3, 13.8),
                (17.6, 20.0),
                (12.0, 17.0),
                (6.4, 20.0),
                (7.7, 13.8),
                (3.0, 9.5),
                (9.3, 8.8),
                (12.0, 3.0),
            ];
            line(&star.map(|(x, y)| pt(x, y)));
        }
    }
}

/// The amber star of a stone played alone, filling `x`, `y`, `size`, edged with `bg`.
pub fn award_star(x: f32, y: f32, size: f32, bg: Color) {
    let space = Space::new(pt(x, y), size / 24.0);
    let outline = [
        (12.0, 2.0),
        (15.0, 8.5),
        (22.0, 9.3),
        (16.8, 14.1),
        (18.3, 21.1),
        (12.0, 17.6),
        (5.7, 21.0),
        (7.2, 14.0),
        (2.0, 9.3),
        (9.0, 8.5),
    ]
    .map(|(x, y)| pt(x, y));
    space.polygon(&outline, c(theme().accent));
    let mut closed = outline.to_vec();
    closed.push(outline[0]);
    space.stroke(&closed, 1.5, bg);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covered(points: &[Vec2]) -> (f32, f32) {
        let whole: f32 = (0..points.len())
            .map(|i| {
                let (a, b) = (points[i], points[(i + 1) % points.len()]);
                a.x * b.y - b.x * a.y
            })
            .sum();
        let parts: f32 = triangulate(points)
            .iter()
            .map(|t| {
                let [a, b, c] = t.map(|i| points[i as usize]);
                area2(a, b, c).abs()
            })
            .sum();
        (whole.abs(), parts)
    }

    #[test]
    fn concave_shapes_are_triangulated_whole_in_either_winding() {
        let (top, tip) = (pt(62.0, 10.0), pt(90.0, 66.0));
        let mut moon = vec![top];
        moon.extend(svg_arc(top, tip, 42.0, true, false));
        moon.extend(svg_arc(tip, top, 34.0, false, true));
        moon.pop();
        let dart = vec![pt(0.0, 0.0), pt(10.0, 0.0), pt(5.0, 3.0), pt(5.0, 10.0)];
        for mut shape in [moon, dart] {
            for _ in 0..2 {
                let (whole, parts) = covered(&shape);
                assert!((whole - parts).abs() < whole * 0.001, "{whole} {parts}");
                shape.reverse();
            }
        }
    }

    #[test]
    fn a_fade_is_opaque_and_between_the_two_colours() {
        let half = tint(
            Color::new(1.0, 0.0, 0.0, 1.0),
            0.5,
            Color::new(0.0, 0.0, 1.0, 1.0),
        );
        assert_eq!(half, Color::new(0.5, 0.0, 0.5, 1.0));
    }
}
