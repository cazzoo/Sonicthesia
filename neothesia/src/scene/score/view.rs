//! The Score page's layout and painting. Pure of `Context`: it reads a [`ScoreView`] and says
//! what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{
    BinTone, HardestView, NO_XP_TEXT, RUNS_FOR_BARS, RankIcon, ScoreView, SideCards, Stripe,
    TIMELINE_WEAK, XpView, avg_offset_text, bin_tone, hist_values,
};
use crate::gfx::{
    KeyCode, draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow,
    draw_styled, draw_styled_ellipsized, drop_parts, ellipsize, text_width, wrap_lines, wrap_parts,
    wrap_whole,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, LINK_LINES_INSET, button, button_width, link_lines,
    link_lines_height, link_lines_text_w, with_alpha,
};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, card_shadow, chip, chip_width, paint_card, pill, pill_width, star_rating,
    tone_color, tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::progress::{
    HeroNumber, bar_series, hero_ring_diameter, progress_bar, progress_ring_sized,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};
use neothesia_core::design::studio::ThemeKind;

const HEADER_H: f32 = 48.0;
const PAGE_GAP: f32 = 26.0;
const PAGE_BOTTOM: f32 = 40.0;
const RING_THICKNESS: f32 = 20.0;
const HIST_H: f32 = 150.0;
const HIST_MIN_H: f32 = 80.0;
const TIMELINE_H: f32 = 44.0;
const SECTION_GAP: f32 = 16.0;
const CHIP_GAP: f32 = 10.0;
/// The key caption under the actions.
pub const KEY_CAPTION: &str = "R retry \u{b7} Enter library \u{b7} Esc back";

fn id(name: &str) -> WidgetId {
    WidgetId::new("score").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub retry: bool,
    pub back_to_song: bool,
    pub library: bool,
    /// Escape: the history's Back.
    pub back: bool,
    /// "Loop": the 1-based inclusive bars of the row.
    pub practice: Option<(u32, u32)>,
    /// "Step by step": the row's index.
    pub drill: Option<usize>,
    /// The tip's lesson: (course id, lesson id).
    pub lesson: Option<(String, String)>,
}

/// Where everything goes inside the content area.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub header: Rect,
    pub hero: Rect,
    pub ring_d: f32,
    /// How the ring makes room for its number: the wide page's ring grows, the narrow page's keeps
    /// its size and the number takes a smaller style.
    pub ring_number: HeroNumber,
    /// The hero's centre column: badge, grade, stars and the stats.
    pub summary: Rect,
    pub actions: Rect,
    /// The bottom grid, three equal columns: Timing, Hardest bars, then XP over Ranking and streak.
    pub cards: [Rect; 3],
}

/// The page layout for `content` with the accuracy text the ring shows; below the rail width the
/// hero is smaller.
pub fn layout(content: Rect, accuracy: &str) -> Layout {
    let rail = content.w < size::RAIL_BELOW_WIDTH;
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let (hero_h, ring_d, actions_w, hero_gap): (f32, f32, f32, f32) = if rail {
        (240.0, 200.0, 260.0, 36.0)
    } else {
        (300.0, 260.0, 300.0, 56.0)
    };
    let ring_number = if rail {
        HeroNumber::Shrink
    } else {
        HeroNumber::Grow
    };
    let ring_d = hero_ring_diameter(ring_d, RING_THICKNESS, accuracy, "Accuracy", ring_number);
    let hero_h = hero_h
        .max(actions_h(caption_lines(actions_w).len()) - CAPTION_OVERHANG)
        .max(ring_d + 2.0 * 12.0);
    let header = Rect::new(x, content.y + PAGE_GAP + 10.0, w, HEADER_H);
    let hero = Rect::new(x, header.bottom() + PAGE_GAP, w, hero_h);
    let inset = 12.0;
    let actions = Rect::new(hero.right() - inset - actions_w, hero.y, actions_w, hero_h);
    let sx = hero.x + inset + ring_d + hero_gap;
    let summary = Rect::new(sx, hero.y, (actions.x - hero_gap - sx).max(0.0), hero_h);
    let grid_y = hero.bottom() + PAGE_GAP;
    let grid = Rect::new(
        x,
        grid_y,
        w,
        (content.bottom() - PAGE_BOTTOM - grid_y).max(0.0),
    );
    let cols = grid.columns(&[1.0; 3], space::CARD_GAP);
    Layout {
        header,
        hero,
        ring_d,
        ring_number,
        summary,
        actions,
        cards: [cols[0], cols[1], cols[2]],
    }
}

/// The lines of the key caption in a column `w` wide: whole keys, never cut.
fn caption_lines(w: f32) -> Vec<String> {
    wrap_parts(KEY_CAPTION, TextStyle::Caption, w, 2)
}

const ACTION_GAP: f32 = 14.0;
/// How far the key caption may reach below the hero, into the gap above the cards.
const CAPTION_OVERHANG: f32 = 12.0;
const RETRY_H: f32 = 72.0;

/// The actions column: Retry, Back to song, Library and the caption.
fn actions_h(caption_lines: usize) -> f32 {
    let caption_h = caption_lines.max(1) as f32 * TextStyle::Caption.spec().line_height;
    RETRY_H + ACTION_GAP + 2.0 * (size::CONTROL_PRIMARY + ACTION_GAP) + caption_h
}

/// `text` in at most `max_lines` lines of `w`: whole parts when it has a " \u{b7} ", words otherwise.
fn wrap_text(text: &str, style: TextStyle, w: f32, max_lines: usize) -> Vec<String> {
    if text.contains(" \u{b7} ") {
        wrap_parts(text, style, w, max_lines)
    } else {
        wrap_lines(text, style, w, Some(max_lines))
    }
}

/// Draw the page inside `content` and say what the player chose.
pub fn draw(
    view: &ScoreView,
    cards: &SideCards,
    title: &str,
    composer: Option<&str>,
    content: Rect,
) -> Outcome {
    let l = layout(content, &view.accuracy_text());
    let mut out = Outcome::default();
    hero(view, &l, &mut out);
    header(view, title, composer, &l, &mut out);
    timing_card(view, l.cards[0]);
    hardest_card(&cards.hardest, l.cards[1], &mut out);
    side_cards(cards, l.cards[2]);
    // The keys come last: a focused button takes Enter before the page does.
    if focus::consume_unclaimed(KeyCode::R) {
        out.retry = true;
    }
    if focus::consume_unclaimed(KeyCode::Enter) {
        out.library = true;
    }
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.back = true;
    }
    out
}

fn card_chrome(rect: Rect) {
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::CARD, s);
    }
    paint_card(rect, false);
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CARD,
            1.0,
            c(theme().border),
        );
    }
}

// ---------------------------------------------------------------- header

fn header(view: &ScoreView, title: &str, composer: Option<&str>, l: &Layout, out: &mut Outcome) {
    let p = theme();
    let h = l.header;
    let back = ButtonProps {
        label: "Back to song",
        kind: ButtonKind::Ghost,
        size: ButtonSize::Small,
        icon: Some(Icon::Back),
        ..ButtonProps::default()
    };
    let bw = button_width(&back);
    let back_rect = Rect::new(
        h.x,
        h.y + (h.h - size::CONTROL_COMPACT) / 2.0,
        bw,
        size::CONTROL_COMPACT,
    );
    if button(id("header-back"), back_rect, &back).clicked {
        out.back_to_song = true;
    }

    // The session chip on the right.
    let chip_max = (h.w * 0.34).max(0.0);
    let chip_w = if view.settings.is_empty() {
        0.0
    } else {
        pill_width(&view.settings, false, chip_max)
    };
    let chip_x = h.right() - chip_w;
    if !view.settings.is_empty() {
        pill(
            (chip_x, h.y + (h.h - CHIP_H) / 2.0),
            &view.settings,
            ChipTone::Neutral,
            false,
            chip_max,
        );
    }
    let right_edge = if view.settings.is_empty() {
        h.right()
    } else {
        chip_x
    };

    // "{title} · {composer}" centred between them.
    let style = TextStyle::BodyStrong;
    let avail = (right_edge - back_rect.right() - 2.0 * space::S20).max(0.0);
    let suffix = composer
        .filter(|s| !s.is_empty())
        .map(|s| format!(" \u{b7} {s}"));
    let sw = suffix
        .as_ref()
        .map_or(0.0, |s| text_width(s, TextStyle::Body));
    let title_t = ellipsize(title, style, (avail - sw).max(avail / 2.0));
    let tw = text_width(&title_t, style);
    let suffix_t =
        suffix.map(|s| ellipsize(&s, TextStyle::Body, (avail - tw).max(0.0)).into_owned());
    let total = tw
        + suffix_t
            .as_ref()
            .map_or(0.0, |s| text_width(s, TextStyle::Body));
    let mut x = (h.x + (h.w - total) / 2.0).clamp(
        back_rect.right() + space::S20,
        (right_edge - space::S20 - total).max(back_rect.right() + space::S20),
    );
    let top = h.y + (h.h - style.spec().line_height) / 2.0;
    draw_styled(&title_t, x, top, style, c(p.text));
    x += tw;
    if let Some(s) = suffix_t {
        draw_styled(&s, x, top, TextStyle::Body, c(p.text_muted));
    }
}

