//! Background bank loader: parses sound banks on a worker thread so the UI and
//! the audio thread never wait on file I/O.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};

use super::bank::read_presets;

/// A parsed font plus the presets it holds (for channel routing).
pub struct BankPayload {
    pub font: oxisynth::SoundFont,
    pub presets: Arc<HashSet<(u16, u16)>>,
}

/// One parsed font per synth connection (a font cannot be cloned).
pub struct LoadedBank {
    pub path: PathBuf,
    pub song: BankPayload,
    pub keyboard: BankPayload,
}

fn parse(path: &Path) -> Result<oxisynth::SoundFont, String> {
    let mut file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    oxisynth::SoundFont::load(&mut file).map_err(|e| e.to_string())
}

pub const CORRUPT_BANK: &str = "corrupt sound bank";
pub const WORKER_STOPPED: &str = "the bank loader stopped";

/// Parses `path` twice (once for each synth connection), asking `superseded`
/// between the steps. `None`: a newer request made this work pointless.
/// Any panic (the decoder unwraps on a corrupt bank) becomes an error.
pub fn load_bank_checked(
    path: &Path,
    superseded: &dyn Fn() -> bool,
) -> Option<Result<LoadedBank, String>> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let presets: Arc<HashSet<(u16, u16)>> = match read_presets(path) {
            Ok(p) => Arc::new(p.into_iter().map(|p| (p.bank, p.program)).collect()),
            Err(e) => return Some(Err(e)),
        };
        if superseded() {
            return None;
        }
        let song = match parse(path) {
            Ok(font) => BankPayload {
                font,
                presets: presets.clone(),
            },
            Err(e) => return Some(Err(e)),
        };
        if superseded() {
            return None;
        }
        let keyboard = match parse(path) {
            Ok(font) => BankPayload { font, presets },
            Err(e) => return Some(Err(e)),
        };
        Some(Ok(LoadedBank {
            path: path.to_path_buf(),
            song,
            keyboard,
        }))
    }))
    .unwrap_or_else(|_| Some(Err(CORRUPT_BANK.to_string())))
}

#[cfg(test)]
pub fn load_bank(path: &Path) -> Result<LoadedBank, String> {
    load_bank_checked(path, &|| false).expect("nothing supersedes a direct load")
}

type Done = (u64, PathBuf, Result<LoadedBank, String>);
type LoadFn = dyn Fn(&Path, &dyn Fn() -> bool) -> Option<Result<LoadedBank, String>> + Send + Sync;

struct Worker {
    tx: Sender<(u64, PathBuf)>,
    rx: Receiver<Done>,
}

pub struct BankLoader {
    latest: Arc<AtomicU64>,
    load: Arc<LoadFn>,
    /// `None` once the worker is gone; the next request starts a new one.
    worker: Option<Worker>,
    /// Newest request whose result has not been delivered yet.
    pending: Option<PathBuf>,
    /// A request that could not even be sent; reported by the next `poll`.
    undelivered: Option<PathBuf>,
}

impl Default for BankLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl BankLoader {
    pub fn new() -> Self {
        Self::with_loader(load_bank_checked)
    }

    pub(crate) fn with_loader(
        load: impl Fn(&Path, &dyn Fn() -> bool) -> Option<Result<LoadedBank, String>>
        + Send
        + Sync
        + 'static,
    ) -> Self {
        Self {
            latest: Arc::new(AtomicU64::new(0)),
            load: Arc::new(load),
            worker: None,
            pending: None,
            undelivered: None,
        }
    }

    fn spawn_worker(&self) -> Option<Worker> {
        let (tx, req_rx) = channel::<(u64, PathBuf)>();
        let (done_tx, rx) = channel::<Done>();
        let latest = self.latest.clone();
        let load = self.load.clone();
        let spawned = std::thread::Builder::new()
            .name("bank-loader".into())
            .spawn(move || {
                while let Ok(mut req) = req_rx.recv() {
                    // Skip to the newest request already queued.
                    while let Ok(newer) = req_rx.try_recv() {
                        req = newer;
                    }
                    let (seq, path) = req;
                    let superseded = || seq != latest.load(Ordering::SeqCst);
                    if superseded() {
                        continue;
                    }
                    let Some(result) = load(&path, &superseded) else {
                        continue;
                    };
                    if superseded() {
                        continue;
                    }
                    if done_tx.send((seq, path, result)).is_err() {
                        break;
                    }
                }
            });
        match spawned {
            Ok(_) => Some(Worker { tx, rx }),
            Err(e) => {
                log::error!("Could not start the bank loader: {e}");
                None
            }
        }
    }

    /// Newest request wins; results of older requests are discarded.
    pub fn request(&mut self, path: PathBuf) {
        let seq = self.latest.fetch_add(1, Ordering::SeqCst) + 1;
        self.undelivered = None;
        self.pending = Some(path.clone());
        // A worker that died since the last request is replaced once.
        for _ in 0..2 {
            if self.worker.is_none() {
                self.worker = self.spawn_worker();
            }
            match &self.worker {
                Some(w) if w.tx.send((seq, path.clone())).is_ok() => return,
                _ => self.worker = None,
            }
        }
        self.undelivered = Some(path);
    }

    /// Drops whatever is loading (its result will never be delivered).
    pub fn cancel(&mut self) {
        self.latest.fetch_add(1, Ordering::SeqCst);
        self.pending = None;
        self.undelivered = None;
    }

