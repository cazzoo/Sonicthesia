//! The shadow: what the server has, as last heard, and the sync bookkeeping.

use community_proto::sync::{Accepted, PushRecord, Record};
use rusqlite::{Connection, OptionalExtension, Result, Transaction, TransactionBehavior, params};
use std::collections::BTreeMap;

use super::export::Key;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS sync_shadow (
        collection TEXT NOT NULL,
        id TEXT NOT NULL,
        rev INTEGER NOT NULL,
        body TEXT NOT NULL,
        deleted INTEGER NOT NULL,
        applied INTEGER NOT NULL,
        PRIMARY KEY (collection, id)
    );
    CREATE TABLE IF NOT EXISTS sync_meta (
        key TEXT PRIMARY KEY,
        value TEXT NOT NULL
    );
";

/// Tables whose rows are united across computers by a random `uid`.
const UID_TABLES: [&str; 3] = ["xp_events", "high_scores", "runs"];

fn has_column(c: &Connection, table: &str, column: &str) -> Result<bool> {
    c.query_row(
        "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2",
        [table, column],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n > 0)
}

fn has_table(c: &Connection, table: &str) -> Result<bool> {
    c.query_row(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?1",
        [table],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n > 0)
}

/// Schema version 12. Idempotent. A table an incomplete database lacks is left alone.
pub fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA)?;
    for table in UID_TABLES {
        if !has_table(conn, table)? {
            continue;
        }
        if !has_column(conn, table, "uid")? {
            conn.execute_batch(&format!("ALTER TABLE {table} ADD COLUMN uid TEXT"))?;
        }
        conn.execute_batch(&format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_{table}_uid ON {table}(uid)
             WHERE uid IS NOT NULL"
        ))?;
    }
    if has_table(conn, "track_roles")? && !has_column(conn, "track_roles", "changed_at")? {
        conn.execute_batch(
            "ALTER TABLE track_roles ADD COLUMN changed_at INTEGER NOT NULL DEFAULT 0",
        )?;
    }
    Ok(())
}

/// A write transaction, taken at once so that the game's writes wait instead of failing it.
pub fn write_tx(conn: &Connection) -> Result<Transaction<'_>> {
    Transaction::new_unchecked(conn, TransactionBehavior::Immediate)
}

/// Give an id to every event row that has none yet.
pub fn fill_uids(conn: &Connection) -> Result<()> {
    for table in UID_TABLES {
        conn.execute(
            &format!("UPDATE {table} SET uid = lower(hex(randomblob(8))) WHERE uid IS NULL"),
            [],
        )?;
    }
    Ok(())
}

pub fn meta(conn: &Connection, key: &str) -> Result<Option<String>> {
    conn.query_row("SELECT value FROM sync_meta WHERE key = ?1", [key], |r| {
        r.get(0)
    })
    .optional()
}

pub fn set_meta(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO sync_meta (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = ?2",
        params![key, value],
    )?;
    Ok(())
}

/// The revision up to which the server's changes were stored.
pub fn since(conn: &Connection) -> Result<i64> {
    Ok(meta(conn, "since")?
        .and_then(|v| v.parse().ok())
        .unwrap_or(0))
}

/// Forget what the server has (another account, or the space was deleted). Local data stays.
pub fn reset(conn: &Connection) -> Result<()> {
    conn.execute_batch("DELETE FROM sync_shadow; DELETE FROM sync_meta;")
}

/// Sync for `account` from now on: another account than last time starts over.
pub fn use_account(conn: &Connection, account: &str) -> Result<()> {
    let tx = write_tx(conn)?;
    if meta(&tx, "account")?.as_deref() != Some(account) {
        reset(&tx)?;
        set_meta(&tx, "account", account)?;
    }
    tx.commit()
}

fn upsert(conn: &Connection, r: &Record, applied: bool) -> Result<()> {
    conn.execute(
        "INSERT INTO sync_shadow (collection, id, rev, body, deleted, applied)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)
         ON CONFLICT(collection, id) DO UPDATE SET rev = ?3, body = ?4, deleted = ?5,
            applied = ?6",
        params![r.collection, r.id, r.rev, r.body, r.deleted, applied],
    )?;
    Ok(())
}

/// Records from the server, to be applied. A record at revision 0 is one the server does not
/// have.
pub fn store(conn: &Connection, records: &[Record]) -> Result<()> {
    for r in records {
        if r.rev == 0 {
            conn.execute(
                "DELETE FROM sync_shadow WHERE collection = ?1 AND id = ?2",
                [&r.collection, &r.id],
            )?;
        } else {
            upsert(conn, r, false)?;
        }
    }
    Ok(())
}

/// [`store`] in one transaction.
#[allow(dead_code)] // the engine stores pages itself; kept for tests
pub fn store_changes(conn: &Connection, records: &[Record]) -> Result<()> {
    let tx = write_tx(conn)?;
    store(&tx, records)?;
    tx.commit()
}

/// The pushes the server took: the shadow now holds what was sent.
pub fn accept_in(conn: &Connection, accepted: &[Accepted], pushes: &[PushRecord]) -> Result<()> {
    let sent: BTreeMap<(&str, &str), &PushRecord> = pushes
        .iter()
        .map(|p| ((p.collection.as_str(), p.id.as_str()), p))
        .collect();
    for a in accepted {
        let Some(p) = sent.get(&(a.collection.as_str(), a.id.as_str())) else {
            continue;
        };
        upsert(
            conn,
            &Record {
                collection: p.collection.clone(),
                id: p.id.clone(),
                rev: a.rev,
                body: p.body.clone(),
                deleted: p.deleted,
            },
            true,
        )?;
    }
    Ok(())
}

#[allow(dead_code)] // the engine accepts inside its own transaction
pub fn accept(conn: &Connection, accepted: &[Accepted], pushes: &[PushRecord]) -> Result<()> {
    let tx = write_tx(conn)?;
    accept_in(&tx, accepted, pushes)?;
    tx.commit()
}

/// The whole shadow, by `(collection, id)`.
pub fn all(conn: &Connection) -> Result<BTreeMap<Key, Record>> {
    conn.prepare("SELECT collection, id, rev, body, deleted FROM sync_shadow")?
        .query_map([], |r| {
            let record = Record {
                collection: r.get(0)?,
                id: r.get(1)?,
                rev: r.get(2)?,
                body: r.get(3)?,
                deleted: r.get(4)?,
            };
            Ok(((record.collection.clone(), record.id.clone()), record))
        })?
        .collect()
}
