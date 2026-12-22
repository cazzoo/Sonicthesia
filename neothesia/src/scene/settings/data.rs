//! The Settings page's pure state: the sections, their copy, and which interactions leave the page.

use std::path::Path;

use neothesia_core::config::Config;
use neothesia_core::design::studio::ThemeKind;

use crate::NeothesiaEvent;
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
    Accessibility,
    About,
}

impl SettingsSection {
    pub const ALL: [Self; 10] = [
        Self::General,
        Self::Appearance,
        Self::Devices,
        Self::Midi,
        Self::Audio,
        Self::PianoSound,
        Self::SongFolders,
        Self::Community,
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
            Self::SongFolders => "Song folders",
            Self::Community => "Community",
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
            Self::SongFolders => Icon::Folder,
            Self::Community => Icon::Community,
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
        SettingsSection::PianoSound => "Pick a sound bank and instrument, then shape its tone. Tone is saved for each bank.",
        SettingsSection::SongFolders => "The folders Sonicthesia looks in for MIDI songs.",
        SettingsSection::Community => "Your Community account on this computer.",
        SettingsSection::Accessibility => "Make Sonicthesia easier to see and use.",
        SettingsSection::About => "Version, licences and where your settings are kept.",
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
    let keyboard =
        if device.connected { format!("{} \u{b7} connected", device.name) } else { "No keyboard".to_string() };
    let synth = output.is_none_or(|o| o == "Buildin Synth");
    let sound = match (synth, bank, output) {
        (true, Some(bank), _) => format!("Built-in synth \u{b7} {bank}"),
        (true, None, _) => "Built-in synth".to_string(),
        (false, _, Some(name)) => name.to_string(),
        (false, _, None) => String::new(),
    };
    let piano = piano_theme_index(piano_theme).map_or(piano_theme, |i| PIANO_THEMES[i]);
    let folder_count = match (folders, songs) {
        (0, _) => "No folders".to_string(),
        (n, Some(m)) => format!("{} \u{b7} {}", plural(n, "folder", "folders"), plural(m, "song", "songs")),
        (n, None) => plural(n, "folder", "folders"),
    };
    vec![
        GlanceRow { section: SettingsSection::Devices, icon: Icon::Keys, title: "Keyboard", value: keyboard },
        GlanceRow {
            section: if synth { SettingsSection::PianoSound } else { SettingsSection::Midi },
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
        GlanceRow { section: SettingsSection::SongFolders, icon: Icon::Folder, title: "Song folders", value: folder_count },
    ]
}

/// What the sections show, read from the config and the devices outside `render`.
#[derive(Clone, Debug, Default)]
pub struct Values {
    pub theme: ThemeKind,
    pub follow_system: bool,
    /// The stored piano theme name.
    pub piano_theme: String,
    pub reduce_motion: bool,
    pub text_scale: u16,
    pub glance: Vec<GlanceRow>,
    /// Where the settings file is, with `~` for the home folder.
    pub settings_file: String,
}

impl Values {
    pub fn read(config: &Config, glance: Vec<GlanceRow>, settings_file: String) -> Self {
        Self {
            theme: chosen_theme(config),
            follow_system: config.follow_system_theme(),
            piano_theme: config.piano_theme_name().to_string(),
            reduce_motion: config.reduce_motion(),
            text_scale: config.text_scale(),
            glance,
            settings_file,
        }
    }
}

/// Applies a choice of this page to the config. `replaced` is the theme High contrast took the
/// place of, so turning it off can bring it back. Returns whether the config changed, which
/// the caller then saves and applies to the devices.
pub fn apply(config: &mut Config, replaced: &mut Option<ThemeKind>, interaction: &SettingsInteraction) -> bool {
    match interaction {
        SettingsInteraction::UiThemeSelected(kind) => {
            let current = chosen_theme(config);
            *replaced = (*kind == ThemeKind::HighContrast && current != ThemeKind::HighContrast).then_some(current);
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
                (false, true) => replaced.take().filter(|k| *k != ThemeKind::HighContrast).unwrap_or_default(),
            };
            config.set_ui_theme(next.id().to_string());
        }
        SettingsInteraction::FollowSystemTheme(on) => config.set_follow_system_theme(*on),
        SettingsInteraction::ReduceMotion(on) => config.set_reduce_motion(*on),
        SettingsInteraction::TextScale(pct) => config.set_text_scale(*pct),
        SettingsInteraction::PianoThemeSelected(name) => config.set_piano_theme_name(name.clone()),
        SettingsInteraction::ResetSettings => {
            config.reset_settings();
            *replaced = None;
        }
        _ => return false,
    }
    true
}

/// The web pages About opens.
pub const LICENCE_URL: &str = "https://www.gnu.org/licenses/gpl-3.0.html";
pub const FONT_LICENCE_URL: &str = "https://openfontlicense.org";
pub const PROJECT_URL: &str = "https://github.com/cazzoo/Sonicthesia";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_ten_sections_in_the_spec_order() {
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
        assert_eq!(section_description(SettingsSection::General), "Your setup at a glance. Each row opens its section.");
    }

    #[test]
    fn only_devices_and_midi_list_hardware() {
        let on: Vec<_> = SettingsSection::ALL.into_iter().filter(|s| reads_hardware(*s)).collect();
        assert_eq!(on, [SettingsSection::Devices, SettingsSection::Midi]);
    }

