//! The Create landing, the take states and the save dialog. The drawing is pure of `Context`:
//! it reads a [`Props`] and says what the player chose in an [`Outcome`], so tests can drive it
//! headless. The editor and the Transcribe page keep their own drawing until later tasks.

use std::path::PathBuf;

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{RecordingRowView, TakeView};
use super::record::{Input, Inputs, NO_INPUT_HINT, RecordSettings};
use super::save_form::{FormAction, SaveForm};
use crate::create::doc::{MAX_BPM, MIN_BPM};
use crate::create::take::Metre;
use crate::gfx::{
    Color, draw_circle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width, wrap_lines,
};
use crate::scene::kids::pack_tile;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, danger_text, icon_button, with_alpha,
};
use crate::ui::kit::display::{
    ChipTone, chip, chip_width, level_meter, paint_card, tone_color, tone_fill,
};
use crate::ui::kit::focus;
use crate::ui::kit::form::{FormModal, form_modal, form_modal_rect};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::images::paint_generated_cover;
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::overlay::{ConfirmSpec, MenuItem, MenuSpec, OverlayResult, Overlays};
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_rects, segmented_fit_width, stepper};
use crate::ui::kit::text_input::text_field;
use crate::ui::kit::toggle::toggle;
use crate::ui::layout::Rect;
use crate::ui::shell::content_rect;
use crate::ui::theme::{c, theme};
use kids_pack::Picture;

const TITLE: &str = "Create";
const KIDS_TITLE: &str = "For a child";
const KIDS_BODY: &str = "Make a game or a course";
/// The tile of the "For a child" card, its chevron and the padding around them.
const KIDS_TILE: f32 = 48.0;
const KIDS_CHEVRON: f32 = 20.0;
const SUBTITLE: &str = "Record a take, transcribe audio, or start from an empty roll.";
const BANNER_TITLE: &str = "Unsaved recording waiting";
const BANNER_BODY: &str = "Resume it, or discard it to start something new.";
const RECORD_OVERLINE: &str = "Record a take";
const RECORD_TITLE: &str = "Play it in, fix it later";
const LIMIT_NOTE: &str = "Takes stop after 20 minutes";
const TX_TITLE: &str = "Transcribe audio";
const TX_CHIP: &str = "Uses minutes";
const TX_BODY: &str =
    "Record piano with the microphone, or import MP3, WAV, FLAC or OGG (up to 10 minutes).";
const ROLL_TITLE: &str = "Empty roll";
const ROLL_BODY: &str = "Draw notes with the mouse.";
const ROLL_BUTTON: &str = "Start with an empty roll";
const RECORDINGS_TITLE: &str = "My recordings";
const LIBRARY_LINK: &str = "Open in Library \u{2192}";
const EMPTY_TITLE: &str = "No recordings yet";
const EMPTY_BODY: &str =
    "Your takes are saved to My recordings. They also show in the Library under Recordings.";
const FIRST_TAKE: &str = "Record your first take";
const SAVE_TITLE_REQUIRED: &str = "A title is required";
const SAVE_NOTE: &str = "Saved to My recordings as a MIDI file.";
const CLASH_TITLE: &str = "A recording with this name exists";

const WIDE_FROM: f32 = size::RAIL_BELOW_WIDTH;
const BLOCK_GAP: f32 = 28.0;
const PAGE_BOTTOM: f32 = 44.0;
const BANNER_H: f32 = 92.0;
const BANNER_PAD: f32 = space::S24;
const LEFT_FR: f32 = 1.35;
const RECORD_MIN_W: f32 = 640.0;
const RECORD_PAD: f32 = space::S32;
const LABEL_W: f32 = 150.0;
const ROW_H: f32 = size::CONTROL;
const ROW_PITCH: f32 = 56.0;
const HEAD_BLOCK: f32 = 72.0;
const RECORD_H: f32 = 64.0;
const STEPPER_W: f32 = 216.0;
const WARN_H: f32 = 44.0;
const WARN_GAP: f32 = 10.0;
const DOT_ROOM: f32 = 36.0;
const ROLL_H: f32 = 196.0;
const TX_HEAD_H: f32 = 32.0;
const TX_BUTTON_H: f32 = size::CONTROL_PRIMARY;
const REC_HEAD_H: f32 = 36.0;
const REC_HEAD_GAP: f32 = space::S12;
const REC_ROW_H: f32 = 68.0;
const REC_ROW_GAP: f32 = 10.0;
const REC_PAD_X: f32 = 14.0;
const COVER: f32 = 44.0;
const EMPTY_H: f32 = 96.0;
const EMPTY_TILE: f32 = 56.0;
const LENGTH_W: f32 = 64.0;
const TEMPO_W: f32 = 150.0;
const EDITED_W: f32 = 210.0;
const INPUT_LABELS: [&str; 2] = ["Keyboard", "Microphone"];
const INPUTS: [Input; 2] = [Input::Keyboard, Input::Microphone];
const METRE_LABELS: [&str; 4] = ["4/4", "2/4", "3/4", "6/8"];
const SAVE_W: f32 = 640.0;
const FIELD_GAP: f32 = space::S8;
const ERROR_ZONE: f32 = 40.0;

fn id(name: &str) -> WidgetId {
    WidgetId::new("create").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub record: bool,
    pub stop: bool,
    pub empty_roll: bool,
    pub transcribe: bool,
    pub buy_minutes: bool,
    pub open_settings: bool,
    pub resume: bool,
    pub discard_draft: bool,
    /// "Edit" on a row.
    pub edit: Option<PathBuf>,
    /// "Share to Community" in a row's menu.
    pub share: Option<PathBuf>,
    /// "Open in Library", from the link or a row's menu.
    pub library: bool,
    /// "For a child": make a game or a course.
    pub kids: bool,
}

impl Outcome {
    /// Keep what either frame chose.
    pub fn absorb(&mut self, other: Outcome) {
        self.record |= other.record;
        self.stop |= other.stop;
        self.empty_roll |= other.empty_roll;
        self.transcribe |= other.transcribe;
        self.buy_minutes |= other.buy_minutes;
        self.open_settings |= other.open_settings;
        self.resume |= other.resume;
        self.discard_draft |= other.discard_draft;
        self.edit = other.edit.or(self.edit.take());
        self.share = other.share.or(self.share.take());
        self.library |= other.library;
        self.kids |= other.kids;
    }
}

/// What the scene knows that the page does not.
pub struct Props<'a> {
    pub inputs: Inputs,
    /// The build has a Community server: "Share to Community" is offered.
    pub server: bool,
    /// Whole minutes left, once the server has answered.
    pub balance: Option<u32>,
    /// A draft waits for Resume or Discard; Record, Empty roll, Edit and Transcribe stay off.
    pub draft_waiting: bool,
    /// Newest first; only the first few show.
    pub recordings: &'a [RecordingRowView],
    /// A running take replaces the record card's controls.
    pub take: Option<&'a TakeView>,
}

/// The answer to the "Discard unsaved recording?" dialog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Discard {
    Confirmed,
    Kept,
}

/// What a row's overflow menu offers.
struct RowMenu {
    path: PathBuf,
    share: bool,
}

/// State the page keeps between frames: the overlays (menu, discard dialog).
#[derive(Default)]
pub struct CreateUi {
    pub overlays: Overlays,
    menu: Option<RowMenu>,
}

impl CreateUi {
    pub fn ask_discard(&mut self) {
        self.overlays.open_confirm(discard_spec());
    }
}

pub fn discard_spec() -> ConfirmSpec {
    ConfirmSpec {
        title: "Discard unsaved recording?".to_string(),
        body: "The take and your edits since the last save are lost.".to_string(),
        primary: "Discard".to_string(),
        secondary: Some("Keep editing".to_string()),
        danger: true,
        icon: Some(Icon::Trash),
    }
}

/// Draw the open overlays: a row menu's choice lands in `out`, the discard dialog's answer is
/// returned. Call after the page, on every mode.
pub fn overlays(ui: &mut CreateUi, out: &mut Outcome) -> Option<Discard> {
    match ui.overlays.draw()? {
        OverlayResult::MenuChose(i) => {
            if let Some(menu) = ui.menu.take() {
                match (menu.share, i) {
                    (true, 0) => out.share = Some(menu.path),
                    _ => out.library = true,
                }
            }
            None
        }
        OverlayResult::MenuDismissed => {
            ui.menu = None;
            None
        }
        OverlayResult::DialogPrimary => Some(Discard::Confirmed),
        OverlayResult::DialogSecondary | OverlayResult::DialogDismissed => Some(Discard::Kept),
    }
}

// ---------------------------------------------------------------- layout

/// The rows the landing lists: 3 when wide, 2 on the rail.
pub fn max_rows(wide: bool) -> usize {
    if wide { 3 } else { 2 }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    pub header: Rect,
    /// The way to games and courses for a child, at the right of the header.
    pub kids: Rect,
    pub banner: Option<Rect>,
    pub record: Rect,
    pub transcribe: Rect,
    pub empty_roll: Rect,
    pub recordings: Rect,
    /// How many rows the recordings card lists.
    pub shown: usize,
    pub wide: bool,
}

fn header_h() -> f32 {
    TextStyle::H1.spec().line_height + space::S4 + TextStyle::Small.spec().line_height
}

/// The room above the first control row: overline, title and a gap.
fn head_block() -> f32 {
    let measured = TextStyle::Overline.spec().line_height
        + space::S4
        + 2.0
        + TextStyle::H2.spec().line_height
        + space::S12;
    HEAD_BLOCK.max(measured)
}

/// The height of a side card's title line.
fn side_head_h() -> f32 {
    TX_HEAD_H.max(TextStyle::H2.spec().line_height)
}

/// Whether the "Uses minutes" chip drops under the title because they do not fit side by side.
fn chip_stacked(inner_w: f32) -> bool {
    text_width(TX_TITLE, TextStyle::H2) + space::S12 + chip_width(TX_CHIP, false) > inner_w
}

/// The Transcribe card's title block: the title, and the chip under it when it must.
fn tx_head_h(inner_w: f32) -> f32 {
    if chip_stacked(inner_w) {
        TextStyle::H2.spec().line_height + space::S8 + crate::ui::kit::display::CHIP_H
    } else {
        side_head_h()
    }
}

/// Whether "Balance" and the "Buy minutes" link fit beside the button.
fn link_beside(inner_w: f32, minutes: u32) -> bool {
    let button_w = button_width(&props(
        TX_TITLE,
        ButtonKind::Secondary,
        ButtonSize::Large,
        true,
    ));
    let link_w = button_width(&props(
        "Buy minutes",
        ButtonKind::Link,
        ButtonSize::Medium,
        true,
    ));
    button_w + space::S16 + balance_w(minutes) + space::S16 + link_w <= inner_w
}

/// What the Transcribe card needs at width `w`; the link counts as under the button when it does
/// not fit beside it.
fn tx_need(w: f32, balance: Option<u32>) -> f32 {
    let inner_w = (w - 2.0 * space::CARD_PAD).max(0.0);
    let lines = wrap_lines(TX_BODY, TextStyle::Small, inner_w, None)
        .len()
        .max(1);
    2.0 * space::CARD_PAD
        + tx_head_h(inner_w)
        + space::S12
        + lines as f32 * TextStyle::Small.spec().line_height
        + space::S12
        + TX_BUTTON_H
        + if balance.is_some_and(|m| !link_beside(inner_w, m)) {
            size::CONTROL + space::S8
        } else {
            0.0
        }
}

