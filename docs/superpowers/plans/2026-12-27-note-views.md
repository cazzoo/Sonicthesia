# Note views

Why: the player can only see notes fall. This adds five other ways to show them, chosen in play. Approved mockup: `design` canvas "Maquette des styles de défilement" (sources: project files, `maquettes/defilement/`).

| View | Config value | Label in the app |
|---|---|---|
| Vertical fall (today) | `Falling` | Falling |
| Perspective road | `Highway` | 3D highway |
| Scrolling grand staff | `Sheet` | Sheet music |
| Staff above, fall below | `SheetFalling` | Sheet + falling |
| Horizontal roll, keyboard upright on the left | `SideScroll` | Side scroll |
| Keys fill up, visualiser above on large windows | `KeysOnly` | Keys only |

Part A (tasks 1 to 3) is a pure model with no interface, so it cannot clash with the note names and colours work. Part B (tasks 4 to 9) starts once that work is merged into the base: it uses its single function for colours and names.

## Part A: from MIDI to an engraved staff

### Task 1. Key signatures (`midi-file/src/file.rs`)
`MidiFile.key_signatures: Arc<[KeySignatureEvent]>`, `KeySignatureEvent { absolute_pulses: u64, fifths: i8, minor: bool }`, parsed like the time signatures (last one wins at one pulse, `fifths` outside -7..=7 ignored). Empty when the file has none.

### Task 2. New crate `sheet-model` (depends on `midi-file`, `course-model` for `BarMap`)
No drawing, no interface. Time unit: `TPQ = 48` ticks per quarter (holds 32nds, dotted 16ths and 16th triplets).
```rust
pub enum Staff { Treble, Bass }
pub enum Base { Whole, Half, Quarter, Eighth, Sixteenth, ThirtySecond }
pub struct Value { pub base: Base, pub dots: u8 /* 0 or 1 */, pub triplet: bool }   // fn ticks(self) -> u32
pub enum Accidental { Flat, Natural, Sharp, DoubleSharp, DoubleFlat }
pub struct NoteId { pub track_id: usize, pub start: Duration, pub note: u8, pub channel: u8 } // finds the MidiNote again
pub struct Head { pub id: NoteId, pub step: i32 /* diatonic, C4 = 28 */, pub accidental: Option<Accidental>, pub tie_in: bool, pub tie_out: bool }
pub struct Event { pub tick: u32 /* in the bar */, pub value: Value, pub heads: Vec<Head> /* empty: rest; sorted by step */, pub beam: Option<u32>, pub full_bar_rest: bool }
pub struct Bar { pub number: u32, pub ticks: u32, pub start: f32, pub end: f32 /* seconds */, pub time_sig: (u8, u8), pub key: i8, pub show_time_sig: bool, pub show_key: bool, pub staves: [Vec<Event>; 2] }
pub struct Sheet { pub bars: Vec<Bar>, pub fit: f32 /* 0..1, how well the file sits on the grid */ }
pub fn build(file: &MidiFile, hands: &HandMap) -> Sheet;
```
`BarMap` gains public `secs_to_quarters`, `quarters_to_secs` and `bar_start_quarters`; reuse them, do not write a second tempo map.

