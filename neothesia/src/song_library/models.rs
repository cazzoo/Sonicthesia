use chrono::{DateTime, Utc};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct SongMetadata {
    pub name: String,
    pub duration_secs: u32,
    pub track_count: usize,
    pub note_count: usize,
    pub tempo_changes: usize,
    pub genre: Option<String>,
    pub labels: Vec<String>,
    pub composer: Option<String>,
    /// Cover image found next to the file at scan time.
    pub cover_path: Option<PathBuf>,
}

#[derive(Debug, Clone)]
pub struct SongEntry {
    pub id: i64,
    pub file_path: std::path::PathBuf,
    pub name: String,
    pub difficulty: u8,
    pub duration_secs: u32,
    pub track_count: usize,
    pub play_count: u32,
    pub last_score: Option<f32>,
    pub best_score: Option<f32>,
    pub last_played_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub genre: Option<String>,
    pub labels: Vec<String>,
    pub composer: Option<String>,
    pub cover_path: Option<PathBuf>,
    /// Best star rating earned, 0 to 5.
    pub best_stars: u8,
}

#[derive(Debug, Clone)]
pub struct HighScoreEntry {
    pub id: i64,
    pub song_id: i64,
    pub score: u64,
    pub accuracy: f64,
    pub streak: u32,
    pub stars: u32,
    pub perfect_count: u32,
    pub good_count: u32,
    pub okay_count: u32,
    pub miss_count: u32,
    pub played_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Copy, Default)]
pub enum SortPreference {
    #[default]
    NameAsc,
    NameDesc,
    DifficultyAsc,
    DifficultyDesc,
    PlayCountDesc,
    PlayCountAsc,
    LastPlayedDesc,
    LastPlayedAsc,
    LastScoreDesc,
    LastScoreAsc,
    GenreAsc,
    GenreDesc,
    CreatedDesc,
    DurationAsc,
    BestScoreDesc,
}

#[derive(Debug, Clone, Default)]
pub struct FilterState {
    pub difficulty_min: Option<u8>,
    pub difficulty_max: Option<u8>,
    /// Difficulty bands to keep; empty means any.
    pub difficulty_bands: Vec<DifficultyBand>,
    pub length: Option<LengthBucket>,
    pub played: Played,
    pub search_query: Option<String>,
    pub genre: Option<String>,
    pub score_min: Option<f32>,
    pub score_max: Option<f32>,
}

pub fn calculate_difficulty(metadata: &SongMetadata) -> u8 {
    // Handle edge case of zero duration
    let note_density = if metadata.duration_secs > 0 {
        metadata.note_count as f32 / metadata.duration_secs as f32
    } else {
        0.0
    };

    let track_factor = metadata.track_count as f32 / 10.0;
    let tempo_factor = (metadata.tempo_changes as f32 / 50.0).min(1.0);

    // Weighted score (0-10)
    let score = (note_density / 5.0) * 5.0 + track_factor * 3.0 + tempo_factor * 2.0;

    score.clamp(1.0, 10.0) as u8
}

#[allow(dead_code)]
pub fn difficulty_label(difficulty: u8) -> &'static str {
    DifficultyBand::of(difficulty).map_or("Unknown", DifficultyBand::label)
}

/// Difficulty grouped for filtering: Easy 1-3, Medium 4-7, Hard 8-10.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Used by the Library scene in a later task.
#[allow(dead_code)]
pub enum DifficultyBand {
    Easy,
    Medium,
    Hard,
}

#[allow(dead_code)]
impl DifficultyBand {
    pub const ALL: [DifficultyBand; 3] = [Self::Easy, Self::Medium, Self::Hard];

    /// The band of a 1-10 difficulty (`None` outside that range).
    pub fn of(difficulty: u8) -> Option<Self> {
        match difficulty {
            1..=3 => Some(Self::Easy),
            4..=7 => Some(Self::Medium),
            8..=10 => Some(Self::Hard),
            _ => None,
        }
    }

