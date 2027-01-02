//! Song details' painting and widgets. Pure of `Context`: it reads a [`SongDetailsData`],
//! edits the [`PlanState`] and says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{Rgba, TextStyle, radius, size, space};

use super::data::{
    BoardMode, LocalRun, Overflow, PlanState, SPEED_MAX, SPEED_MIN, SPEED_STEP, ScoreLine,
    SongDetailsData, TracksData, bar_at_x, bar_density, best_line, bucket_density, bucketing,
    drag_select, fit_rows, players_line, section_label, selection_columns, snap_to_columns,
};
use super::progress::ProgressView;
use super::progress_card;
use crate::coach::bars::BarMap;
use crate::common::{HandSelection, PlayMode};
use crate::gfx::{
    KeyCode, WHITE, draw_circle, draw_image_cover_corners, draw_rectangle, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_shadow, draw_styled, draw_styled_ellipsized, draw_wrapped,
    drop_parts, text_width, wrap_lines,
};
use crate::scene::leaderboard_panel::{LeaderboardPanel, PanelRow, SIGN_IN_TEXT};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp,
};
use crate::ui::kit::containers::{BAR_GUTTER, scroll_area_on};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, avatar, card_shadow, chip, chip_width, initials, nickname_avatar, paint_card,
    star_rating,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::{CoverState, ImageCache, paint_generated_cover};
use crate::ui::kit::interact::{interact, paint_focus_ring, pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::{ConfirmSpec, MenuItem, MenuSpec, OverlayResult, Overlays};
use crate::ui::kit::segmented::{segmented, segmented_fit, segmented_fit_width, slider};
use crate::ui::kit::{focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, hand_color, theme, theme_kind};
use community_proto::api::Scope;
use midi_file::{Hand, TrackRole};
use neothesia_core::design::studio::ThemeKind;

const BACK_H: f32 = 44.0;
const BACK_GAP: f32 = 12.0;
const MODE_H_MIN: f32 = 112.0;
const MODE_GAP: f32 = 12.0;
const MODE_GAP_RAIL: f32 = 10.0;
const LABEL_H_MIN: f32 = 20.0;
const LABEL_GAP: f32 = 10.0;
const SECTION_GAP: f32 = 24.0;
const HEADING_GAP: f32 = 22.0;
const CONTROLS_H: f32 = 78.0;
const SEG_H: f32 = 48.0;
const CHIP_GAP: f32 = 10.0;
/// The overflow button: the kit's minimum hit area.
const MORE_SIZE: f32 = 44.0;
const LOCK_H: f32 = 24.0;
const LOCK_GAP: f32 = 12.0;
const LOCK_TEXT_X: f32 = 28.0;
/// The section strip: label row, the plot, and the caption row under it.
const STRIP_LABEL_H: f32 = 24.0;
const STRIP_PLOT_H: f32 = 76.0;
const STRIP_GAP: f32 = 10.0;
const STRIP_CAPTION_GAP: f32 = 6.0;
const STRIP_H: f32 = STRIP_LABEL_H + STRIP_GAP + STRIP_PLOT_H + STRIP_CAPTION_GAP + 20.0;

/// What the player chose this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Outcome {
    pub start: bool,
    pub resume: bool,
    pub back: bool,
    pub overflow: Option<Overflow>,
    /// The Leaderboard's All / Following tab the player picked.
    pub board_scope: Option<Scope>,
    /// "Sign in" on the signed-out Leaderboard.
    pub sign_in: bool,
    /// "Step by step": the passage of the Progress tab to practise.
    pub drill: Option<usize>,
    /// A track's hand was chosen, or Reset.
    pub hands: Option<HandChange>,
}

/// What the player asked for on the Tracks card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HandChange {
    /// Give the track (`MidiTrack::track_id`) this role.
    Role(usize, TrackRole),
    /// Back to the detected hands.
    Reset,
}

/// The tabs of the card under Tracks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CardTab {
    #[default]
    Progress,
    /// The leaderboard, or the player's own runs.
    Board,
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct DetailsUi {
    pub overlays: Overlays,
    /// The bar a section drag started on.
    drag_from: Option<u32>,
    pub tab: CardTab,
    /// The passage chosen on the Progress tab.
    pub passage: usize,
}

/// What the Tracks and Progress/Leaderboard cards show.
pub struct SideData {
    pub tracks: TracksData,
    pub board_mode: BoardMode,
    /// The player's best runs, for the local board and the signed-out line.
    pub runs: Vec<LocalRun>,
    /// The ranking, polled by the scene; present with a community server.
    pub panel: Option<LeaderboardPanel>,
    /// The Progress tab, read once when the page opens.
    pub progress: ProgressView,
}

/// What the section strip draws: the notes in each bar, and the bar map for its times.
pub struct SectionData {
    pub density: Vec<f32>,
    pub bars: BarMap,
}

impl SectionData {
    pub fn new(file: &midi_file::MidiFile, bars: BarMap) -> Self {
        Self {
            density: bar_density(file, &bars),
            bars,
        }
    }

    pub fn total(&self) -> u32 {
        self.density.len().max(1) as u32
    }
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("details").with(name)
}

/// An overline label's height at the active text size.
fn label_h() -> f32 {
    LABEL_H_MIN.max(TextStyle::Overline.spec().line_height)
}

const MODE_PAD: f32 = 18.0;

/// A mode card `w` wide is tall enough for its name and the most lines any card's copy needs
/// at the active text size.
fn mode_h(w: f32) -> f32 {
    let lines = MODES
        .iter()
        .map(|(_, _, copy)| {
            wrap_lines(copy, TextStyle::Small, (w - 2.0 * MODE_PAD).max(0.0), None).len()
        })
        .max()
        .unwrap_or(2)
        .max(2);
    let inside = 16.0
        + TextStyle::BodyStrong.spec().line_height
        + 4.0
        + lines as f32 * TextStyle::Small.spec().line_height
        + 14.0;
    MODE_H_MIN.max(inside)
}

/// The Play-mode speed note beside its lock icon, in a row `w` wide: as tall as its lines.
fn lock_h(w: f32) -> f32 {
    let lines = wrap_lines(
        LOCK_COPY,
        TextStyle::Small,
        (w - LOCK_TEXT_X).max(0.0),
        None,
    )
    .len();
    LOCK_H.max(lines as f32 * TextStyle::Small.spec().line_height)
}

/// The mode cards: mode, icon and the copy under the name.
pub const MODES: [(PlayMode, Icon, &str); 3] = [
    (PlayMode::Learn, Icon::Clock, "Waits for you at every note."),
    (PlayMode::Practice, Icon::Keys, "Real time, at any speed."),
    (
        PlayMode::Play,
        Icon::Trophy,
        "Full speed, scored and ranked.",
    ),
];

/// "Play mode runs at full speed so scores are fair. Use Learn to slow down."
pub const LOCK_COPY: &str =
    "Play mode runs at full speed so scores are fair. Use Learn to slow down.";

/// Where everything goes inside the content area.
#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub back: Rect,
    pub cover: Rect,
    /// Overline, title, chips and score line.
    pub info: Rect,
    /// Start, Resume and the summary caption.
    pub actions: Rect,
    pub left_card: Rect,
    /// Room for the Tracks and Leaderboard cards.
    pub right_col: Rect,
    pub heading: Rect,
    pub mode_label: Rect,
    pub modes: [Rect; 3],
    pub hands: Rect,
    pub speed: Rect,
    pub lock: Option<Rect>,
    /// Room for the section strip.
    pub strip: Rect,
}

/// The page layout for `content`. `locked` makes room for the Play-mode speed note;
/// `show_hands` lets the speed slider take the whole row when Hands is hidden.
pub fn layout(content: Rect, rail: bool, locked: bool, show_hands: bool) -> Layout {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let top = content.y + space::PAGE_TOP;
    let (hero_h, hero_gap, actions_w): (f32, f32, f32) = if rail {
        (240.0, 36.0, 240.0)
    } else {
        (300.0, 44.0, 300.0)
    };
    // The Resume button is as wide as its longest label needs.
    let resume = ButtonProps {
        label: "Resume at bar 999",
        size: ButtonSize::Large,
        ..ButtonProps::default()
    };
    let actions_w = actions_w.max(button_width(&resume));
    let card_gap = if rail { 22.0 } else { space::CARD_GAP };

    let back = Rect::new(x - 20.0, top, 160.0, BACK_H);
    let hero_y = back.bottom() + BACK_GAP;
    let cover = Rect::new(x, hero_y, hero_h, hero_h);
    let actions = Rect::new(x + w - actions_w, hero_y, actions_w, hero_h);
    let info_x = cover.right() + hero_gap;
    let info = Rect::new(
        info_x,
        hero_y,
        (actions.x - hero_gap - info_x).max(0.0),
        hero_h,
    );

    let cards_y = hero_y + hero_h + card_gap;
    let cards = Rect::new(
        x,
        cards_y,
        w,
        (content.bottom() - space::PAGE_TOP - cards_y).max(0.0),
    );
    let weights: [f32; 2] = if rail { [1.2, 0.8] } else { [1.15, 0.85] };
    let cols = cards.columns(&weights, card_gap);
    let (left_card, right_col) = (cols[0], cols[1]);

    let inner = left_card.inset(space::CARD_PAD);
    let mut y = inner.y;
    let heading = Rect::new(inner.x, y, inner.w, TextStyle::H2.spec().line_height);
    y = heading.bottom() + HEADING_GAP;
    let mode_label = Rect::new(inner.x, y, inner.w, label_h());
    y = mode_label.bottom() + LABEL_GAP;
    let gap = if rail { MODE_GAP_RAIL } else { MODE_GAP };
    let mode_w = ((inner.w - 2.0 * gap) / 3.0).max(0.0);
    let mode_h = mode_h(mode_w);
    let modes =
        std::array::from_fn(|i| Rect::new(inner.x + i as f32 * (mode_w + gap), y, mode_w, mode_h));
    y += mode_h + SECTION_GAP;
    let col_gap = if rail { 24.0 } else { 28.0 };
    let (hands, speed) = if show_hands {
        let half = ((inner.w - col_gap) / 2.0).max(0.0);
        (
            Rect::new(inner.x, y, half, CONTROLS_H),
            Rect::new(inner.x + half + col_gap, y, half, CONTROLS_H),
        )
    } else {
        (
            Rect::new(inner.x, y, 0.0, 0.0),
            Rect::new(inner.x, y, inner.w, CONTROLS_H),
        )
    };
    y += CONTROLS_H;
    let lock = locked.then(|| {
        let r = Rect::new(inner.x, y + LOCK_GAP, inner.w, lock_h(inner.w));
        y = r.bottom();
        r
    });
    y += SECTION_GAP;
    let strip = Rect::new(
        inner.x,
        y,
        inner.w,
        STRIP_H.min((inner.bottom() - y).max(0.0)),
    );
    Layout {
        back,
        cover,
        info,
        actions,
        left_card,
        right_col,
        heading,
        mode_label,
        modes,
        hands,
        speed,
        lock,
        strip,
    }
}

const TRACK_ROW_H: f32 = 72.0;
const TRACK_GAP: f32 = 10.0;
const CARD_HEAD_GAP: f32 = 16.0;
const MORE_H: f32 = 20.0;
/// The least height the Leaderboard card keeps; the Tracks card shows fewer rows before
/// it takes less.
const BOARD_MIN_H: f32 = 300.0;

/// The room kept under the Tracks card: more with larger text on the narrow layout, so the
/// Progress tab still fits there.
fn board_min_h(rail: bool) -> f32 {
    let larger = (TextStyle::BodyStrong.spec().line_height - 28.0).max(0.0);
    BOARD_MIN_H + if rail { 6.0 * larger } else { 0.0 }
}
const BOARD_ROW_H: f32 = 48.0;
const BOARD_ROW_GAP: f32 = 8.0;
const BOARD_SEP_H: f32 = 16.0;
const BOARD_HEAD_H: f32 = size::HIT_MIN;

/// The two cards of the right column.
#[derive(Clone, Debug, PartialEq)]
pub struct SideLayout {
    pub tracks_card: Rect,
    pub tracks_heading: Rect,
    /// The track rows that fit.
    pub rows: Vec<Rect>,
    /// "+N more tracks", when not every track has a row.
    pub more: Option<Rect>,
    pub board_card: Rect,
}

/// Split the right column into the Tracks card (as tall as its rows need) and the Leaderboard
/// card (the rest). `tracks` is the number of note tracks.
#[cfg(test)]
pub fn side_layout(col: Rect, rail: bool, tracks: usize) -> SideLayout {
    side_layout_with(col, rail, &vec![TRACK_ROW_H; tracks])
}

/// `side_layout` with each track row's own height.
pub fn side_layout_with(col: Rect, rail: bool, row_hs: &[f32]) -> SideLayout {
    split_side(col, rail, row_hs, board_min_h(rail))
}

/// The page's right column. As [`side_layout_with`], but when the track rows do not all fit
/// and the card under them is too low for the Progress chart anyway, that card gives up the
/// room down to what its tabs need without the chart.
pub fn page_side_layout(col: Rect, rail: bool, side: &SideData) -> SideLayout {
    let row_hs = track_heights(col, &side.tracks.rows);
    let sl = side_layout_with(col, rail, &row_hs);
    if sl.more.is_none() {
        return sl;
    }
    let body = board_parts(sl.board_card).1;
    let progress = progress_card::heights(&side.progress, body.w);
    if progress.with_chart.is_some_and(|h| h <= body.h) {
        return sl;
    }
    let least = card_h_for(progress.content).max(board_need_h(side, col.w));
    split_side(col, rail, &row_hs, least.min(board_min_h(rail)))
}

/// The height of the card under Tracks whose body is `body_h` high.
fn card_h_for(body_h: f32) -> f32 {
    2.0 * space::CARD_PAD + BOARD_HEAD_H + 14.0 + body_h
}

/// The height the card under Tracks, `w` wide, needs for its second tab to be usable: one
/// ranking row (the player's own, when ranked) over the player count, the whole signed-out
/// group, or every local run.
fn board_need_h(side: &SideData, w: f32) -> f32 {
    let probe = Rect::new(0.0, 0.0, w, 0.0);
    let body_w = board_parts(probe).1.w;
    match side.board_mode {
        BoardMode::Ranked => {
            let tall = Rect::new(0.0, 0.0, w, 1000.0);
            let (_, list) = scope_parts(tall, side.board_mode.title());
            let footer = TextStyle::Caption.spec().line_height;
            list.y + BOARD_ROW_H + space::S8 + footer + space::CARD_PAD
        }
        BoardMode::SignedOut => card_h_for(signed_out_h(body_w, best_line(&side.runs).is_some())),
        BoardMode::Local => {
            let runs = side.runs.len() as f32;
            card_h_for(if side.runs.is_empty() {
                TextStyle::Body.spec().line_height
            } else {
                runs * BOARD_ROW_H + (runs - 1.0) * BOARD_ROW_GAP
            })
        }
    }
}

/// Split the column, keeping at least `board_min` for the card under Tracks.
fn split_side(col: Rect, rail: bool, row_hs: &[f32], board_min: f32) -> SideLayout {
    let tracks = row_hs.len();
    let gap = if rail { 22.0 } else { space::CARD_GAP };
    let head_h = TextStyle::H2.spec().line_height;
    let fixed = 2.0 * space::CARD_PAD + head_h + CARD_HEAD_GAP;
    let room = (col.h - gap - board_min - fixed).max(0.0);
    let height_of = |k: usize, more: bool| {
        let rows = if k == 0 {
            0.0
        } else {
            row_hs[..k].iter().sum::<f32>() + (k - 1) as f32 * TRACK_GAP
        };
        rows + if more { MORE_H + TRACK_GAP } else { 0.0 }
    };
    let shown = if height_of(tracks, false) <= room {
        tracks
    } else {
        (1..tracks)
            .rev()
            .find(|k| height_of(*k, true) <= room)
            .unwrap_or(1.min(tracks))
    };
    let more = shown < tracks;
    let body_h = if tracks == 0 {
        24.0
    } else {
        height_of(shown, more)
    };
    let tracks_card = Rect::new(col.x, col.y, col.w, (fixed + body_h).min(col.h));
    let inner = tracks_card.inset(space::CARD_PAD);
    let tracks_heading = Rect::new(inner.x, inner.y, inner.w, head_h);
    let mut y = tracks_heading.bottom() + CARD_HEAD_GAP;
    let rows = row_hs[..shown]
        .iter()
        .map(|h| {
            let r = Rect::new(inner.x, y, inner.w, *h);
            y += *h + TRACK_GAP;
            r
        })
        .collect();
    let more = more.then(|| Rect::new(inner.x, y, inner.w, MORE_H));
    let board_y = tracks_card.bottom() + gap;
    let board_card = Rect::new(col.x, board_y, col.w, (col.bottom() - board_y).max(0.0));
    SideLayout {
        tracks_card,
        tracks_heading,
        rows,
        more,
        board_card,
    }
}