/// What the record card needs: its head, the four control rows and the Record button.
fn record_need() -> f32 {
    2.0 * RECORD_PAD + head_block() + 3.0 * ROW_PITCH + ROW_H + space::S16 + RECORD_H
}

/// What the Empty roll card needs.
fn roll_need() -> f32 {
    2.0 * space::CARD_PAD
        + side_head_h()
        + space::S12
        + TextStyle::Small.spec().line_height
        + space::S8
        + TX_BUTTON_H
}

fn recordings_body_h(shown: usize) -> f32 {
    if shown == 0 {
        EMPTY_H
    } else {
        shown as f32 * REC_ROW_H + (shown - 1) as f32 * REC_ROW_GAP
    }
}

pub fn landing_layout(
    content: Rect,
    draft: bool,
    recordings: usize,
    balance: Option<u32>,
) -> Landing {
    let wide = content.right() >= WIDE_FROM;
    // The banner takes the room of one row.
    let mut shown = recordings
        .min(max_rows(wide))
        .min(if draft { 2 } else { 3 });
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let header = Rect::new(x, content.y + space::PAGE_TOP, w, header_h());
    let mut y = header.bottom() + BLOCK_GAP;
    let banner = draft.then(|| {
        let r = Rect::new(x, y, w, BANNER_H);
        y = r.bottom() + space::CARD_GAP;
        r
    });
    let bottom = content.bottom() - PAGE_BOTTOM;
    let left_w = ((w - space::CARD_GAP) * LEFT_FR / (LEFT_FR + 1.0)).max(0.0);
    // The side cards are as wide as their title and chip need, when the record card can spare it.
    let side_min = 2.0 * space::CARD_PAD
        + text_width(TX_TITLE, TextStyle::H2)
        + space::S12
        + chip_width(TX_CHIP, false);
    let left_w = left_w.min((w - space::CARD_GAP - side_min).max(left_w.min(RECORD_MIN_W)));
    let right_w = (w - space::CARD_GAP - left_w).max(0.0);
    let right_x = x + left_w + space::CARD_GAP;
    // The top cards come first; at big text the recordings card lists fewer rows to give them room.
    let top_need = record_need().max(tx_need(right_w, balance) + space::CARD_GAP + roll_need());
    let rec_h =
        |shown: usize| 2.0 * space::CARD_PAD + REC_HEAD_H + REC_HEAD_GAP + recordings_body_h(shown);
    while shown > 1 && bottom - rec_h(shown) - BLOCK_GAP - y < top_need {
        shown -= 1;
    }
    let rec_h = rec_h(shown);
    let recordings_rect = Rect::new(x, (bottom - rec_h).max(y), w, rec_h);
    let top_h = (recordings_rect.y - BLOCK_GAP - y).max(0.0);
    let mut roll_h = ROLL_H.max(roll_need()).min(top_h);
    let mut tx_h = (top_h - space::CARD_GAP - roll_h).max(0.0);
    let tx_min = tx_need(right_w, balance);
    if tx_h < tx_min {
        // The Empty roll card gives room back, down to what it needs.
        roll_h = (top_h - space::CARD_GAP - tx_min).max(roll_need().min(roll_h));
        tx_h = (top_h - space::CARD_GAP - roll_h).max(0.0);
    }
    let kids_w = kids_card_w().min(w);
    let kids = Rect::new(header.right() - kids_w, header.y, kids_w, header.h);
    Landing {
        kids,
        header,
        banner,
        record: Rect::new(x, y, left_w, top_h),
        transcribe: Rect::new(right_x, y, right_w, tx_h),
        empty_roll: Rect::new(right_x, y + tx_h + space::CARD_GAP, right_w, roll_h),
        recordings: recordings_rect,
        shown,
        wide,
    }
}

/// The parts of the record card while no take runs.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RecordParts {
    pub inner: Rect,
    pub input: Rect,
    pub tempo: Rect,
    pub metre: Rect,
    pub metronome: Rect,
    pub count_in: Rect,
    pub warning: Rect,
    pub record: Rect,
    pub settings: Rect,
    pub caption: Rect,
}

fn props(label: &str, kind: ButtonKind, size: ButtonSize, enabled: bool) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size,
        enabled,
        ..ButtonProps::default()
    }
}

/// The room for the warning's text beside its icon.
fn warn_text_w(w: f32) -> f32 {
    (w - 2.0 * space::S16 - 24.0 - space::S12).max(0.0)
}

fn warn_lines(w: f32) -> Vec<String> {
    wrap_lines(NO_INPUT_HINT, TextStyle::Small, warn_text_w(w), Some(2))
}

/// The warning row's height: one line fits `WARN_H`; two lines grow it.
fn warn_h(w: f32) -> f32 {
    WARN_H.max(warn_lines(w).len() as f32 * TextStyle::Small.spec().line_height + 2.0 * WARN_GAP)
}

fn toggle_w(label: &str) -> f32 {
    52.0 + space::S12 + text_width(label, TextStyle::Small)
}

pub fn record_parts(card: Rect) -> RecordParts {
    let inner = card.inset(RECORD_PAD);
    let cx = inner.x + LABEL_W + space::S16;
    let row = |i: usize| inner.y + head_block() + i as f32 * ROW_PITCH;
    let metronome = Rect::new(cx, row(3), toggle_w("Metronome"), ROW_H);
    let record_w = button_width(&props(
        "Record",
        ButtonKind::Primary,
        ButtonSize::Large,
        true,
    )) + DOT_ROOM;
    let record = Rect::new(inner.x, inner.bottom() - RECORD_H, record_w, RECORD_H);
    let settings_w = button_width(&props(
        "Open Settings",
        ButtonKind::Secondary,
        ButtonSize::Medium,
        true,
    ));
    let caption_w = text_width(LIMIT_NOTE, TextStyle::Caption);
    RecordParts {
        inner,
        input: Rect::new(cx, row(0), segmented_fit_width(&INPUT_LABELS, false), ROW_H),
        tempo: Rect::new(cx, row(1), STEPPER_W, ROW_H),
        metre: Rect::new(cx, row(2), segmented_fit_width(&METRE_LABELS, false), ROW_H),
        metronome,
        count_in: Rect::new(
            metronome.right() + space::S32,
            row(3),
            toggle_w("Count-in"),
            ROW_H,
        ),
        warning: Rect::new(
            inner.x,
            record.y - WARN_GAP - warn_h(inner.w),
            inner.w,
            warn_h(inner.w),
        ),
        record,
        settings: Rect::new(
            record.right() + space::S12,
            record.y + (RECORD_H - size::CONTROL) / 2.0,
            settings_w,
            size::CONTROL,
        ),
        caption: Rect::new(inner.right() - caption_w, record.y, caption_w, RECORD_H),
    }
}

/// The parts of the record card while a take runs: a centred column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TakeParts {
    pub chip_y: f32,
    pub numeral_y: f32,
    pub line_y: f32,
    pub dots_y: f32,
    pub meter: Rect,
    pub meter_label_y: f32,
    pub stop: Rect,
}

const CHIP_GAP: f32 = 20.0;
const NUMERAL_GAP: f32 = 8.0;
const LINE_GAP: f32 = 16.0;
const METER_W: f32 = 300.0;
const METER_H: f32 = 20.0;
const STOP_GAP: f32 = 24.0;

pub fn take_parts(card: Rect, meter: bool) -> TakeParts {
    let inner = card.inset(RECORD_PAD);
    let numeral = TextStyle::Display.spec().line_height;
    let meter_block = METER_H
        + if meter {
            4.0 + TextStyle::Caption.spec().line_height
        } else {
            0.0
        };
    let stop_h = size::CONTROL_PRIMARY;
    let total = crate::ui::kit::display::CHIP_H
        + CHIP_GAP
        + numeral
        + NUMERAL_GAP
        + TextStyle::BodyStrong.spec().line_height
        + LINE_GAP
        + meter_block
        + STOP_GAP
        + stop_h;
    let top = inner.y + ((inner.h - total) / 2.0).max(0.0);
    let chip_y = top;
    let numeral_y = chip_y + crate::ui::kit::display::CHIP_H + CHIP_GAP;
    let line_y = numeral_y + numeral + NUMERAL_GAP;
    let dots_y = line_y + TextStyle::BodyStrong.spec().line_height + LINE_GAP;
    let stop_w =
        button_width(&props("Stop", ButtonKind::Danger, ButtonSize::Large, true)) + 2.0 * DOT_ROOM;
    let cx = inner.x + inner.w / 2.0;
    TakeParts {
        chip_y,
        numeral_y,
        line_y,
        dots_y,
        meter: Rect::new(cx - METER_W / 2.0, dots_y, METER_W, METER_H),
        meter_label_y: dots_y + METER_H + 4.0,
        stop: Rect::new(
            cx - stop_w / 2.0,
            dots_y + meter_block + STOP_GAP,
            stop_w,
            stop_h,
        ),
    }
}

/// The side cards' parts.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TxParts {
    pub inner: Rect,
    pub chip_x: f32,
    pub chip_y: f32,
    /// The room for the title: the whole line when the chip is under it.
    pub title_w: f32,
    pub body: Rect,
    pub button: Rect,
    /// Where "Balance: …" starts, and the "Buy minutes" link; both once a balance is known.
    pub balance: Option<(f32, f32)>,
    pub link: Option<Rect>,
}

fn balance_w(minutes: u32) -> f32 {
    text_width("Balance: ", TextStyle::Small)
        + text_width(&format!("{minutes} min"), TextStyle::BodyStrong)
}

pub fn tx_parts(card: Rect, balance: Option<u32>) -> TxParts {
    let inner = card.inset(space::CARD_PAD);
    let button_w = button_width(&props(
        TX_TITLE,
        ButtonKind::Secondary,
        ButtonSize::Large,
        true,
    ));
    let mut button = Rect::new(inner.x, inner.bottom() - TX_BUTTON_H, button_w, TX_BUTTON_H);
    let mut balance_at = None;
    let mut link = None;
    if let Some(minutes) = balance {
        let link_w = button_width(&props(
            "Buy minutes",
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ));
        let bx = button.right() + space::S16;
        let lx = bx + balance_w(minutes) + space::S16;
        if lx + link_w <= inner.right() {
            link = Some(Rect::new(
                lx,
                button.y + (TX_BUTTON_H - size::CONTROL) / 2.0,
                link_w,
                size::CONTROL,
            ));
        } else {
            // On the rail the link drops under the button.
            button.y -= size::CONTROL + space::S8;
            link = Some(Rect::new(
                inner.x,
                inner.bottom() - size::CONTROL,
                link_w,
                size::CONTROL,
            ));
        }
        balance_at = Some((
            bx,
            button.y + (TX_BUTTON_H - TextStyle::Small.spec().line_height) / 2.0,
        ));
    }
    let head_h = tx_head_h(inner.w);
    let stacked = chip_stacked(inner.w);
    let body_y = inner.y + head_h + space::S12;
    let chip_x = if stacked {
        inner.x
    } else {
        inner.right() - chip_width(TX_CHIP, false)
    };
    let chip_y = if stacked {
        inner.y + TextStyle::H2.spec().line_height + space::S8
    } else {
        inner.y + (head_h - crate::ui::kit::display::CHIP_H) / 2.0
    };
    TxParts {
        inner,
        chip_x,
        chip_y,
        title_w: if stacked {
            inner.w
        } else {
            (chip_x - space::S12 - inner.x).max(0.0)
        },
        body: Rect::new(
            inner.x,
            body_y,
            inner.w,
            (button.y - space::S12 - body_y).max(0.0),
        ),
        button,
        balance: balance_at,
        link,
    }
}

