//! The Community page: browse, download, share and report songs, courses and light plug-ins.

pub mod data;
pub mod kids_add;
pub mod kids_list;
pub mod kids_share;
pub mod kids_view;
pub mod list;
pub mod nickname_form;
pub mod players;
pub mod plugins;
pub mod plugins_view;
pub mod share_form;
pub mod space;
mod space_glue;
pub mod space_view;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use crate::NeothesiaEvent;
use crate::community::client::ClientError;
use crate::community::server_url::server_url;
use crate::community::share::{
    ShareTarget, prepare_course_share, prepare_song_share, user_courses,
};
use crate::community::{Op, Request, Response};
use crate::context::Context;
use crate::gfx::KeyCode;
use crate::scene::kids::{Out, play_sounds};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::kit::focus;
use crate::ui::shell::{SidebarItem, content_rect};
use community_proto::api::{ApiErrorCode, ItemKind, ItemSummary, Report, ReportReason};
use data::Tab;
use kids_add::{AddAct, AddDialog, AddState};
use kids_view::add_dialog;
use list::{ListAction, ListState, Step};
use nickname_form::NicknameForm;
use players::{PlayersAction, PlayersState, ProfileState};
use plugins::{ADDED_TOAST, AddForm, PluginShareForm};
use plugins_view::{AddAction, ShareAction, add_dialog as plugin_add_dialog, plugin_share_dialog};
use share_form::ShareForm;
use std::time::Duration;
use view::{KidsAction, recovery_dialog, report_dialog, share_dialog};

pub use share_form::RIGHTS_TEXT;
pub(crate) use view::{DialogAction, nickname_dialog};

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
            ApiErrorCode::BadSignature => {
                "The server did not accept this account's key".to_string()
            }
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
            ApiErrorCode::DeviceRemoved => "This computer was removed from your space".to_string(),
            ApiErrorCode::LinkCodeInvalid => "That code is wrong or has expired".to_string(),
            ApiErrorCode::SpaceFull => "Your space is full".to_string(),
            ApiErrorCode::SpaceReset => "Your online space was deleted".to_string(),
            ApiErrorCode::Unknown => "The server had a problem, try again later".to_string(),
        },
    }
}

