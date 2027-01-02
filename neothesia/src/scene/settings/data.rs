//! The Settings page's pure state: the sections, their copy, and which interactions leave the page.

use crate::community::share::ShareTarget;
use light_plugins::LightPlugin;

use super::plugins::PluginsView;
use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use ::devices::mic::MicStatus;
use ::devices::{DeviceId, DeviceInfo, DeviceKind, DeviceSettings, MIC_ID};
use neothesia_core::config::{
    ColourModeV1, ComputerKeyboardChoice, ComputerKeyboardLayout, Config, KeyNames, LumiSettingsV1,
    MicSettingsV1, NoteColours, NoteView, OctaveModeV1, ToneV1,
};
use neothesia_core::design::studio::ThemeKind;

use crate::NeothesiaEvent;
use crate::note_style::NoteStyle;
use crate::render::ply::piano_keyboard::KeyboardTheme;
use crate::settings::SettingsInteraction;
use crate::ui::kit::icon::Icon;
use crate::ui::shell::DeviceStatus;

/// One entry of the inner list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SettingsSection {
    #[default]
    General,
    Appearance,
    Devices,
    Midi,
    Audio,
    PianoSound,
    SongFolders,
    Community,
    Profiles,
    Accessibility,
    About,
}

impl SettingsSection {
    pub const ALL: [Self; 11] = [
        Self::General,
        Self::Appearance,
        Self::Devices,
        Self::Midi,
        Self::Audio,
        Self::PianoSound,
        Self::SongFolders,
        Self::Community,
        Self::Profiles,
        Self::Accessibility,
        Self::About,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Appearance => "Appearance",
            Self::Devices => "Devices",
            Self::Midi => "MIDI",
            Self::Audio => "Audio",
            Self::PianoSound => "Piano sound",
            Self::SongFolders => crate::wording::words().songs_section,
            Self::Community => "Community",
            Self::Profiles => "Local profiles",
            Self::Accessibility => "Accessibility",
            Self::About => "About",
        }
    }

    pub fn icon(self) -> Icon {
        match self {
            Self::General => Icon::Settings,
            Self::Appearance => Icon::Palette,
            Self::Devices => Icon::Keys,
            Self::Midi => Icon::Plug,
            Self::Audio => Icon::Speaker,
            Self::PianoSound => Icon::Music,
            Self::SongFolders => crate::wording::words().source_icon,
            Self::Community => Icon::Community,
            Self::Profiles => Icon::Profile,
            Self::Accessibility => Icon::Accessibility,
            Self::About => Icon::Info,
        }
    }
}

/// The line under a section's title.
pub fn section_description(s: SettingsSection) -> &'static str {
    match s {
        SettingsSection::General => "Your setup at a glance. Each row opens its section.",
        SettingsSection::Appearance => "How Sonicthesia and the piano look.",
        SettingsSection::Devices => {
            "Choose which keyboards are used and whether they make sound. A keyboard you plug in appears here."
        }
        SettingsSection::Midi => "Where your notes go, and how key pressure shapes the sound.",
        SettingsSection::Audio => "Volumes of the built-in synth.",
        SettingsSection::PianoSound => {
            "Pick a sound bank and instrument, then shape its tone. Tone is saved for each bank."
        }
        SettingsSection::SongFolders => crate::wording::words().songs_section_help,
        SettingsSection::Community => crate::wording::here(
            "Your Community account on this computer.",
            "Your Community account in this browser.",
        ),
        SettingsSection::Profiles => {
            "Separate local player data on this device. Sound banks and MIDI instrument banks are shared."
        }
        SettingsSection::Accessibility => "Make Sonicthesia easier to see and use.",
        SettingsSection::About => crate::wording::words().about_help,
    }
}

/// Opening these sections lists the audio and MIDI hardware again.
pub fn reads_hardware(s: SettingsSection) -> bool {
    matches!(s, SettingsSection::Devices | SettingsSection::Midi)
}

/// The event an interaction sends the app to, for those that leave the page.
pub fn leave_event(interaction: &SettingsInteraction) -> Option<NeothesiaEvent> {
    match interaction {
        // Back, like Escape, resumes a song that was paused into Settings.
        SettingsInteraction::Back => Some(NeothesiaEvent::ResumeFromSettings),
        SettingsInteraction::CalibrateMicrophone => Some(NeothesiaEvent::ShowMicCalibration),
        SettingsInteraction::RunSetup => Some(NeothesiaEvent::ShowFirstRun),
        SettingsInteraction::LightPluginEdit(key) => {
            Some(NeothesiaEvent::ShowLightPluginEditor { key: key.clone() })
        }
        SettingsInteraction::ShareLightPlugin(key) => Some(NeothesiaEvent::ShareToCommunity(
            ShareTarget::LightPlugin(key.clone()),
        )),
        SettingsInteraction::GetLightPlugins => Some(NeothesiaEvent::ShowCommunityPlugins),
        SettingsInteraction::AddPlaces => Some(NeothesiaEvent::ShowCommunity),
        SettingsInteraction::GetSpaceBack => Some(NeothesiaEvent::ShowGetSpaceBack),
        _ => None,
    }
}

/// The piano themes the page offers, in tile order. Stored names that are aliases of these
/// keep resolving (see [`piano_theme_index`]).
pub const PIANO_THEMES: [&str; 5] = ["Classic", "Modern", "Rainbow", "Neon", "Pastel"];

/// The text sizes, in segment order.
pub const TEXT_SCALES: [u16; 3] = [100, 115, 130];

/// Which tile a stored piano theme name selects: the five names themselves and the aliases of
/// the old cards. `None` for a name that is none of them.
pub fn piano_theme_index(name: &str) -> Option<usize> {
    let theme = KeyboardTheme::get_theme(name)?;
    PIANO_THEMES.iter().position(|t| *t == theme.name)
}

/// The segment of a text size: 100, 115 or 130; anything else reads as 100.
pub fn text_scale_index(pct: u16) -> usize {
    TEXT_SCALES.iter().position(|s| *s == pct).unwrap_or(0)
}

pub fn theme_label(theme: ThemeKind) -> &'static str {
    match theme {
        ThemeKind::Dark => "Dark",
        ThemeKind::Light => "Light",
        ThemeKind::HighContrast => "High contrast",
    }
}

/// The theme the player chose (`dark` when the stored id is unknown).
pub fn chosen_theme(config: &Config) -> ThemeKind {
    ThemeKind::from_id(config.ui_theme()).unwrap_or_default()
}

/// A path with the home folder shown as `~`.
pub fn home_relative(path: &Path, home: Option<&Path>) -> String {
    match home.and_then(|h| path.strip_prefix(h).ok()) {
        Some(rest) if rest.as_os_str().is_empty() => "~".to_string(),
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// One of the player's song folders: its name, and its path with `~` for the home folder.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FolderRowView {
    pub name: String,
    pub path: String,
}

impl FolderRowView {
    pub fn new(path: &Path, home: Option<&Path>) -> Self {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |n| n.to_string_lossy().into_owned(),
        );
        Self {
            name,
            path: home_relative(path, home),
        }
    }
}

/// A folder the library always scans besides the player's own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BuiltIn {
    Downloads,
    Recordings,
}

