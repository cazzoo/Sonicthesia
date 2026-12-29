//! The playing scene: the song, the keyboard, the HUD and the run bookkeeping.

use crate::note_style::hand_or_split;
use crate::{
    NeothesiaEvent,
    context::Context,
    effects::{EffectsManager, ScreenFlash, ScreenShake},
    scoring::{LiveScoreTracker, StreakMilestone, TimingQuality},
    song::Song,
};
use light_plugins::{KeyEvent, KeyState};
use std::time::Duration;

use crate::coach::bars::BarMap;
use crate::gfx::prelude::*;
use crate::note_style::NoteStyle;
use crate::render::note_view::{self, KeySpan, SheetLoader, ViewFrame};
use crate::render::ply::PianoKeyboardRenderer;
use crate::render::ply::piano_keyboard::KeyboardFrame;
use crate::scene::play_hud::feedback::Feedback;
use crate::scene::play_hud::layout::hud_layout;
use crate::scene::play_hud::logic::{self, Modal};
use crate::scene::play_hud::note_map::MapSource;
use crate::scene::play_hud::overlays::tall_keys_chip_top;
use crate::scene::play_hud::{Hud, HudAction, HudView};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::theme::reduce_motion;
use crate::virtual_resolution::{vh, vmouse, vw};
use neothesia_core::config::{Config, KeyNames, NoteNaming, NoteView};
use neothesia_core::design::studio::text_scale;
use piano_layout::KeyboardLayout;

mod score;
#[cfg(test)]
pub(crate) mod snapshots;

/// PLY Playing Scene — full top bar with playback controls
/// How long a LUMI key flashes after a press, in real seconds.
const LUMI_FLASH_SECS: f32 = 0.15;
/// How long before a note its key lights up.
const KEY_HINT_SECS: f32 = 0.5;

/// A press stays lit at least this long (seconds).
const HELD_MIN_SECS: f32 = 0.15;

/// The most real time one frame moves the song: a stall (a dragged window, a sleeping
/// computer) must not skip past notes.
const MAX_STEP_SECS: f32 = 0.1;

/// How much song time a frame of `dt` real seconds is at `speed`.
fn song_step(dt: f32, speed: f32) -> f32 {
    dt.min(MAX_STEP_SECS) * speed
}

/// A key the player pressed, judged as it went down.
struct HeldKey {
    key: u8,
    state: KeyState,
    left: bool,
    colour: [u8; 3],
    /// On `key_clock`.
    min_until: f32,
    released: bool,
    /// Pressed with the pointer.
    mouse: bool,
}

impl HeldKey {
    fn shows(&self, clock: f32) -> bool {
        !self.released || clock < self.min_until
    }
}

pub struct PlyPlayingScene {
    song: Song,
    paused: bool,
    piano_keyboard: PianoKeyboardRenderer,
    /// The pitches the on-screen keyboard has.
    keys: std::ops::RangeInclusive<u8>,
    mouse_was_pressed: bool,
    /// How notes are named and coloured.
    note_style: NoteStyle,
    /// Names are shown on the keyboard or on the falling notes.
    names_on: bool,
    waterfall: Option<crate::render::ply::waterfall::PlyWaterfallRenderer>,
    /// The chosen way to show the notes.
    note_view: NoteView,
    /// The song's bars, which some views draw.
    bars: BarMap,
    /// The song engraved, for the sheet views.
    sheet: SheetLoader,
    playback_time: f32,

    // Top bar state
    speed_multiplier: f32,
    runtime_gain: f32,
    /// The waterfall's fall speed, as in the config.
    fall_speed: f32,
    /// A popover changed the config and it has not been written to disk yet.
    settings_dirty: bool,
    looper_active: bool,
    looper_start: f32,
    looper_end: f32,
    wait_mode: bool,
    /// Wait mode: notes the song is waiting for (pitch -> start).
    waiting_for_notes: std::collections::HashMap<u8, u64>,
    /// Wait mode: notes the player already hit that are still sounding.
    wait_satisfied: std::collections::HashMap<u8, u64>,

    // Cached song duration
    song_length: f32,
    lead_in: f32,

    // Waterfall audio tracking
    active_waterfall_notes: std::collections::HashSet<u8>,

    live_score: LiveScoreTracker,
    /// Waterfall notes already hit: each expected note scores at most once.
    consumed_notes: std::collections::HashSet<usize>,
    effects: EffectsManager,
    feedback: Feedback,

    // LUMI hints: key flashes `(note, correct, until)` in song time, the LUMI's key range
    // when out-of-range notes are excused, and what the range overlay shows.
    lumi_flashes: Vec<(u8, bool, f32)>,
    lumi_excuse_range: Option<(u8, u8)>,
    lumi_overlay: (Option<(u8, u8)>, Option<i8>, Option<i8>),

    /// The keys the player holds, as light plug-ins see them.
    held: Vec<HeldKey>,
    /// Seconds this scene has run, for how long a short press stays lit.
    key_clock: f32,

    /// Set when this scene plays one rung of a lesson; `None` for ordinary song play.
    lesson: Option<LessonRun>,
    /// The hands the player plays, when the game plays some notes of the song.
    hands: Option<crate::scene::courses::HandFocus>,
    /// (pitch, song time) of every key press, for run recording; saved when the song ends.
    presses: Vec<(u8, f32)>,
    /// Set when the player seeks, loops, changes speed or toggles wait mode mid-run: the
    /// recorded run is then saved untimed and ignored by the analysis.
    run_disturbed: bool,
    /// Real seconds spent actually playing (key pressed in the last 5 s), for progression.
    activity: crate::progress::events::ActivityTracker,
    /// The run was already reported to progression (it played to its end).
    run_reported: bool,

    /// The play controls (shortcuts now; drawn controls in later tasks).
    hud: Hud,
    /// What is on screen over the song: the pause card or a popover.
    modal: Modal,
    /// Whether the song was paused before a popover opened, to restore on close.
    paused_before_modal: bool,
    muted: bool,
    mode: crate::common::PlayMode,
    hand_selection: crate::common::HandSelection,
    /// The song has both hands, so the subtitle can name the hand in play.
    has_both_hands: bool,
    /// When the first note of the song is due.
    first_note: f32,
    /// The song got as far as its first note in this run.
    reached_first_note: bool,
    /// The hands changed after the first note was due: the run is not ranked, not a best
    /// score and not kept for the coach.
    hands_switched: bool,
    /// After a hand switch, only notes due from here (song seconds) are counted.
    counted_from: f32,
    /// The HUD's title: the song's name without the composer.
    title: String,
    /// Seconds spent waiting for notes, for the effects that go on meanwhile.
    waited: f32,
    /// The HUD's subtitle: composer, mode and hands. A lesson shows its own label instead.
    subtitle: String,
}

/// Whether names are written anywhere in the play view.
fn names_on(config: &Config) -> bool {
    config.key_names() != KeyNames::Off || config.note_labels()
}

/// Picking a naming turns names on in both places when they were off everywhere, and otherwise
/// only changes the naming; `None` turns both off.
fn choose_note_names(config: &mut Config, naming: Option<NoteNaming>) {
    match naming {
        None => {
            config.set_key_names(KeyNames::Off);
            config.set_note_labels(false);
        }
        Some(naming) => {
            if !names_on(config) {
                config.set_key_names(KeyNames::All);
                config.set_note_labels(true);
            }
            config.set_note_naming(naming);
        }
    }
}

/// Whether a new press may play a key: no card or popover was up when it came, none is up
/// after it, and the HUD did not use it.
fn press_reaches_keys(before: Modal, after: Modal, hud_took: bool) -> bool {
    before == Modal::None && after == Modal::None && !hud_took
}

/// The HUD subtitle: the parts that are present, joined with " \u{b7} ".
pub(crate) fn play_subtitle(
    composer: Option<&str>,
    mode_label: &str,
    hands: Option<&str>,
) -> String {
    [composer, Some(mode_label), hands]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" \u{b7} ")
}

fn hands_label(selection: crate::common::HandSelection) -> &'static str {
    match selection {
        crate::common::HandSelection::Left => "Left hand",
        crate::common::HandSelection::Right => "Right hand",
        crate::common::HandSelection::Both => "Both hands",
    }
}

/// Lesson rung state: which hand is scored and the presses recorded so far.
struct LessonRun {
    play: crate::scene::courses::LessonPlay,
    focus: crate::scene::courses::HandFocus,
    /// (pitch, song time in seconds) of every key press.
    hits: Vec<(u8, f32)>,
}

impl PlyPlayingScene {
    pub fn new(song: Song, session: &crate::common::SessionConfig) -> Self {
        Self::with_config(song, session, &Config::new())
    }

    /// Like `new`, with the config given: tests use it so they never read `settings.ron`.
    pub(crate) fn with_config(
        song: Song,
        session: &crate::common::SessionConfig,
        config: &Config,
    ) -> Self {
        let range = config.piano_range();
        let keyboard_range = piano_layout::KeyboardRange::new(range.clone());
        let sizing = piano_layout::Sizing::new(40.0, 120.0);
        let layout = KeyboardLayout::from_range(sizing, keyboard_range);

        let piano_keyboard = PianoKeyboardRenderer::new(layout, config);

        // Compute song duration from tracks and count total notes
        let lead_in = 3.0f32;
        let mut last_note_end = 0.0f32;
        for track in song.file.tracks.iter() {
            if let Some(note) = track.notes.last() {
                let end = note.start.as_secs_f32() + note.duration.as_secs_f32();
                last_note_end = last_note_end.max(end);
            }
        }
        let song_length = last_note_end + lead_in;
        let first_note = song
            .file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .map(|n| n.start.as_secs_f32())
            .fold(f32::INFINITY, f32::min);

        let playback = crate::common::PlaybackSettings::from(session);
        let mut song = song;
        let bars = BarMap::from_file(&song.file);
        song.config.wait_mode = playback.wait_mode;

        // Initialize gain from config
        let runtime_gain = logic::step_gain(config.playback_gain(), 0);

        let mut scene = Self {
            song,
            paused: false,
            piano_keyboard,
            keys: range,
            mouse_was_pressed: false,
            note_style: NoteStyle::from_config(config),
            names_on: names_on(config),
            waterfall: None,
            note_view: config.note_view(),
            bars,
            sheet: SheetLoader::default(),
            playback_time: -lead_in,
            speed_multiplier: logic::clamp_speed(playback.speed),
            runtime_gain,
            fall_speed: config.animation_speed().abs(),
            settings_dirty: false,
            looper_active: false,
            looper_start: 0.0,
            looper_end: 0.0,
            wait_mode: playback.wait_mode,
            waiting_for_notes: std::collections::HashMap::new(),
            wait_satisfied: std::collections::HashMap::new(),
            song_length,
            lead_in,
            active_waterfall_notes: std::collections::HashSet::new(),
            live_score: LiveScoreTracker::new(),
            effects: EffectsManager::new(),
            feedback: Feedback::default(),
            lumi_flashes: Vec::new(),
            lumi_excuse_range: None,
            lumi_overlay: (None, None, None),
            held: Vec::new(),
            key_clock: 0.0,
            lesson: None,
            hands: None,
            presses: Vec::new(),
            consumed_notes: Default::default(),
            run_disturbed: false,
            activity: Default::default(),
            run_reported: false,
            hud: Hud::new(),
            modal: Modal::None,
            paused_before_modal: false,
            muted: false,
            mode: session.mode,
            hand_selection: crate::common::HandSelection::Both,
            has_both_hands: false,
            first_note,
            reached_first_note: false,
            hands_switched: false,
            counted_from: 0.0,
            title: String::new(),
            subtitle: String::new(),
            waited: 0.0,
        };
        scene.live_score = LiveScoreTracker::new().with_total_notes(scene.counted_total());
        scene.refresh_subtitle();
        scene
    }

    fn refresh_subtitle(&mut self) {
        let stem = crate::scoring::run_summary::song_title(&self.song.file.name);
        let (title, composer) = crate::song_library::models::split_title_composer(stem);
        self.title = title;
        let hands = self
            .has_both_hands
            .then(|| hands_label(self.hand_selection));
        self.subtitle = play_subtitle(composer.as_deref(), self.mode.label(), hands);
    }

    /// Play one rung of a lesson: only the active hand's track is scored and waited for;
    /// the other track is played by the game and drawn dimmed.
    pub fn new_lesson(song: Song, play: crate::scene::courses::LessonPlay) -> Self {
        Self::new_lesson_with_config(song, play, &Config::new())
    }

    pub(crate) fn new_lesson_with_config(
        song: Song,
        play: crate::scene::courses::LessonPlay,
        config: &Config,
    ) -> Self {
        let session = crate::common::SessionConfig::default();
        let mut scene = Self::with_config(song, &session, config);
        scene.speed_multiplier = logic::clamp_speed(play.speed);
        scene.wait_mode = play.learn_mode;
        scene.song.config.wait_mode = play.learn_mode;
        let focus = play.focus(&scene.song.file);
        scene.lesson = Some(LessonRun {
            play,
            focus,
            hits: Vec::new(),
        });
        scene.live_score = LiveScoreTracker::new().with_total_notes(scene.counted_total());
        scene
    }

    /// The hands chosen on the song's page: only their notes are scored and waited for, and
    /// the game plays the rest (the other hand and the accompaniment).
    pub fn set_hands(&mut self, selection: crate::common::HandSelection) {
        self.hands = crate::scene::courses::HandFocus::for_selection(selection, &self.song.hands);
        self.hand_selection = selection;
        self.has_both_hands = self.song.hands.has_both_hands();
        self.refresh_subtitle();
        self.live_score = LiveScoreTracker::new().with_total_notes(self.counted_total());
    }

