//! The Community page: browse, download, share and report songs and courses.

pub mod data;
pub mod list;
pub mod nickname_form;
pub mod players;
pub mod share_form;
pub mod view;

use crate::NeothesiaEvent;
use crate::community::client::ClientError;
use crate::community::server_url::server_url;
use crate::community::share::{ShareTarget, prepare_course_share, prepare_song_share, user_courses};
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::gfx::{KeyCode, MouseButton, draw_styled, draw_styled_ellipsized, raw_mouse_button_pressed, wrap_lines};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button};
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::shell::{SidebarItem, content_rect};
use crate::ui::theme::{c, theme};
use crate::virtual_resolution::vmouse;
use community_proto::api::{ApiErrorCode, ItemSummary, Report, ReportReason};
use data::Tab;
use list::{ListAction, ListState, Step};
use neothesia_core::design::studio::TextStyle;
use nickname_form::{NickAction, NicknameForm};
use players::{PlayersAction, PlayersState, ProfileState};
use share_form::{FormAction, ShareForm};
use std::time::Duration;

pub use share_form::RIGHTS_TEXT;

/// The line shown for a failed request. Every error code has its own text.
pub fn user_message(e: &ClientError) -> String {
    match e {
        ClientError::Unreachable => "Can't reach the server".to_string(),
        ClientError::BadResponse(m) => format!("Something went wrong: {m}"),
        ClientError::Api(api) => match api.code {
            ApiErrorCode::ClockSkew => "Check your computer's clock".to_string(),
            ApiErrorCode::Struck => {
                "This song was removed after a report and can't be shared again".to_string()
            }
            ApiErrorCode::AlreadyShared => match &api.existing {
                Some(item) => format!("Already shared by {}", item.uploader),
                None => "Already shared".to_string(),
            },
            ApiErrorCode::RightsRequired => RIGHTS_TEXT.to_string(),
            ApiErrorCode::NicknameTaken => "That nickname is taken".to_string(),
            ApiErrorCode::UploadBlocked => "Sharing is blocked for this account".to_string(),
            ApiErrorCode::NicknameInvalid => {
                "A nickname has 3 to 20 letters, digits, - or _".to_string()
            }
            ApiErrorCode::BadSignature => "The server did not accept this account's key".to_string(),
            ApiErrorCode::Replay => "That request was sent twice, please try again".to_string(),
            ApiErrorCode::RateLimited => "Too many requests, try again in a minute".to_string(),
            ApiErrorCode::Banned => "This account has been banned".to_string(),
            ApiErrorCode::InvalidFile => "The server refused this file".to_string(),
            ApiErrorCode::TooLarge => "That file is too large to share".to_string(),
            ApiErrorCode::NotFound => "Not found on the server".to_string(),
            ApiErrorCode::NotOwner => "That belongs to another account".to_string(),
            ApiErrorCode::InvalidScore => "The server did not accept this score".to_string(),
            ApiErrorCode::InsufficientCredits => "Not enough minutes, buy more first".to_string(),
            ApiErrorCode::Busy => "Transcription is busy, try again in a few minutes".to_string(),
            ApiErrorCode::NoAudio => "No sound was found in the recording".to_string(),
            ApiErrorCode::TooLong => "That recording is longer than 10 minutes".to_string(),
            ApiErrorCode::TranscriptionUnavailable => {
                "Transcription is not available right now".to_string()
            }
            ApiErrorCode::Unknown => "The server had a problem, try again later".to_string(),
        },
    }
}

/// The answers this scene takes while it is the open page: its own, plus Following and the
/// feed (which `is_community_scene` leaves to the Profile page, a page that is not open then).
/// Board, transcription and score answers stay in the inbox for their pages.
fn is_for_this_scene(r: &Response) -> bool {
    r.is_community_scene() || matches!(r, Response::FollowingList(_) | Response::FeedItems(_))
}

/// What to do once an account exists.
#[derive(Clone)]
enum Next {
    /// Just sign in (the header pill).
    SignIn,
    Share,
    Report(ItemSummary),
}

/// The dialog drawn over the page.
#[derive(Clone, Debug, PartialEq)]
enum CommunityDialog {
    Nickname,
    /// Shown once, right after the account was made.
    RecoveryCode(String),
    Share,
    Report(ItemSummary),
}

/// The dialogs and the steps between them. Pure of `Context`, so the order can be tested.
struct Dialogs {
    open: Option<CommunityDialog>,
    nickname: NicknameForm,
    share: Option<ShareForm>,
    /// Where to go once the account check (or creation) is done.
    next: Option<Next>,
    awaiting_account: bool,
}

