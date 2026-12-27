//! Kids mode's screens: a pure layout and the drawing of a game. The stage is the mockup's
//! (`design/studio-stage/kids/Main.dc.html`); on other widths the keys fill the canvas and
//! the characters keep their size.

use std::f32::consts::TAU;

use super::art::{self, CQW, Character, Face, PhaseIcon};
use super::learn::{Lesson, Mark, Marks, Phase, STONES};
use super::logic::{BLACKS, CHARACTERS, Game, Key, Screen, Tune};
use crate::gfx::{
    Color, draw_arc, draw_circle, draw_circle_lines, draw_glow, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_styled, text_width,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::segmented::{segmented_fit_pick, slider};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use neothesia_core::design::studio::{TextStyle, space};

const H: f32 = 1080.0;
const KEYS_H: f32 = 21.0 * CQW;
const GAP: f32 = 0.4 * CQW;
const DOOR_W: f32 = 27.0 * CQW;
const DOOR_H: f32 = 33.0 * CQW;
const DOOR_GAP: f32 = 3.0 * CQW;
const DOT_D: f32 = 4.6 * CQW;
const CORNER_D: f32 = 9.0 * CQW;
const SKY_D: f32 = 3.8 * CQW;
/// How far a character jumps.
pub const JUMP: f32 = 6.0 * CQW;
/// Lower in a lesson, so that a jumping character never covers the dots.
const LESSON_JUMP: f32 = 4.0 * CQW;
pub const SWAY: f32 = 8.0 * TAU / 360.0;
/// Doors of the home screen.
const HOME_DOOR_W: f32 = 21.0 * CQW;
const HOME_DOOR_H: f32 = 30.0 * CQW;
const HOME_DOOR_GAP: f32 = 2.0 * CQW;
/// Where the stones are on the 1920 x 1080 stage, in cqw.
const SPOTS: [(f32, f32); STONES] = [
    (13.0, 42.0),
    (29.0, 25.0),
    (47.0, 42.0),
    (64.0, 23.0),
    (80.0, 40.0),
    (87.0, 20.0),
];
const STONE_D: f32 = 13.0 * CQW;
const STAR_D: f32 = 6.0 * CQW;
/// Width and height at scale 1 of the character beside a stone.
const WALKER_SCALE: f32 = 6.0 / 7.6;
const WALKER_TALL: f32 = 12.0 * CQW / WALKER_SCALE;
const PHASE_D: f32 = 6.6 * CQW;
const PHASE_GAP: f32 = 2.0 * CQW;
const PHASE_Y: f32 = 5.5 * CQW;
const DOTS_Y: f32 = 11.3 * CQW;
/// The learning panel's lines, stone by stone.
const LEARNING: [&str; STONES] = [
    "Low and high sounds",
    "Do",
    "Do, ré, mi",
    "First phrase",
    "Second phrase",
    "Whole tune",
];

/// How far a character jumps on this screen.
pub fn jump_height(screen: Screen) -> f32 {
    match screen {
        Screen::Lesson(_) => LESSON_JUMP,
        _ => JUMP,
    }
}

/// Play times the panel offers, in the order it shows them.
pub const PLAY_TIMES: [(u32, &str); 3] = [(10, "10 min"), (20, "20 min"), (0, "No limit")];

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub w: f32,
    /// Top of the keyboard, where the characters stand.
    pub keys_top: f32,
    pub whites: [Rect; CHARACTERS],
    pub blacks: [Rect; BLACKS.len()],
    pub home: Rect,
    pub lock: Rect,
    pub doors: [Rect; 3],
    pub door_scale: f32,
    pub home_doors: [Rect; 4],
    pub home_scale: f32,
    /// The squares around the round stones of the path.
    pub stones: [Rect; STONES],
    /// How much the path is shrunk on a narrow canvas.
    pub path_scale: f32,
    /// Where the song's dots go, between the two corner buttons.
    pub trail: Rect,
}

