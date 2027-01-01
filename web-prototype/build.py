#!/usr/bin/env python3
"""Builds the browser prototype as one self-contained HTML file."""

import argparse
import base64
import gzip
import os
import subprocess
import tempfile
from pathlib import Path

CRATE = Path(__file__).resolve().parent
ROOT = CRATE.parent


def cargo(*args):
    subprocess.run([os.environ.get("CARGO", "cargo"), *args], cwd=ROOT, check=True)


def target_dir():
    return Path(os.environ.get("CARGO_TARGET_DIR") or ROOT / "target").resolve()


def leb128(data, i):
    value = shift = 0
    while True:
        byte = data[i]
        i += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, i


def import_count(wasm):
    assert wasm[:4] == b"\0asm", "not a wasm module"
    i = 8
    while i < len(wasm):
        section = wasm[i]
        size, i = leb128(wasm, i + 1)
        if section == 2:
            return leb128(wasm, i)[0]
        i += size
    return 0


def b64(data):
    return base64.b64encode(data).decode("ascii")


def inline(text, closing_tag):
    """Makes `text` unable to end the element it is inlined in."""
    return text.replace("</" + closing_tag, "<\\/" + closing_tag)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--out", required=True, type=Path, help="HTML file to write")
    out = parser.parse_args().out.resolve()

    cargo("build", "--release", "--target", "wasm32-unknown-unknown", "-p", "web-prototype")
    wasm = (target_dir() / "wasm32-unknown-unknown/release/web_prototype.wasm").read_bytes()
    imports = import_count(wasm)
    if imports:
        raise SystemExit(f"the wasm module has {imports} imports, it must have none")

    with tempfile.TemporaryDirectory() as tmp:
        song_path = Path(tmp) / "song.mid"
        cargo("run", "--release", "-p", "web-prototype", "--example", "write_song", "--", str(song_path))
        song = song_path.read_bytes()

    web = CRATE / "web"
    read = lambda name: (web / name).read_text(encoding="utf-8")
    parts = {
        "STYLE": inline(read("style.css"), "style"),
        "WASM": b64(wasm),
        "BANK": b64(gzip.compress((ROOT / "default.sf2").read_bytes(), 9, mtime=0)),
        "SONG": b64(song),
        "WORKLET": b64((web / "worklet.js").read_bytes()),
        "SCRIPT": inline(read("main.js"), "script"),
    }
    # Split the template first, so that inserted content is never searched for markers.
    page = []
    rest = read("index.html")
    for name, content in parts.items():
        before, rest = rest.split(f"<!--{name}-->", 1)
        page += [before, content]
    page.append(rest)

    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(page), encoding="utf-8")
    print(f"{out}: {out.stat().st_size} bytes (wasm {len(wasm)} bytes, no imports)")


if __name__ == "__main__":
    main()
