use midi_file::{
    MidiNote, TrackRole,
    midly::{
        Format, Header, MetaMessage, MidiMessage, Smf, Timing, TrackEvent, TrackEventKind,
        num::{u4, u7, u15, u24, u28},
    },
};

use super::*;

const PPQ: u32 = 480;
/// Pulses of a 16th and of a quarter.
const S: u32 = PPQ / 4;
const Q: u32 = PPQ;
/// Pulses per second at 120 BPM.
const PPS: f32 = 960.0;

/// (start, length, pitch) in pulses.
pub(crate) type N = (u32, u32, u8);

#[derive(Default)]
pub(crate) struct Song {
    pub(crate) right: Vec<N>,
    pub(crate) left: Vec<N>,
    /// (pulse, numerator, denominator).
    pub(crate) time: Vec<(u32, u8, u8)>,
    /// (pulse, fifths, minor).
    pub(crate) keys: Vec<(u32, i8, bool)>,
    /// (pulse, microseconds a quarter), after the 120 BPM of the start.
    pub(crate) tempo: Vec<(u32, u32)>,
}

impl Song {
    /// A 120 BPM file: a track of signatures, then the right and the left hand.
    pub(crate) fn file(&self) -> MidiFile {
        let meta = |kind| TrackEventKind::Meta(kind);
        let mut first: Vec<(u32, u8, TrackEventKind)> =
            vec![(0, 0, meta(MetaMessage::Tempo(u24::new(500_000))))];
        for &(at, n, d) in &self.time {
            let d = d.trailing_zeros() as u8;
            first.push((at, 0, meta(MetaMessage::TimeSignature(n, d, 24, 8))));
        }
        for &(at, micros) in &self.tempo {
            first.push((at, 0, meta(MetaMessage::Tempo(u24::new(micros)))));
        }
        for &(at, fifths, minor) in &self.keys {
            first.push((at, 0, meta(MetaMessage::KeySignature(fifths, minor))));
        }
        let hand = |notes: &[N]| {
            let midi = |message| TrackEventKind::Midi {
                channel: u4::new(0),
                message,
            };
            notes
                .iter()
                .flat_map(|&(start, len, pitch)| {
                    let key = u7::new(pitch);
                    let vel = u7::new(80);
                    [
                        (start, 1, midi(MidiMessage::NoteOn { key, vel })),
                        // A note of no length ends after it starts, at the same pulse.
                        (
                            start + len,
                            if len == 0 { 2 } else { 0 },
                            midi(MidiMessage::NoteOff { key, vel }),
                        ),
                    ]
                })
                .collect::<Vec<_>>()
        };
        let tracks = [first, hand(&self.right), hand(&self.left)]
            .into_iter()
            .map(|mut events| {
                events.sort_by_key(|e| (e.0, e.1));
                let mut at = 0;
                let mut track: Vec<TrackEvent> = events
                    .into_iter()
                    .map(|(tick, _, kind)| {
                        let delta = u28::new(tick - at);
                        at = tick;
                        TrackEvent { delta, kind }
                    })
                    .collect();
                track.push(TrackEvent {
                    delta: u28::new(0),
                    kind: meta(MetaMessage::EndOfTrack),
                });
                track
            })
            .collect();
        let smf = Smf {
            header: Header::new(Format::Parallel, Timing::Metrical(u15::new(PPQ as u16))),
            tracks,
        };
        let mut bytes = Vec::new();
        smf.write_std(&mut bytes).unwrap();
        MidiFile::from_bytes("t", &bytes).unwrap()
    }

    pub(crate) fn sheet(&self) -> Sheet {
        let file = self.file();
        let hands =
            HandMap::with_roles(&file, &[TrackRole::Auto, TrackRole::Right, TrackRole::Left]);
        build(&file, &hands)
    }
}

pub(crate) fn right(notes: &[N]) -> Song {
    Song {
        right: notes.to_vec(),
        ..Song::default()
    }
}

/// Notes one after the other from `from`: (length, pitch); pitch 0 is a silence.
fn line(from: u32, notes: &[(u32, u8)]) -> Vec<N> {
    let mut at = from;
    let mut out = Vec::new();
    for &(len, pitch) in notes {
        if pitch > 0 {
            out.push((at, len, pitch));
        }
        at += len;
    }
    out
}

