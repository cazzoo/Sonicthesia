//! The Transcribe page: a state card on the left, "How it works" and the minute packs on the
//! right. Like the landing, the drawing is pure of `Context`: it reads a [`TxProps`] and says
//! what the player chose in a [`TxOutcome`]. The panel (`transcribe.rs`) owns the state.

use community_proto::credits::Pack;
use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::TxCard;
use super::transcribe::UNAVAILABLE;
use crate::create::transcribe::{REFUNDED, not_enough_text};
use crate::gfx::{
    draw_circle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled,
    draw_styled_ellipsized, text_width, wrap_lines,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, danger_text, icon_button,
};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, Leading, ListRowProps, ROW_H, chip, chip_width, empty_state, icon_pill,
    icon_pill_width, level_meter, list_row, paint_card, tone_color, tone_fill,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::progress::{progress_bar, spinner};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const NEED_ACCOUNT: &str = "An account is needed to transcribe";
const NEED_ACCOUNT_BODY: &str = "Other players see your nickname next to what you share.";
const OVERLINE: &str = "Create";
const TITLE: &str = "Transcribe audio";
const BACK_TO_RECORDING: &str = "Back to recording";
const IDLE_TITLE: &str = "Add audio";
const IDLE_BODY: &str =
    "Record piano with the microphone, or import MP3, WAV, FLAC or OGG (up to 10 minutes)";
const IDLE_BODY_NO_MIC: &str =
    "Turn the microphone on in Settings to record, or import MP3, WAV, FLAC or OGG";
const BUSY_STEPS: &str =
    "Preparing audio\u{2026} then Uploading\u{2026} then Checking your transcription\u{2026}";
const NO_CANCEL: &str = "No cancel until the server has the audio.";
const WAITING_BODY: &str = "It starts on its own when a slot is free.";
const READY_TITLE: &str = "Your audio is ready";
const COST_NOTE: &str = "Your minutes come back if it fails.";
const NOT_ENOUGH: &str = "Not enough minutes";
const HOW_TITLE: &str = "How it works";
const PACKS_TITLE: &str = "Buy minutes";
const PACKS_NOTE: &str = "Opens in your browser";
const PACKS_FOOT: &str = "The checkout opens in your browser. The balance updates after payment.";
pub const NO_PACKS: &str = "No packs are for sale here";
const STEPS: [(&str, &str); 3] = [
    (
        "Record or import",
        "Piano only works best. Up to 10 minutes.",
    ),
    (
        "The server transcribes it",
        "The cost depends on the length of the audio. If it fails, your minutes come back.",
    ),
    (
        "Fix it in the piano roll",
        "The notes open as a new take. Give it a title when you save.",
    ),
];

const LEFT_FR: f32 = 1.4;
const PAD: f32 = space::S32;
const BOTTOM: f32 = 44.0;
const HEADER_GAP: f32 = space::S16;
const TILE: f32 = 56.0;
const FILE_H: f32 = 84.0;
const FILE_TILE: f32 = 52.0;
const STAT_PAD_X: f32 = 20.0;
const STAT_PAD_Y: f32 = 18.0;
const SECTION_GAP: f32 = 18.0;
const STEP_NUMBER: f32 = 36.0;
const STEP_GAP: f32 = 18.0;
const PACK_GAP: f32 = space::S12;
const METER_H: f32 = 18.0;
const SPINNER: f32 = 44.0;
const STOP_ROOM: f32 = 36.0;

fn id(name: &str) -> WidgetId {
    WidgetId::new("create-transcribe").with(name)
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TxOutcome {
    pub back: bool,
    /// The header's "Buy minutes": the packs card opens or closes.
    pub toggle_packs: bool,
    /// "Buy minutes" on the not-enough card: the packs card opens.
    pub open_packs: bool,
    /// The id of the pack clicked.
    pub pack: Option<String>,
    pub record: bool,
    pub import: bool,
    pub stop: bool,
    pub transcribe: bool,
    pub choose_other: bool,
    pub cancel: bool,
    pub try_again: bool,
    /// "Choose a nickname" after the dialog was declined.
    pub choose_nickname: bool,
}

/// What the panel knows that the page does not.
pub struct TxProps<'a> {
    pub card: &'a TxCard,
    /// No server in the build, or the server has no transcription.
    pub unavailable: bool,
    /// Whole minutes left, once the server has answered.
    pub balance: Option<u32>,
    pub packs: &'a [Pack],
    pub packs_open: bool,
    /// What the audio is called: the imported file, or "Recording".
    pub file: &'a str,
    pub imported: bool,
    /// The job is known to the server, so Cancel can name it.
    pub can_cancel: bool,
    /// The failed upload can be sent again under its upload id.
    pub can_retry: bool,
}

// ---------------------------------------------------------------- layout

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TxLayout {
    pub back: Rect,
    pub title: Rect,
    pub pill: Option<(f32, f32)>,
    pub buy: Option<Rect>,
    pub left: Rect,
    pub right: Rect,
    pub how: Rect,
    pub packs: Option<Rect>,
}

