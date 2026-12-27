//! Game-side lesson helpers that depend on the coach and the song type.

use super::generate::lesson_notes_with_roles;
use super::model::{Hands, Lesson, NoteSource};
use super::smf::{Hand, LessonNote, render_smf};
use crate::coach::bars::BarMap;

/// A drill on one weak passage of a song. Hands: the weak hand alone when the errors are
/// mostly one hand's, else the only hand that plays there, else both (the ladder splits
/// them). 100 % speed is the song's own tempo. `roles`: the hands the player chose for the
/// song's tracks, if any.
pub fn drill_lesson(
    song_path: &std::path::Path,
    section: &crate::coach::analysis::WeakSection,
    roles: Option<Vec<midi_file::TrackRole>>,
) -> Lesson {
    let (bpm, beats_per_bar) = match midi_file::MidiFile::new(song_path) {
        Ok(file) => {
            let bars = BarMap::from_file(&file);
            let (t0, _) = bars.bar_range_secs(section.first_bar, section.last_bar);
            let per_bar = (bars.quarters_per_bar(section.first_bar).round() as u8).max(1);
            (bars.bpm_at(t0), per_bar)
        }
        Err(_) => (120.0, 4),
    };
    let hands = match section.mostly_hand {
        Some(Hand::Right) => Hands::Right,
        Some(Hand::Left) => Hands::Left,
        None => Hands::Both,
    };
    let place = if section.first_bar == section.last_bar {
        format!("Bar {}", section.first_bar)
    } else {
        format!("Bars {}\u{2013}{}", section.first_bar, section.last_bar)
    };
    let mut lesson = Lesson {
        id: "drill".into(),
        title: format!("Practice: {place}"),
        instruction: "Let's work on this passage a little at a time. Start slowly and build up \u{2014} you've got this.".into(),
        source: NoteSource::SongFile {
            path: song_path.to_path_buf(),
            start_bar: section.first_bar,
            end_bar: section.last_bar,
        },
        hands,
        tags: section.main_tags.iter().map(|t| t.to_string()).collect(),
        bpm,
        beats_per_bar,
        goal: 0.8,
    };
    if section.mostly_hand.is_none() {
        // A two-hand ladder over one hand's notes would hold rungs that pass by themselves.
        if let Ok(notes) = lesson_notes_with_roles(&lesson, &|_| None, &|_| roles.clone()) {
            let plays = |hand| notes.iter().any(|n| n.hand == hand);
            lesson.hands = match (plays(Hand::Right), plays(Hand::Left)) {
                (true, false) => Hands::Right,
                (false, true) => Hands::Left,
                _ => Hands::Both,
            };
        }
    }
    lesson
}