impl Dialogs {
    fn new() -> Self {
        Self { open: None, nickname: NicknameForm::new(), share: None, next: None, awaiting_account: false }
    }

    /// Continue with `next` once an account is known. When this computer has a key but the
    /// account has not been looked up yet, it is asked for first: returns true then.
    fn ask(&mut self, has_account: bool, has_key: bool, next: Next) -> bool {
        if !has_account && has_key {
            self.next = Some(next);
            self.awaiting_account = true;
            true
        } else {
            self.go(has_account, next);
            false
        }
    }

    fn go(&mut self, has_account: bool, next: Next) {
        if !has_account {
            self.next = Some(next);
            self.open = Some(CommunityDialog::Nickname);
            return;
        }
        self.open = match next {
            Next::SignIn => None,
            Next::Share if self.share.is_some() => Some(CommunityDialog::Share),
            Next::Share => None,
            Next::Report(item) => Some(CommunityDialog::Report(item)),
        };
    }

    /// The account lookup finished (found or not): carry on with what was asked.
    fn lookup_done(&mut self, has_account: bool) {
        if self.awaiting_account {
            self.awaiting_account = false;
            if let Some(next) = self.next.take() {
                self.go(has_account, next);
            }
        }
    }

    /// An account answer; a recovery code means it was just made.
    fn account(&mut self, recovery_code: Option<String>, has_account: bool) {
        self.nickname.error = None;
        if let Some(code) = recovery_code {
            self.open = Some(CommunityDialog::RecoveryCode(code));
            self.awaiting_account = false;
        } else {
            self.lookup_done(has_account);
        }
    }

    fn finish_recovery(&mut self, has_account: bool) {
        match self.next.take() {
            Some(next) => self.go(has_account, next),
            None => self.open = None,
        }
    }

    fn cancel_nickname(&mut self) {
        self.next = None;
        self.open = None;
    }
}

/// The lists the Players tab shows besides the search; asked for when it opens and after every
/// follow or unfollow.
fn players_refresh() -> Vec<Request> {
    vec![Request::Following, Request::Feed]
}

/// Switch to `to` and say what to ask for: `switch_tab`'s requests, and on Players also the
/// Following list and the feed.
fn tab_requests(tab: &mut Tab, list: &mut ListState, players_loaded: bool, to: Tab) -> Vec<Request> {
    let mut requests = switch_tab(tab, list, players_loaded, to);
    if to == Tab::Players {
        requests.extend(players_refresh());
    }
    requests
}

/// Switch to `to`: the requests that tab needs (the list of the other kind, or the first
/// player search).
fn switch_tab(tab: &mut Tab, list: &mut ListState, players_loaded: bool, to: Tab) -> Vec<Request> {
    *tab = to;
    let kind = match to {
        Tab::Songs => community_proto::api::ItemKind::Song,
        Tab::Courses => community_proto::api::ItemKind::Course,
        Tab::Players if players_loaded => return Vec::new(),
        Tab::Players => return vec![Request::Players(String::new())],
    };
    if list.kind == kind {
        return Vec::new();
    }
    list.set_kind(kind);
    vec![list.request()]
}

pub struct CommunityScene {
    tab: Tab,
    ui: view::CommunityUi,
    list: ListState,
    players: PlayersState,
    /// The profile open on the Players tab.
    profile: ProfileState,
    dlg: Dialogs,
    error: Option<(String, bool)>,
}

impl CommunityScene {
    /// The scene before anything is asked of the server.
    fn blank() -> Self {
        Self {
            tab: Tab::Songs,
            ui: view::CommunityUi::default(),
            list: ListState::new(),
            players: PlayersState::new(),
            profile: ProfileState::default(),
            dlg: Dialogs::new(),
            error: None,
        }
    }

    pub fn new(ctx: &mut Context, target: Option<ShareTarget>) -> Self {
        let mut scene = Self::blank();
        if server_url().is_some() {
            ctx.community.submit(Request::Info);
            ctx.community.submit(scene.list.request());
            // The header pill reads the nickname.
            if target.is_none() && ctx.community.account.is_none() && ctx.community.has_key {
                ctx.community.submit(Request::LoadAccount);
            }
        }
        if let Some(target) = target {
            match prepare_share(&target) {
                Ok(form) => {
                    scene.dlg.share = Some(form);
                    scene.request_account_then(ctx, Next::Share);
                }
                Err(m) => scene.error = Some((m, false)),
            }
        }
        scene
    }

    /// Open the page on a player's profile (from the Profile page).
    pub fn for_player(ctx: &mut Context, nickname: String) -> Self {
        let mut scene = Self::new(ctx, None);
        let requests = scene.show_player(nickname);
        if server_url().is_some() {
            for r in requests {
                ctx.community.submit(r);
            }
        }
        scene
    }

