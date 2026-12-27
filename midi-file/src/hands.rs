//! Which hand plays which note. Built once per song by [`HandMap::detect`], or from explicit
//! track roles by [`HandMap::with_roles`].

use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

use crate::{MidiFile, MidiNote, MidiTrack};

/// The General MIDI percussion channel (0-based): never played by a hand.
const DRUM_CHANNEL: u8 = 9;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    Left,
    Right,
}

/// Who plays a track. `Auto`: the game does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TrackRole {
    Right,
    Left,
    Both,
    #[default]
    Auto,
}

/// A note of a `Both` track: track, start, pitch and channel.
type NoteKey = (usize, Duration, u8, u8);

fn key(n: &MidiNote) -> NoteKey {
    (n.track_id, n.start, n.note, n.channel)
}

/// Roles by track index, and the per-note hands of the `Both` tracks.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HandMap {
    roles: Vec<TrackRole>,
    split: HashMap<NoteKey, Hand>,
    has_left: bool,
    has_right: bool,
    has_auto_notes: bool,
}

/// The notes a hand could play.
fn playable(track: &MidiTrack) -> impl Iterator<Item = &MidiNote> {
    track.notes.iter().filter(|n| n.channel != DRUM_CHANNEL)
}

impl HandMap {
    /// Guess the hands of `file`: track names, else the piano tracks when they play through
    /// at least half of the song (else all tracks).
    pub fn detect(file: &MidiFile) -> Self {
        Self::with_roles(file, &detect_roles(file))
    }

    /// The map for explicit roles by track index. Missing entries are `Auto`; a track
    /// without a playable note (drums only, or empty) is always `Auto`.
    pub fn with_roles(file: &MidiFile, roles: &[TrackRole]) -> Self {
        let mut map = Self::default();
        for (id, track) in file.tracks.iter().enumerate() {
            let role = if playable(track).next().is_some() {
                roles.get(id).copied().unwrap_or_default()
            } else {
                TrackRole::Auto
            };
            map.roles.push(role);
            if role == TrackRole::Both {
                let notes: Vec<&MidiNote> = playable(track).collect();
                for (note, hand) in notes.iter().zip(split_hands(&notes)) {
                    map.split.insert(key(note), hand);
                }
            }
        }
        for note in file.tracks.iter().flat_map(|t| t.notes.iter()) {
            match map.hand_of(note) {
                Some(Hand::Left) => map.has_left = true,
                Some(Hand::Right) => map.has_right = true,
                None => map.has_auto_notes = true,
            }
        }
        map
    }

    pub fn role(&self, track_id: usize) -> TrackRole {
        self.roles.get(track_id).copied().unwrap_or_default()
    }

    pub fn roles(&self) -> &[TrackRole] {
        &self.roles
    }

    /// `None`: a note of an `Auto` track or a drum note.
    pub fn hand_of(&self, note: &MidiNote) -> Option<Hand> {
        if note.channel == DRUM_CHANNEL {
            return None;
        }
        match self.role(note.track_id) {
            TrackRole::Right => Some(Hand::Right),
            TrackRole::Left => Some(Hand::Left),
            TrackRole::Both => self.split.get(&key(note)).copied(),
            TrackRole::Auto => None,
        }
    }

    /// At least one note in each hand.
    pub fn has_both_hands(&self) -> bool {
        self.has_left && self.has_right
    }

    /// At least one note in either hand.
    pub fn has_hand_notes(&self) -> bool {
        self.has_left || self.has_right
    }

    /// At least one note (drums included) that neither hand plays.
    pub fn has_auto_notes(&self) -> bool {
        self.has_auto_notes
    }
}

// ---------------------------------------------------------------- detection

fn words(name: &str) -> Vec<&str> {
    name.split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect()
}

/// `abbreviation` ("r.h.") in `name`, not as the end of a longer word.
fn has_abbreviation(name: &str, abbreviation: &str) -> bool {
    name.match_indices(abbreviation).any(|(i, _)| {
        name[..i]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric())
    })
}

