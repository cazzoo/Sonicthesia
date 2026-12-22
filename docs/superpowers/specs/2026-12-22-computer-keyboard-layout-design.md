# Computer keyboard layout (design)

Approved by the user 2026-12-22 (approach A; open questions answered as proposed).

## Acceptance criteria

The user asked (verbatim): "For the 'computer keyboard', allow one to change the keyboard layout".

1. Settings → Devices → Computer keyboard has a "Keyboard layout" choice: QWERTY, AZERTY or QWERTZ.
2. The key hints on that card show the letters printed on the keys the user actually presses for the chosen layout. This covers the 13 piano keys, the "C to C" caption, and the two octave keys.
3. First-run step 2 ("Use computer keyboard") shows the same letters for the chosen layout.
4. The keys that play notes do not change. They are the same physical positions whatever the layout (the row from the key right of Caps Lock to the key nine to its right, its upper row, and the two keys right of left Shift for the octave). Only the labels follow the choice.
5. The choice is saved in `settings.ron`. A file without it loads as QWERTY. (Superseded by criterion 9: a file without it now loads as Match my layout.)

### Revision 2 (2026-12-22, after the first build)

The user said (verbatim): "When selecting the layout, it doesn't change the key position. Also, there's no 'match my user layout' option". The user was away, so the coordinator made the decisions below.

6. Notes follow key positions, and the letters shown are the ones on those keys. Tests drive egui-style key events (a logical key plus a physical key) for AZERTY, QWERTZ and QWERTY to prove it.
7. "Match my layout" is the first choice and the default. It detects the layout from any key press, typing in a text field included, by comparing the key's position with the character it produced:
   - AZERTY: position Q gives 'a', position A gives 'q', position W gives 'z', or position Z gives 'w'.
   - QWERTZ: position Y gives 'z', or position Z gives 'y'.
   - QWERTY: position Z gives 'z', or both a non-AZERTY sign and a non-QWERTZ sign have been seen.
8. The detected layout is saved, so the labels are right at startup. Before anything is detected, QWERTY letters are shown. The help line says what was detected, or asks for a key press.
9. QWERTY, AZERTY and QWERTZ stay as manual overrides. Their help line says that only the letters change and the keys that play stay in place. A file without the setting loads as Match my layout.

**Diagnosis of "it doesn't change the key position".** On this Mac the layout is Swiss French (QWERTZ).
- winit takes `physical_key` from the hardware key code (`NSEvent.keyCode`), which does not depend on the layout. egui-winit passes it in `Event::Key { physical_key: Some(..) }`, and `gfx/input.rs` plays by that position.
- So the key labelled Z on a QWERTZ keyboard plays G#4, and the card shows "Z" there.
- Selecting a layout changes only the letters, by design (criterion 4). The UI did not say so, and that is what revision 2 fixes. The keys do not move, because the positional rows keep the shape of a piano on every layout.

**Limits of detection.** A layout without Latin letters (Cyrillic or Greek, for example) reports no comparable character, so detection keeps its last result, or QWERTY when nothing has been detected yet. Key presses with Command, Ctrl or Option held are ignored, because they change the character.

## Intent

The computer keyboard plays notes by key position (batch 5 final review, ruling 10: egui `physical_key`). A French (AZERTY) or Swiss/German (QWERTZ) player presses the right keys, but the card tells them to press letters that sit elsewhere on their keyboard. The fix is to show the letters of their layout.

## What the code does today

- `neothesia/src/computer_keyboard.rs` maps physical positions to notes: QWERTY A W S E D F T G Y H U J K play C4 to C5, and Z and X move the octave.
- `gfx/input.rs` matches `physical_key` and falls back to the logical key when the platform gives no position.
- Key hints exist in two places only:
  - `scene/settings/devices.rs`: `PIANO_KEYS` and the "Z X · octave down, octave up" line, drawn with `kbd` caps;
  - `scene/first_run/view.rs`: the card copy "On · A to K play C to C" and "Play with the letter keys".