pub fn roll_button(card: Rect) -> Rect {
    let inner = card.inset(space::CARD_PAD);
    let w = button_width(&props(
        ROLL_BUTTON,
        ButtonKind::Secondary,
        ButtonSize::Large,
        true,
    ));
    Rect::new(inner.x, inner.bottom() - TX_BUTTON_H, w, TX_BUTTON_H)
}

/// The parts of one recordings row.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RowParts {
    pub cover: Rect,
    pub text: Rect,
    pub length: Rect,
    pub tempo: Option<Rect>,
    pub edited: Option<Rect>,
    pub edit: Rect,
    pub more: Rect,
}

/// The widths of the length, tempo and edited columns: the base widths, or the widest cell.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cols {
    pub length: f32,
    pub tempo: f32,
    pub edited: f32,
}

impl Default for Cols {
    fn default() -> Self {
        Cols {
            length: LENGTH_W,
            tempo: TEMPO_W,
            edited: EDITED_W,
        }
    }
}

pub fn cols_of(rows: &[RecordingRowView]) -> Cols {
    let widest = |cell: &dyn Fn(&RecordingRowView) -> &str| {
        rows.iter()
            .map(|r| text_width(cell(r), TextStyle::Small))
            .fold(0.0, f32::max)
            .ceil()
    };
    let base = Cols::default();
    Cols {
        length: base.length.max(widest(&|r| &r.length)),
        tempo: base
            .tempo
            .max(widest(&|r| r.tempo.as_deref().unwrap_or(""))),
        edited: base.edited.max(widest(&|r| &r.edited)),
    }
}

#[cfg(test)]
pub fn row_parts(row: Rect, wide: bool) -> RowParts {
    row_parts_with(row, wide, Cols::default())
}

pub fn row_parts_with(row: Rect, wide: bool, cols: Cols) -> RowParts {
    let mid = row.y + (row.h - COVER) / 2.0;
    let cover = Rect::new(row.x + REC_PAD_X, mid, COVER, COVER);
    let more = Rect::new(row.right() - REC_PAD_X - COVER, mid, COVER, COVER);
    let edit_w = button_width(&props(
        "Edit",
        ButtonKind::Secondary,
        ButtonSize::Small,
        true,
    ));
    let edit = Rect::new(more.x - space::S8 - edit_w, mid, edit_w, COVER);
    let mut right = edit.x - space::S16;
    let mut column = |w: f32| {
        let r = Rect::new(right - w, row.y, w, row.h);
        right = r.x - space::S16;
        r
    };
    let edited = wide.then(|| column(cols.edited));
    let tempo = wide.then(|| column(cols.tempo));
    let length = column(cols.length);
    let text_x = cover.right() + space::S16;
    RowParts {
        cover,
        text: Rect::new(text_x, row.y, (right - text_x).max(0.0), row.h),
        length,
        tempo,
        edited,
        edit,
        more,
    }
}

/// The rows of the recordings card, top to bottom.
pub fn row_rects(l: &Landing) -> Vec<Rect> {
    let inner = l.recordings.inset(space::CARD_PAD);
    let top = inner.y + REC_HEAD_H + REC_HEAD_GAP;
    (0..l.shown)
        .map(|i| {
            Rect::new(
                inner.x,
                top + i as f32 * (REC_ROW_H + REC_ROW_GAP),
                inner.w,
                REC_ROW_H,
            )
        })
        .collect()
}

/// The empty-recordings strip under the card's header.
fn empty_rect(l: &Landing) -> Rect {
    let inner = l.recordings.inset(space::CARD_PAD);
    Rect::new(
        inner.x,
        inner.y + REC_HEAD_H + REC_HEAD_GAP,
        inner.w,
        EMPTY_H,
    )
}

pub fn first_take_rect(l: &Landing) -> Rect {
    let strip = empty_rect(l);
    let w = button_width(&props(
        FIRST_TAKE,
        ButtonKind::Primary,
        ButtonSize::Large,
        true,
    )) + DOT_ROOM;
    Rect::new(
        strip.right() - w,
        strip.y + (strip.h - TX_BUTTON_H) / 2.0,
        w,
        TX_BUTTON_H,
    )
}

pub fn library_link_rect(l: &Landing) -> Rect {
    let inner = l.recordings.inset(space::CARD_PAD);
    let w = button_width(&props(
        LIBRARY_LINK,
        ButtonKind::Link,
        ButtonSize::Medium,
        true,
    ));
    Rect::new(
        inner.right() - w,
        inner.y + (REC_HEAD_H - size::CONTROL) / 2.0,
        w,
        size::CONTROL,
    )
}

// ---------------------------------------------------------------- the landing

/// Draw the landing inside `content`.
pub fn draw(ui: &mut CreateUi, settings: &mut RecordSettings, p: &Props, content: Rect) -> Outcome {
    let mut out = Outcome::default();
    let lay = landing_layout(content, p.draft_waiting, p.recordings.len(), p.balance);
    header(&lay);
    kids_card(lay.kids, &mut out);
    if let Some(r) = lay.banner {
        banner(r, &mut out);
    }
    paint_card(lay.record, true);
    match p.take {
        Some(take) => take_card(lay.record, take, &mut out),
        None => record_card(settings, p, &lay, &mut out),
    }
    transcribe_card(&lay, p, &mut out);
    roll_card(&lay, p, &mut out);
    recordings_card(ui, &lay, p, &mut out);
    out
}

/// As wide as its words need.
fn kids_card_w() -> f32 {
    let words =
        text_width(KIDS_TITLE, TextStyle::BodyStrong).max(text_width(KIDS_BODY, TextStyle::Small));
    3.0 * space::S12 + KIDS_TILE + words + space::S16 + KIDS_CHEVRON + space::S12
}

/// One more way in, beside the title: a card like the others that is one button.
fn kids_card(r: Rect, out: &mut Outcome) {
    let pal = theme();
    let res = interact(id("kids"), r, true, true);
    paint_card(r, true);
    if res.hovered {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(pal.surface_hover));
    }
    if res.visual.focused {
        paint_focus_ring(r, radius::CARD, c(pal.bg));
    }
    let cy = r.y + r.h / 2.0;
    let tile = Rect::new(r.x + space::S12, cy - KIDS_TILE / 2.0, KIDS_TILE, KIDS_TILE);
    pack_tile(tile, Picture::Star, radius::CONTROL);
    let x = tile.right() + space::S12;
    let room = (r.right() - x - space::S16 - KIDS_CHEVRON - space::S12).max(0.0);
    let (title_h, body_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let top = cy - (title_h + body_h) / 2.0;
    draw_styled_ellipsized(KIDS_TITLE, x, top, room, TextStyle::BodyStrong, c(pal.text));
    draw_styled_ellipsized(
        KIDS_BODY,
        x,
        top + title_h,
        room,
        TextStyle::Small,
        c(pal.text_muted),
    );
    draw_icon(
        Icon::ChevronRight,
        r.right() - space::S12 - KIDS_CHEVRON / 2.0,
        cy,
        KIDS_CHEVRON,
        c(pal.text_muted),
    );
    out.kids |= res.clicked;
}

fn header(lay: &Landing) {
    let (pal, mut h) = (theme(), lay.header);
    h.w = (lay.kids.x - space::S16 - h.x).max(0.0);
    draw_styled_ellipsized(TITLE, h.x, h.y, h.w, TextStyle::H1, c(pal.text));
    let sub_y = h.y + TextStyle::H1.spec().line_height + space::S4;
    draw_styled_ellipsized(
        SUBTITLE,
        h.x,
        sub_y,
        h.w,
        TextStyle::Small,
        c(pal.text_muted),
    );
}

/// The banner's Discard and Resume buttons.
pub fn banner_buttons(r: Rect) -> (Rect, Rect) {
    let cy = r.y + r.h / 2.0;
    let resume_w = button_width(&props(
        "Resume",
        ButtonKind::Primary,
        ButtonSize::Medium,
        true,
    ));
    let discard_w = button_width(&props(
        "Discard",
        ButtonKind::Ghost,
        ButtonSize::Medium,
        true,
    ));
    let resume = Rect::new(
        r.right() - BANNER_PAD - resume_w,
        cy - size::CONTROL / 2.0,
        resume_w,
        size::CONTROL,
    );
    let discard = Rect::new(
        resume.x - space::S12 - discard_w,
        resume.y,
        discard_w,
        size::CONTROL,
    );
    (discard, resume)
}

/// "Unsaved recording waiting", with Discard and Resume.
fn banner(r: Rect, out: &mut Outcome) {
    let pal = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CARD, c(pal.accent_soft));
    let cy = r.y + r.h / 2.0;
    draw_icon(
        Icon::Clock,
        r.x + BANNER_PAD + 12.0,
        cy,
        24.0,
        c(pal.accent_text),
    );
    let (discard, resume) = banner_buttons(r);
    let tx = r.x + BANNER_PAD + 24.0 + space::S16;
    let w = (discard.x - space::S16 - tx).max(0.0);
    let (title_h, body_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let top = cy - (title_h + body_h) / 2.0;
    draw_styled_ellipsized(BANNER_TITLE, tx, top, w, TextStyle::BodyStrong, c(pal.text));
    draw_styled_ellipsized(
        BANNER_BODY,
        tx,
        top + title_h,
        w,
        TextStyle::Small,
        c(pal.text_muted),
    );
    out.discard_draft |= button(
        id("banner-discard"),
        discard,
        &props("Discard", ButtonKind::Ghost, ButtonSize::Medium, true),
    )
    .clicked;
    out.resume |= button(
        id("banner-resume"),
        resume,
        &props("Resume", ButtonKind::Primary, ButtonSize::Medium, true),
    )
    .clicked;
}

fn row_label(text: &str, r: Rect) {
    let top = r.y + (r.h - TextStyle::BodyStrong.spec().line_height) / 2.0;
    draw_styled(
        text,
        r.x - space::S16 - LABEL_W,
        top,
        TextStyle::BodyStrong,
        c(theme().text),
    );
}

