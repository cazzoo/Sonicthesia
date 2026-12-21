# Batch 0b kit: carry-forward notes for later batches

Batch 0b (the component kit, `neothesia/src/ui/kit/`) shipped with these open items. Later plans must pick them up.

## Must do in batch 1 (Library)

- **Duplicate cover decode.** `ImageCache::request` (`ui/kit/images.rs`) re-queues a path that is still `Loading` on every frame. The worker does not track which paths it is already decoding. As a result, a path can be decoded and uploaded twice. Fix: keep an in-flight set and only touch items that are still queued. Do this as the first step, before the Library uses covers.
- `find_cover` uses a synchronous `read_dir`. Call it once at scan time, never per frame.
- If the decoder thread fails to spawn, entries stay `Loading` forever. Map that failure to `Missing`.
- Drop the module-level `allow(dead_code)` on `ui::kit` as screens adopt the kit.

## Later batches

- Deferred tooltips paint above toasts. `kit::reset` couples to gallery textures. Both need an `app.rs` ordering change (0c, with the shell).
- The texture budget (LRU 128) is a plan decision; revisit it with real libraries.
- The toast/overlay pointer swallow hides the pointer from legacy scenes for that frame, so a drag that ends over a toast is swallowed. This goes away as scenes move to the kit.
- The reduce-motion gallery test only proves there is no panic. Add hover and press snap assertions when screens adopt the kit.
- Token hygiene: a few off-token radii and pixel literals remain in `display.rs`, `text_input.rs` and `toggle.rs`, and icon size 22 is a literal.
- "Sonic Obsidian" comments remain in `ply_scene.rs`, `ply_fonts.rs` and `header.rs`.
- Test debt: multi-byte and backspace edge cases in text fields, star and avatar edge cases, and `Ready` cover paint.

## Status after batch 0c

Checked against the code on the 0c branch. Nothing in this list was ticked: each item below is still open, for the reason given.

- [ ] Deferred tooltips paint above toasts; `kit::reset` couples to gallery textures. Open. `app.rs` still calls `toast.render()` before `kit::end_frame()`, as the pre-0c base did, and `kit::reset` still calls `gallery::forget_images()`.
- [ ] Toast/overlay pointer swallow. Open. `kit::suppress_legacy_pointer_if_blocked` still runs for legacy scenes.
- [ ] Drop the module-level `allow(dead_code)` on `ui::kit`. Open (`neothesia/src/ui/mod.rs`).
- [ ] "Sonic Obsidian" comments in `ply_scene.rs`, `ply_fonts.rs` and `header.rs`. Open.
- Batch 1 items (duplicate cover decode, `find_cover`, decoder spawn failure), reduce-motion assertions, token hygiene and test debt. Open; not touched by 0c.

## Batch 0c deferred

Minor items recorded during batch 0c, by task. Each is open.

- T2 (flexible width): toast test over-indented; `overlay.rs` trailing space and double blank line; app test `update_and_render_use_the_same_virtual_mapping` is tautological.
- T3 (navigation, Home route, Escape): `header.rs` "Back hidden on Library" rule is stale; stray `use crate::nav::RouteKey` after the tests in `app.rs`; `HomeScene::new` has no `Default`.
- T4 (shell sidebar and page header): `fit_device_name` measures `BodyStrong` but draws `Small`; the device card on Settings triggers `on_reselect` when Settings is already open; new icons and the mic detail are untested; `SidebarItem::route` is dead code.
- T5 (page transitions): `TRANSITION_MS` is declared after its use; reduce motion still returns `Some` for 220 ms (zero veil); no tests at Back `t >= 220` or at the midpoint.
- T6 (progress data for Home): the `save_run` doc comment sits on `save_resume_on_leave` (`ply_scene.rs`); a short or near-end leave keeps a stale record; rustfmt nits in `store.rs` and `database.rs`; the leave-save path is not tested end to end; `play_hud/logic.rs:82` is over the rustfmt width.
- T7 (Home scene): per-frame allocations in `render` (hero art Vec and hash, `format!`, `wrap_lines`), to be cached at build; the high-contrast hero fade paints over the hero border; `/` focuses Search only when nothing is focused; no tests for `event_for` or Search Enter opening the Library; `apply_saved_session` mutates `ctx.session` (accepted); the `wait_mode` line restored from a session is untested; redundant `let mut song = song;`.
- T8 (first-run, part 1): the `ui_theme` doc comment is displaced above `needs_first_run` (`config/mod.rs`); `view.rs` hard-codes line heights and offsets, and "Step 2 of 5" is a literal; `last_note_at` is set on NoteOn velocity 0, so the chip can flash on release; the skip-all test is near-vacuous and `select_device` and `toggle_mic` are untested; "Skip this step" is hidden on Welcome and Done, to verify against the mockup.
- T9 (first-run, part 2): the Songs step shows at most 3 folders and "and N more" with no way to see the rest; the unsaved output default selects the first entry; "Run setup again" is tested only at the flag level; unlit white keys in the light theme (`#F6F4F0`) have low contrast on the white panel (batch 2 play view).

## Rulings to review

- The CLI-song first launch skips setup, and never re-shows it. The CLI path is unchanged, so a user who first launches through a file association never sees setup. Settings "Run setup again" recovers it.
- Global Escape applies only to `Shell` scenes. `FullFlex` scenes (first-run) handle Escape themselves. A wrong call costs a one-line change.
- The Escape claim exists only in Home search. Other kit text fields still let Escape fire global Back, until a kit-level fix.
- The Library search query filters silently, with no visible search field. Batch 1 (Library) must show it.
