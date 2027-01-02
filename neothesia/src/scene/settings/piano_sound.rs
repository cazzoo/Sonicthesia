//! Piano sound: the sound banks, the instruments of the highlighted bank, and the tone saved
//! for the chosen bank.
//!
//! [`PianoSound`] is the section's state. Listing the banks and reading their presets happens
//! in `update` ([`PianoSound::refresh`], [`PianoSound::poll`]), never in `render`; the view
//! only draws what the state holds and says what the player chose.

use std::path::{Path, PathBuf};

use neothesia_core::config::{Config, RoomV1, ToneV1, TouchV1};
use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::controls::{TOGGLE_W, slider_row, stack_rows};
use super::data::{PianoValues, Values, home_relative};
use super::view::{Cards, Confirm, Outcome, SettingsUi, id};
use crate::gfx::{
    draw_rounded_rectangle, draw_styled, draw_wrapped, ellipsize, text_width, wrap_lines,
};
use crate::output_manager::BankStatus;
use crate::settings::SettingsInteraction;
use crate::sound::bank::{
    BankEntry, BankFormat, BankSource, PresetInfo, imported_dir, list_banks, piano_presets,
};
use crate::sound::catalog::PresetCache;
use crate::sound::fallback::{self, Playing, Reason};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, with_alpha,
};
use crate::ui::kit::containers::scroll_area;
use crate::ui::kit::display::{CHIP_H, ChipTone, chip, chip_width};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{Visual, interact, paint_focus_ring};
use crate::ui::kit::overlay::ConfirmSpec;
use crate::ui::kit::segmented::{segmented_fit_pick, segmented_fit_width};
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_height, settings_card, settings_card_content,
    settings_card_content_w, settings_card_height,
};
use crate::ui::kit::toggle::{paint_radio, toggle};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// Two columns need cards about 530 px wide (the tone rows hold a 280 px slider). The wide
/// shell at 1920 gives the section 1160; below that it is one column.
const TWO_COLUMN_MIN_W: f32 = 1100.0;
const COLUMN_GAP: f32 = space::CARD_GAP;
/// The instrument list shows this many rows, then scrolls.
const PRESET_ROWS: usize = 10;
pub(super) const SLIDER_SLOT_W: f32 = 280.0;

const HEADER_H: f32 = size::HIT_MIN;
const HEADER_GAP: f32 = 4.0;
const BANK_PAD_Y: f32 = space::S12;
const ROW_PAD_Y: f32 = 10.0;
const RADIO_W: f32 = 24.0;
const RADIO_GAP: f32 = space::S24;
const TILE: f32 = 40.0;
const TITLE_GAP: f32 = 10.0;
const LINE_GAP: f32 = 2.0;
const NOTE_PAD_Y: f32 = space::S12;
const FOOTER_PAD_TOP: f32 = 10.0;
const FOOTER_PAD_BOTTOM: f32 = 6.0;
const EMPTY_H: f32 = 60.0;

const MISSING_TEXT: &str = "This file is gone; the bundled bank plays instead.";
const UNREADABLE_TEXT: &str = "This bank cannot be read and cannot be selected.";
const READING_TEXT: &str = "Reading presets…";
const NO_PIANO_TEXT: &str = "No piano found in this bank";
const PREVIEW_HELP: &str = "Hear the sound as it is now.";

// ---------------------------------------------------------------- pure logic

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BankRowState {
    Normal,
    Loading,
    Unreadable,
    Missing,
}

/// The name shown on a bank's row. Missing and Unreadable are said by the row's chip and line.
pub fn bank_row_title(entry: &BankEntry, state: BankRowState) -> String {
    match state {
        BankRowState::Loading => format!("{} · Loading…", entry.name),
        _ => entry.name.clone(),
    }
}

pub fn room_label(room: RoomV1) -> &'static str {
    match room {
        RoomV1::Dry => "Dry",
        RoomV1::SmallRoom => "Small room",
        RoomV1::Hall => "Hall",
    }
}

pub fn touch_label(touch: TouchV1) -> &'static str {
    match touch {
        TouchV1::Soft => "Soft",
        TouchV1::Normal => "Normal",
        TouchV1::Hard => "Hard",
        TouchV1::Fixed => "Fixed",
    }
}

/// The rooms and touches in segment order.
pub const ROOMS: [RoomV1; 3] = [RoomV1::Dry, RoomV1::SmallRoom, RoomV1::Hall];
pub const TOUCHES: [TouchV1; 4] = [
    TouchV1::Soft,
    TouchV1::Normal,
    TouchV1::Hard,
    TouchV1::Fixed,
];

fn room_labels() -> Vec<&'static str> {
    ROOMS.iter().map(|r| room_label(*r)).collect()
}

fn touch_labels() -> Vec<&'static str> {
    TOUCHES.iter().map(|t| touch_label(*t)).collect()
}

fn source_tag(source: BankSource) -> &'static str {
    match source {
        BankSource::Bundled => "Bundled",
        BankSource::Imported => "Imported",
        BankSource::Folder => "Folder",
    }
}

fn source_tone(source: BankSource) -> ChipTone {
    match source {
        BankSource::Bundled => ChipTone::Neutral,
        BankSource::Imported => ChipTone::Accent,
        BankSource::Folder => ChipTone::Info,
    }
}

