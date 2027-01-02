//! The worker and the app's side of the personal space, against a real server: temp folders
//! only, one per "computer".

use super::client::{Client, ClientError};
use super::space::{Fetch, apply_synced_prefs, default_device_name, new_request_id};
use super::sync::Prefs;
use super::testutil::*;
use super::{AppEvent, CommunityState, Op, Request, Response, download, keystore, zip};
use crate::progress::engine::Engine;
use crate::progress::events::ProgressEvent;
use crate::song_library::database::SqliteSongRepository;
use community_proto::api::{ApiErrorCode, ItemKind, ListQuery, PlayerStats};
use community_proto::auth::Identity;
use community_proto::ids::song_id;
use neothesia_core::config::Config;
use pollster::block_on;
use std::collections::VecDeque;
use std::path::PathBuf;
use std::time::{Duration, Instant};

fn server() -> TestServer {
    start_server(|c| c.limits.requests_per_key_per_min = 10_000)
}

/// One computer: its folder, library and community state, with what the app would keep.
struct Pc {
    st: CommunityState,
    base: tempfile::TempDir,
    db: PathBuf,
    url: String,
    config: Config,
    events: Vec<AppEvent>,
    answers: VecDeque<Response>,
}

impl Pc {
    fn new(srv: &TestServer) -> Pc {
        let base = tempfile::tempdir().unwrap();
        let db = base.path().join("lib.db");
        SqliteSongRepository::new(db.clone()).unwrap();
        Pc {
            st: CommunityState::new(Some(&srv.url), db.clone(), Some(base.path().to_path_buf())),
            url: srv.url.clone(),
            base,
            db,
            config: Config::for_tests(),
            events: Vec::new(),
            answers: VecDeque::new(),
        }
    }

    /// One frame of the app: what `Context::pump_community` and `space_tick` do.
    fn frame(&mut self) {
        for e in self.st.take_app_events() {
            match &e {
                AppEvent::SignedIn => self.config.set_sync_space(Some(true)),
                AppEvent::SignedOut | AppEvent::Removed => self.config.set_sync_space(None),
                AppEvent::Synced { prefs, .. } => {
                    self.st.space_taken_in();
                    if let Some(p) = prefs {
                        apply_synced_prefs(&mut self.config, &p.0, &p.1);
                    }
                }
                _ => {}
            }
            self.events.push(e);
        }
        let config = &self.config;
        self.st.tick(
            Instant::now(),
            config.sync_space() == Some(true),
            false,
            true,
            || Prefs::from_config(config),
        );
        self.answers.extend(self.st.poll());
    }

