# Batch 5: Settings and mic calibration (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its weight (Light or Standard). Implementers never dispatch subagents.

**Goal:** Rebuild Settings and mic calibration on the kit, and make the settings they show real.
- Settings becomes a shell page with ten sections (General, Appearance, Devices, MIDI, Audio, Piano sound, Song folders, Community, Accessibility, About). Its rows are kit rows, and it has confirm dialogs and deep links.
- Mic calibration becomes a full-screen, four-step flow.
- The app theme, Match my computer, reduce motion and text size become saved settings that apply at once.
- "Use computer keyboard" becomes a new input source.

**Architecture:**
- **Config** (`neothesia-core/src/config/`) gains `reduce_motion`, `text_scale`, `follow_system_theme` and `use_computer_keyboard`, plus `reset_settings()` and a test constructor (Task 1).
- **Per-frame UI preferences.** `app.rs` works out the theme, reduce motion and text scale every frame from the config, the environment overrides and egui's `system_theme()`, through one pure function (Task 1).
- **Text scale.** It is one runtime factor read inside `TextStyle::spec()` in neothesia-core, so drawing, measuring and layout all scale together (Task 2). Letterbox scenes (the play view and legacy scenes) always draw at 100 %.
- **Computer keyboard.** A pure mapper (`neothesia/src/computer_keyboard.rs`) turns letter keys into MIDI messages. `app.rs` feeds them through the existing `device_routing::route` as a `DeviceEvent::Midi` from the device id "Computer keyboard" (Task 3).
- **Settings** moves to `neothesia/src/scene/settings/`, with `mod.rs` (state, `SettingsInteraction` handling, events), `data.rs` (pure view models, tested) and a view per group of sections. It is on `SceneLayout::Shell(SidebarItem::Settings)`.
  - The legacy `scene/ply_settings.rs`, `settings/navigation.rs` and `settings/pages/*` drawing are removed.
  - `settings/interaction.rs` (`SettingsInteraction`) stays as the model, minus the dead variants.
  - Logic that lives in the pages today (bank listing, the preset cache, preview, import, LUMI, the mic and community requests) moves into section state structs under `scene/settings/`.
- **Mic calibration** moves to `neothesia/src/scene/mic_calibration/` (`mod.rs`, `data.rs`, `view.rs`) on `SceneLayout::FullFlex`. `neothesia/src/mic_calibration.rs` (the measurement) does not change.
- `render` only draws. Device and output enumeration, bank listing, database counts, file pickers and the browser are called in `new`, `update` or on an event.

**Tech stack:** Rust, the `gfx` shim and the kit, `neothesia-core` config and design tokens, `devices` (DeviceManager, MicStatus), `output_manager`, `sound/` (banks, presets, tone), `community/` (worker, keystore), `webbrowser`.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 5, decision 15).
**Mockups:** `design/studio-stage/5/` (Settings, SettingsAppearance, SettingsDevices, SettingsRail, SettingsMidi, SettingsAudio, SettingsPianoSound, SettingsFolders, SettingsCommunity, SettingsAccessibility, SettingsAbout, SettingsStates, MicCalibration, MicCalibrationStates), with PNGs in `design/studio-stage/5/mockups/`.
**Questions and rulings:** `design/studio-stage/5/QUESTIONS.md`. The user approved every proposed answer (Q1–Q9) and the rulings on 2026-12-22. For Q5, the bundled bank row reads `default.sf2` with no credit link.

## Global Constraints

- Every Global Constraint of the 0b, 0c and batch 1–4 plans still binds:
  - tokens only, no hex or raw colour literals in the touched screens;
  - the `TextStyle` API, nothing smaller than Caption;
  - 44 px minimum hit area, and focus rings;
  - motion tokens, and reduce motion snaps every tween;
  - kit calls only in `render()`;
  - shell layout values, and the Escape order (overlay first, then Back);
  - commit trailers (`Co-authored-by: Copilot App <223556219+Copilot@users.noreply.github.com>`);
  - only public-domain titles and invented nicknames in fixtures;
  - no model or product names of AI assistants in code or docs;
  - tests never touch real user state: no `Context::new()`, no real `song_library.db`, `settings.ron` (never call `Config::new()` or `save()` in a test), keystore, MIDI ports, audio devices or network. Use `Config::for_tests()` (Task 1), temp dirs and plain props.
- Clippy for the neothesia bin stays at or below 178 warnings, with no new ones. `cargo test --workspace` passes.
- **No behaviour changes** beyond the rulings in `QUESTIONS.md` and below. These keep today's semantics:
  - device enabling and game sound;
  - the LUMI settings;
  - mic sensitivity (live while dragging, saved on release);
  - output connection, bank selection, tone, preview and import;
  - the community requests;
  - Run setup again;
  - the calibration measurement (`mic_calibration.rs`).

  Existing logic tests must keep passing unchanged, unless they test code this plan deletes. If one has to change, say why in the commit.
- Copy is taken from the mockups. Where the code has a string the mockup does not show (error and status messages), keep the code's string.
- Every setting applies at once. Config changes call `ctx.config.save()` in the same handler, except the mic sensitivity drag, which saves on release as today.
- Destructive actions use `Overlays::open_confirm` with Cancel as the default:
  - reset settings;
  - remove a song folder;
  - remove an imported bank;
  - forget the account;
  - delete the account.
- `Config::for_tests()` and `TextStyle` scaling must not change any existing test's numbers: every test runs at the default scale of 100.

## Rulings made while planning (open to the user's correction)