fn file_name_of(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// The line under Preview: why it is off, what is loading or failing, or a note.
pub fn preview_help(can_preview: bool, status: &BankStatus, notice: Option<&str>) -> String {
    match status {
        _ if !can_preview => "Preview is off while a song is playing".to_string(),
        BankStatus::Loading(p) => format!("Loading {}…", file_name_of(p)),
        BankStatus::Fallback {
            wanted,
            reason,
            playing,
        } => fallback::notice_text(
            wanted,
            *reason,
            Some(match playing {
                Some(p) => Playing::Bank(p),
                None => Playing::Bundled,
            }),
        ),
        BankStatus::NoBank => crate::wording::words().no_bank.to_string(),
        _ => notice.unwrap_or(PREVIEW_HELP).to_string(),
    }
}

/// "1–3 of 3 pianos": the rows in view of `total`, `first` being the first row's index.
pub fn footer_text(first: usize, shown: usize, total: usize, pianos: bool) -> String {
    let noun = match (pianos, total) {
        (true, 1) => "piano",
        (true, _) => "pianos",
        (false, 1) => "instrument",
        (false, _) => "instruments",
    };
    format!(
        "{}–{} of {} {}",
        first + 1,
        (first + shown).min(total),
        total,
        noun
    )
}

/// The index of the first list row in view at scroll `offset`, rows `pitch` high.
fn first_in_view(offset: f32, pitch: f32) -> usize {
    (offset / pitch).round().max(0.0) as usize
}

fn hz_text(v: f32) -> String {
    format!("{} Hz", v.round() as i32)
}

fn db_text(v: f32) -> String {
    format!("{v:+.1} dB")
}

// ---------------------------------------------------------------- state

/// A bank on the list and whether its file was there when the list was read.
#[derive(Clone, Debug)]
pub struct BankRow {
    pub entry: BankEntry,
    pub exists: bool,
}

/// What the Instrument card shows.
enum InstrumentBody {
    Empty,
    Message(&'static str, ChipTone),
    Presets {
        rows: Vec<PresetInfo>,
        found_piano: bool,
    },
}

pub struct PianoSound {
    pub banks: Vec<BankRow>,
    /// The list must be read again (a folder, import or removal changed it, or the section was
    /// just opened). Done by `update`, never by `render`.
    pub needs_refresh: bool,
    cache: PresetCache,
    pub(super) highlighted: Option<PathBuf>,
    /// Set by the scene every frame.
    pub status: BankStatus,
    pub can_preview: bool,
    pub previewing: bool,
    pub importing: bool,
    pub notice: Option<String>,
    /// The bank folders as shown (`~` for the home folder), read with the list.
    folders: Vec<String>,
}

impl Default for PianoSound {
    fn default() -> Self {
        Self {
            banks: Vec::new(),
            needs_refresh: true,
            cache: PresetCache::new(),
            highlighted: None,
            status: BankStatus::Idle,
            can_preview: true,
            previewing: false,
            importing: false,
            notice: None,
            folders: Vec::new(),
        }
    }
}

impl PianoSound {
    /// Takes the presets the workers have read since last frame.
    pub fn poll(&mut self) {
        self.cache.poll();
    }

    /// Lists bank files (directory listing only) and starts reading their presets on workers.
    pub fn refresh(&mut self, config: &Config) {
        let bundled = crate::utils::resources::default_sf2();
        let home = std::env::var_os("HOME").map(PathBuf::from);
        self.refresh_from(config, bundled.as_deref(), &imported_dir(), home.as_deref());
    }

    fn refresh_from(
        &mut self,
        config: &Config,
        bundled: Option<&Path>,
        imported: &Path,
        home: Option<&Path>,
    ) {
        let folders = config.synth_config.soundfont_folders();
        let mut banks = list_banks(bundled, imported, folders);
        // A selected file that vanished stays visible so the user sees why the default plays.
        if let Some(sel) = config.bank_selection()
            && !platform::fs::exists(&sel.path)
            && !banks.iter().any(|b| b.path == sel.path)
        {
            banks.insert(
                0,
                BankEntry {
                    path: sel.path.clone(),
                    name: sel
                        .path
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or_default(),
                    source: BankSource::Folder,
                    format: BankFormat::Sf2,
                },
            );
        }
        self.banks = banks
            .into_iter()
            .map(|entry| {
                let exists = platform::fs::exists(&entry.path);
                self.cache.forget(&entry.path);
                if exists {
                    self.cache.request(&entry.path);
                }
                BankRow { entry, exists }
            })
            .collect();
        if self
            .highlighted
            .as_ref()
            .is_none_or(|h| !self.banks.iter().any(|b| &b.entry.path == h))
        {
            self.highlighted = config
                .bank_selection()
                .map(|s| s.path.clone())
                .filter(|p| self.banks.iter().any(|b| &b.entry.path == p))
                .or_else(|| self.banks.first().map(|b| b.entry.path.clone()));
        }
        self.folders = folders.iter().map(|f| home_relative(f, home)).collect();
        self.needs_refresh = false;
    }

    /// What the scene knows each frame and the section does not: the bank loading status, the
    /// preview state, and whether a bank is being imported.
    pub fn sync(
        &mut self,
        status: BankStatus,
        previewing: bool,
        can_preview: bool,
        importing: bool,
    ) {
        self.status = status;
        self.previewing = previewing;
        self.can_preview = can_preview;
        self.importing = importing;
    }

    fn row_state(&self, row: &BankRow) -> BankRowState {
        if !row.exists {
            return BankRowState::Missing;
        }
        let path = &row.entry.path;
        if matches!(&self.status, BankStatus::Fallback { wanted, reason: Reason::Unreadable, .. } if wanted == path)
        {
            return BankRowState::Unreadable;
        }
        match self.cache.get(path) {
            None => BankRowState::Loading,
            Some(Err(_)) => BankRowState::Unreadable,
            Some(Ok(_)) => {
                if matches!(&self.status, BankStatus::Loading(p) if p == path) {
                    BankRowState::Loading
                } else {
                    BankRowState::Normal
                }
            }
        }
    }

    fn highlighted_row(&self) -> Option<&BankRow> {
        let path = self.highlighted.as_ref()?;
        self.banks.iter().find(|b| &b.entry.path == path)
    }

    fn instrument_body(&self, show_all: bool) -> InstrumentBody {
        let Some(row) = self.highlighted_row() else {
            return InstrumentBody::Empty;
        };
        match self.row_state(row) {
            BankRowState::Missing => InstrumentBody::Message(MISSING_TEXT, ChipTone::Danger),
            BankRowState::Unreadable => InstrumentBody::Message(UNREADABLE_TEXT, ChipTone::Danger),
            _ => match self.cache.get(&row.entry.path) {
                Some(Ok(all)) => {
                    let (rows, found_piano) = piano_presets(all, show_all);
                    InstrumentBody::Presets { rows, found_piano }
                }
                _ => InstrumentBody::Message(READING_TEXT, ChipTone::Neutral),
            },
        }
    }

    /// Bank and preset the Preview button plays: the highlighted bank with the selected preset
    /// when it is the selected bank, else its first listed instrument.
    fn preview_target(&self, piano: &PianoValues) -> Option<(PathBuf, (u16, u16))> {
        let row = self.highlighted_row()?;
        if self.row_state(row) != BankRowState::Normal {
            return None;
        }
        let path = row.entry.path.clone();
        if let Some((_, bank, program)) = piano.selection.as_ref().filter(|(p, ..)| *p == path) {
            return Some((path, (*bank, *program)));
        }
        let InstrumentBody::Presets { rows, .. } = self.instrument_body(piano.show_all) else {
            return None;
        };
        let first = rows.first()?;
        Some((path, (first.bank, first.program)))
    }
}

// ---------------------------------------------------------------- layout

fn small_h() -> f32 {
    TextStyle::Small.spec().line_height
}

fn strong_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

/// The message under a bank's name, for a bank that cannot be used.
fn bank_message(state: BankRowState) -> Option<&'static str> {
    match state {
        BankRowState::Missing => Some(MISSING_TEXT),
        BankRowState::Unreadable => Some(UNREADABLE_TEXT),
        _ => None,
    }
}

/// The width of the name and message column of a bank row `w` wide.
fn bank_text_w(removable: bool, w: f32) -> f32 {
    (w - if removable {
        size::HIT_MIN + space::S12
    } else {
        0.0
    } - RADIO_W
        - RADIO_GAP)
        .max(0.0)
}

/// The message lines of a bank row, wrapped to its text column.
fn bank_message_lines(state: BankRowState, removable: bool, w: f32) -> Vec<String> {
    bank_message(state)
        .map(|m| wrap_lines(m, TextStyle::Small, bank_text_w(removable, w), None))
        .unwrap_or_default()
}

fn bank_row_h(state: BankRowState, removable: bool, w: f32) -> f32 {
    let lines = bank_message_lines(state, removable, w).len();
    let msg = if lines > 0 {
        LINE_GAP + lines as f32 * small_h()
    } else {
        0.0
    };
    2.0 * BANK_PAD_Y + CHIP_H + msg
}

fn bank_removable(bank: &BankRow) -> bool {
    bank.entry.source == BankSource::Imported
}

fn banks_content_h(p: &PianoSound, w: f32) -> f32 {
    if p.banks.is_empty() {
        EMPTY_H
    } else {
        p.banks
            .iter()
            .map(|b| bank_row_h(p.row_state(b), bank_removable(b), w))
            .sum()
    }
}

fn folder_row_h() -> f32 {
    2.0 * ROW_PAD_Y + size::HIT_MIN.max(TILE)
}

fn folders_content_h(p: &PianoSound) -> f32 {
    if p.folders.is_empty() {
        EMPTY_H
    } else {
        p.folders.len() as f32 * folder_row_h()
    }
}

pub(super) fn preset_row_h() -> f32 {
    2.0 * ROW_PAD_Y + strong_h() + LINE_GAP + small_h()
}

fn footer_h() -> f32 {
    FOOTER_PAD_TOP + TextStyle::Caption.spec().line_height + FOOTER_PAD_BOTTOM
}

fn note_h() -> f32 {
    2.0 * NOTE_PAD_Y + small_h()
}

fn message_lines(text: &str, w: f32) -> Vec<String> {
    wrap_lines(text, TextStyle::Small, w, None)
}

fn message_h(text: &str, w: f32) -> f32 {
    2.0 * NOTE_PAD_Y + message_lines(text, w).len() as f32 * small_h()
}

fn instrument_content_h(body: &InstrumentBody, w: f32) -> f32 {
    match body {
        InstrumentBody::Empty => 0.0,
        InstrumentBody::Message(text, _) => message_h(text, w),
        InstrumentBody::Presets { rows, found_piano } => {
            let note = if *found_piano { 0.0 } else { note_h() };
            note + rows.len().min(PRESET_ROWS) as f32 * preset_row_h()
                + if rows.is_empty() { 0.0 } else { footer_h() }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum ToneField {
    Preview,
    Room,
    Touch,
    Tuning,
    Volume,
}

const TONE_FIELDS: [ToneField; 5] = [
    ToneField::Preview,
    ToneField::Room,
    ToneField::Touch,
    ToneField::Tuning,
    ToneField::Volume,
];

fn preview_props(previewing: bool, enabled: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: if previewing {
            "Stop preview"
        } else {
            "Preview"
        },
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon: Some(if previewing { Icon::Close } else { Icon::Play }),
        enabled,
        ..Default::default()
    }
}

fn tone_row<'a>(field: ToneField, preview_help: &'a str, previewing: bool) -> SettingRow<'a> {
    let (title, help, control_w) = match field {
        ToneField::Preview => (
            "Preview",
            Some(preview_help),
            button_width(&preview_props(previewing, true)),
        ),
        ToneField::Room => ("Room", None, segmented_fit_width(&room_labels(), false)),
        ToneField::Touch => ("Touch", None, segmented_fit_width(&touch_labels(), false)),
        ToneField::Tuning => ("Tuning", Some("A4 pitch"), SLIDER_SLOT_W),
        ToneField::Volume => ("Volume", Some("Trim for this bank"), SLIDER_SLOT_W),
    };
    SettingRow {
        title,
        help,
        control_w,
        first: field == ToneField::Preview,
        ..Default::default()
    }
}

/// The Preview button inside its control slot.
fn preview_button_rect(slot: Rect) -> Rect {
    Rect::new(
        slot.x,
        slot.y + (slot.h - ButtonSize::Medium.height()) / 2.0,
        slot.w,
        ButtonSize::Medium.height(),
    )
}

/// The Preview button of the Tone card, for a Tone-card row `row`.
#[cfg(test)]
pub(super) fn preview_button_rect_in(p: &PianoSound, row: Rect) -> (Rect, ButtonProps<'static>) {
    let slot = crate::ui::kit::settings::setting_row_control(
        row,
        &tone_row(ToneField::Preview, &help_text(p), p.previewing),
    );
    (preview_button_rect(slot), preview_props(p.previewing, true))
}

fn tone_row_heights(help: &str, previewing: bool, inner: f32) -> Vec<f32> {
    TONE_FIELDS
        .iter()
        .map(|f| setting_row_height(&tone_row(*f, help, previewing), inner))
        .collect()
}

/// Where the four cards of Piano sound are, for a body `rect`.
pub(super) struct Layout {
    pub bank: Rect,
    pub folders: Rect,
    pub instrument: Rect,
    pub tone: Rect,
}

fn help_text(p: &PianoSound) -> String {
    preview_help(p.can_preview, &p.status, p.notice.as_deref())
}

/// Whether cards `w` wide are laid out in two columns.
pub(super) fn two_columns(w: f32) -> bool {
    w >= TWO_COLUMN_MIN_W
}

pub(super) fn layout(p: &PianoSound, values: &Values, rect: Rect) -> Layout {
    let two_columns = two_columns(rect.w);
    // A browser has no folders of banks to add.
    let has_folders = platform::caps().folders;
    let col_w = if two_columns {
        (rect.w - COLUMN_GAP) / 2.0
    } else {
        rect.w
    };
    let inner = settings_card_content_w(col_w);
    let help = help_text(p);

    let bank_h = settings_card_height(banks_content_h(p, inner));
    let folders_h = settings_card_height(folders_content_h(p));
    let instrument_h = settings_card_height(instrument_content_h(
        &p.instrument_body(values.piano.show_all),
        inner,
    ));
    let tone_h = settings_card_height(tone_row_heights(&help, p.previewing, inner).iter().sum());

    if two_columns {
        let mut left = Cards::new(Rect::new(rect.x, rect.y, col_w, 0.0));
        let mut right = Cards::new(Rect::new(rect.x + col_w + COLUMN_GAP, rect.y, col_w, 0.0));
        let bank = left.next(bank_h);
        let folders = if has_folders {
            left.next(folders_h)
        } else {
            Rect::default()
        };
        let instrument = right.next(instrument_h);
        let tone = right.next(tone_h);
        Layout {
            bank,
            folders,
            instrument,
            tone,
        }
    } else {
        let mut stack = Cards::new(rect);
        let bank = stack.next(bank_h);
        let instrument = stack.next(instrument_h);
        let tone = stack.next(tone_h);
        let folders = if has_folders {
            stack.next(folders_h)
        } else {
            Rect::default()
        };
        Layout {
            bank,
            folders,
            instrument,
            tone,
        }
    }
}

/// The height of the cards at width `w`.
pub fn height(p: &PianoSound, values: &Values, w: f32) -> f32 {
    let l = layout(p, values, Rect::new(0.0, 0.0, w, 0.0));
    [l.bank, l.folders, l.instrument, l.tone]
        .iter()
        .map(|r| r.bottom())
        .fold(0.0, f32::max)
}

/// The header of a card, where its action or switch goes.
pub(super) fn header_rect(card: Rect) -> Rect {
    let content = settings_card_content(card);
    Rect::new(
        content.x,
        content.y - HEADER_GAP - HEADER_H,
        content.w,
        HEADER_H,
    )
}

/// The rows of the Sound bank card, top to bottom, each with its state.
pub(super) fn bank_rows(p: &PianoSound, card: Rect) -> Vec<(Rect, BankRowState)> {
    let content = settings_card_content(card);
    let states: Vec<_> = p.banks.iter().map(|b| p.row_state(b)).collect();
    let heights: Vec<_> = states
        .iter()
        .zip(&p.banks)
        .map(|(s, b)| bank_row_h(*s, bank_removable(b), content.w))
        .collect();
    stack_rows(content, &heights)
        .into_iter()
        .zip(states)
        .collect()
}

/// The rows of the Bank folders card.
pub(super) fn folder_rows(p: &PianoSound, card: Rect) -> Vec<Rect> {
    stack_rows(
        settings_card_content(card),
        &vec![folder_row_h(); p.folders.len()],
    )
}

/// The Remove button at the right of a bank or folder row.
pub(super) fn remove_rect(row: Rect) -> Rect {
    Rect::new(
        row.right() - size::HIT_MIN,
        row.y + (row.h - size::HIT_MIN) / 2.0,
        size::HIT_MIN,
        size::HIT_MIN,
    )
}

/// Where the instrument list is in its card: the viewport, and above and below it the note and
/// the footer. `None` when the card shows no list.
pub(super) struct ListGeometry {
    pub note: Option<Rect>,
    pub view: Rect,
    pub footer: Rect,
}

pub(super) fn list_geometry(p: &PianoSound, values: &Values, card: Rect) -> Option<ListGeometry> {
    let InstrumentBody::Presets { rows, found_piano } = p.instrument_body(values.piano.show_all)
    else {
        return None;
    };
    let content = settings_card_content(card);
    let note = (!found_piano).then(|| Rect::new(content.x, content.y, content.w, note_h()));
    let top = content.y + note.map_or(0.0, |n| n.h);
    let shown = rows.len().min(PRESET_ROWS);
    let view = Rect::new(content.x, top, content.w, shown as f32 * preset_row_h());
    Some(ListGeometry {
        note,
        view,
        footer: Rect::new(content.x, view.bottom(), content.w, footer_h()),
    })
}

/// The rows of the Tone card, in field order.
pub(super) fn tone_rows(p: &PianoSound, card: Rect) -> Vec<Rect> {
    let content = settings_card_content(card);
    stack_rows(
        content,
        &tone_row_heights(&help_text(p), p.previewing, content.w),
    )
}

/// The segmented control of the Room (`room`) or Touch row, whose rect is `row`.
#[cfg(test)]
pub(super) fn segment_slot(row: Rect, room: bool, previewing: bool) -> Rect {
    let field = if room {
        ToneField::Room
    } else {
        ToneField::Touch
    };
    crate::ui::kit::settings::setting_row_control(row, &tone_row(field, "", previewing))
}

// ---------------------------------------------------------------- drawing

fn paint_hover(rect: Rect, hover: f32) {
    if hover > 0.0 {
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            with_alpha(c(theme().surface_hover), hover),
        );
    }
}

