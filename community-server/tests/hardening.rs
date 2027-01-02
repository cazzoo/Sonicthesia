//! Hostile requests, stopping the server and what stays on disk.

#![allow(clippy::result_large_err)] // `ApiFail`, as in the server itself

mod common;
use axum::body::{Body, Bytes};
use axum::extract::ConnectInfo;
use axum::http::{Request, StatusCode};
use common::*;
use community_proto::auth::Identity;
use serde_json::{Value, json};
use std::net::SocketAddr;
use std::time::Duration;
use tower::ServiceExt;

fn json_of(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap_or(Value::Null)
}

/// A signed request whose body never arrives.
async fn stalled(t: &TestApp, path: &str, id: &Identity) -> (StatusCode, Value) {
    let h = id.sign_request("POST", path, t.now(), b"");
    let body = Body::from_stream(futures_util::stream::pending::<Result<Bytes, std::io::Error>>());
    let mut req = Request::builder()
        .method("POST")
        .uri(path)
        .header("x-key", h.key)
        .header("x-time", h.time.to_string())
        .header("x-sig", h.sig)
        .body(body)
        .unwrap();
    req.extensions_mut()
        .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 1234))));
    let answer = tokio::time::timeout(Duration::from_secs(10), t.router.clone().oneshot(req))
        .await
        .expect("the server waits for the body for ever")
        .unwrap();
    let status = answer.status();
    let bytes = axum::body::to_bytes(answer.into_body(), 1 << 20)
        .await
        .unwrap();
    (status, json_of(&bytes))
}

#[tokio::test]
async fn a_body_that_does_not_arrive_is_given_up() {
    let t = test_app_with(|c| {
        c.limits.body_timeout_secs = 1;
        c.limits.upload_body_timeout_secs = 2;
    });
    let a = t.account("alice").await;
    for (path, code) in [
        ("/v1/songs", "rate_limited"),
        ("/v1/sync", "rate_limited"),
        ("/v1/transcriptions", "busy"),
    ] {
        let (s, v) = stalled(&t, path, &a).await;
        assert_eq!(s, StatusCode::REQUEST_TIMEOUT, "{path} {v}");
        assert_eq!(v["code"], code, "{path}");
    }
}

#[tokio::test]
async fn only_a_few_large_bodies_are_held_at_once() {
    let t = test_app();
    let a = t.account("alice").await;
    let audio = t.state.audio_bodies().acquire_many_owned(8).await.unwrap();
    // Audio uploads do not use up the places of syncs.
    let body = json!({"since": 0, "epoch": null, "push": []});
    let (s, v) = t.json("POST", "/v1/sync", Some(&a), &body).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    let sync = t.state.sync_bodies().acquire_many_owned(32).await.unwrap();
    let (s, v) = t.json("POST", "/v1/sync", Some(&a), &json!({})).await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS, "{v}");
    assert_eq!(v["code"], "rate_limited");
    let (s, v) = t
        .call("POST", "/v1/transcriptions", Some(&a), vec![1])
        .await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(json_of(&v)["code"], "busy");
    drop((audio, sync));
    t.advance(1);
    let (s, v) = t.json("POST", "/v1/sync", Some(&a), &body).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert_eq!(t.state.audio_bodies().available_permits(), 8);
    assert_eq!(t.state.sync_bodies().available_permits(), 32);
}

