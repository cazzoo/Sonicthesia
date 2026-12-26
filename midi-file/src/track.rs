use midly::{MidiMessage, TrackEvent, TrackEventKind, num::u4};
use std::{collections::HashMap, sync::Arc, time::Duration};

use crate::tempo_track::TempoTrack;

#[derive(Debug, Clone)]
pub struct MidiEvent {
    pub channel: u8,
    pub timestamp: Duration,
    pub message: MidiMessage,
    pub track_id: usize,
    pub track_color_id: usize,
}

#[derive(Debug, Clone)]
pub struct ProgramEvent {
    pub channel: u8,
    pub timestamp: Duration,
    pub program: u8,
}

#[derive(Debug, Clone)]
pub struct MidiNote {
    pub start: Duration,
    pub end: Duration,
    pub duration: Duration,
    pub note: u8,
    pub velocity: u8,
    pub channel: u8,
    pub track_id: usize,
    pub track_color_id: usize,
}

#[derive(Debug, Clone)]
pub struct MidiTrack {
    // Translated notes with calculated timings
    pub notes: Arc<[MidiNote]>,

    pub events: Arc<[MidiEvent]>,

    pub track_id: usize,
    pub track_color_id: usize,

    pub programs: Arc<[ProgramEvent]>,
    pub has_drums: bool,
    pub has_other_than_drums: bool,
    /// The track's name, from its first TrackName meta event (trimmed, `None` when empty).
    pub name: Option<String>,
}

/// The first non-empty TrackName of `events`, read as UTF-8 with bad bytes replaced.
fn track_name(events: &[TrackEvent]) -> Option<String> {
    events.iter().find_map(|e| match e.kind {
        TrackEventKind::Meta(midly::MetaMessage::TrackName(bytes)) => {
            let name = String::from_utf8_lossy(bytes).trim().to_string();
            (!name.is_empty()).then_some(name)
        }
        _ => None,
    })
}

impl MidiTrack {
    pub fn new(
        track_id: usize,
        track_color_id: usize,
        tempo_track: &TempoTrack,
        track_events: &[TrackEvent],
    ) -> Self {
        let (events, builder) = build(track_id, track_color_id, tempo_track, track_events);
        builder.into_track(track_id, track_color_id, events, track_name(track_events))
    }

    /// The single track of a format-0 file as one track per channel that has notes, in
    /// channel order; `None` with notes on fewer than two channels. Events of a channel
    /// without notes go to the first track. The tracks have no name: a format-0 track name
    /// is the song's title.
    pub(crate) fn split_by_channel(
        tempo_track: &TempoTrack,
        track_events: &[TrackEvent],
    ) -> Option<Vec<Self>> {
        // Each channel builds its own notes, so one pitch held on two channels stays two.
        let mut builders: [EventsBuilder; 16] = Default::default();
        let mut pulses: u64 = 0;
        let events: Vec<MidiEvent> = track_events
            .iter()
            .filter_map(|event| {
                pulses += event.delta.as_int() as u64;
                match event.kind {
                    TrackEventKind::Midi { channel, message } => {
                        let timestamp = tempo_track.pulses_to_duration(pulses);
                        let builder = &mut builders[channel.as_int() as usize];
                        Some(builder.on_event(channel, message, timestamp, 0, 0))
                    }
                    _ => None,
                }
            })
            .collect();

        let channels: Vec<usize> = (0..16).filter(|c| !builders[*c].notes.is_empty()).collect();
        if channels.len() < 2 {
            return None;
        }
        // The track each channel's events go to.
        let mut target = [0usize; 16];
        for (id, c) in channels.iter().enumerate() {
            target[*c] = id;
        }

        let mut split: Vec<(Vec<MidiEvent>, EventsBuilder)> =
            channels.iter().map(|_| Default::default()).collect();
        for mut event in events {
            let id = target[event.channel as usize];
            event.track_id = id;
            event.track_color_id = id;
            if let MidiMessage::ProgramChange { program } = event.message {
                split[id].1.programs.push(ProgramEvent {
                    channel: event.channel,
                    timestamp: event.timestamp,
                    program: program.as_int(),
                });
            }
            split[id].0.push(event);
        }
        for (c, builder) in builders.into_iter().enumerate() {
            let id = target[c];
            let out = &mut split[id].1;
            out.has_drums |= builder.has_drums;
            out.has_other_than_drums |= builder.has_other_than_drums;
            out.notes.extend(builder.notes.into_iter().map(|mut n| {
                n.track_id = id;
                n.track_color_id = id;
                n
            }));
        }

        Some(
            split
                .into_iter()
                .enumerate()
                .map(|(id, (events, builder))| builder.into_track(id, id, events, None))
                .collect(),
        )
    }
}

