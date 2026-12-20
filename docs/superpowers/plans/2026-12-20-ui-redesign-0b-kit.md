# Batch 0b — Component Kit Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** One Studio Stage component kit (`neothesia/src/ui/kit/`) with focus, overlays, toasts, cover images and a dev-only Kit gallery, so that batches 0c–6 build screens only from kit parts.

**Architecture:** Immediate-mode functions on the existing `gfx` shim. Each component has two layers:
- a pure `paint_*` function that draws a given visual state; the gallery and the screenshots use it;
- an interactive wrapper that runs `interact()` (pointer, focus, keyboard, overlay blocking) and then calls the paint function.

Per-widget state lives in thread-local stores keyed by `WidgetId`:
- the animation tweens;
- the focus order;
- scroll offsets.

That state is pruned when a widget isn't drawn for a frame, and reset whenever the scene changes. The kit reads its colours from `theme()` on every frame, so a theme change applies immediately.

**Tech Stack:** Rust; eframe/egui 0.38 through `neothesia/src/gfx`; the `image` 0.25 crate (png and jpeg only) for covers; egui_kittest with wgpu for screenshots.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md`. It covers Foundation items 5 (Component kit, including Media) and 6 (Focus and input), elevation, motion, and decision 1 (the 0b gallery). The approved mockups are on the canvas https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf, boards "0b · Kit — controls / display / overlays & navigation". Copies of them are in `design/studio-stage/0b/` (Task 2 adds these).

## Global Constraints

- Colours come only from `crate::ui::theme::theme()` (`Palette`) and `NOTE_PALETTE`. Do not add hex literals in `ui/kit/`; the one exception is shadow colours, which are defined in `studio::shadow`.
- Text comes only from `draw_styled` / `draw_styled_ellipsized` / `draw_wrapped` with a `TextStyle`, and nothing is smaller than `Caption` (16 px). Any text that can be too long ends in "…"; it never overflows its rect.
- Sizes and spacing come from tokens:
  - controls are 56 / 48 / 44 px tall;
  - the minimum hit area is 44 px;
  - radii: chip 8, control 12, card 18, hero 24, pill FULL;
  - spacing uses the `space::*` constants.
- Motion and focus:
  - hover lasts 120 ms; press is 90 ms at scale 0.98; panels take 180 ms;
  - when reduce motion is on, every tween snaps to its end;
  - the focus ring is 2 px of `focus_ring` with a 2 px gap in the surface colour behind it, and shows only after keyboard input;
  - disabled widgets draw at 40% opacity and ignore input.
- Elevation:
  - in Dark and High contrast, cards have no shadow;
  - popovers, menus and dialogs get a shadow (0, 16, blur 48, black 50%) plus a 1 px `border` hairline;
  - Light cards get a shadow (0, 1, blur 3, black 6%).
- The scrim behind a dialog is the `scrim` token.
- Toasts:
  - they stack at the bottom right;
  - info, success and warning disappear after 4 s; errors stay until closed.
- The app runs unchanged. No existing screen changes look, except toasts, which move to the kit (Task 10). `cargo test -p neothesia -p neothesia-core` passes. Clippy adds no new warnings in the files touched.
- Unicode escapes for non-ASCII in Rust tests (`\u{2026}`), because of `every_character_in_the_ui_has_a_glyph`.
- Commits end with
  ```
  Co-Authored-By: <your model name> <noreply@anthropic.com>
  Claude-Session: https://claude.ai/code/session_01TU13owMMyrdF9chVqB47Dp
  ```
  No model names go anywhere else.
- Branch `claude/funny-einstein-1bzwur`.

## Review Focus

1. **Mouse and keyboard together.**
   - A click hides the focus ring, and moves focus to the clicked widget if it can take focus.
   - Hovering never moves focus.
   - Tab after a click continues from the clicked widget. (Task 2 tests.)
2. **An open overlay owns input.**
   - Pointer hover and clicks, Tab and arrows never reach the page under a dialog or menu.
   - Escape closes only the top overlay, and focus returns to the widget that opened it. (Task 9 tests.)
3. **Long text everywhere.** Button labels, row titles, chip labels, menu items, toast text and tab labels ellipsize inside their rect at every size. (Tests in Tasks 3, 6 and 9.)
4. **Bad or slow images.**
   - A missing, unreadable, non-image or very large file never panics and never blocks a frame; the card shows the generated cover.
   - A large image is downscaled to at most 1024 px on its long side. (Task 8 tests.)
5. **Theme switch and reduce motion at runtime.**
   - Dark → Light → High contrast changes every component on the next frame.
   - In High contrast the focus ring is white.
   - With reduce motion on, hover, press, panel and toast tweens reach their end state in the first frame. (Tasks 2 and 12; the gallery renders in all three themes.)

---

## File Structure

```
neothesia-core/src/design/studio.rs   + shadow module
neothesia/src/gfx/mod.rs              + draw_shadow, draw_arc, draw_image, upload_image
neothesia/src/gfx/input.rs            + Tab, Home, End, PageUp, PageDown, T, held keys
neothesia/src/ui/theme.rs             + reduce_motion flag
neothesia/src/ui/kit/
  mod.rs        begin_frame/end_frame/reset, re-exports
  id.rs         WidgetId
  input.rs      FrameInput (captured from gfx, injectable in tests)
  anim.rs       per-id tweens
  interact.rs   Interaction, Visual, Response, layers and pointer blocking
  focus.rs      focus manager
  icon.rs       vector icons
  button.rs     Task 3
  toggle.rs     Task 4  (toggle, checkbox, radio)
  text_input.rs Task 4  (text field, search field)
  segmented.rs  Task 5  (segmented, slider, stepper)
  display.rs    Task 6  (card, list row, chip, badge, avatar, stars, empty state, skeleton)
  progress.rs   Task 7  (bar, ring, weekly bar chart)
  images.rs     Task 8  (ImageCache, find_cover, generated cover)
  media.rs      Task 8  (MediaCard)
  overlay.rs    Task 9  (Overlays host, dialog, confirm, menu, select, tooltip)
  toast.rs      Task 10 (replaces ui/toast.rs drawing)
  containers.rs Task 11 (scroll area, tabs, nav item, sidebar panel, page header)
  gallery.rs    gallery pages (Task 2 skeleton, every component task adds its section)
