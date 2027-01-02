use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Default)]
pub struct ScanSummary {
    pub songs_added: usize,
    pub songs_updated: usize,
    pub songs_skipped: usize,
    pub errors: Vec<String>,
}

impl ScanSummary {
    /// Write the first errors to the log.
    pub fn log_errors(&self) {
        if self.errors.is_empty() {
            return;
        }
        log::warn!(
            "Song library scan completed with {} errors:",
            self.errors.len()
        );
        for error in self.errors.iter().take(10) {
            log::warn!("  {}", error);
        }
        if self.errors.len() > 10 {
            log::warn!("  ... and {} more", self.errors.len() - 10);
        }
    }
}

pub trait ProgressCallback: Send + Sync {
    fn on_progress(&self, current: usize, total: usize, message: &str);
    fn on_file_scanned(&self, file: &std::path::Path);
}

pub struct SongScanner {
    parser: Arc<dyn crate::song_library::parser::MidiParser>,
    /// Set by whoever no longer wants the result: the scan stops at the next file.
    cancel: Arc<AtomicBool>,
}

impl SongScanner {
    pub fn new(recordings: Option<PathBuf>, cancel: Arc<AtomicBool>) -> Self {
        Self {
            parser: Arc::new(crate::song_library::parser::MidiFileParser { recordings }),
            cancel,
        }
    }

    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn scan_directories(&self, directories: &[PathBuf]) -> Vec<PathBuf> {
        let mut midi_files = Vec::new();
        let mut seen = HashSet::new();
        let mut visited_dirs = HashSet::new();

        for dir in directories {
            if let Ok(entries) = platform::fs::read_dir(dir) {
                if let Ok(c) = platform::fs::canonicalize(dir) {
                    visited_dirs.insert(c);
                }
                for entry in entries.flatten() {
                    self.scan_entry(&entry.path(), &mut midi_files, &mut seen, &mut visited_dirs);
                }
            }
        }

        midi_files
    }

    fn scan_entry(
        &self,
        path: &std::path::Path,
        midi_files: &mut Vec<PathBuf>,
        seen: &mut HashSet<PathBuf>,
        visited_dirs: &mut HashSet<PathBuf>,
    ) {
        if self.cancelled() {
            return;
        }
        if platform::fs::is_dir(path) {
            // Enter each real directory once so symlink cycles terminate.
            let canonical = match platform::fs::canonicalize(path) {
                Ok(c) => c,
                Err(_) => return,
            };
            if !visited_dirs.insert(canonical) {
                return;
            }
            if let Ok(entries) = platform::fs::read_dir(path) {
                for entry in entries.flatten() {
                    self.scan_entry(&entry.path(), midi_files, seen, visited_dirs);
                }
            }
        } else if platform::fs::is_file(path) {
            if let Some(ext) = path.extension() {
                if ext.eq_ignore_ascii_case("mid") || ext.eq_ignore_ascii_case("midi") {
                    let canonical =
                        platform::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
                    if seen.insert(canonical.clone()) {
                        midi_files.push(canonical);
                    }
                }
            }
        }
    }

    /// Add or update the songs found. Nothing is ever removed, so a cancelled scan leaves
    /// the songs it did not reach as they were.
    pub fn index_directories(
        &self,
        directories: &[PathBuf],
        repository: &dyn crate::song_library::database::SongRepository,
        progress: Option<&dyn ProgressCallback>,
    ) -> ScanSummary {
        let mut run = IndexRun::new(self.scan_directories(directories));
        while self.index_next(&mut run, repository, progress) {}
        run.summary
    }

    /// Indexes one more file of `run`. `false` when there is none left, or on cancel.
    pub fn index_next(
        &self,
        run: &mut IndexRun,
        repository: &dyn crate::song_library::database::SongRepository,
        progress: Option<&dyn ProgressCallback>,
    ) -> bool {
        let total = run.files.len();
        let Some(path) = run.files.get(run.next) else {
            return false;
        };
        if self.cancelled() {
            return false;
        }
        run.next += 1;
        if let Some(prog) = progress {
            prog.on_file_scanned(path);
            prog.on_progress(run.next, total, &path.display().to_string());
        }

        let summary = &mut run.summary;
        match self.parser.parse_metadata(path) {
            Ok(mut metadata) => {
                metadata.cover_path = crate::ui::kit::images::find_cover(path);
                match repository.upsert_song(&metadata, path) {
                    Ok(_) => summary.songs_added += 1,
                    Err(e) => summary.errors.push(format!("{}: {}", path.display(), e)),
                }
            }
            Err(e) => {
                summary.errors.push(format!("{}: {}", path.display(), e));
                summary.songs_skipped += 1;
            }
        }
        true
    }
}

/// The files of one indexing and how far it has got.
pub struct IndexRun {
    files: Vec<PathBuf>,
    next: usize,
    pub summary: ScanSummary,
}

