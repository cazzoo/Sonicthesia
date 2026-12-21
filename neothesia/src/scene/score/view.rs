//! The Score page's layout and painting. Pure of `Context`: it reads a [`ScoreView`] and says
//! what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{BinTone, ScoreView, TIMELINE_WEAK, avg_offset_text, bin_tone, hist_values};
use crate::gfx::{
    KeyCode, draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha};
use crate::ui::kit::display::{CHIP_H, ChipTone, card_shadow, chip, chip_width, paint_card, star_rating};
use crate::ui::kit::focus;
use crate::ui::kit::icon::Icon;
use crate::ui::kit::progress::{bar_series, progress_ring_with};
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub retry: bool,
    pub back_to_song: bool,
    pub library: bool,
    /// Escape: the history's Back.
    pub back: bool,
}

/// Where everything goes inside the content area.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub header: Rect,
    pub hero: Rect,
    pub ring_d: f32,
    /// The hero's centre column: badge, grade, stars and the stats.
    pub summary: Rect,
    pub actions: Rect,
    /// The bottom grid, three equal columns: Timing, then the two slots of the next task.
    pub cards: [Rect; 3],
}

/// The page layout for `content`; below the rail width the hero is smaller.
pub fn layout(content: Rect) -> Layout {
    let rail = content.w < size::RAIL_BELOW_WIDTH;
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let (hero_h, ring_d, actions_w, hero_gap) = if rail { (240.0, 200.0, 260.0, 36.0) } else { (300.0, 260.0, 300.0, 56.0) };
    let header = Rect::new(x, content.y + PAGE_GAP + 10.0, w, HEADER_H);
    let hero = Rect::new(x, header.bottom() + PAGE_GAP, w, hero_h);
    let inset = 12.0;
    let actions = Rect::new(hero.right() - inset - actions_w, hero.y, actions_w, hero_h);
    let sx = hero.x + inset + ring_d + hero_gap;
    let summary = Rect::new(sx, hero.y, (actions.x - hero_gap - sx).max(0.0), hero_h);
    let grid_y = hero.bottom() + PAGE_GAP;
    let grid = Rect::new(x, grid_y, w, (content.bottom() - PAGE_BOTTOM - grid_y).max(0.0));
    let cols = grid.columns(&[1.0; 3], space::CARD_GAP);
    Layout { header, hero, ring_d, summary, actions, cards: [cols[0], cols[1], cols[2]] }
}

/// Draw the page inside `content` and say what the player chose.
pub fn draw(view: &ScoreView, title: &str, composer: Option<&str>, content: Rect) -> Outcome {
    let l = layout(content);
    let mut out = Outcome::default();
    hero(view, &l, &mut out);
    header(view, title, composer, &l, &mut out);
    timing_card(view, l.cards[0]);
    // Slots for the Hardest bars card (cards[1]) and the XP and ranking cards (cards[2]).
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
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::CARD, 1.0, c(theme().border));
    }
}

// ---------------------------------------------------------------- header