    /// Is this note part of the run's figures: the player's, and due after the last hand switch?
    fn is_counted(&self, note: &midi_file::MidiNote) -> bool {
        note.start.as_secs_f32() >= self.counted_from
            && self.is_scored(note)
            && self.is_playable(note)
    }

    /// Can the player be asked for this note: on the on-screen keyboard, and not a drum or a
    /// channel that only plays. The rule `coach::recorder::expected_notes` uses.
    fn is_playable(&self, note: &midi_file::MidiNote) -> bool {
        note.channel != 9
            && self.keys.contains(&note.note)
            && self
                .song
                .config
                .tracks
                .iter()
                .find(|t| t.track_id == note.track_id)
                .and_then(|t| t.channels.iter().find(|c| c.channel == note.channel))
                .is_none_or(|c| c.interactive)
    }

    /// The notes wait mode holds the song for now.
    fn due_player_notes(&self) -> Vec<logic::DueNote> {
        self.waterfall.as_ref().map_or_else(Vec::new, |w| {
            w.get_due_notes_where(|n| self.is_scored(n) && self.is_playable(n))
        })
    }

    fn counted_total(&self) -> u32 {
        self.song
            .file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .filter(|n| self.is_counted(n))
            .count() as u32
    }

    /// The Hands control was used mid-song: the position and the pause stay, the score starts
    /// again for the new hand. `false` when nothing changes (a lesson, a song without both
    /// hands, the hand already chosen).
    fn switch_hands(&mut self, selection: crate::common::HandSelection) -> bool {
        if self.lesson.is_some() || !self.has_both_hands || selection == self.hand_selection {
            return false;
        }
        let switched = self.reached_first_note || self.playback_time >= self.first_note;
        if switched {
            self.hands_switched = true;
            self.run_disturbed = true;
            self.counted_from = self.playback_time.max(0.0);
        }
        self.set_hands(selection);
        // Wait mode holds the song just past a note's start: the notes it will now wait for
        // are still due.
        if switched && self.wait_mode {
            self.count_from_held_notes();
        }
        self.presses.clear();
        self.consumed_notes.clear();
        self.waiting_for_notes.clear();
        self.wait_satisfied.clear();
        self.lumi_flashes.clear();
        self.held.clear();
        self.feedback = Feedback::default();
        self.show_scored_tracks();
        self.apply_waterfall_focus();
        true
    }

    fn count_from_held_notes(&mut self) {
        let now = self.playback_time;
        let held = self
            .song
            .file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .filter(|n| self.is_scored(n) && self.is_playable(n))
            .filter(|n| n.start.as_secs_f32() <= now && now < n.end.as_secs_f32())
            .map(|n| n.start.as_secs_f32())
            .fold(self.counted_from, f32::min);
        self.counted_from = held;
        self.live_score = LiveScoreTracker::new().with_total_notes(self.counted_total());
    }

    /// A track the player hid on the song's page is drawn again once it holds their notes.
    fn show_scored_tracks(&mut self) {
        let scored: Vec<usize> = self
            .song
            .file
            .tracks
            .iter()
            .filter(|t| {
                t.notes
                    .iter()
                    .any(|n| self.song.hands.hand_of(n).is_some() && self.is_scored(n))
            })
            .map(|t| t.track_id)
            .collect();
        let mut tracks = self.song.config.tracks.to_vec();
        for track in &mut tracks {
            track.visible |= scored.contains(&track.track_id);
        }
        self.song.config.tracks = tracks.into();
    }

    /// Dim the notes the game alone is responsible for, and leave out the hidden tracks.
    /// Without a focus every note is the player's, whatever its channel.
    fn apply_waterfall_focus(&mut self) {
        let focus = self.focus().cloned();
        let hand_map = self.hand_map().clone();
        // Tracks the player turned off on the song's page are not drawn.
        let hidden: Vec<usize> = self
            .song
            .config
            .tracks
            .iter()
            .filter(|t| !t.visible)
            .map(|t| t.track_id)
            .collect();
        let Some(waterfall) = &mut self.waterfall else {
            return;
        };
        waterfall.set_dimmed_notes(Some(Box::new(move |n: &midi_file::MidiNote| {
            focus.as_ref().is_some_and(|f| !f.is_scored(n))
        })));
        waterfall.set_hidden_tracks(hidden);
        waterfall.set_hands(Some(Box::new(move |n: &midi_file::MidiNote| {
            hand_map.hand_of(n)
        })));
    }

    /// Who plays what: the lesson rung's hands, else the song's.
    fn hand_map(&self) -> &std::sync::Arc<midi_file::HandMap> {
        self.lesson
            .as_ref()
            .map_or(&self.song.hands, |l| &l.focus.hands)
    }

    /// Give the keyboard the hands of the notes due, which colour its keys.
    fn feed_key_hands(&mut self) {
        if let Some(waterfall) = &self.waterfall {
            let hands = waterfall.key_hands(KEY_HINT_SECS);
            self.piano_keyboard.set_key_hands(hands.into_iter());
        }
    }

    /// The note settings changed: names and colours follow at once.
    pub fn apply_note_style(&mut self, config: &Config) {
        self.note_style = NoteStyle::from_config(config);
        self.names_on = names_on(config);
        self.note_view = config.note_view();
        self.piano_keyboard
            .set_note_style(self.note_style, config.key_names());
        if let Some(waterfall) = &mut self.waterfall {
            waterfall.set_note_style(self.note_style);
            waterfall.set_note_labels(config.note_labels());
        }
    }

    /// The hand focus in force: the lesson rung's, else the one chosen for the song.
    fn focus(&self) -> Option<&crate::scene::courses::HandFocus> {
        self.lesson
            .as_ref()
            .map(|l| &l.focus)
            .or(self.hands.as_ref())
    }

    /// Does this note count (scored, waited for, lit)? Everything does without a focus.
    fn is_scored(&self, note: &midi_file::MidiNote) -> bool {
        self.focus().is_none_or(|f| f.is_scored(note))
    }

    /// Active waterfall notes the player is not playing (the game plays these).
    fn auto_hand_active_notes(&self, focus: &crate::scene::courses::HandFocus) -> Vec<(u8, u8)> {
        self.waterfall
            .as_ref()
            .map(|w| w.get_active_notes_where(|n| !focus.is_scored(n)))
            .unwrap_or_default()
    }

    /// The focus that limits what the game sounds: a lesson rung's own, else the chosen hand.
    /// With Both the game sounds every note, the player's included.
    fn game_focus(&self) -> Option<&crate::scene::courses::HandFocus> {
        match &self.lesson {
            Some(lesson) => Some(&lesson.focus),
            None => self
                .hands
                .as_ref()
                .filter(|f| f.active != crate::course::Hands::Both),
        }
    }

    /// Move the waterfall to the current time, then return the notes the game sounds there, so a
    /// loop or a restart never sounds the notes of the place just left.
    fn game_notes(&mut self) -> Vec<(u8, u8)> {
        if let Some(waterfall) = &mut self.waterfall {
            waterfall.update(self.playback_time);
        }
        match (self.game_focus(), &self.waterfall) {
            (Some(focus), _) => self.auto_hand_active_notes(focus),
            (None, Some(waterfall)) => waterfall.get_active_notes(),
            (None, None) => Vec::new(),
        }
    }

    /// Song time on the LUMI driver's clock: real seconds at the current speed.
    fn lumi_clock(&self) -> f32 {
        self.playback_time / crate::lumi_driver::clamp_speed(self.speed_multiplier)
    }

    /// The notes to light, from now to `ahead` song seconds, in the colours of `style`. With a
    /// focus only the player's notes are lit.
    fn player_notes(&self, ahead: f32, style: &NoteStyle) -> Vec<crate::lumi_driver::UpcomingNote> {
        self.waterfall
            .as_ref()
            .map(|w| {
                w.lumi_notes_where(self.playback_time, self.playback_time + ahead, style, |n| {
                    self.is_scored(n)
                })
            })
            .unwrap_or_default()
    }

    /// The keys wait mode is waiting for.
    fn waiting_keys(&self) -> Vec<u8> {
        self.waiting_for_notes.keys().copied().collect()
    }

    /// What light plug-ins are told: the sounding and waited-for notes, and the keys the player
    /// holds. Nothing upcoming, which would mislead on a one-colour keyboard.
    fn light_view(&self) -> crate::light_plugins::LightView {
        let now = self.playback_time;
        // By pitch, so a note sounding twice is one key; the last wins, as on screen.
        let mut waiting: [Option<(bool, [u8; 3])>; 128] = [None; 128];
        if let Some(waterfall) = &self.waterfall {
            for n in waterfall.notes().inner() {
                let start = n.start.as_secs_f32();
                if n.channel != 9
                    && start <= now
                    && now < start + n.duration.as_secs_f32()
                    && self.is_scored(n)
                {
                    waiting[usize::from(n.note)] =
                        Some(self.hand_and_colour(n.note, waterfall.hand_of(n)));
                }
            }
        }
        for key in self.waiting_keys() {
            waiting[usize::from(key)].get_or_insert_with(|| {
                let left = hand_or_split(None, key) == midi_file::Hand::Left;
                (left, [255, 255, 255])
            });
        }
        let waiting = (0..128u8)
            .zip(waiting)
            .filter_map(|(key, k)| k.map(|(left, colour)| (key, KeyState::Waiting, left, colour)));
        let held = self
            .held
            .iter()
            .filter(|h| h.shows(self.key_clock))
            .map(|h| (h.key, h.state, h.left, h.colour));
        crate::light_plugins::LightView(
            waiting
                .chain(held)
                .map(|(key, state, left, colour)| KeyEvent {
                    key,
                    state,
                    left,
                    colour,
                })
                .collect(),
        )
    }

    /// Whether a key is the left hand's, and that hand's colour for it.
    fn hand_and_colour(&self, pitch: u8, hand: Option<midi_file::Hand>) -> (bool, [u8; 3]) {
        (
            hand_or_split(hand, pitch) == midi_file::Hand::Left,
            self.note_style.look(pitch, hand).fill,
        )
    }

    /// Remember a press for the light plug-ins. `hand` is the matched note's, if any.
    fn hold_key(&mut self, key: u8, state: KeyState, hand: Option<midi_file::Hand>) {
        let hand = hand_or_split(hand, key);
        let (left, colour) = self.hand_and_colour(key, Some(hand));
        self.held.retain(|h| h.key != key);
        self.held.push(HeldKey {
            key,
            state,
            left,
            colour,
            min_until: self.key_clock + HELD_MIN_SECS,
            released: false,
            mouse: false,
        });
    }

    fn release_key(&mut self, key: u8) {
        for held in self.held.iter_mut().filter(|h| h.key == key) {
            held.released = true;
        }
    }

    fn tick_keys(&mut self, dt: f32) {
        self.key_clock += dt;
        let clock = self.key_clock;
        self.held.retain(|h| h.shows(clock));
    }

    /// Pausing forgets the keys, so none stays lit for a release that goes unnoticed.
    fn drop_keys_on_pause(&mut self, was_paused: bool) {
        if self.paused && !was_paused {
            self.held.clear();
        }
    }

    fn seek_to(&mut self, time: f32) {
        self.playback_time = time.clamp(0.0, self.song_length);
        self.held.clear();
    }

    /// Hand the driver this frame's song state and refresh the overlay.
    fn feed_lumi(&mut self, ctx: &mut Context) {
        self.lumi_excuse_range = if ctx.lumi_excuse {
            ctx.lumi.range()
        } else {
            None
        };
        self.lumi_overlay = (
            ctx.lumi.range(),
            ctx.lumi.pending_shift(),
            ctx.lumi.out_of_range_hint(),
        );
        let now = self.lumi_clock();
        self.lumi_flashes.retain(|f| f.2 > now);
        // Keyboards with a plug-in are fed whether or not there is a LUMI.
        if ctx.light_plugins.is_driving() {
            ctx.light_view = Some(self.light_view());
        }
        if !ctx.lumi.is_driving() {
            return;
        }
        // The driver works in real seconds: lead, windows and gaps are "at current speed".
        let speed = crate::lumi_driver::clamp_speed(self.speed_multiplier);
        let lead = ctx.lumi.lead();
        let window = lead.max(4.0);
        let settings = ctx.lumi.settings();
        let style = self.note_style.for_lumi(settings.song_colours);
        let rest = settings.soft_keys.then(|| style.rest_colours());
        let notes = self.player_notes(window * speed, &style);
        ctx.lumi_view = Some(crate::lumi_driver::SongView {
            now,
            lead,
            notes: crate::lumi_driver::notes_to_real_time(notes, speed),
            waiting: self.waiting_keys(),
            flashes: self.lumi_flashes.clone(),
            rest,
        });
    }

    /// Back from Settings: a run whose hands changed stays so, and counts from the same place.
    pub fn restore_hands_switched(&mut self, counted_from: Option<f32>) {
        self.hands_switched = counted_from.is_some();
        self.run_disturbed |= self.hands_switched;
        self.counted_from = counted_from.unwrap_or(0.0);
        self.live_score = LiveScoreTracker::new().with_total_notes(self.counted_total());
    }

