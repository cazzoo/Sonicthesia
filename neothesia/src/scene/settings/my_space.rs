//! Settings > Community, for an account: the MY SPACE, MY DEVICES and MY DATA cards.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::controls::{TOGGLE_W, stack_rows, toggle_row};
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::community::client::ClientError;
use crate::gfx::{draw_rounded_rectangle, draw_styled, ellipsize, text_width};
use crate::scene::community::user_message;
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::settings::{
    LeadStyle, SettingRow, setting_row, setting_row_control, setting_row_height, settings_card,
    settings_card_content, settings_card_height,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use community_proto::api::ApiErrorCode;

pub const LINK_TITLE: &str = "Type this code on the new device";
pub const LINK_ONCE: &str = "Works once, for 10 minutes";
const BOX_PAD: f32 = space::S20;
const GAP: f32 = space::S8;
const CHECK: f32 = 20.0;

/// What the three cards show.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SpaceView {
    pub sync_on: bool,
    /// Places used, places in all and credits, once the server has said.
    pub places: Option<(u32, u32, u64)>,
    pub devices: Vec<DeviceView>,
    /// What this computer's row says: "In sync", or why not.
    pub status: String,
    pub in_sync: bool,
    /// The link code and the seconds it still works, while it shows.
    pub link: Option<(String, i64)>,
    /// A code is being asked for.
    pub link_busy: bool,
    /// Why the last change to the devices failed.
    pub device_error: Option<String>,
    /// What became of the last "Save a copy".
    pub export_line: Option<String>,
    pub export_busy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceView {
    pub key: String,
    pub name: String,
    pub line: String,
    pub this: bool,
}

/// The message for a failed request about devices or link codes. Never talks about files.
pub fn device_message(e: &ClientError) -> String {
    match e {
        ClientError::Unreachable => user_message(e),
        ClientError::BadResponse(_) => "Something went wrong, please try again".to_string(),
        ClientError::Api(api) => match api.code {
            ApiErrorCode::NicknameInvalid => "A computer name has 1 to 40 characters".to_string(),
            ApiErrorCode::TooLarge => {
                "Your space already has 10 computers. Remove one first.".to_string()
            }
            ApiErrorCode::NotOwner => "That computer can't be removed from here".to_string(),
            _ => user_message(e),
        },
    }
}

/// "9:32 left".
pub fn left_line(secs: i64) -> String {
    let secs = secs.max(0);
    format!("{}:{:02} left", secs / 60, secs % 60)
}

fn places_line(places: Option<(u32, u32, u64)>) -> String {
    match places {
        Some((used, total, credits)) => format!(
            "{used} of {total} used, {credits} {}",
            if credits == 1 { "credit" } else { "credits" }
        ),
        None => "Not loaded yet".to_string(),
    }
}

fn plain_button(label: &'static str, kind: ButtonKind, enabled: bool) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        enabled,
        ..Default::default()
    }
}

fn add_places() -> ButtonProps<'static> {
    plain_button("Add places", ButtonKind::Secondary, true)
}

fn rename() -> ButtonProps<'static> {
    plain_button("Rename", ButtonKind::Secondary, true)
}

fn remove() -> ButtonProps<'static> {
    plain_button("Remove", ButtonKind::Secondary, true)
}

fn link_button(busy: bool) -> ButtonProps<'static> {
    ButtonProps {
        loading: busy,
        ..plain_button("Link a device", ButtonKind::Secondary, true)
    }
}

fn save_button(busy: bool) -> ButtonProps<'static> {
    ButtonProps {
        loading: busy,
        ..plain_button("Save a copy", ButtonKind::Secondary, true)
    }
}

fn delete_button() -> ButtonProps<'static> {
    plain_button("Delete\u{2026}", ButtonKind::DangerOutline, true)
}

fn sync_row() -> SettingRow<'static> {
    SettingRow {
        title: "Keep my space in sync",
        help: Some("Profile, progress and preferences"),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

fn places_row(help: &str) -> SettingRow<'_> {
    SettingRow {
        title: "Places for my files",
        help: Some(help),
        control_w: button_width(&add_places()),
        ..Default::default()
    }
}

fn status_w(status: &str, in_sync: bool) -> f32 {
    text_width(status, TextStyle::BodyStrong) + if in_sync { CHECK + GAP } else { 0.0 }
}

fn device_row<'a>(d: &'a DeviceView, view: &SpaceView, first: bool) -> SettingRow<'a> {
    let control_w = if d.this {
        status_w(&view.status, view.in_sync) + space::S16 + button_width(&rename())
    } else {
        button_width(&remove())
    };
    SettingRow {
        title: &d.name,
        help: Some(&d.line),
        leading: Some(Icon::Monitor),
        lead: LeadStyle::Neutral,
        control_w,
        first,
        ..Default::default()
    }
}