neothesia/src/scene/kit_gallery.rs    dev-only scene
design/studio-stage/0b/               mockup copies and gallery PNGs
design/STUDIO_STAGE.md                Task 12
```

### Shared interfaces (Tasks 2–11 rely on these exact names)

```rust
// ui/kit/id.rs
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WidgetId(pub u64);
impl WidgetId {
    pub fn new(key: &str) -> Self;                 // stable hash (FxHash or std DefaultHasher with fixed keys)
    pub fn with(self, child: impl std::hash::Hash) -> Self;
}

// ui/kit/input.rs
#[derive(Clone, Default, Debug)]
pub struct FrameInput {
    pub pointer: (f32, f32),          // virtual canvas px
    pub primary_pressed: bool,        // went down this frame
    pub primary_down: bool,
    pub primary_released: bool,
    pub keys: Vec<KeyCode>,           // pressed this frame, no repeat
    pub shift: bool,
    pub wheel: (f32, f32),            // notches
    pub typed: String,
    pub backspaces: usize,
    pub now: f64,                     // seconds
}
pub fn input() -> FrameInput;         // clone of this frame's input

// ui/kit/mod.rs
pub fn begin_frame();                         // capture from gfx + virtual_resolution, then begin_frame_with
pub fn begin_frame_with(input: FrameInput);   // tests and gallery use this
pub fn end_frame();                           // prune unseen ids, commit focus order, overlay rects
pub fn reset();                               // forget focus, tweens, scroll, overlays (scene change)

// ui/kit/interact.rs
#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Visual {
    pub hover: f32,      // 0..=1, tweened over HOVER_MS
    pub pressed: bool,
    pub focused: bool,   // focus ring visible (focused AND keyboard mode)
    pub disabled: bool,
    pub selected: bool,
}
#[derive(Clone, Copy, Default, Debug)]
pub struct Response { pub clicked: bool, pub hovered: bool, pub focused: bool, pub visual: Visual }
pub fn interact(id: WidgetId, rect: Rect, enabled: bool, focusable: bool) -> Response;
// clicked = press-and-release inside rect, or Enter/Space while focused.
// Pointer is ignored when the point lies under a higher layer's rect from the previous frame.
pub enum Layer { Page, Overlay, Toast }
pub fn with_layer<R>(layer: Layer, f: impl FnOnce() -> R) -> R;
pub fn block_rect(rect: Rect);        // registers a pointer-blocking rect on the current layer
pub fn modal_rect(rect: Rect);        // like block_rect, and also confines Tab and arrow focus to widgets drawn inside the current layer

// ui/kit/focus.rs
pub fn is_focused(id: WidgetId) -> bool;
pub fn focus(id: WidgetId);           // programmatic, e.g. dialog default button
pub fn focused() -> Option<WidgetId>;
pub fn keyboard_mode() -> bool;
pub fn claim_keys(id: WidgetId, keys: &[KeyCode]); // the focused widget consumes these keys this frame
pub fn consume(key: KeyCode) -> bool; // true once if pressed this frame and not yet consumed

// ui/kit/anim.rs
pub fn tween(id: WidgetId, target: f32, duration_ms: u32) -> f32;  // linear-out-cubic; snaps when reduce motion

// ui/kit/focus ring helper (interact.rs)
pub fn paint_focus_ring(rect: Rect, radius: f32, gap_color: Color);
```

Each component exposes its props as `pub struct XxxProps<'a>` with `Default` where sensible. The interactive call is `pub fn xxx(id: WidgetId, rect: Rect, props: &XxxProps) -> Response`, and the pure painter is `pub fn paint_xxx(rect: Rect, visual: Visual, props: &XxxProps)`. Tasks below list only their deviations from this pattern.

---

### Task 1: Foundation leftovers — shadows, arcs, keys, test isolation

**Files:**
- Modify: `neothesia-core/src/design/studio.rs`, `neothesia/src/gfx/mod.rs`, `neothesia/src/gfx/input.rs`, `neothesia/src/ui/theme.rs`, `neothesia/src/ui/layout.rs`

**Interfaces:**
- Produces:
  - `studio::shadow::{Shadow, POPOVER, CARD_LIGHT}` with `pub struct Shadow { pub y: f32, pub blur: f32, pub alpha: f32 }`. POPOVER = (16, 48, 0.50); CARD_LIGHT = (1, 3, 0.06). The colour is black.
  - `gfx::draw_shadow(x, y, w, h, radius: f32, s: studio::shadow::Shadow)`. Use `egui::epaint::Shadow { offset, blur, spread: 0, color }.as_shape(rect, corner)`.
  - `gfx::draw_arc(cx, cy, r, start_rad, sweep_rad, thickness, color)`: a stroked `PathShape` polyline with at least 64 segments for a full turn and round ends.
  - `KeyCode::{Tab, Home, End, PageUp, PageDown, T}`.
  - `gfx::is_key_down(KeyCode) -> bool`.
  - `theme::{reduce_motion() -> bool, set_reduce_motion(bool)}` on an `AtomicBool`. It is set at startup from the env var `SONICTHESIA_REDUCE_MOTION=1`, in `context.rs` next to the theme call. There is no config field yet; that comes in batch 5.

