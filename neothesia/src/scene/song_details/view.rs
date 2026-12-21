//! Song details' painting and widgets. Pure of `Context`: it reads a [`SongDetailsData`],
//! edits the [`PlanState`] and says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{
    Overflow, PlanState, SPEED_MAX, SPEED_MIN, SPEED_STEP, ScoreLine, SongDetailsData, bar_at_x, bar_density,
    bucket_density, bucketing, drag_select, section_label,
};
use crate::coach::bars::BarMap;
use crate::common::{HandSelection, PlayMode};
use crate::gfx::{
    KeyCode, WHITE, draw_image_cover_corners, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    draw_shadow, draw_styled, draw_styled_ellipsized, draw_wrapped, text_width,
};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp,
};
use crate::ui::kit::overlay::{MenuItem, MenuSpec, OverlayResult, Overlays};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, card_shadow, chip, chip_width, paint_card, star_rating,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::{CoverState, ImageCache, paint_generated_cover};
use crate::ui::kit::interact::{
    interact, paint_focus_ring, pop_pointer_clip, push_pointer_clip,
};
use crate::ui::kit::segmented::{segmented, slider};
use crate::ui::kit::{focus, input};
use crate::ui::kit::WidgetId;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};
use neothesia_core::design::studio::ThemeKind;

const BACK_H: f32 = 44.0;
const BACK_GAP: f32 = 12.0;
const MODE_H: f32 = 112.0;
const MODE_GAP: f32 = 12.0;
const MODE_GAP_RAIL: f32 = 10.0;
const LABEL_H: f32 = 20.0;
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
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct DetailsUi {
    pub overlays: Overlays,
    /// The bar a section drag started on.
    drag_from: Option<u32>,
}

/// What the section strip draws: the notes in each bar, and the bar map for its times.
pub struct SectionData {
    pub density: Vec<f32>,
    pub bars: BarMap,
}

impl SectionData {
    pub fn new(file: &midi_file::MidiFile, bars: BarMap) -> Self {
        Self { density: bar_density(file, &bars), bars }
    }

    pub fn total(&self) -> u32 {
        self.density.len().max(1) as u32
    }
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("details").with(name)
}

/// The mode cards: mode, icon and the copy under the name.
pub const MODES: [(PlayMode, Icon, &str); 3] = [
    (PlayMode::Learn, Icon::Clock, "Waits for you at every note."),
    (PlayMode::Practice, Icon::Keys, "Real time, at any speed."),
    (PlayMode::Play, Icon::Trophy, "Full speed, scored and ranked."),
];

