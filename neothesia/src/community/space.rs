//! The synced personal space, game side: what the app and the pages see ([`Space`]), when a
//! sync and the background downloads run, and the worker's part of each request.
//!
//! The engine is [`super::sync`]; it writes to the song library from the worker thread.

use super::client::{Client, ClientError};
use super::sync::{self, Prefs, SyncError, SyncReport, SyncTransport};
use super::sync_schedule::{Inputs, Scheduler, Trigger};
use super::{
    AppEvent, CommunityState, Op, Request, Response, Worker, download, keystore, local, zip,
};
use community_proto::api::{ApiErrorCode, ItemKind};
use community_proto::auth::Identity;
use community_proto::space::{SpaceInfo, SpaceSongMeta};
use community_proto::sync::{SyncRequest, SyncResponse};
use neothesia_core::config::Config;
use platform::time::Instant;
use rusqlite::{Connection, params};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

/// The detail of the error when this computer's new key cannot be written.
pub const KEY_NOT_SAVED: &str = "could not save the key";
/// Last known songs and places, for showing them offline.
const INFO_FILE: &str = "community_space.json";
/// Present while the songs of a newly linked computer are still being downloaded.
const FETCH_FILE: &str = "community_fetch_songs";

/// Catalogue songs still to be added to the space.
const PICKS_SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS space_picks (
    sha TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    subtitle TEXT NOT NULL
);";

/// A waiting catalogue song: sha, title, subtitle.
type Pick = (String, String, String);

/// One background download.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fetch {
    /// A song of the space.
    Song(String),
    /// A community course done on another computer.
    Course { id: String, version: u32 },
}

/// What a sync brought back.
#[derive(Debug)]
pub struct SyncDone {
    pub report: SyncReport,
    /// The preferences given to the sync.
    pub sent_prefs: Prefs,
    pub fetch: Vec<Fetch>,
}

/// What the app and the pages know about the personal space.
#[derive(Debug, Default)]
pub struct Space {
    /// Last known songs and places (kept between runs).
    pub info: Option<SpaceInfo>,
    /// The songs of `info` that are on this computer.
    pub local: HashMap<String, PathBuf>,
    /// Unix time of the last sync that succeeded in this run.
    pub last_synced: Option<i64>,
    /// Why the last sync failed; cleared by a success. Status only, never a toast.
    pub last_error: Option<ClientError>,
    pub(super) schedule: Scheduler,
    /// A sync was asked of the worker and the app has not yet taken in what it changed.
    pub(super) writing: bool,
    sync_on: bool,
    queue: VecDeque<Fetch>,
    fetching: bool,
    /// The running download is a course.
    fetching_course: bool,
    fetched: bool,
    sync_after_scan: bool,
    /// A song page was opened from My space: the Community page reopens on that tab.
    pub reopen: bool,
}

impl Space {
    /// A downloaded file that is a song of the player's own, not a catalogue one.
    pub fn is_private_song(&self, path: &Path) -> bool {
        let Some(sha) = path.file_stem().and_then(|s| s.to_str()) else {
            return false;
        };
        self.info
            .iter()
            .flat_map(|i| &i.songs)
            .any(|s| s.id == sha && !s.from_catalogue)
    }

    pub(super) fn load(base: Option<&Path>) -> Space {
        let info = base
            .and_then(|b| platform::fs::read(b.join(INFO_FILE)).ok())
            .and_then(|bytes| serde_json::from_slice(&bytes).ok());
        let mut space = Space {
            info,
            ..Default::default()
        };
        space.schedule.trigger(Trigger::Launch);
        space
    }

    pub fn syncing(&self) -> bool {
        self.schedule.running()
    }

    /// Background downloads still to do, the running one included.
    pub fn downloads_left(&self) -> usize {
        self.queue.len() + usize::from(self.fetching)
    }

    /// Courses of [`downloads_left`](Self::downloads_left).
    pub fn courses_left(&self) -> usize {
        let queued = self
            .queue
            .iter()
            .filter(|f| matches!(f, Fetch::Course { .. }))
            .count();
        queued + usize::from(self.fetching && self.fetching_course)
    }