- [ ] **Step 1: Write the failing tests.**
  - `studio.rs`: `shadow_tokens_match_spec` asserts the POPOVER and CARD_LIGHT values above.
  - `input.rs`: `new_keys_map_to_egui` asserts that Tab, Home, End, PageUp, PageDown and T map to `egui::Key::{Tab, Home, End, PageUp, PageDown, T}`.
  - `layout.rs` (the parked 0a items):
    - `split_left_and_right_partition_width`: for `Rect::new(0,0,100,50)`, `split_left(30)` gives widths 30 and 70, and `split_right(30)` gives 70 and 30.
    - `split_bottom_partitions_height`.
    - `contains_includes_edges_excludes_outside`.
    - `centered_places_child_in_middle`: `Rect::new(0,0,100,100).centered(20,10)` equals `Rect::new(40,45,20,10)`. This replaces the tautological centring test.
  - `theme.rs`: `active_kind_round_trips` must not touch the real atomic. Run it under `with_theme`, or test `ThemeKind::from_id(kind.id())` instead.
- [ ] **Step 2:** Record the clippy baseline: `cargo clippy -p neothesia 2>&1 | grep -c warning` (313 at 0a end). Then run `cargo test -p neothesia-core shadow_tokens` and `cargo test -p neothesia layout`. Expect a FAIL with unresolved names.
- [ ] **Step 3:** Implement the interfaces above. `draw_shadow` and `draw_arc` go through `paint()` like the other shapes, so the camera and clip apply.
- [ ] **Step 4:** Run `cargo test -p neothesia -p neothesia-core`. Expect everything to pass.
- [ ] **Step 5:** Commit: "kit: shadow tokens, arcs, navigation keys, reduce-motion flag".

### Task 2: Kit core — ids, input, tweens, interaction, focus, gallery skeleton

**Files:**
- Create: `ui/kit/{mod,id,input,anim,interact,focus,gallery}.rs`, `scene/kit_gallery.rs`
- Modify: `ui/mod.rs` (add `pub mod kit;`), `scene/mod.rs`, `app.rs`
- Copy the approved mockups `KitControls/KitDisplay/KitOverlays.dc.html` into `design/studio-stage/0b/` (the controller supplies them).

**Interfaces:**
- Produces: everything in "Shared interfaces" above, plus the following.
  - Gallery API, in `ui/kit/gallery.rs`:
    ```rust
    #[derive(Clone, Copy, PartialEq, Eq, Debug)]
    pub enum GalleryPage { Controls, Display, Media, Overlays }
    impl GalleryPage { pub const ALL: [GalleryPage; 4]; pub fn id(self) -> &'static str; } // "controls", "display", "media", "overlays"
    pub fn draw_gallery(page: GalleryPage, area: Rect);
    ```
    Each page has a PageHeader-like title (H1) and a grid of `section(title, rect)` cards. Later tasks fill in the sections.
  - `scene/kit_gallery.rs`: `KitGalleryScene` implementing `PlyScene`.
    - PageDown and PageUp change the page.
    - T cycles the theme Dark → Light → HighContrast.
    - Escape sends `NeothesiaEvent::Back`.
    - The app starts in this scene only when `SONICTHESIA_DEV_KIT=1` is set at launch. There is no navigation entry to it.
  - App wiring:
    - In `app.rs`, `kit::begin_frame()` runs before `current_scene.render`, and `kit::end_frame()` runs after the toasts.
    - Every `self.current_scene = …` becomes `self.set_scene(…)`, which calls `kit::reset()`.
  - Snapshot test `write_kit_gallery_pngs` (ignored, the same harness as `ui/specimen.rs`). For every page and every theme it writes `design/studio-stage/0b/gallery-<page>-<theme>.png`. Each frame is rendered with `kit::begin_frame_with(FrameInput::default())`, and `kit::reset()` runs between pages.

- [ ] **Step 1: Write the failing tests** in `ui/kit/focus.rs` and `interact.rs`. Each test drives frames through `begin_frame_with(..)`, then the widget calls, then `end_frame()`. Use a test helper `fn frame(input: FrameInput, f: impl FnMut())`.
  - `tab_moves_through_widgets_in_draw_order`: three focusable ids a, b, c. Tab, Tab, Tab focuses a, then b, then c; one more Tab wraps to a. Shift+Tab from a goes to c.
  - `focus_ring_only_after_keyboard`: after a Tab, `visual.focused` is true. After a primary press anywhere it is false, while `focused()` stays on the clicked focusable widget.
  - `hover_never_moves_focus`.
  - `enter_and_space_click_focused_widget`: Enter gives `clicked` on the focused id only; Space does the same.
  - `click_is_press_and_release_inside`: press inside, release outside gives no click. Press inside, release inside gives a click.
  - `disabled_widget_ignores_pointer_and_focus`: Tab skips it, and it never reports a click.
  - `arrow_keys_move_spatially`: a 2×2 grid of rects. Right from the top-left goes to the top-right, and Down from the top-left goes to the bottom-left. An unclaimed arrow with nothing in that direction leaves focus where it is.
  - `claimed_keys_do_not_navigate`: a focused id that calls `claim_keys(id, &[Left, Right])` keeps focus when Right is pressed, and `consume(Right)` returns true once.
  - `higher_layer_blocks_pointer_below`: a page widget under an Overlay `block_rect` from the previous frame never reports hover or click.
  - `tween_reaches_target_and_snaps_with_reduce_motion`: with `set_reduce_motion(true)`, `tween` returns the target on the first call. Restore the flag at the end.
  - `unseen_ids_are_pruned`: an id not drawn for a frame loses its tween and its focus.
  - `reset_forgets_focus`.
