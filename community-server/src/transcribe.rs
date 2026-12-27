//! The transcription queue: jobs table, worker threads, refunds and cleanup.
//!
//! The model sits behind `Transcriber` so tests use a fake. A job's cost is reserved (a `job`
//! ledger entry) when it is queued and given back (`refund` entry, same job id) if it fails or is
//! cancelled. The uploaded audio is removed from disk whenever a job ends, however it ends.

use crate::AppState;
use crate::credits;
use community_proto::credits::{JobState, TranscribedNote};
use community_proto::wav;
use rusqlite::{Connection, OptionalExtension, params};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::panic::AssertUnwindSafe;
use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Largest accepted upload and longest accepted recording.
pub const MAX_WAV_BYTES: usize = 20 * 1024 * 1024;
pub const MAX_SECS: usize = 600;
/// Peak level below which a recording counts as silence.
pub const SILENCE_DBFS: f32 = -50.0;
/// Results are kept this long after a job ends.
pub const RESULT_TTL_SECS: i64 = 24 * 3600;
/// A job may run this many times its audio length.
pub const TIMEOUT_FACTOR: f32 = 3.0;

pub trait Transcriber: Send + Sync {
    /// `progress(done, total)` runs after each chunk; when it returns false, stop and return an
    /// error.
    fn transcribe(
        &self,
        samples: &[f32],
        progress: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<Vec<TranscribedNote>, String>;
}

/// In-memory percent of running jobs.
pub type Progress = Arc<Mutex<HashMap<String, u8>>>;

/// Minutes billed: ceil(duration / 60 s), at least 1.
pub fn cost_minutes(samples: usize) -> u32 {
    let per_min = wav::SAMPLE_RATE as usize * 60;
    samples.div_ceil(per_min).max(1) as u32
}

pub fn new_job_id() -> String {
    use rand::RngCore;
    let mut b = [0u8; 12];
    rand::rngs::OsRng.fill_bytes(&mut b);
    data_encoding::HEXLOWER.encode(&b)
}

/// True when the file exists and its sha256 equals `expected_hex`.
pub fn model_file_ok(path: &Path, expected_hex: &str) -> bool {
    let Ok(bytes) = std::fs::read(path) else {
        return false;
    };
    let got = data_encoding::HEXLOWER.encode(&Sha256::digest(&bytes));
    got.eq_ignore_ascii_case(expected_hex.trim())
}

/// Load the configured model if it is present and matches its hash. A failure logs one line and
/// the server runs without transcription.
#[cfg(feature = "ai")]
pub fn load_model(config: &crate::config::Config) -> Option<Arc<dyn Transcriber>> {
    let (Some(path), Some(sha)) = (&config.model_path, &config.model_sha256) else {
        log::info!("AI transcription unavailable: no model configured");
        return None;
    };
    match crate::rten_transcriber::RtenTranscriber::load(path, sha) {
        Ok(t) => Some(Arc::new(t)),
        Err(reason) => {
            log::warn!("AI transcription unavailable: {reason}");
            None
        }
    }
}

#[cfg(not(feature = "ai"))]
pub fn load_model(_config: &crate::config::Config) -> Option<Arc<dyn Transcriber>> {
    log::info!("AI transcription unavailable: built without the `ai` feature");
    None
}

// ---- database ----

/// Jobs waiting in the queue (not running).
pub fn queued_count(c: &Connection) -> rusqlite::Result<usize> {
    c.query_row(
        "SELECT count(*) FROM jobs WHERE state = 'queued'",
        [],
        |r| r.get::<_, i64>(0).map(|n| n as usize),
    )
}

/// 1 for the next job to run.
pub fn position(c: &Connection, seq: i64) -> rusqlite::Result<u32> {
    c.query_row(
        "SELECT count(*) FROM jobs WHERE state = 'queued' AND position_seq < ?1",
        params![seq],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n as u32 + 1)
}

pub struct JobRow {
    pub player_key: String,
    pub state: String,
    pub position_seq: i64,
    pub result_json: Option<String>,
    pub reason: Option<String>,
}

pub fn job_row(c: &Connection, id: &str) -> rusqlite::Result<Option<JobRow>> {
    c.query_row(
        "SELECT player_key, state, position_seq, result_json, reason FROM jobs WHERE id = ?1",
        params![id],
        |r| {
            Ok(JobRow {
                player_key: r.get(0)?,
                state: r.get(1)?,
                position_seq: r.get(2)?,
                result_json: r.get(3)?,
                reason: r.get(4)?,
            })
        },
    )
    .optional()
}

/// The public state of a job.
pub fn job_state(
    c: &Connection,
    progress: &Progress,
    id: &str,
    row: &JobRow,
) -> rusqlite::Result<JobState> {
    Ok(match row.state.as_str() {
        "queued" => JobState::Queued {
            position: position(c, row.position_seq)?,
        },
        "running" => JobState::Running {
            percent: progress
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .get(id)
                .copied()
                .unwrap_or(0),
        },
        "done" => JobState::Done {
            notes: row
                .result_json
                .as_deref()
                .and_then(|j| serde_json::from_str(j).ok())
                .unwrap_or_default(),
        },
        "cancelled" => JobState::Failed {
            reason: "cancelled".into(),
            refunded: true,
        },
        _ => JobState::Failed {
            reason: row.reason.clone().unwrap_or_else(|| "failed".into()),
            refunded: true,
        },
    })
}

fn remove_audio(path: Option<&str>) {
    if let Some(p) = path {
        let _ = std::fs::remove_file(p);
    }
}

/// End a job that has not succeeded: mark it, give the cost back once, delete its audio.
/// Only acts while the job is still `from` one of the given states.
pub fn fail_and_refund(
    c: &Connection,
    id: &str,
    final_state: &str,
    reason: &str,
    from: &[&str],
    now: i64,
) -> rusqlite::Result<bool> {
    let tx = c.unchecked_transaction()?;
    let row: Option<(String, String, i64, Option<String>)> = tx
        .query_row(
            "SELECT player_key, state, cost_secs, audio_path FROM jobs WHERE id = ?1",
            params![id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((key, state, cost, audio)) = row else {
        return Ok(false);
    };
    if !from.contains(&state.as_str()) {
        return Ok(false);
    }
    tx.execute(
        "UPDATE jobs SET state = ?2, reason = ?3, audio_path = NULL, finished_at = ?4 WHERE id = ?1",
        params![id, final_state, reason, now],
    )?;
    credits::add_entry(&tx, &key, cost, credits::REFUND, Some(id), now)?;
    tx.commit()?;
    remove_audio(audio.as_deref());
    Ok(true)
}

/// At startup nothing can still be running: fail and refund every leftover job.
pub fn recover_leftovers(c: &Connection, now: i64) -> rusqlite::Result<usize> {
    let ids: Vec<String> = {
        let mut st = c.prepare("SELECT id FROM jobs WHERE state IN ('queued', 'running')")?;
        st.query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?
    };
    let mut n = 0;
    for id in ids {
        if fail_and_refund(
            c,
            &id,
            "failed",
            "the server restarted",
            &["queued", "running"],
            now,
        )? {
            n += 1;
        }
    }
    Ok(n)
}

/// Delete finished jobs (and with them their results) older than 24 hours.
pub fn cleanup_expired(c: &Connection, now: i64) -> rusqlite::Result<usize> {
    c.execute(
        "DELETE FROM uploads WHERE created_at < ?1",
        params![now - RESULT_TTL_SECS],
    )?;
    c.execute(
        "DELETE FROM jobs WHERE state IN ('done', 'failed', 'cancelled') AND finished_at < ?1",
        params![now - RESULT_TTL_SECS],
    )
}

// ---- workers ----

pub struct Queue {
    pub tx: Sender<String>,
}

/// Start `workers` threads that run jobs sent on the returned queue. Threads end when every
/// sender is dropped.
pub fn spawn_workers(state: AppState, transcriber: Arc<dyn Transcriber>, workers: usize) -> Queue {
    let (tx, rx) = channel::<String>();
    let rx: Arc<Mutex<Receiver<String>>> = Arc::new(Mutex::new(rx));
    for n in 0..workers.max(1) {
        let (state, transcriber, rx) = (state.clone(), transcriber.clone(), rx.clone());
        let spawned = std::thread::Builder::new()
            .name(format!("transcribe-{n}"))
            .spawn(move || {
                loop {
                    let next = rx.lock().unwrap_or_else(|e| e.into_inner()).recv();
                    let Ok(id) = next else { break };
                    run_job(&state, transcriber.as_ref(), &id);
                }
            });
        if let Err(e) = spawned {
            log::error!("could not start a transcription worker: {e}");
        }
    }
    Queue { tx }
}

fn db<T>(state: &AppState, f: impl FnOnce(&Connection) -> rusqlite::Result<T>) -> Option<T> {
    match state.with_db(|c| Ok(f(c)?)) {
        Ok(v) => Some(v),
        Err(_) => None,
    }
}

fn run_job(state: &AppState, transcriber: &dyn Transcriber, id: &str) {
    let now = state.now();
    // Claim it; a job cancelled while waiting is no longer `queued` and is skipped.
    let claimed = db(state, |c| {
        let n = c.execute(
            "UPDATE jobs SET state = 'running' WHERE id = ?1 AND state = 'queued'",
            params![id],
        )?;
        if n == 0 {
            return Ok(None);
        }
        c.query_row(
            "SELECT audio_path FROM jobs WHERE id = ?1",
            params![id],
            |r| r.get::<_, Option<String>>(0),
        )
        .map(Some)
    })
    .flatten();
    let Some(audio_path) = claimed else { return };

    let progress = state.progress();
    progress
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(id.to_string(), 0);

    let outcome = transcribe_file(transcriber, audio_path.as_deref(), &progress, id);
    // Whatever happened, the audio goes.
    remove_audio(audio_path.as_deref());
    progress
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(id);

    let now = state.now().max(now);
    match outcome {
        Ok(notes) => {
            let json = serde_json::to_string(&notes).unwrap_or_else(|_| "[]".into());
            db(state, |c| {
                c.execute(
                    "UPDATE jobs SET state = 'done', result_json = ?2, audio_path = NULL, finished_at = ?3
                     WHERE id = ?1 AND state = 'running'",
                    params![id, json, now],
                )
            });
        }
        Err(reason) => {
            db(state, |c| {
                fail_and_refund(c, id, "failed", &reason, &["running"], now)
            });
        }
    }
}

fn transcribe_file(
    transcriber: &dyn Transcriber,
    audio_path: Option<&str>,
    progress: &Progress,
    id: &str,
) -> Result<Vec<TranscribedNote>, String> {
    let bytes = audio_path
        .and_then(|p| std::fs::read(p).ok())
        .ok_or_else(|| "the audio could not be read".to_string())?;
    let samples =
        wav::decode_16k_mono(&bytes).map_err(|_| "the audio could not be read".to_string())?;
    drop(bytes);
    let timeout = Duration::from_secs_f32(wav::duration_secs(&samples) * TIMEOUT_FACTOR);
    let start = Instant::now();
    let mut timed_out = false;
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| {
        transcriber.transcribe(&samples, &mut |done, total| {
            let percent = (done * 100 / total.max(1)).min(100) as u8;
            progress
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(id.to_string(), percent);
            // Only between chunks, and never after the last one: finished work is kept.
            if done < total && start.elapsed() > timeout {
                timed_out = true;
                return false;
            }
            true
        })
    }));
    if timed_out {
        return Err("timed out".into());
    }
    match result {
        Ok(Ok(notes)) => Ok(notes),
        Ok(Err(e)) => {
            log::error!("transcription failed: {e}");
            Err("the transcription failed".into())
        }
        Err(_) => {
            log::error!("transcription panicked");
            Err("the transcription failed".into())
        }
    }
}
