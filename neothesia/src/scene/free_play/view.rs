//! Free Play's layout and drawing on the play stage: title, sound pill, volume popover and
//! close button, with the immediate kit widgets.

use crate::gfx::{draw_rectangle, draw_styled, draw_styled_ellipsized};
use crate::scene::play_hud::panels::{draw_centered, speaker_icon};
use crate::ui::kit::button::{ButtonKind, icon_button, paint_icon_button};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::overlay::tooltip_below;
use crate::ui::kit::segmented::slider_bare;
use crate::ui::kit::stage::{paint_floating_panel, paint_popover_panel};
use crate::ui::kit::{self, Visual, WidgetId, interact};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use neothesia_core::design::studio::{TextStyle, radius};

use super::data::{Action, SoundLabel};

const MARGIN: f32 = 40.0;
const PAD: f32 = 16.0;
const ITEM: f32 = 44.0;
const PILL_H: f32 = 64.0;
const SOUND_W: f32 = 275.0;
const DIVIDER_GAP: f32 = 20.0;
const TITLE_TOP: f32 = 28.0;
const TITLE_ROWS: f32 = 56.0;
const POPOVER_W: f32 = 300.0;
const POPOVER_GAP: f32 = 12.0;
const POPOVER_PAD_X: f32 = 22.0;
const POPOVER_PAD_Y: f32 = 20.0;
/// The popover keeps this far from the canvas edge and from the keyboard.
const POPOVER_EDGE: f32 = 16.0;

#[derive(Clone, Copy, Debug)]
pub struct FreePlayLayout {
    pub title: Rect,
    pub pill: Rect,
    pub prev: Rect,
    pub sound: Rect,
    pub next: Rect,
    pub divider: Rect,
    pub volume: Rect,
    pub close: Rect,
    pub popover: Rect,
}

/// Where everything sits on a canvas `canvas_w` wide. The keyboard's top edge bounds the
/// popover; `text_scale` (1.0, 1.15 or 1.3) grows the title block, the pill's label and the
/// popover.
pub fn free_play_layout(canvas_w: f32, keyboard_top: f32, text_scale: f32) -> FreePlayLayout {
    let s = text_scale;
    let close = Rect::new(canvas_w - MARGIN - 48.0, MARGIN, 48.0, 48.0);

    let cx = canvas_w / 2.0;
    let half = (close.x - 24.0 - cx).max(0.0);
    let title = Rect::new(cx - half, TITLE_TOP, 2.0 * half, TITLE_ROWS * s);

    let sound_w = SOUND_W * s;
    let pill_w = 2.0 * PAD + 3.0 * ITEM + sound_w + 2.0 * DIVIDER_GAP + 1.0;
    let pill = Rect::new(
        (canvas_w - pill_w) / 2.0,
        108.0 + 40.0 * (s - 1.0),
        pill_w,
        PILL_H,
    );
    let item_y = pill.y + (PILL_H - ITEM) / 2.0;
    let prev = Rect::new(pill.x + PAD, item_y, ITEM, ITEM);
    let sound = Rect::new(prev.right(), item_y, sound_w, ITEM);
    let next = Rect::new(sound.right(), item_y, ITEM, ITEM);
    let divider = Rect::new(
        next.right() + DIVIDER_GAP,
        pill.y + 16.0,
        1.0,
        PILL_H - 32.0,
    );
    let volume = Rect::new(divider.right() + DIVIDER_GAP, item_y, ITEM, ITEM);

    let pop_h = POPOVER_PAD_Y * 2.0
        + TextStyle::BodyStrong.spec().line_height
        + ITEM
        + TextStyle::Small.spec().line_height;
    let pop_x = (volume.x + volume.w / 2.0 - POPOVER_W / 2.0).clamp(
        POPOVER_EDGE,
        (canvas_w - POPOVER_EDGE - POPOVER_W).max(POPOVER_EDGE),
    );
    let pop_y = (pill.bottom() + POPOVER_GAP).min(keyboard_top - POPOVER_EDGE - pop_h);
    let popover = Rect::new(pop_x, pop_y.max(POPOVER_EDGE), POPOVER_W, pop_h);

    FreePlayLayout {
        title,
        pill,
        prev,
        sound,
        next,
        divider,
        volume,
        close,
        popover,
    }
}

