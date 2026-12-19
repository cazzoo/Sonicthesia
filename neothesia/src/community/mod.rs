#![allow(clippy::result_large_err)] // `ClientError::Api` carries the server error as is
//! Community library, game side: a blocking client run on a worker thread, the key store,
//! and what has been downloaded. The UI thread only talks to [`CommunityState`].

pub mod client;
pub mod download;
pub mod fingerprint;
pub mod keystore;
pub mod local;
pub mod ranked;
pub mod scores;
pub mod server_url;
pub mod share;

use client::{Client, ClientError};
use community_proto::api::{
    Account, Board, FeedItem, ItemKind, ItemSummary, ListPage, ListQuery, PlayerProfile, PlayerStats,
    PlayerSummary, Report, ScoreAck, Scope, ServerInfo, ShareMeta,
};
use community_proto::auth::Identity;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};

/// Which operation a [`Response::Failed`] belongs to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Info,
    Account,
    List,
    Download,
    Share,
    Report,
    /// Sending a ranked score.
    Submit,
    Scores,
    Players,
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
    CreateAccount(String),
    /// Use the identity of this recovery code and look its account up.
    Restore(String),
    DeleteAccount,
    /// Remove the key from this computer.
    Forget,
    List { kind: ItemKind, query: ListQuery },
    Download { kind: ItemKind, id: String, version: u32 },
    Share { item: share::ShareItem, meta: ShareMeta },
    Report(Report),
    /// Queue a ranked score (keeping the best per song), then try to send all pending ones.
    SubmitScore { path: PathBuf, score: scores::PendingScore },
    /// Try to send every pending score.
    SendPending,
    Board { song: SongRef, scope: Scope },
    Follow(String),
    Unfollow(String),
    Following,
    Players(String),
    Player(String),
    Feed,
    PushStats(PlayerStats),
}

pub enum Response {
    Info(ServerInfo),
    /// The account of this computer; the recovery code is set only right after creating it.
    Account { account: Account, recovery_code: Option<String> },
    /// No key, or the key has no account.
    NoAccount,
    AccountRemoved,
    Forgotten,
    Listed { kind: ItemKind, page: ListPage, downloaded: HashMap<String, u32> },
    Downloaded { kind: ItemKind, id: String, version: u32 },
    Shared(ItemSummary),
    Reported,
    /// A pending score reached the server.
    ScoreSent { path: PathBuf, ack: ScoreAck },
    /// The server could not be reached; the score stays queued.
    ScorePending { path: PathBuf },
    NothingPending,
    Board { song: SongRef, scope: Scope, board: Board },
    /// Follow or unfollow done; `followed` is the new state.
    Followed { nickname: String, followed: bool },
    FollowingList(Vec<PlayerSummary>),
    PlayerResults { query: String, players: Vec<PlayerSummary> },
    PlayerProfile(Box<PlayerProfile>),
    FeedItems(Vec<FeedItem>),
    StatsPushed,
    Failed { op: Op, error: ClientError },
}

/// Handle to the worker thread.
pub struct CommunityState {
    tx: Sender<Request>,
    rx: Receiver<Response>,
    pending: Arc<AtomicUsize>,
    /// The account of this computer, as last confirmed by the server.
    pub account: Option<Account>,
    pub has_key: bool,
    pub takedown_contact: Option<String>,
    /// How the score of the run just played was received (for the score screen).
    pub last_score: Option<scores::ScoreOutcome>,
    /// Answers nobody has taken yet; `poll` hands them out.
    inbox: Vec<Response>,
}

/// Answers kept for a scene that has not polled yet.
const INBOX_LIMIT: usize = 100;

