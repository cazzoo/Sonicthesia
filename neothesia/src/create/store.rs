//! Saving, reopening and autosaving recordings.

use platform::time::SystemTime;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use course_model::smf::{SmfMeta, read_smf, render_smf_with};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::doc::EditDoc;
use super::take::Metre;

pub const MAX_TEXT: usize = 80;

pub fn recordings_dir_in(base: &Path) -> PathBuf {
    base.join("recordings")
}

/// `<config dir>/neothesia/recordings`, when the platform has a config dir.
///
/// Resolve on every call so a new profile never reuses a previous profile's path.
pub fn recordings_dir() -> Option<PathBuf> {
    crate::community::download::base_dir().map(|b| recordings_dir_in(&b))
}

/// Lower-case `[a-z0-9_-]`; spaces become `-`, anything else is dropped. Empty gives `recording`.
pub fn slug(title: &str) -> String {
    let s: String = title
        .chars()
        .filter_map(|c| match c {
            ' ' => Some('-'),
            c if c.is_ascii_alphanumeric() || c == '_' || c == '-' => Some(c.to_ascii_lowercase()),
            _ => None,
        })
        .collect();
    if s.is_empty() {
        "recording".to_string()
    } else if is_reserved_name(&s) {
        format!("{s}-song")
    } else {
        s
    }
}

/// Names Windows treats as devices whatever the extension (`con.mid` is the console).
fn is_reserved_name(s: &str) -> bool {
    matches!(s, "con" | "prn" | "aux" | "nul")
        || ["com", "lpt"].iter().any(|p| {
            s.strip_prefix(p)
                .is_some_and(|d| matches!(d.as_bytes(), [b'1'..=b'9']))
        })
}

/// Write through a temp file in the same folder, flush it, then rename it over `path`, so a
/// failure midway leaves the old file intact.
pub fn write_atomic_with(
    path: &Path,
    write: impl FnOnce(&mut dyn std::io::Write) -> std::io::Result<()>,
) -> std::io::Result<()> {
    write_through(path, false, write)
}

/// [`write_atomic`] for a secret: the file is readable by its owner alone from the moment it
/// exists.
pub fn write_atomic_private(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    write_through(path, true, |w| w.write_all(bytes))
}

fn write_through(
    path: &Path,
    private: bool,
    write: impl FnOnce(&mut dyn std::io::Write) -> std::io::Result<()>,
) -> std::io::Result<()> {
    // A temp name of its own for every write: two threads may write the same file.
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let mut options = platform::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    if private {
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    }
    #[cfg(not(unix))]
    let _ = private;
    let (tmp, mut file) = loop {
        let mut name = path.file_name().unwrap_or_default().to_os_string();
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        name.push(format!(".{}.{n}.tmp", platform::process::id()));
        let tmp = path.with_file_name(name);
        match options.open(&tmp) {
            Ok(file) => break (tmp, file),
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    };
    let result = write(&mut file)
        .and_then(|()| file.sync_all())
        .and_then(|()| {
            drop(file);
            platform::fs::rename(&tmp, path)
        });
    if result.is_err() {
        let _ = platform::fs::remove_file(&tmp);
    }
    result
}

pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    write_atomic_with(path, |w| w.write_all(bytes))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SaveTarget {
    New,
    /// Write exactly this file (also used for "Save as new" with a path from [`next_free_name`]).
    Replace(PathBuf),
}

#[derive(Debug)]
pub enum SaveError {
    NameTaken(PathBuf),
    Empty,
    Io(String),
}

impl std::fmt::Display for SaveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveError::NameTaken(_) => write!(f, "A recording with this name exists"),
            SaveError::Empty => write!(f, "Nothing to save"),
            SaveError::Io(e) => write!(f, "Could not save: {e}"),
        }
    }
}

/// `<slug>.mid`, or `<slug>-2.mid`, `-3` ... the first that is free.
pub fn next_free_name(dir: &Path, slug: &str) -> PathBuf {
    let first = dir.join(format!("{slug}.mid"));
    if !platform::fs::exists(&first) {
        return first;
    }
    (2u32..)
        .map(|n| dir.join(format!("{slug}-{n}.mid")))
        .find(|p| !platform::fs::exists(p))
        .expect("an unbounded range has a free name")
}