/// The keyboard rectangle as the play view has it: 95 % of the canvas wide, 20 % of its
/// height tall, 20 px above the bottom.
pub fn keyboard_rect(canvas_w: f32, canvas_h: f32) -> Rect {
    let h = canvas_h * 0.2;
    let w = canvas_w * 0.95;
    Rect::new((canvas_w - w) / 2.0, canvas_h - h - 20.0, w, h)
}

pub struct FreePlayView<'a> {
    pub sound: &'a SoundLabel,
    /// The Main volume, 0..=1.
    pub gain: f32,
    pub popover_open: bool,
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("free_play").with(name)
}

fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

/// Draw the controls (not the keyboard) and return what was clicked.
pub fn draw(view: &FreePlayView, l: &FreePlayLayout) -> Vec<Action> {
    let pal = theme();
    let mut actions = Vec::new();

    let cx = l.title.x + l.title.w / 2.0;
    draw_centered(
        "Free play",
        cx,
        l.title.y,
        l.title.w,
        TextStyle::H2,
        c(pal.text),
    );
    let sub_top = l.title.y + TextStyle::H2.spec().line_height;
    draw_centered(
        "Play anything. Nothing is scored.",
        cx,
        sub_top,
        l.title.w,
        TextStyle::Small,
        c(pal.text_muted),
    );

    paint_floating_panel(l.pill, l.pill.h / 2.0);
    if icon_button(
        id("prev"),
        l.prev,
        Icon::Back,
        "Previous sound",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        actions.push(Action::PreviousSound);
    }
    if icon_button(
        id("next"),
        l.next,
        Icon::ChevronRight,
        "Next sound",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        actions.push(Action::NextSound);
    }
    draw_sound_label(view.sound, l.sound);
    draw_rectangle(
        l.divider.x,
        l.divider.y,
        l.divider.w,
        l.divider.h,
        c(pal.border),
    );

    let res = interact(id("volume"), l.volume, true, true);
    let held = Visual {
        hover: if view.popover_open {
            1.0
        } else {
            res.visual.hover
        },
        ..res.visual
    };
    paint_icon_button(
        l.volume,
        speaker_icon(view.gain, false),
        ButtonKind::Ghost,
        held,
    );
    if res.clicked {
        actions.push(Action::ToggleVolume);
    }

    paint_floating_panel(l.close, radius::CONTROL);
    if icon_button(
        id("close"),
        l.close,
        Icon::Close,
        "Close",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        actions.push(Action::Close);
    }

    tooltip_below(id("prev").with("tip"), l.prev, "Previous sound");
    tooltip_below(id("next").with("tip"), l.next, "Next sound");
    if !view.popover_open {
        tooltip_below(id("volume").with("tip"), l.volume, "Volume");
    }
    tooltip_below(id("close").with("tip"), l.close, "Close");

    if view.popover_open {
        draw_popover(view, l, &mut actions);
    }
    actions
}

fn draw_sound_label(sound: &SoundLabel, r: Rect) {
    let pal = theme();
    let (overline, value) = (
        TextStyle::Overline.spec().line_height,
        TextStyle::BodyStrong.spec().line_height,
    );
    let (x, max_w) = (r.x + PAD, (r.w - 2.0 * PAD).max(0.0));
    let top = r.y + (r.h - overline - value) / 2.0;
    draw_styled_ellipsized(
        &format!("Sound \u{b7} {}", sound.bank),
        x,
        top,
        max_w,
        TextStyle::Overline,
        c(pal.text_muted),
    );
    draw_styled_ellipsized(
        &sound.preset,
        x,
        top + overline,
        max_w,
        TextStyle::BodyStrong,
        c(pal.text),
    );
}