    /// Run frames until nothing is in flight or waiting.
    fn settle(&mut self) {
        let t = Instant::now();
        loop {
            self.frame();
            if !self.st.busy() && self.st.space.downloads_left() == 0 {
                self.frame();
                if !self.st.busy() && self.st.space.downloads_left() == 0 {
                    return;
                }
            }
            assert!(t.elapsed() < Duration::from_secs(20), "timed out");
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    /// Submit and return the last answer.
    fn ask(&mut self, req: Request) -> Response {
        self.settle();
        self.answers.clear();
        self.st.submit(req);
        self.settle();
        self.answers.pop_back().expect("an answer")
    }

    fn sync(&mut self) {
        self.st.sync_now();
        self.settle();
        assert_eq!(self.st.space.last_error, None);
    }

    fn client(&self) -> Client {
        let id = keystore::load_at(&keystore::key_path_in(self.base.path()));
        Client::new(self.url.clone(), id)
    }

    fn has_key(&self) -> bool {
        keystore::load_at(&keystore::key_path_in(self.base.path())).is_some()
    }

    fn play(&self, song: &str, notes: u32) {
        let c = rusqlite::Connection::open(&self.db).unwrap();
        let now = 1_700_000_000;
        let mut engine = Engine::open(c, now, 0).unwrap();
        engine.handle(
            ProgressEvent::RunFinished {
                song_key: song.into(),
                timed: true,
                speed: 1.0,
                active_secs: 60.0,
                notes_played: notes,
                notes_hit: notes,
                accuracy: 1.0,
                max_streak: notes,
                perfect: false,
                at_full_speed: true,
                devices: Vec::new(),
            },
            now,
        );
    }

    fn total_xp(&self) -> u64 {
        let c = rusqlite::Connection::open(&self.db).unwrap();
        crate::progress::store::total_xp(&c).unwrap()
    }

    fn song(&self, pitch: u8, name: &str) -> PathBuf {
        let path = self.base.path().join(name);
        std::fs::write(&path, midi(pitch)).unwrap();
        path
    }

    fn create_account(&mut self, nick: &str) {
        let r = self.ask(Request::CreateAccount(nick.into()));
        assert!(matches!(r, Response::Account { .. }));
        self.settle();
    }
}

/// `b` joins `a`'s account with a link code.
fn link(a: &mut Pc, b: &mut Pc) {
    let Response::LinkCode(code) = a.ask(Request::LinkStart) else {
        panic!("no link code");
    };
    let r = b.ask(Request::LinkClaim {
        code: code.code,
        name: "Second".into(),
    });
    assert!(
        matches!(
            r,
            Response::Linked {
                key_saved: true,
                ..
            }
        ),
        "link failed"
    );
    b.settle();
}

#[test]
fn a_linked_computer_gets_progress_and_songs_and_sends_its_own_back() {
    let srv = server();
    let (mut a, mut b) = (Pc::new(&srv), Pc::new(&srv));
    a.create_account("alice");
    assert_eq!(a.config.sync_space(), Some(true), "on for a new account");

    a.play("lesson:one", 30);
    a.config.set_text_scale(130);
    a.sync();
    let song = a.song(60, "mine.mid");
    let sha = song_id(&midi(60));
    let Response::Space { info, local } = a.ask(Request::SpaceAdd {
        path: song,
        title: "My tune".into(),
        subtitle: "me".into(),
    }) else {
        panic!("add failed");
    };
    assert_eq!((info.places_used, info.songs.len()), (1, 1));
    assert!(local.is_empty(), "the library does not know this file yet");

    link(&mut a, &mut b);
    assert!(b.has_key());
    assert_eq!(b.config.sync_space(), Some(true));
    assert_eq!(b.total_xp(), a.total_xp());
    assert_eq!(b.config.text_scale(), 130, "the server's settings win");
    let file = download::songs_dir_in(b.base.path()).join(format!("{sha}.mid"));
    assert_eq!(std::fs::read(&file).unwrap(), midi(60));
    assert_eq!(
        download::song_title(&file),
        Some(("My tune".into(), Some("me".into())))
    );
    assert!(b.events.contains(&AppEvent::SongsFetched));
    let devices = match b.ask(Request::Devices) {
        Response::Devices(d) => d,
        _ => panic!("no devices"),
    };
    assert_eq!(devices.len(), 2);
    assert_eq!(devices[0].name, default_device_name());

    b.play("lesson:two", 40);
    b.sync();
    a.sync();
    assert_eq!(a.total_xp(), b.total_xp());

    // "Export my data" holds the records and the songs.
    let out = b.base.path().join("export.zip");
    let r = b.ask(Request::ExportSpace(out.clone()));
    assert!(matches!(r, Response::Exported { missing: 0, .. }));
    let entries = zip::tests::read(&std::fs::read(out).unwrap());
    assert_eq!(entries[0].0, "space.json");
    assert_eq!(entries[1], (format!("songs/{sha}.mid"), midi(60)));
    let json: serde_json::Value = serde_json::from_slice(&entries[0].1).unwrap();
    assert!(!json["local"].as_array().unwrap().is_empty());

    // Removed from the space: gone from the list, still on this computer.
    let Response::Space { info, .. } = a.ask(Request::SpaceRemove(sha)) else {
        panic!("remove failed");
    };
    assert!(info.songs.is_empty());
    assert!(file.is_file());
}

#[test]
fn a_removed_computer_is_signed_out_and_keeps_its_data() {
    let srv = server();
    let (mut a, mut b) = (Pc::new(&srv), Pc::new(&srv));
    a.create_account("alice");
    a.play("lesson:one", 30);
    a.sync();
    link(&mut a, &mut b);
    let xp = b.total_xp();

    let Response::Devices(devices) = a.ask(Request::Devices) else {
        panic!("no devices");
    };
    let other = devices.iter().find(|d| !d.this_device).unwrap();
    a.ask(Request::RemoveDevice(other.device_key.clone()));

    b.events.clear();
    b.st.sync_now();
    b.settle();
    assert_eq!(
        b.events.iter().filter(|e| **e == AppEvent::Removed).count(),
        1,
        "told once"
    );
    assert!(!b.has_key() && !b.st.has_key && b.st.account.is_none());
    assert_eq!(b.config.sync_space(), None);
    assert_eq!(b.total_xp(), xp);
    let c = rusqlite::Connection::open(&b.db).unwrap();
    let shadow: i64 = c
        .query_row("SELECT COUNT(*) FROM sync_shadow", [], |r| r.get(0))
        .unwrap();
    assert_eq!(shadow, 0);
}

#[test]
fn a_removed_computer_is_found_out_at_launch() {
    let srv = server();
    let (mut a, mut b) = (Pc::new(&srv), Pc::new(&srv));
    a.create_account("alice");
    link(&mut a, &mut b);
    let Response::Devices(devices) = a.ask(Request::Devices) else {
        panic!("no devices");
    };
    let other = devices.iter().find(|d| !d.this_device).unwrap();
    a.ask(Request::RemoveDevice(other.device_key.clone()));

    b.st = CommunityState::new(Some(&b.url), b.db.clone(), Some(b.base.path().into()));
    b.config.set_sync_space(None);
    b.events.clear();
    b.st.submit(Request::RefreshAccount);
    b.settle();
    assert!(b.events.contains(&AppEvent::Removed));
    assert!(!b.has_key());
}

#[test]
fn a_space_deleted_elsewhere_is_not_uploaded_again_by_itself() {
    let srv = server();
    let (mut a, mut b) = (Pc::new(&srv), Pc::new(&srv));
    a.create_account("alice");
    a.play("lesson:one", 30);
    a.sync();
    link(&mut a, &mut b);

    let r = a.ask(Request::DeleteSpace);
    assert!(matches!(r, Response::SpaceDeleted));
    assert_eq!(a.config.sync_space(), None);

    b.events.clear();
    b.st.sync_now();
    b.settle();
    assert_eq!(b.config.sync_space(), None, "asked again");
    assert!(b.events.contains(&AppEvent::SignedOut));
    assert!(b.has_key(), "still signed in");
    // Nothing was written back. This second client may sign the very request the computer's
    // own client signed a moment ago, which the server refuses as a replay: ask again.
    let empty = community_proto::sync::SyncRequest {
        since: 0,
        epoch: None,
        push: Vec::new(),
    };
    let start = Instant::now();
    let records = loop {
        match block_on(b.client().sync(&empty)) {
            Err(ClientError::Api(e))
                if e.code == ApiErrorCode::Replay && start.elapsed() < Duration::from_secs(20) =>
            {
                std::thread::sleep(Duration::from_millis(500));
            }
            other => break other.unwrap(),
        }
    };
    assert!(records.changes.is_empty());
}

#[test]
fn nothing_is_sent_without_a_yes() {
    let srv = server();
    let mut a = Pc::new(&srv);
    a.create_account("alice");
    a.config.set_sync_space(Some(false));
    a.play("lesson:one", 30);
    a.st.sync_now();
    a.settle();
    let got = block_on(a.client().sync(&community_proto::sync::SyncRequest {
        since: 0,
        epoch: None,
        push: Vec::new(),
    }))
    .unwrap();
    // The launch sync of the new account ran before the choice was changed.
    assert!(got.changes.iter().all(|r| r.collection != "xp"));
}

#[test]
fn a_downloaded_catalogue_song_joins_the_space() {
    let srv = server();
    let sharer = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(sharer.create_account("bob", None)).unwrap();
    let item =
        block_on(sharer.share(ItemKind::Song, midi(72), &share_meta("Ode to Joy", true))).unwrap();
    let mut a = Pc::new(&srv);
    a.create_account("alice");

    a.ask(Request::List {
        kind: ItemKind::Song,
        query: ListQuery::default(),
    });
    a.ask(Request::Download {
        kind: ItemKind::Song,
        id: item.id.clone(),
        version: 1,
    });
    let file = download::songs_dir_in(a.base.path()).join(format!("{}.mid", item.id));
    assert_eq!(
        download::song_title(&file).map(|t| t.0).as_deref(),
        Some("Ode to Joy")
    );
    let info = block_on(a.client().space()).unwrap();
    assert_eq!(info.songs.len(), 1);
    assert!(info.songs[0].from_catalogue);
    assert_eq!(info.places_used, 0);
}

#[test]
fn a_listing_names_a_song_downloaded_without_a_title_once() {
    let srv = server();
    let sharer = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(sharer.create_account("bob", None)).unwrap();
    let item =
        block_on(sharer.share(ItemKind::Song, midi(72), &share_meta("Ode to Joy", true))).unwrap();
    let mut a = Pc::new(&srv);
    let dir = download::songs_dir_in(a.base.path());
    let file = download::install_song_in(&dir, &midi(72)).unwrap();
    assert_eq!(download::song_title(&file), None);
    let list = || Request::List {
        kind: ItemKind::Song,
        query: ListQuery::default(),
    };
    assert!(matches!(a.ask(list()), Response::Listed { .. }));
    assert_eq!(
        download::song_title(&file).map(|t| t.0).as_deref(),
        Some("Ode to Joy")
    );
    assert_eq!(file.file_stem().unwrap().to_str(), Some(item.id.as_str()));
    // The library is scanned again, and only the first time.
    a.ask(list());
    let scans = a.events.iter().filter(|e| **e == AppEvent::SongsFetched);
    assert_eq!(scans.count(), 1);
}

#[test]
fn a_failed_pick_is_tried_again_at_the_next_sync() {
    let srv = server();
    let sharer = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(sharer.create_account("bob", None)).unwrap();
    let item =
        block_on(sharer.share(ItemKind::Song, midi(72), &share_meta("Ode to Joy", true))).unwrap();
    let mut a = Pc::new(&srv);
    a.create_account("alice");
    // Noted while the server could not be reached.
    let c = rusqlite::Connection::open(&a.db).unwrap();
    c.execute_batch(
        "CREATE TABLE IF NOT EXISTS space_picks (sha TEXT PRIMARY KEY, title TEXT NOT NULL,
         subtitle TEXT NOT NULL)",
    )
    .unwrap();
    c.execute(
        "INSERT INTO space_picks VALUES (?1, 'Ode to Joy', '')",
        [&item.id],
    )
    .unwrap();
    a.sync();
    assert_eq!(block_on(a.client().space()).unwrap().songs.len(), 1);
    let left: i64 = c
        .query_row("SELECT COUNT(*) FROM space_picks", [], |r| r.get(0))
        .unwrap();
    assert_eq!(left, 0);
}

#[test]
fn a_wrong_link_code_keeps_no_key_and_an_account_is_not_replaced() {
    let srv = server();
    let mut b = Pc::new(&srv);
    let r = b.ask(Request::LinkClaim {
        code: "AAAA-AAAA".into(),
        name: "x".into(),
    });
    match r {
        Response::Failed {
            op: Op::Link,
            error: ClientError::Api(e),
        } => assert_eq!(e.code, ApiErrorCode::LinkCodeInvalid),
        _ => panic!("expected a refusal"),
    }
    assert!(!b.has_key() && !b.st.has_key);

    b.create_account("bob");
    let r = b.ask(Request::RestoreSpace(Identity::generate().recovery_code()));
    assert!(matches!(r, Response::Failed { op: Op::Link, .. }));
    assert_eq!(
        block_on(b.client().account_for_key()).unwrap().nickname,
        "bob"
    );
}

#[test]
fn a_recovery_code_gets_the_space_back() {
    let srv = server();
    let mut a = Pc::new(&srv);
    let Response::Account {
        recovery_code: Some(code),
        ..
    } = a.ask(Request::CreateAccount("alice".into()))
    else {
        panic!("no account");
    };
    a.play("lesson:one", 30);
    a.sync();
    let song = a.song(61, "s.mid");
    a.ask(Request::SpaceAdd {
        path: song,
        title: "T".into(),
        subtitle: String::new(),
    });

    let mut b = Pc::new(&srv);
    let r = b.ask(Request::RestoreSpace(code));
    assert!(matches!(r, Response::Recovered(_)));
    b.settle();
    assert_eq!(b.total_xp(), a.total_xp());
    let sha = song_id(&midi(61));
    assert!(
        download::songs_dir_in(b.base.path())
            .join(format!("{sha}.mid"))
            .is_file()
    );
    // Downloaded again only when it is asked for.
    let r = b.ask(Request::SpaceDownload(sha.clone()));
    assert!(matches!(r, Response::SpaceDownloaded { .. }));
}

#[test]
fn places_are_bought_once_per_request() {
    let srv = start_server(|c| {
        c.limits.requests_per_key_per_min = 10_000;
        c.free_minutes = 30;
    });
    let mut a = Pc::new(&srv);
    a.create_account("alice");
    let id = new_request_id();
    assert_ne!(id, new_request_id());
    for _ in 0..2 {
        let Response::Space { info, .. } = a.ask(Request::BuyPlaces {
            request_id: id.clone(),
        }) else {
            panic!("purchase failed");
        };
        assert_eq!(info.places_total, 30);
    }
    // The last list stays for the next start, offline included.
    let again = CommunityState::new(None, a.db.clone(), Some(a.base.path().into()));
    assert_eq!(again.space.info.unwrap().places_total, 30);
}

/// The worker is tied to the player it was made for: after a change of player, a sync still
/// running writes to the old player's files and its answer reaches nobody.
#[test]
fn an_answer_for_the_previous_player_is_dropped() {
    let srv = server();
    let mut old = Pc::new(&srv);
    old.create_account("alice");
    old.play("lesson:one", 30);
    old.st.submit(Request::Sync {
        prefs: Prefs::from_config(&old.config),
    });
    let mut new = Pc::new(&srv);
    let old_db = old.db.clone();
    drop(old.st);
    new.settle();
    assert!(new.events.is_empty() && new.answers.is_empty());
    assert_eq!(new.total_xp(), 0);
    assert_ne!(new.db, old_db);
}

#[test]
fn preferences_changed_since_the_sync_started_are_kept() {
    let mut config = Config::for_tests();
    let sent = Prefs::from_config(&config);
    let mut wanted = sent.clone();
    wanted.text_scale = 130;
    config.set_text_scale(115);
    assert!(!apply_synced_prefs(&mut config, &sent, &wanted));
    assert_eq!(config.text_scale(), 115);
    config.set_text_scale(100);
    assert!(apply_synced_prefs(&mut config, &sent, &wanted));
    assert_eq!(config.text_scale(), 130);
}

#[test]
fn a_rate_limit_stops_the_downloads_until_the_next_sync() {
    use community_proto::api::ApiError;
    let srv = server();
    let mut a = Pc::new(&srv);
    let limited = ClientError::Api(ApiError {
        code: ApiErrorCode::RateLimited,
        message: String::new(),
        existing: None,
    });
    a.st.space
        .queue_for_test([Fetch::Song("a".into()), Fetch::Song("b".into())]);
    a.st.take_space_answer(&Response::Fetched {
        item: Fetch::Song("a".into()),
        error: Some(limited),
    });
    assert_eq!(a.st.space.downloads_left(), 0);
}

/// A key file that cannot be written (a folder stands in its place).
fn block_key(pc: &Pc) {
    std::fs::create_dir(keystore::key_path_in(pc.base.path())).unwrap();
}

#[test]
fn a_link_whose_key_cannot_be_saved_says_so_and_stays_signed_in_for_this_run() {
    let srv = server();
    let mut a = Pc::new(&srv);
    a.create_account("alice");
    let Response::LinkCode(code) = a.ask(Request::LinkStart) else {
        panic!("no code");
    };
    let mut b = Pc::new(&srv);
    block_key(&b);
    let r = b.ask(Request::LinkClaim {
        code: code.code,
        name: "b".into(),
    });
    assert!(matches!(
        r,
        Response::Linked {
            key_saved: false,
            ..
        }
    ));
    assert!(b.st.has_key && b.st.account.is_some());
}

#[test]
fn a_recovery_whose_key_cannot_be_saved_signs_nobody_in() {
    let srv = server();
    let mut a = Pc::new(&srv);
    let Response::Account {
        recovery_code: Some(code),
        ..
    } = a.ask(Request::CreateAccount("alice".into()))
    else {
        panic!("no account");
    };
    let mut b = Pc::new(&srv);
    block_key(&b);
    let r = b.ask(Request::RestoreSpace(code));
    assert!(matches!(
        r,
        Response::Failed {
            op: Op::Link,
            error: ClientError::BadResponse(m)
        } if m == super::space::KEY_NOT_SAVED
    ));
    assert!(!b.st.has_key && b.st.account.is_none());
    // Nothing was linked for it on the server either.
    a.settle();
    assert_eq!(block_on(a.client().devices()).unwrap().len(), 1);
}

#[test]
fn a_change_made_just_before_linking_reaches_the_new_computer() {
    let srv = server();
    let (mut a, mut b) = (Pc::new(&srv), Pc::new(&srv));
    a.create_account("alice");
    a.sync();
    // Changed in Settings: no sync of its own is due for another five minutes.
    a.config.set_text_scale(130);
    link(&mut a, &mut b);
    assert_eq!(b.config.text_scale(), a.config.text_scale());
    assert_eq!(b.config.text_scale(), 130);
}

#[test]
fn an_account_whose_key_cannot_be_read_is_not_created_over_it() {
    let srv = server();
    let mut a = Pc::new(&srv);
    block_key(&a);
    let r = a.ask(Request::CreateAccount("alice".into()));
    assert!(matches!(
        r,
        Response::Failed {
            op: Op::Account,
            ..
        }
    ),);
    assert!(a.st.account.is_none());
    // Nothing reached the server: the nickname is still free.
    let mut b = Pc::new(&srv);
    b.create_account("alice");
}

/// `/proc` has no key file and takes no new one.
#[cfg(target_os = "linux")]
#[test]
fn a_new_account_whose_key_cannot_be_saved_says_so_and_shows_the_code() {
    let srv = server();
    let mut a = Pc::new(&srv);
    a.st = CommunityState::new(
        Some(&srv.url),
        a.base.path().join("library.db"),
        Some("/proc".into()),
    );
    let r = a.ask(Request::CreateAccount("alice".into()));
    assert!(matches!(
        r,
        Response::Account {
            recovery_code: Some(_),
            ..
        }
    ));
    assert!(crate::context::has_notice(super::ACCOUNT_KEY_UNSAVED));
}

#[test]
fn forgetting_the_account_leaves_a_key_file_that_holds_something_else() {
    let srv = server();
    let mut a = Pc::new(&srv);
    a.create_account("alice");
    let path = keystore::key_path_in(a.base.path());
    std::fs::write(&path, "not this account").unwrap();
    assert!(matches!(a.ask(Request::Forget), Response::Forgotten));
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "not this account");
}

