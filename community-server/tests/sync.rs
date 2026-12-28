#![allow(clippy::result_large_err)] // `ApiFail` from `with_db`

mod common;
use common::*;
use community_proto::auth::Identity;
use community_proto::ids::song_id;
use rusqlite::params;
use serde_json::{Value, json};

/// A signed JSON call. The clock moves first, so a repeated request is not a replay.
async fn call(t: &TestApp, method: &str, path: &str, id: &Identity, body: Value) -> (u16, Value) {
    t.advance(1);
    let (s, v) = t.json(method, path, Some(id), &body).await;
    (s.as_u16(), v)
}

fn push(collection: &str, id: &str, base_rev: i64, body: &str) -> Value {
    json!({"collection": collection, "id": id, "base_rev": base_rev, "body": body,
        "deleted": false})
}

/// What a computer remembers between two syncs.
#[derive(Default, Clone)]
struct Seen {
    since: i64,
    epoch: Option<String>,
}

async fn sync(t: &TestApp, id: &Identity, seen: &mut Seen, pushes: Vec<Value>) -> (u16, Value) {
    let body = json!({"since": seen.since, "epoch": seen.epoch, "push": pushes});
    let (s, v) = call(t, "POST", "/v1/sync", id, body).await;
    if s == 200 {
        seen.since = v["rev"].as_i64().unwrap();
        seen.epoch = Some(v["epoch"].as_str().unwrap().to_string());
    }
    (s, v)
}

async fn ok(t: &TestApp, id: &Identity, seen: &mut Seen, pushes: Vec<Value>) -> Value {
    let (s, v) = sync(t, id, seen, pushes).await;
    assert_eq!(s, 200, "{v}");
    v
}

fn ids(v: &Value, list: &str) -> Vec<String> {
    v[list]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["id"].as_str().unwrap().to_string())
        .collect()
}

fn count(t: &TestApp, table: &str, id: &Identity) -> i64 {
    t.state
        .with_db(|c| {
            Ok(c.query_row(
                &format!("SELECT count(*) FROM {table} WHERE account_key = ?1"),
                params![id.public_hex()],
                |r| r.get(0),
            )?)
        })
        .unwrap()
}

/// Link a second computer to the account of `first`.
async fn link(t: &TestApp, first: &Identity) -> Identity {
    let (s, v) = call(t, "POST", "/v1/link/start", first, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    let new = Identity::generate();
    let body = json!({"code": v["code"], "name": "Mac"});
    let (s, v) = call(t, "POST", "/v1/link/claim", &new, body).await;
    assert_eq!(s, 200, "{v}");
    new
}

#[tokio::test]
async fn two_computers_converge_and_a_stale_base_conflicts() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = link(&t, &a).await;
    let (mut sa, mut sb) = (Seen::default(), Seen::default());
    let v = ok(&t, &a, &mut sa, vec![push("xp", "one", 0, "{\"a\":1}")]).await;
    assert_eq!(v["accepted"][0]["rev"], 1);
    assert_eq!(v["rev"], 1);
    assert_eq!(ids(&v, "changes"), Vec::<String>::new());
    let v = ok(&t, &b, &mut sb, vec![push("xp", "two", 0, "2")]).await;
    assert_eq!(v["accepted"][0]["rev"], 2);
    assert_eq!(ids(&v, "changes"), ["one"]);
    assert_eq!(v["changes"][0]["body"], "{\"a\":1}");
    let v = ok(&t, &a, &mut sa, vec![]).await;
    assert_eq!(ids(&v, "changes"), ["two"]);
    assert_eq!(sa.epoch, sb.epoch);
    assert_eq!(sa.since, sb.since);

    ok(&t, &a, &mut sa, vec![push("xp", "one", 1, "newer")]).await;
    // Stale base: the current record comes back once, in conflicts only.
    let v = ok(&t, &b, &mut sb, vec![push("xp", "one", 1, "mine")]).await;
    assert_eq!(v["accepted"], json!([]));
    assert_eq!(v["conflicts"][0]["body"], "newer");
    assert_eq!(v["conflicts"][0]["rev"], 3);
    assert_eq!(ids(&v, "changes"), Vec::<String>::new());
    // A record the server does not have, pushed with a base.
    let v = ok(&t, &b, &mut sb, vec![push("xp", "ghost", 7, "x")]).await;
    assert_eq!(
        v["conflicts"][0],
        json!({"collection": "xp", "id": "ghost", "rev": 0, "body": "", "deleted": false})
    );
    assert_eq!(count(&t, "sync_records", &a), 2);
}