/// "Play mode runs at full speed so scores are fair. Use Learn to slow down."
pub const LOCK_COPY: &str = "Play mode runs at full speed so scores are fair. Use Learn to slow down.";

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
    let (hero_h, hero_gap, actions_w) = if rail { (240.0, 36.0, 240.0) } else { (300.0, 44.0, 300.0) };
    let card_gap = if rail { 22.0 } else { space::CARD_GAP };

    let back = Rect::new(x - 20.0, top, 160.0, BACK_H);
    let hero_y = back.bottom() + BACK_GAP;
    let cover = Rect::new(x, hero_y, hero_h, hero_h);
    let actions = Rect::new(x + w - actions_w, hero_y, actions_w, hero_h);
    let info_x = cover.right() + hero_gap;
    let info = Rect::new(info_x, hero_y, (actions.x - hero_gap - info_x).max(0.0), hero_h);

    let cards_y = hero_y + hero_h + card_gap;
    let cards = Rect::new(x, cards_y, w, (content.bottom() - space::PAGE_TOP - cards_y).max(0.0));
    let weights: [f32; 2] = if rail { [1.2, 0.8] } else { [1.15, 0.85] };
    let cols = cards.columns(&weights, card_gap);
    let (left_card, right_col) = (cols[0], cols[1]);

    let inner = left_card.inset(space::CARD_PAD);
    let mut y = inner.y;
    let heading = Rect::new(inner.x, y, inner.w, TextStyle::H2.spec().line_height);
    y = heading.bottom() + HEADING_GAP;
    let mode_label = Rect::new(inner.x, y, inner.w, LABEL_H);
    y = mode_label.bottom() + LABEL_GAP;
    let gap = if rail { MODE_GAP_RAIL } else { MODE_GAP };
    let mode_w = ((inner.w - 2.0 * gap) / 3.0).max(0.0);
    let modes = std::array::from_fn(|i| Rect::new(inner.x + i as f32 * (mode_w + gap), y, mode_w, MODE_H));
    y += MODE_H + SECTION_GAP;
    let col_gap = if rail { 24.0 } else { 28.0 };
    let (hands, speed) = if show_hands {
        let half = ((inner.w - col_gap) / 2.0).max(0.0);
        (
            Rect::new(inner.x, y, half, CONTROLS_H),
            Rect::new(inner.x + half + col_gap, y, half, CONTROLS_H),
        )
    } else {
        (Rect::new(inner.x, y, 0.0, 0.0), Rect::new(inner.x, y, inner.w, CONTROLS_H))
    };
    y += CONTROLS_H;
    let lock = locked.then(|| {
        let r = Rect::new(inner.x, y + LOCK_GAP, inner.w, LOCK_H);
        y = r.bottom();
        r
    });
    y += SECTION_GAP;
    let strip = Rect::new(inner.x, y, inner.w, STRIP_H.min((inner.bottom() - y).max(0.0)));
    Layout { back, cover, info, actions, left_card, right_col, heading, mode_label, modes, hands, speed, lock, strip }
}

fn card_chrome(rect: Rect) {
    paint_card(rect, true);
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::CARD, 1.0, c(theme().border));
    }
}

