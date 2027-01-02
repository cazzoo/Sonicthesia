//! The private songs of an account and the places they take.

#![allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers

use crate::AppState;
use crate::auth::Signed;
use crate::credits;
use crate::error::{ApiFail, ApiResult};
use crate::routes::devices::space_account;
use crate::routes::items::{VISIBLE, catalogue_uploader, read_multipart, remove_file_if_unused};
use crate::routes::sync;
use crate::validate;
use axum::Json;
use axum::extract::{Path, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use community_proto::api::ApiErrorCode;
use community_proto::ids::song_id;
use community_proto::space::{BuyPlaces, SpaceInfo, SpaceSong, SpaceSongMeta};
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};

pub const MAX_SONGS: i64 = 1000;
pub const CHANGES_PER_DAY: u32 = 200;

fn songs(c: &Connection, key: &str) -> rusqlite::Result<Vec<SpaceSong>> {
    // Who shares it is computed at read time: a song starts to count when the catalogue
    // drops it.
    let mut st = c.prepare(&format!(
        "SELECT p.sha, p.title, p.subtitle, p.size, p.added_at,
             (SELECT a.nickname FROM items i JOIN accounts a ON a.public_key = i.uploader_key
              WHERE i.kind = 'song' AND i.file_sha = p.sha AND {VISIBLE} LIMIT 1)
         FROM space_songs p WHERE p.account_key = ?1 ORDER BY p.added_at, p.sha"
    ))?;
    st.query_map(params![key], |r| {
        let shared_by: Option<String> = r.get(5)?;
        Ok(SpaceSong {
            id: r.get(0)?,
            title: r.get(1)?,
            subtitle: r.get(2)?,
            size: r.get::<_, i64>(3)? as u64,
            added_at: r.get(4)?,
            from_catalogue: shared_by.is_some(),
            shared_by,
        })
    })?
    .collect()
}

fn places_total(state: &AppState, c: &Connection, key: &str) -> rusqlite::Result<u32> {
    let bought: i64 = c.query_row(
        "SELECT COALESCE(SUM(places), 0) FROM space_places WHERE account_key = ?1",
        params![key],
        |r| r.get(0),
    )?;
    let free = i64::from(state.config.space.free_places);
    Ok(u32::try_from(free + bought).unwrap_or(u32::MAX))
}

fn places_used(songs: &[SpaceSong]) -> u32 {
    songs.iter().filter(|s| !s.from_catalogue).count() as u32
}

fn pack_cost_secs(state: &AppState) -> i64 {
    let space = &state.config.space;
    i64::from(space.pack_places) * i64::from(space.place_cost_minutes) * 60
}

fn grant_free(state: &AppState, c: &Connection, key: &str) -> rusqlite::Result<()> {
    let free = i64::from(state.config.free_minutes) * 60;
    credits::grant_free_once(c, key, free, state.now())?;
    Ok(())
}

/// The whole space of an account, after granting the free credits like `/v1/credits`.
fn space_info(state: &AppState, c: &Connection, key: &str) -> ApiResult<SpaceInfo> {
    grant_free(state, c, key)?;
    let songs = songs(c, key)?;
    Ok(SpaceInfo {
        places_used: places_used(&songs),
        places_total: places_total(state, c, key)?,
        pack_places: state.config.space.pack_places,
        pack_cost_secs: pack_cost_secs(state),
        balance_secs: credits::balance(c, key)?,
        songs,
    })
}

fn has_song(c: &Connection, key: &str, sha: &str) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT count(*) > 0 FROM space_songs WHERE account_key = ?1 AND sha = ?2",
        params![key, sha],
        |r| r.get(0),
    )
}

fn is_struck(c: &Connection, sha: &str) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT count(*) > 0 FROM struck WHERE file_sha = ?1",
        params![sha],
        |r| r.get(0),
    )
}

