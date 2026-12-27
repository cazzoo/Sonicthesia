//! Progress components: a thin progress bar, a progress ring and the weekly bar chart.

use std::f32::consts::{FRAC_PI_2, TAU};

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::display::{ChipTone, tone_color};
use crate::gfx::{
    Color, draw_arc, draw_rounded_rectangle, draw_styled, draw_styled_ellipsized, ellipsize,
    text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const BAR_H: f32 = 6.0;
const BAR_LABEL_GAP: f32 = 10.0;
const RING_STROKE: f32 = 10.0;
const STUB_H: f32 = 4.0;
const SERIES_MIN_H: f32 = 3.0;
const CHART_GAP: f32 = 14.0;
const CHART_TEXT_GAP: f32 = space::S8;

/// The value limited to 0..=1; NaN counts as 0.
fn clamp01(value: f32) -> f32 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, 1.0)
    }
}

/// A 6 px track with a filled value. With a label or value text, a text row sits above it;
/// `rect.y` is the top of that row (or of the track when there is no text).
pub fn progress_bar(
    rect: Rect,
    value: f32,
    tone: ChipTone,
    label: Option<&str>,
    value_text: Option<&str>,
) {
    let p = theme();
    let style = TextStyle::Body;
    let mut y = rect.y;
    if label.is_some() || value_text.is_some() {
        let line = style.spec().line_height;
        let value_w = value_text.map_or(0.0, |t| text_width(t, TextStyle::BodyStrong));
        if let Some(t) = value_text {
            draw_styled(
                t,
                rect.right() - value_w,
                y,
                TextStyle::BodyStrong,
                c(p.text),
            );
        }
        if let Some(t) = label {
            let gap = if value_text.is_some() {
                space::S12
            } else {
                0.0
            };
            draw_styled_ellipsized(
                t,
                rect.x,
                y,
                (rect.w - value_w - gap).max(0.0),
                style,
                c(p.text_muted),
            );
        }
        y += line + BAR_LABEL_GAP;
    }
    draw_rounded_rectangle(rect.x, y, rect.w, BAR_H, radius::FULL, c(p.track));
    let w = rect.w * clamp01(value);
    if w > 0.0 {
        draw_rounded_rectangle(
            rect.x,
            y,
            w.max(BAR_H.min(rect.w)),
            BAR_H,
            radius::FULL,
            tone_color(tone),
        );
    }
}

/// The start angle of a [`spinner`] arc: one turn in 0.8 s, still when motion is reduced.
fn spinner_start(now: f64, reduced: bool) -> f32 {
    if reduced {
        0.0
    } else {
        TAU * ((now % 0.8) / 0.8) as f32
    }
}

/// A busy ring of diameter `d` centred at (`cx`, `cy`): a track with a three-quarter arc turning on it.
pub fn spinner(cx: f32, cy: f32, d: f32, tone: ChipTone) {
    let p = theme();
    let thickness = (d / 8.0).max(2.0);
    let r = (d - thickness) / 2.0;
    draw_arc(cx, cy, r, 0.0, TAU, thickness, c(p.track));
    let start = spinner_start(super::input::now(), crate::ui::theme::reduce_motion());
    draw_arc(cx, cy, r, start, TAU * 0.75, thickness, tone_color(tone));
}

/// The clockwise sweep in radians for `value` (clamped to 0..=1).
pub fn ring_sweep(value: f32) -> f32 {
    clamp01(value) * TAU
}

/// A ring of diameter `d` centred at (`cx`, `cy`); 10 px stroke from 12 o'clock, clockwise.
/// The text is centred in it and the optional caption sits below.
pub fn progress_ring(
    cx: f32,
    cy: f32,
    d: f32,
    value: f32,
    tone: ChipTone,
    center_text: &str,
    caption: Option<&str>,
) {
    progress_ring_with(cx, cy, d, value, tone, RING_STROKE, center_text, caption);
}

/// [`progress_ring`] with a chosen stroke `thickness`. A ring thicker than the default is a
/// hero ring: its text takes the largest of Display, H1 and H3 that fits the opening.
#[allow(clippy::too_many_arguments)]
pub fn progress_ring_with(
    cx: f32,
    cy: f32,
    d: f32,
    value: f32,
    tone: ChipTone,
    thickness: f32,
    center_text: &str,
    caption: Option<&str>,
) {
    progress_ring_sized(
        cx,
        cy,
        d,
        value,
        tone,
        thickness,
        center_text,
        HeroNumber::Grow,
        caption,
    );
}

