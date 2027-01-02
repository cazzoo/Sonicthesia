use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

mod model;

/// The settings could not be read when they were loaded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SettingsProblem {
    /// Defaults are in use; the old file was copied to this file name.
    KeptAs(String),
    /// Defaults are in use and nothing could be copied, so `save` does nothing.
    NotSaved,
}

pub use model::{
    Accidentals, BankSelectionV1, ColorSchemaV1, ColourModeV1, ComputerKeyboardChoice,
    ComputerKeyboardLayout, KeyNames, KnownDeviceV1, LUMI_UI_BRIGHTNESS, LUMI_UI_FIXED_VELOCITY,
    LUMI_UI_SENSITIVITY, LumiSettingsV1, LumiSongColours, MicSettingsV1, NoteColours, NoteNaming,
    NoteView, OctaveModeV1, RoomV1, SoundConfigV1, ToneV1, TouchV1, resolve_selection,
};
use model::{
    AppearanceConfig, AppearanceConfigV1, DevicesConfig, DevicesConfigV1, FilterState, History,
    HistoryV1, LayoutConfig, LayoutConfigV1, Model, PianoThemeConfig, PlaybackConfig,
    PlaybackConfigV1, SongLibraryConfig, SortPreference, SynthConfig, SynthConfigV2,
    WaterfallConfig, WaterfallConfigV1,
};

pub use model::default_playback_gain;

fn ron_options() -> ron::Options {
    ron::Options::default()
        .with_default_extension(ron::extensions::Extensions::UNWRAP_VARIANT_NEWTYPES)
}

impl Model {
    /// Read the active settings. With `backup`, a file that cannot be read or parsed is
    /// copied aside before anything can save over it.
    fn load(backup: bool) -> (Self, Option<SettingsProblem>) {
        let Some(path) = crate::utils::resources::settings_ron() else {
            log::error!("settings: no settings path available, using defaults");
            return (Self::default(), None);
        };
        let beside = backup.then_some(path.as_path());
        if !platform::fs::exists(&path)
            && let Some(legacy) = crate::utils::resources::legacy_bundled_settings_ron()
            && platform::fs::exists(&legacy)
        {
            // The legacy folder is the app bundle: a backup goes beside the new file.
            return Self::load_reporting(&legacy, beside);
        }
        Self::load_reporting(&path, beside)
    }

    #[cfg(test)]
    fn load_from(path: &Path, backup: bool) -> Self {
        Self::load_reporting(path, backup.then_some(path)).0
    }

    /// Reads settings from `path`. A missing file gives defaults. An unreadable or
    /// unparsable file also gives defaults; with `backup_of`, it is first copied to a free
    /// `<backup_of>.bak` name so it is not lost when the next save overwrites it.
    fn load_reporting(path: &Path, backup_of: Option<&Path>) -> (Self, Option<SettingsProblem>) {
        let bytes = match platform::fs::read(path) {
            Ok(bytes) => bytes,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
                return (Self::default(), None);
            }
            Err(err) => {
                log::error!("settings: cannot read {}: {err}", path.display());
                return (Self::default(), Some(SettingsProblem::NotSaved));
            }
        };
        let parsed = std::str::from_utf8(&bytes)
            .map_err(|e| e.to_string())
            .and_then(|text| ron_options().from_str(text).map_err(|e| format!("{e:#?}")));
        let err = match parsed {
            Ok(config) => return (config, None),
            Err(err) => err,
        };
        log::error!("settings: cannot parse {}: {err}", path.display());
        let problem = backup_of.map(|target| match keep_copy(target, &bytes) {
            Ok(name) => {
                log::warn!("settings: unreadable file kept as {name}");
                SettingsProblem::KeptAs(name)
            }
            Err(e) => {
                log::error!("settings: cannot write a backup: {e}");
                SettingsProblem::NotSaved
            }
        });
        (Self::default(), problem)
    }

    fn from_config(config: Config) -> Self {
        let Config {
            playback,
            waterfall,
            devices,
            history,
            synth_config,
            keyboard_layout,
            appearance,
            song_library,
            piano_theme,
            sound,
            community_server,
            share_scores,
            sync_space,
            ui_theme,
            setup_completed,
            library_view,
            library_sort,
            reduce_motion,
            text_scale,
            follow_system_theme,
            use_computer_keyboard,
            computer_keyboard_layout,
            detected_keyboard_layout,
            save_path: _,
            load_problem: _,
        } = config;

        Self {
            waterfall: WaterfallConfig::V1(waterfall),
            playback: PlaybackConfig::V1(playback),
            history: History::V1(history),
            synth: synth_config,
            keyboard_layout: LayoutConfig::V1(keyboard_layout),
            devices: DevicesConfig::V1(devices),
            appearance: AppearanceConfig::V1(appearance),
            song_library,
            piano_theme,
            sound: Some(sound),
            community_server,
            share_scores,
            sync_space,
            ui_theme,
            setup_completed,
            library_view,
            library_sort,
            reduce_motion,
            text_scale,
            follow_system_theme,
            use_computer_keyboard,
            computer_keyboard_layout,
            detected_keyboard_layout,
        }
    }

    fn build(self) -> Config {
        let sound = self
            .sound
            .unwrap_or_else(|| SoundConfigV1::migrate_from(&self.synth));
        Config {
            sound,
            community_server: self.community_server,
            share_scores: self.share_scores,
            sync_space: self.sync_space,
            ui_theme: self.ui_theme,
            setup_completed: self.setup_completed,
            library_view: self.library_view,
            library_sort: self.library_sort,
            reduce_motion: self.reduce_motion,
            text_scale: self.text_scale,
            follow_system_theme: self.follow_system_theme,
            use_computer_keyboard: self.use_computer_keyboard,
            computer_keyboard_layout: self.computer_keyboard_layout,
            detected_keyboard_layout: self.detected_keyboard_layout,
            playback: match self.playback {
                PlaybackConfig::V1(v) => v,
            },
            waterfall: match self.waterfall {
                WaterfallConfig::V1(v) => v,
            },
            appearance: match self.appearance {
                AppearanceConfig::V1(v) => v,
            },
            devices: match self.devices {
                DevicesConfig::V1(v) => v,
            },
            synth_config: self.synth,
            history: match self.history {
                History::V1(v) => v,
            },
            keyboard_layout: match self.keyboard_layout {
                LayoutConfig::V1(v) => v,
            },
            song_library: self.song_library,
            piano_theme: self.piano_theme,
            save_path: None,
            load_problem: None,
        }
    }
}

/// Write `bytes` to the first free backup name of `path` (`.bak`, `.bak-2`, ...) and return
/// that file name. A backup that already holds the same bytes is used as it is.
fn keep_copy(path: &Path, bytes: &[u8]) -> std::io::Result<String> {
    let base = path.file_name().unwrap_or_default().to_string_lossy();
    for n in 1..1000 {
        let name = match n {
            1 => format!("{base}.bak"),
            n => format!("{base}.bak-{n}"),
        };
        let backup = path.with_file_name(&name);
        match platform::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&backup)
        {
            Ok(mut file) => {
                let written = file.write_all(bytes).and_then(|()| file.sync_all());
                if let Err(e) = written {
                    // Only ever the file made just above.
                    let _ = platform::fs::remove_file(&backup);
                    return Err(e);
                }
                return Ok(name);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                if platform::fs::read(&backup).is_ok_and(|old| old == bytes) {
                    return Ok(name);
                }
            }
            Err(e) => return Err(e),
        }
    }
    Err(std::io::Error::other("no free backup name"))
}

#[derive(Clone)]
pub struct Config {
    playback: PlaybackConfigV1,
    waterfall: WaterfallConfigV1,
    appearance: AppearanceConfigV1,
    devices: DevicesConfigV1,
    pub synth_config: SynthConfig,
    history: HistoryV1,
    keyboard_layout: LayoutConfigV1,
    song_library: SongLibraryConfig,
    piano_theme: PianoThemeConfig,
    sound: SoundConfigV1,
    community_server: Option<String>,
    share_scores: bool,
    sync_space: Option<bool>,
    ui_theme: String,
    setup_completed: Option<bool>,
    library_view: Option<String>,
    library_sort: Option<String>,
    reduce_motion: bool,
    text_scale: u16,
    follow_system_theme: bool,
    use_computer_keyboard: bool,
    computer_keyboard_layout: String,
    detected_keyboard_layout: Option<String>,
    /// Where `save` writes. `None` never writes (tests).
    save_path: Option<PathBuf>,
    load_problem: Option<SettingsProblem>,
}