fn value(base: Base) -> Value {
    Value {
        base,
        dots: 0,
        triplet: false,
    }
}

fn dotted(base: Base) -> Value {
    Value {
        dots: 1,
        ..value(base)
    }
}

fn triplet(base: Base) -> Value {
    Value {
        triplet: true,
        ..value(base)
    }
}

/// The events of a staff as (tick, value, number of heads).
fn shape(events: &[Event]) -> Vec<(u32, Value, usize)> {
    events
        .iter()
        .map(|e| (e.tick, e.value, e.heads.len()))
        .collect()
}

fn heads(sheet: &Sheet) -> impl Iterator<Item = &Head> {
    sheet
        .bars
        .iter()
        .flat_map(|b| b.staves.iter().flatten())
        .flat_map(|e| e.heads.iter())
}

// ---------------------------------------------------------------- Für Elise

/// The pickup (in a full first bar) and bars 1 to 8, in 3/8.
pub(crate) fn fur_elise() -> Song {
    // In sixteenths, from the start of the bar: (start, length, pitch).
    let pickup: &[N] = &[(4, 1, 76), (5, 1, 75)];
    let turn: &[N] = &[
        (0, 1, 76),
        (1, 1, 75),
        (2, 1, 76),
        (3, 1, 71),
        (4, 1, 74),
        (5, 1, 72),
    ];
    let a: &[N] = &[(0, 2, 69), (3, 1, 60), (4, 1, 64), (5, 1, 69)];
    let b: &[N] = &[(0, 2, 71), (3, 1, 64), (4, 1, 68), (5, 1, 71)];
    let c: &[N] = &[(0, 2, 72), (3, 1, 64), (4, 1, 76), (5, 1, 75)];
    let b2: &[N] = &[(0, 2, 71), (3, 1, 64), (4, 1, 72), (5, 1, 71)];
    let last: &[N] = &[(0, 2, 69)];
    let am: &[N] = &[(0, 1, 45), (1, 1, 52), (2, 1, 57)];
    let e: &[N] = &[(0, 1, 40), (1, 1, 52), (2, 1, 56)];
    let bars: [(&[N], &[N]); 9] = [
        (pickup, &[]),
        (turn, &[]),
        (a, am),
        (b, e),
        (c, am),
        (turn, &[]),
        (a, am),
        (b2, e),
        (last, am),
    ];
    let mut song = Song {
        time: vec![(0, 3, 8)],
        ..Song::default()
    };
    for (i, (r, l)) in bars.iter().enumerate() {
        let at = i as u32 * 6 * S;
        let place = |n: &N| (at + n.0 * S, n.1 * S, n.2);
        song.right.extend(r.iter().map(place));
        song.left.extend(l.iter().map(place));
    }
    song
}

