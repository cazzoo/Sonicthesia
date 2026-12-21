# Paid AI Transcription (step 7b) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Players record or import piano audio, pay with minute credits bought through Paddle, and the community server transcribes it into notes that open in the 7a editor.

**Architecture:**
- **`community-proto`:** gains a WAV codec, credit and transcription types, and error codes.
- **`neothesia-ai`:** becomes a library. A model-free `audio` module is always built; chunked inference sits behind an `inference` feature.
- **`community-server`:**
  - a credits ledger;
  - Paddle checkout and webhooks behind a `Payments` trait;
  - a bounded transcription queue run by worker threads behind a `Transcriber` trait.
- **Game:** a Transcribe mode on the Create page, through the community worker.

**Tech Stack:** Rust 2024; axum, rusqlite and tokio on the server; ureq for HTTP calls to Paddle, run on blocking threads; hmac + sha2 for webhook signatures; rten and ndarray (inference only); symphonia for decoding; webbrowser (new, game) to open the checkout. Python only in `tools/convert-model/`.

**Spec:** `docs/superpowers/specs/2026-12-19-ai-transcription-design.md`

## Global Constraints

- **No payment or personal data** in the game or on the server. Paddle's `custom_data` holds only `{ player_key, pack_id }`. The Paddle API key and webhook secret come only from the env vars `PADDLE_API_KEY` and `PADDLE_WEBHOOK_SECRET`, and are never logged or written to files.
- **Audio** is never kept: its file is deleted when the job ends (done, failed, cancelled, or failed at startup). Results are deleted 24 h after they're ready.
- **Upload:**
  - 16 kHz mono 16-bit PCM WAV, at most 10 min and at most 20 MB;
  - the body limit for `POST /v1/transcriptions` only is 21 MB;
  - peak below −50 dBFS gets `no_audio`;
  - cost = ceil(duration / 60 s), minimum 1 minute, computed by the server from the WAV.
- **Credits:**
  - ledger entries are in seconds, reasons `free|purchase|job|refund|admin|chargeback`;
  - `free_minutes` defaults to 3, granted once per key at its first `GET /v1/credits`;
  - a negative balance blocks new jobs only;
  - a purchase is credited once per Paddle transaction id, a refund or chargeback once per adjustment id.
- **Webhook signature:** the header is `Paddle-Signature: ts=<unix>;h1=<hex>`. `h1 = HMAC-SHA256(secret, "<ts>:<raw body>")`; `|now − ts| ≤ 300 s`. A bad signature gets 400 and nothing changes. Unknown events get 200 and are ignored.
- **Queue:**
  - `transcribe_workers` defaults to 1 and `queue_max` to 20; a full queue gives `busy` with nothing charged;
  - the cost is reserved when the job is queued;
  - cancelling while queued refunds;
  - a failure refunds;
  - timeout = 3 × audio duration, checked between chunks;
  - at startup, leftover queued or running jobs fail and are refunded.
- **Inference:** chunks of 6 segments of 10 s (1 minute); percent = chunks done / total. The model is loaded once per worker and runs on dedicated threads, never on the async runtime.
- **Model availability:** the server checks the `.rten` file's sha256 against `model_sha256`. A missing file or a mismatch means `transcription_available: false`, and job creation answers `transcription_unavailable`. The rest of the server runs normally.
- **New `ApiErrorCode`s:** `insufficient_credits`, `busy`, `no_audio`, `too_long`, `transcription_unavailable`.
- **Game import results:** tempo 120 BPM, 4/4, beats = seconds × 2, hands split at pitch 60, velocities kept. The take opens unsaved in the editor.
- `cargo test --workspace` stays green. `cargo clippy -q -p neothesia` warnings must not exceed the count measured before Task 1 (record it). Keep `every_character_in_the_ui_has_a_glyph` green.
- Commits end with the session's Co-Authored-By and Claude-Session lines; no model names.

## Review Focus