pub fn lesson_song(
    name: &str,
    notes: &[LessonNote],
    bpm: f32,
    beats_per_bar: u8,
) -> Result<crate::Song, String> {
    let data = render_smf(notes, bpm, beats_per_bar);
    let file = midi_file::MidiFile::from_bytes(name, &data)?;
    Ok(crate::Song::new(file))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn n(hand: Hand, pitch: u8, start: f32, len: f32) -> LessonNote {
        LessonNote {
            hand,
            pitch,
            start_beats: start,
            len_beats: len,
            velocity: 80,
        }
    }

    fn sample() -> Vec<LessonNote> {
        vec![
            n(Hand::Right, 60, 0.0, 1.0),
            n(Hand::Right, 62, 1.0, 1.0),
            n(Hand::Right, 64, 2.0, 2.0),
            n(Hand::Left, 48, 0.0, 2.0),
            n(Hand::Left, 55, 2.0, 2.0),
        ]
    }

    fn write_song(dir: &std::path::Path) -> std::path::PathBuf {
        let n = |hand, pitch, start| LessonNote {
            hand,
            pitch,
            start_beats: start,
            len_beats: 1.0,
            velocity: 80,
        };
        let notes = [
            n(Hand::Right, 72, 0.0),
            n(Hand::Right, 74, 4.0),
            n(Hand::Right, 76, 5.0),
            n(Hand::Left, 48, 8.0),
            n(Hand::Right, 77, 8.0),
        ];
        let path = dir.join("test.mid");
        std::fs::write(&path, render_smf(&notes, 90.0, 4)).unwrap();
        path
    }

    fn section(first: u32, last: u32, hand: Option<Hand>) -> crate::coach::analysis::WeakSection {
        crate::coach::analysis::WeakSection {
            first_bar: first,
            last_bar: last,
            error_rate: 0.5,
            main_tags: vec!["leap"],
            mostly_hand: hand,
        }
    }

    #[test]
    fn drill_lesson_bar_range_and_hand() {
        let dir = tempfile::tempdir().unwrap();
        let path = write_song(dir.path());
        let both = drill_lesson(&path, &section(2, 3, None), None);
        assert_eq!(both.hands, Hands::Both);
        assert_eq!(both.goal, 0.8);
        assert!((both.bpm - 90.0).abs() < 0.01);
        assert_eq!(both.tags, vec!["leap".to_string()]);
        assert!(matches!(
            both.source,
            NoteSource::SongFile {
                start_bar: 2,
                end_bar: 3,
                ..
            }
        ));
        assert!(both.title.contains("2\u{2013}3"));
        assert_eq!(
            drill_lesson(&path, &section(2, 3, Some(Hand::Left)), None).hands,
            Hands::Left
        );
        assert_eq!(
            drill_lesson(&path, &section(2, 3, Some(Hand::Right)), None).hands,
            Hands::Right
        );
        // Only one hand plays the passage: the ladder is that hand's.
        assert_eq!(
            drill_lesson(&path, &section(2, 2, None), None).hands,
            Hands::Right
        );
        // Unreadable song: falls back to 120 BPM instead of panicking.
        assert_eq!(
            drill_lesson(&dir.path().join("x.mid"), &section(1, 1, None), None).bpm,
            120.0
        );
    }

    #[test]
    fn drill_lesson_takes_the_time_signature_of_its_first_bar() {
        // 4/4 for the first bar (1920 pulses), then 3/4.
        let track: &[u8] = &[
            0x00, 0xff, 0x58, 0x04, 4, 2, 24, 8, //
            0x00, 0x90, 60, 80, 0x83, 0x60, 0x80, 60, 0, // a quarter note
            0x8b, 0x20, 0xff, 0x58, 0x04, 3, 2, 24, 8, // delta 1440
            0x00, 0x90, 62, 80, 0x83, 0x60, 0x80, 62, 0, //
            0x00, 0xff, 0x2f, 0x00,
        ];
        let mut data = b"MThd\x00\x00\x00\x06\x00\x00\x00\x01\x01\xe0MTrk".to_vec();
        data.extend_from_slice(&(track.len() as u32).to_be_bytes());
        data.extend_from_slice(track);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sig.mid");
        std::fs::write(&path, data).unwrap();
        assert_eq!(
            drill_lesson(&path, &section(1, 1, None), None).beats_per_bar,
            4
        );
        assert_eq!(
            drill_lesson(&path, &section(2, 2, None), None).beats_per_bar,
            3
        );
    }

    #[test]
    fn render_roundtrip() {
        let song = lesson_song("t", &sample(), 60.0, 4).unwrap();
        let tracks = &song.file.tracks;
        let rh = tracks
            .iter()
            .find(|t| t.notes.iter().any(|x| x.channel == 0))
            .unwrap();
        let lh = tracks
            .iter()
            .find(|t| t.notes.iter().any(|x| x.channel == 1))
            .unwrap();
        assert_eq!(rh.notes.len(), 3);
        assert_eq!(lh.notes.len(), 2);
        assert!(rh.notes.iter().all(|x| x.channel == 0));
        assert!(lh.notes.iter().all(|x| x.channel == 1));
        assert_eq!(rh.notes[0].start.as_secs_f32(), 0.0);
        assert!((rh.notes[0].duration.as_secs_f32() - 1.0).abs() < 1e-3);
        assert!((rh.notes[2].start.as_secs_f32() - 2.0).abs() < 1e-3);
    }

    #[test]
    fn render_bpm_120_halves_times() {
        let song = lesson_song("t", &sample(), 120.0, 4).unwrap();
        let rh = song
            .file
            .tracks
            .iter()
            .find(|t| t.notes.iter().any(|x| x.channel == 0))
            .unwrap();
        assert!((rh.notes[0].duration.as_secs_f32() - 0.5).abs() < 1e-3);
        assert!((rh.notes[1].start.as_secs_f32() - 0.5).abs() < 1e-3);
    }
}