#[test]
fn fur_elise_is_engraved_as_printed() {
    let sheet = fur_elise().sheet();
    assert_eq!(sheet.bars.len(), 9);
    assert!(sheet.fit > 0.999);
    for bar in &sheet.bars {
        assert_eq!((bar.ticks, bar.time_sig, bar.key), (72, (3, 8), 0));
    }
    assert!(sheet.bars[0].show_time_sig && !sheet.bars[1].show_time_sig);

    // The pickup, then a full-bar rest below.
    let treble = &sheet.bars[0].staves[0];
    assert_eq!(
        shape(treble),
        [
            (0, value(Base::Quarter), 0),
            (48, value(Base::Sixteenth), 1),
            (60, value(Base::Sixteenth), 1),
        ]
    );
    // D sharp, not E flat.
    let d_sharp = &treble[2].heads[0];
    assert_eq!(
        (d_sharp.step, d_sharp.accidental),
        (36, Some(Accidental::Sharp))
    );
    for bar in [0, 1, 5] {
        let bass = &sheet.bars[bar].staves[1];
        assert_eq!(bass.len(), 1);
        assert!(bass[0].full_bar_rest && bass[0].heads.is_empty());
    }

    // Bar 1: six sixteenths under one beam; D sharp once, then a natural on D5.
    let turn = &sheet.bars[1].staves[0];
    assert_eq!(turn.len(), 6);
    assert!(turn.iter().all(|e| e.value == value(Base::Sixteenth)));
    assert!(turn[0].beam.is_some() && turn.iter().all(|e| e.beam == turn[0].beam));
    let signs: Vec<_> = turn.iter().map(|e| e.heads[0].accidental).collect();
    use Accidental::{Natural, Sharp};
    assert_eq!(signs, [None, Some(Sharp), None, None, Some(Natural), None]);

    // Bar 2: eighth, 16th rest, a beam of three.
    let a = &sheet.bars[2].staves[0];
    assert_eq!(
        shape(a),
        [
            (0, value(Base::Eighth), 1),
            (24, value(Base::Sixteenth), 0),
            (36, value(Base::Sixteenth), 1),
            (48, value(Base::Sixteenth), 1),
            (60, value(Base::Sixteenth), 1),
        ]
    );
    assert_eq!(a[0].beam, None);
    assert!(a[2].beam.is_some() && a[2].beam == a[3].beam && a[3].beam == a[4].beam);
    assert_eq!(
        shape(&sheet.bars[2].staves[1]),
        [
            (0, value(Base::Sixteenth), 1),
            (12, value(Base::Sixteenth), 1),
            (24, value(Base::Sixteenth), 1),
            (36, value(Base::Sixteenth), 0),
            (48, value(Base::Eighth), 0),
        ]
    );
    // G sharp 3, never A flat.
    let g_sharp = &sheet.bars[3].staves[1][2].heads[0];
    assert_eq!(
        (g_sharp.id.note, g_sharp.step, g_sharp.accidental),
        (56, 25, Some(Sharp))
    );
}

/// A small fixed pseudo-random sequence.
struct Random(u64);

impl Random {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) as u32 % n
    }
}

#[test]
fn a_loosely_played_fur_elise_gives_the_same_sheet() {
    let exact = fur_elise().sheet();
    let mut song = fur_elise();
    let mut random = Random(7);
    let most = (0.015 * PPS) as u32;
    for note in song.right.iter_mut().chain(song.left.iter_mut()) {
        let end = note.0 + note.1;
        note.0 = (note.0 + random.below(2 * most + 1)).saturating_sub(most);
        note.1 = end - note.0;
    }
    let loose = song.sheet();
    assert!(loose.fit > 0.8, "{}", loose.fit);
    assert!(loose.fit < 1.0);
    // The same notation; only the ids, which hold the played onsets, differ.
    let written = |s: &Sheet| {
        let mut s = s.clone();
        for head in s
            .bars
            .iter_mut()
            .flat_map(|b| b.staves.iter_mut().flatten())
            .flat_map(|e| e.heads.iter_mut())
        {
            head.id.start = Duration::ZERO;
        }
        s.bars
    };
    assert_eq!(written(&loose), written(&exact));
}

// ---------------------------------------------------------------- keys and accidentals

fn scale(pitches: &[u8]) -> Vec<N> {
    line(0, &pitches.iter().map(|&p| (Q, p)).collect::<Vec<_>>())
}

#[test]
fn a_c_major_scale_has_no_accidentals() {
    let sheet = right(&scale(&[60, 62, 64, 65, 67, 69, 71, 72])).sheet();
    assert!(sheet.bars.iter().all(|b| b.key == 0));
    assert!(heads(&sheet).all(|h| h.accidental.is_none()));
    let steps: Vec<i32> = heads(&sheet).map(|h| h.step).collect();
    assert_eq!(steps, [28, 29, 30, 31, 32, 33, 34, 35]);
}

#[test]
fn the_file_key_signature_decides() {
    let mut song = right(&scale(&[65, 67, 69, 70, 72, 74, 76, 77, 70, 71]));
    song.keys = vec![(0, -1, false)];
    let sheet = song.sheet();
    assert!(sheet.bars.iter().all(|b| b.key == -1));
    let signs: Vec<_> = heads(&sheet)
        .filter(|h| h.step == 34)
        .map(|h| h.accidental)
        .collect();
    assert_eq!(signs, [None, None, Some(Accidental::Natural)]);
}

#[test]
fn a_key_change_takes_effect_at_the_next_bar_line() {
    let mut song = right(&scale(&[65; 12]));
    song.keys = vec![(0, -1, false), (5 * Q, 2, false)];
    let sheet = song.sheet();
    let keys: Vec<_> = sheet.bars.iter().map(|b| (b.key, b.show_key)).collect();
    assert_eq!(keys, [(-1, true), (-1, false), (2, true)]);
}

