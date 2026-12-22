# Batch 6: play view and Free Play on the kit (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its weight (Light or Standard). Implementers never dispatch subagents.

**Goal:** Move the play HUD and Free Play onto the kit and the theme tokens, give them window fill and text size, and split `ply_scene.rs`. The play view must behave exactly as it does today.

**Architecture:**
- **Pin first, then move.** Task 1 adds a hermetic scene constructor and tests that pin scoring, hands, loop, speed, lesson locks and the `HudView` the scene builds. Task 2 splits `ply_scene.rs` as a pure move, protected by those tests.
- **A new `SceneLayout::Stage`** (Task 3), used by the play view and Free Play:
  - it has flexible width like `FullFlex`, and no shell;
  - Light is drawn as Dark, and High contrast stays itself (`stage_theme`);
  - the user's text scale applies;
  - everywhere else (Escape, transitions, shell, content rect) it behaves as `Letterbox` does today.
- **The HUD keeps its own input model.** `Hud::update` keeps hit-testing its layout rects and returning `HudAction`s; only drawing changes. Task 4 exposes **paint-only** kit functions, the same painters the immediate kit widgets use, so the HUD gets the kit look without the kit's interaction model. A `gfx` opacity multiplier carries the 30 % fade.
- `play_hud/widgets.rs` is removed. Its pointer and hit logic (`Pointer`, `Interaction`, `interact`) move to `play_hud/pointer.rs`. Its drawing (`token`, `draw_icon`, `draw_button`, `draw_tooltip`, `slider`) is replaced by kit painters.
- **Free Play** (Task 7) is rebuilt on the stage with immediate kit widgets. It has no fade and no update/render split to preserve.

**Tech stack:** Rust, the `gfx` shim and the kit (`ui/kit/`), `neothesia-core` design tokens (`design/studio.rs`), `render/ply` (keyboard and waterfall renderers, unchanged except for the LUMI overlay), `effects/`, `device_routing.rs`, and egui_kittest for the snapshots.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 6, decision 16).
**Mockups:** `design/studio-stage/6/` (Play, PlayPaused, PlayPractice, PlayLesson, PlayStates, PlayLight, PlayHighContrast, PlayWide, PlayNarrow, FreePlay, FreePlayNarrow), with PNGs in `design/studio-stage/6/mockups/`.
**Questions and rulings:** `design/studio-stage/6/QUESTIONS.md`. The user approved every proposed answer (Q1–Q8) and the rulings on 2026-12-22.

## Global Constraints

- Every Global Constraint of the 0b, 0c and batch 1–5 plans still binds:
  - tokens only, with no hex or raw colour literals in the touched files (`play_hud/`, `scene/playing/`, `scene/free_play/`, and `render_lumi_range`);
  - the `TextStyle` API, nothing smaller than Caption. The count-in digit is the one exception: it keeps its fixed 220 px size and does not scale;
  - 44 px minimum hit area (the HUD's existing ≥ 40 test becomes ≥ 44 where today's rects allow it; see ruling P4);
  - reduce motion snaps every tween;
  - commit trailers (`Co-authored-by: Copilot App <223556219+Copilot@users.noreply.github.com>`);
  - public-domain titles only in fixtures (Gymnopédie No. 1, Ode to Joy);
  - no model or product names of AI assistants in code or docs;
  - tests never touch real user state: no `Context::new()`, no `Config::new()` or `save()`, no real `song_library.db`, MIDI ports, audio devices or network. Use `Config::for_tests()` and plain props.
