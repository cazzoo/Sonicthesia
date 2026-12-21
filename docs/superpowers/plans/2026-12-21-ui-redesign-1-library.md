# Batch 1: Library and song details (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its model; implementers never dispatch subagents.

**Goal:** Rebuild the Library (grid and list views, search, filters, sort, cover images, empty and scanning states) and Song details (hero, mode, hands, speed, practice-a-section loop, tracks, leaderboard) on the 0b kit, inside the 0c shell.

**Architecture:**
- Both scenes switch to `SceneLayout::Shell(SidebarItem::Library)` and are rewritten on the kit, keeping the 0c `mod.rs` / `data.rs` / `view.rs` split.
  - The legacy `list_page.rs`, `selected_page.rs` and the `ui/components` widgets that only they use are removed.
- The data layer gains:
  - a composer and a cached cover path per song (schema v9);
  - source, length and difficulty-band filters;
  - new sorts;
  - scan progress.
- Library state is a pure `LibraryQuery`, turned into SQL by the repository. Song details state is a pure `PlanState`, turned into a `SessionConfig` plus an optional loop.

**Tech stack:** Rust, the `gfx` shim and the 0b kit, rusqlite (`song_library`), `midi-file` (midly), `course_model::bars::BarMap`.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 1, Navigation, decision 6). Mockups: `design/studio-stage/1/` (copied in Task 1). The boards are `Library`, `LibraryList`, `LibraryStates`, `SongDetails` and `SongDetailsRail`; they are also on the canvas https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf.

## Global Constraints

- Every Global Constraint of the 0b and 0c plans still binds:
  - tokens only, no hex literals;
  - the `TextStyle` API, nothing smaller than Caption;
  - 44 px minimum hit area;
  - motion tokens, and reduce motion snaps every tween;
  - focus rings;
  - kit calls only in `render()`;
  - shell layout values;
  - the Escape order (overlay, then Back);
  - Home as the history root;
  - commit trailers;
  - only public-domain titles in fixtures;
  - no model names in code or docs.
- Clippy stays at or below 238 warnings, with none in touched files. `cargo test -p neothesia -p neothesia-core` passes, and so do the `midi-file` and `course-model` tests if those crates are touched.
- Library layout at content width W (`content_rect().w`):
  - page padding 56 / 44;
  - header (H1 "Library" plus a count line), then the filter bar 48 high, then the content, with a gap of 24 between them;
  - grid columns = `clamp(floor((W + 24) / (260 + 24)), 2, 8)`, card gap 24 horizontally and 28 vertically, cover aspect 16:10;
  - list rows 72 high, list header 52.
- Only visible cards may request covers or do any per-card work. No database or file-system call per frame: every query runs on change, never in `render`.
- Difficulty bands from `SongEntry.difficulty` (1–10): Easy 1–3, Medium 4–7, Hard 8–10. Use the existing `difficulty_label` and keep one source of truth.
- Length buckets: "Under 2 min" (< 120 s), "2–5 min" (120–300 s), "Over 5 min" (> 300 s).
- Search matches title or composer, case-insensitive. The characters `%`, `_` and `\` in the query are matched literally (`LIKE ... ESCAPE '\'`).
- Song details modes are the three existing UI modes, shown as:
  - **Learn**: "Waits for you at every note." (wait mode, speed adjustable)
  - **Practice**: "Real time, at any speed." (no wait, speed adjustable)
  - **Play**: "Full speed, scored and ranked." (speed locked at 100%, loop off)
- Speed slider: 50–150 %, step 5, default from `SessionConfig::for_mode`.
- Copy is exactly as in the mockups unless this plan says otherwise.

## Rulings made while planning (open to the user's correction)

