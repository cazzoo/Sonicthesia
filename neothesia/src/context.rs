//! The app context shared by all scenes: devices, audio, library, progress.

use crate::{
    midi_input::MidiInputManager,
    output_manager::OutputManager,
    profiles::{Players, ProfileRequest},
    song_library::SongLibraryDatabase,
    ui::toast::ToastManager,
};

use neothesia_core::config::{Config, SettingsProblem};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Messages about saved data, waiting to be shown as toasts.
static NOTICES: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// Queue a message for the player; the same one waits only once.
pub(crate) fn notify(message: &str) {
    let mut queue = NOTICES.lock().unwrap_or_else(|e| e.into_inner());
    if !queue.iter().any(|m| m == message) {
        queue.push(message.to_string());
    }
}

pub(crate) fn take_notices() -> Vec<String> {
    std::mem::take(&mut *NOTICES.lock().unwrap_or_else(|e| e.into_inner()))
}

#[cfg(test)]
pub(crate) fn has_notice(message: &str) -> bool {
    let queue = NOTICES.lock().unwrap_or_else(|e| e.into_inner());
    queue.iter().any(|m| m == message)
}

const TEMPORARY_LIBRARY: &str =
    "The song library cannot be opened. Progress will not be kept this time.";
/// How the name of the folder of a temporary library starts.
const TEMPORARY_PREFIX: &str = "sonicthesia-temporary-";
/// Why a session on a temporary library does not sync.
pub(crate) const TEMPORARY_NOT_SYNCED: &str =
    "Nothing is synced while the song library cannot be opened.";
const SETTINGS_NOT_SAVED: &str =
    "Your settings could not be read. Changes will not be saved this time.";

pub(crate) fn damaged_library_notice(kept: &str) -> String {
    format!("Damaged library, new one started. Old kept as {kept}")
}

fn settings_notice(problem: &SettingsProblem) -> String {
    match problem {
        SettingsProblem::KeptAs(name) => {
            format!("Your settings could not be read. The old file is kept as {name}")
        }
        SettingsProblem::NotSaved => SETTINGS_NOT_SAVED.to_string(),
    }
}

/// The library of this run: the player's own, else a temporary one that is thrown away, with
/// the message that says what happened. `None` when not even that can be made.
fn session_library(
    path: Option<PathBuf>,
    temp_base: &Path,
) -> (Option<SongLibraryDatabase>, Option<String>) {
    let opened = path
        .ok_or(crate::song_library::DatabaseError::PathNotSet)
        .and_then(SongLibraryDatabase::open_or_recover);
    match opened {
        Ok((db, kept)) => (Some(db), kept.map(|name| damaged_library_notice(&name))),
        Err(e) => {
            log::error!("cannot open the song library: {e}");
            let temporary = private_folder(temp_base)
                .map_err(|e| log::error!("cannot make a temporary folder: {e}"))
                .ok()
                .and_then(|dir| {
                    SongLibraryDatabase::new(dir.join("song_library.db"))
                        .map_err(|e| log::error!("cannot make a temporary library: {e}"))
                        .ok()
                });
            (temporary, Some(TEMPORARY_LIBRARY.to_string()))
        }
    }
}

/// Whether `db` is the throw-away library of a run whose own could not be opened. It is not
/// the player's data: it is never synced.
pub(crate) fn is_temporary_library(db: &Path) -> bool {
    db.parent()
        .and_then(Path::file_name)
        .and_then(|n| n.to_str())
        .is_some_and(|n| n.starts_with(TEMPORARY_PREFIX))
}

/// Delete the folder of a temporary library; any other library is left alone.
fn remove_temporary_library(db: &Path) {
    if is_temporary_library(db)
        && let Some(folder) = db.parent()
        && let Err(e) = platform::fs::remove_dir_all(folder)
    {
        log::warn!("cannot remove the temporary library: {e}");
    }
}

