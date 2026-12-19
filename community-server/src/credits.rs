//! The credits ledger. Amounts are seconds; the balance is the sum of the entries.

use rusqlite::{Connection, OptionalExtension, params};

pub const FREE: &str = "free";
pub const PURCHASE: &str = "purchase";
pub const JOB: &str = "job";
pub const REFUND: &str = "refund";
pub const ADMIN: &str = "admin";
pub const CHARGEBACK: &str = "chargeback";

pub fn balance(c: &Connection, key: &str) -> rusqlite::Result<i64> {
    c.query_row(
        "SELECT COALESCE(SUM(delta_secs), 0) FROM credit_ledger WHERE player_key = ?1",
        params![key],
        |r| r.get(0),
    )
}

/// Add an entry. With a `reference`, an entry with the same (reason, reference) is never added
/// twice; the result says whether this call inserted.
pub fn add_entry(
    c: &Connection,
    key: &str,
    delta_secs: i64,
    reason: &str,
    reference: Option<&str>,
    now: i64,
) -> rusqlite::Result<bool> {
    let n = c.execute(
        "INSERT OR IGNORE INTO credit_ledger(player_key, delta_secs, reason, ref, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![key, delta_secs, reason, reference, now],
    )?;
    Ok(n > 0)
}

/// The free grant, once per key. Returns whether it was granted now.
pub fn grant_free_once(c: &Connection, key: &str, secs: i64, now: i64) -> rusqlite::Result<bool> {
    if secs <= 0 {
        return Ok(false);
    }
    add_entry(c, key, secs, FREE, Some(key), now)
}

/// The purchase entry of a Paddle transaction: (player key, seconds credited).
pub fn purchase_of(c: &Connection, txn_id: &str) -> rusqlite::Result<Option<(String, i64)>> {
    c.query_row(
        "SELECT player_key, delta_secs FROM credit_ledger WHERE reason = 'purchase' AND ref = ?1",
        params![txn_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}
