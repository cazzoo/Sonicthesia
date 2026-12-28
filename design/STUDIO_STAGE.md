# Studio Stage

The visual language and component kit of Sonicthesia. It replaces the old "Sonic Obsidian" system
(kept in `design/archive/`). Source of truth for tokens: `neothesia-core/src/design/studio.rs`.
Approved mockups: `design/studio-stage/` (`0a` foundation, `0b` kit, `home.dc.html`).

All values are virtual px on a 1920x1080 canvas. The virtual height is always 1080; the width follows
the window aspect (1440 to 2560). The play view and Free Play use the Stage layout (window fill, dark stage in Light).

## Colour

Colours come only from `crate::ui::theme::theme()` (a `Palette`) and `NOTE_PALETTE`; never hex
literals in `ui/kit/` or screens. Read the palette every frame so a theme change applies at once.

| Token | Dark (default) | Light | High contrast |
|---|---|---|---|
| `bg` | #141416 | #F6F4F0 | #000000 |
| `sidebar` | #19191C | #FFFFFF | #000000 |
| `surface` (cards) | #1E1E22 | #FFFFFF | #0D0D0D |
| `surface_raised` (rows in cards, inputs) | #25252A | #F0EDE7 | #1A1A1A |
| `surface_hover` | #2B2B31 | #E8E4DC | #262626 |
| `border` | #3A3A41 | #DDD8CF | #FFFFFF |
| `track` (progress, slider) | #2E2E34 | #E3DED4 | #4D4D4D |
| `text` | #F2F0EC | #1B1A17 | #FFFFFF |
| `text_muted` | #A3A09A | #5F5B54 | #E0E0E0 |
| `accent` (fills) | #F2A93B | #F2A93B | #FFC233 |
| `accent_hover` | #FFC46B | #E0952A | #FFD466 |
| `on_accent` | #1A1200 | #1A1200 | #000000 |
| `accent_text` (accent text, links, icons) | #F2A93B | #8F5300 | #FFC233 |
| `accent_soft` (selected row tint, avatar bg) | #3A3226 | #FBE9CC | #3D2E00 |
| `success` | #5FD08A | #17703E | #66FF99 |
| `warning` | #F2C94C | #7A5E00 | #FFE14D |
| `danger` | #FF5A5F | #C62828 | #FF6666 |
| `info` | #7AA7FF | #2B59C4 | #99BBFF |
| `focus_ring` | #F2A93B | #8F5300 | #FFFFFF |
| `scrim` (behind dialogs) | #000000 at 60% | #1B1A17 at 40% | #000000 at 80% |

Note palette (falling notes, track colours, song icons), the same in every theme:
amber #F2A93B, blue #7AA7FF, coral #FF7A59, teal #4FD1C5, violet #B49CFF, lime #B8E05A, pink #FF8FB1,
sand #E6D3A3.

Hand shades (`HAND_RIGHT_SHADES`, `HAND_LEFT_SHADES` in `design/studio.rs`), one per pitch class from C to B, the same in every theme. Text on them is dark or white by their luminance, at least 4.5:1.

- Right: #D36C1B #D87722 #DD832A #E18E33 #E5993D #E9A448 #EDAF52 #F1BA5E #F4C569 #F8D076 #FBDB82 #FEE58F.
- Left: #5E74E7 #5F80EB #618DEF #6498F2 #6AA4F4 #71AFF7 #79BAF9 #84C4FA #90CEFC #9CD7FE #AAE1FF #B9EAFF.

## Type

Sora (headings) and Inter (everything else), bundled static TTFs; JetBrains Mono for code only
(the code editor). Text is drawn only with
`draw_styled`, `draw_styled_ellipsized` or `draw_wrapped` and a `TextStyle`. Nothing is smaller than
`Caption`. Any text that can be too long ends in an ellipsis and never overflows its rect. Take line
heights from `TextStyle::X.spec().line_height`.

| Style | Font | Size / line | Use |
|---|---|---|---|
| `Display` | Sora 800 | 72 / 74 | Hero titles |
| `H1` | Sora 700 | 36 / 44 | Page titles |
| `H2` | Sora 700 | 26 / 32 | Card and section titles |
| `H3` | Sora 600 | 22 / 28 | Sub-sections, dialog titles |
| `Body` | Inter 400 | 20 / 28 | Default text |
| `BodyStrong` | Inter 600 | 20 / 28 | Row titles, buttons |
| `Small` | Inter 500 | 18 / 24 | Metadata |
| `Caption` | Inter 500 | 16 / 20 | Chart labels, hints. Minimum size |
| `Overline` | Inter 600, uppercase | 16 / 20 | Small section labels |

## Spacing, size, shape

- Spacing scale (`space::*`): 4, 8, 12, 16, 20, 24, 32, 40, 48, 64.
- Page padding 56 left and right, 44 top. Gap between cards 24. Card padding 28.
- Controls are 56 (primary), 48 (standard) or 44 (compact) tall. The hit area is at least 44, even if
  the control is drawn smaller (`button::hit_rect`).
- Sidebar 300 expanded, 104 as a rail (rail below a virtual width of 1600).
- Radii (`radius::*`): chip and checkbox 8, control 12, card 18, hero 24, pill and avatar fully round.
- Icons: one stroke icon set, drawn as vectors by `kit::icon::draw_icon`. No emoji.

## Elevation

- Dark and High contrast: cards have no shadow; surface tone separates them.
- Popovers, menus, dialogs and toasts use a shadow of (0, 16, blur 48, black 50%) in Dark and High
  contrast, and (0, 16, blur 48, black 16%) in Light (`studio::shadow::POPOVER_LIGHT`, chosen through
  `display::popover_shadow()`), plus a 1 px `border` hairline.
- Light cards get a faint shadow of (0, 1, blur 3, black 6%) (`studio::shadow::CARD_LIGHT`).
- The scrim behind a dialog is the `scrim` token.

## Motion

- Hover 120 ms, press 90 ms at scale 0.98, panels and popovers 180 ms, page change 220 ms with a
  16 px slide. Ease-out cubic (`studio::motion`, `kit::anim::tween`).
- Reduce motion snaps every tween to its end state in the first frame.
- Disabled widgets draw at 40% opacity and ignore input.

## Focus and input

- The focus ring is 2 px of `focus_ring` with a 2 px gap in the surface colour behind it
  (`interact::paint_focus_ring`). It shows only after keyboard input; a click hides it and moves focus
  to the clicked widget if it can take focus. Hovering never moves focus. In High contrast the ring is
  white.
- Tab, Shift+Tab and arrows move focus. The move is resolved in `kit::end_frame`, so the ring shows
  one frame after the key press. A press on blank space clears focus.
- Every interactive widget takes `enabled`: a disabled one draws at 40% opacity, ignores input and is
  skipped by focus. A loading button stays focusable but ignores clicks.
- Enter and Space activate the focused widget inside `interact`. A focused widget that handles other
  keys itself must call `focus::claim_keys`.
- An open overlay owns input: pointer, Tab and arrows never reach the page beneath. Escape closes only
  the top overlay and returns focus to the widget that opened it.

## Shell

Code: `neothesia/src/ui/shell/` (`mod.rs`, `sidebar.rs`, `transition.rs`), `app.rs`.

- A scene opts in with `PlyScene::layout()`, returning a `SceneLayout`:
  `Letterbox` (default, fixed 1920×1080 letterbox, no shell), `Shell(SidebarItem)` (sidebar plus
  content rect), `FullFlex` (full screen, flexible width, no sidebar, e.g. first-run), or `Stage`
  (the play view and Free Play: full screen, flexible width, no sidebar; see "Play view and Free Play").
- Flexible width (`gfx::virtual_width_for`): the virtual height stays 1080 and
  `virtual_w = clamp(1080 × window_aspect, 1440, 2560)`. Only `Shell`, `FullFlex` and `Stage` use it; every
  other scene keeps 1920.
