//! The `Signed` extractor: signature, clock skew, replay, device, rate and ban checks.

#![allow(clippy::result_large_err)] // `ApiFail`, as in the handlers

use crate::error::ApiFail;
use crate::{AppState, Large};
use axum::body::Body;
use axum::body::Bytes;
use axum::extract::{ConnectInfo, FromRequest, Request, State};
use axum::http::StatusCode;
use axum::http::header::CONTENT_TYPE;
use axum::http::request::Parts;
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use community_proto::api::ApiErrorCode;
use community_proto::auth::{verify_request, verify_request_digest};
use futures_util::StreamExt;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::net::SocketAddr;
use std::time::Duration;
use tokio::sync::OwnedSemaphorePermit;

pub const SKEW_SECS: i64 = 300;
/// The payment provider sends from few addresses and signs its requests itself.
const WEBHOOK_PATH: &str = "/v1/paddle/webhook";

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
        // A proxy may append a header line of its own instead of extending the client's.
        && let Some(v) = parts
            .headers
            .get_all(name)
            .iter()
            .next_back()
            .and_then(|v| v.to_str().ok())
    {
        // The rightmost entry is the one the trusted proxy appended; earlier ones are client-chosen.
        ip = v.rsplit(',').next().unwrap_or("").trim().to_string();
    }
    state.limiter().ip_hash(&ip, state.now())
}

/// The limit of requests per address, before any other check of a request. The files of the
/// page are not counted: loading it takes many, all from memory.
pub async fn limit_address(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let (parts, body) = req.into_parts();
    let file_of_page = state.page.is_some() && !crate::page::is_api(parts.uri.path());
    if parts.uri.path() != WEBHOOK_PATH && !file_of_page {
        let ip = client_ip_hash(&state, &parts);
        let max = state.config.limits.requests_per_ip_per_min;
        if !state.limiter().allow_address(&ip, state.now(), max) {
            return slow_down().into_response();
        }
    }
    next.run(Request::from_parts(parts, body)).await
}

fn slow_down() -> ApiFail {
    ApiFail::new(ApiErrorCode::RateLimited, "too many requests, slow down")
}

fn too_large() -> ApiFail {
    ApiFail::new(ApiErrorCode::TooLarge, "request body too large")
}

/// The body did not arrive in time. `code` says what the client may make of it.
fn too_slow(code: ApiErrorCode) -> ApiFail {
    let mut f = ApiFail::new(code, "the request took too long to arrive");
    f.status = StatusCode::REQUEST_TIMEOUT;
    f
}

/// Read a body of at most `limit` bytes within `secs`.
pub(crate) async fn read_body(
    body: Body,
    limit: usize,
    secs: u64,
    late: ApiErrorCode,
) -> Result<Bytes, ApiFail> {
    tokio::time::timeout(Duration::from_secs(secs), axum::body::to_bytes(body, limit))
        .await
        .map_err(|_| too_slow(late))?
        .map_err(|_| too_large())
}

/// Read a body that will be refused without keeping it, and return its SHA-256. Answering
/// before it has arrived would break the connection, and the client would not see why.
async fn drain_body(
    body: Body,
    limit: usize,
    secs: u64,
    late: ApiErrorCode,
) -> Result<[u8; 32], ApiFail> {
    let read = async {
        let mut chunks = body.into_data_stream();
        let (mut hash, mut len) = (Sha256::new(), 0usize);
        while let Some(chunk) = chunks.next().await {
            let chunk = chunk.map_err(|_| too_large())?;
            len += chunk.len();
            if len > limit {
                return Err(too_large());
            }
            hash.update(&chunk);
        }
        Ok(hash.finalize().into())
    };
    tokio::time::timeout(Duration::from_secs(secs), read)
        .await
        .map_err(|_| too_slow(late))?
}

/// Whether `device_key` belongs to a live account, as far as the database knows. Says nothing
/// about who sent the request.
fn live_key(c: &Connection, device_key: &str) -> Result<(), ApiFail> {
    let account = match crate::db::device_by_key(c, device_key)? {
        Some(d) if d.removed => return Err(removed()),
        Some(d) => d.account_key,
        None => device_key.to_string(),
    };
    match crate::db::account_by_key(c, &account)? {
        Some(a) if a.banned => Err(banned()),
        Some(a) if a.deleted_at.is_none() => Ok(()),
        _ => Err(ApiFail::new(
            ApiErrorCode::NotFound,
            "create an account first",
        )),
    }
}

fn removed() -> ApiFail {
    ApiFail::new(
        ApiErrorCode::DeviceRemoved,
        "this computer was removed from the account",
    )
}

fn banned() -> ApiFail {
    ApiFail::new(ApiErrorCode::Banned, "this account is banned")
}

impl FromRequest<AppState> for Signed {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<Signed, ApiFail> {
        let limits = &state.config.limits;
        let (parts, body) = req.into_parts();
        let head = Head::read(&parts, state)?;
        let late = ApiErrorCode::RateLimited;
        let body = read_body(body, limits.max_body(), limits.body_timeout_secs, late).await?;
        Signed::check(state, parts, head, body)
    }
}

