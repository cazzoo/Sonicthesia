# Batch 0b kit: carry-forward notes for later batches

Batch 0b (the component kit, `neothesia/src/ui/kit/`) shipped with these open items. Later plans must pick them up.

The lists in the batch sections below are history. Every item that is still open is repeated in "Still open (after batch 7)" at the end of this note; read that list first.

## Must do in batch 1 (Library)

- [x] **Duplicate cover decode.** `ImageCache::request` (`ui/kit/images.rs`) re-queues a path that is still `Loading` on every frame. The worker does not track which paths it is already decoding. As a result, a path can be decoded and uploaded twice. Fix: keep an in-flight set and only touch items that are still queued. Do this as the first step, before the Library uses covers. Resolved in batch 1: a path already `Loading` is not queued again.
- [x] `find_cover` uses a synchronous `read_dir`. Call it once at scan time, never per frame. Resolved in batch 1: it runs in the scanner and fills `cover_path`.
- [x] If the decoder thread fails to spawn, entries stay `Loading` forever. Map that failure to `Missing`. Fixed in batch 7.
- [ ] Drop the module-level `allow(dead_code)` on `ui::kit` as screens adopt the kit. Still open: see "Still open (after batch 7)".

## Later batches

History. The open parts of these items are in "Still open (after batch 7)".

- Deferred tooltips paint above toasts (fixed in batch 7). `kit::reset` couples to gallery textures (still open).
- The texture budget (LRU 128) is a plan decision; revisit it with real libraries.
- The toast/overlay pointer swallow hides the pointer from legacy scenes for that frame, so a drag that ends over a toast is swallowed. This goes away as scenes move to the kit.
- The reduce-motion gallery test only proves there is no panic. Add hover and press snap assertions when screens adopt the kit.
- Token hygiene: a few off-token radii and pixel literals remain in `display.rs`, `text_input.rs` and `toggle.rs`, and icon size 22 is a literal.
- "Sonic Obsidian" comments: only `ply_fonts.rs` is left (`ply_scene.rs` and `header.rs` are clean).
- Test debt: multi-byte and backspace edge cases in text fields, star and avatar edge cases, and `Ready` cover paint.

## Status after batch 0c

Checked against the code on the 0c branch, and again at the end of batch 7. The open ones are repeated in "Still open (after batch 7)".

- [x] Deferred tooltips paint above toasts. Fixed in batch 7: `app.rs` calls `kit::draw_deferred_tooltips()` after `clear_clip()` and before `toast.render()`, so tooltips go under the toasts, and `toast.render()` runs before `kit::end_frame()`. `kit::reset` still calls `gallery::forget_images()` (the kit couples to gallery textures); see "Still open".
- [ ] Toast/overlay pointer swallow. Still open (see "Still open (after batch 7)"): `kit::suppress_legacy_pointer_if_blocked` still runs for legacy scenes.
- [ ] Drop the module-level `allow(dead_code)` on `ui::kit` (`neothesia/src/ui/mod.rs`). Still open.
- [ ] "Sonic Obsidian" comments. Only `ply_fonts.rs` is left. Still open.
- Batch 1 items: duplicate cover decode and `find_cover` are resolved in batch 1 (see below). The decoder spawn failure is fixed in batch 7. Reduce-motion assertions, token hygiene and test debt are open.

## Batch 0c deferred

Minor items recorded during batch 0c, by task. History: the items still open are in "Still open (after batch 7)". Checked in the batch 7 final pass: `fit_device_name` no longer exists, the `header.rs` "Back hidden on Library" rule is gone, the `save_run` doc comment is right (a stray first line remains above `save_resume_on_leave`, see "Still open"), and a short or near-end leave no longer keeps a stale resume record (`resume_action`).

- T2 (flexible width): toast test over-indented; `overlay.rs` trailing space and double blank line; app test `update_and_render_use_the_same_virtual_mapping` is tautological.
- T3 (navigation, Home route, Escape): `header.rs` "Back hidden on Library" rule is stale; stray `use crate::nav::RouteKey` after the tests in `app.rs`; `HomeScene::new` has no `Default`.
- T4 (shell sidebar and page header): `fit_device_name` measures `BodyStrong` but draws `Small`; the device card on Settings triggers `on_reselect` when Settings is already open (ruled by design, not a defect); new icons and the mic detail are untested; `SidebarItem::route` is dead code.
- T5 (page transitions): `TRANSITION_MS` is declared after its use; reduce motion still returns `Some` for 220 ms (zero veil); no tests at Back `t >= 220` or at the midpoint.
- T6 (progress data for Home): the `save_run` doc comment sits on `save_resume_on_leave` (`ply_scene.rs`); a short or near-end leave keeps a stale record; rustfmt nits in `store.rs` and `database.rs`; the leave-save path is not tested end to end; `play_hud/logic.rs:82` is over the rustfmt width.
- T7 (Home scene): per-frame allocations in `render` (hero art Vec and hash, `format!`, `wrap_lines`), to be cached at build; the high-contrast hero fade paints over the hero border; `/` focuses Search only when nothing is focused; no tests for `event_for` or Search Enter opening the Library; `apply_saved_session` mutates `ctx.session` (accepted); the `wait_mode` line restored from a session is untested; redundant `let mut song = song;`.
- T8 (first-run, part 1): `view.rs` hard-codes line heights and offsets, and "Step 2 of 5" is a literal; the skip-all test is near-vacuous and `select_device` and `toggle_mic` are untested; "Skip this step" is hidden on Welcome and Done, to verify against the mockup.
- T9 (first-run, part 2): the Songs step shows at most 3 folders and "and N more" with no way to see the rest; the unsaved output default selects the first entry; "Run setup again" is tested only at the flag level; unlit white keys in the light theme (`#F6F4F0`) have low contrast on the white panel (batch 2 play view).

