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

## Rulings after the review of Part A

1. **Sound with "Both" stays as before this work:** the game sounds every note, the player's hands included, on every song. Only scoring, wait mode, dimming and lights follow the hands. (With one hand chosen, the game plays the other hand and the accompaniment, as today.) Lesson rungs keep their own rule.
2. The game's notes are read after `waterfall.update`, so a loop or a restart does not sound old notes for a frame.
3. Drums are MIDI channel 10 (index 9) only, everywhere. Channel index 15 is an ordinary part.
4. `split_hands`: for an onset group of more than 16 notes, try only the split points next to its 8 largest pitch gaps, plus 0, the group's length and the split at 60. Measure 20,000 notes at one instant.
5. `is_piano`: a track with no program change of its own takes the first program set anywhere in the file on its first note's channel.
6. Old best scores on songs with accompaniment are kept. They counted more notes, so some can no longer be beaten. Say so in the pull request.

## Ruling 7, after trying real orchestral files

A small piano part was taken as both hands even when it entered after a minute. This replaces steps 2 and 4 of Task 2's `detect`. Names (step 1) still come first.

- Windows are the 4-second windows of the coverage count. A window is busy if any candidate starts a note in it.
- The piano tracks are the pool only if, together, they start notes in at least half of the busy windows. Otherwise the pool is all candidates.
- A piano pool keeps the anchors of step 4 and the extra voices of step 5; a single piano track is still `Both`.
- A pool of all candidates with two or more tracks, with or without pianos in the file:
  1. Keep only the tracks whose first note is at most 15 s after the song's first candidate note, if at least two do; else keep all.
  2. The first anchor is the widest coverage (ties: note count, then order). The second is the widest coverage among the tracks whose mean pitch is at least 5 semitones from the first's; if there is none, the widest of the rest.
  3. The higher mean pitch is `Right`, the other `Left`; every other track is `Auto`.

## Part B: hand choice and note map

Approved mockup: style A (each note a small dash), compact. The values below are complete.
Hand colours are the editor's (`hand_color`): right = `NOTE_PALETTE[0]` amber, left = `NOTE_PALETTE[1]` blue. Move `hand_color` to a shared place and use it everywhere.

### Task 5. Note map in the play timeline (`play_hud/timeline.rs`, new `play_hud/note_map.rs`)
It replaces the thin track inside the same 40 px wide `timeline_track`. No panel behind it. The bottom is the start, as today.
- Two lanes of 16 px with a 4 px gap: left hand at `track.x`, right hand at `track.x + 20`. Low pitch on the left of each lane, high on the right, scaled to that hand's own range (at least 12 semitones). A song with notes for one hand only shows that one lane.
- Pure builder, tested without a window: `build(notes with hands, song_len, height) -> NoteMap`. Each lane is a grid of 16 columns by rows of 2 px. A note fills 3 columns from `round(p * 13)` and the rows it spans (at least one; a note of two rows or more leaves its last row empty so repeated notes stay apart). Merge each row's filled cells into runs, then equal runs of neighbouring rows into rectangles: no overlaps, so opacity never adds up, and the number of rectangles has a fixed upper bound. More notes give a fuller lane.
- Built once and cached; rebuilt only when the song's hands or the track height change.
- Opacity: notes still to come 0.95, notes already played 0.35. The hand not being played: 0.2 and 0.1. Accompaniment and drums are not drawn. A rectangle that crosses the playhead is drawn in two parts.
- Playhead: a 2 px line in the `text` colour, 4 px wider than the lanes on each side, instead of the amber thumb. Above it, a band of `text` at 14 % shows the stretch of the song that is on screen (from the fall speed).
- Loop: a bracket in the `text` colour at 70 % on the right of the lanes, with its two handles. Dragging, reach, snapping, seeking, hover time, "Locked in lessons" and both time labels work as today. The bar ticks go.

### Task 6. Hand choice in play (`play_hud`, `playing/mod.rs`)
- A small three-part control under the score card, at x 40, 12 px below it: `L`, `L+R`, `R`, 156 x 48 (times the text scale), hit areas at least 44 px, a dot in the hand's colour before L and R, the selected part on `accent_soft`. Tooltips "Left hand", "Both hands", "Right hand". It fades with the timeline. Hidden when the song has no notes for both hands; shown greyed with the lesson lock in a lesson. The timeline top moves down only as far as needed for the control and the time label at text scale 1.3. Add it to the layout overlap tests at every width and text scale.
- `HudAction::SetHands(HandSelection)`. It keeps the position and the pause state, releases the notes the game is sounding, clears the waiting notes, updates dimming, lights, subtitle and the session (so the song page, a restart and a return from settings keep the choice).
- Score: the live score starts again from zero for the new hand. A run in which the hands changed after the first note was due is never ranked, never a best score, and never enters the coach's kept runs. Reuse the existing rule for runs broken by a seek if it fits. Restart gives a clean run.
- Tests: switching to the right hand mid-song stops waiting for left notes, dims them and makes the game play them; switching back; a run with a switch is not ranked nor saved as best; restart clears that; no control for a one-hand song; locked in a lesson.

### Task 7. Hand per track on the song page (`song_details`)
- The Tracks card's "You play" / "Plays for you" chip becomes a menu button, about 186 px wide, 44 px high: a dot (right amber, left blue, both `success`, plays for you `text_muted`), the role and a chevron. Menu: `Right hand`, `Left hand`, `Both hands`, `Plays for you`. `Both hands` splits the track automatically. Drum rows keep a plain "Plays for you" label. Use the kit's select or menu; it opens upwards when there is no room below. The eye stays for tracks that play for you.
- Under each row's instrument, a 6 px strip shows where the track has notes over the song, in the role's colour, and the subtitle gains `· starts at m:ss`. Rows are at most 72 px high. Check the card and the Progress card below it still fit at every width.
- The card's title row says, right aligned in Caption: `Hands found automatically`, or `Changed by you` with a `Reset` link once roles differ from the detected ones.
- Changing a role updates the song's `HandMap` at once, with the Hands control, and is saved for that song in the song library database (per player profile, next to the other per-song data, with a migration in the style already used). It is applied wherever the song is loaded: song page, home, resume, coach drills, play. If no track is left in a hand, that hand is simply not offered.
- Tests: the saved roles come back after reloading the song; reset; a file whose number of tracks no longer matches the saved roles falls back to detection; clicking through the menu; layout at the rail width.

### Task 8. Docs and pictures
Update `design/STUDIO_STAGE.md` (play view, song page). Refresh only the snapshot PNGs that changed, plus one of the play view with a right-hand-only choice and one of the song page with an orchestral file. Public-domain titles only. Then fmt, clippy and the full test suite.
