//! Songs and sound banks the player hands over, which is how a browser gets them: there are
//! no folders to point at. A song is copied into the player's own `songs` folder, scanned
//! like the community one and never written in the list of folders.

use std::path::{Path, PathBuf};

use platform::dialog::{FileDialog, Picked, Refusal};
use platform::pick::Limits;

use crate::context::Context;

const MEGABYTE: u64 = 1024 * 1024;
const MAX_SONG_BYTES: u64 = midi_file::MAX_FILE_BYTES;
const MAX_BANK_BYTES: u64 = 512 * MEGABYTE;

const SONG_LIMITS: Limits = &[("mid", MAX_SONG_BYTES), ("midi", MAX_SONG_BYTES)];
pub const BANK_LIMITS: Limits = &[("sf2", MAX_BANK_BYTES), ("sf3", MAX_BANK_BYTES)];
const DROP_LIMITS: Limits = &[
    ("mid", MAX_SONG_BYTES),
    ("midi", MAX_SONG_BYTES),
    ("sf2", MAX_BANK_BYTES),
    ("sf3", MAX_BANK_BYTES),
];

const NO_SPACE: &str = "Not enough space in this browser. Remove some songs first.";

/// Where the songs handed over by the current player are kept.
pub fn songs_dir() -> Option<PathBuf> {
    crate::utils::config_root().map(|root| root.join("songs"))
}

/// Whether the player can remove this song from here: it was handed over to a browser.
pub fn is_added(path: &Path) -> bool {
    !platform::caps().folders && songs_dir().is_some_and(|dir| path.starts_with(dir))
}

/// Whether a library entry is a song the player removed. Its scores are kept for the day it
/// is added again, so the entry stays in the database and is only left out of the lists.
pub fn is_removed(path: &Path) -> bool {
    is_added(path) && !platform::fs::exists(path)
}

fn is_midi(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mid") || e.eq_ignore_ascii_case("midi"))
}

fn is_bank(path: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("sf2") || e.eq_ignore_ascii_case("sf3"))
}

/// The songs in `dir`.
fn songs_in(dir: &Path) -> Vec<(PathBuf, u64)> {
    let Ok(entries) = platform::fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| is_midi(p))
        .filter_map(|p| {
            let bytes = platform::fs::metadata(&p).ok()?.len();
            Some((p, bytes))
        })
        .collect()
}

/// How many songs the player has handed over and how many bytes they take.
pub fn totals() -> (usize, u64) {
    let songs = songs_dir().map(|d| songs_in(&d)).unwrap_or_default();
    (songs.len(), songs.iter().map(|(_, bytes)| bytes).sum())
}

/// What became of the songs handed over.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub added: usize,
    pub already: usize,
    pub unreadable: usize,
}

impl Summary {
    /// "3 songs added", or "2 added, 1 already here, 1 could not be read".
    pub fn text(&self) -> Option<String> {
        if self.already == 0 && self.unreadable == 0 {
            return match self.added {
                0 => None,
                1 => Some("1 song added".to_string()),
                n => Some(format!("{n} songs added")),
            };
        }
        let parts = [
            (self.added, "added"),
            (self.already, "already here"),
            (self.unreadable, "could not be read"),
        ];
        let parts: Vec<String> = parts
            .iter()
            .filter(|(n, _)| *n > 0)
            .map(|(n, what)| format!("{n} {what}"))
            .collect();
        Some(parts.join(", "))
    }
}

/// `name.mid`, else `name (2).mid`, `(3)`...
fn free_name(dir: &Path, file: &Path) -> PathBuf {
    let stem = file
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let stem: String = stem
        .trim_start_matches('.')
        .chars()
        .take(120)
        .collect::<String>();
    let stem = if stem.is_empty() { "Song".into() } else { stem };
    let extension = file
        .extension()
        .map(|e| e.to_string_lossy().into_owned())
        .unwrap_or_else(|| "mid".into());
    let mut path = dir.join(format!("{stem}.{extension}"));
    let mut n = 2;
    while platform::fs::exists(&path) {
        path = dir.join(format!("{stem} ({n}).{extension}"));
        n += 1;
    }
    path
}

