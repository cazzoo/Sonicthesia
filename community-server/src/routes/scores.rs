//! Scores, per-song boards and player stats.

use crate::AppState;
use crate::auth::{OptionalSigned, Signed};
use crate::db;
use crate::error::{ApiFail, ApiResult};
use axum::Json;
use axum::extract::{Path, Query, State};
use community_proto::api::{
    ApiErrorCode, Board, BoardEntry, PlayerStats, Scope, ScoreAck, ScoreSubmit,
};
use community_proto::scores::check_plausible;
use rusqlite::{Connection, OptionalExtension, params, params_from_iter};
use serde::Deserialize;

pub const SCORES_PER_HOUR: u32 = 30;
pub const BOARD_TOP: usize = 10;

/// Players whose scores count: live accounts that are not banned.
pub const VISIBLE_PLAYER: &str = "a.deleted_at IS NULL AND a.banned = 0";

fn valid_song_id(id: &str) -> bool {
    id.len() == 64
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Keys of the live players `key` follows, plus `key` itself. `None` when they follow no one.
pub fn following_scope(c: &Connection, key: &str) -> rusqlite::Result<Option<Vec<String>>> {
    let mut st = c.prepare(
        "SELECT f.followee_key FROM follows f JOIN accounts a ON a.public_key = f.followee_key
         WHERE f.follower_key = ?1 AND a.deleted_at IS NULL AND a.banned = 0",
    )?;
    let mut keys: Vec<String> = st
        .query_map(params![key], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    if keys.is_empty() {
        return Ok(None);
    }
    keys.push(key.to_string());
    Ok(Some(keys))
}

fn scope_clause(scope_keys: Option<&[String]>) -> String {
    match scope_keys {
        None => String::new(),
        Some(k) => {
            let marks = vec!["?"; k.len()].join(",");
            format!(" AND s.player_key IN ({marks})")
        }
    }
}

/// 1 + the number of visible players (within `scope_keys`, if given) with a strictly higher score.
pub fn rank_of(
    c: &Connection,
    song_id: &str,
    score: u64,
    scope_keys: Option<&[String]>,
) -> rusqlite::Result<u32> {
    let sql = format!(
        "SELECT count(*) FROM scores s JOIN accounts a ON a.public_key = s.player_key
         WHERE s.song_id = ?1 AND s.score > ?2 AND {VISIBLE_PLAYER}{}",
        scope_clause(scope_keys)
    );
    let mut args: Vec<rusqlite::types::Value> =
        vec![song_id.to_string().into(), (score as i64).into()];
    args.extend(scope_keys.unwrap_or(&[]).iter().map(|k| k.clone().into()));
    let n: i64 = c.query_row(&sql, params_from_iter(args), |r| r.get(0))?;
    Ok(n as u32 + 1)
}

fn total_players(
    c: &Connection,
    song_id: &str,
    scope_keys: Option<&[String]>,
) -> rusqlite::Result<u32> {
    let sql = format!(
        "SELECT count(*) FROM scores s JOIN accounts a ON a.public_key = s.player_key
         WHERE s.song_id = ?1 AND {VISIBLE_PLAYER}{}",
        scope_clause(scope_keys)
    );
    let mut args: Vec<rusqlite::types::Value> = vec![song_id.to_string().into()];
    args.extend(scope_keys.unwrap_or(&[]).iter().map(|k| k.clone().into()));
    let n: i64 = c.query_row(&sql, params_from_iter(args), |r| r.get(0))?;
    Ok(n as u32)
}

pub(crate) fn live_account(c: &Connection, key: &str) -> ApiResult<()> {
    match db::account_by_key(c, key)? {
        Some(a) if a.deleted_at.is_none() && !a.banned => Ok(()),
        _ => Err(ApiFail::new(
            ApiErrorCode::NotFound,
            "create an account first",
        )),
    }
}

pub async fn submit(State(state): State<AppState>, s: Signed) -> ApiResult<Json<ScoreAck>> {
    let req: ScoreSubmit = serde_json::from_slice(&s.body)
        .map_err(|_| ApiFail::new(ApiErrorCode::InvalidScore, "malformed score"))?;
    let now = state.now();
    if !valid_song_id(&req.song_id) {
        return Err(ApiFail::new(ApiErrorCode::InvalidScore, "invalid song id"));
    }
    check_plausible(&req, now).map_err(|c| ApiFail::new(c, "implausible score"))?;
    state.with_db(|c| live_account(c, &s.key))?;
    if !state.limiter().allow_score(&s.key, now, SCORES_PER_HOUR) {
        return Err(ApiFail::new(
            ApiErrorCode::RateLimited,
            "too many scores this hour",
        ));
    }
    state.with_db(|c| {
        let tx = c.unchecked_transaction()?;
        let prev: Option<i64> = tx
            .query_row(
                "SELECT score FROM scores WHERE song_id = ?1 AND player_key = ?2",
                params![req.song_id, s.key],
                |r| r.get(0),
            )
            .optional()?;
        let improved = prev.is_none_or(|p| req.score as i64 > p);
        let best = if improved {
            req.score
        } else {
            prev.unwrap_or(0) as u64
        };
        let rank = rank_of(&tx, &req.song_id, best, None)?;
        if improved {
            tx.execute(
                "INSERT OR REPLACE INTO scores(song_id, player_key, score, accuracy, stars,
                    max_streak, notes_hit, notes_total, duration_secs, played_at, rank_at_time)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![
                    req.song_id,
                    s.key,
                    req.score as i64,
                    req.accuracy as f64,
                    req.stars,
                    req.max_streak,
                    req.notes_hit,
                    req.notes_total,
                    req.duration_secs as f64,
                    req.played_at,
                    rank
                ],
            )?;
        }
        // The caller's own row is now in the table, so the global count includes them.
        let total = total_players(&tx, &req.song_id, None)?;
        let following_rank = match following_scope(&tx, &s.key)? {
            Some(keys) => Some(rank_of(&tx, &req.song_id, best, Some(&keys))?),
            None => None,
        };
        tx.commit()?;
        Ok(Json(ScoreAck {
            improved,
            rank,
            total_players: total,
            following_rank,
        }))
    })
}

#[derive(Deserialize, Default)]
pub struct BoardQuery {
    #[serde(default)]
    scope: Scope,
}

struct Row {
    entry: BoardEntry,
}

fn read_rows(
    c: &Connection,
    song_id: &str,
    scope_keys: Option<&[String]>,
    limit: Option<usize>,
    only_key: Option<&str>,
) -> rusqlite::Result<Vec<Row>> {
    let mut sql = format!(
        "SELECT s.player_key, a.nickname, s.score, s.accuracy, s.stars, s.played_at
         FROM scores s JOIN accounts a ON a.public_key = s.player_key
         WHERE s.song_id = ?1 AND {VISIBLE_PLAYER}{}",
        scope_clause(scope_keys)
    );
    let mut args: Vec<rusqlite::types::Value> = vec![song_id.to_string().into()];
    args.extend(scope_keys.unwrap_or(&[]).iter().map(|k| k.clone().into()));
    if let Some(k) = only_key {
        sql.push_str(&format!(" AND s.player_key = ?{}", args.len() + 1));
        args.push(k.to_string().into());
    }
    sql.push_str(" ORDER BY s.score DESC, s.played_at ASC, s.player_key ASC");
    if let Some(l) = limit {
        sql.push_str(&format!(" LIMIT {l}"));
    }
    let mut st = c.prepare(&sql)?;
    let rows = st.query_map(params_from_iter(args), |r| {
        Ok(Row {
            entry: BoardEntry {
                rank: 0,
                nickname: r.get(1)?,
                score: r.get::<_, i64>(2)? as u64,
                accuracy: r.get::<_, f64>(3)? as f32,
                stars: r.get::<_, i64>(4)? as u8,
                played_at: r.get(5)?,
            },
        })
    })?;
    rows.collect()
}

pub async fn board(
    State(state): State<AppState>,
    Path(song_id): Path<String>,
    Query(q): Query<BoardQuery>,
    OptionalSigned(signed): OptionalSigned,
) -> ApiResult<Json<Board>> {
    if !valid_song_id(&song_id) {
        return Err(ApiFail::not_found());
    }
    let key = signed.map(|s| s.key);
    if q.scope == Scope::Following && key.is_none() {
        return Err(ApiFail::new(
            ApiErrorCode::BadSignature,
            "sign in to see the following board",
        ));
    }
    state.with_db(|c| {
        let keys = match (q.scope, &key) {
            (Scope::Following, Some(k)) => {
                // Following nobody still shows the caller's own entry.
                Some(following_scope(c, k)?.unwrap_or_else(|| vec![k.clone()]))
            }
            _ => None,
        };
        let scope = keys.as_deref();
        let mut top = read_rows(c, &song_id, scope, Some(BOARD_TOP), None)?;
        // Ranks: ties share the rank of the first of the run (rows are sorted by score).
        let mut last: Option<(u64, u32)> = None;
        for (i, r) in top.iter_mut().enumerate() {
            r.entry.rank = match last {
                Some((sc, rk)) if sc == r.entry.score => rk,
                _ => i as u32 + 1,
            };
            last = Some((r.entry.score, r.entry.rank));
        }
        let me = match &key {
            Some(k) => match read_rows(c, &song_id, scope, None, Some(k))?.pop() {
                Some(mut r) => {
                    r.entry.rank = rank_of(c, &song_id, r.entry.score, scope)?;
                    Some(r.entry)
                }
                None => None,
            },
            None => None,
        };
        let total = total_players(c, &song_id, scope)?;
        Ok(Json(Board {
            top: top.into_iter().map(|r| r.entry).collect(),
            me,
            total_players: total,
        }))
    })
}

pub async fn put_stats(State(state): State<AppState>, s: Signed) -> ApiResult<Json<()>> {
    let st: PlayerStats = serde_json::from_slice(&s.body)
        .map_err(|_| ApiFail::new(ApiErrorCode::InvalidFile, "malformed stats"))?;
    let now = state.now();
    state.with_db(|c| {
        live_account(c, &s.key)?;
        c.execute(
            "INSERT INTO player_stats(player_key, level, current_streak, best_streak, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(player_key) DO UPDATE SET level = excluded.level,
                current_streak = excluded.current_streak, best_streak = excluded.best_streak,
                updated_at = excluded.updated_at",
            params![s.key, st.level, st.current_streak, st.best_streak, now],
        )?;
        Ok(())
    })?;
    Ok(Json(()))
}