- The play view and the rest of the app show no computer-keyboard hints. Nothing else has to follow the choice.

## Can the app match the computer's layout?

No, not through the libraries the app uses.
- winit 0.30.13 reads the macOS layout internally (`TISCopyCurrentKeyboardLayoutInputSource` in `platform_impl/macos/event.rs`) to compute logical keys, but it has no public API that names the active layout.
- egui exposes only the logical and physical key of each event.
- "Match my computer" would need a separate native call per platform: macOS Text Input Sources, Windows `GetKeyboardLayoutName`, and XKB on Linux. That is three code paths to build and test, so it is left out (see the open questions).

## Approaches

### A. A layout choice that relabels the hints (recommended)

- **Setting.** A new config field `computer_keyboard_layout: String` holds `"qwerty"`, `"azerty"` or `"qwertz"`. It has `#[serde(default)]` and the default `"qwerty"`; any unknown value reads as QWERTY. It gets a getter and setter on `Config`, and `reset_settings` resets it, because it is a preference.
- **Pure table.** One function in `computer_keyboard.rs`, `key_labels(layout) -> ([&str; 13], [&str; 2])`, gives the cap letters by position:

  | Layout | Piano keys (C to C) | Octave down, up |
  |---|---|---|
  | QWERTY | A W S E D F T G Y H U J K | Z X |
  | AZERTY | Q Z S E D F T G Y H U J K | W X |
  | QWERTZ | A W S E D F T G Z H U J K | Y X |

- **Settings card.**
  - The "Use computer keyboard" row stays.
  - A new "Keyboard layout" row sits under it, with the help line "Match the letters printed on your keys." and a kit `segmented` control: QWERTY, AZERTY, QWERTZ.
  - The key caps below use `key_labels`.
  - The row shows even when the setting is off, so a player can set it before turning the keyboard on.
- **First-run.** The step 2 card copy reads "On · {first} to {last} play C to C" from the same table, for example "On · Q to K" on AZERTY. First-run step 2 does not get a picker. It uses the saved layout, which is QWERTY on a first run, and a player changes it in Settings. See Q2.
- **Mapping.** The note mapping is unchanged.
- **Tests.**
  - The `key_labels` table for each layout.
  - The config default and the fallback for an unknown value.
  - The Devices card draws AZERTY caps when that layout is set.
  - The first-run copy follows the layout.
- **Cost.** Small: about 3 files plus a test file, one kit control reused, and no new widget.

### B. Full custom key bindings (not recommended)

- **What it means.** Each of the 15 keys can be rebound: click a cap, press a key, and the conflicts are checked.
- **What it costs.**
  - a new capture widget for the kit, with focus, Escape and conflict states;
  - a 15-entry binding map in config, with migration;
  - per-key reset, and a reset-all;
  - tests for conflicts with app shortcuts and text input;
  - first-run cannot show bindings simply.
- **Why not.** It solves a different problem (personal preference rather than letters that match the keyboard) at roughly 5–10 times the cost. Every layout the user named is covered by approach A.

## Open questions

1. **Automatic layout.** egui gives both the physical and the logical key of every key press, so the app could learn the layout from the first piano key pressed. For example, physical `KeyQ` arriving as logical `A` means AZERTY. That would allow an "Automatic" option without native calls. *Proposed: not now; keep the three fixed choices. Trade-off: one less choice for the player, but before any key is pressed the hints would have to guess (QWERTY).*
2. **Picker in first-run.** *Proposed: no picker in first-run step 2; it shows the saved layout's letters. Trade-off: an AZERTY player sees QWERTY letters on a first run until they change the layout in Settings. Adding a picker costs one more row on a step that is already full.*
3. **More layouts** (Dvorak, Colemak, others). *Proposed: not now. Each is one more row in the table if asked for.*

## Mockup

`design/studio-stage/5/SettingsKeyboardLayout.dc.html` (PNG `design/studio-stage/5/mockups/settings-keyboard-layout.png`). It shows the Computer keyboard card in QWERTY and AZERTY states, and the first-run card in both.
