//! Devices: the keyboards, the computer keyboard and the microphone, and the options of an
//! enabled LUMI in place of the list.

use neothesia_core::config::{
    ComputerKeyboardChoice, ComputerKeyboardLayout, LUMI_UI_BRIGHTNESS, LUMI_UI_FIXED_VELOCITY,
    LUMI_UI_SENSITIVITY, LumiSettingsV1, LumiSongColours, MicSettingsV1,
};
use neothesia_core::design::studio::{TextStyle, radius, size, space, text_scale};

use ::devices::mic::MicStatus;
use ::devices::{DeviceSettings, MIC_ID};

use super::controls::{
    SLIDER_W, TOGGLE_W, as_strs, select_row, slider_row, stack_rows, toggle_rect, toggle_row,
};
use super::data::{
    DeviceRowView, LumiView, MicView, Values, calibration_label, colour_from_index, colour_index,
    colour_labels, hint_lead_label, meter_level, mic_input_options, mic_input_value,
    octave_from_index, octave_index, octave_labels, signed_db,
};
use super::plugins;
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::computer_keyboard::key_labels;
use crate::gfx::{draw_rounded_rectangle, draw_styled, ellipsize, text_width, wrap_lines};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, with_alpha,
};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, KBD_H, NoticeLead, NoticeProps, chip, chip_width, empty_state,
    empty_state_height, kbd, kbd_width, level_meter, notice, notice_height, paint_card, pill,
    pill_width,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_pick, segmented_fit_width};
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_control, setting_row_extra, setting_row_height,
    settings_card, settings_card_content, settings_card_content_w, settings_card_height,
};
use crate::ui::kit::toggle::toggle;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

// ---------------------------------------------------------------- keyboards

const ROW_PAD_Y: f32 = space::S16;
const TILE: f32 = 48.0;
const TILE_GAP: f32 = space::S24;
const GROUP_GAP: f32 = 28.0;
const LABEL_GAP: f32 = space::S12;
const TITLE_GAP: f32 = 10.0;
const LINE_GAP: f32 = 2.0;
const CAP_GAP: f32 = 6.0;
const OPTIONS_PAD: f32 = space::S12;
const OPTIONS_ICON: f32 = 20.0;
const EMPTY_PAD: f32 = space::S24;
const EMPTY_BODY: &str =
    "Plug in a keyboard with USB or pair it with Bluetooth. It appears here by itself.";
/// What to do to get a keyboard listed, or why none can be.
fn empty_body() -> &'static str {
    crate::midi_input::access_hint().unwrap_or(EMPTY_BODY)
}

const EMPTY_NOTE: &str = "No piano? Use the microphone or the computer keyboard below.";
const EMPTY_NOTE_W: f32 = 420.0;

fn sub_h(row: &DeviceRowView) -> f32 {
    if row.caps.is_empty() {
        TextStyle::Small.spec().line_height
    } else {
        CHIP_H
    }
}

/// The status chip and its label.
fn status_of(row: &DeviceRowView) -> (&'static str, ChipTone, bool) {
    if row.connected {
        ("Connected", ChipTone::Success, true)
    } else {
        ("Not connected", ChipTone::Neutral, false)
    }
}

/// Whether the name and its chip do not fit side by side in a row `w` wide: the chip goes under the name.
fn chip_below(row: &DeviceRowView, w: f32) -> bool {
    let (status, _, dot) = status_of(row);
    text_width(&row.name, TextStyle::BodyStrong) + TITLE_GAP + chip_width(status, dot)
        > key_text_w(row, w)
}

fn name_line_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

fn head_h(row: &DeviceRowView, w: f32) -> f32 {
    if chip_below(row, w) {
        name_line_h() + LINE_GAP + CHIP_H
    } else {
        CHIP_H
    }
}

fn text_block_h(row: &DeviceRowView, w: f32) -> f32 {
    head_h(row, w) + LINE_GAP + sub_h(row)
}

fn key_row_h(row: &DeviceRowView, w: f32) -> f32 {
    2.0 * ROW_PAD_Y + text_block_h(row, w).max(TILE)
}

/// The width the right-hand controls of a keyboard row take.
fn key_controls_w(row: &DeviceRowView) -> f32 {
    let mut w = TOGGLE_W + LABEL_GAP + text_width("Use", TextStyle::Small);
    if row.game_sound.is_some() {
        w += GROUP_GAP + TOGGLE_W + LABEL_GAP + text_width("Game sound", TextStyle::Small);
    }
    if row.lumi && row.enabled {
        w += GROUP_GAP + options_w();
    }
    w
}

/// The width of the name column of a keyboard row `w` wide.
fn key_text_w(row: &DeviceRowView, w: f32) -> f32 {
    (w - key_controls_w(row) - 2.0 * TILE_GAP - TILE).max(0.0)
}

fn options_w() -> f32 {
    2.0 * OPTIONS_PAD + text_width("Options", TextStyle::BodyStrong) + space::S8 + OPTIONS_ICON
}

/// Where the parts of one keyboard row are.
pub(super) struct KeyRow {
    pub rect: Rect,
    pub tile: Rect,
    pub text_x: f32,
    pub text_w: f32,
    pub title_y: f32,
    pub sub_y: f32,
    /// The status chip goes under the name.
    pub chip_below: bool,
    pub options: Option<Rect>,
    /// The "Game sound" label's x and its switch.
    pub game: Option<(f32, Rect)>,
    pub use_label_x: f32,
    pub use_toggle: Rect,
}

