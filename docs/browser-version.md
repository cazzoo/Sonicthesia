# Browser version

Sonicthesia also runs as a web page, from the same code as the desktop app. There is no server-side game: the page does everything, and a community server is only needed for accounts, sharing and sync.

## Run it

```sh
rustup target add wasm32-unknown-unknown
cargo web                # build into target/web/ and serve on http://localhost:8080
```

| Option | What it does |
| --- | --- |
| `--build` | Only build, into `target/web/`. |
| `--debug` | Builds faster, runs slower. |
| `--port N` | Serve on another port. |
| `--community` | Serve through a community server on this computer, to try accounts, sharing and sync. |

The first build installs the matching `wasm-bindgen` into `target/web-tools`. With `wasm-opt` on the `PATH` the download gets smaller.

The build compiles SQLite, which is C, for wasm. On macOS Apple's clang cannot do that: `brew install llvm`, and `cargo web` finds it. To use another compiler, set `CC_wasm32_unknown_unknown` and `AR_wasm32_unknown_unknown` to its `clang` and `llvm-ar`.

To try a pull request without building anything, see `cargo try <number> --web` in the [README](../README.md#try-a-pull-request).

## Host it

`target/web/` (also the `web` artifact of a CI run, and `sonicthesia-web.zip` of a release) is a folder of static files that any web server can serve.

- Serve it over **HTTPS**. Browsers give sound, MIDI and the microphone only to `https://` or `localhost` pages.
- Send the headers of [`web/headers.txt`](../web/headers.txt), which the folder carries too.
- `index.html`, `sw.js`, the manifest and the icons keep their names: send them with `Cache-Control: no-cache`. The files under `app-*/` and `assets/` change names with their content and can be cached for good.
- Each `.gz` file is the compressed copy of its neighbour.
- A community server can serve the page itself, which is what makes the community features work: see [its docs](../community-server/README.md#the-browser-version-of-the-game).

After the first visit the page also starts without a network, and it can be installed as an app. A new version is used after a reload.

## What is different

- **MIDI keyboards** work in Chrome, Edge and Firefox on a computer, and Chrome on Android, after you allow MIDI. Safari has no Web MIDI.
- **Microphone**: turn it on in Settings, Devices, and allow it when asked. The list of microphones has names only once allowed. While the page is hidden it does not listen.
- **Sound** starts with the first click or key. Bluetooth headphones and speakers add a delay that is easy to hear; wired ones are better.
- **Your data stays in this browser**, for this address: another browser, port or site sees none of it. Clearing the site's data removes it all, including a community account's key, so keep your recovery code. A private window keeps nothing.
- **One tab** at a time.
- **No folders**: **Add songs** (or dropping files on the page) copies MIDI files into the browser's storage, and a song's menu removes it again, keeping its progress. Sound banks (`.sf2`, `.sf3`) are added the same way. Saved files arrive as downloads.
- There is no choice of audio output: the system's default is used.

## Tests

They need [Playwright](https://playwright.dev) and its Chromium (`npx playwright install chromium`), and Node 22.

```sh
node web/tests/smoke.js http://localhost:8080      # with `cargo web`
node web/tests/mic.js http://localhost:8080        # with `cargo web`
node web/tests/community.js http://localhost:8080  # with `cargo web --community`
```

`community.js` creates accounts on that server: use one of your own, with fresh data (`COMMUNITY_DATA_DIR=/tmp/community-test`).
