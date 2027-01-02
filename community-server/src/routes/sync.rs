//! `POST /v1/sync`: the records of a personal space. Bodies are stored, never read.

#![allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers

use crate::AppState;
use crate::auth::SignedSync;
use crate::error::{ApiFail, ApiResult};
use crate::routes::devices::space_account;
use axum::Json;
use axum::extract::State;
use community_proto::api::ApiErrorCode;
use community_proto::sync::{Accepted, PushRecord, Record, SyncRequest, SyncResponse};
use data_encoding::HEXLOWER;
use rand::RngCore;
use rand::rngs::OsRng;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use std::collections::HashSet;

/// Body limit of the route, and so of one push.
pub const MAX_PUSH_BYTES: usize = 2 * 1024 * 1024;
const MAX_PUSH_RECORDS: usize = 500;
const MAX_PAGE_RECORDS: usize = 500;
const MAX_PAGE_BYTES: usize = 2 * 1024 * 1024;
const MAX_BODY_BYTES: usize = 256 * 1024;
const MAX_ACCOUNT_BYTES: i64 = 64 * 1024 * 1024;
const MAX_ACCOUNT_RECORDS: i64 = 100_000;

fn new_epoch() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    HEXLOWER.encode(&bytes)
}

/// The space starts over under a new epoch. The caller has removed the records.
pub(crate) fn replace_epoch(c: &Connection, key: &str) -> rusqlite::Result<()> {
    c.execute(
        "INSERT INTO sync_state(account_key, rev, bytes, epoch) VALUES (?1, 0, 0, ?2)
         ON CONFLICT(account_key) DO UPDATE SET rev = 0, bytes = 0, epoch = ?2",
        params![key, new_epoch()],
    )?;
    Ok(())
}

fn too_large(what: &str) -> ApiFail {
    ApiFail::new(ApiErrorCode::TooLarge, what)
}

fn check(push: &[PushRecord]) -> ApiResult<()> {
    if push.len() > MAX_PUSH_RECORDS {
        return Err(too_large("at most 500 records per push"));
    }
    for p in push {
        let collection_ok = (1..=24).contains(&p.collection.len())
            && p.collection
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b == b'_');
        let id_ok =
            (1..=200).contains(&p.id.chars().count()) && !p.id.chars().any(char::is_control);
        if !collection_ok || !id_ok || p.body.len() > MAX_BODY_BYTES {
            return Err(too_large("invalid or oversized record"));
        }
    }
    Ok(())
}

fn record(c: &Connection, key: &str, p: &PushRecord) -> rusqlite::Result<Option<Record>> {
    c.query_row(
        "SELECT rev, body, deleted FROM sync_records
         WHERE account_key = ?1 AND collection = ?2 AND id = ?3",
        params![key, p.collection, p.id],
        |r| {
            Ok(Record {
                collection: p.collection.clone(),
                id: p.id.clone(),
                rev: r.get(0)?,
                body: r.get(1)?,
                deleted: r.get(2)?,
            })
        },
    )
    .optional()
}

/// One page of the records after `since`, without those in `skip`, and whether it was cut.
fn changes(
    c: &Connection,
    key: &str,
    since: i64,
    skip: &HashSet<(&str, &str)>,
) -> rusqlite::Result<(Vec<Record>, bool)> {
    let mut st = c.prepare(
        "SELECT collection, id, rev, body, deleted FROM sync_records
         WHERE account_key = ?1 AND rev > ?2 ORDER BY rev",
    )?;
    let mut rows = st.query(params![key, since])?;
    let mut page = Vec::new();
    let mut bytes = 0;
    while let Some(r) = rows.next()? {
        let rec = Record {
            collection: r.get(0)?,
            id: r.get(1)?,
            rev: r.get(2)?,
            body: r.get(3)?,
            deleted: r.get(4)?,
        };
        if skip.contains(&(rec.collection.as_str(), rec.id.as_str())) {
            continue;
        }
        let size = rec.collection.len() + rec.id.len() + rec.body.len();
        if page.len() == MAX_PAGE_RECORDS || (!page.is_empty() && bytes + size > MAX_PAGE_BYTES) {
            return Ok((page, true));
        }
        bytes += size;
        page.push(rec);
    }
    Ok((page, false))
}