    #[cfg(test)]
    pub(super) fn queue_for_test(&mut self, items: impl IntoIterator<Item = Fetch>) {
        self.queue.extend(items);
    }

    pub(super) fn sync_started(&mut self) {
        self.writing = true;
    }

    fn clear(&mut self) {
        self.info = None;
        self.local.clear();
        self.last_synced = None;
        self.last_error = None;
        self.queue.clear();
        self.sync_after_scan = false;
    }
}

/// The name this computer gets in the list of devices (never the host name).
pub fn default_device_name() -> &'static str {
    if cfg!(target_family = "wasm") {
        "Web browser"
    } else if cfg!(target_os = "macos") {
        "Mac"
    } else if cfg!(target_os = "windows") {
        "Windows computer"
    } else {
        "Linux computer"
    }
}

/// A new id for one purchase of places: keep it for a retry, so it is charged once.
pub fn new_request_id() -> String {
    // A fresh key is 32 random bytes; its public half is as random and not secret.
    Identity::generate().public_hex()[..32].to_string()
}

/// Apply the preferences a sync answered with, unless the player changed one since it was
/// sent. Returns whether the config changed (the caller saves).
pub fn apply_synced_prefs(config: &mut Config, sent: &Prefs, wanted: &Prefs) -> bool {
    if Prefs::from_config(config) != *sent {
        return false;
    }
    wanted.apply_to(config);
    true
}

pub(super) fn is_device_removed(error: &ClientError) -> bool {
    matches!(error, ClientError::Api(e) if e.code == ApiErrorCode::DeviceRemoved)
}

/// The answer says this computer was removed from the account.
pub(super) fn is_removed(response: &Response) -> bool {
    match response {
        Response::Failed { error, .. } | Response::BoardFailed { error, .. } => {
            is_device_removed(error)
        }
        Response::Synced(Err(error)) => is_device_removed(error),
        Response::Fetched {
            error: Some(error), ..
        } => is_device_removed(error),
        _ => false,
    }
}

/// Worth trying again later; anything else will fail the same way.
fn is_passing(error: &ClientError) -> bool {
    match error {
        ClientError::Unreachable | ClientError::BadResponse(_) => true,
        ClientError::Api(e) => e.code == ApiErrorCode::RateLimited,
    }
}

impl CommunityState {
    /// Call every frame: starts the sync that is due and the next background download.
    /// `sync_on` is the player's choice; nothing is sent without it.
    pub fn tick(
        &mut self,
        now: Instant,
        sync_on: bool,
        in_play: bool,
        shell_page: bool,
        prefs: impl FnOnce() -> Prefs,
    ) {
        self.pump();
        self.space.sync_on = sync_on;
        let due = self.space.schedule.poll(Inputs {
            now,
            signed_in: self.has_server && self.has_key,
            sync_on,
            in_play,
            shell_page,
        });
        if due {
            self.submit(Request::Sync { prefs: prefs() });
        }
        if !in_play
            && !self.space.fetching
            && let Some(item) = self.space.queue.pop_front()
        {
            self.space.fetching = true;
            self.space.fetching_course = matches!(item, Fetch::Course { .. });
            self.submit(Request::Fetch(item));
        }
    }

    /// "Sync now".
    pub fn sync_now(&mut self) {
        if self.temporary_library {
            crate::context::notify(crate::context::TEMPORARY_NOT_SYNCED);
        }
        self.space.schedule.trigger(Trigger::Manual);
    }

    /// A song or a lesson rung was just finished.
    pub fn song_finished(&mut self) {
        self.space.schedule.trigger(Trigger::Finished);
    }

    /// The library was scanned again: records waiting for a downloaded song can now apply.
    pub fn library_scanned(&mut self) {
        if std::mem::take(&mut self.space.sync_after_scan) {
            self.space.schedule.trigger(Trigger::Finished);
        }
    }

    /// The worker may have changed the library database, and the app has not yet taken it in:
    /// anything cached from it must be read again before it is written back.
    pub fn sync_may_be_writing(&self) -> bool {
        self.space.writing
    }

