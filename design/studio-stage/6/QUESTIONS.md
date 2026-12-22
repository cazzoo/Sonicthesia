# Batch 6 mockups: open questions and proposed rulings

These are the boards for batch 6 (the play view and Free Play on the kit). They are drawn from the current code:
- `neothesia/src/scene/ply_scene.rs` (the `PlyScene` trait, `PlyPlayingScene` and `PlyFreeplayScene`);
- `neothesia/src/scene/play_hud/` (`layout`, `logic`, `panels`, `popovers`, `timeline`, `overlays`, `feedback`, `widgets`);
- `render/ply/piano_keyboard.rs`, `render/ply/waterfall/`, `device_routing.rs` and `ui/theme.rs`.

The HUD's layout, behaviour and #61 interactions stay as they are. The boards change only colours, type and widgets, except where a ruling or a question says a change is new. The rulings are the main session's calls, open to the user's correction. The questions need the user's answer before the plan is written.

## Boards

| Board | Size, theme | Shows |
|---|---|---|
| `Play.dc.html` | 1920, dark | Normal play in Practice, right hand: the score card, the title with the new subtitle, the control pill, the close button, the vertical timeline, a PERFECT label, the left hand dimmed and auto-played, and the Wait tooltip |
| `PlayPaused.dc.html` | 1920, dark | The pause card (Resume, Restart, Leave) over the scrim |
| `PlayPractice.dc.html` | 1920, dark | Wait and Loop on, at 75 %: the song holds on G5, the "Waiting for G5" chip, the loop band and handles, and the time tooltip on a handle |
| `PlayLesson.dc.html` | 1920, dark | A lesson rung: the 3-2-1 count-in, the lesson label as subtitle, Speed, Wait, Loop and the timeline greyed with lock badges, and the "Locked in lessons" tooltip |
| `PlayStates.dc.html` | 1920, dark | 1:1 crops: the Volume popover, the Settings popover, the idle fade (30 %), the LUMI range with "LUMI octave UP", the device-unplugged toast, and Miss |
| `PlayLight.dc.html` | 1920, light | Light theme, A (proposed: the stage keeps the dark palette) against B (light kit panels over the dark stage): the pill with Volume open, and the pause card (Q1) |
| `PlayHighContrast.dc.html` | 1920, high contrast, 130 % text | The black stage, white hairlines, the HC accent, and the HUD text at 130 % (Q2) |
| `PlayWide.dc.html` | 2560 (21:9), dark | Window fill: the keyboard and waterfall span the width, and the HUD stays anchored (Q3) |
| `PlayNarrow.dc.html` | 1440 (4:3), dark | Window fill at the narrowest width: the pill clears the score card by 32 px |
| `FreePlay.dc.html` | 1920, dark | Free Play on the stage: title, the sound pill (previous, bank and preset, next), the Main volume popover, and a held chord |
| `FreePlayNarrow.dc.html` | 1440, dark | Free Play with window fill, and the "Next sound" tooltip |

The PNGs are in `mockups/`. They are rendered with headless Chrome at each board's own size (1920×1080, 2560×1080 or 1440×1080). The boards are static HTML with no `sc-for` templates, so they render without `support.js`.

Fixtures use public-domain music only (Satie's Gymnopédie No. 1 and Beethoven's Ode to Joy). The device and sound names are made up.

The notes and keys are drawn as the default **Modern** piano theme draws them today:
- one colour per pitch class, green `(76,175,80)` for naturals and `(46,125,50)` for sharps;
- the other hand at half brightness;
- square bars with a 2 px glow and a top highlight;
- 88 keys at 95 % of the width, 216 px high, 20 px above the bottom.

The rendering of the waterfall and keyboard is not part of this batch (Q6).

"PlayRail" from the kickoff is `PlayNarrow`, because the play view has no sidebar and so no rail. 1440 is the narrowest window-fill width.

## Proposed rulings

### Scope and layout

1. **Behaviour is unchanged.** The following stay exactly as #61 built them:
   - controls, shortcuts (Space, Esc, ← →, ↑ ↓, L, W, M) and the lesson lock rules;
   - the fade (3 s idle, 30 %, 0.6 s out and 0.25 s in);
   - the popovers, the pause card, the count-in, the Wait chip, the timeline (seek, scrub, bar ticks, loop handles), the hit labels, the streak pulse, the shake and the run-recording rules.
2. **The positions are today's**:
   - the score card at 40, 40;
   - the title between the card and the close button, from y 28;
   - the pill centred at y 108, 64 high, with today's slot order and widths;
   - the close button 48 px, 40 px from the top-right corner;
   - the timeline 40 px wide at x 40.

   Two things change:
   - the score card grows from 150 to about 168 px high, because the kit type is taller;
   - the timeline's top follows the card, through the existing `card bottom + gap` rule.