/// Same computer and account, but the library is now a temporary one.
fn make_temporary(pc: &mut Pc) {
    let folder = pc.base.path().join("sonicthesia-temporary-1-2-0");
    std::fs::create_dir(&folder).unwrap();
    pc.db = folder.join("song_library.db");
    SqliteSongRepository::new(pc.db.clone()).unwrap();
    pc.st = CommunityState::new(
        Some(&pc.url),
        pc.db.clone(),
        Some(pc.base.path().to_path_buf()),
    );
    pc.events.clear();
}

/// The player's totals on the server, as the profile shows them: (level, current, best streak).
/// Reuse one client for several reads: its signed requests move on in time, so none is a replay.
fn server_stats(client: &Client, nickname: &str) -> (u32, u32, u32) {
    let p = block_on(client.player(nickname)).unwrap();
    (p.level, p.current_streak, p.best_streak)
}

/// Push the totals and wait for the worker (a push answers no page, so nothing is polled).
fn push_stats(pc: &mut Pc, level: u32, current_streak: u32, best_streak: u32) {
    pc.st.submit(Request::PushStats(PlayerStats {
        level,
        current_streak,
        best_streak,
    }));
    pc.settle();
}

/// A temporary library holds none of the player's totals, so it must not replace them.
#[test]
fn a_temporary_library_sends_no_totals() {
    let srv = server();
    let mut pc = Pc::new(&srv);
    pc.create_account("alice");
    pc.settle();
    let client = pc.client();
    push_stats(&mut pc, 7, 3, 9);
    assert_eq!(server_stats(&client, "alice"), (7, 3, 9));

    make_temporary(&mut pc);
    push_stats(&mut pc, 1, 0, 0);
    assert_eq!(server_stats(&client, "alice"), (7, 3, 9));
}