// ---------------------------------------------------------------- hero

fn hero(view: &ScoreView, l: &Layout, out: &mut Outcome) {
    let ring_x = l.hero.x + 12.0 + l.ring_d / 2.0;
    progress_ring_sized(
        ring_x,
        l.hero.y + l.hero.h / 2.0,
        l.ring_d,
        view.accuracy_fraction(),
        ChipTone::Accent,
        RING_THICKNESS,
        &view.accuracy_text(),
        l.ring_number,
        Some("Accuracy"),
    );
    actions(l.actions, out);
    summary(view, l.summary);
}

fn actions(area: Rect, out: &mut Outcome) {
    let gap = ACTION_GAP;
    let (retry_h, row_h) = (RETRY_H, size::CONTROL_PRIMARY);
    let caption = caption_lines(area.w);
    let total = actions_h(caption.len());
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    let retry = ButtonProps {
        label: "Retry",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        icon: Some(Icon::Retry),
        ..ButtonProps::default()
    };
    out.retry |= button(id("retry"), Rect::new(area.x, y, area.w, retry_h), &retry).clicked;
    y += retry_h + gap;
    let back = ButtonProps {
        label: "Back to song",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    out.back_to_song |= button(
        id("back-to-song"),
        Rect::new(area.x, y, area.w, row_h),
        &back,
    )
    .clicked;
    y += row_h + gap;
    let library = ButtonProps {
        label: "Library",
        kind: ButtonKind::Ghost,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    out.library |= button(id("library"), Rect::new(area.x, y, area.w, row_h), &library).clicked;
    y += row_h + gap;
    let style = TextStyle::Caption;
    for (k, line) in caption.iter().enumerate() {
        let w = text_width(line, style);
        draw_styled(
            line,
            area.x + (area.w - w) / 2.0,
            y + k as f32 * style.spec().line_height,
            style,
            c(theme().text_muted),
        );
    }
}

/// The badge, "Grade X" with the stars, and the four stats, centred in the hero's height.
fn summary(view: &ScoreView, area: Rect) {
    let p = theme();
    let pill_h = 36.0;
    let grade_style = TextStyle::Display;
    let grade_h = grade_style.spec().line_height.max(40.0);
    let stat_h = TextStyle::H2.spec().line_height + TextStyle::Small.spec().line_height;
    let badge = view.badge.text();
    let gap = 16.0;
    let total = badge.as_ref().map_or(0.0, |_| pill_h + gap) + grade_h + gap + stat_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    if let Some(text) = badge {
        let tone = if matches!(view.badge, super::data::Badge::NewBest(_)) {
            ChipTone::Success
        } else {
            ChipTone::Neutral
        };
        pill((area.x, y), &text, tone, true, area.w);
        y += pill_h + gap;
    }

    let grade = format!("Grade {}", view.grade);
    let gw = draw_styled(
        &grade,
        area.x,
        y + (grade_h - grade_style.spec().line_height) / 2.0,
        grade_style,
        c(p.text),
    );
    let star_size = 40.0;
    let sx = area.x + gw + 22.0;
    if sx + 5.0 * star_size + 4.0 * space::S4 <= area.right() {
        star_rating(
            sx,
            y + (grade_h - star_size) / 2.0,
            star_size,
            view.stars,
            5,
        );
    }
    y += grade_h + gap;

    let stats = [
        (view.score_text(), "score"),
        (view.best_streak.to_string(), "best streak"),
        (view.notes_text(), "notes hit"),
        (view.played_text(), "played"),
    ];
    let mut x = area.x;
    for (value, label) in &stats {
        let vw = text_width(value, TextStyle::H2);
        let lw = text_width(label, TextStyle::Small);
        draw_styled_ellipsized(
            value,
            x,
            y,
            (area.right() - x).max(0.0),
            TextStyle::H2,
            c(p.text),
        );
        draw_styled_ellipsized(
            label,
            x,
            y + TextStyle::H2.spec().line_height,
            (area.right() - x).max(0.0),
            TextStyle::Small,
            c(p.text_muted),
        );
        x += vw.max(lw) + space::S40;
    }
}

// ---------------------------------------------------------------- timing card

/// The row each chip lands in (`(row, x)` from the row's left edge) when the chips wrap at `w`.
fn wrap_chips(widths: &[f32], w: f32, gap: f32) -> Vec<(usize, f32)> {
    let (mut row, mut x) = (0, 0.0);
    widths
        .iter()
        .map(|&cw| {
            if x > 0.0 && x + cw > w {
                row += 1;
                x = 0.0;
            }
            let at = (row, x);
            x += cw + gap;
            at
        })
        .collect()
}

fn timing_card(view: &ScoreView, card: Rect) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    let mut y = inner.y;

    // Title and the average offset.
    let tone = if view.avg_offset_ms.abs() < 3.0 {
        p.text_muted
    } else {
        p.info
    };
    y += card_title(
        inner,
        "Timing",
        &avg_offset_text(view.avg_offset_ms),
        c(tone),
    );

    // The breakdown chips, wrapped when the card is narrow.
    let labels: Vec<String> = view
        .breakdown
        .iter()
        .map(|(n, v)| format!("{n} {v}"))
        .collect();
    let widths: Vec<f32> = labels
        .iter()
        .enumerate()
        .map(|(i, t)| chip_width(t, i == 0))
        .collect();
    let spots = wrap_chips(&widths, inner.w, CHIP_GAP);
    let rows = spots.last().map_or(1, |s| s.0 + 1);
    for (i, ((row, dx), text)) in spots.iter().zip(&labels).enumerate() {
        let tone = match i {
            0 => ChipTone::Accent,
            3 => ChipTone::Danger,
            _ => ChipTone::Neutral,
        };
        chip(
            (inner.x + dx, y + *row as f32 * (CHIP_H + 8.0)),
            text,
            tone,
            i == 0,
        );
    }
    y += rows as f32 * CHIP_H + (rows - 1) as f32 * 8.0 + SECTION_GAP;

    // What is left after the histogram's captions and the timeline.
    let cap_h = TextStyle::Caption.spec().line_height;
    let label_h = TextStyle::Overline.spec().line_height;
    let below = 6.0 + cap_h + 12.0 + label_h + 10.0 + TIMELINE_H;
    let hist_h = (inner.bottom() - y - below).clamp(HIST_MIN_H, HIST_H);
    let hist = Rect::new(inner.x, y, inner.w, hist_h);
    let values = hist_values(&view.timing_hist);
    let bars = Rect::new(hist.x + 2.0, hist.y, (hist.w - 4.0).max(0.0), hist.h);
    bar_series(bars, &values, 4.0, 3.0, |i, _| match bin_tone(i) {
        BinTone::Strong => c(p.accent),
        BinTone::Soft => with_alpha(c(p.accent), 0.55),
        BinTone::Muted => muted_fill(),
    });
    draw_rectangle(hist.x, hist.bottom(), hist.w, 1.0, c(p.border));
    draw_rectangle(
        hist.x + hist.w / 2.0 - 1.0,
        hist.y,
        2.0,
        hist.h + 6.0,
        with_alpha(c(p.text), 0.5),
    );
    y = hist.bottom() + 6.0;

    let cap = TextStyle::Caption;
    let mid = text_width("On time", cap);
    draw_styled("Early", inner.x, y, cap, c(p.text_muted));
    draw_styled(
        "On time",
        inner.x + (inner.w - mid) / 2.0,
        y,
        cap,
        c(p.text_muted),
    );
    let late = text_width("Late", cap);
    draw_styled("Late", inner.right() - late, y, cap, c(p.text_muted));
    y += cap_h + 12.0;

    draw_styled(
        "Across the song",
        inner.x,
        y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    y += label_h + 10.0;
    let line = Rect::new(inner.x, y, inner.w, TIMELINE_H);
    let slices: Vec<f32> = view
        .timeline
        .iter()
        .map(|t| {
            t.map_or(0.12, |v| {
                ((8.0 + (v - 0.5) * 72.0) / TIMELINE_H).clamp(0.18, 1.0)
            })
        })
        .collect();
    bar_series(line, &slices, 6.0, 4.0, |i, _| {
        match view.timeline.get(i).copied().flatten() {
            None => c(p.track),
            Some(v) if v < TIMELINE_WEAK => c(p.danger),
            Some(_) => c(p.success),
        }
    });
}

// ---------------------------------------------------------------- hardest bars

const ROW_H: f32 = 72.0;
const ROW_GAP: f32 = 12.0;
const STRIPE_W: f32 = 6.0;
/// The narrowest text a row keeps beside its buttons; below it they go under the text.
const ROW_TEXT_MIN: f32 = 170.0;
const DRILL_HINT: &str = "Step by step starts slow and waits for you, then speeds up to 100%.";

/// A card's title with `right` beside it, or under it when it does not fit. Returns the height used.
fn card_title(inner: Rect, title: &str, right: &str, right_color: crate::gfx::Color) -> f32 {
    let p = theme();
    let h = TextStyle::H2.spec().line_height;
    let small_h = TextStyle::Small.spec().line_height;
    let tw = draw_styled(title, inner.x, inner.y, TextStyle::H2, c(p.text));
    if right.is_empty() {
        return h + SECTION_GAP;
    }
    let max_w = (inner.w - tw - space::S12).max(0.0);
    if text_width(right, TextStyle::Small) <= max_w {
        let rw = text_width(right, TextStyle::Small);
        draw_styled(
            right,
            inner.right() - rw,
            inner.y + (h - small_h) / 2.0 + 2.0,
            TextStyle::Small,
            right_color,
        );
        return h + SECTION_GAP;
    }
    let lines = wrap_text(right, TextStyle::Small, inner.w, 2);
    for (k, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            inner.x,
            inner.y + h + k as f32 * small_h,
            TextStyle::Small,
            right_color,
        );
    }
    h + lines.len() as f32 * small_h + SECTION_GAP
}

/// Muted bars and stripes: the border tone, or the track in high contrast where the border outshines the accent.
fn muted_fill() -> crate::gfx::Color {
    let p = theme();
    c(if theme_kind() == ThemeKind::HighContrast {
        p.track
    } else {
        p.border
    })
}

fn stripe_color(s: Stripe) -> crate::gfx::Color {
    let p = theme();
    c(match s {
        Stripe::Danger => p.danger,
        Stripe::Accent => p.accent,
        Stripe::Muted => return muted_fill(),
    })
}

fn hardest_card(view: &HardestView, card: Rect, out: &mut Outcome) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    let subtitle = if view.rows.is_empty() {
        String::new()
    } else {
        format!("from your last {} runs", view.timed_runs)
    };
    let mut y = inner.y + card_title(inner, "Hardest bars", &subtitle, c(p.text_muted));
    if view.rows.is_empty() {
        if view.timed_runs < RUNS_FOR_BARS {
            too_few_runs(inner, y);
            return;
        }
        let (cx, cy) = (inner.x + 24.0, y + 24.0);
        draw_rounded_rectangle(
            inner.x,
            y,
            48.0,
            48.0,
            radius::CONTROL,
            tone_fill(ChipTone::Success),
        );
        draw_icon(Icon::Check, cx, cy, 26.0, c(p.success));
        draw_styled_ellipsized(
            "No tricky bars this time",
            inner.x + 64.0,
            y + 10.0,
            (inner.w - 64.0).max(0.0),
            TextStyle::BodyStrong,
            c(p.text),
        );
        return;
    }
    let small_button = |label| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    };
    let step = small_button("Step by step");
    let again = small_button("Loop");
    let widths = [button_width(&step), button_width(&again)];
    let bw = widths[0] + space::S8 + widths[1];
    let (label_h, small_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let tip_text_w = (inner.w - 2.0 * 16.0 - 24.0 - 14.0).max(0.0);
    let tip_lines = view
        .tip
        .as_ref()
        .map(|t| wrap_lines(&t.text, TextStyle::Small, tip_text_w, Some(3)));
    let link = view
        .tip
        .as_ref()
        .and_then(|t| t.lesson.as_ref())
        .map(|(_, _, title)| lesson_link(title, inner.x, inner.w));
    let tip_h = tip_lines.as_ref().map_or(0.0, |lines| {
        16.0 * 2.0
            + lines.len().max(1) as f32 * small_h
            + link.as_ref().map_or(0.0, |l| l.gap() + l.rect.h)
    });
    // The rows share one height. A reason wraps to two lines while the rows and the tip still fit
    // the card; otherwise it keeps its first parts on one line, and then the last rows that do not
    // fit are left out.
    let tx_off = 14.0 + STRIPE_W + 14.0;
    let beside_w = inner.w - bw - 12.0 - tx_off - 12.0;
    let stacked = beside_w < ROW_TEXT_MIN;
    let text_w = if stacked {
        inner.w - tx_off - 12.0
    } else {
        beside_w
    };
    let rows_h = |lines: usize| {
        let body_h = ROW_H.max(10.0 + label_h + lines as f32 * small_h + 10.0);
        if stacked {
            body_h + size::CONTROL_COMPACT + 4.0
        } else {
            body_h
        }
    };
    let fits =
        |lines: usize, n: usize| y + n as f32 * (rows_h(lines) + ROW_GAP) + tip_h <= inner.bottom();
    let wrapped: Vec<Vec<String>> = view
        .rows
        .iter()
        .map(|r| wrap_text(&r.why, TextStyle::Small, text_w, 2))
        .collect();
    let two_lines = wrapped.iter().any(|w| w.len() > 1) && fits(2, view.rows.len());
    let whys: Vec<Vec<String>> = if two_lines || wrapped.iter().all(|w| w.len() <= 1) {
        wrapped
    } else {
        view.rows
            .iter()
            .map(|r| {
                let one = drop_parts(&r.why, |t| text_width(t, TextStyle::Small) <= text_w);
                vec![ellipsize(&one, TextStyle::Small, text_w).into_owned()]
            })
            .collect()
    };
    let why_lines = whys.iter().map(Vec::len).max().unwrap_or(1);
    let row_h = rows_h(why_lines);
    let shown = (1..=view.rows.len())
        .rev()
        .find(|&n| fits(why_lines, n))
        .unwrap_or(1);
    let body_h = if stacked {
        row_h - size::CONTROL_COMPACT - 4.0
    } else {
        row_h
    };
    for (i, row) in view.rows.iter().enumerate().take(shown) {
        let r = Rect::new(inner.x, y, inner.w, row_h);
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, c(p.surface_raised));
        draw_rounded_rectangle(
            r.x + 14.0,
            r.y + 12.0,
            STRIPE_W,
            body_h - 24.0,
            3.0,
            stripe_color(row.stripe),
        );
        let tx = r.x + tx_off;
        draw_styled_ellipsized(
            &row.label,
            tx,
            r.y + 10.0,
            text_w,
            TextStyle::BodyStrong,
            c(p.text),
        );
        for (k, line) in whys[i].iter().enumerate() {
            draw_styled(
                line,
                tx,
                r.y + 10.0 + label_h + k as f32 * small_h,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
        let by = if stacked {
            r.y + body_h - 6.0
        } else {
            r.y + (r.h - size::CONTROL_COMPACT) / 2.0
        };
        let [step_r, loop_r] = row_buttons(r, by, stacked.then_some(tx), widths);
        if button(id("drill").with(i), step_r, &step).clicked {
            out.drill = Some(i);
        }
        if button(id("practice").with(i), loop_r, &again).clicked {
            out.practice = Some(row.bars);
        }
        y += row_h + ROW_GAP;
    }
    // The hint only takes room the rows and the tip leave free.
    let free_bottom = inner.bottom() - view.tip.as_ref().map_or(0.0, |_| tip_h + ROW_GAP);
    if let Some(hint) = wrap_whole(DRILL_HINT, TextStyle::Small, inner.w, 2)
        && y + hint.len() as f32 * small_h <= free_bottom
    {
        for (k, line) in hint.iter().enumerate() {
            draw_styled(
                line,
                inner.x,
                y + k as f32 * small_h,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
    }
    if let (Some(tip), Some(tip_lines)) = (&view.tip, &tip_lines) {
        // The tip sits at the bottom of the card, above the padding.
        let h = tip_h;
        let top = (inner.bottom() - h).max(y);
        let r = Rect::new(inner.x, top, inner.w, h);
        draw_rounded_rectangle(
            r.x,
            r.y,
            r.w,
            r.h,
            radius::CONTROL,
            tone_fill(ChipTone::Info),
        );
        draw_icon(
            Icon::Lightbulb,
            r.x + 16.0 + 12.0,
            r.y + 16.0 + 12.0,
            24.0,
            c(p.info),
        );
        let tx = r.x + 16.0 + 24.0 + 14.0;
        for (i, line) in tip_lines.iter().enumerate() {
            draw_styled(
                line,
                tx,
                r.y + 16.0 + i as f32 * small_h,
                TextStyle::Small,
                c(p.text),
            );
        }
        if let (Some((course, lesson, _)), Some(link)) = (&tip.lesson, &link) {
            let clicked = if link.one_line {
                // A link of one line is a plain link button, where it has always been.
                let label = &link.lines[0];
                let props = ButtonProps {
                    label,
                    kind: ButtonKind::InfoLink,
                    size: ButtonSize::Small,
                    ..ButtonProps::default()
                };
                let lw = button_width(&props).min((r.right() - tx - 8.0).max(0.0));
                let lr = Rect::new(
                    tx - 14.0,
                    r.bottom() - 16.0 - size::CONTROL_COMPACT + 4.0,
                    lw,
                    size::CONTROL_COMPACT,
                );
                button(id("lesson"), lr, &props).clicked
            } else {
                let lr = Rect::new(
                    link.rect.x,
                    r.bottom() - 16.0 - link.rect.h,
                    link.rect.w,
                    link.rect.h,
                );
                link_lines(id("lesson"), lr, ButtonKind::InfoLink, &link.lines).clicked
            };
            if clicked {
                out.lesson = Some((course.clone(), lesson.clone()));
            }
        }
    }
}

/// The "Step by step" and "Loop" boxes of the row `row` at height `y`: at its right end, or
/// from `left` when they sit under the text. Both stay inside the row.
fn row_buttons(row: Rect, y: f32, left: Option<f32>, widths: [f32; 2]) -> [Rect; 2] {
    let room = (row.w - 2.0 * 12.0 - space::S8).max(0.0);
    let fit = (room / (widths[0] + widths[1]).max(1.0)).min(1.0);
    let [first, second] = widths.map(|w| w * fit);
    let total = first + space::S8 + second;
    let end = row.right() - 12.0 - total;
    let x = left.map_or(end, |l| l.min(end));
    [
        Rect::new(x, y, first, size::CONTROL_COMPACT),
        Rect::new(x + first + space::S8, y, second, size::CONTROL_COMPACT),
    ]
}

/// The empty card before there are enough runs to find tricky bars.
fn too_few_runs(inner: Rect, mut y: f32) {
    let p = theme();
    for (text, style, color) in [
        (
            "Tricky bars show up after 3 runs",
            TextStyle::BodyStrong,
            p.text,
        ),
        (
            "Finish the song in Practice or Play.",
            TextStyle::Small,
            p.text_muted,
        ),
    ] {
        for line in wrap_lines(text, style, inner.w, Some(2)) {
            draw_styled(&line, inner.x, y, style, c(color));
            y += style.spec().line_height;
        }
        y += space::S4;
    }
}

/// The tip's lesson link: its lines and its box (the height only; the caller sets its top).
struct LessonLink {
    lines: Vec<String>,
    rect: Rect,
    /// One line under the tip's text: drawn as a link button, with the gap it always had.
    one_line: bool,
}

impl LessonLink {
    /// The space between the tip's text and the link: a wrapped link already has padding of its own.
    fn gap(&self) -> f32 {
        if self.one_line { 8.0 } else { space::S4 }
    }
}

/// The link "Lesson: <title> →" for a tip in a card `inner_w` wide starting at `inner_x`. It
/// starts under the tip's text and wraps to two lines; one that is still too long starts under the
/// icon, and loses the end of its title, never the arrow.
fn lesson_link(title: &str, inner_x: f32, inner_w: f32) -> LessonLink {
    let arrow = " \u{2192}";
    let arrow_w = text_width(arrow, TextStyle::Small);
    let text = format!("Lesson: {title}");
    let at = |lx: f32| {
        let w = (inner_x + inner_w - 8.0 - (lx - LINK_LINES_INSET)).max(0.0);
        (
            Rect::new(lx - LINK_LINES_INSET, 0.0, w, 0.0),
            (link_lines_text_w(w) - arrow_w).max(0.0),
        )
    };
    let under_text = at(inner_x + 16.0 + 24.0 + 14.0);
    let under_icon = at(inner_x + 16.0);
    let mut under_the_text = true;
    let (mut rect, mut lines) = match wrap_whole(&text, TextStyle::Small, under_text.1, 2) {
        Some(lines) => (under_text.0, lines),
        None => {
            under_the_text = false;
            let lines = wrap_whole(&text, TextStyle::Small, under_icon.1, 2)
                .unwrap_or_else(|| wrap_lines(&text, TextStyle::Small, under_icon.1, Some(2)));
            (under_icon.0, lines)
        }
    };
    if let Some(last) = lines.last_mut() {
        last.push_str(arrow);
    }
    rect.h = link_lines_height(lines.len());
    let one_line = under_the_text && lines.len() == 1;
    LessonLink {
        lines,
        rect,
        one_line,
    }
}

// ---------------------------------------------------------------- XP, ranking, streak

const ICON_BOX: f32 = 48.0;
const SIDE_ROW_GAP: f32 = 14.0;

/// The XP card and below it the Ranking and streak card, in the third column. `row_hs` are the
/// heights of the rows in the lower card.
pub fn side_layout(slot: Rect, row_hs: &[f32]) -> (Rect, Option<Rect>) {
    if row_hs.is_empty() {
        return (slot, None);
    }
    let h = 2.0 * space::CARD_PAD
        + row_hs.iter().sum::<f32>()
        + (row_hs.len() - 1) as f32 * SIDE_ROW_GAP;
    let h = h.min((slot.h - space::CARD_GAP).max(0.0) / 2.0);
    let (xp, rest) = slot.split_top((slot.h - h - space::CARD_GAP).max(0.0));
    (xp, Some(Rect::new(rest.x, rest.bottom() - h, rest.w, h)))
}

/// A row of the Ranking and streak card, its text wrapped to the card's width.
struct SideRow {
    icon: Icon,
    color: crate::gfx::Color,
    fill: crate::gfx::Color,
    title: Vec<String>,
    sub: Vec<String>,
    /// The row has no subtitle: the title centres on the icon.
    title_only: bool,
}

impl SideRow {
    fn new(
        icon: Icon,
        color: crate::gfx::Color,
        fill: crate::gfx::Color,
        title: &str,
        sub: Option<&str>,
        inner_w: f32,
    ) -> Self {
        let w = (inner_w - ICON_BOX - 16.0).max(0.0);
        Self {
            icon,
            color,
            fill,
            title: wrap_text(title, TextStyle::BodyStrong, w, 2),
            sub: sub
                .map(|s| wrap_text(s, TextStyle::Small, w, 2))
                .unwrap_or_default(),
            title_only: sub.is_none(),
        }
    }

    /// The icon's height, or the text's when that is taller. At 100% a title and a subtitle fit the icon.
    fn height(&self) -> f32 {
        let (title_h, sub_h) = (
            TextStyle::BodyStrong.spec().line_height,
            TextStyle::Small.spec().line_height,
        );
        ICON_BOX.max(self.title.len() as f32 * title_h + self.sub.len() as f32 * sub_h - 4.0)
    }
}

fn side_rows(cards: &SideCards, inner_w: f32) -> Vec<SideRow> {
    let mut rows = Vec::new();
    if let Some(r) = &cards.rank {
        let icon = match r.icon {
            RankIcon::Trophy => Icon::Trophy,
            RankIcon::Clock => Icon::Clock,
        };
        rows.push(SideRow::new(
            icon,
            tone_color(r.tone),
            tone_fill(r.tone),
            &r.title,
            r.sub.as_deref(),
            inner_w,
        ));
    }
    if let Some(s) = &cards.streak {
        // The streak is a warm accent: the accent token, not a separate colour.
        rows.push(SideRow::new(
            Icon::Flame,
            tone_color(ChipTone::Accent),
            tone_fill(ChipTone::Accent),
            &s.title,
            Some(&s.sub),
            inner_w,
        ));
    }
    rows
}

fn side_cards(cards: &SideCards, slot: Rect) {
    let inner_w = slot.w - 2.0 * space::CARD_PAD;
    let rows = side_rows(cards, inner_w);
    let heights: Vec<f32> = rows.iter().map(SideRow::height).collect();
    let (xp, rest) = side_layout(slot, &heights);
    xp_card(&cards.xp, xp);
    let Some(rect) = rest else { return };
    card_chrome(rect);
    let mut y = rect.inset(space::CARD_PAD).y;
    for (row, h) in rows.iter().zip(&heights) {
        side_row(rect.inset(space::CARD_PAD), y, row);
        y += h + SIDE_ROW_GAP;
    }
}

fn side_row(inner: Rect, y: f32, row: &SideRow) {
    let p = theme();
    let h = row.height();
    let box_y = y + (h - ICON_BOX) / 2.0;
    draw_rounded_rectangle(
        inner.x,
        box_y,
        ICON_BOX,
        ICON_BOX,
        radius::CONTROL,
        row.fill,
    );
    draw_icon(
        row.icon,
        inner.x + ICON_BOX / 2.0,
        box_y + ICON_BOX / 2.0,
        26.0,
        row.color,
    );
    let tx = inner.x + ICON_BOX + 16.0;
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let text_h = row.title.len() as f32 * title_h + row.sub.len() as f32 * sub_h;
    // With a subtitle the text starts a little above the icon, as the mockup has it.
    let mut ty = if row.title_only {
        y + (h - text_h) / 2.0
    } else {
        y - 2.0
    };
    for line in &row.title {
        draw_styled(line, tx, ty, TextStyle::BodyStrong, c(p.text));
        ty += title_h;
    }
    for line in &row.sub {
        draw_styled(line, tx, ty, TextStyle::Small, c(p.text_muted));
        ty += sub_h;
    }
}

fn xp_card(view: &XpView, card: Rect) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    let level = view.level.map(|l| format!("Level {l}")).unwrap_or_default();
    let mut y = inner.y + card_title(inner, &view.title(), &level, c(p.text_muted));
    if view.is_empty() {
        let lines = crate::gfx::wrap_lines(NO_XP_TEXT, TextStyle::Body, inner.w, Some(2));
        for (i, line) in lines.iter().enumerate() {
            draw_styled(
                line,
                inner.x,
                y + i as f32 * TextStyle::Body.spec().line_height,
                TextStyle::Body,
                c(p.text_muted),
            );
        }
        return;
    }
    let body_h = TextStyle::Body.spec().line_height;
    for row in &view.rows {
        let amount = format!("+{}", row.xp);
        let aw = text_width(&amount, TextStyle::Body);
        let color = if row.accent {
            c(p.accent_text)
        } else {
            c(p.text)
        };
        draw_styled(&amount, inner.right() - aw, y, TextStyle::Body, color);
        let label = wrap_text(
            &row.label,
            TextStyle::Body,
            (inner.w - aw - space::S12).max(0.0),
            2,
        );
        for (k, line) in label.iter().enumerate() {
            draw_styled(
                line,
                inner.x,
                y + k as f32 * body_h,
                TextStyle::Body,
                c(p.text_muted),
            );
        }
        y += 30.0_f32.max(label.len() as f32 * body_h);
    }
    if let Some((fraction, caption)) = &view.bar {
        let cap_h = TextStyle::Caption.spec().line_height;
        let by = (inner.bottom() - cap_h - 8.0 - 6.0).max(y + 6.0);
        progress_bar(
            Rect::new(inner.x, by, inner.w, 6.0),
            *fraction,
            ChipTone::Accent,
            None,
            None,
        );
        draw_styled_ellipsized(
            caption,
            inner.x,
            by + 6.0 + 8.0,
            inner.w,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::scene::score::data::score_view;
    use crate::scene::score::data::tests::full_run;
    use crate::scoring::run_summary::VsBest;
    use crate::scoring_data::ScoreData;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, keys, press, release};

    fn view() -> ScoreView {
        score_view(&full_run(), &VsBest::Delta(4))
    }

    fn acc() -> String {
        view().accuracy_text()
    }

    fn weak(a: u32, b: u32, rate: f32, tag: &'static str) -> crate::coach::analysis::WeakSection {
        crate::coach::analysis::WeakSection {
            first_bar: a,
            last_bar: b,
            error_rate: rate,
            main_tags: vec![tag],
            mostly_hand: None,
        }
    }

    /// The mockup's cards: three weak passages, a tip with a lesson, XP, rank and streak.
    fn full_cards() -> SideCards {
        use super::super::data::*;
        let advice = crate::coach::advice::Advice {
            sections: vec![
                weak(12, 16, 0.38, "leap"),
                weak(24, 24, 0.31, "chord"),
                weak(31, 34, 0.22, "fast_run"),
            ],
            techniques: vec![],
            timed_runs: 5,
        };
        let mut hardest = hardest_view(&advice, &[]);
        hardest.tip = Some(Tip {
            text: technique_text("leap"),
            lesson: Some(("c".into(), "l".into(), "Leaps across the keyboard".into())),
        });
        let lines: Vec<(String, u32)> = vec![
            ("Play time".into(), 18),
            ("Notes hit".into(), 19),
            ("First play of the day".into(), 25),
            ("Achievement".into(), 100),
        ];
        SideCards {
            hardest,
            xp: xp_view(&lines, &["In the Zone".to_string()], Some((7, 340, 400))),
            rank: rank_row(&crate::community::ranked::RankView::Placed {
                rank: 14,
                total: 1204,
                following: Some(3),
                new_best: true,
            }),
            streak: streak_row(12, 1),
        }
    }

    fn run_cards(input: FrameInput, cards: &SideCards, w: f32) -> Outcome {
        let v = view();
        let mut out = Outcome::default();
        frame(input, || {
            out = draw(&v, cards, "F\u{fc}r Elise", None, content(w))
        });
        out
    }

    /// The centres of the buttons labelled `label`, top row first.
    fn button_centres(texts: &[crate::gfx::record::Drawn], label: &str) -> Vec<(f32, f32)> {
        texts
            .iter()
            .filter(|t| t.text == label)
            .map(|t| (t.x + t.w / 2.0, t.y + t.h / 2.0))
            .collect()
    }

    #[test]
    fn each_button_of_each_row_reports_its_own_row_and_only_itself() {
        let cards = full_cards();
        for w in [1920.0, 1440.0] {
            let (texts, _) = drawn_full(100, w);
            let steps = button_centres(&texts, "Step by step");
            let loops = button_centres(&texts, "Loop");
            assert_eq!((steps.len(), loops.len()), (3, 3), "{w}");
            for (i, bars) in [(12, 16), (24, 24), (31, 34)].into_iter().enumerate() {
                for (at, want) in [(steps[i], (Some(i), None)), (loops[i], (None, Some(bars)))] {
                    crate::ui::kit::reset();
                    run_cards(press(at.0, at.1), &cards, w);
                    let out = run_cards(release(at.0, at.1), &cards, w);
                    assert_eq!((out.drill, out.practice), want, "row {i} at {w}");
                    assert_eq!(out.lesson, None);
                }
            }
        }
        crate::ui::kit::reset();
    }

    #[test]
    fn the_row_buttons_stay_inside_the_card_and_apart() {
        for pct in [100, 130] {
            for w in [1440.0, 1920.0] {
                let (texts, bars) = drawn_full(pct, w);
                neothesia_core::design::studio::with_text_scale(pct, || {
                    let card = layout(content(w), &acc()).cards[1].inset(space::CARD_PAD);
                    for label in ["Step by step", "Loop"] {
                        let found: Vec<_> = texts.iter().filter(|t| t.text == label).collect();
                        assert_eq!(found.len(), bars, "{label} {w} at {pct}%");
                        for t in found {
                            assert!(
                                t.x >= card.x && t.x + t.w <= card.right(),
                                "{label} {w} at {pct}%"
                            );
                            assert!(t.y + t.h <= card.bottom(), "{label} {w} at {pct}%");
                        }
                    }
                    let row = Rect::new(card.x, 0.0, card.w, 100.0);
                    let props = |label| ButtonProps {
                        label,
                        kind: ButtonKind::Secondary,
                        size: ButtonSize::Small,
                        ..ButtonProps::default()
                    };
                    let widths = ["Step by step", "Loop"].map(|label| button_width(&props(label)));
                    for left in [None, Some(card.x + 34.0)] {
                        let [a, b] = row_buttons(row, 0.0, left, widths);
                        assert!(a.x >= row.x && b.right() <= row.right(), "{w} at {pct}%");
                        assert!((b.x - a.right() - space::S8).abs() < 0.01);
                        assert_eq!((a.w, b.w), (widths[0], widths[1]), "{w} at {pct}%");
                    }
                });
            }
        }
    }

    #[test]
    fn the_subtitle_counts_the_runs_and_the_empty_card_says_why() {
        let texts = |hardest: HardestView| {
            let cards = SideCards {
                hardest,
                ..SideCards::default()
            };
            crate::ui::kit::testing::drawn_at_scale(100, || {
                draw(&view(), &cards, "F\u{fc}r Elise", None, content(1920.0));
            })
            .iter()
            .map(|t| t.text.clone())
            .collect::<Vec<_>>()
            .join("\n")
        };
        let mut full = full_cards().hardest;
        full.timed_runs = 4;
        assert!(texts(full).contains("from your last 4 runs"));
        for runs in [0, 2] {
            let t = texts(HardestView {
                timed_runs: runs,
                ..HardestView::default()
            });
            assert!(t.contains("Tricky bars show up after 3 runs"), "{t}");
            assert!(t.contains("Finish the song in Practice or Play."), "{t}");
            assert!(!t.contains("from your last") && !t.contains("No tricky bars"));
        }
        let t = texts(HardestView {
            timed_runs: 3,
            ..HardestView::default()
        });
        assert!(t.contains("No tricky bars this time"), "{t}");
        assert!(!t.contains("from your last") && !t.contains("after 3 runs"));
    }

    #[test]
    fn the_lesson_link_reports_the_lesson() {
        let cards = full_cards();
        let l = layout(content(1920.0), &acc());
        let inner = l.cards[1].inset(space::CARD_PAD);
        // The link sits at the bottom of the tip, inside the card's padding.
        let link = lesson_link("Leaps across the keyboard", inner.x, inner.w);
        let (x, y) = (
            inner.x + 16.0 + 24.0 + 14.0 + 40.0,
            inner.bottom() - 16.0 - link.rect.h / 2.0,
        );
        crate::ui::kit::reset();
        run_cards(press(x, y), &cards, 1920.0);
        let out = run_cards(release(x, y), &cards, 1920.0);
        assert_eq!(out.lesson, Some(("c".to_string(), "l".to_string())));
        crate::ui::kit::reset();
    }

    /// The snapshot fixture at `pct` % and width `w`: what is drawn, and the bars it shows.
    fn drawn_full(pct: u16, w: f32) -> (Vec<crate::gfx::record::Drawn>, usize) {
        let texts = crate::ui::kit::testing::drawn_at_scale(pct, || {
            draw(
                &view(),
                &full_cards(),
                "F\u{fc}r Elise",
                Some("Ludwig van Beethoven"),
                content(w),
            );
        });
        let bars = texts.iter().filter(|t| t.text == "Loop").count();
        (texts, bars)
    }

    /// The hardest bars the card shows, at every text size and width, and the ring and hero they cost.
    #[test]
    fn all_three_hardest_bars_show_where_they_did_before_the_cleanup() {
        for (w, pct, least) in [
            (1440.0, 100, 3),
            (1440.0, 115, 2),
            (1440.0, 130, 2),
            (1920.0, 100, 3),
            (1920.0, 115, 3),
            (1920.0, 130, 3),
        ] {
            let (_, bars) = drawn_full(pct, w);
            assert!(bars >= least, "{w} at {pct}%: {bars} bars, wanted {least}");
        }
        neothesia_core::design::studio::with_text_scale(100, || {
            let (rail, wide) = (
                layout(content(1440.0), &acc()),
                layout(content(1920.0), &acc()),
            );
            assert_eq!((rail.ring_d, rail.hero.h), (200.0, 240.0));
            assert_eq!((wide.ring_d, wide.hero.h), (260.0, 300.0));
        });
    }

    /// The wide page's ring is the approved one and its number stays Display; the narrow page's
    /// number takes H1. No number ("100%", "92%", "7%") touches the stroke in either layout.
    #[test]
    fn the_ring_keeps_its_look_on_the_wide_page_and_its_number_clears_the_stroke() {
        use crate::ui::kit::progress::{clears_stroke, hero_number_style, ring_text_layout};
        for pct in [100, 115, 130] {
            for w in [1440.0, 1920.0] {
                for text in ["100%", "92%", "7%"] {
                    neothesia_core::design::studio::with_text_scale(pct, || {
                        let l = layout(content(w), text);
                        let style =
                            hero_number_style(text, l.ring_d, RING_THICKNESS, l.ring_number);
                        let top = ring_text_layout(0.0, l.ring_d, style, true).text_top;
                        assert!(
                            clears_stroke(text, l.ring_d, RING_THICKNESS, top, style),
                            "{w} at {pct}%: {text} in {style:?} on {}",
                            l.ring_d
                        );
                    });
                }
            }
        }
        for (w, pct, ring, style) in [
            (1920.0, 100, 260.0, TextStyle::Display),
            (1440.0, 100, 200.0, TextStyle::H1),
            (1440.0, 130, 218.0, TextStyle::H1),
            (1920.0, 130, 294.0, TextStyle::Display),
        ] {
            neothesia_core::design::studio::with_text_scale(pct, || {
                let l = layout(content(w), &acc());
                assert_eq!(l.ring_d, ring, "{w} at {pct}%");
                assert_eq!(
                    crate::ui::kit::progress::hero_number_style(
                        &acc(),
                        l.ring_d,
                        RING_THICKNESS,
                        l.ring_number
                    ),
                    style,
                    "{w} at {pct}%"
                );
            });
        }
        neothesia_core::design::studio::with_text_scale(130, || {
            let l = layout(content(1920.0), &acc());
            assert_eq!(
                crate::ui::kit::progress::hero_number_style(
                    &acc(),
                    l.ring_d,
                    RING_THICKNESS,
                    l.ring_number
                ),
                TextStyle::Display
            );
            assert!(l.ring_d <= 300.0, "{}", l.ring_d);
        });
    }

    /// A link of one line keeps the gap and the box it had before the link could wrap.
    #[test]
    fn a_link_of_one_line_keeps_its_old_gap() {
        for w in [1920.0] {
            let one = lesson_link("Leaps", 0.0, w);
            assert!(one.one_line);
            assert_eq!((one.gap(), one.rect.h), (8.0, size::CONTROL_COMPACT));
        }
        let two = lesson_link(
            "A long lesson title about leaps and stretches across the whole keyboard",
            0.0,
            420.0,
        );
        assert!(!two.one_line);
        assert_eq!(two.gap(), space::S4);
    }

    /// The tip's link sits right under the tip's text, starts where that text starts and is a 44 px hit area.
    #[test]
    fn the_lesson_link_sits_under_the_tip_text_and_lines_up_with_it() {
        for pct in [100, 115, 130] {
            for w in [1440.0, 1920.0] {
                let (texts, _) = drawn_full(pct, w);
                let tip = technique_text_start();
                let first = texts
                    .iter()
                    .find(|t| t.text.len() > 12 && tip.starts_with(t.text.as_str()))
                    .expect("tip text");
                let link = texts
                    .iter()
                    .find(|t| t.text.starts_with("Lesson: "))
                    .expect("lesson link");
                // A link of one line keeps the place it always had.
                if link.text.ends_with('\u{2192}')
                    && link.text.contains("keyboard")
                    && !texts.iter().any(|t| t.text.starts_with("the keyboard"))
                {
                    continue;
                }
                assert!(
                    (first.x - link.x).abs() < 0.6,
                    "{w} at {pct}%: tip x {} link x {}",
                    first.x,
                    link.x
                );
                let tip_bottom = texts
                    .iter()
                    .filter(|t| {
                        t.x == first.x
                            && t.y >= first.y
                            && t.y < link.y
                            && tip.contains(t.text.as_str())
                    })
                    .map(|t| t.y + t.h)
                    .fold(0.0, f32::max);
                let gap = link.y - tip_bottom;
                // The gap between the boxes and the link's own padding (more for a one-line link, which is 44 px tall).
                let pad = (crate::ui::kit::button::link_lines_height(2)
                    - 2.0 * TextStyle::Small.spec().line_height)
                    / 2.0;
                assert!(
                    gap <= space::S4 + pad + 1.0,
                    "{w} at {pct}%: {gap} px between the tip text and the link"
                );
            }
        }
        neothesia_core::design::studio::with_text_scale(130, || {
            for n in [1, 2] {
                assert!(crate::ui::kit::button::link_lines_height(n) >= size::HIT_MIN);
            }
        });
    }

    fn technique_text_start() -> String {
        super::super::data::technique_text("leap")
    }

    #[test]
    fn the_lesson_link_wraps_and_keeps_its_arrow_after_the_last_word() {
        for pct in [100, 115, 130] {
            neothesia_core::design::studio::with_text_scale(pct, || {
                for w in [420.0, 560.0, 640.0] {
                    for title in [
                        "Leaps across the keyboard",
                        "A long lesson title about leaps and stretches across the whole keyboard and back again",
                    ] {
                        let link = lesson_link(title, 0.0, w);
                        assert!(
                            (1..=2).contains(&link.lines.len()),
                            "{pct}% {w}: {:?}",
                            link.lines
                        );
                        assert!(link.lines.last().unwrap().ends_with(" \u{2192}"));
                        assert!(link.lines[0].starts_with("Lesson: "));
                        let text_w = link_lines_text_w(link.rect.w);
                        for line in &link.lines {
                            assert!(
                                text_width(line, TextStyle::Small) <= text_w + 0.5,
                                "{pct}% {w}: {line:?} is wider than {text_w}"
                            );
                        }
                        assert!(link.rect.h >= size::CONTROL_COMPACT);
                        assert!(link.rect.right() <= w - 8.0 + 0.5);
                    }
                }
            });
        }
    }

    #[test]
    fn the_link_kinds_are_accent_and_info_with_a_44px_hit_area() {
        use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize};
        let p = crate::ui::theme::theme();
        let (_, outline, fg) = crate::ui::kit::button::kind_colors_for_test(ButtonKind::InfoLink);
        assert_eq!(fg, c(p.info));
        assert_eq!(
            crate::ui::kit::button::kind_colors_for_test(ButtonKind::Link).2,
            c(p.accent_text)
        );
        assert!(outline.is_none());
        assert!(ButtonSize::Small.height() >= 44.0);
        let _ = ButtonProps {
            kind: ButtonKind::Link,
            size: ButtonSize::Small,
            ..ButtonProps::default()
        };
    }

    #[test]
    fn the_side_cards_never_overlap_and_stay_in_the_column() {
        for w in [1920.0, 1440.0] {
            let slot = layout(content(w), &acc()).cards[2];
            for rows in 0..=2 {
                let (xp, rest) = side_layout(slot, &vec![ICON_BOX; rows]);
                assert!(xp.y >= slot.y - 0.01 && xp.bottom() <= slot.bottom() + 0.01);
                assert_eq!(rest.is_some(), rows > 0);
                if let Some(r) = rest {
                    assert!(
                        xp.bottom() + space::CARD_GAP <= r.y + 0.01,
                        "w {w} rows {rows}"
                    );
                    assert!(r.bottom() <= slot.bottom() + 0.01);
                    assert!(xp.h > 200.0, "w {w}: xp card {}", xp.h);
                }
            }
        }
    }

    #[test]
    fn every_card_state_draws_in_every_theme() {
        use super::super::data::*;
        let none = SideCards::default();
        let first_run = SideCards {
            rank: rank_row(&crate::community::ranked::RankView::NotRanked("Learn mode")),
            xp: xp_view(&[("Play time".into(), 12)], &[], Some((1, 12, 100))),
            ..SideCards::default()
        };
        let pending = SideCards {
            rank: rank_row(&crate::community::ranked::RankView::Pending),
            streak: streak_row(1, 0),
            ..SideCards::default()
        };
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for cards in [&full_cards(), &none, &first_run, &pending] {
                    assert!(
                        draw_headless_with(&view(), cards, kind, w) > 40,
                        "{kind:?} {w}"
                    );
                }
            }
        }
    }

    fn content(w: f32) -> Rect {
        Rect::new(0.0, 0.0, w, crate::gfx::VIRTUAL_H)
    }

    /// The page states the snapshot writers draw: the full run, the first run in Learn mode,
    /// and the cards with no rank, no streak or a pending rank.
    fn page_states() -> Vec<(&'static str, ScoreView, SideCards)> {
        use super::super::data::*;
        let mut data = full_run();
        data.accuracy = 77.0;
        data.stars = 3;
        data.grade = "B".into();
        data.summary.settings = "Learn \u{b7} Both hands \u{b7} 100% speed".into();
        let first = score_view(&data, &VsBest::FirstRun);
        let first_cards = SideCards {
            xp: xp_view(
                &[
                    ("Play time".to_string(), 18),
                    ("Notes hit".to_string(), 19),
                    ("First play of the day".to_string(), 25),
                ],
                &[],
                Some((1, 62, 100)),
            ),
            rank: rank_row(&crate::community::ranked::RankView::NotRanked("Learn mode")),
            ..SideCards::default()
        };
        let pending = SideCards {
            rank: rank_row(&crate::community::ranked::RankView::Pending),
            streak: streak_row(1, 0),
            ..full_cards()
        };
        let mut perfect = full_run();
        perfect.accuracy = 100.0;
        vec![
            ("full", view(), full_cards()),
            (
                "perfect",
                score_view(&perfect, &VsBest::Delta(4)),
                full_cards(),
            ),
            ("first run", first, first_cards),
            ("no side cards", view(), SideCards::default()),
            ("pending rank", view(), pending),
        ]
    }

    /// At every text size the hero's and the cards' text stays inside them and is not cut.
    #[test]
    fn score_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for (name, v, cards) in page_states() {
            for pct in [100, 115, 130] {
                for w in [1920.0, 1440.0] {
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        let l = layout(content(w), &v.accuracy_text());
                        let ring = Rect::new(
                            l.hero.x + 12.0,
                            l.hero.y + (l.hero.h - l.ring_d) / 2.0,
                            l.ring_d,
                            l.ring_d,
                        );
                        // The key caption closes the actions column and may use the gap above the cards.
                        let actions = Rect::new(
                            l.actions.x,
                            l.actions.y,
                            l.actions.w,
                            l.cards[0].y - l.actions.y,
                        );
                        boxes = vec![
                            ("summary", l.summary),
                            ("actions", actions),
                            ("ring", ring),
                            ("timing", l.cards[0]),
                            ("hardest bars", l.cards[1]),
                            ("xp", l.cards[2]),
                        ];
                        draw(
                            &v,
                            &cards,
                            "F\u{fc}r Elise",
                            Some("Ludwig van Beethoven"),
                            content(w),
                        );
                    });
                    // The title and composer are the song file's.
                    let cut =
                        texts_cut(&texts, &["F\u{fc}r Elise", " \u{b7} Ludwig van Beethoven"]);
                    for p in texts_crossing(&texts, &boxes)
                        .into_iter()
                        .chain(cut)
                        .chain(texts_overlapping(&texts))
                    {
                        problems.push(format!("{name} at {pct}% and {w}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Score", problems);
    }

    fn center(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn run_frame(input: FrameInput, w: f32) -> Outcome {
        let v = view();
        let mut out = Outcome::default();
        frame(input, || {
            out = draw(
                &v,
                &SideCards::default(),
                "F\u{fc}r Elise",
                Some("Ludwig van Beethoven"),
                content(w),
            )
        });
        out
    }

    #[test]
    fn the_layout_fits_in_both_widths_with_three_equal_columns() {
        for w in [1920.0, 1600.0, 1440.0] {
            let c = content(w);
            let l = layout(c, &acc());
            for r in [
                l.header, l.hero, l.actions, l.summary, l.cards[0], l.cards[1], l.cards[2],
            ] {
                assert!(r.x >= 0.0 && r.right() <= c.right() + 0.01, "w {w}: {r:?}");
                assert!(
                    r.y >= 0.0 && r.bottom() <= c.bottom() + 0.01,
                    "w {w}: {r:?}"
                );
            }
            assert!(
                (l.cards[0].w - l.cards[1].w).abs() < 0.01
                    && (l.cards[1].w - l.cards[2].w).abs() < 0.01
            );
            assert!(l.summary.w > 400.0, "w {w}: summary {}", l.summary.w);
            assert!(l.cards[0].h > 400.0, "w {w}: card {}", l.cards[0].h);
        }
        let wide = layout(content(1920.0), &acc());
        assert_eq!((wide.ring_d, wide.actions.w), (260.0, 300.0));
        let rail = layout(content(1440.0), &acc());
        assert_eq!((rail.ring_d, rail.actions.w), (200.0, 260.0));
    }

    #[test]
    fn the_buttons_say_what_the_player_chose() {
        let l = layout(content(1920.0), &acc());
        let btn = |i: usize| {
            // Retry, Back to song and Library stack in the actions column.
            let gap = 14.0;
            let total = 72.0 + gap + 56.0 + gap + 56.0 + gap + 20.0;
            let top = l.actions.y + (l.actions.h - total) / 2.0;
            let ys = [
                top + 36.0,
                top + 72.0 + gap + 28.0,
                top + 72.0 + gap + 56.0 + gap + 28.0,
            ];
            (l.actions.x + l.actions.w / 2.0, ys[i])
        };
        for (i, want) in [
            Outcome {
                retry: true,
                ..Outcome::default()
            },
            Outcome {
                back_to_song: true,
                ..Outcome::default()
            },
            Outcome {
                library: true,
                ..Outcome::default()
            },
        ]
        .into_iter()
        .enumerate()
        {
            crate::ui::kit::reset();
            let (x, y) = btn(i);
            run_frame(press(x, y), 1920.0);
            assert_eq!(run_frame(release(x, y), 1920.0), want, "button {i}");
        }
        crate::ui::kit::reset();
        let (x, y) = center(Rect::new(l.header.x, l.header.y, 150.0, l.header.h));
        run_frame(press(x, y), 1920.0);
        assert!(
            run_frame(release(x, y), 1920.0).back_to_song,
            "the header link"
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn r_enter_and_escape_act_on_the_page() {
        crate::ui::kit::reset();
        assert!(run_frame(keys(&[KeyCode::R]), 1920.0).retry);
        assert!(run_frame(keys(&[KeyCode::Enter]), 1920.0).library);
        assert!(run_frame(keys(&[KeyCode::Escape]), 1920.0).back);
        crate::ui::kit::reset();
    }

    #[test]
    fn enter_on_a_focused_button_does_not_also_open_the_library() {
        crate::ui::kit::reset();
        // Tab to Retry, then Enter.
        run_frame(keys(&[KeyCode::Tab]), 1920.0);
        run_frame(FrameInput::default(), 1920.0);
        let out = run_frame(keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.retry && !out.library, "{out:?}");
        crate::ui::kit::reset();
    }

    #[test]
    fn tab_visits_retry_back_to_song_then_library() {
        crate::ui::kit::reset();
        let mut order = Vec::new();
        for _ in 0..4 {
            run_frame(keys(&[KeyCode::Tab]), 1920.0);
            if let Some(f) = crate::ui::kit::focused() {
                order.push(f);
            }
        }
        let want = [
            id("retry"),
            id("back-to-song"),
            id("library"),
            id("header-back"),
        ];
        assert_eq!(order, want);
        crate::ui::kit::reset();
    }

    #[test]
    fn chips_wrap_when_they_do_not_fit() {
        assert_eq!(
            wrap_chips(&[100.0, 100.0, 100.0], 400.0, 10.0),
            vec![(0, 0.0), (0, 110.0), (0, 220.0)]
        );
        assert_eq!(
            wrap_chips(&[100.0, 100.0, 100.0], 250.0, 10.0),
            vec![(0, 0.0), (0, 110.0), (1, 0.0)]
        );
        assert_eq!(wrap_chips(&[500.0], 250.0, 10.0), vec![(0, 0.0)]);
    }

    /// Shapes painted for `view` in a headless egui pass.
    fn draw_headless(view: &ScoreView, kind: ThemeKind, w: f32) -> usize {
        draw_headless_with(view, &SideCards::default(), kind, w)
    }

    fn draw_headless_with(view: &ScoreView, cards: &SideCards, kind: ThemeKind, w: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(w);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(
                        view,
                        cards,
                        "F\u{fc}r Elise",
                        Some("Ludwig van Beethoven"),
                        content(w),
                    );
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        crate::ui::kit::reset();
        shapes
    }

    #[test]
    fn score_draws_in_every_theme_at_both_widths() {
        let empty = score_view(&ScoreData::default(), &VsBest::FirstRun);
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                assert!(draw_headless(&view(), kind, w) > 40, "{kind:?} {w}");
                assert!(draw_headless(&empty, kind, w) > 20, "{kind:?} {w} empty");
            }
        }
    }

    #[test]
    fn a_long_title_and_every_badge_still_draw() {
        for badge in [
            super::super::data::Badge::FirstRun,
            super::super::data::Badge::OneHand,
            super::super::data::Badge::None,
        ] {
            let mut v = view();
            v.badge = badge;
            v.settings = "Practice \u{b7} Right hand \u{b7} 75% speed \u{b7} Wait for me".into();
            assert!(draw_headless(&v, ThemeKind::Dark, 1440.0) > 40);
        }
    }

    /// Draw the page into a PNG through the offscreen renderer.
    fn render_png(
        view: &ScoreView,
        cards: &SideCards,
        kind: ThemeKind,
        w: f32,
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(w);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, bg);
                    draw(
                        view,
                        cards,
                        "F\u{fc}r Elise",
                        Some("Ludwig van Beethoven"),
                        content(w),
                    );
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `SCORE_PNG_DIR=/some/dir cargo test -p neothesia write_score_pngs -- --ignored`
    /// (the committed ones live in `design/studio-stage/2`).
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_score_pngs() {
        let out = std::env::var_os("SCORE_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set SCORE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let (v, cards) = (view(), full_cards());
        for (name, kind) in [
            ("dark", ThemeKind::Dark),
            ("light", ThemeKind::Light),
            ("high_contrast", ThemeKind::HighContrast),
        ] {
            render_png(&v, &cards, kind, 1920.0)
                .save(out.join(format!("score-{name}.png")))
                .unwrap();
        }
        // First run, Learn mode, not ranked, no advice.
        let mut data = full_run();
        data.accuracy = 77.0;
        data.stars = 3;
        data.grade = "B".into();
        data.summary.settings = "Learn \u{b7} Both hands \u{b7} 100% speed".into();
        let first = score_view(&data, &VsBest::FirstRun);
        let cards = SideCards {
            xp: super::super::data::xp_view(
                &[
                    ("Play time".to_string(), 18),
                    ("Notes hit".to_string(), 19),
                    ("First play of the day".to_string(), 25),
                ],
                &[],
                Some((1, 62, 100)),
            ),
            rank: super::super::data::rank_row(&crate::community::ranked::RankView::NotRanked(
                "Learn mode",
            )),
            ..SideCards::default()
        };
        render_png(&first, &cards, ThemeKind::Dark, 1920.0)
            .save(out.join("score-first-run-dark.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let (v, cards) = (view(), full_cards());
        vec![
            (
                "score-130-dark.png",
                render_png(&v, &cards, ThemeKind::Dark, 1920.0),
            ),
            (
                "score-130-rail-dark.png",
                render_png(&v, &cards, ThemeKind::Dark, 1440.0),
            ),
        ]
    }
}
