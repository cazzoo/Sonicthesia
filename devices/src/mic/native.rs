//! Capture through the desktop's audio host, with `cpal`.

use super::capture::{AudioCapture, AudioSink, AudioTap, tapped};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use platform::time::{Duration, Instant};
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender, TryRecvError, channel},
    },
    thread::JoinHandle,
};

/// How long `CpalCapture` waits for the capture thread to open the stream.
const START_TIMEOUT: Duration = Duration::from_secs(5);

/// A capture thread that has not reported yet.
struct Pending {
    stop: Sender<()>,
    thread: JoinHandle<()>,
    ready: Receiver<Result<(), String>>,
    since: Instant,
}

/// Whether a stream error leaves the stream dead. An under- or overrun is only a glitch, and
/// ALSA's "spuriously returned" poll goes on as before.
pub fn ends_stream(err: &cpal::StreamError) -> bool {
    match err {
        cpal::StreamError::BufferUnderrun => false,
        cpal::StreamError::BackendSpecific { err } => !err.description.contains("spuriously"),
        _ => true,
    }
}

/// Capture through the platform's audio host. The stream lives on its own thread because
/// `cpal::Stream` is not `Send` everywhere; opening happens there too, so `start` never
/// blocks the caller.
#[derive(Default)]
pub struct CpalCapture {
    pending: Option<Pending>,
    running: Option<(Sender<()>, JoinHandle<()>)>,
    tap: Option<Arc<AudioTap>>,
    /// Set by the latest stream's error callback.
    failed: Arc<AtomicBool>,
}

impl CpalCapture {
    pub fn new() -> Self {
        Self::default()
    }

    /// A capture that also fans every block out to `tap`.
    pub fn with_tap(tap: Arc<AudioTap>) -> Self {
        Self {
            pending: None,
            running: None,
            tap: Some(tap),
            failed: Arc::default(),
        }
    }
}

impl Drop for CpalCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

impl AudioCapture for CpalCapture {
    fn start(&mut self, device: Option<&str>, sink: AudioSink) -> Result<(), String> {
        self.stop();
        let sink = tapped(self.tap.clone(), sink);
        let device = device.map(str::to_owned);
        // A new flag per stream: an old one dying late says nothing about this one.
        self.failed = Arc::default();
        let failed = self.failed.clone();
        let (stop_tx, stop_rx) = channel::<()>();
        let (ready_tx, ready_rx) = channel::<Result<(), String>>();
        let thread = std::thread::Builder::new() // native only: fails cleanly in a browser
            .name("mic-capture".into())
            .spawn(move || match open_stream(device.as_deref(), sink, failed) {
                Ok(stream) => {
                    let _ = ready_tx.send(Ok(()));
                    // Hold the stream until asked to stop (or the owner is dropped).
                    let _ = stop_rx.recv();
                    drop(stream);
                }
                Err(e) => {
                    let _ = ready_tx.send(Err(e));
                }
            })
            .map_err(|e| format!("cannot start capture thread: {e}"))?;
        self.pending = Some(Pending {
            stop: stop_tx,
            thread,
            ready: ready_rx,
            since: Instant::now(),
        });
        Ok(())
    }

    fn poll_start(&mut self) -> Option<Result<(), String>> {
        let p = self.pending.as_ref()?;
        match p.ready.try_recv() {
            Ok(Ok(())) => {
                let p = self.pending.take()?;
                self.running = Some((p.stop, p.thread));
                Some(Ok(()))
            }
            Ok(Err(e)) => {
                let p = self.pending.take()?;
                let _ = p.thread.join();
                Some(Err(e))
            }
            Err(TryRecvError::Empty) if p.since.elapsed() < START_TIMEOUT => None,
            Err(TryRecvError::Empty) => {
                // Dropping the sender lets the thread exit by itself if it ever gets that far.
                self.pending = None;
                Some(Err("timed out opening the audio input".into()))
            }
            Err(TryRecvError::Disconnected) => {
                self.pending = None;
                Some(Err("the capture thread ended unexpectedly".into()))
            }
        }
    }

