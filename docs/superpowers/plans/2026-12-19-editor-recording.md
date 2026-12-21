# Create: Recording and Editor (step 7a) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** A Create page where players record from keyboard or microphone, fix the take in a piano roll, and save a standard MIDI file to a "My recordings" folder the Library plays, ranks and shares.

**Architecture:**
- Input events get an arrival timestamp on the input thread.
- A pure editor core in `neothesia/src/create/` holds the recorder, edit document, undo, quantize and metronome schedule. It's fully unit-tested.
- A storage layer handles MIDI, the sidecar, the draft and file naming.
- An egui page draws Record, Edit and Save on top of them.
- MIDI writing and reading extends `course-model/src/smf.rs`.

**Tech Stack:** Rust 2024, egui via `neothesia/src/gfx`, midly, ron, sha2 (already used through `community-proto::ids::song_id`).

**Spec:** `docs/superpowers/specs/2026-12-19-editor-recording-design.md`

## Global Constraints

- Editor time unit: beats = quarter notes, as in `LessonNote`. 6/8 means 3 quarter beats per bar, clicked as 6 eighths with accents on clicks 1 and 4; its default grid is 1/8. Other default grids are 1/16.
- Tempo is 40–240 BPM, default 100. Metres are 4/4 (default), 2/4, 3/4 and 6/8. Count-in is 1 bar, on by default. The metronome is on by default.
- Hands: pitch < 60 is the left hand, otherwise the right hand. Microphone velocity is 80. Keyboard velocity is kept.
- Timestamps:
  - Each `DeviceEvent::Midi` carries `at: std::time::Instant`, stamped on the input thread at arrival.
  - Microphone notes are moved earlier by the calibrated mic latency (the existing routed `time_offset_secs`).
  - The metronome schedule uses the same clock.
- **Metronome click:**
  - 50 ms long, on synth channel 14, reserved for it;
  - accent note 96 at velocity 110, other beats note 84 at velocity 70;
  - never recorded, never sent to LUMI.
- **Take limits:** under 1 beat, or no notes, is discarded with "Nothing was recorded". At 20 minutes recording stops with "Recordings stop after 20 minutes".
- **Edit rules:**
  - undo depth is at least 100;
  - quantize values are 1/4, 1/8, 1/16 and triplet 1/8, applied to start and length at 100 %;
  - a same-pitch overlap is resolved by the later note shortening the earlier one;
  - a tempo change keeps beat positions.
- **Files:**
  - recordings live in `<config dir>/neothesia/recordings/<slug>.mid`;
  - a slug keeps `[A-Za-z0-9_-]` (spaces become `-`, lower-cased); an empty slug becomes `recording`;
  - when a name is taken, the player chooses "Replace" or "Save as new" (`-2`, `-3` …);
  - the sidecar is `<slug>.edit.ron` and holds the sha256 of its `.mid`; on a mismatch the `.mid` wins;
  - the draft is `recordings/.draft.ron`, written every 10 s and on page change, and deleted on a clean save. There is one draft slot.
- Title is required and both title and artist are ≤ 80 chars. They're written as the track-0 name meta and a text meta. The Library shows them only for files in the recordings folder.
- The recordings folder is added to the library scan like the community songs folder; it's not saved into the user's folder list.
- `Create` sits in the header between Courses and Community.
- `cargo test --workspace` stays green. `cargo clippy -q -p neothesia` warnings must not exceed the count measured before Task 1 (record it). Keep `every_character_in_the_ui_has_a_glyph` green.
- Commits end with the session's Co-Authored-By and Claude-Session lines; no model names.

## Review Focus

1. **Recording drift:** a note played at a known instant lands on the right beat. Task 3 `take_converts_instants_to_beats` uses fixed `Instant` offsets and the count-in.
2. **Crash mid-edit:** the draft restores the exact document. Task 4 `draft_round_trip_and_cleared_on_save`.
3. **Save over an existing name:** never silent. Task 4 `name_clash_requires_choice`.
4. **Undo after quantize, tempo change or trim:** restores exactly. Task 3 `undo_restores_every_command`.
5. **Saved file plays as two hands with its title:** Task 2 `smf_round_trip_meta_and_hands` and Task 4 `library_title_from_meta_only_in_recordings`.

---

### Task 1: Timestamped input events

**Files:** `devices/src/types.rs` (`DeviceEvent::Midi { device, channel, message, at: Instant }`), every producer in `devices/` (the MIDI callback, the mic path, `fake.rs`) and every match site in the workspace; `neothesia/src/scene/mod.rs`, `neothesia/src/app.rs`.

**Interfaces (Produces):**
- A new `PlyScene` method, `fn handle_midi_event_stamped(&mut self, channel: u8, message: &MidiMessage, at: Instant, time_offset_secs: f64)`. Its default calls `handle_midi_event_at(channel, message, time_offset_secs)`.
- `app.rs` calls the new method with the event's `at`. Nothing else changes in behaviour.