- [ ] **Step 2:** Run `cargo test -p neothesia kit::`. Expect a FAIL because the module is missing.
- [ ] **Step 3: Implement.** Decisions the tests leave open:
  - Focus order is the order in which `interact(.., focusable=true)` was called in the previous frame.
  - Spatial arrow navigation picks the nearest rect centre within a 45° cone in the pressed direction, using the previous frame's rects.
  - Keyboard mode turns on with Tab or an arrow key and off with any primary press.
  - Tweens use `input().now`.
  - `paint_focus_ring` draws a rounded outline at `radius + 4`, 2 px wide, offset 4 px outward. The inner 2 px gap gets `gap_color`.
- [ ] **Step 4:** Run `cargo test -p neothesia -p neothesia-core`; expect a pass. Then run `cargo test -p neothesia write_kit_gallery_pngs -- --ignored`; expect 12 PNGs. They show titles and empty sections at this point.
- [ ] **Step 5:** Commit: "kit: core interaction, focus manager, gallery skeleton".

### Task 3: Icons and buttons

**Files:** Create `ui/kit/icon.rs` and `ui/kit/button.rs`; modify `gallery.rs` (Controls › Buttons, matching the mockup grid).

**Interfaces:**
- Consumes: Task 2.
- Produces:
  - `pub enum Icon { Play, Pause, Back, ChevronDown, ChevronRight, Check, Close, Search, Plus, Minus, Folder, Loop, Trash, Star, Info, Warning, Error, Settings, Music }`
  - `pub fn draw_icon(icon: Icon, cx: f32, cy: f32, size: f32, color: Color)`. Icons are stroked at `size/12` px with `draw_line`, `draw_circle_lines`, `draw_arc` and `draw_triangle`, on a 24-unit grid.
  - `pub enum ButtonKind { Primary, Secondary, Ghost, Danger }` and `pub enum ButtonSize { Large, Medium, Small }` (56/48/44).
  - `ButtonProps<'a> { label: &'a str, kind, size, icon: Option<Icon>, loading: bool, enabled: bool }`.
  - `button(id, rect, &ButtonProps) -> Response` and `paint_button(rect, Visual, &ButtonProps)`.
  - `pub fn button_width(props: &ButtonProps) -> f32`: the label width, plus the icon and 20 px padding on each side.
  - `icon_button(id, rect, icon, label_for_tooltip: &str, kind) -> Response`: a square button. The label is kept so tooltips and screen readers can use it later.
  - `play_button(id, cx, cy, diameter) -> Response`: a round amber button.
- Colours per kind:
  - Primary: `accent` background, `on_accent` text; hover uses `accent_hover`.
  - Secondary: transparent, with a 1 px `border` outline and `text`; hover fills with `surface_hover`.
  - Ghost: transparent, `text`; hover fills with `surface_hover`.
  - Danger: `danger` background with dark text. Use `on_accent`, and check contrast against `danger` with `contrast_ratio`; if it is under 4.5, use `bg` instead.
- Shared behaviour:
  - Pressed scales the rect to 0.98 around its centre.
  - Loading replaces the icon with a spinner: a 270° arc that rotates once per 800 ms, and is static when reduce motion is on. The label stays, and the button ignores clicks while loading.

- [ ] **Step 1: Failing tests.**
  - `button_width_grows_with_label`.
  - `long_label_is_ellipsized_within_rect`: in a 160 px wide button, the drawn label width is at most 160 − 40. Use `text_width` on the result of `ellipsize`.
  - `loading_button_does_not_click`.
  - `disabled_button_does_not_click`.
  - `danger_text_meets_contrast_in_all_themes`.
- [ ] **Step 2:** Run `cargo test -p neothesia kit::button`; expect a FAIL.
- [ ] **Step 3:** Implement. Fill in the gallery's Buttons section: the four kinds across six states, drawn with `paint_button` and an explicit `Visual`, then a row of sizes and icon buttons.
- [ ] **Step 4:** Tests pass. Render the gallery PNGs, then compare the dark controls page against the mockup's Buttons card.
- [ ] **Step 5:** Commit: "kit: icons and buttons".

### Task 4: Toggle, checkbox, radio, text field, search field

**Files:** Create `ui/kit/toggle.rs` and `ui/kit/text_input.rs`; add gallery sections to Controls › Inputs.

**Interfaces:**
- Consumes: Tasks 2 and 3 (`Icon::Check`, `Icon::Minus`, `Icon::Search`, `Icon::Close`).
- Produces:
  - `toggle(id, rect, on: &mut bool, label: &str, enabled) -> Response`. The track is 52×32 and the knob slides over PANEL_MS.
  - `pub enum Check { Off, On, Mixed }` and `checkbox(id, rect, state: &mut Check, label, enabled) -> Response`. A click goes Off → On and Mixed → On, and On → Off.
  - `radio_group(id, rect, options: &[&str], selected: &mut usize, enabled) -> Response`. It lays out vertically in 44 px rows, and Up/Down are claimed to move the selection.
  - `pub struct TextInput { pub text: String, max_chars: usize, placeholder: &'static str, allow: fn(char) -> bool }`, with `TextInput::new(max_chars, placeholder)` and `.allowing(f)`.
  - `text_field(id, rect, input: &mut TextInput, error: Option<&str>) -> Response`, where `Response.clicked` means Enter was pressed while focused. While the field is focused it claims Left, Right, Home, End, Space and the letter keys, so typing never navigates. The caret blinks every 530 ms and is static when reduce motion is on. Error state: an inset 2 px `danger` outline, with the helper text in Small `danger` below the rect.
  - `search_field(id, rect, input: &mut TextInput) -> Response`: pill shaped (radius FULL), with a search icon and a clear (×) icon button once the text is non-empty.
  - The fields take focus on click as well as Tab, and type only while focused. This uses the `typed` and `backspaces` values from `FrameInput`.