#[tokio::test]
async fn pages_lose_nothing_even_with_pushes_between_them() {
    let t = test_app();
    let a = t.account("alice").await;
    let mut writer = Seen::default();
    for chunk in 0..3 {
        let pushes = (0..400)
            .map(|n| push("xp", &format!("{}", chunk * 400 + n), 0, "1"))
            .collect();
        ok(&t, &a, &mut writer, pushes).await;
    }
    let mut reader = Seen::default();
    let mut got = std::collections::BTreeSet::new();
    let v = ok(&t, &a, &mut reader, vec![]).await;
    assert_eq!(v["more"], true);
    assert_eq!(v["rev"], 500);
    got.extend(ids(&v, "changes"));
    // Between two pages: a new record, and an already returned one changes.
    let mut late = writer.clone();
    ok(
        &t,
        &a,
        &mut late,
        vec![push("xp", "late", 0, "1"), push("xp", "0", 1, "2")],
    )
    .await;
    // A push that rides on a page: its records are not repeated in the changes of that page.
    let v = ok(&t, &a, &mut reader, vec![push("xp", "mine", 0, "1")]).await;
    assert_eq!(v["more"], true);
    assert_eq!(v["rev"], 1000);
    got.extend(ids(&v, "changes"));
    let v = ok(&t, &a, &mut reader, vec![]).await;
    assert_eq!(v["more"], false);
    assert_eq!(v["rev"], 1203);
    got.extend(ids(&v, "changes"));
    let changed: Vec<_> = v["changes"].as_array().unwrap().iter().collect();
    assert!(changed.iter().any(|r| r["id"] == "0" && r["body"] == "2"));
    assert_eq!(got.len(), 1202);

    // Pages are also cut by size.
    let big = "x".repeat(256 * 1024);
    let b = t.account("bob").await;
    let mut w = Seen::default();
    for chunk in 0..2 {
        let pushes = (0..6)
            .map(|n| push("run", &format!("{chunk}-{n}"), 0, &big))
            .collect();
        ok(&t, &b, &mut w, pushes).await;
    }
    let mut r = Seen::default();
    let v = ok(&t, &b, &mut r, vec![]).await;
    assert_eq!(
        (v["more"].as_bool(), ids(&v, "changes").len()),
        (Some(true), 7)
    );
    let v = ok(&t, &b, &mut r, vec![]).await;
    assert_eq!(
        (v["more"].as_bool(), ids(&v, "changes").len()),
        (Some(false), 5)
    );
}

#[tokio::test]
async fn accounts_are_isolated_and_strangers_refused() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let (mut sa, mut sb) = (Seen::default(), Seen::default());
    ok(&t, &a, &mut sa, vec![push("xp", "one", 0, "secret")]).await;
    let v = ok(&t, &b, &mut sb, vec![]).await;
    assert_eq!(v["changes"], json!([]));
    assert_eq!(v["rev"], 0);
    assert_ne!(sa.epoch, sb.epoch);
    let v = ok(&t, &b, &mut sb, vec![push("xp", "one", 0, "bob's")]).await;
    assert_eq!(v["accepted"][0]["rev"], 1);
    let stranger = Identity::generate();
    assert_eq!(
        sync(&t, &stranger, &mut Seen::default(), vec![]).await.0,
        404
    );
}

