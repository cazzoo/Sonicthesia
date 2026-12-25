//! The course page's layout and painting: the lesson path and the lesson panel. Pure of
//! `Context`: it reads a [`CoursePage`] and a [`UiState`] and says what the player chose, so
//! tests can drive it headless.
//!
//! Wide, the path scrolls on the left and the selected lesson's panel is fixed on the right.
//! Below the rail width the panel is drawn inline, under the selected node.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{
    Best, CoursePage, NodeState, NodeView, PanelModel, UiState, UnitState, UnitView,
};
use crate::gfx::{
    KeyCode, draw_circle, draw_circle_lines, draw_line, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_rounded_rectangle_lines, draw_styled,
    draw_styled_ellipsized, text_width, wrap_lines,
};
use crate::scene::learn::view::card_chrome;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, with_alpha,
};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::{
    CHIP_H, ChipTone, chip, chip_width, star_rating, tone_color, tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{Response, interact, paint_focus_ring};
use crate::ui::kit::progress::progress_bar;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const HEADER_H_MIN: f32 = 68.0;
const BACK: f32 = 48.0;
const BACK_GAP: f32 = 20.0;
const PROGRESS_W: f32 = 360.0;
const PROGRESS_W_RAIL: f32 = 300.0;
const PROGRESS_H: f32 = 40.0;
const SHARE_GAP: f32 = 24.0;
const RAIL_PAD_X: f32 = 48.0;
const RAIL_PAD_TOP: f32 = 40.0;
const GRID_GAP: f32 = 28.0;
const PAGE_BOTTOM: f32 = 44.0;
const PANEL_W: f32 = 600.0;
const PANEL_PAD_L: f32 = 36.0;
const PANEL_PAD_R: f32 = 56.0;
const PANEL_PAD_Y: f32 = 34.0;
const PANEL_GAP: f32 = 18.0;
const PATH_GAP: f32 = 14.0;
const UNIT_ROW_H: f32 = 64.0;
const UNIT_ROW_PAD: f32 = 22.0;
const UNIT_CIRCLE: f32 = 32.0;
const UNIT_LABEL_W: f32 = 64.0;
const CARD_PAD_X: f32 = 30.0;
const CARD_PAD_Y: f32 = 26.0;
const CARD_HEAD_H_MIN: f32 = 56.0;
const HEAD_GAP: f32 = 14.0;
const ROW_PAD_X: f32 = 16.0;
const ROW_PAD_X_CURRENT: f32 = 20.0;
const ROW_RADIUS: f32 = 14.0;
const CONNECTOR: f32 = 3.0;
const RING: f32 = 6.0;
const STARS: f32 = 20.0;
const INLINE_PAD: f32 = 20.0;
const INLINE_GAP: f32 = 8.0;
const CHIP_GAP: f32 = 10.0;
const HOW_PAD_X: f32 = 22.0;
const HOW_PAD_Y: f32 = 20.0;
const HOW_RADIUS: f32 = 14.0;
const STRIP_H: f32 = 8.0;
const STRIP_GAP: f32 = 6.0;
const BEST_H: f32 = 28.0;
const WARN_PAD: f32 = 16.0;
const WARN_ICON: f32 = 24.0;
const ACTIONS_GAP: f32 = 12.0;
const FINISH_PAD: f32 = 30.0;
const FINISH_TILE: f32 = 72.0;
const FINISH_GAP: f32 = 22.0;
const STAT_W: f32 = 260.0;
const STAT_H: f32 = 84.0;
const STAT_GAP: f32 = 12.0;
const EMPTY_H: f32 = 160.0;
const EMPTY_TEXT: &str = "This course has no lessons yet.";
const SKIP_CAPTION: &str =
    "Skipping opens the next lesson. You can come back to this one any time.";
const WARN_TITLE: &str = "Chords need a keyboard";
const WARN_BODY: &str = "The microphone hears one note at a time, so chord steps may not count. Skip this lesson or play anyway.";
const FINISH_NOTE: &str =
    "Lessons come back for review on their own. You can replay any lesson from the path.";

fn id(name: &str) -> WidgetId {
    WidgetId::new("course").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub back: bool,
    /// Start (or play again, or play anyway) the selected lesson.
    pub start: bool,
    /// Skip the selected lesson.
    pub skip: bool,
    pub share: bool,
    pub community: bool,
    /// "Polish weakest lesson": select it, don't start it.
    pub polish: bool,
    /// A node was picked, by lesson id.
    pub select: Option<String>,
    /// A done unit's row or header was clicked, by index.
    pub toggle_unit: Option<usize>,
}

impl Outcome {
    /// Keep what either frame chose.
    pub fn absorb(&mut self, other: Outcome) {
        self.back |= other.back;
        self.start |= other.start;
        self.skip |= other.skip;
        self.share |= other.share;
        self.community |= other.community;
        self.polish |= other.polish;
        self.select = other.select.or(self.select.take());
        self.toggle_unit = other.toggle_unit.or(self.toggle_unit.take());
    }
}

// ---------------------------------------------------------------- copy

/// The "Unit n · Lesson i" line over the panel's title.
pub fn panel_label(m: &PanelModel) -> String {
    format!("Unit {} \u{b7} Lesson {}", m.unit_number, m.lesson_number)
}

/// "3 of 5 · 1 skipped" over a unit's card.
pub fn unit_count(u: &UnitView) -> String {
    if u.skipped > 0 {
        format!("{} of {} \u{b7} {} skipped", u.done, u.total, u.skipped)
    } else {
        format!("{} of {}", u.done, u.total)
    }
}

/// The caption under a node's title.
pub fn node_meta(n: &NodeView) -> String {
    let hand = n.meta.split(" \u{b7} ").next().unwrap_or_default();
    match n.state {
        NodeState::Done { best_pct, .. } => format!("{hand} \u{b7} best {best_pct}%"),
        NodeState::Skipped => "Skipped".to_string(),
        NodeState::Current | NodeState::Open => format!("{} \u{b7} not played yet", n.meta),
        NodeState::Locked => n.meta.clone(),
    }
}

pub fn lessons_text(page: &CoursePage) -> String {
    format!("{} of {} lessons", page.view.done, page.view.total)
}

pub fn stars_text(page: &CoursePage) -> String {
    format!("\u{2605} {} of {}", page.view.stars, page.view.max_stars)
}

/// A perfect course has nothing left to polish, so it gets no button.
pub fn can_polish(page: &CoursePage) -> bool {
    page.weakest.is_some() && page.finish().to_polish > 0
}

fn finished_sub(page: &CoursePage) -> String {
    format!("{} \u{b7} {}", lessons_text(page), stars_text(page))
}

fn minutes_text(m: &PanelModel) -> String {
    format!("about {} min", m.minutes)
}

// ---------------------------------------------------------------- layout

/// The page header: the caption over the title, at the active text size.
fn header_h() -> f32 {
    HEADER_H_MIN.max(TextStyle::Caption.spec().line_height + 4.0 + TextStyle::H1.spec().line_height)
}

fn overline_h() -> f32 {
    TextStyle::Overline.spec().line_height
}

/// A unit card's head: the overline over the unit's title.
fn card_head_h() -> f32 {
    CARD_HEAD_H_MIN.max(2.0 + overline_h() + TextStyle::H2.spec().line_height)
}

/// A node row holds its title over its meta line.
fn row_h(m: Metrics, current: bool) -> f32 {
    let text =
        TextStyle::BodyStrong.spec().line_height + TextStyle::Caption.spec().line_height + 10.0;
    (if current { m.current_row } else { m.row }).max(text)
}

fn is_rail(content: Rect) -> bool {
    content.w < size::RAIL_BELOW_WIDTH
}

fn pad_x(content: Rect) -> f32 {
    if is_rail(content) {
        RAIL_PAD_X
    } else {
        space::PAGE_X
    }
}

#[derive(Clone, Copy)]
struct Metrics {
    node: f32,
    current: f32,
    row: f32,
    current_row: f32,
    col: f32,
}

const WIDE: Metrics = Metrics {
    node: 44.0,
    current: 56.0,
    row: 60.0,
    current_row: 88.0,
    col: 56.0,
};
const RAIL: Metrics = Metrics {
    node: 40.0,
    current: 52.0,
    row: 58.0,
    current_row: 80.0,
    col: 52.0,
};

fn metrics(rail: bool) -> Metrics {
    if rail { RAIL } else { WIDE }
}

#[derive(Clone, Debug, PartialEq)]
pub struct HeaderParts {
    pub back: Rect,
    pub caption: (f32, f32),
    pub title: Rect,
    pub progress: Rect,
    pub share: Option<Rect>,
    pub bottom: f32,
}

fn share_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Share",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

pub fn header_parts(content: Rect, shareable: bool) -> HeaderParts {
    let rail = is_rail(content);
    let top = if rail { RAIL_PAD_TOP } else { space::PAGE_TOP };
    let inner = Rect::new(
        content.x + pad_x(content),
        content.y + top,
        (content.w - 2.0 * pad_x(content)).max(0.0),
        header_h(),
    );
    let pw = if rail { PROGRESS_W_RAIL } else { PROGRESS_W };
    let progress = Rect::new(
        inner.right() - pw,
        inner.y + (header_h() - PROGRESS_H) / 2.0,
        pw,
        PROGRESS_H,
    );
    let share = shareable.then(|| {
        let w = button_width(&share_props());
        let h = ButtonSize::Medium.height();
        Rect::new(
            progress.x - SHARE_GAP - w,
            inner.y + (header_h() - h) / 2.0,
            w,
            h,
        )
    });
    let text_x = inner.x + BACK + BACK_GAP;
    let text_right = share.map_or(progress.x, |s| s.x) - SHARE_GAP;
    let caption_h = TextStyle::Caption.spec().line_height;
    HeaderParts {
        back: Rect::new(inner.x, inner.y + (header_h() - BACK) / 2.0, BACK, BACK),
        caption: (text_x, inner.y),
        title: Rect::new(
            text_x,
            inner.y + caption_h + 4.0,
            (text_right - text_x).max(0.0),
            TextStyle::H1.spec().line_height,
        ),
        progress,
        share,
        bottom: inner.bottom(),
    }
}

/// Where the fixed parts go: the header, the path's viewport and (wide) the panel.
#[derive(Clone, Debug, PartialEq)]
pub struct Frame {
    pub rail: bool,
    pub header: HeaderParts,
    pub path: Rect,
    pub panel: Option<Rect>,
}

pub fn frame(content: Rect, page: &CoursePage) -> Frame {
    let rail = is_rail(content);
    let header = header_parts(content, page.view.shareable);
    let top = header.bottom + GRID_GAP;
    let px = content.x + pad_x(content);
    let height = (content.bottom() - top).max(0.0);
    if rail || page.is_empty() {
        let w = if rail {
            content.w - 2.0 * pad_x(content)
        } else {
            content.right() - space::PAGE_X - px
        };
        return Frame {
            rail,
            header,
            path: Rect::new(px, top, w.max(0.0), height),
            panel: None,
        };
    }
    let panel = Rect::new(
        content.right() - PANEL_W,
        top,
        PANEL_W,
        (height - PAGE_BOTTOM).max(0.0),
    );
    let path = Rect::new(px, top, (panel.x - GRID_GAP - px).max(0.0), height);
    Frame {
        rail,
        header,
        path,
        panel: Some(panel),
    }
}

// ---- the lesson block (the panel's content, or the inline card's)

fn primary_props<'a>(m: &'a PanelModel, size: ButtonSize) -> ButtonProps<'a> {
    ButtonProps {
        label: m.primary,
        kind: ButtonKind::Primary,
        size,
        icon: Some(if m.done { Icon::Retry } else { Icon::Play }),
        ..ButtonProps::default()
    }
}

