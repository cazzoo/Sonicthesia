# Community server

Self-hostable server for sharing songs (MIDI), courses, kids packs (games and courses for a
child) and light plug-ins with the Neothesia community page. It also keeps each player's
personal space, so they find their songs and progress again on another computer (see "Privacy").
It stores metadata in SQLite and files on disk. No email, names or raw IP addresses are stored
or logged; the IP is only used as a salted hash, with a salt that is random per day and kept in
memory.

## Run

From the repository root:

```sh
cargo run --release -p community-server -- --config community.toml serve
```

or with Docker (build from the repository root):

```sh
docker build -f community-server/Dockerfile -t community-server .
docker run -p 127.0.0.1:8080:8080 -v community-data:/data community-server
```

The server itself speaks plain HTTP and listens on `127.0.0.1:8080` unless told otherwise (the
Docker image listens on every interface of its container, so publish the port on `127.0.0.1` as
above). The game only talks `https` to a server that is not on its own computer.

Put it behind a reverse proxy that terminates TLS, and set `real_ip_header` so account and
download limits see the player and not the proxy. Set it only when a proxy you control is in front:
with `x-forwarded-for` the server uses the rightmost entry, the one your proxy appended (proxies
add the peer address to whatever the client sent, so earlier entries are client-chosen). With two
chained proxies, use a header the last proxy overwrites, such as `x-real-ip`. Without a proxy,
leave it unset: otherwise any client can choose its own address. Behind a proxy it must be set:
without it every player shares the proxy's address and its `requests_per_ip_per_min`.

