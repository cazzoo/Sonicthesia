# Hands and note map

Why: on songs with several instruments one "hand" could start a minute late (the two busiest tracks were taken as the hands, whatever they were), one-track files had no hand choice at all, and "Both" asked the player to play every instrument.

Part A (tasks 1 to 4) has no new controls. Part B (hand choice in play, role menu per track, note map) follows the approved mockup and is planned in a second section once the mockup is approved.

## Part A: hand detection

### Task 1. One track per channel for format-0 files (`midi-file/src/file.rs`, `track.rs`)
A format-0 (single track) file whose notes sit on two or more channels is loaded as one `MidiTrack` per channel that has notes, in channel order.
- Every channel event goes to its channel's track. Events of a channel without notes go to the first track. No event is lost or duplicated.
- `track_id` is the index in `file.tracks`; `track_color_id` counts note tracks as today. Tempo, measures and time signatures still come from the raw file.
- Split tracks have `name: None` (a format-0 track name is the song's title). A one-channel format-0 file is unchanged.
- Tests: two channels give two tracks with the right notes, programs and instrument; same pitch held on two channels at once keeps both notes; total event count unchanged; one channel unchanged; `measures` equal before and after.

### Task 2. `HandMap` (`midi-file/src/hands.rs`)
```rust
pub enum Hand { Left, Right }
/// Who plays a track. `Auto`: the game does.
pub enum TrackRole { Right, Left, Both, Auto }
pub struct HandMap { /* roles by track index; per-note hands of the `Both` tracks */ }
impl HandMap {
    pub fn detect(file: &MidiFile) -> Self;
    pub fn with_roles(file: &MidiFile, roles: &[TrackRole]) -> Self; // missing entries: Auto; drum-only tracks always Auto
    pub fn role(&self, track_id: usize) -> TrackRole;
    pub fn roles(&self) -> &[TrackRole];
    pub fn hand_of(&self, note: &MidiNote) -> Option<Hand>; // None: Auto track or drum note (channel 9)
    pub fn has_both_hands(&self) -> bool; // at least one note in each hand
}
```
`detect`, in order (only tracks with non-drum notes are candidates):
1. **Names.** Split each lowercased name into words. Right: `right`, `rh`, `droite`, `md`, `treble`, `upper`, or `r.h.`. Left: `left`, `lh`, `gauche`, `mg`, `lower`, or `l.h.`; plus the phrase `bass clef`. (`bass` alone is an instrument.) If at least one candidate is named right and one left, those get their role, all others `Auto`. Stop.
2. **Pool.** Candidates whose program is a piano (GM 0 to 7; no program change counts as piano). If there is none, all candidates.
3. **One track in the pool:** `Both`. The rest `Auto`.
4. **Two or more:** anchors are the two tracks with the widest coverage: the number of 4-second windows in which a note starts; ties by note count, then track order. The anchor with the higher mean pitch is `Right`, the other `Left`.
5. **Other pool tracks:** if the pool is made of pianos and has at most 4 tracks, each takes the role of the anchor whose mean pitch is nearer; otherwise `Auto`.
6. Empty candidates: all `Auto`.

Splitting a `Both` track (per note), beam search over onsets:
```
groups = notes sorted by start, grouped while start - group_start <= 30 ms, each sorted by pitch
state = { cost, left_pos = 48, right_pos = 72, left_held, right_held: [(pitch, end)], back-pointer }
for each group, for each state, for k in 0..=len (lowest k notes to Left, the rest to Right):
    for each hand with notes (centre = mean pitch of its new notes):
        cost += 0.30 * min(|centre - pos|, 24)
        span = max - min over its new notes and the notes it still holds
        cost += 4.0 * max(0, span - 12)
        cost += 0.15 * sum(how far each note is on the wrong side of 60)
    cost += 6.0 for each new Left pitch above the lowest new or held Right pitch (crossing), and the mirror
    pos = centre for a hand that played; an idle hand keeps its position
keep the 16 cheapest states; the answer is the cheapest at the end
```
The weights are a starting point: tune them only to make the tests pass, and say so. Must handle 20,000 notes in well under 100 ms in release.

Tests: named hands win over note counts, in English and French; piano pair plus a busier violin track that enters at 62 s gives the piano pair, violins `Auto`; a piano right hand and left hand where a third piano voice joins the nearer hand; an 8-track file without programs uses the two widest-coverage tracks and not a busier late one; drums never a hand; single piano plus flute is `Both` plus `Auto`; one track with an Alberti bass (48 to 55) under a melody that dips to 57 keeps the melody `Right`; a left-hand chord reaching 64 under a melody at 76 stays `Left`; a single-line melody around 72 is all `Right`; `with_roles` overrides.

### Task 3. Use it everywhere
- Remove `midi_file::hand_tracks`, `course_model::smf::two_part_map` and `hand_for`. All callers use `HandMap`: the play scene, scoring and `score.rs`, the coach recorder and analysis, drill generation (`course-model/src/generate.rs`), the song page. The hand shown by the coach, drilled and scored must be the same.
- `HandFocus` holds an `Arc<HandMap>` and the active hand (it stops being `Copy`). `is_scored(note)`: the hand of the note is active. Lesson rungs and drills keep their explicit right and left tracks through `HandMap::with_roles`.
- **"Both" on a song with accompaniment:** the player plays the two hands, the game plays `Auto` tracks. Only when the map has no hand notes at all does everything count, as today.
- The waterfall dims by note, not by track, so a split track can dim one hand. Without a focus nothing changes.
- The hidden-track rule (`show_tracks_you_play`, "You play" / "Plays for you") follows the roles. A `Both` track is "You play" for every choice.
- `show_hands()` is `has_both_hands()`.
- `Song` carries its map (`Song::hands`), built once in `Song::new`.
- Check the wait mode, the auto-played notes, LUMI lights, the high score rule and `community/ranked.rs`: a ranked run's total notes must match what the server or the older scores expect. Report any mismatch instead of guessing.
- Tests: one-track song with Right chosen scores and waits only for right notes and auto-plays the rest; song with violins and Both does not wait for violins and plays them; existing tests updated only where the behaviour above changes them.

### Task 4. Checks
`cargo fmt --all`, clippy as CI runs it, and the test suite. Note the change in `docs/superpowers/notes/2026-12-21-0b-carry-forward.md` only if an open item there is closed by it.