/// Add a song that is not there yet, if the limits allow. Call inside a write transaction.
fn insert_song(
    state: &AppState,
    c: &Connection,
    key: &str,
    sha: &str,
    meta: &SpaceSongMeta,
    size: u64,
) -> ApiResult<()> {
    let now = state.now();
    if state.limiter().space_changes_today(key, now) >= CHANGES_PER_DAY {
        return Err(ApiFail::new(
            ApiErrorCode::RateLimited,
            "daily limit of changes to your space reached",
        ));
    }
    let songs = songs(c, key)?;
    if songs.len() as i64 >= MAX_SONGS {
        return Err(ApiFail::new(
            ApiErrorCode::TooLarge,
            "a space holds at most 1000 songs",
        ));
    }
    if catalogue_uploader(c, sha)?.is_none() && places_used(&songs) >= places_total(state, c, key)?
    {
        return Err(ApiFail::new(ApiErrorCode::SpaceFull, "your space is full"));
    }
    c.execute(
        "INSERT INTO space_songs(account_key, sha, title, subtitle, size, added_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![key, sha, meta.title.trim(), meta.subtitle, size as i64, now],
    )?;
    Ok(())
}

fn check_song_meta(state: &AppState, meta: &SpaceSongMeta) -> ApiResult<()> {
    let max = state.config.limits.max_title_chars;
    if meta.title.trim().is_empty()
        || meta.title.chars().count() > max
        || meta.subtitle.chars().count() > max
    {
        return Err(ApiFail::new(
            ApiErrorCode::InvalidFile,
            format!("title must be 1-{max} characters and subtitle at most {max}"),
        ));
    }
    Ok(())
}

pub async fn get(State(state): State<AppState>, s: Signed) -> ApiResult<Json<SpaceInfo>> {
    let now = state.now();
    state.with_db(|c| {
        space_account(c, &s, now)?;
        space_info(&state, c, &s.key).map(Json)
    })
}

pub async fn upload(State(state): State<AppState>, s: Signed) -> ApiResult<Json<SpaceInfo>> {
    let now = state.now();
    state.with_db(|c| space_account(c, &s, now))?;
    let (meta, bytes) = read_multipart::<SpaceSongMeta>(&s).await?;
    check_song_meta(&state, &meta)?;
    let limits = state.config.limits.clone();
    let (checked, bytes) =
        tokio::task::spawn_blocking(move || (validate::check_midi(&bytes, &limits), bytes))
            .await
            .map_err(|_| ApiFail::new(ApiErrorCode::Unknown, "internal error"))?;
    checked?;
    let sha = song_id(&bytes);
    state.with_db(|c| {
        // Immediate: an operator's takedown (another process) cannot slip between check and insert.
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        if is_struck(&tx, &sha)? {
            return Err(ApiFail::new(
                ApiErrorCode::Struck,
                "this file was removed after a takedown",
            ));
        }
        let added = !has_song(&tx, &s.key, &sha)?;
        if added {
            insert_song(&state, &tx, &s.key, &sha, &meta, bytes.len() as u64)?;
            // The file lands before the row commits; an orphan file is harmless.
            state.write_file(&sha, &bytes)?;
        }
        let info = space_info(&state, &tx, &s.key)?;
        tx.commit()?;
        if added {
            state.limiter().count_space_change(&s.key, now);
        }
        Ok(Json(info))
    })
}

/// Keep a catalogue song in the space, without uploading it.
pub async fn pick(
    State(state): State<AppState>,
    Path(sha): Path<String>,
    s: Signed,
) -> ApiResult<Json<SpaceInfo>> {
    let meta: SpaceSongMeta = serde_json::from_slice(&s.body).map_err(|_| {
        ApiFail::new(
            ApiErrorCode::InvalidFile,
            "expected {\"title\": ..., \"subtitle\": ...}",
        )
    })?;
    check_song_meta(&state, &meta)?;
    let sha = sha.to_ascii_lowercase();
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        let added = !has_song(&tx, &s.key, &sha)?;
        if added {
            // A catalogue song is never struck: takedown hides it and strikes it at once.
            if catalogue_uploader(&tx, &sha)?.is_none() {
                return Err(ApiFail::not_found());
            }
            let size = std::fs::metadata(state.file_path(&sha))?.len();
            insert_song(&state, &tx, &s.key, &sha, &meta, size)?;
        }
        let info = space_info(&state, &tx, &s.key)?;
        tx.commit()?;
        if added {
            state.limiter().count_space_change(&s.key, now);
        }
        Ok(Json(info))
    })
}

