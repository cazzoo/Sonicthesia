//! What the page tells the synth in its AudioWorklet, as compact bytes, in order.

use oxisynth::MidiEvent;

use crate::{ReverbSetting, SynthEvent};

/// A bank the worklet has loaded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Handle {
    pub ticket: u32,
}

pub enum Command {
    /// A new synth connection.
    Open {
        engine: u8,
    },
    Close {
        engine: u8,
    },
    Event {
        engine: u8,
        event: SynthEvent<Handle>,
    },
    /// Nobody will use what is left of this bank.
    Discard {
        ticket: u32,
    },
}

const OPEN: u8 = 0;
const CLOSE: u8 = 1;
const DISCARD: u8 = 2;
// Events, each followed by the engine.
const GAIN: u8 = 10;
const MIDI: u8 = 11;
const DEFAULT_BANK: u8 = 12;
const SWAP_BANK: u8 = 13;
const SELECT: u8 = 14;
const PREVIEW_START: u8 = 15;
const PREVIEW_END: u8 = 16;
const TONE: u8 = 17;

impl Command {
    pub fn encode(&self, out: &mut Vec<u8>) {
        match self {
            Self::Open { engine } => out.extend([OPEN, *engine]),
            Self::Close { engine } => out.extend([CLOSE, *engine]),
            Self::Discard { ticket } => {
                out.push(DISCARD);
                out.extend(ticket.to_le_bytes());
            }
            Self::Event { engine, event } => encode_event(*engine, event, out),
        }
    }

    /// `None` for bytes that [`encode`](Self::encode) did not write.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let mut r = Reader(bytes);
        let tag = r.u8()?;
        let command = match tag {
            OPEN => Self::Open { engine: r.u8()? },
            CLOSE => Self::Close { engine: r.u8()? },
            DISCARD => Self::Discard { ticket: r.u32()? },
            _ => {
                let engine = r.u8()?;
                let event = decode_event(tag, &mut r)?;
                Self::Event { engine, event }
            }
        };
        r.0.is_empty().then_some(command)
    }
}

fn encode_event(engine: u8, event: &SynthEvent<Handle>, out: &mut Vec<u8>) {
    let handle = |h: &Handle, out: &mut Vec<u8>| out.extend(h.ticket.to_le_bytes());
    let preset = |(bank, program): (u16, u16), out: &mut Vec<u8>| {
        out.extend(bank.to_le_bytes());
        out.extend(program.to_le_bytes());
    };
    let optional = |h: &Option<Box<Handle>>, out: &mut Vec<u8>| match h {
        Some(h) => {
            out.push(1);
            handle(h, out);
        }
        None => out.push(0),
    };
    match event {
        SynthEvent::SetGain(gain) => {
            out.extend([GAIN, engine]);
            out.extend(gain.to_le_bytes());
        }
        SynthEvent::Midi(midi) => {
            out.extend([MIDI, engine]);
            encode_midi(midi, out);
        }
        SynthEvent::SetDefaultBank(h) => {
            out.extend([DEFAULT_BANK, engine]);
            handle(h, out);
        }
        SynthEvent::SwapBank(h, p) => {
            out.extend([SWAP_BANK, engine]);
            preset(*p, out);
            optional(h, out);
        }
        SynthEvent::SelectPreset(bank, program) => {
            out.extend([SELECT, engine]);
            preset((*bank, *program), out);
        }
        SynthEvent::PreviewStart(h, p) => {
            out.extend([PREVIEW_START, engine]);
            preset(*p, out);
            optional(h, out);
        }
        SynthEvent::PreviewEnd => out.extend([PREVIEW_END, engine]),
        SynthEvent::SetTone {
            reverb,
            tuning,
            trim,
        } => {
            out.extend([TONE, engine]);
            for v in [
                reverb.roomsize,
                reverb.damp,
                reverb.width,
                reverb.level,
                *trim,
            ] {
                out.extend(v.to_le_bytes());
            }
            for cents in tuning.iter() {
                out.extend(cents.to_le_bytes());
            }
        }
    }
}

