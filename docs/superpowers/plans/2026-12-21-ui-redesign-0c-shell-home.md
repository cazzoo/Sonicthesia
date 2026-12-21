# Batch 0c: shell, Home, first-run (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its model; implementers never dispatch subagents.

**Goal:** Ship the new app shell (sidebar, page header, page transitions, Back and Escape rules, flexible window width), a new Home start page, and the first-run setup flow, all on the 0b kit.

**Architecture:**
- A scene opts into the shell through a new `PlyScene::layout()` method.
- `app.rs` then:
  - picks a flexible virtual width;
  - draws the kit sidebar;
  - publishes the content rect;
  - runs the transition and the global Escape handling.
- Legacy scenes return the default `Letterbox` layout and stay exactly as they are, except that their old header gains a "Home" item.
- Home and first-run are new scenes. Their data comes from pure builders, so it can be tested without GL.

**Tech stack:** Rust, eframe/egui 0.38 through the `gfx` shim, the 0b kit (`neothesia/src/ui/kit/`), SQLite (rusqlite) progress store, RON config.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Foundation items 4 and 7, Navigation, Batch 0, decisions 4–6). Mockups: `design/studio-stage/0c/` (copied in Task 1). The boards are `Home`, `HomeFirst`, `HomeRail` and `Setup`; they are also on the canvas https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf.

## Global Constraints

- Every Global Constraint of the 0b plan (`docs/superpowers/plans/2026-12-20-ui-redesign-0b-kit.md`) still binds:
  - tokens only, no hex literals;
  - the `TextStyle` text API, nothing smaller than Caption;
  - 44 px minimum hit area;
  - motion tokens, and reduce motion snaps every tween;
  - the focus-ring rule;
  - Unicode escapes in tests;
  - the commit trailers.
- Kit calls happen only in `render()`. `app.rs` owns `kit::begin_frame` and `kit::end_frame` (see `design/STUDIO_STAGE.md`).
- Layout:
  - Sidebar 300 px expanded, 104 px rail.
  - The rail is used when the virtual width is below 1600.
  - Page padding 56 left and right, 44 top; card gap 24; card padding 28; hero radius 24.
- Flexible width:
  - virtual height stays 1080;
  - `virtual_w = clamp(1080 × window_aspect, 1440, 2560)`;
  - only for scenes whose layout is `Shell` or `FullFlex`;
  - every other scene, and the play view, keeps the 1920×1080 letterbox, unchanged.
- Page change: 220 ms, ease-out cubic.
  - The content fades in from `bg` and slides 16 px in the direction of travel: from the right when going forward, from the left when going Back.
  - The sidebar does not move.
  - Reduce motion makes it instant.
- Navigation:
  - Home is the history root: no Back arrow on Home, and Back from an empty history lands on Home.
  - A sidebar click navigates without clearing history.
  - Clicking the current sidebar item again calls `on_reselect` (scroll to top).
  - Finishing or skipping first-run clears history and opens Home.
- Escape on a shell scene: the kit overlay first (already in `Overlays::handle_escape`), then Back. Legacy scenes keep their own Escape handling.
- The app keeps working:
  - every legacy screen looks and behaves as before, apart from the new "Home" item in its header;
  - `cargo test -p neothesia -p neothesia-core` passes;
  - clippy stays at or below 238 warnings, with none in touched files.
- Fixture and screenshot data use only public-domain song titles. No real people's data.
- Settings migration: an existing `settings.ron` without the new field means setup is already done, so existing users never see first-run. A missing `settings.ron` means a first run.

## Rulings made while planning (open to the user's correction)

