# Paid AI transcription (step 7b): design

## Why

Turn real piano audio (a recording of an acoustic piano, a performance, an imported track) into
notes the player can fix in the 7a editor, save, play and share. It is the paid feature that funds
running the service. Decisions from the user: runs on the community server (not the player's
computer); paid with credits bought through a hosted checkout, using the provider that is simplest
for players; "record, then transcribe" (not real time).

## Goals

- Create page → **Transcribe audio**: record from the microphone or import an audio file (MP3, WAV,
  FLAC, OGG), up to 10 minutes; see the cost and balance; Transcribe; the result opens in the
  editor.
- Credits in minutes, bought as packs through **Paddle** hosted checkout in the player's browser;
  a free allowance per new account.
- Server transcription queue using the existing `neothesia-ai` code and the Kong et al.
  high-resolution piano model (with pedal).
- The operator sets prices, packs and the free allowance in the server config.

## Non-goals

Real-time transcription, instruments other than piano, keeping audio, subscriptions, in-game
payment forms, refunds through the game (refunds happen in Paddle and are reflected
automatically), transcribing on the player's computer.

## Anti-goals

- **No card or payment data** ever passes through the game or our server: Paddle's page collects
  it; the server only receives Paddle's signed notices (organisation rule: no PCI data).
- **No personal data**: no email or name stored on our side; Paddle collects what it needs as
  merchant of record. The link between a payment and a player is only the player's public key in
  Paddle's `custom_data`.
- **Audio is never kept**: deleted as soon as the job ends (success, failure or cancel).
- **Never charge for nothing**: a failed or cancelled job gives the minutes back.
- Never block the game: uploads, polling and checkout run on the community worker.

## Approaches

Picked: **server-side job queue + Paddle Billing**. Considered: Stripe Checkout (simplest API, but
the operator becomes responsible for sales tax/VAT everywhere; Paddle is merchant of record and
offers cards, PayPal, Apple Pay, Google Pay without a player account); Lemon Squeezy (also merchant
of record, smaller and now part of Stripe; less certain long-term). Running on the player's
computer was rejected by the user (payment not enforceable).

## Model

- Kong et al., "High-resolution Piano Transcription with Pedals by Regressing Onset and Offset
  Times" (ByteDance), checkpoint on Zenodo (record 4034264, ~172 MB); code Apache-2.0. The checkpoint
  licence must be confirmed by the operator before charging (Zenodo was unreachable from the build
  environment); the README states this as a launch prerequisite.
- A one-off conversion tool `tools/convert-model/` (Python, run by the operator with network
  access): downloads the checkpoint, verifies its sha256, exports ONNX via the reference
  `piano_transcription_inference` model definition, converts to `.rten` with `rten-convert`, and
  prints the output's sha256. The server config points at the `.rten` file and its expected sha256;
  the server refuses to start transcription with a mismatching file (transcription is then
  "unavailable"; the rest of the server runs).
- `neothesia-ai` becomes a library + the existing CLI: `pub fn transcribe(model: &Model, samples_16k:
  &[f32]) -> Result<Vec<TranscribedNote>>` with `TranscribedNote { pitch, start_secs, end_secs,
  velocity }`, plus `pub fn decode_to_16k_mono(bytes: &[u8], hint: Option<&str>) -> Result<Vec<f32>>`
  (the existing symphonia path). Velocity: use the model's velocity output (currently ignored),
  pedal ignored for now (sustain is not part of the 7a editor).

## Audio upload

- The game decodes/records locally and always uploads **16 kHz mono 16-bit WAV** (10 min ≈ 19 MB).
  Imported files are decoded in the game with `decode_to_16k_mono`; microphone recording captures
  raw samples from the existing capture (a raw-sample tap next to the note detector) and resamples.
- Cost = duration rounded up to whole minutes (minimum 1). The server recomputes the duration from
  the WAV header and data size; it never trusts the client's number.
- Limits: ≤ 10 min, ≤ 20 MB, silence-only audio (peak below −50 dBFS) refused before charging with
  `no_audio`.

## Server

- Config additions: `model_path`, `model_sha256`, `transcribe_workers` (default 1), `queue_max`
  (default 20), `free_minutes` (default 3), `paddle_env` (`sandbox`|`live`), `paddle_api_key`
  and `paddle_webhook_secret` (from env vars `PADDLE_API_KEY`, `PADDLE_WEBHOOK_SECRET`; never in
  files or logs), `packs: [{ id, minutes, paddle_price_id, price_label }]`.
- **Credits ledger** table `credit_ledger(id, player_key, delta_secs, reason (free|purchase|job|
  refund|admin|chargeback), ref, created_at)`; balance = sum. The free allowance is granted once per
  key, at the first balance request. A negative balance (chargeback) blocks new jobs.
- `GET /v1/credits` (signed) → `{ balance_secs, packs: [{id, minutes, price_label}],
  transcription_available }`.
