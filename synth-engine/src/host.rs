//! The synth behind the AudioWorklet, serving the app's synth connections.
//!
//! The desktop opens one stream and parses each bank once per connection. A parsed font
//! takes several times the file's size and cannot be shared between two synths, which a
//! phone cannot afford twice. So here one engine serves every connection:
//!
//! - the first connection still open owns it: its banks, volume and tone are the engine's;
//! - the others only play through it. The app uses its second connection for the preview
//!   phrase alone, which is heard at that connection's volume.

use std::sync::mpsc::{Sender, channel};

use crate::command::{Command, Handle};
use crate::{BASE_GAIN, BankPayload, OxiEngine, SynthEvent};

struct Engine {
    synth: OxiEngine,
    tx: Sender<SynthEvent>,
}

impl Engine {
    fn apply(&mut self, event: SynthEvent) {
        let _ = self.tx.send(event);
        self.synth.drain();
    }
}

pub struct Host {
    sample_rate: f32,
    /// `None` while no connection is open.
    engine: Option<Engine>,
    /// The open connections and their volumes, oldest first.
    connections: Vec<(u8, f32)>,
    /// Loaded banks waiting to be swapped in.
    banks: Vec<(u32, BankPayload)>,
    /// Planar: all left samples, then all right ones.
    out: Vec<f32>,
}

