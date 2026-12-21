//! The Profile page's layout and painting. Pure of `Context`: it reads a [`ProfileView`] and
//! says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, ThemeKind, radius, size, space};

use super::data::{CAL_COLS, CAL_ROWS, CellTone, ChallengeView, ProfileView};
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width,
};
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::{ChipTone, avatar, card_shadow, chip, paint_card, tone_color, tone_fill};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::progress::progress_bar;
use crate::ui::kit::WidgetId;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

const CELL: f32 = 22.0;
const CELL_GAP: f32 = 5.0;
const LABEL_W: f32 = 20.0;
const LABEL_GAP: f32 = 10.0;
const CAL_W: f32 = CAL_COLS as f32 * CELL + (CAL_COLS as f32 - 1.0) * CELL_GAP;
const CAL_H: f32 = CAL_ROWS as f32 * CELL + (CAL_ROWS as f32 - 1.0) * CELL_GAP;
const TITLE_H: f32 = 32.0;
const TITLE_GAP: f32 = 14.0;
const BLOCK_PAD: f32 = 14.0;
const BLOCK_H: f32 = 136.0;
const BLOCK_GAP: f32 = 12.0;
const OVERLINE_H: f32 = 28.0;
const TILE_H: f32 = 92.0;
const TILE_GAP: f32 = 12.0;
const ROW_TILE_H: f32 = 72.0;
const PAGE_GAP: f32 = 24.0;
const PILL_H: f32 = 44.0;
const EMPTY_CHALLENGES_H: f32 = 56.0;
const ROW_LABELS: [(u8, &str); 4] = [(0, "M"), (2, "W"), (4, "F"), (6, "S")];

fn id(name: &str) -> WidgetId {
    WidgetId::new("profile").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    /// "Swap" on the daily challenge at this index.
    pub swap: Option<usize>,
    /// "Following N \u{2192}".
    pub community: bool,
}

/// Where everything goes, relative to the content area's top-left.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    /// Below the rail width: the totals are a row under the header and the cards are two columns.
    pub rail: bool,
    pub header: Rect,
    pub avatar_d: f32,
    pub streak: Rect,
    pub challenges: Rect,
    /// The Totals card (wide) or the row of four tiles (rail).
    pub totals: Rect,
    /// The empty slot for the Achievements and Recent runs row (the next task fills it).
    pub bottom: Rect,
    /// The page's height, for the scroll area.
    pub height: f32,
}

fn challenges_h(n: usize) -> f32 {
    let body = if n == 0 { EMPTY_CHALLENGES_H } else { n as f32 * BLOCK_H + (n as f32 - 1.0) * BLOCK_GAP };
    2.0 * space::CARD_PAD + TITLE_H + BLOCK_GAP + body
}

fn streak_h() -> f32 {
    2.0 * space::CARD_PAD + TITLE_H + TITLE_GAP + CAL_H + TITLE_GAP + TextStyle::Small.spec().line_height
}

fn totals_card_h() -> f32 {
    2.0 * space::CARD_PAD + TITLE_H + BLOCK_GAP + 2.0 * TILE_H + TILE_GAP
}

/// The page layout for `content` with `n` challenge blocks.
pub fn layout(content: Rect, n: usize) -> Layout {
    let rail = content.w < size::RAIL_BELOW_WIDTH;
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let avatar_d = if rail { 84.0 } else { 104.0 };
    let header = Rect::new(x, content.y + space::PAGE_TOP, w, avatar_d);
    let mut y = header.bottom() + PAGE_GAP;
    let streak_w = (CAL_W + LABEL_W + LABEL_GAP + 2.0 * space::CARD_PAD).min(w);
    let (streak, challenges, totals);
    if rail {
        totals = Rect::new(x, y, w, ROW_TILE_H);
        y = totals.bottom() + PAGE_GAP;
        let row_h = streak_h().max(challenges_h(n));
        streak = Rect::new(x, y, streak_w, row_h);
        challenges = Rect::new(streak.right() + PAGE_GAP, y, (w - streak_w - PAGE_GAP).max(0.0), row_h);
        y += row_h;
    } else {
        let row_h = streak_h().max(challenges_h(n)).max(totals_card_h());
        let rest = (w - streak_w - 2.0 * PAGE_GAP).max(0.0) / 2.0;
        streak = Rect::new(x, y, streak_w, row_h);
        challenges = Rect::new(streak.right() + PAGE_GAP, y, rest, row_h);
        totals = Rect::new(challenges.right() + PAGE_GAP, y, rest, row_h);
        y += row_h;
    }
    let bottom = Rect::new(x, y + PAGE_GAP, w, 0.0);
    let height = bottom.bottom() + PAGE_GAP - content.y;
    Layout { rail, header, avatar_d, streak, challenges, totals, bottom, height }
}

