#![allow(clippy::result_large_err)] // `ApiFail`, as in the server itself
mod common;
use axum::http::StatusCode;
use common::*;
use community_proto::api::ItemKind;
use community_proto::auth::Identity;
use community_server::admin::{self, TakedownReason};
use light_plugins::{Body, LightPlugin, Template};
use serde_json::{Value, json};

fn plugin(id: &str, name: &str, keyboard: &str, body: Body) -> Vec<u8> {
    LightPlugin {
        format: 1,
        id: id.into(),
        name: name.into(),
        keyboard: keyboard.into(),
        body,
        rules: light_plugins::default_rules(),
    }
    .to_text()
    .into_bytes()
}

fn blocks(id: &str) -> Vec<u8> {
    plugin(
        id,
        "My keys",
        "Lumina 61",
        Body::Blocks(Template::SeveralColours.blocks()),
    )
}

fn code(source: &str) -> Vec<u8> {
    plugin(
        "scripted",
        "Scripted",
        "Lumina 61",
        Body::Code {
            source: source.into(),
            blocks: None,
        },
    )
}

const GOOD_CODE: &str =
    "fn light(key, colour) { send([144, key, 127]); } fn dark(key) { send([128, key, 0]); }";

/// What the sender claims; the server must take these from the file instead.
fn claim(rights: bool) -> Value {
    json!({"title": "Lie", "subtitle": "Other board", "difficulty": 5, "tags": ["official"],
           "rights_confirmed": rights})
}

async fn share(t: &TestApp, id: &Identity, file: &[u8]) -> (StatusCode, Value) {
    t.share("light-plugins", id, &claim(true), file).await
}

#[tokio::test]
async fn title_subtitle_and_tags_come_from_the_file() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, v) = share(&t, &a, &blocks("my-keys")).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["kind"], "light_plugin");
    assert_eq!(v["id"], "alice/my-keys");
    assert_eq!(v["title"], "My keys");
    assert_eq!(v["subtitle"], "Lumina 61");
    assert_eq!(v["tags"], json!(["blocks"]));
    assert_eq!(v["difficulty"], 1);

    // Even a title the other kinds would refuse is simply ignored.
    let meta = json!({"title": "", "subtitle": "x".repeat(500), "difficulty": 0,
                      "tags": vec!["t"; 40], "rights_confirmed": true});
    let (s, v) = t.share("light-plugins", &a, &meta, &code(GOOD_CODE)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["tags"], json!(["code"]));
    assert_eq!(v["title"], "Scripted");

    let (_, v) = t.get_json("/v1/light-plugins/Alice/my-keys").await;
    assert_eq!(v["title"], "My keys");
    let (s, body) = t
        .call("GET", "/v1/light-plugins/alice/my-keys/file", None, vec![])
        .await;
    assert_eq!((s, body), (StatusCode::OK, blocks("my-keys")));
    let (_, v) = t.get_json("/v1/light-plugins/alice/my-keys").await;
    assert_eq!(v["downloads"], 1);

    // Search by keyboard name; the other lists are untouched.
    let (_, v) = t.get_json("/v1/light-plugins?q=lumina").await;
    assert_eq!(v["items"].as_array().unwrap().len(), 2);
    let (_, v) = t.get_json("/v1/light-plugins?q=official").await;
    assert!(v["items"].as_array().unwrap().is_empty());
    for path in ["/v1/songs", "/v1/courses"] {
        let (_, v) = t.get_json(path).await;
        assert!(v["items"].as_array().unwrap().is_empty());
    }
}

#[tokio::test]
async fn bad_files_are_refused() {
    let t = test_app();
    let a = t.account("alice").await;
    let (s, v) = t
        .share("light-plugins", &a, &claim(false), &blocks("x"))
        .await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::BAD_REQUEST, Some("rights_required"))
    );
    for file in [
        b"not a plug-in".to_vec(),
        vec![0xff, 0xfe],
        plugin("../up", "N", "", Body::Blocks(Template::OneColour.blocks())),
        // A loop that never ends.
        code("fn light(key, colour) { loop {} } fn dark(key) {}"),
        code("fn light(key, colour) { send([1, 2]); } fn dark(key) {}"),
        code("fn dark(key) {}"),
    ] {
        let (s, v) = share(&t, &a, &file).await;
        assert_eq!(
            (s, v["code"].as_str()),
            (StatusCode::BAD_REQUEST, Some("invalid_file")),
            "{v}"
        );
    }
    let (_, v) = t.get_json("/v1/light-plugins").await;
    assert!(v["items"].as_array().unwrap().is_empty());

    let t = test_app_with(|c| c.limits.max_light_plugin_bytes = 10);
    let a = t.account("alice").await;
    let (s, v) = share(&t, &a, &blocks("x")).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::PAYLOAD_TOO_LARGE, Some("too_large"))
    );
}

