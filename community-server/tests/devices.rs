#![allow(clippy::result_large_err)] // `ApiFail` from `with_db`

mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::auth::Identity;
use serde_json::{Value, json};

const IP: [u8; 4] = [10, 0, 0, 1];

/// A signed JSON call. The clock moves first, so a repeated request is not a replay.
async fn call(t: &TestApp, method: &str, path: &str, id: &Identity, body: Value) -> (u16, Value) {
    t.advance(1);
    let (s, v) = t.json(method, path, Some(id), &body).await;
    (s.as_u16(), v)
}

async fn claim_from(t: &TestApp, id: &Identity, code: &str, ip: [u8; 4]) -> (u16, Value) {
    t.advance(1);
    let body = serde_json::to_vec(&json!({"code": code, "name": "Studio Mac"})).unwrap();
    let (s, b) = t
        .raw("POST", "/v1/link/claim", Some(id), None, None, body, ip)
        .await;
    (s.as_u16(), serde_json::from_slice(&b).unwrap())
}

async fn claim(t: &TestApp, id: &Identity, code: &str) -> (u16, Value) {
    claim_from(t, id, code, IP).await
}

async fn start(t: &TestApp, id: &Identity) -> String {
    let (s, v) = call(t, "POST", "/v1/link/start", id, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    v["code"].as_str().unwrap().to_string()
}

async fn link(t: &TestApp, owner: &Identity) -> Identity {
    let code = start(t, owner).await;
    let new = Identity::generate();
    let (s, v) = claim(t, &new, &code).await;
    assert_eq!(s, 200, "{v}");
    new
}

async fn devices(t: &TestApp, id: &Identity) -> Vec<Value> {
    let (s, v) = call(t, "GET", "/v1/space/devices", id, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    v.as_array().unwrap().clone()
}

#[tokio::test]
async fn link_flow() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, v) = call(&t, "POST", "/v1/link/start", &a, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["expires_at"], t.now() + 600);
    let code = v["code"].as_str().unwrap();
    assert_eq!(code.len(), 9);
    assert_eq!(&code[4..5], "-");
    assert!(
        code.replace('-', "")
            .chars()
            .all(|c| "23456789ABCDEFGHJKMNPQRSTVWXYZ".contains(c))
    );
    // only the hash is stored
    let stored: String = t
        .state
        .with_db(|c| Ok(c.query_row("SELECT code_hash FROM link_codes", [], |r| r.get(0))?))
        .unwrap();
    assert_eq!(stored.len(), 64);

    let b = Identity::generate();
    let typed = format!(" {} ", code.to_lowercase().replace('-', " "));
    let (s, v) = claim(&t, &b, &typed).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["nickname"], "alice");
    assert_eq!(v["public_key"], a.public_hex());

    let list = devices(&t, &b).await;
    assert_eq!(list.len(), 2);
    assert_eq!(list[0]["device_key"], a.public_hex());
    assert_eq!(list[0]["name"], "First computer");
    assert_eq!(list[0]["this_device"], false);
    assert_eq!(list[1]["name"], "Studio Mac");
    assert_eq!(list[1]["this_device"], true);
    let (s, v) = t
        .get_json(&format!("/v1/accounts/by-key/{}", b.public_hex()))
        .await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["public_key"], a.public_hex());

    let (s, _) = call(
        &t,
        "PUT",
        "/v1/space/devices/me",
        &b,
        json!({"name": " Den "}),
    )
    .await;
    assert_eq!(s, 200);
    assert_eq!(devices(&t, &a).await[1]["name"], "Den");
    for bad in ["", "   ", "a\nb", &"x".repeat(41)] {
        let (s, _) = call(&t, "PUT", "/v1/space/devices/me", &b, json!({"name": bad})).await;
        assert_eq!(s, 400, "{bad:?}");
    }
}

#[tokio::test]
async fn codes_are_single_use_and_expire() {
    let t = test_app();
    let a = t.account("alice").await;
    let code = start(&t, &a).await;
    assert_eq!(claim(&t, &Identity::generate(), &code).await.0, 200);
    let used = claim(&t, &Identity::generate(), &code).await;
    let code = start(&t, &a).await;
    t.advance(600);
    let expired = claim(&t, &Identity::generate(), &code).await;
    let wrong = claim(&t, &Identity::generate(), "2222-2222").await;
    let replaced = start(&t, &a).await;
    start(&t, &a).await;
    let replaced = claim(&t, &Identity::generate(), &replaced).await;
    for r in [&used, &expired, &wrong, &replaced] {
        assert_eq!(r.0, 400);
        assert_eq!(r.1["code"], "link_code_invalid");
        assert_eq!(r.1, used.1);
    }
}

#[tokio::test]
async fn keys_with_an_account_cannot_claim() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let linked = link(&t, &a).await;
    let code = start(&t, &a).await;
    for id in [&b, &linked, &a] {
        let (s, _) = claim(&t, id, &code).await;
        assert_eq!(s, 403);
    }
    // the code is still good
    assert_eq!(claim(&t, &Identity::generate(), &code).await.0, 200);
}

