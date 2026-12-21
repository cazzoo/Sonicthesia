# Batch 2: Score and Profile (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its weight (Light or Standard); implementers never dispatch subagents.

**Goal:** Rebuild the post-song Score screen (accuracy ring, grade, stars, timing chart, hardest bars with "Practice these bars", XP, ranking and streak) and the Profile page (level, streak calendar, challenges, totals, achievements, recent runs) on the 0b kit.

**Architecture:**
- **Score** moves out of `scene/ply_scene.rs` into `scene/score/{mod,data,view}.rs`, with the same split as batch 1's scenes.
  - It is a `SceneLayout::FullFlex` page with no sidebar.
  - Its pure state is a `ScoreView`, built once from `ScoreData`, the progress rewards, the coach advice and the community outcome.
- **Profile** becomes `scene/profile/{mod,data,view}.rs`, on `SceneLayout::Shell(SidebarItem::Profile)`.
  - Its pure state is a `ProfileView`, built from `ProfileSnapshot` plus a new recent-runs query.
- **New data:**
  - a per-run timing histogram, carried in `RunSummary`;
  - per-run mode, hands and speed columns in `runs` (schema v10);
  - a cross-song recent-runs query;
  - a structured `RankView` in place of the free-text rank line.

**Tech stack:** Rust, the `gfx` shim and the 0b kit, rusqlite (`song_library`), `progress` engine, `coach` advice.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 2, decisions). Mockups: `design/studio-stage/2/` (copied in Task 1). Boards: `Score`, `ScoreStates`, `Profile`, `ProfileRail`, also on the canvas https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf.

## Global Constraints

- Every Global Constraint of the 0b, 0c and batch 1 plans still binds:
  - tokens only, no hex literals;
  - the `TextStyle` API, nothing smaller than Caption;
  - 44 px minimum hit area;
  - motion tokens, and reduce motion snaps every tween;
  - focus rings;
  - kit calls only in `render()`;
  - shell layout values and the Escape order (overlay, then Back);
  - commit trailers;
  - only public-domain titles and invented nicknames in fixtures;
  - no model names in code or docs.
- Clippy for the neothesia bin stays at or below 183 warnings, with no new ones. `cargo test --workspace` passes.
- No database or file-system call in `render`. Queries run once when the scene is built, or on an event.
- Stars use the 5-star scale everywhere (`kit::star_rating(.., filled, 5)`), from `ScoreData.stars` (0–5). Today's 3-star cap is removed.
- The breakdown labels map `perfect_count` → "Perfect", `good_count` → "Great", `okay_count` → "Good", and `missed_notes` → "Miss".
- Grade letters come from `scoring/stars.rs` (S ≥95, A ≥85, B ≥70, C ≥55, D ≥40, F). The page shows "Grade {letter}".
- Score keys: R retries, Enter opens the Library, Escape goes back. The caption reads exactly "R retry · Enter library · Esc back".
- Copy is exactly as in the mockups unless this plan says otherwise.

## Rulings made while planning (open to the user's correction)

1. **"View replay" is dropped.** It only restarted the song. The actions are Retry, Back to song and Library; "Next song" was misnamed and is now Library.
2. **Lesson and drill results keep their own card** in `courses/lesson_scene.rs`, which is redesigned with Learn in batch 3. The song Score screen has no "Next in course".
3. **The timing chart is built from the run's own notes.** At save time, the hit timings are binned into 21 bins of 20 ms across ±210 ms. Values below −210 ms go in bin 0, and values above +210 ms go in bin 20.
4. **The Following list and the activity feed leave Profile.** Profile keeps a "Following N →" pill that opens Community; the list and feed are rebuilt in Community (batch 4). The pill is hidden when community is off.
5. **Recent runs come from `runs`.** Schema v10 adds `mode`, `hands` and `speed_pct`. Rows from before v10 show only the time ago, with no mode. Lesson and drill runs (`lesson:` and `drill:` keys) are excluded. Accuracy is hits ÷ notes from `run_notes`, and stars come from the same star function as the score.
6. **"Practice these bars" opens Song details with that bar range set as the loop.** The mode is Practice, because loops are off in Play. Song details opens as a normal page (recorded in history), so Back returns to the Score's back target.
7. **Achievements order:** unlocked first (definition order), then locked ones by progress fraction (highest first), then hidden ones. The grid shows 9 (3 × 3) at 1920 and 6 (2 × 3) in the rail layout. "Show all 31 →" expands the card to every achievement, and the page scrolls.

