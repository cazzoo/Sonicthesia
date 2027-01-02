//! Song folders: where the library looks for MIDI songs, the folders it always scans, and the
//! library scan.

use neothesia_core::design::studio::{TextStyle, size, space};

use super::data::{
    BuiltIn, FolderRowView, ScanView, Values, scan_caption, scan_fraction, songs_title,
};
use super::piano_sound::header_rect;
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::gfx::{draw_styled, ellipsize};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::display::{CHIP_H, ChipTone, chip, chip_width};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::progress::progress_bar;
use crate::ui::kit::settings::{
    LeadStyle, SettingRow, setting_row, setting_row_control, setting_row_height, settings_card,
    settings_card_content, settings_card_content_w, settings_card_height,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const EMPTY_H: f32 = 60.0;
const SCAN_HELP: &str =
    "Scan again to pick up songs you added, changed or removed outside Sonicthesia.";
const SCANNING: &str = "Scanning your folders\u{2026}";
const BUILT_IN_TAG: &str = "Built in";
const ADDED_TITLE: &str = "Songs in this browser";
const RUN_PAD: f32 = space::S16;
const RUN_GAP: f32 = space::S12;
const BAR_H: f32 = 6.0;

fn folder_row(folder: &FolderRowView, first: bool) -> SettingRow<'_> {
    SettingRow {
        title: &folder.name,
        help: Some(&folder.path),
        leading: Some(Icon::Folder),
        control_w: size::HIT_MIN,
        first,
        ..Default::default()
    }
}

fn built_in_row(kind: BuiltIn, first: bool) -> SettingRow<'static> {
    let (title, help, icon) = match kind {
        BuiltIn::Downloads => (
            "Community downloads",
            "Songs you download from Community. Always scanned.",
            Icon::Download,
        ),
        BuiltIn::Recordings => (
            "My recordings",
            "Takes you save in Create. Always scanned.",
            Icon::Music,
        ),
    };
    SettingRow {
        title,
        help: Some(help),
        leading: Some(icon),
        lead: LeadStyle::Neutral,
        control_w: chip_width(BUILT_IN_TAG, false),
        first,
        ..Default::default()
    }
}

fn add_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Add folder",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        icon: Some(Icon::Plus),
        ..Default::default()
    }
}

/// "3 songs · 48 KB".
fn added_line((songs, bytes): (usize, u64)) -> String {
    let count = match songs {
        1 => "1 song".to_string(),
        n => format!("{n} songs"),
    };
    let size = match bytes {
        0..1_000_000 => format!("{} KB", bytes.div_ceil(1000)),
        _ => format!("{:.1} MB", bytes as f64 / 1e6),
    };
    format!("{count} \u{b7} {size}")
}

fn add_songs_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Add songs",
        ..add_button()
    }
}

fn added_row(line: &str) -> SettingRow<'_> {
    SettingRow {
        title: ADDED_TITLE,
        help: Some(line),
        leading: Some(Icon::Music),
        control_w: button_width(&add_songs_button()),
        first: true,
        ..Default::default()
    }
}

/// The one card of a browser, which has no folders: where it is in `rect`, and its row.
fn added_layout(songs: (usize, u64), rect: Rect) -> (Rect, Rect) {
    let inner = settings_card_content_w(rect.w);
    let row_h = setting_row_height(&added_row(&added_line(songs)), inner);
    let card = Cards::new(rect).next(settings_card_height(row_h));
    let body = settings_card_content(card);
    (card, Rect::new(body.x, body.y, body.w, row_h))
}

fn draw_added(songs: (usize, u64), rect: Rect, out: &mut Outcome) {
    let (card, row) = added_layout(songs, rect);
    settings_card(card, "Your songs");
    let line = added_line(songs);
    let slot = setting_row(id("added"), row, &added_row(&line));
    let (w, h) = (
        button_width(&add_songs_button()),
        ButtonSize::Small.height(),
    );
    let at = Rect::new(slot.right() - w, slot.y + (slot.h - h) / 2.0, w, h);
    if button(id("songs_add"), at, &add_songs_button()).clicked {
        out.interactions.push(SettingsInteraction::AddSongDirectory);
    }
}

