//! What this computer has, as records.

use super::index::SongIndex;
use super::records::*;
use crate::coach::recorder::is_song_key;
use rusqlite::{Connection, OptionalExtension, Result, Row, params};
use std::collections::BTreeMap;

/// `(collection, id)`.
pub type Key = (String, String);
pub type Records = BTreeMap<Key, Body>;

/// Runs of one song kept in the space.
pub const SPACE_RUNS: usize = 5;

/// Add a record; several local rows for one id (two paths of one song) merge.
fn put(out: &mut Records, id: impl Into<String>, body: Body) {
    let key = (body.collection().to_string(), id.into());
    let body = match out.get(&key) {
        Some(old) => Body::merge(old, &body),
        None => body,
    };
    out.insert(key, body);
}

fn rows<T>(
    conn: &Connection,
    sql: &str,
    read: impl FnMut(&Row<'_>) -> Result<T>,
) -> Result<Vec<T>> {
    conn.prepare(sql)?.query_map([], read)?.collect()
}

/// Every record of this computer. All runs are listed: see [`newest_runs`].
pub fn export(conn: &Connection, index: &SongIndex) -> Result<Records> {
    let mut out = state(conn, index)?;
    events(conn, index, &mut out)?;
    Ok(out)
}

/// The records that can change, without the events: cheap enough for a write transaction.
pub fn state(conn: &Connection, index: &SongIndex) -> Result<Records> {
    let mut out = Records::new();
    songs(conn, index, &mut out)?;
    progress(conn, &mut out)?;
    Ok(out)
}

fn events(conn: &Connection, index: &SongIndex, out: &mut Records) -> Result<()> {
    for (uid, day, kind, key, xp, ts) in rows(
        conn,
        "SELECT uid, day, kind, key, xp, ts FROM xp_events WHERE uid IS NOT NULL",
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        },
    )? {
        let key = index.wire_key(conn, &kind, &key);
        let extra = Extra::new();
        put(
            out,
            uid,
            Body::Xp(Xp {
                day,
                kind,
                key,
                xp,
                ts,
                extra,
            }),
        );
    }

    for (uid, path, mut score) in rows(
        conn,
        "SELECT h.uid, s.file_path, h.score, h.accuracy, h.streak, h.stars, h.perfect_count,
                h.good_count, h.okay_count, h.miss_count, h.played_at
         FROM high_scores h JOIN songs s ON s.id = h.song_id WHERE h.uid IS NOT NULL",
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                Score {
                    sha: String::new(),
                    score: r.get(2)?,
                    accuracy: r.get(3)?,
                    streak: r.get(4)?,
                    stars: r.get(5)?,
                    perfect: r.get(6)?,
                    good: r.get(7)?,
                    okay: r.get(8)?,
                    miss: r.get(9)?,
                    played_at: r.get(10)?,
                    extra: Extra::new(),
                },
            ))
        },
    )? {
        if let Some(sha) = index.sha(&path) {
            score.sha = sha.to_string();
            put(out, uid, Body::Score(score));
        }
    }

    let mut notes = conn.prepare(
        "SELECT time_s, pitch, hand, hit, timing_ms, wrong_near FROM run_notes
         WHERE run_id = ?1 ORDER BY idx",
    )?;
    for (row, uid, path, mut run) in rows(
        conn,
        "SELECT id, uid, song_key, started_at, speed, timed, mode, hands, speed_pct
         FROM runs WHERE uid IS NOT NULL",
        |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                Run {
                    sha: String::new(),
                    started_at: r.get(3)?,
                    speed: r.get::<_, f64>(4)? as f32,
                    timed: r.get::<_, i64>(5)? != 0,
                    mode: r.get(6)?,
                    hands: r.get(7)?,
                    speed_pct: r.get(8)?,
                    notes: String::new(),
                    extra: Extra::new(),
                },
            ))
        },
    )? {
        // Lessons and drills stay here.
        let Some(sha) = index.sha(&path).filter(|_| is_song_key(&path)) else {
            continue;
        };
        run.sha = sha.to_string();
        let packed = notes
            .query_map([row], |r| {
                Ok(PackedNote {
                    time_s: r.get::<_, f64>(0)? as f32,
                    pitch: r.get::<_, i64>(1)?.clamp(0, 127) as u8,
                    left: r.get::<_, i64>(2)? == 1,
                    hit: r.get::<_, i64>(3)? != 0,
                    timing_ms: r.get::<_, f64>(4)? as f32,
                    wrong_near: r.get::<_, i64>(5)?.clamp(0, 255) as u8,
                })
            })?
            .collect::<Result<Vec<_>>>()?;
        run.notes = pack_notes(&packed);
        put(out, uid, Body::Run(run));
    }
    Ok(())
}