impl CommunityState {
    /// `base` is the game's config folder (`None`: nothing is stored on disk).
    pub fn new(server: Option<&str>, db_path: PathBuf, base: Option<PathBuf>) -> CommunityState {
        let (tx, req_rx) = channel::<Request>();
        let (resp_tx, rx) = channel::<Response>();
        let pending = Arc::new(AtomicUsize::new(0));
        let worker_pending = pending.clone();
        let identity = base.as_ref().and_then(|b| keystore::load_at(&keystore::key_path_in(b)));
        let has_key = identity.is_some();
        let client = Client::new(server.unwrap_or_default().to_string(), identity);
        let spawned = std::thread::Builder::new().name("community".into()).spawn(move || {
            let mut worker = Worker { client, db_path, base };
            while let Ok(req) = req_rx.recv() {
                let resp = worker.handle(req);
                worker_pending.fetch_sub(1, Ordering::SeqCst);
                if resp_tx.send(resp).is_err() {
                    break;
                }
            }
        });
        if let Err(e) = spawned {
            log::error!("could not start the community worker: {e}");
        }
        CommunityState {
            tx,
            rx,
            pending,
            account: None,
            has_key,
            takedown_contact: None,
            last_score: None,
            inbox: Vec::new(),
        }
    }

    /// Queue a request; returns immediately.
    pub fn submit(&mut self, req: Request) {
        if matches!(req, Request::SubmitScore { .. }) {
            self.last_score = None;
        }
        self.pending.fetch_add(1, Ordering::SeqCst);
        if self.tx.send(req).is_err() {
            self.pending.fetch_sub(1, Ordering::SeqCst);
        }
    }

    /// Take in what the worker has answered: the account and score state update at once (the
    /// app calls this every frame); the other answers wait for [`poll`](Self::poll).
    pub fn pump(&mut self) {
        while let Ok(r) = self.rx.try_recv() {
            match &r {
                Response::Account { account, .. } => {
                    self.account = Some(account.clone());
                    self.has_key = true;
                }
                Response::NoAccount | Response::AccountRemoved => self.account = None,
                Response::Forgotten => {
                    self.account = None;
                    self.has_key = false;
                }
                Response::Info(info) => self.takedown_contact = info.takedown_contact.clone(),
                Response::ScoreSent { ack, .. } => {
                    self.last_score = Some(scores::ScoreOutcome::Sent(ack.clone()));
                    continue;
                }
                Response::ScorePending { .. } => {
                    self.last_score = Some(scores::ScoreOutcome::Pending);
                    continue;
                }
                Response::NothingPending | Response::StatsPushed => continue,
                Response::Failed { op: Op::Submit, .. } => continue,
                _ => {}
            }
            self.inbox.push(r);
            if self.inbox.len() > INBOX_LIMIT {
                self.inbox.remove(0);
            }
        }
    }

    /// Non-blocking: everything the worker has answered since the last call.
    pub fn poll(&mut self) -> Vec<Response> {
        self.pump();
        std::mem::take(&mut self.inbox)
    }

    /// A request is still being worked on.
    pub fn busy(&self) -> bool {
        self.pending.load(Ordering::SeqCst) > 0
    }
}

struct Worker {
    client: Client,
    db_path: PathBuf,
    base: Option<PathBuf>,
}