fn record_card(settings: &mut RecordSettings, p: &Props, lay: &Landing, out: &mut Outcome) {
    let pal = theme();
    let parts = record_parts(lay.record);
    let inner = parts.inner;
    draw_styled_ellipsized(
        RECORD_OVERLINE,
        inner.x,
        inner.y,
        inner.w,
        TextStyle::Overline,
        c(pal.text_muted),
    );
    let title_y = inner.y + TextStyle::Overline.spec().line_height + space::S4 + 2.0;
    draw_styled_ellipsized(
        RECORD_TITLE,
        inner.x,
        title_y,
        inner.w,
        TextStyle::H2,
        c(pal.text),
    );

    let none = p.inputs.blocked().is_some();
    row_label("Input", parts.input);
    let mut sel = INPUTS
        .iter()
        .position(|i| *i == settings.input)
        .unwrap_or(0);
    if segmented_fit(
        id("input"),
        parts.input,
        &INPUT_LABELS,
        &mut sel,
        false,
        true,
    )
    .clicked
        && p.inputs.usable(INPUTS[sel])
    {
        settings.input = INPUTS[sel];
    }
    for (i, seg) in segmented_fit_rects(parts.input, &INPUT_LABELS, false)
        .into_iter()
        .enumerate()
    {
        if !p.inputs.usable(INPUTS[i]) {
            let seg = seg.inset(1.0);
            draw_rounded_rectangle(
                seg.x,
                seg.y,
                seg.w,
                seg.h,
                radius::CHIP,
                with_alpha(c(pal.surface_raised), 0.6),
            );
        }
    }

    row_label("Tempo", parts.tempo);
    let mut bpm = settings.bpm.round() as i32;
    let step = if crate::gfx::shift_down() { 10 } else { 1 };
    if stepper(
        id("tempo"),
        parts.tempo,
        &mut bpm,
        MIN_BPM as i32..=MAX_BPM as i32,
        step,
        |v| format!("{v} BPM"),
        true,
    )
    .clicked
    {
        settings.bpm = bpm as f32;
    }

    row_label("Metre", parts.metre);
    let mut sel = Metre::ALL
        .iter()
        .position(|m| *m == settings.metre)
        .unwrap_or(0);
    if segmented_fit(
        id("metre"),
        parts.metre,
        &METRE_LABELS,
        &mut sel,
        false,
        true,
    )
    .clicked
    {
        settings.metre = Metre::ALL[sel];
    }

    row_label("Click", parts.metronome);
    toggle(
        id("metronome"),
        parts.metronome,
        &mut settings.metronome,
        "Metronome",
        true,
    );
    toggle(
        id("count-in"),
        parts.count_in,
        &mut settings.count_in,
        "Count-in",
        true,
    );

    if none {
        warning_row(parts.warning, NO_INPUT_HINT);
        out.open_settings |= button(
            id("open-settings"),
            parts.settings,
            &props(
                "Open Settings",
                ButtonKind::Secondary,
                ButtonSize::Medium,
                true,
            ),
        )
        .clicked;
    }
    let enabled = !none && !p.draft_waiting;
    out.record |= record_button(id("record"), parts.record, "Record", enabled);
    if !none {
        let cap = ellipsize(
            LIMIT_NOTE,
            TextStyle::Caption,
            (inner.right() - parts.record.right() - space::S16).max(0.0),
        );
        let top = parts.caption.y + (parts.caption.h - TextStyle::Caption.spec().line_height) / 2.0;
        draw_styled(
            &cap,
            inner.right() - text_width(&cap, TextStyle::Caption),
            top,
            TextStyle::Caption,
            c(pal.text_muted),
        );
    }
}

/// A warning tone row with an icon and its text, on two lines when one does not fit.
fn warning_row(r: Rect, text: &str) {
    let pal = theme();
    draw_rounded_rectangle(
        r.x,
        r.y,
        r.w,
        r.h,
        radius::CONTROL,
        tone_fill(ChipTone::Warning),
    );
    let cy = r.y + r.h / 2.0;
    draw_icon(
        Icon::Warning,
        r.x + space::S16 + 12.0,
        cy,
        24.0,
        tone_color(ChipTone::Warning),
    );
    let tx = r.x + space::S16 + 24.0 + space::S12;
    let line = TextStyle::Small.spec().line_height;
    let lines = wrap_lines(
        text,
        TextStyle::Small,
        (r.right() - space::S16 - tx).max(0.0),
        Some(2),
    );
    let top = cy - lines.len() as f32 * line / 2.0;
    for (i, l) in lines.iter().enumerate() {
        draw_styled(l, tx, top + i as f32 * line, TextStyle::Small, c(pal.text));
    }
}

/// The primary button with the red dot before its label.
fn record_button(wid: WidgetId, r: Rect, label: &str, enabled: bool) -> bool {
    let res = button(
        wid,
        r,
        &props(label, ButtonKind::Primary, ButtonSize::Large, enabled),
    );
    let x = r.x + (r.w - text_width(label, TextStyle::BodyStrong)) / 2.0 - 18.0;
    let dot = c(theme().danger);
    draw_circle(
        x,
        r.y + r.h / 2.0,
        7.0,
        if enabled { dot } else { with_alpha(dot, 0.4) },
    );
    res.clicked
}

fn centred(text: &str, style: TextStyle, cx: f32, top: f32, color: Color) {
    draw_styled(text, cx - text_width(text, style) / 2.0, top, style, color);
}

/// The count-in and the running take, in place of the controls.
fn take_card(card: Rect, take: &TakeView, out: &mut Outcome) {
    let pal = theme();
    let meter = matches!(take, TakeView::Recording { mic: Some(_), .. });
    let t = take_parts(card, meter);
    let cx = card.x + card.w / 2.0;
    let (chip_label, tone) = match take {
        TakeView::CountIn { chip, .. } => (chip.as_str(), ChipTone::Accent),
        TakeView::Recording { chip, .. } => (chip.as_str(), ChipTone::Danger),
    };
    let w = chip_width(chip_label, matches!(take, TakeView::Recording { .. }));
    chip(
        (cx - w / 2.0, t.chip_y),
        chip_label,
        tone,
        matches!(take, TakeView::Recording { .. }),
    );
    let numeral = |text: &str| centred(text, TextStyle::Display, cx, t.numeral_y, c(pal.text));
    let danger = match take {
        TakeView::CountIn { beat, of, .. } => {
            numeral(&beat.to_string());
            centred(
                &format!("Count-in {beat}"),
                TextStyle::BodyStrong,
                cx,
                t.line_y,
                c(pal.text),
            );
            // The dots fill as the clicks pass: 4 of 4 first, 1 of 4 last.
            let filled = (of + 1).saturating_sub(*beat);
            let step = 36.0;
            let x0 = cx - (*of as f32 - 1.0) * step / 2.0;
            for i in 0..*of {
                let color = if i < filled {
                    c(pal.accent)
                } else {
                    c(pal.track)
                };
                draw_circle(x0 + i as f32 * step, t.dots_y + METER_H / 2.0, 9.0, color);
            }
            false
        }
        TakeView::Recording {
            bar,
            beat,
            clock,
            mic,
            ..
        } => {
            numeral(&format!("{bar} : {beat}"));
            centred(
                &format!("bar : beat \u{b7} {clock}"),
                TextStyle::Small,
                cx,
                t.line_y,
                c(pal.text_muted),
            );
            if let Some(level) = mic {
                level_meter(t.meter, *level);
                centred(
                    "Input level",
                    TextStyle::Caption,
                    cx,
                    t.meter_label_y,
                    c(pal.text_muted),
                );
            }
            true
        }
    };
    let (kind, fg) = if danger {
        (ButtonKind::Danger, danger_text())
    } else {
        (ButtonKind::Secondary, pal.text)
    };
    let res = button(
        id("stop"),
        t.stop,
        &props("Stop", kind, ButtonSize::Large, true),
    );
    let x = t.stop.x + (t.stop.w - text_width("Stop", TextStyle::BodyStrong)) / 2.0 - 22.0;
    draw_rounded_rectangle_lines(
        x - 7.0,
        t.stop.y + t.stop.h / 2.0 - 7.0,
        14.0,
        14.0,
        3.0,
        2.0,
        c(fg),
    );
    out.stop |= res.clicked;
}

fn transcribe_card(lay: &Landing, p: &Props, out: &mut Outcome) {
    let pal = theme();
    paint_card(lay.transcribe, true);
    let t = tx_parts(lay.transcribe, p.balance);
    draw_styled_ellipsized(
        TX_TITLE,
        t.inner.x,
        t.inner.y,
        t.title_w,
        TextStyle::H2,
        c(pal.text),
    );
    chip((t.chip_x, t.chip_y), TX_CHIP, ChipTone::Info, false);
    let line = TextStyle::Small.spec().line_height;
    let fit = ((t.body.h + 0.5) / line).floor() as usize;
    for (i, text) in wrap_lines(TX_BODY, TextStyle::Small, t.body.w, Some(fit.max(1)))
        .iter()
        .enumerate()
        .take(fit)
    {
        draw_styled(
            text,
            t.body.x,
            t.body.y + i as f32 * line,
            TextStyle::Small,
            c(pal.text_muted),
        );
    }
    // A running take locks the page: nothing here may leave it or change the mode.
    let enabled = !p.draft_waiting && p.take.is_none();
    out.transcribe |= button(
        id("transcribe"),
        t.button,
        &props(TX_TITLE, ButtonKind::Secondary, ButtonSize::Large, enabled),
    )
    .clicked;
    if let (Some(minutes), Some((x, y))) = (p.balance, t.balance) {
        let w = draw_styled("Balance: ", x, y, TextStyle::Small, c(pal.text_muted));
        let strong = TextStyle::BodyStrong.spec().line_height;
        draw_styled(
            &format!("{minutes} min"),
            x + w,
            y + (line - strong) / 2.0,
            TextStyle::BodyStrong,
            c(pal.text),
        );
    }
    if let Some(link) = t.link {
        out.buy_minutes |= button(
            id("buy-minutes"),
            link,
            &props("Buy minutes", ButtonKind::Link, ButtonSize::Medium, enabled),
        )
        .clicked;
    }
}

fn roll_card(lay: &Landing, p: &Props, out: &mut Outcome) {
    let pal = theme();
    paint_card(lay.empty_roll, true);
    let inner = lay.empty_roll.inset(space::CARD_PAD);
    draw_styled_ellipsized(
        ROLL_TITLE,
        inner.x,
        inner.y,
        inner.w,
        TextStyle::H2,
        c(pal.text),
    );
    draw_styled_ellipsized(
        ROLL_BODY,
        inner.x,
        inner.y + side_head_h() + space::S12,
        inner.w,
        TextStyle::Small,
        c(pal.text_muted),
    );
    let r = roll_button(lay.empty_roll);
    out.empty_roll |= button(
        id("empty-roll"),
        r,
        &props(
            ROLL_BUTTON,
            ButtonKind::Secondary,
            ButtonSize::Large,
            !p.draft_waiting && p.take.is_none(),
        ),
    )
    .clicked;
}

fn count_label(n: usize) -> String {
    format!("{n} {}", if n == 1 { "recording" } else { "recordings" })
}

fn recordings_card(ui: &mut CreateUi, lay: &Landing, p: &Props, out: &mut Outcome) {
    let pal = theme();
    paint_card(lay.recordings, true);
    let inner = lay.recordings.inset(space::CARD_PAD);
    let title_w = text_width(RECORDINGS_TITLE, TextStyle::H2);
    draw_styled(
        RECORDINGS_TITLE,
        inner.x,
        inner.y + (REC_HEAD_H - TextStyle::H2.spec().line_height) / 2.0,
        TextStyle::H2,
        c(pal.text),
    );
    if p.recordings.is_empty() {
        empty_recordings(lay, p, out);
        return;
    }
    let link = library_link_rect(lay);
    let count_x = inner.x + title_w + space::S12;
    let room = (link.x - space::S16 - count_x).max(0.0);
    let line = TextStyle::Small.spec().line_height;
    draw_styled_ellipsized(
        &count_label(p.recordings.len()),
        count_x,
        inner.y + (REC_HEAD_H - line) / 2.0 + 2.0,
        room,
        TextStyle::Small,
        c(pal.text_muted),
    );
    out.library |= button(
        id("library"),
        link,
        &props(
            LIBRARY_LINK,
            ButtonKind::Link,
            ButtonSize::Medium,
            p.take.is_none(),
        ),
    )
    .clicked;
    let cols = cols_of(&p.recordings[..lay.shown]);
    for (i, rect) in row_rects(lay).into_iter().enumerate() {
        recording_row(
            ui,
            &p.recordings[i],
            i,
            (rect, row_parts_with(rect, lay.wide, cols)),
            p,
            out,
        );
    }
}