## Rulings to review

- The CLI-song first launch skips setup, and never re-shows it. The CLI path is unchanged, so a user who first launches through a file association never sees setup. Settings "Run setup again" recovers it.
- Global Escape applies only to `Shell` scenes. `FullFlex` scenes (first-run) handle Escape themselves. A wrong call costs a one-line change.
- The Escape claim exists only in Home search. Other kit text fields still let Escape fire global Back, until a kit-level fix. Stale: every kit text field claims Escape (see Resolved during batch 1).

## Resolved during batch 0c

- T8 `last_note_at` flashing the chip on NoteOn velocity 0 (now `is_note_press`) and the displaced `ui_theme` doc comment: fixed in 76857c0.
- T7 clip fix: the page is clipped to the shell's content rect (`with_content_clip`), so a sliding page never paints over the sidebar. Resolved.
- Home search silently filtering the legacy Library: the Library header now shows a `Filtered: "query"` chip with a clear control, its stats come from the whole library, and clicking Library in the header while on it clears the search. Batch 1 still owes a real search field.

## Deferred from the final review

- M1: Home is built twice at start-up (`Sonicthesia::new` and then `open(Route::Home)`), and once for nothing on the first-run path. Each build reads recent and shortest songs, the progress snapshot and all courses, and it starts a Shell to Shell transition at launch. Fix: start on a placeholder, or build Home lazily.
- M4: the sidebar builds `device_status(&midi_input.devices())` (a Vec and strings) every frame. Cheap, but could be cached per frame or refreshed on device events. Home's render allocations are listed under T7.

## Resolved during batch 1 (Library and Song details)

- [x] Duplicate cover decode (`ui/kit/images.rs`): a path already `Loading` is not queued again.
- [x] `find_cover` runs once at scan time and fills the `cover_path` column.
- [x] Library search field: the real search field replaces the 0c "Filtered" chip. Home's query pre-fills it.
- [x] The Escape claim in search fields: a focused kit text field claims Escape (`ui/kit/text_input.rs`), so Escape in the search field does not fire global Back.
- [x] Decoder spawn failure: entries now end as `Missing` (fixed in batch 7).

## Batch 1 deferred

Minor items recorded during batch 1, by task. History: the items still open are in "Still open (after batch 7)". Fixed in batch 7: accented search (`lower_u` in `song_library/database.rs`), the `PlayCountDesc` and `LastPlayedDesc` id tie-break, the `blanket allow(dead_code)` on `song_library` (none left), and the loop drag reset on focus loss.

- T2 (library data layer): SQLite `LIKE` case-folds ASCII only, so uppercase non-ASCII initials do not match a lowercase query; `PlayCountDesc` and `LastPlayedDesc` lack an id tie-break; not all 7 `LibrarySort` to DB mappings are tested; `song_library` depends on `ui::kit::images::find_cover` (layering); blanket `allow(dead_code)` and `allow(unused_imports)` on new items, to remove once consumed; `Source` is not in `to_db`, and a `SourceDirs::current()` of None needs a caller fallback.
- T3 (cover cache): the global 512 px cover cap, not the drawn size; a per-file mutex lock in the progress throttle; an unbounded `failed` set, with no test of the cancelled-path retry; no app-level test that search-field Escape suppresses global Back.
- T4 (library grid): the source count counts plain text, not the muted accent count; the folder-name subtitle is styled the same as the composer; the list toggle draws the grid until T5 (expected); the placeholder fallback branch is untested, with a 96 px margin heuristic; snapshot fixtures use numbered titles and wrong composers, to replace with mockup fixtures.
- T5 (library list and states): `view.rs` is about 1300 lines and should be split later; the list snapshot shows no hovered row; skeletons appear only in grid view during a scan; the test hard-codes 4.0 instead of `space::S4`, has a long doc line, and the refresh doc omits the non-empty-library condition.
- T6 (song details shell): unused `section_trend` import in `coach/advice.rs`; `nav.rs` doc comment drift; redundant `let mut scene` in `app.rs` `open()`; `icon_button` has no accessible name; `MORE_SIZE` literal 44; no Tab-position test for the overflow button; "Not played yet" copy; `set_loop` wrap is tested only through a helper; no Start/Resume event-flow test; the 512 cover cap is unjudged.
- T7 (practice a section): literal tint, dim and padding values; bar count is short when a song ends in rests; weak Escape test; `drag_from` is not reset on focus loss (fixed in batch 7); 18 px label at Small.
- T8 (tracks, hands, leaderboard): rustfmt width in `view.rs`, `data.rs` and `results.rs`; `bar_at_x` first-bar mapping (now snapped); signed-out poll still requests the All board (stale: `request()` already returns `None` for Following when signed out); the local best row is highlighted like your own row; others are in `.superpowers/sdd/2026-12-21-ui-redesign-1-library/task-8-review.md`.

## Product question (open: see "Still open (after batch 7)")

- Offer an option to colour waterfall notes by track (would let Track rows show matching swatches).


## Batch 2 (Score and Profile)

Open question, not decided (history; the live list is "Still open (after batch 7)"):

- Watch mode (autoplay) and favourites, still not built.
- Empty-challenges copy "No challenges yet. Play a song to get started." is not in the mockups; the user to confirm.

