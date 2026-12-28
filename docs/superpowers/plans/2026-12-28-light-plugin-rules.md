# Light plug-ins: "If ... then ..." rules and guided set-up

Approved mockup: https://claude.ai/artifact/SjBfoSe3oAVw3ZWUf89jq8 (sources: /mnt/project-files/maquettes/plugins-guide/project/Regles.dc.html and Main.dc.html). It replaces the wired blocks view. Code stays.

A plug-in now has two parts:
- **How** the keyboard is lit: the existing `body` (blocks data or code). The set-up assistant writes it; the player no longer sees boxes and wires.
- **What** is lit when: a new list of rules.

## Part A: rules, and their effect in a song

`light-plugins/src/rules.rs` (pure, exported):

```rust
pub enum When { Waiting, Right, Wrong, Press }
pub enum RuleHand { Any, Right, Left }
pub enum What { Key, Octaves, Every, Dark }
pub enum RuleColour { Hand, Fixed(Rgb) }
pub struct Rule { pub when: When, pub hand: RuleHand, pub what: What, pub colour: RuleColour }
/// One key and what is happening to it. A right or wrong key is also a press.
pub enum KeyState { Waiting, Right, Wrong, Pressed }   // Pressed: neither right nor wrong
pub struct KeyEvent { pub key: u8, pub state: KeyState, pub left: bool, pub colour: Rgb } // colour = that of its hand
pub struct Applied { pub lit: [Option<Rgb>; 128], pub fired: Vec<bool> }
pub fn apply(rules: &[Rule], events: &[KeyEvent]) -> Applied
```

apply: `decided = [false; 128]`; for each rule in order, for each event it matches (`Press` matches Right, Wrong and Pressed; the hand must fit), the keys are: Key and Dark = the event's key; Octaves = every k with k % 12 == key % 12; Every = all 128. For each key not decided: decide it, set `lit` to the colour (None for Dark), mark the rule fired. So the higher rule wins.

- `LightPlugin.rules: Vec<Rule>` with `#[serde(default)]` giving `[Waiting, Any, Key, Hand]`, which is what plug-ins did before rules. At most 8 rules; an empty list is allowed (nothing is lit). Format stays 1 (nothing has been released).
- `starting_rules(one_colour: bool)`: several colours: Right Any Key green 30D158; Wrong Any Key red FF3B30; Waiting Any Key Hand. One colour: Waiting only, as green and red would look the same.
- `KeyLights` spreads messages by its byte budget. `Every` lights up to 128 keys: test that it converges and never exceeds the budget.

Driver: in a song each keyboard gets its own `apply(plugin.rules, events).lit`. `LightView` now holds `Vec<KeyEvent>`. `preview` keeps taking the 128 wanted colours.

