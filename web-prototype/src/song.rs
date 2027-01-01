//! The built-in song: Beethoven's "Ode to Joy" (public domain), two tracks, C major.

use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, Track, TrackEvent, TrackEventKind,
    num::{u4, u7, u15, u24, u28},
};

const TICKS_PER_QUARTER: u16 = 480;
const BPM: u32 = 100;
/// A silent 4/4 bar before the first note, so the player sees the notes coming.
const LEAD_IN_TICKS: u32 = 4 * TICKS_PER_QUARTER as u32;

// Note lengths in eighths.
const E8: u32 = 1;
const Q: u32 = 2;
const DQ: u32 = 3;
const H: u32 = 4;
const W: u32 = 8;

/// Notes sounding together, and how long they last.
type Step = (&'static [u8], u32);

const G3: u8 = 55;
const C4: u8 = 60;
const D4: u8 = 62;
const E4: u8 = 64;
const F4: u8 = 65;
const G4: u8 = 67;

const OPENING: &[Step] = &[
    (&[E4], Q),
    (&[E4], Q),
    (&[F4], Q),
    (&[G4], Q),
    (&[G4], Q),
    (&[F4], Q),
    (&[E4], Q),
    (&[D4], Q),
    (&[C4], Q),
    (&[C4], Q),
    (&[D4], Q),
    (&[E4], Q),
];
const FIRST_ENDING: &[Step] = &[(&[E4], DQ), (&[D4], E8), (&[D4], H)];
const SECOND_ENDING: &[Step] = &[(&[D4], DQ), (&[C4], E8), (&[C4], H)];
#[rustfmt::skip]
const BRIDGE: &[Step] = &[
    (&[D4], Q), (&[D4], Q), (&[E4], Q), (&[C4], Q),
    (&[D4], Q), (&[E4], E8), (&[F4], E8), (&[E4], Q), (&[C4], Q),
    (&[D4], Q), (&[E4], E8), (&[F4], E8), (&[E4], Q), (&[D4], Q),
    (&[C4], Q), (&[D4], Q), (&[G3], H),
];

const LOW_C: Step = (&[48, 55], W);
const LOW_G: Step = (&[43, 55], W);
const LEFT_OPENING: &[Step] = &[LOW_C, LOW_G, LOW_C, LOW_G];
const LEFT_SECOND: &[Step] = &[LOW_C, LOW_G, LOW_C, (&[43, 55], H), (&[48, 52], H)];
const LEFT_BRIDGE: &[Step] = &[LOW_G, LOW_C, LOW_G, (&[43, 50], W)];

fn event(delta: u32, kind: TrackEventKind<'static>) -> TrackEvent<'static> {
    TrackEvent {
        delta: u28::new(delta),
        kind,
    }
}

fn track(name: &'static str, channel: u8, velocity: u8, parts: &[&[Step]]) -> Track<'static> {
    let midi = |delta, message| {
        event(
            delta,
            TrackEventKind::Midi {
                channel: u4::new(channel),
                message,
            },
        )
    };
    let mut events = vec![event(
        0,
        TrackEventKind::Meta(MetaMessage::TrackName(name.as_bytes())),
    )];
    let mut rest = LEAD_IN_TICKS;
    for &(keys, eighths) in parts.iter().copied().flatten() {
        for &key in keys {
            events.push(midi(
                std::mem::take(&mut rest),
                MidiMessage::NoteOn {
                    key: u7::new(key),
                    vel: u7::new(velocity),
                },
            ));
        }
        let mut delta = eighths * u32::from(TICKS_PER_QUARTER) / 2;
        for &key in keys {
            events.push(midi(
                delta,
                MidiMessage::NoteOff {
                    key: u7::new(key),
                    vel: u7::new(0),
                },
            ));
            delta = 0;
        }
    }
    events.push(event(0, TrackEventKind::Meta(MetaMessage::EndOfTrack)));
    events
}

/// "Ode to Joy" as the bytes of a format-1 MIDI file.
pub fn ode_to_joy() -> Vec<u8> {
    let mut right = track(
        "Right hand",
        0,
        84,
        &[
            OPENING,
            FIRST_ENDING,
            OPENING,
            SECOND_ENDING,
            BRIDGE,
            OPENING,
            SECOND_ENDING,
        ],
    );
    // Tempo and time signature (4/4) live at the start of the first track.
    right.insert(
        0,
        event(
            0,
            TrackEventKind::Meta(MetaMessage::Tempo(u24::new(60_000_000 / BPM))),
        ),
    );
    right.insert(
        1,
        event(
            0,
            TrackEventKind::Meta(MetaMessage::TimeSignature(4, 2, 24, 8)),
        ),
    );
    let left = track(
        "Left hand",
        0,
        62,
        &[LEFT_OPENING, LEFT_SECOND, LEFT_BRIDGE, LEFT_SECOND],
    );

    let smf = Smf {
        header: Header::new(
            Format::Parallel,
            Timing::Metrical(u15::new(TICKS_PER_QUARTER)),
        ),
        tracks: vec![right, left],
    };
    let mut bytes = Vec::new();
    smf.write_std(&mut bytes)
        .expect("writing to a Vec cannot fail");
    bytes
}
