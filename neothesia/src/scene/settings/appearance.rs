//! Appearance (app theme, piano theme, motion) and Accessibility (high contrast, text size,
//! motion). Both show the same theme and motion state; a change in one is visible in the other.

use midi_file::Hand;
use neothesia_core::config::{Accidentals, KeyNames, NoteColours, NoteNaming, NoteView};
use neothesia_core::design::studio::{TextStyle, ThemeKind, radius, size, space, with_text_scale};
use piano_layout::KeyboardLayout;

use super::data::{
    PIANO_THEMES, TEXT_SCALES, Values, piano_theme_index, text_scale_index, theme_label,
};
use super::view::{Cards, Outcome, id};
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_corners, draw_rounded_rectangle_lines,
    draw_styled, draw_wrapped, text_width, wrap_lines,
};
use crate::note_style::NoteStyle;
use crate::render::ply::PianoKeyboardRenderer;
use crate::render::ply::piano_keyboard::KeyboardTheme;
use crate::render::ply::waterfall::{draw_note_bar, draw_note_label};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::with_alpha;
use crate::ui::kit::choice_grid::{choice_grid, choice_grid_height, choice_grid_rects};
use crate::ui::kit::display::{KBD_H, kbd, kbd_width};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::segmented::{segmented, segmented_fit, segmented_fit_width};
use crate::ui::kit::settings::{
    SettingRow, choice_tile, choice_tile_height, setting_row, setting_row_control,
    setting_row_extra, setting_row_height, settings_card, settings_card_content,
    settings_card_content_w, settings_card_height,
};
use crate::ui::kit::toggle::toggle;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, with_theme};

const TOGGLE_W: f32 = 52.0;
const APP_TILE_GAP: f32 = 16.0;
const APP_PREVIEW_H: f32 = 132.0;
const PIANO_TILE_GAP: f32 = 14.0;
const PIANO_PREVIEW_H: f32 = 120.0;
const TILES_PAD_TOP: f32 = space::S8;
const TILES_PAD_BOTTOM: f32 = space::S16;
const SEGMENT_W: f32 = 276.0;
const PREVIEW_PAD_Y: f32 = space::S20;
const PREVIEW_PAD_X: f32 = space::S24;
const PREVIEW_GAP: f32 = 6.0;
const PIANO_HELP: &str = "Colours of the keyboard and the falling notes while you play. Picking one also sets the note colours to Piano theme.";
const PREVIEW_STAGE_H: f32 = 216.0;
/// The part of the preview below the falling notes.
const PREVIEW_KEYS_H: f32 = 96.0;
const PREVIEW_STAGE_PAD: f32 = 8.0;
/// The preview's keyboard is two octaves, C to C.
const PREVIEW_RANGE: std::ops::RangeInclusive<u8> = 48..=72;

const THEMES: [ThemeKind; 3] = [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast];

fn follow_row() -> SettingRow<'static> {
    SettingRow {
        title: crate::wording::here("Match my computer", "Match my device"),
        help: Some(crate::wording::here(
            "Switch between Dark and Light when your computer does. High contrast stays as you set it.",
            "Switch between Dark and Light when your device does. High contrast stays as you set it.",
        )),
        control_w: TOGGLE_W,
        ..Default::default()
    }
}

