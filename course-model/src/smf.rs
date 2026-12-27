//! Render lesson notes to an in-memory two-hand Standard MIDI File.

use midly::{
    Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind,
    num::{u4, u7, u15, u24, u28},
};

use midi_file::{MidiNote, MidiTrack};

const TICKS_PER_QUARTER: u16 = 480;

/// The General MIDI percussion channel (0-based): never played by a hand.
pub const DRUM_CHANNEL: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Hand {
    Right,
    Left,
}

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct LessonNote {
    pub hand: Hand,
    pub pitch: u8,
    pub start_beats: f32,
    pub len_beats: f32,
    pub velocity: u8,
}

fn beats_to_ticks(beats: f32) -> u32 {
    (beats.max(0.0) * TICKS_PER_QUARTER as f32).round() as u32
}

/// Build one hand's track: note on/off events sorted by time, as delta times.
fn hand_track<'a>(
    notes: &[LessonNote],
    hand: Hand,
    channel: u8,
    title: Option<&'a str>,
    head: Vec<TrackEvent<'a>>,
) -> Vec<TrackEvent<'a>> {
    // (tick, is_on, pitch, velocity); offs sort before ons at the same tick.
    let mut abs: Vec<(u32, bool, u8, u8)> = Vec::new();
    for n in notes.iter().filter(|n| n.hand == hand) {
        let on = beats_to_ticks(n.start_beats);
        let off = on + beats_to_ticks(n.len_beats).max(1);
        abs.push((on, true, n.pitch, n.velocity));
        abs.push((off, false, n.pitch, 0));
    }
    abs.sort_by_key(|&(tick, is_on, pitch, _)| (tick, is_on, pitch));

    let mut events = Vec::with_capacity(abs.len() + 2);
    let name: &[u8] = match (title, hand) {
        (Some(t), _) => t.as_bytes(),
        (None, Hand::Right) => b"Right hand",
        (None, Hand::Left) => b"Left hand",
    };
    events.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::TrackName(name)),
    });
    events.extend(head);
    let mut last = 0;
    for (tick, is_on, pitch, vel) in abs {
        let message = if is_on {
            MidiMessage::NoteOn {
                key: u7::new(pitch & 0x7f),
                vel: u7::new(vel.clamp(1, 127)),
            }
        } else {
            MidiMessage::NoteOff {
                key: u7::new(pitch & 0x7f),
                vel: u7::new(0),
            }
        };
        events.push(TrackEvent {
            delta: u28::new(tick - last),
            kind: TrackEventKind::Midi {
                channel: u4::new(channel),
                message,
            },
        });
        last = tick;
    }
    events.push(TrackEvent {
        delta: u28::new(0),
        kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
    });
    events
}

/// Format 1 file: tempo track, right hand (channel 0), left hand (channel 1); 480 ticks per quarter.
pub fn render_smf(notes: &[LessonNote], bpm: f32, beats_per_bar: u8) -> Vec<u8> {
    let bpm = if bpm.is_finite() && bpm > 0.0 {
        bpm
    } else {
        60.0
    };
    let micros_per_quarter = (60_000_000.0 / bpm).round() as u32;

    let tempo = vec![
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(
                micros_per_quarter.min(0xff_ffff),
            ))),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(beats_per_bar.max(1), 2, 24, 8)),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::EndOfTrack),
        },
    ];

    let smf = Smf {
        header: Header::new(
            Format::Parallel,
            Timing::Metrical(u15::new(TICKS_PER_QUARTER)),
        ),
        tracks: vec![
            tempo,
            hand_track(notes, Hand::Right, 0, None, Vec::new()),
            hand_track(notes, Hand::Left, 1, None, Vec::new()),
        ],
    };

    let mut out = Vec::new();
    smf.write_std(&mut out)
        .expect("writing an SMF to a Vec cannot fail");
    out
}

/// Tempo, metre and title for a file written by [`render_smf_with`] and read by [`read_smf`].
#[derive(Debug, Clone, PartialEq)]
pub struct SmfMeta {
    pub bpm: f32,
    pub numerator: u8,
    /// 4 or 8.
    pub denominator: u8,
    pub title: Option<String>,
    pub artist: Option<String>,
}