fn estimated(notes: &[(u32, u8)]) -> i8 {
    right(&line(0, notes)).sheet().bars[0].key
}

#[test]
fn the_key_is_estimated_without_a_signature() {
    let (q, h) = (Q, 2 * Q);
    // A minor: up the harmonic scale and back to the tonic.
    let a_minor = [
        (h, 69),
        (q, 71),
        (q, 72),
        (q, 74),
        (h, 76),
        (q, 77),
        (q, 80),
        (h, 81),
        (q, 76),
        (q, 72),
        (h, 69),
    ];
    assert_eq!(estimated(&a_minor), 0);
    let e_flat = [
        (h, 63),
        (q, 65),
        (q, 67),
        (q, 68),
        (h, 70),
        (q, 72),
        (q, 74),
        (h, 75),
        (q, 70),
        (q, 67),
        (h, 63),
    ];
    assert_eq!(estimated(&e_flat), -3);
    let d = [
        (h, 62),
        (q, 64),
        (q, 66),
        (q, 67),
        (h, 69),
        (q, 71),
        (q, 73),
        (h, 74),
        (q, 69),
        (q, 66),
        (h, 62),
    ];
    assert_eq!(estimated(&d), 2);
}

// ---------------------------------------------------------------- rhythm

#[test]
fn a_half_note_over_the_bar_line_is_two_tied_quarters() {
    let sheet = right(&[(3 * Q, 2 * Q, 60)]).sheet();
    assert_eq!(sheet.bars.len(), 2);
    let first = sheet.bars[0].staves[0].last().unwrap();
    let second = &sheet.bars[1].staves[0][0];
    assert_eq!((first.tick, first.value), (144, value(Base::Quarter)));
    assert_eq!((second.tick, second.value), (0, value(Base::Quarter)));
    assert!(first.heads[0].tie_out && !first.heads[0].tie_in);
    assert!(second.heads[0].tie_in && !second.heads[0].tie_out);
    assert_eq!(first.heads[0].id, second.heads[0].id);
}

#[test]
fn a_tied_head_repeats_no_accidental() {
    let mut song = right(&[(3 * Q, 2 * Q, 68), (5 * Q, Q, 68)]);
    song.keys = vec![(0, -1, false)];
    let signs: Vec<_> = heads(&song.sheet()).map(|h| h.accidental).collect();
    // Written, carried by the tie, and written again for the new note of the new bar.
    assert_eq!(
        signs,
        [Some(Accidental::Flat), None, Some(Accidental::Flat)]
    );
}

#[test]
fn a_syncopated_quarter_stays_whole() {
    for time in [(4, 4), (2, 4)] {
        let mut song = right(&line(0, &[(2 * S, 60), (Q, 62), (2 * S, 64)]));
        song.time = vec![(0, time.0, time.1)];
        let shape = shape(&song.sheet().bars[0].staves[0]);
        assert_eq!(shape[1], (24, value(Base::Quarter), 1), "{time:?}");
    }
}

#[test]
fn the_middle_of_a_4_4_bar_stays_visible() {
    let sheet = right(&line(0, &[(Q, 60), (Q + 2 * S, 62), (Q + 2 * S, 64)])).sheet();
    assert_eq!(
        shape(&sheet.bars[0].staves[0]),
        [
            (0, value(Base::Quarter), 1),
            (48, value(Base::Quarter), 1),
            (96, value(Base::Eighth), 1),
            (120, value(Base::Eighth), 1),
            (144, value(Base::Quarter), 1),
        ]
    );
}

#[test]
fn a_dotted_quarter_in_6_8() {
    let mut song = right(&line(0, &[(6 * S, 60), (4 * S, 62), (2 * S, 64)]));
    song.time = vec![(0, 6, 8)];
    let sheet = song.sheet();
    assert_eq!(
        shape(&sheet.bars[0].staves[0]),
        [
            (0, dotted(Base::Quarter), 1),
            (72, value(Base::Quarter), 1),
            (120, value(Base::Eighth), 1),
        ]
    );
}