#[tokio::test]
async fn limits_write_nothing() {
    let t = test_app();
    let a = t.account("alice").await;
    let mut seen = Seen::default();
    ok(&t, &a, &mut seen, vec![]).await;
    let fine = push("xp", "fine", 0, "1");
    let big = "x".repeat(256 * 1024 + 1);
    let long = "x".repeat(201);
    for bad in [
        push("Xp", "a", 0, "1"),
        push("", "a", 0, "1"),
        push("abcdefghijklmnopqrstuvwxy", "a", 0, "1"),
        push("xp", "", 0, "1"),
        push("xp", "a\n", 0, "1"),
        push("xp", &long, 0, "1"),
        push("xp", "a", 0, &big),
    ] {
        let (s, v) = sync(&t, &a, &mut seen, vec![fine.clone(), bad]).await;
        assert_eq!((s, v["code"].as_str()), (413, Some("too_large")), "{v}");
    }
    let many = (0..501)
        .map(|n| push("xp", &n.to_string(), 0, "1"))
        .collect();
    assert_eq!(sync(&t, &a, &mut seen, many).await.0, 413);
    let body = "x".repeat(250 * 1024);
    let heavy = (0..9)
        .map(|n| push("xp", &n.to_string(), 0, &body))
        .collect();
    assert_eq!(sync(&t, &a, &mut seen, heavy).await.0, 413);
    assert_eq!(count(&t, "sync_records", &a), 0);

    // The account's total size.
    let set = |sql: &str| {
        t.state
            .with_db(|c| Ok(c.execute(sql, params![a.public_hex()])?))
            .unwrap()
    };
    set("UPDATE sync_state SET bytes = 64 * 1024 * 1024 - 1 WHERE account_key = ?1");
    let (s, _) = sync(&t, &a, &mut seen, vec![push("xp", "a", 0, "12")]).await;
    assert_eq!(s, 413);
    assert_eq!(count(&t, "sync_records", &a), 0);
    ok(&t, &a, &mut seen, vec![push("xp", "a", 0, "1")]).await;

    // The account's number of records.
    set(
        "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 99999)
         INSERT INTO sync_records SELECT ?1, 'fill', i, 0, '', 0, 0 FROM n",
    );
    set("UPDATE sync_state SET bytes = 1 WHERE account_key = ?1");
    let (s, _) = sync(&t, &a, &mut seen, vec![push("xp", "b", 0, "1")]).await;
    assert_eq!(s, 413);
    assert_eq!(count(&t, "sync_records", &a), 100_000);
    // Writing over an existing record still works.
    ok(&t, &a, &mut seen, vec![push("xp", "a", 1, "2")]).await;
}

#[tokio::test]
async fn deleting_the_space_changes_the_epoch() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = link(&t, &a).await;
    // Without an epoch, only a first sync is taken.
    let mut lost = Seen {
        since: 3,
        epoch: None,
    };
    let (s, v) = sync(&t, &a, &mut lost, vec![push("xp", "one", 0, "1")]).await;
    assert_eq!((s, v["code"].as_str()), (409, Some("space_reset")));
    assert_eq!(count(&t, "sync_records", &a), 0);

    let (mut sa, mut sb) = (Seen::default(), Seen::default());
    ok(&t, &a, &mut sa, vec![push("xp", "one", 0, "1")]).await;
    ok(&t, &b, &mut sb, vec![]).await;
    assert_eq!(
        call(&t, "DELETE", "/v1/space", &a, json!(null)).await.0,
        200
    );
    assert_eq!(count(&t, "sync_records", &a), 0);
    for (id, seen) in [(&a, &mut sa), (&b, &mut sb)] {
        let (s, v) = sync(&t, id, seen, vec![push("xp", "one", 1, "1")]).await;
        assert_eq!((s, v["code"].as_str()), (409, Some("space_reset")));
    }
    assert_eq!(count(&t, "sync_records", &a), 0);
    // Asked again, the computer starts from nothing and gets the new epoch.
    let mut fresh = Seen::default();
    let v = ok(&t, &b, &mut fresh, vec![push("xp", "one", 0, "1")]).await;
    assert_eq!(v["rev"], 1);
    assert_ne!(fresh.epoch, sa.epoch);
}

