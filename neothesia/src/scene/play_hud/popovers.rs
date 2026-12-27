//! The volume and settings popovers that open under the pill.
//!
//! Layout and slider maths are pure; [`Popovers`] turns presses into actions and draws.

use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, text_width, with_opacity,
};
use crate::ui::kit::Visual;
use crate::ui::kit::choice_grid::{choice_grid_height, choice_grid_rects, paint_choice_button};
use crate::ui::kit::display::{KBD_H, kbd, kbd_width};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::segmented::{paint_segmented_fit, paint_slider, segmented_fit_rects};
use crate::ui::kit::stage::paint_popover_panel;
use crate::ui::theme::{c, theme};
use neothesia_core::config::{NoteColours, NoteNaming, NoteView};
use neothesia_core::design::studio::{TextStyle, radius};

use super::layout::{HudLayout, Rect};
use super::logic::{GAIN_MAX, Modal};
use super::pointer::{Pointer, interact};
use super::{HudAction, HudView};

/// The opacity of a control that is off.
const OFF_ALPHA: f32 = 0.4;

/// The waterfall's fall speed range, in the config's own unit (pixels per second).
pub const FALL_MIN: f32 = 100.0;
pub const FALL_MAX: f32 = 1000.0;
pub const FALL_STEP: f32 = 10.0;
/// The config's default, shown as 100 %.
const FALL_DEFAULT: f32 = 400.0;

const MARGIN: f32 = 16.0;
const GAP: f32 = 12.0;

/// Where a popover of `w` by `h` goes for the button at `anchor`: centred under it (above it
/// near the bottom edge), always fully on the canvas.
pub fn popover_rect(anchor: Rect, w: f32, h: f32, canvas_w: f32, canvas_h: f32) -> Rect {
    let x = (anchor.center().0 - w / 2.0).clamp(
        MARGIN.min(canvas_w - w).max(0.0),
        (canvas_w - w - MARGIN).max(0.0),
    );
    let below = anchor.bottom() + GAP;
    let y = if below + h > canvas_h - MARGIN {
        anchor.y - GAP - h
    } else {
        below
    };
    Rect::new(x, y.clamp(0.0, (canvas_h - h).max(0.0)), w, h)
}

/// Fall speed for a slider position (0–1), in whole steps.
pub fn fall_from_unit(u: f32) -> f32 {
    let raw = FALL_MIN + u.clamp(0.0, 1.0) * (FALL_MAX - FALL_MIN);
    ((raw / FALL_STEP).round() * FALL_STEP).clamp(FALL_MIN, FALL_MAX)
}

/// Slider position (0–1) of a stored fall speed. Old configs may hold a negative value.
pub fn unit_from_fall(speed: f32) -> f32 {
    ((speed.abs() - FALL_MIN) / (FALL_MAX - FALL_MIN)).clamp(0.0, 1.0)
}

/// Slider position (0–1) under pointer x.
pub fn slider_unit(track: &Rect, x: f32) -> f32 {
    if track.w <= 0.0 {
        return 0.0;
    }
    ((x - track.x) / track.w).clamp(0.0, 1.0)
}

/// Sliders take presses a little outside their drawn ends, like the knob does.
fn slider_hit(r: &Rect) -> Rect {
    Rect::new(r.x - 12.0, r.y, r.w + 24.0, r.h)
}

pub struct PopLayout {
    pub panel: Rect,
    /// The span the knob travels (the drawn track reaches half a knob past each end).
    pub slider: Rect,
    /// Volume: the mute button.
    pub mute: Option<Rect>,
    /// Settings: the link to the full settings page (not in lessons).
    pub all_settings: Option<Rect>,
    /// Settings: the note names and colours choices.
    pub choices: Vec<Rect>,
    /// Settings: the note view buttons, at the top.
    pub views: Vec<Rect>,
}

const PAD: f32 = 24.0;
const ROW_H: f32 = 44.0;
const ROW_GAP: f32 = 12.0;
/// Between a choice's title and its segments.
const TITLE_GAP: f32 = 6.0;
/// Above each choice's title.
const CHOICE_GAP: f32 = 16.0;
/// The kit slider's knob; the drawn track reaches half of it past the span.
const KNOB: f32 = 24.0;
const PANEL_W: (f32, f32) = (300.0, 450.0);
const VIEWS_TITLE: &str = "Note view";

