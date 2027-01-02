//! HTTP client for the community server, over [`platform::http`]. Always called from the
//! worker: natively a thread where no call pends, in a browser a task of the page's one thread.

use super::server_url::is_safe_url;
use community_proto::api::{
    Account, ApiError, ApiErrorCode, Board, CreateAccount, CreatedAccount, FeedItem, ItemKind,
    ItemSummary, ListPage, ListQuery, PlayerProfile, PlayerStats, PlayerSummary, Report, Scope,
    ScoreAck, ScoreSubmit, ServerInfo, ShareMeta, Sort,
};
use community_proto::auth::Identity;
use community_proto::credits::{Checkout, CheckoutReq, Credits, JobCreated, JobState};
use community_proto::space::{
    BuyPlaces, Device, DeviceName, LinkClaim, LinkCode, LinkRecover, NewRecoveryKey, SpaceInfo,
    SpaceSongMeta,
};
use community_proto::sync::{SyncRequest, SyncResponse};
use kids_pack::PackKind;
use platform::http::{self, Method};
use serde::de::DeserializeOwned;
use std::sync::atomic::Ordering;
use std::time::Duration;

pub const TIMEOUT: Duration = Duration::from_secs(10);
/// Bodies larger than this get the longer upload timeout.
const UPLOAD_SLOW_FROM: usize = 256 * 1024;
/// Time allowed to send a body: 30 s plus the size at 64 KiB/s (about 0.5 Mbit/s).
pub fn upload_timeout(len: usize) -> Duration {
    Duration::from_secs(30 + len as u64 / (64 * 1024))
}
const MAX_DOWNLOAD: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq)]
pub enum ClientError {
    /// No answer from the server (refused, DNS, timeout).
    Unreachable,
    Api(ApiError),
    BadResponse(String),
}

pub type ClientResult<T> = Result<T, ClientError>;

pub struct Client {
    base: String,
    identity: Option<Identity>,
    /// Last signing time: two identical requests must never share a signature (replay check).
    last_time: std::sync::atomic::AtomicI64,
}

