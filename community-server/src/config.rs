//! Server configuration: TOML file plus environment overrides.

use serde::Deserialize;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Limits {
    pub max_midi_bytes: usize,
    pub max_course_bytes: usize,
    pub max_light_plugin_bytes: usize,
    pub max_title_chars: usize,
    pub max_tags: usize,
    pub max_tag_chars: usize,
    pub uploads_per_key_per_day: u32,
    pub requests_per_key_per_min: u32,
    /// Requests of one address, signed or not; the payment webhook is not counted.
    pub requests_per_ip_per_min: u32,
    pub accounts_per_ip_per_day: u32,
    pub reports_per_key_per_day: u32,
    /// Copyright takedowns of one uploader that block further uploads.
    pub copyright_strikes_to_block: u32,
    /// Body limit of `POST /v1/transcriptions` only.
    pub max_upload_body: usize,
    /// Time a request body may take to arrive.
    pub body_timeout_secs: u64,
    /// The same for `POST /v1/transcriptions`.
    pub upload_body_timeout_secs: u64,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            max_midi_bytes: 2 * 1024 * 1024,
            max_course_bytes: 256 * 1024,
            max_light_plugin_bytes: light_plugins::MAX_FILE_BYTES,
            max_title_chars: 80,
            max_tags: 8,
            max_tag_chars: 24,
            uploads_per_key_per_day: 20,
            requests_per_key_per_min: 60,
            requests_per_ip_per_min: 600,
            accounts_per_ip_per_day: 5,
            reports_per_key_per_day: 20,
            copyright_strikes_to_block: 3,
            max_upload_body: 21 * 1024 * 1024,
            body_timeout_secs: 30,
            upload_body_timeout_secs: 400,
        }
    }
}

impl Limits {
    /// Largest request body the server reads (file plus multipart overhead).
    pub fn max_body(&self) -> usize {
        self.max_midi_bytes
            .max(self.max_course_bytes)
            .max(self.max_light_plugin_bytes)
            + 64 * 1024
    }
}

/// The personal space.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct SpaceConfig {
    /// Songs outside the catalogue that every account may keep.
    pub free_places: u32,
    /// Places added by one purchase.
    pub pack_places: u32,
    /// Credits (minutes) one place costs.
    pub place_cost_minutes: u32,
}

impl Default for SpaceConfig {
    fn default() -> Self {
        SpaceConfig {
            free_places: 20,
            pack_places: 10,
            place_cost_minutes: 1,
        }
    }
}

/// A secret that never prints: its `Debug` is redacted.
#[derive(Clone, PartialEq, Eq)]
pub struct Secret(pub String);

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PaddleEnv {
    #[default]
    Sandbox,
    Live,
}

impl PaddleEnv {
    pub fn api_base(self) -> &'static str {
        match self {
            PaddleEnv::Sandbox => "https://sandbox-api.paddle.com",
            PaddleEnv::Live => "https://api.paddle.com",
        }
    }
}

/// A minute pack sold through Paddle.
#[derive(Debug, Clone, Deserialize)]
pub struct PackConfig {
    pub id: String,
    pub minutes: u32,
    pub paddle_price_id: String,
    pub price_label: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct Config {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub admin_keys: Vec<String>,
    pub takedown_contact: Option<String>,
    /// The folder `cargo web --build` writes (`target/web`): the server then serves the
    /// browser version of the game on its own address.
    pub web_root: Option<PathBuf>,
    /// Header that carries the client address behind a reverse proxy
    /// (for example `x-forwarded-for`). Only its salted hash is ever used.
    pub real_ip_header: Option<String>,
    pub limits: Limits,
    pub space: SpaceConfig,
    /// Free minutes granted once per account at its first `GET /v1/credits`.
    pub free_minutes: u32,
    pub paddle_env: PaddleEnv,
    pub packs: Vec<PackConfig>,
    /// The `.rten` transcription model and its expected sha256 (hex). Without a matching
    /// file, transcription is unavailable and the rest of the server runs normally.
    pub model_path: Option<PathBuf>,
    pub model_sha256: Option<String>,
    pub transcribe_workers: usize,
    /// Jobs that may wait; more get `busy`.
    pub queue_max: usize,
    /// From `PADDLE_API_KEY` only; never read from the file.
    #[serde(skip)]
    pub paddle_api_key: Option<Secret>,
    /// From `PADDLE_WEBHOOK_SECRET` only; never read from the file.
    #[serde(skip)]
    pub paddle_webhook_secret: Option<Secret>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            bind: "127.0.0.1:8080".parse().expect("valid default address"),
            data_dir: PathBuf::from("data"),
            admin_keys: Vec::new(),
            takedown_contact: None,
            web_root: None,
            real_ip_header: None,
            limits: Limits::default(),
            space: SpaceConfig::default(),
            free_minutes: 3,
            paddle_env: PaddleEnv::default(),
            packs: Vec::new(),
            model_path: None,
            model_sha256: None,
            transcribe_workers: 1,
            queue_max: 20,
            paddle_api_key: None,
            paddle_webhook_secret: None,
        }
    }
}