/// Copies one song into `dir`. `Ok(false)` when the same file is already there.
fn add_song(dir: &Path, file: &Path) -> Result<bool, String> {
    let error = |e: std::io::Error| e.to_string();
    if !is_midi(file) || platform::fs::metadata(file).map_err(error)?.len() > MAX_SONG_BYTES {
        return Err("not a song".into());
    }
    let bytes = platform::fs::read(file).map_err(error)?;
    let name = file.file_name().unwrap_or_default().to_string_lossy();
    midi_file::MidiFile::from_bytes(&name, &bytes)?;
    platform::fs::create_dir_all(dir).map_err(error)?;
    let same = songs_in(dir).into_iter().any(|(other, len)| {
        len == bytes.len() as u64 && platform::fs::read(other).is_ok_and(|b| b == bytes)
    });
    if same {
        return Ok(false);
    }
    crate::create::store::write_atomic(&free_name(dir, file), &bytes).map_err(error)?;
    Ok(true)
}

/// Copies the songs among `files` into `dir`.
fn import_songs(dir: &Path, files: &[PathBuf]) -> Summary {
    let mut summary = Summary::default();
    for file in files {
        match add_song(dir, file) {
            Ok(true) => summary.added += 1,
            Ok(false) => summary.already += 1,
            Err(e) => {
                log::warn!("could not add {}: {e}", file.display());
                summary.unreadable += 1;
            }
        }
    }
    summary
}

impl Context {
    /// The "Add folder" button, or in a browser "Add songs".
    pub fn add_song_source(&mut self) {
        if platform::caps().folders {
            if let Some(folder) = FileDialog::new().pick_folder() {
                log::info!("Selected song directory {folder:?}");
                self.config.add_song_directory(folder);
                self.config.save();
                self.rescan_library();
            }
        } else {
            let dialog = FileDialog::new().add_filter("MIDI file", &["mid", "midi"]);
            self.song_pick = Some(platform::dialog::ask_for_files(dialog, SONG_LIMITS));
        }
    }

    /// Takes in the songs and banks picked or dropped since the last frame. Drops are not
    /// wanted during play, nor in kids mode. Call every frame.
    pub fn take_in_files(&mut self, drops_wanted: bool) {
        platform::dialog::accept_drops(drops_wanted.then_some(DROP_LIMITS));
        if let Some(picked) = self.song_pick.as_ref().and_then(|p| p.poll()) {
            self.song_pick = None;
            self.take_in(picked);
        }
        if let Some(picked) = platform::dialog::take_dropped() {
            if drops_wanted {
                self.take_in(picked);
            } else {
                picked
                    .files
                    .iter()
                    .for_each(|f| platform::dialog::discard(f));
            }
        }
    }

    fn take_in(&mut self, picked: Picked) {
        let (banks, songs): (Vec<_>, Vec<_>) = picked.files.into_iter().partition(|f| is_bank(f));
        let (bad_banks, bad_songs): (Vec<_>, Vec<_>) = picked
            .refused
            .into_iter()
            .partition(|r| is_bank(Path::new(&r.name)));

        let mut summary = songs_dir()
            .map(|dir| import_songs(&dir, &songs))
            .unwrap_or_default();
        songs.iter().for_each(|f| platform::dialog::discard(f));
        summary.unreadable += bad_songs
            .iter()
            .filter(|r| r.reason != Refusal::NoSpace)
            .count();
        if summary.added > 0 {
            self.rescan_library();
            // The summary says it: no "Library: N songs" on top.
            self.quiet_scan = true;
        }
        if let Some(text) = summary.text() {
            self.toast.show(text);
        }
        for bank in banks {
            self.import_bank(&bank);
        }
        for refused in &bad_banks {
            if refused.reason != Refusal::NoSpace {
                let why = match refused.reason {
                    Refusal::TooLarge => "the file is too large",
                    _ => "the file could not be read",
                };
                self.toast.show(format!("Import failed: {why}"));
            }
        }
        if bad_songs
            .iter()
            .chain(&bad_banks)
            .any(|r| r.reason == Refusal::NoSpace)
        {
            self.toast.error(NO_SPACE);
        }
    }

