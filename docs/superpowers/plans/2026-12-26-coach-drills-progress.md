# Coach: drills and song progress

Finishes the courses plan (`2026-12-16-courses.md`, Task 9): an entry point to the drill on a weak
passage, and the Progress view on a song's page. The mockup was approved on 2026-12-26 with one
change: the Score screen keeps the free loop next to the guided drill.

Base branch: `feat/local-player-profiles`. All UI copy is English. Use only kit widgets, `theme()`
colours and `TextStyle`s. Nothing below reads the database per frame.

## Rulings

1. Score, Hardest bars: each row has two buttons, "Step by step" (starts the drill) then "Loop" (opens
   the song page with the loop set, today's behaviour).
2. Song page: the Leaderboard card becomes a two-tab card, `Progress | <board title>`. Progress is
   the default tab. The All / Following control shows only on the board tab.
3. Only timed runs of the song itself count, as in `section_trend`. Drill runs stay out of the trend,
   so it compares like with like. The speed of each run is shown under its bar.
4. No new storage and no schema change.

## Task 1: the drill itself (backend)

- `course-model/src/generate.rs`, `song_file_notes`: skip notes on channel 9, both in the
  output and when picking the two parts (a drum track must not count as a hand). Check how the play scene
  decides which notes are expected from the player and keep the drill consistent with it.
- `course/drill.rs`, `drill_lesson`: when `mostly_hand` is `None`, render the passage's notes and, if only
  one hand plays there, use that hand instead of `Hands::Both` (a two-hand ladder would hold empty
  rungs that pass by themselves). If the notes cannot be read keep `Both`.
- `drill_lesson`: take the time signature in force at the passage's first bar, not the song's first one, if
  `midi_file` exposes when each signature starts. If it does not, leave it and say so in the report.
- `courses/lesson_data.rs`, `Leave`: `from_origin(Some(Route::Song(_)))` is `Leave::Song`;
  `resolve(drill, origin)` is `origin.unwrap_or(if drill { Song } else { Back })`. The label must name the
  page Back really opens (a run started from Home goes back to Home). Verify against `history` and
  `record_navigation` in `app.rs`, for a drill started from Score and from the song page.
- `coach/analysis.rs`:

  ```rust
  /// One timed run's result on a passage.
  #[derive(Debug, Clone, Copy, PartialEq)]
  pub struct RunPoint { pub error_rate: f32, pub speed: f32 }
  /// oldest first; `section_trend` becomes a map over this
  pub fn section_points(runs: &[RunRecord], bars: &BarMap, section: (u32, u32)) -> Vec<RunPoint>
  /// Timed runs of the song itself among `runs`.
  pub fn timed_song_runs(runs: &[RunRecord]) -> usize
  ```
- Tests: drum notes are left out; a one-hand passage gives a one-hand ladder; a true two-hand passage
  still gives `Both`; `Leave` for Song, Home and no origin; `section_points` keeps order and speeds
  and skips untimed, drill and lesson runs.

## Task 2: Score screen

- `score/data.rs`: `BarRow` gains `section: WeakSection`. `HardestView` gains
  `timed_runs: usize` (the song's timed runs, at most 5, among those already loaded; extend
  `Advice` rather than reading the database twice).
- Card subtitle: "from your last {n} runs" with n = `timed_runs` when there are rows, no subtitle otherwise.
- Empty card: with `timed_runs < 3`, title "Tricky bars show up after 3 runs", second line
  "Finish the song in Practice or Play." and no check icon. With 3 or more keep "No tricky bars this time".
- `score/view.rs` rows: two compact Secondary buttons on the right, "Step by step" then "Loop", `space::S8` apart.
  `Outcome.practice` stays for Loop; add `drill: Option<usize>` (row index), so `Outcome` stays small.
  Reuse the `stacked` branch when both do not fit beside a readable text (keep at least 170 px for it);
  in it both buttons sit side by side.
- Under the rows, when it fits above the tip, one Small muted line: "Step by step starts slow and waits
  for you, then speeds up to 100%." Leave it out when there is no room.
- `score/mod.rs`: `drill` sends `NeothesiaEvent::StartDrill { song_path, section }`. Rows only exist for
  songs with a path.
- Tests: each button of each row sends its own event and never the other; counts in the subtitle; the
  two empty states; both buttons stay inside the card at 1440, 1920 and at 130 % text.

## Task 3: Progress on the song page

New file `song_details/progress.rs` (pure data):

```rust
pub struct Passage { pub section: WeakSection, pub points: Vec<RunPoint> }
pub enum ProgressView {
    /// Fewer than 3 timed runs (0, 1 or 2).
    Locked { runs: usize },
    /// No weak passage: the whole song, run by run.
    Clean { points: Vec<RunPoint> },
    Tricky { passages: Vec<Passage> },   // worst first, at most 3
}
pub const MAX_POINTS: usize = 8;          // the newest 8, oldest first
pub fn progress_view(runs: &[RunRecord], bars: &BarMap) -> ProgressView
pub enum Trend { Better, Steady, Worse }
/// first vs last shown point; 5 points of percentage or more is a change
pub fn trend(points: &[RunPoint]) -> Trend
pub fn trend_text(points: &[RunPoint]) -> String
//  Better "Improving: 55% → 28% missed" | Worse "28% missed, up from 20%" | Steady "Steady: around 30% missed"
//  a single point: "30% missed"
pub fn why_text(section: &WeakSection) -> String   // "Mostly left-hand leaps", as `coach_text` words it; "" if unknown
pub fn speed_text(speed: f32) -> String            // "×1", "×0.75", "×0.6" (two decimals at most)
```

- `PlySongSelectedScene::new` reads `recent_runs(path, 20)` once and stores the view in `SideData`. A song
  without a path is `Locked { runs: 0 }`.
- Card, in order (heights from the kit; the card's inner height is about 290 px at 1920 with two tracks):
  1. Header: `segmented_fit` tabs. On Progress, a Caption at the right: "Notes missed, by run and speed"
     (dropped when it does not fit; not shown when Locked). On the board tab the scope control, moved to
     its own row under the tabs when both do not fit side by side.
  2. Tricky: one selectable chip per passage ("Bars 12–16"), only when there are two or more; with one passage
     its label leads the trend line instead. Then trend text (BodyStrong; `success` when Better, else `text`) with
     the why text under it, and at the right a Secondary medium button "Step by step".
  3. Chart: one bar per point, scaled to the largest value shown, value above (Caption), speed under (Caption).
     The last bar is `success` when Better, else `accent`; the others a muted fill. It takes the space left; when that is
     under 40 px of bar height leave out the chart, never overlap.
  4. Clean: check icon, "No tricky bars right now", "Notes missed in the whole song, run by run", then the chart.
  5. Locked: "Your tricky bars show up after 3 runs", "Finish the song in Practice or Play. Learn mode waits for
     you, so it doesn't count.", three segments with `runs` filled, "{runs} of 3 runs".
- The button sends `StartDrill` through a new `Pending::Drill(usize)`.
- Section strip (`paint_strip`): columns that hold a bar of a weak passage use `danger` (the selection's `accent` wins).
  When there are any, the centre caption is "Red bars are the ones you miss most. Drag to loop." with a small `danger`
  square before it, or the current caption when it does not fit or in Play mode. Do not rely on colour alone:
  the caption explains it and the passages are named in the card.
- The selected tab and passage live in `DetailsUi`. The board tab behaves as today in its three modes.
- Tests: the three views and their thresholds, the texts, tab switching, the passage chip changing what the button
  sends, nothing outside the card at 1440 (rail) and 1920, at text scales 100 % and 130 %, with 1, 2 and 6 tracks.

## Task 4: docs and screenshots

- `design/STUDIO_STAGE.md`: update the Score and Song details sections.
- Snapshots: refresh the song details (Progress tab, all four existing files) and score PNGs through the existing
  ignored tests; add `song-details-progress-clean-dark.png`, `song-details-progress-locked-dark.png` and
  `score-first-run-dark.png` if the empty state changed. Public-domain titles only.
- Copy this plan to `docs/superpowers/plans/`.
