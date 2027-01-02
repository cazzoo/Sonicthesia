//! Settings: the inner list of sections and the chosen section's cards, inside the shell.
//!
//! The page state is pure ([`data`]); `render` only draws it and carries the player's choices
//! out as [`SettingsInteraction`]s that `update` applies to the config and the devices.

mod about;
mod appearance;
mod audio;
mod community;
mod controls;
pub mod data;
mod devices;
mod folders;
mod general;
mod midi;
mod my_space;
mod piano_sound;
mod plugins;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::path::{Path, PathBuf};
use std::time::Duration;

use neothesia_core::config::Config;
use neothesia_core::design::studio::ThemeKind;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::light_plugins::store;
use crate::profiles::{ProfileRequest, ProfileStore};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::settings::SettingsInteraction;
use crate::ui::shell::{SidebarItem, content_rect, shell_layout};
pub use data::SettingsSection;

/// The audio and MIDI hardware, listed when the scene is built and when Devices or MIDI is
/// shown. Listing opens the system's device APIs, so it never happens while drawing.
#[derive(Default)]
struct Enumerations {
    /// Microphone inputs, for the Devices section.
    mic_inputs: Vec<String>,
    /// Sound outputs (their stored names), for the MIDI section.
    outputs: Vec<String>,
}

impl Enumerations {
    fn read(ctx: &Context) -> Self {
        Self {
            mic_inputs: ctx.midi_input.microphone_inputs(),
            outputs: ctx
                .output_manager
                .outputs()
                .iter()
                .map(|o| o.to_string())
                .collect(),
        }
    }
}

/// What a choice in Local profiles leads to.
#[derive(Debug, PartialEq)]
enum ProfileAction {
    /// The app is asked to change player.
    Request(ProfileRequest),
    /// The list of profiles changed; say this.
    Changed(String),
    Failed(String),
}

/// One registry change: the message to show when it worked, else why it did not.
type RegistryChange<'a> = dyn Fn(&mut ProfileStore) -> Result<String, String> + 'a;

/// Carry out a Local profiles choice on the registry under `root`. `None` for other choices.
fn profile_action(root: Option<&Path>, interaction: &SettingsInteraction) -> Option<ProfileAction> {
    use SettingsInteraction as I;
    let (verb, change): (_, &RegistryChange) = match interaction {
        I::SwitchLocalProfile(id) => {
            return Some(ProfileAction::Request(ProfileRequest::Switch(id.clone())));
        }
        I::CreateLocalProfile(name) => ("create", &move |store| {
            store
                .create(name)
                .map(|p| format!("Created profile {}", p.name))
        }),
        I::RenameLocalProfile(id, name) => ("rename", &move |store| {
            store
                .rename(id, name)
                .map(|()| "Profile renamed".to_string())
        }),
        I::SetLocalProfileKids(id, on) => ("change", &move |store| {
            store.set_kids(id, *on).map(|()| {
                match on {
                    true => "Kids mode turned on",
                    false => "Kids mode turned off",
                }
                .to_string()
            })
        }),
        I::DeleteLocalProfile(id) => ("remove", &move |store| {
            store
                .delete(id)
                .map(|()| "Profile removed. Its data is kept on disk.".to_string())
        }),
        _ => return None,
    };
    let result = root
        .ok_or_else(|| "no config directory".to_string())
        .and_then(ProfileStore::open)
        .and_then(|mut store| change(&mut store));
    Some(match result {
        Ok(message) => ProfileAction::Changed(message),
        Err(e) => ProfileAction::Failed(format!("Could not {verb} profile: {e}")),
    })
}

/// The parser's own wording means nothing to a player.
fn plain_import_error(error: &str) -> &str {
    if error.starts_with("Not a light plug-in") {
        "It is not a light plug-in."
    } else {
        error
    }
}

/// The chosen bank and instrument, and the name of that instrument once read.
type BankLabel = (Option<(PathBuf, u16, u16)>, Option<String>);

/// Delete the plug-in `key` and take it from the keyboards that used it.
fn delete_and_unassign(config: &mut Config, key: &str) -> Result<(), String> {
    store::delete(key)?;
    let devices: Vec<String> = config
        .light_plugins()
        .iter()
        .filter(|(_, k)| *k == key)
        .map(|(device, _)| device.clone())
        .collect();
    for device in devices {
        config.set_light_plugin(&device, None);
    }
    config.save();
    Ok(())
}

