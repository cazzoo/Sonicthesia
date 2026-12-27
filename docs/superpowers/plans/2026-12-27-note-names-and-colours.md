# Note names and note colours

Approved mockup: https://claude.ai/artifact/QhQ3RVugKurZFDzubHAfJA (sources, and the generator holding the exact colours, in the project folder `maquettes/notes/`).
Goal: note names on the keyboard and on the falling notes in three naming systems; falling notes, keys and LUMI lights coloured by hand (shades per pitch) or with one colour per note. No other light-up hardware.

Traps:
- None of the bundled fonts has U+266F or U+266D. Names drawn on keys and notes use a vector accidental. Running text (the waiting hint, device ranges) uses `#` and `b`.
- `HandMap::hand_of` returns `None` for accompaniment. The player can switch hands mid-song: read hands every frame, never cache them.
- `highlight_key`, the player's own presses and the game's notes all light keys; all must take the same colour.

## Task 1. Settings (`neothesia-core/src/config`)
```rust
pub enum NoteNaming { #[default] English, Solfege, German }
pub enum Accidentals { #[default] Sharps, Flats }
pub enum KeyNames { #[default] Off, OnlyC, All }
pub enum NoteColours { ByHand, PerNote, PianoTheme }
pub enum LumiSongColours { #[default] SameAsScreen, ByHand, PerNote }
```
- `WaterfallConfigV1` gains `naming`, `accidentals`, `key_names`, `colours: Option<NoteColours>`, all `#[serde(default)]`. The unused `note_labels` becomes the "on falling notes" switch (default false).
- `Config::note_colours()` resolves `None`: `ByHand` when the piano theme is Modern (or an alias of it), else `PianoTheme`, so somebody who chose Rainbow keeps it.
- `LumiSettingsV1` gains `song_colours` and `soft_keys: bool` (default false), serde-defaulted.
- Tests: an old config file without the fields loads; round trip; the `None` rule for Modern, an alias and Rainbow.

## Task 2. The pure look of a note (`neothesia/src/note_style.rs`, no renderer types beyond a colour, no sizes or positions)
```rust
pub struct NoteStyle { pub naming, pub accidentals, pub colours: NoteColours, pub theme: [[u8;3];12] } // Copy, from_config(&Config)
pub enum Accidental { Natural, Sharp, Flat }
pub struct NoteName { pub letter: &'static str, pub accidental: Accidental }
pub struct NoteLook { pub fill: [u8;3], pub ink: [u8;3], pub hollow: bool }
impl NoteStyle {
    pub fn look(&self, pitch: u8, hand: Option<Hand>) -> NoteLook;
    pub fn name(&self, pitch: u8) -> NoteName;
    pub fn text(&self, pitch: u8) -> String;             // "C#", "Réb", "Des"
    pub fn text_with_octave(&self, pitch: u8) -> String; // "C#4"; solfège counts one octave lower: 60 is "Do3"
}
pub fn hand_or_split(hand: Option<Hand>, pitch: u8) -> Hand; // None: below 60 Left, else Right
```
Names: English C D E F G A B; solfège Do Ré Mi Fa Sol La Si; German sharps `C Cis D Dis E F Fis G Gis A Ais H`, flats `C Des D Es E F Ges G As A B H` (whole words, accidental Natural).

Colours by pitch class, C first:
- Right: D36C1B D87722 DD832A E18E33 E5993D E9A448 EDAF52 F1BA5E F4C569 F8D076 FBDB82 FEE58F
- Left: 5E74E7 5F80EB 618DEF 6498F2 6AA4F4 71AFF7 79BAF9 84C4FA 90CEFC 9CD7FE AAE1FF B9EAFF
- Per note: C D E F G A B take `NOTE_PALETTE` 0..6 (as kids mode does); each sharp is the natural below it with every channel times 0.62.
- Accompaniment (`None`) with `ByHand`: A3A09A for every pitch. With `PerNote`: the pitch colour.
- `PianoTheme`: `theme[pitch % 12]`, whatever the hand.
- `hollow`: `PerNote` and `Some(Left)`.
- `ink`: 141416 when the fill's relative luminance is above 0.175, else FFFFFF.
The two ramps are tokens: put them in `neothesia-core/src/design/studio.rs` as `HAND_RIGHT_SHADES` and `HAND_LEFT_SHADES`. `hand_color` stays as it is.
Tests: the name tables, octaves at 21, 60 and 108, each colour mode, hollow, and ink contrast of at least 4.5 on both ramps.