## Review Focus

1. **A brand-new user:** no runs, no XP, no achievements, a 0-day streak and an empty calendar. Profile renders every card with sensible empty copy and no panic on empty vectors.
2. **A 2-second run aborted early:** zero notes hit, no XP, and no coach advice. Score shows 0%, Grade F, "No XP — runs under 30 s don't count", "No tricky bars this time", and no division by zero.
3. **A database from before v10:** the migration adds the columns, and old runs list without a mode.
4. **Community off, offline, or pending:** the ranking row is hidden, or shows "Ranking pending · Sent when the server is reachable", or updates when the ack arrives without rebuilding the scene.
5. **A song deleted after its runs were recorded:** Recent runs skips rows whose song no longer exists, and "Practice these bars" on a deleted song shows a toast rather than panicking.

---

### Task 1 (Light): mockups, spec notes, plan

**Files:** copy `/tmp/claude-0/s/069448096964/scratchpad/canvas/project/{Score,ScoreStates,Profile,ProfileRail}.dc.html` into `design/studio-stage/2/`. Modify the spec.

- [ ] Copy the files byte for byte.
- [ ] Spec, Batch 2 bullets:
  - In *Score*, replace "Actions: Retry, Next in course or Back to song" with "Actions: Retry, Back to song, Library (lesson results stay on the lesson card, redesigned in batch 3)".
  - In *Profile*, replace "stats and history" with "totals and recent runs; the following list moves to Community".
  - Add `*2 mockups*: design/studio-stage/2/ (Score, ScoreStates, Profile, ProfileRail), approved 2026-12-21.`
- [ ] Add decision 12, which summarises rulings 1, 3, 4 and 5 of this plan in one line each.
- [ ] Commit `design: batch 2 mockups and spec notes`.

### Task 2 (Standard): score and run data

**Files:** `scoring/run_summary.rs`, `scene/ply_scene.rs` (save path only), `coach/recorder.rs`, `song_library/database.rs`, `community/ranked.rs` or `scene/leaderboard_panel.rs`. Create `scene/score/data.rs` (only its data types for now) and `scene/profile/data.rs` (only `RecentRun` for now).

**Interfaces:**
- `pub fn timing_histogram(notes: &[NoteRecord]) -> [u32; 21]` in `coach/recorder.rs`. It bins `Hit{timing_ms}` into 20 ms bins centred on 0, with the outer bins catching everything beyond ±210 ms. Misses are ignored.
- `RunSummary` gains `pub timing_hist: [u32; 21]`, filled from the run's notes in the save path before `ShowScore` is emitted.
- Schema v10:
  - `migrate_to_v10` adds `runs.mode TEXT`, `runs.hands TEXT` and `runs.speed_pct INTEGER`, all nullable.
  - `CURRENT_SCHEMA_VERSION = 10`.
  - `save_run` stores the mode as "learn", "practice" or "play", the hands as "both", "left" or "right", and the speed as an integer percentage.
- `pub fn recent_runs_all(&self, limit: usize) -> Result<Vec<RecentRun>>` on the library db. It is one SQL query:
  - it takes `runs` that are not lessons or drills, joined to `songs` on `file_path`, with hit and note counts aggregated from `run_notes`;
  - it orders by `started_at DESC, runs.id DESC`;
  - it drops rows with zero notes and rows whose song is missing.
- `pub struct RecentRun { pub title: String, pub path: PathBuf, pub started_at: i64, pub mode: Option<String>, pub hands: Option<String>, pub speed_pct: Option<u32>, pub accuracy: f32, pub stars: u8 }`.
- `pub enum RankView { Hidden, NotRanked(&'static str), Pending, Rejected, Placed { rank: u32, total: u32, following: Option<u32>, new_best: bool } }` and `pub fn rank_view(sharing: bool, ranked: Option<Result<(), NotRanked>>, outcome: Option<&ScoreOutcome>) -> RankView`.
  - It uses the same branches as `score_line`.
  - `score_line` is deleted once Task 4 stops using it.
- `pub fn run_meta(r: &RecentRun, now: i64) -> String`, which returns, for example:
  - "Play · 2 min ago"
  - "Practice · 80% · yesterday"
  - "Learn · right hand · yesterday"
  - "2 days ago" when the mode is None
  
  Speed appears only when it is not 100. Hands appears only when it is not both. Relative time reuses the existing `relative_time`.

