# AGENTS.md: Sonicthesia follow-up for any coding agent

This file is for every coding agent and harness that works on this repository. It holds the working rules, the current state of the UI redesign, and what to do next. Update the "Current state" and "Next steps" sections whenever a batch lands.

Sonicthesia is a piano learning app written in Rust and forked from Neothesia. The main crate is `neothesia/` (a binary). Shared code lives in `neothesia-core/`, `course-model/`, `midi-*`, `piano-layout/` and the other workspace crates.

## Working rules

### Roles

- **Lead agent (the most capable model you have):** it thinks, plans and orchestrates. It writes specs, mockups, plans and task briefs (with pseudo-code for hard logic), makes rulings, and does the final whole-branch review. It does not edit production code, tests, build files or repo docs itself.
- **Standard agent (a mid-tier model):** it handles judgment work: multi-file integration, debugging, work from a prose description, and per-task code reviews.
- **Light agent (the cheapest model):** it handles mechanical work, where the brief already contains the code or pseudo-code: single-file fixes, renames, sweeps, doc edits, running tests and regenerating screenshots.
- Always pick the tier explicitly when delegating. Delegate wide code reading (exploration) too, and keep only the conclusions.
- If your harness has no subagents, follow the same order yourself, and still keep a per-task review step.

### Process

Every batch follows this order:
1. mockups;
2. user approval;
3. a plan;
4. the build, one task at a time, each with a review;
5. a final whole-branch review;
6. screenshots;
7. merge.

Never skip the user's approval of the mockups, or their approval before merging to `master`.

### Content rules

- Fixtures, mockups and screenshots use only public-domain song titles and invented nicknames. Never use real people's data.
- Never put model or product names of AI assistants in code, docs or design files. Commit trailers are the only exception.
- Tests never touch real user state. Do not construct the full app, and do not open the real `song_library.db` or `settings.ron`. Use temp directories or in-memory databases. Build test configs with `Config::for_tests()` (it never saves) or a temp path.
- Test isolation: under `cargo test`, the `test-isolation` feature of `neothesia-core` (a dev-dependency of `neothesia`) is on, and `neothesia_core::utils::resources::test_root()` returns a per-process folder, `<temp dir>/neothesia-test-<pid>`. Every user path (settings, library database, courses, sound banks, community files, key) resolves into it, and `crate::utils::config_root()` returns it. In a normal build `test_root()` is `None` and `config_root()` is `<config dir>/neothesia`. So `Config::new()` is safe inside a test, but still prefer `Config::for_tests()`.
- `cargo test` leaves a `target/*/neothesia` binary that was built with isolation: it reads and writes the temp folder, not your settings. Start the app with `cargo run` or after a fresh `cargo build`, never from a binary that a test run left behind.

### Git

- Commit and push only on the working branch you were given.
- Pushing `master` needs the user's explicit permission every time.
- Do not open pull requests unless asked.

## Where things are

- **The redesign spec:** `docs/superpowers/specs/2026-12-20-ui-redesign-design.md`.
- **Plans (one per batch):** `docs/superpowers/plans/2026-12-2*-ui-redesign-*.md`. Each plan has Global Constraints, Rulings and Review Focus sections, and those bind every task in it.
- **The visual language and the kit index:** `design/STUDIO_STAGE.md`.
- **Mockups and screenshots per batch:** `design/studio-stage/<batch>/`. The `*.dc.html` files are the approved mockups, and the `*.png` files come from the snapshot tests. The live design canvas is https://claude.ai/artifact/ADMsT6enCpA9evLHCE2vQf. It is private to the owner, and the committed HTML is the source of truth for everyone else.
- **Deferred items and open questions:** `docs/superpowers/notes/2026-12-21-0b-carry-forward.md`.
- **Code layout:**
  - Design tokens are in `neothesia-core/src/design/studio.rs`.
  - The UI kit is in `neothesia/src/ui/kit/`.
  - The shell (sidebar and rail) is in `neothesia/src/ui/shell/`.
  - Each redesigned scene is in `neothesia/src/scene/<name>/{mod,data,view}.rs`. `data.rs` holds pure state with unit tests. `view.rs` holds the drawing and the snapshot tests.

## Code rules for the UI

- Use tokens only, with no hex colour or raw pixel literals in screens. Use the `TextStyle` API, with nothing smaller than Caption.
- Hit areas are at least 44 px, and every focusable item has a focus ring.
- Motion uses the motion tokens. Reduce motion snaps every tween.
- Kit calls happen only in `render()`. There is no database or file-system call in `render`: query when the scene is built, or on an event.
- Escape closes an open overlay first, then goes back.
- A new reusable widget goes in the kit, with a kit test. Never paint it locally in a scene.

## Build and check

