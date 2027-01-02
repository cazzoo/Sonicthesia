//! Pure view state of the My space tab: what it shows, what each row and dialog reads, and
//! what a worker answer changes. No context and no drawing.

use super::data::relative_time;
use crate::community::client::ClientError;
use crate::community::space::new_request_id;
use crate::community::{Op, Request, Response};
use crate::song_library::SongEntry;
use crate::ui::kit::text_input::TextInput;
use community_proto::api::ApiErrorCode;
use community_proto::credits::{Credits, Pack};
use community_proto::space::{Device, SpaceInfo, SpaceSong};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

/// The most songs a space holds (the server refuses more with `TooLarge`).
pub const MAX_SPACE_SONGS: usize = 1000;
/// The longest title or subtitle the server takes.
const MAX_TEXT: usize = 80;
/// The longest search of the song picker.
const MAX_SEARCH: usize = 60;

pub const SPACE_SUBTITLE: &str = "Your songs and progress, on every device.";
pub const HOLDS_TOO_MANY: &str = "Your space already holds 1000 songs. Remove one to add another.";
pub const CHECKOUT_OPENED: &str = "The checkout opened in your browser";

/// The header status.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Status {
    Saved,
    Saving,
    Offline,
    Off,
    /// The last sync failed for another reason, or none has succeeded yet.
    NotSaved,
}

impl Status {
    pub fn header(self) -> &'static str {
        match self {
            Status::Saved => "Everything is saved",
            Status::Saving => "Saving\u{2026}",
            Status::Offline => "Offline",
            Status::Off => "Sync is off",
            Status::NotSaved => "Not saved yet",
        }
    }
}

/// Never "saved" after a failure or before a first success.
pub fn status(
    sync_on: bool,
    syncing: bool,
    synced: Option<i64>,
    error: Option<&ClientError>,
    offline: bool,
) -> Status {
    if !sync_on {
        Status::Off
    } else if syncing {
        Status::Saving
    } else if offline || matches!(error, Some(ClientError::Unreachable)) {
        Status::Offline
    } else if error.is_some() || synced.is_none() {
        Status::NotSaved
    } else {
        Status::Saved
    }
}

fn counted(n: u64, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// "Saved 2 minutes ago".
pub fn saved_ago(then: i64, now: i64) -> String {
    let secs = now.saturating_sub(then).max(0) as u64;
    match secs {
        0..=59 => "Saved just now".to_string(),
        60..=3599 => format!("Saved {} ago", counted(secs / 60, "minute", "minutes")),
        3600..=86_399 => format!("Saved {} ago", counted(secs / 3600, "hour", "hours")),
        _ => format!("Saved {} ago", counted(secs / 86_400, "day", "days")),
    }
}

/// What the "Profile and progress" card says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Progress {
    pub level: u32,
    pub songs_played: u64,
    pub courses_under_way: usize,
}

impl Progress {
    pub fn lines(&self) -> [String; 3] {
        [
            format!("Level {}", self.level),
            format!("{} played", counted(self.songs_played, "song", "songs")),
            format!(
                "{} under way",
                counted(self.courses_under_way as u64, "course", "courses")
            ),
        ]
    }
}

pub fn device_line(d: &Device, now: i64) -> String {
    if d.this_device {
        crate::wording::here("This computer", "This browser").to_string()
    } else {
        format!("Last sync {}", relative_time(d.last_seen, now))
    }
}

/// What the library knows about a song of the space that is on this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Extra {
    pub recording: bool,
    pub best: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SongRow {
    pub sha: String,
    pub title: String,
    pub line: String,
    pub here: bool,
    /// An index into the note palette.
    pub color: usize,
}

fn row_line(s: &SpaceSong, extra: Extra) -> String {
    let what = match (s.from_catalogue, &s.shared_by) {
        (true, Some(by)) => format!("Shared by {by}"),
        (true, None) => "From the catalogue".to_string(),
        _ if extra.recording => "Your recording".to_string(),
        _ => "Your file".to_string(),
    };
    match extra.best {
        Some(best) => format!("{what}, best {best}%"),
        None => what,
    }
}

