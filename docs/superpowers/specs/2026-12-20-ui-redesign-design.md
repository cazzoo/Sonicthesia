# Full app UI/UX redesign: "Studio Stage" (design)

## Intent

Redesign every screen of Sonicthesia so it looks modern and finished and is easy to use. A new learner should open the app, connect a keyboard and be playing within a minute, without getting lost. Requested: "full app UI/UX redesign … nice looking, modern, user friendly, best-in-class UI/UX".

The user chose a **new visual direction** instead of refining "Sonic Obsidian". Of three Home-screen directions (Studio, Daylight, Stage), they liked Studio and Stage and approved the merge, **Studio Stage**. Reference mockup: design canvas "Sonicthesia redesign — visual directions", artboard *A + C · Studio Stage — merged* (https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf). A copy is in `design/studio-stage/home.dc.html` (drawn at 1440×900; multiply by 4/3 for virtual px). It's approved as the direction; Home's final 1920×1080 mockup is drawn at the start of batch 0c.

**Working rule from the user:** the main session does the design and coordination (specs, mockups, plans, reviews). The build tasks go to subagents: standard implementers (screen and component work) or light ones (mechanical work: replacing literals with tokens, renames, moving files, running checks).

## Goals

- One visual language across every screen, defined by tokens that the code reads at runtime.
- One component kit used by every screen, play HUD included. No local `button()` helpers.
- Navigation that explains itself: a persistent left sidebar, Back and Escape that behave the same everywhere, no dead ends.
- A new **Home** page as the landing screen, plus a **first-run setup**.
- Layouts that fit: no clipped or overflowing text, and long names end in "…".
- Keyboard use: Tab and arrow focus, Enter to activate, Escape to go back, a visible focus ring.
- Light and High-contrast themes that recolour the **whole app**, not only the piano.
- Short, purposeful motion (hover, press, page change) that can be turned off.
- Every state designed: empty, loading, error, no device, offline.

## Non-goals

- No changes to the audio, MIDI, scoring, course or community logic beyond what the screens need to show.
- No new features beyond Home and the first-run setup. Existing features are re-laid out, not extended.
- No switch to native egui widgets or another UI framework.
- Not a phone or touch-first layout (window widths from 1366 px up).

## Anti-goals (a failure even if it works)

- Any regression in the play view's latency, readability or HUD behaviour shipped in #61.
- A screen that looks redesigned but still mixes old and new widgets.
- Decoration that costs clarity: glows, gradients and blur used as style instead of to signal something.
- Text below 4.5:1 contrast (3:1 for 24 px+ in mockup scale), or colour as the only signal.

## Constraints (from the code today)

- UI is **eframe/egui 0.38**, drawn by hand through a macroquad-style shim (`neothesia/src/gfx/`): `draw_rectangle`, `draw_rounded_rectangle(_lines)`, `draw_circle`, `draw_line`, `draw_triangle`, `draw_text_ex`, `measure_text`, `set_clip`. No layout engine. Screens are `PlyScene`s, switched by `NeothesiaEvent` in `app.rs`, with page history in `nav.rs`.
- Fixed **1920×1080 virtual canvas**, letterboxed (`gfx::Transform::letterbox`, `virtual_resolution.rs`).
- Tokens live in `neothesia-core/src/design/mod.rs` as `const` tuples, so they can't change at runtime.
- Fonts embedded: Space Grotesk and Inter **Regular only** (`assets/fonts/`, `gfx/text.rs`).
- Widgets live in four places: `ui/components/*` (including `settings_ui.rs`), `scene/play_hud/widgets.rs`, `courses/lesson_scene.rs` (`ui::button`) and `mic_calibration_scene.rs` (`button()`).
- Hardcoded values: about 450 colour literals and about 800 draw calls with literal pixel positions.
- Tests check logic only. There are no screenshot tests and no headless render.
- `ply_scene.rs` (2,523 lines) holds Playing, Free Play and Score together.

## Approaches

### Visual direction (picked by the user)

1. *Studio*: warm dark, a single amber accent, calm cards. Restful for long sessions.
2. *Daylight*: light and friendly, cobalt, colour-coded tiles. The most welcoming, but the play screen would need its own dark mode.
3. *Stage*: bold dark, lime, an icon rail, a big hero over falling notes. The most distinctive, with fewer labels.
4. **Studio Stage (chosen):** Studio's palette, labelled sidebar and cards, plus Stage's hero, status pills and weekly chart. The user liked A and C and approved the merge.