/// A run on a temporary library (the player's own could not be opened) sends nothing of it.
#[test]
fn a_temporary_library_is_never_synced() {
    let srv = server();
    let mut pc = Pc::new(&srv);
    pc.create_account("alice");
    pc.settle();
    make_temporary(&mut pc);

    // The sync of the start of the app, then one asked for.
    for manual in [false, true] {
        if manual {
            pc.st.sync_now();
        }
        pc.settle();
        assert!(pc.events.contains(&AppEvent::SyncFailed), "manual {manual}");
        assert!(
            !pc.events
                .iter()
                .any(|e| matches!(e, AppEvent::Synced { .. })),
            "manual {manual}"
        );
        assert!(pc.st.space.last_synced.is_none());
        pc.events.clear();
    }
    assert!(crate::context::has_notice(
        crate::context::TEMPORARY_NOT_SYNCED
    ));
}

/// The computer's account and the code it showed.
fn create_with_code(pc: &mut Pc, nick: &str) -> String {
    let Response::Account {
        created: true,
        recovery_code: Some(code),
        ..
    } = pc.ask(Request::CreateAccount(nick.into()))
    else {
        panic!("no account");
    };
    pc.settle();
    code
}

fn stored_key(pc: &Pc) -> String {
    std::fs::read_to_string(keystore::key_path_in(pc.base.path())).unwrap()
}

