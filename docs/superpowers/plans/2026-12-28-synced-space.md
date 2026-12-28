# Synced personal space

A player signs in to the Community on another computer and finds their profile, progress and MIDI songs again.
Approved mockup: `/mnt/project-files/maquettes/espace-perso/project/*.dc.html` (labels there are the UI copy).
Branch: `claude/project-thread-3sddws`. The server is not deployed, so its schema may change freely, but `db::init` must stay idempotent on an existing database.

## Rulings

1. **Places.** 20 free places (`[space] free_places`). Only files outside the catalogue count. A song whose bytes are a visible catalogue item never counts, however it was added. Catalogue songs have no limit.
2. **More places** are bought with credits, for good: 1 credit = 1 minute of transcription = 60 ledger seconds = 1 place; sold 10 at a time. No subscription. Over the limit (a catalogue song withdrawn later), nothing is removed; only adding is refused.
3. **Private.** Space songs are served only to their owner. A struck file (takedown) disappears from every space and cannot be added.
4. **Nothing is sent without a yes.** Progress sync is off for an account that existed before this feature; My space shows a card to turn it on. It is on for an account created or linked from now on. Songs are sent one by one, by choice. Downloading a catalogue song while sync is on also puts it in the space.
5. **Device keys.** A linked device has its own key that the server maps to the account. Every device's recovery code restores that device's access. A removed device's key is refused. The account id stays `accounts.public_key`.
6. **After linking**, all space songs download in the background. "Download" in My space is for songs missing here.
7. **Never sync during play.** Sync runs at launch, after a finished song or lesson, every 5 minutes on a shell page, and from "Sync now".
8. **Merges** must be commutative and idempotent. Events are unions by random id; counters take the maximum (two computers used offline at the same time can lose a play count, never a score or XP).
9. Not synced: devices, audio, sound banks, folders, window, `resume_state`, child profiles, own (unshared) courses, recordings' editor drafts.

## Rulings made during the build

- A pushed record that the server does not have, with `base_rev > 0`, is a conflict returned with `rev` 0, an empty body and `deleted` false. The client drops its shadow row for `rev` 0.
- **Epoch.** `sync_state` has `epoch TEXT` (random hex, made at the first sync, replaced, not removed, by `DELETE /v1/space`). `SyncRequest` has `epoch: Option<String>`, `SyncResponse` `epoch: String`. A request whose epoch differs from the server's is refused with `SpaceReset` (409) and nothing is written; no epoch is accepted only with `since` 0. The client engine keeps the epoch in `sync_meta`, sends it, and forgets it in `reset`. It means another computer deleted the online space, so this one must not upload everything again by itself: the worker (Task 5) switches sync off and asks again.
- Account deletion also drops devices, link codes, space songs (blobs if unused), records and sync state.

## Task 1. Server: devices and linking (`community-proto`, `community-server`)
Tables:
```sql
devices(device_key TEXT PRIMARY KEY, account_key TEXT NOT NULL, name TEXT NOT NULL, added_at INTEGER NOT NULL, last_seen INTEGER NOT NULL, removed_at INTEGER);
link_codes(code_hash TEXT PRIMARY KEY, account_key TEXT NOT NULL, expires_at INTEGER NOT NULL, used_at INTEGER);
```
`Signed` gains `device_key`. Order in the extractor: verify the signature with the raw key, replay check, then resolve: a `devices` row with `removed_at` set gives new code `DeviceRemoved` (403); a live row makes `key = account_key`; no row leaves `key` unchanged. Rate limit and ban check use the resolved key. The first device (key = account key) gets its row lazily when it first calls a `/v1/space`, `/v1/link` or `/v1/sync` route; removing it blocks the raw account key like any other device. `GET /v1/accounts/by-key/{key}` resolves devices the same way (removed: not found).
- `POST /v1/link/start` signed, live account: `{code, expires_at}`. 8 characters from `23456789ABCDEFGHJKMNPQRSTVWXYZ`, uniform from the OS RNG, shown `XXXX-XXXX`. Store only the SHA-256. 10 minutes, one use, one live code per account (a new one replaces it).
- `POST /v1/link/claim` `{code, name}` signed with the NEW device's key: returns `Account`. Case, spaces and hyphens ignored. Refused when that key already has an account or a device row. Claim and mark used in one transaction. Wrong or expired: one same error `LinkCodeInvalid`. At most 10 failed claims per IP hash per hour, and 100 failed per hour overall (then `RateLimited`).
- `GET /v1/space/devices`: `[{device_key, name, last_seen, this_device}]`; `PUT /v1/space/devices/me {name}`; `DELETE /v1/space/devices/{device_key}` (not the calling device: `NotOwner`). Names: trimmed, 1 to 40 characters, no control characters. At most 10 live devices.
Tests: the whole link flow; code reuse, expiry, wrong code, limits; a linked device acts as the account on existing routes (score, follow, share); a removed device is refused everywhere, also when it is the first one; removing yourself refused; another account cannot list or remove.