impl Layout {
    pub fn new(w: f32) -> Self {
        let keys_top = H - KEYS_H;
        let y = keys_top + GAP;
        let white_w = (w - 7.0 * GAP) / 8.0;
        let whites =
            std::array::from_fn(|i| Rect::new(i as f32 * (white_w + GAP), y, white_w, H - y));
        let k = w / 1920.0;
        let blacks = std::array::from_fn(|b| {
            let centre = BLACKS[b].0 as f32 * (white_w + GAP) - GAP / 2.0;
            let black_w = 6.4 * CQW * k;
            Rect::new(centre - black_w / 2.0, y, black_w, 11.5 * CQW)
        });
        let margin = 2.5 * CQW;
        let home = Rect::new(margin, margin, CORNER_D, CORNER_D);
        let lock = Rect::new(w - margin - CORNER_D, margin, CORNER_D, CORNER_D);
        let row = 3.0 * DOOR_W + 2.0 * DOOR_GAP;
        let door_scale = ((w - 2.0 * margin) / row).min(1.0);
        let left = (w - row * door_scale) / 2.0;
        let doors = std::array::from_fn(|i| {
            Rect::new(
                left + i as f32 * (DOOR_W + DOOR_GAP) * door_scale,
                (H - DOOR_H * door_scale) / 2.0,
                DOOR_W * door_scale,
                DOOR_H * door_scale,
            )
        });
        let row = 4.0 * HOME_DOOR_W + 3.0 * HOME_DOOR_GAP;
        let home_scale = ((w - 2.0 * margin) / row).min(1.0);
        let left = (w - row * home_scale) / 2.0;
        let home_doors = std::array::from_fn(|i| {
            Rect::new(
                left + i as f32 * (HOME_DOOR_W + HOME_DOOR_GAP) * home_scale,
                (H - HOME_DOOR_H * home_scale) / 2.0,
                HOME_DOOR_W * home_scale,
                HOME_DOOR_H * home_scale,
            )
        });
        let path_scale = k.min(1.0);
        let stones = std::array::from_fn(|i| {
            let (x, y) = SPOTS[i];
            let (x, y) = path_point(w, x * CQW, y * CQW);
            let d = STONE_D * path_scale;
            Rect::new(x - d / 2.0, y - d / 2.0, d, d)
        });
        let trail = Rect::new(13.0 * CQW, margin, w - 26.0 * CQW, CORNER_D);
        Self {
            w,
            keys_top,
            whites,
            blacks,
            home,
            lock,
            doors,
            door_scale,
            home_doors,
            home_scale,
            stones,
            path_scale,
            trail,
        }
    }

    /// The star a stone played alone wears.
    pub fn star(&self, stone: usize) -> Rect {
        let (x, y) = SPOTS[stone];
        let (x, y) = path_point(self.w, (x + 5.2) * CQW, (y - 5.5) * CQW);
        let d = STAR_D * self.path_scale;
        Rect::new(x - d / 2.0, y - d / 2.0, d, d)
    }

    /// The character beside a stone: (centre x, feet y, scale).
    pub fn walker(&self, stone: usize) -> (f32, f32, f32) {
        let (x, y) = SPOTS[stone];
        let (x, y) = path_point(self.w, (x - 10.4) * CQW, (y + 1.0) * CQW);
        let scale = WALKER_SCALE * self.path_scale;
        // The first stone leaves it little room.
        (x.max(art::BODY_W * scale / 2.0 + 4.0), y, scale)
    }

    /// The phase marks of a lesson; the ear stone has the first one only.
    pub fn phase_marks(&self, ear: bool) -> Vec<Rect> {
        let n = if ear { 1 } else { 3 };
        let row = n as f32 * PHASE_D + (n - 1) as f32 * PHASE_GAP;
        (0..n)
            .map(|i| {
                let x = (self.w - row) / 2.0 + i as f32 * (PHASE_D + PHASE_GAP);
                Rect::new(x, PHASE_Y - PHASE_D / 2.0, PHASE_D, PHASE_D)
            })
            .collect()
    }

    /// The ear: hear the lesson again.
    pub fn replay_button(&self, ear: bool) -> Rect {
        self.phase_marks(ear)[0]
    }

    /// The key at this point: the black keys lie over the white ones.
    pub fn key_at(&self, x: f32, y: f32) -> Option<Key> {
        if let Some(b) = self.blacks.iter().position(|r| r.contains(x, y)) {
            return Some(Key::Black(b));
        }
        self.whites
            .iter()
            .position(|r| r.contains(x, y))
            .map(Key::White)
    }