/// A plug-in is a small text file: reading it checks the exact limit.
const PLUGIN_LIMITS: platform::pick::Limits = &[("lightplugin", 1024 * 1024)];

pub struct SettingsScene {
    section: SettingsSection,
    ui: view::SettingsUi,
    /// What the sections show; refreshed in `update`.
    values: data::Values,
    /// The theme High contrast replaced, so turning it off brings it back.
    replaced_theme: Option<ThemeKind>,
    /// The number of songs in the library, read when the scene is built and when it changes.
    songs: Option<usize>,
    bank: Option<BankLabel>,
    /// The Community section's memory and the worker's answers it takes in.
    community: community::CommunityPage,
    /// The home folder, shown as `~` in paths.
    home: Option<PathBuf>,
    /// The folders scanned besides the player's own; they change only with the player's folders.
    built_in: Vec<data::BuiltIn>,
    /// Where the settings are kept, with `~` for the home folder.
    settings_file: String,
    /// Chosen in `render`, applied in `update`.
    pending_section: Option<SettingsSection>,
    pending: Vec<SettingsInteraction>,
    enumerated: Enumerations,
    /// The LUMI whose options Devices shows instead of the list.
    lumi_open: Option<::devices::DeviceId>,
    /// Devices shows the Light plug-ins page; its list is read when it opens and changes.
    plugins_open: bool,
    plugins: Vec<(String, light_plugins::LightPlugin)>,
    /// Result of a bank import running on a worker thread.
    import_rx: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>,
    bank_pick: Option<platform::dialog::Picking>,
    plugin_pick: Option<platform::dialog::Picking>,
}

impl SettingsScene {
    /// Opens on the section last shown this session (a deep link sets it first).
    pub fn new(ctx: &mut Context) -> Self {
        let home = std::env::var_os("HOME").map(PathBuf::from);
        let settings_file = crate::utils::resources::settings_ron()
            .map(|p| data::home_relative(&p, home.as_deref()))
            .unwrap_or_default();
        let mut scene = Self {
            section: ctx.settings_section,
            ui: view::SettingsUi::default(),
            values: data::Values::default(),
            replaced_theme: None,
            songs: None,
            bank: None,
            community: community::CommunityPage::default(),
            home,
            built_in: Vec::new(),
            settings_file,
            pending_section: None,
            pending: Vec::new(),
            enumerated: Enumerations::read(ctx),
            lumi_open: None,
            // Set when the editor was opened from that page: Back returns to it.
            plugins_open: std::mem::take(&mut ctx.light_plugins_page),
            plugins: Vec::new(),
            import_rx: None,
            bank_pick: None,
            plugin_pick: None,
        };
        if scene.plugins_open {
            scene.plugins = store::list();
        }
        scene.read_song_count(ctx);
        scene.read_built_in(ctx);
        scene.refresh_values(ctx);
        scene
    }

    fn read_song_count(&mut self, ctx: &Context) {
        use crate::song_library::SongRepository;
        self.songs = ctx.song_library_db.song_count().ok();
    }

    fn read_built_in(&mut self, ctx: &Context) {
        let configured = ctx.config.song_directories();
        self.built_in = data::built_in_folders(
            &crate::community::scan_directories(configured.clone()),
            &configured,
            crate::community::download::community_songs_dir().as_deref(),
            crate::create::store::recordings_dir().as_deref(),
        );
    }

    /// The name of the chosen instrument; the soundfont is read again only when the choice changes.
    fn bank_label(&mut self, ctx: &Context) -> Option<String> {
        let key = ctx
            .config
            .bank_selection()
            .map(|s| (s.path.clone(), s.bank, s.program));
        if self.bank.as_ref().is_none_or(|(k, _)| *k != key) {
            let label = key.as_ref().and_then(|(path, bank, program)| {
                let presets = crate::sound::bank::read_presets(path).ok()?;
                presets
                    .into_iter()
                    .find(|p| p.bank == *bank && p.program == *program)
                    .map(|p| p.name)
            });
            self.bank = Some((key, label));
        }
        self.bank.as_ref().and_then(|(_, label)| label.clone())
    }