/// Knowing a public key is enough to start a large body, so one address gets only a few.
#[tokio::test]
async fn one_address_holds_only_a_few_large_bodies() {
    let t = test_app();
    let a = t.account("alice").await;
    let start = |path: &'static str| {
        let h = a.sign_request("POST", path, t.now(), b"");
        let body =
            Body::from_stream(futures_util::stream::pending::<Result<Bytes, std::io::Error>>());
        let mut req = Request::builder()
            .method("POST")
            .uri(path)
            .header("x-key", h.key)
            .header("x-time", h.time.to_string())
            .header("x-sig", h.sig)
            .body(body)
            .unwrap();
        req.extensions_mut()
            .insert(ConnectInfo(SocketAddr::from(([10, 0, 0, 1], 1234))));
        tokio::spawn(t.router.clone().oneshot(req))
    };
    for (path, most, busy) in [
        ("/v1/transcriptions", 2, "busy"),
        ("/v1/sync", 4, "rate_limited"),
    ] {
        let held: Vec<_> = (0..most).map(|_| start(path)).collect();
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert!(held.iter().all(|r| !r.is_finished()), "{path}");

        t.advance(1);
        let body = json!({"since": 0, "epoch": null, "push": []});
        let body = serde_json::to_vec(&body).unwrap();
        let (_, v) = t.call("POST", path, Some(&a), body.clone()).await;
        assert_eq!(json_of(&v)["code"], busy, "{path}");
        // Another address is not held up.
        let h = a.sign_request("POST", path, t.now(), &body);
        let extra = [
            ("x-key", h.key),
            ("x-time", h.time.to_string()),
            ("x-sig", h.sig),
        ];
        let extra: Vec<(&str, &str)> = extra.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let (_, v) = t
            .raw_h(
                "POST",
                path,
                None,
                None,
                None,
                body.clone(),
                [10, 0, 0, 2],
                &extra,
            )
            .await;
        assert_ne!(json_of(&v)["code"], busy, "{path}");

        // Requests given up by the caller free their places.
        for r in held {
            r.abort();
            let _ = r.await;
        }
        t.advance(1);
        let (_, v) = t.call("POST", path, Some(&a), body).await;
        assert_ne!(json_of(&v)["code"], busy, "{path}");
    }
}

/// A key without an account is turned away before its large body is kept: it takes no slot.
/// Only the holder of the key learns why.
#[tokio::test]
async fn a_large_body_needs_a_live_account() {
    let t = test_app();
    let nobody = Identity::generate();
    let _audio = t.state.audio_bodies().acquire_many_owned(8).await.unwrap();
    let _sync = t.state.sync_bodies().acquire_many_owned(32).await.unwrap();
    for path in ["/v1/sync", "/v1/transcriptions"] {
        t.advance(1);
        let (s, v) = t.call("POST", path, Some(&nobody), vec![7; 100]).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{path}");
        assert_eq!(json_of(&v)["code"], "not_found", "{path}");

        // Someone who only knows the public key.
        let other = Identity::generate();
        let h = other.sign_request("POST", path, t.now(), b"x");
        let extra = [
            ("x-key", nobody.public_hex()),
            ("x-time", h.time.to_string()),
            ("x-sig", h.sig),
        ];
        let extra: Vec<(&str, &str)> = extra.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let (s, v) = t
            .raw_h(
                "POST",
                path,
                None,
                None,
                None,
                b"x".to_vec(),
                [10, 0, 0, 1],
                &extra,
            )
            .await;
        assert_eq!(s, StatusCode::UNAUTHORIZED, "{path}");
        assert_eq!(json_of(&v)["code"], "bad_signature", "{path}");
    }
}

