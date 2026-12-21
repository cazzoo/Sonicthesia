//! Song details: what the page shows and the player's plan, as pure data.
//!
//! [`SongDetailsData::build`] turns a database entry, the loaded song, the resume record and
//! the bar map into the texts of the hero. [`PlanState`] is what the player chose in "How
//! you'll play" and turns into a `SessionConfig` plus an optional loop.

use std::path::PathBuf;

use crate::coach::bars::BarMap;
use crate::common::{HandSelection, PlayMode, SessionConfig};
use crate::progress::store::ResumeRecord;
use crate::scene::library::data::{card_data, difficulty_tone, format_length, relative_date};
use crate::song::Song;
use crate::song_library::SongEntry;
use crate::song_library::models::difficulty_label;
use crate::ui::kit::display::ChipTone;

/// The slowest and fastest speed the slider offers, in percent.
pub const SPEED_MIN: f32 = 50.0;
pub const SPEED_MAX: f32 = 150.0;
pub const SPEED_STEP: f32 = 5.0;

/// What the player chose under "How you'll play".
#[derive(Clone, Debug, PartialEq)]
pub struct PlanState {
    pub mode: PlayMode,
    pub hands: HandSelection,
    /// 1.0 is full speed. In Play mode it is always 1.0.
    pub speed: f32,
    /// The section to loop, as first and last bar (1-based, inclusive).
    pub loop_bars: Option<(u32, u32)>,
}

impl PlanState {
    /// The plan a song starts with: the mode's own defaults, both hands, no loop.
    pub fn new(mode: PlayMode) -> Self {
        let defaults = SessionConfig::for_mode(mode);
        Self {
            mode,
            hands: HandSelection::Both,
            speed: defaults.speed,
            loop_bars: None,
        }
    }

    /// Choose a mode. Play runs at full speed; leaving it brings back the speed the new mode
    /// starts at. A chosen loop stays for when the player switches back.
    pub fn set_mode(&mut self, mode: PlayMode) {
        if mode == self.mode {
            return;
        }
        if mode == PlayMode::Play {
            self.speed = 1.0;
        } else if self.mode == PlayMode::Play {
            self.speed = SessionConfig::for_mode(mode).speed;
        }
        self.mode = mode;
    }

    /// Speed in percent, as the slider shows it.
    pub fn speed_percent(&self) -> f32 {
        (self.speed * 100.0).round()
    }

    pub fn set_speed_percent(&mut self, percent: f32) {
        self.speed = (percent.clamp(SPEED_MIN, SPEED_MAX) / 100.0).clamp(0.5, 1.5);
    }

    /// Whether the speed is fixed (Play mode).
    pub fn speed_locked(&self) -> bool {
        self.mode == PlayMode::Play
    }

    /// The session to play: the mode's defaults, then the plan's hands and speed. The player's
    /// other settings (difficulty, fingering, gain) come from `base`.
    pub fn session(&self, base: &SessionConfig) -> SessionConfig {
        let mut session = SessionConfig::for_mode(self.mode);
        session.difficulty = base.difficulty;
        session.fingering_enabled = base.fingering_enabled;
        session.midi_gain = base.midi_gain;
        session.hand_selection = self.hands;
        session.speed = if self.speed_locked() { 1.0 } else { self.speed };
        session
    }

    /// The loop in seconds, `None` in Play mode or without a chosen section.
    pub fn loop_secs(&self, bars: &BarMap) -> Option<(f32, f32)> {
        if self.mode == PlayMode::Play {
            return None;
        }
        let (a, b) = self.loop_bars?;
        let (first, last) = (a.min(b).max(1), a.max(b).max(1));
        Some(bars.bar_range_secs(first, last))
    }

    /// The line under Start: "Learn · both hands · 75% · bars 9–16".
    pub fn summary(&self) -> String {
        let hands = match self.hands {
            HandSelection::Both => "both hands",
            HandSelection::Left => "left hand",
            HandSelection::Right => "right hand",
        };
        let mut parts = vec![self.mode.label().to_string(), hands.to_string()];
        if !self.speed_locked() {
            parts.push(format!("{}%", self.speed_percent() as u32));
        }
        parts.push(match self.loop_bars.filter(|_| self.mode != PlayMode::Play) {
            Some((a, b)) if a.min(b) != a.max(b) => format!("bars {}\u{2013}{}", a.min(b), a.max(b)),
            Some((a, _)) => format!("bar {a}"),
            None => "whole song".to_string(),
        });
        parts.join(" \u{b7} ")
    }
}

