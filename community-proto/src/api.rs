//! Serde types of the `/v1` API.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ApiErrorCode {
    NicknameTaken,
    NicknameInvalid,
    BadSignature,
    ClockSkew,
    Replay,
    RateLimited,
    Banned,
    UploadBlocked,
    Struck,
    AlreadyShared,
    RightsRequired,
    InvalidFile,
    TooLarge,
    NotFound,
    NotOwner,
    InvalidScore,
    InsufficientCredits,
    Busy,
    NoAudio,
    TooLong,
    TranscriptionUnavailable,
    /// This computer's key was removed from its account.
    DeviceRemoved,
    /// A link code that is wrong, used or expired.
    LinkCodeInvalid,
    /// No place left in the personal space.
    SpaceFull,
    /// The online space was deleted since this computer last synced.
    SpaceReset,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ApiError {
    pub code: ApiErrorCode,
    pub message: String,
    /// Set for `AlreadyShared`: the item that already exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub existing: Option<ItemSummary>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ItemKind {
    Song,
    Course,
    /// A game or a course for a child (a `kids-pack` file).
    KidsPack,
    /// How a light-up keyboard is lit (a `.lightplugin` file).
    LightPlugin,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ItemSummary {
    pub kind: ItemKind,
    pub id: String,
    pub title: String,
    /// Artist for a song, description for a course, "Game" or "Course, 5 stones" for a kids pack,
    /// keyboard name for a light plug-in.
    pub subtitle: String,
    pub difficulty: u8,
    pub tags: Vec<String>,
    pub uploader: String,
    pub downloads: u64,
    pub uploaded_at: i64,
    pub version: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Sort {
    #[default]
    New,
    Popular,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ListQuery {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub sort: Sort,
    #[serde(default)]
    pub page: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListPage {
    pub items: Vec<ItemSummary>,
    pub page: u32,
    pub has_more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreateAccount {
    pub nickname: String,
    /// Public half of the recovery code, a key of its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_key: Option<String>,
}

/// Answer to [`CreateAccount`]. The only answer that names the recovery key.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CreatedAccount {
    pub nickname: String,
    pub public_key: String,
    /// What the account really has: a repeated creation keeps the first one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recovery_key: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub nickname: String,
    pub public_key: String,
}

/// The multipart `meta` part (JSON) of an upload; the file goes in the `file` part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShareMeta {
    pub title: String,
    pub subtitle: String,
    pub difficulty: u8,
    pub tags: Vec<String>,
    pub rights_confirmed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReportReason {
    Copyright,
    Broken,
    Offensive,
    Other,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Report {
    pub kind: ItemKind,
    pub id: String,
    pub reason: ReportReason,
    #[serde(default)]
    pub note: Option<String>,
}

/// What [`ServerInfo::software`] says.
pub const SOFTWARE: &str = "sonicthesia-community";

/// Returned by `GET /v1/info`.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct ServerInfo {
    /// [`SOFTWARE`]: how the browser version knows that the server which gave it the page is
    /// also a community server.
    #[serde(default)]
    pub software: String,
    #[serde(default)]
    pub takedown_contact: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreSubmit {
    pub song_id: String,
    pub score: u64,
    pub accuracy: f32,
    pub stars: u8,
    pub max_streak: u32,
    pub notes_hit: u32,
    pub notes_total: u32,
    pub duration_secs: f32,
    pub played_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScoreAck {
    pub improved: bool,
    pub rank: u32,
    pub total_players: u32,
    pub following_rank: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    #[default]
    All,
    Following,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BoardEntry {
    pub rank: u32,
    pub nickname: String,
    pub score: u64,
    pub accuracy: f32,
    pub stars: u8,
    pub played_at: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Board {
    pub top: Vec<BoardEntry>,
    pub me: Option<BoardEntry>,
    pub total_players: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerSummary {
    pub nickname: String,
    pub followed: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BestSong {
    pub song_id: String,
    pub song_title: Option<String>,
    pub score: u64,
    pub rank: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlayerProfile {
    pub nickname: String,
    pub level: u32,
    pub current_streak: u32,
    pub best_streak: u32,
    pub followers: u32,
    pub following: u32,
    pub best: Vec<BestSong>,
    pub followed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerStats {
    pub level: u32,
    pub current_streak: u32,
    pub best_streak: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FeedItem {
    pub nickname: String,
    pub song_id: String,
    pub song_title: Option<String>,
    pub score: u64,
    pub rank_at_time: u32,
    pub played_at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_codes_are_snake_case() {
        let e = ApiError {
            code: ApiErrorCode::ClockSkew,
            message: "m".into(),
            existing: None,
        };
        let json = serde_json::to_string(&e).unwrap();
        assert!(json.contains("\"clock_skew\""));
        assert!(!json.contains("existing"));
        assert_eq!(serde_json::from_str::<ApiError>(&json).unwrap(), e);
    }

    #[test]
    fn invalid_score_serialises_snake_case() {
        assert_eq!(
            serde_json::to_string(&ApiErrorCode::InvalidScore).unwrap(),
            "\"invalid_score\""
        );
        assert_eq!(
            serde_json::to_string(&Scope::Following).unwrap(),
            "\"following\""
        );
    }

    #[test]
    fn item_kinds_are_snake_case() {
        for (k, n) in [
            (ItemKind::Song, "song"),
            (ItemKind::Course, "course"),
            (ItemKind::KidsPack, "kids_pack"),
            (ItemKind::LightPlugin, "light_plugin"),
        ] {
            assert_eq!(serde_json::to_string(&k).unwrap(), format!("\"{n}\""));
        }
    }

    #[test]
    fn new_error_codes_snake_case() {
        for (c, n) in [
            (ApiErrorCode::InsufficientCredits, "insufficient_credits"),
            (ApiErrorCode::Busy, "busy"),
            (ApiErrorCode::NoAudio, "no_audio"),
            (ApiErrorCode::TooLong, "too_long"),
            (
                ApiErrorCode::TranscriptionUnavailable,
                "transcription_unavailable",
            ),
            (ApiErrorCode::DeviceRemoved, "device_removed"),
            (ApiErrorCode::LinkCodeInvalid, "link_code_invalid"),
            (ApiErrorCode::SpaceFull, "space_full"),
            (ApiErrorCode::SpaceReset, "space_reset"),
        ] {
            assert_eq!(serde_json::to_string(&c).unwrap(), format!("\"{n}\""));
        }
    }
}
