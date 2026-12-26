//! The top HUD: score card, title, control pill and close button.

use crate::common::HandSelection;
use crate::gfx::{
    Color, draw_circle, draw_rectangle, draw_rounded_rectangle, draw_styled,
    draw_styled_ellipsized, text_width, with_opacity,
};
use crate::ui::kit::Visual;
use crate::ui::kit::button::{ButtonKind, paint_icon_button, paint_play_button};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::overlay::paint_tooltip_below;
use crate::ui::kit::stage::{paint_floating_panel, paint_lock_badge, paint_toggle_chip};
use crate::ui::theme::{c, hand_color, theme};
use midi_file::Hand;
use neothesia_core::design::studio::{TextStyle, radius};

use super::layout::{HudLayout, Rect};
use super::logic::{self, Modal};
use super::pointer::{Pointer, interact, visual};
use super::{HudAction, HudView};

/// A control a lesson fixes draws at this opacity.
const LOCKED_ALPHA: f32 = 0.4;

/// The clickable controls of the top HUD.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    SpeedMinus,
    SpeedPlus,
    Play,
    Wait,
    Loop,
    Volume,
    Settings,
    Close,
    /// A part of the Hands control.
    Hands(HandSelection),
}

/// The parts of the Hands control, in the order they sit.
const HAND_PARTS: [(HandSelection, &str, Option<Hand>); 3] = [
    (HandSelection::Left, "L", Some(Hand::Left)),
    (HandSelection::Both, "L+R", None),
    (HandSelection::Right, "R", Some(Hand::Right)),
];

const CONTROLS: [Control; 11] = [
    Control::SpeedMinus,
    Control::SpeedPlus,
    Control::Play,
    Control::Wait,
    Control::Loop,
    Control::Volume,
    Control::Settings,
    Control::Close,
    Control::Hands(HandSelection::Left),
    Control::Hands(HandSelection::Both),
    Control::Hands(HandSelection::Right),
];

pub fn control_rect(l: &HudLayout, c: Control) -> Rect {
    match c {
        Control::SpeedMinus => l.speed_minus,
        Control::SpeedPlus => l.speed_plus,
        Control::Play => l.play,
        Control::Wait => l.wait,
        Control::Loop => l.looped,
        Control::Volume => l.volume,
        Control::Settings => l.settings,
        Control::Close => l.close,
        Control::Hands(HandSelection::Left) => l.hands[0],
        Control::Hands(HandSelection::Both) => l.hands[1],
        Control::Hands(HandSelection::Right) => l.hands[2],
    }
}

/// The control at (`x`, `y`). `hands` says whether the Hands control is shown.
pub fn control_at(l: &HudLayout, hands: bool, x: f32, y: f32) -> Option<Control> {
    CONTROLS
        .into_iter()
        .filter(|c| hands || !matches!(c, Control::Hands(_)))
        .find(|c| control_rect(l, *c).contains(x, y))
}

/// Controls a lesson rung fixes (the rung sets the speed, mode and passage).
fn is_locked_in_lessons(c: Control) -> bool {
    matches!(
        c,
        Control::SpeedMinus
            | Control::SpeedPlus
            | Control::Wait
            | Control::Loop
            | Control::Hands(_)
    )
}

pub fn action_for_control(c: Control, locked: bool) -> Option<HudAction> {
    if locked && is_locked_in_lessons(c) {
        return None;
    }
    Some(match c {
        Control::SpeedMinus => HudAction::SpeedSteps(-1),
        Control::SpeedPlus => HudAction::SpeedSteps(1),
        Control::Play => HudAction::TogglePause,
        Control::Wait => HudAction::ToggleWait,
        Control::Loop => HudAction::ToggleLoop,
        Control::Volume => HudAction::SetModal(Modal::Volume),
        Control::Settings => HudAction::SetModal(Modal::Settings),
        // The close button opens the pause card; leaving is the card's Leave button.
        Control::Close => HudAction::SetModal(Modal::Pause),
        Control::Hands(selection) => HudAction::SetHands(selection),
    })
}

/// What a press at (`x`, `y`) asks for.
pub fn action_for_click(
    l: &HudLayout,
    locked: bool,
    hands: bool,
    x: f32,
    y: f32,
) -> Option<HudAction> {
    action_for_control(control_at(l, hands, x, y)?, locked)
}