fn save_row(view: &SpaceView) -> SettingRow<'_> {
    SettingRow {
        title: "Save a copy of my space",
        help: Some(
            view.export_line
                .as_deref()
                .unwrap_or("One file with your progress and songs"),
        ),
        control_w: button_width(&save_button(view.export_busy)),
        first: true,
        ..Default::default()
    }
}

fn delete_row() -> SettingRow<'static> {
    SettingRow {
        title: "Delete my online space",
        help: Some("Everything stays on this computer"),
        control_w: button_width(&delete_button()),
        ..Default::default()
    }
}

fn code_box_h() -> f32 {
    2.0 * BOX_PAD
        + TextStyle::BodyStrong.spec().line_height
        + TextStyle::H1.spec().line_height
        + 2.0 * TextStyle::Small.spec().line_height
        + 2.0 * GAP
}

/// Where the three cards and their rows are.
pub(super) struct Layout {
    pub cards: [Rect; 3],
    pub sync: (Rect, Rect),
    pub places: (Rect, Rect),
    pub devices: Vec<(Rect, Rect)>,
    pub error: Option<Rect>,
    /// The "Link a device" button, or the code box while a code shows.
    pub link: Rect,
    pub save: (Rect, Rect),
    pub delete: (Rect, Rect),
}

fn placed(content: Rect, rows: &[SettingRow]) -> Vec<(Rect, Rect)> {
    let heights: Vec<f32> = rows
        .iter()
        .map(|r| setting_row_height(r, content.w))
        .collect();
    stack_rows(content, &heights)
        .into_iter()
        .zip(rows)
        .map(|(row, props)| (row, setting_row_control(row, props)))
        .collect()
}

fn rows_h(rows: &[SettingRow], w: f32) -> f32 {
    rows.iter().map(|r| setting_row_height(r, w)).sum()
}

/// Lay the cards out below what `stack` already holds; `inner` is a card's content width.
pub(super) fn layout(view: &SpaceView, stack: &mut Cards, inner: f32) -> Layout {
    let places = places_line(view.places);
    let space_rows = [sync_row(), places_row(&places)];
    let device_rows: Vec<SettingRow> = view
        .devices
        .iter()
        .enumerate()
        .map(|(i, d)| device_row(d, view, i == 0))
        .collect();
    let data_rows = [save_row(view), delete_row()];

    let devices_h = rows_h(&device_rows, inner);
    let error_h = view
        .device_error
        .as_ref()
        .map_or(0.0, |_| GAP + TextStyle::Small.spec().line_height);
    let link_h = match view.link {
        Some(_) => code_box_h(),
        None => ButtonSize::Medium.height(),
    };
    let cards = [
        stack.next(settings_card_height(rows_h(&space_rows, inner))),
        stack.next(settings_card_height(
            devices_h + error_h + space::S12 + link_h + space::S8,
        )),
        stack.next(settings_card_height(rows_h(&data_rows, inner))),
    ];

    let sp = placed(settings_card_content(cards[0]), &space_rows);
    let content = settings_card_content(cards[1]);
    let devices = placed(content, &device_rows);
    let mut y = content.y + devices_h;
    let error = view.device_error.as_ref().map(|_| {
        let r = Rect::new(content.x, y + GAP, content.w, error_h - GAP);
        y += error_h;
        r
    });
    y += space::S12;
    let link = match view.link {
        Some(_) => Rect::new(content.x, y, content.w, link_h),
        None => Rect::new(
            content.x,
            y,
            button_width(&link_button(view.link_busy)),
            link_h,
        ),
    };
    let data = placed(settings_card_content(cards[2]), &data_rows);
    Layout {
        cards,
        sync: sp[0],
        places: sp[1],
        devices,
        error,
        link,
        save: data[0],
        delete: data[1],
    }
}

fn right_in(slot: Rect, w: f32) -> Rect {
    let h = ButtonSize::Medium.height();
    Rect::new(slot.right() - w, slot.y + (slot.h - h) / 2.0, w, h)
}

fn centred(text: &str, area: Rect, y: f32, style: TextStyle, color: crate::gfx::Color) {
    let text = ellipsize(text, style, area.w);
    let w = text_width(&text, style);
    draw_styled(&text, area.x + (area.w - w) / 2.0, y, style, color);
}

