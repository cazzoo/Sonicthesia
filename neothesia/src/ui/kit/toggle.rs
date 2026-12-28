//! Toggle, checkbox and radio group: one focus stop each, 44 px minimum hit rows.

use neothesia_core::design::studio::{TextStyle, motion, radius, size, space};

use super::anim::tween;
use super::button::{hit_rect, lerp, with_alpha};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    Color, KeyCode, draw_circle, draw_circle_lines, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_styled, ellipsize,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const DISABLED_ALPHA: f32 = 0.4;
const TRACK_W: f32 = 52.0;
const TRACK_H: f32 = 32.0;
const KNOB: f32 = 24.0;
const BOX: f32 = 24.0;
const LABEL_GAP: f32 = space::S12;
const LABEL_STYLE: TextStyle = TextStyle::Small;

/// Three-state checkbox value.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Check {
    #[default]
    Off,
    On,
    Mixed,
}

impl Check {
    /// What a click does: Off and Mixed become On, On becomes Off.
    pub fn toggled(self) -> Check {
        match self {
            Check::On => Check::Off,
            Check::Off | Check::Mixed => Check::On,
        }
    }
}

fn alpha_of(visual: Visual) -> f32 {
    if visual.disabled { DISABLED_ALPHA } else { 1.0 }
}

/// The control's rect at the left of `rect`, vertically centred, and the label's x.
fn lead_rect(rect: Rect, w: f32, h: f32) -> (Rect, f32) {
    let r = Rect::new(rect.x, rect.y + (rect.h - h) / 2.0, w, h);
    (r, r.right() + LABEL_GAP)
}

fn paint_label(rect: Rect, x: f32, label: &str, alpha: f32) {
    let max_w = (rect.right() - x).max(0.0);
    let text = ellipsize(label, LABEL_STYLE, max_w);
    let top = rect.y + rect.h / 2.0 - LABEL_STYLE.spec().line_height / 2.0;
    draw_styled(
        &text,
        x,
        top,
        LABEL_STYLE,
        with_alpha(c(theme().text), alpha),
    );
}

/// A toggle with its knob at `knob` (0 = off, 1 = on) and a label to the right.
pub fn paint_toggle(rect: Rect, visual: Visual, knob: f32, label: &str) {
    let p = theme();
    let a = alpha_of(visual);
    let (track, label_x) = lead_rect(rect, TRACK_W, TRACK_H);
    let off_track = lerp(c(p.track), c(p.border), visual.hover);
    let fill = lerp(off_track, c(p.accent), knob);
    draw_rounded_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        radius::FULL,
        with_alpha(fill, a),
    );
    let pad = (TRACK_H - KNOB) / 2.0;
    let kx = track.x + pad + (TRACK_W - KNOB - 2.0 * pad) * knob;
    let thumb = lerp(c(p.text_muted), c(p.on_accent), knob);
    draw_circle(
        kx + KNOB / 2.0,
        track.y + TRACK_H / 2.0,
        KNOB / 2.0,
        with_alpha(thumb, a),
    );
    if visual.focused && !visual.disabled {
        paint_focus_ring(track, TRACK_H / 2.0 - 2.0, c(p.surface));
    }
    paint_label(rect, label_x, label, a);
}

/// An interactive toggle. `Response.clicked` means it flipped.
pub fn toggle(id: WidgetId, rect: Rect, on: &mut bool, label: &str, enabled: bool) -> Response {
    let mut res = interact(id, hit_rect(rect), enabled, true);
    res.visual.disabled = !enabled;
    if res.clicked {
        *on = !*on;
    }
    let knob = tween(id.with("knob"), *on as u32 as f32, motion::PANEL_MS);
    paint_toggle(rect, res.visual, knob, label);
    res
}

fn paint_choice_ring(cx: f32, cy: f32, visual: Visual, round: bool) {
    let p = theme();
    let r = Rect::new(cx - BOX / 2.0, cy - BOX / 2.0, BOX, BOX);
    if visual.focused && !visual.disabled {
        paint_focus_ring(
            r,
            if round { BOX / 2.0 } else { radius::CHIP },
            c(p.surface),
        );
    }
}

fn outline_color(visual: Visual) -> Color {
    let p = theme();
    lerp(c(p.text_muted), c(p.text), visual.hover * 0.5)
}

