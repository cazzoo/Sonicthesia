//! SQLite persistence for progression state. Plain functions over a connection.

use super::achievements::Stats;
use super::challenges::{Challenge, ChallengeKind};
use rusqlite::{Connection, OptionalExtension, Result, params};
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;

/// Progression tables. Idempotent; also run by the schema migration.
pub const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS progress_state (
        key TEXT PRIMARY KEY,
        value INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS xp_events (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        day INTEGER NOT NULL,
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        xp INTEGER NOT NULL,
        ts INTEGER NOT NULL
    );
    CREATE INDEX IF NOT EXISTS idx_xp_events_day ON xp_events(day, kind, key);
    CREATE TABLE IF NOT EXISTS streak_days (
        day INTEGER PRIMARY KEY,
        active_secs REAL NOT NULL DEFAULT 0,
        practice_done INTEGER NOT NULL DEFAULT 0,
        lessons INTEGER NOT NULL DEFAULT 0,
        new_stars INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS challenge_state (
        id TEXT PRIMARY KEY,
        kind TEXT NOT NULL,
        target INTEGER NOT NULL,
        progress INTEGER NOT NULL,
        reward INTEGER NOT NULL,
        day INTEGER NOT NULL,
        weekly INTEGER NOT NULL,
        done INTEGER NOT NULL,
        swapped INTEGER NOT NULL,
        pos INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS achievement_state (
        id TEXT PRIMARY KEY,
        unlocked_at INTEGER NOT NULL,
        silent INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS weak_tag_snapshots (
        tag TEXT PRIMARY KEY,
        since INTEGER NOT NULL,
        notes INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS song_first_play (
        song_key TEXT PRIMARY KEY,
        day INTEGER NOT NULL,
        last_day INTEGER NOT NULL
    );
    CREATE TABLE IF NOT EXISTS resume_state (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        song_path TEXT NOT NULL,
        position_secs REAL NOT NULL,
        duration_secs REAL NOT NULL,
        hand TEXT,
        mode TEXT,
        bar_current INTEGER,
        bar_total INTEGER
    );
";

pub fn ensure_schema(conn: &Connection) -> Result<()> {
    conn.execute_batch(SCHEMA)
}

pub fn get_state(conn: &Connection, key: &str) -> Result<Option<i64>> {
    conn.query_row(
        "SELECT value FROM progress_state WHERE key = ?1",
        [key],
        |r| r.get(0),
    )
    .optional()
}

pub fn set_state(conn: &Connection, key: &str, value: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO progress_state (key, value) VALUES (?1, ?2)
         ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        params![key, value],
    )?;
    Ok(())
}

pub fn load_stats(conn: &Connection) -> Result<Stats> {
    let mut stats = Stats::default();
    let mut stmt = conn.prepare("SELECT key, value FROM progress_state WHERE key LIKE 'stat:%'")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
    for row in rows {
        let (k, v) = row?;
        stats.raise(&k["stat:".len()..], v.clamp(0, u32::MAX as i64) as u32);
    }
    Ok(stats)
}

pub fn save_stats(conn: &Connection, stats: &Stats) -> Result<()> {
    for (k, v) in stats.iter() {
        set_state(conn, &format!("stat:{k}"), *v as i64)?;
    }
    Ok(())
}

pub fn add_xp_event(
    conn: &Connection,
    day: i64,
    kind: &str,
    key: &str,
    xp: u32,
    ts: i64,
) -> Result<()> {
    conn.execute(
        "INSERT INTO xp_events (day, kind, key, xp, ts) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![day, kind, key, xp as i64, ts],
    )?;
    Ok(())
}

pub fn count_xp_events(
    conn: &Connection,
    day: Option<i64>,
    kind: &str,
    key: Option<&str>,
) -> Result<u32> {
    conn.query_row(
        "SELECT COUNT(*) FROM xp_events WHERE kind = ?1
         AND (?2 IS NULL OR day = ?2) AND (?3 IS NULL OR key = ?3)",
        params![kind, day, key],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n as u32)
}

pub fn total_xp(conn: &Connection) -> Result<u64> {
    conn.query_row("SELECT COALESCE(SUM(xp), 0) FROM xp_events", [], |r| {
        r.get::<_, i64>(0)
    })
    .map(|n| n.max(0) as u64)
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DayRow {
    pub active_secs: f32,
    pub practice_done: bool,
    pub lessons: u32,
    pub new_stars: u32,
}

pub fn load_days(conn: &Connection) -> Result<BTreeMap<i64, DayRow>> {
    let mut stmt = conn
        .prepare("SELECT day, active_secs, practice_done, lessons, new_stars FROM streak_days")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            DayRow {
                active_secs: r.get::<_, f64>(1)? as f32,
                practice_done: r.get::<_, i64>(2)? != 0,
                lessons: r.get::<_, i64>(3)? as u32,
                new_stars: r.get::<_, i64>(4)? as u32,
            },
        ))
    })?;
    rows.collect()
}

pub fn save_day(conn: &Connection, day: i64, row: &DayRow) -> Result<()> {
    conn.execute(
        "INSERT INTO streak_days (day, active_secs, practice_done, lessons, new_stars)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(day) DO UPDATE SET active_secs = excluded.active_secs,
            practice_done = excluded.practice_done, lessons = excluded.lessons,
            new_stars = excluded.new_stars",
        params![
            day,
            row.active_secs as f64,
            row.practice_done as i64,
            row.lessons as i64,
            row.new_stars as i64
        ],
    )?;
    Ok(())
}

/// Where the player left a song mid-way, for Home's "Continue" card. Single row.
#[derive(Debug, Clone, PartialEq)]
pub struct ResumeRecord {
    pub song_path: PathBuf,
    pub position_secs: f32,
    pub duration_secs: f32,
    pub hand: Option<String>,
    pub mode: Option<String>,
    /// (current bar, total bars), when the song's measures are known.
    pub bar: Option<(u32, u32)>,
}

pub fn save_resume(conn: &Connection, r: &ResumeRecord) -> Result<()> {
    conn.execute(
        "INSERT INTO resume_state (id, song_path, position_secs, duration_secs, hand, mode, bar_current, bar_total)
         VALUES (1, ?1, ?2, ?3, ?4, ?5, ?6, ?7)
         ON CONFLICT(id) DO UPDATE SET song_path = excluded.song_path,
            position_secs = excluded.position_secs, duration_secs = excluded.duration_secs,
            hand = excluded.hand, mode = excluded.mode,
            bar_current = excluded.bar_current, bar_total = excluded.bar_total",
        params![
            r.song_path.to_string_lossy(),
            r.position_secs as f64,
            r.duration_secs as f64,
            r.hand,
            r.mode,
            r.bar.map(|b| b.0 as i64),
            r.bar.map(|b| b.1 as i64),
        ],
    )?;
    Ok(())
}

/// `None` when nothing is saved, or when the table is missing or unreadable.
pub fn load_resume(conn: &Connection) -> Option<ResumeRecord> {
    conn.query_row(
        "SELECT song_path, position_secs, duration_secs, hand, mode, bar_current, bar_total
         FROM resume_state WHERE id = 1",
        [],
        |r| {
            let cur: Option<i64> = r.get(5)?;
            let total: Option<i64> = r.get(6)?;
            Ok(ResumeRecord {
                song_path: PathBuf::from(r.get::<_, String>(0)?),
                position_secs: r.get::<_, f64>(1)? as f32,
                duration_secs: r.get::<_, f64>(2)? as f32,
                hand: r.get(3)?,
                mode: r.get(4)?,
                bar: cur
                    .zip(total)
                    .map(|(c, t)| (c.max(0) as u32, t.max(0) as u32)),
            })
        },
    )
    .ok()
}

pub fn clear_resume(conn: &Connection) -> Result<()> {
    conn.execute("DELETE FROM resume_state", [])?;
    Ok(())
}

/// Forget the record only when it is for `song_path`: another song's "Continue" stays.
pub fn clear_resume_for(conn: &Connection, song_path: &std::path::Path) -> Result<()> {
    conn.execute(
        "DELETE FROM resume_state WHERE song_path = ?1",
        params![song_path.to_string_lossy()],
    )?;
    Ok(())
}

pub fn encode_kind(k: &ChallengeKind) -> String {
    use ChallengeKind::*;
    match k {
        PlayMinutes => "play_minutes".into(),
        FinishLessons => "finish_lessons".into(),
        EarnStars => "earn_stars".into(),
        TodayPractice => "today_practice".into(),
        AccuracyAtFull => "accuracy_full".into(),
        ImprovePassage => "improve_passage".into(),
        RevisitSong => "revisit_song".into(),
        NoteStreak => "note_streak".into(),
        LessonWithTag(t) => format!("tag:{t}"),
        WeekPracticeDays => "week_days".into(),
        WeekStars => "week_stars".into(),
        WeekUnit => "week_unit".into(),
        WeekImprove => "week_improve".into(),
    }
}

pub fn decode_kind(s: &str) -> Option<ChallengeKind> {
    use ChallengeKind::*;
    Some(match s {
        "play_minutes" => PlayMinutes,
        "finish_lessons" => FinishLessons,
        "earn_stars" => EarnStars,
        "today_practice" => TodayPractice,
        "accuracy_full" => AccuracyAtFull,
        "improve_passage" => ImprovePassage,
        "revisit_song" => RevisitSong,
        "note_streak" => NoteStreak,
        "week_days" => WeekPracticeDays,
        "week_stars" => WeekStars,
        "week_unit" => WeekUnit,
        "week_improve" => WeekImprove,
        _ => LessonWithTag(s.strip_prefix("tag:")?.to_string()),
    })
}

/// Replace all stored challenges of one kind (daily or weekly) with `set`.
pub fn replace_challenges(conn: &Connection, weekly: bool, set: &[Challenge]) -> Result<()> {
    conn.execute(
        "DELETE FROM challenge_state WHERE weekly = ?1",
        [weekly as i64],
    )?;
    for (i, c) in set.iter().enumerate() {
        save_challenge(conn, c, i)?;
    }
    Ok(())
}

pub fn save_challenge(conn: &Connection, c: &Challenge, pos: usize) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO challenge_state
         (id, kind, target, progress, reward, day, weekly, done, swapped, pos)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            c.id,
            encode_kind(&c.kind),
            c.target,
            c.progress,
            c.reward,
            c.day,
            c.weekly as i64,
            c.done as i64,
            c.swapped as i64,
            pos as i64
        ],
    )?;
    Ok(())
}

