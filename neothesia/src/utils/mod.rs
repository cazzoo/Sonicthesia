use std::{future::Future, pin::Pin};

pub use neothesia_core::utils::*;

/// `<config dir>/neothesia`, the folder every user file lives in; the test root while testing.
pub fn config_root() -> Option<std::path::PathBuf> {
    resources::user_config_dir()
        .or_else(|| dirs::config_dir().map(|d| d.join("neothesia")))
}

/// Installation-wide writable data shared across all local profiles (e.g. imported SF2/SF3).
pub fn shared_data_root() -> Option<std::path::PathBuf> {
    resources::installation_data_dir()
        .or_else(|| dirs::config_dir().map(|d| d.join("neothesia")))
}

pub type BoxFuture<T> = Pin<Box<dyn Future<Output = T> + Send + 'static>>;

pub mod task;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_user_path_resolves_to_the_real_config_folder() {
        let root = resources::test_root().unwrap();
        let real = dirs::config_dir();
        let paths = [
            resources::settings_ron(),
            crate::course::loader::user_courses_dir(),
            crate::song_library::SongLibraryDatabase::default_db_path().ok(),
            Some(crate::song_library::default_db_path()),
            crate::community::download::base_dir(),
            crate::community::download::community_songs_dir(),
            crate::community::keystore::key_path(),
            crate::create::store::recordings_dir(),
            Some(crate::sound::bank::imported_dir()),
            Some(crate::context::disabled_library_path()),
        ];
        for path in paths {
            let path = path.expect("a path is resolved");
            assert!(path.starts_with(root), "{} is outside the test root", path.display());
            if let Some(real) = &real {
                assert!(!path.starts_with(real), "{} is in the real config folder", path.display());
            }
        }
        assert_eq!(resources::legacy_bundled_settings_ron(), None);
    }

    #[test]
    fn a_saved_config_stays_in_the_test_root() {
        let mut config = neothesia_core::config::Config::new();
        config.set_text_scale(115);
        config.save();
        assert!(resources::test_root().unwrap().join("settings.ron").exists());
    }
}