1. **Theme resolution each frame.**
   - The chosen theme is `config.ui_theme()` (`"dark"`, `"light"` or `"high_contrast"`).
   - `SONICTHESIA_THEME` read at start overrides it for the session, without being saved.
   - When `follow_system_theme` is on and the chosen theme is not High contrast, egui's `system_theme()` picks Dark or Light. When egui reports none, the chosen theme is used.
   - `SONICTHESIA_DEV_THEMES` is removed: Light and High contrast are ordinary choices now.
2. **Reduce motion** is on when `config.reduce_motion()` is on, or when `SONICTHESIA_REDUCE_MOTION=1` was set at start.
3. **Text scale** is one of 100, 115 or 130; any other stored value reads as 100.
   - It applies to `Shell` and `FullFlex` scenes. `Letterbox` scenes (the play view, Free Play and legacy scenes) always draw at 100 so the play HUD is unchanged.
   - Text scale scales size and line height together. Layouts that read `spec().line_height` grow. Fixed-height rows keep their height, so their text must still fit (Task 11).
4. **High contrast toggle** (Accessibility).
   - On sets the theme to High contrast and remembers, in the scene, the theme it replaced.
   - Off restores that theme, or Dark if none is remembered (for example after a restart).
   - Appearance and Accessibility show the same state.
5. **Reset settings** calls `Config::reset_settings()`. It rebuilds the defaults and keeps:
   - `song_library.song_directories`;
   - `devices.known_devices` (with their `mic` and `lumi` settings);
   - `synth.soundfont_folders`;
   - `share_scores`;
   - `setup_completed`;
   - `history`;
   - `community_server`.

   After a reset, the handler reconnects the output (`output_manager.connect` for the default "Buildin Synth"), applies the gains and tone (`sync_from_config`), and saves. Imported bank files are untouched; the bank selection returns to the bundled bank.
6. **Deep links.**
   - `Context` gains `settings_section: SettingsSection` (default General), the last section shown in this session.
   - New event: `NeothesiaEvent::ShowSettingsSection(SettingsSection)` sets it, then opens `Route::Settings`. `ShowSettings` opens the remembered section.
   - The sidebar device card fires `ShowSettingsSection(Devices)`, and so does Create's "Open Settings".
   - The General "At a glance" rows switch section inside the scene.
7. **Escape in Settings**, in this order:
   - the open dialog or select;
   - the LUMI options sub-view (back to Devices);
   - Back.

   Back still goes through `ResumeFromSettings`, so a paused song resumes, as today. The global shell rule supplies the overlay step, and the scene handles the sub-view through a claimed key or `on_escape`, whichever the shell offers. Do not handle Escape twice.
8. **Enumeration.**
   - The microphone inputs (`microphone_inputs()`) and the outputs (`output_manager.outputs()`) are read when the scene is built and when Devices or MIDI is selected. They are never read in `render`.
   - The device list (`midi_input.devices()`), the mic status and the mic level are read in `update`.
   - Bank listing (`list_banks`) runs in `update` when the list needs a refresh, never in `render`.
   - The song count runs on build, in `on_library_updated`, and when a scan finishes.
9. **Song folders.** Add (the existing `rfd` picker) and Remove (after the confirm) both save and then call `ctx.rescan_library()`. The scan card shows `ScanProgress` as "{done} of {total} files · {folder}" with a progress bar, and "Scan now" is disabled while a scan runs.
10. **Computer keyboard.**
    - The keys are A W S E D F T G Y H U J K for MIDI 60–72, at a fixed velocity of 100. Z moves the octave down and X moves it up, within −3..=+3.
    - Keys are ignored while a text field has focus (`focus::text_focused()`) or while Command or Ctrl is held.
    - All held notes are released when the setting turns off, when a text field takes focus, and on an octave change (the NoteOff uses the note that was sent).
    - While the setting is on, the piano letters are consumed before scenes read keys, so `is_key_pressed` returns false for W, T, Z and the other piano letters. Their single-letter shortcuts do not fire while it is on.
    - The device id is "Computer keyboard". It routes like a MIDI keyboard with game sound on.
    - It does not appear in the Keyboards list. It has its own card.
11. **First-run step 2** gets a "Use computer keyboard" card under "Use microphone", in the same style ("Play with the letter keys" or "On · A to K play C to C").
12. **Mic calibration flow.**
    - Get ready (Start) → Quiet → Timing → Result. `Calibration::new(now)` is created on Start, not on open.
    - Start is disabled, with the "You won't hear the clicks" card, when the current output is "No Output".
    - While the mic is `Starting`, the page shows "Starting the microphone…", and Get ready appears when it runs.
    - `Unavailable(reason)` shows "Microphone unavailable", the reason, and "Back to Devices" (Back).
    - Cancel and Escape go Back without saving. Retry restarts from Quiet. Accept saves as today, then goes Back.
13. **About.** The "View licence" links open `https://www.gnu.org/licenses/gpl-3.0.html` and `https://openfontlicense.org`, and "Open in browser" opens `https://github.com/cazzoo/Sonicthesia`. All three call `webbrowser::open` from `update`. On failure they show the toast "Could not open your browser". The settings file row shows `utils::resources::settings_ron()` with the home directory shown as `~`.
14. **Piano range presets:**

    | Keys | Range | MIDI notes |
    |---|---|---|
    | 88 | A0–C8 | 21..=108 |
    | 76 | E1–G7 | 28..=103 |
    | 61 | C2–C7 | 36..=96 |
    | 49 | C2–C6 | 36..=84 |

    Any other stored range shows "Custom: {low}–{high}" with no segment selected.
15. **"Buildin Synth"** is displayed as "Built-in synth" everywhere in Settings. The stored string does not change.

## Review Focus

