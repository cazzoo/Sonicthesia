//! Operator commands. Each is a plain function on a connection so tests need no subprocess.

use crate::config::Config;
use crate::db;
use crate::routes::reports::kind_str;
use community_proto::api::ItemKind;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakedownReason {
    Copyright,
    Offensive,
    Other,
}

impl TakedownReason {
    pub fn as_str(self) -> &'static str {
        match self {
            TakedownReason::Copyright => "copyright",
            TakedownReason::Offensive => "offensive",
            TakedownReason::Other => "other",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenReport {
    pub id: i64,
    pub kind: String,
    pub item_id: String,
    pub reason: String,
    pub note: String,
    pub created_at: i64,
}

pub fn open_reports(c: &Connection) -> rusqlite::Result<Vec<OpenReport>> {
    let mut st = c.prepare(
        "SELECT id, kind, item_id, reason, note, created_at FROM reports
         WHERE closed_at IS NULL ORDER BY id",
    )?;
    let rows = st.query_map([], |r| {
        Ok(OpenReport {
            id: r.get(0)?,
            kind: r.get(1)?,
            item_id: r.get(2)?,
            reason: r.get(3)?,
            note: r.get(4)?,
            created_at: r.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn set_hidden(c: &Connection, kind: ItemKind, id: &str, hidden: bool) -> Result<(), String> {
    let n = c
        .execute(
            "UPDATE items SET hidden = ?3 WHERE kind = ?1 AND id = ?2",
            params![kind_str(kind), id, hidden as i64],
        )
        .map_err(|e| e.to_string())?;
    if n == 0 {
        Err(format!("no such {} '{id}'", kind_str(kind)))
    } else {
        Ok(())
    }
}

/// Take an item down: keep its row (the record), remove its file, strike its hash so it cannot
/// come back, close its reports, and block repeat copyright offenders.
pub fn takedown(
    c: &Connection,
    data_dir: &Path,
    now: i64,
    kind: ItemKind,
    id: &str,
    reason: TakedownReason,
    note: Option<&str>,
    copyright_strikes_to_block: u32,
) -> Result<(), String> {
    let e = |e: rusqlite::Error| e.to_string();
    let tx = c.unchecked_transaction().map_err(e)?;
    let row: Option<(String, String, Option<i64>)> = tx
        .query_row(
            "SELECT file_sha, uploader_key, taken_down_at FROM items WHERE kind = ?1 AND id = ?2",
            params![kind_str(kind), id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(e)?;
    let Some((sha, uploader, done)) = row else {
        return Err(format!("no such {} '{id}'", kind_str(kind)));
    };
    if done.is_some() {
        return Err("already taken down".into());
    }
    tx.execute(
        "UPDATE items SET taken_down_at = ?3, takedown_reason = ?4, takedown_note = ?5
         WHERE kind = ?1 AND id = ?2",
        params![kind_str(kind), id, now, reason.as_str(), note],
    )
    .map_err(e)?;
    tx.execute(
        "INSERT OR IGNORE INTO struck(file_sha, kind, taken_down_at) VALUES (?1, ?2, ?3)",
        params![sha, kind_str(kind), now],
    )
    .map_err(e)?;
    tx.execute(
        "UPDATE reports SET closed_at = ?3 WHERE kind = ?1 AND item_id = ?2 AND closed_at IS NULL",
        params![kind_str(kind), id, now],
    )
    .map_err(e)?;
    // A struck file leaves every personal space with it.
    tx.execute("DELETE FROM space_songs WHERE sha = ?1", params![sha])
        .map_err(e)?;
    if reason == TakedownReason::Copyright {
        let strikes: i64 = tx
            .query_row(
                "SELECT count(*) FROM items WHERE uploader_key = ?1
                 AND taken_down_at IS NOT NULL AND takedown_reason = 'copyright'",
                params![uploader],
                |r| r.get(0),
            )
            .map_err(e)?;
        if strikes >= copyright_strikes_to_block as i64 {
            tx.execute(
                "UPDATE accounts SET upload_blocked = 1 WHERE public_key = ?1",
                params![uploader],
            )
            .map_err(e)?;
        }
    }
    let shared: bool = tx
        .query_row(
            "SELECT count(*) > 0 FROM items WHERE file_sha = ?1 AND taken_down_at IS NULL",
            params![sha],
            |r| r.get(0),
        )
        .map_err(e)?;
    tx.commit().map_err(e)?;
    if !shared {
        match std::fs::remove_file(data_dir.join("files").join(&sha)) {
            Ok(()) => {}
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(format!("could not delete file: {err}")),
        }
    }
    Ok(())
}

pub fn set_banned(c: &Connection, nickname: &str, banned: bool) -> Result<(), String> {
    let nick = nickname.to_ascii_lowercase();
    let n = if banned {
        c.execute(
            "UPDATE accounts SET banned = 1 WHERE nickname = ?1",
            params![nick],
        )
    } else {
        c.execute(
            "UPDATE accounts SET banned = 0, upload_blocked = 0 WHERE nickname = ?1",
            params![nick],
        )
    }
    .map_err(|e| e.to_string())?;
    if n == 0 {
        Err(format!("no such account '{nickname}'"))
    } else {
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ScoreRow {
    pub song_id: String,
    pub score: u64,
    pub accuracy: f32,
    pub played_at: i64,
}

fn account_key(c: &Connection, nickname: &str) -> Result<String, String> {
    db::account_by_nickname(c, nickname)
        .map_err(|e| e.to_string())?
        .map(|a| a.public_key)
        .ok_or_else(|| format!("no such account '{nickname}'"))
}

/// A player's stored best scores, highest first.
pub fn scores(c: &Connection, nickname: &str) -> Result<Vec<ScoreRow>, String> {
    let key = account_key(c, nickname)?;
    let mut st = c
        .prepare(
            "SELECT song_id, score, accuracy, played_at FROM scores WHERE player_key = ?1
             ORDER BY score DESC, song_id",
        )
        .map_err(|e| e.to_string())?;
    let rows = st
        .query_map(params![key], |r| {
            Ok(ScoreRow {
                song_id: r.get(0)?,
                score: r.get::<_, i64>(1)? as u64,
                accuracy: r.get::<_, f64>(2)? as f32,
                played_at: r.get(3)?,
            })
        })
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<_>>()
        .map_err(|e| e.to_string())
}

/// Remove a player's scores (all, or one song). Returns how many were removed.
pub fn scores_remove(c: &Connection, nickname: &str, song: Option<&str>) -> Result<usize, String> {
    let key = account_key(c, nickname)?;
    let n = match song {
        Some(s) => c.execute(
            "DELETE FROM scores WHERE player_key = ?1 AND song_id = ?2",
            params![key, s],
        ),
        None => c.execute("DELETE FROM scores WHERE player_key = ?1", params![key]),
    }
    .map_err(|e| e.to_string())?;
    Ok(n)
}

/// A player's credit balance in seconds.
pub fn credits(c: &Connection, nickname: &str) -> Result<i64, String> {
    let key = account_key(c, nickname)?;
    crate::credits::balance(c, &key).map_err(|e| e.to_string())
}

/// Add (or, if negative, remove) minutes. Never idempotent: each call is one entry.
pub fn credits_grant(
    c: &Connection,
    now: i64,
    nickname: &str,
    minutes: i64,
    note: Option<&str>,
) -> Result<i64, String> {
    let key = account_key(c, nickname)?;
    c.execute(
        "INSERT INTO credit_ledger(player_key, delta_secs, reason, ref, note, created_at)
         VALUES (?1, ?2, 'admin', NULL, ?3, ?4)",
        params![key, minutes * 60, note, now],
    )
    .map_err(|e| e.to_string())?;
    crate::credits::balance(c, &key).map_err(|e| e.to_string())
}

pub fn open_db(config: &Config) -> Result<Connection, String> {
    std::fs::create_dir_all(config.files_dir()).map_err(|e| e.to_string())?;
    db::open(&config.db_path()).map_err(|e| e.to_string())
}
