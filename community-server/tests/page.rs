//! The browser version of the game, served beside the API.

mod common;

use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use common::*;
use http_body_util::BodyExt;
use tower::ServiceExt;

fn write_page(dir: &std::path::Path) {
    std::fs::create_dir_all(dir.join("app-1/snippets")).unwrap();
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    for (name, data) in [
        ("index.html", "the page"),
        ("index.html.gz", "packed page"),
        ("app-1/game.wasm", "wasm"),
        ("app-1/snippets/idb.js", "js"),
        ("assets/bank-2.sf2", "bank"),
        (".secret", "secret"),
    ] {
        std::fs::write(dir.join(name), data).unwrap();
    }
}

fn with_page(per_minute: u32) -> (TestApp, tempfile::TempDir) {
    let page = tempfile::tempdir().unwrap();
    let root = page.path().join("web");
    write_page(&root);
    std::fs::write(page.path().join("outside"), "outside").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(page.path().join("outside"), root.join("link")).unwrap();
    let app = test_app_with(|c| {
        c.web_root = Some(root);
        c.limits.requests_per_ip_per_min = per_minute;
    });
    (app, page)
}

async fn ask(
    app: &TestApp,
    method: Method,
    path: &str,
    accept: &str,
) -> (StatusCode, HeaderMap, Vec<u8>) {
    let request = Request::builder()
        .method(method)
        .uri(path)
        .header("accept-encoding", accept)
        .body(Body::empty())
        .unwrap();
    let response = app.router.clone().oneshot(request).await.unwrap();
    let (parts, body) = response.into_parts();
    let body = body.collect().await.unwrap().to_bytes().to_vec();
    (parts.status, parts.headers, body)
}

async fn get(app: &TestApp, path: &str) -> (StatusCode, HeaderMap, Vec<u8>) {
    ask(app, Method::GET, path, "").await
}

#[tokio::test]
async fn the_page_and_its_files_with_their_headers() {
    let (app, _page) = with_page(600);
    let (status, headers, body) = get(&app, "/").await;
    assert_eq!(
        (status, body.as_slice()),
        (StatusCode::OK, &b"the page"[..])
    );
    assert_eq!(headers["content-type"], "text/html; charset=utf-8");
    assert_eq!(headers["cache-control"], "no-cache");
    assert_eq!(headers["vary"], "Accept-Encoding");
    assert!(headers.get("content-encoding").is_none());
    let csp = headers["content-security-policy"].to_str().unwrap();
    for part in [
        "default-src 'none'",
        "script-src 'self' 'wasm-unsafe-eval'",
        "connect-src 'self'",
        "frame-ancestors 'none'",
    ] {
        assert!(csp.contains(part), "{csp}");
    }
    assert_eq!(headers["x-content-type-options"], "nosniff");
    assert_eq!(headers["referrer-policy"], "no-referrer");
    assert_eq!(
        headers["permissions-policy"],
        "midi=(self), microphone=(self)"
    );
    assert!(headers.get("access-control-allow-origin").is_none());

    let (_, headers, body) = ask(&app, Method::GET, "/?v=1", "br, gzip;q=0.8").await;
    assert_eq!(headers["content-encoding"], "gzip");
    assert_eq!(body, b"packed page");
    let (_, headers, _) = ask(&app, Method::GET, "/", "gzip;q=0").await;
    assert!(headers.get("content-encoding").is_none());

    for (path, kind) in [
        ("/app-1/game.wasm", "application/wasm"),
        ("/app-1/snippets/idb.js", "text/javascript; charset=utf-8"),
        ("/assets/bank-2.sf2", "application/octet-stream"),
    ] {
        let (status, headers, _) = get(&app, path).await;
        assert_eq!(status, StatusCode::OK, "{path}");
        assert_eq!(headers["content-type"], kind);
        assert_eq!(
            headers["cache-control"],
            "public, max-age=31536000, immutable"
        );
    }
}

#[tokio::test]
async fn head_has_the_headers_and_no_body_and_nothing_can_be_sent() {
    let (app, _page) = with_page(600);
    let (status, headers, body) = ask(&app, Method::HEAD, "/", "").await;
    assert_eq!((status, body.len()), (StatusCode::OK, 0));
    assert_eq!(headers["content-length"], "8");
    let (status, headers, _) = ask(&app, Method::POST, "/", "").await;
    assert_eq!(status, StatusCode::METHOD_NOT_ALLOWED);
    assert_eq!(headers["allow"], "GET, HEAD");
}

#[tokio::test]
async fn only_the_files_of_the_page_can_be_named() {
    let (app, _page) = with_page(600);
    for path in [
        "/.secret",
        "/link",
        "/index.html.gz",
        "/../outside",
        "/%2e%2e/outside",
        "/app-1/../../outside",
        "//etc/passwd",
        "/app-1",
        "/nothing",
    ] {
        let (status, _, body) = get(&app, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        assert!(body.is_empty(), "{path}");
    }
}

#[tokio::test]
async fn the_api_stays_itself() {
    let (app, _page) = with_page(600);
    let (status, _, body) = get(&app, "/v1/info").await;
    assert_eq!(status, StatusCode::OK);
    let info: community_proto::api::ServerInfo = serde_json::from_slice(&body).unwrap();
    assert_eq!(info.software, community_proto::api::SOFTWARE);
    for path in ["/v1", "/v1/nothing"] {
        let (status, _, body) = get(&app, path).await;
        assert_eq!(status, StatusCode::NOT_FOUND, "{path}");
        let error: community_proto::api::ApiError = serde_json::from_slice(&body).unwrap();
        assert_eq!(error.code, community_proto::api::ApiErrorCode::NotFound);
    }
}

#[tokio::test]
async fn loading_the_page_does_not_use_up_the_requests_of_an_address() {
    let (app, _page) = with_page(2);
    for _ in 0..10 {
        assert_eq!(get(&app, "/app-1/game.wasm").await.0, StatusCode::OK);
    }
    assert_eq!(get(&app, "/v1/info").await.0, StatusCode::OK);
    assert_eq!(get(&app, "/v1/nothing").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/v1/info").await.0, StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(get(&app, "/").await.0, StatusCode::OK);
}

#[tokio::test]
async fn without_web_root_there_is_no_page() {
    let app = test_app_with(|c| c.limits.requests_per_ip_per_min = 1);
    assert_eq!(get(&app, "/").await.0, StatusCode::NOT_FOUND);
    assert_eq!(get(&app, "/").await.0, StatusCode::TOO_MANY_REQUESTS);
}

#[test]
fn a_web_root_without_a_page_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    assert!(community_server::page::Page::load(dir.path()).is_err());
    assert!(community_server::page::Page::load(&dir.path().join("none")).is_err());
}
