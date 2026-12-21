# UI redesign batch 0a: tokens, fonts, text and layout helpers, screenshot spike (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Lay the ground every later batch builds on. That means Studio Stage tokens readable at runtime, the Sora and Inter fonts, text that fits (styles, ellipsis, wrapping), rectangle layout helpers, the old palette remapped to Studio Stage, and a proven way to screenshot what we draw.

**Architecture:** The new tokens live in a fresh `neothesia_core::design::studio` module (palette per theme, note palette, type styles, metrics). The game reads the active palette through `ui::theme`. Text styles and wrapping extend the existing `gfx::text` shim. Layout is a small value-type `ui::layout::Rect` with splitting methods. The old `design::colors` constants become Dark-theme aliases, so every screen picks up the new palette without changing its widgets.

**Tech Stack:** Rust, eframe/egui 0.38 through the `gfx` shim, fonttools (one-off, to cut static font instances), egui_kittest (spike only).

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (sections: Visual language, Foundation items 1–4 and 8, Decisions 2, 3, 7, 8).

**Roles:** The controller coordinates and reviews. Tasks 1–6 and 8 go to standard implementers. Task 7 (mechanical literal sweep) goes to a light implementer. The controller reviews every task.

## Global Constraints

- egui/eframe stay at 0.38; no new runtime dependencies. `egui_kittest` is allowed only as a dev-dependency or behind an off-by-default feature.
- Every colour, size and type value is copied verbatim from the spec's tables; virtual px are 1:1 with 1920×1080.
- Minimum text size is 16 virtual px (`caption`).
- Fonts are OFL and their licence text ships in `assets/fonts/`.
- No visible behaviour change other than the palette: no screen layout changes in this batch.
- `cargo test -p neothesia-core -p neothesia` passes; `cargo clippy -p neothesia-core -p neothesia --all-targets` adds no new warnings.
- Commit messages end with the session's attribution lines.

## Review Focus

1. Song titles with glyphs that Sora and Inter lack (★, accented letters, CJK) should render through the existing fallbacks, not as boxes or zero width. Tested in Task 3.
2. `ellipsize` given a width smaller than "…", zero or a negative width returns an empty string, and multibyte text never splits inside a character. Tested in Task 4.
3. A single word longer than the wrap width (file path, URL) breaks across lines, and no line exceeds the width. Tested in Task 4.
4. A layout split asking for more than the rect holds clamps to zero-size parts instead of negative sizes. Tested in Task 5.
5. An unknown theme name in the config or the environment falls back to Dark. Tested in Task 6.

---

### Task 1: Studio Stage tokens in core

**Files:**
- Create: `neothesia-core/src/design/studio.rs`
- Modify: `neothesia-core/src/design/mod.rs` (add `pub mod studio;`)

**Interfaces:**
- Produces:
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub struct Rgba { pub r: u8, pub g: u8, pub b: u8, pub a: u8 }`, with `pub const fn hex(rgb: u32) -> Rgba` (opaque) and `pub const fn alpha(self, a: u8) -> Rgba`.
  - `pub struct Palette { bg, sidebar, surface, surface_raised, surface_hover, border, track, text, text_muted, accent, accent_hover, on_accent, accent_text, accent_soft, success, warning, danger, info, focus_ring, scrim }`. All fields are `pub Rgba`.
  - `pub const DARK: Palette`, `pub const LIGHT: Palette`, `pub const HIGH_CONTRAST: Palette`.
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)] pub enum ThemeKind { #[default] Dark, Light, HighContrast }`, with `pub fn palette(self) -> &'static Palette`, `pub fn id(self) -> &'static str` ("dark", "light", "high_contrast") and `pub fn from_id(s: &str) -> Option<ThemeKind>`.
  - `pub const NOTE_PALETTE: [Rgba; 8]`, in this order: amber, blue, coral, teal, violet, lime, pink, sand.
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq)] pub enum Family { Sora, Inter }`.
  - `#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)] pub enum TextStyle { Display, H1, H2, H3, Body, BodyStrong, Small, Caption, Overline }`, with `pub fn spec(self) -> TypeSpec`.
  - `#[derive(Clone, Copy, Debug, PartialEq)] pub struct TypeSpec { pub family: Family, pub weight: u16, pub size: f32, pub line_height: f32, pub tracking_em: f32, pub uppercase: bool }`.
  - Metric modules: `pub mod space` (`S4, S8, S12, S16, S20, S24, S32, S40, S48, S64`, plus `PAGE_X = 56.0`, `PAGE_TOP = 44.0`, `CARD_GAP = 24.0`, `CARD_PAD = 28.0`); `pub mod radius` (`CHIP = 8.0`, `CONTROL = 12.0`, `CARD = 18.0`, `HERO = 24.0`, `FULL = 9999.0`); `pub mod size` (`CONTROL_PRIMARY = 56.0`, `CONTROL = 48.0`, `CONTROL_COMPACT = 44.0`, `HIT_MIN = 44.0`, `SIDEBAR = 300.0`, `SIDEBAR_RAIL = 104.0`, `RAIL_BELOW_WIDTH = 1600.0`); `pub mod motion` (`HOVER_MS = 120`, `PRESS_MS = 90`, `PRESS_SCALE = 0.98`, `PANEL_MS = 180`, `PAGE_MS = 220`, `PAGE_SLIDE = 16.0`).
  - `pub fn contrast_ratio(a: Rgba, b: Rgba) -> f32` (WCAG 2 relative luminance, alpha ignored).