    /// The app has noted that the data a sync wrote must be read again.
    pub fn space_taken_in(&mut self) {
        if !self.space.schedule.running() {
            self.space.writing = false;
        }
    }

    /// The part of [`pump`](Self::pump) that concerns the space.
    pub(super) fn take_space_answer(&mut self, response: &Response) {
        match response {
            Response::Synced(result) => {
                self.space.schedule.finished();
                match result {
                    Ok(done) => {
                        self.space.last_synced = Some(chrono::Utc::now().timestamp());
                        self.space.last_error = None;
                        for item in &done.fetch {
                            if !self.space.queue.contains(item) {
                                self.space.queue.push_back(item.clone());
                            }
                        }
                        self.app_events.push(AppEvent::Synced {
                            changed: done.report.applied.changed,
                            prefs: done
                                .report
                                .prefs
                                .clone()
                                .map(|wanted| Box::new((done.sent_prefs.clone(), wanted))),
                        });
                    }
                    Err(error) => {
                        self.space.last_error = Some(error.clone());
                        self.app_events.push(AppEvent::SyncFailed);
                    }
                }
            }
            Response::SpaceReset => {
                self.space.schedule.finished();
                self.space.clear();
                self.app_events.push(AppEvent::SignedOut);
            }
            Response::DeviceRemoved => {
                self.account = None;
                self.has_key = false;
                self.space.clear();
                self.app_events.push(AppEvent::Removed);
            }
            Response::Forgotten | Response::AccountRemoved => {
                self.account = None;
                self.has_key = false;
                self.space.clear();
                self.app_events.push(AppEvent::SignedOut);
            }
            Response::SpaceDeleted => {
                self.space.clear();
                self.app_events.push(AppEvent::SignedOut);
            }
            Response::Account { created: true, .. } => {
                self.space.schedule.trigger(Trigger::Launch);
                self.app_events.push(AppEvent::SignedIn);
            }
            Response::Linked { account, .. } | Response::Recovered(account) => {
                self.account = Some(account.clone());
                self.has_key = true;
                self.space.schedule.trigger(Trigger::Launch);
                self.app_events.push(AppEvent::SignedIn);
            }
            Response::Space { info, local } => {
                self.space.info = Some((**info).clone());
                self.space.local = local.clone();
            }
            Response::SpaceDownloaded { sha, path } => {
                self.space.local.insert(sha.clone(), path.clone());
                self.space.sync_after_scan = true;
                self.app_events.push(AppEvent::SongsFetched);
            }
            Response::Downloaded {
                kind: ItemKind::Song,
                id,
                ..
            } if self.space.sync_on && self.has_key => {
                self.submit(Request::SpacePick(id.clone()));
            }
            Response::Fetched { error, .. } => {
                self.space.fetching = false;
                match error {
                    None => self.space.fetched = true,
                    // The rest is asked for again by the next sync.
                    Some(e) if is_passing(e) => self.space.queue.clear(),
                    Some(e) => log::warn!("a background download failed: {e:?}"),
                }
                if self.space.queue.is_empty() && std::mem::take(&mut self.space.fetched) {
                    self.space.sync_after_scan = true;
                    self.app_events.push(AppEvent::SongsFetched);
                }
            }
            _ => {}
        }
    }
}

struct Transport<'a>(&'a Client);

impl SyncTransport for Transport<'_> {
    type Error = ClientError;

    async fn exchange(&mut self, req: &SyncRequest) -> Result<SyncResponse, ClientError> {
        self.0.sync(req).await
    }
}

fn local_error(e: impl std::fmt::Display) -> ClientError {
    ClientError::BadResponse(e.to_string())
}

