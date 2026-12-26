pub mod community;
pub mod course;
pub mod courses;
pub mod create;
pub mod first_run;
pub mod free_play;
pub mod home;
// Nothing opens kids mode until the app starts a child on it.
#[allow(dead_code)]
pub mod kids;
pub mod kit_gallery;
pub mod leaderboard_panel;
pub mod learn;
pub mod library;
pub mod mic_calibration;
pub mod play_hud;
pub mod playing;
pub mod ply_fonts;
pub mod ply_scene;
pub mod profile;
pub mod profile_picker;
pub mod score;
pub mod settings;
pub mod song_details;
pub use free_play::PlyFreeplayScene;
pub use library::PlySongLibraryScene;
pub use mic_calibration::MicCalibrationScene;
pub use playing::PlyPlayingScene;
pub use ply_scene::PlyScene;
pub use profile::ProfileScene;
pub use score::ScoreScene;
pub use song_details::PlySongSelectedScene;

#[cfg(test)]
mod text_scale;
