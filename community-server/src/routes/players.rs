//! Player search, profiles and the feed.

use crate::AppState;
use crate::auth::{OptionalSigned, Signed};
use crate::db;
use crate::error::{ApiFail, ApiResult};
use crate::routes::items::VISIBLE;
use crate::routes::scores::rank_of;
use axum::Json;
use axum::extract::{Path, Query, State};
use community_proto::api::{BestSong, FeedItem, PlayerProfile, PlayerSummary};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;

pub const SEARCH_LIMIT: i64 = 20;
pub const BEST_SONGS: i64 = 5;
pub const FEED_ITEMS: i64 = 50;
pub const FEED_DAYS: i64 = 14;

#[derive(Deserialize, Default)]
pub struct SearchQuery {
    #[serde(default)]
    q: String,
}

fn escape_like(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

fn is_followed(c: &Connection, me: Option<&str>, target: &str) -> rusqlite::Result<bool> {
    match me {
        Some(me) => c.query_row(
            "SELECT count(*) > 0 FROM follows WHERE follower_key = ?1 AND followee_key = ?2",
            params![me, target],
            |r| r.get(0),
        ),
        None => Ok(false),
    }
}

pub async fn search(
    State(state): State<AppState>,
    Query(q): Query<SearchQuery>,
    OptionalSigned(signed): OptionalSigned,
) -> ApiResult<Json<Vec<PlayerSummary>>> {
    let term = q.q.trim().to_string();
    if term.is_empty() {
        return Ok(Json(vec![]));
    }
    let esc = escape_like(&term);
    let me = signed.map(|s| s.key);
    state.with_db(|c| {
        let mut st = c.prepare(
            "SELECT a.public_key, a.nickname FROM accounts a
             WHERE a.deleted_at IS NULL AND a.banned = 0 AND a.nickname LIKE ?1 ESCAPE '\\'
             ORDER BY (a.nickname LIKE ?2 ESCAPE '\\') DESC, a.nickname COLLATE NOCASE
             LIMIT ?3",
        )?;
        let rows: Vec<(String, String)> = st
            .query_map(
                params![format!("%{esc}%"), format!("{esc}%"), SEARCH_LIMIT],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?
            .collect::<rusqlite::Result<_>>()?;
        let mut out = Vec::with_capacity(rows.len());
        for (key, nickname) in rows {
            out.push(PlayerSummary {
                followed: is_followed(c, me.as_deref(), &key)?,
                nickname,
            });
        }
        Ok(Json(out))
    })
}

fn count(c: &Connection, sql: &str, key: &str) -> rusqlite::Result<u32> {
    c.query_row(sql, params![key], |r| r.get::<_, i64>(0))
        .map(|n| n as u32)
}

fn song_title(c: &Connection, song_id: &str) -> rusqlite::Result<Option<String>> {
    c.query_row(
        &format!(
            "SELECT i.title FROM items i JOIN accounts a ON a.public_key = i.uploader_key
             WHERE i.kind = 'song' AND i.id = ?1 AND {VISIBLE}"
        ),
        params![song_id],
        |r| r.get(0),
    )
    .optional()
}

pub async fn profile(
    State(state): State<AppState>,
    Path(nickname): Path<String>,
    OptionalSigned(signed): OptionalSigned,
) -> ApiResult<Json<PlayerProfile>> {
    let me = signed.map(|s| s.key);
    state.with_db(|c| {
        let acct = match db::account_by_nickname(c, &nickname)? {
            Some(a) if a.deleted_at.is_none() && !a.banned => a,
            _ => return Err(ApiFail::not_found()),
        };
        let key = &acct.public_key;
        let (level, current_streak, best_streak) = c
            .query_row(
                "SELECT level, current_streak, best_streak FROM player_stats WHERE player_key = ?1",
                params![key],
                |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get::<_, u32>(1)?,
                        r.get::<_, u32>(2)?,
                    ))
                },
            )
            .optional()?
            .unwrap_or((0, 0, 0));
        let followers = count(
            c,
            "SELECT count(*) FROM follows f JOIN accounts a ON a.public_key = f.follower_key
             WHERE f.followee_key = ?1 AND a.deleted_at IS NULL AND a.banned = 0",
            key,
        )?;
        let following = count(
            c,
            "SELECT count(*) FROM follows f JOIN accounts a ON a.public_key = f.followee_key
             WHERE f.follower_key = ?1 AND a.deleted_at IS NULL AND a.banned = 0",
            key,
        )?;
        let mut st = c.prepare(
            "SELECT song_id, score FROM scores WHERE player_key = ?1
             ORDER BY score DESC, played_at ASC, song_id ASC LIMIT ?2",
        )?;
        let top: Vec<(String, i64)> = st
            .query_map(params![key, BEST_SONGS], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut best = Vec::with_capacity(top.len());
        for (song_id, score) in top {
            best.push(BestSong {
                song_title: song_title(c, &song_id)?,
                rank: rank_of(c, &song_id, score as u64, None)?,
                score: score as u64,
                song_id,
            });
        }
        Ok(Json(PlayerProfile {
            nickname: acct.nickname.clone(),
            level,
            current_streak,
            best_streak,
            followers,
            following,
            best,
            followed: is_followed(c, me.as_deref(), key)?,
        }))
    })
}

pub async fn feed(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Vec<FeedItem>>> {
    let since = state.now() - FEED_DAYS * crate::limits::DAY;
    state.with_db(|c| {
        let mut st = c.prepare(
            "SELECT a.nickname, sc.song_id, sc.score, sc.rank_at_time, sc.played_at
             FROM follows f
             JOIN accounts a ON a.public_key = f.followee_key
             JOIN scores sc ON sc.player_key = f.followee_key
             WHERE f.follower_key = ?1 AND a.deleted_at IS NULL AND a.banned = 0
               AND sc.played_at >= ?2
             ORDER BY sc.played_at DESC, sc.song_id ASC LIMIT ?3",
        )?;
        let rows: Vec<(String, String, i64, u32, i64)> = st
            .query_map(params![s.key, since, FEED_ITEMS], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))
            })?
            .collect::<rusqlite::Result<_>>()?;
        let mut out = Vec::with_capacity(rows.len());
        for (nickname, song_id, score, rank_at_time, played_at) in rows {
            out.push(FeedItem {
                song_title: song_title(c, &song_id)?,
                nickname,
                song_id,
                score: score as u64,
                rank_at_time,
                played_at,
            });
        }
        Ok(Json(out))
    })
}
