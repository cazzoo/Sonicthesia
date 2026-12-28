//! The server's records into the local tables.

use super::export::{self, Key};
use super::index::SongIndex;
use super::records::*;
use super::shadow;
use crate::coach::recorder::KEEP_RUNS;
use rusqlite::{Connection, OptionalExtension, Result, params};

/// What an [`apply`] did.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Applied {
    /// Records that changed something here: the app reloads when this is not 0.
    pub changed: usize,
    /// Records left for later (song not here, course not downloaded, unknown or unreadable).
    pub waiting: usize,
    /// Server ids of community courses to download.
    pub missing_courses: Vec<String>,
}

enum Outcome {
    Changed,
    Same,
    Later,
}

fn outcome(changed: bool) -> Outcome {
    if changed {
        Outcome::Changed
    } else {
        Outcome::Same
    }
}

/// Merge every record not yet applied into the local tables, in one transaction.
pub fn apply(conn: &Connection) -> Result<Applied> {
    let index = SongIndex::build(conn)?;
    let tx = shadow::write_tx(conn)?;
    mark_stale(&tx, &index)?;
    let pending: Vec<(String, String, String, bool)> = tx
        .prepare(
            "SELECT collection, id, body, deleted FROM sync_shadow WHERE applied = 0
             ORDER BY collection, id",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<Result<_>>()?;
    let mut applied = Applied::default();
    for (collection, id, body, deleted) in pending {
        // Nothing is removed here: a run retired from the space stays in this computer's
        // history, and only runs are ever deleted.
        let outcome = if deleted {
            Outcome::Same
        } else {
            match Body::parse(&collection, &body) {
                Some(Ok(body)) => apply_one(&tx, &index, &id, body, &mut applied)?,
                Some(Err(e)) => {
                    log::warn!("sync: unreadable {collection} record: {e}");
                    Outcome::Later
                }
                None => Outcome::Later,
            }
        };
        match outcome {
            Outcome::Later => applied.waiting += 1,
            done => {
                applied.changed += usize::from(matches!(done, Outcome::Changed));
                tx.execute(
                    "UPDATE sync_shadow SET applied = 1 WHERE collection = ?1 AND id = ?2",
                    [&collection, &id],
                )?;
            }
        }
    }
    tx.commit()?;
    Ok(applied)
}

/// A record that can change is applied again when this computer holds less than the server:
/// the game may have written over it, or the merge (a lesson skipped on one side only) takes
/// something away that no push would.
fn mark_stale(conn: &Connection, index: &SongIndex) -> Result<()> {
    let server = shadow::all(conn)?;
    for (key, local) in export::state(conn, index)? {
        let (collection, id): &Key = &key;
        let Some(record) = server.get(&key).filter(|r| !r.deleted) else {
            continue;
        };
        if let Some(Ok(remote)) = Body::parse(collection, &record.body) {
            // Unknown fields are not held in the tables: they do not count as a difference.
            if strip(&Body::merge(&local, &remote)) != strip(&local) {
                conn.execute(
                    "UPDATE sync_shadow SET applied = 0 WHERE collection = ?1 AND id = ?2",
                    [collection, id],
                )?;
            }
        }
    }
    Ok(())
}

/// The body without the fields this version does not know.
fn strip(body: &Body) -> Body {
    let mut b = body.clone();
    match &mut b {
        Body::Xp(v) => v.extra.clear(),
        Body::Score(v) => v.extra.clear(),
        Body::Run(v) => v.extra.clear(),
        Body::Song(v) => v.extra.clear(),
        Body::Hands(v) => v.extra.clear(),
        Body::StreakDay(v) => v.extra.clear(),
        Body::Streak(v) => v.extra.clear(),
        Body::Stat(v) => v.extra.clear(),
        Body::Achievement(v) => v.extra.clear(),
        Body::Challenge(v) => v.extra.clear(),
        Body::WeakTag(v) => v.extra.clear(),
        Body::Lesson(v) => v.extra.clear(),
        Body::Course(v) => v.extra.clear(),
        Body::Prefs(v) => v.extra.clear(),
    }
    b
}

fn exists(conn: &Connection, table: &str, uid: &str) -> Result<bool> {
    conn.query_row(
        &format!("SELECT COUNT(*) FROM {table} WHERE uid = ?1"),
        [uid],
        |r| r.get::<_, i64>(0),
    )
    .map(|n| n > 0)
}

fn apply_one(
    c: &Connection,
    index: &SongIndex,
    id: &str,
    body: Body,
    applied: &mut Applied,
) -> Result<Outcome> {
    Ok(match body {
        Body::Xp(x) => {
            if exists(c, "xp_events", id)? {
                Outcome::Same
            } else {
                c.execute(
                    "INSERT INTO xp_events (day, kind, key, xp, ts, uid)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                    params![x.day, x.kind, index.local_key(&x.key), x.xp, x.ts, id],
                )?;
                Outcome::Changed
            }
        }
        Body::Score(s) => score(c, index, id, &s)?,
        Body::Run(r) => run(c, index, id, &r)?,
        Body::Song(s) => song(c, index, id, &s)?,
        Body::Hands(h) => hands(c, index, id, &h)?,
        Body::StreakDay(d) => streak_day(c, &d)?,
        Body::Streak(s) => streak(c, &s)?,
        Body::Stat(s) => {
            let key = format!("stat:{id}");
            let local = crate::progress::store::get_state(c, &key)?;
            let value = local.map_or(s.value, |v| v.max(s.value));
            if local != Some(value) {
                crate::progress::store::set_state(c, &key, value)?;
            }
            outcome(local != Some(value))
        }
        // It arrives silent: it was celebrated where it was earned.
        Body::Achievement(a) => outcome(
            c.execute(
                "INSERT INTO achievement_state (id, unlocked_at, silent) VALUES (?1, ?2, 1)
                 ON CONFLICT(id) DO UPDATE SET unlocked_at = ?2 WHERE unlocked_at > ?2",
                params![id, a.unlocked_at],
            )? > 0,
        ),
        Body::Challenge(ch) => challenge(c, id, &ch)?,
        Body::WeakTag(t) => outcome(
            c.execute(
                "INSERT INTO weak_tag_snapshots (tag, since, notes) VALUES (?1, ?2, ?3)
                 ON CONFLICT(tag) DO UPDATE SET since = MIN(since, ?2), notes = MAX(notes, ?3)
                 WHERE since > ?2 OR notes < ?3",
                params![id, t.since, t.notes],
            )? > 0,
        ),
        Body::Lesson(l) => lesson(c, &l)?,
        Body::Course(course) => {
            let local: Option<i64> = c
                .query_row(
                    "SELECT version FROM community_items WHERE kind = 'course' AND server_id = ?1",
                    [id],
                    |r| r.get(0),
                )
                .optional()?;
            if local.is_some_and(|v| v >= course.version) {
                Outcome::Same
            } else {
                applied.missing_courses.push(id.to_string());
                Outcome::Later
            }
        }
        // Preferences live in the app's config: see `super::prefs`.
        Body::Prefs(_) => Outcome::Same,
    })
}

fn refresh_best(c: &Connection, song_id: i64, stars: i64, streak: i64) -> Result<usize> {
    c.execute(
        "UPDATE songs SET best_stars = MAX(COALESCE(best_stars, 0), ?1),
            best_streak = MAX(COALESCE(best_streak, 0), ?2)
         WHERE id = ?3 AND (COALESCE(best_stars, 0) < ?1 OR COALESCE(best_streak, 0) < ?2)",
        params![stars, streak, song_id],
    )
}

fn score(c: &Connection, index: &SongIndex, uid: &str, s: &Score) -> Result<Outcome> {
    let library = index.library(&s.sha);
    let Some((song_id, _)) = library.first() else {
        return Ok(Outcome::Later);
    };
    let mut changed = false;
    if !exists(c, "high_scores", uid)? {
        c.execute(
            "INSERT INTO high_scores (song_id, score, accuracy, streak, stars, perfect_count,
                good_count, okay_count, miss_count, played_at, uid)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                song_id,
                s.score,
                s.accuracy,
                s.streak,
                s.stars,
                s.perfect,
                s.good,
                s.okay,
                s.miss,
                s.played_at,
                uid
            ],
        )?;
        changed = true;
    }
    for (id, _) in library {
        changed |= refresh_best(c, *id, s.stars, s.streak)? > 0;
    }
    Ok(outcome(changed))
}