### How to build it

1. **Rewrite every screen at once.** Rejected: too large to review, and the app would be half-broken for a long time.
2. **Move to native egui widgets and layouts.** Rejected: it fights the custom look, and the play view and 4,700 lines of settings would all be rewritten under a different model.
3. **Foundation first, then screens in batches (chosen).** Build runtime theme tokens, a shared component kit, layout helpers, focus and overlays on the existing shim. Then move screens over batch by batch, each from an approved mockup. Every batch ships working, so old and new never mix inside one screen.

## Visual language

### Scale

Batch mockups are drawn at **1920×1080**, 1:1 with the app's virtual pixels. Every value below is in virtual px. (The Home reference was drawn at 1440×900; multiply by 4/3 to get virtual px.)

### Colour tokens

Semantic names; each theme fills all of them.

| Token | Dark (default) | Light | High contrast |
|---|---|---|---|
| `bg` | #141416 | #F6F4F0 | #000000 |
| `sidebar` | #19191C | #FFFFFF | #000000 |
| `surface` (cards) | #1E1E22 | #FFFFFF | #0D0D0D |
| `surface_raised` (rows in cards, inputs) | #25252A | #F0EDE7 | #1A1A1A |
| `surface_hover` | #2B2B31 | #E8E4DC | #262626 |
| `border` (outline buttons, dividers when needed) | #3A3A41 | #DDD8CF | #FFFFFF |
| `track` (progress/slider track) | #2E2E34 | #E3DED4 | #4D4D4D |
| `text` | #F2F0EC | #1B1A17 | #FFFFFF |
| `text_muted` | #A3A09A | #5F5B54 | #E0E0E0 |
| `accent` (fills: primary button, progress, selection) | #F2A93B | #F2A93B | #FFC233 |
| `accent_hover` | #FFC46B | #E0952A | #FFD466 |
| `on_accent` | #1A1200 | #1A1200 | #000000 |
| `accent_text` (accent-coloured text/links/icons) | #F2A93B | #8F5300 | #FFC233 |
| `accent_soft` (selected-row tint, avatar bg) | #3A3226 | #FBE9CC | #3D2E00 |
| `success` | #5FD08A | #17703E | #66FF99 |
| `warning` | #F2C94C | #7A5E00 | #FFE14D |
| `danger` | #FF5A5F | #C62828 | #FF6666 |
| `info` | #7AA7FF | #2B59C4 | #99BBFF |
| `focus_ring` | #F2A93B | #8F5300 | #FFFFFF |
| `scrim` (behind dialogs) | #000000 at 60% | #1B1A17 at 40% | #000000 at 80% |

**Note palette** (falling notes, track colours, song icons), shared by all themes and set apart by lightness as well as hue: amber #F2A93B, blue #7AA7FF, coral #FF7A59, teal #4FD1C5, violet #B49CFF, lime #B8E05A, pink #FF8FB1, sand #E6D3A3. The existing piano themes stay selectable for the keyboard and waterfall. The new default piano theme uses this palette.

### Type

Sora (headings and display; OFL) and Inter (everything else; OFL) are bundled as static TTFs: Sora 600/700/800, Inter 400/500/600. JetBrains Mono is dropped; numbers use Inter's tabular figures where available, otherwise Inter as is.

| Style | Font | Size / line | Use |
|---|---|---|---|
| `display` | Sora 800, −4% tracking | 72 / 74 | Hero titles (Home, song page, score) |
| `h1` | Sora 700, −2% | 36 / 44 | Page titles |
| `h2` | Sora 700 | 26 / 32 | Card and section titles |
| `h3` | Sora 600 | 22 / 28 | Sub-sections, dialog titles |
| `body` | Inter 400 | 20 / 28 | Default text |
| `body_strong` | Inter 600 | 20 / 28 | Row titles, buttons |
| `small` | Inter 400/500 | 18 / 24 | Metadata, secondary text |
| `caption` | Inter 500 | 16 / 20 | Chart labels, hints. **Minimum size.** |
| `overline` | Inter 600, +12%, uppercase | 16 / 20 | Small section labels ("CONTINUE") |

### Spacing, size, shape

