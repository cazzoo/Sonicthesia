#![allow(clippy::result_large_err)] // `ClientError::Api` carries the server error as is
//! Community library, game side: a client run on a worker, the key store, and what has been
//! downloaded. The UI only talks to [`CommunityState`].
//!
//! The worker handles one request at a time, in order. Natively it is a thread that the
//! requests block; in a browser it is a task of the page's one thread, so the game runs while
//! a request waits. Nothing that the game also uses (a database transaction, a borrow) may be
//! held across an `.await`, and what was read before one is checked again after it.

pub mod client;
pub mod download;
pub mod fingerprint;
pub mod keystore;
pub mod kids;
pub mod local;
pub mod ranked;
pub mod scores;
pub mod server_url;
pub mod share;
// The My space page and the settings (the next steps of the synced space) call the rest.
#[allow(dead_code)]
pub mod space;
pub mod sync;
pub mod sync_schedule;
mod zip;

use client::{Client, ClientError, KidsFilter};
use community_proto::api::{
    Account, Board, FeedItem, ItemKind, ItemSummary, ListPage, ListQuery, PlayerProfile,
    PlayerStats, PlayerSummary, Report, Scope, ServerInfo, ShareMeta,
};
use community_proto::auth::Identity;
use kids_pack::Pack;
use std::collections::HashMap;
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, channel};

/// Which operation a [`Response::Failed`] belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Info,
    Account,
    List,
    Download,
    Share,
    Report,
    /// Deleting an item of one's own.
    Delete,
    /// Sending a ranked score.
    Submit,
    /// Sending level and streaks.
    Stats,
    Players,
    /// The Following list.
    Following,
    /// The feed of the people you follow.
    Feed,
    /// The minute balance.
    TranscribeCredits,
    /// A checkout page.
    TranscribeCheckout,
    /// Uploading audio to start a job.
    TranscribeStart,
    /// Polling or cancelling a job.
    TranscribeJob,
    /// Reading the songs and places of the personal space.
    SpaceInfo,
    SpaceAdd,
    SpaceRemove,
    SpaceDownload,
    BuyPlaces,
    /// Listing, renaming or removing linked computers.
    Devices,
    /// Making or using a link code, or getting the space back.
    Link,
    DeleteSpace,
    Export,
}

/// The song of a board: a local file (fingerprinted on the worker) or a known id.
#[derive(Debug, Clone, PartialEq)]
pub enum SongRef {
    Path(PathBuf),
    Id(String),
}

pub enum Request {
    Info,
    /// Look the account of the key on this computer up (if there is a key).
    LoadAccount,
    /// The same, for the app itself: nothing is shown to any page.
    RefreshAccount,
    CreateAccount(String),
    DeleteAccount,
    /// Remove the key from this computer.
    Forget,
    List {
        kind: ItemKind,
        query: ListQuery,
    },
    Download {
        kind: ItemKind,
        id: String,
        version: u32,
    },
    /// The text of a shared light plug-in, to show its code or to install it. Nothing is
    /// written to disk here.
    LightPluginFile {
        id: String,
        version: u32,
    },
    /// Write a fetched and checked light plug-in into the folder and remember its version.
    InstallLightPlugin {
        id: String,
        version: u32,
        text: String,
    },
    Share {
        item: share::ShareItem,
        meta: ShareMeta,
    },
    Report(Report),
    /// The kids packs of the community; answered by [`Response::KidsListed`].
    ListKidsPacks {
        query: ListQuery,
        filter: KidsFilter,
    },
    /// Fetch and check the pack `<nick>/<id>`, for the add dialog. Nothing is written.
    FetchKidsPack(String),
    /// Delete an item of one's own.
    DeleteItem {
        kind: ItemKind,
        id: String,
    },
    /// Queue a ranked score (keeping the best per song), then try to send all pending ones.
    SubmitScore {
        path: PathBuf,
        score: scores::PendingScore,
    },
    /// Try to send every pending score.
    SendPending,
    Board {
        song: SongRef,
        scope: Scope,
    },
    Follow(String),
    Unfollow(String),
    Following,
    Players(String),
    Player(String),
    Feed,
    PushStats(PlayerStats),
    /// Minute balance and packs.
    Credits,
    /// A checkout page for this pack id.
    Checkout(String),
    /// Queue a transcription of this WAV. A repeated `upload_id` never charges twice. With
    /// `keep`, the WAV is first saved there so a lost answer can be retried after a restart.
    StartTranscription {
        upload_id: String,
        wav: Vec<u8>,
        keep: Option<PathBuf>,
    },
    /// Send the WAV saved at `path` again under the same `upload_id`.
    ResumeTranscription {
        upload_id: String,
        path: PathBuf,
    },
    JobState(String),
    CancelJob(String),
    /// Sync the progress; `prefs` is the current value of the settings.
    Sync {
        prefs: sync::Prefs,
    },
    SpaceInfo,
    /// Upload a song of this computer to the space.
    SpaceAdd {
        path: PathBuf,
        title: String,
        subtitle: String,
    },
    SpaceRemove(String),
    /// Download a song of the space that is missing here.
    SpaceDownload(String),
    /// Keep a downloaded catalogue song in the space too; never answered to a page.
    SpacePick(String),
    /// One step of the background downloads after a sync; never answered to a page.
    Fetch(space::Fetch),
    BuyPlaces {
        request_id: String,
    },
    Devices,
    RenameDevice(String),
    RemoveDevice(String),
    LinkStart,
    /// Join an account with a code made on another computer.
    LinkClaim {
        code: String,
        name: String,
    },
    /// "Get your space back" with a recovery code: look its account up, then download every
    /// song of the space and switch syncing on.
    RestoreSpace(String),
    /// Replace the recovery code of the account; answered with the new one.
    NewRecoveryCode,
    DeleteSpace,
    ExportSpace(PathBuf),
}

