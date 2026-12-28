//! Vector icons drawn with line, circle, arc and triangle primitives on a 24-unit grid.

use std::f32::consts::PI;

use crate::gfx::{Color, Vec2, draw_arc, draw_circle, draw_circle_lines, draw_line, draw_triangle};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Play,
    Pause,
    Back,
    ChevronDown,
    ChevronUp,
    ChevronRight,
    Check,
    Close,
    Search,
    Plus,
    Minus,
    Folder,
    Loop,
    Trash,
    Star,
    Info,
    Warning,
    Error,
    Settings,
    Music,
    Home,
    Learn,
    Create,
    Community,
    Profile,
    Grid,
    List,
    Keys,
    Sort,
    Clock,
    Trophy,
    Lock,
    More,
    Eye,
    EyeOff,
    Retry,
    Flame,
    Lightbulb,
    Download,
    Key,
    Undo,
    Redo,
    Mic,
    Palette,
    Plug,
    Speaker,
    SpeakerOff,
    Accessibility,
    TextSize,
    Motion,
    Headphones,
    Monitor,
    Logout,
    External,
    Upload,
    Contrast,
}

/// The settings icons added in batch 5.
#[cfg(test)]
const SETTINGS_ICONS: [Icon; 14] = [
    Icon::Mic,
    Icon::Palette,
    Icon::Plug,
    Icon::Speaker,
    Icon::SpeakerOff,
    Icon::Accessibility,
    Icon::TextSize,
    Icon::Motion,
    Icon::Headphones,
    Icon::Monitor,
    Icon::Logout,
    Icon::External,
    Icon::Upload,
    Icon::Contrast,
];

/// Maps 24-unit grid points to canvas px, with the stroke width.
struct Pen {
    ox: f32,
    oy: f32,
    s: f32,
    stroke: f32,
    color: Color,
}

impl Pen {
    fn p(&self, x: f32, y: f32) -> (f32, f32) {
        (self.ox + x * self.s, self.oy + y * self.s)
    }

    fn dot(&self, x: f32, y: f32, r: f32) {
        let (px, py) = self.p(x, y);
        draw_circle(px, py, r * self.s, self.color);
    }

    fn line(&self, a: (f32, f32), b: (f32, f32)) {
        let (x1, y1) = self.p(a.0, a.1);
        let (x2, y2) = self.p(b.0, b.1);
        draw_line(x1, y1, x2, y2, self.stroke, self.color);
    }

    /// Connected segments with round joints and ends.
    fn path(&self, pts: &[(f32, f32)]) {
        for w in pts.windows(2) {
            self.line(w[0], w[1]);
        }
        for &(x, y) in pts {
            let (px, py) = self.p(x, y);
            draw_circle(px, py, self.stroke / 2.0, self.color);
        }
    }

    fn closed(&self, pts: &[(f32, f32)]) {
        self.path(pts);
        if let (Some(a), Some(b)) = (pts.first(), pts.last()) {
            self.line(*b, *a);
        }
    }

    fn ring(&self, x: f32, y: f32, r: f32) {
        let (px, py) = self.p(x, y);
        draw_circle_lines(px, py, r * self.s, self.stroke, self.color);
    }

    /// Points on the circle of centre (`cx`, `cy`) and radius `r` from `a0` to `a1` degrees
    /// (screen angles: 0 is 3 o'clock, 90 is 6 o'clock), `a1` inclusive.
    fn arc_pts(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
        let n = (((a1 - a0).abs() / 15.0).ceil() as usize).max(2);
        (0..=n)
            .map(|i| {
                let a = (a0 + (a1 - a0) * i as f32 / n as f32).to_radians();
                (cx + r * a.cos(), cy + r * a.sin())
            })
            .collect()
    }

