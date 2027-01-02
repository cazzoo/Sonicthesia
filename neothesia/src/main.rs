#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![allow(clippy::collapsible_match, clippy::single_match)]

mod added_songs;
mod common;
mod computer_keyboard;
mod context;
mod device_routing;
mod kids_packs;
mod live_play;
mod lumi_driver;
mod lumi_probe;
mod mic_calibration;
mod mic_filter;
mod midi_input;
mod output_manager;
mod profiles;
mod scene;
mod scoring_data;
mod song;
mod song_library;
mod sound;
mod utils;

mod coach;
mod community;
mod course;
mod create;
mod effects;
mod frame_stats;
mod gfx;
mod light_plugins;
mod nav;
mod note_style;
mod progress;
mod render;
mod scoring;
mod settings;
mod ui;
mod virtual_resolution;
mod wording;

pub use common::DifficultyLevel;
pub use common::HandSelection;
pub use common::NeothesiaEvent;
pub use common::PlayMode;
pub use common::SessionConfig;
pub use song::Song;

// The app (egui)
mod app;
use app::main as app_main;

// ============================================================================
// PLY RENDERING ENTRY POINT (DEFAULT)
// ============================================================================

fn main() {
    platform::init();
    if std::env::args().any(|a| a == "--lumi-probe") {
        platform::process::exit(lumi_probe::run_probe());
    }
    app_main();
}
