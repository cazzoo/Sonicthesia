use super::client::{Client, ClientError};
use super::testutil::*;
use community_proto::api::{ApiErrorCode, ItemKind, ItemSummary, ListQuery, Sort};
use community_proto::auth::Identity;
use pollster::block_on;
use std::time::{Duration, Instant};

#[test]
fn client_round_trip_share_list_download() {
    let srv = start_server(|_| {});
    let me = Client::new(srv.url.clone(), Some(Identity::generate()));
    assert_eq!(block_on(me.info()).unwrap().takedown_contact, None);

    let acct = block_on(me.create_account("Alice", None)).unwrap();
    assert_eq!(acct.nickname, "alice");
    assert_eq!(block_on(me.account_for_key()).unwrap().nickname, "alice");

    let bytes = midi(60);
    let item =
        block_on(me.share(ItemKind::Song, bytes.clone(), &share_meta("Tune", true))).unwrap();
    assert_eq!(item.uploader, "alice");
    assert_eq!(item.id, community_proto::ids::song_id(&bytes));

    let page = block_on(me.list(
        ItemKind::Song,
        &ListQuery {
            q: Some("tun".into()),
            sort: Sort::Popular,
            page: 0,
        },
    ))
    .unwrap();
    assert_eq!(page.items.len(), 1);
    assert_eq!(page.items[0].title, "Tune");
    assert!(
        block_on(me.list(
            ItemKind::Song,
            &ListQuery {
                q: Some("zzz".into()),
                ..Default::default()
            }
        ))
        .unwrap()
        .items
        .is_empty()
    );

    assert_eq!(
        block_on(me.download(ItemKind::Song, &item.id)).unwrap(),
        bytes
    );

    // The same bytes again: the server says who shared it.
    match block_on(me.share(ItemKind::Song, bytes, &share_meta("Tune", true))) {
        Err(ClientError::Api(e)) => {
            assert_eq!(e.code, ApiErrorCode::AlreadyShared);
            assert_eq!(e.existing.unwrap().uploader, "alice");
        }
        other => panic!("expected AlreadyShared, got {other:?}"),
    }
    // Taken nickname.
    let other = Client::new(srv.url.clone(), Some(Identity::generate()));
    match block_on(other.create_account("alice", None)) {
        Err(ClientError::Api(e)) => assert_eq!(e.code, ApiErrorCode::NicknameTaken),
        other => panic!("expected NicknameTaken, got {other:?}"),
    }

    block_on(me.delete_account()).unwrap();
}

#[test]
fn unreachable_server_is_error_fast() {
    // Grab a free port and close it again.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let c = Client::new(format!("http://127.0.0.1:{port}"), None);
    let t = Instant::now();
    assert_eq!(block_on(c.info()).unwrap_err(), ClientError::Unreachable);
    assert!(t.elapsed() < Duration::from_secs(11));
}