fn motion_row(other: &'static str) -> SettingRow<'static> {
    SettingRow {
        title: "Reduce motion",
        help: Some(other),
        leading: Some(Icon::Motion),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

const MOTION_HELP_APPEARANCE: &str =
    "Turn off slides, zooms and screen shake. The same switch is in Accessibility.";
const MOTION_HELP_ACCESSIBILITY: &str =
    "Turn off slides, zooms and screen shake. The same switch is in Appearance.";

fn contrast_row() -> SettingRow<'static> {
    SettingRow {
        title: "High contrast",
        help: Some(
            "Black background, white text and strong outlines. The same as the High contrast theme in Appearance.",
        ),
        leading: Some(Icon::Contrast),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

const PREVIEW_DETAIL: &str = "Ludwig van Beethoven \u{b7} 2:55 \u{b7} Learn, both hands";

/// The lines of detail in a preview `w` wide, at `pct` percent.
fn text_preview_detail(pct: u16, w: f32) -> Vec<String> {
    with_text_scale(pct, || {
        wrap_lines(
            PREVIEW_DETAIL,
            TextStyle::Body,
            (w - 2.0 * PREVIEW_PAD_X).max(0.0),
            None,
        )
    })
}

/// The preview of the text size, `w` wide: an overline, a title and the detail (wrapped), at `pct` percent.
fn text_preview_h(pct: u16, w: f32) -> f32 {
    let detail_lines = text_preview_detail(pct, w).len().max(1) as f32;
    with_text_scale(pct, || {
        2.0 * PREVIEW_PAD_Y
            + TextStyle::Overline.spec().line_height
            + PREVIEW_GAP
            + TextStyle::H2.spec().line_height
            + PREVIEW_GAP
            + detail_lines * TextStyle::Body.spec().line_height
    })
}

/// The Text size row in a card `inner` wide.
fn text_size_row(pct: u16, inner: f32) -> SettingRow<'static> {
    let row = SettingRow {
        title: "Text size",
        help: Some("Makes all text bigger. Pages grow to fit and scroll where needed."),
        leading: Some(Icon::TextSize),
        control_w: SEGMENT_W,
        ..Default::default()
    };
    let preview_w = setting_row_extra(Rect::new(0.0, 0.0, inner, 0.0), &row).w;
    SettingRow {
        extra_h: text_preview_h(pct, preview_w),
        ..row
    }
}

// ---------------------------------------------------------------- previews

/// A miniature of the app in a theme's palette: sidebar, title and two cards.
fn paint_app_preview(r: Rect, kind: ThemeKind) {
    let pal = kind.palette();
    let radius = radius::CONTROL;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius, c(pal.bg));
    let side_w = 46.0;
    draw_rounded_rectangle_corners(
        r.x,
        r.y,
        side_w,
        r.h,
        [radius, 0.0, 0.0, radius],
        c(pal.sidebar),
    );
    draw_rounded_rectangle(r.x + side_w - 1.0, r.y, 1.0, r.h, 0.0, c(pal.border));
    for (i, col) in [
        (0, c(pal.accent)),
        (1, with_alpha(c(pal.text), 0.5)),
        (2, with_alpha(c(pal.text), 0.5)),
    ] {
        draw_rounded_rectangle(
            r.x + 8.0,
            r.y + 12.0 + i as f32 * 14.0,
            side_w - 16.0,
            8.0,
            3.0,
            col,
        );
    }
    let body = Rect::new(
        r.x + side_w + 12.0,
        r.y + 12.0,
        r.w - side_w - 24.0,
        r.h - 24.0,
    );
    draw_rounded_rectangle(body.x, body.y, body.w * 0.6, 10.0, 3.0, c(pal.text));
    let cards = Rect::new(body.x, body.y + 18.0, body.w, body.h - 18.0);
    let half = (cards.w - 8.0) / 2.0;
    for i in 0..2 {
        let cr = Rect::new(cards.x + i as f32 * (half + 8.0), cards.y, half, cards.h);
        draw_rounded_rectangle(cr.x, cr.y, cr.w, cr.h, 8.0, c(pal.surface));
        draw_rounded_rectangle_lines(
            cr.x + 0.5,
            cr.y + 0.5,
            cr.w - 1.0,
            cr.h - 1.0,
            7.5,
            1.0,
            c(pal.border),
        );
        if i == 0 {
            draw_rounded_rectangle(
                cr.x + 8.0,
                cr.y + 8.0,
                (cr.w - 16.0) * 0.7,
                6.0,
                3.0,
                with_alpha(c(pal.text), 0.6),
            );
            draw_rounded_rectangle(
                cr.x + 8.0,
                cr.y + 19.0,
                (cr.w - 16.0) * 0.5,
                14.0,
                4.0,
                c(pal.accent),
            );
        }
    }
    draw_rounded_rectangle_lines(
        r.x + 0.5,
        r.y + 0.5,
        r.w - 1.0,
        r.h - 1.0,
        radius - 0.5,
        1.0,
        c(pal.border),
    );
}

fn rgb((r, g, b): (u8, u8, u8)) -> crate::gfx::Color {
    crate::gfx::Color::from_rgba(r, g, b, 255)
}

/// Which notes of the theme the falling bars show: their left edge and height as a fraction
/// of the stage, and the note of the octave whose pressed colour they take.
const BARS: [(f32, f32, f32, f32, usize); 6] = [
    (0.04, 8.0, 0.08, 34.0, 0),
    (0.24, 22.0, 0.08, 26.0, 1),
    (0.44, 4.0, 0.08, 40.0, 4),
    (0.54, 30.0, 0.08, 16.0, 6),
    (0.74, 12.0, 0.08, 30.0, 9),
    (0.84, 34.0, 0.08, 12.0, 11),
];
const WHITE_NOTES: [usize; 7] = [0, 2, 4, 5, 7, 9, 11];
const BLACK_LEFTS: [f32; 7] = [0.07, 0.17, 0.37, 0.47, 0.57, 0.77, 0.87];
const NOTES_H: f32 = 66.0;

/// A theme's falling notes over its keyboard, on the dark stage the play view always has.
fn paint_piano_preview(r: Rect, name: &str) {
    let stage = with_theme(ThemeKind::Dark, || c(theme().bg));
    let radius = radius::CONTROL - 2.0;
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius, stage);
    let Some(theme) = KeyboardTheme::get_theme(name) else {
        return;
    };
    let notes = &theme.octave_theme.notes;
    for (left, top, w, h, note) in BARS {
        draw_rounded_rectangle(
            r.x + left * r.w,
            r.y + top,
            w * r.w,
            h,
            4.0,
            rgb(notes[note].pressed),
        );
    }
    let keys = Rect::new(r.x, r.y + NOTES_H, r.w, r.h - NOTES_H);
    let key_w = keys.w / 10.0;
    for i in 0..10 {
        let note = WHITE_NOTES[i % 7];
        let radii = match i {
            0 => [0.0, 0.0, 0.0, radius],
            9 => [0.0, 0.0, radius, 0.0],
            _ => [0.0; 4],
        };
        draw_rounded_rectangle_corners(
            keys.x + i as f32 * key_w,
            keys.y,
            key_w,
            keys.h,
            radii,
            rgb(notes[note].normal),
        );
        if i < 9 {
            draw_rounded_rectangle(
                keys.x + (i + 1) as f32 * key_w - 1.0,
                keys.y,
                1.0,
                keys.h,
                0.0,
                crate::gfx::Color::new(0.0, 0.0, 0.0, 0.18),
            );
        }
    }
    for left in BLACK_LEFTS {
        draw_rounded_rectangle_corners(
            keys.x + left * keys.w,
            keys.y,
            0.06 * keys.w,
            0.58 * keys.h,
            [0.0, 0.0, 2.0, 2.0],
            rgb(notes[1].normal),
        );
    }
}

// ---------------------------------------------------------------- notes

/// A falling note of the preview: its pitch, hand, top and height in the space above the keys
/// (0 to 1). One that reaches the bottom is playing, so its key is pressed.
const PREVIEW_NOTES: [(u8, Hand, f32, f32); 7] = [
    (48, Hand::Left, 0.45, 0.55),
    (52, Hand::Left, 0.12, 0.46),
    (56, Hand::Left, 0.34, 0.46),
    (60, Hand::Right, 0.0, 0.36),
    (62, Hand::Right, 0.20, 0.36),
    (64, Hand::Right, 0.60, 0.40),
    (69, Hand::Right, 0.06, 0.42),
];

/// Two octaves of keys and a few falling notes, drawn with the play view's own code.
fn paint_notes_preview(r: Rect, values: &Values) {
    // The play view is always dark.
    with_theme(ThemeKind::Dark, || {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, c(theme().bg));
        let keys = Rect::new(
            r.x + PREVIEW_STAGE_PAD,
            r.bottom() - PREVIEW_STAGE_PAD - PREVIEW_KEYS_H,
            r.w - 2.0 * PREVIEW_STAGE_PAD,
            PREVIEW_KEYS_H,
        );
        let layout = KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(PREVIEW_RANGE),
        );
        let style = values.note_style;
        let mut keyboard = PianoKeyboardRenderer::preview(
            layout,
            (keys.x, keys.y, keys.w, keys.h),
            &values.piano_theme,
            style,
            values.key_names,
        );
        keyboard.set_key_hands(PREVIEW_NOTES.iter().map(|n| (n.0, Some(n.1))));
        let top = r.y + PREVIEW_STAGE_PAD;
        let space = keys.y - top;
        for (pitch, _, from, len) in PREVIEW_NOTES {
            if from + len >= 1.0 {
                keyboard.highlight_key(pitch, true);
            }
        }
        keyboard.update(1.0);
        keyboard.render();
        let mut bars = Vec::new();
        for (pitch, hand, from, len) in PREVIEW_NOTES {
            let Some((x, w)) = keyboard.key_span(pitch) else {
                continue;
            };
            let look = style.look(pitch, Some(hand));
            let bar = (x + 0.5, top + from * space, w - 1.0, len * space - 3.0);
            draw_note_bar(bar.0, bar.1, bar.2, bar.3, &look);
            bars.push((pitch, bar, look));
        }
        if values.note_labels {
            for (pitch, (x, y, w, h), look) in bars {
                draw_note_label(&style.name(pitch), x, y, w, h, &look);
            }
        }
    });
}