/// 64 lower-case hex characters.
fn is_fingerprint(sha: &str) -> bool {
    sha.len() == 64
        && sha
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn failed(op: Op, error: ClientError) -> Response {
    Response::Failed { op, error }
}

impl Worker {
    fn file_in_base(&self, name: &str) -> Option<PathBuf> {
        self.base.as_ref().map(|b| b.join(name))
    }

    fn remove_from_base(&self, name: &str) {
        if let Some(p) = self.file_in_base(name) {
            let _ = platform::fs::remove_file(p);
        }
    }

    /// Forget what belongs to the account: the server's records as last heard and the
    /// bookkeeping of the space. Local data stays.
    fn forget_space(&self) {
        if let Ok(c) = sync::open(&self.db_path) {
            // Fails only where the tables were never made: nothing to forget then.
            let _ = sync::reset(&c);
            let _ = c.execute_batch("DELETE FROM space_picks");
        }
        self.remove_from_base(INFO_FILE);
        self.remove_from_base(FETCH_FILE);
    }

    /// Remove the key from this computer.
    pub(super) fn sign_out(&mut self) {
        self.forget_key();
        self.set_identity(None);
        self.forget_space();
    }

    pub(super) fn sign_out_removed(&mut self) {
        log::info!("this computer was removed from its account");
        self.sign_out();
    }

    async fn account_id(&mut self) -> Result<String, ClientError> {
        if let Some(a) = &self.account {
            return Ok(a.clone());
        }
        match self.load_account().await {
            Response::Account { account, .. } => Ok(account.public_key),
            Response::Failed { error, .. } => Err(error),
            _ => Err(ClientError::BadResponse(
                "no account on this computer".into(),
            )),
        }
    }

    /// Every sync, asked for or automatic, goes through here.
    pub(super) async fn sync(&mut self, prefs: Prefs) -> Response {
        // A temporary library is empty of what the player did: it is not their data.
        if crate::context::is_temporary_library(&self.db_path) {
            return Response::Synced(Err(local_error(crate::context::TEMPORARY_NOT_SYNCED)));
        }
        let report = self.sync_records(&prefs).await;
        match report {
            Ok(report) => {
                self.flush_picks().await;
                let mut fetch = self.missing_courses(&report.applied.missing_courses);
                fetch.extend(self.missing_songs().await.into_iter().map(Fetch::Song));
                Response::Synced(Ok(Box::new(SyncDone {
                    report,
                    sent_prefs: prefs,
                    fetch,
                })))
            }
            Err(ClientError::Api(e)) if e.code == ApiErrorCode::SpaceReset => {
                self.forget_space();
                Response::SpaceReset
            }
            Err(error) => Response::Synced(Err(error)),
        }
    }

    /// The sync itself, on a connection of its own.
    async fn sync_records(&mut self, prefs: &Prefs) -> Result<SyncReport, ClientError> {
        let account = self.account_id().await?;
        let conn = sync::open(&self.db_path).map_err(local_error)?;
        sync::sync(&conn, &account, &mut Transport(&self.client), Some(prefs))
            .await
            .map_err(|e| match e {
                SyncError::Transport(e) => e,
                SyncError::Database(e) => local_error(e),
            })
    }

    fn missing_courses(&self, ids: &[String]) -> Vec<Fetch> {
        if ids.is_empty() {
            return Vec::new();
        }
        let records = sync::open(&self.db_path)
            .and_then(|c| sync::server_records(&c))
            .unwrap_or_default();
        records
            .iter()
            .filter(|r| r.collection == "course" && ids.contains(&r.id))
            .filter_map(|r| {
                let body: serde_json::Value = serde_json::from_str(&r.body).ok()?;
                Some(Fetch::Course {
                    id: r.id.clone(),
                    version: u32::try_from(body["version"].as_u64()?).ok()?,
                })
            })
            .collect()
    }

    /// The songs of this computer, by fingerprint.
    fn local_songs(&self) -> HashMap<String, PathBuf> {
        sync::open(&self.db_path)
            .and_then(|c| sync::local_songs(&c))
            .unwrap_or_default()
    }

    /// The file of a song: one the library knows, or a download not scanned yet.
    fn song_file(&self, known: &HashMap<String, PathBuf>, sha: &str) -> Option<PathBuf> {
        known.get(sha).cloned().or_else(|| {
            let dir = download::songs_dir_in(self.base.as_ref()?);
            local::song_path_in(&dir, sha)
        })
    }

    /// Songs still to download on a newly linked computer. The marker goes once all are here.
    async fn missing_songs(&self) -> Vec<String> {
        if !self
            .file_in_base(FETCH_FILE)
            .is_some_and(platform::fs::is_file)
        {
            return Vec::new();
        }
        let Ok(info) = self.client.space().await else {
            return Vec::new();
        };
        let known = self.local_songs();
        let missing: Vec<String> = info
            .songs
            .iter()
            .filter(|s| self.song_file(&known, &s.id).is_none())
            .map(|s| s.id.clone())
            .collect();
        if missing.is_empty() {
            self.remove_from_base(FETCH_FILE);
        }
        missing
    }

    fn want_all_songs(&self) {
        if let Some(p) = self.file_in_base(FETCH_FILE)
            && let Err(e) = platform::fs::write(&p, b"")
        {
            log::warn!("could not note the songs to download: {e}");
        }
    }

    /// Name the downloaded files that have no title yet (the library would show their
    /// fingerprint). `songs` are `(sha, title, subtitle)`.
    pub(super) fn name_songs<'a>(&self, songs: impl Iterator<Item = (&'a str, &'a str, &'a str)>) {
        let Some(dir) = self.base.as_ref().map(|b| download::songs_dir_in(b)) else {
            return;
        };
        for (sha, title, subtitle) in songs {
            if local::song_path_in(&dir, sha).is_some()
                && !platform::fs::exists(dir.join(format!("{sha}.title")))
                && !title.trim().is_empty()
            {
                match download::save_song_title(&dir, sha, title, subtitle) {
                    Ok(()) => self.named.set(true),
                    Err(e) => log::warn!("could not name a downloaded song: {e}"),
                }
            }
        }
    }

    /// Keep `info` for later and say which of its songs are here.
    fn space_response(&self, info: SpaceInfo) -> Response {
        self.name_songs(
            info.songs
                .iter()
                .map(|s| (s.id.as_str(), s.title.as_str(), s.subtitle.as_str())),
        );
        if let Some(path) = self.file_in_base(INFO_FILE)
            && let Ok(bytes) = serde_json::to_vec(&info)
            && let Err(e) = crate::create::store::write_atomic(&path, &bytes)
        {
            log::warn!("could not keep the space list: {e}");
        }
        let known = self.local_songs();
        let local = info
            .songs
            .iter()
            .filter_map(|s| Some((s.id.clone(), self.song_file(&known, &s.id)?)))
            .collect();
        Response::Space {
            info: Box::new(info),
            local,
        }
    }

    fn space_result(&self, op: Op, result: Result<SpaceInfo, ClientError>) -> Response {
        match result {
            Ok(info) => self.space_response(info),
            Err(error) => failed(op, error),
        }
    }

    pub(super) async fn space_info(&mut self) -> Response {
        let r = self.client.space().await;
        self.space_result(Op::SpaceInfo, r)
    }

    pub(super) async fn space_add(
        &mut self,
        path: &Path,
        title: String,
        subtitle: String,
    ) -> Response {
        let r = match platform::fs::read(path) {
            Ok(bytes) => {
                self.client
                    .space_upload(&bytes, &SpaceSongMeta { title, subtitle })
                    .await
            }
            Err(e) => Err(local_error(e)),
        };
        self.space_result(Op::SpaceAdd, r)
    }

    pub(super) async fn space_remove(&mut self, sha: &str) -> Response {
        let r = self.client.space_remove(sha).await;
        self.space_result(Op::SpaceRemove, r)
    }

    pub(super) async fn buy_places(&mut self, request_id: &str) -> Response {
        let r = self.client.buy_places(request_id).await;
        self.space_result(Op::BuyPlaces, r)
    }

    /// Download a song of the space into the community songs folder.
    async fn install_space_song(&mut self, sha: &str) -> Result<PathBuf, ClientError> {
        let dir = self
            .base
            .as_ref()
            .map(|b| download::songs_dir_in(b))
            .ok_or_else(|| local_error("no config directory"))?;
        if let Some(path) = self.song_file(&self.local_songs(), sha) {
            return Ok(path);
        }
        let bytes = self.client.space_file(sha).await?;
        if community_proto::ids::song_id(&bytes) != sha {
            return Err(local_error(
                "the server sent a different file than asked for",
            ));
        }
        // The title is in the space list; without it the library shows the file name.
        let cached = || -> Option<SpaceInfo> {
            serde_json::from_slice(&platform::fs::read(self.file_in_base(INFO_FILE)?).ok()?).ok()
        };
        let song = |info: SpaceInfo| info.songs.into_iter().find(|s| s.id == sha);
        let found = match cached().and_then(song) {
            Some(s) => Some(s),
            None => match self.client.space().await {
                Ok(info) => {
                    self.space_response(info.clone());
                    song(info)
                }
                Err(e) if is_passing(&e) || is_device_removed(&e) => return Err(e),
                Err(_) => None,
            },
        };
        if let Some(s) = found {
            download::save_song_title(&dir, sha, &s.title, &s.subtitle).map_err(local_error)?;
        }
        download::install_song_in(&dir, &bytes).map_err(local_error)
    }

    pub(super) async fn space_download(&mut self, sha: String) -> Response {
        match self.install_space_song(&sha).await {
            Ok(path) => Response::SpaceDownloaded { sha, path },
            Err(error) => failed(Op::SpaceDownload, error),
        }
    }

    pub(super) async fn fetch(&mut self, item: Fetch) -> Response {
        let result = match &item {
            Fetch::Song(sha) => self.install_space_song(sha).await.map(|_| ()),
            Fetch::Course { id, version } => self.download(ItemKind::Course, id, *version).await,
        };
        Response::Fetched {
            item,
            error: result.err(),
        }
    }

    fn picks(&self) -> rusqlite::Result<(Connection, Vec<Pick>)> {
        let c = sync::open(&self.db_path)?;
        c.execute_batch(PICKS_SCHEMA)?;
        let rows = c
            .prepare("SELECT sha, title, subtitle FROM space_picks ORDER BY rowid")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok((c, rows))
    }

    /// Add the waiting catalogue songs to the space. A passing failure is tried again at the
    /// next sync; nothing is ever shown.
    async fn flush_picks(&mut self) {
        let Ok((c, picks)) = self.picks() else {
            return;
        };
        // Opened again after each answer: nothing of the database is held while waiting.
        drop(c);
        for (sha, title, subtitle) in picks {
            match self
                .client
                .space_pick(&sha, &SpaceSongMeta { title, subtitle })
                .await
            {
                Err(e) if is_passing(&e) || is_device_removed(&e) => break,
                Ok(_) => {}
                Err(e) => log::warn!("a song could not be added to the space: {e:?}"),
            }
            if let Ok(c) = sync::open(&self.db_path) {
                let _ = c.execute("DELETE FROM space_picks WHERE sha = ?1", [&sha]);
            }
        }
    }

    pub(super) async fn space_pick(&mut self, sha: &str) -> Response {
        if let Some((title, subtitle)) = self.titles.get(sha)
            && let Ok((c, _)) = self.picks()
            && let Err(e) = c.execute(
                "INSERT OR REPLACE INTO space_picks(sha, title, subtitle) VALUES (?1, ?2, ?3)",
                params![sha, title, subtitle],
            )
        {
            log::warn!("could not note a song for the space: {e}");
        }
        self.flush_picks().await;
        Response::SpacePicked
    }

    pub(super) async fn devices(&mut self) -> Response {
        match self.client.devices().await {
            Ok(list) => Response::Devices(list),
            Err(error) => failed(Op::Devices, error),
        }
    }

    pub(super) async fn devices_after(&mut self, done: Result<(), ClientError>) -> Response {
        match done {
            Ok(()) => self.devices().await,
            Err(error) => failed(Op::Devices, error),
        }
    }

    /// Whether another account can be joined: no key yet, or one without an account.
    async fn free_to_join(&mut self) -> Result<(), ClientError> {
        if self.client.identity().is_none() {
            return Ok(());
        }
        match self.client.account_for_key().await {
            Ok(_) => Err(local_error("forget the account of this computer first")),
            Err(ClientError::Api(e)) if e.code == ApiErrorCode::NotFound => Ok(()),
            Err(e) => Err(e),
        }
    }

    /// Join an account as a new computer. The new key is saved only if the server took it;
    /// if it cannot be saved, it still serves until the app closes and the answer says so.
    pub(super) async fn link_claim(&mut self, code: &str, name: &str) -> Response {
        if let Err(error) = self.free_to_join().await {
            return failed(Op::Link, error);
        }
        let previous = self.client.identity().map(keystore::duplicate);
        self.set_identity(Some(Identity::generate()));
        match self.client.link_claim(code, name).await {
            Ok(account) => {
                let key_saved = self.client.identity().is_some_and(|id| self.save_key(id));
                self.forget_space();
                self.want_all_songs();
                self.account = Some(account.public_key.clone());
                Response::Linked { account, key_saved }
            }
            Err(error) => {
                self.set_identity(previous);
                failed(Op::Link, error)
            }
        }
    }

    /// Join the account of a recovery code as a new computer. The code's key only signs that
    /// request: this computer gets a key of its own, and nothing is asked when it could not be
    /// saved.
    pub(super) async fn restore_space(&mut self, code: &str) -> Response {
        if let Err(error) = self.free_to_join().await {
            return failed(Op::Link, error);
        }
        let recovery = match Identity::from_recovery_code(code) {
            Ok(id) => id,
            Err(message) => return failed(Op::Link, local_error(message)),
        };
        if !self.can_save_key() {
            return failed(Op::Link, local_error(KEY_NOT_SAVED));
        }
        let previous = self.client.identity().map(keystore::duplicate);
        let device = Identity::generate();
        self.set_identity(Some(recovery));
        match self
            .client
            .link_recover(&device.public_hex(), default_device_name())
            .await
        {
            Ok(account) => {
                let saved = self.save_key(&device);
                self.set_identity(Some(device));
                if !saved {
                    self.set_identity(previous);
                    return failed(Op::Link, local_error(KEY_NOT_SAVED));
                }
                self.forget_space();
                self.want_all_songs();
                self.account = Some(account.public_key.clone());
                Response::Recovered(account)
            }
            Err(error) => {
                self.set_identity(previous);
                failed(Op::Link, error)
            }
        }
    }

    /// Make another recovery code: the server gets its public half, the page shows it once.
    pub(super) async fn new_recovery_code(&mut self) -> Response {
        let recovery = Identity::generate();
        match self.client.set_recovery_key(&recovery.public_hex()).await {
            Ok(()) => Response::RecoveryCode(recovery.recovery_code()),
            Err(error) => failed(Op::Account, error),
        }
    }

    pub(super) async fn delete_space(&mut self) -> Response {
        match self.client.delete_space().await {
            Ok(()) => {
                self.forget_space();
                Response::SpaceDeleted
            }
            Err(error) => failed(Op::DeleteSpace, error),
        }
    }

    /// A zip with `space.json` (the records as the server has them and as this computer has
    /// them) and `songs/`: the songs of the space, or the downloaded ones when the server
    /// cannot be asked.
    async fn export(&mut self, to: &Path) -> Result<usize, ClientError> {
        let conn = sync::open(&self.db_path).map_err(local_error)?;
        sync::migrate(&conn).map_err(local_error)?;
        let records = serde_json::json!({
            "server": sync::server_records(&conn).map_err(local_error)?,
            "local": sync::local_records(&conn).map_err(local_error)?,
        });
        let mut entries = vec![(
            "space.json".to_string(),
            serde_json::to_vec_pretty(&records).map_err(local_error)?,
        )];
        let known = self.local_songs();
        // Nothing of the database is held while the server is asked.
        drop(conn);
        let mut shas: Vec<String> = match self.client.space().await {
            Ok(info) => info.songs.into_iter().map(|s| s.id).collect(),
            Err(_) => {
                let cached = self
                    .file_in_base(INFO_FILE)
                    .and_then(|p| platform::fs::read(p).ok())
                    .and_then(|b| serde_json::from_slice::<SpaceInfo>(&b).ok());
                cached.map_or_else(Vec::new, |i| i.songs.into_iter().map(|s| s.id).collect())
            }
        };
        shas.sort();
        shas.dedup();
        let mut missing = 0;
        let mut seen = HashSet::new();
        for sha in shas {
            // It names a file in the zip: only a fingerprint may.
            if !is_fingerprint(&sha) {
                log::warn!("the space lists a song with a malformed id, not exported");
                missing += 1;
                continue;
            }
            let bytes = match self.song_file(&known, &sha) {
                Some(path) => platform::fs::read(path).ok(),
                None => self.client.space_file(&sha).await.ok(),
            };
            match bytes {
                Some(bytes) if seen.insert(sha.clone()) => {
                    entries.push((format!("songs/{sha}.mid"), bytes));
                }
                Some(_) => {}
                None => missing += 1,
            }
        }
        crate::create::store::write_atomic_with(to, |w| zip::write(w, &entries))
            .map_err(local_error)?;
        Ok(missing)
    }

    pub(super) async fn export_space(&mut self, path: PathBuf) -> Response {
        match self.export(&path).await {
            Ok(missing) => Response::Exported { path, missing },
            Err(error) => failed(Op::Export, error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::space::SpaceSong;

    /// A server that answers the space list with `sha`, and any song with some bytes.
    fn odd_server(sha: &str) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let list = serde_json::to_string(&SpaceInfo {
            songs: vec![SpaceSong {
                id: sha.into(),
                title: "t".into(),
                subtitle: String::new(),
                size: 1,
                added_at: 0,
                from_catalogue: false,
                shared_by: None,
            }],
            places_used: 1,
            places_total: 20,
            pack_places: 10,
            pack_cost_secs: 600,
            balance_secs: 0,
        })
        .unwrap();
        std::thread::spawn(move || {
            for mut s in listener.incoming().flatten() {
                let mut request = [0; 4096];
                let n = s.read(&mut request).unwrap_or(0);
                let file = String::from_utf8_lossy(&request[..n]).contains("/file ");
                let body = if file { "song" } else { &list };
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
            }
        });
        url
    }

    #[test]
    fn an_export_takes_no_path_from_the_server() {
        let dir = tempfile::tempdir().unwrap();
        let out = dir.path().join("export.zip");
        let db = dir.path().join("library.db");
        // The export reads the library and progress tables.
        crate::song_library::database::SqliteSongRepository::new(db.clone()).unwrap();
        let c = Connection::open(&db).unwrap();
        crate::progress::engine::Engine::open(c, 1_700_000_000, 0).unwrap();
        let mut worker = Worker {
            client: Client::new(odd_server("../../outside"), Some(Identity::generate())),
            db_path: db,
            base: Some(dir.path().to_path_buf()),
            account: None,
            titles: HashMap::new(),
            named: Default::default(),
        };
        assert_eq!(
            pollster::block_on(worker.export(&out)).unwrap(),
            1,
            "counted as missing"
        );
        let zip = std::fs::read(out).unwrap();
        assert!(!zip.windows(7).any(|w| w == b"outside"));
    }

    #[test]
    fn only_a_song_of_the_players_own_is_private() {
        let song = |id: &str, from_catalogue| SpaceSong {
            id: id.into(),
            title: "t".into(),
            subtitle: String::new(),
            size: 1,
            added_at: 0,
            from_catalogue,
            shared_by: None,
        };
        let space = Space {
            info: Some(SpaceInfo {
                songs: vec![song("mine", false), song("theirs", true)],
                places_used: 1,
                places_total: 20,
                pack_places: 10,
                pack_cost_secs: 600,
                balance_secs: 0,
            }),
            ..Default::default()
        };
        assert!(space.is_private_song(Path::new("/s/mine.mid")));
        assert!(!space.is_private_song(Path::new("/s/theirs.mid")));
        assert!(!space.is_private_song(Path::new("/s/other.mid")));
        assert!(!Space::default().is_private_song(Path::new("/s/mine.mid")));
    }
}
