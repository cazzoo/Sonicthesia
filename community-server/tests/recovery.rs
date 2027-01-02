#![allow(clippy::result_large_err)] // `ApiFail` from `with_db`

mod common;
use common::*;
use community_proto::auth::Identity;
use serde_json::{Value, json};

const DAY: i64 = 24 * 60 * 60;

/// A signed JSON call. The clock moves first, so a repeated request is not a replay.
async fn call(t: &TestApp, method: &str, path: &str, id: &Identity, body: Value) -> (u16, Value) {
    t.advance(1);
    let (s, v) = t.json(method, path, Some(id), &body).await;
    (s.as_u16(), v)
}

async fn create(t: &TestApp, id: &Identity, nick: &str, recovery: &str) -> (u16, Value) {
    let body = json!({"nickname": nick, "recovery_key": recovery});
    call(t, "POST", "/v1/accounts", id, body).await
}

/// An account with a recovery code: (first computer, code).
async fn account(t: &TestApp, nick: &str) -> (Identity, Identity) {
    let (first, code) = (Identity::generate(), Identity::generate());
    let (s, v) = create(t, &first, nick, &code.public_hex()).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["recovery_key"], code.public_hex());
    (first, code)
}

/// Join a new computer with the code `code`.
async fn recover(t: &TestApp, code: &Identity) -> (u16, Value, Identity) {
    let new = Identity::generate();
    let body = json!({"device_key": new.public_hex(), "name": "New Mac"});
    let (s, v) = call(t, "POST", "/v1/link/recover", code, body).await;
    (s, v, new)
}

async fn replace(t: &TestApp, id: &Identity, code: &Identity) -> (u16, Value) {
    let body = json!({"recovery_key": code.public_hex()});
    call(t, "PUT", "/v1/space/recovery", id, body).await
}

async fn link(t: &TestApp, owner: &Identity) -> Identity {
    let (s, v) = call(t, "POST", "/v1/link/start", owner, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    let new = Identity::generate();
    let body = json!({"code": v["code"], "name": "Other"});
    let (s, v) = call(t, "POST", "/v1/link/claim", &new, body).await;
    assert_eq!(s, 200, "{v}");
    new
}

async fn devices(t: &TestApp, id: &Identity) -> (u16, Value) {
    call(t, "GET", "/v1/space/devices", id, json!(null)).await
}

async fn remove(t: &TestApp, by: &Identity, gone: &Identity) {
    let path = format!("/v1/space/devices/{}", gone.public_hex());
    let (s, v) = call(t, "DELETE", &path, by, json!(null)).await;
    assert_eq!(s, 200, "{v}");
}

#[tokio::test]
async fn the_code_gives_the_space_back_after_the_first_computer_is_removed() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    let thief = link(&t, &first).await;
    remove(&t, &thief, &first).await;

    let (s, v, _) = recover(&t, &first).await;
    assert_eq!(s, 403, "the removed computer's key is no code: {v}");
    assert_eq!(v["code"], "device_removed");

    let (s, v, new) = recover(&t, &code).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["public_key"], first.public_hex());
    assert!(v.get("recovery_key").is_none(), "{v}");
    let (s, v) = devices(&t, &new).await;
    assert_eq!(s, 200, "{v}");
    remove(&t, &new, &thief).await;

    let (_, v) = t
        .get_json(&format!("/v1/accounts/by-key/{}", first.public_hex()))
        .await;
    assert!(v.get("recovery_key").is_none(), "{v}");
    let (_, v) = t.get_json("/v1/players/alice").await;
    assert!(!v.to_string().contains(&code.public_hex()), "{v}");
}

#[tokio::test]
async fn a_full_list_of_computers_does_not_block_the_code() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    for _ in 1..10 {
        link(&t, &first).await;
    }
    let (s, _) = call(&t, "POST", "/v1/link/start", &first, json!(null)).await;
    assert_eq!(s, 413, "the list is full");
    let (s, v, new) = recover(&t, &code).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(devices(&t, &new).await.1.as_array().unwrap().len(), 11);
}

#[tokio::test]
async fn replacing_the_code_twice_keeps_the_first_one_for_30_days() {
    let t = test_app();
    let (first, k1) = account(&t, "alice").await;
    let (k2, k3) = (Identity::generate(), Identity::generate());
    assert_eq!(replace(&t, &first, &k2).await.0, 200);
    t.advance(10 * DAY);
    assert_eq!(replace(&t, &first, &k3).await.0, 200);

    assert_eq!(recover(&t, &k2).await.0, 404, "the middle one is dropped");
    assert_eq!(recover(&t, &k3).await.0, 200);
    t.advance(19 * DAY);
    assert_eq!(
        recover(&t, &k1).await.0,
        200,
        "29 days after it was replaced"
    );
    // Its owner came back: the newer code is gone, and this one has no end date any more.
    assert_eq!(recover(&t, &k3).await.0, 404);
    t.advance(100 * DAY);
    assert_eq!(recover(&t, &k1).await.0, 200);
}