1. **Theme changes everywhere at once.**
   - Picking Light, High contrast or Dark in Appearance recolours the whole app on the next frame, the sidebar included.
   - Match my computer follows a system change while the app runs.
   - `SONICTHESIA_THEME` still wins at start.
   - Turning High contrast off in Accessibility restores the earlier theme.
2. **Stuck or ghost notes from the computer keyboard.**
   - Typing a recovery code or a Library search never plays notes.
   - Holding a key and then clicking into a text field, turning the setting off, or pressing Z or X sends a NoteOff for the note that was sounding.
   - ⌘Z in Create still undoes.
3. **130 % text.**
   - No text overflows its rect or overlaps a neighbour on Home, Library, Song details, Learn Today, Profile, Create, Community or Settings at 1920 and 1440.
   - The play view and Free Play are unchanged.
   - Every existing layout test still passes at 100.
4. **Reset settings.** It keeps folders, devices, mic and LUMI settings, bank folders, the share flag and `setup_completed`, so first-run does not reappear. Theme, text size, reduce motion, gains, range and output return to their defaults and take effect immediately.
5. **The Escape order in Settings**: dialog or select, then LUMI options, then Back with the paused song resumed. In mic calibration, Escape cancels without saving at every step.
6. **No I/O in `render`.** Opening Settings, switching sections and drawing 600 frames calls `microphone_inputs()`, `outputs()` and `list_banks` only on build or on a section change.
7. **1440 px wide.** The rail layout matches SettingsRail: a 232 px list and one column for Piano sound.

---

### Task 1 (Standard): config fields, reset, per-frame UI preferences

**Files:**
- `neothesia-core/src/config/model.rs`, `neothesia-core/src/config/mod.rs` (tests in its existing test module).
- `neothesia/src/ui/theme.rs`, `neothesia/src/context.rs`, `neothesia/src/app.rs`.
- `design/STUDIO_STAGE.md` ("Dev gallery and environment variables": remove `SONICTHESIA_DEV_THEMES`).

**Interfaces:**
- `Model` gains, each with `#[serde(default)]` (or `default = "fn"`) and a line in `impl Default for Model`, and the `Config` gets the same fields, wired through `from_config` and `build()`:
  - `reduce_motion: bool` (false);
  - `text_scale: u16` (100);
  - `follow_system_theme: bool` (false);
  - `use_computer_keyboard: bool` (false).
- `Config` accessors:
  - `reduce_motion() -> bool` and `set_reduce_motion(bool)`;
  - `text_scale() -> u16`, which returns 100 unless the stored value is 100, 115 or 130;
  - `set_text_scale(u16)`;
  - `follow_system_theme() -> bool` and `set_follow_system_theme(bool)`;
  - `use_computer_keyboard() -> bool` and `set_use_computer_keyboard(bool)`.
- `pub fn reset_settings(&mut self)` implements ruling 5.
- `pub fn for_tests() -> Self` builds `Model::default().build()`. Its doc comment says it never reads or writes `settings.ron`.
- `ui/theme.rs`:
  - `pub fn resolve_theme(config_value: &str, env_value: Option<&str>) -> ThemeKind`. The dev flag is removed; an env value that parses still wins.
  - `pub struct UiPrefs { pub theme: ThemeKind, pub follow_system: bool, pub reduce_motion: bool, pub text_scale: u16 }`
  - `pub struct FramePrefs { pub theme: ThemeKind, pub reduce_motion: bool, pub text_scale: u16 }`
  - `pub fn frame_prefs(p: &UiPrefs, system: Option<egui::Theme>, layout: SceneLayout) -> FramePrefs`. It follows rulings 1–3: High contrast ignores the system, and `Letterbox` forces scale 100.
- `Context` gains:
  - `theme_env: Option<ThemeKind>` and `reduce_motion_env: bool`, both read once in `Context::new` from the env vars;
  - `settings_section: crate::scene::settings::SettingsSection` (General). This field lands with Task 5; until then leave it out.
- `app.rs` (`EguiApp::ui`, before `self.frame`) builds `UiPrefs` from the config and the env fields, calls `frame_prefs` with `ctx.system_theme()` and the current scene's `layout()`, then applies the result:
  - `set_theme_kind`;
  - `set_reduce_motion`;
  - `neothesia_core::design::studio::set_text_scale`, once Task 2 lands. Leave a `// Task 2` call site until then, or add it in Task 2.

- [ ] Write failing tests:
  - neothesia-core:
    - an old settings file without the new fields loads with the defaults;
    - a `text_scale` of 120 reads as 100, and 115 and 130 read back;
    - `reset_settings` keeps every field in ruling 5 and resets `ui_theme`, `text_scale`, `reduce_motion`, `audio_gain`, the piano range and `output`.
  - neothesia, `theme.rs`:
    - `resolve_theme("light", None)` is Light without any flag;
    - env wins;
    - `frame_prefs` returns High contrast when the system is Dark and HC is chosen;
    - it returns Light when following and the system is Light;
    - it returns the chosen theme when following and the system is `None`;
    - it gives scale 100 for `Letterbox` and 130 for `Shell(..)`;
    - reduce motion is true when either source is on.
- [ ] Implement until green. Update the `resolve_theme` callers and its existing tests (the dev flag goes, ruling 1).
- [ ] Commit `config: theme, motion, text size and keyboard settings; per-frame UI prefs`.

### Task 2 (Standard): text scale in the type tokens

**Files:** `neothesia-core/src/design/studio.rs` (and its tests).