/// The speaker the volume button shows: crossed out while muted or silent.
pub fn speaker_icon(gain: f32, muted: bool) -> Icon {
    if muted || gain <= 0.0 {
        Icon::SpeakerOff
    } else {
        Icon::Speaker
    }
}

fn tooltip_for(c: Control, view: &HudView) -> (&'static str, Option<&'static str>) {
    if view.locked && is_locked_in_lessons(c) {
        return ("Locked in lessons", None);
    }
    match c {
        Control::SpeedMinus => ("Slower", Some("\u{2193}")),
        Control::SpeedPlus => ("Faster", Some("\u{2191}")),
        Control::Play if view.paused => ("Play", Some("Space")),
        Control::Play => ("Pause", Some("Space")),
        Control::Wait => ("Wait for my notes", Some("W")),
        Control::Loop => ("Loop four bars", Some("L")),
        Control::Volume => ("Volume", Some("M mutes")),
        Control::Settings => ("Settings", None),
        Control::Close => ("Pause menu", Some("Esc")),
        Control::Hands(HandSelection::Left) => ("Left hand", None),
        Control::Hands(HandSelection::Both) => ("Both hands", None),
        Control::Hands(HandSelection::Right) => ("Right hand", None),
    }
}

/// Draw the score card, title, control pill and close button. `fade` dims everything but
/// the score card; `tip` is the control to show a tooltip for.
pub fn render_top(l: &HudLayout, view: &HudView, p: &Pointer, fade: f32, tip: Option<Control>) {
    draw_score_card(l.score_card, view);
    with_opacity(fade, || {
        draw_title(l.title_area, view);
        draw_pill(l, view, p);
        if let Some(selected) = view.hands {
            draw_hand_switch(l, view.locked, selected, p);
        }
        let close = l.close.kit();
        paint_floating_panel(close, radius::CONTROL);
        paint_icon_button(
            close,
            Icon::Close,
            ButtonKind::Secondary,
            visual(interact(l.close, p, true), true, false),
        );
        // A dimmed HUD shows no tooltip.
        if let Some(c) = tip.filter(|_| logic::tooltip_alpha(fade) > 0.0) {
            let (text, key) = tooltip_for(c, view);
            paint_tooltip_below(control_rect(l, c).kit(), text, key);
        }
    });
}

/// The dot before L and R, and its gap to the letter.
const HAND_DOT: f32 = 8.0;
const HAND_DOT_GAP: f32 = 5.0;

/// The Hands control: `L`, `L+R`, `R`, the chosen part filled. A lesson greys it.
fn draw_hand_switch(l: &HudLayout, locked: bool, selected: HandSelection, p: &Pointer) {
    let pal = theme();
    let [first, _, last] = l.hands;
    let all = Rect::new(first.x, first.y, last.right() - first.x, first.h);
    with_opacity(if locked { LOCKED_ALPHA } else { 1.0 }, || {
        paint_floating_panel(all.kit(), radius::CONTROL);
        for ((selection, label, hand), r) in HAND_PARTS.into_iter().zip(l.hands) {
            let on = selection == selected;
            let hovered = interact(r, p, !locked).hovered;
            if on || hovered {
                let fill = if on {
                    pal.accent_soft
                } else {
                    pal.surface_hover
                };
                draw_rounded_rectangle(
                    r.x + 2.0,
                    r.y + 2.0,
                    r.w - 4.0,
                    r.h - 4.0,
                    radius::CHIP,
                    c(fill),
                );
            }
            let style = TextStyle::BodyStrong;
            let dot = hand.map_or(0.0, |_| HAND_DOT + HAND_DOT_GAP);
            let (cx, cy) = r.center();
            let x = cx - (dot + text_width(label, style)) / 2.0;
            if let Some(hand) = hand {
                draw_circle(x + HAND_DOT / 2.0, cy, HAND_DOT / 2.0, c(hand_color(hand)));
            }
            draw_styled(
                label,
                x + dot,
                cy - style.spec().line_height / 2.0,
                style,
                c(if on { pal.accent_text } else { pal.text }),
            );
        }
    });
    if locked {
        paint_lock_badge(all.right() - 4.0, all.y + 4.0);
    }
}

