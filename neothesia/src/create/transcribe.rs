//! Transcribe audio: the pure parts. Turning recorded or imported audio into an upload, the
//! cost, the take a result becomes, the job that survives a restart, and the page's state.

use community_proto::credits::{JobState, TranscribedNote};
use community_proto::wav;
use course_model::smf::{Hand, LessonNote};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Longest audio the server takes.
pub const MAX_SECS: f32 = 600.0;
/// Results open as 120 BPM: one second is two beats.
pub const IMPORT_BPM: f32 = 120.0;
/// Notes below this pitch go to the left hand.
pub const SPLIT_PITCH: u8 = 60;
pub const TOO_LONG: &str = "Trim to 10 minutes or less";
pub const REFUNDED: &str = "Your minutes were given back";

/// Resample linearly to 16 kHz and encode as WAV. Refuses audio over 10 minutes.
pub fn audio_to_upload(samples: &[f32], rate: u32) -> Result<Vec<u8>, String> {
    if rate == 0 || samples.is_empty() {
        return Err("There is no audio".to_string());
    }
    if samples.len() as f64 / rate as f64 > MAX_SECS as f64 {
        return Err(TOO_LONG.to_string());
    }
    Ok(wav::encode_16k_mono(&resample_linear(samples, rate, wav::SAMPLE_RATE)))
}

fn resample_linear(samples: &[f32], from: u32, to: u32) -> Vec<f32> {
    if from == to {
        return samples.to_vec();
    }
    let n = (samples.len() as u64 * to as u64 / from as u64) as usize;
    let step = from as f64 / to as f64;
    (0..n)
        .map(|i| {
            let pos = i as f64 * step;
            let i0 = pos.floor() as usize;
            let frac = (pos - i0 as f64) as f32;
            let a = samples[i0.min(samples.len() - 1)];
            let b = samples[(i0 + 1).min(samples.len() - 1)];
            a + (b - a) * frac
        })
        .collect()
}

/// Minutes billed: ceil(seconds / 60), at least 1 (the server's rule).
pub fn cost_minutes(secs: f32) -> u32 {
    ((secs.max(0.0) / 60.0).ceil() as u32).max(1)
}

/// A transcription as a new take: 120 BPM, 4/4, beats = seconds x 2, hands split at pitch 60.
pub fn notes_to_take(notes: &[TranscribedNote]) -> Vec<LessonNote> {
    let beats = IMPORT_BPM / 60.0;
    notes
        .iter()
        .map(|n| LessonNote {
            hand: if n.pitch < SPLIT_PITCH { Hand::Left } else { Hand::Right },
            pitch: n.pitch,
            start_beats: n.start_secs * beats,
            len_beats: ((n.end_secs - n.start_secs) * beats).max(0.0),
            velocity: n.velocity,
        })
        .collect()
}

/// The job waiting for its result, kept so a closed game can pick it up again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobFile {
    pub id: String,
    pub started_at: i64,
}

impl JobFile {
    fn path(dir: &Path) -> PathBuf {
        dir.join("transcription.ron")
    }

    pub fn save(&self, dir: &Path) {
        let Ok(text) = ron::ser::to_string(self) else { return };
        let _ = std::fs::create_dir_all(dir);
        let _ = super::store::write_atomic(&Self::path(dir), text.as_bytes());
    }

    pub fn load(dir: &Path) -> Option<JobFile> {
        ron::from_str(&std::fs::read_to_string(Self::path(dir)).ok()?).ok()
    }