/// The C of the chosen naming.
fn c_name(style: &NoteStyle) -> String {
    style.text(60)
}

fn naming_labels() -> [&'static str; 3] {
    ["Do R\u{e9} Mi", "C D E", "C D E \u{2026} H"]
}

const NAMINGS: [NoteNaming; 3] = [NoteNaming::Solfege, NoteNaming::English, NoteNaming::German];
const ACCIDENTAL_CHOICES: [Accidentals; 2] = [Accidentals::Sharps, Accidentals::Flats];
const KEY_NAME_CHOICES: [KeyNames; 3] = [KeyNames::Off, KeyNames::OnlyC, KeyNames::All];
const COLOUR_CHOICES: [NoteColours; 3] = [
    NoteColours::ByHand,
    NoteColours::PerNote,
    NoteColours::PianoTheme,
];

/// The options of one segmented row of the Notes card, and which is chosen.
fn note_choice(values: &Values, row: usize) -> (Vec<String>, usize) {
    let strings = |s: &[&str]| s.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    let style = &values.note_style;
    let at = |found: Option<usize>| found.unwrap_or(0);
    match row {
        0 => (
            strings(&naming_labels()),
            at(NAMINGS.iter().position(|n| *n == style.naming)),
        ),
        1 => (
            strings(&["Sharps", "Flats"]),
            at(ACCIDENTAL_CHOICES
                .iter()
                .position(|a| *a == style.accidentals)),
        ),
        2 => (
            vec![
                "Off".to_string(),
                format!("Only {}", c_name(style)),
                "All".to_string(),
            ],
            at(KEY_NAME_CHOICES.iter().position(|k| *k == values.key_names)),
        ),
        _ => (
            strings(&["By hand", "One per note", "Piano theme"]),
            at(COLOUR_CHOICES.iter().position(|k| *k == style.colours)),
        ),
    }
}