## Task 2. Server: songs and places
```sql
space_songs(account_key TEXT, sha TEXT, title TEXT, subtitle TEXT, size INTEGER, added_at INTEGER, PRIMARY KEY(account_key, sha));
space_places(id INTEGER PRIMARY KEY AUTOINCREMENT, account_key TEXT, places INTEGER, request_id TEXT, created_at INTEGER, UNIQUE(account_key, request_id));
```
- `GET /v1/space`: `SpaceInfo {songs: [SpaceSong {id, title, subtitle, size, added_at, from_catalogue, shared_by: Option<String>}], places_used, places_total, pack_places, pack_cost_secs, balance_secs}`. `from_catalogue` is computed at read time (a live, unhidden item of an existing account has this sha). Grants the free credits once, like `/v1/credits`.
- `POST /v1/space/songs` multipart (`meta {title, subtitle}`, `file`): `validate::check_midi`, struck check, place check, insert, all decided in ONE transaction. Already there: OK, unchanged. Full: new code `SpaceFull`. The blob is written as `share` does it (temp file, rename) and shared with the catalogue by sha.
- `PUT /v1/space/songs/{sha}` `{title, subtitle}`: a visible catalogue song, no upload. Otherwise not found.
- `GET /v1/space/songs/{sha}/file` signed, owner only, not struck. `DELETE /v1/space/songs/{sha}`.
- `POST /v1/space/places {request_id}`: in one transaction, if the request id is known return the current info, else balance >= cost (`InsufficientCredits`), ledger entry reason `places` with ref `account:request_id`, places row.
- Uploads and picks: at most 200 changes per account per day. At most 1000 songs in a space.
- `remove_file_if_unused` and every other place that deletes a blob also check `space_songs`; a takedown deletes the blob and the `space_songs` rows of that sha. A withdrawn or hidden item keeps its blob while a space holds it.
- Config `[space]`: `free_places = 20`, `pack_places = 10`, `place_cost_minutes = 1`, in `community.example.toml` with comments.
Tests: 20 own files fit, the 21st gives `SpaceFull`; catalogue picks never count; an uploaded copy of a catalogue song does not count; withdrawn item stays downloadable for its holders and starts to count; takedown removes it; another account gets 404 on the file; buying: balance falls by 600 s, same request id charges once, too few credits refused with nothing written; deleting keeps the blob when another account holds it and removes it when none does.