impl IndexRun {
    pub fn new(files: Vec<PathBuf>) -> Self {
        Self {
            files,
            next: 0,
            summary: ScanSummary::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song_library::database::{SongRepository, SqliteSongRepository};

    const TEST_MID: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid");

    fn scanner() -> SongScanner {
        SongScanner::new(None, Default::default())
    }

    fn repo() -> (tempfile::TempDir, SqliteSongRepository) {
        let dir = tempfile::tempdir().unwrap();
        let repo = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        (dir, repo)
    }

    fn song_dir_with_valid() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::copy(TEST_MID, d.path().join("a.mid")).unwrap();
        d
    }

    #[test]
    fn index_adds_midi_files() {
        let (_db, repo) = repo();
        let d = song_dir_with_valid();
        let s = scanner().index_directories(&[d.path().to_path_buf()], &repo, None);
        assert_eq!(s.songs_added, 1);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    #[test]
    fn rescan_does_not_duplicate() {
        let (_db, repo) = repo();
        let d = song_dir_with_valid();
        let dirs = [d.path().to_path_buf()];
        scanner().index_directories(&dirs, &repo, None);
        scanner().index_directories(&dirs, &repo, None);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    #[test]
    fn corrupt_midi_is_skipped() {
        let (_db, repo) = repo();
        let d = song_dir_with_valid();
        std::fs::write(d.path().join("bad.mid"), b"not midi").unwrap();
        let s = scanner().index_directories(&[d.path().to_path_buf()], &repo, None);
        assert_eq!(s.songs_skipped, 1);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    #[test]
    fn missing_dir_is_ignored() {
        let (_db, repo) = repo();
        let d = song_dir_with_valid();
        let dirs = [d.path().join("does_not_exist"), d.path().to_path_buf()];
        scanner().index_directories(&dirs, &repo, None);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn symlink_cycle_terminates() {
        let (_db, repo) = repo();
        let d = song_dir_with_valid();
        std::os::unix::fs::symlink(d.path(), d.path().join("loop")).unwrap();
        scanner().index_directories(&[d.path().to_path_buf()], &repo, None);
        assert_eq!(repo.song_count().unwrap(), 1);
    }

    fn all_songs(repo: &SqliteSongRepository) -> Vec<crate::song_library::SongEntry> {
        repo.list_songs(
            &crate::song_library::SortPreference::NameAsc,
            &Default::default(),
        )
        .unwrap()
    }

    /// Cancels the scan as soon as the first file is reported.
    struct CancelAtFirst(Arc<AtomicBool>);

    impl ProgressCallback for CancelAtFirst {
        fn on_progress(&self, _current: usize, _total: usize, _message: &str) {
            self.0.store(true, Ordering::Relaxed);
        }

        fn on_file_scanned(&self, _file: &std::path::Path) {}
    }

    #[test]
    fn a_cancelled_scan_keeps_indexed_songs_and_removes_none_it_did_not_reach() {
        let (_db, repo) = repo();
        let old = song_dir_with_valid();
        scanner().index_directories(&[old.path().to_path_buf()], &repo, None);
        let new = tempfile::tempdir().unwrap();
        for name in ["b.mid", "c.mid", "d.mid"] {
            std::fs::copy(TEST_MID, new.path().join(name)).unwrap();
        }
        let dirs = [new.path().to_path_buf(), old.path().to_path_buf()];

        // Already cancelled: nothing is walked, nothing changes.
        let cancel = Arc::new(AtomicBool::new(true));
        let stopped = SongScanner::new(None, cancel);
        assert!(stopped.scan_directories(&dirs).is_empty());
        stopped.index_directories(&dirs, &repo, None);
        assert_eq!(repo.song_count().unwrap(), 1);

        // Cancelled part way: the file in hand is indexed, the rest are left alone.
        let cancel = Arc::new(AtomicBool::new(false));
        let summary = SongScanner::new(None, cancel.clone()).index_directories(
            &dirs,
            &repo,
            Some(&CancelAtFirst(cancel)),
        );
        assert_eq!(summary.songs_added, 1);
        let songs = all_songs(&repo);
        assert_eq!(songs.len(), 2);
        assert!(
            songs
                .iter()
                .any(|s| s.file_path.starts_with(old.path().canonicalize().unwrap()))
        );
    }

    #[test]
    fn recordings_are_titled_from_the_folder_captured_for_the_scan() {
        let recordings = tempfile::tempdir().unwrap();
        let doc = crate::create::doc::EditDoc {
            notes: vec![course_model::smf::LessonNote {
                hand: course_model::smf::Hand::Right,
                pitch: 60,
                start_beats: 0.0,
                len_beats: 1.0,
                velocity: 90,
            }],
            ..Default::default()
        };
        crate::create::store::save(
            recordings.path(),
            &doc,
            "Morning Tune",
            None,
            crate::create::store::SaveTarget::New,
        )
        .unwrap();
        let dir = recordings.path().to_path_buf();
        let names = |captured: Option<PathBuf>| {
            let (_db, repo) = repo();
            SongScanner::new(captured, Default::default()).index_directories(
                std::slice::from_ref(&dir),
                &repo,
                None,
            );
            all_songs(&repo)
                .into_iter()
                .map(|s| s.name)
                .collect::<Vec<_>>()
        };
        assert_eq!(names(Some(dir.clone())), ["Morning Tune"]);
        assert_ne!(names(None), ["Morning Tune"]);
    }

    #[test]
    fn scan_stores_composer_and_cover() {
        let (_db, repo) = repo();
        let d = tempfile::tempdir().unwrap();
        std::fs::copy(TEST_MID, d.path().join("Erik Satie - Gymnopedie.mid")).unwrap();
        std::fs::write(d.path().join("Erik Satie - Gymnopedie.png"), b"x").unwrap();
        scanner().index_directories(&[d.path().to_path_buf()], &repo, None);
        let all = repo
            .list_songs(
                &crate::song_library::SortPreference::NameAsc,
                &Default::default(),
            )
            .unwrap();
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].name, "Gymnopedie");
        assert_eq!(all[0].composer.as_deref(), Some("Erik Satie"));
        assert!(
            all[0]
                .cover_path
                .as_ref()
                .is_some_and(|p| p.ends_with("Erik Satie - Gymnopedie.png"))
        );
    }
}
