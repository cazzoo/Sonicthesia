//! The lesson player and what it shares with the course page.

pub mod lesson_data;
pub mod lesson_scene;
pub mod lesson_view;

use crate::course::{Course, Hands, Ladder, Lesson};
use midi_file::{Hand, HandMap, MidiFile, MidiNote, TrackRole};
use std::sync::Arc;

pub use lesson_scene::LessonScene;

/// Render a lesson's notes; community songs resolve to the files that were downloaded, and a
/// song's passage is split between the hands as the player chose on its page.
pub fn lesson_notes(
    lesson: &Lesson,
    db: &crate::song_library::SongLibraryDatabase,
) -> Result<Vec<crate::course::LessonNote>, String> {
    crate::course::lesson_notes_with_roles(lesson, &crate::community::local::song_path, &|path| {
        db.track_roles(path)
    })
}

/// A hit counts when it lands this close (real seconds) to the expected note.
/// Same as the "Okay" timing window used for songs at normal speed.
pub const HIT_WINDOW_SECS: f32 = 0.2;

pub use crate::coach::recorder::hit_window_song_secs;

/// Which hands the player plays, and which notes those are. Lesson rungs use it, and so
/// does a song with one hand chosen or with parts the game plays.
#[derive(Debug, Clone, PartialEq)]
pub struct HandFocus {
    pub hands: Arc<HandMap>,
    pub active: Hands,
}

impl HandFocus {
    /// The focus for the hands chosen on the song's page. `None` (everything counts) when
    /// there is nothing to leave to the game: a song without any hand note, or Both on a
    /// song whose every note is a hand's. A song without both hands reads as Both.
    pub fn for_selection(
        selection: crate::common::HandSelection,
        hands: &Arc<HandMap>,
    ) -> Option<Self> {
        use crate::common::HandSelection;
        if !hands.has_hand_notes() {
            return None;
        }
        let selection = if hands.has_both_hands() {
            selection
        } else {
            HandSelection::Both
        };
        let active = match selection {
            HandSelection::Both if !hands.has_auto_notes() => return None,
            HandSelection::Both => Hands::Both,
            HandSelection::Left => Hands::Left,
            HandSelection::Right => Hands::Right,
        };
        Some(Self {
            hands: hands.clone(),
            active,
        })
    }

    /// Does the player play this hand?
    pub fn plays(&self, hand: Hand) -> bool {
        match self.active {
            Hands::Right => hand == Hand::Right,
            Hands::Left => hand == Hand::Left,
            Hands::Both => true,
        }
    }

    /// The note's hand is one the player plays. A map without any hand note counts all.
    pub fn is_scored(&self, note: &MidiNote) -> bool {
        match self.hands.hand_of(note) {
            Some(hand) => self.plays(hand),
            None => !self.hands.has_hand_notes(),
        }
    }
}

/// The notes the player is expected to play in a rung: only the active hand's, and only
/// the keys inside the player's keyboard `range`.
pub fn scored_notes<'a>(
    all: &'a [MidiNote],
    focus: &HandFocus,
    range: &std::ops::RangeInclusive<u8>,
) -> Vec<&'a MidiNote> {
    all.iter()
        .filter(|n| focus.is_scored(n))
        .filter(|n| range.contains(&n.note))
        .collect()
}

/// Fraction of `expected` notes matched by a press of the same pitch within the timing
/// window. Each press matches at most one note. Presses that match nothing (the other
/// hand's notes, wrong notes) are ignored. No expected notes counts as fully played.
pub fn rung_accuracy(expected: &[&MidiNote], hits: &[(u8, f32)], speed: f32) -> f32 {
    let window = hit_window_song_secs(speed);
    if expected.is_empty() {
        return 1.0;
    }
    let mut used = vec![false; hits.len()];
    let mut matched = 0usize;
    for note in expected {
        let start = note.start.as_secs_f32();
        let best = hits
            .iter()
            .enumerate()
            .filter(|(i, (pitch, t))| {
                !used[*i] && *pitch == note.note && (t - start).abs() <= window
            })
            .min_by(|(_, (_, a)), (_, (_, b))| (a - start).abs().total_cmp(&(b - start).abs()))
            .map(|(i, _)| i);
        if let Some(i) = best {
            used[i] = true;
            matched += 1;
        }
    }
    matched as f32 / expected.len() as f32
}

/// Shown on chord lessons when the microphone is the only enabled input.
pub fn chord_warning(lesson: &Lesson, mic_only: bool) -> Option<&'static str> {
    if mic_only && lesson.tags.iter().any(|t| t == "chord") {
        Some("Chords need a keyboard \u{2014} skip or play anyway")
    } else {
        None
    }
}

/// True when at least one input is enabled and every enabled one is the microphone.
pub fn is_mic_only(devices: &[(devices::DeviceInfo, devices::DeviceSettings, bool)]) -> bool {
    let mut enabled = devices.iter().filter(|(_, s, _)| s.enabled).peekable();
    enabled.peek().is_some() && enabled.all(|(i, _, _)| i.id.0 == devices::MIC_ID)
}

