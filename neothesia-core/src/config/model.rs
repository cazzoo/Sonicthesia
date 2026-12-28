use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Model {
    #[serde(default)]
    pub waterfall: WaterfallConfig,
    #[serde(default)]
    pub playback: PlaybackConfig,
    #[serde(default)]
    pub history: History,
    #[serde(default)]
    pub synth: SynthConfig,
    #[serde(default)]
    pub keyboard_layout: LayoutConfig,
    #[serde(default)]
    pub devices: DevicesConfig,
    #[serde(default)]
    pub appearance: AppearanceConfig,
    #[serde(default)]
    pub song_library: SongLibraryConfig,
    #[serde(default)]
    pub piano_theme: PianoThemeConfig,
    #[serde(default)]
    pub sound: Option<SoundConfigV1>,
    /// No longer used (the server address is built into the game); kept so config files
    /// written by earlier builds still load.
    #[serde(default)]
    pub community_server: Option<String>,
    /// Send ranked scores to the community server.
    #[serde(default = "default_share_scores")]
    pub share_scores: bool,
    /// Keep progress in the online personal space. `None`: the player was never asked.
    #[serde(default)]
    pub sync_space: Option<bool>,
    /// UI theme id (`"dark"`, `"light"`, `"high_contrast"`).
    #[serde(default = "default_ui_theme")]
    pub ui_theme: String,
    /// First-run setup: `Some(false)` while it is unfinished, `Some(true)` once done or
    /// skipped. `None` (a file from an earlier build) means the player is already set up.
    #[serde(default)]
    pub setup_completed: Option<bool>,
    /// Library view: `"grid"` or `"list"`. `None` means grid.
    #[serde(default)]
    pub library_view: Option<String>,
    /// Library sort id. `None` means recently added.
    #[serde(default)]
    pub library_sort: Option<String>,
    /// Animations snap to their end state.
    #[serde(default)]
    pub reduce_motion: bool,
    /// Text size in percent (100, 115 or 130).
    #[serde(default = "default_text_scale")]
    pub text_scale: u16,
    /// Pick Dark or Light from the system theme.
    #[serde(default)]
    pub follow_system_theme: bool,
    /// Play the piano from the computer keyboard.
    #[serde(default)]
    pub use_computer_keyboard: bool,
    /// The player's choice for the letters shown: the stored id of a
    /// [`ComputerKeyboardChoice`] ("auto", or a layout). It only changes the letters, not the
    /// keys that play.
    #[serde(default = "default_computer_keyboard_layout")]
    pub computer_keyboard_layout: String,
    /// The layout learned from key presses: the stored id of a [`ComputerKeyboardLayout`].
    #[serde(default)]
    pub detected_keyboard_layout: Option<String>,
}

/// The layout of the letters printed on the computer keyboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComputerKeyboardLayout {
    #[default]
    Qwerty,
    Azerty,
    Qwertz,
}

impl ComputerKeyboardLayout {
    pub const ALL: [Self; 3] = [Self::Qwerty, Self::Azerty, Self::Qwertz];

    /// The id stored in `settings.ron`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Qwerty => "qwerty",
            Self::Azerty => "azerty",
            Self::Qwertz => "qwertz",
        }
    }

    /// The layout with this stored id, if it is one.
    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.id() == id)
    }

    /// The name on the Settings control.
    pub fn label(self) -> &'static str {
        match self {
            Self::Qwerty => "QWERTY",
            Self::Azerty => "AZERTY",
            Self::Qwertz => "QWERTZ",
        }
    }
}

/// What the player chose for the computer keyboard's letters: follow the layout detected from
/// key presses, or one layout by hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComputerKeyboardChoice {
    #[default]
    Match,
    Manual(ComputerKeyboardLayout),
}

impl ComputerKeyboardChoice {
    /// The choices in the order of the Settings control.
    pub const ALL: [Self; 4] = [
        Self::Match,
        Self::Manual(ComputerKeyboardLayout::Qwerty),
        Self::Manual(ComputerKeyboardLayout::Azerty),
        Self::Manual(ComputerKeyboardLayout::Qwertz),
    ];

