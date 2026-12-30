//! Linking computers to an account and managing them.

#![allow(clippy::result_large_err)] // `ApiFail`, as in the other handlers

use crate::AppState;
use crate::auth::Signed;
use crate::db;
use crate::error::{ApiFail, ApiResult};
use crate::limits::DAY;
use crate::routes::accounts::{bad_key, check_new_key, to_account};
use crate::routes::scores::live_account;
use axum::Json;
use axum::extract::{Path, State};
use community_proto::api::{Account, ApiErrorCode};
use community_proto::auth::is_public_key;
use community_proto::space::{
    Device, DeviceName, LinkClaim, LinkCode, LinkRecover, NewRecoveryKey,
};
use data_encoding::HEXLOWER;
use rand::Rng;
use rand::rngs::OsRng;
use rusqlite::{Connection, OptionalExtension, Transaction, TransactionBehavior, params};
use sha2::{Digest, Sha256};

pub const MAX_DEVICES: i64 = 10;
pub const CODE_SECS: i64 = 600;
/// How long a replaced recovery code still works.
pub const OLD_RECOVERY_SECS: i64 = 30 * DAY;
const MAX_NAME_CHARS: usize = 40;
/// Name of the computer that created the account, until its owner renames it.
const FIRST_NAME: &str = "First computer";
const CODE_CHARS: &[u8] = b"23456789ABCDEFGHJKMNPQRSTVWXYZ";
const CODE_LEN: usize = 8;

/// The gate of every route of the personal space: the account must be live. The computer that
/// created the account gets its row on its first visit, and the caller is marked as seen.
pub(crate) fn space_account(c: &Connection, s: &Signed, now: i64) -> ApiResult<()> {
    live_account(c, &s.key)?;
    // Again: the computer may have been removed since the extractor looked.
    if db::device_by_key(c, &s.device_key)?.is_some_and(|d| d.removed) {
        return Err(ApiFail::new(
            ApiErrorCode::DeviceRemoved,
            "this computer was removed from the account",
        ));
    }
    if s.device_key == s.key {
        c.execute(
            "INSERT OR IGNORE INTO devices(device_key, account_key, name, added_at, last_seen)
             VALUES (?1, ?1, ?2, ?3, ?3)",
            params![s.key, FIRST_NAME, now],
        )?;
    }
    c.execute(
        "UPDATE devices SET last_seen = ?2 WHERE device_key = ?1",
        params![s.device_key, now],
    )?;
    Ok(())
}

fn live_devices(c: &Connection, account: &str) -> rusqlite::Result<i64> {
    c.query_row(
        "SELECT count(*) FROM devices WHERE account_key = ?1 AND removed_at IS NULL",
        params![account],
        |r| r.get(0),
    )
}

fn check_name(name: &str) -> ApiResult<String> {
    let name = name.trim();
    let len = name.chars().count();
    if len == 0 || len > MAX_NAME_CHARS || name.chars().any(char::is_control) {
        return Err(ApiFail::new(
            ApiErrorCode::NicknameInvalid,
            "a computer name has 1 to 40 characters",
        ));
    }
    Ok(name.to_string())
}

fn too_many_devices() -> ApiFail {
    ApiFail::new(
        ApiErrorCode::TooLarge,
        "no more than 10 computers can be linked; remove one first",
    )
}

fn code_hash(code: &str) -> String {
    HEXLOWER.encode(&Sha256::digest(code.as_bytes()))
}

/// Case, spaces and hyphens do not matter when a code is typed.
fn normalize_code(code: &str) -> String {
    code.chars()
        .filter(|c| *c != '-' && !c.is_whitespace())
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

fn new_code() -> String {
    (0..CODE_LEN)
        .map(|_| CODE_CHARS[OsRng.gen_range(0..CODE_CHARS.len())] as char)
        .collect()
}

pub async fn link_start(State(state): State<AppState>, s: Signed) -> ApiResult<Json<LinkCode>> {
    let now = state.now();
    let code = new_code();
    let expires_at = now + CODE_SECS;
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        if live_devices(&tx, &s.key)? >= MAX_DEVICES {
            return Err(too_many_devices());
        }
        // One live code per account; old codes of anyone are swept at the same time.
        tx.execute(
            "DELETE FROM link_codes WHERE account_key = ?1 OR expires_at <= ?2",
            params![s.key, now],
        )?;
        tx.execute(
            "INSERT INTO link_codes(code_hash, account_key, expires_at) VALUES (?1, ?2, ?3)",
            params![code_hash(&code), s.key, expires_at],
        )?;
        tx.commit()?;
        Ok(())
    })?;
    let (a, b) = code.split_at(CODE_LEN / 2);
    Ok(Json(LinkCode {
        code: format!("{a}-{b}"),
        expires_at,
    }))
}

