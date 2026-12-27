//! Segmented control, slider and stepper. The segmented control and the slider are each one
//! focus stop that claims its arrow keys while focused; the stepper's two buttons are
//! separate icon buttons.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::ops::RangeInclusive;

use neothesia_core::design::studio::{TextStyle, motion, radius, size, space};

use super::anim::tween;
use super::button::{ButtonKind, hit_rect, icon_button, lerp, with_alpha};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    Color, KeyCode, draw_circle, draw_rounded_rectangle, draw_styled, ellipsize, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const DISABLED_ALPHA: f32 = 0.4;
const SEG_PAD: f32 = space::S4;
const SEG_TEXT: TextStyle = TextStyle::Small;
const TRACK_H: f32 = 6.0;
const KNOB: f32 = 24.0;
const HALO: f32 = 4.0;
const HALO_ALPHA: f32 = 0.35;
const LABEL_ROW: f32 = 28.0;
const PAGE_STEPS: f32 = 10.0;

fn alpha_of(visual: Visual) -> f32 {
    if visual.disabled { DISABLED_ALPHA } else { 1.0 }
}

fn centred_top(rect: Rect, style: TextStyle) -> f32 {
    rect.y + rect.h / 2.0 - style.spec().line_height / 2.0
}

// ---------------------------------------------------------------- segmented control

/// Each segment's rect; their widths are proportional to `weights`.
fn segment_rects_by(rect: Rect, weights: &[f32]) -> Vec<Rect> {
    let inner = rect.inset(SEG_PAD);
    let total: f32 = weights.iter().sum::<f32>().max(f32::EPSILON);
    let mut x = inner.x;
    weights
        .iter()
        .map(|w| {
            let seg = Rect::new(x, inner.y, inner.w * w / total, inner.h);
            x += seg.w;
            seg
        })
        .collect()
}

fn segment_rects(rect: Rect, n: usize) -> Vec<Rect> {
    segment_rects_by(rect, &vec![1.0; n])
}

const FIT_PAD: f32 = 16.0;
const FIT_PAD_COMPACT: f32 = 12.0;

fn fit_pad(compact: bool) -> f32 {
    if compact { FIT_PAD_COMPACT } else { FIT_PAD }
}

/// The weights of a fitted segmented control: each label plus 16 px either side.
fn fit_weights(options: &[&str], pad: f32) -> Vec<f32> {
    options
        .iter()
        .map(|o| text_width(o, SEG_TEXT) + 2.0 * pad)
        .collect()
}

/// Each segment's rect in a [`segmented_fit`] control at `rect`, for a screen that dims one
/// option it cannot offer.
pub fn segmented_fit_rects(rect: Rect, options: &[&str], compact: bool) -> Vec<Rect> {
    segment_rects_by(rect, &fit_weights(options, fit_pad(compact)))
}

/// The width of a segmented control whose segments fit their labels.
pub fn segmented_fit_width(options: &[&str], compact: bool) -> f32 {
    fit_weights(options, fit_pad(compact)).iter().sum::<f32>() + 2.0 * SEG_PAD
}

/// A segmented control with the selection pill at `pos` (a segment index, fractional while
/// it slides).
pub fn paint_segmented(rect: Rect, visual: Visual, options: &[&str], pos: f32) {
    paint_segments(
        rect,
        visual,
        &vec![1.0; options.len()],
        Some(pos),
        |i, seg, fg, a| {
            let text = ellipsize(options[i], SEG_TEXT, (seg.w - 2.0 * space::S8).max(0.0));
            let x = seg.x + (seg.w - text_width(&text, SEG_TEXT)) / 2.0;
            draw_styled(
                &text,
                x,
                centred_top(seg, SEG_TEXT),
                SEG_TEXT,
                with_alpha(fg, a),
            );
        },
    );
}

/// A segmented control whose segments hold icons.
pub fn paint_icon_segmented(rect: Rect, visual: Visual, icons: &[Icon], pos: f32) {
    paint_segments(
        rect,
        visual,
        &vec![1.0; icons.len()],
        Some(pos),
        |i, seg, fg, a| {
            draw_icon(
                icons[i],
                seg.x + seg.w / 2.0,
                seg.y + seg.h / 2.0,
                20.0,
                with_alpha(fg, a),
            );
        },
    );
}