pub enum Response {
    Info(ServerInfo),
    /// The account of this computer. `created` right after creating it, with the recovery
    /// code to show (none when the server kept another one).
    Account {
        account: Account,
        created: bool,
        recovery_code: Option<String>,
    },
    /// A new recovery code, to show once. Never stored.
    RecoveryCode(String),
    /// No key, or the key has no account.
    NoAccount,
    AccountRemoved,
    Forgotten,
    Listed {
        kind: ItemKind,
        page: ListPage,
        downloaded: HashMap<String, u32>,
    },
    Downloaded {
        kind: ItemKind,
        id: String,
        version: u32,
    },
    /// Answer to [`Request::LightPluginFile`]. The text is another player's: parse it with
    /// the light plug-in crate before using it.
    LightPluginFile {
        id: String,
        #[allow(dead_code)] // the dialog knows the version it asked for
        version: u32,
        text: String,
    },
    Shared(ItemSummary),
    Reported,
    /// A page of kids packs, with what was asked (to drop a late answer).
    KidsListed {
        query: ListQuery,
        filter: KidsFilter,
        page: ListPage,
    },
    KidsPack {
        id: String,
        pack: Box<Pack>,
    },
    KidsPackFailed {
        id: String,
        error: ClientError,
    },
    ItemDeleted {
        kind: ItemKind,
        id: String,
    },
    /// What happened to each pending score that was tried, per song path.
    Scores(Vec<(PathBuf, scores::ScoreOutcome)>),
    Board {
        song: SongRef,
        scope: Scope,
        board: Board,
    },
    BoardFailed {
        song: SongRef,
        scope: Scope,
        error: ClientError,
    },
    /// Follow or unfollow done; `followed` is the new state.
    Followed {
        nickname: String,
        followed: bool,
    },
    FollowingList(Vec<PlayerSummary>),
    PlayerResults {
        query: String,
        players: Vec<PlayerSummary>,
    },
    PlayerProfile(Box<PlayerProfile>),
    FeedItems(Vec<FeedItem>),
    StatsPushed,
    Credits(community_proto::credits::Credits),
    CheckoutUrl(String),
    JobStarted(community_proto::credits::JobCreated),
    /// The state of a job (also the answer to cancelling it).
    Job {
        id: String,
        state: community_proto::credits::JobState,
    },
    /// A sync ended. Kept out of the pages' inbox: see [`space::Space`].
    Synced(Result<Box<space::SyncDone>, ClientError>),
    /// The online space was deleted elsewhere (or here): syncing is off until asked again.
    SpaceReset,
    /// This computer was removed from its account and is signed out.
    DeviceRemoved,
    /// Downloaded songs got their titles; comes on top of the request's own answer.
    TitlesNamed,
    /// The songs and places; `local` maps the songs that are on this computer to their file.
    Space {
        info: Box<community_proto::space::SpaceInfo>,
        local: HashMap<String, PathBuf>,
    },
    SpaceDownloaded {
        sha: String,
        path: PathBuf,
    },
    SpacePicked,
    Fetched {
        item: space::Fetch,
        error: Option<ClientError>,
    },
    Devices(Vec<community_proto::space::Device>),
    LinkCode(community_proto::space::LinkCode),
    Linked {
        account: Account,
        /// False: this computer could not write the key, so it lasts until the app closes.
        key_saved: bool,
    },
    /// Got the space back with a recovery code.
    Recovered(Account),
    SpaceDeleted,
    /// The export was written; `missing` songs could not be put in it.
    Exported {
        path: PathBuf,
        missing: usize,
    },
    Failed {
        op: Op,
        error: ClientError,
    },
}

/// Which pages want an answer. Each page takes only its own (see `poll_where`).
impl Response {
    /// The song page's leaderboard.
    pub fn is_board(&self) -> bool {
        matches!(self, Response::Board { .. } | Response::BoardFailed { .. })
    }

    /// The profile page.
    pub fn is_profile(&self) -> bool {
        matches!(
            self,
            Response::FollowingList(_)
                | Response::FeedItems(_)
                | Response::Failed {
                    op: Op::Players | Op::Following | Op::Feed,
                    ..
                }
        )
    }

    /// The Create page's transcription panel (and the balance line, see `is_account_page`).
    pub fn is_transcribe(&self) -> bool {
        matches!(
            self,
            Response::Credits(_)
                | Response::CheckoutUrl(_)
                | Response::JobStarted(_)
                | Response::Job { .. }
                | Response::Failed {
                    op: Op::TranscribeCredits
                        | Op::TranscribeCheckout
                        | Op::TranscribeStart
                        | Op::TranscribeJob,
                    ..
                }
        )
    }

