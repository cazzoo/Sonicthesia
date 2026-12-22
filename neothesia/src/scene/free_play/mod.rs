//! Free Play: the keyboard on its own, with the sound bank picker.

use crate::{context::Context, song::Song, NeothesiaEvent};
use std::time::Duration;

use crate::render::ply::PianoKeyboardRenderer;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::components::{Header, NavItem};
use crate::virtual_resolution::{vh, vmouse, vw};
use crate::gfx::prelude::*;
use neothesia_core::config::Config;
use neothesia_core::design::{colors, spacing};
use piano_layout::KeyboardLayout;

const SIDEBAR_WIDTH: f32 = 256.0;

/// PLY Freeplay Scene
pub struct PlyFreeplayScene {
    song: Option<Song>,
    piano_keyboard: PianoKeyboardRenderer,
    mouse_was_pressed: bool,
    banks: Vec<crate::sound::bank::BankEntry>,
    preset_cache: crate::sound::catalog::PresetCache,
    /// Bank file and preset that sound now.
    selected: Option<(std::path::PathBuf, (u16, u16))>,
    audio_gain: f32,
    header: Header,
    pending_nav_event: Option<NeothesiaEvent>,
    sidebar_prev_hover: bool,
    sidebar_next_hover: bool,
    sidebar_dec_hover: bool,
    sidebar_inc_hover: bool,
    sidebar_btn_y: f32,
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

        let banks = crate::sound::bank::list_banks(
            crate::utils::resources::default_sf2().as_deref(),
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
        let audio_gain = ctx.config.synth_config.audio_gain();

        Self {
            song,
            piano_keyboard,
            mouse_was_pressed: false,
            banks,
            preset_cache,
            selected,
            audio_gain,
            header: Header::for_page(NavItem::FreePlay),
            pending_nav_event: None,
            active_secs: 0.0,
            sidebar_prev_hover: false,
            sidebar_next_hover: false,
            sidebar_dec_hover: false,
            sidebar_inc_hover: false,
            sidebar_btn_y: 0.0,
        }
    }