/// An action in the overflow menu beside Start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Share,
    EditRecording,
}

impl Overflow {
    pub fn label(self) -> &'static str {
        match self {
            Overflow::Share => "Share to Community",
            Overflow::EditRecording => "Edit recording",
        }
    }
}

/// The menu's items. Sharing needs a community server and a song that did not come from the
/// community; editing is for the player's own recordings.
pub fn overflow_items(community: bool, community_file: bool, own_recording: bool) -> Vec<Overflow> {
    let mut items = Vec::new();
    if community && !community_file {
        items.push(Overflow::Share);
    }
    if own_recording {
        items.push(Overflow::EditRecording);
    }
    items
}

/// The best-score line of the hero.
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreLine {
    /// "88%".
    pub percent: String,
    pub stars: u8,
    /// "best \u{b7} last played 2 days ago".
    pub note: String,
}

/// Where a resumed song would pick up.
#[derive(Clone, Debug, PartialEq)]
pub struct ResumeInfo {
    pub bar: u32,
    pub position_secs: f32,
}

/// The texts and numbers of the hero.
#[derive(Clone, Debug, PartialEq)]
pub struct SongDetailsData {
    /// The composer, or the folder the file is in.
    pub overline: Option<String>,
    pub title: String,
    /// "Medium \u{b7} 5/10".
    pub difficulty: String,
    pub difficulty_tone: ChipTone,
    /// "2:54".
    pub length: String,
    /// "2 tracks".
    pub tracks: String,
    /// "Played 12 times", hidden for a song never played.
    pub played: Option<String>,
    /// `None` for a song with no score yet.
    pub score: Option<ScoreLine>,
    /// Present only when the resume record is for this song.
    pub resume: Option<ResumeInfo>,
    /// Bars in the song, for the section strip.
    pub total_bars: u32,
    pub cover_path: Option<PathBuf>,
}

/// "last played yesterday" / "last played 3 days ago" / "last played Dec 3, 2026".
fn last_played_phrase(rel: &str) -> String {
    match rel {
        "Today" | "Yesterday" | "Last week" | "Last month" => {
            format!("last played {}", rel.to_lowercase())
        }
        r => format!("last played {r}"),
    }
}

impl SongDetailsData {
    /// The page's data as of today.
    pub fn build(
        entry: &SongEntry,
        song: &Song,
        resume: Option<&ResumeRecord>,
        bars: &BarMap,
    ) -> Self {
        Self::build_on(entry, song, resume, bars, chrono::Local::now().date_naive())
    }

    /// [`build`](Self::build) with `today` given, so the dates in the texts are testable.
    pub fn build_on(
        entry: &SongEntry,
        song: &Song,
        resume: Option<&ResumeRecord>,
        bars: &BarMap,
        today: chrono::NaiveDate,
    ) -> Self {
        let card = card_data(entry);
        let band = difficulty_label(entry.difficulty);
        let difficulty = if (1..=10).contains(&entry.difficulty) {
            format!("{band} \u{b7} {}/10", entry.difficulty)
        } else {
            band.to_string()
        };
        let tracks = if entry.track_count == 1 {
            "1 track".to_string()
        } else {
            format!("{} tracks", entry.track_count)
        };
        let score = entry.best_score.filter(|s| *s > 0.0).map(|s| {
            let last = entry
                .last_played_at
                .map(|t| relative_date(t.with_timezone(&chrono::Local).date_naive(), today));
            let note = match last {
                Some(rel) => format!("best \u{b7} {}", last_played_phrase(&rel)),
                None => "best".to_string(),
            };
            ScoreLine {
                percent: format!("{}%", s.round().min(100.0) as u32),
                stars: entry.best_stars.min(5),
                note,
            }
        });
        let path = song.path.as_deref().unwrap_or(&entry.file_path);
        let resume = resume
            .filter(|r| r.song_path == path || r.song_path == entry.file_path)
            .filter(|r| r.position_secs > 0.0)
            .map(|r| ResumeInfo {
                bar: bars.bar_at(r.position_secs),
                position_secs: r.position_secs,
            });
        Self {
            overline: card.subtitle,
            title: entry.name.clone(),
            difficulty,
            difficulty_tone: difficulty_tone(entry.difficulty),
            length: format_length(entry.duration_secs),
            tracks,
            played: match entry.play_count {
                0 => None,
                1 => Some("Played 1 time".to_string()),
                n => Some(format!("Played {n} times")),
            },
            score,
            resume,
            total_bars: bars.bar_at(entry.duration_secs as f32),
            cover_path: entry.cover_path.clone(),
        }
    }
}