pub fn load_challenges(conn: &Connection, weekly: bool) -> Result<Vec<Challenge>> {
    let mut stmt = conn.prepare(
        "SELECT id, kind, target, progress, reward, day, done, swapped
         FROM challenge_state WHERE weekly = ?1 ORDER BY pos",
    )?;
    let rows = stmt.query_map([weekly as i64], |r| {
        Ok((
            r.get::<_, String>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, u32>(2)?,
            r.get::<_, u32>(3)?,
            r.get::<_, u32>(4)?,
            r.get::<_, i64>(5)?,
            r.get::<_, i64>(6)? != 0,
            r.get::<_, i64>(7)? != 0,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (id, kind, target, progress, reward, day, done, swapped) = row?;
        if let Some(kind) = decode_kind(&kind) {
            out.push(Challenge {
                id,
                kind,
                target,
                progress,
                reward,
                day,
                weekly,
                done,
                swapped,
            });
        }
    }
    Ok(out)
}

pub fn load_unlocked(conn: &Connection) -> Result<HashMap<String, i64>> {
    let mut stmt = conn.prepare("SELECT id, unlocked_at FROM achievement_state")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
    rows.collect()
}

pub fn save_unlocked(conn: &Connection, id: &str, ts: i64, silent: bool) -> Result<()> {
    conn.execute(
        "INSERT OR IGNORE INTO achievement_state (id, unlocked_at, silent) VALUES (?1, ?2, ?3)",
        params![id, ts, silent as i64],
    )?;
    Ok(())
}

pub fn load_weak_tags(conn: &Connection) -> Result<Vec<(String, u32)>> {
    let mut stmt =
        conn.prepare("SELECT tag, notes FROM weak_tag_snapshots ORDER BY since DESC, tag")?;
    let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, u32>(1)?)))?;
    rows.collect()
}

