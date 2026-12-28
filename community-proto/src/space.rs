//! Types of the synced personal space: linked computers, songs and places.

use serde::{Deserialize, Serialize};

/// Returned by `POST /v1/link/start`: the code to type on the new computer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkCode {
    /// Shown `XXXX-XXXX`.
    pub code: String,
    /// Unix seconds.
    pub expires_at: i64,
}

/// Body of `POST /v1/link/claim`, signed with the new computer's key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkClaim {
    pub code: String,
    /// What to call the new computer.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub device_key: String,
    pub name: String,
    pub last_seen: i64,
    pub this_device: bool,
}

/// Body of `PUT /v1/space/devices/me`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceName {
    pub name: String,
}