- `shell::shell_layout(virtual_w)` gives a `ShellLayout { sidebar, content, rail }`. The sidebar is
  300 wide, or a 104 rail when `virtual_w < 1600`.
- `app.rs` sets the content rect before the scene renders (`set_content_rect`).
  `shell::content_rect()` returns it, or the whole canvas outside the shell. Shell scenes draw only
  inside it.
- `shell::sidebar(&layout, active, &device_status)` draws the sidebar and returns the clicked
  `SidebarItem`. `app.rs` turns that into `SidebarItem::event()`. A click on the active item calls
  `on_reselect()` instead (scroll to top). The keyboard card shows the first enabled, connected
  device, otherwise "No keyboard".
- `shell::set_nav_locked(true)` greys out the sidebar and ignores its clicks (a take is running);
  `app.rs` clears it on every scene change.
- Page change: `Transition` (220 ms, ease-out cubic). The content slides 16 px in the direction of
  travel and fades in from `bg`. The sidebar never moves. Only changes between two layouts that are neither `Letterbox` nor `Stage`
  animate; `Stage` cuts in and out. Under reduce motion the offset and veil are zero from the first frame.
  `app.rs` clips the sliding scene to the content rect.
- Back and Escape:
  - Home is the history root. A sidebar click navigates without clearing history.
  - Escape on a `Shell` scene is handled in this order: kit overlay, then a focused widget that
    claimed the key, then Back (`escape_goes_back`). `FullFlex`, `Letterbox` and `Stage` scenes
    handle Escape themselves.
- Moving a scene into the shell (a later batch): return `SceneLayout::Shell(item)` from `layout()`,
  draw inside `shell::content_rect()`, and delete its legacy `Header`.

## Using the kit

`app.rs` owns the frame. Each frame it runs, in this order:

```rust
kit::begin_frame();        // capture input from gfx (tests: kit::begin_frame_with(FrameInput{..}))
scene.render(&mut ctx);    // the screen draws its widgets here
toasts.render();           // toasts and progress toasts, inside the same kit frame
kit::end_frame();          // prune unseen widget state, resolve focus moves, flush deferred tooltips
```

Rules for screens:

- Never call `begin_frame` / `end_frame` yourself. A nested `begin_frame` trips a `debug_assert`; in
  release it would resolve focus twice (one Tab moves focus two widgets) and reset the layer blocks
  mid-frame.
- Call kit widgets, `Overlays::draw` and `Overlays::handle_escape` only from `render()`. `update()`
  runs outside the kit frame: kit queries there trip a `debug_assert`, and in release read the
  previous frame's keys, so Escape would be handled twice. Store a result that leads to navigation in
  `pending_event` and return it from `update()`.
- While a screen is only partly migrated, legacy code that reads raw Escape/Enter keys still sees
  them when a kit text field has focus. Migrate the whole screen at once, or guard those reads with
  `focused().is_some()`. From `update()` (outside the kit frame) `focus::text_focused()` says whether a
  text field had the keyboard in the last frame: skip Delete and shortcut reads then. Space belongs in
  `render()`: read it with `focus::consume(KeyCode::Space)` after the widgets drew, so a focused text
  field or button keeps it.
- Toasts and overlays own the pointer over their rects: `app.rs` hides the gfx pointer buttons from
  legacy scenes there (`kit::suppress_legacy_pointer_if_blocked`), so a click on a toast never
  reaches the screen beneath.

Call `kit::reset()` when the scene changes. Widgets are keyed by `WidgetId::new("home").with(i)`.
Kit state is thread-local and pruned when a widget is not drawn for a frame.