/// [`progress_ring_with`] with a choice of how a hero ring makes room for its number.
#[allow(clippy::too_many_arguments)]
pub fn progress_ring_sized(
    cx: f32,
    cy: f32,
    d: f32,
    value: f32,
    tone: ChipTone,
    thickness: f32,
    center_text: &str,
    number: HeroNumber,
    caption: Option<&str>,
) {
    let p = theme();
    let r = (d - thickness) / 2.0;
    // Both colours are opaque, so the round end caps of `draw_arc` do not double-paint.
    draw_arc(cx, cy, r, 0.0, TAU, thickness, c(p.track));
    draw_arc(
        cx,
        cy,
        r,
        -FRAC_PI_2,
        ring_sweep(value),
        thickness,
        tone_color(tone),
    );
    let inner = (d - 2.0 * thickness - 4.0).max(0.0);
    let hero = thickness > RING_STROKE;
    let style = if hero {
        hero_number_style(center_text, d, thickness, number)
    } else {
        ring_style(center_text, inner, false)
    };
    let text = ellipsize(center_text, style, inner);
    let w = text_width(&text, style);
    let layout = ring_text_layout(cy, d, style, caption.is_some() && hero);
    draw_styled(&text, cx - w / 2.0, layout.text_top, style, c(p.text));
    if let Some(caption) = caption {
        let cap = if hero {
            TextStyle::Overline
        } else {
            TextStyle::Caption
        };
        let max_w = if hero { inner } else { d + 2.0 * space::S12 };
        let text = ellipsize(caption, cap, max_w);
        let w = text_width(&text, cap);
        draw_styled(
            &text,
            cx - w / 2.0,
            layout.caption_top,
            cap,
            c(p.text_muted),
        );
    }
}

fn ring_style(center_text: &str, inner: f32, hero: bool) -> TextStyle {
    let candidates: &[TextStyle] = if hero {
        &[TextStyle::Display, TextStyle::H1, TextStyle::H3]
    } else {
        &[TextStyle::H3]
    };
    candidates
        .iter()
        .copied()
        .find(|s| text_width(center_text, *s) <= inner)
        .unwrap_or(TextStyle::H3)
}

/// The room kept clear on each side of a hero ring's text, inside the stroke.
const RING_TEXT_MARGIN: f32 = space::S8;

/// How wide the opening of a ring of diameter `d` is at `offset` px from its centre line.
fn ring_chord(d: f32, thickness: f32, offset: f32) -> f32 {
    let r = d / 2.0 - thickness;
    2.0 * (r * r - offset * offset).max(0.0).sqrt()
}

/// How a hero ring makes room for its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HeroNumber {
    /// The number takes the largest style that fits the opening, and the ring grows until the
    /// number and the caption clear the stroke.
    Grow,
    /// The ring keeps its size for the number: the number takes the largest of Display, H1 and
    /// H3 that clears the stroke. Only the caption can grow the ring.
    Shrink,
}

/// The style of a hero ring's number in a ring of diameter `d`.
pub fn hero_number_style(text: &str, d: f32, thickness: f32, number: HeroNumber) -> TextStyle {
    match number {
        HeroNumber::Grow => ring_style(text, d - 2.0 * thickness - 4.0, true),
        HeroNumber::Shrink => [TextStyle::Display, TextStyle::H1, TextStyle::H3]
            .into_iter()
            .find(|style| {
                clears_stroke(
                    text,
                    d,
                    thickness,
                    ring_text_layout(0.0, d, *style, true).text_top,
                    *style,
                )
            })
            .unwrap_or(TextStyle::H3),
    }
}

/// Whether `text` in `style`, whose line starts `top` px from the ring's centre, has the opening
/// to itself with [`RING_TEXT_MARGIN`] on both sides, at the line's farthest edge from the centre.
pub fn clears_stroke(text: &str, d: f32, thickness: f32, top: f32, style: TextStyle) -> bool {
    let far = top.abs().max((top + style.spec().line_height).abs());
    ring_chord(d, thickness, far) >= text_width(text, style) + 2.0 * RING_TEXT_MARGIN
}