#[test]
fn triplets_next_to_sixteenths() {
    let t = Q / 3;
    let mut notes = vec![(t, 60), (t, 62), (t, 64)];
    notes.extend([(S, 65), (S, 67), (S, 69), (S, 71), (2 * Q, 72)]);
    let sheet = right(&line(0, &notes)).sheet();
    let events = &sheet.bars[0].staves[0];
    assert_eq!(
        shape(events)[..7],
        [
            (0, triplet(Base::Eighth), 1),
            (16, triplet(Base::Eighth), 1),
            (32, triplet(Base::Eighth), 1),
            (48, value(Base::Sixteenth), 1),
            (60, value(Base::Sixteenth), 1),
            (72, value(Base::Sixteenth), 1),
            (84, value(Base::Sixteenth), 1),
        ]
    );
    assert_eq!(events[0].beam, events[2].beam);
    assert_eq!(events[3].beam, events[6].beam);
    assert_ne!(events[2].beam, events[3].beam);
    assert!(events[0].beam.is_some() && events[3].beam.is_some());
}

#[test]
fn a_chord_released_unevenly_is_one_value() {
    // Releases 0, 20 and 40 ms before the half note is over.
    let ms = |ms: f32| (ms * PPS / 1000.0) as u32;
    let chord: Vec<N> = [(60, 0.0), (64, 20.0), (67, 40.0)]
        .iter()
        .map(|&(p, early)| (0, 2 * Q - ms(early), p))
        .collect();
    let mut notes = chord;
    notes.push((2 * Q, 2 * Q, 72));
    let sheet = right(&notes).sheet();
    assert_eq!(
        shape(&sheet.bars[0].staves[0]),
        [(0, value(Base::Half), 3), (96, value(Base::Half), 1)]
    );
}

#[test]
fn early_releases_leave_no_rests() {
    // Quarters held for 70 %, eighths for half.
    let mut notes: Vec<N> = (0..3).map(|i| (i * Q, Q * 7 / 10, 60)).collect();
    notes.extend((0..2).map(|i| (3 * Q + i * 2 * S, S, 62)));
    notes.push((4 * Q, 4 * Q, 64));
    let sheet = right(&notes).sheet();
    assert!(sheet.bars[0].staves[0].iter().all(|e| !e.heads.is_empty()));
}

#[test]
fn a_repeated_pitch_does_not_merge() {
    // Two Cs a 32nd apart, far off the 16th grid for the others.
    let notes = [(0, 60, 60), (60, 60, 60), (2 * S, S, 62), (3 * S, S, 64)];
    let sheet = right(&notes).sheet();
    let events = &sheet.bars[0].staves[0];
    assert!(events.iter().all(|e| e.heads.len() <= 1));
    assert_eq!(heads(&sheet).count(), 4);
}

// ---------------------------------------------------------------- input

#[test]
fn odd_files_do_not_panic() {
    let empty = Song::default().sheet();
    assert!(empty.bars.is_empty());
    assert_eq!(empty.fit, 1.0);

    let one = right(&[(0, Q, 60)]).sheet();
    assert_eq!(
        (one.bars.len(), one.bars[0].start, one.bars[0].end),
        (1, 0.0, 2.0)
    );

    let zero = right(&[(0, 0, 60), (Q, 0, 62)]).sheet();
    assert_eq!(heads(&zero).count(), 2);

    let late = right(&[(0, Q, 60), (400 * Q, Q, 62)]).sheet();
    assert_eq!(late.bars.len(), 101);

    // Signatures changing mid-bar, to very fine meters and back.
    let mut song = right(&scale(&[60; 32]));
    song.time = vec![(0, 4, 4), (Q + 7, 7, 8), (9 * Q, 1, 64), (10 * Q + 1, 5, 4)];
    let file = song.file();
    let hands = HandMap::detect(&file);
    assert_complete(&build(&file, &hands), &file, &hands);

    // Extreme pitches, and a thousand notes at once.
    let mut notes: Vec<N> = (0..1000).map(|i| (0, Q, (i % 128) as u8)).collect();
    notes.push((0, Q, 127));
    right(&notes).sheet();
}