    fn refresh_values(&mut self, ctx: &Context) {
        let devices = ctx.midi_input.devices();
        let device = crate::ui::shell::device_status(&devices);
        let bank = self.bank_label(ctx);
        let glance = data::glance_rows(
            &device,
            ctx.config.output(),
            bank.as_deref(),
            data::chosen_theme(&ctx.config),
            ctx.config.piano_theme_name(),
            ctx.config.song_directories().len(),
            self.songs,
        );
        let live = data::Live {
            devices,
            mic_status: ctx.midi_input.microphone_status(),
            mic_level_db: ctx.midi_input.microphone_level_db(),
            mic_inputs: self.enumerated.mic_inputs.clone(),
            outputs: self.enumerated.outputs.clone(),
            lumi_open: self.lumi_open.clone(),
            home: self.home.clone(),
            built_in: self.built_in.clone(),
            browser_songs: (!platform::caps().folders).then(crate::added_songs::totals),
            scan: data::scan_view(
                ctx.library_scan_progress().as_ref(),
                ctx.library_scan.is_some(),
                self.songs,
            ),
            community: self.community.view(ctx),
            plugins: self.plugins_open.then(|| {
                let server = crate::community::server_url::server_url().is_some();
                (self.plugins.clone(), server)
            }),
        };
        self.values = data::Values::read(&ctx.config, glance, self.settings_file.clone(), live);
        self.values.profiles = ctx.players.list.clone();
        self.values.active_profile_id = ctx.players.active.clone();
        // A LUMI that was switched off or unplugged takes its options with it.
        if self.values.lumi.is_none() {
            self.lumi_open = None;
        }
    }

    /// Back to the defaults, then the output, volumes and tone follow the new settings.
    fn reset_settings(&mut self, ctx: &mut Context) {
        data::apply(
            &mut ctx.config,
            &mut self.replaced_theme,
            &SettingsInteraction::ResetSettings,
        );
        if let Some(synth) = ctx
            .output_manager
            .outputs()
            .into_iter()
            .find(|o| o.is_synth())
        {
            ctx.output_manager.connect(synth);
        }
        ctx.output_manager.sync_from_config(&ctx.config);
        ctx.output_manager
            .connection()
            .set_gain(ctx.config.audio_gain());
        ctx.output_manager
            .set_keyboard_gain(ctx.config.keyboard_gain());
        ctx.config.save();
        ctx.toast.show("Settings reset".to_string());
    }

    fn select(&mut self, ctx: &mut Context, section: SettingsSection) {
        self.section = section;
        self.lumi_open = None;
        self.plugins_open = false;
        self.community.hide_code();
        ctx.settings_section = section;
        if data::reads_hardware(section) {
            self.enumerated = Enumerations::read(ctx);
        }
        if section == SettingsSection::Community {
            self.community.start(ctx);
        }
        if section == SettingsSection::PianoSound {
            // Files may have changed since it was last shown.
            self.ui.piano.needs_refresh = true;
        }
    }

    /// Piano sound's per-frame work: the banks are listed again when something changed, the
    /// presets the workers read are taken in, and the output's status is handed over.
    fn update_piano_sound(&mut self, ctx: &Context) {
        let piano = &mut self.ui.piano;
        piano.poll();
        if piano.needs_refresh {
            piano.refresh(&ctx.config);
        }
        #[cfg(feature = "synth")]
        let (status, previewing) = (
            ctx.output_manager.bank_status().clone(),
            ctx.output_manager.is_previewing(),
        );
        #[cfg(not(feature = "synth"))]
        let (status, previewing) = (crate::output_manager::BankStatus::Idle, false);
        // Preview stays off while a song is playing or paused.
        let can_preview = ctx.resume_song.is_none() && ctx.output_manager.is_synth_output();
        piano.sync(status, previewing, can_preview, self.import_rx.is_some());
    }

    /// Community's per-frame work: the account's answers are taken in, and each says what it did.
    fn update_community(&mut self, ctx: &mut Context) {
        self.community.start(ctx);
        for response in ctx
            .community
            .poll_where(|r| r.is_account_page() || r.is_space())
        {
            if let Some(message) = self.community.apply(&response) {
                ctx.toast.show(message);
            }
        }
        self.community.update_space(ctx);
    }