#[test]
fn worker_downloads_song_and_course_with_its_songs() {
    use super::{CommunityState, Request, Response};
    let srv = start_server(|_| {});
    let me = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(me.create_account("alice", None)).unwrap();
    let bytes = midi(64);
    let song =
        block_on(me.share(ItemKind::Song, bytes.clone(), &share_meta("Tune", true))).unwrap();
    let course = format!(
        r#"(id: "c1", title: "T", description: "d", units: [(id: "u", title: "U", lessons: [(
            id: "l1", title: "L", instruction: "i",
            source: CommunitySong(id: "{}", start_bar: 1, end_bar: 1), hands: Both, tags: [], bpm: 90.0)])])"#,
        song.id
    );
    block_on(me.share(
        ItemKind::Course,
        course.into_bytes(),
        &share_meta("Course", true),
    ))
    .unwrap();

    let base = tempfile::tempdir().unwrap();
    let db = base.path().join("lib.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(super::local::SCHEMA)
        .unwrap();
    let mut st = CommunityState::new(
        Some(srv.url.as_str()),
        db.clone(),
        Some(base.path().to_path_buf()),
    );
    st.submit(Request::Download {
        kind: ItemKind::Course,
        id: "alice/c1".into(),
        version: 1,
    });
    let mut got = Vec::new();
    let t = Instant::now();
    while got.is_empty() && t.elapsed() < Duration::from_secs(10) {
        got = st.poll();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(
        matches!(got.as_slice(), [Response::Downloaded { .. }]),
        "download failed"
    );
    assert!(!st.busy());
    assert!(
        base.path()
            .join("community/songs")
            .join(format!("{}.mid", song.id))
            .is_file()
    );
    assert!(base.path().join("courses/alice@c1.ron").is_file());
    let c = rusqlite::Connection::open(&db).unwrap();
    assert_eq!(
        super::local::version_of(&c, ItemKind::Course, "alice/c1"),
        Some(1)
    );
    assert!(super::local::version_of(&c, ItemKind::Song, &song.id).is_some());
}

fn wait_for<T>(
    st: &mut super::CommunityState,
    mut f: impl FnMut(&mut super::CommunityState) -> Option<T>,
) -> T {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(15) {
        st.pump();
        if let Some(v) = f(st) {
            return v;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("timed out");
}

#[test]
fn pending_keeps_best_and_clears_on_send() {
    use super::scores::{PendingScore, ScoreOutcome, take_all};
    use super::{CommunityState, Request};
    let srv = start_server(|_| {});
    let base = tempfile::tempdir().unwrap();
    let db = base.path().join("lib.db");
    let id = Identity::generate();
    let me = Client::new(srv.url.clone(), Some(super::keystore::duplicate(&id)));
    block_on(me.create_account("alice", None)).unwrap();
    super::keystore::save_at(&super::keystore::key_path_in(base.path()), &id).unwrap();

    let song = base.path().join("tune.mid");
    std::fs::write(&song, midi(60)).unwrap();
    let id_of_song = community_proto::ids::song_id(&midi(60));
    let score = |score| PendingScore {
        score,
        accuracy: 1.0,
        stars: 3,
        max_streak: 10,
        notes_hit: 10,
        notes_total: 10,
        duration_secs: 30.0,
        played_at: chrono::Utc::now().timestamp(),
    };

    // Offline: the server port is closed.
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    let closed = format!("http://127.0.0.1:{port}");
    let mut offline = CommunityState::new(
        Some(closed.as_str()),
        db.clone(),
        Some(base.path().to_path_buf()),
    );
    offline.submit(Request::SubmitScore {
        path: song.clone(),
        score: score(900),
    });
    wait_for(&mut offline, |s| {
        (s.score_outcome(&song) == Some(&ScoreOutcome::Pending)).then_some(())
    });
    offline.submit(Request::SubmitScore {
        path: song.clone(),
        score: score(500),
    });
    wait_for(&mut offline, |s| (!s.busy()).then_some(()));
    let queued = take_all(&db);
    assert_eq!(queued.len(), 1);
    assert_eq!(queued[0].1.score, 900, "the best score is kept");

    // Online: one score is sent, and the pending row is cleared.
    let mut online = CommunityState::new(
        Some(srv.url.as_str()),
        db.clone(),
        Some(base.path().to_path_buf()),
    );
    online.submit(Request::SendPending);
    let outcome = wait_for(&mut online, |s| s.score_outcome(&song).cloned());
    match outcome {
        ScoreOutcome::Sent(ack) => assert!(ack.improved && ack.rank == 1),
        other => panic!("expected Sent, got {other:?}"),
    }
    assert!(take_all(&db).is_empty());
    let board = block_on(me.board(&id_of_song, community_proto::api::Scope::All)).unwrap();
    assert_eq!(board.top.len(), 1);
    assert_eq!(board.top[0].score, 900);
}

fn closed_url() -> String {
    let port = std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port();
    format!("http://127.0.0.1:{port}")
}

#[test]
fn offline_start_with_key_but_no_account_still_queues() {
    use super::ranking_on;
    // The account was never loaded (the game started offline): a key is enough.
    let base = tempfile::tempdir().unwrap();
    super::keystore::save_at(
        &super::keystore::key_path_in(base.path()),
        &Identity::generate(),
    )
    .unwrap();
    let st = super::CommunityState::new(
        Some(closed_url().as_str()),
        base.path().join("l.db"),
        Some(base.path().to_path_buf()),
    );
    assert!(st.account.is_none() && st.has_key);
    assert!(ranking_on(true, true, st.has_key));
    assert!(!ranking_on(true, true, false), "no key, nothing queued");
}

#[test]
fn sharing_off_queues_and_sends_nothing() {
    assert!(!super::ranking_on(false, true, true));
}

#[test]
fn score_outcome_is_per_song_and_rejected_is_shown() {
    use super::scores::{PendingScore, ScoreOutcome};
    use super::{CommunityState, Request};
    let srv = start_server(|_| {});
    let base = tempfile::tempdir().unwrap();
    let db = base.path().join("lib.db");
    let id = Identity::generate();
    block_on(
        Client::new(srv.url.clone(), Some(super::keystore::duplicate(&id)))
            .create_account("alice", None),
    )
    .unwrap();
    super::keystore::save_at(&super::keystore::key_path_in(base.path()), &id).unwrap();
    let song = base.path().join("a.mid");
    std::fs::write(&song, midi(60)).unwrap();
    let other = base.path().join("b.mid");
    let bad = PendingScore {
        score: 1_000_000_000,
        accuracy: 1.0,
        stars: 3,
        max_streak: 10,
        notes_hit: 10,
        notes_total: 10,
        duration_secs: 30.0,
        played_at: chrono::Utc::now().timestamp(),
    };
    let mut st = CommunityState::new(
        Some(srv.url.as_str()),
        db.clone(),
        Some(base.path().to_path_buf()),
    );
    st.submit(Request::SubmitScore {
        path: song.clone(),
        score: bad,
    });
    wait_for(&mut st, |s| (!s.busy()).then_some(()));
    st.pump();
    assert_eq!(st.score_outcome(&song), Some(&ScoreOutcome::Rejected));
    assert_eq!(
        st.score_outcome(&other),
        None,
        "an answer for one song is not shown for another"
    );
    assert!(
        super::scores::take_all(&db).is_empty(),
        "the rejected row is dropped"
    );
}

#[test]
fn page_takes_only_its_own_answers_and_app_effects_need_no_page() {
    use super::{AppEvent, CommunityState, Op, Request, Response};
    let srv = start_server(|_| {});
    let me = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(me.create_account("alice", None)).unwrap();
    let song = block_on(me.share(ItemKind::Song, midi(64), &share_meta("Tune", true))).unwrap();
    let base = tempfile::tempdir().unwrap();
    let db = base.path().join("lib.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(super::local::SCHEMA)
        .unwrap();
    let mut st = CommunityState::new(Some(srv.url.as_str()), db, Some(base.path().to_path_buf()));
    st.submit(Request::Board {
        song: super::SongRef::Id(song.id.clone()),
        scope: community_proto::api::Scope::All,
    });
    st.submit(Request::Download {
        kind: ItemKind::Song,
        id: song.id.clone(),
        version: 1,
    });
    // A silent startup request answers nobody.
    st.submit(Request::RefreshAccount);
    wait_for(&mut st, |s| (!s.busy()).then_some(()));
    // The page of the account takes none of them.
    assert!(st.poll_where(Response::is_account_page).is_empty());
    // The app saw the download without any page polling.
    assert_eq!(st.take_app_events(), vec![AppEvent::Downloaded]);
    // The song page takes its board and leaves the download for the community scene.
    let boards = st.poll_where(Response::is_board);
    assert!(matches!(boards.as_slice(), [Response::Board { .. }]));
    let rest = st.poll_where(Response::is_community_scene);
    assert!(
        matches!(rest.as_slice(), [Response::Downloaded { .. }]),
        "download stays for its page"
    );
    assert!(!matches!(
        rest.first(),
        Some(Response::Failed { op: Op::Stats, .. })
    ));
}

#[test]
fn settings_community_flows_restore_forget_delete() {
    use super::{CommunityState, Request, Response};
    let srv = start_server(|_| {});
    let recovery = Identity::generate();
    block_on(
        Client::new(srv.url.clone(), Some(Identity::generate()))
            .create_account("alice", Some(&recovery.public_hex())),
    )
    .unwrap();
    let code = recovery.recovery_code();
    let base = tempfile::tempdir().unwrap();
    let mut st = CommunityState::new(
        Some(srv.url.as_str()),
        base.path().join("l.db"),
        Some(base.path().to_path_buf()),
    );
    let take = |st: &mut CommunityState| {
        wait_for(st, |s| (!s.busy()).then_some(()));
        st.poll_where(|r| r.is_account_page() || r.is_space())
    };
    st.submit(Request::RestoreSpace(code));
    assert!(matches!(take(&mut st).as_slice(), [Response::Recovered(_)]));
    assert!(st.account.is_some() && st.has_key);
    assert!(super::keystore::load_at(&super::keystore::key_path_in(base.path())).is_some());
    st.submit(Request::Forget);
    assert!(matches!(take(&mut st).as_slice(), [Response::Forgotten]));
    assert!(st.account.is_none() && !st.has_key);
    st.submit(Request::RestoreSpace(recovery.recovery_code()));
    take(&mut st);
    st.submit(Request::DeleteAccount);
    assert!(matches!(
        take(&mut st).as_slice(),
        [Response::AccountRemoved]
    ));
    assert!(st.account.is_none());
}

#[test]
fn transcription_job_persisted_and_resumed() {
    use super::{CommunityState, Request, Response};
    use crate::create::transcribe::{JobFile, notes_to_take};
    use community_proto::credits::JobState;
    let srv = start_server_with(
        |_| {},
        |s| s.with_transcriber(std::sync::Arc::new(FakeTranscriber)),
    );
    let base = tempfile::tempdir().unwrap();
    let dir = base.path().join("recordings");
    let new_state = || {
        CommunityState::new(
            Some(srv.url.as_str()),
            base.path().join("l.db"),
            Some(base.path().to_path_buf()),
        )
    };
    let take = |st: &mut CommunityState| {
        wait_for(st, |s| (!s.busy()).then_some(()));
        st.poll_where(|r| r.is_transcribe() || r.is_account_page())
    };

    let mut st = new_state();
    st.submit(Request::CreateAccount("alice".into()));
    take(&mut st);
    st.submit(Request::Credits);
    match take(&mut st).as_slice() {
        [Response::Credits(c)] => assert!(c.transcription_available && c.balance_secs == 180),
        other => panic!("expected credits, got {}", other.len()),
    }
    let samples: Vec<f32> = (0..16_000).map(|i| (i as f32 * 0.05).sin() * 0.5).collect();
    let wav = crate::create::transcribe::audio_to_upload(&samples, 16_000).unwrap();
    st.submit(Request::StartTranscription {
        upload_id: "u-1".into(),
        wav,
        keep: None,
    });
    let id = match take(&mut st).as_slice() {
        [Response::JobStarted(j)] => {
            assert_eq!(j.cost_minutes, 1);
            j.id.clone()
        }
        _ => panic!("job not started"),
    };
    JobFile {
        id: id.clone(),
        upload_id: "u-1".into(),
        started_at: 1,
    }
    .save(&dir);

    // The game is closed and opened again: the job is found by its id.
    drop(st);
    let mut st = new_state();
    let job = JobFile::load(&dir).expect("job file survives");
    assert_eq!(job.id, id);
    let notes = wait_for(&mut st, |s| {
        s.submit(Request::JobState(job.id.clone()));
        wait_for(s, |s| (!s.busy()).then_some(()));
        match s.poll_where(Response::is_transcribe).into_iter().next() {
            Some(Response::Job {
                state: JobState::Done { notes },
                ..
            }) => Some(notes),
            _ => None,
        }
    });
    let take = notes_to_take(&notes);
    assert_eq!(take.len(), 1);
    assert_eq!(
        (take[0].pitch, take[0].start_beats, take[0].len_beats),
        (64, 0.5, 1.0)
    );
    JobFile::clear(&dir);
    assert!(JobFile::load(&dir).is_none());
}

mod kids {
    use super::super::client::{Client, ClientError, KidsFilter};
    use super::super::testutil::*;
    use super::super::{CommunityState, Op, Request, Response, kids, share};
    use super::wait_for;
    use crate::kids_packs;
    use community_proto::api::{ApiErrorCode, ItemKind, ListQuery, Report, ReportReason};
    use community_proto::auth::Identity;
    use kids_pack::{Activity, FORMAT, Pack, PackKind, Picture, Stone};

    use pollster::block_on;

    const ID: &str = "aaaaaaaa";

    fn pack(title: &str) -> Pack {
        Pack {
            format: FORMAT,
            id: ID.into(),
            kind: PackKind::Course,
            title: title.into(),
            age: 4,
            picture: Picture::Boat,
            stones: vec![Stone {
                id: 1,
                activity: Activity::Light,
                notes: vec![0, 1],
            }],
        }
    }

    fn answer(st: &mut CommunityState, req: Request) -> Response {
        st.submit(req);
        wait_for(st, |st| st.poll().pop())
    }

    fn child(root: &std::path::Path, name: &str) -> kids_packs::Child {
        let mut store = crate::profiles::ProfileStore::open(root).unwrap();
        let profile = store.create(name).unwrap();
        crate::profiles::save_kids_minutes(&profile.data_dir, 0).unwrap();
        kids_packs::children(root)
            .into_iter()
            .find(|c| c.name == name)
            .unwrap()
    }

    #[test]
    fn share_list_add_update_report_delete() {
        let srv = start_server(|_| {});
        let me = Client::new(srv.url.clone(), Some(Identity::generate()));
        block_on(me.create_account("alice", None)).unwrap();
        let mine = tempfile::tempdir().unwrap();
        kids_packs::save_draft(mine.path(), &pack("Boat ride")).unwrap();
        let (draft, mut meta) = share::prepare_kids_share(mine.path(), ID).unwrap();
        assert!(!meta.rights_confirmed);
        meta.rights_confirmed = true;
        let item = block_on(share::run_share(
            &me,
            share::ShareItem::KidsPack(draft.clone()),
            &meta,
        ))
        .unwrap();
        let server_id = format!("alice/{ID}");
        assert_eq!(item.id, server_id);
        assert_eq!(item.kind, ItemKind::KidsPack);
        assert_eq!(item.subtitle, "Course, 1 stone");

        let base = tempfile::tempdir().unwrap();
        let mut st = CommunityState::new(
            Some(srv.url.as_str()),
            base.path().join("lib.db"),
            Some(base.path().to_path_buf()),
        );
        let filter = KidsFilter {
            kind: Some(PackKind::Course),
            age: Some(4),
        };
        let query = ListQuery::default();
        match answer(&mut st, Request::ListKidsPacks { query, filter }) {
            Response::KidsListed { page, .. } => assert_eq!(page.items, vec![item.clone()]),
            _ => panic!("no list"),
        }
        let other = KidsFilter {
            kind: Some(PackKind::Game),
            age: None,
        };
        assert!(
            block_on(me.list_kids_packs(&ListQuery::default(), other))
                .unwrap()
                .items
                .is_empty()
        );

        let fetched = match answer(&mut st, Request::FetchKidsPack(server_id.clone())) {
            Response::KidsPack { pack, .. } => *pack,
            _ => panic!("no pack"),
        };
        assert_eq!(fetched, pack("Boat ride"));

        // Two children, one of them with the pack.
        let root = tempfile::tempdir().unwrap();
        let (mia, leo) = (child(root.path(), "Mia"), child(root.path(), "Leo"));
        assert_eq!(kids::installed(root.path(), &server_id), None);
        kids::add(std::slice::from_ref(&mia.data_dir), &server_id, 1, &fetched).unwrap();
        let key = format!("alice@{ID}");
        kids_packs::save_mark(
            &mia.data_dir,
            &key,
            1,
            crate::scene::kids::learn::Mark::Alone,
            5,
        )
        .unwrap();
        assert_eq!(
            kids::installed(root.path(), &server_id),
            Some(kids::Installed {
                children: vec![mia.id.clone()],
                lowest_version: 1
            })
        );
        kids::add(std::slice::from_ref(&leo.data_dir), &server_id, 2, &fetched).unwrap();
        assert_eq!(
            kids::installed(root.path(), &server_id)
                .unwrap()
                .lowest_version,
            1
        );
        assert_eq!(
            kids::update(root.path(), &server_id, 2, &pack("Boat ride 2")),
            Ok(2)
        );
        assert_eq!(
            kids::installed(root.path(), &server_id)
                .unwrap()
                .lowest_version,
            2
        );
        let added = kids_packs::added(&mia.data_dir);
        assert_eq!(added[0].pack.title, "Boat ride 2");
        assert_eq!(added[0].state.marks.len(), 1);

        // The pack from the community is not a draft, so it cannot be shared again.
        assert!(share::prepare_kids_share(&mia.data_dir, ID).is_err());
        assert!(share::prepare_kids_share(&mia.data_dir, &key).is_err());
        // Nor can a copy of the same file under another name.
        let bob = Client::new(srv.url.clone(), Some(Identity::generate()));
        block_on(bob.create_account("bob", None)).unwrap();
        match block_on(share::run_share(
            &bob,
            share::ShareItem::KidsPack(draft),
            &meta,
        )) {
            Err(ClientError::Api(e)) => assert_eq!(e.code, ApiErrorCode::AlreadyShared),
            other => panic!("expected AlreadyShared, got {other:?}"),
        }
        block_on(bob.report(&Report {
            kind: ItemKind::KidsPack,
            id: server_id.clone(),
            reason: ReportReason::Other,
            note: None,
        }))
        .unwrap();
        match block_on(bob.delete_item(ItemKind::KidsPack, &server_id)) {
            Err(ClientError::Api(e)) => assert_eq!(e.code, ApiErrorCode::NotOwner),
            other => panic!("expected NotOwner, got {other:?}"),
        }
        block_on(me.delete_item(ItemKind::KidsPack, &server_id)).unwrap();
        assert!(matches!(
            answer(&mut st, Request::FetchKidsPack(server_id.clone())),
            Response::KidsPackFailed { .. }
        ));
        assert!(matches!(
            answer(
                &mut st,
                Request::DeleteItem {
                    kind: ItemKind::KidsPack,
                    id: server_id
                }
            ),
            Response::Failed { op: Op::Delete, .. }
        ));
    }

    #[test]
    fn hostile_ids_and_unfinished_drafts_are_refused() {
        // No server: a bad id must fail before any request.
        let client = Client::new("http://127.0.0.1:1".into(), None);
        let root = tempfile::tempdir().unwrap();
        for bad in [
            "../../x/aaaaaaaa",
            "alice/../../settings",
            "alice/aaaa/aaaa",
            "Alice/aaaaaaaa",
            "al\\ice/aaaaaaaa",
            "alice/aaaaaaaa?x=1",
            "aaaaaaaa",
        ] {
            assert!(
                matches!(
                    block_on(kids::fetch(&client, bad)),
                    Err(ClientError::BadResponse(_))
                ),
                "{bad}"
            );
            assert!(kids::add(&[root.path().into()], bad, 1, &pack("T")).is_err());
            assert_eq!(kids::installed(root.path(), bad), None);
        }
        assert_eq!(std::fs::read_dir(root.path()).unwrap().count(), 0);
        let mut unfinished = pack("T");
        unfinished.stones[0].notes.clear();
        kids_packs::save_draft(root.path(), &unfinished).unwrap();
        assert!(share::prepare_kids_share(root.path(), ID).is_err());
    }
}

const PLUGIN: &str = r#"(format: 1, id: "my-keys", name: "My keys", keyboard: "Lumina",
    body: Blocks((light: [Fixed(144), Key, Fixed(127)], dark: Own([Fixed(128), Key, Fixed(0)]),
    palette: [])))"#;

#[test]
fn light_plugin_share_list_download_report() {
    use community_proto::api::{Report, ReportReason};
    let srv = start_server(|_| {});
    let me = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(me.create_account("alice", None)).unwrap();

    let item = block_on(super::share::run_share(
        &me,
        super::share::ShareItem::LightPlugin(PLUGIN.as_bytes().to_vec()),
        &super::share::light_plugin_meta(true),
    ))
    .unwrap();
    assert_eq!(item.kind, ItemKind::LightPlugin);
    assert_eq!(item.id, "alice/my-keys");
    assert_eq!(
        (item.title.as_str(), item.subtitle.as_str()),
        ("My keys", "Lumina")
    );
    assert_eq!(item.tags, ["blocks"]);

    let query = ListQuery {
        q: Some("lumina".into()),
        ..Default::default()
    };
    let page = block_on(me.list(ItemKind::LightPlugin, &query)).unwrap();
    assert_eq!(page.items, vec![item.clone()]);
    assert_eq!(
        block_on(me.download(ItemKind::LightPlugin, &item.id)).unwrap(),
        PLUGIN.as_bytes()
    );
    block_on(me.report(&Report {
        kind: ItemKind::LightPlugin,
        id: item.id,
        reason: ReportReason::Broken,
        note: None,
    }))
    .unwrap();
}

#[test]
fn worker_fetches_a_light_plugin_without_installing_it() {
    use super::{CommunityState, Request, Response};
    let srv = start_server(|_| {});
    let me = Client::new(srv.url.clone(), Some(Identity::generate()));
    block_on(me.create_account("alice", None)).unwrap();
    block_on(me.share(
        ItemKind::LightPlugin,
        PLUGIN.as_bytes().to_vec(),
        &super::share::light_plugin_meta(true),
    ))
    .unwrap();

    let base = tempfile::tempdir().unwrap();
    let mut st = CommunityState::new(
        Some(srv.url.as_str()),
        base.path().join("lib.db"),
        Some(base.path().to_path_buf()),
    );
    st.submit(Request::LightPluginFile {
        id: "alice/my-keys".into(),
        version: 1,
    });
    let got = wait_for(&mut st, |st| st.poll().pop());
    match got {
        Response::LightPluginFile { id, version, text } => {
            assert_eq!((id.as_str(), version), ("alice/my-keys", 1));
            assert_eq!(text, PLUGIN);
        }
        _ => panic!("expected the plug-in's text"),
    }
    assert!(std::fs::read_dir(base.path()).unwrap().all(|e| {
        let name = e.unwrap().file_name();
        !name.to_string_lossy().contains("light")
    }));
}

#[test]
fn a_shared_light_plugin_is_listed_fetched_installed_and_then_updated() {
    use super::{CommunityState, Request, Response};
    use crate::scene::community::list::{ListState, RowStatus};
    use crate::scene::community::plugins::{AddForm, PluginShareForm};
    use light_plugins::LightPlugin;

    let srv = start_server(|_| {});
    let base = tempfile::tempdir().unwrap();
    let db = base.path().join("lib.db");
    rusqlite::Connection::open(&db)
        .unwrap()
        .execute_batch(super::local::SCHEMA)
        .unwrap();
    let mut st = CommunityState::new(Some(srv.url.as_str()), db, Some(base.path().to_path_buf()));
    let ask = |st: &mut CommunityState, r: Request| {
        st.submit(r);
        wait_for(st, |st| st.poll().pop())
    };
    assert!(matches!(
        ask(&mut st, Request::CreateAccount("alice".into())),
        Response::Account { .. }
    ));

    // Share, from the dialog's form.
    let mut plugin = LightPlugin::parse(PLUGIN).unwrap();
    let share = |st: &mut CommunityState, plugin: &LightPlugin| {
        let mut form = PluginShareForm::new("my-keys".into(), plugin.clone(), true);
        form.rights = true;
        match ask(st, form.take_request().unwrap()) {
            Response::Shared(item) => item,
            _ => panic!("not shared"),
        }
    };
    assert_eq!(share(&mut st, &plugin).version, 1);

    let mut list = ListState::new();
    list.set_kind(ItemKind::LightPlugin);
    let load = |st: &mut CommunityState, list: &mut ListState| match ask(st, list.request()) {
        Response::Listed {
            kind,
            page,
            downloaded,
        } => list.apply_page(kind, page, downloaded),
        _ => panic!("no list"),
    };
    load(&mut st, &mut list);
    let item = list.items[0].clone();
    assert_eq!(list.row_status(&item), RowStatus::Download);

    // Fetch, check, install.
    let add = |st: &mut CommunityState, item: ItemSummary, update: bool| {
        let mut form = AddForm::new(item, update);
        match ask(st, form.fetch_request()) {
            Response::LightPluginFile { id, text, .. } => form.receive(&id, text),
            _ => panic!("no file"),
        }
        match ask(st, form.take_install().expect("a good plug-in")) {
            Response::Downloaded { kind, id, version } => (kind, id, version),
            _ => panic!("not installed"),
        }
    };
    let (kind, id, version) = add(&mut st, item, false);
    assert_eq!(
        (kind, id.as_str(), version),
        (ItemKind::LightPlugin, "alice/my-keys", 1)
    );
    let file = base.path().join("light_plugins/alice@my-keys.lightplugin");
    assert_eq!(
        LightPlugin::parse(&std::fs::read_to_string(&file).unwrap()).unwrap(),
        plugin
    );
    load(&mut st, &mut list);
    assert_eq!(list.row_status(&list.items[0]), RowStatus::Downloaded);

    // A new version offers Update, and updating replaces the file.
    plugin.name = "My keys 2".into();
    assert_eq!(share(&mut st, &plugin).version, 2);
    load(&mut st, &mut list);
    assert_eq!(list.row_status(&list.items[0]), RowStatus::Update);
    add(&mut st, list.items[0].clone(), true);
    assert!(
        std::fs::read_to_string(&file)
            .unwrap()
            .contains("My keys 2")
    );
    load(&mut st, &mut list);
    assert_eq!(list.row_status(&list.items[0]), RowStatus::Downloaded);

    // Its page says so itself: no app-wide toast, no library rescan. The one event is the
    // account this test made.
    assert_eq!(st.take_app_events(), vec![super::AppEvent::SignedIn]);

    // Deleted since: it can be added again.
    std::fs::remove_file(&file).unwrap();
    load(&mut st, &mut list);
    assert_eq!(list.row_status(&list.items[0]), RowStatus::Download);
}

#[test]
fn a_request_stays_pending_until_its_answer_is_taken_in() {
    use super::{CommunityState, Op, Request, Response};
    // Nothing listens on this port: `Info` is answered with a failure at once.
    let base = tempfile::tempdir().unwrap();
    let mut st = CommunityState::new(
        Some(closed_url().as_str()),
        base.path().join("l.db"),
        Some(base.path().to_path_buf()),
    );
    st.submit(Request::Info);
    // Without pumping, the answer may already be in the channel, yet it is not taken in.
    std::thread::sleep(Duration::from_millis(200));
    assert!(
        st.busy(),
        "the request is pending until its answer is taken in"
    );
    // Taking the answer in clears the request, and the answer is there for the page.
    st.pump();
    assert!(!st.busy());
    assert!(matches!(
        st.poll().as_slice(),
        [Response::Failed { op: Op::Info, .. }]
    ));
}