    fn failed(&self) -> bool {
        self.failed.load(Ordering::Relaxed)
    }

    fn stop(&mut self) {
        // A still-opening thread is detached: it sees the stop request and closes by itself.
        if let Some(p) = self.pending.take() {
            let _ = p.stop.send(());
        }
        if let Some((stop, thread)) = self.running.take() {
            let _ = stop.send(());
            let _ = thread.join();
        }
    }

    fn list_inputs(&self) -> Result<Vec<String>, String> {
        let host = cpal::default_host();
        let devices = host.input_devices().map_err(|e| e.to_string())?;
        Ok(devices
            .filter_map(|d| d.description().ok().map(|d| d.name().to_string()))
            .collect())
    }
}

fn open_stream(
    name: Option<&str>,
    mut sink: AudioSink,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    use cpal::Sample;
    let host = cpal::default_host();
    let device = match name {
        Some(name) => host
            .input_devices()
            .map_err(|e| e.to_string())?
            .find(|d| d.description().is_ok_and(|d| d.name() == name))
            .ok_or_else(|| format!("input device '{name}' not found"))?,
        None => host
            .default_input_device()
            .ok_or_else(|| "no audio input device".to_string())?,
    };
    let supported = device.default_input_config().map_err(|e| e.to_string())?;
    let format = supported.sample_format();
    let config: cpal::StreamConfig = supported.into();
    let channels = config.channels.max(1) as usize;
    let rate = config.sample_rate;

    macro_rules! build {
        ($t:ty) => {{
            let mut mono: Vec<f32> = Vec::new();
            let failed = failed.clone();
            device.build_input_stream(
                &config,
                move |data: &[$t], _: &cpal::InputCallbackInfo| {
                    mono.clear();
                    mono.extend(data.chunks(channels).map(|frame| {
                        let sum: f32 = frame.iter().map(|&s| s.to_sample::<f32>()).sum();
                        sum / frame.len() as f32
                    }));
                    sink(&mono, rate);
                },
                move |err| {
                    // A dead device can report the same error without end: log it once.
                    if ends_stream(&err) && !failed.swap(true, Ordering::Relaxed) {
                        log::error!("microphone stream error: {err}");
                    }
                },
                None,
            )
        }};
    }
    let stream = match format {
        cpal::SampleFormat::F32 => build!(f32),
        cpal::SampleFormat::I16 => build!(i16),
        cpal::SampleFormat::U16 => build!(u16),
        cpal::SampleFormat::I32 => build!(i32),
        cpal::SampleFormat::I8 => build!(i8),
        cpal::SampleFormat::U8 => build!(u8),
        cpal::SampleFormat::F64 => build!(f64),
        other => return Err(format!("unsupported sample format {other}")),
    }
    .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;
    Ok(stream)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_errors_that_kill_the_stream_end_it() {
        use cpal::{BackendSpecificError, StreamError};
        let backend = |d: &str| StreamError::BackendSpecific {
            err: BackendSpecificError {
                description: d.into(),
            },
        };
        assert!(!ends_stream(&StreamError::BufferUnderrun));
        assert!(!ends_stream(&backend("`alsa::poll()` spuriously returned")));
        assert!(ends_stream(&StreamError::DeviceNotAvailable));
        assert!(ends_stream(&StreamError::StreamInvalidated));
        assert!(ends_stream(&backend("`alsa::poll()` returned POLLERR")));
    }

    #[test]
    fn cpal_capture_fails_gracefully_without_device() {
        // Containers and CI have no audio input: this must be an Err, never a panic.
        let mut c = CpalCapture::new();
        assert!(
            c.start(Some("definitely not a device"), Box::new(|_, _| {}))
                .is_ok()
        );
        let t0 = Instant::now();
        let r = loop {
            if let Some(r) = c.poll_start() {
                break r;
            }
            assert!(t0.elapsed() < Duration::from_secs(10), "never finished");
            std::thread::sleep(Duration::from_millis(5));
        };
        assert!(r.is_err());
        c.stop();
        let _ = c.list_inputs();
    }
}
