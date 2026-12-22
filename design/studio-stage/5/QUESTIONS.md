# Batch 5 mockups: open questions and proposed rulings

These are the boards for batch 5 (Settings and mic calibration). They are drawn from the current code in `neothesia/src/scene/ply_settings.rs`, `neothesia/src/settings/` (navigation and the eight pages), `neothesia/src/scene/mic_calibration_scene.rs`, `neothesia/src/mic_calibration.rs`, `neothesia-core/src/config/` and the devices, output and sound layers.

Every row is a real setting or a real flow, except where a ruling or question below says it is new. The rulings are the main session's calls, open to the user's correction. The questions need the user's answer before the plan is written.

## Boards

| Board | Size, theme | Shows |
|---|---|---|
| `Settings.dc.html` | 1920, dark | General: At a glance (rows that open their section), Run setup again, Reset settings |
| `SettingsAppearance.dc.html` | 1920, light | App theme tiles (Dark, Light, High contrast), Match my computer, piano theme tiles, Reduce motion |
| `SettingsDevices.dc.html` | 1920, dark | Keyboards (connected, LUMI with Options, not connected), Computer keyboard, Microphone (top of the card) |
| `SettingsRail.dc.html` | 1440 rail, light | Devices at 1440, scrolled to the full Microphone card: input, level meter, sensitivity, calibration |
| `SettingsMidi.dc.html` | 1920, light | Sound output, Key pressure, Piano range (keys shown) |
| `SettingsAudio.dc.html` | 1920, dark | Main volume, Song, Your playing, the audio device note |
| `SettingsPianoSound.dc.html` | 1920, dark | Sound bank (imported, bundled, folder, missing), Bank folders, Instrument, Tone (two columns) |
| `SettingsFolders.dc.html` | 1920, light | Your folders, Also in your library (downloads, recordings), Library scan |
| `SettingsCommunity.dc.html` | 1920, dark | Account, Share my scores, Recovery code and restore, Forget and Delete |
| `SettingsAccessibility.dc.html` | 1920, high contrast | High contrast, Text size with a preview, Reduce motion, the keyboard note |
| `SettingsAbout.dc.html` | 1920, light | Version, licences, project page, settings file path |
| `SettingsStates.dc.html` | 1920, dark | Confirm dialogs (reset, remove folder, delete account), Audio with a MIDI output, no keyboards, LUMI options, microphone unavailable or starting, scanning and Community not in this build |
| `MicCalibration.dc.html` | 1920, dark | Full-screen calibration, timing step: 8 beats (2 warm-up), count, Find C4, live level meter |
| `MicCalibrationStates.dc.html` | 1920, light | Get ready, Stay quiet, Result, No notes heard, Timing too uneven, Microphone starting, Microphone unavailable, No sound output |

The PNGs are in `mockups/`. They are rendered with headless Chrome at 1920×1080, or 1440×1080 for the rail board. The boards are static HTML with no `sc-for` templates, so they render without `support.js`. Fixtures use public-domain titles and invented nicknames; the device, folder and bank names are made up.

## Proposed rulings

### The page

1. **Settings moves into the shell**: `SceneLayout::Shell(SidebarItem::Settings)`. The page header reads "Settings" with "Changes apply right away." The legacy `Header` goes.
2. **Inner list.** Ten sections in the spec's order, each with an icon: General, Appearance, Devices, MIDI, Audio, Piano sound, Song folders, Community, Accessibility, About. The list is a 280 px card, 232 px in the rail layout. Up and Down move through it when it has focus.
3. **Rows.** Each section is a stack of cards with an overline. Each row has a title, help text and the control on the right, separated by `border` hairlines.
   - The rows use one new kit widget, `setting_row`, with a kit test. It is not painted locally (the AGENTS rule).
   - Most sections are one column, up to 1080 wide, and scroll in a `scroll_area`.
   - Piano sound uses two columns from 1600 px up, and one column below that.
4. **Deep links.** A new `Route::Settings { section }` opens a section directly:
   - The sidebar device card opens Devices. Today it opens General.
   - "Open Settings" on Create's no-input card opens Devices.
   - The General "At a glance" rows open their section.
   - The page remembers the last section for the session.
