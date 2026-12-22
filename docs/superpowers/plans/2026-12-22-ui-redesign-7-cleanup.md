# Batch 7: cleanup (implementation plan)

> **For agentic workers:** steps use checkbox (`- [ ]`) syntax for tracking. One implementer does the whole plan in order: tests first, one commit per task. Then one whole-branch review.

## Acceptance criteria

The proposal was: "a small cleanup batch: fix the macOS build, the text cut off at 130% size, and the leftover minor review findings. Want me to start it?" The user answered: **"Yes"**. (The macOS build is done in another branch.)

- **A1. "the text cut off at 130% size"**: at 130 % text size, no label, number, hint or sentence written by the app is cut with "…", overlaps its neighbour, or leaves its box, on any redesigned screen, at 1920 and 1440 px. Only text the user or another player supplied (song titles, names, folders, device names, file names) may still end in "…", and only when it cannot fit the free space.
- **A2.** At 100 % every screen draws exactly as before, except where a task below names a change.
- **A3. "the leftover minor review findings"**: every defect listed in tasks 1, 7, 8 and 9 is fixed and has a test.
- **A4.** No test can read or write the user's real settings, database, courses, recordings, sound banks or community key.
- **A5.** No new copy and no new visual design. The carry-forward note ends with one clean list of what is still open.

**Goal:** make every screen readable at 130 % text and close the leftover defects of the redesign.

**Architecture:** layouts already read `TextStyle::spec()`, which scales. The cuts come from fixed pixel heights, pitches and column widths next to scaled text. Each fix derives the fixed value from the measured text and keeps the current value as the minimum, so 100 % does not move.

**Tech stack:** Rust 2024, wgpu, the kit in `neothesia/src/ui/kit/`, rusqlite 0.30.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md`; boards in `design/studio-stage/<batch>/`.

## Global constraints

- The rules of `AGENTS.md` bind every task: tokens only, `TextStyle` only, nothing under Caption, hit areas at least 44 px, kit calls only in `render()`, no database or file access in `render`.
- **Remedies for a cut, in this order.** Use the first that works:
  1. a fixed height, pitch or row becomes `max(current value, measured height)`, and what is below moves down;
  2. a fixed column or chip width becomes `max(current value, measured width)`, taken from free space beside it;
  3. the text wraps to a second line and its box grows;
  4. a line made of parts joined by " · " drops whole parts from the end; never cut inside a part.
  Do not shrink a font, shorten or reword copy, or remove a control.
- When a page grows past the window, it scrolls if it already scrolls. If it does not scroll, take the room from the gaps or from the largest flexible card.
- Hit-test rects must use the same measured geometry as the painting.
- Tests: public-domain titles and invented nicknames; `Config::for_tests()`; no network; no real user files.
- `cargo clippy -p neothesia --bin neothesia` stays at or below **83** warnings (measured at the start).
- Do not touch `.github/`. Do not push.

## Review focus

1. A long user-supplied name (a 60-character device or song title) at 130 %: it ends in "…" inside its box, and the box does not grow without limit. Tests in tasks 2 and 4.
2. 115 % text: every layout test runs at 100, 115 and 130.
3. A click at 130 % on a control that moved down: it hits that control. Test in task 6 (editor toolbar) and task 4 (first-run row).
4. A search for `%`, `_` or an apostrophe still matches literally after the search change. Test in task 7.
5. A lesson, or a very short run, never clears the "Continue" record of another song. Test in task 9.

---

### Task 1: tests cannot reach the user's files

**Files:** `neothesia-core/Cargo.toml`, `neothesia-core/src/utils/resources.rs`, `neothesia-core/src/design/studio.rs`, `neothesia/Cargo.toml`, `neothesia/src/utils/` (or where the crate keeps helpers), and every resolver: `song_library/mod.rs`, `song_library/database.rs`, `course/loader.rs`, `community/download.rs`, `community/keystore.rs`, `sound/bank.rs`, plus any other `dirs::` call or `HOME` lookup that leads to a user file (`grep -rn "dirs::\|\"HOME\"\|XDG_"`), and the `/tmp/neothesia_song_library_disabled.db` fallback in `context.rs`.

**Produces:**
- cargo feature `test-isolation` on `neothesia-core` (off by default), enabled by `neothesia` under `[dev-dependencies]` as `devices` does with `fake`.
- `neothesia_core::utils::resources::test_root() -> Option<&'static Path>`: `None` in a normal build; with the feature, or in the core crate's own tests, a per-process directory under `std::env::temp_dir()` (made once).
- `settings_ron()` returns `test_root()/settings.ron` when there is a test root; `legacy_bundled_settings_ron()` returns `None`.
- in `neothesia`: one `config_root() -> Option<PathBuf>`: the test root, else `dirs::config_dir().join("neothesia")`. Every resolver above goes through it.

