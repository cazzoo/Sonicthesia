//! Temp databases only, and an in-memory server that follows the server's rules.

use super::records::*;
use super::*;
use crate::coach::recorder::{KEEP_RUNS, RunRecorder};
use crate::community::client::{Client, ClientError};
use crate::community::testutil::start_server;
use crate::course::progress::LessonProgress;
use crate::course::smf::Hand;
use crate::progress::challenges::{ChallengeContext, daily_set, swap, week_start, weekly};
use crate::progress::engine::Engine;
use crate::progress::events::ProgressEvent;
use crate::progress::store;
use crate::song_library::database::{SongRepository, SqliteSongRepository};
use community_proto::api::ApiErrorCode;
use community_proto::auth::Identity;
use community_proto::sync::Accepted;
use neothesia_core::config::{Config, NoteNaming, NoteView};
use pollster::block_on;
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Default)]
struct Server {
    records: BTreeMap<(String, String), Record>,
    rev: i64,
    page: usize,
    /// Written by "another computer" just before the next push is judged.
    race: Vec<PushRecord>,
    pushes: Vec<PushRecord>,
    down: bool,
    /// Changes when "another computer" deletes the space.
    epoch: u32,
}

impl Server {
    fn new() -> Self {
        Self {
            page: 500,
            ..Default::default()
        }
    }

    fn write(&mut self, p: &PushRecord) -> i64 {
        self.rev += 1;
        self.records.insert(
            (p.collection.clone(), p.id.clone()),
            Record {
                collection: p.collection.clone(),
                id: p.id.clone(),
                rev: self.rev,
                body: p.body.clone(),
                deleted: p.deleted,
            },
        );
        self.rev
    }

    fn put(&mut self, collection: &str, id: &str, body: &str) {
        self.write(&PushRecord {
            collection: collection.into(),
            id: id.into(),
            base_rev: 0,
            body: body.into(),
            deleted: false,
        });
    }

    fn get(&self, collection: &str, id: &str) -> Option<&Record> {
        self.records.get(&(collection.into(), id.into()))
    }

    fn of(&self, collection: &str) -> Vec<&Record> {
        self.records
            .values()
            .filter(|r| r.collection == collection)
            .collect()
    }
}

impl SyncTransport for Server {
    type Error = String;

    async fn exchange(&mut self, req: &SyncRequest) -> Result<SyncResponse, String> {
        if self.down {
            return Err("offline".into());
        }
        let epoch = self.epoch.to_string();
        if req.epoch.as_ref().map_or(req.since != 0, |e| *e != epoch) {
            return Err("space_reset".into());
        }
        if !req.push.is_empty() {
            for p in std::mem::take(&mut self.race) {
                self.write(&p);
            }
        }
        assert!(req.push.len() <= 500);
        let mut accepted = Vec::new();
        let mut conflicts = Vec::new();
        for p in &req.push {
            let key = (p.collection.clone(), p.id.clone());
            if self.records.get(&key).map_or(0, |r| r.rev) == p.base_rev {
                self.pushes.push(p.clone());
                accepted.push(Accepted {
                    collection: p.collection.clone(),
                    id: p.id.clone(),
                    rev: self.write(p),
                });
            } else {
                conflicts.push(self.records.get(&key).cloned().unwrap_or(Record {
                    collection: p.collection.clone(),
                    id: p.id.clone(),
                    rev: 0,
                    body: String::new(),
                    deleted: false,
                }));
            }
        }
        let skip: BTreeSet<(&str, &str)> = req
            .push
            .iter()
            .map(|p| (p.collection.as_str(), p.id.as_str()))
            .collect();
        let mut changes: Vec<Record> = self
            .records
            .values()
            .filter(|r| r.rev > req.since && !skip.contains(&(&*r.collection, &*r.id)))
            .cloned()
            .collect();
        changes.sort_by_key(|r| r.rev);
        let more = changes.len() > self.page;
        changes.truncate(self.page);
        let rev = if more {
            changes.last().map_or(req.since, |r| r.rev)
        } else {
            self.rev
        };
        Ok(SyncResponse {
            rev,
            epoch,
            accepted,
            conflicts,
            changes,
            more,
        })
    }
}

struct Device {
    dir: tempfile::TempDir,
    repo: SqliteSongRepository,
    conn: Connection,
    prefs: Prefs,
}

const SONGS: [&str; 4] = ["Ode to Joy", "Greensleeves", "Fur Elise", "Gymnopedie"];