- [ ] **Step 1: Write the failing tests** in `studio.rs` `#[cfg(test)] mod tests`:
  - `dark_values_match_spec`: `DARK.bg == Rgba::hex(0x141416)`, `DARK.accent == Rgba::hex(0xF2A93B)`, `DARK.on_accent == Rgba::hex(0x1A1200)`, `LIGHT.accent_text == Rgba::hex(0x8F5300)`, `HIGH_CONTRAST.focus_ring == Rgba::hex(0xFFFFFF)`, `DARK.scrim == Rgba::hex(0x000000).alpha(153)` (60%).
  - `text_tokens_meet_contrast`: for each theme, each of `text, text_muted, accent_text, success, warning, danger, info` against each of `bg, sidebar, surface, surface_raised` has `contrast_ratio >= 4.5`. Also `on_accent` against `accent` is at least 4.5.
  - `note_palette_order`: `NOTE_PALETTE[0] == hex(0xF2A93B)` and `NOTE_PALETTE[7] == hex(0xE6D3A3)`.
  - `type_scale_matches_spec`: `Display` → (Sora, 800, 72.0, 74.0, -0.04, false); `Body` → (Inter, 400, 20.0, 28.0, 0.0, false); `Overline` → (Inter, 600, 16.0, 20.0, 0.12, true); `Caption.size == 16.0`; no style is smaller than 16.
  - `theme_ids_round_trip`: `from_id(k.id()) == Some(k)` for all three kinds, and `from_id("nope") == None`.
- [ ] **Step 2: Run:** `cargo test -p neothesia-core design::studio`. Expected: FAIL (module missing).
- [ ] **Step 3: Implement** `studio.rs` with every value from the spec's colour table (the alpha tokens: Dark scrim `alpha(153)`, Light scrim `#1B1A17` `alpha(102)`, High-contrast scrim `alpha(204)`) and the type table. Use H1 tracking −0.02 and H2/H3 0.0. Use the weight 500 the spec allows for `Small`.
- [ ] **Step 4: Run** the tests again. Expected: PASS. If a contrast assertion fails, **don't change the value silently**: stop and report the pair and its ratio for the controller's decision.
- [ ] **Step 5: Commit:** `feat(design): Studio Stage tokens (palettes, note colours, type, metrics)`.

### Task 2: Remap the old palette onto Studio Stage Dark

**Files:**
- Modify: `neothesia-core/src/design/mod.rs` (`pub mod colors` only)

**Interfaces:**
- Consumes: `studio::DARK` from Task 1.
- Produces: the same `colors::*` constant names and types as today (`(u8, u8, u8)`), with new values. Callers are unchanged.

