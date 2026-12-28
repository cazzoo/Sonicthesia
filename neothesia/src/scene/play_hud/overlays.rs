//! The overlays of the play screen: the pause card, the 3-2-1 countdown and the Wait cue.

use crate::gfx::{
    Color, Font, TextParams, draw_circle, draw_styled, draw_styled_ellipsized, draw_text_ex,
    font_for, measure, text_width,
};
use crate::note_style::NoteStyle;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, paint_button, with_alpha};
use crate::ui::kit::display::{KBD_H, kbd, kbd_width};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::overlay::{paint_dialog_panel, paint_scrim};
use crate::ui::kit::stage::paint_floating_panel;
use crate::ui::theme::{c, reduce_motion, theme};
use neothesia_core::design::studio::{Rgba, TextStyle};

use super::layout::Rect;
use super::logic::{self, countdown_digit};
use super::pointer::{Pointer, interact, visual};
use super::timeline::format_clock;
use super::{HudAction, HudView};

/// Names shown before the rest collapse into `+N`.
const MAX_NAMES: usize = 4;

/// Note names for the Wait cue: `C4 · E4`, sharps as `C#4`, at most four then `+N`.
pub fn note_names(style: &NoteStyle, notes: &[u8]) -> String {
    let name = |n: &u8| style.text_with_octave(*n);
    let shown: Vec<String> = notes.iter().take(MAX_NAMES).map(name).collect();
    let mut text = shown.join(" \u{00B7} ");
    if notes.len() > MAX_NAMES {
        text.push_str(&format!(" +{}", notes.len() - MAX_NAMES));
    }
    text
}

/// The countdown numeral and how it is drawn right now: `(digit, scale, alpha)`. Each digit
/// pops in large and settles, then fades a little before the next one.
pub fn countdown_pose(playback_time: f32, lead_in: f32, reduce: bool) -> Option<(u8, f32, f32)> {
    let digit = countdown_digit(playback_time, lead_in)?;
    let into_digit = digit as f32 - (-playback_time / lead_in * 3.0); // 0 at its start, 1 at its end
    let f = into_digit.clamp(0.0, 1.0);
    let settle = (f / 0.35).min(1.0);
    let scale = if reduce {
        1.0
    } else {
        1.0 + 0.35 * (1.0 - settle) * (1.0 - settle)
    };
    let alpha = if f > 0.8 {
        1.0 - (f - 0.8) / 0.2 * 0.6
    } else {
        1.0
    };
    Some((digit, scale, alpha))
}

pub struct PauseLayout {
    pub card: Rect,
    pub resume: Rect,
    pub restart: Rect,
    pub leave: Rect,
}

const CARD_W: f32 = 440.0;
const CARD_PAD: f32 = 32.0;
const BTN_H: f32 = 56.0;
const BTN_GAP: f32 = 12.0;
const HEADER_GAP: f32 = 20.0;

pub fn pause_layout(canvas_w: f32, canvas_h: f32) -> PauseLayout {
    // The header grows with the text scale, so the buttons move down with it.
    let header = [TextStyle::Overline, TextStyle::H2, TextStyle::Small]
        .map(|s| s.spec().line_height)
        .iter()
        .sum::<f32>();
    let buttons_top = CARD_PAD + header + HEADER_GAP;
    let h = buttons_top + 3.0 * BTN_H + 2.0 * BTN_GAP + CARD_PAD;
    let card = Rect::new(
        (canvas_w - CARD_W) / 2.0,
        ((canvas_h - h) / 2.0).max(0.0),
        CARD_W,
        h,
    );
    let (x, w) = (card.x + CARD_PAD, card.w - 2.0 * CARD_PAD);
    let top = card.y + buttons_top;
    PauseLayout {
        card,
        resume: Rect::new(x, top, w, BTN_H),
        restart: Rect::new(x, top + BTN_H + BTN_GAP, w, BTN_H),
        leave: Rect::new(x, top + 2.0 * (BTN_H + BTN_GAP), w, BTN_H),
    }
}

