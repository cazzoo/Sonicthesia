# Kids games and courses: make, share, add

> For agents: read this whole file, `CLAUDE.md`, `AGENTS.md` and the plans `2026-12-26-kids-mode.md` and
> `2026-12-27-kids-learning-path.md`. The approved mockup is `design/studio-stage/kids-sharing/{Main,Communaute,Enfant}.dc.html`,
> with pictures of its states in `/mnt/project-files/maquettes/partage-enfants/images/`. It is drawn at 1440x1080; keep its
> structure and words, and lay it out with the app's own kit, tokens and shell.

**Goal.** A grown-up makes a game (one activity) or a course (a path of stones) for a child by playing notes, tries it as the
child will see it, gives it to a child on this computer, and shares it through the community. Others add it for their children.

## Rulings

- **Four activities**, all from kids mode: `Learn` (listen, light, alone), `Light` (one lit key after the other), `Ear` (who
  sang), `Wake` (sleeping characters). Eight white keys, no rhythm, no black keys.
- **A child never sees text written by someone else.** Titles show only to grown-ups. Pictures are a fixed set of eight.
- **A pack is data only**: parsed, size-capped and validated on the server AND again on the client before it is written.
- **No review before publication** (the user's choice): reports and take-down as for the other kinds.
- Kids mode never reaches the network. The grown-ups panel has no "Find more" button (it did the same as "Leave kids mode"); it does not open Community from
  inside the child's session.
- Built-in doors, stones, tunes and the `kids-learning` file keep working exactly as today.
- Ids are stable and never a path. Every progress mark has a date, so that two devices can merge later.
- No em dash in UI text, no model names anywhere, public-domain titles and invented nicknames only.

## File format (crate `kids-pack`, RON, no dependency on the app)

```rust
pub const FORMAT: u32 = 1;  pub const MAX_BYTES: usize = 16 * 1024;
pub const MAX_STONES: usize = 8;  pub const MAX_NOTES: usize = 16;  pub const KEYS: u8 = 8;
pub enum PackKind { Game, Course }
pub enum Picture { Moon, Star, Bell, Boat, House, Heart, Fish, Tree }      // ALL
pub enum Activity { Learn, Light, Ear, Wake }                              // ALL
pub struct Stone { pub id: u32, pub activity: Activity, pub notes: Vec<u8> }   // notes are 0..8, white keys from C
pub struct Pack { pub format: u32, pub id: String, pub kind: PackKind, pub title: String, pub age: u8,
                  pub picture: Picture, pub stones: Vec<Stone> }
pub fn parse(text: &str) -> Result<Pack, String>     // checks the size BEFORE parsing, then `validate`
pub fn to_text(&Pack) -> Result<String, String>      // validates, writes RON that parses back to an equal value
impl Pack { pub fn validate(&self) -> Result<(), String>; }
impl Stone { pub fn problem(&self) -> Option<Problem>; }     // for the editor: Empty, TooLong, RepeatedInWake, EarNeedsTwo
```

Rules of `validate`: `format == FORMAT` (a higher one gives "made with a newer version of the app"); id 8 to 64 characters of
`[a-z0-9-]`; title trimmed, 1 to 80 characters, no control, zero-width or text-direction characters; age 3 to 6; a game has
exactly 1 stone, a course 1 to 8; stone ids unique; notes 1 to 16, each below 8; `Wake` notes all different; `Ear` at least two
different notes. Unknown fields are refused.

## Local files (module `neothesia/src/kids_packs.rs`)

- `<player data folder>/kids-packs/` for every player. For a grown-up: `drafts/<id>.ron`, their own creations, which may be
  incomplete, so drafts have their own lenient `load_draft` (same size cap and bounds on counts, no crash on anything).
- For a child: `<key>.ron`, a valid pack, plus `<key>.state.ron`:
  `State { hidden: bool, origin: Option<Origin { nick, id, version }>, marks: BTreeMap<u32 /*stone id*/, MarkAt { mark: 0..=2, at: u64 /*unix secs*/ }> }`.
  `key` is the pack id for one made here, and `<nick>@<id>` for a community one; both parts are checked before any path is built.
  Marks never go down. A pack given again or updated keeps the state (marks of stones that are gone stay, unused).
- Writes go to a temporary file then rename. A broken file is skipped and logged; it never stops the others or kids mode.
- API (all take `&Path` data folders, no `Context`): list/load/save/delete drafts, `give(child_dir, &Pack, origin)`,
  `added(child_dir) -> Vec<Added{key, pack, state}>` (sorted by title then key), `set_hidden`, `remove`, `save_mark(child_dir, key, stone_id, mark, now)`,
  `children(root) -> Vec<Child{id, name, data_dir}>`, `new_id()` (random, no clock or name inside),
  `who_has(root, key) -> Vec<child id>`.

## Task A: crate, storage, plan in the repo (first)
Crate + tests, module + tests (temp folders only). Copy this plan to `docs/superpowers/plans/`, and the three mockup files to
`design/studio-stage/kids-sharing/`.

## Task B: kids mode plays packs
- `learn.rs`: `Lesson` runs on an owned list of notes and an activity, not a stone number, so the same engine serves the
  built-in path and packs. `Light` = target always lit, one pass, no phases, done at the end. `Wake` = as Light, with
  characters asleep until their note is played, others asleep and faded. `Ear` as the built-in ear stone, with only the used
  characters awake. The mark for Light and Wake is `Alone` when played to the end. The rest of the rules (help after 4 s, pause, replay,
  octave of C, grace of play time, dance) apply as they do now. Do not change behaviour of built-in screens.
- Screens `Packs` (shelf), `PackPath(key index)`, `PackStone`. A game goes straight from the shelf to its activity and back to the shelf
  at the end. A course opens its path: stones of any count 1 to 8, zigzag like the mockup, centred, the same colours in order
  (cycle), same opening rule (next stone opens when the previous has a mark), stars, the blue character beside the current one.
- Home: a fifth door (mockup: purple, gift box, pictures) ONLY when at least one shown pack exists; with none, the home is
  exactly today's four doors. No amber ring (the mockup's ring only marked what is new).