- `POST /v1/credits/checkout` (signed) `{ pack_id }` → creates a Paddle transaction through the
  Paddle API with the pack's price and `custom_data: { player_key, pack_id }`, returns
  `{ checkout_url }`.
- `POST /v1/paddle/webhook` (Paddle → server): verifies the `Paddle-Signature` header (HMAC-SHA256
  of `ts:body` with the webhook secret, timestamp within 300 s); `transaction.completed` credits the
  pack once per Paddle transaction id; an approved refund or chargeback adjustment adds the
  matching negative entry once per adjustment id. Unknown events: 200 and ignored. Bad signature:
  400, nothing changes.
- `POST /v1/transcriptions` (signed, WAV body) → validates, reserves the cost (a `job` entry, which
  needs balance ≥ cost), enqueues; → `{ id, cost_minutes, position }`. Queue full → `busy`
  (nothing charged).
- `GET /v1/transcriptions/{id}` (signed, owner only) → `{ state: queued{position}|running{percent}|
  done{notes}|failed{reason} }`; results kept 24 h, then deleted.
- `DELETE /v1/transcriptions/{id}` (signed): cancel while queued → refund; running jobs finish.
- Failure (decode error, model error, timeout = 3 × audio duration) → `refund` entry, audio deleted.
- Workers run the model on blocking threads (`spawn_blocking`/dedicated threads), never on the async
  runtime; one model instance per worker, loaded once.
- Admin CLI: `admin credits <nickname>` (balance + ledger), `admin credits-grant <nickname>
  <minutes> [--note]` (for support and local testing without Paddle).
- New error codes: `insufficient_credits`, `busy`, `no_audio`, `too_long`,
  `transcription_unavailable`.

## Game

- Create page gets a third mode next to Record and Edit: **Transcribe audio**.
  - Source: **Record** (microphone; level meter; Stop; ≤ 10 min) or **Import file** (system file
    dialog, `rfd`, already a dependency).
  - Shows duration, cost ("4 minutes"), balance ("12 minutes left"), **Buy minutes** (lists the packs
    with their price labels; choosing one opens the checkout URL in the system browser; the balance
    refreshes when the game regains focus and every 10 s while the buy panel is open), and
    **Transcribe** (disabled when balance < cost, with the reason).
  - While working: "Uploading…", "Waiting — 2 ahead of you", "Transcribing — 40 %", Cancel (while
    queued). Leaving the page keeps the job; returning shows its state (job id kept in the 7a draft
    folder as `transcription.ron` until the result is opened or the job fails).
  - Done: the notes open in the editor as a new unsaved take: tempo 120 BPM, 4/4, beats = seconds × 2,
    hands split at middle C, velocities kept; the player fixes tempo/quantize in the editor and saves
    as in 7a. Failed: message and "Your minutes were given back".
- Requires a community account (the 6a nickname step appears if there is none) and a build with a
  server.
- Settings → Community shows the minutes balance.

## Settled after the builder check (my calls)

- **Built behind availability.** Transcription sits behind a `Transcriber` trait; the server and
  game logic are built and tested against a fake transcriber. With no valid model file the server
  reports `transcription_available: false` and the game shows "AI transcription isn't available on
  this server". The real model is verified by the operator (licence + conversion) before launch.
- **Conversion risk.** The PyTorch → ONNX → rten path is untested here. The script and README give
  the steps; if `rten-convert` rejects an operator, the documented fallback is running the ONNX file
  with the `ort` crate behind the same trait (a follow-up, not built now).
- **Progress and timeout:** inference runs in chunks of 6 segments (1 minute of audio); percent =
  chunks done / total; the timeout (3 × audio duration) is checked between chunks.
- **Paddle without credentials:** the Paddle API sits behind a `Payments` trait with a mock for tests;
  webhooks are tested with fixtures signed the documented way. Live/sandbox checkout is an operator
  step: create the Paddle account, the products and prices, set the default payment link /
  approved domain Paddle requires for hosted checkout, and put the keys in env vars. The README lists
  these steps.
- **Chargebacks:** the balance may go negative; only new jobs are blocked.
- **File import:** `rfd` (already a game dependency) on the desktop targets the game ships for.
- **Upload size:** only `POST /v1/transcriptions` gets a 21 MB body limit; other routes keep theirs.

## Edge cases the builder must handle

- Paddle notice arrives twice or out of order: credited once (transaction id), refund once
  (adjustment id).
- Player closes the browser without paying: nothing changes.
- Game closed during a job: on return the job state is fetched by its id; result still there within
  24 h.
- Server restarted with queued jobs: queued jobs are failed and refunded at startup (audio files
  removed), running ones too.
- Import of a file the decoder cannot read: message before any upload or charge.
- Audio longer than 10 min: the player is told before upload ("Trim to 10 minutes or less").

## Left to the builder

Exact layout, how progress percent is estimated (segments done / total), resampling method, WAV
writing, temp-file locations, the Paddle HTTP client details (use the documented Billing API:
create transaction, webhook signature scheme), the Python conversion script's exact steps.