/// The built-in folders that are scanned but not among the player's `configured` ones, in the
/// order of [`BuiltIn`]. `scanned` is everything the scan covers.
pub fn built_in_folders(
    scanned: &[PathBuf],
    configured: &[PathBuf],
    downloads: Option<&Path>,
    recordings: Option<&Path>,
) -> Vec<BuiltIn> {
    let extra = |dir: Option<&Path>| {
        dir.is_some_and(|d| scanned.iter().any(|s| s == d) && !configured.iter().any(|c| c == d))
    };
    [
        (BuiltIn::Downloads, downloads),
        (BuiltIn::Recordings, recordings),
    ]
    .into_iter()
    .filter(|(_, dir)| extra(*dir))
    .map(|(kind, _)| kind)
    .collect()
}

/// What the Library scan card shows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScanView {
    Idle {
        songs: Option<usize>,
    },
    Running {
        done: usize,
        total: usize,
        folder: String,
    },
}

impl Default for ScanView {
    fn default() -> Self {
        ScanView::Idle { songs: None }
    }
}

/// The scan card's state: running when a scan is (it may not have reported yet), otherwise the
/// song count.
pub fn scan_view(
    progress: Option<&crate::song_library::ScanProgress>,
    running: bool,
    songs: Option<usize>,
) -> ScanView {
    match progress {
        Some(p) => ScanView::Running {
            done: p.done,
            total: p.total,
            folder: p.folder.clone(),
        },
        None if running => ScanView::Running {
            done: 0,
            total: 0,
            folder: String::new(),
        },
        None => ScanView::Idle { songs },
    }
}

/// "148 songs in your library"; "Your library" while the count is unknown.
pub fn songs_title(songs: Option<usize>) -> String {
    match songs {
        Some(1) => "1 song in your library".to_string(),
        Some(n) => format!(
            "{} songs in your library",
            crate::scoring::run_summary::group_thousands(n as u64)
        ),
        None => "Your library".to_string(),
    }
}

/// "312 of 1,040 files · Practice pieces"; before the first report, "Looking for songs…".
pub fn scan_caption(done: usize, total: usize, folder: &str) -> String {
    use crate::scoring::run_summary::group_thousands;
    if total == 0 {
        return "Looking for songs\u{2026}".to_string();
    }
    let files = format!(
        "{} of {} files",
        group_thousands(done as u64),
        group_thousands(total as u64)
    );
    if folder.is_empty() {
        files
    } else {
        format!("{files} \u{b7} {folder}")
    }
}

/// How far the scan is, from 0 to 1.
pub fn scan_fraction(done: usize, total: usize) -> f32 {
    if total == 0 {
        0.0
    } else {
        (done as f32 / total as f32).clamp(0.0, 1.0)
    }
}

/// What Settings > Community shows: no server in this build, or this computer's account.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum CommunityView {
    #[default]
    Unavailable,
    Available(AccountView),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AccountView {
    /// The address of the local development server, when the game runs against one.
    pub local_server: Option<String>,
    pub nickname: Option<String>,
    /// Minutes left for audio transcription, once the server has said.
    pub minutes: Option<i64>,
    pub share_scores: bool,
    /// There is a key on this computer, so its account can be forgotten.
    pub has_key: bool,
    /// A new recovery code while it is shown.
    pub code: Option<String>,
    pub code_busy: bool,
    /// The space, devices and data cards; only with an account.
    pub space: Option<Box<super::my_space::SpaceView>>,
}

/// One row of General's "At a glance" card: a setting's current value, opening its section.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GlanceRow {
    pub section: SettingsSection,
    pub icon: Icon,
    pub title: &'static str,
    pub value: String,
}

fn plural(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// The four rows of "At a glance". `output` is the chosen sound output (`None` is the built-in
/// synth), `bank` the name of the chosen instrument, `songs` the library count when known.
#[allow(clippy::too_many_arguments)]
pub fn glance_rows(
    device: &DeviceStatus,
    output: Option<&str>,
    bank: Option<&str>,
    theme: ThemeKind,
    piano_theme: &str,
    folders: usize,
    songs: Option<usize>,
) -> Vec<GlanceRow> {
    let keyboard = if device.connected {
        format!("{} \u{b7} connected", device.name)
    } else {
        "No keyboard".to_string()
    };
    let synth = output.is_none_or(|o| o == "Buildin Synth");
    let sound = match (synth, bank, output) {
        (true, Some(bank), _) => format!("Built-in synth \u{b7} {bank}"),
        (true, None, _) => "Built-in synth".to_string(),
        (false, _, Some(name)) => name.to_string(),
        (false, _, None) => String::new(),
    };
    let piano = piano_theme_index(piano_theme).map_or(piano_theme, |i| PIANO_THEMES[i]);
    let folder_count = match (folders, songs) {
        (_, songs) if !platform::caps().folders => {
            songs.map_or_else(String::new, |n| plural(n, "song", "songs"))
        }
        (0, _) => "No folders".to_string(),
        (n, Some(m)) => format!(
            "{} \u{b7} {}",
            plural(n, "folder", "folders"),
            plural(m, "song", "songs")
        ),
        (n, None) => plural(n, "folder", "folders"),
    };
    vec![
        GlanceRow {
            section: SettingsSection::Devices,
            icon: Icon::Keys,
            title: "Keyboard",
            value: keyboard,
        },
        GlanceRow {
            section: if synth {
                SettingsSection::PianoSound
            } else {
                SettingsSection::Midi
            },
            icon: Icon::Music,
            title: "Sound",
            value: sound,
        },
        GlanceRow {
            section: SettingsSection::Appearance,
            icon: Icon::Palette,
            title: "Theme",
            value: format!("{} \u{b7} piano theme {piano}", theme_label(theme)),
        },
        GlanceRow {
            section: SettingsSection::SongFolders,
            icon: crate::wording::words().source_icon,
            title: crate::wording::words().songs_section,
            value: folder_count,
        },
    ]
}

/// A keyboard as the Devices list shows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRowView {
    pub id: DeviceId,
    pub name: String,
    /// The connection under the name. The backend does not say USB or Bluetooth, so this is
    /// "MIDI" for now.
    pub kind: String,
    /// "Lights" and "Pressure", for the keyboards that have them.
    pub caps: Vec<&'static str>,
    pub connected: bool,
    pub enabled: bool,
    /// The Game sound toggle; shown only while the keyboard is used.
    pub game_sound: Option<bool>,
    pub lumi: bool,
    /// The stored settings, so a toggle changes one flag and keeps the other.
    pub settings: DeviceSettings,
}

