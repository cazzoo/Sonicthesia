use crate::{MidiTrack, program_track::ProgramTrack, tempo_track::TempoTrack};
use midly::{Format, Smf, Timing};
use std::{fs, path::Path, sync::Arc};

#[derive(Debug, Clone)]
pub struct MidiFile {
    pub name: String,
    pub format: Format,
    pub tracks: Arc<[MidiTrack]>,
    pub program_track: ProgramTrack,
    pub tempo_track: TempoTrack,
    pub measures: Arc<[std::time::Duration]>,
    /// Time signature changes in pulse order; empty means 4/4 throughout.
    pub time_signatures: Arc<[TimeSignatureEvent]>,
    /// Key signature changes in pulse order; empty when the file states none.
    pub key_signatures: Arc<[KeySignatureEvent]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimeSignatureEvent {
    pub absolute_pulses: u64,
    pub numerator: u8,
    /// Denominator as a note value (4 = quarter note).
    pub denominator: u8,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeySignatureEvent {
    pub absolute_pulses: u64,
    /// Sharps when positive, flats when negative (-7 to 7).
    pub fifths: i8,
    pub minor: bool,
}

/// The key signatures of all tracks; the last one wins at one pulse.
fn parse_key_signatures(tracks: &[Vec<midly::TrackEvent>]) -> Vec<KeySignatureEvent> {
    let mut found: std::collections::BTreeMap<u64, KeySignatureEvent> = Default::default();
    for events in tracks {
        let mut pulses = 0u64;
        for e in events {
            pulses += e.delta.as_int() as u64;
            if let midly::TrackEventKind::Meta(midly::MetaMessage::KeySignature(fifths, minor)) =
                e.kind
                && (-7..=7).contains(&fifths)
            {
                found.insert(
                    pulses,
                    KeySignatureEvent {
                        absolute_pulses: pulses,
                        fifths,
                        minor,
                    },
                );
            }
        }
    }
    found.into_values().collect()
}

fn parse_time_signatures(tracks: &[Vec<midly::TrackEvent>]) -> Vec<TimeSignatureEvent> {
    let mut found: std::collections::BTreeMap<u64, TimeSignatureEvent> = Default::default();
    for events in tracks {
        let mut pulses = 0u64;
        for e in events {
            pulses += e.delta.as_int() as u64;
            if let midly::TrackEventKind::Meta(midly::MetaMessage::TimeSignature(n, d, _, _)) =
                &e.kind
                && *n > 0
                && *d < 8
            {
                found.insert(
                    pulses,
                    TimeSignatureEvent {
                        absolute_pulses: pulses,
                        numerator: *n,
                        denominator: 1u8 << *d,
                    },
                );
            }
        }
    }
    found.into_values().collect()
}

impl MidiFile {
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self, String> {
        let name = path
            .as_ref()
            .file_name()
            .ok_or(String::from("File not found"))?
            .to_string_lossy()
            .to_string();

        let data = match fs::read(path) {
            Ok(buff) => buff,
            Err(_) => return Err(String::from("Could Not Open File")),
        };

        Self::from_bytes(&name, &data)
    }

    /// Parse a MIDI file already held in memory.
    pub fn from_bytes(name: &str, data: &[u8]) -> Result<Self, String> {
        let name = name.to_string();

        let smf = match Smf::parse(data) {
            Ok(smf) => smf,
            Err(_) => return Err(String::from("Midi Parsing Error (midly lib)")),
        };

        let u_per_quarter_note: u16 = match smf.header.timing {
            Timing::Metrical(t) => t.as_int(),
            Timing::Timecode(_fps, _u) => {
                return Err(String::from("Midi With Timecode Timing, Not Supported!"));
            }
        };

        if smf.tracks.is_empty() {
            return Err(String::from("Midi File Has No Tracks"));
        }

        let tempo_track = TempoTrack::build(&smf.tracks, u_per_quarter_note);

        let mut track_color_id = 0;
        let tracks: Vec<MidiTrack> = smf
            .tracks
            .iter()
            .enumerate()
            .map(|(id, events)| {
                let track = MidiTrack::new(id, track_color_id, &tempo_track, events);

                if !track.notes.is_empty() {
                    track_color_id += 1;
                }

                track
            })
            .collect();

        let measures = {
            let last_note_end = tracks
                .iter()
                .fold(std::time::Duration::ZERO, |last, track| {
                    if let Some(note) = track.notes.last() {
                        last.max(note.start + note.duration)
                    } else {
                        last
                    }
                });

            let mut masures = Vec::new();
            let mut time = std::time::Duration::ZERO;
            let mut id = 0;
            while time <= last_note_end {
                time = tempo_track.pulses_to_duration(id * u_per_quarter_note as u64 * 4);
                masures.push(time);
                id += 1;
            }

            masures
        };

        // Built before the split below: the program map accumulates in time order only
        // within one track.
        let program_track = ProgramTrack::new(&tracks);
        // A format-0 file holds every part in one track: give each channel its own.
        let tracks = match (smf.header.format, smf.tracks.as_slice()) {
            (Format::SingleTrack, [only]) => {
                MidiTrack::split_by_channel(&tempo_track, only).unwrap_or(tracks)
            }
            _ => tracks,
        };
        let time_signatures = parse_time_signatures(&smf.tracks);
        let key_signatures = parse_key_signatures(&smf.tracks);

        Ok(Self {
            name,
            format: smf.header.format,
            tracks: tracks.into(),
            program_track,
            tempo_track,
            measures: measures.into(),
            time_signatures: time_signatures.into(),
            key_signatures: key_signatures.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_signatures_parsed() {
        // Format 0, 1 track, 480 ppq: 3/4 at 0, then 6/8 at one beat, then end.
        let mut data = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x01\xe0".to_vec();
        let track: Vec<u8> = vec![
            0x00, 0xff, 0x58, 0x04, 3, 2, 24, 8, //
            0x83, 0x60, 0xff, 0x58, 0x04, 6, 3, 24, 8, // delta 480
            0x00, 0xff, 0x2f, 0x00,
        ];
        data.extend_from_slice(b"MTrk");
        data.extend_from_slice(&(track.len() as u32).to_be_bytes());
        data.extend_from_slice(&track);
        let f = MidiFile::from_bytes("x", &data).unwrap();
        assert_eq!(
            f.time_signatures.as_ref(),
            &[
                TimeSignatureEvent {
                    absolute_pulses: 0,
                    numerator: 3,
                    denominator: 4
                },
                TimeSignatureEvent {
                    absolute_pulses: 480,
                    numerator: 6,
                    denominator: 8
                },
            ]
        );
    }

    #[test]
    fn key_signatures_parsed() {
        // Two tracks: the later one wins at pulse 0; 8 sharps is no key.
        let mut data = b"MThd\x00\x00\x00\x06\x00\x01\x00\x02\x01\xe0".to_vec();
        let first: Vec<u8> = vec![
            0x00, 0xff, 0x59, 0x02, 2, 0, //
            0x83, 0x60, 0xff, 0x59, 0x02, 8, 0, // delta 480
            0x00, 0xff, 0x2f, 0x00,
        ];
        let second: Vec<u8> = vec![
            0x00, 0xff, 0x59, 0x02, 0xfd, 1, // three flats, minor
            0x87, 0x40, 0xff, 0x59, 0x02, 1, 0, // delta 960
            0x00, 0xff, 0x2f, 0x00,
        ];
        for track in [first, second] {
            data.extend_from_slice(b"MTrk");
            data.extend_from_slice(&(track.len() as u32).to_be_bytes());
            data.extend_from_slice(&track);
        }
        let f = MidiFile::from_bytes("x", &data).unwrap();
        let key = |absolute_pulses, fifths, minor| KeySignatureEvent {
            absolute_pulses,
            fifths,
            minor,
        };
        assert_eq!(
            f.key_signatures.as_ref(),
            &[key(0, -3, true), key(960, 1, false)]
        );
    }

    #[test]
    fn no_key_signature_is_empty() {
        let f = format_0(&[(0, 0x90, 60, Some(80)), (10, 0x80, 60, Some(0))]);
        assert!(f.key_signatures.is_empty());
    }

    /// A format-0 file of `events`: (delta ticks < 128, status, data1, data2).
    fn format_0(events: &[(u8, u8, u8, Option<u8>)]) -> MidiFile {
        let mut track: Vec<u8> = vec![0x00, 0xff, 0x03, 4, b'S', b'o', b'n', b'g'];
        for &(delta, status, a, b) in events {
            track.extend([delta, status, a]);
            track.extend(b);
        }
        track.extend([0x00, 0xff, 0x2f, 0x00]);
        let mut data = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x01\xe0".to_vec();
        data.extend_from_slice(b"MTrk");
        data.extend_from_slice(&(track.len() as u32).to_be_bytes());
        data.extend_from_slice(&track);
        MidiFile::from_bytes("x", &data).unwrap()
    }

    #[test]
    fn a_format_0_file_gets_one_track_per_channel() {
        // Program 40 (violin) on channel 1, 0 on channel 0, a controller on channel 5 which
        // has no notes. Middle C is held on both channels at once.
        let f = format_0(&[
            (0, 0xC1, 40, None),
            (0, 0xC0, 0, None),
            (0, 0xB5, 7, Some(100)),
            (0, 0x91, 60, Some(70)),
            (10, 0x90, 60, Some(80)),
            (10, 0x80, 60, Some(0)),
            (10, 0x81, 60, Some(0)),
            (0, 0x91, 67, Some(70)),
            (10, 0x81, 67, Some(0)),
        ]);
        assert_eq!(f.tracks.len(), 2);
        let pitches = |t: &MidiTrack| t.notes.iter().map(|n| n.note).collect::<Vec<_>>();
        assert_eq!(pitches(&f.tracks[0]), [60]);
        assert_eq!(pitches(&f.tracks[1]), [60, 67]);
        assert!(f.tracks[1].notes[0].duration > f.tracks[0].notes[0].duration);
        for (id, t) in f.tracks.iter().enumerate() {
            assert_eq!((t.track_id, t.track_color_id, &t.name), (id, id, &None));
            assert!(
                t.notes
                    .iter()
                    .all(|n| n.track_id == id && n.channel == id as u8)
            );
            assert!(t.events.iter().all(|e| e.track_id == id));
        }
        assert_eq!(
            crate::track_instrument(&f.tracks[0]),
            "Acoustic Grand Piano"
        );
        assert_eq!(crate::track_instrument(&f.tracks[1]), "Violin");
        assert_eq!(f.tracks[1].programs.len(), 1);
        assert_eq!(f.tracks.iter().map(|t| t.events.len()).sum::<usize>(), 9);
        assert!(f.tracks[0].events.iter().any(|e| e.channel == 5));
    }

    #[test]
    fn only_channel_10_is_drums() {
        let drums = |channel: u8| {
            let f = format_0(&[
                (0, 0x90 | channel, 60, Some(80)),
                (10, 0x80 | channel, 60, Some(0)),
            ]);
            (f.tracks[0].has_drums, f.tracks[0].has_other_than_drums)
        };
        assert_eq!(drums(9), (true, false));
        assert_eq!(drums(15), (false, true));
    }

    #[test]
    fn a_one_channel_format_0_file_is_unchanged() {
        let f = format_0(&[(0, 0x90, 60, Some(80)), (10, 0x80, 60, Some(0))]);
        assert_eq!(f.tracks.len(), 1);
        assert_eq!(f.tracks[0].name.as_deref(), Some("Song"));
    }

    #[test]
    fn splitting_leaves_the_measures_as_they_were() {
        // The same notes on two channels, then on one.
        let events = |second: u8| {
            let mut e = vec![(0u8, 0x90, 60, Some(80u8))];
            e.extend(std::iter::repeat_n((127u8, 0xB0u8, 1u8, Some(0u8)), 40));
            e.push((0, 0x80, 60, Some(0)));
            e.push((0, 0x90 | second, 62, Some(80)));
            e.push((100, 0x80 | second, 62, Some(0)));
            e
        };
        let (split, whole) = (format_0(&events(1)), format_0(&events(0)));
        assert_eq!((split.tracks.len(), whole.tracks.len()), (2, 1));
        assert!(split.measures.len() > 2);
        assert_eq!(split.measures, whole.measures);
    }

    #[test]
    fn from_bytes_rejects_garbage() {
        assert!(MidiFile::from_bytes("x", b"not midi").is_err());
    }
}