fn decode_event(tag: u8, r: &mut Reader) -> Option<SynthEvent<Handle>> {
    Some(match tag {
        GAIN => SynthEvent::SetGain(r.f32()?),
        MIDI => SynthEvent::Midi(decode_midi(r)?),
        DEFAULT_BANK => SynthEvent::SetDefaultBank(Box::new(r.handle()?)),
        SWAP_BANK => {
            let preset = (r.u16()?, r.u16()?);
            SynthEvent::SwapBank(r.optional_handle()?, preset)
        }
        SELECT => SynthEvent::SelectPreset(r.u16()?, r.u16()?),
        PREVIEW_START => {
            let preset = (r.u16()?, r.u16()?);
            SynthEvent::PreviewStart(r.optional_handle()?, preset)
        }
        PREVIEW_END => SynthEvent::PreviewEnd,
        TONE => {
            let reverb = ReverbSetting {
                roomsize: r.f32()?,
                damp: r.f32()?,
                width: r.f32()?,
                level: r.f32()?,
            };
            let trim = r.f32()?;
            let mut tuning = Box::new([0.0; 128]);
            for cents in tuning.iter_mut() {
                *cents = f64::from_le_bytes(r.array()?);
            }
            SynthEvent::SetTone {
                reverb,
                tuning,
                trim,
            }
        }
        _ => return None,
    })
}

/// Kind, channel and two data bytes.
fn encode_midi(event: &MidiEvent, out: &mut Vec<u8>) {
    use MidiEvent as E;
    let (kind, channel, a, b) = match *event {
        E::NoteOn { channel, key, vel } => (0, channel, key, vel),
        E::NoteOff { channel, key } => (1, channel, key, 0),
        E::ControlChange {
            channel,
            ctrl,
            value,
        } => (2, channel, ctrl, value),
        E::AllNotesOff { channel } => (3, channel, 0, 0),
        E::AllSoundOff { channel } => (4, channel, 0, 0),
        E::PitchBend { channel, value } => {
            let [low, high] = value.to_le_bytes();
            (5, channel, low, high)
        }
        E::ProgramChange {
            channel,
            program_id,
        } => (6, channel, program_id, 0),
        E::ChannelPressure { channel, value } => (7, channel, value, 0),
        E::PolyphonicKeyPressure {
            channel,
            key,
            value,
        } => (8, channel, key, value),
        E::SystemReset => (9, 0, 0, 0),
    };
    out.extend([kind, channel, a, b]);
}

fn decode_midi(r: &mut Reader) -> Option<MidiEvent> {
    use MidiEvent as E;
    let [kind, channel, a, b] = r.array()?;
    Some(match kind {
        0 => E::NoteOn {
            channel,
            key: a,
            vel: b,
        },
        1 => E::NoteOff { channel, key: a },
        2 => E::ControlChange {
            channel,
            ctrl: a,
            value: b,
        },
        3 => E::AllNotesOff { channel },
        4 => E::AllSoundOff { channel },
        5 => E::PitchBend {
            channel,
            value: u16::from_le_bytes([a, b]),
        },
        6 => E::ProgramChange {
            channel,
            program_id: a,
        },
        7 => E::ChannelPressure { channel, value: a },
        8 => E::PolyphonicKeyPressure {
            channel,
            key: a,
            value: b,
        },
        9 => E::SystemReset,
        _ => return None,
    })
}

struct Reader<'a>(&'a [u8]);