    pub fn centre(&self, i: usize) -> f32 {
        self.whites[i].x + self.whites[i].w / 2.0
    }
}

/// A point of the 1920 x 1080 path on a canvas `w` wide: centred on a wider one, shrunk
/// around the middle on a narrower one.
fn path_point(w: f32, x: f32, y: f32) -> (f32, f32) {
    let k = (w / 1920.0).min(1.0);
    ((w - 1920.0 * k) / 2.0 + x * k, H / 2.0 + (y - H / 2.0) * k)
}

/// The dots of a lesson of `n` notes, the next one larger: (centre x, centre y, diameter).
pub fn lesson_dots(w: f32, n: usize, pos: usize) -> Vec<(f32, f32, f32)> {
    let (small, big, gap) = (2.2 * CQW, 3.0 * CQW, 1.2 * CQW);
    let size = |i: usize| if i == pos { big } else { small };
    let row: f32 = (0..n).map(size).sum::<f32>() + gap * n.saturating_sub(1) as f32;
    let mut x = (w - row) / 2.0;
    (0..n)
        .map(|i| {
            let d = size(i);
            let dot = (x + d / 2.0, DOTS_Y, d);
            x += d + gap;
            dot
        })
        .collect()
}

/// The dots of a tune of `n` notes, the next one `pos` larger: (centre x, centre y, diameter).
pub fn trail_dots(trail: Rect, n: usize, pos: usize) -> Vec<(f32, f32, f32)> {
    let (small, big, gap) = (2.8 * CQW, 4.2 * CQW, 1.3 * CQW);
    let size = |i: usize| if i == pos { big } else { small };
    let need: f32 = (0..n).map(size).sum::<f32>() + gap * n.saturating_sub(1) as f32;
    let k = (trail.w / need).min(1.0);
    let mut x = trail.x + (trail.w - need * k) / 2.0;
    (0..n)
        .map(|i| {
            let d = size(i) * k;
            let dot = (x + d / 2.0, trail.y + trail.h / 2.0, d);
            x += d + gap * k;
            dot
        })
        .collect()
}

/// Whether two rects overlap.
fn touches(a: Rect, b: Rect) -> bool {
    a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()
}

/// Where the squares of Free play go, newest first: each one rises above its own character.
pub fn sky_squares(layout: &Layout, sky: &[usize]) -> Vec<(usize, Rect, f32)> {
    let mut seen = [0usize; CHARACTERS];
    let mut out = Vec::new();
    for (age, &i) in sky.iter().enumerate() {
        let bottom = layout.keys_top - art::height(i) - 24.0 - seen[i] as f32 * 4.6 * CQW;
        seen[i] += 1;
        let r = Rect::new(layout.centre(i) - SKY_D / 2.0, bottom - SKY_D, SKY_D, SKY_D);
        if r.y >= 0.0 && !touches(r, layout.home) && !touches(r, layout.lock) {
            out.push((i, r, 1.0 - age as f32 * 0.09));
        }
    }
    out
}

/// What one frame shows.
pub struct Scenery<'a> {
    pub game: &'a Game,
    pub now: f64,
    /// How high each character is, in px.
    pub lift: [f32; CHARACTERS],
    /// Each character's tilt in radians.
    pub tilt: [f32; CHARACTERS],
    /// The padlock's ring, from 0 to 1.
    pub hold: f32,
    /// Reduced motion: the target does not breathe.
    pub still: bool,
}

pub fn draw(view: &Scenery, l: &Layout) {
    let bg = c(theme().surface);
    draw_rounded_rectangle(0.0, 0.0, l.w, H, 0.0, bg);
    match view.game.screen() {
        Screen::Home => {
            doors_home(l);
            lock_button(l, view.hold);
        }
        Screen::Shelf => {
            doors_shelf(l);
            home_button(l);
            lock_button(l, view.hold);
        }
        Screen::Asleep => {
            art::moon(l.w / 2.0 - 130.0, 60.0, 260.0);
            characters(view, l, bg);
            keyboard(view, l);
            lock_button(l, view.hold);
        }
        Screen::Path => {
            path(view, l, bg);
            home_button(l);
            lock_button(l, view.hold);
        }
        screen => {
            match screen {
                Screen::Free => sky(view, l),
                Screen::Song(tune) => trail(view, l, tune),
                Screen::Lesson(_) => {
                    if let Some(lesson) = view.game.lesson() {
                        phases(l, lesson);
                        dots(l, lesson);
                    }
                }
                _ => {}
            }
            characters(view, l, bg);
            keyboard(view, l);
            home_button(l);
            lock_button(l, view.hold);
        }
    }
}

