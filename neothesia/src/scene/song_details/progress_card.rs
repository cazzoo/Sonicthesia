//! The Progress tab's painting: passage chips, the trend, a bar per run and the two empty
//! states.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::progress::{
    Passage, ProgressView, RUNS_NEEDED, Trend, passage_label, percent, speed_text, trend,
    trend_text, trend_text_short, why_text,
};
use crate::coach::analysis::RunPoint;
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized,
    text_width, wrap_lines,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, lerp};
use crate::ui::kit::display::{CHIP_H, chip_width};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::progress::bar_series;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};
use neothesia_core::design::studio::ThemeKind;

/// Says what the chart measures; the card's header shows it when it fits.
pub const CHART_CAPTION: &str = "Notes missed, by run and speed";
pub const DRILL_LABEL: &str = "Step by step";
const LOCKED_TITLE: &str = "Your tricky bars show up after 3 runs";
const LOCKED_COPY: &str =
    "Finish the song in Practice or Play. Learn mode waits for you, so it doesn't count.";
const CLEAN_TITLE: &str = "No tricky bars right now";
const CLEAN_COPY: &str = "Notes missed in the whole song, run by run";

const CHIP_GAP: f32 = 8.0;
const CHIP_PAD: f32 = 14.0;
/// The narrowest text kept beside the button; below it the button goes under the text.
const TEXT_MIN: f32 = 170.0;
/// The least height of the tallest bar; with less the chart is left out.
const BAR_MIN_ROOM: f32 = 40.0;
const BAR_MAX_W: f32 = 72.0;
const BAR_GAP: f32 = 10.0;
const ICON: f32 = 24.0;

fn line_h(style: TextStyle) -> f32 {
    style.spec().line_height
}

/// The body height a view needs: without its chart, and the least with the chart drawn
/// (`None` when it has no chart to draw).
pub struct Heights {
    pub content: f32,
    pub with_chart: Option<f32>,
}

/// The least height [`chart`] draws in.
fn chart_min_h() -> f32 {
    2.0 * line_h(TextStyle::Caption) + space::S4 + BAR_MIN_ROOM
}

/// What `view` needs in a body `width` wide. Whichever passage is chosen: `content` holds
/// the tallest, `with_chart` is for the one that leaves the chart the most room.
pub fn heights(view: &ProgressView, width: f32) -> Heights {
    let body = Rect::new(0.0, 0.0, width, 0.0);
    match view {
        ProgressView::Locked { .. } => Heights {
            content: locked_h(width),
            with_chart: None,
        },
        ProgressView::Clean { points } => {
            let content = clean_text_h(width);
            Heights {
                content,
                with_chart: (!points.is_empty()).then(|| content + space::S16 + chart_min_h()),
            }
        }
        ProgressView::Tricky { passages } => {
            let bottoms: Vec<f32> = (0..passages.len())
                .map(|i| {
                    let (leads, why) = passage_texts(passages, i);
                    let area = Rect::new(0.0, chips_h(passages), width, 0.0);
                    trend_layout(&leads, &why, area).bottom - body.y
                })
                .collect();
            Heights {
                content: bottoms.iter().copied().fold(0.0, f32::max),
                with_chart: bottoms
                    .iter()
                    .copied()
                    .reduce(f32::min)
                    .map(|b| b + space::S12 + chart_min_h()),
            }
        }
    }
}

/// The row of passage chips, when there is a choice to make.
fn chips_h(passages: &[Passage]) -> f32 {
    if passages.len() > 1 {
        CHIP_H + space::S12
    } else {
        0.0
    }
}

/// The trend (in full and in short) and the reason of passage `i`.
fn passage_texts(passages: &[Passage], i: usize) -> ([String; 2], String) {
    let chosen = &passages[i];
    let mut leads = [trend_text(&chosen.points), trend_text_short(&chosen.points)];
    if passages.len() == 1 {
        let label = passage_label(&chosen.section);
        leads = leads.map(|lead| format!("{label} \u{b7} {lead}"));
    }
    (leads, why_text(&chosen.section))
}

