use chrono::{DateTime, Utc};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OptionalExtension, params};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use thiserror::Error;

use crate::song_library::models::{
    FilterState, HighScoreEntry, LengthBucket, Played, RecentSong, SongEntry, SongMetadata,
    SongRef, SortPreference, calculate_difficulty,
};

#[derive(Debug, Error)]
pub enum DatabaseError {
    #[error("SQLite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("Song not found: {0}")]
    SongNotFound(i64),
    #[error("Database path not set")]
    PathNotSet,
    #[error("Database initialization failed: {0}")]
    InitializationFailed(String),
}

pub type Result<T> = std::result::Result<T, DatabaseError>;

pub trait SongRepository: Send + Sync {
    fn upsert_song(&self, metadata: &SongMetadata, file_path: &Path) -> Result<i64>;
    fn remove_song(&self, song_id: i64) -> Result<()>;
    fn get_song(&self, song_id: i64) -> Result<Option<SongEntry>>;
    fn list_songs(&self, sort: &SortPreference, filter: &FilterState) -> Result<Vec<SongEntry>>;
    fn update_stats(&self, song_id: i64, score: Option<f32>) -> Result<()>;
    fn update_genre(&self, song_id: i64, genre: Option<String>) -> Result<()>;
    fn update_labels(&self, song_id: i64, labels: Vec<String>) -> Result<()>;
    fn reset_score(&self, song_id: i64) -> Result<()>;
    fn song_count(&self) -> Result<usize>;
    fn save_high_score(
        &self,
        song_id: i64,
        score: u64,
        accuracy: f64,
        streak: u32,
        stars: u32,
        perfect_count: u32,
        good_count: u32,
        okay_count: u32,
        miss_count: u32,
    ) -> Result<()>;
    fn get_high_scores(&self, song_id: i64, limit: i64) -> Result<Vec<HighScoreEntry>>;
    fn get_best_score(&self, song_id: i64) -> Result<Option<HighScoreEntry>>;
    fn find_song_id_by_path(&self, path: &Path) -> Result<Option<i64>>;
    /// Songs played before, most recent first. Never-played songs are left out.
    fn recent_songs(&self, limit: usize) -> Result<Vec<RecentSong>>;
    /// The shortest songs with a known duration, shortest first.
    fn shortest_songs(&self, limit: usize) -> Result<Vec<SongRef>>;
}

const RUNS_SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS runs (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        song_key TEXT NOT NULL,
        started_at INTEGER NOT NULL,
        speed REAL NOT NULL,
        timed INTEGER NOT NULL,
        mode TEXT,
        hands TEXT,
        speed_pct INTEGER
    );
    CREATE INDEX IF NOT EXISTS idx_runs_song_key ON runs(song_key, started_at);
    CREATE TABLE IF NOT EXISTS run_notes (
        run_id INTEGER NOT NULL REFERENCES runs(id) ON DELETE CASCADE,
        idx INTEGER NOT NULL,
        time_s REAL NOT NULL,
        pitch INTEGER NOT NULL,
        hand INTEGER NOT NULL,
        hit INTEGER NOT NULL,
        timing_ms REAL NOT NULL DEFAULT 0.0,
        wrong_near INTEGER NOT NULL DEFAULT 0,
        PRIMARY KEY (run_id, idx)
    );
";

/// A song the player removed in a browser: kept, with its scores, and left out of lists.
fn gone(path: &Path) -> bool {
    crate::added_songs::is_removed(path)
}

const CURRENT_SCHEMA_VERSION: i32 = 12;

struct DatabaseConnection {
    conn: Connection,
}

impl DatabaseConnection {
    fn new(db_path: &Path) -> Result<Self> {
        let db_path_str = db_path.parent().ok_or_else(|| {
            DatabaseError::InitializationFailed("Invalid database path".to_string())
        })?;

        platform::fs::create_dir_all(db_path_str).map_err(|e| {
            DatabaseError::InitializationFailed(format!(
                "Failed to create database directory: {}",
                e
            ))
        })?;

        // SQLite's own errors are passed on: their code says whether the file is damaged.
        let conn = open_connection(db_path)?;
        // Until the library has been read, closing it must not fold the `-wal` into it or
        // delete it: a damaged pair is kept as it was.
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;

        Ok(Self { conn })
    }

    fn initialize_schema(&mut self) -> Result<()> {
        // An up to date library is opened without writing to it.
        if self
            .stored_version()?
            .is_some_and(|v| v >= CURRENT_SCHEMA_VERSION)
        {
            return Ok(());
        }
        // One transaction for all steps and the version, taken at once so that a second
        // connection waits and then finds the work done.
        self.conn.execute_batch("BEGIN IMMEDIATE")?;
        let done = self
            .upgrade()
            .and_then(|()| self.conn.execute_batch("COMMIT").map_err(Into::into));
        if done.is_err() {
            let _ = self.conn.execute_batch("ROLLBACK");
        }
        done
    }

    /// `None` for a new database. Any failure to ask is an error.
    fn stored_version(&self) -> Result<Option<i32>> {
        let has_table: bool = self.conn.query_row(
            "SELECT COUNT(*) > 0 FROM sqlite_master WHERE name = 'schema_version'",
            [],
            |r| r.get(0),
        )?;
        if !has_table {
            return Ok(None);
        }
        Ok(self
            .conn
            .query_row("SELECT version FROM schema_version", [], |row| row.get(0))
            .optional()?)
    }