/// The interaction for segment `k` of the segmented row `row`.
fn note_interaction(row: usize, k: usize) -> SettingsInteraction {
    match row {
        0 => SettingsInteraction::NoteNamingSelected(NAMINGS[k]),
        1 => SettingsInteraction::AccidentalsSelected(ACCIDENTAL_CHOICES[k]),
        2 => SettingsInteraction::KeyNamesSelected(KEY_NAME_CHOICES[k]),
        _ => SettingsInteraction::NoteColoursSelected(COLOUR_CHOICES[k]),
    }
}

/// The setting rows of the Notes card: names, sharps or flats, keyboard, falling notes
/// (a toggle), colours. `choice` maps a segmented row to its row here.
const NOTE_TITLES: [&str; 5] = [
    "Note names",
    "Sharps or flats",
    "On the keyboard",
    "On falling notes",
    "Colours",
];
const TOGGLE_ROW: usize = 3;
/// Which row each segmented choice sits on.
const CHOICE_ROWS: [usize; 4] = [0, 1, 2, 4];

fn note_row(values: &Values, row: usize) -> SettingRow<'static> {
    let control_w = match CHOICE_ROWS.iter().position(|r| *r == row) {
        Some(choice) => {
            let options = note_choice(values, choice).0;
            let labels: Vec<&str> = options.iter().map(String::as_str).collect();
            segmented_fit_width(&labels, false)
        }
        None => TOGGLE_W,
    };
    SettingRow {
        title: NOTE_TITLES[row],
        control_w,
        first: row == 0,
        ..Default::default()
    }
}

