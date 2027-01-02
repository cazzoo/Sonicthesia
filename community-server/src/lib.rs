//! Community library server: accounts, signed requests, songs, courses, kids packs and light
//! plug-ins. It can also serve the browser version of the game (see [`page`]).

pub mod admin;
pub mod auth;
pub mod config;
pub mod credits;
pub mod db;
pub mod error;
pub mod limits;
pub mod page;
pub mod payments;
pub mod routes;
#[cfg(feature = "ai")]
pub mod rten_transcriber;
pub mod transcribe;
pub mod validate;

use axum::Router;
use config::Config;
use error::ApiResult;
use limits::{Daily, Limiter, ReplayCache};
use rusqlite::Connection;
use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};
use tokio::runtime::{Handle, RuntimeFlavor};

#[derive(Clone)]
pub struct AppState {
    db: Arc<Mutex<Connection>>,
    pub config: Arc<Config>,
    /// Unix seconds; injectable so tests control the clock.
    pub now: Arc<dyn Fn() -> i64 + Send + Sync>,
    replay: Arc<Mutex<ReplayCache>>,
    limiter: Arc<Mutex<Limiter>>,
    payments: Option<Arc<dyn payments::Payments>>,
    transcriber: Option<Arc<dyn transcribe::Transcriber>>,
    queue: Option<Arc<Mutex<std::sync::mpsc::Sender<String>>>>,
    progress: transcribe::Progress,
    plugin_checks: Arc<tokio::sync::Semaphore>,
    audio_bodies: Arc<tokio::sync::Semaphore>,
    sync_bodies: Arc<tokio::sync::Semaphore>,
    /// Large bodies being received, per kind and address hash.
    receiving: Receiving,
    /// The browser version of the game, when `web_root` is set.
    page: Option<Arc<page::Page>>,
}

type Receiving = Arc<Mutex<HashMap<(Large, String), u32>>>;

/// The two kinds of large request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Large {
    Audio,
    Sync,
}

impl Large {
    /// How many bodies of one address may be on their way at once.
    fn per_address(self) -> u32 {
        match self {
            Large::Audio => 2,
            Large::Sync => 4,
        }
    }
}

/// One address's place among the bodies being received, freed when dropped.
pub(crate) struct Place {
    receiving: Receiving,
    key: (Large, String),
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut all = lock(&self.receiving);
        if let Some(n) = all.get_mut(&self.key) {
            *n -= 1;
            if *n == 0 {
                all.remove(&self.key);
            }
        }
    }
}

/// Light plug-ins run in the sandbox while being checked: only this many at once.
const PLUGIN_CHECKS: usize = 2;
/// Audio uploads held in memory at once.
const AUDIO_BODIES: usize = 8;
/// Sync pushes held in memory at once.
const SYNC_BODIES: usize = 32;
/// Time open requests get to finish when the server stops.
const SHUTDOWN_GRACE: std::time::Duration = std::time::Duration::from_secs(10);

/// One of today's counted actions, given back when dropped unless it succeeded.
pub(crate) struct Slot {
    limiter: Arc<Mutex<Limiter>>,
    what: Daily,
    who: String,
    at: i64,
    used: bool,
}

impl Slot {
    /// The action succeeded: it stays counted.
    pub(crate) fn keep(mut self) {
        self.used = true;
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        if !self.used {
            lock(&self.limiter).release(self.what, &self.who, self.at);
        }
    }
}

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn system_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

impl AppState {
    /// Open (creating if needed) the data dir and database.
    pub fn open(config: Config) -> Result<AppState, String> {
        let payments = config.paddle_api_key.clone().map(|key| {
            Arc::new(payments::PaddleClient::new(config.paddle_env, key))
                as Arc<dyn payments::Payments>
        });
        let transcriber = transcribe::load_model(&config);
        let mut state = AppState::with_clock(config, Arc::new(system_now))?;
        state.payments = payments;
        Ok(match transcriber {
            Some(t) => state.with_transcriber(t),
            None => state,
        })
    }

    /// Use another payment provider (tests).
    pub fn with_payments(mut self, p: Arc<dyn payments::Payments>) -> AppState {
        self.payments = Some(p);
        self
    }