/// A pill with room for a whole sentence (the kit chip stops at 240 px); `max_w` still caps it.
/// Returns the width it took.
fn pill(origin: (f32, f32), text: &str, tone: ChipTone, dot: bool, max_w: f32) -> f32 {
    let style = TextStyle::Caption;
    let pad = 14.0;
    let lead = if dot { 16.0 } else { 0.0 };
    let label = ellipsize(text, style, (max_w - 2.0 * pad - lead).max(0.0));
    let w = text_width(&label, style) + 2.0 * pad + lead;
    let fg = crate::ui::kit::display::tone_color(tone);
    let fill = match tone {
        ChipTone::Neutral => c(theme().surface_raised),
        _ => with_alpha(fg, 0.14),
    };
    draw_rounded_rectangle(origin.0, origin.1, w, CHIP_H, radius::FULL, fill);
    let mut x = origin.0 + pad;
    if dot {
        crate::gfx::draw_circle(x + 4.0, origin.1 + CHIP_H / 2.0, 4.0, fg);
        x += lead;
    }
    draw_styled(&label, x, origin.1 + (CHIP_H - 20.0) / 2.0, style, fg);
    w
}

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
    let back_rect = Rect::new(h.x, h.y + (h.h - size::CONTROL_COMPACT) / 2.0, bw, size::CONTROL_COMPACT);
    if button(id("header-back"), back_rect, &back).clicked {
        out.back_to_song = true;
    }

    // The session chip on the right.
    let chip_max = (h.w * 0.34).max(0.0);
    let chip_w = if view.settings.is_empty() { 0.0 } else { text_width(&view.settings, TextStyle::Caption) + 28.0 };
    let chip_x = h.right() - chip_w.min(chip_max);
    if !view.settings.is_empty() {
        pill((chip_x, h.y + (h.h - CHIP_H) / 2.0), &view.settings, ChipTone::Neutral, false, chip_max);
    }
    let right_edge = if view.settings.is_empty() { h.right() } else { chip_x };

    // "{title} · {composer}" centred between them.
    let style = TextStyle::BodyStrong;
    let avail = (right_edge - back_rect.right() - 2.0 * space::S20).max(0.0);
    let suffix = composer.filter(|s| !s.is_empty()).map(|s| format!(" \u{b7} {s}"));
    let sw = suffix.as_ref().map_or(0.0, |s| text_width(s, TextStyle::Body));
    let title_t = ellipsize(title, style, (avail - sw).max(avail / 2.0));
    let tw = text_width(&title_t, style);
    let suffix_t = suffix.map(|s| ellipsize(&s, TextStyle::Body, (avail - tw).max(0.0)).into_owned());
    let total = tw + suffix_t.as_ref().map_or(0.0, |s| text_width(s, TextStyle::Body));
    let mut x = (h.x + (h.w - total) / 2.0).clamp(back_rect.right() + space::S20, (right_edge - space::S20 - total).max(back_rect.right() + space::S20));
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
    progress_ring_with(
        ring_x,
        l.hero.y + l.ring_d / 2.0,
        l.ring_d,
        view.accuracy_fraction(),
        ChipTone::Accent,
        RING_THICKNESS,
        &view.accuracy_text(),
        Some("Accuracy"),
    );
    actions(l.actions, out);
    summary(view, l.summary);
}

fn actions(area: Rect, out: &mut Outcome) {
    let gap = 14.0;
    let (retry_h, row_h) = (72.0, size::CONTROL_PRIMARY);
    let caption_h = TextStyle::Caption.spec().line_height;
    let total = retry_h + gap + row_h + gap + row_h + gap + caption_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    let retry = ButtonProps {
        label: "Retry",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        icon: Some(Icon::Play),
        ..ButtonProps::default()
    };
    out.retry |= button(id("retry"), Rect::new(area.x, y, area.w, retry_h), &retry).clicked;
    y += retry_h + gap;
    let back = ButtonProps { label: "Back to song", kind: ButtonKind::Secondary, size: ButtonSize::Large, ..ButtonProps::default() };
    out.back_to_song |= button(id("back-to-song"), Rect::new(area.x, y, area.w, row_h), &back).clicked;
    y += row_h + gap;
    let library = ButtonProps { label: "Library", kind: ButtonKind::Ghost, size: ButtonSize::Large, ..ButtonProps::default() };
    out.library |= button(id("library"), Rect::new(area.x, y, area.w, row_h), &library).clicked;
    y += row_h + gap;
    let style = TextStyle::Caption;
    let text = ellipsize(KEY_CAPTION, style, area.w);
    let w = text_width(&text, style);
    draw_styled(&text, area.x + (area.w - w) / 2.0, y, style, c(theme().text_muted));
}