const VIEW_COLUMNS: usize = 3;

/// The note view row: its title, and the grid under it.
fn view_row() -> SettingRow<'static> {
    SettingRow {
        title: "Note view",
        help: Some("How the notes come to you while you play."),
        extra_h: choice_grid_height(NoteView::BUILT.len(), VIEW_COLUMNS),
        ..Default::default()
    }
}

// ---------------------------------------------------------------- appearance

fn app_tile_h() -> f32 {
    choice_tile_height(APP_PREVIEW_H)
}

fn piano_tile_h() -> f32 {
    choice_tile_height(PIANO_PREVIEW_H)
}

fn piano_help_h(w: f32) -> f32 {
    wrap_lines(PIANO_HELP, TextStyle::Small, w, None).len() as f32
        * TextStyle::Small.spec().line_height
}

/// A toggle in the right of a row's control slot.
fn toggle_rect(slot: Rect) -> Rect {
    Rect::new(slot.right() - TOGGLE_W, slot.y, TOGGLE_W, slot.h)
}

/// Where everything on Appearance is, for a body `rect`.
pub(super) struct Layout {
    /// App theme, piano theme, notes, motion.
    pub cards: [Rect; 4],
    pub app_tiles: [Rect; 3],
    pub follow_row: Rect,
    pub follow_toggle: Rect,
    pub piano_tiles: [Rect; 5],
    pub notes_preview: Rect,
    pub note_rows: [Rect; 5],
    /// The segmented controls, in the order of the rows without the toggle.
    pub note_choices: [Rect; 4],
    pub labels_toggle: Rect,
    pub view_row: Rect,
    /// One button per view that can be chosen.
    pub view_buttons: Vec<Rect>,
    pub motion_row: Rect,
    pub motion_toggle: Rect,
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let (follow, motion) = (follow_row(), motion_row(MOTION_HELP_APPEARANCE));
    let (follow_h, motion_h) = (
        setting_row_height(&follow, inner),
        setting_row_height(&motion, inner),
    );
    let mut stack = Cards::new(rect);
    let theme_card = stack.next(settings_card_height(
        TILES_PAD_TOP + app_tile_h() + TILES_PAD_BOTTOM + follow_h,
    ));
    let piano_card = stack.next(settings_card_height(
        piano_help_h(inner) + TILES_PAD_TOP + piano_tile_h() + TILES_PAD_BOTTOM,
    ));
    let note_heights: [f32; 5] =
        [0, 1, 2, 3, 4].map(|i| setting_row_height(&note_row(values, i), inner));
    let view_h = setting_row_height(&view_row(), inner);
    let notes_card = stack.next(settings_card_height(
        PREVIEW_STAGE_H + TILES_PAD_BOTTOM + note_heights.iter().sum::<f32>() + view_h,
    ));
    let motion_card = stack.next(settings_card_height(motion_h));

    let body = settings_card_content(theme_card);
    let tile_w = (body.w - 2.0 * APP_TILE_GAP) / 3.0;
    let tiles_y = body.y + TILES_PAD_TOP;
    let app_tiles = [0, 1, 2].map(|i| {
        Rect::new(
            body.x + i as f32 * (tile_w + APP_TILE_GAP),
            tiles_y,
            tile_w,
            app_tile_h(),
        )
    });
    let follow_row = Rect::new(
        body.x,
        tiles_y + app_tile_h() + TILES_PAD_BOTTOM,
        body.w,
        follow_h,
    );

