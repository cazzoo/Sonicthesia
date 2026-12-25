use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::SongScanner;
use super::database::{SongRepository, SqliteSongRepository};
use super::scanner::ProgressCallback;

/// How far a running scan has got.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanProgress {
    pub done: usize,
    pub total: usize,
    /// The folder of the file being indexed.
    pub folder: String,
}

/// Publish progress at most every this many files...
const EMIT_EVERY_FILES: usize = 50;
/// ...or this often.
const EMIT_EVERY: Duration = Duration::from_millis(100);

/// Whether a progress update is due: 50 files or 100 ms since the last one.
pub fn should_emit(last: Instant, now: Instant, files_since: usize) -> bool {
    files_since >= EMIT_EVERY_FILES || now.saturating_duration_since(last) >= EMIT_EVERY
}

type Shared = Arc<Mutex<Option<ScanProgress>>>;

/// Throttles the scanner's per-file callbacks into the shared latest-progress slot.
struct Throttled {
    shared: Shared,
    state: Mutex<(Instant, usize)>,
}

impl ProgressCallback for Throttled {
    fn on_progress(&self, current: usize, total: usize, message: &str) {
        let now = Instant::now();
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.1 += 1;
        if current < total && !should_emit(st.0, now, st.1) {
            return;
        }
        *st = (now, 0);
        let folder = std::path::Path::new(message)
            .parent()
            .and_then(|p| p.file_name())
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        *self.shared.lock().unwrap_or_else(|e| e.into_inner()) = Some(ScanProgress {
            done: current,
            total,
            folder,
        });
    }

    fn on_file_scanned(&self, _file: &std::path::Path) {}
}

/// Indexes song folders on a worker thread so startup is not blocked.
pub struct BackgroundScan {
    rx: Receiver<Result<usize, String>>,
    done: bool,
    progress: Shared,
    cancel: Arc<AtomicBool>,
}

/// A scan nobody waits for any more (replaced, or its player left) stops at the next file.
impl Drop for BackgroundScan {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

impl BackgroundScan {
    pub fn start(db_path: PathBuf, dirs: Vec<PathBuf>) -> Self {
        let (tx, rx) = mpsc::channel();
        let progress: Shared = Arc::new(Mutex::new(None));
        let cancel = Arc::new(AtomicBool::new(false));
        // Read here: the worker must not look up the player, who may have changed by then.
        let scanner = SongScanner::new(crate::create::store::recordings_dir(), cancel.clone());
        let spawned = std::thread::Builder::new()
            .name("song-library-scan".into())
            .spawn({
                let tx = tx.clone();
                let progress = progress.clone();
                move || {
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        let repo = SqliteSongRepository::new(db_path).map_err(|e| e.to_string())?;
                        let cb = Throttled {
                            shared: progress,
                            state: Mutex::new((Instant::now(), 0)),
                        };
                        scanner
                            .index_directories(&dirs, &repo, Some(&cb))
                            .log_errors();
                        repo.song_count().map_err(|e| e.to_string())
                    }))
                    .unwrap_or_else(|_| Err("song scan panicked".to_string()));
                    let _ = tx.send(result);
                }
            });
        if let Err(e) = spawned {
            let _ = tx.send(Err(format!("could not start scan thread: {e}")));
        }
        Self {
            rx,
            done: false,
            progress,
            cancel,
        }
    }

    /// The latest progress the worker published, if any.
    pub fn progress(&self) -> Option<ScanProgress> {
        self.progress
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone()
    }

    /// Non-blocking. Returns `Some` once, when the scan has finished.
    /// `Ok(n)` is the total number of songs in the library.
    pub fn poll(&mut self) -> Option<Result<usize, String>> {
        if self.done {
            return None;
        }
        match self.rx.try_recv() {
            Ok(r) => {
                self.done = true;
                Some(r)
            }
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                self.done = true;
                Some(Err("scan thread ended unexpectedly".to_string()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_throttle() {
        let t0 = Instant::now();
        assert!(!should_emit(t0, t0 + Duration::from_millis(10), 3));
        assert!(should_emit(t0, t0 + Duration::from_millis(10), 50));
        assert!(should_emit(t0, t0 + Duration::from_millis(100), 1));
        assert!(!should_emit(t0, t0 + Duration::from_millis(99), 49));
    }

    #[test]
    fn throttled_callback_publishes_final_progress() {
        let shared: Shared = Arc::new(Mutex::new(None));
        let cb = Throttled {
            shared: shared.clone(),
            state: Mutex::new((Instant::now(), 0)),
        };
        cb.on_progress(1, 3, "/songs/Folk/a.mid");
        assert_eq!(*shared.lock().unwrap(), None, "throttled");
        cb.on_progress(3, 3, "/songs/Folk/c.mid");
        assert_eq!(
            shared.lock().unwrap().clone(),
            Some(ScanProgress {
                done: 3,
                total: 3,
                folder: "Folk".into()
            })
        );
    }

    #[test]
    fn dropping_a_scan_cancels_it() {
        let db = tempfile::tempdir().unwrap();
        let scan = BackgroundScan::start(db.path().join("lib.db"), Vec::new());
        let cancel = scan.cancel.clone();
        assert!(!cancel.load(Ordering::Relaxed));
        drop(scan);
        assert!(cancel.load(Ordering::Relaxed));
    }

    #[test]
    fn background_scan_reports_count() {
        let db = tempfile::tempdir().unwrap();
        let songs = tempfile::tempdir().unwrap();
        std::fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid"),
            songs.path().join("a.mid"),
        )
        .unwrap();
        let mut scan =
            BackgroundScan::start(db.path().join("lib.db"), vec![songs.path().to_path_buf()]);
        for _ in 0..500 {
            if let Some(r) = scan.poll() {
                assert_eq!(r, Ok(1));
                assert!(scan.poll().is_none());
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        panic!("scan did not finish");
    }
}
