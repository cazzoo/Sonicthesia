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
use crate::scene::courses::ui;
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
use players::{PlayersAction, PlayersState};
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
    dlg: Dialogs,
    error: Option<(String, bool)>,
}

impl CommunityScene {
    pub fn new(ctx: &mut Context, target: Option<ShareTarget>) -> Self {
        let mut scene = Self {
            tab: Tab::Songs,
            ui: view::CommunityUi::default(),
            list: ListState::new(),
            players: PlayersState::new(),
            dlg: Dialogs::new(),
            error: None,
        };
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
        scene.tab = Tab::Players;
        if server_url().is_some() {
            if ctx.community.account.is_none() && ctx.community.has_key {
                ctx.community.submit(Request::LoadAccount);
            }
            ctx.community.submit(Request::Players(String::new()));
            ctx.community.submit(Request::Player(nickname));
        }
        scene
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
            Response::PlayerResults { players, .. } => self.players.apply_results(players),
            Response::PlayerProfile(p) => self.players.apply_profile(*p),
            Response::Followed { nickname, followed } => self.players.apply_followed(&nickname, followed),
            Response::Failed { op, error } => self.apply_failure(ctx, op, &error),
            _ => {}
        }
    }

    fn apply_failure(&mut self, ctx: &mut Context, op: Op, error: &ClientError) {
        match (op, &self.dlg.open) {
            (Op::Players, _) if self.tab == Tab::Players => self.players.error = Some(user_message(error)),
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
            let requests = switch_tab(&mut self.tab, &mut self.list, self.players.loaded, to);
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
        for response in ctx.community.poll_where(Response::is_community_scene) {
            self.apply(ctx, response);
        }
        None
    }

    fn render(&mut self, ctx: &mut Context) {
        // A profile opened on the Players tab closes before Back.
        if self.dlg.open.is_none()
            && self.tab == Tab::Players
            && self.players.profile.is_some()
            && !self.ui.overlays.is_open()
            && focus::consume(KeyCode::Escape)
        {
            self.players.profile = None;
        }
        let account = ctx.community.account.clone();
        let contact = ctx.community.takedown_contact.clone();
        let signed_in = account.is_some();
        let own = account.as_ref().map(|a| a.nickname.clone());
        let props = view::Props {
            server: server_url().is_some(),
            error: self.error.as_ref(),
            contact: contact.as_deref(),
            account: account.as_ref(),
        };
        let input = ui::content_input();
        let mut players_action = None;
        let players = &mut self.players;
        let out = view::draw(&mut self.ui, &mut self.list, self.tab, &props, content_rect(), &mut |body| {
            players_action = players.render(body.x, body.y, input, signed_in, own.as_deref());
        });
        self.handle_outcome(ctx, out);
        self.handle_players_action(ctx, players_action);
        self.render_dialog(ctx);
    }
}

impl CommunityScene {
    // Interim: the Players tab keeps its legacy drawing until it moves onto the kit.
    fn handle_players_action(&mut self, ctx: &mut Context, action: Option<PlayersAction>) {
        match action {
            Some(PlayersAction::Search(q)) => ctx.community.submit(Request::Players(q)),
            Some(PlayersAction::Open(n)) => ctx.community.submit(Request::Player(n)),
            Some(PlayersAction::Follow(n)) => ctx.community.submit(Request::Follow(n)),
            Some(PlayersAction::Unfollow(n)) => ctx.community.submit(Request::Unfollow(n)),
            Some(PlayersAction::CloseProfile) => self.players.profile = None,
            Some(PlayersAction::Leave) => {
                for r in switch_tab(&mut self.tab, &mut self.list, true, Tab::Songs) {
                    ctx.community.submit(r);
                }
            }
            None => {}
        }
    }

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