fn card_chrome(rect: Rect) {
    paint_card(rect, true);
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

fn paint_cover(rect: Rect, cover: Option<&CoverState>, seed: &str) {
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::HERO, s);
    }
    match cover {
        Some(CoverState::Ready(handle)) => {
            draw_image_cover_corners(
                handle,
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                [radius::HERO; 4],
                WHITE,
            );
        }
        _ => paint_generated_cover(rect, radius::HERO, seed),
    }
}

fn pct(v: f32) -> String {
    format!("{}%", v.round() as u32)
}

/// Draw the page inside `content` and say what the player chose.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    ui: &mut DetailsUi,
    data: &SongDetailsData,
    plan: &mut PlanState,
    section: &SectionData,
    summary: &str,
    back_label: &str,
    overflow: &[Overflow],
    images: &mut ImageCache,
    content: Rect,
    rail: bool,
    side: &mut SideData,
) -> Outcome {
    ui.overlays.handle_escape();
    // Nothing outside the content area gets the pointer (the sidebar owns its own).
    push_pointer_clip(content);
    let l = layout(content, rail, plan.speed_locked(), side.tracks.show_hands());
    let mut out = Outcome::default();

    let back = ButtonProps {
        label: back_label,
        kind: ButtonKind::Ghost,
        size: ButtonSize::Small,
        icon: Some(Icon::Back),
        ..ButtonProps::default()
    };
    let back_rect = Rect::new(l.back.x, l.back.y, button_width(&back), BACK_H);
    out.back = button(id("back"), back_rect, &back).clicked;

    let cover = data.cover_path.as_deref().map(|p| images.request(p));
    paint_cover(l.cover, cover, &data.title);
    info(data, l.info, rail);
    let (start, resume, more) = actions(data, summary, overflow, l.actions, rail);
    out.start = start;
    out.resume = resume;
    if let Some(anchor) = more {
        ui.overlays.open_menu(MenuSpec {
            anchor,
            items: overflow.iter().map(|o| MenuItem::new(o.label())).collect(),
        });
    }

    let weak: Vec<(u32, u32)> = side
        .progress
        .passages()
        .iter()
        .map(|p| (p.section.first_bar, p.section.last_bar))
        .collect();
    how_youll_play(ui, plan, section, &weak, &l);
    let sl = page_side_layout(l.right_col, rail, side);
    out.hands = tracks_card(&sl, ui, plan, &mut side.tracks);
    side_card(sl.board_card, ui, side, &mut out);
    match ui.overlays.draw() {
        Some(OverlayResult::MenuChose(i)) => match overflow.get(i) {
            Some(Overflow::Remove) => ui.overlays.open_confirm(remove_spec(&data.title)),
            item => out.overflow = item.copied(),
        },
        // The only dialog of this page.
        Some(OverlayResult::DialogPrimary) => out.overflow = Some(Overflow::Remove),
        _ => {}
    }
    pop_pointer_clip();
    out
}

fn remove_spec(title: &str) -> ConfirmSpec {
    ConfirmSpec {
        title: format!("Remove \u{201c}{title}\u{201d}?"),
        body: "It leaves this browser. Your progress for it is kept.".to_string(),
        primary: "Remove".to_string(),
        secondary: None,
        danger: true,
        icon: Some(Icon::Trash),
    }
}

// ---------------------------------------------------------------- hero

/// Overline, title, chips and the score line, centred in the hero's height.
fn info(data: &SongDetailsData, area: Rect, rail: bool) {
    let p = theme();
    let gap = if rail { 12.0 } else { 14.0 };
    // The big title when it fits, else the next size down.
    let style = if text_width(&data.title, TextStyle::Display) <= area.w {
        TextStyle::Display
    } else {
        TextStyle::H1
    };
    let title_h = style.spec().line_height;
    let score_h = TextStyle::H2.spec().line_height;
    let has_over = data.overline.is_some();
    let total =
        if has_over { label_h() + gap } else { 0.0 } + title_h + gap + CHIP_H + gap + score_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);
    if let Some(over) = &data.overline {
        draw_styled_ellipsized(
            over,
            area.x,
            y,
            area.w,
            TextStyle::Overline,
            c(p.accent_text),
        );
        y += label_h() + gap;
    }
    draw_styled_ellipsized(&data.title, area.x, y, area.w, style, c(p.text));
    y += title_h + gap;

    let neutral = ChipTone::Neutral;
    let chips = [
        Some((data.difficulty.as_str(), data.difficulty_tone)),
        Some((data.length.as_str(), neutral)),
        Some((data.tracks.as_str(), neutral)),
        data.played.as_deref().map(|t| (t, neutral)),
    ];
    let mut x = area.x;
    for (label, tone) in chips.into_iter().flatten() {
        if x + chip_width(label, false) > area.right() {
            break;
        }
        x += chip((x, y), label, tone, false).w + CHIP_GAP;
    }
    y += CHIP_H + gap;
    score_line(data.score.as_ref(), area.x, y, area.w);
}

fn score_line(score: Option<&ScoreLine>, x: f32, y: f32, w: f32) {
    let p = theme();
    let muted = c(p.text_muted);
    let Some(s) = score else {
        draw_styled_ellipsized("Not played yet", x, y + 4.0, w, TextStyle::Small, muted);
        return;
    };
    let mut cx = x;
    cx += draw_styled(&s.percent, cx, y, TextStyle::H2, c(p.text)) + space::S12 + 2.0;
    let star_size = 22.0;
    star_rating(
        cx,
        y + (TextStyle::H2.spec().line_height - star_size) / 2.0,
        star_size,
        s.stars,
        5,
    );
    cx += 5.0 * star_size + 4.0 * space::S4 + space::S12 + 2.0;
    draw_styled_ellipsized(
        &s.note,
        cx,
        y + 4.0,
        (x + w - cx).max(0.0),
        TextStyle::Small,
        muted,
    );
}

/// Start, Resume and the summary under them, centred in the hero's height.
/// Returns (Start clicked, Resume clicked, the overflow button's rect when it was clicked).
fn actions(
    data: &SongDetailsData,
    summary: &str,
    overflow: &[Overflow],
    area: Rect,
    rail: bool,
) -> (bool, bool, Option<Rect>) {
    let gap = if rail { 10.0 } else { 14.0 };
    let start_h = if rail { 68.0 } else { 72.0 };
    let resume_h = 56.0;
    let caption_h = TextStyle::Caption.spec().line_height;
    let total = start_h
        + gap
        + if data.resume.is_some() {
            resume_h + gap
        } else {
            0.0
        }
        + caption_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    let start = ButtonProps {
        label: "Start",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        icon: Some(Icon::Play),
        ..ButtonProps::default()
    };
    let more_w = if overflow.is_empty() {
        0.0
    } else {
        MORE_SIZE + space::S8
    };
    let started = button(
        id("start"),
        Rect::new(area.x, y, area.w - more_w, start_h),
        &start,
    )
    .clicked;
    let mut more = None;
    if !overflow.is_empty() {
        let rect = Rect::new(
            area.right() - MORE_SIZE,
            y + (start_h - MORE_SIZE) / 2.0,
            MORE_SIZE,
            MORE_SIZE,
        );
        if icon_button(
            id("more"),
            rect,
            Icon::More,
            "More actions",
            ButtonKind::Secondary,
            true,
        )
        .clicked
        {
            more = Some(rect);
        }
    }
    y += start_h + gap;
    let mut resumed = false;
    if let Some(r) = &data.resume {
        let label = format!("Resume at bar {}", r.bar);
        let props = ButtonProps {
            label: &label,
            kind: ButtonKind::Secondary,
            size: ButtonSize::Large,
            ..ButtonProps::default()
        };
        resumed = button(id("resume"), Rect::new(area.x, y, area.w, resume_h), &props).clicked;
        y += resume_h + gap;
    }
    // A summary that is too long loses its last parts, never half a part.
    let text = drop_parts(summary, |t| text_width(t, TextStyle::Caption) <= area.w);
    let text = crate::gfx::ellipsize(&text, TextStyle::Caption, area.w);
    let tw = text_width(&text, TextStyle::Caption);
    draw_styled(
        &text,
        area.x + (area.w - tw) / 2.0,
        y,
        TextStyle::Caption,
        c(theme().text_muted),
    );
    (started, resumed, more)
}

// ---------------------------------------------------------------- how you'll play

fn hands_index(h: HandSelection) -> usize {
    match h {
        HandSelection::Both => 0,
        HandSelection::Left => 1,
        HandSelection::Right => 2,
    }
}

fn hands_of(i: usize) -> HandSelection {
    match i {
        1 => HandSelection::Left,
        2 => HandSelection::Right,
        _ => HandSelection::Both,
    }
}

fn how_youll_play(
    ui: &mut DetailsUi,
    plan: &mut PlanState,
    section: &SectionData,
    weak: &[(u32, u32)],
    l: &Layout,
) {
    let p = theme();
    card_chrome(l.left_card);
    draw_styled_ellipsized(
        "How you'll play",
        l.heading.x,
        l.heading.y,
        l.heading.w,
        TextStyle::H2,
        c(p.text),
    );
    draw_styled(
        "Mode",
        l.mode_label.x,
        l.mode_label.y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    for (i, (mode, icon, copy)) in MODES.iter().enumerate() {
        if mode_card(
            id("mode").with(i),
            l.modes[i],
            *mode,
            *icon,
            copy,
            plan.mode == *mode,
        ) {
            plan.set_mode(*mode);
        }
    }

    if l.hands.w > 0.0 {
        draw_styled(
            "Hands",
            l.hands.x,
            l.hands.y,
            TextStyle::Overline,
            c(p.text_muted),
        );
        let seg = Rect::new(l.hands.x, l.hands.bottom() - SEG_H, l.hands.w, SEG_H);
        let mut idx = hands_index(plan.hands);
        if segmented(id("hands"), seg, &["Both", "Left", "Right"], &mut idx, true).clicked {
            plan.hands = hands_of(idx);
        }
    }

    let locked = plan.speed_locked();
    let mut percent = if locked { 100.0 } else { plan.speed_percent() };
    let moved = slider(
        id("speed"),
        l.speed,
        &mut percent,
        SPEED_MIN..=SPEED_MAX,
        SPEED_STEP,
        "Speed",
        pct,
        !locked,
    )
    .clicked;
    if moved && !locked {
        plan.set_speed_percent(percent);
    }
    if let Some(lock) = l.lock {
        draw_icon(
            Icon::Lock,
            lock.x + 9.0,
            lock.y + LOCK_H / 2.0,
            18.0,
            c(p.text_muted),
        );
        draw_wrapped(
            LOCK_COPY,
            lock.x + LOCK_TEXT_X,
            lock.y,
            lock.w - LOCK_TEXT_X,
            TextStyle::Small,
            c(p.text_muted),
            None,
        );
    }
    section_strip(ui, plan, section, weak, l.strip);
}

// ---------------------------------------------------------------- tracks

/// Left of a row's text.
const TRACK_PAD: f32 = 14.0;
const TRACK_EYE_GAP: f32 = 8.0;
/// Between the text, the eye and the hand button.
const TRACK_COL_GAP: f32 = 8.0;
/// The hand button's width at the normal text size.
const ROLE_W: f32 = 186.0;
const ROLE_PAD: f32 = 14.0;
const ROLE_DOT: f32 = 9.0;
const ROLE_GAP: f32 = 9.0;
const ROLE_CHEVRON: f32 = 14.0;
const STRIP_H_TRACK: f32 = 6.0;

/// The roles the menu offers, in its order.
const ROLES: [TrackRole; 4] = [
    TrackRole::Right,
    TrackRole::Left,
    TrackRole::Both,
    TrackRole::Auto,
];

fn role_label(role: TrackRole) -> &'static str {
    match role {
        TrackRole::Right => "Right hand",
        TrackRole::Left => "Left hand",
        TrackRole::Both => "Both hands",
        TrackRole::Auto => "Plays for you",
    }
}

fn role_color(role: TrackRole) -> Rgba {
    let p = theme();
    match role {
        TrackRole::Right => hand_color(Hand::Right),
        TrackRole::Left => hand_color(Hand::Left),
        TrackRole::Both => p.success,
        TrackRole::Auto => p.text_muted,
    }
}

/// Wide enough for the longest role at the active text size.
fn role_w() -> f32 {
    let widest = ROLES
        .iter()
        .map(|r| text_width(role_label(*r), TextStyle::Small))
        .fold(0.0, f32::max);
    ROLE_W.max(2.0 * ROLE_PAD + ROLE_DOT + 2.0 * ROLE_GAP + ROLE_CHEVRON + widest)
}

/// The width of a row's first line beside the hand button, and beside the eye too on a row
/// that has one. The hand buttons line up at the right edge.
fn track_text_w(w: f32, eye: bool) -> f32 {
    let eye = if eye {
        size::HIT_MIN + TRACK_COL_GAP
    } else {
        0.0
    };
    (w - TRACK_PAD - TRACK_COL_GAP - eye - role_w() - TRACK_EYE_GAP).max(0.0)
}

/// Where a row's hand button and eye go, `y` being their top.
fn track_controls(rect: Rect, y: f32) -> (Rect, Rect) {
    let button = Rect::new(
        rect.right() - TRACK_EYE_GAP - role_w(),
        y,
        role_w(),
        size::HIT_MIN,
    );
    let eye = Rect::new(
        button.x - TRACK_COL_GAP - size::HIT_MIN,
        y,
        size::HIT_MIN,
        size::HIT_MIN,
    );
    (button, eye)
}

/// The width of a line that runs under the button.
fn track_full_w(w: f32) -> f32 {
    (w - 2.0 * TRACK_PAD).max(0.0)
}

/// Whether a row `w` wide shows its name and subtitle whole beside the button and the eye
/// (so the choice does not change with the hands). When it does not, the subtitle and the strip run across the row, under the button.
fn track_stacked(w: f32, row: &super::data::TrackRow) -> bool {
    let beside = track_text_w(w, true);
    text_width(&row.name, TextStyle::BodyStrong) > beside
        || text_width(&row.subtitle(), TextStyle::Caption) > beside
}

/// The lines of the subtitle: one, or more when a stacked row is still too narrow.
fn track_subtitle_lines(w: f32, row: &super::data::TrackRow) -> Vec<String> {
    if !track_stacked(w, row) {
        return vec![row.subtitle()];
    }
    let lines = wrap_lines(&row.subtitle(), TextStyle::Caption, track_full_w(w), None);
    if lines.is_empty() {
        vec![String::new()]
    } else {
        lines
    }
}

/// The heights of the track rows in a column `col` wide.
fn track_heights(col: Rect, rows: &[super::data::TrackRow]) -> Vec<f32> {
    let w = (col.w - 2.0 * space::CARD_PAD).max(0.0);
    let name_h = TextStyle::BodyStrong.spec().line_height;
    let cap_h = TextStyle::Caption.spec().line_height;
    rows.iter()
        .map(|row| {
            let cap = track_subtitle_lines(w, row).len() as f32 * cap_h;
            let needed = if track_stacked(w, row) {
                name_h.max(size::HIT_MIN) + cap + STRIP_H_TRACK + 2.0
            } else {
                8.0 + name_h + cap + 2.0 + STRIP_H_TRACK + 8.0
            };
            TRACK_ROW_H.max(needed)
        })
        .collect()
}

