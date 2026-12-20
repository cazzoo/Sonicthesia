#!/usr/bin/env python3
"""Build the transcription model file for community-server.

Usage: convert.py <checkpoint-sha256> <output.rten>

Downloads the checkpoint from Zenodo record 4034264, verifies its sha256 (the value you recorded
after checking the licence), exports ONNX with a fixed input [N, 160000] and a dynamic batch, runs
rten-convert, and prints the sha256 of the .rten file for `model_sha256`.

The checkpoint holds the note model and the pedal model together, so the exported class is
`Note_pedal`. Its weights are loaded strictly (any missing or unexpected key stops the script),
and the graph has 7 outputs in the order neothesia-ai/src/infer.rs reads them.
"""
import hashlib
import json
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

RECORD = "4034264"
FILE_NAME = "CRNN_note_F1=0.9677_pedal_F1=0.9186.pth"
SEGMENT_SAMPLES = 160000
# Torch flattens the model's output dict in insertion order: the note model's four, then the
# pedal model's three. neothesia-ai reads them by this position.
OUTPUT_NAMES = [
    "reg_onset",
    "reg_offset",
    "frame",
    "velocity",
    "reg_pedal_onset",
    "reg_pedal_offset",
    "pedal_frame",
]


def sha256_of(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def download(dest):
    with urllib.request.urlopen(f"https://zenodo.org/api/records/{RECORD}") as r:
        record = json.load(r)
    entries = {f["key"]: f for f in record["files"]}
    entry = entries.get(FILE_NAME)
    if entry is None:
        sys.exit(f"record {RECORD} has no file named {FILE_NAME}")
    with urllib.request.urlopen(entry["links"]["self"]) as r, open(dest, "wb") as out:
        while True:
            block = r.read(1 << 20)
            if not block:
                break
            out.write(block)


def main():
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    expected, out_path = sys.argv[1].lower(), Path(sys.argv[2])
    work = Path(tempfile.mkdtemp(prefix="convert-model-"))
    ckpt = work / "checkpoint.pth"
    download(ckpt)
    got = sha256_of(ckpt)
    if got != expected:
        sys.exit(f"checkpoint sha256 {got} does not match the expected {expected}")

    import torch
    from piano_transcription_inference.models import Note_pedal

    model = Note_pedal(frames_per_second=100, classes_num=88)
    state = torch.load(ckpt, map_location="cpu")
    # strict: random weights from a silently unmatched checkpoint must never be exported
    model.load_state_dict(state["model"], strict=True)
    model.eval()

    onnx_path = work / "model.onnx"
    dummy = torch.zeros(1, SEGMENT_SAMPLES)
    torch.onnx.export(
        model,
        dummy,
        str(onnx_path),
        input_names=["audio"],
        output_names=OUTPUT_NAMES,
        dynamic_axes={"audio": {0: "batch"}},
        opset_version=17,
    )

    import onnx

    got_outputs = [o.name for o in onnx.load(str(onnx_path)).graph.output]
    if got_outputs != OUTPUT_NAMES:
        sys.exit(f"exported outputs {got_outputs} are not the expected {OUTPUT_NAMES}")

    subprocess.run(["rten-convert", str(onnx_path), str(out_path)], check=True)
    print("model_sha256 =", sha256_of(out_path))


if __name__ == "__main__":
    main()