/// Draw `view` in `body`; `passage` is the selected one. Returns the passage the player asked
/// to practise.
pub fn paint(view: &ProgressView, passage: &mut usize, body: Rect) -> Option<usize> {
    match view {
        ProgressView::Locked { runs } => locked(*runs, body),
        ProgressView::Clean { points } => clean(points, body),
        ProgressView::Tricky { passages } => {
            if passages.is_empty() {
                return None;
            }
            *passage = (*passage).min(passages.len() - 1);
            let mut y = body.y;
            if passages.len() > 1 {
                let labels: Vec<String> =
                    passages.iter().map(|p| passage_label(&p.section)).collect();
                for (i, rect) in chip_rects(&labels, body).into_iter().enumerate() {
                    if chip_button(i, rect, &labels[i], *passage == i) {
                        *passage = i;
                    }
                }
            }
            y += chips_h(passages);
            let chosen = &passages[*passage];
            let (leads, why) = passage_texts(passages, *passage);
            let better = trend(&chosen.points) == Trend::Better;
            let row = trend_row(
                &leads,
                &why,
                Rect::new(body.x, y, body.w, (body.bottom() - y).max(0.0)),
                better,
            );
            let props = ButtonProps {
                label: DRILL_LABEL,
                kind: ButtonKind::Secondary,
                size: ButtonSize::Medium,
                ..ButtonProps::default()
            };
            let clicked =
                button(WidgetId::new("details").with("drill"), row.button, &props).clicked;
            y = row.bottom + space::S12;
            chart(
                &chosen.points,
                better,
                Rect::new(body.x, y, body.w, (body.bottom() - y).max(0.0)),
            );
            return clicked.then_some(*passage);
        }
    }
    None
}

/// The chips in one row; when they are too wide they share the width.
pub fn chip_rects(labels: &[String], body: Rect) -> Vec<Rect> {
    let gaps = labels.len().saturating_sub(1) as f32 * CHIP_GAP;
    let widths: Vec<f32> = labels.iter().map(|l| chip_width(l, false)).collect();
    let total: f32 = widths.iter().sum();
    let k = ((body.w - gaps) / total.max(1.0)).min(1.0);
    let mut x = body.x;
    widths
        .into_iter()
        .map(|w| {
            let r = Rect::new(x, body.y, w * k, CHIP_H);
            x += w * k + CHIP_GAP;
            r
        })
        .collect()
}

/// One selectable passage chip.
fn chip_button(index: usize, rect: Rect, label: &str, selected: bool) -> bool {
    let p = theme();
    let hit = Rect::new(
        rect.x,
        rect.y - (size::HIT_MIN - rect.h) / 2.0,
        rect.w,
        size::HIT_MIN,
    );
    let res = interact(
        WidgetId::new("details").with("passage").with(index),
        hit,
        true,
        true,
    );
    let fill = if selected {
        c(p.accent_soft)
    } else {
        lerp(c(p.surface_raised), c(p.surface_hover), res.visual.hover)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CHIP, fill);
    if theme_kind() == ThemeKind::HighContrast {
        let border = if selected { p.accent } else { p.border };
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::CHIP, 1.0, c(border));
    }
    let style = TextStyle::Caption;
    let room = (rect.w - 2.0 * CHIP_PAD).max(0.0);
    let w = text_width(label, style).min(room);
    draw_styled_ellipsized(
        label,
        rect.x + (rect.w - w) / 2.0,
        rect.y + (rect.h - line_h(style)) / 2.0,
        room,
        style,
        c(if selected { p.accent_text } else { p.text }),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CHIP, c(p.surface));
    }
    res.clicked
}

struct TrendRow {
    button: Rect,
    bottom: f32,
}

/// Where the trend, its reason and the button go.
struct TrendLayout {
    lead: Vec<String>,
    /// The reason under the trend, beside the button when there is room.
    why: Vec<String>,
    /// A long reason, under the button: its lines and their top.
    why_below: Option<(Vec<String>, f32)>,
    button: Rect,
    bottom: f32,
}