fn characters(view: &Scenery, l: &Layout, bg: Color) {
    let game = view.game;
    let ear = game.lesson().is_some_and(Lesson::is_ear) && !game.dancing();
    for i in 0..CHARACTERS {
        // On the ear stone only the tall one and the small one take part.
        let quiet = ear && i != 0 && i != CHARACTERS - 1;
        let asleep = quiet
            || game.screen() == Screen::Asleep
            || (game.screen() == Screen::Wake && !game.is_awake(i) && !game.dancing());
        art::character(&Character {
            face: Face {
                awake: !asleep,
                singing: game.jumping(i, view.now),
            },
            alpha: if quiet {
                0.35
            } else if asleep {
                0.6
            } else {
                1.0
            },
            tilt: view.tilt[i],
            ..Character::standing(i, l.centre(i), l.keys_top - view.lift[i], bg)
        });
    }
}

fn keyboard(view: &Scenery, l: &Layout) {
    let game = view.game;
    let gap = c(theme().bg);
    draw_rounded_rectangle(0.0, l.keys_top, l.w, H - l.keys_top, 0.0, gap);
    let target = game.target();
    let white_radius = 1.4 * CQW;
    // The target goes last, so that its glow lies over its neighbours.
    let order = (0..CHARACTERS).filter(|&i| target != Some(i)).chain(target);
    for i in order {
        let r = l.whites[i];
        let is_target = target == Some(i);
        let on = is_target || game.lit(Key::White(i), view.now);
        let note = art::note_color(i);
        let mut fill = if on { note } else { c(theme().text) };
        if is_target {
            let breath = if view.still {
                0.5
            } else {
                0.5 - 0.5 * (view.now as f32 * TAU / 1.2).cos()
            };
            fill = art::tint(art::CREAM, 0.14 * breath, note);
            let mut glow = note;
            glow.a = 0.75;
            draw_glow(
                [r.x, r.y, r.w, r.h],
                white_radius,
                3.0 * CQW,
                0.6 * CQW,
                glow,
            );
        }
        draw_rounded_rectangle_corners(
            r.x,
            r.y,
            r.w,
            r.h,
            [0.0, 0.0, white_radius, white_radius],
            fill,
        );
        let dot = if on {
            Color::new(1.0, 1.0, 1.0, 1.0)
        } else {
            note
        };
        draw_circle(l.centre(i), H - 1.6 * CQW - DOT_D / 2.0, DOT_D / 2.0, dot);
    }
    for (b, r) in l.blacks.iter().enumerate() {
        let fill = if game.lit(Key::Black(b), view.now) {
            c(theme().border)
        } else {
            c(theme().surface_raised)
        };
        draw_rounded_rectangle_corners(r.x, r.y, r.w, r.h, [0.0, 0.0, CQW, CQW], fill);
    }
}

fn corner_button(r: Rect, icon: Icon, color: Color) {
    let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    draw_circle(cx, cy, r.w / 2.0, c(theme().surface_hover));
    draw_icon(icon, cx, cy, 4.6 * CQW, color);
}

fn home_button(l: &Layout) {
    corner_button(l.home, Icon::Home, c(theme().text));
}

fn lock_button(l: &Layout, hold: f32) {
    corner_button(l.lock, Icon::Lock, c(theme().text_muted));
    if hold > 0.0 {
        let (cx, cy) = (l.lock.x + l.lock.w / 2.0, l.lock.y + l.lock.h / 2.0);
        draw_arc(
            cx,
            cy,
            l.lock.w / 2.0 - 7.0,
            -TAU / 4.0,
            TAU * hold,
            10.0,
            c(theme().accent),
        );
    }
}