/// Like `Signed`, with the larger body limit of audio uploads. Used by that route only. The
/// permit is one of the few large bodies the server holds at once: keep it while handling.
pub struct SignedUpload(pub Signed, pub OwnedSemaphorePermit);

impl FromRequest<AppState> for SignedUpload {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<SignedUpload, ApiFail> {
        let limit = state.config.limits.max_upload_body;
        let secs = state.config.limits.upload_body_timeout_secs;
        Signed::large(req, state, Large::Audio, limit, secs, ApiErrorCode::Busy)
            .await
            .map(|(s, permit)| SignedUpload(s, permit))
    }
}

/// Like `Signed`, with the body limit of `POST /v1/sync`. Used by that route only.
pub struct SignedSync(pub Signed, pub OwnedSemaphorePermit);

impl FromRequest<AppState> for SignedSync {
    type Rejection = ApiFail;

    async fn from_request(req: Request, state: &AppState) -> Result<SignedSync, ApiFail> {
        let limit = crate::routes::sync::MAX_PUSH_BYTES;
        let secs = state.config.limits.body_timeout_secs;
        // `RateLimited` when busy: the game tries a sync again later for that code.
        Signed::large(
            req,
            state,
            Large::Sync,
            limit,
            secs,
            ApiErrorCode::RateLimited,
        )
        .await
        .map(|(s, permit)| SignedSync(s, permit))
    }
}

/// The signature headers, checked as far as possible before the body.
struct Head {
    device_key: String,
    sig: String,
    time: i64,
    now: i64,
}

impl Head {
    fn read(parts: &Parts, state: &AppState) -> Result<Head, ApiFail> {
        let bad = || ApiFail::new(ApiErrorCode::BadSignature, "missing or invalid signature");
        let device_key = header(parts, "x-key").ok_or_else(bad)?.to_ascii_lowercase();
        let sig = header(parts, "x-sig").ok_or_else(bad)?.to_ascii_lowercase();
        let time: i64 = header(parts, "x-time")
            .and_then(|t| t.parse().ok())
            .ok_or_else(bad)?;

        let now = state.now();
        if now.saturating_sub(time).saturating_abs() > SKEW_SECS {
            return Err(ApiFail::new(
                ApiErrorCode::ClockSkew,
                "your clock differs from the server's by more than 5 minutes",
            ));
        }
        Ok(Head {
            device_key,
            sig,
            time,
            now,
        })
    }
}

fn mismatch(code: ApiErrorCode) -> ApiFail {
    ApiFail::new(code, "signature does not match")
}

impl Signed {
    /// For the routes with large bodies: the body is kept only for a key that has a live
    /// account, only while few others are, and only a few at once from one address (knowing a
    /// public key is enough to get this far).
    async fn large(
        req: Request,
        state: &AppState,
        kind: Large,
        limit: usize,
        secs: u64,
        busy: ApiErrorCode,
    ) -> Result<(Signed, OwnedSemaphorePermit), ApiFail> {
        let (parts, body) = req.into_parts();
        let head = Head::read(&parts, state)?;
        if let Err(refusal) = state.with_db(|c| live_key(c, &head.device_key)) {
            // The reason is told only to who holds the key.
            let digest = drain_body(body, limit, secs, busy).await?;
            verify_request_digest(
                &head.device_key,
                head.time,
                &head.sig,
                parts.method.as_str(),
                parts.uri.path(),
                &digest,
            )
            .map_err(mismatch)?;
            return Err(refusal);
        }
        // The place is held while the body arrives; dropping this future frees it too.
        let place = state.place(kind, client_ip_hash(state, &parts));
        let permit = place
            .as_ref()
            .and_then(|_| state.large_bodies(kind).try_acquire_owned().ok());
        let Some(permit) = permit else {
            drop(place);
            drain_body(body, limit, secs, busy).await?;
            return Err(ApiFail::new(
                busy,
                "the server is busy, try again in a moment",
            ));
        };
        let body = read_body(body, limit, secs, busy).await?;
        drop(place);
        Signed::check(state, parts, head, body).map(|s| (s, permit))
    }

    /// Everything that needs the body.
    fn check(state: &AppState, parts: Parts, head: Head, body: Bytes) -> Result<Signed, ApiFail> {
        let Head {
            device_key,
            sig,
            time,
            now,
        } = head;
        verify_request(
            &device_key,
            time,
            &sig,
            parts.method.as_str(),
            parts.uri.path(),
            &body,
        )
        .map_err(mismatch)?;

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
            Some(d) if d.removed => return Err(removed()),
            Some(d) => d.account_key,
            None => device_key.clone(),
        };
        if !state
            .limiter()
            .allow_request(&key, now, state.config.limits.requests_per_key_per_min)
        {
            return Err(slow_down());
        }
        let account = state.with_db(|c| Ok(crate::db::account_by_key(c, &key)?))?;
        if account.is_some_and(|a| a.banned) {
            return Err(banned());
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