pub fn set_weak_tag(conn: &Connection, tag: &str, since: i64, notes: u32) -> Result<()> {
    conn.execute(
        "INSERT INTO weak_tag_snapshots (tag, since, notes) VALUES (?1, ?2, ?3)
         ON CONFLICT(tag) DO UPDATE SET since = excluded.since, notes = excluded.notes",
        params![tag, since, notes],
    )?;
    Ok(())
}

pub fn set_weak_tag_notes(conn: &Connection, tag: &str, notes: u32) -> Result<()> {
    conn.execute(
        "UPDATE weak_tag_snapshots SET notes = ?2 WHERE tag = ?1",
        params![tag, notes],
    )?;
    Ok(())
}

pub fn delete_weak_tag(conn: &Connection, tag: &str) -> Result<()> {
    conn.execute("DELETE FROM weak_tag_snapshots WHERE tag = ?1", [tag])?;
    Ok(())
}

pub fn song_days(conn: &Connection, key: &str) -> Result<Option<(i64, i64)>> {
    conn.query_row(
        "SELECT day, last_day FROM song_first_play WHERE song_key = ?1",
        [key],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
}

pub fn touch_song(conn: &Connection, key: &str, day: i64) -> Result<()> {
    conn.execute(
        "INSERT INTO song_first_play (song_key, day, last_day) VALUES (?1, ?2, ?2)
         ON CONFLICT(song_key) DO UPDATE SET last_day = MAX(last_day, excluded.last_day)",
        params![key, day],
    )?;
    Ok(())
}

pub fn songs_played(conn: &Connection) -> Result<u32> {
    conn.query_row("SELECT COUNT(*) FROM song_first_play", [], |r| {
        r.get::<_, i64>(0)
    })
    .map(|n| n as u32)
}

#[cfg(test)]
mod resume_tests {
    use super::*;

    fn rec() -> ResumeRecord {
        ResumeRecord {
            song_path: PathBuf::from("/songs/Ode to Joy.mid"),
            position_secs: 41.5,
            duration_secs: 120.0,
            hand: Some("Right hand".into()),
            mode: Some("Practice".into()),
            bar: Some((17, 48)),
        }
    }

    #[test]
    fn resume_round_trip_and_overwrite_and_clear() {
        let conn = Connection::open_in_memory().unwrap();
        ensure_schema(&conn).unwrap();
        save_resume(&conn, &rec()).unwrap();
        assert_eq!(load_resume(&conn), Some(rec()));
        let second = ResumeRecord {
            song_path: PathBuf::from("/songs/Greensleeves.mid"),
            hand: None,
            mode: None,
            bar: None,
            ..rec()
        };
        save_resume(&conn, &second).unwrap();
        assert_eq!(
            load_resume(&conn),
            Some(second),
            "single row: the second save replaces the first"
        );
        clear_resume(&conn).unwrap();
        assert_eq!(load_resume(&conn), None);
    }

    #[test]
    fn clearing_for_a_song_keeps_the_record_of_another_song() {
        let conn = Connection::open_in_memory().unwrap();
        ensure_schema(&conn).unwrap();
        save_resume(&conn, &rec()).unwrap();
        clear_resume_for(&conn, std::path::Path::new("/songs/Greensleeves.mid")).unwrap();
        assert_eq!(load_resume(&conn), Some(rec()));
        clear_resume_for(&conn, &rec().song_path).unwrap();
        assert_eq!(load_resume(&conn), None);
    }

    #[test]
    fn load_resume_on_fresh_db_is_none() {
        let conn = Connection::open_in_memory().unwrap();
        ensure_schema(&conn).unwrap();
        assert_eq!(load_resume(&conn), None);
    }

    #[test]
    fn load_resume_without_table_is_none() {
        let conn = Connection::open_in_memory().unwrap();
        assert_eq!(load_resume(&conn), None);
    }

    #[test]
    fn old_db_without_resume_table_migrates() {
        let conn = Connection::open_in_memory().unwrap();
        // A database created before the resume table existed: every older table, no resume_state.
        let old = SCHEMA
            .split("CREATE TABLE IF NOT EXISTS resume_state")
            .next()
            .unwrap()
            .to_string();
        conn.execute_batch(&old).unwrap();
        let has = |c: &Connection| {
            c.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = 'resume_state'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
                > 0
        };
        assert!(!has(&conn));
        ensure_schema(&conn).unwrap();
        assert!(has(&conn));
        assert_eq!(load_resume(&conn), None);
        save_resume(&conn, &rec()).unwrap();
        assert_eq!(load_resume(&conn), Some(rec()));
    }
}