impl Device {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lib.db");
        let repo = SqliteSongRepository::new(path.clone()).unwrap();
        let conn = open(&path).unwrap();
        let prefs = Prefs::from_config(&Config::for_tests());
        Self {
            dir,
            repo,
            conn,
            prefs,
        }
    }

    fn with_songs(songs: &[&str]) -> Self {
        let d = Self::new();
        for s in songs {
            d.add_song(s);
        }
        d
    }

    fn path(&self, song: &str) -> PathBuf {
        self.dir.path().join(format!("{song}.mid"))
    }

    fn add_song(&self, song: &str) -> i64 {
        let path = self.path(song);
        std::fs::write(&path, format!("notes of {song}")).unwrap();
        self.conn
            .execute(
                "INSERT INTO songs (file_path, name, difficulty, duration, track_count,
                    note_count, tempo_changes, file_size, file_modified, created_at, indexed_at)
                 VALUES (?1, ?2, 1, 60, 2, 10, 0, 1, 1, 1, 1)",
                rusqlite::params![path.to_string_lossy(), song],
            )
            .unwrap();
        self.conn.last_insert_rowid()
    }

    fn song_id(&self, song: &str) -> i64 {
        self.repo
            .find_song_id_by_path(&self.path(song))
            .unwrap()
            .unwrap()
    }

    fn run(&self, song: &str, started_at: i64) {
        let mut rec = RunRecorder::new(self.path(song).to_string_lossy(), 0.75, true);
        rec.expect(0.1, 60, Hand::Right);
        rec.expect(0.2, 40, Hand::Left);
        rec.hit(60, 0.1, -12.34);
        rec.wrong(61, 0.11);
        let mut run = rec.finish();
        run.started_at = started_at;
        self.repo.save_run(&run).unwrap();
    }

    fn play(&self, song: &str, score: u64, day: i64, started_at: i64) {
        let key = self.path(song).to_string_lossy().into_owned();
        let id = self.song_id(song);
        self.repo
            .save_high_score(id, score, 87.3, 12, (score % 5) as u32, 5, 4, 3, 2)
            .unwrap();
        self.repo
            .update_stats(id, Some(score as f32 / 7.0))
            .unwrap();
        self.run(song, started_at);
        store::touch_song(&self.conn, &key, day).unwrap();
        store::add_xp_event(&self.conn, day, "play", &key, 10, started_at).unwrap();
        let mut days = store::load_days(&self.conn).unwrap();
        let row = days.entry(day).or_default();
        row.active_secs += 61.7;
        store::save_day(&self.conn, day, row).unwrap();
        let notes = store::get_state(&self.conn, "stat:notes_hit").unwrap();
        store::set_state(&self.conn, "stat:notes_hit", notes.unwrap_or(0) + 3).unwrap();
    }

    fn sync(&mut self, server: &mut Server) -> SyncReport {
        let report = block_on(sync(&self.conn, "player", server, Some(&self.prefs))).unwrap();
        if let Some(p) = &report.prefs {
            self.prefs = p.clone();
        }
        report
    }

    fn records(&self) -> Vec<Record> {
        local_records(&self.conn).unwrap()
    }

    fn count(&self, sql: &str) -> i64 {
        self.conn.query_row(sql, [], |r| r.get(0)).unwrap()
    }

    /// Every table the engine writes, for "nothing changed".
    fn dump(&self) -> Vec<String> {
        let mut out = Vec::new();
        for table in [
            "songs",
            "song_stats",
            "high_scores",
            "runs",
            "run_notes",
            "track_roles",
            "xp_events",
            "streak_days",
            "progress_state",
            "achievement_state",
            "challenge_state",
            "weak_tag_snapshots",
            "lesson_progress",
            "song_first_play",
            "sync_shadow",
        ] {
            let mut stmt = self
                .conn
                .prepare(&format!("SELECT * FROM {table}"))
                .unwrap();
            let n = stmt.column_count();
            let mut rows = stmt.query([]).unwrap();
            let mut lines = Vec::new();
            while let Some(row) = rows.next().unwrap() {
                let cells: Vec<String> = (0..n)
                    .map(|i| format!("{:?}", row.get_ref(i).unwrap()))
                    .collect();
                lines.push(format!("{table}: {}", cells.join(", ")));
            }
            lines.sort();
            out.extend(lines);
        }
        out
    }
}

fn sha(song: &str) -> String {
    community_proto::ids::song_id(format!("notes of {song}").as_bytes())
}

fn assert_converged(devices: &[&Device]) {
    let first = devices[0].records();
    for d in &devices[1..] {
        assert_eq!(d.records(), first);
        assert_eq!(
            store::total_xp(&d.conn).unwrap(),
            store::total_xp(&devices[0].conn).unwrap()
        );
    }
}

#[test]
fn two_computers_that_play_different_songs_converge() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&SONGS);
    let mut b = Device::with_songs(&SONGS);
    a.play("Ode to Joy", 900, 10, 1000);
    a.play("Greensleeves", 400, 10, 1001);
    a.repo
        .save_track_roles(&a.path("Ode to Joy"), &[midi_file::TrackRole::Left])
        .unwrap();
    b.play("Fur Elise", 700, 11, 1002);
    a.sync(&mut server);
    let report = b.sync(&mut server);
    assert!(report.applied.changed > 0);
    a.sync(&mut server);
    assert_converged(&[&a, &b]);
    assert_eq!(store::total_xp(&a.conn).unwrap(), 30);
    assert_eq!(b.count("SELECT COUNT(*) FROM high_scores"), 3);
    assert_eq!(
        b.repo.track_roles(&b.path("Ode to Joy")),
        Some(vec![midi_file::TrackRole::Left])
    );
    // The run's notes came across.
    let key = b.path("Ode to Joy").to_string_lossy().into_owned();
    let run = &b.repo.recent_runs(&key, 1).unwrap()[0];
    assert_eq!((run.notes.len(), run.speed), (2, 0.75));
    assert_eq!(run.notes[1].hand, Hand::Left);
    assert_eq!(run.notes[0].wrong_near, 1);
    // The library shows the pulled best.
    let song = b.repo.get_song(b.song_id("Ode to Joy")).unwrap().unwrap();
    assert_eq!((song.play_count, song.best_stars), (1, 0));
    let song = b.repo.get_song(b.song_id("Greensleeves")).unwrap().unwrap();
    assert_eq!(song.best_score, Some(400.0f32 / 7.0));

    // Nothing left to say, on either side.
    for d in [&mut a, &mut b] {
        let report = d.sync(&mut server);
        assert_eq!((report.pushed, report.applied.changed), (0, 0));
    }

    // No path of either computer ever left it.
    for r in server.records.values() {
        for d in [&a, &b] {
            let dir = d.dir.path().to_string_lossy().into_owned();
            assert!(!r.body.contains(&dir), "{}", r.body);
        }
    }
}