/// Where the notes of a track are over the song, on a faint line.
fn track_strip(rect: Rect, spans: &[(f32, f32)], color: crate::gfx::Color) {
    draw_rectangle(rect.x, rect.y + 2.0, rect.w, 2.0, c(theme().border));
    for (from, to) in spans {
        let x = rect.x + from * rect.w;
        draw_rectangle(x, rect.y, ((to - from) * rect.w).max(2.0), rect.h, color);
    }
}

/// The button that names a track's hand. Returns true when clicked.
fn role_button(wid: WidgetId, rect: Rect, role: TrackRole, open: bool) -> bool {
    let p = theme();
    let res = interact(wid, rect, true, true);
    let fill = if open {
        c(p.accent_soft)
    } else {
        lerp(c(p.surface_raised), c(p.surface_hover), res.visual.hover)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, fill);
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        1.0,
        c(p.border),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    let mid = rect.y + rect.h / 2.0;
    draw_circle(
        rect.x + ROLE_PAD + ROLE_DOT / 2.0,
        mid,
        ROLE_DOT / 2.0,
        c(role_color(role)),
    );
    let text_x = rect.x + ROLE_PAD + ROLE_DOT + ROLE_GAP;
    draw_styled_ellipsized(
        role_label(role),
        text_x,
        mid - TextStyle::Small.spec().line_height / 2.0,
        (rect.right() - ROLE_PAD - ROLE_CHEVRON - ROLE_GAP - text_x).max(0.0),
        TextStyle::Small,
        c(p.text),
    );
    draw_icon(
        Icon::ChevronDown,
        rect.right() - ROLE_PAD - ROLE_CHEVRON / 2.0,
        mid,
        ROLE_CHEVRON,
        c(p.text_muted),
    );
    res.clicked
}

/// A row of the Tracks card: name, subtitle and strip, the hand button, the visibility toggle.
/// Returns the role chosen in its menu.
fn track_row(
    rect: Rect,
    wid: WidgetId,
    overlays: &mut Overlays,
    row: &mut super::data::TrackRow,
    role: TrackRole,
    only_hand: bool,
    you_play: bool,
) -> Option<TrackRole> {
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_raised),
    );
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            1.0,
            c(p.border),
        );
    }
    let name_h = TextStyle::BodyStrong.spec().line_height;
    let cap_h = TextStyle::Caption.spec().line_height;
    let stacked = track_stacked(rect.w, row);
    let lines = track_subtitle_lines(rect.w, row);
    let head_h = name_h.max(size::HIT_MIN);
    // The button and the eye: centred, or beside the name when the text runs under them.
    let control_y = if stacked {
        rect.y + 1.0
    } else {
        rect.y + (rect.h - size::HIT_MIN) / 2.0
    };
    let (button, eye) = track_controls(rect, control_y);
    let text_x = rect.x + TRACK_PAD;
    let name_w = track_text_w(rect.w, !you_play);
    let (name_y, sub_y, line_w) = if stacked {
        (
            rect.y + 1.0 + (head_h - name_h) / 2.0,
            rect.y + head_h,
            track_full_w(rect.w),
        )
    } else {
        let top = rect.y + (rect.h - name_h - cap_h - 2.0 - STRIP_H_TRACK) / 2.0;
        (top, top + name_h, name_w)
    };
    let name_color = if row.visible {
        c(p.text)
    } else {
        c(p.text_muted)
    };
    draw_styled_ellipsized(
        &row.name,
        text_x,
        name_y,
        name_w,
        TextStyle::BodyStrong,
        name_color,
    );
    for (i, line) in lines.iter().enumerate() {
        draw_styled_ellipsized(
            line,
            text_x,
            sub_y + i as f32 * cap_h,
            line_w,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    let strip_y = sub_y + lines.len() as f32 * cap_h + if stacked { 0.0 } else { 2.0 };
    track_strip(
        Rect::new(text_x, strip_y, line_w, STRIP_H_TRACK),
        &row.spans,
        c(role_color(role)),
    );

    let mut chosen = None;
    if row.drums {
        // Never the player's: nothing to choose.
        let label = role_label(TrackRole::Auto);
        draw_styled_ellipsized(
            label,
            button.x + ROLE_PAD,
            button.y + (button.h - TextStyle::Small.spec().line_height) / 2.0,
            (button.w - ROLE_PAD).max(0.0),
            TextStyle::Small,
            c(p.text_muted),
        );
    } else {
        let id = wid.with("role");
        let at = ROLES.iter().position(|r| *r == role).unwrap_or(0);
        if role_button(id, button, role, overlays.is_open_for(id)) && !overlays.is_open_for(id) {
            let items = ROLES
                .iter()
                .map(|r| {
                    let item = MenuItem::new(role_label(*r))
                        .dot(role_color(*r))
                        .checked(*r == role);
                    if *r == TrackRole::Auto && only_hand {
                        item.disabled()
                    } else {
                        item
                    }
                })
                .collect();
            overlays.open_owned_menu(
                id,
                MenuSpec {
                    anchor: button,
                    items,
                },
                at,
            );
        }
        chosen = overlays
            .take_chosen(id)
            .and_then(|k| ROLES.get(k).copied())
            .filter(|r| *r != role);
    }

    let (icon, tip) = if row.visible {
        (Icon::Eye, format!("Hide {}", row.name))
    } else {
        (Icon::EyeOff, format!("Show {}", row.name))
    };
    // Only a track that plays for you can be hidden: a "You play" row has no eye.
    if !you_play && icon_button(wid.with("eye"), eye, icon, &tip, ButtonKind::Ghost, true).clicked {
        row.visible = !row.visible;
    }
    chosen
}

/// The words at the right of the card's title, and the Reset link once hands were changed.
/// Returns true when Reset was clicked.
fn hands_note(heading: Rect, changed: bool) -> bool {
    let p = theme();
    let style = TextStyle::Caption;
    let y = heading.y + (heading.h - style.spec().line_height) / 2.0;
    let text = if changed {
        "Changed by you"
    } else {
        "Hands found automatically"
    };
    let mut right = heading.right();
    let mut reset = false;
    if changed {
        let w = text_width("Reset", style);
        let hit = Rect::new(
            right - w - 16.0,
            heading.y + (heading.h - size::HIT_MIN) / 2.0,
            w + 16.0,
            size::HIT_MIN,
        );
        let res = interact(id("hands-reset"), hit, true, true);
        let color = if res.hovered {
            c(p.text)
        } else {
            c(p.accent_text)
        };
        draw_styled("Reset", right - w, y, style, color);
        if res.visual.focused {
            paint_focus_ring(
                Rect::new(right - w - 4.0, y, w + 8.0, style.spec().line_height),
                radius::CHIP,
                c(p.surface),
            );
        }
        reset = res.clicked;
        right -= w + space::S16;
    }
    let tw = text_width(text, style);
    draw_styled(text, right - tw, y, style, c(p.text_muted));
    reset
}

fn tracks_card(
    sl: &SideLayout,
    ui: &mut DetailsUi,
    plan: &PlanState,
    tracks: &mut TracksData,
) -> Option<HandChange> {
    let p = theme();
    card_chrome(sl.tracks_card);
    let h = sl.tracks_heading;
    draw_styled("Tracks", h.x, h.y, TextStyle::H2, c(p.text));
    if tracks.rows.is_empty() {
        draw_styled(
            "No notes in this song.",
            h.x,
            h.bottom() + CARD_HEAD_GAP,
            TextStyle::Small,
            c(p.text_muted),
        );
        return None;
    }
    let mut change = None;
    if tracks.rows.iter().any(|r| !r.drums) && hands_note(h, tracks.changed()) {
        change = Some(HandChange::Reset);
    }
    let first = *sl.rows.first()?;
    let row = |i: usize, rect: Rect, ui: &mut DetailsUi, tracks: &mut TracksData| {
        let track_id = tracks.rows[i].track_id;
        let role = tracks.hands.role(track_id);
        let only_hand = tracks.only_hand_track(track_id);
        let you_play = tracks.you_play(track_id, plan.hands);
        track_row(
            rect,
            id("track").with(i),
            &mut ui.overlays,
            &mut tracks.rows[i],
            role,
            only_hand,
            you_play,
        )
        .map(|role| HandChange::Role(track_id, role))
    };
    let Some(more) = sl.more else {
        for (i, rect) in sl.rows.iter().enumerate() {
            change = row(i, *rect, ui, tracks).or(change);
        }
        return change;
    };
    // Too many to fit: the rows scroll. No edge fade, which would wash out a whole row in a
    // viewport this short; the line under them says there are more.
    let view = Rect::new(first.x, first.y, first.w, more.y - TRACK_GAP - first.y);
    let narrow = Rect::new(0.0, 0.0, view.w - BAR_GUTTER + 2.0 * space::CARD_PAD, 0.0);
    let heights = track_heights(narrow, &tracks.rows);
    let content_h = heights.iter().sum::<f32>() + (heights.len() - 1) as f32 * TRACK_GAP;
    let no_fade = p.surface.alpha(0);
    scroll_area_on(id("tracks-scroll"), view, content_h, no_fade, |content| {
        let mut y = content.y;
        for (i, height) in heights.iter().enumerate() {
            let rect = Rect::new(content.x, y, content.w, *height);
            y += height + TRACK_GAP;
            if rect.bottom() >= view.y && rect.y <= view.bottom() {
                change = row(i, rect, ui, tracks).or(change);
            }
        }
    });
    let hidden = tracks.rows.len() - sl.rows.len();
    let text = format!(
        "+{hidden} more {}: scroll",
        if hidden == 1 { "track" } else { "tracks" }
    );
    draw_styled(&text, more.x, more.y, TextStyle::Caption, c(p.text_muted));
    change
}

// ---------------------------------------------------------------- leaderboard

/// One line of the board: rank, avatar (ranked board only), name, stars and the value.
#[allow(clippy::too_many_arguments)]
fn board_row(
    rect: Rect,
    rank: &str,
    avatar_for: Option<&str>,
    name: &str,
    stars: u8,
    value: &str,
    me: bool,
) {
    let p = theme();
    if me {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CHIP + 2.0,
            c(p.accent_soft),
        );
    }
    let top = |style: TextStyle| rect.y + (rect.h - style.spec().line_height) / 2.0;
    let rank_style = TextStyle::BodyStrong;
    let rank_color = if me {
        c(p.accent_text)
    } else {
        c(p.text_muted)
    };
    let mut x = rect.x + 12.0;
    draw_styled(rank, x, top(rank_style), rank_style, rank_color);
    x += 40.0;
    if let Some(who) = avatar_for {
        let d = 44.0;
        let (cx, cy) = (x + d / 2.0, rect.y + rect.h / 2.0);
        if me {
            avatar(cx, cy, d, &initials(who), 0, None);
        } else {
            nickname_avatar(cx, cy, d, who, None);
        }
        x += d + 12.0;
    }
    let value_w = 64.0;
    let star_size = 15.0;
    let stars_w = 5.0 * star_size + 4.0 * space::S4;
    let value_x = rect.right() - 12.0 - value_w;
    let stars_x = value_x - 14.0 - stars_w;
    let name_style = if me {
        TextStyle::BodyStrong
    } else {
        TextStyle::Body
    };
    draw_styled_ellipsized(
        name,
        x,
        top(name_style),
        (stars_x - 14.0 - x).max(0.0),
        name_style,
        c(p.text),
    );
    star_rating(
        stars_x,
        rect.y + (rect.h - star_size) / 2.0,
        star_size,
        stars.min(5),
        5,
    );
    let vw = text_width(value, TextStyle::BodyStrong);
    draw_styled(
        value,
        value_x + value_w - vw,
        top(TextStyle::BodyStrong),
        TextStyle::BodyStrong,
        c(p.text),
    );
}

/// `text` wrapped to `area`'s width, each line centred, from `y`.
fn centred_wrapped(text: &str, area: Rect, y: f32, style: TextStyle, color: crate::gfx::Color) {
    for (i, line) in wrap_lines(text, style, area.w, None).iter().enumerate() {
        let w = text_width(line, style);
        draw_styled(
            line,
            area.x + (area.w - w) / 2.0,
            y + i as f32 * style.spec().line_height,
            style,
            color,
        );
    }
}

fn centred_line(text: &str, area: Rect, y: f32, style: TextStyle, color: crate::gfx::Color) {
    let shown = crate::gfx::ellipsize(text, style, area.w);
    let w = text_width(&shown, style);
    draw_styled(&shown, area.x + (area.w - w) / 2.0, y, style, color);
}

/// The card's header row and the body under it.
fn board_parts(card: Rect) -> (Rect, Rect) {
    let inner = card.inset(space::CARD_PAD);
    let head = Rect::new(inner.x, inner.y, inner.w, BOARD_HEAD_H);
    let body = Rect::new(
        inner.x,
        head.bottom() + 14.0,
        inner.w,
        (inner.bottom() - head.bottom() - 14.0).max(0.0),
    );
    (head, body)
}

const SCOPE_OPTIONS: [&str; 2] = ["All", "Following"];

/// The two tabs, at the left of the header.
fn tabs_rect(head: Rect, board_title: &str) -> Rect {
    let w = segmented_fit_width(&["Progress", board_title], true).min(head.w);
    Rect::new(head.x, head.y, w, BOARD_HEAD_H)
}

/// The All / Following control and the board under it. The control sits at the right of the
/// header, or on a row of its own when it does not fit beside the tabs.
fn scope_parts(card: Rect, board_title: &str) -> (Rect, Rect) {
    let (head, body) = board_parts(card);
    let sw = segmented_fit_width(&SCOPE_OPTIONS, true).min(head.w);
    if tabs_rect(head, board_title).w + space::S12 + sw <= head.w {
        return (Rect::new(head.right() - sw, head.y, sw, BOARD_HEAD_H), body);
    }
    let scope = Rect::new(head.x, head.bottom() + space::S8, sw, BOARD_HEAD_H);
    let y = scope.bottom() + 14.0;
    let bottom = body.bottom();
    (scope, Rect::new(body.x, y, body.w, (bottom - y).max(0.0)))
}

const SIGN_IN_ICON: f32 = 40.0;

fn sign_in_title_h(w: f32) -> f32 {
    wrap_lines(SIGN_IN_TEXT, TextStyle::BodyStrong, w, None).len() as f32
        * TextStyle::BodyStrong.spec().line_height
}

fn best_line_h(has_best: bool) -> f32 {
    if has_best {
        6.0 + TextStyle::Small.spec().line_height
    } else {
        0.0
    }
}

/// The height of the signed-out group in a body `w` wide.
fn signed_out_h(w: f32, has_best: bool) -> f32 {
    SIGN_IN_ICON
        + 12.0
        + sign_in_title_h(w)
        + best_line_h(has_best)
        + 16.0
        + ButtonSize::Medium.height()
}

/// The signed-out group's pieces: trophy centre y, title y, best-line y, the Sign in button.
fn signed_out_parts(body: Rect, has_best: bool) -> (f32, f32, f32, Rect) {
    let icon = SIGN_IN_ICON;
    let title_h = sign_in_title_h(body.w);
    let best_h = best_line_h(has_best);
    let top = body.y + ((body.h - signed_out_h(body.w, has_best)) / 2.0).max(0.0);
    let title_y = top + icon + 12.0;
    let best_y = title_y + title_h + 6.0;
    let button_y = title_y + title_h + best_h + 16.0;
    let props = ButtonProps {
        label: "Sign in",
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    };
    let bw = button_width(&props);
    (
        top + icon / 2.0,
        title_y,
        best_y,
        Rect::new(
            body.x + (body.w - bw) / 2.0,
            button_y,
            bw,
            ButtonSize::Medium.height(),
        ),
    )
}