/// The frame of a segmented control: the track, the pill at `pos` (none without a selection)
/// and the focus ring; `content` draws segment `i` in `seg` with the colour `fg` and the
/// disabled alpha.
fn paint_segments(
    rect: Rect,
    visual: Visual,
    weights: &[f32],
    pos: Option<f32>,
    content: impl Fn(usize, Rect, Color, f32),
) {
    let n = weights.len();
    let p = theme();
    let a = alpha_of(visual);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(c(p.surface_raised), a),
    );
    let segs = segment_rects_by(rect, weights);
    let Some(first) = segs.first() else { return };
    let pos = pos.map(|v| v.clamp(0.0, (n - 1) as f32));
    if let Some(pos) = pos {
        // The pill slides between neighbouring segments, changing width as it goes.
        let (lo, t) = (pos.floor() as usize, pos.fract());
        let (a_seg, b_seg) = (segs[lo], segs[(lo + 1).min(n - 1)]);
        let pill = Rect::new(
            a_seg.x + (b_seg.x - a_seg.x) * t,
            first.y,
            a_seg.w + (b_seg.w - a_seg.w) * t,
            first.h,
        );
        draw_rounded_rectangle(
            pill.x,
            pill.y,
            pill.w,
            pill.h,
            radius::CHIP,
            with_alpha(c(p.accent), a),
        );
    }
    for (i, seg) in segs.iter().enumerate() {
        let near = pos.map_or(0.0, |pos| (1.0 - (pos - i as f32).abs()).clamp(0.0, 1.0));
        let fg = lerp(c(p.text_muted), c(p.on_accent), near);
        content(i, *seg, fg, a);
    }
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
}

/// An interactive segmented control. Left and Right change the selection without wrapping.
/// `Response.clicked` means the selection changed.
pub fn segmented(
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    selected: &mut usize,
    enabled: bool,
) -> Response {
    segmented_with(
        id,
        rect,
        &vec![1.0; options.len()],
        selected,
        enabled,
        |visual, pos| {
            paint_segmented(rect, visual, options, pos);
        },
    )
}

/// [`segmented`] whose segments fit their labels (see [`segmented_fit_width`] for `rect.w`).
pub fn segmented_fit(
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    selected: &mut usize,
    compact: bool,
    enabled: bool,
) -> Response {
    let weights = fit_weights(options, fit_pad(compact));
    segmented_with(id, rect, &weights, selected, enabled, |visual, pos| {
        paint_segmented_fit(rect, visual, options, pos, compact);
    })
}

/// [`paint_segmented`] whose segments fit their labels, for a screen that hit-tests them
/// itself with [`segmented_fit_rects`].
pub fn paint_segmented_fit(rect: Rect, visual: Visual, options: &[&str], pos: f32, compact: bool) {
    let weights = fit_weights(options, fit_pad(compact));
    paint_segments(rect, visual, &weights, Some(pos), |i, seg, fg, a| {
        let text = ellipsize(options[i], SEG_TEXT, (seg.w - 2.0 * space::S8).max(0.0));
        let x = seg.x + (seg.w - text_width(&text, SEG_TEXT)) / 2.0;
        draw_styled(
            &text,
            x,
            centred_top(seg, SEG_TEXT),
            SEG_TEXT,
            with_alpha(fg, a),
        );
    });
}

/// [`segmented_fit`] for a choice that may be unset (`selected` is `None`: no pill). Returns
/// the segment the player picked this frame, even when it is the one already shown; Left and
/// Right pick the neighbour (the first one from no selection).
pub fn segmented_fit_pick(
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    selected: Option<usize>,
    compact: bool,
    enabled: bool,
) -> Option<usize> {
    let weights = fit_weights(options, fit_pad(compact));
    let n = options.len();
    let mut group = interact(id, hit_rect(rect), enabled, true);
    group.clicked = false;
    let mut picked = None;
    if n > 0 {
        if group.focused {
            focus::claim_keys(id, &[KeyCode::Left, KeyCode::Right]);
            let at = selected.unwrap_or(0).min(n - 1);
            if focus::consume(KeyCode::Left) {
                picked = Some(if selected.is_some() {
                    at.saturating_sub(1)
                } else {
                    0
                });
            }
            if focus::consume(KeyCode::Right) {
                picked = Some(if selected.is_some() {
                    (at + 1).min(n - 1)
                } else {
                    0
                });
            }
        }
        for (i, seg) in segment_rects_by(rect, &weights).into_iter().enumerate() {
            if interact(id.with(i), seg, enabled, false).clicked {
                picked = Some(i);
                focus::focus(id);
            }
        }
    }
    let pos = tween(
        id.with("sel"),
        selected.unwrap_or(0) as f32,
        motion::PANEL_MS,
    );
    let pos = selected.map(|_| pos);
    paint_segments(rect, group.visual, &weights, pos, |i, seg, fg, a| {
        let text = ellipsize(options[i], SEG_TEXT, (seg.w - 2.0 * space::S8).max(0.0));
        let x = seg.x + (seg.w - text_width(&text, SEG_TEXT)) / 2.0;
        draw_styled(
            &text,
            x,
            centred_top(seg, SEG_TEXT),
            SEG_TEXT,
            with_alpha(fg, a),
        );
    });
    picked
}

