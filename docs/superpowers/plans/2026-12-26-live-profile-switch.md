# Live profile switch and launch picker: plan

Supersedes "in-process Context swapping is intentionally not supported" in `2026-12-23-local-player-profiles.md`.
Approved mockups (2026-12-25): `design/studio-stage/profiles/{Main,Many,Switch}.dc.html`.

## Goal
1. Switching player happens in the running app, in the same window.
2. When several profiles exist, the app starts on a "Who's playing?" screen.
3. The sidebar shows who is playing and offers the switch.

## Rulings
- The unit of a switch is the whole `Sonicthesia`, never `Context` alone: shut down, drop, then construct. The old instance is dropped BEFORE the new one is built (exclusive MIDI ports, audio, microphone).
- The window, egui context, fonts, logger, panic hook and frame statistics are the only things kept.
- The active data directory is an explicit process-wide override (`RwLock<Option<PathBuf>>`) in `resources.rs`. No `env::set_var` at run time. The `SONICTHESIA_PROFILE_DIR` variable goes away.
- The registry root is always `installation_data_dir()`.
- The selection is persisted at the moment of the switch, so "selected" and "running" are the same thing.
- A failed switch keeps the current player running and shows an error toast: check everything that can fail (registry write, directory creation, opening the target's database) before the old instance is dropped.
- With one profile nothing changes: no picker, and the sidebar still says "Profile". "New player" is then in Settings > Local profiles only.
- A switch is offered only where the sidebar is (never while a song or lesson plays) and follows the sidebar's navigation lock.
- The picker always shows at launch when there are 2 or more profiles. A song file on the command line opens after the choice, once; a later switch never opens it again.
- A new player starts with first-run setup (it has no settings file).

## Constraints
All rules of `AGENTS.md`, "Code rules for the UI" and "Content rules". No new clippy warnings. No database or file access in `render`.

## Task 1: lifecycle
- `neothesia-core/src/utils/resources.rs`: `pub fn set_active_profile_dir(dir: Option<PathBuf>)`; `profile_config_dir()` reads it. Keep `test_root()` precedence. Put the choice in a pure function and test it, including Default on Windows keeping `./settings.ron`.
- `BackgroundScan`: capture the recordings directory when the scan starts and hand it down to the MIDI parser (no global lookup on the worker). Add an `Arc<AtomicBool>` cancel flag, set on `Drop`, checked between files and while walking folders. A cancelled scan must not delete or mark missing the songs it did not reach.
- `Sonicthesia::new(startup_song: bool)`: assumes the active directory is already set.
- `Context`: replace `quit_to_apply_profile` with `profile_request: Option<ProfileRequest>`; `enum ProfileRequest { Switch(String), Create(String) }`. Add `players: Players { list: Vec<PlayerCard>, active: String }`, with `PlayerCard { id, name, level: Option<u32> }`, read when the context is built and again after a registry change. The level comes from the profile's database opened read-only (never created, never migrated); a missing file, table or a failure gives `None`.
- `EguiApp`: `app: Stage` with `Picking(Picker)`, `Running(Box<Sonicthesia>)` and an empty state for the swap. After `gfx::end_frame()`:

      if let Some(req) = running.context.profile_request.take() {
          match prepare(&req) {            // store open, create if asked, preflight dir + db
              Err(e) => toast.error(e),
              Ok(id) if id == active => {}  // nothing to do
              Ok(id) => {
                  store.select(&id)?        // an error here is a toast too
                  running.shutdown();       // scene close hook, LUMI, held notes
                  drop(running);            // saves config and the Create draft to the OLD dir
                  set_active_profile_dir(Some(new_dir));  // only after the drop
                  ui::kit::reset(); shell::set_nav_locked(false);
                  running = Sonicthesia::new(false);
                  shut_down = false;
              }
          }
      }

  A failed `Create` must not leave a phantom profile. Verify that scene drop code finds a live output, or releases notes before `context` drops (fields drop in order, `context` first).
- Settings > Local profiles: "Use profile" becomes "Switch" and pushes the request; the active row says "Playing now"; remove "Quit and apply profile" and its interaction, and the restart wording. Refresh `ctx.players` after create, rename and remove.

## Task 2: picker, sidebar and New player
- `scene/profile_picker/{mod,data,view}.rs`. `data.rs` is pure: cards, focus movement (left, right, up, down over a wrapped grid of 4 columns, the New player tile last), chosen action. `view.rs` draws the mockup with kit and tokens only.
  - Up to 3 profiles: one row, tall cards (460). More: 4 per row, 344 tall, scrolling when more than 2 rows. Card width `min(320 or 300, (content - 3 * 24) / 4)`, so it fits at a virtual width of 1440.
  - The last used profile is focused at first and carries the "Last used" chip. Falling notes in the avatar's colour above the avatar, full strength on the focused card. Hover does not move focus (kit rule). Enter or a click plays.
  - The picker uses the theme, motion and text size of the last used profile, read once when it is built. Nothing is written.
- Avatars use `nickname_avatar`; the notes use the same palette index.
- Second line of a card: "Level N", or "New" without a level.
- New player: a kit form modal with one name field (1 to 40 characters, `validate_name`, error under the field), buttons "Cancel" and "Create". Shared by the picker and the sidebar.
- Sidebar, with 2 or more profiles: the Profile item shows the avatar and the player's name (still opens Profile), with a 44 px switch button at its right. In the rail the button sits under the avatar. It opens a popover (kit, new reusable widget if none fits): title, one row per player, "Playing now" on the current one, "New player" and "Manage" (Settings > Local profiles). Escape and an outside click close it; it scrolls or caps its height with many players.
- Snapshot writer `write_profile_picker_pngs` with `PROFILES_PNG_DIR`: picker with 3 and 7 profiles in dark, light and high contrast, 1440 wide, 130 % text; sidebar popover, dark and light, plus rail.

## Task 3: verification
Whole workspace: fmt, clippy, tests, release build. Then the real app in a virtual display with a temporary home: launch with one profile (no picker), with two (picker), choose, switch live back and forth, create a player, check each profile's files and the shared ones.