pub(super) fn key_row_layout(row: &DeviceRowView, rect: Rect) -> KeyRow {
    let head_h = head_h(row, rect.w);
    let cy = rect.y + rect.h / 2.0;
    let switch_at = |right: f32| {
        Rect::new(
            right - TOGGLE_W,
            cy - size::HIT_MIN / 2.0,
            TOGGLE_W,
            size::HIT_MIN,
        )
    };
    let use_toggle = switch_at(rect.right());
    let use_label_x = use_toggle.x - LABEL_GAP - text_width("Use", TextStyle::Small);
    let mut left = use_label_x;
    let game = row.game_sound.map(|_| {
        let t = switch_at(left - GROUP_GAP);
        let label_x = t.x - LABEL_GAP - text_width("Game sound", TextStyle::Small);
        left = label_x;
        (label_x, t)
    });
    let options = (row.lumi && row.enabled).then(|| {
        let w = options_w();
        let r = Rect::new(
            left - GROUP_GAP - w,
            cy - size::HIT_MIN / 2.0,
            w,
            size::HIT_MIN,
        );
        left = r.x;
        r
    });
    let text_x = rect.x + TILE + TILE_GAP;
    let title_y = rect.y + (rect.h - text_block_h(row, rect.w)) / 2.0;
    KeyRow {
        rect,
        tile: Rect::new(rect.x, cy - TILE / 2.0, TILE, TILE),
        text_x,
        text_w: (left - TILE_GAP - text_x).max(0.0),
        title_y,
        sub_y: title_y + head_h + LINE_GAP,
        chip_below: chip_below(row, rect.w),
        options,
        game,
        use_label_x,
        use_toggle,
    }
}

fn note_lines(w: f32) -> Vec<String> {
    wrap_lines(EMPTY_NOTE, TextStyle::Small, EMPTY_NOTE_W.min(w), None)
}

fn empty_h(w: f32) -> f32 {
    empty_state_height(w, empty_body(), false)
        + space::S16
        + note_lines(w).len() as f32 * TextStyle::Small.spec().line_height
}

fn keyboards_content_h(values: &Values, w: f32) -> f32 {
    if values.devices.is_empty() {
        2.0 * EMPTY_PAD + empty_h(w)
    } else {
        values.devices.iter().map(|d| key_row_h(d, w)).sum()
    }
}

// ---------------------------------------------------------------- light plug-ins

fn open_lights() -> ButtonProps<'static> {
    ButtonProps {
        label: "Open",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Small,
        ..Default::default()
    }
}

fn lights_row() -> SettingRow<'static> {
    SettingRow {
        title: "Light plug-ins",
        help: Some("Choose how each light-up keyboard is lit."),
        leading: Some(Icon::Lightbulb),
        control_w: button_width(&open_lights()),
        first: true,
        ..Default::default()
    }
}

// ---------------------------------------------------------------- computer keyboard

const KEYS_HELP: &str = "Play with the letter keys when no piano is near.";
const KEYS_GAP_LINES: f32 = space::S8;
const CAPTION_GAP: f32 = 14.0;
const LAYOUT_TAIL: &str = "Only the letters change; the keys that play stay in place.";
/// Room under the layout row's help for its choice: the control, then the row's bottom padding.
const LAYOUT_CONTROL_H: f32 = size::HIT_MIN + space::S16;

/// One piece of the key legend.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Piece {
    Key(&'static str),
    Caption(&'static str),
    /// Starts a new line.
    Break,
}

fn legend_pieces(layout: ComputerKeyboardLayout) -> Vec<Piece> {
    let (piano, octave) = key_labels(layout);
    let mut pieces: Vec<Piece> = piano.into_iter().map(Piece::Key).collect();
    pieces.extend([Piece::Caption("C to C"), Piece::Break]);
    pieces.extend(octave.into_iter().map(Piece::Key));
    pieces.push(Piece::Caption("octave down, octave up"));
    pieces
}

fn piece_w(piece: Piece) -> f32 {
    match piece {
        Piece::Key(k) => kbd_width(k),
        Piece::Caption(t) => text_width(t, TextStyle::Caption),
        Piece::Break => 0.0,
    }
}

/// The legend placed in lines no wider than `w`: each piece's offset from the top-left, and
/// the height of the legend.
pub(super) fn legend_flow(layout: ComputerKeyboardLayout, w: f32) -> (Vec<(Piece, f32, f32)>, f32) {
    let (mut x, mut line) = (0.0, 0usize);
    let mut placed = Vec::new();
    let mut after_key = false;
    for piece in legend_pieces(layout) {
        if piece == Piece::Break {
            x = 0.0;
            line += 1;
            after_key = false;
            continue;
        }
        let pw = piece_w(piece);
        if x > 0.0 && x + pw > w {
            x = 0.0;
            line += 1;
        }
        let lead = if matches!(piece, Piece::Caption(_)) && after_key {
            CAPTION_GAP - CAP_GAP
        } else {
            0.0
        };
        x += lead;
        placed.push((piece, x, line as f32 * (KBD_H + KEYS_GAP_LINES)));
        x += pw + CAP_GAP;
        after_key = matches!(piece, Piece::Key(_));
    }
    (
        placed,
        (line + 1) as f32 * KBD_H + line as f32 * KEYS_GAP_LINES,
    )
}

fn keys_row(legend_h: f32) -> SettingRow<'static> {
    SettingRow {
        title: "Use computer keyboard",
        help: Some(KEYS_HELP),
        control_w: TOGGLE_W,
        first: true,
        extra_h: legend_h,
        ..Default::default()
    }
}