/// The segmented choices of the settings popover: the title and the options of each.
const CHOICES: [(&str, &[&str]); 2] = [
    (
        "Note names",
        &["Off", "Do R\u{e9} Mi", "C D E", "C \u{2026} H"],
    ),
    ("Colours", &["By hand", "One per note", "Theme"]),
];
const NAMINGS: [NoteNaming; 3] = [NoteNaming::Solfege, NoteNaming::English, NoteNaming::German];
const COLOURS: [NoteColours; 3] = [
    NoteColours::ByHand,
    NoteColours::PerNote,
    NoteColours::PianoTheme,
];

/// The segment of choice `i` that the view shows.
fn chosen(view: &HudView, i: usize) -> usize {
    let style = &view.note_style;
    match i {
        0 if !view.names_on => 0,
        0 => 1 + NAMINGS.iter().position(|n| *n == style.naming).unwrap_or(0),
        _ => COLOURS
            .iter()
            .position(|k| *k == style.colours)
            .unwrap_or(0),
    }
}

/// What picking segment `k` of choice `i` asks for.
fn pick(i: usize, k: usize) -> HudAction {
    match i {
        0 => HudAction::SetNoteNames(k.checked_sub(1).map(|n| NAMINGS[n])),
        _ => HudAction::SetNoteColours(COLOURS[k]),
    }
}

pub fn pop_layout(
    modal: Modal,
    l: &HudLayout,
    locked: bool,
    view_count: usize,
    canvas_w: f32,
    canvas_h: f32,
) -> Option<PopLayout> {
    let anchor = match modal {
        Modal::Volume => l.popover_anchor_volume,
        Modal::Settings => l.popover_anchor_settings,
        _ => return None,
    };
    // The header, the slider row, the end captions, Settings' choices, and the row under them
    // (not in a lesson's Settings); the text scale makes the lines taller.
    let header = TextStyle::BodyStrong.spec().line_height;
    let captions = TextStyle::Caption.spec().line_height;
    let has_row = modal == Modal::Volume || !locked;
    let title = TextStyle::Overline.spec().line_height;
    let choice_h = CHOICE_GAP + title + TITLE_GAP + ROW_H;
    let choice_count = if modal == Modal::Settings {
        CHOICES.len()
    } else {
        0
    };
    let rest = PAD
        + header
        + ROW_H
        + captions
        + PAD
        + choice_count as f32 * choice_h
        + if has_row { ROW_GAP + ROW_H } else { 0.0 };
    let view_count = if modal == Modal::Settings {
        view_count
    } else {
        0
    };
    let views_h = |cols| match view_count {
        0 => 0.0,
        n => title + TITLE_GAP + choice_grid_height(n, cols) + CHOICE_GAP,
    };
    // Two columns, three when the popover would not fit the canvas.
    let cols = if rest + views_h(2) > canvas_h - 2.0 * MARGIN {
        3
    } else {
        2
    };
    let above = views_h(cols);
    let h = rest + above;
    let w = if modal == Modal::Volume {
        PANEL_W.0
    } else {
        PANEL_W.1
    };
    let panel = popover_rect(anchor, w, h, canvas_w, canvas_h);
    let slider = Rect::new(
        panel.x + PAD + KNOB / 2.0,
        panel.y + PAD + above + header,
        panel.w - 2.0 * PAD - KNOB,
        ROW_H,
    );
    let choices: Vec<Rect> = (0..choice_count)
        .map(|i| {
            let top = slider.bottom() + captions + i as f32 * choice_h + CHOICE_GAP;
            Rect::new(
                panel.x + PAD,
                top + title + TITLE_GAP,
                panel.w - 2.0 * PAD,
                ROW_H,
            )
        })
        .collect();
    let row = Rect::new(
        panel.x + PAD,
        slider.bottom() + captions + choice_count as f32 * choice_h + ROW_GAP,
        panel.w - 2.0 * PAD,
        ROW_H,
    );
    let views = choice_grid_rects(
        panel.x + PAD,
        panel.y + PAD + title + TITLE_GAP,
        panel.w - 2.0 * PAD,
        view_count,
        cols,
    )
    .into_iter()
    .map(|r| Rect::new(r.x, r.y, r.w, r.h))
    .collect();
    Some(match modal {
        Modal::Volume => PopLayout {
            panel,
            slider,
            mute: Some(row),
            all_settings: None,
            choices,
            views,
        },
        _ => PopLayout {
            panel,
            slider,
            mute: None,
            all_settings: has_row.then_some(row),
            choices,
            views,
        },
    })
}

