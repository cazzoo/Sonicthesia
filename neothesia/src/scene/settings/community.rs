//! Community: this computer's account, sharing, the recovery code, and signing out or
//! deleting. The server is built into the game, so a build without one shows a note.
//!
//! [`CommunityPage`] keeps what the page remembers between frames and takes the worker's
//! answers; the requests go out in `update`, never from `render`.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::controls::{TOGGLE_W, stack_rows, toggle_row};
use super::data::{AccountView, CommunityView, Values};
use super::my_space::{self, DeviceView, SpaceView, device_message};
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::community::server_url::UNAVAILABLE;
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::gfx::{draw_rounded_rectangle, draw_styled, ellipsize, text_width};
use crate::scene::community::space::{Status, device_line, status};
use crate::scene::community::user_message;
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::display::{
    CHIP_H, ChipTone, NoticeLead, NoticeProps, chip, chip_width, empty_state, nickname_avatar,
    notice, notice_height, paint_card,
};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::settings::{
    LeadStyle, SettingRow, setting_row, setting_row_control, setting_row_extra, setting_row_height,
    setting_row_lead, settings_card, settings_card_content, settings_card_content_w,
    settings_card_height,
};
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};
use community_proto::space::{Device, LinkCode};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const NOTICE_GAP: f32 = space::CARD_GAP;
const FIELD_W: f32 = 300.0;
const FIELD_GAP: f32 = space::S12;
const BOX_PAD: f32 = space::S12;
const UNAVAILABLE_H: f32 = 320.0;
/// How often the devices are read while a link code shows: 12 requests a minute of the 60.
const DEVICES_EVERY: Duration = Duration::from_secs(5);
/// The longest a recovery code may be typed.
const CODE_MAX_CHARS: usize = 60;

/// What the page keeps between frames: the field of the restore code.
pub struct CommunityUi {
    pub restore: TextInput,
}

impl Default for CommunityUi {
    fn default() -> Self {
        Self {
            restore: TextInput::new(CODE_MAX_CHARS, "Recovery code"),
        }
    }
}

/// What the scene remembers of the account page, and the worker's answers it takes in.
#[derive(Default)]
pub struct CommunityPage {
    /// The recovery code while it is shown.
    code: Option<String>,
    /// Seconds of audio transcription left, once the server has said.
    balance_secs: Option<i64>,
    started: bool,
    /// A restore the player asked for is in flight: only its answer says "Account restored" or
    /// "No account is registered for this code". Any other account answer is a quiet refresh.
    restoring: bool,
    /// The songs, places and devices were asked for, for this account.
    asked_space: bool,
    devices: Vec<Device>,
    link: Option<LinkCode>,
    /// The computers linked when the code was made; a new one means it was used.
    linked_before: Option<Vec<String>>,
    link_busy: bool,
    last_devices: Option<Instant>,
    device_error: Option<String>,
    export_line: Option<String>,
    export_busy: bool,
}

impl CommunityPage {
    /// The first time the page is shown, ask the server what it does not know yet.
    pub fn start(&mut self, ctx: &mut Context) {
        if self.started {
            return;
        }
        self.started = true;
        let server = crate::community::server_url::server_url().is_some();
        if server && ctx.community.has_key && ctx.community.account.is_none() {
            ctx.community.submit(Request::RefreshAccount);
        }
        if server && ctx.community.account.is_some() {
            ctx.community.submit(Request::Credits);
        }
    }

    /// Ask for what the space cards show, and follow a link code that is on screen.
    pub fn update_space(&mut self, ctx: &mut Context) {
        let signed_in = ctx.community.account.is_some();
        if !signed_in {
            self.forget_space();
            return;
        }
        if !self.asked_space {
            self.asked_space = true;
            ctx.community.submit(Request::SpaceInfo);
            ctx.community.submit(Request::Devices);
        }
        let now = chrono::Utc::now().timestamp();
        if self.link.as_ref().is_some_and(|l| l.expires_at <= now) {
            self.link = None;
        }
        if self.link.is_some() && self.poll_due(Instant::now()) {
            ctx.community.submit(Request::Devices);
        }
    }