/// A new folder under `base` that only this user can open. Never one that already exists.
fn private_folder(base: &Path) -> std::io::Result<PathBuf> {
    let mut builder = platform::fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    let stamp = platform::time::SystemTime::now()
        .duration_since(platform::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut n = 0;
    loop {
        let dir = base.join(format!(
            "{TEMPORARY_PREFIX}{}-{stamp}-{n}",
            platform::process::id()
        ));
        match builder.create(&dir) {
            Ok(()) => return Ok(dir),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists && n < 100 => n += 1,
            Err(e) => return Err(e),
        }
    }
}

/// Placeholder input handler (input is read through `crate::gfx`).
pub struct InputHandler {
    // For now, this is a placeholder
    // Input is read per frame through `crate::gfx`.
}

impl InputHandler {
    pub fn new() -> Self {
        log::info!("🎯 PLY Input Handler initialized ");
        Self {}
    }

    pub fn update(&mut self) {
        // Nothing to do: `crate::gfx` reads input each frame.
        // For now, this is a placeholder
    }
}

/// State shared by every scene.
pub struct Context {
    /// Window size
    pub window_state: WindowState,

    /// Output manager (audio/MIDI)
    pub output_manager: OutputManager,

    /// Input handler
    pub ply_input_handler: InputHandler,

    /// Application configuration
    pub config: Config,

    /// Song library database
    pub song_library_db: SongLibraryDatabase,

    /// Community library worker (network, key, downloads)
    pub community: crate::community::CommunityState,
    /// When the player stats were last pushed to the server, and what was pushed.
    pub stats_pushed: Option<(platform::time::Instant, community_proto::api::PlayerStats)>,

    /// Last frame timestamp
    pub frame_timestamp: platform::time::Instant,

    pub midi_input: MidiInputManager,

    /// Drives the first connected LUMI (key lights during songs).
    pub lumi: crate::lumi_driver::LumiDriver,
    /// Set by the playing scene each frame; consumed by the main loop.
    pub lumi_view: Option<crate::lumi_driver::SongView>,
    /// Lights the other keyboards that have a light plug-in.
    pub light_plugins: crate::light_plugins::LightPluginDriver,
    /// Set by the playing scene each frame; consumed by the main loop.
    pub light_view: Option<crate::light_plugins::LightView>,
    /// Every enabled device is a LUMI: notes outside its range are not held against the player.
    pub lumi_excuse: bool,

    pub resume_playback_time: Option<f32>,
    /// The paused run's hands changed, so it stays unranked after a visit to Settings and
    /// counts the notes from this song time on.
    pub resume_counted_from: Option<f32>,

    /// Song to resume when returning from settings
    pub resume_song: Option<crate::Song>,

    /// A search typed on Home; the Library reads it once when it opens.
    pub pending_library_query: Option<String>,

    /// A source tab picked elsewhere (Create's "Open in Library"); the Library reads it once.
    pub pending_library_source: Option<crate::scene::library::query::Source>,

    /// The Library's search, filters and scroll for this run, so Back from a song returns to
    /// the same list. Not saved to settings.
    pub library_session: Option<crate::scene::library::query::LibrarySession>,

    pub toast: ToastManager,

    /// Cover images: decoded off-thread, uploaded by `images.poll()` once per frame.
    pub images: crate::ui::kit::images::ImageCache,

    /// Mode chosen for the current play session (used for retry/resume)
    pub session: crate::common::SessionConfig,

    /// Lesson being played (ladder state), if any.
    pub lesson: Option<crate::scene::courses::LessonSession>,

    /// Lessons still to run in Today's practice: (course id, lesson id).
    pub practice_queue: Vec<(String, String)>,

    /// Progression engine (XP, streak, challenges, achievements); `None` if its storage
    /// could not be opened.
    pub progress: Option<crate::progress::engine::Engine>,
    /// A sync changed the database: `progress` is read again before its next use.
    progress_stale: bool,
    /// The running library scan was started by the background downloads: no toast.
    pub quiet_scan: bool,
    pub progress_toasts: crate::progress::toasts::ToastQueue,
    pub celebration: crate::progress::toasts::CelebrationGate,
    /// Rewards earned since the score screen last took them.
    pub run_rewards: Vec<crate::progress::engine::Reward>,
    /// Today's practice is being played through (set by its Start button).
    pub practice_run: bool,
    /// The page Back returns to from a lesson: where it was started from.
    pub lesson_leave: Option<crate::scene::courses::lesson_data::Leave>,
    /// How many lessons Today's practice holds, for the "Session n of n" line.
    pub practice_size: usize,
    /// At least one part of today's practice was played to completion with a star.
    pub practice_passed: bool,

    /// The Settings section shown last this session; Settings reopens on it.
    pub settings_section: crate::scene::settings::SettingsSection,

    /// The editor was opened from Devices > Light plug-ins: Settings shows that page again.
    pub light_plugins_page: bool,

    /// `SONICTHESIA_THEME`, read once at start: it overrides the saved theme for the session.
    pub theme_env: Option<neothesia_core::design::studio::ThemeKind>,
    /// `SONICTHESIA_REDUCE_MOTION=1` was set at start.
    pub reduce_motion_env: bool,

    /// Background song-folder scan started at launch
    pub library_scan: Option<crate::song_library::BackgroundScan>,

    /// Songs the player is choosing, in a browser.
    pub song_pick: Option<platform::dialog::Picking>,
    /// A sound bank was imported: a page listing them reads the list again.
    pub banks_changed: bool,

    /// A change of player was asked for; the app carries it out after the frame.
    pub profile_request: Option<ProfileRequest>,

    /// A grown-up left kids mode; the app goes back to "Who's playing?" after the frame.
    pub leave_kids: bool,

    /// The local players, read at start and after the list changes.
    pub players: Players,

    #[cfg(debug_assertions)]
    pub fps_ticker: FpsTicker,
}

impl Drop for Context {
    fn drop(&mut self) {
        self.config.save();
        remove_temporary_library(self.song_library_db.path());
    }
}

fn read_players() -> Players {
    neothesia_core::utils::resources::installation_data_dir()
        .map(|root| Players::read(&root))
        .unwrap_or_default()
}

/// Where temporary files of this run go: the test root while testing.
pub(crate) fn temporary_base() -> PathBuf {
    crate::utils::resources::test_root()
        .map(Path::to_path_buf)
        .unwrap_or_else(platform::fs::temp_dir)
}

/// Replace the engine by one read from the database again. Keeps the old one, and returns
/// false, when the database cannot be read; a disabled progression stays disabled.
fn reload_engine(
    slot: &mut Option<crate::progress::engine::Engine>,
    connect: impl FnOnce() -> Option<rusqlite::Connection>,
    now: i64,
    offset: i32,
) -> bool {
    if slot.is_none() {
        return true;
    }
    let fresh = connect().and_then(|c| {
        crate::progress::engine::Engine::open(c, now, offset)
            .map_err(|e| log::warn!("Could not reload the progression: {e}"))
            .ok()
    });
    match fresh {
        Some(engine) => {
            *slot = Some(engine);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reloaded_engine_keeps_synced_values_when_it_records_a_song() {
        use crate::progress::engine::Engine;
        use crate::progress::events::ProgressEvent;
        use crate::progress::store;
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("lib.db");
        crate::song_library::database::SqliteSongRepository::new(db.clone()).unwrap();
        let connect = || rusqlite::Connection::open(&db).ok();
        let now = 1_700_000_000;
        let song = || ProgressEvent::RunFinished {
            song_key: "/songs/ode.mid".into(),
            timed: true,
            speed: 1.0,
            active_secs: 60.0,
            notes_played: 100,
            notes_hit: 90,
            accuracy: 0.9,
            max_streak: 20,
            perfect: false,
            at_full_speed: true,
            devices: Vec::new(),
        };
        let synced = |c: &rusqlite::Connection| {
            store::set_state(c, "stat:notes_hit", 5000).unwrap();
        };
        let notes = |c: &rusqlite::Connection| store::load_stats(c).unwrap().get("notes_hit");

        // Without a reload the engine writes its own total over the synced one.
        let mut engine = Engine::open(connect().unwrap(), now, 0).unwrap();
        synced(&connect().unwrap());
        engine.handle(song(), now);
        assert_eq!(notes(&connect().unwrap()), 90);

        let mut slot = Some(Engine::open(connect().unwrap(), now, 0).unwrap());
        synced(&connect().unwrap());
        assert!(reload_engine(&mut slot, connect, now, 0));
        slot.as_mut().unwrap().handle(song(), now);
        assert_eq!(notes(&connect().unwrap()), 5090);
    }

    #[test]
    fn a_library_that_cannot_open_gives_a_private_temporary_one() {
        let root = tempfile::tempdir().unwrap();
        // A folder where the database should be: not damage, so it is left alone.
        let real = root.path().join("song_library.db");
        std::fs::create_dir(&real).unwrap();

        let (first, notice) = session_library(Some(real.clone()), root.path());
        let (second, _) = session_library(Some(real.clone()), root.path());

        assert_eq!(notice.as_deref(), Some(TEMPORARY_LIBRARY));
        assert!(real.is_dir());
        let (first, second) = (first.unwrap(), second.unwrap());
        assert!(first.path().starts_with(root.path()));
        assert_ne!(first.path(), second.path());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let folder = first.path().parent().unwrap();
            let mode = std::fs::metadata(folder).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o700);
        }
    }

    #[test]
    fn only_a_temporary_library_is_removed() {
        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("song_library.db");
        std::fs::create_dir(&real).unwrap();
        let (db, _) = session_library(Some(real), root.path());
        let db = db.unwrap().path().to_path_buf();
        let own = root.path().join("own");
        std::fs::create_dir(&own).unwrap();
        std::fs::write(own.join("song_library.db"), b"x").unwrap();

        remove_temporary_library(&own.join("song_library.db"));
        remove_temporary_library(&db);

        assert!(own.join("song_library.db").exists());
        assert!(!db.parent().unwrap().exists());
    }

    #[test]
    fn a_damaged_library_is_replaced_and_said() {
        let root = tempfile::tempdir().unwrap();
        let real = root.path().join("song_library.db");
        std::fs::write(&real, b"not a database ".repeat(200)).unwrap();

        let (db, notice) = session_library(Some(real.clone()), root.path());

        let db = db.unwrap();
        assert_eq!(db.path(), real);
        assert!(!is_temporary_library(db.path()), "a new library syncs");
        let notice = notice.unwrap();
        assert!(notice.contains("song_library.damaged-"), "{notice}");
        assert!(notice.contains("damaged") && notice.contains("new one started"));
    }

    #[test]
    fn the_saved_data_messages_fit_their_toast() {
        use crate::ui::kit::toast::whole_in_a_toast;
        let messages = [
            TEMPORARY_LIBRARY.to_string(),
            damaged_library_notice("song_library.damaged-1900000000.db"),
            settings_notice(&SettingsProblem::KeptAs("settings.ron.bak-12".into())),
            settings_notice(&SettingsProblem::NotSaved),
            TEMPORARY_NOT_SYNCED.to_string(),
            crate::community::ACCOUNT_KEY_UNSAVED.to_string(),
        ];
        for message in messages {
            for pct in [100, 115, 130] {
                assert!(whole_in_a_toast(&message, pct), "{pct}%: {message}");
            }
        }
    }
}

impl Context {
    pub fn new() -> Self {
        let mut config = Config::new();
        if let Some(problem) = config.take_load_problem() {
            notify(&settings_notice(&problem));
        }
        let (theme_env, reduce_motion_env) = crate::ui::theme::env_overrides();
        // The first frame refreshes these from the settings; set now for anything drawn before it.
        let prefs = crate::ui::theme::ui_prefs(&config, theme_env, reduce_motion_env);
        crate::ui::theme::set_theme_kind(prefs.theme);
        crate::ui::theme::set_reduce_motion(prefs.reduce_motion);

        let (song_library_db, notice) = session_library(
            SongLibraryDatabase::default_db_path().ok(),
            &temporary_base(),
        );
        if let Some(notice) = notice {
            notify(&notice);
        }
        let Some(song_library_db) = song_library_db else {
            log::error!("Completely unable to initialize any song library database");
            platform::process::exit(1);
        };

        let window_state = WindowState::new();
        let ply_input_handler = InputHandler::new();

        let mut output_manager: OutputManager = Default::default();

        #[cfg(feature = "synth")]
        {
            use crate::output_manager::OutputDescriptor;
            output_manager.sync_from_config(&config);
            output_manager.connect(OutputDescriptor::Synth(None));
            output_manager.connection().set_gain(config.audio_gain());
            output_manager.set_keyboard_gain(config.keyboard_gain());
            log::info!("Connected to synth output");
        }

        let midi_input = MidiInputManager::new(&config);

        let mut lumi = crate::lumi_driver::LumiDriver::new();
        for d in config.known_devices() {
            if d.lumi.is_some() {
                lumi.set_config(&::devices::DeviceId(d.id.clone()), d.lumi.clone());
            }
        }

        let mut ctx = Self {
            window_state,
            output_manager,
            ply_input_handler,
            config,
            community: crate::community::CommunityState::new(
                crate::community::server_url::server_url(),
                song_library_db.path().to_path_buf(),
                crate::community::download::base_dir(),
            ),
            stats_pushed: None,
            song_library_db,
            frame_timestamp: platform::time::Instant::now(),
            midi_input,
            lumi,
            lumi_view: None,
            light_plugins: crate::light_plugins::LightPluginDriver::new(),
            light_view: None,
            lumi_excuse: false,
            resume_playback_time: None,
            resume_counted_from: None,
            resume_song: None,
            pending_library_query: None,
            pending_library_source: None,
            library_session: None,
            toast: ToastManager::new(),
            images: crate::ui::kit::images::ImageCache::new(
                crate::ui::kit::images::DEFAULT_TEXTURES,
            ),
            session: crate::common::SessionConfig::default(),
            lesson: None,
            practice_queue: Vec::new(),
            progress: None,
            progress_stale: false,
            quiet_scan: false,
            progress_toasts: Default::default(),
            celebration: Default::default(),
            run_rewards: Vec::new(),
            practice_run: false,
            lesson_leave: None,
            practice_size: 0,
            practice_passed: false,
            settings_section: Default::default(),
            light_plugins_page: false,
            theme_env,
            reduce_motion_env,
            library_scan: None,
            song_pick: None,
            banks_changed: false,
            profile_request: None,
            leave_kids: false,
            players: read_players(),

            #[cfg(debug_assertions)]
            fps_ticker: FpsTicker::new(),
        };

        let (now, offset) = crate::progress::clock_now();
        ctx.progress = match ctx.song_library_db.connection() {
            Ok(c) => crate::progress::engine::Engine::open(c, now, offset)
                .map_err(|e| log::warn!("Progression disabled: {e}"))
                .ok(),
            Err(e) => {
                log::warn!("Progression disabled: {e}");
                None
            }
        };

        let server = crate::community::server_url::server_url().is_some();
        if server && ctx.community.has_key {
            ctx.community
                .submit(crate::community::Request::RefreshAccount);
        }
        // With "Share my scores" off nothing is sent; queued rows wait until it is on again.
        if crate::community::ranking_on(ctx.config.share_scores(), server, ctx.community.has_key) {
            ctx.community.submit(crate::community::Request::SendPending);
        }

        ctx.library_scan = Some(crate::song_library::BackgroundScan::start(
            ctx.song_library_db.path().to_path_buf(),
            crate::community::scan_directories(ctx.config.song_directories().to_vec()),
        ));

        ctx
    }

    /// Take in the worker's answers and apply what concerns the whole app, whichever page is
    /// open: the toast for a download or share, the library rescan for new song files, and
    /// what a sync of the personal space brought. Returns whether local data changed, so the
    /// open page must read it again.
    pub fn pump_community(&mut self) -> bool {
        use crate::community::AppEvent;
        let events = self.community.take_app_events();
        let mut changed = false;
        for event in &events {
            match event {
                AppEvent::SignedIn => self.set_sync_space(Some(true)),
                AppEvent::SignedOut => {
                    self.set_sync_space(None);
                    self.synced_data_changed();
                }
                AppEvent::Removed => {
                    self.set_sync_space(None);
                    self.synced_data_changed();
                    self.toast.warning(
                        crate::wording::here(
                            "This computer was removed from your space.",
                            "This browser was removed from your space.",
                        )
                        .to_string(),
                    );
                }
                AppEvent::Synced {
                    changed: records,
                    prefs,
                } => {
                    self.synced_data_changed();
                    changed |= *records > 0;
                    if let Some(p) = prefs
                        && crate::community::space::apply_synced_prefs(&mut self.config, &p.0, &p.1)
                    {
                        self.config.save();
                        changed = true;
                    }
                }
                AppEvent::SyncFailed => self.synced_data_changed(),
                AppEvent::SongsFetched => {
                    self.rescan_library();
                    self.quiet_scan = true;
                }
                AppEvent::Downloaded | AppEvent::Shared => {}
            }
        }
        if events.contains(&AppEvent::Downloaded) {
            self.toast.show("Downloaded".to_string());
            // New song files (also the ones a course brings) join the library.
            self.rescan_library();
        }
        if events.contains(&AppEvent::Shared) {
            self.toast.show("Shared with the community".to_string());
        }
        changed
    }

    fn set_sync_space(&mut self, on: Option<bool>) {
        if self.config.sync_space() != on {
            self.config.set_sync_space(on);
            self.config.save();
        }
    }

    /// The worker may have written to the database: what is cached from it is out of date.
    fn synced_data_changed(&mut self) {
        self.progress_stale = true;
        self.community.space_taken_in();
    }

    /// Read the progression again if a sync changed, or may be changing, the database. Call
    /// before using `progress`: a stale engine would write its old totals over synced ones.
    pub fn fresh_progress(&mut self) {
        if !(self.progress_stale || self.community.sync_may_be_writing()) {
            return;
        }
        let db = &self.song_library_db;
        let (now, offset) = crate::progress::clock_now();
        if reload_engine(&mut self.progress, || db.connection().ok(), now, offset) {
            self.progress_stale = false;
        }
    }

    /// Start the sync or background download that is due. Call every frame.
    pub fn space_tick(&mut self, in_play: bool, shell_page: bool, kids: bool) {
        let config = &self.config;
        let sync_on = !kids && config.sync_space() == Some(true);
        self.community.tick(
            platform::time::Instant::now(),
            sync_on,
            in_play,
            shell_page,
            || crate::community::sync::Prefs::from_config(config),
        );
    }

    /// Read the players again, after one was added, renamed or removed.
    pub fn refresh_players(&mut self) {
        self.players = read_players();
    }

    /// The running library scan's latest progress, if a scan is running and has reported.
    pub fn library_scan_progress(&self) -> Option<crate::song_library::ScanProgress> {
        self.library_scan.as_ref().and_then(|s| s.progress())
    }

    /// Scan the song folders again in the background.
    pub fn rescan_library(&mut self) {
        self.quiet_scan = false;
        self.library_scan = Some(crate::song_library::BackgroundScan::start(
            self.song_library_db.path().to_path_buf(),
            crate::community::scan_directories(self.config.song_directories().to_vec()),
        ));
    }

    /// Remember where a song was left, for Home's Continue card. No-op without progression.
    pub fn progress_save_resume(&self, record: &crate::progress::store::ResumeRecord) {
        if let Some(engine) = self.progress.as_ref() {
            engine.save_resume(record);
        }
    }

    /// Forget the resume record (the song was finished). No-op without progression.
    pub fn progress_clear_resume(&self) {
        if let Some(engine) = self.progress.as_ref() {
            engine.clear_resume();
        }
    }

    /// Forget the resume record when it is for `song_path` (the song was left at its end).
    pub fn progress_clear_resume_for(&self, song_path: &std::path::Path) {
        if let Some(engine) = self.progress.as_ref() {
            engine.clear_resume_for(song_path);
        }
    }

    /// Feed a game event to the progression engine; toasts and the celebration are queued,
    /// and the rewards are kept for the score screen. Never affects play.
    pub fn progress_event(&mut self, ev: crate::progress::events::ProgressEvent) {
        let (now, _) = crate::progress::clock_now();
        self.fresh_progress();
        let rewards = match self.progress.as_mut() {
            Some(engine) => engine.handle(ev, now),
            None => return,
        };
        self.take_rewards(rewards);
        self.push_stats();
    }

    /// Send level and streaks to the server when they changed and the last push is old enough.
    fn push_stats(&mut self) {
        use crate::community::scores::stats_due;
        if crate::community::server_url::server_url().is_none()
            || self.community.account.is_none()
            || !self.config.share_scores()
        {
            return;
        }
        let Some(engine) = self.progress.as_ref() else {
            return;
        };
        let snap = engine.snapshot();
        let stats = community_proto::api::PlayerStats {
            level: snap.level,
            current_streak: snap.streak.current,
            best_streak: snap.streak.longest,
        };
        let now = platform::time::Instant::now();
        if stats_due(
            self.stats_pushed.as_ref().map(|(t, s)| (*t, s)),
            now,
            &stats,
        ) {
            self.community
                .submit(crate::community::Request::PushStats(stats));
            self.stats_pushed = Some((now, stats));
        }
    }

    /// Day rollover check; call on scene changes.
    pub fn progress_touch(&mut self) {
        let (now, _) = crate::progress::clock_now();
        self.fresh_progress();
        let rewards = match self.progress.as_mut() {
            Some(engine) => engine.touch(now),
            None => return,
        };
        self.take_rewards(rewards);
    }

    pub fn take_rewards(&mut self, rewards: Vec<crate::progress::engine::Reward>) {
        if rewards.is_empty() {
            return;
        }
        self.progress_toasts.push_all(&rewards);
        if crate::progress::toasts::wants_celebration(&rewards) {
            self.celebration.request();
        }
        self.run_rewards.extend(rewards);
    }

    pub fn resize(&mut self) {
        // The window size is read each frame.
        // Just update our state tracking
        self.window_state.update();
    }

    pub fn load_song_from_library(&mut self, song_id: i64) -> Option<crate::Song> {
        use crate::song_library::SongRepository;

        let entry = self.song_library_db.get_song(song_id).ok()??;

        let midi = midi_file::MidiFile::new(&entry.file_path).ok()?;

        self.config
            .set_last_opened_song(Some(entry.file_path.clone()));
        self.config.save();

        let mut song = crate::Song::new(midi);
        song.song_id = Some(song_id);
        song.path = Some(entry.file_path.clone());
        self.song_library_db.apply_hand_roles(&mut song);
        Some(song)
    }
}

/// Window size, read from the current frame.
pub struct WindowState {
    pub logical_size: crate::gfx::Vec2,
    pub physical_size: crate::gfx::Vec2,
    pub scale_factor: f32,
}

impl WindowState {
    pub fn new() -> Self {
        Self {
            logical_size: crate::gfx::Vec2::new(1280.0, 720.0),
            physical_size: crate::gfx::Vec2::new(1280.0, 720.0),
            scale_factor: 1.0,
        }
    }

    pub fn update(&mut self) {
        // Read from the current frame.
        // We'll update our tracking
        let width = crate::gfx::screen_width();
        let height = crate::gfx::screen_height();
        self.logical_size = crate::gfx::Vec2::new(width, height);
        self.physical_size = crate::gfx::Vec2::new(width, height);
    }

    pub fn width(&self) -> f32 {
        self.logical_size.x
    }

    pub fn height(&self) -> f32 {
        self.logical_size.y
    }
}

/// FPS ticker for debug builds
#[cfg(debug_assertions)]
pub struct FpsTicker {
    fps: f32,
}

#[cfg(debug_assertions)]
impl FpsTicker {
    pub fn new() -> Self {
        Self { fps: 60.0 }
    }

    pub fn tick(&mut self) {
        // get_fps() returns i32, convert to f32
        self.fps = crate::gfx::get_fps() as f32;
    }

    pub fn avg(&self) -> f32 {
        self.fps
    }
}