async fn upload(t: &TestApp, id: &Identity, file: &[u8]) {
    t.advance(1);
    let (ct, body) = multipart(&json!({"title": "Minuet", "subtitle": "Bach"}), file);
    let (s, _) = t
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
    assert_eq!(s.as_u16(), 200);
}

#[tokio::test]
async fn deleting_the_space_or_the_account() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let linked = link(&t, &a).await;
    let mine = midi(60);
    let both = midi(61);
    upload(&t, &a, &mine).await;
    upload(&t, &a, &both).await;
    upload(&t, &b, &both).await;
    ok(
        &t,
        &a,
        &mut Seen::default(),
        vec![push("xp", "one", 0, "1")],
    )
    .await;
    let bought = |t: &TestApp| {
        t.state
            .with_db(|c| {
                c.execute(
                    "INSERT INTO space_places(account_key, places, request_id, created_at)
                     VALUES (?1, 10, 'r', 0)",
                    params![a.public_hex()],
                )?;
                Ok(())
            })
            .unwrap()
    };
    bought(&t);

    assert_eq!(
        call(&t, "DELETE", "/v1/space", &a, json!(null)).await.0,
        200
    );
    assert_eq!(count(&t, "space_songs", &a), 0);
    assert_eq!(count(&t, "sync_records", &a), 0);
    assert_eq!(count(&t, "devices", &a), 2);
    assert_eq!(count(&t, "space_places", &a), 1);
    assert!(!t.state.file_path(&song_id(&mine)).exists());
    assert!(t.state.file_path(&song_id(&both)).exists());
    let (s, v) = call(&t, "GET", "/v1/space", &linked, json!(null)).await;
    assert_eq!((s, v["places_total"].as_u64()), (200, Some(30)));

    upload(&t, &a, &mine).await;
    ok(
        &t,
        &a,
        &mut Seen::default(),
        vec![push("xp", "one", 0, "1")],
    )
    .await;
    let (s, _) = call(&t, "POST", "/v1/link/start", &a, json!(null)).await;
    assert_eq!(s, 200);
    let (s, v) = call(&t, "DELETE", "/v1/accounts/me", &a, json!(null)).await;
    assert_eq!(s, 200, "{v}");
    for table in [
        "devices",
        "link_codes",
        "space_songs",
        "sync_records",
        "sync_state",
    ] {
        assert_eq!(count(&t, table, &a), 0, "{table}");
    }
    assert!(!t.state.file_path(&song_id(&mine)).exists());
    assert!(t.state.file_path(&song_id(&both)).exists());
    assert_eq!(sync(&t, &a, &mut Seen::default(), vec![]).await.0, 404);
}

#[tokio::test]
async fn conflicts_stop_at_the_page_size_and_the_rest_is_left_for_later() {
    let t = test_app();
    let a = t.account("alice").await;
    let big = "x".repeat(256 * 1024);
    let mut writer = Seen::default();
    for n in 0..10 {
        ok(
            &t,
            &a,
            &mut writer,
            vec![push("xp", &format!("r{n}"), 0, &big)],
        )
        .await;
    }
    let mut stale: Vec<Value> = (0..10)
        .map(|n| push("xp", &format!("r{n}"), 0, "1"))
        .collect();
    stale.push(push("xp", "new", 0, "1"));
    let mut reader = Seen::default();
    let v = ok(&t, &a, &mut reader, stale).await;
    // 8 bodies of 256 KiB are 2 MiB: what follows is neither judged nor written.
    assert_eq!(v["conflicts"].as_array().unwrap().len(), 8);
    assert_eq!(v["accepted"], json!([]));
    assert_eq!(count(&t, "sync_records", &a), 10);
    // The records left out are not hidden from the changes, or `since` would pass them.
    assert_eq!(ids(&v, "changes"), ["r8", "r9"]);
}