#[test]
fn what_the_game_records_syncs() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&SONGS);
    let mut b = Device::with_songs(&SONGS);
    let key = a.path("Ode to Joy").to_string_lossy().into_owned();
    let now = 1_800_000_000;
    let mut engine = Engine::open(open(&a.dir.path().join("lib.db")).unwrap(), now, 0).unwrap();
    engine.handle(
        ProgressEvent::RunFinished {
            song_key: key,
            timed: true,
            active_secs: 400.0,
            notes_played: 60,
            notes_hit: 60,
            accuracy: 1.0,
            max_streak: 60,
            perfect: true,
            at_full_speed: true,
            speed: 1.0,
            devices: Vec::new(),
        },
        now,
    );
    a.sync(&mut server);
    b.sync(&mut server);
    a.sync(&mut server);
    assert_converged(&[&a, &b]);
    let theirs = Engine::open(open(&b.dir.path().join("lib.db")).unwrap(), now, 0).unwrap();
    assert_eq!(theirs.snapshot().total_xp, engine.snapshot().total_xp);
    assert_eq!(theirs.snapshot().daily, engine.snapshot().daily);
    assert_eq!(theirs.snapshot().streak, engine.snapshot().streak);
    assert_eq!(
        theirs.snapshot().achievements,
        engine.snapshot().achievements
    );
    assert!(b.count("SELECT COUNT(*) FROM achievement_state WHERE silent = 1") > 0);
}

#[test]
fn applying_twice_changes_nothing() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&SONGS);
    let b = Device::with_songs(&SONGS);
    a.play("Ode to Joy", 900, 10, 1000);
    a.sync(&mut server);
    let records: Vec<Record> = server.records.values().cloned().collect();
    store_changes(&b.conn, &records).unwrap();
    assert!(apply(&b.conn).unwrap().changed > 0);
    let after = b.dump();
    assert_eq!(apply(&b.conn).unwrap(), Applied::default());
    store_changes(&b.conn, &records).unwrap();
    assert_eq!(apply(&b.conn).unwrap(), Applied::default());
    assert_eq!(b.dump(), after);
}

#[test]
fn a_missing_songs_scores_wait_and_then_appear() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    let mut b = Device::new();
    a.play("Ode to Joy", 900, 10, 1000);
    a.sync(&mut server);
    let report = b.sync(&mut server);
    // score, run and song statistics.
    assert_eq!(report.applied.waiting, 3);
    assert_eq!(report.pushed, 0);
    assert_eq!(b.count("SELECT COUNT(*) FROM high_scores"), 0);
    let before = server.records.clone();
    assert_eq!(b.sync(&mut server).pushed, 0);
    assert_eq!(
        server.records, before,
        "nothing pushed back empty or deleted"
    );

    b.add_song("Ode to Joy");
    let report = b.sync(&mut server);
    assert_eq!((report.applied.waiting, report.pushed), (0, 0));
    assert_eq!(b.count("SELECT COUNT(*) FROM high_scores"), 1);
    assert_eq!(b.count("SELECT COUNT(*) FROM runs"), 1);
    assert_eq!(b.count("SELECT play_count FROM song_stats"), 1);
    assert_converged(&[&a, &b]);
}

#[test]
fn two_paths_of_one_song_merge_and_both_get_it() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    let mut b = Device::with_songs(&["Ode to Joy"]);
    let copy = b.dir.path().join("copy.mid");
    std::fs::write(&copy, "notes of Ode to Joy").unwrap();
    b.conn
        .execute(
            "INSERT INTO songs (file_path, name, difficulty, duration, track_count, note_count,
                tempo_changes, file_size, file_modified, created_at, indexed_at)
             VALUES (?1, 'Ode to Joy', 1, 60, 2, 10, 0, 1, 1, 1, 1)",
            [copy.to_string_lossy()],
        )
        .unwrap();
    a.play("Ode to Joy", 900, 10, 1000);
    a.sync(&mut server);
    b.sync(&mut server);
    assert_eq!(
        b.count("SELECT COUNT(*) FROM song_stats WHERE play_count = 1"),
        2
    );
    assert_eq!(b.count("SELECT COUNT(*) FROM high_scores"), 1);
    assert_eq!(b.sync(&mut server).pushed, 0);
    a.sync(&mut server);
    assert_converged(&[&a, &b]);
}

