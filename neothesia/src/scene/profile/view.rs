//! The Profile page's layout and painting. Pure of `Context`: it reads a [`ProfileView`] and
//! says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, ThemeKind, radius, size, space};

use super::data::{
    AchFilter, AchTile, CAL_COLS, CAL_ROWS, CellTone, ChallengeView, NO_RUNS, PageState,
    ProfileView, ach_cols, ach_count_text, ach_shown, ach_toggle, ordered_achievements, run_cap,
};
use crate::gfx::{
    draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_styled_ellipsized, drop_parts, ellipsize, text_width, wrap_lines, wrap_parts,
};
use crate::progress::engine::AchievementView;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha,
};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::{
    ChipTone, ICON_PILL_H, avatar, card_shadow, chip, icon_pill, icon_pill_width, paint_card,
    star_rating, tone_color, tone_fill,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::progress::progress_bar;
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_width};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

const CELL: f32 = 22.0;
const CELL_GAP: f32 = 5.0;
const LABEL_W: f32 = 20.0;
const LABEL_GAP: f32 = 10.0;
const CAL_W: f32 = CAL_COLS as f32 * CELL + (CAL_COLS as f32 - 1.0) * CELL_GAP;
const CAL_H: f32 = CAL_ROWS as f32 * CELL + (CAL_ROWS as f32 - 1.0) * CELL_GAP;
const TITLE_H_MIN: f32 = 32.0;
const TITLE_GAP: f32 = 14.0;
const BLOCK_PAD: f32 = 14.0;
const BLOCK_H_MIN: f32 = 136.0;
const BLOCK_GAP: f32 = 12.0;
const OVERLINE_H: f32 = 28.0;
const TILE_H_MIN: f32 = 92.0;
const TILE_GAP: f32 = 12.0;
const ROW_TILE_H: f32 = 72.0;
const PAGE_GAP: f32 = 24.0;
const EMPTY_CHALLENGES_H: f32 = 56.0;
const HEAD_H: f32 = size::HIT_MIN;
const ACH_GAP: f32 = 12.0;
const ACH_PAD: f32 = 14.0;
const ACH_GLYPH: f32 = 52.0;
const RUN_H_MIN: f32 = 58.0;
const RUN_STARS: f32 = 15.0;
const RUN_ACC_W: f32 = 58.0;
const EMPTY_BODY_H: f32 = 56.0;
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
    /// A Recent runs row, by index.
    pub open_run: Option<usize>,
    /// "Library \u{2192}".
    pub library: bool,
}

/// What the page's size depends on. Line counts are 0 for "not measured", which reads as one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Shape {
    pub challenges: usize,
    /// Achievements the filter lists.
    pub ach_len: usize,
    pub expanded: bool,
    /// Recent runs available (the page shows up to its cap).
    pub runs: usize,
    /// Lines of the streak footer.
    pub streak_lines: usize,
    /// Lines of the "No challenges yet" copy.
    pub empty_lines: usize,
    /// The four totals tiles of the rail layout stack their label under the value.
    pub totals_stacked: bool,
    pub ach: AchGrid,
    /// Lines of the longest meta line among the runs shown.
    pub run_lines: usize,
}

/// How the Achievements card has to be laid out at this text size and width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AchGrid {
    /// Lines of the longest tile name (up to 2) and description (up to 4).
    pub name_lines: usize,
    pub desc_lines: usize,
    /// The "{u} of {n}" count sits under the title instead of beside it.
    pub head_stacked: bool,
}

impl Shape {
    /// The shape of the page for a content area `content_w` wide.
    pub fn of(view: &ProfileView, state: &PageState, content_w: f32) -> Self {
        let wd = widths(content_w);
        let list = ordered_achievements(&view.achievements, state.filter());
        let streak_lines = wrap_parts(
            &view.streak_line,
            TextStyle::Small,
            wd.streak - 2.0 * space::CARD_PAD,
            2,
        )
        .len();
        let empty_lines = if view.challenges.is_empty() {
            wrap_lines(
                NO_CHALLENGES,
                TextStyle::Body,
                wd.challenges - 2.0 * space::CARD_PAD,
                None,
            )
            .len()
        } else {
            0
        };
        let totals_stacked = wd.rail
            && view.totals.iter().any(|(value, label)| {
                let tile_w = (wd.totals - 3.0 * space::S16) / 4.0 - 2.0 * space::S20;
                text_width(value, TextStyle::H2) + 10.0 + text_width(label, TextStyle::Small)
                    > tile_w
            });
        let run_lines = view
            .runs
            .iter()
            .take(run_cap(wd.rail))
            .map(|r| {
                wrap_parts(
                    &r.meta,
                    TextStyle::Caption,
                    run_text_w(wd.runs - 2.0 * space::CARD_PAD),
                    2,
                )
                .len()
            })
            .max()
            .unwrap_or(1);
        Self {
            challenges: view.challenges.len(),
            ach_len: list.len(),
            expanded: state.expanded,
            runs: view.runs.len(),
            streak_lines,
            empty_lines,
            totals_stacked,
            ach: ach_grid(view, &list, state.expanded, &wd),
            run_lines,
        }
    }
}

const NO_CHALLENGES: &str = "No challenges yet. Play a song to get started.";

/// The column widths of the page for a content area `content_w` wide.
struct Widths {
    rail: bool,
    w: f32,
    streak: f32,
    challenges: f32,
    totals: f32,
    ach: f32,
    runs: f32,
}

fn widths(content_w: f32) -> Widths {
    let rail = content_w < size::RAIL_BELOW_WIDTH;
    let w = (content_w - 2.0 * space::PAGE_X).max(0.0);
    let streak = (CAL_W + LABEL_W + LABEL_GAP + 2.0 * space::CARD_PAD).min(w);
    let (challenges, totals) = if rail {
        ((w - streak - PAGE_GAP).max(0.0), w)
    } else {
        let rest = (w - streak - 2.0 * PAGE_GAP).max(0.0) / 2.0;
        (rest, rest)
    };
    let (ratio, gap) = if rail {
        ([1.5, 1.0], 20.0)
    } else {
        ([1.6, 1.0], PAGE_GAP)
    };
    let cols = Rect::new(0.0, 0.0, w, 1.0).columns(&ratio, gap);
    Widths {
        rail,
        w,
        streak,
        challenges,
        totals,
        ach: cols[0].w,
        runs: cols[1].w,
    }
}

