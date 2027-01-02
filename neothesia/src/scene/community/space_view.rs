//! Drawing of the My space tab and its two dialogs. Pure of `Context`: it reads
//! [`SpaceState`] and says what the player chose.

use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, size, space};

use super::space::{
    Dialog, SPACE_SUBTITLE, SpaceState, Status, count_line, device_line, full_view, matching,
    pack_label, rows,
};
use crate::gfx::{
    Color, draw_rounded_rectangle, draw_styled, draw_styled_ellipsized, text_width, wrap_lines,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp,
};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::{ChipTone, empty_state, paint_card, skeleton_row, tone_color};
use crate::ui::kit::form::{FormModal, form_modal, form_modal_rect};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::overlay::{DialogSpec, MenuItem, MenuSpec, OverlayResult, Overlays};
use crate::ui::kit::progress::spinner;
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_width};
use crate::ui::kit::text_input::search_field;
use crate::ui::layout::Rect;
use crate::ui::shell::content_rect;
use crate::ui::theme::{c, theme};

const ASIDE_W: f32 = 440.0;
const PAD: f32 = space::CARD_PAD;
const GAP: f32 = space::S20;
const ROW_MIN_H: f32 = 80.0;
const ROW_GAP: f32 = 10.0;
const ROW_PAD: f32 = space::S20;
const TILE: f32 = 48.0;
const BAR_H: f32 = 10.0;
const BUTTON_H: f32 = size::CONTROL;
const SEGMENTS: [&str; 2] = ["My files", "From the catalogue"];
const SCROLL_GUTTER: f32 = 14.0;

fn on_this_computer() -> &'static str {
    crate::wording::here("On this computer", "In this browser")
}
const DOWNLOADING: &str = "Downloading\u{2026}";
fn foot_note() -> &'static str {
    crate::wording::here(
        "Songs that are not on this computer yet download when you play them.",
        "Songs that are not in this browser yet download when you play them.",
    )
}
fn foot_offline() -> &'static str {
    crate::wording::here(
        "You are offline. Songs on this computer still play.",
        "You are offline. Songs in this browser still play.",
    )
}
const SYNC_TITLE: &str = "Keep my profile and progress in sync";
const SYNC_BODY: &str =
    "Your profile, progress and preferences are sent. Songs are sent only when you add them.";
fn signed_out_title() -> &'static str {
    crate::wording::here(
        "No account on this computer yet",
        "No account in this browser yet",
    )
}
const SIGNED_OUT_BODY: &str = "Create an account to keep your profile, progress and songs, \
     or get your space back if you already have one.";

/// What the player chose on the tab or in its dialogs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpaceAction {
    /// "From the catalogue" (true) or "My files".
    Segment(bool),
    Add,
    /// A click on a row.
    Open(String),
    Download(String),
    /// "Remove" on a row: ask first.
    AskRemove(String),
    /// The player confirmed.
    Remove(String),
    /// Leaves the rows with "Remove" buttons.
    Done,
    TurnOn,
    CreateAccount,
    GetSpaceBack,
    LinkDevice,
    Retry,
    BuyPlaces,
    Choose,
    NotNow,
    BuyCredits,
    Pack(String),
    /// A song of the picker, by its index there.
    Pick(usize),
    ChooseFile,
    CloseDialog,
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("community-space").with(name)
}

fn line(style: TextStyle) -> f32 {
    style.spec().line_height
}

fn props(label: &str, kind: ButtonKind) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

/// A button whose right edge is `right` and middle `mid`; returns its rect.
fn right_button(right: f32, mid: f32, p: &ButtonProps) -> Rect {
    let w = button_width(p);
    Rect::new(right - w, mid - BUTTON_H / 2.0, w, BUTTON_H)
}

/// Title over a muted line, centred on `mid`.
fn two_lines(x: f32, mid: f32, w: f32, title: &str, sub: &str) {
    let p = theme();
    let y = mid - (line(TextStyle::BodyStrong) + line(TextStyle::Small)) / 2.0;
    draw_styled_ellipsized(title, x, y, w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(
        sub,
        x,
        y + line(TextStyle::BodyStrong),
        w,
        TextStyle::Small,
        c(p.text_muted),
    );
}

fn row_h() -> f32 {
    ROW_MIN_H.max(line(TextStyle::BodyStrong) + line(TextStyle::Small) + 24.0)
}

fn raised(r: Rect, fill: Color) {
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, radius::CONTROL, fill);
}

// ---------------------------------------------------------------- page

/// An icon and words, right-aligned at `right` and centred on `mid`. Returns its left edge.
fn marked(right: f32, mid: f32, icon: Option<Icon>, text: &str, color: Color) -> f32 {
    let w = text_width(text, TextStyle::BodyStrong);
    let x = right - w;
    draw_styled(
        text,
        x,
        mid - line(TextStyle::BodyStrong) / 2.0,
        TextStyle::BodyStrong,
        color,
    );
    let icon_x = x - space::S8 - 10.0;
    match icon {
        Some(icon) => draw_icon(icon, icon_x, mid, 20.0, color),
        None => spinner(icon_x, mid, 20.0, ChipTone::Accent),
    }
    icon_x - 10.0
}