fn layout_labels() -> [&'static str; 4] {
    ComputerKeyboardChoice::ALL.map(ComputerKeyboardChoice::label)
}

/// What the layout row says: what was detected, how to get it detected, or what the chosen
/// layout changes.
pub(super) fn layout_help(
    choice: ComputerKeyboardChoice,
    detected: Option<ComputerKeyboardLayout>,
) -> String {
    match (choice, detected) {
        (ComputerKeyboardChoice::Manual(layout), _) => {
            format!("Letters for {}. {LAYOUT_TAIL}", layout.label())
        }
        (ComputerKeyboardChoice::Match, Some(layout)) => {
            format!("Detected: {}. {LAYOUT_TAIL}", layout.label())
        }
        (ComputerKeyboardChoice::Match, None) => {
            "Press any key to detect your layout. Until then, QWERTY letters are shown.".to_string()
        }
    }
}

fn layout_row(help: &str) -> SettingRow<'_> {
    SettingRow {
        title: "Keyboard layout",
        help: Some(help),
        ..Default::default()
    }
}

/// Whether the four choices need the compact padding to fit a card `inner` wide.
fn layout_compact(inner: f32) -> bool {
    segmented_fit_width(&layout_labels(), false) > inner
}

// ---------------------------------------------------------------- microphone

const MIC_HELP: &str = "Listen to an acoustic piano. Use headphones so it only hears your piano.";
const SELECT_W: f32 = 320.0;
const LEVEL_W: f32 = 280.0;
const LEVEL_H: f32 = 22.0;
const LEVEL_GAP: f32 = 14.0;
const LEVEL_TEXT_W: f32 = 64.0;
const NOTICE_PAD: f32 = space::S8;
const CAL_GAP: f32 = space::S16;
const CAL_LABEL_MAX_W: f32 = 340.0;

fn use_mic_row() -> SettingRow<'static> {
    SettingRow {
        title: "Use the microphone",
        help: Some(MIC_HELP),
        leading: Some(Icon::Mic),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

fn input_row() -> SettingRow<'static> {
    SettingRow {
        title: "Input",
        help: Some("The microphone to listen to."),
        control_w: SELECT_W,
        ..Default::default()
    }
}

fn level_row() -> SettingRow<'static> {
    SettingRow {
        title: "Level",
        help: Some("Play a note: the bar should reach the yellow."),
        control_w: LEVEL_W + LEVEL_GAP + LEVEL_TEXT_W,
        ..Default::default()
    }
}

fn sensitivity_row() -> SettingRow<'static> {
    SettingRow {
        title: "Sensitivity",
        help: Some("Raise it if soft notes are missed, lower it if it hears noise."),
        control_w: SLIDER_W,
        ..Default::default()
    }
}

fn calibrate_button(status: &MicStatus) -> ButtonProps<'static> {
    ButtonProps {
        label: "Calibrate\u{2026}",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        enabled: *status == MicStatus::Running,
        ..Default::default()
    }
}

fn calibration_chip(mic: &MicSettingsV1) -> (String, ChipTone, bool) {
    let tone = if mic.calibrated {
        ChipTone::Success
    } else {
        ChipTone::Neutral
    };
    (calibration_label(mic), tone, mic.calibrated)
}

fn calibration_row(mic: &MicView) -> SettingRow<'static> {
    let (label, _, dot) = calibration_chip(&mic.settings);
    SettingRow {
        title: "Calibration",
        help: Some("Measures the delay of your microphone, so notes are scored on time."),
        control_w: pill_width(&label, dot, CAL_LABEL_MAX_W)
            + CAL_GAP
            + button_width(&calibrate_button(&mic.status)),
        ..Default::default()
    }
}

/// What the microphone's trouble is, if it has any: shown between the switch and the rest.
fn mic_notice_text(
    status: &MicStatus,
) -> Option<(ChipTone, NoticeLead, Option<&'static str>, String)> {
    match status {
        MicStatus::Unavailable(reason) => {
            let reason = reason.trim_end_matches('.');
            Some((
                ChipTone::Danger,
                NoticeLead::Icon(Icon::Warning),
                Some("Microphone unavailable"),
                format!(
                    "{reason}. Check the connection, then turn the microphone off and on again."
                ),
            ))
        }
        MicStatus::Starting => Some((
            ChipTone::Neutral,
            NoticeLead::Spinner,
            None,
            "Starting the microphone\u{2026}".to_string(),
        )),
        MicStatus::Off | MicStatus::Running => None,
    }
}

/// Input, level and sensitivity make sense once the microphone is off or running.
fn mic_controls_shown(status: &MicStatus) -> bool {
    matches!(status, MicStatus::Off | MicStatus::Running)
}

pub(super) struct MicLayout {
    pub use_row: Rect,
    pub notice: Option<Rect>,
    pub input: Option<Rect>,
    pub level: Option<Rect>,
    pub sensitivity: Option<Rect>,
    pub calibration: Rect,
    /// The height of the rows and notice.
    pub content_h: f32,
}