fn scan_button(running: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: "Scan now",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon: Some(Icon::Retry),
        enabled: !running,
        ..Default::default()
    }
}

fn scan_row(title: &str) -> SettingRow<'_> {
    SettingRow {
        title,
        help: Some(SCAN_HELP),
        control_w: button_width(&scan_button(false)),
        first: true,
        ..Default::default()
    }
}

/// Where the Library scan card puts things.
pub(super) enum ScanLayout {
    Idle {
        row: Rect,
        button: Rect,
    },
    Running {
        title: Rect,
        bar: Rect,
        caption: Rect,
        button: Rect,
    },
}

/// Where everything on Song folders is, for a body `rect`.
pub(super) struct Layout {
    pub yours: Rect,
    pub add: Rect,
    /// One row per folder of the player's.
    pub rows: Vec<Rect>,
    pub also: Option<Rect>,
    pub also_rows: Vec<Rect>,
    pub scan: Rect,
    pub scan_body: ScanLayout,
}

fn rows_h(heights: &[f32]) -> f32 {
    heights.iter().sum()
}

fn stack(content: Rect, heights: &[f32]) -> Vec<Rect> {
    super::controls::stack_rows(content, heights)
}

fn scan_content_h(values: &Values, inner: f32) -> f32 {
    match &values.scan {
        ScanView::Idle { songs } => setting_row_height(&scan_row(&songs_title(*songs)), inner),
        ScanView::Running { .. } => {
            let (strong, body) = (
                TextStyle::BodyStrong.spec().line_height,
                TextStyle::Body.spec().line_height,
            );
            RUN_PAD
                + strong
                + RUN_GAP
                + BAR_H
                + RUN_GAP
                + body
                + RUN_PAD
                + ButtonSize::Medium.height()
                + RUN_PAD
        }
    }
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let folder_hs: Vec<f32> = values
        .folders
        .iter()
        .enumerate()
        .map(|(i, f)| setting_row_height(&folder_row(f, i == 0), inner))
        .collect();
    let yours_content = if folder_hs.is_empty() {
        EMPTY_H
    } else {
        rows_h(&folder_hs)
    };
    let also_hs: Vec<f32> = values
        .built_in
        .iter()
        .enumerate()
        .map(|(i, k)| setting_row_height(&built_in_row(*k, i == 0), inner))
        .collect();

    let mut cards = Cards::new(rect);
    let yours = cards.next(settings_card_height(yours_content));
    let also = (!also_hs.is_empty()).then(|| cards.next(settings_card_height(rows_h(&also_hs))));
    let scan = cards.next(settings_card_height(scan_content_h(values, inner)));

    let add_w = button_width(&add_button());
    let header = header_rect(yours);
    let add = Rect::new(header.right() - add_w, header.y, add_w, header.h);
    let rows = stack(settings_card_content(yours), &folder_hs);
    let also_rows = also.map_or_else(Vec::new, |card| {
        stack(settings_card_content(card), &also_hs)
    });

    let body = settings_card_content(scan);
    let btn_h = ButtonSize::Medium.height();
    let scan_body = match &values.scan {
        ScanView::Idle { songs } => {
            let row = Rect::new(
                body.x,
                body.y,
                body.w,
                setting_row_height(&scan_row(&songs_title(*songs)), inner),
            );
            let slot = setting_row_control(row, &scan_row(""));
            let w = button_width(&scan_button(false));
            ScanLayout::Idle {
                row,
                button: Rect::new(slot.right() - w, slot.y + (slot.h - btn_h) / 2.0, w, btn_h),
            }
        }
        ScanView::Running { .. } => {
            let (strong, body_h) = (
                TextStyle::BodyStrong.spec().line_height,
                TextStyle::Body.spec().line_height,
            );
            let title = Rect::new(body.x, body.y + RUN_PAD, body.w, strong);
            let bar = Rect::new(body.x, title.bottom() + RUN_GAP, body.w, BAR_H);
            let caption = Rect::new(body.x, bar.bottom() + RUN_GAP, body.w, body_h);
            let w = button_width(&scan_button(true));
            ScanLayout::Running {
                title,
                bar,
                caption,
                button: Rect::new(body.x, caption.bottom() + RUN_PAD, w, btn_h),
            }
        }
    };
    Layout {
        yours,
        add,
        rows,
        also,
        also_rows,
        scan,
        scan_body,
    }
}