/// A checkbox in state `state` with a label to the right.
pub fn paint_checkbox(rect: Rect, visual: Visual, state: Check, label: &str) {
    let p = theme();
    let a = alpha_of(visual);
    let (b, label_x) = lead_rect(rect, BOX, BOX);
    if state == Check::Off {
        draw_rounded_rectangle_lines(
            b.x,
            b.y,
            b.w,
            b.h,
            radius::CHIP,
            2.0,
            with_alpha(outline_color(visual), a),
        );
    } else {
        draw_rounded_rectangle(b.x, b.y, b.w, b.h, radius::CHIP, with_alpha(c(p.accent), a));
        let icon = if state == Check::On {
            Icon::Check
        } else {
            Icon::Minus
        };
        draw_icon(
            icon,
            b.x + BOX / 2.0,
            b.y + BOX / 2.0,
            18.0,
            with_alpha(c(p.on_accent), a),
        );
    }
    paint_choice_ring(b.x + BOX / 2.0, b.y + BOX / 2.0, visual, false);
    paint_label(rect, label_x, label, a);
}

/// An interactive checkbox. `Response.clicked` means the state changed.
pub fn checkbox(
    id: WidgetId,
    rect: Rect,
    state: &mut Check,
    label: &str,
    enabled: bool,
) -> Response {
    let mut res = interact(id, hit_rect(rect), enabled, true);
    res.visual.disabled = !enabled;
    if res.clicked {
        *state = state.toggled();
    }
    paint_checkbox(rect, res.visual, *state, label);
    res
}

/// One radio row: a ring, a dot when `selected`, and a label.
pub fn paint_radio(rect: Rect, visual: Visual, selected: bool, label: &str) {
    let p = theme();
    let a = alpha_of(visual);
    let (b, label_x) = lead_rect(rect, BOX, BOX);
    let (cx, cy) = (b.x + BOX / 2.0, b.y + BOX / 2.0);
    let ring = if selected {
        c(p.accent)
    } else {
        outline_color(visual)
    };
    draw_circle_lines(cx, cy, BOX / 2.0 - 1.0, 2.0, with_alpha(ring, a));
    if selected {
        draw_circle(cx, cy, 6.0, with_alpha(c(p.accent), a));
    }
    paint_choice_ring(cx, cy, visual, true);
    paint_label(rect, label_x, label, a);
}

/// A vertical group of radio options in 44 px rows; one focus stop for the whole group.
/// Up and Down move the selection (wrapping). `Response.clicked` means the selection changed.
pub fn radio_group(
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    selected: &mut usize,
    enabled: bool,
) -> Response {
    // The group takes focus and the keyboard; the rows below take the pointer.
    let mut group = interact(id, rect, enabled, true);
    group.visual.disabled = !enabled;
    group.clicked = false;
    let n = options.len();
    let before = *selected;
    if n > 0 && group.focused && enabled {
        focus::claim_keys(id, &[KeyCode::Up, KeyCode::Down]);
        if focus::consume(KeyCode::Up) {
            *selected = (*selected + n - 1) % n;
        }
        if focus::consume(KeyCode::Down) {
            *selected = (*selected + 1) % n;
        }
    }
    for (i, label) in options.iter().enumerate() {
        let row = Rect::new(
            rect.x,
            rect.y + i as f32 * size::HIT_MIN,
            rect.w,
            size::HIT_MIN,
        );
        let rid = id.with(i);
        let r = interact(rid, row, enabled, false);
        if r.clicked {
            *selected = i;
            focus::focus(id);
        }
        let visual = Visual {
            focused: group.visual.focused && *selected == i,
            disabled: !enabled,
            selected: *selected == i,
            ..r.visual
        };
        paint_radio(row, visual, *selected == i, label);
    }
    group.clicked = *selected != before;
    group
}

/// The width of a [`filter_chip`] around its label.
pub fn filter_chip_width(label: &str) -> f32 {
    crate::gfx::text_width(label, TextStyle::BodyStrong) + 2.0 * space::S20
}