fn now() -> i64 {
    platform::time::SystemTime::now()
        .duration_since(platform::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

fn kind_path(kind: ItemKind) -> &'static str {
    match kind {
        ItemKind::Song => "songs",
        ItemKind::Course => "courses",
        ItemKind::KidsPack => "kids-packs",
        ItemKind::LightPlugin => "light-plugins",
    }
}

/// Percent-encode everything but unreserved characters.
fn enc(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

/// The id as it goes into an address.
fn id_path(kind: ItemKind, id: &str) -> String {
    match kind {
        ItemKind::Song => enc(id),
        // `<nick>/<id>`: the slash separates two path segments.
        ItemKind::Course | ItemKind::KidsPack | ItemKind::LightPlugin => {
            id.split('/').map(enc).collect::<Vec<_>>().join("/")
        }
    }
}

fn list_path(kind: ItemKind, q: &ListQuery) -> String {
    let sort = match q.sort {
        Sort::New => "new",
        Sort::Popular => "popular",
    };
    let mut path = format!("/v1/{}?sort={sort}&page={}", kind_path(kind), q.page);
    if let Some(text) = q.q.as_deref().filter(|t| !t.trim().is_empty()) {
        path.push_str(&format!("&q={}", enc(text.trim())));
    }
    path
}

/// The filters only the list of kids packs has.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct KidsFilter {
    pub kind: Option<PackKind>,
    /// 3 to 6.
    pub age: Option<u8>,
}

/// Build the multipart body of an upload: a JSON `meta` part and the `file` part.
pub fn multipart(file: &[u8], meta: &impl serde::Serialize) -> (String, Vec<u8>) {
    let boundary = format!("sonic{}", community_proto::ids::song_id(file));
    let meta_json = serde_json::to_vec(meta).expect("meta serialises");
    let mut body = Vec::with_capacity(file.len() + meta_json.len() + 256);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"meta\"\r\n\
             Content-Type: application/json\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(&meta_json);
    body.extend_from_slice(
        format!(
            "\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"file\"\r\n\
             Content-Type: application/octet-stream\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(file);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

impl Client {
    pub fn new(base: String, identity: Option<Identity>) -> Client {
        Client {
            base: base.trim().trim_end_matches('/').to_string(),
            identity,
            last_time: 0.into(),
        }
    }

    pub fn identity(&self) -> Option<&Identity> {
        self.identity.as_ref()
    }

    pub fn set_identity(&mut self, id: Option<Identity>) {
        self.identity = id;
    }

    /// Send a request (signed when `sign` is set) and return its successful body.
    async fn send(
        &self,
        method: Method,
        path: &str,
        sign: bool,
        content_type: Option<&str>,
        body: &[u8],
    ) -> ClientResult<Vec<u8>> {
        self.send_with(method, path, sign, content_type, body, &[])
            .await
    }

    /// `send` with extra request headers.
    async fn send_with(
        &self,
        method: Method,
        path: &str,
        sign: bool,
        content_type: Option<&str>,
        body: &[u8],
        extra: &[(&'static str, &str)],
    ) -> ClientResult<Vec<u8>> {
        if !is_safe_url(&self.base) {
            return Err(ClientError::BadResponse(
                "the server address is not https".into(),
            ));
        }
        let (route, _) = path.split_once('?').unwrap_or((path, ""));
        let url = format!("{}{}", self.base, path);
        let mut headers: Vec<(&str, String)> = Vec::new();
        for (k, v) in extra {
            headers.push((*k, v.to_string()));
        }
        if sign {
            let id = self.identity.as_ref().ok_or_else(|| {
                ClientError::Api(ApiError {
                    code: ApiErrorCode::NotFound,
                    message: "no account on this computer".into(),
                    existing: None,
                })
            })?;
            let t = now().max(self.last_time.load(Ordering::SeqCst) + 1);
            self.last_time.store(t, Ordering::SeqCst);
            let h = id.sign_request(method.as_str(), route, t, body);
            headers.push(("X-Key", h.key));
            headers.push(("X-Time", h.time.to_string()));
            headers.push(("X-Sig", h.sig));
        }
        let (status, bytes) = self
            .transport(method, &url, &headers, content_type, body)
            .await?;
        if (200..300).contains(&status) {
            return Ok(bytes);
        }
        match serde_json::from_slice::<ApiError>(&bytes) {
            Ok(e) => Err(ClientError::Api(e)),
            Err(_) => Err(ClientError::BadResponse(format!(
                "server answered HTTP {status}"
            ))),
        }
    }

    /// The request as it goes on the wire: the status and body of whatever answered.
    async fn transport(
        &self,
        method: Method,
        url: &str,
        headers: &[(&str, String)],
        content_type: Option<&str>,
        body: &[u8],
    ) -> ClientResult<(u16, Vec<u8>)> {
        let mut headers: Vec<(&str, &str)> =
            headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
        let body = matches!(method, Method::Post | Method::Put).then_some(body);
        if let Some(ct) = content_type.filter(|_| body.is_some()) {
            headers.push(("Content-Type", ct));
        }
        // A recording is megabytes: give a slow connection time.
        let timeout = match body {
            Some(body) if body.len() > UPLOAD_SLOW_FROM => upload_timeout(body.len()),
            _ => TIMEOUT,
        };
        match http::request(method, url, &headers, body, timeout, MAX_DOWNLOAD).await {
            Ok(response) => Ok((response.status, response.body)),
            Err(http::Error::BadAddress(e)) => Err(ClientError::BadResponse(e)),
            Err(http::Error::Unreachable(_)) => Err(ClientError::Unreachable),
        }
    }

    fn json<T: DeserializeOwned>(bytes: &[u8]) -> ClientResult<T> {
        serde_json::from_slice(bytes).map_err(|e| ClientError::BadResponse(e.to_string()))
    }

    pub async fn info(&self) -> ClientResult<ServerInfo> {
        Self::json(&self.send(Method::Get, "/v1/info", false, None, b"").await?)
    }

    /// `recovery_key` is the public half of the recovery code made for the new account.
    pub async fn create_account(
        &self,
        nick: &str,
        recovery_key: Option<&str>,
    ) -> ClientResult<CreatedAccount> {
        let body = serde_json::to_vec(&CreateAccount {
            nickname: nick.to_string(),
            recovery_key: recovery_key.map(str::to_string),
        })
        .expect("serialises");
        Self::json(
            &self
                .send(
                    Method::Post,
                    "/v1/accounts",
                    true,
                    Some("application/json"),
                    &body,
                )
                .await?,
        )
    }

    /// The account registered for this identity's key.
    pub async fn account_for_key(&self) -> ClientResult<Account> {
        let key = self
            .identity
            .as_ref()
            .map(|i| i.public_hex())
            .ok_or(ClientError::BadResponse("no key".into()))?;
        Self::json(
            &self
                .send(
                    Method::Get,
                    &format!("/v1/accounts/by-key/{key}"),
                    false,
                    None,
                    b"",
                )
                .await?,
        )
    }

    pub async fn delete_account(&self) -> ClientResult<()> {
        self.send(Method::Delete, "/v1/accounts/me", true, None, b"")
            .await
            .map(|_| ())
    }

    /// `POST /v1/sync`.
    pub async fn sync(&self, req: &SyncRequest) -> ClientResult<SyncResponse> {
        let body = serde_json::to_vec(req).expect("serialises");
        Self::json(
            &self
                .send(
                    Method::Post,
                    "/v1/sync",
                    true,
                    Some("application/json"),
                    &body,
                )
                .await?,
        )
    }

    /// Delete the online space: songs and synced records.
    pub async fn delete_space(&self) -> ClientResult<()> {
        self.send(Method::Delete, "/v1/space", true, None, b"")
            .await
            .map(|_| ())
    }

    pub async fn list(&self, kind: ItemKind, q: &ListQuery) -> ClientResult<ListPage> {
        let path = list_path(kind, q);
        Self::json(&self.send(Method::Get, &path, false, None, b"").await?)
    }

    /// The list of kids packs, filtered by kind (game, course) and age (3 to 6).
    pub async fn list_kids_packs(
        &self,
        q: &ListQuery,
        filter: KidsFilter,
    ) -> ClientResult<ListPage> {
        let mut path = list_path(ItemKind::KidsPack, q);
        match filter.kind {
            Some(PackKind::Game) => path.push_str("&kind=game"),
            Some(PackKind::Course) => path.push_str("&kind=course"),
            None => {}
        }
        if let Some(age) = filter.age {
            path.push_str(&format!("&age={age}"));
        }
        Self::json(&self.send(Method::Get, &path, false, None, b"").await?)
    }

    /// Delete an item of one's own; the server refuses anyone else.
    pub async fn delete_item(&self, kind: ItemKind, id: &str) -> ClientResult<()> {
        let path = format!("/v1/{}/{}", kind_path(kind), id_path(kind, id));
        self.send(Method::Delete, &path, true, None, b"")
            .await
            .map(|_| ())
    }

    pub async fn download(&self, kind: ItemKind, id: &str) -> ClientResult<Vec<u8>> {
        let id = id_path(kind, id);
        self.send(
            Method::Get,
            &format!("/v1/{}/{id}/file", kind_path(kind)),
            false,
            None,
            b"",
        )
        .await
    }

    pub async fn share(
        &self,
        kind: ItemKind,
        file: Vec<u8>,
        meta: &ShareMeta,
    ) -> ClientResult<ItemSummary> {
        let (ct, body) = multipart(&file, meta);
        let path = format!("/v1/{}", kind_path(kind));
        Self::json(
            &self
                .send(Method::Post, &path, true, Some(&ct), &body)
                .await?,
        )
    }

    pub async fn report(&self, report: &Report) -> ClientResult<()> {
        let body = serde_json::to_vec(report).expect("serialises");
        self.send(
            Method::Post,
            "/v1/reports",
            true,
            Some("application/json"),
            &body,
        )
        .await
        .map(|_| ())
    }
}

impl Client {
    pub async fn submit_score(&self, s: &ScoreSubmit) -> ClientResult<ScoreAck> {
        let body = serde_json::to_vec(s).expect("serialises");
        Self::json(
            &self
                .send(
                    Method::Post,
                    "/v1/scores",
                    true,
                    Some("application/json"),
                    &body,
                )
                .await?,
        )
    }

    /// A board; signed when there is an account (to get the caller's own row).
    pub async fn board(&self, song_id: &str, scope: Scope) -> ClientResult<Board> {
        let scope = match scope {
            Scope::All => "all",
            Scope::Following => "following",
        };
        let path = format!("/v1/scores/{}?scope={scope}", enc(song_id));
        Self::json(
            &self
                .send(Method::Get, &path, self.identity.is_some(), None, b"")
                .await?,
        )
    }

    pub async fn put_stats(&self, stats: &PlayerStats) -> ClientResult<()> {
        let body = serde_json::to_vec(stats).expect("serialises");
        self.send(
            Method::Put,
            "/v1/players/me/stats",
            true,
            Some("application/json"),
            &body,
        )
        .await
        .map(|_| ())
    }

    pub async fn follow(&self, nickname: &str) -> ClientResult<()> {
        self.send(
            Method::Post,
            &format!("/v1/follows/{}", enc(nickname)),
            true,
            None,
            b"",
        )
        .await
        .map(|_| ())
    }

    pub async fn unfollow(&self, nickname: &str) -> ClientResult<()> {
        self.send(
            Method::Delete,
            &format!("/v1/follows/{}", enc(nickname)),
            true,
            None,
            b"",
        )
        .await
        .map(|_| ())
    }

    pub async fn following(&self) -> ClientResult<Vec<PlayerSummary>> {
        Self::json(
            &self
                .send(Method::Get, "/v1/follows", true, None, b"")
                .await?,
        )
    }

    pub async fn players(&self, q: &str) -> ClientResult<Vec<PlayerSummary>> {
        let path = format!("/v1/players?q={}", enc(q.trim()));
        Self::json(
            &self
                .send(Method::Get, &path, self.identity.is_some(), None, b"")
                .await?,
        )
    }

    pub async fn player(&self, nickname: &str) -> ClientResult<PlayerProfile> {
        let path = format!("/v1/players/{}", enc(nickname));
        Self::json(
            &self
                .send(Method::Get, &path, self.identity.is_some(), None, b"")
                .await?,
        )
    }

    pub async fn feed(&self) -> ClientResult<Vec<FeedItem>> {
        Self::json(&self.send(Method::Get, "/v1/feed", true, None, b"").await?)
    }
}

impl Client {
    pub async fn credits(&self) -> ClientResult<Credits> {
        Self::json(
            &self
                .send(Method::Get, "/v1/credits", true, None, b"")
                .await?,
        )
    }

    /// The page to pay on for this pack.
    pub async fn checkout(&self, pack_id: &str) -> ClientResult<Checkout> {
        let body = serde_json::to_vec(&CheckoutReq {
            pack_id: pack_id.to_string(),
        })
        .expect("serialises");
        Self::json(
            &self
                .send(
                    Method::Post,
                    "/v1/credits/checkout",
                    true,
                    Some("application/json"),
                    &body,
                )
                .await?,
        )
    }

    /// Queue a transcription of this 16 kHz mono WAV. A repeated `upload_id` gets the first job
    /// back instead of charging again.
    pub async fn start_transcription(
        &self,
        wav: &[u8],
        upload_id: &str,
    ) -> ClientResult<JobCreated> {
        let bytes = self
            .send_with(
                Method::Post,
                "/v1/transcriptions",
                true,
                Some("audio/wav"),
                wav,
                &[("X-Upload-Id", upload_id)],
            )
            .await?;
        Self::json(&bytes)
    }

    pub async fn job(&self, id: &str) -> ClientResult<JobState> {
        Self::json(
            &self
                .send(
                    Method::Get,
                    &format!("/v1/transcriptions/{}", enc(id)),
                    true,
                    None,
                    b"",
                )
                .await?,
        )
    }

    /// Cancel a queued job; answers its state afterwards.
    pub async fn cancel_job(&self, id: &str) -> ClientResult<JobState> {
        Self::json(
            &self
                .send(
                    Method::Delete,
                    &format!("/v1/transcriptions/{}", enc(id)),
                    true,
                    None,
                    b"",
                )
                .await?,
        )
    }
}

/// The personal space: linked computers, songs and places.
impl Client {
    async fn post_json<B: serde::Serialize, T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        body: &B,
    ) -> ClientResult<T> {
        let body = serde_json::to_vec(body).expect("serialises");
        Self::json(
            &self
                .send(method, path, true, Some("application/json"), &body)
                .await?,
        )
    }

    pub async fn link_start(&self) -> ClientResult<LinkCode> {
        Self::json(
            &self
                .send(Method::Post, "/v1/link/start", true, None, b"")
                .await?,
        )
    }

    /// Sent with the key of the new computer.
    pub async fn link_claim(&self, code: &str, name: &str) -> ClientResult<Account> {
        let claim = LinkClaim {
            code: code.to_string(),
            name: name.to_string(),
        };
        self.post_json(Method::Post, "/v1/link/claim", &claim).await
    }

    /// Sent with the recovery identity: links the computer whose public key is `device_key`.
    pub async fn link_recover(&self, device_key: &str, name: &str) -> ClientResult<Account> {
        let recover = LinkRecover {
            device_key: device_key.to_string(),
            name: name.to_string(),
        };
        self.post_json(Method::Post, "/v1/link/recover", &recover)
            .await
    }

    /// Make `recovery_key` the public half of the account's recovery code.
    pub async fn set_recovery_key(&self, recovery_key: &str) -> ClientResult<()> {
        let key = NewRecoveryKey {
            recovery_key: recovery_key.to_string(),
        };
        self.post_json(Method::Put, "/v1/space/recovery", &key)
            .await
    }

    pub async fn devices(&self) -> ClientResult<Vec<Device>> {
        Self::json(
            &self
                .send(Method::Get, "/v1/space/devices", true, None, b"")
                .await?,
        )
    }

    pub async fn rename_device(&self, name: &str) -> ClientResult<()> {
        let name = DeviceName {
            name: name.to_string(),
        };
        self.post_json(Method::Put, "/v1/space/devices/me", &name)
            .await
    }

    pub async fn remove_device(&self, device_key: &str) -> ClientResult<()> {
        let path = format!("/v1/space/devices/{}", enc(device_key));
        self.send(Method::Delete, &path, true, None, b"")
            .await
            .map(|_| ())
    }

    pub async fn space(&self) -> ClientResult<SpaceInfo> {
        Self::json(&self.send(Method::Get, "/v1/space", true, None, b"").await?)
    }

    pub async fn space_upload(&self, file: &[u8], meta: &SpaceSongMeta) -> ClientResult<SpaceInfo> {
        let (ct, body) = multipart(file, meta);
        Self::json(
            &self
                .send(Method::Post, "/v1/space/songs", true, Some(&ct), &body)
                .await?,
        )
    }

    /// Keep a catalogue song in the space, without uploading it.
    pub async fn space_pick(&self, sha: &str, meta: &SpaceSongMeta) -> ClientResult<SpaceInfo> {
        self.post_json(Method::Put, &format!("/v1/space/songs/{}", enc(sha)), meta)
            .await
    }

    pub async fn space_file(&self, sha: &str) -> ClientResult<Vec<u8>> {
        let path = format!("/v1/space/songs/{}/file", enc(sha));
        self.send(Method::Get, &path, true, None, b"").await
    }

    pub async fn space_remove(&self, sha: &str) -> ClientResult<SpaceInfo> {
        let path = format!("/v1/space/songs/{}", enc(sha));
        Self::json(&self.send(Method::Delete, &path, true, None, b"").await?)
    }

    /// The same `request_id` never charges twice.
    pub async fn buy_places(&self, request_id: &str) -> ClientResult<SpaceInfo> {
        let buy = BuyPlaces {
            request_id: request_id.to_string(),
        };
        self.post_json(Method::Post, "/v1/space/places", &buy).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pollster::block_on;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// Answer one request with `response`; says whether a request came.
    fn one_answer(listener: TcpListener, response: String) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            if let Ok((mut s, _)) = listener.accept() {
                let _ = s.read(&mut [0; 4096]);
                let _ = s.write_all(response.as_bytes());
            }
        })
    }

    #[test]
    fn a_redirect_is_not_followed() {
        let elsewhere = TcpListener::bind("127.0.0.1:0").unwrap();
        let target = format!("http://{}/v1/info", elsewhere.local_addr().unwrap());
        let body = r#"{"takedown_contact":null}"#;
        one_answer(
            elsewhere,
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            ),
        );
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        one_answer(
            server,
            format!(
                "HTTP/1.1 302 Found\r\nLocation: {target}\r\nContent-Length: 0\r\n\
                 Connection: close\r\n\r\n"
            ),
        );
        assert_eq!(
            block_on(Client::new(url, None).info()),
            Err(ClientError::BadResponse("server answered HTTP 302".into()))
        );
    }

    #[test]
    fn nothing_is_sent_in_the_clear_to_another_computer() {
        let c = Client::new("http://community.invalid".into(), None);
        assert_eq!(
            block_on(c.info()),
            Err(ClientError::BadResponse(
                "the server address is not https".into()
            ))
        );
    }

    /// `--community-local` says `localhost`; the server listens on 127.0.0.1 by default.
    #[test]
    fn localhost_reaches_a_server_on_127_0_0_1() {
        let srv = crate::community::testutil::start_server(|_| {});
        let url = srv.url.replace("127.0.0.1", "localhost");
        assert!(block_on(Client::new(url, None).info()).is_ok());
    }
}