fn draw_popover(view: &FreePlayView, l: &FreePlayLayout, actions: &mut Vec<Action>) {
    let pal = theme();
    let p = l.popover;
    paint_popover_panel(p);
    let x = p.x + POPOVER_PAD_X;
    let w = p.w - 2.0 * POPOVER_PAD_X;
    let row = TextStyle::BodyStrong.spec().line_height;
    let top = p.y + POPOVER_PAD_Y;

    let overline_top = top + (row - TextStyle::Overline.spec().line_height) / 2.0;
    draw_styled(
        "Main volume",
        x,
        overline_top,
        TextStyle::Overline,
        c(pal.text_muted),
    );
    let shown = percent(view.gain);
    let value_w = crate::gfx::text_width(&shown, TextStyle::BodyStrong);
    draw_styled(
        &shown,
        x + w - value_w,
        top,
        TextStyle::BodyStrong,
        c(pal.text),
    );

    let track = Rect::new(x, top + row, w, ITEM);
    let mut gain = view.gain.clamp(0.0, 1.0);
    if slider_bare(
        id("volume").with("slider"),
        track,
        &mut gain,
        0.0..=1.0,
        0.05,
        true,
    )
    .clicked
    {
        actions.push(Action::SetGain(gain));
    }

    let ends = track.bottom();
    draw_styled("0%", x, ends, TextStyle::Small, c(pal.text_muted));
    let hundred = "100%";
    draw_styled(
        hundred,
        x + w - crate::gfx::text_width(hundred, TextStyle::Small),
        ends,
        TextStyle::Small,
        c(pal.text_muted),
    );

    // A press outside the popover and its button closes it.
    let input = kit::input();
    let (px, py) = input.pointer;
    if input.primary_pressed && !p.contains(px, py) && !l.volume.contains(px, py) {
        actions.push(Action::CloseVolume);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::testing::{
        assert_no_problems, drawn_at_scale, press, texts_crossing, texts_overlapping,
    };

    const WIDTHS: [f32; 3] = [1440.0, 1920.0, 2560.0];
    const SCALES: [f32; 2] = [1.0, 1.3];

    fn controls(l: &FreePlayLayout) -> [(&'static str, Rect); 5] {
        [
            ("prev", l.prev),
            ("next", l.next),
            ("volume", l.volume),
            ("close", l.close),
            ("sound", l.sound),
        ]
    }

    #[test]
    fn free_play_layout_holds_at_every_width() {
        for w in WIDTHS {
            for s in SCALES {
                let l = free_play_layout(w, 844.0, s);
                let state = format!("{w} px at {s}");
                let canvas = Rect::new(0.0, 0.0, w, 1080.0);
                for (name, r) in controls(&l)
                    .into_iter()
                    .chain([("pill", l.pill), ("title", l.title)])
                {
                    assert!(
                        r.x >= canvas.x && r.right() <= canvas.right() && r.y >= 0.0,
                        "{state}: {name} {r:?}"
                    );
                }
                for (name, r) in [
                    ("prev", l.prev),
                    ("next", l.next),
                    ("volume", l.volume),
                    ("close", l.close),
                ] {
                    assert!(
                        r.w >= 44.0 && r.h >= 44.0,
                        "{state}: {name} is {}x{}",
                        r.w,
                        r.h
                    );
                }
                assert!(l.sound.w >= 260.0, "{state}: sound is {}", l.sound.w);
                let all = controls(&l);
                for (i, (an, a)) in all.iter().enumerate() {
                    for (bn, b) in &all[i + 1..] {
                        let hit = a.x < b.right()
                            && b.x < a.right()
                            && a.y < b.bottom()
                            && b.y < a.bottom();
                        assert!(!hit, "{state}: {an} overlaps {bn}");
                    }
                }
                for (name, r) in [
                    ("prev", l.prev),
                    ("sound", l.sound),
                    ("next", l.next),
                    ("volume", l.volume),
                ] {
                    assert!(
                        r.x >= l.pill.x
                            && r.right() <= l.pill.right()
                            && r.bottom() <= l.pill.bottom(),
                        "{state}: {name} leaves the pill"
                    );
                }
                assert!(
                    l.pill.right() < l.close.x,
                    "{state}: the pill clears the close button"
                );
                assert!(
                    l.title.bottom() <= l.pill.y,
                    "{state}: the title clears the pill"
                );
                assert_eq!(l.close.x, w - 88.0);
                assert_eq!(l.pill.y, 108.0 + 40.0 * (s - 1.0));
                assert_eq!(l.pill.h, 64.0);
            }
        }
    }

    #[test]
    fn the_pill_matches_the_board_at_1920() {
        let l = free_play_layout(1920.0, 844.0, 1.0);
        assert_eq!((l.pill.x, l.pill.w), (720.0, 480.0));
        assert_eq!(l.popover.w, 300.0);
        assert!(
            (l.popover.x - 1012.0).abs() < 1.0,
            "centred under the volume button: {:?}",
            l.popover
        );
    }

    #[test]
    fn popover_stays_on_canvas() {
        for w in WIDTHS {
            for s in SCALES {
                let l = free_play_layout(w, 844.0, s);
                let p = l.popover;
                assert!(
                    p.x >= 0.0 && p.right() <= w && p.y >= l.pill.bottom() && p.bottom() <= 844.0,
                    "{w} at {s}: {p:?}"
                );
            }
        }
        // A canvas narrower than the pill and popover side by side: kept on the canvas.
        let l = free_play_layout(700.0, 844.0, 1.0);
        assert!(
            l.popover.x >= 0.0 && l.popover.right() <= 700.0,
            "{:?}",
            l.popover
        );
    }

    #[test]
    fn the_keyboard_is_216_high_and_20_above_the_bottom() {
        let k = keyboard_rect(1920.0, 1080.0);
        assert_eq!((k.y, k.h, k.w, k.x), (844.0, 216.0, 1824.0, 48.0));
    }

    fn drawn(pct: u16, open: bool, sound: &SoundLabel) -> Vec<crate::gfx::record::Drawn> {
        let view = FreePlayView {
            sound,
            gain: 0.8,
            popover_open: open,
        };
        drawn_at_scale(pct, || {
            let l = free_play_layout(1920.0, 844.0, pct as f32 / 100.0);
            draw(&view, &l);
        })
    }

    #[test]
    fn texts_stay_inside_their_panels_at_every_text_scale() {
        let long = SoundLabel::new(
            Some("A very long soundfont bank name that will not fit"),
            Some("Concert Grand Piano, bright and long"),
        );
        for pct in [100u16, 115, 130] {
            for sound in [SoundLabel::new(None, None), long.clone()] {
                for open in [false, true] {
                    let texts = drawn(pct, open, &sound);
                    let l = free_play_layout(1920.0, 844.0, pct as f32 / 100.0);
                    let mut panels = vec![("pill", l.pill), ("title", l.title)];
                    if open {
                        panels.push(("popover", l.popover));
                    }
                    let state = format!("{pct} %, popover {open}");
                    assert_no_problems(&state, texts_crossing(&texts, &panels));
                    assert_no_problems(&state, texts_overlapping(&texts));
                }
            }
        }
    }

    #[test]
    fn the_board_copy_is_drawn() {
        let sound = SoundLabel::new(None, None);
        let texts = drawn(100, true, &sound);
        for want in [
            "Free play",
            "Play anything. Nothing is scored.",
            "SOUND \u{b7} BUNDLED PIANO",
            "Piano",
            "MAIN VOLUME",
            "80%",
            "0%",
            "100%",
        ] {
            let found = texts.iter().any(|d| d.text.eq_ignore_ascii_case(want));
            assert!(
                found,
                "{want} not drawn: {:?}",
                texts.iter().map(|d| &d.text).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn a_press_outside_the_open_popover_closes_it() {
        let sound = SoundLabel::new(None, None);
        let view = FreePlayView {
            sound: &sound,
            gain: 0.8,
            popover_open: true,
        };
        let l = free_play_layout(1920.0, 844.0, 1.0);
        let run = |x: f32, y: f32| {
            kit::reset();
            let mut out = Vec::new();
            kit::testing::frame(press(x, y), || out = draw(&view, &l));
            out
        };
        assert!(run(300.0, 500.0).contains(&Action::CloseVolume));
        assert!(
            !run(l.popover.x + 20.0, l.popover.y + 10.0).contains(&Action::CloseVolume),
            "inside stays open"
        );
    }
}