/// One choice of a row of filters: a pill, light when it is the one in use.
/// `Response.clicked` means it was picked.
pub fn filter_chip(id: WidgetId, rect: Rect, label: &str, selected: bool) -> Response {
    let res = interact(id, hit_rect(rect), true, true);
    let p = theme();
    let (fill, text) = if selected {
        (c(p.text), c(p.bg))
    } else {
        (
            lerp(c(p.surface), c(p.surface_hover), res.visual.hover),
            c(p.text_muted),
        )
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, fill);
    let style = TextStyle::BodyStrong;
    let shown = ellipsize(label, style, (rect.w - 2.0 * space::S12).max(0.0));
    draw_styled(
        &shown,
        rect.x + (rect.w - crate::gfx::text_width(&shown, style)) / 2.0,
        rect.y + (rect.h - style.spec().line_height) / 2.0,
        style,
        text,
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::FULL, c(p.bg));
    }
    res
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;

    const R: Rect = Rect::new(0.0, 0.0, 300.0, 44.0);

    fn tap(x: f32, y: f32, mut draw: impl FnMut() -> Response) -> bool {
        let mut clicked = false;
        frame(FrameInput::default(), || {
            draw();
        });
        frame(press(x, y), || {
            draw();
        });
        frame(release(x, y), || clicked = draw().clicked);
        clicked
    }

    #[test]
    fn toggle_flips_on_click_and_space() {
        let id = WidgetId::new("t");
        let mut on = false;
        assert!(tap(10.0, 10.0, || toggle(id, R, &mut on, "Sound", true)));
        assert!(on);
        // Tab focuses, the next frame sees focus, Space flips back.
        frame(keys(&[KeyCode::Tab]), || {
            toggle(id, R, &mut on, "Sound", true);
        });
        frame(FrameInput::default(), || {
            toggle(id, R, &mut on, "Sound", true);
        });
        frame(keys(&[KeyCode::Space]), || {
            toggle(id, R, &mut on, "Sound", true);
        });
        assert!(!on);
    }

    #[test]
    fn disabled_toggle_ignores_click() {
        reset();
        let id = WidgetId::new("t");
        let mut on = false;
        assert!(!tap(10.0, 10.0, || toggle(id, R, &mut on, "Sound", false)));
        assert!(!on);
    }

    #[test]
    fn checkbox_cycle() {
        assert_eq!(Check::Off.toggled(), Check::On);
        assert_eq!(Check::Mixed.toggled(), Check::On);
        assert_eq!(Check::On.toggled(), Check::Off);
        reset();
        let id = WidgetId::new("c");
        let mut s = Check::Mixed;
        tap(10.0, 10.0, || checkbox(id, R, &mut s, "Tracks", true));
        assert_eq!(s, Check::On);
        tap(10.0, 10.0, || checkbox(id, R, &mut s, "Tracks", true));
        assert_eq!(s, Check::Off);
    }

    #[test]
    fn radio_arrows_change_selection() {
        reset();
        let id = WidgetId::new("r");
        let rect = Rect::new(0.0, 0.0, 300.0, 132.0);
        let opts = ["Both", "Left", "Right"];
        let mut sel = 0usize;
        let mut draw = |input: FrameInput, sel: &mut usize| {
            frame(input, || {
                radio_group(id, rect, &opts, sel, true);
            });
        };
        draw(FrameInput::default(), &mut sel);
        draw(keys(&[KeyCode::Tab]), &mut sel);
        draw(FrameInput::default(), &mut sel);
        draw(keys(&[KeyCode::Down]), &mut sel);
        assert_eq!(sel, 1);
        draw(keys(&[KeyCode::Down]), &mut sel);
        draw(keys(&[KeyCode::Down]), &mut sel);
        assert_eq!(sel, 0, "wraps");
        draw(keys(&[KeyCode::Up]), &mut sel);
        assert_eq!(sel, 2);
        assert_eq!(
            focused(),
            Some(id),
            "arrows did not move focus off the group"
        );
    }

    #[test]
    fn radio_click_selects_row() {
        reset();
        let id = WidgetId::new("r");
        let rect = Rect::new(0.0, 0.0, 300.0, 132.0);
        let opts = ["Both", "Left", "Right"];
        let mut sel = 0usize;
        assert!(tap(10.0, 60.0, || radio_group(
            id, rect, &opts, &mut sel, true
        )));
        assert_eq!(sel, 1);
    }

    #[test]
    fn a_filter_chip_reports_a_click() {
        use crate::ui::kit::testing::{frame, press, release};
        crate::ui::kit::reset();
        let id = WidgetId::new("chip");
        let rect = Rect::new(100.0, 100.0, filter_chip_width("Games"), 48.0);
        let mut picked = false;
        for input in [
            crate::ui::kit::FrameInput::default(),
            press(120.0, 120.0),
            release(120.0, 120.0),
        ] {
            frame(input, || {
                picked |= filter_chip(id, rect, "Games", false).clicked
            });
        }
        assert!(picked);
        assert!(rect.w >= size::HIT_MIN);
        crate::ui::kit::reset();
    }
}