/// The width of a run row's title and meta text.
fn run_text_w(row_w: f32) -> f32 {
    let stars_w = 5.0 * RUN_STARS + 4.0 * space::S4;
    (row_w - 6.0 - RUN_ACC_W - 14.0 - stars_w - 14.0 - 6.0).max(0.0)
}

/// The width of an achievement tile's name and description.
fn ach_text_w(card_w: f32, cols: usize) -> f32 {
    let tile_w = (card_w - 2.0 * space::CARD_PAD - (cols as f32 - 1.0) * ACH_GAP) / cols as f32;
    (tile_w - 2.0 * ACH_PAD - ACH_GLYPH - 14.0).max(0.0)
}

/// The lines of a tile's description. A trailing "n / m" progress never splits: when it does not
/// fit after the text, it moves whole to the next line and the dot takes its place.
fn tile_desc_lines(desc: &str, w: f32, max_lines: usize) -> Vec<String> {
    const SEP: &str = " \u{b7} ";
    let style = TextStyle::Caption;
    let Some((head, progress)) = desc
        .rsplit_once(SEP)
        .filter(|(_, p)| p.contains(" / ") && p.split(" / ").all(|n| n.parse::<u32>().is_ok()))
    else {
        return wrap_lines(desc, style, w, Some(max_lines));
    };
    let mut lines = wrap_lines(head, style, w, None);
    match lines.last_mut() {
        Some(last) if text_width(&format!("{last}{SEP}{progress}"), style) <= w => {
            last.push_str(SEP);
            last.push_str(progress);
        }
        _ => lines.push(progress.to_string()),
    }
    if lines.len() > max_lines {
        // Out of lines: the progress stays and the text before it is cut.
        let tail = lines.pop().unwrap_or_default();
        let kept = wrap_lines(&lines.join(" "), style, w, Some(max_lines - 1));
        lines = kept;
        lines.push(tail);
    }
    lines
}

fn ach_grid(view: &ProfileView, list: &[&AchievementView], expanded: bool, wd: &Widths) -> AchGrid {
    let cols = ach_cols(wd.rail);
    let tw = ach_text_w(wd.ach, cols);
    let (mut name_lines, mut desc_lines) = (1, 1);
    for a in list.iter().take(ach_shown(list.len(), wd.rail, expanded)) {
        let t = AchTile::of(a);
        name_lines = name_lines.max(wrap_lines(&t.name, TextStyle::BodyStrong, tw, Some(2)).len());
        desc_lines = desc_lines.max(tile_desc_lines(&t.description, tw, 4).len());
    }
    let inner_w = wd.ach - 2.0 * space::CARD_PAD;
    let beside = inner_w
        - segmented_fit_width(&AchFilter::LABELS, false)
        - text_width("Achievements", TextStyle::H2)
        - 24.0;
    let head_stacked = text_width(&ach_count_text(&view.achievements), TextStyle::Body) > beside;
    AchGrid {
        name_lines,
        desc_lines,
        head_stacked,
    }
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
    /// The Achievements and Recent runs row.
    pub bottom: Rect,
    pub achievements: Rect,
    pub runs: Rect,
    /// The page's height, for the scroll area.
    pub height: f32,
    pub shape: Shape,
}

/// A card title row at the active text size.
fn title_h() -> f32 {
    TITLE_H_MIN.max(TextStyle::H2.spec().line_height)
}

/// A challenge block: the overline row, the title, the bar and the progress line.
fn block_h() -> f32 {
    let inside = OVERLINE_H
        + 8.0
        + TextStyle::BodyStrong.spec().line_height
        + 8.0
        + 6.0
        + 8.0
        + TextStyle::Caption.spec().line_height;
    BLOCK_H_MIN.max(2.0 * BLOCK_PAD + inside)
}

/// A totals tile: its value over its label.
fn tile_h() -> f32 {
    TILE_H_MIN.max(32.0 + TextStyle::H2.spec().line_height + TextStyle::Small.spec().line_height)
}

/// A Recent runs row: the title over the meta line, which may take `lines` lines.
fn run_h(lines: usize) -> f32 {
    RUN_H_MIN.max(
        TextStyle::BodyStrong.spec().line_height
            + lines.max(1) as f32 * TextStyle::Caption.spec().line_height
            + 10.0,
    )
}

/// A rail totals tile: the value beside its label, or over it when `stacked`.
fn row_tile_h(stacked: bool) -> f32 {
    if stacked {
        ROW_TILE_H.max(
            2.0 * space::S16
                + TextStyle::H2.spec().line_height
                + TextStyle::Small.spec().line_height,
        )
    } else {
        ROW_TILE_H
    }
}

/// The header block: the name, then the XP line.
fn header_text_h(rail: bool) -> f32 {
    let name = if rail {
        TextStyle::H1
    } else {
        TextStyle::Display
    };
    name.spec().line_height + 10.0 + TextStyle::Small.spec().line_height
}

/// The header is the avatar's height, and grows when the text is taller than it did at 100 %.
fn header_h(avatar_d: f32, rail: bool) -> f32 {
    let name = if rail {
        TextStyle::H1
    } else {
        TextStyle::Display
    };
    let base = name.base_spec().line_height + 10.0 + TextStyle::Small.base_spec().line_height;
    avatar_d + (header_text_h(rail) - base).max(0.0)
}

fn challenges_h(n: usize, empty_lines: usize) -> f32 {
    let body = if n == 0 {
        EMPTY_CHALLENGES_H.max(empty_lines.max(1) as f32 * TextStyle::Body.spec().line_height)
    } else {
        n as f32 * block_h() + (n as f32 - 1.0) * BLOCK_GAP
    };
    2.0 * space::CARD_PAD + title_h() + BLOCK_GAP + body
}

fn streak_h(lines: usize) -> f32 {
    2.0 * space::CARD_PAD
        + title_h()
        + TITLE_GAP
        + CAL_H
        + TITLE_GAP
        + lines.max(1) as f32 * TextStyle::Small.spec().line_height
}

fn totals_card_h() -> f32 {
    2.0 * space::CARD_PAD + title_h() + BLOCK_GAP + 2.0 * tile_h() + TILE_GAP
}

fn ach_tile_h(g: AchGrid) -> f32 {
    2.0 * ACH_PAD
        + g.name_lines.max(1) as f32 * TextStyle::BodyStrong.spec().line_height
        + 4.0
        + g.desc_lines.max(1) as f32 * TextStyle::Caption.spec().line_height
        + 4.0
        + 6.0
}

