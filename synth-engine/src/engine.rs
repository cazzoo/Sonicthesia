use std::collections::HashSet;
use std::io::Cursor;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use crate::ReverbSetting;
use crate::router::{ChannelRouter, FontPick, PREVIEW_CHANNEL, ProgramTarget, resolve_preset};
use crate::swap::{SynthCmd, swap_sequence};

type Presets = Arc<HashSet<(u16, u16)>>;

/// A parsed font plus the presets it holds (for channel routing).
pub struct BankPayload {
    pub font: oxisynth::SoundFont,
    pub presets: Arc<HashSet<(u16, u16)>>,
}

impl BankPayload {
    /// Parses a bank held in memory. A corrupt one can panic inside the decoder.
    pub fn parse(bytes: &[u8]) -> Result<Self, String> {
        let presets = crate::bank::read_presets_from(&mut Cursor::new(bytes), bytes.len() as u64)?;
        let font = oxisynth::SoundFont::load(&mut Cursor::new(bytes)).map_err(|e| e.to_string())?;
        Ok(Self {
            font,
            presets: Arc::new(presets.into_iter().map(|p| (p.bank, p.program)).collect()),
        })
    }
}

/// `B` is how a bank travels: parsed natively, a handle to one on the way to a worklet.
pub enum SynthEvent<B = BankPayload> {
    SetGain(f32),
    Midi(oxisynth::MidiEvent),
    /// Fallback font (bundled); also used for the chosen bank until one is swapped in.
    SetDefaultBank(Box<B>),
    /// Replace the chosen bank (`None`: use the default font) and select its preset.
    SwapBank(Option<Box<B>>, (u16, u16)),
    /// Same bank, different preset.
    SelectPreset(u16, u16),
    /// Preview on channel 15: with a bank it is added temporarily, without one the chosen font is used.
    PreviewStart(Option<Box<B>>, (u16, u16)),
    /// Silences channel 15, drops the temporary preview bank and restores channel 15.
    PreviewEnd,
    SetTone {
        reverb: ReverbSetting,
        tuning: Box<[f64; 128]>,
        trim: f32,
    },
}

impl<B> SynthEvent<B> {
    /// The same event with each bank replaced by `bank`'s answer; `None` if it has none.
    pub fn map_bank<C>(self, mut bank: impl FnMut(B) -> Option<C>) -> Option<SynthEvent<C>> {
        let mut map = |b: Box<B>| bank(*b).map(Box::new);
        let optional = |b: Option<Box<B>>, map: &mut dyn FnMut(Box<B>) -> Option<Box<C>>| match b {
            Some(b) => map(b).map(Some),
            None => Some(None),
        };
        Some(match self {
            Self::SetGain(g) => SynthEvent::SetGain(g),
            Self::Midi(e) => SynthEvent::Midi(e),
            Self::SetDefaultBank(b) => SynthEvent::SetDefaultBank(map(b)?),
            Self::SwapBank(b, preset) => SynthEvent::SwapBank(optional(b, &mut map)?, preset),
            Self::SelectPreset(bank, program) => SynthEvent::SelectPreset(bank, program),
            Self::PreviewStart(b, preset) => {
                SynthEvent::PreviewStart(optional(b, &mut map)?, preset)
            }
            Self::PreviewEnd => SynthEvent::PreviewEnd,
            Self::SetTone {
                reverb,
                tuning,
                trim,
            } => SynthEvent::SetTone {
                reverb,
                tuning,
                trim,
            },
        })
    }
}

/// The synth plus everything the audio callback needs to route and swap banks.
pub struct OxiEngine {
    synth: oxisynth::Synth,
    rx: Receiver<SynthEvent>,
    /// Dropped fonts are freed on another thread, never in the callback.
    trash: Trash,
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
    pub(crate) failed_selects: u32,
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
        let trash = Trash::new();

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
        if let Some(font) = self.synth.remove_font(id, false) {
            self.trash.discard(font);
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
                channel: PREVIEW_CHANNEL,
            })
            .ok();
        if let Some(id) = self.preview_font.take() {
            self.discard(id);
        }
        let target = self.router.targets()[PREVIEW_CHANNEL as usize].1;
        self.select(PREVIEW_CHANNEL, target);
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
        let ch = PREVIEW_CHANNEL;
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

impl OxiEngine {
    /// Applies every pending event.
    pub fn drain(&mut self) {
        while let Ok(event) = self.rx.try_recv() {
            self.handle(event);
        }
    }

    pub fn next_frame(&mut self) -> (f32, f32) {
        self.synth.read_next()
    }
}

/// Where old fonts go. Natively a thread frees them; a worklet has none and frees them
/// where it is.
struct Trash {
    #[cfg(not(target_arch = "wasm32"))]
    tx: Option<std::sync::mpsc::Sender<oxisynth::SoundFont>>,
}

impl Trash {
    fn new() -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let (tx, rx) = std::sync::mpsc::channel::<oxisynth::SoundFont>();
            let spawned = std::thread::Builder::new() // native only: no worklet has threads
                .name("bank-trash".into())
                .spawn(move || rx.into_iter().for_each(drop));
            Self {
                tx: spawned.ok().map(|_| tx),
            }
        }
        #[cfg(target_arch = "wasm32")]
        Self {}
    }

    fn discard(&self, font: oxisynth::SoundFont) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(tx) = &self.tx {
            // A gone thread hands the font back, and it is freed here.
            let _ = tx.send(font);
        }
        #[cfg(target_arch = "wasm32")]
        drop(font);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sin_wave() -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../sin_wave.sf2")
    }

    fn load(path: &std::path::Path) -> BankPayload {
        BankPayload::parse(&std::fs::read(path).unwrap()).unwrap()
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
    fn swap_while_key_held_leaves_no_stuck_note() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        tx.send(SynthEvent::SetDefaultBank(Box::new(load(&sin_wave()))))
            .unwrap();
        tx.send(SynthEvent::SetTone {
            reverb: ReverbSetting {
                roomsize: 0.5,
                damp: 0.3,
                width: 0.8,
                level: 0.0,
            },
            tuning: Box::new(std::array::from_fn(|key| key as f64 * 100.0)),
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

        let bank = load(&sin_wave());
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
            .join("../neothesia/tests/fixtures/sf3/test_piano.sf3")
    }

    #[test]
    fn bank_without_drum_kit_makes_no_failed_selects() {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut engine = OxiEngine::new(44100.0, 0.5, rx);
        let bank = load(&sf3_fixture());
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
        tx.send(SynthEvent::SetDefaultBank(Box::new(load(&sin_wave()))))
            .unwrap();
        let bank = load(&sf3_fixture());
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