fn mic_layout(mic: &MicView, content: Rect) -> MicLayout {
    let inner = content.w;
    let notice = mic_notice_text(&mic.status);
    let notice_h = notice.as_ref().map(|(tone, lead, title, body)| {
        notice_height(
            inner,
            &NoticeProps {
                tone: *tone,
                lead: *lead,
                title: *title,
                body,
            },
        ) + 2.0 * NOTICE_PAD
    });
    let shown = mic_controls_shown(&mic.status);
    let mut heights = vec![setting_row_height(&use_mic_row(), inner)];
    heights.extend(notice_h);
    if shown {
        heights.extend(
            [input_row(), level_row(), sensitivity_row()]
                .iter()
                .map(|r| setting_row_height(r, inner)),
        );
    }
    heights.push(setting_row_height(&calibration_row(mic), inner));
    let rects = stack_rows(content, &heights);
    let mut next = rects.iter().skip(1);
    let notice_rect = notice_h
        .and_then(|_| next.next())
        .map(|r| r.inset_xy(0.0, NOTICE_PAD));
    let (input, level, sensitivity) = if shown {
        (
            next.next().copied(),
            next.next().copied(),
            next.next().copied(),
        )
    } else {
        (None, None, None)
    };
    MicLayout {
        use_row: rects[0],
        notice: notice_rect,
        input,
        level,
        sensitivity,
        calibration: *rects.last().expect("the calibration row"),
        content_h: heights.iter().sum(),
    }
}

/// The track of the sensitivity slider in its row.
#[cfg(test)]
pub(super) fn sensitivity_track(row: Rect) -> Rect {
    super::controls::slider_parts(setting_row_control(row, &sensitivity_row())).0
}

/// The calibration chip's left edge and the Calibrate button, in the control slot of the row.
pub(super) fn calibration_parts(mic: &MicView, row: Rect) -> (f32, Rect) {
    let props = calibration_row(mic);
    let slot = setting_row_control(row, &props);
    let btn_w = button_width(&calibrate_button(&mic.status));
    let h = ButtonSize::Medium.height();
    (
        slot.x,
        Rect::new(slot.right() - btn_w, slot.y + (slot.h - h) / 2.0, btn_w, h),
    )
}

// ---------------------------------------------------------------- layout

pub(super) struct ListLayout {
    pub cards: [Rect; 3],
    /// The way to the Light plug-ins page, and its row.
    pub lights_card: Rect,
    pub lights_row: Rect,
    pub keys: Vec<KeyRow>,
    /// The "No keyboards found" state, when there is no keyboard.
    pub empty: Option<Rect>,
    pub computer_row: Rect,
    pub computer_toggle: Rect,
    pub legend: Rect,
    pub layout_row: Rect,
    /// The segmented control of the keyboard layout row.
    pub layout_segments: Rect,
    pub mic: MicLayout,
}

/// The header and the rows of the LUMI options card.
pub(super) struct LumiLayout {
    pub card: Rect,
    pub back: Rect,
    pub rows: Vec<Rect>,
}

pub(super) enum Layout {
    List(Box<ListLayout>),
    Lumi(LumiLayout),
}

const BACK_GAP: f32 = space::S12;
const LUMI_PAD_TOP: f32 = space::S20;
const LUMI_HEADER_H: f32 = size::HIT_MIN;
const LUMI_HEADER_GAP: f32 = space::S8;
const LUMI_PAD_BOTTOM: f32 = space::S12;
const LUMI_PAD_X: f32 = 28.0;
const LUMI_SELECT_W: f32 = 320.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum LumiField {
    Octave,
    Colours,
    SongColours,
    SoftKeys,
    Brightness,
    HintLead,
    Strike,
    Pressure,
    Fixed,
    Velocity,
}

const SONG_COLOUR_LABELS: [&str; 3] = ["Same as screen", "By hand", "One per note"];
const SONG_COLOURS: [LumiSongColours; 3] = [
    LumiSongColours::SameAsScreen,
    LumiSongColours::ByHand,
    LumiSongColours::PerNote,
];
const SOFT_KEY_LABELS: [&str; 2] = ["Off", "Softly lit"];

fn lumi_fields(settings: &LumiSettingsV1) -> Vec<LumiField> {
    let mut fields = vec![
        LumiField::Octave,
        LumiField::Colours,
        LumiField::SongColours,
        LumiField::SoftKeys,
        LumiField::Brightness,
        LumiField::HintLead,
        LumiField::Strike,
        LumiField::Pressure,
        LumiField::Fixed,
    ];
    if settings.fixed_velocity.is_some_and(|v| v > 0) {
        fields.push(LumiField::Velocity);
    }
    fields
}

fn lumi_row(field: LumiField, first: bool) -> SettingRow<'static> {
    // The selects widen with the text, so that their longest choice is not cut.
    let select_w = LUMI_SELECT_W * text_scale();
    let (title, control_w) = match field {
        LumiField::Octave => ("Octave", select_w),
        LumiField::Colours => ("Light colours", select_w),
        LumiField::SongColours => (
            "Song colours",
            segmented_fit_width(&SONG_COLOUR_LABELS, false),
        ),
        LumiField::SoftKeys => (
            "Keys you do not play now",
            segmented_fit_width(&SOFT_KEY_LABELS, false),
        ),
        LumiField::Brightness => ("Brightness", SLIDER_W),
        LumiField::HintLead => ("Hint lead time", SLIDER_W),
        LumiField::Strike => ("Strike sensitivity", SLIDER_W),
        LumiField::Pressure => ("Pressure sensitivity", SLIDER_W),
        LumiField::Fixed => ("Fixed velocity", TOGGLE_W),
        LumiField::Velocity => ("Velocity", SLIDER_W),
    };
    SettingRow {
        title,
        control_w,
        first,
        ..Default::default()
    }
}