    /// Open on Players with `nickname`'s profile loading; returns what to ask for.
    fn show_player(&mut self, nickname: String) -> Vec<Request> {
        self.tab = Tab::Players;
        self.profile.open(nickname.clone());
        let mut requests = vec![Request::Players(String::new())];
        requests.extend(players_refresh());
        requests.push(Request::Player(nickname));
        requests
    }

    /// What the player chose on the Players tab or its profile; returns what to ask for.
    fn players_step(&mut self, action: PlayersAction) -> Vec<Request> {
        match action {
            PlayersAction::Search(q) => {
                self.players.error = None;
                vec![Request::Players(q)]
            }
            PlayersAction::Open(n) => {
                self.profile.open(n.clone());
                vec![Request::Player(n)]
            }
            PlayersAction::Follow(n) => vec![Request::Follow(n)],
            PlayersAction::Unfollow(n) => vec![Request::Unfollow(n)],
            PlayersAction::CloseProfile => {
                self.profile.close();
                Vec::new()
            }
        }
    }

    /// A follow or unfollow went through: the rows change and the lists are asked for again.
    fn on_followed(&mut self, nickname: &str, followed: bool) -> Vec<Request> {
        self.players.apply_followed(nickname, followed);
        self.profile.apply_followed(nickname, followed);
        players_refresh()
    }

    /// A Players request failed: the profile that was loading says so, else the tab shows it.
    /// Returns a line for a toast when the failure belongs to an open profile.
    fn players_failed(&mut self, message: String) -> Option<String> {
        if self.profile.fail(message.clone()) {
            None
        } else if self.profile.is_open() {
            Some(message)
        } else {
            self.players.error = Some(message);
            None
        }
    }

    /// Escape closes an open profile before Back sees it (a dialog or menu goes first).
    fn close_profile_on_escape(&mut self) -> bool {
        let open = self.dlg.open.is_none() && self.tab == Tab::Players && self.profile.is_open() && !self.ui.overlays.is_open();
        if open && focus::consume(KeyCode::Escape) {
            self.profile.close();
            return true;
        }
        false
    }

    fn request_account_then(&mut self, ctx: &mut Context, next: Next) {
        if self.dlg.ask(ctx.community.account.is_some(), ctx.community.has_key, next) {
            ctx.community.submit(Request::LoadAccount);
        }
    }

    fn refresh(&mut self, ctx: &mut Context) {
        self.error = None;
        ctx.community.submit(self.list.request());
    }

    fn apply(&mut self, ctx: &mut Context, response: Response) {
        let has_account = ctx.community.account.is_some();
        match response {
            Response::Info(_) | Response::Forgotten | Response::AccountRemoved => {}
            Response::Account { recovery_code, .. } => self.dlg.account(recovery_code, has_account),
            Response::NoAccount => self.dlg.lookup_done(has_account),
            Response::Listed { kind, page, downloaded } => {
                self.error = None;
                self.list.apply_page(kind, page, downloaded);
            }
            Response::Downloaded { id, version, .. } => {
                self.list.mark_downloaded(&id, version);
            }
            Response::Shared(_) => {
                self.dlg.share = None;
                self.dlg.open = None;
                self.refresh(ctx);
            }
            Response::Reported => {
                ctx.toast.show("Report sent, thank you".to_string());
                self.dlg.open = None;
            }
            Response::PlayerResults { query, players } => self.players.apply_results(query, players),
            Response::PlayerProfile(p) => self.profile.apply(*p),
            Response::FollowingList(list) => self.players.apply_following(list),
            Response::FeedItems(items) => self.players.apply_feed(items),
            Response::Followed { nickname, followed } => {
                for r in self.on_followed(&nickname, followed) {
                    ctx.community.submit(r);
                }
            }
            Response::Failed { op, error } => self.apply_failure(ctx, op, &error),
            _ => {}
        }
    }

    fn apply_failure(&mut self, ctx: &mut Context, op: Op, error: &ClientError) {
        match (op, &self.dlg.open) {
            (Op::Players, _) if self.tab == Tab::Players => {
                if let Some(line) = self.players_failed(user_message(error)) {
                    ctx.toast.show(line);
                }
            }
            (Op::Players | Op::Submit | Op::Stats, _) => {}
            (Op::Account, Some(CommunityDialog::Nickname)) => self.dlg.nickname.apply_error(error),
            (Op::Share, Some(CommunityDialog::Share)) => {
                if let Some(f) = self.dlg.share.as_mut() {
                    f.submitting = false;
                    f.error = Some(user_message(error));
                }
            }
            _ => {
                self.error = Some(list::error_line(error));
                if op == Op::Account {
                    self.dlg.lookup_done(ctx.community.account.is_some());
                }
            }
        }
        if op == Op::Report {
            self.dlg.open = None;
        }
    }