fn empty_recordings(lay: &Landing, p: &Props, out: &mut Outcome) {
    let pal = theme();
    let strip = empty_rect(lay);
    let tile = Rect::new(
        strip.x,
        strip.y + (strip.h - EMPTY_TILE) / 2.0,
        EMPTY_TILE,
        EMPTY_TILE,
    );
    draw_rounded_rectangle(
        tile.x,
        tile.y,
        tile.w,
        tile.h,
        radius::CARD,
        c(pal.accent_soft),
    );
    draw_icon(
        Icon::List,
        tile.x + tile.w / 2.0,
        tile.y + tile.h / 2.0,
        28.0,
        c(pal.accent_text),
    );
    let button_r = first_take_rect(lay);
    let tx = tile.right() + space::S20;
    let w = (button_r.x - space::S20 - tx).max(0.0);
    let (title_h, body_h) = (
        TextStyle::H3.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let body = wrap_lines(EMPTY_BODY, TextStyle::Small, w, Some(2));
    let block = title_h + body.len() as f32 * body_h;
    let top = strip.y + (strip.h - block) / 2.0;
    draw_styled_ellipsized(EMPTY_TITLE, tx, top, w, TextStyle::H3, c(pal.text));
    for (i, line) in body.iter().enumerate() {
        draw_styled(
            line,
            tx,
            top + title_h + i as f32 * body_h,
            TextStyle::Small,
            c(pal.text_muted),
        );
    }
    out.record |= record_button(
        id("first-take"),
        button_r,
        FIRST_TAKE,
        !p.draft_waiting && p.inputs.blocked().is_none(),
    );
}

fn recording_row(
    ui: &mut CreateUi,
    row: &RecordingRowView,
    index: usize,
    (rect, parts): (Rect, RowParts),
    p: &Props,
    out: &mut Outcome,
) {
    let pal = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(pal.surface_raised),
    );
    paint_generated_cover(parts.cover, radius::CONTROL, &row.path.to_string_lossy());
    let t = parts.text;
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = rect.y + (rect.h - title_h - sub_h) / 2.0;
    draw_styled_ellipsized(
        &row.title,
        t.x,
        top,
        t.w,
        TextStyle::BodyStrong,
        c(pal.text),
    );
    let sub = if row.muted_subtitle {
        with_alpha(c(pal.text_muted), 0.8)
    } else {
        c(pal.text_muted)
    };
    draw_styled_ellipsized(
        &row.subtitle,
        t.x,
        top + title_h,
        t.w,
        TextStyle::Caption,
        sub,
    );

    let small = TextStyle::Small.spec().line_height;
    let cell = |r: Rect, text: &str, color: Color| {
        draw_styled_ellipsized(
            text,
            r.x,
            r.y + (r.h - small) / 2.0,
            r.w,
            TextStyle::Small,
            color,
        );
    };
    cell(parts.length, &row.length, c(pal.text_muted));
    if let (Some(r), Some(tempo)) = (parts.tempo, &row.tempo) {
        cell(r, tempo, c(pal.text));
    }
    if let Some(r) = parts.edited {
        cell(r, &row.edited, c(pal.text_muted));
    }
    let edit_id = id("edit").with(index);
    if button(
        edit_id,
        parts.edit,
        &props(
            "Edit",
            ButtonKind::Secondary,
            ButtonSize::Small,
            !p.draft_waiting && p.take.is_none(),
        ),
    )
    .clicked
    {
        out.edit = Some(row.path.clone());
    }
    if icon_button(
        id("more").with(index),
        parts.more,
        Icon::More,
        "More actions",
        ButtonKind::Ghost,
        p.take.is_none(),
    )
    .clicked
    {
        let mut items = Vec::new();
        if p.server {
            items.push(MenuItem::new("Share to Community"));
        }
        items.push(MenuItem::new("Open in Library"));
        ui.menu = Some(RowMenu {
            path: row.path.clone(),
            share: p.server,
        });
        ui.overlays.open_menu(MenuSpec {
            anchor: parts.more,
            items,
        });
    }
}

// ---------------------------------------------------------------- the save dialog

/// Where the Save dialog's parts go, relative to the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SaveRects {
    pub title_label: Rect,
    pub title: Rect,
    pub artist_label: Rect,
    pub artist: Rect,
    pub note: Rect,
    pub warning: Rect,
    /// The left button (Cancel, or "Save as new") and the right one (Save, or Replace).
    pub secondary: Rect,
    pub primary: Rect,
    pub height: f32,
}

fn label_h() -> f32 {
    TextStyle::BodyStrong.spec().line_height
}

/// `clash`: the name-taken view (no artist field; a warning with `warn_lines` lines of detail).
pub fn save_rects(body: Rect, clash: bool, warn_lines: usize) -> SaveRects {
    let (small, field_top) = (TextStyle::Small.spec().line_height, label_h() + FIELD_GAP);
    let title_label = Rect::new(body.x, body.y, body.w, label_h());
    let title = Rect::new(body.x, body.y + field_top, body.w, size::CONTROL);
    let empty = Rect::new(body.x, body.y, 0.0, 0.0);
    let (secondary_label, primary_label) = if clash {
        ("Save as new", "Replace")
    } else {
        ("Cancel", "Save")
    };
    let pw = button_width(&props(
        primary_label,
        ButtonKind::Primary,
        ButtonSize::Medium,
        true,
    ));
    let sw = button_width(&props(
        secondary_label,
        ButtonKind::Secondary,
        ButtonSize::Medium,
        true,
    ));
    let buttons = |y: f32| {
        let primary = Rect::new(body.right() - pw, y, pw, size::CONTROL);
        (
            Rect::new(primary.x - space::S12 - sw, y, sw, size::CONTROL),
            primary,
        )
    };
    if clash {
        let warn_h = 2.0 * 14.0 + label_h() + warn_lines as f32 * small;
        let warning = Rect::new(body.x, title.bottom() + space::S16, body.w, warn_h);
        let (secondary, primary) = buttons(warning.bottom() + space::S24);
        return SaveRects {
            title_label,
            title,
            artist_label: empty,
            artist: empty,
            note: empty,
            warning,
            secondary,
            primary,
            height: primary.bottom() - body.y,
        };
    }
    let artist_label = Rect::new(body.x, title.bottom() + ERROR_ZONE, body.w, label_h());
    let artist = Rect::new(body.x, artist_label.y + field_top, body.w, size::CONTROL);
    let note = Rect::new(body.x, artist.bottom() + space::S16, body.w, small);
    let (secondary, primary) = buttons(note.bottom() + space::S24);
    SaveRects {
        title_label,
        title,
        artist_label,
        artist,
        note,
        warning: empty,
        secondary,
        primary,
        height: primary.bottom() - body.y,
    }
}

fn save_spec() -> FormModal {
    FormModal {
        title: "Save recording".to_string(),
        width: SAVE_W,
        dismissable: true,
    }
}

fn save_body_w() -> f32 {
    (form_modal_rect(content_rect(), &save_spec(), 0.0).w - 2.0 * space::S32).max(0.0)
}

fn clash_detail(title: &str) -> String {
    format!(
        "\u{201c}{}\u{201d} is already in My recordings.",
        title.trim()
    )
}

fn field_label(r: Rect, text: &str) {
    draw_styled_ellipsized(text, r.x, r.y, r.w, TextStyle::BodyStrong, c(theme().text));
}

/// The title field's error: Save stays off while the title is empty.
pub fn title_error(form: &SaveForm) -> Option<&'static str> {
    (form.name_taken.is_none() && !form.title_ok()).then_some(SAVE_TITLE_REQUIRED)
}

/// The Save dialog, drawn in a form modal. Escape and a click outside cancel it.
pub fn save_dialog(form: &mut SaveForm) -> FormAction {
    form.forget_stale_clash();
    let w = save_body_w();
    let clash = form.name_taken.clone();
    let detail = clash_detail(&form.title.text);
    let detail_lines = wrap_lines(
        &detail,
        TextStyle::Small,
        (w - 2.0 * space::S16 - 24.0 - space::S12).max(0.0),
        Some(2),
    );
    let height = save_rects(
        Rect::new(0.0, 0.0, w, 0.0),
        clash.is_some(),
        detail_lines.len(),
    )
    .height;
    let wid = WidgetId::new("create-save");
    let mut action = FormAction::None;
    let res = form_modal(wid, &save_spec(), height, |body| {
        let pal = theme();
        let r = save_rects(body, clash.is_some(), detail_lines.len());
        if std::mem::take(&mut form.focus_pending) {
            focus::focus(wid.with("title"));
        }
        field_label(r.title_label, "Title");
        let error = title_error(form);
        let entered = text_field(wid.with("title"), r.title, &mut form.title, error, true).clicked;
        if let Some(path) = clash {
            let wr = r.warning;
            draw_rounded_rectangle(
                wr.x,
                wr.y,
                wr.w,
                wr.h,
                radius::CONTROL,
                tone_fill(ChipTone::Warning),
            );
            draw_icon(
                Icon::Warning,
                wr.x + space::S16 + 12.0,
                wr.y + 14.0 + label_h() / 2.0,
                24.0,
                tone_color(ChipTone::Warning),
            );
            let tx = wr.x + space::S16 + 24.0 + space::S12;
            draw_styled_ellipsized(
                CLASH_TITLE,
                tx,
                wr.y + 14.0,
                (wr.right() - space::S16 - tx).max(0.0),
                TextStyle::BodyStrong,
                c(pal.text),
            );
            let line = TextStyle::Small.spec().line_height;
            for (i, text) in detail_lines.iter().enumerate() {
                draw_styled(
                    text,
                    tx,
                    wr.y + 14.0 + label_h() + i as f32 * line,
                    TextStyle::Small,
                    c(pal.text_muted),
                );
            }
            if button(
                wid.with("as-new"),
                r.secondary,
                &props(
                    "Save as new",
                    ButtonKind::Secondary,
                    ButtonSize::Medium,
                    true,
                ),
            )
            .clicked
            {
                action = FormAction::SaveAsNew;
            }
            if button(
                wid.with("replace"),
                r.primary,
                &props("Replace", ButtonKind::Danger, ButtonSize::Medium, true),
            )
            .clicked
            {
                action = FormAction::Replace(path);
            }
            return;
        }
        field_label(r.artist_label, "Artist (optional)");
        let artist_entered =
            text_field(wid.with("artist"), r.artist, &mut form.artist, None, true).clicked;
        match &form.error {
            Some(e) => {
                draw_styled_ellipsized(
                    e,
                    r.note.x,
                    r.note.y,
                    r.note.w,
                    TextStyle::Small,
                    c(pal.danger),
                );
            }
            None => {
                draw_styled_ellipsized(
                    SAVE_NOTE,
                    r.note.x,
                    r.note.y,
                    r.note.w,
                    TextStyle::Small,
                    c(pal.text_muted),
                );
            }
        }
        let ok = form.title_ok();
        if entered {
            focus::focus(wid.with("artist"));
        }
        if button(
            wid.with("cancel"),
            r.secondary,
            &props("Cancel", ButtonKind::Secondary, ButtonSize::Medium, true),
        )
        .clicked
        {
            action = FormAction::Cancel;
        } else if (button(
            wid.with("save"),
            r.primary,
            &props("Save", ButtonKind::Primary, ButtonSize::Medium, ok),
        )
        .clicked
            || artist_entered)
            && ok
        {
            action = FormAction::Save;
        }
    });
    if action == FormAction::None && res.dismissed {
        action = FormAction::Cancel;
    }
    action
}

#[cfg(test)]
pub(crate) mod tests {
    use neothesia_core::design::studio::ThemeKind;

    use super::*;
    use crate::gfx::KeyCode;
    use crate::ui::kit::form::form_modal_body;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::overlay::{
        DialogButton, MENU_MIN_W, dialog_buttons, dialog_rect, menu_item_rects, menu_rect,
    };
    use crate::ui::kit::testing::{frame, keys, press as press_at, release};