- Spacing scale: 4, 8, 12, 16, 20, 24, 32, 40, 48, 64.
- Page padding 56 left and right, 44 top. Gap between cards 24. Card padding 28.
- Controls: primary 56 high, standard 48, compact/pill 44. Hit area at least 44 even if drawn smaller.
- Sidebar 300 wide (expanded) or 104 (rail). It collapses to the rail when the virtual width is under 1600.
- Radius: 8 for chips and checkboxes, 12 for buttons, inputs and rows, 18 for cards, 24 for hero panels, fully round for pills and avatars.
- Elevation: on dark, cards are separated by surface tone alone, with no shadows. Popovers, menus and dialogs get a shadow (0, 16, 48 blur; black 50% in Dark and High contrast, black 16% in Light so it does not smudge) and a `border` hairline. Light theme cards get a faint shadow (0, 1, 3, black 6%).
- Icons: one stroke icon set at 2 px stroke, 24 px grid (bootstrap-icons as now, or hand-drawn SVG paths; builder's call), drawn in `text_muted` or `accent_text`, never emoji.

### Motion

- Hover 120 ms, press 90 ms (scale 0.98), panel and popover 180 ms, page change 220 ms (fade plus 16 px slide in the direction of travel). Ease-out cubic.
- A **Reduce motion** setting (default: off) removes slides and scaling and keeps only instant state changes. Play-view effects follow it too: screen shake off, flash dimmed.

## Foundation (batch 0)

1. **Runtime theme.** A `Theme` struct (colour tokens, note palette, type styles, metrics) replaces the `const` modules. It's chosen in settings (Dark, Light, High contrast; Follow system if egui exposes it) and read through one accessor, e.g. `theme()`. The old `design::colors` names stay as deprecated aliases only until their callers have moved.
2. **Fonts.** Bundle Sora and the Inter weights above. Extend `gfx::text::Font` to cover them, and add one `text(style, …)` API that takes a type style.
3. **Layout helpers** on the shim: `Rect` splitting (rows, columns, insets, a gap-aware grid), alignment, `measure_wrapped` and `draw_wrapped`, and `ellipsize(text, style, max_w)`. No full layout engine.
4. **Window fill.** The virtual height stays 1080, and the virtual width follows the window's aspect ratio (at least 1440), so non-16:9 windows have no letterbox bars. Layouts must work for virtual widths from 1440 to 2560. **The play view keeps its 16:9 letterbox** until batch 6 checks it.
5. **Component kit** (`ui/kit/`), each one drawing hover, pressed, focused and disabled states from tokens:
   - Buttons: Primary, Secondary (outline), Ghost, Danger, Icon, each with optional icon and loading spinner.
   - Inputs: TextField, SearchField, Toggle, Checkbox, Radio, Segmented control, Slider (with value), Dropdown/Select, Stepper.
   - Display: Card, ListRow (icon, title, subtitle, trailing), Pill/StatusChip, Badge, Avatar, ProgressBar, ProgressRing, StarRating, Bar chart (weekly), Empty state (icon, title, text, action), Skeleton.
   - Media: MediaCard (a cover image on top, cover-fit and cropped, then title, subtitle, meta and an optional progress bar). Images load off the UI thread; until then, or when a song has no image, the card shows a generated cover (a note-palette tint with a falling-note pattern, the same for the same song every time).
   - Overlay: Dialog (title, body, up to two actions; Escape closes), Confirm dialog, Popover/Menu, Tooltip, Toast (info, success, warning, error; stacked bottom-right; auto-dismiss 4 s, errors stay until closed).
   - Containers: ScrollArea (wheel, drag, keyboard, scrollbar on hover, clipped), Tabs, Sidebar, PageHeader (title, optional subtitle, actions).
6. **Focus and input.** A focus manager per scene: Tab and Shift+Tab move through focusable widgets in draw order, arrow keys move within lists and grids, Enter or Space activates. The focus ring shows only after keyboard input. Add the KeyCodes this needs (Tab, Home, End, PageUp/Down, letters for type-to-search) to `gfx/input.rs`.
7. **Shell and navigation** (below), with page transitions.
8. **Screenshot harness.** A way to render any scene to PNG at 1920×1080 without a window (e.g. `egui_kittest` with wgpu, or an offscreen egui pass), with fixture data. It's used to review every batch and to keep golden images of key screens. If it isn't feasible, batches are reviewed from manual screenshots and the plan says so.
9. **Retire Sonic Obsidian.** `design/DESIGN_SYSTEM.md` is replaced by `design/STUDIO_STAGE.md` (this visual language section plus the kit). Old mockups move to `design/archive/` (done in batch 0b: `design/archive/DESIGN_SYSTEM.md` and the old per-screen mockups).

## Navigation and information architecture

Sidebar (top to bottom): logo, **Home**, **Library**, **Learn**, **Create**, **Community**, then a spacer, a **device status card** (keyboard name and state; click opens Devices settings), **Profile**, **Settings**.

| Sidebar item | Contains (current routes) |
|---|---|
| Home | New page (below) |
| Library | Library list → Song details (`Route::Library`, `Route::Song`) |
| Learn | Tabs: *Today* (`Route::Practice`) and *Courses* (`Route::Courses`, course path, lesson cards) |
| Create | `Route::Create` |
| Community | `Route::Community` (leaderboards and friends inside) |
| Profile | `Route::Profile` |
| Settings | `Route::Settings` |

- **Free Play** isn't a sidebar item. It's reached from a "Free play" button in the Library header and a Home quick action. It keeps `Route::FreePlay`.
- The sidebar shows on every page. Playing, score, lesson cards, mic calibration and the first-run setup are full-screen with no sidebar; their own top bar has a Back/close control.
- **Back:** each page has a Back arrow in its PageHeader when history isn't empty. Escape does the same everywhere: it closes the top overlay first (popover, dialog), then goes back. In the play view, Escape pauses; pressing it again, or using the pause menu, leaves. A sidebar click navigates but doesn't clear history.
- Selecting the current sidebar item again scrolls that page to the top.
- A new `Route::Home` becomes the start page and the fallback for Back. The first-run setup isn't a route.

## Screens and batches

Each batch is: mockups (1920×1080, on the canvas) → user approval → plan → build (subagents) → review → screenshots → merge. Each batch moves every screen it touches fully onto the kit.

**Batch 0: foundation, shell, Home, first-run.**
- *Home* (as the reference mockup): greeting and date, status pills (device, streak), search (opens Library with the query). The hero "Continue" panel shows the last song, its bar position and progress over falling-note art, with Resume and Practice settings. With no history it becomes a "Pick your first song" panel with three suggested songs. Below are three cards: *Today's practice* (from the course schedule; Start session), *This week* (minutes per day, level and XP), *Recently played* (four rows with best score). Quick actions: Free play, Open library.
- *First-run setup* (shown once; restartable from Settings): 1) Welcome. 2) Connect your keyboard: lists MIDI inputs live, with "Use microphone" and "Use computer keyboard" alternatives. 3) Choose song folder(s), with "Use the included songs" as the default. 4) Sound check: play a note, see it light up and hear it, with an output choice. 5) Done → Home. Every step can be skipped.
- *0c mockups*: `design/studio-stage/0c/` (Home, HomeFirst, HomeRail, Setup), approved 2026-12-21.

