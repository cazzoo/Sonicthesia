//! Installing downloaded songs and courses into the player's folders.

use crate::create::store::write_atomic;
use community_proto::ids::{local_course_prefix, song_id, validate_course_id, validate_nickname};
use course_model::model::NoteSource;
use std::path::{Path, PathBuf};

/// `<config dir>/neothesia`.
pub fn base_dir() -> Option<PathBuf> {
    crate::utils::config_root()
}

pub fn songs_dir_in(base: &Path) -> PathBuf {
    base.join("community").join("songs")
}

/// Where the game looks for the player's own courses.
pub fn courses_dir_in(base: &Path) -> PathBuf {
    base.join("courses")
}

/// `<config dir>/neothesia/community/songs`.
///
/// Resolve on every call: the active profile can change between application sessions.
pub fn community_songs_dir() -> Option<PathBuf> {
    base_dir().map(|b| songs_dir_in(&b))
}

pub fn install_song_in(dir: &Path, bytes: &[u8]) -> std::io::Result<PathBuf> {
    platform::fs::create_dir_all(dir)?;
    let path = dir.join(format!("{}.mid", song_id(bytes)));
    // A file of that name is kept only when it still holds these bytes.
    let intact = platform::fs::metadata(&path)
        .is_ok_and(|m| m.is_file() && m.len() == bytes.len() as u64)
        && platform::fs::read(&path).is_ok_and(|old| old == bytes);
    if !intact {
        write_atomic(&path, bytes)?;
    }
    Ok(path)
}