/// No file of the computer holds the code, with or without its hyphens.
fn assert_not_on_disk(pc: &Pc, code: &str) {
    let mut folders = vec![pc.base.path().to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                folders.push(path);
                continue;
            }
            let text = String::from_utf8_lossy(&std::fs::read(&path).unwrap()).into_owned();
            for spelling in [code.to_string(), code.replace('-', "")] {
                assert!(!text.contains(&spelling), "{}", path.display());
            }
        }
    }
}

#[test]
fn the_recovery_code_is_never_written_down_here() {
    let srv = server();
    let mut a = Pc::new(&srv);
    let code = create_with_code(&mut a, "alice");
    assert_ne!(stored_key(&a), code);
    assert_not_on_disk(&a, &code);

    let mut b = Pc::new(&srv);
    let r = b.ask(Request::RestoreSpace(code.clone()));
    assert!(matches!(r, Response::Recovered(_)));
    b.settle();
    assert_ne!(stored_key(&b), code);
    assert_ne!(stored_key(&b), stored_key(&a));
    assert_not_on_disk(&b, &code);

    let Response::RecoveryCode(newer) = b.ask(Request::NewRecoveryCode) else {
        panic!("no new code");
    };
    assert_ne!(newer, code);
    b.sync();
    assert_not_on_disk(&b, &newer);
}

