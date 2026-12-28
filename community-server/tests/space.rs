#![allow(clippy::result_large_err)] // `ApiFail` from `with_db`

mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::api::ItemKind;
use community_proto::auth::Identity;
use community_proto::ids::song_id;
use community_server::admin::{self, TakedownReason};
use community_server::credits;
use serde_json::{Value, json};

/// A signed JSON call. The clock moves first, so a repeated request is not a replay.
async fn call(t: &TestApp, method: &str, path: &str, id: &Identity, body: Value) -> (u16, Value) {
    t.advance(1);
    let (s, v) = t.json(method, path, Some(id), &body).await;
    (s.as_u16(), v)
}

async fn upload(t: &TestApp, id: &Identity, file: &[u8]) -> (u16, Value) {
    t.advance(1);
    let (ct, body) = multipart(&json!({"title": "Minuet", "subtitle": "Bach"}), file);
    let (s, b) = t
        .raw(
            "POST",
            "/v1/space/songs",
            Some(id),
            None,
            Some(&ct),
            body,
            [10, 0, 0, 2],
        )
        .await;
    (s.as_u16(), serde_json::from_slice(&b).unwrap_or_default())
}

async fn pick(t: &TestApp, id: &Identity, sha: &str) -> (u16, Value) {
    let body = json!({"title": "Ode to Joy", "subtitle": "Beethoven"});
    call(t, "PUT", &format!("/v1/space/songs/{sha}"), id, body).await
}

async fn info(t: &TestApp, id: &Identity) -> Value {
    let (s, v) = call(t, "GET", "/v1/space", id, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    v
}

async fn download(t: &TestApp, id: &Identity, sha: &str) -> (u16, Vec<u8>) {
    t.advance(1);
    let path = format!("/v1/space/songs/{sha}/file");
    let (s, b) = t.call("GET", &path, Some(id), vec![]).await;
    (s.as_u16(), b)
}

async fn delete(t: &TestApp, id: &Identity, sha: &str) -> (u16, Value) {
    let path = format!("/v1/space/songs/{sha}");
    call(t, "DELETE", &path, id, json!(null)).await
}

async fn share(t: &TestApp, id: &Identity, file: &[u8]) -> String {
    let (s, v) = t.share("songs", id, &meta("Ode to Joy", true), file).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    v["id"].as_str().unwrap().to_string()
}

fn takedown(t: &TestApp, sha: &str) {
    t.state
        .with_db(|c| {
            admin::takedown(
                c,
                t.dir.path(),
                t.now(),
                ItemKind::Song,
                sha,
                TakedownReason::Copyright,
                None,
                3,
            )
            .unwrap();
            Ok(())
        })
        .unwrap();
}

fn balance(t: &TestApp, id: &Identity) -> i64 {
    t.state
        .with_db(|c| Ok(credits::balance(c, &id.public_hex())?))
        .unwrap()
}

#[tokio::test]
async fn twenty_own_songs_fit_and_catalogue_songs_never_count() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let v = info(&t, &a).await;
    assert_eq!(v["places_total"], 20);
    assert_eq!(v["places_used"], 0);
    assert_eq!(v["pack_places"], 10);
    assert_eq!(v["pack_cost_secs"], 600);
    assert_eq!(v["balance_secs"], 180);
    let shared = share(&t, &b, &midi(90)).await;
    for n in 0..20 {
        let (s, v) = upload(&t, &a, &midi(30 + n)).await;
        assert_eq!(s, 200, "{v}");
    }
    let (s, v) = upload(&t, &a, &midi(60)).await;
    assert_eq!((s, v["code"].as_str()), (409, Some("space_full")));
    assert!(!t.state.file_path(&song_id(&midi(60))).exists());
    // already there: unchanged, even when full
    let (s, v) = upload(&t, &a, &midi(30)).await;
    assert_eq!((s, v["places_used"].as_u64()), (200, Some(20)));
    // an uploaded copy of a catalogue song, and a pick of one, take no place
    let (s, v) = upload(&t, &a, &midi(90)).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["places_used"], 20);
    let other = share(&t, &b, &midi(91)).await;
    let (s, v) = pick(&t, &a, &other).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["places_used"], 20);
    let songs = v["songs"].as_array().unwrap();
    assert_eq!(songs.len(), 22);
    let find = |sha: &str| songs.iter().find(|s| s["id"] == sha).unwrap().clone();
    assert_eq!(find(&shared)["from_catalogue"], true);
    assert_eq!(find(&shared)["shared_by"], "bob");
    assert_eq!(find(&shared)["title"], "Minuet");
    assert_eq!(find(&other)["title"], "Ode to Joy");
    assert_eq!(find(&other)["size"], midi(91).len());
    let own = find(&song_id(&midi(30)));
    assert_eq!(own["from_catalogue"], false);
    assert_eq!(own["shared_by"], Value::Null);
}

#[tokio::test]
async fn picks_need_a_visible_catalogue_song_and_files_are_private() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let (s, _) = upload(&t, &a, &midi(60)).await;
    assert_eq!(s, 200);
    let mine = song_id(&midi(60));
    // somebody else's private song cannot be picked or read
    assert_eq!(pick(&t, &b, &mine).await.0, 404);
    assert_eq!(download(&t, &b, &mine).await.0, 404);
    assert_eq!(delete(&t, &b, &mine).await.0, 404);
    assert_eq!(pick(&t, &b, &"0".repeat(64)).await.0, 404);
    let hidden = share(&t, &b, &midi(61)).await;
    t.state
        .with_db(|c| {
            admin::set_hidden(c, ItemKind::Song, &hidden, true).unwrap();
            Ok(())
        })
        .unwrap();
    assert_eq!(pick(&t, &a, &hidden).await.0, 404);
    assert_eq!(download(&t, &a, &mine).await, (200, midi(60)));
}