#[test]
fn without_hands_middle_c_splits_the_staves() {
    let file = right(&[(0, Q, 59), (0, Q, 60)]).file();
    let sheet = build(&file, &HandMap::default());
    assert_eq!(sheet.bars[0].staves[0][0].heads[0].id.note, 60);
    assert_eq!(sheet.bars[0].staves[1][0].heads[0].id.note, 59);
}

// ---------------------------------------------------------------- whole songs

/// Every hand note is written once, and every staff of every bar is full.
fn assert_complete(sheet: &Sheet, file: &MidiFile, hands: &HandMap) {
    let id = |n: &MidiNote| (n.track_id, n.start, n.note, n.channel);
    let mut expected: Vec<_> = file
        .tracks
        .iter()
        .flat_map(|t| t.notes.iter())
        .filter(|n| hands.hand_of(n).is_some())
        .map(id)
        .collect();
    let mut written: Vec<_> = heads(sheet)
        .filter(|h| !h.tie_in)
        .map(|h| (h.id.track_id, h.id.start, h.id.note, h.id.channel))
        .collect();
    expected.sort_unstable();
    written.sort_unstable();
    assert_eq!(written, expected);

    for bar in &sheet.bars {
        for events in &bar.staves {
            let mut at = 0;
            for event in events {
                assert_eq!(event.tick, at, "bar {}: {events:?}", bar.number);
                at += if event.full_bar_rest {
                    bar.ticks
                } else {
                    event.value.ticks()
                };
            }
            assert_eq!(at, bar.ticks, "bar {}: {events:?}", bar.number);
        }
    }
}

/// `count` notes of all sorts of lengths and places, over several signatures.
pub(crate) fn random_song(count: u32) -> Song {
    let mut random = Random(42);
    let mut song = Song {
        time: vec![
            (0, 4, 4),
            (32 * Q, 3, 4),
            (56 * Q, 6, 8),
            (80 * Q, 3, 8),
            (92 * Q, 5, 8),
        ],
        ..Song::default()
    };
    let mut at = [0u32; 2];
    for i in 0..count {
        let hand = (i % 2) as usize;
        // 16ths, triplets and 32nds, sometimes played loosely.
        let step = [S, Q / 3, Q / 6, Q / 8, 2 * S, Q][random.below(6) as usize];
        at[hand] += if random.below(4) == 0 { 0 } else { step };
        let loose = if random.below(3) == 0 {
            random.below(20)
        } else {
            0
        };
        let len = 1 + random.below(3 * Q);
        let pitch = 40 + random.below(20) as u8 + if hand == 0 { 24 } else { 0 };
        let note = (at[hand] + loose, len, pitch);
        if hand == 0 {
            song.right.push(note);
        } else {
            song.left.push(note);
        }
    }
    song
}

#[test]
fn a_random_song_is_complete() {
    let file = random_song(2000).file();
    let hands = HandMap::with_roles(&file, &[TrackRole::Auto, TrackRole::Right, TrackRole::Left]);
    let sheet = build(&file, &hands);
    assert!((0.0..=1.0).contains(&sheet.fit));
    assert_complete(&sheet, &file, &hands);
}

#[test]
fn the_test_file_is_complete() {
    let file = MidiFile::new("../test.mid").unwrap();
    let hands = HandMap::detect(&file);
    let sheet = build(&file, &hands);
    assert!(!sheet.bars.is_empty());
    assert_complete(&sheet, &file, &hands);
}

#[test]
#[ignore = "timing: run in release"]
fn twenty_thousand_notes_are_quick() {
    let file = random_song(20_000).file();
    let hands = HandMap::with_roles(&file, &[TrackRole::Auto, TrackRole::Right, TrackRole::Left]);
    let from = std::time::Instant::now();
    let sheet = build(&file, &hands);
    let took = from.elapsed();
    println!("{} bars in {took:?}", sheet.bars.len());
    assert!(cfg!(debug_assertions) || took < Duration::from_millis(200));
}

// ---------------------------------------------------------------- bars add up

