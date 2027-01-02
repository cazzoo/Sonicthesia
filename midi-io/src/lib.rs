use std::{error::Error, fmt};

#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(not(target_arch = "wasm32"))]
pub use native::{MidiInputConnection, MidiInputManager, MidiOutputConnection, MidiOutputManager};

/// Whether the keyboards can be reached. Natively they always can.
#[cfg(not(target_arch = "wasm32"))]
pub fn access() -> Access {
    Access::Ready
}

/// How long ago the message now being handed to an input callback arrived. Natively the
/// callback runs as it arrives.
#[cfg(not(target_arch = "wasm32"))]
pub fn message_age() -> std::time::Duration {
    std::time::Duration::ZERO
}
#[cfg(target_arch = "wasm32")]
mod web;
#[cfg(target_arch = "wasm32")]
pub use web::{
    MidiInputConnection, MidiInputManager, MidiOutputConnection, MidiOutputManager, access,
    message_age,
};

/// Whether the keyboards can be reached: a browser asks the player first, if it can at all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Ready,
    /// Not asked for, or not answered yet.
    Waiting,
    /// This browser has no Web MIDI.
    Unsupported,
    Denied,
}

/// An error that can occur during initialization (i.e., while
/// creating a `MidiInput` or `MidiOutput` object).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InitError;

impl Error for InitError {}

impl fmt::Display for InitError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        "MIDI support could not be initialized".fmt(f)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MidiOutputPort(String);

impl std::fmt::Display for MidiOutputPort {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct MidiInputPort(String);

impl std::fmt::Display for MidiInputPort {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

/// An error that can occur when sending MIDI messages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    InvalidData(&'static str),
    Other(&'static str),
}

impl Error for SendError {}

impl fmt::Display for SendError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match *self {
            SendError::InvalidData(msg) | SendError::Other(msg) => msg.fmt(f),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine without MIDI (a container, a server) has no client to create.
    #[test]
    fn connecting_without_midi_gives_no_connection() {
        let output = MidiOutputManager::connect_output(MidiOutputPort("no such port".into()));
        assert!(output.is_none());
        let port = MidiInputPort("no such port".into());
        assert!(MidiInputManager::connect_input(port, |_| {}).is_none());
    }
}