fn hairline(rect: Rect) {
    draw_rounded_rectangle(rect.x, rect.y, rect.w, 1.0, 0.0, c(theme().border));
}

fn empty_row(rect: Rect, text: &str) {
    let style = TextStyle::Small;
    draw_styled(
        text,
        rect.x,
        rect.y + (rect.h - style.spec().line_height) / 2.0,
        style,
        c(theme().text_muted),
    );
}

fn tone_color_of(tone: ChipTone) -> crate::gfx::Color {
    let p = theme();
    c(if tone == ChipTone::Danger {
        p.danger
    } else {
        p.text_muted
    })
}

/// The question asked before an imported bank's file is deleted.
fn remove_spec(entry: &BankEntry) -> ConfirmSpec {
    ConfirmSpec {
        title: format!("Remove {}?", entry.name),
        body: crate::wording::words().bank_delete_body.into(),
        primary: "Remove".into(),
        secondary: Some("Cancel".into()),
        danger: true,
        icon: Some(Icon::Trash),
    }
}

fn ask_remove(ui: &mut SettingsUi, entry: &BankEntry) {
    ui.confirm = Some(Confirm::RemoveBank(entry.path.clone()));
    ui.overlays.open_confirm(remove_spec(entry));
}

fn draw_bank_card(ui: &mut SettingsUi, card: Rect, out: &mut Outcome) {
    settings_card(card, "Sound bank");
    let header = header_rect(card);
    let import = ButtonProps {
        label: if ui.piano.importing {
            "Importing…"
        } else {
            "Import…"
        },
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        icon: Some(Icon::Upload),
        enabled: !ui.piano.importing,
        ..Default::default()
    };
    let w = button_width(&import);
    if button(
        id("bank_import"),
        Rect::new(header.right() - w, header.y, w, header.h),
        &import,
    )
    .clicked
    {
        out.interactions.push(SettingsInteraction::PianoSoundImport);
    }

    if ui.piano.banks.is_empty() {
        empty_row(
            Rect::new(header.x, settings_card_content(card).y, header.w, EMPTY_H),
            "No sound banks found",
        );
        return;
    }
    let p = theme();
    let rows = bank_rows(&ui.piano, card);
    let mut highlight = None;
    let mut remove = None;
    for (i, ((row, state), bank)) in rows.into_iter().zip(&ui.piano.banks).enumerate() {
        let entry = &bank.entry;
        let usable = matches!(state, BankRowState::Normal | BankRowState::Loading);
        let removable = bank_removable(bank);
        if i > 0 {
            hairline(row);
        }
        let pick_w = row.w
            - if removable {
                size::HIT_MIN + space::S12
            } else {
                0.0
            };
        let pick = Rect::new(row.x, row.y, pick_w, row.h);
        let res = interact(id("bank").with(i), pick, usable, true);
        let selected = ui.piano.highlighted.as_ref() == Some(&entry.path);
        if usable {
            paint_hover(pick.inset_xy(-space::S8, 0.0), res.visual.hover);
        }
        let visual = Visual {
            disabled: !usable,
            selected,
            ..res.visual
        };
        paint_radio(
            Rect::new(row.x, row.y, RADIO_W, row.h),
            visual,
            selected,
            "",
        );
        if res.clicked {
            highlight = Some(entry.path.clone());
        }

        let text_x = row.x + RADIO_W + RADIO_GAP;
        let text_w = (pick.right() - text_x).max(0.0);
        let (tag, tone) = match state {
            BankRowState::Missing => ("Missing", ChipTone::Danger),
            BankRowState::Unreadable => ("Unreadable", ChipTone::Danger),
            _ => (source_tag(entry.source), source_tone(entry.source)),
        };
        let strong = TextStyle::BodyStrong;
        let title_y = row.y + BANK_PAD_Y;
        let title = bank_row_title(entry, state);
        let name = ellipsize(
            &title,
            strong,
            (text_w - chip_width(tag, false) - TITLE_GAP).max(0.0),
        );
        draw_styled(
            &name,
            text_x,
            title_y + (CHIP_H - strong.spec().line_height) / 2.0,
            strong,
            c(p.text),
        );
        chip(
            (text_x + text_width(&name, strong) + TITLE_GAP, title_y),
            tag,
            tone,
            false,
        );
        for (n, line) in bank_message_lines(state, removable, row.w)
            .iter()
            .enumerate()
        {
            draw_styled(
                line,
                text_x,
                title_y + CHIP_H + LINE_GAP + n as f32 * small_h(),
                TextStyle::Small,
                c(p.danger),
            );
        }

        if removable {
            let r = remove_rect(row);
            if icon_button(
                id("bank_remove").with(i),
                r,
                Icon::Trash,
                "Remove",
                ButtonKind::Ghost,
                true,
            )
            .clicked
            {
                remove = Some(entry.clone());
            }
        }
    }
    if let Some(path) = highlight {
        ui.piano.highlighted = Some(path);
    }
    if let Some(entry) = remove {
        ask_remove(ui, &entry);
    }
}