/// The songs of one segment, the newest first.
pub fn rows(
    info: &SpaceInfo,
    local: &HashMap<String, PathBuf>,
    extras: &HashMap<String, Extra>,
    catalogue: bool,
) -> Vec<SongRow> {
    let mut songs: Vec<&SpaceSong> = info
        .songs
        .iter()
        .filter(|s| s.from_catalogue == catalogue)
        .collect();
    songs.sort_by(|a, b| {
        b.added_at
            .cmp(&a.added_at)
            .then_with(|| a.title.cmp(&b.title))
    });
    songs
        .into_iter()
        .map(|s| SongRow {
            sha: s.id.clone(),
            title: s.title.clone(),
            line: row_line(s, extras.get(&s.id).copied().unwrap_or_default()),
            here: local.contains_key(&s.id),
            color: s.id.bytes().map(usize::from).sum(),
        })
        .collect()
}

/// The count line above the rows: left, right and the share of the bar.
pub fn count_line(info: &SpaceInfo, catalogue: bool) -> (String, &'static str, f32) {
    if catalogue {
        let n = info.songs.iter().filter(|s| s.from_catalogue).count() as u64;
        (
            format!("{} from the catalogue", counted(n, "song", "songs")),
            "No limit",
            0.0,
        )
    } else {
        let share = info.places_used as f32 / info.places_total.max(1) as f32;
        (
            format!("{} of {} places used", info.places_used, info.places_total),
            "Private, only you see them",
            share.min(1.0),
        )
    }
}

/// Every text of the "places are full" dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FullView {
    pub title: String,
    pub body: &'static str,
    pub buy_title: String,
    pub buy_line: String,
    pub enough: bool,
    pub credits_line: String,
}

pub fn full_view(info: &SpaceInfo) -> FullView {
    let cost = (info.pack_cost_secs.max(0) as u64).div_ceil(60);
    let balance = info.balance_secs.max(0) as u64 / 60;
    let enough = info.balance_secs >= info.pack_cost_secs;
    let mut buy_line = format!("Costs {}, paid once", counted(cost, "credit", "credits"));
    if !enough {
        buy_line.push_str(&format!(
            ". You need {} more",
            counted(cost.saturating_sub(balance).max(1), "credit", "credits")
        ));
    }
    FullView {
        title: format!("Your {} places are full", info.places_total),
        body: "Your songs stay safe. To add another one:",
        buy_title: format!("{} more places, for good", info.pack_places),
        buy_line,
        enough,
        credits_line: format!(
            "You have {}. One credit is one more place, or one minute of transcription. \
             Songs from the Community catalogue are always free to keep.",
            counted(balance, "credit", "credits")
        ),
    }
}

/// "30 credits, 3 €".
pub fn pack_label(p: &Pack) -> String {
    format!(
        "{}, {}",
        counted(p.minutes.into(), "credit", "credits"),
        p.price_label
    )
}

/// A library song that can be added.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pickable {
    pub path: PathBuf,
    pub title: String,
    pub composer: String,
}

/// The library songs that are not in the space, by title.
pub fn pickable(entries: &[SongEntry], local: &HashMap<String, PathBuf>) -> Vec<Pickable> {
    let held: HashSet<&PathBuf> = local.values().collect();
    let mut out: Vec<Pickable> = entries
        .iter()
        .filter(|e| !held.contains(&e.file_path))
        .map(|e| Pickable {
            path: e.file_path.clone(),
            title: e.name.clone(),
            composer: e.composer.clone().unwrap_or_default(),
        })
        .collect();
    out.sort_by_key(|p| p.title.to_lowercase());
    out
}

/// The indices of the songs whose title or composer holds `query`.
pub fn matching(songs: &[Pickable], query: &str) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    songs
        .iter()
        .enumerate()
        .filter(|(_, s)| {
            q.is_empty()
                || s.title.to_lowercase().contains(&q)
                || s.composer.to_lowercase().contains(&q)
        })
        .map(|(i, _)| i)
        .collect()
}

/// A title or subtitle the server accepts.
pub fn clip(s: &str) -> String {
    s.trim().chars().take(MAX_TEXT).collect()
}

/// The request that adds a song; a nameless one is still given a title.
pub fn add_request(path: PathBuf, title: &str, subtitle: &str) -> Request {
    let title = match clip(title) {
        t if t.is_empty() => "Untitled".to_string(),
        t => t,
    };
    Request::SpaceAdd {
        path,
        title,
        subtitle: clip(subtitle),
    }
}