    /// My space and the space settings.
    pub fn is_space(&self) -> bool {
        matches!(
            self,
            Response::Space { .. }
                | Response::SpaceDownloaded { .. }
                | Response::Devices(_)
                | Response::LinkCode(_)
                | Response::Linked { .. }
                | Response::Recovered(_)
                | Response::SpaceDeleted
                | Response::Exported { .. }
                | Response::Failed {
                    op: Op::SpaceInfo
                        | Op::SpaceAdd
                        | Op::SpaceRemove
                        | Op::SpaceDownload
                        | Op::BuyPlaces
                        | Op::Devices
                        | Op::Link
                        | Op::DeleteSpace
                        | Op::Export,
                    ..
                }
        )
    }

    /// Settings > Community.
    pub fn is_account_page(&self) -> bool {
        matches!(
            self,
            Response::Credits(_)
                | Response::Account { .. }
                | Response::NoAccount
                | Response::RecoveryCode(_)
                | Response::AccountRemoved
                | Response::Forgotten
                | Response::Failed {
                    op: Op::Account,
                    ..
                }
        )
    }

    /// The community library scene.
    pub fn is_community_scene(&self) -> bool {
        !self.is_board()
            && !self.is_transcribe()
            && !matches!(
                self,
                Response::FollowingList(_)
                    | Response::FeedItems(_)
                    | Response::Scores(_)
                    | Response::RecoveryCode(_)
            )
            && !matches!(
                self,
                Response::Failed {
                    op: Op::Submit | Op::Stats,
                    ..
                }
            )
    }
}

/// App-wide effects of an answer, applied by the app whichever page is open.
#[derive(Debug, Clone, PartialEq)]
pub enum AppEvent {
    /// A download finished: new song files may be there.
    Downloaded,
    Shared,
    /// An account was made or linked here: progress is synced from now on.
    SignedIn,
    /// The account was forgotten or deleted, or the online space was: sync is asked again.
    SignedOut,
    /// Another computer removed this one.
    Removed,
    /// The background downloads brought song files.
    SongsFetched,
    /// A sync ended: `changed` local records, and the preferences to apply with the value
    /// that was sent.
    Synced {
        changed: usize,
        prefs: Option<Box<(sync::Prefs, sync::Prefs)>>,
    },
    /// A sync failed part way: the database may have changed anyway.
    SyncFailed,
}

/// Handle to the worker thread.
pub struct CommunityState {
    /// `None` when the worker could not start.
    tx: Option<platform::task::AsyncWorker<Request>>,
    rx: Receiver<Response>,
    /// Requests whose answer has not been taken in by `pump` yet.
    pending: usize,
    /// The account of this computer, as last confirmed by the server.
    pub account: Option<Account>,
    pub has_key: bool,
    pub takedown_contact: Option<String>,
    /// How the last tried score of each song was received (for the score screen).
    score_outcomes: HashMap<PathBuf, scores::ScoreOutcome>,
    /// Answers no page has taken yet; `poll_where` hands them out.
    inbox: Vec<Response>,
    /// One entry per request in flight, in order: its answer is for the app only.
    silent: std::collections::VecDeque<bool>,
    app_events: Vec<AppEvent>,
    /// The personal space: status, last known songs and places, and the sync schedule.
    pub space: space::Space,
    has_server: bool,
    /// The library of this run is a temporary one: nothing of it is synced.
    temporary_library: bool,
}

/// A new account whose key could not be written: the wording of a link and a restore.
pub const ACCOUNT_KEY_UNSAVED: &str = "This computer could not save its key. Keep your \
                                       recovery code: you need it after you close the app.";
const KEY_UNREADABLE: &str = "the key file cannot be read, so no account was made";

/// Answers kept for a scene that has not polled yet.
const INBOX_LIMIT: usize = 100;

impl CommunityState {
    /// `base` is the game's config folder (`None`: nothing is stored on disk).
    pub fn new(server: Option<&str>, db_path: PathBuf, base: Option<PathBuf>) -> CommunityState {
        let (resp_tx, rx) = channel::<Response>();
        let identity = base
            .as_ref()
            .and_then(|b| keystore::load_at(&keystore::key_path_in(b)));
        let has_key = identity.is_some();
        let space = space::Space::load(base.as_deref());
        let has_server = server.is_some();
        let temporary_library = crate::context::is_temporary_library(&db_path);
        let client = Client::new(server.unwrap_or_default().to_string(), identity);
        let mut worker = Worker {
            client,
            db_path,
            base,
            account: None,
            titles: HashMap::new(),
            named: Default::default(),
        };
        // The worker is tied to one player's database and key. After a change of player its
        // `resp_tx` has no receiver: the running request ends on the old player's files, its
        // answer is dropped, and the worker stops.
        let spawned = platform::task::async_worker("community", async move |req: Request| {
            // Trying another identity must not sign this one out.
            let own_identity = !matches!(req, Request::RestoreSpace(_) | Request::LinkClaim { .. });
            let resp = worker.handle(req).await;
            let removed = own_identity && space::is_removed(&resp);
            if removed {
                worker.sign_out_removed();
            }
            if worker.named.take() && resp_tx.send(Response::TitlesNamed).is_err() {
                return ControlFlow::Break(());
            }
            // The extra answer goes first: the request's own answer follows.
            if removed && resp_tx.send(Response::DeviceRemoved).is_err() {
                return ControlFlow::Break(());
            }
            match resp_tx.send(resp) {
                Ok(()) => ControlFlow::Continue(()),
                Err(_) => ControlFlow::Break(()),
            }
        });
        let tx = spawned
            .inspect_err(|e| log::error!("could not start the community worker: {e}"))
            .ok();
        CommunityState {
            tx,
            rx,
            pending: 0,
            account: None,
            has_key,
            takedown_contact: None,
            score_outcomes: HashMap::new(),
            inbox: Vec::new(),
            silent: Default::default(),
            app_events: Vec::new(),
            space,
            has_server,
            temporary_library,
        }
    }