fn draw_code(area: Rect, code: &str, left: i64) {
    let pal = theme();
    draw_rounded_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        radius::CONTROL,
        c(pal.accent_soft),
    );
    let inner = area.inset_xy(BOX_PAD, 0.0);
    let mut y = area.y + BOX_PAD;
    centred(LINK_TITLE, inner, y, TextStyle::BodyStrong, c(pal.text));
    y += TextStyle::BodyStrong.spec().line_height + GAP;
    centred(code, inner, y, TextStyle::H1, c(pal.accent_text));
    y += TextStyle::H1.spec().line_height + GAP;
    centred(LINK_ONCE, inner, y, TextStyle::Small, c(pal.text_muted));
    y += TextStyle::Small.spec().line_height;
    centred(
        &left_line(left),
        inner,
        y,
        TextStyle::Small,
        c(pal.text_muted),
    );
}

pub(super) fn draw(ui: &mut SettingsUi, view: &SpaceView, l: &Layout, out: &mut Outcome) {
    let pal = theme();
    settings_card(l.cards[0], "My space");
    if let Some(on) = toggle_row(id("space_sync"), l.sync.0, &sync_row(), view.sync_on) {
        out.interactions.push(SettingsInteraction::SpaceSync(on));
    }
    let places = places_line(view.places);
    setting_row(id("space_places"), l.places.0, &places_row(&places));
    let rect = right_in(l.places.1, button_width(&add_places()));
    if button(id("add_places"), rect, &add_places()).clicked {
        out.interactions.push(SettingsInteraction::AddPlaces);
    }

    settings_card(l.cards[1], "My devices");
    for (i, (d, (row, slot))) in view.devices.iter().zip(&l.devices).enumerate() {
        setting_row(id("device").with(i), *row, &device_row(d, view, i == 0));
        if d.this {
            let button_w = button_width(&rename());
            let rect = right_in(*slot, button_w);
            let color = if view.in_sync {
                c(pal.success)
            } else {
                c(pal.text_muted)
            };
            let w = status_w(&view.status, view.in_sync);
            let mut x = rect.x - space::S16 - w;
            let cy = slot.y + slot.h / 2.0;
            if view.in_sync {
                draw_icon(Icon::Check, x + CHECK / 2.0, cy, CHECK, color);
                x += CHECK + GAP;
            }
            let lh = TextStyle::BodyStrong.spec().line_height;
            draw_styled(&view.status, x, cy - lh / 2.0, TextStyle::BodyStrong, color);
            if button(id("rename"), rect, &rename()).clicked {
                ui.open_rename(&d.name);
            }
        } else {
            let rect = right_in(*slot, button_width(&remove()));
            if button(id("remove_device").with(i), rect, &remove()).clicked {
                ui.ask_remove_device(&d.key, &d.name);
            }
        }
    }
    if let (Some(r), Some(line)) = (l.error, &view.device_error) {
        let line = ellipsize(line, TextStyle::Small, r.w);
        draw_styled(&line, r.x, r.y, TextStyle::Small, c(pal.danger));
    }
    match &view.link {
        Some((code, left)) => draw_code(l.link, code, *left),
        None => {
            if button(id("link_device"), l.link, &link_button(view.link_busy)).clicked {
                out.interactions.push(SettingsInteraction::LinkDevice);
            }
        }
    }

    settings_card(l.cards[2], "My data");
    setting_row(id("save_copy"), l.save.0, &save_row(view));
    let props = save_button(view.export_busy);
    let rect = right_in(l.save.1, button_width(&props));
    if button(id("save_copy_button"), rect, &props).clicked {
        out.interactions.push(SettingsInteraction::SaveSpaceCopy);
    }
    setting_row(id("delete_space"), l.delete.0, &delete_row());
    let rect = right_in(l.delete.1, button_width(&delete_button()));
    if button(id("delete_space_button"), rect, &delete_button()).clicked {
        ui.ask_delete_space();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ApiError;

    fn api(code: ApiErrorCode) -> ClientError {
        ClientError::Api(ApiError {
            code,
            message: String::new(),
            existing: None,
        })
    }

    #[test]
    fn device_failures_never_talk_about_files() {
        for code in [
            ApiErrorCode::NicknameInvalid,
            ApiErrorCode::TooLarge,
            ApiErrorCode::NotOwner,
        ] {
            let m = device_message(&api(code));
            assert!(!m.contains("file") && !m.contains("nickname"), "{m}");
        }
        assert_eq!(
            device_message(&ClientError::BadResponse("x".into())),
            "Something went wrong, please try again"
        );
    }

    #[test]
    fn the_time_left_and_the_places_read_plainly() {
        assert_eq!(left_line(572), "9:32 left");
        assert_eq!(left_line(-3), "0:00 left");
        assert_eq!(places_line(Some((18, 20, 42))), "18 of 20 used, 42 credits");
        assert_eq!(places_line(Some((0, 20, 1))), "0 of 20 used, 1 credit");
    }
}