    /// Inclusive difficulty range of the band.
    pub fn range(self) -> (u8, u8) {
        match self {
            Self::Easy => (1, 3),
            Self::Medium => (4, 7),
            Self::Hard => (8, 10),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Easy => "Easy",
            Self::Medium => "Medium",
            Self::Hard => "Hard",
        }
    }
}

/// Song length grouped for filtering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Used by the Library scene in a later task.
#[allow(dead_code)]
pub enum LengthBucket {
    /// Under 120 s.
    Under2,
    /// 120 to 300 s inclusive.
    From2To5,
    /// Over 300 s.
    Over5,
}

#[allow(dead_code)]
impl LengthBucket {
    pub const ALL: [LengthBucket; 3] = [Self::Under2, Self::From2To5, Self::Over5];

    pub fn of(duration_secs: u32) -> Self {
        match duration_secs {
            0..=119 => Self::Under2,
            120..=300 => Self::From2To5,
            _ => Self::Over5,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Under2 => "Under 2 min",
            Self::From2To5 => "2\u{2013}5 min",
            Self::Over5 => "Over 5 min",
        }
    }
}

/// Whether a song has been played.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
// Used by the Library scene in a later task.
#[allow(dead_code)]
#[allow(clippy::enum_variant_names)]
pub enum Played {
    #[default]
    Any,
    NotYet,
    Played,
}

/// Split a file stem `"Composer - Title"` into `(title, composer)`, at the first `" - "`.
/// An empty side means no split. Both sides are trimmed.
pub fn split_title_composer(stem: &str) -> (String, Option<String>) {
    if let Some((composer, title)) = stem.split_once(" - ") {
        let (composer, title) = (composer.trim(), title.trim());
        if !composer.is_empty() && !title.is_empty() {
            return (title.to_string(), Some(composer.to_string()));
        }
    }
    (stem.trim().to_string(), None)
}

/// A song played recently, for Home's recent list.
#[derive(Debug, Clone, PartialEq)]
pub struct RecentSong {
    pub title: String,
    pub composer: Option<String>,
    pub path: std::path::PathBuf,
    /// Best accuracy, 0 to 100.
    pub best_score: Option<u8>,
    pub last_played_at: DateTime<Utc>,
}

/// A library song named by its file, for suggestions.
#[derive(Debug, Clone, PartialEq)]
pub struct SongRef {
    pub title: String,
    pub path: std::path::PathBuf,
    pub duration_secs: u32,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_title_composer_cases() {
        assert_eq!(
            split_title_composer("Erik Satie - Gymnop\u{e9}die No. 1"),
            ("Gymnop\u{e9}die No. 1".to_string(), Some("Erik Satie".to_string()))
        );
        assert_eq!(split_title_composer("F\u{fc}r Elise"), ("F\u{fc}r Elise".to_string(), None));
        assert_eq!(split_title_composer(" - x"), ("- x".to_string(), None));
        assert_eq!(split_title_composer("x - "), ("x -".to_string(), None));
        assert_eq!(
            split_title_composer("  Bach  -  Air - Suite 3 "),
            ("Air - Suite 3".to_string(), Some("Bach".to_string()))
        );
        assert_eq!(split_title_composer("Well-Tempered"), ("Well-Tempered".to_string(), None));
    }

    #[test]
    fn bands_and_buckets_have_one_source_of_truth() {
        for d in 1..=10u8 {
            let band = DifficultyBand::of(d).unwrap();
            let (lo, hi) = band.range();
            assert!((lo..=hi).contains(&d));
            assert_eq!(difficulty_label(d), band.label());
        }
        assert_eq!(DifficultyBand::of(0), None);
        assert_eq!(DifficultyBand::of(11), None);
        assert_eq!(difficulty_label(0), "Unknown");
        assert_eq!(LengthBucket::of(119), LengthBucket::Under2);
        assert_eq!(LengthBucket::of(120), LengthBucket::From2To5);
        assert_eq!(LengthBucket::of(300), LengthBucket::From2To5);
        assert_eq!(LengthBucket::of(301), LengthBucket::Over5);
    }
}