const CARD_PAD: f32 = 22.0;
const CARD_ROW_GAP: f32 = 12.0;
/// The streak's flame, and the width it and its gap take before the number.
const FLAME: f32 = 18.0;
const FLAME_GAP: f32 = 6.0;
/// The divider sits this share of the card's inner width from its left edge.
const COLUMN_SHARE: f32 = 0.4;
const COLUMN_GAP: f32 = 20.0;

fn draw_score_card(card: Rect, view: &HudView) {
    let pal = theme();
    paint_floating_panel(card.kit(), radius::CARD);
    let (x0, inner_w) = (card.x + CARD_PAD, card.w - 2.0 * CARD_PAD);
    let overline = TextStyle::Overline.spec().line_height;
    let mut y = card.y + CARD_PAD;

    draw_styled("Score", x0, y, TextStyle::Overline, c(pal.text_muted));
    y += overline;
    draw_styled_ellipsized(
        &logic::format_score(view.score),
        x0,
        y,
        inner_w,
        TextStyle::H1,
        c(pal.text),
    );
    y += TextStyle::H1.spec().line_height + CARD_ROW_GAP;

    let value = TextStyle::BodyStrong.spec().line_height;
    let divider_x = x0 + inner_w * COLUMN_SHARE;
    draw_rectangle(divider_x, y, 1.0, overline + value, c(pal.border));
    let col2 = divider_x + COLUMN_GAP;

    draw_styled("Streak", x0, y, TextStyle::Overline, c(pal.text_muted));
    draw_styled("Accuracy", col2, y, TextStyle::Overline, c(pal.text_muted));
    y += overline;
    // The flame swells with the streak's pulse.
    let flame = FLAME * view.streak_scale.max(1.0);
    draw_icon(
        Icon::Flame,
        x0 + FLAME / 2.0,
        y + value / 2.0,
        flame,
        c(pal.accent_text),
    );
    draw_styled(
        &format!("x{}", view.streak),
        x0 + FLAME + FLAME_GAP,
        y,
        TextStyle::BodyStrong,
        c(pal.accent_text),
    );
    draw_styled(
        &format!("{:.1}%", view.accuracy),
        col2,
        y,
        TextStyle::BodyStrong,
        c(pal.text),
    );
}

/// `text` drawn centred on `cx`, trimmed with an ellipsis to fit `max_w`.
pub(crate) fn draw_centered(
    text: &str,
    cx: f32,
    top: f32,
    max_w: f32,
    style: TextStyle,
    color: Color,
) {
    let shown = logic::truncate_to_width(text, max_w, |s| text_width(s, style));
    draw_styled(
        &shown,
        cx - text_width(&shown, style) / 2.0,
        top,
        style,
        color,
    );
}

fn draw_title(area: Rect, view: &HudView) {
    let pal = theme();
    let (cx, _) = area.center();
    draw_centered(view.title, cx, area.y, area.w, TextStyle::H2, c(pal.text));
    let top = area.y + TextStyle::H2.spec().line_height;
    draw_centered(
        view.subtitle,
        cx,
        top,
        area.w,
        TextStyle::Small,
        c(pal.text_muted),
    );
}

/// The icon-only buttons take the open popover's state as a held hover.
fn held(v: Visual, open: bool) -> Visual {
    Visual {
        hover: if open { 1.0 } else { v.hover },
        ..v
    }
}