/// Whether the number and the caption of a hero ring of diameter `d` each have the opening to
/// themselves. In [`HeroNumber::Shrink`] only the caption is checked: the number's style fits.
fn hero_ring_text_fits(
    d: f32,
    thickness: f32,
    text: &str,
    caption: &str,
    number: HeroNumber,
) -> bool {
    let style = hero_number_style(text, d, thickness, number);
    let at = ring_text_layout(0.0, d, style, true);
    clears_stroke(caption, d, thickness, at.caption_top, TextStyle::Overline)
        && (number == HeroNumber::Shrink || clears_stroke(text, d, thickness, at.text_top, style))
}

/// The diameter of a hero ring: `min_d`, or larger when its number (only in
/// [`HeroNumber::Grow`]) or caption would otherwise touch the stroke.
pub fn hero_ring_diameter(
    min_d: f32,
    thickness: f32,
    text: &str,
    caption: &str,
    number: HeroNumber,
) -> f32 {
    let mut d = min_d;
    while d < 4.0 * min_d && !hero_ring_text_fits(d, thickness, text, caption, number) {
        d += 2.0;
    }
    d
}

/// Where a ring's text goes: the top of the number, and the top of the caption. A hero ring
/// holds the caption inside the opening, under the number, with the pair centred on `cy`; a
/// thin ring centres the number and puts the caption below the ring.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RingText {
    pub text_top: f32,
    pub caption_top: f32,
}

pub fn ring_text_layout(cy: f32, d: f32, style: TextStyle, caption_inside: bool) -> RingText {
    let line = style.spec().line_height;
    if caption_inside {
        let cap = TextStyle::Overline.spec().line_height;
        let total = line + space::S8 + cap;
        let top = cy - total / 2.0;
        RingText {
            text_top: top,
            caption_top: top + line + space::S8,
        }
    } else {
        RingText {
            text_top: cy - line / 2.0,
            caption_top: cy + d / 2.0 + space::S8,
        }
    }
}

/// Bottom-aligned bars across `rect`, one per value (0..=1 of the height), `gap` apart. A
/// bar is at least 3 px high, so an empty slot still shows. `color` gets the index and value.
pub fn bar_series(
    rect: Rect,
    values: &[f32],
    gap: f32,
    radius: f32,
    color: impl Fn(usize, f32) -> Color,
) {
    if values.is_empty() || rect.w <= 0.0 || rect.h <= 0.0 {
        return;
    }
    let n = values.len() as f32;
    let w = ((rect.w - gap * (n - 1.0)) / n).max(0.0);
    for (i, &v) in values.iter().enumerate() {
        let v = clamp01(v);
        let h = (v * rect.h).max(SERIES_MIN_H).min(rect.h);
        let x = rect.x + i as f32 * (w + gap);
        draw_rounded_rectangle(
            x,
            rect.bottom() - h,
            w,
            h,
            radius.min(h / 2.0).min(w / 2.0),
            color(i, v),
        );
    }
}

/// Bar heights for `minutes`, scaled to the maximum (floor 1). Zero days are a 4 px stub.
pub fn bar_heights(minutes: [u32; 7], max_h: f32) -> [f32; 7] {
    let max = minutes.iter().copied().max().unwrap_or(0).max(1) as f32;
    minutes.map(|m| {
        if m == 0 {
            STUB_H
        } else {
            (m as f32 / max * max_h).max(STUB_H)
        }
    })
}

/// Bar heights for the week: days after `today` have no data, so they are stubs and do
/// not count toward the scale.
pub fn week_heights(minutes: [u32; 7], max_h: f32, today: usize) -> [f32; 7] {
    let mut masked = minutes;
    for (i, m) in masked.iter_mut().enumerate() {
        if i > today {
            *m = 0;
        }
    }
    bar_heights(masked, max_h)
}