/// Whether the notes of this view move at the fall speed.
fn uses_fall_speed(view: NoteView) -> bool {
    !matches!(view.shown(), NoteView::Sheet | NoteView::KeysOnly)
}

/// Why the slider is off, under it.
const UNUSED: &str = "Not used in this view";

#[derive(Default)]
pub struct Popovers {
    /// A slider is being dragged (it keeps following the pointer outside its track).
    dragging: bool,
}

impl Popovers {
    pub fn update(
        &mut self,
        l: &HudLayout,
        view: &HudView,
        canvas: (f32, f32),
        p: &Pointer,
        actions: &mut Vec<HudAction>,
    ) {
        let Some(pl) = popover(view, l, canvas) else {
            self.dragging = false;
            return;
        };
        let off = view.modal == Modal::Settings && !uses_fall_speed(view.note_view);
        if !p.down || off {
            self.dragging = false;
        }
        if p.just_pressed {
            if slider_hit(&pl.slider).contains(p.x, p.y) {
                self.dragging = !off;
            } else if pl.mute.is_some_and(|r| r.contains(p.x, p.y)) {
                actions.push(HudAction::ToggleMute);
            } else if pl.all_settings.is_some_and(|r| r.contains(p.x, p.y)) {
                actions.push(HudAction::AllSettings);
            }
            for (r, v) in pl.views.iter().zip(view.views) {
                if r.contains(p.x, p.y) {
                    actions.push(HudAction::SetNoteView(*v));
                }
            }
            for (i, r) in pl.choices.iter().enumerate() {
                let segments = segmented_fit_rects(r.kit(), CHOICES[i].1, true);
                if let Some(k) = segments.iter().position(|s| s.contains(p.x, p.y)) {
                    actions.push(pick(i, k));
                }
            }
        }
        if self.dragging && p.down {
            let u = slider_unit(&pl.slider, p.x);
            actions.push(match view.modal {
                Modal::Volume => HudAction::SetGain(u * GAIN_MAX),
                _ => HudAction::SetFallSpeed(fall_from_unit(u)),
            });
        }
    }

