//! API errors: `{ "code", "message" }` JSON bodies.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use community_proto::api::{ApiError, ApiErrorCode, ItemSummary};

#[derive(Debug)]
pub struct ApiFail {
    pub status: StatusCode,
    pub body: ApiError,
}

pub type ApiResult<T> = Result<T, ApiFail>;

fn status_for(code: ApiErrorCode) -> StatusCode {
    use ApiErrorCode::*;
    match code {
        NicknameTaken | AlreadyShared | SpaceFull | SpaceReset => StatusCode::CONFLICT,
        NicknameInvalid | RightsRequired | InvalidFile | InvalidScore | NoAudio
        | LinkCodeInvalid => StatusCode::BAD_REQUEST,
        InsufficientCredits => StatusCode::PAYMENT_REQUIRED,
        Busy | TranscriptionUnavailable => StatusCode::SERVICE_UNAVAILABLE,
        TooLong => StatusCode::PAYLOAD_TOO_LARGE,
        BadSignature | ClockSkew | Replay => StatusCode::UNAUTHORIZED,
        RateLimited => StatusCode::TOO_MANY_REQUESTS,
        Banned | UploadBlocked | Struck | NotOwner | DeviceRemoved => StatusCode::FORBIDDEN,
        TooLarge => StatusCode::PAYLOAD_TOO_LARGE,
        NotFound => StatusCode::NOT_FOUND,
        Unknown => StatusCode::INTERNAL_SERVER_ERROR,
    }
}

impl ApiFail {
    pub fn new(code: ApiErrorCode, message: impl Into<String>) -> ApiFail {
        ApiFail {
            status: status_for(code),
            body: ApiError {
                code,
                message: message.into(),
                existing: None,
            },
        }
    }

    pub fn already_shared(existing: ItemSummary) -> ApiFail {
        let mut f = ApiFail::new(ApiErrorCode::AlreadyShared, "this file is already shared");
        f.body.existing = Some(existing);
        f
    }

    pub fn not_found() -> ApiFail {
        ApiFail::new(ApiErrorCode::NotFound, "not found")
    }
}

impl From<rusqlite::Error> for ApiFail {
    fn from(e: rusqlite::Error) -> ApiFail {
        log::error!("database error: {e}");
        ApiFail::new(ApiErrorCode::Unknown, "internal error")
    }
}

impl From<std::io::Error> for ApiFail {
    fn from(e: std::io::Error) -> ApiFail {
        log::error!("io error: {e}");
        ApiFail::new(ApiErrorCode::Unknown, "internal error")
    }
}

impl IntoResponse for ApiFail {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}