/// One error for every way a code can fail, so none says whether it ever existed.
fn bad_code() -> ApiFail {
    ApiFail::new(
        ApiErrorCode::LinkCodeInvalid,
        "this code is wrong or has expired",
    )
}

pub async fn link_claim(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Account>> {
    let req: LinkClaim = serde_json::from_slice(&s.body).map_err(|_| bad_code())?;
    let name = check_name(&req.name)?;
    let hash = code_hash(&normalize_code(&req.code));
    let now = state.now();
    state.with_db(|c| {
        // Checked and counted under the database lock, so parallel guesses cannot slip past.
        if !state.limiter().claim_allowed(&s.ip, now) {
            return Err(ApiFail::new(
                ApiErrorCode::RateLimited,
                "too many wrong codes, try again later",
            ));
        }
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        if db::key_in_use(&tx, &s.device_key)? {
            return Err(ApiFail::new(
                ApiErrorCode::NotOwner,
                "this computer already has an account",
            ));
        }
        let account: Option<String> = tx
            .query_row(
                "SELECT account_key FROM link_codes
                 WHERE code_hash = ?1 AND used_at IS NULL AND expires_at > ?2",
                params![hash, now],
                |r| r.get(0),
            )
            .optional()?;
        let account = match account {
            Some(k) => db::account_by_key(&tx, &k)?,
            None => None,
        };
        let Some(account) = account.filter(|a| a.deleted_at.is_none() && !a.banned) else {
            state.limiter().count_claim_failure(&s.ip, now);
            return Err(bad_code());
        };
        if live_devices(&tx, &account.public_key)? >= MAX_DEVICES {
            return Err(too_many_devices());
        }
        tx.execute(
            "INSERT INTO devices(device_key, account_key, name, added_at, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![s.device_key, account.public_key, name, now],
        )?;
        tx.execute(
            "UPDATE link_codes SET used_at = ?2 WHERE code_hash = ?1",
            params![hash, now],
        )?;
        tx.commit()?;
        Ok(Json(to_account(&account)))
    })
}

/// Join a new computer with the recovery code, which signs the request. No limit on the number
/// of computers: a thief could otherwise fill the list and keep the owner out.
pub async fn recover(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Account>> {
    let req: LinkRecover = serde_json::from_slice(&s.body).map_err(|_| bad_key())?;
    let name = check_name(&req.name)?;
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        // The account, and whether the replaced code was used.
        let found: Option<(String, bool)> = tx
            .query_row(
                "SELECT public_key, recovery_key IS NOT ?1 FROM accounts
                 WHERE recovery_key = ?1
                    OR (old_recovery_key = ?1 AND old_recovery_until > ?2)",
                params![s.device_key, now],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((key, old)) = found else {
            return Err(ApiFail::not_found());
        };
        let Some(account) = db::account_by_key(&tx, &key)?.filter(|a| a.deleted_at.is_none())
        else {
            return Err(ApiFail::not_found());
        };
        if account.banned {
            return Err(ApiFail::new(ApiErrorCode::Banned, "this account is banned"));
        }
        check_new_key(&tx, &req.device_key, &s.device_key)?;
        tx.execute(
            "INSERT INTO devices(device_key, account_key, name, added_at, last_seen)
             VALUES (?1, ?2, ?3, ?4, ?4)",
            params![req.device_key, account.public_key, name, now],
        )?;
        if old {
            // Whoever holds the replaced code is the owner: the newer one stops working.
            tx.execute(
                "UPDATE accounts SET recovery_key = old_recovery_key, old_recovery_key = NULL,
                 old_recovery_until = NULL WHERE public_key = ?1",
                params![account.public_key],
            )?;
        }
        tx.commit()?;
        Ok(Json(to_account(&account)))
    })
}

/// Make another recovery code the account's. The replaced one still works for 30 days; while an
/// older one is still within its own, that one is kept instead, so that replacing twice cannot
/// flush the owner's code.
pub async fn set_recovery(State(state): State<AppState>, s: Signed) -> ApiResult<Json<()>> {
    let req: NewRecoveryKey = serde_json::from_slice(&s.body).map_err(|_| bad_key())?;
    if !is_public_key(&req.recovery_key) {
        return Err(bad_key());
    }
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        check_new_key(&tx, &req.recovery_key, &s.device_key)?;
        let keep_old: bool = tx.query_row(
            "SELECT old_recovery_key IS NOT NULL AND old_recovery_until > ?2
             FROM accounts WHERE public_key = ?1",
            params![s.key, now],
            |r| r.get(0),
        )?;
        if !keep_old {
            tx.execute(
                "UPDATE accounts SET old_recovery_key = recovery_key,
                 old_recovery_until = CASE WHEN recovery_key IS NULL THEN NULL ELSE ?2 END
                 WHERE public_key = ?1",
                params![s.key, now + OLD_RECOVERY_SECS],
            )?;
        }
        tx.execute(
            "UPDATE accounts SET recovery_key = ?2 WHERE public_key = ?1",
            params![s.key, req.recovery_key],
        )?;
        tx.commit()?;
        Ok(Json(()))
    })
}