    pub fn render(&self, l: &HudLayout, view: &HudView, canvas: (f32, f32), p: &Pointer) {
        let Some(pl) = popover(view, l, canvas) else {
            return;
        };
        let pal = theme();
        let r = pl.panel;
        paint_popover_panel(r.kit());

        let (overline, value, fraction, low, high) = match view.modal {
            Modal::Volume => {
                let value = if view.muted {
                    "Muted".to_string()
                } else {
                    format!("{}%", (view.gain * 100.0).round())
                };
                let shown = if view.muted { 0.0 } else { view.gain };
                ("Volume", value, shown / GAIN_MAX, "0%", "200%")
            }
            _ => {
                let pct = (view.fall_speed.abs() / FALL_DEFAULT * 100.0).round();
                (
                    "Fall speed",
                    format!("{pct}%"),
                    unit_from_fall(view.fall_speed),
                    "Slower",
                    "Faster",
                )
            }
        };
        let header = TextStyle::BodyStrong.spec().line_height;
        if let Some(first) = pl.views.first() {
            let line = TextStyle::Overline.spec().line_height;
            draw_styled(
                VIEWS_TITLE,
                first.x,
                first.y - TITLE_GAP - line,
                TextStyle::Overline,
                c(pal.text_muted),
            );
        }
        for (r, v) in pl.views.iter().zip(view.views) {
            let hover = interact(*r, p, true);
            let visual = Visual {
                hover: if hover.hovered { 1.0 } else { 0.0 },
                ..Visual::default()
            };
            paint_choice_button(r.kit(), v.label(), visual, *v == view.note_view.shown());
        }
        // The fall speed means nothing in some views: drawn off, with why under it.
        let off = view.modal == Modal::Settings && !uses_fall_speed(view.note_view);
        let dim = if off { OFF_ALPHA } else { 1.0 };
        // The slider's header sits right above its track.
        let top = pl.slider.y - header;
        with_opacity(dim, || {
            let overline_top = top + (header - TextStyle::Overline.spec().line_height) / 2.0;
            draw_styled(
                overline,
                r.x + PAD,
                overline_top,
                TextStyle::Overline,
                c(pal.text_muted),
            );
            let value_w = text_width(&value, TextStyle::BodyStrong);
            draw_styled(
                &value,
                r.right() - PAD - value_w,
                top,
                TextStyle::BodyStrong,
                c(pal.text),
            );
        });

        let track = pl.slider;
        let paint = Rect::new(track.x - KNOB / 2.0, track.y, track.w + KNOB, track.h);
        let over = !off && slider_hit(&track).contains(p.x, p.y);
        let held = self.dragging && p.down;
        paint_slider(
            paint.kit(),
            fraction,
            Visual {
                hover: if over || held { 1.0 } else { 0.0 },
                pressed: held,
                disabled: off,
                ..Visual::default()
            },
        );
        let captions_top = track.bottom();
        if off {
            let w = text_width(UNUSED, TextStyle::Caption);
            draw_styled(
                UNUSED,
                r.x + (r.w - w) / 2.0,
                captions_top,
                TextStyle::Caption,
                c(pal.text_muted),
            );
        }
        // The ends say nothing while the reason stands there.
        let (low, high) = if off { ("", "") } else { (low, high) };
        draw_styled(
            low,
            r.x + PAD,
            captions_top,
            TextStyle::Caption,
            c(pal.text_muted),
        );
        let high_w = text_width(high, TextStyle::Caption);
        draw_styled(
            high,
            r.right() - PAD - high_w,
            captions_top,
            TextStyle::Caption,
            c(pal.text_muted),
        );

        for (i, r) in pl.choices.iter().enumerate() {
            let (title, options) = CHOICES[i];
            let line = TextStyle::Overline.spec().line_height;
            draw_styled(
                title,
                r.x,
                r.y - TITLE_GAP - line,
                TextStyle::Overline,
                c(pal.text_muted),
            );
            paint_segmented_fit(
                r.kit(),
                Visual::default(),
                options,
                chosen(view, i) as f32,
                true,
            );
            // The track is the panel's own surface: a hairline shows where it is.
            draw_rounded_rectangle_lines(
                r.x + 0.5,
                r.y + 0.5,
                r.w - 1.0,
                r.h - 1.0,
                radius::CONTROL - 0.5,
                1.0,
                c(pal.border),
            );
        }

        if let Some(m) = pl.mute {
            let hover = interact(m, p, true);
            paint_row(m, hover.hovered, true);
            let icon = if view.muted {
                Icon::Speaker
            } else {
                Icon::SpeakerOff
            };
            draw_icon(icon, m.x + 24.0, m.center().1, 20.0, c(pal.text));
            let text = if view.muted { "Unmute" } else { "Mute" };
            let style = TextStyle::BodyStrong;
            draw_styled(
                text,
                m.x + 44.0,
                m.center().1 - style.spec().line_height / 2.0,
                style,
                c(pal.text),
            );
            kbd(
                (
                    m.right() - 12.0 - kbd_width("M"),
                    m.center().1 - KBD_H / 2.0,
                ),
                "M",
            );
        }
        if let Some(a) = pl.all_settings {
            let hover = interact(a, p, true);
            paint_row(a, hover.hovered, false);
            let style = TextStyle::BodyStrong;
            let link = c(pal.accent_text);
            let x = a.x + 12.0;
            let w = draw_styled(
                "All settings",
                x,
                a.center().1 - style.spec().line_height / 2.0,
                style,
                link,
            );
            draw_icon(Icon::ChevronRight, x + w + 14.0, a.center().1, 18.0, link);
        }
    }
}

/// The layout of the popover `view` has open.
fn popover(view: &HudView, l: &HudLayout, canvas: (f32, f32)) -> Option<PopLayout> {
    pop_layout(
        view.modal,
        l,
        view.locked,
        view.views.len(),
        canvas.0,
        canvas.1,
    )
}

