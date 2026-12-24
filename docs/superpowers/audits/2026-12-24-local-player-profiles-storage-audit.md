# Local profile data ownership audit

This audit records the storage ownership used by the local-profile implementation. It is also a maintenance checklist: when a new persistent subsystem is added, its path must be classified here and covered by the isolation test.

## Per-profile data

The active profile root is selected once, before `Context::new()`, by setting `SONICTHESIA_PROFILE_DIR` to `ProfileStore::active().data_dir` in `Sonicthesia::new`. `neothesia_core::utils::resources::user_config_dir()` and `settings_ron()` then resolve against that root. On Windows, the legacy `./settings.ron` location is retained for Default because the pre-profile application stored settings in the working directory while its other user data lived under `%APPDATA%/neothesia`; additional profiles keep their settings inside their own profile directory.

| Data | Path / owner | Isolation |
|---|---|---|
| Settings | `settings.ron` via `resources::settings_ron()` | Per profile |
| Song library, metadata, play counts and high scores | `song_library.db` via `SongLibraryDatabase::default_db_path()` | Per profile |
| Progression, XP, streaks, challenges, achievements, resume state and course progress | SQLite connection opened from the profile's song-library DB in `Context::new()` | Per profile |
| Community signing key | `community_key` via `community::keystore::key_path()` | Per profile |
| Downloaded community songs | `community/songs` | Per profile |
| User-created/downloaded courses | `courses` | Per profile |
| Recordings and editor draft | `recordings` via `create::store::recordings_dir()` | Per profile |
| User preferences, soundfont search folders, selected bank/preset and device preferences | `Config`, saved to the profile's `settings.ron` | Per profile |

The community worker receives the active profile's database path and config base at construction. The song-library background scanner receives the active database path. These workers are created only after the profile environment is set.

## Shared resources

| Resource | Path / owner | Sharing |
|---|---|---|
| Imported SF2/SF3 files | `<installation data root>/banks` via `sound::bank::imported_dir()` | Shared |
| Bundled default SoundFont | Installation/app-bundle resource via `resources::default_sf2()` | Shared, read-only |
| MIDI instrument/program definitions | MIDI program/bank values and SoundFont preset headers; no profile-owned MIDI-bank directory or mutable MIDI-bank catalogue exists in this codebase | Shared by construction |
| External song folders | User-selected absolute paths stored in profile settings | The setting is per profile; the referenced source files remain external and are not copied |

The selected SoundFont and preset are profile preferences, not separate copies of the SoundFont. The imported bank files themselves remain in the shared installation data root.

## Session switching

The current application context owns open SQLite connections, audio/MIDI device state, the community worker and the song-library scanner. Replacing only the profile environment variable would not switch those already-open resources safely.

The Settings page therefore persists the selected profile and offers **Quit and apply profile**. This performs the normal scene shutdown and closes the application window; the user relaunches the application to construct a fresh context under the selected profile. A direct in-process context swap is intentionally not attempted.

## Verification

- `profiles.rs` tests cover registry creation/recovery, profile directory allocation, selection, rename, protected deletion, and rollback after a failed create.
- `utils::tests::player_data_paths_are_isolated_while_sound_banks_are_shared` checks the profile-owned path families against two distinct profile roots and verifies that imported banks resolve outside both.
- `utils::tests::no_user_path_resolves_to_the_real_config_folder` checks that all path resolvers stay inside the test root during tests.
- CI is the authoritative compile/test check for the supported Linux and Windows PR runners. macOS packaging remains in the release workflow, which requires a macOS runner.

When adding a persistent feature, add its path to the per-profile or shared table and extend the isolation test before merging.
