//! One-way follows.

use crate::AppState;
use crate::auth::Signed;
use crate::db;
use crate::error::{ApiFail, ApiResult};
use axum::Json;
use axum::extract::{Path, State};
use community_proto::api::{ApiErrorCode, PlayerSummary};
use rusqlite::{Connection, params};

pub const MAX_FOLLOWS: i64 = 500;

fn live_caller(c: &Connection, key: &str) -> ApiResult<()> {
    match db::account_by_key(c, key)? {
        Some(a) if a.deleted_at.is_none() && !a.banned => Ok(()),
        _ => Err(ApiFail::new(
            ApiErrorCode::NotFound,
            "create an account first",
        )),
    }
}

/// Key of a live, unbanned player.
fn target_key(c: &Connection, nickname: &str) -> ApiResult<String> {
    match db::account_by_nickname(c, nickname)? {
        Some(a) if a.deleted_at.is_none() && !a.banned => Ok(a.public_key),
        _ => Err(ApiFail::not_found()),
    }
}

pub async fn follow(
    State(state): State<AppState>,
    Path(nickname): Path<String>,
    s: Signed,
) -> ApiResult<Json<()>> {
    let now = state.now();
    state.with_db(|c| {
        live_caller(c, &s.key)?;
        let target = target_key(c, &nickname)?;
        if target == s.key {
            return Err(ApiFail::new(
                ApiErrorCode::NotOwner,
                "you cannot follow yourself",
            ));
        }
        let tx = c.unchecked_transaction()?;
        let already: bool = tx.query_row(
            "SELECT count(*) > 0 FROM follows WHERE follower_key = ?1 AND followee_key = ?2",
            params![s.key, target],
            |r| r.get(0),
        )?;
        if !already {
            let n: i64 = tx.query_row(
                "SELECT count(*) FROM follows WHERE follower_key = ?1",
                params![s.key],
                |r| r.get(0),
            )?;
            if n >= MAX_FOLLOWS {
                return Err(ApiFail::new(
                    ApiErrorCode::RateLimited,
                    "you follow too many players",
                ));
            }
            tx.execute(
                "INSERT INTO follows(follower_key, followee_key, created_at) VALUES (?1, ?2, ?3)",
                params![s.key, target, now],
            )?;
        }
        tx.commit()?;
        Ok(())
    })?;
    Ok(Json(()))
}

pub async fn unfollow(
    State(state): State<AppState>,
    Path(nickname): Path<String>,
    s: Signed,
) -> ApiResult<Json<()>> {
    state.with_db(|c| {
        let target = target_key(c, &nickname)?;
        c.execute(
            "DELETE FROM follows WHERE follower_key = ?1 AND followee_key = ?2",
            params![s.key, target],
        )?;
        Ok(())
    })?;
    Ok(Json(()))
}

pub async fn list(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Vec<PlayerSummary>>> {
    state.with_db(|c| {
        let mut st = c.prepare(
            "SELECT a.nickname FROM follows f JOIN accounts a ON a.public_key = f.followee_key
             WHERE f.follower_key = ?1 AND a.deleted_at IS NULL AND a.banned = 0
             ORDER BY a.nickname COLLATE NOCASE",
        )?;
        let rows = st.query_map(params![s.key], |r| {
            Ok(PlayerSummary {
                nickname: r.get(0)?,
                followed: true,
            })
        })?;
        Ok(Json(rows.collect::<rusqlite::Result<_>>()?))
    })
}