#[tokio::test]
async fn bad_uploads_write_nothing() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, v) = upload(&t, &a, b"not a midi file").await;
    assert_eq!((s, v["code"].as_str()), (400, Some("invalid_file")));
    let stranger = Identity::generate();
    assert_eq!(upload(&t, &stranger, &midi(60)).await.0, 404);
    assert!(!t.state.file_path(&song_id(&midi(60))).exists());
    assert!(info(&t, &a).await["songs"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn withdrawn_song_stays_for_holders_and_takedown_removes_it() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let sha = share(&t, &b, &midi(60)).await;
    assert_eq!(pick(&t, &a, &sha).await.0, 200);
    let (s, _) = call(&t, "DELETE", &format!("/v1/songs/{sha}"), &b, json!(null)).await;
    assert_eq!(s, 200);
    let v = info(&t, &a).await;
    assert_eq!(v["places_used"], 1);
    assert_eq!(v["songs"][0]["from_catalogue"], false);
    assert_eq!(download(&t, &a, &sha).await, (200, midi(60)));

    takedown(&t, &sha);
    assert!(!t.state.file_path(&sha).exists());
    assert!(info(&t, &a).await["songs"].as_array().unwrap().is_empty());
    assert_eq!(download(&t, &a, &sha).await.0, 404);
    assert_eq!(pick(&t, &a, &sha).await.0, 404);
    let (s, v) = upload(&t, &a, &midi(60)).await;
    assert_eq!((s, v["code"].as_str()), (403, Some("struck")));
    assert!(!t.state.file_path(&sha).exists());
}

#[tokio::test]
async fn buying_places() {
    let t = test_app_with(|c| c.space.free_places = 1);
    let a = t.account("alice").await;
    let buy = json!({"request_id": "req-1"});
    let (s, v) = call(&t, "POST", "/v1/space/places", &a, buy.clone()).await;
    assert_eq!((s, v["code"].as_str()), (402, Some("insufficient_credits")));
    let rows: i64 = t
        .state
        .with_db(|c| {
            Ok(c.query_row(
                "SELECT (SELECT count(*) FROM credit_ledger) + (SELECT count(*) FROM space_places)",
                [],
                |r| r.get(0),
            )?)
        })
        .unwrap();
    assert_eq!(rows, 0);

    t.state
        .with_db(|c| {
            admin::credits_grant(c, t.now(), "alice", 20, None).unwrap();
            Ok(())
        })
        .unwrap();
    let (s, v) = call(&t, "POST", "/v1/space/places", &a, buy.clone()).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["places_total"], 11);
    // 20 granted + 3 free - 10 spent
    assert_eq!(v["balance_secs"], 13 * 60);
    let (s, v) = call(&t, "POST", "/v1/space/places", &a, buy).await;
    assert_eq!(s, 200, "{v}");
    assert_eq!(v["places_total"], 11);
    assert_eq!(balance(&t, &a), 13 * 60);
    for bad in ["", "a b", &"x".repeat(65)] {
        let body = json!({"request_id": bad});
        assert_eq!(call(&t, "POST", "/v1/space/places", &a, body).await.0, 400);
    }
    for n in 0..11 {
        assert_eq!(upload(&t, &a, &midi(40 + n)).await.0, 200);
    }
    assert_eq!(upload(&t, &a, &midi(70)).await.0, 409);
}

#[tokio::test]
async fn deleting_keeps_a_file_somebody_else_holds() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    assert_eq!(upload(&t, &a, &midi(60)).await.0, 200);
    assert_eq!(upload(&t, &b, &midi(60)).await.0, 200);
    let sha = song_id(&midi(60));
    let (s, v) = delete(&t, &a, &sha).await;
    assert_eq!(s, 200, "{v}");
    assert!(v["songs"].as_array().unwrap().is_empty());
    assert!(t.state.file_path(&sha).exists());
    assert_eq!(download(&t, &b, &sha).await, (200, midi(60)));
    assert_eq!(delete(&t, &b, &sha).await.0, 200);
    assert!(!t.state.file_path(&sha).exists());
    // a catalogue song keeps its file
    let shared = share(&t, &b, &midi(61)).await;
    assert_eq!(pick(&t, &a, &shared).await.0, 200);
    assert_eq!(delete(&t, &a, &shared).await.0, 200);
    assert!(t.state.file_path(&shared).exists());
}

#[tokio::test]
async fn changes_are_limited_per_day() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let sha = share(&t, &b, &midi(60)).await;
    for _ in 0..200 {
        assert_eq!(pick(&t, &a, &sha).await.0, 200);
        assert_eq!(delete(&t, &a, &sha).await.0, 200);
    }
    let (s, v) = pick(&t, &a, &sha).await;
    assert_eq!((s, v["code"].as_str()), (429, Some("rate_limited")));
    t.advance(86_400);
    assert_eq!(pick(&t, &a, &sha).await.0, 200);
}