    pub fn new_resumed(
        song: Song,
        resume_time: f32,
        session: &crate::common::SessionConfig,
    ) -> Self {
        let wait_mode = song.config.wait_mode;
        let mut scene = Self::new(song, session);
        scene.wait_mode = wait_mode;
        scene.song.config.wait_mode = wait_mode;
        scene.playback_time = resume_time;
        scene.run_disturbed = resume_time > 0.0;
        scene.paused = true; // Start paused, user can unpause when ready
        scene
    }

    /// Loop `start..end` (seconds) from the first note: the loop is on and playback begins at
    /// `start`. A section picked on the song's page comes in here.
    pub fn set_loop(&mut self, start: f32, end: f32) {
        self.looper_active = true;
        self.looper_start = start.max(0.0);
        self.looper_end = end.max(self.looper_start);
        self.playback_time = self.looper_start;
        self.run_disturbed = true;
    }

    fn initialize_waterfall(&mut self, ctx: &mut Context) {
        self.build_waterfall(&ctx.config);
    }

    fn build_waterfall(&mut self, config: &Config) {
        use crate::render::ply::waterfall::PlyWaterfallRenderer;
        use neothesia_core::waterfall::TrackChannelConfig;

        let mut waterfall = PlyWaterfallRenderer::new();
        let tracks: &[midi_file::MidiTrack] = &self.song.file.tracks;
        let hidden_tracks: Vec<usize> = Vec::new();
        let track_channel_configs: Vec<TrackChannelConfig> = Vec::new();

        let range = config.piano_range();
        let keyboard_range = piano_layout::KeyboardRange::new(range);
        let sizing = piano_layout::Sizing::new(40.0, 120.0);
        let layout = KeyboardLayout::from_range(sizing, keyboard_range);

        waterfall.initialize(
            tracks,
            &hidden_tracks,
            &track_channel_configs,
            config,
            &layout,
        );
        self.waterfall = Some(waterfall);
        self.apply_waterfall_focus();
        self.apply_note_style(config);
    }

    /// What the HUD needs to know this frame.
    fn hud_view(&self) -> HudView<'_> {
        let mut waiting: Vec<u8> = self.waiting_for_notes.keys().copied().collect();
        waiting.sort_unstable();
        HudView {
            paused: self.paused,
            playback_time: self.playback_time,
            song_length: self.song_length,
            lead_in: self.lead_in,
            speed: self.speed_multiplier,
            gain: self.runtime_gain,
            muted: self.muted,
            wait_mode: self.wait_mode,
            looper: self
                .looper_active
                .then_some((self.looper_start, self.looper_end)),
            locked: self.lesson.is_some(),
            title: &self.title,
            subtitle: self
                .lesson
                .as_ref()
                .map_or(self.subtitle.as_str(), |l| l.play.label.as_str()),
            mode_label: self.mode.label(),
            hands_label: self
                .has_both_hands
                .then(|| hands_label(self.hand_selection))
                .filter(|_| self.lesson.is_none()),
            hands: self.hands_control(),
            score: self.live_score.score(),
            streak: self.live_score.streak().current(),
            streak_scale: self.feedback.streak_scale(),
            accuracy: self.live_score.accuracy() as f32,
            measures: &self.song.file.measures,
            waiting_notes: waiting,
            modal: self.modal,
            fall_speed: self.fall_speed,
            keyboard_top: self.keyboard_top(),
            wait_chip_top: self.wait_chip_top(),
            map: Some(self.map_source()),
            note_style: self.note_style,
            names_on: self.names_on,
            note_view: self.note_view,
            views: NoteView::BUILT,
            window: self.window_secs(),
        }
    }

    /// What the note view draws from, once the song's notes are loaded.
    fn view_frame<'a>(&'a self, keys: &'a [KeySpan]) -> Option<ViewFrame<'a>> {
        let song = self.waterfall.as_ref().filter(|w| w.is_initialized())?;
        Some(ViewFrame {
            song,
            canvas: (vw(), vh()),
            keyboard: self.piano_keyboard.rect(),
            keys,
            bars: &self.bars,
            sheet: self.sheet.ready(),
            reduce_motion: reduce_motion(),
            range: match self.piano_keyboard.frame() {
                Some(KeyboardFrame::Upright { low, high, .. }) => Some((low, high)),
                _ => None,
            },
            large: note_view::is_large(crate::gfx::screen_height()),
            waiting: &[],
            wait_mode: self.wait_mode,
            wobble_secs: self.playback_time + self.waited,
        })
    }

    /// With a sheet view chosen, have the staff built for the hands and tracks in play, and
    /// take it in once it is. The building is done on a thread of its own.
    fn sync_sheet(&mut self) {
        if !note_view::needs_sheet(self.note_view) {
            return;
        }
        let hands = self.hand_map().clone();
        let hidden = self
            .song
            .config
            .tracks
            .iter()
            .filter(|t| !t.visible)
            .map(|t| t.track_id)
            .collect();
        self.sheet.request(&self.song.file, &hands, hidden);
        self.sheet.poll();
    }

    /// Put the keyboard where the note view wants it.
    fn place_keyboard(&mut self) {
        let frame = note_view::place_keys(
            self.note_view,
            self.waterfall.as_ref(),
            (vw(), vh()),
            crate::gfx::screen_height(),
            text_scale(),
        );
        self.piano_keyboard.set_frame(frame);
    }

    /// The seconds of the song the note view shows, behind and ahead.
    fn window_secs(&self) -> (f32, f32) {
        self.view_frame(&[])
            .map_or((0.0, 0.0), |f| note_view::window_secs(self.note_view, &f))
    }

    /// Another way to show the notes: the song, its pause and the score stay as they are.
    fn set_note_view(&mut self, config: &mut Config, view: NoteView) {
        config.set_note_view(view);
        self.note_view = view;
        self.place_keyboard();
        self.settings_dirty = true;
    }

    /// What the Hands control shows: the chosen hands, a lesson rung's in a lesson.
    fn hands_control(&self) -> Option<crate::common::HandSelection> {
        use crate::common::HandSelection;
        use crate::course::Hands;
        match &self.lesson {
            Some(l) => {
                let rung = match l.focus.active {
                    Hands::Left => HandSelection::Left,
                    Hands::Right => HandSelection::Right,
                    Hands::Both => HandSelection::Both,
                };
                l.focus.hands.has_both_hands().then_some(rung)
            }
            None => self.has_both_hands.then_some(self.hand_selection),
        }
    }

    /// The notes the timeline's map shows, with the hands in play.
    fn map_source(&self) -> MapSource<'_> {
        let focus = self.focus();
        MapSource {
            tracks: &self.song.file.tracks,
            hands: self.hand_map(),
            active: focus.map_or(crate::course::Hands::Both, |f| f.active),
        }
    }

    /// Where the HUD's lower parts end: at the top of the keyboard, or at its bottom when
    /// the keys leave the note map its place beside them.
    fn keyboard_top(&self) -> f32 {
        let keys = self.piano_keyboard.rect();
        let map = hud_layout(vw(), vh(), vh(), text_scale()).timeline_track;
        if self.piano_keyboard.frame().is_some() && keys.x >= map.right() {
            keys.bottom()
        } else {
            keys.y
        }
    }

    /// Where the Wait cue goes over tall keys.
    fn wait_chip_top(&self) -> Option<f32> {
        match self.piano_keyboard.frame() {
            Some(KeyboardFrame::Horizontal { .. }) => {
                tall_keys_chip_top(self.piano_keyboard.rect(), self.keyboard_top())
            }
            _ => None,
        }
    }

    /// Whether a press at this point goes to the keys.
    fn is_over_keyboard(&self, x: f32, y: f32) -> bool {
        let keys = self.piano_keyboard.rect();
        match self.piano_keyboard.frame() {
            Some(KeyboardFrame::Upright { .. }) => keys.contains(x, y),
            Some(KeyboardFrame::Horizontal { .. }) => y >= keys.y && x >= keys.x,
            None => y >= keys.y,
        }
    }

    /// The pointer on the keys for one frame. Returns the notes to sound, a velocity of 0
    /// letting one go. `reaches`: a new press may play a key.
    fn mouse_keys(&mut self, pos: Vec2, down: bool, reaches: bool) -> Vec<(u8, u8)> {
        let mut messages = Vec::new();
        // Only a press has to be on the keys: a drag or a release that leaves them still
        // lets go of them.
        if down && !self.mouse_was_pressed && reaches && self.is_over_keyboard(pos.x, pos.y) {
            let notes = self
                .piano_keyboard
                .handle_mouse_input(pos, MouseButton::Left, true);
            for note in notes.into_iter().flatten() {
                self.process_note_hit(note, 0.0);
                self.hold_with_mouse(note);
                messages.push((note, 100));
            }
        } else if !down && self.mouse_was_pressed {
            let notes = self
                .piano_keyboard
                .handle_mouse_input(pos, MouseButton::Left, false);
            messages.extend(notes.into_iter().flatten().map(|note| (note, 0)));
        } else if down && self.mouse_was_pressed {
            for note in self
                .piano_keyboard
                .handle_mouse_drag(pos)
                .into_iter()
                .flatten()
            {
                // A key slid onto is not judged.
                self.hold_key(note, KeyState::Pressed, None);
                self.hold_with_mouse(note);
                messages.push((note, 100));
            }
        }
        // The pointer let go of a key, or slid off it.
        for held in self.held.iter_mut().filter(|h| h.mouse) {
            held.released |= !down || !self.piano_keyboard.mouse_holds(held.key);
        }
        self.mouse_was_pressed = down;
        messages
    }

    fn hold_with_mouse(&mut self, key: u8) {
        for held in self.held.iter_mut().filter(|h| h.key == key) {
            held.mouse = true;
        }
    }

    /// NoteOff for every note the game is playing (never the keys the player holds).
    fn release_notes(
        active: &mut std::collections::HashSet<u8>,
        keyboard: &mut PianoKeyboardRenderer,
        ctx: &mut Context,
    ) {
        use midi_file::midly::{MidiMessage, num::u7};
        for note in logic::release_game_notes(active) {
            keyboard.handle_song_note(note, 0);
            ctx.output_manager.connection().midi_event(
                0u8.into(),
                MidiMessage::NoteOff {
                    key: u7::new(note),
                    vel: u7::new(0),
                },
            );
        }
    }

    /// The volume that is actually sent: zero while muted.
    fn apply_gain(&self, ctx: &mut Context) {
        ctx.output_manager
            .connection()
            .set_gain(logic::output_gain(self.muted, self.runtime_gain));
    }

    /// Begin the run again: same speed and mode, fresh score, back to the lead-in.
    fn restart(&mut self, ctx: &mut Context) {
        // What was played so far still counts for progression.
        self.report_early_exit(ctx);
        Self::release_notes(
            &mut self.active_waterfall_notes,
            &mut self.piano_keyboard,
            ctx,
        );
        self.reset_run();
    }

    /// The state of a run from its start.
    fn reset_run(&mut self) {
        self.playback_time = -self.lead_in;
        self.paused = false;
        self.modal = Modal::None;
        self.looper_active = false;
        self.counted_from = 0.0;
        self.waited = 0.0;
        self.live_score = LiveScoreTracker::new().with_total_notes(self.counted_total());
        self.presses.clear();
        self.consumed_notes.clear();
        if let Some(l) = &mut self.lesson {
            l.hits.clear();
        }
        self.run_disturbed = false;
        self.hands_switched = false;
        self.reached_first_note = false;
        self.run_reported = false;
        self.activity = Default::default();
        self.feedback = Feedback::default();
        self.waiting_for_notes.clear();
        self.wait_satisfied.clear();
        self.lumi_flashes.clear();
        self.held.clear();
        self.effects = EffectsManager::new();
    }

    /// Carry out what the player asked for. Returns an event when the scene is left.
    fn apply_action(&mut self, ctx: &mut Context, action: HudAction) -> Option<NeothesiaEvent> {
        let was_paused = self.paused;
        let event = self.apply_action_inner(ctx, action);
        self.drop_keys_on_pause(was_paused);
        // Fall speed is written once the popover is done (or the scene is left), not per frame.
        if self.settings_dirty && (self.modal != Modal::Settings || event.is_some()) {
            ctx.config.save();
            self.settings_dirty = false;
        }
        event
    }

    fn apply_action_inner(
        &mut self,
        ctx: &mut Context,
        action: HudAction,
    ) -> Option<NeothesiaEvent> {
        let locked = self.lesson.is_some();
        match action {
            HudAction::TogglePause => self.paused = !self.paused,
            HudAction::Resume => {
                self.modal = Modal::None;
                self.paused = false;
            }
            HudAction::Restart => self.restart(ctx),
            HudAction::Leave => {
                self.paused = true;
                self.save_resume_on_leave(ctx);
                return Some(if locked {
                    self.lesson_exit()
                } else {
                    NeothesiaEvent::Back
                });
            }
            HudAction::SpeedSteps(n) if !locked => {
                self.run_disturbed = true;
                self.speed_multiplier = logic::step_speed(self.speed_multiplier, n);
            }
            HudAction::SetGain(g) => {
                self.runtime_gain = logic::step_gain(g, 0);
                self.muted = false;
                self.apply_gain(ctx);
            }
            HudAction::SetFallSpeed(v) => {
                self.fall_speed = v;
                ctx.config.set_animation_speed(v);
                self.settings_dirty = true;
                if let Some(waterfall) = &mut self.waterfall {
                    waterfall.set_animation_speed(v);
                }
            }
            HudAction::SetNoteNames(naming) => {
                choose_note_names(&mut ctx.config, naming);
                self.settings_dirty = true;
                self.apply_note_style(&ctx.config);
            }
            HudAction::SetNoteColours(colours) => {
                ctx.config.set_note_colours(colours);
                self.settings_dirty = true;
                self.apply_note_style(&ctx.config);
            }
            HudAction::SetNoteView(view) => self.set_note_view(&mut ctx.config, view),
            HudAction::ToggleMute => {
                self.muted = !self.muted;
                self.apply_gain(ctx);
            }
            HudAction::ToggleWait if !locked => {
                self.run_disturbed = true;
                self.wait_mode = !self.wait_mode;
                self.song.config.wait_mode = self.wait_mode;
                if !self.wait_mode {
                    self.waiting_for_notes.clear();
                    self.wait_satisfied.clear();
                }
            }
            HudAction::ToggleLoop if !locked => {
                self.run_disturbed = true;
                self.looper_active = !self.looper_active;
                if self.looper_active {
                    let (start, end) = logic::default_loop(
                        &self.song.file.measures,
                        self.playback_time,
                        self.song_length,
                    );
                    self.looper_start = start;
                    self.looper_end = end;
                }
            }
            HudAction::SetLoop(start, end) if !locked => {
                self.run_disturbed = true;
                self.looper_start = start;
                self.looper_end = end;
            }
            HudAction::Seek(t) if !locked => {
                self.run_disturbed = true;
                self.reached_first_note |= self.playback_time >= self.first_note;
                self.seek_to(t);
                if let Some(waterfall) = &mut self.waterfall {
                    waterfall.update(self.playback_time);
                }
                Self::release_notes(
                    &mut self.active_waterfall_notes,
                    &mut self.piano_keyboard,
                    ctx,
                );
            }
            HudAction::SetHands(selection) => {
                if self.switch_hands(selection) {
                    // The song page, a restart and a return from Settings keep the choice.
                    ctx.session.hand_selection = selection;
                    Self::release_notes(
                        &mut self.active_waterfall_notes,
                        &mut self.piano_keyboard,
                        ctx,
                    );
                }
            }
            HudAction::SetModal(next) => match (self.modal, next) {
                (Modal::None, Modal::None) => {}
                (Modal::None, opened) => {
                    self.paused_before_modal = self.paused;
                    self.paused = true;
                    self.modal = opened;
                }
                (_, Modal::None) => {
                    self.paused = self.paused_before_modal;
                    self.modal = Modal::None;
                }
                (_, other) => self.modal = other,
            },
            HudAction::AllSettings if !locked => {
                self.paused = true;
                // Switching player or closing from Settings drops the in-memory position.
                self.save_resume_on_leave(ctx);
                ctx.resume_playback_time = Some(self.playback_time);
                ctx.resume_counted_from = self.hands_switched.then_some(self.counted_from);
                // Persist scene-local speed so new_resumed restores it (wait mode
                // travels in the song config clone below).
                ctx.session.speed = self.speed_multiplier;
                self.song.config.wait_mode = self.wait_mode;
                ctx.resume_song = Some(self.song.clone());
                return Some(NeothesiaEvent::ShowSettings);
            }
            // Locked in a lesson rung: speed, Wait, Loop, seeking and the Settings link.
            _ => {}
        }
        None
    }

    // ─── Top Bar Layout Constants ───

    fn speed_multiplier(&self) -> f32 {
        self.speed_multiplier
    }

    /// The not yet hit note this press matches (its index and distance in time).
    fn find_matching_note(
        &self,
        pressed_note: u8,
        time_offset_secs: f64,
    ) -> Option<(usize, std::time::Duration)> {
        let waterfall = self.waterfall.as_ref()?;

        // The offset is in real seconds; song time runs at the playback speed.
        let current_time_secs =
            self.playback_time + (time_offset_secs * self.speed_multiplier() as f64) as f32;
        let window = crate::coach::recorder::hit_window_song_secs(self.speed_multiplier());
        first_unhit_match(
            waterfall
                .notes()
                .inner()
                .iter()
                .enumerate()
                .filter_map(|(i, n)| {
                    // In a lesson only the active hand's notes can be hit.
                    let scored = self.is_scored(n);
                    scored.then_some((i, n.note, n.start.as_secs_f32()))
                }),
            pressed_note,
            current_time_secs,
            window,
            &self.consumed_notes,
        )
    }

    /// Reduce motion drops the screen shake.
    fn shake(&mut self, shake: ScreenShake) {
        if !reduce_motion() {
            self.effects.trigger_shake(shake);
        }
    }

    fn process_note_hit(&mut self, pressed_note: u8, time_offset_secs: f64) {
        logic::wait_note_hit(
            &mut self.waiting_for_notes,
            &mut self.wait_satisfied,
            pressed_note,
        );
        let t = self.playback_time + (time_offset_secs * self.speed_multiplier() as f64) as f32;
        self.presses.push((pressed_note, t));
        self.activity.note_on();
        if self.lesson.is_some() {
            if let Some(l) = &mut self.lesson {
                l.hits.push((pressed_note, t));
            }
        }

        // Plug-ins see right and wrong only for a press that is judged.
        let judged = !self.paused && self.counted_total() > 0;
        let intro = t < self.first_note
            - crate::coach::recorder::hit_window_song_secs(self.speed_multiplier());

        // Key lights flash for 150 ms of real time: green for a hit, red for a key that
        // matches no song note.
        let until = self.lumi_clock() + LUMI_FLASH_SECS;
        if let Some((idx, delta)) = self.find_matching_note(pressed_note, time_offset_secs) {
            self.consumed_notes.insert(idx);
            let quality = TimingQuality::from_delta(delta);
            let correct = quality != TimingQuality::Miss;
            self.lumi_flashes.push((pressed_note, correct, until));
            let state = match (judged, correct) {
                (false, _) => KeyState::Pressed,
                (true, true) => KeyState::Right,
                (true, false) => KeyState::Wrong,
            };
            let hand = self
                .waterfall
                .as_ref()
                .and_then(|w| w.hand_of(&w.notes().inner()[idx]));
            self.hold_key(pressed_note, state, hand);
            // A note from before the last hand switch, replayed after a seek, is not counted.
            let counted = self
                .waterfall
                .as_ref()
                .is_some_and(|w| self.is_counted(&w.notes().inner()[idx]));
            let milestone = counted
                .then(|| self.live_score.on_note_hit(quality).1)
                .flatten();
            if let Some(anchor) = self.piano_keyboard.key_anchor(pressed_note) {
                self.feedback.push_hit(quality, anchor);
            }

            match quality {
                TimingQuality::Miss => {
                    self.shake(ScreenShake::small());
                }
                _ => {}
            }

            if let Some(m) = milestone {
                match m {
                    StreakMilestone::Multiplier8x => {
                        self.effects.trigger_flash(ScreenFlash::gold(0.3));
                    }
                    StreakMilestone::OnFire => {
                        self.shake(ScreenShake::medium());
                        self.effects.trigger_flash(ScreenFlash::gold(0.5));
                    }
                    StreakMilestone::Legendary => {
                        self.shake(ScreenShake::large());
                        self.effects.trigger_flash(ScreenFlash::gold(0.8));
                    }
                    _ => {}
                }
            }
        } else {
            self.lumi_flashes.push((pressed_note, false, until));
            let state = if judged && !intro {
                KeyState::Wrong
            } else {
                KeyState::Pressed
            };
            self.hold_key(pressed_note, state, None);
        }
    }
}

