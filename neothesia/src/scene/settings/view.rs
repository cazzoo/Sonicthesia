//! The Settings page's layout and painting: the header, the inner list of sections, and the
//! chosen section in a scroll area. Pure of `Context`: it says what the player chose, so tests
//! can drive it headless.

use neothesia_core::design::studio::{TextStyle, space};

use super::data::{SettingsSection, Values, section_description};
use super::{about, appearance, general};
use crate::gfx::{KeyCode, draw_styled, draw_wrapped, wrap_lines};
use crate::settings::SettingsInteraction;
use crate::ui::kit::containers::{nav_item, page_header, scroll_area_on};
use crate::ui::kit::display::paint_card;
use crate::ui::kit::icon::Icon;
use crate::ui::kit::interact::{pop_pointer_clip, push_pointer_clip};
use crate::ui::kit::overlay::{ConfirmSpec, OverlayResult, Overlays};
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
    /// What the sections show, read outside `render`.
    pub values: Values,
}

/// What the player chose this frame.
#[derive(Default)]
pub struct Outcome {
    pub section: Option<SettingsSection>,
    pub interactions: Vec<SettingsInteraction>,
}

/// The question an open confirm dialog asks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Confirm {
    Reset,
}

/// State the page keeps between frames.
#[derive(Default)]
pub struct SettingsUi {
    pub overlays: Overlays,
    /// What the open dialog, if any, is for.
    pub confirm: Option<Confirm>,
}

impl SettingsUi {
    /// Asks before a destructive change; answering Reset sends [`SettingsInteraction::ResetSettings`].
    pub fn ask_reset(&mut self) {
        self.confirm = Some(Confirm::Reset);
        self.overlays.open_confirm(ConfirmSpec {
            title: "Reset all settings?".into(),
            body: "Theme, sound, device options and volumes go back to their defaults. Your songs, progress and account stay."
                .into(),
            primary: "Reset".into(),
            secondary: Some("Cancel".into()),
            danger: true,
            icon: Some(Icon::Retry),
        });
    }

    /// Whether a confirm dialog is open.
    #[cfg(test)]
    pub fn confirming(&self) -> Option<Confirm> {
        self.confirm.filter(|_| self.overlays.is_open())
    }
}

/// Where the next card of a section goes: one below the other, the card gap between them.
pub(super) struct Cards {
    x: f32,
    y: f32,
    w: f32,
}

impl Cards {
    pub fn new(rect: Rect) -> Self {
        Self { x: rect.x, y: rect.y, w: rect.w }
    }

    /// The next card, `h` high.
    pub fn next(&mut self, h: f32) -> Rect {
        let r = Rect::new(self.x, self.y, self.w, h);
        self.y = r.bottom() + space::CARD_GAP;
        r
    }

