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

/// Body of `POST /v1/link/recover`, signed with the recovery key.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkRecover {
    /// The new computer's public key.
    pub device_key: String,
    /// What to call the new computer.
    pub name: String,
}

/// Body of `PUT /v1/space/recovery`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRecoveryKey {
    pub recovery_key: String,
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

/// The `meta` part of an upload to the space, and the body of `PUT /v1/space/songs/{sha}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceSongMeta {
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceSong {
    /// Lower-case hex sha256 of the MIDI bytes.
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub size: u64,
    pub added_at: i64,
    /// The same bytes are a catalogue song, so this one takes no place.
    pub from_catalogue: bool,
    /// Who shared it in the catalogue.
    pub shared_by: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpaceInfo {
    pub songs: Vec<SpaceSong>,
    pub places_used: u32,
    pub places_total: u32,
    /// Places added by one purchase.
    pub pack_places: u32,
    /// What one purchase costs, in seconds of credit.
    pub pack_cost_secs: i64,
    pub balance_secs: i64,
}

/// Body of `POST /v1/space/places`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BuyPlaces {
    /// Chosen by the client; repeating it never charges twice.
    pub request_id: String,
}