#[test]
fn the_sixth_run_of_a_song_retires_the_oldest() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    let mut b = Device::with_songs(&["Ode to Joy"]);
    for at in 1..=5 {
        a.run("Ode to Joy", at);
    }
    a.sync(&mut server);
    b.sync(&mut server);
    b.run("Ode to Joy", 6);
    b.sync(&mut server);
    let live = |s: &Server| s.of("run").iter().filter(|r| !r.deleted).count();
    assert_eq!((live(&server), server.of("run").len()), (5, 6));
    let gone = server.of("run").into_iter().find(|r| r.deleted).unwrap();
    let gone_uid = gone.id.clone();
    a.sync(&mut server);
    assert_converged(&[&a, &b]);
    // Both keep their own history; the retired run is never brought back.
    assert_eq!(a.count("SELECT COUNT(*) FROM runs"), 6);
    assert_eq!(a.sync(&mut server).pushed, 0);
    assert_eq!(b.sync(&mut server).pushed, 0);
    assert!(server.get("run", &gone_uid).unwrap().deleted);

    // A computer that prunes or loses a pulled run does not push it again.
    b.conn
        .execute_batch("DELETE FROM run_notes; DELETE FROM runs")
        .unwrap();
    assert_eq!(b.sync(&mut server).pushed, 0);
    assert_eq!(live(&server), 5);
}

#[test]
fn old_local_runs_are_not_pushed_and_pulled_ones_are_pruned_like_local_ones() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    let mut b = Device::with_songs(&["Ode to Joy"]);
    for at in 0..KEEP_RUNS as i64 {
        a.run("Ode to Joy", 100 + at);
    }
    a.sync(&mut server);
    assert_eq!(server.of("run").len(), 5);
    for at in 0..KEEP_RUNS as i64 {
        b.run("Ode to Joy", 500 + at);
    }
    b.sync(&mut server);
    assert_eq!(b.count("SELECT COUNT(*) FROM runs"), KEEP_RUNS as i64);
    assert_eq!(b.sync(&mut server).pushed, 0);
    a.sync(&mut server);
    assert_eq!(a.sync(&mut server).pushed, 0);
    assert_converged(&[&a, &b]);
}

#[test]
fn a_deleted_record_stays_deleted() {
    let mut server = Server::new();
    let mut a = Device::new();
    store::save_unlocked(&a.conn, "first", 5, false).unwrap();
    a.sync(&mut server);
    let rec = server.get("achievement", "first").unwrap().clone();
    server.write(&PushRecord {
        collection: rec.collection,
        id: rec.id,
        base_rev: rec.rev,
        body: String::new(),
        deleted: true,
    });
    a.sync(&mut server);
    assert_eq!(a.sync(&mut server).pushed, 0);
    assert!(server.get("achievement", "first").unwrap().deleted);
}