- Build with `cargo build --release --bin neothesia`, and run with `cargo run --release --bin neothesia`.
- Run the tests with `cargo test --workspace`. It must pass.
- Lint with `cargo clippy -p neothesia`. The neothesia binary must stay at or below **83** warnings, and a change must add no new warnings.
- Snapshots come from ignored tests named `write_*_pngs`. Run one with its output directory variable set, for example:
  `SCORE_PNG_DIR=$PWD/design/studio-stage/2 cargo test -p neothesia write_score_pngs -- --ignored`.
  The directory must be absolute, because tests run inside `neothesia/` and a relative path would write there.
  The variables are `LIBRARY_PNG_DIR`, `DETAILS_PNG_DIR`, `SCORE_PNG_DIR` and `PROFILE_PNG_DIR`; batch 3 adds `LEARN_PNG_DIR`; batch 4 adds `CREATE_PNG_DIR` and `COMMUNITY_PNG_DIR`; batch 5 adds `SETTINGS_PNG_DIR`, `MIC_PNG_DIR` and `TEXT_SCALE_PNG_DIR` (`TEXT_SCALE_ALL` and `TEXT_SCALE_PCT` are extra knobs, see `scene/text_scale.rs`); batch 6 adds `PLAY_PNG_DIR` and `FREEPLAY_PNG_DIR`; the profile picker and player switcher add `PROFILES_PNG_DIR` (`design/studio-stage/profiles`). The Home and first-run writers (batch 0c) take no variable and write to `design/studio-stage/0c`. Look at every PNG you commit and compare it with the mockup.

## Current state (2026-12-22)

The UI redesign ("Studio Stage") is split into batches:

| Batch | Scope | State |
|---|---|---|
| 0a | Tokens, fonts, text, layout, theme, screenshot harness | Merged |
| 0b | Component kit | Merged |
| 0c | Shell, Home, first-run | Merged |
| 1 | Library and Song details | Merged |
| 2 | Score and Profile | Merged (master `0bc88a8`) |
| 3 | Learn: Today, Courses, course page, lesson cards | Merged (`3bc147f`) |
| 4 | Create and Community | Merged (master `9c79f4e`) |
| 5 | Settings and mic calibration | Merged (master `f0b3bcf`) |
| 6 | Play view and Free Play on the kit | Merged (master `fe530bf`) |
| 7 | Cleanup: every screen readable at 130 % text, review defects, test isolation | Built on branch, awaiting review and merge |

Local player profiles (on branch `feat/local-player-profiles`): each player has their own settings, library, progress and recordings; instrument and sound banks are shared. With two players or more the app starts on "Who's playing?" (`scene/profile_picker/`), and the sidebar shows who plays, with a switch popover and a "New player" form (`ui/shell/switcher.rs`, `ui/new_player.rs`). Switching happens in the running window: the whole app is dropped and rebuilt (plan `docs/superpowers/plans/2026-12-26-live-profile-switch.md`, mockups in `design/studio-stage/profiles/`). With one player, launch and sidebar are unchanged.

Kids games and courses (plan `docs/superpowers/plans/2026-12-28-kids-sharing.md`, mockups in `design/studio-stage/kids-sharing/`, user page `docs/pages/kids-games.md`): built on branch `claude/project-thread-a6mojn`, awaiting review and merge. A grown-up makes a game or course in Create, "For a child" (`scene/create/kids/`), tries it, gives it to a child of this computer and shares it in Community, "For kids" (`scene/community/kids_*.rs`); kids mode plays it behind a fifth door. The file format and its checks are the `kids-pack` crate, used by the app and by `community-server`. Profile-wide paths differ: the list of players is in `installation_data_dir()`, a player's own files in `user_config_dir()`; tests cannot tell them apart, because both are the test root.

The synced personal space (on branch `claude/project-thread-3sddws`, awaiting review and merge) keeps a player's profile, progress, preferences and songs with their Community account: linked computers and records on the server, the sync engine in `neothesia/src/community/sync/`, the "My space" tab, Settings > Community and "Get your space back" (plan `docs/superpowers/plans/2026-12-28-synced-space.md`, player page `docs/pages/your-space.md`). It was tried end to end with the real app against a local server. The server is not deployed yet.

Play has six ways to show the notes (falling, 3D highway, sheet music, sheet with falling notes, side scroll, keys only), built on the working branch and awaiting review and merge (plan `docs/superpowers/plans/2026-12-27-note-views.md`, "Note views" in `design/STUDIO_STAGE.md`).

A hardening pass is built on branch `claude/project-thread-ly31mk`, awaiting review and merge (plan `docs/superpowers/plans/2026-12-29-hardening.md`): imported files, damaged saved data, lost devices and hostile requests no longer crash the app, lose the player's data or take down the community server. What it left out is in the carry-forward note, "Hardening pass: open".

A settings fix is also merged. On macOS, settings now live in `~/Library/Application Support/neothesia/settings.ron`, so the library and soundfont folders persist.

## Next steps

1. **Review and merge batch 7** (the cleanup, plan `docs/superpowers/plans/2026-12-22-ui-redesign-7-cleanup.md`, before and after shots in `design/studio-stage/7/`). Ask the user before merging to `master`. The open items are in the carry-forward note, "Still open (after batch 7)".
2. **Then pick the next work with the user.** The redesign batches are done once batch 7 is merged. The note lists the decisions for the user, the defects left and the code-only cleanup.
3. **Open questions waiting on the user** (the full list is in the carry-forward note):
   - Should a wrong key break the streak? Watch mode and favourites are still not built.
   - Copy that is not in the mockups: the Profile empty-challenges line, "Today counts", the empty XP card and "Not played yet".
4. **Known gaps carried forward:**
   - Add a hermetic test constructor for the app context, so app-level event handling can be tested. The `ShowSongWithLoop` handling, the first-frame preferences re-apply and the Free Play save on window close in `neothesia/src/app.rs` are untested.
   - On Windows, `settings.ron` is read from the working directory.