    fn upgrade(&mut self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY
            )",
            [],
        )?;

        match self.stored_version()? {
            None => {
                self.create_schema()?;
                self.conn.execute(
                    "INSERT INTO schema_version (version) VALUES (?1)",
                    params![CURRENT_SCHEMA_VERSION],
                )?;
            }
            Some(version) if version < CURRENT_SCHEMA_VERSION => self.run_migrations(version)?,
            Some(_) => {}
        }
        Ok(())
    }

    /// Add a column unless a half finished migration of an earlier build already did.
    fn add_column(&self, table: &str, column: &str, definition: &str) -> Result<()> {
        let has: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM pragma_table_info(?1) WHERE name = ?2",
            [table, column],
            |r| r.get(0),
        )?;
        if has == 0 {
            self.conn.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),
                [],
            )?;
        }
        Ok(())
    }

    fn run_migrations(&mut self, from_version: i32) -> Result<()> {
        if from_version < 2 {
            self.migrate_to_v2()?;
        }
        if from_version < 3 {
            self.migrate_to_v3()?;
        }
        if from_version < 4 {
            self.migrate_to_v4()?;
        }
        if from_version < 5 {
            self.migrate_to_v5()?;
        }
        if from_version < 6 {
            self.migrate_to_v6()?;
        }
        if from_version < 7 {
            self.migrate_to_v7()?;
        }
        if from_version < 8 {
            self.migrate_to_v8()?;
        }
        if from_version < 9 {
            self.migrate_to_v9()?;
        }
        if from_version < 10 {
            self.migrate_to_v10()?;
        }
        if from_version < 11 {
            self.migrate_to_v11()?;
        }
        if from_version < 12 {
            self.migrate_to_v12()?;
        }

        Ok(())
    }

    fn migrate_to_v2(&mut self) -> Result<()> {
        self.add_column("songs", "genre", "TEXT")?;
        self.add_column("songs", "labels", "TEXT")?;

        self.conn
            .execute("UPDATE schema_version SET version = 2", [])?;

        Ok(())
    }

    fn migrate_to_v3(&mut self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS achievements (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL,
                description TEXT NOT NULL,
                unlocked_at INTEGER,
                progress REAL DEFAULT 0.0
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS challenges (
                id TEXT PRIMARY KEY,
                challenge_type TEXT NOT NULL,
                target REAL NOT NULL,
                progress REAL DEFAULT 0.0,
                completed INTEGER DEFAULT 0,
                created_at INTEGER NOT NULL,
                expires_at INTEGER NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS high_scores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                song_id INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
                score INTEGER NOT NULL,
                accuracy REAL NOT NULL,
                streak INTEGER NOT NULL,
                stars INTEGER NOT NULL,
                perfect_count INTEGER NOT NULL DEFAULT 0,
                good_count INTEGER NOT NULL DEFAULT 0,
                okay_count INTEGER NOT NULL DEFAULT 0,
                miss_count INTEGER NOT NULL DEFAULT 0,
                played_at INTEGER NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_high_scores_song_id ON high_scores(song_id)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_high_scores_score ON high_scores(score DESC)",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS learning_progress (
                path_id TEXT NOT NULL,
                stage_id TEXT NOT NULL,
                completed INTEGER DEFAULT 0,
                completed_at INTEGER,
                PRIMARY KEY (path_id, stage_id)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS skill_metrics (
                date INTEGER PRIMARY KEY,
                avg_accuracy REAL DEFAULT 0.0,
                avg_streak INTEGER DEFAULT 0,
                max_streak INTEGER DEFAULT 0,
                songs_played INTEGER DEFAULT 0,
                total_play_time INTEGER DEFAULT 0
            )",
            [],
        )?;

        self.add_column("songs", "best_stars", "INTEGER DEFAULT 0")?;
        self.add_column("songs", "best_streak", "INTEGER DEFAULT 0")?;

        self.conn
            .execute("UPDATE schema_version SET version = 3", [])?;

        Ok(())
    }

    /// Course lesson progress replaces the unused learning-path tables.
    fn migrate_to_v4(&mut self) -> Result<()> {
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS lesson_progress (
                course_id TEXT NOT NULL,
                lesson_id TEXT NOT NULL,
                best_stars INTEGER NOT NULL DEFAULT 0,
                best_accuracy REAL NOT NULL DEFAULT 0.0,
                attempts INTEGER NOT NULL DEFAULT 0,
                skipped INTEGER NOT NULL DEFAULT 0,
                last_day INTEGER NOT NULL DEFAULT 0,
                review_step INTEGER NOT NULL DEFAULT 0,
                due_day INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (course_id, lesson_id)
            )",
            [],
        )?;

        self.conn
            .execute("DROP TABLE IF EXISTS learning_progress", [])?;
        self.conn
            .execute("DROP TABLE IF EXISTS skill_metrics", [])?;

        self.conn
            .execute("UPDATE schema_version SET version = 4", [])?;

        Ok(())
    }

    /// Per-note run recordings for weakness coaching.
    fn migrate_to_v5(&mut self) -> Result<()> {
        self.conn.execute_batch(RUNS_SCHEMA)?;
        self.conn
            .execute("UPDATE schema_version SET version = 5", [])?;
        Ok(())
    }

    /// Progression state replaces the unused score-only achievements and challenges tables.
    fn migrate_to_v6(&mut self) -> Result<()> {
        self.conn.execute_batch(crate::progress::store::SCHEMA)?;
        self.conn.execute("DROP TABLE IF EXISTS achievements", [])?;
        self.conn.execute("DROP TABLE IF EXISTS challenges", [])?;
        self.conn
            .execute("UPDATE schema_version SET version = 6", [])?;
        Ok(())
    }

    /// Songs and courses downloaded from the community server.
    fn migrate_to_v7(&mut self) -> Result<()> {
        self.conn.execute_batch(crate::community::local::SCHEMA)?;
        self.conn
            .execute("UPDATE schema_version SET version = 7", [])?;
        Ok(())
    }

    /// Song fingerprints and ranked scores waiting to be sent.
    fn migrate_to_v8(&mut self) -> Result<()> {
        self.conn
            .execute_batch(crate::community::fingerprint::SCHEMA)?;
        self.conn.execute_batch(crate::community::scores::SCHEMA)?;
        self.conn
            .execute("UPDATE schema_version SET version = 8", [])?;
        Ok(())
    }

    /// Composer and cached cover image path per song.
    fn migrate_to_v9(&mut self) -> Result<()> {
        self.add_column("songs", "composer", "TEXT")?;
        self.add_column("songs", "cover_path", "TEXT")?;
        self.conn
            .execute("UPDATE schema_version SET version = 9", [])?;
        Ok(())
    }

    /// Mode, hands and speed of each run, for the Profile's recent runs. Older runs keep NULL.
    fn migrate_to_v10(&mut self) -> Result<()> {
        // `RUNS_SCHEMA` already has the columns, so a table made by it needs no ALTER.
        self.conn.execute_batch(RUNS_SCHEMA)?;
        for (col, ty) in [
            ("mode", "TEXT"),
            ("hands", "TEXT"),
            ("speed_pct", "INTEGER"),
        ] {
            self.add_column("runs", col, ty)?;
        }
        self.conn
            .execute("UPDATE schema_version SET version = 10", [])?;
        Ok(())
    }

    /// The hand the player gave each track of a song.
    fn migrate_to_v11(&mut self) -> Result<()> {
        self.conn
            .execute_batch(crate::song_library::hand_roles::SCHEMA)?;
        self.conn
            .execute("UPDATE schema_version SET version = 11", [])?;
        Ok(())
    }

    /// What the synced space needs: the shadow of the server's records, ids for the rows that
    /// are united across computers, and when each song's hands were chosen.
    fn migrate_to_v12(&mut self) -> Result<()> {
        crate::community::sync::migrate(&self.conn)?;
        self.conn
            .execute("UPDATE schema_version SET version = 12", [])?;
        Ok(())
    }

    fn create_schema(&mut self) -> Result<()> {
        self.conn
            .execute_batch(crate::song_library::hand_roles::SCHEMA)?;
        self.conn.execute_batch(RUNS_SCHEMA)?;
        self.conn.execute_batch(crate::community::local::SCHEMA)?;
        self.conn
            .execute_batch(crate::community::fingerprint::SCHEMA)?;
        self.conn.execute_batch(crate::community::scores::SCHEMA)?;
        self.conn.execute_batch(crate::progress::store::SCHEMA)?;
        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS songs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                file_path TEXT NOT NULL UNIQUE,
                name TEXT NOT NULL,
                difficulty INTEGER NOT NULL,
                duration INTEGER NOT NULL,
                track_count INTEGER NOT NULL,
                note_count INTEGER NOT NULL,
                tempo_changes INTEGER NOT NULL,
                file_size INTEGER NOT NULL,
                file_modified INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                indexed_at INTEGER NOT NULL,
                genre TEXT,
                labels TEXT,
                best_stars INTEGER DEFAULT 0,
                best_streak INTEGER DEFAULT 0,
                composer TEXT,
                cover_path TEXT
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS song_stats (
                song_id INTEGER PRIMARY KEY REFERENCES songs(id) ON DELETE CASCADE,
                play_count INTEGER NOT NULL DEFAULT 0,
                last_score REAL,
                best_score REAL,
                last_played_at INTEGER,
                first_played_at INTEGER
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS high_scores (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                song_id INTEGER NOT NULL REFERENCES songs(id) ON DELETE CASCADE,
                score INTEGER NOT NULL,
                accuracy REAL NOT NULL,
                streak INTEGER NOT NULL,
                stars INTEGER NOT NULL,
                perfect_count INTEGER NOT NULL DEFAULT 0,
                good_count INTEGER NOT NULL DEFAULT 0,
                okay_count INTEGER NOT NULL DEFAULT 0,
                miss_count INTEGER NOT NULL DEFAULT 0,
                played_at INTEGER NOT NULL
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE TABLE IF NOT EXISTS lesson_progress (
                course_id TEXT NOT NULL,
                lesson_id TEXT NOT NULL,
                best_stars INTEGER NOT NULL DEFAULT 0,
                best_accuracy REAL NOT NULL DEFAULT 0.0,
                attempts INTEGER NOT NULL DEFAULT 0,
                skipped INTEGER NOT NULL DEFAULT 0,
                last_day INTEGER NOT NULL DEFAULT 0,
                review_step INTEGER NOT NULL DEFAULT 0,
                due_day INTEGER NOT NULL DEFAULT 0,
                PRIMARY KEY (course_id, lesson_id)
            )",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_songs_name ON songs(name)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_songs_difficulty ON songs(difficulty)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_song_stats_last_played ON song_stats(last_played_at)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_song_stats_play_count ON song_stats(play_count)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_songs_file_path ON songs(file_path)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_high_scores_song_id ON high_scores(song_id)",
            [],
        )?;

        self.conn.execute(
            "CREATE INDEX IF NOT EXISTS idx_high_scores_score ON high_scores(score DESC)",
            [],
        )?;

        crate::community::sync::migrate(&self.conn)?;

        Ok(())
    }
}