- [ ] **Step 1: Failing tests.**
  - `typing_only_when_focused`.
  - `max_chars_and_allow_filter`.
  - `space_types_in_field_not_activate`.
  - `clear_button_empties_search`.
  - `checkbox_cycle`.
  - `radio_arrows_change_selection`.
  - `toggle_flips_on_click_and_space`.
  - `long_text_scrolls_to_caret`: the text drawn inside the field never goes past the right edge, and the caret end stays visible.
- [ ] **Step 2:** Run `cargo test -p neothesia kit::toggle kit::text_input`; expect a FAIL.
- [ ] **Step 3:** Implement and add the gallery sections.
- [ ] **Step 4:** Tests pass, and the PNGs match the Inputs card of the mockup.
- [ ] **Step 5:** Commit: "kit: toggles and text inputs".

### Task 5: Segmented control, slider, stepper

**Files:** Create `ui/kit/segmented.rs`; add gallery sections.

**Interfaces:**
- Consumes: Task 2.
- Produces:
  - `segmented(id, rect, options: &[&str], selected: &mut usize) -> Response`. The selected segment is `accent` with `on_accent`, and the selection slides over PANEL_MS. When focused it claims Left and Right.
  - `slider(id, rect, value: &mut f32, range: RangeInclusive<f32>, step: f32, label: &str, format: fn(f32) -> String) -> Response`. The track is 6 px of `track` with an `accent` fill and a 24 px knob. Dragging or clicking on the track sets the value. Left and Right (claimed) move one step, and PageUp and PageDown move ten.
  - `stepper(id, rect, value: &mut i32, range: RangeInclusive<i32>, step: i32, format: fn(i32) -> String) -> Response`: − and + icon buttons with the value in between. Each button is disabled at its end of the range.

- [ ] **Step 1: Failing tests.**
  - `slider_clamps_and_steps` (Left at the minimum stays at the minimum).
  - `slider_drag_maps_pointer_to_value`.
  - `segmented_arrows_wrap_false`: Right on the last segment stays there.
  - `stepper_buttons_disable_at_bounds`.
- [ ] **Step 2–4:** Test cycle as above, then gallery and PNG check.
- [ ] **Step 5:** Commit: "kit: segmented control, slider, stepper".

### Task 6: Display — card, list row, chips, badge, avatar, stars, empty state, skeleton

**Files:** Create `ui/kit/display.rs`; add gallery Display sections.

**Interfaces:**
- Consumes: Tasks 2 and 3.
- Produces:
  - `paint_card(rect, elevated_light: bool)`: a `surface` fill with radius CARD. On the Light theme it adds the `CARD_LIGHT` shadow when `elevated_light` is set.
  - `card_section(rect, overline: &str) -> Rect`: paints the card and its overline title, and returns the content rect inside CARD_PAD.
  - `ListRowProps<'a> { leading: Leading<'a>, title: &'a str, subtitle: Option<&'a str>, trailing: Option<&'a str>, selected: bool, enabled: bool }`, where `pub enum Leading<'a> { None, Icon(Icon), Initial(char, usize /* NOTE_PALETTE index */) }`.
  - `list_row(id, rect, &ListRowProps) -> Response`. The row is 64 px; hover uses `surface_hover`; selected adds an inset 1 px `accent` hairline. The title and subtitle are ellipsized.
  - `pub enum ChipTone { Neutral, Accent, Success, Warning, Danger, Info }`.
  - `chip(rect_origin: (f32, f32), label: &str, tone: ChipTone, dot: bool) -> Rect`: 36 px high, pill shaped, filled with the tone colour at 14% alpha, with the tone colour as text. It returns the rect it drew. Labels longer than 240 px are ellipsized.
  - `chip_width(label, dot) -> f32`.
  - `badge_count(cx, cy, n: u32)`: shows "99+" above 99.
  - `badge_label(x, y, text) -> Rect`.
  - `avatar(cx, cy, d: f32, initials: &str, palette_index: usize, ring: Option<ChipTone>)`.
  - `star_rating(x, y, size: f32, filled: u8, of: u8)`. Filled stars use `accent`, and empty stars are outlined in `border`.
  - `empty_state(id, rect, icon: Icon, title: &str, body: &str, primary: Option<&str>, secondary: Option<&str>) -> EmptyStateResponse { primary: bool, secondary: bool }`. Everything is centred, and the body wraps to at most 420 px.
  - `skeleton_row(rect, widths: (f32, f32))`. It pulses between alpha 0.55 and 1.0 once per second, and is static when reduce motion is on.

- [ ] **Step 1: Failing tests.**
  - `chip_long_label_ellipsized_and_width_capped`.
  - `badge_caps_at_99_plus`.
  - `list_row_title_ellipsized`.
  - `empty_state_buttons_report_clicks`.
  - `card_shadow_only_on_light`: unit-test a helper `card_shadow(kind: ThemeKind) -> Option<Shadow>`.