## Task 3. Falling notes (`render/ply/waterfall/mod.rs`)
- Give the waterfall a `NoteStyle`, the labels switch, and a hand lookup `Box<dyn Fn(&MidiNote) -> Option<Hand>>`, set by `PlayingScene` in the way of `set_dimmed_notes`; refresh when the settings or the hands change.
- Draw: rounded rectangle, radius 6 capped at half the size, 3 px gap at the bottom, keeping today's faint glow; no top highlight. Hollow: fill at 25% alpha plus a 4 px border in the full colour. A note that is not `is_bright` is drawn whole (label included) with `gfx::with_opacity(0.35)`.
- Label, when on: `TextStyle::Caption`, centred, 8 px above the bar's visible bottom edge. It follows the note and stays readable while the note sinks into the keyboard. If the name is wider than the bar minus 4 px (black keys mostly), draw it on a rounded tag of the fill colour, 5 px side padding, wider than the bar. Labels are drawn after every bar, so no bar covers a name. Hollow bar without a tag: white ink.
- A shared `draw_note_name(&NoteName, cx, baseline_y, TextStyle, Color)` and `note_name_width` draw the accidental as vector strokes scaled from the text size. Put them beside the other text helpers in `gfx`.

## Task 4. Keyboard (`render/ply/piano_keyboard.rs`)
- `set_note_style(NoteStyle, KeyNames)` and `set_key_hands(impl Iterator<Item=(u8, Option<Hand>)>)`: per pitch, the hand of the note sounding or starting within 0.5 s; a pitch not listed keeps its last hand (release fades keep their colour) and starts from `hand_or_split`.
- The pressed colour is `look(pitch, hand).fill`. Without a song (Free Play) the split at middle C gives the hand. `PianoTheme` renders exactly as today, glow included. Resting key colours still come from the piano theme.
- Names: white keys, `Caption`, centred, 10 px above the key's bottom. `OnlyC` writes the octave ("C4", "Do3"). `All` writes every white key; black keys only when the key is wide enough for the name, on two lines (letters, then accidental). If the widest white name does not fit a white key, fall back to `OnlyC` without the octave. Ink: `look.ink` on a pressed key, otherwise dark or light by the luminance of the resting colour.
- Free Play gets the same names and colours.

## Task 5. One name table
Replace the three `note_name`/`note_names` tables (`play_hud/overlays.rs`, `settings/data.rs`, `first_run/key_test.rs`) with `NoteStyle::text_with_octave`, following the player's naming choice. Defaults still read "C4" and "C#4".

## Task 6. Settings screens
- Appearance: a card "Notes" after "Piano theme", in the kit's setting rows with segmented controls: "Note names" (Do Ré Mi / C D E / C D E … H), "Sharps or flats" (Sharps / Flats), "On the keyboard" (Off / Only C / All, with the C in the chosen naming), "On falling notes" (toggle), "Colours" (By hand / One per note / Piano theme). Above the rows, a live preview about 160 high on the dark stage: two octaves of keys and a few falling notes, drawn with the same code as the play view.
- Picking a piano theme tile also sets `NoteColours::PianoTheme`, otherwise the pick would seem to do nothing. The piano theme help text says so.
- Play view settings popover: 450 wide, rows "Note names" (Off / Do Ré Mi / C D E / C … H) and "Colours" (By hand / One per note / Theme) between the fall speed and "All settings", also in a lesson. Off turns both places off. Picking a system while both are off turns both on (`All`, and falling notes); otherwise it only changes the naming. Applies at once and is saved, like the fall speed. The HUD does its own hit testing: only painters there.
- LUMI card (Devices): "Song colours" (Same as screen / By hand / One per note) and "Keys you do not play now" (Off / Softly lit). Rename the existing "Light colours" row only if the two would read the same.
- Every text fits at all text scales and at widths 1440, 1920 and 2560, in the way existing tests check it.

## Task 7. LUMI (`lumi_driver`, `lumi_notes_where`)
- The colour of an `UpcomingNote` comes from `NoteStyle::look`, with `colours` replaced by the LUMI choice unless `SameAsScreen`. The half brightness for `channel != 0` goes away. Accompaniment is lit only where it is today.
- `LightInputs` gains `rest: Option<[[u8;3]; 24]>`: with `soft_keys`, every key without another state shows its pitch colour at 8% (`hand_or_split` for the hand). Priority from low to high: rest, upcoming, sounding, waiting, hit or miss flash. Off outside songs.
- Tests: colours in the three modes, rest under each other state, `soft_keys` off gives today's frames.

## Task 8. Docs and pictures
`design/STUDIO_STAGE.md` (play view, Free Play, the shades). Refresh only the snapshot PNGs that changed, and add: play with solfège by hand, play with one colour per note, the Notes card, the LUMI card. Public-domain titles only. Then fmt, clippy as CI runs it, and the full test suite once.