fn paint_cover(rect: Rect, cover: Option<&CoverState>, seed: &str) {
    if let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::HERO, s);
    }
    match cover {
        Some(CoverState::Ready(handle)) => {
            draw_image_cover_corners(handle, rect.x, rect.y, rect.w, rect.h, [radius::HERO; 4], WHITE);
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
    show_hands: bool,
) -> Outcome {
    ui.overlays.handle_escape();
    // Nothing outside the content area gets the pointer (the sidebar owns its own).
    push_pointer_clip(content);
    let l = layout(content, rail, plan.speed_locked(), show_hands);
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

    how_youll_play(ui, plan, section, &l);
    if let Some(OverlayResult::MenuChose(i)) = ui.overlays.draw() {
        out.overflow = overflow.get(i).copied();
    }
    pop_pointer_clip();
    out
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
    let total = if has_over { LABEL_H + gap } else { 0.0 } + title_h + gap + CHIP_H + gap + score_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);
    if let Some(over) = &data.overline {
        draw_styled_ellipsized(over, area.x, y, area.w, TextStyle::Overline, c(p.accent_text));
        y += LABEL_H + gap;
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
    star_rating(cx, y + (TextStyle::H2.spec().line_height - star_size) / 2.0, star_size, s.stars, 5);
    cx += 5.0 * star_size + 4.0 * space::S4 + space::S12 + 2.0;
    draw_styled_ellipsized(&s.note, cx, y + 4.0, (x + w - cx).max(0.0), TextStyle::Small, muted);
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
    let total = start_h + gap + if data.resume.is_some() { resume_h + gap } else { 0.0 } + caption_h;
    let mut y = area.y + ((area.h - total) / 2.0).max(0.0);

    let start = ButtonProps {
        label: "Start",
        kind: ButtonKind::Primary,
        size: ButtonSize::Large,
        icon: Some(Icon::Play),
        ..ButtonProps::default()
    };
    let more_w = if overflow.is_empty() { 0.0 } else { MORE_SIZE + space::S8 };
    let started = button(id("start"), Rect::new(area.x, y, area.w - more_w, start_h), &start).clicked;
    let mut more = None;
    if !overflow.is_empty() {
        let rect = Rect::new(area.right() - MORE_SIZE, y + (start_h - MORE_SIZE) / 2.0, MORE_SIZE, MORE_SIZE);
        if icon_button(id("more"), rect, Icon::More, "More actions", ButtonKind::Secondary, true).clicked {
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
    let text = crate::gfx::ellipsize(summary, TextStyle::Caption, area.w);
    let tw = text_width(&text, TextStyle::Caption);
    draw_styled(&text, area.x + (area.w - tw) / 2.0, y, TextStyle::Caption, c(theme().text_muted));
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

fn how_youll_play(ui: &mut DetailsUi, plan: &mut PlanState, section: &SectionData, l: &Layout) {
    let p = theme();
    card_chrome(l.left_card);
    draw_styled_ellipsized("How you'll play", l.heading.x, l.heading.y, l.heading.w, TextStyle::H2, c(p.text));
    draw_styled("Mode", l.mode_label.x, l.mode_label.y, TextStyle::Overline, c(p.text_muted));
    for (i, (mode, icon, copy)) in MODES.iter().enumerate() {
        if mode_card(id("mode").with(i), l.modes[i], *mode, *icon, copy, plan.mode == *mode) {
            plan.set_mode(*mode);
        }
    }

    if l.hands.w > 0.0 {
        draw_styled("Hands", l.hands.x, l.hands.y, TextStyle::Overline, c(p.text_muted));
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
        draw_icon(Icon::Lock, lock.x + 9.0, lock.y + lock.h / 2.0, 18.0, c(p.text_muted));
        draw_wrapped(LOCK_COPY, lock.x + 28.0, lock.y, lock.w - 28.0, TextStyle::Small, c(p.text_muted), Some(1));
    }
    section_strip(ui, plan, section, l.strip);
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
    let bars = Rect::new(plot.x + 12.0, plot.y + 10.0, (plot.w - 24.0).max(0.0), (plot.h - 20.0).max(0.0));
    let caption = Rect::new(strip.x, plot.bottom() + STRIP_CAPTION_GAP, strip.w, 20.0);
    StripRects { label, plot, bars, caption }
}

/// The x range a selection covers inside `bars`.
fn selection_x(sel: (u32, u32), bars: Rect, total: u32) -> (f32, f32) {
    let per_bar = bars.w / total.max(1) as f32;
    (bars.x + (sel.0 - 1) as f32 * per_bar, bars.x + sel.1 as f32 * per_bar)
}

fn paint_strip(plan: &PlanState, section: &SectionData, r: &StripRects, dim: bool, focused: bool) {
    let p = theme();
    let total = section.total();
    let sel = plan.loop_bars.map(|(a, b)| drag_select(a, b, total));
    let fade = |mut col: crate::gfx::Color| {
        if dim {
            col.a *= 0.45;
        }
        col
    };
    draw_rounded_rectangle(r.plot.x, r.plot.y, r.plot.w, r.plot.h, radius::CONTROL, fade(c(p.bg)));
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(r.plot.x, r.plot.y, r.plot.w, r.plot.h, radius::CONTROL, 1.0, fade(c(p.border)));
    }
    let sel_x = sel.map(|s| selection_x(s, r.bars, total));
    if let Some((x0, x1)) = sel_x {
        let mut tint = c(p.accent);
        tint.a = 0.12;
        draw_rounded_rectangle(x0, r.plot.y + 4.0, x1 - x0, r.plot.h - 8.0, radius::CHIP, fade(tint));
    }

    let (per, cols) = bucketing(total);
    let heights = bucket_density(&section.density, per);
    let col_w = r.bars.w / cols as f32;
    let gap = if col_w >= 6.0 { 3.0 } else { 1.0 };
    for (i, h) in heights.iter().enumerate() {
        let first = i as u32 * per + 1;
        let last = (first + per - 1).min(total);
        let inside = sel.is_some_and(|(a, b)| first <= b && last >= a);
        let color = if inside { c(p.accent) } else { lerp(c(p.bg), c(p.text_muted), 0.55) };
        let bar_h = (h.clamp(0.0, 1.0) * r.bars.h).max(4.0);
        let x = r.bars.x + i as f32 * col_w;
        draw_rounded_rectangle(x, r.bars.bottom() - bar_h, (col_w - gap).max(1.0), bar_h, 2.0, fade(color));
    }
    if let Some((x0, x1)) = sel_x {
        draw_rounded_rectangle_lines(x0, r.plot.y + 4.0, x1 - x0, r.plot.h - 8.0, radius::CHIP, 2.0, fade(c(p.accent)));
    }
    if focused {
        paint_focus_ring(r.plot, radius::CONTROL, c(p.surface));
    }
}

/// "Practice a section": label and Clear link, the bar strip and its caption. Drag to pick
/// bars; with the strip focused, Shift+Left/Right extend the section and Escape clears it.
fn section_strip(ui: &mut DetailsUi, plan: &mut PlanState, section: &SectionData, strip: Rect) {
    if strip.w <= 0.0 || strip.h < STRIP_H {
        return;
    }
    let p = theme();
    let r = strip_rects(strip);
    let total = section.total();
    let enabled = plan.mode != PlayMode::Play;
    let sid = id("section");

    // Label row: "Practice a section" left, the section and a Clear link right.
    draw_styled("Practice a section", r.label.x, r.label.y, TextStyle::Overline, c(p.text_muted));
    let sel = plan.loop_bars.map(|(a, b)| drag_select(a, b, total));
    let text = section_label(sel, &section.bars);
    let style = TextStyle::Small;
    let line_h = style.spec().line_height;
    let text_y = r.label.y + (r.label.h - line_h) / 2.0;
    let clear_w = text_width("Clear", style);
    let show_clear = sel.is_some() && enabled;
    let link_gap = 14.0;
    let mut right = r.label.right();
    if show_clear {
        let hit = Rect::new(right - clear_w - 16.0, r.label.y + (r.label.h - size::HIT_MIN) / 2.0, clear_w + 16.0, size::HIT_MIN);
        let res = interact(sid.with("clear"), hit, true, true);
        let color = if res.hovered { c(p.accent_hover) } else { c(p.accent_text) };
        draw_styled("Clear", right - clear_w, text_y, style, color);
        if res.visual.focused {
            paint_focus_ring(Rect::new(right - clear_w - 4.0, text_y, clear_w + 8.0, line_h), radius::CHIP, c(p.surface));
        }
        if res.clicked {
            plan.loop_bars = None;
        }
        right -= clear_w + link_gap;
    }
    let label_color = if sel.is_some() && enabled { c(p.text) } else { c(p.text_muted) };
    let shown = crate::gfx::ellipsize(&text, style, (right - r.label.x - 220.0).max(0.0));
    draw_styled(&shown, right - text_width(&shown, style), text_y, style, label_color);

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
            if !inp.primary_down {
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
    paint_strip(plan, section, &r, !enabled, res.visual.focused);

    // Captions under the plot.
    let muted = c(p.text_muted);
    let cap = TextStyle::Caption;
    let (left, mid, end) = ("Bar 1".to_string(), centre_caption(enabled), format!("Bar {total}"));
    draw_styled(&left, r.caption.x, r.caption.y, cap, muted);
    let ew = text_width(&end, cap);
    draw_styled(&end, r.caption.right() - ew, r.caption.y, cap, muted);
    let room = (r.caption.w - text_width(&left, cap) - ew - 2.0 * space::S16).max(0.0);
    let mid = crate::gfx::ellipsize(mid, cap, room);
    let mw = text_width(&mid, cap);
    draw_styled(&mid, r.caption.x + (r.caption.w - mw) / 2.0, r.caption.y, cap, muted);
}

fn centre_caption(enabled: bool) -> &'static str {
    if enabled { "Drag to pick bars. Loops until you stop." } else { "Loops are off in Play mode." }
}

/// One mode choice. Returns whether it was clicked.
fn mode_card(wid: WidgetId, rect: Rect, mode: PlayMode, icon: Icon, copy: &str, selected: bool) -> bool {
    let p = theme();
    let res = interact(wid, rect, true, true);
    let hover = res.visual.hover.clamp(0.0, 1.0);
    let base = if selected { c(p.accent_soft) } else { lerp(c(p.surface_raised), c(p.surface_hover), hover) };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, base);
    if selected {
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, 2.0, c(p.accent));
    } else if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, 1.0, c(p.border));
    }
    let pad = 18.0;
    let head_h = TextStyle::BodyStrong.spec().line_height;
    let y = rect.y + 16.0;
    draw_icon(icon, rect.x + pad + 11.0, y + head_h / 2.0, 22.0, if selected { c(p.accent_text) } else { c(p.text) });
    draw_styled_ellipsized(mode.label(), rect.x + pad + 32.0, y, (rect.w - 2.0 * pad - 32.0).max(0.0), TextStyle::BodyStrong, c(p.text));
    let desc = if selected { c(p.text) } else { c(p.text_muted) };
    draw_wrapped(copy, rect.x + pad, y + head_h + 4.0, (rect.w - 2.0 * pad).max(0.0), TextStyle::Small, desc, Some(2));
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    res.clicked
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::PlayMode;
    use crate::progress::store::ResumeRecord;
    use crate::scene::song_details::data::tests::{entry, song};
    use crate::scene::song_details::data::SongDetailsData;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::shell_layout;
    use crate::coach::bars::BarMap;
    use crate::gfx::KeyCode;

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
    fn frames(inputs: &[FrameInput], data: &SongDetailsData, plan: &mut PlanState, w: f32) -> Vec<Outcome> {
        let layout = shell_layout(w);
        let mut ui = DetailsUi::default();
        let mut images = ImageCache::new(4);
        kit::reset();
        let mut outs = Vec::new();
        for input in inputs {
            frame(input.clone(), || {
                let summary = plan.summary();
                outs.push(draw(&mut ui, data, plan, &section_of(), &summary, "Library", &[], &mut images, layout.content, layout.rail, true));
            });
        }
        kit::reset();
        outs
    }

    fn held(x: f32, y: f32) -> FrameInput {
        FrameInput { primary_down: true, ..at(x, y) }
    }

    fn strip_plot(w: f32, plan: &PlanState) -> StripRects {
        let l = layout(shell_layout(w).content, w < 1600.0, plan.speed_locked(), true);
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
            frames(&[at(x0, y), press(x0, y), held(x1, y), release(x1, y)], &d, &mut plan, 1440.0);
            assert_eq!(plan.loop_bars, Some(want), "drag {from} to {to}");
        }
    }

    #[test]
    fn the_summary_follows_the_strip() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Learn);
        let r = strip_plot(1440.0, &plan);
        let y = r.bars.y + 20.0;
        let (x0, x1) = (bar_x(&r, 2, 4), bar_x(&r, 3, 4));
        frames(&[at(x0, y), press(x0, y), held(x1, y), release(x1, y)], &d, &mut plan, 1440.0);
        assert!(plan.summary().ends_with("bars 2\u{2013}3"), "{}", plan.summary());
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
        let inputs = [at(x, y), press(x, y), release(x, y), shift_keys(&[KeyCode::Right]), shift_keys(&[KeyCode::Right]), keys(&[KeyCode::Escape])];
        let mut seen = Vec::new();
        for input in inputs {
            frame(input, || {
                let summary = plan.summary();
                draw(&mut ui, &d, &mut plan, &section, &summary, "Library", &[], &mut images, layout_.content, layout_.rail, true);
                escape_free = kit::focus::consume_unclaimed(KeyCode::Escape);
            });
            seen.push((plan.loop_bars, escape_free));
        }
        kit::reset();
        assert_eq!(seen[2].0, Some((2, 2)));
        assert_eq!(seen[3].0, Some((2, 3)));
        assert_eq!(seen[4].0, Some((2, 4)));
        assert_eq!(seen[5].0, None, "Escape clears the section");
        assert!(!seen[5].1, "and the strip claimed it, so Back does not fire");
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
        for input in [at(x, y), press(x, y), release(x, y), keys(&[KeyCode::Escape])] {
            if input.keys.contains(&KeyCode::Escape) {
                plan.loop_bars = None;
            }
            frame(input, || {
                let summary = plan.summary();
                draw(&mut ui, &d, &mut plan, &section, &summary, "Library", &[], &mut images, layout_.content, layout_.rail, true);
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
        frames(&[at(x, y), press(x, y), release(x, y)], &d, &mut plan, 1440.0);
        assert_eq!(plan.loop_bars, None);
    }

    #[test]
    fn in_play_mode_the_strip_ignores_the_pointer() {
        let d = data(false, false);
        let mut plan = PlanState::new(PlayMode::Play);
        let r = strip_plot(1440.0, &plan);
        let y = r.bars.y + 20.0;
        let (x0, x1) = (bar_x(&r, 1, 4), bar_x(&r, 3, 4));
        frames(&[at(x0, y), press(x0, y), held(x1, y), release(x1, y)], &d, &mut plan, 1440.0);
        assert_eq!(plan.loop_bars, None);
        assert_eq!(centre_caption(false), "Loops are off in Play mode.");
    }

    fn centre(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn click(data: &SongDetailsData, plan: &mut PlanState, w: f32, at_: (f32, f32)) -> Outcome {
        let (x, y) = at_;
        let outs = frames(&[at(x, y), press(x, y), release(x, y)], data, plan, w);
        *outs.iter().find(|o| **o != Outcome::default()).unwrap_or(&Outcome::default())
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
                    assert!(r.x >= content.x && r.right() <= content.right() + 0.01, "{name} at {w}: {r:?}");
                    assert!(r.y >= content.y && r.bottom() <= content.bottom() + 0.01, "{name} at {w}: {r:?}");
                }
                assert!(l.left_card.right() < l.right_col.x, "the cards do not overlap");
                assert!(l.strip.bottom() <= l.left_card.bottom(), "the strip fits in the card at {w}");
                assert!(l.strip.h >= 76.0, "room for the strip at {w}: {}", l.strip.h);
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
        assert_eq!((wide.cover.w, wide.cover.h, wide.actions.w), (300.0, 300.0, 300.0));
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
        let start = click(&d, &mut plan, 1920.0, (l.actions.x + l.actions.w / 2.0, top + 36.0));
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
        for input in [at(x, y), press(x, y), release(x, y), at(x, y), keys(&[crate::gfx::KeyCode::Enter]), at(x, y)] {
            frame(input, || {
                let summary = plan.summary();
                let out = draw(&mut ui, &d, &mut plan, &section_of(), &summary, "Library", &items, &mut images, layout_.content, layout_.rail, true);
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
        click(&d, &mut plan, 1920.0, (seg.x + seg.w * 0.9, seg.y + seg.h / 2.0));
        assert_eq!(plan.hands, HandSelection::Right);
        click(&d, &mut plan, 1920.0, (seg.x + seg.w * 0.5, seg.y + seg.h / 2.0));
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
        click(&d, &mut plan, 1920.0, (lp.speed.x + 14.0, lp.speed.bottom() - 22.0));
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
                draw(&mut ui, &d, &mut plan, &section_of(), &summary, "Library", &[Overflow::Share], &mut images, layout_.content, layout_.rail, true);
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
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let layout = shell_layout(w);
        let mut images = ImageCache::new(4);
        let mut ui = DetailsUi::default();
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
                    kit::begin_frame_with(FrameInput::default());
                    let summary = plan.summary();
                    draw(&mut ui, d, plan, &section_of(), &summary, "Home", &[Overflow::Share, Overflow::EditRecording], &mut images, layout.content, layout.rail, true);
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
        vec![("learn", PlanState::new(PlayMode::Learn)), ("learn, loop", looped), ("play", play)]
    }

    #[test]
    fn song_details_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1440.0, 1920.0] {
                for (resume, played) in [(true, true), (false, false)] {
                    for (name, mut plan) in plans() {
                        let shapes = draw_headless(&data(resume, played), &mut plan, kind, w);
                        assert!(shapes > 30, "{name} resume={resume} in {kind:?} at {w} drew {shapes} shapes");
                    }
                }
            }
        }
    }

    #[test]
    fn song_details_draws_with_reduce_motion() {
        let total = crate::ui::theme::with_reduce_motion(true, || {
            draw_headless(&data(true, true), &mut PlanState::new(PlayMode::Learn), ThemeKind::Dark, 1920.0)
        });
        assert!(total > 0);
    }

    #[test]
    fn a_long_title_and_no_composer_still_draw() {
        let mut d = data(true, true);
        d.title = "Piano Sonata No. 14 in C-sharp minor, Op. 27 No. 2, \"Moonlight\" (first movement)".into();
        d.overline = None;
        for w in [1440.0, 1920.0] {
            assert!(draw_headless(&d, &mut PlanState::new(PlayMode::Learn), ThemeKind::Dark, w) > 30);
        }
    }
}

#[cfg(test)]
mod snapshot {
    /// 48 bars of a made-up density, so the strip looks like a real song.
    fn mockup_section() -> super::SectionData {
        let s = crate::scene::song_details::data::tests::song();
        let density = (0..48u32).map(|i| 0.25 + 0.75 * (((i * 37 + 11) % 17) as f32 / 16.0)).collect();
        super::SectionData { density, bars: crate::coach::bars::BarMap::from_file(&s.file) }
    }

    use super::tests::data;
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::shell::{DeviceStatus, SidebarItem, shell_layout, sidebar};

    fn render_png(d: &SongDetailsData, plan: &mut PlanState, kind: ThemeKind, w: f32) -> image::RgbaImage {
        kit::reset();
        let layout = shell_layout(w);
        let mut images = ImageCache::new(8);
        let mut ui = DetailsUi::default();
        let device = DeviceStatus { name: "Digital Piano".into(), detail: "USB MIDI \u{b7} ready".into(), connected: true };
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
                    sidebar(&layout, SidebarItem::Library, &device);
                    let summary = plan.summary();
                    draw(&mut ui, d, plan, &mockup_section(), &summary, "Library", &[Overflow::Share], &mut images, layout.content, layout.rail, true);
                    kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        kit::reset();
        image
    }

    /// `cargo test -p neothesia write_song_details_pngs -- --ignored`; set `DETAILS_PNG_DIR`
    /// to write somewhere other than `design/studio-stage/1`.
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_song_details_pngs() {
        let out = std::env::var_os("DETAILS_PNG_DIR")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/1"));
        std::fs::create_dir_all(&out).unwrap();
        let mut learn = PlanState::new(PlayMode::Learn);
        learn.loop_bars = Some((9, 16));
        render_png(&data(true, true), &mut learn, ThemeKind::Dark, 1920.0)
            .save(out.join("song-details-dark.png"))
            .unwrap();
        let mut play = PlanState::new(PlayMode::Learn);
        play.set_mode(PlayMode::Play);
        play.hands = crate::common::HandSelection::Right;
        render_png(&data(false, true), &mut play, ThemeKind::Light, 1440.0)
            .save(out.join("song-details-rail-light.png"))
            .unwrap();
        render_png(&data(true, true), &mut learn, ThemeKind::HighContrast, 1920.0)
            .save(out.join("song-details-high_contrast.png"))
            .unwrap();
    }
}