/// The hand a track name states, `None` when it states neither or both.
fn named_hand(name: &str) -> Option<Hand> {
    const RIGHT: [&str; 6] = ["right", "rh", "droite", "md", "treble", "upper"];
    const LEFT: [&str; 5] = ["left", "lh", "gauche", "mg", "lower"];
    let name = name.to_lowercase();
    let words = words(&name);
    let right = words.iter().any(|w| RIGHT.contains(w)) || has_abbreviation(&name, "r.h.");
    let left = words.iter().any(|w| LEFT.contains(w))
        || has_abbreviation(&name, "l.h.")
        || words.windows(2).any(|w| w == ["bass", "clef"]);
    match (right, left) {
        (true, false) => Some(Hand::Right),
        (false, true) => Some(Hand::Left),
        _ => None,
    }
}

/// The first program set anywhere in the file on each channel.
fn file_programs(file: &MidiFile) -> [Option<u8>; 16] {
    let mut first: [Option<(Duration, u8)>; 16] = [None; 16];
    for event in file.tracks.iter().flat_map(|t| t.programs.iter()) {
        let slot = &mut first[usize::from(event.channel & 0x0F)];
        if slot.is_none_or(|(at, _)| event.timestamp < at) {
            *slot = Some((event.timestamp, event.program));
        }
    }
    first.map(|p| p.map(|(_, program)| program))
}

/// A General MIDI piano (programs 0 to 7). A track without a program change of its own takes
/// the file's first one on its first note's channel; no program change at all counts as piano.
fn is_piano(track: &MidiTrack, file_programs: &[Option<u8>; 16]) -> bool {
    playable(track).next().is_some_and(|first| {
        track
            .programs
            .iter()
            .find(|p| p.channel == first.channel)
            .map(|p| p.program)
            .or(file_programs[usize::from(first.channel & 0x0F)])
            .is_none_or(|program| program < 8)
    })
}

/// The 4-second windows in which a note starts.
fn windows(track: &MidiTrack) -> impl Iterator<Item = u64> + '_ {
    playable(track).map(|n| n.start.as_secs() / 4)
}

/// The number of windows in which any of `tracks` starts a note.
fn windows_of(file: &MidiFile, tracks: &[usize]) -> usize {
    tracks
        .iter()
        .flat_map(|&i| windows(&file.tracks[i]))
        .collect::<HashSet<_>>()
        .len()
}

/// The number of windows in which `track` starts a note.
fn coverage(track: &MidiTrack) -> usize {
    windows(track).collect::<HashSet<_>>().len()
}

fn first_start(track: &MidiTrack) -> Duration {
    playable(track)
        .map(|n| n.start)
        .min()
        .unwrap_or(Duration::MAX)
}

fn mean_pitch(track: &MidiTrack) -> f32 {
    let (sum, count) = playable(track).fold((0u64, 0u32), |(s, c), n| (s + n.note as u64, c + 1));
    sum as f32 / count.max(1) as f32
}

fn detect_roles(file: &MidiFile) -> Vec<TrackRole> {
    let mut roles = vec![TrackRole::Auto; file.tracks.len()];
    let candidates: Vec<usize> = (0..file.tracks.len())
        .filter(|&i| playable(&file.tracks[i]).next().is_some())
        .collect();
    if candidates.is_empty() {
        return roles;
    }

    // 1. Names.
    let named: Vec<(usize, Hand)> = candidates
        .iter()
        .filter_map(|&i| {
            let hand = named_hand(file.tracks[i].name.as_deref()?)?;
            Some((i, hand))
        })
        .collect();
    if named.iter().any(|n| n.1 == Hand::Right) && named.iter().any(|n| n.1 == Hand::Left) {
        for (i, hand) in named {
            roles[i] = match hand {
                Hand::Right => TrackRole::Right,
                Hand::Left => TrackRole::Left,
            };
        }
        return roles;
    }

    // 2. Pool: the pianos if they play through at least half of the song, else everything.
    let programs = file_programs(file);
    let pianos: Vec<usize> = candidates
        .iter()
        .copied()
        .filter(|&i| is_piano(&file.tracks[i], &programs))
        .collect();
    let piano_pool = 2 * windows_of(file, &pianos) >= windows_of(file, &candidates);
    let pool = if piano_pool { pianos } else { candidates };

    // 3. One track: both hands.
    if let [only] = pool[..] {
        roles[only] = TrackRole::Both;
        return roles;
    }

    // 4. Two anchors are the hands.
    let (mut right, mut left) = if piano_pool {
        let ranked = by_coverage(file, &pool);
        (ranked[0], ranked[1])
    } else {
        orchestra_anchors(file, &pool)
    };
    if mean_pitch(&file.tracks[left]) > mean_pitch(&file.tracks[right]) {
        std::mem::swap(&mut right, &mut left);
    }
    roles[right] = TrackRole::Right;
    roles[left] = TrackRole::Left;

    // 5. A few more piano voices join the nearer hand.
    if piano_pool && pool.len() <= 4 {
        let (high, low) = (
            mean_pitch(&file.tracks[right]),
            mean_pitch(&file.tracks[left]),
        );
        for &i in &pool {
            if i != right && i != left {
                let mean = mean_pitch(&file.tracks[i]);
                roles[i] = if (mean - high).abs() <= (mean - low).abs() {
                    TrackRole::Right
                } else {
                    TrackRole::Left
                };
            }
        }
    }
    roles
}