/// The block of challenge `i` inside the Challenges card.
pub fn block_rect(card: Rect, i: usize) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let y = inner.y + TITLE_H + BLOCK_GAP + i as f32 * (BLOCK_H + BLOCK_GAP);
    Rect::new(inner.x, y, inner.w, BLOCK_H)
}

/// The "Swap" link's rect in a block: 44 px tall, centred on the overline row.
pub fn swap_rect(block: Rect) -> Rect {
    let props = swap_props();
    let w = button_width(&props);
    let row_cy = block.y + BLOCK_PAD + OVERLINE_H / 2.0;
    let h = ButtonSize::Small.height();
    Rect::new(block.right() - BLOCK_PAD - w, row_cy - h / 2.0, w, h)
}

fn swap_props() -> ButtonProps<'static> {
    ButtonProps { label: "Swap", kind: ButtonKind::Link, size: ButtonSize::Small, ..ButtonProps::default() }
}

/// Draw the page inside `content` (it scrolls when taller) and say what the player chose.
pub fn draw(view: &ProfileView, content: Rect) -> Outcome {
    let n = view.challenges.len();
    let height = layout(content, n).height;
    let mut out = Outcome::default();
    scroll_area_on(id("scroll"), content, height, theme().bg, |origin| {
        let l = layout(Rect::new(origin.x, origin.y, origin.w, content.h), n);
        header(view, &l, &mut out);
        streak_card(view, l.streak);
        challenges_card(view, l.challenges, &mut out);
        totals(view, &l);
        // The Achievements and Recent runs row goes into `l.bottom` (next task).
    });
    out
}

/// The page when progress could not be loaded.
pub fn draw_unavailable(content: Rect) {
    let x = content.x + space::PAGE_X;
    let y = content.y + space::PAGE_TOP;
    draw_styled("Profile", x, y, TextStyle::H1, c(theme().text));
    draw_styled("Progress could not be loaded.", x, y + 56.0, TextStyle::Body, c(theme().text_muted));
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

fn card_title(inner: Rect, title: &str) {
    draw_styled(title, inner.x, inner.y, TextStyle::H2, c(theme().text));
}

// ---------------------------------------------------------------- header

/// A pill 44 px tall with a leading icon and text.
fn pill_width(label: &str, icon: bool) -> f32 {
    let lead = if icon { 20.0 + 8.0 } else { 0.0 };
    text_width(label, TextStyle::Small) + 2.0 * 18.0 + lead
}

fn header(view: &ProfileView, l: &Layout, out: &mut Outcome) {
    let p = theme();
    let h = l.header;
    avatar(h.x + l.avatar_d / 2.0 + 6.0, h.y + h.h / 2.0, l.avatar_d, &view.initials, 0, Some(ChipTone::Accent));
    let left = h.x + l.avatar_d + 28.0 + 6.0;

    // The pills, right-aligned and centred on the avatar.
    let mut right = h.right();
    let pill_y = h.y + (h.h - PILL_H) / 2.0;
    if let Some(label) = &view.following_pill {
        let w = pill_width(label, false);
        let rect = Rect::new(right - w, pill_y, w, PILL_H);
        let res = interact(id("following"), rect, true, true);
        let fill = if res.hovered { c(p.surface_hover) } else { c(p.surface_raised) };
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, fill);
        draw_styled(label, rect.x + 18.0, rect.y + (PILL_H - 24.0) / 2.0, TextStyle::Small, c(p.text_muted));
        if res.focused {
            paint_focus_ring(rect, radius::FULL, c(p.bg));
        }
        if res.clicked {
            out.community = true;
        }
        right = rect.x - 12.0;
    }
    if let Some(label) = &view.streak_pill {
        let w = pill_width(label, true);
        let rect = Rect::new(right - w, pill_y, w, PILL_H);
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, tone_fill(ChipTone::Neutral));
        draw_icon(Icon::Flame, rect.x + 18.0 + 10.0, rect.y + PILL_H / 2.0, 20.0, c(p.warning));
        draw_styled(label, rect.x + 18.0 + 28.0, rect.y + (PILL_H - 24.0) / 2.0, TextStyle::Small, c(p.text));
        right = rect.x - 12.0;
    }

    // Name and level, then the XP bar.
    let name_style = if l.rail { TextStyle::H1 } else { TextStyle::Display };
    let name_h = name_style.spec().line_height;
    let xp_h = 24.0;
    let total = name_h + 10.0 + xp_h;
    let mut y = h.y + ((h.h - total) / 2.0).max(0.0);
    let avail = (right - 28.0 - left).max(0.0);
    let chip_w = text_width(&format!("Level {}", view.level), TextStyle::Caption) + 28.0;
    let name = ellipsize(&view.name, name_style, (avail - chip_w - 18.0).max(avail / 2.0));
    let nw = draw_styled(&name, left, y, name_style, c(p.text));
    let chip_x = (left + nw + 18.0).min((left + avail - chip_w).max(left));
    chip((chip_x, y + name_h - 36.0 - 4.0), &format!("Level {}", view.level), ChipTone::Accent, false);
    y += name_h + 10.0;

    let bar_max = 760.0f32.min(avail);
    let text = ellipsize(&view.xp_text, TextStyle::Small, bar_max * 0.5);
    let tw = text_width(&text, TextStyle::Small);
    let bar_w = (bar_max - tw - 16.0).max(40.0);
    progress_bar(Rect::new(left, y + (xp_h - 6.0) / 2.0, bar_w, 6.0), view.xp_fraction, ChipTone::Accent, None, None);
    draw_styled(&text, left + bar_w + 16.0, y, TextStyle::Small, c(p.text_muted));
}