/// [`segmented`] with an icon in each segment.
pub fn icon_segmented(
    id: WidgetId,
    rect: Rect,
    icons: &[Icon],
    selected: &mut usize,
    enabled: bool,
) -> Response {
    segmented_with(
        id,
        rect,
        &vec![1.0; icons.len()],
        selected,
        enabled,
        |visual, pos| {
            paint_icon_segmented(rect, visual, icons, pos);
        },
    )
}

fn segmented_with(
    id: WidgetId,
    rect: Rect,
    weights: &[f32],
    selected: &mut usize,
    enabled: bool,
    paint: impl FnOnce(Visual, f32),
) -> Response {
    let n = weights.len();
    // The group takes focus and the keyboard; the segments take the pointer.
    let mut group = interact(id, hit_rect(rect), enabled, true);
    group.clicked = false;
    let before = *selected;
    if n > 0 {
        *selected = (*selected).min(n - 1);
        if group.focused {
            focus::claim_keys(id, &[KeyCode::Left, KeyCode::Right]);
            if focus::consume(KeyCode::Left) {
                *selected = selected.saturating_sub(1);
            }
            if focus::consume(KeyCode::Right) {
                *selected = (*selected + 1).min(n - 1);
            }
        }
        for (i, seg) in segment_rects_by(rect, weights).into_iter().enumerate() {
            if interact(id.with(i), seg, enabled, false).clicked {
                *selected = i;
                focus::focus(id);
            }
        }
    }
    let pos = tween(id.with("sel"), *selected as f32, motion::PANEL_MS);
    paint(group.visual, pos);
    group.clicked = *selected != before;
    group
}

// ---------------------------------------------------------------- slider

/// The span the knob's centre travels along: the 44 px interaction row at the bottom of
/// `rect`, inset by the knob radius on both sides.
pub fn slider_track(rect: Rect) -> Rect {
    let r = Rect::new(rect.x, rect.bottom() - size::HIT_MIN, rect.w, size::HIT_MIN);
    Rect::new(r.x + KNOB / 2.0, r.y, (r.w - KNOB).max(1.0), r.h)
}

/// The value at grid index `idx` from the range start, clamped into the range.
fn value_at(idx: f32, range: &RangeInclusive<f32>, step: f32) -> f32 {
    (*range.start() + idx * step).clamp(*range.start(), *range.end())
}

/// The grid index nearest to `value`.
fn index_of(value: f32, range: &RangeInclusive<f32>, step: f32) -> f32 {
    ((value - *range.start()) / step).round()
}

thread_local! {
    /// Distance from the knob centre to the pointer at the start of a drag, per slider.
    static GRABS: RefCell<Grabs> = RefCell::new(Grabs::default());
}

#[derive(Default)]
struct Grabs {
    map: HashMap<WidgetId, f32>,
    touched: HashSet<WidgetId>,
}

pub(super) fn grabs_begin_frame() {
    GRABS.with_borrow_mut(|g| g.touched.clear());
}

/// Drop grab offsets of sliders that were not drawn this frame.
pub(super) fn grabs_end_frame() {
    GRABS.with_borrow_mut(|g| {
        let Grabs { map, touched } = &mut *g;
        map.retain(|id, _| touched.contains(id));
    });
}

pub(super) fn grabs_reset() {
    GRABS.with_borrow_mut(|g| *g = Grabs::default());
}

/// A slider showing `fraction` (0..=1) of its track, with `label` at the left and the
/// formatted value `shown` at the right of the row above it.
pub fn paint_slider_row(rect: Rect, visual: Visual, fraction: f32, label: &str, shown: &str) {
    let p = theme();
    let a = alpha_of(visual);
    let value_w = text_width(shown, TextStyle::BodyStrong);
    let row = Rect::new(rect.x, rect.y, rect.w, LABEL_ROW);
    let label = ellipsize(
        label,
        TextStyle::Small,
        (rect.w - value_w - space::S12).max(0.0),
    );
    draw_styled(
        &label,
        row.x,
        centred_top(row, TextStyle::Small),
        TextStyle::Small,
        with_alpha(c(p.text_muted), a),
    );
    draw_styled(
        shown,
        row.right() - value_w,
        centred_top(row, TextStyle::BodyStrong),
        TextStyle::BodyStrong,
        with_alpha(c(p.text), a),
    );
    paint_slider(rect, fraction, visual);
}