/// The Achievements card's header: the title row, and the count under it when stacked.
fn ach_head_h(g: AchGrid) -> f32 {
    if g.head_stacked {
        HEAD_H + TextStyle::Body.spec().line_height
    } else {
        HEAD_H
    }
}

/// The height of the achievements grid for `shown` tiles in `cols` columns.
fn ach_grid_h(shown: usize, cols: usize, g: AchGrid) -> f32 {
    if shown == 0 {
        return EMPTY_BODY_H;
    }
    let rows = shown.div_ceil(cols);
    rows as f32 * ach_tile_h(g) + (rows as f32 - 1.0) * ACH_GAP
}

fn achievements_h(shape: Shape, rail: bool) -> f32 {
    let shown = ach_shown(shape.ach_len, rail, shape.expanded);
    let link = if ach_toggle(shape.ach_len, rail, shape.expanded).is_some() {
        14.0 + HEAD_H
    } else {
        0.0
    };
    2.0 * space::CARD_PAD
        + ach_head_h(shape.ach)
        + 14.0
        + ach_grid_h(shown, ach_cols(rail), shape.ach)
        + link
}

fn runs_h(shape: Shape, rail: bool) -> f32 {
    let n = shape.runs.min(run_cap(rail));
    let body = if n == 0 {
        EMPTY_BODY_H
    } else {
        n as f32 * run_h(shape.run_lines)
    };
    2.0 * space::CARD_PAD + HEAD_H + 4.0 + body
}

/// The page layout for `content`.
pub fn layout(content: Rect, shape: Shape) -> Layout {
    let n = shape.challenges;
    let wd = widths(content.w);
    let (rail, w) = (wd.rail, wd.w);
    let x = content.x + space::PAGE_X;
    let avatar_d = if rail { 84.0 } else { 104.0 };
    let header = Rect::new(x, content.y + space::PAGE_TOP, w, header_h(avatar_d, rail));
    let mut y = header.bottom() + PAGE_GAP;
    let (streak, challenges, totals);
    if rail {
        totals = Rect::new(x, y, w, row_tile_h(shape.totals_stacked));
        y = totals.bottom() + PAGE_GAP;
        let row_h = streak_h(shape.streak_lines).max(challenges_h(n, shape.empty_lines));
        streak = Rect::new(x, y, wd.streak, row_h);
        challenges = Rect::new(streak.right() + PAGE_GAP, y, wd.challenges, row_h);
        y += row_h;
    } else {
        let row_h = streak_h(shape.streak_lines)
            .max(challenges_h(n, shape.empty_lines))
            .max(totals_card_h());
        streak = Rect::new(x, y, wd.streak, row_h);
        challenges = Rect::new(streak.right() + PAGE_GAP, y, wd.challenges, row_h);
        totals = Rect::new(challenges.right() + PAGE_GAP, y, wd.totals, row_h);
        y += row_h;
    }
    let row_h = achievements_h(shape, rail).max(runs_h(shape, rail));
    let bottom = Rect::new(x, y + PAGE_GAP, w, row_h);
    let (left_w, right_w) = if rail { (1.5, 1.0) } else { (1.6, 1.0) };
    let gap = if rail { 20.0 } else { PAGE_GAP };
    let cols = bottom.columns(&[left_w, right_w], gap);
    let (achievements, runs) = (cols[0], cols[1]);
    let height = bottom.bottom() + PAGE_GAP - content.y;
    Layout {
        rail,
        header,
        avatar_d,
        streak,
        challenges,
        totals,
        bottom,
        achievements,
        runs,
        height,
        shape,
    }
}