1. **"Watch" becomes "Practice".** The mockup's Watch mode (autoplay) has no playback implementation (`song::PlayMode::Watch` is never read). The three cards show the existing Learn, Practice and Play modes instead, so no new playback behaviour is needed. Watch can come later.
2. **Composer comes from the file name only.** A stem `"Composer - Title"` (split on the first `" - "`) gives the composer and the title. Otherwise the composer is unknown and the card shows the parent folder name, muted. MIDI text and copyright events are too unreliable to read as a composer.
3. **Source is derived from the path.** A file under the community songs folder is "Downloads", one under the recordings folder is "Recordings", and anything else is "My folders". It is computed when listing (a few hundred entries) rather than stored.
4. **Covers are found at scan time** and stored in a `cover_path` column (carry-forward item). A cover added later is picked up on the next scan.
5. **Hands affect playback.** Today `hand_selection` is only a label for normal songs. Left or Right now picks the right-hand and left-hand tracks the way lessons do. If the song has fewer than two note tracks, the Hands control is hidden and Both is used.
6. **The section loop is set before playing**, as bars from `BarMap` (time-signature aware), and is passed into the play scene. It is disabled in Play mode.
7. **The Library's bento panels and footer are dropped**, including the hard-coded device and soundfont placeholder text. Home now holds progress, and the sidebar shows the device.
8. **View mode (grid or list) and sort are remembered** in `settings.ron`, as new optional fields with defaults. Filters and search are not remembered.
9. **The 0c "Filtered" chip is replaced** by the real search field, which Home's query pre-fills.
10. **Tracks colours match the notes.** The swatch uses the same colour the waterfall uses for that `track_color_id`. The Tracks card shows the name (the MIDI TrackName, else "Track N"), the instrument (General MIDI program name, "Drums" on channel 10) and a visibility toggle.
11. **No favourites** in this batch: no data exists for them.

## Review Focus

1. A library of 5,000 songs. Scrolling the grid is smooth, only visible cards request covers, and filter changes re-query once.
2. A song file deleted after the scan. Opening it shows an error toast and stays on the Library, with no panic. (Today `MidiFile::new` runs in the render path.)
3. A corrupt or huge cover image. The card falls back to the generated cover, and nothing stalls or retries every frame.
4. A MIDI with no time-signature events, a single track, or only drums. The section strip and Tracks card render, and Hands is hidden when fewer than two note tracks exist.
5. A search with `%`, `_`, quotes or a trailing space. It is matched literally and trimmed, with no SQL error.

---

### Task 1 (haiku): mockup copies and spec amendments

**Files:** copy the five board files from the canvas copies at `/tmp/claude-0/s/069448096964/scratchpad/canvas/project/{Library,LibraryList,LibraryStates,SongDetails,SongDetailsRail}.dc.html` into `design/studio-stage/1/`. Modify the spec's Batch 1 bullets and decisions list.

- [ ] Copy the files byte for byte.
- [ ] Spec, Batch 1:
  - Replace "source: My folders, Included, Community downloads" with "source: All, My folders, Downloads, Recordings".
  - Replace "mode (segmented: Watch, Practice/wait, Perform)" with "mode (cards: Learn, Practice, Play)".
  - Add "practice-a-section bar strip (loop, off in Play mode)".
  - Add decision 11, which summarises rulings 1, 2, 5 and 6 of this plan in one line each.
- [ ] Commit `design: batch 1 mockups and spec notes`.

### Task 2 (sonnet): library data (schema v9, query model, SQL)

**Files:** `song_library/{models.rs,database.rs,scanner.rs,parser.rs}`; create `scene/library/query.rs`.

**Interfaces:**
- Schema v9:
  - `migrate_to_v9` adds `songs.composer TEXT` and `songs.cover_path TEXT`.
  - `create_schema` gains both columns.
  - `CURRENT_SCHEMA_VERSION = 9`.
- `pub fn split_title_composer(stem: &str) -> (String, Option<String>)`:
  - `"Erik Satie - Gymnopédie No. 1"` → `("Gymnopédie No. 1", Some("Erik Satie"))`;
  - `"Für Elise"` → `("Für Elise", None)`;
  - `" - x"` → `("- x", None)` (an empty side means no split);
  - both sides are trimmed.
- `SongMetadata` gains `composer: Option<String>`. `SongEntry` gains `composer: Option<String>`, `cover_path: Option<PathBuf>` and `best_stars: u8`. The scanner sets `cover_path = find_cover(path)` and the composer.
- `FilterState` gains:
  - `difficulty_bands: Vec<DifficultyBand>` (empty means any);
  - `length: Option<LengthBucket>`;
  - `played: Played { Any, NotYet, Played }`, replacing `played_only` and `unplayed_only`, migrated in code.