- [ ] **Step 2–4:** Test cycle, gallery, and a PNG check against the mockup's Display board.
- [ ] **Step 5:** Commit: "kit: display components".

### Task 7: Progress bar, progress ring, weekly bar chart

**Files:** Create `ui/kit/progress.rs`; add gallery sections. Before drawing the chart, read the `dataviz` skill.

**Interfaces:**
- Consumes: Task 1 (`draw_arc`) and Task 2.
- Produces:
  - `progress_bar(rect, value: f32, tone: ChipTone, label: Option<&str>, value_text: Option<&str>)`: a 6 px track. The value is clamped to 0..=1, and the label row sits above the track.
  - `progress_ring(cx, cy, d: f32, value: f32, tone: ChipTone, center_text: &str, caption: Option<&str>)`: a 10 px stroke that starts at 12 o'clock and runs clockwise.
  - `bar_chart_week(rect, minutes: [u32; 7], day_labels: [&str; 7], today: usize)`:
    - Bars are `accent_soft`; today's bar is `accent`; days after today are `track`.
    - The minute value sits above each bar.
    - It is scaled to the maximum, with a floor of 1 so all-zero data doesn't divide by zero.
    - Zero-minute days draw a 4 px stub.

- [ ] **Step 1: Failing tests.**
  - `progress_clamps_out_of_range`.
  - `bar_heights_scale_to_max_and_handle_all_zero`: unit-test `fn bar_heights(minutes, max_h) -> [f32; 7]`.
  - `ring_sweep_matches_value`: unit-test `fn ring_sweep(value) -> f32` for values 0, 0.5, 1 and 1.4.
- [ ] **Step 2–4:** Test cycle, gallery, PNG check.
- [ ] **Step 5:** Commit: "kit: progress and weekly chart".

### Task 8: Cover images and MediaCard

**Files:**
- Create: `ui/kit/images.rs`, `ui/kit/media.rs`
- Modify: `neothesia/Cargo.toml` (`image = { version = "0.25", default-features = false, features = ["png", "jpeg"] }`), `gfx/mod.rs`
- Test images are written to a temp dir at test time by a helper using the `image` crate: `ok.png` (64×48), `wide.jpg` (2400×1000), `broken.png` (random bytes) and `notes.txt`. No binary fixtures are committed.
- Add a gallery Media page.

**Interfaces:**
- Consumes: Tasks 2, 6 and 7.
- Produces:
  - In `gfx`:
    - `pub struct ImageHandle(egui::TextureHandle)` with `size() -> (u32, u32)`.
    - `pub fn upload_image(name: &str, rgba: &[u8], w: u32, h: u32) -> ImageHandle`, using the frame painter's `ctx().load_texture` with linear filtering.
    - `pub fn draw_image_cover(img: &ImageHandle, x, y, w, h, radius: f32, tint: Color)`. It centre-crops through UVs to fill the rect, and clips to the rounded corners. Use a `RectShape` with a texture fill (in egui 0.38, `RectShape::filled(..).with_texture(id, uv)`; check the exact API before writing).
  - `pub fn find_cover(midi_path: &Path) -> Option<PathBuf>`. It looks first for the same stem with `.png`, `.jpg` or `.jpeg`, then for `cover.*` or `folder.*` in the same directory. Matching is case-insensitive on the extension and the name. It does no other I/O than reading the directory.
  - `pub enum CoverState { Loading, Ready(gfx::ImageHandle), Missing }`.
  - `pub struct ImageCache`:
    - `ImageCache::new(max_textures: usize)`; the default is 128.
    - `request(&mut self, path: &Path) -> &CoverState`.
    - `poll(&mut self)` is called once per frame. It receives decoded images from the worker and uploads at most 4 per frame.
    - One background worker thread (std mpsc) decodes the files and downscales the long side to 1024 px with `image::imageops::thumbnail` or `resize(Triangle)`.
    - Failures become `Missing`, silently; the reason goes to `log::debug!`.
    - Eviction is least-recently-used beyond `max_textures`.
    - The cache lives in `Context` as `pub images: ImageCache`, and `app.rs` calls `poll()` each frame.
  - `pub fn paint_generated_cover(rect: Rect, radius: f32, seed: &str)`:
    - It is deterministic for a given seed: FNV-1a hash → `NOTE_PALETTE` index.
    - The background is that colour at 18% over `surface_raised`.
    - It draws 9–14 rounded vertical note bars in the colour at 70–100% alpha. Their x, length and y come from the hash, like falling notes, and they are clipped to the rect.
  - `MediaCardProps<'a> { cover: Option<&'a CoverState>, seed: &'a str, title: &'a str, subtitle: Option<&'a str>, meta: &'a [(&'a str, ChipTone)], trailing: Option<&'a str>, progress: Option<f32>, aspect: f32 /* image w/h, default 16/10 */ }`.
  - `media_card(id, rect, &MediaCardProps) -> Response` and `paint_media_card(rect, Visual, &MediaCardProps)`:
    - The image fills the top of the card at `rect.w / aspect` height, with card radius on the top corners.
    - While loading it shows the generated cover with the skeleton pulse; when Missing or None it shows the generated cover.
    - Below the image: the title in BodyStrong (one line, ellipsized), the subtitle in Small `text_muted`, a meta chip row that drops chips that don't fit, and the trailing text on the right.
    - An optional 4 px progress bar sits at the very bottom.
    - Hover lifts the card by 2 px and swaps `surface` for `surface_hover`.