    fn row(title: &str, artist: Option<&str>) -> RecordingRowView {
        recording_row(title, artist, "1:48", "92 BPM \u{b7} 3/4", "Edited today")
    }

    fn recording_row(
        title: &str,
        artist: Option<&str>,
        length: &str,
        tempo: &str,
        edited: &str,
    ) -> RecordingRowView {
        RecordingRowView {
            path: PathBuf::from(format!("{title}.mid")),
            title: title.to_string(),
            subtitle: artist.unwrap_or("No artist").to_string(),
            muted_subtitle: artist.is_none(),
            length: length.to_string(),
            tempo: Some(tempo.to_string()),
            edited: edited.to_string(),
        }
    }

    /// The board's My recordings, newest first.
    pub(crate) fn rows(n: usize) -> Vec<RecordingRowView> {
        vec![
            recording_row(
                "Morning sketch",
                None,
                "1:48",
                "92 BPM \u{b7} 3/4",
                "Edited today",
            ),
            recording_row(
                "Greensleeves (my arrangement)",
                Some("Traditional"),
                "2:36",
                "84 BPM \u{b7} 6/8",
                "Edited 2 days ago",
            ),
            recording_row(
                "Waltz idea in A minor",
                None,
                "0:54",
                "120 BPM \u{b7} 3/4",
                "Edited last week",
            ),
            recording_row(
                "Bass line study",
                None,
                "1:12",
                "100 BPM \u{b7} 4/4",
                "Edited 3 weeks ago",
            ),
            recording_row(
                "Ode to Joy, both hands",
                Some("Ludwig van Beethoven"),
                "0:38",
                "100 BPM \u{b7} 4/4",
                "Edited last month",
            ),
        ]
        .into_iter()
        .take(n)
        .collect()
    }

    fn both() -> Inputs {
        Inputs {
            keyboard: true,
            microphone: true,
        }
    }

    fn props<'a>(recordings: &'a [RecordingRowView], take: Option<&'a TakeView>) -> Props<'a> {
        Props {
            inputs: both(),
            server: true,
            balance: Some(42),
            draft_waiting: false,
            recordings,
            take,
        }
    }

    fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(0.0, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    fn mid(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn run(
        ui: &mut CreateUi,
        s: &mut RecordSettings,
        p: &Props,
        input: FrameInput,
        window: f32,
    ) -> Outcome {
        let mut out = Outcome::default();
        frame(input, || out = draw(ui, s, p, content(window)));
        out
    }

    fn click_with(
        ui: &mut CreateUi,
        s: &mut RecordSettings,
        p: &Props,
        r: Rect,
        window: f32,
    ) -> Outcome {
        let (x, y) = mid(r);
        run(ui, s, p, press_at(x, y), window);
        run(ui, s, p, release(x, y), window)
    }

    fn click(p: &Props, r: Rect, window: f32) -> Outcome {
        crate::ui::kit::reset();
        let out = click_with(
            &mut CreateUi::default(),
            &mut RecordSettings::default(),
            p,
            r,
            window,
        );
        crate::ui::kit::reset();
        out
    }

    fn layout(p: &Props, window: f32) -> Landing {
        landing_layout(
            content(window),
            p.draft_waiting,
            p.recordings.len(),
            p.balance,
        )
    }

    fn draw_headless(p: &Props, kind: ThemeKind, window: f32) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    draw(
                        &mut CreateUi::default(),
                        &mut RecordSettings::default(),
                        p,
                        content(window),
                    );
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

    fn count_in() -> TakeView {
        TakeView::CountIn {
            beat: 3,
            of: 4,
            chip: "Keyboard \u{b7} 100 BPM \u{b7} 4/4".to_string(),
        }
    }

    fn recording(mic: Option<f32>) -> TakeView {
        TakeView::Recording {
            bar: 5,
            beat: 3,
            clock: "0:11".to_string(),
            mic,
            chip: "Recording \u{b7} microphone".to_string(),
        }
    }

    #[test]
    fn the_landing_draws_in_every_theme_at_both_widths() {
        let five = rows(5);
        let long = [row(&"M".repeat(80), Some(&"A".repeat(80)))];
        let (c, r, m) = (count_in(), recording(None), recording(Some(0.6)));
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                let none = Inputs::default();
                let cases = [
                    ("rows", props(&five, None)),
                    ("empty", props(&[], None)),
                    ("long", props(&long, None)),
                    (
                        "no balance",
                        Props {
                            balance: None,
                            ..props(&five, None)
                        },
                    ),
                    (
                        "no input",
                        Props {
                            inputs: none,
                            ..props(&five, None)
                        },
                    ),
                    (
                        "draft",
                        Props {
                            draft_waiting: true,
                            ..props(&five, None)
                        },
                    ),
                    (
                        "draft, no input",
                        Props {
                            draft_waiting: true,
                            inputs: none,
                            ..props(&five, None)
                        },
                    ),
                    ("count-in", props(&five, Some(&c))),
                    ("recording", props(&five, Some(&r))),
                    ("recording, mic", props(&five, Some(&m))),
                ];
                for (name, p) in &cases {
                    assert!(draw_headless(p, kind, w) > 30, "{name} {kind:?} {w}");
                }
            }
        }
    }

    #[test]
    fn the_cards_stay_inside_the_content_and_apart() {
        for w in [1920.0, 1440.0] {
            let c = content(w);
            for draft in [false, true] {
                for n in [0, 1, 3, 5] {
                    let l = landing_layout(c, draft, n, Some(42));
                    let cards = [l.record, l.transcribe, l.empty_roll, l.recordings];
                    for r in cards.iter().copied().chain(l.banner) {
                        assert!(
                            r.x >= c.x && r.right() <= c.right() + 0.01,
                            "{w} {draft} {n}: {r:?}"
                        );
                        assert!(
                            r.y >= 0.0 && r.bottom() <= c.bottom() + 0.01,
                            "{w} {draft} {n}: {r:?}"
                        );
                    }
                    assert!(
                        l.record.bottom() <= l.recordings.y + 0.01
                            && l.empty_roll.bottom() <= l.recordings.y + 0.01
                    );
                    assert!(l.transcribe.bottom() <= l.empty_roll.y + 0.01);
                    if let Some(b) = l.banner {
                        assert!(b.bottom() <= l.record.y + 0.01 && l.header.bottom() <= b.y + 0.01);
                    }
                    // The controls fit the record card, with or without the no-input warning.
                    let parts = record_parts(l.record);
                    for r in [
                        parts.input,
                        parts.tempo,
                        parts.metre,
                        parts.metronome,
                        parts.count_in,
                        parts.record,
                        parts.settings,
                    ] {
                        assert!(
                            r.x >= l.record.x
                                && r.right() <= l.record.right()
                                && r.bottom() <= l.record.bottom(),
                            "{r:?}"
                        );
                    }
                    assert!(
                        parts.metronome.bottom() + WARN_GAP <= parts.warning.y + 0.01,
                        "{w} {draft} {n}: the warning clears the toggles"
                    );
                    assert!(
                        parts.settings.right() <= parts.caption.x
                            || parts.settings.right() <= parts.inner.right()
                    );
                }
            }
        }
    }

    #[test]
    fn the_recordings_cap_at_three_and_two_on_the_rail() {
        assert_eq!(layout(&props(&rows(5), None), 1920.0).shown, 3);
        assert_eq!(layout(&props(&rows(5), None), 1440.0).shown, 2);
        assert_eq!(layout(&props(&rows(1), None), 1920.0).shown, 1);
        assert_eq!(layout(&props(&[], None), 1920.0).shown, 0);
        // Only the listed rows have an Edit button.
        let five = rows(5);
        let p = props(&five, None);
        for (w, want) in [(1920.0, 3), (1440.0, 2)] {
            let l = layout(&p, w);
            assert_eq!(row_rects(&l).len(), want);
            for (i, r) in row_rects(&l).into_iter().enumerate() {
                let out = click(&p, row_parts(r, l.wide).edit, w);
                assert_eq!(out.edit, Some(five[i].path.clone()), "{w} row {i}");
            }
        }
    }

    #[test]
    fn the_rail_hides_the_tempo_and_edited_columns_and_the_text_gets_the_room() {
        let wide = row_parts(Rect::new(0.0, 0.0, 1500.0, REC_ROW_H), true);
        assert!(wide.tempo.is_some() && wide.edited.is_some());
        let rail = row_parts(Rect::new(0.0, 0.0, 1100.0, REC_ROW_H), false);
        assert!(rail.tempo.is_none() && rail.edited.is_none());
        assert!(rail.text.w > 300.0 && rail.text.right() <= rail.length.x);
        for p in [wide, rail] {
            assert!(p.edit.h >= size::HIT_MIN && p.more.w >= size::HIT_MIN);
        }
    }

    #[test]
    fn record_starts_a_take_with_the_chosen_settings() {
        let five = rows(5);
        let p = props(&five, None);
        let l = layout(&p, 1920.0);
        let parts = record_parts(l.record);
        crate::ui::kit::reset();
        let (mut ui, mut s) = (CreateUi::default(), RecordSettings::default());
        // Microphone, 6/8, a faster tempo and no metronome, then Record.
        let out = click_with(
            &mut ui,
            &mut s,
            &p,
            segmented_fit_rects(parts.input, &INPUT_LABELS, false)[1],
            1920.0,
        );
        assert!(!out.record);
        click_with(
            &mut ui,
            &mut s,
            &p,
            segmented_fit_rects(parts.metre, &METRE_LABELS, false)[3],
            1920.0,
        );
        click_with(
            &mut ui,
            &mut s,
            &p,
            Rect::new(
                parts.tempo.right() - parts.tempo.h,
                parts.tempo.y,
                parts.tempo.h,
                parts.tempo.h,
            ),
            1920.0,
        );
        click_with(&mut ui, &mut s, &p, parts.metronome, 1920.0);
        assert_eq!(
            (s.input, s.metre, s.bpm, s.metronome, s.count_in),
            (Input::Microphone, Metre::SixEight, 101.0, false, true)
        );
        let out = click_with(&mut ui, &mut s, &p, parts.record, 1920.0);
        assert!(out.record);
        crate::ui::kit::reset();
        let take = super::super::record::Take::begin(&s, std::time::Instant::now());
        assert_eq!(
            (take.input(), take.metre(), take.bpm()),
            (Input::Microphone, Metre::SixEight, 101.0)
        );
    }

    #[test]
    fn an_unusable_input_cannot_be_chosen() {
        let p = Props {
            inputs: Inputs {
                keyboard: true,
                microphone: false,
            },
            ..props(&[], None)
        };
        let parts = record_parts(layout(&p, 1920.0).record);
        crate::ui::kit::reset();
        let (mut ui, mut s) = (CreateUi::default(), RecordSettings::default());
        click_with(
            &mut ui,
            &mut s,
            &p,
            segmented_fit_rects(parts.input, &INPUT_LABELS, false)[1],
            1920.0,
        );
        assert_eq!(s.input, Input::Keyboard);
        crate::ui::kit::reset();
    }

    #[test]
    fn with_no_input_record_is_off_and_open_settings_works() {
        let three = rows(3);
        let p = Props {
            inputs: Inputs::default(),
            ..props(&three, None)
        };
        let parts = record_parts(layout(&p, 1920.0).record);
        assert!(!click(&p, parts.record, 1920.0).record);
        assert!(click(&p, parts.settings, 1920.0).open_settings);
        // With an input, the button is not there.
        assert!(!click(&props(&three, None), parts.settings, 1920.0).open_settings);
        assert_eq!(
            NO_INPUT_HINT,
            "Connect a keyboard or set up the microphone in Settings"
        );
    }

