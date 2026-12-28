# Light plug-ins

Players describe how their light-up keyboard is lit, with blocks or with a small script, use it in play, and share it as a file or through the community server. The LUMI keeps its own driver.

Approved mockup: `/mnt/project-files/maquettes/plugins/project/*.dc.html` (Main = blocks, Code, Couleurs, Reglages, Communaute, Partager, EcranEntier = the real 1920x1080 editor). UI text is English, exactly as in the mockup. Base: `claude/project-thread-bq0tnx` (PR 69).

Rules for every task: follow `CLAUDE.md` and `design/STUDIO_STAGE.md`; no model names in code or docs; only invented keyboard and player names; no colour literals in screens (palette tokens or `NOTE_PALETTE`; the colours a player assigns to a keyboard are data and may be literals). Run `cargo fmt`, clippy on touched crates, and the touched crates' tests. Commit only your own files.

## Decisions

- One file per plug-in, extension `.lightplugin`, RON, at most 64 KiB.
- Plug-ins get only what to play: sounding notes and waited-for keys, full brightness. No upcoming notes, no soft keys, no hit/miss flashes (a dim or red key would mislead on a one-colour keyboard).
- A plug-in is never switched on by itself. The player picks it for a keyboard.
- A script can call only our functions: no files, network, imports, `eval`, print or time. An error stops that plug-in for the song, with one toast.
- Blocks turn into code at any time. Once the code is edited, going back to the blocks drops those edits, after a confirmation.

## Task 1. Crate `light-plugins`

Workspace member, no dependency on the app. Deps: `serde`, `ron`, `rhai = { version = "1.27", default-features = false, features = ["std"] }`.

```rust
// model.rs
pub const MAX_FILE_BYTES: usize = 64 * 1024;
pub type Rgb = [u8; 3];
pub enum Slot { Fixed(u8), Key, ColourNumber, Red, Green, Blue }   // Red/Green/Blue send value / 2 (0..=127)
pub enum Dark { SameWithoutColour, Own(Vec<Slot>) }                // colour slots are 0 when dark
pub struct PaletteColour { pub number: u8, pub colour: Rgb }
pub struct Blocks { pub light: Vec<Slot>, pub dark: Dark, pub palette: Vec<PaletteColour> }
pub enum Body { Blocks(Blocks), Code { source: String, blocks: Option<Blocks> } } // blocks: what it came from
pub struct LightPlugin { pub format: u32 /* 1 */, pub id: String, pub name: String, pub keyboard: String, pub body: Body }
impl LightPlugin {
    pub fn parse(text: &str) -> Result<Self, String>;  // size, format, id, name 1..=60 chars, keyboard 0..=60, 1..=64 slots, <= 128 palette entries
    pub fn to_text(&self) -> String;
    pub fn matches(&self, device_name: &str) -> bool;  // non-empty keyboard, case-insensitive substring
    pub fn is_code(&self) -> bool;
}
pub fn slug(name: &str) -> String;                     // valid id: [a-z0-9-], 1..=64, "plugin" when empty
pub enum Template { SeveralColours, OneColour, AnyColour }
impl Template { pub fn blocks(self) -> Blocks }
```
Templates: SeveralColours = light [144, Key, ColourNumber], dark SameWithoutColour, palette 1 #FF3B30, 2 #FFA020, 3 #30D158, 4 #4080FF. OneColour = [144, Key, 127], dark Own [128, Key, 0]. AnyColour = [240, 125, Key, Red, Green, Blue, 247], SameWithoutColour.