    /// Ask where to write the copy of the space.
    fn save_space_copy(&mut self, ctx: &mut Context) {
        let Some(path) = platform::dialog::FileDialog::new()
            .add_filter("Zip", &["zip"])
            .set_file_name("sonicthesia-space.zip")
            .save_file()
        else {
            return;
        };
        self.community.begin_export();
        ctx.community
            .submit(crate::community::Request::ExportSpace(path));
    }

    fn handle_interaction(&mut self, ctx: &mut Context, interaction: SettingsInteraction) {
        match interaction {
            SettingsInteraction::UiThemeSelected(_)
            | SettingsInteraction::FollowSystemTheme(_)
            | SettingsInteraction::HighContrast(_)
            | SettingsInteraction::ReduceMotion(_)
            | SettingsInteraction::TextScale(_)
            | SettingsInteraction::PianoThemeSelected(_)
            | SettingsInteraction::NoteNamingSelected(_)
            | SettingsInteraction::AccidentalsSelected(_)
            | SettingsInteraction::KeyNamesSelected(_)
            | SettingsInteraction::FallingNoteNames(_)
            | SettingsInteraction::NoteColoursSelected(_)
            | SettingsInteraction::NoteViewSelected(_) => {
                if data::apply(&mut ctx.config, &mut self.replaced_theme, &interaction) {
                    ctx.config.save();
                }
            }
            SettingsInteraction::ResetSettings => self.reset_settings(ctx),
            SettingsInteraction::ShowSection(section) => self.select(ctx, section),
            SettingsInteraction::OpenUrl(url) => {
                if platform::open_url(url).is_err() {
                    ctx.toast.show("Could not open your browser".to_string());
                }
            }
            SettingsInteraction::AddSongDirectory => self.pick_song_directory(ctx),
            SettingsInteraction::RemoveSongDirectory(idx) => {
                ctx.config.remove_song_directory(idx);
                ctx.config.save();
                self.read_built_in(ctx);
                ctx.rescan_library();
            }
            SettingsInteraction::RescanLibrary => ctx.rescan_library(),
            SettingsInteraction::CreateLocalProfile(_)
            | SettingsInteraction::SwitchLocalProfile(_)
            | SettingsInteraction::RenameLocalProfile(..)
            | SettingsInteraction::DeleteLocalProfile(_)
            | SettingsInteraction::SetLocalProfileKids(..) => {
                let root = neothesia_core::utils::resources::installation_data_dir();
                match profile_action(root.as_deref(), &interaction) {
                    Some(ProfileAction::Request(request)) => ctx.profile_request = Some(request),
                    Some(ProfileAction::Changed(message)) => {
                        ctx.refresh_players();
                        ctx.toast.success(message);
                    }
                    Some(ProfileAction::Failed(message)) => ctx.toast.error(message),
                    None => {}
                }
            }
            SettingsInteraction::ShareScores(on) => {
                ctx.config.set_share_scores(on);
                ctx.config.save();
            }
            SettingsInteraction::SpaceSync(on) => {
                ctx.config.set_sync_space(Some(on));
                ctx.config.save();
                if on {
                    ctx.community.sync_now();
                }
            }
            SettingsInteraction::RenameDevice(name) => ctx
                .community
                .submit(crate::community::Request::RenameDevice(name)),
            SettingsInteraction::RemoveDevice(key) => ctx
                .community
                .submit(crate::community::Request::RemoveDevice(key)),
            SettingsInteraction::LinkDevice => {
                if self.community.begin_link() {
                    ctx.community.submit(crate::community::Request::LinkStart);
                }
            }
            SettingsInteraction::SaveSpaceCopy => self.save_space_copy(ctx),
            SettingsInteraction::DeleteSpace => {
                ctx.community.submit(crate::community::Request::DeleteSpace)
            }
            SettingsInteraction::NewRecoveryCode => {
                if self.community.begin_new_code() {
                    ctx.community
                        .submit(crate::community::Request::NewRecoveryCode);
                }
            }
            SettingsInteraction::HideRecoveryCode => self.community.hide_code(),
            SettingsInteraction::ForgetAccount => {
                ctx.community.submit(crate::community::Request::Forget)
            }
            SettingsInteraction::DeleteAccount => ctx
                .community
                .submit(crate::community::Request::DeleteAccount),
            SettingsInteraction::AddSoundFontFolder => self.pick_soundfont_folder(ctx),
            SettingsInteraction::RemoveSoundFontFolder(idx) => {
                ctx.config.synth_config.remove_soundfont_folder(idx);
                ctx.config.save();
                self.ui.piano.needs_refresh = true;
            }
            SettingsInteraction::PianoSoundSelect {
                path,
                bank,
                program,
            } => {
                ctx.config
                    .set_bank_selection(neothesia_core::config::BankSelectionV1 {
                        path,
                        bank,
                        program,
                    });
                ctx.config.save();
                ctx.output_manager.sync_from_config(&ctx.config);
            }
            SettingsInteraction::PianoSoundTone(tone) => {
                if let Some(path) = self.ensure_selection(ctx) {
                    ctx.config.set_tone_for(&path, tone);
                    ctx.config.save();
                    let tone = ctx.config.tone_for(&path);
                    ctx.output_manager.apply_tone(&tone);
                }
            }
            SettingsInteraction::PianoSoundShowAll(show) => {
                ctx.config.set_show_all_instruments(show);
                ctx.config.save();
            }
            SettingsInteraction::PianoSoundPreview { path, preset } => {
                if ctx.output_manager.is_previewing() {
                    ctx.output_manager.cancel_preview();
                } else if ctx.resume_song.is_none() {
                    ctx.output_manager.preview(path, preset);
                }
            }
            SettingsInteraction::PianoSoundImport => self.start_import(ctx),
            SettingsInteraction::PianoSoundRemove(path) => {
                let banks =
                    crate::sound::bank::list_banks(None, &crate::sound::bank::imported_dir(), &[]);
                if let Some(entry) = banks.iter().find(|b| b.path == path)
                    && let Err(e) = crate::sound::bank::remove_bank(entry)
                {
                    ctx.toast.show(format!("Could not remove: {e}"));
                }
                ctx.output_manager.sync_from_config(&ctx.config);
                self.ui.piano.needs_refresh = true;
            }
            SettingsInteraction::DeviceSettingsChanged(id, settings) => {
                if id.0 == ::devices::MIC_ID
                    && settings.enabled
                    && ctx.config.mic_settings(&id.0).is_none()
                {
                    // First time: remember it and suggest headphones.
                    ctx.config.set_mic_settings(&id.0, Default::default());
                    ctx.toast.show(
                        "Tip: use headphones so the microphone only hears your piano".to_string(),
                    );
                }
                ctx.midi_input
                    .set_device_settings(&id, settings, &mut ctx.config);
            }
            SettingsInteraction::LumiSettingsChanged(id, settings) => {
                ctx.config.set_lumi_settings(&id.0, settings);
                ctx.config.save();
                // Pushed to the LUMI by the main loop's next driver update.
                ctx.lumi
                    .set_config(&id, ctx.config.lumi_settings(&id.0).cloned());
            }
            SettingsInteraction::MicrophoneSettingsChanged(settings) => {
                let enabled = ctx
                    .midi_input
                    .settings()
                    .get(&::devices::DeviceId(::devices::MIC_ID.into()))
                    .is_some_and(|s| s.enabled);
                ctx.midi_input
                    .set_microphone(enabled, settings, &mut ctx.config);
            }
            SettingsInteraction::MicrophoneSensitivityChanged(settings) => {
                ctx.midi_input
                    .set_microphone_sensitivity(settings, &mut ctx.config);
            }
            SettingsInteraction::MicrophoneSensitivityCommitted => ctx.config.save(),
            SettingsInteraction::OutputDeviceSelected(device) => {
                log::info!("Output device selected: {}", device);
                if let Some(desc) = ctx
                    .output_manager
                    .outputs()
                    .into_iter()
                    .find(|o| o.to_string() == device)
                {
                    ctx.output_manager.connect(desc);
                }
                ctx.config.set_output(Some(device));
                ctx.config.save();
            }
            SettingsInteraction::AudioGainChanged(_) => {
                data::apply(&mut ctx.config, &mut self.replaced_theme, &interaction);
                // Heard at once, not at the next start.
                if let Some(gain) = data::live_audio_gain(&interaction, &ctx.config) {
                    ctx.output_manager.connection().set_gain(gain);
                }
                ctx.config.save();
            }
            SettingsInteraction::PlaybackGainChanged(gain) => {
                ctx.config.set_playback_gain(gain);
                ctx.config.save();
            }
            SettingsInteraction::PianoRangeChanged(..)
            | SettingsInteraction::UseComputerKeyboard(_)
            | SettingsInteraction::ComputerKeyboardChoice(_) => {
                if data::apply(&mut ctx.config, &mut self.replaced_theme, &interaction) {
                    ctx.config.save();
                }
            }
            SettingsInteraction::ShowLumiOptions(device) => {
                self.lumi_open = device;
                crate::ui::kit::containers::scroll_to(
                    view::scroll_id(SettingsSection::Devices),
                    0.0,
                );
            }
            SettingsInteraction::ShowLightPlugins(open) => {
                self.plugins_open = open;
                if open {
                    self.plugins = store::list();
                }
                crate::ui::kit::containers::scroll_to(
                    view::scroll_id(SettingsSection::Devices),
                    0.0,
                );
            }
            SettingsInteraction::LightPluginAssign(device, key) => {
                ctx.config.set_light_plugin(&device.0, key.as_deref());
                ctx.config.save();
            }
            SettingsInteraction::LightPluginDelete(key) => self.delete_plugin(ctx, &key),
            SettingsInteraction::LightPluginImport => self.import_plugin(ctx),
            SettingsInteraction::VelocityEnabledToggled(enabled) => {
                ctx.config.set_velocity_enabled(enabled);
                ctx.config.save();
            }
            SettingsInteraction::VelocityMinChanged(val) => {
                ctx.config.set_velocity_min(val);
                ctx.config.save();
            }
            SettingsInteraction::PressureSensitivityChanged(val) => {
                ctx.config.set_pressure_sensitivity(val);
                ctx.config.save();
            }
            // Leave the page (see `data::leave_event`), or are not sent yet.
            SettingsInteraction::LightPluginEdit(_)
            | SettingsInteraction::ShareLightPlugin(_)
            | SettingsInteraction::GetLightPlugins
            | SettingsInteraction::AddPlaces
            | SettingsInteraction::GetSpaceBack
            | SettingsInteraction::RunSetup
            | SettingsInteraction::CalibrateMicrophone
            | SettingsInteraction::Back => {}
        }
    }