Real paths in a normal build must be exactly what they are today on macOS, Linux and Windows. Log one warning when the isolated root is used, so an isolated build can never pass unnoticed.

- [ ] Failing test in `neothesia`, `no_user_path_resolves_to_the_real_config_folder`: each resolver's path, and `settings_ron()`, starts with `test_root().unwrap()` and does not start with `dirs::config_dir().unwrap()`.
- [ ] Failing test, `a_saved_config_stays_in_the_test_root`: `Config::new()`, change one value, save; the file appears under `test_root()`.
- [ ] Failing test in core, `text_scale_is_restored_after_a_panic`: `catch_unwind` around `with_text_scale(130, || panic!())`, then the Caption size is back to 16.0. Fix with a drop guard; do the same for `with_reduce_motion` and other `with_*` overrides built the same way.
- [ ] Implement. `cargo tree -p neothesia -e normal,features | grep test-isolation` prints nothing.
- [ ] Commit: `fix: tests can no longer reach the user's settings or data`.

### Task 2: shared pieces at 130 % (sidebar, avatars, empty state)

**Files:** `ui/shell/sidebar.rs`, `ui/shell/mod.rs`, `ui/kit/display.rs`, `ui/kit/mod.rs` (test helpers).

**Produces:** in `ui::kit::testing`, `texts_cut(texts: &[Drawn], allowed: &[&str]) -> Vec<String>`: every drawn text that contains "…", except when its part before "…" is the start of an `allowed` string. Tasks 3 to 6 use it in their page tests. `allowed` may only list user-supplied text that truly cannot fit, never app copy.

- [ ] **Device card.** `fit_device_name` measures `Small`, the style it draws. When the name or the detail does not fit on one line it wraps, at most 2 lines each, the second ellipsized; `device_rect` height becomes `max(CARD_H, measured text + 2 * CARD_PAD)` and the card grows upward (its bottom edge stays). The detail wraps at its " · " when there is one. Tests: at 130 %, `Digital Piano` and `USB MIDI · ready` show in full; a 60-character name takes 2 lines and ends in "…"; the card never reaches the last top item at a window height of 900; at 100 % the rect is unchanged.
- [ ] **Wordmark.** "Sonicthesia" ends at least `PAD_X` before the sidebar's right edge at 130 %: take the difference from `LOGO_GAP` and the leading `S16`; if that is not enough, draw it in the largest of H2, H3 that fits. Test at 100, 115, 130.
- [ ] **Avatar initials.** They never show "…": step the style down to Caption, and when Caption does not fit either, draw the first initial only. Test: every diameter used in the app, for `WM`, at each scale.
- [ ] **Empty state.** Body pitch is `max(28, line_height)`, title height `max(32, line_height)`, in `empty_layout`, `empty_state_height` and the painting. Test: no overlap at 130 % with a 3-line body.
- [ ] Commit: `fix(ui): sidebar card, avatars and empty states fit at 130 % text`.

### Task 3: Home, Learn, course page at 130 %

**Files:** `scene/home/view.rs`, `scene/learn/view.rs`, `scene/course/view.rs`.

For tasks 3 to 6: extend the page's existing "text stays inside its boxes at every text size" test (or add one, modelled on Home's) with `texts_cut`, over every page state the snapshots use, at 100/115/130 and 1920/1440. See it fail, then fix. The list below is what was seen; the test decides what is complete.

