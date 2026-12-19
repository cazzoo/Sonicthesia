//! Paddle checkout behind a trait, so tests need no network.

use crate::config::{PaddleEnv, Secret};
use serde::Serialize;
use std::sync::Mutex;
use std::time::Duration;

/// The only data attached to a Paddle transaction: no name, address or payment detail.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CustomData {
    pub player_key: String,
    pub pack_id: String,
}

pub trait Payments: Send + Sync {
    /// Create a checkout for `price_id` and return its URL. Blocking.
    fn create_checkout(&self, price_id: &str, custom: &CustomData) -> Result<String, String>;
}

pub struct PaddleClient {
    agent: ureq::Agent,
    base: &'static str,
    api_key: Secret,
}

impl PaddleClient {
    pub fn new(env: PaddleEnv, api_key: Secret) -> PaddleClient {
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .timeout_global(Some(Duration::from_secs(20)))
            .build()
            .into();
        PaddleClient { agent, base: env.api_base(), api_key }
    }
}

impl Payments for PaddleClient {
    fn create_checkout(&self, price_id: &str, custom: &CustomData) -> Result<String, String> {
        let body = serde_json::json!({
            "items": [{ "price_id": price_id, "quantity": 1 }],
            "custom_data": custom,
        });
        let mut resp = self
            .agent
            .post(&format!("{}/transactions", self.base))
            .header("Authorization", &format!("Bearer {}", self.api_key.0))
            .send_json(&body)
            .map_err(|e| format!("payment provider request failed: {e}"))?;
        let v: serde_json::Value = resp
            .body_mut()
            .read_json()
            .map_err(|e| format!("payment provider answer unreadable: {e}"))?;
        v["data"]["checkout"]["url"]
            .as_str()
            .map(str::to_string)
            .ok_or_else(|| "payment provider gave no checkout url".to_string())
    }
}

/// Test double: records each call and returns a fixed-shape URL (or an error).
#[derive(Default)]
pub struct MockPayments {
    pub calls: Mutex<Vec<(String, CustomData)>>,
    pub fail: bool,
}

impl Payments for MockPayments {
    fn create_checkout(&self, price_id: &str, custom: &CustomData) -> Result<String, String> {
        if self.fail {
            return Err("mock failure".into());
        }
        self.calls.lock().unwrap().push((price_id.to_string(), custom.clone()));
        Ok(format!("https://checkout.test/pay?price={price_id}"))
    }
}
