mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::auth::Identity;
use community_proto::credits::TranscribedNote;
use community_proto::wav;
use community_server::config::Config;
use community_server::transcribe::{self, Transcriber};
use community_server::{AppState, credits};
use serde_json::{Value, json};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A transcriber without a model: `chunks` steps of `delay`, then notes or a failure.
struct FakeTranscriber {
    delay: Duration,
    chunks: usize,
    fail: bool,
    notes: Vec<TranscribedNote>,
}

impl Default for FakeTranscriber {
    fn default() -> Self {
        FakeTranscriber {
            delay: Duration::ZERO,
            chunks: 2,
            fail: false,
            notes: vec![TranscribedNote {
                pitch: 60,
                start_secs: 0.5,
                end_secs: 1.0,
                velocity: 90,
            }],
        }
    }
}

impl Transcriber for FakeTranscriber {
    fn transcribe(
        &self,
        _samples: &[f32],
        progress: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<Vec<TranscribedNote>, String> {
        for i in 1..=self.chunks {
            std::thread::sleep(self.delay);
            if !progress(i, self.chunks) {
                return Err("stopped".into());
            }
        }
        if self.fail {
            Err("model exploded".into())
        } else {
            Ok(self.notes.clone())
        }
    }
}

fn app(fake: FakeTranscriber, edit: impl FnOnce(&mut Config)) -> TestApp {
    test_app_full(edit, move |s| s.with_transcriber(Arc::new(fake)))
}

fn tone(secs: f32, amp: f32) -> Vec<f32> {
    (0..(secs * 16_000.0) as usize)
        .map(|i| (i as f32 * 0.07).sin() * amp)
        .collect()
}

fn tone_wav(secs: f32) -> Vec<u8> {
    wav::encode_16k_mono(&tone(secs, 0.5))
}

fn grant(t: &TestApp, id: &Identity, minutes: i64) {
    t.state
        .with_db(|c| {
            Ok(credits::add_entry(
                c,
                &id.public_hex(),
                minutes * 60,
                credits::ADMIN,
                None,
                0,
            )?)
        })
        .unwrap();
}

fn bal(t: &TestApp, id: &Identity) -> i64 {
    t.state
        .with_db(|c| Ok(credits::balance(c, &id.public_hex())?))
        .unwrap()
}

async fn upload(t: &TestApp, id: &Identity, body: Vec<u8>) -> (StatusCode, Value) {
    t.advance(1);
    let (s, b) = t
        .raw(
            "POST",
            "/v1/transcriptions",
            Some(id),
            None,
            Some("audio/wav"),
            body,
            [10, 0, 0, 1],
        )
        .await;
    (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
}

async fn job(t: &TestApp, id: &Identity, job_id: &str) -> (StatusCode, Value) {
    t.advance(1);
    t.json(
        "GET",
        &format!("/v1/transcriptions/{job_id}"),
        Some(id),
        &Value::Null,
    )
    .await
}

async fn wait_for(t: &TestApp, id: &Identity, job_id: &str, state: &str) -> Value {
    let start = Instant::now();
    loop {
        let (s, v) = job(t, id, job_id).await;
        assert_eq!(s, StatusCode::OK, "{v}");
        if v["state"] == state {
            return v;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "job never reached {state}: {v}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

fn audio_files(t: &TestApp) -> usize {
    std::fs::read_dir(t.dir.path().join("audio"))
        .map(|d| d.count())
        .unwrap_or(0)
}

fn ledger(t: &TestApp, reason: &str) -> i64 {
    t.state
        .with_db(|c| {
            Ok(c.query_row(
                "SELECT count(*) FROM credit_ledger WHERE reason = ?1",
                [reason],
                |r| r.get(0),
            )?)
        })
        .unwrap()
}

#[tokio::test]
async fn job_done_returns_notes_and_deletes_audio() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (s, v) = upload(&t, &a, tone_wav(2.0)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["cost_minutes"], 1);
    assert_eq!(v["position"], 1);
    let id = v["id"].as_str().unwrap().to_string();
    let done = wait_for(&t, &a, &id, "done").await;
    assert_eq!(done["notes"][0]["pitch"], 60);
    assert_eq!(done["notes"][0]["velocity"], 90);
    assert_eq!(audio_files(&t), 0);
    assert_eq!(bal(&t, &a), 4 * 60);
}

#[tokio::test]
async fn cost_computed_server_side() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 10);
    let (s, v) = upload(&t, &a, tone_wav(61.0)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["cost_minutes"], 2);
    assert_eq!(bal(&t, &a), 8 * 60);
    // A header that claims an hour does not change what the data is worth: 1 second, 1 minute.
    let mut lying = tone_wav(1.0);
    lying[40..44].copy_from_slice(&(16_000u32 * 2 * 3600).to_le_bytes());
    lying[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    let (s, v) = upload(&t, &a, lying).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["cost_minutes"], 1);
    assert_eq!(bal(&t, &a), 7 * 60);
}

#[tokio::test]
async fn insufficient_credits_nothing_charged() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 1);
    let (s, v) = upload(&t, &a, tone_wav(61.0)).await; // needs 2
    assert_eq!(s, StatusCode::PAYMENT_REQUIRED);
    assert_eq!(v["code"], "insufficient_credits");
    assert_eq!(bal(&t, &a), 60);
    assert_eq!(audio_files(&t), 0);
    assert_eq!(ledger(&t, "job"), 0);
}