fn run(c: &Connection, index: &SongIndex, uid: &str, r: &Run) -> Result<Outcome> {
    if exists(c, "runs", uid)? {
        return Ok(Outcome::Same);
    }
    // One row per run (the uid is unique): the song's first path, a library one if any.
    let Some(path) = index.paths(&r.sha).first() else {
        return Ok(Outcome::Later);
    };
    let Some(notes) = unpack_notes(&r.notes) else {
        log::warn!("sync: a run has unreadable notes");
        return Ok(Outcome::Later);
    };
    c.execute(
        "INSERT INTO runs (song_key, started_at, speed, timed, mode, hands, speed_pct, uid)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            path,
            r.started_at,
            r.speed as f64,
            r.timed,
            r.mode,
            r.hands,
            r.speed_pct,
            uid
        ],
    )?;
    let run_id = c.last_insert_rowid();
    let mut insert = c.prepare(
        "INSERT INTO run_notes (run_id, idx, time_s, pitch, hand, hit, timing_ms, wrong_near)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    for (i, n) in notes.iter().enumerate() {
        insert.execute(params![
            run_id,
            i as i64,
            n.time_s as f64,
            n.pitch,
            n.left,
            n.hit,
            n.timing_ms as f64,
            n.wrong_near
        ])?;
    }
    // The same pruning as a run recorded here.
    let old = "SELECT id FROM runs WHERE song_key = ?1
               ORDER BY started_at DESC, id DESC LIMIT -1 OFFSET ?2";
    for sql in [
        "DELETE FROM run_notes WHERE run_id IN",
        "DELETE FROM runs WHERE id IN",
    ] {
        c.execute(&format!("{sql} ({old})"), params![path, KEEP_RUNS as i64])?;
    }
    Ok(Outcome::Changed)
}