    /// Queue a request; returns immediately.
    pub fn submit(&mut self, req: Request) {
        if let Request::SubmitScore { path, .. } = &req {
            self.score_outcomes.remove(path);
        }
        let silent = matches!(
            req,
            Request::SendPending
                | Request::RefreshAccount
                | Request::PushStats(_)
                | Request::Sync { .. }
                | Request::SpacePick(_)
                | Request::Fetch(_)
        );
        if matches!(req, Request::Sync { .. }) {
            self.space.sync_started();
        }
        // Another computer is about to join: send what changed here since the last sync.
        if matches!(req, Request::LinkStart) {
            self.sync_now();
        }
        self.pending += 1;
        self.silent.push_back(silent);
        if self.tx.as_ref().is_none_or(|tx| tx.send(req).is_err()) {
            self.pending = self.pending.saturating_sub(1);
            self.silent.pop_back();
        }
    }

    /// Take in what the worker has answered (the app calls this every frame): the account,
    /// score and app-wide state update at once; the answers a page asked for wait in the inbox
    /// for [`poll_where`](Self::poll_where).
    pub fn pump(&mut self) {
        while let Ok(r) = self.rx.try_recv() {
            // `DeviceRemoved` and `TitlesNamed` come on top of a request's own answer.
            if matches!(r, Response::TitlesNamed) {
                self.app_events.push(AppEvent::SongsFetched);
                continue;
            }
            // `DeviceRemoved` is no answer to a request: it does not lower `pending`.
            let answer = !matches!(r, Response::DeviceRemoved);
            if answer {
                self.pending = self.pending.saturating_sub(1);
            }
            let silent = answer && self.silent.pop_front().unwrap_or(false);
            self.take_space_answer(&r);
            match &r {
                Response::Account { account, .. } => {
                    self.account = Some(account.clone());
                    self.has_key = true;
                }
                Response::NoAccount => self.account = None,
                Response::Info(info) => self.takedown_contact = info.takedown_contact.clone(),
                Response::Scores(results) => {
                    for (path, outcome) in results {
                        self.score_outcomes.insert(path.clone(), outcome.clone());
                    }
                    continue;
                }
                // A light plug-in's own page says so, and it is no song to add to the library.
                Response::Downloaded { kind, .. } if *kind != ItemKind::LightPlugin => {
                    self.app_events.push(AppEvent::Downloaded)
                }
                Response::Shared(item) if item.kind != ItemKind::LightPlugin => {
                    self.app_events.push(AppEvent::Shared)
                }
                Response::StatsPushed => continue,
                Response::Failed {
                    op: Op::Submit | Op::Stats,
                    ..
                } => continue,
                _ => {}
            }
            if silent
                || matches!(
                    r,
                    Response::Synced(_) | Response::SpaceReset | Response::DeviceRemoved
                )
            {
                continue;
            }
            self.inbox.push(r);
            if self.inbox.len() > INBOX_LIMIT {
                self.inbox.remove(0);
            }
        }
    }

    /// Take the answers `want` accepts; the others stay for the page they belong to.
    pub fn poll_where(&mut self, want: impl Fn(&Response) -> bool) -> Vec<Response> {
        self.pump();
        let (mine, rest): (Vec<_>, Vec<_>) = std::mem::take(&mut self.inbox)
            .into_iter()
            .partition(|r| want(r));
        self.inbox = rest;
        mine
    }

    /// Everything not taken yet.
    #[cfg(test)]
    pub fn poll(&mut self) -> Vec<Response> {
        self.poll_where(|_| true)
    }

    /// App-wide effects since the last call (toasts, library rescan).
    pub fn take_app_events(&mut self) -> Vec<AppEvent> {
        self.pump();
        std::mem::take(&mut self.app_events)
    }

    /// How the score of this song was last received.
    pub fn score_outcome(&self, path: &Path) -> Option<&scores::ScoreOutcome> {
        self.score_outcomes.get(path)
    }

    /// A request has no answer taken in yet (`pump` takes answers in).
    pub fn busy(&self) -> bool {
        self.pending > 0
    }
}

struct Worker {
    client: Client,
    db_path: PathBuf,
    base: Option<PathBuf>,
    /// The account id of the identity, once the server said it.
    account: Option<String>,
    /// Title and subtitle of the catalogue songs listed, to name a downloaded one.
    titles: HashMap<String, (String, String)>,
    /// A downloaded song got its title during this request: the library is scanned again.
    named: std::cell::Cell<bool>,
}

impl Worker {
    async fn start_transcription(&self, wav: &[u8], upload_id: &str) -> Response {
        match self.client.start_transcription(wav, upload_id).await {
            Ok(j) => Response::JobStarted(j),
            Err(error) => Response::Failed {
                op: Op::TranscribeStart,
                error,
            },
        }
    }