/// Up to a dozen notes a hand in the first few beats, anywhere at all.
fn short_song(seed: u64) -> Song {
    const SIGNATURES: [(u8, u8); 9] = [
        (2, 4),
        (3, 4),
        (4, 4),
        (3, 8),
        (6, 8),
        (9, 8),
        (5, 8),
        (2, 2),
        (9, 32),
    ];
    let mut random = Random(seed);
    let (n, d) = SIGNATURES[seed as usize % SIGNATURES.len()];
    let mut song = Song {
        time: vec![(0, n, d)],
        ..Song::default()
    };
    // One song in three changes signature somewhere, also in the middle of a bar.
    if random.below(3) == 0 {
        let (n, d) = SIGNATURES[random.below(9) as usize];
        song.time.push((random.below(3 * Q), n, d));
    }
    for hand in [&mut song.right, &mut song.left] {
        for _ in 0..random.below(9) {
            let start = random.below(4 * Q);
            let len = random.below(2 * Q);
            hand.push((start, len, 60 + random.below(12) as u8));
        }
    }
    song.right.push((random.below(Q), 1 + random.below(Q), 72));
    song
}

fn check_complete(song: &Song) {
    let file = song.file();
    let hands = HandMap::with_roles(&file, &[TrackRole::Auto, TrackRole::Right, TrackRole::Left]);
    let sheet = build(&file, &hands);
    assert_complete(&sheet, &file, &hands);
    for event in sheet.bars.iter().flat_map(|b| b.staves.iter().flatten()) {
        assert!(
            event.value.ticks() >= 6 || event.value.ticks() == 8,
            "{event:?}"
        );
    }
}

#[test]
fn releases_across_grids_fill_their_bars() {
    let mut song = right(&[(313, 363, 61), (452, 24, 60), (896, 123, 62)]);
    song.time = vec![(0, 2, 4)];
    check_complete(&song);
    let mut song = right(&[(444, 20, 60)]);
    song.left = vec![(157, 11, 62)];
    song.time = vec![(0, 9, 32)];
    check_complete(&song);
}

#[test]
fn thousands_of_short_songs_are_complete() {
    for seed in 0..3600 {
        let song = short_song(seed);
        let found = std::panic::catch_unwind(|| check_complete(&song));
        assert!(found.is_ok(), "seed {seed}");
    }
}

// ---------------------------------------------------------------- loose playing

/// The share of wrong bars when `beat` (onset and length in pulses, per quarter) is played
/// for four bars with onsets and releases up to 20 ms off, over 100 seeds.
fn wrong_bars(beat: &[(u32, u32)]) -> f32 {
    let notes: Vec<N> = (0..16u32)
        .flat_map(|q| beat.iter().map(move |&(at, len)| (4 * Q + q * Q + at, len)))
        .enumerate()
        .map(|(i, (at, len))| (at, len, [72, 74, 76, 77][i % 4]))
        .collect();
    let written = |sheet: &Sheet, bar: usize| sheet.bars.get(bar).map(|b| shape(&b.staves[0]));
    let exact = right(&notes).sheet();
    let most = (0.020 * PPS) as u32;
    let mut wrong = 0;
    for seed in 0..100 {
        let mut random = Random(seed * 7919 + 1);
        let mut off = |at: u32| at + random.below(2 * most + 1) - most;
        let loose: Vec<N> = notes
            .iter()
            .map(|&(at, len, pitch)| {
                let start = off(at);
                (start, off(at + len) - start, pitch)
            })
            .collect();
        let loose = right(&loose).sheet();
        wrong += (1..5)
            .filter(|&bar| written(&loose, bar) != written(&exact, bar))
            .count();
    }
    wrong as f32 / 400.0
}