fn skip_props(size: ButtonSize) -> ButtonProps<'static> {
    ButtonProps {
        label: "Skip",
        kind: ButtonKind::Secondary,
        size,
        ..ButtonProps::default()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct How {
    pub rect: Rect,
    pub title_y: f32,
    pub strip: Rect,
    pub labels_y: f32,
    pub caption_y: f32,
    pub caption: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub height: f32,
    pub label_y: Option<f32>,
    pub title: Rect,
    pub up_next: Option<Rect>,
    pub instr: Vec<String>,
    pub instr_y: f32,
    pub chips: Vec<(Rect, String)>,
    pub how: Option<How>,
    pub best: Option<Rect>,
    pub warning: Option<(Rect, Vec<String>)>,
    pub primary: Rect,
    pub skip: Option<Rect>,
    pub caption: Option<(f32, Vec<String>)>,
}

/// Lay a lesson's description out from (`x`, `y`) at width `w`. `inline` is the compact form
/// drawn under a node; the panel also has the label, the step strip, "Your best" and the
/// skip caption.
pub fn block(m: &PanelModel, x: f32, y: f32, w: f32, inline: bool) -> Block {
    let mut cy = y;
    let label_y = (!inline).then(|| {
        let at = cy;
        cy += overline_h() + 8.0;
        at
    });

    let title_style = if inline { TextStyle::H2 } else { TextStyle::H1 };
    let title_h = title_style.spec().line_height;
    let up_next = (inline && m.current).then(|| {
        let cw = chip_width("Up next", false);
        Rect::new(x + w - cw, cy + (title_h - CHIP_H) / 2.0, cw, CHIP_H)
    });
    let title_w = (w - up_next.map_or(0.0, |r| r.w + 12.0)).max(0.0);
    let title = Rect::new(x, cy, title_w, title_h);
    cy += title_h + if inline { 10.0 } else { PANEL_GAP };

    let (instr_style, instr_lines) = if inline {
        (TextStyle::Small, 3)
    } else {
        (TextStyle::Body, 4)
    };
    let instr = wrap_lines(&m.instruction, instr_style, w, Some(instr_lines));
    let instr_y = cy;
    if !instr.is_empty() {
        cy += instr.len() as f32 * instr_style.spec().line_height
            + if inline { 14.0 } else { PANEL_GAP };
    }

    let mut labels = m.chips.clone();
    if inline {
        labels.push(minutes_text(m));
    }
    let mut chips = Vec::new();
    let (mut chip_x, mut chip_y) = (x, cy);
    for label in labels {
        let cw = chip_width(&label, false);
        if chip_x > x && chip_x + cw > x + w {
            chip_x = x;
            chip_y += CHIP_H + CHIP_GAP;
        }
        chips.push((Rect::new(chip_x, chip_y, cw, CHIP_H), label));
        chip_x += cw + CHIP_GAP;
    }
    cy = chip_y + CHIP_H + if inline { 16.0 } else { PANEL_GAP };

    let how = (!inline).then(|| {
        let rect_y = cy;
        let inner_w = (w - 2.0 * HOW_PAD_X).max(0.0);
        let title_y = rect_y + HOW_PAD_Y;
        let strip = Rect::new(x + HOW_PAD_X, title_y + 28.0 + 14.0, inner_w, STRIP_H);
        let labels_y = strip.bottom() + 8.0;
        let caption = wrap_lines(&m.strip.caption, TextStyle::Caption, inner_w, Some(4));
        let caption_y = labels_y + 20.0 + 14.0;
        let bottom =
            caption_y + caption.len() as f32 * TextStyle::Caption.spec().line_height + HOW_PAD_Y;
        cy = bottom + PANEL_GAP;
        How {
            rect: Rect::new(x, rect_y, w, bottom - rect_y),
            title_y,
            strip,
            labels_y,
            caption_y,
            caption,
        }
    });

    let best = (!inline).then(|| {
        let r = Rect::new(x, cy, w, BEST_H);
        cy += BEST_H + PANEL_GAP;
        r
    });

    let warning = m.chord_warning.then(|| {
        let text_w = (w - 2.0 * WARN_PAD - WARN_ICON - 12.0).max(0.0);
        let lines = wrap_lines(WARN_BODY, TextStyle::Small, text_w, None);
        let h = 2.0 * WARN_PAD
            + TextStyle::BodyStrong.spec().line_height
            + lines.len() as f32 * TextStyle::Small.spec().line_height;
        let r = Rect::new(x, cy, w, h);
        cy += h + if inline { 16.0 } else { PANEL_GAP };
        (r, lines)
    });

    let size = if inline {
        ButtonSize::Medium
    } else {
        ButtonSize::Large
    };
    let h = size.height();
    let skip_w = button_width(&skip_props(size));
    let skip = m
        .skippable
        .then(|| Rect::new(x + w - skip_w, cy, skip_w, h));
    let primary_w = match (inline, skip) {
        (true, _) => button_width(&primary_props(m, size)).min(w),
        (false, Some(s)) => (s.x - ACTIONS_GAP - x).max(0.0),
        (false, None) => w,
    };
    let primary = Rect::new(x, cy, primary_w, h);
    let mut bottom = cy + h;

    let caption = (!inline && m.skippable).then(|| {
        let lines = wrap_lines(SKIP_CAPTION, TextStyle::Caption, w, None);
        let at = bottom + 14.0;
        bottom = at + lines.len() as f32 * TextStyle::Caption.spec().line_height;
        (at, lines)
    });

    Block {
        height: bottom - y,
        label_y,
        title,
        up_next,
        instr,
        instr_y,
        chips,
        how,
        best,
        warning,
        primary,
        skip,
        caption,
    }
}

/// The panel's block, inside its padding.
pub fn panel_block(panel: Rect, m: &PanelModel) -> Block {
    let x = panel.x + PANEL_PAD_L;
    block(
        m,
        x,
        panel.y + PANEL_PAD_Y,
        panel.w - PANEL_PAD_L - PANEL_PAD_R,
        false,
    )
}

// ---- the path

#[derive(Clone, Debug, PartialEq)]
pub struct NodeRow {
    pub node: usize,
    pub rect: Rect,
    /// The card with the lesson's block, rail only.
    pub inline: Option<Rect>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Finished(Rect),
    Empty(Rect),
    /// A done unit as one row.
    Collapsed {
        unit: usize,
        rect: Rect,
    },
    Unit {
        unit: usize,
        rect: Rect,
        head: Rect,
        rows: Vec<NodeRow>,
    },
    Locked {
        unit: usize,
        rect: Rect,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct PathLayout {
    pub items: Vec<Item>,
    /// The scrolling content's height.
    pub height: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FinishedParts {
    pub tile: Rect,
    pub title: Rect,
    pub sub_y: f32,
    pub stats: [Rect; 2],
    pub note_y: f32,
    pub note: Vec<String>,
    pub polish: Option<Rect>,
    pub community: Rect,
    pub height: f32,
}

fn polish_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Polish weakest lesson",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        ..ButtonProps::default()
    }
}

fn community_props() -> ButtonProps<'static> {
    ButtonProps {
        label: "Find more courses in Community",
        kind: ButtonKind::Link,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

const STAT_LABELS: [&str; 2] = ["lessons with 3 stars", "to polish for 3 stars"];

/// The stat tiles are as wide as their longer label needs, and at least [`STAT_W`].
fn stat_w() -> f32 {
    STAT_LABELS
        .iter()
        .map(|l| text_width(l, TextStyle::Small) + 40.0)
        .fold(STAT_W, f32::max)
}

/// The "You finished" card, laid out at the top-left of `rect` (its height is `height`).
pub fn finished_parts(rect: Rect, can_polish: bool) -> FinishedParts {
    let x = rect.x + FINISH_PAD;
    let w = (rect.w - 2.0 * FINISH_PAD).max(0.0);
    let mut y = rect.y + FINISH_PAD;
    let tile = Rect::new(x, y, FINISH_TILE, FINISH_TILE);
    let text_x = tile.right() + 20.0;
    let h1 = TextStyle::H1.spec().line_height;
    let title = Rect::new(text_x, y, (rect.right() - FINISH_PAD - text_x).max(0.0), h1);
    let sub_y = y + h1 + 4.0;
    y = tile.bottom() + FINISH_GAP;
    let sw = stat_w();
    let stats = [
        Rect::new(x, y, sw, STAT_H),
        Rect::new(x + sw + STAT_GAP, y, sw, STAT_H),
    ];
    y += STAT_H + 14.0;
    let note = wrap_lines(FINISH_NOTE, TextStyle::Small, w, None);
    let note_y = y;
    y += note.len() as f32 * TextStyle::Small.spec().line_height + FINISH_GAP;
    let h = ButtonSize::Large.height();
    let polish = can_polish.then(|| Rect::new(x, y, button_width(&polish_props()), h));
    let cw = button_width(&community_props());
    let cx = polish.map_or(x, |p| p.right() + 20.0);
    let community = Rect::new(
        cx,
        y + (h - ButtonSize::Medium.height()) / 2.0,
        cw,
        ButtonSize::Medium.height(),
    );
    let height = y + h + FINISH_PAD - rect.y;
    FinishedParts {
        tile,
        title,
        sub_y,
        stats,
        note_y,
        note,
        polish,
        community,
        height,
    }
}

fn inline_height(page: &CoursePage, id: &str, w: f32) -> Option<f32> {
    let m = page.panel(id)?;
    Some(block(&m, 0.0, 0.0, (w - 2.0 * INLINE_PAD).max(0.0), true).height + 2.0 * INLINE_PAD)
}

/// The path inside `origin` (its top-left is where the content starts, already scrolled).
pub fn path_layout(page: &CoursePage, ui: &UiState, rail: bool, origin: Rect) -> PathLayout {
    let m = metrics(rail);
    let (x, w) = (origin.x, origin.w);
    let mut items = Vec::new();
    let mut y = origin.y;
    if page.is_empty() {
        items.push(Item::Empty(Rect::new(x, y, w, EMPTY_H)));
        return PathLayout {
            items,
            height: EMPTY_H + PAGE_BOTTOM,
        };
    }
    if page.view.finished {
        let h = finished_parts(Rect::new(x, y, w, 0.0), can_polish(page)).height;
        items.push(Item::Finished(Rect::new(x, y, w, h)));
        y += h + PATH_GAP;
    }
    for (u, unit) in page.view.units.iter().enumerate() {
        let open = ui.expanded.contains(&u);
        match unit.state {
            UnitState::Locked => {
                items.push(Item::Locked {
                    unit: u,
                    rect: Rect::new(x, y, w, UNIT_ROW_H),
                });
                y += UNIT_ROW_H;
            }
            UnitState::Done if !open => {
                items.push(Item::Collapsed {
                    unit: u,
                    rect: Rect::new(x, y, w, UNIT_ROW_H),
                });
                y += UNIT_ROW_H;
            }
            _ => {
                let inner_x = x + CARD_PAD_X;
                let inner_w = (w - 2.0 * CARD_PAD_X).max(0.0);
                let head = Rect::new(inner_x, y + CARD_PAD_Y, inner_w, card_head_h());
                let mut ry = head.bottom() + HEAD_GAP;
                let mut rows = Vec::new();
                for (i, node) in unit.nodes.iter().enumerate() {
                    let h = row_h(m, node.state == NodeState::Current);
                    let rect = Rect::new(inner_x, ry, inner_w, h);
                    ry += h;
                    let mut inline = None;
                    if rail && ui.selected.as_deref() == Some(node.lesson_id.as_str()) {
                        let iw = inner_w - m.col;
                        if let Some(ih) = inline_height(page, &node.lesson_id, iw) {
                            inline =
                                Some(Rect::new(inner_x + m.col, ry + INLINE_GAP / 2.0, iw, ih));
                            ry += INLINE_GAP / 2.0 + ih + INLINE_GAP;
                        }
                    }
                    rows.push(NodeRow {
                        node: i,
                        rect,
                        inline,
                    });
                }
                let rect = Rect::new(x, y, w, ry + CARD_PAD_Y - y);
                y = rect.bottom();
                items.push(Item::Unit {
                    unit: u,
                    rect,
                    head,
                    rows,
                });
            }
        }
        y += PATH_GAP;
    }
    PathLayout {
        items,
        height: y - origin.y - PATH_GAP + PAGE_BOTTOM,
    }
}

// ---------------------------------------------------------------- painting

fn center_y(cy: f32, style: TextStyle) -> f32 {
    cy - style.spec().line_height / 2.0
}

fn press(name: &str, rect: Rect, props: &ButtonProps) -> bool {
    button(id(name), rect, props).clicked
}

/// A focusable region's chrome: hover fill and the keyboard ring.
fn row_chrome(
    res: &Response,
    rect: Rect,
    radius: f32,
    fill: Option<crate::gfx::Color>,
    gap: crate::gfx::Color,
) {
    let p = theme();
    if let Some(fill) = fill {
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius, fill);
    }
    if res.visual.hover > 0.0 {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius,
            with_alpha(c(p.surface_hover), res.visual.hover),
        );
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius, gap);
    }
}