Each interactive widget has a pure painter `paint_xxx(rect, props, visual)` (used by the gallery,
screenshots and the play HUD, which keeps its own hit testing) and an interactive wrapper
`xxx(id, rect, ...) -> Response`; the wrapper calls the painter, so there is one look. The
paint-only set is `paint_button`, `paint_icon_button`, `paint_play_button`, `paint_slider`,
`paint_tooltip` (with a key cap), `paint_dialog_panel` and `paint_scrim`, and `ui/kit/stage.rs`
adds `paint_floating_panel`, `paint_popover_panel` and the toggle chip. `gfx::with_opacity(alpha, f)`
multiplies the alpha of everything drawn inside it (the HUD's idle fade). `Response` has `clicked`,
`hovered`, `focused` and a `Visual` (`hover`, `pressed`, `focused`, `disabled`, `selected`).
Layers (`interact::with_layer`, `block_rect`, `modal_rect`) make higher layers block the page.

### Kit index

Controls (`button.rs`, `toggle.rs`, `text_input.rs`, `segmented.rs`)

| Component | Call | Use for |
|---|---|---|
| Button | `button(id, rect, &ButtonProps{label, kind, size, icon, loading, enabled})` | Actions. Kinds Primary, Secondary, Ghost, Link (accent text), InfoLink (on info surfaces), Danger, DangerOutline (a Secondary with a danger-tone label: the entry point of a destructive flow that then asks to confirm); sizes Large 56, Medium 48, Small 44. `button_width(&props)` sizes it to its label |
| Icon button | `icon_button(id, rect, Icon, "Label", ButtonKind, enabled)` | Toolbar actions; the label names the button (it draws no tooltip itself; wrap it in `tooltip` where one is wanted) |
| Play button | `play_button(id, cx, cy, diameter)` | The round play control |
| Filter chip | `filter_chip(id, rect, label, selected)`, `filter_chip_width(label)` | One choice of a row of filters: a pill, light when in use (Community, "For kids") |
| Painters | `paint_button(rect, &props, visual)`, `paint_icon_button(rect, icon, kind, visual)`, `paint_play_button(cx, cy, diameter, playing, visual)` | Drawing only, for a caller that does its own hit testing (the play HUD). The immediate widgets call the same painters, so there is one look. `Visual` carries hover, press, focus and enabled state |
| Toggle | `toggle(id, rect, &mut bool, label, enabled)` | On/off settings |
| Checkbox | `checkbox(id, rect, &mut Check, label, enabled)` | Multi-choice, `Check::{Off, On, Mixed}` |
| Radio group | `radio_group(id, rect, &["A", "B"], &mut idx, enabled)` | One of a few options |
| Text field | `text_field(id, rect, &mut TextInput, error: Option<&str>, enabled)` | Single-line text; `TextInput::new(max_chars, placeholder)` |
| Code field | `code_field(id, rect, &mut TextInput, error: bool, enabled)` (`CODE_FIELD_H`) | A short code read off another screen (the link code): tall, centred, large |
| Code editor | `code_editor(id, rect, &mut CodeEditorState, error_line, read_only) -> CodeEditorResponse{changed, focused}` (`code_editor.rs`); `paint_code_editor` | Plug-in scripts: multi-line, monospaced (JetBrains Mono), line numbers, syntax colours. While editing it takes every key; Escape stops editing so Tab moves on |
| Search field | `search_field(id, rect, &mut TextInput, enabled)` | Filtering lists |
| Segmented | `segmented(id, rect, &["Easy", "Hard"], &mut idx, enabled)` | Switching a view or mode |
| Segmented, maybe unset | `segmented_fit_pick(id, rect, &["Left hand", "Right hand"], Option<usize>, compact, enabled) -> Option<usize>` | A choice that can be empty or mixed (no pill); returns the segment picked this frame, even the one already shown |
| Slider | `slider(id, rect, &mut f32, range, step, label, format, enabled)` | Continuous values |
| Slider painters | `paint_slider(rect, t, visual)`, `paint_slider_row(rect, visual, fraction, label, shown)` | Drawing only, like the button painters. `slider_bare(..)` is the slider without a label, for a row that draws its own caption (the Free Play volume popover) |
| Stepper | `stepper(id, rect, &mut i32, range, step, format, enabled)` | Small integer values |

Display (`display.rs`, `progress.rs`, `media.rs`, `images.rs`)

| Component | Call | Use for |
|---|---|---|
| Dashed outline | `paint_dashed_rect(rect, radius, thickness, color)` | The edge of an "add one" tile (New player) |
| Player nav item | `nav_item_avatar(id, rect, name, active, enabled)` (`containers.rs`) | The sidebar's item for the player who plays: avatar and ellipsized name, avatar only in the rail |
| Held keys | `focus::hold_keys(&keys)` / `release_keys(&held)` | An overlay drawn after the page: the page's `consume` calls must not see its keys |
| Card | `paint_card(rect, elevated_light)` / `card_section(rect, "OVERLINE") -> content Rect` | Grouping content |
| List row | `list_row(id, rect, &ListRowProps{leading, title, subtitle, trailing, selected, enabled})` | Songs, settings, devices. Leading: `None`, `Icon`, `Initial` |
| Chip | `chip((x, y), label, ChipTone, dot) -> Rect` | Tags and status. Tones Neutral, Accent, Success, Warning, Danger, Info |
| Tone colours | `tone_color(tone)` (text, dot, ring) and `tone_fill(tone)` (raised or soft surface, else the token at 14 %) | Anything that must match a chip's tone: bars, meters, tinted tiles |
| Icon pill | `icon_pill(Some(id) \| None, (x, y), label, Option<(Icon, Color)>, fill, text) -> (Rect, Response)`; `icon_pill_width(label, icon)` | A 44 px pill with an optional icon: a streak or a follow toggle. With an `id` it is a button |
| Pill | `pill(origin, label, ChipTone, dot, max_w) -> width`; `pill_width(label, dot, max_w)` | A chip with room for a whole sentence (a chip stops at `CHIP_MAX_W`); the label is ellipsized to `max_w` |
| Key cap | `kbd((x, y), "⌘ Z") -> Rect`; `kbd_width(label)` | A shortcut legend (Space, Delete, key combinations) |
| Logo mark | `logo_mark(x, y, size)` | The three-bar Sonicthesia mark in a `size` square (About's hero at 52 px) |
| Badge | `badge_count(cx, cy, n)` / `badge_label(x, y, text)` | Counts and "NEW" markers |
| Avatar | `avatar(cx, cy, d, initials, palette_index, ring)`; the initials grow with the diameter (Caption to 40 px, BodyStrong to 64, H2 to 100, Display above; one step down when two wide letters do not fit; the sidebar avatar keeps the same rule at 130 % text) | Learners |
| Nickname avatar | `nickname_avatar(cx, cy, d, nickname, ring)`; `initials(nickname)`, `nickname_palette_index(nickname)` | A player on any screen: the same initials and colour everywhere (the own row on a board uses `avatar(.., 0, ..)`) |
| Stars | `star_rating(x, y, size, filled, of)` | Song difficulty and scores |
| Star picker | `star_picker(id, rect, &mut u8, of, enabled) -> Response` | Rating input: a click sets it, Left and Right change it when focused; each star is a 44 px hit target; `clicked` means the value changed |
| Level meter | `level_meter(rect, level)`; `level_segments(level)` | A microphone level: 20 segments, `success` to 55 %, `warning` to 70 %, `danger` above, `track` unlit |
| Keys highlight | `keys_highlight(rect, white_keys, lit, label)`; `keys_highlight_rects(rect, n)` | A keyboard of `n` white keys starting on a C, white key `lit` (0-based) in the `accent` with `label` on it: "Find C4" in mic calibration (14 keys, key 7) |
| Notice | `notice(rect, &NoticeProps{tone, lead: NoticeLead::Icon(Icon) \| Spinner, title, body})`; `notice_height(w, &props)` | A tinted message inside a page (the Audio page's "MIDI output chosen", the microphone's "unavailable" and "starting"): title and wrapped body in the tone's colour; Neutral is a raised surface |
| Empty state | `empty_state(id, rect, Icon, title, body, primary, secondary) -> EmptyStateResponse` | Lists with nothing in them, with up to two actions. The block is centred, the body wraps to the width and the card grows with text size, so nothing is cut at 130 % |
| Skeleton | `skeleton_row(rect, (w1, w2))` | Loading placeholders |
| Progress bar | `progress_bar(rect, value, ChipTone, label, value_text)` | Lesson and course progress |
| Progress ring | `progress_ring(cx, cy, d, value, ChipTone, center_text, caption)` | Goals and scores |
| Hero ring | `progress_ring_with(cx, cy, d, value, ChipTone, thickness, center_text, caption)` | A ring with a chosen stroke; thicker than the default, its text takes the largest of Display, H1, H3 that fits; `progress_ring_sized` also takes a `HeroNumber` (`Grow` enlarges the ring for its number, `Shrink` keeps the size and styles the number smaller) |
| Spinner | `spinner(cx, cy, d, ChipTone)` | A step that is busy with no known progress (Transcribe uploading) |
| Week chart | `bar_chart_week(rect, minutes: [u32; 7], day_labels, today)` | Practice time |
| Bar series | `bar_series(rect, &values, gap, radius, \|i, v\| Color)` | Bottom-aligned bars of 0..=1 values (at least 3 px high), coloured per bar: charts and histograms |
| Icons | `draw_icon(Icon, cx, cy, size, color)`; `Icon::` Play, Pause, Back, ChevronDown, ChevronUp, ChevronRight, Check, Close, Search, Plus, Minus, Folder, Loop, Trash, Star, Info, Warning, Error, Settings, Music, Home, Learn, Create, Community, Profile, Grid, List, Keys, Sort, Clock, Trophy, Lock, More, Eye, EyeOff, Retry, Flame, Lightbulb, Download, Key, Undo, Redo, and the settings set Mic, Palette, Plug, Speaker, SpeakerOff, Accessibility, TextSize, Motion, Headphones, Monitor, Logout, External, Upload, Contrast | Line icons on a 24-unit grid, stroked at `size / 12`; Flame and Lightbulb are small outlines with a filled part |
| Setting row | `setting_row(id, rect, &SettingRow{title, help, leading, lead, control_w, first, enabled, extra_h}) -> control Rect`; `setting_row_height(&props, w)`; `setting_row_extra(rect, &props) -> Rect`; `setting_row_lead(rect) -> Rect` | A row of a settings card: 48 px icon box (`lead`: `Accent` by default, `Neutral` for a raised grey tile, `Reserved` for the room of the box with nothing painted, so the caller can paint an avatar in the `setting_row_lead` rect), `BodyStrong` title, wrapped `Small` help, a hairline above unless `first`. Min height 72 with 16 px padding; the returned rect is the right-aligned, 44 px high, centred slot for the toggle, select or segmented. `extra_h` reserves room under the help (12 px gap) for content the caller paints in the `setting_row_extra` rect, such as the Text size preview; the row grows by it. Not interactive itself; disabled draws at 40 % |
| Settings card | `settings_card(rect, "OVERLINE") -> content Rect`; `settings_card_height(content_h)`, `settings_card_content(rect)`, `settings_card_content_w(card_w)` | The card of a settings page: padding 20 / 28 / 12, the overline in a 44 px header. Put `setting_row`s or `choice_tile`s in the returned rect. The three helpers are the pure geometry (card height for a content height, the content rect of a card, its width) for laying cards out before drawing |
| Choice tile | `choice_tile(id, rect, label, tag, selected, \|preview_rect\| ...) -> Response`; `choice_tile_height(preview_h)`, `paint_choice_tile(..)` | A radio tile with a drawn preview (app and piano themes): 2 px `accent` border and a 28 px check badge when selected, 1 px `border` otherwise, a focus ring, an optional neutral tag chip. `clicked` means chosen; the caller sets the selection |
| Step strip | `step_strip(rect, current, total)`; `step_strip_idle(rect, total)` | The segments of a multi-step flow (mic calibration): 8 px high, gap 6, `accent` up to and including `current` (0-based), `track` after; the idle strip has every segment unlit (a step that is not part of the flow) |
| Media card | `media_card(id, rect, &MediaCardProps{cover, seed, title, subtitle, meta, trailing, progress, aspect})` | Songs and courses with a cover |
| Cover images | `ImageCache::new(max).request(path) -> &CoverState` and `poll()`; `find_cover(midi_path)` | Loading covers off-thread. A missing, unreadable or huge file shows the generated cover; images are downscaled to 1024 px on the long side |

Overlays and feedback (`overlay.rs`, `toast.rs`)

| Component | Call | Use for |
|---|---|---|
| `Overlays` host | `overlays.open_dialog(DialogSpec{title, body, primary, secondary, danger, icon})`, `open_confirm(spec)`, `open_menu(MenuSpec{anchor, items})`, `handle_escape()`, `draw() -> Option<OverlayResult>` | Hold one per scene; call `draw()` last each frame. Results: `DialogPrimary`, `DialogSecondary`, `DialogDismissed`, `MenuChose(i)`, `MenuDismissed` |
| Confirm | `open_confirm(spec)` | Before anything destructive: danger forced, Cancel is the default |
| Menu | `MenuItem::new("Rename").shortcut("F2")`, `.danger()`, `.separator()`, `.disabled()` | Context menus |
| Form modal | `form_modal(id, &FormModal{title, width, dismissable}, body_h, \|body\| ...) -> FormModalResponse{body, dismissed}` | A dialog with a form (text fields, steppers, buttons). Call it every frame while the dialog is open, after the page and before toasts. It draws the scrim and a raised panel centred in `shell::content_rect()`, traps focus and blocks the page; `dismissed` is Escape or a scrim click, only when `dismissable` |
| Select | `select(id, rect, &options, selected, &mut overlays, enabled) -> Option<usize>` | A dropdown of choices |
| Tooltip | `tooltip(id, anchor, text)` / `tooltip_deferred(...)` | Names for icon-only controls |
| Tooltip painters | `paint_tooltip(anchor, text, key)`, `paint_tooltip_below(anchor, text, key)`, `tooltip_below(id, anchor, text)` | Above the anchor (below when there is no room), or always below, kept on the canvas. `key` is the shortcut hint |
| Dialog painters | `paint_dialog_panel(rect)`, `paint_scrim()` | The dialog surface and the scrim, for a card whose input is not the kit's (the pause card) |
| Form modal without a title | `form_modal_bare(id, width, dismissable, body_h, \|body\| ...)`; `form_modal_bare_rect`, `form_modal_bare_body` | A form modal whose body draws its own heading: a picture beside a name, a centred message (kids add and share dialogs) |
| Toasts | `Toasts::show(ToastKind, msg)`, `show_with_action(kind, msg, label, key)`, `take_actions()`, `render()` | Short messages at the bottom right. Info, Success and Warning disappear after 4 s; Errors stay until closed. At most 4 are visible; overflow drops the oldest non-error |

Containers and navigation (`containers.rs`)

| Component | Call | Use for |
|---|---|---|
| Scroll area | `scroll_area(id, rect, content_h, \|content_rect\| ...) -> ScrollState` | Long content; wheel, drag and focus-follow |
| Tabs | `tabs(id, rect, &["Songs", "Courses"], &mut idx, enabled)` | Switching sections of one page |
| Nav item | `nav_item(id, rect, Icon, label, active, badge)` / `nav_item_enabled(.., enabled)` | Sidebar entries; in the rail the label becomes a tooltip |
| Sidebar panel | `paint_sidebar_panel(rect)` | The sidebar background |
| Page header | `page_header(id, rect, title, subtitle, back, &[("Add", ButtonKind::Primary)]) -> PageHeaderResponse` | Title row with back and action buttons |

Play stage (`stage.rs`)

| Component | Call | Use for |
|---|---|---|
| Toggle chip | `toggle_chip(id, rect, Icon, label, on, locked) -> Response`, `toggle_chip_width(label)`, `paint_toggle_chip(rect, icon, label, on, locked, visual)` | The Wait and Looped chips. A locked chip is dimmed and shows `paint_lock_badge(cx, cy)`; it has no focus ring |
| Floating panel | `paint_floating_panel(rect, radius)` | Panels over the stage (score card, HUD pill). Uses the `shadow::FLOATING` token |
| Popover panel | `paint_popover_panel(rect)` | The HUD and Free Play popovers |
| Opacity | `gfx::with_opacity(alpha, \|\| ...)` | Scales the alpha of everything drawn inside. The HUD fade uses it, so one value fades text, icons and panels together |

Toasts go through the kit: the app's `ToastManager` (`neothesia/src/ui/toast.rs`) delegates to
`kit::toast::Toasts`, so existing callers show the Studio Stage style without changes.

## Dev gallery and environment variables

- `SONICTHESIA_DEV_KIT=1 cargo run -p neothesia` opens the Kit gallery instead of the normal start
  scene (`scene/kit_gallery.rs`, pages in `ui/kit/gallery.rs`: Controls, Display, Media, Overlays, Settings, Stage, Code; the Stage page shows the toggle chips, transport, panels and tooltip). PageUp and PageDown change page, T
  changes theme, Esc goes back.
- `SONICTHESIA_THEME` (`dark`, `light`, `high_contrast`) and `SONICTHESIA_REDUCE_MOTION=1` are start overrides: they win over the saved Appearance and Accessibility settings for that session and are never saved. Light and High contrast are ordinary choices in Settings; `SONICTHESIA_DEV_THEMES` is gone.
- Snapshot variables, all absolute paths: `SETTINGS_PNG_DIR`, `MIC_PNG_DIR` and `TEXT_SCALE_PNG_DIR` (batch 5, written to `design/studio-stage/5/`), plus the earlier `LIBRARY_PNG_DIR`, `DETAILS_PNG_DIR`, `SCORE_PNG_DIR`, `PROFILE_PNG_DIR`, `LEARN_PNG_DIR`, `CREATE_PNG_DIR` and `COMMUNITY_PNG_DIR`. Batch 6 adds `PLAY_PNG_DIR` (`write_play_pngs`) and `FREEPLAY_PNG_DIR` (`write_free_play_pngs`), written to `design/studio-stage/6/`. `TEXT_SCALE_ALL=1` also writes the uncommitted 130 % shots and `TEXT_SCALE_PCT=100` renders the same screens unscaled, to compare a defect with the baseline.
- Screenshots: `cargo test -p neothesia write_kit_gallery_pngs -- --ignored` writes
  `design/studio-stage/0b/gallery-<page>-<theme>.png` (7 pages x 3 themes). See
  `docs/superpowers/notes/2026-12-20-screenshot-harness.md`.
- The GPU-free test `gallery_draws_every_page_in_every_theme_without_panic` runs in plain
  `cargo test`.

## Library and Song details

Both scenes sit in the shell (`SceneLayout::Shell(SidebarItem::Library)`). Their code is in `neothesia/src/scene/library/` and `neothesia/src/scene/song_details/`, split into `mod.rs`, `data.rs` (pure state) and `view.rs` (render only).

Library grid

- Columns: `clamp(floor((W + 24) / (260 + 24)), 2, 8)`, where `W` is the content width (`grid_columns` in `library/data.rs`).
- Gaps: 24 across, 28 down. Covers are 16:10.
- List rows are 72 high, and the list header is 52.
- Page padding is 56 / 44. Filter bar 48 high, 24 gap below the header.

States, checked in this order (`library_state` in `library/data.rs`):

1. `Scanning`: a scan is running.
2. `NoFolders`: the library holds no songs (`total == 0`).
3. `NoResults`: songs exist, but the query shows none.
4. `Results`: the songs found by the query.

`LibraryQuery` (`library/query.rs`) is pure state: search, source, difficulty bands, length bucket, played, sort, and view. `to_db` turns it into the repository's sort and filter. Search is trimmed, and `%`, `_` and `\` match literally through `LIKE ... ESCAPE '\'` (`song_library/database.rs`). View and sort are saved in config. Search and filters are not.

Queries run only when the query changes, never in `render`. Only visible cards request covers.

`PlanState` (`song_details/data.rs`) holds the mode (Learn, Practice or Play), hands, speed (50–150 %, step 5), and loop bars.

- Play locks the speed at 100 % and turns the loop off.
- Hands come from the song's `HandMap` (`midi-file/src/hands.rs`), not from whole tracks. Hands is hidden unless there are notes for both hands. Left and Right use `courses::HandFocus`.
- One-hand runs are not ranked and do not save high scores (`community/ranked.rs`).
- A run whose track roles, changed by the player, give the game notes that detection gives to a hand is not ranked ("tracks changed by you"); it can still be a best score.

Tracks card

- One row per note track: name, instrument with `starts at m:ss`, a 6 px strip of where the track has notes (in the role's colour) and a role menu button (about 186 x 44: dot, role, chevron). A track that plays for you also has the eye, left of the button. Drum rows have no menu, only "Plays for you".
- Menu: Right hand, Left hand, Both hands (the track is split note by note), Plays for you. Dot colours: right amber, left blue, both `success`, plays for you `text_muted`. "Plays for you" is disabled on the only track left with a hand.
- The title row says "Hands found automatically", or "Changed by you" with a Reset link.
- A change rebuilds `Song::hands` at once and is saved per song and per player in `track_roles` (`song_library/hand_roles.rs`), keyed by the file path, one letter per file track. Saved roles are ignored when the file's track count has changed. Every place that loads a song applies them, coach drills included.
- Rows that do not fit scroll, so the card below keeps its room; a caption counts the hidden tracks. When that card is too low for its chart anyway, it first gives up the empty room (`page_side_layout`): down to its Progress content without the chart, or what its board tab needs if more (one ranking row over the player count, the whole signed-out group, or every local run).

Progress and board card

The card under Tracks has two tabs, `Progress` (the default) and the board (`Leaderboard` or
`Your best runs`). The All / Following control shows on the board tab only, on a row of its own when
it does not fit beside the tabs. The board tab is otherwise unchanged.

- `progress_view` (`song_details/progress.rs`) is built once when the page opens, from the song's 20
  kept runs. Only timed runs of the song itself count; drill runs stay out.
- `Locked`: fewer than 3 timed runs. Three segments show how many are done.
- `Clean`: no weak passage. The chart shows the whole song, run by run.
- `Tricky`: up to 3 passages, worst first. Chips pick one when there are several. The trend compares
  the first and last shown run (5 points or more is a change; `success` when better). "Step by step"
  sends `NeothesiaEvent::StartDrill`.
- The chart shows the newest 8 runs, scaled to the largest value shown, with the speed under each bar.
  It labels every other bar when the columns are too narrow, and is left out when the card has less
  than 40 px of bar height (the narrow layout with tall track rows).
- The section strip draws the weak passages' columns in `danger` (the loop's `accent` wins) and its
  caption says so.

Loop hand-off

1. The selection snaps to whole columns (`snap_to_columns`).
2. It becomes `PlanState::loop_secs` (from `BarMap`, time-signature aware).
3. It goes into `StartSession.loop_secs`.
4. `app.rs` calls `PlyPlayingScene::set_loop`, which seeks to the start.

Cover pipeline

- At scan time, `find_cover` fills the `cover_path` column. A cover added later is picked up on the next scan.
- `ImageCache` (`ui/kit/images.rs`) decodes each path once, downscales to `MAX_SIDE` 512. A path already `Loading` is not queued again.
- A failed decode stays `Missing`, and the card shows the generated cover. It is not retried.

Track rows

- Track rows use a neutral numbered badge, not a colour swatch. The waterfall colours notes by pitch class from the piano theme.

## Score and Profile

Score (`SceneLayout::FullFlex`, no sidebar) is in `neothesia/src/scene/score/`. Profile
(`SceneLayout::Shell(SidebarItem::Profile)`) is in `neothesia/src/scene/profile/`. Both are split into
`mod.rs`, `data.rs` (pure state) and `view.rs` (render only).

Score

- `score_view(&ScoreData, &VsBest) -> ScoreView` builds the page once. It never divides: a run with no
  notes reads 0 %, grade F.
- `Badge` is the pill above the grade: `NewBest(points)`, `FirstRun`, `OneHand` (never saved as a
  best), or `None`.
- Stars use the 5-star scale (`kit::star_rating(.., filled, 5)`) from `ScoreData.stars` (0 to 5).
  The grade letter comes from `scoring/stars.rs`.
- Timing histogram: `coach::recorder::timing_histogram` bins the hit timings into 21 bins of 20 ms
  across ±210 ms (bin 10 is −10 to +10 ms). Values beyond ±210 ms fall in the outer bins. Misses are
  ignored.
- Each Hardest bars row has two buttons. "Step by step" sends
  `NeothesiaEvent::StartDrill { song_path, section }`; a hint under the rows explains it when there is
  room. With fewer than 3 timed runs the card says tricky bars show up after 3 runs. The subtitle
  counts the runs read (at most 5).
- "Loop" sends `NeothesiaEvent::ShowSongWithLoop { song, bars }`. `app.rs` opens Song
  details in Practice mode with the loop set (`set_loop_bars`). The page is recorded in history, so
  The Score is a screen, not a page, so it is not recorded: Back from Song details goes to the page before the song.
- `RankView` (`community/ranked.rs`) is the ranking row: `Hidden`, `NotRanked(label)`, `Pending`,
  `Rejected`, or `Placed { rank, total, following, new_best }`. It is built by `rank_view`. The row is
  hidden when community is off.

Profile

- `ProfileView` is built from `ProfileSnapshot` when the scene opens, and again after a swap.
- `calendar_cells(days, today_weekday)` lays out the streak calendar: 12 columns of 7 days.
- Achievements: unlocked first (definition order), then locked by progress fraction (highest first),
  then hidden. The grid shows 9 at wide widths and 6 in the rail. "Show all 31 →" expands it.
- Recent runs come from `SqliteSongRepository::recent_runs_all`. Lesson and drill runs are excluded, and runs
  whose song is gone are skipped. Accuracy is hits ÷ notes from `run_notes`. A run with no `run_notes` rows is omitted too (the query joins `run_notes`).

Schema v10 (`song_library/database.rs`)

- `runs` gains `mode`, `hands` and `speed_pct`. The migration ALTERs the columns in. Runs saved before
  v10 keep NULL, so they list with only the time ago and no mode.

Schema v11 adds the `track_roles` table (the hand of each track, per song).

## Learn

Learn is in `neothesia/src/scene/learn/` (Today and Courses tabs), `neothesia/src/scene/course/` (the course page)
and `neothesia/src/scene/courses/lesson_{data,view}.rs` (the full-screen lesson cards). Each scene follows the
`mod.rs` / `data.rs` / `view.rs` split. Learn and the course page use `SceneLayout::Shell(SidebarItem::Learn)`.
The lesson scene uses `FullFlex`. Sidebar Learn opens `Route::Practice` (the Today tab). `Route::Courses { course: None }`
is the Courses tab. `Route::Courses { course: Some(id) }` is the course page (event `ShowCourse(id)`).

Today (`learn/data.rs`)

- `today_state(..) -> Option<TodayState>` picks one of `Done`, `FirstLesson`, or `Plan`. The order is: Done when the
  engine has finished today's practice, then `FirstLesson` for a brand-new player, then a non-empty plan, then
  `FirstLesson` as the fallback. It is `None` when no course has a lesson.
- Each plan item carries a part (Warm-up, Review, New) and a why line. Reviews read "due today, last played today",
  "last played yesterday" or "{n} days ago". Weak-skill warm-ups read "your shakiest skill: {tag}". New lessons read
  "next in {course}".
- Step times are fixed: 2 minutes for a warm-up, 3 for a review, 5 for a new lesson.
- `week_cells` gives seven Monday-first cells: Played, Missed, TodayOpen or TodayDone.
- Starting a session sets `practice_queue` (items 2 to n), `practice_run`, and `practice_size`, then fires `StartLesson`
  for item 1.

Course page (`course/data.rs`)

- `course_view(course, progress, shareable) -> CourseView` has units of nodes. A node is `Done`, `Skipped`,
  `Current`, `Open` or `Locked`.
- Unlock rule (`course::is_unlocked`): the first lesson is always open; a later lesson opens when the one before it
  has at least 1 star or was skipped. A unit is `Locked` when all its nodes are locked, and `Done` when every node
  is passed or skipped.
- `step_strip(lesson, review)` walks the same `Ladder` the lesson player uses, so the strip shows every rung (all of
  them for `Hands::Both`) and "Step k of N" counts them all.
- `weakest_lesson` picks the lesson with the fewest stars. "Polish weakest lesson" selects it and does not start it.

Lesson cards (`courses/lesson_data.rs`, `lesson_view.rs`)

- Phases: instruction, between (pass or miss), offers, result, drill result.
- Keys: Enter is the primary action in every phase and Escape is Back. In the offers phase the arrow keys move focus
  over the 2 × 2 tiles, "Keep trying" first.
- Miss headline: "Close. Aim for {goal}%." at or above goal minus 10 points, else "Not yet. Aim for {goal}%.".
- 3-star lesson scale (`course/ladder.rs`, `lesson_stars`): 1 star at the lesson goal, 2 at 90 %, 3 at 97 %, all
  measured at the target speed. Below the goal is 0 stars, "Not passed yet".
- A Today run shows the session pill ("Session n of n done · +50 XP") only on the last result.

## Create and Community

Create is `neothesia/src/scene/create/` and Community is `neothesia/src/scene/community/`. Both sit in the shell
(`SceneLayout::Shell(SidebarItem::Create)` and `SidebarItem::Community`) and follow the `mod.rs` / `data.rs` / `view.rs` split.
Their dialogs use `form_modal` (share, nickname, recovery code and report). Discard uses `open_confirm`.

Create landing

- The landing has Record, Empty roll, Transcribe audio and My recordings. The My recordings list reads the files in
  `store::recordings_dir()` that pass `store::is_recording`, newest first. It shows 3 rows, or 2 below 1600 px.
- The "Unsaved recording waiting" banner blocks Record, Empty roll, Edit and Transcribe until Resume or Discard is chosen.
- The balance ("Balance: {n} min", "Buy minutes") appears once the server has answered. "Buy minutes" opens Transcribe with the packs open.
- Escape order: dialog, then the editor or Transcribe back to the landing, then Back. Escape does nothing during a take.

For a child (`neothesia/src/scene/create/kids/`)

- The landing's "For a child" card, at the right of the header, opens "Make something for a child": A game, A course, and the drafts under "Already made" (Open, and Delete with a confirm). Mockup: `design/studio-stage/kids-sharing/Main.dc.html`.
- The editor writes notes from a real keyboard in any octave, the computer keyboard or a click; only white keys count. A game has one stone, a course up to 8, a stone up to 16 notes.
- The draft saves itself shortly after a change and when the page goes away. A new draft with no title and no note leaves no file. An unreadable draft is not listed and never deleted by itself.
- "Give to a child" uses `ui/child_chooser.rs` (also for Community). Giving again updates the child's copy and keeps the marks.
- "Share" saves the draft and opens the share form (see Community, "For kids"); the draft is read again when it closes. Rows under "Already made" say "shared" or "not shared yet".
- "Try it" is `kids::Preview` on the whole stage, with an "Edit" button. Escape closes the picker or dialog, then the try-out, then the title field, then the editor, then the page.
- The piano is kids mode's (`kids::view::paint_keys`, `kids::art`), smaller, with fixed key colours in every theme.
- Snapshots: `KIDS_SHARING_PNG_DIR=$PWD/design/studio-stage/kids-sharing cargo test -p neothesia write_kids_editor_pngs -- --ignored`.

Editor and dark-stage roll

- The piano roll draws inside `with_theme(ThemeKind::Dark)`, or `HighContrast` in high-contrast mode. The page chrome follows the app theme.
- The right hand uses the note palette amber, the left hand blue. The start marker uses `success` and the end marker `danger`, each with a Start or End chip on the ruler. Velocity is shown as opacity.
- The editor top bar overline reads "Create · not saved yet", "Create · draft saved {n} s ago" or "Create". Undo and Redo are disabled when there is nothing to undo or redo.

Nav lock

- `set_nav_locked(true)` draws the sidebar disabled and ignores its clicks from the count-in until Stop. The lock clears when the scene is dropped.

Community

- Tabs: Songs, Courses, For kids, Light plug-ins, Players and My space. The Players tab holds the search, Following, Feed and the player profile. Back closes the profile first.
- States: four `skeleton_row`s with "Loading...", "Nothing here yet." for an empty list, and an inline danger banner for other errors.
- "Can't reach the server" is an `empty_state` with Retry. With no server URL in the build, the page shows "Community isn't available in this build" with no tabs.
- The Players tab reloads Following and Feed after every Follow or Unfollow. Escape closes the open dialog or menu first, then the profile, then Back.
- The recovery-code dialog closes only with "I saved it", not with Escape or the scrim.

For kids (`scene/community/kids_{list,view,add,share}.rs`)

- Filter chips (All, Games, Courses, 3, 4 and 5 and up), one at a time, combine with search, sort and pages. "Make one" opens the editor's start page.
- A row has the pack's picture, title, "Course, 5 stones, by nickname", the age and Add, Added or Update; its menu has Report, and Delete for one's own.
- The add dialog fetches the file on open (loading and error states), plays a stone on a tap and uses the child chooser. Update replaces the pack for every child who has the community copy and keeps their marks. A child given it from the editor on this computer counts as having it.
- The share form (`KidsShareForm`) is drawn by the editor over itself: nickname first when there is none, then title, age (3 to 6) and the rights tick. Sharing the same draft again says "Share the update".
- Snapshots: `kids_shots.rs`, pictures `kids-community-*` in `design/studio-stage/kids-sharing/`.

Nickname avatars

- Every player uses `kit::nickname_avatar` (initials and colour from the nickname), including the Song details board, so a player keeps the same colour on every screen.
- Song and course rows show the 1–5 difficulty with `star_rating(.., filled, 5)`.

## Synced space

Mockups are in the project's `espace-perso` mockup folder; the screenshots are in `design/studio-stage/4/`
(`my-space-*`, `space-back-*`) and `design/studio-stage/5/` (`settings-community-*`). The player page is
`docs/pages/your-space.md`.

- **My space** is the last Community tab (`scene/community/space.rs`, `space_view.rs`): songs and places,
  the profile and progress aside, and the devices. States: not signed in, sync off (a card to turn it on),
  offline (actions disabled), full (a dialog) and error.
- **Settings > Community** has `MY SPACE`, `MY DEVICES` and `MY DATA`. A link code shows in place of
  "Link a device" with the time left.
- **Get your space back** (`scene/space_back/`) is full screen, with no sidebar. It is the one way to join
  an account on a new computer: a link code (`code_field`, see the kit index) or a recovery code.

## Light plug-ins

A plug-in says how a light-up keyboard is lit. Screens: the editor
(`neothesia/src/scene/light_plugin_editor/`, `FullFlex`, no sidebar), the page under Settings > Devices
(`scene/settings/plugins.rs`) and the Light plug-ins tab of Community (`scene/community/plugins*.rs`).
Screenshots: `design/studio-stage/light-plugins/`.

Editor

- Header: Back, the name (editable) with what the player is doing under it, Rules / Code, Set up the lights, Share, Use on my keyboard. A community plug-in is read-only and has Make my own copy instead of Set up the lights and Share.
- Rules: one row per rule, "If [when] [hand] then [what] [colour]". A word opens its choices under the list; the rule that decides a key has an amber border. Code: the script that sends the lights, with the words it may use.
- Try it, under both tabs: 61 keys and a song that waits for one note at a time. The real keyboard shows the same lights.
- Set up the lights is a full page of its own (`setup.rs`, pure; `setup_view.rs`): press a key, is it lit (six ways), which colour, ready, or "its own recipe".
- It saves by itself once the check passes. A broken version is never written over a good one, so leaving then asks first. Share saves first and refuses a broken plug-in.
- Replacing code written by hand with the set-up asks with `open_confirm`.
- Share opens the Community page on its dialog. Closing the dialog goes Back to where the player came from; the editor then reads the plug-in again (`Route::LightPluginEditor`).

Settings and Community

- Settings > Devices has a Light plug-ins card that opens a page of its own: connected keyboards, My plug-ins, New, Open a file, Get more (only with a community server). The LUMI is built in.
- Community lists plug-ins made for a connected keyboard first, with a Guided or Code chip. Add shows what the plug-in can and cannot do, and its code, before it is installed.

## Settings and mic calibration

Settings is `neothesia/src/scene/settings/` and sits in the shell (`SidebarItem::Settings`). It follows the `mod.rs` / `data.rs` / `view.rs` split, with one file per section for the cards. The page state and the interactions are pure (`data.rs`, `settings/interaction.rs`); `render` only draws and queues `SettingsInteraction`s, and `update` applies them to the config and the devices. Mic calibration is `neothesia/src/scene/mic_calibration/`, a full-screen flow with the same split.

Sections and deep links

- The inner list has ten sections: General, Appearance, Devices, MIDI, Audio, Piano sound, Song folders, Community, Accessibility and About. General is a glance at the setup, and each row opens its section.
- `NeothesiaEvent::ShowSettingsSection(section)` is the deep link. `app.rs` stores the section in `Context::settings_section` before the scene is built, and the scene opens on the section last shown this session. Create and the mic calibration page use it to open Devices and MIDI.
- Audio shows Main volume and Song. "Your playing" stays hidden until player notes use the keyboard connection. Leaving Settings keeps the main volume; the song volume applies only when a paused song resumes.
- Devices and MIDI list the audio and MIDI hardware when the scene is built and when the section is shown, never in `render`. Bank import runs on a worker thread.
- Escape closes an open dialog or select first, then the LUMI options, then goes Back. Back shows only when a song was paused into Settings, and it resumes the song.
- Reset all settings asks first, in a confirm dialog. Destructive actions (remove a folder, delete the account) use `open_confirm` too.

`setting_row`

- Every row of every card is a kit `setting_row` inside a `settings_card` (see the kit index). The caller draws the control in the returned rect. A row that needs more room under its help uses `extra_h` and `setting_row_extra` (the Text size preview does). Pure sections compute card heights with `settings_card_height` before drawing.
- The LUMI options choose the song colours (same as the screen, by hand or one per note) and whether the keys with nothing to play are softly lit, at 8 % of their colour. `lumi_driver::note_lights` answers the colour of any MIDI note (rest, upcoming, sounding, waiting, flash, from low to high priority); `light_frame` puts it on the 24 keys.
- Choice tiles (`choice_tile`) hold the app theme and piano theme pickers. The piano tile shows the real `KeyboardTheme` colours, so a row reflects the setting.
- Two cards sit side by side when the card area is 1100 px wide or more (about an 1850 px window); below that they stack in one column.

Theme and text scale

- The theme, reduce motion and text scale are read from the config and the start overrides into `UiPrefs`, and resolved every frame by `frame_prefs` (`ui/theme.rs`). Changing them in Settings shows at once, with no restart.
- Follow system picks Dark or Light from the system theme, but High contrast is never replaced. Turning High contrast off brings back the theme it replaced.
- Text scale is 100, 115 or 130 %. Shell and full-flex scenes use it through `with_text_scale`; the play view and Free Play (`Stage`) use it too, on the HUD only (see "Play view and Free Play"). Layouts must hold at 130 %: the text-scale snapshots in `design/studio-stage/5/` are the check, and the shell scenes have containment tests.

Computer keyboard

- "Use the computer keyboard as a piano" is a Devices row and a first-run card. It plays through the MIDI routing like any device, by key positions (QWERTY layout), so QWERTZ and AZERTY keyboards get the same physical layout: A to K are the white keys from middle C, W E T Y U the sharps, and Z and X shift the octave (up to three either way).
- The keys play notes only while no text field has focus. The sidebar device card does not show the computer keyboard (out of scope).

Mic calibration

- Four steps on the kit `step_strip`: Get ready, Quiet, Timing and Result. Get ready shows Find C4 and Microphone cards, and warns when the sound output plays nothing ("No Output"), because the clicks must be heard.
- Starting opens the microphone. If it cannot open, the Unavailable page shows the reason, Retry and "Open MIDI settings". Quiet measures about two seconds of silence for the noise floor, and Timing plays clicks that the player plays along with, to measure the latency.
- Result shows the latency and noise floor. Accept saves them to the config. Cancel, Escape and "Back to Devices" go back and save nothing; an Accept queued when Escape arrives is dropped.

## Play view and Free Play

Both scenes use `SceneLayout::Stage`. Mockups: `design/studio-stage/6/` (`Play`, `PlayPaused`, `PlayLesson`, `FreePlay` and the variants). The play view is `neothesia/src/scene/playing/` (`mod.rs`, `score.rs`, `snapshots.rs`) with the HUD in `neothesia/src/scene/play_hud/`. Free Play is `neothesia/src/scene/free_play/` (`mod.rs`, `view.rs`, `data.rs`, `snapshots.rs`). The old `widgets.rs` and `ui/components/` are gone.

Stage theme and layout

- `ui::theme::stage_theme` draws Light as Dark: the song lights up a dark stage. Dark and High contrast stay as they are. `frame_prefs` applies it for `Stage` scenes.
- `Stage` has a flexible width (1440 to 2560) like `FullFlex`, and cuts in and out with no page transition.

The HUD's input model

- The HUD keeps its own pointer model (`play_hud/pointer.rs`): it hit-tests its layout rectangles itself and paints with the kit's `paint_*` functions. The kit's immediate widgets are not used there, because the HUD fades, and a faded control must still answer the pointer. The pause card is painted with `paint_dialog_panel` and `paint_button` for the same reason, and keeps `pause_layout` and `pause_action_at`.
- Every clickable rect is at least 44 px. The timeline stays 40 px wide, and its handles grab within 14 px.
- Shortcuts, modal rules and Escape are unchanged: Escape resumes from the pause card, and the scene handles it itself.

Hands

- With both hands the waterfall lights every note of either hand and dims only what the game alone plays (accompaniment, drums). With one hand chosen, the other hand is dimmed too and the game plays it. Free Play keeps its own look.
- The Hands control (`L`, `L+R`, `R`, 156 x 48 times the text scale) sits under the score card and fades with the timeline. It is hidden unless the song has notes for both hands, and locked in a lesson.
- A switch keeps the position and the pause state. After a switch mid-song the score, the score screen's summary, the hardest bars and the progression figures count only the notes due since the last switch, and the run is not ranked, not a best score and not kept by the coach. Restart gives a clean run.

Note map

- The timeline is a map of the song (`play_hud/note_map.rs`): a 16 px lane per hand (left, then right), low pitches on the left, the start at the bottom. Each note is a short dash, so busy passages look fuller. Accompaniment and drums are not drawn.
- Notes to come are at 95 % opacity and notes played at 35 %; the hand not being played at 20 % and 10 %.
- The playhead is a 2 px line with a faint band over the stretch on screen. The loop is a bracket with two handles on the right of the lanes.

Text scale

- Text scale applies to the HUD only (`hud_layout` and the Free Play layout take `text_scale()`). The waterfall, the keyboard and the count-in digit do not scale. The count-in digit keeps its fixed 220 px Sora 800.
- At 130 % the pill drops below the score card when the two would overlap (1440 px wide).

Notes: colours and names

- `note_style::NoteStyle` answers the colour and the name of a pitch for a hand; the waterfall, the keyboard, the LUMI and the Notes card all ask it. Colours are by hand (the shades above; accompaniment is `text_muted` grey), one per note (the note palette, a sharp at 62 %; the left hand's bars are hollow) or the piano theme's.
- Falling bars have a 6 px radius, a 3 px gap below and the faint glow. A hollow bar is filled at 25 % with a 4 px border. Notes the player does not play are drawn at 35 % opacity.
- Names are English, solfège or German, with sharps or flats. On a bar the name sits 8 px above its bottom; if it does not leave 2 px clear inside the bar (inside the border of a hollow one), it sits on a tag of the bar's colour. The bundled fonts have no sharp or flat sign, so those are drawn as strokes (`#` and `b` in running text).
- On the keyboard the names are Off, Only C (with the octave) or All; black keys are named on two lines when they are wide enough. Keys too narrow for the widest white name fall back to the C keys.
- The settings popover (450 wide, also in a lesson) chooses the names (Off, or a naming) and the colours; Off turns keyboard and falling names off. Appearance has the Notes card with a live preview, and picking a piano theme there sets the colours to the theme.

Fade and motion

- The HUD fades after 3 s idle to 30 %, and returns in 0.25 s. It fades through `gfx::with_opacity`, so the tooltip follows the fade too.
- Reduce motion snaps the tweens. In the play effects it also skips the screen shake, the streak pulse and the hit-label rise, dims the flash, and holds the count-in and the paused pulse still. The fade stays, without its movement.

Free Play

- The sound pill holds the previous and next preset buttons, the preset name and the volume button. The name is the bundled bank's real preset name ("Piano" when there is none). The volume popover has one value row (`slider_bare`).
- The keys take the same names and colours as in the play view; with no song, the hand is split at middle C (below is the left hand).
- A press has to start on the keys to play; a release always reaches the keyboard. The volume is saved when the popover closes or the scene is left.
- Device toasts use the kit: Success for connected and Warning for disconnected.

Note views

- Six views: Falling, 3D highway, Sheet music, Sheet + falling, Side scroll and Keys only (`render/note_view/`). The choice is the "Note view" grid of the play view's Settings popover (also in a lesson) and the one in Settings, Appearance; it is kept per player. Changing it never pauses, seeks or resets the score.
- `KeyboardFrame` says where a view wants the keyboard: none (along the bottom), `Horizontal { rect }` (Keys only) or `Upright { rect, low, high }` (Side scroll, one row a semitone, the song's range). The keyboard component stays the only owner of key state: the player's presses and the game's notes are separate sources.
- Keys only: each key fills before its note and stays full until the player holds it, also while the game sounds it. On a window at least 900 points high the keys take 36 % of the canvas and a visualiser stands between them and the control pill (its top comes from the HUD layout). On a smaller window the keys are as tall as the note area, and the Wait cue sits on their top, clear of the names.
- The visualiser is driven by the notes, never by the sound, so the same moment gives the same picture. It has 84 bars in the colour of the strongest note, and a few sparks a note. Notes the player does not play count 40 %. While the song waits the levels hold and the bars still tremble. Reduce motion: no trembling, no sparks.
- Side scroll: hit labels stand on a panel. A LUMI range wholly off the song's keys is announced at the nearest end.
- The Fall speed slider is off (40 %, "Not used in this view") in Sheet music and Keys only.
- The music symbols are Bravura (SIL OFL, unmodified in `assets/fonts` with its licence).

Snapshots

- `PLAY_PNG_DIR=$PWD/design/studio-stage/6 cargo test -p neothesia write_play_pngs -- --ignored` and `FREEPLAY_PNG_DIR=$PWD/design/studio-stage/6 cargo test -p neothesia write_free_play_pngs -- --ignored`. Free Play files are named `free-play-<theme>[-<w>].png`. Look at every PNG before committing it.

## Kids mode

A world without text for a child, from age 3. Mockups: `design/studio-stage/kids/Main.dc.html` and `Learn.dc.html` (the learning path). The code is `neothesia/src/scene/kids/`: `logic.rs` (rules, no drawing), `learn.rs` (one stone of the path, no drawing), `art.rs` (the note characters and pictures), `view.rs` (layout and drawing), `mod.rs` (the scene) and `snapshots.rs`.

Who is a child

- A `kids-mode` file in the player's data folder; its text is the play time in minutes (`0` for no limit, `10` or `20`). Default can never be a child.
- Set it with "For a child, from age 3" in the New player form, or with the "Kids mode" toggle in Settings, Local profiles (not for Default or the player playing).
- A child's first start writes their own settings: volume 0.7, the computer keyboard on, and first-run setup still to run if kids mode is later turned off. MIDI keyboards and the built-in synth need no setup.

In and out

- A child opens straight into kids mode: no setup and no song from the command line. No progression event and no library toast.
- Leaving (hold the padlock or Escape for 3 s, then "Leave kids mode") shuts the app down and shows "Who's playing?".
- In lists of players a child has no level. Their picker card is night blue, with a note character picked from their name.

The game

- Stage layout, always dark. Four doors: free play, wake the notes, first song, the learning path. Keys match by pitch class, and a C is the tall or the small character by the octave the child plays in (the first C asked for may be any octave); a wrong key only makes its character sway, and nothing is scored.
- With play time over, the characters fall asleep and the sound is muted until a grown-up chooses "Back to the game".
- Reduce motion keeps the characters still.

The learning path

- The fourth door (brown) leads to six stones on a dotted path: low and high sounds, do, do-ré-mi, the two phrases of Au clair de la lune, then its start whole. A stone opens when the one before has a mark; closed stones are grey; a star marks a stone played alone. The blue character stands beside the next one.
- A lesson goes listen (ear), play with the light (bulb), play without it (star). In the last part the key lights only after a wrong key or 4 s of waiting. The ear mark is a button that plays it again. The dots under the marks are coloured while the notes may be shown, grey until played after that.
- The first stone asks who sang, the tall or the small one: the other characters sleep, no key lights, and nothing moves while the note sounds. A C below the C above middle C is the tall one.
- Characters jump lower in a lesson, so that they never cover the dots.
- While the grown-ups' panel is open the lesson is held; closing it starts the listening again, or the wait.
- Marks are saved as soon as a stone ends, in `kids-learning` in the player's folder, and shown under "Learning" in the grown-ups' panel. A mark never goes down.

Added games and courses

- A fifth door (purple, a gift and pictures) shows only when the child has at least one shown pack; with none the home has its four doors.
- The shelf has 6 tiles a page (3 x 2), one picture each and no text, with a star when every stone was played alone. A game goes straight to its activity and back; a course opens a zigzag path of 1 to 8 stones with the same opening rule as the learning path.
- Four activities: Learn, Follow the light, Who sang and Wake the notes. Packs are in `kids-packs/` in the child's folder (`kids_packs.rs`), each with its marks beside it. Kids mode never reaches the network.
- The grown-ups' panel lists added packs with their progress, Shown or Hidden, and Remove with a confirm.

Snapshots

- `KIDS_PNG_DIR=$PWD/design/studio-stage/kids cargo test -p neothesia write_kids_pngs -- --ignored`. The picker's child card and the switcher are written by `write_profile_picker_pngs`, the Local profiles page by `write_settings_pngs`.
