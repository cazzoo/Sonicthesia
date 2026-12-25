# Local multi-player profiles — design

## Goal
One Sonicthesia installation can be used by multiple local players without mixing personal settings, progress, scores or community identity.

## Shared versus profile-scoped data

### Shared by the installation
- Imported SF2/SF3 sound banks in `banks/`.
- SoundFont folders explicitly selected by a user remain external paths and are shared as references.
- Bundled audio assets and other application resources.
- MIDI bank files and sound-bank catalogue assets.

### Scoped to the active profile
- `settings.ron`, including selected SoundFont, soundfont folder references and per-bank tone preferences.
- Song library database, play history, scores and recent runs.
- Progression database state: XP, streaks, challenges and achievements.
- Local courses, recordings and editor sidecars.
- Community signing key, downloaded community songs/courses and player-specific cache.
- Resume state and other personal preferences.

The bank files themselves are shared, while each profile can select its own bank and preset.

## UX
- A profile switcher is available from the application shell and a profile management view.
- Create, rename, switch and delete local profiles.
- The built-in Default profile represents existing installations.
- Deleting a profile removes it from the registry but does not silently erase its files; a separate explicit data-removal action may be offered.
- Switching profiles is blocked while a song, lesson, recording or other stateful operation is active. The app closes profile-owned resources and reopens the selected profile before showing Home.
- The current profile is visible in the shell.

## Storage
- The installation root keeps the existing platform-specific config location.
- Default maps to the legacy root so upgrades preserve all existing files in place.
- Additional profile data lives below `profiles/<id>/`.
- Registry and active-profile selection remain at the installation root.
- Profile IDs are generated slugs, validated before use; names are display-only and never used as paths.
- Shared banks stay at installation-root `banks/`, outside profile directories.

## Migration
- Existing data is not copied or moved: it becomes the Default profile.
- New profile directories are created empty.
- No destructive migration is permitted.
- Any profile-owned static path cache must be removed or made profile-aware before runtime switching is enabled.

## Acceptance criteria
- [ ] Existing single-profile installations open as Default with no data movement or loss.
- [ ] Profiles can be created, renamed, selected and deleted from the UI.
- [ ] Profile switching closes and reopens every profile-scoped database, worker, cache and file path.
- [ ] No settings, scores, progress, community identity, courses or recordings leak between profiles.
- [ ] Imported SF2/SF3 files are shared and remain available to every profile.
- [ ] Each profile retains its own sound-bank selection and tone configuration.
- [ ] Shared banks cannot be deleted by deleting a profile.
- [ ] Restart restores the last selected profile.
- [ ] Tests cover registry validation, migration compatibility, isolation, switching, shared banks and lifecycle cleanup.
- [ ] The user can recover from a corrupt registry without losing profile data.

## Non-goals
- Cloud profiles, account synchronization or cross-device sync.
- Separate OS accounts or security boundaries between local profiles.
- Duplicating large shared sound-bank files per profile.