impl PlyPlayingScene {
    fn update_inner(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        use midi_file::midly::{MidiMessage, num::u7};

        let dt = delta.as_secs_f32();
        self.tick_keys(dt);
        let (mouse_x, mouse_y) = vmouse();
        let mouse_down = is_mouse_button_down(MouseButton::Left);

        // Before the HUD reads `keyboard_top`: a window resize moves the keys this frame.
        self.piano_keyboard.update_window_size();
        self.sync_sheet();

        if self.waterfall.is_none() {
            self.initialize_waterfall(ctx);
            // A new scene starts unmuted at its own volume, whatever the last one left the
            // output at (a mute from the previous song, a corrupt config volume).
            self.apply_gain(ctx);
        }
        self.place_keyboard();

        // ── Keyboard shortcuts and HUD actions ──
        let mut hud = std::mem::take(&mut self.hud);
        // As the press found it: the actions below may close what it was aimed at.
        let modal_before = self.modal;
        let actions = hud.update(dt, &self.hud_view());
        self.hud = hud;
        for action in actions {
            if let Some(event) = self.apply_action(ctx, action) {
                return Some(event);
            }
        }

        // ── Playback advancement ──
        self.lumi_excuse_range = if ctx.lumi_excuse {
            ctx.lumi.range()
        } else {
            None
        };
        let excuse_range = self.lumi_excuse_range;
        let excused_range = move |n: u8| excuse_range.is_some_and(|(lo, hi)| n < lo || n > hi);
        // Notes that became out of range after a shift no longer block wait mode.
        self.waiting_for_notes.retain(|n, _| !excused_range(*n));
        if !self.paused && !self.hud.is_scrubbing() {
            let speed = self.speed_multiplier;

            // Wait mode: don't advance if we're waiting for notes
            let blocked_by_wait = if self.wait_mode {
                // Only the player's notes hold the song back.
                let due: Vec<logic::DueNote> = self
                    .due_player_notes()
                    .into_iter()
                    .filter(|(note, _)| !excused_range(*note))
                    .collect();
                logic::wait_blocked(&mut self.waiting_for_notes, &mut self.wait_satisfied, &due)
            } else {
                false
            };

            let effective_dt = song_step(dt, speed);
            if !blocked_by_wait {
                self.playback_time += effective_dt;
            } else {
                self.waited += effective_dt;
            }

            // Looper: wrap around
            let wrapped = wrap_loop(
                self.playback_time,
                self.looper_active,
                self.looper_start,
                self.looper_end,
            );
            if wrapped != self.playback_time {
                self.run_disturbed = true;
                self.playback_time = wrapped;
                self.held.clear();
            }
        }

        self.reached_first_note |= self.playback_time >= self.first_note;
        let active_notes = self.game_notes();
        self.feed_key_hands();
        if let Some(waterfall) = &self.waterfall {
            // Waterfall audio and learn mode
            if !self.paused && !self.hud.is_scrubbing() {
                let mut current_notes = std::collections::HashSet::new();

                // Trigger NoteOn for new active notes
                for (note, velocity) in &active_notes {
                    current_notes.insert(*note);
                    if !self.active_waterfall_notes.contains(note) {
                        self.piano_keyboard.handle_song_note(*note, *velocity);
                        let message = MidiMessage::NoteOn {
                            key: u7::new(*note),
                            vel: u7::new(*velocity),
                        };
                        ctx.output_manager
                            .connection()
                            .midi_event(0u8.into(), message);
                    }
                }

                for note in self.active_waterfall_notes.drain() {
                    if !current_notes.contains(&note) {
                        self.piano_keyboard.handle_song_note(note, 0);
                        let message = MidiMessage::NoteOff {
                            key: u7::new(note),
                            vel: u7::new(0),
                        };
                        ctx.output_manager
                            .connection()
                            .midi_event(0u8.into(), message);
                    }
                }

                self.active_waterfall_notes = current_notes;

                // Learn mode: highlight upcoming notes. Keys that fill up say it
                // themselves.
                let upcoming_notes = match self.note_view {
                    NoteView::KeysOnly => Vec::new(),
                    _ => waterfall.get_upcoming_notes(KEY_HINT_SECS),
                };
                for note in upcoming_notes {
                    self.piano_keyboard.highlight_key(note, true);
                }
            } else {
                // Paused or seeking: the notes the game was playing must not ring on.
                Self::release_notes(
                    &mut self.active_waterfall_notes,
                    &mut self.piano_keyboard,
                    ctx,
                );
            }
        }

        self.piano_keyboard
            .set_pressure_sensitive(ctx.config.velocity_enabled());
        self.piano_keyboard.update(dt);

        // ── Piano keyboard mouse input ──
        // A card or popover lies over the taller keyboards: its clicks are its own, also
        // the one that closes it.
        let reaches = press_reaches_keys(modal_before, self.modal, self.hud.took_press());
        for (note, velocity) in self.mouse_keys(Vec2::new(mouse_x, mouse_y), mouse_down, reaches) {
            let (key, vel) = (u7::new(note), u7::new(velocity));
            let message = if velocity > 0 {
                MidiMessage::NoteOn { key, vel }
            } else {
                MidiMessage::NoteOff { key, vel }
            };
            ctx.output_manager
                .play_player_note(ctx.config.touch(), 0, message);
        }

        self.effects.update(delta);
        self.feedback.update(dt);
        self.feedback
            .note_streak(self.live_score.streak().current());
        self.feed_lumi(ctx);

        if !self.paused && !self.looper_active && self.playback_time >= self.song_length {
            if logic::resume_action(
                self.lesson.is_some(),
                self.playback_time,
                self.song_length,
                true,
            ) == logic::ResumeAction::Clear
            {
                ctx.progress_clear_resume();
            }
            let run = self.save_run(ctx);
            if let Some(lesson) = &self.lesson {
                let all: Vec<midi_file::MidiNote> = self
                    .song
                    .file
                    .tracks
                    .iter()
                    .flat_map(|t| t.notes.iter().cloned())
                    .collect();
                let expected = crate::scene::courses::scored_notes(
                    &all,
                    &lesson.focus,
                    &ctx.config.piano_range(),
                );
                let accuracy = crate::scene::courses::rung_accuracy(
                    &expected,
                    &lesson.hits,
                    lesson.play.speed,
                );
                return Some(NeothesiaEvent::LessonRungDone { accuracy });
            }
            let mut score_data = self.create_score_data();
            if let Some(run) = &run {
                score_data.summary = crate::scoring::run_summary::RunSummary::from_run(
                    run,
                    self.song_length,
                    self.activity.active_secs(),
                    self.settings_label(&ctx.session),
                );
            }
            score_data.ranked = self.submit_ranked(ctx, run.as_ref(), &score_data);
            return Some(NeothesiaEvent::ShowScore {
                song: self.song.clone(),
                score_data,
            });
        }

        None
    }
}