    fn handle_list_action(&mut self, ctx: &mut Context, action: ListAction) {
        let downloading = matches!(action, ListAction::Download(_));
        match self.list.act(action) {
            Step::Nothing => {}
            Step::Send(requests) => {
                self.error = None;
                if downloading {
                    ctx.toast.show("Downloading...".to_string());
                }
                for r in requests {
                    ctx.community.submit(r);
                }
            }
            Step::Report(item) => self.request_account_then(ctx, Next::Report(item)),
        }
    }

    fn handle_outcome(&mut self, ctx: &mut Context, out: view::Outcome) {
        if let Some(to) = out.tab {
            let requests = tab_requests(&mut self.tab, &mut self.list, self.players.loaded, to);
            if to != Tab::Players && !requests.is_empty() {
                self.error = None;
            }
            for r in requests {
                ctx.community.submit(r);
            }
        }
        if let Some(action) = out.list {
            self.handle_list_action(ctx, action);
        }
        if let Some(action) = out.players {
            for r in self.players_step(action) {
                ctx.community.submit(r);
            }
        }
        if out.sign_in {
            self.request_account_then(ctx, Next::SignIn);
        }
    }
}

/// Read what the player wants to share and build its form.
fn prepare_share(target: &ShareTarget) -> Result<ShareForm, String> {
    match target {
        ShareTarget::Song(path) => {
            let (bytes, meta) = prepare_song_share(path)?;
            Ok(ShareForm::for_song(bytes, &meta))
        }
        ShareTarget::Course(id) => {
            let (course, text) = user_courses()
                .into_iter()
                .find(|(c, _)| &c.id == id)
                .ok_or_else(|| "Only courses you made yourself can be shared".to_string())?;
            let share = prepare_course_share(&course, &text)?;
            Ok(ShareForm::for_course(&course.title, &course.description, share))
        }
    }
}


impl PlyScene for CommunityScene {
    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Community)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Community)
    }

    fn on_reselect(&mut self) {
        self.list.scroll_top = true;
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        for response in ctx.community.poll_where(is_for_this_scene) {
            self.apply(ctx, response);
        }
        None
    }

    fn render(&mut self, ctx: &mut Context) {
        self.close_profile_on_escape();
        let account = ctx.community.account.clone();
        let contact = ctx.community.takedown_contact.clone();
        let props = view::Props {
            server: server_url().is_some(),
            error: self.error.as_ref(),
            contact: contact.as_deref(),
            account: account.as_ref(),
            now: crate::progress::clock_now().0,
        };
        let out = view::draw(&mut self.ui, &mut self.list, &mut self.players, &self.profile, self.tab, &props, content_rect());
        self.handle_outcome(ctx, out);
        self.render_dialog(ctx);
    }
}

impl CommunityScene {
    /// The open dialog, drawn in a form modal over the page.
    fn render_dialog(&mut self, ctx: &mut Context) {
        let Some(dialog) = self.dlg.open.clone() else { return };
        // The legacy fields inside read the raw pointer: the modal hides it from legacy code.
        let (mx, my) = vmouse();
        let raw = (mx, my, raw_mouse_button_pressed(MouseButton::Left));
        let id = WidgetId::new("community-dialog");
        match dialog {
            CommunityDialog::Nickname => {
                let mut action = NickAction::None;
                let spec = FormModal { title: "Choose a nickname".into(), width: 700.0, dismissable: true };
                let res = form_modal(id, &spec, 240.0, |body| {
                    action = self.dlg.nickname.render_form(body.x, body.y + 16.0, raw);
                });
                match action {
                    NickAction::Submit => {
                        if let Some(req) = self.dlg.nickname.submit() {
                            ctx.community.submit(req);
                        }
                    }
                    NickAction::Cancel => self.dlg.cancel_nickname(),
                    NickAction::None if res.dismissed => self.dlg.cancel_nickname(),
                    NickAction::None => {}
                }
            }
            CommunityDialog::RecoveryCode(code) => {
                let mut saved = false;
                let spec = FormModal { title: "Your account is ready".into(), width: 560.0, dismissable: false };
                form_modal(id, &spec, 220.0, |body| saved = recovery_body(body, &code));
                if saved {
                    self.dlg.finish_recovery(ctx.community.account.is_some());
                }
            }
            CommunityDialog::Share => {
                let Some(form) = self.dlg.share.as_mut() else {
                    self.dlg.open = None;
                    return;
                };
                let mut action = FormAction::None;
                let spec = FormModal { title: form.heading().into(), width: 720.0, dismissable: !form.submitting };
                let res = form_modal(id, &spec, 540.0, |body| action = form.render(body.x, body.y, raw));
                match action {
                    FormAction::Submit => {
                        if let Some(req) = form.take_request() {
                            ctx.community.submit(req);
                        }
                    }
                    FormAction::Cancel => self.cancel_share(),
                    FormAction::None if res.dismissed => self.cancel_share(),
                    FormAction::None => {}
                }
            }
            CommunityDialog::Report(item) => {
                let busy = ctx.community.busy();
                let mut chosen = None;
                let mut cancel = false;
                let spec = FormModal { title: "Report a problem".into(), width: 560.0, dismissable: true };
                let res = form_modal(id, &spec, 340.0, |body| (chosen, cancel) = report_body(body, &item, busy));
                if let Some(reason) = chosen {
                    ctx.community.submit(Request::Report(Report {
                        kind: item.kind,
                        id: item.id.clone(),
                        reason,
                        note: None,
                    }));
                } else if cancel || res.dismissed {
                    self.dlg.open = None;
                }
            }
        }
    }