/// The badge, "Grade X" with the stars, and the four stats, centred in the hero's height.
fn summary(view: &ScoreView, area: Rect) {
    let p = theme();
    let pill_h = 36.0;
    let grade_style = TextStyle::H1;
    let grade_h = grade_style.spec().line_height.max(40.0);
    let stat_h = TextStyle::H2.spec().line_height + TextStyle::Small.spec().line_height;
    let badge = view.badge.text();
    let gap = 16.0;
    let total = badge.as_ref().map_or(0.0, |_| pill_h + gap) + grade_h + gap + stat_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    if let Some(text) = badge {
        let tone = if view.badge == super::data::Badge::OneHand { ChipTone::Neutral } else { ChipTone::Success };
        pill((area.x, y), &text, tone, true, area.w);
        y += pill_h + gap;
    }

    let grade = format!("Grade {}", view.grade);
    let gw = draw_styled(&grade, area.x, y + (grade_h - grade_style.spec().line_height) / 2.0, grade_style, c(p.text));
    let star_size = 40.0;
    let sx = area.x + gw + 22.0;
    if sx + 5.0 * star_size + 4.0 * space::S4 <= area.right() {
        star_rating(sx, y, star_size, view.stars, 5);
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
        draw_styled_ellipsized(value, x, y, (area.right() - x).max(0.0), TextStyle::H2, c(p.text));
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
    let title_h = TextStyle::H2.spec().line_height;
    let tw = draw_styled("Timing", inner.x, y, TextStyle::H2, c(p.text));
    let note = avg_offset_text(view.avg_offset_ms);
    let max_w = (inner.w - tw - space::S12).max(0.0);
    let note = ellipsize(&note, TextStyle::Small, max_w);
    let nw = text_width(&note, TextStyle::Small);
    let tone = if view.avg_offset_ms.abs() < 3.0 { p.text_muted } else { p.info };
    draw_styled(&note, inner.right() - nw, y + (title_h - 24.0) / 2.0 + 2.0, TextStyle::Small, c(tone));
    y += title_h + SECTION_GAP;

    // The breakdown chips, wrapped when the card is narrow.
    let labels: Vec<String> = view.breakdown.iter().map(|(n, v)| format!("{n} {v}")).collect();
    let widths: Vec<f32> = labels.iter().enumerate().map(|(i, t)| chip_width(t, i == 0)).collect();
    let spots = wrap_chips(&widths, inner.w, CHIP_GAP);
    let rows = spots.last().map_or(1, |s| s.0 + 1);
    for (i, ((row, dx), text)) in spots.iter().zip(&labels).enumerate() {
        let tone = match i {
            0 => ChipTone::Accent,
            3 => ChipTone::Danger,
            _ => ChipTone::Neutral,
        };
        chip((inner.x + dx, y + *row as f32 * (CHIP_H + 8.0)), text, tone, i == 0);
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
        BinTone::Muted => c(p.track),
    });
    draw_rectangle(hist.x, hist.bottom(), hist.w, 1.0, c(p.border));
    draw_rectangle(hist.x + hist.w / 2.0 - 1.0, hist.y, 2.0, hist.h + 6.0, with_alpha(c(p.text), 0.5));
    y = hist.bottom() + 6.0;

    let cap = TextStyle::Caption;
    let mid = text_width("On time", cap);
    draw_styled("Early", inner.x, y, cap, c(p.text_muted));
    draw_styled("On time", inner.x + (inner.w - mid) / 2.0, y, cap, c(p.text_muted));
    let late = text_width("Late", cap);
    draw_styled("Late", inner.right() - late, y, cap, c(p.text_muted));
    y += cap_h + 12.0;

    draw_styled("Across the song", inner.x, y, TextStyle::Overline, c(p.text_muted));
    y += label_h + 10.0;
    let line = Rect::new(inner.x, y, inner.w, TIMELINE_H);
    let slices: Vec<f32> = view
        .timeline
        .iter()
        .map(|t| t.map_or(0.12, |v| ((8.0 + (v - 0.5) * 72.0) / TIMELINE_H).clamp(0.18, 1.0)))
        .collect();
    bar_series(line, &slices, 6.0, 4.0, |i, _| match view.timeline.get(i).copied().flatten() {
        None => c(p.track),
        Some(v) if v < TIMELINE_WEAK => c(p.danger),
        Some(_) => c(p.success),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::score::data::tests::full_run;
    use crate::scene::score::data::score_view;
    use crate::scoring::run_summary::VsBest;
    use crate::scoring_data::ScoreData;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, keys, press, release};

    fn view() -> ScoreView {
        score_view(&full_run(), &VsBest::Delta(4))
    }

    fn content(w: f32) -> Rect {
        Rect::new(0.0, 0.0, w, crate::gfx::VIRTUAL_H)
    }

    fn center(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn run_frame(input: FrameInput, w: f32) -> Outcome {
        let v = view();
        let mut out = Outcome::default();
        frame(input, || out = draw(&v, "F\u{fc}r Elise", Some("Ludwig van Beethoven"), content(w)));
        out
    }

    #[test]
    fn the_layout_fits_in_both_widths_with_three_equal_columns() {
        for w in [1920.0, 1600.0, 1440.0] {
            let c = content(w);
            let l = layout(c);
            for r in [l.header, l.hero, l.actions, l.summary, l.cards[0], l.cards[1], l.cards[2]] {
                assert!(r.x >= 0.0 && r.right() <= c.right() + 0.01, "w {w}: {r:?}");
                assert!(r.y >= 0.0 && r.bottom() <= c.bottom() + 0.01, "w {w}: {r:?}");
            }
            assert!((l.cards[0].w - l.cards[1].w).abs() < 0.01 && (l.cards[1].w - l.cards[2].w).abs() < 0.01);
            assert!(l.summary.w > 400.0, "w {w}: summary {}", l.summary.w);
            assert!(l.cards[0].h > 400.0, "w {w}: card {}", l.cards[0].h);
        }
        let wide = layout(content(1920.0));
        assert_eq!((wide.ring_d, wide.actions.w), (260.0, 300.0));
        let rail = layout(content(1440.0));
        assert_eq!((rail.ring_d, rail.actions.w), (200.0, 260.0));
    }

    #[test]
    fn the_buttons_say_what_the_player_chose() {
        let l = layout(content(1920.0));
        let btn = |i: usize| {
            // Retry, Back to song and Library stack in the actions column.
            let gap = 14.0;
            let total = 72.0 + gap + 56.0 + gap + 56.0 + gap + 20.0;
            let top = l.actions.y + (l.actions.h - total) / 2.0;
            let ys = [top + 36.0, top + 72.0 + gap + 28.0, top + 72.0 + gap + 56.0 + gap + 28.0];
            (l.actions.x + l.actions.w / 2.0, ys[i])
        };
        for (i, want) in [
            Outcome { retry: true, ..Outcome::default() },
            Outcome { back_to_song: true, ..Outcome::default() },
            Outcome { library: true, ..Outcome::default() },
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
        assert!(run_frame(release(x, y), 1920.0).back_to_song, "the header link");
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
        let want = [id("retry"), id("back-to-song"), id("library"), id("header-back")];
        assert_eq!(order, want);
        crate::ui::kit::reset();
    }

    #[test]
    fn chips_wrap_when_they_do_not_fit() {
        assert_eq!(wrap_chips(&[100.0, 100.0, 100.0], 400.0, 10.0), vec![(0, 0.0), (0, 110.0), (0, 220.0)]);
        assert_eq!(wrap_chips(&[100.0, 100.0, 100.0], 250.0, 10.0), vec![(0, 0.0), (0, 110.0), (1, 0.0)]);
        assert_eq!(wrap_chips(&[500.0], 250.0, 10.0), vec![(0, 0.0)]);
    }

    /// Shapes painted for `view` in a headless egui pass.
    fn draw_headless(view: &ScoreView, kind: ThemeKind, w: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(w, gfx::VIRTUAL_H))),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(w);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(view, "F\u{fc}r Elise", Some("Ludwig van Beethoven"), content(w));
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
        for badge in [super::super::data::Badge::FirstRun, super::super::data::Badge::OneHand, super::super::data::Badge::None] {
            let mut v = view();
            v.badge = badge;
            v.settings = "Practice \u{b7} Right hand \u{b7} 75% speed \u{b7} Wait for me".into();
            assert!(draw_headless(&v, ThemeKind::Dark, 1440.0) > 40);
        }
    }

    /// Draw the page into a PNG through the offscreen renderer.
    fn render_png(view: &ScoreView, kind: ThemeKind, w: f32) -> image::RgbaImage {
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
                    draw(view, "F\u{fc}r Elise", Some("Ludwig van Beethoven"), content(w));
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
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_score_pngs() {
        let out = std::env::var_os("SCORE_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set SCORE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        render_png(&view(), ThemeKind::Dark, 1920.0).save(out.join("score-dark.png")).unwrap();
    }
}