fn is_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Keep the title of an installed community song next to it (its file is named by its
/// bytes). Write it before the library sees the file.
pub fn save_song_title(dir: &Path, sha: &str, title: &str, subtitle: &str) -> std::io::Result<()> {
    platform::fs::create_dir_all(dir)?;
    let line = |s: &str| s.replace(['\n', '\r'], " ");
    write_atomic(
        &dir.join(format!("{sha}.title")),
        format!("{}\n{}", line(title), line(subtitle)).as_bytes(),
    )
}

/// The `(title, composer)` saved for a community song file.
pub fn song_title(path: &Path) -> Option<(String, Option<String>)> {
    if !path.file_stem()?.to_str().is_some_and(is_sha) {
        return None;
    }
    let text = platform::fs::read_to_string(path.with_extension("title")).ok()?;
    let mut lines = text.lines();
    let title = lines.next()?.trim();
    let composer = lines.next().map(str::trim).filter(|s| !s.is_empty());
    (!title.is_empty()).then(|| (title.to_string(), composer.map(String::from)))
}

/// Re-id a downloaded course so it can never clash with the player's own.
pub fn localize_course(nick: &str, ron_text: &str) -> Result<(String, String), String> {
    let nick = validate_nickname(nick).map_err(|_| "bad uploader name".to_string())?;
    let mut course = course_model::parse_course(ron_text)?;
    let original = course.id.clone();
    // The server is untrusted: the id ends up in a file name.
    if !validate_course_id(&original) {
        return Err("bad course id".into());
    }
    // Nor may its lessons name files on this computer.
    if course
        .lessons()
        .any(|l| matches!(l.source, NoteSource::SongFile { .. }))
    {
        return Err("a downloaded course cannot use files of this computer".into());
    }
    let prefix = local_course_prefix(&nick, &original);
    course.id = prefix.clone();
    for unit in &mut course.units {
        unit.id = format!("{prefix}.{}", unit.id);
        for lesson in &mut unit.lessons {
            lesson.id = format!("{prefix}.{}", lesson.id);
        }
    }
    let text = ron::ser::to_string_pretty(&course, ron::ser::PrettyConfig::default())
        .map_err(|e| e.to_string())?;
    // Written out in full it can outgrow what the loader reads.
    if text.len() > course_model::MAX_COURSE_BYTES {
        return Err("course file is too large".into());
    }
    // `@` is in neither part, so two different (nick, id) pairs never share a file name.
    Ok((format!("{nick}@{original}.ron"), text))
}

pub fn install_course_in(dir: &Path, nick: &str, ron_text: &str) -> Result<PathBuf, String> {
    let (name, text) = localize_course(nick, ron_text)?;
    platform::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    let path = dir.join(name);
    if path.parent() != Some(dir) {
        return Err("bad course file name".into());
    }
    write_atomic(&path, text.as_bytes()).map_err(|e| e.to_string())?;
    Ok(path)
}

/// Song ids a course file refers to.
pub fn course_song_ids(ron_text: &str) -> Result<Vec<String>, String> {
    let course = course_model::parse_course(ron_text)?;
    let mut ids: Vec<String> = course
        .lessons()
        .filter_map(|l| match &l.source {
            NoteSource::CommunitySong { id, .. } => Some(id.clone()),
            _ => None,
        })
        .collect();
    ids.sort();
    ids.dedup();
    Ok(ids)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::loader::load_courses;

    const COURSE: &str = r#"#![enable(implicit_some)]
Course(
    id: "c1",
    title: "T",
    description: "D",
    units: [Unit(id: "u1", title: "U", lessons: [
        Lesson(id: "l1", title: "L", instruction: "Play", hands: Right, bpm: 60.0,
               source: Melody(right: "C4/4 D4/4"), tags: ["right_hand"]),
    ])],
)
"#;

    #[test]
    fn reinstall_same_song_is_one_file() {
        let dir = tempfile::tempdir().unwrap();
        let a = install_song_in(dir.path(), b"MThd-fake").unwrap();
        let b = install_song_in(dir.path(), b"MThd-fake").unwrap();
        assert_eq!(a, b);
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
        assert_eq!(
            a.file_name().unwrap().to_str().unwrap(),
            format!("{}.mid", song_id(b"MThd-fake"))
        );
    }

    #[test]
    fn a_saved_title_names_a_song_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = install_song_in(dir.path(), b"MThd-fake").unwrap();
        assert_eq!(song_title(&path), None);
        save_song_title(
            dir.path(),
            &song_id(b"MThd-fake"),
            "Ode\nto Joy",
            "Beethoven",
        )
        .unwrap();
        assert_eq!(
            song_title(&path),
            Some(("Ode to Joy".into(), Some("Beethoven".into())))
        );
    }

    #[test]
    fn downloaded_course_ids_do_not_clash() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("mine.ron"), COURSE).unwrap();
        install_course_in(dir.path(), "Bob", COURSE).unwrap();
        let courses = load_courses(&[dir.path().to_path_buf()]);
        assert_eq!(courses.len(), 2, "both load");
        let ids: Vec<&str> = courses.iter().map(|c| c.id.as_str()).collect();
        assert!(ids.contains(&"c1") && ids.contains(&"community.bob.c1"));
        let theirs = courses.iter().find(|c| c.id == "community.bob.c1").unwrap();
        assert_eq!(theirs.units[0].id, "community.bob.c1.u1");
        assert_eq!(theirs.units[0].lessons[0].id, "community.bob.c1.l1");
        assert!(dir.path().join("bob@c1.ron").is_file());
    }

    #[test]
    fn hostile_course_ids_are_refused() {
        let dir = tempfile::tempdir().unwrap();
        for bad in [
            "../../settings",
            "x/../y",
            "x\\..\\y",
            "..",
            ".",
            ".hid",
            "a b",
        ] {
            let text = COURSE.replacen("id: \"c1\"", &format!("id: \"{bad}\""), 1);
            assert!(
                install_course_in(dir.path(), "bob", &text).is_err(),
                "{bad}"
            );
        }
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn colliding_looking_pairs_get_distinct_files() {
        let a = localize_course("abc", &COURSE.replacen("\"c1\"", "\"x__y\"", 1))
            .unwrap()
            .0;
        let b = localize_course("abc__x", &COURSE.replacen("\"c1\"", "\"y\"", 1))
            .unwrap()
            .0;
        assert_ne!(a, b);
    }

    #[test]
    fn a_damaged_song_file_is_written_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = install_song_in(dir.path(), b"MThd-fake").unwrap();
        std::fs::write(&path, b"MTh").unwrap();
        install_song_in(dir.path(), b"MThd-fake").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"MThd-fake");
        // Same length, other bytes.
        std::fs::write(&path, b"MThd-fakX").unwrap();
        install_song_in(dir.path(), b"MThd-fake").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"MThd-fake");
    }

    /// A second name for a file sees writes made into it, not a file renamed over it.
    #[test]
    fn titles_and_courses_are_replaced_whole() {
        let dir = tempfile::tempdir().unwrap();
        let sha = song_id(b"MThd-fake");
        let title = dir.path().join(format!("{sha}.title"));
        let course = dir.path().join("bob@c1.ron");
        for path in [&title, &course] {
            std::fs::write(path, "old").unwrap();
            std::fs::hard_link(path, path.with_extension("kept")).unwrap();
        }
        save_song_title(dir.path(), &sha, "Ode to Joy", "Beethoven").unwrap();
        install_course_in(dir.path(), "bob", COURSE).unwrap();
        for path in [&title, &course] {
            assert_ne!(std::fs::read_to_string(path).unwrap(), "old");
            let kept = std::fs::read_to_string(path.with_extension("kept")).unwrap();
            assert_eq!(kept, "old", "{}", path.display());
        }
    }

    #[test]
    fn a_downloaded_course_may_not_name_local_files() {
        let text = COURSE.replace(
            r#"Melody(right: "C4/4 D4/4")"#,
            r#"SongFile(path: "/home/someone/x.mid", start_bar: 1, end_bar: 2)"#,
        );
        assert!(course_model::parse_course(&text).is_ok());
        let dir = tempfile::tempdir().unwrap();
        assert!(install_course_in(dir.path(), "bob", &text).is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn bad_course_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        assert!(install_course_in(dir.path(), "bob", "nonsense").is_err());
        assert!(install_course_in(dir.path(), "../x", COURSE).is_err());
    }
}