fn header_h() -> f32 {
    (TextStyle::Caption.spec().line_height + TextStyle::H1.spec().line_height)
        .max(size::CONTROL_PRIMARY)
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

fn button_w(label: &str, kind: ButtonKind, size: ButtonSize) -> f32 {
    button_width(&props(label, kind, size, true))
}

/// One step of "How it works": its text wrapped to `w`, and how tall the step is.
fn step_lines(desc: &str, w: f32) -> (Vec<String>, f32) {
    let lines = wrap_lines(desc, TextStyle::Small, w, None);
    let h = (TextStyle::BodyStrong.spec().line_height
        + lines.len() as f32 * TextStyle::Small.spec().line_height)
        .max(STEP_NUMBER);
    (lines, h)
}

fn step_text_w(card: Rect) -> f32 {
    (card.w - 2.0 * space::CARD_PAD - STEP_NUMBER - space::S16).max(0.0)
}

fn how_height(w: f32) -> f32 {
    let text_w = (w - 2.0 * space::CARD_PAD - STEP_NUMBER - space::S16).max(0.0);
    let steps: f32 = STEPS.iter().map(|(_, d)| step_lines(d, text_w).1).sum();
    2.0 * space::CARD_PAD
        + TextStyle::H2.spec().line_height
        + SECTION_GAP
        + steps
        + (STEPS.len() - 1) as f32 * STEP_GAP
}

pub fn tx_layout(content: Rect, balance: Option<u32>, buyable: bool, packs_open: bool) -> TxLayout {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let head = Rect::new(x, content.y + space::PAGE_TOP, w, header_h());
    let cy = head.y + head.h / 2.0;
    let back = Rect::new(x, cy - size::CONTROL / 2.0, size::CONTROL, size::CONTROL);
    let mut right_edge = head.right();
    let buy = buyable.then(|| {
        let bw = button_w(PACKS_TITLE, ButtonKind::Secondary, ButtonSize::Medium);
        let r = Rect::new(
            head.right() - bw,
            cy - size::CONTROL / 2.0,
            bw,
            size::CONTROL,
        );
        right_edge = r.x - space::S12;
        r
    });
    let pill = (buyable && balance.is_some()).then(|| {
        let label = balance_label(balance.unwrap_or(0));
        let pw = icon_pill_width(&label, true);
        let origin = (
            right_edge - pw,
            cy - crate::ui::kit::display::ICON_PILL_H / 2.0,
        );
        right_edge = origin.0 - space::S12;
        origin
    });
    let title_x = back.right() + HEADER_GAP;
    let title = Rect::new(
        title_x,
        head.y,
        (right_edge - HEADER_GAP - title_x).max(0.0),
        head.h,
    );

    let top = head.bottom() + space::CARD_GAP;
    let height = (content.bottom() - BOTTOM - top).max(0.0);
    let cols = Rect::new(x, top, w, height).columns(&[LEFT_FR, 1.0], space::CARD_GAP);
    let (left, right) = (cols[0], cols[1]);
    let how = Rect::new(right.x, right.y, right.w, how_height(right.w).min(right.h));
    let packs = (packs_open && buyable).then(|| {
        let y = how.bottom() + space::CARD_GAP;
        Rect::new(right.x, y, right.w, (right.bottom() - y).max(0.0))
    });
    TxLayout {
        back,
        title,
        pill,
        buy,
        left,
        right,
        how,
        packs,
    }
}

fn balance_label(minutes: u32) -> String {
    format!("Balance: {minutes} min")
}

/// The inside of a state card.
fn inner(card: Rect) -> Rect {
    card.inset(PAD)
}

/// A Link button has 20 px of padding either side of its label; the rect reaches into the
/// card's padding so the label lines up with the card's other content.
const LINK_BLEED: f32 = 20.0;

/// A link-style button on the card's bottom edge, at its left.
fn link_rect(inner: Rect, label: &str) -> Rect {
    Rect::new(
        inner.x - LINK_BLEED,
        inner.bottom() - size::CONTROL,
        button_w(label, ButtonKind::Link, ButtonSize::Medium),
        size::CONTROL,
    )
}

/// A button on the card's bottom edge, at its right.
fn right_rect(inner: Rect, label: &str, kind: ButtonKind, size: ButtonSize, icon: bool) -> Rect {
    let w = button_w(label, kind, size) + if icon { 30.0 } else { 0.0 };
    Rect::new(
        inner.right() - w,
        inner.bottom() - size.height(),
        w,
        size.height(),
    )
}

/// A button on the card's bottom edge, at its left, `above` px above the edge.
fn left_rect(inner: Rect, label: &str, kind: ButtonKind, size: ButtonSize, above: f32) -> Rect {
    Rect::new(
        inner.x,
        inner.bottom() - above - size.height(),
        button_w(label, kind, size),
        size.height(),
    )
}

/// The two cards of a ready audio: "Step 1 · audio" and "Step 2 · transcribe".
pub fn ready_cards(left: Rect) -> (Rect, Rect) {
    let h = 2.0 * PAD + step_head_h() + SECTION_GAP + FILE_H;
    let first = Rect::new(left.x, left.y, left.w, h.min(left.h));
    let y = first.bottom() + space::CARD_GAP;
    (
        first,
        Rect::new(left.x, y, left.w, (left.bottom() - y).max(0.0)),
    )
}

fn step_head_h() -> f32 {
    TextStyle::Overline.spec().line_height + space::S4 + TextStyle::H2.spec().line_height
}

/// The three tiles of the cost row ("This costs", "You have", "Left after").
pub fn stat_tiles(card: Rect) -> [Rect; 3] {
    let inner = inner(card);
    let h =
        2.0 * STAT_PAD_Y + TextStyle::Caption.spec().line_height + TextStyle::H2.spec().line_height;
    let cols = Rect::new(inner.x, inner.y + step_head_h() + SECTION_GAP, inner.w, h)
        .columns(&[1.0, 1.0, 1.0], space::S16);
    [cols[0], cols[1], cols[2]]
}

/// The Transcribe button, the note beside it and the link back; the link drops to its own
/// row when the three do not fit in one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReadyActions {
    pub go: Rect,
    pub note: Rect,
    pub back: Rect,
}

pub fn ready_actions(card: Rect) -> ReadyActions {
    let inner = inner(card);
    let go_w = button_w("Transcribe", ButtonKind::Primary, ButtonSize::Large);
    let back_w = button_w(BACK_TO_RECORDING, ButtonKind::Link, ButtonSize::Medium);
    let note_w = text_width(COST_NOTE, TextStyle::Small);
    let one_row = go_w + space::S20 + note_w + space::S20 + back_w - 2.0 * LINK_BLEED <= inner.w;
    let go_y = if one_row {
        inner.bottom() - size::CONTROL_PRIMARY
    } else {
        inner.bottom() - size::CONTROL - space::S12 - size::CONTROL_PRIMARY
    };
    let go = Rect::new(inner.x, go_y, go_w, size::CONTROL_PRIMARY);
    let note_x = go.right() + space::S20;
    let back_x = if one_row {
        inner.right() - back_w + LINK_BLEED
    } else {
        inner.x - LINK_BLEED
    };
    let back_y = inner.bottom() - size::CONTROL;
    let note_right = if one_row {
        back_x + LINK_BLEED - space::S20
    } else {
        inner.right()
    };
    let note = Rect::new(note_x, go.y, (note_right - note_x).max(0.0), go.h);
    ReadyActions {
        go,
        note,
        back: Rect::new(back_x, back_y, back_w, size::CONTROL),
    }
}

// ---------------------------------------------------------------- drawing

/// Draw the page inside `content`.
pub fn draw(p: &TxProps, content: Rect) -> TxOutcome {
    let mut out = TxOutcome::default();
    let lay = tx_layout(content, p.balance, !p.unavailable, p.packs_open);
    header(p, &lay, &mut out);
    if p.unavailable {
        paint_card(lay.left, true);
        let res = empty_state(
            id("unavailable"),
            lay.left,
            Icon::Info,
            UNAVAILABLE,
            "",
            None,
            Some(BACK_TO_RECORDING),
        );
        out.back |= res.secondary;
    } else {
        left_column(p, &lay, &mut out);
    }
    how_card(lay.how);
    if let Some(r) = lay.packs {
        packs_card(r, p.packs, &mut out);
    }
    out
}