1. **The shell applies only to migrated scenes.** In 0c that is Home only; first-run is full-screen. Legacy scenes keep their old header with a new "Home" item, and each later batch moves its scenes into the shell. Why: drawing the sidebar over legacy scenes would collide with their own headers.
2. **"Use computer keyboard" is deferred** to batch 5 (Devices). No computer-keyboard input mode exists today, and it needs letter KeyCodes. First-run step 2 shows only MIDI devices and "Use microphone".
3. **There are no "included songs" in the repo.** First-run step 3 offers "Add folder" (the system folder picker, as Settings does) and "Skip for now". The "Use the included songs" default waits until songs are bundled.
4. **Practice seconds per day already exist** (`streak_days.active_secs`). Only the resume record (last song and position) is new storage.
5. **The device status card links to Settings** (`Route::Settings`), because no Devices sub-route exists yet.
6. **"Pick your first song" suggestions** are the 3 shortest songs in the library. If the library is empty, the panel shows an empty state with "Add a song folder".
7. **Home search** opens the Library with the query pre-filled, through `ctx.pending_library_query: Option<String>`, which the Library reads once on open.

## Review Focus

1. A very narrow window (aspect below 1440/1080) or a very wide one (above 2560/1080). The shell clamps the width and pillarboxes the rest; nothing overflows.
2. A first launch with no MIDI devices, no songs and no progress. Every Home card shows its empty state; nothing panics.
3. Pressing Escape while a dialog or menu is open on Home closes only the overlay. Pressing it on Home with an empty history does nothing.
4. Resizing the window during a page transition. There is no jump or stale offset, and the next frame uses the new width.
5. A resume record that points to a song file that has since been deleted. Home falls back to the "Pick your first song" or recent view, with no error toast loop.

---

### Task 1 (haiku): mockup copies and spec amendments

**Files:**
- Create: `design/studio-stage/0c/{Home,HomeFirst,HomeRail,Setup}.dc.html`, copied from the paths the controller gives.
- Modify: the spec. Under "Batch 0", add a line pointing at the 0c boards. In "Decisions made after the builder review", add item 10: the 7 rulings above, one line each.

- [ ] Copy the files, edit the spec, commit `design: 0c mockups and planning rulings`.

### Task 2 (sonnet): flexible virtual width

**Files:** `gfx/mod.rs`, `virtual_resolution.rs`, `scene/ply_scene.rs` (trait), `app.rs`, `ui/kit/{overlay,toast,media}.rs`.

**Interfaces (produced):**
- `pub enum SceneLayout { Letterbox, Shell(SidebarItem), FullFlex }`, in `scene/ply_scene.rs`.
  - `PlyScene::layout(&self) -> SceneLayout` defaults to `Letterbox`.
  - `SidebarItem` is defined in Task 4. Until then, use a placeholder `pub enum SidebarItem { Home }` in `ui/shell/mod.rs`, which Task 4 extends.
- `gfx::virtual_width_for(screen_w: f32, screen_h: f32) -> f32`: the clamp formula from the Global Constraints.
- `gfx::Transform::fit(screen: Rect, virtual_w: f32) -> Transform`, which generalises `letterbox`. `letterbox` becomes `fit(screen, 1920.0)`.
- `gfx::virtual_size() -> (f32, f32)`: this frame's virtual size. It is set by `set_virtual_camera`, which now takes the virtual width.
- Kit code replaces `VIRTUAL_W`/`VIRTUAL_H` with `virtual_size()`.

**Steps:**
- [ ] Write the failing tests:
  - `virtual_width_for(1920.,1080.)==1920.`
  - `(1440.,1080.)==1440.`
  - `(2560.,1080.)==2560.`
  - `(1000.,1000.)==1440.`, which pillarboxes
  - `(4000.,1000.)==2560.`
  - `Transform::fit` maps the virtual rect onto the screen, centred, for 21:9 and 4:3. `invert(apply(p))==p`.
  - The toast stack anchors to `virtual_size().0 - margin`.
- [ ] Implement. `app.rs` picks the width from `current_scene.layout()`: `Letterbox` uses 1920, anything else uses `virtual_width_for(...)`.
- [ ] Run the tests, then the full suite. Commit `gfx: flexible virtual width for opted-in scenes`.