/// The card under Tracks: the Progress tab and the board.
fn side_card(card: Rect, ui: &mut DetailsUi, side: &mut SideData, out: &mut Outcome) {
    let p = theme();
    card_chrome(card);
    if card.inset(space::CARD_PAD).h <= 0.0 {
        return;
    }
    let (head, body) = board_parts(card);
    let title = side.board_mode.title();
    let tabs = tabs_rect(head, title);
    let mut idx = usize::from(ui.tab == CardTab::Board);
    if segmented_fit(
        id("card-tab"),
        tabs,
        &["Progress", title],
        &mut idx,
        true,
        true,
    )
    .clicked
    {
        ui.tab = if idx == 1 {
            CardTab::Board
        } else {
            CardTab::Progress
        };
    }
    if ui.tab == CardTab::Board {
        board_card(card, side, out);
        return;
    }
    let caption = progress_card::CHART_CAPTION;
    let cw = text_width(caption, TextStyle::Caption);
    let locked = matches!(side.progress, ProgressView::Locked { .. });
    if !locked && cw <= head.w - tabs.w - space::S12 {
        draw_styled(
            caption,
            head.right() - cw,
            head.y + (head.h - TextStyle::Caption.spec().line_height) / 2.0,
            TextStyle::Caption,
            c(p.text_muted),
        );
    }
    out.drill = progress_card::paint(&side.progress, &mut ui.passage, body);
}

/// The Leaderboard or the player's own runs, under the tabs.
fn board_card(card: Rect, side: &mut SideData, out: &mut Outcome) {
    let p = theme();
    let inner = card.inset(space::CARD_PAD);
    let mode = side.board_mode;
    let (_, body) = board_parts(card);

    match mode {
        BoardMode::Ranked => {
            let Some(panel) = side.panel.as_ref() else {
                return;
            };
            let (scope, body) = scope_parts(card, mode.title());
            let mut idx = usize::from(panel.scope == Scope::Following);
            if segmented_fit(
                id("board-scope"),
                scope,
                &SCOPE_OPTIONS,
                &mut idx,
                true,
                true,
            )
            .clicked
            {
                out.board_scope = Some(if idx == 1 {
                    Scope::Following
                } else {
                    Scope::All
                });
            }
            let footer_h = TextStyle::Caption.spec().line_height;
            let list = Rect::new(
                body.x,
                body.y,
                body.w,
                (body.h - footer_h - space::S8).max(0.0),
            );
            if let Some(msg) = panel.message() {
                let y = list.y + (list.h - TextStyle::Body.spec().line_height).max(0.0) / 2.0;
                centred_line(&msg, list, y, TextStyle::Body, c(p.text_muted));
            } else {
                let mut y = list.y;
                for row in fit_rows(
                    &panel.rows(),
                    list.h,
                    BOARD_ROW_H,
                    BOARD_SEP_H,
                    BOARD_ROW_GAP,
                ) {
                    match row {
                        PanelRow::Separator => {
                            draw_rounded_rectangle(
                                list.x,
                                y + BOARD_SEP_H / 2.0 - 1.0,
                                list.w,
                                2.0,
                                1.0,
                                c(p.border),
                            );
                            y += BOARD_SEP_H + BOARD_ROW_GAP;
                            continue;
                        }
                        PanelRow::Entry { entry, me } => {
                            let rect = Rect::new(list.x, y, list.w, BOARD_ROW_H);
                            let value = format!("{:.0}%", entry.accuracy * 100.0);
                            board_row(
                                rect,
                                &entry.rank.to_string(),
                                Some(&entry.nickname),
                                &entry.nickname,
                                entry.stars,
                                &value,
                                me,
                            );
                        }
                    }
                    y += BOARD_ROW_H + BOARD_ROW_GAP;
                }
            }
            if let Some(n) = panel.total_players() {
                let y = inner.bottom() - footer_h;
                draw_styled(
                    &players_line(n),
                    inner.x,
                    y,
                    TextStyle::Caption,
                    c(p.text_muted),
                );
            }
        }
        BoardMode::SignedOut => {
            let best = best_line(&side.runs);
            let (icon_y, title_y, best_y, button_rect) = signed_out_parts(body, best.is_some());
            draw_icon(
                Icon::Trophy,
                body.x + body.w / 2.0,
                icon_y,
                40.0,
                c(p.text_muted),
            );
            centred_wrapped(
                SIGN_IN_TEXT,
                body,
                title_y,
                TextStyle::BodyStrong,
                c(p.text),
            );
            if let Some(b) = best {
                centred_line(&b, body, best_y, TextStyle::Small, c(p.text_muted));
            }
            let props = ButtonProps {
                label: "Sign in",
                kind: ButtonKind::Secondary,
                size: ButtonSize::Medium,
                ..ButtonProps::default()
            };
            if button(id("sign-in"), button_rect, &props).clicked {
                out.sign_in = true;
            }
        }
        BoardMode::Local => {
            if side.runs.is_empty() {
                let y = body.y + (body.h - TextStyle::Body.spec().line_height).max(0.0) / 2.0;
                centred_line("No runs yet", body, y, TextStyle::Body, c(p.text_muted));
                return;
            }
            let mut y = body.y;
            for (i, run) in side.runs.iter().enumerate() {
                let rect = Rect::new(body.x, y, body.w, BOARD_ROW_H);
                board_row(
                    rect,
                    &format!("{}", i + 1),
                    None,
                    &run.date,
                    run.stars,
                    &run.percent,
                    i == 0,
                );
                y += BOARD_ROW_H + BOARD_ROW_GAP;
            }
        }
    }
}

// ---------------------------------------------------------------- practice a section

/// Where the strip's parts go inside its rect.
struct StripRects {
    label: Rect,
    /// The rounded box.
    plot: Rect,
    /// Where the bars are drawn and where the pointer maps to a bar.
    bars: Rect,
    caption: Rect,
}

fn strip_rects(strip: Rect) -> StripRects {
    let label = Rect::new(strip.x, strip.y, strip.w, STRIP_LABEL_H);
    let plot = Rect::new(strip.x, label.bottom() + STRIP_GAP, strip.w, STRIP_PLOT_H);
    let bars = Rect::new(
        plot.x + 12.0,
        plot.y + 10.0,
        (plot.w - 24.0).max(0.0),
        (plot.h - 20.0).max(0.0),
    );
    let caption = Rect::new(strip.x, plot.bottom() + STRIP_CAPTION_GAP, strip.w, 20.0);
    StripRects {
        label,
        plot,
        bars,
        caption,
    }
}

/// The x range a selection covers inside `bars`: the columns it touches, bucketed exactly
/// as the bars are, so the outline always wraps the highlighted columns.
fn selection_x(sel: (u32, u32), bars: Rect, total: u32) -> (f32, f32) {
    let (_, cols) = bucketing(total);
    let (first, last) = selection_columns(sel, total);
    let col_w = bars.w / cols as f32;
    (
        bars.x + first as f32 * col_w,
        bars.x + (last + 1) as f32 * col_w,
    )
}

/// The label over the strip. Play mode runs no loop, so it reads "Whole song" there even
/// though the chosen section is kept for when the player switches back.
fn strip_label(plan: &PlanState, section: &SectionData) -> String {
    let sel = plan.loop_bars.filter(|_| plan.mode != PlayMode::Play);
    section_label(
        sel.map(|(a, b)| drag_select(a, b, section.total())),
        &section.bars,
    )
}

/// Whether column `i` (of `per` bars) holds a bar of one of the `weak` passages.
fn column_is_weak(i: usize, per: u32, weak: &[(u32, u32)]) -> bool {
    let (from, to) = (i as u32 * per + 1, (i as u32 + 1) * per);
    weak.iter().any(|&(a, b)| a <= to && b >= from)
}

fn paint_strip(
    plan: &PlanState,
    section: &SectionData,
    weak: &[(u32, u32)],
    r: &StripRects,
    dim: bool,
    focused: bool,
) {
    let p = theme();
    let total = section.total();
    // A dimmed strip (Play mode) shows no section: nothing loops there.
    let sel = plan
        .loop_bars
        .filter(|_| !dim)
        .map(|(a, b)| drag_select(a, b, total));
    let fade = |mut col: crate::gfx::Color| {
        if dim {
            col.a *= 0.45;
        }
        col
    };
    draw_rounded_rectangle(
        r.plot.x,
        r.plot.y,
        r.plot.w,
        r.plot.h,
        radius::CONTROL,
        fade(c(p.bg)),
    );
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            r.plot.x,
            r.plot.y,
            r.plot.w,
            r.plot.h,
            radius::CONTROL,
            1.0,
            fade(c(p.border)),
        );
    }
    let sel_x = sel.map(|s| selection_x(s, r.bars, total));
    if let Some((x0, x1)) = sel_x {
        let mut tint = c(p.accent);
        tint.a = 0.12;
        draw_rounded_rectangle(
            x0,
            r.plot.y + 4.0,
            x1 - x0,
            r.plot.h - 8.0,
            radius::CHIP,
            fade(tint),
        );
    }

    let (per, cols) = bucketing(total);
    let col_range = sel.map(|s| selection_columns(s, total));
    let heights = bucket_density(&section.density, per);
    let col_w = r.bars.w / cols as f32;
    let gap = if col_w >= 6.0 { 3.0 } else { 1.0 };
    for (i, h) in heights.iter().enumerate() {
        let inside = col_range.is_some_and(|(a, b)| (a..=b).contains(&(i as u32)));
        let color = if inside {
            c(p.accent)
        } else if column_is_weak(i, per, weak) {
            c(p.danger)
        } else {
            lerp(c(p.bg), c(p.text_muted), 0.55)
        };
        let bar_h = (h.clamp(0.0, 1.0) * r.bars.h).max(4.0);
        let x = r.bars.x + i as f32 * col_w;
        draw_rounded_rectangle(
            x,
            r.bars.bottom() - bar_h,
            (col_w - gap).max(1.0),
            bar_h,
            2.0,
            fade(color),
        );
    }
    if let Some((x0, x1)) = sel_x {
        draw_rounded_rectangle_lines(
            x0,
            r.plot.y + 4.0,
            x1 - x0,
            r.plot.h - 8.0,
            radius::CHIP,
            2.0,
            fade(c(p.accent)),
        );
    }
    if focused {
        paint_focus_ring(r.plot, radius::CONTROL, c(p.surface));
    }
}

/// "Practice a section": label and Clear link, the bar strip and its caption. Drag to pick
/// bars; with the strip focused, Shift+Left/Right extend the section and Escape clears it.
fn section_strip(
    ui: &mut DetailsUi,
    plan: &mut PlanState,
    section: &SectionData,
    weak: &[(u32, u32)],
    strip: Rect,
) {
    if strip.w <= 0.0 || strip.h < STRIP_H {
        return;
    }
    let p = theme();
    let r = strip_rects(strip);
    let total = section.total();
    let enabled = plan.mode != PlayMode::Play;
    let sid = id("section");

    // Label row: "Practice a section" left, the section and a Clear link right.
    draw_styled(
        "Practice a section",
        r.label.x,
        r.label.y,
        TextStyle::Overline,
        c(p.text_muted),
    );
    let sel = plan
        .loop_bars
        .filter(|_| enabled)
        .map(|(a, b)| drag_select(a, b, total));
    let text = strip_label(plan, section);
    let style = TextStyle::Small;
    let line_h = style.spec().line_height;
    let text_y = r.label.y + (r.label.h - line_h) / 2.0;
    let clear_w = text_width("Clear", style);
    let show_clear = sel.is_some() && enabled;
    let link_gap = 14.0;
    let mut right = r.label.right();
    if show_clear {
        let hit = Rect::new(
            right - clear_w - 16.0,
            r.label.y + (r.label.h - size::HIT_MIN) / 2.0,
            clear_w + 16.0,
            size::HIT_MIN,
        );
        let res = interact(sid.with("clear"), hit, true, true);
        let color = if res.hovered {
            c(p.accent_hover)
        } else {
            c(p.accent_text)
        };
        draw_styled("Clear", right - clear_w, text_y, style, color);
        if res.visual.focused {
            paint_focus_ring(
                Rect::new(right - clear_w - 4.0, text_y, clear_w + 8.0, line_h),
                radius::CHIP,
                c(p.surface),
            );
        }
        if res.clicked {
            plan.loop_bars = None;
        }
        right -= clear_w + link_gap;
    }
    let label_color = if sel.is_some() && enabled {
        c(p.text)
    } else {
        c(p.text_muted)
    };
    let shown = crate::gfx::ellipsize(&text, style, (right - r.label.x - 220.0).max(0.0));
    draw_styled(
        &shown,
        right - text_width(&shown, style),
        text_y,
        style,
        label_color,
    );

    // The plot: pointer drag.
    let res = interact(sid, r.plot, enabled, true);
    let inp = input::input();
    if enabled {
        if res.hovered && inp.primary_pressed && r.bars.w > 0.0 {
            ui.drag_from = Some(bar_at_x(inp.pointer.0, r.bars, total));
        }
        if let Some(from) = ui.drag_from {
            if inp.primary_down || inp.primary_pressed {
                crate::ui::kit::interact::claim_drag(sid);
                let now = bar_at_x(inp.pointer.0, r.bars, total);
                plan.loop_bars = Some(drag_select(from, now, total));
            }
            // A window that lost focus never sends the release.
            if !inp.primary_down || inp.focus_lost {
                ui.drag_from = None;
            }
        }
    } else {
        ui.drag_from = None;
    }
    // Keyboard: Shift+Arrows extend, Escape clears. Claimed, so focus does not move and the
    // global Back does not fire.
    if enabled && res.focused {
        if inp.shift {
            focus::claim_keys(sid, &[KeyCode::Left, KeyCode::Right]);
            if focus::consume(KeyCode::Left) {
                plan.extend_selection(-1, total);
            }
            if focus::consume(KeyCode::Right) {
                plan.extend_selection(1, total);
            }
        }
        if plan.loop_bars.is_some() {
            focus::claim_keys(sid, &[KeyCode::Escape]);
            if focus::consume(KeyCode::Escape) {
                plan.loop_bars = None;
            }
        }
    }
    // Whole columns: what is shown is what loops.
    if enabled {
        plan.loop_bars = plan
            .loop_bars
            .map(|s| snap_to_columns(drag_select(s.0, s.1, total), total));
    }
    paint_strip(plan, section, weak, &r, !enabled, res.visual.focused);

    // Captions under the plot.
    let muted = c(p.text_muted);
    let cap = TextStyle::Caption;
    let (left, mid, end) = (
        "Bar 1".to_string(),
        centre_caption(enabled),
        format!("Bar {total}"),
    );
    draw_styled(&left, r.caption.x, r.caption.y, cap, muted);
    let ew = text_width(&end, cap);
    draw_styled(&end, r.caption.right() - ew, r.caption.y, cap, muted);
    let room = (r.caption.w - text_width(&left, cap) - ew - 2.0 * space::S16).max(0.0);
    let (per, cols) = bucketing(total);
    let has_weak = (0..cols as usize).any(|i| column_is_weak(i, per, weak));
    let square = 8.0;
    let weak_w = square + space::S8 + text_width(WEAK_CAPTION, cap);
    if enabled && has_weak && weak_w <= room {
        let x = r.caption.x + (r.caption.w - weak_w) / 2.0;
        draw_rounded_rectangle(
            x,
            r.caption.y + (cap.spec().line_height - square) / 2.0,
            square,
            square,
            2.0,
            c(p.danger),
        );
        draw_styled(
            WEAK_CAPTION,
            x + square + space::S8,
            r.caption.y,
            cap,
            muted,
        );
        return;
    }
    let mid = crate::gfx::ellipsize(mid, cap, room);
    let mw = text_width(&mid, cap);
    draw_styled(
        &mid,
        r.caption.x + (r.caption.w - mw) / 2.0,
        r.caption.y,
        cap,
        muted,
    );
}

/// The strip's caption when it marks the weak passages.
const WEAK_CAPTION: &str = "Red bars are the ones you miss most. Drag to loop.";

fn centre_caption(enabled: bool) -> &'static str {
    if enabled {
        "Drag to pick bars. Loops until you stop."
    } else {
        "Loops are off in Play mode."
    }
}