- `SortPreference` gains `CreatedDesc`, `DurationAsc` and `BestScoreDesc`.
- `build_where_clause`:
  - the search covers `name OR composer`, escaped as in Global Constraints;
  - every condition is wrapped in parentheses (this fixes the existing `unplayed_only` OR bug).
- `scene/library/query.rs`:
  - `pub enum Source { All, MyFolders, Downloads, Recordings }`;
  - `pub fn source_of(path: &Path, community: &Path, recordings: &Path) -> Source`;
  - `pub struct LibraryQuery { search: String, source: Source, bands: Vec<DifficultyBand>, length: Option<LengthBucket>, played: Played, sort: LibrarySort, view: LibraryView }`;
  - `LibraryQuery::to_db(&self) -> (SortPreference, FilterState)`;
  - `pub fn apply_source(entries: Vec<SongEntry>, src: Source, dirs) -> Vec<SongEntry>`;
  - `pub fn source_counts(entries: &[SongEntry], dirs) -> [usize; 4]`;
  - `LibraryQuery::is_filtered(&self) -> bool`, true when anything other than sort or view is set.
- `LibrarySort` has 7 values. Labels, in menu order: Recently added, Title A–Z, Last played, Most played, Difficulty, Best score, Length.
- Config gains `library_view: Option<String>` and `library_sort: Option<String>`; unknown values fall back to Grid and Recently added.

- [ ] Write the failing tests:
  - `split_title_composer`, with the cases above;
  - the v8 → v9 migration on a v8 fixture database keeps rows and gives null composer and cover;
  - a fresh database is at v9;
  - `list_songs` with a search for `100%_off` matches only a literal title;
  - `Played::NotYet` combined with a band filter returns the right rows (regression for the OR bug);
  - each `LibrarySort` gives the expected order on a 4-song fixture;
  - `source_of` for all three folders;
  - `source_counts`.
- [ ] Implement, run the tests, run clippy, and commit `library: schema v9, composer, covers, query model`.

### Task 3 (sonnet): scan progress, cover cache fix, Escape in search fields

**Files:** `song_library/background_scan.rs`, `database.rs` (`scan_directories`), `ui/kit/images.rs`, `ui/kit/text_input.rs`, `scene/home/view.rs`, `app.rs`.

**Interfaces:**
- `pub struct ScanProgress { pub done: usize, pub total: usize, pub folder: String }`.
  - `BackgroundScan::progress(&self) -> Option<ScanProgress>`: the latest progress, sent from the worker through the existing `ProgressCallback`, at most every 50 files or 100 ms.
  - `ctx.library_scan_progress() -> Option<ScanProgress>`.
  - `scan_directories` gains a `progress` argument; callers that don't need it pass `None`.
- `ImageCache::request` never re-queues a path that is already Loading. A failed decode settles the entry as `Missing` and is never retried in the same session (carry-forward duplicate-decode item). Covers are decoded at the card's drawn size or smaller.
- `search_field` claims Escape while focused: the first press clears the text if there is any, otherwise it blurs. Home's private `search_escape` is removed in favour of this.

- [ ] Write the failing tests:
  - a progress throttle test (a pure fn `should_emit(last: Instant, now, files_since) -> bool`);
  - `request` called on 3 consecutive frames for the same Loading path queues it once;
  - a failed decode stays `Missing` and is not re-queued;
  - the kit search-field Escape test (clear, then blur, never Back);
  - Home's existing Escape test still passes.
- [ ] Implement, test, run clippy, and commit `library: scan progress, single cover decode, search Escape`.

### Task 4 (sonnet): Library scene, part 1 (shell, header, filter bar, grid)

**Files:** rewrite `scene/library/mod.rs`; create `scene/library/{data.rs,view.rs}`; modify `app.rs` and `ui/shell` if needed. Remove `list_page.rs`, `SongCard` and the legacy-only components once nothing references them.

**Interfaces:**
- `PlySongLibraryScene`:
  - `layout() = Shell(SidebarItem::Library)`;
  - it reads `ctx.pending_library_query` once on open into `LibraryQuery.search`;
  - it re-queries only when `LibraryQuery` changes or `on_library_updated` fires;
  - `on_reselect` scrolls to the top.