    #[test]
    fn a_waiting_draft_turns_off_record_edit_empty_roll_and_transcribe() {
        let three = rows(3);
        let p = Props {
            draft_waiting: true,
            ..props(&three, None)
        };
        let l = layout(&p, 1920.0);
        assert!(l.banner.is_some());
        let parts = record_parts(l.record);
        let tx = tx_parts(l.transcribe, Some(42));
        for (what, r) in [
            ("record", parts.record),
            ("transcribe", tx.button),
            ("buy minutes", tx.link.unwrap()),
            ("empty roll", roll_button(l.empty_roll)),
            ("edit", row_parts(row_rects(&l)[0], true).edit),
        ] {
            let out = click(&p, r, 1920.0);
            assert_eq!(out, Outcome::default(), "{what} stays off");
        }
        // Resume and Discard are the way out.
        let width = |label, kind| button_width(&props_of(label, kind));
        let cy = l.banner.unwrap().y + BANNER_H / 2.0;
        let resume = Rect::new(
            l.banner.unwrap().right() - BANNER_PAD - width("Resume", ButtonKind::Primary),
            cy - 24.0,
            width("Resume", ButtonKind::Primary),
            48.0,
        );
        assert!(click(&p, resume, 1920.0).resume);
        let discard = Rect::new(
            resume.x - space::S12 - width("Discard", ButtonKind::Ghost),
            resume.y,
            width("Discard", ButtonKind::Ghost),
            48.0,
        );
        assert!(click(&p, discard, 1920.0).discard_draft);
    }

    fn props_of(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
        super::props(label, kind, ButtonSize::Medium, true)
    }

    #[test]
    fn the_side_cards_and_the_empty_roll_report_their_clicks() {
        let two = rows(2);
        let p = props(&two, None);
        let l = layout(&p, 1920.0);
        let tx = tx_parts(l.transcribe, p.balance);
        assert!(click(&p, tx.button, 1920.0).transcribe);
        assert!(click(&p, tx.link.unwrap(), 1920.0).buy_minutes);
        assert!(click(&p, roll_button(l.empty_roll), 1920.0).empty_roll);
    }

    #[test]
    fn the_balance_shows_once_it_is_known() {
        let l = layout(&props(&[], None), 1920.0);
        let unknown = tx_parts(l.transcribe, None);
        assert!(unknown.balance.is_none() && unknown.link.is_none());
        let known = tx_parts(l.transcribe, Some(42));
        assert!(known.balance.is_some() && known.link.is_some());
        // On the rail the link drops under the button and everything stays inside the card.
        let rail = layout(&props(&[], None), 1440.0);
        let t = tx_parts(rail.transcribe, Some(42));
        let link = t.link.unwrap();
        for r in [t.button, link] {
            assert!(
                r.x >= t.inner.x - 0.01
                    && r.right() <= t.inner.right() + 0.01
                    && r.bottom() <= t.inner.bottom() + 0.01,
                "{r:?}"
            );
        }
        assert!(
            t.button.bottom() <= link.y + 0.01 || link.x >= t.button.right(),
            "the link clears the button"
        );
        let (_, by) = t.balance.unwrap();
        assert!(by >= t.button.y && by <= t.button.bottom());
    }

    #[test]
    fn the_empty_states_button_starts_a_take() {
        let p = props(&[], None);
        let l = layout(&p, 1920.0);
        assert!(click(&p, first_take_rect(&l), 1920.0).record);
        // Off without an input or while a draft waits, like Record.
        let none = Props {
            inputs: Inputs::default(),
            ..props(&[], None)
        };
        assert!(!click(&none, first_take_rect(&l), 1920.0).record);
        let draft = Props {
            draft_waiting: true,
            ..props(&[], None)
        };
        assert!(!click(&draft, first_take_rect(&layout(&draft, 1920.0)), 1920.0).record);
    }

    #[test]
    fn open_in_library_and_the_rows_menu() {
        let two = rows(2);
        let p = props(&two, None);
        let l = layout(&p, 1920.0);
        assert!(click(&p, library_link_rect(&l), 1920.0).library);

        // The overflow menu: Share to Community only with a server, then Open in Library.
        for (server, items, library_at) in [(true, 2, 1), (false, 1, 0)] {
            let p = Props {
                server,
                ..props(&two, None)
            };
            let anchor = row_parts(row_rects(&l)[1], true).more;
            crate::ui::kit::reset();
            let (mut ui, mut s) = (CreateUi::default(), RecordSettings::default());
            click_with(&mut ui, &mut s, &p, anchor, 1920.0);
            assert!(ui.overlays.is_open(), "the menu opens");
            let menu: Vec<MenuItem> = (0..items).map(|_| MenuItem::new("")).collect();
            let at = menu_item_rects(menu_rect(anchor, &menu, MENU_MIN_W), &menu);
            let mut out = Outcome::default();
            let (x, y) = mid(at[library_at]);
            frame(press_at(x, y), || {
                overlays(&mut ui, &mut out);
            });
            frame(release(x, y), || {
                overlays(&mut ui, &mut out);
            });
            assert!(
                out.library && out.share.is_none(),
                "server {server}: {out:?}"
            );
            if server {
                crate::ui::kit::reset();
                let mut ui = CreateUi::default();
                click_with(&mut ui, &mut s, &p, anchor, 1920.0);
                let (x, y) = mid(at[0]);
                let mut out = Outcome::default();
                frame(press_at(x, y), || {
                    overlays(&mut ui, &mut out);
                });
                frame(release(x, y), || {
                    overlays(&mut ui, &mut out);
                });
                assert_eq!(out.share, Some(two[1].path.clone()));
                assert!(!out.library);
            }
            crate::ui::kit::reset();
        }
    }

    #[test]
    fn stop_is_danger_while_recording_and_the_meter_is_for_the_microphone() {
        let r = recording(None);
        let m = recording(Some(0.6));
        let l = layout(&props(&[], None), 1920.0);
        let plain = take_parts(l.record, false);
        let with_meter = take_parts(l.record, true);
        assert!(with_meter.stop.y >= plain.stop.y, "the meter makes room");
        for t in [plain, with_meter] {
            assert!(
                t.stop.h >= size::HIT_MIN
                    && t.stop.y >= l.record.y
                    && t.stop.bottom() <= l.record.bottom()
            );
        }
        let counting = count_in();
        let p_count = props(&[], Some(&counting));
        let p_rec = props(&[], Some(&r));
        let p_mic = props(&[], Some(&m));
        assert!(click(&p_count, plain.stop, 1920.0).stop);
        assert!(click(&p_rec, plain.stop, 1920.0).stop);
        assert!(click(&p_mic, with_meter.stop, 1920.0).stop);
        // The controls are gone: Record is not there to click.
        assert!(!click(&p_rec, record_parts(l.record).record, 1920.0).record);
    }

    // ------------------------------------------------------------ the dialogs

    fn save_geometry(form: &SaveForm) -> SaveRects {
        let spec = save_spec();
        let w = save_body_w();
        let clash = form.name_taken.is_some();
        let lines = wrap_lines(
            &clash_detail(&form.title.text),
            TextStyle::Small,
            (w - 2.0 * space::S16 - 24.0 - space::S12).max(0.0),
            Some(2),
        )
        .len();
        let h = save_rects(Rect::new(0.0, 0.0, w, 0.0), clash, lines).height;
        save_rects(
            crate::ui::kit::form::form_modal_body(form_modal_rect(content_rect(), &spec, h), h),
            clash,
            lines,
        )
    }

    fn form_frame(form: &mut SaveForm, input: FrameInput) -> FormAction {
        let mut action = FormAction::None;
        frame(input, || action = save_dialog(form));
        action
    }

    /// Click the title field, then type.
    fn type_title(form: &mut SaveForm, text: &str) {
        let r = save_geometry(form);
        tap_form(form, r.title);
        form_frame(
            form,
            FrameInput {
                typed: text.to_string(),
                ..FrameInput::default()
            },
        );
    }

    fn tap_form(form: &mut SaveForm, r: Rect) -> FormAction {
        let (x, y) = mid(r);
        form_frame(form, press_at(x, y));
        form_frame(form, release(x, y))
    }

    #[test]
    fn save_is_off_with_an_empty_title_and_says_why() {
        crate::ui::kit::reset();
        let mut form = SaveForm::new("", "");
        assert_eq!(title_error(&form), Some("A title is required"));
        form_frame(&mut form, FrameInput::default());
        let r = save_geometry(&form);
        assert_eq!(
            tap_form(&mut form, r.primary),
            FormAction::None,
            "Save does nothing"
        );
        assert!(r.primary.h >= size::HIT_MIN);
        // Typing a title turns it on.
        type_title(&mut form, "Ode");
        assert_eq!(form.title.text, "Ode");
        assert_eq!(title_error(&form), None);
        assert_eq!(tap_form(&mut form, r.primary), FormAction::Save);
        crate::ui::kit::reset();
    }

    #[test]
    fn cancel_escape_and_the_scrim_close_the_save_dialog() {
        for how in ["cancel", "escape", "scrim"] {
            crate::ui::kit::reset();
            let mut form = SaveForm::new("Ode", "");
            form_frame(&mut form, FrameInput::default());
            let r = save_geometry(&form);
            let action = match how {
                "cancel" => tap_form(&mut form, r.secondary),
                "escape" => form_frame(&mut form, keys(&[KeyCode::Escape])),
                _ => form_frame(&mut form, press_at(5.0, 5.0)),
            };
            assert_eq!(action, FormAction::Cancel, "{how}");
            crate::ui::kit::reset();
        }
    }

