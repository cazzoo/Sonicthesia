//! Free Play: the keyboard on its own, with the sound picker and the Main volume.

mod data;
#[cfg(test)]
mod snapshots;
mod view;

use crate::{NeothesiaEvent, context::Context, song::Song};
use std::time::Duration;

use crate::gfx::prelude::*;
use crate::render::ply::PianoKeyboardRenderer;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::theme::{c, theme};
use crate::virtual_resolution::{vh, vmouse, vw};
use data::{Action, SoundLabel, Ui};
use neothesia_core::config::Config;
use neothesia_core::design::studio::text_scale;
use piano_layout::KeyboardLayout;

/// PLY Freeplay Scene
pub struct PlyFreeplayScene {
    /// Kept for the route only: Free Play ignores the song it was opened from.
    song: Option<Song>,
    piano_keyboard: PianoKeyboardRenderer,
    mouse_was_pressed: bool,
    /// The press that is playing keys began on the keyboard.
    keyboard_grabbed: bool,
    banks: Vec<crate::sound::bank::BankEntry>,
    preset_cache: crate::sound::catalog::PresetCache,
    /// The bundled bank's file, whose preset names the sound when no bank is selected.
    bundled: Option<std::path::PathBuf>,
    /// Bank file and preset that sound now.
    selected: Option<(std::path::PathBuf, (u16, u16))>,
    audio_gain: f32,
    /// The Main volume changed and is not saved yet.
    gain_unsaved: bool,
    ui: Ui,
    /// What the controls asked for in `render`; applied in `update`.
    pending: Vec<Action>,
    /// Seconds spent in Freeplay, reported to progression on leaving.
    active_secs: f32,
}

impl PlyFreeplayScene {
    pub fn new(song: Option<Song>, ctx: &mut Context) -> Self {
        let config = Config::new();
        let range = config.piano_range();
        let keyboard_range = piano_layout::KeyboardRange::new(range.clone());
        let sizing = piano_layout::Sizing::new(40.0, 120.0);
        let layout = KeyboardLayout::from_range(sizing, keyboard_range);

        let piano_keyboard = PianoKeyboardRenderer::new(layout, &config);

        let bundled = crate::utils::resources::default_sf2();
        let banks = crate::sound::bank::list_banks(
            bundled.as_deref(),
            &crate::sound::bank::imported_dir(),
            ctx.config.synth_config.soundfont_folders(),
        );
        // Preset headers are read on workers; Previous/Next wait for them.
        let mut preset_cache = crate::sound::catalog::PresetCache::new();
        for b in &banks {
            preset_cache.request(&b.path);
        }
        let selected = ctx
            .config
            .bank_selection()
            .map(|s| (s.path.clone(), (s.bank, s.program)));
        let audio_gain = ctx.config.audio_gain();

        Self {
            song,
            piano_keyboard,
            mouse_was_pressed: false,
            keyboard_grabbed: false,
            banks,
            preset_cache,
            bundled,
            selected,
            audio_gain,
            gain_unsaved: false,
            ui: Ui::default(),
            pending: Vec::new(),
            active_secs: 0.0,
        }
    }

    /// The bank's file name and the preset's name, for the sound pill.
    fn current_sound_label(&self) -> SoundLabel {
        let Some((path, (bank, program))) = &self.selected else {
            let name = self
                .bundled
                .as_deref()
                .and_then(|p| self.preset_name(p, 0, 0));
            return SoundLabel::new(None, name);
        };
        let file = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Unknown".to_string());
        SoundLabel::new(Some(&file), self.preset_name(path, *bank, *program))
    }

    fn preset_name(&self, path: &std::path::Path, bank: u16, program: u16) -> Option<&str> {
        match self.preset_cache.get(path) {
            Some(Ok(all)) => all
                .iter()
                .find(|p| p.bank == bank && p.program == program)
                .map(|p| p.name.as_str()),
            _ => None,
        }
    }