#[tokio::test]
async fn failed_claims_are_limited_per_address_and_overall() {
    let t = test_app();
    let a = t.account("alice").await;
    let code = start(&t, &a).await;
    for _ in 0..10 {
        let r = claim(&t, &Identity::generate(), "2222-2222").await;
        assert_eq!(r.0, 400);
    }
    // even the right code waits now
    let (s, v) = claim(&t, &Identity::generate(), &code).await;
    assert_eq!((s, v["code"].as_str()), (429, Some("rate_limited")));
    // another address may still try, until everybody together has failed 100 times
    for n in 0..90u8 {
        let ip = [10, 2, 0, n / 10];
        let r = claim_from(&t, &Identity::generate(), "2222-2222", ip).await;
        assert_eq!(r.0, 400, "{n}");
    }
    let r = claim_from(&t, &Identity::generate(), &code, [10, 3, 0, 1]).await;
    assert_eq!(r.0, 429);
    t.advance(3600);
    let code = start(&t, &a).await;
    assert_eq!(claim(&t, &Identity::generate(), &code).await.0, 200);
}

#[tokio::test]
async fn linked_computer_acts_as_the_account() {
    let t = test_app();
    let a = t.account("alice").await;
    t.account("bob").await;
    let b = link(&t, &a).await;

    let (s, v) = t
        .share("songs", &b, &meta("Ode to Joy", true), &midi(60))
        .await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["uploader"], "alice");
    let song = v["id"].as_str().unwrap().to_string();
    let score = json!({"song_id": song, "score": 100, "accuracy": 1.0, "stars": 3,
        "max_streak": 1, "notes_hit": 1, "notes_total": 1, "duration_secs": 1.0,
        "played_at": t.now()});
    let (s, v) = call(&t, "POST", "/v1/scores", &b, score).await;
    assert_eq!(s, 200, "{v}");
    let (_, board) = call(&t, "GET", &format!("/v1/scores/{song}"), &a, json!(null)).await;
    assert_eq!(board["me"]["nickname"], "alice");
    let (s, v) = call(&t, "POST", "/v1/follows/bob", &b, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    let (_, v) = call(&t, "GET", "/v1/follows", &a, json!(null)).await;
    assert_eq!(v[0]["nickname"], "bob");
}

#[tokio::test]
async fn removed_computer_is_refused_everywhere() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = link(&t, &a).await;
    let pending = start(&t, &b).await;
    let path = format!("/v1/space/devices/{}", b.public_hex());
    let (s, v) = call(&t, "DELETE", &path, &a, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    // a code the removed computer asked for is dead
    assert_eq!(claim(&t, &Identity::generate(), &pending).await.0, 400);
    for (m, p) in [
        ("GET", "/v1/follows"),
        ("GET", "/v1/credits"),
        ("POST", "/v1/link/start"),
        ("GET", "/v1/space/devices"),
    ] {
        let (s, v) = call(&t, m, p, &b, json!(null)).await;
        assert_eq!(
            (s, v["code"].as_str()),
            (403, Some("device_removed")),
            "{p}"
        );
    }
    let (s, _) = t
        .share("songs", &b, &meta("Ode to Joy", true), &midi(60))
        .await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = t
        .get_json(&format!("/v1/accounts/by-key/{}", b.public_hex()))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(devices(&t, &a).await.len(), 1);
    // removing it again finds nothing
    assert_eq!(call(&t, "DELETE", &path, &a, json!(null)).await.0, 404);
}

#[tokio::test]
async fn removing_the_first_computer_blocks_the_account_key() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = link(&t, &a).await;
    let path = format!("/v1/space/devices/{}", a.public_hex());
    assert_eq!(call(&t, "DELETE", &path, &b, json!(null)).await.0, 200);
    let (s, v) = call(&t, "GET", "/v1/follows", &a, json!(null)).await;
    assert_eq!((s, v["code"].as_str()), (403, Some("device_removed")));
    let (s, v) = call(&t, "POST", "/v1/accounts", &a, json!({"nickname": "alice"})).await;
    assert_eq!((s, v["code"].as_str()), (403, Some("device_removed")));
    let (s, _) = t
        .get_json(&format!("/v1/accounts/by-key/{}", a.public_hex()))
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(call(&t, "GET", "/v1/follows", &b, json!(null)).await.0, 200);
}

#[tokio::test]
async fn only_the_account_manages_its_computers() {
    let t = test_app();
    let a = t.account("alice").await;
    let other = t.account("bob").await;
    let b = link(&t, &a).await;
    let (s, v) = call(
        &t,
        "DELETE",
        &format!("/v1/space/devices/{}", b.public_hex()),
        &b,
        json!(null),
    )
    .await;
    assert_eq!((s, v["code"].as_str()), (403, Some("not_owner")));
    assert_eq!(devices(&t, &other).await.len(), 1);
    let path = format!("/v1/space/devices/{}", a.public_hex());
    assert_eq!(call(&t, "DELETE", &path, &other, json!(null)).await.0, 404);
    assert_eq!(devices(&t, &a).await.len(), 2);
    let stranger = Identity::generate();
    let (s, _) = call(&t, "GET", "/v1/space/devices", &stranger, json!(null)).await;
    assert_eq!(s, 404);
}

#[tokio::test]
async fn at_most_ten_computers() {
    let t = test_app();
    let a = t.account("alice").await;
    for _ in 0..9 {
        link(&t, &a).await;
        t.advance(60);
    }
    let (s, v) = call(&t, "POST", "/v1/link/start", &a, json!(null)).await;
    assert_eq!((s, v["code"].as_str()), (413, Some("too_large")));
    assert_eq!(devices(&t, &a).await.len(), 10);
}