pub async fn file(
    State(state): State<AppState>,
    Path(sha): Path<String>,
    s: Signed,
) -> ApiResult<Response> {
    let sha = sha.to_ascii_lowercase();
    let now = state.now();
    state.with_db(|c| {
        space_account(c, &s, now)?;
        if !has_song(c, &s.key, &sha)? || is_struck(c, &sha)? {
            return Err(ApiFail::not_found());
        }
        Ok(())
    })?;
    let bytes = match tokio::fs::read(state.file_path(&sha)).await {
        Ok(b) => b,
        // Removed since the check.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Err(ApiFail::not_found()),
        Err(e) => return Err(e.into()),
    };
    Ok(([(CONTENT_TYPE, "audio/midi")], bytes).into_response())
}

pub async fn remove(
    State(state): State<AppState>,
    Path(sha): Path<String>,
    s: Signed,
) -> ApiResult<Json<SpaceInfo>> {
    let sha = sha.to_ascii_lowercase();
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        let n = tx.execute(
            "DELETE FROM space_songs WHERE account_key = ?1 AND sha = ?2",
            params![s.key, sha],
        )?;
        if n == 0 {
            return Err(ApiFail::not_found());
        }
        let info = space_info(&state, &tx, &s.key)?;
        tx.commit()?;
        // Still under the database lock, so nobody can start to use the file meanwhile.
        remove_file_if_unused(&state, c, &sha);
        Ok(Json(info))
    })
}

/// Delete the records and songs of an account. Returns the files that may now be unused: give
/// them to `remove_file_if_unused` once the transaction is committed.
pub(crate) fn drop_content(c: &Connection, key: &str) -> rusqlite::Result<Vec<String>> {
    let shas = c
        .prepare("SELECT sha FROM space_songs WHERE account_key = ?1")?
        .query_map(params![key], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    c.execute(
        "DELETE FROM space_songs WHERE account_key = ?1",
        params![key],
    )?;
    c.execute(
        "DELETE FROM sync_records WHERE account_key = ?1",
        params![key],
    )?;
    Ok(shas)
}

/// Delete the online space. The account, its credits, bought places and computers stay.
pub async fn delete_space(State(state): State<AppState>, s: Signed) -> ApiResult<Json<()>> {
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        let shas = drop_content(&tx, &s.key)?;
        // A new epoch, so that no computer uploads everything again by itself.
        sync::replace_epoch(&tx, &s.key)?;
        tx.commit()?;
        for sha in shas {
            remove_file_if_unused(&state, c, &sha);
        }
        Ok(Json(()))
    })
}

pub async fn buy_places(State(state): State<AppState>, s: Signed) -> ApiResult<Json<SpaceInfo>> {
    let bad = || ApiFail::new(ApiErrorCode::InvalidFile, "expected {\"request_id\": ...}");
    let req: BuyPlaces = serde_json::from_slice(&s.body).map_err(|_| bad())?;
    let id = req.request_id;
    if id.is_empty() || id.len() > 64 || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
    {
        return Err(bad());
    }
    let now = state.now();
    let cost = pack_cost_secs(&state);
    state.with_db(|c| {
        // Any error below rolls back everything, the free grant included.
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        let done: Option<i64> = tx
            .query_row(
                "SELECT id FROM space_places WHERE account_key = ?1 AND request_id = ?2",
                params![s.key, id],
                |r| r.get(0),
            )
            .optional()?;
        if done.is_none() {
            grant_free(&state, &tx, &s.key)?;
            if credits::balance(&tx, &s.key)? < cost {
                return Err(ApiFail::new(
                    ApiErrorCode::InsufficientCredits,
                    "not enough credits",
                ));
            }
            let reference = format!("{}:{id}", s.key);
            credits::add_entry(&tx, &s.key, -cost, credits::PLACES, Some(&reference), now)?;
            tx.execute(
                "INSERT INTO space_places(account_key, places, request_id, created_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![s.key, state.config.space.pack_places, id, now],
            )?;
        }
        let info = space_info(&state, &tx, &s.key)?;
        tx.commit()?;
        Ok(Json(info))
    })
}
