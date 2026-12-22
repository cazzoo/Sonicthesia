//! The Settings page's layout and painting: the header, the inner list of sections, and the
//! chosen section in a scroll area. Pure of `Context`: it says what the player chose, so tests
//! can drive it headless.

use neothesia_core::design::studio::{TextStyle, space};

use super::data::{SettingsSection, section_description};
use crate::gfx::{KeyCode, draw_styled, draw_wrapped, wrap_lines};
use crate::settings::SettingsInteraction;
use crate::ui::kit::containers::{nav_item, page_header, scroll_area_on};
use crate::ui::kit::display::paint_card;
use crate::ui::kit::interact::{pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::Overlays;
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const LIST_W: f32 = 280.0;
const LIST_W_RAIL: f32 = 232.0;
const LIST_PAD: f32 = 12.0;
const ITEM_H: f32 = 52.0;
const ITEM_GAP: f32 = 4.0;
const BODY_MAX_W: f32 = 1080.0;
/// Room for the scroll bar to the right of the cards.
const SCROLL_GUTTER: f32 = 20.0;
const TITLE_GAP: f32 = 6.0;
const BODY_GAP: f32 = space::S24;
const END_PAD: f32 = space::S24;
const SUBTITLE: &str = "Changes apply right away.";

/// The spacing of the wide layout and of the rail layout (below 1600 px).
struct Metrics {
    pad_x: f32,
    pad_top: f32,
    header_gap: f32,
    col_gap: f32,
    list_w: f32,
}

fn metrics(rail: bool) -> Metrics {
    if rail {
        Metrics { pad_x: 48.0, pad_top: 40.0, header_gap: 22.0, col_gap: 28.0, list_w: LIST_W_RAIL }
    } else {
        Metrics { pad_x: space::PAGE_X, pad_top: space::PAGE_TOP, header_gap: 28.0, col_gap: 40.0, list_w: LIST_W }
    }
}

pub fn id(name: &str) -> WidgetId {
    WidgetId::new("settings").with(name)
}

/// One scroll area per section, so a section change starts at the top.
pub fn scroll_id(section: SettingsSection) -> WidgetId {
    id("scroll").with(section)
}

/// What the page needs from the scene to draw.
pub struct Props {
    pub section: SettingsSection,
    /// Below the rail width: a narrower list and tighter spacing.
    pub rail: bool,
    /// A song is paused into Settings: the header offers Back, which resumes it.
    pub back: bool,
}

/// What the player chose this frame.
#[derive(Default)]
pub struct Outcome {
    pub section: Option<SettingsSection>,
    pub interactions: Vec<SettingsInteraction>,
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct SettingsUi {
    pub overlays: Overlays,
}

#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub header: Rect,
    pub list: Rect,
    /// The scroll area: the section's title and its cards.
    pub body: Rect,
}

pub fn layout(content: Rect, rail: bool) -> Layout {
    let m = metrics(rail);
    let header_h = TextStyle::H1.spec().line_height + TITLE_GAP + TextStyle::Body.spec().line_height;
    let header = Rect::new(content.x + m.pad_x, content.y + m.pad_top, (content.w - 2.0 * m.pad_x).max(0.0), header_h);
    let top = header.bottom() + m.header_gap;
    let n = SettingsSection::ALL.len() as f32;
    let list_h = 2.0 * LIST_PAD + n * ITEM_H + (n - 1.0) * ITEM_GAP;
    let list = Rect::new(header.x, top, m.list_w, list_h);
    let x = list.right() + m.col_gap;
    let body = Rect::new(x, top, (header.right() - x).max(0.0), (content.bottom() - m.pad_top - top).max(0.0));
    Layout { header, list, body }
}

/// The rect of a section's row in the list.
pub fn item_rect(list: Rect, section: SettingsSection) -> Rect {
    let i = SettingsSection::ALL.iter().position(|s| *s == section).unwrap_or(0) as f32;
    Rect::new(list.x + LIST_PAD, list.y + LIST_PAD + i * (ITEM_H + ITEM_GAP), (list.w - 2.0 * LIST_PAD).max(0.0), ITEM_H)
}

/// The width the cards of the section get in a scroll area `view_w` wide.
fn body_width(view_w: f32) -> f32 {
    (view_w - SCROLL_GUTTER).clamp(0.0, BODY_MAX_W)
}

fn description_lines(section: SettingsSection, w: f32) -> Vec<String> {
    wrap_lines(section_description(section), TextStyle::Body, w, None)
}

/// The title and its description, above the cards.
fn title_height(section: SettingsSection, w: f32) -> f32 {
    let lines = description_lines(section, w).len() as f32;
    TextStyle::H2.spec().line_height + TITLE_GAP + lines * TextStyle::Body.spec().line_height
}

/// The height of the section's cards at width `w`.
fn body_height(_section: SettingsSection, _w: f32) -> f32 {
    0.0
}

/// Draw the section's cards into `rect`. A section whose cards are not built yet draws nothing.
fn draw_body(_section: SettingsSection, _rect: Rect, _out: &mut Outcome) {}

/// Draw the page inside `content`; returns what the player chose.
pub fn draw(ui: &mut SettingsUi, p: &Props, content: Rect) -> Outcome {
    // An open dialog or select takes Escape before the page does.
    ui.overlays.handle_escape();
    push_pointer_clip(content);
    let pal = theme();
    let lay = layout(content, p.rail);
    let mut out = Outcome::default();

    let head = page_header(id("header"), lay.header, "Settings", Some(SUBTITLE), p.back, &[]);
    if head.back {
        out.interactions.push(SettingsInteraction::Back);
    }

    paint_card(lay.list, true);
    for s in SettingsSection::ALL {
        let active = s == p.section;
        if nav_item(id("section").with(s), item_rect(lay.list, s), s.icon(), s.label(), active, None).clicked && !active {
            out.section = Some(s);
        }
    }

    let w = body_width(lay.body.w);
    let title_h = title_height(p.section, w);
    let body_h = body_height(p.section, w);
    let content_h = title_h + BODY_GAP + body_h + END_PAD;
    scroll_area_on(scroll_id(p.section), lay.body, content_h, pal.bg, |origin| {
        let h2 = TextStyle::H2.spec().line_height;
        draw_styled(p.section.label(), origin.x, origin.y, TextStyle::H2, c(pal.text));
        draw_wrapped(
            section_description(p.section),
            origin.x,
            origin.y + h2 + TITLE_GAP,
            w,
            TextStyle::Body,
            c(pal.text_muted),
            None,
        );
        let body = Rect::new(origin.x, origin.y + title_h + BODY_GAP, w, body_h);
        draw_body(p.section, body, &mut out);
    });

    ui.overlays.draw();
    pop_pointer_clip();
    // Last, so an open overlay or a focused widget that claimed Escape keeps it.
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.interactions.push(SettingsInteraction::Back);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use neothesia_core::design::studio::{ThemeKind, size};

    use super::*;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{at, frame, keys, press, release};

    pub(crate) fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 { size::SIDEBAR } else { size::SIDEBAR_RAIL };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    fn props(section: SettingsSection, window: f32) -> Props {
        Props { section, rail: window < 1600.0, back: false }
    }

    fn run(ui: &mut SettingsUi, p: &Props, input: FrameInput, window: f32) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(ui, p, content(window)));
        out
    }

    fn click(p: &Props, r: Rect, window: f32) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        for input in [at(x, y), press(x, y)] {
            run(&mut ui, p, input, window);
        }
        let out = run(&mut ui, p, release(x, y), window);
        crate::ui::kit::reset();
        out
    }

    fn draw_headless(p: &Props, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        crate::ui::kit::reset();
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut ui = SettingsUi::default();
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
                    draw(&mut ui, p, content(window));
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
    fn the_list_is_280_wide_and_232_in_the_rail_and_holds_ten_rows() {
        for (window, list_w) in [(1920.0, 280.0), (1440.0, 232.0)] {
            let c = content(window);
            let l = layout(c, window < 1600.0);
            assert_eq!(l.list.w, list_w, "{window}");
            let rows: Vec<_> = SettingsSection::ALL.iter().map(|s| item_rect(l.list, *s)).collect();
            for (i, r) in rows.iter().enumerate() {
                assert!(r.h >= size::HIT_MIN, "{window}");
                assert!(r.x >= l.list.x && r.right() <= l.list.right() && r.bottom() <= l.list.bottom(), "{window} {i}");
                if i > 0 {
                    assert!(r.y >= rows[i - 1].bottom(), "{window} {i}: rows do not overlap");
                }
            }
            assert!(l.list.bottom() <= c.bottom(), "{window}");
            assert!(l.header.bottom() <= l.list.y && l.list.right() <= l.body.x, "{window}");
            assert!(l.body.right() <= c.right() && l.body.bottom() <= c.bottom(), "{window}");
        }
    }

    #[test]
    fn the_cards_are_one_column_up_to_1080_wide() {
        assert_eq!(body_width(1500.0), 1080.0);
        assert_eq!(body_width(900.0), 880.0);
        assert!(layout(content(1920.0), false).body.w > 1080.0);
        // The wide layout fills the 1080 column; the rail one is narrower.
        assert!(body_width(layout(content(1440.0), true).body.w) < 1080.0);
    }

    #[test]
    fn the_page_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for s in SettingsSection::ALL {
                    assert!(draw_headless(&props(s, w), kind, w) > 30, "{s:?} {kind:?} {w}");
                }
            }
        }
    }

    #[test]
    fn clicking_a_row_selects_that_section_and_the_active_row_stays() {
        let l = layout(content(1920.0), false);
        let out = click(&props(SettingsSection::General, 1920.0), item_rect(l.list, SettingsSection::Audio), 1920.0);
        assert_eq!(out.section, Some(SettingsSection::Audio));
        assert!(out.interactions.is_empty());
        let same = click(&props(SettingsSection::Audio, 1920.0), item_rect(l.list, SettingsSection::Audio), 1920.0);
        assert_eq!(same.section, None);
    }

    #[test]
    fn rows_are_reachable_at_the_rail_width() {
        let l = layout(content(1440.0), true);
        let out = click(&props(SettingsSection::General, 1440.0), item_rect(l.list, SettingsSection::About), 1440.0);
        assert_eq!(out.section, Some(SettingsSection::About));
    }

    #[test]
    fn escape_goes_back_once_and_an_open_dialog_keeps_it() {
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        let p = props(SettingsSection::General, 1920.0);
        let out = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(out.interactions.as_slice(), [SettingsInteraction::Back]));

        // An open dialog closes first; the next Escape goes back.
        crate::ui::kit::reset();
        let mut ui = SettingsUi::default();
        frame(FrameInput::default(), || {
            ui.overlays.open_dialog(crate::ui::kit::overlay::DialogSpec {
                title: "Reset settings?".into(),
                body: "Your folders stay.".into(),
                primary: "Reset".into(),
                secondary: Some("Cancel".into()),
                danger: true,
                icon: None,
            });
        });
        let first = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(first.interactions.is_empty(), "the dialog took Escape");
        assert!(!ui.overlays.is_open());
        let second = run(&mut ui, &p, keys(&[KeyCode::Escape]), 1920.0);
        assert!(matches!(second.interactions.as_slice(), [SettingsInteraction::Back]));
        crate::ui::kit::reset();
    }

    #[test]
    fn the_header_offers_back_only_for_a_paused_song() {
        let l = layout(content(1920.0), false);
        let back = Rect::new(l.header.x, l.header.y + l.header.h / 2.0 - size::HIT_MIN / 2.0, size::HIT_MIN, size::HIT_MIN);
        let with = Props { back: true, ..props(SettingsSection::General, 1920.0) };
        let out = click(&with, back, 1920.0);
        assert!(matches!(out.interactions.as_slice(), [SettingsInteraction::Back]));
        let without = click(&props(SettingsSection::General, 1920.0), back, 1920.0);
        assert!(without.interactions.is_empty());
    }
}
