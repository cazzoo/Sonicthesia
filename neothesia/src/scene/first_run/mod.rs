//! First-run: the setup flow a new player sees once. Full screen, no sidebar.
//!
//! The step machine lives in `steps`, the pure key-test model and painting in `key_test`, and
//! the widgets in `view`; this file wires them to the app.

mod key_test;
mod steps;
mod view;

use std::time::{Duration, Instant};

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::ui::shell::content_rect;
use devices::{DeviceKind, DeviceSettings};
use key_test::Played;
use steps::{FirstRun, Outcome, device_rows, mic_enabled};
use view::{Action, ViewModel};

pub struct FirstRunScene {
    flow: FirstRun,
    played: Played,
    last_note_at: Option<Instant>,
    pending: Option<Action>,
}

impl FirstRunScene {
    pub fn new() -> Self {
        Self {
            flow: FirstRun::new(),
            played: Played::default(),
            last_note_at: None,
            pending: None,
        }
    }

    /// Make the device at `index` of the MIDI list the only enabled MIDI input.
    fn select_device(ctx: &mut Context, index: usize) {
        let list: Vec<_> = ctx
            .midi_input
            .devices()
            .into_iter()
            .filter(|(info, _, _)| info.kind != DeviceKind::Microphone)
            .collect();
        for (i, (info, settings, _)) in list.into_iter().enumerate() {
            let enabled = i == index;
            if settings.enabled != enabled {
                let next = DeviceSettings { enabled, ..settings };
                ctx.midi_input.set_device_settings(&info.id, next, &mut ctx.config);
            }
        }
    }

    fn toggle_mic(ctx: &mut Context) {
        let on = !mic_enabled(&ctx.midi_input.devices());
        let settings = ctx
            .config
            .mic_settings(devices::MIC_ID)
            .cloned()
            .unwrap_or_default();
        ctx.midi_input.set_microphone(on, settings, &mut ctx.config);
        if on {
            ctx.toast
                .show("Tip: use headphones so the microphone only hears your piano");
        }
    }
}

impl PlyScene for FirstRunScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        match self.pending.take()? {
            Action::Next => self.flow.next(),
            Action::Back => self.flow.back(),
            Action::SkipAll => match self.flow.skip_all() {
                Outcome::Finished => return Some(NeothesiaEvent::FinishFirstRun),
            },
            Action::Finish => return Some(NeothesiaEvent::FinishFirstRun),
            Action::SelectDevice(i) => Self::select_device(ctx, i),
            Action::ToggleMic => Self::toggle_mic(ctx),
        }
        None
    }

    fn render(&mut self, ctx: &mut Context) {
        // Refreshed every frame, so a keyboard plugged in now shows up now.
        let devices = ctx.midi_input.devices();
        let rows = device_rows(&devices, self.last_note_at.map(|t| t.elapsed()));
        let vm = ViewModel {
            step: self.flow.step(),
            devices: &rows,
            mic_on: mic_enabled(&devices),
            lit: &self.played.lit,
            last: self.played.last,
        };
        if let Some(action) = view::draw(&vm, content_rect()) {
            self.pending = Some(action);
        }
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &midi_file::midly::MidiMessage) {
        self.played.on_message(message);
        if matches!(message, midi_file::midly::MidiMessage::NoteOn { .. }) {
            self.last_note_at = Some(Instant::now());
        }
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::layout::Rect;
    use neothesia_core::design::studio::ThemeKind;
    use steps::{DeviceRow, DeviceStatus, Step};

    fn rows() -> Vec<DeviceRow> {
        vec![
            DeviceRow {
                index: 0,
                name: "Digital Piano".into(),
                detail: "MIDI keyboard",
                selected: true,
                status: DeviceStatus::ReceivingNotes,
            },
            DeviceRow {
                index: 1,
                name: "Stage 61".into(),
                detail: "MIDI keyboard",
                selected: false,
                status: DeviceStatus::Connected,
            },
        ]
    }

    /// Headless gfx frame of every step in every theme, at a wide and a narrow canvas.
    #[test]
    fn every_step_draws_in_every_theme_without_panic() {
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let devices = rows();
        let lit = [60u8, 61];
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for step in Step::ALL {
                    for empty in [false, true] {
                        kit::reset();
                        let vm = ViewModel {
                            step,
                            devices: if empty { &[] } else { &devices },
                            mic_on: empty,
                            lit: &lit,
                            last: (!empty).then_some((60, 82)),
                        };
                        let mut shapes = 0;
                        for _ in 0..2 {
                            let raw = egui::RawInput {
                                screen_rect: Some(egui::Rect::from_min_size(
                                    egui::Pos2::ZERO,
                                    egui::vec2(w, gfx::VIRTUAL_H),
                                )),
                                ..Default::default()
                            };
                            let mut out = crate::ui::theme::with_theme(kind, || {
                                ctx.run_ui(raw, |ui| {
                                    gfx::begin_frame(ui.ctx());
                                    gfx::set_virtual_camera(w);
                                    kit::begin_frame_with(FrameInput::default());
                                    view::draw(&vm, Rect::new(0.0, 0.0, w, gfx::VIRTUAL_H));
                                    kit::end_frame();
                                    gfx::end_frame();
                                })
                            });
                            out.textures_delta.clear();
                            shapes = out.shapes.len();
                        }
                        assert!(shapes > 0, "{step:?} in {kind:?} at {w} drew nothing");
                    }
                }
            }
        }
        kit::reset();
    }

    /// One kit frame of `draw` with `input`; returns its action.
    fn run(step: Step, input: FrameInput) -> Option<Action> {
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let devices = rows();
        let vm = ViewModel { step, devices: &devices, mic_on: false, lit: &[], last: None };
        let mut action = None;
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                gfx::begin_frame(ui.ctx());
                gfx::set_virtual_camera(gfx::VIRTUAL_W);
                kit::begin_frame_with(input.clone());
                action = view::draw(&vm, Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                kit::end_frame();
                gfx::end_frame();
            });
            out.textures_delta.clear();
        }
        action
    }

    #[test]
    fn escape_goes_back_except_on_welcome() {
        kit::reset();
        let esc = || kit::testing::keys(&[gfx::KeyCode::Escape]);
        assert_eq!(run(Step::Keyboard, esc()), Some(Action::Back));
        kit::reset();
        assert_eq!(run(Step::Done, esc()), Some(Action::Back));
        kit::reset();
        assert_eq!(run(Step::Welcome, esc()), None);
        kit::reset();
    }
}