#[test]
fn unreadable_records_are_skipped_and_never_written_over() {
    let mut server = Server::new();
    server.put("achievement", "bad", "not json");
    server.put("achievement", "good", r#"{"unlocked_at":3}"#);
    server.put("stat", "wrong", r#"{"value":"ten"}"#);
    server.put("prefs", "main", "{}");
    server.put("hologram", "x", r#"{"a":1}"#);
    let mut a = Device::new();
    store::set_state(&a.conn, "stat:wrong", 4).unwrap();
    store::save_unlocked(&a.conn, "bad", 1, false).unwrap();
    let report = a.sync(&mut server);
    assert_eq!(report.applied.changed, 1);
    assert_eq!(report.applied.waiting, 4);
    assert_eq!((report.pushed, report.prefs), (0, None));
    assert_eq!(server.get("achievement", "bad").unwrap().body, "not json");
    assert_eq!(server.get("prefs", "main").unwrap().body, "{}");
    assert!(server.get("hologram", "x").is_some());
    assert_eq!(
        a.count("SELECT COUNT(*) FROM achievement_state WHERE id = 'good'"),
        1
    );
}

#[test]
fn fields_from_a_newer_version_are_kept() {
    let mut server = Server::new();
    server.put("stat", "n", r#"{"value":1,"colour":"red","ratio":0.1}"#);
    let mut a = Device::new();
    a.sync(&mut server);
    assert_eq!(a.sync(&mut server).pushed, 0);
    store::set_state(&a.conn, "stat:n", 9).unwrap();
    a.sync(&mut server);
    assert_eq!(
        server.get("stat", "n").unwrap().body,
        r#"{"value":9,"colour":"red","ratio":0.1}"#
    );
}

#[test]
fn a_failure_during_apply_changes_nothing() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    let b = Device::with_songs(&["Ode to Joy"]);
    a.play("Ode to Joy", 900, 10, 1000);
    a.sync(&mut server);
    let records: Vec<Record> = server.records.values().cloned().collect();
    store_changes(&b.conn, &records).unwrap();
    // `xp` is applied last of the collections: the others were written by then.
    b.conn
        .execute_batch(
            "CREATE TRIGGER fail BEFORE INSERT ON xp_events
             BEGIN SELECT RAISE(ABORT, 'disk on fire'); END",
        )
        .unwrap();
    let before = b.dump();
    assert!(apply(&b.conn).is_err());
    assert_eq!(b.dump(), before);
    b.conn.execute_batch("DROP TRIGGER fail").unwrap();
    assert!(apply(&b.conn).unwrap().changed > 0);
}

#[test]
fn pages_and_a_race_with_another_computer_lose_nothing() {
    let mut server = Server::new();
    server.page = 3;
    for i in 0..20 {
        server.put("stat", &format!("s{i}"), r#"{"value":2}"#);
    }
    let mut a = Device::new();
    store::set_state(&a.conn, "stat:mine", 1).unwrap();
    server.race = vec![PushRecord {
        collection: "stat".into(),
        id: "mine".into(),
        base_rev: 0,
        body: r#"{"value":7}"#.into(),
        deleted: false,
    }];
    let report = a.sync(&mut server);
    assert_eq!(
        a.count("SELECT COUNT(*) FROM progress_state WHERE key LIKE 'stat:%'"),
        21
    );
    assert_eq!(store::get_state(&a.conn, "stat:mine").unwrap(), Some(7));
    assert!(report.pulled >= 21);
    assert_eq!(a.sync(&mut server).pushed, 0);
}

#[test]
fn an_offline_sync_fails_and_the_next_one_carries_on() {
    let mut server = Server::new();
    let mut a = Device::new();
    store::set_state(&a.conn, "stat:n", 1).unwrap();
    server.down = true;
    assert!(matches!(
        block_on(sync(&a.conn, "player", &mut server, None)),
        Err(SyncError::Transport(_))
    ));
    server.down = false;
    assert_eq!(a.sync(&mut server).pushed, 2);
}

#[test]
fn another_account_starts_over() {
    let mut server = Server::new();
    let mut a = Device::new();
    store::set_state(&a.conn, "stat:n", 1).unwrap();
    a.sync(&mut server);
    assert!(!server_records(&a.conn).unwrap().is_empty());
    let mut other = Server::new();
    let report = block_on(sync(&a.conn, "someone else", &mut other, None)).unwrap();
    assert_eq!(report.pushed, 1, "everything is new to that account");
    assert_eq!(other.of("stat").len(), 1);
}

#[test]
fn a_course_is_asked_for_until_it_is_downloaded() {
    use community_proto::api::ItemKind;
    let mut server = Server::new();
    server.put("course", "bob/scales", r#"{"version":2}"#);
    let mut a = Device::new();
    let report = a.sync(&mut server);
    assert_eq!(report.applied.missing_courses, ["bob/scales"]);
    crate::community::local::mark_downloaded(
        &a.conn,
        ItemKind::Course,
        "bob/scales",
        2,
        "bob__scales.ron",
    )
    .unwrap();
    let report = a.sync(&mut server);
    assert_eq!(report.applied, Applied::default());
}

#[test]
fn preferences_merge_three_ways() {
    let mut server = Server::new();
    let mut a = Device::new();
    let mut b = Device::new();
    a.prefs.ui_theme = "light".into();
    a.sync(&mut server);
    // First sync of a linked computer: the server's value wins.
    b.prefs.ui_theme = "high_contrast".into();
    b.sync(&mut server);
    assert_eq!(b.prefs.ui_theme, "light");
    // One side changed.
    b.prefs.naming = NoteNaming::Solfege;
    b.sync(&mut server);
    a.sync(&mut server);
    assert_eq!(a.prefs.naming, NoteNaming::Solfege);
    // Both changed: this computer wins, and the other follows.
    a.prefs.text_scale = 115;
    b.prefs.text_scale = 130;
    a.sync(&mut server);
    b.sync(&mut server);
    assert_eq!(b.prefs.text_scale, 130);
    a.sync(&mut server);
    assert_eq!(a.prefs, b.prefs);
    assert_eq!(a.sync(&mut server).pushed, 0);
}

#[test]
fn preferences_go_through_the_config() {
    let mut config = Config::for_tests();
    let mut wanted = Prefs::from_config(&config);
    wanted.ui_theme = "light".into();
    wanted.text_scale = 130;
    wanted.reduce_motion = true;
    wanted.note_labels = !wanted.note_labels;
    wanted.naming = NoteNaming::German;
    wanted.piano_theme = "Neon".into();
    wanted.note_colours = neothesia_core::config::NoteColours::PerNote;
    wanted.animation_speed = 512.5;
    wanted.library_view = Some("list".into());
    wanted.library_sort = Some("title".into());
    wanted.note_view = Some(NoteView::Sheet);
    wanted.apply_to(&mut config);
    assert_eq!(Prefs::from_config(&config), wanted);
}

#[test]
fn preferences_written_before_the_note_views_keep_this_computers() {
    let mut server = Server::new();
    let mut a = Device::new();
    a.prefs.ui_theme = "light".into();
    a.sync(&mut server);
    let mut old: serde_json::Value =
        serde_json::from_str(&server.get("prefs", "main").unwrap().body).unwrap();
    old.as_object_mut().unwrap().remove("note_view").unwrap();
    server.put("prefs", "main", &old.to_string());

    let mut b = Device::new();
    b.prefs.note_view = Some(NoteView::Highway);
    b.sync(&mut server);
    assert_eq!(b.prefs.ui_theme, "light", "the old record still loads");
    assert_eq!(b.prefs.note_view, Some(NoteView::Highway));
    assert_eq!(b.sync(&mut server).pushed, 0);
    // The record now carries the view, and a third computer takes it.
    let mut c = Device::new();
    c.sync(&mut server);
    assert_eq!(c.prefs.note_view, Some(NoteView::Highway));
}

#[test]
fn an_older_database_gets_ids_and_hand_times() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.db");
    {
        let c = Connection::open(&path).unwrap();
        c.execute_batch(
            "CREATE TABLE schema_version (version INTEGER PRIMARY KEY);
             INSERT INTO schema_version VALUES (11);
             CREATE TABLE xp_events (id INTEGER PRIMARY KEY, xp INTEGER);
             CREATE TABLE high_scores (id INTEGER PRIMARY KEY);
             CREATE TABLE runs (id INTEGER PRIMARY KEY);
             CREATE TABLE track_roles (song_key TEXT PRIMARY KEY, roles TEXT NOT NULL);
             INSERT INTO track_roles VALUES ('/a.mid', 'RL');
             INSERT INTO xp_events (xp) VALUES (1), (2);",
        )
        .unwrap();
    }
    let repo = SqliteSongRepository::new(path).unwrap();
    let c = repo.connection().unwrap();
    let one = |sql: &str| -> i64 { c.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(one("SELECT version FROM schema_version"), 12);
    assert_eq!(one("SELECT changed_at FROM track_roles"), 0);
    shadow::fill_uids(&c).unwrap();
    assert_eq!(
        one("SELECT COUNT(DISTINCT uid) FROM xp_events WHERE length(uid) = 16"),
        2
    );
    assert!(
        c.execute("UPDATE xp_events SET uid = 'same'", []).is_err(),
        "unique"
    );
    repo.save_track_roles(std::path::Path::new("/a.mid"), &[])
        .unwrap();
    assert!(one("SELECT changed_at FROM track_roles") > 0);
}

/// splitmix64.
struct Rng(u64);

impl Rng {
    fn next(&mut self, n: u64) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        (z ^ (z >> 31)) % n
    }
}

fn random_op(d: &mut Device, rng: &mut Rng, step: i64) {
    let day = 100 + step / 30;
    let song = SONGS[rng.next(3) as usize];
    match rng.next(9) {
        0 | 1 => d.play(song, rng.next(1000), day, 1000 + step),
        2 => {
            use midi_file::TrackRole::*;
            let roles = [[Right, Left], [Left, Right], [Both, Auto]];
            d.repo
                .save_track_roles(&d.path(song), &roles[rng.next(3) as usize])
                .unwrap();
        }
        3 => store::save_unlocked(
            &d.conn,
            &format!("a{}", rng.next(5)),
            rng.next(1000) as i64,
            false,
        )
        .unwrap(),
        4 => {
            let mut p = LessonProgress::new("course", &format!("l{}", rng.next(4)));
            p.best_stars = rng.next(4) as u8;
            p.best_accuracy = rng.next(1000) as f32 / 997.0;
            p.attempts = rng.next(9) as u32;
            p.skipped = rng.next(3) == 0;
            p.last_day = day - rng.next(3) as i64;
            p.review_step = rng.next(5) as u8;
            p.due_day = p.last_day + rng.next(30) as i64;
            d.repo.save_lesson_progress(&p).unwrap();
        }
        5 => {
            let tag = format!("t{}", rng.next(3));
            store::set_weak_tag(&d.conn, &tag, rng.next(1000) as i64, rng.next(40) as u32).unwrap();
        }
        6 => {
            // As the engine does: a new set on a new day, then progress and maybe a swap.
            let ctx = ChallengeContext {
                level: rng.next(20) as u32,
                weak_tag: (rng.next(3) == 0).then(|| "leap".to_string()),
                has_course_progress: true,
                has_songs: true,
            };
            let mut set = store::load_challenges(&d.conn, false).unwrap();
            if set.first().is_none_or(|c| c.day < day) {
                set = daily_set(day, &ctx, 1);
                let w = weekly(week_start(day), &ctx, 1);
                let old = store::load_challenges(&d.conn, true).unwrap();
                if old.first().is_none_or(|c| c.day < w.day) {
                    store::replace_challenges(&d.conn, true, &[w]).unwrap();
                }
            }
            if rng.next(4) == 0 {
                swap(&mut set, rng.next(3) as usize, &ctx, 1);
            }
            if let Some(c) = set.get_mut(rng.next(3) as usize) {
                c.progress = c.progress.max(rng.next(50) as u32);
                c.done |= rng.next(4) == 0;
            }
            store::replace_challenges(&d.conn, false, &set).unwrap();
        }
        7 => {
            for key in [
                "streak_current",
                "streak_longest",
                "freezes",
                "last_eval_day",
            ] {
                store::set_state(&d.conn, key, rng.next(20) as i64).unwrap();
            }
        }
        _ => match rng.next(3) {
            0 => d.prefs.ui_theme = ["dark", "light"][rng.next(2) as usize].into(),
            1 => d.prefs.reduce_motion = rng.next(2) == 0,
            _ => d.prefs.animation_speed = 100.0 + rng.next(900) as f32 / 3.0,
        },
    }
}

#[test]
fn random_operations_on_three_computers_converge() {
    for seed in [1u64, 2, 3] {
        let mut rng = Rng(seed);
        let mut server = Server::new();
        server.page = 7;
        let mut devices = [
            Device::with_songs(&SONGS[..3]),
            Device::with_songs(&SONGS[..3]),
            // Gets the third song late.
            Device::with_songs(&SONGS[..2]),
        ];
        let mut late = false;
        for step in 0..200 {
            let i = rng.next(3) as usize;
            if i == 2 && step >= 120 && !late {
                devices[2].add_song(SONGS[2]);
                late = true;
            }
            if rng.next(8) == 0 {
                devices[i].sync(&mut server);
            } else if i == 2 && !late {
                // Cannot play what it lacks.
                store::save_unlocked(&devices[2].conn, "early", step, false).unwrap();
            } else {
                random_op(&mut devices[i], &mut rng, step);
            }
        }
        if !late {
            devices[2].add_song(SONGS[2]);
        }
        for _ in 0..3 {
            for d in &mut devices {
                d.sync(&mut server);
            }
        }
        let [a, b, c] = &mut devices;
        assert_converged(&[a, b, c]);
        for collection in [
            "xp",
            "score",
            "run",
            "song",
            "hands",
            "streak_day",
            "streak",
            "stat",
            "achievement",
            "challenge",
            "weak_tag",
            "lesson",
            "prefs",
        ] {
            assert!(!server.of(collection).is_empty(), "{collection}");
        }
        assert!(server.of("run").iter().any(|r| r.deleted), "retired runs");
        assert_eq!(a.prefs, b.prefs, "seed {seed}");
        assert_eq!(a.prefs, c.prefs, "seed {seed}");
        let rev = server.rev;
        for d in [a, b, c] {
            let report = d.sync(&mut server);
            assert_eq!(
                (report.pushed, report.applied.changed),
                (0, 0),
                "seed {seed}"
            );
        }
        assert_eq!(server.rev, rev);
    }
}

fn extra(rng: &mut Rng) -> Extra {
    (0..rng.next(3))
        .map(|_| (format!("k{}", rng.next(3)), rng.next(3).into()))
        .collect()
}

fn opt(rng: &mut Rng) -> Option<i64> {
    (rng.next(3) != 0).then(|| rng.next(3) as i64)
}

fn random_bodies(rng: &mut Rng) -> Vec<Body> {
    let mut n = |m: u64| rng.next(m) as i64;
    let stats = |n: &mut dyn FnMut(u64) -> i64, rng: &mut Rng| SongStats {
        play_count: n(3),
        best_score: opt(rng).map(|v| v as f64 / 3.0),
        best_stars: n(3),
        best_streak: n(3),
        last_played: opt(rng),
        last_score: opt(rng).map(|v| v as f64 / 7.0),
        first_played: opt(rng),
        first_day: opt(rng),
        last_day: opt(rng),
        extra: extra(rng),
    };
    let mut r2 = Rng(n(1 << 30) as u64);
    let song = stats(&mut n, &mut r2);
    let e = |r: &mut Rng| extra(r);
    vec![
        Body::Song(song),
        Body::Hands(Hands {
            roles: ["R", "L"][n(2) as usize].into(),
            changed_at: n(3),
            extra: e(&mut r2),
        }),
        Body::StreakDay(StreakDay {
            day: 1,
            active_secs: n(3) as f64 / 3.0,
            practice_done: n(2) == 0,
            lessons: n(3),
            new_stars: n(3),
            extra: e(&mut r2),
        }),
        Body::Streak(Streak {
            current: n(3),
            longest: n(3),
            freezes: n(3),
            earn_counter: n(3),
            last_eval_day: opt(&mut r2),
            max_day: opt(&mut r2),
            extra: e(&mut r2),
        }),
        Body::Stat(Stat {
            value: n(3),
            extra: e(&mut r2),
        }),
        Body::Achievement(Achievement {
            unlocked_at: n(3),
            extra: e(&mut r2),
        }),
        Body::Challenge(Challenge {
            kind: ["play_minutes", "earn_stars"][n(2) as usize].into(),
            target: n(2),
            progress: n(3),
            reward: n(2),
            day: n(2),
            weekly: n(2) == 0,
            done: n(2) == 0,
            swapped: n(2) == 0,
            pos: n(2),
            extra: e(&mut r2),
        }),
        Body::WeakTag(WeakTag {
            since: n(3),
            notes: n(3),
            extra: e(&mut r2),
        }),
        Body::Lesson(Lesson {
            course_id: "c".into(),
            lesson_id: "l".into(),
            best_stars: n(3),
            best_accuracy: n(3) as f64 / 3.0,
            attempts: n(3),
            skipped: n(2) == 0,
            last_day: n(2),
            review_step: n(3),
            due_day: n(3),
            extra: e(&mut r2),
        }),
        Body::Course(Course {
            version: n(3),
            extra: e(&mut r2),
        }),
        Body::Xp(Xp {
            day: n(2),
            kind: "play".into(),
            key: "sha:x".into(),
            xp: n(2),
            ts: n(2),
            extra: e(&mut r2),
        }),
    ]
}

#[test]
fn merges_are_commutative_associative_and_idempotent() {
    let mut rng = Rng(42);
    for _ in 0..500 {
        let (a, b, c) = (
            random_bodies(&mut rng),
            random_bodies(&mut rng),
            random_bodies(&mut rng),
        );
        for ((a, b), c) in a.iter().zip(&b).zip(&c) {
            let ab = Body::merge(a, b);
            assert_eq!(ab, Body::merge(b, a), "{a:?} {b:?}");
            assert_eq!(
                Body::merge(&ab, c),
                Body::merge(a, &Body::merge(b, c)),
                "{a:?} {b:?} {c:?}"
            );
            assert_eq!(&Body::merge(a, a), a);
            assert_eq!(Body::merge(&ab, a), ab);
            // And equality survives the wire.
            let back = Body::parse(ab.collection(), &ab.to_json())
                .unwrap()
                .unwrap();
            assert_eq!(back, ab);
        }
    }
}

#[test]
fn floats_come_back_from_json_exactly() {
    let mut rng = Rng(7);
    for _ in 0..2000 {
        let accuracy = f64::from_bits(rng.next(u64::MAX) >> 2);
        let speed = f32::from_bits(rng.next(0x7F00_0000) as u32);
        let text = serde_json::to_string(&(accuracy, speed)).unwrap();
        assert_eq!(
            serde_json::from_str::<(f64, f32)>(&text).unwrap(),
            (accuracy, speed)
        );
    }
}

#[test]
fn packed_notes_round_trip() {
    let notes = [PackedNote {
        time_s: 12.345,
        pitch: 108,
        left: true,
        hit: true,
        timing_ms: -199.9,
        wrong_near: 255,
    }];
    let text = pack_notes(&notes);
    assert_eq!(text.len(), 12, "9 bytes");
    assert_eq!(unpack_notes(&text).unwrap(), notes);
    assert_eq!(unpack_notes("AAAA"), None);
}

#[test]
fn a_deleted_space_is_not_filled_again_by_itself() {
    let mut server = Server::new();
    let mut a = Device::with_songs(&["Ode to Joy"]);
    a.play("Ode to Joy", 900, 1, 100);
    a.sync(&mut server);
    server.records.clear();
    server.rev = 0;
    server.epoch += 1;
    let again = block_on(sync(&a.conn, "player", &mut server, None));
    assert!(matches!(again, Err(SyncError::Transport(e)) if e == "space_reset"));
    assert!(server.records.is_empty());
    // Asked again, the worker forgets what the server had.
    reset(&a.conn).unwrap();
    assert!(a.sync(&mut server).pushed > 0);
}

struct Http<'a>(&'a Client);

impl SyncTransport for Http<'_> {
    type Error = ClientError;

    async fn exchange(&mut self, req: &SyncRequest) -> Result<SyncResponse, ClientError> {
        self.0.sync(req).await
    }
}

#[test]
fn two_computers_converge_through_the_real_server() {
    let srv = start_server(|_| {});
    // One client for both: two with one key could sign the same request twice.
    let client = Client::new(srv.url.clone(), Some(Identity::generate()));
    let account = block_on(client.create_account("Alice", None))
        .unwrap()
        .public_key;
    let run = |d: &Device| block_on(sync(&d.conn, &account, &mut Http(&client), None));

    let a = Device::with_songs(&["Ode to Joy", "Greensleeves"]);
    let b = Device::with_songs(&["Ode to Joy", "Greensleeves"]);
    a.play("Ode to Joy", 900, 1, 100);
    b.play("Greensleeves", 700, 2, 200);
    b.play("Ode to Joy", 500, 2, 300);
    assert!(run(&a).unwrap().pushed > 0);
    assert!(run(&b).unwrap().pushed > 0);
    run(&a).unwrap();
    assert_converged(&[&a, &b]);
    assert_eq!(run(&a).unwrap().pushed, 0);
    assert_eq!(run(&b).unwrap().pushed, 0);

    block_on(client.delete_space()).unwrap();
    match run(&a) {
        Err(SyncError::Transport(ClientError::Api(e))) => {
            assert_eq!(e.code, ApiErrorCode::SpaceReset)
        }
        other => panic!("expected SpaceReset, got {other:?}"),
    }
    reset(&a.conn).unwrap();
    assert!(run(&a).unwrap().pushed > 0);
}

/// A [`Server`] that the player outpaces: while the first push is on its way, they play on.
struct Slow<'a> {
    server: &'a mut Server,
    device: &'a Device,
    played: bool,
}

impl SyncTransport for Slow<'_> {
    type Error = String;

    async fn exchange(&mut self, req: &SyncRequest) -> Result<SyncResponse, String> {
        // Nothing of the database is held while a request waits: in a browser the game
        // writes from the same thread and could not wait for a lock.
        let other = Connection::open(self.device.dir.path().join("lib.db")).unwrap();
        other.busy_timeout(std::time::Duration::ZERO).unwrap();
        other.execute_batch("BEGIN EXCLUSIVE; COMMIT").unwrap();
        let answer = self.server.exchange(req).await;
        if !req.push.is_empty() && !self.played {
            self.played = true;
            self.device.play("Ode to Joy", 2000, 2, 500);
        }
        answer
    }
}