**Steps:**
- [ ] Record the clippy baseline.
- [ ] Write a failing test, `midi_event_stamped_on_arrival`: an event pushed through the fake backend gets an `at` between instants taken before and after the push.
- [ ] Implement it, then fix the match sites.
- [ ] `cargo test --workspace` green.
- [ ] Commit: "feat: input events carry their arrival time".

### Task 2: MIDI writer and reader with metadata

**Files:** `course-model/src/smf.rs`

**Interfaces (Produces):**
- `pub struct SmfMeta { pub bpm: f32, pub numerator: u8, pub denominator: u8 /* 4 or 8 */, pub title: Option<String>, pub artist: Option<String> }`
- `pub fn render_smf_with(notes: &[LessonNote], meta: &SmfMeta) -> Vec<u8>`. Track 0 is the right hand and track 1 the left. Track 0 carries the tempo, the time signature (denominator as a power of two), the title as `TrackName`, and the artist as `Text`.
- `render_smf(notes, bpm, beats_per_bar)` keeps its exact current bytes by calling `render_smf_with` with `numerator = beats_per_bar, denominator = 4`, and no title or artist.
- `pub fn read_smf(bytes: &[u8]) -> Result<(Vec<LessonNote>, SmfMeta), String>`. It's the inverse of the above. Track index gives the hand; a file with one track is split at pitch 60. It uses the first tempo and time signature, or 120 BPM and 4/4 when absent.

**Tests:**
- `render_smf_unchanged_bytes`: compare against `render_smf` output captured before the change, using a fixed input.
- `smf_round_trip_meta_and_hands`, for 4/4 and 6/8.
- `read_single_track_splits_at_middle_c`

**Commit:** "feat: SMF writer and reader with title, artist and metre".

### Task 3: Editor core (pure)

**Files:** Create `neothesia/src/create/{mod.rs,take.rs,doc.rs,metronome.rs}`.

**Interfaces (Produces):**
- `take.rs`:
  - `pub struct Recorder { bpm: f32, metre: Metre, start: Instant /* first beat after count-in */ }`
  - `fn on_event(&mut self, msg, at: Instant, offset_secs: f64)`
  - `fn stop(self, at: Instant) -> Result<Vec<LessonNote>, TakeError>`. `TakeError` is either `Empty` or `TooShort`.
  - `fn elapsed(&self, now) -> Duration` and `fn limit_reached(&self, now) -> bool` (20 min).
  - Rules:
    - notes still held at Stop end at Stop;
    - notes before `start` are clamped to beat 0;
    - a NoteOn with velocity 0 counts as a NoteOff;
    - the hand comes from the pitch rule.
- `pub enum Metre { FourFour, TwoFour, ThreeFour, SixEight }` with `beats_per_bar() -> f32` (4, 2, 3, 3), `clicks_per_bar()` (4, 2, 3, 6), `numerator/denominator()` and `default_grid()`.
- `doc.rs`:
  - `pub struct EditDoc { pub notes: Vec<LessonNote>, pub bpm: f32, pub metre: Metre, pub start_marker: f32, pub end_marker: Option<f32>, pub selection: BTreeSet<usize> }`. It's serde-serialisable for the draft and the sidecar. `LessonNote` gets `Serialize`/`Deserialize` in course-model if it lacks them.
  - `pub enum Command { Move { ids, d_beats, d_pitch }, Stretch { ids, d_len }, Add(LessonNote), Delete(ids), SetHand(ids, Hand), Quantize { ids /* empty = all */, grid: Grid }, SetMarkers(f32, Option<f32>), SetTempo(f32), SetMetre(Metre) }`
  - `pub struct Editor { doc, undo: Vec<EditDoc>, redo: Vec<EditDoc> }` with `apply(Command)`, `undo() -> bool` and `redo() -> bool`. Undo uses snapshots, capped at 200.
  - After every command, `normalize()` resolves same-pitch overlaps, enforces a minimum length of 1/64 beat, clamps pitch to 21..=108, and sorts.
  - `pub enum Grid { Quarter, Eighth, Sixteenth, TripletEighth }` with `beats() -> f32`.
  - `fn trimmed_notes(&self) -> Vec<LessonNote>`: notes inside the markers, shifted so that `start_marker` becomes 0.
- `metronome.rs`: `pub fn clicks_between(start: Instant, bpm, metre, from: Instant, to: Instant) -> Vec<(Instant, bool /*accent*/)>`. The count-in bar is included. It's pure.