**Interfaces:**
- `pub fn set_text_scale(pct: u16)` stores the scale in an `AtomicU16`, clamped to 100, 115 or 130, else 100.
- `pub fn text_scale() -> f32` gives 1.0, 1.15 or 1.3. A thread-local override wins.
- `pub fn with_text_scale<R>(pct: u16, f: impl FnOnce() -> R) -> R` sets a thread-local override. It is not `cfg(test)`, because tests in the neothesia crate use it, like `with_theme`.
- `TextStyle::spec()` multiplies `size` and `line_height` by `text_scale()`. `TextStyle::base_spec()` returns today's unscaled values.

- [ ] Write failing tests:
  - at the default scale, every style's `spec()` equals `base_spec()`;
  - `with_text_scale(130, ..)` gives Body 26.0 / 36.4 and Caption 20.8 / 26.0;
  - `set_text_scale(120)` reads back 1.0;
  - the override does not leak out of the closure.
- [ ] Implement until green, and wire the `app.rs` call from Task 1.
- [ ] Run `cargo test --workspace` once here: every existing layout test must still pass at 100.
- [ ] Commit `design: runtime text scale for the type tokens`.

### Task 3 (Standard): computer keyboard input

**Files:**
- Create `neothesia/src/computer_keyboard.rs` (declared in `main.rs` or `lib.rs`), with its tests.
- `neothesia/src/gfx/input.rs` gains piano-key tracking and consumption.
- `neothesia/src/app.rs` feeds the notes into routing.
- `neothesia/src/scene/first_run/{view.rs,mod.rs,steps.rs}` gets the card (ruling 11).

**Interfaces:**
- `pub const COMPUTER_KEYBOARD_ID: &str = "Computer keyboard";`
- `pub fn key_note(key: egui::Key, octave: i8) -> Option<u8>`: A=60, W=61, S=62, E=63, D=64, F=65, T=66, G=67, Y=68, H=69, U=70, J=71, K=72, plus `12 * octave`, clamped to 0..=127.
- `pub struct ComputerKeyboard { octave: i8, held: Vec<(egui::Key, u8)> }`, with `Default`.
- `pub fn frame(&mut self, pressed: &[egui::Key], released: &[egui::Key], blocked: bool, enabled: bool) -> Vec<midly::MidiMessage>`
  - NoteOn has velocity 100; NoteOff has velocity 0.
  - `blocked` means a text field has focus or Command or Ctrl is down. Disabled or blocked releases everything held and emits nothing new.
  - Z and X change the octave within −3..=3. They first release the held notes, with the note numbers that were sent.
- `gfx/input.rs`:
  - `pub fn piano_keys(consume: bool) -> (Vec<egui::Key>, Vec<egui::Key>)` returns the piano letters and Z and X pressed and released this frame. Releases come from the `keys_down` diff.
  - When `consume` is true, it removes them from the frame's pressed set, so `is_key_pressed` no longer sees them.
  - It is called once per frame in `app.rs`, before the scene's `update`.
- `app.rs`:
  - When `config.use_computer_keyboard()` is on, or the keyboard still holds notes, it turns each message into `DeviceEvent::Midi { device: DeviceId(COMPUTER_KEYBOARD_ID.into()), channel: 0, message, at: Instant::now() }`.
  - It runs that through the same `device_routing::route` and dispatch as `midi_input.poll()` events, right after them.
- First-run:
  - `Action::ToggleComputerKeyboard` and `ViewModel.keyboard_on: bool`;
  - the card under the mic card. Toggling sets the config and saves.

- [ ] Write failing tests:
  - `key_note` for A, K and an unmapped key;
  - octave clamping at ±3;
  - press then release gives NoteOn then NoteOff of the same note;
  - pressing X while holding A gives NoteOff 60 before any later NoteOn 72;
  - `blocked` and `enabled = false` release held notes and emit no NoteOn;
  - `piano_keys(true)` hides W from `is_key_pressed(KeyCode::W)` in the same frame;
  - with Command down, nothing is played (the caller passes `blocked`);
  - the first-run toggle flips `ViewModel.keyboard_on`.
- [ ] Implement until green.
- [ ] Commit `input: play notes with the computer keyboard`.

### Task 4 (Standard): kit additions

**Files:**
- `ui/kit/display.rs` (or a new `ui/kit/settings_row.rs`), `ui/kit/icon.rs`, `ui/kit/mod.rs` and `ui/kit/gallery.rs`.
- `design/STUDIO_STAGE.md` kit index rows, in the same commit. Also close the batch 2 gap there: `progress_ring_with`, `icon_pill`, `bar_series` and `tone_fill`, and the Retry, Flame and Lightbulb icons.

**Interfaces:**
- `pub struct SettingRow<'a> { pub title: &'a str, pub help: Option<&'a str>, pub leading: Option<Icon>, pub control_w: f32, pub first: bool, pub enabled: bool }`
- `pub fn setting_row_height(props: &SettingRow, w: f32) -> f32` measures the wrapped help at `Small`. The minimum is 72, with 16 px padding above and below.
- `pub fn setting_row(id: WidgetId, rect: Rect, props: &SettingRow) -> Rect`
  - It draws the `border` hairline at the top unless `first`, the optional 48 px `accent_soft` icon box, the `BodyStrong` title, and the wrapped `Small` help in `text_muted`.
  - It returns the control rect: right-aligned, `control_w` wide, vertically centred.
  - Disabled draws at 40 %.
- `pub fn settings_card(rect: Rect, overline: &str) -> Rect` is a card with the overline, padding 20 / 28 / 12 as in the boards. It returns the content rect. Reuse `card_section` if its padding can match.
- `pub fn choice_tile(id: WidgetId, rect: Rect, label: &str, tag: Option<&str>, selected: bool, paint_preview: impl FnOnce(Rect)) -> Response`
  - It is a radio tile: a 2 px `accent` border and a check badge when selected, a 1 px `border` otherwise, with a focus ring.
  - It is used for the app theme and piano theme tiles.
