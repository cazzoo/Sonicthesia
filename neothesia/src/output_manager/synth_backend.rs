use std::{
    any::Any,
    cell::RefCell,
    rc::Rc,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{Receiver, Sender},
    },
};

use crate::output_manager::OutputDescriptor;
use crate::sound::loader::BankPayload;
use crate::sound::tone::ReverbSetting;

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use midi_file::midly::{self, num::u4};

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
const SAMPLES_SIZE: usize = 1410;

const BASE_GAIN: f32 = 0.2;

/// A playing stream; dropping it stops the sound.
pub type Stream = Box<dyn Any>;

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

/// Opens a stream on what is the default output device now.
fn open_default(rx: Receiver<SynthEvent>, failed: Arc<AtomicBool>) -> Result<Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("failed to find a default output device")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let sample_format = config.sample_format();
    let config: cpal::StreamConfig = config.into();

    let run = match sample_format {
        cpal::SampleFormat::I8 => run::<i8>,
        cpal::SampleFormat::I16 => run::<i16>,
        cpal::SampleFormat::I24 => run::<cpal::I24>,
        cpal::SampleFormat::I32 => run::<i32>,
        cpal::SampleFormat::I64 => run::<i64>,

        cpal::SampleFormat::U8 => run::<u8>,
        cpal::SampleFormat::U16 => run::<u16>,
        cpal::SampleFormat::U24 => run::<cpal::U24>,
        cpal::SampleFormat::U32 => run::<u32>,
        cpal::SampleFormat::U64 => run::<u64>,

        cpal::SampleFormat::F32 => run::<f32>,
        cpal::SampleFormat::F64 => run::<f64>,
        other => return Err(format!("unsupported sample format '{other}'")),
    };
    Ok(Box::new(run(&device, &config, rx, failed)?))
}