### The kit mapping (`play_hud/widgets.rs` is removed)

3. **Each HUD part maps to a kit piece:**

   | Today | Kit |
   |---|---|
   | `draw_button` (− / +, Volume, Settings) | `icon_button`, Ghost, 44 px |
   | The play circle | `play_button`, 56 px |
   | The close X | `icon_button`, Secondary, 48 px, with a "Pause menu · Esc" tooltip |
   | The WAIT / LOOP buttons | A new kit `toggle_chip` (icon, label, on/off, locked), 44 high and at least 100 wide. On, it shows `accent_soft` with `accent_text` and a 1 px `accent` ring, like a selected segment. Locked, it is at 40 % with a lock badge that stays at full opacity |
   | `draw_tooltip` (a pale literal) | The kit `tooltip` (inverted, with a key cap), still after 0.4 s |
   | `slider` | The kit `slider` |
   | The popover panels | A new kit `popover_panel(anchor, w, body)`: `surface_raised`, radius 18, popover shadow and a hairline. It holds the existing Volume and Fall speed bodies |
   | The pause card | `form_modal` (not dismissable by scrim), with three full-width buttons: Primary "Resume" with a Space key cap, Secondary "Restart", DangerOutline "Leave". Esc on the card still resumes |
   | `draw_icon` shapes | Kit icons: Play, Pause, Minus, Plus, Clock, Loop, Speaker, SpeakerOff, Settings, Close, Retry, Logout, Lock, Flame. The 0–3 volume bars become Speaker, or SpeakerOff when muted |

   `toggle_chip` and `popover_panel` get kit tests and kit index entries. They are not painted locally (the AGENTS rule).
4. **Colour and type tokens:**
   - HUD panels (score card, pill, close, Wait chip) are `surface` with a soft shadow, because they float over notes. High contrast adds a 1 px `border`.
   - Every colour comes from `theme()`. No `design::colors` constants remain in the play view or Free Play.
   - Score card:
     - The overlines read "Score", "Streak" and "Accuracy". "CURRENT SCORE" goes.
     - The score is Sora 700 40/46 in `text`.
     - The streak is `accent_text` with the Flame icon, and the accuracy is `text`.
     - The 4 px accent edge and the blue and coral numbers go.
   - Title: H2 in `text` with a soft text shadow so it reads over a passing note, and the subtitle in Small `text_muted`.
   - Hit labels: Sora 800 28. PERFECT is `accent_text`, GOOD `info`, OKAY `text_muted` and MISS `danger`.
   - Count-in: Sora 800 220 in `accent`.
   - Timeline:
     - the track is `track`, the fill and thumb `accent`, the ticks `border`;
     - the loop band is `info` at 32 %, with `info` handles;
     - the times are Caption, tabular: the remaining time in `text_muted`, the elapsed time in `accent_text`.
   - Wait chip: a pill with a pulsing `accent` dot and BodyStrong text.
   - Scrim: the `scrim` token, replacing black at 62 %.
5. **The title's subtitle becomes real.** Today it is the hard-coded "MIDI Performance".
   - New: "{composer} · {mode} · {hands}".
     - The composer comes from the file name, as in batch 1, and is omitted when there is none.
     - The mode is Learn, Practice or Play (`session.mode.label()`).
     - The hands are Left hand, Right hand or Both hands. This part is omitted when the song has fewer than two note tracks, as on Song details.
   - In a lesson it stays `lesson.play.label`.
   - The pause card's subtitle is "{mode} · {hands} · {elapsed} of {length}".
6. **Device toasts lose the emoji.** They become "Connected: {name}" (Success, Plug icon) and "Disconnected: {name}" (Warning, Plug icon). Today they read "🎹 Connected: …" and "🎹 Disconnected: {id}".
   - The disconnect toast uses the device name where the routing still knows it, otherwise the id.
   - The `device_routing.rs` test strings change with it.
7. **Reduce motion reaches the play view.** It does not today. With reduce motion on:
   - shake is off and the milestone flash is dimmed (the spec);
   - the count-in digit does not pop;
   - hit labels fade in place without rising;
   - the streak and the Wait-chip dot do not pulse;
   - the HUD fade jumps instead of easing.

### Themes and text size

8. **Light theme: the play view and Free Play draw with the Dark palette** (spec decision 9).
   - This uses the existing `ui::theme::with_theme(ThemeKind::Dark, …)` around the scene's render, as the batch 4 piano roll does.
   - Toasts raised while the scene is shown use the same palette.
   - High contrast uses its own palette (the black stage). See Q1 for the alternative.