/// A one-track, four-bar MIDI file in 4/4 at 120 bpm (two seconds a bar).
#[cfg(test)]
pub(crate) fn test_midi_bytes() -> Vec<u8> {
    let mut track: Vec<u8> = vec![0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20];
    for i in 0..16u8 {
        track.extend([0, 0x90, 60 + i % 5, 80]);
        // 480 ticks: a variable-length quantity of two bytes.
        track.extend([0x83, 0x60, 0x80, 60 + i % 5, 0]);
    }
    track.extend([0, 0xFF, 0x2F, 0]);
    let mut bytes = b"MThd".to_vec();
    bytes.extend([0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0]);
    bytes.extend(b"MTrk");
    bytes.extend((track.len() as u32).to_be_bytes());
    bytes.extend(track);
    bytes
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn song() -> Song {
        let file = midi_file::MidiFile::from_bytes("Fur Elise", &test_midi_bytes()).unwrap();
        let mut song = Song::new(file);
        song.path = Some("/music/Fur Elise.mid".into());
        song
    }

    pub fn entry() -> SongEntry {
        SongEntry {
            id: 7,
            file_path: "/music/Beethoven/Fur Elise.mid".into(),
            name: "F\u{fc}r Elise".into(),
            difficulty: 5,
            duration_secs: 174,
            track_count: 2,
            play_count: 12,
            last_score: Some(80.0),
            best_score: Some(88.0),
            last_played_at: Some(chrono::Utc::now() - chrono::Duration::days(2)),
            created_at: chrono::Utc::now(),
            genre: None,
            labels: Vec::new(),
            composer: Some("Ludwig van Beethoven".into()),
            cover_path: None,
            best_stars: 4,
        }
    }

    fn bars() -> BarMap {
        BarMap::from_file(&song().file)
    }

    fn record(path: &str, pos: f32) -> ResumeRecord {
        ResumeRecord {
            song_path: path.into(),
            position_secs: pos,
            duration_secs: 8.0,
            hand: None,
            mode: None,
            bar: None,
        }
    }

    #[test]
    fn session_for_each_mode() {
        let base = SessionConfig::default();
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.hands = HandSelection::Left;
        let s = plan.session(&base);
        assert_eq!(s.mode, PlayMode::Learn);
        assert_eq!(s.hand_selection, HandSelection::Left);
        assert_eq!(s.speed, 0.75);
        plan.set_speed_percent(60.0);
        assert_eq!(plan.session(&base).speed, 0.6);
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.session(&base).mode, PlayMode::Practice);
        assert_eq!(plan.session(&base).speed, 0.6);
        plan.set_mode(PlayMode::Play);
        let s = plan.session(&base);
        assert_eq!((s.mode, s.speed), (PlayMode::Play, 1.0));
        assert_eq!(s.hand_selection, HandSelection::Left, "Play keeps the chosen hand");
        assert!(plan.speed_locked());
    }

    #[test]
    fn leaving_play_restores_the_new_modes_speed() {
        let mut plan = PlanState::new(PlayMode::Practice);
        plan.set_mode(PlayMode::Play);
        plan.set_mode(PlayMode::Learn);
        assert_eq!(plan.speed, 0.75);
        plan.set_mode(PlayMode::Play);
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.speed, 1.0);
    }

    #[test]
    fn speed_is_clamped_to_the_slider_range() {
        let mut plan = PlanState::new(PlayMode::Practice);
        plan.set_speed_percent(10.0);
        assert_eq!(plan.speed, 0.5);
        plan.set_speed_percent(400.0);
        assert_eq!(plan.speed, 1.5);
    }

    #[test]
    fn loop_secs_follow_the_bars_and_vanish_in_play() {
        let bars = bars();
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.loop_bars = Some((2, 3));
        // 120 bpm in 4/4: two seconds a bar.
        let (a, b) = plan.loop_secs(&bars).unwrap();
        assert!((a - 2.0).abs() < 0.01 && (b - 6.0).abs() < 0.01, "{a} {b}");
        // Picked right to left, the same section.
        plan.loop_bars = Some((3, 2));
        assert_eq!(plan.loop_secs(&bars), Some((a, b)));
        plan.set_mode(PlayMode::Play);
        assert_eq!(plan.loop_secs(&bars), None);
        // The loop is kept for when the player switches back.
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.loop_secs(&bars), Some((a, b)));
    }

    #[test]
    fn summary_captions() {
        let mut plan = PlanState::new(PlayMode::Learn);
        assert_eq!(plan.summary(), "Learn \u{b7} both hands \u{b7} 75% \u{b7} whole song");
        plan.loop_bars = Some((9, 16));
        assert_eq!(plan.summary(), "Learn \u{b7} both hands \u{b7} 75% \u{b7} bars 9\u{2013}16");
        plan.loop_bars = Some((4, 4));
        assert!(plan.summary().ends_with("bar 4"));
        plan.loop_bars = Some((9, 16));
        plan.hands = HandSelection::Right;
        plan.set_mode(PlayMode::Play);
        assert_eq!(plan.summary(), "Play \u{b7} right hand \u{b7} whole song");
        plan.set_mode(PlayMode::Practice);
        plan.hands = HandSelection::Left;
        assert_eq!(plan.summary(), "Practice \u{b7} left hand \u{b7} 100% \u{b7} bars 9\u{2013}16");
    }

    #[test]
    fn hero_texts() {
        let e = entry();
        let today = chrono::Local::now().date_naive();
        let d = SongDetailsData::build_on(&e, &song(), None, &bars(), today);
        assert_eq!(d.overline.as_deref(), Some("Ludwig van Beethoven"));
        assert_eq!(d.title, "F\u{fc}r Elise");
        assert_eq!(d.difficulty, "Medium \u{b7} 5/10");
        assert_eq!(d.length, "2:54");
        assert_eq!(d.tracks, "2 tracks");
        assert_eq!(d.played.as_deref(), Some("Played 12 times"));
        let score = d.score.unwrap();
        assert_eq!(score.percent, "88%");
        assert_eq!(score.stars, 4);
        assert_eq!(score.note, "best \u{b7} last played 2 days ago");
        assert!(d.resume.is_none());
    }

    #[test]
    fn a_new_song_has_no_score_and_no_played_chip() {
        let mut e = entry();
        e.play_count = 0;
        e.best_score = None;
        e.last_played_at = None;
        e.composer = None;
        e.track_count = 1;
        let d = SongDetailsData::build_on(&e, &song(), None, &bars(), chrono::Local::now().date_naive());
        assert!(d.played.is_none() && d.score.is_none());
        assert_eq!(d.tracks, "1 track");
        // No composer: the folder the file is in.
        assert_eq!(d.overline.as_deref(), Some("Beethoven"));
        e.play_count = 1;
        let d = SongDetailsData::build_on(&e, &song(), None, &bars(), chrono::Local::now().date_naive());
        assert_eq!(d.played.as_deref(), Some("Played 1 time"));
    }

    #[test]
    fn resume_shows_only_for_the_same_song() {
        let e = entry();
        let today = chrono::Local::now().date_naive();
        let mine = record("/music/Fur Elise.mid", 5.0);
        let d = SongDetailsData::build_on(&e, &song(), Some(&mine), &bars(), today);
        assert_eq!(d.resume, Some(ResumeInfo { bar: 3, position_secs: 5.0 }));
        let other = record("/music/Canon.mid", 5.0);
        assert!(SongDetailsData::build_on(&e, &song(), Some(&other), &bars(), today).resume.is_none());
        let at_start = record("/music/Fur Elise.mid", 0.0);
        assert!(SongDetailsData::build_on(&e, &song(), Some(&at_start), &bars(), today).resume.is_none());
    }

    #[test]
    fn overflow_item_visibility() {
        use Overflow::{EditRecording, Share};
        assert_eq!(overflow_items(true, false, false), vec![Share]);
        assert_eq!(overflow_items(true, false, true), vec![Share, EditRecording]);
        // A downloaded community song is not offered for sharing again.
        assert!(overflow_items(true, true, false).is_empty());
        // No community server: no sharing.
        assert_eq!(overflow_items(false, false, true), vec![EditRecording]);
        assert!(overflow_items(false, false, false).is_empty());
    }

    #[test]
    fn last_played_phrases() {
        assert_eq!(last_played_phrase("Yesterday"), "last played yesterday");
        assert_eq!(last_played_phrase("3 days ago"), "last played 3 days ago");
        assert_eq!(last_played_phrase("Dec 3, 2026"), "last played Dec 3, 2026");
    }
}
