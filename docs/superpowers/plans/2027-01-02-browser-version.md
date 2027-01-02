# Sonicthesia in the browser: plan

Asked by Caz on 2027-01-02: the full app in a browser, next to the desktop one, from shared code.

## Ground rules
- One code base. Screens, game, scoring, courses, kids mode, community: the same Rust code compiled twice (native, `wasm32-unknown-unknown`).
- All differences sit behind one small crate, `platform/`, plus one web backend each for synth output, MIDI and microphone. No `cfg(target_arch = "wasm32")` in scenes, except to hide a control that cannot exist in a browser, through `platform::caps()`.
- The desktop app must not change behaviour. Its full test suite stays green after each task.
- Stable Rust, one wasm thread, no COOP/COEP headers. A panic is fatal in wasm: the page shows "reload", saved data is already safe.

## `platform` crate
Native: thin re-exports of std. Web: the same signatures.
- `platform::fs`: the subset of `std::fs` in use (read, read_to_string, write, File + OpenOptions with Read/Write/Seek/sync_all, create_dir(_all), remove_*, rename, copy, read_dir, metadata, canonicalize, hard_link...) plus free functions `exists/is_file/is_dir(path)`. `Path::exists()` and friends call std and always fail on wasm, so call sites use the free functions. Web: an in-memory tree (`memfs`, plain Rust, tested natively against std on the same script of operations).
- Persistence: memfs records dirty paths. About 200 ms after a change, and at once when the page is hidden, the whole dirty set goes to IndexedDB in ONE transaction (so a snapshot is always consistent, SQLite included: no transaction spans a tick). Boot loads everything before the app starts. A failed write (quota) raises a notice. Large read-only assets (`default.sf2`) are fetched and mounted, never persisted.
- SQLite: `rusqlite` with its wasm feature, and a VFS over memfs, so database files are ordinary files: backup, rename, exists and delete keep working. One tab only: a Web Lock; a second tab says the app is already open and offers to retry.
- `platform::time::{Instant, SystemTime, UNIX_EPOCH}` (web-time).
- `platform::task::spawn(name, closure)`: a thread natively; on the web it runs on a later tick, never inside the caller. `spawn_async(name, future)`: native thread + block_on; web spawn_local.
- `platform::dialog`: callback or receiver based pick_file(s)/pick_folder/save_file. Native rfd. Web: picked files are copied into memfs under `/inbox/`, save = download. No folders on the web.
- `platform::http`: one async `request(method, url, headers, body, timeout) -> (status, headers, bytes)`. Native ureq inside (never pends); web fetch + AbortController.
- `platform::caps()`: folders, audio_device_choice, desktop_launch_args...

## Tasks
1. **platform crate, memfs, SQLite, sweep**: `neothesia` type-checks for wasm32 with silent stubs for synth, MIDI, mic and dialogs.
2. **Web shell**: `web/` page, `cargo web` (build and serve on localhost), eframe WebRunner, persistence, one-tab lock, loading and crash screens. Exit: Playwright reaches Home, creates a player, reloads, the player is still there.
3. **Synth**: `synth-engine` crate taken out of `output_manager/synth_backend.rs` + `sound/`, used by both. Web: own small wasm in an AudioWorklet, commands as bytes over the port.
4. **MIDI**: web backend of `midi-io` (Web MIDI with sysex for LUMI, falling back to without), hotplug, event timestamps, no blocking.
5. **Files**: "Add songs" on the web for folders/files, exports as downloads, sound bank import, drag and drop if cheap.
6. **Community**: client made async over `platform::http`; worker loop shared. Server: `web_root` setting serves the page on the same origin. Default server on the web = the page's origin.
7. **Microphone**: getUserMedia + worklet into the same `AudioCapture` trait.
8. **Polish and checks**: hide what cannot exist, touch and small screens, remove `web-prototype/`, CI job (wasm check, build, smoke test), docs, final review, pull request.

Order: 1, 2, then 3 and 4, 5, 6, 7, 8. Base: the branch of PR 77 (same files), so the PR is stacked on it.