- [ ] Write the failing tests:
  - `timing_histogram`: on-time, ±15 ms, ±500 ms and misses;
  - v10 migration on a v9 database: old rows read back with a None mode;
  - `save_run` round trip with mode, hands and speed;
  - `recent_runs_all`:
    - ordering;
    - lesson and drill rows excluded;
    - a deleted song skipped;
    - accuracy computed from `run_notes`;
  - `rank_view`: every branch, with the same fixtures as `score_line_texts`;
  - `run_meta`: all four examples.
- [ ] Implement, run `cargo test --workspace`, then commit `score: timing histogram, run metadata, recent runs, rank view`.

### Task 3 (Standard): Score scene part 1 (move, hero, actions, timing)

**Files:** create `scene/score/{mod.rs,view.rs}` and fill `scene/score/data.rs`. Move `PlyScoreScene` out of `scene/ply_scene.rs`, and update `app.rs` (`ShowScore`) and `scene/mod.rs`. In the kit, add `ui/kit/progress.rs` items.

**Interfaces:**
- `ScoreScene` (renamed from `PlyScoreScene`) has `layout() == SceneLayout::FullFlex`. Its constructor and setters keep their current behaviour (`new`, `set_previous_best`, `set_progress`).
- `pub struct ScoreView { accuracy: f32, grade: char, stars: u8, score: u64, best_streak: u32, hit: u32, total: u32, played_secs: f32, settings: String, badge: Badge, breakdown: [(&'static str, u32); 4], avg_offset_ms: f32, timing_hist: [u32; 21], timeline: Vec<Option<f32>> }`. It is built by `pub fn score_view(data: &ScoreData, vs_best: &VsBest) -> ScoreView`.
- `pub enum Badge { NewBest(i64), FirstRun, OneHand, None }`. Its copy:
  - **NewBest:** "New personal best · +{n} pts"
  - **FirstRun:** "First run — this is the best to beat"
  - **OneHand:** "One hand · not saved as a best", used when `ranked == Some(Err(NotRanked::OneHand))`
  - **None:** shows nothing

  OneHand wins over NewBest and FirstRun.
- Kit:
  - `pub fn progress_ring_with(cx, cy, d, value, tone, thickness: f32, center: &str, caption: Option<&str>)`. The existing `progress_ring` delegates to it with 10.
  - `pub fn bar_series(rect: Rect, values: &[f32], gap: f32, radius: f32, color: impl Fn(usize, f32) -> Color)`. Values are 0..1 heights, and bars are bottom-aligned.
- Hero layout at 1920 (content W):
  - a ring of d 260, thickness 20, centre text "{acc}%" in Display, caption "Accuracy";
  - then the badge, the "Grade X" H1 and the stars at size 40;
  - then the stat row (score, best streak, notes hit "{hit}/{total}", played "m:ss");
  - the actions column is 300 wide: Retry (primary, 72 high), Back to song, Library (ghost), and the key caption.
  - Below W 1600, the ring is d 200 and the actions column 260.
- Timing card:
  - the header "Timing", with "{n} ms early on average" on the right ("late" if positive; "Right on time" when |n| < 3);
  - the breakdown chips, with Miss in the danger tone;
  - the histogram: bins within 2 of the centre use the accent colour, bins within 5 use accent at 55 %, the rest use the muted surface; a centre marker line; captions "Early", "On time", "Late";
  - the "Across the song" label, then the 12-bucket timeline in success or danger tones (< 0.8 is danger, None is muted).
- Actions:
  - Retry emits `StartSession` with the same config, as "Play again" does today.
  - Back to song emits `ShowSongSelected` for this song, which records history.
  - Library opens the Library.
  - R, Enter and Esc as in the Global Constraints.
  - Tab order: Retry, Back to song, Library, then the cards' controls.

- [ ] Write the failing tests:
  - `score_view` on a full run, a zero-note run (0 %, F, no panic) and a one-hand run (Badge::OneHand);
  - the badge priority;
  - the average-offset copy at -12, +8 and 1;
  - `bar_series` draws `values.len()` rects (with a headless draw count);
  - Score draws in 3 themes headless.
- [ ] Commit `score: full-screen page, hero, actions, timing`.

### Task 4 (Standard): Score scene part 2 (hardest bars, XP, ranking, streak, states)

**Files:** `scene/score/*`, `scene/song_details/{mod.rs,data.rs}`, `app.rs`, `common.rs` (event), `nav.rs` if needed. Delete the coach panel's use on the score page (keep `coach_panel.rs` only if another caller remains; otherwise delete it).