### Task 3 (sonnet): navigation, Home route, Escape

**Files:** `nav.rs`, `app.rs`, `ui/components/header.rs`, `scene/ply_scene.rs`, `context.rs`.

**Interfaces (produced):**
- `Route::Home`, `RouteKey::Home`, `NeothesiaEvent::ShowHome`, and the `destination()` arm.
- `PlyScene::on_reselect(&mut self) {}`, a default no-op.
- Pure function `fn back_target(history: &mut History<Route>) -> Route`: it pops, or returns `Route::Home` when the history is empty.
- `fn shows_back(route: &Route, history_len: usize) -> bool`: false for Home, or when the history is empty.
- `Sonicthesia::reset_to_home()`: clears the history and opens Home.
- `NavItem::Home` is the first item in `header_items()` and maps to `ShowHome`.
- `ctx.pending_library_query: Option<String>`.
- Global Escape: in `Sonicthesia::render`, after the scene renders, if the scene's layout is not `Letterbox`, and `KeyCode::Escape` was pressed this frame and not claimed or consumed by the kit, push `NeothesiaEvent::Back`.

**Steps:**
- [ ] Write the failing tests:
  - `back_target` on an empty history gives `Home`;
  - `shows_back(Home, 3)==false`;
  - `header_items()[0]` is Home;
  - `destination(ShowHome)` gives `Some(Some(RouteKey::Home))`;
  - Escape is ignored when the kit claimed it (`kit::input` test helpers).
- [ ] Implement. Start on Home unless a CLI song is given. Until Task 7, a placeholder `HomeScene` is allowed (an empty page using the shell).
- [ ] Commit `nav: Home route, history root, global Escape for shell scenes`.

### Task 4 (sonnet): shell (sidebar, content rect, page header use)

**Files:** create `ui/shell/{mod.rs,sidebar.rs}`; modify `app.rs` and `ui/mod.rs`.

**Interfaces (produced):**
- `pub enum SidebarItem { Home, Library, Learn, Create, Community, Profile, Settings }`, with `route()` and `label()`.
- `pub struct ShellLayout { pub sidebar: Rect, pub content: Rect, pub rail: bool }`.
- `pub fn shell_layout(virtual_w: f32) -> ShellLayout`.
- `pub fn content_rect() -> Rect`, a thread-local set by `app.rs` before the scene renders. It equals the full canvas for non-shell layouts.
- `pub struct DeviceStatus { pub name: String, pub detail: String, pub connected: bool }`.
- `pub fn sidebar(layout: &ShellLayout, active: SidebarItem, device: &DeviceStatus) -> Option<SidebarItem>`. It uses the kit's `paint_sidebar_panel` and `nav_item`; in rail mode it uses the deferred tooltip.
  - Order: logo, Home, Library, Learn, Create, Community, spacer, device card, Profile, Settings.
  - The device card is a kit `list_row`-like button, with the success dot when connected and the muted dot otherwise.
  - In rail mode the device card becomes an icon with a status dot.
- In `app.rs` render:
  1. If the layout is `Shell(item)`, compute the layout.
  2. Set `content_rect`.
  3. Draw the sidebar first, then the scene.
  4. A sidebar click on another item sends that item's event. A click on the active item calls `on_reselect`.
- The `DeviceStatus` comes from `midi_input.devices()`: the first enabled, connected device, otherwise "No keyboard" plus "Connect in Settings".

**Steps:**
- [ ] Write the failing tests:
  - `shell_layout(1920.)` gives sidebar w 300, content x 300, w 1620, `rail==false`;
  - `shell_layout(1599.)` gives `rail==true`, sidebar w 104;
  - `shell_layout(2560.)` gives content w 2260;
  - a click on the Library item returns `Some(Library)` (frame helpers from `ui/kit` tests);
  - a long device name ends in "…".
- [ ] Implement. Add a "Shell" section to the dev Kit gallery's overlays page, only if it fits; otherwise skip it and note that in the report.
- [ ] Commit `shell: sidebar and content rect for shell scenes`.