```rust
// colour.rs
pub fn nearest(c: Rgb, list: &[Rgb]) -> usize   // squared RGB distance, first wins; empty list: 0
// codegen.rs
pub fn to_code(b: &Blocks) -> String
```
`to_code` output for SeveralColours (numbers 1..n in order):
```
// A key lights up
fn light(key, colour) {
  let known = ["#FF3B30", "#FFA020", "#30D158", "#4080FF"];
  let number = nearest(colour, known) + 1;
  send([144, key, number]);
}

// A key goes dark
fn dark(key) {
  send([144, key, 0]);
}
```
When the palette's numbers are not 1..n: `let numbers = [..]; let number = numbers[nearest(colour, known)];`. Red is `colour.red / 2`. Wrap lists so no line is over 60 columns. `ColourNumber` with an empty palette sends 0.

```rust
// engine.rs
pub struct PluginError { pub line: Option<usize>, pub message: String }  // Display: "Line 8: ..."
pub struct Runner;                                                        // built once, reused
impl Runner {
    pub fn new(p: &LightPlugin) -> Result<Self, PluginError>;
    pub fn start(&mut self) -> Result<Vec<Vec<u8>>, PluginError>;   // optional fn start()
    pub fn light(&mut self, key: u8, colour: Rgb) -> Result<Vec<Vec<u8>>, PluginError>;
    pub fn dark(&mut self, key: u8) -> Result<Vec<Vec<u8>>, PluginError>;
    pub fn stop(&mut self) -> Result<Vec<Vec<u8>>, PluginError>;    // optional fn stop()
}
pub fn check(p: &LightPlugin) -> Result<(), PluginError>  // new + start, light on keys 0, 60, 127 with red, green, blue, white, black, dark on the same keys, stop
pub fn check_message(bytes: &[u8]) -> Result<(), String>
```
- Blocks run natively, without Rhai. Same bytes as the code from `to_code` (property-style test over the three templates, several palettes, all keys).
- Rhai: `Engine::new_raw()` plus only the packages for arithmetic, logic, strings, arrays and iterators; disable `eval`; no module resolver, no print/debug. Limits per call: 20 000 operations, 16 call levels, arrays 1024, strings 4096, maps 64, expression depth 32. API: `send(array)`, `nearest(colour, array of "#RRGGBB")` (a bad colour text is an error), `colour.red/.green/.blue`. Buffer sends; at most 16 messages a call.
- `check_message`: a channel message (first byte 128..=239, right length for its status, data < 128) or SysEx (240 ... 247, inside < 128, at most 256 bytes). Everything else is refused with plain words, e.g. "A message starts with a number from 128 to 240".
- Error text in plain words: unknown function -> `“sned” does not exist. Did you mean “send”?` (edit distance <= 2 among send, nearest, and the script's own functions, else without the suggestion); too many operations -> "This takes too long. Is there a loop that never ends?"; missing light/dark -> "The code needs a fn light(key, colour)". Line numbers are the script's.

```rust
// lights.rs: which keys to change, how fast
pub struct KeyLights;  // what the keyboard shows now, plus a byte budget
impl KeyLights {
    pub fn new(now: Instant) -> Self;
    /// Send changes towards `wanted`: brightest first, then keys going dark. Stops when the budget
    /// (3000 bytes/s, burst 384) is spent and goes on next call. A key whose wanted state changed back sends nothing.
    pub fn step(&mut self, runner: &mut Runner, wanted: &[Option<Rgb>; 128], now: Instant) -> Result<Vec<Vec<u8>>, PluginError>;
    /// Every lit key goes dark, without the budget.
    pub fn clear(&mut self, runner: &mut Runner) -> Result<Vec<Vec<u8>>, PluginError>;
}
```
Tests for every rule above, including endless loop, deep recursion, huge array, file access attempt, bad messages, parse limits.

## Task 2. Community server, protocol and client
`ItemKind::LightPlugin` (`light_plugin`), routes `/v1/light-plugins`, `/v1/light-plugins/{nick}/{id}`, `/file`, same rules as courses (owner updates raise the version, delete, reports, admin commands, limits, takedown). Validation: size, `LightPlugin::parse`, `light_plugins::check` in `spawn_blocking`. The server takes title, subtitle and tags from the file, not from the sender: name, keyboard, `["code"]` or `["blocks"]`. Add `max_light_plugin_bytes` (64 KiB) to the limits. Search on the keyboard's name works through the subtitle. Client: list, download, share, report. Every `match` on `ItemKind` and each `kind == "course"` test handled on purpose. Server README updated. Tests as for courses, plus: a script with an endless loop is refused, a sender's false tag is ignored.

## Task 3. In the game
- `neothesia/src/light_plugins/store.rs`: folder `<config root>/light_plugins` (resolved on each call). `list()` (broken files are logged and skipped), `load(key)`, `save`, `delete`, `install(nick, text)` as `<nick>@<id>.lightplugin`, `import(path)`, `export(path)`. A plug-in's local key is its file stem; the stem is checked, never a path. A new name never overwrites another plug-in: suffix `-2`, `-3`.
- Config: `light_plugins: BTreeMap<String /* device id */, String /* plug-in key */>`, serde default, versioned like its neighbours.
- `driver.rs`: `LightPluginDriver` in `Context`, one `Runner` and `KeyLights` per enabled, connected, non-LUMI MIDI device that has a plug-in. `begin_song`, `end_song`, `sync(devices, config)`, `update(now, &LightView) -> Vec<(DeviceId, Vec<u8>)>`, `take_notice()`, `is_driving()`. Reconnecting starts again. An error clears what it can, stops that device and gives one notice: `Light plug-in “X” stopped. Line 8: ...`.
- `PlayingScene::feed_lumi` builds the LUMI view only when the LUMI drives. Factor what is shared, and build the plug-ins' view (`note_lights` with lead 0, brightness 1, no rest, no flashes, the on-screen note style, only the player's notes) when plug-ins drive. `app.rs` pumps, starts, ends and shuts down both the same way. Quitting mid-song leaves no key lit.
- Tests with the fake backend.