- [ ] **Step 1: Write the failing test** `old_names_alias_studio_dark` in `design/mod.rs` tests: `colors::BACKGROUND == rgb(DARK.bg)`, `colors::PRIMARY == rgb(DARK.accent)`, `colors::ON_SURFACE == rgb(DARK.text)`, `colors::ON_SURFACE_VARIANT == rgb(DARK.text_muted)`, `colors::SURFACE_CONTAINER == rgb(DARK.surface)`, `colors::OUTLINE_VARIANT == rgb(DARK.border)`, `colors::ERROR == rgb(DARK.danger)`. Here `rgb` is a test helper `(r, g, b)`.
- [ ] **Step 2: Run** `cargo test -p neothesia-core design::tests`. Expected: FAIL.
- [ ] **Step 3: Set the constants.** BACKGROUND, SURFACE, SURFACE_DIM → `#141416`. SURFACE_CONTAINER_LOWEST → `#0F0F11`. LOW → `#19191C`. SURFACE_CONTAINER → `#1E1E22`. HIGH → `#25252A`. HIGHEST → `#2B2B31`. PRIMARY, PRIMARY_CONTAINER, PRIMARY_FIXED → `#F2A93B`. PRIMARY_DIM, PRIMARY_FIXED_DIM → `#E0952A`. SECONDARY → `#7AA7FF`. SECONDARY_DIM → `#4F7FD9`. SECONDARY_CONTAINER → `#2B4A80`. TERTIARY → `#FF7A59`. TERTIARY_DIM → `#E5603F`. TERTIARY_CONTAINER → `#B8452A`. ON_SURFACE, ON_BACKGROUND → `#F2F0EC`. ON_SURFACE_VARIANT → `#A3A09A`. ERROR → `#FF5A5F`. ERROR_DIM → `#D9434A`. ERROR_CONTAINER → `#7A1F22`. OUTLINE → `#77746E`. OUTLINE_VARIANT → `#3A3A41`. Mark the module `#[deprecated]`-style in a doc comment only: no attribute, since that would flood warnings. The doc comment says new code uses `studio`.
- [ ] **Step 4: Run** the tests. Expected: PASS. Then `cargo build -p neothesia`. Expected: builds.
- [ ] **Step 5: Commit:** `feat(design): old palette names now alias Studio Stage Dark`.

### Task 3: Bundle Sora and Inter weights

**Files:**
- Create: `assets/fonts/Sora-SemiBold.ttf`, `Sora-Bold.ttf`, `Sora-ExtraBold.ttf`, `Inter-Medium.ttf`, `Inter-SemiBold.ttf`, `assets/fonts/OFL-Sora.txt`, `assets/fonts/OFL-Inter.txt`, `tools/fonts/instance_fonts.sh`
- Modify: `neothesia/src/gfx/text.rs`

**Interfaces:**
- Produces: new `gfx::Font` variants `Sora600, Sora700, Sora800, Inter500, Inter600`, with `Font::Body` still meaning Inter 400. Also `pub fn font_for(family: studio::Family, weight: u16) -> Font`, which maps to the nearest bundled weight (Sora: ≤650 → 600, ≤750 → 700, else 800; Inter: ≤450 → Body, ≤550 → 500, else 600). Existing `Headline`/`Body` behave exactly as now.

- [ ] **Step 1: Cut static instances.** `instance_fonts.sh` downloads `ofl/sora/Sora[wght].ttf`, `ofl/inter/Inter[opsz,wght].ttf` and both `OFL.txt` files from `https://raw.githubusercontent.com/google/fonts/main/`. It then runs `fonttools varLib.instancer` (pip `fonttools`) at `wght=600/700/800` for Sora and `wght=500/600, opsz=14` for Inter. Run it and check each output TTF opens (`python3 -c "from fontTools.ttLib import TTFont; TTFont(p)"`).
- [ ] **Step 2: Write the failing tests** in `gfx/text.rs` tests:
  - `new_fonts_are_registered`: for each new variant, `measure("Clair de Lune", f, 72.0).width > 0.0`.
  - `weights_differ`: `measure("Clair de Lune", Font::Sora800, 72.0).width != measure("Clair de Lune", Font::Inter600, 72.0).width`.
  - `font_for_maps_weights`: `font_for(Sora, 800) == Font::Sora800`, `font_for(Inter, 400) == Font::Body`, `font_for(Inter, 600) == Font::Inter600`.
  - `fallback_glyphs_have_width` (Review Focus 1): `measure("★", Font::Sora700, 40.0).width > 0.0`, and `measure("Für Elise 夜曲", Font::Inter500, 40.0).width > measure("Für Elise", Font::Inter500, 40.0).width`.
- [ ] **Step 3: Run** `cargo test -p neothesia gfx::text`. Expected: FAIL.
- [ ] **Step 4: Implement.** Add `include_bytes!` for each TTF and register each family name (`"sora-600"` … `"inter-600"`) with `with_fallbacks`. Sora families fall back to Inter, then egui's fallbacks.
- [ ] **Step 5: Run** the tests. Expected: PASS.
- [ ] **Step 6: Commit:** fonts, licences, script and code, `feat(gfx): bundle Sora 600-800 and Inter 500-600`.