fn run<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    rx: Receiver<SynthEvent>,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    #[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
    let mut source = FluidSource(fluidsynth_adapter(
        config.sample_rate,
        rx,
        &crate::utils::resources::default_sf2().unwrap_or_default(),
    ));

    #[cfg(all(feature = "oxi-synth", not(feature = "fluid-synth")))]
    let mut source = OxiEngine::new(config.sample_rate as f32, BASE_GAIN, rx);

    let err_fn = move |err: cpal::StreamError| {
        // A dead device can report the same error without end: log it once.
        if devices::mic::ends_stream(&err) && !failed.swap(true, Ordering::Relaxed) {
            log::error!("an error occurred on stream: {err}");
        }
    };

    let channels = config.channels as usize;

    let stream = device
        .build_output_stream(
            config,
            move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
                // Take every pending event once per callback; never block.
                source.drain();
                for frame in output.chunks_mut(channels) {
                    let (l, r) = source.next_frame();
                    write_frame(frame, l, r);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;

    Ok(stream)
}

/// One stereo frame into the device's channels: a single speaker gets both sides.
fn write_frame<T: cpal::Sample + cpal::FromSample<f32>>(frame: &mut [T], l: f32, r: f32) {
    if let [mono] = frame {
        *mono = T::from_sample((l + r) * 0.5);
        return;
    }
    let stereo = [T::from_sample(l), T::from_sample(r)];
    for (id, sample) in frame.iter_mut().enumerate() {
        *sample = stereo[id % 2];
    }
}

pub enum SynthEvent {
    SetGain(f32),
    Midi(oxisynth::MidiEvent),
    /// Fallback font (bundled); also used for the chosen bank until one is swapped in.
    SetDefaultBank(Box<BankPayload>),
    /// Replace the chosen bank (`None`: use the default font) and select its preset.
    SwapBank(Option<Box<BankPayload>>, (u16, u16)),
    /// Same bank, different preset.
    SelectPreset(u16, u16),
    /// Preview on channel 15: with a bank it is added temporarily, without one the chosen font is used.
    PreviewStart(Option<Box<BankPayload>>, (u16, u16)),
    /// Silences channel 15, drops the temporary preview bank and restores channel 15.
    PreviewEnd,
    SetTone {
        reverb: ReverbSetting,
        tuning: Box<[f64; 128]>,
        trim: f32,
    },
}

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

trait SynthSource {
    /// Applies every pending event.
    fn drain(&mut self);
    fn next_frame(&mut self) -> (f32, f32);
}

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
struct FluidSource<F: FnMut() -> (f32, f32)>(F);

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
impl<F: FnMut() -> (f32, f32)> SynthSource for FluidSource<F> {
    fn drain(&mut self) {}
    fn next_frame(&mut self) -> (f32, f32) {
        (self.0)()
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

#[cfg(all(feature = "oxi-synth", not(feature = "fluid-synth")))]
pub use oxi_engine::OxiEngine;

#[cfg(all(feature = "oxi-synth", not(feature = "fluid-synth")))]
mod oxi_engine {
    use std::collections::HashSet;
    use std::ops::ControlFlow;
    use std::sync::Arc;
    use std::sync::mpsc::Receiver;

    use super::{SynthEvent, SynthSource};
    use crate::sound::engine::{SynthCmd, swap_sequence};
    use crate::sound::loader::BankPayload;
    use crate::sound::router::{ChannelRouter, FontPick, ProgramTarget, resolve_preset};
    use crate::sound::tone::ReverbSetting;

    type Presets = Arc<HashSet<(u16, u16)>>;

    /// The synth plus everything the audio callback needs to route and swap banks.
    pub struct OxiEngine {
        synth: oxisynth::Synth,
        rx: Receiver<SynthEvent>,
        /// Dropped fonts are freed on another thread, never in the callback.
        trash: Option<platform::task::Worker<oxisynth::SoundFont>>,
        base_gain: f32,
        trim: f32,
        default: Option<(oxisynth::SoundFontId, Presets)>,
        chosen: Option<(oxisynth::SoundFontId, Presets)>,
        chosen_preset: (u16, u16),
        /// Font added only for a preview of a bank that is not the chosen one.
        preview_font: Option<oxisynth::SoundFontId>,
        router: ChannelRouter,
        held: Vec<(u8, u8)>,
        tuning: Option<[f64; 128]>,
        /// `select_program` calls that failed (oxisynth logs an error for each).
        #[cfg(test)]
        pub(super) failed_selects: u32,
    }

    impl OxiEngine {
        pub fn new(sample_rate: f32, gain: f32, rx: Receiver<SynthEvent>) -> Self {
            let mut synth = oxisynth::Synth::new(oxisynth::SynthDescriptor {
                sample_rate,
                gain,
                ..Default::default()
            })
            .expect("synth settings are valid");

            synth.set_reverb_params(&oxisynth::ReverbParams {
                roomsize: 0.5,
                damp: 0.3,
                width: 0.8,
                level: 0.7,
            });
            synth.set_chorus_params(&oxisynth::ChorusParams {
                nr: 4,
                level: 0.55,
                speed: 0.36,
                depth: 3.6,
                mode: Default::default(),
            });

            // Dropping a font is slow: each one sent here is dropped off the audio thread.
            let trash = platform::task::worker("bank-trash", |_font: oxisynth::SoundFont, _| {
                ControlFlow::Continue(())
            })
            .ok();

            Self {
                synth,
                rx,
                trash,
                base_gain: gain,
                trim: 1.0,
                default: None,
                chosen: None,
                chosen_preset: (0, 0),
                preview_font: None,
                router: ChannelRouter::new((0, 0), Box::new(|_, _| false), Box::new(|_, _| false)),
                held: Vec::new(),
                tuning: None,
                #[cfg(test)]
                failed_selects: 0,
            }
        }

        fn apply_gain(&mut self) {
            self.synth.set_gain(self.base_gain * self.trim);
        }

        fn font_id(&self, pick: FontPick) -> Option<oxisynth::SoundFontId> {
            let d = self.default.as_ref().map(|d| d.0);
            let c = self.chosen.as_ref().map(|c| c.0);
            match pick {
                FontPick::Chosen => c.or(d),
                FontPick::Default => d.or(c),
            }
        }

        fn presets_of(&self, id: oxisynth::SoundFontId) -> Presets {
            [self.default.as_ref(), self.chosen.as_ref()]
                .into_iter()
                .flatten()
                .find(|f| f.0 == id)
                .map(|f| f.1.clone())
                .unwrap_or_default()
        }

        /// Selects the preset, or the nearest one the font holds; never asks
        /// oxisynth for a preset it would log an error about.
        fn select_in(
            &mut self,
            channel: u8,
            id: oxisynth::SoundFontId,
            presets: &Presets,
            bank: u32,
            program: u32,
        ) {
            let Some((bank, program)) = resolve_preset(presets, bank, program) else {
                return;
            };
            if self
                .synth
                .select_program(channel, id, bank, program)
                .is_err()
            {
                #[cfg(test)]
                {
                    self.failed_selects += 1;
                }
            }
        }

        fn select(&mut self, channel: u8, target: ProgramTarget) {
            let Some(id) = self.font_id(target.font) else {
                return;
            };
            let presets = self.presets_of(id);
            self.select_in(channel, id, &presets, target.bank, target.program);
        }

        /// Rebuilds the router and points every channel at its preset.
        fn rebuild(&mut self) {
            let chosen: Presets = self
                .chosen
                .as_ref()
                .or(self.default.as_ref())
                .map(|c| c.1.clone())
                .unwrap_or_default();
            let default: Presets = self
                .default
                .as_ref()
                .map(|d| d.1.clone())
                .unwrap_or_default();
            // Per-channel programs survive a swap; they resolve against the new font.
            self.router.reconfigure(
                self.chosen_preset,
                Box::new(move |bank, program| chosen.contains(&(bank, program))),
                Box::new(move |bank, program| default.contains(&(bank, program))),
            );
            for (channel, target) in self.router.targets() {
                self.select(channel, target);
            }
            self.apply_tuning();
        }

        fn apply_tuning(&mut self) {
            if let Some(table) = self.tuning {
                for channel in 0..16u8 {
                    self.synth
                        .set_tuning(channel, Some(oxisynth::Tuning::new_key_tuning(table)))
                        .ok();
                }
            }
        }

        fn run_cmds(&mut self, cmds: &[SynthCmd]) {
            for cmd in cmds {
                let event = match *cmd {
                    SynthCmd::ReleaseKey { channel, key } => {
                        oxisynth::MidiEvent::NoteOff { channel, key }
                    }
                    SynthCmd::ReleaseAll(channel) => oxisynth::MidiEvent::AllNotesOff { channel },
                    SynthCmd::Mute(channel) => oxisynth::MidiEvent::AllSoundOff { channel },
                };
                self.synth.send_event(event).ok();
            }
        }

        fn discard(&mut self, id: oxisynth::SoundFontId) {
            if let Some(font) = self.synth.remove_font(id, false)
                && let Some(trash) = &self.trash
            {
                let _ = trash.send(font);
            }
        }

        fn set_default(&mut self, bank: BankPayload) {
            let cmds = swap_sequence(&self.held);
            self.run_cmds(&cmds);
            self.held.clear();
            if let Some((old, _)) = self.default.take() {
                self.discard(old);
            }
            let id = self.synth.add_font(bank.font, false);
            self.default = Some((id, bank.presets));
            self.rebuild();
        }

        fn swap_bank(&mut self, bank: Option<Box<BankPayload>>, preset: (u16, u16)) {
            // Release held notes first, then replace the font on the running synth.
            let cmds = swap_sequence(&self.held);
            self.run_cmds(&cmds);
            self.held.clear();
            if let Some((old, _)) = self.chosen.take() {
                self.discard(old);
            }
            if let Some(bank) = bank {
                let bank = *bank;
                let id = self.synth.add_font(bank.font, false);
                self.chosen = Some((id, bank.presets));
            }
            self.chosen_preset = preset;
            self.rebuild();
        }

        fn end_preview(&mut self) {
            self.synth
                .send_event(oxisynth::MidiEvent::AllSoundOff {
                    channel: crate::sound::router::PREVIEW_CHANNEL,
                })
                .ok();
            if let Some(id) = self.preview_font.take() {
                self.discard(id);
            }
            let target = self.router.targets()[crate::sound::router::PREVIEW_CHANNEL as usize].1;
            self.select(crate::sound::router::PREVIEW_CHANNEL, target);
        }

        fn start_preview(&mut self, bank: Option<Box<BankPayload>>, preset: (u16, u16)) {
            self.end_preview();
            let (id, presets) = match bank {
                Some(bank) => {
                    let presets = bank.presets.clone();
                    let id = self.synth.add_font(bank.font, false);
                    self.preview_font = Some(id);
                    (Some(id), presets)
                }
                None => {
                    let id = self.font_id(FontPick::Chosen);
                    (id, id.map(|id| self.presets_of(id)).unwrap_or_default())
                }
            };
            let Some(id) = id else { return };
            let ch = crate::sound::router::PREVIEW_CHANNEL;
            self.select_in(ch, id, &presets, preset.0 as u32, preset.1 as u32);
        }

        fn track(&mut self, event: &oxisynth::MidiEvent) {
            use oxisynth::MidiEvent as E;
            match *event {
                E::NoteOn { channel, key, vel } if vel > 0 => {
                    if !self.held.contains(&(channel, key)) {
                        self.held.push((channel, key));
                    }
                }
                E::NoteOn { channel, key, .. } | E::NoteOff { channel, key } => {
                    self.held.retain(|&h| h != (channel, key));
                }
                E::AllNotesOff { channel } | E::AllSoundOff { channel } => {
                    self.held.retain(|h| h.0 != channel);
                }
                _ => {}
            }
        }

        fn midi(&mut self, event: oxisynth::MidiEvent) {
            match event {
                oxisynth::MidiEvent::ProgramChange {
                    channel,
                    program_id,
                } => {
                    let target = self.router.program_change(channel, program_id);
                    self.select(channel, target);
                }
                oxisynth::MidiEvent::SystemReset => {
                    self.held.clear();
                    self.synth.send_event(event).ok();
                    self.router.reset();
                    self.rebuild();
                }
                event => {
                    self.track(&event);
                    self.synth.send_event(event).ok();
                }
            }
        }

        fn handle(&mut self, event: SynthEvent) {
            match event {
                SynthEvent::SetGain(gain) => {
                    self.base_gain = gain;
                    self.apply_gain();
                }
                SynthEvent::Midi(event) => self.midi(event),
                SynthEvent::SetDefaultBank(bank) => self.set_default(*bank),
                SynthEvent::SwapBank(bank, preset) => self.swap_bank(bank, preset),
                SynthEvent::SelectPreset(bank, program) => {
                    self.chosen_preset = (bank, program);
                    self.rebuild();
                }
                SynthEvent::PreviewStart(bank, preset) => self.start_preview(bank, preset),
                SynthEvent::PreviewEnd => self.end_preview(),
                SynthEvent::SetTone {
                    reverb:
                        ReverbSetting {
                            roomsize,
                            damp,
                            width,
                            level,
                        },
                    tuning,
                    trim,
                } => {
                    self.synth.set_reverb_params(&oxisynth::ReverbParams {
                        roomsize,
                        damp,
                        width,
                        level,
                    });
                    self.tuning = Some(*tuning);
                    self.apply_tuning();
                    self.trim = trim;
                    self.apply_gain();
                }
            }
        }
    }

    impl SynthSource for OxiEngine {
        fn drain(&mut self) {
            while let Ok(event) = self.rx.try_recv() {
                self.handle(event);
            }
        }

        fn next_frame(&mut self) -> (f32, f32) {
            self.synth.read_next()
        }
    }
}
#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
fn fluidsynth_adapter<'a>(
    sample_rate: u32,
    rx: Receiver<SynthEvent>,
    path: &std::path::Path,
) -> impl FnMut() -> (f32, f32) + 'a {
    use fluidlite::{IsSettings, Settings};

    let synth = {
        let settings = Settings::new().unwrap();

        let rate = settings.pick::<_, f64>("synth.sample-rate").unwrap();
        rate.set(sample_rate as f64);

        let synth = fluidlite::Synth::new(settings).unwrap();
        synth.sfload(path, true).unwrap();

        synth
    };

    let mut sample_clock = 0;
    let mut buff: [f32; SAMPLES_SIZE] = [0.0f32; SAMPLES_SIZE];

    move || {
        let l = buff[sample_clock];
        let r = buff[sample_clock + 1];

        sample_clock += 2;

        if sample_clock == SAMPLES_SIZE {
            let buff: &mut [f32] = buff.as_mut();
            synth.write(buff).unwrap();
            sample_clock = 0;
        }

        if let Ok(e) = rx.try_recv() {
            match e {
                SynthEvent::SetGain(_g) => {
                    // TODO
                }
                SynthEvent::SetDefaultBank(_)
                | SynthEvent::SwapBank(..)
                | SynthEvent::SelectPreset(..)
                | SynthEvent::PreviewStart(..)
                | SynthEvent::PreviewEnd
                | SynthEvent::SetTone { .. } => {}
                SynthEvent::Midi(e) => match e {
                    oxisynth::MidiEvent::NoteOn { channel, key, vel } => {
                        synth.note_on(channel as u32, key as u32, vel as u32).ok();
                    }
                    oxisynth::MidiEvent::NoteOff { channel, key } => {
                        synth.note_off(channel as u32, key as u32).ok();
                    }
                    oxisynth::MidiEvent::PitchBend { channel, value } => {
                        synth.pitch_bend(channel as u32, value as u32).ok();
                    }
                    oxisynth::MidiEvent::ProgramChange {
                        channel,
                        program_id,
                    } => {
                        synth.program_change(channel as u32, program_id as u32).ok();
                    }
                    oxisynth::MidiEvent::ChannelPressure { channel, value } => {
                        synth.channel_pressure(channel as u32, value as u32).ok();
                    }
                    oxisynth::MidiEvent::PolyphonicKeyPressure {
                        channel,
                        key,
                        value,
                    } => {
                        synth
                            .key_pressure(channel as u32, key as u32, value as u32)
                            .ok();
                    }
                    oxisynth::MidiEvent::SystemReset => {
                        synth.system_reset().ok();
                    }
                    oxisynth::MidiEvent::ControlChange {
                        channel,
                        ctrl,
                        value,
                    } => {
                        synth.cc(channel as u32, ctrl as u32, value as u32).ok();
                    }
                    // TODO: Where are those for fluidsynth?
                    oxisynth::MidiEvent::AllNotesOff { .. } => {}
                    oxisynth::MidiEvent::AllSoundOff { .. } => {}
                },
            }
        }

        (l, r)
    }
}

#[cfg(all(test, feature = "oxi-synth", not(feature = "fluid-synth")))]
mod tests {
    use super::*;
    use crate::sound::loader::load_bank;

    fn sin_wave() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sin_wave.sf2")
    }

    fn energy(engine: &mut OxiEngine, frames: usize) -> f32 {
        (0..frames)
            .map(|_| {
                let (l, r) = engine.next_frame();
                l.abs() + r.abs()
            })
            .sum()
    }

    #[test]
    fn a_mono_device_gets_both_sides() {
        let mut mono = [0.0f32];
        write_frame(&mut mono, 0.5, -0.1);
        assert!((mono[0] - 0.2).abs() < 1e-6);
        let mut four = [0.0f32; 4];
        write_frame(&mut four, 0.5, -0.1);
        assert_eq!(four, [0.5, -0.1, 0.5, -0.1]);
    }

    #[test]
    fn swap_while_key_held_leaves_no_stuck_note() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        tx.send(SynthEvent::SetDefaultBank(Box::new(
            load_bank(&sin_wave()).unwrap().song,
        )))
        .unwrap();
        tx.send(SynthEvent::SetTone {
            reverb: crate::sound::tone::reverb_for(neothesia_core::config::RoomV1::Dry),
            tuning: Box::new(crate::sound::tone::tuning_table(440.0)),
            trim: 1.0,
        })
        .unwrap();
        tx.send(SynthEvent::Midi(oxisynth::MidiEvent::NoteOn {
            channel: 0,
            key: 60,
            vel: 100,
        }))
        .unwrap();
        engine.drain();
        assert!(energy(&mut engine, 2000) > 0.0, "note sounds");

        let bank = load_bank(&sin_wave()).unwrap().song;
        tx.send(SynthEvent::SwapBank(Some(Box::new(bank)), (0, 0)))
            .unwrap();
        engine.drain();
        energy(&mut engine, 4000); // effect tails
        assert!(
            energy(&mut engine, 4000) < 0.01,
            "held note released by the swap"
        );
    }

    #[test]
    fn missing_default_and_chosen_does_not_panic() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        tx.send(SynthEvent::Midi(oxisynth::MidiEvent::NoteOn {
            channel: 0,
            key: 60,
            vel: 100,
        }))
        .unwrap();
        tx.send(SynthEvent::SwapBank(None, (0, 0))).unwrap();
        engine.drain();
        assert!(energy(&mut engine, 500) < 0.01);
    }

    fn sf3_fixture() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/sf3/test_piano.sf3")
    }

    #[test]
    fn bank_without_drum_kit_makes_no_failed_selects() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        let bank = load_bank(&sf3_fixture()).unwrap().song;
        tx.send(SynthEvent::SwapBank(Some(Box::new(bank)), (0, 0)))
            .unwrap();
        for program in [0u8, 40, 127] {
            tx.send(SynthEvent::Midi(oxisynth::MidiEvent::ProgramChange {
                channel: 9,
                program_id: program,
            }))
            .unwrap();
        }
        tx.send(SynthEvent::SelectPreset(0, 0)).unwrap();
        tx.send(SynthEvent::Midi(oxisynth::MidiEvent::SystemReset))
            .unwrap();
        engine.drain();
        assert_eq!(engine.failed_selects, 0);

        // The drum channel plays the chosen piano instead of failing.
        tx.send(SynthEvent::Midi(oxisynth::MidiEvent::NoteOn {
            channel: 9,
            key: 60,
            vel: 100,
        }))
        .unwrap();
        engine.drain();
        assert!(energy(&mut engine, 2000) > 0.0);
    }

    #[test]
    fn default_font_without_drums_does_not_fail_either() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        tx.send(SynthEvent::SetDefaultBank(Box::new(
            load_bank(&sin_wave()).unwrap().song,
        )))
        .unwrap();
        let bank = load_bank(&sf3_fixture()).unwrap().song;
        tx.send(SynthEvent::SwapBank(Some(Box::new(bank)), (0, 0)))
            .unwrap();
        // A violin neither font has.
        tx.send(SynthEvent::Midi(oxisynth::MidiEvent::ProgramChange {
            channel: 3,
            program_id: 40,
        }))
        .unwrap();
        engine.drain();
        assert_eq!(engine.failed_selects, 0);
    }
}
