//! Microphone calibration: a full-screen flow of four steps (get ready, quiet, timing,
//! result). The measurement lives in `crate::mic_calibration`; the state and its tests in
//! `data`, the painting in `view`.

mod data;
mod view;

use std::time::Duration;

use midi_file::midly::{MidiMessage, num::u7};
use neothesia_core::config::MicSettingsV1;

use super::PlyScene;
use super::ply_scene::SceneLayout;
use crate::NeothesiaEvent;
use crate::context::Context;
use crate::mic_calibration::{CLICK_NOTE, is_calibration_onset};
use crate::mic_filter::now_secs;
use crate::scene::settings::SettingsSection;
use crate::ui::shell::content_rect;
use data::{Action, State, cal_step, clicks_audible, on_escape};
use devices::mic::MicStatus;
use view::ViewModel;

const CLICK_LENGTH_SECS: f64 = 0.15;

pub struct MicCalibrationScene {
    state: State,
    /// The microphone, its level and the output, read in `update` (never in `render`).
    status: MicStatus,
    level_db: f32,
    audible: bool,
    input: String,
}

impl MicCalibrationScene {
    pub fn new(ctx: &Context) -> Self {
        let mut scene = Self {
            state: State::default(),
            status: MicStatus::Off,
            level_db: -60.0,
            audible: true,
            input: String::new(),
        };
        scene.refresh(ctx);
        scene
    }

    fn refresh(&mut self, ctx: &Context) {
        self.status = ctx.midi_input.microphone_status();
        self.level_db = ctx.midi_input.microphone_level_db();
        self.audible = clicks_audible(ctx.config.output());
        self.input = ctx
            .config
            .mic_settings(devices::MIC_ID)
            .and_then(|s| s.input_device.clone())
            .unwrap_or_else(|| "System default".to_string());
    }

    fn accept(ctx: &mut Context, latency_ms: f32, noise_floor_db: f32) {
        let mut settings: MicSettingsV1 =
            ctx.config.mic_settings(devices::MIC_ID).cloned().unwrap_or_default();
        settings.latency_ms = latency_ms;
        settings.noise_floor_db = noise_floor_db;
        settings.calibrated = true;
        let enabled = ctx
            .midi_input
            .settings()
            .get(&devices::DeviceId(devices::MIC_ID.into()))
            .is_some_and(|s| s.enabled);
        ctx.midi_input.set_microphone(enabled, settings, &mut ctx.config);
    }

    fn click_off(ctx: &mut Context) {
        ctx.output_manager.connection().midi_event(
            0u8.into(),
            MidiMessage::NoteOff { key: u7::new(CLICK_NOTE), vel: u7::new(0) },
        );
    }
}

impl PlyScene for MicCalibrationScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let now = now_secs();
        self.refresh(ctx);
        let level = self.level_db;
        if let Some(cal) = &mut self.state.calibration {
            let onsets = std::mem::take(&mut self.state.onsets);
            if cal.update(now, level, &onsets) {
                ctx.output_manager.connection().midi_event(
                    0u8.into(),
                    MidiMessage::NoteOn { key: u7::new(CLICK_NOTE), vel: u7::new(100) },
                );
                self.state.click_off_at = Some(now + CLICK_LENGTH_SECS);
            }
        }
        if let Some(t) = self.state.click_off_at
            && now >= t
        {
            self.state.click_off_at = None;
            Self::click_off(ctx);
        }
        match self.state.pending.take()? {
            // Start and Retry both begin at the silence.
            Action::Start | Action::Retry => {
                self.state.start(now);
                None
            }
            Action::Accept { latency_ms, noise_floor_db } => {
                Self::accept(ctx, latency_ms, noise_floor_db);
                Some(NeothesiaEvent::Back)
            }
            Action::Cancel => {
                if self.state.click_off_at.take().is_some() {
                    Self::click_off(ctx);
                }
                on_escape(&mut self.state)
            }
            Action::OpenMidiSettings => Some(NeothesiaEvent::ShowSettingsSection(SettingsSection::Midi)),
        }
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &MidiMessage) {
        // Only C4 counts: the click, harmonics and subharmonics must not.
        if is_calibration_onset(message) {
            self.state.onsets.push(now_secs());
        }
    }

    fn handle_midi_event_at(&mut self, channel: u8, message: &MidiMessage, _offset: f64) {
        // Calibration measures the raw delay: no latency compensation here.
        self.handle_midi_event(channel, message);
    }

    fn render(&mut self, _ctx: &mut Context) {
        let step = cal_step(
            &self.status,
            self.state.calibration.as_ref(),
            now_secs() - self.state.started_at,
            self.audible,
        );
        let vm = ViewModel { step: &step, input: &self.input, level_db: self.level_db };
        if let Some(action) = view::draw(&vm, content_rect()).action {
            // Start never runs while the clicks would be silent.
            if action != Action::Start || self.audible {
                self.state.pending = Some(action);
            }
        }
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }
}