## Task 4. Code editor widget
`ui/kit/code_editor.rs`: multi-line, monospaced, line numbers, caret movement (arrows, Home, End, PageUp, PageDown, click), selection (shift, drag, select all), copy, cut, paste, undo, redo, Tab inserts two spaces, Enter keeps the indent, scrolling both ways, an error line tint. Colours: comments muted, strings lime, numbers coral, `fn`/`let` violet, calls blue. Escape leaves the field so Tab can move on. egui's own `TextEdit::multiline` with a layouter is the first choice if the `gfx` shim and kit focus let it. JetBrains Mono (OFL) bundled with its licence. Gallery entry and screenshot.

## Task 5. Editor and settings
- Scene `light_plugin_editor` (Shell off, as EcranEntier): name (editable), Blocks/Code, templates for a new plug-in only, node graph with wires, panel for the picked box, "When the key goes dark" (same / own message, its own boxes edited the same way), Test (on-screen keyboard; also the real keyboard when the plug-in is in use on one), Find the colours, Share, Use on my keyboard. Saves 500 ms after the last change when `check` passes; otherwise the status line says why and nothing is saved over the good version until it passes (leaving asks).
- Find the colours: sends the light message for keys 60, 64, 67 with each number in turn, dark in between, then sets the palette. Without a keyboard: "No keyboard is connected. Fill it in from the manual."
- Settings > Devices: a "Light plug-ins" card opening the page of the mockup (keyboards with their plug-in, my plug-ins, New, Open a file, Get more). A keyboard whose name matches a plug-in offers it first.

## Task 6. Community screens
Third tab "Light plug-ins" in the Community page's kinds, Blocks/Code chip, plug-ins matching a connected keyboard first, the Add dialog of the mockup with See the code (read-only), Report; the Share dialog (community or file) with the rights tick. Without a server: no community parts, files still work.

## Task 7. Whole
Docs (`docs/pages` user page on writing a plug-in, `STUDIO_STAGE.md` kit index), screenshots, full review.