    pub fn payments(&self) -> Option<Arc<dyn payments::Payments>> {
        self.payments.clone()
    }

    /// Use this transcriber and start the worker threads that run it.
    pub fn with_transcriber(mut self, t: Arc<dyn transcribe::Transcriber>) -> AppState {
        // Workers get a copy without the queue sender, so they end when the state is dropped.
        let workers = self.config.transcribe_workers;
        let queue = transcribe::spawn_workers(self.clone(), t.clone(), workers);
        self.transcriber = Some(t);
        self.queue = Some(Arc::new(Mutex::new(queue.tx)));
        self
    }

    pub fn transcription_available(&self) -> bool {
        self.transcriber.is_some() && self.queue.is_some()
    }

    pub fn progress(&self) -> transcribe::Progress {
        self.progress.clone()
    }

    /// The permits for checking uploaded light plug-ins.
    pub fn plugin_checks(&self) -> Arc<tokio::sync::Semaphore> {
        self.plugin_checks.clone()
    }

    /// The permits for holding an audio upload.
    pub fn audio_bodies(&self) -> Arc<tokio::sync::Semaphore> {
        self.audio_bodies.clone()
    }

    /// The permits for holding a sync push.
    pub fn sync_bodies(&self) -> Arc<tokio::sync::Semaphore> {
        self.sync_bodies.clone()
    }

    pub(crate) fn large_bodies(&self, kind: Large) -> Arc<tokio::sync::Semaphore> {
        match kind {
            Large::Audio => self.audio_bodies(),
            Large::Sync => self.sync_bodies(),
        }
    }

    /// Take one of the places of `ip` for a body of this kind, if any is left.
    pub(crate) fn place(&self, kind: Large, ip: String) -> Option<Place> {
        let key = (kind, ip);
        let mut all = lock(&self.receiving);
        let n = all.get(&key).copied().unwrap_or(0);
        if n >= kind.per_address() {
            return None;
        }
        all.insert(key.clone(), n + 1);
        Some(Place {
            receiving: self.receiving.clone(),
            key,
        })
    }

    /// Hand a queued job to the workers.
    pub fn enqueue(&self, id: &str) -> bool {
        match &self.queue {
            Some(q) => lock(q).send(id.to_string()).is_ok(),
            None => false,
        }
    }

    /// Delete results older than 24 hours.
    pub fn cleanup_results(&self) {
        let now = self.now();
        match self.with_db(|c| Ok(transcribe::cleanup_expired(c, now)?)) {
            Ok(n) if n > 0 => log::info!("removed {n} expired transcription result(s)"),
            _ => {}
        }
    }

    pub fn with_clock(
        config: Config,
        now: Arc<dyn Fn() -> i64 + Send + Sync>,
    ) -> Result<AppState, String> {
        std::fs::create_dir_all(config.files_dir()).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(config.audio_dir()).map_err(|e| e.to_string())?;
        let conn = db::open(&config.db_path()).map_err(|e| e.to_string())?;
        // No job can still be running: fail and refund what a stop left behind.
        match transcribe::recover_leftovers(&conn, now()) {
            Ok(0) => {}
            Ok(n) => {
                log::warn!("{n} unfinished transcription job(s) failed and refunded at startup")
            }
            Err(e) => log::error!("startup job recovery failed: {e}"),
        }
        // After recovery no job needs its audio, so any file left in the folder is an orphan.
        if let Ok(dir) = std::fs::read_dir(config.audio_dir()) {
            for f in dir.flatten() {
                let _ = std::fs::remove_file(f.path());
            }
        }
        let page = match &config.web_root {
            Some(root) => Some(Arc::new(page::Page::load(root)?)),
            None => None,
        };
        Ok(AppState {
            page,
            db: Arc::new(Mutex::new(conn)),
            config: Arc::new(config),
            now,
            replay: Default::default(),
            limiter: Default::default(),
            payments: None,
            transcriber: None,
            queue: None,
            progress: Default::default(),
            plugin_checks: Arc::new(tokio::sync::Semaphore::new(PLUGIN_CHECKS)),
            audio_bodies: Arc::new(tokio::sync::Semaphore::new(AUDIO_BODIES)),
            sync_bodies: Arc::new(tokio::sync::Semaphore::new(SYNC_BODIES)),
            receiving: Default::default(),
        })
    }