    async fn handle(&mut self, req: Request) -> Response {
        match req {
            Request::Info => match self.client.info().await {
                Ok(i) => Response::Info(i),
                Err(error) => Response::Failed {
                    op: Op::Info,
                    error,
                },
            },
            Request::LoadAccount | Request::RefreshAccount => self.load_account().await,
            Request::CreateAccount(nick) => self.create_account(&nick).await,
            Request::DeleteAccount => match self.client.delete_account().await {
                Ok(()) => {
                    self.sign_out();
                    Response::AccountRemoved
                }
                Err(error) => Response::Failed {
                    op: Op::Account,
                    error,
                },
            },
            Request::Forget => {
                self.sign_out();
                Response::Forgotten
            }
            Request::List { kind, query } => match self.client.list(kind, &query).await {
                Ok(page) => {
                    if kind == ItemKind::Song {
                        self.name_songs(
                            page.items
                                .iter()
                                .map(|i| (i.id.as_str(), i.title.as_str(), i.subtitle.as_str())),
                        );
                        self.titles.extend(
                            page.items
                                .iter()
                                .map(|i| (i.id.clone(), (i.title.clone(), i.subtitle.clone()))),
                        );
                    }
                    let mut downloaded: HashMap<String, u32> = self
                        .db()
                        .map(|c| local::all_versions(&c, kind).into_iter().collect())
                        .unwrap_or_default();
                    if kind == ItemKind::LightPlugin {
                        // One deleted since can be added again.
                        downloaded.retain(|id, _| self.has_light_plugin(id));
                    }
                    Response::Listed {
                        kind,
                        page,
                        downloaded,
                    }
                }
                Err(error) => Response::Failed {
                    op: Op::List,
                    error,
                },
            },
            Request::Download { kind, id, version } => {
                match self.download(kind, &id, version).await {
                    Ok(()) => Response::Downloaded { kind, id, version },
                    Err(error) => Response::Failed {
                        op: Op::Download,
                        error,
                    },
                }
            }
            Request::InstallLightPlugin { id, version, text } => {
                match self.install_light_plugin(&id, version, &text) {
                    Ok(()) => Response::Downloaded {
                        kind: ItemKind::LightPlugin,
                        id,
                        version,
                    },
                    Err(error) => Response::Failed {
                        op: Op::Download,
                        error,
                    },
                }
            }
            Request::LightPluginFile { id, version } => match self.light_plugin_text(&id).await {
                Ok(text) => Response::LightPluginFile { id, version, text },
                Err(error) => Response::Failed {
                    op: Op::Download,
                    error,
                },
            },
            Request::Share { item, meta } => {
                match share::run_share(&self.client, item, &meta).await {
                    Ok(summary) => Response::Shared(summary),
                    Err(error) => Response::Failed {
                        op: Op::Share,
                        error,
                    },
                }
            }
            Request::Report(r) => match self.client.report(&r).await {
                Ok(()) => Response::Reported,
                Err(error) => Response::Failed {
                    op: Op::Report,
                    error,
                },
            },
            Request::ListKidsPacks { query, filter } => {
                match self.client.list_kids_packs(&query, filter).await {
                    Ok(page) => Response::KidsListed {
                        query,
                        filter,
                        page,
                    },
                    Err(error) => Response::Failed {
                        op: Op::List,
                        error,
                    },
                }
            }
            Request::FetchKidsPack(id) => match kids::fetch(&self.client, &id).await {
                Ok(pack) => Response::KidsPack {
                    id,
                    pack: Box::new(pack),
                },
                Err(error) => Response::KidsPackFailed { id, error },
            },
            Request::DeleteItem { kind, id } => match self.client.delete_item(kind, &id).await {
                Ok(()) => Response::ItemDeleted { kind, id },
                Err(error) => Response::Failed {
                    op: Op::Delete,
                    error,
                },
            },
            Request::SubmitScore { path, score } => {
                scores::queue_best(&self.db_path, &path, score);
                self.send_pending().await
            }
            Request::SendPending => self.send_pending().await,
            Request::Board { song, scope } => {
                let id = match &song {
                    SongRef::Id(id) => Ok(id.clone()),
                    SongRef::Path(p) => fingerprint::song_fingerprint(&self.db_path, p),
                };
                let board = match id {
                    Ok(id) => self.client.board(&id, scope).await,
                    Err(e) => Err(ClientError::BadResponse(e.to_string())),
                };
                match board {
                    Ok(board) => Response::Board { song, scope, board },
                    Err(error) => Response::BoardFailed { song, scope, error },
                }
            }
            Request::Follow(nick) => match self.client.follow(&nick).await {
                Ok(()) => Response::Followed {
                    nickname: nick,
                    followed: true,
                },
                Err(error) => Response::Failed {
                    op: Op::Players,
                    error,
                },
            },
            Request::Unfollow(nick) => match self.client.unfollow(&nick).await {
                Ok(()) => Response::Followed {
                    nickname: nick,
                    followed: false,
                },
                Err(error) => Response::Failed {
                    op: Op::Players,
                    error,
                },
            },
            Request::Following => match self.client.following().await {
                Ok(v) => Response::FollowingList(v),
                Err(error) => Response::Failed {
                    op: Op::Following,
                    error,
                },
            },
            Request::Players(q) => match self.client.players(&q).await {
                Ok(players) => Response::PlayerResults { query: q, players },
                Err(error) => Response::Failed {
                    op: Op::Players,
                    error,
                },
            },
            Request::Player(nick) => match self.client.player(&nick).await {
                Ok(p) => Response::PlayerProfile(Box::new(self.with_local_titles(p))),
                Err(error) => Response::Failed {
                    op: Op::Players,
                    error,
                },
            },
            Request::Feed => match self.client.feed().await {
                Ok(v) => Response::FeedItems(self.with_local_feed_titles(v)),
                Err(error) => Response::Failed {
                    op: Op::Feed,
                    error,
                },
            },
            Request::Credits => match self.client.credits().await {
                Ok(c) => Response::Credits(c),
                Err(error) => Response::Failed {
                    op: Op::TranscribeCredits,
                    error,
                },
            },
            Request::Checkout(pack) => match self.client.checkout(&pack).await {
                Ok(c) => Response::CheckoutUrl(c.checkout_url),
                Err(error) => Response::Failed {
                    op: Op::TranscribeCheckout,
                    error,
                },
            },
            Request::StartTranscription {
                upload_id,
                wav,
                keep,
            } => {
                if let Some(path) = keep {
                    // Saved before sending: if the answer is lost, the same audio can be re-sent.
                    let _ = crate::create::store::write_atomic(&path, &wav);
                }
                self.start_transcription(&wav, &upload_id).await
            }
            Request::ResumeTranscription { upload_id, path } => match platform::fs::read(&path) {
                Ok(wav) => self.start_transcription(&wav, &upload_id).await,
                Err(_) => Response::Failed {
                    op: Op::TranscribeStart,
                    error: ClientError::BadResponse("the saved audio is gone".into()),
                },
            },
            Request::JobState(id) => match self.client.job(&id).await {
                Ok(state) => Response::Job { id, state },
                Err(error) => Response::Failed {
                    op: Op::TranscribeJob,
                    error,
                },
            },
            Request::CancelJob(id) => match self.client.cancel_job(&id).await {
                Ok(state) => Response::Job { id, state },
                Err(error) => Response::Failed {
                    op: Op::TranscribeJob,
                    error,
                },
            },
            // A temporary library holds none of the player's totals.
            Request::PushStats(_) if crate::context::is_temporary_library(&self.db_path) => {
                Response::StatsPushed
            }
            Request::PushStats(s) => match self.client.put_stats(&s).await {
                Ok(()) => Response::StatsPushed,
                Err(error) => Response::Failed {
                    op: Op::Stats,
                    error,
                },
            },
            Request::Sync { prefs } => self.sync(prefs).await,
            Request::SpaceInfo => self.space_info().await,
            Request::SpaceAdd {
                path,
                title,
                subtitle,
            } => self.space_add(&path, title, subtitle).await,
            Request::SpaceRemove(sha) => self.space_remove(&sha).await,
            Request::SpaceDownload(sha) => self.space_download(sha).await,
            Request::SpacePick(sha) => self.space_pick(&sha).await,
            Request::Fetch(item) => self.fetch(item).await,
            Request::BuyPlaces { request_id } => self.buy_places(&request_id).await,
            Request::Devices => self.devices().await,
            Request::RenameDevice(name) => {
                let done = self.client.rename_device(&name).await;
                self.devices_after(done).await
            }
            Request::RemoveDevice(key) => {
                let done = self.client.remove_device(&key).await;
                self.devices_after(done).await
            }
            Request::LinkStart => match self.client.link_start().await {
                Ok(code) => Response::LinkCode(code),
                Err(error) => Response::Failed {
                    op: Op::Link,
                    error,
                },
            },
            Request::LinkClaim { code, name } => self.link_claim(&code, &name).await,
            Request::RestoreSpace(code) => self.restore_space(&code).await,
            Request::NewRecoveryCode => self.new_recovery_code().await,
            Request::DeleteSpace => self.delete_space().await,
            Request::ExportSpace(path) => self.export_space(path).await,
        }
    }

