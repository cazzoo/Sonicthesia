//! Settings: the inner list of sections and the chosen section's cards, inside the shell.
//!
//! The page state is pure ([`data`]); `render` only draws it and carries the player's choices
//! out as [`SettingsInteraction`]s that `update` applies to the config and the devices.

pub mod data;
pub mod view;

use std::time::Duration;

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::settings::SettingsInteraction;
use crate::ui::shell::{SidebarItem, content_rect, shell_layout};
pub use data::SettingsSection;

/// The audio and MIDI hardware, listed when the scene is built and when Devices or MIDI is
/// shown. Listing opens the system's device APIs, so it never happens while drawing.
#[derive(Default)]
struct Enumerations {
    /// Microphone inputs, for the Devices section.
    #[allow(dead_code)] // read by Devices (batch 5, Task 7)
    mic_inputs: Vec<String>,
    /// Sound outputs, for the MIDI section.
    #[allow(dead_code)] // read by MIDI (batch 5, Task 8)
    outputs: Vec<String>,
}

impl Enumerations {
    fn read(ctx: &Context) -> Self {
        Self {
            mic_inputs: ctx.midi_input.microphone_inputs(),
            outputs: ctx.output_manager.outputs().iter().map(|o| o.to_string()).collect(),
        }
    }
}

pub struct SettingsScene {
    section: SettingsSection,
    ui: view::SettingsUi,
    /// Chosen in `render`, applied in `update`.
    pending_section: Option<SettingsSection>,
    pending: Vec<SettingsInteraction>,
    enumerated: Enumerations,
    /// Result of a bank import running on a worker thread.
    import_rx: Option<std::sync::mpsc::Receiver<Result<std::path::PathBuf, String>>>,
}

impl SettingsScene {
    /// Opens on the section last shown this session (a deep link sets it first).
    pub fn new(ctx: &mut Context) -> Self {
        Self {
            section: ctx.settings_section,
            ui: view::SettingsUi::default(),
            pending_section: None,
            pending: Vec::new(),
            enumerated: Enumerations::read(ctx),
            import_rx: None,
        }
    }

    fn select(&mut self, ctx: &mut Context, section: SettingsSection) {
        self.section = section;
        ctx.settings_section = section;
        if data::reads_hardware(section) {
            self.enumerated = Enumerations::read(ctx);
        }
    }

