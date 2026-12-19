# Create: recording and editor (step 7a): design

## Why

Players should be able to make songs, not only play them: record what they play, clean it up,
keep it in the Library and share it on Community (6a). Step 7b (paid AI transcription on the
community server, decided: server-side, credits bought through a payment provider's hosted
checkout) will feed its results into this same editor.

## Goals

- A **Create** page in the shared header: Record → Edit → Save.
- Record from the MIDI keyboard (any enabled MIDI input, LUMI included) or from the microphone
  (the existing one-note-at-a-time detector).
- A piano-roll editor to fix the take.
- Saved recordings are standard MIDI files in a "My recordings" folder that the Library scans; they
  play, rank (6b fingerprint rules apply) and share like any song.
- Any saved recording can be reopened in the editor.

## Non-goals (7a)

AI transcription (7b), recording audio, editing arbitrary MIDI files from other sources (only
files in My recordings open in the editor), multiple instruments/tracks beyond two hands,
sustain-pedal editing, tempo changes inside a song, time signatures other than 2/4, 3/4, 4/4,
6/8, sheet-music view.

## Anti-goals

- Never lose a take: a crash or quitting mid-edit must not lose what was recorded.
- No overwriting without asking: saving over an existing recording asks first.
- The recording must not drift: what is saved sounds like what was played (within one tick).

## Approach

Picked: **in-game page reusing the game's own pieces**: MIDI input routing, the synth for
playback and metronome, `course-model`'s `LessonNote` (hand, pitch, start/length in beats,
velocity) as the editor's note model and `render_smf` as the writer, the library scan for
discovery. Considered and dropped: a separate editor program (duplicates input, sound and
library); importing a third-party editor crate (none fits egui + our note model).

## Record

- Settings on the Record screen: **Input** (Keyboard / Microphone; keyboard = all enabled MIDI
  inputs), **Tempo** (40–240 BPM, default 100), **Time signature** (4/4 default; 2/4, 3/4, 6/8),
  **Metronome** on/off (default on), **Count-in** 1 bar (on by default).
- Record / Stop. While recording: elapsed time, bar:beat, a live strip of the notes played, a level
  meter when the microphone is the input.
- Timing comes from the input event timestamps (the same ones the play scene uses), converted to
  beats with the chosen tempo; notes still held at Stop end at Stop.
- Velocity is kept from the keyboard; microphone notes get velocity 80.
- Hand: notes below middle C (MIDI 60) are left hand, the rest right hand; fixable in the editor.
- Metronome: a short click through the game synth on the percussion channel, accented on beat 1;
  never recorded.
- A take under 1 beat or with no notes is discarded with a message.

## Edit (piano roll)

- Horizontal time in bars/beats with a grid, vertical pitch with a keyboard on the left; right hand
  and left hand notes in two colours; zoom and scroll both axes.
- Tools: select (click, drag a box, Ctrl/Cmd for more), move (drag; vertical changes pitch),
  stretch (drag the right edge), add (double-click on empty space adds a note of the grid length),
  delete (Delete key / button), change hand of the selection (button: Left / Right).
- **Quantize** selection (or all when nothing is selected) to 1/4, 1/8, 1/16 or triplet 1/8,
  start and length; strength 100 %.
- **Trim**: set start and end markers; notes outside are removed on save, and the song starts at
  the start marker.
- **Tempo** and **time signature** can be changed after recording: notes keep their beat positions
  (so the song gets faster or slower), which is what fixing a wrong tempo needs.
- Playback from the cursor with the game synth; Space toggles play; the cursor follows.
- Undo / Redo (Ctrl/Cmd+Z, Ctrl/Cmd+Shift+Z), at least 100 steps, for every edit.
- Grid snap on by default (follows the quantize value), toggle to place freely.

## Save and reopen

- Save asks for a **title** (required, ≤ 80 chars) and **artist** (optional, ≤ 80 chars).
- File: `<config dir>/neothesia/recordings/<slug of title>.mid`; a name clash asks "Replace /
  Save as new" (new = `-2`, `-3` …). The folder is added to the library scan the same way as the
  community songs folder (not saved into the user's folder list).
- Written with `render_smf` (track 0 right hand, track 1 left hand) plus title and artist as
  track-name / text meta events and the time signature, so the Library shows the title.
- An **editor sidecar** `<same name>.edit.ron` keeps what MIDI loses (markers, grid, original take
  tempo) so reopening restores the session. Opening a recording without a sidecar still works.
- Recordings show **Edit** on their song page; Share works as for any song.
- **Autosave**: the current take and edits are written to `recordings/.draft.ron` every 10 s and on
  every page change; on next visit to Create the player is offered "Resume unsaved recording /
  Discard". A clean save deletes the draft.

## Header

`Create` goes between Courses and Community. Leaving Create with unsaved changes keeps the draft
(no blocking dialog).

## Settled after the builder check (my calls)

- **Timestamps:** each input event is stamped with a monotonic clock (`Instant`) when it
  arrives on the input thread (MIDI callback, microphone detector output), and that stamp travels
  with the event to the Create page. No frame-time stamping. Microphone notes are shifted earlier
  by the calibrated microphone latency (step 2c). The metronome is scheduled from the same clock.
  No output-latency compensation for keyboard input (the player hears their own keyboard).
- **Note model and metres:** editor beats are quarter notes (as `LessonNote`). 6/8 is 3 quarter
  beats per bar, clicked as 6 eighths with accents on 1 and 4; its grid default is 1/8.
- **Writer:** add `render_smf_with(notes, &SmfMeta { bpm, numerator, denominator, title,
  artist })` in `course-model`; the existing `render_smf` becomes a wrapper with today's output,
  so courses don't change.
- **Library title:** for files in the recordings folder only, the Library shows the track-0 name
  meta (title) and text meta (artist) when present; other songs keep their file name.
- **Metronome click:** a short (50 ms) high piano note played through the game synth on a
  channel reserved for it (accent MIDI 96, other beats 84, quieter), so it works with any sound
  bank; never sent to LUMI, never recorded.
- **Microphone:** it already produces note-on/note-off events through the devices layer (2c); the
  recorder treats them like keyboard events. Its minimum note length and gap handling stay as the
  detector has them.
- **Hands:** saved as two tracks (0 right, 1 left), which the play scene already reads as hands.
  Any save after an edit changes the file and so its fingerprint: it is a new leaderboard.
- **Sidecar vs MIDI:** the sidecar stores the sha256 of the `.mid` it belongs to; if they differ,
  the `.mid` wins and the sidecar is ignored. **One draft slot:** opening another recording or
  starting a new one while a draft exists asks "Discard unsaved recording?".

## Edge cases the builder must handle

- No MIDI input and the microphone not set up: Record is disabled with "Connect a keyboard or set up
  the microphone in Settings".
- Device disconnected mid-recording: recording stops, the take is kept.
- Very long take (> 20 min): recording stops at 20 min with a message.
- Overlapping notes of the same pitch after editing: the later one shortens the earlier (MIDI can't
  hold both).
- Title with characters not allowed in file names: slug keeps letters, digits, `-`, `_`; empty slug
  → `recording`.

## Left to the builder

Exact layout within the existing style, colours, zoom limits, how the piano-roll renders
efficiently, where draft and sidecar serialisation live.