1. **A webhook replayed or duplicated:** credited once. Task 2 `purchase_credited_once`.
2. **A job that fails or is cancelled:** the minutes are back and the audio file is gone. Task 3 `failed_job_refunds_and_deletes_audio` and `cancel_queued_refunds`.
3. **A WAV whose header lies about its length:** the cost comes from the real data size. Task 1 `wav_duration_from_data_not_header_claims` and Task 3 `cost_computed_server_side`.
4. **A server restart mid-job:** refunded at startup. Task 3 `startup_fails_and_refunds_leftovers`.
5. **The game closed during a job:** the state is restored by id on return. Task 5 `transcription_job_persisted_and_resumed`.

---

### Task 1: WAV codec, protocol types, AI library

**Files:**
- `community-proto/src/{wav.rs,credits.rs}` and `api.rs` (error codes)
- `neothesia-ai/src/lib.rs`, with `neothesia-ai/Cargo.toml` features: `inference` (default on for the CLI binary) gating rten and ndarray. The `audio` module is always built.
- `neothesia-ai/src/main.rs` becomes a thin CLI that calls the library.

**Interfaces (Produces):**
- `wav::encode_16k_mono(samples: &[f32]) -> Vec<u8>`
- `wav::decode_16k_mono(bytes: &[u8]) -> Result<Vec<f32>, WavError>`. It accepts only PCM16, 16 kHz, mono, and trusts the data length, not header claims.
- `wav::duration_secs(&[f32]) -> f32`
- `wav::peak_dbfs(&[f32]) -> f32`
- `credits.rs`:
  - `Pack { id, minutes, price_label }`
  - `Credits { balance_secs: i64, packs: Vec<Pack>, transcription_available: bool }`
  - `CheckoutReq { pack_id }` and `Checkout { checkout_url }`
  - `JobCreated { id, cost_minutes, position }`
  - `JobState { Queued { position }, Running { percent }, Done { notes: Vec<TranscribedNote> }, Failed { reason: String, refunded: bool } }`
  - `TranscribedNote { pitch: u8, start_secs: f32, end_secs: f32, velocity: u8 }`
- `neothesia_ai::audio::decode_to_16k_mono(bytes: &[u8], ext_hint: Option<&str>) -> anyhow::Result<Vec<f32>>`, built from the existing `audio::load`.
- `neothesia_ai::transcribe_chunked(model: &rten::Model, samples_16k: &[f32], on_progress: &mut dyn FnMut(usize, usize) -> bool /* false = stop */) -> anyhow::Result<Vec<TranscribedNote>>`, behind `inference`.
  - It runs chunks of 6 segments and concatenates the frame outputs before note detection, so notes that cross a chunk boundary aren't split.
  - It reads the velocity output (4th output, scaled to 1..=127).

**Tests:**
- `wav_round_trip`
- `wav_rejects_wrong_format`
- `wav_duration_from_data_not_header_claims`
- `peak_dbfs_silence`
- `decode_wav_bytes_to_16k`
- `chunk_ranges_cover_all_segments`: a pure helper that splits the segment count into chunks.
- `velocity_scaled`: a pure helper.
- `new_error_codes_snake_case`
- The existing CLI still builds.

**Commit:** "feat: WAV codec, transcription types and AI library".

### Task 2: Server credits and Paddle

**Files:** `community-server/src/{credits.rs,payments.rs,routes/credits.rs,routes/paddle.rs}`, plus `config.rs`, `db.rs`, `admin.rs`, `main.rs` and `README.md`.

**Interfaces (Produces):**
- Config:
  - `free_minutes`
  - `paddle_env` (`sandbox` or `live`, which chooses `https://sandbox-api.paddle.com` or `https://api.paddle.com`)
  - `packs: Vec<PackConfig { id, minutes, paddle_price_id, price_label }>`
  - the secrets from env only
- Table `credit_ledger(id PK, player_key, delta_secs, reason, ref, created_at)`, with a UNIQUE index on `(reason, ref)` where `ref` is not null. This index makes purchases and adjustments idempotent.
- `pub fn balance(conn, key) -> i64`
- `pub fn grant_free_once(conn, key, secs)`
- `pub fn add_entry(conn, key, delta, reason, ref: Option<&str>) -> Result<bool /*inserted*/>`
- `pub trait Payments: Send + Sync { fn create_checkout(&self, price_id: &str, custom: &CustomData) -> Result<String /*url*/, String>; }`
  - `PaddleClient` implements it with a blocking ureq `POST /transactions` and Bearer auth, reading `data.checkout.url`.
  - `MockPayments` is used for tests.