/// A row inside the popover: on `surface` when it is a `filled` row, with a hover fill.
fn paint_row(r: Rect, hovered: bool, filled: bool) {
    let pal = theme();
    let fill = if hovered {
        pal.surface_hover
    } else {
        pal.surface
    };
    if filled || hovered {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, c(fill));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::play_hud::layout::{Rect, hud_layout};
    use neothesia_core::config::NoteView;

    fn inside(r: &Rect, w: f32, h: f32) -> bool {
        r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= h
    }

    #[test]
    fn popover_rect_stays_on_canvas() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for anchor in [l.popover_anchor_volume, l.popover_anchor_settings] {
            let r = popover_rect(anchor, 320.0, 220.0, 1920.0, 1080.0);
            assert!(inside(&r, 1920.0, 1080.0), "{r:?} leaves the canvas");
            assert!(!r.intersects(&anchor), "{r:?} covers its own button");
        }
        // Anchors jammed into the corners and a smaller canvas still keep it on screen.
        for anchor in [
            Rect::new(1880.0, 20.0, 44.0, 44.0),
            Rect::new(0.0, 1040.0, 44.0, 44.0),
            Rect::new(900.0, 540.0, 44.0, 44.0),
        ] {
            let r = popover_rect(anchor, 320.0, 220.0, 1280.0, 720.0);
            assert!(inside(&r, 1280.0, 720.0), "{r:?} leaves a small canvas");
        }
    }

    #[test]
    fn the_fall_speed_slider_is_off_where_no_note_falls() {
        use crate::ui::kit::testing::drawn_at_scale;
        let views = NoteView::BUILT;
        for (chosen, used) in [
            (NoteView::Falling, true),
            (NoteView::Highway, true),
            (NoteView::Sheet, false),
            (NoteView::SheetFalling, true),
            (NoteView::SideScroll, true),
            (NoteView::KeysOnly, false),
        ] {
            let view = HudView {
                modal: Modal::Settings,
                note_view: chosen,
                views,
                fall_speed: 400.0,
                ..Default::default()
            };
            let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
            let pl = popover(&view, &l, (1920.0, 1080.0)).unwrap();
            let press = Pointer {
                x: pl.slider.center().0 + 40.0,
                y: pl.slider.center().1,
                down: true,
                just_pressed: true,
            };
            let mut actions = Vec::new();
            Popovers::default().update(&l, &view, (1920.0, 1080.0), &press, &mut actions);
            let moved = actions
                .iter()
                .any(|a| matches!(a, HudAction::SetFallSpeed(_)));
            assert_eq!(moved, used, "{chosen:?}");

            let drawn = drawn_at_scale(100, || {
                Popovers::default().render(&l, &view, (1920.0, 1080.0), &Pointer::default())
            });
            let says = |t: &str| drawn.iter().any(|d| d.text == t);
            assert_eq!(says(UNUSED), !used, "{chosen:?}");
            assert_eq!(says("Slower"), used, "{chosen:?}");
            let header = drawn.iter().find(|d| d.text == "FALL SPEED").unwrap();
            assert_eq!(header.alpha < 0.5, !used, "{chosen:?}");
        }
    }

    #[test]
    fn fall_speed_slider_round_trips_in_steps() {
        assert_eq!(fall_from_unit(0.0), FALL_MIN);
        assert_eq!(fall_from_unit(1.0), FALL_MAX);
        assert_eq!(fall_from_unit(unit_from_fall(400.0)), 400.0);
        // Out-of-range stored values (a hand-edited config) still land on the slider.
        assert_eq!(unit_from_fall(5000.0), 1.0);
        assert_eq!(unit_from_fall(-400.0), unit_from_fall(400.0));
        assert_eq!(fall_from_unit(0.5) % FALL_STEP, 0.0);
    }

    #[test]
    fn slider_unit_clamps_to_the_track() {
        let r = Rect::new(100.0, 0.0, 200.0, 30.0);
        assert_eq!(slider_unit(&r, 50.0), 0.0);
        assert_eq!(slider_unit(&r, 200.0), 0.5);
        assert_eq!(slider_unit(&r, 999.0), 1.0);
    }

    #[test]
    fn popover_text_stays_inside_its_panel_and_rows_at_every_text_scale() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_overlapping,
        };
        for pct in [100u16, 115, 130] {
            for (modal, locked) in [
                (Modal::Volume, false),
                (Modal::Settings, false),
                (Modal::Settings, true),
            ] {
                let view = HudView {
                    modal,
                    locked,
                    gain: 1.25,
                    fall_speed: 1000.0,
                    names_on: true,
                    views: &NoteView::ALL,
                    ..Default::default()
                };
                let mut areas = Vec::new();
                let drawn = drawn_at_scale(pct, || {
                    let l = hud_layout(1920.0, 1080.0, 844.0, pct as f32 / 100.0);
                    let pl = pop_layout(modal, &l, locked, 6, 1920.0, 1080.0).unwrap();
                    areas = vec![("panel", pl.panel.kit())];
                    areas.extend(pl.views.iter().map(|r| ("view", r.kit())));
                    areas.extend(pl.mute.map(|r| ("mute", r.kit())));
                    areas.extend(pl.all_settings.map(|r| ("settings link", r.kit())));
                    areas.extend(pl.choices.iter().map(|r| ("choice", r.kit())));
                    Popovers::default().render(&l, &view, (1920.0, 1080.0), &Pointer::default());
                });
                assert!(!drawn.is_empty());
                let state = format!("{modal:?} locked {locked} at {pct}%");
                assert_no_problems(&state, texts_crossing(&drawn, &areas));
                assert_no_problems(&state, texts_overlapping(&drawn));
            }
        }
    }

    #[test]
    fn the_choices_send_their_segment_and_show_in_a_lesson_too() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for locked in [false, true] {
            let view = HudView {
                modal: Modal::Settings,
                locked,
                ..Default::default()
            };
            let pl = pop_layout(Modal::Settings, &l, locked, 0, 1920.0, 1080.0).unwrap();
            assert_eq!(pl.choices.len(), 2);
            let press = |x: f32, y: f32| {
                let p = Pointer {
                    x,
                    y,
                    down: true,
                    just_pressed: true,
                };
                let mut actions = Vec::new();
                Popovers::default().update(&l, &view, (1920.0, 1080.0), &p, &mut actions);
                actions
            };
            let names = pl.choices[0];
            let colours = pl.choices[1];
            assert_eq!(
                press(names.x + 10.0, names.center().1),
                [HudAction::SetNoteNames(None)]
            );
            assert_eq!(
                press(names.right() - 10.0, names.center().1),
                [HudAction::SetNoteNames(Some(NoteNaming::German))]
            );
            assert_eq!(
                press(colours.right() - 10.0, colours.center().1),
                [HudAction::SetNoteColours(NoteColours::PianoTheme)]
            );
        }
    }

    #[test]
    fn six_views_fit_the_narrowest_canvas_at_every_text_scale() {
        use neothesia_core::design::studio::with_text_scale;
        for pct in [100u16, 115, 130] {
            for locked in [false, true] {
                with_text_scale(pct, || {
                    let l = hud_layout(1440.0, 1080.0, 844.0, pct as f32 / 100.0);
                    let pl = pop_layout(Modal::Settings, &l, locked, 6, 1440.0, 1080.0).unwrap();
                    assert!(inside(&pl.panel, 1440.0, 1080.0), "{pct}: {:?}", pl.panel);
                    assert!(
                        !pl.panel.intersects(&l.popover_anchor_settings),
                        "{pct}: covers its button"
                    );
                    assert_eq!(pl.views.len(), 6);
                    for r in &pl.views {
                        assert!(r.h >= 44.0 && r.bottom() < pl.slider.y);
                        assert!(r.x >= pl.panel.x && r.right() <= pl.panel.right());
                        assert!(r.y >= pl.panel.y);
                    }
                    assert!(
                        pl.all_settings
                            .map_or(pl.choices[1].bottom(), |r| r.bottom())
                            <= pl.panel.bottom()
                    );
                });
            }
        }
    }

    #[test]
    fn a_view_button_sends_its_view_and_the_grid_shows_in_a_lesson_too() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for locked in [false, true] {
            let view = HudView {
                modal: Modal::Settings,
                locked,
                views: NoteView::BUILT,
                ..Default::default()
            };
            let pl = popover(&view, &l, (1920.0, 1080.0)).unwrap();
            assert_eq!(pl.views.len(), NoteView::BUILT.len());
            for (r, v) in pl.views.iter().zip(NoteView::BUILT) {
                let p = Pointer {
                    x: r.center().0,
                    y: r.center().1,
                    down: true,
                    just_pressed: true,
                };
                let mut actions = Vec::new();
                Popovers::default().update(&l, &view, (1920.0, 1080.0), &p, &mut actions);
                assert_eq!(actions, [HudAction::SetNoteView(*v)]);
            }
        }
    }

    #[test]
    fn popover_rows_and_slider_are_at_least_44_high() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for (modal, locked) in [(Modal::Volume, false), (Modal::Settings, false)] {
            let pl = pop_layout(modal, &l, locked, 2, 1920.0, 1080.0).unwrap();
            assert!(pl.slider.h >= 44.0);
            assert!(pl.mute.or(pl.all_settings).unwrap().h >= 44.0);
            assert!(inside(&pl.panel, 1920.0, 1080.0));
        }
        let lesson = pop_layout(Modal::Settings, &l, true, 2, 1920.0, 1080.0).unwrap();
        assert!(
            lesson.all_settings.is_none(),
            "a lesson hides the link to all settings"
        );
    }
}