fn header(p: &TxProps, lay: &TxLayout, out: &mut TxOutcome) {
    let pal = theme();
    out.back |= icon_button(
        id("back"),
        lay.back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked;
    let t = lay.title;
    let (over, h1) = (
        TextStyle::Caption.spec().line_height,
        TextStyle::H1.spec().line_height,
    );
    let top = t.y + (t.h - over - h1) / 2.0;
    draw_styled_ellipsized(
        OVERLINE,
        t.x,
        top,
        t.w,
        TextStyle::Caption,
        c(pal.text_muted),
    );
    draw_styled_ellipsized(TITLE, t.x, top + over, t.w, TextStyle::H1, c(pal.text));
    if let (Some(origin), Some(minutes)) = (lay.pill, p.balance) {
        icon_pill(
            None,
            origin,
            &balance_label(minutes),
            Some((Icon::Clock, c(pal.accent_text))),
            c(pal.surface),
            c(pal.text),
        );
    }
    if let Some(buy) = lay.buy {
        out.toggle_packs |= button(
            id("buy"),
            buy,
            &props(PACKS_TITLE, ButtonKind::Secondary, ButtonSize::Medium, true),
        )
        .clicked;
    }
}

fn left_column(p: &TxProps, lay: &TxLayout, out: &mut TxOutcome) {
    if let TxCard::Ready {
        file,
        length,
        cost,
        balance,
    } = p.card
    {
        let (first, second) = ready_cards(lay.left);
        paint_card(first, true);
        paint_card(second, true);
        audio_card(first, file, length, p.imported, out);
        cost_card(second, *cost, *balance, out);
        return;
    }
    let card = lay.left;
    paint_card(card, true);
    let inner = inner(card);
    match p.card {
        TxCard::Idle { mic } => idle(inner, *mic, out),
        TxCard::Recording { clock, level } => recording(inner, clock, *level, out),
        TxCard::Busy { headline } => busy(inner, headline, p.can_cancel, out),
        TxCard::Waiting { ahead } => waiting(inner, *ahead, p.can_cancel, out),
        TxCard::Running { pct } => running(inner, p.file, *pct, p.can_cancel, out),
        TxCard::NotEnough { cost, have } => not_enough(inner, *cost, *have, out),
        TxCard::NeedAccount => need_account(inner, out),
        TxCard::Failed { message, refunded } => failed(inner, message, *refunded, p.can_retry, out),
        TxCard::Ready { .. } => {}
    }
}

fn heading(text: &str, x: f32, y: f32, w: f32) -> f32 {
    draw_styled_ellipsized(text, x, y, w, TextStyle::H2, c(theme().text));
    y + TextStyle::H2.spec().line_height
}

/// Up to `max` wrapped lines of `style` in the muted tone; returns the bottom.
fn paragraph(text: &str, style: TextStyle, x: f32, y: f32, w: f32, max: usize) -> f32 {
    let line = style.spec().line_height;
    let lines = wrap_lines(text, style, w, Some(max));
    for (i, l) in lines.iter().enumerate() {
        draw_styled(l, x, y + i as f32 * line, style, c(theme().text_muted));
    }
    y + lines.len() as f32 * line
}

/// A tinted square with an icon, for the states that are not a form.
fn icon_tile(x: f32, y: f32, icon: Icon, tone: ChipTone) {
    draw_rounded_rectangle(x, y, TILE, TILE, 16.0, tone_fill(tone));
    draw_icon(icon, x + TILE / 2.0, y + TILE / 2.0, 28.0, tone_color(tone));
}

fn idle(inner: Rect, mic: bool, out: &mut TxOutcome) {
    let body_y = heading(IDLE_TITLE, inner.x, inner.y, inner.w) + space::S12;
    paragraph(
        if mic { IDLE_BODY } else { IDLE_BODY_NO_MIC },
        TextStyle::Small,
        inner.x,
        body_y,
        inner.w,
        3,
    );
    let link = link_rect(inner, BACK_TO_RECORDING);
    let record = left_rect(
        inner,
        "Record",
        ButtonKind::Primary,
        ButtonSize::Large,
        size::CONTROL + space::S12,
    );
    let import = Rect::new(
        record.right() + space::S12,
        record.y,
        button_w("Import file", ButtonKind::Secondary, ButtonSize::Large),
        record.h,
    );
    out.record |= button(
        id("record"),
        record,
        &props("Record", ButtonKind::Primary, ButtonSize::Large, mic),
    )
    .clicked;
    out.import |= button(
        id("import"),
        import,
        &props(
            "Import file",
            ButtonKind::Secondary,
            ButtonSize::Large,
            true,
        ),
    )
    .clicked;
    out.back |= button(
        id("back-to-recording"),
        link,
        &props(
            BACK_TO_RECORDING,
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
}

/// The Stop button, wide enough for the square before its label.
fn stop_rect(inner: Rect) -> Rect {
    let r = left_rect(inner, "Stop", ButtonKind::Danger, ButtonSize::Large, 0.0);
    Rect::new(r.x, r.y, r.w + STOP_ROOM, r.h)
}

fn recording(inner: Rect, clock: &str, level: f32, out: &mut TxOutcome) {
    let pal = theme();
    chip((inner.x, inner.y), "Microphone", ChipTone::Danger, true);
    let numeral_y = inner.y + CHIP_H + space::S12;
    draw_styled_ellipsized(
        clock,
        inner.x,
        numeral_y,
        inner.w,
        TextStyle::Display,
        c(pal.text),
    );
    let line_y = numeral_y + TextStyle::Display.spec().line_height + space::S4;
    draw_styled_ellipsized(
        &format!("Recording {clock}"),
        inner.x,
        line_y,
        inner.w,
        TextStyle::BodyStrong,
        c(pal.text),
    );
    level_meter(
        Rect::new(
            inner.x,
            line_y + TextStyle::BodyStrong.spec().line_height + space::S12,
            inner.w,
            METER_H,
        ),
        level,
    );
    let stop = stop_rect(inner);
    let res = button(
        id("stop"),
        stop,
        &props("Stop", ButtonKind::Danger, ButtonSize::Large, true),
    );
    let x = stop.x + (stop.w - text_width("Stop", TextStyle::BodyStrong)) / 2.0 - 18.0;
    draw_rounded_rectangle_lines(
        x - 7.0,
        stop.y + stop.h / 2.0 - 7.0,
        14.0,
        14.0,
        3.0,
        2.0,
        c(danger_text()),
    );
    out.stop |= res.clicked;
}

fn busy(inner: Rect, headline: &str, can_cancel: bool, out: &mut TxOutcome) {
    spinner(
        inner.x + SPINNER / 2.0,
        inner.y + SPINNER / 2.0,
        SPINNER,
        ChipTone::Accent,
    );
    let head_y = inner.y + SPINNER + space::S16;
    let body_y = heading(headline, inner.x, head_y, inner.w) + space::S12;
    if can_cancel {
        cancel_button(inner, true, out);
    } else {
        paragraph(BUSY_STEPS, TextStyle::Small, inner.x, body_y, inner.w, 3);
        let line = TextStyle::Caption.spec().line_height;
        draw_styled_ellipsized(
            NO_CANCEL,
            inner.x,
            inner.bottom() - line,
            inner.w,
            TextStyle::Caption,
            c(theme().text_muted),
        );
    }
}

fn cancel_button(inner: Rect, enabled: bool, out: &mut TxOutcome) {
    let r = left_rect(
        inner,
        "Cancel",
        ButtonKind::Secondary,
        ButtonSize::Large,
        0.0,
    );
    out.cancel |= button(
        id("cancel"),
        r,
        &props("Cancel", ButtonKind::Secondary, ButtonSize::Large, enabled),
    )
    .clicked;
}

fn waiting(inner: Rect, ahead: u32, can_cancel: bool, out: &mut TxOutcome) {
    icon_tile(inner.x, inner.y, Icon::Clock, ChipTone::Info);
    let head_y = inner.y + TILE + space::S16;
    let body_y = heading(
        &format!("Waiting \u{2014} {ahead} ahead of you"),
        inner.x,
        head_y,
        inner.w,
    ) + space::S12;
    paragraph(WAITING_BODY, TextStyle::Small, inner.x, body_y, inner.w, 2);
    cancel_button(inner, can_cancel, out);
}

fn running(inner: Rect, file: &str, pct: u8, can_cancel: bool, out: &mut TxOutcome) {
    let pal = theme();
    // The chip stays one line: a long file name is cut by the chip itself.
    chip((inner.x, inner.y), file, ChipTone::Info, false);
    let numeral_y = inner.y + CHIP_H + space::S12;
    draw_styled_ellipsized(
        &format!("{pct} %"),
        inner.x,
        numeral_y,
        inner.w,
        TextStyle::Display,
        c(pal.text),
    );
    let line_y = numeral_y + TextStyle::Display.spec().line_height + space::S4;
    draw_styled_ellipsized(
        &format!("Transcribing \u{2014} {pct} %"),
        inner.x,
        line_y,
        inner.w,
        TextStyle::BodyStrong,
        c(pal.text),
    );
    let bar_y = line_y + TextStyle::BodyStrong.spec().line_height + space::S12;
    progress_bar(
        Rect::new(inner.x, bar_y, inner.w, 6.0),
        f32::from(pct) / 100.0,
        ChipTone::Accent,
        None,
        None,
    );
    cancel_button(inner, can_cancel, out);
}

fn not_enough(inner: Rect, cost: u32, have: u32, out: &mut TxOutcome) {
    let pal = theme();
    icon_tile(inner.x, inner.y, Icon::Clock, ChipTone::Warning);
    let head_y = inner.y + TILE + space::S16;
    let body_y = heading(NOT_ENOUGH, inner.x, head_y, inner.w) + space::S12;
    paragraph(
        &not_enough_text(cost, have),
        TextStyle::Body,
        inner.x,
        body_y,
        inner.w,
        3,
    );
    let buy = right_rect(
        inner,
        PACKS_TITLE,
        ButtonKind::Primary,
        ButtonSize::Medium,
        false,
    );
    let other = link_rect(inner, "Choose other audio");
    let row = Rect::new(
        inner.x,
        buy.y - space::S12 - size::CONTROL_PRIMARY,
        inner.w,
        size::CONTROL_PRIMARY,
    );
    draw_rounded_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        radius::CONTROL,
        c(pal.surface_raised),
    );
    let line = TextStyle::Small.spec().line_height;
    let w = draw_styled(
        "Balance: ",
        row.x + space::S16,
        row.y + (row.h - line) / 2.0,
        TextStyle::Small,
        c(pal.text_muted),
    );
    let strong = TextStyle::BodyStrong.spec().line_height;
    draw_styled(
        &format!("{have} min"),
        row.x + space::S16 + w,
        row.y + (row.h - strong) / 2.0,
        TextStyle::BodyStrong,
        c(pal.text),
    );
    out.choose_other |= button(
        id("choose-other"),
        other,
        &props(
            "Choose other audio",
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
    out.open_packs |= button(
        id("buy-first"),
        buy,
        &props(PACKS_TITLE, ButtonKind::Primary, ButtonSize::Medium, true),
    )
    .clicked;
}

fn need_account(inner: Rect, out: &mut TxOutcome) {
    icon_tile(inner.x, inner.y, Icon::Lock, ChipTone::Accent);
    let head_y = inner.y + TILE + space::S16;
    let lines = wrap_lines(NEED_ACCOUNT, TextStyle::H2, inner.w, Some(2));
    let mut y = head_y;
    for l in &lines {
        y = heading(l, inner.x, y, inner.w);
    }
    paragraph(
        NEED_ACCOUNT_BODY,
        TextStyle::Small,
        inner.x,
        y + space::S12,
        inner.w,
        3,
    );
    let go = right_rect(
        inner,
        "Choose a nickname",
        ButtonKind::Primary,
        ButtonSize::Medium,
        false,
    );
    let link = link_rect(inner, BACK_TO_RECORDING);
    out.back |= button(
        id("back-to-recording"),
        link,
        &props(
            BACK_TO_RECORDING,
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
    out.choose_nickname |= button(
        id("nickname"),
        go,
        &props(
            "Choose a nickname",
            ButtonKind::Primary,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
}

fn failed(inner: Rect, message: &str, refunded: bool, can_retry: bool, out: &mut TxOutcome) {
    icon_tile(inner.x, inner.y, Icon::Warning, ChipTone::Danger);
    let mut y = inner.y + TILE + space::S16;
    for l in wrap_lines(message, TextStyle::H2, inner.w, Some(2)) {
        y = heading(&l, inner.x, y, inner.w);
    }
    y += space::S12;
    if refunded {
        let row = Rect::new(inner.x, y, inner.w, size::CONTROL_COMPACT);
        draw_rounded_rectangle(
            row.x,
            row.y,
            row.w,
            row.h,
            radius::CONTROL,
            tone_fill(ChipTone::Success),
        );
        draw_icon(
            Icon::Check,
            row.x + space::S16 + 10.0,
            row.y + row.h / 2.0,
            20.0,
            tone_color(ChipTone::Success),
        );
        let line = TextStyle::Small.spec().line_height;
        let tx = row.x + space::S16 + 20.0 + space::S12;
        draw_styled_ellipsized(
            REFUNDED,
            tx,
            row.y + (row.h - line) / 2.0,
            (row.right() - space::S16 - tx).max(0.0),
            TextStyle::Small,
            tone_color(ChipTone::Success),
        );
    }
    let retry = right_rect(
        inner,
        "Try again",
        ButtonKind::Primary,
        ButtonSize::Medium,
        true,
    );
    let link = link_rect(inner, BACK_TO_RECORDING);
    out.back |= button(
        id("back-to-recording"),
        link,
        &props(
            BACK_TO_RECORDING,
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
    let retry_props = ButtonProps {
        icon: Some(Icon::Retry),
        ..props("Try again", ButtonKind::Primary, ButtonSize::Medium, true)
    };
    out.try_again |= button(id("try-again"), retry, &retry_props).clicked;
    // A lost upload is retried under the same id; the player can still drop it for other audio.
    if can_retry {
        let other = failed_other_rect(inner);
        out.choose_other |= button(
            id("choose-other"),
            other,
            &props(
                "Choose other audio",
                ButtonKind::Secondary,
                ButtonSize::Medium,
                true,
            ),
        )
        .clicked;
    }
}

/// "Choose other audio" beside "Try again" on a failed card whose upload can be retried, or on
/// the row above when the three buttons do not fit one row.
fn failed_other_rect(inner: Rect) -> Rect {
    let retry = right_rect(
        inner,
        "Try again",
        ButtonKind::Primary,
        ButtonSize::Medium,
        true,
    );
    let w = button_w(
        "Choose other audio",
        ButtonKind::Secondary,
        ButtonSize::Medium,
    );
    let link = link_rect(inner, BACK_TO_RECORDING);
    if retry.x - space::S12 - w >= link.right() + space::S12 {
        Rect::new(retry.x - space::S12 - w, retry.y, w, retry.h)
    } else {
        Rect::new(
            inner.right() - w,
            retry.y - space::S12 - retry.h,
            w,
            retry.h,
        )
    }
}

/// The overline and the title of a step card.
fn step_head(inner: Rect, overline: &str, title: &str, right: f32) {
    let pal = theme();
    let w = (right - inner.x).max(0.0);
    draw_styled_ellipsized(
        overline,
        inner.x,
        inner.y,
        w,
        TextStyle::Overline,
        c(pal.text_muted),
    );
    heading(
        title,
        inner.x,
        inner.y + TextStyle::Overline.spec().line_height + space::S4,
        w,
    );
}

/// "Choose other audio" at the right of the audio card's heading.
fn other_rect(card: Rect) -> Rect {
    let inner = inner(card);
    let w = button_w(
        "Choose other audio",
        ButtonKind::Secondary,
        ButtonSize::Medium,
    );
    Rect::new(
        inner.right() - w,
        inner.y + (step_head_h() - size::CONTROL) / 2.0,
        w,
        size::CONTROL,
    )
}

fn audio_card(card: Rect, file: &str, length: &str, imported: bool, out: &mut TxOutcome) {
    let pal = theme();
    let inner = inner(card);
    let other = other_rect(card);
    step_head(
        inner,
        "Step 1 \u{b7} audio",
        READY_TITLE,
        other.x - space::S16,
    );
    out.choose_other |= button(
        id("choose-other"),
        other,
        &props(
            "Choose other audio",
            ButtonKind::Secondary,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;

    let row = Rect::new(
        inner.x,
        inner.y + step_head_h() + SECTION_GAP,
        inner.w,
        FILE_H,
    );
    draw_rounded_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        radius::CONTROL,
        c(pal.surface_raised),
    );
    let tile = Rect::new(
        row.x + space::S16,
        row.y + (row.h - FILE_TILE) / 2.0,
        FILE_TILE,
        FILE_TILE,
    );
    draw_rounded_rectangle(
        tile.x,
        tile.y,
        tile.w,
        tile.h,
        14.0,
        tone_fill(ChipTone::Info),
    );
    draw_icon(
        Icon::Music,
        tile.x + tile.w / 2.0,
        tile.y + tile.h / 2.0,
        26.0,
        tone_color(ChipTone::Info),
    );
    let label = "Under 10 minutes";
    let chip_x = row.right() - space::S16 - chip_width(label, false);
    chip(
        (chip_x, row.y + (row.h - CHIP_H) / 2.0),
        label,
        ChipTone::Success,
        false,
    );
    let tx = tile.right() + space::S16;
    let w = (chip_x - space::S16 - tx).max(0.0);
    let (name_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let top = row.y + (row.h - name_h - sub_h) / 2.0;
    draw_styled_ellipsized(file, tx, top, w, TextStyle::BodyStrong, c(pal.text));
    let sub = if imported {
        format!("Imported file \u{b7} {length}")
    } else {
        format!("Microphone \u{b7} {length}")
    };
    draw_styled_ellipsized(
        &sub,
        tx,
        top + name_h,
        w,
        TextStyle::Small,
        c(pal.text_muted),
    );
}

fn cost_card(card: Rect, cost: u32, balance: Option<u32>, out: &mut TxOutcome) {
    let pal = theme();
    let inner = inner(card);
    step_head(
        inner,
        "Step 2 \u{b7} transcribe",
        "Turn it into notes",
        inner.right(),
    );
    let minutes = |m: Option<u32>| m.map_or("\u{2026}".to_string(), |m| format!("{m} min"));
    let values = [
        ("This costs", minutes(Some(cost))),
        ("You have", minutes(balance)),
        (
            "Left after",
            minutes(balance.map(|b| b.saturating_sub(cost))),
        ),
    ];
    for (tile, (caption, value)) in stat_tiles(card).into_iter().zip(values) {
        draw_rounded_rectangle(
            tile.x,
            tile.y,
            tile.w,
            tile.h,
            radius::CONTROL,
            c(pal.surface_raised),
        );
        let (x, w) = (tile.x + STAT_PAD_X, (tile.w - 2.0 * STAT_PAD_X).max(0.0));
        draw_styled_ellipsized(
            caption,
            x,
            tile.y + STAT_PAD_Y,
            w,
            TextStyle::Caption,
            c(pal.text_muted),
        );
        draw_styled_ellipsized(
            &value,
            x,
            tile.y + STAT_PAD_Y + TextStyle::Caption.spec().line_height,
            w,
            TextStyle::H2,
            c(pal.text),
        );
    }
    let a = ready_actions(card);
    // Transcribe stays off until the balance is known, as it always did.
    out.transcribe |= button(
        id("transcribe"),
        a.go,
        &props(
            "Transcribe",
            ButtonKind::Primary,
            ButtonSize::Large,
            balance.is_some(),
        ),
    )
    .clicked;
    let line = TextStyle::Small.spec().line_height;
    draw_styled_ellipsized(
        COST_NOTE,
        a.note.x,
        a.note.y + (a.note.h - line) / 2.0,
        a.note.w,
        TextStyle::Small,
        c(pal.text_muted),
    );
    out.back |= button(
        id("back-to-recording"),
        a.back,
        &props(
            BACK_TO_RECORDING,
            ButtonKind::Link,
            ButtonSize::Medium,
            true,
        ),
    )
    .clicked;
}

fn how_card(card: Rect) {
    let pal = theme();
    paint_card(card, true);
    let inner = card.inset(space::CARD_PAD);
    let mut y = heading(HOW_TITLE, inner.x, inner.y, inner.w) + SECTION_GAP;
    let text_x = inner.x + STEP_NUMBER + space::S16;
    for (i, (title, desc)) in STEPS.iter().enumerate() {
        let (lines, h) = step_lines(desc, step_text_w(card));
        let (cx, cy) = (inner.x + STEP_NUMBER / 2.0, y + STEP_NUMBER / 2.0);
        draw_circle(cx, cy, STEP_NUMBER / 2.0, c(pal.surface_raised));
        let n = (i + 1).to_string();
        let top = cy - TextStyle::BodyStrong.spec().line_height / 2.0;
        draw_styled(
            &n,
            cx - text_width(&n, TextStyle::BodyStrong) / 2.0,
            top,
            TextStyle::BodyStrong,
            c(pal.text),
        );
        draw_styled_ellipsized(
            title,
            text_x,
            y,
            (inner.right() - text_x).max(0.0),
            TextStyle::BodyStrong,
            c(pal.text),
        );
        let line = TextStyle::Small.spec().line_height;
        for (k, l) in lines.iter().enumerate() {
            draw_styled(
                l,
                text_x,
                y + TextStyle::BodyStrong.spec().line_height + k as f32 * line,
                TextStyle::Small,
                c(pal.text_muted),
            );
        }
        y += h + STEP_GAP;
    }
}

/// The pack rows that fit in the packs card, top to bottom.
pub fn pack_rects(card: Rect, count: usize) -> Vec<Rect> {
    let inner = card.inset(space::CARD_PAD);
    let top = inner.y + packs_head_h(inner.w) + PACK_GAP;
    let foot_h = foot_lines(inner.w) as f32 * TextStyle::Caption.spec().line_height;
    let room = (inner.bottom() - foot_h - space::S12 - top).max(0.0);
    let fit = ((room + PACK_GAP) / (ROW_H + PACK_GAP)).floor() as usize;
    (0..count.min(fit))
        .map(|i| Rect::new(inner.x, top + i as f32 * (ROW_H + PACK_GAP), inner.w, ROW_H))
        .collect()
}

/// The note goes under "Buy minutes" when the two do not fit side by side.
fn note_stacked(w: f32) -> bool {
    text_width(PACKS_TITLE, TextStyle::H2) + space::S12 + text_width(PACKS_NOTE, TextStyle::Caption)
        > w
}

fn packs_head_h(w: f32) -> f32 {
    TextStyle::H2.spec().line_height
        + if note_stacked(w) {
            TextStyle::Caption.spec().line_height
        } else {
            0.0
        }
}

fn foot_lines(w: f32) -> usize {
    wrap_lines(PACKS_FOOT, TextStyle::Caption, w, None).len()
}

fn packs_card(card: Rect, packs: &[Pack], out: &mut TxOutcome) {
    let pal = theme();
    paint_card(card, true);
    let inner = card.inset(space::CARD_PAD);
    let note_w = text_width(PACKS_NOTE, TextStyle::Caption);
    let cap = TextStyle::Caption.spec().line_height;
    if note_stacked(inner.w) {
        heading(PACKS_TITLE, inner.x, inner.y, inner.w);
        draw_styled_ellipsized(
            PACKS_NOTE,
            inner.x,
            inner.y + TextStyle::H2.spec().line_height,
            inner.w,
            TextStyle::Caption,
            c(pal.text_muted),
        );
    } else {
        heading(
            PACKS_TITLE,
            inner.x,
            inner.y,
            (inner.w - note_w - space::S12).max(0.0),
        );
        draw_styled(
            PACKS_NOTE,
            inner.right() - note_w,
            inner.y + (TextStyle::H2.spec().line_height - cap) / 2.0 + 2.0,
            TextStyle::Caption,
            c(pal.text_muted),
        );
    }
    let rects = pack_rects(card, packs.len());
    if packs.is_empty() {
        let top = inner.y + packs_head_h(inner.w) + PACK_GAP;
        draw_styled_ellipsized(
            NO_PACKS,
            inner.x,
            top + (ROW_H - TextStyle::Body.spec().line_height) / 2.0,
            inner.w,
            TextStyle::Body,
            c(pal.text_muted),
        );
    }
    for (i, (rect, pack)) in rects.into_iter().zip(packs).enumerate() {
        let title = format!("{} min", pack.minutes);
        let row = ListRowProps {
            leading: Leading::None,
            title: &title,
            trailing: Some(&pack.price_label),
            ..ListRowProps::default()
        };
        if list_row(id("pack").with(i), rect, &row).clicked {
            out.pack = Some(pack.id.clone());
        }
    }
    let lines = wrap_lines(PACKS_FOOT, TextStyle::Caption, inner.w, None);
    let top = inner.bottom() - lines.len() as f32 * cap;
    for (i, l) in lines.iter().enumerate() {
        draw_styled(
            l,
            inner.x,
            top + i as f32 * cap,
            TextStyle::Caption,
            c(pal.text_muted),
        );
    }
}

#[cfg(test)]
mod tests {
    use neothesia_core::design::studio::ThemeKind;

    use super::*;
    use crate::scene::create::editor::tests::{content, headless};
    use crate::ui::kit::testing::{frame, press, release};

    fn packs(n: usize) -> Vec<Pack> {
        [
            (30, "\u{20ac}3.00"),
            (120, "\u{20ac}10.00"),
            (300, "\u{20ac}22.00"),
            (600, "\u{20ac}40.00"),
            (900, "\u{20ac}55.00"),
            (1200, "\u{20ac}70.00"),
        ]
        .iter()
        .take(n)
        .map(|(m, p)| Pack {
            id: format!("pack-{m}"),
            minutes: *m,
            price_label: p.to_string(),
        })
        .collect()
    }

    fn props_for<'a>(card: &'a TxCard, packs: &'a [Pack]) -> TxProps<'a> {
        TxProps {
            card,
            unavailable: false,
            balance: Some(42),
            packs,
            packs_open: false,
            file: "nocturne-practice.flac",
            imported: true,
            can_cancel: true,
            can_retry: false,
        }
    }

    pub(crate) fn cards() -> Vec<(&'static str, TxCard)> {
        vec![
            ("idle", TxCard::Idle { mic: true }),
            ("idle, no mic", TxCard::Idle { mic: false }),
            (
                "recording",
                TxCard::Recording {
                    clock: "1:42".to_string(),
                    level: 0.6,
                },
            ),
            (
                "uploading",
                TxCard::Busy {
                    headline: "Uploading\u{2026}".to_string(),
                },
            ),
            (
                "checking",
                TxCard::Busy {
                    headline: "Checking your transcription\u{2026}".to_string(),
                },
            ),
            ("waiting", TxCard::Waiting { ahead: 2 }),
            ("running", TxCard::Running { pct: 64 }),
            (
                "ready",
                TxCard::Ready {
                    file: "nocturne-practice.flac".to_string(),
                    length: "3:12".to_string(),
                    cost: 4,
                    balance: Some(42),
                },
            ),
            (
                "ready, no balance",
                TxCard::Ready {
                    file: "Recording".to_string(),
                    length: "3:12".to_string(),
                    cost: 4,
                    balance: None,
                },
            ),
            ("not enough", TxCard::NotEnough { cost: 4, have: 2 }),
            ("need account", TxCard::NeedAccount),
            (
                "failed",
                TxCard::Failed {
                    message: "No notes were found in the audio".to_string(),
                    refunded: true,
                },
            ),
            (
                "failed, long",
                TxCard::Failed {
                    message: "Could not reach the server ".repeat(8),
                    refunded: false,
                },
            ),
        ]
    }

    /// The text of every label drawn in `shapes`.
    fn texts(shapes: &[egui::epaint::ClippedShape]) -> Vec<String> {
        fn walk(shape: &egui::epaint::Shape, out: &mut Vec<String>) {
            match shape {
                egui::epaint::Shape::Text(t) => out.push(t.galley.text().to_string()),
                egui::epaint::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        shapes.iter().for_each(|s| walk(&s.shape, &mut out));
        out
    }

    fn drawn(p: &TxProps, kind: ThemeKind, window: f32) -> Vec<String> {
        texts(&headless(window, kind, || {
            draw(p, content(window));
        }))
    }

    fn has(texts: &[String], wanted: &str) -> bool {
        texts
            .iter()
            .any(|t| t.to_lowercase().contains(&wanted.to_lowercase()))
    }

    fn mid(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    /// Click `r` on a fresh page.
    fn click(p: &TxProps, r: Rect, window: f32) -> TxOutcome {
        crate::ui::kit::reset();
        let (x, y) = mid(r);
        let mut out = TxOutcome::default();
        frame(press(x, y), || out = draw(p, content(window)));
        frame(release(x, y), || out = draw(p, content(window)));
        crate::ui::kit::reset();
        out
    }

    /// At every text size the page's text stays inside its cards and the app's own copy is whole.
    #[test]
    fn the_page_text_stays_inside_its_cards_at_every_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_crossing, texts_cut, texts_overlapping,
        };
        let list = packs(6);
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for (name, card) in cards().into_iter().filter(|(n, _)| *n != "failed, long") {
                    for (open, balance, buyable) in [
                        (false, Some(42), true),
                        (true, Some(2), true),
                        (false, None, false),
                    ] {
                        let p = TxProps {
                            packs_open: open,
                            balance,
                            can_retry: true,
                            packs: if buyable { &list } else { &[] },
                            ..props_for(&card, &list)
                        };
                        let mut boxes = Vec::new();
                        let texts = drawn_at_scale(pct, || {
                            let lay = tx_layout(content(w), p.balance, buyable, open);
                            boxes = vec![("left", lay.left), ("how", lay.how)];
                            if let Some(r) = lay.packs {
                                boxes.push(("packs", r));
                            }
                            draw(&p, content(w));
                        });
                        // The audio file's name is the player's.
                        // A lone "…" stands for a balance that is not known yet.
                        let cut: Vec<String> = texts_cut(&texts, &["nocturne-practice.flac"])
                            .into_iter()
                            .filter(|t| !t.starts_with("\"\u{2026}\""))
                            .collect();
                        for t in texts_crossing(&texts, &boxes)
                            .into_iter()
                            .chain(cut)
                            .chain(texts_overlapping(&texts))
                        {
                            problems.push(format!(
                                "{name} (packs {open}, balance {balance:?}) at {pct}% and {w}: {t}"
                            ));
                        }
                    }
                }
            }
        }
        assert_no_problems("Transcribe", problems);
    }

    #[test]
    fn each_card_draws_its_headline_and_its_primary_action() {
        let none: Vec<Pack> = Vec::new();
        for (card, headline, action) in [
            (TxCard::Idle { mic: true }, "Add audio", "Record"),
            (
                TxCard::Recording {
                    clock: "1:42".to_string(),
                    level: 0.5,
                },
                "Recording 1:42",
                "Stop",
            ),
            (
                TxCard::Busy {
                    headline: "Uploading\u{2026}".to_string(),
                },
                "Uploading\u{2026}",
                NO_CANCEL,
            ),
            (
                TxCard::Waiting { ahead: 2 },
                "Waiting \u{2014} 2 ahead of you",
                "Cancel",
            ),
            (
                TxCard::Running { pct: 64 },
                "Transcribing \u{2014} 64 %",
                "Cancel",
            ),
            (
                TxCard::Ready {
                    file: "a.flac".to_string(),
                    length: "3:12".to_string(),
                    cost: 4,
                    balance: Some(42),
                },
                "Your audio is ready",
                "Transcribe",
            ),
            (
                TxCard::NotEnough { cost: 4, have: 2 },
                "Not enough minutes",
                "Buy minutes",
            ),
            (TxCard::NeedAccount, NEED_ACCOUNT, "Choose a nickname"),
            (
                TxCard::Failed {
                    message: "No notes were found in the audio".to_string(),
                    refunded: true,
                },
                "No notes were found in the audio",
                "Try again",
            ),
        ] {
            let p = TxProps {
                can_cancel: action != NO_CANCEL,
                ..props_for(&card, &none)
            };
            let t = drawn(&p, ThemeKind::Light, 1920.0);
            assert!(has(&t, headline), "{headline}: {t:?}");
            assert!(has(&t, action), "{action}: {t:?}");
            assert!(
                has(&t, "Create") && has(&t, "Transcribe audio") && has(&t, "How it works"),
                "the page chrome: {t:?}"
            );
        }
        let failed = TxCard::Failed {
            message: "x".to_string(),
            refunded: true,
        };
        assert!(has(
            &drawn(&props_for(&failed, &none), ThemeKind::Dark, 1920.0),
            REFUNDED
        ));
        let ready = TxCard::Ready {
            file: "a.flac".to_string(),
            length: "3:12".to_string(),
            cost: 4,
            balance: Some(42),
        };
        let t = drawn(&props_for(&ready, &none), ThemeKind::Light, 1920.0);
        for wanted in [
            "This costs",
            "4 min",
            "You have",
            "42 min",
            "Left after",
            "38 min",
            COST_NOTE,
            BACK_TO_RECORDING,
            "Choose other audio",
            "Imported file \u{b7} 3:12",
        ] {
            assert!(has(&t, wanted), "{wanted}: {t:?}");
        }
    }

    #[test]
    fn every_primary_action_reports_its_click() {
        let none: Vec<Pack> = Vec::new();
        let window = 1920.0;
        let lay = |p: &TxProps| tx_layout(content(window), p.balance, true, false);
        let run = |card: &TxCard, pick: &dyn Fn(Rect) -> Rect| {
            let p = props_for(card, &none);
            click(&p, pick(inner(lay(&p).left)), window)
        };
        assert!(
            run(&TxCard::Idle { mic: true }, &|i| left_rect(
                i,
                "Record",
                ButtonKind::Primary,
                ButtonSize::Large,
                size::CONTROL + space::S12
            ))
            .record
        );
        assert!(
            run(&TxCard::Idle { mic: true }, &|i| {
                let r = left_rect(
                    i,
                    "Record",
                    ButtonKind::Primary,
                    ButtonSize::Large,
                    size::CONTROL + space::S12,
                );
                Rect::new(
                    r.right() + space::S12,
                    r.y,
                    button_w("Import file", ButtonKind::Secondary, ButtonSize::Large),
                    r.h,
                )
            })
            .import
        );
        assert!(
            run(&TxCard::Idle { mic: true }, &|i| link_rect(
                i,
                BACK_TO_RECORDING
            ))
            .back
        );
        // Without a microphone Record is off, Import still works.
        assert!(
            !run(&TxCard::Idle { mic: false }, &|i| left_rect(
                i,
                "Record",
                ButtonKind::Primary,
                ButtonSize::Large,
                size::CONTROL + space::S12
            ))
            .record
        );
        let recording = TxCard::Recording {
            clock: "0:05".to_string(),
            level: 0.0,
        };
        assert!(run(&recording, &|i| stop_rect(i)).stop);
        let cancel =
            |i: Rect| left_rect(i, "Cancel", ButtonKind::Secondary, ButtonSize::Large, 0.0);
        for card in [
            TxCard::Waiting { ahead: 1 },
            TxCard::Running { pct: 10 },
            TxCard::Busy {
                headline: "Checking your transcription\u{2026}".to_string(),
            },
        ] {
            assert!(run(&card, &cancel).cancel, "{card:?}");
        }
        let uploading = TxCard::Busy {
            headline: "Uploading\u{2026}".to_string(),
        };
        let p = TxProps {
            can_cancel: false,
            ..props_for(&uploading, &none)
        };
        assert!(
            !click(&p, cancel(inner(lay(&p).left)), window).cancel,
            "Uploading has no Cancel"
        );
        assert!(
            !{
                let p = TxProps {
                    can_cancel: false,
                    ..props_for(&TxCard::Running { pct: 10 }, &none)
                };
                click(&p, cancel(inner(lay(&p).left)), window)
            }
            .cancel
        );
        assert!(
            run(&TxCard::NotEnough { cost: 4, have: 2 }, &|i| right_rect(
                i,
                PACKS_TITLE,
                ButtonKind::Primary,
                ButtonSize::Medium,
                false
            ))
            .open_packs
        );
        assert!(
            run(&TxCard::NotEnough { cost: 4, have: 2 }, &|i| link_rect(
                i,
                "Choose other audio"
            ))
            .choose_other
        );
        assert!(
            run(&TxCard::NeedAccount, &|i| right_rect(
                i,
                "Choose a nickname",
                ButtonKind::Primary,
                ButtonSize::Medium,
                false
            ))
            .choose_nickname
        );
        let failed = TxCard::Failed {
            message: "x".to_string(),
            refunded: false,
        };
        assert!(
            run(&failed, &|i| right_rect(
                i,
                "Try again",
                ButtonKind::Primary,
                ButtonSize::Medium,
                true
            ))
            .try_again
        );
        assert!(run(&failed, &|i| link_rect(i, BACK_TO_RECORDING)).back);

        // The ready audio: Choose other audio, Transcribe (only with a known balance) and the link.
        let ready = TxCard::Ready {
            file: "a.flac".to_string(),
            length: "3:12".to_string(),
            cost: 4,
            balance: Some(42),
        };
        let p = props_for(&ready, &none);
        let (first, second) = ready_cards(lay(&p).left);
        assert!(click(&p, other_rect(first), window).choose_other);
        assert!(click(&p, ready_actions(second).go, window).transcribe);
        assert!(click(&p, ready_actions(second).back, window).back);
        let unknown = TxCard::Ready {
            file: "a.flac".to_string(),
            length: "3:12".to_string(),
            cost: 4,
            balance: None,
        };
        let p = props_for(&unknown, &none);
        assert!(
            !click(&p, ready_actions(second).go, window).transcribe,
            "off until the balance is known"
        );
        assert!(click(&p, ready_actions(second).back, window).back);
    }

    #[test]
    fn a_failed_upload_that_can_be_retried_can_still_pick_other_audio() {
        let failed = TxCard::Failed {
            message: "Could not reach the server".to_string(),
            refunded: false,
        };
        let none: Vec<Pack> = Vec::new();
        for window in [1920.0, 1440.0] {
            let retryable = TxProps {
                can_retry: true,
                ..props_for(&failed, &none)
            };
            let inner = inner(tx_layout(content(window), Some(42), true, false).left);
            let other = failed_other_rect(inner);
            let retry = right_rect(
                inner,
                "Try again",
                ButtonKind::Primary,
                ButtonSize::Medium,
                true,
            );
            let link = link_rect(inner, BACK_TO_RECORDING);
            assert!(
                link.right() <= other.x && other.right() <= retry.x,
                "{window}: the three buttons sit apart"
            );
            assert!(has(
                &drawn(&retryable, ThemeKind::Light, window),
                "Choose other audio"
            ));
            assert!(click(&retryable, other, window).choose_other, "{window}");
            assert!(click(&retryable, retry, window).try_again, "{window}");
            // Otherwise "Try again" already returns to the audio choice: no second button.
            let plain = props_for(&failed, &none);
            assert!(!has(
                &drawn(&plain, ThemeKind::Light, window),
                "Choose other audio"
            ));
            assert!(!click(&plain, other, window).choose_other, "{window}");
        }
    }

    #[test]
    fn buy_minutes_toggles_the_packs_and_a_pack_click_names_its_id() {
        let card = TxCard::Idle { mic: true };
        let list = packs(3);
        let closed = props_for(&card, &list);
        let lay = tx_layout(content(1920.0), Some(42), true, false);
        assert!(lay.packs.is_none());
        assert!(click(&closed, lay.buy.unwrap(), 1920.0).toggle_packs);

        let open = TxProps {
            packs_open: true,
            ..props_for(&card, &list)
        };
        let lay = tx_layout(content(1920.0), Some(42), true, true);
        let card_rect = lay.packs.expect("the packs card shows when open");
        assert!(lay.how.bottom() + space::CARD_GAP <= card_rect.y + 0.01);
        let rows = pack_rects(card_rect, list.len());
        assert_eq!(rows.len(), 3);
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(
                click(&open, *r, 1920.0).pack,
                Some(list[i].id.clone()),
                "row {i}"
            );
        }
        let t = drawn(&open, ThemeKind::Light, 1920.0);
        for wanted in [
            "30 min",
            "\u{20ac}3.00",
            "120 min",
            "\u{20ac}10.00",
            "300 min",
            "\u{20ac}22.00",
            PACKS_NOTE,
            "The checkout opens in your browser.",
        ] {
            assert!(has(&t, wanted), "{wanted}: {t:?}");
        }
        // No packs: one sentence, no rows.
        let empty = TxProps {
            packs_open: true,
            ..props_for(&card, &[])
        };
        assert!(has(&drawn(&empty, ThemeKind::Light, 1920.0), NO_PACKS));
        assert!(pack_rects(card_rect, 0).is_empty());
    }

    #[test]
    fn the_balance_pill_shows_once_the_balance_is_known() {
        let card = TxCard::Idle { mic: true };
        let known = props_for(&card, &[]);
        assert!(has(
            &drawn(&known, ThemeKind::Light, 1920.0),
            "Balance: 42 min"
        ));
        let unknown = TxProps {
            balance: None,
            ..props_for(&card, &[])
        };
        assert!(!has(&drawn(&unknown, ThemeKind::Light, 1920.0), "Balance:"));
        assert!(tx_layout(content(1920.0), None, true, false).pill.is_none());
    }

    #[test]
    fn an_unavailable_server_shows_one_message_and_a_way_back() {
        let card = TxCard::Idle { mic: true };
        let p = TxProps {
            unavailable: true,
            ..props_for(&card, &[])
        };
        assert!(has(&drawn(&p, ThemeKind::Dark, 1920.0), UNAVAILABLE));
        let lay = tx_layout(content(1920.0), None, false, false);
        assert!(lay.buy.is_none() && lay.pill.is_none() && lay.packs.is_none());
        let (back, _) = crate::ui::kit::display::empty_button_rects(
            lay.left,
            UNAVAILABLE,
            "",
            None,
            Some(BACK_TO_RECORDING),
        );
        assert!(click(&p, back, 1920.0).back);
    }

    #[test]
    fn the_page_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for window in [1920.0, 1440.0] {
                for open in [false, true] {
                    for list in [packs(0), packs(3), packs(6)] {
                        for (name, card) in cards() {
                            let p = TxProps {
                                packs_open: open,
                                ..props_for(&card, &list)
                            };
                            let shapes = headless(window, kind, || {
                                draw(&p, content(window));
                            });
                            assert!(
                                shapes.len() > 40,
                                "{name} {kind:?} {window}: {} shapes",
                                shapes.len()
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn the_cards_stay_inside_the_content_and_apart() {
        for window in [1920.0, 1440.0] {
            let c = content(window);
            for (balance, open) in [(None, false), (Some(42), false), (Some(42), true)] {
                let lay = tx_layout(c, balance, true, open);
                for r in [lay.back, lay.left, lay.right, lay.how]
                    .into_iter()
                    .chain(lay.buy)
                    .chain(lay.packs)
                {
                    assert!(
                        r.x >= c.x && r.right() <= c.right() + 0.01,
                        "{window}: {r:?}"
                    );
                    assert!(
                        r.y >= 0.0 && r.bottom() <= c.bottom() + 0.01,
                        "{window}: {r:?}"
                    );
                }
                assert!(lay.left.right() + space::CARD_GAP <= lay.right.x + 0.01);
                assert!(
                    lay.back.right() <= lay.title.x
                        && lay.title.right()
                            <= lay.buy.map_or(c.right(), |b| lay.pill.map_or(b.x, |p| p.0)) + 0.01
                );
                assert!(lay.back.bottom() <= lay.left.y);
                if let Some(p) = lay.packs {
                    assert!(
                        lay.how.bottom() + space::CARD_GAP <= p.y + 0.01
                            && p.bottom() <= lay.right.bottom() + 0.01
                    );
                    for row in pack_rects(p, 6) {
                        assert!(
                            row.bottom() <= p.bottom() - space::CARD_PAD + 0.01 && row.h >= 44.0
                        );
                    }
                }
                // Every button is at least 44 px high and wide.
                let (first, second) = ready_cards(lay.left);
                assert!(
                    first.bottom() + space::CARD_GAP <= second.y + 0.01
                        && second.bottom() <= lay.left.bottom() + 0.01
                );
                let a = ready_actions(second);
                for r in [a.go, a.back, other_rect(first)] {
                    assert!(r.h >= 44.0 && r.w >= 44.0, "{r:?}");
                    assert!(
                        r.x >= second.x
                            && r.right() <= second.right()
                            && r.bottom() <= second.bottom(),
                        "{window}: {r:?}"
                    );
                }
                assert!(a.go.right() <= a.note.x + 0.01);
                for t in stat_tiles(second) {
                    assert!(
                        t.x >= second.x && t.right() <= second.right() && t.bottom() <= a.go.y,
                        "{window}: {t:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn at_1440_the_link_drops_under_the_button_when_the_row_is_full() {
        let wide = ready_actions(Rect::new(0.0, 0.0, 1000.0, 600.0));
        assert_eq!(
            wide.go.y,
            wide.back.y - (size::CONTROL_PRIMARY - size::CONTROL),
            "one row at 1920"
        );
        let narrow = ready_actions(Rect::new(0.0, 0.0, 500.0, 600.0));
        assert!(
            narrow.back.y >= narrow.go.bottom(),
            "two rows when the three do not fit"
        );
        assert_eq!(
            narrow.back.x,
            inner(Rect::new(0.0, 0.0, 500.0, 600.0)).x - LINK_BLEED
        );
    }

    #[test]
    fn long_text_is_cut_not_overflowed() {
        let long = "n".repeat(120);
        let ready = TxCard::Ready {
            file: long.clone(),
            length: "9:59".to_string(),
            cost: 10,
            balance: Some(0),
        };
        let running = TxCard::Running { pct: 3 };
        let list = packs(3);
        for window in [1920.0, 1440.0] {
            for card in [&ready, &running] {
                let p = TxProps {
                    file: &long,
                    ..props_for(card, &list)
                };
                let t = drawn(&p, ThemeKind::Light, window);
                assert!(
                    t.iter().all(|s| s.chars().count() < 100),
                    "{window}: a 120-character name is cut"
                );
            }
        }
    }

    #[test]
    fn the_copy_follows_the_mockups() {
        assert_eq!(NEED_ACCOUNT, "An account is needed to transcribe");
        assert_eq!(
            IDLE_BODY,
            "Record piano with the microphone, or import MP3, WAV, FLAC or OGG (up to 10 minutes)"
        );
        assert_eq!(COST_NOTE, "Your minutes come back if it fails.");
        assert_eq!(NO_PACKS, "No packs are for sale here");
        assert_eq!(
            UNAVAILABLE,
            "AI transcription isn't available on this server"
        );
        assert_eq!(REFUNDED, "Your minutes were given back");
    }

    // ------------------------------------------------------------ snapshots

    fn render_png(p: &TxProps, kind: ThemeKind, window: f32) -> image::RgbaImage {
        use crate::gfx;
        use crate::ui::kit::input::FrameInput;
        crate::ui::kit::reset();
        let shell = crate::ui::shell::shell_layout(window);
        let device = crate::ui::shell::DeviceStatus {
            name: "Digital Piano".into(),
            detail: "USB MIDI \u{b7} ready".into(),
            connected: true,
        };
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
                    draw(p, shell.content);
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

    /// `CREATE_PNG_DIR=design/studio-stage/4 cargo test -p neothesia write_create_transcribe_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_create_transcribe_pngs() {
        let out = std::env::var_os("CREATE_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set CREATE_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let list = packs(3);
        let ready = TxCard::Ready {
            file: "nocturne-practice.flac".to_string(),
            length: "3:12".to_string(),
            cost: 4,
            balance: Some(42),
        };
        let p = TxProps {
            packs_open: true,
            ..props_for(&ready, &list)
        };
        render_png(&p, ThemeKind::Light, 1920.0)
            .save(out.join("transcribe-light.png"))
            .unwrap();
        let running = TxCard::Running { pct: 64 };
        render_png(&props_for(&running, &list), ThemeKind::Dark, 1920.0)
            .save(out.join("transcribe-running-dark.png"))
            .unwrap();
        let failed = TxCard::Failed {
            message: "No notes were found in the audio".to_string(),
            refunded: true,
        };
        render_png(&props_for(&failed, &list), ThemeKind::Dark, 1920.0)
            .save(out.join("transcribe-failed-dark.png"))
            .unwrap();
    }
}