9. **Text size applies to the HUD only** (Q2).
   - It scales the score card, title, pill labels, tooltips, Wait chip, hit labels, pause card and popovers.
   - The score card widens to 280 × scale. The pill grows to fit, and its top moves down by 40 × (scale − 1) px so it clears the taller title.
   - The waterfall, keyboard, timeline track, count-in digit and LUMI overlay do not scale.
   - The `frame_prefs` rule that forces 100 % for letterbox scenes is replaced by a play-scene rule.

### Window fill

10. **The play view and Free Play opt in to window fill** (Q3).
    - The virtual height stays 1080, and the width follows the window, between 1440 and 2560. There is no shell.
    - The waterfall and keyboard already size from the canvas width (95 %). The HUD layout already reads `canvas_w`: the card is anchored left, the close button right, the pill centred.
    - Two fixes are needed:
      - the HUD's `KEYBOARD_H = 150` and the on-screen-keyboard hit test (`vh() - 150`) are aligned with the real 216 px keyboard;
      - the timeline is clamped to the real keyboard top.

### Free Play

11. **Free Play moves onto the stage.**
    - The legacy `Header` and the 256 px sidebar go. These are the last users of `ui::components::Header` and `NavItem`, which are deleted.
    - The stage has the same background and keyboard geometry as the play view, and no waterfall (today there is none either).
    - Title "Free play" and subtitle "Play anything. Nothing is scored."
    - A close button at the top right, and Esc, go Back, as today.
    - The sound pill:
      - two icon buttons (the kit Back and ChevronRight icons) cycle presets across banks, as today's Prev and Next do;
      - the middle shows "SOUND · {bank}" over the preset name, "Bundled piano" by default;
      - a Volume button opens the kit popover over the Main volume (Q4).
    - The attached-song line goes. Only the legacy Header passes a song into Free Play; Home and Library pass none.

### The file split

12. **`ply_scene.rs` is split with no behaviour change, as its own first commit:**
    - `scene/ply_scene.rs` keeps the `PlyScene` trait;
    - `scene/playing/mod.rs` holds `PlyPlayingScene`;
    - `scene/playing/score.rs` holds `create_score_data`, `submit_ranked`, the run save and the early-exit report;
    - `scene/free_play/mod.rs` holds `PlyFreeplayScene`;
    - `play_hud/` stays as the HUD module, minus `widgets.rs`.

    The existing tests move with their code.
13. **Snapshots.** A new `PLAY_PNG_DIR` writer renders the HUD from fixture `HudView`s over a fixture waterfall:
    - play, paused, Wait and Loop, lesson with count-in, the Volume and Settings popovers, and idle;
    - Free Play, with `FREEPLAY_PNG_DIR`;
    - each in Dark, Light and High contrast, at 1920, 1440 and 2560, plus 130 %.

    The writer does not construct the full app or open real user state.

## Questions for the user

1. **The Light theme in the play view.** Spec decision 9 keeps the stage dark in Light. The open part is the HUD panels.
   - *Proposed: A.* The whole play view, panels included, uses the Dark palette when the app is Light, so it looks the same as in Dark. Toasts follow while the scene is shown.
   - *Trade-off:* switching between Light pages and the play view is a hard change from light to dark.
   - *Alternative: B.* Light kit panels float over the dark stage. They match the rest of the app, but they glare against the falling notes. At 30 % idle fade, they turn into grey smudges over the waterfall. The title, which has no panel, must keep stage ink either way.