/// `tracks`, the widest coverage first; ties by note count, then track order.
fn by_coverage(file: &MidiFile, tracks: &[usize]) -> Vec<usize> {
    let mut ranked = tracks.to_vec();
    ranked.sort_by_cached_key(|&i| {
        let t = &file.tracks[i];
        (
            std::cmp::Reverse(coverage(t)),
            std::cmp::Reverse(playable(t).count()),
            i,
        )
    });
    ranked
}

/// A track may be a hand of an orchestra if it enters this soon after the first note.
const EARLY_ENTRY: Duration = Duration::from_secs(15);
/// The second hand of an orchestra is at least this many semitones from the first, if any is.
const HAND_GAP: f32 = 5.0;

/// The two anchors among the two or more tracks of a file that is not led by its pianos:
/// early ones, the widest, then the widest in another register.
fn orchestra_anchors(file: &MidiFile, pool: &[usize]) -> (usize, usize) {
    let start = |i: usize| first_start(&file.tracks[i]);
    let begin = pool.iter().map(|&i| start(i)).min().unwrap_or_default();
    let mut early: Vec<usize> = pool
        .iter()
        .copied()
        .filter(|&i| start(i) - begin <= EARLY_ENTRY)
        .collect();
    if early.len() < 2 {
        early = pool.to_vec();
    }
    let ranked = by_coverage(file, &early);
    let first = ranked[0];
    let pitch = mean_pitch(&file.tracks[first]);
    let second = ranked[1..]
        .iter()
        .copied()
        .find(|&i| (mean_pitch(&file.tracks[i]) - pitch).abs() >= HAND_GAP)
        .unwrap_or(ranked[1]);
    (first, second)
}

// ---------------------------------------------------------------- splitting one track

/// Notes starting this close to the first of a group belong to it.
const GROUP_WINDOW: Duration = Duration::from_millis(30);
/// Held notes remembered per hand, the newest ones: a file that leaves thousands of notes
/// sounding must not make the search quadratic.
const HELD_CAP: usize = 10;
/// States kept after each group.
const BEAM: usize = 16;
const MIDDLE_C: f32 = 60.0;
/// Groups larger than this are only split next to their largest pitch gaps.
const WIDE_GROUP: usize = 16;
/// How many of those gaps are tried.
const WIDE_GAPS: usize = 8;
/// Cost per semitone a hand moves, counted up to `MOVE_CAP`.
const MOVE_COST: f32 = 0.30;
const MOVE_CAP: f32 = 24.0;
/// Cost per semitone of span past an octave.
const STRETCH_COST: f32 = 4.0;
/// Cost per semitone of any span: without it a hand stretches to a full octave for free and
/// takes the top note of the other hand's chord.
const SPAN_COST: f32 = 0.5;
/// Cost per semitone a note is on the wrong side of middle C.
const SIDE_COST: f32 = 0.30;
/// Cost of a note crossing to the far side of the other hand.
const CROSS_COST: f32 = 6.0;

#[derive(Debug, Clone)]
struct State {
    cost: f32,
    /// Hand positions: left, right.
    pos: [f32; 2],
    /// Notes still held by each hand: (pitch, end).
    held: [Vec<(u8, Duration)>; 2],
}

