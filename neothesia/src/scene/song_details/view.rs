//! Song details' painting and widgets. Pure of `Context`: it reads a [`SongDetailsData`],
//! edits the [`PlanState`] and says what the player chose, so tests can drive it headless.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::data::{Overflow, PlanState, SPEED_MAX, SPEED_MIN, SPEED_STEP, ScoreLine, SongDetailsData};
use crate::common::{HandSelection, PlayMode};
use crate::gfx::{
    WHITE, draw_image_cover_corners, draw_rounded_rectangle, draw_rounded_rectangle_lines,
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
/// The room kept for the section strip, which is drawn by a later task.
const STRIP_H: f32 = 110.0;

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

    how_youll_play(plan, &l);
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

fn how_youll_play(plan: &mut PlanState, l: &Layout) {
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
    // `l.strip` stays empty: the section strip is drawn here by a later task.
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
                outs.push(draw(&mut ui, data, plan, &summary, "Library", &[], &mut images, layout.content, layout.rail, true));
            });
        }
        kit::reset();
        outs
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
                let out = draw(&mut ui, &d, &mut plan, &summary, "Library", &items, &mut images, layout_.content, layout_.rail, true);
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
                draw(&mut ui, &d, &mut plan, &summary, "Library", &[Overflow::Share], &mut images, layout_.content, layout_.rail, true);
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
                    draw(&mut ui, d, plan, &summary, "Home", &[Overflow::Share, Overflow::EditRecording], &mut images, layout.content, layout.rail, true);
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
                    draw(&mut ui, d, plan, &summary, "Library", &[Overflow::Share], &mut images, layout.content, layout.rail, true);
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