fn door(r: Rect, color: Color) {
    let radius = 3.0 * CQW * r.w / DOOR_W;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius, color);
}

/// Character `i` in the door `r`, `left` and `bottom` in the mockup's units from its bottom
/// left, `tall` units high.
#[allow(clippy::too_many_arguments)]
fn resident(r: Rect, s: f32, i: usize, left: f32, bottom: f32, tall: f32, awake: bool, bg: Color) {
    let x = r.x + (left * CQW + art::BODY_W / 2.0) * s;
    art::character(&Character {
        scale: s,
        tall: tall * CQW,
        face: Face {
            awake,
            singing: false,
        },
        ..Character::standing(i, x, r.bottom() - bottom * CQW * s, bg)
    });
}

fn doors_home(l: &Layout) {
    let [free, wake, song, learn] = l.home_doors;
    let s = l.home_scale;
    let unit = CQW * s;
    let fill = |r: Rect, color: Color| {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, 3.0 * unit, color);
    };

    fill(free, art::NIGHT_BLUE);
    resident(free, s, 0, 2.3, 0.0, 17.0, true, art::NIGHT_BLUE);
    resident(free, s, 2, 11.2, 6.0, 15.0, true, art::NIGHT_BLUE);
    for (i, left, bottom) in [(2, 13.5, 25.5), (0, 4.6, 21.5)] {
        let d = 3.0 * unit;
        draw_rounded_rectangle(
            free.x + left * unit,
            free.bottom() - bottom * unit - d,
            d,
            d,
            unit,
            art::note_color(i),
        );
    }

    fill(wake, art::PLUM);
    resident(wake, s, 3, 2.3, 0.0, 14.0, false, art::PLUM);
    resident(wake, s, 4, 11.2, 0.0, 13.0, false, art::PLUM);

    fill(song, art::PINE);
    art::moon(song.x + 10.0 * unit, song.y + 2.5 * unit, 9.0 * unit);
    resident(song, s, 6, 2.3, 0.0, 11.0, true, art::PINE);
    resident(song, s, 5, 11.2, 0.0, 12.0, true, art::PINE);

    fill(learn, art::BROWN);
    art::door_path(learn.x, learn.y, learn.w / 210.0);
    resident(learn, s, 1, 2.3, 0.0, 11.0, true, art::BROWN);
}

fn path(view: &Scenery, l: &Layout, bg: Color) {
    let game = view.game;
    let line: Vec<_> = art::stone_path()
        .into_iter()
        .map(|p| {
            let (x, y) = path_point(l.w, p.x, p.y);
            crate::gfx::Vec2::new(x, y)
        })
        .collect();
    let k = l.path_scale;
    art::dotted(&line, 67.2 * k, 16.0 * k, art::TRAIL);
    let marks = game.marks();
    for (i, r) in l.stones.into_iter().enumerate() {
        let open = game.is_open(i);
        let (fill, ink) = if open {
            (art::note_color(i), c(theme().on_accent))
        } else {
            (c(theme().border), art::CLOSED_INK)
        };
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        draw_circle(cx, cy, r.w / 2.0, fill);
        art::stone_icon(i, cx, cy, 7.0 * CQW * k, ink);
    }
    for (i, mark) in marks.into_iter().enumerate() {
        if mark == Mark::Alone {
            let r = l.star(i);
            art::award_star(r.x, r.y, r.w, bg);
        }
    }
    let (x, feet_y, scale) = l.walker(game.walker());
    art::character(&Character {
        scale,
        tall: WALKER_TALL,
        ..Character::standing(1, x, feet_y, bg)
    });
}

/// The ear, the bulb and the star, the current one amber and larger.
fn phases(l: &Layout, lesson: &Lesson) {
    let current = if lesson.is_ear() {
        0
    } else {
        match lesson.phase() {
            Phase::Listen => 0,
            Phase::Light => 1,
            Phase::Solo => 2,
        }
    };
    let icons = [PhaseIcon::Ear, PhaseIcon::Bulb, PhaseIcon::Star];
    for (i, (r, icon)) in l
        .phase_marks(lesson.is_ear())
        .into_iter()
        .zip(icons)
        .enumerate()
    {
        let (k, color) = if i == current {
            (1.0, c(theme().accent))
        } else {
            (0.8, art::PHASE_OFF)
        };
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        draw_circle(cx, cy, r.w / 2.0 * k, color);
        art::phase_icon(icon, cx, cy, 3.8 * CQW * k);
    }
}

