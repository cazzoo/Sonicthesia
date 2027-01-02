//! Ranked scores waiting to be sent: the best unsent score per song, kept in the
//! song-library database so an offline run is not lost.

use super::ranked::{NotRanked, RankInput, ranked};
use community_proto::api::{ScoreAck, ScoreSubmit};
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// Entries in a board's top.
pub const BOARD_TOP: usize = 10;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS pending_scores (
    song_path TEXT PRIMARY KEY,
    json TEXT NOT NULL
);";

/// A [`ScoreSubmit`] whose song id is not known yet (it is computed on the worker).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PendingScore {
    pub score: u64,
    pub accuracy: f32,
    pub stars: u8,
    pub max_streak: u32,
    pub notes_hit: u32,
    pub notes_total: u32,
    pub duration_secs: f32,
    pub played_at: i64,
}

impl PendingScore {
    pub fn submit(&self, song_id: String) -> ScoreSubmit {
        ScoreSubmit {
            song_id,
            score: self.score,
            accuracy: self.accuracy,
            stars: self.stars,
            max_streak: self.max_streak,
            notes_hit: self.notes_hit,
            notes_total: self.notes_total,
            duration_secs: self.duration_secs,
            played_at: self.played_at,
        }
    }
}

/// How the server took the score of the run just played.
#[derive(Debug, Clone, PartialEq)]
pub enum ScoreOutcome {
    Sent(ScoreAck),
    /// The server could not be reached; the score is kept for later.
    Pending,
    /// The server will never take this score.
    Rejected,
}

fn open(db_path: &Path) -> Option<Connection> {
    let c = Connection::open(db_path).ok()?;
    c.execute_batch(SCHEMA).ok()?;
    Some(c)
}

/// Keep `s` for this song unless a higher score is already waiting.
pub fn queue_best(db_path: &Path, path: &Path, s: PendingScore) {
    let Some(c) = open(db_path) else { return };
    let key = path.to_string_lossy().into_owned();
    let old: Option<PendingScore> = c
        .query_row(
            "SELECT json FROM pending_scores WHERE song_path = ?1",
            params![key],
            |r| r.get::<_, String>(0),
        )
        .optional()
        .ok()
        .flatten()
        .and_then(|j| serde_json::from_str(&j).ok());
    if old.is_some_and(|o| o.score >= s.score) {
        return;
    }
    if let Ok(json) = serde_json::to_string(&s)
        && let Err(e) = c.execute(
            "INSERT INTO pending_scores(song_path, json) VALUES (?1, ?2)
             ON CONFLICT(song_path) DO UPDATE SET json = ?2",
            params![key, json],
        )
    {
        log::warn!("could not queue the score: {e}");
    }
}

pub fn take_all(db_path: &Path) -> Vec<(PathBuf, PendingScore)> {
    let Some(c) = open(db_path) else {
        return Vec::new();
    };
    let Ok(mut st) = c.prepare("SELECT song_path, json FROM pending_scores ORDER BY song_path")
    else {
        return Vec::new();
    };
    st.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map(|rows| {
            rows.filter_map(Result::ok)
                .filter_map(|(p, j)| Some((PathBuf::from(p), serde_json::from_str(&j).ok()?)))
                .collect()
        })
        .unwrap_or_default()
}

pub fn clear(db_path: &Path, path: &Path) {
    if let Some(c) = open(db_path) {
        let _ = c.execute(
            "DELETE FROM pending_scores WHERE song_path = ?1",
            params![path.to_string_lossy()],
        );
    }
}

/// Stats are pushed at most this often.
pub const STATS_INTERVAL: std::time::Duration = std::time::Duration::from_secs(5 * 60);

/// A push is due when the stats changed and the last push is at least five minutes old.
pub fn stats_due(
    last: Option<(platform::time::Instant, &community_proto::api::PlayerStats)>,
    now: platform::time::Instant,
    current: &community_proto::api::PlayerStats,
) -> bool {
    match last {
        None => true,
        Some((t, old)) => old != current && now.duration_since(t) >= STATS_INTERVAL,
    }
}

/// What the end of a run sends: the score when the run is ranked, else the reason.
pub fn score_to_submit(
    input: &RankInput,
    mut score: PendingScore,
) -> Result<PendingScore, NotRanked> {
    ranked(input)?;
    score.notes_hit = input.notes_hit;
    Ok(score)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::HandSelection;

    fn input() -> RankInput {
        RankInput {
            lesson: false,
            free_play: false,
            wait_mode: false,
            disturbed: false,
            speed: 1.0,
            hands: HandSelection::Both,
            learn_mode: false,
            notes_hit: 5,
        }
    }

    #[test]
    fn stats_push_is_throttled_and_needs_a_change() {
        use community_proto::api::PlayerStats;
        let a = PlayerStats {
            level: 2,
            current_streak: 1,
            best_streak: 3,
        };
        let b = PlayerStats {
            level: 3,
            ..a.clone()
        };
        let t0 = std::time::Instant::now();
        assert!(stats_due(None, t0, &a));
        let soon = t0 + std::time::Duration::from_secs(60);
        let later = t0 + STATS_INTERVAL;
        assert!(!stats_due(Some((t0, &a)), soon, &b));
        assert!(!stats_due(Some((t0, &a)), later, &a));
        assert!(stats_due(Some((t0, &a)), later, &b));
    }

    #[test]
    fn unranked_runs_not_queued() {
        let p = |hit| PendingScore {
            score: 100,
            accuracy: 1.0,
            stars: 5,
            max_streak: 5,
            notes_hit: hit,
            notes_total: 5,
            duration_secs: 30.0,
            played_at: 1,
        };
        let ok = score_to_submit(&input(), p(5));
        assert_eq!(ok.unwrap().notes_hit, 5);
        let slow = RankInput {
            speed: 0.5,
            ..input()
        };
        assert_eq!(score_to_submit(&slow, p(5)), Err(NotRanked::SlowedDown));
        let none = RankInput {
            notes_hit: 0,
            ..input()
        };
        assert_eq!(score_to_submit(&none, p(0)), Err(NotRanked::NoHits));
    }
}