    /// The id stored in `settings.ron`.
    pub fn id(self) -> &'static str {
        match self {
            Self::Match => "auto",
            Self::Manual(layout) => layout.id(),
        }
    }

    /// The choice with this stored id; an unknown id is [`Self::Match`].
    pub fn from_id(id: &str) -> Self {
        ComputerKeyboardLayout::from_id(id).map_or(Self::Match, Self::Manual)
    }

    /// The layout whose letters are shown: the manual choice, else the detected layout, else
    /// QWERTY.
    pub fn resolve(self, detected: Option<ComputerKeyboardLayout>) -> ComputerKeyboardLayout {
        match self {
            Self::Manual(layout) => layout,
            Self::Match => detected.unwrap_or_default(),
        }
    }

    /// The name on the Settings control.
    pub fn label(self) -> &'static str {
        match self {
            Self::Match => "Match my layout",
            Self::Manual(layout) => layout.label(),
        }
    }
}

fn default_computer_keyboard_layout() -> String {
    ComputerKeyboardChoice::default().id().to_string()
}

fn default_text_scale() -> u16 {
    100
}

fn default_share_scores() -> bool {
    true
}

fn default_ui_theme() -> String {
    "dark".to_string()
}

impl Default for Model {
    fn default() -> Self {
        Self {
            waterfall: Default::default(),
            playback: Default::default(),
            history: Default::default(),
            synth: Default::default(),
            keyboard_layout: Default::default(),
            devices: Default::default(),
            appearance: Default::default(),
            song_library: Default::default(),
            piano_theme: Default::default(),
            sound: Default::default(),
            community_server: Default::default(),
            share_scores: true,
            sync_space: None,
            setup_completed: None,
            ui_theme: default_ui_theme(),
            library_view: None,
            library_sort: None,
            reduce_motion: false,
            text_scale: default_text_scale(),
            follow_system_theme: false,
            use_computer_keyboard: false,
            computer_keyboard_layout: default_computer_keyboard_layout(),
            detected_keyboard_layout: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct WaterfallConfigV1 {
    #[serde(default = "default_animation_speed")]
    pub animation_speed: f32,

    #[serde(default = "default_animation_offset")]
    pub animation_offset: f32,

    /// Whether note names are written on the falling notes.
    #[serde(default = "default_note_labels")]
    pub note_labels: bool,

    #[serde(default)]
    pub naming: NoteNaming,

    #[serde(default)]
    pub accidentals: Accidentals,

    #[serde(default)]
    pub key_names: KeyNames,

    /// `None` until the player chooses; see `Config::note_colours`.
    #[serde(default)]
    pub colours: Option<NoteColours>,

    /// How the notes are shown in play.
    #[serde(default)]
    pub view: NoteView,
}

/// The way notes are shown in play. Stored by name; a name this build does not know reads
/// as `Falling`.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(from = "String", into = "String")]
pub enum NoteView {
    /// Notes fall towards the keys.
    #[default]
    Falling,
    /// A road in perspective.
    Highway,
    /// A scrolling grand staff.
    Sheet,
    /// The staff above, falling notes below.
    SheetFalling,
    /// A horizontal roll with the keyboard upright on the left.
    SideScroll,
    /// The keys fill up.
    KeysOnly,
}

impl NoteView {
    pub const ALL: [Self; 6] = [
        Self::Falling,
        Self::Highway,
        Self::Sheet,
        Self::SheetFalling,
        Self::SideScroll,
        Self::KeysOnly,
    ];

    /// The views that can be chosen now.
    pub const BUILT: &[Self] = &[
        Self::Falling,
        Self::Highway,
        Self::Sheet,
        Self::SheetFalling,
        Self::SideScroll,
        Self::KeysOnly,
    ];

    /// The view drawn for this choice: itself once built, else `Falling`.
    pub fn shown(self) -> Self {
        if Self::BUILT.contains(&self) {
            self
        } else {
            Self::Falling
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Falling => "Falling",
            Self::Highway => "3D highway",
            Self::Sheet => "Sheet music",
            Self::SheetFalling => "Sheet + falling",
            Self::SideScroll => "Side scroll",
            Self::KeysOnly => "Keys only",
        }
    }

    /// The stored name.
    fn id(self) -> &'static str {
        match self {
            Self::Falling => "Falling",
            Self::Highway => "Highway",
            Self::Sheet => "Sheet",
            Self::SheetFalling => "SheetFalling",
            Self::SideScroll => "SideScroll",
            Self::KeysOnly => "KeysOnly",
        }
    }
}

impl From<String> for NoteView {
    fn from(name: String) -> Self {
        Self::ALL
            .into_iter()
            .find(|v| v.id() == name)
            .unwrap_or_default()
    }
}

impl From<NoteView> for String {
    fn from(view: NoteView) -> Self {
        view.id().to_string()
    }
}

/// The names notes are written with.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NoteNaming {
    /// C D E F G A B
    #[default]
    English,
    /// Do Ré Mi Fa Sol La Si
    Solfege,
    /// C D E F G A H, with Cis, Des and so on
    German,
}

/// How the black keys are spelled.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accidentals {
    #[default]
    Sharps,
    Flats,
}