#[tokio::test]
async fn queue_full_busy_nothing_charged() {
    let fake = FakeTranscriber {
        delay: Duration::from_millis(600),
        chunks: 1,
        ..Default::default()
    };
    let t = app(fake, |c| c.queue_max = 1);
    let a = t.account("alice").await;
    grant(&t, &a, 10);
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let first = v["id"].as_str().unwrap().to_string();
    wait_for(&t, &a, &first, "running").await;
    let (s, v) = upload(&t, &a, tone_wav(1.0)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(bal(&t, &a), 8 * 60);
    let (s, v) = upload(&t, &a, tone_wav(1.0)).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(v["code"], "busy");
    assert_eq!(bal(&t, &a), 8 * 60);
    assert_eq!(ledger(&t, "job"), 2);
}

#[tokio::test]
async fn failed_job_refunds_and_deletes_audio() {
    let t = app(
        FakeTranscriber {
            fail: true,
            ..Default::default()
        },
        |_| {},
    );
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let id = v["id"].as_str().unwrap().to_string();
    let failed = wait_for(&t, &a, &id, "failed").await;
    assert_eq!(failed["refunded"], true);
    // the model's own message is not shown
    assert!(!failed["reason"].as_str().unwrap().contains("exploded"));
    assert_eq!(bal(&t, &a), 5 * 60);
    assert_eq!(audio_files(&t), 0);
    assert_eq!(ledger(&t, "refund"), 1);
}

#[tokio::test]
async fn cancel_queued_refunds() {
    let fake = FakeTranscriber {
        delay: Duration::from_millis(500),
        chunks: 1,
        ..Default::default()
    };
    let t = app(fake, |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let first = v["id"].as_str().unwrap().to_string();
    wait_for(&t, &a, &first, "running").await;
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let second = v["id"].as_str().unwrap().to_string();
    assert_eq!(bal(&t, &a), 3 * 60);
    assert_eq!(audio_files(&t), 2);

    t.advance(1);
    let (s, v) = t
        .json(
            "DELETE",
            &format!("/v1/transcriptions/{second}"),
            Some(&a),
            &Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["state"], "failed");
    assert_eq!(v["refunded"], true);
    assert_eq!(bal(&t, &a), 4 * 60);
    assert_eq!(audio_files(&t), 1);
    // cancelling again does not refund twice
    t.advance(1);
    t.json(
        "DELETE",
        &format!("/v1/transcriptions/{second}"),
        Some(&a),
        &Value::Null,
    )
    .await;
    assert_eq!(bal(&t, &a), 4 * 60);

    // a running job is not cancelled
    t.advance(1);
    let (_, v) = t
        .json(
            "DELETE",
            &format!("/v1/transcriptions/{first}"),
            Some(&a),
            &Value::Null,
        )
        .await;
    assert!(v["state"] == "running" || v["state"] == "done", "{v}");
    wait_for(&t, &a, &first, "done").await;
    // the worker skipped the cancelled job
    tokio::time::sleep(Duration::from_millis(100)).await;
    let (_, v) = job(&t, &a, &second).await;
    assert_eq!(v["state"], "failed");
    assert_eq!(bal(&t, &a), 4 * 60);
    assert_eq!(audio_files(&t), 0);
}

#[tokio::test]
async fn timeout_fails_and_refunds() {
    // 0.2 s of audio gives 0.6 s; three chunks of 0.4 s pass it between chunks.
    let fake = FakeTranscriber {
        delay: Duration::from_millis(400),
        chunks: 3,
        ..Default::default()
    };
    let t = app(fake, |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (_, v) = upload(&t, &a, tone_wav(0.2)).await;
    let id = v["id"].as_str().unwrap().to_string();
    let failed = wait_for(&t, &a, &id, "failed").await;
    assert_eq!(failed["reason"], "timed out");
    assert_eq!(failed["refunded"], true);
    assert_eq!(bal(&t, &a), 5 * 60);
    assert_eq!(audio_files(&t), 0);
}

#[tokio::test]
async fn startup_fails_and_refunds_leftovers() {
    let dir = tempfile::tempdir().unwrap();
    let config = Config {
        data_dir: dir.path().to_path_buf(),
        ..Config::default()
    };
    std::fs::create_dir_all(config.audio_dir()).unwrap();
    let key = Identity::generate().public_hex();
    {
        let c = community_server::db::open(&config.db_path()).unwrap();
        credits::add_entry(&c, &key, 600, credits::PURCHASE, Some("txn"), 0).unwrap();
        for (i, state) in ["queued", "running"].iter().enumerate() {
            let id = format!("job{i}");
            let path = config.audio_dir().join(format!("{id}.wav"));
            std::fs::write(&path, b"audio").unwrap();
            c.execute(
                "INSERT INTO jobs(id, player_key, state, position_seq, cost_secs, audio_path, created_at)
                 VALUES (?1, ?2, ?3, ?4, 60, ?5, 0)",
                rusqlite::params![id, key, state, i as i64, path.to_string_lossy()],
            )
            .unwrap();
            credits::add_entry(&c, &key, -60, credits::JOB, Some(&id), 0).unwrap();
        }
        assert_eq!(credits::balance(&c, &key).unwrap(), 480);
    }
    let state = AppState::with_clock(config.clone(), Arc::new(|| 1_800_000_000)).unwrap();
    let (n, bal): (i64, i64) = state
        .with_db(|c| {
            Ok((
                c.query_row(
                    "SELECT count(*) FROM jobs WHERE state = 'failed'",
                    [],
                    |r| r.get(0),
                )?,
                credits::balance(c, &key)?,
            ))
        })
        .unwrap();
    assert_eq!((n, bal), (2, 600));
    assert_eq!(std::fs::read_dir(config.audio_dir()).unwrap().count(), 0);
    // opening again refunds nothing more
    let again = AppState::with_clock(config, Arc::new(|| 1_800_000_000)).unwrap();
    assert_eq!(
        again.with_db(|c| Ok(credits::balance(c, &key)?)).unwrap(),
        600
    );
}

#[tokio::test]
async fn unavailable_without_transcriber() {
    let t = test_app();
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (s, v) = upload(&t, &a, tone_wav(1.0)).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(v["code"], "transcription_unavailable");
    assert_eq!(bal(&t, &a), 5 * 60);
    t.advance(1);
    let (_, v) = t.json("GET", "/v1/credits", Some(&a), &Value::Null).await;
    assert_eq!(v["transcription_available"], false);
    // with a transcriber it is reported available
    let t2 = app(FakeTranscriber::default(), |_| {});
    let b = t2.account("bob").await;
    let (_, v) = t2.json("GET", "/v1/credits", Some(&b), &Value::Null).await;
    assert_eq!(v["transcription_available"], true);
}

#[tokio::test]
async fn other_player_cannot_read_job() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    grant(&t, &a, 5);
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let id = v["id"].as_str().unwrap().to_string();
    let (s, v) = job(&t, &b, &id).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["code"], "not_found");
    t.advance(1);
    let (s, _) = t
        .json(
            "DELETE",
            &format!("/v1/transcriptions/{id}"),
            Some(&b),
            &Value::Null,
        )
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = job(&t, &b, "nosuchjob").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    wait_for(&t, &a, &id, "done").await;
}

#[tokio::test]
async fn upload_limit_only_on_this_route() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    // 3 MB is over the other routes' limit but fine here (it is rejected as a bad WAV, not as large)
    let (s, v) = upload(&t, &a, vec![7u8; 3 * 1024 * 1024]).await;
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    assert_eq!(v["code"], "invalid_file");
    t.advance(1);
    let (s, b) = t
        .call("POST", "/v1/reports", Some(&a), vec![7u8; 3 * 1024 * 1024])
        .await;
    assert_eq!(
        s,
        StatusCode::PAYLOAD_TOO_LARGE,
        "{}",
        String::from_utf8_lossy(&b)
    );
    // over 20 MB but under the route limit: too_large from our check
    let (s, v) = upload(&t, &a, vec![0u8; 20 * 1024 * 1024 + 1]).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(v["code"], "too_large");
    // over the route limit
    let (s, _) = upload(&t, &a, vec![0u8; 22 * 1024 * 1024]).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(bal(&t, &a), 5 * 60);
}