A minimal [Caddy](https://caddyserver.com) setup, which gets the certificate by itself:

```
community.example.org {
    reverse_proxy 127.0.0.1:8080
}
```

with `real_ip_header = "x-forwarded-for"` in `community.toml`.

SIGTERM and Ctrl-C stop the server; open requests get 10 seconds to finish.

## The browser version of the game

The server can also serve the game as a web page, on the same address as the API. Build the
page, then point `web_root` (or `COMMUNITY_WEB_ROOT`) at it:

```sh
cargo web --build     # writes target/web/
```

```toml
web_root = "target/web"
```

or build the Docker image with the page in it:

```sh
docker build -f community-server/Dockerfile --build-arg WEB=page -t community-server .
```

**HTTPS is required.** A browser only gives a page sound, MIDI keyboards and the microphone in a
secure context: `https`, or `http://localhost` on the computer that runs the server. A page opened
as `http://192.168.1.10:8080` has no sound, no MIDI and no community features. Put the server
behind a reverse proxy that terminates TLS, as above; the same Caddy setup serves the page and
the API, and `real_ip_header = "x-forwarded-for"` applies as before:

```
game.example.org {
    reverse_proxy 127.0.0.1:8080
}
```

Serve it at the root of its own host name, not under a path. The page talks to the server that
gave it and to no other: its Content-Security-Policy says so, and the API allows no other site
(no CORS headers). The server sends the security headers itself (`web/headers.txt`); a proxy
should not add a second `Content-Security-Policy`.

The files are read into memory at start (restart the server after rebuilding the page). Names
that hold a hash of their content are cached for good, `index.html` is asked for each time, and
the `.gz` copies the build makes are sent to browsers that take them. Requests for the page do
not count against `requests_per_ip_per_min`; requests to `/v1` do.

Everything a player does in the browser is kept in that browser (IndexedDB), including the key
that signs their requests, which is stored as the desktop app's key file is: readable by whoever
has the browser profile, and by any script the page's own origin runs. Clearing the site's data
loses it, so players should keep their recovery code. To try it all on this computer:
`cargo web --community`.

## Configuration

A TOML file (`--config`, default `community.toml`; a missing file means defaults). See
`community.example.toml`. These environment variables override it:

- `COMMUNITY_BIND` address to listen on (default `127.0.0.1:8080`), for example `0.0.0.0:8080`
- `COMMUNITY_DATA_DIR` where `community.db` and `files/` live
- `COMMUNITY_TAKEDOWN_CONTACT` text shown to rights holders (`GET /v1/info`)
- `COMMUNITY_WEB_ROOT` folder of the browser version to serve (see above; empty: none)
- `PADDLE_API_KEY` Paddle API key (secret; env only, never written to files or logged)
- `PADDLE_WEBHOOK_SECRET` Paddle notification secret (secret; env only)

### Minute credits and Paddle

Players buy minutes of transcription. Keys in the TOML file: `free_minutes` (default 3, granted
once per account at its first `GET /v1/credits`), `paddle_env` (`sandbox`, the default, or `live`)
and one `[[packs]]` table per pack (`id`, `minutes`, `paddle_price_id`, `price_label`). The
server stores no payment or personal data: the Paddle transaction only carries the player key
and the pack id. In Paddle, point the notification destination at `POST /v1/paddle/webhook` and
subscribe to `transaction.completed` and `adjustment.created`/`adjustment.updated`. A purchase
is credited once per transaction, and only if our own `POST /v1/credits/checkout` created that
transaction (its id is stored with the player and pack) and the paid item is that pack's
`paddle_price_id`; anything else is ignored, so a payment made through Paddle some other way is
never credited (grant those by hand with the admin command). An approved refund takes back
`ceil(credited x refunded amount / amount paid)` of the minutes, a chargeback takes the rest, once
per adjustment and never more than the purchase gave in total (a balance may still go negative if
the minutes were already used, which only blocks new jobs). Reversed chargebacks are not
handled; grant the minutes back by hand.

`[limits]` holds the size, time and rate limits (600 requests per address per minute on every
route but the payment webhook, 30 s for a request body and 400 s for audio, at most 8 audio uploads and 32 sync pushes held at once of which one address may be sending 2 and 4, MIDI 2 MB, course 256 KB, kids pack 16 KiB (fixed by the format), light plug-in 64 KiB, 20 uploads per key per day,
60 signed requests per key per minute, 5 accounts per address per day, 3 copyright takedowns
block uploads, 20 reports per account per day). Only a created account counts against the
per-address account limit, so mistyped or taken nicknames do not use it up. Reports (and uploads)
need an existing, non-banned account. The download counter counts each address once per day. The
upload and account counters and the replay cache are in memory and reset on restart. A generated
lesson may expand to at most 4000 notes.

### The personal space

`[space]` keys: `free_places` (default 20) is the number of places every account has,
`pack_places` (default 10) the places added by one purchase, kept for good, and
`place_cost_minutes` (default 1) the minutes of credit one place costs. Only a song that is not
in the catalogue takes a place. When a withdrawn catalogue song puts an account over its limit,
nothing is removed; only adding is refused. An account may change its songs 200 times a day and
keep at most 1000 of them.

### Transcription

`POST /v1/transcriptions` (signed, body = 16 kHz mono 16-bit WAV, at most 10 minutes and 20 MB; this
route alone accepts a 21 MB body) queues a job and reserves its cost: ceil(minutes), at least 1,
worked out by the server from the audio. It answers `{ id, cost_minutes, position }`. An optional
`X-Upload-Id` header (letters, digits, `-`, at most 64) makes it safe to repeat: the same player
and id within 24 hours gets the first job back and is charged once, so a client that lost the
answer can send again.
`GET /v1/transcriptions/{id}` gives `queued`, `running`, `done` (with the notes) or `failed`;
`DELETE` cancels a queued job. A failed or cancelled job is refunded and its audio deleted; the
audio is deleted when any job ends, results after 24 hours. Jobs left over from a stop are failed
and refunded at the next start; audio files without a job are deleted at start.

Keys: `model_path` and `model_sha256` (the model is used only if the file's sha256 matches;
otherwise transcription is unavailable and everything else runs), `transcribe_workers` (default 1,
one model run at a time per worker) and `queue_max` (default 20 waiting jobs; more get `busy`).
A build without the default `ai` feature never has a model.

## AI transcription

Launch prerequisites:

1. Confirm the licence of the checkpoint (Zenodo record 4034264) allows a paid service. Do this
   before converting or shipping anything.
2. Build the model with `tools/convert-model/` (see its README). It prints the sha256 of the
   `.rten` file.
3. Set `model_path` and `model_sha256` in the config. The server checks the hash before loading;
   a missing file, a mismatch or a load error logs "AI transcription unavailable: <reason>" and the
   rest of the server runs normally (`transcription_available` is false in `GET /v1/credits`).
4. If `rten-convert` cannot convert the model, the fallback is the `ort` runtime (a follow-up, not
   built).

Test locally without Paddle by giving yourself minutes: `community-server admin credits-grant ...`.

## Paddle setup

1. Create a Paddle account (start in the sandbox; `paddle_env = "sandbox"`).
2. Create one product and price per minute pack and put each price id in a `[[packs]]` table.
3. Set the default payment link, or approve the domain, in Paddle's checkout settings. Only
   checkouts started by the game (through this server) are credited.
4. Add a notification destination: URL `https://<your host>/v1/paddle/webhook`, events
   `transaction.completed`, `adjustment.created` and `adjustment.updated`.
5. Export `PADDLE_API_KEY` and `PADDLE_WEBHOOK_SECRET` in the server's environment. They are never
   read from files or logged.

## Admin commands

They work on the same data dir as the server and can run while it is up
(in Docker: `docker exec <container> community-server admin ...`).

```sh
community-server admin reports                      # open reports
community-server admin hide song <id>               # reversible
community-server admin unhide song <id>
community-server admin takedown song <id> --reason copyright --note "claim 123"
community-server admin takedown course alice/scales --reason offensive
community-server admin takedown kids-pack alice/<pack id> --reason offensive
community-server admin takedown light-plugin alice/my-keys --reason other
community-server admin ban <nickname>
community-server admin unban <nickname>            # also lifts an upload block
community-server admin scores <nickname>            # a player's stored best scores
community-server admin scores-remove <nickname> [--song <id>]
community-server admin credits <nickname>            # minute balance
community-server admin credits-grant <nickname> <minutes> [--note "support"]   # negative removes
```

`scores-remove` deletes the stored scores, all of them or one song's. Banned players and deleted
accounts are already hidden from boards, the feed, search and profiles, so removal is only for
cleaning up a bad score.

`takedown` keeps the record (id, hash, title, uploader, times, reason, note) but deletes the file
and closes the item's reports. The file's hash is struck, so the same file is refused when
uploaded again, alone or inside a course. A third copyright takedown for one uploader blocks
their uploads.

## API

Everything is under `/v1`. Writes are signed (headers `X-Key`, `X-Time`, `X-Sig`; see the
`community-proto` crate). Errors are `{ "code": ..., "message": ... }`.

Songs, courses, kids packs and light plug-ins (`songs`, `courses`, `kids-packs`,
`light-plugins`):

- `GET /v1/{kind}?q=&sort=new|popular&page=`: 20 items a page. Kids packs also take
  `kind=game|course` and `age=3|4|5|6`; any other value is a 400.
- `POST /v1/{kind}` (signed, multipart `meta` and `file`): share. The owner of a course, kids
  pack or light plug-in shares its id again to update it, which raises the version.
- `GET|DELETE /v1/songs/{sha256}`, `GET /v1/songs/{sha256}/file`; the other kinds use
  `/v1/{kind}/{nickname}/{id}` and `.../file`. Only the owner may delete.
- `POST /v1/reports` (signed): kind `song`, `course`, `kids_pack` or `light_plugin`.

A kids pack is checked before it is accepted (size, format and rules). Its title, subtitle
("Game" or "Course, 5 stones") and tags (`game` or `course`, `age-N`, `pic-<picture>`) are taken
from the file; what the sender writes in `meta` is ignored except `rights_confirmed`. A pack file
that is already live under another account gets `already_shared`.

A light plug-in is checked before it is accepted: size, format, and one run of its blocks or
script in a sandbox (so a script that never ends is refused). Its title, keyboard name (shown as
the subtitle, and searchable) and `code`/`blocks` tag are taken from the file; what the sender
writes in `meta` is ignored except `rights_confirmed`.

Leaderboards and friends:

- `POST /v1/scores` (signed): submit a run; only the best score per player and song is kept.
  At most 30 per key per hour. Implausible scores get `invalid_score`.
- `GET /v1/scores/{song_id}?scope=all|following`: top 10 and, when signed, the caller's entry.
  `following` needs a signature.
- `PUT /v1/players/me/stats` (signed): level and streaks.
- `POST|DELETE /v1/follows/{nickname}` (signed), `GET /v1/follows` (signed): one-way follows,
  at most 500 per player.
- `GET /v1/players?q=`: up to 20 matches, prefix matches first. `GET /v1/players/{nickname}`:
  profile with the five best scores.
- `GET /v1/feed` (signed): followed players' best scores from the last 14 days, newest first.

Linked computers and the personal space (all signed):

- `POST /v1/link/start`: a code (`XXXX-XXXX`, 10 minutes, one use) to link another computer.
  `POST /v1/link/claim` `{code, name}`, signed with the new computer's key, returns the account.
  At most 10 wrong codes an hour per address and 100 overall.
- Recovery code: a key pair of its own, made by the game. `POST /v1/accounts` takes its public
  half as `recovery_key` and answers with the one the account has; no other route names it. It is
  never an account or a computer.
  `POST /v1/link/recover` `{device_key, name}`, signed with the recovery key, links a computer,
  with no limit on the number of computers.
  `PUT /v1/space/recovery` `{recovery_key}`, signed by a linked computer, replaces the code. The
  replaced one still works for 30 days; an older one still within its 30 days is kept instead of
  the one being replaced. Using the old code makes it the current one and cancels the newer one.
- `GET /v1/space/devices`, `PUT /v1/space/devices/me` `{name}`,
  `DELETE /v1/space/devices/{key}` (not the calling computer). At most 10 linked by code. A removed
  computer's key is refused everywhere (`device_removed`).
- `GET /v1/space`: songs, places and credit balance.
- `POST /v1/space/songs` (multipart `meta` `{title, subtitle}` and `file`): keep a song.
  `PUT /v1/space/songs/{sha256}` `{title, subtitle}` keeps a catalogue song without uploading it.
  `GET /v1/space/songs/{sha256}/file` (owner only), `DELETE /v1/space/songs/{sha256}`.
- `POST /v1/space/places` `{request_id}`: buy a pack of places with credits; the same
  `request_id` is charged once.
- `POST /v1/sync` `{since, epoch, push}`: exchange progress records. A push is taken only when
  its `base_rev` is the record's current revision; otherwise the current record comes back in
  `conflicts` (revision 0: the server has none). Once the bodies in `conflicts` reach 2 MiB, the
  remaining records are in neither list and not written: push them again. `changes` lists the records after `since`, a
  page at a time (`more`). `epoch` is the one of the last answer (none only with `since` 0); after
  `DELETE /v1/space` the old one is refused (`space_reset`), so no computer uploads everything
  again by itself. At most 500 records and 2 MiB per push, 256 KiB per record, 100,000 records
  and 64 MiB per account.
- `DELETE /v1/space`: delete the songs and records.

Rank is 1 plus the number of players with a strictly higher score; ties share a rank, earliest
first. Scores carry no title; song titles shown come from live shared songs only.

## Privacy

Besides the account (nickname, public key and the public half of the recovery code) and what the
player shares, the server keeps the
personal space of players who use it:

- the linked computers: their public key, the name the player sees, and when each was added and
  last seen;
- the songs the player added: the MIDI file, its title and subtitle;
- progress records: scores, recent performances, experience, streaks, achievements, lesson
  progress, hand assignments and a few display preferences. Their content is not read by the
  server;
- places bought.

Songs and records are sent to their owner only. They are not end-to-end encrypted: whoever
operates the server can technically read them, in the database and in the files folder. Say so to
your players.

How it is deleted:

- `DELETE /v1/space` ("delete my online space") removes the songs and records. The account,
  credits, bought places and linked computers stay.
- Deleting the account (`DELETE /v1/accounts/me`) also removes the linked computers, link codes,
  sync state and recovery keys.
- A file is removed from disk once no catalogue item and no other space uses it. A takedown
  removes it from every space.

Copies in your backups are yours to expire.

## Pointing the game at a server

The game has no address setting. In a browser it uses the server that served the page, when
that is a community server (see "The browser version of the game").

- Development: start this server, then run the game with `--community-local`
  (`cargo run --release -- --community-local`); it uses `http://localhost:8080`.
- Release: build the game with the address built in:
  `SONICTHESIA_COMMUNITY_URL=https://community.example.org cargo build --release`.
  A build without it has no community features.