    pub fn now(&self) -> i64 {
        (self.now)()
    }

    /// Run `f` with the database locked. The closure is synchronous, so the lock can never be
    /// held across an `.await`. Waiting for the lock and SQLite itself block: on a
    /// multi-thread runtime the other tasks move to another thread meanwhile.
    ///
    /// The limiter may be locked inside `f`; never lock the database while holding it.
    pub fn with_db<T>(&self, f: impl FnOnce(&Connection) -> ApiResult<T>) -> ApiResult<T> {
        let run = || f(&lock(&self.db));
        match Handle::try_current().map(|h| h.runtime_flavor()) {
            Ok(RuntimeFlavor::MultiThread) => tokio::task::block_in_place(run),
            _ => run(),
        }
    }

    pub(crate) fn limiter(&self) -> MutexGuard<'_, Limiter> {
        lock(&self.limiter)
    }

    /// Take one of today's `max` slots of `who`, if any is left.
    pub(crate) fn reserve(&self, what: Daily, who: &str, max: u32) -> Option<Slot> {
        let at = self.now();
        let reserved = self.limiter().reserve(what, who, at, max);
        reserved.then(|| Slot {
            limiter: self.limiter.clone(),
            what,
            who: who.to_string(),
            at,
            used: false,
        })
    }

    pub(crate) fn replay(&self) -> MutexGuard<'_, ReplayCache> {
        lock(&self.replay)
    }

    pub fn file_path(&self, sha: &str) -> std::path::PathBuf {
        self.config.files_dir().join(sha)
    }

    /// Store a file under its hash, whole or not at all. Call with the database locked.
    pub(crate) fn write_file(&self, sha: &str, bytes: &[u8]) -> std::io::Result<()> {
        let tmp = self.config.files_dir().join(format!("{sha}.tmp"));
        std::fs::write(&tmp, bytes)?;
        std::fs::rename(&tmp, self.file_path(sha))
    }
}

pub fn app(state: AppState) -> Router {
    let per_address = axum::middleware::from_fn_with_state(state.clone(), auth::limit_address);
    let mut router = routes::router();
    if state.page.is_some() {
        router = router.fallback(page::serve);
    }
    router.layer(per_address).with_state(state)
}

pub async fn serve(config: Config) -> Result<(), String> {
    let bind: SocketAddr = config.bind;
    let state = AppState::open(config)?;
    let cleaner = state.clone();
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(std::time::Duration::from_secs(600));
        loop {
            tick.tick().await;
            cleaner.cleanup_results();
        }
    });
    let listener = tokio::net::TcpListener::bind(bind)
        .await
        .map_err(|e| e.to_string())?;
    // Listening for the signals starts before the log says the server is up.
    let stop = stop_signal().map_err(|e| e.to_string())?;
    log::info!("community server listening on {bind}");
    serve_until(listener, state, stop, SHUTDOWN_GRACE).await
}

/// Serve until `stop` resolves; open requests then get `grace` to finish.
pub async fn serve_until(
    listener: tokio::net::TcpListener,
    state: AppState,
    stop: impl Future<Output = ()> + Send + 'static,
    grace: std::time::Duration,
) -> Result<(), String> {
    let (stopping, stopped) = tokio::sync::oneshot::channel();
    let server = axum::serve(
        listener,
        app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .with_graceful_shutdown(async move {
        stop.await;
        log::info!("stopping");
        let _ = stopping.send(());
    });
    let deadline = async move {
        match stopped.await {
            Ok(()) => tokio::time::sleep(grace).await,
            Err(_) => std::future::pending().await,
        }
    };
    tokio::select! {
        served = async { server.await } => served.map_err(|e| e.to_string()),
        () = deadline => {
            log::warn!("requests still open, stopping anyway");
            Ok(())
        }
    }
}

/// Resolves on SIGTERM or Ctrl-C.
#[cfg(unix)]
fn stop_signal() -> std::io::Result<impl Future<Output = ()> + Send + 'static> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = term.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

#[cfg(not(unix))]
fn stop_signal() -> std::io::Result<impl Future<Output = ()> + Send + 'static> {
    Ok(async {
        let _ = tokio::signal::ctrl_c().await;
    })
}
