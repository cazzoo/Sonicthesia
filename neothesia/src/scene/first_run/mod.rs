//! First-run: the setup flow a new player sees once. Full screen, no sidebar.
//!
//! The step machine lives in `steps`, the pure key-test model and painting in `key_test`, and
//! the widgets in `view`; this file wires them to the app.

mod key_test;
mod steps;
mod view;
#[cfg(test)]
pub(crate) use tests::text_scale_shots;

use platform::time::{Duration, Instant};

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::ui::kit::overlay::Overlays;
use crate::ui::shell::content_rect;
use devices::{DeviceKind, DeviceSettings};
use key_test::Played;
use steps::{FirstRun, Outcome, device_rows, folder_label, mic_enabled, output_options};
use view::{Action, ViewModel};

pub struct FirstRunScene {
    flow: FirstRun,
    played: Played,
    last_note_at: Option<Instant>,
    pending: Option<Action>,
    overlays: Overlays,
    /// MIDI output names, read from the OS only on the Sound check step, once a second.
    output_names: Vec<String>,
    outputs_read_at: Option<Instant>,
}

/// How often the Sound check step re-reads the OS output ports.
const OUTPUT_REFRESH: Duration = Duration::from_secs(1);

/// Whether to enumerate the OS output ports now: only on Sound check, and at most once per
/// `OUTPUT_REFRESH` (`since_last` is the time since the last read, `None` before the first).
fn outputs_refresh_due(on_sound_check: bool, since_last: Option<Duration>) -> bool {
    on_sound_check && since_last.is_none_or(|d| d >= OUTPUT_REFRESH)
}

impl FirstRunScene {
    pub fn new() -> Self {
        Self {
            flow: FirstRun::new(),
            played: Played::default(),
            last_note_at: None,
            pending: None,
            overlays: Overlays::default(),
            output_names: Vec::new(),
            outputs_read_at: None,
        }
    }

