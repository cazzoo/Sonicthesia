//! The credits ledger. Amounts are seconds; the balance is the sum of the entries.

use rusqlite::{Connection, OptionalExtension, params};

pub const FREE: &str = "free";
pub const PURCHASE: &str = "purchase";
pub const JOB: &str = "job";
pub const REFUND: &str = "refund";
pub const ADMIN: &str = "admin";
pub const CHARGEBACK: &str = "chargeback";
pub const PLACES: &str = "places";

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

/// Remember a transaction our checkout created.
pub fn record_checkout(
    c: &Connection,
    txn_id: &str,
    key: &str,
    pack_id: &str,
    now: i64,
) -> rusqlite::Result<()> {
    c.execute(
        "INSERT OR IGNORE INTO checkouts(txn_id, player_key, pack_id, created_at)
         VALUES (?1, ?2, ?3, ?4)",
        params![txn_id, key, pack_id, now],
    )?;
    Ok(())
}

/// A checkout we created: (player key, pack id).
pub fn checkout_of(c: &Connection, txn_id: &str) -> rusqlite::Result<Option<(String, String)>> {
    c.query_row(
        "SELECT player_key, pack_id FROM checkouts WHERE txn_id = ?1",
        params![txn_id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

/// Whether this is a checkout of ours that has not been credited.
pub fn awaits_credit(c: &Connection, txn_id: &str) -> rusqlite::Result<bool> {
    c.query_row(
        "SELECT EXISTS(SELECT 1 FROM checkouts WHERE txn_id = ?1 AND credited_secs = 0)",
        params![txn_id],
        |r| r.get(0),
    )
}

/// Credit a paid checkout once. Stores the amount paid for later partial refunds.
pub fn credit_purchase(
    c: &Connection,
    txn_id: &str,
    key: &str,
    secs: i64,
    paid_total: Option<i64>,
    now: i64,
) -> rusqlite::Result<bool> {
    let tx = c.unchecked_transaction()?;
    let inserted = add_entry(&tx, key, secs, PURCHASE, Some(txn_id), now)?;
    if inserted {
        tx.execute(
            "UPDATE checkouts SET credited_secs = ?2, paid_total = ?3 WHERE txn_id = ?1",
            params![txn_id, secs, paid_total],
        )?;
    }
    tx.commit()?;
    Ok(inserted)
}

/// Seconds to take back for an adjustment, never more than what is left of the purchase:
/// a refund takes `ceil(credited * adjustment_total / paid_total)` (all of it when an amount is
/// unknown), a chargeback takes the remainder. Pure.
pub fn take_back_secs(
    credited: i64,
    taken: i64,
    paid_total: Option<i64>,
    adj_total: Option<i64>,
    full: bool,
) -> i64 {
    let remaining = (credited - taken).max(0);
    if full {
        return remaining;
    }
    let part = match (paid_total, adj_total) {
        (Some(paid), Some(adj)) if paid > 0 && adj >= 0 => {
            let num = i128::from(credited) * i128::from(adj);
            let den = i128::from(paid);
            ((num + den - 1) / den) as i64
        }
        _ => remaining,
    };
    part.min(remaining)
}

/// Apply an approved refund or chargeback of a checkout we credited, once per adjustment id.
/// Returns the seconds taken back (0 for a repeat, an unknown transaction or nothing left).
pub fn apply_adjustment(
    c: &Connection,
    txn_id: &str,
    adj_id: &str,
    reason: &str,
    adj_total: Option<i64>,
    now: i64,
) -> rusqlite::Result<Option<i64>> {
    let tx = c.unchecked_transaction()?;
    let row: Option<(String, i64, i64, Option<i64>)> = tx
        .query_row(
            "SELECT player_key, credited_secs, taken_secs, paid_total FROM checkouts
             WHERE txn_id = ?1 AND credited_secs > 0",
            params![txn_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?;
    let Some((key, credited, taken, paid)) = row else {
        return Ok(None);
    };
    let secs = take_back_secs(credited, taken, paid, adj_total, reason == CHARGEBACK);
    let mut done = 0;
    if secs > 0 && add_entry(&tx, &key, -secs, reason, Some(adj_id), now)? {
        tx.execute(
            "UPDATE checkouts SET taken_secs = taken_secs + ?2 WHERE txn_id = ?1",
            params![txn_id, secs],
        )?;
        done = secs;
    }
    tx.commit()?;
    Ok(Some(done))
}