#[tokio::test]
async fn one_address_has_a_limit_on_every_route() {
    let t = test_app_with(|c| c.limits.requests_per_ip_per_min = 3);
    for _ in 0..3 {
        let (s, _) = t.call("GET", "/v1/info", None, vec![]).await;
        assert_eq!(s, StatusCode::OK);
    }
    let (s, v) = t.call("GET", "/v1/info", None, vec![]).await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(json_of(&v)["code"], "rate_limited");
    // Before the signature is looked at.
    let extra = [("x-key", "junk")];
    let (s, _) = t
        .raw_h(
            "POST",
            "/v1/scores",
            None,
            None,
            None,
            vec![],
            [10, 0, 0, 1],
            &extra,
        )
        .await;
    assert_eq!(s, StatusCode::TOO_MANY_REQUESTS);
    // The payment provider is not counted.
    let (s, _) = t.call("POST", "/v1/paddle/webhook", None, vec![]).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    let (s, _) = t
        .raw("GET", "/v1/info", None, None, None, vec![], [10, 0, 0, 9])
        .await;
    assert_eq!(s, StatusCode::OK);
    t.advance(60);
    let (s, _) = t.call("GET", "/v1/info", None, vec![]).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn the_address_is_the_last_entry_of_the_last_header_line() {
    let t = test_app_with(|c| {
        c.limits.requests_per_ip_per_min = 1;
        c.real_ip_header = Some("x-forwarded-for".into());
    });
    let get = async |lines: &[&str]| {
        let extra: Vec<(&str, &str)> = lines.iter().map(|v| ("x-forwarded-for", *v)).collect();
        t.raw_h(
            "GET",
            "/v1/info",
            None,
            None,
            None,
            vec![],
            [10, 0, 0, 1],
            &extra,
        )
        .await
        .0
    };
    assert_eq!(get(&["1.1.1.1", "2.2.2.2"]).await, StatusCode::OK);
    assert_eq!(
        get(&["9.9.9.9", "2.2.2.2"]).await,
        StatusCode::TOO_MANY_REQUESTS
    );
    assert_eq!(get(&["1.1.1.1"]).await, StatusCode::OK);
}

/// Holds the database from another thread until the sender is used or dropped.
fn hold_database(t: &TestApp) -> std::sync::mpsc::Sender<()> {
    let (release, released) = std::sync::mpsc::channel::<()>();
    let (holding, held) = std::sync::mpsc::channel();
    let state = t.state.clone();
    std::thread::spawn(move || {
        let _ = state.with_db(|_| {
            holding.send(()).unwrap();
            let _ = released.recv();
            Ok(())
        });
    });
    held.recv().unwrap();
    release
}

#[test]
fn waiting_for_the_database_does_not_stop_other_requests() {
    let runtime = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(1)
        .enable_all()
        .build()
        .unwrap();
    let t = test_app();
    let release = hold_database(&t);
    let router = t.router.clone();
    runtime.spawn(async move {
        let req = Request::builder()
            .uri("/v1/songs")
            .body(Body::empty())
            .unwrap();
        router.oneshot(req).await
    });
    std::thread::sleep(Duration::from_millis(200));
    let (done, was_done) = std::sync::mpsc::channel();
    runtime.spawn(async move { done.send(()) });
    let ran = was_done.recv_timeout(Duration::from_secs(5));
    release.send(()).unwrap();
    assert!(ran.is_ok(), "the only worker thread was blocked");
}

/// Threads that start together, several times over: the window between a check and a count
/// that are not one step is short.
#[test]
fn accounts_created_at_once_share_the_address_limit() {
    for round in 0..20 {
        let t = test_app_with(|c| c.limits.accounts_per_ip_per_day = 1);
        let start = std::sync::Barrier::new(8);
        let created = std::thread::scope(|scope| {
            let tasks: Vec<_> = (0..8)
                .map(|n| {
                    let (t, start) = (&t, &start);
                    scope.spawn(move || {
                        let runtime = tokio::runtime::Builder::new_current_thread()
                            .enable_all()
                            .build()
                            .unwrap();
                        let body = json!({"nickname": format!("player{n}")});
                        let id = Identity::generate();
                        start.wait();
                        runtime
                            .block_on(t.json("POST", "/v1/accounts", Some(&id), &body))
                            .0
                    })
                })
                .collect();
            tasks
                .into_iter()
                .map(|task| task.join().unwrap())
                .filter(|s| *s == StatusCode::OK)
                .count()
        });
        assert_eq!(created, 1, "round {round}");
    }
}

#[tokio::test]
async fn an_upload_under_way_holds_its_slot() {
    let t = std::sync::Arc::new(test_app_with(|c| c.limits.uploads_per_key_per_day = 1));
    let a = std::sync::Arc::new(t.account("alice").await);
    // A light plug-in check waits for one of these: the first upload stays under way.
    let busy = t.state.plugin_checks().acquire_many_owned(2).await.unwrap();
    let meta = json!({"title": "t", "subtitle": "", "difficulty": 1, "tags": [],
                      "rights_confirmed": true});
    let first = {
        let (t, a, meta) = (t.clone(), a.clone(), meta.clone());
        tokio::spawn(async move { t.share("light-plugins", &a, &meta, b"not a plug-in").await })
    };
    for _ in 0..100 {
        tokio::task::yield_now().await;
    }
    let second = tokio::time::timeout(
        Duration::from_secs(5),
        t.share("light-plugins", &a, &meta, b"another"),
    )
    .await
    .expect("the second upload was let through to wait as well");
    assert_eq!(second.0, StatusCode::TOO_MANY_REQUESTS, "{}", second.1);
    drop(busy);
    let (s, v) = first.await.unwrap();
    assert_eq!(s, StatusCode::BAD_REQUEST, "{v}");
    // The failed upload gave its slot back.
    let (s, v) = t.share("songs", &a, &meta, &midi(60)).await;
    assert_eq!(s, StatusCode::CREATED, "{v}");
}

fn has_file(t: &TestApp, file: &[u8]) -> bool {
    t.state
        .file_path(&community_proto::ids::song_id(file))
        .exists()
}

#[tokio::test]
async fn a_deleted_item_leaves_no_file_behind() {
    let t = test_app();
    let a = t.account("alice").await;
    let b = t.account("bob").await;
    let (kept, gone, with_account) = (midi(60), midi(61), midi(62));
    for f in [&kept, &gone, &with_account] {
        let (s, v) = t.share("songs", &a, &meta("t", true), f).await;
        assert_eq!(s, StatusCode::CREATED, "{v}");
    }
    let path = |f: &[u8]| format!("/v1/songs/{}", community_proto::ids::song_id(f));
    let space = format!("/v1/space/songs/{}", community_proto::ids::song_id(&kept));
    let pick = json!({"title": "t", "subtitle": ""});
    let (s, v) = t.json("PUT", &space, Some(&b), &pick).await;
    assert_eq!(s, StatusCode::OK, "{v}");

    for f in [&kept, &gone] {
        t.advance(1);
        let (s, _) = t.call("DELETE", &path(f), Some(&a), vec![]).await;
        assert_eq!(s, StatusCode::OK);
    }
    assert!(!has_file(&t, &gone));
    assert!(has_file(&t, &kept), "bob's space still holds it");
    assert!(has_file(&t, &with_account));

    t.advance(1);
    let (s, _) = t.call("DELETE", "/v1/accounts/me", Some(&a), vec![]).await;
    assert_eq!(s, StatusCode::OK);
    assert!(!has_file(&t, &with_account));
    assert!(has_file(&t, &kept));

    // Shared again, the file is back.
    let (s, v) = t.share("songs", &b, &meta("t", true), &gone).await;
    assert_eq!(s, StatusCode::OK, "{v}");
    assert!(has_file(&t, &gone));
}

#[tokio::test]
async fn open_requests_get_a_limited_time_when_the_server_stops() {
    use std::io::Write;
    let t = test_app();
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let (stop, stopped) = tokio::sync::oneshot::channel::<()>();
    let server = tokio::spawn(community_server::serve_until(
        listener,
        t.state.clone(),
        async move {
            let _ = stopped.await;
        },
        Duration::from_millis(300),
    ));
    // A request that never ends.
    let mut client = std::net::TcpStream::connect(addr).unwrap();
    client
        .write_all(
            b"POST /v1/scores HTTP/1.1\r\nHost: x\r\nContent-Length: 10\r\nx-key: a\r\n\
              x-sig: b\r\nx-time: 1800000000\r\n\r\n",
        )
        .unwrap();
    tokio::time::sleep(Duration::from_millis(100)).await;
    stop.send(()).unwrap();
    tokio::time::timeout(Duration::from_secs(5), server)
        .await
        .expect("the server did not stop")
        .unwrap()
        .unwrap();
}

#[cfg(unix)]
#[test]
fn sigterm_and_ctrl_c_stop_the_server_cleanly() {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    for signal in ["-TERM", "-INT"] {
        let dir = tempfile::tempdir().unwrap();
        let mut child = Command::new(env!("CARGO_BIN_EXE_community-server"))
            .env("COMMUNITY_BIND", "127.0.0.1:0")
            .env("COMMUNITY_DATA_DIR", dir.path())
            .env("RUST_LOG", "info")
            .current_dir(dir.path())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut log = BufReader::new(child.stderr.take().unwrap()).lines();
        assert!(
            log.by_ref()
                .any(|l| l.unwrap().contains("community server listening"))
        );
        let killed = Command::new("kill")
            .args([signal, &child.id().to_string()])
            .status()
            .unwrap();
        assert!(killed.success());
        let _rest: Vec<_> = log.collect();
        let status = child.wait().unwrap();
        assert!(status.success(), "{signal}: {status}");
    }
}