/// The trend and its reason on the left, room for the button on the right (or under them).
/// `leads` is the trend in full and in short: the short one shows when the full one would wrap.
fn trend_layout([full, short]: &[String; 2], why: &str, area: Rect) -> TrendLayout {
    let props = ButtonProps {
        label: DRILL_LABEL,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    };
    let bw = button_width(&props).min(area.w);
    let bh = ButtonSize::Medium.height();
    let beside = area.w - bw - space::S12;
    let stacked = beside < TEXT_MIN;
    let text_w = if stacked { area.w } else { beside };

    let mut lead = wrap_lines(full, TextStyle::BodyStrong, text_w, None);
    if lead.len() > 1 {
        lead = wrap_lines(short, TextStyle::BodyStrong, text_w, None);
    }
    let mut y = area.y + lead.len() as f32 * line_h(TextStyle::BodyStrong);
    // A long reason takes the whole width, under the button.
    let mut reason = wrap_lines(why, TextStyle::Small, text_w, None);
    let below = !stacked && reason.len() > 2;
    if below {
        reason.clear();
    }
    y += reason.len() as f32 * line_h(TextStyle::Small);
    if stacked {
        y += space::S8;
        return TrendLayout {
            lead,
            why: reason,
            why_below: None,
            button: Rect::new(area.x, y, bw, bh),
            bottom: y + bh,
        };
    }
    let h = (y - area.y).max(bh);
    let button = Rect::new(area.right() - bw, area.y + (h - bh) / 2.0, bw, bh);
    let mut bottom = area.y + h;
    let why_below = below.then(|| {
        let top = bottom + space::S4;
        let lines = wrap_lines(why, TextStyle::Small, area.w, None);
        bottom = top + lines.len() as f32 * line_h(TextStyle::Small);
        (lines, top)
    });
    TrendLayout {
        lead,
        why: reason,
        why_below,
        button,
        bottom,
    }
}

/// Paint [`trend_layout`]'s text.
fn trend_row(leads: &[String; 2], why: &str, area: Rect, better: bool) -> TrendRow {
    let p = theme();
    let l = trend_layout(leads, why, area);
    let color = c(if better { p.success } else { p.text });
    let muted = c(p.text_muted);
    let draw = |lines: &[String], y: &mut f32, style: TextStyle, color| {
        for line in lines {
            draw_styled(line, area.x, *y, style, color);
            *y += line_h(style);
        }
    };
    let mut y = area.y;
    draw(&l.lead, &mut y, TextStyle::BodyStrong, color);
    draw(&l.why, &mut y, TextStyle::Small, muted);
    if let Some((lines, mut top)) = l.why_below {
        draw(&lines, &mut top, TextStyle::Small, muted);
    }
    TrendRow {
        button: l.button,
        bottom: l.bottom,
    }
}

/// One bar per run, scaled to the largest value shown: the share of notes missed above it, the
/// run's speed under it. Left out when `area` is too low for it.
pub fn chart(points: &[RunPoint], better: bool, area: Rect) {
    let cap = TextStyle::Caption;
    let cap_h = line_h(cap);
    let bar_room = area.h - 2.0 * cap_h - space::S4;
    if points.is_empty() || area.h < chart_min_h() {
        return;
    }
    let p = theme();
    let n = points.len() as f32;
    let w = ((area.w - BAR_GAP * (n - 1.0)) / n).min(BAR_MAX_W);
    let max = points
        .iter()
        .map(|pt| pt.error_rate)
        .fold(0.0_f32, f32::max);
    let values: Vec<f32> = points
        .iter()
        .map(|pt| if max > 0.0 { pt.error_rate / max } else { 0.0 })
        .collect();
    let bars = Rect::new(
        area.x,
        area.y + cap_h,
        n * w + (n - 1.0) * BAR_GAP,
        bar_room,
    );
    let last = points.len() - 1;
    let values_text: Vec<String> = points
        .iter()
        .map(|pt| format!("{}%", percent(pt)))
        .collect();
    let speeds_text: Vec<String> = points.iter().map(|pt| speed_text(pt.speed)).collect();
    // Columns too narrow for their labels label every other bar, counting from the newest.
    let widest = values_text
        .iter()
        .chain(&speeds_text)
        .map(|t| text_width(t, cap))
        .fold(0.0_f32, f32::max);
    let step = if widest + space::S4 <= w + BAR_GAP {
        1
    } else {
        2
    };
    let muted = lerp(c(p.surface), c(p.text_muted), 0.35);
    let highlight = c(if better { p.success } else { p.accent });
    bar_series(bars, &values, BAR_GAP, radius::CHIP, |i, _| {
        if i == last { highlight } else { muted }
    });
    for (i, v) in values.iter().enumerate() {
        if !(last - i).is_multiple_of(step) {
            continue;
        }
        let centre = bars.x + i as f32 * (w + BAR_GAP) + w / 2.0;
        let top = bars.bottom() - (v * bars.h).max(3.0);
        let centred = |text: &str, y: f32, color| {
            let tw = text_width(text, cap);
            let x = (centre - tw / 2.0).clamp(area.x, (area.right() - tw).max(area.x));
            draw_styled(text, x, y, cap, color);
        };
        let color = c(if i == last { p.text } else { p.text_muted });
        centred(&values_text[i], top - cap_h, color);
        centred(&speeds_text[i], bars.bottom() + space::S4, c(p.text_muted));
    }
}