// ---------------------------------------------------------------- streak

fn cell_color(tone: CellTone) -> crate::gfx::Color {
    let p = theme();
    match tone {
        CellTone::Counted | CellTone::Today => c(p.accent),
        CellTone::Some => with_alpha(c(p.accent), 0.45),
        CellTone::None => c(p.track),
    }
}

fn streak_card(view: &ProfileView, card: Rect) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    card_title(inner, "Streak");
    let note = "last 12 weeks";
    let nw = text_width(note, TextStyle::Small);
    draw_styled(note, inner.right() - nw, inner.y + 4.0, TextStyle::Small, c(p.text_muted));

    let top = inner.y + TITLE_H + TITLE_GAP;
    let grid_x = inner.x + LABEL_W + LABEL_GAP;
    for (row, label) in ROW_LABELS {
        draw_styled(label, inner.x, top + row as f32 * (CELL + CELL_GAP) + 1.0, TextStyle::Caption, c(p.text_muted));
    }
    for &(col, row, tone) in &view.cells {
        let (x, y) = (grid_x + col as f32 * (CELL + CELL_GAP), top + row as f32 * (CELL + CELL_GAP));
        draw_rounded_rectangle(x, y, CELL, CELL, 5.0, cell_color(tone));
        if tone == CellTone::Today {
            draw_rounded_rectangle_lines(x - 2.0, y - 2.0, CELL + 4.0, CELL + 4.0, 7.0, 2.0, c(p.text));
        }
    }
    let y = top + CAL_H + TITLE_GAP;
    draw_styled_ellipsized(&view.streak_line, inner.x, y, inner.w, TextStyle::Small, c(p.text_muted));
}

// ---------------------------------------------------------------- challenges

fn challenges_card(view: &ProfileView, card: Rect, out: &mut Outcome) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    card_title(inner, "Challenges");
    if view.challenges.is_empty() {
        let y = inner.y + TITLE_H + BLOCK_GAP;
        draw_styled_ellipsized("No challenges yet. Play a song to get started.", inner.x, y, inner.w, TextStyle::Body, c(p.text_muted));
        return;
    }
    for (i, ch) in view.challenges.iter().enumerate() {
        challenge_block(ch, block_rect(card, i), i, out);
    }
}