- `pub fn step_strip(rect: Rect, current: usize, total: usize)` draws the segment strip: lit up to and including `current`.
- New `Icon` variants: Mic, Palette, Plug, Speaker, SpeakerOff, Accessibility, TextSize, Motion, Headphones, Monitor, Logout, External, Upload, Contrast. Draw them in the existing 24-grid, 2 px stroke style, from the board SVGs.

- [ ] Write failing tests:
  - `setting_row_height` grows with long help and is at least 72;
  - the control rect is right-aligned and centred;
  - `choice_tile` reports a click and draws the check only when selected;
  - `step_strip` lights `current + 1` segments;
  - each new icon draws without panic.
- [ ] Implement until green. Add each one to the gallery and the kit index.
- [ ] Commit `kit: setting rows, choice tiles, step strip, settings icons`.

### Task 5 (Standard): Settings scene shell, sections and deep links

**Files:**
- Create `neothesia/src/scene/settings/{mod.rs,data.rs,view.rs}`.
- Modify `scene/mod.rs`, `app.rs`, `common.rs`, `nav.rs` (if `Route::Settings` construction moves) and `context.rs` (`settings_section`).
- Modify `ui/shell/{mod.rs,sidebar.rs}` and `scene/create/{mod.rs,view.rs}`.
- Delete `scene/ply_settings.rs` and `settings/navigation.rs` once the new scene is wired. Keep `settings/interaction.rs`; the pages go in later tasks as each section is ported. Until a section is ported, its body shows nothing.

**Interfaces:**
- `pub enum SettingsSection { General, Appearance, Devices, Midi, Audio, PianoSound, SongFolders, Community, Accessibility, About }`
  - `ALL: [Self; 10]` in that order.
  - `label()` gives "General", "Appearance", "Devices", "MIDI", "Audio", "Piano sound", "Song folders", "Community", "Accessibility" or "About".
  - `icon()` gives Settings, Palette, Keys, Plug, Speaker, Music, Folder, Community, Accessibility or Info.
- `NeothesiaEvent::ShowSettingsSection(SettingsSection)`, per ruling 6. In `destination()` it maps like `ShowSettings`.
- `shell::sidebar(..)` returns `Option<SidebarHit>`, where `pub enum SidebarHit { Item(SidebarItem), DeviceCard }`. `app.rs` maps `DeviceCard` to `ShowSettingsSection(Devices)`. Update `device_card_click_opens_settings` to expect `DeviceCard`.
- `pub struct SettingsScene`. `new(ctx: &mut Context) -> Self` reads the enumerations of ruling 8. `layout()` returns `Shell(SidebarItem::Settings)`.
- `render` draws:
  - `page_header` "Settings", "Changes apply right away.";
  - the inner list: a card 280 wide (232 when `shell.rail`) of `nav_item`s;
  - the section title (H2) and description;
  - the section body in a `scroll_area`. Most sections are one column up to 1080 wide; the scroll resets on a section change.
- `update` turns the view's `Vec<SettingsInteraction>` into handler calls, moved from `ply_settings.rs`. The dead variants are removed: `VerticalGuidelinesToggled`, `HorizontalGuidelinesToggled`, `GlowToggled`, `NoteLabelsToggled`, `SeparateChannelsToggled`, `SaveChanges`, `OpenPopup` and `ThemeSelected` (replaced in Task 6). The config setters stay.
- Escape follows ruling 7. Back emits `ResumeFromSettings`.
- `data.rs` has `pub fn section_description(s: SettingsSection) -> &'static str`, with the copy from the boards.

- [ ] Write failing tests:
  - `ALL` order and labels;
  - `ShowSettingsSection(Devices)` sets `settings_section`. Test the pure mapping function in `app.rs`, as the existing routing tests do;
  - a device-card click returns `SidebarHit::DeviceCard`;
  - a GPU-free draw at 1920 and 1440 in every theme draws the list and does not panic;
  - clicking "Audio" in the list selects it;
  - Create's Open Settings returns `ShowSettingsSection(Devices)`.
- [ ] Implement until green.
- [ ] Commit `settings: shell page, sections and deep links`.

### Task 6 (Standard): General, Appearance, Accessibility, About

**Files:** `scene/settings/{general.rs,appearance.rs,about.rs}` (view and section state), `data.rs` and `mod.rs`. Delete `settings/pages/{general.rs,themes.rs}`.

**Interfaces:**
- `SettingsInteraction` gains:
  - `UiThemeSelected(ThemeKind)`, `FollowSystemTheme(bool)`, `HighContrast(bool)` (ruling 4);
  - `ReduceMotion(bool)`, `TextScale(u16)`;
  - `PianoThemeSelected(String)`;
  - `OpenUrl(&'static str)` (ruling 13);
  - `ShowSection(SettingsSection)`;
  - `ResetSettings`, sent after the confirm.
- `data.rs`:
  - `pub struct GlanceRow { pub section: SettingsSection, pub icon: Icon, pub title: &'static str, pub value: String }`
  - `pub fn glance_rows(device: &DeviceStatus, output: Option<&str>, bank: Option<&str>, theme: ThemeKind, piano_theme: &str, folders: usize, songs: Option<usize>) -> Vec<GlanceRow>`
    - Keyboard reads "{name} · connected" or "No keyboard".
    - Sound reads "Built-in synth · {bank}", or the output name.
    - Theme reads "{Dark|Light|High contrast} · piano theme {name}".
    - Song folders reads "{n} folders · {m} songs" ("1 folder").
  - `pub const PIANO_THEMES: [&str; 5] = ["Classic", "Modern", "Rainbow", "Neon", "Pastel"];`
  - `pub fn piano_theme_index(name: &str) -> Option<usize>` maps the aliases "sonic_obsidian", "classic_light", "dark_pro" and "high_contrast" to their theme, using the `get_theme` map in `render/ply/piano_keyboard.rs`.
  - `pub fn text_scale_index(pct: u16) -> usize` gives 0, 1 or 2.
  - `pub fn home_relative(path: &Path, home: Option<&Path>) -> String`