- `cargo test --workspace` passes. Clippy for the neothesia bin stays at or below **89** warnings (today's count), with no new ones.
- **No behaviour changes** beyond `QUESTIONS.md` and the rulings below. These keep today's semantics exactly:
  - scoring and hit matching;
  - wait mode, loop and its handles, seek and scrub, speed (25–200 %, step 5);
  - hands (dimming, auto-play of the other hand), lesson locks and `lesson_exit`;
  - the fade (3 s idle, 30 %, 0.6 s out, 0.25 s in), the tooltip delay (0.4 s) and its key hints;
  - the shortcuts (Space, Esc, ← →, ↑ ↓, L, W, M) and the modal rules;
  - the pause card actions, the popovers, the fall speed save on close, resume-from-Settings;
  - run recording (`run_disturbed`), resume records, early-exit reports, the score and lesson events.

  Existing play tests must pass unchanged, unless they assert a colour, font or widget this plan replaces. If one has to change, say why in the commit.
- Copy is taken from the mockups. Where the code has a string the mockup does not show, keep the code's string.
- `render` only draws. No config writes or device calls in `render`.

## Rulings made while planning (open to the user's correction)

- **P1. The pause card is painted, not a `form_modal`.** QUESTIONS ruling 3 named `form_modal`. But the kit modal takes input itself, and the pause card's input is the HUD's (`pause_layout`, `pause_action_at`, Esc resumes). So the card keeps its hit logic and is painted with the kit dialog panel and button painters. It looks the same as the board.
- **P2. Paint-only kit functions.** The HUD needs the kit's look with its own hit testing (P1, and the fade). Task 4 makes each kit widget's drawing a public painter that takes a `Visual`. The immediate widgets call the same painter, so there is one look.
- **P3. Score number and hit labels use token styles.** The score is `H1` (Sora 700 36/44, the nearest token to the board's 40) and the hit labels are `H2` scaled by `label_pose`. This follows the tokens-only rule.
- **P4. Hit sizes.** Today's 44 px rects stay 44. The timeline stays 40 wide, as today: it is a strip, and its handles grab within 14 px. The `≥ 40` layout test becomes `≥ 44` for every control except the timeline.
- **P5. Toast icons.** Device toasts use `ToastKind::Success` (connected) and `ToastKind::Warning` (disconnected), with the kit's icon for each kind. There is no Plug icon, because the toast API takes no icon.
- **P6. `NavItem`.** `Header` is deleted with Free Play's sidebar. `NavItem` is deleted only if `ui/shell` no longer needs it. If the shell still maps `SidebarItem` to it, it stays, and `ui::components` keeps only `NavItem`.
- **P7. The timeline's ends.**
  - The bottom becomes `keyboard_top − 44`. The 44 px leave room for the elapsed time label above the keys; today the bottom is `1080 − 150 − 120`.
  - The top stays `score_card.bottom() + 110`.

## Review Focus

1. **The play loop behaves as before.** A MIDI-only player who never moves the mouse:
   - the HUD fades to 30 % after 3 s and stays there;
   - Space, Esc, ← →, ↑ ↓, L, W and M work;
   - the pause card's Resume, Restart and Leave work, with Esc on the card resuming;
   - in a lesson, speed, Wait, Loop and seek stay locked.
2. **The keyboard hit test matches the real keyboard.**
   - Clicking the on-screen keys at 1440, 1920 and 2560 plays and scores the key under the pointer.
   - Clicking just above the keys seeks nothing and plays nothing.
   - The timeline never overlaps the keys.
3. **Light theme.** With the app in Light, the play view, its popovers, its pause card and any toast shown during play use the Dark palette. Leaving to a shell page returns to Light on the next frame. High contrast stays black-stage High contrast.
4. **130 % text.**
   - The score card, title, pill, tooltips, Wait chip, popovers and pause card hold their text at 1440 and 2560.
   - The pill does not overlap the score card or the close button at 1440.
   - The waterfall, the keyboard and the count-in do not change size.
5. **Free Play.** Esc and the close button go Back. Mouse and MIDI play keys as before. ‹ › change the sound across banks. The volume slider changes the Main volume live and saves it. Nothing is scored.

---

### Task 1 (Standard): pin the play scene's behaviour

**Files:** `neothesia/src/scene/ply_scene.rs` (constructors and the test modules at the end of the file).

**Interfaces:**
- Produces `PlyPlayingScene::with_config(song: Song, session: &crate::common::SessionConfig, config: &Config) -> Self`. It holds today's body of `new`, with `Config::new()` replaced by the argument.
  - `new(song, session)` becomes `Self::with_config(song, session, &Config::new())`.
  - `new_resumed` and `new_lesson` keep their signatures. If they call `new`, add `pub(crate)` `*_with_config` twins only where a test below needs them.
- Every existing scene test switches to `with_config(.., &Config::for_tests())`, because they read the real `settings.ron` today.

- [ ] Write the pinning tests in a new `#[cfg(test)] mod behaviour_tests`, reusing the `two_hand_song` fixture (move it to a shared `test_support` module in the file):
  - `a_hit_on_time_scores_and_builds_the_streak`: set `playback_time` to a note's start, call `process_note_hit(note, 0.0)`, and assert that the score rises, the streak is 1 and the accuracy is 100. Pin the exact values the code gives today.
  - `a_wrong_key_breaks_the_streak`: hit one note, then press a pitch with no note near. Assert the streak is 0 and the score is unchanged by the wrong key.
  - `speed_from_the_session_is_clamped`: session speed `0.0` gives 0.25, `f32::NAN` gives 1.0, and `3.0` gives 2.0 (read through `hud_view().speed`).
  - `hud_view_reflects_the_scene`: a fresh scene gives `paused == false`, `looper == None`, `locked == false`, `wait_mode` from the session, `lead_in == 3.0` and `playback_time == -3.0`. After `set_loop(1.0, 2.0)`, `looper == Some((1.0, 2.0))`.
  - `lessons_lock_the_hud`: a scene from `new_lesson` gives `hud_view().locked == true`. Build the `LessonPlay` from the courses fixtures if one exists, otherwise with its fields set directly.
- [ ] Run `cargo test -p neothesia scene::ply_scene`. All pass on today's code. These are characterisation tests, so they must pass before any refactor.
- [ ] Commit `test: pin play scene behaviour and build it without settings.ron`.

### Task 2 (Standard): split `ply_scene.rs` (pure move)

**Files:** create `scene/playing/mod.rs`, `scene/playing/score.rs` and `scene/free_play/mod.rs`; modify `scene/ply_scene.rs` and `scene/mod.rs`.

**Interfaces:**
- `scene/ply_scene.rs` keeps the `PlyScene` trait and `SceneLayout`. Every existing `ply_scene::SceneLayout` and `ply_scene::PlyScene` path keeps compiling unchanged.
- `scene/playing/mod.rs` holds:
  - `PlyPlayingScene`, `LessonRun` and `LUMI_FLASH_SECS`;
  - the methods `new` … `process_note_hit` and `update_inner`;
  - the `PlyScene` impl;
  - `first_unhit_match` and `wrap_loop`;
  - the tests that target them.
- `scene/playing/score.rs` holds a second `impl PlyPlayingScene` with these methods, made `pub(super)` where they are called from `mod.rs`:
  - `save_resume_on_leave`, `lesson_exit`, `save_run`, `run_meta`, `settings_label`;
  - `create_score_data`, `submit_ranked`, `run_devices`, `report_early_exit`.
- `scene/free_play/mod.rs` holds `PlyFreeplayScene` and `SIDEBAR_WIDTH` (the sidebar goes in Task 7).
- `scene/mod.rs` keeps `pub use` so `crate::scene::{PlyScene, PlyPlayingScene, PlyFreeplayScene}` still resolve.

- [ ] Move the code with no edits beyond paths, `use` lines and visibility.
- [ ] Check that `git diff -M --stat` shows the moves, and that `cargo build` and `cargo test -p neothesia scene::` pass, the Task 1 tests included.
- [ ] Commit `refactor: split ply_scene into playing, score and free play (no behaviour change)`.

### Task 3 (Standard): the stage layout and window fill

**Files:**
- `scene/ply_scene.rs` (`SceneLayout`), `app.rs`, `ui/theme.rs`, `ui/shell/transition.rs`.
- `scene/playing/mod.rs`, `scene/free_play/mod.rs`.
- `scene/play_hud/layout.rs`, `scene/play_hud/mod.rs`.

**Interfaces:**
- `SceneLayout::Stage` is a new variant. `PlyPlayingScene::layout()` and `PlyFreeplayScene::layout()` return it.
- `app.rs`:
  - `virtual_width_for_layout(Stage, w, h)` returns `gfx::virtual_width_for(w, h)`;
  - `should_handle_global_escape`, `escape_goes_back`, the shell, the content rect and `clear_letterbox` treat `Stage` exactly as `Letterbox`.
- `transition.rs`: `should_transition` treats `Stage` as `Letterbox`, so there is no slide into or out of the play view.
- `ui/theme.rs`:
  - `pub fn stage_theme(k: ThemeKind) -> ThemeKind`: Light gives Dark, and Dark and HighContrast are unchanged.
  - In `frame_prefs`, `Stage` gives `theme = stage_theme(resolved)` and `text_scale = p.text_scale`.
  - `Letterbox` is unchanged (100 %).
- `hud_layout(canvas_w: f32, canvas_h: f32, keyboard_top: f32) -> HudLayout`:
  - `KEYBOARD_H` is deleted;
  - the timeline bottom is `keyboard_top − 44` (P7);
  - `Hud` passes `view.keyboard_top`.
- The scene's on-screen keyboard hit test (`vh() - 150.0` today) uses the keyboard renderer's real top (`piano_keyboard` position and size). `HudView.keyboard_top` comes from the same value.
- On a `vw()` change, the keyboard and waterfall are re-laid out through the existing `update_window_size()` path. If the waterfall does not re-layout, call its existing resize hook from the same place.

- [ ] Write failing tests:
  - `app.rs`: `virtual_width_for_layout(SceneLayout::Stage, 2400.0, 1080.0) == 2400.0` and `(Stage, 1080.0, 1080.0) == 1440.0`; `should_handle_global_escape(false, Stage)` is false; `escape_goes_back(Stage, false)` equals the `Letterbox` value.
  - `theme.rs`: `stage_theme(Light) == Dark`, and HC and Dark are unchanged. `frame_prefs` with Light chosen and `Stage` gives Dark and the user's 130, while `Letterbox` still gives 100.
  - `transition.rs`: no transition between `Stage` and `Shell(..)`.
  - `layout.rs`, `hud_layout_holds_at_every_width`: for `canvas_w` in 1440, 1920 and 2560, with `keyboard_top = 844`:
    - every control is inside the canvas;
    - no two controls overlap;
    - the pill does not intersect the score card or the close button;
    - the timeline bottom is ≤ 800;
    - every control except the timeline is ≥ 44 × 44 (P4).
  - `playing`: the keyboard's top at 1920×1080 is 844 (216 px high, 20 px above the bottom), and the hit-test boundary equals it.
- [ ] Implement until green. Update `layout_controls_are_big_enough_and_inside` and `layout_controls_do_not_overlap` to the new signature.
- [ ] Commit `play: stage layout with window fill and the real keyboard height`.

### Task 4 (Standard): kit painters, gfx opacity and the new kit pieces

**Files:**
- `gfx/` (where colours meet egui shapes and text).
- `ui/kit/button.rs`, `ui/kit/segmented.rs` (slider), `ui/kit/overlay.rs` (tooltip, dialog panel).
- A new `ui/kit/stage.rs` (registered in `ui/kit/mod.rs`).
- `ui/kit/gallery.rs` (one entry per new piece on the Overlays page).

**Interfaces:**
- `gfx::with_opacity<R>(alpha: f32, f: impl FnOnce() -> R) -> R` multiplies the alpha of every rect, shape, line and text drawn inside it. It nests by multiplying and restores on exit.
- Painters, each also used by its immediate widget so the look is single-sourced. Reuse the existing private drawing code and expose it:
  - `pub fn paint_button(rect: Rect, props: &ButtonProps, visual: Visual)`;
  - `pub fn paint_icon_button(rect: Rect, icon: Icon, kind: ButtonKind, visual: Visual)`;
  - `pub fn paint_play_button(cx: f32, cy: f32, diameter: f32, playing: bool, visual: Visual)`, which draws Pause when `playing`;
  - `pub fn paint_slider(rect: Rect, t: f32, visual: Visual)`, with `t` in 0..=1 along the track;
  - `pub fn paint_tooltip(anchor: Rect, text: &str, key: Option<&str>)`. It draws at once, inverted, with a `kbd` key cap, below the anchor and kept on the canvas. `tooltip` and `tooltip_deferred` use it;
  - `pub fn paint_dialog_panel(rect: Rect)`, the panel `open_dialog` draws today;
  - `pub fn paint_scrim()`: `scrim` over the whole canvas.
- New, in `stage.rs`:
  - `pub fn paint_floating_panel(rect: Rect, radius: f32)`: a `surface` fill, a soft shadow (0, 8, 24, black 35 %), and a 1 px `border` in High contrast only. Used for the HUD panels over the notes.
  - `pub fn paint_popover_panel(rect: Rect)`: `surface_raised`, radius 18, the popover shadow and a `border` hairline.
  - `pub fn toggle_chip_width(label: &str) -> f32`: icon 20 + gap 8 + the `BodyStrong`-at-18 label (use `Small` weight 600 if that is the token) + padding 14 × 2, at least 100.
  - `pub fn paint_toggle_chip(rect: Rect, icon: Icon, label: &str, on: bool, locked: bool, visual: Visual)`:
    - off: `surface_raised` fill, the icon in `text_muted`, the label in `text`;
    - on: `accent_soft` fill, a 1 px `accent` ring, the icon and label in `accent_text`;
    - locked: the chip at 40 % opacity plus a 22 px lock badge at the top-right corner, at full opacity.
  - `pub fn toggle_chip(id: WidgetId, rect: Rect, icon: Icon, label: &str, on: bool, locked: bool) -> Response`: the immediate widget, with `clicked == false` when locked.

- [ ] Write failing tests:
  - `gfx`: `opacity_multiplies_and_nests`. Record a rect drawn inside `with_opacity(0.5, || with_opacity(0.5, ..))` and assert its alpha is a quarter. After the closure, alpha is full again.
  - kit:
    - `toggle_chip_width_has_a_floor_and_grows` (≥ 100 for "Wait", wider for a long label);
    - `a_locked_toggle_chip_does_not_click` (press and release inside, `clicked == false`);
    - `button_and_paint_button_draw_the_same`, comparing recorded draws of `button` and `paint_button` with the same visual;
    - `tooltip_stays_on_canvas` (an anchor at the right edge keeps the painted tooltip inside 1920).
- [ ] Implement until green. Existing kit tests pass unchanged.
- [ ] Add a gallery entry (Overlays page) for the toggle chip (off, on, locked) and the popover panel.
- [ ] Commit `kit: painters, toggle chip, stage panels and gfx opacity`.

### Task 5 (Standard): HUD top on the kit (score card, title, pill, close, timeline, tooltips)

**Files:**
- `scene/play_hud/{panels.rs,timeline.rs,layout.rs,mod.rs}`;
- create `scene/play_hud/pointer.rs`, taking `Pointer`, `Interaction` and `interact` from `widgets.rs`;
- `scene/playing/mod.rs` (the subtitle).

**Interfaces:**
- `pointer.rs`: `Pointer`, `Interaction` and `interact(rect, p, enabled) -> Interaction` move unchanged. Add `fn visual(i: Interaction, enabled: bool, selected: bool) -> kit::Visual`.
- `hud_layout(canvas_w, canvas_h, keyboard_top, text_scale: f32)` (the scale is `neothesia_core::design::studio::text_scale()`):
  - score card: width `280 × text_scale`, height from its content: overline, `H1` score, then the overline and value rows plus padding (about 168 at 100 %);
  - pill top: `108 + 40 × (text_scale − 1)`;
  - speed value width: `84 × text_scale`;
  - the Wait and Loop widths come from `kit::toggle_chip_width`.
- Drawing:
  - the score card, pill and close button use `paint_floating_panel` (radii 18, pill fully round, close 12);
  - − + Volume Settings use `paint_icon_button` (Ghost) with kit icons Minus, Plus, Speaker or SpeakerOff, and Settings. Close uses Secondary with Close;
  - play uses `paint_play_button`;
  - Wait and Loop use `paint_toggle_chip` (icons Clock and Loop, labels "Wait" and "Loop");
  - tooltips use `paint_tooltip(anchor, text, key)` after the existing 0.4 s delay, with the existing texts and key hints ("Locked in lessons" has no key);
  - the faded group (title, pill, close, timeline, tooltips) is drawn inside `gfx::with_opacity(fade.alpha(), ..)`. The score card is outside it.
- Text and colours (QUESTIONS ruling 4):
  - score card: the overlines "Score", "Streak" and "Accuracy" (`Overline`, `text_muted`); the score in `H1` `text`; the streak in `accent_text` with the Flame icon; the accuracy in `text`;
  - title: `H2` `text`, and the subtitle in `Small` `text_muted`, both ellipsized with the existing `truncate_to_width`;
  - the speed overline "Speed", and the value in `BodyStrong` tabular;
  - timeline: the track is `track`; the fill and thumb are `accent`; the ticks are `border`; the loop band is `info` at 32 % with `info` handles; the remaining time is `Caption` `text_muted` and the elapsed time `Caption` `accent_text`.
- Subtitle:
  - `PlyPlayingScene` stores `mode: crate::common::Mode` (or the type `session.mode` has) and `hands: HandSelection` at construction and in `set_hands`;
  - `hud_view` builds the subtitle with `pub(crate) fn play_subtitle(composer: Option<&str>, mode_label: &str, hands: Option<&str>) -> String`, which joins the present parts with " · ";
  - the composer comes from `song_library::models::split_title_composer`;
  - the hands part is `None` when `midi_file::hand_tracks` is `None`;
  - in a lesson the subtitle stays `lesson.play.label`.
- `title` is unchanged. Any test that pins "MIDI Performance" changes to the new subtitle; say so in the commit.

- [ ] Write failing tests:
  - `play_subtitle_joins_present_parts`: `(Some("Erik Satie"), "Practice", Some("Right hand"))` gives "Erik Satie · Practice · Right hand", and `(None, "Play", None)` gives "Play";
  - `hud_layout_grows_with_text_scale`: at 1.3 the score card is 364 wide, the pill top is 120, and the Task 3 width and overlap rules still hold at 1440 and 2560;
  - `faded_group_draws_at_fade_alpha`: record a render with the fade at 0.3, and assert that the title text is at 30 % alpha and the score text at full.
- [ ] Implement until green. `pill_actions_match_controls`, `locked_lessons_ignore_speed_wait_and_loop`, the timeline tests and `shortcuts_become_actions` pass unchanged. `volume_icon_follows_gain_and_mute` may change to the two-icon mapping (Speaker or SpeakerOff); say so in the commit.
- [ ] Commit `play: HUD top on the kit and tokens`.

### Task 6 (Standard): HUD overlays on the kit, `widgets.rs` removed

**Files:** `scene/play_hud/{popovers.rs,overlays.rs,feedback.rs,mod.rs}`; delete `scene/play_hud/widgets.rs`.

**Interfaces and drawing:**
- Popovers keep `popover_rect` and `pop_layout` and their hit logic:
  - the panel is drawn with `paint_popover_panel`, the sliders with `paint_slider`, and the rows ("Mute"/"Unmute" with an "M" key cap, "All settings ›") as kit rows on `surface`;
  - Volume: "VOLUME" overline, the value `{n}%` or "Muted", and "0%" and "200%" captions;
  - Fall speed: "FALL SPEED" overline, `{n}%`, and the captions "Slower" and "Faster";
  - "All settings" is a link in `accent_text` with ChevronRight, hidden in lessons as today.
- Pause card (P1):
  - `paint_scrim()`, then `paint_dialog_panel` at the existing `pause_layout` rect;
  - the "Paused" overline, the title in `H2`, and the subtitle "{mode} · {hands} · {elapsed} of {length}" in `Small` `text_muted`. In a lesson it is the lesson label;
  - three `paint_button`s at the existing button rects: Primary "Resume" (Play icon, with a "Space" key cap at the right), Secondary "Restart" (Retry), DangerOutline "Leave" (Logout).
- Count-in: the digit is drawn in `accent`, keeping its fixed 220 px font path and pose.
- Wait chip: `paint_floating_panel` as a pill, a pulsing `accent` dot, and `BodyStrong` text. The text is today's "Waiting for …" string.
- Hit labels (P3): `H2` in `accent_text` (PERFECT), `info` (GOOD), `text_muted` (OKAY) and `danger` (MISS), posed by `label_pose`.
- The flash colour comes from the effect as today. The scrim and dim use the `scrim` token instead of black at 62 %.
- `widgets.rs` is deleted. Nothing in `scene/play_hud/` or `scene/playing/` uses `neothesia_core::design::colors` any more.

- [ ] Write failing tests:
  - `no_design_colors_in_the_play_view`: a source test that reads every `.rs` file under `scene/play_hud/` and `scene/playing/` and asserts none contains `design::colors` or `Color::from_hex`;
  - `pause_subtitle_reads_mode_hands_and_time`: `pause_subtitle("Practice", Some("Right hand"), 72.0, 185.0)` gives "Practice · Right hand · 1:12 of 3:05".
- [ ] Implement until green. `pause_buttons_map_to_actions`, `popover_rect_stays_on_canvas`, `fall_speed_slider_round_trips_in_steps`, `slider_unit_clamps_to_the_track` and the feedback tests pass. `each_quality_has_its_own_word_and_colour` may change to token colours; say so in the commit.
- [ ] Commit `play: popovers, pause card and feedback on the kit; remove play_hud widgets`.

### Task 7 (Standard): Free Play on the stage

**Files:** `scene/free_play/mod.rs` (state and update), create `scene/free_play/view.rs` (drawing and layout), `ui/components/` (P6).

**Interfaces:**
- `pub fn free_play_layout(canvas_w: f32, keyboard_top: f32, text_scale: f32) -> FreePlayLayout { title: Rect, pill: Rect, prev: Rect, sound: Rect, next: Rect, volume: Rect, close: Rect, popover: Rect }`:
  - the pill is centred at y `108 + 40 × (text_scale − 1)`, 64 high;
  - prev and next are 44 px, with the sound label at least 260 wide, then a divider, then a 44 px volume button;
  - close is 48 px at `canvas_w − 88, 40`;
  - the popover is 300 wide, under the volume button, and kept on the canvas.
- `render` draws, using immediate kit widgets with ids under `WidgetId::new("free_play")`:
  - the `bg` stage and the keyboard (geometry as in the play view);
  - the title "Free play" (`H2`) and the subtitle "Play anything. Nothing is scored." (`Small` `text_muted`);
  - `paint_floating_panel` for the pill, `icon_button` Ghost for Back (previous) and ChevronRight (next), with tooltips "Previous sound" and "Next sound";
  - the sound label: the overline "Sound · {bank}" and the preset name in `BodyStrong`. The strings come from `current_soundfont_name()`'s parts; the default bank reads "Bundled piano";
  - `icon_button` Speaker, which toggles the popover;
  - `icon_button` Secondary Close.
  - Clicks are stored as pending actions and applied in `update` (`step_soundfont`, the gain, Back).
- Volume popover (Q4): `paint_popover_panel`, the "MAIN VOLUME" overline, `{n}%`, and the kit `slider` over `audio_gain` in 0.0..=1.0, step 0.05.
  - A change applies live as Settings → Audio does (`live_audio_gain` / `config.set_audio_gain`) and is saved with `ctx.config.save()` when the popover closes. The ±0.1 buttons go.
  - Escape or a click outside closes the popover first. Otherwise Escape goes Back, as today.
- Removed: `Header`, the 256 px sidebar, `SIDEBAR_WIDTH`, `render_freeplay_sidebar` and the attached-song line. `Route::FreePlay(Option<Box<Song>>)` keeps its shape. Ignoring the song is fine (QUESTIONS ruling 11).
- P6: delete `ui/components/header.rs` and `Header`. Delete `NavItem` only if `ui/shell` no longer needs it.

- [ ] Write failing tests in `view.rs`:
  - `free_play_layout_holds_at_every_width`: at 1440, 1920 and 2560, at 100 and 130 %, the controls are inside the canvas, do not overlap, are ≥ 44, and the pill clears the close button;
  - `popover_stays_on_canvas`;
  - `escape_closes_the_popover_before_leaving`, using pure state: with the popover open, Esc closes it and returns no event; a second Esc returns `Back`.
- [ ] Implement until green.
- [ ] Commit `free play: stage, sound pill and main volume on the kit`.

### Task 8 (Standard): reduce motion, device toasts and the LUMI overlay

**Files:** `scene/play_hud/{logic.rs,feedback.rs,overlays.rs,mod.rs}`, `scene/playing/mod.rs`, `device_routing.rs`, `render/ply/piano_keyboard.rs` (`render_lumi_range` only).

**Interfaces:**
- Under reduce motion (`crate::ui::theme::reduce_motion()`, read at the call sites):
  - the pure pose functions gain a `reduce: bool` parameter: `label_pose(age, reduce)` has no rise and scale 1, only the fade; `streak_pulse(since, reduce)` is always 1.0; the countdown pose is scale 1 with no pop;
  - the Wait chip dot does not pulse;
  - `HudFade::update` jumps straight to its target;
  - the scene skips `trigger_shake`, and draws the flash at 40 % of its alpha.
- `device_routing.rs`:
  - connect gives `Some(format!("Connected: {}", info.name))` with Success;
  - disconnect gives `Some(format!("Disconnected: {name}"))` with Warning, where `name` is the device's name if the routing or device list still knows it, otherwise the id;
  - if the toast field carries no kind today, add one (`toast: Option<(ToastKind, String)>` or equivalent) and map it where `app.rs` shows it.
- `render_lumi_range`:
  - the bracket and the hint arrow use `theme().info`;
  - the banner is a kit `chip` with Info tone reading "LUMI octave up" or "LUMI octave down", centred over the bracket.

- [ ] Write failing tests:
  - `logic`: `label_pose(0.5, true)` has rise 0 and scale 1.0, and its alpha equals `label_pose(0.5, false)`'s; `streak_pulse(0.0, true) == 1.0`; `HudFade` with reduce jumps to `FADE_FLOOR` in one update past 3 s;
  - `device_routing`: `connect_toast` expects "Connected: LUMI Keys"; a new `disconnect_toast_names_the_device` expects "Disconnected: LUMI Keys" when the device was known;
  - a source check that `render_lumi_range` contains no `Color::new(` literal.
- [ ] Implement until green.
- [ ] Commit `play: reduce motion in play effects, plain device toasts, LUMI overlay on tokens`.

### Task 9 (Standard): snapshot writers

**Files:** create `scene/playing/snapshots.rs` and `scene/free_play/snapshots.rs` (both `#[cfg(test)]`).

**Interfaces:**
- `write_play_pngs` (ignored, `PLAY_PNG_DIR`) and `write_free_play_pngs` (ignored, `FREEPLAY_PNG_DIR`), built on the `render_png` pattern of `scene/settings/view.rs`:
  - `kit::reset()`, then reduce motion on;
  - `theme::with_theme(stage_theme(kind), ..)`, so the Light shots use the stage palette;
  - `egui_kittest::Harness` at `(w, 1080)` and `set_virtual_camera(w)`;
  - for 130 %, `with_text_scale(130, ..)`.
- Fixture:
  - a `Song` built in memory, like `two_hand_song`: a three-bar, two-hand phrase, titled "Erik Satie - Gymnopédie No. 1" so the composer split runs;
  - the real `PianoKeyboardRenderer` and waterfall renderer from `Config::for_tests()`, if they build without a `Context`. Otherwise use the keyboard renderer and skip the waterfall, and say so in the commit;
  - the HUD drawn from a fixture `HudView` and a `Hud` set to each state, through test-only setters on `Hud` if needed (modal, fade alpha, hover target, countdown time).
- Shots, file names `play-<state>-<theme>[-<w>][-130].png`:
  - `play`, `paused`, `practice` (Wait and Loop on at 75 %, the chip "Waiting for G5"), `lesson` (count-in 2, locked), `volume`, `settings` and `idle` (fade 0.3), each in dark, light and high_contrast at 1920;
  - `play` at 1440 and 2560 in dark;
  - `play` high_contrast at 130 %.
- Free Play shots, file names `free-play-<state>-<theme>[-<w>].png`: `free-play` (with the volume popover) in dark, light and high_contrast; `free-play` dark at 1440.

- [ ] Run each writer into an absolute temp dir and check the files exist and are non-empty. Do not commit PNGs in this task.
- [ ] Commit `test: play and free play snapshot writers`.

### Task 10 (Light): docs and cleanup

- [ ] `design/STUDIO_STAGE.md`:
  - the header note: "The play view and Free Play use the Stage layout (window fill, dark stage in Light)";
  - the Shell section: describe `SceneLayout::Stage`;
  - kit index: add `paint_*` painters, `toggle_chip` and `toggle_chip_width`, `paint_floating_panel`, `paint_popover_panel` and `gfx::with_opacity`;
  - a new "Play view and Free Play" section: the stage theme, the HUD's input model (P2), text scale on the HUD only, the fade via opacity, reduce motion in effects, and the Free Play pill.
- [ ] `AGENTS.md`: add `PLAY_PNG_DIR` and `FREEPLAY_PNG_DIR` to the snapshot variables; set the clippy ceiling line to **89**; "Current state": batch 6 built, awaiting review and merge.
- [ ] `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`: a "Batch 6 (play view and Free Play)" section with the deferred items from the ledger (left empty for the controller to fill with review findings).
- [ ] Run `cargo build` and clippy to confirm nothing dangles (no unused `ply_fonts` items or dead `design::colors` users introduced by this batch).
- [ ] Commit `docs: play view and Free Play on the kit`.

## Out of scope for batch 6

- An input chip, auto-pause on unplug, and microphone or LUMI badges in the HUD (Q5).
- A Studio Stage piano theme, and any change to the waterfall or keyboard rendering beyond the LUMI overlay (Q6).
- Notes or effects on Free Play's empty stage (Q7), and recording from Free Play.
- A lesson goal chip (Q8).
- Changing the play view's 0–200 % song volume (Q4).