#[test]
fn the_code_still_works_after_the_first_computer_is_removed() {
    let srv = server();
    let (mut a, mut thief) = (Pc::new(&srv), Pc::new(&srv));
    let code = create_with_code(&mut a, "alice");
    let first = stored_key(&a);
    link(&mut a, &mut thief);
    let key = Identity::from_recovery_code(&first).unwrap().public_hex();
    let r = thief.ask(Request::RemoveDevice(key));
    assert!(matches!(r, Response::Devices(_)));

    // The removed computer's key is no code.
    let mut b = Pc::new(&srv);
    let r = b.ask(Request::RestoreSpace(first));
    assert!(matches!(r, Response::Failed { op: Op::Link, .. }));
    assert!(!b.has_key() && b.st.account.is_none());

    let r = b.ask(Request::RestoreSpace(code));
    assert!(matches!(r, Response::Recovered(_)));
    b.settle();
    assert_eq!(block_on(b.client().devices()).unwrap().len(), 2);
}

#[test]
fn a_new_code_replaces_the_shown_one() {
    let srv = server();
    let mut a = Pc::new(&srv);
    create_with_code(&mut a, "alice");
    let Response::RecoveryCode(code) = a.ask(Request::NewRecoveryCode) else {
        panic!("no new code");
    };
    let mut b = Pc::new(&srv);
    assert!(matches!(
        b.ask(Request::RestoreSpace(code)),
        Response::Recovered(_)
    ));
}