fn draw_folders_card(ui: &SettingsUi, card: Rect, out: &mut Outcome) {
    settings_card(card, "Bank folders");
    let header = header_rect(card);
    let add = ButtonProps {
        label: "Add folder",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        icon: Some(Icon::Plus),
        ..Default::default()
    };
    let w = button_width(&add);
    if button(
        id("folder_add"),
        Rect::new(header.right() - w, header.y, w, header.h),
        &add,
    )
    .clicked
    {
        out.interactions
            .push(SettingsInteraction::AddSoundFontFolder);
    }
    if ui.piano.folders.is_empty() {
        empty_row(
            Rect::new(header.x, settings_card_content(card).y, header.w, EMPTY_H),
            "No folders configured",
        );
        return;
    }
    let p = theme();
    for (i, (row, path)) in folder_rows(&ui.piano, card)
        .into_iter()
        .zip(&ui.piano.folders)
        .enumerate()
    {
        if i > 0 {
            hairline(row);
        }
        let tile = Rect::new(row.x, row.y + (row.h - TILE) / 2.0, TILE, TILE);
        draw_rounded_rectangle(
            tile.x,
            tile.y,
            tile.w,
            tile.h,
            radius::CONTROL,
            c(p.surface_raised),
        );
        draw_icon(
            Icon::Folder,
            tile.x + TILE / 2.0,
            tile.y + TILE / 2.0,
            20.0,
            c(p.text_muted),
        );
        let text_x = tile.right() + RADIO_GAP;
        let text_w = (remove_rect(row).x - space::S12 - text_x).max(0.0);
        let strong = TextStyle::BodyStrong;
        draw_styled(
            &ellipsize(path, strong, text_w),
            text_x,
            row.y + (row.h - strong.spec().line_height) / 2.0,
            strong,
            c(p.text),
        );
        if icon_button(
            id("folder_remove").with(i),
            remove_rect(row),
            Icon::Trash,
            "Remove folder",
            ButtonKind::Ghost,
            true,
        )
        .clicked
        {
            out.interactions
                .push(SettingsInteraction::RemoveSoundFontFolder(i));
        }
    }
}