/// Draw the page inside `content` and say what the player chose.
pub fn draw(page: &CoursePage, ui: &UiState, content: Rect) -> Outcome {
    let mut out = Outcome::default();
    let f = frame(content, page);
    header(page, &f.header, &mut out);

    let probe = Rect::new(f.path.x, f.path.y, f.path.w, 0.0);
    let height = path_layout(page, ui, f.rail, probe).height;
    scroll_area_on(
        id("scroll"),
        f.path,
        height.max(f.path.h),
        theme().bg,
        |origin| {
            let layout = path_layout(page, ui, f.rail, origin);
            path(page, ui, f.rail, &layout, &mut out);
        },
    );

    let selected = ui.selected.as_deref().and_then(|s| page.panel(s));
    if let Some(panel) = f.panel {
        panel_card(panel, selected.as_ref(), &mut out);
    }
    // The key comes last: a focused button takes Enter before the page does.
    if selected.is_some() && focus::consume_unclaimed(KeyCode::Enter) {
        out.start = true;
    }
    out
}

fn header(page: &CoursePage, h: &HeaderParts, out: &mut Outcome) {
    let p = theme();
    out.back |= icon_button(
        id("back"),
        h.back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked;
    draw_styled(
        "Learn \u{b7} Courses",
        h.caption.0,
        h.caption.1,
        TextStyle::Caption,
        c(p.text_muted),
    );
    draw_styled_ellipsized(
        &page.view.title,
        h.title.x,
        h.title.y,
        h.title.w,
        TextStyle::H1,
        c(p.text),
    );

    let r = h.progress;
    let stars = stars_text(page);
    let sw = text_width(&stars, TextStyle::Small);
    draw_styled_ellipsized(
        &lessons_text(page),
        r.x,
        r.y,
        (r.w - sw - 16.0).max(0.0),
        TextStyle::Small,
        c(p.text_muted),
    );
    draw_styled(
        &stars,
        r.right() - sw,
        r.y,
        TextStyle::Small,
        tone_color(ChipTone::Accent),
    );
    let frac = page.view.done as f32 / page.view.total.max(1) as f32;
    progress_bar(
        Rect::new(
            r.x,
            r.y + TextStyle::Small.spec().line_height + 10.0,
            r.w,
            6.0,
        ),
        frac,
        ChipTone::Accent,
        None,
        None,
    );

    if let Some(share) = h.share {
        out.share |= press("share", share, &share_props());
    }
}

fn panel_card(panel: Rect, model: Option<&PanelModel>, out: &mut Outcome) {
    let p = theme();
    let r = radius::CARD;
    draw_rounded_rectangle_corners(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        [r, 0.0, 0.0, r],
        c(p.surface),
    );
    if let Some(m) = model {
        paint_block(&panel_block(panel, m), m, false, out);
    }
}

fn paint_block(b: &Block, m: &PanelModel, inline: bool, out: &mut Outcome) {
    let p = theme();
    if let Some(y) = b.label_y {
        draw_styled_ellipsized(
            &panel_label(m),
            b.title.x,
            y,
            b.title.w,
            TextStyle::Overline,
            c(p.text_muted),
        );
    }
    let title_style = if inline { TextStyle::H2 } else { TextStyle::H1 };
    draw_styled_ellipsized(
        &m.title,
        b.title.x,
        b.title.y,
        b.title.w,
        title_style,
        c(p.text),
    );
    if let Some(r) = b.up_next {
        chip((r.x, r.y), "Up next", ChipTone::Accent, false);
    }
    let instr_style = if inline {
        TextStyle::Small
    } else {
        TextStyle::Body
    };
    for (n, line) in b.instr.iter().enumerate() {
        draw_styled(
            line,
            b.title.x,
            b.instr_y + n as f32 * instr_style.spec().line_height,
            instr_style,
            c(p.text_muted),
        );
    }
    for (r, label) in &b.chips {
        chip((r.x, r.y), label, ChipTone::Neutral, false);
    }
    if let Some(how) = &b.how {
        paint_how(how, m);
    }
    if let Some(r) = b.best {
        paint_best(r, m.best);
    }
    if let Some((r, lines)) = &b.warning {
        paint_warning(*r, lines);
    }
    let size = if inline {
        ButtonSize::Medium
    } else {
        ButtonSize::Large
    };
    if press("start", b.primary, &primary_props(m, size)) {
        out.start = true;
    }
    if let Some(r) = b.skip
        && press("skip", r, &skip_props(size))
    {
        out.skip = true;
    }
    if let Some((y, lines)) = &b.caption {
        for (n, line) in lines.iter().enumerate() {
            draw_styled(
                line,
                b.title.x,
                y + n as f32 * TextStyle::Caption.spec().line_height,
                TextStyle::Caption,
                c(p.text_muted),
            );
        }
    }
}

fn paint_how(how: &How, m: &PanelModel) {
    let p = theme();
    let r = how.rect;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, HOW_RADIUS, c(p.surface_raised));
    let x = r.x + HOW_PAD_X;
    let inner_w = r.w - 2.0 * HOW_PAD_X;
    let minutes = minutes_text(m);
    let mw = text_width(&minutes, TextStyle::Caption);
    draw_styled_ellipsized(
        "How this lesson goes",
        x,
        how.title_y,
        (inner_w - mw - 12.0).max(0.0),
        TextStyle::BodyStrong,
        c(p.text),
    );
    draw_styled(
        &minutes,
        x + inner_w - mw,
        how.title_y + 4.0,
        TextStyle::Caption,
        c(p.text_muted),
    );

    let labels = &m.strip.labels;
    let n = labels.len().max(1);
    let seg_w = (how.strip.w - STRIP_GAP * (n - 1) as f32) / n as f32;
    let fits = labels
        .iter()
        .all(|l| text_width(l, TextStyle::Caption) + 4.0 <= seg_w);
    for (i, label) in labels.iter().enumerate() {
        let sx = how.strip.x + i as f32 * (seg_w + STRIP_GAP);
        let fill = if i == 0 { c(p.accent) } else { c(p.border) };
        draw_rounded_rectangle(sx, how.strip.y, seg_w, STRIP_H, STRIP_H / 2.0, fill);
        let end = i == 0 || i + 1 == n;
        if fits || end {
            let lw = text_width(label, TextStyle::Caption);
            let lx = if fits || i == 0 { sx } else { sx + seg_w - lw };
            let color = if i == 0 { c(p.text) } else { c(p.text_muted) };
            draw_styled(label, lx, how.labels_y, TextStyle::Caption, color);
        }
    }
    for (i, line) in how.caption.iter().enumerate() {
        draw_styled(
            line,
            x,
            how.caption_y + i as f32 * TextStyle::Caption.spec().line_height,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
}

fn paint_best(r: Rect, best: Best) {
    let p = theme();
    let label = "Your best";
    let lw = draw_styled(
        label,
        r.x,
        center_y(r.y + r.h / 2.0, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    let x = r.x + lw + 16.0;
    let ty = center_y(r.y + r.h / 2.0, TextStyle::BodyStrong);
    match best {
        Best::NotPlayed => {
            draw_styled("Not played yet", x, ty, TextStyle::BodyStrong, c(p.text));
        }
        Best::Skipped => {
            draw_styled("Skipped", x, ty, TextStyle::BodyStrong, c(p.text));
        }
        Best::Stars { stars, pct } => {
            star_rating(x, r.y + (r.h - STARS) / 2.0, STARS, stars, 3);
            let sx = x + 3.0 * STARS + 2.0 * space::S4 + 12.0;
            draw_styled(&format!("{pct}%"), sx, ty, TextStyle::BodyStrong, c(p.text));
        }
    }
}

pub(crate) fn paint_warning(r: Rect, lines: &[String]) {
    let tone = ChipTone::Warning;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, ROW_RADIUS, tone_fill(tone));
    draw_rounded_rectangle_lines(
        r.x,
        r.y,
        r.w,
        r.h,
        ROW_RADIUS,
        1.0,
        with_alpha(tone_color(tone), 0.5),
    );
    let p = theme();
    draw_icon(
        Icon::Warning,
        r.x + WARN_PAD + WARN_ICON / 2.0,
        r.y + WARN_PAD + 14.0,
        WARN_ICON,
        tone_color(tone),
    );
    let x = r.x + WARN_PAD + WARN_ICON + 12.0;
    let w = r.w - 2.0 * WARN_PAD - WARN_ICON - 12.0;
    draw_styled_ellipsized(
        WARN_TITLE,
        x,
        r.y + WARN_PAD,
        w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    let top = r.y + WARN_PAD + TextStyle::BodyStrong.spec().line_height;
    for (i, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            x,
            top + i as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
}

fn path(page: &CoursePage, ui: &UiState, rail: bool, layout: &PathLayout, out: &mut Outcome) {
    let m = metrics(rail);
    for item in &layout.items {
        match item {
            Item::Finished(r) => finished_card(page, *r, out),
            Item::Empty(r) => empty_card(*r),
            Item::Collapsed { unit, rect } => {
                collapsed_row(&page.view.units[*unit], *unit, *rect, out)
            }
            Item::Locked { unit, rect } => locked_row(&page.view.units, *unit, *rect),
            Item::Unit {
                unit,
                rect,
                head,
                rows,
            } => unit_card(page, ui, m, *unit, *rect, *head, rows, out),
        }
    }
}

fn empty_card(r: Rect) {
    card_chrome(r);
    let p = theme();
    let w = text_width(EMPTY_TEXT, TextStyle::Body);
    draw_styled(
        EMPTY_TEXT,
        r.x + (r.w - w) / 2.0,
        center_y(r.y + r.h / 2.0, TextStyle::Body),
        TextStyle::Body,
        c(p.text_muted),
    );
}

fn finished_card(page: &CoursePage, r: Rect, out: &mut Outcome) {
    let p = theme();
    card_chrome(r);
    let f = finished_parts(r, can_polish(page));
    draw_rounded_rectangle(
        f.tile.x,
        f.tile.y,
        f.tile.w,
        f.tile.h,
        radius::CARD,
        c(p.accent_soft),
    );
    draw_icon(
        Icon::Star,
        f.tile.x + f.tile.w / 2.0,
        f.tile.y + f.tile.h / 2.0,
        36.0,
        c(p.accent_text),
    );
    draw_styled_ellipsized(
        &format!("You finished {}", page.view.title),
        f.title.x,
        f.title.y,
        f.title.w,
        TextStyle::H1,
        c(p.text),
    );
    draw_styled_ellipsized(
        &finished_sub(page),
        f.title.x,
        f.sub_y,
        f.title.w,
        TextStyle::Small,
        c(p.text_muted),
    );
    let counts = page.finish();
    let stats = [
        (counts.three_stars, STAT_LABELS[0]),
        (counts.to_polish, STAT_LABELS[1]),
    ];
    for (tile, (n, label)) in f.stats.iter().zip(stats) {
        draw_rounded_rectangle(
            tile.x,
            tile.y,
            tile.w,
            tile.h,
            ROW_RADIUS,
            c(p.surface_raised),
        );
        draw_styled(
            &n.to_string(),
            tile.x + 20.0,
            tile.y + 12.0,
            TextStyle::H2,
            c(p.text),
        );
        draw_styled_ellipsized(
            label,
            tile.x + 20.0,
            tile.y + 12.0 + 32.0,
            tile.w - 40.0,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    for (i, line) in f.note.iter().enumerate() {
        draw_styled(
            line,
            r.x + FINISH_PAD,
            f.note_y + i as f32 * TextStyle::Small.spec().line_height,
            TextStyle::Small,
            c(p.text_muted),
        );
    }
    if let Some(b) = f.polish {
        out.polish |= press("polish", b, &polish_props());
    }
    out.community |= press("community", f.community, &community_props());
}

fn collapsed_row(unit: &UnitView, index: usize, r: Rect, out: &mut Outcome) {
    let p = theme();
    let res = interact(id("unit").with(index), r, true, true);
    card_chrome(r);
    row_chrome(&res, r, radius::CARD, None, c(p.bg));
    let cy = r.y + r.h / 2.0;
    let cx = r.x + UNIT_ROW_PAD + UNIT_CIRCLE / 2.0;
    draw_circle(cx, cy, UNIT_CIRCLE / 2.0, tone_fill(ChipTone::Success));
    draw_icon(Icon::Check, cx, cy, 18.0, tone_color(ChipTone::Success));
    let lx = r.x + UNIT_ROW_PAD + UNIT_CIRCLE + 16.0;
    draw_styled(
        &format!("Unit {}", unit.number),
        lx,
        center_y(cy, TextStyle::Caption),
        TextStyle::Caption,
        c(p.text_muted),
    );
    let chevron_x = r.right() - UNIT_ROW_PAD - 24.0;
    draw_icon(
        Icon::ChevronRight,
        chevron_x + 12.0,
        cy,
        24.0,
        c(p.text_muted),
    );
    let stars = format!("\u{2605} {}", unit.stars);
    let sw = text_width(&stars, TextStyle::Small);
    let sx = chevron_x - 20.0 - sw;
    draw_styled(
        &stars,
        sx,
        center_y(cy, TextStyle::Small),
        TextStyle::Small,
        tone_color(ChipTone::Accent),
    );
    let count = format!("{} of {}", unit.done, unit.total);
    let cw = text_width(&count, TextStyle::Small);
    let cxt = sx - 20.0 - cw;
    draw_styled(
        &count,
        cxt,
        center_y(cy, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    let tx = lx + UNIT_LABEL_W;
    draw_styled_ellipsized(
        &unit.title,
        tx,
        center_y(cy, TextStyle::BodyStrong),
        (cxt - 16.0 - tx).max(0.0),
        TextStyle::BodyStrong,
        c(p.text),
    );
    if res.clicked {
        out.toggle_unit = Some(index);
    }
}

fn locked_row(units: &[UnitView], index: usize, r: Rect) {
    let p = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(p.bg));
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CARD, 1.0, c(p.border));
    let unit = &units[index];
    let cy = r.y + r.h / 2.0;
    draw_icon(
        Icon::Lock,
        r.x + UNIT_ROW_PAD + UNIT_CIRCLE / 2.0,
        cy,
        22.0,
        c(p.text_muted),
    );
    let lx = r.x + UNIT_ROW_PAD + UNIT_CIRCLE + 16.0;
    draw_styled(
        &format!("Unit {}", unit.number),
        lx,
        center_y(cy, TextStyle::Caption),
        TextStyle::Caption,
        c(p.text_muted),
    );
    let opens = format!("Opens after Unit {}", unit.number.saturating_sub(1));
    let ow = text_width(&opens, TextStyle::Small);
    let ox = r.right() - UNIT_ROW_PAD - ow;
    draw_styled(
        &opens,
        ox,
        center_y(cy, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    let tx = lx + UNIT_LABEL_W;
    draw_styled_ellipsized(
        &unit.title,
        tx,
        center_y(cy, TextStyle::BodyStrong),
        (ox - 16.0 - tx).max(0.0),
        TextStyle::BodyStrong,
        c(p.text_muted),
    );
}

#[allow(clippy::too_many_arguments)]
fn unit_card(
    page: &CoursePage,
    ui: &UiState,
    m: Metrics,
    index: usize,
    rect: Rect,
    head: Rect,
    rows: &[NodeRow],
    out: &mut Outcome,
) {
    let p = theme();
    let unit = &page.view.units[index];
    card_chrome(rect);

    // A done unit that was opened closes again from its header.
    let collapsible = unit.state == UnitState::Done;
    if collapsible {
        let res = interact(id("head").with(index), head, true, true);
        row_chrome(&res, head, radius::CONTROL, None, c(p.surface));
        if res.clicked {
            out.toggle_unit = Some(index);
        }
    }
    draw_styled(
        &format!("Unit {}", unit.number),
        head.x,
        head.y + 2.0,
        TextStyle::Overline,
        c(p.text_muted),
    );
    let count = unit_count(unit);
    let cw = text_width(&count, TextStyle::Small);
    let chevron = if collapsible { 24.0 + 16.0 } else { 0.0 };
    let cx = head.right() - chevron - cw;
    let cy = head.y + head.h / 2.0;
    draw_styled(
        &count,
        cx,
        center_y(cy, TextStyle::Small),
        TextStyle::Small,
        c(p.text_muted),
    );
    if collapsible {
        draw_icon(
            Icon::ChevronDown,
            head.right() - 12.0,
            cy,
            24.0,
            c(p.text_muted),
        );
    }
    draw_styled_ellipsized(
        &unit.title,
        head.x,
        head.y + overline_h() + 2.0,
        (cx - 16.0 - head.x).max(0.0),
        TextStyle::H2,
        c(p.text),
    );

    let selected = ui.selected.as_deref();
    // Row backgrounds and hits first, then the connectors, then the nodes and text over them.
    let mut hits = Vec::new();
    for row in rows {
        let node = &unit.nodes[row.node];
        let current = node.state == NodeState::Current;
        let locked = node.state == NodeState::Locked;
        let res = interact(
            id("node").with(node.lesson_id.as_str()),
            row.rect,
            !locked,
            !locked,
        );
        let is_selected = selected == Some(node.lesson_id.as_str());
        let fill = current.then(|| c(p.accent_soft));
        row_chrome(&res, row.rect, ROW_RADIUS, fill, c(p.surface));
        if current || is_selected {
            let a = if current { 0.5 } else { 1.0 };
            let r = row.rect.inset(0.5);
            draw_rounded_rectangle_lines(
                r.x,
                r.y,
                r.w,
                r.h,
                ROW_RADIUS - 0.5,
                1.0,
                with_alpha(c(p.accent), a),
            );
        }
        hits.push(res);
    }

    let node_cx = |row: &NodeRow, node: &NodeView| {
        let pad = if node.state == NodeState::Current {
            ROW_PAD_X_CURRENT
        } else {
            ROW_PAD_X
        };
        row.rect.x + pad + m.col / 2.0
    };
    for pair in rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let (na, nb) = (&unit.nodes[a.node], &unit.nodes[b.node]);
        let color = if nb.state == NodeState::Current {
            c(p.accent)
        } else if matches!(na.state, NodeState::Done { .. }) {
            c(p.success)
        } else {
            c(p.border)
        };
        let x = node_cx(a, na);
        draw_line(
            x,
            a.rect.y + a.rect.h / 2.0,
            x,
            b.rect.y + b.rect.h / 2.0,
            CONNECTOR,
            color,
        );
    }

    for (row, res) in rows.iter().zip(&hits) {
        let node = &unit.nodes[row.node];
        node_row(m, row, node);
        if res.clicked {
            out.select = Some(node.lesson_id.clone());
        }
    }

    // The inline blocks go over the connectors.
    for row in rows {
        let Some(card) = row.inline else { continue };
        let Some(model) = selected.and_then(|s| page.panel(s)) else {
            continue;
        };
        draw_rounded_rectangle(card.x, card.y, card.w, card.h, ROW_RADIUS, c(p.accent_soft));
        let b = block(
            &model,
            card.x + INLINE_PAD,
            card.y + INLINE_PAD,
            card.w - 2.0 * INLINE_PAD,
            true,
        );
        paint_block(&b, &model, true, out);
    }
}

fn node_row(m: Metrics, row: &NodeRow, node: &NodeView) {
    let p = theme();
    let current = node.state == NodeState::Current;
    let locked = node.state == NodeState::Locked;
    let pad = if current {
        ROW_PAD_X_CURRENT
    } else {
        ROW_PAD_X
    };
    let cy = row.rect.y + row.rect.h / 2.0;
    let cx = row.rect.x + pad + m.col / 2.0;
    paint_node(cx, cy, m, node, row.node + 1);

    let tx = row.rect.x + pad + m.col + 16.0;
    let mut right = row.rect.right() - pad;
    match node.state {
        NodeState::Done { stars, .. } => {
            let w = 3.0 * STARS + 2.0 * space::S4;
            star_rating(right - w, cy - STARS / 2.0, STARS, stars, 3);
            right -= w + 16.0;
        }
        NodeState::Current => {
            let w = chip_width("Up next", false);
            chip(
                (right - w, cy - CHIP_H / 2.0),
                "Up next",
                ChipTone::Accent,
                false,
            );
            right -= w + 16.0;
        }
        _ => {}
    }
    let max_w = (right - tx).max(0.0);
    let title_color = if locked { c(p.text_muted) } else { c(p.text) };
    let (title_h, meta_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = cy - (title_h + meta_h) / 2.0;
    draw_styled_ellipsized(
        &node.title,
        tx,
        top,
        max_w,
        TextStyle::BodyStrong,
        title_color,
    );
    draw_styled_ellipsized(
        &node_meta(node),
        tx,
        top + title_h,
        max_w,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

fn paint_node(cx: f32, cy: f32, m: Metrics, node: &NodeView, number: usize) {
    let p = theme();
    match node.state {
        NodeState::Current => {
            draw_circle(
                cx,
                cy,
                m.current / 2.0 + RING,
                with_alpha(c(p.accent), 0.22),
            );
            draw_circle(cx, cy, m.current / 2.0, c(p.accent));
            let s = number.to_string();
            let w = text_width(&s, TextStyle::H3);
            draw_styled(
                &s,
                cx - w / 2.0,
                center_y(cy, TextStyle::H3),
                TextStyle::H3,
                c(p.on_accent),
            );
        }
        NodeState::Done { .. } => {
            draw_circle(cx, cy, m.node / 2.0, c(p.surface));
            draw_circle(cx, cy, m.node / 2.0, tone_fill(ChipTone::Success));
            draw_circle_lines(
                cx,
                cy,
                m.node / 2.0 - 1.0,
                2.0,
                tone_color(ChipTone::Success),
            );
            draw_icon(Icon::Check, cx, cy, 22.0, tone_color(ChipTone::Success));
        }
        NodeState::Skipped => {
            draw_circle(cx, cy, m.node / 2.0, c(p.surface_raised));
            let w = text_width("\u{bb}", TextStyle::H3);
            draw_styled(
                "\u{bb}",
                cx - w / 2.0,
                center_y(cy, TextStyle::H3),
                TextStyle::H3,
                c(p.text_muted),
            );
        }
        NodeState::Open => {
            draw_circle(cx, cy, m.node / 2.0, c(p.surface_raised));
            draw_circle_lines(cx, cy, m.node / 2.0 - 1.0, 2.0, c(p.accent));
            let s = number.to_string();
            let w = text_width(&s, TextStyle::BodyStrong);
            draw_styled(
                &s,
                cx - w / 2.0,
                center_y(cy, TextStyle::BodyStrong),
                TextStyle::BodyStrong,
                c(p.text),
            );
        }
        NodeState::Locked => {
            draw_circle(cx, cy, m.node / 2.0, c(p.surface_raised));
            draw_icon(Icon::Lock, cx, cy, 20.0, c(p.text_muted));
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::course::model::{NoteSource, Unit};
    use crate::course::{Course, Hands, Lesson, LessonProgress};
    use crate::gfx::ellipsize;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame as kit_frame, keys, press as press_at, release};
    use neothesia_core::design::studio::ThemeKind;

    fn lesson(id: &str, title: &str, hands: Hands, tags: &[&str]) -> Lesson {
        Lesson {
            id: id.into(),
            title: title.into(),
            instruction: "Press the key just left of the two black keys. Say its name as you play."
                .into(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: Some("C3/4".into()),
            },
            hands,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn unit(id: &str, title: &str, lessons: Vec<Lesson>) -> Unit {
        Unit {
            id: id.into(),
            title: title.into(),
            lessons,
        }
    }

    fn course() -> Course {
        Course {
            id: "piano".into(),
            title: "Piano from zero".into(),
            description: String::new(),
            units: vec![
                unit(
                    "u1",
                    "First notes",
                    vec![
                        lesson("find-c", "Find middle C", Hands::Right, &[]),
                        lesson("hot-cross", "Hot cross buns", Hands::Right, &[]),
                    ],
                ),
                unit(
                    "u2",
                    "Rhythm basics",
                    vec![
                        lesson("steady", "Steady beat", Hands::Right, &[]),
                        lesson("half", "Half notes", Hands::Left, &[]),
                        lesson("quarter", "Quarter notes", Hands::Both, &["chord"]),
                        lesson("eighth", "Eighth notes", Hands::Right, &[]),
                    ],
                ),
                unit(
                    "u3",
                    "Two hands",
                    vec![lesson("rests", "Rests and silence", Hands::Both, &[])],
                ),
            ],
        }
    }

    fn prog(id: &str, stars: u8, skipped: bool) -> LessonProgress {
        LessonProgress {
            best_stars: stars,
            best_accuracy: if stars > 0 { 0.9 } else { 0.0 },
            skipped,
            attempts: 1,
            ..LessonProgress::new("piano", id)
        }
    }

    fn mid_course() -> Vec<LessonProgress> {
        vec![
            prog("find-c", 3, false),
            prog("hot-cross", 2, false),
            prog("steady", 3, false),
            prog("half", 0, true),
        ]
    }

    fn page_with(
        course: Course,
        progress: Vec<LessonProgress>,
        mic_only: bool,
        shareable: bool,
    ) -> CoursePage {
        CoursePage::build(course, progress, mic_only, shareable, 100)
    }

    fn page() -> CoursePage {
        page_with(course(), mid_course(), false, true)
    }

    fn finished() -> CoursePage {
        let all = [
            "find-c",
            "hot-cross",
            "steady",
            "half",
            "quarter",
            "eighth",
            "rests",
        ];
        let progress = all
            .iter()
            .enumerate()
            .map(|(i, id)| prog(id, if i % 3 == 1 { 2 } else { 3 }, false))
            .collect();
        page_with(course(), progress, false, false)
    }

    fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    /// At every text size the unit cards' and the rows' text stays inside them, and the page
    /// header stays above the path.
    #[test]
    fn course_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut,
        };
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                for (name, page) in [("mid", page()), ("finished", finished())] {
                    let ui = UiState::new(&page);
                    let c = content(window);
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        let f = frame(c, &page);
                        let probe = Rect::new(f.path.x, f.path.y, f.path.w, 0.0);
                        let height = path_layout(&page, &ui, f.rail, probe).height;
                        // The path scrolls when taller than its view, losing a gutter's width.
                        let w = if height > f.path.h {
                            f.path.w - crate::ui::kit::containers::BAR_GUTTER
                        } else {
                            f.path.w
                        };
                        let layout = path_layout(
                            &page,
                            &ui,
                            f.rail,
                            Rect::new(f.path.x, f.path.y, w, f.path.h),
                        );
                        boxes = vec![("header", Rect::new(c.x, c.y, c.w, f.header.bottom - c.y))];
                        for item in &layout.items {
                            if let Item::Unit {
                                rect, head, rows, ..
                            } = item
                            {
                                boxes.push(("unit", *rect));
                                boxes.push(("unit head", *head));
                                boxes.extend(rows.iter().map(|r| ("node row", r.rect)));
                            }
                        }
                        draw(&page, &ui, c);
                    });
                    for p in texts_crossing(&texts, &boxes)
                        .into_iter()
                        .chain(texts_cut(&texts, &[]))
                    {
                        problems.push(format!("{name} at {pct}% and {window}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Course", problems);
    }

    fn run(page: &CoursePage, ui: &UiState, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        kit_frame(input, || out = draw(page, ui, content(window)));
        out
    }

    fn click(page: &CoursePage, ui: &UiState, r: Rect, window: f32) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        run(page, ui, press_at(x, y), window);
        let out = run(page, ui, release(x, y), window);
        crate::ui::kit::reset();
        out
    }

    /// The path as drawn at rest: the viewport's top-left is the content origin.
    fn layout(page: &CoursePage, ui: &UiState, window: f32) -> PathLayout {
        let f = frame(content(window), page);
        path_layout(
            page,
            ui,
            f.rail,
            Rect::new(f.path.x, f.path.y, f.path.w, 0.0),
        )
    }

    fn node_rect(l: &PathLayout, unit: usize, node: usize) -> Rect {
        l.items
            .iter()
            .find_map(|i| match i {
                Item::Unit { unit: u, rows, .. } if *u == unit => {
                    rows.iter().find(|r| r.node == node).map(|r| r.rect)
                }
                _ => None,
            })
            .expect("node on the path")
    }

    #[test]
    fn a_skipped_lesson_gives_the_expected_node_and_unit_states() {
        let p = page();
        let states: Vec<_> = p
            .view
            .units
            .iter()
            .flat_map(|u| u.nodes.iter().map(|n| n.state))
            .collect();
        assert_eq!(
            states,
            vec![
                NodeState::Done {
                    stars: 3,
                    best_pct: 90
                },
                NodeState::Done {
                    stars: 2,
                    best_pct: 90
                },
                NodeState::Done {
                    stars: 3,
                    best_pct: 90
                },
                NodeState::Skipped,
                NodeState::Current,
                NodeState::Locked,
                NodeState::Locked,
            ]
        );
        let units: Vec<_> = p.view.units.iter().map(|u| u.state).collect();
        assert_eq!(
            units,
            vec![UnitState::Done, UnitState::Current, UnitState::Locked]
        );
        assert_eq!(node_meta(&p.view.units[1].nodes[1]), "Skipped");
        assert_eq!(
            node_meta(&p.view.units[0].nodes[1]),
            "Right hand \u{b7} best 90%"
        );
        assert_eq!(UiState::new(&p).selected.as_deref(), Some("quarter"));
    }

    #[test]
    fn done_units_collapse_and_the_current_one_is_a_card_with_every_node() {
        let p = page();
        let ui = UiState::new(&p);
        let l = layout(&p, &ui, 1920.0);
        assert!(
            matches!(l.items[0], Item::Collapsed { unit: 0, rect } if (rect.h - 64.0).abs() < 0.01)
        );
        let Item::Unit { rows, .. } = &l.items[1] else {
            panic!("the current unit is a card")
        };
        assert_eq!(rows.len(), 4);
        assert!(
            matches!(l.items[2], Item::Locked { unit: 2, rect } if (rect.h - 64.0).abs() < 0.01)
        );

        let mut open = ui.clone();
        open.toggle_unit(0);
        assert!(matches!(
            layout(&p, &open, 1920.0).items[0],
            Item::Unit { unit: 0, .. }
        ));
    }

    #[test]
    fn the_unit_copy_matches_the_mockup() {
        let p = page();
        assert_eq!(unit_count(&p.view.units[0]), "2 of 2");
        assert_eq!(unit_count(&p.view.units[1]), "1 of 4 \u{b7} 1 skipped");
        assert_eq!(lessons_text(&p), "3 of 7 lessons");
        assert_eq!(stars_text(&p), "\u{2605} 8 of 21");
    }

    #[test]
    fn a_locked_node_is_not_clickable() {
        let p = page();
        let ui = UiState::new(&p);
        let l = layout(&p, &ui, 1920.0);
        let locked = node_rect(&l, 1, 3);
        assert_eq!(click(&p, &ui, locked, 1920.0).select, None);
        let skipped = node_rect(&l, 1, 1);
        assert_eq!(
            click(&p, &ui, skipped, 1920.0).select.as_deref(),
            Some("half")
        );
    }

    #[test]
    fn clicking_a_done_node_shows_play_again() {
        let p = page();
        let mut ui = UiState::new(&p);
        ui.toggle_unit(0);
        let l = layout(&p, &ui, 1920.0);
        let out = click(&p, &ui, node_rect(&l, 0, 0), 1920.0);
        assert_eq!(out.select.as_deref(), Some("find-c"));
        assert!(ui.select(&p, "find-c"));
        let m = p.panel("find-c").unwrap();
        assert_eq!(m.primary, "Play again");
        assert_eq!(m.best, Best::Stars { stars: 3, pct: 90 });
        assert!(m.skippable == false);
    }

    #[test]
    fn collapsed_rows_open_on_click() {
        let p = page();
        let ui = UiState::new(&p);
        let l = layout(&p, &ui, 1920.0);
        let Item::Collapsed { rect, .. } = l.items[0] else {
            panic!()
        };
        assert_eq!(click(&p, &ui, rect, 1920.0).toggle_unit, Some(0));
    }

    #[test]
    fn enter_starts_the_selected_lesson() {
        let p = page();
        let ui = UiState::new(&p);
        crate::ui::kit::reset();
        assert!(run(&p, &ui, keys(&[KeyCode::Enter]), 1920.0).start);
        crate::ui::kit::reset();
        let none = UiState::default();
        assert!(!run(&p, &none, keys(&[KeyCode::Enter]), 1920.0).start);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_start_button_in_the_panel_starts() {
        let p = page();
        let ui = UiState::new(&p);
        let f = frame(content(1920.0), &p);
        let b = panel_block(f.panel.unwrap(), &p.panel("quarter").unwrap());
        let out = click(&p, &ui, b.primary, 1920.0);
        assert!(out.start && !out.skip);
        let out = click(
            &p,
            &ui,
            b.skip.expect("a lesson that is not passed can be skipped"),
            1920.0,
        );
        assert!(out.skip && !out.start);
    }

    #[test]
    fn a_mic_only_chord_lesson_says_play_anyway_with_the_warning() {
        let p = page_with(course(), mid_course(), true, false);
        let m = p.panel("quarter").unwrap();
        assert_eq!((m.primary, m.chord_warning), ("Play anyway", true));
        let f = frame(content(1920.0), &p);
        let panel = f.panel.unwrap();
        let b = panel_block(panel, &m);
        let (w, lines) = b.warning.as_ref().expect("warning box");
        assert!(!lines.is_empty() && w.bottom() <= b.primary.y);
        assert!(b.primary.bottom() <= panel.bottom(), "{b:?} in {panel:?}");

        let plain = page_with(course(), mid_course(), false, false);
        assert_eq!(plain.panel("quarter").unwrap().primary, "Start lesson");
        assert!(
            panel_block(panel, &plain.panel("quarter").unwrap())
                .warning
                .is_none()
        );
        let other = page_with(course(), mid_course(), true, false);
        assert_eq!(other.panel("half").unwrap().primary, "Start lesson");
    }

    #[test]
    fn skip_and_its_caption_only_show_for_a_lesson_that_is_not_passed() {
        let p = page();
        let panel = frame(content(1920.0), &p).panel.unwrap();
        let open = panel_block(panel, &p.panel("quarter").unwrap());
        assert!(open.skip.is_some() && open.caption.is_some());
        let done = panel_block(panel, &p.panel("steady").unwrap());
        assert!(done.skip.is_none() && done.caption.is_none());
        assert!(
            done.primary.w > open.primary.w,
            "Play again takes the row Skip leaves"
        );
    }

    #[test]
    fn the_panel_fills_the_right_at_1920_and_the_rail_draws_it_inline() {
        let p = page();
        let ui = UiState::new(&p);
        let wide = frame(content(1920.0), &p);
        let panel = wide.panel.unwrap();
        assert!(
            (panel.w - 600.0).abs() < 0.01
                && (panel.right() - content(1920.0).right()).abs() < 0.01
        );
        assert!(layout(&p, &ui, 1920.0).items.iter().all(
            |i| !matches!(i, Item::Unit { rows, .. } if rows.iter().any(|r| r.inline.is_some()))
        ));

        let rail = frame(content(1440.0), &p);
        assert!(rail.rail && rail.panel.is_none());
        let l = layout(&p, &ui, 1440.0);
        let Item::Unit { rows, .. } = &l.items[1] else {
            panic!()
        };
        let inline: Vec<_> = rows.iter().filter(|r| r.inline.is_some()).collect();
        assert_eq!(inline.len(), 1);
        assert_eq!(inline[0].node, 2);
        let card = inline[0].inline.unwrap();
        assert!(card.y >= inline[0].rect.bottom() && card.right() <= rail.path.right() + 0.01);
        assert!(
            rows[3].rect.y >= card.bottom(),
            "the next node moves below the inline block"
        );
    }

    #[test]
    fn the_rail_selection_moves_the_inline_block() {
        let p = page();
        let mut ui = UiState::new(&p);
        assert!(ui.select(&p, "half"));
        let l = layout(&p, &ui, 1440.0);
        let Item::Unit { rows, .. } = &l.items[1] else {
            panic!()
        };
        assert_eq!(rows.iter().position(|r| r.inline.is_some()), Some(1));
    }

    #[test]
    fn the_finished_card_has_the_counts_and_polish_only_selects() {
        let p = finished();
        assert!(p.view.finished);
        let ui = UiState::new(&p);
        let l = layout(&p, &ui, 1920.0);
        let Item::Finished(card) = l.items[0] else {
            panic!("the card leads the path")
        };
        assert_eq!(
            finished_sub(&p),
            format!("7 of 7 lessons \u{b7} {}", stars_text(&p))
        );
        let counts = p.finish();
        assert_eq!(counts.three_stars + counts.to_polish, 7);
        let parts = finished_parts(card, p.weakest.is_some());
        let polish = parts.polish.expect("something to polish");
        let out = click(&p, &ui, polish, 1920.0);
        assert!(out.polish && !out.start);
        assert!(click(&p, &ui, parts.community, 1920.0).community);

        let mut ui = ui;
        assert!(matches!(
            crate::scene::course::apply(&p, &mut ui, &out),
            crate::scene::course::Action::None
        ));
        assert_eq!(ui.selected, p.weakest);
    }

    #[test]
    fn a_perfect_course_has_nothing_to_polish() {
        let all = [
            "find-c",
            "hot-cross",
            "steady",
            "half",
            "quarter",
            "eighth",
            "rests",
        ];
        let p = page_with(
            course(),
            all.iter().map(|id| prog(id, 3, false)).collect(),
            false,
            false,
        );
        assert!(!can_polish(&p));
        let Item::Finished(card) = layout(&p, &UiState::new(&p), 1920.0).items[0] else {
            panic!()
        };
        assert!(finished_parts(card, false).polish.is_none());
        assert!(draw_headless(&p, &UiState::new(&p), ThemeKind::Dark, 1920.0) > 60);
    }

    #[test]
    fn an_empty_course_says_so() {
        for units in [vec![], vec![unit("u", "Nothing", vec![])]] {
            let p = page_with(Course { units, ..course() }, vec![], false, false);
            assert!(p.is_empty());
            let ui = UiState::new(&p);
            assert!(frame(content(1920.0), &p).panel.is_none());
            let l = layout(&p, &ui, 1920.0);
            assert!(matches!(l.items.as_slice(), [Item::Empty(_)]));
            assert!(draw_headless(&p, &ui, ThemeKind::Dark, 1920.0) > 10);
            assert!(!run(&p, &ui, keys(&[KeyCode::Enter]), 1920.0).start);
            crate::ui::kit::reset();
        }
    }

    #[test]
    fn long_titles_are_ellipsized_in_the_header_the_panel_and_the_rows() {
        let long = "A very long title that goes on and on about nothing in particular, really!!!!";
        assert_eq!(long.chars().count(), 77);
        let mut c = course();
        c.title = long.into();
        c.units[1].title = long.into();
        c.units[1].lessons[2].title = long.into();
        let p = page_with(c, mid_course(), false, true);
        let ui = UiState::new(&p);
        for w in [1920.0, 1440.0] {
            let f = frame(content(w), &p);
            let shown = ellipsize(&long, TextStyle::H1, f.header.title.w);
            assert!(
                shown.len() < long.len()
                    && text_width(&shown, TextStyle::H1) <= f.header.title.w + 0.5
            );
            assert!(f.header.title.right() <= f.header.share.unwrap().x);
            assert!(draw_headless(&p, &ui, ThemeKind::Light, w) > 60);
        }
        let panel = frame(content(1920.0), &p).panel.unwrap();
        let m = p.panel("quarter").unwrap();
        let b = panel_block(panel, &m);
        assert!(
            text_width(
                &ellipsize(&m.title, TextStyle::H1, b.title.w),
                TextStyle::H1
            ) <= b.title.w + 0.5
        );
        assert!(b.primary.bottom() <= panel.bottom());
    }

    #[test]
    fn hit_areas_are_at_least_44() {
        let p = page();
        let ui = UiState::new(&p);
        for w in [1920.0, 1440.0] {
            let f = frame(content(w), &p);
            assert!(f.header.back.w >= size::HIT_MIN && f.header.back.h >= size::HIT_MIN);
            assert!(f.header.share.unwrap().h >= size::HIT_MIN);
            for item in &layout(&p, &ui, w).items {
                match item {
                    Item::Collapsed { rect, .. } => assert!(rect.h >= size::HIT_MIN),
                    Item::Unit { rows, .. } => {
                        for r in rows {
                            assert!(r.rect.h >= size::HIT_MIN, "{w}: {r:?}");
                            if let Some(card) = r.inline {
                                let b = block(
                                    &p.panel("quarter").unwrap(),
                                    card.x,
                                    card.y,
                                    card.w,
                                    true,
                                );
                                assert!(
                                    b.primary.h >= size::HIT_MIN
                                        && b.skip.unwrap().h >= size::HIT_MIN
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        let b = panel_block(
            frame(content(1920.0), &p).panel.unwrap(),
            &p.panel("quarter").unwrap(),
        );
        assert!(b.primary.h >= size::HIT_MIN && b.skip.unwrap().h >= size::HIT_MIN);
        let fin = finished();
        let Item::Finished(card) = layout(&fin, &UiState::new(&fin), 1920.0).items[0] else {
            panic!()
        };
        let parts = finished_parts(card, true);
        assert!(parts.polish.unwrap().h >= size::HIT_MIN && parts.community.h >= size::HIT_MIN);
    }

    #[test]
    fn every_block_stays_inside_the_panel_and_the_path_inside_the_window() {
        for mic in [false, true] {
            let p = page_with(course(), mid_course(), mic, true);
            let panel = frame(content(1920.0), &p).panel.unwrap();
            for id in ["find-c", "half", "quarter", "rests"] {
                let Some(m) = p.panel(id) else { continue };
                let b = panel_block(panel, &m);
                let bottom = b
                    .caption
                    .as_ref()
                    .map_or(b.primary.bottom(), |(y, l)| y + l.len() as f32 * 20.0);
                assert!(
                    panel.y + PANEL_PAD_Y + b.height <= panel.bottom() + 0.01,
                    "{id} {mic}: {} in {panel:?}",
                    b.height
                );
                assert!(bottom <= panel.bottom());
                assert!(b.primary.right() <= panel.right() - PANEL_PAD_R + 0.01);
            }
        }
    }

    #[test]
    fn the_review_lesson_says_about_3_min() {
        let mut progress = mid_course();
        progress[0].due_day = 50;
        progress[0].last_day = 40;
        let p = page_with(course(), progress, false, false);
        let m = p.panel("find-c").unwrap();
        assert_eq!(
            minutes_text(&m),
            if m.review {
                "about 3 min"
            } else {
                "about 5 min"
            }
        );
        assert_eq!(minutes_text(&p.panel("quarter").unwrap()), "about 5 min");
    }

    #[test]
    fn both_hands_show_every_rung_and_count_them_all() {
        let p = page();
        let m = p.panel("quarter").unwrap();
        assert!(
            m.strip.caption.contains("Right hand, then left, then both"),
            "{}",
            m.strip.caption
        );
        assert!(m.strip.labels.len() >= 3);
        assert!(
            m.strip
                .labels
                .iter()
                .all(|l| l.starts_with("Step ") || !l.is_empty())
        );
    }

    #[test]
    fn the_share_button_is_only_there_when_the_course_is_shareable() {
        assert!(header_parts(content(1920.0), true).share.is_some());
        assert!(header_parts(content(1920.0), false).share.is_none());
        let p = page();
        let h = header_parts(content(1920.0), true);
        let out = click(&p, &UiState::new(&p), h.share.unwrap(), 1920.0);
        assert!(out.share);
        assert!(click(&p, &UiState::new(&p), h.back, 1920.0).back);
    }

    fn draw_headless(page: &CoursePage, ui: &UiState, kind: ThemeKind, window: f32) -> usize {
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
                    draw(page, ui, content(window));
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
    fn the_page_draws_in_every_theme_at_both_widths() {
        let mid = page();
        let chord = page_with(course(), mid_course(), true, true);
        let fin = finished();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for p in [&mid, &chord, &fin] {
                    assert!(
                        draw_headless(p, &UiState::new(p), kind, w) > 60,
                        "{kind:?} {w}"
                    );
                }
            }
        }
    }

    fn render_png(
        page: &CoursePage,
        ui: &UiState,
        kind: ThemeKind,
        window: f32,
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
                        crate::ui::shell::SidebarItem::Learn,
                        &device,
                        &Default::default(),
                    );
                    draw(page, ui, shell.content);
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::kit::reset();
        image
    }

    /// `COURSE_PNG_DIR=/some/dir cargo test -p neothesia write_course_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_course_pngs() {
        let out = std::env::var_os("COURSE_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set COURSE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let mid = page();
        render_png(&mid, &UiState::new(&mid), ThemeKind::Dark, 1920.0)
            .save(out.join("course-page-dark.png"))
            .unwrap();
        render_png(&mid, &UiState::new(&mid), ThemeKind::Light, 1440.0)
            .save(out.join("course-page-rail-light.png"))
            .unwrap();
        let fin = finished();
        render_png(&fin, &UiState::new(&fin), ThemeKind::Dark, 1920.0)
            .save(out.join("course-page-finished-dark.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let mid = page();
        vec![
            (
                "course-page-130-dark.png",
                render_png(&mid, &UiState::new(&mid), ThemeKind::Dark, 1920.0),
            ),
            (
                "course-page-130-rail-dark.png",
                render_png(&mid, &UiState::new(&mid), ThemeKind::Dark, 1440.0),
            ),
        ]
    }
}