#[tokio::test]
async fn a_replaced_code_stops_after_30_days() {
    let t = test_app();
    let (first, k1) = account(&t, "alice").await;
    let (k2, k3) = (Identity::generate(), Identity::generate());
    assert_eq!(replace(&t, &first, &k2).await.0, 200);
    assert_eq!(recover(&t, &k2).await.0, 200);
    t.advance(30 * DAY);
    assert_eq!(recover(&t, &k1).await.0, 404);
    assert_eq!(recover(&t, &k2).await.0, 200);
    // The old one has run out, so the next replacement keeps the current one.
    assert_eq!(replace(&t, &first, &k3).await.0, 200);
    assert_eq!(recover(&t, &k2).await.0, 200);
}

#[tokio::test]
async fn an_account_without_a_code_can_make_one() {
    let t = test_app();
    let a = t.account("alice").await;
    let code = Identity::generate();
    assert_eq!(replace(&t, &a, &code).await.0, 200);
    assert_eq!(recover(&t, &code).await.0, 200);
}

#[tokio::test]
async fn a_recovery_key_is_no_account_and_no_computer() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    let replaced = code;
    let code = Identity::generate();
    assert_eq!(replace(&t, &first, &code).await.0, 200);
    let (s, v) = call(&t, "POST", "/v1/link/start", &first, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    let link_code = v["code"].clone();
    for key in [&code, &replaced] {
        let (s, v) = create(&t, key, "mallory", &Identity::generate().public_hex()).await;
        assert_eq!(s, 403, "{v}");
        let body = json!({"code": link_code, "name": "x"});
        let (s, v) = call(&t, "POST", "/v1/link/claim", key, body).await;
        assert_eq!(s, 403, "{v}");
        assert_eq!(devices(&t, key).await.0, 404);
        assert_eq!(replace(&t, key, &Identity::generate()).await.0, 404);
        let (s, v) = call(&t, "DELETE", "/v1/accounts/me", key, json!(null)).await;
        assert_eq!(s, 404, "{v}");
    }
}

#[tokio::test]
async fn malformed_reused_and_duplicate_keys_are_refused() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    let second = link(&t, &first).await;
    let (bob, bob_code) = account(&t, "bob").await;
    let used = [&first, &second, &code, &bob, &bob_code].map(Identity::public_hex);
    let upper = Identity::generate().public_hex().to_uppercase();
    // The last one is the point of order 1: any signature would pass for it.
    let malformed = [
        String::new(),
        "ab".into(),
        "z".repeat(64),
        upper,
        format!("01{}", "0".repeat(62)),
    ];

    let new = Identity::generate();
    for key in malformed.iter().chain(&used) {
        let want = if used.contains(key) { 403 } else { 400 };
        let (s, v) = create(&t, &new, "carol", key).await;
        assert_eq!(s, want, "create {key:?} {v}");
        let body = json!({"recovery_key": key});
        let (s, v) = call(&t, "PUT", "/v1/space/recovery", &first, body).await;
        assert_eq!(s, want, "replace {key:?} {v}");
        let body = json!({"device_key": key, "name": "x"});
        let (s, v) = call(&t, "POST", "/v1/link/recover", &code, body).await;
        assert_eq!(s, want, "recover {key:?} {v}");
    }
    let (s, v) = create(&t, &new, "carol", &new.public_hex()).await;
    assert_eq!(s, 403, "the code is not the computer's key: {v}");
    assert_eq!(recover(&t, &code).await.0, 200, "nothing changed");
}

#[tokio::test]
async fn a_repeated_creation_names_the_code_the_account_has() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    let (s, v) = create(&t, &first, "alice", &Identity::generate().public_hex()).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["recovery_key"], code.public_hex());
}

#[tokio::test]
async fn a_banned_or_deleted_account_cannot_be_recovered() {
    let t = test_app();
    let (first, code) = account(&t, "alice").await;
    let (_, bob_code) = account(&t, "bob").await;
    t.state
        .with_db(|c| Ok(c.execute("UPDATE accounts SET banned = 1 WHERE nickname = 'bob'", [])?))
        .unwrap();
    assert_eq!(recover(&t, &bob_code).await.0, 403);

    let old = code;
    let code = Identity::generate();
    assert_eq!(replace(&t, &first, &code).await.0, 200);
    let (s, v) = call(&t, "DELETE", "/v1/accounts/me", &first, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(recover(&t, &code).await.0, 404);
    assert_eq!(recover(&t, &old).await.0, 404);
    let left: i64 = t
        .state
        .with_db(|c| {
            Ok(c.query_row(
                "SELECT count(*) FROM accounts WHERE nickname = 'alice' AND (recovery_key,
                 old_recovery_key, old_recovery_until) IS NOT (NULL, NULL, NULL)",
                [],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(left, 0);
}