- [ ] **Step 1: Failing tests.**
  - `find_cover_prefers_same_stem_then_cover_then_folder`: uses a temp dir.
  - `find_cover_none_when_absent`.
  - `cache_missing_file_becomes_missing`, `cache_broken_png_becomes_missing` and `cache_text_file_becomes_missing`. These use a decode-only path, `fn decode(path) -> Result<RgbaImage, String>`, tested without egui.
  - `large_image_downscaled_to_1024`.
  - `generated_cover_is_deterministic`: unit-test `fn cover_seed(seed) -> (usize, [NoteBar; N])` so it returns the same result twice and a different result for a different seed.
  - `lru_evicts_oldest_beyond_cap`: test the cache's bookkeeping with a fake upload closure.
- [ ] **Step 2–4:** Test cycle. The gallery Media page shows four cards in a 4-column grid:
  - a real image: a gradient generated in code and uploaded with `upload_image`, so the snapshot needs no file;
  - a loading card;
  - a missing card;
  - a long title.
  Run the PNG check.
- [ ] **Step 5:** Commit: "kit: cover images and media card".

### Task 9: Overlays — host, dialog, confirm, menu, select, tooltip

**Files:** Create `ui/kit/overlay.rs`; add gallery Overlays sections.

**Interfaces:**
- Consumes: Tasks 2, 3 and 6.
- Produces:
  - `pub struct Overlays`, owned by each scene that needs it:
    - `open_dialog(DialogSpec)`, `open_confirm(ConfirmSpec)`, `open_menu(MenuSpec)`;
    - `is_open() -> bool`;
    - `handle_escape(&mut self) -> bool`: closes the top overlay and returns true, or returns false when nothing is open, so the scene then goes Back;
    - `draw(&mut self) -> Option<OverlayResult>`, called last in the scene's render, inside `with_layer(Layer::Overlay, ..)`.
  - `DialogSpec { title: String, body: String, primary: String, secondary: Option<String>, danger: bool, icon: Option<Icon> }`.
  - `ConfirmSpec` is a `DialogSpec` with danger set. Focus starts on the safe choice (secondary, or "Cancel").
  - `MenuSpec { anchor: Rect, items: Vec<MenuItem> }` with `MenuItem { label: String, shortcut: Option<String>, danger: bool, separator_before: bool, enabled: bool }`.
  - `pub enum OverlayResult { DialogPrimary, DialogSecondary, DialogDismissed, MenuChose(usize), MenuDismissed }`.
  - Opening an overlay remembers `focus::focused()` and restores it on close.
  - Dialogs:
    - a full-screen `scrim` that blocks input (`modal_rect`);
    - 520 px wide, radius HERO, on `surface_raised`, with the POPOVER shadow and a `border` hairline;
    - fade and scale 0.98 → 1 over PANEL_MS;
    - a click on the scrim dismisses only non-danger dialogs.
  - Menus:
    - placed below the anchor and flipped above it when they don't fit, clamped to the 1920×1080 canvas;
    - items are 44 px high; Up and Down are claimed, Enter chooses;
    - a click outside dismisses the menu, and that click is not passed through to the page.
  - `select(id, rect, options: &[&str], selected: usize, overlays: &mut Overlays) -> Option<usize>`: draws the closed field with ChevronDown, opens a menu anchored to it, and returns the new selection once chosen. Track which select opened the menu with a `WidgetId` stored in `Overlays`.
  - `tooltip(id: WidgetId, anchor: Rect, text: &str)`:
    - shown when `id` has been hovered for 500 ms, or at once while `id` has keyboard focus;
    - on the `text` colour with `bg` text; placed above the anchor, or below it if there's no room; clamped to the canvas;
    - at most 320 px wide, wrapping to 3 lines.

- [ ] **Step 1: Failing tests.**
  - `dialog_blocks_page_pointer_and_tab`: a page button under an open dialog never clicks or receives focus.
  - `escape_closes_top_overlay_only_and_restores_focus`.
  - `confirm_focuses_safe_choice`.
  - `danger_dialog_ignores_scrim_click`.
  - `menu_flips_above_near_bottom`: anchor at y = 1000.
  - `menu_clamped_inside_canvas_horizontally`.
  - `menu_outside_click_dismisses_without_passthrough`.
  - `select_returns_chosen_index`.
  - `tooltip_after_500ms_hover_or_on_focus`.
  - `menu_long_labels_ellipsized`.
- [ ] **Step 2–4:** Test cycle. The gallery Overlays page draws a static dialog over a faux page, an open menu, a tooltip and a select. Use `paint_*` with the `Visual` and open-state data given directly. Then run the PNG check.
- [ ] **Step 5:** Commit: "kit: overlays".

### Task 10: Toasts on the kit

**Files:** Create `ui/kit/toast.rs`. Modify `ui/toast.rs` to keep its public API, so that `ToastManager`/`context.toast` callers keep compiling and it delegates to the kit. Modify `app.rs` only if the draw call moves. Add a gallery section.

**Interfaces:**
- Consumes: Tasks 2, 3 and 9 (`Layer::Toast`).
- Produces:
  - `pub enum ToastKind { Info, Success, Warning, Error }`.
  - The existing `show(msg)` becomes Info.
  - New methods: `success(msg)`, `warning(msg)`, `error(msg)`, `show_with_action(kind, msg, action_label: &'static str, action_key: &'static str)`, and `take_actions() -> Vec<&'static str>`, which drains the action keys pressed since the last call.
  - Behaviour:
    - Toasts stack at the bottom right, 24 px from the edges with a 12 px gap; the newest is at the bottom.
    - At most 4 are visible; older ones drop.
    - Each is 420 px wide; the text wraps to 2 lines.
    - Each has a 4 px left stripe in its tone colour, an icon in a tinted circle, an optional action link, and a close (×) button.
    - Info, Success and Warning auto-dismiss after 4 s; Error stays until closed.
    - Hovering pauses the timer.
    - They slide in 12 px and fade over PANEL_MS; with reduce motion they just appear.
    - Toasts don't take focus with Tab. Their action and close buttons are clickable.
  - Time comes from `kit::input().now`, so tests can drive it.