    /// Whether the devices are read again now.
    fn poll_due(&mut self, now: Instant) -> bool {
        let due = self
            .last_devices
            .is_none_or(|t| now.saturating_duration_since(t) >= DEVICES_EVERY);
        if due {
            self.last_devices = Some(now);
        }
        due
    }

    /// The player asked for a link code.
    pub fn begin_link(&mut self) -> bool {
        if self.link_busy || self.link.is_some() {
            return false;
        }
        self.link_busy = true;
        self.device_error = None;
        true
    }

    /// A copy of the space is being written.
    pub fn begin_export(&mut self) {
        self.export_busy = true;
        self.export_line = None;
    }

    fn forget_space(&mut self) {
        self.asked_space = false;
        self.devices.clear();
        self.link = None;
        self.link_busy = false;
        self.device_error = None;
        self.export_line = None;
        self.export_busy = false;
    }

    fn take_devices(&mut self, list: &[Device]) -> Option<String> {
        self.devices = list.to_vec();
        self.device_error = None;
        self.link.as_ref()?;
        let keys = list
            .iter()
            .map(|d| d.device_key.clone())
            .collect::<Vec<_>>();
        match &self.linked_before {
            Some(before) if keys.iter().any(|k| !before.contains(k)) => {
                self.link = None;
                Some("The new device is linked".to_string())
            }
            Some(_) => None,
            None => {
                self.linked_before = Some(keys);
                None
            }
        }
    }

    /// The player asked to restore from a code.
    pub fn begin_restore(&mut self) {
        self.restoring = true;
    }

    /// Take in an answer; the message to show for it, if any.
    pub fn apply(&mut self, response: &Response) -> Option<String> {
        match response {
            Response::Credits(c) => {
                self.balance_secs = Some(c.balance_secs);
                None
            }
            Response::Account { .. } => {
                std::mem::take(&mut self.restoring).then(|| "Account restored".to_string())
            }
            Response::NoAccount => std::mem::take(&mut self.restoring)
                .then(|| "No account is registered for this code".to_string()),
            Response::Devices(list) => self.take_devices(list),
            Response::LinkCode(code) => {
                self.link_busy = false;
                self.link = Some(code.clone());
                self.linked_before = (!self.devices.is_empty())
                    .then(|| self.devices.iter().map(|d| d.device_key.clone()).collect());
                self.last_devices = Some(Instant::now());
                None
            }
            Response::Exported { path, missing } => {
                self.export_busy = false;
                self.export_line = Some(exported_line(path, *missing));
                None
            }
            Response::SpaceDeleted => Some("Your online space was deleted".to_string()),
            Response::Failed {
                op: Op::Devices | Op::Link,
                error,
            } => {
                self.link_busy = false;
                self.device_error = Some(device_message(error));
                None
            }
            Response::Failed { op: Op::Export, .. } => {
                self.export_busy = false;
                self.export_line = Some("Couldn't save the copy. Try another folder.".to_string());
                None
            }
            Response::Failed {
                op: Op::DeleteSpace,
                error,
            } => Some(format!(
                "Couldn't delete your online space: {}",
                device_message(error)
            )),
            Response::AccountRemoved => {
                self.forget_space();
                self.code = None;
                Some("Your account was deleted".to_string())
            }
            Response::Forgotten => {
                self.forget_space();
                self.code = None;
                Some("This computer forgot the account".to_string())
            }
            Response::Failed {
                op: Op::Account,
                error,
            } => {
                self.restoring = false;
                Some(user_message(error))
            }
            _ => None,
        }
    }

    /// Show the recovery code (read with `load`), or hide it.
    pub fn toggle_code(&mut self, load: impl FnOnce() -> Option<String>) {
        self.code = match self.code {
            Some(_) => None,
            None => load(),
        };
    }

    /// What the section shows.
    pub fn view(&self, ctx: &Context) -> CommunityView {
        let Some(url) = crate::community::server_url::server_url() else {
            return CommunityView::Unavailable;
        };
        CommunityView::Available(AccountView {
            local_server: crate::community::server_url::is_local().then(|| url.to_string()),
            nickname: ctx.community.account.as_ref().map(|a| a.nickname.clone()),
            minutes: self.balance_secs.map(|s| s.max(0) / 60),
            share_scores: ctx.config.share_scores(),
            has_key: ctx.community.has_key,
            code: self.code.clone(),
            space: ctx
                .community
                .account
                .is_some()
                .then(|| Box::new(self.space_view(ctx))),
        })
    }

