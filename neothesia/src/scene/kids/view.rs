//! Kids mode's screens: a pure layout and the drawing of a game. The stage is the mockup's
//! (`design/studio-stage/kids/Main.dc.html`); on other widths the keys fill the canvas and
//! the characters keep their size.

use std::f32::consts::TAU;

use super::art::{self, CQW, Character, Face};
use super::logic::{BLACKS, CHARACTERS, Game, Key, Screen, Tune};
use crate::gfx::{
    Color, draw_arc, draw_circle, draw_circle_lines, draw_glow, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_styled,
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
pub const SWAY: f32 = 8.0 * TAU / 360.0;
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
            trail,
        }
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
        // Task 5 draws the path.
        Screen::Path => {
            home_button(l);
            lock_button(l, view.hold);
        }
        screen => {
            match screen {
                Screen::Free => sky(view, l),
                Screen::Song(tune) => trail(view, l, tune),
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
    for i in 0..CHARACTERS {
        let asleep = game.screen() == Screen::Asleep
            || (game.screen() == Screen::Wake && !game.is_awake(i) && !game.dancing());
        art::character(&Character {
            face: Face {
                awake: !asleep,
                singing: game.jumping(i, view.now),
            },
            alpha: if asleep { 0.6 } else { 1.0 },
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

/// Character `i` in a door, `left` and `bottom` in the mockup's units from its bottom left.
fn resident(l: &Layout, d: usize, i: usize, left: f32, bottom: f32, awake: bool, bg: Color) {
    let (r, s) = (l.doors[d], l.door_scale);
    let x = r.x + (left * CQW + art::BODY_W / 2.0) * s;
    art::character(&Character {
        scale: s,
        face: Face {
            awake,
            singing: false,
        },
        ..Character::standing(i, x, r.bottom() - bottom * CQW * s, bg)
    });
}

fn doors_home(l: &Layout) {
    let [free, wake, song] = l.doors;
    let unit = CQW * l.door_scale;

    door(free, art::NIGHT_BLUE);
    resident(l, 0, 0, 4.0, 0.0, true, art::NIGHT_BLUE);
    resident(l, 0, 2, 15.0, 7.0, true, art::NIGHT_BLUE);
    for (i, left, bottom) in [(2, 16.8, 27.0), (0, 6.0, 24.0)] {
        let d = 3.6 * unit;
        draw_rounded_rectangle(
            free.x + left * unit,
            free.bottom() - bottom * unit - d,
            d,
            d,
            unit,
            art::note_color(i),
        );
    }

    door(wake, art::PLUM);
    resident(l, 1, 3, 4.0, 0.0, false, art::PLUM);
    resident(l, 1, 4, 15.0, 0.0, false, art::PLUM);

    door(song, art::PINE);
    art::moon(song.x + 12.0 * unit, song.y + 3.0 * unit, 11.0 * unit);
    resident(l, 2, 6, 4.0, 0.0, true, art::PINE);
    resident(l, 2, 5, 15.0, 0.0, true, art::PINE);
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
pub fn panel(gain: f32, minutes: u32) -> Vec<PanelAction> {
    let id = |name: &str| WidgetId::new("kids-panel").with(name);
    let spec = FormModal {
        title: "Grown-ups".into(),
        width: 640.0,
        dismissable: true,
    };
    const SLIDER_H: f32 = 72.0;
    const ROW_H: f32 = 48.0;
    let label_h = TextStyle::BodyStrong.spec().line_height;
    let body_h = SLIDER_H + space::S24 + label_h + space::S8 + ROW_H + space::S32 + ROW_H;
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
        y += ROW_H + space::S32;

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