fn draw_pill(l: &HudLayout, view: &HudView, p: &Pointer) {
    let pal = theme();
    let pill = l.pill;
    paint_floating_panel(pill.kit(), pill.h / 2.0);

    // Speed: - 75 % +. A lesson fixes it: dimmed, with a lock badge.
    let speed_on = !view.locked;
    for (r, icon) in [(l.speed_minus, Icon::Minus), (l.speed_plus, Icon::Plus)] {
        paint_icon_button(
            r.kit(),
            icon,
            ButtonKind::Ghost,
            visual(interact(r, p, speed_on), speed_on, false),
        );
    }
    let (vx, _) = l.speed_value.center();
    let (overline, value) = (
        TextStyle::Overline.spec().line_height,
        TextStyle::BodyStrong.spec().line_height,
    );
    let top = l.speed_value.y + (l.speed_value.h - overline - value) / 2.0;
    with_opacity(if speed_on { 1.0 } else { LOCKED_ALPHA }, || {
        draw_centered(
            "Speed",
            vx,
            top,
            l.speed_value.w,
            TextStyle::Overline,
            c(pal.text_muted),
        );
        let pct = format!("{}%", (view.speed * 100.0).round() as i32);
        draw_centered(
            &pct,
            vx,
            top + overline,
            l.speed_value.w,
            TextStyle::BodyStrong,
            c(pal.text),
        );
    });
    if view.locked {
        paint_lock_badge(l.speed_plus.right() - 4.0, l.speed_plus.y + 4.0);
    }

    let (cx, cy) = l.play.center();
    paint_play_button(
        cx,
        cy,
        l.play.w,
        !view.paused,
        visual(interact(l.play, p, true), true, false),
    );

    let chips = [
        (l.wait, Icon::Clock, "Wait", view.wait_mode),
        (l.looped, Icon::Loop, "Loop", view.looper.is_some()),
    ];
    for (r, icon, label, on) in chips {
        let v = visual(interact(r, p, speed_on), speed_on, on);
        paint_toggle_chip(r.kit(), icon, label, on, view.locked, v);
    }

    let volume = visual(interact(l.volume, p, true), true, false);
    let open = view.modal == Modal::Volume;
    paint_icon_button(
        l.volume.kit(),
        speaker_icon(view.gain, view.muted),
        ButtonKind::Ghost,
        held(volume, open),
    );
    let settings = visual(interact(l.settings, p, true), true, false);
    let open = view.modal == Modal::Settings;
    paint_icon_button(
        l.settings.kit(),
        Icon::Settings,
        ButtonKind::Ghost,
        held(settings, open),
    );
}

#[cfg(test)]
mod tests {
    use super::super::HudAction;
    use super::super::layout::hud_layout;
    use super::super::logic::Modal;
    use super::*;

    fn click(l: &HudLayout, locked: bool, r: super::super::layout::Rect) -> Option<HudAction> {
        let (x, y) = r.center();
        action_for_click(l, locked, true, x, y)
    }