#[tokio::test]
async fn owner_updates_and_deletes_others_cannot() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let (s, v) = share(&t, &a, &blocks("my-keys")).await;
    assert_eq!((s, v["version"].as_u64()), (StatusCode::CREATED, Some(1)));
    let newer = plugin(
        "my-keys",
        "My keys 2",
        "Lumina",
        Body::Blocks(Template::OneColour.blocks()),
    );
    let (s, v) = share(&t, &a, &newer).await;
    assert_eq!((s, v["version"].as_u64()), (StatusCode::OK, Some(2)), "{v}");
    assert_eq!(v["title"], "My keys 2");
    assert_eq!(v["subtitle"], "Lumina");

    // The same plug-in id is another item for another player.
    let (s, v) = share(&t, &b, &blocks("my-keys")).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
    assert_eq!(v["id"], "bob/my-keys");

    let path = "/v1/light-plugins/alice/my-keys";
    let (s, _) = t.call("DELETE", path, Some(&b), vec![]).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = t.call("DELETE", path, Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = t.get_json(path).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    t.state
        .with_db(|c| {
            c.execute("UPDATE items SET uploader_key = 'someone-else'", [])?;
            Ok(())
        })
        .unwrap();
    let (s, v) = share(&t, &a, &newer).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("not_owner"))
    );
}

#[tokio::test]
async fn uploads_are_limited_per_day() {
    let t = test_app_with(|c| c.limits.uploads_per_key_per_day = 1);
    let a = t.account("alice").await;
    let (s, _) = share(&t, &a, &blocks("one")).await;
    assert_eq!(s, StatusCode::CREATED);
    let (s, v) = share(&t, &a, &blocks("two")).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))
    );
}

#[tokio::test]
async fn the_daily_limit_comes_before_the_file_is_read() {
    let t = test_app_with(|c| c.limits.uploads_per_key_per_day = 1);
    let a = t.account("alice").await;
    assert_eq!(share(&t, &a, &blocks("one")).await.0, StatusCode::CREATED);
    let (s, v) = share(&t, &a, b"not a plug-in").await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))
    );
}

#[tokio::test]
async fn only_two_plug_ins_are_checked_at_a_time() {
    let t = test_app();
    let a = t.account("alice").await;
    let busy = t.state.plugin_checks().acquire_many_owned(2).await.unwrap();
    let file = blocks("one");
    let upload = share(&t, &a, &file);
    tokio::pin!(upload);
    let wait = std::time::Duration::from_millis(300);
    assert!(tokio::time::timeout(wait, &mut upload).await.is_err());
    drop(busy);
    assert_eq!(upload.await.0, StatusCode::CREATED);
}

#[tokio::test]
async fn report_hide_and_takedown() {
    let t = test_app();
    let a = t.account("alice").await;
    share(&t, &a, &blocks("my-keys")).await;
    let rep = json!({"kind": "light_plugin", "id": "alice/my-keys", "reason": "broken"});
    let (s, _) = t.json("POST", "/v1/reports", Some(&a), &rep).await;
    assert_eq!(s, StatusCode::OK);
    let open = t.state.with_db(|c| Ok(admin::open_reports(c)?)).unwrap();
    assert_eq!(open[0].kind, "light_plugin");

    let hide = |hidden| {
        t.state
            .with_db(|c| {
                Ok(admin::set_hidden(
                    c,
                    ItemKind::LightPlugin,
                    "alice/my-keys",
                    hidden,
                ))
            })
            .unwrap()
            .unwrap()
    };
    hide(true);
    let (s, _) = t.get_json("/v1/light-plugins/alice/my-keys").await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, v) = share(&t, &a, &blocks("my-keys")).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("struck"))
    );
    hide(false);

    t.state
        .with_db(|c| {
            Ok(admin::takedown(
                c,
                t.dir.path(),
                t.now(),
                ItemKind::LightPlugin,
                "alice/my-keys",
                TakedownReason::Offensive,
                None,
                3,
            ))
        })
        .unwrap()
        .unwrap();
    let (s, _) = t
        .call("GET", "/v1/light-plugins/alice/my-keys/file", None, vec![])
        .await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    // The same file cannot come back, under any account.
    let b = t.account("bob").await;
    let (s, v) = share(&t, &b, &blocks("my-keys")).await;
    assert_eq!(
        (s, v["code"].as_str()),
        (StatusCode::FORBIDDEN, Some("struck"))
    );
}
