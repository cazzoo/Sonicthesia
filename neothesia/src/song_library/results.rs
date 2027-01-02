use super::database::{DatabaseError, Result, SongRepository};
use super::parser::{MidiFileParser, MidiParser};
use crate::scoring_data::ScoreData;
use std::path::Path;

/// Find the library id for `path`, indexing the file first if it is not yet known.
pub fn resolve_song_id(repo: &dyn SongRepository, path: &Path) -> Result<i64> {
    if let Some(id) = repo.find_song_id_by_path(path)? {
        return Ok(id);
    }
    let canonical = platform::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    let metadata = MidiFileParser::for_current_player()
        .parse_metadata(&canonical)
        .map_err(|e| DatabaseError::InitializationFailed(e.to_string()))?;
    repo.upsert_song(&metadata, &canonical)
}

/// A one-hand run scores only part of the song, so it is not comparable with other runs and is
/// never saved as a high score (the ranked board refuses it too, see `community::ranked`).
pub fn counts_as_high_score(hands: crate::common::HandSelection) -> bool {
    hands == crate::common::HandSelection::Both
}

/// Persist a finished play-through: the high score entry (only when `save_score`, see
/// [`counts_as_high_score`]) and always the play stats (play count, last played).
pub fn record_result(
    repo: &dyn SongRepository,
    song_id: i64,
    score: &ScoreData,
    save_score: bool,
) -> Result<()> {
    // A run whose hands changed is no one hand's score: a play, never a best.
    if save_score && !score.hands_switched {
        repo.save_high_score(
            song_id,
            score.score,
            score.accuracy,
            score.max_streak,
            score.stars,
            score.perfect_count,
            score.good_count,
            score.okay_count,
            score.missed_notes as u32,
        )?;
    }
    let accuracy = (!score.hands_switched).then_some(score.accuracy as f32);
    repo.update_stats(song_id, accuracy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_both_hands_runs_count_as_high_scores() {
        use crate::common::HandSelection::*;
        assert!(counts_as_high_score(Both));
        assert!(!counts_as_high_score(Left));
        assert!(!counts_as_high_score(Right));
        // The ranked board refuses one hand as well.
        let input = crate::community::ranked::RankInput {
            lesson: false,
            free_play: false,
            wait_mode: false,
            disturbed: false,
            speed: 1.0,
            hands: Right,
            learn_mode: false,
            notes_hit: 5,
        };
        assert_eq!(
            crate::community::ranked::ranked(&input),
            Err(crate::community::ranked::NotRanked::OneHand)
        );
    }
    use crate::song_library::database::SqliteSongRepository;
    use crate::song_library::models::SongMetadata;

    fn repo_with_song() -> (tempfile::TempDir, SqliteSongRepository, i64) {
        let dir = tempfile::tempdir().unwrap();
        let repo = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let metadata = SongMetadata {
            name: "Test".to_string(),
            duration_secs: 10,
            track_count: 1,
            note_count: 10,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };
        let id = repo
            .upsert_song(&metadata, Path::new("/x/test.mid"))
            .unwrap();
        (dir, repo, id)
    }

    fn sample_score() -> ScoreData {
        ScoreData {
            score: 1234,
            accuracy: 87.5,
            stars: 3,
            max_streak: 20,
            ..Default::default()
        }
    }

    #[test]
    fn a_run_with_a_hand_switch_is_a_play_and_never_a_best() {
        let (_dir, repo, id) = repo_with_song();
        let score = ScoreData {
            hands_switched: true,
            ..sample_score()
        };
        record_result(&repo, id, &score, true).unwrap();
        assert!(repo.get_best_score(id).unwrap().is_none());
        let entry = repo.get_song(id).unwrap().unwrap();
        assert_eq!(entry.play_count, 1);
        assert_eq!(entry.best_score, None);
    }

    #[test]
    fn resolve_song_id_indexes_unknown_file_then_reuses_id() {
        let dir = tempfile::tempdir().unwrap();
        let repo = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let mid = dir.path().join("t.mid");
        std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid"), &mid).unwrap();
        let id = resolve_song_id(&repo, &mid).unwrap();
        assert_eq!(resolve_song_id(&repo, &mid).unwrap(), id);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    #[test]
    fn resolve_song_id_fails_for_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let repo = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        assert!(resolve_song_id(&repo, &dir.path().join("none.mid")).is_err());
    }

    #[test]
    fn record_result_saves_high_score() {
        let (_d, repo, id) = repo_with_song();
        record_result(&repo, id, &sample_score(), true).unwrap();
        let best = repo.get_best_score(id).unwrap().unwrap();
        assert_eq!(best.score, 1234);
        assert_eq!(best.stars, 3);
    }

    #[test]
    fn record_result_updates_play_count() {
        let (_d, repo, id) = repo_with_song();
        record_result(&repo, id, &sample_score(), true).unwrap();
        record_result(&repo, id, &sample_score(), true).unwrap();
        assert_eq!(repo.get_song(id).unwrap().unwrap().play_count, 2);
    }

    #[test]
    fn a_one_hand_run_updates_stats_but_saves_no_high_score() {
        let (_d, repo, id) = repo_with_song();
        record_result(&repo, id, &sample_score(), false).unwrap();
        assert!(repo.get_best_score(id).unwrap().is_none());
        let song = repo.get_song(id).unwrap().unwrap();
        assert_eq!(song.play_count, 1);
        assert!(song.last_played_at.is_some());
    }
}