/// The cost of adding `notes` (the lowest `k` to the left hand) after `state`, and the
/// positions the hands end at. `state.held` must hold only notes still sounding.
fn step(state: &State, notes: &[&MidiNote], k: usize) -> (f32, [f32; 2]) {
    let mut cost = state.cost;
    let mut pos = state.pos;
    let hands = [&notes[..k], &notes[k..]];
    for (h, new) in hands.iter().enumerate() {
        if new.is_empty() {
            continue;
        }
        let centre = new.iter().map(|n| n.note as f32).sum::<f32>() / new.len() as f32;
        cost += MOVE_COST * (centre - pos[h]).abs().min(MOVE_CAP);
        let (low, high) = new
            .iter()
            .map(|n| n.note)
            .chain(state.held[h].iter().map(|n| n.0))
            .fold((u8::MAX, 0), |(lo, hi), p| (lo.min(p), hi.max(p)));
        let span = high - low;
        cost += SPAN_COST * f32::from(span) + STRETCH_COST * f32::from(span.saturating_sub(12));
        for n in *new {
            let wrong = if h == 0 {
                n.note as f32 - MIDDLE_C
            } else {
                MIDDLE_C - n.note as f32
            };
            cost += SIDE_COST * wrong.max(0.0);
        }
        pos[h] = centre;
    }
    // Crossing: a new note on the far side of what the other hand plays or holds.
    let [left, right] = hands;
    let lowest_right = right
        .iter()
        .map(|n| n.note)
        .chain(state.held[1].iter().map(|n| n.0))
        .min();
    if let Some(low) = lowest_right {
        cost += CROSS_COST * left.iter().filter(|n| n.note > low).count() as f32;
    }
    let highest_left = left
        .iter()
        .map(|n| n.note)
        .chain(state.held[0].iter().map(|n| n.0))
        .max();
    if let Some(high) = highest_left {
        cost += CROSS_COST * right.iter().filter(|n| n.note < high).count() as f32;
    }
    (cost, pos)
}

/// The numbers of lowest notes to try giving the left hand, for a group sorted by pitch.
/// Small groups try all; large ones only next to the largest pitch gaps, at none, at all and
/// at middle C.
fn split_points(notes: &[&MidiNote]) -> Vec<usize> {
    let len = notes.len();
    if len <= WIDE_GROUP {
        return (0..=len).collect();
    }
    let mut gaps: Vec<usize> = (1..len).collect();
    gaps.sort_by_key(|&k| std::cmp::Reverse(notes[k].note - notes[k - 1].note));
    gaps.truncate(WIDE_GAPS);
    gaps.push(0);
    gaps.push(len);
    gaps.push(notes.partition_point(|n| f32::from(n.note) < MIDDLE_C));
    gaps.sort_unstable();
    gaps.dedup();
    gaps
}