/// Opens a connection with `lower_u`, a lower-casing that covers every letter (SQLite's own
/// `lower` only knows ASCII), so a search ignores case for accented letters too.
fn open_connection(path: &Path) -> rusqlite::Result<Connection> {
    use rusqlite::functions::FunctionFlags;
    let conn = Connection::open(path)?;
    conn.create_scalar_function(
        "lower_u",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| Ok(ctx.get::<Option<String>>(0)?.map(|s| s.to_lowercase())),
    )?;
    Ok(conn)
}

fn is_damaged(error: &DatabaseError) -> bool {
    use rusqlite::ErrorCode::{DatabaseCorrupt, NotADatabase};
    matches!(
        error,
        DatabaseError::Sqlite(e)
            if matches!(e.sqlite_error_code(), Some(DatabaseCorrupt | NotADatabase))
    )
}

/// Rename the database and its `-wal` and `-shm` files to a free
/// `<name>.damaged-<seconds>.db` name, and return that name. Nothing is overwritten.
fn move_aside(db_path: &Path) -> std::io::Result<String> {
    let with_suffix = |path: &Path, suffix: &str| {
        let mut name = path.as_os_str().to_os_string();
        name.push(suffix);
        PathBuf::from(name)
    };
    let stem = db_path.file_stem().unwrap_or_default().to_string_lossy();
    let secs = platform::time::SystemTime::now()
        .duration_since(platform::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let taken = |p: &Path| platform::fs::symlink_metadata(p).is_ok();
    let (name, target) = (1..1000)
        .map(|n| match n {
            1 => format!("{stem}.damaged-{secs}.db"),
            n => format!("{stem}.damaged-{secs}-{n}.db"),
        })
        .map(|name| (name.clone(), db_path.with_file_name(name)))
        .find(|(_, target)| {
            ["", "-wal", "-shm"]
                .iter()
                .all(|s| !taken(&with_suffix(target, s)))
        })
        .ok_or_else(|| std::io::Error::other("no free name"))?;

    // The database goes last: a new one must never meet the old `-wal`.
    let mut moved = Vec::new();
    for suffix in ["-wal", "-shm", ""] {
        let from = with_suffix(db_path, suffix);
        if !taken(&from) {
            continue;
        }
        let to = with_suffix(&target, suffix);
        if let Err(e) = platform::fs::rename(&from, &to) {
            for (from, to) in moved {
                let _ = platform::fs::rename(to, from);
            }
            return Err(e);
        }
        moved.push((from, to));
    }
    Ok(name)
}

const SONG_COLUMNS: &str = "s.id, s.file_path, s.name, s.difficulty, s.duration, s.track_count,
    COALESCE(stats.play_count, 0) as play_count, stats.last_score, stats.best_score,
    stats.last_played_at, s.created_at, s.genre, s.labels, s.composer, s.cover_path,
    COALESCE(s.best_stars, 0)";

fn song_from_row(row: &rusqlite::Row<'_>) -> rusqlite::Result<SongEntry> {
    let labels_json: Option<String> = row.get(12)?;
    let labels = labels_json
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    Ok(SongEntry {
        id: row.get(0)?,
        file_path: PathBuf::from(row.get::<_, String>(1)?),
        name: row.get(2)?,
        difficulty: row.get(3)?,
        duration_secs: row.get(4)?,
        track_count: row.get(5)?,
        play_count: row.get(6)?,
        last_score: row.get(7)?,
        best_score: row.get(8)?,
        last_played_at: row
            .get::<_, Option<i64>>(9)?
            .map(|ts| DateTime::from_timestamp(ts, 0).unwrap()),
        created_at: DateTime::from_timestamp(row.get(10)?, 0).unwrap(),
        genre: row.get(11)?,
        labels,
        composer: row.get(13)?,
        cover_path: row.get::<_, Option<String>>(14)?.map(PathBuf::from),
        best_stars: row.get::<_, i64>(15)?.clamp(0, 5) as u8,
    })
}

pub struct SqliteSongRepository {
    _db: Arc<Mutex<DatabaseConnection>>,
    db_path: PathBuf,
}

impl SqliteSongRepository {
    pub fn new(db_path: PathBuf) -> Result<Self> {
        let mut db_conn = DatabaseConnection::new(&db_path)?;
        db_conn.initialize_schema()?;
        db_conn
            .conn
            .set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, false)?;

        Ok(Self {
            _db: Arc::new(Mutex::new(db_conn)),
            db_path,
        })
    }

    /// [`Self::new`], but a library that SQLite reports as damaged is moved aside (kept,
    /// under the returned file name) and a new one is started. Any other failure is returned
    /// and the file is left alone.
    pub fn open_or_recover(db_path: PathBuf) -> Result<(Self, Option<String>)> {
        match Self::new(db_path.clone()) {
            Ok(repo) => Ok((repo, None)),
            Err(e) if is_damaged(&e) => {
                log::error!("the song library is damaged: {e}");
                let kept = move_aside(&db_path).map_err(|io| {
                    DatabaseError::InitializationFailed(format!(
                        "cannot move the damaged library aside: {io}"
                    ))
                })?;
                log::warn!("damaged song library kept as {kept}");
                Self::new(db_path).map(|repo| (repo, Some(kept)))
            }
            Err(e) => Err(e),
        }
    }

    pub(crate) fn default_db_path() -> Result<PathBuf> {
        crate::utils::config_root()
            .map(|base_dir| base_dir.join("song_library.db"))
            .ok_or(DatabaseError::PathNotSet)
    }

    pub fn path(&self) -> &Path {
        &self.db_path
    }

    fn get_connection(&self) -> Result<Connection> {
        open_connection(&self.db_path).map_err(Into::into)
    }

    /// Connection for sibling modules (course progress).
    pub(crate) fn connection(&self) -> Result<Connection> {
        self.get_connection()
    }

    fn build_where_clause(filter: &FilterState) -> (String, Vec<Box<dyn rusqlite::ToSql>>) {
        let mut conditions = Vec::new();
        let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

        if let Some(min_diff) = filter.difficulty_min {
            conditions.push("(s.difficulty >= ?)".to_string());
            params.push(Box::new(min_diff));
        }

        if let Some(max_diff) = filter.difficulty_max {
            conditions.push("(s.difficulty <= ?)".to_string());
            params.push(Box::new(max_diff));
        }

        if !filter.difficulty_bands.is_empty() {
            let ranges: Vec<String> = filter
                .difficulty_bands
                .iter()
                .map(|band| {
                    let (lo, hi) = band.range();
                    format!("s.difficulty BETWEEN {lo} AND {hi}")
                })
                .collect();
            conditions.push(format!("({})", ranges.join(" OR ")));
        }

        match filter.length {
            Some(LengthBucket::Under2) => conditions.push("(s.duration < 120)".to_string()),
            Some(LengthBucket::From2To5) => {
                conditions.push("(s.duration >= 120 AND s.duration <= 300)".to_string())
            }
            Some(LengthBucket::Over5) => conditions.push("(s.duration > 300)".to_string()),
            None => {}
        }

        match filter.played {
            Played::Any => {}
            Played::Played => conditions.push("(stats.play_count > 0)".to_string()),
            Played::NotYet => {
                conditions.push("(stats.play_count = 0 OR stats.play_count IS NULL)".to_string())
            }
        }

        if let Some(query) = &filter.search_query {
            let query = query.trim();
            if !query.is_empty() {
                conditions.push(
                    "(instr(lower_u(s.name), ?) > 0 OR instr(lower_u(s.composer), ?) > 0)"
                        .to_string(),
                );
                let needle = query.to_lowercase();
                params.push(Box::new(needle.clone()));
                params.push(Box::new(needle));
            }
        }

        if let Some(genre) = &filter.genre {
            if !genre.trim().is_empty() {
                conditions.push("(instr(lower_u(s.genre), ?) > 0)".to_string());
                params.push(Box::new(genre.to_lowercase()));
            }
        }

        if let Some(min_score) = filter.score_min {
            conditions.push("(stats.best_score >= ?)".to_string());
            params.push(Box::new(min_score));
        }

        if let Some(max_score) = filter.score_max {
            conditions.push("(stats.best_score <= ?)".to_string());
            params.push(Box::new(max_score));
        }

        let where_clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };

        (where_clause, params)
    }

    fn build_order_clause(sort: &SortPreference) -> &'static str {
        match sort {
            SortPreference::NameAsc => "ORDER BY s.name ASC, s.id ASC",
            SortPreference::NameDesc => "ORDER BY s.name DESC, s.id ASC",
            SortPreference::DifficultyAsc => "ORDER BY s.difficulty ASC, s.id ASC",
            SortPreference::DifficultyDesc => "ORDER BY s.difficulty DESC, s.id ASC",
            SortPreference::PlayCountDesc => "ORDER BY stats.play_count DESC, s.id ASC",
            SortPreference::PlayCountAsc => "ORDER BY stats.play_count ASC, s.id ASC",
            SortPreference::LastPlayedDesc => "ORDER BY stats.last_played_at DESC, s.id ASC",
            SortPreference::LastPlayedAsc => "ORDER BY stats.last_played_at ASC, s.id ASC",
            SortPreference::LastScoreDesc => "ORDER BY stats.last_score DESC, s.id ASC",
            SortPreference::LastScoreAsc => "ORDER BY stats.last_score ASC, s.id ASC",
            SortPreference::GenreAsc => "ORDER BY s.genre ASC, s.id ASC",
            SortPreference::GenreDesc => "ORDER BY s.genre DESC, s.id ASC",
            SortPreference::CreatedDesc => "ORDER BY s.created_at DESC, s.id DESC",
            SortPreference::DurationAsc => "ORDER BY s.duration ASC, s.id ASC",
            SortPreference::BestScoreDesc => {
                "ORDER BY stats.best_score IS NULL, stats.best_score DESC, s.id ASC"
            }
        }
    }
}

