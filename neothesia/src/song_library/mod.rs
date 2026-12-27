pub mod background_scan;
pub mod database;
pub mod hand_roles;
pub mod models;
pub mod parser;
pub mod results;
pub mod scanner;

pub use background_scan::{BackgroundScan, ScanProgress};
pub use database::{DatabaseError, SongRepository, SqliteSongRepository};
pub use models::{DifficultyBand, FilterState, LengthBucket, Played, SongEntry, SortPreference};
pub use scanner::SongScanner;

// Re-export commonly used types
pub type SongLibraryDatabase = SqliteSongRepository;

use std::path::PathBuf;

/// Get the default database path
pub fn default_db_path() -> PathBuf {
    crate::utils::config_root()
        .unwrap_or_else(|| PathBuf::from(".").join("neothesia"))
        .join("song_library.db")
}

/// Initialize the song library with default settings
pub fn init_song_library() -> Result<SongLibraryDatabase, DatabaseError> {
    let db_path = default_db_path();

    SongLibraryDatabase::new(db_path)
}
