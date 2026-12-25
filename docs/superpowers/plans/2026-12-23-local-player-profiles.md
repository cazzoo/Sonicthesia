# Implementation plan — local multi-player profiles

This plan follows the repository's Superpowers workflow: define the storage boundary first, implement pure state and tests, then integrate lifecycle and UI in small compile-checked steps.

## Current slice
- [x] Registry and profile path model.
- [x] Default profile preserves legacy storage locations on Linux, macOS and Windows.
- [x] Additional profiles receive separate data directories.
- [x] Keep imported SF2/SF3 banks at the installation-wide `banks/` directory.
- [x] Add registry tests for legacy compatibility, recovery, isolation and protected deletion.
- [x] Audit shared/profile path consumers and remove profile-unsafe path caches.
- [x] Add the Local profiles manager UI (create, rename, select, remove with confirmation).
- [x] Apply a selected profile through a clean application exit and relaunch; in-process Context swapping is intentionally not supported. *(Superseded by `2026-12-26-live-profile-switch.md`: players are now switched in the running app.)*
- [x] Add path-family isolation tests for settings, library, community key/downloads, courses and recordings, plus shared-bank assertions.
- [x] Run `cargo test --workspace` and Linux/Windows release builds successfully on commit `cdc7314`.
- [ ] Re-run CI after the Windows legacy-path correction and its regression test.
- [ ] Run formatting and clippy checks; exercise the UI manually on desktop platforms.

## Task 1 — storage roots
1. Keep the installation root independent of the selected profile.
2. Resolve personal data paths through the active profile root.
3. Resolve imported sound banks and shared resources through the installation root.
4. Audit all `OnceLock` path caches: they are unsafe across a runtime profile switch unless their values are keyed by profile or invalidated.
5. Keep folder references in each profile's settings, but do not copy the referenced folders.

## Task 2 — profile manager UX
1. Add a profile management scene/view following the current shell and kit patterns.
2. Show active profile and all available profiles.
3. Create and rename with validated names; require confirmation for deletion.
4. Never offer deletion of Default or deletion of the active profile.
5. Add a switch action and explain that the app will return to Home/restart its profile session.

## Task 3 — lifecycle
1. Model profile switching as an explicit application event.
2. Refuse switching while playback/lesson/editor operations cannot be safely stopped.
3. Stop playback and release held notes.
4. Shut down community workers and database connections; flush config and progression.
5. Rebuild profile-scoped context, databases, workers, caches, scenes and navigation.
6. Reconnect audio/MIDI and restore the selected profile's settings.
7. Do not change the installation-wide shared bank directory.

## Task 4 — verification
- Unit tests for profile registry, slug validation and path resolution.
- Integration tests proving different profile databases/settings are isolated.
- Shared-bank tests proving both profiles resolve the same imported bank directory.
- Lifecycle tests proving profile switch does not retain previous profile state.
- `cargo fmt --check`, `cargo test --workspace`, and clippy.
- Manual UI checks for create, rename, switch, delete and restart.