    #[test]
    fn typed_text_goes_to_the_title_and_enter_moves_on_to_the_artist() {
        crate::ui::kit::reset();
        let mut form = SaveForm::new("", "");
        form_frame(&mut form, FrameInput::default());
        // Space is text in the dialog (it never reaches the roll) and Backspace edits it.
        form_frame(
            &mut form,
            FrameInput {
                typed: "Ode to Joy".to_string(),
                ..FrameInput::default()
            },
        );
        form_frame(
            &mut form,
            FrameInput {
                backspaces: 1,
                ..FrameInput::default()
            },
        );
        assert_eq!(form.title.text, "Ode to Jo");
        form_frame(&mut form, keys(&[KeyCode::Enter]));
        form_frame(
            &mut form,
            FrameInput {
                typed: "Beethoven".to_string(),
                ..FrameInput::default()
            },
        );
        assert_eq!(form.artist.text, "Beethoven");
        assert_eq!(
            form_frame(&mut form, keys(&[KeyCode::Enter])),
            FormAction::Save
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn a_name_clash_offers_save_as_new_and_replace() {
        crate::ui::kit::reset();
        let taken = PathBuf::from("morning-sketch.mid");
        let mut form = SaveForm::new("Morning sketch", "");
        form.set_name_taken(taken.clone());
        form_frame(&mut form, FrameInput::default());
        let r = save_geometry(&form);
        assert_eq!(
            title_error(&form),
            None,
            "the clash replaces the title error"
        );
        assert_eq!(
            clash_detail(" Morning sketch "),
            "\u{201c}Morning sketch\u{201d} is already in My recordings."
        );
        assert_eq!(
            tap_form(&mut form, r.primary),
            FormAction::Replace(taken.clone())
        );
        assert_eq!(tap_form(&mut form, r.secondary), FormAction::SaveAsNew);
        // A different title is a different name: the clash goes and Save is back.
        type_title(&mut form, "!");
        form_frame(&mut form, FrameInput::default());
        assert!(form.name_taken.is_none());
        crate::ui::kit::reset();
    }

    #[test]
    fn a_long_title_and_artist_fit_the_save_dialog() {
        crate::ui::kit::reset();
        let mut form = SaveForm::new(&"T".repeat(80), &"A".repeat(80));
        form.set_name_taken(PathBuf::from("x.mid"));
        assert_eq!(
            form_frame(&mut form, FrameInput::default()),
            FormAction::None
        );
        let r = save_geometry(&form);
        assert!(
            r.warning.h
                <= 2.0 * 14.0 + label_h() + 2.0 * TextStyle::Small.spec().line_height + 0.01,
            "two lines at most"
        );
        let ok = SaveForm::new("Ode", "");
        let g = save_geometry(&ok);
        let panel = form_modal_rect(content_rect(), &save_spec(), g.height);
        for rect in [g.title, g.artist, g.secondary, g.primary] {
            assert!(
                rect.x >= panel.x
                    && rect.right() <= panel.right()
                    && rect.bottom() <= panel.bottom(),
                "{rect:?}"
            );
        }
        let _ = form_modal_body(panel, g.height);
        crate::ui::kit::reset();
    }

    #[test]
    fn discard_is_the_danger_action_and_keep_editing_has_the_focus() {
        let spec = discard_spec();
        assert_eq!(spec.title, "Discard unsaved recording?");
        assert_eq!(
            spec.body,
            "The take and your edits since the last save are lost."
        );
        assert_eq!(
            (
                spec.primary.as_str(),
                spec.secondary.as_deref(),
                spec.danger
            ),
            ("Discard", Some("Keep editing"), true)
        );

        crate::ui::theme::with_reduce_motion(true, || {
            crate::ui::kit::reset();
            let canvas = Rect::new(0.0, 0.0, 1920.0, crate::gfx::VIRTUAL_H);
            let (primary, secondary) = dialog_buttons(dialog_rect(canvas, &spec), &spec);
            let mut ui = CreateUi::default();
            ui.ask_discard();
            assert!(
                crate::ui::kit::is_focused(ui.overlays.top_button_id(DialogButton::Secondary)),
                "Keep editing is the default"
            );
            let mut out = Outcome::default();
            for (name, r, want) in [
                ("discard", primary, Discard::Confirmed),
                ("keep", secondary.unwrap(), Discard::Kept),
            ] {
                crate::ui::kit::reset();
                let mut ui = CreateUi::default();
                ui.ask_discard();
                for _ in 0..2 {
                    frame(FrameInput::default(), || {
                        overlays(&mut ui, &mut out);
                    });
                }
                let (x, y) = mid(r);
                let mut answer = None;
                frame(
                    FrameInput {
                        primary_pressed: true,
                        primary_released: true,
                        ..crate::ui::kit::testing::at(x, y)
                    },
                    || answer = overlays(&mut ui, &mut out),
                );
                assert_eq!(answer, Some(want), "{name}");
                assert!(!ui.overlays.is_open());
            }
            // Escape is a "keep".
            let mut ui = CreateUi::default();
            ui.ask_discard();
            let mut answer = None;
            frame(keys(&[KeyCode::Escape]), || {
                ui.overlays.handle_escape();
                answer = overlays(&mut ui, &mut out);
            });
            assert_eq!(answer, Some(Discard::Kept));
            crate::ui::kit::reset();
        });
    }

    #[test]
    fn copy_follows_the_mockups() {
        assert_eq!(
            SUBTITLE,
            "Record a take, transcribe audio, or start from an empty roll."
        );
        assert_eq!(BANNER_TITLE, "Unsaved recording waiting");
        assert_eq!(RECORD_TITLE, "Play it in, fix it later");
        assert_eq!(LIMIT_NOTE, "Takes stop after 20 minutes");
        assert_eq!(
            TX_BODY,
            "Record piano with the microphone, or import MP3, WAV, FLAC or OGG (up to 10 minutes)."
        );
        assert_eq!(count_label(1), "1 recording");
        assert_eq!(count_label(5), "5 recordings");
        assert_eq!(CLASH_TITLE, "A recording with this name exists");
        assert_eq!(SAVE_NOTE, "Saved to My recordings as a MIDI file.");
    }

    /// At every text size each card's and row's text stays inside it, and the app's own copy is whole.
    #[test]
    fn the_landing_text_stays_inside_its_boxes_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut, texts_overlapping,
        };
        let five = rows(5);
        let (count, take, mic) = (count_in(), recording(None), recording(Some(0.6)));
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                let cases = [
                    ("rows", props(&five, None)),
                    ("empty", props(&[], None)),
                    (
                        "no balance",
                        Props {
                            balance: None,
                            ..props(&five, None)
                        },
                    ),
                    (
                        "no input",
                        Props {
                            inputs: Inputs::default(),
                            ..props(&five, None)
                        },
                    ),
                    (
                        "draft",
                        Props {
                            draft_waiting: true,
                            ..props(&five, None)
                        },
                    ),
                    ("count-in", props(&five, Some(&count))),
                    ("recording", props(&five, Some(&take))),
                    ("recording, mic", props(&five, Some(&mic))),
                ];
                for (name, p) in &cases {
                    let mut boxes = Vec::new();
                    let texts = drawn_at_scale(pct, || {
                        let lay = layout(p, w);
                        boxes = vec![
                            ("record", lay.record),
                            ("transcribe", lay.transcribe),
                            ("empty roll", lay.empty_roll),
                            ("recordings", lay.recordings),
                        ];
                        if let Some(b) = lay.banner {
                            boxes.push(("banner", b));
                        }
                        for r in row_rects(&lay) {
                            boxes.push(("row", r));
                        }
                        draw(
                            &mut CreateUi::default(),
                            &mut RecordSettings::default(),
                            p,
                            content(w),
                        );
                    });
                    // Titles and artists are the player's and the files'.
                    let mut allowed: Vec<&str> = five.iter().map(|r| r.title.as_str()).collect();
                    allowed.extend(["Traditional", "Ludwig van Beethoven"]);
                    let cut = texts_cut(&texts, &allowed);
                    for p in texts_crossing(&texts, &boxes)
                        .into_iter()
                        .chain(cut)
                        .chain(texts_overlapping(&texts))
                    {
                        problems.push(format!("{name} at {pct}% and {w}: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Create", problems);
    }

    /// The controls of the record card and the side cards stay inside their card and clear of each
    /// other at every text size.
    #[test]
    fn the_card_controls_stay_inside_and_apart_at_every_text_size() {
        let five = rows(5);
        for pct in [100, 115, 130] {
            neothesia_core::design::studio::with_text_scale(pct, || {
                for w in [1920.0, 1440.0] {
                    for draft in [false, true] {
                        let p = Props {
                            draft_waiting: draft,
                            ..props(&five, None)
                        };
                        let l = layout(&p, w);
                        let here = format!("{pct}% and {w}, draft {draft}");
                        let r = record_parts(l.record);
                        let title_bottom = r.inner.y
                            + TextStyle::Overline.spec().line_height
                            + space::S4
                            + 2.0
                            + TextStyle::H2.spec().line_height;
                        assert!(
                            r.input.y >= title_bottom,
                            "the heading clears the Input row at {here}"
                        );
                        assert!(
                            r.count_in.bottom() <= r.warning.y && r.warning.bottom() <= r.record.y,
                            "warning at {here}"
                        );
                        for (name, rect) in [
                            ("input", r.input),
                            ("tempo", r.tempo),
                            ("metre", r.metre),
                            ("metronome", r.metronome),
                            ("count-in", r.count_in),
                            ("record", r.record),
                            ("settings", r.settings),
                        ] {
                            assert!(
                                rect.x >= l.record.x
                                    && rect.right() <= l.record.right()
                                    && rect.y >= l.record.y
                                    && rect.bottom() <= l.record.bottom(),
                                "{name} {rect:?} in {:?} at {here}",
                                l.record
                            );
                        }
                        assert!(
                            r.record.y >= r.count_in.bottom(),
                            "Record clears the Click row at {here}"
                        );
                        let t = tx_parts(l.transcribe, Some(42));
                        assert!(
                            t.body.bottom() <= t.button.y + 0.5
                                && t.button.bottom() <= l.transcribe.bottom(),
                            "transcribe at {here}"
                        );
                        assert!(
                            !chip_stacked(t.inner.w)
                                || t.body.y >= t.chip_y + crate::ui::kit::display::CHIP_H,
                            "the chip clears the body at {here}"
                        );
                        let roll = roll_button(l.empty_roll);
                        assert!(
                            roll.bottom() <= l.empty_roll.bottom(),
                            "roll button at {here}"
                        );
                        assert!(
                            roll.y >= l.empty_roll.y + 2.0 * space::S8 + side_head_h(),
                            "roll button clears its text at {here}"
                        );
                    }
                }
            });
        }
    }

    // ------------------------------------------------------------ snapshots

    fn render_png(
        p: &Props,
        form: Option<&mut SaveForm>,
        kind: ThemeKind,
        window: f32,
    ) -> image::RgbaImage {
        use crate::gfx;
        crate::ui::kit::reset();
        let shell = crate::ui::shell::shell_layout(window);
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
        let mut form = form;
        let mut ui = CreateUi::default();
        let mut settings = RecordSettings::default();
        let image = crate::ui::theme::with_theme(kind, || {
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
                    let bg: gfx::Color = crate::ui::theme::theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, window, gfx::VIRTUAL_H, bg);
                    crate::ui::shell::set_content_rect(Some(shell.content));
                    crate::ui::shell::sidebar(
                        &shell,
                        crate::ui::shell::SidebarItem::Create,
                        &device,
                        &Default::default(),
                    );
                    draw(&mut ui, &mut settings, p, shell.content);
                    if let Some(form) = form.as_deref_mut() {
                        save_dialog(form);
                    }
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::shell::set_content_rect(None);
        crate::ui::kit::reset();
        image
    }

    /// `CREATE_PNG_DIR=design/studio-stage/4 cargo test -p neothesia write_create_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_create_pngs() {
        let out = std::env::var_os("CREATE_PNG_DIR")
            .map(PathBuf::from)
            .expect("set CREATE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let three = rows(5);
        let p = props(&three, None);
        for (kind, name) in [
            (ThemeKind::Dark, "create-dark.png"),
            (ThemeKind::Light, "create-light.png"),
            (ThemeKind::HighContrast, "create-high_contrast.png"),
        ] {
            render_png(&p, None, kind, 1920.0)
                .save(out.join(name))
                .unwrap();
        }
        let draft = Props {
            draft_waiting: true,
            ..props(&three, None)
        };
        render_png(&draft, None, ThemeKind::Light, 1440.0)
            .save(out.join("create-rail-light.png"))
            .unwrap();
        let recording = recording(Some(0.6));
        let take = props(&three, Some(&recording));
        render_png(&take, None, ThemeKind::Dark, 1920.0)
            .save(out.join("create-take-dark.png"))
            .unwrap();
        let mut form = SaveForm::new("", "");
        render_png(&p, Some(&mut form), ThemeKind::Dark, 1920.0)
            .save(out.join("create-save-dark.png"))
            .unwrap();
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let three = rows(5);
        let p = props(&three, None);
        let draft = Props {
            draft_waiting: true,
            ..props(&three, None)
        };
        vec![
            (
                "create-130-dark.png",
                render_png(&p, None, ThemeKind::Dark, 1920.0),
            ),
            (
                "create-130-rail-dark.png",
                render_png(&draft, None, ThemeKind::Dark, 1440.0),
            ),
        ]
    }
}