    /// The setup, past its welcome.
    pub fn at_keyboard() -> Self {
        let mut scene = Self::new();
        scene.flow.next();
        scene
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
                let next = DeviceSettings {
                    enabled,
                    ..settings
                };
                ctx.midi_input
                    .set_device_settings(&info.id, next, &mut ctx.config);
            }
        }
    }

    /// Ask for a song folder, save it and scan the library again.
    fn add_folder(ctx: &mut Context) {
        if let Some(folder) = platform::dialog::FileDialog::new().pick_folder() {
            log::info!("First-run: selected song directory {folder:?}");
            ctx.config.add_song_directory(folder);
            ctx.config.save();
            ctx.rescan_library();
        }
    }

    /// Connect the output at `index` of the list and remember it.
    fn select_output(ctx: &mut Context, index: usize) {
        let Some(desc) = ctx.output_manager.outputs().into_iter().nth(index) else {
            return;
        };
        let name = desc.to_string();
        ctx.output_manager.connect(desc);
        ctx.config.set_output(Some(name));
        ctx.config.save();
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

/// A note press: a NoteOn with velocity above 0 (velocity 0 is a release).
fn is_note_press(message: &midi_file::midly::MidiMessage) -> bool {
    matches!(message, midi_file::midly::MidiMessage::NoteOn { vel, .. } if vel.as_int() > 0)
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
            Action::GetSpaceBack => return Some(NeothesiaEvent::ShowGetSpaceBackFromSetup),
            Action::SelectDevice(i) => Self::select_device(ctx, i),
            Action::ToggleMic => Self::toggle_mic(ctx),
            Action::ToggleComputerKeyboard => {
                steps::toggle_computer_keyboard(&mut ctx.config);
                ctx.config.save();
            }
            Action::AddFolder => Self::add_folder(ctx),
            Action::SelectOutput(i) => Self::select_output(ctx, i),
        }
        None
    }

    fn render(&mut self, ctx: &mut Context) {
        // Refreshed every frame, so a keyboard plugged in now shows up now.
        let devices = ctx.midi_input.devices();
        let rows = device_rows(&devices, self.last_note_at.map(|t| t.elapsed()));
        let folders: Vec<_> = ctx
            .config
            .song_directories()
            .iter()
            .map(|p| folder_label(p))
            .collect();
        let on_sound_check = self.flow.step() == steps::Step::SoundCheck;
        let since = self.outputs_read_at.map(|t| t.elapsed());
        if outputs_refresh_due(on_sound_check, since) {
            self.output_names = ctx
                .output_manager
                .outputs()
                .iter()
                .map(|o| o.to_string())
                .collect();
            self.outputs_read_at = Some(Instant::now());
        }
        let (outputs, output_selected) = output_options(&self.output_names, ctx.config.output());
        let vm = ViewModel {
            space_back: crate::community::server_url::server_url().is_some(),
            step: self.flow.step(),
            devices: &rows,
            mic_on: mic_enabled(&devices),
            keyboard_on: ctx.config.use_computer_keyboard(),
            computer_layout: ctx.config.computer_keyboard_layout(),
            note_style: crate::note_style::NoteStyle::from_config(&ctx.config),
            lit: &self.played.lit,
            last: self.played.last,
            folders: &folders,
            outputs: &outputs,
            output_selected,
        };
        if let Some(action) = view::draw(&vm, content_rect(), &mut self.overlays) {
            self.pending = Some(action);
        }
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &midi_file::midly::MidiMessage) {
        self.played.on_message(message);
        if is_note_press(message) {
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
    use neothesia_core::config::ComputerKeyboardLayout;
    use neothesia_core::design::studio::ThemeKind;
    use steps::{DeviceRow, DeviceStatus, Step};

    #[test]
    fn outputs_are_read_only_on_sound_check_and_once_a_second() {
        let ms = Duration::from_millis;
        assert!(
            !outputs_refresh_due(false, None),
            "never off the Sound check step"
        );
        assert!(!outputs_refresh_due(false, Some(ms(5000))));
        assert!(outputs_refresh_due(true, None), "first read on arrival");
        assert!(
            !outputs_refresh_due(true, Some(ms(999))),
            "cached within a second"
        );
        assert!(outputs_refresh_due(true, Some(ms(1000))));
    }

    fn fixture_folders() -> Vec<(String, String)> {
        ["Hymns", "Folk Songs", "Classical", "Marches", "Carols"]
            .iter()
            .map(|n| (n.to_string(), format!("/home/player/Songs/{n}")))
            .collect()
    }

    fn fixture_outputs() -> Vec<String> {
        ["Buildin Synth", "Digital Piano Out", "No Output"]
            .iter()
            .map(|s| s.to_string())
            .collect()
    }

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
        let folders = fixture_folders();
        let outputs = fixture_outputs();
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for step in Step::ALL {
                    for empty in [false, true] {
                        kit::reset();
                        let vm = ViewModel {
                            space_back: true,
                            step,
                            devices: if empty { &[] } else { &devices },
                            mic_on: empty,
                            keyboard_on: !empty,
                            computer_layout: ComputerKeyboardLayout::Qwerty,
                            note_style: Default::default(),
                            lit: &lit,
                            last: (!empty).then_some((60, 82)),
                            folders: if empty { &[] } else { &folders },
                            outputs: if empty { &[] } else { &outputs },
                            output_selected: 0,
                        };
                        let mut overlays = Overlays::default();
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
                                    view::draw(
                                        &vm,
                                        Rect::new(0.0, 0.0, w, gfx::VIRTUAL_H),
                                        &mut overlays,
                                    );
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
        run_with(step, input, &mut Overlays::default())
    }

    fn run_with(step: Step, input: FrameInput, overlays: &mut Overlays) -> Option<Action> {
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let devices = rows();
        let (folders, outputs) = (fixture_folders(), fixture_outputs());
        let vm = ViewModel {
            space_back: true,
            step,
            devices: &devices,
            mic_on: false,
            keyboard_on: false,
            computer_layout: ComputerKeyboardLayout::Qwerty,
            note_style: Default::default(),
            lit: &[],
            last: None,
            folders: &folders,
            outputs: &outputs,
            output_selected: 1,
        };
        let mut action = None;
        // The first pass only loads fonts; `input` arrives in the second, once.
        for pass in 0..2 {
            let frame_input = if pass == 1 {
                input.clone()
            } else {
                FrameInput::default()
            };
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
                kit::begin_frame_with(frame_input.clone());
                action = view::draw(
                    &vm,
                    Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H),
                    overlays,
                );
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

    #[test]
    fn velocity_zero_note_on_is_not_a_press() {
        use midi_file::midly::{MidiMessage, num::u7};
        let on = |v: u8| MidiMessage::NoteOn {
            key: u7::new(60),
            vel: u7::new(v),
        };
        assert!(is_note_press(&on(82)));
        assert!(!is_note_press(&on(0)));
        assert!(!is_note_press(&MidiMessage::NoteOff {
            key: u7::new(60),
            vel: u7::new(0)
        }));
    }

    /// Escape on Sound check closes an open output menu first, and only then goes Back.
    #[test]
    fn escape_closes_the_output_menu_before_going_back() {
        kit::reset();
        let mut ov = Overlays::default();
        ov.open_menu(crate::ui::kit::overlay::MenuSpec {
            anchor: Rect::new(100.0, 100.0, 300.0, 44.0),
            items: vec![crate::ui::kit::overlay::MenuItem::new("Buildin Synth")],
        });
        let esc = kit::testing::keys(&[gfx::KeyCode::Escape]);
        assert_eq!(run_with(Step::SoundCheck, esc.clone(), &mut ov), None);
        assert!(!ov.is_open());
        kit::reset();
        assert_eq!(run_with(Step::SoundCheck, esc, &mut ov), Some(Action::Back));
        kit::reset();
    }

    /// A real wgpu render of `vm` at `w` virtual pixels wide.
    fn render_png(vm: &ViewModel, kind: ThemeKind, w: f32) -> image::RgbaImage {
        let mut overlays = Overlays::default();
        crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(w, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|ui| {
                    let ctx = ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(w);
                    kit::begin_frame_with(FrameInput::default());
                    let canvas = Rect::new(0.0, 0.0, w, gfx::VIRTUAL_H);
                    // The app clears to the page colour before the scene draws.
                    gfx::draw_rectangle(
                        0.0,
                        0.0,
                        w,
                        gfx::VIRTUAL_H,
                        crate::ui::theme::c(crate::ui::theme::theme().bg),
                    );
                    view::draw(vm, canvas, &mut overlays);
                    kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        })
    }

    /// The snapshots `write_text_scale_pngs` takes; the caller sets the text scale.
    pub(crate) fn text_scale_shots() -> Vec<(&'static str, image::RgbaImage)> {
        let devices = rows();
        let (folders, outputs) = (fixture_folders(), fixture_outputs());
        let lit = [60u8, 64, 67];
        let shot = |step, w| {
            kit::reset();
            let vm = ViewModel {
                space_back: true,
                step,
                devices: &devices,
                mic_on: false,
                keyboard_on: false,
                computer_layout: ComputerKeyboardLayout::Qwerty,
                note_style: Default::default(),
                lit: &lit,
                last: Some((60, 82)),
                folders: &folders[..2],
                outputs: &outputs,
                output_selected: 0,
            };
            render_png(&vm, ThemeKind::Dark, w)
        };
        const SHOTS: [(Step, f32, &str); 10] = [
            (Step::Welcome, 1920.0, "first-run-130-welcome-1920-dark.png"),
            (Step::Keyboard, 1920.0, "first-run-130-dark.png"),
            (Step::Songs, 1920.0, "first-run-130-songs-1920-dark.png"),
            (
                Step::SoundCheck,
                1920.0,
                "first-run-130-sound-1920-dark.png",
            ),
            (Step::Done, 1920.0, "first-run-130-done-1920-dark.png"),
            (Step::Welcome, 1440.0, "first-run-130-welcome-1440-dark.png"),
            (
                Step::Keyboard,
                1440.0,
                "first-run-130-keyboard-1440-dark.png",
            ),
            (Step::Songs, 1440.0, "first-run-130-songs-1440-dark.png"),
            (
                Step::SoundCheck,
                1440.0,
                "first-run-130-sound-1440-dark.png",
            ),
            (Step::Done, 1440.0, "first-run-130-done-1440-dark.png"),
        ];
        let shots = SHOTS
            .iter()
            .map(|(step, w, name)| (*name, shot(*step, *w)))
            .collect();
        kit::reset();
        shots
    }

    /// Writes `design/studio-stage/0c/first-run-*.png` through a real wgpu render. Ignored by
    /// default (needs a GPU or software Vulkan adapter); see
    /// docs/superpowers/notes/2026-12-20-screenshot-harness.md.
    #[test]
    #[ignore = "needs a GPU or software GL adapter; writes PNGs, see docs/superpowers/notes/2026-12-20-screenshot-harness.md"]
    fn write_first_run_pngs() {
        let out =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../design/studio-stage/0c");
        std::fs::create_dir_all(&out).unwrap();
        let devices = vec![
            DeviceRow {
                index: 0,
                name: "Digital Piano".into(),
                detail: "MIDI keyboard",
                selected: true,
                status: DeviceStatus::ReceivingNotes,
            },
            DeviceRow {
                index: 1,
                name: "MIDI Keyboard 61".into(),
                detail: "MIDI keyboard",
                selected: false,
                status: DeviceStatus::Connected,
            },
        ];
        let (folders, outputs) = (fixture_folders(), fixture_outputs());
        let lit = [60u8, 64, 67];
        let qwerty = ComputerKeyboardLayout::Qwerty;
        let shots = [
            (
                Step::Welcome,
                ThemeKind::Dark,
                "welcome-dark",
                false,
                qwerty,
            ),
            (
                Step::Keyboard,
                ThemeKind::Dark,
                "keyboard-dark",
                false,
                qwerty,
            ),
            (
                Step::Keyboard,
                ThemeKind::Light,
                "keyboard-light",
                false,
                qwerty,
            ),
            (
                Step::Keyboard,
                ThemeKind::Dark,
                "keyboard-azerty-dark",
                true,
                ComputerKeyboardLayout::Azerty,
            ),
            (
                Step::Keyboard,
                ThemeKind::Dark,
                "keyboard-qwertz-detected-dark",
                true,
                ComputerKeyboardLayout::Qwertz,
            ),
            (Step::Songs, ThemeKind::Dark, "songs-dark", false, qwerty),
            (
                Step::SoundCheck,
                ThemeKind::Dark,
                "sound-dark",
                false,
                qwerty,
            ),
            (Step::Done, ThemeKind::Dark, "done-dark", false, qwerty),
        ];
        for (step, kind, name, keyboard_on, layout) in shots {
            kit::reset();
            let vm = ViewModel {
                space_back: true,
                step,
                devices: &devices,
                mic_on: false,
                keyboard_on,
                computer_layout: layout,
                note_style: Default::default(),
                lit: &lit,
                last: Some((64, 82)),
                folders: &folders[..2],
                outputs: &outputs,
                output_selected: 0,
            };
            let image = render_png(&vm, kind, gfx::VIRTUAL_W);
            image
                .save(out.join(format!("first-run-{name}.png")))
                .unwrap();
        }
        kit::reset();
    }
}