/// Format 1 file, two tracks: right hand (channel 0) then left hand (channel 1). Track 0 also
/// carries the tempo, the time signature, the title (track name) and the artist (text).
pub fn render_smf_with(notes: &[LessonNote], meta: &SmfMeta) -> Vec<u8> {
    let bpm = if meta.bpm.is_finite() && meta.bpm > 0.0 {
        meta.bpm
    } else {
        60.0
    };
    let micros_per_quarter = ((60_000_000.0 / bpm).round() as u32).min(0xff_ffff);
    let denominator = if meta.denominator == 8 { 8u8 } else { 4 };
    let power = denominator.trailing_zeros() as u8;

    let mut head = vec![
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Tempo(u24::new(micros_per_quarter))),
        },
        TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::TimeSignature(
                meta.numerator.max(1),
                power,
                24,
                8,
            )),
        },
    ];
    if let Some(artist) = &meta.artist {
        head.push(TrackEvent {
            delta: u28::new(0),
            kind: TrackEventKind::Meta(MetaMessage::Text(artist.as_bytes())),
        });
    }

    let smf = Smf {
        header: Header::new(
            Format::Parallel,
            Timing::Metrical(u15::new(TICKS_PER_QUARTER)),
        ),
        tracks: vec![
            hand_track(notes, Hand::Right, 0, meta.title.as_deref(), head),
            hand_track(notes, Hand::Left, 1, None, Vec::new()),
        ],
    };
    let mut out = Vec::new();
    smf.write_std(&mut out)
        .expect("writing an SMF to a Vec cannot fail");
    out
}

/// Reads notes and metadata back. A file whose notes are on two tracks gives the first track to
/// the right hand and the second to the left; notes on one track are split at middle C. The
/// first tempo and time signature win (120 BPM, 4/4 when absent).
pub fn read_smf(bytes: &[u8]) -> Result<(Vec<LessonNote>, SmfMeta), String> {
    let smf = Smf::parse(bytes).map_err(|e| e.to_string())?;
    let tpq = match smf.header.timing {
        Timing::Metrical(t) if t.as_int() > 0 => t.as_int() as f32,
        _ => return Err("unsupported timing".into()),
    };
    let mut meta = SmfMeta {
        bpm: 120.0,
        numerator: 4,
        denominator: 4,
        title: None,
        artist: None,
    };
    let (mut tempo_seen, mut sig_seen) = (false, false);
    // Per track: (start tick, end tick, pitch, velocity).
    let mut per_track: Vec<Vec<(u32, u32, u8, u8)>> = Vec::new();
    for (index, track) in smf.tracks.iter().enumerate() {
        let mut tick = 0u32;
        let mut open: Vec<(u8, u8, u32, u8)> = Vec::new(); // channel, key, start, velocity
        let mut done = Vec::new();
        for ev in track {
            tick = tick.saturating_add(ev.delta.as_int());
            match ev.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(t)) if !tempo_seen && t.as_int() > 0 => {
                    tempo_seen = true;
                    meta.bpm = (6_000_000_000.0 / t.as_int() as f64).round() as f32 / 100.0;
                }
                TrackEventKind::Meta(MetaMessage::TimeSignature(n, d, _, _)) if !sig_seen => {
                    sig_seen = true;
                    meta.numerator = n.max(1);
                    meta.denominator = 1u8.checked_shl(d as u32).unwrap_or(4);
                }
                TrackEventKind::Meta(MetaMessage::TrackName(name)) if index == 0 => {
                    let name = String::from_utf8_lossy(name).into_owned();
                    if meta.title.is_none() && name != "Right hand" && !name.is_empty() {
                        meta.title = Some(name);
                    }
                }
                TrackEventKind::Meta(MetaMessage::Text(text)) if index == 0 => {
                    if meta.artist.is_none() {
                        meta.artist = Some(String::from_utf8_lossy(text).into_owned());
                    }
                }
                TrackEventKind::Midi { channel, message } => {
                    let channel = channel.as_int();
                    match message {
                        MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                            open.push((channel, key.as_int(), tick, vel.as_int()));
                        }
                        MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                            let k = key.as_int();
                            if let Some(i) = open.iter().position(|o| o.0 == channel && o.1 == k) {
                                let (_, _, start, vel) = open.remove(i);
                                done.push((start, tick, k, vel));
                            }
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }
        for (_, k, start, vel) in open {
            done.push((start, tick, k, vel));
        }
        per_track.push(done);
    }
    let with_notes: Vec<&Vec<(u32, u32, u8, u8)>> =
        per_track.iter().filter(|t| !t.is_empty()).collect();
    let single = with_notes.len() == 1;
    let mut notes = Vec::new();
    for (i, track) in with_notes.iter().enumerate() {
        for &(start, end, pitch, velocity) in track.iter() {
            let hand = if single {
                if pitch >= 60 { Hand::Right } else { Hand::Left }
            } else if i == 0 {
                Hand::Right
            } else {
                Hand::Left
            };
            notes.push(LessonNote {
                hand,
                pitch,
                start_beats: start as f32 / tpq,
                len_beats: end.saturating_sub(start) as f32 / tpq,
                velocity,
            });
        }
    }
    notes.sort_by(|a, b| {
        a.start_beats
            .total_cmp(&b.start_beats)
            .then(a.pitch.cmp(&b.pitch))
    });
    Ok((notes, meta))
}

