use std::{future::Future, pin::Pin};

pub use neothesia_core::utils::*;

/// `<config dir>/neothesia`, the folder every user file lives in; the test root while testing.
pub fn config_root() -> Option<std::path::PathBuf> {
    resources::user_config_dir().or_else(|| dirs::config_dir().map(|d| d.join("neothesia")))
}

/// Installation-wide writable data shared across all local profiles (e.g. imported SF2/SF3).
pub fn shared_data_root() -> Option<std::path::PathBuf> {
    resources::installation_data_dir().or_else(|| dirs::config_dir().map(|d| d.join("neothesia")))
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
            assert!(
                path.starts_with(root),
                "{} is outside the test root",
                path.display()
            );
            if let Some(real) = &real {
                assert!(
                    !path.starts_with(real),
                    "{} is in the real config folder",
                    path.display()
                );
            }
        }
        assert_eq!(resources::legacy_bundled_settings_ron(), None);
    }

    #[test]
    fn player_data_paths_are_isolated_while_sound_banks_are_shared() {
        let root = tempfile::tempdir().unwrap();
        let alice = root.path().join("profiles/alice");
        let bob = root.path().join("profiles/bob");
        let shared = root.path();

        let alice_paths = [
            alice.join("settings.ron"),
            alice.join("song_library.db"),
            crate::community::keystore::key_path_in(&alice),
            crate::community::download::songs_dir_in(&alice),
            crate::community::download::courses_dir_in(&alice),
            crate::create::store::recordings_dir_in(&alice),
        ];
        let bob_paths = [
            bob.join("settings.ron"),
            bob.join("song_library.db"),
            crate::community::keystore::key_path_in(&bob),
            crate::community::download::songs_dir_in(&bob),
            crate::community::download::courses_dir_in(&bob),
            crate::create::store::recordings_dir_in(&bob),
        ];

        for path in &alice_paths {
            assert!(
                path.starts_with(&alice),
                "Alice path escaped profile root: {}",
                path.display()
            );
        }
        for path in &bob_paths {
            assert!(
                path.starts_with(&bob),
                "Bob path escaped profile root: {}",
                path.display()
            );
        }
        for alice_path in &alice_paths {
            for bob_path in &bob_paths {
                assert_ne!(alice_path, bob_path, "profile data path collision");
            }
        }

        // MIDI instrument definitions are currently code/bundled resources, not player
        // state. Imported SF2/SF3 files are deliberately rooted outside both profiles.
        let banks = crate::sound::bank::imported_dir_in(shared);
        assert!(banks.starts_with(shared));
        assert!(!banks.starts_with(&alice));
        assert!(!banks.starts_with(&bob));
        assert_eq!(banks, crate::sound::bank::imported_dir_in(shared));
    }

    #[test]
    fn a_saved_config_stays_in_the_test_root() {
        let mut config = neothesia_core::config::Config::new();
        config.set_text_scale(115);
        config.save();
        assert!(
            resources::test_root()
                .unwrap()
                .join("settings.ron")
                .exists()
        );
    }
}