#[tokio::test]
async fn upload_validation_errors() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 30);
    let (s, v) = upload(&t, &a, wav::encode_16k_mono(&tone(1.0, 0.001))).await; // about -60 dBFS
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("no_audio"))
    );
    let (s, v) = upload(&t, &a, wav::encode_16k_mono(&vec![0.0; 16_000])).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("no_audio"))
    );
    let (s, v) = upload(&t, &a, tone_wav(601.0)).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::PAYLOAD_TOO_LARGE, Some("too_long"))
    );
    let (s, v) = upload(&t, &a, b"not a wav".to_vec()).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("invalid_file"))
    );
    // exactly 10 minutes is accepted and costs 10 minutes
    let (s, v) = upload(&t, &a, tone_wav(600.0)).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["cost_minutes"], 10);
    assert_eq!(bal(&t, &a), 20 * 60);
    // an account is required
    let stranger = Identity::generate();
    let (s, _) = upload(&t, &stranger, tone_wav(1.0)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn expired_results_are_deleted() {
    let t = app(FakeTranscriber::default(), |_| {});
    let a = t.account("alice").await;
    grant(&t, &a, 5);
    let (_, v) = upload(&t, &a, tone_wav(1.0)).await;
    let id = v["id"].as_str().unwrap().to_string();
    wait_for(&t, &a, &id, "done").await;
    t.advance(23 * 3600);
    t.state.cleanup_results();
    let (s, _) = job(&t, &a, &id).await;
    assert_eq!(s, StatusCode::OK);
    t.advance(2 * 3600);
    t.state.cleanup_results();
    let (s, _) = job(&t, &a, &id).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[test]
fn model_file_must_match_its_hash() {
    use sha2::{Digest, Sha256};
    let dir = tempfile::tempdir().unwrap();
    let p = dir.path().join("m.rten");
    std::fs::write(&p, b"model bytes").unwrap();
    let good: String = Sha256::digest(b"model bytes")
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(transcribe::model_file_ok(&p, &good));
    assert!(transcribe::model_file_ok(&p, &good.to_uppercase()));
    assert!(!transcribe::model_file_ok(&p, &"0".repeat(64)));
    assert!(!transcribe::model_file_ok(
        &dir.path().join("missing"),
        &good
    ));
    let _ = json!(null);
}

#[tokio::test]
async fn missing_model_is_unavailable_not_fatal() {
    let dir = tempfile::tempdir().unwrap();
    let config = community_server::config::Config {
        data_dir: dir.path().to_path_buf(),
        model_path: Some(dir.path().join("nope.rten")),
        model_sha256: Some("0".repeat(64)),
        ..Default::default()
    };
    let state = community_server::AppState::open(config).expect("server starts");
    assert!(!state.transcription_available());
    let t = common::TestApp {
        router: community_server::app(state.clone()),
        state,
        dir,
        clock: std::sync::Arc::new(std::sync::atomic::AtomicI64::new(1_700_000_000)),
    };
    let (st, _) = t.get_json("/v1/info").await;
    assert_eq!(st, axum::http::StatusCode::OK);
}

#[tokio::test]
async fn repeated_upload_id_returns_same_job_and_charges_once() {
    let t = app(
        FakeTranscriber {
            delay: Duration::from_millis(50),
            ..Default::default()
        },
        |_| {},
    );
    let a = t.account("alice").await;
    grant(&t, &a, 10);
    let before = bal(&t, &a);
    let mut ids = Vec::new();
    for _ in 0..2 {
        t.advance(1);
        let (s, b) = t
            .raw_h(
                "POST",
                "/v1/transcriptions",
                Some(&a),
                None,
                Some("audio/wav"),
                tone_wav(1.0),
                [10, 0, 0, 1],
                &[("x-upload-id", "abc-123")],
            )
            .await;
        assert_eq!(s, StatusCode::OK);
        let v: Value = serde_json::from_slice(&b).unwrap();
        ids.push(v["id"].as_str().unwrap().to_string());
    }
    assert_eq!(ids[0], ids[1]);
    assert_eq!(before - bal(&t, &a), 60);
    assert_eq!(ledger(&t, "job"), 1);
    // another id is another job
    let (_, b) = t
        .raw_h(
            "POST",
            "/v1/transcriptions",
            Some(&a),
            Some(t.now() + 1),
            Some("audio/wav"),
            tone_wav(1.0),
            [10, 0, 0, 1],
            &[("x-upload-id", "other")],
        )
        .await;
    let v: Value = serde_json::from_slice(&b).unwrap();
    assert_ne!(v["id"].as_str().unwrap(), ids[0]);
}