/// Like `user_message`, in the words of a plug-in.
fn plugin_share_message(e: &ClientError) -> String {
    match e {
        ClientError::Api(api) if api.code == ApiErrorCode::Struck => {
            "This plug-in was removed after a report and can't be shared again".to_string()
        }
        _ => user_message(e),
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
    /// Back to the plug-in's Share dialog, which then uploads.
    PublishPlugin,
}

/// The dialog drawn over the page.
#[derive(Clone, Debug, PartialEq)]
enum CommunityDialog {
    Nickname,
    /// Shown once, right after the account was made.
    RecoveryCode(String),
    Share,
    Report(ReportForm),
    AddPlugin,
    SharePlugin,
}

/// The report dialog: the item, the reason picked and whether the report is on its way.
#[derive(Clone, Debug, PartialEq)]
pub struct ReportForm {
    pub item: ItemSummary,
    /// An index into `REPORT_REASONS`.
    pub reason: usize,
    pub sending: bool,
}

impl ReportForm {
    pub fn new(item: ItemSummary) -> Self {
        Self {
            item,
            reason: 0,
            sending: false,
        }
    }

    fn request(&self) -> Request {
        Request::Report(Report {
            kind: self.item.kind,
            id: self.item.id.clone(),
            reason: REPORT_REASONS[self.reason].1,
            note: None,
        })
    }
}

/// The dialogs and the steps between them. Pure of `Context`, so the order can be tested.
struct Dialogs {
    open: Option<CommunityDialog>,
    nickname: NicknameForm,
    share: Option<ShareForm>,
    add: Option<AddForm>,
    plugin_share: Option<PluginShareForm>,
    /// What the plug-in Share dialog asked of the scene this frame.
    share_action: Option<ShareAction>,
    /// The plug-in whose Report button was pressed.
    report_item: Option<ItemSummary>,
    /// Where to go once the account check (or creation) is done.
    next: Option<Next>,
    awaiting_account: bool,
}

impl Dialogs {
    fn new() -> Self {
        Self {
            open: None,
            nickname: NicknameForm::new(),
            share: None,
            add: None,
            plugin_share: None,
            share_action: None,
            report_item: None,
            next: None,
            awaiting_account: false,
        }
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
            self.nickname.focus_pending = true;
            self.open = Some(CommunityDialog::Nickname);
            return;
        }
        self.open = match next {
            Next::SignIn => None,
            Next::Share if self.share.is_some() => Some(CommunityDialog::Share),
            Next::Share => None,
            Next::Report(item) => Some(CommunityDialog::Report(ReportForm::new(item))),
            Next::PublishPlugin => self
                .plugin_share
                .is_some()
                .then_some(CommunityDialog::SharePlugin),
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
        // A plug-in's Share dialog is still there underneath: it can still save a file.
        self.open = self.plugin_share.as_mut().map(|f| {
            f.publish_pending = false;
            CommunityDialog::SharePlugin
        });
    }

    fn cancel_share(&mut self) {
        self.share = None;
        self.open = None;
    }

    /// The upload was refused: the dialog stays open and says why.
    fn share_failed(&mut self, error: &ClientError) {
        if let Some(f) = self.share.as_mut() {
            f.submitting = false;
            f.error = Some(user_message(error));
        }
    }

    fn open_add(&mut self, form: AddForm) {
        self.add = Some(form);
        self.open = Some(CommunityDialog::AddPlugin);
    }

    fn open_plugin_share(&mut self, form: PluginShareForm) {
        self.plugin_share = Some(form);
        self.open = Some(CommunityDialog::SharePlugin);
    }

    fn close_add(&mut self) {
        self.add = None;
        self.open = None;
    }

    /// Draw the open dialog; returns the request it asks for.
    fn render(&mut self, has_account: bool) -> Option<Request> {
        match self.open.as_mut()? {
            CommunityDialog::Nickname => match nickname_dialog(&mut self.nickname) {
                DialogAction::Submit => return self.nickname.submit(),
                DialogAction::Cancel => self.cancel_nickname(),
                DialogAction::None => {}
            },
            CommunityDialog::RecoveryCode(code) => {
                if recovery_dialog(code) {
                    self.finish_recovery(has_account);
                }
            }
            CommunityDialog::Share => {
                let Some(form) = self.share.as_mut() else {
                    self.open = None;
                    return None;
                };
                match share_dialog(form) {
                    DialogAction::Submit => return form.take_request(),
                    DialogAction::Cancel => self.cancel_share(),
                    DialogAction::None => {}
                }
            }
            CommunityDialog::Report(form) => match report_dialog(form) {
                DialogAction::Submit if !form.sending => {
                    form.sending = true;
                    return Some(form.request());
                }
                DialogAction::Cancel => self.open = None,
                _ => {}
            },
            CommunityDialog::AddPlugin => {
                let Some(form) = self.add.as_mut() else {
                    self.open = None;
                    return None;
                };
                match plugin_add_dialog(form) {
                    AddAction::Add => return form.take_install(),
                    AddAction::Report => {
                        self.report_item = Some(form.item.clone());
                        self.close_add();
                    }
                    AddAction::Cancel => self.close_add(),
                    AddAction::None => {}
                }
            }
            CommunityDialog::SharePlugin => {
                let Some(form) = self.plugin_share.as_mut() else {
                    self.open = None;
                    return None;
                };
                if form.publish_pending && has_account {
                    return form.take_request();
                }
                self.share_action = plugin_share_dialog(form);
            }
        }
        None
    }
}

/// The lists the Players tab shows besides the search; asked for when it opens and after every
/// follow or unfollow.
fn players_refresh() -> Vec<Request> {
    vec![Request::Following, Request::Feed]
}

/// Switch to `to` and say what to ask for: `switch_tab`'s requests, and on Players also the
/// Following list and the feed.
fn tab_requests(
    tab: &mut Tab,
    list: &mut ListState,
    players_loaded: bool,
    to: Tab,
) -> Vec<Request> {
    let mut requests = switch_tab(tab, list, players_loaded, to);
    if to == Tab::Players {
        requests.extend(players_refresh());
    }
    // A list that never arrived is asked for again: its error was cleared with the tab change.
    let listed = matches!(to, Tab::Songs | Tab::Courses | Tab::Plugins);
    if listed && requests.is_empty() && !list.loaded {
        requests.push(list.request());
    }
    // Asked every time, so that what the children have is read again.
    if to == Tab::ForKids {
        requests.push(list.kids.request());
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
        // Its own list: see `tab_requests`.
        Tab::ForKids => return Vec::new(),
        Tab::Plugins => community_proto::api::ItemKind::LightPlugin,
        Tab::Space => return Vec::new(),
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
    /// The "Add" dialog of a kids game or course.
    kids_add: Option<AddDialog>,
    /// A row was opened, and something was clicked in the dialog: done in `update`, since
    /// both touch the children's folders.
    kids_open: Option<ItemSummary>,
    kids_act: Option<AddAct>,
    /// Stone notes to start or stop.
    sounds: Vec<Out>,
    /// Where `update` leads next.
    leave_to: Option<NeothesiaEvent>,
    /// Go back to the page the player came from.
    leave: bool,
    space_host: space_glue::SpaceHost,
}

/// The folder of the local players.
fn profiles_root() -> std::path::PathBuf {
    neothesia_core::utils::resources::installation_data_dir().unwrap_or_default()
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
            kids_add: None,
            kids_open: None,
            kids_act: None,
            sounds: Vec::new(),
            leave_to: None,
            leave: false,
            space_host: Default::default(),
        }
    }

    pub fn new(ctx: &mut Context, target: Option<ShareTarget>) -> Self {
        let mut scene = Self::blank();
        if std::mem::take(&mut ctx.community.space.reopen) && target.is_none() {
            scene.tab = Tab::Space;
        }
        if server_url().is_some() {
            ctx.community.submit(Request::Info);
            if !matches!(target, Some(ShareTarget::LightPlugin(_))) {
                ctx.community.submit(scene.list.request());
            }
            // The header pill reads the nickname.
            if target.is_none() && ctx.community.account.is_none() && ctx.community.has_key {
                ctx.community.submit(Request::LoadAccount);
            }
        }
        if let Some(ShareTarget::LightPlugin(key)) = &target {
            match crate::light_plugins::store::load(key) {
                Ok(plugin) => scene.dlg.open_plugin_share(PluginShareForm::new(
                    key.clone(),
                    plugin,
                    server_url().is_some(),
                )),
                Err(m) => scene.error = Some((m, false)),
            }
            scene.tab = Tab::Plugins;
            scene.list.set_kind(ItemKind::LightPlugin);
            if server_url().is_some() {
                ctx.community.submit(scene.list.request());
                if ctx.community.account.is_none() && ctx.community.has_key {
                    ctx.community.submit(Request::LoadAccount);
                }
            }
        } else if let Some(target) = target {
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

    /// Open the page on the shared light plug-ins.
    pub fn for_plugins(ctx: &mut Context) -> Self {
        let mut scene = Self::blank();
        scene.tab = Tab::Plugins;
        scene.list.set_kind(ItemKind::LightPlugin);
        if server_url().is_some() {
            ctx.community.submit(Request::Info);
            ctx.community.submit(scene.list.request());
            if ctx.community.account.is_none() && ctx.community.has_key {
                ctx.community.submit(Request::LoadAccount);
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

    /// Open the page on the "For kids" tab.
    pub fn for_kids(ctx: &mut Context) -> Self {
        let mut scene = Self::new(ctx, None);
        let requests = tab_requests(&mut scene.tab, &mut scene.list, false, Tab::ForKids);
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
        let open = self.dlg.open.is_none()
            && self.tab == Tab::Players
            && self.profile.is_open()
            && !self.ui.overlays.is_open();
        if open && focus::consume(KeyCode::Escape) {
            self.profile.close();
            return true;
        }
        false
    }

    fn submit(&mut self, ctx: &mut Context, request: Request) {
        self.players.requested(&request);
        ctx.community.submit(request);
    }

    fn request_account_then(&mut self, ctx: &mut Context, next: Next) {
        if self
            .dlg
            .ask(ctx.community.account.is_some(), ctx.community.has_key, next)
        {
            ctx.community.submit(Request::LoadAccount);
        }
    }

    fn refresh(&mut self, ctx: &mut Context) {
        self.error = None;
        ctx.community.submit(match self.tab {
            Tab::ForKids => self.list.kids.request(),
            _ => self.list.request(),
        });
    }

    /// The search, sort, pages and Retry of "For kids"; false for any other choice.
    fn kids_list_action(&mut self, action: &ListAction) -> Option<Vec<Request>> {
        if self.tab != Tab::ForKids {
            return None;
        }
        let kids = &mut self.list.kids;
        match action {
            ListAction::Search => kids.page = 0,
            ListAction::Sort(sort) => {
                kids.sort = *sort;
                kids.page = 0;
            }
            ListAction::Prev if kids.page > 0 => kids.page -= 1,
            ListAction::Next if kids.has_more => kids.page += 1,
            ListAction::Prev | ListAction::Next => return Some(Vec::new()),
            ListAction::Retry => {}
            ListAction::Download(_) | ListAction::Report(_) => return None,
        }
        Some(vec![Request::Info, kids.request()])
    }

    fn handle_kids(&mut self, ctx: &mut Context, action: KidsAction) {
        match action {
            KidsAction::Chip(chip) => {
                if self.list.kids.set_chip(chip) {
                    self.error = None;
                    ctx.community.submit(self.list.kids.request());
                }
            }
            KidsAction::Open(item) => self.kids_open = Some(item),
            KidsAction::Delete(item) => ctx.community.submit(Request::DeleteItem {
                kind: item.kind,
                id: item.id,
            }),
            KidsAction::MakeOne => self.leave_to = Some(NeothesiaEvent::ShowKidsEditor(None)),
        }
    }

    /// Open the Add dialog and ask for the file.
    fn open_add(&mut self, item: ItemSummary, root: &std::path::Path, own: bool) -> Request {
        let id = item.id.clone();
        self.close_add();
        self.kids_add = Some(AddDialog::new(item, root, own));
        Request::FetchKidsPack(id)
    }

    /// Close the Add dialog; its notes stop.
    fn close_add(&mut self) {
        if let Some(mut dialog) = self.kids_add.take() {
            self.sounds.extend(dialog.tune.stop());
        }
    }

    /// What was clicked in the Add dialog. Returns a line for a toast.
    fn add_act(&mut self, ctx: &mut Context, act: AddAct) -> Option<String> {
        let dialog = self.kids_add.as_mut()?;
        match act {
            AddAct::Cancel => self.close_add(),
            AddAct::Stone(i) => {
                if let AddState::Ready(pack) = &dialog.state
                    && let Some(stone) = pack.stones.get(i)
                {
                    let notes = stone.notes.clone();
                    self.sounds.extend(dialog.tune.start(i, &notes));
                }
            }
            AddAct::Retry => {
                dialog.state = AddState::Loading;
                ctx.community
                    .submit(Request::FetchKidsPack(dialog.item.id.clone()));
            }
            AddAct::Report => {
                let item = dialog.item.clone();
                self.close_add();
                self.request_account_then(ctx, Next::Report(item));
            }
            AddAct::Add => match dialog.confirm()? {
                Ok(said) => {
                    self.close_add();
                    self.list.kids.read_installed(&profiles_root());
                    return Some(said);
                }
                Err(message) => {
                    // Some children may have it by now.
                    self.list.kids.read_installed(&profiles_root());
                    return Some(message);
                }
            },
        }
        None
    }

    fn apply(&mut self, ctx: &mut Context, response: Response) {
        let has_account = ctx.community.account.is_some();
        match response {
            Response::Info(_) | Response::Forgotten | Response::AccountRemoved => {}
            Response::Account { recovery_code, .. } => self.dlg.account(recovery_code, has_account),
            Response::NoAccount => self.dlg.lookup_done(has_account),
            Response::Listed {
                kind,
                page,
                downloaded,
            } => {
                self.error = None;
                self.list.apply_page(kind, page, downloaded);
                if kind == ItemKind::LightPlugin && self.list.kind == kind {
                    let keyboards = plugins::connected_keyboards(&ctx.midi_input.devices());
                    plugins::matching_first(&mut self.list.items, &keyboards);
                }
            }
            Response::Downloaded { kind, id, version } => {
                if self.apply_downloaded(kind, &id, version) {
                    ctx.toast.show(ADDED_TOAST.to_string());
                }
            }
            Response::LightPluginFile { id, text, .. } => {
                if let Some(form) = self.dlg.add.as_mut() {
                    form.receive(&id, text);
                }
            }
            Response::Shared(item) => {
                if item.kind == ItemKind::LightPlugin {
                    ctx.toast
                        .show("Shared. Other players can find it now".to_string());
                    self.dlg.plugin_share = None;
                    self.tab = Tab::Plugins;
                    if self.list.kind != ItemKind::LightPlugin {
                        self.list.set_kind(ItemKind::LightPlugin);
                    }
                }
                self.dlg.share = None;
                self.dlg.open = None;
                self.refresh(ctx);
            }
            Response::Reported => {
                ctx.toast.show("Report sent, thank you".to_string());
                self.dlg.open = None;
            }
            Response::PlayerResults { query, players } => {
                self.players.apply_results(query, players)
            }
            Response::PlayerProfile(p) => self.profile.apply(*p),
            Response::FollowingList(list) => self.players.apply_following(list),
            Response::FeedItems(items) => self.players.apply_feed(items),
            Response::Followed { nickname, followed } => {
                for r in self.on_followed(&nickname, followed) {
                    self.submit(ctx, r);
                }
            }
            Response::KidsListed {
                query,
                filter,
                page,
            } => {
                if self.list.kids.apply_page(&query, filter, page) {
                    self.error = None;
                    self.list.kids.read_installed(&profiles_root());
                }
            }
            Response::KidsPack { id, pack } => {
                if let Some(dialog) = &mut self.kids_add {
                    dialog.answer(&id, Ok(pack));
                }
            }
            Response::KidsPackFailed { id, error } => {
                if let Some(dialog) = &mut self.kids_add {
                    dialog.answer(&id, Err(&error));
                }
            }
            Response::ItemDeleted {
                kind: ItemKind::KidsPack,
                id,
            } => {
                if let Some((_, pack)) = id.split_once('/')
                    && let Some(dir) = crate::utils::config_root()
                    && let Err(e) = crate::kids_packs::forget_shared(&dir, pack)
                {
                    log::warn!("{e}");
                }
                ctx.toast.show("Deleted from Community".to_string());
                self.refresh(ctx);
            }
            Response::Failed { op, error } => self.apply_failure(ctx, op, &error),
            _ => {}
        }
    }

    /// A download or install went through; true when a light plug-in was added.
    fn apply_downloaded(&mut self, kind: ItemKind, id: &str, version: u32) -> bool {
        // Courses and plug-ins are both named `nick/id`: mark only the list of that kind.
        if kind == self.list.kind {
            self.list.mark_downloaded(id, version);
        }
        if kind != ItemKind::LightPlugin {
            return false;
        }
        if self.dlg.add.as_ref().is_some_and(|f| f.item.id == id) {
            self.dlg.close_add();
        }
        true
    }

    fn apply_failure(&mut self, ctx: &mut Context, op: Op, error: &ClientError) {
        if let Some(line) = self.failure_line(op, error, ctx.community.account.is_some()) {
            ctx.toast.show(line);
        }
    }

    /// Takes a failed request into the page's state; returns the line for a toast, if it has one.
    fn failure_line(&mut self, op: Op, error: &ClientError, has_account: bool) -> Option<String> {
        let mut toast = None;
        match (op, &self.dlg.open) {
            (Op::Players, _) if self.tab == Tab::Players => {
                toast = self.players_failed(user_message(error))
            }
            // The two lists load beside the search results; a failure there must not replace the page.
            (Op::Following | Op::Feed, _) => {
                if op == Op::Following {
                    self.players.following_failed = true;
                } else {
                    self.players.feed_failed = true;
                }
                toast = Some(user_message(error));
            }
            (Op::Players | Op::Submit | Op::Stats, _) => {}
            (Op::Delete, _) => toast = Some(user_message(error)),
            (Op::Account, Some(CommunityDialog::Nickname)) => self.dlg.nickname.apply_error(error),
            (Op::Share, Some(CommunityDialog::Share)) => self.dlg.share_failed(error),
            (Op::Share, Some(CommunityDialog::SharePlugin)) => {
                if let Some(f) = self.dlg.plugin_share.as_mut() {
                    f.submitting = false;
                    f.error = Some(plugin_share_message(error));
                }
            }
            (Op::Download, Some(CommunityDialog::AddPlugin)) => {
                if let Some(f) = self.dlg.add.as_mut() {
                    f.installing = false;
                    let message = user_message(error);
                    if matches!(f.fetched, plugins::Fetched::Waiting) {
                        f.fetched = plugins::Fetched::Failed(message);
                    } else {
                        f.error = Some(message);
                    }
                }
            }
            _ => {
                self.error = Some(list::error_line(error));
                if op == Op::Account {
                    self.dlg.lookup_done(has_account);
                }
            }
        }
        if op == Op::Report {
            self.dlg.open = None;
        }
        toast
    }

    fn handle_list_action(&mut self, ctx: &mut Context, action: ListAction) {
        if let Some(requests) = self.kids_list_action(&action) {
            if !requests.is_empty() {
                self.error = None;
            }
            for r in requests {
                ctx.community.submit(r);
            }
            return;
        }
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
            Step::AddPlugin(item, update) => {
                let form = AddForm::new(item, update);
                ctx.community.submit(form.fetch_request());
                self.dlg.open_add(form);
            }
        }
    }

    fn handle_outcome(&mut self, ctx: &mut Context, out: view::Outcome) {
        if let Some(action) = out.space {
            self.space_action(ctx, action);
        }
        if let Some(to) = out.tab {
            if to == Tab::Space {
                self.space_host.asked = false;
            }
            let requests = tab_requests(&mut self.tab, &mut self.list, self.players.loaded, to);
            if to != Tab::Players {
                self.error = None;
            }
            for r in requests {
                self.submit(ctx, r);
            }
        }
        if let Some(action) = out.list {
            self.handle_list_action(ctx, action);
        }
        if let Some(action) = out.kids {
            self.handle_kids(ctx, action);
        }
        if let Some(action) = out.players {
            for r in self.players_step(action) {
                self.submit(ctx, r);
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
        ShareTarget::LightPlugin(_) => Err("A light plug-in has its own dialog".to_string()),
        ShareTarget::Course(id) => {
            let (course, text) = user_courses()
                .into_iter()
                .find(|(c, _)| &c.id == id)
                .ok_or_else(|| "Only courses you made yourself can be shared".to_string())?;
            let share = prepare_course_share(&course, &text)?;
            Ok(ShareForm::for_course(
                &course.title,
                &course.description,
                share,
            ))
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

    fn update(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        let on_space = self.tab == Tab::Space;
        let answers = ctx
            .community
            .poll_where(|r| is_for_this_scene(r) || (on_space && space::is_credit_answer(r)));
        for response in answers {
            if response.is_space() || space::is_credit_answer(&response) {
                let effects = self.ui.space.apply(response);
                self.space_effects(ctx, effects);
            } else {
                self.apply(ctx, response);
            }
        }
        if let Some(item) = self.kids_open.take() {
            let own = ctx
                .community
                .account
                .as_ref()
                .is_some_and(|a| a.nickname == item.uploader);
            let request = self.open_add(item, &profiles_root(), own);
            ctx.community.submit(request);
        }
        if let Some(act) = self.kids_act.take()
            && let Some(line) = self.add_act(ctx, act)
        {
            ctx.toast.show(line);
        }
        if let Some(dialog) = &mut self.kids_add {
            self.sounds.extend(dialog.tune.tick(delta.as_secs_f64()));
        }
        play_sounds(ctx, std::mem::take(&mut self.sounds));
        if let Some(event) = self.leave_to.take() {
            return Some(event);
        }
        if std::mem::take(&mut self.leave) {
            return Some(NeothesiaEvent::Back);
        }
        self.space_update(ctx)
    }

    fn on_data_changed(&mut self, ctx: &mut Context) {
        self.on_library_updated(ctx);
    }

    /// The files of this computer may have changed: ask for the space again.
    fn on_library_updated(&mut self, _ctx: &mut Context) {
        self.space_host.asked = false;
        self.space_host.stale = true;
    }

    fn on_leave(&mut self, ctx: &mut Context) {
        self.close_add();
        play_sounds(ctx, std::mem::take(&mut self.sounds));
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
        let out = view::draw(
            &mut self.ui,
            &mut self.list,
            &mut self.players,
            &self.profile,
            self.tab,
            &props,
            content_rect(),
        );
        self.handle_outcome(ctx, out);
        self.render_dialog(ctx);
        if let Some(dialog) = &mut self.kids_add
            && let Some(act) = add_dialog(dialog)
        {
            self.kids_act = Some(act);
        }
        self.space_dialogs(ctx);
    }
}

impl CommunityScene {
    /// The open dialog, drawn in a form modal over the page.
    fn render_dialog(&mut self, ctx: &mut Context) {
        if let Some(request) = self.dlg.render(ctx.community.account.is_some()) {
            ctx.community.submit(request);
        }
        if let Some(item) = self.dlg.report_item.take() {
            self.request_account_then(ctx, Next::Report(item));
        }
        if let Some(action) = self.dlg.share_action.take() {
            self.plugin_share_step(ctx, action);
        }
    }

    /// Share, save as a file or close; the keyboard words are saved in each case.
    fn plugin_share_step(&mut self, ctx: &mut Context, action: ShareAction) {
        use crate::light_plugins::store;
        let Some(form) = self.dlg.plugin_share.as_mut() else {
            return;
        };
        if let Some(plugin) = form.take_changes()
            && let Err(e) = store::save(Some(&form.key), &plugin)
        {
            form.error = Some(format!("Couldn't save: {e}"));
            return;
        }
        match action {
            ShareAction::Close => {
                self.dlg.plugin_share = None;
                self.dlg.open = None;
                // The dialog was opened from the editor or the settings: back there.
                self.leave = true;
            }
            ShareAction::Publish => {
                form.publish_pending = true;
                form.error = None;
                self.request_account_then(ctx, Next::PublishPlugin);
            }
            ShareAction::SaveFile => {
                let picked = platform::dialog::FileDialog::new()
                    .set_file_name(format!("{}.lightplugin", form.key))
                    .add_filter("Light plug-in", &["lightplugin"])
                    .save_file();
                if let Some(path) = picked {
                    let saved = store::export(&form.key, &path).and_then(|()| {
                        platform::dialog::finish_save(&path).map_err(|e| e.to_string())
                    });
                    match saved {
                        Ok(()) => {
                            form.error = None;
                            ctx.toast.show("Saved the file".to_string());
                        }
                        Err(e) => form.error = Some(format!("Couldn't save the file: {e}")),
                    }
                }
            }
        }
    }
}

pub const REPORT_REASONS: [(&str, ReportReason); 4] = [
    ("Rights problem (copyright)", ReportReason::Copyright),
    ("Broken file", ReportReason::Broken),
    ("Offensive", ReportReason::Offensive),
    ("Something else", ReportReason::Other),
];

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ApiError;

    fn api(code: ApiErrorCode, existing: Option<ItemSummary>) -> ClientError {
        ClientError::Api(ApiError {
            code,
            message: "server text".into(),
            existing,
        })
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
        assert_eq!(
            d.open,
            Some(CommunityDialog::Report(ReportForm::new(item())))
        );
    }

    #[test]
    fn a_key_without_a_looked_up_account_is_asked_for_first() {
        let mut d = Dialogs::new();
        assert!(
            d.ask(false, true, Next::Report(item())),
            "the lookup is sent"
        );
        assert_eq!(d.open, None);
        d.lookup_done(true);
        assert_eq!(
            d.open,
            Some(CommunityDialog::Report(ReportForm::new(item())))
        );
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
        assert_eq!(
            d.open,
            Some(CommunityDialog::RecoveryCode("CODE-1234".into()))
        );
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
            assert_eq!(
                count(|r| matches!(r, Request::Players(q) if q.is_empty())),
                usize::from(!loaded),
                "the first search only once"
            );
            // The other tabs ask for neither.
            let requests = tab_requests(&mut tab, &mut list, loaded, Tab::Courses);
            assert!(
                !requests
                    .iter()
                    .any(|r| matches!(r, Request::Following | Request::Feed))
            );
        }
    }

    #[test]
    fn follow_asks_to_follow_and_the_answer_asks_for_both_lists_again() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        assert!(
            matches!(&scene.players_step(PlayersAction::Follow("ann".into()))[..], [Request::Follow(n)] if n == "ann")
        );
        assert!(
            matches!(&scene.players_step(PlayersAction::Unfollow("ann".into()))[..], [Request::Unfollow(n)] if n == "ann")
        );
        scene.players.apply_results(
            String::new(),
            vec![community_proto::api::PlayerSummary {
                nickname: "ann".into(),
                followed: false,
            }],
        );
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
        assert!(
            scene.profile.is_open() && scene.profile.loading,
            "the page opens while it loads"
        );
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
        frame(keys(&[KeyCode::Escape]), || {
            assert!(!scene.close_profile_on_escape())
        });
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
        assert_eq!(
            scene.players.error.as_deref(),
            Some("Can't reach the server")
        );
        scene.players.error = None;
        scene.profile.open("ann".into());
        assert_eq!(scene.players_failed("Not found on the server".into()), None);
        assert!(scene.profile.error.is_some() && scene.players.error.is_none());
        // A profile that is showing keeps its page: the line is for a toast.
        scene.profile.close();
        scene.profile.open("ann".into());
        scene.profile.apply(profile("ann"));
        assert_eq!(
            scene
                .players_failed("Too many requests, try again in a minute".into())
                .as_deref(),
            Some("Too many requests, try again in a minute")
        );
        assert!(scene.profile.data.is_some() && scene.players.error.is_none());
    }

    fn card_states(p: &PlayersState) -> (view::CardBody, view::CardBody) {
        let failed = p.error.is_some();
        (
            view::card_body(p.following.is_some(), 0, failed || p.following_failed),
            view::card_body(p.feed.is_some(), 0, failed || p.feed_failed),
        )
    }

    #[test]
    fn a_failed_list_shows_its_own_card_as_unknown_and_nothing_else() {
        use view::CardBody::{Loading, Unknown};
        for (op, expect) in [
            (Op::Feed, (Loading, Unknown)),
            (Op::Following, (Unknown, Loading)),
        ] {
            let mut scene = CommunityScene::blank();
            scene.tab = Tab::Players;
            assert_eq!(card_states(&scene.players), (Loading, Loading));
            scene.profile.open("ann".into());
            scene.failure_line(op, &ClientError::Unreachable, true);
            assert_eq!(card_states(&scene.players), expect);
            assert!(
                scene.profile.is_open() && scene.players.error.is_none() && scene.error.is_none()
            );
        }
    }

    #[test]
    fn asking_again_loads_and_an_answer_clears_the_failure() {
        use view::CardBody::{Loading, Unknown};
        let mut scene = CommunityScene::blank();
        scene.failure_line(Op::Feed, &ClientError::Unreachable, true);
        scene.failure_line(Op::Following, &ClientError::Unreachable, true);
        assert_eq!(card_states(&scene.players), (Unknown, Unknown));
        scene.players.requested(&Request::Feed);
        assert_eq!(card_states(&scene.players), (Unknown, Loading));
        scene.players.requested(&Request::Following);
        assert_eq!(card_states(&scene.players), (Loading, Loading));
        scene.failure_line(Op::Feed, &ClientError::Unreachable, true);
        scene.players.apply_feed(Vec::new());
        assert!(!scene.players.feed_failed);
    }

    #[test]
    fn a_list_that_holds_data_keeps_it_when_a_refresh_fails() {
        let mut scene = CommunityScene::blank();
        scene
            .players
            .apply_following(vec![community_proto::api::PlayerSummary {
                nickname: "bob".into(),
                followed: true,
            }]);
        scene.failure_line(Op::Following, &ClientError::Unreachable, true);
        let rows = scene.players.following.as_ref().map_or(0, Vec::len);
        assert_eq!(
            view::card_body(true, rows, scene.players.following_failed),
            view::CardBody::Rows
        );
    }

    #[test]
    fn a_failed_feed_or_following_load_is_a_toast_and_leaves_the_page_alone() {
        let mut scene = CommunityScene::blank();
        scene.tab = Tab::Players;
        let line = scene.failure_line(Op::Feed, &ClientError::Unreachable, true);
        assert_eq!(line.as_deref(), Some("Can't reach the server"));
        assert_eq!(scene.players.error, None);
        let line = scene.failure_line(Op::Following, &ClientError::Unreachable, true);
        assert_eq!(line.as_deref(), Some("Can't reach the server"));
        assert_eq!(scene.players.error, None);
        assert_eq!(scene.error, None);
        // The search still shows its own failure on the page.
        assert_eq!(
            scene.failure_line(Op::Players, &ClientError::Unreachable, true),
            None
        );
        assert_eq!(
            scene.players.error.as_deref(),
            Some("Can't reach the server")
        );
    }

    #[test]
    fn the_scene_takes_following_and_the_feed_but_not_other_pages_answers() {
        use crate::community::SongRef;
        assert!(is_for_this_scene(&Response::FollowingList(vec![])));
        assert!(is_for_this_scene(&Response::FeedItems(vec![])));
        assert!(is_for_this_scene(&Response::PlayerResults {
            query: String::new(),
            players: vec![]
        }));
        assert!(is_for_this_scene(&Response::Failed {
            op: Op::Players,
            error: ClientError::Unreachable
        }));
        assert!(is_for_this_scene(&Response::Failed {
            op: Op::Feed,
            error: ClientError::Unreachable
        }));
        assert!(is_for_this_scene(&Response::Failed {
            op: Op::Following,
            error: ClientError::Unreachable
        }));
        // The leaderboard, the transcription panel and the ranked scores are not its to take.
        let board = Response::BoardFailed {
            song: SongRef::Id("s".into()),
            scope: Scope::All,
            error: ClientError::Unreachable,
        };
        assert!(!is_for_this_scene(&board));
        assert!(!is_for_this_scene(&Response::CheckoutUrl(
            "https://pay.example".into()
        )));
        assert!(!is_for_this_scene(&Response::Failed {
            op: Op::TranscribeCredits,
            error: ClientError::Unreachable
        }));
        assert!(!is_for_this_scene(&Response::Failed {
            op: Op::Submit,
            error: ClientError::Unreachable
        }));
        assert!(!is_for_this_scene(&Response::Scores(vec![])));
    }

    #[test]
    fn switching_tabs_asks_only_for_what_is_missing() {
        let mut tab = Tab::Songs;
        let mut list = ListState::new();
        assert!(switch_tab(&mut tab, &mut list, false, Tab::Songs).is_empty());
        assert!(
            matches!(&switch_tab(&mut tab, &mut list, false, Tab::Players)[..], [Request::Players(q)] if q.is_empty())
        );
        assert!(switch_tab(&mut tab, &mut list, true, Tab::Players).is_empty());
        let courses = switch_tab(&mut tab, &mut list, true, Tab::Courses);
        assert!(matches!(
            &courses[..],
            [Request::List {
                kind: ItemKind::Course,
                ..
            }]
        ));
        assert!(switch_tab(&mut tab, &mut list, true, Tab::Courses).is_empty());
        assert_eq!((tab, list.kind), (Tab::Courses, ItemKind::Course));
    }

    #[test]
    fn a_list_that_never_arrived_is_asked_for_again() {
        let mut tab = Tab::Space;
        let mut list = ListState::new();
        let songs = tab_requests(&mut tab, &mut list, false, Tab::Songs);
        assert!(matches!(&songs[..], [Request::List { .. }]));
        list.loaded = true;
        assert!(tab_requests(&mut tab, &mut list, false, Tab::Songs).is_empty());
    }

    /// Draw `f` inside one kit frame of a headless 1920-wide canvas; returns the shape count.
    fn headless(mut f: impl FnMut()) -> usize {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = 0;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(1920.0, gfx::VIRTUAL_H),
                )),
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
    fn the_four_dialogs_draw_inside_a_modal() {
        let bare = headless(|| {});
        let mut nick = NicknameForm::new();
        assert!(
            headless(|| {
                nickname_dialog(&mut nick);
            }) > bare + 10,
            "nickname"
        );
        let mut form = share_form();
        assert!(
            headless(|| {
                share_dialog(&mut form);
            }) > bare + 10,
            "share"
        );
        assert!(
            headless(|| {
                recovery_dialog("ABCD-EFGH-IJKL");
            }) > bare + 10,
            "recovery code"
        );
        let mut report = ReportForm::new(item());
        assert!(
            headless(|| {
                report_dialog(&mut report);
            }) > bare + 10,
            "report"
        );
    }

    use crate::ui::kit::FrameInput;
    use crate::ui::kit::WidgetId;
    use crate::ui::kit::form::{FormModal, form_modal_body, form_modal_rect};
    use crate::ui::kit::testing::{press, release};
    use crate::ui::layout::Rect;
    use crate::ui::shell::content_rect;
    use neothesia_core::design::studio::TextStyle;
    use view::{NicknameRects, RecoveryRects, ReportRects, ShareRects};

    /// The body rect of a form modal of `width` whose height comes from `height_for(body)`.
    fn body_of(width: f32, height_for: impl Fn(Rect) -> f32) -> Rect {
        let spec = FormModal {
            title: String::new(),
            width,
            dismissable: true,
        };
        let w = form_modal_rect(content_rect(), &spec, 0.0).w - 64.0;
        let h = height_for(Rect::new(0.0, 0.0, w, 0.0));
        form_modal_body(form_modal_rect(content_rect(), &spec, h), h)
    }

    fn share_rects(form: &ShareForm) -> ShareRects {
        let info = form.info_line().is_some();
        let error = form.error.as_ref().map(|_| view::error_row_h(1));
        view::share_rects(
            body_of(680.0, |b| view::share_rects(b, info, error).height),
            info,
            error,
        )
    }

    fn nickname_rects() -> NicknameRects {
        let hint = |b: Rect| wrap_lines_for_test(b.w);
        view::nickname_rects(
            body_of(560.0, |b| view::nickname_rects(b, hint(b)).height),
            hint(Rect::new(0.0, 0.0, 496.0, 0.0)),
        )
    }

    fn wrap_lines_for_test(w: f32) -> usize {
        crate::gfx::wrap_lines(
            "Other players see it next to what you share. 3 to 20 letters, digits, - or _.",
            TextStyle::Small,
            w,
            None,
        )
        .len()
    }

    fn report_rects() -> ReportRects {
        view::report_rects(body_of(560.0, |b| view::report_rects(b).height))
    }

    fn recovery_rects(code: &str) -> RecoveryRects {
        let lines = view::code_lines(code, 5).len();
        let note = crate::gfx::wrap_lines(
            "Save this code to restore your account on another computer",
            TextStyle::Small,
            496.0,
            None,
        )
        .len();
        view::recovery_rects(
            body_of(560.0, |b| view::recovery_rects(b, lines, note).height),
            lines,
            note,
        )
    }

    fn mid(r: Rect) -> (f32, f32) {
        (r.x + r.w / 2.0, r.y + r.h / 2.0)
    }

    fn settle(d: &mut Dialogs) {
        crate::ui::kit::reset();
        for _ in 0..2 {
            frame(FrameInput::default(), || {
                d.render(true);
            });
        }
    }

    /// Click at `at`; what the dialogs asked for in that click.
    fn tap(d: &mut Dialogs, at: (f32, f32)) -> Option<Request> {
        let mut asked = None;
        for input in [press(at.0, at.1), release(at.0, at.1)] {
            frame(input, || asked = asked.take().or(d.render(true)));
        }
        asked
    }

    fn with_share(form: ShareForm) -> Dialogs {
        let mut d = Dialogs::new();
        d.share = Some(form);
        d.open = Some(CommunityDialog::Share);
        settle(&mut d);
        d
    }

    #[test]
    fn share_does_nothing_until_there_is_a_title_and_the_rights_box_is_ticked() {
        let mut d = with_share(share_form());
        let r = share_rects(d.share.as_ref().unwrap());
        assert!(tap(&mut d, mid(r.share)).is_none(), "rights not ticked");
        assert!(tap(&mut d, mid(r.rights)).is_none());
        assert!(
            d.share.as_ref().unwrap().rights,
            "the box is ticked by a click"
        );
        d.share.as_mut().unwrap().title.text.clear();
        assert!(tap(&mut d, mid(r.share)).is_none(), "no title");
        d.share.as_mut().unwrap().title.type_in("Tune", 0);
        let asked = tap(&mut d, mid(r.share));
        assert!(
            matches!(asked, Some(Request::Share { meta, .. }) if meta.title == "Tune" && meta.rights_confirmed)
        );
        let form = d.share.as_ref().unwrap();
        assert!(form.submitting);
        // While it runs the button is dead and Cancel is disabled.
        assert!(tap(&mut d, mid(r.share)).is_none());
        tap(&mut d, mid(r.cancel));
        assert_eq!(d.open, Some(CommunityDialog::Share));
        crate::ui::kit::reset();
    }

    #[test]
    fn a_star_change_lands_in_the_difficulty_sent() {
        let mut d = with_share(share_form());
        let r = share_rects(d.share.as_ref().unwrap());
        let fifth = (
            r.stars.x + 4.5 * r.stars.w / 5.0,
            r.stars.y + r.stars.h / 2.0,
        );
        tap(&mut d, fifth);
        assert_eq!(d.share.as_ref().unwrap().meta().difficulty, 5);
        crate::ui::kit::reset();
    }

    #[test]
    fn escape_closes_share_nickname_and_report_but_not_the_recovery_code() {
        let escape = |d: &mut Dialogs| {
            settle(d);
            frame(crate::ui::kit::testing::keys(&[KeyCode::Escape]), || {
                d.render(true);
            });
        };
        let mut d = with_share(share_form());
        escape(&mut d);
        assert_eq!(d.open, None, "share");
        assert!(d.share.is_none());

        let mut d = Dialogs::new();
        d.open = Some(CommunityDialog::Nickname);
        d.next = Some(Next::Share);
        escape(&mut d);
        assert_eq!(d.open, None, "nickname");
        assert!(
            d.next.is_none(),
            "cancelling leaves no share dialog to come"
        );

        let mut d = Dialogs::new();
        d.open = Some(CommunityDialog::Report(ReportForm::new(item())));
        escape(&mut d);
        assert_eq!(d.open, None, "report");

        let mut d = Dialogs::new();
        d.open = Some(CommunityDialog::RecoveryCode("CODE-1234".into()));
        escape(&mut d);
        assert_eq!(
            d.open,
            Some(CommunityDialog::RecoveryCode("CODE-1234".into())),
            "recovery code"
        );
        // Escape is used up there too, so it does not fall through to Back.
        let mut leaked = true;
        frame(crate::ui::kit::testing::keys(&[KeyCode::Escape]), || {
            d.render(true);
            leaked = focus::consume_unclaimed(KeyCode::Escape);
        });
        assert!(!leaked);
        // Neither does a click outside it.
        tap(&mut d, (5.0, 5.0));
        assert!(matches!(d.open, Some(CommunityDialog::RecoveryCode(_))));
        // Only "I saved it" closes it.
        let r = recovery_rects("CODE-1234");
        tap(&mut d, mid(r.saved));
        assert_eq!(d.open, None);
        crate::ui::kit::reset();
    }

    #[test]
    fn a_share_in_flight_is_not_dismissed_by_escape() {
        let mut form = share_form();
        form.rights = true;
        form.submitting = true;
        let mut d = with_share(form);
        frame(crate::ui::kit::testing::keys(&[KeyCode::Escape]), || {
            d.render(true);
        });
        assert_eq!(d.open, Some(CommunityDialog::Share));
        crate::ui::kit::reset();
    }

    #[test]
    fn report_sends_the_chosen_reason_once() {
        let mut d = Dialogs::new();
        d.open = Some(CommunityDialog::Report(ReportForm::new(item())));
        settle(&mut d);
        let r = report_rects();
        let row = |i: usize| {
            (
                r.reasons.x + 40.0,
                r.reasons.y + (i as f32 + 0.5) * r.reasons.h / 4.0,
            )
        };
        assert!(
            tap(&mut d, row(2)).is_none(),
            "picking a reason sends nothing"
        );
        let asked = tap(&mut d, mid(r.send));
        match asked {
            Some(Request::Report(rep)) => {
                assert_eq!(
                    (rep.reason, rep.id.as_str(), rep.kind),
                    (ReportReason::Offensive, "a", ItemKind::Song)
                );
            }
            _ => panic!("no report asked for"),
        }
        let Some(CommunityDialog::Report(form)) = &d.open else {
            panic!("still open")
        };
        assert!(form.sending);
        assert!(
            tap(&mut d, mid(r.send)).is_none(),
            "not twice while it is on its way"
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn a_refused_share_stays_in_the_dialog_with_the_reason() {
        let mut form = share_form();
        form.rights = true;
        let mut d = with_share(form);
        let r = share_rects(d.share.as_ref().unwrap());
        assert!(tap(&mut d, mid(r.share)).is_some());
        d.share_failed(&api(
            ApiErrorCode::AlreadyShared,
            Some(ItemSummary {
                uploader: "noteowl".into(),
                ..item()
            }),
        ));
        assert_eq!(d.open, Some(CommunityDialog::Share), "the dialog stays");
        let form = d.share.as_ref().unwrap();
        assert!(!form.submitting, "and can be tried again");
        assert_eq!(form.error.as_deref(), Some("Already shared by noteowl"));
        settle(&mut d);
        assert_eq!(d.open, Some(CommunityDialog::Share));
        crate::ui::kit::reset();
    }

    #[test]
    fn typing_goes_to_the_focused_field_and_no_key_leaks_to_the_page() {
        let mut d = with_share(share_form());
        let title = WidgetId::new("community-dialog")
            .with("share")
            .with("title");
        assert!(
            focus::is_focused(title),
            "the first field has focus when the dialog opens"
        );
        let mut leaked = true;
        frame(
            FrameInput {
                typed: "x y".into(),
                keys: vec![KeyCode::Space],
                ..FrameInput::default()
            },
            || {
                d.render(true);
                leaked = focus::consume_unclaimed(KeyCode::Space);
            },
        );
        assert_eq!(d.share.as_ref().unwrap().title.text, "Tunex y");
        assert!(!leaked, "Space stays in the field");
        crate::ui::kit::reset();
    }

    #[test]
    fn nickname_dialog_creates_an_account_or_cancels_leaving_nothing_open() {
        let mut d = Dialogs::new();
        d.ask(false, false, Next::Share);
        settle(&mut d);
        let r = nickname_rects();
        assert!(
            tap(&mut d, mid(r.create)).is_none(),
            "too short: refused here"
        );
        assert!(d.nickname.error.is_some());
        d.nickname.nick.type_in("moonlit_keys", 0);
        assert!(
            matches!(tap(&mut d, mid(r.create)), Some(Request::CreateAccount(n)) if n == "moonlit_keys")
        );
        d.nickname
            .apply_error(&api(ApiErrorCode::NicknameTaken, None));
        assert_eq!(
            d.open,
            Some(CommunityDialog::Nickname),
            "an error stays in the dialog"
        );
        assert_eq!(d.nickname.error.as_deref(), Some("That nickname is taken"));
        tap(&mut d, mid(r.cancel));
        assert_eq!(d.open, None);
        assert!(d.next.is_none());
        crate::ui::kit::reset();
    }

    #[test]
    fn the_recovery_code_is_read_in_groups_of_four_and_fits_its_box() {
        let code = "ABCD-EFGH-IJKL-MNOP-QRST-UVWX-YZ23-4567-ABCD-EFGH-IJKL-MNOP-QRST";
        let lines = view::code_lines(code, 5);
        assert_eq!(
            lines,
            [
                "ABCD EFGH IJKL MNOP QRST",
                "UVWX YZ23 4567 ABCD EFGH",
                "IJKL MNOP QRST"
            ]
        );
        assert_eq!(
            view::code_lines("K7QF-2M9X-TR4D-88WN", 5),
            ["K7QF 2M9X TR4D 88WN"]
        );
        let r = recovery_rects(code);
        for line in &lines {
            assert!(
                crate::gfx::text_width(line, TextStyle::H3) < r.code.w - 40.0,
                "{line}"
            );
        }
    }

    #[test]
    fn every_dialog_button_is_44_px_or_more_and_inside_its_body() {
        let share = share_rects(&share_form());
        for r in [
            share.cancel,
            share.share,
            share.rights,
            share.stars,
            share.title,
            share.tags,
        ] {
            assert!(r.h >= 44.0, "{r:?}");
        }
        let n = nickname_rects();
        let rep = report_rects();
        let rec = recovery_rects("ABCD-EFGH");
        for r in [n.cancel, n.create, rep.cancel, rep.send, rec.saved] {
            assert!(r.h >= 44.0 && r.w >= 44.0, "{r:?}");
        }
        assert!(rep.reasons.h / 4.0 >= 44.0, "each reason is a 44 px row");
        assert!(
            share.share.right() <= share.tags.right() + 0.01
                && share.cancel.right() < share.share.x
        );
        // The tallest share dialog (a course with a two-line error) fits the canvas.
        let tall = view::share_rects(
            Rect::new(0.0, 0.0, 616.0, 0.0),
            true,
            Some(view::error_row_h(2)),
        );
        assert!(tall.height + 2.0 * 32.0 + 28.0 + 16.0 < 1080.0);
    }

    #[test]
    fn error_messages_cover_all_codes() {
        use ApiErrorCode::*;
        // Adding a code without a message here fails to compile.
        let all = |c: ApiErrorCode| match c {
            NicknameTaken
            | NicknameInvalid
            | BadSignature
            | ClockSkew
            | Replay
            | RateLimited
            | Banned
            | UploadBlocked
            | Struck
            | AlreadyShared
            | RightsRequired
            | InvalidFile
            | TooLarge
            | NotFound
            | NotOwner
            | InvalidScore
            | InsufficientCredits
            | Busy
            | NoAudio
            | TooLong
            | TranscriptionUnavailable
            | DeviceRemoved
            | LinkCodeInvalid
            | SpaceFull
            | SpaceReset
            | Unknown => c,
        };
        let codes = [
            NicknameTaken,
            NicknameInvalid,
            BadSignature,
            ClockSkew,
            Replay,
            RateLimited,
            Banned,
            UploadBlocked,
            Struck,
            AlreadyShared,
            RightsRequired,
            InvalidFile,
            TooLarge,
            NotFound,
            NotOwner,
            InvalidScore,
            InsufficientCredits,
            Busy,
            NoAudio,
            TooLong,
            TranscriptionUnavailable,
            DeviceRemoved,
            LinkCodeInvalid,
            SpaceFull,
            SpaceReset,
            Unknown,
        ];
        let mut seen = std::collections::HashSet::new();
        for c in codes {
            let msg = user_message(&api(all(c), None));
            assert!(!msg.is_empty());
            assert!(
                !msg.contains("server text"),
                "{c:?} must not show raw server text"
            );
            assert!(seen.insert(msg), "{c:?} shares its text with another code");
        }
        assert_eq!(seen.len(), 26);

        assert_eq!(
            user_message(&ClientError::Unreachable),
            "Can't reach the server"
        );
        assert_eq!(
            user_message(&api(ClockSkew, None)),
            "Check your computer's clock"
        );
        assert_eq!(
            user_message(&api(Struck, None)),
            "This song was removed after a report and can't be shared again"
        );
        assert_eq!(
            user_message(&api(NicknameTaken, None)),
            "That nickname is taken"
        );
        assert_eq!(
            user_message(&api(UploadBlocked, None)),
            "Sharing is blocked for this account"
        );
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
        assert_eq!(
            user_message(&api(AlreadyShared, Some(existing))),
            "Already shared by alice"
        );
    }

    fn plugin_share() -> PluginShareForm {
        let p = plugins::tests::plugin("mine", "Mine", "Glow", false);
        PluginShareForm::new("mine".into(), p, true)
    }

    #[test]
    fn publishing_a_plug_in_without_an_account_asks_for_a_nickname_then_uploads() {
        let mut d = Dialogs::new();
        d.open_plugin_share(plugin_share());
        let f = d.plugin_share.as_mut().unwrap();
        f.rights = true;
        f.publish_pending = true;
        assert!(!d.ask(false, false, Next::PublishPlugin));
        assert_eq!(d.open, Some(CommunityDialog::Nickname));
        d.account(Some("CODE".into()), true);
        d.finish_recovery(true);
        assert_eq!(d.open, Some(CommunityDialog::SharePlugin));
        headless(|| {
            assert!(matches!(d.render(true), Some(Request::Share { .. })) || d.open.is_some());
        });
        assert!(d.plugin_share.as_ref().unwrap().submitting);
    }

    #[test]
    fn cancelling_the_nickname_goes_back_to_the_plug_ins_share_dialog() {
        let mut d = Dialogs::new();
        d.open_plugin_share(plugin_share());
        d.plugin_share.as_mut().unwrap().publish_pending = true;
        d.ask(false, false, Next::PublishPlugin);
        d.cancel_nickname();
        assert_eq!(d.open, Some(CommunityDialog::SharePlugin));
        assert!(!d.plugin_share.as_ref().unwrap().publish_pending);
    }

    #[test]
    fn a_refused_plug_in_share_or_install_stays_in_its_dialog() {
        let mut scene = CommunityScene::blank();
        scene.dlg.open_plugin_share(plugin_share());
        scene.failure_line(Op::Share, &api(ApiErrorCode::Struck, None), true);
        let f = scene.dlg.plugin_share.as_ref().unwrap();
        assert!(
            f.error
                .as_deref()
                .unwrap()
                .starts_with("This plug-in was removed")
        );
        let item = plugins::tests::item("glow", "Glow", "", "ann", "blocks");
        scene.dlg.open_add(AddForm::new(item, false));
        scene.failure_line(Op::Download, &ClientError::Unreachable, true);
        assert_eq!(scene.dlg.open, Some(CommunityDialog::AddPlugin));
        assert!(matches!(
            &scene.dlg.add.as_ref().unwrap().fetched,
            plugins::Fetched::Failed(m) if m == "Can't reach the server"
        ));
        assert!(scene.error.is_none());
    }

    #[test]
    fn a_finished_install_closes_the_add_dialog_and_marks_only_the_plug_in_list() {
        let mut scene = CommunityScene::blank();
        let item = plugins::tests::item("glow", "Glow", "", "ann", "blocks");
        scene.dlg.open_add(AddForm::new(item.clone(), false));
        scene.list.set_kind(ItemKind::Course);
        assert!(scene.apply_downloaded(ItemKind::LightPlugin, &item.id, 2));
        assert_eq!(scene.dlg.open, None);
        assert!(scene.list.downloaded.is_empty(), "not the course list");
        assert!(!scene.apply_downloaded(ItemKind::Course, "ann/c", 1));
        assert_eq!(scene.list.downloaded.get("ann/c"), Some(&1));
    }
}

#[cfg(test)]
mod kids_shots;
#[cfg(test)]
mod kids_tests;