Playing scene, `light_view()`:
- Waiting: the player's sounding notes and the keys wait mode waits for (the notes of today's light_view), with hand and hand colour from the note style.
- Right / Wrong: a key the player holds, judged when it was pressed (where `lumi_flashes` is pushed), until released but shown for at least 0.15 s. Its hand is that of the note it matched, else the side of middle C. Clear it wherever `lumi_flashes` is cleared (seek, loop, restart) and on pause as the code does for held keys.
- A press that is not judged (player's own notes not scored, paused, intro): Pressed.
- A judged-right key whose note still sounds yields both events; rule order decides.
- LUMI behaviour must not change.
Tests: apply (order, hand, octaves at 0 and 127, every, dark masks a lower rule, fired), parsing an old file without rules, 9 rules refused, driver with two keyboards and different rules, scene events for wait / hit / wrong / release / seek.

## Part B: the editor

Tabs: `Rules` and `Code`. Header: back, name (click to rename), tabs, "Set up the lights", Share, "Use on my keyboard" as now.

**Rules tab**, as the mockup: one row per rule, "If [when] [hand] then [what] [colour]"; tap a word to open its choices in the panel under the list; the row that acts gets an amber border. Words, exactly:
- when: "a note is waiting for me", "I play the right note", "I play a wrong note", "I press any key"
- hand: "any hand", "right hand", "left hand"
- what: "light that key", "light it in every octave", "light every key", "keep it dark"
- colour: "in its hand colour" plus "in red/orange/yellow/green/light blue/blue/purple/pink/white" (values: COLOURS of colours.rs). Hidden when "keep it dark".
- Each row: a move-up button (not on the first), a remove button. "Add a rule" (Press, any, key, blue; opens "when"); disabled at 8 with the reason as its hint. The list scrolls when long.
- Helper line when nothing is picked: "Tap a word to change it. If two rules fit, the one higher up wins." Empty list: "No rules: your keyboard stays dark. Add a rule to start."
- Picking a colour the keyboard lacks is allowed; the message uses the closest one.

**Try it**, under both tabs, full width: 61 keys, C2 to C7, names on each C; the window moves by octaves for keys outside (keep live.rs' window code). A small song, Ode to Joy (public domain), waits for a note: `[64,64,65,67,48,67,65,64,62,55,60,60,62,64,48,64,62,62]`, one after the other, looping. Line: "Ode to Joy is waiting for E4. Press it, or press another key." Keys come from any keyboard, the computer keyboard or the screen. Pressing the expected key is Right, another is Wrong, and the song moves on when the right key is released. The real keyboard shows exactly the same lights through `preview`, including the waiting note, on the live-keys target rule already built. Sound: as now. "Play a test" and the graph go away.

**Code tab**: the code of *how* the keyboard is lit, as today, with one muted line: "This code sends the lights to your keyboard. The rules decide which keys light up." Keep errors, last good version and undo as they are. There is no way back to blocks; "Set up the lights" replaces the code, after a question when the code was edited by hand.

**Set-up assistant** (full page, four progress marks, pure state machine in its own file with tests):
0. "Press a key on your keyboard" / "Any key. We will try to light it up." No plug-in keyboard connected: "Connect your keyboard, then press a key". LUMI press: "The LUMI lights itself, so it does not need a plug-in." "Skip" goes to the rules with the several-colours blocks. The keyboard pressed becomes the target.
1. "Is E4 lit up on your keyboard?" / "Look at the real key, not at the screen. This is try 1 of 6." Yes / No. Another key pressed: that one is tried instead. Ways, in order, each lit on entry, the previous one darkened first: note-on 127 on channels 1, 4, 3, 2, 10, 16: `[143 + channel, Key, 127]`, dark `[127 + channel, Key, 0]`.
2. "Which colour is E4 now?" with the 9 colours; sends `[143 + channel, Key, n]`, n = 1, 2, 3...; "No light" goes to the next number; "Found" shows the colours so far; "Back"; "The colour never changes" makes a one-colour plug-in; "That is enough" makes blocks with the palette found (nothing found = one colour). Reuse FindColours for this; the old separate dialog goes away.
3. "Your keyboard is ready" / "Play: each key lights up here and on your keyboard. In a song, the notes to play will light up." Done opens Rules.
4. After 6 No: "This keyboard needs its own recipe" / "None of the usual ways lit it. Look for one made by another player, or build it with the manual of the keyboard." Search the community (Light plug-ins tab) / Build it myself (Code tab) / Try again.
"New" in Settings opens the assistant. Closing it early leaves a new plug-in unsaved, and an existing one unchanged. A new plug-in gets `starting_rules`; a second set-up keeps the player's rules.

Remove what nothing uses any more (graph.rs, box editing in model.rs, demo.rs parts, explain.rs if unused, their tests and pictures). Files with blocks bodies, RGB ones included, must still load and run.

Update: Settings page and Community wording that speaks of blocks, docs/pages/light-plugins.md (rewrite around rules, set-up, code), the kit index in design/STUDIO_STAGE.md if a kit part was added. Screenshots in design/studio-stage/light-plugins/: rules dark, light, 1440, picker open, key pressed wrong, code, set-up steps 0 to 4.
Accessibility as in the rest of the kit: keyboard focus, names for icon buttons, reduce motion.

## Order and checks
A then B, on claude/project-thread-k91okb, small commits, tests first, fmt, clippy, targeted tests, one full run at the end of each part.