### Task 4: Styled text, ellipsis and wrapping

**Files:**
- Create: `neothesia/src/gfx/text_style.rs` (re-exported from `gfx`)
- Modify: `neothesia/src/gfx/mod.rs` (re-export)

**Interfaces:**
- Consumes: `studio::{TextStyle, TypeSpec}` (Task 1), `font_for` and `measure` (Task 3).
- Produces:
  - `pub fn text_width(text: &str, style: TextStyle) -> f32`.
  - `pub fn draw_styled(text: &str, x: f32, top: f32, style: TextStyle, color: Color) -> f32`. Draws in the line box `[top, top + line_height]`, with the glyphs vertically centred in it. Applies `uppercase` and tracking (`tracking_em * size`, via egui `TextFormat::extra_letter_spacing`). Returns the drawn width.
  - `pub fn ellipsize(text: &str, style: TextStyle, max_w: f32) -> Cow<'_, str>`.
  - `pub fn wrap_lines(text: &str, style: TextStyle, max_w: f32, max_lines: Option<usize>) -> Vec<String>`. Greedy wrap on whitespace. A word wider than `max_w` is broken at character boundaries. When `max_lines` cuts text off, the last kept line is ellipsized.
  - `pub fn draw_wrapped(text: &str, x: f32, top: f32, max_w: f32, style: TextStyle, color: Color, max_lines: Option<usize>) -> f32`. Returns the height used (`lines × line_height`).
  - `pub fn draw_styled_ellipsized(text: &str, x: f32, top: f32, max_w: f32, style: TextStyle, color: Color) -> f32`.

- [ ] **Step 1: Write the failing tests:**
  - `ellipsize_keeps_fitting_text`: `ellipsize("Canon in D", Body, 1000.0) == "Canon in D"`.
  - `ellipsize_trims_and_fits`: for `"Gymnopédie No. 1 — Lent et douloureux"` at 200.0, the result ends with `'…'` and `text_width(result) <= 200.0`.
  - `ellipsize_degenerate_widths` (Review Focus 2): widths `0.0`, `-5.0` and `text_width("…") - 1.0` all give `""`. `ellipsize("夜曲夜曲夜曲夜曲", Body, 60.0)` doesn't panic and ends with `'…'`.
  - `wrap_respects_width`: every line of `wrap_lines(LOREMLESS, Body, 300.0, None)` has `text_width(line) <= 300.0`. Use the real copy `"Connect your keyboard with a USB cable, then press any key to check it works."`.
  - `wrap_breaks_long_words` (Review Focus 3): `wrap_lines("/home/user/Music/Songs/very_long_folder_name/another/file.mid", Body, 200.0, None)` gives more than one line, every line is ≤ 200.0, and joining the lines reproduces the input.
  - `wrap_max_lines_ellipsizes`: with `Some(2)` on the long copy above at 200.0, there are 2 lines and the second ends with `'…'`.
  - `uppercase_style_measures_uppercase`: `text_width("continue", Overline) == text_width("CONTINUE", Overline)`.
- [ ] **Step 2: Run** `cargo test -p neothesia gfx::text_style`. Expected: FAIL.
- [ ] **Step 3: Implement.** Measure through the same headless-capable path `measure` uses. `ellipsize` binary-searches over char indices.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(gfx): text styles with ellipsis and wrapping`.

### Task 5: Layout rectangles

**Files:**
- Create: `neothesia/src/ui/layout.rs`
- Modify: `neothesia/src/ui/mod.rs` (`pub mod layout;`)

**Interfaces:**
- Produces: `#[derive(Clone, Copy, Debug, PartialEq, Default)] pub struct Rect { pub x: f32, pub y: f32, pub w: f32, pub h: f32 }`, with:
  - `new(x, y, w, h)`, `right()`, `bottom()`, `contains(px, py) -> bool`, `inset(d)`, `inset_xy(dx, dy)`, all returning `Rect`.
  - `split_top(h) -> (Rect, Rect)`, `split_bottom(h)`, `split_left(w)`, `split_right(w)`: the first rect is the taken part, the second is the rest.
  - `rows(n: usize, gap: f32) -> Vec<Rect>` and `columns(weights: &[f32], gap: f32) -> Vec<Rect>`.
  - `grid(cols: usize, cell_h: f32, gap_x: f32, gap_y: f32, count: usize) -> Vec<Rect>`.
  - `centered(w, h) -> Rect` and `align(w, h, ax: Align, ay: Align) -> Rect`, with `pub enum Align { Start, Center, End }`.
  - Sizes never go negative: every result clamps `w` and `h` at 0.