    fn current_soundfont_name(&self) -> String {
        let Some((path, (bank, program))) = &self.selected else {
            return "Bundled piano".to_string();
        };
        let file = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| "Unknown".to_string());
        let preset = match self.preset_cache.get(path) {
            Some(Ok(all)) => all
                .iter()
                .find(|p| p.bank == *bank && p.program == *program)
                .map(|p| p.name.clone()),
            _ => None,
        };
        let list = crate::sound::catalog::freeplay_list(&self.banks, &self.preset_cache);
        let pos = list.iter().position(|(p, _)| p == path);
        match (preset, pos) {
            (Some(p), Some(i)) => format!("{file}: {p} ({} of {})", i + 1, list.len()),
            (Some(p), None) => format!("{file}: {p}"),
            _ => file,
        }
    }

    fn step_soundfont(&mut self, delta: i32, ctx: &mut Context) {
        let list = crate::sound::catalog::freeplay_list(&self.banks, &self.preset_cache);
        let current = self.selected.as_ref().map(|(p, _)| p.as_path());
        let Some((path, (bank, program))) = crate::sound::catalog::walk_banks(&list, current, delta)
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

    fn previous_soundfont(&mut self, ctx: &mut Context) {
        self.step_soundfont(-1, ctx);
    }

    fn next_soundfont(&mut self, ctx: &mut Context) {
        self.step_soundfont(1, ctx);
    }

    fn decrease_audio_gain(&mut self, ctx: &mut Context) {
        self.audio_gain = (self.audio_gain - 0.1).max(0.0);
        ctx.config.synth_config.set_audio_gain(self.audio_gain);
        ctx.output_manager.connection().set_gain(self.audio_gain);
        let _ = ctx.config.save();
    }

    fn increase_audio_gain(&mut self, ctx: &mut Context) {
        self.audio_gain = self.audio_gain + 0.1;
        ctx.config.synth_config.set_audio_gain(self.audio_gain);
        ctx.output_manager.connection().set_gain(self.audio_gain);
        let _ = ctx.config.save();
    }

    fn render_freeplay_sidebar(&mut self, mx: f32, my: f32, mouse_pressed: bool) {
        let screen_h = vh();
        let sidebar_w = SIDEBAR_WIDTH;
        let top_offset = self.header.height;
        let (bg_r, bg_g, bg_b) = colors::to_normalized(colors::SURFACE_CONTAINER_LOW);
        draw_rectangle(
            0.0,
            top_offset,
            sidebar_w,
            screen_h - top_offset,
            Color::new(bg_r, bg_g, bg_b, 1.0),
        );
        let (border_r, border_g, border_b) = colors::to_normalized(colors::OUTLINE_VARIANT);
        draw_rectangle(
            sidebar_w - 1.0,
            top_offset,
            1.0,
            screen_h - top_offset,
            Color::new(border_r, border_g, border_b, 0.1),
        );
        use crate::scene::ply_fonts;
        let cx = spacing::LG;
        let mut cy = top_offset + spacing::XL + 20.0;
        let (title_r, title_g, title_b) = colors::to_normalized(colors::ON_SURFACE);
        ply_fonts::draw_headline(
            "Free Play",
            cx,
            cy,
            18.0,
            Color::new(title_r, title_g, title_b, 1.0),
        );
        cy += 24.0;
        if let Some(ref song) = self.song {
            let (sub_r, sub_g, sub_b) = colors::to_normalized(colors::ON_SURFACE_VARIANT);
            let name = &song.file.name;
            let display = if name.len() > 24 {
                format!("{}...", &name[..21])
            } else {
                name.clone()
            };
            ply_fonts::draw_body(&display, cx, cy, 12.0, Color::new(sub_r, sub_g, sub_b, 1.0));
        }
        cy += 28.0;
        let (div_r, div_g, div_b) = colors::to_normalized(colors::OUTLINE_VARIANT);
        draw_rectangle(
            spacing::SM,
            cy,
            sidebar_w - spacing::LG,
            1.0,
            Color::new(div_r, div_g, div_b, 0.2),
        );
        cy += spacing::LG;
        let (sec_r, sec_g, sec_b) = colors::to_normalized(colors::ON_SURFACE_VARIANT);
        ply_fonts::draw_label(
            "SOUNDFONT",
            cx,
            cy,
            10.0,
            Color::new(sec_r, sec_g, sec_b, 0.7),
        );
        cy += 20.0;
        let sf_name = self.current_soundfont_name();
        let (val_r, val_g, val_b) = colors::to_normalized(colors::ON_SURFACE);
        ply_fonts::draw_body(&sf_name, cx, cy, 12.0, Color::new(val_r, val_g, val_b, 1.0));
        cy += 24.0;
        let btn_w = 100.0;
        let btn_h = 28.0;
        let btn_gap = 8.0;
        let (btn_r, btn_g, btn_b) = colors::to_normalized(colors::SURFACE_CONTAINER_HIGHEST);
        let prev_x = cx;
        let prev_hover = mx >= prev_x && mx <= prev_x + btn_w && my >= cy && my <= cy + btn_h;
        draw_rectangle(
            prev_x,
            cy,
            btn_w,
            btn_h,
            Color::new(btn_r, btn_g, btn_b, if prev_hover { 1.0 } else { 0.7 }),
        );
        let (pbtn_r, pbtn_g, pbtn_b) = colors::to_normalized(colors::ON_SURFACE);
        let prev_label = "\u{25C0} Prev";
        let prev_tw = measure_text(prev_label, ply_fonts::body_font(), 11, 1.0).width;
        ply_fonts::draw_body(
            prev_label,
            prev_x + (btn_w - prev_tw) / 2.0,
            cy + 19.0,
            11.0,
            Color::new(pbtn_r, pbtn_g, pbtn_b, 1.0),
        );
        let next_x = cx + btn_w + btn_gap;
        let next_hover = mx >= next_x && mx <= next_x + btn_w && my >= cy && my <= cy + btn_h;
        draw_rectangle(
            next_x,
            cy,
            btn_w,
            btn_h,
            Color::new(btn_r, btn_g, btn_b, if next_hover { 1.0 } else { 0.7 }),
        );
        let next_label = "Next \u{25B6}";
        let next_tw = measure_text(next_label, ply_fonts::body_font(), 11, 1.0).width;
        ply_fonts::draw_body(
            next_label,
            next_x + (btn_w - next_tw) / 2.0,
            cy + 19.0,
            11.0,
            Color::new(pbtn_r, pbtn_g, pbtn_b, 1.0),
        );
        cy += btn_h + spacing::LG;
        draw_rectangle(
            spacing::SM,
            cy,
            sidebar_w - spacing::LG,
            1.0,
            Color::new(div_r, div_g, div_b, 0.2),
        );
        cy += spacing::LG;
        ply_fonts::draw_label(
            "AUDIO GAIN",
            cx,
            cy,
            10.0,
            Color::new(sec_r, sec_g, sec_b, 0.7),
        );
        cy += 20.0;
        let gain_text = format!("{:.0}%", self.audio_gain * 100.0);
        ply_fonts::draw_headline(
            &gain_text,
            cx,
            cy,
            24.0,
            Color::new(val_r, val_g, val_b, 1.0),
        );
        cy += 32.0;
        let gain_btn_w = 100.0;
        let dec_x = cx;
        let dec_hover = mx >= dec_x && mx <= dec_x + gain_btn_w && my >= cy && my <= cy + btn_h;
        draw_rectangle(
            dec_x,
            cy,
            gain_btn_w,
            btn_h,
            Color::new(btn_r, btn_g, btn_b, if dec_hover { 1.0 } else { 0.7 }),
        );
        let dec_label = "\u{2212} Volume";
        let dec_tw = measure_text(dec_label, ply_fonts::body_font(), 11, 1.0).width;
        ply_fonts::draw_body(
            dec_label,
            dec_x + (gain_btn_w - dec_tw) / 2.0,
            cy + 19.0,
            11.0,
            Color::new(pbtn_r, pbtn_g, pbtn_b, 1.0),
        );
        let inc_x = cx + gain_btn_w + btn_gap;
        let inc_hover = mx >= inc_x && mx <= inc_x + gain_btn_w && my >= cy && my <= cy + btn_h;
        draw_rectangle(
            inc_x,
            cy,
            gain_btn_w,
            btn_h,
            Color::new(btn_r, btn_g, btn_b, if inc_hover { 1.0 } else { 0.7 }),
        );
        let inc_label = "+ Volume";
        let inc_tw = measure_text(inc_label, ply_fonts::body_font(), 11, 1.0).width;
        ply_fonts::draw_body(
            inc_label,
            inc_x + (gain_btn_w - inc_tw) / 2.0,
            cy + 19.0,
            11.0,
            Color::new(pbtn_r, pbtn_g, pbtn_b, 1.0),
        );
        self.sidebar_prev_hover = prev_hover;
        self.sidebar_next_hover = next_hover;
        self.sidebar_dec_hover = dec_hover;
        self.sidebar_inc_hover = inc_hover;
        self.sidebar_btn_y = cy;
    }
}
impl PlyFreeplayScene {
    fn update_inner(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        use midi_file::midly::MidiMessage;

        self.preset_cache.poll();

        if let Some(event) = self.pending_nav_event.take() {
            return Some(event);
        }

        let dt = delta.as_secs_f32();
        let (mouse_x, mouse_y) = vmouse();
        let mouse_down = is_mouse_button_down(MouseButton::Left);
        let mouse_just_pressed = is_mouse_button_pressed(MouseButton::Left);

        if is_key_pressed(KeyCode::Escape) {
            return Some(NeothesiaEvent::Back);
        }

        if mouse_just_pressed {
            if self.sidebar_prev_hover {
                self.previous_soundfont(ctx);
            }
            if self.sidebar_next_hover {
                self.next_soundfont(ctx);
            }
            if self.sidebar_dec_hover {
                self.decrease_audio_gain(ctx);
            }
            if self.sidebar_inc_hover {
                self.increase_audio_gain(ctx);
            }
        }

        let content_x = SIDEBAR_WIDTH;
        let is_over_keyboard = mouse_x >= content_x && mouse_y >= self.header.height;

        if is_over_keyboard {
            if mouse_down && !self.mouse_was_pressed {
                if let Some(notes) = self.piano_keyboard.handle_mouse_input(
                    Vec2::new(mouse_x, mouse_y),
                    MouseButton::Left,
                    true,
                ) {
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
                if let Some(notes) = self.piano_keyboard.handle_mouse_input(
                    Vec2::new(mouse_x, mouse_y),
                    MouseButton::Left,
                    false,
                ) {
                    for note in notes {
                        let message = MidiMessage::NoteOff {
                            key: midi_file::midly::num::u7::new(note),
                            vel: midi_file::midly::num::u7::new(0),
                        };
                        ctx.output_manager
                            .play_player_note(ctx.config.touch(), 0, message);
                    }
                }
            } else if mouse_down && self.mouse_was_pressed {
                if let Some(notes) = self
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
        clear_background(Color::from_rgba(colors::BACKGROUND.0, colors::BACKGROUND.1, colors::BACKGROUND.2, 255));
        let screen_w = vw();
        let screen_h = vh();
        let (mx, my) = vmouse();
        let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
        let header_h = 64.0;
        let content_x = SIDEBAR_WIDTH;
        let content_w = screen_w - SIDEBAR_WIDTH;
        let content_h = screen_h - header_h;
        let kb_h = content_h * 0.2;
        let kb_y = header_h + content_h - kb_h - 20.0;
        let kb_w = content_w * 0.95;
        let kb_x = content_x + (content_w - kb_w) / 2.0;
        self.piano_keyboard
            .set_position_and_size(kb_x, kb_y, kb_w, kb_h);
        self.piano_keyboard.render();
        self.render_freeplay_sidebar(mx, my, mouse_pressed);
        if let Some(event) = self.header.render_nav(mx, my, mouse_pressed, self.song.clone()) {
            self.pending_nav_event = Some(event);
        }
    }
}