pub enum Dialog {
    /// The places are full.
    Full { packs_open: bool },
    /// Pick a song to add.
    Add {
        search: TextInput,
        songs: Vec<Pickable>,
    },
}

impl Dialog {
    pub fn add(songs: Vec<Pickable>) -> Dialog {
        Dialog::Add {
            search: TextInput::new(MAX_SEARCH, "Search your library"),
            songs,
        }
    }
}

/// What the page must do after an answer.
pub enum Effect {
    Send(Request),
    Toast(String),
    /// Open the song page of this file.
    Open(PathBuf),
    /// Open a checkout page.
    Browse(String),
}

#[derive(Default)]
pub struct SpaceState {
    pub signed_in: bool,
    pub status: Option<Status>,
    /// The sync card shows: there is an account and syncing is off.
    pub sync_off: bool,
    pub info: Option<SpaceInfo>,
    pub local: HashMap<String, PathBuf>,
    pub extras: HashMap<String, Extra>,
    pub devices: Vec<Device>,
    pub progress: Progress,
    /// "Saved 2 minutes ago", or why not.
    pub saved: String,
    pub saved_ok: bool,
    /// Unix seconds, for the devices.
    pub now: i64,
    /// Background downloads still to do.
    pub downloads_left: usize,
    /// The server could not be reached: nothing that needs it can be asked.
    pub offline: bool,
    /// Why the last read of the space failed.
    pub error: Option<String>,
    /// "From the catalogue" is picked.
    pub catalogue: bool,
    /// "Choose" in the full dialog: every row offers to remove its song.
    pub removing: bool,
    /// The song being downloaded.
    pub busy: Option<String>,
    /// Its page opens once it is here.
    pub open_after: Option<String>,
    pub dialog: Option<Dialog>,
    pub credits: Option<Credits>,
    /// The id of the purchase being tried: kept until it goes through, so it is charged once.
    pub request_id: Option<String>,
    pub buying: bool,
    /// The row whose menu or remove confirmation is open.
    pub menu_sha: Option<String>,
    pub confirm_sha: Option<String>,
}

impl SpaceState {
    pub fn packs(&self) -> &[Pack] {
        self.credits.as_ref().map_or(&[], |c| &c.packs)
    }

    pub fn title_of(&self, sha: &str) -> String {
        self.info
            .iter()
            .flat_map(|i| &i.songs)
            .find(|s| s.id == sha)
            .map_or_else(String::new, |s| s.title.clone())
    }

    /// Opens "places are full" and asks for the packs that can be bought.
    pub fn open_full(&mut self) -> Vec<Effect> {
        self.dialog = Some(Dialog::Full { packs_open: false });
        vec![Effect::Send(Request::Credits)]
    }

    /// Whether "Add a song" goes to the full dialog first.
    pub fn is_full(&self) -> bool {
        self.info
            .as_ref()
            .is_some_and(|i| i.places_used >= i.places_total)
    }

    pub fn buy(&mut self) -> Option<Request> {
        if self.buying || self.offline {
            return None;
        }
        self.buying = true;
        let request_id = self.request_id.get_or_insert_with(new_request_id).clone();
        Some(Request::BuyPlaces { request_id })
    }

    /// "Download" on a row, and a click on a row whose song is missing (`open`).
    pub fn download(&mut self, sha: String, open: bool) -> Option<Request> {
        if self.busy.is_some() || self.offline {
            return None;
        }
        self.busy = Some(sha.clone());
        self.open_after = open.then(|| sha.clone());
        Some(Request::SpaceDownload(sha))
    }

    /// A click on a row.
    pub fn open_song(&mut self, sha: String) -> Option<Effect> {
        match self.local.get(&sha) {
            Some(path) => Some(Effect::Open(path.clone())),
            None => self.download(sha, true).map(Effect::Send),
        }
    }