/// Track ids of the right hand (channel 0) and left hand (channel 1) in a lesson song.
/// A hand without notes gets an id nothing matches.
pub fn lesson_tracks(song: &crate::Song) -> (usize, usize) {
    let find = |channel: u8| {
        song.file
            .tracks
            .iter()
            .find(|t| t.notes.iter().any(|n| n.channel == channel))
            .map(|t| t.track_id)
            .unwrap_or(usize::MAX)
    };
    (find(0), find(1))
}

/// What the playing scene needs to run one rung of a lesson.
#[derive(Debug, Clone)]
pub struct LessonPlay {
    pub active: Hands,
    pub rh_track: usize,
    pub lh_track: usize,
    pub learn_mode: bool,
    /// Fraction of the lesson's target tempo.
    pub speed: f32,
    /// "Rung 3/6 · 70 % speed · Right hand"
    pub label: String,
    /// Run-recording key: "lesson:<course>/<lesson>", or "drill:<song path>" for a drill.
    pub song_key: String,
    /// Song seconds the lesson's time 0 sits at in the recorded song (0 outside drills).
    pub time_offset: f32,
}

impl LessonPlay {
    /// A drill on a song passage (recorded under its own "drill:<song>" key).
    pub fn is_drill(&self) -> bool {
        self.song_key
            .starts_with(crate::coach::recorder::DRILL_PREFIX)
    }

    /// The rung's hands: the right and left tracks as the lesson names them.
    pub fn focus(&self, file: &MidiFile) -> HandFocus {
        let roles: Vec<TrackRole> = (0..file.tracks.len())
            .map(|id| match id {
                id if id == self.rh_track => TrackRole::Right,
                id if id == self.lh_track => TrackRole::Left,
                _ => TrackRole::Auto,
            })
            .collect();
        HandFocus {
            hands: Arc::new(HandMap::with_roles(file, &roles)),
            active: self.active,
        }
    }
}

pub fn hand_name(h: Hands) -> &'static str {
    match h {
        Hands::Right => "Right hand",
        Hands::Left => "Left hand",
        Hands::Both => "Both hands",
    }
}

/// Lesson flow state that outlives the individual scenes.
pub struct LessonSession {
    pub course: Course,
    pub lesson_id: String,
    pub ladder: Ladder,
    /// This run is a spaced review of an already-passed lesson.
    pub is_review: bool,
    /// A failed target-speed attempt of this review already counted as a 0-star review.
    pub review_penalized: bool,
    /// Drill on a passage of a song: no stars or progress are saved.
    pub drill: Option<DrillInfo>,
    /// Rungs passed so far (for the "Rung n/m" indicator).
    pub passed_rungs: usize,
    /// Accuracy of the latest rung, for cards.
    pub last_accuracy: f32,
}

/// Where a drill's runs are recorded.
#[derive(Debug, Clone)]
pub struct DrillInfo {
    pub song_path: std::path::PathBuf,
    /// Start of the passage in the song, in seconds.
    pub offset_secs: f32,
    /// The passage's first and last bar, shown on the cards.
    pub first_bar: u32,
    pub last_bar: u32,
    /// The song's name, shown in the top bar.
    pub song_title: String,
}

impl LessonSession {
    pub fn lesson(&self) -> Option<&Lesson> {
        self.course.lesson(&self.lesson_id)
    }
}

/// Today's local calendar day number.
pub fn today() -> i64 {
    use chrono::Offset;
    let now = chrono::Local::now();
    crate::course::local_day(now.timestamp(), now.offset().fix().local_minus_utc())
}

/// Bundled plus user course folders.
pub fn load_all_courses() -> Vec<Course> {
    let mut dirs = vec![crate::course::bundled_courses_dir()];
    if let Some(d) = crate::course::loader::user_courses_dir() {
        dirs.push(d);
    }
    crate::course::load_courses(&dirs)
}

// ---- small immediate-mode UI helpers shared by the course screens ----

pub(crate) mod ui {
    use crate::gfx::prelude::*;
    use crate::scene::ply_fonts;
    use neothesia_core::design::colors;

    pub fn rgb(c: (u8, u8, u8)) -> Color {
        let (r, g, b) = colors::to_normalized(c);
        Color::new(r, g, b, 1.0)
    }

    pub fn hit(mx: f32, my: f32, x: f32, y: f32, w: f32, h: f32) -> bool {
        mx >= x && mx <= x + w && my >= y && my <= y + h
    }