impl SongRepository for SqliteSongRepository {
    fn upsert_song(&self, metadata: &SongMetadata, file_path: &Path) -> Result<i64> {
        let conn = self.get_connection()?;

        let (file_size, file_modified) = match platform::fs::metadata(file_path) {
            Ok(file_metadata) => {
                let modified = file_metadata
                    .modified()
                    .map_err(|e| {
                        DatabaseError::InitializationFailed(format!(
                            "Failed to get file modified time: {}",
                            e
                        ))
                    })?
                    .duration_since(platform::time::UNIX_EPOCH)
                    .map_err(|e| {
                        DatabaseError::InitializationFailed(format!(
                            "Failed to convert file time: {}",
                            e
                        ))
                    })?
                    .as_secs() as i64;
                (file_metadata.len(), modified)
            }
            Err(_) => (0, Utc::now().timestamp()),
        };

        let now = Utc::now().timestamp();

        let difficulty = calculate_difficulty(metadata);
        let labels_json =
            serde_json::to_string(&metadata.labels).unwrap_or_else(|_| "[]".to_string());

        conn.execute(
            "INSERT INTO songs (
                file_path, name, difficulty, duration, track_count, note_count, tempo_changes,
                file_size, file_modified, created_at, indexed_at, genre, labels, composer, cover_path
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15)
            ON CONFLICT(file_path) DO UPDATE SET
                name = excluded.name,
                difficulty = excluded.difficulty,
                duration = excluded.duration,
                track_count = excluded.track_count,
                note_count = excluded.note_count,
                tempo_changes = excluded.tempo_changes,
                file_size = excluded.file_size,
                file_modified = excluded.file_modified,
                indexed_at = excluded.indexed_at,
                genre = excluded.genre,
                labels = excluded.labels,
                composer = excluded.composer,
                cover_path = excluded.cover_path
            ",
            params![
                file_path.to_string_lossy(),
                metadata.name,
                difficulty,
                metadata.duration_secs as i64,
                metadata.track_count as i64,
                metadata.note_count as i64,
                metadata.tempo_changes as i64,
                file_size,
                file_modified,
                now,
                now,
                metadata.genre,
                labels_json,
                metadata.composer,
                metadata.cover_path.as_ref().map(|p| p.to_string_lossy().into_owned()),
            ],
        )?;

        let song_id: i64 = conn.query_row(
            "SELECT id FROM songs WHERE file_path = ?1",
            params![file_path.to_string_lossy()],
            |row| row.get(0),
        )?;

        conn.execute(
            "INSERT OR IGNORE INTO song_stats (song_id, play_count) VALUES (?1, 0)",
            params![song_id],
        )?;