- Header:
  - H1 "Library";
  - the count line: "{n} songs in {k} folders", or "{m} of {n} songs match “q”" when filtered;
  - a `search_field` 440 wide, placeholder "Search songs or composers"; `/` focuses it unless a text field is focused; typing re-queries after 150 ms without input;
  - a "Free play" Secondary button, which emits `FreePlay(None)` and pushes Library to history.
- Filter bar:
  - the source `segmented`, with counts;
  - three `select` menus: Difficulty (multi: Easy, Medium, Hard), Length (Any or a bucket) and Played (Any, Not played yet, Played). An active menu uses the accent style, and its trailing ✕ clears it.
  - "Clear filters" link, shown when `is_filtered`;
  - on the right: the Sort `select` and the grid/list `segmented` with icons.
- Grid:
  - `media_card` with the cover (`cover_path` through `ImageCache`, else the generated cover);
  - title, then the composer (or the muted folder name);
  - a difficulty chip (Easy uses the success tone, Medium the accent, Hard the danger tone), the length, and "★ 91%" for the best score, or a "New" badge on the cover when the song has never been played;
  - hover lifts the card and shows the play overlay;
  - virtualised: only rows inside the viewport are laid out;
  - wheel and scrollbar through the kit `scroll_area`.
- Opening a song:
  - a click or Enter on a focused card emits `ShowSongSelected`;
  - the MIDI load moves to `update` (not `render`). A failed load shows the error toast "Couldn't open this song" and stays put (Review Focus 2).
- Keyboard: Tab order goes search, then the filter bar, then the cards, and arrow keys move between cards in the grid.

- [ ] Write the failing tests:
  - `data.rs`: the grid columns formula at W 1224, 1508 and 2148 gives 4, 5 and 7;
  - the visible-range calculation for a scroll offset;
  - the count-line strings;
  - the debounce (pure);
  - opening a missing file yields the toast and no scene change;
  - headless: the grid draws in all 3 themes at 1440, 1920 and 2560 with 0, 1 and 5,000 fixture entries without panic, and the 5,000 case requests at most visible-count covers.
- [ ] Implement, test, run clippy, and commit `library: shell scene, header, filters, grid`.

### Task 5 (sonnet): Library scene, part 2 (list view, empty and scanning states)

**Files:** `scene/library/{view.rs,data.rs}`.

**Interfaces:**
- List view:
  - a header row with columns Title, Difficulty, Length, Best, Last played and Plays;
  - clicking a header sets the sort, and the active column shows the arrow; Difficulty, Length, Best, Last played and Plays map to the matching `LibrarySort`, and Title maps to Title A–Z;
  - rows 72 high, with a 56 thumbnail (cover or generated), title, then composer or folder; the search match is highlighted with the accent tint in both lines;
  - hover shows the play button;
  - "Last played" is relative: Today, Yesterday, "{n} days ago" (up to 6), Last week, "{n} weeks ago", Last month, then the date. "New" replaces the best score, and "—" fills empty cells.
- States, chosen in this order: Scanning, no folders, no results, then the list or grid.
  - **No folders** (no song folders configured and 0 songs):
    - icon Folder, "Your library is empty", "Point Sonicthesia at a folder of MIDI files. Songs in every subfolder show up here.";
    - Primary "Add a folder" (the picker, then save, then rescan);
    - Secondary "Browse Community songs" (`ShowCommunity`);
    - the covers tip card.
  - **No results:**
    - "No songs match";
    - "Nothing for “q” with these filters. {k} songs match without them." (or "Nothing matches these filters." with no query);
    - Primary "Clear filters";
    - Secondary "Search Community for it", shown only when the query is non-empty.
  - **Scanning** (a scan is running):
    - the progress card: "Scanning {folder}", "{done} of {total}", a bar, and "You can play songs as they appear.";
    - above the grid, songs found so far, then skeleton cards to fill the first row;
    - the grid refreshes at most once a second while scanning.

