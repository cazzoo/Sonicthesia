//! Score plausibility rules shared by client and server.

use crate::api::{ApiErrorCode, ScoreSubmit};

/// Highest score possible for a song with `notes_total` notes.
pub fn max_score(notes_total: u32) -> u64 {
    50 * 8 * notes_total as u64
}

/// Checks a submission against the plausibility rules.
pub fn check_plausible(s: &ScoreSubmit, now: i64) -> Result<(), ApiErrorCode> {
    let bad = ApiErrorCode::InvalidScore;
    if s.notes_total < 1 || s.notes_hit > s.notes_total {
        return Err(bad);
    }
    let ratio = s.notes_hit as f32 / s.notes_total as f32;
    if !s.accuracy.is_finite() || (s.accuracy - ratio).abs() > 0.01 {
        return Err(bad);
    }
    if s.stars > 5 || s.max_streak > s.notes_hit {
        return Err(bad);
    }
    if s.score > max_score(s.notes_total) {
        return Err(bad);
    }
    if s.duration_secs <= 0.0 || !s.duration_secs.is_finite() {
        return Err(bad);
    }
    if s.played_at > now + 300 {
        return Err(bad);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> ScoreSubmit {
        ScoreSubmit {
            song_id: "a".repeat(64),
            score: 1000,
            accuracy: 0.5,
            stars: 3,
            max_streak: 5,
            notes_hit: 50,
            notes_total: 100,
            duration_secs: 60.0,
            played_at: 1_000,
        }
    }

    #[test]
    fn max_score_is_400_per_note() {
        assert_eq!(max_score(0), 0);
        assert_eq!(max_score(10), 4000);
        assert_eq!(max_score(u32::MAX), 400 * u32::MAX as u64);
    }

    #[test]
    fn plausibility_rules() {
        let now = 1_000;
        assert_eq!(check_plausible(&ok(), now), Ok(()));
        let cases: Vec<Box<dyn Fn(&mut ScoreSubmit)>> = vec![
            Box::new(|s| {
                s.notes_total = 0;
                s.notes_hit = 0;
            }),
            Box::new(|s| s.notes_hit = 101),
            Box::new(|s| s.accuracy = 0.6),
            Box::new(|s| s.stars = 6),
            Box::new(|s| s.max_streak = 51),
            Box::new(|s| s.score = 100 * 400 + 1),
            Box::new(|s| s.duration_secs = 0.0),
            Box::new(|s| s.played_at = now + 301),
        ];
        for (i, f) in cases.iter().enumerate() {
            let mut s = ok();
            f(&mut s);
            assert_eq!(
                check_plausible(&s, now),
                Err(ApiErrorCode::InvalidScore),
                "case {i}"
            );
        }
        let mut edge = ok();
        edge.played_at = now + 300;
        edge.score = 100 * 400;
        assert_eq!(check_plausible(&edge, now), Ok(()));
    }
}