fn lumi_layout(lumi: &LumiView, rect: Rect) -> LumiLayout {
    let inner = (rect.w - 2.0 * LUMI_PAD_X).max(0.0);
    let heights: Vec<f32> = lumi_fields(&lumi.settings)
        .iter()
        .enumerate()
        .map(|(i, f)| setting_row_height(&lumi_row(*f, i == 0), inner))
        .collect();
    let card = Rect::new(
        rect.x,
        rect.y,
        rect.w,
        LUMI_PAD_TOP
            + LUMI_HEADER_H
            + LUMI_HEADER_GAP
            + heights.iter().sum::<f32>()
            + LUMI_PAD_BOTTOM,
    );
    let content = Rect::new(
        card.x + LUMI_PAD_X,
        card.y + LUMI_PAD_TOP + LUMI_HEADER_H + LUMI_HEADER_GAP,
        inner,
        0.0,
    );
    LumiLayout {
        card,
        back: Rect::new(
            card.x + LUMI_PAD_X - space::S8,
            card.y + LUMI_PAD_TOP,
            size::HIT_MIN,
            size::HIT_MIN,
        ),
        rows: stack_rows(content, &heights),
    }
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    if let Some(lumi) = &values.lumi {
        return Layout::Lumi(lumi_layout(lumi, rect));
    }
    let inner = settings_card_content_w(rect.w);
    let keys_row_props = keys_row(legend_flow(values.computer_layout(), legend_width(inner)).1);
    let keys_h = setting_row_height(&keys_row_props, inner);
    let help = layout_help(values.computer_choice, values.detected_layout);
    let layout_h = setting_row_height(&layout_row(&help), inner);
    let mut stack = Cards::new(rect);
    let keyboards = stack.next(settings_card_height(keyboards_content_h(values, inner)));
    let lights_h = setting_row_height(&lights_row(), inner);
    let lights_card = stack.next(settings_card_height(lights_h));
    let computer = stack.next(settings_card_height(keys_h + layout_h + LAYOUT_CONTROL_H));
    let mic_content = Rect::new(0.0, 0.0, inner, 0.0);
    let mic_h = mic_layout(&values.mic, mic_content).content_h;
    let mic_card = stack.next(settings_card_height(mic_h));

    let body = settings_card_content(keyboards);
    let (keys, empty) = if values.devices.is_empty() {
        (
            Vec::new(),
            Some(Rect::new(
                body.x,
                body.y + EMPTY_PAD,
                body.w,
                empty_state_height(body.w, empty_body(), false),
            )),
        )
    } else {
        let heights: Vec<f32> = values
            .devices
            .iter()
            .map(|d| key_row_h(d, body.w))
            .collect();
        let rows = stack_rows(body, &heights);
        (
            values
                .devices
                .iter()
                .zip(rows)
                .map(|(d, r)| key_row_layout(d, r))
                .collect(),
            None,
        )
    };
    let body = settings_card_content(computer);
    let computer_row = Rect::new(body.x, body.y, body.w, keys_h);
    let layout_rect = Rect::new(body.x, computer_row.bottom(), body.w, layout_h);
    let choice_w = segmented_fit_width(&layout_labels(), layout_compact(inner)).min(body.w);
    let legend = setting_row_extra(computer_row, &keys_row_props);
    let mic = mic_layout(&values.mic, settings_card_content(mic_card));
    Layout::List(Box::new(ListLayout {
        cards: [keyboards, computer, mic_card],
        lights_card,
        lights_row: {
            let body = settings_card_content(lights_card);
            Rect::new(body.x, body.y, body.w, lights_h)
        },
        keys,
        empty,
        computer_row,
        computer_toggle: toggle_rect(setting_row_control(computer_row, &keys_row_props)),
        legend,
        layout_row: layout_rect,
        layout_segments: Rect::new(
            body.right() - choice_w,
            layout_rect.bottom(),
            choice_w,
            size::HIT_MIN,
        ),
        mic,
    }))
}

/// The width of the legend under the help: the text column of the computer keyboard row.
fn legend_width(inner: f32) -> f32 {
    setting_row_extra(Rect::new(0.0, 0.0, inner, 0.0), &keys_row(0.0)).w
}

/// The height of the section's cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    if let Some(view) = &values.plugins {
        return plugins::height(view, w);
    }
    match layout(values, Rect::new(0.0, 0.0, w, 0.0)) {
        Layout::Lumi(l) => l.card.h,
        Layout::List(l) => l.cards[2].bottom() - l.cards[0].y,
    }
}

// ---------------------------------------------------------------- drawing

fn device_toggle(row: &DeviceRowView, name: &str, rect: Rect, on: bool) -> Option<bool> {
    let mut value = on;
    toggle(
        id("device").with(&row.id.0).with(name),
        rect,
        &mut value,
        "",
        true,
    )
    .clicked
    .then_some(value)
}