**Batch 1: Library and song details.**
- *Library*: PageHeader with search, filters (difficulty, length, source: All, My folders, Downloads, Recordings), sort, and grid/list toggle. Song tiles are MediaCards: the song's cover image where one exists (an image with the MIDI file's name, or `cover`/`folder` in its folder; later, community downloads), otherwise the generated cover; then title, composer, difficulty, length and best score. Asked for by the user after the 0b mockups. Empty states for no folders, no results and still scanning (live scan progress).
- *Song details*: a hero like Home (title in `display`, composer, difficulty, length, best score, stars) and a "Start" primary button. Below it: mode (cards: Learn, Practice, Play), hands (Both, Left, Right), speed, practice-a-section bar strip (loop, off in Play mode), track list with a numbered badge and instrument, and that song's leaderboard.

**Batch 2: score and progress.**
- *Score* (post-song): accuracy ring, stars, XP gained, streak, a timing chart (early/late), the hardest bars with "Practice these bars" (opens Song details with the loop range set), the coach advice panel and leaderboard placement. Actions: Retry, Back to song, Library (lesson results stay on the lesson card, redesigned in batch 3).
- *Profile*: level, XP bar, streak calendar, achievements grid (locked and unlocked), totals and recent runs; the following list moves to Community.
- *Leaderboard* and *coach* panels rebuilt with the kit.
- *2 mockups*: design/studio-stage/2/ (Score, ScoreStates, Profile, ProfileRail), approved 2026-12-21.