    fn step_soundfont(&mut self, delta: i32, ctx: &mut Context) {
        let list = crate::sound::catalog::freeplay_list(&self.banks, &self.preset_cache);
        let current = self.selected.as_ref().map(|(p, _)| p.as_path());
        let Some((path, (bank, program))) =
            crate::sound::catalog::walk_banks(&list, current, delta)
        else {
            return;
        };
        if !ctx.output_manager.is_synth_output() {
            log::warn!("Sound bank switching only available with synth output");
            return;
        }
        ctx.config
            .set_bank_selection(neothesia_core::config::BankSelectionV1 {
                path: path.clone(),
                bank,
                program,
            });
        let _ = ctx.config.save();
        ctx.output_manager.sync_from_config(&ctx.config);
        self.selected = Some((path, (bank, program)));
    }

    /// Heard at once, as in Settings; saved when the popover closes or Free Play is left.
    fn set_gain(&mut self, gain: f32, ctx: &mut Context) {
        ctx.config.set_audio_gain(gain);
        self.audio_gain = ctx.config.audio_gain();
        ctx.output_manager.connection().set_gain(self.audio_gain);
        self.gain_unsaved = true;
    }

    fn save_gain(&mut self, ctx: &mut Context) {
        if std::mem::take(&mut self.gain_unsaved) {
            let _ = ctx.config.save();
        }
    }

    /// Leaving with the mouse still on a key lets it go: no release would be seen.
    fn let_go(&mut self, ctx: &mut Context) {
        for note in release_grabbed(&mut self.piano_keyboard, &mut self.keyboard_grabbed) {
            let message = midi_file::midly::MidiMessage::NoteOff {
                key: note.into(),
                vel: 0.into(),
            };
            ctx.output_manager
                .play_player_note(ctx.config.touch(), 0, message);
        }
    }

    fn keyboard_top(&self) -> f32 {
        view::keyboard_rect(vw(), vh()).y
    }
}

/// The keys the mouse holds, if its press began on the keyboard, now let go.
fn release_grabbed(keyboard: &mut PianoKeyboardRenderer, grabbed: &mut bool) -> Vec<u8> {
    if !std::mem::take(grabbed) {
        return Vec::new();
    }
    keyboard
        .handle_mouse_input(Vec2::new(0.0, 0.0), MouseButton::Left, false)
        .unwrap_or_default()
}

impl PlyFreeplayScene {
    fn update_inner(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        use midi_file::midly::MidiMessage;

        self.preset_cache.poll();

        let dt = delta.as_secs_f32();
        let (mouse_x, mouse_y) = vmouse();
        let mouse_down = is_mouse_button_down(MouseButton::Left);

        let popover_was_open = self.ui.popover_open;
        let mut event = None;
        for action in std::mem::take(&mut self.pending) {
            match action {
                Action::PreviousSound => self.step_soundfont(-1, ctx),
                Action::NextSound => self.step_soundfont(1, ctx),
                Action::SetGain(gain) => self.set_gain(gain, ctx),
                Action::Close => event = Some(NeothesiaEvent::Back),
                Action::ToggleVolume | Action::CloseVolume => self.ui.apply(action),
            }
        }
        if event.is_none() && is_key_pressed(KeyCode::Escape) {
            event = self.ui.escape();
        }
        if event.is_some() || (popover_was_open && !self.ui.popover_open) {
            self.save_gain(ctx);
        }
        if event.is_some() {
            self.let_go(ctx);
            return event;
        }

        if mouse_down && !self.mouse_was_pressed {
            self.keyboard_grabbed = mouse_y >= self.keyboard_top();
            if self.keyboard_grabbed
                && let Some(notes) = self.piano_keyboard.handle_mouse_input(
                    Vec2::new(mouse_x, mouse_y),
                    MouseButton::Left,
                    true,
                )
            {
                for note in notes {
                    let message = MidiMessage::NoteOn {
                        key: midi_file::midly::num::u7::new(note),
                        vel: midi_file::midly::num::u7::new(100),
                    };
                    ctx.output_manager
                        .play_player_note(ctx.config.touch(), 0, message);
                }
            }
        } else if !mouse_down && self.mouse_was_pressed {
            if std::mem::take(&mut self.keyboard_grabbed)
                && let Some(notes) = self.piano_keyboard.handle_mouse_input(
                    Vec2::new(mouse_x, mouse_y),
                    MouseButton::Left,
                    false,
                )
            {
                for note in notes {
                    let message = MidiMessage::NoteOff {
                        key: midi_file::midly::num::u7::new(note),
                        vel: midi_file::midly::num::u7::new(0),
                    };
                    ctx.output_manager
                        .play_player_note(ctx.config.touch(), 0, message);
                }
            }
        } else if mouse_down
            && self.keyboard_grabbed
            && let Some(notes) = self
                .piano_keyboard
                .handle_mouse_drag(Vec2::new(mouse_x, mouse_y))
        {
            for note in notes {
                let message = MidiMessage::NoteOn {
                    key: midi_file::midly::num::u7::new(note),
                    vel: midi_file::midly::num::u7::new(100),
                };
                ctx.output_manager
                    .play_player_note(ctx.config.touch(), 0, message);
            }
        }

        self.mouse_was_pressed = mouse_down;
        self.piano_keyboard
            .set_pressure_sensitive(ctx.config.velocity_enabled());
        self.piano_keyboard.update(dt);
        None
    }

