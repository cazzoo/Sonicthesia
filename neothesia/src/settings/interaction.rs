use std::path::PathBuf;

use ::devices::{DeviceId, DeviceSettings};

pub enum SettingsInteraction {
    /// Open or close Devices > Light plug-ins.
    ShowLightPlugins(bool),
    /// Choose a keyboard's plug-in; `None` is no lights.
    LightPluginAssign(::devices::DeviceId, Option<String>),
    /// Edit a plug-in, or a new one with `None`.
    LightPluginEdit(Option<String>),
    LightPluginDelete(String),
    /// Add a plug-in from a file.
    LightPluginImport,
    ShareLightPlugin(String),
    GetLightPlugins,
    AddSongDirectory,
    RemoveSongDirectory(usize),
    /// Scan the song folders again ("Scan now").
    RescanLibrary,
    AddSoundFontFolder,
    RemoveSoundFontFolder(usize),
    PianoSoundSelect {
        path: PathBuf,
        bank: u16,
        program: u16,
    },
    PianoSoundImport,
    PianoSoundRemove(PathBuf),
    /// Preview the highlighted bank and preset without changing the saved selection.
    PianoSoundPreview {
        path: PathBuf,
        preset: (u16, u16),
    },
    PianoSoundShowAll(bool),
    PianoSoundTone(neothesia_core::config::ToneV1),
    DeviceSettingsChanged(DeviceId, DeviceSettings),
    LumiSettingsChanged(DeviceId, neothesia_core::config::LumiSettingsV1),
    MicrophoneSettingsChanged(neothesia_core::config::MicSettingsV1),
    /// Live sensitivity while the slider moves: applied without restarting, not saved.
    MicrophoneSensitivityChanged(neothesia_core::config::MicSettingsV1),
    /// The sensitivity slider was released: save the config.
    MicrophoneSensitivityCommitted,
    CalibrateMicrophone,
    OutputDeviceSelected(String),
    AudioGainChanged(f32),
    PlaybackGainChanged(f32),
    /// The lowest and highest note of the piano range.
    PianoRangeChanged(u8, u8),
    UseComputerKeyboard(bool),
    /// Match the detected layout, or show the letters of one layout.
    ComputerKeyboardChoice(neothesia_core::config::ComputerKeyboardChoice),
    /// Open the options of a LUMI, or go back to the list (`None`).
    ShowLumiOptions(Option<DeviceId>),
    VelocityEnabledToggled(bool),
    VelocityMinChanged(f32),
    PressureSensitivityChanged(f32),
    UiThemeSelected(neothesia_core::design::studio::ThemeKind),
    FollowSystemTheme(bool),
    /// The Accessibility switch: the High contrast theme on, or the theme it replaced back.
    HighContrast(bool),
    ReduceMotion(bool),
    /// A text size in percent: 100, 115 or 130.
    TextScale(u16),
    /// A piano theme by name.
    PianoThemeSelected(String),
    /// The names notes are written with.
    NoteNamingSelected(neothesia_core::config::NoteNaming),
    /// Whether black keys are sharps or flats.
    AccidentalsSelected(neothesia_core::config::Accidentals),
    /// Which keys of the on-screen keyboard carry their name.
    KeyNamesSelected(neothesia_core::config::KeyNames),
    /// Names on the falling notes, or not.
    FallingNoteNames(bool),
    NoteColoursSelected(neothesia_core::config::NoteColours),
    /// How the notes are shown in play.
    NoteViewSelected(neothesia_core::config::NoteView),
    /// Open a web page. Sent from `render` and carried out in `update`.
    OpenUrl(&'static str),
    /// Show another section of the page.
    ShowSection(crate::scene::settings::SettingsSection),
    /// Local player profile actions.
    CreateLocalProfile(String),
    /// Play as this profile, now.
    SwitchLocalProfile(String),
    RenameLocalProfile(String, String),
    DeleteLocalProfile(String),
    /// Turn kids mode on or off for this player.
    SetLocalProfileKids(String, bool),
    /// The Community "Share my scores" switch.
    ShareScores(bool),
    /// "Keep my space in sync".
    SpaceSync(bool),
    /// "Add places": open My space.
    AddPlaces,
    /// Give this computer another name in the list of devices.
    RenameDevice(String),
    /// Remove another computer, by its key, after the confirm.
    RemoveDevice(String),
    /// Ask for a code to link another computer.
    LinkDevice,
    /// "Save a copy" of the space.
    SaveSpaceCopy,
    /// Delete the online space, after the confirm.
    DeleteSpace,
    /// Open "Get your space back".
    GetSpaceBack,
    /// Show the recovery code, or hide it.
    ToggleRecoveryCode,
    /// Sign in with a recovery code (the trimmed text of the field).
    RestoreAccount(String),
    /// Forget the account on this computer, after the confirm.
    ForgetAccount,
    /// Delete the account from the server, after the confirm.
    DeleteAccount,
    /// Reset settings, after the confirm.
    ResetSettings,
    /// "Run setup again": open first-run.
    RunSetup,
    Back,
}