- [ ] Write the failing tests:
  - the relative-date fn at each boundary;
  - the state selection fn for each combination;
  - the "k without filters" count comes from one extra query, made only on a filter change;
  - the highlight-range fn (case-insensitive, with multibyte titles such as "Gymnopédie");
  - headless: each state draws in all 3 themes.
- [ ] Add the ignored snapshot test `write_library_pngs`, which writes `design/studio-stage/1/library-{grid-dark,list-light,empty-dark,noresults-dark,scanning-dark,grid-high_contrast}.png` at 1920, plus `library-grid-rail-light.png` at 1440. The fixtures use the mockup titles, with covers taken from small generated test images.
- [ ] Commit `library: list view and empty states`.

### Task 6 (sonnet): Song details, part 1 (scene, hero, mode, hands, speed)

**Files:** rewrite `PlySongSelectedScene` into `scene/song_details/{mod.rs,data.rs,view.rs}`. Remove `selected_page.rs`, `ModeSelector` and `SessionConfigWidget` once nothing references them. Modify `app.rs` (`StartSession`).

**Interfaces:**
- `layout() = Shell(SidebarItem::Library)`. Back goes to the Library.
- `SongDetailsData::build(entry: &SongEntry, song: &Song, resume: Option<&ResumeRecord>, bars: &BarMap) -> SongDetailsData` is pure. The entry comes from `repo.get_song` by path, replacing today's placeholder entry.
- `pub struct PlanState { mode: PlayMode, hands: HandSelection, speed: f32, loop_bars: Option<(u32, u32)> }`.
  - `PlanState::session(&self, base: &SessionConfig) -> SessionConfig`.
  - `PlanState::loop_secs(&self, bars: &BarMap) -> Option<(f32, f32)>` returns `None` in Play mode.
  - Choosing Play sets speed to 1.0 and keeps any loop for when you switch back. The summary line under Start reflects this.
- Hero:
  - the cover 300 (rail: 240);
  - an overline with the composer (or the folder);
  - the title in Display;
  - chips: difficulty "Medium · 5/10", length, "{n} tracks", "Played {n} times" (hidden at 0);
  - the best score line with stars and "best · last played …";
  - Primary "Start" 72 high;
  - Secondary "Resume at bar {b}", only when the resume record matches this song;
  - the summary caption "Learn · both hands · 75% · bars 9–16".
- "How you'll play" card:
  - three mode cards with icons and the copy from Global Constraints;
  - the Hands `segmented` (Both, Left, Right; hidden per ruling 5);
  - the Speed `slider` with its value label, locked in Play mode with the lock line "Play mode runs at full speed so scores are fair. Use Learn to slow down.".
- `NeothesiaEvent::StartSession` gains `loop_secs: Option<(f32, f32)>`. `app.rs` passes it to the new `PlyPlayingScene::set_loop(&mut self, start: f32, end: f32)`, which sets `looper_active`, `looper_start` and `looper_end` and seeks to `start`.

- [ ] Write the failing tests:
  - `PlanState::session` for each mode (Play gives speed 1.0);
  - `loop_secs` is `None` in Play mode;
  - the summary caption strings;
  - `set_loop` puts the playback time at `start`, and the loop wraps;
  - the details entry loads from the database, not the placeholder;
  - headless: the details draw in 3 themes at 1440 and 1920.
- [ ] Commit `song details: shell scene, hero, mode, hands, speed`.

### Task 7 (sonnet): Song details, part 2 (practice-a-section strip)

**Files:** `scene/song_details/{data.rs,view.rs}`.

**Interfaces:**
- `pub fn bar_density(file: &MidiFile, bars: &BarMap) -> Vec<f32>`: the notes per bar, normalised to 0..1, computed once when the scene is built.
- `pub fn drag_select(start_bar: u32, current_bar: u32, total: u32) -> (u32, u32)`: ordered, clamped to `1..=total`, and at least one bar.
- `pub fn bar_at_x(x: f32, strip: Rect, total: u32) -> u32`.
- The strip:
  - draws up to 120 bars; longer songs bucket several bars per column;
  - shows the selection with an accent outline and tint;
  - the label reads "Bars 9–16 · 0:22–0:44" with a "Clear" link, or "Whole song";
  - the captions are "Bar 1", "Drag to pick bars. Loops until you stop." and "Bar {N}";
  - in Play mode it is dimmed and its caption reads "Loops are off in Play mode.";
  - keyboard: with the strip focused, Shift+Left and Shift+Right extend the selection and Escape clears it (claimed, not Back).

