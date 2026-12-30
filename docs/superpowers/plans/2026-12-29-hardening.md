# Hardening pass

Goal: no imported file, damaged save, unplugged device or hostile request may crash the app, lose the player's data or take down the community server. Found by a four-part audit of commit ec93ce2.

## Global constraints

- No new screen and no change of behaviour in ordinary use. Notices use the existing toast.
- Every fix has a test that fails without it, unless it needs real hardware; say so then.
- `lumi/`, `neothesia/src/lumi_driver/` and `lumi_probe.rs` belong to PR 73: do not touch them.
- Tests never touch real user state (see AGENTS.md). Public-domain titles only. No model names in code or docs.

## Task A: imported files

Owns `midi-file/`, `course-model/`, `light-plugins/`, `.cargo/config.toml`, `neothesia/src/community/download.rs`, `neothesia/src/course/`.

1. `MidiFile::from_bytes`: refuse ticks-per-quarter 0. A tempo of 0 is ignored (the running tempo stays). Refuse a song whose last note ends after 24 h, or with more than 100,000 measures, before building the list. The measures loop also stops when time does not advance. For ordinary files `measures` is unchanged. Also check that adding times cannot overflow `Duration`, including `MidiTrack` building.
2. `MidiFile::new`: only a regular file (follow symlinks, then check), at most 32 MiB, read with a bounded reader.
3. `.cargo/config.toml`: `panic = "unwind"` in release, with a comment: the bank loader, cover decoder, library scan and tasks rely on `catch_unwind`.
4. Courses: cap the file size where it is read (1 MiB) and the length of `pitch` and `pattern` strings and of the generated text; checked arithmetic in `parse_pitch`, `split_note`, `bar_range_secs`. The bundled courses must still load.
5. `localize_course` refuses `SongFile` sources: a downloaded course may not name files on this computer.
6. Download writes (song, title, course) are atomic with `create::store::write_atomic`. An existing song file is kept only when its bytes hash to its name; otherwise it is written again.
7. Light plug-ins: a time budget for a whole `step` (all rule calls together, 50 ms). Past it, stop calling and return what was worked out; the other keys follow at the next step (at least one key each step). 20 such steps in a row are an error by the existing route that reports a failing plug-in. `clear` stops calling the script after 250 ms. Probe a deeply nested script: it must give an error, not a stack overflow.

## Task B: saved data and start-up

Owns `neothesia-core/src/config/`, `context.rs`, `song_library/database.rs`, `profiles.rs`, `community/keystore.rs`, `community/mod.rs`, `create/store.rs`, and in `app.rs` only `activate_selected_profile`, `launch_stage` and showing the start-up notices.

1. Migrations: read the version, run every step and write the version in ONE immediate transaction. Creation of a new schema too. A query error is an error, not "new database"; only `QueryReturnedNoRows` means new. Look for steps that toggle pragmas or open their own transaction. A database already half migrated by the old code (column exists, version old) must open: add columns only when missing.
2. Library that cannot be opened. If SQLite says it is damaged (`DatabaseCorrupt`, `NotADatabase`): move the file and its `-wal`/`-shm` aside as `song_library.damaged-<unix secs>.db` (never delete, never overwrite), start a new one, notify. For any other error (locked, read-only, failed migration, full disk): leave the file alone, use a temporary database in a fresh private folder for this run, notify that progress will not be kept. Such a session never syncs the personal space, and removes the folder on a normal exit. No fixed path in /tmp any more. First check who else opens the library by path (workers, sync, profile switch) and make them agree with the session's choice.
3. Settings: read bytes; for any read error other than NotFound, or invalid UTF-8, or a parse error, keep the original as a backup under a free name (`settings.ron.bak`, `.bak-2`, ...; do not overwrite an older, different backup). If neither reading nor backing up works, this session must not save over the file. Notify. fsync the temp file before the rename.
4. Community key: `load_at` separates "no file" from "unreadable or damaged". With an unreadable or damaged key, creating an account must not overwrite it: copy it aside first, or refuse with a clear error. Save atomically, created 0600. A failed save in `create_account` reaches the player with the same wording as link and restore, and the recovery code is still shown.
5. Profiles: registry and kids marks (and the other small files of `profiles.rs`) are written atomically; correct the wrong comment about Windows. A registry that cannot be loaded or rebuilt starts on Default with a notice instead of a panic. No config folder: a clear error message and exit, no panic.
6. Notices: a small queue of start-up messages shown as toasts on the first normal screen. Plain English, no paths longer than the file name.