    /// Shows the player's keys on the on-screen keyboard. Called by the `PlyScene`
    /// impl below; it must stay wired there or Free Play ignores the keyboard.
    fn on_midi(&mut self, message: &midi_file::midly::MidiMessage) {
        use midi_file::midly::MidiMessage;
        log::debug!("[SCENE-MIDI] FreeplayScene got: {:?}", message);
        match message {
            MidiMessage::NoteOn { key, vel } => {
                self.piano_keyboard
                    .handle_note_event(key.as_int(), vel.as_int());
            }
            MidiMessage::NoteOff { key, .. } => {
                self.piano_keyboard.handle_note_event(key.as_int(), 0);
            }
            MidiMessage::ChannelAftertouch { vel } => {
                let pressure = vel.as_int() as f32 / 127.0;
                self.piano_keyboard.set_all_keys_pressure(pressure);
            }
            MidiMessage::Aftertouch { key, vel } => {
                let pressure = vel.as_int() as f32 / 127.0;
                self.piano_keyboard.set_key_pressure(key.as_int(), pressure);
            }
            _ => {}
        }
    }
}

impl PlyScene for PlyFreeplayScene {
    fn layout(&self) -> SceneLayout {
        SceneLayout::Stage
    }

    fn on_window_close(&mut self, ctx: &mut Context) {
        self.let_go(ctx);
        self.save_gain(ctx);
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::FreePlay(self.song.clone().map(Box::new)))
    }

    fn handle_midi_event(&mut self, _channel: u8, message: &midi_file::midly::MidiMessage) {
        self.on_midi(message);
    }

    fn update(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        self.active_secs += delta.as_secs_f32().min(0.5);
        let event = self.update_inner(ctx, delta);
        if matches!(&event, Some(e) if !matches!(e, NeothesiaEvent::MidiInput { .. }))
            && self.active_secs >= 1.0
        {
            let secs = std::mem::take(&mut self.active_secs);
            ctx.progress_event(crate::progress::events::ProgressEvent::Used {
                feature: crate::progress::events::Feature::Freeplay,
                secs,
            });
        }
        event
    }

    fn render(&mut self, _ctx: &mut Context) {
        clear_background(c(theme().bg));
        let (w, h) = (vw(), vh());
        let kb = view::keyboard_rect(w, h);
        self.piano_keyboard
            .set_position_and_size(kb.x, kb.y, kb.w, kb.h);
        self.piano_keyboard.render();

        let sound = self.current_sound_label();
        let layout = view::free_play_layout(w, kb.y, text_scale());
        let state = view::FreePlayView {
            sound: &sound,
            gain: self.audio_gain,
            popover_open: self.ui.popover_open,
        };
        self.pending.extend(view::draw(&state, &layout));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_mouse_key_is_let_go_once() {
        let config = Config::for_tests();
        let layout = KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(config.piano_range()),
        );
        let mut keyboard = PianoKeyboardRenderer::new(layout, &config);
        keyboard.set_position_and_size(0.0, 800.0, 1920.0, 216.0);
        let pressed =
            keyboard.handle_mouse_input(Vec2::new(960.0, 1000.0), MouseButton::Left, true);
        let pressed = pressed.expect("the point is on a key");
        let mut grabbed = true;
        assert_eq!(release_grabbed(&mut keyboard, &mut grabbed), pressed);
        assert!(!grabbed);
        assert!(release_grabbed(&mut keyboard, &mut grabbed).is_empty());
    }
}