- Appearance:
  - The app theme uses three `choice_tile`s whose previews are painted from each `ThemeKind`'s palette (`palette()`), not literals.
  - Then the Match my computer `toggle`, the five piano theme tiles (keys and notes painted from `KeyboardTheme::get_theme(name)` colours, Modern tagged "Default"), and the Reduce motion toggle.
- Accessibility: the High contrast toggle, the Text size `segmented` (100 %, 115 %, 130 %) with the preview box ("Für Elise", "Ludwig van Beethoven · 2:55 · Learn, both hands", drawn at the chosen scale with `with_text_scale`), the Reduce motion toggle, and the keyboard note.
- General: the glance rows (a click sends `ShowSection`), Run setup again (`ShowFirstRun`), and "Reset settings…", which opens the confirm "Reset all settings?" with Reset in danger. Then ruling 5.
- About: the hero (`logo`, version from `env!("CARGO_PKG_VERSION")`), the licence rows (the `default.sf2` row has no link), the project page, and the settings file path.

- [ ] Write failing tests:
  - `glance_rows` copy for connected and no keyboard, Built-in synth and MIDI out, and singular folders;
  - `piano_theme_index` for every alias and for an unknown name;
  - `text_scale_index`;
  - `home_relative`;
  - handlers, through a pure `apply(&mut Config, &SettingsInteraction)` helper over `Config::for_tests()`, never `save`: UiThemeSelected stores "light", HighContrast on then off restores the earlier theme, TextScale stores 130, ResetSettings keeps the folders;
  - a GPU-free draw of each of the four sections in every theme;
  - clicking "Reset settings…" opens a confirm, and Cancel changes nothing.
- [ ] Snapshots (`SETTINGS_PNG_DIR`, ignored `write_settings_pngs` in `scene/settings/view.rs`, written into `design/studio-stage/5/`): `settings-general-dark.png`, `settings-appearance-light.png`, `settings-accessibility-high_contrast.png`, `settings-about-light.png`, `settings-reset-confirm-dark.png`.
- [ ] Commit `settings: general, appearance, accessibility and about`.

### Task 7 (Standard): Devices, MIDI, Audio

**Files:** `scene/settings/{devices.rs,midi.rs,audio.rs}`, `data.rs` and `mod.rs`. Delete `settings/pages/{devices.rs,midi.rs,audio.rs}`. Move the pure helpers they own and their tests (`next_mic_input` (replaced by a select), `meter_fraction` and the row sorting) to `data.rs`.

**Interfaces:**
- `data.rs`:
  - `pub struct DeviceRowView { pub id: DeviceId, pub name: String, pub kind: String, pub caps: Vec<&'static str>, pub connected: bool, pub enabled: bool, pub game_sound: Option<bool>, pub lumi: bool }`
    - `pub fn device_rows(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> Vec<DeviceRowView>`
    - The rows exclude the microphone and put connected rows first, keeping today's order otherwise.
    - `caps` holds "Lights" and "Pressure".
    - `kind` is "USB MIDI" or "Bluetooth MIDI" when the backend tells, else "MIDI".
  - `pub fn meter_level(db: f32) -> f32` maps −60..0 dB to 0..1.
  - `pub fn calibration_label(mic: &MicSettingsV1) -> String` gives "Delay {n} ms · noise {n} dB" or "Not calibrated".
  - `pub fn output_label(name: &str) -> String` (ruling 15).
  - `pub fn range_preset(range: RangeInclusive<u8>) -> Option<usize>` and `pub const RANGE_PRESETS: [(u8, u8, &str); 4]` (ruling 14).
  - `pub fn range_caption(range) -> String` gives "A0 to C8 · 88 keys" or "Custom: E1–G7".
- `SettingsInteraction` gains:
  - `PianoRangeChanged(u8, u8)`, which replaces the start and end variants;
  - `KeyboardGainChanged(f32)`;
  - `UseComputerKeyboard(bool)`;
  - `ShowLumiOptions(Option<DeviceId>)`.
- Devices:
  - Keyboards card: rows with the status chip and caps chips, the "Game sound" toggle (when `Some`), the "Use" toggle, and "Options ›" for an enabled LUMI.
  - The LUMI options sub-view has the today fields and option names, a Back arrow, and Escape (ruling 7).
  - The Computer keyboard card shows the key caps (`kbd`).
  - The Microphone card:
    - Use the microphone;
    - Input, a `select` over "System default" plus the inputs;
    - Level, `level_meter` with the dB text;
    - Sensitivity, −12..+12 dB, step 1. It applies live and saves on release, as today;
    - Calibration, with the label chip and "Calibrate…", disabled unless the status is `Running`.
  - Unavailable and Starting show as in SettingsStates.
  - With no keyboards, the card shows the `empty_state` "No keyboards found".
- MIDI: Sound output (a `select`, output labels), Key pressure (toggle and two sliders), Piano range (`segmented` "88", "76", "61", "49" plus the caption).
- Audio: Main volume (`audio_gain`), Song (`playback_gain`), Your playing (`keyboard_gain`, applied through `output_manager.set_keyboard_gain` as `context.rs` does), and the System default output note.
  - With a MIDI output, the info banner shows and the three sliders are disabled.
  - The legacy duplicate "MIDI" and "Synth" sliders and the fake ones are gone.