### Task 5 (sonnet): page transitions

**Files:** `ui/shell/transition.rs`, `app.rs` (`set_scene`), and `gfx/mod.rs` (a content-offset hook, reusing the mechanism `Transform::shaken` already uses for paint-only offsets).

**Interfaces (produced):**
- `pub enum Direction { Forward, Back }`.
- `pub struct Transition { start: Instant, dir: Direction }`.
- `pub fn transition_state(t_ms: f32, dir: Direction, reduce_motion: bool) -> (dx: f32, veil_alpha: f32)`:
  - `p = ease_out_cubic(clamp(t/220, 0, 1))`;
  - `dx = (1-p) * 16 * (+1 Forward | -1 Back)`;
  - `veil_alpha = 1-p`;
  - reduce motion gives `(0, 0)`.
- `gfx::set_paint_offset(dx: f32)` and `gfx::clear_paint_offset()`. They shift painted shapes only, not hit-testing, the same way shake does.
- In `app.rs`:
  - `set_scene` records a `Transition` when both the old and the new scene have a non-`Letterbox` layout. The direction is Back when the event was `Back`.
  - Render applies the offset around `current_scene.render` only, then paints a `bg` rect at `veil_alpha` over `content_rect()`.

**Steps:**
- [ ] Write the failing tests:
  - `transition_state(0, Forward, false) == (16, 1)`;
  - `(220, ...)` gives `(0, 0)`;
  - `Back` gives a negative dx;
  - reduce motion gives `(0, 0)` at t=0;
  - `t > 220` stays `(0, 0)`.
- [ ] Implement, then commit `shell: 220 ms page transition`.

### Task 6 (sonnet): progress data for Home

**Files:** `progress/store.rs`, `progress/engine.rs` (or a new `progress/resume.rs`), `song_library/database.rs`, and `scene/ply_scene.rs` (writing the resume record).

**Interfaces (produced):**
- `pub struct ResumeRecord { pub song_path: PathBuf, pub position_secs: f32, pub duration_secs: f32, pub hand: Option<String>, pub mode: Option<String> }`.
- `store::save_resume(conn, &ResumeRecord)`, `store::load_resume(conn) -> Option<ResumeRecord>` and `store::clear_resume(conn)`. They use a new `resume_state` single-row table in `SCHEMA`/`ensure_schema`.
- `Engine::week_secs(today: i64) -> [u32; 7]`: the last 7 local days, oldest first, from `self.days`.
- `SongRepository::recent_songs(limit: usize) -> Vec<RecentSong { title, composer: Option<String>, path, best_score: Option<u8>, last_played_at }>`, ordered by `last_played_at` descending, with never-played songs excluded.
- `SongRepository::shortest_songs(limit) -> Vec<SongRef>`.
- The play scene:
  - on leaving mid-song (more than 5 s played and more than 5 s left), save the resume record;
  - on finishing the song, clear it.
- Bar position: if the song exposes its measure times cheaply, Home shows "bar X of Y". Otherwise it shows "m:ss of m:ss". The task decides which, and says so in its report.

**Steps:**
- [ ] Write the failing tests, against in-memory SQLite:
  - save, load and clear round-trip;
  - `load_resume` on a fresh DB is `None`;
  - an old DB without the table migrates;
  - `week_secs` with gaps gives zeros;
  - `recent_songs` order and limit;
  - `shortest_songs` order.
- [ ] Implement, then commit `progress: resume record, week seconds, recent and shortest songs`.

### Task 7 (sonnet): Home scene

**Files:** create `scene/home/{mod.rs,data.rs,view.rs}`; modify `app.rs` (`open` arm).