Carry-forward (history; still open, see "Still open (after batch 7)"):

- [ ] Hermetic Context test constructor (temp dir or in-memory DB), so app-level event glue can be tested. Until it exists, the `NeothesiaEvent::ShowSongWithLoop` arm in `app.rs` (about line 570, which opens Song details and calls `set_loop_bars`) has no test. It is two lines over tested parts (`destination()` and `PlanState::set_loop`).

Deferred minors, by task. Fixed since: recent-run stars (`coach/recorder.rs` uses the longest streak) and the `recent_runs_all` LIMIT (ids are picked first). The rest is in "Still open (after batch 7)".

- T1: the "*2 mockups*" spec line has its path outside backticks (the 0c lines use them).
- T2 (data layer): items sit after the test module in `song_library/models.rs`; some lines are long and unwrapped; the day wording is duplicated between `run_meta` and `relative_time`.
- T3 (score view): stars are dropped silently when they do not fit; magic numbers in `scene/score/view.rs`; the ring "inside" test bound uses the outer radius.
- T4 (hardest bars and XP): the XP total sums more than the 4 lines shown; raw literals; the stacked-row branch is untested; a magic 24.0 pitch for the tip lines; the first-run PNG reuses the full-run timing; the link test checks the Small height, not `link_h`.
- T5 (profile part 1): raw pixel literals in `scene/profile/view.rs` (18.0, 28.0, 12.0, 10.0, 8.0, 14.0, 760.0, the 5.0 cell radius and the 7.0 ring radius) should become tokens or consts.
- T5 (profile part 1): the empty-challenges copy "No challenges yet. Play a song to get started." is invented, not in the mockups; the user to decide.
- T5 (profile part 1): `tab_reaches_the_pill_and_swap` asserts `swap.is_some() || community`, which passes if either fires.
- T6 (recent runs and achievements): a stale test comment; rustfmt and import-order nits; "Show fewer" is only layout-tested.
- Final review: the kit index in `design/STUDIO_STAGE.md` lacked `progress_ring_with`, `pill`, `icon_pill`, `bar_series`, the public `tone_fill` and the Retry, Flame and Lightbulb icons. Stale: all are listed now.
- Final review: recent-runs stars drop the streak bonus. Fixed: `coach/recorder.rs` uses the longest streak.
- Final review: `recent_runs_all` aggregates every `run_notes` row before its LIMIT. Fixed: the ids are picked first.
- Final review: the streak row always says "Today counts", even when today has not counted yet; needs a copy decision.
- Final review: the empty XP card says "No XP" twice (title and body).
- Final review: in high contrast the muted histogram bins and stripes now use the track; check the Score PNG once more against the accent bins.
- Final review: `card_chrome` is copied in the Score, Profile and Song details views; move it into the kit as `display::card_frame`.
- Final review: Profile's `thousands_u64` duplicates `scoring::run_summary::group_thousands`.

Rulings (summaries):

- T2: `RecentRun` and `run_meta` live in `song_library/models.rs`, and `RankView` and `rank_view` live in `community/ranked.rs`, not in scene files. Later tasks import from there.
- T1: docs and design copy were checked by the controller, not a task reviewer.
- T2: `relative_time` moved to `song_library/models.rs`. Accuracy is the hit flag. Lesson runs store no metadata.
- T2 and T3: temporary `#[allow(dead_code)]` on `run_meta`, `RankView` and `rank_view` until T4 and T5 consume them. Those allows are now removed.
- T3: "Grade X" uses the `Display` text style, the hero headline, not `H1`.
- T3: `Icon::Retry` (circular arrow) is added to the kit, so Retry does not reuse Play.
- T3: the uncapped pill moves into the kit as a chip with a max-width parameter, not a scene-local helper.
- T3 and T4: the unused-import warning in `score/view.rs` is folded into T4, not a second fix round.
- T4: per-row "Practice these bars" buttons, as in the approved mockup.
- T4: the first-run state uses a real `NotRanked` reason (Learn mode), so the copy is truthful.
- T4: the lesson link is a kit Link button (44 px hit area).
- T4: `Icon::Flame` and `Icon::Lightbulb` are added to the kit, and the tone fill helper is public, not a local fill.
- T4: the missing-file guard on `ShowSongWithLoop` is dropped. The song is already parsed in memory, so Start surfaces a missing file as it does today.
- T4: tests must never touch real user state. The full-app test was replaced by a hermetic one.
- T4: the `ShowSongWithLoop` arm stays untested, parked as the carry-forward item above.
- T5: the snapshot is read in `new()` and after a swap. The scene is rebuilt on each navigation, so there is no focus refresh.
- T5: a partial first calendar column is accepted. Today anchors the last column.
- T5: the name uses `Display` at wide widths and `H1` in the rail. The 6 px bars are accepted.
- T5: the 44 px icon pills come from the kit (the kit pill gains an optional icon and a 44 px size), not custom paint.
- T6: Link buttons use the kit Link kind in the accent-text tone, and the Score lesson link uses InfoLink. Closed in the final-review fix wave.

## Batch 3 (Learn): deferred items and rulings