fn env_secret(name: &str) -> Option<Secret> {
    std::env::var(name)
        .ok()
        .filter(|v| !v.is_empty())
        .map(Secret)
}

impl Config {
    /// Load the TOML file if it exists (a missing default file is fine), then apply env overrides.
    pub fn load(path: &Path) -> Result<Config, String> {
        let mut cfg = match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Config::default(),
            Err(e) => return Err(format!("{}: {e}", path.display())),
        };
        if let Ok(v) = std::env::var("COMMUNITY_BIND") {
            cfg.bind = v.parse().map_err(|e| format!("COMMUNITY_BIND: {e}"))?;
        }
        if let Ok(v) = std::env::var("COMMUNITY_DATA_DIR") {
            cfg.data_dir = PathBuf::from(v);
        }
        if let Ok(v) = std::env::var("COMMUNITY_TAKEDOWN_CONTACT") {
            cfg.takedown_contact = Some(v);
        }
        if let Ok(v) = std::env::var("COMMUNITY_WEB_ROOT") {
            // Empty switches it off.
            cfg.web_root = (!v.is_empty()).then(|| PathBuf::from(v));
        }
        cfg.paddle_api_key = env_secret("PADDLE_API_KEY");
        cfg.paddle_webhook_secret = env_secret("PADDLE_WEBHOOK_SECRET");
        Ok(cfg)
    }

    pub fn files_dir(&self) -> PathBuf {
        self.data_dir.join("files")
    }

    pub fn audio_dir(&self) -> PathBuf {
        self.data_dir.join("audio")
    }

    pub fn db_path(&self) -> PathBuf {
        self.data_dir.join("community.db")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reachable from outside only when the operator says so.
    #[test]
    fn listens_on_this_computer_by_default() {
        assert_eq!(Config::default().bind.to_string(), "127.0.0.1:8080");
    }

    /// Longer than the game allows itself to send the largest upload (about 366 s).
    #[test]
    fn an_upload_has_longer_than_the_game_waits() {
        assert_eq!(Limits::default().upload_body_timeout_secs, 400);
        let example: Config = toml::from_str(include_str!("../community.example.toml")).unwrap();
        assert_eq!(example.limits.upload_body_timeout_secs, 400);
    }

    #[test]
    fn parses_partial_toml() {
        let c: Config = toml::from_str("bind = \"127.0.0.1:9\"\n[limits]\nmax_tags = 3\n").unwrap();
        assert_eq!(c.bind.port(), 9);
        assert_eq!(c.limits.max_tags, 3);
        assert_eq!(c.limits.max_tag_chars, 24);
        assert_eq!(c.free_minutes, 3);
    }

    #[test]
    fn parses_packs_and_never_prints_secrets() {
        let mut c: Config = toml::from_str(
            "paddle_env = \"live\"\n[[packs]]\nid = \"p1\"\nminutes = 30\npaddle_price_id = \"pri_1\"\nprice_label = \"5 EUR\"\n",
        )
        .unwrap();
        assert_eq!(c.paddle_env, PaddleEnv::Live);
        assert_eq!(c.packs[0].minutes, 30);
        c.paddle_api_key = Some(Secret("sekrit".into()));
        assert!(!format!("{c:?}").contains("sekrit"));
    }
}