fn challenge_block(ch: &ChallengeView, block: Rect, i: usize, out: &mut Outcome) {
    let p = theme();
    draw_rounded_rectangle(block.x, block.y, block.w, block.h, radius::CONTROL, c(p.surface_raised));
    let inner = block.inset(BLOCK_PAD);
    let mut y = inner.y;
    let row_cy = y + OVERLINE_H / 2.0;
    draw_styled(ch.overline, inner.x, row_cy - 10.0, TextStyle::Overline, c(p.text_muted));
    if ch.done {
        let label = "Done";
        let w = text_width(label, TextStyle::Caption);
        draw_styled(label, inner.right() - w, row_cy - 10.0, TextStyle::Caption, c(p.success));
        draw_icon(Icon::Check, inner.right() - w - 8.0 - 10.0, row_cy, 20.0, c(p.success));
    } else if ch.swap.is_some() {
        let rect = swap_rect(block);
        if button(id("swap").with(i), rect, &swap_props()).clicked {
            out.swap = ch.swap;
        }
    }
    y += OVERLINE_H + 8.0;
    draw_styled_ellipsized(&ch.title, inner.x, y, inner.w, TextStyle::BodyStrong, c(p.text));
    y += 28.0 + 8.0;
    let tone = if ch.done { ChipTone::Success } else { ChipTone::Accent };
    progress_bar(Rect::new(inner.x, y, inner.w, 6.0), ch.fraction, tone, None, None);
    y += 6.0 + 8.0;
    draw_styled(&ch.progress, inner.x, y, TextStyle::Caption, c(p.text_muted));
    let rw = text_width(&ch.reward, TextStyle::Caption);
    draw_styled(&ch.reward, inner.right() - rw, y, TextStyle::Caption, tone_color(if ch.done { ChipTone::Success } else { ChipTone::Neutral }));
}

// ---------------------------------------------------------------- totals