**Interfaces:**
- Consumes Tasks 3–6, `course::schedule::todays_practice`, and `Engine::snapshot()`.
- `pub struct HomeData { greeting: Greeting, date_label: String, streak_days: u32, hero: Hero, today: TodayCard, week: WeekCard, recent: Vec<RecentRow> }`.
  - `enum Hero { Continue { title, composer, meta, progress: f32, position_label }, PickFirst(Vec<SongRef>), Empty }`.
  - `HomeData::build(sources: &HomeSources, now: LocalTime) -> HomeData` is pure.
  - `Greeting` is "Good morning" from 05:00 to 11:59, "Good afternoon" from 12:00 to 17:59, and "Good evening" otherwise. On a first visit (no XP, no recent songs) the title is "Welcome to Sonicthesia".
- `HomeScene`:
  - `layout() = Shell(SidebarItem::Home)`.
  - `render` draws the mockup inside `content_rect()`:
    - **Header:** the date (Small, muted) and the greeting (H1). On the right: the streak pill (hidden at 0), a `search_field` (Enter sets the pending library query and opens the Library; `/` focuses it), and a "Free play" Secondary button.
    - **Hero, 420 tall, radius 24:**
      - `Continue`: an overline "CONTINUE · BAR X OF Y", the title in Display (ellipsized), the meta, a progress bar, and the buttons "Resume" (Primary 56; it opens the song and seeks to the position) and "Practice settings" (it opens the song details).
      - `PickFirst`: three `media_card`s with generated covers.
      - The falling-note art is deterministic per song title, using the note palette.
    - **Cards, three across, ratio 1.1 / 0.9 / 1.0:**
      - *Today's practice:* rows from `todays_practice`, done, current and todo, then "Start session" (Secondary). Its first-visit form is "Your first lesson", with "Start lesson 1".
      - *This week:* the 7 bars from `week_secs`, labels "T W T F S S Today" computed from real weekdays, and the level line. Empty, it shows "Your week fills in as you play."
      - *Recently played:* 4 `list_row`s with a song-tint leading square and the best score, plus an "Open library" link. Empty, it shows `empty_state` "Nothing played yet".
  - At virtual width 1440 (rail), everything fits with ellipsis and nothing overlaps.

**Steps:**
- [ ] Write the failing tests:
  - `HomeData::build` with a fixture:
    - full history gives `Continue` with "bar 34 of 82" (or the m:ss form);
    - no history gives `PickFirst` with 3 songs;
    - no songs at all gives `Empty`;
    - the greeting boundaries 04:59, 05:00, 12:00, 18:00;
    - a resume record whose path is missing falls back to `PickFirst` or `recent` (Review Focus 5).
  - Headless: Home draws in all 3 themes at widths 1440, 1920 and 2560 without panic, and produces shapes.
- [ ] Add the ignored snapshot test `write_home_pngs`, which writes `design/studio-stage/0c/home-{returning,first}-{dark,light,high_contrast}.png` at 1920, plus `home-rail-dark.png` at 1440, from fixtures that use the public-domain titles in the mockups.
- [ ] Commit `home: new start page on the shell`.

### Task 8 (sonnet): first-run, part 1 (state, flag, Welcome, Keyboard, Done)

**Files:** create `scene/first_run/{mod.rs,steps.rs,key_test.rs}`; modify `neothesia-core/src/config/{model.rs,mod.rs}` and `app.rs`.

**Interfaces (produced):**
- Config:
  - `setup_completed: Option<bool>`, `#[serde(default)]`;
  - `Config::needs_first_run(file_existed: bool) -> bool` is `!file_existed || setup_completed == Some(false)`;
  - `Config::set_setup_completed(bool)`.