## Task 3. Server: records
```sql
sync_records(account_key TEXT, collection TEXT, id TEXT, rev INTEGER, body TEXT, deleted INTEGER, updated_at INTEGER, PRIMARY KEY(account_key, collection, id));
sync_state(account_key TEXT PRIMARY KEY, rev INTEGER, bytes INTEGER);
```
`POST /v1/sync {since, push: [PushRecord {collection, id, base_rev, body: String, deleted}]}` returns `{rev, accepted: [{collection, id, rev}], conflicts: [Record], changes: [Record], more}`.
One transaction. For each pushed record: current rev (0 if none) equal to `base_rev` means take the next account rev, write and list in `accepted`; otherwise return the current record in `conflicts`. Then `changes`: records with `rev > since` not in `accepted` or `conflicts`, by rev, at most 500 records or 2 MiB; `more` when cut, and then `rev` is the last returned rev (never past an unreturned one); otherwise the account's rev.
The server does not read bodies. Limits: 500 records and 2 MiB per push (raise the body limit for this route only), collection `[a-z_]{1,24}`, id 1 to 200 printable characters, body 256 KiB, 64 MiB and 100,000 records per account: `TooLarge` with nothing written.
`DELETE /v1/space`: deletes records, sync state and space songs (blobs if unused), keeps account, credits, bought places and devices. `accounts/me` deletion does the same and also drops devices and link codes. README privacy section: say what is kept, that the operator can technically read it, and how it is deleted.
Tests: two devices converge; stale base gives a conflict with the current body; paging with `more` loses nothing, including pushes made between pages; accounts are isolated; limits write nothing; both deletions.

Wire types for Task 3 live in `community-proto/src/sync.rs` and are written with Task 4:
```rust
pub struct Record { pub collection: String, pub id: String, pub rev: i64, pub body: String, pub deleted: bool }
pub struct PushRecord { pub collection: String, pub id: String, pub base_rev: i64, pub body: String, pub deleted: bool }
pub struct Accepted { pub collection: String, pub id: String, pub rev: i64 }
pub struct SyncRequest { pub since: i64, pub push: Vec<PushRecord> }
pub struct SyncResponse { pub rev: i64, pub accepted: Vec<Accepted>, pub conflicts: Vec<Record>, pub changes: Vec<Record>, pub more: bool }
```

## Task 4. Client: sync engine (`neothesia/src/community/sync/`, no network, no UI)
`shadow` table = what the server has: `sync_shadow(collection, id, rev, body, deleted, applied, PRIMARY KEY(collection, id))`; `sync_meta(key, value)` with `since` and `account`. A different account clears both. Schema version 12 adds a nullable `uid TEXT` with a partial unique index to `xp_events`, `high_scores` and `runs`; missing ones are filled before each sync with `lower(hex(randomblob(8)))`. Existing inserts stay untouched.
```
trait-free functions, over one Connection:
  store_changes(records)          -> upsert shadow, applied = 0
  apply(conn) -> Applied          -> one transaction; merge every shadow row with applied = 0 into the local tables
  outgoing(conn) -> Vec<Push>     -> for each local record: m = merge(local, shadow); push if m != shadow (parsed, not text)
  accept(accepted, pushes)        -> shadow takes the pushed body and rev, applied = 1
```
Loop (worker): pull and store all pages, apply, outgoing, push in batches; conflicts go to `store_changes` and around again, at most 5 rounds. `applied = 0` stays for a record whose song is not on this computer; it is tried again at each sync, so scores appear when the song does.
Local keys are paths; the wire uses the song's sha (`fingerprint`). A path that no longer exists is skipped. Several local paths with one sha: export merges them, apply writes to all.

| Collection | id | Merge |
|---|---|---|
| `xp` | uid | union |
| `score` | uid | union (body has sha); also refreshes `songs.best_*` |
| `run` | uid | union, newest 5 per sha; older ones pushed as `deleted`. Notes packed as base64 of 9 bytes each (f32 time, u8 pitch, u8 hand and hit bits, i16 timing in 0.1 ms, u8 wrong_near) |
| `song` | sha | play_count max, best max, last_played max with its last_score, first_played min, first_play day min, last_day max |
| `hands` | sha | newest wins; needs a `changed_at` column on `track_roles` (0 for old rows) |
| `streak_day` | day | max of each column |
| `streak` | `main` | from the side with the later `last_eval_day` (tie: max of each); `streak_longest` and `max_day` always max |
| `stat` | key | max (`progress_state` keys `stat:%`). The `flag:` keys (sections flagged on this computer, by path) are not synced |
| `achievement` | id | earliest `unlocked_at`; arrives silent |
| `challenge` | id | the later `day`; same day: max progress, done or, swapped or |
| `weak_tag` | tag | earliest `since`, max notes |
| `lesson` | course/lesson | best max, attempts max, skipped only if both, review fields from the later `last_day` |
| `course` | server id | downloaded community courses; union; a missing one is downloaded by the worker |
| `prefs` | `main` | whole value; see below |