fn draw_key_row(row: &DeviceRowView, l: &KeyRow, first: bool, out: &mut Outcome) {
    let p = theme();
    if !first {
        draw_rounded_rectangle(l.rect.x, l.rect.y, l.rect.w, 1.0, 0.0, c(p.border));
    }
    let (tile_fill, tile_icon) = if row.connected {
        (c(p.accent_soft), c(p.accent_text))
    } else {
        (c(p.surface_raised), c(p.text_muted))
    };
    draw_rounded_rectangle(
        l.tile.x,
        l.tile.y,
        l.tile.w,
        l.tile.h,
        radius::CONTROL,
        tile_fill,
    );
    draw_icon(
        Icon::Keys,
        l.tile.x + l.tile.w / 2.0,
        l.tile.y + l.tile.h / 2.0,
        24.0,
        tile_icon,
    );

    let (status, tone, dot) = status_of(row);
    let strong = TextStyle::BodyStrong;
    if l.chip_below {
        draw_styled(
            &ellipsize(&row.name, strong, l.text_w),
            l.text_x,
            l.title_y,
            strong,
            c(p.text),
        );
        chip(
            (l.text_x, l.title_y + name_line_h() + LINE_GAP),
            status,
            tone,
            dot,
        );
    } else {
        let name = ellipsize(
            &row.name,
            strong,
            (l.text_w - chip_width(status, dot) - TITLE_GAP).max(0.0),
        );
        draw_styled(
            &name,
            l.text_x,
            l.title_y + (CHIP_H - strong.spec().line_height) / 2.0,
            strong,
            c(p.text),
        );
        chip(
            (l.text_x + text_width(&name, strong) + TITLE_GAP, l.title_y),
            status,
            tone,
            dot,
        );
    }

    let small = TextStyle::Small;
    let line = sub_h(row);
    draw_styled(
        &row.kind,
        l.text_x,
        l.sub_y + (line - small.spec().line_height) / 2.0,
        small,
        c(p.text_muted),
    );
    let mut x = l.text_x + text_width(&row.kind, small) + space::S8;
    for cap in &row.caps {
        x += chip((x, l.sub_y), cap, ChipTone::Neutral, false).w + CAP_GAP;
    }

    if let Some(r) = l.options {
        let res = interact(id("options").with(&row.id.0), r, true, true);
        if res.visual.hover > 0.0 {
            draw_rounded_rectangle(
                r.x,
                r.y,
                r.w,
                r.h,
                radius::CONTROL,
                with_alpha(c(p.surface_hover), res.visual.hover),
            );
        }
        draw_styled(
            "Options",
            r.x + OPTIONS_PAD,
            r.y + (r.h - strong.spec().line_height) / 2.0,
            strong,
            c(p.text),
        );
        draw_icon(
            Icon::ChevronRight,
            r.right() - OPTIONS_PAD - OPTIONS_ICON / 2.0,
            r.y + r.h / 2.0,
            OPTIONS_ICON,
            c(p.text_muted),
        );
        if res.visual.focused {
            paint_focus_ring(r, radius::CONTROL, c(p.surface));
        }
        if res.clicked {
            out.interactions
                .push(SettingsInteraction::ShowLumiOptions(Some(row.id.clone())));
        }
    }
    let label_y = |h: f32| l.rect.y + (l.rect.h - h) / 2.0;
    let label_h = small.spec().line_height;
    if let (Some((label_x, switch)), Some(game)) = (l.game, row.game_sound) {
        draw_styled(
            "Game sound",
            label_x,
            label_y(label_h),
            small,
            c(p.text_muted),
        );
        if let Some(on) = device_toggle(row, "game_sound", switch, game) {
            out.interactions
                .push(SettingsInteraction::DeviceSettingsChanged(
                    row.id.clone(),
                    DeviceSettings {
                        game_sound: on,
                        ..row.settings
                    },
                ));
        }
    }
    draw_styled(
        "Use",
        l.use_label_x,
        label_y(label_h),
        small,
        c(p.text_muted),
    );
    if let Some(on) = device_toggle(row, "use", l.use_toggle, row.enabled) {
        out.interactions
            .push(SettingsInteraction::DeviceSettingsChanged(
                row.id.clone(),
                DeviceSettings {
                    enabled: on,
                    ..row.settings
                },
            ));
    }
}

fn draw_empty(rect: Rect) {
    let p = theme();
    empty_state(
        id("no_keyboards"),
        rect,
        Icon::Keys,
        "No keyboards found",
        empty_body(),
        None,
        None,
    );
    let style = TextStyle::Small;
    let mut y = rect.bottom() + space::S16;
    for line in note_lines(rect.w) {
        draw_styled(
            &line,
            rect.x + (rect.w - text_width(&line, style)) / 2.0,
            y,
            style,
            c(p.text_muted),
        );
        y += style.spec().line_height;
    }
}

fn draw_legend(layout: ComputerKeyboardLayout, rect: Rect) {
    let p = theme();
    for (piece, dx, dy) in legend_flow(layout, rect.w).0 {
        match piece {
            Piece::Key(k) => {
                kbd((rect.x + dx, rect.y + dy), k);
            }
            Piece::Caption(t) => {
                let top = rect.y + dy + (KBD_H - TextStyle::Caption.spec().line_height) / 2.0;
                draw_styled(t, rect.x + dx, top, TextStyle::Caption, c(p.text_muted));
            }
            Piece::Break => {}
        }
    }
}

