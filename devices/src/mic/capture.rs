//! Audio capture for the microphone device. The `AudioCapture` trait keeps the device
//! manager testable without an audio stack; [`SystemCapture`](super::SystemCapture) is the
//! real implementation: `cpal` natively, the browser's `getUserMedia` on the web.

use std::sync::{
    Arc, Mutex, TryLockError,
    atomic::{AtomicUsize, Ordering},
    mpsc::{SyncSender, TrySendError},
};

/// Receives mono samples and the sample rate they were captured at.
pub type AudioSink = Box<dyn FnMut(&[f32], u32) + Send>;

/// Where the tap sends blocks: mono samples and their sample rate.
pub type TapSender = SyncSender<(Vec<f32>, u32)>;

/// A raw-sample tap: the capture callback copies each block of mono samples (and the sample rate)
/// to an optional bounded channel. It never blocks the audio thread: a busy lock or a full
/// channel drops the block and counts it.
#[derive(Default)]
pub struct AudioTap {
    tx: Mutex<Option<TapSender>>,
    dropped: AtomicUsize,
}

impl AudioTap {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Start sending blocks to `tx`.
    pub fn attach(&self, tx: TapSender) {
        *self.tx.lock().unwrap_or_else(|e| e.into_inner()) = Some(tx);
    }

    /// Stop sending.
    pub fn detach(&self) {
        *self.tx.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }

    /// Blocks dropped so far (full channel or busy lock).
    pub fn dropped(&self) -> usize {
        self.dropped.load(Ordering::Relaxed)
    }

    /// Called from the audio thread.
    pub fn offer(&self, samples: &[f32], rate: u32) {
        let guard = match self.tx.try_lock() {
            Ok(g) => g,
            Err(TryLockError::Poisoned(e)) => e.into_inner(),
            Err(TryLockError::WouldBlock) => {
                self.dropped.fetch_add(1, Ordering::Relaxed);
                return;
            }
        };
        if let Some(tx) = guard.as_ref() {
            match tx.try_send((samples.to_vec(), rate)) {
                Ok(()) => {}
                Err(TrySendError::Full(_)) => {
                    self.dropped.fetch_add(1, Ordering::Relaxed);
                }
                // The receiver is gone: nobody listens any more.
                Err(TrySendError::Disconnected(_)) => {}
            }
        }
    }
}

/// `sink`, with every block copied to `tap` first.
pub(super) fn tapped(tap: Option<Arc<AudioTap>>, mut sink: AudioSink) -> AudioSink {
    let Some(tap) = tap else { return sink };
    Box::new(move |samples, rate| {
        tap.offer(samples, rate);
        sink(samples, rate);
    })
}

#[derive(Debug, Clone, PartialEq)]
pub struct MicSettings {
    /// Input device name; `None` = system default.
    pub input_device: Option<String>,
    /// Calibrated round-trip delay, applied by the game when scoring.
    pub latency_ms: f32,
    /// Calibrated background level in dBFS.
    pub noise_floor_db: f32,
    /// -12..=12 dB added to the detection threshold (positive = needs louder notes).
    pub sensitivity_db: f32,
}

impl Default for MicSettings {
    fn default() -> Self {
        Self {
            input_device: None,
            latency_ms: 0.0,
            noise_floor_db: -60.0,
            sensitivity_db: 0.0,
        }
    }
}

impl MicSettings {
    /// Level a note must exceed to register: noise floor + 12 dB + `sensitivity_db`.
    pub fn threshold_db(&self) -> f32 {
        self.noise_floor_db + 12.0 + self.sensitivity_db
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MicStatus {
    Off,
    /// The capture is being opened (it can block on a permission prompt).
    Starting,
    Running,
    Unavailable(String),
}

pub trait AudioCapture: Send {
    /// Begins capturing from `device` (`None` = default input). `sink` is called from the
    /// audio thread with mono samples and their sample rate. Must not block: opening may
    /// finish later, see `poll_start`.
    fn start(&mut self, device: Option<&str>, sink: AudioSink) -> Result<(), String>;
    /// Result of the latest `start`: `None` while it is still opening.
    fn poll_start(&mut self) -> Option<Result<(), String>> {
        Some(Ok(()))
    }
    /// The running capture broke (the device was unplugged) and will deliver nothing more.
    fn failed(&self) -> bool {
        false
    }
    fn stop(&mut self);
    fn list_inputs(&self) -> Result<Vec<String>, String>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use platform::time::{Duration, Instant};

    #[test]
    fn threshold_follows_floor_and_sensitivity() {
        let mut s = MicSettings::default();
        assert_eq!(s.threshold_db(), -48.0);
        s.sensitivity_db = 12.0;
        assert_eq!(s.threshold_db(), -36.0);
        s.sensitivity_db = -12.0;
        assert_eq!(s.threshold_db(), -60.0);
    }

    #[test]
    fn mic_tap_never_blocks() {
        let tap = AudioTap::new();
        // No listener: nothing happens.
        tap.offer(&[0.1; 8], 48_000);
        let (tx, rx) = std::sync::mpsc::sync_channel(2);
        tap.attach(tx);
        let t0 = Instant::now();
        for _ in 0..10 {
            tap.offer(&[0.2; 480], 48_000);
        }
        assert!(t0.elapsed() < Duration::from_millis(500));
        assert_eq!(tap.dropped(), 8, "the full channel drops the rest");
        assert_eq!(rx.try_recv().unwrap().1, 48_000);
        // A busy lock drops too, without waiting.
        let held = tap.tx.lock().unwrap();
        tap.offer(&[0.3; 4], 48_000);
        drop(held);
        assert_eq!(tap.dropped(), 9);
        tap.detach();
        tap.offer(&[0.3; 4], 48_000);
        assert_eq!(tap.dropped(), 9);
    }
}