fn song(c: &Connection, index: &SongIndex, sha: &str, remote: &SongStats) -> Result<Outcome> {
    let library = index.library(sha);
    if library.is_empty() {
        return Ok(Outcome::Later);
    }
    let mut changed = false;
    for path in index.paths(sha) {
        let local = export::song_stats(c, path)?;
        let merged = local
            .as_ref()
            .map_or_else(|| remote.clone(), |l| Merge::merge(l, remote));
        if let Some((id, _)) = library.iter().find(|(_, p)| p == path) {
            let stats = |s: &SongStats| {
                (
                    s.play_count,
                    s.best_score,
                    s.last_score,
                    s.last_played,
                    s.first_played,
                )
            };
            if local.as_ref().map(stats) != Some(stats(&merged)) {
                c.execute(
                    "INSERT INTO song_stats (song_id, play_count, last_score, best_score,
                        last_played_at, first_played_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                     ON CONFLICT(song_id) DO UPDATE SET play_count = ?2, last_score = ?3,
                        best_score = ?4, last_played_at = ?5, first_played_at = ?6",
                    params![
                        id,
                        merged.play_count,
                        merged.last_score,
                        merged.best_score,
                        merged.last_played,
                        merged.first_played
                    ],
                )?;
                changed = true;
            }
            changed |= refresh_best(c, *id, merged.best_stars, merged.best_streak)? > 0;
        }
        if let (Some(first), Some(last)) = (merged.first_day, merged.last_day) {
            changed |= c.execute(
                "INSERT INTO song_first_play (song_key, day, last_day) VALUES (?1, ?2, ?3)
                 ON CONFLICT(song_key) DO UPDATE SET day = MIN(day, ?2),
                    last_day = MAX(last_day, ?3)
                 WHERE day > ?2 OR last_day < ?3",
                params![path, first, last],
            )? > 0;
        }
    }
    Ok(outcome(changed))
}

fn hands(c: &Connection, index: &SongIndex, sha: &str, remote: &Hands) -> Result<Outcome> {
    if index.library(sha).is_empty() {
        return Ok(Outcome::Later);
    }
    let mut changed = false;
    for path in index.paths(sha) {
        let local = export::hands(c, path)?;
        let merged = local
            .as_ref()
            .map_or_else(|| remote.clone(), |l| Merge::merge(l, remote));
        let same =
            local.is_some_and(|l| l.roles == merged.roles && l.changed_at == merged.changed_at);
        if !same {
            c.execute(
                "INSERT INTO track_roles (song_key, roles, changed_at) VALUES (?1, ?2, ?3)
                 ON CONFLICT(song_key) DO UPDATE SET roles = ?2, changed_at = ?3",
                params![path, merged.roles, merged.changed_at],
            )?;
            changed = true;
        }
    }
    Ok(outcome(changed))
}

fn streak_day(c: &Connection, d: &StreakDay) -> Result<Outcome> {
    Ok(outcome(
        c.execute(
            "INSERT INTO streak_days (day, active_secs, practice_done, lessons, new_stars)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(day) DO UPDATE SET active_secs = MAX(active_secs, ?2),
                practice_done = MAX(practice_done, ?3), lessons = MAX(lessons, ?4),
                new_stars = MAX(new_stars, ?5)
             WHERE active_secs < ?2 OR practice_done < ?3 OR lessons < ?4 OR new_stars < ?5",
            params![
                d.day,
                d.active_secs,
                d.practice_done,
                d.lessons,
                d.new_stars
            ],
        )? > 0,
    ))
}