/// The hand of each of `notes` (one track), by a beam search over the onsets.
fn split_hands(notes: &[&MidiNote]) -> Vec<Hand> {
    let mut order: Vec<usize> = (0..notes.len()).collect();
    order.sort_by_key(|&i| notes[i].start);
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in order {
        match groups.last_mut() {
            Some(g) if notes[i].start - notes[g[0]].start <= GROUP_WINDOW => g.push(i),
            _ => groups.push(vec![i]),
        }
    }

    let mut beam = vec![State {
        cost: 0.0,
        pos: [48.0, 72.0],
        held: Default::default(),
    }];
    // Per group, for each kept state: (parent state, notes given to the left hand).
    let mut trail: Vec<Vec<(usize, usize)>> = Vec::with_capacity(groups.len());
    let mut group_notes: Vec<&MidiNote> = Vec::new();
    for group in &mut groups {
        let start = notes[group[0]].start;
        group.sort_by_key(|&i| notes[i].note);
        group_notes.clear();
        group_notes.extend(group.iter().map(|&i| notes[i]));

        let mut found: Vec<(f32, [f32; 2], usize, usize)> = Vec::new();
        let points = split_points(&group_notes);
        for (parent, state) in beam.iter_mut().enumerate() {
            for held in &mut state.held {
                held.retain(|n| n.1 > start);
            }
            for &k in &points {
                let (cost, pos) = step(state, &group_notes, k);
                found.push((cost, pos, parent, k));
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.truncate(BEAM);

        trail.push(found.iter().map(|f| (f.2, f.3)).collect());
        beam = found
            .iter()
            .map(|&(cost, pos, parent, k)| {
                let mut held = beam[parent].held.clone();
                for (h, new) in [&group_notes[..k], &group_notes[k..]].iter().enumerate() {
                    held[h].extend(new.iter().map(|n| (n.note, n.end)));
                    let excess = held[h].len().saturating_sub(HELD_CAP);
                    held[h].drain(..excess);
                }
                State { cost, pos, held }
            })
            .collect();
    }

    // The beam is sorted by cost: walk back from its first state.
    let mut hands = vec![Hand::Right; notes.len()];
    let mut state = 0;
    for (group, step) in groups.iter().zip(&trail).rev() {
        let (parent, k) = step[state];
        for &i in &group[..k] {
            hands[i] = Hand::Left;
        }
        state = parent;
    }
    hands
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A track of a test file: name, program, channel and notes (start s, pitch, length s).
    #[derive(Default, Clone)]
    struct T<'a> {
        name: Option<&'a str>,
        program: Option<u8>,
        channel: u8,
        notes: Vec<(f32, u8, f32)>,
    }

    /// Ticks per second at 480 ppq and the default 120 BPM.
    const TPS: f32 = 960.0;

    fn vlq(out: &mut Vec<u8>, mut v: u32) {
        let mut bytes = vec![(v & 0x7f) as u8];
        v >>= 7;
        while v > 0 {
            bytes.push((v & 0x7f) as u8 | 0x80);
            v >>= 7;
        }
        out.extend(bytes.iter().rev());
    }

    fn file(tracks: &[T]) -> MidiFile {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, tracks.len() as u8, 0x01, 0xE0]);
        for track in tracks {
            let mut t: Vec<u8> = Vec::new();
            if let Some(n) = track.name {
                t.extend([0, 0xFF, 0x03, n.len() as u8]);
                t.extend(n.as_bytes());
            }
            if let Some(p) = track.program {
                t.extend([0, 0xC0 | track.channel, p]);
            }
            let mut events: Vec<(u32, bool, u8)> = track
                .notes
                .iter()
                .flat_map(|&(start, pitch, len)| {
                    let on = (start * TPS).round() as u32;
                    let off = ((start + len) * TPS).round() as u32;
                    [(on, true, pitch), (off, false, pitch)]
                })
                .collect();
            events.sort_unstable();
            let mut at = 0;
            for (tick, on, pitch) in events {
                vlq(&mut t, tick - at);
                at = tick;
                let status = if on { 0x90 } else { 0x80 };
                t.extend([status | track.channel, pitch, 80]);
            }
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        MidiFile::from_bytes("t", &bytes).unwrap()
    }

    /// Half-second notes of `pitches`, one after the other from `from` seconds.
    fn line(from: f32, pitches: &[u8]) -> Vec<(f32, u8, f32)> {
        pitches
            .iter()
            .enumerate()
            .map(|(i, &p)| (from + i as f32 * 0.5, p, 0.5))
            .collect()
    }

    fn track(notes: Vec<(f32, u8, f32)>) -> T<'static> {
        T {
            notes,
            ..T::default()
        }
    }

    use TrackRole::{Auto, Both, Left, Right};

    fn roles(tracks: &[T]) -> Vec<TrackRole> {
        HandMap::detect(&file(tracks)).roles().to_vec()
    }

    /// The hands of a single track's notes, in start then pitch order.
    fn split(notes: Vec<(f32, u8, f32)>) -> Vec<(u8, Hand)> {
        let f = file(&[track(notes)]);
        let map = HandMap::detect(&f);
        assert_eq!(map.roles(), [Both]);
        let mut all: Vec<&MidiNote> = f.tracks[0].notes.iter().collect();
        all.sort_by_key(|n| (n.start, n.note));
        all.iter()
            .map(|n| (n.note, map.hand_of(n).unwrap()))
            .collect()
    }

    #[test]
    fn named_hands_win_over_note_counts() {
        let named = |a, b| {
            roles(&[
                T {
                    name: Some(a),
                    ..track(line(0.0, &[40]))
                },
                T {
                    name: Some(b),
                    ..track(line(0.0, &[72]))
                },
                track(line(0.0, &[60; 40])),
            ])
        };
        // The names decide, even against the pitches.
        for (r, l) in [
            ("Right Hand", "Left Hand"),
            ("Piano R.H.", "Piano L.H."),
            ("Main droite", "Main gauche"),
            ("MD", "MG"),
            ("treble", "Bass clef"),
        ] {
            assert_eq!(named(r, l), [Right, Left, Auto], "{r} / {l}");
        }
        // "bass" alone is an instrument, and one named hand is not enough.
        assert_ne!(named("Upper", "Bass"), [Right, Left, Auto]);
        assert_eq!(named_hand("Bass"), None);
        assert_eq!(named_hand("Dr. Hr.h."), None);
        assert_eq!(named_hand("left and right"), None);
    }

    #[test]
    fn a_busy_violin_entering_late_is_not_a_hand() {
        let map = roles(&[
            T {
                program: Some(0),
                ..track(line(0.0, &[76; 20]))
            },
            T {
                program: Some(0),
                channel: 1,
                ..track(line(0.0, &[45; 20]))
            },
            T {
                program: Some(40),
                channel: 2,
                ..track(line(62.0, &[70; 200]))
            },
        ]);
        assert_eq!(map, [Right, Left, Auto]);
    }

    /// `count` notes of `pitch`, one every `step` seconds from `from`.
    fn every(from: f32, step: f32, pitch: u8, count: usize) -> Vec<(f32, u8, f32)> {
        (0..count)
            .map(|i| (from + i as f32 * step, pitch, 0.5))
            .collect()
    }

    fn played(program: u8, channel: u8, notes: Vec<(f32, u8, f32)>) -> T<'static> {
        T {
            program: Some(program),
            channel,
            ..track(notes)
        }
    }

    #[test]
    fn a_small_late_piano_is_not_both_hands_over_a_full_orchestra() {
        let map = roles(&[
            // Piano: 154 notes from 63 s.
            played(0, 0, every(63.0, 0.25, 64, 154)),
            played(48, 1, every(0.0, 1.0, 74, 200)),
            played(61, 2, every(2.0, 2.0, 66, 90)),
            played(43, 3, every(0.0, 2.0, 40, 95)),
        ]);
        assert_eq!(map, [Auto, Right, Auto, Left]);
    }

    #[test]
    fn a_piano_covering_the_song_wins_over_a_few_more_instruments() {
        let map = roles(&[
            played(0, 0, every(0.0, 0.5, 72, 200)),
            played(0, 0, every(0.0, 0.5, 48, 200)),
            played(48, 1, every(0.0, 0.25, 79, 500)),
            played(32, 2, every(0.0, 0.5, 33, 240)),
        ]);
        assert_eq!(map, [Right, Left, Auto, Auto]);
    }

    #[test]
    fn a_piano_in_just_over_half_the_windows_keeps_the_hands() {
        // One note per window: the orchestra plays 20 windows.
        let concerto = |windows| {
            roles(&[
                played(0, 0, every(0.0, 4.0, 72, windows)),
                played(0, 0, every(0.0, 4.0, 48, windows)),
                played(48, 1, every(0.0, 4.0, 79, 20)),
                played(43, 2, every(0.0, 4.0, 36, 20)),
            ])
        };
        assert_eq!(concerto(11), [Right, Left, Auto, Auto]);
        assert_eq!(concerto(10), [Right, Left, Auto, Auto]);
        assert_eq!(concerto(9), [Auto, Auto, Right, Left]);
    }

    #[test]
    fn two_high_tracks_and_a_bass_give_a_high_hand_and_the_bass() {
        let map = roles(&[
            played(40, 0, every(0.0, 1.0, 76, 100)),
            played(73, 1, every(0.0, 1.0, 79, 90)),
            played(43, 2, every(0.0, 4.0, 40, 20)),
        ]);
        assert_eq!(map, [Right, Auto, Left]);
        // Nothing far enough in pitch: the next widest.
        let map = roles(&[
            played(40, 0, every(0.0, 1.0, 76, 100)),
            played(73, 1, every(0.0, 1.0, 79, 90)),
            played(71, 2, every(0.0, 4.0, 74, 20)),
        ]);
        assert_eq!(map, [Left, Right, Auto]);
    }

    #[test]
    fn a_busy_track_entering_late_is_left_out_of_an_orchestra() {
        let map = roles(&[
            played(40, 0, every(0.0, 4.0, 72, 10)),
            played(42, 1, every(15.0, 4.0, 48, 10)),
            played(56, 2, every(15.5, 0.5, 36, 400)),
        ]);
        assert_eq!(map, [Right, Left, Auto]);
    }

    #[test]
    fn a_single_early_track_leaves_all_tracks_eligible() {
        let map = roles(&[
            played(40, 0, every(0.0, 4.0, 72, 5)),
            played(42, 1, every(20.0, 4.0, 48, 30)),
            played(56, 2, every(24.0, 4.0, 50, 10)),
        ]);
        assert_eq!(map, [Right, Left, Auto]);
    }

    #[test]
    fn a_third_piano_voice_joins_the_nearer_hand() {
        let map = roles(&[
            track(line(0.0, &[76; 20])),
            track(line(0.0, &[43; 20])),
            track(line(4.0, &[70, 71])),
            track(line(4.0, &[48, 50])),
        ]);
        assert_eq!(map, [Right, Left, Right, Left]);
    }

    #[test]
    fn without_programs_the_widest_tracks_win_not_the_busiest() {
        let mut tracks: Vec<T> = vec![
            track(line(0.0, &[76; 120])),
            track(line(0.0, &[43; 120])),
            // Busier than either, but only late in the song.
            track(
                (0..400)
                    .map(|i| (50.0 + i as f32 * 0.02, 60, 0.02))
                    .collect(),
            ),
        ];
        for _ in 0..5 {
            tracks.push(track(line(8.0, &[64; 4])));
        }
        let map = roles(&tracks);
        assert_eq!(&map[..3], [Right, Left, Auto]);
        assert!(map[3..].iter().all(|r| *r == Auto));
    }

    #[test]
    fn drums_are_never_a_hand() {
        let f = file(&[
            T {
                channel: 9,
                ..track(line(0.0, &[36; 40]))
            },
            track(line(0.0, &[72, 40])),
        ]);
        let map = HandMap::detect(&f);
        assert_eq!(map.roles(), [Auto, Both]);
        assert!(f.tracks[0].notes.iter().all(|n| map.hand_of(n).is_none()));
        assert!(map.has_auto_notes() && map.has_both_hands());
        let forced = HandMap::with_roles(&f, &[Right, Left]);
        assert_eq!(forced.roles(), [Auto, Left]);
        let drums_only = file(&[T {
            channel: 9,
            ..track(line(0.0, &[36]))
        }]);
        let map = HandMap::detect(&drums_only);
        assert_eq!(map.roles(), [Auto]);
        assert!(!map.has_hand_notes());
    }

    #[test]
    fn one_piano_and_a_flute() {
        let map = roles(&[
            track(line(0.0, &[72, 40])),
            T {
                program: Some(73),
                channel: 1,
                ..track(line(0.0, &[80; 10]))
            },
        ]);
        assert_eq!(map, [Both, Auto]);
    }

    #[test]
    fn an_alberti_bass_stays_under_a_melody_that_dips() {
        let mut notes = Vec::new();
        for bar in 0..4 {
            let at = bar as f32 * 2.0;
            notes.extend(line(at, &[48, 55, 52, 55]).iter().map(|n| (n.0, n.1, 0.5)));
        }
        for (i, p) in [72, 67, 64, 60, 57, 60, 64, 67].into_iter().enumerate() {
            notes.push((i as f32, p, 1.0));
        }
        for (pitch, hand) in split(notes) {
            let expected = match pitch {
                48 | 52 | 55 => Hand::Left,
                _ => Hand::Right,
            };
            assert_eq!(hand, expected, "pitch {pitch}");
        }
    }

    #[test]
    fn a_left_chord_reaching_past_middle_c_stays_left() {
        let mut notes = Vec::new();
        for i in 0..6 {
            let at = i as f32;
            notes.extend([(at, 55, 0.9), (at, 60, 0.9), (at, 64, 0.9), (at, 76, 0.9)]);
        }
        for (pitch, hand) in split(notes) {
            let expected = if pitch == 76 { Hand::Right } else { Hand::Left };
            assert_eq!(hand, expected, "pitch {pitch}");
        }
    }

    #[test]
    fn a_single_line_melody_is_all_right() {
        let hands = split(line(0.0, &[72, 74, 76, 77, 79, 76, 72, 67, 71, 72]));
        assert!(hands.iter().all(|h| h.1 == Hand::Right));
    }

    #[test]
    fn with_roles_overrides_detection() {
        let f = file(&[track(line(0.0, &[72])), track(line(0.0, &[40]))]);
        assert_eq!(HandMap::detect(&f).roles(), [Right, Left]);
        let map = HandMap::with_roles(&f, &[Left]);
        assert_eq!(map.roles(), [Left, Auto]);
        assert_eq!(map.hand_of(&f.tracks[0].notes[0]), Some(Hand::Left));
        assert_eq!(map.hand_of(&f.tracks[1].notes[0]), None);
        assert!(!map.has_both_hands());
        assert_eq!(map.role(7), Auto);
    }

    #[test]
    fn a_track_without_a_program_takes_its_channels_from_the_file() {
        // Channel 1 is set to violin in another track: the second track is not a piano.
        let map = roles(&[
            T {
                program: Some(40),
                channel: 1,
                ..track(Vec::new())
            },
            T {
                channel: 1,
                ..track(line(0.0, &[70; 40]))
            },
            track(line(0.0, &[76; 20])),
            track(line(0.0, &[45; 20])),
        ]);
        assert_eq!(map, [Auto, Auto, Right, Left]);
    }

    #[test]
    fn a_tracks_own_program_wins_over_the_files() {
        let map = roles(&[
            T {
                program: Some(40),
                ..track(line(0.0, &[90]))
            },
            T {
                program: Some(0),
                ..track(line(2.0, &[72, 40]))
            },
        ]);
        assert_eq!(map, [Auto, Both]);
    }

    #[test]
    fn a_wide_chord_is_split_at_its_gap() {
        // 24 notes at once: a cluster low down and one high up, with a wide gap between.
        let notes: Vec<(f32, u8, f32)> = (0..12)
            .flat_map(|i| [(0.0, 36 + i, 0.5), (0.0, 72 + i, 0.5)])
            .collect();
        for (pitch, hand) in split(notes) {
            let expected = if pitch < 60 { Hand::Left } else { Hand::Right };
            assert_eq!(hand, expected, "pitch {pitch}");
        }
    }

    #[test]
    fn twenty_thousand_notes_at_one_instant_split_quickly() {
        let f = file(&[track(
            (0..20_000)
                .map(|i| (0.0, 24 + (i % 80) as u8, 1.0))
                .collect(),
        )]);
        assert_eq!(f.tracks[0].notes.len(), 20_000);
        let started = std::time::Instant::now();
        let map = HandMap::detect(&f);
        let took = started.elapsed();
        eprintln!("20,000 notes at one instant: {took:?}");
        assert!(map.has_both_hands());
        let limit = if cfg!(debug_assertions) { 1000 } else { 100 };
        assert!(took < Duration::from_millis(limit), "{took:?}");
    }

    #[test]
    fn twenty_thousand_notes_split_quickly() {
        // Three-note chords and a bass note, held over each other.
        let notes: Vec<(f32, u8, f32)> = (0..5000)
            .flat_map(|i| {
                let at = i as f32 * 0.1;
                let up = (i % 7) as u8;
                [
                    (at, 40 + up, 0.3),
                    (at, 64 + up, 0.15),
                    (at, 67 + up, 0.15),
                    (at, 72 + up, 0.15),
                ]
            })
            .collect();
        let f = file(&[track(notes)]);
        // And as many notes that are never released until the end.
        let held = file(&[track(
            (0..20_000)
                .map(|i| (i as f32 * 0.01, 24 + (i % 80) as u8, 250.0))
                .collect(),
        )]);
        let started = std::time::Instant::now();
        HandMap::detect(&held);
        let held_took = started.elapsed();
        let started = std::time::Instant::now();
        let map = HandMap::detect(&f);
        let took = started.elapsed();
        assert!(map.has_both_hands());
        assert_eq!(f.tracks[0].notes.len(), 20_000);
        // Well under 100 ms in release; unoptimised builds are several times slower.
        let limit = if cfg!(debug_assertions) { 1000 } else { 100 };
        assert!(took < Duration::from_millis(limit), "{took:?}");
        assert!(held_took < Duration::from_millis(limit), "{held_took:?}");
    }
}