- [ ] Write failing tests:
  - `device_rows` order and that the mic is excluded;
  - `meter_level` at −60, −30 and 0 dB;
  - `calibration_label` both ways;
  - `output_label("Buildin Synth")` gives "Built-in synth";
  - `range_preset` for all four and a custom range;
  - `range_caption`;
  - a GPU-free draw of each section (with devices, with none, LUMI options) at 1920 and 1440 in every theme;
  - the Use toggle emits `DeviceSettingsChanged`;
  - selecting the 61 segment emits `PianoRangeChanged(36, 96)`;
  - Calibrate is disabled when the mic is not running;
  - Escape in LUMI options returns to Devices without leaving the page.
- [ ] Snapshots: `settings-devices-dark.png`, `settings-devices-rail-light.png` (1440, scrolled to the microphone card if the harness allows, otherwise top), `settings-midi-light.png`, `settings-audio-dark.png`, `settings-no-keyboards-dark.png`.
- [ ] Commit `settings: devices, midi and audio on the kit`.

### Task 8 (Standard): Piano sound

**Files:** `scene/settings/piano_sound.rs` (section state plus view), `data.rs` and `mod.rs`. Delete `settings/pages/piano_sound.rs` once its logic has moved: `PresetCache`, `BankStatus`, the source tags, the notices and their tests.

**Interfaces:**
- Section state keeps `banks`, `needs_refresh`, `cache: PresetCache`, `highlighted`, `preset_scroll`, `status`, `can_preview`, `previewing`, `importing` and `notice`. `refresh(&Config)` runs from `update` when `needs_refresh` is set (ruling 8).
- The layout follows SettingsPianoSound:
  - At widths of 1600 and up it has two columns: Sound bank and Bank folders on the left, Instrument and Tone on the right. Below 1600 it is one column.
  - Bank rows have a radio, the name, a Bundled, Imported or Folder chip, and Missing or Unreadable rows in danger with today's text. Remove on imported rows opens the confirm "Remove {name}?" with Remove in danger.
  - "Import…" reads "Importing…" while it runs. Bank folders has Add folder and Remove.
  - Instrument: the preset rows with a check on the selection, "Show all instruments", the footer "{a}–{b} of {n}", and today's messages.
  - Tone:
    - Preview, disabled with today's status text when it is unavailable;
    - Room, a `segmented` of Dry, Small room and Hall;
    - Touch, a `segmented` of Soft, Normal, Hard and Fixed;
    - Tuning, a slider of 430–450 shown as "{n} Hz" with the help "A4 pitch";
    - Volume, a slider of −12..+6 dB shown as "{+x.x} dB" with the help "Trim for this bank".
- The "SoundFont Libraries" duplicate is not ported (QUESTIONS ruling 14).

- [ ] Write failing tests:
  - the existing piano_sound logic tests, moved and passing;
  - `refresh` is not called from `render`: render with `needs_refresh` set and assert the bank list is unchanged;
  - a Remove click opens a confirm, and Remove emits `PianoSoundRemove(path)`;
  - Room and Touch emit `PianoSoundTone` with the right value;
  - a GPU-free draw at 1920 (two columns) and 1440 (one column).
- [ ] Snapshot: `settings-piano-sound-dark.png`.
- [ ] Commit `settings: piano sound on the kit`.

### Task 9 (Standard): Song folders and Community

**Files:** `scene/settings/{folders.rs,community.rs}`, `data.rs` and `mod.rs`. Delete `settings/pages/{folders.rs,community.rs}`. If `ui::components::TextField` has no callers left, delete it, and remove the carry-forward line that keeps it.

**Interfaces:**
- `data.rs`:
  - `pub struct FolderRowView { pub name: String, pub path: String }` from a `PathBuf`. The name is the last component and the path uses `home_relative`.
  - `pub enum ScanView { Idle { songs: Option<usize> }, Running { done: usize, total: usize, folder: String } }` and `pub fn scan_view(progress: Option<&ScanProgress>, running: bool, songs: Option<usize>) -> ScanView`
  - The Idle title is "{n} songs in your library" ("1 song").
- Song folders: Your folders (rows, Add folder, Remove → confirm "Remove “{name}”?" with the body from the board), Also in your library (from `community::scan_directories` minus the configured folders, labelled Community downloads and My recordings), and Library scan (ruling 9).
- Community: today's requests and messages on the kit:
  - the Account row (`nickname_avatar` and the "Transcription: {n} min" chip once known);
  - Share my scores;
  - Recovery code (Show code / Hide code, with the code in a raised box);
  - Restore from a code (kit `text_field`, max 60, the placeholder "Recovery code", Enter or Restore);
  - Forget… and Delete account… through confirms;
  - the local server line, and the "Community isn't available in this build" empty state.

- [ ] Write failing tests:
  - `FolderRowView` from a path under home;
  - `scan_view` both ways and the singular;
  - a Remove click opens a confirm, Cancel keeps the folder, and Remove emits `RemoveSongDirectory(i)`;
  - typing in the restore field with the computer keyboard on plays nothing (`text_focused` is true while it is focused);
  - Forget opens a confirm and does not send `Request::Forget` until it is confirmed;
  - a GPU-free draw of both sections in every theme, including Unavailable.
- [ ] Snapshots: `settings-folders-light.png`, `settings-folders-scanning-dark.png` and `settings-community-dark.png`.
- [ ] Commit `settings: song folders and community on the kit`.

### Task 10 (Standard): Mic calibration on the kit

**Files:** create `scene/mic_calibration/{mod.rs,data.rs,view.rs}`, replacing `scene/mic_calibration_scene.rs`. `mic_calibration.rs` does not change.