    fn space_view(&self, ctx: &Context) -> SpaceView {
        let space = &ctx.community.space;
        let sync_on = ctx.config.sync_space() == Some(true);
        let now = chrono::Utc::now().timestamp();
        let state = status(
            sync_on,
            space.syncing(),
            space.last_synced,
            space.last_error.as_ref(),
            false,
        );
        let in_sync = state == Status::Saved;
        SpaceView {
            sync_on,
            places: space.info.as_ref().map(|i| {
                (
                    i.places_used,
                    i.places_total,
                    i.balance_secs.max(0) as u64 / 60,
                )
            }),
            devices: self
                .devices
                .iter()
                .map(|d| DeviceView {
                    key: d.device_key.clone(),
                    name: d.name.clone(),
                    line: device_line(d, now),
                    this: d.this_device,
                })
                .collect(),
            status: if in_sync { "In sync" } else { state.header() }.to_string(),
            in_sync,
            link: self
                .link
                .as_ref()
                .map(|l| (l.code.clone(), l.expires_at - now)),
            link_busy: self.link_busy,
            device_error: self.device_error.clone(),
            export_line: self.export_line.clone(),
            export_busy: self.export_busy,
        }
    }
}

fn account_row(view: &AccountView) -> SettingRow<'_> {
    let chip_w = view
        .minutes
        .map_or(0.0, |m| chip_width(&minutes_label(m), false));
    match &view.nickname {
        Some(nick) => SettingRow {
            title: nick,
            help: Some("Your nickname on this computer"),
            leading: Some(Icon::Profile),
            lead: LeadStyle::Reserved,
            control_w: chip_w,
            first: true,
            ..Default::default()
        },
        None => SettingRow {
            title: "No account on this computer",
            help: None,
            leading: Some(Icon::Profile),
            control_w: chip_w,
            first: true,
            ..Default::default()
        },
    }
}

fn exported_line(path: &std::path::Path, missing: usize) -> String {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| PathBuf::from(path).display().to_string());
    match missing {
        0 => format!("Saved as {name}"),
        1 => format!("Saved as {name}. 1 song could not be included."),
        n => format!("Saved as {name}. {n} songs could not be included."),
    }
}

fn get_back_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Use a code",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        ..Default::default()
    }
}

fn get_back_row() -> SettingRow<'static> {
    SettingRow {
        title: "Get your space back",
        help: Some("With a link code or your recovery code."),
        control_w: button_width(&get_back_button()),
        ..Default::default()
    }
}

fn minutes_label(minutes: i64) -> String {
    format!("Transcription: {minutes} min")
}

fn sharing_row() -> SettingRow<'static> {
    SettingRow {
        title: "Share my scores",
        help: Some("Ranked runs are sent to the leaderboards."),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

fn code_button(shown: bool, has_key: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: if shown { "Hide code" } else { "Show code" },
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon: Some(if shown { Icon::EyeOff } else { Icon::Eye }),
        enabled: has_key,
        ..Default::default()
    }
}

fn code_row(view: &AccountView, extra_h: f32) -> SettingRow<'static> {
    SettingRow {
        title: "Your recovery code",
        help: Some(
            "Restores this computer's access, here or on another computer. It stops working \
             if this computer is removed. Keep it private.",
        ),
        leading: Some(Icon::Key),
        control_w: button_width(&code_button(view.code.is_some(), view.has_key)),
        first: true,
        enabled: view.has_key,
        extra_h,
        ..Default::default()
    }
}

fn restore_button(enabled: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: "Restore",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        enabled,
        ..Default::default()
    }
}

fn restore_row() -> SettingRow<'static> {
    SettingRow {
        title: "Restore from a code",
        help: Some("Sign in here with a code from another computer."),
        leading: Some(Icon::Retry),
        control_w: FIELD_W + FIELD_GAP + button_width(&restore_button(true)),
        ..Default::default()
    }
}