    fn set_identity(&mut self, id: Option<Identity>) {
        self.account = None;
        self.client.set_identity(id);
    }

    /// Send every pending score; answers with what happened to each song's score. A retryable
    /// error (unreachable, rate limited, an account the server does not know) keeps the row
    /// queued and reads as pending; a score the server will never take is dropped and rejected.
    async fn send_pending(&mut self) -> Response {
        use scores::ScoreOutcome;
        let all = scores::take_all(&self.db_path);
        let mut results: Vec<(PathBuf, ScoreOutcome)> = Vec::new();
        let mut stopped = false;
        for (path, pending) in all {
            if stopped {
                results.push((path, ScoreOutcome::Pending));
                continue;
            }
            let id = match fingerprint::song_fingerprint(&self.db_path, &path) {
                Ok(id) => id,
                Err(_) => {
                    // The file is gone: the score cannot be placed on a board.
                    scores::clear(&self.db_path, &path);
                    continue;
                }
            };
            match self.client.submit_score(&pending.submit(id)).await {
                Ok(ack) => {
                    scores::clear(&self.db_path, &path);
                    results.push((path, ScoreOutcome::Sent(ack)));
                }
                Err(ClientError::Api(e))
                    if e.code == community_proto::api::ApiErrorCode::InvalidScore =>
                {
                    // Never acceptable: drop it so it is not retried forever.
                    scores::clear(&self.db_path, &path);
                    results.push((path, ScoreOutcome::Rejected));
                }
                Err(ClientError::Unreachable) => {
                    results.push((path, ScoreOutcome::Pending));
                    stopped = true;
                }
                Err(_) => results.push((path, ScoreOutcome::Pending)),
            }
        }

        Response::Scores(results)
    }

