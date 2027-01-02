![Neothesia Baner](https://github.com/user-attachments/assets/383438e5-80cd-49d2-af30-85afe5d79c6b)


# Neothesia

Neothesia is a cross-platform MIDI visualizer build in Rust.
It helps people to quickly learn how to play piano.
It takes music notes from a MIDI file as an input and displays them as colorful falling blocks on a virtual piano.

Opensource Synthesia was abandoned in favour of [closed source commercial project](https://www.synthesiagame.com/)  
The goal of this project is to bring Opensource Synthesia back to life, and make it look and work as good (or even better) than commercial Synthesia.

If you have any questions, feel free to join my Discord

[<img alt="Discord" src="https://img.shields.io/discord/273176778946641920?logo=discord&style=for-the-badge&color=%23a051ee">](https://discord.gg/sgeZuVA)

## Screenshots

![image](https://github.com/PolyMeilex/Neothesia/assets/20758186/65483bab-0b74-4fd4-90b1-fdd00508b676)

[![Video](https://github.com/PolyMeilex/Neothesia/assets/20758186/dc564433-aade-4430-b137-5f90000ae9e0)](https://youtu.be/ReE9nVuMCSE)

|![settings](https://github.com/PolyMeilex/Neothesia/assets/20758186/e38642e2-6118-4931-9964-a1df27a36db9)|![track selection](https://github.com/PolyMeilex/Neothesia/assets/20758186/2309d970-0234-45ff-a9f4-105ff08514af)|
|--|--|

[Video](https://youtu.be/ReE9nVuMCSE)

## Download

<a href="https://flathub.org/apps/details/com.github.polymeilex.neothesia"><img width="240" alt="Download on Flathub" src="https://flathub.org/assets/badges/flathub-badge-en.png"/></a>

Arch Linux (**Unofficial AUR** built from source, maintained by @zayn7lie): <https://aur.archlinux.org/packages/neothesia>

All binary releases:
[https://github.com/PolyMeilex/Neothesia/releases](https://github.com/PolyMeilex/Neothesia/releases)

## FAQ

- [FAQ](https://polymeilex.github.io/Neothesia/pages/installation.html)
- [Video encoding](https://polymeilex.github.io/Neothesia/pages/video-encoding.html)

## Build

The game renders with macroquad; build with `cargo build`. On Linux, install the build deps first: `libasound2-dev libudev-dev pkg-config libx11-dev libxi-dev libgl1-mesa-dev`.

## In a browser

The same game also builds for the browser (work in progress: no microphone there yet).

```sh
rustup target add wasm32-unknown-unknown
cargo web            # build, then serve on http://localhost:8080
```

`cargo web --community` serves it through a community server on this computer instead, to try accounts, sharing and sync. `--build` only builds, into `target/web/`; `--debug` builds faster; `--port N` serves elsewhere. The first build installs the matching `wasm-bindgen` into `target/web-tools`. With `wasm-opt` on the `PATH` the download gets smaller. Any static host works for `target/web/`, over HTTPS. With the page served, `node web/tests/smoke.js http://localhost:8080` runs the browser smoke test (needs Playwright). With `cargo web --community`, `node web/tests/community.js http://localhost:8080` checks the community features too (it writes test accounts: use a server of your own).

In the browser there are no folders to scan: **Add songs** (or dropping files on the page) copies MIDI files into the browser's own storage, and a song's menu removes it again, keeping its progress. Sound banks (`.sf2`, `.sf3`) are added the same way, and saved files arrive as downloads. Clearing the site's data in the browser removes everything.

In the browser, sound starts with the first click or key. MIDI keyboards work in Chrome, Edge and Firefox on a computer and in Chrome on Android, after you allow MIDI. Both need HTTPS or `localhost`.

Community features work in the browser when the page comes from a community server, which can serve it: see [the server's docs](community-server/README.md#the-browser-version-of-the-game). The browser keeps your account key as the desktop app keeps its key file; clearing the site's data loses it, so keep your recovery code.

## Try a pull request

Launch the build of any open pull request or branch with one command. You need a clone of this repository, Rust, and the [GitHub CLI](https://cli.github.com) signed in (`gh auth login`). On Linux you also need `unzip`.

```sh
cargo try            # list open pull requests, then pick one
cargo try 70         # launch pull request 70
cargo try master     # launch a branch
```

- `--build` compiles on your machine instead of downloading the CI build. macOS always does this.
- `--reset` wipes that version's test data before launching.

Each version has its own data under `target/try/`, so songs and profiles from your normal install don't appear there. `cargo clean` removes these copies and their data.

## Thanks to

- [WGPU](https://wgpu.rs/)
- [Linthesia](https://github.com/linthesia/linthesia)
- [Synthesia](https://github.com/johndpope/pianogame)