    let body = settings_card_content(piano_card);
    let tiles_y = body.y + piano_help_h(body.w) + TILES_PAD_TOP;
    let tile_w = (body.w - 4.0 * PIANO_TILE_GAP) / 5.0;
    let piano_tiles = [0, 1, 2, 3, 4].map(|i| {
        Rect::new(
            body.x + i as f32 * (tile_w + PIANO_TILE_GAP),
            tiles_y,
            tile_w,
            piano_tile_h(),
        )
    });

    let body = settings_card_content(notes_card);
    let notes_preview = Rect::new(body.x, body.y, body.w, PREVIEW_STAGE_H);
    let mut y = notes_preview.bottom() + TILES_PAD_BOTTOM;
    let note_rows = note_heights.map(|h| {
        let row = Rect::new(body.x, y, body.w, h);
        y += h;
        row
    });
    let control = |i: usize| setting_row_control(note_rows[i], &note_row(values, i));
    let view_rect = Rect::new(body.x, y, body.w, view_h);
    let grid = setting_row_extra(view_rect, &view_row());
    let view_buttons =
        choice_grid_rects(grid.x, grid.y, grid.w, NoteView::BUILT.len(), VIEW_COLUMNS);

    let body = settings_card_content(motion_card);
    let motion_row = Rect::new(body.x, body.y, body.w, motion_h);
    Layout {
        cards: [theme_card, piano_card, notes_card, motion_card],
        notes_preview,
        note_rows,
        view_row: view_rect,
        view_buttons,
        note_choices: CHOICE_ROWS.map(control),
        labels_toggle: toggle_rect(control(TOGGLE_ROW)),
        app_tiles,
        follow_row,
        follow_toggle: toggle_rect(setting_row_control(follow_row, &follow)),
        piano_tiles,
        motion_row,
        motion_toggle: toggle_rect(setting_row_control(motion_row, &motion)),
    }
}

pub fn height(values: &Values, w: f32) -> f32 {
    let l = layout(values, Rect::new(0.0, 0.0, w, 0.0));
    l.cards[3].bottom() - l.cards[0].y
}

/// A toggle at `rect`; `Some` with the new value when it flipped.
fn flip(name: &str, rect: Rect, on: bool) -> Option<bool> {
    let mut value = on;
    toggle(id(name), rect, &mut value, "", true)
        .clicked
        .then_some(value)
}

pub fn draw(values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(values, rect);

    settings_card(l.cards[0], "App theme");
    for (kind, r) in THEMES.into_iter().zip(l.app_tiles) {
        let res = choice_tile(
            id("app_theme").with(kind.id()),
            r,
            theme_label(kind),
            None,
            values.theme == kind,
            |p| {
                paint_app_preview(p, kind);
            },
        );
        if res.clicked {
            out.interactions
                .push(SettingsInteraction::UiThemeSelected(kind));
        }
    }
    setting_row(id("follow_row"), l.follow_row, &follow_row());
    if let Some(on) = flip("follow_system", l.follow_toggle, values.follow_system) {
        out.interactions
            .push(SettingsInteraction::FollowSystemTheme(on));
    }

    let body = settings_card(l.cards[1], "Piano theme");
    draw_wrapped(
        PIANO_HELP,
        body.x,
        body.y,
        body.w,
        TextStyle::Small,
        c(theme().text_muted),
        None,
    );
    let chosen = piano_theme_index(&values.piano_theme);
    for (i, (name, r)) in PIANO_THEMES.into_iter().zip(l.piano_tiles).enumerate() {
        let tag = (name == "Modern").then_some("Default");
        let res = choice_tile(
            id("piano_theme").with(name),
            r,
            name,
            tag,
            chosen == Some(i),
            |p| paint_piano_preview(p, name),
        );
        if res.clicked {
            out.interactions
                .push(SettingsInteraction::PianoThemeSelected(name.to_string()));
        }
    }

    settings_card(l.cards[2], "Notes");
    paint_notes_preview(l.notes_preview, values);
    for (i, row) in l.note_rows.into_iter().enumerate() {
        setting_row(id("note_row").with(i), row, &note_row(values, i));
    }
    for (choice, r) in l.note_choices.into_iter().enumerate() {
        let (options, mut selected) = note_choice(values, choice);
        let labels: Vec<&str> = options.iter().map(String::as_str).collect();
        let key = id("note_choice").with(choice);
        if segmented_fit(key, r, &labels, &mut selected, false, true).clicked {
            out.interactions.push(note_interaction(choice, selected));
        }
    }
    if let Some(on) = flip("falling_names", l.labels_toggle, values.note_labels) {
        out.interactions
            .push(SettingsInteraction::FallingNoteNames(on));
    }

    setting_row(id("note_view_row"), l.view_row, &view_row());
    let labels: Vec<&str> = NoteView::BUILT.iter().map(|v| v.label()).collect();
    let chosen = NoteView::BUILT
        .iter()
        .position(|v| *v == values.note_view.shown())
        .unwrap_or(0);
    if let Some(k) = choice_grid(id("note_view"), &l.view_buttons, &labels, chosen) {
        out.interactions
            .push(SettingsInteraction::NoteViewSelected(NoteView::BUILT[k]));
    }

    settings_card(l.cards[3], "Motion");
    setting_row(
        id("motion_row"),
        l.motion_row,
        &motion_row(MOTION_HELP_APPEARANCE),
    );
    if let Some(on) = flip("reduce_motion", l.motion_toggle, values.reduce_motion) {
        out.interactions.push(SettingsInteraction::ReduceMotion(on));
    }
}