    fn pick_song_directory(&mut self, ctx: &mut Context) {
        ctx.add_song_source();
        self.read_built_in(ctx);
    }

    fn pick_soundfont_folder(&mut self, ctx: &mut Context) {
        if let Some(folder) = platform::dialog::FileDialog::new().pick_folder() {
            log::info!("Selected soundfont folder: {:?}", folder);
            ctx.config.synth_config.add_soundfont_folder(folder);
            ctx.config.save();
            self.ui.piano.needs_refresh = true;
        }
    }

    /// Makes sure a bank is selected so tone edits have a bank to belong to.
    fn ensure_selection(&mut self, ctx: &mut Context) -> Option<std::path::PathBuf> {
        if let Some(sel) = ctx.config.bank_selection() {
            return Some(sel.path.clone());
        }
        let path = crate::utils::resources::default_sf2()?;
        ctx.config
            .set_bank_selection(neothesia_core::config::BankSelectionV1 {
                path: path.clone(),
                bank: 0,
                program: 0,
            });
        Some(path)
    }

    /// Delete a plug-in and take it from the keyboards that used it.
    fn delete_plugin(&mut self, ctx: &mut Context, key: &str) {
        if let Err(e) = delete_and_unassign(&mut ctx.config, key) {
            ctx.toast
                .error(format!("Could not delete the plug-in: {e}"));
            return;
        }
        self.plugins = store::list();
    }

