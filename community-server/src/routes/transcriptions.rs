use crate::AppState;
use crate::auth::{Signed, SignedUpload};
use crate::credits;
use crate::error::{ApiFail, ApiResult};
use crate::routes::scores::live_account;
use crate::transcribe::{self, MAX_SECS, MAX_WAV_BYTES, SILENCE_DBFS};
use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use community_proto::api::ApiErrorCode;
use community_proto::credits::{JobCreated, JobState};
use community_proto::wav;
use rusqlite::{Connection, OptionalExtension, params};

fn internal() -> ApiFail {
    ApiFail::new(ApiErrorCode::Unknown, "internal error")
}

/// Balance and queue checks, shared by the early check and the final transaction.
fn check_room(c: &Connection, key: &str, cost_secs: i64, queue_max: usize) -> ApiResult<()> {
    if credits::balance(c, key)? < cost_secs {
        return Err(ApiFail::new(
            ApiErrorCode::InsufficientCredits,
            "not enough minutes",
        ));
    }
    if transcribe::queued_count(c)? >= queue_max {
        return Err(ApiFail::new(
            ApiErrorCode::Busy,
            "transcription is busy, try again soon",
        ));
    }
    Ok(())
}

/// The job of an earlier upload with this id, as the first answer was.
fn existing_upload(c: &Connection, key: &str, upload_id: &str) -> ApiResult<Option<JobCreated>> {
    let row: Option<(String, i64, i64)> = c
        .query_row(
            "SELECT j.id, j.cost_secs, j.position_seq FROM uploads u JOIN jobs j ON j.id = u.job_id
             WHERE u.player_key = ?1 AND u.upload_id = ?2",
            params![key, upload_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let Some((id, cost_secs, seq)) = row else {
        return Ok(None);
    };
    let position = transcribe::position(c, seq)?;
    Ok(Some(JobCreated {
        id,
        cost_minutes: (cost_secs / 60) as u32,
        position,
    }))
}

/// A client-chosen upload id: short, plain characters.
fn upload_id(headers: &HeaderMap) -> Option<String> {
    let v = headers.get("x-upload-id")?.to_str().ok()?;
    (!v.is_empty() && v.len() <= 64 && v.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'))
        .then(|| v.to_string())
}

pub async fn create(
    State(state): State<AppState>,
    headers: HeaderMap,
    SignedUpload(s, _permit): SignedUpload,
) -> ApiResult<Json<JobCreated>> {
    let upload = upload_id(&headers);
    if let Some(u) = &upload {
        if let Some(job) = state.with_db(|c| existing_upload(c, &s.key, u))? {
            return Ok(Json(job));
        }
    }
    // 1. available
    if !state.transcription_available() {
        return Err(ApiFail::new(
            ApiErrorCode::TranscriptionUnavailable,
            "transcription is not available right now",
        ));
    }
    if s.body.len() > MAX_WAV_BYTES {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "recording is larger than 20 MB",
        ));
    }
    state.with_db(|c| live_account(c, &s.key))?;

    // 2-4. valid WAV, not too long, not silent. The cost comes from the real data size.
    let body = s.body.clone();
    let (samples, peak) = tokio::task::spawn_blocking(move || {
        wav::decode_16k_mono(&body).map(|v| {
            let peak = wav::peak_dbfs(&v);
            (v.len(), peak)
        })
    })
    .await
    .map_err(|_| internal())?
    .map_err(|e| ApiFail::new(ApiErrorCode::InvalidFile, e.to_string()))?;
    if samples > MAX_SECS * wav::SAMPLE_RATE as usize {
        return Err(ApiFail::new(
            ApiErrorCode::TooLong,
            "recordings may be at most 10 minutes",
        ));
    }
    if peak < SILENCE_DBFS {
        return Err(ApiFail::new(
            ApiErrorCode::NoAudio,
            "no sound found in the recording",
        ));
    }
    let cost_minutes = transcribe::cost_minutes(samples);
    let cost_secs = i64::from(cost_minutes) * 60;
    let queue_max = state.config.queue_max;

    // 5-6. balance and queue room (checked again below, atomically with the reservation)
    state.with_db(|c| check_room(c, &s.key, cost_secs, queue_max))?;

    // 7. write the audio, reserve the cost, enqueue
    let id = transcribe::new_job_id();
    let path = state.config.audio_dir().join(format!("{id}.wav"));
    tokio::fs::create_dir_all(state.config.audio_dir()).await?;
    tokio::fs::write(&path, &s.body).await?;
    let now = state.now();
    let path_str = path.to_string_lossy().to_string();
    let reserved = state.with_db(|c| {
        let tx = c.unchecked_transaction()?;
        // A parallel request with the same upload id may have won while this one validated.
        if let Some(u) = &upload {
            if let Some(job) = existing_upload(&tx, &s.key, u)? {
                return Ok(Err(job));
            }
        }
        check_room(&tx, &s.key, cost_secs, queue_max)?;
        let seq: i64 =
            tx.query_row("SELECT COALESCE(MAX(position_seq), 0) + 1 FROM jobs", [], |r| r.get(0))?;
        tx.execute(
            "INSERT INTO jobs(id, player_key, state, position_seq, cost_secs, audio_path, created_at)
             VALUES (?1, ?2, 'queued', ?3, ?4, ?5, ?6)",
            params![id, s.key, seq, cost_secs, path_str, now],
        )?;
        credits::add_entry(&tx, &s.key, -cost_secs, credits::JOB, Some(&id), now)?;
        if let Some(u) = &upload {
            tx.execute(
                "INSERT INTO uploads(player_key, upload_id, job_id, created_at) VALUES (?1, ?2, ?3, ?4)",
                params![s.key, u, id, now],
            )?;
        }
        let position = transcribe::position(&tx, seq)?;
        tx.commit()?;
        Ok(Ok(position))
    });
    let position = match reserved {
        Ok(Ok(p)) => p,
        Ok(Err(job)) => {
            let _ = tokio::fs::remove_file(&path).await;
            return Ok(Json(job));
        }
        Err(e) => {
            let _ = tokio::fs::remove_file(&path).await;
            return Err(e);
        }
    };
    if !state.enqueue(&id) {
        log::error!("could not queue job {id}");
        let _ = state.with_db(|c| {
            Ok(transcribe::fail_and_refund(
                c,
                &id,
                "failed",
                "the queue is not running",
                &["queued"],
                now,
            )?)
        });
        return Err(internal());
    }
    Ok(Json(JobCreated {
        id,
        cost_minutes,
        position,
    }))
}

fn owned_state(state: &AppState, key: &str, id: &str) -> ApiResult<JobState> {
    let progress = state.progress();
    state.with_db(|c| {
        let row = transcribe::job_row(c, id)?.filter(|r| r.player_key == key);
        let row = row.ok_or_else(ApiFail::not_found)?;
        Ok(transcribe::job_state(c, &progress, id, &row)?)
    })
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
    s: Signed,
) -> ApiResult<Json<JobState>> {
    owned_state(&state, &s.key, &id).map(Json)
}

/// Cancel a queued job (refunding it). A running or finished job is left as it is.
pub async fn cancel(
    State(state): State<AppState>,
    Path(id): Path<String>,
    s: Signed,
) -> ApiResult<Json<JobState>> {
    let now = state.now();
    state.with_db(|c| {
        let row = transcribe::job_row(c, &id)?.filter(|r| r.player_key == s.key);
        row.ok_or_else(ApiFail::not_found)?;
        transcribe::fail_and_refund(c, &id, "cancelled", "cancelled", &["queued"], now)?;
        Ok(())
    })?;
    owned_state(&state, &s.key, &id).map(Json)
}
