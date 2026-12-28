//! Common types used by Neothesia

use midi_file::midly::MidiMessage;

use crate::scoring_data::ScoreData;
use crate::song_library::SongEntry;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayMode {
    Learn,
    Practice,
    Play,
}

impl PlayMode {
    pub fn label(&self) -> &'static str {
        match self {
            PlayMode::Learn => "Learn",
            PlayMode::Practice => "Practice",
            PlayMode::Play => "Play",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            PlayMode::Learn => "🎓",
            PlayMode::Practice => "🎹",
            PlayMode::Play => "🎮",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifficultyLevel {
    Easy,
    Medium,
    Hard,
}

impl DifficultyLevel {
    pub fn label(&self) -> &'static str {
        match self {
            DifficultyLevel::Easy => "EASY",
            DifficultyLevel::Medium => "MED",
            DifficultyLevel::Hard => "HARD",
        }
    }

    pub fn to_track_count_modifier(&self) -> f32 {
        match self {
            DifficultyLevel::Easy => 0.4,
            DifficultyLevel::Medium => 0.7,
            DifficultyLevel::Hard => 1.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HandSelection {
    Left,
    Right,
    Both,
}

impl HandSelection {
    pub fn label(&self) -> &'static str {
        match self {
            HandSelection::Left => "Left",
            HandSelection::Right => "Right",
            HandSelection::Both => "Both",
        }
    }
}

#[derive(Debug, Clone)]
pub struct SessionConfig {
    pub mode: PlayMode,
    pub difficulty: DifficultyLevel,
    pub hand_selection: HandSelection,
    pub speed: f32,
    pub midi_gain: f32,
    pub keyboard_enabled: bool,
    pub midi_enabled: bool,
    pub fingering_enabled: bool,
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            mode: PlayMode::Practice,
            difficulty: DifficultyLevel::Medium,
            hand_selection: HandSelection::Both,
            speed: 1.0,
            midi_gain: 1.0,
            keyboard_enabled: true,
            midi_enabled: true,
            fingering_enabled: true,
        }
    }
}

impl SessionConfig {
    pub fn for_mode(mode: PlayMode) -> Self {
        let mut config = Self::default();
        config.mode = mode;
        match mode {
            PlayMode::Learn => {
                config.speed = 0.75;
                config.midi_enabled = true;
                config.keyboard_enabled = true;
            }
            PlayMode::Practice => {
                config.speed = 1.0;
                config.midi_enabled = true;
                config.keyboard_enabled = true;
            }
            PlayMode::Play => {
                config.speed = 1.0;
                config.midi_enabled = false;
                config.keyboard_enabled = true;
                config.hand_selection = HandSelection::Both;
            }
        }
        config
    }
}

/// Events that can be sent to the Neothesia application
#[derive(Debug)]
pub enum NeothesiaEvent {
    StartSession {
        song: crate::Song,
        config: SessionConfig,
        /// A section to loop, in seconds, chosen on the song's page.
        loop_secs: Option<(f32, f32)>,
    },
    FreePlay(Option<crate::Song>),
    /// Return to the page the player came from (the Library when there is none).
    Back,
    /// Open the Home start page.
    ShowHome,
    /// A grown-up closed kids mode: back to choosing a player.
    LeaveKids,
    /// First-run finished or skipped: mark setup done, clear the history, open Home.
    FinishFirstRun,
    /// "Run setup again" in Settings: mark setup unfinished and open first-run.
    ShowFirstRun,
    /// Open Settings on the section last shown.
    ShowSettings,
    /// Open Settings on this section.
    ShowSettingsSection(crate::scene::settings::SettingsSection),
    ShowCourses,
    /// Open one course's page, by course id.
    ShowCourse(String),
    StartLesson {
        course_id: String,
        lesson_id: String,
    },
    /// Drill one weak passage of a song (no stars; runs are recorded under the song).
    StartDrill {
        song_path: std::path::PathBuf,
        section: crate::coach::analysis::WeakSection,
    },
    /// Show Today's practice (the part list).
    StartPractice,
    /// Play one rung of the current lesson.
    StartLessonRung {
        song: crate::Song,
        play: crate::scene::courses::LessonPlay,
    },
    /// A lesson rung ended; accuracy is the active hand's hit fraction.
    LessonRungDone {
        accuracy: f32,
    },
    ShowMicCalibration,
    ShowProfile,
    /// Show the Create page, opening this recording when given.
    ShowCreate {
        open: Option<std::path::PathBuf>,
    },
    /// Make a game or a course for a child: on this draft, or on the start page.
    ShowKidsEditor(Option<String>),
    /// Show the Community page.
    ShowCommunity,
    /// Open the Community page on the "For kids" tab.
    ShowKidsCommunity,
    /// "Get your space back" on a computer with no account. The page comes with the space
    /// settings; until then `app.rs` opens Settings > Community.
    ShowGetSpaceBack,
    /// The same page, reached from the welcome step of first run.
    ShowGetSpaceBackFromSetup,
    /// Back in first run, past the welcome step.
    ContinueFirstRun,
    /// Open the Community page on this player's profile.
    ShowPlayer(String),
    /// Show the Community page on the light plug-ins.
    ShowCommunityPlugins,
    /// Open the Community page on the Share form for a song, course or light plug-in.
    ShareToCommunity(crate::community::share::ShareTarget),
    ResumeFromSettings,
    /// Open the light plug-in editor on this plug-in, or on a new one.
    ShowLightPluginEditor {
        key: Option<String>,
    },
    ShowSongLibrary(Option<crate::Song>),
    ShowSongSelected {
        song: crate::Song,
        entry: SongEntry,
    },
    /// Open Song details with this bar range (1-based, inclusive) set as the practice loop.
    ShowSongWithLoop {
        song: crate::Song,
        bars: (u32, u32),
    },
    ShowScore {
        song: crate::Song,
        score_data: ScoreData,
    },
    MidiInput {
        channel: u8,
        message: MidiMessage,
    },
}

/// Playback parameters derived from a chosen session mode.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaybackSettings {
    pub speed: f32,
    pub wait_mode: bool,
}

impl From<&SessionConfig> for PlaybackSettings {
    fn from(config: &SessionConfig) -> Self {
        match config.mode {
            PlayMode::Learn => Self {
                speed: config.speed,
                wait_mode: true,
            },
            PlayMode::Practice => Self {
                speed: config.speed,
                wait_mode: false,
            },
            PlayMode::Play => Self {
                speed: 1.0,
                wait_mode: false,
            },
        }
    }
}

#[cfg(test)]
mod playback_tests {
    use super::*;

    #[test]
    fn learn_mode_enables_wait() {
        let p = PlaybackSettings::from(&SessionConfig::for_mode(PlayMode::Learn));
        assert!(p.wait_mode);
        assert_eq!(p.speed, 0.75);
    }

    #[test]
    fn practice_mode_keeps_speed() {
        let mut c = SessionConfig::for_mode(PlayMode::Practice);
        c.speed = 0.5;
        let p = PlaybackSettings::from(&c);
        assert_eq!(p.speed, 0.5);
        assert!(!p.wait_mode);
    }

    #[test]
    fn play_mode_forces_full_speed() {
        let mut c = SessionConfig::for_mode(PlayMode::Play);
        c.speed = 0.5;
        let p = PlaybackSettings::from(&c);
        assert_eq!(p.speed, 1.0);
        assert!(!p.wait_mode);
    }
}