fn status_look(status: Status) -> (Option<Icon>, Color) {
    let p = theme();
    match status {
        Status::Saved => (Some(Icon::Check), tone_color(ChipTone::Success)),
        Status::Saving => (None, c(p.text_muted)),
        Status::Offline | Status::NotSaved => (Some(Icon::Warning), tone_color(ChipTone::Warning)),
        Status::Off => (Some(Icon::Info), c(p.text_muted)),
    }
}

/// The title, and for an account the subtitle and the status at the right.
pub(super) fn header(state: &SpaceState, h: Rect, title: &str) {
    let p = theme();
    let mut text_w = h.w;
    if let Some(status) = state.status.filter(|_| state.signed_in) {
        let (icon, color) = status_look(status);
        let left = marked(h.right(), h.y + h.h / 2.0, icon, status.header(), color);
        text_w = left - space::S16 - h.x;
    }
    draw_styled_ellipsized(title, h.x, h.y, text_w, TextStyle::H1, c(p.text));
    draw_styled_ellipsized(
        SPACE_SUBTITLE,
        h.x,
        h.y + line(TextStyle::H1) + space::S4,
        text_w,
        TextStyle::Small,
        c(p.text_muted),
    );
}

/// The tab under the tabs row, in `area`.
pub(super) fn draw(
    state: &SpaceState,
    overlays: &mut Overlays,
    menu_sha: &mut Option<String>,
    area: Rect,
) -> Option<SpaceAction> {
    let mut out = None;
    if !state.signed_in {
        paint_card(area, true);
        let r = empty_state(
            id("signed-out"),
            area,
            Icon::Profile,
            signed_out_title(),
            SIGNED_OUT_BODY,
            Some("Create an account"),
            Some("Get your space back"),
        );
        if r.primary {
            out = Some(SpaceAction::CreateAccount);
        } else if r.secondary {
            out = Some(SpaceAction::GetSpaceBack);
        }
        return out;
    }
    let aside_w = ASIDE_W.min(area.w * 0.4);
    let main = Rect::new(area.x, area.y, area.w - aside_w - space::CARD_GAP, area.h);
    let aside = Rect::new(main.right() + space::CARD_GAP, area.y, aside_w, area.h);
    let mut y = main.y;
    if state.sync_off {
        let h = sync_card(Rect::new(main.x, y, main.w, main.h), &mut out);
        y += h + space::CARD_GAP;
    }
    songs_card(
        state,
        overlays,
        menu_sha,
        Rect::new(main.x, y, main.w, (main.bottom() - y).max(0.0)),
        &mut out,
    );
    side(state, aside, &mut out);
    out
}