fn forget_button(has_key: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: "Forget\u{2026}",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon: Some(Icon::Logout),
        enabled: has_key,
        ..Default::default()
    }
}

fn forget_row(view: &AccountView) -> SettingRow<'static> {
    SettingRow {
        title: "Forget this account",
        help: Some("Sign out here. Your account stays; restore it with your recovery code."),
        control_w: button_width(&forget_button(view.has_key)),
        first: true,
        enabled: view.has_key,
        ..Default::default()
    }
}

fn delete_button(has_account: bool) -> ButtonProps<'static> {
    ButtonProps {
        label: "Delete account\u{2026}",
        kind: ButtonKind::DangerOutline,
        size: ButtonSize::Medium,
        icon: Some(Icon::Trash),
        enabled: has_account,
        ..Default::default()
    }
}

fn delete_row(view: &AccountView) -> SettingRow<'static> {
    SettingRow {
        title: "Delete my account",
        help: Some("Delete the account from the server. This cannot be undone."),
        control_w: button_width(&delete_button(view.nickname.is_some())),
        enabled: view.nickname.is_some(),
        ..Default::default()
    }
}

fn local_body(url: &str) -> String {
    format!("Local development server: {url}")
}

fn local_notice(body: &str) -> NoticeProps<'_> {
    NoticeProps {
        tone: ChipTone::Info,
        lead: NoticeLead::Icon(Icon::Info),
        title: None,
        body,
    }
}

/// The recovery code on one line, or on two when it does not fit `w`.
pub fn code_lines(code: &str, w: f32) -> Vec<String> {
    if text_width(code, TextStyle::BodyStrong) <= w {
        return vec![code.to_string()];
    }
    let groups: Vec<&str> = code.split('-').collect();
    let half = groups.len().div_ceil(2);
    vec![groups[..half].join("-"), groups[half..].join("-")]
}

/// The room the code box takes under the recovery row's help, at card content width `inner`.
fn code_box_h(view: &AccountView, inner: f32) -> f32 {
    let Some(code) = &view.code else {
        return 0.0;
    };
    let base = SettingRow {
        extra_h: 1.0,
        ..code_row(view, 0.0)
    };
    let w = setting_row_extra(Rect::new(0.0, 0.0, inner, 100.0), &base).w;
    2.0 * BOX_PAD
        + code_lines(code, w - 2.0 * BOX_PAD).len() as f32
            * TextStyle::BodyStrong.spec().line_height
}

/// A row of a card with the rect of its control.
pub(super) struct Placed {
    pub row: Rect,
    pub control: Rect,
}

fn place(card: Rect, rows: &[SettingRow]) -> Vec<Placed> {
    let content = settings_card_content(card);
    let heights: Vec<f32> = rows
        .iter()
        .map(|r| setting_row_height(r, content.w))
        .collect();
    stack_rows(content, &heights)
        .into_iter()
        .zip(rows)
        .map(|(row, props)| Placed {
            row,
            control: setting_row_control(row, props),
        })
        .collect()
}

fn card_h(rows: &[SettingRow], inner: f32) -> f32 {
    settings_card_height(rows.iter().map(|r| setting_row_height(r, inner)).sum())
}

/// Where everything on Community is when the account is shown.
pub(super) struct Account {
    pub notice: Option<Rect>,
    pub cards: [Rect; 4],
    pub account: Placed,
    /// "Get your space back", when there is no account.
    pub get_back: Option<Placed>,
    /// The space, devices and data cards, when there is one.
    pub space: Option<my_space::Layout>,
    pub sharing: Placed,
    pub code: Placed,
    /// The raised box of the shown recovery code.
    pub code_box: Option<Rect>,
    pub restore: Placed,
    pub forget: Placed,
    pub delete: Placed,
}

pub(super) enum Layout {
    Unavailable { card: Rect },
    Account(Box<Account>),
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let CommunityView::Available(view) = &values.community else {
        return Layout::Unavailable {
            card: Rect::new(rect.x, rect.y, rect.w, UNAVAILABLE_H),
        };
    };
    let inner = settings_card_content_w(rect.w);
    let box_h = code_box_h(view, inner);
    let local = view.local_server.as_deref().map(local_body);
    let notice_h = local
        .as_deref()
        .map(|b| notice_height(rect.w, &local_notice(b)));