- [ ] Home: the date line clears the greeting; the hero meta line has its normal gap under the title; recent-row sub lines sit inside the row; "Three short pieces to get your hands…" wraps. At 1440: "Today's pr…", "Recently…", the "Tod…" bar label and the "Today" label that leaves the card.
- [ ] Learn, Today: "Next up · Unit 3 · Rhyth…", "3 short steps, about 10 min…", "Rests and…". Courses: "Next: Rests and s…".
- [ ] Course page, finished: the stat tile "lessons with 3 st…". (The panel that runs to the window's right edge is the approved board; leave it.)
- [ ] Commit: `fix(ui): Home, Learn and the course page fit at 130 % text`.

### Task 4: Library, Song details, first run, Settings, mic at 130 %

**Files:** `scene/library/view.rs`, `scene/song_details/view.rs`, `scene/first_run/view.rs`, `scene/settings/view.rs`, `scene/mic_calibration/view.rs`.

- [ ] Library list: the Length and Last played columns are as wide as the widest of their header and values; Title gives up the room.
- [ ] Library empty: `cover.jpg` and `folder.jpg` are drawn at Caption size in `p.text`, as on the board (`LibraryStates.dc.html`: bold at the size of the sentence). **This one changes at 100 % too.**
- [ ] Song details: "Learn · both hands · 75% · b…"; at 1440 "Play · right hand · who…", "Full speed, scored and…", "…scores are fair. Use…", "Sign in to Community to see ran…", "Accomp…".
- [ ] First run: Songs folder rows are as tall as their two lines need; the Done headline clears its sub line. Test: a click on the moved row's button at 130 % works.
- [ ] Settings: "This file is gone; the bundled bank play…" wraps; at 1440 on Devices the name `LUMI Keys` moves its pill to the next line instead of being cut.
- [ ] Mic calibration: the two "warm-up" labels do not touch. When two would be closer than `S8`, draw one label centred under both circles.
- [ ] Commit: `fix(ui): Library, Song details, setup and Settings fit at 130 % text`.

### Task 5: Profile and Score at 130 %

**Files:** `scene/profile/view.rs`, `scene/score/view.rs`.

- [ ] Profile: streak footer "12 current · 21 longest · 1/2 fr…" wraps; achievement titles and descriptions get up to 2 lines and their tiles grow by row; "No challenges yet. Play a song to g…" wraps, copy unchanged. At 1440: "340 / 400 XP · 2,940 in to…", "minutes pl…", the recent-run values "14…" and "yest…".
- [ ] Score: the hint "R retry · Enter library · Esc b…" wraps at a " · "; "38% missed · lea…"; the XP and rank rows use a measured pitch; "ACCURACY" clears the ring. At 1440: "12 ms early on aver…", "from your…", "Achievement · In the Z…", "Lesson: Leaps across…", "#3 among people you foll…", "Today counts · 1 freeze s…" (copy unchanged).
- [ ] Commit: `fix(ui): Profile and Score fit at 130 % text`.

### Task 6: Create and Community at 130 %

**Files:** `scene/create/view.rs`, `scene/create/transcribe_view.rs`, the editor's view, `scene/community/view.rs`, and the kit stepper if the tempo value is cut there.

- [ ] Create: "120 BPM ·…" in recordings; the take pill "Recording · micro…"; the "Play it in, fix it later" heading clears the Input row; at 1440 "Transcribe au…" and its description.
- [ ] Editor toolbar: the tempo stepper is as wide as its widest value, so "100 BPM" shows in full; when the controls do not fit one row, whole groups move to a second row and the card grows, so the metre control stays inside the card. Test: at 1440 and 130 % every control rect is inside the card, and a click on "6/8" selects it.
- [ ] Community: profile best-song rank chips are as wide as "#99"; the tag `arpeggio` in full; at 1440 the placeholder "Search shared cours…" (widen the field from free space).
- [ ] Commit: `fix(ui): Create and Community fit at 130 % text`.

### Task 7: wrong or missing data

**Files:** `scene/courses/lesson_data.rs`, `scene/learn/view.rs`, `coach/recorder.rs`, `song_library/database.rs`, `neothesia/Cargo.toml` (rusqlite feature `functions`), `community/mod.rs`, `scene/community/mod.rs`.

- [ ] "+0 XP" is left out of the lesson session pill: `session: Some((3, 0))` gives `Session 3 of 3 done`. `done_line` in Learn drops its XP part the same way when it is 0.
- [ ] `recent_runs_all`: stars come from `StarRating::calculate(accuracy, longest)`, where `longest` is the longest run of consecutive `hit = 1` in `run_notes` by `idx`, so Profile matches the Score screen. Pick the newest ids in a sub-select with the LIMIT before joining the notes; runs without notes or without a library song must still not use up the limit. Tests: 90 % accuracy with 100 hits in a row gives 5 stars, with 99 in a row gives 4; the limit test.
- [ ] Library search ignores case for every letter. Register a deterministic scalar SQL function `lower_u` on every connection the repository opens, and match name, composer and genre with `instr(lower_u(col), ?) > 0` and the lower-cased query. Tests: `élégie` finds `Élégie`, `DVOŘÁK` finds `Dvořák`; `50%`, `a_b` and `l'` match literally.
- [ ] A failed Following or Feed load has its own `Op::Following` and `Op::Feed`; it shows the usual toast text (`user_message(error)`) and leaves the Players page's own error alone. Test: a Feed failure leaves `players.error == None`.
- [ ] Commit: `fix: correct XP pill, recent-run stars, accented search and Community errors`.

### Task 8: kit and app defects

**Files:** `ui/kit/images.rs`, `ui/kit/overlay.rs`, `ui/kit/mod.rs`, `ui/kit/stage.rs`, `app.rs`.

- [ ] `ImageCache`: when the decoder thread does not start, a request ends as `CoverState::Missing`, so the drawn placeholder shows. Test with the failed state built directly.
- [ ] Tooltips paint under toasts: `kit::draw_deferred_tooltips()` is called in `app.rs` after the scene and before the toasts. `end_frame` keeps its call for what is still queued. Test the order with `record::capture`.
- [ ] A locked toggle chip (`stage.rs`) is not in the Tab order. Test: Tab skips it.
- [ ] `app.rs`: UI preferences are applied again after `update` swaps the scene, so the first frame has the right theme and text size. If the app cannot be tested without a real context, move the order into a small pure function and test that; otherwise state in the commit that it has no test.
- [ ] Commit: `fix(ui): covers, tooltip order, locked chips and first-frame preferences`.

### Task 9: input and session defects

**Files:** `computer_keyboard.rs`, `scene/mic_calibration/mod.rs`, `scene/free_play/mod.rs`, `app.rs`, `scene/play_hud/logic.rs`, `scene/playing/score.rs`, `scene/settings/community.rs`, `scene/leaderboard_panel.rs`, `scene/song_details/view.rs`.

- [ ] Computer keyboard: a key released and pressed again inside one frame gives `[NoteOff, NoteOn]`. A press and release inside one frame still gives both.
- [ ] Mic calibration: when the microphone becomes unavailable during the clicks, the run stops, the sounding click gets its note-off, and no further click plays.
- [ ] Free Play: the gain is saved when the window closes, the same way as when the scene is left.
- [ ] Resume: leaving a song in its last 5 s clears its record (`resume_action(false, 98.0, 100.0, false) == Clear`); leaving in the first 5 s still keeps it, also for a song shorter than 10 s; lessons always keep it. `save_resume_on_leave` acts on `Clear`.
- [ ] Settings, Community: Restore is disabled while the recovery code field is empty.
- [ ] Leaderboard panel: signed out, a poll asks for nothing on Following, and does not switch to the All board. Keep Everyone loading for signed-out players, as the current tests require. If the code already behaves so, mark the item stale in the note and change nothing.
- [ ] Song details: a loop drag ends when the window loses focus.
- [ ] Commit: `fix: key repeats, microphone loss, resume record and other session defects`.

### Task 10: snapshots and docs

**Files:** `scene/text_scale.rs`, `design/studio-stage/7/`, `design/studio-stage/5/*-130-*.png`, other committed PNGs that change, `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`, `AGENTS.md`, `design/STUDIO_STAGE.md`.

- [ ] Compare all screens at 100 % before and after. Only `library-empty-*` may differ, plus anything a task names. Fix every other difference.
- [ ] Look at every 130 % shot. Then write before/after pairs to `design/studio-stage/7/` as `<screen>-130-before.png` and `<screen>-130-after.png` (about 12 pairs: the screens with the most visible fixes, at least one per scene, some at 1440).
- [ ] Regenerate the committed 130 % shots in `design/studio-stage/5/` and `library-empty-dark.png` in `1/`.
- [ ] Carry-forward note: a "Batch 7" section with what was fixed; mark stale items as such where they stand; then one section, "Still open", that is the only list a reader needs: decisions for the user, defects left, code-only cleanup.
- [ ] `AGENTS.md`: batch 6 merged (`fe530bf`), a row for batch 7 (built on branch, awaiting review and merge), next steps, the clippy number, the test-isolation rule. `STUDIO_STAGE.md`: add `pill` / `pill_width` to the kit index, and the new avatar and empty-state behaviour.
- [ ] Commit: `docs: batch 7 snapshots, notes and status`.