/// The keyboards of the Devices list: connected ones first, then the absent ones, each by
/// name. The microphone has its own card.
pub fn device_rows(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> Vec<DeviceRowView> {
    let mut sorted: Vec<_> = devices
        .iter()
        .filter(|(info, _, _)| info.kind != DeviceKind::Microphone)
        .collect();
    sorted.sort_by(|a, b| (!a.2, &a.0.name, &a.0.id.0).cmp(&(!b.2, &b.0.name, &b.0.id.0)));
    sorted
        .into_iter()
        .map(|(info, settings, connected)| {
            let mut caps = Vec::new();
            if info.capabilities.lights {
                caps.push("Lights");
            }
            if info.capabilities.pressure {
                caps.push("Pressure");
            }
            DeviceRowView {
                id: info.id.clone(),
                name: info.name.clone(),
                kind: "MIDI".to_string(),
                caps,
                connected: *connected,
                enabled: settings.enabled,
                game_sound: settings.enabled.then_some(settings.game_sound),
                lumi: info.kind == DeviceKind::Lumi,
                settings: *settings,
            }
        })
        .collect()
}

/// Where a level of `db` dBFS stands on the -60..0 dB meter, as 0..=1.
pub fn meter_level(db: f32) -> f32 {
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

/// A decibel value with a real minus sign and an explicit plus: "-18 dB", "+2 dB", "0 dB".
pub fn signed_db(db: f32) -> String {
    match db.round() as i32 {
        0 => "0 dB".to_string(),
        n if n < 0 => format!("\u{2212}{} dB", -n),
        n => format!("+{n} dB"),
    }
}

/// What the microphone's calibration says: its delay and noise level, or that there is none.
pub fn calibration_label(mic: &MicSettingsV1) -> String {
    if mic.calibrated {
        format!(
            "Delay {:.0} ms \u{b7} noise {}",
            mic.latency_ms,
            signed_db(mic.noise_floor_db)
        )
    } else {
        "Not calibrated".to_string()
    }
}

/// The stored name of the built-in synth.
pub const SYNTH_OUTPUT: &str = "Buildin Synth";
const NO_OUTPUT: &str = "No Output";

/// A stored output name as Settings shows it. The stored string never changes.
pub fn output_label(name: &str) -> String {
    if name == SYNTH_OUTPUT {
        "Built-in synth".to_string()
    } else {
        name.to_string()
    }
}

/// The chosen output when it is a MIDI port: not the synth and not "No Output".
pub fn midi_output(output: Option<&str>) -> Option<&str> {
    output.filter(|o| *o != SYNTH_OUTPUT && *o != NO_OUTPUT)
}

/// The piano range presets: lowest note, highest note and the segment label.
pub const RANGE_PRESETS: [(u8, u8, &str); 4] = [
    (21, 108, "88"),
    (28, 103, "76"),
    (36, 96, "61"),
    (36, 84, "49"),
];

/// The segment of a preset range; `None` for any other.
pub fn range_preset(range: RangeInclusive<u8>) -> Option<usize> {
    RANGE_PRESETS
        .iter()
        .position(|(lo, hi, _)| *range.start() == *lo && *range.end() == *hi)
}

/// "A0 to C8 \u{b7} 88 keys" for a preset, "Custom: E1\u{2013}G7" for anything else.
pub fn range_caption(range: &RangeInclusive<u8>, style: &NoteStyle) -> String {
    let note_name = |note| style.text_with_octave(note);
    let (lo, hi) = (*range.start(), *range.end());
    if range_preset(range.clone()).is_some() {
        format!(
            "{} to {} \u{b7} {} keys",
            note_name(lo),
            note_name(hi),
            u16::from(hi) - u16::from(lo) + 1
        )
    } else {
        format!("Custom: {}\u{2013}{}", note_name(lo), note_name(hi))
    }
}

/// The options of the microphone input select: "System default", the inputs, and the stored
/// input when it is not plugged in. With the index of the one in use.
pub fn mic_input_options(inputs: &[String], current: Option<&str>) -> (Vec<String>, usize) {
    let mut names = vec!["System default".to_string()];
    names.extend(inputs.iter().cloned());
    let selected = match current {
        None => 0,
        Some(c) => names.iter().position(|n| n == c).unwrap_or_else(|| {
            names.push(c.to_string());
            names.len() - 1
        }),
    };
    (names, selected)
}

/// The stored input for option `index` of [`mic_input_options`]: `None` is the system default.
pub fn mic_input_value(names: &[String], index: usize) -> Option<String> {
    if index == 0 {
        None
    } else {
        names.get(index).cloned()
    }
}

/// The options of the output select, as labels, with the index of the chosen one. `outputs`
/// are the stored names; a stored output that is not found is still shown, last.
pub fn output_options(outputs: &[String], current: Option<&str>) -> (Vec<String>, usize) {
    let mut labels: Vec<String> = outputs.iter().map(|o| output_label(o)).collect();
    let chosen = current.unwrap_or(SYNTH_OUTPUT);
    let selected = outputs.iter().position(|o| o == chosen).unwrap_or_else(|| {
        labels.push(output_label(chosen));
        labels.len() - 1
    });
    (labels, selected)
}

pub fn octave_labels() -> [&'static str; 2] {
    ["Auto (follows the music)", "Manual (shift on the LUMI)"]
}

pub fn octave_index(mode: OctaveModeV1) -> usize {
    match mode {
        OctaveModeV1::Auto => 0,
        OctaveModeV1::Manual => 1,
    }
}

pub fn octave_from_index(index: usize) -> OctaveModeV1 {
    if index == 1 {
        OctaveModeV1::Manual
    } else {
        OctaveModeV1::Auto
    }
}

/// The light colour choices; the first leaves the device's own colours alone.
pub fn colour_labels() -> [&'static str; 5] {
    [
        "Device default",
        "Rainbow",
        "Single colour",
        "Piano",
        "Night",
    ]
}

pub fn colour_index(mode: Option<ColourModeV1>) -> usize {
    match mode {
        None => 0,
        Some(ColourModeV1::Rainbow) => 1,
        Some(ColourModeV1::Single) => 2,
        Some(ColourModeV1::Piano) => 3,
        Some(ColourModeV1::Night) => 4,
    }
}

pub fn colour_from_index(index: usize) -> Option<ColourModeV1> {
    [
        None,
        Some(ColourModeV1::Rainbow),
        Some(ColourModeV1::Single),
        Some(ColourModeV1::Piano),
        Some(ColourModeV1::Night),
    ]
    .get(index)
    .copied()
    .flatten()
}

/// "1.5 s" for the LUMI hint lead time.
pub fn hint_lead_label(ms: u16) -> String {
    format!("{:.1} s", f32::from(ms) / 1000.0)
}

/// The microphone card's state.
#[derive(Clone, Debug, PartialEq)]
pub struct MicView {
    /// Whether the microphone is used (its game sound flag is kept as stored).
    pub device: DeviceSettings,
    pub settings: MicSettingsV1,
    pub status: MicStatus,
    pub level_db: f32,
    /// The input devices found when the section was shown.
    pub inputs: Vec<String>,
}

impl Default for MicView {
    fn default() -> Self {
        Self {
            device: DeviceSettings {
                enabled: false,
                game_sound: true,
            },
            settings: MicSettingsV1::default(),
            status: MicStatus::Off,
            level_db: -90.0,
            inputs: Vec::new(),
        }
    }
}

/// An enabled LUMI whose options are open.
#[derive(Clone, Debug, PartialEq)]
pub struct LumiView {
    pub id: DeviceId,
    pub name: String,
    pub settings: LumiSettingsV1,
}

/// What the scene reads from the hardware (outside `render`) for the Devices, MIDI and
/// Audio sections.
#[derive(Clone, Debug)]
pub struct Live {
    pub devices: Vec<(DeviceInfo, DeviceSettings, bool)>,
    pub mic_status: MicStatus,
    pub mic_level_db: f32,
    pub mic_inputs: Vec<String>,
    /// The stored names of the sound outputs.
    pub outputs: Vec<String>,
    /// The LUMI whose options the page shows, if any.
    pub lumi_open: Option<DeviceId>,
    /// The home folder, shown as `~` in paths.
    pub home: Option<PathBuf>,
    pub built_in: Vec<BuiltIn>,
    /// In a browser, the songs added and their size in bytes, shown instead of folders.
    pub browser_songs: Option<(usize, u64)>,
    pub scan: ScanView,
    pub community: CommunityView,
    /// The Light plug-ins page, when open: the plug-ins and whether there is a server.
    pub plugins: Option<(Vec<(String, LightPlugin)>, bool)>,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            devices: Vec::new(),
            mic_status: MicStatus::Off,
            mic_level_db: -90.0,
            mic_inputs: Vec::new(),
            outputs: Vec::new(),
            lumi_open: None,
            home: None,
            built_in: Vec::new(),
            browser_songs: None,
            scan: ScanView::default(),
            community: CommunityView::default(),
            plugins: None,
        }
    }
}

