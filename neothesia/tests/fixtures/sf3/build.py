#!/usr/bin/env python3
"""Builds test_piano.sf3: one preset (bank 0, program 0), one Ogg Vorbis sample.

Usage: python3 build.py   (reads sample.ogg, writes test_piano.sf3 next to it)

sample.ogg was made with:
  ffmpeg -f lavfi -i "sine=frequency=440:sample_rate=22050:duration=0.1" \
         -ac 2 -c:a vorbis -strict -2 -f ogg sample.ogg
"""
import struct
from pathlib import Path

here = Path(__file__).parent


def chunk(tag: bytes, body: bytes) -> bytes:
    if len(body) % 2:
        body += b"\0"
    return tag + struct.pack("<I", len(body)) + body


def list_chunk(kind: bytes, *parts: bytes) -> bytes:
    return chunk(b"LIST", kind + b"".join(parts))


def name(s: str) -> bytes:
    return s.encode().ljust(20, b"\0")


ogg = (here / "sample.ogg").read_bytes()
ogg_len = len(ogg)  # the sample ends here; the chunk padding must not count

info = list_chunk(
    b"INFO",
    chunk(b"ifil", struct.pack("<HH", 3, 0)),
    chunk(b"isng", b"EMU8000\0"),
    chunk(b"INAM", b"Test Piano\0\0"),
)
sdta = list_chunk(b"sdta", chunk(b"smpl", ogg))

phdr = struct.pack("<20sHHHIII", name("Test Piano").rstrip(b"\0"), 0, 0, 0, 0, 0, 0)
phdr += struct.pack("<20sHHHIII", b"EOP", 0, 0, 1, 0, 0, 0)
pbag = struct.pack("<HH", 0, 0) + struct.pack("<HH", 1, 0)
pmod = b"\0" * 10
pgen = struct.pack("<HH", 41, 0) + struct.pack("<HH", 0, 0)  # instrument 0
inst = struct.pack("<20sH", b"Test Piano", 0) + struct.pack("<20sH", b"EOI", 1)
ibag = struct.pack("<HH", 0, 0) + struct.pack("<HH", 1, 0)
imod = b"\0" * 10
igen = struct.pack("<HH", 53, 0) + struct.pack("<HH", 0, 0)  # sample 0
VORBIS_MONO = 0x11
shdr = struct.pack(
    "<20sIIIIIBbHH", b"Sine", 0, ogg_len, 0, 0, 22050, 69, 0, 0, VORBIS_MONO
)
shdr += struct.pack("<20sIIIIIBbHH", b"EOS", 0, 0, 0, 0, 0, 0, 0, 0, 0)

pdta = list_chunk(
    b"pdta",
    chunk(b"phdr", phdr),
    chunk(b"pbag", pbag),
    chunk(b"pmod", pmod),
    chunk(b"pgen", pgen),
    chunk(b"inst", inst),
    chunk(b"ibag", ibag),
    chunk(b"imod", imod),
    chunk(b"igen", igen),
    chunk(b"shdr", shdr),
)

body = b"sfbk" + info + sdta + pdta
(here / "test_piano.sf3").write_bytes(b"RIFF" + struct.pack("<I", len(body)) + body)