/// Decision behind `Config::settings_file_exists`: the writable settings file counts,
/// and so does the legacy bundled file, since it is what `Model::load` reads in that case.
fn settings_present(new_exists: bool, legacy_exists: bool) -> bool {
    new_exists || legacy_exists
}

impl Default for Config {
    fn default() -> Self {
        Self::new()
    }
}

impl Config {
    pub fn new() -> Self {
        Self::loaded(Model::load(true), crate::utils::resources::settings_ron())
    }

    /// The settings as loaded, saving to `path` unless that would lose the file there.
    fn loaded(load: (Model, Option<SettingsProblem>), path: Option<PathBuf>) -> Self {
        let (model, problem) = load;
        let mut config = model.build();
        config.save_path = path.filter(|_| problem != Some(SettingsProblem::NotSaved));
        config.load_problem = problem;
        config
    }

    /// What went wrong while loading, once.
    pub fn take_load_problem(&mut self) -> Option<SettingsProblem> {
        self.load_problem.take()
    }

    /// The saved settings, for reading only: `save` does nothing and an unreadable file is
    /// not backed up, so nothing is written.
    pub fn read_only() -> Self {
        Model::load(false).0.build()
    }

    /// The default settings. Never reads or writes `settings.ron` (`save` does nothing),
    /// so tests can use it.
    pub fn for_tests() -> Self {
        Model::default().build()
    }

    /// Settings read from, and saved to, `path`.
    #[cfg(test)]
    fn at_path(path: &Path) -> Self {
        Self::loaded(
            Model::load_reporting(path, Some(path)),
            Some(path.to_path_buf()),
        )
    }

    #[cfg(test)]
    fn save_path(&self) -> Option<&Path> {
        self.save_path.as_deref()
    }

    /// "Reset settings": back to the defaults, keeping the song and soundfont folders, the
    /// known devices (with their mic and LUMI settings), the score-sharing and sync flags,
    /// the setup flag, the history, the community server and the detected keyboard layout.
    pub fn reset_settings(&mut self) {
        let mut fresh = Model::default().build();
        fresh
            .song_library
            .set_song_directories(self.song_library.song_directories().clone());
        fresh
            .synth_config
            .set_soundfont_folders(self.synth_config.soundfont_folders().clone());
        fresh.devices.known_devices = std::mem::take(&mut self.devices.known_devices);
        fresh.devices.light_plugins = std::mem::take(&mut self.devices.light_plugins);
        fresh.share_scores = self.share_scores;
        fresh.sync_space = self.sync_space;
        fresh.setup_completed = self.setup_completed;
        fresh.history = self.history.clone();
        fresh.community_server = self.community_server.take();
        // What was learned about the hardware is not a preference.
        fresh.detected_keyboard_layout = self.detected_keyboard_layout.take();
        fresh.save_path = self.save_path.take();
        *self = fresh;
    }

    pub fn reduce_motion(&self) -> bool {
        self.reduce_motion
    }

    pub fn set_reduce_motion(&mut self, on: bool) {
        self.reduce_motion = on;
    }

    /// Text size in percent: 100, 115 or 130. Any other stored value reads as 100.
    pub fn text_scale(&self) -> u16 {
        match self.text_scale {
            115 | 130 => self.text_scale,
            _ => 100,
        }
    }

    pub fn set_text_scale(&mut self, percent: u16) {
        self.text_scale = percent;
    }

    pub fn follow_system_theme(&self) -> bool {
        self.follow_system_theme
    }

    pub fn set_follow_system_theme(&mut self, on: bool) {
        self.follow_system_theme = on;
    }

    pub fn use_computer_keyboard(&self) -> bool {
        self.use_computer_keyboard
    }

    pub fn set_use_computer_keyboard(&mut self, on: bool) {
        self.use_computer_keyboard = on;
    }

    /// The player's choice for the computer keyboard's letters (default: match the detected
    /// layout; an unknown stored value reads as that too).
    pub fn computer_keyboard_choice(&self) -> ComputerKeyboardChoice {
        ComputerKeyboardChoice::from_id(&self.computer_keyboard_layout)
    }

    pub fn set_computer_keyboard_choice(&mut self, choice: ComputerKeyboardChoice) {
        self.computer_keyboard_layout = choice.id().to_string();
    }

    /// The layout learned from key presses, if any (an unknown stored value reads as none).
    pub fn detected_keyboard_layout(&self) -> Option<ComputerKeyboardLayout> {
        self.detected_keyboard_layout
            .as_deref()
            .and_then(ComputerKeyboardLayout::from_id)
    }

    /// Remember the detected layout; true when it is not the one already stored, so the caller
    /// saves only on a change.
    pub fn set_detected_keyboard_layout(&mut self, layout: ComputerKeyboardLayout) -> bool {
        if self.detected_keyboard_layout() == Some(layout) {
            return false;
        }
        self.detected_keyboard_layout = Some(layout.id().to_string());
        true
    }

    /// The layout whose letters are shown: the manual choice, else the detected layout, else
    /// QWERTY.
    pub fn computer_keyboard_layout(&self) -> ComputerKeyboardLayout {
        self.computer_keyboard_choice()
            .resolve(self.detected_keyboard_layout())
    }

    /// Whether ranked scores are sent to the community server (default on).
    pub fn share_scores(&self) -> bool {
        self.share_scores
    }

    pub fn set_share_scores(&mut self, on: bool) {
        self.share_scores = on;
    }

    /// Whether progress is kept in the personal space; `None` when the player was never asked.
    pub fn sync_space(&self) -> Option<bool> {
        self.sync_space
    }

    pub fn set_sync_space(&mut self, on: Option<bool>) {
        self.sync_space = on;
    }

    /// Whether the first-run setup should show: there was no settings file, or setup was
    /// started and not finished. A file from an earlier build (no flag) counts as set up.
    pub fn needs_first_run(&self, file_existed: bool) -> bool {
        !file_existed || self.setup_completed == Some(false)
    }

    pub fn set_setup_completed(&mut self, done: bool) {
        self.setup_completed = Some(done);
    }

    /// "Run setup again": the flow shows now, and again after a quit before it ends.
    pub fn restart_setup(&mut self) {
        self.setup_completed = Some(false);
    }

    /// Whether a settings file exists on disk, including the legacy bundled file that
    /// `Model::load` falls back to (call before anything saves the config).
    pub fn settings_file_exists() -> bool {
        let new_exists = crate::utils::resources::settings_ron().is_some_and(platform::fs::exists);
        let legacy_exists = crate::utils::resources::legacy_bundled_settings_ron()
            .is_some_and(platform::fs::exists);
        settings_present(new_exists, legacy_exists)
    }

    /// Saved UI theme id; resolve it with the app's theme resolver (unknown ids mean Dark).
    pub fn ui_theme(&self) -> &str {
        &self.ui_theme
    }

    pub fn set_ui_theme(&mut self, id: String) {
        self.ui_theme = id;
    }

    /// Saved Library view id (`"grid"` or `"list"`), if any.
    pub fn library_view(&self) -> Option<&str> {
        self.library_view.as_deref()
    }

    pub fn set_library_view(&mut self, id: Option<String>) {
        self.library_view = id;
    }

    /// Saved Library sort id, if any.
    pub fn library_sort(&self) -> Option<&str> {
        self.library_sort.as_deref()
    }

    pub fn set_library_sort(&mut self, id: Option<String>) {
        self.library_sort = id;
    }

    pub fn piano_range(&self) -> std::ops::RangeInclusive<u8> {
        self.keyboard_layout.range.0..=self.keyboard_layout.range.1
    }

    pub fn set_piano_range_start(&mut self, start: u8) {
        self.keyboard_layout.range.0 = start;
    }

    pub fn set_piano_range_end(&mut self, start: u8) {
        self.keyboard_layout.range.1 = start.min(127);
    }