5. **Escape and Back.** Escape closes the open dialog or select first, then goes Back, as on every shell page. Back still resumes a paused song (`ResumeFromSettings`), as today.
6. **Confirm dialogs** (`open_confirm`, Cancel is the default) for:
   - reset settings;
   - remove a song folder;
   - remove an imported sound bank (replaces today's inline "Remove?");
   - forget the account (new);
   - delete the account (replaces today's two-click button).

   Run setup again does not confirm, because every first-run step can be skipped.

### What is dropped because it is fake today

7. These controls draw something but bind to nothing, so they leave:
   - MIDI: "Latency Compensation" (a static 12 ms slider) and "Pedal Response" (two toggles with fixed values).
   - Audio: the "Main" and "Metro" sliders, and the animated bars.
   - Library Management: "Scan All", "Clear Cache" and "Optimize", and the hard-coded status card ("2 minutes ago", "1,247 MIDI files").
   - Themes: "Theme Creator" and its "Full Screen Preview".
   - General: the redundant "Save Changes" button.
8. **Dead config is not drawn.** `glow`, `note_labels`, `vertical_guidelines`, `horizontal_guidelines` and `separate_channels` have setters, but nothing in the app reads them. General's read-only "Glow" and "Note Labels" rows go. See Q7.

### Sections

9. **General.**
   - At a glance: Keyboard, Sound, Theme, Song folders. Each row shows the current value and opens its section.
   - Setup: "Run setup again" (`ShowFirstRun`, as today).
   - Reset: "Reset settings…" with a confirm. Today the button does nothing; its scope is Q2.
10. **Appearance.**
    - App theme: three preview tiles for Dark, Light and High contrast. This writes `ui_theme`, which no UI sets today. Light and High contrast leave the dev flag; `SONICTHESIA_THEME` still overrides at start.
    - "Match my computer" (Q1).
    - Piano theme: tiles for the five real keyboard themes (Classic, Modern, Rainbow, Neon, Pastel), with Modern marked Default. Each tile shows a dark stage, because the play view is a dark stage in every theme (spec decision 9). Today's four Settings cards ("Sonic Obsidian", "Classic Light", "Dark Pro", "High Contrast") are aliases of these five and go. Stored names that are aliases keep resolving.
    - Reduce motion: a toggle (see 15).
11. **Devices.**
    - Keyboards: one row per known device, connected ones first. The status chip reads Connected or Not connected, and capability chips read Lights and Pressure. The two toggles are "Game sound" (shown only when the device has it) and "Use" (today's "Enabled").
    - A LUMI that is enabled shows "Options ›". That opens the LUMI options in place (octave, light colours, brightness, hint lead time, strike sensitivity, fixed velocity), with a Back arrow. The fields and option names are today's.
    - Microphone, from today's panel:
      - Use the microphone;
      - Input (a real kit `select` over `microphone_inputs()`, not today's click-to-cycle);
      - Level (the kit `level_meter`, −60..0 dB mapped to 0..1);
      - Sensitivity (−12..+12 dB);
      - Calibration, showing "Delay N ms · noise N dB" or "Not calibrated", with "Calibrate…".
    - "Calibrate…" is disabled while the microphone is off or unavailable.
    - The headphones tip toast on first enable stays.
    - With no devices: "No keyboards found", with the existing hint, rewritten.
12. **MIDI.**
    - Sound output: a kit `select` over `outputs()`. "Buildin Synth" displays as "Built-in synth", but the stored string stays the same, for old files.
    - Key pressure: the existing toggle and two sliders (Base volume, Pressure sensitivity). The pressure graph goes.
    - Piano range: a segmented control with 88, 76, 61 and 49 keys, writing `keyboard_layout.range` (Q6).
13. **Audio.**
    - Three sliders: Main volume (`audio_gain`), Song (`playback_gain`) and Your playing (`keyboard_gain`). Only the first has a control today; the other two have setters and are applied by the output manager.
    - Today's two sliders (MIDI and Synth) both drive `audio_gain`. They become one.
    - A read-only note says sound plays through the system default output, because cpal uses the default device and there is no device setting.
    - With a MIDI output chosen, an info banner says the volumes are for the built-in synth, and the sliders are disabled.
14. **Piano sound.** Today's page, laid out on the kit:
    - Sound bank: radio rows with Bundled, Imported or Folder chips, a Missing or Unreadable row in danger, "Import…", and Remove on imported banks.
    - Bank folders: a list, with Add folder.
    - Instrument: a list with "Show all instruments".
    - Tone: Preview, Room (Dry, Small room, Hall), Touch (Soft, Normal, Hard, Fixed), Tuning 430–450 Hz, and Volume −12..+6 dB.
    - The duplicate "SoundFont Libraries" block leaves Song folders, so bank folders live only here.
15. **Accessibility.**
    - High contrast: a toggle. It sets the High contrast theme, and turning it off returns to the theme chosen before. It mirrors Appearance.
    - Text size: 100 %, 115 % and 130 %, with a live preview (Q3).
    - Reduce motion: the same setting as in Appearance. It becomes a config field, and `SONICTHESIA_REDUCE_MOTION=1` still forces it on.
    - A one-line keyboard note, not a setting.
16. **Song folders.**
    - Your folders: rows titled by folder name, with the path below and Remove (confirm). "Add folder" uses the existing `rfd` picker, then rescans.
    - Also in your library: Community downloads and My recordings, read-only and always scanned (`scan_directories`).
    - Library scan: the song count and "Scan now" (`rescan_library`). While a scan runs, a progress bar shows "312 of 1,040 files · {folder}" from `ScanProgress`.
17. **Community.** Today's page on the kit:
    - Account: nickname avatar, nickname, and the transcription minutes chip.
    - Share my scores.
    - Recovery code: "Show code" and "Hide code", and "Restore from a code". The restore field is a kit `text_field`; this retires the legacy `TextField`.
    - On this computer: Forget and Delete, each with a confirm.
    - Without a server URL the page shows "Community isn't available in this build". For a local server it shows the "Local development server" line.
18. **About.**
    - A new section:
      - the app name and "Version 0.4.0" (`CARGO_PKG_VERSION`);
      - licences: Sonicthesia GPL v3, Sora and Inter OFL 1.1, and the bundled bank (Q5);
      - "Project page" (opens the browser, as Transcribe's checkout does);
      - the settings file path, read-only.
    - No update check.

### Mic calibration

19. **Full screen** (`SceneLayout::FullFlex`, no sidebar), in the lesson-card style.
    - Top bar: Cancel, then the title and input name, then a 4-step strip: Get ready, Quiet, Timing, Result.
    - Escape cancels and goes back to Devices. Nothing is saved until Accept, as today.
20. **Steps, strings and numbers are today's**:
    - 2 s of silence for the noise floor;
    - 8 clicks at 80 BPM, the first 2 ignored;
    - C4 onsets matched within ±300 ms;
    - "No notes heard — try again" below 5 matches, and "Timing too uneven — try again" above an 80 ms spread;
    - Accept writes `latency_ms`, `noise_floor_db` and `calibrated`.
21. **What the page adds**: a beat row (warm-up beats marked), a "5 / 8" count, a "Find C4" keyboard diagram, and the kit `level_meter` (it replaces the hand-drawn bar). The result shows Delay and Room noise as two numbers.
22. **States**:
    - "Starting the microphone…" (`MicStatus::Starting`); calibration starts by itself when it runs.
    - "Microphone unavailable" with the system's reason and "Back to Devices".
    - "You won't hear the clicks" when the sound output is No output (Q8).
    - Today's "Turn the microphone on first" message goes, because Calibrate… is disabled while the microphone is off.

## Questions for the user

1. **Match my computer.** egui 0.38 exposes `Context::system_theme()`, so "Match my computer" can switch between Dark and Light (spec decision 8). Nothing in the app reads it today, and the draw code may need the egui context passed through. *Proposed: include it, off by default, with High contrast unaffected. Trade-off: a small plumbing change and one more state to test. Dropping it keeps three fixed themes.*
2. **What "Reset settings" resets.** The button does nothing today. *Proposed: everything in `settings.ron` back to its default, except song folders, known devices (and their microphone and LUMI settings), sound bank folders and imports, and the Community share flag. Progress, the library and the account are not settings and are not touched. Trade-off: a narrower reset is safer, but "reset" no longer means everything. The alternative is a full `Model::default()`, which empties the song folders.*
3. **Text size (100, 115, 130 %).** This is new: no setting exists, and every screen is laid out at fixed type sizes. Scaling the type tokens makes rows and cards taller, and some fixed layouts (Home hero, lesson cards, score) will need checking at 130 %. *Proposed: build it in batch 5 for the shell pages and full-screen pages, but not the play view (batch 6 checks it). Add screenshots of three key screens at 130 %. Trade-off: the largest piece of batch 5 and a regression risk on every earlier screen. The alternative is to defer text size to its own batch and ship Accessibility with High contrast and Reduce motion only.*
4. **Use computer keyboard.** This is deferred here by the 0c rulings, but no code for it exists. It means a new input source: A W S E D F T G Y H U J K play C to C, Z and X shift the octave, velocity is fixed, and it works only when a text field does not have focus. *Proposed: include it as an input device (off by default) and add it to first-run step 2. Trade-off: a new input path that touches play and scoring. The alternative is to drop the card and the first-run option until later.*
5. **Bundled sound bank credit.** About lists `default.sf2`, but its origin and licence are not in the repo. *Proposed: the user supplies the credit line; until then the row reads "default.sf2" with no link. Alternatively, drop the row.*
6. **Piano range control.** `keyboard_layout.range` is real (the play view and keyboard read it), but no control sets it today. *Proposed: a segmented control with 88 (A0–C8), 76 (E1–G7), 61 (C2–C7) and 49 (C2–C6) keys in MIDI. A custom range from an old file shows as "Custom" with no segment selected. Alternatively, leave it out, as today.*
7. **Dead display options.** Glow, note labels, the vertical and horizontal guidelines, and separate channels have config fields but no effect. *Proposed: leave them out of Settings and out of batch 5. Making them work is feature work, not redesign. Alternatively, wire note labels and guidelines into the waterfall (batch 6 territory).*
8. **Clicks with no sound output.** Calibration plays its clicks through the current output, so with "No output" the user hears nothing and the run fails. *Proposed: warn on the Get ready step, with "Open MIDI settings", and disable Start until an output is chosen. Alternatively, play the clicks through the built-in synth whatever the output.*
9. **A "Get ready" step.** Today calibration starts measuring silence as soon as the scene opens. *Proposed: add a Get ready step with Start, so the user knows to stay quiet and where C4 is. Trade-off: one extra click.*
10. **Open from earlier batches**, listed so they are not lost:
    - the empty-challenges copy on Profile (batch 2);
    - Watch mode and favourites are still not built.

## What the code constrains

- **Settings is fully legacy.** All eight pages draw with the `gfx` immediate layer and the legacy `settings_ui` widgets, with mouse input passed by hand (`ply_settings.rs` 681 lines, the pages about 4,400 lines). Batch 5 is a full kit rewrite. The `SettingsInteraction` dispatcher and the config setters can stay as the model.
- **Many controls are fake or unwired** (rulings 7 and 8). The real surface is smaller than the current page suggests.
- **Nothing sets the app theme, reduce motion or text size today.**
  - `ui_theme` is read at start only.
  - Light and High contrast are behind `SONICTHESIA_DEV_THEMES`.
  - Reduce motion is an environment variable only.
  - Text size does not exist.

  All three need config fields and a live-apply path (the palette is already read every frame).
- **No computer-keyboard input exists**, and no About information exists beyond `CARGO_PKG_VERSION`.
- **Devices are hot-plugged**: they are polled every second, so there is no Refresh button. The mic level is −60..0 dB; the kit `level_meter` takes 0..1. The microphone input is chosen by name, and "System default" is `None`.
- **There is one audio device**: cpal's default host and device, with no sample-rate or buffer setting. The only real latency value is the mic calibration.
- **Piano themes**: five `KeyboardTheme`s, plus a "Classic Colors" name that `get_theme` resolves but `predefined_themes` does not list. No theme uses the Studio Stage note palette. The spec's "new default piano theme" was never built and is not proposed here.
- **Calibration** plays clicks through the current output connection, and measures only C4 (MIDI 60) onsets. It is not a route (`ShowMicCalibration`), and it is reached only from Devices.