/// What a press at (x, y) does on the pause card.
pub fn pause_action_at(l: &PauseLayout, x: f32, y: f32) -> Option<HudAction> {
    [
        (l.resume, HudAction::Resume),
        (l.restart, HudAction::Restart),
        (l.leave, HudAction::Leave),
    ]
    .into_iter()
    .find(|(r, _)| r.contains(x, y))
    .map(|(_, a)| a)
}

/// The pause card's subtitle: the mode, the hands when named, and how far into the song.
pub(crate) fn pause_subtitle(
    mode_label: &str,
    hands: Option<&str>,
    elapsed: f32,
    length: f32,
) -> String {
    let time = format!("{} of {}", format_clock(elapsed), format_clock(length));
    [Some(mode_label), hands, Some(time.as_str())]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

/// The count-in numeral's fixed size, in virtual px. It is not text-scaled.
const COUNTDOWN_SIZE: f32 = 220.0;

/// The count-in numeral's font: the Display style's family and weight.
fn countdown_font() -> Font {
    let spec = TextStyle::Display.spec();
    font_for(spec.family, spec.weight)
}

/// The big 3-2-1 over the waterfall during the lead-in, in the Display weight. It keeps its
/// fixed 220 px size (times the pop-in `scale`) whatever the text scale is.
pub fn render_countdown(view: &HudView, canvas: (f32, f32)) {
    let Some((digit, scale, alpha)) =
        countdown_pose(view.playback_time, view.lead_in, reduce_motion())
    else {
        return;
    };
    let pal = theme();
    let size = COUNTDOWN_SIZE * scale;
    let cy = canvas.1 * 0.42 + size * 0.35;
    let faded = |t: Rgba, k: f32| Color::new(c(t).r, c(t).g, c(t).b, k * alpha);
    let (text, font) = (digit.to_string(), countdown_font());
    let x = canvas.0 / 2.0 - measure(&text, font, size).width / 2.0;
    let draw = |dy: f32, color: Color| {
        draw_text_ex(
            &text,
            x,
            cy + dy,
            TextParams {
                font: Some(&font),
                font_size: size as u16,
                color,
                ..Default::default()
            },
        );
    };
    draw(6.0, faded(pal.bg, 0.35));
    draw(0.0, faded(pal.accent, 1.0));
}

const CHIP_H: f32 = 44.0;
const CHIP_PAD: f32 = 20.0;
const CHIP_DOT: f32 = 6.0;
const CHIP_GAP: f32 = 12.0;

/// Where the Wait cue stands over keys of `rect` that reach the note map's end,
/// `keyboard_top` being where the HUD's lower parts end: keys that tall have no room above
/// them, so it goes on their top.
pub fn tall_keys_chip_top(rect: crate::ui::layout::Rect, keyboard_top: f32) -> Option<f32> {
    (keyboard_top > rect.y).then_some(rect.y + TALL_CHIP_GAP)
}

/// Between the top of tall keys and the Wait cue.
const TALL_CHIP_GAP: f32 = 8.0;

/// A pulsing chip above the keyboard naming the notes the song is waiting for.
pub fn render_wait_chip(view: &HudView, canvas: (f32, f32), clock: f32) {
    if !view.wait_mode
        || view.waiting_notes.is_empty()
        || view.paused
        || view.modal != logic::Modal::None
    {
        return;
    }
    let pal = theme();
    let text = format!(
        "Waiting for {}",
        note_names(&view.note_style, &view.waiting_notes)
    );
    let style = TextStyle::BodyStrong;
    let w = text_width(&text, style) + 2.0 * CHIP_PAD + 2.0 * CHIP_DOT + CHIP_GAP;
    let top = view.wait_chip_top.unwrap_or(view.keyboard_top - 64.0);
    let r = Rect::new((canvas.0 - w) / 2.0, top, w, CHIP_H);
    paint_floating_panel(r.kit(), CHIP_H / 2.0);
    let pulse = if reduce_motion() {
        1.0
    } else {
        0.5 + 0.5 * (clock * 4.0).sin()
    };
    let (dx, cy) = (r.x + CHIP_PAD + CHIP_DOT, r.center().1);
    draw_circle(
        dx,
        cy,
        CHIP_DOT + 3.0,
        with_alpha(c(pal.accent), 0.25 * pulse),
    );
    draw_circle(
        dx,
        cy,
        CHIP_DOT,
        with_alpha(c(pal.accent), 0.5 + 0.5 * pulse),
    );
    let tx = dx + CHIP_DOT + CHIP_GAP;
    draw_styled(
        &text,
        tx,
        cy - style.spec().line_height / 2.0,
        style,
        c(pal.text),
    );
}

/// The pause card over a dimmed screen.
pub fn render_pause(view: &HudView, canvas: (f32, f32), p: &Pointer) {
    let pal = theme();
    paint_scrim();
    let l = pause_layout(canvas.0, canvas.1);
    let card = l.card;
    paint_dialog_panel(card.kit());

    let (x, w) = (card.x + CARD_PAD, card.w - 2.0 * CARD_PAD);
    let mut y = card.y + CARD_PAD;
    draw_styled("Paused", x, y, TextStyle::Overline, c(pal.text_muted));
    y += TextStyle::Overline.spec().line_height;
    draw_styled_ellipsized(view.title, x, y, w, TextStyle::H2, c(pal.text));
    y += TextStyle::H2.spec().line_height;
    let subtitle = if view.locked {
        view.subtitle.to_string()
    } else {
        pause_subtitle(
            view.mode_label,
            view.hands_label,
            view.playback_time,
            view.song_length,
        )
    };
    draw_styled_ellipsized(&subtitle, x, y, w, TextStyle::Small, c(pal.text_muted));

    let buttons = [
        (l.resume, "Resume", Icon::Play, ButtonKind::Primary),
        (l.restart, "Restart", Icon::Retry, ButtonKind::Secondary),
        (l.leave, "Leave", Icon::Logout, ButtonKind::DangerOutline),
    ];
    for (rect, label, icon, kind) in buttons {
        let props = ButtonProps {
            label,
            kind,
            size: ButtonSize::Large,
            icon: Some(icon),
            ..Default::default()
        };
        paint_button(
            rect.kit(),
            &props,
            visual(interact(rect, p, true), true, false),
        );
    }
    let r = l.resume;
    kbd(
        (
            r.right() - 16.0 - kbd_width("Space"),
            r.center().1 - KBD_H / 2.0,
        ),
        "Space",
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::play_hud::HudAction;
    use crate::scene::play_hud::HudView;

    #[test]
    fn note_names_formats_and_caps() {
        let english = NoteStyle::default();
        assert_eq!(note_names(&english, &[60, 64]), "C4 \u{00B7} E4");
        assert_eq!(note_names(&english, &[61]), "C#4");
        assert_eq!(note_names(&english, &[21, 108]), "A0 \u{00B7} C8");
        assert_eq!(
            note_names(&english, &[60, 62, 64, 65]),
            "C4 \u{00B7} D4 \u{00B7} E4 \u{00B7} F4"
        );
        assert_eq!(
            note_names(&english, &[60, 62, 64, 65, 67]),
            "C4 \u{00B7} D4 \u{00B7} E4 \u{00B7} F4 +1"
        );
        assert_eq!(note_names(&english, &[]), "");
        let solfege = NoteStyle {
            naming: neothesia_core::config::NoteNaming::Solfege,
            ..NoteStyle::default()
        };
        assert_eq!(note_names(&solfege, &[61]), "Do#3");
    }

    #[test]
    fn countdown_pose_scales_in_each_digit() {
        let (digit, scale, alpha) = countdown_pose(-3.0, 3.0, false).unwrap();
        assert_eq!(digit, 3);
        assert!(
            scale > 1.3 && alpha > 0.99,
            "a digit pops in large and solid: {scale} {alpha}"
        );
        let (digit, scale, _) = countdown_pose(-2.5, 3.0, false).unwrap();
        assert_eq!((digit, scale), (3, 1.0), "settled by mid-digit");
        let (digit, _, alpha) = countdown_pose(-0.05, 3.0, false).unwrap();
        assert_eq!(digit, 1);
        assert!(alpha < 1.0, "the last moments of a digit fade");
        assert!(countdown_pose(0.0, 3.0, false).is_none());
        assert!(countdown_pose(-1.0, 0.0, false).is_none());
        let (_, scale, alpha) = countdown_pose(-3.0, 3.0, true).unwrap();
        assert_eq!(scale, 1.0, "no pop under reduce motion");
        assert!(alpha > 0.99);
    }

    #[test]
    fn countdown_digit_uses_the_display_font_at_a_fixed_size() {
        use neothesia_core::design::studio::with_text_scale;
        let display = TextStyle::Display.spec();
        assert_eq!(countdown_font(), font_for(display.family, display.weight));
        assert_eq!(countdown_font(), Font::Sora800, "Display is Sora 800");
        let at = |pct| with_text_scale(pct, || (countdown_font(), COUNTDOWN_SIZE));
        assert_eq!(
            at(130),
            at(100),
            "text scale changes neither the font nor the size"
        );
        assert_eq!(at(130).1, 220.0);
        let display_at = |pct| with_text_scale(pct, || TextStyle::Display.spec().size);
        assert!(
            display_at(130) > display_at(100),
            "the Display style itself scales, the count-in does not"
        );
    }

    #[test]
    fn pause_subtitle_reads_mode_hands_and_time() {
        assert_eq!(
            pause_subtitle("Practice", Some("Right hand"), 72.0, 185.0),
            "Practice \u{b7} Right hand \u{b7} 1:12 of 3:05"
        );
        assert_eq!(
            pause_subtitle("Play", None, -2.0, 60.0),
            "Play \u{b7} 0:00 of 1:00"
        );
    }

    #[test]
    fn pause_buttons_map_to_actions() {
        let l = pause_layout(1920.0, 1080.0);
        let at = |r: Rect| pause_action_at(&l, r.center().0, r.center().1);
        assert_eq!(at(l.resume), Some(HudAction::Resume));
        assert_eq!(at(l.restart), Some(HudAction::Restart));
        assert_eq!(at(l.leave), Some(HudAction::Leave));
        assert_eq!(pause_action_at(&l, 5.0, 5.0), None);
        assert!(l.card.right() <= 1920.0 && l.card.bottom() <= 1080.0);
        assert!(l.resume.h >= 40.0 && l.restart.h >= 40.0 && l.leave.h >= 40.0);
    }

    #[test]
    fn pause_card_text_stays_inside_its_card_at_every_text_scale() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_overlapping,
        };
        for pct in [100u16, 115, 130] {
            let view = HudView {
                title: "Gymnop\u{e9}die No. 1",
                mode_label: "Practice",
                hands_label: Some("Right hand"),
                playback_time: 72.0,
                song_length: 185.0,
                ..Default::default()
            };
            let mut areas = Vec::new();
            let drawn = drawn_at_scale(pct, || {
                let l = pause_layout(1920.0, 1080.0);
                areas = vec![
                    ("card", l.card.kit()),
                    ("resume", l.resume.kit()),
                    ("restart", l.restart.kit()),
                    ("leave", l.leave.kit()),
                ];
                render_pause(&view, (1920.0, 1080.0), &Pointer::default());
            });
            let texts: Vec<_> = drawn.iter().map(|d| d.text.as_str()).collect();
            for word in [
                "PAUSED",
                "Gymnop\u{e9}die No. 1",
                "Resume",
                "Restart",
                "Leave",
                "Space",
            ] {
                assert!(
                    texts.contains(&word),
                    "{word} not drawn at {pct}%: {texts:?}"
                );
            }
            // The subtitle is trimmed with an ellipsis when the text is large.
            assert!(
                texts
                    .iter()
                    .any(|t| t.starts_with("Practice \u{b7} Right hand")),
                "{texts:?}"
            );
            let state = format!("pause card at {pct}%");
            assert_no_problems(&state, texts_crossing(&drawn, &areas));
            assert_no_problems(&state, texts_overlapping(&drawn));
        }
    }

    #[test]
    fn a_lesson_pause_card_shows_the_lesson_label() {
        use crate::ui::kit::testing::drawn_at_scale;
        let view = HudView {
            locked: true,
            title: "Ode to Joy",
            subtitle: "Lesson 3 \u{b7} Right hand, slow",
            ..Default::default()
        };
        let drawn = drawn_at_scale(100, || {
            render_pause(&view, (1920.0, 1080.0), &Pointer::default())
        });
        assert!(
            drawn
                .iter()
                .any(|d| d.text == "Lesson 3 \u{b7} Right hand, slow")
        );
    }

    #[test]
    fn the_wait_chip_covers_no_name_of_tall_keys() {
        use crate::render::note_view::keyboard_frame;
        use crate::render::ply::piano_keyboard::{KeyboardFrame, PianoKeyboardRenderer};
        use crate::ui::kit::testing::{assert_no_problems, drawn_at_scale, texts_overlapping};
        use neothesia_core::config::{Config, KeyNames, NoteView};

        let mut config = Config::for_tests();
        config.set_key_names(KeyNames::All);
        let layout = piano_layout::KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(config.piano_range()),
        );
        for pct in [100u16, 130] {
            let mut keys = PianoKeyboardRenderer::new(layout.clone(), &config);
            let scale = f32::from(pct) / 100.0;
            let canvas = (1920.0, 1080.0);
            let frame = keyboard_frame(NoteView::KeysOnly, canvas, 720.0, scale, (48, 72));
            let Some(KeyboardFrame::Horizontal { rect }) = frame else {
                panic!("tall keys");
            };
            let view = HudView {
                wait_mode: true,
                waiting_notes: vec![67],
                keyboard_top: rect.bottom(),
                wait_chip_top: tall_keys_chip_top(rect, rect.bottom()),
                ..Default::default()
            };
            let drawn = drawn_at_scale(pct, || {
                keys.set_frame(frame);
                keys.render();
                render_wait_chip(&view, canvas, 0.0);
            });
            let chip = drawn.iter().find(|d| d.text == "Waiting for G4").unwrap();
            assert!(chip.y >= rect.y && chip.y < rect.y + 60.0);
            assert!(drawn.len() > 20, "the keys are named");
            assert_no_problems(&format!("wait chip at {pct}%"), texts_overlapping(&drawn));
        }
        // Keys under the note map keep the chip above them.
        let low = crate::ui::layout::Rect::new(48.0, 671.0, 1824.0, 389.0);
        assert_eq!(tall_keys_chip_top(low, 671.0), None);
    }

    #[test]
    fn the_wait_chip_names_the_notes_inside_its_pill() {
        use crate::ui::kit::testing::{assert_no_problems, drawn_at_scale, texts_crossing};
        let view = HudView {
            wait_mode: true,
            waiting_notes: vec![67],
            keyboard_top: 844.0,
            ..Default::default()
        };
        let hidden = HudView {
            paused: true,
            ..HudView {
                wait_mode: true,
                waiting_notes: vec![67],
                ..Default::default()
            }
        };
        for pct in [100u16, 130] {
            let drawn = drawn_at_scale(pct, || {
                render_wait_chip(&view, (1920.0, 1080.0), 0.0);
                render_wait_chip(&hidden, (1920.0, 1080.0), 0.0);
            });
            assert_eq!(drawn.len(), 1, "a paused song shows no chip");
            assert_eq!(drawn[0].text, "Waiting for G4");
            let (x, w) = (drawn[0].x - 38.0, drawn[0].w + 78.0);
            let pill = crate::ui::layout::Rect::new(x, 780.0, w, 44.0);
            assert_no_problems("wait chip", texts_crossing(&drawn, &[("pill", pill)]));
        }
    }
}