**Interfaces:**
- `data.rs`:
  - `pub enum CalStep { GetReady { audible: bool }, Starting, Unavailable(String), Quiet { elapsed: f64 }, Timing { fired: usize }, Result(CalibrationResult) }`
  - `pub fn cal_step(status: &MicStatus, calibration: Option<&Calibration>, now: f64, audible: bool) -> CalStep`
    - `Off` or `Starting` with no calibration gives `Starting`, and `Unavailable(r)` gives `Unavailable(r)`.
    - A running mic with no calibration gives `GetReady`.
    - Otherwise it follows the `Phase`.
  - `pub fn clicks_audible(output: Option<&str>) -> bool` is false only for "No Output".
  - `pub fn step_index(step: &CalStep) -> Option<usize>` gives 0–3 for the strip, and None for Starting and Unavailable.
- The scene's `layout()` is `FullFlex`.
  - Top bar: Cancel, the title "Calibrate microphone", the caption "Settings · Devices · {input}", and the `step_strip` with "Step {k} of 4 · {name}".
  - Each step uses the board copy. The timing step has the beat row (warm-up beats 1–2), "{fired} / 8", Find C4 (keys with C4 lit; reuse `kit::key_stripes` if it fits, otherwise add a `keys_highlight` kit helper with a test), and the Microphone card with `level_meter`.
  - The result shows Delay and Room noise. The failures keep `failure_message()` as the title.
- Start creates `Calibration::new(now)`; the clicks, onsets and accept logic move unchanged from the old scene. Escape and Cancel give Back without saving; Retry restarts from Quiet; Accept saves as today, then Back.

- [ ] Write failing tests:
  - every `cal_step` branch;
  - `clicks_audible("No Output")` is false and "Buildin Synth" is true;
  - `step_index`;
  - Start is disabled when the clicks are not audible;
  - Escape on every step emits Back and does not call accept. Test through a pure `on_escape(&mut State) -> Option<NeothesiaEvent>`;
  - a GPU-free draw of each step at 1920 and 1440 in every theme.
- [ ] Snapshots (`MIC_PNG_DIR`, ignored `write_mic_pngs`): `mic-timing-dark.png`, `mic-get-ready-light.png`, `mic-result-light.png`, `mic-no-output-light.png` and `mic-unavailable-light.png`.
- [ ] Commit `mic calibration: full-screen step flow on the kit`.

### Task 11 (Standard): 130 % text sweep of the earlier screens

**Files:** the view files of the shell and full-screen scenes where text clips at 130 %, plus one ignored test `write_text_scale_pngs` (`TEXT_SCALE_PNG_DIR`). Put the test next to the existing writers, in whichever file can reach their fixtures.

- [ ] Render each of these at 130 % (`with_text_scale(130, ..)`) at 1920 and 1440, reusing each scene's existing PNG fixture: Home, Library (grid and list), Song details, Learn Today, Course page, Profile, Score, Create landing, Community songs, and Settings (General and Devices).
- [ ] Fix only real defects: text past its rect, overlapping text, or rows clipping their text.
  - Prefer the existing helpers: ellipsize, `draw_wrapped`, and heights derived from `spec().line_height`.
  - Do not change any layout at 100 %. The existing tests must still pass unchanged.
  - List every fix in the commit body.
- [ ] Add a GPU-free test per fixed screen: at 130 %, every text rect drawn stays inside its container. Use the draw recorder the view tests already use, if one exists; otherwise assert on the computed layout rects.
- [ ] Snapshots into `design/studio-stage/5/`: `home-130-dark.png`, `library-130-dark.png`, `song-details-130-dark.png`, `learn-today-130-light.png`, `profile-130-dark.png`, `community-130-dark.png` and `settings-accessibility-130-high_contrast.png`.
- [ ] Commit `ui: layouts hold at 130 % text`.

### Task 12 (Light): docs, cleanup, screenshots

- [ ] Remove what is left unused: `settings/pages/`, `ui/components/settings_ui.rs` if it has no callers, and the old `mic_calibration_scene.rs`. Run `cargo build` and clippy to confirm nothing dangles.
- [ ] Update `design/STUDIO_STAGE.md`:
  - add a "Settings and mic calibration" section: sections and deep links, `setting_row`, theme and text-scale application per frame, the computer keyboard, the calibration steps;
  - update the env var list (`SONICTHESIA_DEV_THEMES` is gone; `SONICTHESIA_THEME` and `SONICTHESIA_REDUCE_MOTION` stay as start overrides).
- [ ] Update `docs/superpowers/notes/2026-12-21-0b-carry-forward.md` with a "Batch 5" section, holding the deferred items from the ledger and the minor review findings.
- [ ] Update `AGENTS.md`:
  - "Current state" and "Next steps": batch 5 built, awaiting merge;
  - add `SETTINGS_PNG_DIR`, `MIC_PNG_DIR` and `TEXT_SCALE_PNG_DIR` to the snapshot variables;
  - the Windows settings note stays.
- [ ] Run `cargo test --workspace` once, clippy (≤ 178 for the bin), and every batch 5 ignored snapshot test. Commit the PNGs.
- [ ] Commit `docs: settings and mic calibration guide, batch 5 screenshots`.

## Out of scope for batch 5

- Making glow, note labels, the guidelines or separate channels do anything (Q7).
- A latency compensation setting, an audio device picker, sample rate or buffer settings, and a metronome volume.
- Text scale in the play view and Free Play (batch 6).
- A Studio Stage piano theme with the note palette, custom piano themes, and the Theme Creator.
- A bundled sound bank credit until the user supplies one (Q5), update checks, and opening folders in the file manager.
- Showing the computer keyboard in the sidebar device card.