    fn import_bank(&mut self, file: &Path) {
        let dir = crate::sound::bank::imported_dir();
        let result = crate::sound::bank::import_bank(file, &dir);
        platform::dialog::discard(file);
        self.bank_imported(result);
    }

    /// Says how the import of a sound bank went.
    pub fn bank_imported(&mut self, result: Result<PathBuf, String>) {
        match result {
            Ok(path) => {
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default();
                self.toast.show(format!("Imported {name}"));
                self.progress_event(crate::progress::events::ProgressEvent::Used {
                    feature: crate::progress::events::Feature::ImportedBank,
                    secs: 0.0,
                });
                self.banks_changed = true;
            }
            Err(e) => self.toast.show(format!("Import failed: {e}")),
        }
    }

    /// Frees the space of a song added in a browser. Its scores are kept.
    pub fn remove_added_song(&mut self, path: &Path) -> Result<(), String> {
        platform::fs::remove_file(path).map_err(|e| e.to_string())?;
        self.progress_clear_resume_for(path);
        if self
            .resume_song
            .as_ref()
            .is_some_and(|s| s.path.as_deref() == Some(path))
        {
            self.resume_song = None;
            self.resume_playback_time = None;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_MID: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid");

    fn summary(added: usize, already: usize, unreadable: usize) -> Option<String> {
        Summary {
            added,
            already,
            unreadable,
        }
        .text()
    }

    #[test]
    fn the_summary_names_what_happened() {
        assert_eq!(summary(0, 0, 0), None);
        assert_eq!(summary(1, 0, 0).as_deref(), Some("1 song added"));
        assert_eq!(summary(3, 0, 0).as_deref(), Some("3 songs added"));
        assert_eq!(
            summary(2, 1, 1).as_deref(),
            Some("2 added, 1 already here, 1 could not be read")
        );
        assert_eq!(summary(0, 1, 0).as_deref(), Some("1 already here"));
    }

    #[test]
    fn songs_are_added_once_and_never_overwritten() {
        let picked = tempfile::tempdir().unwrap();
        let songs = tempfile::tempdir().unwrap();
        let songs = songs.path().join("songs");
        let ode = picked.path().join("Ode to Joy.mid");
        std::fs::copy(TEST_MID, &ode).unwrap();
        let broken = picked.path().join("Greensleeves.mid");
        std::fs::write(&broken, b"not midi").unwrap();
        let text = picked.path().join("notes.txt");
        std::fs::write(&text, b"x").unwrap();

        let first = import_songs(&songs, &[ode.clone(), broken, text]);
        assert_eq!((first.added, first.already, first.unreadable), (1, 0, 2));

        // The same bytes under another name are not added twice.
        let copy = picked.path().join("Copy.mid");
        std::fs::copy(TEST_MID, &copy).unwrap();
        assert_eq!(import_songs(&songs, &[copy]).already, 1);

        // Another song of the same name sits beside the first one.
        let mut other = std::fs::read(TEST_MID).unwrap();
        other.extend_from_slice(b"\0");
        std::fs::write(&ode, &other).unwrap();
        assert_eq!(import_songs(&songs, &[ode]).added, 1);
        assert!(songs.join("Ode to Joy (2).mid").is_file());
        assert_eq!(
            std::fs::read(songs.join("Ode to Joy.mid")).unwrap(),
            std::fs::read(TEST_MID).unwrap()
        );
        assert_eq!(songs_in(&songs).len(), 2);
    }

    #[test]
    fn a_computer_never_offers_to_remove_a_song() {
        let path = songs_dir().unwrap().join("Ode to Joy.mid");
        assert!(!is_added(&path) && !is_removed(&path));
    }
}