- [ ] Write the failing tests:
  - `drag_select` reversed and clamped;
  - `bar_at_x` at the edges;
  - `bar_density` on a fixture with no time signature (defaults to 4/4) and on one with a 3/4 signature;
  - bucketing for a 300-bar song.
- [ ] Commit `song details: practice a section`.

### Task 8 (sonnet): Song details, part 3 (tracks, hands wiring, leaderboard)

**Files:** `midi-file/src/{file.rs,track.rs}`; `scene/song_details/*`; `scene/leaderboard_panel.rs` (render on the kit, logic kept); `scene/ply_scene.rs` (hands).

**Interfaces:**
- `MidiTrack` gains `name: Option<String>`, from the first `MetaMessage::TrackName`, as UTF-8 with lossy conversion and trimmed.
- `pub fn gm_program_name(program: u8) -> &'static str` holds the 128 General MIDI names. Channel 10 reads "Drums".
- `pub fn hand_tracks(file: &MidiFile) -> Option<(usize, usize)>` returns (right, left): the two note tracks with the most notes, ordered by mean pitch (higher is right). It returns `None` if there are fewer than two note tracks.
- Hands wiring: with Left or Right and `Some(hand_tracks)`, `PlyPlayingScene` scores and waits only on the chosen hand's track. The other track plays for you. Reuse the mechanism `new_lesson` uses for `LessonPlay { active, rh_track, lh_track }`; don't duplicate it.
- Tracks card:
  - a row per note track: a swatch in the waterfall colour for its `track_color_id`, the name (else "Track {n}"), the instrument, a chip "You play" or "Plays for you" (from Hands), and an eye toggle bound to `TrackConfig.visible`;
  - if the waterfall doesn't honour `visible` today, wire it, and say so in the report.
- Leaderboard card:
  - the same `LeaderboardPanel` logic, drawn with kit rows: rank, avatar initials, nickname, stars, score, and the own row highlighted;
  - the All / Following `segmented`, and the footer "{n} players · Play mode only";
  - signed out: the trophy icon, "Sign in to Community to see rankings", "Your best: {score} on {date}" (from local `high_scores`) and a "Sign in" button that opens Community;
  - no server in the build: the card title "Your best runs" and the top 3 local `high_scores`, or "No runs yet" if there are none.

- [ ] Write the failing tests:
  - TrackName parsing on a fixture written with midly in the test;
  - `gm_program_name(0) == "Acoustic Grand Piano"` and `(127) == "Gunshot"`;
  - `hand_tracks` on 1-, 2- and 3-track fixtures;
  - with Right hand chosen, the left track's notes don't count as misses (play-scene logic test);
  - leaderboard card state selection: signed in, signed out, no server;
  - headless: draws in 3 themes.
- [ ] Add the ignored snapshot test `write_song_details_pngs`, which writes `design/studio-stage/1/song-details-{dark,light,high_contrast}.png` at 1920 and `song-details-rail-light.png` at 1440.
- [ ] Commit `song details: tracks, hands, leaderboard`.

### Task 9 (haiku): docs, screenshots, cleanup

- [ ] In `design/STUDIO_STAGE.md`, add a short "Library and Song details" section: the grid formula, the states order, `LibraryQuery`, `PlanState`, the loop hand-off, and the cover pipeline.
- [ ] In `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`:
  - tick what batch 1 resolved: the duplicate decode, `find_cover` at scan time, the Library search field, and the Escape claim in search fields;
  - add batch 1's deferred items from the ledger.
- [ ] Run the whole test suite, clippy (at most 238) and every ignored snapshot test, then commit the PNGs.
- [ ] Commit `docs: library guide, batch 1 screenshots`.

## Out of scope for batch 1

- The Watch (autoplay) mode, favourites, and the "Included" source.
- Playback behaviour for `ChannelMode` Listen, Assist and Alone.
- Score, Profile, Learn, Create, Community and Settings (later batches).