Steps of `build`:
1. **Notes.** Left hand to Bass, right hand to Treble, `None` left out. If the map has no hand notes at all: every non-drum note, Treble from C4 (60) up.
2. **Choose a grid per quarter-note window, both staves together.** Windows are aligned to the bar's start; an onset at most 3 ticks before a window's end belongs to the next one. Grids: 16ths (12 ticks, penalty 0), triplet 8ths (16, 0.02), triplet 16ths (8, 0.035), 32nds (6, 0.05); `cost(grid) = rms(distance from each onset off the beat to the nearest grid line) / TPQ + penalty`. A Viterbi pass picks all the grids at once: each change between the straight and the triplet family costs 0.02 more. Only windows with an onset off the beat decide; the others carry the family (after triplets, triplet 8ths unless their releases sit clearly better on 16ths).
   Then every tick landing in a window is snapped to that window's grid: onsets (one rounding up to the end is the next window's first position), releases, and minimum ends (one step). So every staff adds up to its bar. Two different onsets of one pitch must not merge: push the later one grid step if free, else drop to the finer grid.
   `fit = 1 - clamp(4 * mean(error in quarters), 0, 1)` over all onsets. Files played freely get a low `fit`.
   Loose playing (100 seeds, 120 BPM, onsets and releases 20 ms off) may get at most this share of bars wrong: 16ths, 8ths, quarters 1%, triplet 8ths 3%, 2:1 swing 10%.