**Batch 3: Learn.**
- *Today* tab: the session plan with time per item, Start session, and the streak.
- *Courses* tab: course cards with progress. *Course page*: a lesson path (vertical, current lesson highlighted, locked lessons shown).
- *Lesson / drill cards*: full-screen, one idea per card, with big Continue and Back controls.
- The pre-lesson page becomes a lesson panel on the course page.
- *3 mockups*: design/studio-stage/3/ (LearnToday, LearnCourses, LearnStates, CoursePage, CoursePageRail, Lesson, LessonStates), approved 2026-12-21.

**Batch 4: Create and Community.**
- *Create*: projects list and record/transcribe entry, with the piano roll, record, transcribe and save form restyled onto the kit (no workflow changes).
- *Community*: browse/search shared songs, player profiles, share form, nickname form, friends and leaderboards, with offline and error states.
- Create gets a landing page (record setup, Transcribe audio, Empty roll, My recordings); Transcribe becomes its own page under Create. Community gets Songs, Courses and Players tabs.
- *4 mockups*: design/studio-stage/4/ (Create, CreateRail, CreateEditor, CreateStates, Transcribe, TranscribeStates, Community, CommunityRail, CommunityPlayers, CommunityProfile, CommunityForms, CommunityStates), approved 2026-12-22. Questions and rulings: design/studio-stage/4/QUESTIONS.md.

**Batch 5: Settings and mic calibration.**
- *Settings*: page with an inner left list (General, Appearance, Devices, MIDI, Audio, Piano sound, Song folders, Community, Accessibility, About), each a stack of grouped cards made of kit rows (label, help text, control on the right). Appearance holds the app theme, piano theme and reduce motion. Accessibility holds high contrast, reduce motion and text size (100/115/130%, scaling the type tokens). Changes apply immediately; risky ones (reset, delete) get a confirm dialog.
- *Mic calibration*: full-screen step flow with a live level meter, using the kit.
- *5 mockups*: design/studio-stage/5/ (Settings, SettingsAppearance, SettingsDevices, SettingsRail, SettingsMidi, SettingsAudio, SettingsPianoSound, SettingsFolders, SettingsCommunity, SettingsAccessibility, SettingsAbout, SettingsStates, MicCalibration, MicCalibrationStates), approved 2026-12-22. Questions and rulings: design/studio-stage/5/QUESTIONS.md.

**Batch 6: play view and Free Play adoption.**
- The play HUD moves to the kit and tokens (`play_hud/widgets.rs` removed). Layout, behaviour and #61's interactions stay as they are; only colours, type and widgets change. Check whether window fill can apply to the play view without hurting readability. Free Play gets the same HUD treatment. `ply_scene.rs` is split into playing, free play and score files (behaviour unchanged).
- *6 mockups*: design/studio-stage/6/ (Play, PlayPaused, PlayPractice, PlayLesson, PlayStates, PlayLight, PlayHighContrast, PlayWide, PlayNarrow, FreePlay, FreePlayNarrow), approved 2026-12-22. Questions and rulings: design/studio-stage/6/QUESTIONS.md.

## Process and roles

- **The main session:** specs, mockups, plans, task breakdown, code review of every batch, screenshot review, final say on visual quality.
- **Standard subagents:** implementing kit components, scenes and the screenshot harness. Each gets a self-contained task from the plan, with file paths, the mockup and the token names.
- **Light subagents:** mechanical work: replacing colour and size literals with tokens, renames, moving the old mockups, running `cargo fmt`, `clippy` and `test`, and collecting screenshots.
- Each batch: mockups in `design/studio-stage/<batch>/` (HTML copied from the canvas, plus PNGs from the harness after build), committed with the batch.
- Done for a batch means: builds, `cargo test` and `clippy` clean, no colour or pixel literals left in the touched screens outside tokens, keyboard path works, screenshots match the mockup, reviewed by the main session.

## Decisions made after the builder review (the main session's calls, open to correction)

1. **Batch 0 is split** into three shippable steps:
   - **0a:** theme, fonts, text and layout helpers, and a screenshot-harness spike.
   - **0b:** component kit, focus manager, overlays, and a dev-only **Kit gallery** scene that shows every component in every state. The gallery is what 0b's screenshots and review use.
   - **0c:** shell (sidebar, PageHeader, transitions, Back rules), Home and first-run.

   "Ships working" before any screen uses the kit means: the app runs unchanged, tests and clippy pass, and the gallery renders.