**Interfaces:**
- **Hardest bars card:**
  - up to 3 `WeakSection`s from the existing `song_advice` call (loaded once on the first update, as today), each in a row: a left stripe (danger for the first, accent for the second, muted for the third), "Bars a–b" (or "Bar a"), and "{pct}% missed · {main tag text}";
  - the button "Practice these bars";
  - the header caption "from your last 8 runs";
  - below them, the first technique tip (`technique_text`) with its first suggested lesson as an info-tone link "Lesson: {lesson title} →", which emits the existing `StartLesson`;
  - empty: a success icon with "No tricky bars this time".
- `NeothesiaEvent::ShowSongWithLoop { song: Song, bars: (u32, u32) }`:
  - it opens Song details through the same path as `ShowSongSelected` (recorded in history);
  - then it calls `PlySongSelectedScene::set_loop_bars(bars)`, which sets `plan.loop_bars` (clamped to the song) and the mode to Practice;
  - a missing file shows the existing error toast and stays on Score.
- **XP card:**
  - the header "+{total} XP" with "Level {n}" on the right;
  - up to 4 `xp_lines` (an achievement line takes the accent tone);
  - the level bar;
  - the caption "{into} of {cost} XP to level {n+1}";
  - empty: "No XP — runs under 30 s don't count".
- **Ranking and streak card:**
  - **ranking row**, from `RankView`. The trophy icon goes with Placed and NotRanked; the clock icon in the info tone goes with Pending.
    - Placed:
      - title: "#{rank} of {total}", with " · new best" appended when `new_best`;
      - second line: "#{f} among people you follow", when `following` is set.
    - NotRanked: "Not ranked · {label}", with the second line from a per-reason hint table:
      - LearnMode, WaitMode, SlowedDown → "Play in Play mode at full speed to rank."
      - OneHand → "Rankings count both hands only."
      - others → none
    - Pending: "Ranking pending" / "Sent when the server is reachable."
    - Rejected: "The server did not accept this score".
    - Hidden: no row.
  - **streak row**, from `ctx.progress.snapshot()` (read once in `set_progress`): "{n}-day streak" / "Today counts · {f} freeze saved" (or "freezes saved"). It is hidden when the streak is 0.
- The ranking row re-derives `RankView` in `update` (not `render`) when `ctx.community.score_outcome` changes.
- Snapshots: ignored test `write_score_pngs` writes `design/studio-stage/2/score-{dark,light,high_contrast}.png` at 1920 and `score-first-run-dark.png` (first run, Practice, not ranked, no advice). The output directory env var is `SCORE_PNG_DIR`.