    fn import_plugin(&mut self, ctx: &mut Context) {
        let dialog =
            platform::dialog::FileDialog::new().add_filter("Light plug-in", &["lightplugin"]);
        self.plugin_pick = Some(platform::dialog::ask_for_file(dialog, PLUGIN_LIMITS));
        self.take_picks(ctx);
    }

    /// Asks for a file, then copies it into the banks folder on a worker thread.
    fn start_import(&mut self, ctx: &mut Context) {
        let dialog = platform::dialog::FileDialog::new()
            .add_filter("Sound bank", &["sf2", "sf3", "SF2", "SF3"]);
        self.bank_pick = Some(platform::dialog::ask_for_file(
            dialog,
            crate::added_songs::BANK_LIMITS,
        ));
        self.take_picks(ctx);
    }

    /// Uses the files chosen since the last frame. On a computer the choice is there as
    /// soon as the dialog closes.
    fn take_picks(&mut self, ctx: &mut Context) {
        if let Some(picked) = self.plugin_pick.as_ref().and_then(|p| p.poll()) {
            self.plugin_pick = None;
            if !picked.refused.is_empty() {
                ctx.toast.error("Could not open the file.");
            }
            let Some(path) = picked.files.into_iter().next() else {
                return;
            };
            match store::import(&path) {
                Ok(_) => {
                    self.plugins = store::list();
                    ctx.toast.success("Plug-in added");
                }
                Err(e) => ctx.toast.error(format!(
                    "Could not open the file. {}",
                    plain_import_error(&e)
                )),
            }
            platform::dialog::discard(&path);
        }
        if let Some(picked) = self.bank_pick.as_ref().and_then(|p| p.poll()) {
            self.bank_pick = None;
            if let Some(refused) = picked.refused.first() {
                ctx.toast.show(match refused.reason {
                    platform::dialog::Refusal::TooLarge => "Import failed: the file is too large",
                    platform::dialog::Refusal::NoSpace => {
                        "Import failed: not enough space in this browser"
                    }
                    platform::dialog::Refusal::Unreadable => {
                        "Import failed: the file could not be read"
                    }
                });
            }
            let Some(src) = picked.files.into_iter().next() else {
                return;
            };
            let (tx, rx) = std::sync::mpsc::channel();
            self.import_rx = Some(rx);
            let spawned = platform::task::spawn("bank-import", move || {
                let dir = crate::sound::bank::imported_dir();
                let result = crate::sound::bank::import_bank(&src, &dir);
                platform::dialog::discard(&src);
                tx.send(result).ok();
            });
            if spawned.is_err() {
                self.import_rx = None;
            }
        }
    }