- [ ] **Step 1: Write the failing tests:**
  - `columns_follow_weights`: `Rect::new(0., 0., 1000., 100.).columns(&[1.1, 0.9, 1.0], 20.0)` gives x = [0, 372, 680] and w = [352, 288, 320] (within 0.01). The 960 px left after gaps is shared by weight.
  - `rows_split_evenly`: `Rect::new(0., 0., 100., 320.).rows(3, 10.0)` gives h = 100 each, at y = [0, 110, 220].
  - `split_top_takes_from_top`: `Rect::new(0., 0., 100., 100.).split_top(30.)` gives `(Rect(0,0,100,30), Rect(0,30,100,70))`.
  - `oversized_split_clamps` (Review Focus 4): `split_top(150.)` on a 100-high rect gives `(h = 100, h = 0)`. `inset(80.)` on a 100×100 rect gives w = 0 and h = 0. `columns(&[1., 1.], 500.)` on w = 100 gives both w = 0.
  - `grid_wraps_rows`: `Rect::new(0., 0., 400., 1000.).grid(2, 50., 20., 10., 3)` gives the third cell at `(0, 60, 190, 50)`.
  - `align_end`: `Rect::new(0., 0., 100., 100.).align(20., 10., Align::End, Align::Center)` gives `(80, 45, 20, 10)`.
- [ ] **Step 2: Run** `cargo test -p neothesia ui::layout`. Expected: FAIL.
- [ ] **Step 3: Implement.**
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit:** `feat(ui): layout rectangles`.

### Task 6: Active theme at runtime

**Files:**
- Create: `neothesia/src/ui/theme.rs`
- Modify: `neothesia/src/ui/mod.rs`, `neothesia/src/gfx/color.rs` (`impl From<Rgba> for Color`), `neothesia-core/src/config/model.rs` and `config/mod.rs` (new field), and the app startup in `neothesia/src/app.rs` or `main.rs`, wherever config is loaded.

**Interfaces:**
- Consumes: `studio::{ThemeKind, Palette, Rgba}`.
- Produces:
  - `pub fn theme() -> &'static Palette`.
  - `pub fn theme_kind() -> ThemeKind` and `pub fn set_theme_kind(k: ThemeKind)`, backed by a thread-local or atomic, default `Dark`.
  - `pub fn c(token: Rgba) -> Color`, a short conversion helper for draw calls.
  - `pub fn resolve_theme(config_value: &str, env_value: Option<&str>, dev_themes_enabled: bool) -> ThemeKind`.
  - Config: `ui_theme: String` with serde default `"dark"`, plus a getter and setter.

  The rules for `resolve_theme`:
  - `SONICTHESIA_THEME` (env), when set to a valid id, wins.
  - Otherwise the config value is used.
  - Light and High contrast are honoured only when `dev_themes_enabled` is true, that is when `SONICTHESIA_DEV_THEMES=1` is set (Decision 3). Otherwise the result is Dark.
  - An unknown value gives Dark.

- [ ] **Step 1: Write the failing tests:**
  - `resolve_defaults_to_dark`: `resolve_theme("dark", None, false) == Dark`.
  - `resolve_unknown_is_dark` (Review Focus 5): `resolve_theme("purple", Some("nope"), true) == Dark`.
  - `light_hidden_without_dev_flag`: `resolve_theme("light", None, false) == Dark`, and with `true` it is `Light`.
  - `env_wins`: `resolve_theme("dark", Some("high_contrast"), true) == HighContrast`.
  - `config_round_trips_ui_theme`: serialising and deserialising a config without the field yields `"dark"`.
  - `color_from_rgba`: `Color::from(Rgba::hex(0xF2A93B))` has components `(242/255, 169/255, 59/255, 1.0)`.
- [ ] **Step 2: Run** `cargo test -p neothesia ui::theme` and `cargo test -p neothesia-core config`. Expected: FAIL.
- [ ] **Step 3: Implement**, and call `set_theme_kind(resolve_theme(...))` once at startup after the config loads.
- [ ] **Step 4: Run** the tests. Expected: PASS. Run `cargo build -p neothesia`.
- [ ] **Step 5: Commit:** `feat(ui): active theme with dev-only Light and High contrast`.