    pub fn clear(dir: &Path) {
        let _ = std::fs::remove_file(Self::path(dir));
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TranscribeState {
    Idle,
    Recording,
    Ready { secs: f32, wav: Vec<u8> },
    Uploading,
    Queued(u32),
    Running(u8),
    Done,
    Failed(String),
}

impl TranscribeState {
    /// Waiting on the server: poll the job.
    pub fn in_flight(&self) -> bool {
        matches!(self, Self::Queued(_) | Self::Running(_))
    }

    pub fn start_recording(&mut self) {
        if matches!(self, Self::Idle | Self::Ready { .. } | Self::Failed(_) | Self::Done) {
            *self = Self::Recording;
        }
    }

    /// Recording stopped or a file was imported: `samples` at `rate`.
    pub fn set_audio(&mut self, samples: &[f32], rate: u32) {
        if self.in_flight() || matches!(self, Self::Uploading) {
            return;
        }
        *self = match audio_to_upload(samples, rate) {
            Ok(wav) => Self::Ready { secs: samples.len() as f32 / rate as f32, wav },
            Err(e) => Self::Failed(e),
        };
    }

    /// Transcribe pressed. Returns the WAV to send.
    pub fn begin_upload(&mut self) -> Option<Vec<u8>> {
        match std::mem::replace(self, Self::Uploading) {
            Self::Ready { wav, .. } => Some(wav),
            other => {
                *self = other;
                None
            }
        }
    }

    /// The server took the job.
    pub fn created(&mut self, position: u32) {
        if matches!(self, Self::Uploading) {
            *self = if position == 0 { Self::Running(0) } else { Self::Queued(position) };
        }
    }

    /// A poll answer. Returns true when the notes are ready (the caller opens them).
    pub fn job_state(&mut self, state: &JobState) -> bool {
        if !(self.in_flight() || matches!(self, Self::Uploading)) {
            return false;
        }
        match state {
            JobState::Queued { position } => *self = Self::Queued(*position),
            JobState::Running { percent } => *self = Self::Running((*percent).min(100)),
            JobState::Done { .. } => {
                *self = Self::Done;
                return true;
            }
            JobState::Failed { reason, refunded } => {
                *self = Self::Failed(failure_text(reason, *refunded));
            }
        }
        false
    }

    /// The request itself failed (no answer, an error code).
    pub fn failed(&mut self, message: String) {
        *self = Self::Failed(message);
    }

    pub fn reset(&mut self) {
        *self = Self::Idle;
    }
}

fn failure_text(reason: &str, refunded: bool) -> String {
    let reason = if reason == "cancelled" { "Cancelled" } else { reason };
    if refunded { format!("{reason}. {REFUNDED}") } else { reason.to_string() }
}

/// Why Transcribe is disabled, or `None` when it can run.
pub fn disabled_reason(state: &TranscribeState, balance_secs: i64) -> Option<String> {
    match state {
        TranscribeState::Ready { secs, .. } => {
            let cost = cost_minutes(*secs);
            let have = balance_secs.max(0) / 60;
            (have < cost as i64).then(|| format!("Needs {cost} min, you have {have}. Buy minutes first"))
        }
        _ => Some("Record or import audio first".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(pitch: u8, a: f32, b: f32) -> TranscribedNote {
        TranscribedNote { pitch, start_secs: a, end_secs: b, velocity: 77 }
    }

    #[test]
    fn audio_to_upload_resamples_and_limits() {
        let samples = vec![0.5f32; 48_000 * 3];
        let bytes = audio_to_upload(&samples, 48_000).unwrap();
        assert_eq!(wav::decode_16k_mono(&bytes).unwrap().len(), 16_000 * 3);
        let same = audio_to_upload(&vec![0.1; 16_000], 16_000).unwrap();
        assert_eq!(wav::decode_16k_mono(&same).unwrap().len(), 16_000);
        // Linear interpolation of a ramp stays a ramp.
        let ramp: Vec<f32> = (0..480).map(|i| i as f32 / 480.0).collect();
        let out = wav::decode_16k_mono(&audio_to_upload(&ramp, 48_000).unwrap()).unwrap();
        assert!(out.windows(2).all(|w| w[1] >= w[0]));
        assert_eq!(audio_to_upload(&vec![0.0; 16_000 * 601], 16_000), Err(TOO_LONG.to_string()));
        assert!(audio_to_upload(&vec![0.0; 16_000 * 600], 16_000).is_ok());
    }

    #[test]
    fn cost_minutes_rounds_up_min_1() {
        assert_eq!(cost_minutes(0.0), 1);
        assert_eq!(cost_minutes(1.0), 1);
        assert_eq!(cost_minutes(60.0), 1);
        assert_eq!(cost_minutes(60.5), 2);
        assert_eq!(cost_minutes(600.0), 10);
    }

    #[test]
    fn notes_to_take_mapping() {
        let take = notes_to_take(&[note(59, 0.5, 1.0), note(60, 1.0, 3.0)]);
        assert_eq!(take[0].hand, Hand::Left);
        assert_eq!(take[1].hand, Hand::Right);
        assert_eq!((take[0].start_beats, take[0].len_beats), (1.0, 1.0));
        assert_eq!((take[1].start_beats, take[1].len_beats), (2.0, 4.0));
        assert_eq!(take[1].velocity, 77);
    }

    #[test]
    fn transcribe_state_transitions() {
        let mut s = TranscribeState::Idle;
        assert_eq!(s.begin_upload(), None);
        s.start_recording();
        assert_eq!(s, TranscribeState::Recording);
        s.set_audio(&vec![0.2; 16_000 * 2], 16_000);
        assert!(matches!(s, TranscribeState::Ready { secs, .. } if (secs - 2.0).abs() < 1e-3));
        assert!(disabled_reason(&s, 0).is_some());
        assert!(disabled_reason(&s, 60).is_none());
        assert!(s.begin_upload().is_some());
        assert_eq!(s, TranscribeState::Uploading);
        s.created(2);
        assert_eq!(s, TranscribeState::Queued(2));
        assert!(!s.job_state(&JobState::Running { percent: 40 }));
        assert_eq!(s, TranscribeState::Running(40));
        assert!(s.job_state(&JobState::Done { notes: vec![] }));
        assert_eq!(s, TranscribeState::Done);

        let mut f = TranscribeState::Queued(1);
        f.job_state(&JobState::Failed { reason: "cancelled".into(), refunded: true });
        assert_eq!(f, TranscribeState::Failed(format!("Cancelled. {REFUNDED}")));
        f.reset();
        assert_eq!(f, TranscribeState::Idle);
        // Too long audio fails with its own message.
        let mut l = TranscribeState::Recording;
        l.set_audio(&vec![0.0; 16_000 * 700], 16_000);
        assert_eq!(l, TranscribeState::Failed(TOO_LONG.into()));
    }

    #[test]
    fn job_file_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(JobFile::load(dir.path()), None);
        let j = JobFile { id: "abc".into(), started_at: 5 };
        j.save(dir.path());
        assert_eq!(JobFile::load(dir.path()), Some(j));
        JobFile::clear(dir.path());
        assert_eq!(JobFile::load(dir.path()), None);
    }
}