fn draw_mic(ui: &mut SettingsUi, mic: &MicView, l: &MicLayout, out: &mut Outcome) {
    let p = theme();
    let mic_id = ::devices::DeviceId(MIC_ID.into());
    if let Some(on) = toggle_row(id("mic_use"), l.use_row, &use_mic_row(), mic.device.enabled) {
        out.interactions
            .push(SettingsInteraction::DeviceSettingsChanged(
                mic_id,
                DeviceSettings {
                    enabled: on,
                    ..mic.device
                },
            ));
    }
    if let (Some(rect), Some((tone, lead, title, body))) = (l.notice, mic_notice_text(&mic.status))
    {
        notice(
            rect,
            &NoticeProps {
                tone,
                lead,
                title,
                body: &body,
            },
        );
    }
    if let Some(row) = l.input {
        let (names, selected) =
            mic_input_options(&mic.inputs, mic.settings.input_device.as_deref());
        if let Some(i) = select_row(
            &mut ui.overlays,
            id("mic_input"),
            row,
            &input_row(),
            &as_strs(&names),
            selected,
        ) {
            let next = MicSettingsV1 {
                input_device: mic_input_value(&names, i),
                ..mic.settings.clone()
            };
            out.interactions
                .push(SettingsInteraction::MicrophoneSettingsChanged(next));
        }
    }
    if let Some(row) = l.level {
        let slot = setting_row(id("mic_level"), row, &level_row());
        let meter = Rect::new(slot.x, slot.y + (slot.h - LEVEL_H) / 2.0, LEVEL_W, LEVEL_H);
        let running = mic.status == MicStatus::Running;
        level_meter(
            meter,
            if running {
                meter_level(mic.level_db)
            } else {
                0.0
            },
        );
        let text = if running {
            signed_db(mic.level_db.min(0.0))
        } else {
            "\u{2014}".to_string()
        };
        let style = TextStyle::Small;
        draw_styled(
            &text,
            slot.right() - text_width(&text, style),
            slot.y + (slot.h - style.spec().line_height) / 2.0,
            style,
            c(p.text_muted),
        );
    }
    if let Some(row) = l.sensitivity {
        let res = slider_row(
            id("mic_sensitivity"),
            row,
            &sensitivity_row(),
            mic.settings.sensitivity_db,
            -12.0..=12.0,
            1.0,
            signed_db,
        );
        if let Some(v) = res.changed {
            let next = MicSettingsV1 {
                sensitivity_db: v.round().clamp(-12.0, 12.0),
                ..mic.settings.clone()
            };
            out.interactions
                .push(SettingsInteraction::MicrophoneSensitivityChanged(next));
            ui.sensitivity_dragging = true;
        } else if ui.sensitivity_dragging && !res.held {
            ui.sensitivity_dragging = false;
            out.interactions
                .push(SettingsInteraction::MicrophoneSensitivityCommitted);
        }
    }
    let row_props = calibration_row(mic);
    setting_row(id("mic_calibration"), l.calibration, &row_props);
    let (x, btn) = calibration_parts(mic, l.calibration);
    let (label, tone, dot) = calibration_chip(&mic.settings);
    pill(
        (x, btn.y + (btn.h - CHIP_H) / 2.0),
        &label,
        tone,
        dot,
        CAL_LABEL_MAX_W,
    );
    if button(id("calibrate"), btn, &calibrate_button(&mic.status)).clicked {
        out.interactions
            .push(SettingsInteraction::CalibrateMicrophone);
    }
}