/// One mode choice. Returns whether it was clicked.
fn mode_card(
    wid: WidgetId,
    rect: Rect,
    mode: PlayMode,
    icon: Icon,
    copy: &str,
    selected: bool,
) -> bool {
    let p = theme();
    let res = interact(wid, rect, true, true);
    let hover = res.visual.hover.clamp(0.0, 1.0);
    let base = if selected {
        c(p.accent_soft)
    } else {
        lerp(c(p.surface_raised), c(p.surface_hover), hover)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, base);
    if selected {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            2.0,
            c(p.accent),
        );
    } else if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            1.0,
            c(p.border),
        );
    }
    let pad = MODE_PAD;
    let head_h = TextStyle::BodyStrong.spec().line_height;
    let y = rect.y + 16.0;
    draw_icon(
        icon,
        rect.x + pad + 11.0,
        y + head_h / 2.0,
        22.0,
        if selected {
            c(p.accent_text)
        } else {
            c(p.text)
        },
    );
    draw_styled_ellipsized(
        mode.label(),
        rect.x + pad + 32.0,
        y,
        (rect.w - 2.0 * pad - 32.0).max(0.0),
        TextStyle::BodyStrong,
        c(p.text),
    );
    let desc = if selected { c(p.text) } else { c(p.text_muted) };
    draw_wrapped(
        copy,
        rect.x + pad,
        y + head_h + 4.0,
        (rect.w - 2.0 * pad).max(0.0),
        TextStyle::Small,
        desc,
        None,
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    res.clicked
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::coach::bars::BarMap;
    use crate::common::PlayMode;
    use crate::gfx::KeyCode;
    use crate::progress::store::ResumeRecord;
    use crate::scene::song_details::data::SongDetailsData;
    use crate::scene::song_details::data::tests::{entry, song};
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::shell_layout;

    /// Two note tracks (Melody on the right hand, Accompaniment on the left) and a board.
    pub(crate) fn side_of(hands: bool, mode: BoardMode) -> SideData {
        use crate::scene::song_details::data::TrackRow;
        use community_proto::api::{Board, BoardEntry};
        let row = |track_id: usize, name: &str| TrackRow {
            track_id,
            name: name.into(),
            instrument: "Acoustic Grand Piano".into(),
            visible: true,
            drums: false,
            spans: vec![(0.0, 0.4), (0.5, 1.0)],
            ..TrackRow::default()
        };
        let entry = |rank: u32, nick: &str, acc: f32| BoardEntry {
            rank,
            nickname: nick.into(),
            score: 90_000,
            accuracy: acc,
            stars: 5,
            played_at: 0,
        };
        let path = std::path::PathBuf::from("/music/Fur Elise.mid");
        let mut panel = LeaderboardPanel::new(path.clone(), true);
        panel.apply(
            &crate::community::SongRef::Path(path),
            Scope::All,
            Board {
                top: vec![
                    entry(1, "PianoFox", 0.99),
                    entry(2, "tempo_quill", 0.98),
                    entry(3, "ArpeggioRay", 0.97),
                ],
                me: Some(entry(14, "MeloMouse", 0.88)),
                total_players: 1204,
            },
        );
        SideData {
            tracks: TracksData {
                rows: vec![row(0, "Melody"), row(1, "Accompaniment")],
                hands: if hands {
                    crate::scene::song_details::data::tests::two_hand_map()
                } else {
                    Default::default()
                },
                detected: if hands {
                    crate::scene::song_details::data::tests::two_hand_map()
                        .roles()
                        .to_vec()
                } else {
                    Vec::new()
                },
            },
            board_mode: mode,
            runs: vec![
                LocalRun {
                    percent: "91%".into(),
                    stars: 4,
                    date: "Dec 18".into(),
                },
                LocalRun {
                    percent: "84%".into(),
                    stars: 3,
                    date: "Dec 12".into(),
                },
            ],
            panel: (mode == BoardMode::Ranked).then_some(panel),
            progress: tricky(3),
        }
    }

    /// The mockup's passages (the first `n` of them), improving from 55 % to 28 % missed.
    pub(crate) fn tricky(n: usize) -> ProgressView {
        use crate::coach::analysis::{RunPoint, WeakSection};
        use crate::scene::song_details::progress::Passage;
        let rates = [55.0, 50.0, 52.0, 46.0, 44.0, 38.0, 34.0, 28.0];
        let speeds = [0.6, 0.6, 0.75, 0.75, 0.75, 1.0, 1.0, 1.0];
        let passages = [(12, 16), (24, 24), (31, 34)]
            .into_iter()
            .take(n)
            .map(|(first_bar, last_bar)| Passage {
                section: WeakSection {
                    first_bar,
                    last_bar,
                    error_rate: 0.4,
                    main_tags: vec!["leap"],
                    mostly_hand: Some(crate::course::smf::Hand::Left),
                },
                points: rates
                    .iter()
                    .zip(speeds)
                    .map(|(r, speed)| RunPoint {
                        error_rate: r / 100.0,
                        speed,
                    })
                    .collect(),
            })
            .collect();
        ProgressView::Tricky { passages }
    }

    pub(crate) fn section_of() -> SectionData {
        let s = song();
        SectionData::new(&s.file, BarMap::from_file(&s.file))
    }

    pub(crate) fn data(resume: bool, played: bool) -> SongDetailsData {
        let mut e = entry();
        if !played {
            e.play_count = 0;
            e.best_score = None;
        }
        let s = song();
        let bars = BarMap::from_file(&s.file);
        let record = ResumeRecord {
            song_path: "/music/Fur Elise.mid".into(),
            position_secs: 46.0,
            duration_secs: 174.0,
            hand: None,
            mode: None,
            bar: None,
        };
        SongDetailsData::build(&e, &s, resume.then_some(&record), &bars)
    }

    /// Run kit frames of the page with the given inputs; returns each frame's outcome.
    fn frames(
        inputs: &[FrameInput],
        data: &SongDetailsData,
        plan: &mut PlanState,
        w: f32,
    ) -> Vec<Outcome> {
        let layout = shell_layout(w);
        let mut ui = DetailsUi::default();
        let mut images = ImageCache::new(4);
        kit::reset();
        let mut outs = Vec::new();
        for input in inputs {
            frame(input.clone(), || {
                let summary = plan.summary();
                outs.push(draw(
                    &mut ui,
                    data,
                    plan,
                    &section_of(),
                    &summary,
                    "Library",
                    &[],
                    &mut images,
                    layout.content,
                    layout.rail,
                    &mut side_of(true, BoardMode::Ranked),
                ));
            });
        }
        kit::reset();
        outs
    }

    /// At every text size, in every state the snapshots show, the text is whole, apart from the
    /// rest and inside the cards.
    #[test]
    fn details_text_stays_inside_its_boxes_at_every_text_size() {
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for (name, resume, played, mode, board, loop_bars) in [
                    (
                        "learn",
                        true,
                        true,
                        PlayMode::Learn,
                        BoardMode::Ranked,
                        Some((9, 16)),
                    ),
                    (
                        "learn, signed out",
                        true,
                        true,
                        PlayMode::Learn,
                        BoardMode::SignedOut,
                        None,
                    ),
                    (
                        "learn, local",
                        true,
                        true,
                        PlayMode::Learn,
                        BoardMode::Local,
                        Some((9, 16)),
                    ),
                    (
                        "play",
                        false,
                        true,
                        PlayMode::Play,
                        BoardMode::SignedOut,
                        None,
                    ),
                    (
                        "play, ranked",
                        false,
                        true,
                        PlayMode::Play,
                        BoardMode::Ranked,
                        None,
                    ),
                    (
                        "unplayed",
                        false,
                        false,
                        PlayMode::Learn,
                        BoardMode::Ranked,
                        None,
                    ),
                ] {
                    let d = data(resume, played);
                    let mut plan = PlanState::new(PlayMode::Learn);
                    plan.set_mode(mode);
                    plan.loop_bars = loop_bars;
                    if mode == PlayMode::Play {
                        plan.hands = crate::common::HandSelection::Right;
                    }
                    let shell = shell_layout(w);
                    let mut side = side_of(true, board);
                    let mut ui = DetailsUi::default();
                    let mut images = ImageCache::new(4);
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        let l = layout(
                            shell.content,
                            shell.rail,
                            plan.speed_locked(),
                            side.tracks.show_hands(),
                        );
                        let sl = page_side_layout(l.right_col, shell.rail, &side);
                        boxes = vec![
                            ("learn card", l.modes[0]),
                            ("practice card", l.modes[1]),
                            ("play card", l.modes[2]),
                            ("how you'll play", l.left_card),
                            ("tracks", sl.tracks_card),
                            ("leaderboard", sl.board_card),
                        ];
                        let summary = plan.summary();
                        draw(
                            &mut ui,
                            &d,
                            &mut plan,
                            &super::snapshot::mockup_section(),
                            &summary,
                            "Library",
                            &[Overflow::Share],
                            &mut images,
                            shell.content,
                            shell.rail,
                            &mut side,
                        );
                    });
                    // The song's title, its track names and the players' names come from files and the server.
                    let allowed = vec![
                        d.title.as_str(),
                        "Melody",
                        "Accompaniment",
                        "tempo_quill",
                        "ArpeggioRay",
                        "PianoFox",
                        "MeloMouse",
                    ];
                    let found = texts_crossing(&texts, &boxes)
                        .into_iter()
                        .chain(texts_cut(&texts, &allowed))
                        .chain(texts_overlapping(&texts));
                    for p in found {
                        problems.push(format!("{name} at {pct}% and {w}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Song details", problems);
    }

    /// The narrow layout with two track rows still has room for the bar of each run.
    #[test]
    fn the_progress_chart_is_drawn_on_a_narrow_window() {
        for passages in [1, 3] {
            let shell = shell_layout(1440.0);
            let mut side = side_of(true, BoardMode::Ranked);
            side.progress = tricky(passages);
            let d = data(true, true);
            let mut plan = PlanState::new(PlayMode::Learn);
            let mut ui = DetailsUi::default();
            let mut images = ImageCache::new(4);
            let texts = drawn_at_scale(100, || {
                let summary = plan.summary();
                draw(
                    &mut ui,
                    &d,
                    &mut plan,
                    &super::snapshot::mockup_section(),
                    &summary,
                    "Library",
                    &[Overflow::Share],
                    &mut images,
                    shell.content,
                    shell.rail,
                    &mut side,
                );
            });
            // The speed under the first bar is only ever drawn by the chart.
            assert!(
                texts.iter().any(|t| t.text == "\u{d7}0.6"),
                "no chart with {passages} passages"
            );
            assert_no_problems("Progress tab", texts_overlapping(&texts));
        }
    }

    /// Every General MIDI instrument name, with the time its track starts, is whole in a
    /// track row (beside the hand button or under it), the row is tall enough for the lines,
    /// and at the normal text size it is at most 72 px high.
    #[test]
    fn every_instrument_name_fits_its_track_row() {
        let mut problems = Vec::new();
        let names = (0..=127u8).map(midi_file::gm_program_name).chain(["Drums"]);
        let names: Vec<&str> = names.collect();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                neothesia_core::design::studio::with_text_scale(pct, || {
                    let shell = shell_layout(w);
                    let l = layout(shell.content, shell.rail, false, true);
                    let row_w = l.right_col.w - 2.0 * space::CARD_PAD;
                    for name in &names {
                        let row = crate::scene::song_details::data::TrackRow {
                            name: "Melody".into(),
                            instrument: (*name).into(),
                            starts_at: 600.0,
                            visible: true,
                            ..Default::default()
                        };
                        let stacked = track_stacked(row_w, &row);
                        let lines = track_subtitle_lines(row_w, &row);
                        let avail = if stacked {
                            track_full_w(row_w)
                        } else {
                            track_text_w(row_w, true)
                        };
                        for line in &lines {
                            if text_width(line, TextStyle::Caption) > avail {
                                problems.push(format!("{name:?} line {line:?} is wider than {avail:.0} (stacked {stacked}) at {pct}% and {w}"));
                            }
                        }
                        let h = track_heights(l.right_col, std::slice::from_ref(&row))[0];
                        let cap = lines.len() as f32 * TextStyle::Caption.spec().line_height;
                        let top = TextStyle::BodyStrong.spec().line_height;
                        let needed = cap
                            + STRIP_H_TRACK
                            + if stacked { top.max(size::HIT_MIN) } else { top };
                        if h + 0.01 < needed {
                            problems.push(format!(
                                "{name:?} row is {h:.0} high, needs {needed:.0} at {pct}% and {w}"
                            ));
                        }
                        if pct == 100 && h > TRACK_ROW_H {
                            problems.push(format!("{name:?} row is {h:.0} high at {w}"));
                        }
                    }
                });
            }
        }
        assert_no_problems("Track rows", problems);
    }

    fn held(x: f32, y: f32) -> FrameInput {
        FrameInput {
            primary_down: true,
            ..at(x, y)
        }
    }

    fn strip_plot(w: f32, plan: &PlanState) -> StripRects {
        let l = layout(
            shell_layout(w).content,
            w < 1600.0,
            plan.speed_locked(),
            true,
        );
        strip_rects(l.strip)
    }

    fn bar_x(r: &StripRects, bar: u32, total: u32) -> f32 {
        r.bars.x + (bar as f32 - 0.5) / total as f32 * r.bars.w
    }

    #[test]
    fn dragging_across_the_strip_picks_bars_in_either_direction() {
        let d = data(false, false);
        let total = section_of().total();
        assert_eq!(total, 4);
        for (from, to, want) in [(1, 3, (1, 3)), (4, 2, (2, 4)), (2, 2, (2, 2))] {
            let mut plan = PlanState::new(PlayMode::Learn);
            let r = strip_plot(1440.0, &plan);
            let y = r.bars.y + 20.0;
            let (x0, x1) = (bar_x(&r, from, total), bar_x(&r, to, total));
            frames(
                &[at(x0, y), press(x0, y), held(x1, y), release(x1, y)],
                &d,
                &mut plan,
                1440.0,
            );
            assert_eq!(plan.loop_bars, Some(want), "drag {from} to {to}");
        }
    }

    #[test]
    fn a_drag_ends_when_the_window_loses_focus() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        let r = strip_plot(1440.0, &plan);
        let y = r.bars.y + 20.0;
        let (x1, x2, x3) = (bar_x(&r, 1, 4), bar_x(&r, 2, 4), bar_x(&r, 4, 4));
        let lost = FrameInput {
            focus_lost: true,
            ..held(x2, y)
        };
        // The button is still reported down, as when the release happened in another window.
        frames(
            &[at(x1, y), press(x1, y), lost, held(x3, y)],
            &d,
            &mut plan,
            1440.0,
        );
        assert_eq!(
            plan.loop_bars,
            Some((1, 2)),
            "the pointer moving on does not extend it"
        );
    }

    #[test]
    fn the_summary_follows_the_strip() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        let r = strip_plot(1440.0, &plan);
        let y = r.bars.y + 20.0;
        let (x0, x1) = (bar_x(&r, 2, 4), bar_x(&r, 3, 4));
        frames(
            &[at(x0, y), press(x0, y), held(x1, y), release(x1, y)],
            &d,
            &mut plan,
            1440.0,
        );
        assert!(
            plan.summary().ends_with("bars 2\u{2013}3"),
            "{}",
            plan.summary()
        );
    }

    #[test]
    fn shift_arrows_extend_and_escape_clears_without_going_back() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        let r = strip_plot(1440.0, &plan);
        let (x, y) = (bar_x(&r, 2, 4), r.bars.y + 20.0);
        let layout_ = shell_layout(1440.0);
        let mut ui = DetailsUi::default();
        let mut images = ImageCache::new(4);
        let section = section_of();
        kit::reset();
        let mut escape_free = true;
        let inputs = [
            at(x, y),
            press(x, y),
            release(x, y),
            shift_keys(&[KeyCode::Right]),
            shift_keys(&[KeyCode::Right]),
            keys(&[KeyCode::Escape]),
        ];
        let mut seen = Vec::new();
        for input in inputs {
            frame(input, || {
                let summary = plan.summary();
                draw(
                    &mut ui,
                    &d,
                    &mut plan,
                    &section,
                    &summary,
                    "Library",
                    &[],
                    &mut images,
                    layout_.content,
                    layout_.rail,
                    &mut side_of(true, BoardMode::Ranked),
                );
                escape_free = kit::focus::consume_unclaimed(KeyCode::Escape);
            });
            seen.push((plan.loop_bars, escape_free));
        }
        kit::reset();
        assert_eq!(seen[2].0, Some((2, 2)));
        assert_eq!(seen[3].0, Some((2, 3)));
        assert_eq!(seen[4].0, Some((2, 4)));
        assert_eq!(seen[5].0, None, "Escape clears the section");
        assert!(
            !seen[5].1,
            "and the strip claimed it, so Back does not fire"
        );
    }

    #[test]
    fn escape_without_a_section_is_left_for_back() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        let r = strip_plot(1440.0, &plan);
        let (x, y) = (bar_x(&r, 2, 4), r.bars.y + 20.0);
        let layout_ = shell_layout(1440.0);
        let mut ui = DetailsUi::default();
        let mut images = ImageCache::new(4);
        let section = section_of();
        kit::reset();
        let mut free = false;
        for input in [
            at(x, y),
            press(x, y),
            release(x, y),
            keys(&[KeyCode::Escape]),
        ] {
            if input.keys.contains(&KeyCode::Escape) {
                plan.loop_bars = None;
            }
            frame(input, || {
                let summary = plan.summary();
                draw(
                    &mut ui,
                    &d,
                    &mut plan,
                    &section,
                    &summary,
                    "Library",
                    &[],
                    &mut images,
                    layout_.content,
                    layout_.rail,
                    &mut side_of(true, BoardMode::Ranked),
                );
                free = kit::focus::consume_unclaimed(KeyCode::Escape);
            });
        }
        kit::reset();
        assert!(free);
    }

    #[test]
    fn the_clear_link_drops_the_section() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.loop_bars = Some((2, 3));
        let l = layout(shell_layout(1440.0).content, true, false, true);
        let r = strip_rects(l.strip);
        let (x, y) = (r.label.right() - 10.0, r.label.y + r.label.h / 2.0);
        frames(
            &[at(x, y), press(x, y), release(x, y)],
            &d,
            &mut plan,
            1440.0,
        );
        assert_eq!(plan.loop_bars, None);
    }

    #[test]
    fn in_play_mode_the_strip_ignores_the_pointer() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Play);
        let r = strip_plot(1440.0, &plan);
        let y = r.bars.y + 20.0;
        let (x0, x1) = (bar_x(&r, 1, 4), bar_x(&r, 3, 4));
        frames(
            &[at(x0, y), press(x0, y), held(x1, y), release(x1, y)],
            &d,
            &mut plan,
            1440.0,
        );
        assert_eq!(plan.loop_bars, None);
        assert_eq!(centre_caption(false), "Loops are off in Play mode.");
    }

    #[test]
    fn in_play_mode_the_strip_reads_whole_song_and_keeps_the_selection() {
        let section = section_of();
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.loop_bars = Some((2, 3));
        assert!(strip_label(&plan, &section).starts_with("Bars 2\u{2013}3"));
        plan.set_mode(PlayMode::Play);
        assert_eq!(strip_label(&plan, &section), "Whole song");
        assert_eq!(plan.loop_bars, Some((2, 3)), "the stored selection is kept");
        plan.set_mode(PlayMode::Practice);
        assert!(strip_label(&plan, &section).starts_with("Bars 2\u{2013}3"));
    }

    #[test]
    fn the_outline_wraps_the_columns_when_bars_do_not_divide_evenly() {
        let bars = Rect::new(100.0, 0.0, 610.0, 40.0);
        // 121 bars, two a column: 61 columns of 10 px.
        let (x0, x1) = selection_x((121, 121), bars, 121);
        assert!(
            (x0 - 700.0).abs() < 0.01 && (x1 - 710.0).abs() < 0.01,
            "{x0} {x1}"
        );
        let (x0, x1) = selection_x((3, 6), bars, 121);
        assert!(
            (x0 - 110.0).abs() < 0.01 && (x1 - 130.0).abs() < 0.01,
            "{x0} {x1}"
        );
        // The whole song spans the whole plot.
        let (x0, x1) = selection_x((1, 121), bars, 121);
        assert!((x0 - 100.0).abs() < 0.01 && (x1 - 710.0).abs() < 0.01);
        // Even division is the plain bar width.
        let (x0, x1) = selection_x((9, 16), Rect::new(0.0, 0.0, 480.0, 40.0), 48);
        assert!((x0 - 80.0).abs() < 0.01 && (x1 - 160.0).abs() < 0.01);
    }

    #[test]
    fn the_side_cards_fit_the_column_for_any_track_count() {
        for w in [1440.0, 1920.0] {
            let col = layout(shell_layout(w).content, w < 1600.0, false, true).right_col;
            for n in [0usize, 1, 2, 3, 6, 16, 64] {
                let sl = side_layout(col, w < 1600.0, n);
                assert!(
                    sl.tracks_card.bottom() <= sl.board_card.y,
                    "no overlap, {n} tracks at {w}"
                );
                assert!(sl.board_card.bottom() <= col.bottom() + 0.01);
                assert!(
                    sl.board_card.h >= BOARD_MIN_H - 0.01,
                    "the board keeps room: {n} tracks at {w}: {}",
                    sl.board_card.h
                );
                for r in &sl.rows {
                    assert!(r.h >= size::HIT_MIN && r.bottom() <= sl.tracks_card.bottom());
                }
                assert_eq!(sl.more.is_some(), sl.rows.len() < n, "{n} tracks at {w}");
                if let Some(m) = sl.more {
                    assert!(m.bottom() <= sl.tracks_card.bottom());
                }
                if n > 0 {
                    assert!(!sl.rows.is_empty(), "at least one row");
                }
            }
            assert_eq!(
                side_layout(col, w < 1600.0, 2).rows.len(),
                2,
                "two tracks both show at {w}"
            );
        }
    }

    fn eye_rect(sl: &SideLayout, i: usize) -> Rect {
        let r = sl.rows[i];
        track_controls(r, r.y + (r.h - size::HIT_MIN) / 2.0).1
    }

    /// Frames with one persistent side, for tests that click in the cards.
    fn side_frames(
        inputs: &[FrameInput],
        side: &mut SideData,
        plan: &mut PlanState,
        w: f32,
    ) -> Vec<Outcome> {
        ui_frames(inputs, &mut DetailsUi::default(), side, plan, w)
    }

    /// A page already on the board tab.
    fn on_board() -> DetailsUi {
        DetailsUi {
            tab: CardTab::Board,
            ..DetailsUi::default()
        }
    }

    fn ui_frames(
        inputs: &[FrameInput],
        ui: &mut DetailsUi,
        side: &mut SideData,
        plan: &mut PlanState,
        w: f32,
    ) -> Vec<Outcome> {
        let layout = shell_layout(w);
        let mut images = ImageCache::new(4);
        kit::reset();
        let mut outs = Vec::new();
        for input in inputs {
            frame(input.clone(), || {
                let summary = plan.summary();
                outs.push(draw(
                    ui,
                    &data(false, true),
                    plan,
                    &section_of(),
                    &summary,
                    "Library",
                    &[],
                    &mut images,
                    layout.content,
                    layout.rail,
                    side,
                ));
            });
        }
        kit::reset();
        outs
    }

    /// The hand button of row `i`.
    fn role_rect(sl: &SideLayout, i: usize) -> Rect {
        let r = sl.rows[i];
        track_controls(r, r.y + (r.h - size::HIT_MIN) / 2.0).0
    }

    #[test]
    fn a_hand_is_chosen_through_the_menu_and_reset_brings_the_detected_ones_back() {
        use crate::ui::kit::overlay::{MENU_MIN_W, menu_item_rects, menu_rect};
        for w in [1440.0, 1920.0] {
            let rail = w < 1600.0;
            let mut side = side_of(true, BoardMode::Ranked);
            let mut plan = PlanState::new(PlayMode::Learn);
            let mut ui = DetailsUi::default();
            let l = layout(shell_layout(w).content, rail, false, true);
            let sl = page_side_layout(l.right_col, rail, &side);
            // A tall row has its controls at the top.
            let mut button = role_rect(&sl, 1);
            if track_stacked(sl.rows[1].w, &side.tracks.rows[1]) {
                button.y = sl.rows[1].y + 1.0;
            }
            assert!(button.x > sl.rows[1].x && button.h >= size::HIT_MIN);
            let outs = ui_frames(&click_at(centre(button)), &mut ui, &mut side, &mut plan, w);
            assert!(ui.overlays.is_open(), "the menu opens at {w}");
            assert!(outs.iter().all(|o| o.hands.is_none()));

            // "Plays for you", the fourth item.
            let items: Vec<MenuItem> = ROLES
                .iter()
                .map(|r| MenuItem::new(role_label(*r)))
                .collect();
            let items: Vec<MenuItem> = items
                .into_iter()
                .zip(ROLES)
                .map(|(i, r)| i.dot(role_color(r)).checked(false))
                .collect();
            let rows = menu_item_rects(menu_rect(button, &items, MENU_MIN_W), &items);
            let mut inputs = click_at(centre(rows[3])).to_vec();
            inputs.push(at(0.0, 0.0));
            let outs = ui_frames(&inputs, &mut ui, &mut side, &mut plan, w);
            let chosen: Vec<HandChange> = outs.iter().filter_map(|o| o.hands).collect();
            assert_eq!(chosen, vec![HandChange::Role(1, TrackRole::Auto)], "at {w}");
            assert!(!ui.overlays.is_open());

            // Once the hands differ from the detected ones, Reset is offered.
            side.tracks.detected = vec![TrackRole::Auto; side.tracks.hands.roles().len()];
            let link = text_at(&mut side, &mut ui, w, "Reset");
            let outs = ui_frames(&click_at(link), &mut ui, &mut side, &mut plan, w);
            assert!(outs.iter().any(|o| o.hands == Some(HandChange::Reset)));
        }
    }

    #[test]
    fn a_track_that_does_not_fit_is_reached_by_scrolling() {
        use crate::scene::song_details::data::TrackRow;
        for w in [1440.0, 1920.0] {
            let mut side = side_of(true, BoardMode::Ranked);
            let row = side.tracks.rows[1].clone();
            side.tracks.rows.extend((2..6).map(|track_id| TrackRow {
                track_id,
                name: format!("Track {}", track_id + 1),
                ..row.clone()
            }));
            let mut plan = PlanState::new(PlayMode::Learn);
            let mut ui = DetailsUi::default();
            let l = layout(shell_layout(w).content, w < 1600.0, false, true);
            let sl = page_side_layout(l.right_col, w < 1600.0, &side);
            assert!(sl.more.is_some() && sl.rows.len() < 6, "at {w}");
            let over = centre(sl.rows[0]);
            let wheel = FrameInput {
                wheel: (0.0, -100.0),
                ..at(over.0, over.1)
            };
            let mut images = ImageCache::new(4);
            let shell = shell_layout(w);
            let drawn = crate::ui::theme::with_reduce_motion(true, || {
                kit::reset();
                let drawn = [at(over.0, over.1), wheel, at(0.0, 0.0)].map(|input| {
                    crate::gfx::record::capture(|| {
                        frame(input, || {
                            draw(
                                &mut ui,
                                &data(false, true),
                                &mut plan,
                                &section_of(),
                                "",
                                "Library",
                                &[],
                                &mut images,
                                shell.content,
                                shell.rail,
                                &mut side,
                            );
                        });
                    })
                });
                kit::reset();
                drawn
            });
            let last = &side.tracks.rows[5].name;
            let shows = |i: usize| drawn[i].iter().any(|t| &t.text == last);
            assert!(!shows(0), "out of sight at first, at {w}");
            assert!(shows(2), "scrolled into sight at {w}");
        }
    }

    #[test]
    fn a_drum_row_has_no_menu() {
        let mut side = side_of(true, BoardMode::Ranked);
        side.tracks.rows[1].drums = true;
        let mut plan = PlanState::new(PlayMode::Learn);
        let mut ui = DetailsUi::default();
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let sl = side_layout(l.right_col, false, 2);
        let button = role_rect(&sl, 1);
        ui_frames(
            &click_at(centre(button)),
            &mut ui,
            &mut side,
            &mut plan,
            1920.0,
        );
        assert!(!ui.overlays.is_open());
    }

    #[test]
    fn the_eye_toggles_a_tracks_visibility() {
        let mut side = side_of(true, BoardMode::Ranked);
        let mut plan = PlanState::new(PlayMode::Learn);
        // The left-hand track (row 1) plays for you when the right hand is chosen.
        plan.hands = HandSelection::Right;
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let sl = side_layout(l.right_col, false, 2);
        let (x, y) = centre(eye_rect(&sl, 1));
        side_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut side,
            &mut plan,
            1920.0,
        );
        assert!(side.tracks.rows[0].visible);
        assert!(!side.tracks.rows[1].visible, "the second track is hidden");
        side_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut side,
            &mut plan,
            1920.0,
        );
        assert!(side.tracks.rows[1].visible, "and shown again");
    }

    #[test]
    fn the_eye_is_disabled_on_a_you_play_row() {
        let mut side = side_of(true, BoardMode::Ranked);
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.hands = HandSelection::Right;
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let sl = side_layout(l.right_col, false, 2);
        // Row 0 is the right hand: it is yours, so a click does nothing.
        let (x, y) = centre(eye_rect(&sl, 0));
        side_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut side,
            &mut plan,
            1920.0,
        );
        assert!(side.tracks.rows[0].visible);
    }

    #[test]
    fn without_two_hand_tracks_the_hands_control_is_not_there() {
        let mut side = side_of(false, BoardMode::Ranked);
        let mut plan = PlanState::new(PlayMode::Learn);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let seg = Rect::new(l.hands.x, l.hands.bottom() - SEG_H, l.hands.w, SEG_H);
        let (x, y) = (seg.x + seg.w * 0.9, seg.y + seg.h / 2.0);
        side_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut side,
            &mut plan,
            1920.0,
        );
        assert_eq!(plan.hands, HandSelection::Both, "no Hands segment to click");
        let hidden = layout(shell_layout(1920.0).content, false, false, false);
        assert_eq!(hidden.hands.w, 0.0);
    }

    #[test]
    fn the_leaderboard_tabs_ask_for_their_board() {
        let mut side = side_of(true, BoardMode::Ranked);
        let mut plan = PlanState::new(PlayMode::Learn);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let sl = page_side_layout(l.right_col, false, &side);
        let (seg, _) = scope_parts(sl.board_card, side.board_mode.title());
        let (x, y) = (seg.x + seg.w * 0.85, seg.y + seg.h / 2.0);
        let outs = ui_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut on_board(),
            &mut side,
            &mut plan,
            1920.0,
        );
        assert_eq!(
            outs.iter().find_map(|o| o.board_scope),
            Some(Scope::Following)
        );
    }

    #[test]
    fn the_sign_in_button_asks_for_community() {
        let mut side = side_of(true, BoardMode::SignedOut);
        let mut plan = PlanState::new(PlayMode::Learn);
        let l = layout(shell_layout(1440.0).content, true, false, true);
        let sl = page_side_layout(l.right_col, true, &side);
        let (_, body) = board_parts(sl.board_card);
        let (_, _, _, button) = signed_out_parts(body, true);
        assert!(button.h >= size::HIT_MIN && button.w >= size::HIT_MIN);
        let (x, y) = centre(button);
        let outs = ui_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut on_board(),
            &mut side,
            &mut plan,
            1440.0,
        );
        assert!(outs.iter().any(|o| o.sign_in));
        assert!(outs.iter().all(|o| o.board_scope.is_none()));
    }

    #[test]
    fn the_local_board_has_no_controls() {
        let mut side = side_of(true, BoardMode::Local);
        let mut plan = PlanState::new(PlayMode::Learn);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let sl = side_layout(l.right_col, false, 2);
        let (x, y) = centre(sl.board_card);
        let outs = ui_frames(
            &[at(x, y), press(x, y), release(x, y)],
            &mut on_board(),
            &mut side,
            &mut plan,
            1920.0,
        );
        assert!(outs.iter().all(|o| !o.sign_in && o.board_scope.is_none()));
    }

    fn centre(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn click(data: &SongDetailsData, plan: &mut PlanState, w: f32, at_: (f32, f32)) -> Outcome {
        let (x, y) = at_;
        let outs = frames(&[at(x, y), press(x, y), release(x, y)], data, plan, w);
        *outs
            .iter()
            .find(|o| **o != Outcome::default())
            .unwrap_or(&Outcome::default())
    }

    fn board_of(side: &SideData, w: f32) -> Rect {
        let rail = w < 1600.0;
        let l = layout(shell_layout(w).content, rail, false, true);
        page_side_layout(l.right_col, rail, side).board_card
    }

    fn click_at(at_: (f32, f32)) -> [FrameInput; 3] {
        let (x, y) = at_;
        [at(x, y), press(x, y), release(x, y)]
    }

    #[test]
    fn the_tabs_switch_between_progress_and_the_board() {
        let mut side = side_of(true, BoardMode::Ranked);
        let mut plan = PlanState::new(PlayMode::Learn);
        let mut ui = DetailsUi::default();
        assert_eq!(ui.tab, CardTab::Progress);
        let (head, _) = board_parts(board_of(&side, 1920.0));
        let tabs = tabs_rect(head, side.board_mode.title());
        let board = (tabs.right() - 20.0, tabs.y + tabs.h / 2.0);
        let progress = (tabs.x + 20.0, board.1);
        ui_frames(&click_at(board), &mut ui, &mut side, &mut plan, 1920.0);
        assert_eq!(ui.tab, CardTab::Board);
        ui_frames(&click_at(progress), &mut ui, &mut side, &mut plan, 1920.0);
        assert_eq!(ui.tab, CardTab::Progress);
    }

    /// The centre of the drawn text `text` on a page showing `side` at `w`.
    fn text_at(side: &mut SideData, ui: &mut DetailsUi, w: f32, text: &str) -> (f32, f32) {
        let shell = shell_layout(w);
        let mut plan = PlanState::new(PlayMode::Learn);
        let mut images = ImageCache::new(4);
        let drawn = drawn_at_scale(100, || {
            let summary = plan.summary();
            draw(
                ui,
                &data(false, true),
                &mut plan,
                &section_of(),
                &summary,
                "Library",
                &[],
                &mut images,
                shell.content,
                shell.rail,
                side,
            );
        });
        let t = drawn
            .iter()
            .find(|t| t.text == text)
            .unwrap_or_else(|| panic!("{text:?} is not drawn"));
        (t.x + t.w / 2.0, t.y + t.h / 2.0)
    }

    #[test]
    fn the_chosen_passage_is_what_step_by_step_practises() {
        for w in [1440.0, 1920.0] {
            let mut side = side_of(true, BoardMode::Ranked);
            let mut plan = PlanState::new(PlayMode::Learn);
            let mut ui = DetailsUi::default();
            let button = text_at(&mut side, &mut ui, w, progress_card::DRILL_LABEL);
            let outs = ui_frames(&click_at(button), &mut ui, &mut side, &mut plan, w);
            assert_eq!(outs.iter().find_map(|o| o.drill), Some(0));
            let chip = text_at(&mut side, &mut ui, w, "Bar 24");
            let outs = ui_frames(&click_at(chip), &mut ui, &mut side, &mut plan, w);
            assert!(outs.iter().all(|o| o.drill.is_none()));
            assert_eq!(ui.passage, 1);
            let button = text_at(&mut side, &mut ui, w, progress_card::DRILL_LABEL);
            let outs = ui_frames(&click_at(button), &mut ui, &mut side, &mut plan, w);
            assert_eq!(outs.iter().find_map(|o| o.drill), Some(1));
        }
    }

    /// Every view of the card, on both tabs, stays whole inside it.
    #[test]
    fn the_progress_card_keeps_everything_inside() {
        use crate::coach::analysis::RunPoint;
        let points: Vec<RunPoint> = (0..8)
            .map(|i| RunPoint {
                error_rate: 1.0 - i as f32 * 0.1,
                speed: 0.75,
            })
            .collect();
        let mut one = tricky(1);
        if let ProgressView::Tricky { passages } = &mut one {
            // The longest reason the coach words.
            passages[0].section.main_tags = vec!["sustained_left_hand", "hands_together"];
            passages[0].points.reverse();
        }
        let views = [
            ("three passages", tricky(3)),
            ("one passage", one),
            ("clean", ProgressView::Clean { points }),
            ("locked", ProgressView::Locked { runs: 1 }),
        ];
        let mut problems = Vec::new();
        for pct in [100, 130] {
            for w in [1920.0, 1440.0] {
                for tracks in [1, 2, 6] {
                    for (name, view) in &views {
                        for (tab, mode) in [
                            (CardTab::Progress, BoardMode::Ranked),
                            (CardTab::Progress, BoardMode::Local),
                            (CardTab::Board, BoardMode::Ranked),
                        ] {
                            let mut side = side_of(true, mode);
                            side.progress = view.clone();
                            let row = side.tracks.rows[0].clone();
                            side.tracks.rows = vec![row; tracks];
                            let mut ui = DetailsUi {
                                tab,
                                ..DetailsUi::default()
                            };
                            let mut plan = PlanState::new(PlayMode::Learn);
                            let mut images = ImageCache::new(4);
                            let shell = shell_layout(w);
                            let mut card = Rect::new(0.0, 0.0, 0.0, 0.0);
                            let texts = drawn_at_scale(pct, || {
                                card = board_of(&side, w);
                                let summary = plan.summary();
                                draw(
                                    &mut ui,
                                    &data(false, true),
                                    &mut plan,
                                    &super::snapshot::mockup_section(),
                                    &summary,
                                    "Library",
                                    &[],
                                    &mut images,
                                    shell.content,
                                    shell.rail,
                                    &mut side,
                                );
                            });
                            let inner = card.inset(space::CARD_PAD - 1.0);
                            let inside: Vec<_> = texts
                                .into_iter()
                                .filter(|t| t.x >= card.x && t.y >= card.y)
                                .collect();
                            let allowed = [
                                "Melody",
                                "tempo_quill",
                                "ArpeggioRay",
                                "PianoFox",
                                "MeloMouse",
                            ];
                            for p in texts_crossing(&inside, &[("card", inner)])
                                .into_iter()
                                .chain(texts_cut(&inside, &allowed))
                                .chain(texts_overlapping(&inside))
                                .chain(
                                    inside
                                        .iter()
                                        .filter(|t| t.y + t.h > inner.bottom())
                                        .map(|t| format!("{:?} is under the card", t.text)),
                                )
                            {
                                problems.push(format!(
                                    "{name} {tab:?} {mode:?} {tracks} tracks at {pct}% and {w}: {p}"
                                ));
                            }
                        }
                    }
                }
            }
        }
        assert_no_problems("Progress card", problems);
    }

    /// A song with more tracks than fit: the card under Tracks gives up the room of a chart it
    /// could not draw anyway, and everything in both cards stays whole, apart and on the page.
    #[test]
    fn a_long_track_list_takes_the_room_of_a_chart_that_does_not_fit() {
        let many = |mode: BoardMode, tracks: usize, view: &ProgressView| {
            let mut side = side_of(true, mode);
            side.progress = view.clone();
            let row = side.tracks.rows[0].clone();
            side.tracks.rows = vec![row; tracks];
            side
        };
        let views = [
            tricky(3),
            tricky(1),
            ProgressView::Locked { runs: 1 },
            ProgressView::Clean {
                points: vec![
                    crate::coach::analysis::RunPoint {
                        error_rate: 0.2,
                        speed: 1.0,
                    };
                    3
                ],
            },
        ];
        let mut problems = Vec::new();
        for pct in [100, 130] {
            for w in [1920.0, 1440.0] {
                for tracks in [2, 4, 8] {
                    for view in &views {
                        for mode in [BoardMode::Ranked, BoardMode::SignedOut, BoardMode::Local] {
                            for tab in [CardTab::Progress, CardTab::Board] {
                                let mut side = many(mode, tracks, view);
                                let mut ui = DetailsUi {
                                    tab,
                                    ..DetailsUi::default()
                                };
                                let mut plan = PlanState::new(PlayMode::Learn);
                                let mut images = ImageCache::new(4);
                                let shell = shell_layout(w);
                                let mut cards = None;
                                let texts = drawn_at_scale(pct, || {
                                    let l = layout(shell.content, shell.rail, false, true);
                                    cards = Some(page_side_layout(l.right_col, shell.rail, &side));
                                    let summary = plan.summary();
                                    draw(
                                        &mut ui,
                                        &data(false, true),
                                        &mut plan,
                                        &super::snapshot::mockup_section(),
                                        &summary,
                                        "Library",
                                        &[],
                                        &mut images,
                                        shell.content,
                                        shell.rail,
                                        &mut side,
                                    );
                                });
                                let sl = cards.unwrap();
                                let at = format!(
                                    "{view:?} {mode:?} {tab:?} {tracks} tracks at {pct}% and {w}"
                                );
                                let page = shell.content;
                                assert!(
                                    sl.board_card.bottom() <= page.bottom() + 0.01
                                        && sl.tracks_card.bottom() < sl.board_card.y,
                                    "{at}: {sl:?}"
                                );
                                let inner = sl.board_card.inset(space::CARD_PAD - 1.0);
                                let under: Vec<_> = texts
                                    .iter()
                                    .filter(|t| t.x >= sl.board_card.x && t.y >= sl.board_card.y)
                                    .cloned()
                                    .collect();
                                let allowed = [
                                    "Melody",
                                    "tempo_quill",
                                    "ArpeggioRay",
                                    "PianoFox",
                                    "MeloMouse",
                                ];
                                for p in texts_crossing(&under, &[("card", inner)])
                                    .into_iter()
                                    .chain(texts_cut(&under, &allowed))
                                    .chain(texts_overlapping(&under))
                                    .chain(
                                        under
                                            .iter()
                                            .filter(|t| t.y + t.h > inner.bottom())
                                            .map(|t| format!("{:?} is under the card", t.text)),
                                    )
                                    .chain(
                                        texts
                                            .iter()
                                            .filter(|t| t.y + t.h > page.bottom())
                                            .map(|t| format!("{:?} is off the page", t.text)),
                                    )
                                {
                                    problems.push(format!("{at}: {p}"));
                                }
                                if tab == CardTab::Board && mode == BoardMode::Ranked {
                                    assert!(
                                        under.iter().any(|t| t.text == "14"),
                                        "{at}: the player's own row"
                                    );
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_no_problems("Long track list", problems);

        // At 1920 the ranked page shows three rows of four instead of two.
        let col = layout(shell_layout(1920.0).content, false, false, true).right_col;
        let side = many(BoardMode::Ranked, 4, &tricky(3));
        let before = side_layout_with(col, false, &track_heights(col, &side.tracks.rows));
        let after = page_side_layout(col, false, &side);
        assert_eq!((before.rows.len(), after.rows.len()), (2, 3));
        assert!(after.board_card.h < before.board_card.h);
        // All the rows fit: nothing changes.
        let side = many(BoardMode::Ranked, 2, &tricky(3));
        assert_eq!(
            page_side_layout(col, false, &side),
            side_layout_with(col, false, &track_heights(col, &side.tracks.rows))
        );
        // The chart fits under the rows: nothing changes.
        let tall = Rect::new(col.x, col.y, col.w, col.h + 300.0);
        let side = many(BoardMode::Ranked, 16, &tricky(3));
        let kept = side_layout_with(tall, false, &track_heights(tall, &side.tracks.rows));
        let body = board_parts(kept.board_card).1;
        let chart = progress_card::heights(&side.progress, body.w).with_chart;
        assert!(kept.more.is_some() && chart.unwrap() <= body.h, "{body:?}");
        assert_eq!(page_side_layout(tall, false, &side), kept);
    }

    #[test]
    fn a_column_with_a_weak_bar_is_marked() {
        let weak = [(12, 16), (24, 24)];
        assert!(!column_is_weak(10, 1, &weak));
        assert!(column_is_weak(11, 1, &weak));
        assert!(column_is_weak(15, 1, &weak));
        assert!(!column_is_weak(16, 1, &weak));
        // Two bars a column: column 5 holds bars 11 and 12.
        assert!(column_is_weak(5, 2, &weak));
        assert!(!column_is_weak(4, 2, &weak));
    }

    #[test]
    fn layout_fits_the_content_in_both_widths() {
        for w in [1440.0, 1920.0, 2560.0] {
            let content = shell_layout(w).content;
            for (locked, hands) in [(false, true), (true, true), (true, false)] {
                let l = layout(content, w < 1600.0, locked, hands);
                for (name, r) in [
                    ("cover", l.cover),
                    ("info", l.info),
                    ("actions", l.actions),
                    ("left", l.left_card),
                    ("right", l.right_col),
                ] {
                    assert!(
                        r.x >= content.x && r.right() <= content.right() + 0.01,
                        "{name} at {w}: {r:?}"
                    );
                    assert!(
                        r.y >= content.y && r.bottom() <= content.bottom() + 0.01,
                        "{name} at {w}: {r:?}"
                    );
                }
                assert!(
                    l.left_card.right() < l.right_col.x,
                    "the cards do not overlap"
                );
                assert!(
                    l.strip.bottom() <= l.left_card.bottom(),
                    "the strip fits in the card at {w}"
                );
                assert!(
                    l.strip.h >= 76.0,
                    "room for the strip at {w}: {}",
                    l.strip.h
                );
                for m in &l.modes {
                    assert!(m.h >= 44.0 && m.w >= 44.0);
                }
                assert_eq!(l.lock.is_some(), locked);
            }
        }
    }

    #[test]
    fn the_hero_follows_the_mockup_sizes() {
        let wide = layout(shell_layout(1920.0).content, false, false, true);
        assert_eq!(
            (wide.cover.w, wide.cover.h, wide.actions.w),
            (300.0, 300.0, 300.0)
        );
        let rail = layout(shell_layout(1440.0).content, true, false, true);
        assert_eq!((rail.cover.w, rail.actions.w), (240.0, 240.0));
        // Left 1.15fr, right 0.85fr.
        let ratio = wide.left_card.w / wide.right_col.w;
        assert!((ratio - 1.15 / 0.85).abs() < 0.01, "{ratio}");
    }

    #[test]
    fn start_back_and_resume_click() {
        let d = data(true, true);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        // Start 72, gap 14, Resume 56, gap 14, caption: centred in 300.
        let top = l.actions.y + (l.actions.h - (72.0 + 14.0 + 56.0 + 14.0 + 20.0)) / 2.0;
        let start = click(
            &d,
            &mut plan,
            1920.0,
            (l.actions.x + l.actions.w / 2.0, top + 36.0),
        );
        assert!(start.start && !start.resume && !start.back);
        let back = click(&d, &mut plan, 1920.0, (l.back.x + 40.0, l.back.y + 22.0));
        assert!(back.back && !back.start);
    }

    #[test]
    fn the_overflow_menu_opens_and_its_choice_comes_back() {
        let d = data(false, true);
        let layout_ = shell_layout(1920.0);
        let l = layout(layout_.content, false, false, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        let mut ui = DetailsUi::default();
        let mut images = ImageCache::new(4);
        let items = [Overflow::Share, Overflow::EditRecording];
        // Start 72, gap 14, caption: centred in 300; the button sits at the right of Start.
        let top = l.actions.y + (l.actions.h - (72.0 + 14.0 + 20.0)) / 2.0;
        let (x, y) = (l.actions.right() - 22.0, top + 36.0);
        let mut chosen = Vec::new();
        kit::reset();
        for input in [
            at(x, y),
            press(x, y),
            release(x, y),
            at(x, y),
            keys(&[crate::gfx::KeyCode::Enter]),
            at(x, y),
        ] {
            frame(input, || {
                let summary = plan.summary();
                let out = draw(
                    &mut ui,
                    &d,
                    &mut plan,
                    &section_of(),
                    &summary,
                    "Library",
                    &items,
                    &mut images,
                    layout_.content,
                    layout_.rail,
                    &mut side_of(true, BoardMode::Ranked),
                );
                chosen.push((ui.overlays.is_open(), out.overflow));
            });
        }
        kit::reset();
        assert!(chosen.iter().any(|(open, _)| *open), "the menu opened");
        assert_eq!(chosen.iter().find_map(|(_, o)| *o), Some(Overflow::Share));
    }

    #[test]
    fn resume_button_only_with_a_matching_record() {
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let with = data(true, true);
        let without = data(false, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        // Start 72, gap 14, Resume 56, gap 14, caption: centred in 300.
        let total = 72.0 + 14.0 + 56.0 + 14.0 + 20.0;
        let top = l.actions.y + (l.actions.h - total) / 2.0;
        let resume_at = (l.actions.x + l.actions.w / 2.0, top + 72.0 + 14.0 + 28.0);
        assert!(click(&with, &mut plan, 1920.0, resume_at).resume);
        assert!(!click(&without, &mut plan, 1920.0, resume_at).resume);
    }

    #[test]
    fn clicking_a_mode_card_changes_the_plan() {
        let d = data(false, true);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        click(&d, &mut plan, 1920.0, centre(l.modes[2]));
        assert_eq!(plan.mode, PlayMode::Play);
        assert_eq!(plan.speed, 1.0);
        click(&d, &mut plan, 1920.0, centre(l.modes[1]));
        assert_eq!(plan.mode, PlayMode::Practice);
    }

    #[test]
    fn clicking_a_hand_segment_sets_the_hands() {
        use crate::common::HandSelection;
        let d = data(false, true);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        let seg = Rect::new(l.hands.x, l.hands.bottom() - SEG_H, l.hands.w, SEG_H);
        click(
            &d,
            &mut plan,
            1920.0,
            (seg.x + seg.w * 0.9, seg.y + seg.h / 2.0),
        );
        assert_eq!(plan.hands, HandSelection::Right);
        click(
            &d,
            &mut plan,
            1920.0,
            (seg.x + seg.w * 0.5, seg.y + seg.h / 2.0),
        );
        assert_eq!(plan.hands, HandSelection::Left);
    }

    #[test]
    fn the_speed_slider_moves_in_learn_and_is_locked_in_play() {
        let d = data(false, true);
        let mut plan = PlanState::new(PlayMode::Practice);
        let l = layout(shell_layout(1920.0).content, false, false, true);
        // The far left of the track: 50%.
        let left = (l.speed.x + 14.0, l.speed.bottom() - 22.0);
        click(&d, &mut plan, 1920.0, left);
        assert_eq!(plan.speed_percent(), 50.0);
        plan.set_mode(PlayMode::Play);
        let lp = layout(shell_layout(1920.0).content, false, true, true);
        click(
            &d,
            &mut plan,
            1920.0,
            (lp.speed.x + 14.0, lp.speed.bottom() - 22.0),
        );
        assert_eq!(plan.speed_percent(), 100.0, "Play mode keeps full speed");
    }

    #[test]
    fn tab_reaches_every_control() {
        let d = data(true, true);
        let mut plan = PlanState::new(PlayMode::Learn);
        let tab = keys(&[crate::gfx::KeyCode::Tab]);
        let inputs = vec![tab.clone(); 12];
        let layout_ = shell_layout(1920.0);
        let mut images = ImageCache::new(4);
        let mut ui = DetailsUi::default();
        kit::reset();
        let mut seen = std::collections::HashSet::new();
        for input in inputs {
            frame(input, || {
                let summary = plan.summary();
                draw(
                    &mut ui,
                    &d,
                    &mut plan,
                    &section_of(),
                    &summary,
                    "Library",
                    &[Overflow::Share],
                    &mut images,
                    layout_.content,
                    layout_.rail,
                    &mut side_of(true, BoardMode::Ranked),
                );
                if let Some(f) = kit::focused() {
                    seen.insert(f);
                }
            });
        }
        kit::reset();
        // Back, Start, Resume, three modes, hands, speed.
        assert!(seen.len() >= 8, "{} focus stops", seen.len());
    }

    /// Draw the page in a plain egui pass at virtual width `w`; returns the shape count.
    fn draw_headless(d: &SongDetailsData, plan: &mut PlanState, kind: ThemeKind, w: f32) -> usize {
        draw_headless_with(d, plan, kind, w, BoardMode::Ranked, true)
    }

    fn draw_headless_with(
        d: &SongDetailsData,
        plan: &mut PlanState,
        kind: ThemeKind,
        w: f32,
        mode: BoardMode,
        hands: bool,
    ) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let layout = shell_layout(w);
        let mut images = ImageCache::new(4);
        let mut ui = DetailsUi::default();
        let mut side = side_of(hands, mode);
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
                    kit::begin_frame_with(FrameInput::default());
                    let summary = plan.summary();
                    draw(
                        &mut ui,
                        d,
                        plan,
                        &section_of(),
                        &summary,
                        "Home",
                        &[Overflow::Share, Overflow::EditRecording],
                        &mut images,
                        layout.content,
                        layout.rail,
                        &mut side,
                    );
                    kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        kit::reset();
        shapes
    }

    fn plans() -> Vec<(&'static str, PlanState)> {
        let mut looped = PlanState::new(PlayMode::Learn);
        looped.loop_bars = Some((9, 16));
        let mut play = PlanState::new(PlayMode::Learn);
        play.set_mode(PlayMode::Play);
        vec![
            ("learn", PlanState::new(PlayMode::Learn)),
            ("learn, loop", looped),
            ("play", play),
        ]
    }

    #[test]
    fn song_details_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1440.0, 1920.0] {
                for (resume, played) in [(true, true), (false, false)] {
                    for (name, mut plan) in plans() {
                        let shapes = draw_headless(&data(resume, played), &mut plan, kind, w);
                        assert!(
                            shapes > 30,
                            "{name} resume={resume} in {kind:?} at {w} drew {shapes} shapes"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn every_board_state_draws_in_every_theme() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1440.0, 1920.0] {
                for mode in [BoardMode::Ranked, BoardMode::SignedOut, BoardMode::Local] {
                    for hands in [true, false] {
                        let shapes = draw_headless_with(
                            &data(false, true),
                            &mut PlanState::new(PlayMode::Learn),
                            kind,
                            w,
                            mode,
                            hands,
                        );
                        assert!(
                            shapes > 30,
                            "{mode:?} hands={hands} in {kind:?} at {w} drew {shapes} shapes"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn an_empty_board_and_many_tracks_draw() {
        use crate::scene::song_details::data::TrackRow;
        let ctx = egui::Context::default();
        ctx.set_fonts(crate::gfx::font_definitions());
        let w = 1440.0;
        let layout = shell_layout(w);
        let mut side = side_of(true, BoardMode::Local);
        side.runs.clear();
        side.tracks.rows = (0..20)
            .map(|i| TrackRow {
                track_id: i,
                name: format!("Track {}", i + 1),
                instrument: "Drums".into(),
                visible: i % 2 == 0,
                drums: false,
                ..Default::default()
            })
            .collect();
        let mut images = ImageCache::new(4);
        let mut ui = DetailsUi::default();
        let mut plan = PlanState::new(PlayMode::Learn);
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w, crate::gfx::VIRTUAL_H),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |egui_ui| {
            crate::gfx::begin_frame(egui_ui.ctx());
            crate::gfx::set_virtual_camera(w);
            kit::begin_frame_with(FrameInput::default());
            let summary = plan.summary();
            draw(
                &mut ui,
                &data(false, true),
                &mut plan,
                &section_of(),
                &summary,
                "Library",
                &[],
                &mut images,
                layout.content,
                layout.rail,
                &mut side,
            );
            kit::end_frame();
            crate::gfx::end_frame();
        });
        out.textures_delta.clear();
        kit::reset();
        assert!(out.shapes.len() > 30);
    }

    #[test]
    fn song_details_draws_with_reduce_motion() {
        let total = crate::ui::theme::with_reduce_motion(true, || {
            draw_headless(
                &data(true, true),
                &mut PlanState::new(PlayMode::Learn),
                ThemeKind::Dark,
                1920.0,
            )
        });
        assert!(total > 0);
    }

    #[test]
    fn a_long_title_and_no_composer_still_draw() {
        let mut d = data(true, true);
        d.title =
            "Piano Sonata No. 14 in C-sharp minor, Op. 27 No. 2, \"Moonlight\" (first movement)"
                .into();
        d.overline = None;
        for w in [1440.0, 1920.0] {
            assert!(
                draw_headless(&d, &mut PlanState::new(PlayMode::Learn), ThemeKind::Dark, w) > 30
            );
        }
    }
}

#[cfg(test)]
pub(crate) mod snapshot {
    /// 48 bars of a made-up density, so the strip looks like a real song.
    pub(super) fn mockup_section() -> super::SectionData {
        let s = crate::scene::song_details::data::tests::song();
        let density = (0..48u32)
            .map(|i| 0.25 + 0.75 * (((i * 37 + 11) % 17) as f32 / 16.0))
            .collect();
        super::SectionData {
            density,
            bars: crate::coach::bars::BarMap::from_file(&s.file),
        }
    }

    use super::tests::{data, side_of};
    use super::*;
    use crate::coach::analysis::RunPoint;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::{DeviceStatus, SidebarItem, shell_layout, sidebar};

    fn render_png(
        d: &SongDetailsData,
        plan: &mut PlanState,
        kind: ThemeKind,
        w: f32,
        mode: BoardMode,
    ) -> image::RgbaImage {
        render_view_png(d, plan, kind, w, mode, None)
    }

    /// `render_png` with another Progress view than the mockup's.
    fn render_view_png(
        d: &SongDetailsData,
        plan: &mut PlanState,
        kind: ThemeKind,
        w: f32,
        mode: BoardMode,
        progress: Option<ProgressView>,
    ) -> image::RgbaImage {
        let mut side = side_of(true, mode);
        if let Some(progress) = progress {
            side.progress = progress;
        }
        render_side_png(d, plan, kind, w, &mut side)
    }

    fn render_side_png(
        d: &SongDetailsData,
        plan: &mut PlanState,
        kind: ThemeKind,
        w: f32,
        side: &mut SideData,
    ) -> image::RgbaImage {
        kit::reset();
        let layout = shell_layout(w);
        let mut images = ImageCache::new(8);
        let mut ui = DetailsUi::default();
        let device = DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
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
                    kit::begin_frame_with(FrameInput::default());
                    images.poll();
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, bg);
                    sidebar(&layout, SidebarItem::Library, &device, &Default::default());
                    let summary = plan.summary();
                    draw(
                        &mut ui,
                        d,
                        plan,
                        &mockup_section(),
                        &summary,
                        "Library",
                        &[Overflow::Share],
                        &mut images,
                        layout.content,
                        layout.rail,
                        side,
                    );
                    kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        kit::reset();
        image
    }

    /// A piece for piano with violins that come in late, and drums: the page's Tracks card.
    fn orchestra() -> (SongDetailsData, SideData) {
        const BEAT: u32 = 480;
        let track = |name: &str, channel: u8, program: u8, from: u32, to: u32, pitch: u8| {
            let mut t = vec![0, 0xFF, 0x03, name.len() as u8];
            t.extend(name.as_bytes());
            t.extend([0, 0xC0 | channel, program]);
            let mut at = 0;
            // A note every other beat, with a rest of eight beats now and then.
            for beat in (from..to).step_by(2).filter(|b| (b / 8) % 7 != 4) {
                let mut delta = Vec::new();
                let mut v = beat * BEAT - at;
                delta.push((v & 0x7F) as u8);
                while v > 0x7F {
                    v >>= 7;
                    delta.insert(0, (v & 0x7F) as u8 | 0x80);
                }
                t.extend(delta);
                t.extend([0x90 | channel, pitch + (beat % 5) as u8, 80]);
                t.extend([0x83, 0x60, 0x80 | channel, pitch + (beat % 5) as u8, 0]);
                at = beat * BEAT + 480;
            }
            t.extend([0, 0xFF, 0x2F, 0]);
            t
        };
        let tracks = [
            track("Piano, upper staff", 0, 0, 2, 280, 72),
            track("Piano, lower staff", 1, 0, 8, 280, 43),
            track("Violins", 2, 48, 124, 270, 64),
            track("Drums", 9, 0, 88, 260, 38),
        ];
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, tracks.len() as u8, 0x01, 0xE0]);
        for t in tracks {
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        let file = midi_file::MidiFile::from_bytes("Ode to Joy", &bytes).unwrap();
        let mut song = crate::song::Song::new(file);
        song.path = Some("/music/Ode to Joy.mid".into());
        let mut entry = crate::scene::song_details::data::tests::entry();
        entry.name = "Ode to Joy".into();
        entry.composer = Some("Ludwig van Beethoven".into());
        entry.track_count = 4;
        entry.duration_secs = 140;
        let d = SongDetailsData::build(&entry, &song, None, &mockup_section().bars);
        let mut side = side_of(true, BoardMode::Ranked);
        side.tracks = TracksData::new(&song);
        (d, side)
    }

    /// `cargo test -p neothesia write_song_details_pngs -- --ignored`; set `DETAILS_PNG_DIR`
    /// to write somewhere other than `design/studio-stage/1`.
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_song_details_pngs() {
        let out = std::env::var_os("DETAILS_PNG_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/1")
            });
        std::fs::create_dir_all(&out).unwrap();
        let mut learn = PlanState::new(PlayMode::Learn);
        learn.loop_bars = Some((9, 16));
        // Dark and light: the ranking. High contrast: the player's own runs (no server). The
        // dark page has no loop, so every weak column shows.
        render_png(
            &data(true, true),
            &mut PlanState::new(PlayMode::Learn),
            ThemeKind::Dark,
            1920.0,
            BoardMode::Ranked,
        )
        .save(out.join("song-details-dark.png"))
        .unwrap();
        render_png(
            &data(true, true),
            &mut learn,
            ThemeKind::Light,
            1920.0,
            BoardMode::Ranked,
        )
        .save(out.join("song-details-light.png"))
        .unwrap();
        render_png(
            &data(true, true),
            &mut learn,
            ThemeKind::HighContrast,
            1920.0,
            BoardMode::Local,
        )
        .save(out.join("song-details-high_contrast.png"))
        .unwrap();
        // The narrow layout in Play mode, signed out.
        let mut play = PlanState::new(PlayMode::Learn);
        play.set_mode(PlayMode::Play);
        play.hands = crate::common::HandSelection::Right;
        render_png(
            &data(false, true),
            &mut play,
            ThemeKind::Light,
            1440.0,
            BoardMode::SignedOut,
        )
        .save(out.join("song-details-rail-light.png"))
        .unwrap();
        let points = [34.0, 30.0, 26.0, 27.0, 22.0, 19.0]
            .map(|r| RunPoint {
                error_rate: r / 100.0,
                speed: 1.0,
            })
            .to_vec();
        for (name, view) in [
            ("clean", ProgressView::Clean { points }),
            ("locked", ProgressView::Locked { runs: 1 }),
        ] {
            render_view_png(
                &data(true, true),
                &mut PlanState::new(PlayMode::Learn),
                ThemeKind::Dark,
                1920.0,
                BoardMode::Ranked,
                Some(view),
            )
            .save(out.join(format!("song-details-progress-{name}-dark.png")))
            .unwrap();
        }
        // Several instruments: each track's hand, where it plays and when it starts.
        let (d, mut side) = orchestra();
        render_side_png(
            &d,
            &mut PlanState::new(PlayMode::Learn),
            ThemeKind::Dark,
            1920.0,
            &mut side,
        )
        .save(out.join("song-details-orchestra-dark.png"))
        .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let mut learn = PlanState::new(PlayMode::Learn);
        learn.loop_bars = Some((9, 16));
        let mut play = PlanState::new(PlayMode::Learn);
        play.set_mode(PlayMode::Play);
        play.hands = crate::common::HandSelection::Right;
        vec![
            (
                "song-details-130-dark.png",
                render_png(
                    &data(true, true),
                    &mut learn,
                    ThemeKind::Dark,
                    1920.0,
                    BoardMode::Ranked,
                ),
            ),
            (
                "song-details-130-rail-dark.png",
                render_png(
                    &data(false, true),
                    &mut play,
                    ThemeKind::Dark,
                    1440.0,
                    BoardMode::SignedOut,
                ),
            ),
        ]
    }
}