// ---------------------------------------------------------------- accessibility

/// One piece of the keyboard note: a word of text or a key cap.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NotePart {
    Text(&'static str),
    Key(&'static str),
}

const NOTE_PARTS: [NotePart; 7] = [
    NotePart::Text("Every page works from the keyboard:"),
    NotePart::Key("Tab"),
    NotePart::Text("and the arrow keys move,"),
    NotePart::Key("Enter"),
    NotePart::Text("selects,"),
    NotePart::Key("Esc"),
    NotePart::Text("goes back."),
];

const NOTE_GAP: f32 = space::S8;
pub(super) const NOTE_LINE_H: f32 = KBD_H + 4.0;

fn part_width(part: NotePart) -> f32 {
    match part {
        NotePart::Text(t) => text_width(t, TextStyle::Small),
        NotePart::Key(k) => kbd_width(k),
    }
}

/// The parts of the keyboard note placed in lines no wider than `w`: each part's offset from
/// the top-left, and the height of the note.
pub fn note_flow(w: f32) -> (Vec<(NotePart, f32, f32)>, f32) {
    let (mut x, mut line) = (0.0, 0);
    let mut placed = Vec::new();
    for part in NOTE_PARTS {
        let pw = part_width(part);
        if x > 0.0 && x + pw > w {
            x = 0.0;
            line += 1;
        }
        placed.push((part, x, line as f32 * NOTE_LINE_H));
        x += pw + NOTE_GAP;
    }
    (placed, (line + 1) as f32 * NOTE_LINE_H - 4.0)
}

/// Where everything on Accessibility is, for a body `rect`.
pub(super) struct AccessLayout {
    pub cards: [Rect; 2],
    pub contrast_row: Rect,
    pub contrast_toggle: Rect,
    pub size_row: Rect,
    pub preview: Rect,
    pub segments: Rect,
    pub motion_row: Rect,
    pub motion_toggle: Rect,
    /// The keyboard note under the cards.
    pub note: Rect,
}

pub(super) fn access_layout(values: &Values, rect: Rect) -> AccessLayout {
    let inner = settings_card_content_w(rect.w);
    let (contrast, size_row, motion) = (
        contrast_row(),
        SettingRow {
            first: false,
            ..text_size_row(values.text_scale, inner)
        },
        motion_row(MOTION_HELP_ACCESSIBILITY),
    );
    let (contrast_h, size_h, motion_h) = (
        setting_row_height(&contrast, inner),
        setting_row_height(&size_row, inner),
        setting_row_height(&motion, inner),
    );
    let mut stack = Cards::new(rect);
    let seeing = stack.next(settings_card_height(contrast_h + size_h));
    let motion_card = stack.next(settings_card_height(motion_h));
    let note_top = stack.free();

    let body = settings_card_content(seeing);
    let contrast_row = Rect::new(body.x, body.y, body.w, contrast_h);
    let size_rect = Rect::new(body.x, body.y + contrast_h, body.w, size_h);
    let slot = setting_row_control(size_rect, &size_row);
    let body = settings_card_content(motion_card);
    let motion_rect = Rect::new(body.x, body.y, body.w, motion_h);
    AccessLayout {
        cards: [seeing, motion_card],
        contrast_row,
        contrast_toggle: toggle_rect(setting_row_control(contrast_row, &contrast)),
        size_row: size_rect,
        preview: setting_row_extra(size_rect, &size_row),
        segments: Rect::new(
            slot.x,
            slot.y + (slot.h - size::CONTROL) / 2.0,
            slot.w,
            size::CONTROL,
        ),
        motion_row: motion_rect,
        motion_toggle: toggle_rect(setting_row_control(motion_rect, &motion)),
        note: Rect::new(note_top.x, note_top.y, rect.w, note_flow(rect.w).1),
    }
}

pub fn accessibility_height(values: &Values, w: f32) -> f32 {
    access_layout(values, Rect::new(0.0, 0.0, w, 0.0))
        .note
        .bottom()
}

fn text_preview(rect: Rect, pct: u16) {
    let pal = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL + 2.0,
        c(pal.surface_raised),
    );
    let detail = text_preview_detail(pct, rect.w);
    with_text_scale(pct, || {
        let x = rect.x + PREVIEW_PAD_X;
        let mut y = rect.y + PREVIEW_PAD_Y;
        draw_styled("PREVIEW", x, y, TextStyle::Overline, c(pal.text_muted));
        y += TextStyle::Overline.spec().line_height + PREVIEW_GAP;
        draw_styled("F\u{fc}r Elise", x, y, TextStyle::H2, c(pal.text));
        y += TextStyle::H2.spec().line_height + PREVIEW_GAP;
        for line in &detail {
            draw_styled(line, x, y, TextStyle::Body, c(pal.text_muted));
            y += TextStyle::Body.spec().line_height;
        }
    });
}