3. **Chords.** Same staff and same quantised tick: one chord. One voice per staff: a chord lasts until its longest note ends or the next chord on that staff starts, whichever is first. A gap to the next chord of at most a 16th, or shorter than a quarter of the note, is closed rather than written as a rest (players release early).
4. **Key.** Use the file's key signatures if any event is not C major at pulse 0 or there are several; otherwise estimate one key for the song: weigh pitch classes by duration, correlate with the 24 Krumhansl-Kessler profiles, best wins. A key change takes effect from the next bar line.
5. **Spelling.** For each pitch: in-scale notes take the key's spelling. Others: on the line of fifths centred on the key (`fifths + 2` for the major tonic's middle), pick the nearest of the possible spellings within one accidental; ties go to sharps in sharp keys and C, flats in flat keys. In a minor key the raised 6th and 7th are sharps of their degree (G sharp in A minor, never A flat).
6. **Accidentals** are shown when they differ from the key signature or from the last one on the same step, in the same octave, staff and bar. A bar line resets. A head with `tie_in` shows none. Two heads of one chord on the same step with different alterations both show theirs.
7. **Split at bar lines and beats.** Break each length into `Value`s: never across a bar line (tie); in simple time a value may cross a beat only if it starts on a beat, or is a syncopation of plain base inside a half bar; never hide the middle of a 4/4 bar for values shorter than a half note. In compound time (denominator 8, numerator 6, 9, 12) the beat is a dotted quarter; 3/8 is one beat. Greedy: the largest allowed `Value` first, then tie the rest. Rests use the same rule without ties. An empty bar is one full-bar rest. In simple time, a half note (counted in half notes from the bar's start) with a staff's chords starting and ending only on its thirds is a triplet of quarters.
8. **Beams.** Consecutive eighths and shorter in one beat share a beam id (3/8: the whole bar; 2/4, 3/4, 4/4 eighths-only: by beat); a rest breaks it; a group of one has `None`.

Must handle 20,000 notes in under 200 ms in release. Never panic: empty file, one note, notes past the last bar, zero-length notes, changing signatures.

Tests (build the MIDI in the test with `midly`):
- Für Elise bars 0 to 8 at 3/8 with a two-16th pickup written as a full first bar: `D#5` spelled as D sharp, the natural on D5 in the same bar, `G#3`, beams of 6 and 3, eighth plus 16th rest after `A4`, full-bar rests in the bass.
- The same with onsets moved by up to 15 ms (fixed seed): same sheet, `fit` above 0.8.
- C major scale in quarters: no accidentals; F major scale with the file's key signature -1: B flat has none, B natural has one.
- A half note from beat 4 of a 4/4 bar: two tied quarters. An eighth, quarter, eighth: the quarter stays whole. A dotted quarter in 6/8.
- Triplet eighths next to straight 16ths in the neighbouring beat.
- A 3-note chord with releases spread over 40 ms: one chord, one value, no rests.
- Key estimate: A minor, E flat major and D major excerpts without a key signature.
- Every note of the hands appears exactly once as a head without `tie_in`; each staff's values add up to the bar's ticks, in every bar, on a pseudo-random song of 2,000 notes and on `test.mid`.

### Task 3. Engraving geometry (`sheet-model/src/engrave.rs`)
Pure positions in staff spaces (1.0 = distance between two staff lines), y down. No colours, no pixels.
```rust
pub enum Glyph { TrebleClef, BassClef, Flat, Natural, Sharp, DoubleSharp, DoubleFlat, HeadBlack, HeadHalf, HeadWhole, FlagUp(u8), FlagDown(u8), Rest(Base), Digit(u8), Dot } // fn codepoint(self) -> char : SMuFL
pub enum Shape { Glyph(Glyph), Line { dx: f32, dy: f32, width: f32 } /* stems, ledgers, bar lines */, Beam { dx: f32, dy: f32, thick: f32 }, Tie { dx: f32, up: bool }, Triplet { dx: f32 } }
pub struct Item { pub x: f32, pub y: f32, pub shape: Shape, pub note: Option<(NoteId, Staff)>, pub staff: Option<Staff> }
pub struct Engraving { pub items: Vec<Item> /* by x */, pub width: f32, .. }
impl Engraving { pub fn x_at(&self, secs: f32) -> f32; pub fn secs_at(&self, x: f32) -> f32; pub fn items_between(&self, x0: f32, x1: f32) -> &[Item]; pub fn header(&self, secs: f32) -> Header /* key and time signature in force, for the fixed left part */ }
pub fn engrave(sheet: &Sheet) -> Engraving;
pub const TREBLE_TOP: f32 = 0.0; // top staff line; the bass one is the field `bass_top`
```
- **Staff distance.** `bass_top` is from 8.5 to 14: the least leaving 1.5 spaces between the treble and the bass where they share an x range, at the 98th percentile column. `top` and `bottom` are the extent of all items. `Header` carries `bass_top` too.
- **Crossing over.** A treble group (beam or single chord) with every head below step 25, without ties, while the bass has only rests, is drawn on the bass staff; the mirror for a bass group above step 31. The rests it lands on are hidden. `Item.note`'s staff stays the hand; `Item.staff` is the staff drawn on.
- **Columns.** All ticks where either staff has an event. The gap to the next column is `max(2.5 + room for its accidentals, 2.5 * (ticks / 12)^0.57)` (16th 2.5, eighth 3.7, quarter 5.5, half 8.2), plus 1.5 after a bar line and room for a new signature. `x_at` is linear between columns and continuous, so scrolling is smooth; `secs_at` is its inverse. Before the first bar and after the last, extrapolate at the first and last bar's rate.
- **Heads.** `y = top + (top_step - step) * 0.5`, `top_step` 38 (F5) and 26 (A3). Seconds in a chord: the upper head moves across the stem. Accidentals of a chord stack leftwards in columns so that none overlap (closer than 3 spaces means a new column). Ledger lines from the staff to the head, 0.4 past each side.
- **Stems.** Down when the head farthest from the middle line is above it or on it, up otherwise; one direction per beam group by the group's farthest head. Length 3.5, and long enough to reach the middle line for ledger notes. Whole notes have none.
- **Beams.** Slope from the first to the last head, limited to 0.12 and to 1 space in total, flat when an inner head is beyond both ends. Moved out until each stem has at least 2.7. 0.5 thick, 0.75 between levels. A lone shorter value gets a stub of 1.1 towards its neighbour.
- **Flags, dots** (in a space, moved up from a line), **ties** between heads and across bar lines, **triplet** "3" on the beam side (one bracketed "3" over a triplet of quarters), rests centred (full-bar rest in the middle of the bar).
- `items_between` must return every item that touches the range (long beams and ties too): keep the longest `dx` and widen the search by it.

Tests: `x_at` strictly increasing and the inverse of `secs_at` within 1 ms; no two heads, accidentals or columns overlap in the random song; stem lengths and beam sides on the Für Elise bars; ledger counts for E2 and C4; `items_between` equals a full scan.

## Part B: the views (after the colours work is in the base)

### Task 4. Choice and shared pieces
- `NoteView` enum in `neothesia-core` config, `#[serde(default)]`, kept per player like the fall speed. Unknown values read as `Falling`.
- In play: the Settings popover gets a "Note view" grid, two columns of three, above "Fall speed", as in the mockup; also in Settings, Appearance. In a lesson the grid stays available. Changing it never pauses, seeks or resets the score.
- One trait or enum dispatch: `render(view, frame)`, where `frame` holds the notes, time, hands, dimming, the colour function and the canvas; and `window_secs(view) -> (behind, ahead)` that feeds the note map's band. Hit feedback asks the view for the anchor of a pitch.
- `gfx`: a gradient quad and a convex polygon helper (egui mesh), both through the virtual transform and the clip.

### Task 5. Highway
`s(z) = 1 / (1 + 0.13 * z16)`, `z16` = distance in sixteenths at the reference speed; `x = cx + (x - cx) * s`, `y = horizon + (hit - horizon) * s`, horizon at -14% of the road's height. Notes far to near; top, front (70%) and one side face (50%); far notes fade over the last third. Bar lines from `BarMap`. The keyboard's width and position are unchanged, so lanes meet the keys. When the song uses fewer than 52 white keys the lanes stay on the real keys: no cropping in this version.

### Task 6. Sheet
Bravura (SIL OFL, unmodified file and licence in `assets/fonts`) as an egui font. The clefs, key and time signature stay fixed on the left; the staff scrolls behind the playing band. Past notes at 40%, sounding notes with a halo, heads in the note's colour, stems and beams in the text colour. `Sheet` and `Engraving` are built off the interface thread on load and when the hands change; until then the falling view shows. A caption "Approximate score" shows when `fit < 0.6`. Zoom: 1.0 space = 1/21 of the staff area's height, so the ledger range fits.

### Task 7. Sheet + falling
The two renderers in the two halves of the note area. Nothing new to draw.

### Task 8. Side scroll
Upright keyboard, 200 px wide, right of the note map and under the Hands control, down to 20 px above the bottom. One row of equal height a semitone, black keys 62% long, low notes at the bottom. Range: the song's lowest to highest note plus two semitones each side, at least 25, widened by one where an end would be a black key; the same for the whole song. Notes are bars 1.2 rows high moving at the fall speed. The keyboard component stays the only owner of key state (`KeyboardFrame`). The LUMI bracket stands along the keys. Mouse play on the upright keys works.

### Task 9. Keys only and the visualiser
- Keys fill from the bottom over the last 1.2 s before the note, or over what is left of it once the note before on that key is over, opacity 0.35 to 0.85; full means play. A sounding note of the player stays full until the key is held; in Wait mode a waited-for key is full. The keys' early highlight is off in this view.
- Window at least 900 points high: the keyboard takes 36% of the canvas and the visualiser the room up to the control pill. Smaller: the keyboard stands from under the Hands control to the bottom, right of the note map.
- Visualiser, driven by the notes and never by the sound, so it is the same at the same moment: 84 bars. For each note, `a = min(1, 5 * held16) * exp(-0.34 * since_release16)` spreads to nearby bars as `exp(-d²/1.1) + 0.3 * exp(-d²/16)`, `d` in white keys, `16` = 0.15 s. Height `1 - exp(-1.05 * sum)`. Notes the player does not play count 40%. Colour of the strongest note in the bar, brighter towards the top. Five sparks a note, placed by a hash of the note. While the song waits the levels hold and the wobble goes on.
- Reduce motion: bars without wobble, no sparks.

### Task 10. Review and pictures
Screenshots of every view at 1440, 1920 and 2560 wide, dark, light and high contrast; frame time with 20,000 notes under 4 ms of interface work; docs in `design/STUDIO_STAGE.md`.