fn draw_instrument_card(ui: &mut SettingsUi, values: &Values, card: Rect, out: &mut Outcome) {
    settings_card(card, "Instrument");
    let p = theme();
    let header = header_rect(card);
    let mut show_all = values.piano.show_all;
    let switch = Rect::new(header.right() - TOGGLE_W, header.y, TOGGLE_W, header.h);
    if toggle(id("show_all"), switch, &mut show_all, "", true).clicked {
        out.interactions
            .push(SettingsInteraction::PianoSoundShowAll(show_all));
    }
    let label = "Show all instruments";
    let style = TextStyle::Small;
    draw_styled(
        label,
        switch.x - space::S12 - text_width(label, style),
        header.y + (header.h - style.spec().line_height) / 2.0,
        style,
        c(p.text_muted),
    );

    let content = settings_card_content(card);
    let body = ui.piano.instrument_body(values.piano.show_all);
    let (rows, found_piano) = match body {
        InstrumentBody::Empty => return,
        InstrumentBody::Message(text, tone) => {
            let style = TextStyle::Small;
            draw_wrapped(
                text,
                content.x,
                content.y + NOTE_PAD_Y,
                content.w,
                style,
                tone_color_of(tone),
                None,
            );
            return;
        }
        InstrumentBody::Presets { rows, found_piano } => (rows, found_piano),
    };
    let Some(geo) = list_geometry(&ui.piano, values, card) else {
        return;
    };
    let Some(bank) = ui.piano.highlighted.clone() else {
        return;
    };
    if let Some(note) = geo.note {
        draw_styled(
            NO_PIANO_TEXT,
            note.x,
            note.y + NOTE_PAD_Y,
            TextStyle::Small,
            c(p.accent_text),
        );
    }

    let pitch = preset_row_h();
    let selected = values
        .piano
        .selection
        .as_ref()
        .filter(|(path, ..)| *path == bank)
        .map(|(_, b, pr)| (*b, *pr));
    let list_id = id("presets").with(&bank);
    let state = scroll_area(list_id, geo.view, rows.len() as f32 * pitch, |c0| {
        let first = ((geo.view.y - c0.y) / pitch).floor().max(0.0) as usize;
        let last = (((geo.view.bottom() - c0.y) / pitch).ceil().max(0.0) as usize).min(rows.len());
        for (i, preset) in rows.iter().enumerate().take(last).skip(first) {
            let row = Rect::new(c0.x, c0.y + i as f32 * pitch, c0.w, pitch);
            let res = interact(id("preset").with(i), row, true, true);
            paint_hover(row.inset_xy(-space::S8, 2.0), res.visual.hover);
            if i > 0 {
                hairline(row);
            }
            let strong = TextStyle::BodyStrong;
            let is_sel = selected == Some((preset.bank, preset.program));
            let text_w = (row.w - 22.0 - space::S24).max(0.0);
            draw_styled(
                &ellipsize(&preset.name, strong, text_w),
                row.x,
                row.y + ROW_PAD_Y,
                strong,
                c(theme().text),
            );
            let sub = format!("Bank {} · program {}", preset.bank, preset.program);
            draw_styled(
                &sub,
                row.x,
                row.y + ROW_PAD_Y + strong.spec().line_height + LINE_GAP,
                TextStyle::Small,
                c(theme().text_muted),
            );
            if is_sel {
                draw_icon(
                    Icon::Check,
                    row.right() - 11.0,
                    row.y + row.h / 2.0,
                    22.0,
                    c(theme().accent),
                );
            }
            if res.visual.focused {
                paint_focus_ring(
                    row.inset_xy(-space::S8, 2.0),
                    radius::CONTROL,
                    c(theme().surface),
                );
            }
            if res.clicked {
                out.interactions
                    .push(SettingsInteraction::PianoSoundSelect {
                        path: bank.clone(),
                        bank: preset.bank,
                        program: preset.program,
                    });
            }
        }
    });

    hairline(geo.footer);
    let first = first_in_view(state.offset, pitch);
    let shown = rows.len().min(PRESET_ROWS);
    let text = footer_text(
        first,
        shown,
        rows.len(),
        !values.piano.show_all && found_piano,
    );
    draw_styled(
        &text,
        geo.footer.x,
        geo.footer.y + FOOTER_PAD_TOP,
        TextStyle::Caption,
        c(p.text_muted),
    );
}