- `pub enum Step { Welcome, Keyboard, Songs, SoundCheck, Done }`.
- `pub struct FirstRun { step: Step }`, with `next()`, `back()` and `skip_all() -> Outcome`. Outcome is `Finished`, which sets completed, clears history and opens Home.
- `FirstRunScene`:
  - `layout() = FullFlex`, with no sidebar.
  - **Top bar:** the logo; a 5-step indicator (done steps get an accent check, the current step an accent ring); a "Skip setup" Ghost button.
  - **Footer:** "Back" Secondary (hidden on Welcome), "Skip this step" Ghost, and "Continue" Primary 56.
  - **Welcome:** Display title "Let's get you playing", one Body line, and the falling-note art.
  - **Keyboard:**
    - the radio list of `midi_input.devices()`, refreshed every frame, with a status chip: "Receiving notes" when a note arrived in the last 2 s, otherwise "Connected";
    - a "Looking for more devices…" row;
    - "Use microphone": it enables the mic device through `set_microphone`, and offers calibration later from Settings;
    - the key-test panel on the right.
  - **Done:** "You're all set", with "Go to Home" Primary.
- `key_test::paint(rect, lit: &[u8], last: Option<(u8 note, u8 velocity)>)` draws 2 octaves from C3, lights the played notes in the note palette, and labels "Last note C4 · velocity 82". It stays pure; the scene feeds it from `handle_midi_event`.
- In `app.rs` start-up, first-run takes priority when `needs_first_run`. The `SONICTHESIA_DEV_KIT` and CLI-song paths are unchanged.

**Steps:**
- [ ] Write the failing tests:
  - `needs_first_run(false)==true`;
  - an old RON without the field and `file_existed=true` gives `false`;
  - `Some(false)` gives `true`;
  - the step machine: `next` and `back` at the ends, and `skip_all`;
  - `key_test` note-to-key mapping (C3=48 is key 0, C4=60 is white key 7, a black key is detected);
  - headless draw of every step in 3 themes.
- [ ] Commit `first-run: flow, keyboard step, key test`.

### Task 9 (sonnet): first-run, part 2 (Songs, Sound check, restart from Settings)

**Files:** `scene/first_run/steps.rs`, `scene/ply_settings.rs` (or the General settings page).

**Steps:**
- [ ] **Songs step:** the list of configured folders as `list_row`s, "Add folder" (`rfd::FileDialog::pick_folder`, the same call as `ply_settings.rs:260`) and "Skip for now". Adding a folder triggers the existing library rescan path.
- [ ] **Sound check step:**
  - a `select` of `OutputManager::outputs()`, connected with `connect()` and saved with `set_output()`;
  - the key-test panel; when a note is played, the scene forwards it to the output so it is heard;
  - the line "Play a note: you should see it light up and hear it."
- [ ] **Settings:** add a "Run setup again" Secondary button on the General page. It sets `setup_completed = Some(false)` and opens first-run.
- [ ] Tests:
  - the output select list builds from a fake list;
  - "Run setup again" flips the flag;
  - headless draw of both steps.
- [ ] Add the ignored snapshot test `write_first_run_pngs`. It writes `design/studio-stage/0c/first-run-{welcome,keyboard,songs,sound,done}-dark.png` and `first-run-keyboard-light.png`, using fixture devices "Digital Piano" and "MIDI Keyboard 61".
- [ ] Commit `first-run: songs and sound check, restart from Settings`.

### Task 10 (haiku): docs, screenshots, cleanup

- [ ] `design/STUDIO_STAGE.md`: add a "Shell" section covering:
  - `SceneLayout`;
  - `content_rect()`;
  - the sidebar API;
  - transitions;
  - Back and Escape rules;
  - flexible width;
  - how a later batch moves a scene into the shell (return `Shell(item)`, draw inside `content_rect()`, delete its legacy `Header`).
- [ ] `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`: tick off what 0c resolved; add 0c's deferred items.
- [ ] Run `cargo test -p neothesia -p neothesia-core`, clippy (at most 238), and both ignored snapshot tests. Commit the PNGs.
- [ ] Commit `docs: shell guide, 0c screenshots`.

## Out of scope for 0c

- Moving Library, Learn, Create, Community, Profile and Settings into the shell (batches 1–5).
- Computer-keyboard input, the Devices sub-route, and bundled "included songs" (rulings 2, 3 and 5).
- The play view's window fill (batch 6).