/// The height of the clean state's title and copy, in a body `width` wide.
fn clean_text_h(width: f32) -> f32 {
    let w = (width - ICON - space::S12).max(0.0);
    [
        (CLEAN_TITLE, TextStyle::BodyStrong),
        (CLEAN_COPY, TextStyle::Small),
    ]
    .iter()
    .map(|(text, style)| wrap_lines(text, *style, w, None).len() as f32 * line_h(*style))
    .sum()
}

fn clean(points: &[RunPoint], body: Rect) {
    let p = theme();
    let x = body.x + ICON + space::S12;
    let w = (body.right() - x).max(0.0);
    let mut y = body.y;
    draw_icon(
        Icon::Check,
        body.x + ICON / 2.0,
        y + line_h(TextStyle::BodyStrong) / 2.0,
        ICON,
        c(p.success),
    );
    for (text, style, color) in [
        (CLEAN_TITLE, TextStyle::BodyStrong, p.text),
        (CLEAN_COPY, TextStyle::Small, p.text_muted),
    ] {
        for line in wrap_lines(text, style, w, None) {
            draw_styled(&line, x, y, style, c(color));
            y += line_h(style);
        }
    }
    y += space::S16;
    chart(
        points,
        trend(points) == Trend::Better,
        Rect::new(body.x, y, body.w, (body.bottom() - y).max(0.0)),
    );
}

const SEG_H: f32 = 8.0;

/// The height of the locked state's group, in a body `width` wide.
fn locked_h(width: f32) -> f32 {
    let title = wrap_lines(LOCKED_TITLE, TextStyle::BodyStrong, width, None);
    let copy = wrap_lines(LOCKED_COPY, TextStyle::Small, width, None);
    title.len() as f32 * line_h(TextStyle::BodyStrong)
        + space::S8
        + copy.len() as f32 * line_h(TextStyle::Small)
        + space::S16
        + SEG_H
        + space::S8
        + line_h(TextStyle::Caption)
}

fn locked(runs: usize, body: Rect) {
    let p = theme();
    let title = wrap_lines(LOCKED_TITLE, TextStyle::BodyStrong, body.w, None);
    let copy = wrap_lines(LOCKED_COPY, TextStyle::Small, body.w, None);
    let count = format!("{runs} of {RUNS_NEEDED} runs");
    let mut y = body.y + ((body.h - locked_h(body.w)) / 2.0).max(0.0);
    let centred = |text: &str, y: f32, style: TextStyle, color| {
        let x = body.x + (body.w - text_width(text, style)) / 2.0;
        draw_styled(text, x, y, style, color);
    };
    for line in &title {
        centred(line, y, TextStyle::BodyStrong, c(p.text));
        y += line_h(TextStyle::BodyStrong);
    }
    y += space::S8;
    for line in &copy {
        centred(line, y, TextStyle::Small, c(p.text_muted));
        y += line_h(TextStyle::Small);
    }
    y += space::S16;
    let seg_w = 56.0;
    let all = RUNS_NEEDED as f32 * seg_w + (RUNS_NEEDED - 1) as f32 * space::S8;
    let x0 = body.x + (body.w - all) / 2.0;
    for i in 0..RUNS_NEEDED {
        let fill = if i < runs {
            c(p.accent)
        } else {
            lerp(c(p.surface), c(p.text_muted), 0.35)
        };
        let x = x0 + i as f32 * (seg_w + space::S8);
        draw_rounded_rectangle(x, y, seg_w, SEG_H, SEG_H / 2.0, fill);
    }
    y += SEG_H + space::S8;
    centred(&count, y, TextStyle::Caption, c(p.text_muted));
}
