//! Community: this computer's account, sharing, the recovery code, and signing out or
//! deleting. The server is built into the game, so a build without one shows a note.
//!
//! [`CommunityPage`] keeps what the page remembers between frames and takes the worker's
//! answers; the requests go out in `update`, never from `render`.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::controls::{TOGGLE_W, stack_rows, toggle_row};
use super::data::{AccountView, CommunityView, Values};
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::community::server_url::UNAVAILABLE;
use crate::community::{Request, Response};
use crate::context::Context;
use crate::gfx::{draw_rounded_rectangle, draw_styled, ellipsize, text_width};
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

const NOTICE_GAP: f32 = space::CARD_GAP;
const FIELD_W: f32 = 300.0;
const FIELD_GAP: f32 = space::S12;
const BOX_PAD: f32 = space::S12;
const UNAVAILABLE_H: f32 = 320.0;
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
            Response::AccountRemoved => {
                self.code = None;
                Some("Your account was deleted".to_string())
            }
            Response::Forgotten => {
                self.code = None;
                Some("This computer forgot the account".to_string())
            }
            Response::Failed { error, .. } => {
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
        })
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
        help: Some("Restores this account on another computer. Keep it private."),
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

    let account = [account_row(view)];
    let sharing = [sharing_row()];
    let recovery = [code_row(view, box_h), restore_row()];
    let computer = [forget_row(view), delete_row(view)];

    let mut stack = Cards::new(Rect::new(
        rect.x,
        rect.y + notice_h.map_or(0.0, |h| h + NOTICE_GAP),
        rect.w,
        0.0,
    ));
    let cards = [
        stack.next(card_h(&account, inner)),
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
    Layout::Account(Box::new(Account {
        notice: notice_h.map(|h| Rect::new(rect.x, rect.y, rect.w, h)),
        account: one(cards[0], &account),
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
