use chrono::{DateTime, Utc};

#[derive(Debug, Clone)]
pub struct SongMetadata {
    pub name: String,
    pub duration_secs: u32,
    pub track_count: usize,
    pub note_count: usize,
    pub tempo_changes: usize,
    pub genre: Option<String>,
    pub labels: Vec<String>,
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
}

#[derive(Debug, Clone, Default)]
pub struct FilterState {
    pub difficulty_min: Option<u8>,
    pub difficulty_max: Option<u8>,
    pub played_only: bool,
    pub unplayed_only: bool,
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

pub fn difficulty_label(difficulty: u8) -> &'static str {
    match difficulty {
        1..=3 => "Easy",
        4..=7 => "Medium",
        8..=10 => "Hard",
        _ => "Unknown",
    }
}

/// A song played recently, for Home's recent list.
// Read by Home (a later 0c task); remove the allow then.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct RecentSong {
    pub title: String,
    pub composer: Option<String>,
    pub path: std::path::PathBuf,
    /// Best accuracy, 0 to 100.
    pub best_score: Option<u8>,
    pub last_played_at: DateTime<Utc>,
}

/// A library song named by its file, for suggestions.
// Read by Home (a later 0c task); remove the allow then.
#[allow(dead_code)]
#[derive(Debug, Clone)]
pub struct SongRef {
    pub title: String,
    pub path: std::path::PathBuf,
    pub duration_secs: u32,
}
