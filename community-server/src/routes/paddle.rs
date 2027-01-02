//! Paddle webhook: verified by the Paddle signature, not by ours.

use crate::AppState;
use crate::auth::read_body;
use crate::credits;
use crate::error::{ApiFail, ApiResult};
use axum::body::Body;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use community_proto::api::ApiErrorCode;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Allowed distance between the signature timestamp and the server clock.
pub const TOLERANCE_SECS: i64 = 300;
const MAX_EVENT_BYTES: usize = 2 * 1024 * 1024;

fn bad() -> ApiFail {
    let mut f = ApiFail::new(ApiErrorCode::BadSignature, "bad webhook signature");
    f.status = StatusCode::BAD_REQUEST;
    f
}

/// Check `Paddle-Signature: ts=<unix>;h1=<hex>` where
/// `h1 = HMAC-SHA256(secret, "<ts>:<raw body>")`.
pub fn verify(secret: &str, header: &str, body: &[u8], now: i64) -> bool {
    let mut ts_raw = None;
    let mut hashes = Vec::new();
    for part in header.split(';') {
        match part.trim().split_once('=') {
            Some(("ts", v)) => ts_raw = Some(v),
            Some(("h1", v)) => hashes.push(v.to_ascii_lowercase()),
            _ => {}
        }
    }
    let Some(ts_raw) = ts_raw else { return false };
    let Ok(ts) = ts_raw.parse::<i64>() else {
        return false;
    };
    if (now - ts).abs() > TOLERANCE_SECS {
        return false;
    }
    hashes.iter().any(|h| {
        let Ok(expected) = data_encoding::HEXLOWER.decode(h.as_bytes()) else {
            return false;
        };
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
            return false;
        };
        mac.update(ts_raw.as_bytes());
        mac.update(b":");
        mac.update(body);
        mac.verify_slice(&expected).is_ok()
    })
}

fn valid_key(k: &str) -> bool {
    k.len() == 64
        && k.bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

/// Paddle sends amounts as strings of minor units.
fn amount(v: &serde_json::Value) -> Option<i64> {
    v.as_str()
        .and_then(|s| s.parse().ok())
        .or_else(|| v.as_i64())
}

/// Whether one of the paid items is the pack's own configured price.
fn paid_price_matches(data: &serde_json::Value, price_id: &str) -> bool {
    data["items"].as_array().is_some_and(|items| {
        items.iter().any(|i| {
            i["price"]["id"].as_str() == Some(price_id) || i["price_id"].as_str() == Some(price_id)
        })
    })
}

pub async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Body,
) -> ApiResult<StatusCode> {
    let secret = state
        .config
        .paddle_webhook_secret
        .as_ref()
        .ok_or_else(bad)?;
    let sig = headers
        .get("paddle-signature")
        .and_then(|v| v.to_str().ok())
        .ok_or_else(bad)?;
    let secs = state.config.limits.body_timeout_secs;
    let body = read_body(body, MAX_EVENT_BYTES, secs, ApiErrorCode::Busy).await?;
    if !verify(&secret.0, sig, &body, state.now()) {
        return Err(bad());
    }
    let Ok(event) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return Ok(StatusCode::OK);
    };
    let data = &event["data"];
    let now = state.now();
    match event["event_type"].as_str().unwrap_or("") {
        "transaction.completed" => {
            let Some(txn) = data["id"].as_str() else {
                return Ok(StatusCode::OK);
            };
            state.with_db(|c| {
                // Only transactions our own checkout created are credited, using the stored
                // player and pack, never the payload's custom data.
                let Some((key, pack_id)) = credits::checkout_of(c, txn)? else {
                    log::warn!("transaction {txn} was not created by our checkout, ignored");
                    return Ok(());
                };
                let Some(pack) = state.config.packs.iter().find(|p| p.id == pack_id) else {
                    log::error!("paid transaction {txn} names unknown pack '{pack_id}'");
                    return Ok(());
                };
                if !valid_key(&key) || !paid_price_matches(data, &pack.paddle_price_id) {
                    log::error!("paid transaction {txn} does not match its pack, ignored");
                    return Ok(());
                }
                let secs = i64::from(pack.minutes) * 60;
                let total = amount(&data["details"]["totals"]["total"]);
                credits::credit_purchase(c, txn, &key, secs, total, now)?;
                Ok(())
            })?;
        }
        "adjustment.created" | "adjustment.updated" => {
            let reason = match data["action"].as_str() {
                Some("refund") => credits::REFUND,
                Some("chargeback") => credits::CHARGEBACK,
                _ => return Ok(StatusCode::OK),
            };
            if data["status"].as_str() != Some("approved") {
                return Ok(StatusCode::OK);
            }
            let (Some(adj), Some(txn)) = (data["id"].as_str(), data["transaction_id"].as_str())
            else {
                return Ok(StatusCode::OK);
            };
            let total = amount(&data["totals"]["total"]);
            state.with_db(|c| {
                if credits::apply_adjustment(c, txn, adj, reason, total, now)?.is_none() {
                    // Ours and not credited yet: the completed payment is still on its way,
                    // so the provider has to send this again.
                    if credits::awaits_credit(c, txn)? {
                        return Err(ApiFail::new(
                            ApiErrorCode::Busy,
                            "the payment of this adjustment has not arrived yet",
                        ));
                    }
                    log::warn!("adjustment {adj} for a transaction we did not credit");
                }
                Ok(())
            })?;
        }
        _ => {}
    }
    Ok(StatusCode::OK)
}