    pub fn body(text: &str, x: f32, y: f32, size: f32) {
        ply_fonts::draw_body(text, x, y, size, rgb(colors::ON_SURFACE_VARIANT));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{Hands, Lesson, NoteSource};
    use std::time::Duration;

    fn note(pitch: u8, start: f32, track: usize) -> MidiNote {
        MidiNote {
            start: Duration::from_secs_f32(start),
            end: Duration::from_secs_f32(start + 0.4),
            duration: Duration::from_secs_f32(0.4),
            note: pitch,
            velocity: 80,
            channel: track as u8,
            track_id: track,
            track_color_id: track,
        }
    }

    /// A focus with `active` hands on a song whose track 1 is the right hand and track 2
    /// the left one.
    fn focus(active: Hands) -> HandFocus {
        let quarter = |pitch| vec![0, 0x90, pitch, 80, 0x60, 0x80, pitch, 0];
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 3, 0x01, 0xE0]);
        for mut t in [Vec::new(), quarter(72), quarter(48)] {
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        let file = MidiFile::from_bytes("t", &bytes).unwrap();
        let hands =
            HandMap::with_roles(&file, &[TrackRole::Auto, TrackRole::Right, TrackRole::Left]);
        HandFocus {
            hands: Arc::new(hands),
            active,
        }
    }

    fn lesson(tags: &[&str]) -> Lesson {
        Lesson {
            id: "l".into(),
            title: "t".into(),
            instruction: "i".into(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: None,
            },
            hands: Hands::Right,
            tags: tags.iter().map(|s| s.to_string()).collect(),
            bpm: 60.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    #[test]
    fn scored_notes_one_hand() {
        let all = vec![
            note(60, 0.0, 1),
            note(48, 0.0, 2),
            note(62, 1.0, 1),
            note(50, 1.0, 2),
        ];
        let rh = scored_notes(&all, &focus(Hands::Right), &(21..=108));
        assert_eq!(rh.len(), 2);
        assert!(rh.iter().all(|n| n.track_id == 1));
        let lh = scored_notes(&all, &focus(Hands::Left), &(21..=108));
        assert!(lh.iter().all(|n| n.track_id == 2) && lh.len() == 2);
        assert_eq!(
            scored_notes(&all, &focus(Hands::Both), &(21..=108)).len(),
            4
        );
    }

    #[test]
    fn other_hand_notes_ignored() {
        let all = vec![
            note(60, 0.0, 1),
            note(62, 1.0, 1),
            note(48, 0.0, 2),
            note(50, 1.0, 2),
        ];
        let expected = scored_notes(&all, &focus(Hands::Right), &(21..=108));
        let right_only = [(60u8, 0.02f32), (62, 1.0)];
        let with_left = [(60u8, 0.02f32), (48, 0.0), (62, 1.0), (50, 1.0), (48, 0.5)];
        assert_eq!(rung_accuracy(&expected, &right_only, 1.0), 1.0);
        assert_eq!(rung_accuracy(&expected, &with_left, 1.0), 1.0);
        let partial = [(60u8, 0.02f32), (48, 0.0), (50, 1.0)];
        assert_eq!(rung_accuracy(&expected, &partial, 1.0), 0.5);
    }

    #[test]
    fn keys_outside_the_keyboard_are_not_expected() {
        let all = vec![note(36, 0.0, 1), note(60, 1.0, 1)];
        let expected = scored_notes(&all, &focus(Hands::Right), &(48..=72));
        assert_eq!(rung_accuracy(&expected, &[(60, 1.0)], 1.0), 1.0);
        // Nothing left to play: the rung counts as played, like an empty one.
        let none = scored_notes(&all, &focus(Hands::Right), &(72..=96));
        assert_eq!(rung_accuracy(&none, &[], 1.0), 1.0);
    }

    #[test]
    fn rung_accuracy_edges() {
        let all = vec![note(60, 0.0, 1), note(60, 1.0, 1)];
        let expected = scored_notes(&all, &focus(Hands::Right), &(21..=108));
        // One press cannot satisfy two notes; far-off press does not count.
        assert_eq!(rung_accuracy(&expected, &[(60, 0.5)], 1.0), 0.0);
        assert_eq!(rung_accuracy(&expected, &[(60, 0.1), (60, 0.1)], 1.0), 0.5);
        assert_eq!(rung_accuracy(&[], &[], 1.0), 1.0);
    }

    #[test]
    fn hit_window_constant_in_real_time() {
        assert_eq!(hit_window_song_secs(1.0), HIT_WINDOW_SECS);
        assert!((hit_window_song_secs(0.5) - 0.1).abs() < 1e-6);
        assert_eq!(hit_window_song_secs(0.0), HIT_WINDOW_SECS); // degenerate speed
        // A press 0.15 song-seconds late is 0.25 real seconds at 60 % speed: a miss.
        let all = vec![note(60, 1.0, 1)];
        let expected = scored_notes(&all, &focus(Hands::Right), &(21..=108));
        let late = [(60u8, 1.15f32)];
        assert_eq!(rung_accuracy(&expected, &late, 1.0), 1.0);
        assert_eq!(rung_accuracy(&expected, &late, 0.6), 0.0);
        let ok = [(60u8, 1.11f32)];
        assert_eq!(rung_accuracy(&expected, &ok, 0.6), 1.0);
    }

    #[test]
    fn chord_warning_only_mic_only() {
        let chord = lesson(&["chord", "right_hand"]);
        let plain = lesson(&["right_hand"]);
        assert!(chord_warning(&chord, true).is_some());
        assert!(chord_warning(&chord, false).is_none());
        assert!(chord_warning(&plain, true).is_none());
    }
}