- [ ] **Step 1: Failing tests.**
  - `info_expires_after_4s_error_persists`.
  - `hover_pauses_expiry`.
  - `at_most_four_visible`.
  - `action_click_reported_once`.
  - `close_removes_toast`.
  - `existing_show_api_still_works`.
- [ ] **Step 2–4:** Test cycle. In the gallery, show the 4 kinds statically. Run the app briefly: library scan toasts now use the kit look.
- [ ] **Step 5:** Commit: "kit: toasts".

### Task 11: Containers — scroll area, tabs, nav item, sidebar panel, page header

**Files:** Create `ui/kit/containers.rs`; add gallery sections (Overlays & navigation page).

**Interfaces:**
- Consumes: Tasks 1, 2, 3 and 6.
- Produces:
  - `scroll_area(id, rect, content_h: f32, f: impl FnOnce(Rect /* content rect, already offset */)) -> ScrollState { offset: f32, max: f32 }`:
    - It clips with `gfx::set_clip` and restores the outer clip afterwards.
    - Wheel scrolls 60 px per notch over the area, with a 120 ms smooth tween.
    - Dragging with the primary button past a 6 px threshold scrolls and suppresses the click.
    - PageUp, PageDown, Home and End work while focus is inside the area.
    - The scrollbar is 6 px and shows on hover or while scrolling (fade over HOVER_MS).
    - A 40 px fade at the bottom edge (and at the top once scrolled) hints at more content.
    - When focus moves by keyboard to a widget outside the visible part of the area, the area scrolls it into view. This uses the focused rect from the focus manager: add `focus::focused_rect() -> Option<Rect>`.
  - `tabs(id, rect, labels: &[&str], selected: &mut usize) -> Response`: underline style, labels in `Small` (18 px), a 3 px `accent` underline that slides over PANEL_MS, a `border` baseline, and Left/Right claimed.
  - `nav_item(id, rect, icon: Icon, label: &str, active: bool, badge: Option<u32>) -> Response`: 52 px, radius CONTROL. Active uses `accent_soft` with an `accent` icon. When `rect.w < 120` (the rail) it draws only the icon and shows the label as a tooltip.
  - `paint_sidebar_panel(rect)`: the `sidebar` colour with a 1 px `border` on the right edge. The full sidebar comes in 0c.
  - `page_header(id, rect, title: &str, subtitle: Option<&str>, back: bool, actions: &[(&str, ButtonKind)]) -> PageHeaderResponse { back: bool, action: Option<usize> }`:
    - The title is H1, ellipsized before the actions.
    - The Back icon button shows only when `back` is set.
    - Actions are right-aligned buttons.

- [ ] **Step 1: Failing tests.**
  - `scroll_clamps_to_content`, including content shorter than the area, which gives max 0.
  - `wheel_scrolls_and_drag_suppresses_click`.
  - `focus_into_view_scrolls`.
  - `tabs_arrows_change_selection`.
  - `nav_item_rail_hides_label`.
  - `page_header_title_ellipsized_before_actions`.
- [ ] **Step 2–4:** Test cycle, gallery sections, PNG check against the Overlays & navigation board.
- [ ] **Step 5:** Commit: "kit: containers".

### Task 12: Gallery completeness, docs, cleanup, screenshots

**Files:**
- Modify: `ui/mod.rs`, `gfx/mod.rs` (remove the `allow(dead_code)` on `layout`, `theme` and `text_style`, which the kit now uses; keep only what is still really unused), and `gallery.rs`.
- Create: `design/STUDIO_STAGE.md`, covering the visual language from the spec plus a kit index (each component's name and call shape, and when to use it).
- Move `design/DESIGN_SYSTEM.md` and the old Sonic Obsidian mockups to `design/archive/`.
- Update `docs/superpowers/notes/2026-12-20-screenshot-harness.md` with the gallery command and `SONICTHESIA_DEV_KIT=1`.

- [ ] **Step 1: Failing test** `gallery_draws_every_page_in_every_theme_without_panic`. It is not ignored and needs no GPU. It runs `draw_gallery` for each page × theme inside `begin_frame_with` against a headless `egui::Context` (`ctx.run(..)` with `gfx::begin_frame`), and asserts that no panic occurs and that shapes were produced.
- [ ] **Step 2:** Add a reduce-motion pass of the same test.
- [ ] **Step 3:** Remove the allows. Fix any dead-code warnings by using the item or deleting it.
- [ ] **Step 4:** Run `cargo test -p neothesia -p neothesia-core`, then `cargo clippy -p neothesia 2>&1 | grep -c warning`. The count must not exceed the baseline recorded before Task 1. Then run `cargo test -p neothesia write_kit_gallery_pngs -- --ignored`; expect 12 PNGs (4 pages × 3 themes).
- [ ] **Step 5:** Commit: "kit: gallery complete, Studio Stage doc, archive Sonic Obsidian".

---

## Out of scope for 0b (owned by later batches)

- Window fill and flexible virtual width: 0c, with the shell.
- The full sidebar, page transitions and Home: 0c.
- Library scanning for covers: batch 1. It uses `find_cover` and `ImageCache`.
- The reduce-motion and text-size settings UI: batch 5.
- A CJK font: a follow-up.
- Letter keys for type-to-search in lists: batch 1, with the Library.
