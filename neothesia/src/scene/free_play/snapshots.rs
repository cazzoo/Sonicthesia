//! Snapshot writer for Free Play, drawn offscreen with fixture state: the real keyboard and
//! controls, no `Context` and no saved settings.
//!
//! `FREEPLAY_PNG_DIR=$PWD/target/b6-shots cargo test -p neothesia write_free_play_pngs -- --ignored`
//! (an absolute path: tests run inside `neothesia/`).

use super::data::SoundLabel;
use super::view::{self, FreePlayView};
use crate::gfx::prelude::*;
use crate::render::ply::PianoKeyboardRenderer;
use crate::scene::playing::snapshots::render_png;
use crate::ui::theme::{c, theme};
use crate::virtual_resolution::{vh, vw};
use neothesia_core::config::Config;
use neothesia_core::design::studio::{ThemeKind, text_scale};
use piano_layout::KeyboardLayout;

fn keyboard(config: &Config) -> PianoKeyboardRenderer {
    let range = piano_layout::KeyboardRange::new(config.piano_range());
    let layout = KeyboardLayout::from_range(piano_layout::Sizing::new(40.0, 120.0), range);
    PianoKeyboardRenderer::new(layout, config)
}

fn render_shot(width: f32, kind: ThemeKind) -> image::RgbaImage {
    let config = Config::for_tests();
    let mut piano = keyboard(&config);
    let sound = SoundLabel::new(None, Some("Grand Piano"));
    render_png(width, kind, 100, None, || {
        clear_background(c(theme().bg));
        let kb = view::keyboard_rect(vw(), vh());
        piano.set_position_and_size(kb.x, kb.y, kb.w, kb.h);
        for note in [60, 64, 67, 71, 74] {
            piano.handle_note_event(note, 90);
        }
        piano.update(1.0);
        piano.render();
        let layout = view::free_play_layout(vw(), kb.y, text_scale());
        view::draw(
            &FreePlayView {
                sound: &sound,
                gain: 0.8,
                popover_open: true,
            },
            &layout,
        );
    })
}

/// `free-play-<theme>[-<w>].png`
fn file_name(kind: ThemeKind, width: f32) -> String {
    let theme = match kind {
        ThemeKind::Dark => "dark",
        ThemeKind::Light => "light",
        ThemeKind::HighContrast => "high_contrast",
    };
    let width = if width == 1920.0 {
        String::new()
    } else {
        format!("-{}", width as u32)
    };
    format!("free-play-{theme}{width}.png")
}

#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_free_play_pngs() {
    let out = std::env::var_os("FREEPLAY_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set FREEPLAY_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    let mut shots: Vec<(f32, ThemeKind)> =
        [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast]
            .into_iter()
            .map(|kind| (1920.0, kind))
            .collect();
    shots.push((1440.0, ThemeKind::Dark));
    for (width, kind) in shots {
        render_shot(width, kind)
            .save(out.join(file_name(kind, width)))
            .unwrap();
    }
}