/// One dot for each note: hollow until done, grey where the note is not to be shown.
fn dots(l: &Layout, lesson: &Lesson) {
    let notes = lesson.notes();
    let done = lesson.progress();
    let told = !lesson.is_ear() && lesson.phase() != Phase::Solo;
    let ring = 0.5 * CQW;
    for (i, (x, y, d)) in lesson_dots(l.w, notes.len(), done).into_iter().enumerate() {
        let color = if i < done || told {
            art::note_color(notes[i])
        } else {
            art::DOT_GREY
        };
        if i < done {
            draw_circle(x, y, d / 2.0, color);
        } else {
            draw_circle_lines(x, y, (d - ring) / 2.0, ring, color);
        }
    }
}

/// The songs of the three doors of the shelf.
pub const SHELF: [Tune; 3] = [Tune::Moon, Tune::Lamb, Tune::Star];

fn doors_shelf(l: &Layout) {
    for (r, tune) in l.doors.into_iter().zip(SHELF) {
        let size = 17.0 * CQW * l.door_scale;
        let (x, y) = (r.x + (r.w - size) / 2.0, r.y + (r.h - size) / 2.0);
        match tune {
            Tune::Moon => {
                door(r, art::NIGHT_BLUE);
                art::moon(x, y, size);
            }
            Tune::Lamb => {
                door(r, art::MEADOW);
                art::sheep(x, y, size);
            }
            Tune::Star => {
                door(r, art::DUSK);
                art::star(x, y, size);
            }
        }
    }
}

fn sky(view: &Scenery, l: &Layout) {
    let sky: Vec<usize> = view.game.sky().collect();
    for (i, r, alpha) in sky_squares(l, &sky) {
        let color = art::tint(art::note_color(i), alpha, c(theme().surface));
        // A jumping character pushes its squares up, so that they never cover it.
        draw_rounded_rectangle(r.x, r.y - view.lift[i], r.w, r.h, CQW, color);
    }
}

fn trail(view: &Scenery, l: &Layout, tune: Tune) {
    let notes = tune.notes();
    let pos = view.game.pos();
    let thickness = 0.7 * CQW;
    for (k, (x, y, d)) in trail_dots(l.trail, notes.len(), pos)
        .into_iter()
        .enumerate()
    {
        let color = art::note_color(notes[k]);
        if k < pos {
            draw_circle(x, y, d / 2.0, color);
        } else {
            let t = thickness.min(d / 4.0);
            draw_circle_lines(x, y, (d - t) / 2.0, t, color);
        }
    }
}

// ------------------------------------------------------------------------- grown-ups panel

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PanelAction {
    Gain(f32),
    /// Minutes, 0 for no limit.
    PlayTime(u32),
    Back,
    Leave,
    Dismiss,
}

pub const GAIN_RANGE: std::ops::RangeInclusive<f32> = 0.2..=1.0;

fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

