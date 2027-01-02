//! Which community server the game talks to. It is not a setting:
//! - `--community-local` on the command line uses a server on this computer ([`LOCAL_URL`]), for
//!   development;
//! - otherwise the address built into the binary: release builds set
//!   `SONICTHESIA_COMMUNITY_URL=https://… cargo build --release`;
//! - a build without it has no community features.
//!
//! In a browser neither applies: the server is the one that served the page, when it is a
//! community server (see `use_page_origin`). The page may talk to no other.

use std::sync::OnceLock;

/// Address used with `--community-local` (the server's default bind port).
pub const LOCAL_URL: &str = "http://localhost:8080";
/// What the game shows when this build has no community server.
pub const UNAVAILABLE: &str = "Community isn't available in this build";
/// The same, said in a browser.
pub const NO_PAGE_SERVER: &str = "This page has no community server";

/// Command-line flag that selects [`LOCAL_URL`].
pub const LOCAL_FLAG: &str = "--community-local";

/// The server for these command-line arguments and this built-in address.
#[cfg_attr(target_arch = "wasm32", allow(dead_code))] // a browser has neither
pub fn resolve<S: AsRef<str>>(args: &[S], built_in: Option<&str>) -> Option<String> {
    if args.iter().any(|a| a.as_ref() == LOCAL_FLAG) {
        return Some(LOCAL_URL.to_string());
    }
    let url = built_in.map(str::trim).filter(|u| !u.is_empty())?;
    if !is_safe_url(url) {
        log::warn!("the built-in community address is not https: community features are off");
        return None;
    }
    Some(url.to_string())
}

/// `https` anywhere; plain `http` only to this computer.
pub fn is_safe_url(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    if url.starts_with("https://") {
        return true;
    }
    let Some(rest) = url.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    // Anything but a plain port after the name (user info, another domain) is refused.
    ["localhost", "127.0.0.1", "[::1]"].iter().any(|local| {
        host.strip_prefix(local).is_some_and(|port| {
            port.is_empty()
                || port
                    .strip_prefix(':')
                    .is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit()))
        })
    })
}

static URL: OnceLock<Option<String>> = OnceLock::new();

/// Takes the server that served the page at `origin` as the server, if it is a community
/// server. Call before the app starts: nothing asks again.
#[cfg(target_arch = "wasm32")]
pub async fn use_page_origin(origin: String) {
    use super::client::{Client, ClientError};
    use community_proto::api::{ApiErrorCode, SOFTWARE};

    if !is_safe_url(&origin) {
        return;
    }
    let found = match Client::new(origin.clone(), None).info().await {
        Ok(info) => info.software == SOFTWARE,
        // A community server that is asked too often just now.
        Err(ClientError::Api(e)) => e.code == ApiErrorCode::RateLimited,
        Err(_) => false,
    };
    let _ = URL.set(found.then_some(origin));
}

/// The server of this run (resolved once).
pub fn server_url() -> Option<&'static str> {
    // Nothing found, or never looked: there is no built-in address to fall back on.
    #[cfg(target_arch = "wasm32")]
    return URL.get().and_then(Option::as_deref);
    #[cfg(not(target_arch = "wasm32"))]
    URL.get_or_init(|| {
        let args: Vec<String> = std::env::args().collect();
        resolve(&args, option_env!("SONICTHESIA_COMMUNITY_URL"))
    })
    .as_deref()
}

/// True when this run uses the local development server.
pub fn is_local() -> bool {
    server_url() == Some(LOCAL_URL) && std::env::args().any(|a| a == LOCAL_FLAG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn local_flag_wins_over_built_in() {
        assert_eq!(
            resolve(&["game", LOCAL_FLAG], Some("https://c.example")).as_deref(),
            Some(LOCAL_URL)
        );
    }

    #[test]
    fn built_in_used_without_flag() {
        assert_eq!(
            resolve(&["game"], Some(" https://c.example ")).as_deref(),
            Some("https://c.example")
        );
    }

    #[test]
    fn a_built_in_address_without_https_is_no_server() {
        assert_eq!(resolve(&["game"], Some("http://c.example")), None);
        for url in [
            "http://c.example",
            "http://localhost.c.example",
            "http://127.0.0.1@c.example",
            "http://localhost:80@c.example",
            "http://192.168.1.2:8080",
            "ftp://localhost",
            "c.example",
        ] {
            assert!(!is_safe_url(url), "{url}");
        }
        for url in [
            "https://c.example",
            "HTTPS://c.example/api",
            LOCAL_URL,
            "http://127.0.0.1:1234/",
            "http://[::1]:8080",
            "http://localhost",
        ] {
            assert!(is_safe_url(url), "{url}");
        }
    }

    #[test]
    fn no_server_without_flag_or_built_in() {
        assert_eq!(resolve(&["game"], None), None);
        assert_eq!(resolve(&["game"], Some("  ")), None);
    }
}
