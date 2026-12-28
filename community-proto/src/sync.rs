//! Wire types of `POST /v1/sync`. A record's body is JSON the server never reads.

use serde::{Deserialize, Serialize};

/// A record as the server holds it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub collection: String,
    pub id: String,
    pub rev: i64,
    pub body: String,
    pub deleted: bool,
}

/// A record sent to the server, written only if `base_rev` is still its current revision
/// (0: the server has none).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PushRecord {
    pub collection: String,
    pub id: String,
    pub base_rev: i64,
    pub body: String,
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Accepted {
    pub collection: String,
    pub id: String,
    pub rev: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncRequest {
    pub since: i64,
    /// The epoch of the space the sender has been syncing with; `None` only before the first
    /// sync (`since` 0). Another epoch means the space was deleted meanwhile (`space_reset`).
    #[serde(default)]
    pub epoch: Option<String>,
    pub push: Vec<PushRecord>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SyncResponse {
    pub rev: i64,
    pub epoch: String,
    pub accepted: Vec<Accepted>,
    pub conflicts: Vec<Record>,
    pub changes: Vec<Record>,
    pub more: bool,
}