struct NoteInfo {
    velocity: u8,
    channel: u8,
    timestamp: Duration,
}

impl EventsBuilder {
    fn into_track(
        self,
        track_id: usize,
        track_color_id: usize,
        events: Vec<MidiEvent>,
        name: Option<String>,
    ) -> MidiTrack {
        MidiTrack {
            track_id,
            track_color_id,
            notes: self.notes.into(),
            events: events.into(),
            programs: self.programs.into(),
            has_drums: self.has_drums,
            has_other_than_drums: self.has_other_than_drums,
            name,
        }
    }
}

#[derive(Default)]
struct EventsBuilder {
    programs: Vec<ProgramEvent>,
    has_drums: bool,
    has_other_than_drums: bool,

    active_notes: HashMap<u8, NoteInfo>,
    notes: Vec<MidiNote>,
}

impl EventsBuilder {
    fn build_notes(
        &mut self,
        channel: u4,
        message: &MidiMessage,
        timestamp: Duration,
        track_id: usize,
        track_color_id: usize,
    ) {
        let (key, velocity) = match message {
            MidiMessage::NoteOn { vel, key } => (key.as_int(), vel.as_int()),
            MidiMessage::NoteOff { vel, key } => (key.as_int(), vel.as_int()),
            _ => {
                return;
            }
        };

        if let Some(active) = self.active_notes.remove(&key) {
            let start = active.timestamp;
            let end = timestamp;
            let duration = end - start;

            let note = MidiNote {
                start,
                end,
                duration,
                note: key,
                velocity: active.velocity,
                channel: active.channel,
                track_id,
                track_color_id,
            };

            self.notes.push(note);
        }

        if let MidiMessage::NoteOn { .. } = message {
            let note = NoteInfo {
                channel: channel.as_int(),
                velocity,
                timestamp,
            };
            self.active_notes.insert(key, note);
        }
    }

    fn check_for_drums(&mut self, channel: u4) {
        if channel == 9 || channel == 15 {
            self.has_drums = true;
        } else {
            self.has_other_than_drums = true;
        }
    }

    fn on_event(
        &mut self,
        channel: u4,
        message: MidiMessage,
        timestamp: Duration,
        track_id: usize,
        track_color_id: usize,
    ) -> MidiEvent {
        let message = match message {
            midly::MidiMessage::NoteOn { key, vel } => {
                self.check_for_drums(channel);

                if vel.as_int() > 0 {
                    message
                } else {
                    midly::MidiMessage::NoteOff { key, vel }
                }
            }
            midly::MidiMessage::ProgramChange { program } => {
                self.programs.push(ProgramEvent {
                    timestamp,
                    channel: channel.as_int(),
                    program: program.as_int(),
                });
                message
            }
            message => message,
        };

        self.build_notes(channel, &message, timestamp, track_id, track_color_id);

        MidiEvent {
            channel: channel.as_int(),
            timestamp,
            message,
            track_id,
            track_color_id,
        }
    }
}

fn build(
    track_id: usize,
    track_color_id: usize,
    tempo_track: &TempoTrack,
    track_events: &[TrackEvent],
) -> (Vec<MidiEvent>, EventsBuilder) {
    let mut builder = EventsBuilder::default();

    let mut pulses: u64 = 0;
    let events = track_events
        .iter()
        .filter_map(|event| {
            pulses += event.delta.as_int() as u64;
            match event.kind {
                TrackEventKind::Midi { channel, message } => {
                    let timestamp = tempo_track.pulses_to_duration(pulses);
                    Some(builder.on_event(channel, message, timestamp, track_id, track_color_id))
                }
                _ => None,
            }
        })
        .collect();

    (events, builder)
}