fn streak(c: &Connection, remote: &Streak) -> Result<Outcome> {
    let local = export::streak(c)?;
    let merged = local
        .as_ref()
        .map_or_else(|| remote.clone(), |l| Merge::merge(l, remote));
    let values = |s: &Streak| {
        [
            ("streak_current", Some(s.current)),
            ("streak_longest", Some(s.longest)),
            ("freezes", Some(s.freezes)),
            ("earn_counter", Some(s.earn_counter)),
            ("last_eval_day", s.last_eval_day),
            ("max_day", s.max_day),
        ]
    };
    if local.as_ref().map(values) == Some(values(&merged)) {
        return Ok(Outcome::Same);
    }
    for (key, value) in values(&merged) {
        if let Some(value) = value {
            crate::progress::store::set_state(c, key, value)?;
        }
    }
    Ok(Outcome::Changed)
}

/// The game keeps one set of daily and one weekly challenge: a later day replaces the set, an
/// earlier one is history. A swapped challenge takes the place of the one it replaced.
fn challenge(c: &Connection, id: &str, remote: &Challenge) -> Result<Outcome> {
    let latest: Option<i64> = c.query_row(
        "SELECT MAX(day) FROM challenge_state WHERE weekly = ?1",
        [remote.weekly],
        |r| r.get(0),
    )?;
    if latest.is_some_and(|d| d > remote.day) {
        return Ok(Outcome::Same);
    }
    let local: Option<Challenge> = c
        .query_row(
            "SELECT kind, target, progress, reward, day, weekly, done, swapped, pos
             FROM challenge_state WHERE id = ?1",
            [id],
            |r| {
                Ok(Challenge {
                    kind: r.get(0)?,
                    target: r.get(1)?,
                    progress: r.get(2)?,
                    reward: r.get(3)?,
                    day: r.get(4)?,
                    weekly: r.get(5)?,
                    done: r.get(6)?,
                    swapped: r.get(7)?,
                    pos: r.get(8)?,
                    extra: Extra::new(),
                })
            },
        )
        .optional()?;
    if local.is_none() && !remote.swapped {
        let replaced: i64 = c.query_row(
            "SELECT COUNT(*) FROM challenge_state
             WHERE weekly = ?1 AND day = ?2 AND pos = ?3 AND swapped = 1",
            params![remote.weekly, remote.day, remote.pos],
            |r| r.get(0),
        )?;
        if replaced > 0 {
            return Ok(Outcome::Same);
        }
    }
    let merged = local
        .as_ref()
        .map_or_else(|| remote.clone(), |l| Merge::merge(l, remote));
    let mut changed = c.execute(
        "DELETE FROM challenge_state WHERE weekly = ?1 AND id != ?2
         AND (day < ?3 OR (day = ?3 AND pos = ?4 AND swapped = 0 AND ?5))",
        params![merged.weekly, id, merged.day, merged.pos, merged.swapped],
    )? > 0;
    let mut wanted = merged.clone();
    wanted.extra.clear();
    if local != Some(wanted) {
        c.execute(
            "INSERT OR REPLACE INTO challenge_state
             (id, kind, target, progress, reward, day, weekly, done, swapped, pos)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                merged.kind,
                merged.target,
                merged.progress,
                merged.reward,
                merged.day,
                merged.weekly,
                merged.done,
                merged.swapped,
                merged.pos
            ],
        )?;
        changed = true;
    }
    Ok(outcome(changed))
}

fn lesson(c: &Connection, remote: &Lesson) -> Result<Outcome> {
    let local: Option<Lesson> = c
        .query_row(
            "SELECT best_stars, best_accuracy, attempts, skipped, last_day, review_step, due_day
             FROM lesson_progress WHERE course_id = ?1 AND lesson_id = ?2",
            [&remote.course_id, &remote.lesson_id],
            |r| {
                Ok(Lesson {
                    course_id: remote.course_id.clone(),
                    lesson_id: remote.lesson_id.clone(),
                    best_stars: r.get(0)?,
                    best_accuracy: r.get(1)?,
                    attempts: r.get(2)?,
                    skipped: r.get(3)?,
                    last_day: r.get(4)?,
                    review_step: r.get(5)?,
                    due_day: r.get(6)?,
                    extra: Extra::new(),
                })
            },
        )
        .optional()?;
    let mut merged = local
        .as_ref()
        .map_or_else(|| remote.clone(), |l| Merge::merge(l, remote));
    merged.extra.clear();
    if local.as_ref() == Some(&merged) {
        return Ok(Outcome::Same);
    }
    c.execute(
        "INSERT OR REPLACE INTO lesson_progress (course_id, lesson_id, best_stars,
            best_accuracy, attempts, skipped, last_day, review_step, due_day)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![
            merged.course_id,
            merged.lesson_id,
            merged.best_stars,
            merged.best_accuracy,
            merged.attempts,
            merged.skipped,
            merged.last_day,
            merged.review_step,
            merged.due_day
        ],
    )?;
    Ok(Outcome::Changed)
}