    #[test]
    fn pill_actions_match_controls() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        assert_eq!(
            click(&l, false, l.speed_minus),
            Some(HudAction::SpeedSteps(-1))
        );
        assert_eq!(
            click(&l, false, l.speed_plus),
            Some(HudAction::SpeedSteps(1))
        );
        assert_eq!(click(&l, false, l.play), Some(HudAction::TogglePause));
        assert_eq!(click(&l, false, l.wait), Some(HudAction::ToggleWait));
        assert_eq!(click(&l, false, l.looped), Some(HudAction::ToggleLoop));
        assert_eq!(
            click(&l, false, l.volume),
            Some(HudAction::SetModal(Modal::Volume))
        );
        assert_eq!(
            click(&l, false, l.settings),
            Some(HudAction::SetModal(Modal::Settings))
        );
        // The close button opens the pause card; leaving is the card's Leave button.
        assert_eq!(
            click(&l, false, l.close),
            Some(HudAction::SetModal(Modal::Pause))
        );
        assert_eq!(action_for_click(&l, false, true, 5.0, 900.0), None);
    }

    fn drawn_top(fade: f32, view: &HudView) -> Vec<crate::gfx::record::Drawn> {
        use crate::ui::kit::testing::frame;
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        crate::ui::kit::reset();
        crate::gfx::record::capture(|| {
            frame(Default::default(), || {
                render_top(&l, view, &Pointer::default(), fade, None)
            });
        })
    }

    #[test]
    fn faded_group_draws_at_fade_alpha() {
        let view = HudView {
            title: "Gymnop\u{e9}die No. 1",
            subtitle: "Practice",
            score: 48_250,
            speed: 1.0,
            ..Default::default()
        };
        let drawn = drawn_top(0.3, &view);
        let alpha = |text: &str| {
            drawn
                .iter()
                .find(|d| d.text == text)
                .unwrap_or_else(|| panic!("{text} not drawn"))
                .alpha
        };
        for faded in [
            "Gymnop\u{e9}die No. 1",
            "Practice",
            "SPEED",
            "100%",
            "Wait",
            "Loop",
        ] {
            assert!(
                (alpha(faded) - 0.3).abs() < 1e-4,
                "{faded} is at {}",
                alpha(faded)
            );
        }
        for steady in ["SCORE", "48,250", "STREAK", "ACCURACY"] {
            assert_eq!(alpha(steady), 1.0, "{steady} does not fade");
        }
        assert!(drawn_top(1.0, &view).iter().all(|d| d.alpha == 1.0));
    }

    #[test]
    fn hud_text_stays_inside_its_panels_at_every_text_scale() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_overlapping,
        };
        for pct in [100u16, 115, 130] {
            for locked in [false, true] {
                let view = long_view(locked);
                let mut panels = Vec::new();
                let drawn = drawn_at_scale(pct, || {
                    let l = hud_layout(1920.0, 1080.0, 844.0, pct as f32 / 100.0);
                    let [first, _, last] = l.hands;
                    let hands = Rect::new(first.x, first.y, last.right() - first.x, first.h);
                    panels = vec![
                        ("hands", hands.kit()),
                        ("score card", l.score_card.kit()),
                        ("pill", l.pill.kit()),
                        ("title", l.title_area.kit()),
                    ];
                    render_top(&l, &view, &Pointer::default(), 1.0, None);
                });
                let state = format!("{pct}%, locked {locked}");
                assert_no_problems(&state, texts_crossing(&drawn, &panels));
                assert_no_problems(&state, texts_overlapping(&drawn));
            }
        }
    }

    /// A view with the widest texts the top HUD shows.
    fn long_view(locked: bool) -> HudView<'static> {
        HudView {
            title: "Gymnop\u{e9}die No. 1",
            subtitle: "Erik Satie \u{b7} Practice \u{b7} Right hand",
            score: 12_345_678,
            streak: 124,
            accuracy: 100.0,
            speed: 1.25,
            locked,
            hands: Some(HandSelection::Both),
            ..Default::default()
        }
    }

    #[test]
    fn the_hands_control_picks_a_hand_when_it_is_shown() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for (i, selection) in [
            HandSelection::Left,
            HandSelection::Both,
            HandSelection::Right,
        ]
        .into_iter()
        .enumerate()
        {
            let (x, y) = l.hands[i].center();
            assert_eq!(
                action_for_click(&l, false, true, x, y),
                Some(HudAction::SetHands(selection))
            );
            // Hidden, it takes no press; a lesson locks it.
            assert_eq!(action_for_click(&l, false, false, x, y), None);
            assert_eq!(action_for_click(&l, true, true, x, y), None);
        }
    }

    #[test]
    fn the_hands_control_is_drawn_only_for_two_hands_and_fades() {
        let view = HudView {
            hands: Some(HandSelection::Right),
            ..Default::default()
        };
        let labels = |view: &HudView| {
            drawn_top(0.3, view)
                .into_iter()
                .filter(|d| ["L", "L+R", "R"].contains(&d.text.as_str()))
                .map(|d| (d.text, d.alpha))
                .collect::<Vec<_>>()
        };
        let drawn = labels(&view);
        assert_eq!(drawn.len(), 3);
        assert!(drawn.iter().all(|d| (d.1 - 0.3).abs() < 1e-4));
        assert!(labels(&HudView::default()).is_empty());
    }

    #[test]
    fn locked_lessons_ignore_speed_wait_and_loop() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for r in [l.speed_minus, l.speed_plus, l.wait, l.looped] {
            assert_eq!(click(&l, true, r), None);
        }
        // Pause, volume, settings and close still work in a lesson.
        assert_eq!(click(&l, true, l.play), Some(HudAction::TogglePause));
        assert_eq!(
            click(&l, true, l.volume),
            Some(HudAction::SetModal(Modal::Volume))
        );
        assert_eq!(
            click(&l, true, l.close),
            Some(HudAction::SetModal(Modal::Pause))
        );
    }

    #[test]
    fn the_volume_button_shows_a_speaker_or_a_crossed_out_one() {
        assert_eq!(speaker_icon(0.8, false), Icon::Speaker);
        assert_eq!(speaker_icon(0.8, true), Icon::SpeakerOff);
        assert_eq!(speaker_icon(0.0, false), Icon::SpeakerOff);
    }
}