- Routes:
  - `GET /v1/credits`, signed
  - `POST /v1/credits/checkout`, signed. An unknown pack gives `not_found`.
  - `POST /v1/paddle/webhook`, unsigned by us and verified with the Paddle signature:
    - `transaction.completed`: credit the pack's minutes; `ref` is the transaction id.
    - `adjustment.created` or `adjustment.updated` with `action` refund or chargeback and status approved: subtract the transaction's credited seconds; `ref` is the adjustment id.
- Admin: `admin credits <nickname>` and `admin credits-grant <nickname> <minutes> [--note]`.

**Tests:**
- `free_minutes_granted_once`
- `checkout_returns_url_with_custom_data`, via the mock
- `webhook_bad_signature_400_no_change`
- `webhook_stale_timestamp_rejected`
- `purchase_credited_once`
- `refund_adjustment_once`
- `chargeback_can_go_negative`
- `unknown_event_ignored`
- `admin_grant`

**Commit:** "feat: minute credits and Paddle checkout".

### Task 3: Server transcription queue

**Files:** `community-server/src/{transcribe.rs,routes/transcriptions.rs}`, plus `db.rs`, `lib.rs` (startup recovery, worker threads, cleanup task) and `config.rs` (`model_path`, `model_sha256`, `transcribe_workers`, `queue_max`).

**Interfaces (Produces):**
- `pub trait Transcriber: Send + Sync { fn transcribe(&self, samples: &[f32], progress: &mut dyn FnMut(usize, usize) -> bool) -> Result<Vec<TranscribedNote>, String>; }`. `AppState` holds `Option<Arc<dyn Transcriber>>`; `None` means unavailable.
- Table `jobs(id PK, player_key, state, position_seq, cost_secs, audio_path NULL, result_json NULL, reason NULL, created_at, finished_at)`. Audio files live at `<data>/audio/<id>.wav`.
- `POST /v1/transcriptions`, signed, with its own 21 MB limit. It checks in this order:
  1. available
  2. WAV valid
  3. not too long (`too_long`)
  4. not silent (`no_audio`)
  5. balance ≥ cost (`insufficient_credits`)
  6. queue not full (`busy`)
  7. reserve the cost (`job` entry), write the audio, enqueue
- `GET /v1/transcriptions/{id}` is signed and limited to the owner (`not_found` otherwise).
- `DELETE /v1/transcriptions/{id}`: queued means cancel and refund; running is unchanged.
- Workers are std threads fed by a channel. They update the percent in memory with each progress callback, stop when the timeout passes (fail and refund), always delete the audio, and store the result.
- A cleanup pass every 10 min deletes results older than 24 h.
- At startup, leftover jobs are queued or running: they fail and are refunded, and their audio is removed.
- The signed request extractor must allow the larger body for this route only. Add a variant, or make the limit per route.

**Tests**, using a `FakeTranscriber` with a configurable delay, failure and notes:
- `job_done_returns_notes_and_deletes_audio`
- `cost_computed_server_side`
- `insufficient_credits_nothing_charged`
- `queue_full_busy_nothing_charged`
- `failed_job_refunds_and_deletes_audio`
- `cancel_queued_refunds`
- `timeout_fails_and_refunds`
- `startup_fails_and_refunds_leftovers`
- `unavailable_without_transcriber`
- `other_player_cannot_read_job`
- `upload_limit_only_on_this_route`

**Commit:** "feat: transcription queue with refunds".

### Task 4: Real model wiring and conversion tool

**Files:** `community-server/src/rten_transcriber.rs`, behind a server feature `ai` (on by default) that depends on `neothesia-ai` with `inference`. Also `tools/convert-model/{convert.py,requirements.txt,README.md}`, `community-server/README.md` (sections "AI transcription" and "Paddle setup") and `community.example.toml`.

**Interfaces (Produces):**
- `RtenTranscriber::load(path, expected_sha256) -> Result<Self, String>`. It checks the sha256 before loading. It implements `Transcriber` through `neothesia_ai::transcribe_chunked`.
- At server startup, a load failure logs one line ("AI transcription unavailable: <reason>") and the server continues with `None`.
- `convert.py`:
  - downloads the Zenodo record 4034264 checkpoint and verifies a sha256 given as an argument (the operator records it after checking the licence);
  - builds the reference model with `piano_transcription_inference`;
  - exports ONNX with a fixed input of `[N, 160000]`, dynamic batch;
  - runs `rten-convert`;
  - prints the `.rten` sha256 for `model_sha256`.