    /// Title of a local song with this fingerprint (one that was ranked or shown before).
    fn local_title(c: &rusqlite::Connection, song_id: &str) -> Option<String> {
        let path = fingerprint::path_for(c, song_id)?;
        c.query_row(
            "SELECT name FROM songs WHERE file_path = ?1",
            [&path],
            |r| r.get::<_, String>(0),
        )
        .ok()
    }

    /// Fill in the title of best songs the server does not know, from local songs.
    fn with_local_titles(&self, mut p: PlayerProfile) -> PlayerProfile {
        let Some(c) = self.db() else { return p };
        for b in p.best.iter_mut().filter(|b| b.song_title.is_none()) {
            b.song_title = Self::local_title(&c, &b.song_id);
        }
        p
    }

    fn with_local_feed_titles(&self, mut items: Vec<FeedItem>) -> Vec<FeedItem> {
        let Some(c) = self.db() else { return items };
        for i in items.iter_mut().filter(|i| i.song_title.is_none()) {
            i.song_title = Self::local_title(&c, &i.song_id);
        }
        items
    }

    /// Whether the key is now on disk (true without a config folder: nothing to save).
    fn save_key(&self, id: &Identity) -> bool {
        if let Some(b) = &self.base
            && let Err(e) = keystore::save_at(&keystore::key_path_in(b), id)
        {
            log::warn!("could not save the key: {e}");
            return false;
        }
        true
    }

    /// Whether [`save_key`](Self::save_key) can be expected to work.
    fn can_save_key(&self) -> bool {
        self.base.as_ref().is_none_or(|b| {
            keystore::check_writable(&keystore::key_path_in(b))
                .inspect_err(|e| log::warn!("the key cannot be saved: {e}"))
                .is_ok()
        })
    }

    /// Remove the key file, only when it holds the key that is signed in.
    fn forget_key(&self) {
        if let Some(b) = &self.base {
            let path = keystore::key_path_in(b);
            let stored = keystore::load_at(&path).map(|id| id.public_hex());
            if stored.is_some() && stored == self.client.identity().map(Identity::public_hex) {
                let _ = keystore::forget_at(&path);
            }
        }
    }

    /// A key file that is there but cannot be read: it may hold the player's only key.
    fn key_unreadable(&self) -> bool {
        self.base.as_ref().is_some_and(|b| {
            keystore::read_at(&keystore::key_path_in(b))
                .is_err_and(|e| e.kind() != std::io::ErrorKind::InvalidData)
        })
    }

    fn db(&self) -> Option<rusqlite::Connection> {
        rusqlite::Connection::open(&self.db_path).ok()
    }

    async fn load_account(&mut self) -> Response {
        if self.client.identity().is_none() {
            return Response::NoAccount;
        }
        match self.client.account_for_key().await {
            Ok(account) => {
                self.account = Some(account.public_key.clone());
                Response::Account {
                    account,
                    created: false,
                    recovery_code: None,
                }
            }
            Err(ClientError::Api(e)) if e.code == community_proto::api::ApiErrorCode::NotFound => {
                // A removed computer reads as no account here: a signed route tells them
                // apart.
                match self.client.devices().await {
                    Err(error) if space::is_device_removed(&error) => Response::Failed {
                        op: Op::Account,
                        error,
                    },
                    _ => Response::NoAccount,
                }
            }
            Err(error) => Response::Failed {
                op: Op::Account,
                error,
            },
        }
    }

    async fn create_account(&mut self, nick: &str) -> Response {
        let fresh = self.client.identity().is_none();
        let previous = self.client.identity().map(keystore::duplicate);
        if fresh {
            if self.key_unreadable() {
                return Response::Failed {
                    op: Op::Account,
                    error: ClientError::BadResponse(KEY_UNREADABLE.into()),
                };
            }
            self.set_identity(Some(Identity::generate()));
        }
        // The recovery code is a key of its own: only its public half leaves, and nothing
        // here keeps it.
        let recovery = Identity::generate();
        let public = recovery.public_hex();
        match self.client.create_account(nick, Some(&public)).await {
            Ok(created) => {
                let id = self.client.identity().expect("identity set above");
                if !self.save_key(id) {
                    crate::context::notify(ACCOUNT_KEY_UNSAVED);
                }
                // An account that was there already kept its first code: ours is not one.
                let code = (created.recovery_key.as_deref() == Some(public.as_str()))
                    .then(|| recovery.recovery_code());
                let account = Account {
                    nickname: created.nickname,
                    public_key: created.public_key,
                };
                self.account = Some(account.public_key.clone());
                // Names this computer in the list of devices; it can be renamed there.
                if let Err(e) = self
                    .client
                    .rename_device(space::default_device_name())
                    .await
                {
                    log::debug!("could not name this computer: {e:?}");
                }
                Response::Account {
                    account,
                    created: true,
                    recovery_code: code,
                }
            }
            Err(error) => {
                if fresh {
                    self.set_identity(previous);
                }
                Response::Failed {
                    op: Op::Account,
                    error,
                }
            }
        }
    }