fn sidecar_path(mid: &Path) -> PathBuf {
    mid.with_extension("edit.ron")
}

#[derive(Serialize, Deserialize)]
struct Sidecar {
    sha256: String,
    doc: EditDoc,
}

fn sha_hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn clip(s: &str) -> String {
    s.trim().chars().take(MAX_TEXT).collect()
}

pub fn save(
    dir: &Path,
    doc: &EditDoc,
    title: &str,
    artist: Option<&str>,
    target: SaveTarget,
) -> Result<PathBuf, SaveError> {
    let notes = doc.trimmed_notes();
    if notes.is_empty() {
        return Err(SaveError::Empty);
    }
    let path = match target {
        SaveTarget::New => {
            let p = dir.join(format!("{}.mid", slug(title)));
            if platform::fs::exists(&p) {
                return Err(SaveError::NameTaken(p));
            }
            p
        }
        SaveTarget::Replace(p) => p,
    };
    let artist = artist.map(clip).filter(|a| !a.is_empty());
    let meta = SmfMeta {
        bpm: doc.bpm,
        numerator: doc.metre.numerator(),
        denominator: doc.metre.denominator(),
        title: Some(clip(title)).filter(|t| !t.is_empty()),
        artist,
    };
    let bytes = render_smf_with(&notes, &meta);
    let io = |e: std::io::Error| SaveError::Io(e.to_string());
    platform::fs::create_dir_all(dir).map_err(io)?;
    write_atomic(&path, &bytes).map_err(io)?;
    let side = Sidecar {
        sha256: sha_hex(&bytes),
        doc: doc.clone(),
    };
    let text = ron::ser::to_string_pretty(&side, ron::ser::PrettyConfig::default())
        .map_err(|e| SaveError::Io(e.to_string()))?;
    write_atomic(&sidecar_path(&path), text.as_bytes()).map_err(io)?;
    clear_draft(dir);
    Ok(path)
}

/// Title and artist stored in a recording.
pub fn read_meta(path: &Path) -> Option<SmfMeta> {
    let bytes = platform::fs::read(path).ok()?;
    read_smf(&bytes).ok().map(|(_, m)| m)
}

/// Tempo and metre a recording was saved with, from its sidecar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SidecarSummary {
    pub bpm: f32,
    pub metre: Metre,
}

/// The sidecar's tempo and metre; `None` without a sidecar, with an unreadable one, or when the
/// `.mid` changed behind it (the same sha check as [`open`], so a stale sidecar never shows).
#[allow(dead_code)] // the Create landing reads it through `list_recordings`; kept public for the editor
pub fn read_sidecar_summary(path: &Path) -> Option<SidecarSummary> {
    sidecar_summary(path, &platform::fs::read(path).ok()?)
}

fn sidecar_summary(path: &Path, bytes: &[u8]) -> Option<SidecarSummary> {
    let text = platform::fs::read_to_string(sidecar_path(path)).ok()?;
    let side = ron::from_str::<Sidecar>(&text).ok()?;
    (side.sha256 == sha_hex(bytes)).then_some(SidecarSummary {
        bpm: side.doc.bpm,
        metre: side.doc.metre,
    })
}

/// One row of "My recordings".
#[derive(Debug, Clone, PartialEq)]
pub struct RecordingEntry {
    pub path: PathBuf,
    /// The title meta, or the file name without its extension.
    pub title: String,
    pub artist: Option<String>,
    pub secs: u32,
    pub bpm: Option<u16>,
    pub metre: Option<Metre>,
    pub modified: SystemTime,
}

/// The recordings in `dir`, newest modified first. Files that are not recordings or cannot be
/// read are skipped.
#[allow(dead_code)] // drawn by the Create landing in the next tasks
pub fn list_recordings(dir: &Path) -> Vec<RecordingEntry> {
    let Ok(read) = platform::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out: Vec<RecordingEntry> = read
        .flatten()
        .map(|e| e.path())
        .filter(|p| is_recording(p, dir) && platform::fs::is_file(p))
        .filter_map(|p| recording_entry(&p))
        .collect();
    out.sort_by(|a, b| {
        b.modified
            .cmp(&a.modified)
            .then_with(|| a.path.cmp(&b.path))
    });
    out
}