        Ok(song_id)
    }

    fn remove_song(&self, song_id: i64) -> Result<()> {
        let conn = self.get_connection()?;

        let changes = conn.execute("DELETE FROM songs WHERE id = ?1", params![song_id])?;

        if changes == 0 {
            return Err(DatabaseError::SongNotFound(song_id));
        }

        Ok(())
    }

    fn get_song(&self, song_id: i64) -> Result<Option<SongEntry>> {
        let conn = self.get_connection()?;

        let mut stmt = conn.prepare(&format!(
            "SELECT {SONG_COLUMNS}
            FROM songs s
            LEFT JOIN song_stats stats ON s.id = stats.song_id
            WHERE s.id = ?1"
        ))?;

        match stmt.query_row(params![song_id], song_from_row) {
            Ok(entry) => Ok(Some(entry)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }

    fn list_songs(&self, sort: &SortPreference, filter: &FilterState) -> Result<Vec<SongEntry>> {
        let conn = self.get_connection()?;

        let (where_clause, params) = Self::build_where_clause(filter);
        let order_clause = Self::build_order_clause(sort);

        let query = format!(
            "SELECT {SONG_COLUMNS}
            FROM songs s
            LEFT JOIN song_stats stats ON s.id = stats.song_id
            {where_clause}
            {order_clause}"
        );

        let mut stmt = conn.prepare(&query)?;
        let param_refs: Vec<&dyn rusqlite::ToSql> = params.iter().map(|p| p.as_ref()).collect();
        let entries = stmt
            .query_map(param_refs.as_slice(), song_from_row)?
            .filter(|e| e.as_ref().map_or(true, |e| !gone(&e.file_path)))
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(entries)
    }

    fn recent_songs(&self, limit: usize) -> Result<Vec<RecentSong>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT s.name, s.file_path, st.best_score, st.last_played_at, s.composer
             FROM songs s JOIN song_stats st ON st.song_id = s.id
             WHERE st.last_played_at IS NOT NULL
             ORDER BY st.last_played_at DESC, s.id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let best: Option<f64> = row.get(2)?;
            Ok(RecentSong {
                title: row.get(0)?,
                composer: row.get(4)?,
                path: PathBuf::from(row.get::<_, String>(1)?),
                best_score: best.map(|b| b.round().clamp(0.0, 100.0) as u8),
                last_played_at: DateTime::from_timestamp(row.get(3)?, 0).unwrap_or_default(),
            })
        })?;
        rows.filter(|r| r.as_ref().map_or(true, |r| !gone(&r.path)))
            .take(limit)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    fn shortest_songs(&self, limit: usize) -> Result<Vec<SongRef>> {
        let conn = self.get_connection()?;
        let mut stmt = conn.prepare(
            "SELECT name, file_path, duration FROM songs
             WHERE duration > 0
             ORDER BY duration ASC, id ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SongRef {
                title: row.get(0)?,
                path: PathBuf::from(row.get::<_, String>(1)?),
                duration_secs: row.get::<_, i64>(2)?.max(0) as u32,
            })
        })?;
        rows.filter(|r| r.as_ref().map_or(true, |r| !gone(&r.path)))
            .take(limit)
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(Into::into)
    }

    fn update_stats(&self, song_id: i64, score: Option<f32>) -> Result<()> {
        let conn = self.get_connection()?;

        let now = Utc::now().timestamp();

        conn.execute(
            "INSERT INTO song_stats (song_id, play_count, last_score, best_score, last_played_at, first_played_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ON CONFLICT(song_id) DO UPDATE SET
                play_count = play_count + 1,
                last_score = CASE
                    WHEN excluded.last_score IS NOT NULL
                    THEN excluded.last_score
                    ELSE last_score
                END,
                best_score = CASE
                    WHEN excluded.best_score IS NOT NULL AND (best_score IS NULL OR excluded.best_score > best_score)
                    THEN excluded.best_score
                    ELSE best_score
                END,
                last_played_at = excluded.last_played_at,
                first_played_at = CASE
                    WHEN first_played_at IS NULL
                    THEN excluded.first_played_at
                    ELSE first_played_at
                END",
            params![
                song_id,
                1,
                score,
                score,
                now,
                now,
            ],
        )?;

        Ok(())
    }

    fn song_count(&self) -> Result<usize> {
        let conn = self.get_connection()?;

        let mut stmt = conn.prepare("SELECT file_path FROM songs")?;
        let mut count = 0;
        for path in stmt.query_map([], |row| row.get::<_, String>(0))? {
            count += usize::from(!gone(Path::new(&path?)));
        }

        Ok(count)
    }

    fn update_genre(&self, song_id: i64, genre: Option<String>) -> Result<()> {
        let conn = self.get_connection()?;

        conn.execute(
            "UPDATE songs SET genre = ?1 WHERE id = ?2",
            params![genre, song_id],
        )?;

        Ok(())
    }

    fn update_labels(&self, song_id: i64, labels: Vec<String>) -> Result<()> {
        let conn = self.get_connection()?;

        let labels_json = serde_json::to_string(&labels).unwrap_or_else(|_| "[]".to_string());

        conn.execute(
            "UPDATE songs SET labels = ?1 WHERE id = ?2",
            params![labels_json, song_id],
        )?;

        Ok(())
    }

    fn reset_score(&self, song_id: i64) -> Result<()> {
        let conn = self.get_connection()?;

        conn.execute(
            "UPDATE song_stats SET play_count = 0, last_score = NULL, best_score = NULL WHERE song_id = ?1",
            params![song_id],
        )?;

        Ok(())
    }

    fn save_high_score(
        &self,
        song_id: i64,
        score: u64,
        accuracy: f64,
        streak: u32,
        stars: u32,
        perfect_count: u32,
        good_count: u32,
        okay_count: u32,
        miss_count: u32,
    ) -> Result<()> {
        let conn = self.get_connection()?;
        let now = Utc::now().timestamp();

        conn.execute(
            "INSERT INTO high_scores (
                song_id, score, accuracy, streak, stars,
                perfect_count, good_count, okay_count, miss_count, played_at
            ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                song_id,
                score as i64,
                accuracy,
                streak as i64,
                stars as i64,
                perfect_count as i64,
                good_count as i64,
                okay_count as i64,
                miss_count as i64,
                now,
            ],
        )?;

        conn.execute(
            "UPDATE songs SET best_stars = MAX(COALESCE(best_stars, 0), ?1), best_streak = MAX(COALESCE(best_streak, 0), ?2) WHERE id = ?3",
            params![stars as i64, streak as i64, song_id],
        )?;

        Ok(())
    }

    fn get_high_scores(&self, song_id: i64, limit: i64) -> Result<Vec<HighScoreEntry>> {
        let conn = self.get_connection()?;

        let mut stmt = conn.prepare(
            "SELECT id, song_id, score, accuracy, streak, stars,
                    perfect_count, good_count, okay_count, miss_count, played_at
             FROM high_scores
             WHERE song_id = ?1
             ORDER BY score DESC
             LIMIT ?2",
        )?;

        let entries = stmt
            .query_map(params![song_id, limit], |row| {
                Ok(HighScoreEntry {
                    id: row.get(0)?,
                    song_id: row.get(1)?,
                    score: row.get::<_, i64>(2)? as u64,
                    accuracy: row.get(3)?,
                    streak: row.get::<_, i64>(4)? as u32,
                    stars: row.get::<_, i64>(5)? as u32,
                    perfect_count: row.get::<_, i64>(6)? as u32,
                    good_count: row.get::<_, i64>(7)? as u32,
                    okay_count: row.get::<_, i64>(8)? as u32,
                    miss_count: row.get::<_, i64>(9)? as u32,
                    played_at: DateTime::from_timestamp(row.get(10)?, 0).unwrap(),
                })
            })?
            .collect::<std::result::Result<Vec<_>, _>>()?;

        Ok(entries)
    }

    fn find_song_id_by_path(&self, path: &Path) -> Result<Option<i64>> {
        let conn = self.get_connection()?;
        let mut candidates = vec![path.to_path_buf()];
        if let Ok(canonical) = platform::fs::canonicalize(path)
            && canonical != path
        {
            candidates.push(canonical);
        }
        for candidate in candidates {
            match conn.query_row(
                "SELECT id FROM songs WHERE file_path = ?1",
                params![candidate.to_string_lossy().to_string()],
                |row| row.get::<_, i64>(0),
            ) {
                Ok(id) => return Ok(Some(id)),
                Err(rusqlite::Error::QueryReturnedNoRows) => {}
                Err(e) => return Err(e.into()),
            }
        }
        Ok(None)
    }

    fn get_best_score(&self, song_id: i64) -> Result<Option<HighScoreEntry>> {
        let conn = self.get_connection()?;

        let mut stmt = conn.prepare(
            "SELECT id, song_id, score, accuracy, streak, stars,
                    perfect_count, good_count, okay_count, miss_count, played_at
             FROM high_scores
             WHERE song_id = ?1
             ORDER BY score DESC
             LIMIT 1",
        )?;

        let result = stmt.query_row(params![song_id], |row| {
            Ok(HighScoreEntry {
                id: row.get(0)?,
                song_id: row.get(1)?,
                score: row.get::<_, i64>(2)? as u64,
                accuracy: row.get(3)?,
                streak: row.get::<_, i64>(4)? as u32,
                stars: row.get::<_, i64>(5)? as u32,
                perfect_count: row.get::<_, i64>(6)? as u32,
                good_count: row.get::<_, i64>(7)? as u32,
                okay_count: row.get::<_, i64>(8)? as u32,
                miss_count: row.get::<_, i64>(9)? as u32,
                played_at: DateTime::from_timestamp(row.get(10)?, 0).unwrap(),
            })
        });

        match result {
            Ok(entry) => Ok(Some(entry)),
            Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song_library::models::DifficultyBand;

    fn create_test_repo() -> (tempfile::TempDir, SqliteSongRepository) {
        let dir = tempfile::tempdir().unwrap();
        let db_path = dir.path().join("test_song_library.db");
        let repo = SqliteSongRepository::new(db_path).unwrap();
        (dir, repo)
    }

    #[test]
    fn migrates_v5_to_progression_schema() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        {
            let c = Connection::open(&path).unwrap();
            c.execute_batch(
                "CREATE TABLE schema_version (version INTEGER PRIMARY KEY);
                 INSERT INTO schema_version VALUES (5);
                 CREATE TABLE songs (id INTEGER PRIMARY KEY, file_path TEXT);
                 CREATE TABLE achievements (id TEXT PRIMARY KEY);
                 CREATE TABLE challenges (id TEXT PRIMARY KEY);",
            )
            .unwrap();
        }
        let repo = SqliteSongRepository::new(path).unwrap();
        let c = repo.connection().unwrap();
        let has = |t: &str| -> bool {
            c.query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = ?1",
                [t],
                |r| r.get::<_, i64>(0),
            )
            .unwrap()
                > 0
        };
        assert!(has("progress_state") && has("xp_events") && has("streak_days"));
        assert!(
            has("challenge_state")
                && has("achievement_state")
                && has("weak_tag_snapshots")
                && has("song_first_play")
        );
        assert!(!has("achievements") && !has("challenges"));
        assert!(has("community_items"));
        let v: i32 = c
            .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert!(has("song_fingerprints") && has("pending_scores"));
        assert_eq!(v, 12);
    }

    fn add_song(repo: &SqliteSongRepository, name: &str, secs: u32, path: &str) -> i64 {
        let metadata = SongMetadata {
            name: name.to_string(),
            duration_secs: secs,
            track_count: 1,
            note_count: 10,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };
        repo.upsert_song(&metadata, Path::new(path)).unwrap()
    }

    fn set_last_played(repo: &SqliteSongRepository, id: i64, at: i64, best: Option<f32>) {
        let c = repo.connection().unwrap();
        c.execute(
            "INSERT INTO song_stats (song_id, play_count, best_score, last_played_at) VALUES (?1, 1, ?2, ?3)
             ON CONFLICT(song_id) DO UPDATE SET best_score = excluded.best_score, last_played_at = excluded.last_played_at",
            params![id, best, at],
        )
        .unwrap();
    }

    #[test]
    fn recent_songs_orders_by_last_played_and_skips_unplayed() {
        let (_dir, repo) = create_test_repo();
        let a = add_song(&repo, "Ode to Joy", 100, "/s/a.mid");
        let b = add_song(&repo, "Greensleeves", 200, "/s/b.mid");
        let c = add_song(&repo, "Fur Elise", 300, "/s/c.mid");
        let _never = add_song(&repo, "Canon in D", 400, "/s/d.mid");
        let d = add_song(&repo, "Danny Boy", 500, "/s/e.mid");
        set_last_played(&repo, a, 1_000, Some(91.6));
        set_last_played(&repo, b, 3_000, None);
        set_last_played(&repo, c, 2_000, Some(40.0));
        // A stats row whose last_played_at is NULL does not count as played.
        repo.connection()
            .unwrap()
            .execute(
                "INSERT INTO song_stats (song_id, play_count) VALUES (?1, 0)
                 ON CONFLICT(song_id) DO UPDATE SET last_played_at = NULL",
                params![d],
            )
            .unwrap();
        let all = repo.recent_songs(10).unwrap();
        let names: Vec<_> = all.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(names, ["Greensleeves", "Fur Elise", "Ode to Joy"]);
        assert_eq!(all[0].best_score, None);
        assert_eq!(all[2].best_score, Some(92));
        assert_eq!(all[0].path, PathBuf::from("/s/b.mid"));
        assert_eq!(all[0].composer, None);
        assert_eq!(all[0].last_played_at.timestamp(), 3_000);
        assert_eq!(repo.recent_songs(2).unwrap().len(), 2);
        assert!(repo.recent_songs(0).unwrap().is_empty());
    }

    #[test]
    fn shortest_songs_orders_by_duration_and_skips_unknown() {
        let (_dir, repo) = create_test_repo();
        add_song(&repo, "Canon in D", 400, "/s/a.mid");
        add_song(&repo, "Ode to Joy", 90, "/s/b.mid");
        add_song(&repo, "Unknown Length", 0, "/s/c.mid");
        add_song(&repo, "Greensleeves", 150, "/s/d.mid");
        let two = repo.shortest_songs(2).unwrap();
        let names: Vec<_> = two.iter().map(|s| s.title.as_str()).collect();
        assert_eq!(names, ["Ode to Joy", "Greensleeves"]);
        assert_eq!(two[0].duration_secs, 90);
        assert_eq!(two[0].path, PathBuf::from("/s/b.mid"));
        assert_eq!(
            repo.shortest_songs(10).unwrap().len(),
            3,
            "the zero-length song is skipped"
        );
    }

    #[test]
    fn test_upsert_and_get_song() {
        let (_dir, repo) = create_test_repo();

        let metadata = SongMetadata {
            name: "Test Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 1000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        let file_path = Path::new("/test/path.mid");

        let song_id = repo.upsert_song(&metadata, file_path).unwrap();
        let song = repo.get_song(song_id).unwrap().unwrap();

        assert_eq!(song.name, "Test Song");
        assert_eq!(song.duration_secs, 180);
        assert_eq!(song.track_count, 3);
    }

    #[test]
    fn test_remove_song() {
        let (_dir, repo) = create_test_repo();

        let metadata = SongMetadata {
            name: "Test Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 1000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        let file_path = Path::new("/test/path.mid");

        let song_id = repo.upsert_song(&metadata, file_path).unwrap();
        repo.remove_song(song_id).unwrap();

        let song = repo.get_song(song_id).unwrap();
        assert!(song.is_none());
    }

    #[test]
    fn find_song_id_by_path_matches_upserted_song() {
        let (_dir, repo) = create_test_repo();
        let metadata = SongMetadata {
            name: "Test Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 1000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };
        let path = Path::new("/test/path.mid");
        let id = repo.upsert_song(&metadata, path).unwrap();
        assert_eq!(repo.find_song_id_by_path(path).unwrap(), Some(id));
        assert_eq!(
            repo.find_song_id_by_path(Path::new("/test/other.mid"))
                .unwrap(),
            None
        );
    }

    #[test]
    fn test_update_stats() {
        let (_dir, repo) = create_test_repo();

        let metadata = SongMetadata {
            name: "Test Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 1000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        let file_path = Path::new("/test/path.mid");

        let song_id = repo.upsert_song(&metadata, file_path).unwrap();

        repo.update_stats(song_id, Some(85.5)).unwrap();

        let song = repo.get_song(song_id).unwrap().unwrap();
        assert_eq!(song.play_count, 1);
        assert_eq!(song.last_score, Some(85.5));
        assert_eq!(song.best_score, Some(85.5));
        assert!(song.last_played_at.is_some());
    }

    #[test]
    fn test_list_songs_with_sort() {
        let (_dir, repo) = create_test_repo();

        let metadata1 = SongMetadata {
            name: "Alpha Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 500,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        let metadata2 = SongMetadata {
            name: "Zeta Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 2000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        repo.upsert_song(&metadata1, Path::new("/test/alpha.mid"))
            .unwrap();
        repo.upsert_song(&metadata2, Path::new("/test/zeta.mid"))
            .unwrap();

        let songs = repo
            .list_songs(&SortPreference::NameAsc, &FilterState::default())
            .unwrap();
        assert_eq!(songs[0].name, "Alpha Song");
        assert_eq!(songs[1].name, "Zeta Song");

        let songs = repo
            .list_songs(&SortPreference::NameDesc, &FilterState::default())
            .unwrap();
        assert_eq!(songs[0].name, "Zeta Song");
        assert_eq!(songs[1].name, "Alpha Song");
    }

    #[test]
    fn test_song_count() {
        let (_dir, repo) = create_test_repo();

        assert_eq!(repo.song_count().unwrap(), 0);

        let metadata = SongMetadata {
            name: "Test Song".to_string(),
            duration_secs: 180,
            track_count: 3,
            note_count: 1000,
            tempo_changes: 5,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };

        repo.upsert_song(&metadata, Path::new("/test/path.mid"))
            .unwrap();
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    fn add_full(
        repo: &SqliteSongRepository,
        name: &str,
        composer: Option<&str>,
        secs: u32,
        notes: usize,
        path: &str,
    ) -> i64 {
        let metadata = SongMetadata {
            name: name.to_string(),
            duration_secs: secs,
            track_count: 1,
            note_count: notes,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: composer.map(str::to_string),
            cover_path: None,
        };
        repo.upsert_song(&metadata, Path::new(path)).unwrap()
    }

    fn names(
        repo: &SqliteSongRepository,
        sort: SortPreference,
        filter: &FilterState,
    ) -> Vec<String> {
        repo.list_songs(&sort, filter)
            .unwrap()
            .into_iter()
            .map(|s| s.name)
            .collect()
    }

    #[test]
    fn tied_sorts_fall_back_to_id_order() {
        let (_dir, repo) = create_test_repo();
        // Same duration and difficulty, no plays: every key ties. Ids ascend in insertion order.
        for (i, n) in ["Greensleeves", "Ode to Joy", "Amazing Grace"]
            .iter()
            .enumerate()
        {
            add_full(&repo, n, None, 60, 10, &format!("/s/{i}.mid"));
        }
        let expect = ["Greensleeves", "Ode to Joy", "Amazing Grace"];
        for sort in [
            SortPreference::PlayCountDesc,
            SortPreference::PlayCountAsc,
            SortPreference::LastPlayedDesc,
            SortPreference::LastPlayedAsc,
            SortPreference::LastScoreDesc,
            SortPreference::LastScoreAsc,
            SortPreference::DifficultyAsc,
            SortPreference::DifficultyDesc,
            SortPreference::GenreAsc,
            SortPreference::GenreDesc,
            SortPreference::DurationAsc,
            SortPreference::BestScoreDesc,
        ] {
            assert_eq!(
                names(&repo, sort, &FilterState::default()),
                expect,
                "{sort:?}"
            );
        }
    }

    #[test]
    fn fresh_database_is_v12_with_new_columns() {
        let (_dir, repo) = create_test_repo();
        let c = repo.connection().unwrap();
        let v: i32 = c
            .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 12);
        c.prepare("SELECT composer, cover_path FROM songs").unwrap();
    }

    #[test]
    fn migrates_v8_to_v9_keeping_rows() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v8.db");
        {
            // The real schema, then the v9 columns taken off to make it a v8 database.
            let mut db = DatabaseConnection::new(&path).unwrap();
            db.create_schema().unwrap();
            db.conn
                .execute("ALTER TABLE songs DROP COLUMN composer", [])
                .unwrap();
            db.conn
                .execute("ALTER TABLE songs DROP COLUMN cover_path", [])
                .unwrap();
            db.conn
                .execute(
                    "CREATE TABLE schema_version (version INTEGER PRIMARY KEY)",
                    [],
                )
                .unwrap();
            db.conn
                .execute("INSERT INTO schema_version VALUES (8)", [])
                .unwrap();
            db.conn
                .execute(
                    "INSERT INTO songs (file_path, name, difficulty, duration, track_count, note_count,
                        tempo_changes, file_size, file_modified, created_at, indexed_at)
                     VALUES ('/s/ode.mid', 'Ode to Joy', 2, 90, 1, 100, 1, 10, 1, 1, 1)",
                    [],
                )
                .unwrap();
        }
        let repo = SqliteSongRepository::new(path).unwrap();
        let c = repo.connection().unwrap();
        let v: i32 = c
            .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 12);
        let all = repo
            .list_songs(&SortPreference::NameAsc, &FilterState::default())
            .unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "Ode to Joy");
        assert_eq!(all[0].composer, None);
        assert_eq!(all[0].cover_path, None);
    }

    #[test]
    fn composer_and_cover_round_trip() {
        let (_dir, repo) = create_test_repo();
        let metadata = SongMetadata {
            name: "Gymnopedie".into(),
            duration_secs: 100,
            track_count: 1,
            note_count: 10,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: Some("Erik Satie".into()),
            cover_path: Some(PathBuf::from("/s/cover.png")),
        };
        let id = repo.upsert_song(&metadata, Path::new("/s/g.mid")).unwrap();
        let e = repo.get_song(id).unwrap().unwrap();
        assert_eq!(e.composer.as_deref(), Some("Erik Satie"));
        assert_eq!(e.cover_path, Some(PathBuf::from("/s/cover.png")));
    }

    #[test]
    fn search_matches_literally_and_covers_composer() {
        let (_dir, repo) = create_test_repo();
        add_full(&repo, "100%_off sale", None, 100, 10, "/s/a.mid");
        add_full(&repo, "100 percent off", None, 100, 10, "/s/b.mid");
        add_full(&repo, "Gymnopedie", Some("Erik Satie"), 100, 10, "/s/c.mid");
        add_full(&repo, "Back\\slash", None, 100, 10, "/s/d.mid");
        let f = |q: &str| FilterState {
            search_query: Some(q.to_string()),
            ..FilterState::default()
        };
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("100%_off")),
            ["100%_off sale"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("%")),
            ["100%_off sale"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("_")),
            ["100%_off sale"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("\\")),
            ["Back\\slash"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("SATIE")),
            ["Gymnopedie"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("  gymn  ")),
            ["Gymnopedie"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("it's \"x\"")).len(),
            0
        );
    }

    #[test]
    fn search_ignores_case_for_every_letter_and_matches_genre_the_same_way() {
        let (_dir, repo) = create_test_repo();
        add_full(&repo, "\u{c9}l\u{e9}gie", None, 100, 10, "/s/a.mid");
        add_full(
            &repo,
            "Humoresque",
            Some("Anton\u{ed}n Dvo\u{159}\u{e1}k"),
            100,
            10,
            "/s/b.mid",
        );
        add_full(&repo, "L'Isle joyeuse", None, 100, 10, "/s/c.mid");
        let tagged = add_full(&repo, "Gnossienne", None, 100, 10, "/s/d.mid");
        repo.update_genre(tagged, Some("\u{c9}tude 50%".into()))
            .unwrap();
        let f = |q: &str| FilterState {
            search_query: Some(q.to_string()),
            ..FilterState::default()
        };
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("\u{e9}l\u{e9}gie")),
            ["\u{c9}l\u{e9}gie"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("DVO\u{158}\u{c1}K")),
            ["Humoresque"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f("l'")),
            ["L'Isle joyeuse"]
        );
        let g = |q: &str| FilterState {
            genre: Some(q.to_string()),
            ..FilterState::default()
        };
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &g("\u{e9}tude")),
            ["Gnossienne"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &g("50%")),
            ["Gnossienne"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &g("%")),
            ["Gnossienne"]
        );
    }

    #[test]
    fn not_yet_with_band_is_parenthesised() {
        let (_dir, repo) = create_test_repo();
        // note_count 10 over 100 s with one track gives difficulty 1 (Easy).
        let easy_unplayed = add_full(&repo, "Easy unplayed", None, 100, 10, "/s/a.mid");
        let easy_played = add_full(&repo, "Easy played", None, 100, 10, "/s/b.mid");
        let hard_unplayed = add_full(&repo, "Hard unplayed", None, 100, 2000, "/s/c.mid");
        set_last_played(&repo, easy_played, 10, None);
        repo.connection()
            .unwrap()
            .execute(
                "UPDATE song_stats SET play_count = 1 WHERE song_id = ?1",
                params![easy_played],
            )
            .unwrap();
        let diffs: Vec<u8> = [easy_unplayed, hard_unplayed]
            .iter()
            .map(|id| repo.get_song(*id).unwrap().unwrap().difficulty)
            .collect();
        assert!(diffs[0] <= 3 && diffs[1] >= 8, "{diffs:?}");
        let f = FilterState {
            played: Played::NotYet,
            difficulty_bands: vec![DifficultyBand::Easy],
            ..FilterState::default()
        };
        assert_eq!(names(&repo, SortPreference::NameAsc, &f), ["Easy unplayed"]);
        let f = FilterState {
            played: Played::NotYet,
            ..FilterState::default()
        };
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f),
            ["Easy unplayed", "Hard unplayed"]
        );
        let f = FilterState {
            played: Played::Played,
            ..FilterState::default()
        };
        assert_eq!(names(&repo, SortPreference::NameAsc, &f), ["Easy played"]);
    }

    #[test]
    fn length_buckets_filter_on_thresholds() {
        let (_dir, repo) = create_test_repo();
        add_full(&repo, "a119", None, 119, 10, "/s/a.mid");
        add_full(&repo, "b120", None, 120, 10, "/s/b.mid");
        add_full(&repo, "c300", None, 300, 10, "/s/c.mid");
        add_full(&repo, "d301", None, 301, 10, "/s/d.mid");
        let f = |l| FilterState {
            length: Some(l),
            ..FilterState::default()
        };
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f(LengthBucket::Under2)),
            ["a119"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f(LengthBucket::From2To5)),
            ["b120", "c300"]
        );
        assert_eq!(
            names(&repo, SortPreference::NameAsc, &f(LengthBucket::Over5)),
            ["d301"]
        );
    }

    #[test]
    fn multiple_bands_are_or_ed() {
        let (_dir, repo) = create_test_repo();
        add_full(&repo, "Easy", None, 100, 10, "/s/a.mid");
        add_full(&repo, "Hard", None, 100, 2000, "/s/b.mid");
        let f = FilterState {
            difficulty_bands: vec![DifficultyBand::Easy, DifficultyBand::Hard],
            ..FilterState::default()
        };
        assert_eq!(names(&repo, SortPreference::NameAsc, &f), ["Easy", "Hard"]);
        let f = FilterState {
            difficulty_bands: vec![DifficultyBand::Medium],
            ..FilterState::default()
        };
        assert!(names(&repo, SortPreference::NameAsc, &f).is_empty());
    }

    #[test]
    fn each_new_sort_orders_a_four_song_fixture() {
        let (_dir, repo) = create_test_repo();
        let a = add_full(&repo, "A", None, 300, 10, "/s/a.mid");
        let b = add_full(&repo, "B", None, 100, 10, "/s/b.mid");
        let c = add_full(&repo, "C", None, 200, 10, "/s/c.mid");
        let d = add_full(&repo, "D", None, 400, 10, "/s/d.mid");
        {
            let conn = repo.connection().unwrap();
            for (id, created) in [(a, 100), (b, 400), (c, 300), (d, 200)] {
                conn.execute(
                    "UPDATE songs SET created_at = ?1 WHERE id = ?2",
                    params![created, id],
                )
                .unwrap();
            }
        }
        set_last_played(&repo, a, 1, Some(50.0));
        set_last_played(&repo, c, 2, Some(90.0));
        set_last_played(&repo, d, 3, Some(70.0));
        let all = FilterState::default();
        assert_eq!(
            names(&repo, SortPreference::CreatedDesc, &all),
            ["B", "C", "D", "A"]
        );
        assert_eq!(
            names(&repo, SortPreference::DurationAsc, &all),
            ["B", "C", "A", "D"]
        );
        // Unscored songs go last.
        assert_eq!(
            names(&repo, SortPreference::BestScoreDesc, &all),
            ["C", "D", "A", "B"]
        );
    }

    #[test]
    fn upsert_updates_composer_on_rescan() {
        let (_dir, repo) = create_test_repo();
        let id = add_full(&repo, "Gymnopedie", None, 100, 10, "/s/g.mid");
        add_full(&repo, "Gymnopedie", Some("Erik Satie"), 100, 10, "/s/g.mid");
        assert_eq!(
            repo.get_song(id).unwrap().unwrap().composer.as_deref(),
            Some("Erik Satie")
        );
    }

    #[test]
    fn migrates_v9_to_v10_old_runs_have_no_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("v9.db");
        {
            let mut db = DatabaseConnection::new(&path).unwrap();
            db.create_schema().unwrap();
            for col in ["mode", "hands", "speed_pct"] {
                db.conn
                    .execute(&format!("ALTER TABLE runs DROP COLUMN {col}"), [])
                    .unwrap();
            }
            db.conn
                .execute(
                    "CREATE TABLE schema_version (version INTEGER PRIMARY KEY)",
                    [],
                )
                .unwrap();
            db.conn
                .execute("INSERT INTO schema_version VALUES (9)", [])
                .unwrap();
            db.conn
                .execute("INSERT INTO runs (song_key, started_at, speed, timed) VALUES ('/s/a.mid', 5, 1.0, 1)", [])
                .unwrap();
        }
        let repo = SqliteSongRepository::new(path).unwrap();
        let c = repo.connection().unwrap();
        let v: i32 = c
            .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 12);
        let (m, h, s): (Option<String>, Option<String>, Option<i64>) = c
            .query_row("SELECT mode, hands, speed_pct FROM runs", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!((m, h, s), (None, None, None));
    }

    #[test]
    fn migrates_v10_to_v11_adding_the_hands_table() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("lib.db");
        {
            let repo = SqliteSongRepository::new(path.clone()).unwrap();
            add_song(&repo, "Canon", 60, "/music/Canon.mid");
            let c = repo.connection().unwrap();
            c.execute_batch("DROP TABLE track_roles; UPDATE schema_version SET version = 10;")
                .unwrap();
        }
        let repo = SqliteSongRepository::new(path).unwrap();
        let c = repo.connection().unwrap();
        let v: i32 = c
            .query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap();
        assert_eq!(v, 12);
        assert_eq!(repo.song_count().unwrap(), 1);
        let song = Path::new("/music/Canon.mid");
        repo.save_track_roles(song, &[midi_file::TrackRole::Both])
            .unwrap();
        assert_eq!(
            repo.track_roles(song),
            Some(vec![midi_file::TrackRole::Both])
        );
    }

    fn version_of(c: &Connection) -> i32 {
        c.query_row("SELECT version FROM schema_version", [], |r| r.get(0))
            .unwrap()
    }

    fn columns(c: &Connection, table: &str) -> Vec<String> {
        let mut st = c.prepare("SELECT name FROM pragma_table_info(?1)").unwrap();
        st.query_map([table], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    #[test]
    fn a_half_migrated_library_opens() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("half.db");
        // An earlier build added some columns and stopped before it wrote the version.
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE schema_version (version INTEGER PRIMARY KEY);
                 INSERT INTO schema_version VALUES (1);
                 CREATE TABLE songs (id INTEGER PRIMARY KEY, file_path TEXT, genre TEXT,
                     best_stars INTEGER DEFAULT 0, composer TEXT);",
            )
            .unwrap();
        let repo = SqliteSongRepository::new(path).unwrap();
        let c = repo.connection().unwrap();
        assert_eq!(version_of(&c), CURRENT_SCHEMA_VERSION);
        let cols = columns(&c, "songs");
        for col in ["genre", "labels", "best_stars", "best_streak", "cover_path"] {
            assert!(cols.iter().any(|c| c == col), "{col}");
        }
    }

    #[test]
    fn a_failed_migration_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("old.db");
        // `runs` as a view makes step 5 fail, after steps 2 to 4.
        Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TABLE schema_version (version INTEGER PRIMARY KEY);
                 INSERT INTO schema_version VALUES (1);
                 CREATE TABLE songs (id INTEGER PRIMARY KEY, file_path TEXT);
                 CREATE VIEW runs AS SELECT 1 AS song_key, 1 AS started_at;",
            )
            .unwrap();
        assert!(SqliteSongRepository::new(path.clone()).is_err());
        let c = Connection::open(&path).unwrap();
        assert_eq!(version_of(&c), 1);
        assert_eq!(columns(&c, "songs"), ["id", "file_path"]);
    }

    #[test]
    fn a_version_that_cannot_be_read_is_not_a_new_library() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("odd.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("CREATE TABLE schema_version (other INTEGER)")
            .unwrap();
        assert!(SqliteSongRepository::new(path.clone()).is_err());
        let c = Connection::open(&path).unwrap();
        let tables: i64 = c
            .query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tables, 1);
    }

    #[test]
    fn a_damaged_library_is_moved_aside_with_its_log() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("song_library.db");
        let garbage = b"this is not a database ".repeat(200);
        std::fs::write(&path, &garbage).unwrap();
        std::fs::write(dir.path().join("song_library.db-wal"), b"old log").unwrap();

        let (repo, kept) = SqliteSongRepository::open_or_recover(path.clone()).unwrap();

        let kept = kept.unwrap();
        assert!(kept.starts_with("song_library.damaged-") && kept.ends_with(".db"));
        assert_eq!(std::fs::read(dir.path().join(&kept)).unwrap(), garbage);
        assert_eq!(
            std::fs::read(dir.path().join(format!("{kept}-wal"))).unwrap(),
            b"old log"
        );
        assert_eq!(repo.song_count().unwrap(), 0);

        // A second damaged library does not replace the first one kept.
        drop(repo);
        std::fs::write(&path, b"other garbage ".repeat(200)).unwrap();
        let (_, second) = SqliteSongRepository::open_or_recover(path).unwrap();
        assert_ne!(second.unwrap(), kept);
        assert_eq!(std::fs::read(dir.path().join(&kept)).unwrap(), garbage);
    }

    #[test]
    fn a_library_that_only_fails_to_open_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("song_library.db");
        Connection::open(&path)
            .unwrap()
            .execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE schema_version (other INTEGER)")
            .unwrap();
        let before = std::fs::read(&path).unwrap();
        assert!(SqliteSongRepository::open_or_recover(path.clone()).is_err());
        assert_eq!(std::fs::read(&path).unwrap(), before);
    }
}