pub fn draw_accessibility(values: &Values, rect: Rect, out: &mut Outcome) {
    let l = access_layout(values, rect);

    settings_card(l.cards[0], "Seeing");
    setting_row(id("contrast_row"), l.contrast_row, &contrast_row());
    if let Some(on) = flip(
        "high_contrast",
        l.contrast_toggle,
        values.theme == ThemeKind::HighContrast,
    ) {
        out.interactions.push(SettingsInteraction::HighContrast(on));
    }
    setting_row(
        id("text_size_row"),
        l.size_row,
        &SettingRow {
            first: false,
            ..text_size_row(values.text_scale, l.size_row.w)
        },
    );
    text_preview(l.preview, values.text_scale);
    let mut selected = text_scale_index(values.text_scale);
    let options = TEXT_SCALES.map(|s| format!("{s}%"));
    let labels: Vec<&str> = options.iter().map(String::as_str).collect();
    if segmented(id("text_scale"), l.segments, &labels, &mut selected, true).clicked {
        out.interactions
            .push(SettingsInteraction::TextScale(TEXT_SCALES[selected]));
    }

    settings_card(l.cards[1], "Motion");
    setting_row(
        id("motion_row"),
        l.motion_row,
        &motion_row(MOTION_HELP_ACCESSIBILITY),
    );
    if let Some(on) = flip("reduce_motion", l.motion_toggle, values.reduce_motion) {
        out.interactions.push(SettingsInteraction::ReduceMotion(on));
    }

    let pal = theme();
    for (part, dx, dy) in note_flow(rect.w).0 {
        match part {
            NotePart::Text(t) => {
                let top = l.note.y + dy + (KBD_H - TextStyle::Small.spec().line_height) / 2.0;
                draw_styled(t, l.note.x + dx, top, TextStyle::Small, c(pal.text_muted));
            }
            NotePart::Key(k) => {
                kbd((l.note.x + dx, l.note.y + dy), k);
            }
        }
    }
}
