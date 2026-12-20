# convert-model

Builds the `.rten` transcription model used by `community-server`.

This script has not been run: it was written without network access, a model or a Python
environment with these packages. Expect to adjust it (the opset, the exact `rten-convert`
options) the first time you run it. It exports the `Note_pedal` model (the checkpoint holds the
note and pedal models together), loads the weights strictly so a mismatch stops the script, and
names 7 outputs in the order `neothesia-ai/src/infer.rs` reads them (reg onset, reg offset, frame,
velocity, pedal onset, pedal offset, pedal frame). The script checks those names before converting.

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

## Check the result

After converting, run one short piano clip you know through `neothesia-ai` (or a server with
this model and one upload) and check that the notes are the ones you hear. Only then publish the
`.rten` sha256. A model that loads but gives garbage would otherwise charge players for nothing.

If `rten-convert` fails on the model, the fallback is the `ort` runtime (a follow-up, not built).