- Review Focus 4 (a Today run: session pill once, Back mid-run returns to Learn) is covered only by `lesson_data` unit tests. A scene-level test needs the hermetic app context constructor listed in the gaps above.
- Fixed or stale, checked in the batch 7 final pass: the "+0 XP" pill (`lesson_data.rs` omits "· +N XP" when it is 0) and `can_polish` (it hides the button only when nothing is left to polish, by design). The rest of this section is history; open items are in "Still open (after batch 7)".
- On the Learn rail snapshot, "Next up · Unit 3 · Rhythm basics" is a snapshot fixture line. Not checked in the final pass; the batch 7 Learn containment test shows no cut app text.
- The Today and course progress bars use the kit's 6 px track (the mockups show 10 px). The "Enter start" hint is dropped at rail width.
- Learn Today: the streak pill is hidden on the Courses tab and when there are no courses.
- Course page: at rail width each done unit is its own collapsed row (the mockup merges "Units 1–2"). The lesson panel is a fixed 600 px.
- Lesson cards: "Count the rests" in the mockup is replaced by the lesson title (ruling 6). The drill's song title is the file stem.

Rulings (summaries):

- T1: the copy step was skipped, because the mockups were already committed.
- T2: `today_state` returns `FirstLesson` for a brand-new player before the plan, so a new player does not see a one-item plan.
- T2: `course_view` takes a `shareable` flag; `course_card` derives the tag from `yours` ids and the `community.` id prefix.
- T3: new event `ShowCourse(id)` opens a course page. `kit::key_stripes` draws keys only; `art_fill` draws the tone fill.
- T4: `skip_lesson` moved into `course/progress.rs` and is shared with `LessonScene::skip`.
- T5: `Context.practice_size` records the Today run length for the session pill. `ButtonProps` gains `sub_label`. `Ladder` gains `fails()`.
- T5: after any offer, including Keep trying, the Instruction card for the new step is shown.
- The Today session pill can read "Session 3 of 3 done · +0 XP": the engine awards the 50 XP only the first time each day, but `finish_practice_if_last` returns the pill data for every earned run. Fix: omit "· +N XP" when the XP is 0 (`lesson_data.rs`, result card pill).

## Batch 4 (Create and Community): deferred items and rulings

Changed by batch 4 (earlier screenshots were regenerated, see `design/studio-stage/`):

- `kit::avatar` initials now scale with the diameter.
- Kit text fields have a 1 px border.
- Kit additions: `form_modal`, `star_picker`, `level_meter`, `nickname_avatar`, `kbd`, `spinner`, and `filter_select` (used by the Quantize control). Icons Download, Key, Undo and Redo are new (Retry and Flame came in batch 2).
- Removed: `TextField::with_text` (no callers left). `TextField::allowing` is `#[cfg(test)]`, and no `allow(dead_code)` remains in `scene/create`, `scene/community` or `ui/kit`.

Open, parked or deferred (history; the live list is "Still open (after batch 7)". Fixed in batch 7: the Community Following and Feed failure state. Avatars are 40 px now):

- Raw pixel literals in `scene/create/view.rs`, `editor.rs` and `piano_roll.rs` should become tokens.
- Delete and ⌘Z read the previous frame's `text_focused`, so one frame can act on a key typed into a field.
- Community rows draw avatars at 40 px; the mockup shows about 28 px. Check on review.
- Community: the selected tab is solid accent, and the search has no Enter hint or spinner (mockup differences).
- Community: the feed line is not bold.
- Community: `render()` sends worker requests straight from click handling (non-blocking channel sends), where Create defers them to `update`.
- Kit avatar: in the Light theme the initials have low contrast on the sand and lime tints.
- Community: Following and Feed failures used to share `Op::Players` with the profile load. Fixed in batch 7: each list has its own failed flag and shows its Unknown state.
- Transcribe: the nickname-cancel path is untested because no hermetic Context exists yet (see the Carry-forward gap in batch 2).
- Transcribe: with a draft waiting on the landing, the transcription poll stops following a running job. The job resumes when Transcribe opens (minor).
- Accepted judgment calls: a "Choose a nickname" button on the NeedAccount card; Cancel on "Checking…" with a job id; checkout and recording messages as toasts; a refused board reduced to a danger row; Quantize on `filter_select`.
- `level_meter` lights its top segments in Danger above 70 % (ruling: the mockup showed unlit segments only).
- `scene/create/piano_roll.rs` still imports `courses::ui::hit`. It is geometry, not a colour, and the kit has no replacement. Move it when `courses` retires.
- `gfx::set_clip` is `#[cfg(test)]` (ruling). A legacy caller would need the gate removed.
- Kit index: batch 2 items are still missing from `design/STUDIO_STAGE.md` (`progress_ring_with`, `icon_pill`, `bar_series`, `tone_fill`, and the Retry, Flame and Lightbulb icons). The gap stays open.

## Batch 5 (Settings and mic calibration): deferred items and rulings

Changed by batch 5 (earlier screenshots were regenerated, see `design/studio-stage/5/`):

- Settings and mic calibration are on the kit (`scene/settings/`, `scene/mic_calibration/`). The theme, reduce motion and text size apply every frame through `frame_prefs`, with no restart. `SONICTHESIA_DEV_THEMES` is gone; `SONICTHESIA_THEME` and `SONICTHESIA_REDUCE_MOTION` stay as start overrides.
- The computer keyboard plays notes (`computer_keyboard.rs`), with a Devices row and a first-run card.
- Kit additions: `setting_row` (with `setting_row_extra`, `setting_row_lead`), `settings_card`, `choice_tile`, `step_strip`, `notice`, `logo_mark` and the settings icons.
- Removed: the legacy settings pages, `settings/page.rs`, `ui::components::TextField`, `ui::components::settings_ui` and the legacy `Sidebar`, `GlassPanel`, `ColorPicker`, `ThemeCard`, `StatusChip` and `StorageIndicator`. `ui::components` keeps only `Header` and `NavItem` (the play view still draws it). Only `settings/interaction.rs` remains in `settings/`.