    fn poll_import(&mut self, ctx: &mut Context) {
        let Some(rx) = &self.import_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(result) => {
                ctx.bank_imported(result);
                self.import_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.import_rx = None,
        }
    }
}

impl PlyScene for SettingsScene {
    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Settings)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Settings)
    }

    fn on_reselect(&mut self) {
        crate::ui::kit::containers::scroll_to(view::scroll_id(self.section), 0.0);
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        // A click in the list, or a deep link that arrived while the page was open.
        if let Some(section) = self.pending_section.take() {
            self.select(ctx, section);
        } else if ctx.settings_section != self.section {
            self.select(ctx, ctx.settings_section);
        }
        self.take_picks(ctx);
        self.poll_import(ctx);
        if std::mem::take(&mut ctx.banks_changed) {
            self.ui.piano.needs_refresh = true;
        }
        if self.section == SettingsSection::PianoSound {
            self.update_piano_sound(ctx);
        }
        if self.section == SettingsSection::Community {
            self.update_community(ctx);
        }

        let mut event = None;
        for interaction in std::mem::take(&mut self.pending) {
            match data::leave_event(&interaction) {
                Some(e) => {
                    if matches!(
                        interaction,
                        SettingsInteraction::LightPluginEdit(_)
                            | SettingsInteraction::ShareLightPlugin(_)
                            | SettingsInteraction::GetLightPlugins
                    ) {
                        ctx.light_plugins_page = true;
                    }
                    if matches!(interaction, SettingsInteraction::AddPlaces) {
                        // Community opens on My space.
                        ctx.community.space.reopen = true;
                    }
                    event = event.or(Some(e));
                }
                None => self.handle_interaction(ctx, interaction),
            }
        }
        // After the choices, so the next frame draws what they changed.
        self.refresh_values(ctx);
        event
    }

    fn on_library_updated(&mut self, ctx: &mut Context) {
        self.read_song_count(ctx);
    }

    fn render(&mut self, ctx: &mut Context) {
        let (w, _) = crate::gfx::virtual_size();
        let props = view::Props {
            section: self.section,
            rail: shell_layout(w).rail,
            back: ctx.resume_song.is_some(),
            values: self.values.clone(),
        };
        let out = view::draw(&mut self.ui, &props, content_rect());
        if out.section.is_some() {
            self.pending_section = out.section;
        }
        self.pending.extend(out.interactions);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use SettingsInteraction as I;

    #[test]
    fn switching_asks_the_app_and_leaves_the_registry_alone() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            profile_action(Some(dir.path()), &I::SwitchLocalProfile("nova".into())),
            Some(ProfileAction::Request(ProfileRequest::Switch(
                "nova".into()
            )))
        );
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn profiles_are_created_renamed_and_removed_without_switching() {
        let dir = tempfile::tempdir().unwrap();
        let act = |i: I| profile_action(Some(dir.path()), &i).unwrap();
        let names = || {
            let store = ProfileStore::open(dir.path()).unwrap();
            assert_eq!(store.active().id, "default");
            store
                .profiles()
                .iter()
                .map(|p| p.name.clone())
                .collect::<Vec<_>>()
        };

        assert_eq!(
            act(I::CreateLocalProfile("Nova".into())),
            ProfileAction::Changed("Created profile Nova".into())
        );
        assert_eq!(names(), ["Default", "Nova"]);
        assert!(matches!(
            act(I::RenameLocalProfile("nova".into(), "Robin".into())),
            ProfileAction::Changed(_)
        ));
        assert_eq!(names(), ["Default", "Robin"]);
        assert_eq!(
            act(I::SetLocalProfileKids("nova".into(), true)),
            ProfileAction::Changed("Kids mode turned on".into())
        );
        assert!(crate::profiles::Players::read(dir.path()).list[1].kids);
        assert_eq!(
            act(I::SetLocalProfileKids("nova".into(), false)),
            ProfileAction::Changed("Kids mode turned off".into())
        );
        assert!(!crate::profiles::Players::read(dir.path()).list[1].kids);
        assert!(matches!(
            act(I::SetLocalProfileKids("default".into(), true)),
            ProfileAction::Failed(m) if m.starts_with("Could not change profile: ")
        ));
        assert!(matches!(
            act(I::DeleteLocalProfile("nova".into())),
            ProfileAction::Changed(_)
        ));
        assert_eq!(names(), ["Default"]);
        assert!(matches!(
            act(I::DeleteLocalProfile("default".into())),
            ProfileAction::Failed(m) if m.starts_with("Could not remove profile: ")
        ));
    }

    #[test]
    fn other_choices_are_not_profile_actions() {
        assert_eq!(profile_action(None, &I::RescanLibrary), None);
        assert!(matches!(
            profile_action(None, &I::CreateLocalProfile("Nova".into())),
            Some(ProfileAction::Failed(_))
        ));
    }
}

#[cfg(test)]
mod delete_tests {
    use super::*;
    use light_plugins::{Body, LightPlugin, Template};

    #[test]
    fn deleting_a_plug_in_takes_it_from_its_keyboards_only() {
        let plugin = LightPlugin {
            format: 1,
            id: "plugin".into(),
            name: "Settings delete".into(),
            keyboard: String::new(),
            body: Body::Blocks(Template::OneColour.blocks()),
            rules: light_plugins::default_rules(),
        };
        let key = store::save(None, &plugin).unwrap();
        let mut config = Config::for_tests();
        config.set_light_plugin("First", Some(&key));
        config.set_light_plugin("Second", Some(&key));
        config.set_light_plugin("Third", Some("another"));
        delete_and_unassign(&mut config, &key).unwrap();
        assert!(store::load(&key).is_err());
        assert_eq!(config.light_plugins().keys().collect::<Vec<_>>(), ["Third"]);
        assert!(delete_and_unassign(&mut config, &key).is_err());
    }
}