/// Which keys of the on-screen keyboard carry their name.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyNames {
    #[default]
    Off,
    OnlyC,
    All,
}

/// What colours falling notes, pressed keys and lights.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteColours {
    /// Shades of the hand's colour, one per pitch.
    ByHand,
    /// One colour per note name.
    PerNote,
    /// The pressed colours of the piano theme.
    PianoTheme,
}

/// What colours the LUMI lights during a song.
#[derive(Serialize, Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LumiSongColours {
    #[default]
    SameAsScreen,
    ByHand,
    PerNote,
}

#[derive(Serialize, Deserialize)]
pub enum WaterfallConfig {
    V1(WaterfallConfigV1),
}

impl Default for WaterfallConfig {
    fn default() -> Self {
        Self::V1(WaterfallConfigV1 {
            animation_speed: default_animation_speed(),
            animation_offset: default_animation_offset(),
            note_labels: default_note_labels(),
            naming: NoteNaming::default(),
            accidentals: Accidentals::default(),
            key_names: KeyNames::default(),
            colours: None,
            view: NoteView::default(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PlaybackConfigV1 {
    #[serde(default = "default_speed_multiplier")]
    pub speed_multiplier: f32,

    #[serde(default = "default_wait_mode")]
    pub wait_mode: bool,

    #[serde(default = "default_lumi_color_mode")]
    pub lumi_color_mode: u8,

    #[serde(default = "default_lumi_brightness")]
    pub lumi_brightness: u8,
}

#[derive(Serialize, Deserialize)]
pub enum PlaybackConfig {
    V1(PlaybackConfigV1),
}

impl Default for PlaybackConfig {
    fn default() -> Self {
        Self::V1(PlaybackConfigV1 {
            speed_multiplier: default_speed_multiplier(),
            wait_mode: default_wait_mode(),
            lumi_color_mode: default_lumi_color_mode(),
            lumi_brightness: default_lumi_brightness(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct HistoryV1 {
    pub last_opened_song: Option<PathBuf>,
}

#[derive(Serialize, Deserialize)]
pub enum History {
    V1(HistoryV1),
}

impl Default for History {
    fn default() -> Self {
        Self::V1(HistoryV1 {
            last_opened_song: None,
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SynthConfigV1 {
    pub soundfont_path: Option<PathBuf>,
    #[serde(default = "default_audio_gain")]
    pub audio_gain: f32,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct SynthConfigV2 {
    pub soundfont_path: Option<PathBuf>,
    pub soundfont_folders: Vec<PathBuf>,
    pub soundfont_index: Option<usize>,
    #[serde(default = "default_audio_gain")]
    pub audio_gain: f32,
    #[serde(default = "default_playback_gain")]
    pub playback_gain: f32,
    #[serde(default = "default_keyboard_gain")]
    pub keyboard_gain: f32,
    #[serde(default)]
    pub velocity_enabled: bool,
    #[serde(default = "default_velocity_min")]
    pub velocity_min: f32,
    #[serde(default = "default_velocity_max")]
    pub velocity_max: f32,
    #[serde(default = "default_pressure_sensitivity")]
    pub pressure_sensitivity: f32,
}

fn default_pressure_sensitivity() -> f32 {
    1.0
}

fn default_velocity_min() -> f32 {
    0.8
}

fn default_velocity_max() -> f32 {
    1.0
}

impl From<SynthConfigV1> for SynthConfigV2 {
    fn from(v1: SynthConfigV1) -> Self {
        Self {
            soundfont_path: v1.soundfont_path,
            soundfont_folders: Vec::new(),
            soundfont_index: None,
            audio_gain: v1.audio_gain,
            playback_gain: default_playback_gain(),
            keyboard_gain: default_keyboard_gain(),
            velocity_enabled: false,
            velocity_min: default_velocity_min(),
            velocity_max: default_velocity_max(),
            pressure_sensitivity: default_pressure_sensitivity(),
        }
    }
}

impl Default for SynthConfigV2 {
    fn default() -> Self {
        Self {
            soundfont_path: None,
            soundfont_folders: Vec::new(),
            soundfont_index: None,
            audio_gain: default_audio_gain(),
            playback_gain: default_playback_gain(),
            keyboard_gain: default_keyboard_gain(),
            // New installs start with Touch Normal.
            velocity_enabled: true,
            velocity_min: default_velocity_min(),
            velocity_max: default_velocity_max(),
            pressure_sensitivity: default_pressure_sensitivity(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub enum SynthConfig {
    V1(SynthConfigV1),
    V2(SynthConfigV2),
}

impl Default for SynthConfig {
    fn default() -> Self {
        Self::V2(SynthConfigV2::default())
    }
}

impl SynthConfig {
    pub fn velocity_enabled(&self) -> bool {
        match self {
            SynthConfig::V1(_) => false,
            SynthConfig::V2(v2) => v2.velocity_enabled,
        }
    }

    pub fn soundfont_path(&self) -> Option<&PathBuf> {
        match self {
            SynthConfig::V1(v1) => v1.soundfont_path.as_ref(),
            SynthConfig::V2(v2) => v2.soundfont_path.as_ref(),
        }
    }

    pub fn soundfont_folders(&self) -> &Vec<PathBuf> {
        match self {
            SynthConfig::V1(_v1) => {
                static EMPTY: Vec<PathBuf> = Vec::new();
                &EMPTY
            }
            SynthConfig::V2(v2) => &v2.soundfont_folders,
        }
    }

    pub fn add_soundfont_folder(&mut self, folder: PathBuf) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                v2.soundfont_folders.push(folder);
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.soundfont_folders.push(folder),
        }
    }

    pub fn remove_soundfont_folder(&mut self, index: usize) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                if index < v2.soundfont_folders.len() {
                    v2.soundfont_folders.remove(index);
                }
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => {
                if index < v2.soundfont_folders.len() {
                    v2.soundfont_folders.remove(index);
                }
            }
        }
    }

    pub fn clear_soundfont_folders(&mut self) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                v2.soundfont_folders.clear();
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.soundfont_folders.clear(),
        }
    }

    pub fn set_soundfont_folders(&mut self, folders: Vec<PathBuf>) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                v2.soundfont_folders = folders;
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.soundfont_folders = folders,
        }
    }

    pub fn audio_gain(&self) -> f32 {
        match self {
            SynthConfig::V1(v1) => v1.audio_gain,
            SynthConfig::V2(v2) => v2.audio_gain,
        }
    }

    pub fn set_audio_gain(&mut self, gain: f32) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                v2.audio_gain = gain;
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.audio_gain = gain,
        }
    }

    pub fn playback_gain(&self) -> f32 {
        match self {
            SynthConfig::V1(_v1) => default_playback_gain(),
            SynthConfig::V2(v2) => v2.playback_gain,
        }
    }

    pub fn set_playback_gain(&mut self, gain: f32) {
        match self {
            SynthConfig::V1(v1) => {
                let mut v2 = SynthConfigV2::from(v1.clone());
                v2.playback_gain = gain.max(0.0);
                *self = SynthConfig::V2(v2);
            }
            SynthConfig::V2(v2) => v2.playback_gain = gain.max(0.0),
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct LayoutConfigV1 {
    #[serde(default = "default_piano_range")]
    pub range: (u8, u8),
}

#[derive(Serialize, Deserialize)]
pub enum LayoutConfig {
    V1(LayoutConfigV1),
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self::V1(LayoutConfigV1 {
            range: default_piano_range(),
        })
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct DevicesConfigV1 {
    #[serde(default = "default_output")]
    pub output: Option<String>,
    pub input: Option<String>,

    #[serde(default = "default_separate_channels")]
    pub separate_channels: bool,

    #[serde(default)]
    pub known_devices: Vec<KnownDeviceV1>,

    /// The light plug-in of each keyboard: device id to plug-in key.
    #[serde(default)]
    pub light_plugins: BTreeMap<String, String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct KnownDeviceV1 {
    pub id: String,
    pub enabled: bool,
    pub game_sound: bool,
    /// ROLI LUMI settings; `None` until the user touches them (nothing is pushed then).
    #[serde(default)]
    pub lumi: Option<LumiSettingsV1>,
    /// Microphone settings (only meaningful on the `Microphone` device).
    #[serde(default)]
    pub mic: Option<MicSettingsV1>,
}

/// Settings of the microphone input device.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct MicSettingsV1 {
    /// Audio input device name; `None` = system default.
    #[serde(default)]
    pub input_device: Option<String>,
    /// Calibrated delay between playing and hearing a note.
    #[serde(default)]
    pub latency_ms: f32,
    /// Calibrated background level in dBFS.
    #[serde(default = "default_mic_noise_floor_db")]
    pub noise_floor_db: f32,
    /// -12..=12 dB shift of the detection threshold.
    #[serde(default)]
    pub sensitivity_db: f32,
    /// True once a calibration has been accepted (a 0 ms delay is valid).
    #[serde(default)]
    pub calibrated: bool,
}

fn default_mic_noise_floor_db() -> f32 {
    -60.0
}

impl Default for MicSettingsV1 {
    fn default() -> Self {
        Self {
            input_device: None,
            latency_ms: 0.0,
            noise_floor_db: default_mic_noise_floor_db(),
            sensitivity_db: 0.0,
            calibrated: false,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OctaveModeV1 {
    #[default]
    Auto,
    Manual,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ColourModeV1 {
    Rainbow,
    Single,
    #[default]
    Piano,
    Night,
}

/// Accepts both `Some(x)` / `None` and (files written before device-side
/// fields became optional) a bare `x`, which counts as `Some(x)`.
fn opt_or_plain<'de, D, T>(d: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum OptOrPlain<T> {
        Opt(Option<T>),
    }
    let OptOrPlain::Opt(v) = OptOrPlain::<T>::deserialize(d)?;
    Ok(v)
}

/// Settings of one LUMI. The device-side fields (`light_brightness`,
/// `menu_colour_mode`, strike/pressure sensitivity, `fixed_velocity`) are
/// `None` until the user touches them: `None` is never pushed to the device,
/// so its own calibration is left alone.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct LumiSettingsV1 {
    #[serde(default)]
    pub octave_mode: OctaveModeV1,
    /// 0..=100
    #[serde(default, deserialize_with = "opt_or_plain")]
    pub light_brightness: Option<u8>,
    /// 500..=3000
    #[serde(default = "default_lumi_hint_lead_ms")]
    pub hint_lead_ms: u16,
    #[serde(default, deserialize_with = "opt_or_plain")]
    pub menu_colour_mode: Option<ColourModeV1>,
    /// 0..=127
    #[serde(default, deserialize_with = "opt_or_plain")]
    pub strike_sensitivity: Option<u8>,
    /// 0..=127
    #[serde(default, deserialize_with = "opt_or_plain")]
    pub pressure_sensitivity: Option<u8>,
    /// `None` = untouched, `Some(0)` = explicitly off, `Some(1..=127)` = on with that velocity.
    #[serde(default, deserialize_with = "opt_or_plain")]
    pub fixed_velocity: Option<u8>,
    /// Colours of the lights during a song.
    #[serde(default)]
    pub song_colours: LumiSongColours,
    /// Softly light the keys that have nothing to play.
    #[serde(default)]
    pub soft_keys: bool,
}

/// Value shown by the UI for a control that has not been touched yet.
pub const LUMI_UI_BRIGHTNESS: u8 = 100;
pub const LUMI_UI_SENSITIVITY: u8 = 64;
pub const LUMI_UI_FIXED_VELOCITY: u8 = 100;

fn default_lumi_hint_lead_ms() -> u16 {
    1500
}

impl Default for LumiSettingsV1 {
    fn default() -> Self {
        Self {
            octave_mode: OctaveModeV1::default(),
            light_brightness: None,
            hint_lead_ms: default_lumi_hint_lead_ms(),
            menu_colour_mode: None,
            strike_sensitivity: None,
            pressure_sensitivity: None,
            fixed_velocity: None,
            song_colours: LumiSongColours::default(),
            soft_keys: false,
        }
    }
}

impl LumiSettingsV1 {
    /// Clamp every field into its documented range.
    pub fn clamped(mut self) -> Self {
        self.light_brightness = self.light_brightness.map(|v| v.min(100));
        self.hint_lead_ms = self.hint_lead_ms.clamp(500, 3000);
        self.strike_sensitivity = self.strike_sensitivity.map(|v| v.min(127));
        self.pressure_sensitivity = self.pressure_sensitivity.map(|v| v.min(127));
        self.fixed_velocity = self.fixed_velocity.map(|v| v.min(127));
        self
    }
}

#[derive(Serialize, Deserialize)]
pub enum DevicesConfig {
    V1(DevicesConfigV1),
}

impl Default for DevicesConfig {
    fn default() -> Self {
        Self::V1(DevicesConfigV1 {
            output: default_output(),
            input: None,
            separate_channels: default_separate_channels(),
            known_devices: Vec::new(),
            light_plugins: BTreeMap::new(),
        })
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct ColorSchemaV1 {
    pub base: (u8, u8, u8),
    pub dark: (u8, u8, u8),
}

#[derive(Serialize, Deserialize, Clone)]
pub struct AppearanceConfigV1 {
    #[serde(default = "default_color_schema")]
    pub color_schema: Vec<ColorSchemaV1>,

    #[serde(default)]
    pub background_color: (u8, u8, u8),

    #[serde(default = "default_vertical_guidelines")]
    pub vertical_guidelines: bool,

    #[serde(default = "default_horizontal_guidelines")]
    pub horizontal_guidelines: bool,

    #[serde(default = "default_glow")]
    pub glow: bool,
}

#[derive(Serialize, Deserialize)]
pub enum AppearanceConfig {
    V1(AppearanceConfigV1),
}

impl Default for AppearanceConfig {
    fn default() -> Self {
        Self::V1(AppearanceConfigV1 {
            color_schema: default_color_schema(),
            background_color: Default::default(),
            vertical_guidelines: default_vertical_guidelines(),
            horizontal_guidelines: default_horizontal_guidelines(),
            glow: default_glow(),
        })
    }
}

fn default_piano_range() -> (u8, u8) {
    (21, 108)
}

fn default_speed_multiplier() -> f32 {
    1.0
}

fn default_wait_mode() -> bool {
    false
}

fn default_lumi_color_mode() -> u8 {
    3 // Night mode
}

fn default_lumi_brightness() -> u8 {
    64 // 50%
}

fn default_animation_speed() -> f32 {
    400.0
}

fn default_animation_offset() -> f32 {
    0.0
}

fn default_note_labels() -> bool {
    false
}

fn default_audio_gain() -> f32 {
    0.2
}

pub fn default_playback_gain() -> f32 {
    1.0
}

pub fn default_keyboard_gain() -> f32 {
    1.0
}

fn default_vertical_guidelines() -> bool {
    true
}

fn default_horizontal_guidelines() -> bool {
    true
}

fn default_glow() -> bool {
    true
}

fn default_separate_channels() -> bool {
    false
}

fn default_color_schema() -> Vec<ColorSchemaV1> {
    vec![
        ColorSchemaV1 {
            base: (210, 89, 222),
            dark: (125, 69, 134),
        },
        ColorSchemaV1 {
            base: (93, 188, 255),
            dark: (48, 124, 255),
        },
        ColorSchemaV1 {
            base: (255, 126, 51),
            dark: (192, 73, 0),
        },
        ColorSchemaV1 {
            base: (51, 255, 102),
            dark: (0, 168, 2),
        },
        ColorSchemaV1 {
            base: (255, 51, 129),
            dark: (48, 124, 255),
        },
        ColorSchemaV1 {
            base: (210, 89, 222),
            dark: (125, 69, 134),
        },
    ]
}

fn default_output() -> Option<String> {
    Some("Buildin Synth".into())
}

#[derive(Serialize, Deserialize, Clone, Copy, Default)]
pub enum SortPreference {
    #[default]
    NameAsc,
    NameDesc,
    DifficultyAsc,
    DifficultyDesc,
    PlayCountDesc,
    PlayCountAsc,
    LastPlayedDesc,
    LastPlayedAsc,
    LastScoreDesc,
    LastScoreAsc,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct FilterState {
    #[serde(default)]
    pub difficulty_min: Option<u8>,

    #[serde(default)]
    pub difficulty_max: Option<u8>,

    #[serde(default)]
    pub played_only: bool,

    #[serde(default)]
    pub unplayed_only: bool,

    #[serde(default)]
    pub search_query: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SongLibraryConfigV1 {
    #[serde(default)]
    pub song_directories: Vec<PathBuf>,

    #[serde(default)]
    pub sort_preference: SortPreference,

    #[serde(default)]
    pub filter_state: FilterState,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum SongLibraryConfig {
    V1(SongLibraryConfigV1),
}

impl Default for SongLibraryConfig {
    fn default() -> Self {
        Self::V1(SongLibraryConfigV1::default())
    }
}

impl SongLibraryConfig {
    pub fn song_directories(&self) -> &Vec<PathBuf> {
        match self {
            SongLibraryConfig::V1(v1) => &v1.song_directories,
        }
    }

    pub fn add_song_directory(&mut self, directory: PathBuf) {
        match self {
            SongLibraryConfig::V1(v1) => {
                if !v1.song_directories.contains(&directory) {
                    v1.song_directories.push(directory);
                }
            }
        }
    }

    pub fn remove_song_directory(&mut self, index: usize) {
        match self {
            SongLibraryConfig::V1(v1) => {
                if index < v1.song_directories.len() {
                    v1.song_directories.remove(index);
                }
            }
        }
    }

    pub fn set_song_directories(&mut self, directories: Vec<PathBuf>) {
        match self {
            SongLibraryConfig::V1(v1) => v1.song_directories = directories,
        }
    }

    pub fn sort_preference(&self) -> SortPreference {
        match self {
            SongLibraryConfig::V1(v1) => v1.sort_preference,
        }
    }

    pub fn set_sort_preference(&mut self, pref: SortPreference) {
        match self {
            SongLibraryConfig::V1(v1) => v1.sort_preference = pref,
        }
    }

    pub fn filter_state(&self) -> &FilterState {
        match self {
            SongLibraryConfig::V1(v1) => &v1.filter_state,
        }
    }

    pub fn set_filter_state(&mut self, filter: FilterState) {
        match self {
            SongLibraryConfig::V1(v1) => v1.filter_state = filter,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
pub struct PianoThemeConfigV1 {
    /// Name of the selected theme
    #[serde(default = "default_piano_theme_name")]
    pub theme_name: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub enum PianoThemeConfig {
    V1(PianoThemeConfigV1),
}

impl Default for PianoThemeConfig {
    fn default() -> Self {
        Self::V1(PianoThemeConfigV1::default())
    }
}

impl Default for PianoThemeConfigV1 {
    fn default() -> Self {
        Self {
            theme_name: default_piano_theme_name(),
        }
    }
}

fn default_piano_theme_name() -> String {
    "Modern".to_string()
}

impl PianoThemeConfig {
    pub fn theme_name(&self) -> &str {
        match self {
            PianoThemeConfig::V1(v1) => &v1.theme_name,
        }
    }

    pub fn set_theme_name(&mut self, name: String) {
        match self {
            PianoThemeConfig::V1(v1) => v1.theme_name = name,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum RoomV1 {
    Dry,
    #[default]
    SmallRoom,
    Hall,
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TouchV1 {
    Soft,
    #[default]
    Normal,
    Hard,
    Fixed,
}

pub const A4_MIN_HZ: f32 = 430.0;
pub const A4_MAX_HZ: f32 = 450.0;
pub const TRIM_MIN_DB: f32 = -12.0;
pub const TRIM_MAX_DB: f32 = 6.0;

fn default_a4_hz() -> f32 {
    440.0
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub struct ToneV1 {
    #[serde(default)]
    pub room: RoomV1,
    #[serde(default)]
    pub touch: TouchV1,
    #[serde(default = "default_a4_hz")]
    pub a4_hz: f32,
    #[serde(default)]
    pub trim_db: f32,
}

impl Default for ToneV1 {
    fn default() -> Self {
        Self {
            room: RoomV1::default(),
            touch: TouchV1::default(),
            a4_hz: default_a4_hz(),
            trim_db: 0.0,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct BankSelectionV1 {
    pub path: PathBuf,
    #[serde(default)]
    pub bank: u16,
    #[serde(default)]
    pub program: u16,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct SoundConfigV1 {
    #[serde(default)]
    pub selection: Option<BankSelectionV1>,
    /// Keyed by full bank path string.
    #[serde(default)]
    pub tones: BTreeMap<String, ToneV1>,
    #[serde(default)]
    pub show_all_instruments: bool,
    /// Touch of a bank that has no tone yet: carries the legacy velocity flag.
    #[serde(default)]
    pub default_touch: TouchV1,
}

pub fn tone_key(path: &Path) -> String {
    path.to_string_lossy().into_owned()
}

impl SoundConfigV1 {
    /// Builds the initial sound settings from the legacy synth section.
    pub fn migrate_from(synth: &SynthConfig) -> Self {
        let mut out = Self {
            default_touch: if synth.velocity_enabled() {
                TouchV1::Normal
            } else {
                TouchV1::Fixed
            },
            ..Self::default()
        };
        if let Some(path) = synth.soundfont_path() {
            out.selection = Some(BankSelectionV1 {
                path: path.clone(),
                bank: 0,
                program: 0,
            });
            let tone = ToneV1 {
                touch: out.default_touch,
                ..ToneV1::default()
            };
            out.tones.insert(tone_key(path), tone);
        }
        out
    }
}

/// Chooses which bank file to load. A selected file that no longer exists
/// falls back to the bundled bank and reports its file name; the config
/// entry itself is never touched.
pub fn resolve_selection(
    sel: Option<&BankSelectionV1>,
    exists: impl Fn(&Path) -> bool,
    bundled: Option<PathBuf>,
) -> (Option<PathBuf>, Option<String>) {
    match sel {
        Some(s) if exists(&s.path) => (Some(s.path.clone()), None),
        Some(s) => {
            let name = s
                .path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| s.path.to_string_lossy().into_owned());
            (bundled, Some(name))
        }
        None => (bundled, None),
    }
}
