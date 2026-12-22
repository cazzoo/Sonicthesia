//! The Settings page's pure state: the sections, their copy, and which interactions leave the page.

use crate::NeothesiaEvent;
use crate::settings::SettingsInteraction;
use crate::ui::kit::icon::Icon;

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
}