/// The block of challenge `i` inside the Challenges card.
pub fn block_rect(card: Rect, i: usize) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let y = inner.y + title_h() + BLOCK_GAP + i as f32 * (block_h() + BLOCK_GAP);
    Rect::new(inner.x, y, inner.w, block_h())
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
    ButtonProps {
        label: "Swap",
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

/// Draw the page inside `content` (it scrolls when taller) and say what the player chose.
pub fn draw(view: &ProfileView, content: Rect, state: &mut PageState) -> Outcome {
    let height = layout(content, Shape::of(view, state, content.w)).height;
    let mut out = Outcome::default();
    scroll_area_on(id("scroll"), content, height, theme().bg, |origin| {
        let l = layout(
            Rect::new(origin.x, origin.y, origin.w, content.h),
            Shape::of(view, state, origin.w),
        );
        header(view, &l, &mut out);
        streak_card(view, &l);
        challenges_card(view, l.challenges, &mut out);
        totals(view, &l);
        achievements_card(view, &l, state);
        runs_card(view, &l, &mut out);
    });
    out
}

/// The page when progress could not be loaded.
pub fn draw_unavailable(content: Rect) {
    let x = content.x + space::PAGE_X;
    let y = content.y + space::PAGE_TOP;
    draw_styled("Profile", x, y, TextStyle::H1, c(theme().text));
    draw_styled(
        "Progress could not be loaded.",
        x,
        y + 56.0,
        TextStyle::Body,
        c(theme().text_muted),
    );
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

fn card_title(inner: Rect, title: &str) {
    draw_styled(title, inner.x, inner.y, TextStyle::H2, c(theme().text));
}

// ---------------------------------------------------------------- header

fn header(view: &ProfileView, l: &Layout, out: &mut Outcome) {
    let p = theme();
    let h = l.header;
    avatar(
        h.x + l.avatar_d / 2.0 + 6.0,
        h.y + h.h / 2.0,
        l.avatar_d,
        &view.initials,
        0,
        Some(ChipTone::Accent),
    );
    let left = h.x + l.avatar_d + 28.0 + 6.0;

    // The pills, right-aligned and centred on the avatar.
    let mut right = h.right();
    let pill_y = h.y + (h.h - ICON_PILL_H) / 2.0;
    if let Some(label) = &view.following_pill {
        let x = right - icon_pill_width(label, false);
        let (rect, res) = icon_pill(
            Some(id("following")),
            (x, pill_y),
            label,
            None,
            c(p.surface_raised),
            c(p.text_muted),
        );
        out.community |= res.clicked;
        right = rect.x - 12.0;
    }
    if let Some(label) = &view.streak_pill {
        let x = right - icon_pill_width(label, true);
        let (rect, _) = icon_pill(
            None,
            (x, pill_y),
            label,
            Some((Icon::Flame, tone_color(ChipTone::Accent))),
            tone_fill(ChipTone::Neutral),
            c(p.text),
        );
        right = rect.x - 12.0;
    }

    // Name and level, then the XP bar.
    let name_style = if l.rail {
        TextStyle::H1
    } else {
        TextStyle::Display
    };
    let name_h = name_style.spec().line_height;
    let xp_h = TextStyle::Small.spec().line_height;
    let total = header_text_h(l.rail);
    let mut y = h.y + ((h.h - total) / 2.0).max(0.0);
    let avail = (right - 28.0 - left).max(0.0);
    let chip_w = text_width(&format!("Level {}", view.level), TextStyle::Caption) + 28.0;
    let name = ellipsize(
        &view.name,
        name_style,
        (avail - chip_w - 18.0).max(avail / 2.0),
    );
    draw_styled(&name, left, y, name_style, c(p.text));
    let nw = text_width(&name, name_style);
    let chip_x = (left + nw + 18.0).min((left + avail - chip_w).max(left));
    chip(
        (chip_x, y + name_h - 36.0 - 4.0),
        &format!("Level {}", view.level),
        ChipTone::Accent,
        false,
    );
    y += name_h + 10.0;

    let bar_max = 760.0f32.min(avail);
    // The bar keeps at least 96 px; "in total" goes first when the text is too wide.
    let xp_max = (bar_max - 16.0 - 96.0).max(bar_max * 0.5);
    let text = drop_parts(&view.xp_text, |t| text_width(t, TextStyle::Small) <= xp_max);
    let text = ellipsize(&text, TextStyle::Small, xp_max);
    let tw = text_width(&text, TextStyle::Small);
    let bar_w = (bar_max - tw - 16.0).max(40.0);
    progress_bar(
        Rect::new(left, y + (xp_h - 6.0) / 2.0, bar_w, 6.0),
        view.xp_fraction,
        ChipTone::Accent,
        None,
        None,
    );
    draw_styled(
        &text,
        left + bar_w + 16.0,
        y,
        TextStyle::Small,
        c(p.text_muted),
    );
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

fn streak_card(view: &ProfileView, l: &Layout) {
    let card = l.streak;
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    card_title(inner, "Streak");
    let note = "last 12 weeks";
    let nw = text_width(note, TextStyle::Small);
    draw_styled(
        note,
        inner.right() - nw,
        inner.y + 4.0,
        TextStyle::Small,
        c(p.text_muted),
    );

    let top = inner.y + title_h() + TITLE_GAP;
    let grid_x = inner.x + LABEL_W + LABEL_GAP;
    for (row, label) in ROW_LABELS {
        draw_styled(
            label,
            inner.x,
            top + row as f32 * (CELL + CELL_GAP) + 1.0,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    for &(col, row, tone) in &view.cells {
        let (x, y) = (
            grid_x + col as f32 * (CELL + CELL_GAP),
            top + row as f32 * (CELL + CELL_GAP),
        );
        draw_rounded_rectangle(x, y, CELL, CELL, 5.0, cell_color(tone));
        if tone == CellTone::Today {
            draw_rounded_rectangle_lines(
                x - 2.0,
                y - 2.0,
                CELL + 4.0,
                CELL + 4.0,
                7.0,
                2.0,
                c(p.text),
            );
        }
    }
    let y = top + CAL_H + TITLE_GAP;
    let lh = TextStyle::Small.spec().line_height;
    for (k, line) in wrap_parts(
        &view.streak_line,
        TextStyle::Small,
        inner.w,
        l.shape.streak_lines.max(1),
    )
    .iter()
    .enumerate()
    {
        draw_styled(
            line,
            inner.x,
            y + k as f32 * lh,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

// ---------------------------------------------------------------- challenges

fn challenges_card(view: &ProfileView, card: Rect, out: &mut Outcome) {
    let p = theme();
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    card_title(inner, "Challenges");
    if view.challenges.is_empty() {
        let y = inner.y + title_h() + BLOCK_GAP;
        let lh = TextStyle::Body.spec().line_height;
        for (k, line) in wrap_lines(NO_CHALLENGES, TextStyle::Body, inner.w, None)
            .iter()
            .enumerate()
        {
            draw_styled(
                line,
                inner.x,
                y + k as f32 * lh,
                TextStyle::Body,
                c(p.text_muted),
            );
        }
        return;
    }
    for (i, ch) in view.challenges.iter().enumerate() {
        challenge_block(ch, block_rect(card, i), i, out);
    }
}

fn challenge_block(ch: &ChallengeView, block: Rect, i: usize, out: &mut Outcome) {
    let p = theme();
    draw_rounded_rectangle(
        block.x,
        block.y,
        block.w,
        block.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    let inner = block.inset(BLOCK_PAD);
    let mut y = inner.y;
    let row_cy = y + OVERLINE_H / 2.0;
    draw_styled(
        ch.overline,
        inner.x,
        row_cy - 10.0,
        TextStyle::Overline,
        c(p.text_muted),
    );
    if ch.done {
        let label = "Done";
        let w = text_width(label, TextStyle::Caption);
        draw_styled(
            label,
            inner.right() - w,
            row_cy - 10.0,
            TextStyle::Caption,
            c(p.success),
        );
        draw_icon(
            Icon::Check,
            inner.right() - w - 8.0 - 10.0,
            row_cy,
            20.0,
            c(p.success),
        );
    } else if ch.swap.is_some() {
        let rect = swap_rect(block);
        if button(id("swap").with(i), rect, &swap_props()).clicked {
            out.swap = ch.swap;
        }
    }
    y += OVERLINE_H + 8.0;
    draw_styled_ellipsized(
        &ch.title,
        inner.x,
        y,
        inner.w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    y += TextStyle::BodyStrong.spec().line_height + 8.0;
    let tone = if ch.done {
        ChipTone::Success
    } else {
        ChipTone::Accent
    };
    progress_bar(
        Rect::new(inner.x, y, inner.w, 6.0),
        ch.fraction,
        tone,
        None,
        None,
    );
    y += 6.0 + 8.0;
    draw_styled(
        &ch.progress,
        inner.x,
        y,
        TextStyle::Caption,
        c(p.text_muted),
    );
    let rw = text_width(&ch.reward, TextStyle::Caption);
    draw_styled(
        &ch.reward,
        inner.right() - rw,
        y,
        TextStyle::Caption,
        tone_color(if ch.done {
            ChipTone::Success
        } else {
            ChipTone::Neutral
        }),
    );
}

// ---------------------------------------------------------------- totals

fn totals(view: &ProfileView, l: &Layout) {
    let p = theme();
    if l.rail {
        let cols = l.totals.columns(&[1.0; 4], space::S16);
        for (col, (value, label)) in cols.iter().zip(&view.totals) {
            card_chrome(*col);
            let inner = col.inset_xy(space::S20, 0.0);
            if l.shape.totals_stacked {
                let (vh, lh) = (
                    TextStyle::H2.spec().line_height,
                    TextStyle::Small.spec().line_height,
                );
                let top = col.y + (col.h - vh - lh) / 2.0;
                draw_styled_ellipsized(value, inner.x, top, inner.w, TextStyle::H2, c(p.text));
                draw_styled_ellipsized(
                    label,
                    inner.x,
                    top + vh,
                    inner.w,
                    TextStyle::Small,
                    c(p.text_muted),
                );
                continue;
            }
            let vw = text_width(value, TextStyle::H2);
            let cy = col.y + (col.h - TextStyle::H2.spec().line_height) / 2.0;
            draw_styled(value, inner.x, cy, TextStyle::H2, c(p.text));
            draw_styled_ellipsized(
                label,
                inner.x + vw + 10.0,
                cy + 4.0,
                (inner.w - vw - 10.0).max(0.0),
                TextStyle::Small,
                c(p.text_muted),
            );
        }
        return;
    }
    card_chrome(l.totals);
    let inner = l.totals.inset(space::CARD_PAD);
    card_title(inner, "Totals");
    let grid = Rect::new(
        inner.x,
        inner.y + title_h() + BLOCK_GAP,
        inner.w,
        2.0 * tile_h() + TILE_GAP,
    );
    let rows = [
        Rect::new(grid.x, grid.y, grid.w, tile_h()),
        Rect::new(grid.x, grid.y + tile_h() + TILE_GAP, grid.w, tile_h()),
    ];
    for (r, row) in rows.iter().enumerate() {
        for (k, tile) in row.columns(&[1.0, 1.0], TILE_GAP).into_iter().enumerate() {
            let (value, label) = &view.totals[r * 2 + k];
            draw_rounded_rectangle(
                tile.x,
                tile.y,
                tile.w,
                tile.h,
                radius::CONTROL,
                c(p.surface_raised),
            );
            let t = tile.inset_xy(18.0, 16.0);
            draw_styled_ellipsized(value, t.x, t.y, t.w, TextStyle::H2, c(p.text));
            draw_styled_ellipsized(
                label,
                t.x,
                t.y + TextStyle::H2.spec().line_height,
                t.w,
                TextStyle::Small,
                c(p.text_muted),
            );
        }
    }
}

// ---------------------------------------------------------------- achievements

/// The segmented control's rect in the Achievements card.
pub fn filter_rect(card: Rect) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let w = segmented_fit_width(&AchFilter::LABELS, false);
    Rect::new(inner.right() - w, inner.y, w, HEAD_H)
}

/// The "Show all" link's rect, at the card's bottom-left.
pub fn toggle_rect(card: Rect, label: &str) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let w = button_width(&link_props(label));
    Rect::new(inner.x, inner.bottom() - HEAD_H, w, HEAD_H)
}

/// Tile `i` of the grid.
pub fn tile_rect(card: Rect, i: usize, cols: usize, g: AchGrid) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let top = inner.y + ach_head_h(g) + 14.0;
    let w = (inner.w - (cols as f32 - 1.0) * ACH_GAP) / cols as f32;
    let (r, k) = (i / cols, i % cols);
    Rect::new(
        inner.x + k as f32 * (w + ACH_GAP),
        top + r as f32 * (ach_tile_h(g) + ACH_GAP),
        w,
        ach_tile_h(g),
    )
}

fn link_props(label: &str) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind: ButtonKind::Link,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

fn achievements_card(view: &ProfileView, l: &Layout, state: &mut PageState) {
    let p = theme();
    let card = l.achievements;
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    let title_y = inner.y + (HEAD_H - TextStyle::H2.spec().line_height) / 2.0;
    let tw = draw_styled("Achievements", inner.x, title_y, TextStyle::H2, c(p.text));
    let seg = filter_rect(card);
    let count_text = ach_count_text(&view.achievements);
    let count_h = TextStyle::Body.spec().line_height;
    if l.shape.ach.head_stacked {
        draw_styled_ellipsized(
            &count_text,
            inner.x,
            inner.y + HEAD_H,
            inner.w,
            TextStyle::Body,
            c(p.text_muted),
        );
    } else {
        let count = ellipsize(
            &count_text,
            TextStyle::Body,
            (seg.x - inner.x - tw - 24.0).max(0.0),
        );
        draw_styled(
            &count,
            inner.x + tw + 12.0,
            inner.y + (HEAD_H - count_h) / 2.0,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    segmented_fit(
        id("filter"),
        seg,
        &AchFilter::LABELS,
        &mut state.filter,
        false,
        true,
    );

    let list = ordered_achievements(&view.achievements, state.filter());
    let cols = ach_cols(l.rail);
    let shown = ach_shown(list.len(), l.rail, state.expanded);
    if list.is_empty() {
        let text = if view.achievements.is_empty() {
            "Achievements appear here as you play."
        } else {
            "Nothing here yet."
        };
        draw_styled_ellipsized(
            text,
            inner.x,
            inner.y + ach_head_h(l.shape.ach) + 14.0,
            inner.w,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    for (i, a) in list.iter().take(shown).enumerate() {
        ach_tile(&AchTile::of(a), tile_rect(card, i, cols, l.shape.ach));
    }
    if let Some(label) = ach_toggle(list.len(), l.rail, state.expanded)
        && button(id("expand"), toggle_rect(card, &label), &link_props(&label)).clicked
    {
        state.expanded = !state.expanded;
    }
}

fn ach_tile(t: &AchTile, r: Rect) {
    let p = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, c(p.surface_raised));
    let inner = r.inset(ACH_PAD);
    let g = Rect::new(inner.x, r.y + (r.h - ACH_GLYPH) / 2.0, ACH_GLYPH, ACH_GLYPH);
    let (fill, fg) = if t.unlocked {
        (c(p.accent_soft), c(p.accent_text))
    } else {
        (c(p.bg), c(p.text_muted))
    };
    draw_rounded_rectangle(g.x, g.y, g.w, g.h, radius::CONTROL, fill);
    let gw = text_width(&t.glyph, TextStyle::H2);
    draw_styled(
        &t.glyph,
        g.x + (g.w - gw) / 2.0,
        g.y + (g.h - TextStyle::H2.spec().line_height) / 2.0,
        TextStyle::H2,
        fg,
    );

    let tx = g.right() + 14.0;
    let tw = (inner.right() - tx).max(0.0);
    let (name_h, cap_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let name = wrap_lines(&t.name, TextStyle::BodyStrong, tw, Some(2));
    let desc = tile_desc_lines(&t.description, tw, 4);
    let desc_h = desc.len() as f32 * cap_h;
    let stack = name.len() as f32 * name_h
        + 4.0
        + desc_h
        + if t.fraction.is_some() { 4.0 + 6.0 } else { 0.0 };
    let mut y = r.y + (r.h - stack) / 2.0;
    for line in &name {
        draw_styled(line, tx, y, TextStyle::BodyStrong, c(p.text));
        y += name_h;
    }
    y += 4.0;
    for line in &desc {
        draw_styled(line, tx, y, TextStyle::Caption, c(p.text_muted));
        y += cap_h;
    }
    if let Some(f) = t.fraction {
        progress_bar(
            Rect::new(tx, y + 4.0, tw, 6.0),
            f,
            ChipTone::Accent,
            None,
            None,
        );
    }
}

// ---------------------------------------------------------------- recent runs

/// Row `i` of Recent runs.
pub fn run_rect(card: Rect, i: usize, lines: usize) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    Rect::new(
        inner.x,
        inner.y + HEAD_H + 4.0 + i as f32 * run_h(lines),
        inner.w,
        run_h(lines),
    )
}

/// The "Library" link's rect, right-aligned on the header row.
pub fn library_rect(card: Rect) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let w = button_width(&link_props(LIBRARY_LABEL));
    Rect::new(inner.right() - w, inner.y, w, HEAD_H)
}

const LIBRARY_LABEL: &str = "Library \u{2192}";

fn runs_card(view: &ProfileView, l: &Layout, out: &mut Outcome) {
    let p = theme();
    let card = l.runs;
    card_chrome(card);
    let inner = card.inset(space::CARD_PAD);
    draw_styled(
        "Recent runs",
        inner.x,
        inner.y + (HEAD_H - TextStyle::H2.spec().line_height) / 2.0,
        TextStyle::H2,
        c(p.text),
    );
    if button(
        id("library"),
        library_rect(card),
        &link_props(LIBRARY_LABEL),
    )
    .clicked
    {
        out.library = true;
    }
    if view.runs.is_empty() {
        draw_styled_ellipsized(
            NO_RUNS,
            inner.x,
            inner.y + HEAD_H + 4.0,
            inner.w,
            TextStyle::Body,
            c(p.text_muted),
        );
        return;
    }
    let n = view.runs.len().min(run_cap(l.rail));
    for (i, run) in view.runs.iter().take(n).enumerate() {
        let r = run_rect(card, i, l.shape.run_lines);
        let res = interact(id("run").with(i), r, true, true);
        if res.visual.hover > 0.0 {
            draw_rounded_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                radius::CONTROL,
                with_alpha(c(p.surface_hover), res.visual.hover),
            );
        }
        if i + 1 < n {
            draw_rectangle(r.x + 6.0, r.bottom() - 1.0, r.w - 12.0, 1.0, c(p.border));
        }
        let stars_w = 5.0 * RUN_STARS + 4.0 * space::S4;
        let acc_x = r.right() - 6.0 - RUN_ACC_W;
        let stars_x = acc_x - 14.0 - stars_w;
        let text_x = r.x + 6.0;
        let text_w = (stars_x - 14.0 - text_x).max(0.0);
        let (th, mh) = (
            TextStyle::BodyStrong.spec().line_height,
            TextStyle::Caption.spec().line_height,
        );
        let meta = wrap_parts(
            &run.meta,
            TextStyle::Caption,
            text_w,
            l.shape.run_lines.max(1),
        );
        let top = r.y + (r.h - th - meta.len() as f32 * mh) / 2.0;
        draw_styled_ellipsized(
            &run.title,
            text_x,
            top,
            text_w,
            TextStyle::BodyStrong,
            c(p.text),
        );
        for (k, line) in meta.iter().enumerate() {
            draw_styled(
                line,
                text_x,
                top + th + k as f32 * mh,
                TextStyle::Caption,
                c(p.text_muted),
            );
        }
        star_rating(
            stars_x,
            r.y + (r.h - RUN_STARS) / 2.0,
            RUN_STARS,
            run.stars,
            5,
        );
        let aw = text_width(&run.accuracy, TextStyle::BodyStrong);
        draw_styled(
            &run.accuracy,
            acc_x + RUN_ACC_W - aw,
            r.y + (r.h - th) / 2.0,
            TextStyle::BodyStrong,
            c(p.text),
        );
        if res.visual.focused {
            paint_focus_ring(r, radius::CONTROL, c(p.surface));
        }
        if res.clicked {
            out.open_run = Some(i);
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::gfx::KeyCode;
    use crate::scene::profile::data::tests::{empty_snapshot, snapshot};
    use crate::song_library::models::RecentRun;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, keys, press, release};

    /// The content area at a window width: 1920 and 1440 leave a sidebar and a rail.
    fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    const NOW: i64 = 1_000_000;

    fn runs() -> Vec<RecentRun> {
        let run = |title: &str,
                   ago: i64,
                   mode: &str,
                   speed: Option<u32>,
                   hands: &str,
                   accuracy: f32,
                   stars: u8| RecentRun {
            title: title.to_string(),
            path: format!("/music/{title}.mid").into(),
            started_at: NOW - ago,
            mode: Some(mode.to_string()),
            hands: Some(hands.to_string()),
            speed_pct: speed,
            accuracy,
            stars,
        };
        let d = 86_400;
        vec![
            run("Fur Elise", 120, "play", None, "both", 0.92, 4),
            run(
                "Gymnopedie No. 1",
                d + 3600,
                "practice",
                Some(80),
                "both",
                0.81,
                3,
            ),
            run("Canon in D", d + 7200, "learn", None, "right", 0.89, 4),
            run("Clair de Lune", 2 * d + 600, "play", None, "both", 0.64, 2),
            run(
                "Prelude in C Major",
                3 * d + 600,
                "play",
                None,
                "both",
                0.97,
                5,
            ),
            run(
                "The Entertainer",
                5 * d + 600,
                "practice",
                Some(70),
                "both",
                0.78,
                3,
            ),
            run("Ode to Joy", 6 * d + 600, "play", None, "both", 0.7, 3),
        ]
    }

    fn full() -> ProfileView {
        ProfileView::build(&snapshot(), Some("MeloMouse"), Some(6), 2, &runs(), NOW)
    }

    fn empty() -> ProfileView {
        ProfileView::build(&empty_snapshot(), None, None, 0, &[], NOW)
    }

    /// The progress of a locked achievement moves to the next line whole, at any text size.
    #[test]
    fn a_tile_progress_never_splits() {
        use neothesia_core::design::studio::with_text_scale;
        let desc = "Complete 10 reviews \u{b7} 0 / 10";
        for pct in [100, 130] {
            with_text_scale(pct, || {
                let before = text_width("Complete 10 reviews \u{b7} 0", TextStyle::Caption);
                // Room for everything up to "0" but not for " / 10".
                let w = before + 2.0;
                assert!(text_width(desc, TextStyle::Caption) > w);
                assert_eq!(
                    tile_desc_lines(desc, w, 4),
                    vec!["Complete 10 reviews".to_string(), "0 / 10".to_string()]
                );
                let all = text_width(desc, TextStyle::Caption) + 1.0;
                assert_eq!(tile_desc_lines(desc, all, 4), vec![desc.to_string()]);
                // Plain text wraps as before.
                assert_eq!(
                    tile_desc_lines("Play a song", 1000.0, 4),
                    vec!["Play a song".to_string()]
                );
                // A very narrow tile keeps the progress whole on the last line.
                let narrow =
                    tile_desc_lines("Complete 10 song reviews in a row \u{b7} 3 / 10", 90.0, 4);
                assert_eq!(narrow.last().map(String::as_str), Some("3 / 10"));
                assert!(narrow.len() <= 4);
            });
        }
    }

    fn shape(challenges: usize) -> Shape {
        Shape {
            challenges,
            ach_len: 31,
            expanded: false,
            runs: 6,
            ..Shape::default()
        }
    }

    /// At every text size each card's, block's, tile's and row's text stays inside it.
    #[test]
    fn profile_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for (name, view, expanded) in [
                    ("full", full(), false),
                    ("full, all achievements", full(), true),
                    ("empty", empty(), false),
                ] {
                    let c = content(w);
                    let mut state = PageState {
                        expanded,
                        ..PageState::default()
                    };
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        // The page scrolls when taller than the window, losing a gutter's width.
                        let height = layout(c, Shape::of(&view, &state, c.w)).height;
                        let page = if height > c.h {
                            Rect::new(c.x, c.y, c.w - crate::ui::kit::containers::BAR_GUTTER, c.h)
                        } else {
                            c
                        };
                        let l = layout(page, Shape::of(&view, &state, page.w));
                        boxes = vec![
                            ("streak", l.streak),
                            ("challenges", l.challenges),
                            ("totals", l.totals),
                            ("achievements", l.achievements),
                            ("runs", l.runs),
                        ];
                        for i in 0..view.challenges.len() {
                            boxes.push(("challenge", block_rect(l.challenges, i)));
                        }
                        for i in 0..ach_shown(view.achievements.len(), l.rail, state.expanded) {
                            boxes.push((
                                "achievement",
                                tile_rect(l.achievements, i, ach_cols(l.rail), l.shape.ach),
                            ));
                        }
                        for i in 0..view.runs.len().min(run_cap(l.rail)) {
                            boxes.push(("run", run_rect(l.runs, i, l.shape.run_lines)));
                        }
                        draw(&view, c, &mut state);
                    });
                    // The nickname and the song titles are the player's and the files'.
                    let mut allowed: Vec<&str> =
                        view.runs.iter().map(|r| r.title.as_str()).collect();
                    allowed.push(&view.name);
                    let cut = texts_cut(&texts, &allowed);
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
        assert_no_problems("Profile", problems);
    }

    /// Run frames against one persistent page state.
    fn run_with(
        view: &ProfileView,
        input: FrameInput,
        window: f32,
        state: &mut PageState,
    ) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(view, content(window), state));
        out
    }

    fn run(view: &ProfileView, input: FrameInput, window: f32) -> Outcome {
        run_with(view, input, window, &mut PageState::default())
    }

    fn click_with(view: &ProfileView, r: Rect, window: f32, state: &mut PageState) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run_with(view, press(x, y), window, state);
        run_with(view, release(x, y), window, state)
    }

    /// The page's rects as `draw` lays them out inside the scroll area (nothing scrolled).
    fn layout_for(view: &ProfileView, window: f32, state: &PageState) -> Layout {
        layout(content(window), Shape::of(view, state, content(window).w))
    }

    #[test]
    fn the_wide_layout_is_three_columns_with_an_auto_streak() {
        let c = content(1920.0);
        let l = layout(c, shape(2));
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
        assert!(l.bottom.h > 0.0);
        // 1.6 fr and 1 fr, a page gap apart.
        assert!((l.achievements.w / l.runs.w - 1.6).abs() < 0.01);
        assert!((l.runs.x - l.achievements.right() - 24.0).abs() < 0.01);
        assert!((l.achievements.h - l.runs.h).abs() < 0.01);
        assert!(l.bottom.y >= l.streak.bottom() + 24.0 - 0.01);
        assert!((l.height - (l.bottom.bottom() + 24.0 - c.y)).abs() < 0.01);
    }

    #[test]
    fn the_rail_layout_puts_the_totals_row_first() {
        let c = content(1440.0);
        let l = layout(c, shape(2));
        assert!(l.rail);
        assert_eq!(l.avatar_d, 84.0);
        assert!(l.totals.bottom() < l.streak.y);
        assert_eq!(l.totals.h, ROW_TILE_H);
        assert_eq!(l.streak.y, l.challenges.y);
        assert!(l.streak.right() < l.challenges.x);
        assert!(l.challenges.right() <= c.right() + 0.01);
        assert!((l.achievements.w / l.runs.w - 1.5).abs() < 0.01);
    }

    #[test]
    fn the_swap_link_has_a_44px_hit_area_inside_its_block() {
        for w in [1920.0, 1440.0] {
            let l = layout(content(w), shape(2));
            let block = block_rect(l.challenges, 0);
            let r = swap_rect(block);
            assert!(r.h >= size::HIT_MIN);
            assert!(r.x >= block.x && r.right() <= block.right() + 0.01);
            assert!(r.y >= block.y && r.bottom() <= block.bottom());
        }
    }

    #[test]
    fn swap_reports_the_daily_index() {
        let l = layout(content(1920.0), shape(2));
        let r = swap_rect(block_rect(l.challenges, 0));
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run(&full(), press(x, y), 1920.0);
        let out = run(&full(), release(x, y), 1920.0);
        assert_eq!(
            out,
            Outcome {
                swap: Some(0),
                ..Outcome::default()
            }
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn the_following_pill_opens_community() {
        let l = layout(content(1920.0), shape(2));
        let w = icon_pill_width("Following 6 \u{2192}", false);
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

    #[test]
    fn the_filter_and_show_all_change_the_page_state() {
        let v = full();
        let mut state = PageState::default();
        let l = layout_for(&v, 1920.0, &state);
        let before = l.height;
        let label = ach_toggle(31, false, false).unwrap();
        let out = click_with(&v, toggle_rect(l.achievements, &label), 1920.0, &mut state);
        assert_eq!(out, Outcome::default());
        assert!(state.expanded);
        let l = layout_for(&v, 1920.0, &state);
        assert!(l.height > before + 300.0, "{} vs {before}", l.height);
        // The expanded card's "Show fewer" link sits below the fold; the page scrolls to it.
        assert!(toggle_rect(l.achievements, "Show fewer").bottom() > content(1920.0).bottom());
        state.expanded = false;
        // Locked, then Unlocked.
        let l = layout_for(&v, 1920.0, &state);
        let seg = filter_rect(l.achievements);
        click_with(
            &v,
            Rect::new(seg.right() - 20.0, seg.y, 20.0, seg.h),
            1920.0,
            &mut state,
        );
        assert_eq!(state.filter(), AchFilter::Locked);
        assert_eq!(Shape::of(&v, &state, content(1920.0).w).ach_len, 17);
        crate::ui::kit::reset();
    }

    #[test]
    fn a_short_filtered_list_has_no_show_all_and_a_shorter_card() {
        let v = full();
        let all = layout_for(&v, 1920.0, &PageState::default());
        let few = layout(
            content(1920.0),
            Shape {
                ach_len: 3,
                ..Shape::of(&v, &PageState::default(), content(1920.0).w)
            },
        );
        assert!(few.bottom.h < all.bottom.h);
        assert!(ach_toggle(3, false, false).is_none());
    }

    #[test]
    fn a_run_row_reports_its_index() {
        let v = full();
        let l = layout_for(&v, 1920.0, &PageState::default());
        let r = run_rect(l.runs, 2, l.shape.run_lines);
        assert!(r.h >= size::HIT_MIN);
        let out = click_with(&v, r, 1920.0, &mut PageState::default());
        assert_eq!(out.open_run, Some(2));
        // Only six rows at 1920: the seventh run has no row.
        assert_eq!(
            l.runs.h,
            runs_h(l.shape, false).max(achievements_h(l.shape, false))
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn the_rail_layout_shows_four_runs() {
        let v = full();
        let s = Shape::of(&v, &PageState::default(), content(1440.0).w);
        assert_eq!(runs_h(s, true), runs_h(Shape { runs: 4, ..s }, true));
        assert!(runs_h(Shape { runs: 3, ..s }, true) < runs_h(s, true));
        assert_eq!(runs_h(s, false), runs_h(Shape { runs: 6, ..s }, false));
        let l = layout_for(&v, 1440.0, &PageState::default());
        let r = run_rect(l.runs, 3, l.shape.run_lines);
        let out = click_with(&v, r, 1440.0, &mut PageState::default());
        assert_eq!(out.open_run, Some(3));
        crate::ui::kit::reset();
    }

    #[test]
    fn the_library_link_and_empty_runs() {
        let v = empty();
        let l = layout_for(&v, 1920.0, &PageState::default());
        let r = library_rect(l.runs);
        assert!(r.h >= size::HIT_MIN);
        let out = click_with(&v, r, 1920.0, &mut PageState::default());
        assert!(out.library, "{out:?}");
        // No row to press where the first one would be.
        let out = click_with(
            &v,
            run_rect(l.runs, 0, l.shape.run_lines),
            1920.0,
            &mut PageState::default(),
        );
        assert_eq!(out.open_run, None);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_bottom_cards_stay_inside_the_page_and_their_links_are_44px() {
        for w in [1920.0, 1440.0] {
            let v = full();
            let c = content(w);
            let l = layout_for(&v, w, &PageState::default());
            for r in [l.achievements, l.runs] {
                assert!(r.x >= c.x && r.right() <= c.right() + 0.01, "{r:?}");
            }
            assert!(toggle_rect(l.achievements, "Show all 31 \u{2192}").h >= size::HIT_MIN);
            assert!(filter_rect(l.achievements).h >= size::HIT_MIN);
            let last = tile_rect(
                l.achievements,
                ach_shown(31, l.rail, false) - 1,
                ach_cols(l.rail),
                l.shape.ach,
            );
            assert!(last.bottom() <= l.achievements.bottom());
        }
    }

    fn draw_headless(view: &ProfileView, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(view, content(window), &mut PageState::default());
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

    fn render_png(
        view: &ProfileView,
        kind: ThemeKind,
        window: f32,
        state: PageState,
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = crate::ui::shell::shell_layout(window);
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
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
                    crate::ui::shell::sidebar(
                        &shell,
                        crate::ui::shell::SidebarItem::Profile,
                        &device,
                        &Default::default(),
                    );
                    let mut st = state;
                    draw(view, shell.content, &mut st);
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
        let state = PageState::default();
        for (kind, name) in [
            (ThemeKind::Dark, "profile-dark.png"),
            (ThemeKind::Light, "profile-light.png"),
            (ThemeKind::HighContrast, "profile-high_contrast.png"),
        ] {
            render_png(&full(), kind, 1920.0, state)
                .save(out.join(name))
                .unwrap();
        }
        render_png(&full(), ThemeKind::Light, 1440.0, state)
            .save(out.join("profile-rail-light.png"))
            .unwrap();
        render_png(&empty(), ThemeKind::Dark, 1920.0, state)
            .save(out.join("profile-new-user-dark.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let state = PageState::default();
        vec![
            (
                "profile-130-dark.png",
                render_png(&full(), ThemeKind::Dark, 1920.0, state),
            ),
            (
                "profile-130-rail-dark.png",
                render_png(&full(), ThemeKind::Dark, 1440.0, state),
            ),
        ]
    }
}