- Shelf: up to 6 tiles a page (3 x 2), one big picture each, star when every stone is `Alone`; arrows (same size as the
  home button) when there is more than one page. No text.
- Grown-ups panel: an "Added games and courses" section with title, "Course, 2 of 5 on their own" or "Game, played" / "not played yet",
  a Shown/Hidden toggle and a remove button with an inline confirm; it must scroll or page, and keep the panel inside 1080 at 130 % text.
- An `Engine for preview`: expose what Task C needs to show one stone as the child sees it from the editor
  (`kids::Preview`: new(stone), midi, click, frame, draw, finished), reusing drawing and rules, never copying them. No marks saved, no play time.
- Snapshots: home with five doors, shelf (4 and 7 packs), course path (5 and 8), each activity, panel, at 1920, 1440, 2560, panel at 130 %.

## Task C: the editor in Create
- Create landing gets one more way in, "For a child", in the landing's own card style. It opens "Make something for a child":
  A game, A course, and "Already made" (drafts, with Open and Delete with confirm).
- Editor as in the mockup: back, picture picker, title, "Give to a child", "Share", "Try it"; the stones with add (up to 8), remove, move left and right (courses);
  the four activity cards; the row of coloured notes with Listen and Undo; characters and keys at the bottom. Notes come from the
  real keyboard in any octave (a black key adds nothing and says so once in the hint line), the mouse, and the computer keys as elsewhere in Create.
- Save the draft by itself on each change (debounced, and on leave and window close). Undo per stone.
- A stone with a `Problem` shows it in one plain sentence; Try it needs that stone right, Give and Share need all right, and go to the first wrong stone.
- "Give to a child": pick among the children of this computer (several allowed), show who already has it. No child yet: say so and
  how to add one (the New player form, Child).
- Try it: `kids::Preview` full stage with an "Edit" button.
- Share opens Task D/E's share form.
- Snapshots: start, editor (game empty, course), picker, a problem, give dialog with and without children, at 1920 and 1440, 130 % text.

## Task D: community server, proto and client
- `ItemKind::KidsPack`, routes `/v1/kids-packs` (list, share), `/{nick}/{id}`, `/{nick}/{id}/file`, delete, reports, admin CLI. Follow
  how `Course` is handled. PR 71 (`git show origin/claude/project-thread-k91okb`) does the same for light plug-ins: follow its shape so that the
  two merge easily, but do not copy its code in.
- Everything shown comes from the file, never from the sender, except the rights tick: title; subtitle "Course, 5 stones" or "Game";
  tags exactly `game`|`course`, `age-3`..`age-6` and `pic-<picture>`. The id in the address must equal the file's id. Re-sharing the same id bumps the version.
- List takes optional `kind` (game, course) and `age` (3 to 6), closed sets, checked before SQL, bound parameters; they combine with search, sort and paging.
- Size cap `kids_pack::MAX_BYTES`, checked before parsing; the daily upload limit and rate limits as for others, counted before parsing.
- Old rows and old clients keep working: an old client never receives the new kind from the routes it knows.
- Client: list, fetch, share, delete, report for the new kind, off the UI thread as for the others; the fetched file goes through `kids_pack::parse`, and its id must
  match the one asked for. A share of a pack that came from someone else is refused.
- Tests: server integration tests and a client round trip, hostile inputs included (too big, unknown field, bad id, path characters in nick or id, direction characters in title).

## Task E: Community tab "For kids" and the share form
- Tab after Courses; chips All, Games, Courses, 3 to 5 and up; rows with picture, title, "Course, 5 stones, by lina", age, Add / Added / Update;
  the row menu keeps Report and, for one's own, Delete.
- Row pictures: Task D also stores the tag `pic-<name>` from the file, so rows show the picture. The dialog fetches the file on open (loading and error states)
  and shows: stones that play on tap, children to choose, the
  "Only notes and built-in pictures" line, Add, Report, Cancel. No child yet: the same help as in Task C.
- Update replaces the pack for every child who has it and keeps their marks. "Make one" opens the editor's start page.
- Share form (from the editor): title, age, rights tick, "Please do not put a child's name in the title."; nickname form first when there is none; errors
  as for the other kinds; success with "See it in Community". Re-sharing says "Share the update".
- Without a community address in the build, Share and the tab behave as the other kinds do.
- Snapshots: list, empty, offline, dialog (loading, course, no child), share form, shared, 1920 and 1440, 130 % text, light and dark.

## Docs
`design/STUDIO_STAGE.md` (kids mode, Create, Community), a user page in `docs/pages/`, `AGENTS.md` current state.

## Checks for each task
`cargo test -p <crate>` for what changed, `cargo clippy` with no new warning, `cargo fmt`. Commit in small steps. Look at every picture you
commit and compare it with the mockup.
