//! Ports through Web MIDI (`web.js`). A connection is a number here: the browser's objects
//! stay on the JavaScript side.

use std::{
    cell::{Cell, RefCell},
    collections::HashMap,
    time::Duration,
};

use wasm_bindgen::prelude::*;

use crate::{Access, InitError, MidiInputPort, MidiOutputPort, SendError};

#[wasm_bindgen(module = "/src/web.js")]
extern "C" {
    fn midi_arm();
    fn midi_state() -> String;
    fn midi_input_names() -> Vec<String>;
    fn midi_output_names() -> Vec<String>;
    fn midi_open_input(name: &str, occurrence: u32, callback: &Closure<Callback>) -> u32;
    fn midi_open_output(index: u32) -> u32;
    fn midi_send(id: u32, bytes: &[u8]) -> String;
    fn midi_close(id: u32);
}

type Callback = dyn FnMut(js_sys::Uint8Array, f64);

thread_local! {
    static CALLBACKS: RefCell<HashMap<u32, Closure<Callback>>> = RefCell::default();
    static AGE_MS: Cell<f64> = const { Cell::new(0.0) };
}

pub fn access() -> Access {
    match midi_state().as_str() {
        "ready" => Access::Ready,
        "denied" => Access::Denied,
        "unsupported" => Access::Unsupported,
        _ => Access::Waiting,
    }
}

/// How long ago the message now being handed to an input callback arrived.
pub fn message_age() -> Duration {
    Duration::from_secs_f64(AGE_MS.get() / 1000.0)
}

pub struct MidiOutputManager;

impl MidiOutputManager {
    pub fn new() -> Result<Self, InitError> {
        midi_arm();
        Ok(Self)
    }

    pub fn outputs(&self) -> Vec<MidiOutputPort> {
        midi_output_names()
            .into_iter()
            .map(MidiOutputPort)
            .collect()
    }

    pub fn output_names(&self) -> Vec<String> {
        midi_output_names()
    }

    pub fn connect_output(port: MidiOutputPort) -> Option<MidiOutputConnection> {
        let index = midi_output_names().iter().position(|n| *n == port.0)?;
        Self::connect_output_index(index).ok()
    }

    pub fn connect_output_index(index: usize) -> Result<MidiOutputConnection, String> {
        u32::try_from(index)
            .ok()
            .map(midi_open_output)
            .filter(|&id| id != 0)
            .map(MidiOutputConnection)
            .ok_or_else(|| format!("output port #{index} not found"))
    }
}

pub struct MidiInputManager;

impl MidiInputManager {
    /// Also sets up the asking for access, which the browser ties to a touch or a key.
    pub fn new() -> Result<Self, InitError> {
        midi_arm();
        Ok(Self)
    }

    pub fn inputs(&self) -> Vec<MidiInputPort> {
        midi_input_names().into_iter().map(MidiInputPort).collect()
    }

    pub fn input_names(&self) -> Vec<String> {
        midi_input_names()
    }

    pub fn connect_input<F>(port: MidiInputPort, callback: F) -> Option<MidiInputConnection>
    where
        F: FnMut(&[u8]) + Send + 'static,
    {
        Self::connect_input_raw(&port.0, 0, callback).ok()
    }

    pub fn connect_input_raw<F>(
        name: &str,
        occurrence: usize,
        mut callback: F,
    ) -> Result<MidiInputConnection, String>
    where
        F: FnMut(&[u8]) + Send + 'static,
    {
        let closure: Closure<Callback> =
            Closure::new(move |data: js_sys::Uint8Array, age_ms: f64| {
                AGE_MS.set(age_ms);
                callback(&data.to_vec());
                AGE_MS.set(0.0);
            });
        let id = u32::try_from(occurrence)
            .map(|occurrence| midi_open_input(name, occurrence, &closure))
            .unwrap_or(0);
        if id == 0 {
            return Err(format!("port not found: {name} (#{occurrence})"));
        }
        CALLBACKS.with_borrow_mut(|c| c.insert(id, closure));
        Ok(MidiInputConnection(id))
    }
}

pub struct MidiInputConnection(u32);

impl Drop for MidiInputConnection {
    fn drop(&mut self) {
        midi_close(self.0);
        CALLBACKS.with_borrow_mut(|c| c.remove(&self.0));
    }
}

pub struct MidiOutputConnection(u32);

impl MidiOutputConnection {
    pub fn send(&mut self, message: &[u8]) -> Result<(), SendError> {
        let error = midi_send(self.0, message);
        if error.is_empty() {
            return Ok(());
        }
        log::debug!("MIDI send: {error}");
        Err(SendError::Other(
            "the browser did not send the MIDI message",
        ))
    }
}

impl Drop for MidiOutputConnection {
    fn drop(&mut self) {
        midi_close(self.0);
    }
}