    async fn light_plugin_text(&self, id: &str) -> Result<String, ClientError> {
        let bytes = self.client.download(ItemKind::LightPlugin, id).await?;
        String::from_utf8(bytes).map_err(|e| ClientError::BadResponse(e.to_string()))
    }

    fn light_plugin_folder(&self) -> Option<PathBuf> {
        self.base
            .as_ref()
            .map(|b| b.join(crate::light_plugins::store::FOLDER))
    }

    fn has_light_plugin(&self, id: &str) -> bool {
        self.light_plugin_folder().is_some_and(|dir| {
            id.split_once('/')
                .is_some_and(|(nick, id)| crate::light_plugins::store::has_in(&dir, nick, id))
        })
    }

    fn install_light_plugin(
        &mut self,
        id: &str,
        version: u32,
        text: &str,
    ) -> Result<(), ClientError> {
        let bad = |m: String| ClientError::BadResponse(m);
        let dir = self
            .light_plugin_folder()
            .ok_or_else(|| bad("no config directory".into()))?;
        let (nick, _) = id
            .split_once('/')
            .ok_or_else(|| bad("bad plug-in id".into()))?;
        let key = crate::light_plugins::store::install_in(&dir, nick, text).map_err(bad)?;
        let file = dir.join(format!("{key}.lightplugin"));
        self.mark(ItemKind::LightPlugin, id, version, &file);
        Ok(())
    }

    pub(super) async fn download(
        &mut self,
        kind: ItemKind,
        id: &str,
        version: u32,
    ) -> Result<(), ClientError> {
        let bad = |m: String| ClientError::BadResponse(m);
        let base = self
            .base
            .clone()
            .ok_or_else(|| bad("no config directory".into()))?;
        let songs = download::songs_dir_in(&base);
        let bytes = self.client.download(kind, id).await?;
        match kind {
            ItemKind::Song => {
                if community_proto::ids::song_id(&bytes) != id {
                    return Err(bad("the server sent a different file than asked for".into()));
                }
                if let Some((title, subtitle)) = self.titles.get(id) {
                    download::save_song_title(&songs, id, title, subtitle)
                        .map_err(|e| bad(e.to_string()))?;
                }
                let path =
                    download::install_song_in(&songs, &bytes).map_err(|e| bad(e.to_string()))?;
                self.mark(kind, id, version, &path);
            }
            ItemKind::Course => {
                let text = String::from_utf8(bytes).map_err(|e| bad(e.to_string()))?;
                let (nick, _) = id
                    .split_once('/')
                    .ok_or_else(|| bad("bad course id".into()))?;
                for song in download::course_song_ids(&text).map_err(bad)? {
                    if local::song_path_in(&songs, &song).is_some() {
                        continue;
                    }
                    let midi = self.client.download(ItemKind::Song, &song).await?;
                    if community_proto::ids::song_id(&midi) != song {
                        return Err(bad("the server sent a different file than asked for".into()));
                    }
                    let path =
                        download::install_song_in(&songs, &midi).map_err(|e| bad(e.to_string()))?;
                    self.mark(ItemKind::Song, &song, 1, &path);
                }
                let path =
                    download::install_course_in(&download::courses_dir_in(&base), nick, &text)
                        .map_err(bad)?;
                self.mark(kind, id, version, &path);
            }
            // A kids pack goes to children, not to the player: see `kids::add`.
            ItemKind::KidsPack => {
                return Err(bad("a kids pack is added for a child".into()));
            }
            // Fetched, checked and then installed: see `Request::InstallLightPlugin`.
            ItemKind::LightPlugin => {
                return Err(bad("light plug-ins cannot be installed yet".into()));
            }
        }
        Ok(())
    }

    fn mark(&self, kind: ItemKind, id: &str, version: u32, path: &std::path::Path) {
        let name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if let Some(c) = self.db()
            && let Err(e) = local::mark_downloaded(&c, kind, id, version, name)
        {
            log::warn!("could not record the download: {e}");
        }
    }
}

/// Whether ranked scores are queued and sent: sharing is on, there is a server, and this computer
/// has a key (the account itself need not be loaded: the game may have started offline).
pub fn ranking_on(share_scores: bool, server_present: bool, has_key: bool) -> bool {
    share_scores && server_present && has_key
}

/// Song folders to scan: the player's own plus the community songs folder (never saved to the
/// player's folder list).
pub fn scan_directories(configured: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut dirs = configured;
    // In a browser there are no folders of the player's: the songs they handed over.
    if !platform::caps().folders
        && let Some(d) = crate::added_songs::songs_dir()
    {
        dirs.push(d);
    }
    if let Some(d) = download::community_songs_dir()
        && !dirs.contains(&d)
    {
        dirs.push(d);
    }
    if let Some(d) = crate::create::store::recordings_dir()
        && !dirs.contains(&d)
    {
        dirs.push(d);
    }
    dirs
}

#[cfg(test)]
mod space_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
pub(crate) mod testutil;
