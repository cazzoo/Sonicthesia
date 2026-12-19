mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::auth::Identity;
use community_server::admin;
use community_server::config::{PackConfig, Secret};
use community_server::credits;
use community_server::payments::{CustomData, MockPayments};
use hmac::{Hmac, Mac};
use serde_json::json;
use sha2::Sha256;
use std::sync::Arc;

const SECRET: &str = "whsec_test_secret";

fn setup() -> (TestApp, Arc<MockPayments>) {
    let mock = Arc::new(MockPayments::default());
    let m2 = mock.clone();
    let t = test_app_full(
        |c| {
            c.paddle_webhook_secret = Some(Secret(SECRET.into()));
            c.packs = vec![PackConfig {
                id: "p30".into(),
                minutes: 30,
                paddle_price_id: "pri_30".into(),
                price_label: "5 EUR".into(),
            }];
        },
        move |s| s.with_payments(m2),
    );
    (t, mock)
}

fn sign(secret: &str, ts: i64, body: &[u8]) -> String {
    let mut mac = Hmac::<Sha256>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(format!("{ts}:").as_bytes());
    mac.update(body);
    let h1: String = mac.finalize().into_bytes().iter().map(|b| format!("{b:02x}")).collect();
    format!("ts={ts};h1={h1}")
}

async fn hook(t: &TestApp, header: Option<String>, body: &serde_json::Value) -> StatusCode {
    use axum::body::Body;
    use axum::http::Request;
    use tower::ServiceExt;
    let mut req = Request::builder().method("POST").uri("/v1/paddle/webhook");
    if let Some(h) = header {
        req = req.header("paddle-signature", h);
    }
    let resp = t
        .router
        .clone()
        .oneshot(req.body(Body::from(serde_json::to_vec(body).unwrap())).unwrap())
        .await
        .unwrap();
    resp.status()
}

async fn signed_hook(t: &TestApp, body: &serde_json::Value) -> StatusCode {
    let raw = serde_json::to_vec(body).unwrap();
    hook(t, Some(sign(SECRET, t.now(), &raw)), body).await
}

fn bal(t: &TestApp, id: &Identity) -> i64 {
    t.state.with_db(|c| Ok(credits::balance(c, &id.public_hex())?)).unwrap()
}

fn purchase(txn: &str, id: &Identity) -> serde_json::Value {
    json!({"event_type": "transaction.completed", "data": {
        "id": txn, "status": "completed",
        "custom_data": {"player_key": id.public_hex(), "pack_id": "p30"}}})
}

fn adjustment(adj: &str, txn: &str, action: &str) -> serde_json::Value {
    json!({"event_type": "adjustment.created", "data": {
        "id": adj, "transaction_id": txn, "action": action, "status": "approved"}})
}

#[tokio::test]
async fn free_minutes_granted_once() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let (s, v) = t.json("GET", "/v1/credits", Some(&a), &json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["balance_secs"], 180);
    assert_eq!(v["packs"][0]["id"], "p30");
    assert_eq!(v["packs"][0]["minutes"], 30);
    assert_eq!(v["transcription_available"], false);
    t.advance(1);
    let (_, v) = t.json("GET", "/v1/credits", Some(&a), &json!(null)).await;
    assert_eq!(v["balance_secs"], 180);
    // an unknown key has no account, so no grant
    let stranger = Identity::generate();
    let (s, _) = t.json("GET", "/v1/credits", Some(&stranger), &json!(null)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(bal(&t, &stranger), 0);
}

#[tokio::test]
async fn checkout_returns_url_with_custom_data() {
    let (t, mock) = setup();
    let a = t.account("alice").await;
    let (s, v) = t.json("POST", "/v1/credits/checkout", Some(&a), &json!({"pack_id": "p30"})).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(v["checkout_url"], "https://checkout.test/pay?price=pri_30");
    let calls = mock.calls.lock().unwrap();
    assert_eq!(
        calls[0],
        ("pri_30".to_string(), CustomData { player_key: a.public_hex(), pack_id: "p30".into() })
    );
    drop(calls);
    t.advance(1);
    let (s, v) = t.json("POST", "/v1/credits/checkout", Some(&a), &json!({"pack_id": "nope"})).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v["code"], "not_found");
}