#[test]
fn what_changes_while_a_request_is_out_is_not_lost_or_taken_as_sent() {
    let mut server = Server::new();
    let a = Device::with_songs(&["Ode to Joy"]);
    let mut b = Device::with_songs(&["Ode to Joy"]);
    a.play("Ode to Joy", 900, 1, 100);
    let mut slow = Slow {
        server: &mut server,
        device: &a,
        played: false,
    };
    block_on(sync(&a.conn, "player", &mut slow, Some(&a.prefs))).unwrap();
    assert!(slow.played);
    // The run made meanwhile is still here, and the next sync at the latest sends it.
    assert_eq!(a.count("SELECT COUNT(*) FROM high_scores"), 2);
    block_on(sync(&a.conn, "player", &mut server, Some(&a.prefs))).unwrap();
    assert_eq!(server.of("score").len(), 2);
    assert_eq!(server.of("run").len(), 2);
    b.sync(&mut server);
    assert_converged(&[&a, &b]);
    assert_eq!(
        b.count("SELECT CAST(MAX(best_score) AS INTEGER) FROM song_stats"),
        a.count("SELECT CAST(MAX(best_score) AS INTEGER) FROM song_stats")
    );
    assert_eq!(b.count("SELECT MAX(score) FROM high_scores"), 2000);
}