    let mut account = vec![account_row(view)];
    if view.nickname.is_none() {
        account.push(get_back_row());
    }
    let sharing = [sharing_row()];
    let recovery = [code_row(view, box_h), restore_row()];
    let computer = [forget_row(view), delete_row(view)];

    let mut stack = Cards::new(Rect::new(
        rect.x,
        rect.y + notice_h.map_or(0.0, |h| h + NOTICE_GAP),
        rect.w,
        0.0,
    ));
    let account_card = stack.next(card_h(&account, inner));
    let space = view
        .space
        .as_ref()
        .map(|s| my_space::layout(s, &mut stack, inner));
    let cards = [
        account_card,
        stack.next(card_h(&sharing, inner)),
        stack.next(card_h(&recovery, inner)),
        stack.next(card_h(&computer, inner)),
    ];
    let one = |card, rows: &[SettingRow]| place(card, rows).remove(0);
    let recovery_rows = place(cards[2], &recovery);
    let computer_rows = place(cards[3], &computer);
    let code_box = (box_h > 0.0).then(|| setting_row_extra(recovery_rows[0].row, &recovery[0]));
    let mut recovery_rows = recovery_rows.into_iter();
    let mut computer_rows = computer_rows.into_iter();
    let mut account_rows = place(cards[0], &account).into_iter();
    Layout::Account(Box::new(Account {
        notice: notice_h.map(|h| Rect::new(rect.x, rect.y, rect.w, h)),
        account: account_rows.next().expect("one row"),
        get_back: account_rows.next(),
        space,
        sharing: one(cards[1], &sharing),
        code: recovery_rows.next().expect("two rows"),
        code_box,
        restore: recovery_rows.next().expect("two rows"),
        forget: computer_rows.next().expect("two rows"),
        delete: computer_rows.next().expect("two rows"),
        cards,
    }))
}

/// The height of the section's cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    match layout(values, Rect::new(0.0, 0.0, w, 0.0)) {
        Layout::Unavailable { card } => card.h,
        Layout::Account(a) => a.cards[3].bottom(),
    }
}

/// A control `w` by `h`, right-aligned in `slot` and centred on it.
fn right_in(slot: Rect, w: f32, h: f32) -> Rect {
    Rect::new(slot.right() - w, slot.y + (slot.h - h) / 2.0, w, h)
}