Rulings (summaries):

- P1: legacy settings pages that emitted removed variants were not compiled into the new scene; they were deleted as each section was ported.
- P2: `range_caption` takes `&RangeInclusive<u8>`.
- T5-1: the Settings header shows Back only when a song is paused into Settings, as in the other shell scenes.
- T6-1: the Modern piano tile shows the real `KeyboardTheme` colours (green), not the board's approximation, so a row reflects the setting.
- T7-1: `PlaybackGainChanged` stays config-only. The song gain is applied when the song resumes or starts, and no song plays in Settings.
- T7-2: the keyboard kind reads "MIDI", because `DeviceInfo` has no transport.
- T8-1: the Piano sound cards sit in two columns at 1100 px of card area or more (about an 1850 px window) instead of 1600, because the 280 px sliders do not fit two columns at 1600.
- T10-1: Get ready shows Find C4 and Microphone cards (Q9, "where C4 is"). The state boards are drawn as full pages, not 4x2 cards, because the boards were state samplers.

Open, parked or deferred (history; the live list is "Still open (after batch 7)". Fixed in batch 7: the Settings containment test now covers every section, and the Modern piano tile is not cut at 1440 and 130 %):

- Fixed in batch 7: no whole-screen containment test for Settings (`no_section_text_is_cut_at_either_width_and_any_text_size`). Library and Create have their own `texts_cut` tests; whether those cover every page state was not re-checked in the final pass.
- Home `pick_hero` now trims lines at 100 % for very long copy (this fixes an old overflow). Media-card star reserve. The choice tile drops its tag when space is tight.
- Tight spacing on Home at 130 % (the Recently played link gap and the date line).
- The first frame after a text field gains focus can still play a computer-keyboard note (one-frame lag of `text_focused`).
- Kit: the choice tile test name says "once"; the disabled-row behaviour is undocumented.
- (Stale: the Modern piano tile does not ellipsize at 1440 and 130 %.)
- Devices: the keyboard kind always reads "MIDI". Slider knob and segment colours differ slightly from the boards, and chip rows are 106 px high against 94 px.
- Piano sound: the two-column threshold is 1100 px of card area, and the one-column order differs from the board.
- Community: account messages are shown as toasts, the chip has no clock icon, and Restore is enabled on an empty field.
- Untested context paths in Settings, because no hermetic `Context` exists yet (see the Carry-forward gap in batch 2).
- Mic calibration: the Escape data test is thin. Back from "Open MIDI settings" is untested.
- Windows: `settings.ron` is still read from the working directory.
- Out of scope, still open: glow, note labels, guidelines and separate channels do nothing (Q7); a latency compensation setting, an audio device picker, sample rate and buffer settings, and a metronome volume; text scale in the play view and Free Play (batch 6); a Studio Stage piano theme and the Theme Creator; a bundled sound bank credit until the user supplies one (Q5), update checks, and opening folders in the file manager; showing the computer keyboard in the sidebar device card.
- Kit index: batch 2 items are still missing from `design/STUDIO_STAGE.md` (`progress_ring_with`, `icon_pill`, `bar_series`, `tone_fill`, and the Retry, Flame and Lightbulb icons). The gap stays open.

Final-review rulings (fixed in the fix wave):

- Settings → Audio shows Main volume and Song only. "Your playing" is hidden: `keyboard_gain` drives a keyboard connection that never receives notes (player notes go through the main connection). Re-add the row once player notes use the keyboard connection.
- Back and Resume from Settings keep the main volume; the song volume is applied only when a song actually resumes (`gain_on_leave` in `app.rs`).
- The computer keyboard follows QWERTY key positions (egui `physical_key`, falling back to the logical key), so QWERTZ and AZERTY keyboards get the same piano layout.
- Mic calibration counts only microphone onsets, so a computer-keyboard or MIDI C4 can no longer save a wrong delay.
- First-run joins the 130 % sweep with a containment test. At 1440 and 130 % its step strip shows only the current step's name.

Review findings (Minor; history, the live list is "Still open (after batch 7)"). Fixed in batch 7: the first-frame preferences re-apply, the calibration drop on a lost microphone, the key release-and-press in one frame, and the `with_text_scale` panic leak (drop guard):

- After a scene change, the new scene draws one frame at the previous text scale and theme (prefs are applied before `update` swaps the scene). Apply the prefs again after `update`.
- If the microphone becomes unavailable during calibration, the clicks keep firing until Cancel. Drop the run and send the click NoteOff.
- A key released and pressed again within one frame is skipped and then released (presses are handled before releases in `computer_keyboard.rs`).
- With the computer keyboard on, the kit gallery's T (theme) key is consumed (dev only).
- `with_text_scale` leaks its override if the closure panics (tests only; use a drop guard).
- The Song volume also scales the player's own notes during a song, and a song start overrides the main volume (shared connection; pre-existing).
- Leaving a song through the sidebar does not restore the main volume (pre-existing).
- `cargo fmt --check` fails across the workspace (pre-existing drift, not enforced).

## Batch 6 (play view and Free Play): deferred items and rulings

Changed by batch 6:

- The play view and Free Play are on the kit with `SceneLayout::Stage` (flexible width, dark stage in Light, text scale on the HUD). See `design/STUDIO_STAGE.md`, "Play view and Free Play".
- Kit additions: the `paint_*` painters, `toggle_chip`, `paint_floating_panel`, `paint_popover_panel`, `paint_lock_badge`, `tooltip_below`, `shadow::FLOATING` and `gfx::with_opacity`. The gallery has a Stage page.
- Removed: `widgets.rs`, `ui/components/` (so `Header` and `NavItem` are gone; the shell maps `SidebarItem` to events directly) and the unused `ply_fonts` headline and label helpers, with the `HEADLINE` static and the `Font::Headline` variant.
- Rulings: P1 the pause card is painted, not a `form_modal`; P2 the HUD keeps its own input model; R4 the HUD title is the title part of `split_title_composer`.

Open, parked or deferred (history; the live list is "Still open (after batch 7)"):

- Product question: a wrong key does not break the streak.
- Hit labels lost `label_pose`'s scale pop, because token text has fixed sizes. A scaled-text kit path would bring it back.
- The Resume button content is centred, not left-aligned as on the board.
- The Free Play gain is saved when the popover closes, the scene is left or the window closes (window close fixed in batch 7).
- A Free Play press must start on the keys.
- The microphone disconnect toast shows the device id.
- The kit `button` against `paint_button` equality test compares the text only.
- The locked toggle chip has no focus ring. By design: a locked chip is not focusable (batch 7).
- There are no tabular numerals in egui.
- The tooltip opacity follows the fade.
- The `SpaceGrotesk` "headline" font family is still registered in `gfx/text.rs` and its glyph test, though nothing draws with it.
- Out of scope, still open: an input chip, auto-pause on unplug and microphone or LUMI badges in the HUD (Q5); a Studio Stage piano theme (Q6); notes or effects on Free Play's empty stage (Q7) and recording from Free Play; a lesson goal chip (Q8); the play view's 0–200 % song volume (Q4).

Final-review findings:

- No Critical or Important findings; no fix wave.
- Minor: the LUMI octave banner is a kit chip, so it grows with text size (the keyboard itself does not).
- Minor: the Free Play snapshot shows a fixture preset name ("Grand Piano"); at run time the name comes from the bundled bank, or "Piano" until it loads.
- Minor: the Light play and Free Play snapshots are identical to Dark, because the stage draws Light as Dark (ruling Q1, option A).
- Minor: the committed kit gallery display and settings PNGs differ slightly from a fresh render; this predates batch 6 and they were not regenerated.
- Minor: no 130 % snapshot exists at 1440, where the pill drops below the score card; it is covered by `hud_layout` tests only.

## Batch 7 (cleanup and 130 % text)

Plan: `docs/superpowers/plans/2026-12-22-ui-redesign-7-cleanup.md`. Before and after PNGs: `design/studio-stage/7/` (`*-before.png` and `*-after.png`, at 130 % text, widths 1920 and 1440). The committed 130 % shots in `design/studio-stage/5/` and `library-empty-dark.png` in `design/studio-stage/1/` were regenerated.

Fixed:

- Tests never touch the user's settings or data. Under `cargo test`, the `test-isolation` feature of `neothesia-core` is on and `resources::test_root()` is a per-process folder, `<temp dir>/neothesia-test-<pid>`. Every user path resolves into it, and `crate::utils::config_root()` returns it; in a normal build `test_root()` is `None`. `Config::for_tests()` never saves. Other tests use temp or in-memory databases and a drop guard.
- Every screen is readable at 130 % text, at widths 1920 and 1440. New `texts_cut` tests render each page state at 100, 115 and 130 %. Only user-supplied text (song, composer and track names, course content) may be cut, and it is listed in `allowed` per test. App copy is never in `allowed`.
- Sidebar device card, avatars and empty states fit. The kit has `pill` and `pill_width`.
- Home, Learn, Course page, Library, Song details, first-run, Settings, Profile, Score, Create and Community were reworked where the text did not fit (wrap, stack or give rows their real height).
- XP pill, recent-run stars, accented search and Community error states.
- Settings: one test renders every section and state (Devices, Song folders, Community, Piano sound) at 1440 and 1920 and at 100, 115 and 130 % with nothing exempt. It found one cut, the Text size preview line in Accessibility, which now wraps and grows the row. Before this, only Piano sound and Devices were checked at 1440. The Modern piano tile is not cut.
- Covers (decoder that did not start ends as missing), tooltips paint before toasts, locked toggle chips are skipped by Tab, and the preferences are re-applied on the first frame of a new scene.
- Fix wave: a failed Community Following or Feed load shows its card's Unknown state (it stayed on Loading); Song details track names are measured against the wider chip and "Acoustic Grand Piano" is no longer exempt; the Home Today card shows the current step first when rows must be dropped; the Score lesson link wraps to two lines; on the narrow Score page the ring keeps its base size and grows only for its ACCURACY caption (the number takes the largest of Display, H1 and H3 that clears the stroke), while the wide page's ring grows for its number and caption as before; the Score key caption may reach into the gap above the cards, and the lesson link sits right under the tip text; above 100 % the Home hero title steps down from Display to H1 before it wraps, and the hero's padding is squeezed evenly when the cards below need the height; an achievement's "n / m" progress never splits.
- Computer keyboard (release and press of one key in one frame restarts the note), mic calibration (the click note and the run stop when the mic is lost), Free Play gain saved on window close, resume record (kept when you leave in the first 5 s, cleared in the last 5 s for that song only), Restore disabled until a code is typed, Song details loop drag ends on focus loss.

Stale (found already fixed or by design):

- Escape in kit text fields.
- Device card `on_reselect`.
- Signed-out leaderboard poll (Following is not requested when signed out).
- Most of the kit index gaps.
- The five minors of the batch 6 review need no code: the LUMI banner chip grows with text size; the Free Play fixture preset name; Light = Dark stage snapshots (ruling Q1); gallery PNGs not regenerated; no 130 % play snapshot at 1440 (checked by eye, fine).

