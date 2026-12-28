//! Community library server: accounts, signed requests, songs, courses, kids packs and light
//! plug-ins.

pub mod admin;
pub mod auth;
pub mod config;
pub mod credits;
pub mod db;
pub mod error;
pub mod limits;
pub mod payments;
pub mod routes;
#[cfg(feature = "ai")]
pub mod rten_transcriber;
pub mod transcribe;
pub mod validate;

use axum::Router;
use config::Config;
use error::ApiResult;
use limits::{Limiter, ReplayCache};
use rusqlite::Connection;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard};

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
}

/// Light plug-ins run in the sandbox while being checked: only this many at once.
const PLUGIN_CHECKS: usize = 2;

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
        Ok(AppState {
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
        })
    }

    pub fn now(&self) -> i64 {
        (self.now)()
    }

    /// Run `f` with the database locked. The closure is synchronous, so the lock can never be
    /// held across an `.await`.
    pub fn with_db<T>(&self, f: impl FnOnce(&Connection) -> ApiResult<T>) -> ApiResult<T> {
        f(&lock(&self.db))
    }

    pub(crate) fn limiter(&self) -> MutexGuard<'_, Limiter> {
        lock(&self.limiter)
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
    routes::router().with_state(state)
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
    log::info!("community server listening on {bind}");
    axum::serve(
        listener,
        app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .map_err(|e| e.to_string())
}