/// The statistics held for one path, when the song was played there.
pub fn song_stats(conn: &Connection, path: &str) -> Result<Option<SongStats>> {
    let library = conn
        .query_row(
            "SELECT COALESCE(st.play_count, 0), st.best_score, COALESCE(s.best_stars, 0),
                    COALESCE(s.best_streak, 0), st.last_played_at, st.last_score,
                    st.first_played_at
             FROM songs s LEFT JOIN song_stats st ON st.song_id = s.id WHERE s.file_path = ?1",
            [path],
            |r| {
                Ok(SongStats {
                    play_count: r.get(0)?,
                    best_score: r.get(1)?,
                    best_stars: r.get(2)?,
                    best_streak: r.get(3)?,
                    last_played: r.get(4)?,
                    last_score: r.get(5)?,
                    first_played: r.get(6)?,
                    ..Default::default()
                })
            },
        )
        .optional()?;
    let days: Option<(i64, i64)> = conn
        .query_row(
            "SELECT day, last_day FROM song_first_play WHERE song_key = ?1",
            [path],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()?;
    let mut stats = library.unwrap_or_default();
    let played = stats.play_count > 0
        || stats.last_played.is_some()
        || stats.best_score.is_some()
        || stats.best_stars > 0
        || stats.best_streak > 0;
    if !played && days.is_none() {
        return Ok(None);
    }
    if let Some((first, last)) = days {
        stats.first_day = Some(first);
        stats.last_day = Some(last);
    }
    Ok(Some(stats))
}

pub fn hands(conn: &Connection, path: &str) -> Result<Option<Hands>> {
    conn.query_row(
        "SELECT roles, changed_at FROM track_roles WHERE song_key = ?1",
        params![path],
        |r| {
            Ok(Hands {
                roles: r.get(0)?,
                changed_at: r.get(1)?,
                extra: Extra::new(),
            })
        },
    )
    .optional()
}

fn songs(conn: &Connection, index: &SongIndex, out: &mut Records) -> Result<()> {
    let paths: Vec<String> = rows(
        conn,
        "SELECT file_path FROM songs UNION SELECT song_key FROM song_first_play
         UNION SELECT song_key FROM track_roles",
        |r| r.get(0),
    )?;
    for path in paths {
        let Some(sha) = index.sha(&path) else {
            continue;
        };
        if let Some(stats) = song_stats(conn, &path)? {
            put(out, sha, Body::Song(stats));
        }
        if let Some(h) = hands(conn, &path)? {
            put(out, sha, Body::Hands(h));
        }
    }
    Ok(())
}

pub fn streak(conn: &Connection) -> Result<Option<Streak>> {
    let get = |key: &str| crate::progress::store::get_state(conn, key);
    let current = get("streak_current")?;
    let longest = get("streak_longest")?;
    let freezes = get("freezes")?;
    let earn_counter = get("earn_counter")?;
    let last_eval_day = get("last_eval_day")?;
    let max_day = get("max_day")?;
    if [
        current,
        longest,
        freezes,
        earn_counter,
        last_eval_day,
        max_day,
    ]
    .iter()
    .all(Option::is_none)
    {
        return Ok(None);
    }
    Ok(Some(Streak {
        current: current.unwrap_or(0),
        longest: longest.unwrap_or(0),
        freezes: freezes.unwrap_or(0),
        earn_counter: earn_counter.unwrap_or(0),
        last_eval_day,
        max_day,
        extra: Extra::new(),
    }))
}

fn progress(conn: &Connection, out: &mut Records) -> Result<()> {
    for d in rows(
        conn,
        "SELECT day, active_secs, practice_done, lessons, new_stars FROM streak_days",
        |r| {
            Ok(StreakDay {
                day: r.get(0)?,
                active_secs: r.get(1)?,
                practice_done: r.get::<_, i64>(2)? != 0,
                lessons: r.get(3)?,
                new_stars: r.get(4)?,
                extra: Extra::new(),
            })
        },
    )? {
        put(out, d.day.to_string(), Body::StreakDay(d));
    }
    if let Some(s) = streak(conn)? {
        put(out, "main", Body::Streak(s));
    }
    for (key, value) in rows(
        conn,
        "SELECT key, value FROM progress_state WHERE key LIKE 'stat:%'",
        |r| Ok((r.get::<_, String>(0)?, r.get(1)?)),
    )? {
        let extra = Extra::new();
        put(
            out,
            &key["stat:".len()..],
            Body::Stat(Stat { value, extra }),
        );
    }
    for (id, unlocked_at) in rows(conn, "SELECT id, unlocked_at FROM achievement_state", |r| {
        Ok((r.get::<_, String>(0)?, r.get(1)?))
    })? {
        let extra = Extra::new();
        put(
            out,
            id,
            Body::Achievement(Achievement { unlocked_at, extra }),
        );
    }
    for (id, c) in rows(
        conn,
        "SELECT id, kind, target, progress, reward, day, weekly, done, swapped, pos
         FROM challenge_state",
        |r| {
            Ok((
                r.get::<_, String>(0)?,
                Challenge {
                    kind: r.get(1)?,
                    target: r.get(2)?,
                    progress: r.get(3)?,
                    reward: r.get(4)?,
                    day: r.get(5)?,
                    weekly: r.get::<_, i64>(6)? != 0,
                    done: r.get::<_, i64>(7)? != 0,
                    swapped: r.get::<_, i64>(8)? != 0,
                    pos: r.get(9)?,
                    extra: Extra::new(),
                },
            ))
        },
    )? {
        put(out, id, Body::Challenge(c));
    }
    for (tag, since, notes) in rows(
        conn,
        "SELECT tag, since, notes FROM weak_tag_snapshots",
        |r| Ok((r.get::<_, String>(0)?, r.get(1)?, r.get(2)?)),
    )? {
        let extra = Extra::new();
        put(
            out,
            tag,
            Body::WeakTag(WeakTag {
                since,
                notes,
                extra,
            }),
        );
    }
    for l in rows(
        conn,
        "SELECT course_id, lesson_id, best_stars, best_accuracy, attempts, skipped, last_day,
                review_step, due_day FROM lesson_progress",
        |r| {
            Ok(Lesson {
                course_id: r.get(0)?,
                lesson_id: r.get(1)?,
                best_stars: r.get(2)?,
                best_accuracy: r.get(3)?,
                attempts: r.get(4)?,
                skipped: r.get::<_, i64>(5)? != 0,
                last_day: r.get(6)?,
                review_step: r.get(7)?,
                due_day: r.get(8)?,
                extra: Extra::new(),
            })
        },
    )? {
        put(
            out,
            format!("{}/{}", l.course_id, l.lesson_id),
            Body::Lesson(l),
        );
    }
    for (id, version) in rows(
        conn,
        "SELECT server_id, version FROM community_items WHERE kind = 'course'",
        |r| Ok((r.get::<_, String>(0)?, r.get(1)?)),
    )? {
        let extra = Extra::new();
        put(out, id, Body::Course(Course { version, extra }));
    }
    Ok(())
}

/// The ids of the newest [`SPACE_RUNS`] of `runs` `(sha, started_at, uid)`, per song.
pub fn newest_runs<'a>(
    runs: impl IntoIterator<Item = (&'a str, i64, &'a str)>,
) -> std::collections::BTreeSet<String> {
    let mut by_song: BTreeMap<&str, Vec<(i64, &str)>> = BTreeMap::new();
    for (sha, started_at, uid) in runs {
        by_song.entry(sha).or_default().push((started_at, uid));
    }
    by_song
        .into_values()
        .flat_map(|mut v| {
            v.sort_unstable_by(|a, b| b.cmp(a));
            v.dedup();
            v.into_iter()
                .take(SPACE_RUNS)
                .map(|(_, uid)| uid.to_string())
        })
        .collect()
}