/// What Piano sound shows of the config: the chosen instrument and its bank's tone.
#[derive(Clone, Debug, Default)]
pub struct PianoValues {
    /// The chosen bank file, its bank number and its program.
    pub selection: Option<(PathBuf, u16, u16)>,
    /// The tone saved for the chosen bank (the default one without a choice).
    pub tone: ToneV1,
    pub show_all: bool,
}

impl PianoValues {
    pub fn read(config: &Config) -> Self {
        let selection = config
            .bank_selection()
            .map(|s| (s.path.clone(), s.bank, s.program));
        let tone = selection
            .as_ref()
            .map(|(path, ..)| config.tone_for(path))
            .unwrap_or_default();
        Self {
            selection,
            tone,
            show_all: config.sound().show_all_instruments,
        }
    }
}

/// What the sections show, read from the config and the devices outside `render`.
#[derive(Clone, Debug, Default)]
pub struct Values {
    pub theme: ThemeKind,
    pub follow_system: bool,
    /// The stored piano theme name.
    pub piano_theme: String,
    /// How notes are named and coloured.
    pub note_style: NoteStyle,
    /// Which keys carry their name.
    pub key_names: KeyNames,
    /// Whether names are written on the falling notes.
    pub note_labels: bool,
    /// How the notes are shown in play.
    pub note_view: NoteView,
    pub reduce_motion: bool,
    pub text_scale: u16,
    pub glance: Vec<GlanceRow>,
    /// Where the settings file is, with `~` for the home folder.
    pub settings_file: String,
    /// Local profiles available on this device.
    pub profiles: Vec<crate::profiles::PlayerCard>,
    /// ID of the profile now playing.
    pub active_profile_id: String,
    pub devices: Vec<DeviceRowView>,
    pub mic: MicView,
    /// The LUMI whose options are open; the Devices section shows them instead of the list.
    pub lumi: Option<LumiView>,
    pub use_computer_keyboard: bool,
    /// Match the detected layout, or the one chosen by hand.
    pub computer_choice: ComputerKeyboardChoice,
    /// The layout learned from key presses, if any.
    pub detected_layout: Option<ComputerKeyboardLayout>,
    /// The stored sound output; `None` is the built-in synth.
    pub output: Option<String>,
    pub outputs: Vec<String>,
    pub audio_gain: f32,
    pub playback_gain: f32,
    pub velocity_enabled: bool,
    pub velocity_min: f32,
    pub pressure_sensitivity: f32,
    /// The lowest and highest note of the piano range.
    pub piano_range: (u8, u8),
    pub piano: PianoValues,
    pub folders: Vec<FolderRowView>,
    pub built_in: Vec<BuiltIn>,
    /// As [`Live::browser_songs`].
    pub browser_songs: Option<(usize, u64)>,
    pub scan: ScanView,
    pub community: CommunityView,
    /// The Light plug-ins page shown instead of the Devices list.
    pub plugins: Option<PluginsView>,
}

impl Values {
    /// The layout whose letters the caps show.
    pub fn computer_layout(&self) -> ComputerKeyboardLayout {
        self.computer_choice.resolve(self.detected_layout)
    }

    pub fn read(
        config: &Config,
        glance: Vec<GlanceRow>,
        settings_file: String,
        live: Live,
    ) -> Self {
        let mic_device = live
            .devices
            .iter()
            .find(|(info, _, _)| info.kind == DeviceKind::Microphone)
            .map_or(
                DeviceSettings {
                    enabled: false,
                    game_sound: true,
                },
                |(_, s, _)| *s,
            );
        let lumi = live.lumi_open.as_ref().and_then(|id| {
            let (info, _, _) = live.devices.iter().find(|(info, s, _)| {
                info.id == *id && info.kind == DeviceKind::Lumi && s.enabled
            })?;
            Some(LumiView {
                id: id.clone(),
                name: info.name.clone(),
                settings: config.lumi_settings(&id.0).cloned().unwrap_or_default(),
            })
        });
        let range = config.piano_range();
        let plugins = live
            .plugins
            .as_ref()
            .map(|(list, get_more)| PluginsView::read(config, &live.devices, list, *get_more));
        Self {
            plugins,
            theme: chosen_theme(config),
            follow_system: config.follow_system_theme(),
            piano_theme: config.piano_theme_name().to_string(),
            note_style: NoteStyle::from_config(config),
            key_names: config.key_names(),
            note_labels: config.note_labels(),
            note_view: config.note_view(),
            reduce_motion: config.reduce_motion(),
            text_scale: config.text_scale(),
            glance,
            settings_file,
            profiles: Vec::new(),
            active_profile_id: "default".into(),
            devices: device_rows(&live.devices),
            mic: MicView {
                device: mic_device,
                settings: config.mic_settings(MIC_ID).cloned().unwrap_or_default(),
                status: live.mic_status,
                level_db: live.mic_level_db,
                inputs: live.mic_inputs,
            },
            lumi,
            use_computer_keyboard: config.use_computer_keyboard(),
            computer_choice: config.computer_keyboard_choice(),
            detected_layout: config.detected_keyboard_layout(),
            output: config.output().map(str::to_string),
            outputs: live.outputs,
            audio_gain: config.audio_gain(),
            playback_gain: config.playback_gain(),
            velocity_enabled: config.velocity_enabled(),
            velocity_min: config.velocity_min(),
            pressure_sensitivity: config.pressure_sensitivity(),
            piano_range: (*range.start(), *range.end()),
            piano: PianoValues::read(config),
            folders: config
                .song_directories()
                .iter()
                .map(|d| FolderRowView::new(d, live.home.as_deref()))
                .collect(),
            built_in: live.built_in,
            browser_songs: live.browser_songs,
            scan: live.scan,
            community: live.community,
        }
    }
}