/// A slider's track and knob at `t` (0..=1) along it, in the 44 px row at the bottom of
/// `rect` (see [`slider_track`]); the paint-only half of [`slider`].
pub fn paint_slider(rect: Rect, t: f32, visual: Visual) {
    let p = theme();
    let a = alpha_of(visual);
    let fraction = t;
    let t = slider_track(rect);
    let cy = t.y + t.h / 2.0;
    let f = fraction.clamp(0.0, 1.0);
    let (x0, x1) = (t.x - KNOB / 2.0, t.right() + KNOB / 2.0);
    draw_rounded_rectangle(
        x0,
        cy - TRACK_H / 2.0,
        x1 - x0,
        TRACK_H,
        radius::FULL,
        with_alpha(c(p.track), a),
    );
    let kx = t.x + t.w * f;
    draw_rounded_rectangle(
        x0,
        cy - TRACK_H / 2.0,
        (kx - x0).max(TRACK_H),
        TRACK_H,
        radius::FULL,
        with_alpha(c(p.accent), a),
    );
    let halo = HALO_ALPHA * (0.6 + 0.4 * visual.hover) + if visual.pressed { 0.15 } else { 0.0 };
    draw_circle(kx, cy, KNOB / 2.0 + HALO, with_alpha(c(p.accent), halo * a));
    draw_circle(kx, cy, KNOB / 2.0, with_alpha(c(p.text), a));
    if visual.focused && !visual.disabled {
        paint_focus_ring(
            Rect::new(kx - KNOB / 2.0, cy - KNOB / 2.0, KNOB, KNOB),
            KNOB / 2.0,
            c(p.surface),
        );
    }
}

/// An interactive slider. A press on the track or knob starts a drag that follows the pointer
/// until release, even outside `rect`. Left and Right move one `step`, PageUp and PageDown
/// ten. `Response.clicked` means the value changed.
#[allow(clippy::too_many_arguments)]
pub fn slider(
    id: WidgetId,
    rect: Rect,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    label: &str,
    format: fn(f32) -> String,
    enabled: bool,
) -> Response {
    let (res, fraction) = slider_core(id, rect, value, range, step, enabled);
    paint_slider_row(rect, res.visual, fraction, label, &format(*value));
    res
}

/// [`slider`] without its label row: only the track and knob are drawn, in the 44 px row at
/// the bottom of `rect`, for a caller that draws its own label and value.
pub fn slider_bare(
    id: WidgetId,
    rect: Rect,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    enabled: bool,
) -> Response {
    let (res, fraction) = slider_core(id, rect, value, range, step, enabled);
    paint_slider(rect, fraction, res.visual);
    res
}

/// The interaction shared by [`slider`] and [`slider_bare`]; returns the response and the
/// knob's position as a fraction of the track.
fn slider_core(
    id: WidgetId,
    rect: Rect,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f32,
    enabled: bool,
) -> (Response, f32) {
    let t = slider_track(rect);
    let hit = Rect::new(rect.x, t.y, rect.w, t.h);
    let mut res = interact(id, hit, enabled, true);
    let before = *value;
    let (lo, hi) = (*range.start(), *range.end());
    let mut next = before;

    // `interact` keeps the press latched on this id until release, so `pressed` is the drag
    // (the pointer may be anywhere); a single-frame tap has no latch but is inside.
    let ptr = input::input();
    let started = res.hovered && ptr.primary_pressed;
    let dragging = res.visual.pressed || started;
    if dragging {
        super::interact::claim_drag(id);
    }
    GRABS.with_borrow_mut(|g| {
        g.touched.insert(id);
        if !dragging {
            g.map.remove(&id);
            return;
        }
        if started {
            // Grabbing the knob keeps the value; a press elsewhere on the track jumps.
            let f = if hi > lo {
                (before - lo) / (hi - lo)
            } else {
                0.0
            };
            let off = ptr.pointer.0 - (t.x + t.w * f.clamp(0.0, 1.0));
            g.map
                .insert(id, if off.abs() <= KNOB / 2.0 { off } else { 0.0 });
            if off.abs() <= KNOB / 2.0 {
                return;
            }
        }
        let off = g.map.get(&id).copied().unwrap_or(0.0);
        if hi > lo && step > 0.0 {
            let f = ((ptr.pointer.0 - off - t.x) / t.w).clamp(0.0, 1.0);
            next = value_at(index_of(lo + f * (hi - lo), &range, step), &range, step);
        }
    });
    if res.focused && step > 0.0 {
        focus::claim_keys(
            id,
            &[
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::PageUp,
                KeyCode::PageDown,
            ],
        );
        let mut delta = 0.0;
        if focus::consume(KeyCode::Left) {
            delta -= 1.0;
        }
        if focus::consume(KeyCode::Right) {
            delta += 1.0;
        }
        if focus::consume(KeyCode::PageDown) {
            delta -= PAGE_STEPS;
        }
        if focus::consume(KeyCode::PageUp) {
            delta += PAGE_STEPS;
        }
        if delta != 0.0 {
            next = value_at(index_of(next, &range, step) + delta, &range, step);
        }
    }
    // Only a move of at least half a step counts, so the caller's value is never rewritten
    // by rounding noise.
    let changed = (next - before).abs() > step / 2.0;
    if changed {
        *value = next;
    }
    let fraction = if hi > lo {
        (*value - lo) / (hi - lo)
    } else {
        0.0
    };
    res.clicked = changed;
    (res, fraction)
}