impl Host {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            sample_rate,
            engine: None,
            connections: Vec::new(),
            banks: Vec::new(),
            out: Vec::with_capacity(4096),
        }
    }

    /// Parses a bank under `ticket`. A corrupt one can panic inside the decoder, which
    /// natively is an error and in a worklet a trap.
    pub fn load(&mut self, ticket: u32, bytes: &[u8]) -> Result<(), String> {
        self.banks.push((ticket, BankPayload::parse(bytes)?));
        Ok(())
    }

    fn take(&mut self, ticket: u32) -> Option<BankPayload> {
        let at = self.banks.iter().position(|(t, _)| *t == ticket)?;
        Some(self.banks.swap_remove(at).1)
    }

    fn open(&mut self, id: u8) {
        self.close(id);
        if self.engine.is_none() {
            let (tx, rx) = channel();
            let synth = OxiEngine::new(self.sample_rate, BASE_GAIN, rx);
            self.engine = Some(Engine { synth, tx });
        }
        self.connections.push((id, BASE_GAIN));
    }

    fn close(&mut self, id: u8) {
        self.connections.retain(|c| c.0 != id);
        if self.connections.is_empty() {
            self.engine = None;
        }
    }

    /// `false` for bytes that mean nothing here.
    pub fn command(&mut self, bytes: &[u8]) -> bool {
        match Command::decode(bytes) {
            Some(Command::Open { engine }) => self.open(engine),
            Some(Command::Close { engine }) => self.close(engine),
            Some(Command::Discard { ticket }) => self.banks.retain(|(t, _)| *t != ticket),
            Some(Command::Event { engine, event }) => return self.event(engine, event),
            None => return false,
        }
        true
    }

    fn event(&mut self, id: u8, event: SynthEvent<Handle>) -> bool {
        let Some(at) = self.connections.iter().position(|c| c.0 == id) else {
            return true;
        };
        let owner = at == 0;
        if let SynthEvent::SetGain(gain) = event {
            self.connections[at].1 = gain;
        }
        let volume = self.connections[at].1;
        let owners_volume = self.connections[0].1;
        // The owner sends the same banks and tone: the others' are the same again.
        if !owner
            && !matches!(
                event,
                SynthEvent::Midi(_) | SynthEvent::PreviewStart(..) | SynthEvent::PreviewEnd
            )
        {
            return true;
        }
        let Some(event) = event.map_bank(|h| self.take(h.ticket)) else {
            return false;
        };
        let Some(engine) = &mut self.engine else {
            return true;
        };
        match event {
            SynthEvent::PreviewStart(bank, preset) => {
                engine.apply(SynthEvent::SetGain(volume));
                engine.apply(SynthEvent::PreviewStart(bank, preset));
            }
            SynthEvent::PreviewEnd => {
                engine.apply(SynthEvent::PreviewEnd);
                engine.apply(SynthEvent::SetGain(owners_volume));
            }
            event => engine.apply(event),
        }
        true
    }

    /// Releases every note, as when the page is hidden.
    pub fn silence(&mut self) {
        let Some(engine) = &mut self.engine else {
            return;
        };
        for channel in 0..16 {
            engine.apply(SynthEvent::Midi(oxisynth::MidiEvent::AllNotesOff {
                channel,
            }));
            engine.apply(SynthEvent::Midi(oxisynth::MidiEvent::AllSoundOff {
                channel,
            }));
        }
    }

    /// The next `frames` of stereo sound: `frames` left samples, then `frames` right ones.
    pub fn render(&mut self, frames: usize) -> &[f32] {
        self.out.clear();
        self.out.resize(frames * 2, 0.0);
        if let Some(engine) = &mut self.engine {
            let (left, right) = self.out.split_at_mut(frames);
            for (l, r) in left.iter_mut().zip(right.iter_mut()) {
                (*l, *r) = engine.synth.next_frame();
            }
        }
        &self.out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn send(host: &mut Host, command: Command) -> bool {
        let mut bytes = Vec::new();
        command.encode(&mut bytes);
        host.command(&bytes)
    }

    fn event(engine: u8, event: SynthEvent<Handle>) -> Command {
        Command::Event { engine, event }
    }

    fn note(engine: u8) -> Command {
        event(
            engine,
            SynthEvent::Midi(oxisynth::MidiEvent::NoteOn {
                channel: 0,
                key: 60,
                vel: 100,
            }),
        )
    }

    fn energy(host: &mut Host, blocks: usize) -> f32 {
        (0..blocks)
            .map(|_| host.render(128).iter().map(|s| s.abs()).sum::<f32>())
            .sum()
    }

    fn sin_wave() -> Vec<u8> {
        std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../sin_wave.sf2")).unwrap()
    }

    #[test]
    fn two_connections_play_through_one_engine_and_one_bank() {
        let mut host = Host::new(44_100.0);
        for engine in [1, 2] {
            assert!(send(&mut host, Command::Open { engine }));
        }
        host.load(5, &sin_wave()).unwrap();
        for engine in [1, 2] {
            let bank = Box::new(Handle { ticket: 5 });
            assert!(send(
                &mut host,
                event(engine, SynthEvent::SetDefaultBank(bank))
            ));
        }
        send(&mut host, Command::Discard { ticket: 5 });
        assert!(host.banks.is_empty());
        assert!(energy(&mut host, 4) < 0.01);
        for engine in [1, 2] {
            send(&mut host, note(engine));
            assert!(energy(&mut host, 8) > 0.0, "connection {engine} sounds");
            host.silence();
            energy(&mut host, 100); // effect tails
            assert!(energy(&mut host, 8) < 0.01);
        }
        // The second takes over when the first closes, with the bank still there.
        send(&mut host, Command::Close { engine: 1 });
        send(&mut host, note(2));
        assert!(energy(&mut host, 8) > 0.0);
        send(&mut host, Command::Close { engine: 2 });
        assert_eq!(energy(&mut host, 2), 0.0);
        assert!(host.engine.is_none());
    }

    #[test]
    fn the_preview_has_its_connections_volume_and_gives_it_back() {
        let loudness = |second: f32| {
            let mut host = Host::new(44_100.0);
            for engine in [1, 2] {
                send(&mut host, Command::Open { engine });
            }
            host.load(5, &sin_wave()).unwrap();
            let bank = Box::new(Handle { ticket: 5 });
            send(&mut host, event(1, SynthEvent::SetDefaultBank(bank)));
            send(&mut host, event(1, SynthEvent::SetGain(0.5)));
            send(&mut host, event(2, SynthEvent::SetGain(second)));
            send(&mut host, event(2, SynthEvent::PreviewStart(None, (0, 0))));
            send(&mut host, note(2));
            let preview = energy(&mut host, 16);
            send(&mut host, event(2, SynthEvent::PreviewEnd));
            host.silence();
            energy(&mut host, 100);
            send(&mut host, note(1));
            (preview, energy(&mut host, 16))
        };
        let (loud, after_loud) = loudness(0.5);
        let (quiet, after_quiet) = loudness(0.05);
        assert!(quiet < loud / 2.0, "{quiet} {loud}");
        assert!((after_quiet - after_loud).abs() < after_loud * 0.01);
    }

    #[test]
    fn a_bank_that_is_not_there_and_garbage_are_refused() {
        let mut host = Host::new(44_100.0);
        send(&mut host, Command::Open { engine: 1 });
        assert!(host.load(1, b"not a bank").is_err());
        let bank = Box::new(Handle { ticket: 1 });
        assert!(!send(&mut host, event(1, SynthEvent::SetDefaultBank(bank))));
        assert!(!host.command(&[99, 1]));
        assert!(!host.command(&[]));
    }
}