impl PlyScene for PlyPlayingScene {
    fn layout(&self) -> SceneLayout {
        SceneLayout::Stage
    }

    fn update(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        // A long stall (window drag, debugger) is not play time.
        self.activity
            .tick(delta.as_secs_f32().min(0.5), self.paused);
        let event = self.update_inner(ctx, delta);
        if matches!(&event, Some(e) if !matches!(e, NeothesiaEvent::MidiInput { .. })) {
            self.report_early_exit(ctx);
        }
        event
    }

    fn handle_midi_event(&mut self, channel: u8, message: &midi_file::midly::MidiMessage) {
        self.handle_midi_event_at(channel, message, 0.0);
    }

    fn handle_midi_event_at(
        &mut self,
        _channel: u8,
        message: &midi_file::midly::MidiMessage,
        time_offset_secs: f64,
    ) {
        use midi_file::midly::MidiMessage;

        log::debug!("[SCENE-MIDI] PlayingScene got: {:?}", message);

        match message {
            MidiMessage::NoteOn { key, vel } => {
                let note = key.as_int();
                self.process_note_hit(note, time_offset_secs);
                self.piano_keyboard.handle_note_event(note, vel.as_int());
            }
            MidiMessage::NoteOff { key, .. } => {
                self.release_key(key.as_int());
                self.piano_keyboard.handle_note_event(key.as_int(), 0);
            }
            MidiMessage::ChannelAftertouch { vel } => {
                let pressure = vel.as_int() as f32 / 127.0;
                self.piano_keyboard.set_all_keys_pressure(pressure);
            }
            MidiMessage::Aftertouch { key, vel } => {
                let pressure = vel.as_int() as f32 / 127.0;
                self.piano_keyboard.set_key_pressure(key.as_int(), pressure);
            }
            _ => {}
        }
    }

    fn render(&mut self, _ctx: &mut Context) {
        self.draw(&self.hud_view());
    }
}

impl PlyPlayingScene {
    /// The song and the HUD over it, with the HUD showing `view`.
    fn draw(&self, view: &HudView) {
        clear_background(crate::ui::theme::c(crate::ui::theme::theme().bg));

        // A few pixels of shake on the song only; the HUD stays steady and so does the pointer.
        let (shake_x, shake_y) = self.effects.shake().offset();
        crate::gfx::set_shake(shake_x * 5.0, shake_y * 5.0);

        let keys = self.piano_keyboard.key_spans();
        let mut fills = None;
        if let Some(mut frame) = self.view_frame(&keys) {
            frame.waiting = &view.waiting_notes;
            note_view::render(self.note_view, &frame);
            fills = note_view::key_fills(self.note_view, &frame);
        }
        self.piano_keyboard.render_filled(fills.as_ref());
        let (range, shift, hint) = self.lumi_overlay;
        self.piano_keyboard.render_lumi_range(range, shift, hint);
        // Over the side scroll's notes a label needs a ground of its own.
        self.feedback.render(self.note_view == NoteView::SideScroll);

        // Milestone flash: a tint over the song.
        let (r, g, b, a) = self.effects.flash().color();
        if a > 0.0 {
            draw_rectangle(
                0.0,
                0.0,
                vw(),
                vh(),
                Color::new(r, g, b, flash_alpha(a, reduce_motion())),
            );
        }

        crate::gfx::set_shake(0.0, 0.0);
        self.hud.render(view);
    }
}

/// First note `(index, pitch, start secs)` of this pitch inside the hit window that was not
/// hit before: a repeated press on a note that already scored finds nothing.
fn first_unhit_match(
    notes: impl Iterator<Item = (usize, u8, f32)>,
    pressed: u8,
    now_secs: f32,
    window_secs: f32,
    consumed: &std::collections::HashSet<usize>,
) -> Option<(usize, std::time::Duration)> {
    for (i, pitch, start) in notes {
        if pitch != pressed || consumed.contains(&i) {
            continue;
        }
        let delta = (now_secs - start).abs();
        if delta <= window_secs {
            return Some((i, std::time::Duration::from_secs_f32(delta)));
        }
    }
    None
}

/// Where playback goes after `time`: back to `start` once it passes the end of an active loop.
fn wrap_loop(time: f32, active: bool, start: f32, end: f32) -> f32 {
    if active && time > end && end > start {
        start
    } else {
        time
    }
}

/// Opacity of the milestone tint; reduce motion keeps 40 % of it.
fn flash_alpha(a: f32, reduce: bool) -> f32 {
    if reduce { a * 0.3 * 0.4 } else { a * 0.3 }
}

#[cfg(test)]
mod press_tests {
    use super::*;

    #[test]
    fn the_press_that_closes_a_card_plays_no_key() {
        use Modal::{None as Clear, Pause, Settings, Volume};
        assert!(press_reaches_keys(Clear, Clear, false));
        // Resume, Restart, and a press outside a popover.
        for up in [Pause, Volume, Settings] {
            assert!(!press_reaches_keys(up, Clear, false), "{up:?}");
            assert!(!press_reaches_keys(Clear, up, false), "{up:?}");
        }
        assert!(!press_reaches_keys(Clear, Clear, true));
    }
}

#[cfg(test)]
mod loop_tests {
    use super::*;
    use crate::scene::song_details::data::tests::song;

    #[test]
    fn wrap_loop_returns_to_start_past_the_end() {
        assert_eq!(wrap_loop(6.1, true, 2.0, 6.0), 2.0);
        assert_eq!(wrap_loop(5.9, true, 2.0, 6.0), 5.9);
        assert_eq!(wrap_loop(6.1, false, 2.0, 6.0), 6.1);
        assert_eq!(
            wrap_loop(6.1, true, 2.0, 2.0),
            6.1,
            "an empty loop never wraps"
        );
    }

    #[test]
    fn set_loop_starts_playback_at_the_loop_and_it_wraps() {
        let mut scene = PlyPlayingScene::with_config(
            song(),
            &crate::common::SessionConfig::default(),
            &Config::for_tests(),
        );
        assert!(scene.playback_time < 0.0, "a normal start has a lead-in");
        scene.set_loop(2.0, 6.0);
        assert!(scene.looper_active);
        assert_eq!((scene.looper_start, scene.looper_end), (2.0, 6.0));
        assert_eq!(scene.playback_time, 2.0);
        scene.playback_time = 6.5;
        let t = wrap_loop(
            scene.playback_time,
            scene.looper_active,
            scene.looper_start,
            scene.looper_end,
        );
        assert_eq!(t, 2.0);
    }
}

#[cfg(test)]
mod test_support {
    use super::*;

    /// Two tracks: a right hand of three high notes and a left hand of two low ones.
    pub fn two_hand_song() -> Song {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 2, 0x01, 0xE0]);
        for pitches in [&[72u8, 74, 76][..], &[40, 43][..]] {
            let mut t: Vec<u8> = Vec::new();
            for p in pitches {
                t.extend([0, 0x90, *p, 80, 0x60, 0x80, *p, 0]);
            }
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        Song::new(midi_file::MidiFile::from_bytes("Hands", &bytes).unwrap())
    }

    /// One track of quarter notes, one after the other.
    pub fn one_track_song(pitches: &[u8]) -> Song {
        let mut t: Vec<u8> = Vec::new();
        for p in pitches {
            t.extend([0, 0x90, *p, 80, 0x60, 0x80, *p, 0]);
        }
        t.extend([0, 0xFF, 0x2F, 0]);
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xE0]);
        bytes.extend(b"MTrk");
        bytes.extend((t.len() as u32).to_be_bytes());
        bytes.extend(t);
        Song::new(midi_file::MidiFile::from_bytes("One track", &bytes).unwrap())
    }

    /// A right hand, a left hand and violins, one quarter note each, all at once.
    pub fn violin_song() -> Song {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 3, 0x01, 0xE0]);
        for (channel, program, pitch) in [(0u8, 0u8, 72u8), (1, 0, 40), (2, 40, 67)] {
            let mut t = vec![0, 0xC0 | channel, program];
            t.extend([0, 0x90 | channel, pitch, 80, 0x60, 0x80 | channel, pitch, 0]);
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        Song::new(midi_file::MidiFile::from_bytes("Violins", &bytes).unwrap())
    }
}

#[cfg(test)]
mod hands_tests {
    use super::test_support::{one_track_song, two_hand_song};
    use super::*;
    use crate::common::{HandSelection, SessionConfig};

    #[test]
    fn the_other_hands_notes_are_not_misses() {
        let song = two_hand_song();
        assert!(song.hands.has_both_hands());
        let mut scene = PlyPlayingScene::with_config(
            song.clone(),
            &SessionConfig::default(),
            &Config::for_tests(),
        );
        assert_eq!(
            scene.live_score.total_song_notes(),
            5,
            "both hands: every note counts"
        );

        scene.set_hands(HandSelection::Right);
        assert_eq!(
            scene.live_score.total_song_notes(),
            3,
            "only the right hand can be missed"
        );
        let notes: Vec<&midi_file::MidiNote> = song
            .file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .collect();
        assert!(
            notes
                .iter()
                .filter(|n| n.track_id == 0)
                .all(|n| scene.is_scored(n))
        );
        assert!(
            notes
                .iter()
                .filter(|n| n.track_id == 1)
                .all(|n| !scene.is_scored(n))
        );

        scene.set_hands(HandSelection::Left);
        assert_eq!(scene.live_score.total_song_notes(), 2);
        assert!(
            notes
                .iter()
                .filter(|n| n.track_id == 0)
                .all(|n| !scene.is_scored(n))
        );

        // Back to both hands, or a song without both hands: everything counts again.
        scene.set_hands(HandSelection::Both);
        assert_eq!(scene.live_score.total_song_notes(), 5);
        assert!(scene.focus().is_none());
        let mut scene = PlyPlayingScene::with_config(
            one_track_song(&[72, 74]),
            &SessionConfig::default(),
            &Config::for_tests(),
        );
        scene.set_hands(HandSelection::Right);
        assert_eq!(scene.live_score.total_song_notes(), 2);
        assert!(scene.focus().is_none());
    }

    #[test]
    fn the_recorded_run_expects_only_the_chosen_hand() {
        let song = two_hand_song();
        let mut scene = PlyPlayingScene::with_config(
            song.clone(),
            &SessionConfig::default(),
            &Config::for_tests(),
        );
        scene.set_hands(HandSelection::Right);
        let expected = crate::coach::recorder::expected_notes(
            &song.file.tracks,
            &song.config,
            &(21..=108),
            |n| scene.is_scored(n),
            &song.hands,
            0.0,
        );
        assert_eq!(expected.len(), 3);
    }
}

#[cfg(test)]
mod keyboard_range_tests {
    use super::test_support::one_track_song;
    use super::*;
    use crate::common::SessionConfig;

    /// A scene on a keyboard from C2 to C6, its waterfall built, at `time` seconds.
    fn small_keyboard(song: Song, time: f32) -> PlyPlayingScene {
        let mut config = Config::for_tests();
        config.set_piano_range_start(36);
        config.set_piano_range_end(84);
        let mut scene = PlyPlayingScene::with_config(song, &SessionConfig::default(), &config);
        scene.build_waterfall(&config);
        scene.playback_time = time;
        scene.waterfall.as_mut().unwrap().update(time);
        scene
    }

    #[test]
    fn a_note_off_the_keyboard_is_neither_waited_for_nor_counted() {
        let mut scene = small_keyboard(one_track_song(&[100, 72]), 0.05);
        assert!(scene.due_player_notes().is_empty());
        assert_eq!(scene.live_score.total_song_notes(), 1);
        assert_eq!(
            scene.run_expected(&scene.keys.clone(), 0.0).len() as u32,
            scene.counted_total()
        );
        // A wider keyboard of the player's own can still press it, but it scores nothing.
        scene.process_note_hit(100, 0.0);
        assert_eq!(scene.hud_view().score, 0);
    }

    #[test]
    fn a_note_on_the_keyboard_is_waited_for() {
        let scene = small_keyboard(one_track_song(&[72, 100]), 0.05);
        let due: Vec<u8> = scene.due_player_notes().iter().map(|d| d.0).collect();
        assert_eq!(due, [72]);
    }

    #[test]
    fn a_stalled_frame_moves_the_song_a_tenth_of_a_second() {
        assert_eq!(song_step(0.016, 1.0), 0.016);
        assert_eq!(song_step(5.0, 1.0), 0.1);
        assert_eq!(song_step(5.0, 0.5), 0.05);
    }
}

#[cfg(test)]
mod accompaniment_tests {
    use super::test_support::{one_track_song, violin_song};
    use super::*;
    use crate::common::{HandSelection, SessionConfig};