### Task 7: Sweep old-palette literals onto the aliases

**Files:**
- Modify: any `.rs` file under `neothesia/src` that spells an Obsidian palette colour as a literal.

**Interfaces:**
- Consumes: `neothesia_core::design::colors::*` (Task 2).

- [ ] **Step 1: List the literals.** Search `neothesia/src` for these exact values, in any of the `from_rgba(r, g, b, …)`, `Color::new(r/255.…)`, `from_hex(0x…)` or `"#…"` forms: `db90ff (219,144,255)`, `d277ff (210,119,255)`, `d37bff (211,123,255)`, `cb66fe (203,102,254)`, `5f9eff (95,158,255)`, `ff6e80 (255,110,128)`, `ff6e84 (255,110,132)`, `0e0e13 (14,14,19)`, `131318 (19,19,24)`, `19191f (25,25,31)`, `1f1f26 (31,31,38)`, `25252c (37,37,44)`, `f8f5fd (248,245,253)`, `acaab1 (172,170,177)`, `48474d (72,71,77)`, `76747b (118,116,123)`. Save the list (file:line:value) in the commit message body.
- [ ] **Step 2: Replace each one** with the matching `colors::` alias through the file's existing colour helper, keeping the alpha. Change nothing else. Leave a literal alone if it isn't an exact match.
- [ ] **Step 3: Verify:** the search from Step 1 returns nothing, and `cargo build -p neothesia` and `cargo test -p neothesia` pass.
- [ ] **Step 4: Commit:** `refactor: route old-palette literals through design aliases`.

### Task 8: Screenshot harness spike and type specimen

**Files:**
- Create: `neothesia/src/ui/specimen.rs` (draws the specimen through the `gfx` shim), a harness entry point (an example `neothesia/examples/snapshot.rs` or a test behind feature `snapshot`, the implementer's call), `docs/superpowers/notes/2026-12-20-screenshot-harness.md`, and `design/studio-stage/0a/specimen-{dark,light,high_contrast}.png`.
- Modify: `neothesia/Cargo.toml` (an off-by-default `snapshot` feature and/or dev-dependency `egui_kittest = { version = "0.38", features = ["wgpu"] }`).

**Interfaces:**
- Consumes: Tasks 1, 3, 4, 5 and 6.
- Produces:
  - `pub fn draw_specimen(area: ui::layout::Rect)`, which draws on the current theme:
    - every `TextStyle`, labelled with its name, size and weight;
    - a swatch per palette token, labelled;
    - the 8 note colours;
    - an ellipsized line and a 3-line wrapped paragraph in a 360-wide box, with the box outlined.
  - A command that writes a 1920×1080 PNG of it per theme, documented in the note.

- [ ] **Step 1: Write the specimen** with the layout helpers. It's a dev-only screen, not shipped in navigation.
- [ ] **Step 2: Spike the offscreen path (timebox: about 2 hours of effort).** Try egui_kittest with the wgpu renderer (a software adapter such as lavapipe or llvmpipe, installed via apt if needed). Run the shim inside the harness's UI closure with `gfx::begin_frame(ctx)`, `draw_specimen(...)` and `gfx::end_frame()`.
- [ ] **Step 3: If the offscreen path fails**, use the fallback from Decision 2 and record that it is the fallback. Add a hidden `--specimen` start flag that opens the specimen scene, run the app under `Xvfb :99 -screen 0 1920x1080x24` with `LIBGL_ALWAYS_SOFTWARE=1`, and capture with `import -window root` or `xwd`.
- [ ] **Step 4: Produce the three PNGs**, one per theme via `SONICTHESIA_DEV_THEMES=1 SONICTHESIA_THEME=…`.
- [ ] **Step 5: Write the note.** It records which path works, the exact commands, the packages installed, the time per screenshot, and the limits.
- [ ] **Step 6: Verify:** the three PNGs exist at 1920×1080 (`python3 -c "import struct;…"` or `file`), and tests and the build still pass with the feature off.
- [ ] **Step 7: Commit:** `feat(dev): type and colour specimen with screenshot harness`.

**Review gate for Task 8:** look at the three PNGs. Text renders in Sora and Inter at the right weights, tracking shows on Overline and Display, the ellipsis and wrapping stay inside the outlined box, and the light and high-contrast swatches read correctly.