/// The height of the cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    if let Some(songs) = values.browser_songs {
        return added_layout(songs, Rect::new(0.0, 0.0, w, 0.0)).0.h;
    }
    let l = layout(values, Rect::new(0.0, 0.0, w, 0.0));
    l.scan.bottom() - l.yours.y
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    if let Some(songs) = values.browser_songs {
        return draw_added(songs, rect, out);
    }
    let l = layout(values, rect);
    let pal = theme();

    settings_card(l.yours, "Your folders");
    if button(id("folder_add"), l.add, &add_button()).clicked {
        out.interactions.push(SettingsInteraction::AddSongDirectory);
    }
    if values.folders.is_empty() {
        let content = settings_card_content(l.yours);
        let style = TextStyle::Small;
        draw_styled(
            "No folders configured",
            content.x,
            content.y + (EMPTY_H - style.spec().line_height) / 2.0,
            style,
            c(pal.text_muted),
        );
    }
    for (i, (row, folder)) in l.rows.iter().zip(&values.folders).enumerate() {
        let slot = setting_row(id("folder").with(i), *row, &folder_row(folder, i == 0));
        if icon_button(
            id("folder_remove").with(i),
            slot,
            Icon::Trash,
            "Remove folder",
            ButtonKind::Ghost,
            true,
        )
        .clicked
        {
            ui.ask_remove_folder(i, &folder.name);
        }
    }

    if let Some(card) = l.also {
        settings_card(card, "Also in your library");
        for (i, (row, kind)) in l.also_rows.iter().zip(&values.built_in).enumerate() {
            let slot = setting_row(id("built_in").with(i), *row, &built_in_row(*kind, i == 0));
            chip(
                (slot.x, slot.y + (slot.h - CHIP_H) / 2.0),
                BUILT_IN_TAG,
                ChipTone::Neutral,
                false,
            );
        }
    }

    settings_card(l.scan, "Library scan");
    match (&l.scan_body, &values.scan) {
        (ScanLayout::Idle { row, button: btn }, ScanView::Idle { songs }) => {
            setting_row(id("scan"), *row, &scan_row(&songs_title(*songs)));
            if button(id("scan_now"), *btn, &scan_button(false)).clicked {
                out.interactions.push(SettingsInteraction::RescanLibrary);
            }
        }
        (
            ScanLayout::Running {
                title,
                bar,
                caption,
                button: btn,
            },
            ScanView::Running {
                done,
                total,
                folder,
            },
        ) => {
            draw_styled(
                SCANNING,
                title.x,
                title.y,
                TextStyle::BodyStrong,
                c(pal.text),
            );
            progress_bar(
                *bar,
                scan_fraction(*done, *total),
                ChipTone::Accent,
                None,
                None,
            );
            let caption_text = scan_caption(*done, *total, folder);
            let text = ellipsize(&caption_text, TextStyle::Body, caption.w);
            draw_styled(
                &text,
                caption.x,
                caption.y,
                TextStyle::Body,
                c(pal.text_muted),
            );
            button(id("scan_now"), *btn, &scan_button(true));
        }
        _ => {}
    }
}