    fn cancel_share(&mut self) {
        self.dlg.share = None;
        self.dlg.open = None;
    }
}

const DIALOG_BUTTON_H: f32 = 48.0;

fn dialog_button(id: WidgetId, rect: Rect, label: &str, kind: ButtonKind) -> bool {
    button(id, rect, &ButtonProps { label, kind, size: ButtonSize::Medium, ..ButtonProps::default() }).clicked
}

/// The recovery code and "I saved it"; true once it is clicked.
fn recovery_body(body: Rect, code: &str) -> bool {
    let p = theme();
    let id = WidgetId::new("community-recovery");
    let mut y = body.y;
    draw_styled("Your recovery code:", body.x, y, TextStyle::Body, c(p.text_muted));
    y += TextStyle::Body.spec().line_height + 8.0;
    draw_styled_ellipsized(code, body.x, y, body.w, TextStyle::H2, c(p.accent_text));
    y += TextStyle::H2.spec().line_height + 16.0;
    for line in wrap_lines("Save this code to restore your account on another computer", TextStyle::Body, body.w, None) {
        draw_styled(&line, body.x, y, TextStyle::Body, c(p.text));
        y += TextStyle::Body.spec().line_height;
    }
    let rect = Rect::new(body.x, body.bottom() - DIALOG_BUTTON_H, 160.0, DIALOG_BUTTON_H);
    dialog_button(id.with("saved"), rect, "I saved it", ButtonKind::Primary)
}

const REPORT_REASONS: [(&str, ReportReason); 4] = [
    ("Rights problem (copyright)", ReportReason::Copyright),
    ("Broken file", ReportReason::Broken),
    ("Offensive", ReportReason::Offensive),
    ("Something else", ReportReason::Other),
];

