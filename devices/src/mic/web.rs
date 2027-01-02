//! Capture in a browser: `getUserMedia` and an AudioWorklet (`web.js`, and the page's
//! `mic-worklet.js`). Blocks arrive on the page's one thread, between frames.

use super::capture::{AudioCapture, AudioSink, AudioTap, tapped};
use std::{cell::RefCell, collections::HashMap, sync::Arc};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(module = "/src/mic/web.js")]
extern "C" {
    /// Starts asking for the microphone. Returns the capture's id.
    fn mic_open(device: Option<String>, on_block: &Closure<OnBlock>) -> u32;
    /// `""` while opening, `"ok"`, or why it did not open.
    fn mic_state(id: u32) -> String;
    fn mic_failed(id: u32) -> bool;
    fn mic_close(id: u32);
    fn mic_inputs() -> Vec<String>;
}

/// Mono samples and their sample rate.
type OnBlock = dyn FnMut(js_sys::Float32Array, f64);

thread_local! {
    // Kept here: a closure cannot be `Send`, and the capture must be.
    static CALLBACKS: RefCell<HashMap<u32, Closure<OnBlock>>> = RefCell::default();
}

#[derive(Default)]
pub struct WebCapture {
    id: Option<u32>,
    /// `start` was called and `poll_start` has not answered yet.
    pending: bool,
    tap: Option<Arc<AudioTap>>,
}

impl WebCapture {
    pub fn new() -> Self {
        Self::default()
    }

    /// A capture that also fans every block out to `tap`.
    pub fn with_tap(tap: Arc<AudioTap>) -> Self {
        Self {
            tap: Some(tap),
            ..Self::default()
        }
    }
}

impl Drop for WebCapture {
    fn drop(&mut self) {
        self.stop();
    }
}

impl AudioCapture for WebCapture {
    fn start(&mut self, device: Option<&str>, sink: AudioSink) -> Result<(), String> {
        self.stop();
        let mut sink = tapped(self.tap.clone(), sink);
        let mut samples = Vec::new();
        let on_block: Closure<OnBlock> =
            Closure::new(move |block: js_sys::Float32Array, rate: f64| {
                samples.resize(block.length() as usize, 0.0);
                block.copy_to(&mut samples);
                sink(&samples, rate as u32);
            });
        let id = mic_open(device.map(str::to_owned), &on_block);
        CALLBACKS.with_borrow_mut(|c| c.insert(id, on_block));
        self.id = Some(id);
        self.pending = true;
        Ok(())
    }

    fn poll_start(&mut self) -> Option<Result<(), String>> {
        // No time limit: the browser's question waits for the player.
        let id = self.id.filter(|_| self.pending)?;
        let state = mic_state(id);
        if state.is_empty() {
            return None;
        }
        self.pending = false;
        if state == "ok" {
            Some(Ok(()))
        } else {
            self.stop();
            Some(Err(state))
        }
    }

    fn failed(&self) -> bool {
        self.id.is_some_and(mic_failed)
    }

    /// Ends the tracks, so that the browser stops showing that it records.
    fn stop(&mut self) {
        self.pending = false;
        if let Some(id) = self.id.take() {
            mic_close(id);
            CALLBACKS.with_borrow_mut(|c| c.remove(&id));
        }
    }

    /// Empty until the player has allowed the microphone: the browser names none before.
    fn list_inputs(&self) -> Result<Vec<String>, String> {
        Ok(mic_inputs())
    }
}
