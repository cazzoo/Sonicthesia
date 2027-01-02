//! Microphone input: a pure note detector and the audio capture that feeds it.

mod capture;
mod detector;

pub use capture::{
    AudioCapture, AudioSink, AudioTap, CpalCapture, MicSettings, MicStatus, ends_stream,
};
pub use detector::{
    DetectedNote, DetectorConfig, MonophonicDetector, NoteDetector, freq_to_midi, rms_db,
};
