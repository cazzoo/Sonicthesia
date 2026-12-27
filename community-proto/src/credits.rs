//! Types of the minute-credit and transcription API.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pack {
    pub id: String,
    pub minutes: u32,
    pub price_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Credits {
    pub balance_secs: i64,
    pub packs: Vec<Pack>,
    pub transcription_available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CheckoutReq {
    pub pack_id: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Checkout {
    pub checkout_url: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JobCreated {
    pub id: String,
    pub cost_minutes: u32,
    pub position: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TranscribedNote {
    pub pitch: u8,
    pub start_secs: f32,
    pub end_secs: f32,
    pub velocity: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum JobState {
    Queued { position: u32 },
    Running { percent: u8 },
    Done { notes: Vec<TranscribedNote> },
    Failed { reason: String, refunded: bool },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_state_round_trips() {
        let s = JobState::Done {
            notes: vec![TranscribedNote {
                pitch: 60,
                start_secs: 0.5,
                end_secs: 1.0,
                velocity: 90,
            }],
        };
        let j = serde_json::to_string(&s).unwrap();
        assert!(j.contains("\"state\":\"done\""));
        assert_eq!(serde_json::from_str::<JobState>(&j).unwrap(), s);
        let f = JobState::Failed {
            reason: "x".into(),
            refunded: true,
        };
        assert_eq!(
            serde_json::from_str::<JobState>(&serde_json::to_string(&f).unwrap()).unwrap(),
            f
        );
    }
}