/// The Restore field and its button, side by side in a restore row's slot.
pub(super) fn restore_parts(slot: Rect) -> (Rect, Rect) {
    let h = ButtonSize::Medium.height();
    let button = right_in(slot, button_width(&restore_button(true)), h);
    (
        Rect::new(slot.x, slot.y + (slot.h - h) / 2.0, FIELD_W, h),
        button,
    )
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    let CommunityView::Available(view) = &values.community else {
        let Layout::Unavailable { card } = layout(values, rect) else {
            return;
        };
        paint_card(card, true);
        empty_state(
            id("unavailable"),
            card,
            Icon::Community,
            UNAVAILABLE,
            "",
            None,
            None,
        );
        return;
    };
    let Layout::Account(l) = layout(values, rect) else {
        return;
    };
    let pal = theme();

    if let (Some(r), Some(url)) = (l.notice, &view.local_server) {
        notice(r, &local_notice(&local_body(url)));
    }

    settings_card(l.cards[0], "Account");
    let row = account_row(view);
    setting_row(id("account"), l.account.row, &row);
    if let Some(nick) = &view.nickname {
        let lead = setting_row_lead(l.account.row);
        nickname_avatar(
            lead.x + lead.w / 2.0,
            lead.y + lead.h / 2.0,
            lead.w,
            nick,
            None,
        );
    }
    if let Some(m) = view.minutes {
        let label = minutes_label(m);
        let at = (
            l.account.control.right() - chip_width(&label, false),
            l.account.control.y + (l.account.control.h - CHIP_H) / 2.0,
        );
        chip(at, &label, ChipTone::Accent, false);
    }

    if let Some(p) = &l.get_back {
        setting_row(id("get_back"), p.row, &get_back_row());
        let rect = right_in(
            p.control,
            button_width(&get_back_button()),
            ButtonSize::Medium.height(),
        );
        if button(id("get_back_button"), rect, &get_back_button()).clicked {
            out.interactions.push(SettingsInteraction::GetSpaceBack);
        }
    }
    if let (Some(s), Some(sl)) = (&view.space, &l.space) {
        my_space::draw(ui, s, sl, out);
    }

    settings_card(l.cards[1], "Sharing");
    if let Some(on) = toggle_row(
        id("share"),
        l.sharing.row,
        &sharing_row(),
        view.share_scores,
    ) {
        out.interactions.push(SettingsInteraction::ShareScores(on));
    }

    settings_card(l.cards[2], "Recovery code");
    let box_h = l.code_box.map_or(0.0, |b| b.h);
    setting_row(id("code"), l.code.row, &code_row(view, box_h));
    let shown = view.code.is_some();
    let rect = right_in(
        l.code.control,
        button_width(&code_button(shown, view.has_key)),
        ButtonSize::Medium.height(),
    );
    if button(id("code_toggle"), rect, &code_button(shown, view.has_key)).clicked {
        out.interactions
            .push(SettingsInteraction::ToggleRecoveryCode);
    }
    if let (Some(b), Some(code)) = (l.code_box, &view.code) {
        draw_rounded_rectangle(b.x, b.y, b.w, b.h, radius::CONTROL, c(pal.surface_raised));
        let style = TextStyle::BodyStrong;
        for (i, line) in code_lines(code, b.w - 2.0 * BOX_PAD).iter().enumerate() {
            let line = ellipsize(line, style, b.w - 2.0 * BOX_PAD);
            draw_styled(
                &line,
                b.x + BOX_PAD,
                b.y + BOX_PAD + i as f32 * style.spec().line_height,
                style,
                c(pal.text),
            );
        }
    }
    setting_row(id("restore"), l.restore.row, &restore_row());
    let (field, restore) = restore_parts(l.restore.control);
    let entered = text_field(
        id("restore_field"),
        field,
        &mut ui.community.restore,
        None,
        true,
    )
    .clicked;
    let typed = !ui.community.restore.text.trim().is_empty();
    let pressed = button(id("restore_button"), restore, &restore_button(typed)).clicked;
    if (entered || pressed) && typed {
        out.interactions.push(SettingsInteraction::RestoreAccount(
            ui.community.restore.text.trim().to_string(),
        ));
        ui.community.restore.text.clear();
    }

    settings_card(l.cards[3], "On this computer");
    setting_row(id("forget"), l.forget.row, &forget_row(view));
    let rect = right_in(
        l.forget.control,
        button_width(&forget_button(view.has_key)),
        ButtonSize::Medium.height(),
    );
    if button(id("forget_button"), rect, &forget_button(view.has_key)).clicked {
        ui.ask_forget();
    }
    setting_row(id("delete"), l.delete.row, &delete_row(view));
    let has_account = view.nickname.is_some();
    let rect = right_in(
        l.delete.control,
        button_width(&delete_button(has_account)),
        ButtonSize::Medium.height(),
    );
    if button(id("delete_button"), rect, &delete_button(has_account)).clicked
        && let Some(nick) = &view.nickname
    {
        ui.ask_delete_account(nick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::community::Op;
    use crate::community::client::ClientError;

    fn credits(secs: i64) -> Response {
        Response::Credits(community_proto::credits::Credits {
            balance_secs: secs,
            packs: Vec::new(),
            transcription_available: true,
        })
    }

    #[test]
    fn the_worker_answers_become_the_messages_of_today() {
        let mut page = CommunityPage::default();
        assert_eq!(page.apply(&credits(2520)), None);
        assert_eq!(page.balance_secs, Some(2520));
        page.begin_restore();
        assert_eq!(
            page.apply(&Response::NoAccount).as_deref(),
            Some("No account is registered for this code")
        );
        let failed = Response::Failed {
            op: Op::Account,
            error: ClientError::Unreachable,
        };
        assert_eq!(
            page.apply(&failed),
            Some(user_message(&ClientError::Unreachable))
        );
        assert_eq!(page.apply(&Response::StatsPushed), None);
    }

    #[test]
    fn only_an_explicit_restore_says_restored_and_a_refresh_is_quiet() {
        let account = || Response::Account {
            account: community_proto::api::Account {
                nickname: "moonlit_keys".into(),
                public_key: "00".into(),
            },
            recovery_code: None,
        };
        let mut page = CommunityPage::default();
        // A background refresh (opening the page with a key) answers with no toast.
        assert_eq!(page.apply(&account()), None);
        assert_eq!(page.apply(&Response::NoAccount), None);
        // The player's own restore does, once.
        page.begin_restore();
        assert_eq!(page.apply(&account()).as_deref(), Some("Account restored"));
        assert_eq!(page.apply(&account()), None);
        // A failed restore says why and does not leave the next refresh loud.
        page.begin_restore();
        assert!(
            page.apply(&Response::Failed {
                op: Op::Account,
                error: ClientError::Unreachable
            })
            .is_some()
        );
        assert_eq!(page.apply(&account()), None);
    }

    fn device(key: &str) -> Device {
        Device {
            device_key: key.into(),
            name: "Mac".into(),
            last_seen: 0,
            this_device: key == "aa",
        }
    }

    #[test]
    fn a_link_code_goes_once_a_new_computer_shows_and_is_polled_at_a_safe_pace() {
        let mut page = CommunityPage::default();
        page.apply(&Response::Devices(vec![device("aa")]));
        assert!(page.begin_link());
        assert!(!page.begin_link(), "one request at a time");
        page.apply(&Response::LinkCode(LinkCode {
            code: "K7MQ-3XPD".into(),
            expires_at: i64::MAX,
        }));
        assert_eq!(page.apply(&Response::Devices(vec![device("aa")])), None);
        assert!(page.link.is_some());
        let message = page.apply(&Response::Devices(vec![device("aa"), device("bb")]));
        assert_eq!(message.as_deref(), Some("The new device is linked"));
        assert!(page.link.is_none());

        let start = Instant::now();
        page.last_devices = None;
        let asked = (0..600)
            .filter(|s| page.poll_due(start + Duration::from_millis(s * 100)))
            .count();
        assert!(asked <= 12, "{asked} in a minute");
    }

    #[test]
    fn a_saved_copy_and_its_failure_have_a_result_line() {
        let mut page = CommunityPage::default();
        page.begin_export();
        page.apply(&Response::Exported {
            path: PathBuf::from("/tmp/space.zip"),
            missing: 2,
        });
        assert_eq!(
            page.export_line.as_deref(),
            Some("Saved as space.zip. 2 songs could not be included.")
        );
        page.apply(&Response::Failed {
            op: Op::Export,
            error: ClientError::BadResponse("disk full".into()),
        });
        assert!(page.export_line.as_deref().unwrap().starts_with("Couldn't"));
    }

    #[test]
    fn forgetting_or_deleting_hides_the_code_that_was_shown() {
        for (response, message) in [
            (Response::Forgotten, "This computer forgot the account"),
            (Response::AccountRemoved, "Your account was deleted"),
        ] {
            let mut page = CommunityPage::default();
            page.toggle_code(|| Some("ABCD-EFGH".into()));
            assert_eq!(page.code.as_deref(), Some("ABCD-EFGH"));
            assert_eq!(page.apply(&response).as_deref(), Some(message));
            assert_eq!(page.code, None);
        }
    }

    #[test]
    fn the_code_toggles_and_stays_hidden_without_a_key() {
        let mut page = CommunityPage::default();
        page.toggle_code(|| None);
        assert_eq!(page.code, None);
        page.toggle_code(|| Some("ABCD".into()));
        assert!(page.code.is_some());
        page.toggle_code(|| unreachable!("hiding reads nothing"));
        assert_eq!(page.code, None);
    }

    #[test]
    fn a_long_recovery_code_wraps_on_a_group_boundary() {
        let code = "ABCD-EFGH-IJKL-MNOP-QRST-UVWX-YZ23";
        assert_eq!(code_lines(code, 10_000.0), [code]);
        let lines = code_lines(code, 100.0);
        assert_eq!(lines, ["ABCD-EFGH-IJKL-MNOP", "QRST-UVWX-YZ23"]);
        assert_eq!(lines.join("-"), code);
    }
}
