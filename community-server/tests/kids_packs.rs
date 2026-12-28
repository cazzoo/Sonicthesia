mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::api::ItemKind;
use community_proto::auth::Identity;
use community_server::admin::{self, TakedownReason};
use serde_json::{Value, json};

const A: &str = "aaaaaaaa";

fn pack(id: &str, title: &str, kind: &str, age: u8, stones: usize) -> String {
    let stones: Vec<String> = (1..=stones)
        .map(|i| format!("(id: {i}, activity: Light, notes: [0, 1])"))
        .collect();
    format!(
        r#"(format: 1, id: "{id}", kind: {kind}, title: "{title}", age: {age}, picture: Boat, stones: [{}])"#,
        stones.join(", ")
    )
}

/// What the sender claims; everything but the rights tick must be ignored.
fn lie() -> Value {
    json!({"title": "Lie", "subtitle": "Lie", "difficulty": 5, "tags": ["age-6", "game"], "rights_confirmed": true})
}

async fn share(t: &TestApp, id: &Identity, file: &str) -> (StatusCode, Value) {
    t.share("kids-packs", id, &lie(), file.as_bytes()).await
}

fn titles(v: &Value) -> Vec<String> {
    v["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["title"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn everything_shown_comes_from_the_file() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, v) = share(&t, &a, &pack(A, "Boat ride", "Course", 4, 5)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["kind"], "kids_pack");
    assert_eq!(v["id"], format!("alice/{A}"));
    assert_eq!(v["title"], "Boat ride");
    assert_eq!(v["subtitle"], "Course, 5 stones");
    assert_eq!(v["tags"], json!(["course", "age-4", "pic-boat"]));
    let (_, v) = share(&t, &a, &pack("bbbbbbbb", "One", "Game", 3, 1)).await;
    assert_eq!(v["subtitle"], "Game");
    // The rights tick is the sender's.
    let file = pack("cccccccc", "No", "Game", 3, 1);
    let (s, v) = t
        .share("kids-packs", &a, &meta("x", false), file.as_bytes())
        .await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("rights_required"))
    );
}

#[tokio::test]
async fn hostile_files_are_refused() {
    let t = test_app();
    let a = t.account("alice").await;
    let good = pack(A, "T", "Game", 4, 1);
    let cases = [
        good.replacen("format: 1", "format: 2", 1),
        good.replacen("format: 1", "extra: 1, format: 1", 1),
        good.replacen(A, "../../aaaa", 1),
        good.replacen(A, "short", 1),
        good.replacen("\"T\"", "\"a\\u{202e}b\"", 1),
        good.replacen("[0, 1]", "[0, 9]", 1),
        "nonsense".to_string(),
    ];
    for file in cases {
        let (s, v) = share(&t, &a, &file).await;
        assert_eq!(
            (s, v["code"].as_str()),
            (StatusCode::BAD_REQUEST, Some("invalid_file")),
            "{file}"
        );
    }
    let big = format!("{good}{}", " ".repeat(16 * 1024));
    let (s, v) = share(&t, &a, &big).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::PAYLOAD_TOO_LARGE, Some("too_large"))
    );
    let (_, v) = t.get_json("/v1/kids-packs").await;
    assert!(titles(&v).is_empty());
}

#[tokio::test]
async fn daily_limit_is_counted_before_parsing() {
    let t = test_app_with(|c| c.limits.uploads_per_key_per_day = 1);
    let a = t.account("alice").await;
    let (s, _) = share(&t, &a, &pack(A, "T", "Game", 4, 1)).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, v) = share(&t, &a, "nonsense").await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))
    );
}

