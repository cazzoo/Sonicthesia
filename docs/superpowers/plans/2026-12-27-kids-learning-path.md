# Kids mode: the learning path

> Follows `2026-12-26-kids-mode.md` (all its rulings still hold). Approved mockup:
> `design/studio-stage/kids/Learn.dc.html` (1 `cqw` = 19.2 virtual px).

**Goal.** A fourth door that teaches: six stones lead from "low or high?" to playing the start of
Au clair de la lune from memory. On each stone the child listens, plays with the light, then without it.

## Rulings

- Stones: 0 Ear (who sang, the tall or the small one: 0, 7, 7, 0); 1 `[0,0,0]`; 2 `[0,1,2]`; 3 `[0,0,0,1,2,1]`;
  4 `[0,2,1,1,0]`; 5 the whole tune, which is `Tune::Moon.notes()`.
- A stone ends as `Alone` (star) when the Solo part had no help, else `Helped`. A mark never goes down.
- Stone n is open when n == 0 or stone n-1 has a mark. A press on a closed stone does nothing.
- Help comes in Solo only: after a wrong key, or 4 s after the last right one (or the start of Solo), the target
  lights up until it is played. Nothing red, no message.
- The ear stone never lights a key. Any wrong key sways, counts as help, and the note is sung again.
  It must not be solvable by sight: while the hidden note sounds, no character moves and no key lights up.
- A real piano's C tells low from high on every stone, by the octave the child plays in (see `2026-12-26-kids-mode.md`);
  before any note counts, the ear stone's C below 72 is the tall one (character 0), 72 and above the small one (7).
- Keys played while the characters sing are ignored by the game (a real keyboard still sounds).
- The marks are saved at once, when the stone ends, in `kids-learning` in the player's folder: six digits, 0 not yet,
  1 helped, 2 alone. Missing or unreadable text means all 0; it never blocks play. Saving failure: log only.
- Play time: a lesson with some progress is busy, like a tune, with the same grace.

## Task 4: rules and storage (`scene/kids/learn.rs`, `logic.rs`, `profiles.rs`)

```rust
pub const STONES: usize = 6;
pub enum Mark { NotYet, Helped, Alone }           // ordered
pub type Marks = [Mark; STONES];
pub enum Phase { Listen, Light, Solo }            // the ear stone alternates Listen and Solo and shows no phases
pub struct Lesson { stone: usize, phase: Phase, pos: usize, since: f64 /*phase start or last right key*/,
                    sung: usize, help: bool, helped: bool }
impl Lesson {
  new(stone, now); target() -> Option<usize> /*the next note, Light and Solo*/;
  lit_target(now) -> Option<usize>          // Light: target; Solo: target only when helping; ear stone: None
  press(i, now) -> Pressed { Ignored, Right, Wrong, Done }
  tick(now) -> Vec<Sung { character: usize, shown: bool }>   // notes to sing now; also moves phases on, and turns help on
  replay(now)                               // the ear button: back to Listen at pos 0 (ear stone: sing the same note again)
}
```
- Listen: 0.8 s before the first note, one note every 0.52 s, then 0.9 s and Light starts at pos 0. Each note once, even
  after a long frame. Light complete: 0.9 s pause during which presses are ignored, then Solo at pos 0.
  Ear stone: 0.8 s then the note, and presses count as soon as it has sounded; after a right answer 1.0 s before the next one;
  after a wrong one 0.9 s before the same one is sung again (presses in between still count).
- `replay` keeps `helped`. It does not count as help.
- `Game`: `Screen::Path`, `Screen::Lesson(usize)`, `lesson: Option<Lesson>`, `marks: Marks`, `walker: usize` (the stone the
  character stands beside: the first open stone without a mark, else the last stone; after a lesson, the next stone).
  `press` uses the lesson; Done updates the mark and starts the existing dance; after the dance the screen is Path.
  `key_for` gets the ear rule. `target()` for a lesson is `lit_target`, so that the keyboard glow needs no change; the
  C ambiguity of `key_for` must use the lesson's real next note, lit or not.
  `take_marks_changed() -> Option<Marks>` for the scene to save. `tick` returns the sung notes with the dance's, and
  shown ones also make their character jump and their key light up.
- `profiles.rs`: `kids_marks(data_dir)`, `save_kids_marks(data_dir, ..)`, tests as for the minutes.

Tests: every stone completes alone and with help, by the exact marks; help after 4 s and after a wrong key, gone after
the right one; no help in Light; the hidden note never shows; low and high C on the ear stone, the child's octave elsewhere (also when
the light is off); closed stones; marks never go down; next stone opens with help too; notes sung once after a long frame;
replay in each phase; leaving mid-lesson keeps the marks and forgets the lesson; sleep during a lesson.

## Task 5: screens (`view.rs`, `art.rs`, `mod.rs`, snapshots)

- Home: four doors of 403 x 576 px, 38 px apart (scaled down when narrow). The fourth, brown #6B3A1E, shows the dotted path,
  the star and the blue character. The song shelf keeps its three doors.
- Path: dotted path, six stones 250 px wide at the mockup's places (centred on wide canvases, scaled on narrow ones), closed ones
  grey, a star on `Alone`, the blue character beside the current one. Home button goes Home.
- Lesson: the usual keyboard and characters; three phase marks at the top (ear, bulb, star; current one amber and larger; the
  ear is a button that replays), a row of dots below (coloured in Listen and Light, grey until played in Solo and on the ear stone).
  Ear stone: only the replay button, the six other characters asleep and faded. The home button goes back to Path.
- Characters jump 77 px in a lesson, so that they never cover the dots. Reduced motion as elsewhere.
- Grown-ups panel: a "Learning" section with one line per stone: "Low and high sounds", "Do", "Do, ré, mi", "First phrase",
  "Second phrase", "Whole tune", and "On their own" (success), "With help" (accent text), "Not yet" (muted).
- Sung notes sound like the dance's (same release rules: panel, leave, sleep, close).
- Snapshots: home, path, lesson-listen, lesson-light, lesson-solo, lesson-ear, panel, at 1920, plus path and home at 1440 and 2560,
  panel at 130 % text.
- `design/STUDIO_STAGE.md`: extend "Kids mode".