    /// The scene as the first frame builds it, at `time` seconds, with `selection` chosen.
    fn scene_at(song: Song, selection: HandSelection, time: f32) -> PlyPlayingScene {
        let config = Config::for_tests();
        let mut scene = PlyPlayingScene::with_config(song, &SessionConfig::default(), &config);
        scene.set_hands(selection);
        scene.build_waterfall(&config);
        scene.playback_time = time;
        scene.waterfall.as_mut().unwrap().update(time);
        scene
    }

    /// The pitches the song waits for, and those the game plays.
    fn waits_and_plays(scene: &mut PlyPlayingScene) -> (Vec<u8>, Vec<u8>) {
        let mut plays: Vec<u8> = scene.game_notes().iter().map(|n| n.0).collect();
        let waterfall = scene.waterfall.as_ref().unwrap();
        let mut waits: Vec<u8> = waterfall
            .get_due_notes_where(|n| scene.is_scored(n))
            .iter()
            .map(|d| d.0)
            .collect();
        waits.sort_unstable();
        plays.sort_unstable();
        (waits, plays)
    }

    #[test]
    fn one_hand_of_a_one_track_song_is_scored_waited_for_and_the_rest_played() {
        // Right and left alternate: 76, 40, 79, 43.
        let song = one_track_song(&[76, 40, 79, 43]);
        assert!(song.hands.has_both_hands());
        let mut scene = scene_at(song.clone(), HandSelection::Right, 0.05);
        assert_eq!(scene.live_score.total_song_notes(), 2);
        assert_eq!(waits_and_plays(&mut scene), (vec![76], vec![]));
        let second = song.file.tracks[0].notes[1].start.as_secs_f32() + 0.01;
        let mut scene = scene_at(song, HandSelection::Right, second);
        assert_eq!(waits_and_plays(&mut scene), (vec![], vec![40]));
    }

    #[test]
    fn both_hands_leave_the_violins_to_the_game() {
        let mut scene = scene_at(violin_song(), HandSelection::Both, 0.05);
        assert_eq!(scene.live_score.total_song_notes(), 2);
        assert_eq!(
            waits_and_plays(&mut scene),
            (vec![40, 72], vec![40, 67, 72])
        );
        assert_eq!(scene.hud_view().hands_label, Some("Both hands"));
        let mut scene = scene_at(violin_song(), HandSelection::Left, 0.05);
        assert_eq!(waits_and_plays(&mut scene), (vec![40], vec![67, 72]));
    }

    #[test]
    fn with_both_hands_the_game_sounds_every_note() {
        // With accompaniment and without: the player's notes are sounded too.
        let mut scene = scene_at(violin_song(), HandSelection::Both, 0.05);
        assert_eq!(waits_and_plays(&mut scene).1, vec![40, 67, 72]);
        let mut scene = scene_at(one_track_song(&[76, 40]), HandSelection::Both, 0.05);
        assert_eq!(waits_and_plays(&mut scene), (vec![76], vec![76]));
    }

    #[test]
    fn a_jump_back_does_not_sound_the_place_just_left() {
        let song = one_track_song(&[76, 40, 79, 43]);
        let last = song.file.tracks[0].notes[3].start.as_secs_f32() + 0.01;
        let mut scene = scene_at(song, HandSelection::Both, last);
        assert_eq!(scene.game_notes(), [(43, 80)]);
        // A loop wrap or a restart moves the time before the waterfall has followed.
        scene.playback_time = 0.05;
        assert_eq!(scene.game_notes(), [(76, 80)]);
        scene.playback_time = -3.0;
        assert!(scene.game_notes().is_empty());
    }

    #[test]
    fn a_lesson_rung_keeps_its_own_rule_for_sound() {
        let play = crate::scene::courses::LessonPlay {
            active: crate::course::Hands::Both,
            rh_track: 0,
            lh_track: 1,
            learn_mode: true,
            speed: 1.0,
            label: String::new(),
            song_key: "lesson:test/both".to_string(),
            time_offset: 0.0,
        };
        let config = Config::for_tests();
        let mut scene = PlyPlayingScene::new_lesson_with_config(violin_song(), play, &config);
        scene.build_waterfall(&config);
        scene.playback_time = 0.05;
        assert_eq!(scene.game_notes(), [(67, 80)], "only the other track");
    }
}

#[cfg(test)]
mod switch_tests {
    use super::test_support::{one_track_song, two_hand_song, violin_song};
    use super::*;
    use crate::common::{HandSelection, SessionConfig};

    /// A scene with its waterfall and both hands, at `time` seconds.
    fn scene_at(time: f32) -> PlyPlayingScene {
        let config = Config::for_tests();
        let mut scene =
            PlyPlayingScene::with_config(two_hand_song(), &SessionConfig::default(), &config);
        scene.set_hands(HandSelection::Both);
        scene.build_waterfall(&config);
        scene.playback_time = time;
        scene.game_notes();
        scene
    }

    /// The pitches the song waits for, and those the game plays.
    fn waits_and_plays(scene: &mut PlyPlayingScene) -> (Vec<u8>, Vec<u8>) {
        let mut plays: Vec<u8> = scene.game_notes().iter().map(|n| n.0).collect();
        let mut waits: Vec<u8> = scene
            .waterfall
            .as_ref()
            .unwrap()
            .get_due_notes_where(|n| scene.is_scored(n))
            .iter()
            .map(|d| d.0)
            .collect();
        waits.sort_unstable();
        plays.sort_unstable();
        (waits, plays)
    }

    #[test]
    fn switching_mid_song_hands_the_other_hand_to_the_game_and_back() {
        let mut scene = scene_at(0.05);
        scene.paused = true;
        scene.waiting_for_notes.insert(40, 0);
        assert_eq!(waits_and_plays(&mut scene), (vec![40, 72], vec![40, 72]));

        assert!(scene.switch_hands(HandSelection::Right));
        assert!(scene.paused && scene.playback_time == 0.05, "kept");
        assert!(scene.waiting_for_notes.is_empty());
        assert_eq!(waits_and_plays(&mut scene), (vec![72], vec![40]));
        // At 0.05 s the first note of each hand is past: only the later ones count.
        assert_eq!(scene.live_score.total_song_notes(), 2);
        assert_eq!(scene.live_score.score(), 0);
        assert_eq!(scene.hud_view().hands, Some(HandSelection::Right));
        assert_eq!(scene.hud_view().subtitle, "Practice \u{b7} Right hand");
        assert!(!scene.map_source().plays(midi_file::Hand::Left));

        assert!(scene.switch_hands(HandSelection::Both));
        assert_eq!(waits_and_plays(&mut scene), (vec![40, 72], vec![40, 72]));
        assert_eq!(scene.live_score.total_song_notes(), 3);
        assert!(!scene.switch_hands(HandSelection::Both), "already chosen");
    }

    #[test]
    fn after_a_switch_only_the_notes_due_since_are_measured() {
        let times = |scene: &PlyPlayingScene| -> Vec<u8> {
            let mut p: Vec<u8> = scene
                .run_expected(&(21..=108), 0.0)
                .iter()
                .map(|n| n.1)
                .collect();
            p.sort_unstable();
            p
        };
        let mut scene = scene_at(0.15);
        assert_eq!(times(&scene), vec![40, 43, 72, 74, 76]);
        assert!(scene.switch_hands(HandSelection::Right));
        assert_eq!(times(&scene), vec![76]);
        assert_eq!(scene.live_score.total_song_notes(), 1);

        // A note from before the switch, played after a seek back, does not count.
        scene.playback_time = 0.0;
        scene.process_note_hit(72, 0.0);
        assert_eq!(scene.consumed_notes.len(), 1);
        assert_eq!(scene.create_score_data().correct_notes, 0);
        scene.playback_time = 0.2;
        scene.process_note_hit(76, 0.0);
        let score = scene.create_score_data();
        assert_eq!((score.correct_notes, score.total_notes), (1, 1));
        assert_eq!(score.accuracy, 100.0);

        // A visit to Settings keeps the starting point, a restart clears it.
        let mut back = scene_at(0.15);
        back.set_hands(HandSelection::Right);
        back.restore_hands_switched(Some(0.15));
        assert!(back.hands_switched && back.run_disturbed);
        assert_eq!(times(&back), vec![76]);
        assert_eq!(back.live_score.total_song_notes(), 1);
        back.reset_run();
        assert_eq!(times(&back), vec![72, 74, 76]);
        assert_eq!(back.live_score.total_song_notes(), 3);
    }

    #[test]
    fn in_wait_mode_the_notes_being_waited_for_still_count() {
        let mut scene = scene_at(0.15);
        scene.wait_mode = true;
        // 74 began at 0.1 s and the song is holding on it.
        assert!(scene.switch_hands(HandSelection::Right));
        assert_eq!(scene.live_score.total_song_notes(), 2);
    }

    #[test]
    fn with_both_hands_the_waterfall_dims_only_what_the_game_plays() {
        let bright = |scene: &PlyPlayingScene, note: &midi_file::MidiNote| {
            scene.waterfall.as_ref().unwrap().is_bright(note)
        };
        // Both hands, no accompaniment: the left hand's channel does not dim it.
        let config = Config::for_tests();
        let mut scene =
            PlyPlayingScene::with_config(two_hand_song(), &SessionConfig::default(), &config);
        scene.set_hands(HandSelection::Both);
        scene.build_waterfall(&config);
        assert!(scene.focus().is_none());
        let mut note = scene.song.file.tracks[1].notes[0].clone();
        note.channel = 1;
        assert!(bright(&scene, &note));

        // With accompaniment, only its notes are dimmed; one hand also dims the other.
        let mut scene =
            PlyPlayingScene::with_config(violin_song(), &SessionConfig::default(), &config);
        scene.set_hands(HandSelection::Both);
        scene.build_waterfall(&config);
        let notes: Vec<midi_file::MidiNote> = scene
            .song
            .file
            .tracks
            .iter()
            .map(|t| t.notes[0].clone())
            .collect();
        let seen =
            |scene: &PlyPlayingScene| notes.iter().map(|n| bright(scene, n)).collect::<Vec<_>>();
        assert_eq!(seen(&scene), vec![true, true, false]);
        assert!(scene.switch_hands(HandSelection::Right));
        assert_eq!(seen(&scene), vec![true, false, false]);
    }

    #[test]
    fn hands_and_key_colours_follow_the_track_roles_and_a_switch() {
        use midi_file::{Hand, HandMap, TrackRole::*};
        let config = Config::for_tests();
        let mut song = violin_song();
        // The song page's choice: the hands swapped.
        song.hands = std::sync::Arc::new(HandMap::with_roles(&song.file, &[Left, Right, Auto]));
        let mut scene = PlyPlayingScene::with_config(song, &SessionConfig::default(), &config);
        scene.set_hands(HandSelection::Both);
        scene.build_waterfall(&config);
        scene.waterfall.as_mut().unwrap().update(0.0);

        let seen = |scene: &PlyPlayingScene| {
            let waterfall = scene.waterfall.as_ref().unwrap();
            let of_tracks: Vec<Option<Hand>> = scene
                .song
                .file
                .tracks
                .iter()
                .map(|t| waterfall.hand_of(&t.notes[0]))
                .collect();
            (of_tracks, waterfall.key_hands(100.0))
        };
        let (of_tracks, keys) = seen(&scene);
        assert_eq!(of_tracks, vec![Some(Hand::Left), Some(Hand::Right), None]);
        for track in scene.song.file.tracks.iter() {
            let hand = scene.song.hands.hand_of(&track.notes[0]);
            assert!(keys.contains(&(track.notes[0].note, hand)));
        }

        // A switch changes what is played, never whose note it is.
        assert!(scene.switch_hands(HandSelection::Right));
        assert_eq!(seen(&scene), (of_tracks, keys));
    }

    #[test]
    fn a_switch_before_the_first_note_leaves_the_run_clean() {
        let mut scene = scene_at(-1.0);
        assert!(scene.switch_hands(HandSelection::Left));
        assert!(!scene.hands_switched && !scene.run_disturbed);
        assert_eq!(scene.switched_verdict(), None);
        assert!(!scene.create_score_data().hands_switched);
    }

    #[test]
    fn only_a_changed_map_that_leaves_notes_out_is_not_ranked() {
        use crate::community::ranked::NotRanked;
        use midi_file::{HandMap, TrackRole::*};
        let verdict = |mut song: Song, roles: &[midi_file::TrackRole]| {
            song.hands = std::sync::Arc::new(HandMap::with_roles(&song.file, roles));
            PlyPlayingScene::with_config(song, &SessionConfig::default(), &Config::for_tests())
                .switched_verdict()
        };
        assert_eq!(two_hand_song().hands.roles(), [Right, Left]);
        assert_eq!(violin_song().hands.roles(), [Right, Left, Auto]);

        // As detected.
        assert_eq!(verdict(two_hand_song(), &[Right, Left]), None);
        // Another hand for a track, or both, or one more track: every note is still played.
        assert_eq!(verdict(two_hand_song(), &[Left, Right]), None);
        assert_eq!(verdict(two_hand_song(), &[Right, Right]), None);
        assert_eq!(verdict(two_hand_song(), &[Both, Left]), None);
        assert_eq!(verdict(violin_song(), &[Right, Left, Right]), None);
        // A track given to the game, even with another one taken instead.
        let changed = Some(NotRanked::TracksChanged);
        assert_eq!(verdict(two_hand_song(), &[Right, Auto]), changed);
        assert_eq!(verdict(violin_song(), &[Right, Auto, Left]), changed);
    }