/// The item, the four reasons and Cancel; returns the chosen reason, and whether Cancel was clicked.
fn report_body(body: Rect, item: &ItemSummary, busy: bool) -> (Option<ReportReason>, bool) {
    let p = theme();
    let id = WidgetId::new("community-report");
    draw_styled_ellipsized(&format!("{} (by {})", item.title, item.uploader), body.x, body.y, body.w, TextStyle::Body, c(p.text_muted));
    let mut y = body.y + TextStyle::Body.spec().line_height + 16.0;
    let mut chosen = None;
    for (i, (label, reason)) in REPORT_REASONS.into_iter().enumerate() {
        let rect = Rect::new(body.x, y, body.w, DIALOG_BUTTON_H);
        if dialog_button(id.with(i), rect, label, ButtonKind::Secondary) {
            chosen = Some(reason);
        }
        y += DIALOG_BUTTON_H + 12.0;
    }
    let cancel = dialog_button(id.with("cancel"), Rect::new(body.x, y, 160.0, DIALOG_BUTTON_H), "Cancel", ButtonKind::Ghost);
    if busy {
        draw_styled("Sending...", body.x + 180.0, y + 12.0, TextStyle::Small, c(p.text_muted));
    }
    (chosen, cancel)
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::{ApiError, ItemKind};

    fn api(code: ApiErrorCode, existing: Option<ItemSummary>) -> ClientError {
        ClientError::Api(ApiError { code, message: "server text".into(), existing })
    }

    fn item() -> ItemSummary {
        ItemSummary {
            kind: ItemKind::Song,
            id: "a".into(),
            title: "Clair de Lune".into(),
            subtitle: "Claude Debussy".into(),
            difficulty: 3,
            tags: vec![],
            uploader: "velvetkeys".into(),
            downloads: 1,
            uploaded_at: 0,
            version: 1,
        }
    }

    fn share_form() -> ShareForm {
        let meta = community_proto::api::ShareMeta {
            title: "Tune".into(),
            subtitle: "Someone".into(),
            difficulty: 2,
            tags: vec![],
            rights_confirmed: false,
        };
        ShareForm::for_song(vec![1], &meta)
    }

    #[test]
    fn report_opens_its_dialog_once_there_is_an_account() {
        let mut d = Dialogs::new();
        assert!(!d.ask(true, true, Next::Report(item())));
        assert_eq!(d.open, Some(CommunityDialog::Report(item())));
    }

    #[test]
    fn a_key_without_a_looked_up_account_is_asked_for_first() {
        let mut d = Dialogs::new();
        assert!(d.ask(false, true, Next::Report(item())), "the lookup is sent");
        assert_eq!(d.open, None);
        d.lookup_done(true);
        assert_eq!(d.open, Some(CommunityDialog::Report(item())));
        // No account behind the key: the nickname comes next.
        let mut d = Dialogs::new();
        assert!(d.ask(false, true, Next::Report(item())));
        d.lookup_done(false);
        assert_eq!(d.open, Some(CommunityDialog::Nickname));
    }

    #[test]
    fn sharing_without_an_account_goes_nickname_recovery_code_then_share() {
        let mut d = Dialogs::new();
        d.share = Some(share_form());
        assert!(!d.ask(false, false, Next::Share));
        assert_eq!(d.open, Some(CommunityDialog::Nickname));
        d.account(Some("CODE-1234".into()), true);
        assert_eq!(d.open, Some(CommunityDialog::RecoveryCode("CODE-1234".into())));
        d.finish_recovery(true);
        assert_eq!(d.open, Some(CommunityDialog::Share));
    }

    #[test]
    fn cancelling_the_nickname_leaves_no_dialog_open() {
        let mut d = Dialogs::new();
        d.share = Some(share_form());
        d.ask(false, false, Next::Share);
        d.cancel_nickname();
        assert_eq!(d.open, None);
        assert!(d.next.is_none());
    }

    #[test]
    fn sign_in_ends_after_the_account_is_made() {
        let mut d = Dialogs::new();
        d.ask(false, false, Next::SignIn);
        assert_eq!(d.open, Some(CommunityDialog::Nickname));
        d.account(Some("CODE".into()), true);
        d.finish_recovery(true);
        assert_eq!(d.open, None);
    }

    use crate::ui::kit::testing::{frame, keys};
    use community_proto::api::{PlayerProfile, Scope};

    fn profile(nick: &str) -> PlayerProfile {
        PlayerProfile {
            nickname: nick.into(),
            level: 3,
            current_streak: 1,
            best_streak: 2,
            followers: 4,
            following: 1,
            best: vec![],
            followed: false,
        }
    }

    #[test]
    fn opening_players_asks_for_following_and_the_feed_once_each() {
        for loaded in [false, true] {
            let mut tab = Tab::Songs;
            let mut list = ListState::new();
            let requests = tab_requests(&mut tab, &mut list, loaded, Tab::Players);
            let count = |f: fn(&Request) -> bool| requests.iter().filter(|r| f(r)).count();
            assert_eq!(tab, Tab::Players);
            assert_eq!(count(|r| matches!(r, Request::Following)), 1);
            assert_eq!(count(|r| matches!(r, Request::Feed)), 1);
            assert_eq!(count(|r| matches!(r, Request::Players(q) if q.is_empty())), usize::from(!loaded), "the first search only once");
            // The other tabs ask for neither.
            let requests = tab_requests(&mut tab, &mut list, loaded, Tab::Courses);
            assert!(!requests.iter().any(|r| matches!(r, Request::Following | Request::Feed)));
        }
    }

    #[test]
    fn follow_asks_to_follow_and_the_answer_asks_for_both_lists_again() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        assert!(matches!(&scene.players_step(PlayersAction::Follow("ann".into()))[..], [Request::Follow(n)] if n == "ann"));
        assert!(matches!(&scene.players_step(PlayersAction::Unfollow("ann".into()))[..], [Request::Unfollow(n)] if n == "ann"));
        scene.players.apply_results(String::new(), vec![community_proto::api::PlayerSummary { nickname: "ann".into(), followed: false }]);
        let refresh = scene.on_followed("ann", true);
        assert!(matches!(&refresh[..], [Request::Following, Request::Feed]));
        assert!(scene.players.results[0].followed);
    }

    #[test]
    fn a_row_click_asks_for_that_profile_which_then_shows() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        let requests = scene.players_step(PlayersAction::Open("ann".into()));
        assert!(matches!(&requests[..], [Request::Player(n)] if n == "ann"));
        assert!(scene.profile.is_open() && scene.profile.loading, "the page opens while it loads");
        scene.profile.apply(profile("ann"));
        assert!(scene.profile.data.is_some() && !scene.profile.loading);
        // Back from the profile asks for nothing.
        assert!(scene.players_step(PlayersAction::CloseProfile).is_empty());
        assert!(!scene.profile.is_open());
    }

    #[test]
    fn escape_closes_the_profile_and_is_not_left_for_back() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        scene.profile.open("ann".into());
        let mut back_sees_escape = true;
        frame(keys(&[KeyCode::Escape]), || {
            assert!(scene.close_profile_on_escape());
            back_sees_escape = focus::consume(KeyCode::Escape);
        });
        assert!(!scene.profile.is_open());
        assert!(!back_sees_escape, "Escape was used up");
        // With no profile open, Escape goes on to Back.
        frame(keys(&[KeyCode::Escape]), || {
            assert!(!scene.close_profile_on_escape());
            assert!(focus::consume(KeyCode::Escape));
        });
        // A dialog takes it first.
        scene.profile.open("ann".into());
        scene.dlg.open = Some(CommunityDialog::Nickname);
        frame(keys(&[KeyCode::Escape]), || assert!(!scene.close_profile_on_escape()));
        assert!(scene.profile.is_open());
        crate::ui::kit::reset();
    }

    #[test]
    fn show_player_opens_on_players_with_the_profile_loading() {
        let mut scene = CommunityScene::blank();
        let requests = scene.show_player("noteowl".into());
        assert_eq!(scene.tab, Tab::Players);
        assert!(scene.profile.is_open() && scene.profile.loading);
        assert_eq!(scene.profile.target.as_deref(), Some("noteowl"));
        let kinds: Vec<&str> = requests
            .iter()
            .map(|r| match r {
                Request::Players(q) if q.is_empty() => "players",
                Request::Following => "following",
                Request::Feed => "feed",
                Request::Player(n) if n == "noteowl" => "player",
                _ => "other",
            })
            .collect();
        assert_eq!(kinds, ["players", "following", "feed", "player"]);
    }

    #[test]
    fn a_failed_request_goes_to_the_profile_that_was_loading_else_the_tab() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        assert_eq!(scene.players_failed("Can't reach the server".into()), None);
        assert_eq!(scene.players.error.as_deref(), Some("Can't reach the server"));
        scene.players.error = None;
        scene.profile.open("ann".into());
        assert_eq!(scene.players_failed("Not found on the server".into()), None);
        assert!(scene.profile.error.is_some() && scene.players.error.is_none());
        // A profile that is showing keeps its page: the line is for a toast.
        scene.profile.close();
        scene.profile.open("ann".into());
        scene.profile.apply(profile("ann"));
        assert_eq!(scene.players_failed("Too many requests, try again in a minute".into()).as_deref(), Some("Too many requests, try again in a minute"));
        assert!(scene.profile.data.is_some() && scene.players.error.is_none());
    }

    #[test]
    fn the_scene_takes_following_and_the_feed_but_not_other_pages_answers() {
        use crate::community::SongRef;
        assert!(is_for_this_scene(&Response::FollowingList(vec![])));
        assert!(is_for_this_scene(&Response::FeedItems(vec![])));
        assert!(is_for_this_scene(&Response::PlayerResults { query: String::new(), players: vec![] }));
        assert!(is_for_this_scene(&Response::Failed { op: Op::Players, error: ClientError::Unreachable }));
        // The leaderboard, the transcription panel and the ranked scores are not its to take.
        let board = Response::BoardFailed { song: SongRef::Id("s".into()), scope: Scope::All, error: ClientError::Unreachable };
        assert!(!is_for_this_scene(&board));
        assert!(!is_for_this_scene(&Response::CheckoutUrl("https://pay.example".into())));
        assert!(!is_for_this_scene(&Response::Failed { op: Op::TranscribeCredits, error: ClientError::Unreachable }));
        assert!(!is_for_this_scene(&Response::Failed { op: Op::Submit, error: ClientError::Unreachable }));
        assert!(!is_for_this_scene(&Response::Scores(vec![])));
    }

    #[test]
    fn switching_tabs_asks_only_for_what_is_missing() {
        let mut tab = Tab::Songs;
        let mut list = ListState::new();
        assert!(switch_tab(&mut tab, &mut list, false, Tab::Songs).is_empty());
        assert!(matches!(&switch_tab(&mut tab, &mut list, false, Tab::Players)[..], [Request::Players(q)] if q.is_empty()));
        assert!(switch_tab(&mut tab, &mut list, true, Tab::Players).is_empty());
        let courses = switch_tab(&mut tab, &mut list, true, Tab::Courses);
        assert!(matches!(&courses[..], [Request::List { kind: ItemKind::Course, .. }]));
        assert!(switch_tab(&mut tab, &mut list, true, Tab::Courses).is_empty());
        assert_eq!((tab, list.kind), (Tab::Courses, ItemKind::Course));
    }

    /// Draw `f` inside one kit frame of a headless 1920-wide canvas; returns the shape count.
    fn headless(mut f: impl FnMut()) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1920.0, gfx::VIRTUAL_H))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |egui_ui| {
                gfx::begin_frame(egui_ui.ctx());
                gfx::set_virtual_camera(1920.0);
                crate::ui::kit::begin_frame_with(crate::ui::kit::FrameInput::default());
                f();
                crate::ui::kit::end_frame();
                gfx::end_frame();
            });
            out.textures_delta.clear();
            shapes = out.shapes.len();
        }
        crate::ui::kit::reset();
        shapes
    }

    #[test]
    fn the_four_dialogs_draw_their_forms_inside_a_modal() {
        let id = WidgetId::new("t");
        let modal = |title: &str, dismissable| FormModal { title: title.into(), width: 560.0, dismissable };
        let raw = (0.0, 0.0, false);
        let bare = headless(|| {});
        let mut nick = NicknameForm::new();
        let shapes = headless(|| {
            form_modal(id, &modal("Choose a nickname", true), 240.0, |b| {
                nick.render_form(b.x, b.y + 16.0, raw);
            });
        });
        assert!(shapes > bare + 10, "nickname");
        let mut form = share_form();
        let shapes = headless(|| {
            form_modal(id, &modal("Share a song", true), 540.0, |b| {
                form.render(b.x, b.y, raw);
            });
        });
        assert!(shapes > bare + 10, "share");
        let shapes = headless(|| {
            form_modal(id, &modal("Your account is ready", false), 220.0, |b| {
                recovery_body(b, "ABCD-EFGH-IJKL");
            });
        });
        assert!(shapes > bare + 10, "recovery code");
        let shapes = headless(|| {
            form_modal(id, &modal("Report a problem", true), 340.0, |b| {
                report_body(b, &item(), true);
            });
        });
        assert!(shapes > bare + 10, "report");
    }

    #[test]
    fn error_messages_cover_all_codes() {
        use ApiErrorCode::*;
        // Adding a code without a message here fails to compile.
        let all = |c: ApiErrorCode| match c {
            NicknameTaken | NicknameInvalid | BadSignature | ClockSkew | Replay | RateLimited
            | Banned | UploadBlocked | Struck | AlreadyShared | RightsRequired | InvalidFile
            | TooLarge | NotFound | NotOwner | InvalidScore | InsufficientCredits | Busy | NoAudio
            | TooLong | TranscriptionUnavailable | Unknown => c,
        };
        let codes = [
            NicknameTaken, NicknameInvalid, BadSignature, ClockSkew, Replay, RateLimited, Banned,
            UploadBlocked, Struck, AlreadyShared, RightsRequired, InvalidFile, TooLarge, NotFound,
            NotOwner, InvalidScore, InsufficientCredits, Busy, NoAudio, TooLong,
            TranscriptionUnavailable, Unknown,
        ];
        let mut seen = std::collections::HashSet::new();
        for c in codes {
            let msg = user_message(&api(all(c), None));
            assert!(!msg.is_empty());
            assert!(!msg.contains("server text"), "{c:?} must not show raw server text");
            assert!(seen.insert(msg), "{c:?} shares its text with another code");
        }
        assert_eq!(seen.len(), 22);

        assert_eq!(user_message(&ClientError::Unreachable), "Can't reach the server");
        assert_eq!(user_message(&api(ClockSkew, None)), "Check your computer's clock");
        assert_eq!(
            user_message(&api(Struck, None)),
            "This song was removed after a report and can't be shared again"
        );
        assert_eq!(user_message(&api(NicknameTaken, None)), "That nickname is taken");
        assert_eq!(user_message(&api(UploadBlocked, None)), "Sharing is blocked for this account");
        assert_eq!(user_message(&api(RightsRequired, None)), RIGHTS_TEXT);
        let existing = ItemSummary {
            kind: ItemKind::Song,
            id: "x".into(),
            title: "t".into(),
            subtitle: String::new(),
            difficulty: 1,
            tags: vec![],
            uploader: "alice".into(),
            downloads: 0,
            uploaded_at: 0,
            version: 1,
        };
        assert_eq!(user_message(&api(AlreadyShared, Some(existing))), "Already shared by alice");
    }
}