- [ ] Write the failing tests:
  - the hardest-bars rows' copy for 1 bar and for a range;
  - the empty advice state;
  - `set_loop_bars` clamps and sets Practice;
  - `ShowSongWithLoop` routes to Song details with the loop (app-level test like batch 1's);
  - the ranking-row copy for every `RankView`;
  - the streak copy for 0, 1 and 2 freezes;
  - the XP empty state.
- [ ] Render the PNGs for real, compare them with `Score.dc.html` and `ScoreStates.dc.html`, and commit them.
- [ ] Commit `score: hardest bars, XP, ranking, streak, states`.

### Task 5 (Standard): Profile part 1 (shell page, header, streak, challenges, totals)

**Files:** create `scene/profile/{mod.rs,view.rs}` and fill `scene/profile/data.rs`. Delete `scene/profile_scene.rs`, and remove any `ui/components` / `courses::ui` helpers left with no other user. Update `app.rs` and `scene/mod.rs`.

**Interfaces:**
- `ProfileScene` has `layout() == SceneLayout::Shell(SidebarItem::Profile)` and `route() == Route::Profile`. The snapshot and recent runs are read once in `new` and refreshed on `NeothesiaEvent` focus return, as today.
- **Header:**
  - an avatar of d 104 (84 below W 1600), with the initials from the community nickname, else "ME";
  - the name is the nickname, else "You";
  - a "Level {n}" accent chip;
  - the XP bar with "{into} / {cost} XP · {total} in total";
  - on the right, the pill "{n}-day streak" (hidden at 0) and the pill "Following {n} →" (community only; it opens Community).
- `pub fn calendar_cells(days: &[CalendarDay], today_weekday: u8) -> Vec<(u8 /*col*/, u8 /*row Mon=0*/, CellTone)>`:
  - it gives 12 columns, Monday-first rows, with future cells in the last column omitted;
  - `CellTone::{Counted, Some, None, Today}`.
  - Cells are 22 px with a 5 px gap, and the row labels are M, W, F, S.
  - Under the calendar: "{current} current · {longest} longest · {freezes}/2 freezes".
- **Challenges card:**
  - each challenge sits in a raised block: an overline ("Today" or "This week"), the challenge title, a progress bar, and "{p} / {t}" left with "+{xp} XP" right;
  - "Swap" is a link on Today, when `swap_available`, wired to the existing swap action;
  - a done challenge shows a success check and "Done".
- **Totals:** 4 tiles, for minutes played, notes hit (compact "48.2k" above 9,999), lessons finished and songs played.
  - At W ≥ 1600 the tiles sit in a card, 2 × 2.
  - Below W 1600 they form a 4-tile row under the header.
- **Layout:**
  - At 1920, the row-1 grid is Streak (auto width), Challenges and Totals.
  - Below 1600, the totals row comes first, then a 2-column grid of Streak and Challenges.
  - The whole page scrolls when content overflows.

- [ ] Write the failing tests:
  - `calendar_cells` with 84 days and today = Wednesday;
  - `calendar_cells` with an empty slice;
  - the compact number format;
  - the header name fallback;
  - the streak-pill visibility;
  - headless draws at 1920 and 1440 in 3 themes.
- [ ] Commit `profile: shell page, header, streak calendar, challenges, totals`.

### Task 6 (Standard): Profile part 2 (achievements, recent runs, snapshots)

**Files:** `scene/profile/*`.

**Interfaces:**
- `pub fn ordered_achievements(list: &[AchievementView], filter: AchFilter) -> Vec<&AchievementView>` in the ruling 7 order, with `AchFilter::{All, Unlocked, Locked}`. Hidden locked achievements count as Locked.
- **Achievements card:**
  - the header "Achievements" with "{u} of {n}" muted, plus a `segmented` All / Unlocked / Locked;
  - tiles have a 52 px glyph square (unlocked: accent-soft background, accent glyph; locked: sunken background, muted glyph), the name, and the description (locked with a count also shows a 6 px progress bar and "· {d} / {g}");
  - hidden achievements show "???" and "Hidden · keep playing";
  - the glyph is the achievement's `need` when it is a number of 3 or fewer digits, else the first letter of its group (★ for Skill);
  - "Show all {n} →" toggles the expanded state ("Show fewer" when expanded).
- **Recent runs card:**
  - six rows at 1920 and four in the rail layout: title (ellipsised), `run_meta`, stars of size 15, and the accuracy %;
  - the header link "Library →";
  - a row opens Song details for that song;
  - empty: "Play a song to see it here."
- **Bottom row:** a grid of 1.6 fr and 1 fr at 1920, and 1.5 fr and 1 fr below 1600.
- Snapshots: ignored test `write_profile_pngs` writes `design/studio-stage/2/profile-{dark,light,high_contrast}.png` at 1920, `profile-rail-light.png` at 1440 and `profile-new-user-dark.png` (all empty states). The output directory env var is `PROFILE_PNG_DIR`. Fixture nickname "MeloMouse"; only public-domain song titles.

- [ ] Write the failing tests:
  - `ordered_achievements` under each filter (unlocked first, locked by fraction, hidden last);
  - the glyph rule;
  - Show all toggling;
  - the recent-runs empty state;
  - a row click emits `ShowSongSelected`.
- [ ] Render the PNGs for real, compare them with `Profile.dc.html` and `ProfileRail.dc.html`, and commit them.
- [ ] Commit `profile: achievements, recent runs, snapshots`.

### Task 7 (Light): docs, screenshots, cleanup

- [ ] In `design/STUDIO_STAGE.md`, add a short "Score and Profile" section covering:
  - `ScoreView` and `Badge`;
  - `RankView`;
  - the timing histogram bins;
  - the "Practice these bars" hand-off (`ShowSongWithLoop`);
  - `ProfileView`, `calendar_cells` and the achievement order;
  - schema v10;
  - recent runs.
- [ ] Update `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`:
  - add batch 2's deferred items from the ledger;
  - add the open question "Watch mode (autoplay) and favourites, still not built".
- [ ] Run the whole test suite, clippy (≤ 183 for the bin) and every ignored snapshot test, then commit the PNGs.
- [ ] Commit `docs: score and profile guide, batch 2 screenshots`.

## Out of scope for batch 2

- The lesson and drill result card (batch 3), and the Community following list and feed (batch 4).
- A real replay feature, and sharing or exporting a result.
- Per-bar early/late analysis beyond the whole-run histogram.