    /// A rounded rectangle outline as points, clockwise from the top edge.
    fn rrect_pts(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<(f32, f32)> {
        let mut pts = Vec::new();
        for (cx, cy, a) in [
            (x + w - r, y + r, 270.0),
            (x + w - r, y + h - r, 0.0),
            (x + r, y + h - r, 90.0),
            (x + r, y + r, 180.0),
        ] {
            pts.extend(Self::arc_pts(cx, cy, r, a, a + 90.0));
        }
        pts
    }

    /// A cubic Bezier from `p0` to `p3`, without its first point.
    fn bez(p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), p3: (f32, f32)) -> Vec<(f32, f32)> {
        (1..=8)
            .map(|i| {
                let t = i as f32 / 8.0;
                let u = 1.0 - t;
                let f = |a: f32, b: f32, c: f32, d: f32| {
                    u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
                };
                (f(p0.0, p1.0, p2.0, p3.0), f(p0.1, p1.1, p2.1, p3.1))
            })
            .collect()
    }

    fn tri(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32)) {
        let v = |q: (f32, f32)| {
            let (x, y) = self.p(q.0, q.1);
            Vec2::new(x, y)
        };
        draw_triangle(v(a), v(b), v(c), self.color);
    }
}

/// Draw `icon` centred at (`cx`, `cy`), `size` px square, stroked at `size / 12` px.
pub fn draw_icon(icon: Icon, cx: f32, cy: f32, size: f32, color: Color) {
    let s = size / 24.0;
    let pen = Pen {
        ox: cx - size / 2.0,
        oy: cy - size / 2.0,
        s,
        stroke: size / 12.0,
        color,
    };
    match icon {
        Icon::Play => pen.tri((7.0, 4.0), (20.0, 12.0), (7.0, 20.0)),
        Icon::Pause => {
            pen.path(&[(9.0, 5.0), (9.0, 19.0)]);
            pen.path(&[(15.0, 5.0), (15.0, 19.0)]);
        }
        Icon::Back => pen.path(&[(15.0, 5.0), (8.0, 12.0), (15.0, 19.0)]),
        Icon::ChevronDown => pen.path(&[(5.0, 9.0), (12.0, 16.0), (19.0, 9.0)]),
        Icon::ChevronUp => pen.path(&[(5.0, 15.0), (12.0, 8.0), (19.0, 15.0)]),
        Icon::ChevronRight => pen.path(&[(9.0, 5.0), (16.0, 12.0), (9.0, 19.0)]),
        Icon::Check => pen.path(&[(4.0, 12.5), (9.5, 18.0), (20.0, 6.5)]),
        Icon::Close => {
            pen.path(&[(6.0, 6.0), (18.0, 18.0)]);
            pen.path(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Search => {
            pen.ring(10.5, 10.5, 6.0);
            pen.path(&[(15.0, 15.0), (20.0, 20.0)]);
        }
        Icon::Plus => {
            pen.path(&[(12.0, 5.0), (12.0, 19.0)]);
            pen.path(&[(5.0, 12.0), (19.0, 12.0)]);
        }
        Icon::Minus => pen.path(&[(5.0, 12.0), (19.0, 12.0)]),
        Icon::Folder => pen.closed(&[
            (3.0, 6.0),
            (10.0, 6.0),
            (12.0, 8.5),
            (21.0, 8.5),
            (21.0, 19.0),
            (3.0, 19.0),
        ]),
        Icon::Loop => {
            let (px, py) = pen.p(12.0, 12.0);
            // Three quarters of a circle from 3 o'clock, clockwise, ending at 12 o'clock
            // where the arrow head points right.
            draw_arc(px, py, 7.0 * s, 0.0, PI * 1.5, pen.stroke, color);
            pen.tri((11.0, 1.5), (11.0, 8.5), (16.0, 5.0));
        }
        Icon::Retry => {
            let (px, py) = pen.p(12.0, 12.0);
            // Counter-clockwise circle from 9 o'clock round to the upper left, with an
            // arrowhead corner at the top left.
            let start = 228.0_f32.to_radians();
            draw_arc(
                px,
                py,
                9.0 * s,
                start,
                312.0_f32.to_radians(),
                pen.stroke,
                color,
            );
            pen.path(&[(3.0, 4.0), (3.0, 9.0), (8.0, 9.0)]);
        }
        Icon::Flame => {
            // A teardrop flame: outline, with a filled core.
            pen.closed(&[
                (12.0, 2.5),
                (16.5, 8.0),
                (18.0, 13.0),
                (16.5, 18.0),
                (12.0, 21.5),
                (7.5, 18.0),
                (6.0, 13.0),
                (8.0, 9.0),
                (10.0, 11.0),
            ]);
            pen.tri((12.0, 12.0), (14.5, 16.5), (9.5, 16.5));
        }
        Icon::Download => {
            pen.path(&[(12.0, 4.0), (12.0, 16.0)]);
            pen.path(&[(7.0, 11.0), (12.0, 16.0), (17.0, 11.0)]);
            pen.path(&[(4.0, 20.0), (20.0, 20.0)]);
        }
        Icon::Key => {
            pen.ring(8.0, 15.0, 4.0);
            pen.path(&[(11.0, 12.0), (20.0, 3.0)]);
            pen.path(&[(16.0, 7.0), (19.0, 10.0)]);
        }
        Icon::Undo | Icon::Redo => {
            // Redo is Undo mirrored left to right.
            let x = |v: f32| if icon == Icon::Redo { 24.0 - v } else { v };
            pen.path(&[(x(9.0), 5.0), (x(4.0), 10.0), (x(9.0), 15.0)]);
            pen.path(&[
                (x(4.0), 10.0),
                (x(14.0), 10.0),
                (x(18.5), 11.5),
                (x(20.0), 15.0),
                (x(18.5), 18.5),
                (x(14.0), 20.0),
                (x(10.0), 20.0),
            ]);
        }
        Icon::Lightbulb => {
            pen.closed(&[
                (9.0, 16.0),
                (8.0, 14.0),
                (6.5, 11.0),
                (7.5, 6.5),
                (12.0, 3.0),
                (16.5, 6.5),
                (17.5, 11.0),
                (16.0, 14.0),
                (15.0, 16.0),
            ]);
            pen.path(&[(9.5, 19.0), (14.5, 19.0)]);
            pen.path(&[(10.5, 21.5), (13.5, 21.5)]);
        }
        Icon::Trash => {
            pen.path(&[(4.0, 7.0), (20.0, 7.0)]);
            pen.path(&[(9.0, 7.0), (9.0, 4.0), (15.0, 4.0), (15.0, 7.0)]);
            pen.path(&[(6.0, 7.0), (7.0, 20.0), (17.0, 20.0), (18.0, 7.0)]);
        }
        Icon::Star => {
            let mut pts = Vec::with_capacity(10);
            for i in 0..10 {
                let r = if i % 2 == 0 { 9.5 } else { 4.2 };
                let a = -PI / 2.0 + i as f32 * PI / 5.0;
                pts.push((12.0 + r * a.cos(), 12.5 + r * a.sin()));
            }
            // Star-shaped, so a fan from the centre fills it.
            for i in 0..10 {
                pen.tri((12.0, 12.5), pts[i], pts[(i + 1) % 10]);
            }
            pen.closed(&pts);
        }
        Icon::Info => {
            pen.ring(12.0, 12.0, 9.0);
            pen.dot(12.0, 7.5, 1.2);
            pen.path(&[(12.0, 11.0), (12.0, 17.0)]);
        }
        Icon::Warning => {
            pen.closed(&[(12.0, 3.0), (22.0, 20.0), (2.0, 20.0)]);
            pen.path(&[(12.0, 9.0), (12.0, 14.0)]);
            pen.dot(12.0, 17.0, 1.2);
        }
        Icon::Error => {
            pen.ring(12.0, 12.0, 9.0);
            pen.path(&[(8.5, 8.5), (15.5, 15.5)]);
            pen.path(&[(15.5, 8.5), (8.5, 15.5)]);
        }
        Icon::Settings => {
            pen.path(&[(4.0, 6.0), (14.0, 6.0)]);
            pen.path(&[(18.0, 6.0), (20.0, 6.0)]);
            pen.path(&[(4.0, 12.0), (8.0, 12.0)]);
            pen.path(&[(12.0, 12.0), (20.0, 12.0)]);
            pen.path(&[(4.0, 18.0), (12.0, 18.0)]);
            pen.path(&[(16.0, 18.0), (20.0, 18.0)]);
            pen.ring(16.0, 6.0, 2.0);
            pen.ring(10.0, 12.0, 2.0);
            pen.ring(14.0, 18.0, 2.0);
        }
        Icon::Music => {
            pen.dot(8.0, 18.0, 3.0);
            pen.path(&[
                (11.0, 18.0),
                (11.0, 5.0),
                (19.0, 7.0),
                (19.0, 10.0),
                (11.0, 8.0),
            ]);
        }
        Icon::Home => pen.closed(&[
            (3.0, 11.0),
            (12.0, 4.0),
            (21.0, 11.0),
            (21.0, 20.0),
            (15.0, 20.0),
            (15.0, 14.0),
            (9.0, 14.0),
            (9.0, 20.0),
            (3.0, 20.0),
        ]),
        Icon::Learn => {
            pen.closed(&[(2.0, 7.0), (12.0, 3.0), (22.0, 7.0), (12.0, 11.0)]);
            pen.path(&[
                (6.0, 9.0),
                (6.0, 14.0),
                (12.0, 16.5),
                (18.0, 14.0),
                (18.0, 9.0),
            ]);
        }
        Icon::Create => {
            pen.ring(12.0, 12.0, 4.0);
            pen.ring(12.0, 12.0, 9.0);
        }
        Icon::Community => {
            pen.ring(9.0, 8.0, 3.5);
            pen.path(&[
                (2.5, 20.0),
                (4.0, 16.0),
                (9.0, 14.5),
                (14.0, 16.0),
                (15.5, 20.0),
            ]);
            pen.path(&[(16.0, 4.5), (18.0, 6.0), (18.0, 9.5), (16.0, 11.0)]);
            pen.path(&[(18.0, 14.8), (20.5, 16.5), (21.5, 20.0)]);
        }
        Icon::Profile => {
            pen.ring(12.0, 8.0, 4.0);
            pen.path(&[
                (4.0, 21.0),
                (5.5, 16.5),
                (12.0, 14.5),
                (18.5, 16.5),
                (20.0, 21.0),
            ]);
        }
        Icon::Grid => {
            pen.closed(&[(4.0, 4.0), (10.5, 4.0), (10.5, 10.5), (4.0, 10.5)]);
            pen.closed(&[(13.5, 4.0), (20.0, 4.0), (20.0, 10.5), (13.5, 10.5)]);
            pen.closed(&[(4.0, 13.5), (10.5, 13.5), (10.5, 20.0), (4.0, 20.0)]);
            pen.closed(&[(13.5, 13.5), (20.0, 13.5), (20.0, 20.0), (13.5, 20.0)]);
        }
        Icon::List => {
            for y in [6.0, 12.0, 18.0] {
                pen.path(&[(4.0, y), (4.5, y)]);
                pen.path(&[(9.0, y), (20.0, y)]);
            }
        }
        Icon::Sort => {
            pen.path(&[(4.0, 7.0), (20.0, 7.0)]);
            pen.path(&[(4.0, 12.0), (15.0, 12.0)]);
            pen.path(&[(4.0, 17.0), (10.0, 17.0)]);
        }
        Icon::Keys => {
            pen.closed(&[(2.5, 6.0), (21.5, 6.0), (21.5, 18.0), (2.5, 18.0)]);
            pen.path(&[(7.5, 6.0), (7.5, 13.0)]);
            pen.path(&[(12.0, 6.0), (12.0, 13.0)]);
            pen.path(&[(16.5, 6.0), (16.5, 13.0)]);
        }
        Icon::Clock => {
            pen.ring(12.0, 12.0, 9.0);
            pen.path(&[(12.0, 7.0), (12.0, 12.0), (15.0, 14.0)]);
        }
        Icon::Trophy => {
            pen.path(&[(8.0, 21.0), (16.0, 21.0)]);
            pen.path(&[(12.0, 17.0), (12.0, 21.0)]);
            pen.closed(&[
                (7.0, 4.0),
                (17.0, 4.0),
                (17.0, 9.0),
                (15.5, 12.5),
                (12.0, 14.0),
                (8.5, 12.5),
                (7.0, 9.0),
            ]);
        }
        Icon::Lock => {
            pen.closed(&[(5.0, 11.0), (19.0, 11.0), (19.0, 21.0), (5.0, 21.0)]);
            pen.path(&[
                (8.0, 11.0),
                (8.0, 7.5),
                (9.5, 4.8),
                (12.0, 4.0),
                (14.5, 4.8),
                (16.0, 7.5),
                (16.0, 11.0),
            ]);
        }
        Icon::More => {
            pen.dot(5.0, 12.0, 1.8);
            pen.dot(12.0, 12.0, 1.8);
            pen.dot(19.0, 12.0, 1.8);
        }
        Icon::Mic => {
            // A capsule, the pickup cup under it and the stand.
            pen.closed(&Pen::rrect_pts(9.0, 3.0, 6.0, 11.0, 3.0));
            pen.path(&Pen::arc_pts(12.0, 11.0, 7.0, 180.0, 0.0));
            pen.path(&[(12.0, 18.0), (12.0, 21.0)]);
        }
        Icon::Palette => {
            let mut pts = Pen::arc_pts(12.0, 12.0, 9.0, 270.0, 90.0);
            pts.extend(Pen::bez(
                (12.0, 21.0),
                (13.4, 21.0),
                (14.0, 20.0),
                (14.0, 19.0),
            ));
            pts.extend(Pen::bez(
                (14.0, 19.0),
                (14.0, 17.5),
                (13.0, 17.0),
                (13.0, 16.0),
            ));
            pts.extend(Pen::bez(
                (13.0, 16.0),
                (13.0, 15.0),
                (13.8, 14.0),
                (15.0, 14.0),
            ));
            pts.push((17.0, 14.0));
            pts.extend(Pen::bez(
                (17.0, 14.0),
                (19.2, 14.0),
                (21.0, 12.2),
                (21.0, 10.0),
            ));
            pts.extend(Pen::bez(
                (21.0, 10.0),
                (21.0, 6.0),
                (17.0, 3.0),
                (12.0, 3.0),
            ));
            pen.closed(&pts);
            pen.dot(7.5, 11.0, 1.5);
            pen.dot(10.0, 7.0, 1.5);
            pen.dot(15.0, 7.0, 1.5);
        }
        Icon::Plug => {
            pen.path(&[(9.0, 3.0), (9.0, 8.0)]);
            pen.path(&[(15.0, 3.0), (15.0, 8.0)]);
            let mut pts = vec![(6.0, 8.0), (18.0, 8.0), (18.0, 11.0)];
            pts.extend(Pen::arc_pts(12.0, 11.0, 6.0, 0.0, 180.0));
            pen.closed(&pts);
            pen.path(&[(12.0, 17.0), (12.0, 21.0)]);
        }
        Icon::Speaker | Icon::SpeakerOff => {
            pen.closed(&[
                (4.0, 9.0),
                (8.0, 9.0),
                (13.0, 5.0),
                (13.0, 19.0),
                (8.0, 15.0),
                (4.0, 15.0),
            ]);
            if icon == Icon::Speaker {
                pen.path(&Pen::arc_pts(14.354, 12.0, 4.0, -48.6, 48.6));
                pen.path(&Pen::arc_pts(13.69, 12.0, 8.0, -43.4, 43.4));
            } else {
                pen.path(&[(17.0, 9.0), (22.0, 15.0)]);
                pen.path(&[(22.0, 9.0), (17.0, 15.0)]);
            }
        }
        Icon::Accessibility => {
            pen.ring(12.0, 4.5, 2.0);
            pen.path(&[(4.0, 8.0), (12.0, 10.0), (20.0, 8.0)]);
            pen.path(&[(12.0, 10.0), (12.0, 15.0), (9.0, 21.0)]);
            pen.path(&[(12.0, 15.0), (15.0, 21.0)]);
        }
        Icon::TextSize => {
            pen.path(&[(4.0, 7.0), (4.0, 5.0), (20.0, 5.0), (20.0, 7.0)]);
            pen.path(&[(12.0, 5.0), (12.0, 19.0)]);
            pen.path(&[(9.0, 19.0), (15.0, 19.0)]);
        }
        Icon::Motion => {
            pen.path(&[(3.0, 12.0), (7.0, 12.0)]);
            pen.path(&[(5.0, 7.0), (11.0, 7.0)]);
            pen.path(&[(5.0, 17.0), (11.0, 17.0)]);
            pen.ring(17.0, 12.0, 4.0);
        }
        Icon::Headphones => {
            let mut band = vec![(4.0, 15.0), (4.0, 12.0)];
            band.extend(Pen::arc_pts(12.0, 12.0, 8.0, 180.0, 360.0));
            band.extend([(20.0, 12.0), (20.0, 15.0)]);
            pen.path(&band);
            pen.closed(&Pen::rrect_pts(3.0, 14.0, 4.0, 7.0, 1.5));
            pen.closed(&Pen::rrect_pts(17.0, 14.0, 4.0, 7.0, 1.5));
        }
        Icon::Monitor => {
            pen.closed(&Pen::rrect_pts(3.0, 4.0, 18.0, 12.0, 2.0));
            pen.path(&[(8.0, 20.0), (16.0, 20.0)]);
            pen.path(&[(12.0, 16.0), (12.0, 20.0)]);
        }
        Icon::Logout => {
            pen.path(&[
                (15.0, 4.0),
                (19.0, 4.0),
                (20.0, 5.0),
                (20.0, 19.0),
                (19.0, 20.0),
                (15.0, 20.0),
            ]);
            pen.path(&[(10.0, 16.0), (6.0, 12.0), (10.0, 8.0)]);
            pen.path(&[(6.0, 12.0), (16.0, 12.0)]);
        }
        Icon::External => {
            pen.path(&[(14.0, 4.0), (20.0, 4.0), (20.0, 10.0)]);
            pen.path(&[(20.0, 4.0), (11.0, 13.0)]);
            pen.path(&[
                (18.0, 14.0),
                (18.0, 20.0),
                (4.0, 20.0),
                (4.0, 6.0),
                (10.0, 6.0),
            ]);
        }
        Icon::Upload => {
            pen.path(&[(12.0, 16.0), (12.0, 4.0)]);
            pen.path(&[(7.0, 9.0), (12.0, 4.0), (17.0, 9.0)]);
            pen.path(&[(4.0, 16.0), (4.0, 20.0), (20.0, 20.0), (20.0, 16.0)]);
        }
        Icon::Contrast => {
            // The right half is filled.
            let half = Pen::arc_pts(12.0, 12.0, 9.0, -90.0, 90.0);
            for w in half.windows(2) {
                pen.tri((12.0, 12.0), w[0], w[1]);
            }
            pen.ring(12.0, 12.0, 9.0);
            pen.path(&[(12.0, 3.0), (12.0, 21.0)]);
        }
        Icon::Eye | Icon::EyeOff => {
            pen.closed(&[
                (2.0, 12.0),
                (6.0, 7.5),
                (12.0, 5.0),
                (18.0, 7.5),
                (22.0, 12.0),
                (18.0, 16.5),
                (12.0, 19.0),
                (6.0, 16.5),
            ]);
            pen.ring(12.0, 12.0, 3.0);
            if icon == Icon::EyeOff {
                pen.path(&[(4.0, 20.0), (20.0, 4.0)]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_settings_icon_draws_at_every_size() {
        for icon in SETTINGS_ICONS {
            for size in [18.0, 22.0, 24.0, 48.0] {
                draw_icon(icon, 50.0, 50.0, size, crate::gfx::WHITE);
            }
        }
    }
}