    #[test]
    fn a_run_with_a_switch_is_not_ranked_kept_or_a_best() {
        use crate::community::ranked::NotRanked;
        use crate::song_library::database::SqliteSongRepository;
        let dir = tempfile::tempdir().unwrap();
        let db = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let run = crate::coach::recorder::build_run("song", 1.0, false, &[], &[]);
        let session = SessionConfig::default();

        let mut scene = scene_at(0.05);
        assert!(scene.switch_hands(HandSelection::Right));
        // Going back to both hands does not clean the run, nor does a later seek.
        assert!(scene.switch_hands(HandSelection::Both));
        assert!(scene.hands_switched && scene.run_disturbed);
        assert_eq!(scene.switched_verdict(), Some(NotRanked::HandsChanged));
        assert!(scene.create_score_data().hands_switched);
        scene.keep_run(&db, &run, &session);
        assert!(db.recent_runs("song", 10).unwrap().is_empty());

        // The first note was due once, even if the song was sent back before it.
        let mut again = scene_at(0.05);
        again.reached_first_note = true;
        again.playback_time = -3.0;
        assert!(again.switch_hands(HandSelection::Right));
        assert!(again.hands_switched);

        // Restart gives a clean run.
        again.reset_run();
        assert!(!again.hands_switched && !again.run_disturbed && !again.reached_first_note);
        assert_eq!(again.switched_verdict(), None);
        assert_eq!(again.hud_view().hands, Some(HandSelection::Right));

        // A clean run is kept.
        scene_at(0.05).keep_run(&db, &run, &session);
        assert_eq!(db.recent_runs("song", 10).unwrap().len(), 1);
    }

    #[test]
    fn a_track_hidden_on_the_song_page_shows_once_it_is_played() {
        let mut scene = scene_at(0.05);
        let mut tracks = scene.song.config.tracks.to_vec();
        tracks[1].visible = false;
        scene.song.config.tracks = tracks.into();
        scene.switch_hands(HandSelection::Right);
        assert!(!scene.song.config.tracks[1].visible);
        scene.switch_hands(HandSelection::Left);
        assert!(scene.song.config.tracks[1].visible);
    }

    #[test]
    fn no_control_for_one_hand_and_none_to_use_in_a_lesson() {
        let config = Config::for_tests();
        let mut scene = PlyPlayingScene::with_config(
            one_track_song(&[72, 74]),
            &SessionConfig::default(),
            &config,
        );
        scene.set_hands(HandSelection::Both);
        assert_eq!(scene.hud_view().hands, None);
        assert!(!scene.switch_hands(HandSelection::Right));

        let play = crate::scene::courses::LessonPlay {
            active: crate::course::Hands::Right,
            rh_track: 0,
            lh_track: 1,
            learn_mode: true,
            speed: 0.7,
            label: String::new(),
            song_key: "lesson:test/one".to_string(),
            time_offset: 0.0,
        };
        let mut scene = PlyPlayingScene::new_lesson_with_config(two_hand_song(), play, &config);
        let hud = scene.hud_view();
        assert!(hud.locked);
        assert_eq!(hud.hands, Some(HandSelection::Right), "shown, locked");
        assert!(!scene.switch_hands(HandSelection::Left));
        assert!(!scene.hands_switched);
    }
}

#[cfg(test)]
mod hit_once_tests {
    use super::first_unhit_match;
    use std::collections::HashSet;

    #[test]
    fn repeated_presses_on_one_note_score_once() {
        let notes = [(0usize, 60u8, 1.0f32), (1, 62, 5.0)];
        let mut consumed = HashSet::new();
        let mut scored = 0;
        for k in 0..20 {
            let now = 1.0 + k as f32 * 0.001;
            if let Some((i, _)) = first_unhit_match(notes.iter().copied(), 60, now, 0.2, &consumed)
            {
                consumed.insert(i);
                scored += 1;
            }
        }
        assert_eq!(scored, 1);
    }
}

#[cfg(test)]
mod behaviour_tests {
    use super::test_support::{one_track_song, two_hand_song};
    use super::*;
    use crate::common::{HandSelection, SessionConfig};
    use crate::render::ply::waterfall::PlyWaterfallRenderer;

    fn scene(session: &SessionConfig) -> PlyPlayingScene {
        PlyPlayingScene::with_config(two_hand_song(), session, &Config::for_tests())
    }

    #[test]
    fn the_lumi_lights_take_the_colours_of_its_choice() {
        use neothesia_core::config::LumiSongColours;
        let mut scene = scene_with_notes();
        let waterfall = scene.waterfall.as_mut().unwrap();
        waterfall.set_hands(Some(Box::new(|n: &midi_file::MidiNote| {
            Some(if n.note < 60 {
                midi_file::Hand::Left
            } else {
                midi_file::Hand::Right
            })
        })));
        let waterfall = scene.waterfall.as_ref().unwrap();
        let colours = |choice| -> Vec<(u8, [u8; 3])> {
            let style = scene.note_style.for_lumi(choice);
            waterfall
                .lumi_notes_where(0.0, 100.0, &style, |_| true)
                .iter()
                .map(|n| (n.note, n.colour))
                .collect()
        };
        let expected = |choice| -> Vec<(u8, [u8; 3])> {
            let style = scene.note_style.for_lumi(choice);
            waterfall
                .notes()
                .inner()
                .iter()
                .map(|n| (n.note, style.look(n.note, waterfall.hand_of(n)).fill))
                .collect()
        };
        for choice in [
            LumiSongColours::SameAsScreen,
            LumiSongColours::ByHand,
            LumiSongColours::PerNote,
        ] {
            assert_eq!(colours(choice), expected(choice), "{choice:?}");
        }
        assert_eq!(
            colours(LumiSongColours::SameAsScreen),
            colours(LumiSongColours::ByHand),
            "the screen colours by hand by default"
        );
        assert_ne!(
            colours(LumiSongColours::ByHand),
            colours(LumiSongColours::PerNote)
        );
        // The left hand's notes (on the second track) are at full colour.
        let left = scene.note_style.look(40, Some(midi_file::Hand::Left)).fill;
        assert!(colours(LumiSongColours::ByHand).contains(&(40, left)));
    }

    /// The keys a plug-in's view shows as `state`.
    fn shown(scene: &PlyPlayingScene, state: KeyState) -> Vec<u8> {
        let mut keys: Vec<u8> = scene
            .light_view()
            .0
            .iter()
            .filter(|e| e.state == state)
            .map(|e| e.key)
            .collect();
        keys.sort();
        keys
    }

    #[test]
    fn plug_ins_get_the_sounding_and_waited_for_notes_as_waiting() {
        let mut scene = scene_with_notes();
        let notes: Vec<midi_file::MidiNote> = scene
            .song
            .file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter().cloned())
            .collect();
        let first = notes.iter().map(|n| n.start).min().unwrap().as_secs_f32();
        let sounding = |at: f32, keep: &dyn Fn(&midi_file::MidiNote) -> bool| {
            let mut keys: Vec<u8> = notes
                .iter()
                .filter(|n| n.start.as_secs_f32() <= at && at < n.end.as_secs_f32() && keep(n))
                .map(|n| n.note)
                .collect();
            keys.sort();
            keys.dedup();
            keys
        };
        scene.playback_time = first - 0.1;
        assert!(scene.light_view().0.is_empty(), "nothing upcoming is shown");
        for at in [first, first + 0.01] {
            scene.playback_time = at;
            assert!(!sounding(at, &|_| true).is_empty());
            assert_eq!(shown(&scene, KeyState::Waiting), sounding(at, &|_| true));
        }
        // The hand and its colour are those on screen.
        let waterfall = scene.waterfall.as_ref().unwrap();
        let note = &waterfall.notes().inner()[0];
        let view = scene.light_view();
        let event = view.0.iter().find(|e| e.key == note.note).unwrap();
        let hand = waterfall.hand_of(note);
        assert_eq!(event.colour, scene.note_style.look(note.note, hand).fill);
        assert_eq!(
            event.left,
            hand_or_split(hand, note.note) == midi_file::Hand::Left
        );
        scene.playback_time = -1.0;
        scene.waiting_for_notes.insert(61, 1);
        assert_eq!(shown(&scene, KeyState::Waiting), [61]);
        scene.waiting_for_notes.clear();