pub async fn list(State(state): State<AppState>, s: Signed) -> ApiResult<Json<Vec<Device>>> {
    let now = state.now();
    state.with_db(|c| {
        space_account(c, &s, now)?;
        let mut st = c.prepare(
            "SELECT device_key, name, last_seen FROM devices
             WHERE account_key = ?1 AND removed_at IS NULL ORDER BY added_at, rowid",
        )?;
        let rows = st.query_map(params![s.key], |r| {
            let device_key: String = r.get(0)?;
            Ok(Device {
                this_device: device_key == s.device_key,
                device_key,
                name: r.get(1)?,
                last_seen: r.get(2)?,
            })
        })?;
        Ok(Json(rows.collect::<rusqlite::Result<_>>()?))
    })
}

pub async fn rename_me(State(state): State<AppState>, s: Signed) -> ApiResult<Json<()>> {
    let req: DeviceName = serde_json::from_slice(&s.body)
        .map_err(|_| ApiFail::new(ApiErrorCode::NicknameInvalid, "expected {\"name\": ...}"))?;
    let name = check_name(&req.name)?;
    let now = state.now();
    state.with_db(|c| {
        space_account(c, &s, now)?;
        c.execute(
            "UPDATE devices SET name = ?2 WHERE device_key = ?1",
            params![s.device_key, name],
        )?;
        Ok(Json(()))
    })
}

pub async fn remove(
    State(state): State<AppState>,
    Path(device_key): Path<String>,
    s: Signed,
) -> ApiResult<Json<()>> {
    let device_key = device_key.to_ascii_lowercase();
    let now = state.now();
    state.with_db(|c| {
        let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate)?;
        space_account(&tx, &s, now)?;
        if device_key == s.device_key {
            return Err(ApiFail::new(
                ApiErrorCode::NotOwner,
                "a computer cannot remove itself",
            ));
        }
        let n = tx.execute(
            "UPDATE devices SET removed_at = ?3
             WHERE device_key = ?1 AND account_key = ?2 AND removed_at IS NULL",
            params![device_key, s.key, now],
        )?;
        if n == 0 {
            return Err(ApiFail::not_found());
        }
        // The removed computer may have asked for a code: it must not stay usable.
        tx.execute(
            "DELETE FROM link_codes WHERE account_key = ?1",
            params![s.key],
        )?;
        tx.commit()?;
        Ok(Json(()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Bytes;

    /// A request can pass the extractor just before its computer is removed.
    #[test]
    fn a_computer_removed_after_the_extractor_is_still_refused() {
        let c = Connection::open_in_memory().unwrap();
        db::init(&c).unwrap();
        c.execute_batch(
            "INSERT INTO accounts(public_key, nickname, created_at) VALUES ('acct', 'alice', 0);
             INSERT INTO devices VALUES ('acct', 'acct', 'A', 0, 0, 5);
             INSERT INTO devices VALUES ('other', 'acct', 'B', 0, 0, 5);",
        )
        .unwrap();
        for device in ["acct", "other"] {
            let s = Signed {
                key: "acct".into(),
                device_key: device.into(),
                body: Bytes::new(),
                content_type: None,
                ip: String::new(),
            };
            let e = space_account(&c, &s, 10).unwrap_err();
            assert_eq!(e.body.code, ApiErrorCode::DeviceRemoved, "{device}");
        }
    }
}