/// The seven columns of a week chart: equal, except that a label too wide for its column (the
/// "Today" of a narrow chart at a large text size) widens it and the others give way.
pub fn week_columns(rect: Rect, labels: [&str; 7], minutes: Option<[u32; 7]>) -> Vec<Rect> {
    let style = TextStyle::Caption;
    let need: Vec<f32> = (0..7)
        .map(|i| {
            let value = minutes.map_or(0.0, |m| text_width(&m[i].to_string(), style));
            (text_width(labels[i], style).max(value) - 2.0 * CHART_GAP + 1.0).max(0.0)
        })
        .collect();
    let avail = (rect.w - 6.0 * CHART_GAP).max(0.0);
    let equal = avail / 7.0;
    let wide: f32 = need.iter().filter(|n| **n > equal).map(|n| n - equal).sum();
    let narrow = need.iter().filter(|n| **n <= equal).count().max(1) as f32;
    let weights: Vec<f32> = need
        .iter()
        .map(|n| {
            if *n > equal {
                *n
            } else {
                equal - wide / narrow
            }
        })
        .collect();
    rect.columns(&weights, CHART_GAP)
}

/// Seven bars with the minutes above and the day below. Days up to `today` are `accent_soft`,
/// today is `accent`, later days are a `track` stub (and show no value).
pub fn bar_chart_week(rect: Rect, minutes: [u32; 7], day_labels: [&str; 7], today: usize) {
    let p = theme();
    let style = TextStyle::Caption;
    let line = style.spec().line_height;
    let max_h = (rect.h - 2.0 * (line + CHART_TEXT_GAP)).max(STUB_H);
    let heights = week_heights(minutes, max_h, today);
    let cols = week_columns(rect, day_labels, Some(minutes));
    let base = rect.bottom() - line - CHART_TEXT_GAP;
    for (i, col) in cols.iter().enumerate() {
        let h = heights[i];
        let fill = match i.cmp(&today) {
            std::cmp::Ordering::Less => c(p.accent_soft),
            std::cmp::Ordering::Equal => c(p.accent),
            std::cmp::Ordering::Greater => c(p.track),
        };
        let r = radius::CHIP.min(h / 2.0);
        draw_rounded_rectangle(col.x, base - h, col.w, h, r, fill);
        let centered = |text: &str, y: f32, color| {
            // A label may spill into the gap beside its bar ("Today" is wider than a bar).
            let text = ellipsize(text, style, col.w + 2.0 * CHART_GAP);
            let w = text_width(&text, style);
            draw_styled(&text, col.x + (col.w - w) / 2.0, y, style, color);
        };
        if i <= today {
            let ink = if i == today {
                c(p.text)
            } else {
                c(p.text_muted)
            };
            centered(
                &minutes[i].to_string(),
                base - h - CHART_TEXT_GAP - line,
                ink,
            );
        }
        centered(day_labels[i], base + CHART_TEXT_GAP, c(p.text_muted));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::TAU;

    /// A hero ring that grows for its number and caption, or one that keeps its size for the
    /// number: the text never touches the stroke, the ring is no larger than needed, and at 100%
    /// the base size is enough.
    #[test]
    fn a_hero_ring_leaves_room_for_its_text_at_every_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        for number in [HeroNumber::Grow, HeroNumber::Shrink] {
            for base in [200.0, 260.0] {
                for pct in [100, 115, 130] {
                    for text in ["7%", "92%", "100%"] {
                        with_text_scale(pct, || {
                            let at = format!("{number:?} {pct}% {base} {text}");
                            let d = hero_ring_diameter(base, 20.0, text, "Accuracy", number);
                            assert!(d >= base);
                            assert!(
                                hero_ring_text_fits(d, 20.0, text, "Accuracy", number),
                                "{at}: in {d}"
                            );
                            if d > base {
                                assert!(
                                    !hero_ring_text_fits(d - 2.0, 20.0, text, "Accuracy", number),
                                    "{at}: {d} is larger than needed"
                                );
                            }
                            let style = hero_number_style(text, d, 20.0, number);
                            let top = ring_text_layout(0.0, d, style, true).text_top;
                            assert!(
                                clears_stroke(text, d, 20.0, top, style),
                                "{at}: {style:?} touches the stroke"
                            );
                            // A growing ring's base is enough for the usual numbers; "100%" and the narrow base need more, as they always did.
                            if pct == 100
                                && (number == HeroNumber::Shrink
                                    || (base == 260.0 && text != "100%"))
                            {
                                assert_eq!(d, base, "{at}: the ring changed at 100%");
                            }
                        });
                    }
                }
            }
        }
        // A ring that keeps its size drops the number to a smaller style instead of growing for it.
        with_text_scale(130, || {
            let d = hero_ring_diameter(200.0, 20.0, "92%", "Accuracy", HeroNumber::Shrink);
            assert!(d < 220.0);
            assert_eq!(
                hero_number_style("92%", d, 20.0, HeroNumber::Shrink),
                TextStyle::H1
            );
            assert_eq!(
                hero_number_style("92%", 296.0, 20.0, HeroNumber::Grow),
                TextStyle::Display
            );
        });
    }

    #[test]
    fn progress_clamps_out_of_range() {
        assert_eq!(clamp01(-0.5), 0.0);
        assert_eq!(clamp01(0.4), 0.4);
        assert_eq!(clamp01(7.0), 1.0);
        assert_eq!(clamp01(f32::NAN), 0.0);
    }

    #[test]
    fn bar_heights_scale_to_max_and_handle_all_zero() {
        let h = bar_heights([7, 12, 9, 15, 5, 11, 0], 150.0);
        assert_eq!(h[3], 150.0);
        assert!((h[1] - 120.0).abs() < 1e-3);
        assert_eq!(h[6], STUB_H);
        assert_eq!(bar_heights([0; 7], 150.0), [STUB_H; 7]);
        assert!(bar_heights([1, 0, 0, 0, 0, 0, 1000], 100.0)[0] >= STUB_H);
    }

    #[test]
    fn future_days_are_stubs_and_do_not_affect_scale() {
        let h = week_heights([10, 5, 0, 0, 0, 99, 40], 100.0, 1);
        assert_eq!(h[0], 100.0);
        assert_eq!(h[1], 50.0);
        assert_eq!(h[2..], [STUB_H; 5]);
    }

    #[test]
    fn a_hero_ring_holds_its_caption_inside_under_the_number() {
        let cy = 200.0;
        let hero = ring_text_layout(cy, 260.0, TextStyle::Display, true);
        assert!(hero.caption_top > hero.text_top + TextStyle::Display.spec().line_height - 0.01);
        assert!(hero.caption_top < cy + 130.0, "inside the ring");
        let total = TextStyle::Display.spec().line_height
            + space::S8
            + TextStyle::Overline.spec().line_height;
        assert!(
            ((hero.text_top + total / 2.0) - cy).abs() < 0.01,
            "the pair is centred"
        );
        let thin = ring_text_layout(cy, 80.0, TextStyle::H3, false);
        assert_eq!(thin.caption_top, cy + 40.0 + space::S8);
        assert_eq!(thin.text_top, cy - TextStyle::H3.spec().line_height / 2.0);
    }

    #[test]
    fn the_spinner_turns_once_in_0_8_s_and_holds_still_when_motion_is_reduced() {
        assert_eq!(spinner_start(0.2, true), 0.0);
        assert!((spinner_start(0.2, false) - TAU / 4.0).abs() < 1e-5);
        assert!((spinner_start(1.0, false) - spinner_start(0.2, false)).abs() < 1e-5);
    }

    #[test]
    fn ring_sweep_matches_value() {
        assert_eq!(ring_sweep(0.0), 0.0);
        assert!((ring_sweep(0.5) - TAU / 2.0).abs() < 1e-6);
        assert!((ring_sweep(1.0) - TAU).abs() < 1e-6);
        assert!((ring_sweep(1.4) - TAU).abs() < 1e-6);
    }

    /// Shapes `draw` paints in one headless egui pass.
    fn shapes(draw: impl Fn()) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(400.0, 300.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |egui_ui| {
            gfx::begin_frame(egui_ui.ctx());
            gfx::set_virtual_camera(400.0);
            draw();
            gfx::end_frame();
        });
        out.textures_delta.clear();
        out.shapes.len()
    }

    #[test]
    fn bar_series_draws_one_rect_per_value() {
        let rect = Rect::new(10.0, 10.0, 300.0, 100.0);
        let paint = |values: &'static [f32]| {
            shapes(move || bar_series(rect, values, 4.0, 3.0, |_, _| crate::gfx::WHITE))
        };
        let base = paint(&[]);
        assert_eq!(paint(&[0.0, 0.5, 1.0, 2.0, f32::NAN]) - base, 5);
        assert_eq!(paint(&[0.3; 21]) - base, 21);
    }
}