2. **Screenshots: harness first, fallback second.** 0a spikes an offscreen render (egui_kittest/wgpu or similar). If it fails, the fallback is the real app under Xvfb with software GL, captured from the X display, run by a light subagent. Either way, screenshots come from this environment, not from the user.
3. **Old tokens during the migration.** The old `design::colors` names become `const` aliases of the **Dark** theme's values in 0a. The whole app moves to the Studio Stage palette at once (purple becomes amber), while old widgets stay until their batch. Light and High contrast are hidden behind a dev flag until batch 5, and every batch is checked in all three themes before merge.
4. **Window fill is per scene.** A scene opts in to the flexible width once it is migrated. Scenes not yet migrated, and the play view, stay letterboxed at 16:9.
5. **Data the new screens need.** Scoring already has timing (early/late) and accuracy. Progress has active seconds and XP. Two things are missing, and adding them is allowed as "what the screens need to show": **practice seconds per calendar day** (for This week) and **last song plus position** (for Resume). Both go into the existing progress store in 0c, with a migration-safe default. "Hardest bars" comes from the coach analysis if it exposes per-bar errors, otherwise from the run's per-note results, computed at display time.
6. **Navigation.** Home is the history root: Back is hidden there, and finishing or skipping first-run clears the history and lands on Home. Free Play opened from the Library pushes Library, so Back returns there.
7. **Fonts.** Static OFL TTFs from the google/fonts repository on GitHub, with their OFL text in `assets/fonts/`. Tracking uses egui's `TextFormat::extra_letter_spacing`; if that isn't usable through the shim, the tracking is dropped.
8. **Follow system theme** ships only if egui 0.38 exposes the system theme to the app. Otherwise there are three fixed themes.
9. **Play view in Light theme.** The play view stays on dark stage surfaces in Dark and Light (a stage is dark, and the note palette is tuned for it). High contrast uses its own black stage. In light chrome, note colours appear only as tints behind dark ink (song icons, track chips), never as text on light backgrounds.
10. **0c planning rulings** (approved by the user 2026-12-21):
   - The shell applies only to migrated scenes: Home in 0c; first-run is full-screen; legacy scenes keep their header plus a "Home" item.
   - "Use computer keyboard" is deferred to batch 5 (Devices); first-run step 2 shows MIDI devices and "Use microphone" only.
   - No included songs exist yet: first-run step 3 offers "Add folder" and "Skip for now"; the "Use the included songs" default waits until songs are bundled.
   - Practice seconds per day already exist (`streak_days.active_secs`); only the resume record (last song and position) is new storage.
   - The Home device status card links to Settings, since no Devices sub-route exists yet.
   - "Pick your first song" suggests the 3 shortest songs in the library; an empty library shows an "Add a song folder" empty state.
   - Home search opens the Library with the query pre-filled via `ctx.pending_library_query`, which the Library reads once on open.
11. **Batch 1 planning rulings** (the main session's calls, open to the user's correction):
   - "Watch" becomes "Practice": the three mode cards are Learn, Practice and Play, since Watch (autoplay) has no playback implementation.
   - Composer comes from the file name only (`"Composer - Title"`); otherwise the card shows the parent folder name, muted.
   - Source is derived from the path when listing: community songs folder is Downloads, recordings folder is Recordings, anything else is My folders.
   - Hands affect playback (Left or Right picks the matching track, as in lessons); the Hands control is hidden when a song has fewer than two note tracks.
   - The section loop is set before playing, as bars from `BarMap`, and is passed into the play scene; it is disabled in Play mode.
12. **Batch 2 planning rulings** (the main session's calls, open to the user's correction):
   - "View replay" is dropped, since it only restarted the song. The Score actions are Retry, Back to song and Library.
   - The timing chart is built from the run's own notes. At save time, hit timings are binned into 21 bins of 20 ms across ±210 ms, with out-of-range values in the end bins.
   - The following list and activity feed leave Profile. Profile keeps a "Following N →" pill that opens Community, hidden when community is off.
   - Recent runs come from `runs` (schema v10 adds `mode`, `hands` and `speed_pct`). Pre-v10 rows show only the time ago. Lesson and drill runs are excluded, and stars use the same star function as the score.