## Task C: sound, devices, play

Owns `neothesia/src/output_manager/`, `devices/`, `midi-io/`, `scene/playing/`, `scene/free_play/`, `render/`, and in `app.rs` only `update`.

1. `SynthBackend`: stream building and `play` return errors; unsupported formats too; add I24/U24 if cpal has them. `OutputManager::connect` logs, falls back to the dummy output and tells the player. Reconnecting asks for the default device again.
2. The stream's error callback sets a flag; the main loop sees it, drops the stream and rebuilds with waits that grow (1, 2, 5, then every 10 s), restoring gain, bank, preset and tone. Ignore errors that do not end the stream (xruns). No unbounded queue meanwhile.
3. Mono output gets the average of left and right.
4. Microphone stream error: `DeviceManager::poll` closes it by the normal unplug path, which releases held notes.
5. Unplugging a keyboard with the pedal down sends CC64 = 0 on that channel.
6. Free play: leaving with a mouse note held releases it.
7. Song time: clamp one step of playback to 0.1 s, where playback time advances (real-time measures of practice time keep their own rule).
8. Wait mode does not wait for notes the on-screen keyboard cannot show. First check whether the drawn range really can be smaller than the song (it may widen by itself); if so apply the same rule to the scored total that `expected_notes` already uses, so all three agree.
9. `midi-io`: no `unwrap` on creating the MIDI client; without MIDI the app runs with no devices.

## Task D: community server and client transport

Owns `community-server/`, `community-proto/`, `neothesia/src/community/client.rs`, `server_url.rs`, `space.rs`.

1. Body reading: a deadline of 30 s for ordinary bodies and 400 s for audio (the game allows itself about 366 s for the largest upload), separate semaphores for audio (8 at once) and sync (32), at most 2 audio and 4 sync bodies of one address being received at once (busy answer otherwise), and for `SignedUpload` and `SignedSync` a cheap check before the body: the key belongs to a live account or device. The full check after the signature stays. Do not leak more than the existing error codes do.
2. `ReplayCache`: constant-time insertion, pruning at most once every few seconds. `Limiter::allow_request`: same for the prune. `space_changes`, `per_key` bounded.
3. A per-address limit (`requests_per_ip_per_min`, default 600) for every route except the payment webhook, as middleware, before signature checks. Take the address with the same function as today.
4. `client_ip_hash`: the last header line's last entry (`get_all().last()`).
5. Account creation and uploads: reserve the slot under one lock, give it back on failure. Keep "only successes count".
6. SQLite off the async workers: run handlers' `with_db` work through `tokio::task::block_in_place` when on a multi-thread runtime (tests may use current-thread: then call directly). Replace the per-song visibility query in `space.rs` `songs()` with one query.
7. Graceful shutdown on SIGTERM and Ctrl-C, with a limit of 10 s for open requests.
8. Deleting an own item or the account deletes the file when nothing else uses it. A withdrawn item that a personal space still holds keeps its blob (ruling of the synced-space plan).
9. Paddle refund that arrives before its completed payment: answer 503 so that it is sent again, only when the checkout is ours and not yet credited.
10. Client: no redirects; https only, except `localhost`, `127.0.0.1` and `[::1]`; a non-https built-in URL counts as no server, with a log line. `space.rs` export refuses a `sha` that is not 64 lower-case hex characters.
11. README: publish the port on 127.0.0.1 in the `docker run` example, explain `real_ip_header`, and give a minimal Caddy example. Default `bind` becomes `127.0.0.1:8080` (the Docker image sets its own).

## Done after the owner's ruling: the recovery code is its own key

A linked computer may still remove the first computer, but the recovery code keeps giving the owner access.

- The code is a key pair made by the game, apart from the first computer's key. It is shown once and never written to disk. The server keeps its public half, which is never an account or a computer.
- `POST /v1/link/recover`, signed with the code, links a new computer. The 10-computer limit does not apply.
- A linked computer can replace the code (**Make a new code**). The replaced code works for 30 more days; while an older one is still within its 30 days, that one is kept instead, so two replacements cannot flush the owner's code. Using the old code makes it current and cancels the newer one.
- Deleting the account clears the keys.

Still open: a stolen linked computer can delete the account or its space.

## Left out, needs the owner

- Leaderboard scores can be forged by a modified client (`notes_total` is trusted).
- The signature does not cover the host name.
- Heavy work in the audio callbacks (possible glitches, not crashes).
