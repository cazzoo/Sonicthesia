# convert-model

Builds the `.rten` transcription model used by `community-server`.

This script has not been run: it was written without network access, a model or a Python
environment with these packages. Expect to adjust it (the checkpoint file name, the output names
and the opset) the first time you run it.

## Before you start

1. Confirm that the licence of the checkpoint (Zenodo record 4034264) allows a paid service.
2. Download it once, check the licence, and record its sha256.

## Run

    pip install -r requirements.txt
    python convert.py <checkpoint-sha256> models/piano.rten

The script downloads the checkpoint, refuses it if the sha256 differs, loads the reference model
from `piano_transcription_inference`, exports ONNX with a fixed input of `[N, 160000]` (dynamic
batch), runs `rten-convert` and prints the `.rten` sha256. Put that value in `model_sha256` and the
file path in `model_path` in the server config.

If `rten-convert` fails on the model, the fallback is the `ort` runtime (a follow-up, not built).