13. **Batch 3 planning rulings** (the main session's calls, open to the user's correction):
   - Step times are fixed estimates (Warm-up 2, Review 3, New 5 minutes), and the "why" line of each item comes from data the app already has (weak tags, last practiced day, next lesson in the course).
   - The "Done for today" card drops the list of the three items, because the app does not store which lessons made up a session; it shows XP, streak and tomorrow's line.
   - The lesson panel replaces the pre-lesson page: a done lesson selects and shows "Play again", a locked lesson does nothing, and the default selection is the current lesson.
   - The result card's XP pill shows what the progress engine awarded for that card's events, and the "Session k of n done" pill appears only when the card finished the last item of a Today run.
14. **Batch 4 planning rulings** (approved by the user 2026-12-22, with the proposed answers to every question in `design/studio-stage/4/QUESTIONS.md`):
   - A Create project stays a `.mid` in the recordings folder plus its `.edit.ron` sidecar. "My recordings" lists them, read when the scene is built. There is no rename, delete or new storage.
   - A take in progress disables the sidebar until Stop. The editor keeps the sidebar, drops "New", and its piano roll is a dark stage in every theme.
   - The save form, discard prompt, share form, nickname form, recovery code and report become kit dialogs over the current page.
   - Community's Players tab holds the Following list (`/v1/follows`), player search and "From people you follow" (`/v1/feed`). The profile shows follower and following counts, and the counts are not clickable.
   - There is no global leaderboard, and no "My shared items" view or unshare. Only "Can't reach the server" offers Retry. Rows show the API's 1–5 difficulty stars.
15. **Batch 5 planning rulings** (approved by the user 2026-12-22, with the proposed answers to every question in `design/studio-stage/5/QUESTIONS.md`):
   - Settings moves into the shell with ten sections and deep links (`Route::Settings { section }`); the sidebar device card opens Devices. Controls that are fake today (latency, pedal, the Main and Metro sliders, Scan All, Clear Cache, Optimize, the fake scan status, Theme Creator, Save Changes) are dropped, and settings that nothing reads (glow, note labels, guidelines, separate channels) are not drawn.
   - The app theme (Dark, Light, High contrast) is set in Appearance and leaves the dev flag; "Match my computer" follows egui's system theme between Dark and Light. Reduce motion and text size (100, 115, 130 %, scaling the type tokens; not the play view) become settings.
   - "Reset settings" resets `settings.ron` to its defaults but keeps song folders, known devices with their microphone and LUMI settings, sound bank folders and imports, and the share flag.
   - "Use computer keyboard" is a new input (A W S E D F T G Y H U J K play C to C, Z and X shift the octave, fixed velocity, ignored while a text field has focus), off by default, also offered in first-run step 2.
   - MIDI gains the piano range control (88, 76, 61, 49 keys); Audio shows Main volume, Song and Your playing. About lists the bundled `default.sf2` with no credit until the user supplies one.
   - Mic calibration is a full-screen four-step flow (Get ready, Quiet, Timing, Result) with the measurements unchanged; Start is disabled with a warning when the sound output is No output.
16. **Batch 6 planning rulings** (approved by the user 2026-12-22, with the proposed answers to every question in `design/studio-stage/6/QUESTIONS.md`):
   - The HUD keeps #61's layout, behaviour, shortcuts, fade and lesson locks. Its widgets become kit pieces (two new: a Wait/Loop toggle chip and a popover panel), and its colours come from the theme. The subtitle shows composer, mode and hands instead of "MIDI Performance". Device toasts lose the emoji, and reduce motion reaches the play effects.
   - In Light, the play view and Free Play draw with the Dark palette, panels included; High contrast uses its own black stage. Text size scales the HUD only, not the waterfall, keyboard or count-in.
   - The play view and Free Play use window fill (virtual width 1440 to 2560). The HUD's assumed 150 px keyboard is aligned with the real 216 px keyboard.
   - Free Play drops the legacy header and sidebar for the same stage, with a sound pill (previous, bank and preset, next) and a Main volume popover (0–100 %). The play view keeps its 0–200 % song volume.
   - No input chip and no pause on unplug. The waterfall and keyboard rendering do not change, except that the LUMI overlay moves to tokens. Free Play's stage stays empty, and lessons get no goal chip.
   - `ply_scene.rs` is split into the scene trait, playing, score and free play files, with no behaviour change, after tests pin the current behaviour.

## Left to the builder

- The exact Rust shape of `Theme`, the kit API (builder or function style) and the focus manager, as long as one kit serves every screen.
- The icon source (existing bootstrap-icons font or path icons).
- How the screenshot harness renders offscreen.
- Splitting large files further where it helps.
- Fixture data for screenshots.
