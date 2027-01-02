//! The browser's sound output: the synth runs in an AudioWorklet (`web/synth-worklet.js`
//! and the `synth-worklet` crate) and is told what to do in bytes.
//!
//! Banks are parsed there, never in the page: a bank payload here is only the name of a
//! parsed one.

use std::{
    cell::RefCell,
    collections::{BTreeMap, HashMap},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
    },
};

use synth_engine::command::{Command, Handle};
use wasm_bindgen::prelude::*;

use super::{AudioStream, Stream, SynthEvent};
use crate::sound::loader::{CORRUPT_BANK, LoadedBank, Reply};
use crate::sound::tone::ReverbSetting;

#[wasm_bindgen(module = "/src/output_manager/synth_backend/audio.js")]
extern "C" {
    #[wasm_bindgen(catch)]
    fn audio_start(on: &Closure<dyn FnMut(String, u32, String, f64)>) -> Result<(), JsValue>;
    fn audio_post(command: js_sys::Uint8Array);
    fn audio_load(ticket: u32, bank: js_sys::Uint8Array);
    fn audio_running() -> bool;
    fn audio_resume();
}

/// A bank the worklet has parsed, or is parsing. It is told when nothing names it any more.
struct Ticket {
    id: u32,
    path: PathBuf,
}

impl Drop for Ticket {
    fn drop(&mut self) {
        post(&Command::Discard { ticket: self.id });
    }
}

/// A loaded bank, as a synth connection is given it. The worklet has one font for both.
pub struct BankPayload {
    ticket: Arc<Ticket>,
}

/// What an engine was last told, to tell a new instance of the module again.
#[derive(Default)]
struct Engine {
    failed: Arc<AtomicBool>,
    gain: Option<f32>,
    tone: Option<(ReverbSetting, [f64; 128], f32)>,
    default: Option<PathBuf>,
    chosen: Option<PathBuf>,
    preset: (u16, u16),
}

#[derive(Default)]
struct Page {
    next_ticket: u32,
    next_engine: u8,
    engines: BTreeMap<u8, Engine>,
    /// Banks the worklet has not answered about.
    pending: HashMap<u32, (Reply, PathBuf)>,
}

impl Page {
    fn ticket(&mut self) -> u32 {
        self.next_ticket = self.next_ticket.wrapping_add(1);
        self.next_ticket
    }

    fn fail_all(&self) {
        for engine in self.engines.values() {
            engine.failed.store(true, Ordering::Relaxed);
        }
    }
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
    static LISTENER: Closure<dyn FnMut(String, u32, String, f64)> =
        Closure::new(|kind: String, ticket, text: String, ms| heard(&kind, ticket, &text, ms));
}

fn post(command: &Command) {
    let mut bytes = Vec::with_capacity(16);
    command.encode(&mut bytes);
    audio_post(js_sys::Uint8Array::from(bytes.as_slice()));
}

fn send(engine: u8, event: synth_engine::SynthEvent<Handle>) {
    post(&Command::Event { engine, event });
}

/// Hands the bank at `path` to the worklet.
fn load(ticket: u32, path: &Path) -> Result<(), String> {
    let bytes = platform::fs::read(path).map_err(|e| e.to_string())?;
    audio_load(ticket, js_sys::Uint8Array::from(bytes.as_slice()));
    Ok(())
}

/// Starts loading a bank; the worklet's answer completes the request.
pub fn load_bank(path: &Path, superseded: &dyn Fn() -> bool, reply: Reply) {
    if superseded() {
        return;
    }
    // What is plainly not a bank is refused here, without interrupting the sound.
    if let Err(e) = crate::sound::bank::read_presets(path) {
        reply.send(Err(e));
        return;
    }
    let ticket = PAGE.with_borrow_mut(Page::ticket);
    match load(ticket, path) {
        Ok(()) => {
            PAGE.with_borrow_mut(|p| p.pending.insert(ticket, (reply, path.to_path_buf())));
        }
        Err(e) => reply.send(Err(e)),
    }
}

/// What the worklet says.
fn heard(kind: &str, ticket: u32, text: &str, ms: f64) {
    let pending = PAGE.with_borrow_mut(|p| p.pending.remove(&ticket));
    match kind {
        "loaded" => {
            let Some((reply, path)) = pending else { return };
            log::info!("Sound bank {path:?} loaded in {ms:.0} ms on the audio thread");
            let ticket = Arc::new(Ticket {
                id: ticket,
                path: path.clone(),
            });
            let payload = || BankPayload {
                ticket: ticket.clone(),
            };
            reply.send(Ok(LoadedBank {
                path,
                song: payload(),
                keyboard: payload(),
            }));
        }
        "error" => {
            if let Some((reply, _)) = pending {
                reply.send(Err(text.to_string()));
            }
        }
        "trap" => {
            log::error!("the synth module stopped: {text}");
            match pending {
                // Loading a bank trapped it: set the new instance up as before, and
                // report the bank.
                Some((reply, _)) => {
                    restore();
                    reply.send(Err(CORRUPT_BANK.to_string()));
                }
                // The app rebuilds the output, as after a lost device.
                None => PAGE.with_borrow(Page::fail_all),
            }
        }
        "failed" => {
            log::error!("the sound output stopped");
            PAGE.with_borrow(Page::fail_all);
        }
        _ => {}
    }
}