// ---------------------------------------------------------------- stepper

/// The stepper's frame and centre text; the two buttons are drawn by [`stepper`] (or by
/// `paint_icon_button` in the gallery).
pub fn paint_stepper_body(rect: Rect, enabled: bool, shown: &str) {
    let p = theme();
    let a = if enabled { 1.0 } else { DISABLED_ALPHA };
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(c(p.surface_raised), a),
    );
    let mid = Rect::new(
        rect.x + rect.h,
        rect.y,
        (rect.w - 2.0 * rect.h).max(0.0),
        rect.h,
    );
    let text = ellipsize(shown, TextStyle::BodyStrong, mid.w);
    let x = mid.x + (mid.w - text_width(&text, TextStyle::BodyStrong)) / 2.0;
    draw_styled(
        &text,
        x,
        centred_top(mid, TextStyle::BodyStrong),
        TextStyle::BodyStrong,
        with_alpha(c(p.text), a),
    );
}

/// A stepper: a minus button, the formatted value, a plus button. Each button is disabled at
/// its end of the range. `Response.clicked` means the value changed.
pub fn stepper(
    id: WidgetId,
    rect: Rect,
    value: &mut i32,
    range: RangeInclusive<i32>,
    step: i32,
    format: fn(i32) -> String,
    enabled: bool,
) -> Response {
    let (lo, hi) = (*range.start(), *range.end());
    let before = *value;
    *value = (*value).clamp(lo, hi);
    paint_stepper_body(rect, enabled, &format(*value));
    let b = rect.h;
    let minus = Rect::new(rect.x, rect.y, b, b);
    let plus = Rect::new(rect.right() - b, rect.y, b, b);
    let dec = icon_button(
        id.with("minus"),
        minus,
        Icon::Minus,
        "Decrease",
        ButtonKind::Ghost,
        enabled && *value > lo,
    );
    let inc = icon_button(
        id.with("plus"),
        plus,
        Icon::Plus,
        "Increase",
        ButtonKind::Ghost,
        enabled && *value < hi,
    );
    if dec.clicked {
        *value = (*value - step).max(lo);
    }
    if inc.clicked {
        *value = (*value + step).min(hi);
    }
    Response {
        clicked: *value != before,
        hovered: dec.hovered || inc.hovered,
        focused: dec.focused || inc.focused,
        visual: Visual {
            disabled: !enabled,
            ..Visual::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::gfx::KeyCode;
    use crate::ui::theme::with_reduce_motion;

    const SLIDER: Rect = Rect::new(100.0, 100.0, 400.0, 82.0);
    const SEG: Rect = Rect::new(0.0, 0.0, 360.0, 52.0);
    const STEP: Rect = Rect::new(0.0, 0.0, 300.0, 48.0);

    fn pct(v: f32) -> String {
        format!("{v:.0} %")
    }

    fn bpm(v: i32) -> String {
        format!("{v} BPM")
    }

    /// Tab to focus the widget drawn by `draw`, then settle one frame.
    fn focus_it(mut draw: impl FnMut(FrameInput)) {
        draw(FrameInput::default());
        draw(keys(&[KeyCode::Tab]));
        draw(FrameInput::default());
    }

    #[test]
    fn fitted_segments_follow_their_labels_and_icons_switch() {
        with_reduce_motion(true, || {
            let opts = ["All 243", "My folders 212"];
            let rect = Rect::new(0.0, 0.0, segmented_fit_width(&opts, false), 48.0);
            let mut sel = 0;
            let id = WidgetId::new("fit");
            let segs = segment_rects_by(rect, &fit_weights(&opts, FIT_PAD));
            assert_eq!(
                segs,
                segmented_fit_rects(rect, &opts, false),
                "the public rects are the ones that take the clicks"
            );
            assert!(
                segs[1].w > segs[0].w,
                "the longer label gets the wider segment"
            );
            let (x, y) = (segs[1].x + 10.0, 24.0);
            for input in [FrameInput::default(), press(x, y), release(x, y)] {
                frame(input, || {
                    segmented_fit(id, rect, &opts, &mut sel, false, true);
                });
            }
            assert_eq!(sel, 1);
            let mut view = 0;
            let rect = Rect::new(0.0, 100.0, 96.0, 48.0);
            let id = WidgetId::new("icons");
            frame(FrameInput::default(), || {
                icon_segmented(id, rect, &[Icon::Grid, Icon::List], &mut view, true);
            });
            frame(keys(&[KeyCode::Tab]), || {
                icon_segmented(id, rect, &[Icon::Grid, Icon::List], &mut view, true);
            });
            frame(keys(&[KeyCode::Right]), || {
                icon_segmented(id, rect, &[Icon::Grid, Icon::List], &mut view, true);
            });
            assert_eq!(view, 1);
        });
    }

    #[test]
    fn a_choice_that_may_be_unset_reports_every_pick() {
        with_reduce_motion(true, || {
            let opts = ["Left hand", "Right hand"];
            let rect = Rect::new(0.0, 0.0, segmented_fit_width(&opts, false), 48.0);
            let id = WidgetId::new("pick");
            let segs = segmented_fit_rects(rect, &opts, false);
            let click = |sel: Option<usize>, seg: Rect| {
                let (x, y) = (seg.x + 10.0, 24.0);
                let mut got = None;
                for input in [FrameInput::default(), press(x, y), release(x, y)] {
                    frame(input, || {
                        got = got.or(segmented_fit_pick(id, rect, &opts, sel, false, true))
                    });
                }
                got
            };
            assert_eq!(click(None, segs[1]), Some(1), "a pick from no selection");
            assert_eq!(
                click(Some(1), segs[1]),
                Some(1),
                "the shown one is reported too"
            );
            assert_eq!(click(Some(1), segs[0]), Some(0));
            // Disabled: nothing is picked.
            let (x, y) = (segs[0].x + 10.0, 24.0);
            let mut got = None;
            for input in [FrameInput::default(), press(x, y), release(x, y)] {
                frame(input, || {
                    got = got.or(segmented_fit_pick(id, rect, &opts, None, false, false))
                });
            }
            assert_eq!(got, None);
        });
    }

    fn slider_frame(input: FrameInput, v: &mut f32, range: RangeInclusive<f32>) -> Response {
        let mut out = Response::default();
        frame(input, || {
            out = slider(
                WidgetId::new("s"),
                SLIDER,
                v,
                range,
                5.0,
                "Speed",
                pct,
                true,
            );
        });
        out
    }

    #[test]
    fn slider_clamps_and_steps() {
        reset();
        let mut v = 50.0;
        focus_it(|i| {
            slider_frame(i, &mut v, 50.0..=150.0);
        });
        slider_frame(keys(&[KeyCode::Left]), &mut v, 50.0..=150.0);
        assert_eq!(v, 50.0, "Left at the minimum stays");
        let r = slider_frame(keys(&[KeyCode::Right]), &mut v, 50.0..=150.0);
        assert_eq!(v, 55.0);
        assert!(r.clicked, "clicked means the value changed");
        slider_frame(keys(&[KeyCode::PageUp]), &mut v, 50.0..=150.0);
        assert_eq!(v, 105.0, "PageUp moves ten steps");
        slider_frame(keys(&[KeyCode::PageUp]), &mut v, 50.0..=150.0);
        slider_frame(keys(&[KeyCode::PageUp]), &mut v, 50.0..=150.0);
        assert_eq!(v, 150.0, "clamped at the maximum");
        slider_frame(keys(&[KeyCode::PageDown]), &mut v, 50.0..=150.0);
        assert_eq!(v, 100.0);
        assert_eq!(focused(), Some(WidgetId::new("s")), "arrows keep focus");
    }

    #[test]
    fn slider_drag_maps_pointer_to_value() {
        reset();
        let mut v = 100.0;
        let range = 0.0..=200.0;
        let t = slider_track(SLIDER);
        slider_frame(FrameInput::default(), &mut v, range.clone());
        let y = t.y + t.h / 2.0;
        slider_frame(press(t.x + t.w / 2.0, y), &mut v, range.clone());
        assert_eq!(v, 100.0, "a press at the middle");
        let held = |x| FrameInput {
            primary_down: true,
            ..at(x, y)
        };
        slider_frame(held(t.x + t.w * 0.25), &mut v, range.clone());
        assert_eq!(v, 50.0);
        // The drag follows the pointer outside the rect, clamped to the ends.
        slider_frame(held(t.right() + 300.0), &mut v, range.clone());
        assert_eq!(v, 200.0);
        slider_frame(held(t.x - 300.0), &mut v, range.clone());
        assert_eq!(v, 0.0);
        slider_frame(release(t.x + t.w * 0.75, y), &mut v, range.clone());
        slider_frame(held(t.x + t.w * 0.75), &mut v, range.clone());
        assert_eq!(v, 0.0, "after release the pointer no longer drags");
    }

    #[test]
    fn slider_bare_steps_like_slider_and_draws_no_label() {
        reset();
        let mut v = 50.0;
        let mut drawn = Vec::new();
        let mut frame_bare = |input: FrameInput, v: &mut f32| {
            let mut res = Response::default();
            drawn = crate::gfx::record::capture(|| {
                frame(input, || {
                    res = slider_bare(WidgetId::new("b"), SLIDER, v, 50.0..=150.0, 5.0, true);
                });
            });
            res
        };
        focus_it(|i| {
            frame_bare(i, &mut v);
        });
        let r = frame_bare(keys(&[KeyCode::Right]), &mut v);
        assert_eq!(v, 55.0);
        assert!(r.clicked);
        assert!(drawn.is_empty(), "no label row: {drawn:?}");
    }

    #[test]
    fn slider_click_on_track_sets_value() {
        reset();
        let mut v = 0.0;
        let t = slider_track(SLIDER);
        let tap = FrameInput {
            primary_pressed: true,
            primary_released: true,
            ..at(t.x + t.w * 0.75, t.y + t.h / 2.0)
        };
        slider_frame(FrameInput::default(), &mut v, 0.0..=200.0);
        slider_frame(tap, &mut v, 0.0..=200.0);
        assert_eq!(v, 150.0);
    }

    #[test]
    fn segmented_arrows_wrap_false() {
        reset();
        let id = WidgetId::new("g");
        let opts = ["Watch", "Practice", "Perform"];
        let mut sel = 1usize;
        let draw = |input: FrameInput, sel: &mut usize| {
            frame(input, || {
                segmented(id, SEG, &opts, sel, true);
            });
        };
        draw(FrameInput::default(), &mut sel);
        draw(keys(&[KeyCode::Tab]), &mut sel);
        draw(FrameInput::default(), &mut sel);
        draw(keys(&[KeyCode::Right]), &mut sel);
        assert_eq!(sel, 2);
        draw(keys(&[KeyCode::Right]), &mut sel);
        assert_eq!(sel, 2, "Right on the last segment stays there");
        draw(keys(&[KeyCode::Left]), &mut sel);
        draw(keys(&[KeyCode::Left]), &mut sel);
        draw(keys(&[KeyCode::Left]), &mut sel);
        assert_eq!(sel, 0, "Left on the first segment stays there");
        assert_eq!(focused(), Some(id));
    }

    #[test]
    fn segmented_click_selects_segment() {
        reset();
        let id = WidgetId::new("g");
        let opts = ["Watch", "Practice", "Perform"];
        let mut sel = 0usize;
        let draw = |input: FrameInput, sel: &mut usize| {
            frame(input, || {
                segmented(id, SEG, &opts, sel, true);
            });
        };
        draw(FrameInput::default(), &mut sel);
        draw(press(300.0, 26.0), &mut sel);
        draw(release(300.0, 26.0), &mut sel);
        assert_eq!(sel, 2);
        assert_eq!(focused(), Some(id), "the group takes focus");
    }

    #[test]
    fn stepper_buttons_disable_at_bounds() {
        reset();
        let mut v = 60;
        let draw = |input: FrameInput, v: &mut i32| {
            let mut out = Response::default();
            frame(input, || {
                out = stepper(WidgetId::new("t"), STEP, v, 60..=62, 1, bpm, true);
            });
            out
        };
        draw(FrameInput::default(), &mut v);
        // "-" is disabled at the minimum.
        draw(press(24.0, 24.0), &mut v);
        draw(release(24.0, 24.0), &mut v);
        assert_eq!(v, 60);
        // "+" twice reaches the maximum, a third press does nothing.
        for i in 0..3 {
            draw(press(276.0, 24.0), &mut v);
            let r = draw(release(276.0, 24.0), &mut v);
            assert_eq!(
                r.clicked,
                i < 2,
                "the third press at the maximum is ignored"
            );
        }
        assert_eq!(v, 62);
        // "-" works again.
        draw(press(24.0, 24.0), &mut v);
        draw(release(24.0, 24.0), &mut v);
        assert_eq!(v, 61);
    }

    #[test]
    fn press_on_knob_off_centre_keeps_value() {
        reset();
        let mut v = 100.0;
        let range = 0.0..=200.0;
        let t = slider_track(SLIDER);
        let y = t.y + t.h / 2.0;
        let kx = t.x + t.w / 2.0;
        slider_frame(FrameInput::default(), &mut v, range.clone());
        slider_frame(press(kx + 10.0, y), &mut v, range.clone());
        assert_eq!(v, 100.0, "grabbing the knob off centre does not move it");
        let held = |x| FrameInput {
            primary_down: true,
            ..at(x, y)
        };
        slider_frame(held(kx + 30.0), &mut v, range.clone());
        let expect = 100.0 + 20.0 / t.w * 200.0;
        assert!((v - expect).abs() <= 2.5, "{v} vs {expect} (step 5)");
    }

    #[test]
    fn fractional_step_no_spurious_change() {
        reset();
        let mut v = 0.95f32;
        let range = 0.5..=1.5;
        let draw = |input: FrameInput, v: &mut f32| {
            let mut out = Response::default();
            frame(input, || {
                out = slider(
                    WidgetId::new("f"),
                    SLIDER,
                    v,
                    range.clone(),
                    0.05,
                    "X",
                    |_| String::new(),
                    true,
                );
            });
            out
        };
        let r = draw(FrameInput::default(), &mut v);
        assert_eq!(v.to_bits(), 0.95f32.to_bits());
        assert!(!r.clicked);
        draw(keys(&[KeyCode::Tab]), &mut v);
        draw(FrameInput::default(), &mut v);
        let r = draw(keys(&[KeyCode::Right]), &mut v);
        assert!(r.clicked);
        assert!((v - 1.0).abs() < 1e-6, "{v}");
    }

    #[test]
    fn disabled_segmented_slider_stepper_ignore_input_and_focus() {
        crate::ui::theme::with_reduce_motion(true, || {
            let (mut sel, mut val, mut num) = (0usize, 100.0f32, 61i32);
            let t = slider_track(SLIDER);
            let step_plus = (STEP.right() - STEP.h / 2.0, STEP.y + STEP.h / 2.0);
            let mut vis = (Visual::default(), Visual::default(), Visual::default());
            let mut run = |input: FrameInput, sel: &mut usize, val: &mut f32, num: &mut i32| {
                frame(input, || {
                    vis.0 =
                        segmented(WidgetId::new("seg"), SEG, &["a", "b", "c"], sel, false).visual;
                    vis.1 = slider(
                        WidgetId::new("sl"),
                        SLIDER,
                        val,
                        0.0..=200.0,
                        5.0,
                        "V",
                        pct,
                        false,
                    )
                    .visual;
                    vis.2 = stepper(WidgetId::new("st"), STEP, num, 60..=62, 1, bpm, false).visual;
                });
            };
            run(FrameInput::default(), &mut sel, &mut val, &mut num);
            // Click the last segment, the slider's right end and the stepper's plus.
            for (x, y) in [(340.0, 26.0), (t.right(), t.y + t.h / 2.0), step_plus] {
                run(press(x, y), &mut sel, &mut val, &mut num);
                run(release(x, y), &mut sel, &mut val, &mut num);
            }
            run(
                keys(&[crate::gfx::KeyCode::Tab]),
                &mut sel,
                &mut val,
                &mut num,
            );
            run(
                keys(&[crate::gfx::KeyCode::Right]),
                &mut sel,
                &mut val,
                &mut num,
            );
            assert_eq!(
                (sel, val, num),
                (0, 100.0, 61),
                "no input reached the widgets"
            );
            assert!(focused().is_none(), "disabled widgets are skipped by focus");
            assert!(vis.0.disabled && vis.1.disabled && vis.2.disabled);
        });
    }
}