**Tests:**
- `take_converts_instants_to_beats`: at 120 BPM, after a 1-bar count-in, a note at +0.5 s lands on beat 1.0.
- `held_notes_end_at_stop`
- `empty_and_short_takes_rejected`
- `mic_offset_shifts_earlier`
- `each_command_applies`
- `undo_restores_every_command`
- `undo_depth_at_least_100`
- `quantize_grids`, including triplets
- `same_pitch_overlap_shortens_earlier`
- `tempo_change_keeps_beats`
- `trimmed_notes_shift_to_zero`
- `clicks_accent_and_six_eight`

**Commit:** "feat: recording and editing core".

### Task 4: Recordings storage and Library integration

**Files:** Create `neothesia/src/create/store.rs`. Modify `context.rs` (scan dir) and the library title source (find where `Song`/library entries take `file.name`, and use `read_smf` meta for files under the recordings dir).

**Interfaces (Produces):**
- `pub fn recordings_dir_in(base: &Path) -> PathBuf`
- `pub fn slug(title) -> String`
- `pub enum SaveTarget { New, Replace(PathBuf) }`
- `pub fn save(dir, doc: &EditDoc, title, artist: Option<&str>, target: SaveTarget) -> Result<PathBuf, SaveError>`. `SaveError::NameTaken(PathBuf)` is returned when the target is `New` and the slug file exists without an explicit choice. To get a fresh name the caller passes `SaveTarget::New` after `next_free_name`.
- `pub fn next_free_name(dir, slug) -> PathBuf`
- `pub fn open(path) -> Result<EditDoc, String>`. It prefers a sidecar whose stored sha matches; otherwise it builds from `read_smf`.
- `pub fn write_draft(dir, &EditDoc)`, `read_draft(dir) -> Option<EditDoc>` and `clear_draft(dir)`. A successful save clears the draft.
- `pub fn is_recording(path, dir) -> bool`

**Tests:**
- `slug_rules`
- `name_clash_requires_choice`
- `save_writes_mid_and_sidecar`
- `sidecar_mismatch_falls_back_to_mid`
- `draft_round_trip_and_cleared_on_save`
- `library_title_from_meta_only_in_recordings`

All of them use a temp dir.

**Commit:** "feat: save, reopen and autosave recordings".

### Task 5: Create page UI

**Files:**
- Create `neothesia/src/scene/create/{mod.rs,record.rs,piano_roll.rs,save_form.rs}`.
- Modify:
  - `ui/components/header.rs`: `NavItem::Create`, between Courses and Community
  - `common.rs`: `ShowCreate { open: Option<PathBuf> }`
  - `nav.rs`: `Route::Create`
  - `app.rs`: the dispatch, as for Profile
  - the song details page: an **Edit** button when `is_recording`

**Behaviour:**
- **Record screen:**
  - the controls from the spec: input (Keyboard / Microphone), tempo, metre, metronome, count-in;
  - Record and Stop;
  - elapsed time and bar:beat;
  - a live strip of the notes being played;
  - a mic level meter when the input is the microphone.
- **Record disabled:** when there's no enabled MIDI input and the microphone isn't set up, Record is disabled with "Connect a keyboard or set up the microphone in Settings".
- **Device disconnects mid-take:** recording stops and the take is kept.
- **Events:** the page receives them through `handle_midi_event_stamped`.
- **Metronome:** clicks from `clicks_between` are sent each frame via `output_manager.connection().midi_event_untracked(14, …)`, each followed by its NoteOff 50 ms later.
- **Piano roll:**
  - time grid and keyboard;
  - colours for the two hands;
  - zoom and scroll with the wheel, Shift and Ctrl;
  - click, box-select and Ctrl-click;
  - drag to move or change pitch; drag the right edge to stretch;
  - double-click to add;
  - Delete key;
  - Left/Right hand buttons;
  - quantize menu;
  - marker handles;
  - tempo and metre fields;
  - a grid-snap toggle;
  - Space for play and pause, from the cursor, through the synth on the normal piano channels, with a moving cursor;
  - Ctrl/Cmd+Z undo and Ctrl/Cmd+Shift+Z redo.
- **Save form:** title (required) and artist. On `NameTaken`: "A recording with this name exists" with Replace / Save as new. After saving, the Library rescans and a toast "Saved to My recordings" appears.
- **Draft:**
  - it's written every 10 s and when leaving the page;
  - on entering Create with a draft, offer "Resume unsaved recording / Discard";
  - opening another recording or pressing New while a draft exists asks "Discard unsaved recording?".
- **Tests:**
  - `header_offers_create`
  - `route_create_key`
  - `record_disabled_without_inputs` (a state function)
  - `piano_roll_hit_test`: pure mapping from pointer to note, edge and empty space at a given zoom
  - `draft_prompt_states`

**Commit:** "feat: Create page with recording, piano roll and saving".

## Execution notes

| Batch | Tasks | Tier |
|---|---|---|
| A | 1–3 | Standard. Task 2 could go to a light implementer, but batching saves turns. |
| B | 4–5 | Standard |

Then one whole-branch review on the most capable model, one fix round, and a scoped re-review.