/// "Keep my profile and progress in sync"; returns its height.
fn sync_card(area: Rect, out: &mut Option<SpaceAction>) -> f32 {
    let p = theme();
    let on = props("Turn on", ButtonKind::Primary);
    let text_w = area.w - 3.0 * PAD - button_width(&on);
    let body = wrap_lines(SYNC_BODY, TextStyle::Small, text_w, Some(3));
    let text_h = line(TextStyle::BodyStrong) + body.len() as f32 * line(TextStyle::Small);
    let card = Rect::new(
        area.x,
        area.y,
        area.w,
        (text_h + 2.0 * space::S20).max(96.0),
    );
    paint_card(card, true);
    let mut y = card.y + (card.h - text_h) / 2.0;
    draw_styled_ellipsized(
        SYNC_TITLE,
        card.x + PAD,
        y,
        text_w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    y += line(TextStyle::BodyStrong);
    for l in &body {
        draw_styled(l, card.x + PAD, y, TextStyle::Small, c(p.text_muted));
        y += line(TextStyle::Small);
    }
    let r = right_button(card.right() - PAD, card.y + card.h / 2.0, &on);
    if button(id("turn-on"), r, &on).clicked {
        *out = Some(SpaceAction::TurnOn);
    }
    card.h
}

fn songs_card(
    state: &SpaceState,
    overlays: &mut Overlays,
    menu_sha: &mut Option<String>,
    area: Rect,
    out: &mut Option<SpaceAction>,
) {
    let p = theme();
    let Some(info) = &state.info else {
        paint_card(area, true);
        match &state.error {
            None => {
                let mut y = area.y + PAD;
                for widths in [(0.45, 0.25), (0.35, 0.2), (0.55, 0.3), (0.4, 0.25)] {
                    let row = Rect::new(area.x + PAD, y, area.w - 2.0 * PAD, row_h());
                    raised(row, c(p.surface_raised));
                    skeleton_row(row.inset_xy(space::S12, 0.0), widths);
                    y += row_h() + ROW_GAP;
                }
            }
            Some(error) => {
                let title = if state.offline {
                    "Can't reach the server"
                } else {
                    "Your space could not be read"
                };
                let body = if state.offline {
                    "Your songs are safe. They show up here when the connection is back."
                } else {
                    error.as_str()
                };
                let r = empty_state(
                    id("error"),
                    area,
                    Icon::Warning,
                    title,
                    body,
                    Some("Retry"),
                    None,
                );
                if r.primary {
                    *out = Some(SpaceAction::Retry);
                }
            }
        }
        return;
    };

    let list = rows(info, &state.local, &state.extras, state.catalogue);
    let inner_w = area.w - 2.0 * PAD;
    let note = if state.offline {
        foot_offline().to_string()
    } else if state.downloads_left > 0 {
        format!(
            "Downloading {} more {}\u{2026}",
            state.downloads_left,
            if state.downloads_left == 1 {
                "song"
            } else {
                "songs"
            }
        )
    } else {
        foot_note().to_string()
    };
    let note_lines = wrap_lines(&note, TextStyle::Small, inner_w, Some(2));
    let note_h = note_lines.len() as f32 * line(TextStyle::Small);
    let count_h = line(TextStyle::BodyStrong) + ROW_GAP + BAR_H;
    let fixed = 2.0 * PAD + BUTTON_H + GAP + count_h + GAP + space::S16 + note_h;
    let empty_h = 280.0;
    let list_h = if list.is_empty() {
        empty_h
    } else {
        list.len() as f32 * (row_h() + ROW_GAP) - ROW_GAP
    };
    let card = Rect::new(area.x, area.y, area.w, (fixed + list_h).min(area.h));
    paint_card(card, true);
    let inner = card.inset(PAD);

    // Segments and "Add a song".
    let add = if state.removing {
        props("Done", ButtonKind::Secondary)
    } else {
        ButtonProps {
            enabled: !state.offline,
            ..props("Add a song", ButtonKind::Primary)
        }
    };
    let add_r = right_button(inner.right(), inner.y + BUTTON_H / 2.0, &add);
    let seg_w = segmented_fit_width(&SEGMENTS, false).min(add_r.x - space::S16 - inner.x);
    let mut seg = usize::from(state.catalogue);
    if segmented_fit(
        id("segments"),
        Rect::new(inner.x, inner.y, seg_w, BUTTON_H),
        &SEGMENTS,
        &mut seg,
        false,
        true,
    )
    .clicked
    {
        *out = Some(SpaceAction::Segment(seg == 1));
    }
    if button(id("add"), add_r, &add).clicked {
        *out = Some(if state.removing {
            SpaceAction::Done
        } else {
            SpaceAction::Add
        });
    }

    // The count and its bar.
    let mut y = inner.y + BUTTON_H + GAP;
    let (left, right, share) = count_line(info, state.catalogue);
    let right_w = text_width(right, TextStyle::Small);
    draw_styled_ellipsized(
        &left,
        inner.x,
        y,
        inner.w - right_w - space::S16,
        TextStyle::BodyStrong,
        c(p.text),
    );
    draw_styled(
        right,
        inner.right() - right_w,
        y + (line(TextStyle::BodyStrong) - line(TextStyle::Small)) / 2.0,
        TextStyle::Small,
        c(p.text_muted),
    );
    y += line(TextStyle::BodyStrong) + ROW_GAP;
    draw_rounded_rectangle(inner.x, y, inner.w, BAR_H, BAR_H / 2.0, c(p.track));
    if share > 0.0 {
        let w = (inner.w * share).max(BAR_H);
        draw_rounded_rectangle(inner.x, y, w, BAR_H, BAR_H / 2.0, c(p.accent));
    }
    y += BAR_H + GAP;

    let view = Rect::new(
        inner.x,
        y,
        inner.w,
        (inner.bottom() - note_h - space::S16 - y).max(0.0),
    );
    if list.is_empty() {
        let (body, action) = if state.catalogue {
            ("Songs you download from the catalogue show up here.", None)
        } else {
            (
                "Add a song to keep it on every device.",
                (!state.offline).then_some("Add a song"),
            )
        };
        let r = empty_state(
            id("empty"),
            view,
            Icon::Music,
            "No songs here yet",
            body,
            action,
            None,
        );
        if r.primary {
            *out = Some(SpaceAction::Add);
        }
    } else {
        let w = if list_h > view.h {
            view.w - SCROLL_GUTTER
        } else {
            view.w
        };
        let scroll_id = id(if state.catalogue { "catalogue" } else { "mine" });
        scroll_area_on(scroll_id, view, list_h, p.surface, |content| {
            for (i, row) in list.iter().enumerate() {
                let rect = Rect::new(
                    content.x,
                    content.y + i as f32 * (row_h() + ROW_GAP),
                    w,
                    row_h(),
                );
                // Rows out of view are not drawn (a space holds up to 1000 songs).
                if rect.bottom() < view.y - row_h() || rect.y > view.bottom() + row_h() {
                    continue;
                }
                song_row(state, overlays, menu_sha, row, rect, out);
            }
        });
    }
    let mut ny = inner.bottom() - note_h;
    for l in &note_lines {
        draw_styled(l, inner.x, ny, TextStyle::Small, c(p.text_muted));
        ny += line(TextStyle::Small);
    }
}

fn song_row(
    state: &SpaceState,
    overlays: &mut Overlays,
    menu_sha: &mut Option<String>,
    row: &super::space::SongRow,
    rect: Rect,
    out: &mut Option<SpaceAction>,
) {
    let p = theme();
    let row_id = id("row").with(row.sha.as_str());
    let mid = rect.y + rect.h / 2.0;
    let busy = state.busy.as_deref() == Some(row.sha.as_str());
    let download = props("Download", ButtonKind::Secondary);
    let remove = props("Remove", ButtonKind::DangerOutline);
    // What sits at the right of the row, and where its left edge is.
    let more = Rect::new(
        rect.right() - ROW_PAD - size::HIT_MIN,
        mid - size::HIT_MIN / 2.0,
        size::HIT_MIN,
        size::HIT_MIN,
    );
    let right = if state.removing {
        rect.right() - ROW_PAD
    } else {
        more.x - space::S12
    };
    let status_w = if state.removing {
        button_width(&remove)
    } else if busy {
        text_width(DOWNLOADING, TextStyle::BodyStrong) + space::S8 + 20.0
    } else if row.here {
        text_width(on_this_computer(), TextStyle::BodyStrong) + space::S8 + 20.0
    } else {
        button_width(&download)
    };
    let left_of_status = right - status_w;
    let hit = Rect::new(
        rect.x,
        rect.y,
        (left_of_status - space::S8 - rect.x).max(0.0),
        rect.h,
    );
    let opens = !state.removing && (row.here || (!state.offline && state.busy.is_none()));
    let res = interact(row_id, hit, opens, true);
    raised(
        rect,
        lerp(c(p.surface_raised), c(p.surface_hover), res.visual.hover),
    );
    let tile = Rect::new(rect.x + ROW_PAD, mid - TILE / 2.0, TILE, TILE);
    raised(tile, c(NOTE_PALETTE[row.color % NOTE_PALETTE.len()]));
    draw_icon(Icon::Music, tile.x + TILE / 2.0, mid, 24.0, c(p.on_accent));
    let tx = tile.right() + space::S16;
    two_lines(
        tx,
        mid,
        (left_of_status - space::S16 - tx).max(0.0),
        &row.title,
        &row.line,
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    if res.clicked {
        *out = Some(SpaceAction::Open(row.sha.clone()));
    }

    if state.removing {
        let b = ButtonProps {
            enabled: !state.offline,
            ..remove
        };
        if button(row_id.with("remove"), right_button(right, mid, &b), &b).clicked {
            *out = Some(SpaceAction::AskRemove(row.sha.clone()));
        }
        return;
    }
    if busy {
        marked(right, mid, None, DOWNLOADING, c(p.text_muted));
    } else if row.here {
        marked(
            right,
            mid,
            Some(Icon::Check),
            on_this_computer(),
            tone_color(ChipTone::Success),
        );
    } else {
        let b = ButtonProps {
            enabled: !state.offline && state.busy.is_none(),
            ..download
        };
        if button(row_id.with("download"), right_button(right, mid, &b), &b).clicked {
            *out = Some(SpaceAction::Download(row.sha.clone()));
        }
    }
    if icon_button(
        row_id.with("more"),
        more,
        Icon::More,
        "More actions",
        ButtonKind::Ghost,
        !state.offline,
    )
    .clicked
    {
        *menu_sha = Some(row.sha.clone());
        overlays.open_menu(MenuSpec {
            anchor: more,
            items: vec![MenuItem::new("Remove from my space")],
        });
    }
}

/// The "Profile and progress" and "My devices" cards.
fn side(state: &SpaceState, area: Rect, out: &mut Option<SpaceAction>) {
    let p = theme();
    let inner_w = area.w - 2.0 * PAD;
    let title_h = line(TextStyle::H2);
    let lines = state.progress.lines();
    let item = line(TextStyle::Body);
    let h = 2.0 * PAD + title_h + GAP + lines.len() as f32 * (item + space::S12) - space::S12
        + GAP
        + line(TextStyle::BodyStrong);
    let card = Rect::new(area.x, area.y, area.w, h);
    paint_card(card, true);
    let x = card.x + PAD;
    let mut y = card.y + PAD;
    draw_styled_ellipsized(
        "Profile and progress",
        x,
        y,
        inner_w,
        TextStyle::H2,
        c(p.text),
    );
    y += title_h + GAP;
    for text in &lines {
        draw_styled_ellipsized(text, x, y, inner_w, TextStyle::Body, c(p.text));
        y += item + space::S12;
    }
    y += GAP - space::S12;
    let color = if state.saved_ok {
        tone_color(ChipTone::Success)
    } else {
        c(p.text_muted)
    };
    let mut tx = x;
    if state.saved_ok {
        draw_icon(
            Icon::Check,
            x + 10.0,
            y + line(TextStyle::BodyStrong) / 2.0,
            20.0,
            color,
        );
        tx += 20.0 + space::S8;
    }
    draw_styled_ellipsized(
        &state.saved,
        tx,
        y,
        x + inner_w - tx,
        TextStyle::BodyStrong,
        color,
    );

    let link = ButtonProps {
        enabled: !state.offline,
        ..props("Link a device", ButtonKind::Secondary)
    };
    let dev_h = line(TextStyle::BodyStrong) + line(TextStyle::Small);
    let top = card.bottom() + space::CARD_GAP;
    let fixed = 2.0 * PAD + title_h + GAP + BUTTON_H;
    let room = area.bottom() - top - fixed;
    let shown = state
        .devices
        .len()
        .min(((room / (dev_h + GAP)).floor().max(0.0)) as usize);
    let h = fixed + shown as f32 * (dev_h + GAP);
    let card = Rect::new(area.x, top, area.w, h);
    paint_card(card, true);
    let mut y = card.y + PAD;
    draw_styled_ellipsized("My devices", x, y, inner_w, TextStyle::H2, c(p.text));
    y += title_h + GAP;
    for d in state.devices.iter().take(shown) {
        draw_icon(
            Icon::Monitor,
            x + 12.0,
            y + dev_h / 2.0,
            24.0,
            c(p.text_muted),
        );
        let tx = x + 24.0 + 14.0;
        two_lines(
            tx,
            y + dev_h / 2.0,
            x + inner_w - tx,
            &d.name,
            &device_line(d, state.now),
        );
        y += dev_h + GAP;
    }
    let w = button_width(&link);
    if button(id("link"), Rect::new(x, y, w, BUTTON_H), &link).clicked {
        *out = Some(SpaceAction::LinkDevice);
    }
}

/// What the overlay of this tab answered: a row menu, then its confirmation.
pub(super) fn overlay_result(
    state: &mut SpaceState,
    overlays: &mut Overlays,
    result: &OverlayResult,
) -> Option<SpaceAction> {
    match result {
        OverlayResult::MenuChose(_) => {
            if let Some(sha) = state.menu_sha.take() {
                confirm_remove(state, overlays, sha);
            }
            None
        }
        OverlayResult::MenuDismissed => {
            state.menu_sha = None;
            None
        }
        OverlayResult::DialogPrimary => state.confirm_sha.take().map(SpaceAction::Remove),
        OverlayResult::DialogSecondary | OverlayResult::DialogDismissed => {
            state.confirm_sha = None;
            None
        }
    }
}

/// Ask before a song leaves the space.
pub(super) fn confirm_remove(state: &mut SpaceState, overlays: &mut Overlays, sha: String) {
    let body = if state.local.contains_key(&sha) {
        crate::wording::here("It stays on this computer.", "It stays in this browser.")
    } else {
        crate::wording::here(
            "It is not on this computer, so it will be gone once removed.",
            "It is not in this browser, so it will be gone once removed.",
        )
    };
    overlays.open_confirm(DialogSpec {
        title: format!("Remove \u{201c}{}\u{201d}?", state.title_of(&sha)),
        body: body.to_string(),
        primary: "Remove".to_string(),
        secondary: Some("Cancel".to_string()),
        danger: true,
        icon: Some(Icon::Trash),
    });
    state.confirm_sha = Some(sha);
}

// ---------------------------------------------------------------- dialogs

const FULL_W: f32 = 700.0;
const MODAL_PAD: f32 = space::S32;
const PICK_ROWS: usize = 6;

fn body_w(spec: &FormModal) -> f32 {
    (form_modal_rect(content_rect(), spec, 0.0).w - 2.0 * MODAL_PAD).max(0.0)
}

/// The open dialog, over the page.
pub(super) fn dialogs(state: &mut SpaceState) -> Option<SpaceAction> {
    let offline = state.offline;
    let buying = state.buying;
    let packs = state.credits.as_ref().map_or(&[][..], |c| &c.packs);
    match state.dialog.as_mut()? {
        Dialog::Full { packs_open } => {
            let view = full_view(state.info.as_ref()?);
            full_dialog(&view, packs, *packs_open, offline, buying)
        }
        Dialog::Add { search, songs } => {
            let spec = FormModal {
                title: "Add a song".to_string(),
                width: FULL_W,
                dismissable: true,
            };
            let item_h = row_h() - 8.0;
            let list_h = PICK_ROWS as f32 * (item_h + space::S8) - space::S8;
            let body_h = BUTTON_H + GAP + list_h + GAP + BUTTON_H;
            let mut out = None;
            let res = form_modal(id("add-dialog"), &spec, body_h, |body| {
                let p = theme();
                let field = Rect::new(body.x, body.y, body.w, BUTTON_H);
                search_field(id("pick-search"), field, search, true);
                let found = matching(songs, &search.text);
                let view = Rect::new(body.x, field.bottom() + GAP, body.w, list_h);
                if found.is_empty() {
                    let text = if songs.is_empty() {
                        "Every song of your library is already in your space."
                    } else {
                        "No song matches."
                    };
                    draw_styled_ellipsized(
                        text,
                        view.x,
                        view.y + space::S16,
                        view.w,
                        TextStyle::Body,
                        c(p.text_muted),
                    );
                }
                let content_h = found.len() as f32 * (item_h + space::S8) - space::S8;
                let w = if content_h > view.h {
                    view.w - SCROLL_GUTTER
                } else {
                    view.w
                };
                scroll_area_on(
                    id("pick-list"),
                    view,
                    content_h,
                    p.surface_raised,
                    |content| {
                        for (n, &i) in found.iter().enumerate() {
                            let r = Rect::new(
                                content.x,
                                content.y + n as f32 * (item_h + space::S8),
                                w,
                                item_h,
                            );
                            if r.bottom() < view.y - item_h || r.y > view.bottom() + item_h {
                                continue;
                            }
                            let row_id = id("pick").with(i);
                            let res = interact(row_id, r, !offline, true);
                            raised(r, lerp(c(p.surface), c(p.surface_hover), res.visual.hover));
                            let song = &songs[i];
                            two_lines(
                                r.x + ROW_PAD,
                                r.y + r.h / 2.0,
                                r.w - 2.0 * ROW_PAD,
                                &song.title,
                                &song.composer,
                            );
                            if res.visual.focused {
                                paint_focus_ring(r, radius::CONTROL, c(p.surface_raised));
                            }
                            if res.clicked {
                                out = Some(SpaceAction::Pick(i));
                            }
                        }
                    },
                );
                let y = view.bottom() + GAP;
                let file = ButtonProps {
                    enabled: !offline,
                    ..props("Choose a file\u{2026}", ButtonKind::Secondary)
                };
                let file_r = Rect::new(body.x, y, button_width(&file), BUTTON_H);
                if button(id("pick-file"), file_r, &file).clicked {
                    out = Some(SpaceAction::ChooseFile);
                }
                let cancel = props("Cancel", ButtonKind::Secondary);
                let cancel_r = right_button(body.right(), y + BUTTON_H / 2.0, &cancel);
                if button(id("pick-cancel"), cancel_r, &cancel).clicked {
                    out = Some(SpaceAction::CloseDialog);
                }
            });
            if res.dismissed {
                out = Some(SpaceAction::CloseDialog);
            }
            out
        }
    }
}

fn full_dialog(
    view: &super::space::FullView,
    packs: &[community_proto::credits::Pack],
    packs_open: bool,
    offline: bool,
    buying: bool,
) -> Option<SpaceAction> {
    let spec = FormModal {
        title: view.title.clone(),
        width: FULL_W,
        dismissable: true,
    };
    let w = body_w(&spec);
    let add = ButtonProps {
        enabled: view.enough && !offline,
        loading: buying,
        ..props("Add places", ButtonKind::Primary)
    };
    let choose = props("Choose", ButtonKind::Secondary);
    let buy_lines = wrap_lines(
        &view.buy_line,
        TextStyle::Small,
        w - 3.0 * ROW_PAD - button_width(&add),
        Some(3),
    );
    let option_h = |lines: usize| {
        (line(TextStyle::BodyStrong) + lines as f32 * line(TextStyle::Small) + 24.0).max(80.0)
    };
    let buy_h = option_h(buy_lines.len());
    let remove_h = option_h(1);
    let credits = wrap_lines(&view.credits_line, TextStyle::Small, w, None);
    let credits_h = credits.len() as f32 * line(TextStyle::Small);
    let packs_h = if packs_open {
        packs.len() as f32 * (BUTTON_H + space::S8) + GAP - space::S8
    } else {
        0.0
    };
    let body_h = line(TextStyle::Body)
        + GAP
        + buy_h
        + space::S12
        + remove_h
        + GAP
        + credits_h
        + GAP
        + packs_h
        + BUTTON_H;
    let mut out = None;
    let res = form_modal(id("full-dialog"), &spec, body_h, |body| {
        let p = theme();
        let mut y = body.y;
        draw_styled_ellipsized(
            view.body,
            body.x,
            y,
            body.w,
            TextStyle::Body,
            c(p.text_muted),
        );
        y += line(TextStyle::Body) + GAP;

        let r = Rect::new(body.x, y, body.w, buy_h);
        raised(r, c(p.surface));
        let b = right_button(r.right() - ROW_PAD, r.y + r.h / 2.0, &add);
        let text_w = b.x - ROW_PAD - r.x - ROW_PAD;
        let text_h = line(TextStyle::BodyStrong) + buy_lines.len() as f32 * line(TextStyle::Small);
        let mut ty = r.y + (r.h - text_h) / 2.0;
        draw_styled_ellipsized(
            &view.buy_title,
            r.x + ROW_PAD,
            ty,
            text_w,
            TextStyle::BodyStrong,
            c(p.text),
        );
        ty += line(TextStyle::BodyStrong);
        for l in &buy_lines {
            draw_styled(l, r.x + ROW_PAD, ty, TextStyle::Small, c(p.text_muted));
            ty += line(TextStyle::Small);
        }
        if button(id("add-places"), b, &add).clicked {
            out = Some(SpaceAction::BuyPlaces);
        }
        y += buy_h + space::S12;

        let r = Rect::new(body.x, y, body.w, remove_h);
        raised(r, c(p.surface));
        let b = right_button(r.right() - ROW_PAD, r.y + r.h / 2.0, &choose);
        two_lines(
            r.x + ROW_PAD,
            r.y + r.h / 2.0,
            b.x - ROW_PAD - r.x - ROW_PAD,
            "Remove a song from your space",
            crate::wording::here("It stays on this computer", "It stays in this browser"),
        );
        if button(id("choose"), b, &choose).clicked {
            out = Some(SpaceAction::Choose);
        }
        y += remove_h + GAP;

        for l in &credits {
            draw_styled(l, body.x, y, TextStyle::Small, c(p.text_muted));
            y += line(TextStyle::Small);
        }
        y += GAP;
        if packs_open {
            for pack in packs {
                let label = pack_label(pack);
                let b = ButtonProps {
                    enabled: !offline,
                    ..props(&label, ButtonKind::Secondary)
                };
                let r = Rect::new(body.x, y, button_width(&b).min(body.w), BUTTON_H);
                if button(id("pack").with(pack.id.as_str()), r, &b).clicked {
                    out = Some(SpaceAction::Pack(pack.id.clone()));
                }
                y += BUTTON_H + space::S8;
            }
            y += GAP - space::S8;
        }
        let mut x = body.x;
        // With no packs on this server there is nothing to buy credits with.
        if !packs.is_empty() {
            let b = ButtonProps {
                enabled: !offline,
                ..props("Buy credits", ButtonKind::Secondary)
            };
            let r = Rect::new(x, y, button_width(&b), BUTTON_H);
            if button(id("buy-credits"), r, &b).clicked {
                out = Some(SpaceAction::BuyCredits);
            }
            x = r.right() + space::S12;
        }
        let not_now = props("Not now", ButtonKind::Secondary);
        let r = Rect::new(x, y, button_width(&not_now), BUTTON_H);
        if button(id("not-now"), r, &not_now).clicked {
            out = Some(SpaceAction::NotNow);
        }
    });
    if res.dismissed {
        out = Some(SpaceAction::NotNow);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::super::space::{Extra, Progress, pickable, saved_ago};
    use super::super::view::tests::render_space;
    use super::*;
    use community_proto::credits::{Credits, Pack};
    use community_proto::space::{Device, SpaceInfo, SpaceSong};
    use neothesia_core::design::studio::{ThemeKind, with_text_scale};
    use std::collections::HashMap;

    const NOW: i64 = 1_800_000_000;

    /// `(title, from the catalogue, shared by, here, recording, best)`
    type Fixture = (
        &'static str,
        bool,
        Option<&'static str>,
        bool,
        bool,
        Option<u8>,
    );

    const SONGS: [Fixture; 9] = [
        ("F\u{fc}r Elise", false, None, true, false, Some(94)),
        ("Tr\u{e4}umerei", false, None, false, false, Some(71)),
        ("Evening waltz", false, None, true, true, None),
        ("Scarborough Fair", false, None, false, false, None),
        ("Greensleeves, slow", false, None, true, false, Some(88)),
        ("Arabesque No. 1", false, None, false, false, None),
        (
            "The Well-Tempered Clavier, Book I: Prelude and Fugue No. 1 in C major, BWV 846, \
             for the slow evenings",
            false,
            None,
            true,
            false,
            None,
        ),
        (
            "Clair de Lune",
            true,
            Some("velvetkeys"),
            true,
            false,
            Some(82),
        ),
        ("Minuet in G", true, Some("tidewater88"), false, false, None),
    ];

    fn state() -> SpaceState {
        let mut songs = Vec::new();
        let mut local = HashMap::new();
        let mut extras = HashMap::new();
        for (i, (title, from, by, here, recording, best)) in SONGS.into_iter().enumerate() {
            let sha = format!("{}", (b'a' + i as u8) as char);
            songs.push(SpaceSong {
                id: sha.clone(),
                title: title.into(),
                subtitle: String::new(),
                size: 1,
                added_at: NOW - i as i64,
                from_catalogue: from,
                shared_by: by.map(String::from),
            });
            if here {
                local.insert(sha.clone(), format!("{sha}.mid").into());
            }
            extras.insert(sha, Extra { recording, best });
        }
        let device = |name: &str, seen: i64, this| Device {
            device_key: name.into(),
            name: name.into(),
            last_seen: seen,
            this_device: this,
        };
        SpaceState {
            signed_in: true,
            status: Some(Status::Saved),
            info: Some(SpaceInfo {
                songs,
                places_used: 18,
                places_total: 20,
                pack_places: 10,
                pack_cost_secs: 600,
                balance_secs: 42 * 60,
            }),
            local,
            extras,
            devices: vec![
                device("Living room Mac", NOW, true),
                device("Windows laptop", NOW - 90_000, false),
            ],
            progress: Progress {
                level: 12,
                songs_played: 86,
                courses_under_way: 2,
            },
            saved: saved_ago(NOW - 130, NOW),
            saved_ok: true,
            now: NOW,
            ..Default::default()
        }
    }

    fn full() -> SpaceState {
        let mut s = state();
        if let Some(i) = &mut s.info {
            i.places_used = 20;
        }
        s.credits = Some(Credits {
            balance_secs: 42 * 60,
            packs: vec![Pack {
                id: "p".into(),
                minutes: 30,
                price_label: "3 \u{20ac}".into(),
            }],
            transcription_available: true,
        });
        s.dialog = Some(Dialog::Full { packs_open: false });
        s
    }

    fn adding() -> SpaceState {
        let mut s = state();
        let songs = [
            "Gymnop\u{e9}die No. 1",
            "Canon in D",
            "Ode to Joy",
            "Danny Boy",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, t)| crate::song_library::SongEntry {
            id: i as i64,
            file_path: format!("lib{i}.mid").into(),
            name: t.into(),
            difficulty: 1,
            duration_secs: 60,
            track_count: 1,
            play_count: 0,
            last_score: None,
            best_score: None,
            last_played_at: None,
            created_at: chrono::Utc::now(),
            genre: None,
            labels: vec![],
            composer: Some("Traditional".into()),
            cover_path: None,
            best_stars: 0,
        })
        .collect::<Vec<_>>();
        s.dialog = Some(Dialog::add(pickable(&songs, &HashMap::new())));
        s
    }

    fn sync_off() -> SpaceState {
        SpaceState {
            sync_off: true,
            status: Some(Status::Off),
            saved: Status::Off.header().into(),
            saved_ok: false,
            ..state()
        }
    }

    fn empty() -> SpaceState {
        let mut s = state();
        if let Some(i) = &mut s.info {
            i.songs.clear();
            i.places_used = 0;
        }
        s.local.clear();
        s
    }

    fn signed_out() -> SpaceState {
        SpaceState::default()
    }

    type Shot = (&'static str, fn() -> SpaceState, ThemeKind, f32);

    const SHOTS: [Shot; 8] = [
        ("my-space-dark", state, ThemeKind::Dark, 1920.0),
        ("my-space-light", state, ThemeKind::Light, 1920.0),
        ("my-space-rail-light", state, ThemeKind::Light, 1440.0),
        ("my-space-full-dark", full, ThemeKind::Dark, 1920.0),
        ("my-space-sync-off-dark", sync_off, ThemeKind::Dark, 1920.0),
        ("my-space-empty-dark", empty, ThemeKind::Dark, 1920.0),
        (
            "my-space-signed-out-dark",
            signed_out,
            ThemeKind::Dark,
            1920.0,
        ),
        ("my-space-add-dark", adding, ThemeKind::Dark, 1920.0),
    ];

    /// `COMMUNITY_PNG_DIR=/some/dir cargo test -p neothesia write_space_pngs -- --ignored`
    /// With `SPACE_STRESS` set it also writes every screen at 130 % text, narrow and in high
    /// contrast.
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_space_pngs() {
        let out = std::env::var_os("COMMUNITY_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set COMMUNITY_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        for (name, make, kind, window) in SHOTS {
            render_space(make(), kind, window)
                .save(out.join(format!("{name}.png")))
                .unwrap();
            if std::env::var_os("SPACE_STRESS").is_some() {
                for (suffix, kind, window) in [
                    ("130-rail", ThemeKind::Dark, 1440.0),
                    ("contrast", ThemeKind::HighContrast, 1920.0),
                ] {
                    let pct = if suffix == "130-rail" { 130 } else { 100 };
                    with_text_scale(pct, || render_space(make(), kind, window))
                        .save(out.join(format!("{name}-{suffix}.png")))
                        .unwrap();
                }
            }
        }
    }
}