        scene.set_hands(crate::common::HandSelection::Right);
        for n in &notes {
            scene.playback_time = n.start.as_secs_f32() + 0.001;
            let at = scene.playback_time;
            assert_eq!(
                shown(&scene, KeyState::Waiting),
                sounding(at, &|n| scene.is_scored(n))
            );
        }
    }

    fn note_on(scene: &mut PlyPlayingScene, key: u8, down: bool) {
        use midi_file::midly::MidiMessage;
        let (key, vel) = (key.into(), 80.into());
        let message = if down {
            MidiMessage::NoteOn { key, vel }
        } else {
            MidiMessage::NoteOff { key, vel }
        };
        scene.handle_midi_event(0, &message);
    }

    #[test]
    fn a_hit_is_right_and_a_wrong_key_wrong_until_released() {
        let mut scene = scene_with_notes();
        let (pitch, start) = first_note(&scene);
        scene.playback_time = start;
        note_on(&mut scene, pitch, true);
        note_on(&mut scene, 1, true);
        assert_eq!(shown(&scene, KeyState::Right), [pitch]);
        assert_eq!(shown(&scene, KeyState::Wrong), [1]);
        // The note still sounds, so it is also still waiting.
        assert!(shown(&scene, KeyState::Waiting).contains(&pitch));
        let view = scene.light_view();
        assert!(view.0.iter().find(|e| e.key == 1).unwrap().left);

        // Held keys stay, however long.
        scene.tick_keys(5.0);
        assert_eq!(shown(&scene, KeyState::Wrong), [1]);
        note_on(&mut scene, 1, false);
        assert!(shown(&scene, KeyState::Wrong).is_empty());
        assert_eq!(shown(&scene, KeyState::Right), [pitch]);
    }

    #[test]
    fn a_short_press_stays_lit_for_a_moment() {
        let mut scene = scene_with_notes();
        scene.playback_time = first_note(&scene).1;
        note_on(&mut scene, 1, true);
        note_on(&mut scene, 1, false);
        scene.tick_keys(0.1);
        assert_eq!(shown(&scene, KeyState::Wrong), [1]);
        scene.tick_keys(0.1);
        assert!(shown(&scene, KeyState::Wrong).is_empty());
    }

    #[test]
    fn a_press_that_is_not_judged_is_only_pressed() {
        let mut scene = scene_with_notes();
        let (pitch, start) = first_note(&scene);
        // In the intro.
        scene.playback_time = -2.0;
        note_on(&mut scene, 1, true);
        assert_eq!(shown(&scene, KeyState::Pressed), [1]);
        // Paused, even on a note of the song.
        scene.playback_time = start;
        scene.paused = true;
        note_on(&mut scene, pitch, true);
        assert_eq!(shown(&scene, KeyState::Pressed), [1, pitch]);
        assert!(shown(&scene, KeyState::Right).is_empty());
    }

    #[test]
    fn seeking_pausing_and_restarting_forget_the_held_keys() {
        let mut scene = scene_with_notes();
        scene.playback_time = first_note(&scene).1;
        for forget in [
            (|s| s.seek_to(0.5)) as fn(&mut PlyPlayingScene),
            |s| {
                s.paused = true;
                s.drop_keys_on_pause(false);
            },
            |s| s.reset_run(),
        ] {
            note_on(&mut scene, 1, true);
            assert!(scene.light_view().0.iter().any(|e| e.key == 1));
            forget(&mut scene);
            assert!(scene.light_view().0.iter().all(|e| e.key != 1));
        }
    }

    #[test]
    fn changing_the_view_leaves_the_run_as_it_is() {
        let mut config = Config::for_tests();
        let mut scene = scene_with_notes();
        scene.playback_time = 0.05;
        scene.process_note_hit(72, 0.0);
        let before = |s: &PlyPlayingScene| {
            (
                s.playback_time,
                s.paused,
                s.run_disturbed,
                s.modal,
                s.live_score.score(),
                s.consumed_notes.len(),
                s.presses.len(),
            )
        };
        let was = before(&scene);
        for paused in [false, true] {
            scene.paused = paused;
            scene.set_note_view(&mut config, NoteView::Highway);
            scene.set_note_view(&mut config, NoteView::Falling);
            scene.set_note_view(&mut config, NoteView::Highway);
            assert_eq!(scene.paused, paused);
        }
        scene.paused = false;
        assert_eq!(before(&scene), was);
        assert_eq!(config.note_view(), NoteView::Highway);
        assert_eq!(scene.hud_view().note_view, NoteView::Highway);
        assert!(scene.settings_dirty, "saved like the other choices there");
    }

    #[test]
    fn the_note_maps_band_follows_the_view() {
        let mut config = Config::for_tests();
        let mut scene = scene_with_notes();
        let speed = scene.fall_speed;
        assert_eq!(scene.window_secs(), (0.0, scene.keyboard_top() / speed));
        scene.set_note_view(&mut config, NoteView::Highway);
        let (behind, ahead) = scene.window_secs();
        assert_eq!(behind, 0.0);
        assert!(ahead > scene.keyboard_top() / speed, "the road shows more");
        scene.set_note_view(&mut config, NoteView::SideScroll);
        let lanes = vw() - scene.piano_keyboard.rect().right();
        assert_eq!(scene.window_secs(), (0.0, lanes / speed));
        scene.set_note_view(&mut config, NoteView::KeysOnly);
        assert_eq!(scene.window_secs(), (0.0, 1.2));
        scene.set_note_view(&mut config, NoteView::Falling);
        assert_eq!(scene.window_secs(), (0.0, scene.keyboard_top() / speed));
    }

    #[test]
    fn the_keyboard_is_back_to_normal_after_switching_views() {
        let mut config = Config::for_tests();
        let mut scene = scene_with_notes();
        scene.playback_time = 0.05;
        scene.process_note_hit(72, 0.0);
        let spans = scene.piano_keyboard.key_spans();
        let rect = scene.piano_keyboard.rect();
        let score = scene.live_score.score();
        for view in NoteView::ALL {
            scene.set_note_view(&mut config, view);
            scene.set_note_view(&mut config, NoteView::Falling);
            assert_eq!(scene.piano_keyboard.key_spans(), spans, "{view:?}");
            assert_eq!(scene.piano_keyboard.rect(), rect, "{view:?}");
            assert_eq!(scene.keyboard_top(), rect.y);
        }
        assert_eq!(scene.live_score.score(), score);
        // The upright keyboard is pressed where it stands, not under it.
        scene.set_note_view(&mut config, NoteView::SideScroll);
        let keys = scene.piano_keyboard.rect();
        assert_eq!(scene.keyboard_top(), keys.bottom());
        assert!(scene.is_over_keyboard(keys.x + 10.0, keys.y + 10.0));
        assert!(!scene.is_over_keyboard(keys.right() + 10.0, keys.y + 10.0));
        scene.feed_key_hands();
    }

    #[test]
    fn the_sheet_views_fall_back_until_the_staff_is_built() {
        let mut config = Config::for_tests();
        let mut scene = scene_with_notes();
        let falling = scene.window_secs();
        scene.sync_sheet();
        assert!(scene.sheet.ready().is_none(), "not built for Falling");
        scene.set_note_view(&mut config, NoteView::Sheet);
        assert_eq!(scene.window_secs(), falling);
        scene.sync_sheet();
        scene.sheet.wait();
        let (behind, ahead) = scene.window_secs();
        assert!(behind > 0.0 && ahead > 0.0);
        scene.set_note_view(&mut config, NoteView::SheetFalling);
        let (behind, ahead) = scene.window_secs();
        assert_eq!(behind, 0.0);
        assert!(ahead > 0.0 && ahead < falling.1, "the lower half");
    }

    #[test]
    fn a_mouse_held_key_is_let_go_wherever_the_button_comes_up() {
        let mut scene = scene_with_notes();
        scene.playback_time = first_note(&scene).1;
        let keys = scene.piano_keyboard.rect();
        let low = keys.bottom() - 2.0;
        let on_key = Vec2::new(keys.x + keys.w * 0.5, low);
        let further = Vec2::new(keys.x + keys.w * 0.75, low);
        let away = Vec2::new(5.0, 5.0);
        let mouse_held = |s: &PlyPlayingScene| {
            s.light_view()
                .0
                .iter()
                .filter(|e| e.state != KeyState::Waiting)
                .count()
        };
        for slid_to in [None, Some(further)] {
            for up_at in [on_key, further, away] {
                assert!(!scene.mouse_keys(on_key, true, true).is_empty());
                if let Some(pos) = slid_to {
                    assert!(!scene.mouse_keys(pos, true, true).is_empty());
                }
                scene.tick_keys(1.0);
                assert_eq!(mouse_held(&scene), 1, "held while the button is down");
                scene.mouse_keys(up_at, false, false);
                scene.tick_keys(1.0);
                assert_eq!(mouse_held(&scene), 0, "{slid_to:?} {up_at:?}");
            }
        }
    }

    #[test]
    fn plug_ins_see_the_same_keys_in_every_view() {
        let mut config = Config::for_tests();
        let mut scene = scene_with_notes();
        let (pitch, start) = first_note(&scene);
        scene.playback_time = start;
        scene.waiting_for_notes.insert(61, 1);
        note_on(&mut scene, pitch, true);
        note_on(&mut scene, 1, true);
        let seen = |s: &PlyPlayingScene| {
            s.light_view()
                .0
                .iter()
                .map(|e| (e.key, e.state, e.left, e.colour))
                .collect::<Vec<_>>()
        };
        scene.set_note_view(&mut config, NoteView::Falling);
        let falling = seen(&scene);
        assert!(!falling.is_empty());
        scene.set_note_view(&mut config, NoteView::KeysOnly);
        assert_eq!(seen(&scene), falling);
    }

    #[test]
    fn picking_a_naming_turns_names_on_and_off_turns_both_off() {
        let mut config = Config::for_tests();
        assert!(!names_on(&config));
        choose_note_names(&mut config, Some(NoteNaming::Solfege));
        assert_eq!(config.key_names(), KeyNames::All);
        assert!(config.note_labels());
        // With names on somewhere, only the naming changes.
        config.set_key_names(KeyNames::Off);
        choose_note_names(&mut config, Some(NoteNaming::German));
        assert_eq!(config.key_names(), KeyNames::Off);
        assert_eq!(config.note_naming(), NoteNaming::German);
        choose_note_names(&mut config, None);
        assert!(!names_on(&config));
    }

    /// The scene with its waterfall built from the test config, as the first frame does.
    fn scene_with_notes() -> PlyPlayingScene {
        let config = Config::for_tests();
        let mut scene = scene(&SessionConfig::default());
        let layout = KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(config.piano_range()),
        );
        let mut waterfall = PlyWaterfallRenderer::new();
        waterfall.initialize(&scene.song.file.tracks, &[], &[], &config, &layout);
        scene.waterfall = Some(waterfall);
        scene
    }

    #[test]
    fn the_keyboard_is_216_high_and_20_above_the_bottom() {
        let scene = scene(&SessionConfig::default());
        assert_eq!(scene.keyboard_top(), 844.0);
        assert_eq!(vh() - 20.0 - scene.keyboard_top(), 216.0);
        assert_eq!(scene.hud_view().keyboard_top, 844.0);
        // The pointer hits the keys from the keyboard's top, not a fixed 150 px band.
        assert!(!scene.is_over_keyboard(960.0, 843.9));
        assert!(scene.is_over_keyboard(960.0, 844.0));
    }

    #[test]
    fn reduce_motion_skips_the_shake_and_dims_the_flash() {
        let mut scene = scene(&SessionConfig::default());
        crate::ui::theme::with_reduce_motion(true, || scene.shake(ScreenShake::large()));
        assert!(
            !scene.effects.shake().is_active(),
            "no shake under reduce motion"
        );
        crate::ui::theme::with_reduce_motion(false, || scene.shake(ScreenShake::large()));
        assert_eq!(scene.effects.shake().intensity, 0.8);
        assert!((flash_alpha(0.5, true) - 0.5 * 0.3 * 0.4).abs() < 1e-6);
        assert!((flash_alpha(0.5, false) - 0.15).abs() < 1e-6);
    }

    #[test]
    fn the_scene_asks_for_the_stage_layout() {
        assert_eq!(
            scene(&SessionConfig::default()).layout(),
            SceneLayout::Stage
        );
    }

    fn first_note(scene: &PlyPlayingScene) -> (u8, f32) {
        let n = &scene.waterfall.as_ref().unwrap().notes().inner()[0];
        (n.note, n.start.as_secs_f32())
    }

    #[test]
    fn a_hit_on_time_scores_and_builds_the_streak() {
        let mut scene = scene_with_notes();
        let (pitch, start) = first_note(&scene);
        assert_eq!(scene.hud_view().score, 0);
        scene.playback_time = start;
        scene.process_note_hit(pitch, 0.0);
        let hud = scene.hud_view();
        assert!(hud.score > 0, "an on-time hit scores");
        assert_eq!(hud.score, 50, "a Perfect hit is 50 points at x1");
        assert_eq!(hud.streak, 1);
        assert_eq!(hud.accuracy, 20.0, "one of the five notes");
        assert_eq!(scene.consumed_notes.len(), 1);
        assert_eq!(scene.presses, vec![(pitch, start)]);
        assert!(scene.lumi_flashes[0].1, "a hit flashes green");
    }

    #[test]
    fn a_wrong_key_scores_nothing_and_leaves_the_streak() {
        let mut scene = scene_with_notes();
        let (pitch, start) = first_note(&scene);
        scene.playback_time = start;
        scene.process_note_hit(pitch, 0.0);
        let (score, streak) = (scene.hud_view().score, scene.hud_view().streak);
        assert_eq!(streak, 1);

        // 100 matches no note: it is recorded and flashes red, but today it does not score
        // and does not break the streak.
        scene.process_note_hit(100, 0.0);
        let hud = scene.hud_view();
        assert_eq!(hud.score, score);
        assert_eq!(hud.streak, 1);
        assert_eq!(scene.consumed_notes.len(), 1);
        assert_eq!(scene.presses.len(), 2);
        assert!(!scene.lumi_flashes[1].1, "a wrong key flashes red");
    }

    #[test]
    fn speed_from_the_session_is_clamped() {
        let speed_for = |speed: f32| {
            let session = SessionConfig {
                speed,
                ..SessionConfig::default()
            };
            scene(&session).hud_view().speed
        };
        assert_eq!(speed_for(0.0), 0.25);
        assert_eq!(speed_for(f32::NAN), 1.0);
        assert_eq!(speed_for(3.0), 2.0);
        assert_eq!(speed_for(1.0), 1.0);
    }

    #[test]
    fn hud_view_reflects_the_scene() {
        let mut scene = scene(&SessionConfig::default());
        let hud = scene.hud_view();
        assert!(!hud.paused);
        assert_eq!(hud.looper, None);
        assert!(!hud.locked);
        assert!(!hud.wait_mode, "Practice does not wait");
        assert_eq!(hud.lead_in, 3.0);
        assert_eq!(hud.playback_time, -3.0);
        assert_eq!(
            hud.subtitle, "Practice",
            "the mode, with no composer or hands to name"
        );
        assert_eq!(hud.mode_label, "Practice");
        assert_eq!(hud.hands_label, None);

        scene.set_loop(1.0, 2.0);
        assert_eq!(scene.hud_view().looper, Some((1.0, 2.0)));

        let learn = SessionConfig {
            mode: crate::common::PlayMode::Learn,
            ..SessionConfig::default()
        };
        assert!(self::scene(&learn).hud_view().wait_mode, "Learn waits");
    }

    #[test]
    fn the_title_leaves_the_composer_to_the_subtitle() {
        let mut scene = scene(&SessionConfig::default());
        scene.song.file.name = "Erik Satie - Gymnop\u{e9}die No. 1.mid".to_string();
        scene.refresh_subtitle();
        let hud = scene.hud_view();
        assert_eq!(hud.title, "Gymnop\u{e9}die No. 1");
        assert_eq!(hud.subtitle, "Erik Satie \u{b7} Practice");

        scene.song.file.name = "Ode to Joy.mid".to_string();
        scene.refresh_subtitle();
        assert_eq!(scene.hud_view().title, "Ode to Joy");
    }

    #[test]
    fn play_subtitle_joins_present_parts() {
        assert_eq!(
            play_subtitle(Some("Erik Satie"), "Practice", Some("Right hand")),
            "Erik Satie \u{b7} Practice \u{b7} Right hand"
        );
        assert_eq!(play_subtitle(None, "Play", None), "Play");
        assert_eq!(
            play_subtitle(Some("Erik Satie"), "Learn", None),
            "Erik Satie \u{b7} Learn"
        );
    }

    #[test]
    fn the_subtitle_names_the_hand_only_when_the_song_has_two() {
        let mut scene = scene(&SessionConfig::default());
        scene.set_hands(HandSelection::Right);
        let hud = scene.hud_view();
        assert_eq!(hud.subtitle, "Practice \u{b7} Right hand");
        assert_eq!(hud.hands_label, Some("Right hand"));
        scene.set_hands(HandSelection::Both);
        assert_eq!(scene.hud_view().subtitle, "Practice \u{b7} Both hands");
        scene.song = one_track_song(&[72, 74]);
        scene.set_hands(HandSelection::Left);
        let hud = scene.hud_view();
        assert_eq!((hud.subtitle, hud.hands_label), ("Practice", None));
    }

    #[test]
    fn lessons_lock_the_hud() {
        let play = crate::scene::courses::LessonPlay {
            active: crate::course::Hands::Right,
            rh_track: 0,
            lh_track: 1,
            learn_mode: true,
            speed: 0.7,
            label: "Rung 1/3 \u{00b7} 70 % speed \u{00b7} Right hand".to_string(),
            song_key: "lesson:test/one".to_string(),
            time_offset: 0.0,
        };
        let scene =
            PlyPlayingScene::new_lesson_with_config(two_hand_song(), play, &Config::for_tests());
        let hud = scene.hud_view();
        assert!(hud.locked);
        assert!(hud.wait_mode);
        assert_eq!(hud.speed, 0.7);
        assert_eq!(
            hud.subtitle,
            "Rung 1/3 \u{00b7} 70 % speed \u{00b7} Right hand"
        );
        assert_eq!(
            hud.hands_label, None,
            "a lesson names its hand in its own label"
        );
        assert_eq!(
            scene.live_score.total_song_notes(),
            3,
            "only the active hand is scored"
        );
    }
}