impl Worker {
    fn handle(&mut self, req: Request) -> Response {
        match req {
            Request::Info => match self.client.info() {
                Ok(i) => Response::Info(i),
                Err(error) => Response::Failed { op: Op::Info, error },
            },
            Request::LoadAccount => self.load_account(None),
            Request::CreateAccount(nick) => self.create_account(&nick),
            Request::Restore(code) => match Identity::from_recovery_code(&code) {
                Ok(id) => {
                    let backup = self.client.identity().map(keystore::duplicate);
                    self.client.set_identity(Some(id));
                    let resp = self.load_account(None);
                    match &resp {
                        Response::Account { .. } => {
                            if let Some(id) = self.client.identity() {
                                self.save_key(id);
                            }
                        }
                        _ => self.client.set_identity(backup),
                    }
                    resp
                }
                Err(message) => Response::Failed {
                    op: Op::Account,
                    error: ClientError::BadResponse(message),
                },
            },
            Request::DeleteAccount => match self.client.delete_account() {
                Ok(()) => {
                    self.forget_key();
                    self.client.set_identity(None);
                    Response::AccountRemoved
                }
                Err(error) => Response::Failed { op: Op::Account, error },
            },
            Request::Forget => {
                self.forget_key();
                self.client.set_identity(None);
                Response::Forgotten
            }
            Request::List { kind, query } => match self.client.list(kind, &query) {
                Ok(page) => {
                    let downloaded = self
                        .db()
                        .map(|c| local::all_versions(&c, kind).into_iter().collect())
                        .unwrap_or_default();
                    Response::Listed { kind, page, downloaded }
                }
                Err(error) => Response::Failed { op: Op::List, error },
            },
            Request::Download { kind, id, version } => match self.download(kind, &id, version) {
                Ok(()) => Response::Downloaded { kind, id, version },
                Err(error) => Response::Failed { op: Op::Download, error },
            },
            Request::Share { item, meta } => match share::run_share(&self.client, item, &meta) {
                Ok(summary) => Response::Shared(summary),
                Err(error) => Response::Failed { op: Op::Share, error },
            },
            Request::Report(r) => match self.client.report(&r) {
                Ok(()) => Response::Reported,
                Err(error) => Response::Failed { op: Op::Report, error },
            },
            Request::SubmitScore { path, score } => {
                scores::queue_best(&self.db_path, &path, score);
                self.send_pending(Some(&path))
            }
            Request::SendPending => self.send_pending(None),
            Request::Board { song, scope } => {
                let id = match &song {
                    SongRef::Id(id) => Ok(id.clone()),
                    SongRef::Path(p) => fingerprint::song_fingerprint(&self.db_path, p),
                };
                match id.map_err(|e| ClientError::BadResponse(e.to_string())).and_then(|id| self.client.board(&id, scope)) {
                    Ok(board) => Response::Board { song, scope, board },
                    Err(error) => Response::Failed { op: Op::Scores, error },
                }
            }
            Request::Follow(nick) => match self.client.follow(&nick) {
                Ok(()) => Response::Followed { nickname: nick, followed: true },
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::Unfollow(nick) => match self.client.unfollow(&nick) {
                Ok(()) => Response::Followed { nickname: nick, followed: false },
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::Following => match self.client.following() {
                Ok(v) => Response::FollowingList(v),
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::Players(q) => match self.client.players(&q) {
                Ok(players) => Response::PlayerResults { query: q, players },
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::Player(nick) => match self.client.player(&nick) {
                Ok(p) => Response::PlayerProfile(Box::new(self.with_local_titles(p))),
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::Feed => match self.client.feed() {
                Ok(v) => Response::FeedItems(self.with_local_feed_titles(v)),
                Err(error) => Response::Failed { op: Op::Players, error },
            },
            Request::PushStats(s) => match self.client.put_stats(&s) {
                Ok(()) => Response::StatsPushed,
                Err(error) => Response::Failed { op: Op::Players, error },
            },
        }
    }

    /// Send every pending score. Answers with the one for `prefer` (the run just played) when
    /// it was sent, else the last one sent; `ScorePending` when the server is unreachable.
    fn send_pending(&mut self, prefer: Option<&Path>) -> Response {
        let all = scores::take_all(&self.db_path);
        let mut answer: Option<Response> = None;
        let mut failure: Option<Response> = None;
        for (path, pending) in all {
            let id = match fingerprint::song_fingerprint(&self.db_path, &path) {
                Ok(id) => id,
                Err(_) => {
                    // The file is gone: the score cannot be placed on a board.
                    scores::clear(&self.db_path, &path);
                    continue;
                }
            };
            match self.client.submit_score(&pending.submit(id)) {
                Ok(ack) => {
                    scores::clear(&self.db_path, &path);
                    if answer.is_none() || prefer == Some(path.as_path()) {
                        answer = Some(Response::ScoreSent { path, ack });
                    }
                }
                Err(ClientError::Unreachable) => {
                    failure = Some(Response::ScorePending { path });
                    break;
                }
                Err(ClientError::Api(e)) if e.code == community_proto::api::ApiErrorCode::InvalidScore => {
                    // Never acceptable: drop it so it is not retried forever.
                    scores::clear(&self.db_path, &path);
                    failure = Some(Response::Failed { op: Op::Submit, error: ClientError::Api(e) });
                }
                Err(error) => failure = Some(Response::Failed { op: Op::Submit, error }),
            }
        }
        match (answer, failure) {
            (Some(a), None) => a,
            (_, Some(f)) => f,
            (None, None) => Response::NothingPending,
        }
    }

    /// Title of a local song with this fingerprint (one that was ranked or shown before).
    fn local_title(c: &rusqlite::Connection, song_id: &str) -> Option<String> {
        let path = fingerprint::path_for(c, song_id)?;
        c.query_row("SELECT name FROM songs WHERE file_path = ?1", [&path], |r| r.get::<_, String>(0)).ok()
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

    fn save_key(&self, id: &Identity) {
        if let Some(b) = &self.base
            && let Err(e) = keystore::save_at(&keystore::key_path_in(b), id)
        {
            log::warn!("could not save the key: {e}");
        }
    }

    fn forget_key(&self) {
        if let Some(b) = &self.base {
            let _ = keystore::forget_at(&keystore::key_path_in(b));
        }
    }

    fn db(&self) -> Option<rusqlite::Connection> {
        rusqlite::Connection::open(&self.db_path).ok()
    }

    fn load_account(&mut self, recovery_code: Option<String>) -> Response {
        if self.client.identity().is_none() {
            return Response::NoAccount;
        }
        match self.client.account_for_key() {
            Ok(account) => Response::Account { account, recovery_code },
            Err(ClientError::Api(e)) if e.code == community_proto::api::ApiErrorCode::NotFound => {
                Response::NoAccount
            }
            Err(error) => Response::Failed { op: Op::Account, error },
        }
    }

    fn create_account(&mut self, nick: &str) -> Response {
        let fresh = self.client.identity().is_none();
        let previous = self.client.identity().map(keystore::duplicate);
        if fresh {
            self.client.set_identity(Some(Identity::generate()));
        }
        match self.client.create_account(nick) {
            Ok(account) => {
                let id = self.client.identity().expect("identity set above");
                self.save_key(id);
                let code = id.recovery_code();
                Response::Account { account, recovery_code: Some(code) }
            }
            Err(error) => {
                if fresh {
                    self.client.set_identity(previous);
                }
                Response::Failed { op: Op::Account, error }
            }
        }
    }

    fn download(&mut self, kind: ItemKind, id: &str, version: u32) -> Result<(), ClientError> {
        let bad = |m: String| ClientError::BadResponse(m);
        let base = self.base.clone().ok_or_else(|| bad("no config directory".into()))?;
        let songs = download::songs_dir_in(&base);
        let bytes = self.client.download(kind, id)?;
        match kind {
            ItemKind::Song => {
                if community_proto::ids::song_id(&bytes) != id {
                    return Err(bad("the server sent a different file than asked for".into()));
                }
                let path = download::install_song_in(&songs, &bytes).map_err(|e| bad(e.to_string()))?;
                self.mark(kind, id, version, &path);
            }
            ItemKind::Course => {
                let text = String::from_utf8(bytes).map_err(|e| bad(e.to_string()))?;
                let (nick, _) = id.split_once('/').ok_or_else(|| bad("bad course id".into()))?;
                for song in download::course_song_ids(&text).map_err(bad)? {
                    if local::song_path_in(&songs, &song).is_some() {
                        continue;
                    }
                    let midi = self.client.download(ItemKind::Song, &song)?;
                    if community_proto::ids::song_id(&midi) != song {
                        return Err(bad("the server sent a different file than asked for".into()));
                    }
                    let path = download::install_song_in(&songs, &midi).map_err(|e| bad(e.to_string()))?;
                    self.mark(ItemKind::Song, &song, 1, &path);
                }
                let path = download::install_course_in(&download::courses_dir_in(&base), nick, &text).map_err(bad)?;
                self.mark(kind, id, version, &path);
            }
        }
        Ok(())
    }

    fn mark(&self, kind: ItemKind, id: &str, version: u32, path: &std::path::Path) {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if let Some(c) = self.db()
            && let Err(e) = local::mark_downloaded(&c, kind, id, version, name)
        {
            log::warn!("could not record the download: {e}");
        }
    }
}

/// Song folders to scan: the player's own plus the community songs folder (never saved to the
/// player's folder list).
pub fn scan_directories(configured: Vec<PathBuf>) -> Vec<PathBuf> {
    let mut dirs = configured;
    if let Some(d) = download::community_songs_dir()
        && !dirs.contains(&d)
    {
        dirs.push(d);
    }
    dirs
}

#[cfg(test)]
mod testutil;
#[cfg(test)]
mod tests;
