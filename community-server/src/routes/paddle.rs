//! Paddle webhook: verified by the Paddle signature, not by ours.

use crate::AppState;
use crate::credits;
use crate::error::{ApiFail, ApiResult};
use axum::body::Bytes;
use axum::extract::State;
use axum::http::{HeaderMap, StatusCode};
use community_proto::api::ApiErrorCode;
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Allowed distance between the signature timestamp and the server clock.
pub const TOLERANCE_SECS: i64 = 300;

fn bad() -> ApiFail {
    let mut f = ApiFail::new(ApiErrorCode::BadSignature, "bad webhook signature");
    f.status = StatusCode::BAD_REQUEST;
    f
}

/// Check `Paddle-Signature: ts=<unix>;h1=<hex>` where
/// `h1 = HMAC-SHA256(secret, "<ts>:<raw body>")`.
pub fn verify(secret: &str, header: &str, body: &[u8], now: i64) -> bool {
    let mut ts = None;
    let mut hashes = Vec::new();
    for part in header.split(';') {
        match part.trim().split_once('=') {
            Some(("ts", v)) => ts = v.parse::<i64>().ok(),
            Some(("h1", v)) => hashes.push(v.to_ascii_lowercase()),
            _ => {}
        }
    }
    let Some(ts) = ts else { return false };
    if (now - ts).abs() > TOLERANCE_SECS {
        return false;
    }
    hashes.iter().any(|h| {
        let Ok(expected) = data_encoding::HEXLOWER.decode(h.as_bytes()) else { return false };
        let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else { return false };
        mac.update(ts.to_string().as_bytes());
        mac.update(b":");
        mac.update(body);
        mac.verify_slice(&expected).is_ok()
    })
}

fn valid_key(k: &str) -> bool {
    k.len() == 64 && k.bytes().all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

pub async fn webhook(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> ApiResult<StatusCode> {
    let secret = state.config.paddle_webhook_secret.as_ref().ok_or_else(bad)?;
    let sig = headers.get("paddle-signature").and_then(|v| v.to_str().ok()).ok_or_else(bad)?;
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
            let (Some(txn), Some(key), Some(pack_id)) = (
                data["id"].as_str(),
                data["custom_data"]["player_key"].as_str(),
                data["custom_data"]["pack_id"].as_str(),
            ) else {
                log::warn!("transaction without our custom data ignored");
                return Ok(StatusCode::OK);
            };
            let Some(pack) = state.config.packs.iter().find(|p| p.id == pack_id) else {
                log::error!("paid transaction {txn} names unknown pack '{pack_id}'");
                return Ok(StatusCode::OK);
            };
            if !valid_key(key) {
                log::error!("paid transaction {txn} has an invalid player key");
                return Ok(StatusCode::OK);
            }
            let secs = i64::from(pack.minutes) * 60;
            state.with_db(|c| {
                credits::add_entry(c, key, secs, credits::PURCHASE, Some(txn), now)?;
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
            state.with_db(|c| {
                if let Some((key, secs)) = credits::purchase_of(c, txn)? {
                    credits::add_entry(c, &key, -secs, reason, Some(adj), now)?;
                } else {
                    log::warn!("adjustment {adj} for a transaction we did not credit");
                }
                Ok(())
            })?;
        }
        _ => {}
    }
    Ok(StatusCode::OK)
}
