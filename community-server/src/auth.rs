//! The `Signed` extractor: signature, clock skew, replay, device, rate and ban checks.

use crate::AppState;
use crate::error::ApiFail;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, FromRequest, Request};
use axum::http::header::CONTENT_TYPE;
use axum::http::request::Parts;
use community_proto::api::ApiErrorCode;
use community_proto::auth::verify_request;
use std::net::SocketAddr;

pub const SKEW_SECS: i64 = 300;

pub struct Signed {
    /// Lower-case hex public key of the account: the signing key, or the account it is linked to.
    pub key: String,
    /// Lower-case hex public key that signed the request.
    pub device_key: String,
    pub body: Bytes,
    pub content_type: Option<String>,
    /// Salted daily hash of the client address.
    pub ip: String,
}

fn header<'a>(parts: &'a Parts, name: &str) -> Option<&'a str> {
    parts.headers.get(name).and_then(|v| v.to_str().ok())
}

/// Salted daily hash of the caller's address (see `Config::real_ip_header`).
pub fn client_ip_hash(state: &AppState, parts: &Parts) -> String {
    let mut ip = parts
        .extensions
        .get::<ConnectInfo<SocketAddr>>()
        .map(|c| c.0.ip().to_string())
        .unwrap_or_else(|| "unknown".into());
    if let Some(name) = &state.config.real_ip_header
        && let Some(v) = header(parts, name)
    {
        // The rightmost entry is the one the trusted proxy appended; earlier ones are client-chosen.
        ip = v.rsplit(',').next().unwrap_or("").trim().to_string();
    }
    state.limiter().ip_hash(&ip, state.now())
}

impl FromRequest<AppState> for Signed {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<Signed, ApiFail> {
        let limit = state.config.limits.max_body();
        Signed::extract(req, state, limit).await
    }
}

/// Like `Signed`, with the larger body limit of audio uploads. Used by that route only.
pub struct SignedUpload(pub Signed);

impl FromRequest<AppState> for SignedUpload {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<SignedUpload, ApiFail> {
        let limit = state.config.limits.max_upload_body;
        Signed::extract(req, state, limit).await.map(SignedUpload)
    }
}

/// Like `Signed`, with the body limit of `POST /v1/sync`. Used by that route only.
pub struct SignedSync(pub Signed);

impl FromRequest<AppState> for SignedSync {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<SignedSync, ApiFail> {
        let limit = crate::routes::sync::MAX_PUSH_BYTES;
        Signed::extract(req, state, limit).await.map(SignedSync)
    }
}

#[allow(clippy::result_large_err)] // `ApiFail`, as in the handlers
impl Signed {
    async fn extract(req: Request, state: &AppState, limit: usize) -> Result<Signed, ApiFail> {
        let (parts, body) = req.into_parts();
        let bad = || ApiFail::new(ApiErrorCode::BadSignature, "missing or invalid signature");
        let device_key = header(&parts, "x-key")
            .ok_or_else(bad)?
            .to_ascii_lowercase();
        let sig = header(&parts, "x-sig")
            .ok_or_else(bad)?
            .to_ascii_lowercase();
        let time: i64 = header(&parts, "x-time")
            .and_then(|t| t.parse().ok())
            .ok_or_else(bad)?;

        let now = state.now();
        if (now - time).abs() > SKEW_SECS {
            return Err(ApiFail::new(
                ApiErrorCode::ClockSkew,
                "your clock differs from the server's by more than 5 minutes",
            ));
        }
        let body = axum::body::to_bytes(body, limit)
            .await
            .map_err(|_| ApiFail::new(ApiErrorCode::TooLarge, "request body too large"))?;
        verify_request(
            &device_key,
            time,
            &sig,
            parts.method.as_str(),
            parts.uri.path(),
            &body,
        )
        .map_err(|code| ApiFail::new(code, "signature does not match"))?;

        // Only a valid signature is remembered, so junk cannot fill the cache.
        if !state.replay().check_and_insert(&sig, time, now, SKEW_SECS) {
            return Err(ApiFail::new(
                ApiErrorCode::Replay,
                "this request was already sent",
            ));
        }
        // Only after the signature: who the key stands for.
        let device = state.with_db(|c| Ok(crate::db::device_by_key(c, &device_key)?))?;
        let key = match device {
            Some(d) if d.removed => {
                return Err(ApiFail::new(
                    ApiErrorCode::DeviceRemoved,
                    "this computer was removed from the account",
                ));
            }
            Some(d) => d.account_key,
            None => device_key.clone(),
        };
        if !state
            .limiter()
            .allow_request(&key, now, state.config.limits.requests_per_key_per_min)
        {
            return Err(ApiFail::new(
                ApiErrorCode::RateLimited,
                "too many requests, slow down",
            ));
        }
        let banned = state.with_db(|c| Ok(crate::db::account_by_key(c, &key)?))?;
        if banned.is_some_and(|a| a.banned) {
            return Err(ApiFail::new(ApiErrorCode::Banned, "this account is banned"));
        }
        let ip = client_ip_hash(state, &parts);
        let content_type = parts
            .headers
            .get(CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .map(str::to_string);
        Ok(Signed {
            key,
            device_key,
            body,
            content_type,
            ip,
        })
    }
}

/// A request that may or may not be signed. No `x-key` header means anonymous; a request that
/// carries signature headers must verify, so a bad signature is never silently ignored.
pub struct OptionalSigned(pub Option<Signed>);

impl FromRequest<AppState> for OptionalSigned {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<OptionalSigned, ApiFail> {
        if req.headers().get("x-key").is_none() {
            return Ok(OptionalSigned(None));
        }
        Signed::from_request(req, state)
            .await
            .map(|s| OptionalSigned(Some(s)))
    }
}
