//! The synth output, as the rest of the app sees it. Where the sound is made differs: a
//! `cpal` stream natively, an AudioWorklet in a browser.

#[cfg_attr(target_arch = "wasm32", path = "synth_backend/web.rs")]
#[cfg_attr(not(target_arch = "wasm32"), path = "synth_backend/native.rs")]
mod device;

use std::{
    cell::RefCell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender},
    },
};

use crate::output_manager::OutputDescriptor;
use crate::sound::tone::ReverbSetting;

use midi_file::midly::{self, num::u4};

use device::open_default;
pub use device::*;

/// What a playing stream owes the connection.
pub trait AudioStream {
    /// Events were just sent: a stream that does not wait on the channel takes them now.
    fn flush(&self) {}
}

impl AudioStream for () {}

/// A playing stream; dropping it stops the sound.
pub type Stream = Box<dyn AudioStream>;

/// Opens a stream that plays what arrives on the receiver and sets the flag if it dies.
type Opener = Rc<dyn Fn(Receiver<SynthEvent>, Arc<AtomicBool>) -> Result<Stream, String>>;

pub struct SynthBackend {
    opener: Opener,
}

impl SynthBackend {
    pub fn new() -> Self {
        Self::with_opener(Rc::new(open_default))
    }

    pub fn with_opener(opener: Opener) -> Self {
        Self { opener }
    }

    pub fn new_output_connection(&self) -> Result<SynthOutputConnection, String> {
        let connection = SynthOutputConnection {
            link: Default::default(),
        };
        connection.reopen(self)?;
        Ok(connection)
    }

    pub fn get_outputs(&self) -> Vec<OutputDescriptor> {
        vec![OutputDescriptor::Synth(None)]
    }
}

pub type SynthEvent = synth_engine::SynthEvent<BankPayload>;

/// What a connection and its clones share, so a rebuilt stream reaches all of them.
#[derive(Default)]
struct Link {
    stream: Option<Stream>,
    /// `None` while there is no stream: events are dropped, not queued.
    tx: Option<Sender<SynthEvent>>,
    failed: Arc<AtomicBool>,
    /// The last volume asked for, which a new stream starts with.
    gain: Option<f32>,
}

#[derive(Clone)]
pub struct SynthOutputConnection {
    link: Rc<RefCell<Link>>,
}

impl SynthOutputConnection {
    /// Drops the stream, if any, and opens a new one on the default device.
    pub fn reopen(&self, backend: &SynthBackend) -> Result<(), String> {
        self.close();
        let (tx, rx) = std::sync::mpsc::channel::<SynthEvent>();
        let failed = Arc::new(AtomicBool::new(false));
        let stream = (backend.opener)(rx, failed.clone())?;
        let mut link = self.link.borrow_mut();
        if let Some(gain) = link.gain {
            tx.send(SynthEvent::SetGain(gain)).ok();
        }
        link.stream = Some(stream);
        link.tx = Some(tx);
        link.failed = failed;
        if let Some(stream) = &link.stream {
            stream.flush();
        }
        Ok(())
    }

    pub fn close(&self) {
        let stream = {
            let mut link = self.link.borrow_mut();
            link.tx = None;
            link.failed = Default::default();
            link.stream.take()
        };
        drop(stream);
    }

    /// The stream died (the device went away) and needs to be opened again.
    pub fn failed(&self) -> bool {
        self.link.borrow().failed.load(Ordering::Relaxed)
    }

    fn send(&self, event: SynthEvent) {
        let link = self.link.borrow();
        if let Some(tx) = &link.tx
            && !link.failed.load(Ordering::Relaxed)
        {
            tx.send(event).ok();
            if let Some(stream) = &link.stream {
                stream.flush();
            }
        }
    }

    pub fn midi_event(&self, channel: u4, msg: midly::MidiMessage) {
        let event = libmidi_to_oxisynth_event(channel, msg);
        self.send(SynthEvent::Midi(event));
    }

    pub fn set_gain(&self, gain: f32) {
        self.link.borrow_mut().gain = Some(gain);
        self.send(SynthEvent::SetGain(gain));
    }

    pub fn set_default_bank(&self, bank: BankPayload) {
        self.send(SynthEvent::SetDefaultBank(Box::new(bank)));
    }

    pub fn swap_bank(&self, bank: Option<BankPayload>, preset: (u16, u16)) {
        self.send(SynthEvent::SwapBank(bank.map(Box::new), preset));
    }

    pub fn select_preset(&self, preset: (u16, u16)) {
        self.send(SynthEvent::SelectPreset(preset.0, preset.1));
    }

    pub fn start_preview(&self, bank: Option<BankPayload>, preset: (u16, u16)) {
        self.send(SynthEvent::PreviewStart(bank.map(Box::new), preset));
    }

    pub fn end_preview(&self) {
        self.send(SynthEvent::PreviewEnd);
    }

    pub fn set_tone(&self, reverb: ReverbSetting, tuning: [f64; 128], trim: f32) {
        self.send(SynthEvent::SetTone {
            reverb,
            tuning: Box::new(tuning),
            trim,
        });
    }

    pub fn stop_all(&self) {
        for channel in 0..16 {
            self.send(SynthEvent::Midi(oxisynth::MidiEvent::AllNotesOff {
                channel,
            }));
            self.send(SynthEvent::Midi(oxisynth::MidiEvent::AllSoundOff {
                channel,
            }));
        }
    }
}

fn libmidi_to_oxisynth_event(channel: u4, message: midly::MidiMessage) -> oxisynth::MidiEvent {
    let channel = channel.as_int();
    match message {
        midly::MidiMessage::NoteOff { key, .. } => oxisynth::MidiEvent::NoteOff {
            channel,
            key: key.as_int(),
        },
        midly::MidiMessage::NoteOn { key, vel } => oxisynth::MidiEvent::NoteOn {
            channel,
            key: key.as_int(),
            vel: vel.as_int(),
        },
        midly::MidiMessage::Aftertouch { key, vel } => oxisynth::MidiEvent::PolyphonicKeyPressure {
            channel,
            key: key.as_int(),
            value: vel.as_int(),
        },
        midly::MidiMessage::Controller { controller, value } => {
            oxisynth::MidiEvent::ControlChange {
                channel,
                ctrl: controller.as_int(),
                value: value.as_int(),
            }
        }
        midly::MidiMessage::ProgramChange { program } => oxisynth::MidiEvent::ProgramChange {
            channel,
            program_id: program.as_int(),
        },
        midly::MidiMessage::ChannelAftertouch { vel } => oxisynth::MidiEvent::ChannelPressure {
            channel,
            value: vel.as_int(),
        },
        midly::MidiMessage::PitchBend { bend } => oxisynth::MidiEvent::PitchBend {
            channel,
            value: bend.0.as_int(),
        },
    }
}