/// Applies a choice of this page to the config. `replaced` is the theme High contrast took the
/// place of, so turning it off can bring it back. Returns whether the config changed, which
/// the caller then saves and applies to the devices.
pub fn apply(
    config: &mut Config,
    replaced: &mut Option<ThemeKind>,
    interaction: &SettingsInteraction,
) -> bool {
    match interaction {
        SettingsInteraction::UiThemeSelected(kind) => {
            let current = chosen_theme(config);
            *replaced = (*kind == ThemeKind::HighContrast && current != ThemeKind::HighContrast)
                .then_some(current);
            config.set_ui_theme(kind.id().to_string());
        }
        SettingsInteraction::HighContrast(on) => {
            let current = chosen_theme(config);
            let next = match (*on, current == ThemeKind::HighContrast) {
                (true, true) | (false, false) => return false,
                (true, false) => {
                    *replaced = Some(current);
                    ThemeKind::HighContrast
                }
                (false, true) => replaced
                    .take()
                    .filter(|k| *k != ThemeKind::HighContrast)
                    .unwrap_or_default(),
            };
            config.set_ui_theme(next.id().to_string());
        }
        SettingsInteraction::FollowSystemTheme(on) => config.set_follow_system_theme(*on),
        SettingsInteraction::ReduceMotion(on) => config.set_reduce_motion(*on),
        SettingsInteraction::TextScale(pct) => config.set_text_scale(*pct),
        SettingsInteraction::PianoThemeSelected(name) => {
            config.set_piano_theme_name(name.clone());
            // Otherwise the pick would seem to do nothing while notes are coloured by hand.
            config.set_note_colours(NoteColours::PianoTheme);
        }
        SettingsInteraction::NoteNamingSelected(naming) => config.set_note_naming(*naming),
        SettingsInteraction::AccidentalsSelected(a) => config.set_accidentals(*a),
        SettingsInteraction::KeyNamesSelected(names) => config.set_key_names(*names),
        SettingsInteraction::FallingNoteNames(on) => config.set_note_labels(*on),
        SettingsInteraction::NoteColoursSelected(colours) => config.set_note_colours(*colours),
        SettingsInteraction::NoteViewSelected(view) => config.set_note_view(*view),
        SettingsInteraction::PianoRangeChanged(lo, hi) => {
            config.set_piano_range_start(*lo);
            config.set_piano_range_end(*hi);
        }
        SettingsInteraction::UseComputerKeyboard(on) => config.set_use_computer_keyboard(*on),
        SettingsInteraction::ComputerKeyboardChoice(choice) => {
            config.set_computer_keyboard_choice(*choice)
        }
        SettingsInteraction::AudioGainChanged(gain) => config.set_audio_gain(*gain),
        SettingsInteraction::ResetSettings => {
            config.reset_settings();
            *replaced = None;
        }
        _ => return false,
    }
    true
}

/// The gain the output connection takes right away after `interaction` was applied to
/// `config`: the stored main volume, for a change of it.
pub fn live_audio_gain(interaction: &SettingsInteraction, config: &Config) -> Option<f32> {
    matches!(interaction, SettingsInteraction::AudioGainChanged(_)).then(|| config.audio_gain())
}

/// The web pages About opens.
pub const LICENCE_URL: &str = "https://www.gnu.org/licenses/gpl-3.0.html";
pub const FONT_LICENCE_URL: &str = "https://openfontlicense.org";
pub const PROJECT_URL: &str = "https://github.com/cazzoo/Sonicthesia";

#[cfg(test)]
mod tests {
    use ::devices::Capabilities;

    use super::*;

    #[test]
    fn picking_a_piano_theme_colours_the_notes_with_it() {
        let mut config = Config::for_tests();
        config.set_note_colours(NoteColours::PerNote);
        let picked = SettingsInteraction::PianoThemeSelected("Modern".into());
        assert!(apply(&mut config, &mut None, &picked));
        assert_eq!(config.note_colours(), NoteColours::PianoTheme);
    }

    #[test]
    fn the_list_has_eleven_sections_in_the_spec_order() {
        let labels: Vec<_> = SettingsSection::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(
            labels,
            [
                "General",
                "Appearance",
                "Devices",
                "MIDI",
                "Audio",
                "Piano sound",
                "Song folders",
                "Community",
                "Local profiles",
                "Accessibility",
                "About"
            ]
        );
        assert_eq!(SettingsSection::default(), SettingsSection::General);
    }

    #[test]
    fn every_section_has_its_own_icon_and_a_description() {
        let icons: Vec<_> = SettingsSection::ALL.iter().map(|s| s.icon()).collect();
        for (i, a) in icons.iter().enumerate() {
            assert!(!icons[i + 1..].contains(a), "{a:?} is used twice");
        }
        assert_eq!(SettingsSection::Devices.icon(), Icon::Keys);
        for s in SettingsSection::ALL {
            assert!(section_description(s).ends_with('.'), "{s:?}");
        }
        assert_eq!(
            section_description(SettingsSection::General),
            "Your setup at a glance. Each row opens its section."
        );
    }

    #[test]
    fn only_devices_and_midi_list_hardware() {
        let on: Vec<_> = SettingsSection::ALL
            .into_iter()
            .filter(|s| reads_hardware(*s))
            .collect();
        assert_eq!(on, [SettingsSection::Devices, SettingsSection::Midi]);
    }

    #[test]
    fn back_setup_and_calibration_leave_the_page() {
        assert!(matches!(
            leave_event(&SettingsInteraction::Back),
            Some(NeothesiaEvent::ResumeFromSettings)
        ));
        assert!(matches!(
            leave_event(&SettingsInteraction::RunSetup),
            Some(NeothesiaEvent::ShowFirstRun)
        ));
        assert!(matches!(
            leave_event(&SettingsInteraction::CalibrateMicrophone),
            Some(NeothesiaEvent::ShowMicCalibration)
        ));
        assert!(leave_event(&SettingsInteraction::AudioGainChanged(0.5)).is_none());
    }

    fn device(connected: bool) -> DeviceStatus {
        DeviceStatus {
            name: "Digital Piano".into(),
            detail: String::new(),
            connected,
        }
    }

    #[test]
    fn the_glance_rows_read_the_current_setup() {
        let rows = glance_rows(
            &device(true),
            None,
            Some("Concert Grand"),
            ThemeKind::Dark,
            "Modern",
            2,
            Some(148),
        );
        let values: Vec<_> = rows.iter().map(|r| (r.title, r.value.as_str())).collect();
        assert_eq!(
            values,
            [
                ("Keyboard", "Digital Piano \u{b7} connected"),
                ("Sound", "Built-in synth \u{b7} Concert Grand"),
                ("Theme", "Dark \u{b7} piano theme Modern"),
                ("Song folders", "2 folders \u{b7} 148 songs"),
            ]
        );
        let sections: Vec<_> = rows.iter().map(|r| r.section).collect();
        assert_eq!(
            sections,
            [
                SettingsSection::Devices,
                SettingsSection::PianoSound,
                SettingsSection::Appearance,
                SettingsSection::SongFolders
            ]
        );
    }

    #[test]
    fn the_glance_rows_cover_no_keyboard_midi_out_and_one_folder() {
        let rows = glance_rows(
            &device(false),
            Some("IAC Bus 1"),
            None,
            ThemeKind::HighContrast,
            "dark_pro",
            1,
            Some(1),
        );
        assert_eq!(rows[0].value, "No keyboard");
        assert_eq!(rows[1].value, "IAC Bus 1");
        assert_eq!(rows[1].section, SettingsSection::Midi);
        assert_eq!(rows[2].value, "High contrast \u{b7} piano theme Modern");
        assert_eq!(rows[3].value, "1 folder \u{b7} 1 song");
        let synth = glance_rows(
            &device(true),
            Some("Buildin Synth"),
            None,
            ThemeKind::Light,
            "Neon",
            0,
            None,
        );
        assert_eq!(synth[1].value, "Built-in synth");
        assert_eq!(synth[3].value, "No folders");
        let unknown = glance_rows(&device(true), None, None, ThemeKind::Light, "Neon", 3, None);
        assert_eq!(unknown[3].value, "3 folders");
    }