    pub fn apply(&mut self, response: Response) -> Vec<Effect> {
        let mut out = Vec::new();
        match response {
            Response::Space { info, local } => {
                if self.buying
                    && self
                        .info
                        .as_ref()
                        .is_some_and(|old| info.places_total > old.places_total)
                {
                    self.buying = false;
                    self.request_id = None;
                    self.dialog = None;
                    out.push(Effect::Toast(format!(
                        "You now have {} places",
                        info.places_total
                    )));
                }
                self.info = Some(*info);
                self.local = local;
                self.offline = false;
                self.error = None;
            }
            Response::SpaceDownloaded { sha, path } => {
                if self.busy.as_ref() == Some(&sha) {
                    self.busy = None;
                }
                if self.open_after.as_ref() == Some(&sha) {
                    self.open_after = None;
                    out.push(Effect::Open(path.clone()));
                }
                self.local.insert(sha, path);
            }
            Response::Devices(list) => self.devices = list,
            Response::Credits(c) => self.credits = Some(c),
            Response::CheckoutUrl(url) if url.starts_with("https://") => {
                out.push(Effect::Browse(url));
            }
            Response::CheckoutUrl(_) => out.push(Effect::Toast(
                "The server sent a checkout address that is not safe to open".to_string(),
            )),
            Response::Failed { op, error } => self.failed(op, &error, &mut out),
            _ => {}
        }
        out
    }

    fn failed(&mut self, op: Op, error: &ClientError, out: &mut Vec<Effect>) {
        let code = match error {
            ClientError::Api(e) => Some(e.code),
            _ => None,
        };
        if matches!(error, ClientError::Unreachable) {
            self.offline = true;
        }
        let line = super::user_message(error);
        match op {
            Op::SpaceInfo => self.error = Some(line),
            Op::SpaceAdd if code == Some(ApiErrorCode::SpaceFull) => {
                out.extend(self.open_full());
                out.push(Effect::Send(Request::SpaceInfo));
            }
            Op::SpaceAdd if code == Some(ApiErrorCode::TooLarge) => {
                let held = self.info.as_ref().map_or(0, |i| i.songs.len());
                out.push(Effect::Toast(if held >= MAX_SPACE_SONGS {
                    HOLDS_TOO_MANY.to_string()
                } else {
                    "That file is too large for your space".to_string()
                }));
            }
            Op::SpaceAdd | Op::SpaceRemove => out.push(Effect::Toast(line)),
            Op::SpaceDownload => {
                self.busy = None;
                self.open_after = None;
                out.push(Effect::Toast(line));
            }
            Op::BuyPlaces => {
                // The request id stays: the same purchase is tried again, not a second one.
                self.buying = false;
                if code == Some(ApiErrorCode::InsufficientCredits) {
                    out.push(Effect::Send(Request::SpaceInfo));
                    out.push(Effect::Toast(
                        "Not enough credits, buy more first".to_string(),
                    ));
                } else {
                    out.push(Effect::Toast(line));
                }
            }
            // The server's code for "no payments here" speaks of transcription.
            Op::TranscribeCheckout if code == Some(ApiErrorCode::TranscriptionUnavailable) => {
                out.push(Effect::Toast(
                    "Buying credits is not available right now".to_string(),
                ));
            }
            Op::TranscribeCheckout => out.push(Effect::Toast(line)),
            _ => {}
        }
    }
}

