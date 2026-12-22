# Batch 4: Create and Community (implementation plan)

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task by task. Steps use checkbox (`- [ ]`) syntax for tracking. Each task names its weight (Light or Standard). Implementers never dispatch subagents.

**Goal:** Rebuild Create and Community on the 0b kit. Create gets a landing page (record setup, Transcribe audio, Empty roll, My recordings), the take states, the piano-roll editor, the Transcribe page, and the save and discard dialogs. Community gets Songs, Courses and Players tabs, the player profile, kit dialogs for share, nickname, recovery code and report, and its offline and error states. Recording, editing, transcription, sharing and the community requests themselves stay as they are.

**Architecture:**
- **Create** stays one scene, `scene/create/`, on `SceneLayout::Shell(SidebarItem::Create)`.
  - `Mode::Record` is the landing page (it holds the take states).
  - `Mode::Edit` is the editor.
  - `Mode::Transcribe` is the Transcribe page.
  - Pure view state goes in `scene/create/data.rs` and drawing in `scene/create/view.rs`. `mod.rs` keeps the take, editor, draft guard, autosave and save logic, and `record.rs`, `piano_roll.rs`, `transcribe.rs` and `save_form.rs` keep their logic and lose their drawing.
- **Community** stays one scene, `scene/community/`, on `SceneLayout::Shell(SidebarItem::Community)`.
  - `Screen` becomes `Tab { Songs, Courses, Players }`, plus `profile: Option<PlayerProfile>`.
  - Nickname, recovery code, share and report become `dialog: Option<CommunityDialog>`.
  - Pure view state goes in `scene/community/data.rs` and drawing in `scene/community/view.rs`. The worker requests and responses do not change, except that the Players tab sends `Request::Following` and `Request::Feed`.
- **Kit additions:** a form modal, an interactive star picker, a level meter, and nickname avatars (Task 1).
- **The shell** gains `ui::shell::set_nav_locked(bool)`, which disables the sidebar while a take runs.
- `render` only draws. File-system, database and worker calls happen in `new`, `update` or on an event.

**Tech stack:** Rust, the `gfx` shim and the 0b kit, `create/{doc,store,take,metronome,transcribe}.rs`, `community/` (worker, client, keystore), `community-proto`.

**Spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md` (Batch 4, decision 14).
**Mockups:** `design/studio-stage/4/` (Create, CreateRail, CreateEditor, CreateStates, Transcribe, TranscribeStates, Community, CommunityRail, CommunityPlayers, CommunityProfile, CommunityForms, CommunityStates), with PNGs in `design/studio-stage/4/mockups/`.
**Questions and rulings:** `design/studio-stage/4/QUESTIONS.md`. The user approved every proposed answer on 2026-12-22.

## Global Constraints

- Every Global Constraint of the 0b, 0c and batch 1–3 plans still binds:
  - tokens only, no hex or raw colour literals in the touched screens;
  - the `TextStyle` API, nothing smaller than Caption;
  - 44 px minimum hit area, and focus rings;
  - motion tokens, and reduce motion snaps every tween;
  - kit calls only in `render()`;
  - shell layout values, and the Escape order (overlay first, then Back);
  - commit trailers (`Co-authored-by: Copilot App <223556219+Copilot@users.noreply.github.com>`);
  - only public-domain titles and invented nicknames in fixtures;
  - no model or product names of AI assistants in code or docs;
  - tests never touch real user state: no `Sonicthesia::new()`, no real `song_library.db`, `settings.ron`, recordings folder, keystore or network. Use temp dirs and in-memory fixtures.
- Clippy for the neothesia bin stays at or below 178 warnings, with no new ones. `cargo test --workspace` passes.
- **No workflow changes** beyond the rulings below. These stay exactly as they are today:
  - the take, count-in, metronome, the 20-minute limit, lost input;
  - the draft guard and autosave;
  - save, replace and save-as-new;
  - the transcription states, polling and checkout;
  - share, report, follow, download and paging.

  Existing logic tests must keep passing unchanged. If one has to change, say why in the commit.
- Copy is taken from the mockups and from the strings the code already has (QUESTIONS.md lists the important ones), unless this plan says otherwise.
- Song and course rows show the API's 1–5 `difficulty` with `kit::star_rating(.., filled, 5)`.
- Nickname avatars use `kit::nickname_avatar` (Task 1) everywhere, including the Song details board, so a player has the same colour on every screen.
- When a kit text field has focus, the legacy shortcut reads are not used: Space, Delete, ⌘Z and the roll keys are ignored (see `design/STUDIO_STAGE.md`, "Using the kit").

## Rulings made while planning (open to the user's correction)

1. **Back from the editor and from Transcribe returns to the Create landing** inside the same scene. In the editor, unsaved edits stay as the draft, which is written on leave as today, so the landing shows the "Unsaved recording waiting" banner. Escape on the landing goes Back (shell). Escape does nothing while a take runs, as today.
2. **My recordings** lists the files in `store::recordings_dir()` that pass `store::is_recording`, newest modified first.
   - The landing shows 3 rows (2 below 1600 px wide).
   - Each row reads the title, the artist (or "No artist"), "m:ss", "{bpm} BPM · {metre}" from the sidecar (hidden when there is no sidecar), and "Edited {relative}".
   - The relative labels are "today", "yesterday", "{n} days ago" (2–6), "last week" (7–13), "{n} weeks ago" (14–29), "last month" (30–59), then "{n} months ago".
   - "Edit" opens the file (the existing open path).
   - The overflow menu has "Share to Community" (only when a server is configured, firing `ShareToCommunity(ShareTarget::Song(path))`) and "Open in Library".
   - "Open in Library →" and "Open in Library" set the new `ctx.pending_library_source = Some(Source::Recordings)` and open the Library, which reads the value once, like `pending_library_query`.
3. **The balance on the landing** ("Balance: {n} min" with "Buy minutes") shows only once a `Credits` response has arrived. The landing sends `Request::Credits` on build when an account exists. "Buy minutes" opens the Transcribe page with the packs open.
4. **"Record your first take"** on the empty My recordings state starts a take with the current settings, the same as Record.
5. **The editor top bar.**
   - The overline is "Create · draft saved {n} s ago". It reads "Create · not saved yet" before the first draft write, and "Create" when the take was opened from a saved file and has no edits.
   - The title is the take's title, or "Untitled take".
   - Undo and Redo are disabled when the editor has nothing to undo or redo.
6. **The piano roll is a dark stage**: it draws inside `with_theme(ThemeKind::Dark)`, or `HighContrast` when the app theme is high contrast. The page chrome follows the app theme.
   - The right hand uses note palette amber and the left hand note palette blue.
   - The start marker uses `success` and the end marker `danger`, each with a "Start"/"End" chip on the ruler.
   - Velocity stays as opacity.
7. **The Transcribe page.**
   - The header has Back, the overline "Create", the title "Transcribe audio", the balance pill (once known) and a "Buy minutes" button that toggles the packs card.
   - The left column holds the state card (the TranscribeStates boards). The right column holds "How it works" and, when open, the packs card.
   - Pack rows read "{minutes} min" with the `price_label` exactly as sent. With no packs, the card shows "No packs are for sale here".
8. **The Community header pill** reads the nickname with its avatar when an account exists. Otherwise it reads "Sign in" and opens the nickname dialog.
9. **The Players tab** loads `Following` and `Feed` when it opens and after every Follow or Unfollow.
   - Feed rows read "{nick} scored {score} on {title}", with "Rank #{rank_at_time} at the time · {relative}" under them.
   - With an empty feed, the card reads "Nothing yet. Scores from people you follow show here."
   - An empty Following list reads "You don't follow anyone yet. Search for a player to follow them."
10. **The profile** draws inside the Players tab with a Back button, and Escape closes it first.
    - `ShowPlayer(nick)` opens Community on Players with that profile loading.
    - Best songs are drawn in the order the server sends, in two columns, capped at 12.
11. **Dialogs.**
    - Share, nickname, recovery code and report use the new `kit::form_modal`. Discard uses `Overlays::open_confirm`.
    - The recovery-code dialog cannot be dismissed with Escape or the scrim. Only "I saved it" closes it.
    - The share dialog's Cancel is disabled while "Sharing..." runs.
12. **Offline and errors.**
    - "Can't reach the server" becomes an `empty_state` with "Retry".
    - Other list errors show an inline danger banner above the rows already loaded, with no Retry.
    - With no server URL in the build, the page shows the empty state "Community isn't available in this build" with no action, and no tabs.
    - Loading shows four `skeleton_row`s with "Loading...".
    - An empty list reads "Nothing here yet.", and an empty player search reads "No players found.".

## Review Focus

1. **A take running.**
   - The sidebar is locked (drawn disabled, clicks ignored) from the count-in until Stop.
   - Escape does nothing.
   - The 20-minute limit and lost input still stop the take and toast as today.
   - The lock is cleared when the scene is dropped.
2. **The draft guard.** A waiting draft blocks Record, Empty roll, Edit and Transcribe until Resume or Discard is chosen, as `a_waiting_draft_blocks_everything_until_chosen` asserts today.
3. **Saving.**
   - With an empty title, Save is disabled and shows "A title is required".
   - With a name clash, "Replace" overwrites and "Save as new" picks `next_free_name`.
   - The existing `a_title_change_does_not_overwrite_the_old_file` still passes.
   - Typing a space or Delete in the dialog never edits the roll.
4. **Community without an account.**
   - Share asks for a nickname, shows the recovery code, then reopens the share dialog (`Next::Share`).
   - Cancelling the nickname dialog leaves no share dialog open.
   - Transcribe's nickname path still shows "An account is needed to transcribe" on cancel.
5. **The Escape order everywhere:**
   - Create: dialog, then the editor or Transcribe back to the landing, then Back. Nothing during a take.
   - Community: dialog or menu, then profile, then Back.
6. **Long text.** An 80-character title, a 120-character tags string and a 20-character nickname are ellipsized in rows, the profile, the dialogs and the editor title.
7. **1440 px wide.** The rail layouts match CreateRail and CommunityRail. Tags are hidden below 1600, and the recordings list shows 2 rows.
8. **Responses are not lost.**
   - The Players tab's `poll_where` for `FollowingList` and `FeedItems` must not steal responses the Profile scene or the leaderboard panel are waiting for. Filter tightly, and only while Community is the active scene.
   - Transcribe keeps polling `is_transcribe()` responses in every mode.

---

### Task 1 (Standard): kit additions

**Files:**
- `ui/kit/overlay.rs` (or a new `ui/kit/form.rs`) for `form_modal`.
- `ui/kit/display.rs` for `star_picker`, `level_meter` and `nickname_avatar`.
- `ui/kit/mod.rs` (exports).
- `ui/kit/gallery.rs` (one gallery entry each).
- Move `initials` from `scene/song_details/data.rs` to the kit and update its callers, including `song_details/view.rs:581`.
- `ui/shell/mod.rs` gets `set_nav_locked`.
- `design/STUDIO_STAGE.md` kit index rows (Light-level edit, same commit).

**Interfaces:**
- `pub struct FormModal { pub title: String, pub width: f32, pub dismissable: bool }`
- `pub struct FormModalResponse { pub body: Rect, pub dismissed: bool }`
- `pub fn form_modal(id: WidgetId, spec: &FormModal, body_h: f32, f: impl FnOnce(Rect)) -> FormModalResponse`
  - It draws the `scrim`, then a raised panel (24 radius, 32 padding, the popover shadow and the `border` hairline) centred in `shell::content_rect()`, then the H3 title.
  - It calls `f(body_rect)` inside `with_layer(Layer::Overlay)` plus `modal_rect`, so focus is trapped and the page underneath is blocked.
  - `dismissed` is true on Escape (consumed) or a scrim click, only when `dismissable`.
- `pub fn star_picker(id: WidgetId, rect: Rect, value: &mut u8, of: u8, enabled: bool) -> Response`
  - Click sets the value. Left and Right change it when focused.
  - Each star is a hit target at least 44 px wide.
- `pub fn level_meter(rect: Rect, level: f32)` draws 20 segments: `success` up to 55 %, `warning` up to 70 %, then `track`. `level` is in 0..=1.
- `pub fn initials(nickname: &str) -> String` (moved, its tests too).
- `pub fn nickname_palette_index(nickname: &str) -> usize` is the byte sum used today.
- `pub fn nickname_avatar(cx: f32, cy: f32, d: f32, nickname: &str, ring: Option<ChipTone>)`
- `pub fn set_nav_locked(locked: bool)` and `pub fn nav_locked() -> bool`
  - These are thread-local. `sidebar(..)` draws the nav items disabled and ignores their clicks while locked.
  - `app.rs` calls `set_nav_locked(false)` whenever the scene changes.

- [ ] Write failing tests:
  - `form_modal`: Escape dismisses only when dismissable; a click on the page under the modal does not reach a button there; the body rect is inside the panel.
  - `star_picker`: a click on star 3 sets 3; Right from 5 stays 5; Left from 1 stays 1.
  - `level_meter` segment colours at 0.5 and 0.8, through a pure `level_segments(level) -> [Tone; 20]` helper.
  - `initials` keeps its old tests; `nickname_palette_index` is stable.
  - `nav_locked` makes a sidebar click return no event.
- [ ] Implement until green. Add each new component to the gallery and to the kit index in `design/STUDIO_STAGE.md`.
- [ ] Commit `kit: form modal, star picker, level meter, nickname avatars, nav lock`.

### Task 2 (Standard): Community view data

**Files:**
- Create `scene/community/data.rs`, declared in `scene/community/mod.rs`. Tests live in it.

**Interfaces:**
- `pub enum Tab { Songs, Courses, Players }`, with `label()` returning "Songs", "Courses" or "Players".
- `pub enum RowAction { Download, Downloaded, Update }`, from the existing `RowStatus`.
- `pub struct ItemRowView { pub id: String, pub title: String, pub subtitle: String, pub uploader: String, pub tags: Vec<String>, pub difficulty: u8, pub downloads: String, pub action: RowAction }`
  - `tags` holds at most 2, trimmed, with empty entries dropped.
  - `downloads` is "{n} downloads" with thousands separators ("1 download" for 1).
  - `difficulty` is clamped to 1..=5.
- `pub fn item_rows(list: &ListState) -> Vec<ItemRowView>`
- `pub enum ListBody { Unavailable, Loading, Offline, Empty, Rows { banner: Option<String> } }`
  - `pub fn list_body(server: bool, loaded: bool, items: usize, error: Option<&(String, bool)>) -> ListBody`, per ruling 12.
  - Offline is the error whose retry flag is true, and only when there are no rows. With rows, an Unreachable error shows as a banner.
- `pub struct FeedRowView { pub nickname: String, pub line: String, pub meta: String }`
- `pub fn feed_rows(items: &[FeedItem], now: i64) -> Vec<FeedRowView>`, per ruling 9.
- `pub fn relative_time(then: i64, now: i64) -> String` gives "just now", "{n} min ago", "{n} h ago", "yesterday", "{n} days ago", then the date. Create's "Edited" labels use their own day-based helper (Task 6).
- `pub struct ProfileView { pub nickname: String, pub level: String, pub streak: String, pub followers: String, pub following: String, pub followed: bool, pub best: Vec<BestRowView> }`
  - `level` is "Level {n}" and `streak` is "Streak: {n} days · best {m} days" (with "1 day" singular).
  - `pub struct BestRowView { pub rank: String, pub title: Option<String>, pub score: String }`. `title: None` draws "A song not on Community". `best` is capped at 12.
- `pub fn profile_view(p: &PlayerProfile) -> ProfileView`
- `pub fn header_pill(account: Option<&Account>) -> (String, bool)` returns the nickname and `true`, or "Sign in" and `false`.

- [ ] Write failing tests:
  - tag trimming and the cap of 2;
  - download labels for 1, 964 and 2418;
  - the difficulty clamp;
  - every `list_body` branch, including Unreachable with rows giving a banner;
  - `relative_time` boundaries;
  - the feed line copy;
  - `profile_view` singular streak, the 12-row cap and an unknown song;
  - `header_pill` both ways.
- [ ] Implement until green.
- [ ] Commit `community: view data for rows, states, feed and profile`.

### Task 3 (Standard): Community browse on the kit (Songs and Courses)

**Files:**
- Create `scene/community/view.rs`.
- Modify `scene/community/mod.rs`: `layout()` returns Shell(Community); replace `Screen` with `Tab`, `profile` and `dialog`; drop the legacy `Header`.
- Modify `scene/community/list.rs`: keep the state and requests, and move drawing to `view.rs`. `TextField` becomes the kit `TextInput`.

**Interfaces:**
- Header: the "Community" title (Display-ish h1 as in the mockup), the subtitle "Songs and courses shared by players." and the account pill (ruling 8).
- Controls:
  - a `segmented` control for the tabs;
  - a `search_field` with the placeholder "Search shared songs" or "Search shared courses", where Enter submits (today's behaviour);
  - a `select` for "Sort" with Newest and Most downloaded.
- Rows (76 px):
  - the generated cover (`paint_generated_cover`, seeded with the id), the title and subtitle;
  - the uploader with `nickname_avatar`, and the tag chips (hidden below 1600);
  - the stars and the downloads label;
  - the action button: Download (primary small), Downloaded (success chip) or Update (secondary small);
  - an overflow `icon_button` whose menu holds "Report".
- The rows sit in a `scroll_area`. The footer reads "Report a rights problem: {contact}" (when known), then Prev, "Page {n}" and Next.
- The states follow `list_body`. The "Downloading..." toast and the download flow are unchanged.

- [ ] Write failing tests (GPU-free, in the style of `learn/view.rs` tests):
  - a draw at 1920 and 1440 in every theme draws shapes and does not panic;
  - a tab click sets the kind and sends one `List` request;
  - Enter in search sends `List` with the query;
  - a Download click sends `Download`;
  - choosing Report from the overflow menu opens the report dialog;
  - Retry appears only for Offline;
  - Unavailable draws no tabs;
  - Next and Prev change the page.
- [ ] Snapshots: an ignored test `write_community_pngs`, with env `COMMUNITY_PNG_DIR`, writing into `design/studio-stage/4/`:
  - `community-songs-{dark,light,high_contrast}.png`;
  - `community-courses-rail-high_contrast.png` (1440);
  - `community-offline-light.png`.
- [ ] Commit `community: songs and courses tabs on the kit`.

### Task 4 (Standard): Players, following, feed and profile

**Files:**
- Modify `scene/community/players.rs` (state stays; the drawing goes to `view.rs`), `view.rs` and `mod.rs` (wire `Following` and `Feed`, ruling 9; and the `ShowPlayer` entry, ruling 10).

**Interfaces:**
- The Players tab has three cards: "Following" ("{n} players"), "Search results" (with the query in quotes) and "From people you follow". Following and search rows use a Follow button (primary small) or Following (secondary small, with a check). A row click opens the profile.
- Profile:
  - a Back icon button and the overline "Community · Players";
  - the hero card: a 144 px `nickname_avatar`, the nickname (display), the Level chip and streak chip, the followers and following stats, and Follow or Following;
  - the "Best songs" card, in two columns of rank badge, title and score.

  Rank #1 has an accent fill, #2 and #3 use `accent_soft`, and the rest use `surface`.
- `poll_where` for `FollowingList` and `FeedItems` only while the scene is active (Review Focus 8).

- [ ] Write failing tests:
  - opening Players sends `Following` and `Feed` once each;
  - Follow sends `Follow(nick)` and then a refresh;
  - a row click sends `Player(nick)`, and the profile draws;
  - Escape with the profile open closes the profile and does not go Back;
  - `ShowPlayer` opens on Players with the profile loading;
  - the empty Following and empty feed copy;
  - draws at 1920 and 1440 in all themes.
- [ ] Snapshots: `community-players-light.png` and `community-profile-dark.png`.
- [ ] Commit `community: players tab, following, feed and profile`.

### Task 5 (Standard): Community dialogs

**Files:**
- Modify `scene/community/{share_form,nickname_form}.rs` (kit `TextInput`, and the drawing moved to `view.rs`), `mod.rs` (the report state becomes `ReportForm { item, reason: usize, sending: bool }`), and `view.rs`.

**Interfaces** (all use `form_modal`):
- **Share:** the title "Share a song" or "Share a course".
  - Title and Artist (or Description) sit side by side, then "Tags, separated by commas".
  - Difficulty uses `star_picker` (1–5).
  - For a course, an info row reads "This course uses {n} songs; they will be shared too" (singular "song").
  - The rights checkbox reads "I have the right to share this".
  - The buttons are Cancel and Share. While submitting, Share reads "Sharing..." with a spinner and Cancel is disabled.
  - Errors show as a danger row inside the dialog.
- **Nickname:** the title "Choose a nickname", the hint text, the "Nickname" field with its error, and Cancel and "Create account".
- **Recovery code:** a key icon, "Your account is ready", "Your recovery code:", the code in a dashed box (as returned, grouped in fours with spaces for display only), the save line and "I saved it". It is not dismissable.
- **Report:** "Report a problem", "{title} · by {uploader}", a `radio_group` with the four reasons, and Cancel and Send ("Sending..." while in flight).

- [ ] Write failing tests:
  - share without an account opens the nickname dialog, then the recovery code, then the share dialog (Review Focus 4);
  - Share is disabled until the title is set and the rights box is checked (the existing `can_submit`);
  - Escape closes share, nickname and report, but not the recovery code;
  - a star picker change lands in `meta().difficulty`;
  - Report sends `Report` with the chosen reason;
  - an error stays inside the dialog;
  - typing in a field doesn't trigger page shortcuts.
- [ ] Snapshots: `community-share-dark.png`, `community-nickname-dark.png` and `community-report-dark.png`.
- [ ] Commit `community: share, nickname, recovery and report dialogs`.

### Task 6 (Standard): Create view data and recordings list

**Files:**
- Modify `create/store.rs`: add `pub fn list_recordings(dir: &Path) -> Vec<RecordingEntry>` and a public `read_sidecar_summary`.
- Create `scene/create/data.rs`.
- Modify `context.rs` and `scene/library/mod.rs` for `pending_library_source` (ruling 2).

**Interfaces:**
- `pub struct RecordingEntry { pub path: PathBuf, pub title: String, pub artist: Option<String>, pub secs: u32, pub bpm: Option<u16>, pub metre: Option<Metre>, pub modified: SystemTime }`
  - Built from `read_meta`, the sidecar and the file metadata.
  - Unreadable files are skipped. The list is sorted newest first.
- `pub struct RecordingRowView { pub path: PathBuf, pub title: String, pub subtitle: String, pub muted_subtitle: bool, pub length: String, pub tempo: Option<String>, pub edited: String }`
- `pub fn recording_rows(entries: &[RecordingEntry], today: NaiveDate) -> Vec<RecordingRowView>`, per ruling 2.
- `pub fn edited_label(modified: NaiveDate, today: NaiveDate) -> String`
- `pub enum TakeView { CountIn { beat: u32, of: u32, chip: String }, Recording { bar: u32, beat: u32, clock: String, mic: Option<f32>, chip: String } }`, built from `Take` through new read-only getters on `Take`. Keep the logic in `record.rs`.
- `pub fn editor_overline(last_draft_secs: Option<u64>, opened_clean: bool) -> String`, per ruling 5.
- `pub fn status_line(notes: usize, start_bar: u32, end_bar: Option<u32>) -> String` gives "Notes {n} · Start bar {x} · End bar {y}" or "… · End: last note".
- `pub enum TxCard { Idle { mic: bool }, Recording { clock: String, level: f32 }, Busy { headline: String }, Waiting { ahead: u32 }, Running { pct: u8 }, Ready { file: String, length: String, cost: u32, balance: Option<u32> }, NeedAccount, NotEnough { cost: u32, have: u32 }, Failed { message: String, refunded: bool } }`
  - `pub fn tx_card(state: &TranscribeState, panel: &TranscribePanel) -> TxCard`, which maps every existing state and message to one card.
  - The strings are the existing ones ("Preparing audio…", "Reading the file…", "Uploading…", "Checking your transcription…", "Waiting — {n} ahead of you", "Transcribing — {p} %", and the failure messages).

- [ ] Write failing tests:
  - `list_recordings` on a temp dir with two recordings (one with a sidecar), a non-recording file and a broken file gives two entries, newest first;
  - every `edited_label` boundary;
  - the "No artist" subtitle;
  - the hidden tempo without a sidecar;
  - `TakeView` for count-in beat 3 of 4 and for recording 5:3;
  - `editor_overline` in all three cases;
  - `status_line` both ways;
  - `tx_card` for each `TranscribeState` variant, including a refund;
  - the Library reads `pending_library_source` once.
- [ ] Implement until green.
- [ ] Commit `create: view data and recordings list`.

### Task 7 (Standard): Create landing, take states and save dialogs

**Files:**
- Create `scene/create/view.rs`.
- Modify `scene/create/mod.rs`: `layout()`, drop `Header`, the Back and Escape rules (ruling 1), the nav lock (`set_nav_locked(take.is_some())` each update, and false on drop), and the credits request (ruling 3).
- Modify `record.rs` (remove the drawing and keep `Action` semantics) and `save_form.rs` (kit `TextInput`, the drawing moved to `view.rs`).

**Interfaces:**
- **Landing:** the h1 "Create" and its subtitle.
  - The draft banner (accent_soft, with Discard as ghost and Resume as primary) shows when `guard.blocked()`.
  - The record card holds:
    - Input as a `segmented` control (Keyboard, Microphone), with an unusable input disabled;
    - Tempo as a `stepper` (40–240, "{n} BPM");
    - Metre as a `segmented` control (4/4, 2/4, 3/4, 6/8);
    - "Click" with `toggle`s for Metronome and Count-in;
    - Record (primary xl, with a danger dot icon);
    - the caption "Takes stop after 20 minutes".
  - With no input, a warning row reads "Connect a keyboard or set up the microphone in Settings", Record is disabled, and "Open Settings" fires `ShowSettings`.
  - The side cards are "Transcribe audio" and "Empty roll", per the mockup.
  - The "My recordings" card shows rows or the empty state (ruling 4).
- **Take:** the record card body becomes the count-in view or the recording view (`TakeView`) with Stop. The recording view shows the `level_meter` for the mic, and Stop is danger while recording.
- **Save dialog** (`form_modal`, dismissable):
  - Title (required, 80) and "Artist (optional)", with the caption "Saved to My recordings as a MIDI file.";
  - Cancel and Save, with Save disabled and "A title is required" shown while the title is empty;
  - a name clash shows the warning row "A recording with this name exists" / "“{title}” is already in My recordings.", with "Save as new" and "Replace" (danger).
- **Discard:** `open_confirm` with the title "Discard unsaved recording?", the body "The take and your edits since the last save are lost.", the primary "Discard" (danger) and the secondary "Keep editing" (default focus).
- Toasts stay through `ctx.toast` with the existing strings.

- [ ] Write failing tests:
  - the landing draws at 1920 and 1440 in all themes;
  - the Record click starts a take with the chosen settings;
  - the nav is locked during a take and unlocked after Stop;
  - Escape during a take does nothing;
  - the draft banner blocks Record and Edit until a choice is made;
  - Save is disabled with an empty title;
  - the name clash shows both actions, and Replace fires the replace path;
  - Discard is the confirm's danger action;
  - "Open in Library" sets `pending_library_source`;
  - the recordings rows cap at 3 (2 at 1440);
  - the empty state's button starts a take.
- [ ] Snapshots: an ignored test `write_create_pngs`, with env `CREATE_PNG_DIR`, writing into `design/studio-stage/4/`:
  - `create-{dark,light,high_contrast}.png`;
  - `create-rail-light.png` (1440, with the draft banner);
  - `create-take-dark.png`;
  - `create-save-dark.png`.
- [ ] Commit `create: landing, take states and save dialogs on the kit`.

### Task 8 (Standard): Editor and piano roll on the kit

**Files:**
- Modify `scene/create/piano_roll.rs`: colours come from theme tokens and the note palette. `View` takes its rect from the content rect each frame instead of the fixed 1920 layout, and the geometry tests keep passing.
- Modify `scene/create/view.rs` and `mod.rs` (the Edit mode toolbar).

**Interfaces:**
- **Top bar:**
  - a Back icon button (ruling 1), the overline (`editor_overline`) and the title (H1 38, ellipsized);
  - Undo and Redo as `icon_button`s (disabled per ruling 5);
  - Play or Pause as secondary with an icon;
  - Save as primary, which opens the save dialog.
- **Toolbar card:**
  - Left hand / Right hand as a segmented control that shows the selection's hand, with no selection when the selection is mixed or empty. A click applies `SetHand` to the selection, as today.
  - Delete as an `icon_button`.
  - the Quantize `select` (1/4, 1/8, 1/16, 1/8 triplet; applies as today);
  - the Snap `toggle`;
  - the Tempo `stepper`;
  - the Metre segmented control;
  - `status_line`, right-aligned.
- **Roll:** a card with no padding, drawn per ruling 6.
  - The key column shows a label on each C.
  - The ruler shows bar numbers and the "Start"/"End" chips.
  - Outside the markers is dimmed with a `scrim`-like overlay.
  - The selected notes get a `text` outline, and the selection rectangle has a dashed `text` stroke.
  - The playhead is a `text` line with a handle.
- **Legend row:** "Right hand" and "Left hand" chips, then the kbd hints "Space Play", "Delete Delete", "⌘ Z Undo", "⌘ ⇧ Z Redo", "⌘ + wheel Zoom" and "⇧ + wheel Scroll time".
- "New" is removed (QUESTIONS Q4).

- [ ] Write failing tests:
  - the roll view follows the content rect at 1920 and 1440;
  - the hand control reflects the selection;
  - Undo is disabled at an empty history;
  - Space toggles play only when no text field has focus;
  - Back returns to the landing and writes the draft when dirty;
  - the roll draws with Dark stage tokens when the app theme is Light (assert through a pure `roll_theme(app: ThemeKind) -> ThemeKind`);
  - draws at 1920 and 1440 in all themes.
- [ ] Snapshots: `create-editor-dark.png` and `create-editor-light.png` (with a fixture of the opening bars of "Ode to Joy", generated in code).
- [ ] Commit `create: editor and piano roll on the kit`.

### Task 9 (Standard): Transcribe page on the kit

**Files:**
- Modify `scene/create/transcribe.rs`: keep `update`, the polling and the threads, and move `render` to `view.rs` driven by `tx_card`.
- Modify `scene/create/view.rs` and `mod.rs` (Mode::Transcribe header and Back).

**Interfaces:** per ruling 7 and the Transcribe and TranscribeStates boards.
- Ready shows the file row, "Choose other audio", the three tiles ("This costs", "You have", "Left after"), "Transcribe", the caption "Your minutes come back if it fails." and the "Back to recording" link.
- Queued and Running show Cancel.
- NeedAccount uses the Community nickname dialog (Task 5) through `form_modal`.

- [ ] Write failing tests:
  - each `TxCard` draws its headline and primary action;
  - "Buy minutes" toggles the packs and a pack click sends `Checkout(id)`;
  - Cancel sends `CancelJob`;
  - Back returns to the landing while a job keeps polling;
  - NeedAccount cancel shows "An account is needed to transcribe";
  - draws at 1920 and 1440 in all themes.
- [ ] Snapshots: `transcribe-light.png`, `transcribe-running-dark.png` and `transcribe-failed-dark.png`.
- [ ] Commit `create: transcribe page on the kit`.

### Task 10 (Light): docs, screenshots, cleanup

- [ ] Remove the legacy helpers left unused in Create and Community: `Header` uses, `scene::courses::ui` colour imports and legacy `TextField` uses. If `ui::components::TextField` has no callers left, note it in the carry-forward note rather than deleting it.
- [ ] Add a short "Create and Community" section to `design/STUDIO_STAGE.md` covering:
  - the landing and its modes;
  - the dark-stage roll;
  - `form_modal` use;
  - the nav lock;
  - the Community tabs and states;
  - the nickname avatars.
- [ ] Update `docs/superpowers/notes/2026-12-21-0b-carry-forward.md` with batch 4's deferred items from the ledger, and note that the batch 2 kit-index gap is now closed if Task 1 fixed it.
- [ ] Update `AGENTS.md`: "Current state" and "Next steps" (batch 4 built, awaiting merge), and add `CREATE_PNG_DIR` and `COMMUNITY_PNG_DIR` to the snapshot variables.
- [ ] Run the whole test suite, clippy (≤ 178 for the bin) and both ignored snapshot tests. Commit the PNGs.
- [ ] Commit `docs: create and community guide, batch 4 screenshots`.

## Out of scope for batch 4

- Renaming, deleting, duplicating or exporting recordings, and difficulty or tags on recordings.
- A "My shared items" view, unsharing, a followers list, friend requests and a global leaderboard.
- On-screen zoom buttons for the roll, velocity editing, and any change to the editor commands.
- Changes to transcription pricing or the checkout flow, and Settings → Community (batch 5).
- Uploaded avatars or cover images for community items.