#[tokio::test]
async fn webhook_bad_signature_400_no_change() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let body = purchase("txn_1", &a);
    let raw = serde_json::to_vec(&body).unwrap();
    assert_eq!(hook(&t, None, &body).await, StatusCode::BAD_REQUEST);
    assert_eq!(hook(&t, Some(sign("wrong", t.now(), &raw)), &body).await, StatusCode::BAD_REQUEST);
    assert_eq!(hook(&t, Some("ts=abc;h1=zz".into()), &body).await, StatusCode::BAD_REQUEST);
    // signature over a different body
    let other = sign(SECRET, t.now(), b"{}");
    assert_eq!(hook(&t, Some(other), &body).await, StatusCode::BAD_REQUEST);
    assert_eq!(bal(&t, &a), 0);
}

#[tokio::test]
async fn webhook_stale_timestamp_rejected() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let body = purchase("txn_1", &a);
    let raw = serde_json::to_vec(&body).unwrap();
    let stale = sign(SECRET, t.now() - 301, &raw);
    assert_eq!(hook(&t, Some(stale), &body).await, StatusCode::BAD_REQUEST);
    let future = sign(SECRET, t.now() + 301, &raw);
    assert_eq!(hook(&t, Some(future), &body).await, StatusCode::BAD_REQUEST);
    let edge = sign(SECRET, t.now() - 300, &raw);
    assert_eq!(hook(&t, Some(edge), &body).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), 1800);
}

#[tokio::test]
async fn purchase_credited_once() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let body = purchase("txn_1", &a);
    assert_eq!(signed_hook(&t, &body).await, StatusCode::OK);
    assert_eq!(signed_hook(&t, &body).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), 1800);
    // a different transaction is a different purchase
    assert_eq!(signed_hook(&t, &purchase("txn_2", &a)).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), 3600);
}

#[tokio::test]
async fn refund_adjustment_once() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    signed_hook(&t, &purchase("txn_1", &a)).await;
    let adj = adjustment("adj_1", "txn_1", "refund");
    assert_eq!(signed_hook(&t, &adj).await, StatusCode::OK);
    assert_eq!(signed_hook(&t, &adj).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), 0);
    // not approved yet: ignored
    let mut pending = adjustment("adj_2", "txn_1", "refund");
    pending["data"]["status"] = json!("pending_approval");
    signed_hook(&t, &pending).await;
    assert_eq!(bal(&t, &a), 0);
}

#[tokio::test]
async fn chargeback_can_go_negative() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    signed_hook(&t, &purchase("txn_1", &a)).await;
    // spend it all and more
    t.state
        .with_db(|c| Ok(credits::add_entry(c, &a.public_hex(), -1700, credits::JOB, Some("j1"), 0)?))
        .unwrap();
    assert_eq!(signed_hook(&t, &adjustment("adj_9", "txn_1", "chargeback")).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), -1700);
    t.advance(1);
    let (s, v) = t.json("GET", "/v1/credits", Some(&a), &json!(null)).await;
    assert_eq!(s, StatusCode::OK);
    assert!(v["balance_secs"].as_i64().unwrap() < 0);
}

#[tokio::test]
async fn unknown_event_ignored() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let ev = json!({"event_type": "subscription.created", "data": {"id": "sub_1"}});
    assert_eq!(signed_hook(&t, &ev).await, StatusCode::OK);
    // a paid transaction naming an unknown pack is acknowledged but credits nothing
    let mut unknown_pack = purchase("txn_x", &a);
    unknown_pack["data"]["custom_data"]["pack_id"] = json!("nope");
    assert_eq!(signed_hook(&t, &unknown_pack).await, StatusCode::OK);
    assert_eq!(bal(&t, &a), 0);
}

#[tokio::test]
async fn admin_grant() {
    let (t, _) = setup();
    let a = t.account("alice").await;
    let now = t.now();
    t.state
        .with_db(|c| {
            assert_eq!(admin::credits(c, "alice").unwrap(), 0);
            assert_eq!(admin::credits_grant(c, now, "alice", 10, Some("support")).unwrap(), 600);
            assert_eq!(admin::credits_grant(c, now, "alice", 10, None).unwrap(), 1200);
            assert!(admin::credits(c, "nobody").is_err());
            Ok(())
        })
        .unwrap();
    assert_eq!(bal(&t, &a), 1200);
}