    /// Where something outside the cards goes, below the last one.
    pub fn free(&self) -> Rect {
        Rect::new(self.x, self.y, self.w, 0.0)
    }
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
fn body_height(section: SettingsSection, values: &Values, w: f32) -> f32 {
    match section {
        SettingsSection::General => general::height(values, w),
        SettingsSection::Appearance => appearance::height(values, w),
        SettingsSection::Accessibility => appearance::accessibility_height(values, w),
        SettingsSection::About => about::height(values, w),
        _ => 0.0,
    }
}

/// Draw the section's cards into `rect`. A section whose cards are not built yet draws nothing.
fn draw_body(section: SettingsSection, ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    match section {
        SettingsSection::General => general::draw(ui, values, rect, out),
        SettingsSection::Appearance => appearance::draw(values, rect, out),
        SettingsSection::Accessibility => appearance::draw_accessibility(values, rect, out),
        SettingsSection::About => about::draw(values, rect, out),
        _ => {}
    }
}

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
    let body_h = body_height(p.section, &p.values, w);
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
        draw_body(p.section, ui, &p.values, body, &mut out);
    });

    match ui.overlays.draw() {
        Some(OverlayResult::DialogPrimary) => {
            if let Some(Confirm::Reset) = ui.confirm.take() {
                out.interactions.push(SettingsInteraction::ResetSettings);
            }
        }
        Some(OverlayResult::DialogSecondary | OverlayResult::DialogDismissed) => ui.confirm = None,
        _ => {}
    }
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

    /// A setup with every row filled: public-domain pieces, an invented keyboard.
    pub(crate) fn sample_values() -> Values {
        use super::super::data::glance_rows;
        let device = crate::ui::shell::DeviceStatus { name: "Digital Piano".into(), detail: String::new(), connected: true };
        Values {
            glance: glance_rows(&device, None, Some("Concert Grand"), ThemeKind::Dark, "Modern", 2, Some(148)),
            piano_theme: "Modern".into(),
            text_scale: 100,
            settings_file: "~/Library/Application Support/neothesia/settings.ron".into(),
            ..Values::default()
        }
    }

    fn props(section: SettingsSection, window: f32) -> Props {
        Props { section, rail: window < 1600.0, back: false, values: sample_values() }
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

    /// The top-left of a section's cards when the page is not scrolled.
    fn section_body(section: SettingsSection, window: f32) -> Rect {
        let lay = layout(content(window), window < 1600.0);
        let w = body_width(lay.body.w);
        Rect::new(lay.body.x, lay.body.y + title_height(section, w) + BODY_GAP, w, 0.0)
    }

    /// A click at the centre of `r` on an existing page.
    fn click_on(ui: &mut SettingsUi, p: &Props, r: Rect, window: f32) -> Outcome {
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        run(ui, p, at(x, y), window);
        run(ui, p, press(x, y), window);
        run(ui, p, release(x, y), window)
    }

    fn only(out: Outcome) -> SettingsInteraction {
        let mut all = out.interactions;
        assert_eq!(all.len(), 1, "one choice per click");
        all.remove(0)
    }

    #[test]
    fn a_glance_row_opens_its_section_and_setup_runs_again() {
        let p = props(SettingsSection::General, 1920.0);
        let l = general::layout(&p.values, section_body(SettingsSection::General, 1920.0));
        assert_eq!(l.glance.len(), 4);
        for (row, section) in l.glance.iter().zip([
            SettingsSection::Devices,
            SettingsSection::PianoSound,
            SettingsSection::Appearance,
            SettingsSection::SongFolders,
        ]) {
            assert!(row.h >= size::HIT_MIN);
            let out = click(&p, *row, 1920.0);
            assert!(matches!(only(out), SettingsInteraction::ShowSection(s) if s == section), "{section:?}");
        }
        let out = click(&p, l.setup, 1920.0);
        assert!(matches!(only(out), SettingsInteraction::RunSetup));
    }

    #[test]
    fn reset_asks_first_and_cancel_changes_nothing() {
        crate::ui::kit::reset();
        let p = props(SettingsSection::General, 1920.0);
        let l = general::layout(&p.values, section_body(SettingsSection::General, 1920.0));
        let mut ui = SettingsUi::default();
        let out = click_on(&mut ui, &p, l.reset, 1920.0);
        assert!(out.interactions.is_empty(), "the click only asks");
        assert_eq!(ui.confirming(), Some(Confirm::Reset));

        // Cancel has the focus: Enter closes the dialog and nothing is sent.
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(out.interactions.is_empty());
        assert_eq!(ui.confirming(), None);
        assert!(!ui.overlays.is_open());

        // Asking again and choosing Reset (Tab moves to it) sends the reset.
        let out = click_on(&mut ui, &p, l.reset, 1920.0);
        assert!(out.interactions.is_empty());
        run(&mut ui, &p, keys(&[KeyCode::Tab]), 1920.0);
        let out = run(&mut ui, &p, keys(&[KeyCode::Enter]), 1920.0);
        assert!(matches!(only(out), SettingsInteraction::ResetSettings));
        assert_eq!(ui.confirming(), None);
        crate::ui::kit::reset();
    }

    #[test]
    fn the_tiles_and_switches_of_appearance_send_their_choice() {
        let p = props(SettingsSection::Appearance, 1920.0);
        let l = appearance::layout(section_body(SettingsSection::Appearance, 1920.0));
        let out = click(&p, l.app_tiles[1], 1920.0);
        assert!(matches!(only(out), SettingsInteraction::UiThemeSelected(ThemeKind::Light)));
        let out = click(&p, l.app_tiles[2], 1920.0);
        assert!(matches!(only(out), SettingsInteraction::UiThemeSelected(ThemeKind::HighContrast)));
        let out = click(&p, l.piano_tiles[3], 1920.0);
        assert!(matches!(only(out), SettingsInteraction::PianoThemeSelected(n) if n == "Neon"));
        let out = click(&p, l.follow_toggle, 1920.0);
        assert!(matches!(only(out), SettingsInteraction::FollowSystemTheme(true)));
        for tile in l.app_tiles.iter().chain(&l.piano_tiles) {
            assert!(tile.h >= size::HIT_MIN && tile.w >= size::HIT_MIN);
        }
    }

    #[test]
    fn accessibility_switches_and_text_sizes_send_their_choice() {
        let mut p = props(SettingsSection::Accessibility, 1920.0);
        let l = appearance::access_layout(&p.values, section_body(SettingsSection::Accessibility, 1920.0));
        assert!(matches!(only(click(&p, l.contrast_toggle, 1920.0)), SettingsInteraction::HighContrast(true)));
        assert!(matches!(only(click(&p, l.motion_toggle, 1920.0)), SettingsInteraction::ReduceMotion(true)));
        let third = Rect::new(l.segments.right() - l.segments.w / 6.0 - 20.0, l.segments.y, 40.0, l.segments.h);
        assert!(matches!(only(click(&p, third, 1920.0)), SettingsInteraction::TextScale(130)));
        // The same switches show the other state: High contrast on, motion reduced.
        p.values.theme = ThemeKind::HighContrast;
        p.values.reduce_motion = true;
        assert!(matches!(only(click(&p, l.contrast_toggle, 1920.0)), SettingsInteraction::HighContrast(false)));
        assert!(matches!(only(click(&p, l.motion_toggle, 1920.0)), SettingsInteraction::ReduceMotion(false)));
    }

    #[test]
    fn the_text_preview_grows_with_the_chosen_size() {
        let body = section_body(SettingsSection::Accessibility, 1920.0);
        let at_size = |pct| {
            let v = Values { text_scale: pct, ..sample_values() };
            let l = appearance::access_layout(&v, body);
            (l.preview.h, appearance::accessibility_height(&v, body.w))
        };
        let (small, small_total) = at_size(100);
        let (big, big_total) = at_size(130);
        assert!(big > small && big_total > small_total, "{small} {big}");
        // 115 %: 20 px padding, an overline, a 37 px title and a 32 px line.
        assert_eq!(at_size(115).0, 2.0 * 20.0 + 23.0 + 6.0 + 37.0 + 6.0 + 32.0);
    }

    #[test]
    fn the_keyboard_note_wraps_inside_its_width() {
        let (wide, h) = appearance::note_flow(1080.0);
        assert_eq!(h, appearance::NOTE_LINE_H - 4.0);
        assert!(wide.iter().all(|(_, _, y)| *y == 0.0));
        let (narrow, h) = appearance::note_flow(300.0);
        assert!(h > appearance::NOTE_LINE_H);
        assert_eq!(narrow.len(), wide.len());
        assert!(narrow.iter().any(|(_, _, y)| *y > 0.0));
    }

    #[test]
    fn about_links_open_the_licence_and_project_pages() {
        let p = props(SettingsSection::About, 1920.0);
        let l = about::layout(&p.values, section_body(SettingsSection::About, 1920.0));
        let links: Vec<_> = l.rows.iter().map(|(_, link)| link.is_some()).collect();
        assert_eq!(links, [true, true, false, true, false], "the bundled sound and the settings file have no link");
        let url = |i: usize| match only(click(&p, l.rows[i].1.unwrap(), 1920.0)) {
            SettingsInteraction::OpenUrl(u) => u,
            _ => panic!("not a link"),
        };
        assert_eq!(url(0), super::super::data::LICENCE_URL);
        assert_eq!(url(1), super::super::data::FONT_LICENCE_URL);
        assert_eq!(url(3), super::super::data::PROJECT_URL);
    }

    #[test]
    fn the_four_sections_draw_at_every_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        for pct in [100, 115, 130] {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for s in [SettingsSection::General, SettingsSection::Appearance, SettingsSection::Accessibility, SettingsSection::About] {
                    let mut p = props(s, 1920.0);
                    p.values.text_scale = pct;
                    let shapes = with_text_scale(pct, || draw_headless(&p, kind, 1920.0));
                    assert!(shapes > 30, "{s:?} {kind:?} {pct}");
                }
            }
        }
    }

    #[test]
    fn the_section_heights_match_where_the_cards_end() {
        let body = section_body(SettingsSection::General, 1920.0);
        let v = sample_values();
        assert_eq!(general::height(&v, body.w), general::layout(&v, body).cards[2].bottom() - body.y);
        assert_eq!(appearance::height(&v, body.w), appearance::layout(body).cards[2].bottom() - body.y);
        assert_eq!(about::height(&v, body.w), about::layout(&v, body).cards[1].bottom() - body.y);
    }

    /// One snapshot of the page: its file name, what it shows, the theme, and whether the reset
    /// confirm is open over it. Later sections add their cases here.
    struct Shot {
        name: &'static str,
        props: Props,
        kind: ThemeKind,
        window: f32,
        confirm: bool,
    }

    fn shot(name: &'static str, section: SettingsSection, kind: ThemeKind, values: Values) -> Shot {
        Shot { name, props: Props { values, ..props(section, 1920.0) }, kind, window: 1920.0, confirm: false }
    }

    fn settings_shots() -> Vec<Shot> {
        let dark = sample_values();
        let light = Values { theme: ThemeKind::Light, ..sample_values() };
        let contrast = Values { theme: ThemeKind::HighContrast, reduce_motion: true, text_scale: 115, ..sample_values() };
        vec![
            shot("settings-general-dark.png", SettingsSection::General, ThemeKind::Dark, dark.clone()),
            shot("settings-appearance-light.png", SettingsSection::Appearance, ThemeKind::Light, light.clone()),
            shot("settings-accessibility-high_contrast.png", SettingsSection::Accessibility, ThemeKind::HighContrast, contrast),
            shot("settings-about-light.png", SettingsSection::About, ThemeKind::Light, light),
            Shot { confirm: true, ..shot("settings-reset-confirm-dark.png", SettingsSection::General, ThemeKind::Dark, dark) },
        ]
    }

    /// The page in the shell, drawn offscreen.
    fn render_png(shot: &Shot) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::shell::{DeviceStatus, SidebarItem, shell_layout, sidebar};
        crate::ui::kit::reset();
        // Opening animations snap, so the dialog is fully shown in the first frames.
        crate::ui::theme::set_reduce_motion(true);
        let window = shot.window;
        let shell = shell_layout(window);
        let device = DeviceStatus { name: "Digital Piano".into(), detail: "USB MIDI \u{b7} ready".into(), connected: true };
        let mut ui = SettingsUi::default();
        if shot.confirm {
            ui.ask_reset();
        }
        let image = crate::ui::theme::with_theme(shot.kind, || {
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
                    let bg: gfx::Color = theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, window, gfx::VIRTUAL_H, bg);
                    sidebar(&shell, SidebarItem::Settings, &device);
                    draw(&mut ui, &shot.props, shell.content);
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::theme::set_reduce_motion(false);
        crate::ui::kit::reset();
        image
    }

    /// `SETTINGS_PNG_DIR=$PWD/design/studio-stage/5 cargo test -p neothesia write_settings_pngs -- --ignored`
    /// (an absolute path: tests run inside `neothesia/`).
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_settings_pngs() {
        let out = std::env::var_os("SETTINGS_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set SETTINGS_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        for shot in settings_shots() {
            render_png(&shot).save(out.join(shot.name)).unwrap();
        }
    }
}
