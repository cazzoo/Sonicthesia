//! No MIDI in the browser yet: nothing is listed and nothing connects.

use crate::{InitError, MidiInputPort, MidiOutputPort, SendError};

const UNAVAILABLE: &str = "MIDI is not available in the browser yet";

pub struct MidiOutputManager;

impl MidiOutputManager {
    pub fn new() -> Result<Self, InitError> {
        Err(InitError)
    }

    pub fn outputs(&self) -> Vec<MidiOutputPort> {
        Vec::new()
    }

    pub fn output_names(&self) -> Vec<String> {
        Vec::new()
    }

    pub fn connect_output(_port: MidiOutputPort) -> Option<MidiOutputConnection> {
        None
    }

    pub fn connect_output_index(_index: usize) -> Result<MidiOutputConnection, String> {
        Err(UNAVAILABLE.to_string())
    }
}

pub struct MidiInputManager;

impl MidiInputManager {
    pub fn new() -> Result<Self, InitError> {
        Err(InitError)
    }

    pub fn inputs(&self) -> Vec<MidiInputPort> {
        Vec::new()
    }

    pub fn input_names(&self) -> Vec<String> {
        Vec::new()
    }

    pub fn connect_input<F>(_port: MidiInputPort, _callback: F) -> Option<MidiInputConnection>
    where
        F: FnMut(&[u8]) + Send + 'static,
    {
        None
    }

    pub fn connect_input_raw<F>(
        _name: &str,
        _occurrence: usize,
        _callback: F,
    ) -> Result<MidiInputConnection, String>
    where
        F: FnMut(&[u8]) + Send + 'static,
    {
        Err(UNAVAILABLE.to_string())
    }
}

pub struct MidiInputConnection(());
pub struct MidiOutputConnection(());

impl MidiOutputConnection {
    pub fn send(&mut self, _message: &[u8]) -> Result<(), SendError> {
        Err(SendError::Other(UNAVAILABLE))
    }
}