    #[test]
    fn piano_theme_names_and_aliases_pick_their_tile() {
        for (i, name) in PIANO_THEMES.iter().enumerate() {
            assert_eq!(piano_theme_index(name), Some(i), "{name}");
        }
        for (alias, tile) in [
            ("sonic_obsidian", "Neon"),
            ("classic_light", "Classic"),
            ("dark_pro", "Modern"),
            ("high_contrast", "Rainbow"),
        ] {
            assert_eq!(
                piano_theme_index(alias),
                PIANO_THEMES.iter().position(|t| *t == tile),
                "{alias}"
            );
        }
        assert_eq!(piano_theme_index("Mystery"), None);
        assert_eq!(piano_theme_index(""), None);
    }

    #[test]
    fn the_text_size_segment_follows_the_percentage() {
        assert_eq!([100, 115, 130].map(text_scale_index), [0, 1, 2]);
        assert_eq!([0, 120, 200].map(text_scale_index), [0, 0, 0]);
    }

    #[test]
    fn paths_show_the_home_folder_as_a_tilde() {
        let home = Path::new("/Users/ada");
        let file = Path::new("/Users/ada/Library/Application Support/neothesia/settings.ron");
        assert_eq!(
            home_relative(file, Some(home)),
            "~/Library/Application Support/neothesia/settings.ron"
        );
        assert_eq!(home_relative(home, Some(home)), "~");
        assert_eq!(
            home_relative(Path::new("/etc/settings.ron"), Some(home)),
            "/etc/settings.ron"
        );
        assert_eq!(home_relative(file, None), file.display().to_string());
        assert_eq!(
            home_relative(Path::new("/Users/adam/x"), Some(home)),
            "/Users/adam/x"
        );
    }