`prefs` whitelist: `ui_theme`, `follow_system_theme`, `text_scale`, `reduce_motion`, note labels, naming, accidentals, key names, note colours, piano theme, waterfall animation speed, library view and sort. Not `computer_keyboard_layout`, not `share_scores`. Three-way: base = last synced value in `sync_meta`. Only one side changed: that side. Both changed: local, except on the first sync after linking, where the server's wins. Preferences go through the app (it owns the config in memory): the request carries the current value, the answer carries the one to apply.
Tests, with an in-memory fake server that follows Task 3's rules: two fresh databases that each play different songs converge to equal exported records and equal XP totals; a second sync pushes nothing; applying twice changes nothing; random order of 200 generated operations on 3 devices converges (seeded); a missing song's scores wait and appear; the 6th run of a song retires the oldest; bad JSON from the server is skipped with a warning and does not stop the rest; a failure in the middle of `apply` changes nothing.

## Task 5. Client: worker and app
`client.rs` methods for every route; requests and responses on the worker: `Sync {prefs, reason}`, `SpaceInfo`, `SpaceAdd {path, title, subtitle}`, `SpaceRemove(sha)`, `SpaceDownload(sha)`, `BuyPlaces {request_id}`, `Devices`, `RemoveDevice`, `LinkStart`, `LinkClaim {code, name}`, `DeleteSpace`, `ExportSpace(path)`. Download checks the sha of the bytes. `LinkClaim` makes a new identity and saves its key only on success. `DeviceRemoved` from any call signs out here, keeps local data and says "This computer was removed from your space." The setting `sync_space: Option<bool>` (`None`: never asked). Default device name: "Mac", "Windows computer" or "Linux computer" (never the host name).
The app triggers per ruling 7; after `apply` changed something it reloads the progress engine and the open page's data, only outside play. Silent failures: status only, no toast. A profile switch must never let a running sync write to the other profile's database (the worker is tied to one database: check it).
`ExportSpace`: a `.zip` with `space.json` (all shadow and local records) and `songs/*.mid`. Use a zip crate only if one is already in `Cargo.lock`; otherwise ask.
Tests with a real server in-process, as `community/tests.rs` does: link, sync both ways, songs round trip, removed device.

## Task 6. UI: My space (`scene/community/space.rs`, `space_view.rs`)
Last tab. Follow `Main`, `Limite` and `EcranEntier` and `design/STUDIO_STAGE.md`; kit widgets only. States: not signed in (create account, or link this computer), sync off (card to turn it on), loading, offline (list from the shadow and last known info, actions disabled), empty, normal, full (dialog), error. "Add a song" opens a picker of library songs not in the space, with search, plus "Choose a file…". Play on click; download first when missing. Buying asks once with the cost, then shows the new total. Row menu: "Remove from my space".

## Task 7. UI: settings, linking, first run
Settings > Community: `MY SPACE`, `MY DEVICES` ("Link a device" shows the code with the time left), `MY DATA`, as `Reglages`. First run: "Get your space back" (`NouvelAppareil`) reachable from the welcome step, and from the signed-out My space tab and Settings; accepts a link code or a recovery code. A profile that already has an account must forget it first.

## Task 8. Finish
Docs page `docs/pages/`, `STUDIO_STAGE.md` index, server README, screenshots of My space (dark, light), full dialog, settings, link and restored, at scale 1. Whole-branch review, then the pull request.