/// The grown-ups' panel. Call it from `render` only.
pub fn panel(gain: f32, minutes: u32, marks: Marks) -> Vec<PanelAction> {
    let id = |name: &str| WidgetId::new("kids-panel").with(name);
    let spec = FormModal {
        title: "Grown-ups".into(),
        width: 640.0,
        dismissable: true,
    };
    const SLIDER_H: f32 = 72.0;
    const ROW_H: f32 = 48.0;
    let label_h = TextStyle::BodyStrong.spec().line_height;
    let line_h = TextStyle::Body.spec().line_height;
    let learning_h = label_h + STONES as f32 * (line_h + space::S4);
    let body_h = SLIDER_H
        + space::S24
        + label_h
        + space::S8
        + ROW_H
        + space::S24
        + learning_h
        + space::S32
        + ROW_H;
    let mut actions = Vec::new();
    let response = form_modal(id("modal"), &spec, body_h, |body| {
        let mut value = gain.clamp(*GAIN_RANGE.start(), *GAIN_RANGE.end());
        let rect = Rect::new(body.x, body.y, body.w, SLIDER_H);
        let res = slider(
            id("volume"),
            rect,
            &mut value,
            GAIN_RANGE,
            0.05,
            "Loudest volume",
            percent,
            true,
        );
        if res.clicked {
            actions.push(PanelAction::Gain(value));
        }

        let mut y = body.y + SLIDER_H + space::S24;
        draw_styled(
            "Play time",
            body.x,
            y,
            TextStyle::BodyStrong,
            c(theme().text),
        );
        y += label_h + space::S8;
        let options = PLAY_TIMES.map(|(_, label)| label);
        let selected = PLAY_TIMES.iter().position(|&(m, _)| m == minutes);
        let rect = Rect::new(body.x, y, body.w, ROW_H);
        if let Some(i) = segmented_fit_pick(id("time"), rect, &options, selected, false, true) {
            actions.push(PanelAction::PlayTime(PLAY_TIMES[i].0));
        }
        y += ROW_H + space::S24;

        draw_styled(
            "Learning",
            body.x,
            y,
            TextStyle::BodyStrong,
            c(theme().text),
        );
        y += label_h;
        for (name, mark) in LEARNING.into_iter().zip(marks) {
            y += space::S4;
            draw_styled(name, body.x, y, TextStyle::Body, c(theme().text));
            let (state, style, color) = match mark {
                Mark::Alone => ("On their own", TextStyle::BodyStrong, theme().success),
                Mark::Helped => ("With help", TextStyle::BodyStrong, theme().accent_text),
                Mark::NotYet => ("Not yet", TextStyle::Body, theme().text_muted),
            };
            let x = body.right() - text_width(state, style);
            draw_styled(state, x, y, style, c(color));
            y += line_h;
        }
        y += space::S32;

        let props = |label, kind| ButtonProps {
            label,
            kind,
            size: ButtonSize::Medium,
            icon: None,
            sub_label: None,
            loading: false,
            enabled: true,
        };
        let back = props("Back to the game", ButtonKind::Primary);
        let leave = props("Leave kids mode", ButtonKind::Secondary);
        let back_w = button_width(&back);
        if button(id("back"), Rect::new(body.x, y, back_w, ROW_H), &back).clicked {
            actions.push(PanelAction::Back);
        }
        let x = body.x + back_w + space::S12;
        let w = button_width(&leave);
        if button(id("leave"), Rect::new(x, y, w, ROW_H), &leave).clicked {
            actions.push(PanelAction::Leave);
        }
    });
    if response.dismissed {
        actions.push(PanelAction::Dismiss);
    }
    actions
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIDTHS: [f32; 3] = [1440.0, 1920.0, 2560.0];

    fn mid(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    #[test]
    fn everything_stays_inside_the_canvas_at_every_width() {
        for w in WIDTHS {
            let l = Layout::new(w);
            let canvas = Rect::new(0.0, 0.0, w, H);
            let all = l
                .whites
                .iter()
                .chain(&l.blacks)
                .chain(&l.doors)
                .chain([&l.home, &l.lock, &l.trail]);
            for r in all {
                assert!(
                    r.x >= canvas.x - 0.01
                        && r.y >= 0.0
                        && r.right() <= canvas.right() + 0.01
                        && r.bottom() <= canvas.bottom() + 0.01,
                    "{w}: {r:?}"
                );
            }
            assert!(
                (l.whites[7].right() - w).abs() < 0.01,
                "keys fill the width"
            );
            for d in l.doors {
                assert!(!touches(d, l.home) && !touches(d, l.lock), "{w}");
            }
            for i in 0..CHARACTERS {
                assert!(l.centre(i) - art::BODY_W / 2.0 >= 0.0);
                assert!(l.centre(i) + art::BODY_W / 2.0 <= w);
            }
            for n in [11, 13, 14] {
                for (x, _, d) in trail_dots(l.trail, n, n - 1) {
                    assert!(
                        x - d / 2.0 >= l.home.right() && x + d / 2.0 <= l.lock.x,
                        "{w}"
                    );
                }
            }
        }
    }

    fn apart(a: Rect, b: Rect) -> bool {
        let (ax, ay) = mid(a);
        let (bx, by) = mid(b);
        (ax - bx).hypot(ay - by) >= (a.w + b.w) / 2.0
    }

    #[test]
    fn home_doors_and_stones_fit_and_keep_clear() {
        for w in WIDTHS {
            let l = Layout::new(w);
            let inside = |r: Rect| r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= H;
            let ring = CQW * l.home_scale;
            for (i, &d) in l.home_doors.iter().enumerate() {
                let outer = Rect::new(d.x - ring, d.y - ring, d.w + 2.0 * ring, d.h + 2.0 * ring);
                assert!(inside(outer), "{w}: {d:?}");
                assert!(!touches(outer, l.home) && !touches(outer, l.lock), "{w}");
                assert!(l.home_doors[i + 1..].iter().all(|&o| !touches(d, o)), "{w}");
            }
            for (i, &s) in l.stones.iter().enumerate() {
                assert!(inside(s) && inside(l.star(i)), "{w}: stone {i}");
                for button in [l.home, l.lock] {
                    assert!(apart(s, button), "{w}: stone {i}");
                    assert!(!touches(l.star(i), button), "{w}: star {i}");
                }
                assert!(l.stones[i + 1..].iter().all(|&o| apart(s, o)), "{w}: {i}");
                let (x, feet, scale) = l.walker(i);
                let (half, tall) = (art::BODY_W * scale / 2.0, WALKER_TALL * scale);
                let walker = Rect::new(x - half, feet - tall, 2.0 * half, tall);
                assert!(inside(walker), "{w}: walker {i}");
                assert!(!touches(walker, l.home) && !touches(walker, l.lock));
            }
        }
    }

    #[test]
    fn a_jumping_character_stays_under_the_dots_of_a_lesson() {
        for w in WIDTHS {
            let l = Layout::new(w);
            let lowest = lesson_dots(w, 11, 0)
                .into_iter()
                .map(|(_, y, d)| y + d / 2.0)
                .fold(0.0, f32::max);
            assert!(l.keys_top - art::height(0) - LESSON_JUMP > lowest, "{w}");
            for r in l.phase_marks(false) {
                assert!(!touches(r, l.home) && !touches(r, l.lock), "{w}");
                assert!(r.bottom() < DOTS_Y - 1.5 * CQW);
            }
        }
    }

    #[test]
    fn the_stage_matches_the_mockup_at_1920() {
        let l = Layout::new(1920.0);
        assert!((l.keys_top - 676.8).abs() < 0.01);
        assert!((l.blacks[0].w - 122.88).abs() < 0.01);
        assert!((l.blacks[0].h - 220.8).abs() < 0.01);
        assert!((l.doors[0].w - 518.4).abs() < 0.01);
        assert!((l.doors[0].h - 633.6).abs() < 0.01);
    }

    #[test]
    fn a_black_key_wins_over_the_white_ones_under_it() {
        for w in WIDTHS {
            let l = Layout::new(w);
            for (b, r) in l.blacks.iter().enumerate() {
                let (x, y) = mid(*r);
                assert_eq!(l.key_at(x, y), Some(Key::Black(b)), "{w}");
                // Just inside its edge, where a white key lies underneath.
                assert_eq!(l.key_at(r.x + 1.0, y), Some(Key::Black(b)), "{w}");
            }
            for (i, r) in l.whites.iter().enumerate() {
                assert_eq!(l.key_at(l.centre(i), r.bottom() - 1.0), Some(Key::White(i)));
            }
            assert_eq!(l.key_at(10.0, 100.0), None);
        }
    }

    #[test]
    fn sky_squares_stay_clear_of_characters_buttons_and_each_other() {
        for w in WIDTHS {
            let l = Layout::new(w);
            for sky in [[0; 6], [7; 6], [2, 4, 2, 0, 1, 7]] {
                let squares = sky_squares(&l, &sky);
                assert!(!squares.is_empty());
                for (n, &(i, r, _)) in squares.iter().enumerate() {
                    assert!(r.bottom() <= l.keys_top - art::height(i));
                    assert!(!touches(r, l.home) && !touches(r, l.lock));
                    assert!(squares[n + 1..].iter().all(|&(_, o, _)| !touches(r, o)));
                }
            }
        }
    }
}