    pub fn set_separate_channels(&mut self, separate_channels: bool) {
        self.devices.separate_channels = separate_channels;
    }

    pub fn separate_channels(&self) -> bool {
        self.devices.separate_channels
    }

    pub fn vertical_guidelines(&self) -> bool {
        self.appearance.vertical_guidelines
    }

    pub fn horizontal_guidelines(&self) -> bool {
        self.appearance.horizontal_guidelines
    }

    pub fn set_vertical_guidelines(&mut self, vertical_guidelines: bool) {
        self.appearance.vertical_guidelines = vertical_guidelines;
    }

    pub fn set_horizontal_guidelines(&mut self, horizontal_guidelines: bool) {
        self.appearance.horizontal_guidelines = horizontal_guidelines;
    }

    pub fn glow(&self) -> bool {
        self.appearance.glow
    }

    pub fn set_glow(&mut self, glow: bool) {
        self.appearance.glow = glow;
    }

    pub fn last_opened_song(&self) -> Option<&PathBuf> {
        self.history.last_opened_song.as_ref()
    }

    pub fn set_last_opened_song(&mut self, last_opened_song: Option<PathBuf>) {
        self.history.last_opened_song = last_opened_song;
    }

    pub fn soundfont_path(&self) -> Option<&PathBuf> {
        self.synth_config.soundfont_path()
    }

    pub fn output(&self) -> Option<&str> {
        self.devices.output.as_deref()
    }

    pub fn set_output(&mut self, output: Option<String>) {
        self.devices.output = output;
    }

    pub fn known_devices(&self) -> &[KnownDeviceV1] {
        &self.devices.known_devices
    }

    /// LUMI settings of a device; `None` = never configured (defaults apply).
    pub fn lumi_settings(&self, id: &str) -> Option<&LumiSettingsV1> {
        self.devices
            .known_devices
            .iter()
            .find(|d| d.id == id)
            .and_then(|d| d.lumi.as_ref())
    }

    pub fn set_lumi_settings(&mut self, id: &str, s: LumiSettingsV1) {
        let s = s.clamped();
        match self.devices.known_devices.iter_mut().find(|d| d.id == id) {
            Some(d) => d.lumi = Some(s),
            None => self.devices.known_devices.push(KnownDeviceV1 {
                id: id.to_owned(),
                enabled: true,
                game_sound: true,
                lumi: Some(s),
                mic: None,
            }),
        }
    }

    /// Microphone settings; `None` = never configured (defaults apply).
    pub fn mic_settings(&self, id: &str) -> Option<&MicSettingsV1> {
        self.devices
            .known_devices
            .iter()
            .find(|d| d.id == id)
            .and_then(|d| d.mic.as_ref())
    }

    pub fn set_mic_settings(&mut self, id: &str, s: MicSettingsV1) {
        let s = MicSettingsV1 {
            sensitivity_db: s.sensitivity_db.clamp(-12.0, 12.0),
            ..s
        };
        match self.devices.known_devices.iter_mut().find(|d| d.id == id) {
            Some(d) => d.mic = Some(s),
            // Off and silent until the user enables it.
            None => self.devices.known_devices.push(KnownDeviceV1 {
                id: id.to_owned(),
                enabled: false,
                game_sound: false,
                lumi: None,
                mic: Some(s),
            }),
        }
    }

    pub fn set_known_devices(&mut self, v: Vec<KnownDeviceV1>) {
        self.devices.known_devices = v;
    }

    /// The light plug-in of each keyboard: device id to plug-in key.
    pub fn light_plugins(&self) -> &BTreeMap<String, String> {
        &self.devices.light_plugins
    }

    /// Give a keyboard a plug-in, or take it away with `None`.
    pub fn set_light_plugin(&mut self, device_id: &str, key: Option<&str>) {
        match key {
            Some(key) => {
                self.devices
                    .light_plugins
                    .insert(device_id.to_owned(), key.to_owned());
            }
            None => {
                self.devices.light_plugins.remove(device_id);
            }
        }
    }

    pub fn legacy_input(&self) -> Option<&str> {
        self.devices.input.as_deref()
    }

    pub fn background_color(&self) -> (u8, u8, u8) {
        self.appearance.background_color
    }

    pub fn set_background_color(&mut self, background_color: (u8, u8, u8)) {
        self.appearance.background_color = background_color;
    }

    pub fn color_schema(&self) -> &[ColorSchemaV1] {
        &self.appearance.color_schema
    }

    pub fn set_color_schema(&mut self, color_schema: Vec<ColorSchemaV1>) {
        self.appearance.color_schema = color_schema;
    }