fn totals(view: &ProfileView, l: &Layout) {
    let p = theme();
    if l.rail {
        let cols = l.totals.columns(&[1.0; 4], space::S16);
        for (col, (value, label)) in cols.iter().zip(&view.totals) {
            card_chrome(*col);
            let inner = col.inset_xy(space::S20, 0.0);
            let vw = text_width(value, TextStyle::H2);
            let cy = col.y + (col.h - TextStyle::H2.spec().line_height) / 2.0;
            draw_styled(value, inner.x, cy, TextStyle::H2, c(p.text));
            draw_styled_ellipsized(label, inner.x + vw + 10.0, cy + 4.0, (inner.w - vw - 10.0).max(0.0), TextStyle::Small, c(p.text_muted));
        }
        return;
    }
    card_chrome(l.totals);
    let inner = l.totals.inset(space::CARD_PAD);
    card_title(inner, "Totals");
    let grid = Rect::new(inner.x, inner.y + TITLE_H + BLOCK_GAP, inner.w, 2.0 * TILE_H + TILE_GAP);
    let rows = [Rect::new(grid.x, grid.y, grid.w, TILE_H), Rect::new(grid.x, grid.y + TILE_H + TILE_GAP, grid.w, TILE_H)];
    for (r, row) in rows.iter().enumerate() {
        for (k, tile) in row.columns(&[1.0, 1.0], TILE_GAP).into_iter().enumerate() {
            let (value, label) = &view.totals[r * 2 + k];
            draw_rounded_rectangle(tile.x, tile.y, tile.w, tile.h, radius::CONTROL, c(p.surface_raised));
            let t = tile.inset_xy(18.0, 16.0);
            draw_styled_ellipsized(value, t.x, t.y, t.w, TextStyle::H2, c(p.text));
            draw_styled_ellipsized(label, t.x, t.y + TextStyle::H2.spec().line_height, t.w, TextStyle::Small, c(p.text_muted));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::profile::data::tests::{empty_snapshot, snapshot};
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, keys, press, release};
    use crate::gfx::KeyCode;

    /// The content area at a window width: 1920 and 1440 leave a sidebar and a rail.
    fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 { size::SIDEBAR } else { size::SIDEBAR_RAIL };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    fn full() -> ProfileView {
        ProfileView::build(&snapshot(), Some("MeloMouse"), Some(6), 2)
    }

    fn empty() -> ProfileView {
        ProfileView::build(&empty_snapshot(), None, None, 0)
    }

    fn run(view: &ProfileView, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(view, content(window)));
        out
    }

    #[test]
    fn the_wide_layout_is_three_columns_with_an_auto_streak() {
        let c = content(1920.0);
        let l = layout(c, 2);
        assert!(!l.rail);
        assert_eq!(l.avatar_d, 104.0);
        assert!((l.streak.w - 405.0).abs() < 0.01, "{}", l.streak.w);
        assert!((l.challenges.w - l.totals.w).abs() < 0.01);
        assert_eq!(l.streak.y, l.challenges.y);
        assert_eq!(l.challenges.y, l.totals.y);
        assert!((l.streak.h - l.totals.h).abs() < 0.01);
        for r in [l.header, l.streak, l.challenges, l.totals] {
            assert!(r.x >= c.x && r.right() <= c.right() + 0.01, "{r:?}");
        }
        assert_eq!(l.bottom.h, 0.0);
    }

    #[test]
    fn the_rail_layout_puts_the_totals_row_first() {
        let c = content(1440.0);
        let l = layout(c, 2);
        assert!(l.rail);
        assert_eq!(l.avatar_d, 84.0);
        assert!(l.totals.bottom() < l.streak.y);
        assert_eq!(l.totals.h, ROW_TILE_H);
        assert_eq!(l.streak.y, l.challenges.y);
        assert!(l.streak.right() < l.challenges.x);
        assert!(l.challenges.right() <= c.right() + 0.01);
    }

    #[test]
    fn the_swap_link_has_a_44px_hit_area_inside_its_block() {
        for w in [1920.0, 1440.0] {
            let l = layout(content(w), 2);
            let block = block_rect(l.challenges, 0);
            let r = swap_rect(block);
            assert!(r.h >= size::HIT_MIN);
            assert!(r.x >= block.x && r.right() <= block.right() + 0.01);
            assert!(r.y >= block.y && r.bottom() <= block.bottom());
        }
    }

    #[test]
    fn swap_reports_the_daily_index() {
        let l = layout(content(1920.0), 2);
        let r = swap_rect(block_rect(l.challenges, 0));
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run(&full(), press(x, y), 1920.0);
        let out = run(&full(), release(x, y), 1920.0);
        assert_eq!(out, Outcome { swap: Some(0), community: false });
        crate::ui::kit::reset();
    }

    #[test]
    fn the_following_pill_opens_community() {
        let l = layout(content(1920.0), 2);
        let w = pill_width("Following 6 \u{2192}", false);
        let (x, y) = (l.header.right() - w / 2.0, l.header.y + l.header.h / 2.0);
        crate::ui::kit::reset();
        run(&full(), press(x, y), 1920.0);
        let out = run(&full(), release(x, y), 1920.0);
        assert!(out.community, "{out:?}");
        crate::ui::kit::reset();
        // Without community there is no pill to press.
        let mut v = full();
        v.following_pill = None;
        run(&v, press(x, y), 1920.0);
        assert_eq!(run(&v, release(x, y), 1920.0), Outcome::default());
        crate::ui::kit::reset();
    }

    #[test]
    fn tab_reaches_the_pill_and_swap() {
        crate::ui::kit::reset();
        let v = full();
        run(&v, keys(&[KeyCode::Tab]), 1920.0);
        run(&v, FrameInput::default(), 1920.0);
        run(&v, keys(&[KeyCode::Tab]), 1920.0);
        run(&v, FrameInput::default(), 1920.0);
        let out = run(&v, keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.swap.is_some() || out.community, "{out:?}");
        crate::ui::kit::reset();
    }

    fn draw_headless(view: &ProfileView, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(window, gfx::VIRTUAL_H))),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(view, content(window));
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
    fn profile_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                assert!(draw_headless(&full(), kind, w) > 60, "{kind:?} {w}");
                assert!(draw_headless(&empty(), kind, w) > 20, "empty {kind:?} {w}");
            }
        }
    }

    fn render_png(view: &ProfileView, kind: ThemeKind, window: f32) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(window, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, window, gfx::VIRTUAL_H, bg);
                    // The sidebar's width is left empty; the page draws in the content area.
                    let side = if window >= 1600.0 { size::SIDEBAR } else { size::SIDEBAR_RAIL };
                    draw(view, Rect::new(side, 0.0, window - side, gfx::VIRTUAL_H));
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `PROFILE_PNG_DIR=/some/dir cargo test -p neothesia write_profile_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_profile_pngs() {
        let out = std::env::var_os("PROFILE_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set PROFILE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        render_png(&full(), ThemeKind::Dark, 1920.0).save(out.join("profile-dark.png")).unwrap();
        render_png(&full(), ThemeKind::Light, 1440.0).save(out.join("profile-rail-light.png")).unwrap();
        render_png(&empty(), ThemeKind::Dark, 1920.0).save(out.join("profile-new-dark.png")).unwrap();
    }
}
