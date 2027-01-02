//! What runs where the sound is made: the desktop's audio callback and the browser's
//! AudioWorklet. No files, no clocks, and no threads beyond the one that frees old fonts
//! natively.

pub mod bank;
pub mod router;
pub mod swap;

#[cfg(feature = "engine")]
pub mod command;
#[cfg(feature = "engine")]
mod engine;
#[cfg(feature = "engine")]
pub mod host;

#[cfg(feature = "engine")]
pub use engine::{BankPayload, OxiEngine, SynthEvent};

/// The synth's volume before the bank's trim.
pub const BASE_GAIN: f32 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ReverbSetting {
    pub roomsize: f32,
    pub damp: f32,
    pub width: f32,
    pub level: f32,
}