/// Judge the pushes and collect the changes. Any error must roll the transaction back.
fn exchange(c: &Connection, key: &str, req: &SyncRequest, now: i64) -> ApiResult<SyncResponse> {
    c.execute(
        "INSERT OR IGNORE INTO sync_state(account_key, rev, bytes, epoch) VALUES (?1, 0, 0, ?2)",
        params![key, new_epoch()],
    )?;
    let (mut rev, mut bytes, epoch): (i64, i64, String) = c.query_row(
        "SELECT rev, bytes, epoch FROM sync_state WHERE account_key = ?1",
        params![key],
        |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
    )?;
    if req.epoch.as_ref().map_or(req.since != 0, |e| *e != epoch) {
        return Err(ApiFail::new(
            ApiErrorCode::SpaceReset,
            "your online space was deleted",
        ));
    }

    let mut accepted = Vec::new();
    let mut conflicts = Vec::new();
    let mut conflict_bytes = 0;
    let mut judged = 0;
    for p in &req.push {
        // A full answer: what is left is neither judged nor written, and gets sent again.
        if conflict_bytes >= MAX_PAGE_BYTES {
            break;
        }
        judged += 1;
        let current = record(c, key, p)?;
        if current.as_ref().map_or(0, |r| r.rev) != p.base_rev {
            conflict_bytes += current.as_ref().map_or(0, |r| r.body.len());
            // Revision 0 says the server has no such record.
            conflicts.push(current.unwrap_or_else(|| Record {
                collection: p.collection.clone(),
                id: p.id.clone(),
                rev: 0,
                body: String::new(),
                deleted: false,
            }));
            continue;
        }
        rev += 1;
        bytes += p.body.len() as i64 - current.map_or(0, |r| r.body.len() as i64);
        c.execute(
            "INSERT INTO sync_records(account_key, collection, id, rev, body, deleted, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(account_key, collection, id)
             DO UPDATE SET rev = ?4, body = ?5, deleted = ?6, updated_at = ?7",
            params![key, p.collection, p.id, rev, p.body, p.deleted, now],
        )?;
        accepted.push(Accepted {
            collection: p.collection.clone(),
            id: p.id.clone(),
            rev,
        });
    }
    if !accepted.is_empty() {
        let records: i64 = c.query_row(
            "SELECT count(*) FROM sync_records WHERE account_key = ?1",
            params![key],
            |r| r.get(0),
        )?;
        if bytes > MAX_ACCOUNT_BYTES || records > MAX_ACCOUNT_RECORDS {
            return Err(too_large("your space holds too much data"));
        }
        c.execute(
            "UPDATE sync_state SET rev = ?2, bytes = ?3 WHERE account_key = ?1",
            params![key, rev, bytes],
        )?;
    }

    let skip = req.push[..judged]
        .iter()
        .map(|p| (p.collection.as_str(), p.id.as_str()))
        .collect();
    let (changes, more) = changes(c, key, req.since, &skip)?;
    // A cut page ends at its last record, never past one not returned yet.
    let rev = match changes.last() {
        Some(last) if more => last.rev,
        _ => rev,
    };
    Ok(SyncResponse {
        rev,
        epoch,
        accepted,
        conflicts,
        changes,
        more,
    })
}

pub async fn sync(
    State(state): State<AppState>,
    SignedSync(s, _permit): SignedSync,
) -> ApiResult<Json<SyncResponse>> {
    let req: SyncRequest = serde_json::from_slice(&s.body)
        .map_err(|_| ApiFail::new(ApiErrorCode::InvalidFile, "expected a sync request"))?;
    check(&req.push)?;
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        let resp = exchange(&tx, &s.key, &req, now)?;
        tx.commit()?;
        Ok(Json(resp))
    })
}