- The README states, as launch prerequisites:
  - confirm the checkpoint's licence allows a paid service;
  - if `rten-convert` fails, the fallback is `ort` (a follow-up);
  - the Paddle steps: account, products and prices for each pack, the default payment link or approved domain, the webhook URL `/v1/paddle/webhook` with the events `transaction.completed`, `adjustment.created` and `adjustment.updated`, and the env vars;
  - testing locally without Paddle via `admin credits-grant`.

**Tests:**
- `sha_mismatch_refuses_load`: a temporary file with the wrong hash.
- `missing_model_is_unavailable_not_fatal`: startup with a bad path still serves `/v1/info`.

**Commit:** "feat: load the transcription model and document setup".

### Task 5: Game: Transcribe audio

**Files:**
- `devices/src/mic/capture.rs`: a raw-sample tap that fans the same callback out to an optional `Arc<Mutex<Option<Sender<(Vec<f32>, u32)>>>>`, without blocking the audio thread (`try_send` on a bounded channel; drops are counted).
- `neothesia/src/community/{client.rs,mod.rs}`: requests `Credits`, `Checkout(pack)`, `StartTranscription(wav)`, `JobState(id)` and `CancelJob(id)`.
- `neothesia/src/create/transcribe.rs` (pure state).
- `neothesia/src/scene/create/transcribe.rs` (UI).
- `neothesia/src/scene/create/mod.rs`: the third mode.
- `settings/pages/community.rs`: the balance line.
- `neothesia/Cargo.toml`: `neothesia-ai` with `default-features = false`, and `webbrowser`.

**Interfaces (Produces):**
- `create::transcribe`:
  - `pub fn audio_to_upload(samples: &[f32], rate: u32) -> Result<Vec<u8>, String>`. It resamples linearly to 16 kHz, refuses more than 10 min with "Trim to 10 minutes or less", and encodes WAV.
  - `pub fn cost_minutes(secs: f32) -> u32`
  - `pub fn notes_to_take(notes: &[TranscribedNote]) -> Vec<LessonNote>`, following the Global Constraints mapping.
  - `pub struct JobFile { id: String, started_at: i64 }`, persisted as `recordings/transcription.ron` and removed when the result is opened or the job fails.
  - `pub enum TranscribeState { Idle, Recording, Ready { secs, wav }, Uploading, Queued(u32), Running(u8), Done, Failed(String) }`, with pure transitions for tests.
- **UI:**
  - choose the source (Record or Import file through `rfd`);
  - duration, cost and balance;
  - **Buy minutes**: list the packs; choosing one requests `Checkout` and opens the URL with `webbrowser::open`. While the panel is open the balance refreshes every 10 s, and also on window focus;
  - **Transcribe**, disabled with its reason;
  - the states "Uploading…", "Waiting — N ahead of you", "Transcribing — P %", and Cancel while queued;
  - poll `JobState` every 2 s;
  - when done, open the editor with `notes_to_take` as a new unsaved take, using the 7a editor API;
  - when failed, show the reason plus "Your minutes were given back" when `refunded`.
- No server in the build, or a server that's unavailable: the mode shows "AI transcription isn't available on this server". Without an account, the 6a nickname step comes first.

**Tests:**
- `audio_to_upload_resamples_and_limits`
- `cost_minutes_rounds_up_min_1`
- `notes_to_take_mapping`
- `transcribe_state_transitions`
- `transcription_job_persisted_and_resumed`: in-process server with a `FakeTranscriber`, round trip through the worker.
- `mic_tap_never_blocks`: a full channel drops the samples and the callback still returns.

**Commit:** "feat: transcribe audio in the Create page".

## Execution notes

| Batch | Tasks | Implementer tier |
|---|---|---|
| A | 1–3 | Standard |
| B | 4–5 | Standard |

Then one whole-branch review on the most capable model, one fix round, and a scoped re-review.
