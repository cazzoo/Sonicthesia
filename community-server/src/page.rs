//! The browser version of the game, served from `web_root` (the folder `cargo web --build`
//! writes) on the same origin as the API, so that no other site is ever let in (no CORS).
//!
//! The files are read once, at start: a request can only name one of them, never a path of
//! this computer, and a rebuilt page is served after a restart.

use crate::AppState;
use crate::error::ApiFail;
use axum::body::{Body, Bytes};
use axum::extract::State;
use axum::http::header::{
    ACCEPT_ENCODING, ALLOW, CACHE_CONTROL, CONTENT_ENCODING, CONTENT_LENGTH, CONTENT_TYPE, VARY,
};
use axum::http::{HeaderName, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use community_proto::api::ApiErrorCode;
use std::collections::HashMap;
use std::path::Path;

/// The security headers of the page, one `Name: value` per line. `cargo web` sends the same.
const HEADERS: &str = include_str!("../../web/headers.txt");

struct File {
    plain: Bytes,
    /// The `.gz` the build put beside it.
    packed: Option<Bytes>,
}

pub struct Page {
    /// By the address without its first `/`.
    files: HashMap<String, File>,
}

/// Whether `path` belongs to the API, page or not.
pub(crate) fn is_api(path: &str) -> bool {
    path == "/v1" || path.starts_with("/v1/")
}

impl Page {
    pub fn load(root: &Path) -> Result<Page, String> {
        let mut found = HashMap::new();
        read_into(root, "", &mut found)?;
        let packed: Vec<String> = found
            .keys()
            .filter(|n| n.ends_with(".gz"))
            .cloned()
            .collect();
        let mut packed: HashMap<String, Bytes> = packed
            .into_iter()
            .filter_map(|n| {
                let data = found.remove(&n)?;
                Some((n.strip_suffix(".gz")?.to_string(), data))
            })
            .collect();
        let files: HashMap<String, File> = found
            .into_iter()
            .map(|(name, plain)| {
                let packed = packed.remove(&name);
                (name, File { plain, packed })
            })
            .collect();
        if !files.contains_key("index.html") {
            return Err(format!(
                "web_root {}: no index.html (build the page with `cargo web --build`)",
                root.display()
            ));
        }
        Ok(Page { files })
    }
}

/// Every plain file under `dir` with a plain name: no dot files and no links.
fn read_into(dir: &Path, prefix: &str, out: &mut HashMap<String, Bytes>) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("web_root {}: {e}", dir.display());
    for entry in std::fs::read_dir(dir).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let kind = entry.file_type().map_err(failed)?;
        let address = format!("{prefix}{name}");
        if kind.is_dir() {
            read_into(&entry.path(), &format!("{address}/"), out)?;
        } else if kind.is_file() {
            let data = std::fs::read(entry.path()).map_err(failed)?;
            out.insert(address, data.into());
        }
    }
    Ok(())
}

fn content_type(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "ico" => "image/x-icon",
        "png" => "image/png",
        "webmanifest" => "application/manifest+json",
        "ron" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn takes_gzip(accept: &str) -> bool {
    accept.split(',').any(|part| {
        let mut words = part.split(';').map(str::trim);
        words.next() == Some("gzip")
            && !words.any(|w| matches!(w, "q=0" | "q=0.0" | "q=0.00" | "q=0.000"))
    })
}

fn secured(mut response: Response) -> Response {
    for line in HEADERS.lines() {
        if let Some((name, value)) = line.split_once(": ")
            && let Ok(name) = name.parse::<HeaderName>()
            && let Ok(value) = HeaderValue::from_str(value)
        {
            response.headers_mut().insert(name, value);
        }
    }
    response
}

fn empty(status: StatusCode) -> Response {
    secured(status.into_response())
}

/// Every request that no route of the API takes.
pub(crate) async fn serve(State(state): State<AppState>, request: Request<Body>) -> Response {
    let path = request.uri().path();
    if is_api(path) {
        return ApiFail::new(ApiErrorCode::NotFound, "no such route").into_response();
    }
    let Some(page) = &state.page else {
        return StatusCode::NOT_FOUND.into_response();
    };
    if !matches!(*request.method(), Method::GET | Method::HEAD) {
        let mut response = empty(StatusCode::METHOD_NOT_ALLOWED);
        response
            .headers_mut()
            .insert(ALLOW, HeaderValue::from_static("GET, HEAD"));
        return response;
    }
    let name = match path.strip_prefix('/') {
        Some("") => "index.html",
        Some(name) => name,
        None => return empty(StatusCode::NOT_FOUND),
    };
    let Some(file) = page.files.get(name) else {
        return empty(StatusCode::NOT_FOUND);
    };
    let gzip = request
        .headers()
        .get(ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(takes_gzip);
    let packed = file.packed.as_ref().filter(|_| gzip);
    let data = packed.unwrap_or(&file.plain).clone();
    // These names hold a hash of their content; anything else is asked for again.
    let cache = if name.starts_with("app-") || name.starts_with("assets/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let length = data.len();
    let body = if request.method() == Method::HEAD {
        Body::empty()
    } else {
        Body::from(data)
    };
    let mut response = Response::new(body);
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type(name)));
    headers.insert(CONTENT_LENGTH, HeaderValue::from(length));
    headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache));
    if file.packed.is_some() {
        headers.insert(VARY, HeaderValue::from_static("Accept-Encoding"));
    }
    if packed.is_some() {
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static("gzip"));
    }
    secured(response)
}