#[test]
fn an_unknown_code_signs_nobody_in() {
    let srv = server();
    let mut a = Pc::new(&srv);
    let r = a.ask(Request::RestoreSpace(Identity::generate().recovery_code()));
    assert!(matches!(
        r,
        Response::Failed {
            op: Op::Link,
            error: ClientError::Api(e)
        } if e.code == ApiErrorCode::NotFound
    ));
    assert!(!a.has_key() && !a.st.has_key);
}

/// The key is there but the server says the account had another code all along.
#[test]
fn an_account_that_was_there_already_shows_no_code() {
    let srv = server();
    let mut a = Pc::new(&srv);
    create_with_code(&mut a, "alice");
    let r = a.ask(Request::CreateAccount("alice".into()));
    assert!(matches!(
        r,
        Response::Account {
            recovery_code: None,
            ..
        }
    ));
}

/// The desktop's side of `web/tests/community.js` (with `DESKTOP=1` there): joins the account
/// of a browser with its link code, brings that browser's song and records here, then sends
/// it a song and progress of its own.
#[test]
#[ignore = "run by web/tests/community.js, which gives the server and the link code"]
fn a_desktop_joins_a_browsers_space() {
    let var = |name: &str| std::env::var(name).unwrap_or_else(|_| panic!("set {name}"));
    let srv = TestServer {
        url: var("COMMUNITY_URL"),
        dir: tempfile::tempdir().unwrap(),
    };
    let mut pc = Pc::new(&srv);
    let linked = pc.ask(Request::LinkClaim {
        code: var("COMMUNITY_LINK_CODE"),
        name: "Desktop".into(),
    });
    assert!(matches!(linked, Response::Linked { .. }), "link failed");
    pc.sync();
    pc.sync();
    let Response::Space { info, local } = pc.ask(Request::SpaceInfo) else {
        panic!("no space");
    };
    assert_eq!(info.songs.len(), 1, "the browser's song");
    assert_eq!(info.songs[0].title, "Greensleeves");
    assert_eq!(local.len(), 1, "downloaded here");
    let records = super::sync::server_records(&super::sync::open(&pc.db).unwrap()).unwrap();
    for collection in ["score", "run", "song"] {
        assert!(
            records.iter().any(|r| r.collection == collection),
            "no {collection} record from the browser"
        );
    }

    let path = pc.song(70, "Amazing Grace.mid");
    let added = pc.ask(Request::SpaceAdd {
        path,
        title: "Amazing Grace".into(),
        subtitle: String::new(),
    });
    assert!(matches!(added, Response::Space { .. }), "song not added");
    pc.play("Amazing Grace", 40);
    assert!(pc.total_xp() > 0);
    pc.sync();
}
