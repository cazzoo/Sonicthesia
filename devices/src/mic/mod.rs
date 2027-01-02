//! Microphone input: a pure note detector and the audio capture that feeds it.

mod capture;
mod detector;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

pub use capture::{AudioCapture, AudioSink, AudioTap, MicSettings, MicStatus};
pub use detector::{
    DetectedNote, DetectorConfig, MonophonicDetector, NoteDetector, freq_to_midi, rms_db,
};
#[cfg(not(target_arch = "wasm32"))]
pub use native::{CpalCapture, ends_stream};

/// The capture this build records with.
#[cfg(not(target_arch = "wasm32"))]
pub use native::CpalCapture as SystemCapture;
#[cfg(target_arch = "wasm32")]
pub use web::WebCapture as SystemCapture;