    fn handle_interaction(&mut self, ctx: &mut Context, interaction: SettingsInteraction) {
        match interaction {
            SettingsInteraction::None => {}
            SettingsInteraction::AddSongDirectory => self.pick_song_directory(ctx),
            SettingsInteraction::RemoveSongDirectory(idx) => {
                ctx.config.remove_song_directory(idx);
                ctx.config.save();
            }
            SettingsInteraction::AddSoundFontFolder => self.pick_soundfont_folder(ctx),
            SettingsInteraction::RemoveSoundFontFolder(idx) => {
                ctx.config.synth_config.remove_soundfont_folder(idx);
                ctx.config.save();
            }
            SettingsInteraction::PianoSoundSelect { path, bank, program } => {
                ctx.config.set_bank_selection(neothesia_core::config::BankSelectionV1 { path, bank, program });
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
            SettingsInteraction::PianoSoundImport => self.start_import(),
            SettingsInteraction::PianoSoundRemove(path) => {
                let banks = crate::sound::bank::list_banks(None, &crate::sound::bank::imported_dir(), &[]);
                if let Some(entry) = banks.iter().find(|b| b.path == path)
                    && let Err(e) = crate::sound::bank::remove_bank(entry)
                {
                    ctx.toast.show(format!("Could not remove: {e}"));
                }
                ctx.output_manager.sync_from_config(&ctx.config);
            }
            SettingsInteraction::DeviceSettingsChanged(id, settings) => {
                if id.0 == ::devices::MIC_ID && settings.enabled && ctx.config.mic_settings(&id.0).is_none() {
                    // First time: remember it and suggest headphones.
                    ctx.config.set_mic_settings(&id.0, Default::default());
                    ctx.toast.show("Tip: use headphones so the microphone only hears your piano".to_string());
                }
                ctx.midi_input.set_device_settings(&id, settings, &mut ctx.config);
            }
            SettingsInteraction::LumiSettingsChanged(id, settings) => {
                ctx.config.set_lumi_settings(&id.0, settings);
                ctx.config.save();
                // Pushed to the LUMI by the main loop's next driver update.
                ctx.lumi.set_config(&id, ctx.config.lumi_settings(&id.0).cloned());
            }
            SettingsInteraction::MicrophoneSettingsChanged(settings) => {
                let enabled = ctx
                    .midi_input
                    .settings()
                    .get(&::devices::DeviceId(::devices::MIC_ID.into()))
                    .is_some_and(|s| s.enabled);
                ctx.midi_input.set_microphone(enabled, settings, &mut ctx.config);
            }
            SettingsInteraction::MicrophoneSensitivityChanged(settings) => {
                ctx.midi_input.set_microphone_sensitivity(settings, &mut ctx.config);
            }
            SettingsInteraction::MicrophoneSensitivityCommitted => ctx.config.save(),
            SettingsInteraction::OutputDeviceSelected(device) => {
                log::info!("Output device selected: {}", device);
                if let Some(desc) = ctx.output_manager.outputs().into_iter().find(|o| o.to_string() == device) {
                    ctx.output_manager.connect(desc);
                }
                ctx.config.set_output(Some(device));
                ctx.config.save();
            }
            SettingsInteraction::AudioGainChanged(gain) => {
                ctx.config.set_audio_gain(gain);
                ctx.config.save();
            }
            SettingsInteraction::PlaybackGainChanged(gain) => {
                ctx.config.set_playback_gain(gain);
                ctx.config.save();
            }
            SettingsInteraction::PianoRangeStartChanged(start) => {
                ctx.config.set_piano_range_start(start);
                ctx.config.save();
            }
            SettingsInteraction::PianoRangeEndChanged(end) => {
                ctx.config.set_piano_range_end(end);
                ctx.config.save();
            }
            SettingsInteraction::VelocityEnabledToggled(enabled) => {
                ctx.config.set_velocity_enabled(enabled);
                ctx.config.save();
            }
            SettingsInteraction::VelocityMinChanged(val) => {
                ctx.config.set_velocity_min(val);
                ctx.config.save();
            }
            SettingsInteraction::VelocityMaxChanged(val) => {
                ctx.config.set_velocity_max(val);
                ctx.config.save();
            }
            SettingsInteraction::PressureSensitivityChanged(val) => {
                ctx.config.set_pressure_sensitivity(val);
                ctx.config.save();
            }
            // Leave the page (see `data::leave_event`), or are not sent yet.
            SettingsInteraction::ResetToDefaults
            | SettingsInteraction::RunSetup
            | SettingsInteraction::CalibrateMicrophone
            | SettingsInteraction::Back => {}
        }
    }

    fn pick_song_directory(&mut self, ctx: &mut Context) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            log::info!("Selected song directory: {:?}", folder);
            ctx.config.add_song_directory(folder);
            ctx.config.save();
        }
    }

    fn pick_soundfont_folder(&mut self, ctx: &mut Context) {
        if let Some(folder) = rfd::FileDialog::new().pick_folder() {
            log::info!("Selected soundfont folder: {:?}", folder);
            ctx.config.synth_config.add_soundfont_folder(folder);
            ctx.config.save();
        }
    }

    /// Makes sure a bank is selected so tone edits have a bank to belong to.
    fn ensure_selection(&mut self, ctx: &mut Context) -> Option<std::path::PathBuf> {
        if let Some(sel) = ctx.config.bank_selection() {
            return Some(sel.path.clone());
        }
        let path = crate::utils::resources::default_sf2()?;
        ctx.config.set_bank_selection(neothesia_core::config::BankSelectionV1 {
            path: path.clone(),
            bank: 0,
            program: 0,
        });
        Some(path)
    }

    /// Asks for a file, then copies it into the banks folder on a worker thread.
    fn start_import(&mut self) {
        let Some(src) = rfd::FileDialog::new().add_filter("Sound bank", &["sf2", "sf3", "SF2", "SF3"]).pick_file() else {
            return;
        };
        let (tx, rx) = std::sync::mpsc::channel();
        self.import_rx = Some(rx);
        let spawned = std::thread::Builder::new().name("bank-import".into()).spawn(move || {
            let dir = crate::sound::bank::imported_dir();
            tx.send(crate::sound::bank::import_bank(&src, &dir)).ok();
        });
        if spawned.is_err() {
            self.import_rx = None;
        }
    }

    fn poll_import(&mut self, ctx: &mut Context) {
        let Some(rx) = &self.import_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(path)) => {
                let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                ctx.toast.show(format!("Imported {name}"));
                ctx.progress_event(crate::progress::events::ProgressEvent::Used {
                    feature: crate::progress::events::Feature::ImportedBank,
                    secs: 0.0,
                });
                self.import_rx = None;
            }
            Ok(Err(e)) => {
                ctx.toast.show(format!("Import failed: {e}"));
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
        self.poll_import(ctx);

        let mut event = None;
        for interaction in std::mem::take(&mut self.pending) {
            match data::leave_event(&interaction) {
                Some(e) => event = event.or(Some(e)),
                None => self.handle_interaction(ctx, interaction),
            }
        }
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        let (w, _) = crate::gfx::virtual_size();
        let props = view::Props {
            section: self.section,
            rail: shell_layout(w).rail,
            back: ctx.resume_song.is_some(),
        };
        let out = view::draw(&mut self.ui, &props, content_rect());
        if out.section.is_some() {
            self.pending_section = out.section;
        }
        self.pending.extend(out.interactions);
    }
}