    #[test]
    fn back_setup_and_calibration_leave_the_page() {
        assert!(matches!(leave_event(&SettingsInteraction::Back), Some(NeothesiaEvent::ResumeFromSettings)));
        assert!(matches!(leave_event(&SettingsInteraction::RunSetup), Some(NeothesiaEvent::ShowFirstRun)));
        assert!(matches!(
            leave_event(&SettingsInteraction::CalibrateMicrophone),
            Some(NeothesiaEvent::ShowMicCalibration)
        ));
        assert!(leave_event(&SettingsInteraction::AudioGainChanged(0.5)).is_none());
    }

    fn device(connected: bool) -> DeviceStatus {
        DeviceStatus { name: "Digital Piano".into(), detail: String::new(), connected }
    }

    #[test]
    fn the_glance_rows_read_the_current_setup() {
        let rows = glance_rows(&device(true), None, Some("Concert Grand"), ThemeKind::Dark, "Modern", 2, Some(148));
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
            [SettingsSection::Devices, SettingsSection::PianoSound, SettingsSection::Appearance, SettingsSection::SongFolders]
        );
    }

    #[test]
    fn the_glance_rows_cover_no_keyboard_midi_out_and_one_folder() {
        let rows = glance_rows(&device(false), Some("IAC Bus 1"), None, ThemeKind::HighContrast, "dark_pro", 1, Some(1));
        assert_eq!(rows[0].value, "No keyboard");
        assert_eq!(rows[1].value, "IAC Bus 1");
        assert_eq!(rows[1].section, SettingsSection::Midi);
        assert_eq!(rows[2].value, "High contrast \u{b7} piano theme Modern");
        assert_eq!(rows[3].value, "1 folder \u{b7} 1 song");
        let synth = glance_rows(&device(true), Some("Buildin Synth"), None, ThemeKind::Light, "Neon", 0, None);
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
        for (alias, tile) in [("sonic_obsidian", "Neon"), ("classic_light", "Classic"), ("dark_pro", "Modern"), ("high_contrast", "Rainbow")] {
            assert_eq!(piano_theme_index(alias), PIANO_THEMES.iter().position(|t| *t == tile), "{alias}");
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
        assert_eq!(home_relative(file, Some(home)), "~/Library/Application Support/neothesia/settings.ron");
        assert_eq!(home_relative(home, Some(home)), "~");
        assert_eq!(home_relative(Path::new("/etc/settings.ron"), Some(home)), "/etc/settings.ron");
        assert_eq!(home_relative(file, None), file.display().to_string());
        assert_eq!(home_relative(Path::new("/Users/adam/x"), Some(home)), "/Users/adam/x");
    }

    #[test]
    fn choosing_a_theme_stores_its_id() {
        let mut config = Config::for_tests();
        let mut replaced = None;
        assert!(apply(&mut config, &mut replaced, &SettingsInteraction::UiThemeSelected(ThemeKind::Light)));
        assert_eq!(config.ui_theme(), "light");
        assert!(apply(&mut config, &mut replaced, &SettingsInteraction::FollowSystemTheme(true)));
        assert!(config.follow_system_theme());
        assert!(apply(&mut config, &mut replaced, &SettingsInteraction::PianoThemeSelected("Neon".into())));
        assert_eq!(config.piano_theme_name(), "Neon");
        assert!(apply(&mut config, &mut replaced, &SettingsInteraction::ReduceMotion(true)));
        assert!(config.reduce_motion());
        assert!(!apply(&mut config, &mut replaced, &SettingsInteraction::AudioGainChanged(0.5)));
    }

    #[test]
    fn high_contrast_off_restores_the_theme_it_replaced() {
        let mut config = Config::for_tests();
        let mut replaced = None;
        apply(&mut config, &mut replaced, &SettingsInteraction::UiThemeSelected(ThemeKind::Light));
        apply(&mut config, &mut replaced, &SettingsInteraction::HighContrast(true));
        assert_eq!(config.ui_theme(), "high_contrast");
        apply(&mut config, &mut replaced, &SettingsInteraction::HighContrast(false));
        assert_eq!(config.ui_theme(), "light");
        // The same through the Appearance tile.
        apply(&mut config, &mut replaced, &SettingsInteraction::UiThemeSelected(ThemeKind::HighContrast));
        apply(&mut config, &mut replaced, &SettingsInteraction::HighContrast(false));
        assert_eq!(config.ui_theme(), "light");
        // Nothing remembered (after a restart): back to Dark.
        let mut fresh = Config::for_tests();
        fresh.set_ui_theme("high_contrast".into());
        apply(&mut fresh, &mut None, &SettingsInteraction::HighContrast(false));
        assert_eq!(fresh.ui_theme(), "dark");
        // Picking another theme while High contrast is on forgets the old one.
        apply(&mut config, &mut replaced, &SettingsInteraction::HighContrast(true));
        apply(&mut config, &mut replaced, &SettingsInteraction::UiThemeSelected(ThemeKind::Dark));
        apply(&mut config, &mut replaced, &SettingsInteraction::HighContrast(false));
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
        assert!(apply(&mut config, &mut replaced, &SettingsInteraction::ResetSettings));
        assert_eq!(config.ui_theme(), Config::for_tests().ui_theme());
        assert_eq!(config.text_scale(), 100);
        assert!(!config.reduce_motion());
        assert_eq!(config.song_directories(), [std::path::PathBuf::from("/music/practice")]);
        assert_eq!(replaced, None);
    }
}