    #[test]
    fn choosing_a_theme_stores_its_id() {
        let mut config = Config::for_tests();
        let mut replaced = None;
        assert!(apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::UiThemeSelected(ThemeKind::Light)
        ));
        assert_eq!(config.ui_theme(), "light");
        assert!(apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::FollowSystemTheme(true)
        ));
        assert!(config.follow_system_theme());
        assert!(apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::PianoThemeSelected("Neon".into())
        ));
        assert_eq!(config.piano_theme_name(), "Neon");
        assert!(apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::ReduceMotion(true)
        ));
        assert!(config.reduce_motion());
        assert!(!apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::PlaybackGainChanged(0.5)
        ));
    }

    #[test]
    fn high_contrast_off_restores_the_theme_it_replaced() {
        let mut config = Config::for_tests();
        let mut replaced = None;
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::UiThemeSelected(ThemeKind::Light),
        );
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::HighContrast(true),
        );
        assert_eq!(config.ui_theme(), "high_contrast");
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::HighContrast(false),
        );
        assert_eq!(config.ui_theme(), "light");
        // The same through the Appearance tile.
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::UiThemeSelected(ThemeKind::HighContrast),
        );
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::HighContrast(false),
        );
        assert_eq!(config.ui_theme(), "light");
        // Nothing remembered (after a restart): back to Dark.
        let mut fresh = Config::for_tests();
        fresh.set_ui_theme("high_contrast".into());
        apply(
            &mut fresh,
            &mut None,
            &SettingsInteraction::HighContrast(false),
        );
        assert_eq!(fresh.ui_theme(), "dark");
        // Picking another theme while High contrast is on forgets the old one.
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::HighContrast(true),
        );
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::UiThemeSelected(ThemeKind::Dark),
        );
        apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::HighContrast(false),
        );
        assert_eq!(config.ui_theme(), "dark");
    }

    #[test]
    fn the_text_size_is_stored() {
        let mut config = Config::for_tests();
        apply(&mut config, &mut None, &SettingsInteraction::TextScale(130));
        assert_eq!(config.text_scale(), 130);
    }

    #[test]
    fn reset_returns_the_choices_to_defaults_and_keeps_the_folders() {
        let mut config = Config::for_tests();
        config.add_song_directory("/music/practice".into());
        config.set_ui_theme("light".into());
        config.set_text_scale(130);
        config.set_reduce_motion(true);
        let mut replaced = Some(ThemeKind::Light);
        assert!(apply(
            &mut config,
            &mut replaced,
            &SettingsInteraction::ResetSettings
        ));
        assert_eq!(config.ui_theme(), Config::for_tests().ui_theme());
        assert_eq!(config.text_scale(), 100);
        assert!(!config.reduce_motion());
        assert_eq!(
            config.song_directories(),
            [std::path::PathBuf::from("/music/practice")]
        );
        assert_eq!(replaced, None);
    }

    fn dev(
        name: &str,
        kind: DeviceKind,
        caps: bool,
        enabled: bool,
        connected: bool,
    ) -> (DeviceInfo, DeviceSettings, bool) {
        (
            DeviceInfo {
                id: DeviceId(name.into()),
                name: name.into(),
                kind,
                capabilities: Capabilities {
                    lights: caps,
                    pressure: caps,
                },
            },
            DeviceSettings {
                enabled,
                game_sound: true,
            },
            connected,
        )
    }

    #[test]
    fn rows_list_connected_keyboards_first_then_by_name_and_leave_the_microphone_out() {
        let rows = device_rows(&[
            dev("Zeta", DeviceKind::Midi, false, true, false),
            dev("Microphone", DeviceKind::Microphone, false, true, true),
            dev("Beta", DeviceKind::Midi, false, true, true),
            dev("Alpha", DeviceKind::Midi, false, true, false),
            dev("Gamma", DeviceKind::Midi, false, true, true),
        ]);
        let names: Vec<&str> = rows.iter().map(|r| r.name.as_str()).collect();
        assert_eq!(names, ["Beta", "Gamma", "Alpha", "Zeta"]);
        assert!(rows.iter().all(|r| r.id.0 == r.name));
    }

    #[test]
    fn a_row_carries_its_chips_and_toggles() {
        let rows = device_rows(&[dev("LUMI Keys BLOCK", DeviceKind::Lumi, true, true, true)]);
        let r = &rows[0];
        assert_eq!(
            (r.kind.as_str(), r.caps.as_slice()),
            ("MIDI", ["Lights", "Pressure"].as_slice())
        );
        assert!(r.connected && r.enabled && r.lumi);
        assert_eq!(r.game_sound, Some(true));
        let off = device_rows(&[dev("Midi Through", DeviceKind::Midi, false, false, false)]);
        assert!(off[0].caps.is_empty() && !off[0].lumi && !off[0].connected);
        assert_eq!(
            off[0].game_sound, None,
            "Game sound shows only while the keyboard is used"
        );
        assert_eq!(
            off[0].settings,
            DeviceSettings {
                enabled: false,
                game_sound: true
            }
        );
    }

    #[test]
    fn the_meter_maps_minus_60_to_0_db_onto_0_to_1() {
        assert_eq!(meter_level(-60.0), 0.0);
        assert_eq!(meter_level(-30.0), 0.5);
        assert_eq!(meter_level(0.0), 1.0);
        assert_eq!((meter_level(-90.0), meter_level(6.0)), (0.0, 1.0));
    }

    #[test]
    fn the_calibration_label_reads_the_settings() {
        let mut m = MicSettingsV1::default();
        assert_eq!(calibration_label(&m), "Not calibrated");
        m.latency_ms = 38.0;
        m.noise_floor_db = -52.0;
        m.calibrated = true;
        assert_eq!(
            calibration_label(&m),
            "Delay 38 ms \u{b7} noise \u{2212}52 dB"
        );
        m.latency_ms = 0.0;
        assert_eq!(
            calibration_label(&m),
            "Delay 0 ms \u{b7} noise \u{2212}52 dB"
        );
    }

    #[test]
    fn decibels_use_a_real_minus_sign() {
        assert_eq!(signed_db(-18.4), "\u{2212}18 dB");
        assert_eq!(signed_db(2.0), "+2 dB");
        assert_eq!(signed_db(0.0), "0 dB");
    }

    #[test]
    fn the_stored_synth_name_reads_built_in_synth() {
        assert_eq!(output_label("Buildin Synth"), "Built-in synth");
        assert_eq!(output_label("IAC Bus 1"), "IAC Bus 1");
        assert_eq!(output_label("No Output"), "No Output");
    }

    #[test]
    fn only_a_midi_port_is_a_midi_output() {
        assert_eq!(midi_output(None), None);
        assert_eq!(midi_output(Some("Buildin Synth")), None);
        assert_eq!(midi_output(Some("No Output")), None);
        assert_eq!(midi_output(Some("IAC Bus 1")), Some("IAC Bus 1"));
    }

    #[test]
    fn the_four_range_presets_select_their_segment_and_anything_else_is_custom() {
        for (i, (lo, hi, _)) in RANGE_PRESETS.iter().enumerate() {
            assert_eq!(range_preset(*lo..=*hi), Some(i));
        }
        assert_eq!(RANGE_PRESETS.map(|p| p.2), ["88", "76", "61", "49"]);
        assert_eq!(range_preset(40..=90), None);
        assert_eq!(range_preset(21..=107), None);
    }

    #[test]
    fn the_range_caption_names_the_notes_and_the_key_count() {
        let english = NoteStyle::default();
        assert_eq!(
            range_caption(&(21..=108), &english),
            "A0 to C8 \u{b7} 88 keys"
        );
        assert_eq!(
            range_caption(&(28..=103), &english),
            "E1 to G7 \u{b7} 76 keys"
        );
        assert_eq!(
            range_caption(&(36..=96), &english),
            "C2 to C7 \u{b7} 61 keys"
        );
        assert_eq!(
            range_caption(&(36..=84), &english),
            "C2 to C6 \u{b7} 49 keys"
        );
        assert_eq!(range_caption(&(28..=100), &english), "Custom: E1\u{2013}E7");
        assert_eq!(
            range_caption(&(22..=104), &english),
            "Custom: A#0\u{2013}G#7"
        );
    }

    #[test]
    fn the_values_read_the_devices_the_gains_and_the_open_lumi() {
        let mut config = Config::for_tests();
        config.set_use_computer_keyboard(true);
        config.set_lumi_settings(
            "LUMI Keys",
            LumiSettingsV1 {
                hint_lead_ms: 1500,
                ..Default::default()
            },
        );
        let live = Live {
            devices: vec![
                dev("LUMI Keys", DeviceKind::Lumi, true, true, true),
                dev(MIC_ID, DeviceKind::Microphone, false, true, true),
                dev("Stage Piano", DeviceKind::Midi, false, true, false),
            ],
            mic_status: MicStatus::Running,
            mic_level_db: -18.0,
            mic_inputs: vec!["Built-in".into()],
            outputs: vec!["Buildin Synth".into(), "No Output".into()],
            lumi_open: Some(DeviceId("LUMI Keys".into())),
            ..Live::default()
        };
        let v = Values::read(&config, Vec::new(), String::new(), live);
        assert_eq!(
            v.devices
                .iter()
                .map(|r| r.name.as_str())
                .collect::<Vec<_>>(),
            ["LUMI Keys", "Stage Piano"]
        );
        assert!(v.mic.device.enabled && v.mic.status == MicStatus::Running);
        assert_eq!(v.mic.level_db, -18.0);
        assert!(v.use_computer_keyboard);
        assert_eq!(
            (v.audio_gain, v.playback_gain),
            (config.audio_gain(), config.playback_gain())
        );
        assert_eq!(
            v.piano_range,
            (*config.piano_range().start(), *config.piano_range().end())
        );
        let open = v.lumi.expect("an enabled LUMI is open");
        assert_eq!(
            (open.name.as_str(), open.settings.hint_lead_ms),
            ("LUMI Keys", 1500)
        );

        // A LUMI that was switched off or unplugged closes its options.
        let off = Live {
            devices: vec![dev("LUMI Keys", DeviceKind::Lumi, true, false, true)],
            lumi_open: Some(DeviceId("LUMI Keys".into())),
            ..Live::default()
        };
        assert!(
            Values::read(&config, Vec::new(), String::new(), off)
                .lumi
                .is_none()
        );
    }

    #[test]
    fn a_missing_microphone_row_reads_as_off() {
        let v = Values::read(
            &Config::for_tests(),
            Vec::new(),
            String::new(),
            Live::default(),
        );
        assert!(!v.mic.device.enabled);
        assert_eq!(v.mic.status, MicStatus::Off);
    }

    #[test]
    fn the_input_choice_lists_the_system_default_then_the_inputs() {
        let inputs = vec!["Built-in".to_string(), "USB Mic".to_string()];
        let (names, sel) = mic_input_options(&inputs, None);
        assert_eq!(
            (names.as_slice(), sel),
            (
                ["System default", "Built-in", "USB Mic"]
                    .map(String::from)
                    .as_slice(),
                0
            )
        );
        assert_eq!(mic_input_options(&inputs, Some("USB Mic")).1, 2);
        // A stored input that is not plugged in is still shown, last.
        let (names, sel) = mic_input_options(&inputs, Some("Studio Mic"));
        assert_eq!(
            (names.last().map(String::as_str), sel),
            (Some("Studio Mic"), 3)
        );
        let (names, _) = mic_input_options(&inputs, None);
        assert_eq!(mic_input_value(&names, 0), None);
        assert_eq!(mic_input_value(&names, 2).as_deref(), Some("USB Mic"));
    }

    #[test]
    fn the_output_choice_shows_labels_and_keeps_the_stored_names() {
        let outputs = vec![
            "Buildin Synth".to_string(),
            "IAC Bus 1".to_string(),
            "No Output".to_string(),
        ];
        let (labels, sel) = output_options(&outputs, None);
        assert_eq!(labels, ["Built-in synth", "IAC Bus 1", "No Output"]);
        assert_eq!(sel, 0, "no stored output is the synth");
        assert_eq!(output_options(&outputs, Some("IAC Bus 1")).1, 1);
        let (labels, sel) = output_options(&outputs, Some("Gone Port"));
        assert_eq!(
            (labels.last().map(String::as_str), sel),
            (Some("Gone Port"), 3)
        );
    }

    #[test]
    fn the_lumi_choices_keep_the_names_players_know() {
        assert_eq!(
            octave_labels(),
            ["Auto (follows the music)", "Manual (shift on the LUMI)"]
        );
        assert_eq!(
            colour_labels(),
            [
                "Device default",
                "Rainbow",
                "Single colour",
                "Piano",
                "Night"
            ]
        );
        assert_eq!(colour_index(None), 0);
        assert_eq!(colour_index(Some(ColourModeV1::Night)), 4);
        assert_eq!(colour_from_index(0), None);
        assert_eq!(colour_from_index(3), Some(ColourModeV1::Piano));
        assert_eq!(
            (octave_index(OctaveModeV1::Manual), octave_from_index(0)),
            (1, OctaveModeV1::Auto)
        );
        assert_eq!(hint_lead_label(1500), "1.5 s");
    }

    #[test]
    fn the_main_volume_is_stored_and_asked_for_live_while_the_song_volume_is_not() {
        let mut config = Config::for_tests();
        let mut none = None;
        let main = SettingsInteraction::AudioGainChanged(0.6);
        assert!(apply(&mut config, &mut none, &main));
        assert_eq!(config.audio_gain(), 0.6);
        assert_eq!(live_audio_gain(&main, &config), Some(0.6));
        // The connection takes what was stored, which is never negative.
        let below = SettingsInteraction::AudioGainChanged(-0.3);
        apply(&mut config, &mut none, &below);
        assert_eq!(live_audio_gain(&below, &config), Some(0.0));
        let other = SettingsInteraction::PlaybackGainChanged(0.5);
        assert_eq!(live_audio_gain(&other, &config), None);
    }

    #[test]
    fn applying_range_gains_and_the_computer_keyboard_changes_the_config() {
        let mut config = Config::for_tests();
        let mut none = None;
        assert!(apply(
            &mut config,
            &mut none,
            &SettingsInteraction::PianoRangeChanged(36, 96)
        ));
        assert_eq!(config.piano_range(), 36..=96);
        assert!(apply(
            &mut config,
            &mut none,
            &SettingsInteraction::UseComputerKeyboard(true)
        ));
        assert!(config.use_computer_keyboard());
        let azerty = SettingsInteraction::ComputerKeyboardChoice(ComputerKeyboardChoice::Manual(
            ComputerKeyboardLayout::Azerty,
        ));
        assert!(apply(&mut config, &mut none, &azerty));
        assert_eq!(
            config.computer_keyboard_layout(),
            ComputerKeyboardLayout::Azerty
        );
        let read =
            |config: &Config| Values::read(config, Vec::new(), String::new(), Live::default());
        assert_eq!(
            read(&config).computer_choice,
            ComputerKeyboardChoice::Manual(ComputerKeyboardLayout::Azerty)
        );
        assert_eq!(
            read(&config).computer_layout(),
            ComputerKeyboardLayout::Azerty
        );
        // Back to matching: the letters follow what was detected, QWERTY before anything was.
        assert!(apply(
            &mut config,
            &mut none,
            &SettingsInteraction::ComputerKeyboardChoice(ComputerKeyboardChoice::Match)
        ));
        assert_eq!(
            read(&config).computer_layout(),
            ComputerKeyboardLayout::Qwerty
        );
        config.set_detected_keyboard_layout(ComputerKeyboardLayout::Qwertz);
        let values = read(&config);
        assert_eq!(
            (values.computer_choice, values.detected_layout),
            (
                ComputerKeyboardChoice::Match,
                Some(ComputerKeyboardLayout::Qwertz)
            )
        );
        assert_eq!(values.computer_layout(), ComputerKeyboardLayout::Qwertz);
    }

    #[test]
    fn a_folder_row_has_the_last_component_as_its_name_and_a_home_relative_path() {
        let home = Path::new("/Users/adam");
        let row = FolderRowView::new(
            Path::new("/Users/adam/Documents/Practice pieces"),
            Some(home),
        );
        assert_eq!(
            row,
            FolderRowView {
                name: "Practice pieces".into(),
                path: "~/Documents/Practice pieces".into()
            }
        );
        let outside = FolderRowView::new(Path::new("/Volumes/Scores/Piano"), Some(home));
        assert_eq!(
            (outside.name.as_str(), outside.path.as_str()),
            ("Piano", "/Volumes/Scores/Piano")
        );
        assert_eq!(FolderRowView::new(Path::new("/"), None).name, "/");
    }

    #[test]
    fn the_scan_card_shows_progress_while_a_scan_runs_and_the_count_otherwise() {
        use crate::song_library::ScanProgress;
        let progress = ScanProgress {
            done: 312,
            total: 1040,
            folder: "Practice pieces".into(),
        };
        assert_eq!(
            scan_view(Some(&progress), true, Some(148)),
            ScanView::Running {
                done: 312,
                total: 1040,
                folder: "Practice pieces".into()
            }
        );
        // A scan that has not reported yet is still running.
        assert_eq!(
            scan_view(None, true, Some(148)),
            ScanView::Running {
                done: 0,
                total: 0,
                folder: String::new()
            }
        );
        assert_eq!(
            scan_view(None, false, Some(148)),
            ScanView::Idle { songs: Some(148) }
        );
        assert_eq!(scan_view(None, false, None), ScanView::Idle { songs: None });
    }

    #[test]
    fn the_scan_texts_count_songs_and_files() {
        assert_eq!(songs_title(Some(148)), "148 songs in your library");
        assert_eq!(songs_title(Some(1)), "1 song in your library");
        assert_eq!(songs_title(Some(0)), "0 songs in your library");
        assert_eq!(songs_title(Some(1204)), "1,204 songs in your library");
        assert_eq!(songs_title(None), "Your library");
        assert_eq!(
            scan_caption(312, 1040, "Practice pieces"),
            "312 of 1,040 files \u{b7} Practice pieces"
        );
        assert_eq!(scan_caption(5, 20, ""), "5 of 20 files");
        assert_eq!(scan_caption(0, 0, ""), "Looking for songs\u{2026}");
        assert_eq!(
            (
                scan_fraction(0, 0),
                scan_fraction(312, 1040),
                scan_fraction(9, 4)
            ),
            (0.0, 0.3, 1.0)
        );
    }

    #[test]
    fn built_in_folders_are_the_scanned_ones_the_player_did_not_add() {
        let (downloads, recordings) = (
            PathBuf::from("/cfg/community/songs"),
            PathBuf::from("/cfg/recordings"),
        );
        let mine = vec![PathBuf::from("/Users/adam/Piano")];
        let scanned = vec![mine[0].clone(), downloads.clone(), recordings.clone()];
        let rows = |scanned: &[PathBuf], configured: &[PathBuf]| {
            built_in_folders(scanned, configured, Some(&downloads), Some(&recordings))
        };
        assert_eq!(
            rows(&scanned, &mine),
            [BuiltIn::Downloads, BuiltIn::Recordings]
        );
        // A folder the player added themselves is in "Your folders", not here.
        let added = vec![mine[0].clone(), recordings.clone()];
        assert_eq!(rows(&scanned, &added), [BuiltIn::Downloads]);
        // No config folder: nothing extra is scanned.
        assert_eq!(built_in_folders(&mine, &mine, None, None), []);
    }

    #[test]
    fn the_values_list_the_players_folders_with_the_live_scan_and_account() {
        let mut config = Config::for_tests();
        config.add_song_directory(PathBuf::from("/Users/adam/Music/Piano"));
        let live = Live {
            home: Some(PathBuf::from("/Users/adam")),
            built_in: vec![BuiltIn::Downloads],
            scan: ScanView::Idle { songs: Some(3) },
            ..Live::default()
        };
        let v = Values::read(&config, Vec::new(), String::new(), live);
        let names: Vec<_> = v
            .folders
            .iter()
            .map(|f| (f.name.as_str(), f.path.as_str()))
            .collect();
        assert_eq!(names, [("Piano", "~/Music/Piano")]);
        assert_eq!(
            (v.built_in, v.scan, v.community),
            (
                vec![BuiltIn::Downloads],
                ScanView::Idle { songs: Some(3) },
                CommunityView::Unavailable
            )
        );
    }
}