2. **Text size in the play view** (deferred from batch 5).
   - *Proposed:* scale the HUD text only (ruling 9), and leave the waterfall, keyboard and count-in at 100 %. The people who set 130 % need the score, the Wait chip and the pause card most.
   - *Trade-off:* at 130 % the pill is about 800 px wide and 12 px lower. The score card is 364 px wide and about 205 high. The HUD covers about 40 px more of the top of the waterfall, though the HUD fades at idle and the notes are read near the keyboard.
   - *Alternative:* keep the play view at 100 % (today's rule) and say so in Accessibility.
3. **Window fill in the play view.** The proposal is yes, for the play view and Free Play.
   - *Why it does not hurt readability:*
     - At 4:3 (1440 virtual), the keys are exactly as wide on screen as in today's letterbox, because both scale by the window width. But the HUD is a third larger, and the waterfall uses the full height instead of black bars.
     - At 21:9 (2560), the keys are a third wider and the bars on the sides go.
     - Windows wider than about 2.37:1 still get side bars, from the 2560 cap.
   - *Trade-off:*
     - at 2560 the score card and the close button are far apart, though the pill stays centred;
     - every HUD layout test runs at three widths;
     - the play view loses its fixed-geometry simplicity.
   - *Alternative:* keep the 16:9 letterbox.
4. **Volumes.**
   - Free Play's volume is the Main volume (`audio_gain`). Today it has ±10 % buttons with no ceiling. *Proposed:* the kit popover with a 0–100 % slider in 5 % steps, as in Settings → Audio.
   - The play view's Volume popover is the song volume at 0–200 % (from #61), while Settings → Audio shows Song at 0–100 %. *Proposed:* keep 0–200 % in play, since it is #61's behaviour.
   - *Trade-off:* the two ranges differ. Making both 0–100 % changes #61.
5. **Input indicators and unplugging.** The kickoff suggested "mic only" and "disconnected device" states.
   - The play HUD shows no input today: no MIDI, microphone or LUMI badge.
   - Unplugging only raises the app-level toast, and the song plays on (no pause).
   - *Proposed:* no new indicator or auto-pause in batch 6. The boards show today's behaviour: the toast, and the LUMI range overlay on the keyboard.
   - *Alternative:* add an input chip under the score card ("Digital Piano", "Microphone · 38 ms") and pause the song when the active device disconnects. This is new behaviour that touches routing and the run rules, so it would be its own task.
6. **Note colours and the LUMI overlay.**
   - The default Modern theme draws green notes, and the spec's Studio Stage piano theme (the note palette) was never built. The LUMI bracket and banner use a lavender literal (`#DB90FF`) inside the keyboard renderer.
   - *Proposed:* leave the waterfall and keyboard rendering alone in batch 6 (the scope says only the HUD changes). Move only the LUMI overlay to tokens: `info` for the bracket, and the banner as a kit chip with Info tone reading "LUMI octave up" or "LUMI octave down".
   - *Alternative:* add a "Studio" piano theme from the note palette and make it the default. That is a rendering change and a visible change for every player, so it would be its own batch.
7. **Free Play's empty stage.**
   - *Proposed:* keep it as today, keyboard only.
   - *Alternative:* notes that rise from the keys as you play. That is feature work, not adoption.
8. **No lesson instructions in the play view.**
   - A rung shows only its label as the subtitle, greyed controls and the dimmed other hand. The instructions live on the lesson card before the rung (batch 3).
   - *Proposed:* keep it that way.
   - *Alternative:* a small goal chip ("Goal: 80 % accuracy") under the title. This is new, and it needs the rung's goal passed into the HUD.
9. **Open from earlier batches**, listed so they are not lost:
   - the empty-challenges copy on Profile (batch 2);
   - Watch mode and favourites are still not built.

## What the code constrains

- **The HUD is Dark-only today.**
  - `play_hud` and `ply_scene.rs` draw with `neothesia_core::design::colors` constants, and none of the `design/studio.rs` tokens.
  - `widgets.rs` has its own button, icon, tooltip (a literal pale fill) and slider.
  - Letterbox scenes are forced to 100 % text and the 1920 canvas (`ui/theme.rs` `frame_prefs`, `app.rs`).
- **The layout is already width-aware.** `hud_layout` takes `canvas_w`, and the keyboard and waterfall size at 95 % of the canvas. Two things are not:
  - `KEYBOARD_H = 150` (the HUD and the mouse hit test) does not match the real 216 px keyboard;
  - the timeline bottom is computed from that 150.
- **Free Play** is a second scene in the same file. It draws:
  - the legacy `Header` (with nav), the last user of `ui::components::Header` and `NavItem`;
  - a 256 px sidebar.

  Its volume is `audio_gain` in ±0.1 steps with no upper clamp. The `song` it carries comes only from the legacy Header.
- **The waterfall:**
  - colours notes by pitch class from the piano theme, and shows the hand by dimming only (`channel == 0`, or the dimmed tracks);
  - draws nothing for hit, missed or played notes;
  - has no grid, guides or labels;
  - ignores `background_color` (the scene clears to a fixed colour).
- **No device, microphone or LUMI state reaches the HUD.** The LUMI range, shift banner and hint arrow are drawn by the keyboard renderer. Connect and disconnect are app-level toasts with an emoji (`device_routing.rs`). Mid-song unplugging changes nothing in the scene.
- **The volumes differ.** The play view's volume is the runtime song gain, 0–200 %, saved nowhere. Free Play's is the Main volume.
- **The fall speed popover** writes `animation_speed` (100–1000, shown as a % of 400) when it closes.
- **Lessons** lock Speed, Wait, Loop and seek. Leave goes through `lesson_exit()`. The lesson label is the only lesson copy in the scene.
- **Reduce motion** is read by the shell scenes, but not by the play view or its effects.
- **Testing.**
  - The HUD is driven by a plain `HudView`, so HUD snapshots need no `Context`.
  - The full scene does, and it needs a song. The hermetic `Context` gap from batch 2 still applies.
  - The glyph test reads every string literal, so the new copy must stay within the bundled fonts. "·" and "–" are already used, and the arrows in the sound pill are kit icons, not glyphs.