fn draw_tone_card(ui: &SettingsUi, values: &Values, card: Rect, out: &mut Outcome) {
    settings_card(card, "Tone");
    let state = &ui.piano;
    let help = help_text(state);
    let rows = tone_rows(state, card);
    let tone = values.piano.tone;

    let preview_row = rows[0];
    let slot = setting_row(
        id("preview_row"),
        preview_row,
        &tone_row(ToneField::Preview, &help, state.previewing),
    );
    let target = state.preview_target(&values.piano);
    let props = preview_props(state.previewing, state.can_preview && target.is_some());
    let r = preview_button_rect(slot);
    if button(id("preview"), r, &props).clicked
        && let Some((path, preset)) = target
    {
        out.interactions
            .push(SettingsInteraction::PianoSoundPreview { path, preset });
    }

    for (field, row) in [(ToneField::Room, rows[1]), (ToneField::Touch, rows[2])] {
        let slot = setting_row(
            id("tone_row").with(field as u8),
            row,
            &tone_row(field, "", state.previewing),
        );
        let (labels, current) = match field {
            ToneField::Room => (room_labels(), ROOMS.iter().position(|r| *r == tone.room)),
            _ => (
                touch_labels(),
                TOUCHES.iter().position(|t| *t == tone.touch),
            ),
        };
        if let Some(i) = segmented_fit_pick(
            id("tone_seg").with(field as u8),
            slot,
            &labels,
            current,
            false,
            true,
        ) && current != Some(i)
        {
            out.interactions
                .push(SettingsInteraction::PianoSoundTone(match field {
                    ToneField::Room => ToneV1 {
                        room: ROOMS[i],
                        ..tone
                    },
                    _ => ToneV1 {
                        touch: TOUCHES[i],
                        ..tone
                    },
                }));
        }
    }

    let tuning = slider_row(
        id("tuning"),
        rows[3],
        &tone_row(ToneField::Tuning, &help, state.previewing),
        tone.a4_hz,
        430.0..=450.0,
        1.0,
        hz_text,
    );
    if let Some(v) = tuning.changed {
        out.interactions
            .push(SettingsInteraction::PianoSoundTone(ToneV1 {
                a4_hz: v,
                ..tone
            }));
    }
    let volume = slider_row(
        id("volume_trim"),
        rows[4],
        &tone_row(ToneField::Volume, &help, state.previewing),
        tone.trim_db,
        -12.0..=6.0,
        0.5,
        db_text,
    );
    if let Some(v) = volume.changed {
        out.interactions
            .push(SettingsInteraction::PianoSoundTone(ToneV1 {
                trim_db: v,
                ..tone
            }));
    }
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(&ui.piano, values, rect);
    draw_bank_card(ui, l.bank, out);
    draw_instrument_card(ui, values, l.instrument, out);
    draw_tone_card(ui, values, l.tone, out);
    if platform::caps().folders {
        draw_folders_card(ui, l.folders, out);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) fn bank(name: &str, source: BankSource, exists: bool) -> BankRow {
        BankRow {
            entry: BankEntry {
                path: PathBuf::from(format!("/banks/{name}.sf2")),
                name: name.to_string(),
                source,
                format: BankFormat::Sf2,
            },
            exists,
        }
    }

    fn preset(name: &str, bank: u16, program: u16) -> PresetInfo {
        PresetInfo {
            name: name.to_string(),
            bank,
            program,
        }
    }

    /// The board's banks: public-domain-free invented names, one of each kind, one gone.
    pub(crate) fn sample() -> PianoSound {
        let mut p = PianoSound::default();
        p.banks = vec![
            bank("Concert Grand", BankSource::Imported, true),
            bank("default", BankSource::Bundled, true),
            bank("Felt Upright", BankSource::Folder, true),
            bank("Old Studio", BankSource::Folder, false),
        ];
        let presets = vec![
            preset("Grand Piano", 0, 0),
            preset("Bright Piano", 0, 1),
            preset("Electric Grand", 0, 2),
        ];
        for b in &p.banks[..3] {
            p.cache.insert(&b.entry.path, Ok(presets.clone()));
        }
        p.highlighted = Some(p.banks[0].entry.path.clone());
        p.folders = vec!["~/Music/Sound banks".to_string()];
        p.needs_refresh = false;
        p
    }

    /// A bank with `n` presets of bank 0, for lists that scroll.
    pub(crate) fn with_presets(n: u16) -> PianoSound {
        let mut p = sample();
        let many: Vec<_> = (0..n)
            .map(|i| preset(&format!("Instrument {i}"), 0, i))
            .collect();
        let path = p.banks[0].entry.path.clone();
        p.cache.insert(&path, Ok(many));
        p
    }

    fn row(p: &PianoSound, i: usize) -> BankRowState {
        p.row_state(&p.banks[i])
    }

    #[test]
    fn row_titles_and_labels() {
        let e = bank("Grand", BankSource::Folder, true).entry;
        assert_eq!(bank_row_title(&e, BankRowState::Normal), "Grand");
        assert_eq!(
            bank_row_title(&e, BankRowState::Loading),
            "Grand · Loading…"
        );
        // The chip says Missing or Unreadable, so the title stays the name.
        assert_eq!(bank_row_title(&e, BankRowState::Missing), "Grand");
        assert_eq!(bank_row_title(&e, BankRowState::Unreadable), "Grand");
        assert_eq!(room_label(RoomV1::SmallRoom), "Small room");
        assert_eq!(touch_label(TouchV1::Fixed), "Fixed");
        assert_eq!(source_tag(BankSource::Bundled), "Bundled");
        assert_eq!(source_tag(BankSource::Imported), "Imported");
        assert_eq!(source_tag(BankSource::Folder), "Folder");
    }

    #[test]
    fn rooms_and_touches_run_in_segment_order_and_cover_every_value() {
        assert_eq!(room_labels(), ["Dry", "Small room", "Hall"]);
        assert_eq!(touch_labels(), ["Soft", "Normal", "Hard", "Fixed"]);
        for room in [RoomV1::Dry, RoomV1::SmallRoom, RoomV1::Hall] {
            assert!(ROOMS.contains(&room));
        }
        for touch in [
            TouchV1::Soft,
            TouchV1::Normal,
            TouchV1::Hard,
            TouchV1::Fixed,
        ] {
            assert!(TOUCHES.contains(&touch));
        }
    }

    #[test]
    fn the_preview_line_says_why_preview_is_off() {
        let idle = BankStatus::Idle;
        assert_eq!(
            preview_help(true, &idle, None),
            "Hear the sound as it is now."
        );
        assert_eq!(preview_help(true, &idle, Some("Saved")), "Saved");
        assert_eq!(
            preview_help(false, &idle, Some("Saved")),
            "Preview is off while a song is playing"
        );
        let loading = BankStatus::Loading(PathBuf::from("/banks/Felt Upright.sf2"));
        assert_eq!(
            preview_help(true, &loading, None),
            "Loading Felt Upright.sf2…"
        );
        let fallback = BankStatus::Fallback {
            wanted: PathBuf::from("/banks/Broken.sf2"),
            reason: Reason::Unreadable,
            playing: None,
        };
        assert_eq!(
            preview_help(true, &fallback, None),
            "“Broken” could not be loaded. Playing the built-in piano instead."
        );
        let missing = BankStatus::Fallback {
            wanted: PathBuf::from("/banks/Gone.sf2"),
            reason: Reason::Missing,
            playing: Some(PathBuf::from("/banks/Grand.sf2")),
        };
        assert_eq!(
            preview_help(true, &missing, None),
            "“Gone” was not found. Playing “Grand” instead."
        );
        assert_eq!(
            preview_help(true, &BankStatus::NoBank, None),
            "No sound bank loaded. Import one or add a folder."
        );
        assert_eq!(
            preview_help(false, &BankStatus::NoBank, None),
            "Preview is off while a song is playing"
        );
    }

    #[test]
    fn the_footer_counts_the_rows_in_view() {
        assert_eq!(footer_text(0, 3, 3, true), "1–3 of 3 pianos");
        assert_eq!(footer_text(0, 1, 1, true), "1–1 of 1 piano");
        assert_eq!(footer_text(4, 10, 40, false), "5–14 of 40 instruments");
        assert_eq!(footer_text(35, 10, 40, false), "36–40 of 40 instruments");
        assert_eq!(first_in_view(0.0, 70.0), 0);
        assert_eq!(first_in_view(140.0, 70.0), 2);
    }

    #[test]
    fn tone_values_read_as_the_rows_show_them() {
        assert_eq!(hz_text(440.0), "440 Hz");
        assert_eq!(hz_text(439.6), "440 Hz");
        assert_eq!(db_text(0.0), "+0.0 dB");
        assert_eq!(db_text(-2.5), "-2.5 dB");
        assert_eq!(db_text(6.0), "+6.0 dB");
    }

    #[test]
    fn a_bank_is_missing_loading_unreadable_or_normal() {
        let mut p = sample();
        assert_eq!(row(&p, 0), BankRowState::Normal);
        assert_eq!(row(&p, 3), BankRowState::Missing);
        p.cache
            .insert(&p.banks[1].entry.path.clone(), Err("bad header".into()));
        assert_eq!(row(&p, 1), BankRowState::Unreadable);
        // Nothing read yet.
        let path = p.banks[2].entry.path.clone();
        p.cache.forget(&path);
        assert_eq!(row(&p, 2), BankRowState::Loading);
        // A bank the output failed to load is unreadable, and one it is loading is loading.
        p.cache.insert(&path, Ok(vec![preset("Grand Piano", 0, 0)]));
        p.status = BankStatus::Fallback {
            wanted: path.clone(),
            reason: Reason::Unreadable,
            playing: None,
        };
        assert_eq!(row(&p, 2), BankRowState::Unreadable);
        // The bank that plays instead is fine, and so is a missing one that is not this row.
        p.status = BankStatus::Fallback {
            wanted: PathBuf::from("/banks/Other.sf2"),
            reason: Reason::Unreadable,
            playing: Some(path.clone()),
        };
        assert_eq!(row(&p, 2), BankRowState::Normal);
        p.status = BankStatus::NoBank;
        assert_eq!(row(&p, 2), BankRowState::Normal);
        p.status = BankStatus::Loading(path);
        assert_eq!(row(&p, 2), BankRowState::Loading);
    }

    #[test]
    fn the_instrument_card_explains_a_bank_that_cannot_be_used() {
        let mut p = sample();
        assert!(matches!(
            p.instrument_body(false),
            InstrumentBody::Presets {
                found_piano: true,
                ..
            }
        ));
        p.highlighted = Some(p.banks[3].entry.path.clone());
        assert!(
            matches!(p.instrument_body(false), InstrumentBody::Message(m, ChipTone::Danger) if m.starts_with("This file is gone"))
        );
        let path = p.banks[1].entry.path.clone();
        p.cache.insert(&path, Err("bad".into()));
        p.highlighted = Some(path);
        assert!(
            matches!(p.instrument_body(false), InstrumentBody::Message(m, _) if m.contains("cannot be read"))
        );
        p.highlighted = None;
        assert!(matches!(p.instrument_body(false), InstrumentBody::Empty));
    }

    #[test]
    fn preview_plays_the_chosen_instrument_or_the_first_of_a_browsed_bank() {
        let mut p = sample();
        let concert = p.banks[0].entry.path.clone();
        let chosen = PianoValues {
            selection: Some((concert.clone(), 0, 2)),
            ..Default::default()
        };
        assert_eq!(p.preview_target(&chosen), Some((concert, (0, 2))));
        // Browsing another bank previews its first listed instrument.
        let felt = p.banks[2].entry.path.clone();
        p.highlighted = Some(felt.clone());
        assert_eq!(p.preview_target(&chosen), Some((felt, (0, 0))));
        // Nothing to play from a bank that is gone or still loading.
        p.highlighted = Some(p.banks[3].entry.path.clone());
        assert_eq!(p.preview_target(&chosen), None);
    }

    #[test]
    fn refreshing_lists_the_banks_keeps_a_vanished_choice_and_shows_folders_with_a_tilde() {
        let dir = tempfile::tempdir().unwrap();
        let imported = dir.path().join("imported");
        let folder = dir.path().join("Sound banks");
        std::fs::create_dir_all(&imported).unwrap();
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(imported.join("Concert Grand.sf2"), b"not a bank").unwrap();
        std::fs::write(folder.join("Felt Upright.sf2"), b"not a bank").unwrap();
        std::fs::write(folder.join("notes.txt"), b"ignored").unwrap();

        let mut config = Config::for_tests();
        config.synth_config.add_soundfont_folder(folder.clone());
        let gone = dir.path().join("Old Studio.sf2");
        config.set_bank_selection(neothesia_core::config::BankSelectionV1 {
            path: gone.clone(),
            bank: 0,
            program: 0,
        });

        let mut p = PianoSound::default();
        assert!(p.needs_refresh);
        p.refresh_from(&config, None, &imported, Some(dir.path()));
        assert!(!p.needs_refresh);
        let names: Vec<_> = p
            .banks
            .iter()
            .map(|b| (b.entry.name.as_str(), b.entry.source, b.exists))
            .collect();
        assert_eq!(
            names,
            [
                ("Old Studio.sf2", BankSource::Folder, false),
                ("Concert Grand", BankSource::Imported, true),
                ("Felt Upright", BankSource::Folder, true),
            ]
        );
        // The chosen bank is the one highlighted, even though its file is gone.
        assert_eq!(p.highlighted, Some(gone));
        assert_eq!(p.folders, ["~/Sound banks"]);
        assert_eq!(row(&p, 0), BankRowState::Missing);
    }

    #[test]
    fn refreshing_highlights_the_first_bank_when_nothing_is_chosen() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("a.sf3"), b"x").unwrap();
        let mut p = PianoSound::default();
        p.refresh_from(&Config::for_tests(), None, dir.path(), None);
        assert_eq!(p.highlighted, Some(dir.path().join("a.sf3")));
        // A highlight that is still on the list stays.
        let first = p.highlighted.clone();
        p.refresh_from(&Config::for_tests(), None, dir.path(), None);
        assert_eq!(p.highlighted, first);
    }

    #[test]
    fn the_remove_question_names_the_bank_and_is_a_danger_confirm() {
        let spec = remove_spec(&sample().banks[0].entry);
        assert_eq!(spec.title, "Remove Concert Grand?");
        assert_eq!(spec.primary, "Remove");
        assert_eq!(spec.secondary.as_deref(), Some("Cancel"));
        assert!(spec.danger);
    }

    #[test]
    fn the_list_shows_ten_rows_then_scrolls() {
        // Every instrument listed, not only the pianos.
        let values = Values {
            piano: PianoValues {
                show_all: true,
                ..Default::default()
            },
            ..Values::default()
        };
        let few = sample();
        let many = with_presets(40);
        let card = Rect::new(0.0, 0.0, 568.0, 900.0);
        let a = list_geometry(&few, &values, card).unwrap();
        let b = list_geometry(&many, &values, card).unwrap();
        assert_eq!(a.view.h, 3.0 * preset_row_h());
        assert_eq!(b.view.h, PRESET_ROWS as f32 * preset_row_h());
        assert_eq!(b.footer.y, b.view.bottom());
    }
}