/// The answers about credits the page takes while it is open (the Create page takes them
/// otherwise).
pub fn is_credit_answer(r: &Response) -> bool {
    matches!(
        r,
        Response::Credits(_)
            | Response::CheckoutUrl(_)
            | Response::Failed {
                op: Op::TranscribeCredits | Op::TranscribeCheckout,
                ..
            }
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ApiError;

    fn song(sha: &str, title: &str, at: i64, from: bool, by: Option<&str>) -> SpaceSong {
        SpaceSong {
            id: sha.into(),
            title: title.into(),
            subtitle: String::new(),
            size: 1,
            added_at: at,
            from_catalogue: from,
            shared_by: by.map(String::from),
        }
    }

    fn info(used: u32, songs: Vec<SpaceSong>) -> SpaceInfo {
        SpaceInfo {
            songs,
            places_used: used,
            places_total: 20,
            pack_places: 10,
            pack_cost_secs: 600,
            balance_secs: 42 * 60 + 30,
        }
    }

    fn api(code: ApiErrorCode) -> ClientError {
        ClientError::Api(ApiError {
            code,
            message: String::new(),
            existing: None,
        })
    }

    #[test]
    fn saved_is_claimed_only_after_a_success_with_no_error() {
        let s = |on, busy, at, e: Option<&ClientError>| status(on, busy, at, e, false);
        assert_eq!(s(false, false, Some(1), None), Status::Off);
        assert_eq!(s(true, true, Some(1), None), Status::Saving);
        assert_eq!(s(true, false, Some(1), None), Status::Saved);
        assert_eq!(s(true, false, None, None), Status::NotSaved);
        assert_eq!(
            s(true, false, Some(1), Some(&ClientError::Unreachable)),
            Status::Offline
        );
        assert_eq!(
            s(true, false, Some(1), Some(&api(ApiErrorCode::Banned))),
            Status::NotSaved
        );
        assert_eq!(status(true, false, Some(1), None, true), Status::Offline);
    }

    #[test]
    fn saved_ago_and_devices_read_in_words() {
        assert_eq!(saved_ago(100, 130), "Saved just now");
        assert_eq!(saved_ago(0, 60), "Saved 1 minute ago");
        assert_eq!(saved_ago(0, 120), "Saved 2 minutes ago");
        assert_eq!(saved_ago(0, 7200), "Saved 2 hours ago");
        assert_eq!(saved_ago(0, 86_400), "Saved 1 day ago");
        let d = |this| Device {
            device_key: "k".into(),
            name: "Windows laptop".into(),
            last_seen: 0,
            this_device: this,
        };
        assert_eq!(device_line(&d(true), 90_000), "This computer");
        assert_eq!(device_line(&d(false), 90_000), "Last sync yesterday");
        assert_eq!(
            Progress {
                level: 12,
                songs_played: 86,
                courses_under_way: 2
            }
            .lines(),
            ["Level 12", "86 songs played", "2 courses under way"]
        );
    }

    #[test]
    fn rows_are_split_by_segment_newest_first_with_what_is_known() {
        let i = info(
            2,
            vec![
                song("a", "Old", 1, false, None),
                song("b", "New", 2, false, None),
                song("c", "Clair de Lune", 3, true, Some("velvetkeys")),
            ],
        );
        let local = HashMap::from([("a".to_string(), PathBuf::from("a.mid"))]);
        let extras = HashMap::from([(
            "a".to_string(),
            Extra {
                recording: false,
                best: Some(94),
            },
        )]);
        let mine = rows(&i, &local, &extras, false);
        assert_eq!(
            mine.iter().map(|r| r.title.as_str()).collect::<Vec<_>>(),
            ["New", "Old"]
        );
        assert_eq!((mine[0].line.as_str(), mine[0].here), ("Your file", false));
        assert_eq!(
            (mine[1].line.as_str(), mine[1].here),
            ("Your file, best 94%", true)
        );
        assert_eq!(
            rows(&i, &local, &extras, true)[0].line,
            "Shared by velvetkeys"
        );
        assert_eq!(
            count_line(&i, false),
            (
                "2 of 20 places used".into(),
                "Private, only you see them",
                0.1
            )
        );
        assert_eq!(
            count_line(&i, true),
            ("1 song from the catalogue".into(), "No limit", 0.0)
        );
    }

    #[test]
    fn the_full_dialog_reads_its_numbers_from_the_server() {
        let v = full_view(&info(20, vec![]));
        assert_eq!(v.title, "Your 20 places are full");
        assert_eq!(v.buy_title, "10 more places, for good");
        assert_eq!(v.buy_line, "Costs 10 credits, paid once");
        assert!(v.enough);
        assert!(
            v.credits_line
                .starts_with("You have 42 credits. One credit")
        );
        let poor = SpaceInfo {
            balance_secs: 4 * 60,
            places_total: 30,
            pack_places: 5,
            pack_cost_secs: 300,
            ..info(30, vec![])
        };
        let v = full_view(&poor);
        assert_eq!(v.title, "Your 30 places are full");
        assert_eq!(v.buy_title, "5 more places, for good");
        assert_eq!(
            v.buy_line,
            "Costs 5 credits, paid once. You need 1 credit more"
        );
        assert!(!v.enough);
    }

    #[test]
    fn a_retried_purchase_keeps_its_id_until_the_places_arrive() {
        let mut s = SpaceState {
            info: Some(info(20, vec![])),
            dialog: Some(Dialog::Full { packs_open: false }),
            ..Default::default()
        };
        let Some(Request::BuyPlaces { request_id: first }) = s.buy() else {
            panic!("no request");
        };
        assert!(s.buy().is_none(), "one at a time");
        s.apply(Response::Failed {
            op: Op::BuyPlaces,
            error: api(ApiErrorCode::RateLimited),
        });
        let Some(Request::BuyPlaces { request_id: again }) = s.buy() else {
            panic!("no retry");
        };
        assert_eq!(first, again);
        let mut bigger = info(20, vec![]);
        bigger.places_total = 30;
        let effects = s.apply(Response::Space {
            info: Box::new(bigger),
            local: HashMap::new(),
        });
        assert!(matches!(&effects[..], [Effect::Toast(t)] if t == "You now have 30 places"));
        assert!(s.request_id.is_none() && s.dialog.is_none() && !s.buying);
    }

    #[test]
    fn a_missing_song_is_downloaded_then_opened() {
        let mut s = SpaceState {
            info: Some(info(1, vec![song("a", "A", 1, false, None)])),
            ..Default::default()
        };
        assert!(matches!(
            s.open_song("a".into()),
            Some(Effect::Send(Request::SpaceDownload(_)))
        ));
        assert_eq!(s.busy.as_deref(), Some("a"));
        let effects = s.apply(Response::SpaceDownloaded {
            sha: "a".into(),
            path: "a.mid".into(),
        });
        assert!(matches!(&effects[..], [Effect::Open(p)] if p == &PathBuf::from("a.mid")));
        assert!(s.busy.is_none());
        // Now it is here: a click opens it at once. "Download" alone does not open.
        assert!(matches!(s.open_song("a".into()), Some(Effect::Open(_))));
        s.download("b".into(), false);
        let effects = s.apply(Response::SpaceDownloaded {
            sha: "b".into(),
            path: "b.mid".into(),
        });
        assert!(effects.is_empty());
    }

    #[test]
    fn a_full_space_opens_the_dialog_and_too_large_is_worded_by_the_count() {
        let mut s = SpaceState {
            info: Some(info(20, vec![])),
            ..Default::default()
        };
        s.apply(Response::Failed {
            op: Op::SpaceAdd,
            error: api(ApiErrorCode::SpaceFull),
        });
        assert!(matches!(s.dialog, Some(Dialog::Full { .. })));
        let many = (0..MAX_SPACE_SONGS)
            .map(|i| song(&i.to_string(), "x", 0, true, None))
            .collect();
        for (songs, expect) in [
            (many, HOLDS_TOO_MANY),
            (vec![], "That file is too large for your space"),
        ] {
            s.info = Some(info(0, songs));
            let effects = s.apply(Response::Failed {
                op: Op::SpaceAdd,
                error: api(ApiErrorCode::TooLarge),
            });
            assert!(matches!(&effects[..], [Effect::Toast(t)] if t == expect));
        }
    }

    #[test]
    fn the_picker_leaves_out_what_the_space_holds_and_searches() {
        let entry = |name: &str, path: &str| SongEntry {
            id: 1,
            file_path: path.into(),
            name: name.into(),
            difficulty: 1,
            duration_secs: 1,
            track_count: 1,
            play_count: 0,
            last_score: None,
            best_score: None,
            last_played_at: None,
            created_at: chrono::Utc::now(),
            genre: None,
            labels: vec![],
            composer: Some("Bach".into()),
            cover_path: None,
            best_stars: 0,
        };
        let local = HashMap::from([("a".to_string(), PathBuf::from("held.mid"))]);
        let songs = pickable(
            &[
                entry("b song", "b.mid"),
                entry("Held", "held.mid"),
                entry("A song", "a.mid"),
            ],
            &local,
        );
        assert_eq!(
            songs.iter().map(|s| s.title.as_str()).collect::<Vec<_>>(),
            ["A song", "b song"]
        );
        assert_eq!(matching(&songs, "B SO"), [1]);
        assert_eq!(matching(&songs, "bach"), [0, 1]);
        assert!(matches!(
            add_request("x".into(), "  ", ""),
            Request::SpaceAdd { title, .. } if title == "Untitled"
        ));
        assert_eq!(clip(&"x".repeat(200)).len(), 80);
    }

    #[test]
    fn a_checkout_the_server_cannot_make_speaks_of_credits() {
        let mut page = SpaceState::default();
        let effects = page.apply(Response::Failed {
            op: Op::TranscribeCheckout,
            error: ClientError::Api(ApiError {
                code: ApiErrorCode::TranscriptionUnavailable,
                message: String::new(),
                existing: None,
            }),
        });
        assert!(matches!(
            effects.as_slice(),
            [Effect::Toast(line)] if line == "Buying credits is not available right now"
        ));
    }
}