impl Reader<'_> {
    fn array<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.0.split_first_chunk::<N>()?;
        self.0 = rest;
        Some(*head)
    }

    fn u8(&mut self) -> Option<u8> {
        self.array::<1>().map(|[b]| b)
    }

    fn u16(&mut self) -> Option<u16> {
        self.array().map(u16::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.array().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Option<f32> {
        self.array().map(f32::from_le_bytes)
    }

    fn handle(&mut self) -> Option<Handle> {
        Some(Handle {
            ticket: self.u32()?,
        })
    }

    fn optional_handle(&mut self) -> Option<Option<Box<Handle>>> {
        match self.u8()? {
            0 => Some(None),
            _ => self.handle().map(|h| Some(Box::new(h))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn events() -> Vec<SynthEvent<Handle>> {
        use MidiEvent as E;
        let bank = || {
            Box::new(Handle {
                ticket: 0x0102_0304,
            })
        };
        let midi = [
            E::NoteOn {
                channel: 15,
                key: 127,
                vel: 1,
            },
            E::NoteOff {
                channel: 0,
                key: 21,
            },
            E::ControlChange {
                channel: 2,
                ctrl: 64,
                value: 127,
            },
            E::AllNotesOff { channel: 3 },
            E::AllSoundOff { channel: 4 },
            E::PitchBend {
                channel: 5,
                value: 16_383,
            },
            E::ProgramChange {
                channel: 6,
                program_id: 40,
            },
            E::ChannelPressure {
                channel: 7,
                value: 9,
            },
            E::PolyphonicKeyPressure {
                channel: 8,
                key: 60,
                value: 70,
            },
            E::SystemReset,
        ];
        let mut events: Vec<_> = midi.into_iter().map(SynthEvent::Midi).collect();
        events.extend([
            SynthEvent::SetGain(0.7),
            SynthEvent::SetDefaultBank(bank()),
            SynthEvent::SwapBank(Some(bank()), (128, 5)),
            SynthEvent::SwapBank(None, (0, 1)),
            SynthEvent::SelectPreset(8, 2),
            SynthEvent::PreviewStart(Some(bank()), (0, 4)),
            SynthEvent::PreviewStart(None, (0, 0)),
            SynthEvent::PreviewEnd,
            SynthEvent::SetTone {
                reverb: ReverbSetting {
                    roomsize: 0.9,
                    damp: 0.2,
                    width: 1.0,
                    level: 0.4,
                },
                tuning: Box::new(std::array::from_fn(|k| k as f64 * 99.5)),
                trim: 0.5,
            },
        ]);
        events
    }

    #[test]
    fn every_command_survives_the_round_trip() {
        let mut commands = vec![
            Command::Open { engine: 3 },
            Command::Close { engine: 250 },
            Command::Discard { ticket: 77 },
        ];
        commands.extend(
            events()
                .into_iter()
                .map(|event| Command::Event { engine: 2, event }),
        );
        for command in commands {
            let mut bytes = Vec::new();
            command.encode(&mut bytes);
            let back = Command::decode(&bytes).expect("decodes");
            let mut again = Vec::new();
            back.encode(&mut again);
            assert_eq!(bytes, again);
            // Nothing is left over and nothing is cut.
            assert!(Command::decode(&bytes[..bytes.len() - 1]).is_none());
            bytes.push(0);
            assert!(Command::decode(&bytes).is_none());
        }
    }

    #[test]
    fn values_arrive_as_they_left() {
        let mut bytes = Vec::new();
        Command::Event {
            engine: 1,
            event: SynthEvent::SwapBank(Some(Box::new(Handle { ticket: 9 })), (128, 300)),
        }
        .encode(&mut bytes);
        let Some(Command::Event {
            engine: 1,
            event: SynthEvent::SwapBank(Some(handle), (128, 300)),
        }) = Command::decode(&bytes)
        else {
            panic!("not what was sent");
        };
        assert_eq!(*handle, Handle { ticket: 9 });

        bytes.clear();
        let note = MidiEvent::NoteOn {
            channel: 1,
            key: 60,
            vel: 90,
        };
        Command::Event {
            engine: 0,
            event: SynthEvent::Midi(note),
        }
        .encode(&mut bytes);
        assert_eq!(bytes.len(), 6, "a note is a few bytes");
        let Some(Command::Event {
            event: SynthEvent::Midi(back),
            ..
        }) = Command::decode(&bytes)
        else {
            panic!("not a note");
        };
        assert!(back == note);
    }
}
