//! Vector icons drawn with line, circle, arc and triangle primitives on a 24-unit grid.

use std::f32::consts::PI;

use crate::gfx::{Color, Vec2, draw_arc, draw_circle, draw_circle_lines, draw_line, draw_triangle};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Icon {
    Play,
    Pause,
    Back,
    ChevronDown,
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
}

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
            draw_arc(px, py, 9.0 * s, start, 312.0_f32.to_radians(), pen.stroke, color);
            pen.path(&[(3.0, 4.0), (3.0, 9.0), (8.0, 9.0)]);
        }
        Icon::Flame => {
            // A teardrop flame: outline, with a filled core.
            pen.closed(&[(12.0, 2.5), (16.5, 8.0), (18.0, 13.0), (16.5, 18.0), (12.0, 21.5), (7.5, 18.0), (6.0, 13.0), (8.0, 9.0), (10.0, 11.0)]);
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
            pen.closed(&[(9.0, 16.0), (8.0, 14.0), (6.5, 11.0), (7.5, 6.5), (12.0, 3.0), (16.5, 6.5), (17.5, 11.0), (16.0, 14.0), (15.0, 16.0)]);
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
            pen.path(&[(6.0, 9.0), (6.0, 14.0), (12.0, 16.5), (18.0, 14.0), (18.0, 9.0)]);
        }
        Icon::Create => {
            pen.ring(12.0, 12.0, 4.0);
            pen.ring(12.0, 12.0, 9.0);
        }
        Icon::Community => {
            pen.ring(9.0, 8.0, 3.5);
            pen.path(&[(2.5, 20.0), (4.0, 16.0), (9.0, 14.5), (14.0, 16.0), (15.5, 20.0)]);
            pen.path(&[(16.0, 4.5), (18.0, 6.0), (18.0, 9.5), (16.0, 11.0)]);
            pen.path(&[(18.0, 14.8), (20.5, 16.5), (21.5, 20.0)]);
        }
        Icon::Profile => {
            pen.ring(12.0, 8.0, 4.0);
            pen.path(&[(4.0, 21.0), (5.5, 16.5), (12.0, 14.5), (18.5, 16.5), (20.0, 21.0)]);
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