fn recording_entry(path: &Path) -> Option<RecordingEntry> {
    let bytes = platform::fs::read(path).ok()?;
    let modified = platform::fs::metadata(path).ok()?.modified().ok()?;
    let (notes, meta) = read_smf(&bytes).ok()?;
    let end_beats = notes
        .iter()
        .map(|n| n.start_beats + n.len_beats)
        .fold(0.0f32, f32::max);
    let secs = if meta.bpm > 0.0 {
        (end_beats * 60.0 / meta.bpm).round() as u32
    } else {
        0
    };
    let title = meta
        .title
        .filter(|t| !t.is_empty())
        .or_else(|| path.file_stem().map(|s| s.to_string_lossy().into_owned()))
        .unwrap_or_default();
    let side = sidecar_summary(path, &bytes);
    Some(RecordingEntry {
        path: path.to_path_buf(),
        title,
        artist: meta.artist.filter(|a| !a.is_empty()),
        secs,
        bpm: side.map(|s| s.bpm.round() as u16),
        metre: side.map(|s| s.metre),
        modified,
    })
}

pub fn open(path: &Path) -> Result<EditDoc, String> {
    let bytes = platform::fs::read(path).map_err(|e| e.to_string())?;
    if let Ok(text) = platform::fs::read_to_string(sidecar_path(path))
        && let Ok(side) = ron::from_str::<Sidecar>(&text)
        && side.sha256 == sha_hex(&bytes)
    {
        return Ok(side.doc);
    }
    let (notes, meta) = read_smf(&bytes)?;
    let mut doc = EditDoc {
        notes,
        bpm: meta.bpm,
        ..EditDoc::default()
    };
    doc.metre = super::take::Metre::ALL
        .into_iter()
        .find(|m| m.numerator() == meta.numerator && m.denominator() == meta.denominator)
        .unwrap_or(super::take::Metre::FourFour);
    doc.bpm = doc.bpm.clamp(super::doc::MIN_BPM, super::doc::MAX_BPM);
    let mut editor = super::doc::Editor::new(doc);
    editor.doc.selection.clear();
    Ok(editor.doc)
}

fn draft_path(dir: &Path) -> PathBuf {
    dir.join(".draft.ron")
}

pub fn write_draft(dir: &Path, doc: &EditDoc) {
    let Ok(text) = ron::ser::to_string(doc) else {
        return;
    };
    let _ = platform::fs::create_dir_all(dir);
    let _ = write_atomic(&draft_path(dir), text.as_bytes());
}

pub fn read_draft(dir: &Path) -> Option<EditDoc> {
    let text = platform::fs::read_to_string(draft_path(dir)).ok()?;
    ron::from_str(&text).ok()
}

pub fn clear_draft(dir: &Path) {
    let _ = platform::fs::remove_file(draft_path(dir));
}

pub fn is_recording(path: &Path, dir: &Path) -> bool {
    path.extension()
        .is_some_and(|e| e.eq_ignore_ascii_case("mid"))
        && path.starts_with(dir)
}