fn draw_lumi(ui: &mut SettingsUi, lumi: &LumiView, l: &LumiLayout, out: &mut Outcome) {
    let p = theme();
    paint_card(l.card, true);
    if icon_button(
        id("lumi_back"),
        l.back,
        Icon::Back,
        "Back to Devices",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        out.interactions
            .push(SettingsInteraction::ShowLumiOptions(None));
    }
    let heading = format!("{} options", lumi.name);
    let title = ellipsize(
        &heading,
        TextStyle::H3,
        (l.card.right() - LUMI_PAD_X - l.back.right() - BACK_GAP).max(0.0),
    );
    draw_styled(
        &title,
        l.back.right() + BACK_GAP,
        l.back.y + (l.back.h - TextStyle::H3.spec().line_height) / 2.0,
        TextStyle::H3,
        c(p.text),
    );

    let s = &lumi.settings;
    let mut next = s.clone();
    let mut changed = false;
    for (i, (field, row)) in lumi_fields(s).into_iter().zip(&l.rows).enumerate() {
        let props = lumi_row(field, i == 0);
        let key = id("lumi").with(field as u8);
        match field {
            LumiField::Octave => {
                let labels = octave_labels();
                if let Some(k) = select_row(
                    &mut ui.overlays,
                    key,
                    *row,
                    &props,
                    &labels,
                    octave_index(s.octave_mode),
                ) {
                    next.octave_mode = octave_from_index(k);
                    changed = true;
                }
            }
            LumiField::Colours => {
                let labels = colour_labels();
                if let Some(k) = select_row(
                    &mut ui.overlays,
                    key,
                    *row,
                    &props,
                    &labels,
                    colour_index(s.menu_colour_mode),
                ) {
                    next.menu_colour_mode = colour_from_index(k);
                    changed = true;
                }
            }
            LumiField::SongColours => {
                let mut selected = SONG_COLOURS
                    .iter()
                    .position(|v| *v == s.song_colours)
                    .unwrap_or(0);
                let control = setting_row(key, *row, &props);
                let labels = &SONG_COLOUR_LABELS;
                if segmented_fit(key, control, labels, &mut selected, false, true).clicked {
                    next.song_colours = SONG_COLOURS[selected];
                    changed = true;
                }
            }
            LumiField::SoftKeys => {
                let mut selected = usize::from(s.soft_keys);
                let control = setting_row(key, *row, &props);
                let labels = &SOFT_KEY_LABELS;
                if segmented_fit(key, control, labels, &mut selected, false, true).clicked {
                    next.soft_keys = selected == 1;
                    changed = true;
                }
            }
            LumiField::Brightness => {
                let v = f32::from(s.light_brightness.unwrap_or(LUMI_UI_BRIGHTNESS));
                if let Some(v) = slider_row(key, *row, &props, v, 0.0..=100.0, 1.0, percent).changed
                {
                    next.light_brightness = Some(v.round() as u8);
                    changed = true;
                }
            }
            LumiField::HintLead => {
                if let Some(v) = slider_row(
                    key,
                    *row,
                    &props,
                    f32::from(s.hint_lead_ms),
                    500.0..=3000.0,
                    100.0,
                    seconds,
                )
                .changed
                {
                    next.hint_lead_ms = ((v / 100.0).round() * 100.0) as u16;
                    changed = true;
                }
            }
            LumiField::Strike => {
                let v = f32::from(s.strike_sensitivity.unwrap_or(LUMI_UI_SENSITIVITY));
                if let Some(v) = slider_row(key, *row, &props, v, 0.0..=127.0, 1.0, whole).changed {
                    next.strike_sensitivity = Some(v.round() as u8);
                    changed = true;
                }
            }
            LumiField::Pressure => {
                let v = f32::from(s.pressure_sensitivity.unwrap_or(LUMI_UI_SENSITIVITY));
                if let Some(v) = slider_row(key, *row, &props, v, 0.0..=127.0, 1.0, whole).changed {
                    next.pressure_sensitivity = Some(v.round() as u8);
                    changed = true;
                }
            }
            LumiField::Fixed => {
                // `None` is untouched and `Some(0)` is off: both read as off.
                if let Some(on) =
                    toggle_row(key, *row, &props, s.fixed_velocity.is_some_and(|v| v > 0))
                {
                    next.fixed_velocity = Some(if on { LUMI_UI_FIXED_VELOCITY } else { 0 });
                    changed = true;
                }
            }
            LumiField::Velocity => {
                let v = f32::from(s.fixed_velocity.unwrap_or(LUMI_UI_FIXED_VELOCITY));
                if let Some(v) = slider_row(key, *row, &props, v, 1.0..=127.0, 1.0, whole).changed {
                    next.fixed_velocity = Some(v.round() as u8);
                    changed = true;
                }
            }
        }
    }
    if changed {
        out.interactions
            .push(SettingsInteraction::LumiSettingsChanged(
                lumi.id.clone(),
                next,
            ));
    }
}

fn percent(v: f32) -> String {
    format!("{}%", v.round() as i32)
}

fn whole(v: f32) -> String {
    format!("{}", v.round() as i32)
}

fn seconds(v: f32) -> String {
    hint_lead_label(v.round() as u16)
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    if let Some(view) = &values.plugins {
        return plugins::draw(ui, view, rect, out);
    }
    match layout(values, rect) {
        Layout::Lumi(l) => {
            if let Some(lumi) = &values.lumi {
                draw_lumi(ui, lumi, &l, out);
            }
        }
        Layout::List(l) => {
            settings_card(l.cards[0], "Keyboards");
            match l.empty {
                Some(rect) => draw_empty(rect),
                None => {
                    for (i, (row, kl)) in values.devices.iter().zip(&l.keys).enumerate() {
                        draw_key_row(row, kl, i == 0, out);
                    }
                }
            }

            settings_card(l.lights_card, "Lights");
            let row = lights_row();
            let control = setting_row(id("light_plugins"), l.lights_row, &row);
            if button(id("light_plugins_open"), control, &open_lights()).clicked {
                out.interactions
                    .push(SettingsInteraction::ShowLightPlugins(true));
            }

            settings_card(l.cards[1], "Computer keyboard");
            setting_row(
                id("computer_keyboard"),
                l.computer_row,
                &keys_row(l.legend.h),
            );
            draw_legend(values.computer_layout(), l.legend);
            let mut on = values.use_computer_keyboard;
            if toggle(
                id("computer_keyboard_switch"),
                l.computer_toggle,
                &mut on,
                "",
                true,
            )
            .clicked
            {
                out.interactions
                    .push(SettingsInteraction::UseComputerKeyboard(on));
            }
            setting_row(
                id("keyboard_layout"),
                l.layout_row,
                &layout_row(&layout_help(values.computer_choice, values.detected_layout)),
            );
            let current = ComputerKeyboardChoice::ALL
                .iter()
                .position(|c| *c == values.computer_choice);
            let compact = layout_compact(l.layout_row.w);
            if let Some(i) = segmented_fit_pick(
                id("keyboard_layout_seg"),
                l.layout_segments,
                &layout_labels(),
                current,
                compact,
                true,
            ) && current != Some(i)
            {
                out.interactions
                    .push(SettingsInteraction::ComputerKeyboardChoice(
                        ComputerKeyboardChoice::ALL[i],
                    ));
            }

            settings_card(l.cards[2], "Microphone");
            draw_mic(ui, &values.mic, &l.mic, out);
        }
    }
}