/// Tells a new instance of the synth module what the old one knew.
fn restore() {
    PAGE.with_borrow_mut(|page| {
        let mut loaded: HashMap<PathBuf, u32> = HashMap::new();
        let ids: Vec<u8> = page.engines.keys().copied().collect();
        for id in ids {
            post(&Command::Open { engine: id });
            let wanted = [&page.engines[&id].default, &page.engines[&id].chosen];
            let wanted = wanted.map(Clone::clone);
            let mut handles = [None, None];
            for (path, handle) in wanted.into_iter().zip(&mut handles) {
                let Some(path) = path else { continue };
                let ticket = match loaded.get(&path) {
                    Some(&ticket) => ticket,
                    None => {
                        let ticket = page.ticket();
                        if let Err(e) = load(ticket, &path) {
                            log::error!("Could not load {path:?} again: {e}");
                            continue;
                        }
                        loaded.insert(path, ticket);
                        ticket
                    }
                };
                *handle = Some(Box::new(Handle { ticket }));
            }
            let engine = &page.engines[&id];
            let [default, chosen] = handles;
            if let Some(gain) = engine.gain {
                send(id, synth_engine::SynthEvent::SetGain(gain));
            }
            if let Some((reverb, tuning, trim)) = engine.tone {
                let tuning = Box::new(tuning);
                send(
                    id,
                    synth_engine::SynthEvent::SetTone {
                        reverb,
                        tuning,
                        trim,
                    },
                );
            }
            if let Some(default) = default {
                send(id, synth_engine::SynthEvent::SetDefaultBank(default));
            }
            send(
                id,
                synth_engine::SynthEvent::SwapBank(chosen, engine.preset),
            );
        }
        for ticket in loaded.into_values() {
            post(&Command::Discard { ticket });
        }
    });
}

struct WebStream {
    engine: u8,
    rx: Receiver<SynthEvent>,
}

impl Engine {
    fn remember(&mut self, event: &SynthEvent) {
        match event {
            SynthEvent::SetGain(gain) => self.gain = Some(*gain),
            SynthEvent::SetDefaultBank(bank) => self.default = Some(bank.ticket.path.clone()),
            SynthEvent::SwapBank(bank, preset) => {
                self.chosen = bank.as_ref().map(|b| b.ticket.path.clone());
                self.preset = *preset;
            }
            SynthEvent::SelectPreset(bank, program) => self.preset = (*bank, *program),
            SynthEvent::SetTone {
                reverb,
                tuning,
                trim,
            } => self.tone = Some((*reverb, **tuning, *trim)),
            _ => {}
        }
    }
}

impl AudioStream for WebStream {
    fn flush(&self) {
        while let Ok(event) = self.rx.try_recv() {
            // Before the first touch the browser plays nothing: a note asked for now
            // would be heard later, out of time.
            if matches!(event, SynthEvent::Midi(oxisynth::MidiEvent::NoteOn { .. }))
                && !audio_running()
            {
                audio_resume();
                continue;
            }
            PAGE.with_borrow_mut(|page| {
                if let Some(engine) = page.engines.get_mut(&self.engine) {
                    engine.remember(&event);
                }
            });
            // Held until the command is on its way: a ticket that drops says "discard".
            let mut tickets = Vec::new();
            let event = event.map_bank(|bank| {
                let handle = Handle {
                    ticket: bank.ticket.id,
                };
                tickets.push(bank.ticket);
                Some(handle)
            });
            if let Some(event) = event {
                send(self.engine, event);
            }
        }
    }
}

impl Drop for WebStream {
    fn drop(&mut self) {
        PAGE.with_borrow_mut(|page| page.engines.remove(&self.engine));
        post(&Command::Close {
            engine: self.engine,
        });
    }
}

/// A new synth in the worklet, playing on the browser's default output.
pub fn open_default(rx: Receiver<SynthEvent>, failed: Arc<AtomicBool>) -> Result<Stream, String> {
    LISTENER.with(|on| audio_start(on)).map_err(|e| {
        e.dyn_ref::<js_sys::Error>()
            .map_or_else(|| format!("{e:?}"), |e| String::from(e.message()))
    })?;
    let engine = PAGE.with_borrow_mut(|page| {
        page.next_engine = page.next_engine.wrapping_add(1);
        let engine = Engine {
            failed,
            ..Engine::default()
        };
        page.engines.insert(page.next_engine, engine);
        page.next_engine
    });
    post(&Command::Open { engine });
    Ok(Box::new(WebStream { engine, rx }))
}