#[test]
fn loose_playing_is_read_as_meant() {
    let s = Q / 4;
    let t = Q / 3;
    /// (name, the notes of a quarter, the most wrong bars allowed).
    type Case = (&'static str, Vec<(u32, u32)>, f32);
    let cases: [Case; 5] = [
        ("sixteenths", (0..4).map(|i| (i * s, s)).collect(), 0.01),
        ("eighths", vec![(0, 2 * s), (2 * s, 2 * s)], 0.01),
        ("quarters", vec![(0, Q)], 0.01),
        ("triplets", (0..3).map(|i| (i * t, t)).collect(), 0.03),
        ("swing", vec![(0, 2 * t), (2 * t, t)], 0.10),
    ];
    let mut failed = false;
    for (name, beat, most) in cases {
        let rate = wrong_bars(&beat);
        println!("{name}: {:.2}% wrong bars", rate * 100.0);
        failed |= rate > most;
    }
    assert!(!failed);
}

#[test]
fn a_triplet_beat_between_sixteenths_is_exact() {
    let t = Q / 3;
    let notes = [(S, 60), (S, 62), (S, 64), (S, 65)];
    let mut all = notes.to_vec();
    all.extend([(t, 67), (t, 69), (t, 71)]);
    all.extend(notes);
    let sheet = right(&line(0, &all)).sheet();
    let ticks: Vec<u32> = sheet.bars[0].staves[0]
        .iter()
        .filter(|e| !e.heads.is_empty())
        .map(|e| e.tick)
        .collect();
    assert_eq!(ticks, [0, 12, 24, 36, 48, 64, 80, 96, 108, 120, 132]);
}

#[test]
fn a_chord_on_the_beat_does_not_hide_a_triplet() {
    let t = Q / 3;
    let mut song = right(&[
        (S, 2 * S, 65),
        (Q, Q, 67),
        (Q, Q, 69),
        (2 * Q + S, 2 * S, 67),
    ]);
    song.left = line(0, &[(Q, 36), (t, 48), (t, 50), (t, 52)]);
    let bass = &song.sheet().bars[0].staves[1];
    assert_eq!(
        shape(bass)[1..4],
        [
            (48, triplet(Base::Eighth), 1),
            (64, triplet(Base::Eighth), 1),
            (80, triplet(Base::Eighth), 1),
        ]
    );
}

// ---------------------------------------------------------------- quarter-note triplets

#[test]
fn three_notes_in_a_half_note_are_quarter_triplets() {
    // Two beats' worth, then a rest of the other half.
    let q3 = 2 * Q / 3;
    let sheet = right(&line(0, &[(q3, 60), (q3, 62), (q3, 64)])).sheet();
    assert_eq!(
        shape(&sheet.bars[0].staves[0]),
        [
            (0, triplet(Base::Quarter), 1),
            (32, triplet(Base::Quarter), 1),
            (64, triplet(Base::Quarter), 1),
            (96, value(Base::Half), 0),
        ]
    );
    // In the second half, and with a half note's worth tied into one value.
    let sheet = right(&line(2 * Q, &[(2 * q3, 60), (q3, 62)])).sheet();
    assert_eq!(
        shape(&sheet.bars[0].staves[0]),
        [
            (0, value(Base::Half), 0),
            (96, triplet(Base::Half), 1),
            (160, triplet(Base::Quarter), 1),
        ]
    );
}

// ---------------------------------------------------------------- times and beams

#[test]
fn a_tempo_change_inside_a_bar_moves_its_times() {
    let mut song = right(&line(0, &[(Q, 60); 8]));
    // Half as fast from the third beat on.
    song.tempo = vec![(2 * Q, 1_000_000)];
    let sheet = song.sheet();
    let first = &sheet.bars[0];
    assert_eq!((first.start, first.end), (0.0, 3.0));
    assert_eq!(first.beats, [0.0, 0.5, 1.0, 2.0]);
    let second = &sheet.bars[1];
    assert_eq!((second.start, second.end), (3.0, 7.0));
    assert_eq!(second.beats, [3.0, 4.0, 5.0, 6.0]);
}

/// The number of notes under each beam of the first bar, 0 for a note outside one.
fn beams_of_eighths(time: (u8, u8), count: usize) -> Vec<usize> {
    let mut song = right(&line(0, &vec![(2 * S, 72); count]));
    song.time = vec![(0, time.0, time.1)];
    let events = &song.sheet().bars[0].staves[0];
    let mut groups: Vec<(Option<u32>, usize)> = Vec::new();
    for event in events {
        match groups.last_mut() {
            Some(g) if g.0.is_some() && g.0 == event.beam => g.1 += 1,
            _ => groups.push((event.beam, 1)),
        }
    }
    groups.iter().map(|g| g.0.map_or(0, |_| g.1)).collect()
}

#[test]
fn beams_in_9_8_5_8_and_2_2() {
    assert_eq!(beams_of_eighths((9, 8), 9), [3, 3, 3]);
    assert_eq!(beams_of_eighths((5, 8), 5), [2, 2, 0]);
    assert_eq!(beams_of_eighths((2, 2), 8), [4, 4]);
}