/// The title a recording shows in the Library: its title meta, only for files in `dir`.
pub fn library_title(path: &Path, dir: &Path) -> Option<String> {
    if !is_recording(path, dir) {
        return None;
    }
    read_meta(path)?.title.filter(|t| !t.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;
    use course_model::smf::{Hand, LessonNote};

    fn doc() -> EditDoc {
        let n = |hand, pitch, start, len| LessonNote {
            hand,
            pitch,
            start_beats: start,
            len_beats: len,
            velocity: 90,
        };
        EditDoc {
            notes: vec![n(Hand::Left, 48, 0.0, 1.0), n(Hand::Right, 64, 1.0, 1.5)],
            bpm: 120.0,
            ..EditDoc::default()
        }
    }

    #[test]
    fn slug_rules() {
        assert_eq!(slug("My Song_1"), "my-song_1");
        assert_eq!(slug("a/b.c!"), "abc");
        assert_eq!(slug("!!!"), "recording");
        assert_eq!(slug(""), "recording");
    }

    #[test]
    fn windows_device_names_get_a_suffix() {
        for n in [
            "con", "CON", "nul", "prn", "aux", "com1", "com9", "lpt1", "LPT9",
        ] {
            assert_eq!(slug(n), format!("{}-song", n.to_lowercase()), "{n}");
        }
        for n in ["com0", "com10", "console", "lpt", "conn"] {
            assert_eq!(slug(n), n);
        }
    }

    #[test]
    fn a_failed_write_leaves_the_target_intact() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("a.ron");
        write_atomic(&target, b"good").unwrap();
        let err = write_atomic_with(&target, |w| {
            w.write_all(b"half")?;
            Err(std::io::Error::other("disk full"))
        });
        assert!(err.is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"good");
        let leftovers: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
        assert_eq!(leftovers.len(), 1, "no temp file is left behind");
        write_atomic(&target, b"new").unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"new");
    }

    #[test]
    fn two_writers_of_one_file_do_not_share_a_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("a.ron");
        write_atomic_with(&target, |w| {
            w.write_all(b"outer")?;
            write_atomic(&target, b"inner")
        })
        .unwrap();
        assert_eq!(std::fs::read(&target).unwrap(), b"outer");
    }

    #[test]
    fn name_clash_requires_choice() {
        let dir = tempfile::tempdir().unwrap();
        let d = doc();
        let first = save(dir.path(), &d, "Song", None, SaveTarget::New).unwrap();
        match save(dir.path(), &d, "Song", None, SaveTarget::New) {
            Err(SaveError::NameTaken(p)) => assert_eq!(p, first),
            other => panic!("expected NameTaken, got {other:?}"),
        }
        let second = next_free_name(dir.path(), "song");
        assert_eq!(second.file_name().unwrap(), "song-2.mid");
        save(
            dir.path(),
            &d,
            "Song",
            None,
            SaveTarget::Replace(second.clone()),
        )
        .unwrap();
        assert!(second.is_file());
        assert_eq!(
            next_free_name(dir.path(), "song").file_name().unwrap(),
            "song-3.mid"
        );
        // Replace overwrites the original.
        save(dir.path(), &d, "Song", None, SaveTarget::Replace(first)).unwrap();
    }

    #[test]
    fn save_writes_mid_and_sidecar() {
        let dir = tempfile::tempdir().unwrap();
        let d = doc();
        let p = save(dir.path(), &d, "My Song", Some("Me"), SaveTarget::New).unwrap();
        assert_eq!(p.file_name().unwrap(), "my-song.mid");
        assert!(dir.path().join("my-song.edit.ron").is_file());
        let meta = read_meta(&p).unwrap();
        assert_eq!(meta.title.as_deref(), Some("My Song"));
        assert_eq!(meta.artist.as_deref(), Some("Me"));
        assert_eq!(open(&p).unwrap(), d);
        assert!(save(dir.path(), &EditDoc::default(), "x", None, SaveTarget::New).is_err());
    }

    fn touch(path: &Path, secs_after_epoch: u64) {
        let f = std::fs::OpenOptions::new().write(true).open(path).unwrap();
        f.set_modified(SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(secs_after_epoch))
            .unwrap();
    }

    #[test]
    fn list_recordings_is_newest_first_and_skips_what_is_not_a_recording() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = doc();
        d.metre = Metre::ThreeFour;
        d.bpm = 90.0;
        let with_side = save(
            dir.path(),
            &d,
            "Ode to Joy",
            Some("Beethoven"),
            SaveTarget::New,
        )
        .unwrap();
        // A plain file: no sidecar, no title.
        let plain = dir.path().join("sketch.mid");
        let bytes = render_smf_with(
            &doc().notes,
            &SmfMeta {
                bpm: 120.0,
                numerator: 4,
                denominator: 4,
                title: None,
                artist: None,
            },
        );
        std::fs::write(&plain, bytes).unwrap();
        std::fs::write(dir.path().join("broken.mid"), b"not a midi file").unwrap();
        std::fs::write(dir.path().join("notes.txt"), b"hello").unwrap();
        write_draft(dir.path(), &doc());
        touch(&with_side, 1_000);
        touch(&plain, 2_000);

        let list = list_recordings(dir.path());
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].path, plain);
        assert_eq!(list[0].title, "sketch");
        assert_eq!(
            (list[0].artist.clone(), list[0].bpm, list[0].metre),
            (None, None, None)
        );
        assert_eq!(list[1].path, with_side);
        assert_eq!(list[1].title, "Ode to Joy");
        assert_eq!(list[1].artist.as_deref(), Some("Beethoven"));
        assert_eq!(
            (list[1].bpm, list[1].metre),
            (Some(90), Some(Metre::ThreeFour))
        );
        // The last note ends at beat 2.5: 2.5 beats at 90 BPM is 1.67 s.
        assert_eq!(list[1].secs, 2);
        assert!(list_recordings(&dir.path().join("missing")).is_empty());
    }

    #[test]
    fn a_stale_sidecar_gives_no_tempo() {
        let dir = tempfile::tempdir().unwrap();
        let p = save(dir.path(), &doc(), "Song", None, SaveTarget::New).unwrap();
        assert_eq!(
            read_sidecar_summary(&p).map(|s| s.metre),
            Some(Metre::FourFour)
        );
        let other = render_smf_with(
            &doc().notes[..1],
            &SmfMeta {
                bpm: 90.0,
                numerator: 3,
                denominator: 4,
                title: None,
                artist: None,
            },
        );
        std::fs::write(&p, other).unwrap();
        assert_eq!(read_sidecar_summary(&p), None);
        assert_eq!(list_recordings(dir.path())[0].bpm, None);
    }

    #[test]
    fn sidecar_mismatch_falls_back_to_mid() {
        let dir = tempfile::tempdir().unwrap();
        let mut d = doc();
        d.start_marker = 0.5;
        let p = save(dir.path(), &d, "Song", None, SaveTarget::New).unwrap();
        assert_eq!(open(&p).unwrap(), d);
        // Change the .mid behind the sidecar's back.
        let other = doc();
        let bytes = render_smf_with(
            &other.notes[..1],
            &SmfMeta {
                bpm: 90.0,
                numerator: 3,
                denominator: 4,
                title: None,
                artist: None,
            },
        );
        std::fs::write(&p, bytes).unwrap();
        let got = open(&p).unwrap();
        assert_eq!(got.notes.len(), 1);
        assert_eq!(got.bpm, 90.0);
        assert_eq!(got.metre, super::super::take::Metre::ThreeFour);
        assert_eq!(got.start_marker, 0.0);
    }

    #[test]
    fn draft_round_trip_and_cleared_on_save() {
        let dir = tempfile::tempdir().unwrap();
        assert!(read_draft(dir.path()).is_none());
        let mut d = doc();
        d.selection.insert(1);
        d.end_marker = Some(3.0);
        write_draft(dir.path(), &d);
        assert_eq!(read_draft(dir.path()), Some(d.clone()));
        save(dir.path(), &d, "Song", None, SaveTarget::New).unwrap();
        assert!(read_draft(dir.path()).is_none());
        write_draft(dir.path(), &d);
        clear_draft(dir.path());
        assert!(read_draft(dir.path()).is_none());
    }

    #[test]
    fn library_title_from_meta_only_in_recordings() {
        let rec = tempfile::tempdir().unwrap();
        let other = tempfile::tempdir().unwrap();
        let p = save(rec.path(), &doc(), "Nice Tune", None, SaveTarget::New).unwrap();
        assert_eq!(library_title(&p, rec.path()).as_deref(), Some("Nice Tune"));
        let q = other.path().join("x.mid");
        std::fs::copy(&p, &q).unwrap();
        assert_eq!(library_title(&q, rec.path()), None);
        assert!(is_recording(&p, rec.path()));
        assert!(!is_recording(&q, rec.path()));
    }
}