    pub fn poll(&mut self) -> Option<(PathBuf, Result<LoadedBank, String>)> {
        if let Some(path) = self.undelivered.take() {
            self.pending = None;
            return Some((path, Err(WORKER_STOPPED.to_string())));
        }
        let worker = self.worker.as_ref()?;
        loop {
            match worker.rx.try_recv() {
                Ok((seq, path, result)) => {
                    if seq == self.latest.load(Ordering::SeqCst) {
                        self.pending = None;
                        return Some((path, result));
                    }
                }
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    self.worker = None;
                    let path = self.pending.take()?;
                    return Some((path, Err(WORKER_STOPPED.to_string())));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn sin_wave() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sin_wave.sf2")
    }

    fn wait(loader: &mut BankLoader) -> Option<(PathBuf, Result<LoadedBank, String>)> {
        let end = Instant::now() + Duration::from_secs(20);
        while Instant::now() < end {
            if let Some(r) = loader.poll() {
                return Some(r);
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        None
    }

    #[test]
    fn loader_sin_wave_ok() {
        let mut l = BankLoader::new();
        l.request(sin_wave());
        let (path, res) = wait(&mut l).expect("result");
        assert_eq!(path, sin_wave());
        let bank = res.ok().expect("loads");
        assert!(!bank.song.presets.is_empty());
    }

    #[test]
    fn loader_garbage_is_err() {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.sf2");
        std::fs::write(&bad, b"this is not a sound bank").unwrap();
        let mut l = BankLoader::new();
        l.request(bad.clone());
        let (path, res) = wait(&mut l).expect("result");
        assert_eq!(path, bad);
        assert!(res.is_err());
    }

    #[test]
    fn loader_newest_request_wins() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("a.sf2");
        std::fs::write(&a, b"garbage").unwrap();
        let b = sin_wave();
        let mut l = BankLoader::new();
        l.request(a);
        l.request(b.clone());
        let (path, res) = wait(&mut l).expect("result");
        assert_eq!(path, b);
        assert!(res.is_ok());
        std::thread::sleep(Duration::from_millis(100));
        assert!(l.poll().is_none(), "older request must not be delivered");
    }

    fn sf3_fixture() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sf3/test_piano.sf3")
    }

    #[test]
    fn bank_zero_only_sf3_loads() {
        let bank = load_bank(&sf3_fixture()).expect("loads");
        let expected: HashSet<(u16, u16)> = [(0, 0)].into_iter().collect();
        assert_eq!(*bank.song.presets, expected);
        assert_eq!(*bank.keyboard.presets, expected);
    }

    #[test]
    fn superseded_load_is_dropped_before_parsing() {
        let calls = std::cell::Cell::new(0);
        let out = load_bank_checked(&sin_wave(), &|| {
            calls.set(calls.get() + 1);
            calls.get() >= 2 // superseded after read_presets
        });
        assert!(out.is_none(), "stale work sends no result");
        assert_eq!(calls.get(), 2, "stops at the first check that fails");
        assert!(load_bank_checked(&sin_wave(), &|| false).is_some());
    }

    #[test]
    fn stale_request_gets_no_result_and_newest_does() {
        // The first request blocks until the second has been queued.
        let (gate_tx, gate_rx) = channel::<()>();
        let gate_rx = std::sync::Mutex::new(gate_rx);
        let mut l = BankLoader::with_loader(move |path, superseded| {
            if path.ends_with("first") {
                gate_rx.lock().unwrap().recv().ok();
            }
            if superseded() {
                return None;
            }
            Some(Err(path.display().to_string()))
        });
        l.request(PathBuf::from("first"));
        std::thread::sleep(Duration::from_millis(50));
        l.request(PathBuf::from("second"));
        gate_tx.send(()).unwrap();
        let (path, res) = wait(&mut l).expect("result");
        assert_eq!(path, PathBuf::from("second"));
        assert_eq!(res.err().as_deref(), Some("second"));
        std::thread::sleep(Duration::from_millis(100));
        assert!(l.poll().is_none());
    }

    #[test]
    fn dead_worker_reports_an_error_and_restarts() {
        let calls = Arc::new(AtomicU64::new(0));
        let seen = calls.clone();
        let mut l = BankLoader::with_loader(move |path, _| {
            if seen.fetch_add(1, Ordering::SeqCst) == 0 {
                panic!("worker killed");
            }
            Some(Err(path.display().to_string()))
        });
        l.request(PathBuf::from("a"));
        let (path, res) = wait(&mut l).expect("an error, not silence");
        assert_eq!(path, PathBuf::from("a"));
        assert_eq!(res.err().as_deref(), Some(WORKER_STOPPED));
        // The next request starts a fresh worker.
        l.request(PathBuf::from("b"));
        let (path, res) = wait(&mut l).expect("result");
        assert_eq!(path, PathBuf::from("b"));
        assert_eq!(res.err().as_deref(), Some("b"));
    }

    #[test]
    fn request_to_a_gone_worker_still_reports() {
        let mut l = BankLoader::with_loader(|_, _| panic!("worker killed"));
        l.request(PathBuf::from("a"));
        assert!(wait(&mut l).is_some_and(|(_, r)| r.is_err()));
        // Let the dead worker's channel close, then ask again.
        std::thread::sleep(Duration::from_millis(50));
        l.request(PathBuf::from("b"));
        let (path, res) = wait(&mut l).expect("an error, not silence");
        assert_eq!(path, PathBuf::from("b"));
        assert!(res.is_err());
    }

    #[test]
    fn corrupt_sample_data_is_an_error_not_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let bad = dir.path().join("bad.sf3");
        let mut bytes = std::fs::read(sf3_fixture()).unwrap();
        // The Ogg stream sits in the smpl chunk; wreck it past the first page header.
        let at = bytes.windows(4).position(|w| w == b"smpl").unwrap() + 8 + 60;
        bytes[at..at + 400].fill(0xFF);
        std::fs::write(&bad, bytes).unwrap();
        assert_eq!(load_bank(&bad).err().as_deref(), Some(CORRUPT_BANK));
    }
}