## Still open (after batch 7)

This is the one list of open items. The batch sections above are history.

Decisions for the user (listed, not decided):

- Should a wrong key break the streak? (Today it does not.)
- Watch mode (autoplay).
- Favourites.
- Colour waterfall notes by track (would let Track rows show matching swatches).
- Profile empty-challenges copy: "No challenges yet. Play a song to get started." It is not in the mockups.
- Streak copy: "Today counts". The row says it even when today has not counted yet.
- The `default.sf2` credit (a bundled sound bank credit until the user supplies one, Q5).
- Restore the scale pop on hit labels (needs a scaled-text kit path).
- The empty XP card says "No XP" twice. Proposal: body "Runs under 30 s don't count".
- Avatar initials contrast in the Light theme (`ui/kit/display.rs`, sand and lime tints).
- The "Not played yet" copy on Song details.
- The first-run Sound step shows "Buildin Synth" (the `Display` of `OutputDescriptor::Synth` in `output_manager/mod.rs`, which is also the stored value), while Settings shows "Built-in synth" (`output_label`). Real app copy, not a fixture. Decide the wording, then map it in one place.

Defects left:

- `text_focused` lags one frame: Delete and Cmd+Z in Create, and a computer-keyboard note on the first frame after a text field gains focus, read the previous frame.
- Home is built twice at start-up (`Sonicthesia::new`, then `open(Route::Home)`), and once for nothing on the first-run path. Start on a placeholder or build Home lazily.
- Leaving a song through the sidebar does not restore the main volume.
- First-run output that is not saved defaults to the first entry.
- On Windows, `settings.ron` is read from the working folder.
- No hermetic test constructor for the app context. So `ShowSongWithLoop` in `app.rs`, the first-frame preferences re-apply, the Free Play save on window close, the Transcribe nickname-cancel path, the untested Settings context paths and the Learn "Today run" scene flow (session pill once, Back mid-run returns to Learn) have no test.
- `cargo test` leaves a `target/*/neothesia` binary built with test isolation (it uses the temp folder, not the player's settings). Start the app with `cargo run` or a fresh `cargo build`.
- `kit::reset` calls `gallery::forget_images()`, so the kit is coupled to the gallery's textures.
- The toast and overlay pointer swallow (`kit::suppress_legacy_pointer_if_blocked`) hides the pointer from legacy scenes for that frame, so a drag that ends over a toast is swallowed. It goes away as scenes move to the kit.
- A Free Play press must start on the keys.
- The "Disconnected: …" toast (`device_routing.rs`) falls back to the device id when the name is not known; whether that still happens for the microphone was not re-checked in the final pass.
- If the microphone becomes unavailable during calibration the run is dropped (fixed), but Back from "Open MIDI settings" is untested and the Escape data test is thin.
- The Song volume also scales the player's own notes during a song, and a song start overrides the main volume (shared connection; pre-existing). "Your playing" stays hidden in Settings until player notes use the keyboard connection.
- The finished-song resume clear is still unconditional: finishing a song calls `ctx.progress_clear_resume()` (`scene/playing/mod.rs`, global), not `clear_resume_for(path)`. Only the leave path is per song. Checked against the code in the final pass.
- `texts_cut` accepts a very short head such as "A…" when an allowed name starts with it, so a cut of that name could pass.
- A few user-supplied names (composer, track) can still be cut at 115 and 130 % text.
- Score at 1440 and 130 % shows two of the three hardest bars (all three show at 100 %, 115 % shows two, and 1920 shows three at every size).
- The first-run hero on Home at 130 % has tight vertical padding. Home spacing is also tight at 130 % (the Recently played link gap and the date line).
- The Home Today card at 1440 and 130 % shows every step for the fixture, but with a hero title that needs two H1 lines (about 60 characters) it shows two of three: the hero padding is already at its 24 px least.
- Home: `pick_hero` trims lines at 100 % for very long copy; the high-contrast hero fade paints over the hero border; `/` focuses Search only when nothing is focused; per-frame allocations in `render` (hero art Vec and hash, `format!`, `wrap_lines`) should be cached at build.
- Settings: the keyboard kind always reads "MIDI"; the two-column threshold for Piano sound is 1100 px of card area and its one-column order differs from the board; slider knob and segment colours differ slightly from the boards, and chip rows are 106 px high against 94 px; the choice tile drops its tag when space is tight (this is how the Modern tile fits at 1440 and 130 %); Restore and account messages in Community use toasts.
- Community: rows draw avatars at 40 px (the mockup shows about 28 px); the selected tab is solid accent; the search has no Enter hint or spinner; the feed line is not bold; the chip has no clock icon; `render()` sends worker requests straight from click handling; with a draft waiting on the landing, the Transcribe poll stops following a running job until Transcribe opens.
- Learn: the Today and course progress bars use a 6 px track (mockups show 10 px); the "Enter start" hint is dropped at rail width; the streak pill is hidden on the Courses tab and with no courses; at rail width each done unit is its own collapsed row; the lesson panel is a fixed 600 px. Not checked in the final pass: whether "Next up · Unit 3 · Rhythm basics" still truncates on the rail snapshot (the Learn containment tests show no cut app text).
- Library and Song details: the Resume button content is centred, not left-aligned as on the board; the 512 px cover cap is not the drawn size; the Songs step on first-run shows at most 3 folders and "and N more" with no way to see the rest; the bar count of Practice a section is short when a song ends in rests; the local best row is highlighted like your own row; `icon_button` has no accessible name (it ignores its label).
- Score and Profile: the XP total sums more than the 4 lines shown; stars are dropped silently when they do not fit; in high contrast the muted histogram bins and stripes use the track (check the Score PNG against the accent bins).
- Play view and Free Play: the kit `button` against `paint_button` equality test compares the text only; there are no tabular numerals in egui; the tooltip opacity follows the fade; the LUMI octave banner chip grows with text size; with the computer keyboard on, the kit gallery's T (theme) key is consumed (dev only).
- Out of scope, still open: glow, note labels, guidelines and separate channels do nothing (Q7); a latency compensation setting, an audio device picker, sample rate and buffer settings, and a metronome volume; text scale in the play view and Free Play beyond the HUD; a Studio Stage piano theme and the Theme Creator (Q6); update checks and opening folders in the file manager; showing the computer keyboard in the sidebar device card; an input chip, auto-pause on unplug and microphone or LUMI badges in the HUD (Q5); notes or effects on Free Play's empty stage (Q7) and recording from Free Play; a lesson goal chip (Q8); the play view's 0-200 % song volume (Q4).

Code-only cleanup:

- `allow(dead_code)` at `ui/mod.rs` (on `pub mod kit`). The blanket allows in `song_library` are gone.
- The "Sonic Obsidian" comment in `scene/ply_fonts.rs` (the only one left).
- A stray `use crate::nav::RouteKey` near the end of `app.rs` (line ~1127, inside the tests); a redundant `let mut scene = scene;` in `app.rs` `open()`.
- A stray first line in `scene/playing/score.rs`: "Record this run (every expected note…)" sits above the doc comment of `save_resume_on_leave`. `save_run` itself has the right comment.
- `card_chrome` is copied four times (Learn, Song details, Score, Profile); move it into the kit as `display::card_frame`.
- `thousands_u64` (`scene/profile/data.rs`) duplicates `scoring::run_summary::group_thousands`.
- The `SpaceGrotesk` font family is still registered in `gfx/text.rs` and its glyph test.
- Large view files (`library/view.rs` is about 1760 lines).
- Raw pixel literals that should become tokens: `scene/create/view.rs`, `editor.rs`, `piano_roll.rs`, `scene/profile/view.rs`, `scene/score/view.rs`, `display.rs`, `text_input.rs`, `toggle.rs`, icon size 22, `MORE_SIZE` 44, and the Song details tints and paddings.
- `scene/create/piano_roll.rs` imports `courses::ui::hit` (geometry only); move it when `courses` retires. `gfx::set_clip` is `#[cfg(test)]`; a legacy caller would need the gate removed. `song_library` depends on `ui::kit::images::find_cover` (layering). `SidebarItem::route` is dead code; `HomeScene::new` has no `Default`.
- `TRANSITION_MS` is declared after its use; reduce motion still returns `Some` for 220 ms. `cargo fmt --check` fails across the workspace (pre-existing drift, not enforced).
- Test debt: reduce-motion gallery assertions (the test only proves no panic); multi-byte and backspace edge cases in text fields; star and avatar edge cases; `Ready` cover paint; the texture budget (LRU 128) to revisit with real libraries; the leave-save path end to end; `event_for` and Search Enter opening the Library; the `wait_mode` line restored from a session; new icons and the mic detail; skip-all and `select_device` and `toggle_mic` in first-run; "Run setup again" beyond the flag; a Tab-position test for the overflow button; "Show fewer" beyond layout; `tab_reaches_the_pill_and_swap` asserts `swap.is_some() || community`; the stacked-row branch of the XP card; the cancelled-path cover retry; no app-level test that search-field Escape suppresses global Back; the Library and Create pages have `texts_cut` tests, but whether they cover every page state was not re-checked in the final pass (Settings is covered); the kit choice tile test name says "once", and the disabled-row behaviour is undocumented.
- Not checked in the final pass (design comparisons against the mockups, with no code claim to verify): the Community, Learn, Library, Settings and Play view fidelity items above, and the raw pixel literal list. They stay listed as they were recorded.
- Small notes: the "*2 mockups*" spec line has its path outside backticks; `design/` snapshot fixtures use numbered titles in the Library; the kit gallery display and settings PNGs differ slightly from a fresh render (not regenerated); no 130 % play snapshot at 1440 (covered by `hud_layout` tests only); the Free Play snapshot shows a fixture preset name ("Grand Piano"); Light play snapshots equal Dark (ruling Q1); rustfmt and import-order nits in `store.rs`, `database.rs`, `view.rs`, `data.rs`, `results.rs`, `play_hud/logic.rs`; the batch 0c tautological test `update_and_render_use_the_same_virtual_mapping`; the unlit white keys in the Light theme (`#F6F4F0`) have low contrast on the white panel.

## Hardening pass: open (plan `docs/superpowers/plans/2026-12-29-hardening.md`)

Done since: the recovery code is its own key, no longer the first computer's. A linked computer may still remove the first one; the code still links a new computer (past the 10-computer limit). Replacing the code keeps the old one for 30 days, and the earlier of two replaced codes is the one kept.

Needs the owner:

- A stolen linked computer can delete the account or its space.
- Leaderboard scores can be forged by a modified client (`notes_total` is trusted).
- The signature does not cover the host name.
- Heavy work in the audio callbacks (possible glitches, not crashes).

Not checked:

- The leftover `KeyLights`/fluid-synth path is not compiled.
- Device unplug and I24 and mono output are untested on hardware.