#[tokio::test]
async fn filters_combine_and_are_closed_sets() {
    let t = test_app();
    let a = t.account("alice").await;
    share(&t, &a, &pack("aaaaaaaa", "Moon game", "Game", 3, 1)).await;
    share(&t, &a, &pack("bbbbbbbb", "Moon path", "Course", 4, 2)).await;
    share(&t, &a, &pack("cccccccc", "100% path", "Course", 3, 2)).await;
    // A song with look-alike user tags never shows up, nor does a kids pack among songs.
    let tagged = json!({"title": "Tagged", "subtitle": "", "difficulty": 1, "tags": ["course", "age-3"], "rights_confirmed": true});
    let (s, _) = t.share("songs", &a, &tagged, &midi(60)).await;
    assert_eq!(s, StatusCode::CREATED);

    let (_, v) = t.get_json("/v1/kids-packs").await;
    assert_eq!(titles(&v), ["100% path", "Moon path", "Moon game"]);
    let (_, v) = t.get_json("/v1/kids-packs?kind=course").await;
    assert_eq!(titles(&v), ["100% path", "Moon path"]);
    let (_, v) = t.get_json("/v1/kids-packs?age=3").await;
    assert_eq!(titles(&v), ["100% path", "Moon game"]);
    let (_, v) = t
        .get_json("/v1/kids-packs?kind=course&age=3&q=path&sort=popular&page=0")
        .await;
    assert_eq!(titles(&v), ["100% path"]);
    let (_, v) = t.get_json("/v1/kids-packs?q=%25").await;
    assert_eq!(titles(&v), ["100% path"]);
    let (_, v) = t.get_json("/v1/kids-packs?q=_").await;
    assert!(titles(&v).is_empty());
    let (_, v) = t.get_json("/v1/kids-packs?age=3&page=1").await;
    assert!(titles(&v).is_empty());
    for bad in [
        "kind=",
        "kind=Game",
        "kind=song",
        "kind=cour%25",
        "age=",
        "age=2",
        "age=7",
        "age=04",
        "age=%22",
    ] {
        let (s, _) = t.get_json(&format!("/v1/kids-packs?{bad}")).await;
        assert_eq!(s, StatusCode::BAD_REQUEST, "{bad}");
    }
    for path in ["/v1/songs", "/v1/courses"] {
        let (_, v) = t.get_json(path).await;
        for item in v["items"].as_array().unwrap() {
            assert_ne!(item["kind"], "kids_pack");
        }
    }
    let (_, v) = t.get_json("/v1/songs").await;
    assert_eq!(titles(&v), ["Tagged"]);
    let (s, _) = t.get_json(&format!("/v1/courses/alice/{A}")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn update_and_delete_are_the_owners() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    share(&t, &a, &pack(A, "One", "Game", 4, 1)).await;
    let (s, v) = share(&t, &a, &pack(A, "Two", "Game", 4, 1)).await;
    assert_eq!(
        (s, v["version"].as_u64(), v["title"].as_str()),
        (StatusCode::OK, Some(2), Some("Two"))
    );
    // Another account's same id is another item and leaves hers alone.
    let (s, v) = share(&t, &b, &pack(A, "Bob's", "Game", 4, 1)).await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(v["id"], format!("bob/{A}"));
    // A copy of her exact file is refused.
    let (s, v) = share(&t, &b, &pack(A, "Two", "Game", 4, 1)).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::CONFLICT, Some("already_shared"))
    );
    assert_eq!(v["existing"]["id"], format!("alice/{A}"));
    assert_eq!(v["existing"]["kind"], "kids_pack");

    let path = format!("/v1/kids-packs/alice/{A}");
    let (s, _) = t.call("DELETE", &path, Some(&b), vec![]).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    t.advance(1);
    let (s, _) = t.call("DELETE", &path, Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = t.get_json(&path).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, _) = t.get_json(&format!("{path}/file")).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[allow(clippy::result_large_err)]
#[tokio::test]
async fn reports_takedown_and_strikes() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let file = pack(A, "Bad", "Game", 4, 1);
    let (_, v) = share(&t, &a, &file).await;
    let id = v["id"].as_str().unwrap().to_string();
    let path = format!("/v1/kids-packs/{id}/file");
    let (s, bytes) = t.call("GET", &path, None, vec![]).await;
    assert_eq!((s, bytes), (StatusCode::OK, file.clone().into_bytes()));

    let (s, _) = t
        .json(
            "POST",
            "/v1/reports",
            Some(&b),
            &json!({"kind": "kids_pack", "id": id, "reason": "offensive"}),
        )
        .await;
    assert_eq!(s, StatusCode::OK);
    let sha = community_proto::ids::song_id(file.as_bytes());
    assert!(t.state.file_path(&sha).exists());
    t.state
        .with_db(|c| {
            assert_eq!(admin::open_reports(c).unwrap()[0].kind, "kids_pack");
            admin::takedown(
                c,
                t.dir.path(),
                t.now(),
                ItemKind::KidsPack,
                &id,
                TakedownReason::Offensive,
                None,
                3,
            )
            .unwrap();
            assert!(admin::open_reports(c).unwrap().is_empty());
            Ok(())
        })
        .unwrap();
    assert!(!t.state.file_path(&sha).exists());
    let (s, _) = t.call("GET", &path, None, vec![]).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    for who in [&a, &b] {
        let (s, v) = share(&t, who, &file).await;
        assert_eq!(
            (s, v["code"].as_str()),
            (StatusCode::FORBIDDEN, Some("struck"))
        );
    }
    // The taken-down id cannot come back with other bytes.
    let (s, _) = share(&t, &a, &pack(A, "Better", "Game", 4, 1)).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
}