/// Track ids (right, left) when the song has exactly two parts with notes; the part with the
/// higher average pitch is the right hand. Drum notes (channel 9) are no part.
pub fn two_part_map(tracks: &[MidiTrack]) -> Option<(usize, usize)> {
    let parts: Vec<(usize, f32)> = tracks
        .iter()
        .filter_map(|t| {
            let (mut id, mut sum, mut count) = (0, 0.0, 0u32);
            for n in t.notes.iter().filter(|n| n.channel != DRUM_CHANNEL) {
                id = n.track_id;
                sum += n.note as f32;
                count += 1;
            }
            (count > 0).then(|| (id, sum / count as f32))
        })
        .collect();
    match parts.as_slice() {
        [a, b] if a.1 >= b.1 => Some((a.0, b.0)),
        [a, b] => Some((b.0, a.0)),
        _ => None,
    }
}

/// Which hand plays `note`: by track when the song has two parts, else split at middle C.
pub fn hand_for(note: &MidiNote, two_part_map: Option<(usize, usize)>) -> Hand {
    match two_part_map {
        Some((rh, _)) if note.track_id == rh => Hand::Right,
        Some((_, lh)) if note.track_id == lh => Hand::Left,
        _ if note.note >= 60 => Hand::Right,
        _ => Hand::Left,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> Vec<LessonNote> {
        let n = |hand, pitch, start_beats, len_beats, velocity| LessonNote {
            hand,
            pitch,
            start_beats,
            len_beats,
            velocity,
        };
        vec![
            n(Hand::Right, 64, 0.0, 1.0, 90),
            n(Hand::Left, 48, 0.5, 2.0, 70),
            n(Hand::Right, 67, 1.25, 0.5, 100),
        ]
    }

    #[test]
    fn render_smf_unchanged_bytes() {
        const EXPECTED: &str = "4d546864000000060001000301e04d54726b0000001300ff51030927c000ff58040302180800ff2f004d54726b0000002400ff030a52696768742068616e640090405a836080400078904364817080430000ff2f004d54726b0000001b00ff03094c6566742068616e648170913046874081300000ff2f00";
        let hex: String = render_smf(&fixture(), 100.0, 3)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hex, EXPECTED);
    }

    fn round_trip(numerator: u8, denominator: u8) {
        let meta = SmfMeta {
            bpm: 90.0,
            numerator,
            denominator,
            title: Some("My tune".into()),
            artist: Some("Me".into()),
        };
        let bytes = render_smf_with(&fixture(), &meta);
        let (mut notes, got) = read_smf(&bytes).unwrap();
        assert_eq!(got, meta);
        let mut want = fixture();
        want.sort_by(|a, b| a.start_beats.total_cmp(&b.start_beats));
        notes.sort_by(|a, b| a.start_beats.total_cmp(&b.start_beats));
        assert_eq!(notes, want);
    }

    #[test]
    fn smf_round_trip_meta_and_hands() {
        round_trip(4, 4);
        round_trip(6, 8);
    }

    #[test]
    fn read_single_track_splits_at_middle_c() {
        let meta = SmfMeta {
            bpm: 120.0,
            numerator: 4,
            denominator: 4,
            title: None,
            artist: None,
        };
        let one_hand: Vec<LessonNote> = fixture()
            .into_iter()
            .map(|mut n| {
                n.hand = Hand::Right;
                n
            })
            .collect();
        // Right-hand track only: the left-hand track is empty, so the file has one note track.
        let bytes = render_smf_with(&one_hand, &meta);
        let (notes, got) = read_smf(&bytes).unwrap();
        assert_eq!(got, meta);
        let hand_of = |p| notes.iter().find(|n| n.pitch == p).unwrap().hand;
        assert_eq!(hand_of(48), Hand::Left);
        assert_eq!(hand_of(64), Hand::Right);
        assert_eq!(hand_of(67), Hand::Right);
    }

    #[test]
    fn from_bytes_matches_new() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../test.mid");
        let data = std::fs::read(&path).unwrap();
        let a = midi_file::MidiFile::new(&path).unwrap();
        let b = midi_file::MidiFile::from_bytes("test.mid", &data).unwrap();
        let count = |f: &midi_file::MidiFile| f.tracks.iter().map(|t| t.notes.len()).sum::<usize>();
        assert!(count(&a) > 0);
        assert_eq!(count(&a), count(&b));
        assert_eq!(a.name, b.name);
    }
}