    pub fn audio_gain(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(v1) => v1.audio_gain,
            SynthConfig::V2(v2) => v2.audio_gain,
        }
    }

    pub fn set_audio_gain(&mut self, gain: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(v1) => v1.audio_gain = gain.max(0.0),
            SynthConfig::V2(v2) => v2.audio_gain = gain.max(0.0),
        }
    }

    pub fn playback_gain(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(_v1) => default_playback_gain(),
            SynthConfig::V2(v2) => v2.playback_gain,
        }
    }

    pub fn set_playback_gain(&mut self, gain: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(_v1) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = gain.max(0.0);
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.playback_gain = gain.max(0.0),
        }
    }

    pub fn keyboard_gain(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(_v1) => 1.0, // Default full volume
            SynthConfig::V2(v2) => v2.keyboard_gain,
        }
    }

    pub fn set_keyboard_gain(&mut self, gain: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(_v1) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = self.playback_gain();
                v2.keyboard_gain = gain.max(0.0).min(1.0);
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.keyboard_gain = gain.max(0.0).min(1.0),
        }
    }

    pub fn velocity_enabled(&self) -> bool {
        self.touch() != TouchV1::Fixed
    }

    pub fn set_velocity_enabled(&mut self, enabled: bool) {
        match &mut self.synth_config {
            SynthConfig::V1(_) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = self.playback_gain();
                v2.keyboard_gain = self.keyboard_gain();
                v2.velocity_enabled = enabled;
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.velocity_enabled = enabled,
        }
        self.sound.default_touch = if enabled {
            TouchV1::Normal
        } else {
            TouchV1::Fixed
        };
        if let Some(path) = self.sound.selection.as_ref().map(|s| s.path.clone()) {
            let mut tone = self.tone_for(&path);
            tone.touch = if enabled {
                TouchV1::Normal
            } else {
                TouchV1::Fixed
            };
            self.set_tone_for(&path, tone);
        }
    }

    pub fn sound(&self) -> &SoundConfigV1 {
        &self.sound
    }

    pub fn bank_selection(&self) -> Option<&BankSelectionV1> {
        self.sound.selection.as_ref()
    }

    pub fn set_bank_selection(&mut self, sel: BankSelectionV1) {
        self.sound.selection = Some(sel);
    }

    pub fn set_show_all_instruments(&mut self, show: bool) {
        self.sound.show_all_instruments = show;
    }

    pub fn tone_for(&self, bank_path: &Path) -> ToneV1 {
        self.sound
            .tones
            .get(&model::tone_key(bank_path))
            .copied()
            .unwrap_or(ToneV1 {
                touch: self.sound.default_touch,
                ..ToneV1::default()
            })
    }

    pub fn set_tone_for(&mut self, bank_path: &Path, mut tone: ToneV1) {
        tone.a4_hz = tone.a4_hz.clamp(model::A4_MIN_HZ, model::A4_MAX_HZ);
        tone.trim_db = tone.trim_db.clamp(model::TRIM_MIN_DB, model::TRIM_MAX_DB);
        self.sound.tones.insert(model::tone_key(bank_path), tone);
    }

    /// Touch of the selected bank. With no selection, falls back to the
    /// legacy velocity flag so unmigrated configs keep their behaviour.
    pub fn touch(&self) -> TouchV1 {
        match self.bank_selection() {
            Some(sel) => self.tone_for(&sel.path).touch,
            None => self.sound.default_touch,
        }
    }

    pub fn velocity_min(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(_) => 0.0,
            SynthConfig::V2(v2) => v2.velocity_min,
        }
    }

    pub fn set_velocity_min(&mut self, val: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(_) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = self.playback_gain();
                v2.keyboard_gain = self.keyboard_gain();
                v2.velocity_min = val.clamp(0.0, 1.0);
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.velocity_min = val.clamp(0.0, 1.0),
        }
    }

    pub fn velocity_max(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(_) => 1.0,
            SynthConfig::V2(v2) => v2.velocity_max,
        }
    }

    pub fn set_velocity_max(&mut self, val: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(_) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = self.playback_gain();
                v2.keyboard_gain = self.keyboard_gain();
                v2.velocity_max = val.clamp(0.0, 1.0);
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.velocity_max = val.clamp(0.0, 1.0),
        }
    }

    pub fn pressure_sensitivity(&self) -> f32 {
        match &self.synth_config {
            SynthConfig::V1(_) => 1.0,
            SynthConfig::V2(v2) => v2.pressure_sensitivity,
        }
    }

    pub fn set_pressure_sensitivity(&mut self, val: f32) {
        match &mut self.synth_config {
            SynthConfig::V1(_) => {
                let mut v2 = SynthConfigV2::default();
                v2.audio_gain = self.audio_gain();
                v2.playback_gain = self.playback_gain();
                v2.keyboard_gain = self.keyboard_gain();
                v2.pressure_sensitivity = val.clamp(0.0, 2.0);
                self.synth_config = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.pressure_sensitivity = val.clamp(0.0, 2.0),
        }
    }

    pub fn animation_offset(&self) -> f32 {
        self.waterfall.animation_offset
    }

    pub fn set_animation_offset(&mut self, offset: f32) {
        self.waterfall.animation_offset = offset;
    }

    pub fn animation_speed(&self) -> f32 {
        self.waterfall.animation_speed
    }

    pub fn set_animation_speed(&mut self, speed: f32) {
        if speed == 0.0 {
            // 0.0 is invalid speed, let's skip it and negate
            self.waterfall.animation_speed = -self.waterfall.animation_speed;
        } else {
            self.waterfall.animation_speed = speed;
        }
    }

    pub fn set_note_labels(&mut self, show: bool) {
        self.waterfall.note_labels = show;
    }

    pub fn note_labels(&self) -> bool {
        self.waterfall.note_labels
    }

    pub fn note_naming(&self) -> NoteNaming {
        self.waterfall.naming
    }

    pub fn set_note_naming(&mut self, naming: NoteNaming) {
        self.waterfall.naming = naming;
    }

    pub fn accidentals(&self) -> Accidentals {
        self.waterfall.accidentals
    }

    pub fn set_accidentals(&mut self, accidentals: Accidentals) {
        self.waterfall.accidentals = accidentals;
    }

    pub fn key_names(&self) -> KeyNames {
        self.waterfall.key_names
    }

    pub fn set_key_names(&mut self, key_names: KeyNames) {
        self.waterfall.key_names = key_names;
    }

    /// The colouring of notes. Until the player chooses one it follows the piano theme:
    /// by hand with Modern (also what an unknown theme shows as), else the theme's colours,
    /// so that someone who picked another theme keeps it.
    pub fn note_colours(&self) -> NoteColours {
        self.waterfall
            .colours
            .unwrap_or_else(|| match self.piano_theme_name() {
                "Classic" | "Classic Colors" | "Rainbow" | "Neon" | "Pastel" | "sonic_obsidian"
                | "classic_light" | "high_contrast" => NoteColours::PianoTheme,
                _ => NoteColours::ByHand,
            })
    }

    pub fn set_note_colours(&mut self, colours: NoteColours) {
        self.waterfall.colours = Some(colours);
    }

    /// The chosen note view; `NoteView::shown` says what is drawn for it.
    pub fn note_view(&self) -> NoteView {
        self.waterfall.view
    }

    pub fn set_note_view(&mut self, view: NoteView) {
        self.waterfall.view = view;
    }

    pub fn speed_multiplier(&self) -> f32 {
        self.playback.speed_multiplier
    }

    pub fn set_speed_multiplier(&mut self, speed_multiplier: f32) {
        self.playback.speed_multiplier = speed_multiplier.max(0.0);
    }

    pub fn wait_mode(&self) -> bool {
        self.playback.wait_mode
    }

    pub fn set_wait_mode(&mut self, wait_mode: bool) {
        self.playback.wait_mode = wait_mode;
    }

    pub fn lumi_color_mode(&self) -> u8 {
        self.playback.lumi_color_mode
    }

    pub fn set_lumi_color_mode(&mut self, mode: u8) {
        self.playback.lumi_color_mode = mode;
    }

    pub fn lumi_brightness(&self) -> u8 {
        self.playback.lumi_brightness
    }

    pub fn set_lumi_brightness(&mut self, brightness: u8) {
        self.playback.lumi_brightness = brightness;
    }

    pub fn song_directories(&self) -> Vec<PathBuf> {
        self.song_library.song_directories().clone()
    }

    pub fn add_song_directory(&mut self, path: PathBuf) {
        self.song_library.add_song_directory(path);
        self.save();
    }

    pub fn remove_song_directory(&mut self, index: usize) {
        self.song_library.remove_song_directory(index);
        self.save();
    }

    pub fn song_library_sort_preference(&self) -> SortPreference {
        self.song_library.sort_preference()
    }

    pub fn set_song_library_sort_preference(&mut self, pref: SortPreference) {
        self.song_library.set_sort_preference(pref);
        self.save();
    }

    pub fn song_library_filter(&self) -> &FilterState {
        self.song_library.filter_state()
    }

    pub fn set_song_library_filter(&mut self, filter: FilterState) {
        self.song_library.set_filter_state(filter);
        self.save();
    }

    pub fn piano_theme_name(&self) -> &str {
        self.piano_theme.theme_name()
    }

    pub fn set_piano_theme_name(&mut self, name: String) {
        self.piano_theme.set_theme_name(name);
        self.save();
    }

    pub fn save(&self) {
        let Some(path) = &self.save_path else {
            log::debug!("settings: no save path, not saved");
            return;
        };
        if let Err(err) = self.save_to(path) {
            log::error!("settings: cannot save {}: {err}", path.display());
        }
    }

    fn save_to(&self, path: &Path) -> Result<(), String> {
        let s = ron_options()
            .to_string_pretty(
                &Model::from_config(self.clone()),
                ron::ser::PrettyConfig::default(),
            )
            .map_err(|e| e.to_string())?;
        if let Some(parent) = path.parent() {
            platform::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        // Write to a unique temp file then rename, so neither a crash nor a concurrent
        // save can leave a truncated or interleaved file.
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let tmp = path.with_extension(format!(
            "ron.{}.{}.tmp",
            platform::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        let result = platform::fs::File::create(&tmp)
            .and_then(|mut file| {
                file.write_all(s.as_bytes())?;
                file.sync_all()
            })
            .and_then(|()| platform::fs::rename(&tmp, path))
            .map_err(|e| e.to_string());
        if result.is_err() {
            let _ = platform::fs::remove_file(&tmp);
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(src: &str) -> Config {
        let model: Model = ron_options().from_str(src).unwrap();
        model.build()
    }

    #[test]
    fn old_config_without_known_devices_loads() {
        let cfg = parse(
            r#"(devices: V1(output: Some("Out"), input: Some("Piano"), separate_channels: false))"#,
        );
        assert!(cfg.known_devices().is_empty());
        assert_eq!(cfg.legacy_input(), Some("Piano"));
    }

    #[test]
    fn a_config_without_the_note_fields_loads() {
        let cfg = parse(
            r#"(waterfall: V1(animation_speed: 300.0), devices: V1(known_devices: [(id: "L", enabled: true, game_sound: true, lumi: Some(hint_lead_ms: 1500))]))"#,
        );
        assert_eq!(cfg.animation_speed(), 300.0);
        assert_eq!(cfg.note_naming(), NoteNaming::English);
        assert_eq!(cfg.accidentals(), Accidentals::Sharps);
        assert_eq!(cfg.key_names(), KeyNames::Off);
        assert!(!cfg.note_labels());
        assert_eq!(cfg.note_colours(), NoteColours::ByHand);
        let lumi = cfg.lumi_settings("L").unwrap();
        assert_eq!(lumi.song_colours, LumiSongColours::SameAsScreen);
        assert!(!lumi.soft_keys);
    }

    #[test]
    fn note_settings_round_trip() {
        let dir = temp_dir("notes");
        let path = dir.join("settings.ron");
        let mut cfg = Config::at_path(&path);
        cfg.set_note_naming(NoteNaming::German);
        cfg.set_accidentals(Accidentals::Flats);
        cfg.set_key_names(KeyNames::All);
        cfg.set_note_labels(true);
        cfg.set_note_colours(NoteColours::PerNote);
        cfg.set_lumi_settings(
            "L",
            LumiSettingsV1 {
                song_colours: LumiSongColours::ByHand,
                soft_keys: true,
                ..LumiSettingsV1::default()
            },
        );
        cfg.save();
        let back = Config::at_path(&path);
        assert_eq!(back.note_naming(), NoteNaming::German);
        assert_eq!(back.accidentals(), Accidentals::Flats);
        assert_eq!(back.key_names(), KeyNames::All);
        assert!(back.note_labels());
        assert_eq!(back.note_colours(), NoteColours::PerNote);
        let lumi = back.lumi_settings("L").unwrap();
        assert_eq!(lumi.song_colours, LumiSongColours::ByHand);
        assert!(lumi.soft_keys);
    }

    #[test]
    fn the_note_view_is_kept_and_an_unknown_one_reads_as_falling() {
        assert_eq!(parse("()").note_view(), NoteView::Falling);
        let old = parse("(waterfall: V1(animation_speed: 300.0))");
        assert_eq!(old.note_view(), NoteView::Falling);
        let later = parse(r#"(waterfall: V1(view: "Hologram", animation_speed: 300.0))"#);
        assert_eq!(later.note_view(), NoteView::Falling);
        assert_eq!(later.animation_speed(), 300.0, "the rest is kept");

        let dir = temp_dir("view");
        let path = dir.join("settings.ron");
        for view in NoteView::ALL {
            let mut cfg = Config::at_path(&path);
            cfg.set_note_view(view);
            cfg.save();
            assert_eq!(Config::at_path(&path).note_view(), view);
        }
    }

    #[test]
    fn every_view_is_built_and_draws_as_itself() {
        assert_eq!(NoteView::BUILT, NoteView::ALL);
        for view in NoteView::ALL {
            assert_eq!(view.shown(), view);
        }
    }

    #[test]
    fn unchosen_note_colours_follow_the_piano_theme() {
        for (theme, colours) in [
            ("Modern", NoteColours::ByHand),
            ("dark_pro", NoteColours::ByHand),
            ("Rainbow", NoteColours::PianoTheme),
            ("high_contrast", NoteColours::PianoTheme),
        ] {
            let cfg = parse(&format!(r#"(piano_theme: V1(theme_name: "{theme}"))"#));
            assert_eq!(cfg.piano_theme_name(), theme);
            assert_eq!(cfg.note_colours(), colours, "{theme}");
        }
    }

    #[test]
    fn known_devices_roundtrip() {
        let mut cfg = Config::from_model_default();
        let v = vec![
            KnownDeviceV1 {
                id: "A".into(),
                enabled: true,
                game_sound: false,
                lumi: None,
                mic: None,
            },
            KnownDeviceV1 {
                id: "B #2".into(),
                enabled: false,
                game_sound: true,
                lumi: Some(LumiSettingsV1 {
                    octave_mode: OctaveModeV1::Manual,
                    light_brightness: Some(40),
                    hint_lead_ms: 2000,
                    menu_colour_mode: Some(ColourModeV1::Night),
                    strike_sensitivity: Some(10),
                    pressure_sensitivity: None,
                    fixed_velocity: Some(90),
                    song_colours: LumiSongColours::SameAsScreen,
                    soft_keys: false,
                }),
                mic: None,
            },
        ];
        cfg.set_known_devices(v.clone());
        let s = ron_options().to_string(&Model::from_config(cfg)).unwrap();
        let back = parse(&s);
        assert_eq!(back.known_devices(), v.as_slice());
    }

    #[test]
    fn lumi_settings_default_when_missing() {
        // Config written before LUMI settings existed: no `lumi` key at all.
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "LUMI Keys", enabled: true, game_sound: true)]))"#,
        );
        assert_eq!(cfg.known_devices().len(), 1);
        assert_eq!(cfg.lumi_settings("LUMI Keys"), None);
        let d = LumiSettingsV1::default();
        assert_eq!(d.octave_mode, OctaveModeV1::Auto);
        assert_eq!((d.light_brightness, d.hint_lead_ms), (None, 1500));
        assert_eq!(d.menu_colour_mode, None);
        assert_eq!(
            (
                d.strike_sensitivity,
                d.pressure_sensitivity,
                d.fixed_velocity
            ),
            (None, None, None)
        );
        // A partial `lumi` struct fills the rest with defaults.
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "L", enabled: true, game_sound: true, lumi: Some(strike_sensitivity: 5))]))"#,
        );
        let s = cfg.lumi_settings("L").unwrap();
        // Bare values (the pre-Option format) count as touched.
        assert_eq!(s.strike_sensitivity, Some(5));
        assert_eq!(s.light_brightness, None);
        // Full old-format struct with bare values everywhere.
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "L", enabled: true, game_sound: true, lumi: Some(octave_mode: Manual, light_brightness: 55, hint_lead_ms: 900, menu_colour_mode: Night, strike_sensitivity: 30, pressure_sensitivity: 40, fixed_velocity: None))]))"#,
        );
        let s = cfg.lumi_settings("L").unwrap();
        assert_eq!(s.octave_mode, OctaveModeV1::Manual);
        assert_eq!(s.light_brightness, Some(55));
        assert_eq!(s.menu_colour_mode, Some(ColourModeV1::Night));
        assert_eq!(
            (s.strike_sensitivity, s.pressure_sensitivity),
            (Some(30), Some(40))
        );
        assert_eq!(s.fixed_velocity, None);
        // Old `fixed_velocity: Some(90)` and new `Some(..)` forms both load.
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "L", enabled: true, game_sound: true, lumi: Some(fixed_velocity: Some(90), light_brightness: Some(20)))]))"#,
        );
        let s = cfg.lumi_settings("L").unwrap();
        assert_eq!((s.fixed_velocity, s.light_brightness), (Some(90), Some(20)));
    }

    #[test]
    fn lumi_settings_roundtrip() {
        let mut cfg = Config::from_model_default();
        let s = LumiSettingsV1 {
            octave_mode: OctaveModeV1::Manual,
            light_brightness: Some(55),
            hint_lead_ms: 800,
            menu_colour_mode: Some(ColourModeV1::Rainbow),
            strike_sensitivity: Some(33),
            pressure_sensitivity: Some(99),
            fixed_velocity: Some(100),
            song_colours: LumiSongColours::PerNote,
            soft_keys: true,
        };
        cfg.set_lumi_settings("LUMI Keys", s.clone());
        let text = ron_options().to_string(&Model::from_config(cfg)).unwrap();
        let back = parse(&text);
        assert_eq!(back.lumi_settings("LUMI Keys"), Some(&s));
    }

    #[test]
    fn lumi_settings_are_clamped() {
        let mut cfg = Config::from_model_default();
        cfg.set_lumi_settings(
            "L",
            LumiSettingsV1 {
                light_brightness: Some(250),
                hint_lead_ms: 10,
                strike_sensitivity: Some(200),
                fixed_velocity: Some(200),
                ..Default::default()
            },
        );
        let s = cfg.lumi_settings("L").unwrap();
        assert_eq!(
            (s.light_brightness, s.hint_lead_ms, s.strike_sensitivity),
            (Some(100), 500, Some(127))
        );
        assert_eq!(s.fixed_velocity, Some(127));
    }

    impl Config {
        fn from_model_default() -> Self {
            Model::default().build()
        }
    }

    #[test]
    fn sound_defaults() {
        let cfg = Config::from_model_default();
        assert!(cfg.bank_selection().is_none());
        assert!(!cfg.sound().show_all_instruments);
        let t = cfg.tone_for(Path::new("/x/a.sf2"));
        assert_eq!(t, ToneV1::default());
        assert_eq!(
            (t.room, t.touch, t.a4_hz, t.trim_db),
            (RoomV1::SmallRoom, TouchV1::Normal, 440.0, 0.0)
        );
        assert_eq!(cfg.touch(), TouchV1::Normal);
    }

    #[test]
    fn migrate_velocity_flag() {
        let off = parse(
            r#"(synth: V2(soundfont_folders: [], velocity_enabled: false, soundfont_path: Some("/a/x.sf2")))"#,
        );
        assert_eq!(off.touch(), TouchV1::Fixed);
        assert!(!off.velocity_enabled());
        let on = parse(
            r#"(synth: V2(soundfont_folders: [], velocity_enabled: true, soundfont_path: Some("/a/x.sf2")))"#,
        );
        assert_eq!(on.touch(), TouchV1::Normal);
        assert!(on.velocity_enabled());
        // No soundfont: the legacy flag still decides.
        let none = parse(r#"(synth: V2(soundfont_folders: [], velocity_enabled: false))"#);
        assert_eq!(none.touch(), TouchV1::Fixed);
    }

    #[test]
    fn legacy_fixed_touch_survives_first_bank_pick() {
        let mut cfg = parse(r#"(synth: V2(soundfont_folders: [], velocity_enabled: false))"#);
        assert_eq!(cfg.touch(), TouchV1::Fixed);
        cfg.set_bank_selection(BankSelectionV1 {
            path: PathBuf::from("/a/x.sf2"),
            bank: 0,
            program: 0,
        });
        assert_eq!(cfg.touch(), TouchV1::Fixed);
        assert_eq!(cfg.tone_for(Path::new("/a/x.sf2")).touch, TouchV1::Fixed);
    }

    #[test]
    fn migrate_soundfont_path_to_selection() {
        let cfg = parse(r#"(synth: V2(soundfont_folders: [], soundfont_path: Some("/a/x.sf2")))"#);
        let sel = cfg.bank_selection().unwrap();
        assert_eq!(sel.path, PathBuf::from("/a/x.sf2"));
        assert_eq!((sel.bank, sel.program), (0, 0));
        assert!(cfg.sound().tones.contains_key("/a/x.sf2"));
    }

    #[test]
    fn sound_section_roundtrips_and_wins_over_migration() {
        let mut cfg = Config::from_model_default();
        cfg.set_bank_selection(BankSelectionV1 {
            path: "/b/y.sf2".into(),
            bank: 8,
            program: 1,
        });
        let ron = ron_options().to_string(&Model::from_config(cfg)).unwrap();
        let back = parse(&ron);
        assert_eq!(back.bank_selection().unwrap().program, 1);
    }

    #[test]
    fn tone_clamps() {
        let mut cfg = Config::from_model_default();
        let p = Path::new("/a/x.sf2");
        cfg.set_tone_for(
            p,
            ToneV1 {
                a4_hz: 500.0,
                trim_db: -40.0,
                ..ToneV1::default()
            },
        );
        assert_eq!(
            (cfg.tone_for(p).a4_hz, cfg.tone_for(p).trim_db),
            (450.0, -12.0)
        );
        cfg.set_tone_for(
            p,
            ToneV1 {
                a4_hz: 400.0,
                trim_db: 20.0,
                ..ToneV1::default()
            },
        );
        assert_eq!(
            (cfg.tone_for(p).a4_hz, cfg.tone_for(p).trim_db),
            (430.0, 6.0)
        );
    }

    #[test]
    fn tone_keyed_by_path() {
        let mut cfg = Config::from_model_default();
        let a = Path::new("/one/piano.sf2");
        let b = Path::new("/two/piano.sf2");
        cfg.set_tone_for(
            a,
            ToneV1 {
                room: RoomV1::Hall,
                ..ToneV1::default()
            },
        );
        assert_eq!(cfg.tone_for(a).room, RoomV1::Hall);
        assert_eq!(cfg.tone_for(b).room, RoomV1::SmallRoom);
    }

    #[test]
    fn resolve_missing_falls_back() {
        let sel = BankSelectionV1 {
            path: "/gone/old.sf2".into(),
            bank: 0,
            program: 0,
        };
        let bundled = Some(PathBuf::from("/app/default.sf2"));
        let (load, missing) = resolve_selection(Some(&sel), |_| false, bundled.clone());
        assert_eq!(load, bundled);
        assert_eq!(missing.as_deref(), Some("old.sf2"));
        let (load, missing) = resolve_selection(Some(&sel), |_| true, bundled.clone());
        assert_eq!(load, Some(PathBuf::from("/gone/old.sf2")));
        assert_eq!(missing, None);
        let (load, missing) = resolve_selection(None, |_| true, bundled.clone());
        assert_eq!((load, missing), (bundled, None));
    }

    #[test]
    fn setup_flag_decides_first_run() {
        // No settings file: a first run, whatever the (default) model says.
        assert!(Config::from_model_default().needs_first_run(false));
        // An old file without the field: the player is already set up.
        assert!(!parse("(share_scores: true)").needs_first_run(true));
        // First-run started but not finished.
        assert!(parse("(setup_completed: Some(false))").needs_first_run(true));
        assert!(!parse("(setup_completed: Some(true))").needs_first_run(true));
        let mut cfg = parse("(setup_completed: Some(false))");
        cfg.set_setup_completed(true);
        assert!(!cfg.needs_first_run(true));
        // "Run setup again" turns a finished setup back into one that needs to run.
        cfg.restart_setup();
        assert_eq!(cfg.setup_completed, Some(false));
        assert!(cfg.needs_first_run(true));
    }

    #[test]
    fn share_scores_defaults_on_and_old_config_loads() {
        assert!(Config::from_model_default().share_scores());
        let mut cfg = parse("(waterfall: V1(animation_speed: 400.0))");
        assert!(cfg.share_scores());
        cfg.set_share_scores(false);
        assert!(!cfg.share_scores());
        assert!(!parse("(share_scores: false)").share_scores());
    }

    #[test]
    fn sync_space_is_unasked_until_set() {
        assert_eq!(parse("(share_scores: true)").sync_space(), None);
        assert_eq!(parse("(sync_space: Some(false))").sync_space(), Some(false));
        let mut cfg = Config::from_model_default();
        cfg.set_sync_space(Some(true));
        cfg.reset_settings();
        assert_eq!(cfg.sync_space(), Some(true));
    }

    #[test]
    fn config_round_trips_library_prefs() {
        assert_eq!(parse("(share_scores: true)").library_view(), None);
        let cfg = parse("(library_view: Some(\"list\"), library_sort: Some(\"title\"))");
        assert_eq!(cfg.library_view(), Some("list"));
        assert_eq!(cfg.library_sort(), Some("title"));
    }

    #[test]
    fn config_round_trips_ui_theme() {
        assert_eq!(
            parse("(waterfall: V1(animation_speed: 400.0))").ui_theme(),
            "dark"
        );
        let mut cfg = Config::from_model_default();
        cfg.set_ui_theme("light".into());
        assert_eq!(parse("(ui_theme: \"light\")").ui_theme(), "light");
        assert_eq!(cfg.ui_theme(), "light");
    }

    #[test]
    fn old_config_without_sound_loads() {
        let cfg = parse("(waterfall: V1(animation_speed: 400.0))");
        assert!(cfg.bank_selection().is_none());
        assert_eq!(cfg.touch(), TouchV1::Normal);
    }

    #[test]
    fn mic_settings_roundtrip() {
        let mut cfg = Config::from_model_default();
        let m = MicSettingsV1 {
            input_device: Some("USB Mic".into()),
            latency_ms: 85.0,
            noise_floor_db: -52.0,
            sensitivity_db: 3.0,
            calibrated: true,
        };
        cfg.set_mic_settings("Microphone", m.clone());
        assert_eq!(cfg.mic_settings("Microphone"), Some(&m));
        assert_eq!(cfg.mic_settings("Other"), None);
        // Creating the entry must not enable the microphone.
        let d = &cfg.known_devices()[0];
        assert!(!d.enabled && !d.game_sound);
        let s = ron_options().to_string(&Model::from_config(cfg)).unwrap();
        let back = parse(&s);
        assert_eq!(back.mic_settings("Microphone"), Some(&m));
    }

    #[test]
    fn old_config_without_mic_loads() {
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "Microphone", enabled: true, game_sound: true)]))"#,
        );
        assert_eq!(cfg.known_devices().len(), 1);
        assert_eq!(cfg.mic_settings("Microphone"), None);
        let d = MicSettingsV1::default();
        assert_eq!(
            (
                d.input_device,
                d.latency_ms,
                d.noise_floor_db,
                d.sensitivity_db
            ),
            (None, 0.0, -60.0, 0.0)
        );
        // A partial `mic` struct fills the rest with defaults.
        let cfg = parse(
            r#"(devices: V1(output: None, input: None, separate_channels: false, known_devices: [(id: "Microphone", enabled: true, game_sound: false, mic: Some(latency_ms: 90.0))]))"#,
        );
        let m = cfg.mic_settings("Microphone").unwrap();
        assert_eq!((m.latency_ms, m.noise_floor_db), (90.0, -60.0));
    }

    #[test]
    fn a_keyboards_light_plugin_is_saved_and_survives_a_reset() {
        let dir = temp_dir("light");
        let path = dir.join("settings.ron");
        let mut config = Config::at_path(&path);
        assert!(config.light_plugins().is_empty());
        config.set_light_plugin("Lumina 61", Some("my-keys"));
        config.set_light_plugin("Other", Some("x"));
        config.set_light_plugin("Other", None);
        config.save();
        let mut read = Config::at_path(&path);
        read.reset_settings();
        assert_eq!(
            read.light_plugins().iter().collect::<Vec<_>>(),
            [(&"Lumina 61".to_string(), &"my-keys".to_string())]
        );
    }

    fn temp_dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("sonic-cfg-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn folders_roundtrip_through_file() {
        let dir = temp_dir("rt");
        let path = dir.join("nested").join("settings.ron");
        let mut cfg = Config::from_model_default();
        cfg.song_library
            .add_song_directory(PathBuf::from("/songs/public-domain"));
        cfg.synth_config
            .add_soundfont_folder(PathBuf::from("/fonts/free"));
        cfg.save_to(&path).unwrap();
        let back = Model::load_from(&path, true).build();
        assert_eq!(
            back.song_directories(),
            vec![PathBuf::from("/songs/public-domain")]
        );
        assert_eq!(
            back.synth_config.soundfont_folders(),
            &vec![PathBuf::from("/fonts/free")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn old_file_without_new_fields_keeps_folders() {
        let dir = temp_dir("old");
        let path = dir.join("settings.ron");
        std::fs::write(
            &path,
            r#"(song_library: V1(song_directories: ["/songs/a"]), synth: V2(soundfont_folders: ["/fonts/b"], velocity_enabled: false))"#,
        )
        .unwrap();
        let cfg = Model::load_from(&path, true).build();
        assert_eq!(cfg.song_directories(), vec![PathBuf::from("/songs/a")]);
        assert_eq!(cfg.synth_config.soundfont_folders().len(), 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn unparsable_file_is_backed_up() {
        let dir = temp_dir("bad");
        let path = dir.join("settings.ron");
        std::fs::write(&path, "(this is not valid").unwrap();
        let cfg = Model::load_from(&path, true).build();
        assert!(cfg.song_directories().is_empty());
        let bak = std::fs::read_to_string(dir.join("settings.ron.bak")).unwrap();
        assert_eq!(bak, "(this is not valid");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn old_file_without_ui_fields_loads_defaults() {
        let cfg = parse("(share_scores: true)");
        assert!(!cfg.reduce_motion());
        assert_eq!(cfg.text_scale(), 100);
        assert!(!cfg.follow_system_theme());
        assert!(!cfg.use_computer_keyboard());
    }

    #[test]
    fn the_keyboard_layout_choice_defaults_to_match_and_unknown_ids_read_as_match() {
        use ComputerKeyboardChoice::{Manual, Match};
        // An old file without the setting, a fresh install and a stored "auto" all match.
        assert_eq!(
            parse("(share_scores: true)").computer_keyboard_choice(),
            Match
        );
        assert_eq!(Config::for_tests().computer_keyboard_choice(), Match);
        assert_eq!(
            parse("(computer_keyboard_layout: \"auto\")").computer_keyboard_choice(),
            Match
        );
        assert_eq!(
            parse("(computer_keyboard_layout: \"azerty\")").computer_keyboard_choice(),
            Manual(ComputerKeyboardLayout::Azerty)
        );
        assert_eq!(
            parse("(computer_keyboard_layout: \"qwertz\")").computer_keyboard_choice(),
            Manual(ComputerKeyboardLayout::Qwertz)
        );
        assert_eq!(
            parse("(computer_keyboard_layout: \"qwerty\")").computer_keyboard_choice(),
            Manual(ComputerKeyboardLayout::Qwerty)
        );
        assert_eq!(
            parse("(computer_keyboard_layout: \"dvorak\")").computer_keyboard_choice(),
            Match
        );
        assert_eq!(
            parse("(computer_keyboard_layout: \"\")").computer_keyboard_choice(),
            Match
        );
    }

    #[test]
    fn the_detected_layout_defaults_to_none_and_an_unknown_one_reads_as_none() {
        assert_eq!(
            parse("(share_scores: true)").detected_keyboard_layout(),
            None
        );
        assert_eq!(Config::for_tests().detected_keyboard_layout(), None);
        assert_eq!(
            parse("(detected_keyboard_layout: Some(\"qwertz\"))").detected_keyboard_layout(),
            Some(ComputerKeyboardLayout::Qwertz)
        );
        assert_eq!(
            parse("(detected_keyboard_layout: Some(\"dvorak\"))").detected_keyboard_layout(),
            None
        );
    }

    #[test]
    fn the_letters_shown_are_the_manual_choice_else_the_detected_layout_else_qwerty() {
        use ComputerKeyboardChoice::{Manual, Match};
        let mut cfg = Config::for_tests();
        assert_eq!(
            cfg.computer_keyboard_layout(),
            ComputerKeyboardLayout::Qwerty,
            "nothing detected yet"
        );
        assert!(
            cfg.set_detected_keyboard_layout(ComputerKeyboardLayout::Qwertz),
            "a new layout is a change"
        );
        assert!(
            !cfg.set_detected_keyboard_layout(ComputerKeyboardLayout::Qwertz),
            "the same one is not"
        );
        assert_eq!(
            cfg.computer_keyboard_layout(),
            ComputerKeyboardLayout::Qwertz
        );
        cfg.set_computer_keyboard_choice(Manual(ComputerKeyboardLayout::Azerty));
        assert_eq!(
            cfg.computer_keyboard_layout(),
            ComputerKeyboardLayout::Azerty,
            "a manual choice wins"
        );
        cfg.set_computer_keyboard_choice(Match);
        assert_eq!(
            cfg.computer_keyboard_layout(),
            ComputerKeyboardLayout::Qwertz
        );
    }

    #[test]
    fn the_keyboard_layout_choice_and_the_detected_layout_round_trip_with_their_stored_ids() {
        let dir = temp_dir("kb_layout");
        let path = dir.join("settings.ron");
        let mut cfg = Config::for_tests();
        cfg.set_computer_keyboard_choice(ComputerKeyboardChoice::Manual(
            ComputerKeyboardLayout::Azerty,
        ));
        cfg.set_detected_keyboard_layout(ComputerKeyboardLayout::Qwertz);
        cfg.save_to(&path).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("computer_keyboard_layout: \"azerty\""));
        assert!(text.contains("detected_keyboard_layout: Some(\"qwertz\")"));
        let back = Model::load_from(&path, true).build();
        assert_eq!(
            back.computer_keyboard_choice(),
            ComputerKeyboardChoice::Manual(ComputerKeyboardLayout::Azerty)
        );
        assert_eq!(
            back.detected_keyboard_layout(),
            Some(ComputerKeyboardLayout::Qwertz)
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn text_scale_accepts_only_known_steps() {
        assert_eq!(parse("(text_scale: 120)").text_scale(), 100);
        assert_eq!(parse("(text_scale: 115)").text_scale(), 115);
        assert_eq!(parse("(text_scale: 130)").text_scale(), 130);
        let mut cfg = Config::for_tests();
        cfg.set_text_scale(130);
        assert_eq!(cfg.text_scale(), 130);
        cfg.set_text_scale(7);
        assert_eq!(cfg.text_scale(), 100);
    }

    #[test]
    fn ui_fields_round_trip_through_file() {
        let dir = temp_dir("ui");
        let path = dir.join("settings.ron");
        let mut cfg = Config::for_tests();
        cfg.set_reduce_motion(true);
        cfg.set_text_scale(115);
        cfg.set_follow_system_theme(true);
        cfg.set_use_computer_keyboard(true);
        cfg.save_to(&path).unwrap();
        let back = Model::load_from(&path, true).build();
        assert!(back.reduce_motion());
        assert_eq!(back.text_scale(), 115);
        assert!(back.follow_system_theme());
        assert!(back.use_computer_keyboard());
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reset_settings_keeps_folders_devices_and_flags() {
        let mut cfg = Config::for_tests();
        cfg.song_library
            .add_song_directory(PathBuf::from("/songs/public-domain"));
        cfg.synth_config
            .add_soundfont_folder(PathBuf::from("/fonts/free"));
        cfg.set_known_devices(vec![KnownDeviceV1 {
            id: "Microphone".into(),
            enabled: true,
            game_sound: false,
            lumi: None,
            mic: Some(MicSettingsV1 {
                latency_ms: 90.0,
                ..Default::default()
            }),
        }]);
        cfg.set_share_scores(false);
        cfg.set_setup_completed(true);
        cfg.community_server = Some("https://example.invalid".into());
        cfg.history.last_opened_song = Some(PathBuf::from("/songs/public-domain/a.mid"));

        cfg.set_ui_theme("light".into());
        cfg.set_text_scale(130);
        cfg.set_reduce_motion(true);
        cfg.set_follow_system_theme(true);
        cfg.set_use_computer_keyboard(true);
        cfg.set_computer_keyboard_choice(ComputerKeyboardChoice::Manual(
            ComputerKeyboardLayout::Qwertz,
        ));
        cfg.set_detected_keyboard_layout(ComputerKeyboardLayout::Azerty);
        cfg.set_audio_gain(2.5);
        cfg.set_piano_range_start(30);
        cfg.set_piano_range_end(100);
        cfg.set_output(None);

        cfg.reset_settings();

        assert_eq!(
            cfg.song_directories(),
            vec![PathBuf::from("/songs/public-domain")]
        );
        assert_eq!(
            cfg.synth_config.soundfont_folders(),
            &vec![PathBuf::from("/fonts/free")]
        );
        assert_eq!(cfg.known_devices().len(), 1);
        assert_eq!(cfg.mic_settings("Microphone").unwrap().latency_ms, 90.0);
        assert!(!cfg.share_scores());
        assert!(!cfg.needs_first_run(true));
        assert_eq!(
            cfg.community_server.as_deref(),
            Some("https://example.invalid")
        );
        assert_eq!(
            cfg.history.last_opened_song,
            Some(PathBuf::from("/songs/public-domain/a.mid"))
        );

        let defaults = Config::for_tests();
        assert_eq!(cfg.ui_theme(), "dark");
        assert_eq!(cfg.text_scale(), 100);
        assert!(!cfg.reduce_motion());
        assert!(!cfg.follow_system_theme());
        assert!(!cfg.use_computer_keyboard());
        // The choice is a preference and resets; the detected layout is a fact about the
        // hardware and stays.
        assert_eq!(
            cfg.computer_keyboard_choice(),
            ComputerKeyboardChoice::Match
        );
        assert_eq!(
            cfg.detected_keyboard_layout(),
            Some(ComputerKeyboardLayout::Azerty)
        );
        assert_eq!(
            cfg.computer_keyboard_layout(),
            ComputerKeyboardLayout::Azerty
        );
        assert_eq!(cfg.audio_gain(), defaults.audio_gain());
        assert_eq!(cfg.piano_range(), defaults.piano_range());
        assert_eq!(cfg.output(), defaults.output());
    }

    #[test]
    fn settings_present_counts_new_or_legacy_file() {
        assert!(settings_present(true, false));
        assert!(settings_present(false, true));
        assert!(settings_present(true, true));
        assert!(!settings_present(false, false));
    }

    #[test]
    fn parallel_saves_never_leave_a_corrupt_file() {
        let dir = temp_dir("parallel");
        let path = dir.join("settings.ron");
        let threads: Vec<_> = (0..8usize)
            .map(|t| {
                let path = path.clone();
                std::thread::spawn(move || {
                    let mut cfg = Config::for_tests();
                    for d in 0..(t * 7 + 1) {
                        cfg.song_library
                            .add_song_directory(PathBuf::from(format!("/songs/thread-{t}/{d}")));
                    }
                    for _ in 0..25 {
                        cfg.save_to(&path).unwrap();
                    }
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        let text = std::fs::read_to_string(&path).unwrap();
        ron_options()
            .from_str::<Model>(&text)
            .expect("settings file must parse");
        let leftovers = std::fs::read_dir(&dir).unwrap().count();
        assert_eq!(leftovers, 1, "no temp file may be left behind");
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn test_configs_never_write() {
        let mut cfg = Config::for_tests();
        cfg.add_song_directory(PathBuf::from("/songs"));
        cfg.set_piano_theme_name("Studio".into());
        cfg.save();
        assert_eq!(cfg.save_path(), None);
    }

    #[test]
    fn a_config_with_a_path_saves_there() {
        let dir = temp_dir("at-path");
        let path = dir.join("settings.ron");
        let mut cfg = Config::at_path(&path);
        cfg.add_song_directory(PathBuf::from("/songs"));
        assert_eq!(
            Config::at_path(&path).song_directories(),
            vec![PathBuf::from("/songs")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn reset_keeps_saving_to_the_same_file() {
        let dir = temp_dir("reset-path");
        let path = dir.join("settings.ron");
        let mut cfg = Config::at_path(&path);
        cfg.reset_settings();
        assert_eq!(cfg.save_path(), Some(path.as_path()));
        cfg.add_song_directory(PathBuf::from("/after-reset"));
        assert_eq!(
            Config::at_path(&path).song_directories(),
            vec![PathBuf::from("/after-reset")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_bad_settings_file_never_replaces_an_older_backup() {
        let dir = temp_dir("backups");
        let path = dir.join("settings.ron");
        for (content, kept) in [
            (&b"(first"[..], "settings.ron.bak"),
            (b"(second", "settings.ron.bak-2"),
            (b"(second", "settings.ron.bak-2"),
            (b"(third \xff", "settings.ron.bak-3"),
        ] {
            std::fs::write(&path, content).unwrap();
            let mut cfg = Config::at_path(&path);
            assert_eq!(
                cfg.take_load_problem(),
                Some(SettingsProblem::KeptAs(kept.into()))
            );
            assert_eq!(std::fs::read(dir.join(kept)).unwrap(), content);
        }
        assert_eq!(
            std::fs::read(dir.join("settings.ron.bak")).unwrap(),
            b"(first"
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    #[cfg(unix)]
    #[test]
    fn a_settings_file_that_cannot_be_read_is_never_saved_over() {
        let dir = temp_dir("unread");
        let path = dir.join("settings.ron");
        // A link to itself: reading fails, but a rename over it would succeed.
        std::os::unix::fs::symlink(&path, &path).unwrap();

        let mut cfg = Config::at_path(&path);
        cfg.save();

        assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
        assert_eq!(cfg.take_load_problem(), Some(SettingsProblem::NotSaved));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn a_bad_settings_file_with_no_room_for_a_backup_is_never_saved_over() {
        let dir = temp_dir("no-backup");
        // So long that no backup name fits beside it, while the file itself does.
        let path = dir.join(format!("s.{}", "x".repeat(252)));
        std::fs::write(&path, "(broken").unwrap();

        Config::at_path(&path).save();

        assert_eq!(std::fs::read_to_string(&path).unwrap(), "(broken");
        let _ = std::fs::remove_dir_all(dir);
    }
}
