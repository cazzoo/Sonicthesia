use std::{
    env,
    path::{Path, PathBuf},
};

/// A per-process folder that every user file path resolves into while testing, so a test
/// never reads or writes the player's settings, library, courses, banks or key. `None` in a
/// normal build.
pub fn test_root() -> Option<&'static Path> {
    #[cfg(any(test, feature = "test-isolation"))]
    {
        static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        return Some(
            ROOT.get_or_init(|| {
                let dir = env::temp_dir().join(format!("neothesia-test-{}", std::process::id()));
                let _ = std::fs::remove_dir_all(&dir);
                let _ = std::fs::create_dir_all(&dir);
                log::warn!("test isolation: user files resolve into {}", dir.display());
                dir
            })
            .as_path(),
        );
    }
    #[cfg(not(any(test, feature = "test-isolation")))]
    None
}

fn home() -> Option<PathBuf> {
    env::var_os("HOME")
        .and_then(|h| if h.is_empty() { None } else { Some(h) })
        .map(PathBuf::from)
}

/// Installation-wide writable data root, shared by every local profile.
pub fn installation_data_dir() -> Option<PathBuf> {
    if let Some(root) = test_root() {
        return Some(root.to_path_buf());
    }

    #[cfg(target_os = "windows")]
    return env::var_os("APPDATA")
        .filter(|p| !p.is_empty())
        .map(PathBuf::from)
        .map(|p| p.join("neothesia"))
        .or_else(|| {
            env::var_os("USERPROFILE")
                .filter(|p| !p.is_empty())
                .map(PathBuf::from)
                .map(|p| p.join("AppData").join("Roaming").join("neothesia"))
        });

    #[cfg(target_os = "macos")]
    return macos_settings_ron(home()).and_then(|p| p.parent().map(Path::to_path_buf));

    #[cfg(all(unix, not(target_os = "macos")))]
    return env::var_os("XDG_CONFIG_HOME")
        .and_then(|h| {
            if h.is_empty() {
                None
            } else {
                Some(PathBuf::from(h))
            }
        })
        .map(|p| p.join("neothesia"))
        .or_else(|| home().map(|h| h.join(".config").join("neothesia")));
}

/// Active profile's writable data root.
pub fn user_config_dir() -> Option<PathBuf> {
    if let Some(root) = test_root() {
        return Some(root.to_path_buf());
    }
    profile_config_dir().or_else(installation_data_dir)
}

fn profile_config_dir() -> Option<PathBuf> {
    env::var_os("SONICTHESIA_PROFILE_DIR").and_then(|p| {
        if p.is_empty() {
            None
        } else {
            Some(PathBuf::from(p))
        }
    })
}

/// Resolve a profile's settings file, preserving a legacy path for the default profile
/// when a platform historically stored settings separately from its other user data.
fn profile_settings_path(
    profile_dir: &Path,
    installation_dir: Option<&Path>,
    legacy_path: Option<&Path>,
) -> PathBuf {
    if Some(profile_dir) == installation_dir {
        if let Some(path) = legacy_path {
            return path.to_path_buf();
        }
    }
    profile_dir.join("settings.ron")
}

fn xdg_config() -> Option<PathBuf> {
    user_config_dir()
}

pub fn default_sf2() -> Option<PathBuf> {
    #[cfg(all(target_family = "unix", not(target_os = "macos")))]
    {
        if let Some(path) = installation_data_dir().map(|p| p.join("default.sf2"))
            && path.exists()
        {
            return Some(path);
        }

        // <prefix>/bin/neothesia -> <prefix>/share/neothesia/default.sf2
        if let Some(path) = std::env::current_exe().ok().and_then(|exe_path| {
            exe_path
                .parent()
                .and_then(|path| path.parent())
                .map(|pfx_path| pfx_path.join("share").join("neothesia").join("default.sf2"))
        }) && path.exists()
        {
            return Some(path);
        }

        let flatpak = PathBuf::from("/app/share/neothesia/default.sf2");
        if flatpak.exists() {
            Some(flatpak)
        } else {
            None
        }
    }

    #[cfg(target_os = "windows")]
    return Some(PathBuf::from("./default.sf2"));

    #[cfg(target_os = "macos")]
    return bundled_resource_path("default", "sf2")
        .map(PathBuf::from)
        .or_else(|| {
            dev_default_sf2(env::current_dir().ok(), env::current_exe().ok(), |p| {
                p.exists()
            })
        });
}

/// Outside an app bundle (`cargo run`): `default.sf2` in the working folder, else next to
/// the executable or in one of its parent folders (the workspace root for `target/debug/neothesia`).
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
fn dev_default_sf2(
    cwd: Option<PathBuf>,
    exe: Option<PathBuf>,
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    let from_cwd = cwd.map(|dir| dir.join("default.sf2"));
    let from_exe = exe
        .iter()
        .flat_map(|exe| exe.ancestors().skip(1).take(4))
        .map(|dir| dir.join("default.sf2"));
    from_cwd.into_iter().chain(from_exe).find(|p| exists(p))
}

pub fn settings_ron() -> Option<PathBuf> {
    if let Some(root) = test_root() {
        return Some(root.join("settings.ron"));
    }

    if let Some(root) = profile_config_dir() {
        // Windows historically stores settings.ron in the working directory, while the
        // other user data lives under %APPDATA%/neothesia. Keep that legacy location for
        // Default; additional profiles store settings alongside their own data.
        #[cfg(target_os = "windows")]
        return Some(profile_settings_path(
            &root,
            installation_data_dir().as_deref(),
            Some(Path::new("./settings.ron")),
        ));
        #[cfg(not(target_os = "windows"))]
        return Some(profile_settings_path(&root, None, None));
    }

    #[cfg(all(target_family = "unix", not(target_os = "macos")))]
    return xdg_config().map(|p| p.join("settings.ron"));

    #[cfg(target_os = "windows")]
    return Some(PathBuf::from("./settings.ron"));

    #[cfg(target_os = "macos")]
    return macos_settings_ron(home());
}

/// macOS: the settings file lives in the per-user Application Support folder. The app
/// bundle is read-only and is replaced on every update, and `pathForResource` yields
/// nothing for a file the bundle does not ship, so it cannot be the save location.
pub fn macos_settings_ron(home: Option<PathBuf>) -> Option<PathBuf> {
    home.map(|h| {
        h.join("Library")
            .join("Application Support")
            .join("neothesia")
            .join("settings.ron")
    })
}

/// Settings file shipped inside the app bundle by older builds (read-only fallback).
pub fn legacy_bundled_settings_ron() -> Option<PathBuf> {
    if test_root().is_some() {
        return None;
    }

    #[cfg(target_os = "macos")]
    return bundled_resource_path("settings", "ron").map(PathBuf::from);

    #[cfg(not(target_os = "macos"))]
    return None;
}

#[cfg(target_os = "macos")]
fn bundled_resource_path(name: &str, extension: &str) -> Option<String> {
    use objc::{
        msg_send,
        runtime::{Class, Object},
        sel, sel_impl,
    };

    unsafe {
        let cls = Class::get("NSBundle").unwrap();
        let bundle: *mut Object = msg_send![cls, mainBundle];
        let cls = Class::get("NSString").unwrap();
        let objc_str: *mut Object = msg_send![cls, alloc];
        let objc_name: *mut Object = msg_send![objc_str,
                                              initWithBytes:name.as_ptr()
                                              length:name.len()
                                              encoding: 4]; // UTF8_ENCODING
        let objc_str: *mut Object = msg_send![cls, alloc];
        let objc_ext: *mut Object = msg_send![objc_str,
                                              initWithBytes:extension.as_ptr()
                                              length:extension.len()
                                              encoding: 4]; // UTF8_ENCODING
        let ini: *mut Object = msg_send![bundle,
                                         pathForResource:objc_name
                                         ofType:objc_ext];
        let _: () = msg_send![objc_name, release];
        let _: () = msg_send![objc_ext, release];
        // Not running from an .app bundle (e.g. `cargo run`): no resource.
        // Messaging nil through `msg_send!` forms a null reference, which
        // debug builds abort on.
        if ini.is_null() {
            return None;
        }
        let cstr: *const i8 = msg_send![ini, UTF8String];
        if cstr != std::ptr::null() {
            let rstr = std::ffi::CStr::from_ptr(cstr)
                .to_string_lossy()
                .into_owned();
            return Some(rstr);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_profile_can_keep_a_legacy_settings_path_while_new_profiles_are_isolated() {
        let installation = Path::new("/data/neothesia");
        let default_path = profile_settings_path(
            installation,
            Some(installation),
            Some(Path::new("./settings.ron")),
        );
        assert_eq!(default_path, PathBuf::from("./settings.ron"));

        let alice = installation.join("profiles/alice");
        let alice_path = profile_settings_path(
            &alice,
            Some(installation),
            Some(Path::new("./settings.ron")),
        );
        assert_eq!(alice_path, alice.join("settings.ron"));
    }

    #[test]
    fn macos_settings_path_is_user_writable_and_independent_of_bundle() {
        assert_eq!(
            macos_settings_ron(Some(PathBuf::from("/Users/x"))),
            Some(PathBuf::from(
                "/Users/x/Library/Application Support/neothesia/settings.ron"
            ))
        );
        assert_eq!(macos_settings_ron(None), None);
    }

    #[test]
    fn dev_bank_prefers_the_working_folder() {
        let found = dev_default_sf2(
            Some(PathBuf::from("/cwd")),
            Some(PathBuf::from("/w/target/debug/neothesia")),
            |_| true,
        );
        assert_eq!(found, Some(PathBuf::from("/cwd/default.sf2")));
    }

    #[test]
    fn dev_bank_is_found_above_the_executable() {
        let found = dev_default_sf2(
            Some(PathBuf::from("/elsewhere")),
            Some(PathBuf::from("/w/target/debug/neothesia")),
            |p| p == Path::new("/w/default.sf2"),
        );
        assert_eq!(found, Some(PathBuf::from("/w/default.sf2")));
    }

    #[test]
    fn dev_bank_is_none_when_nothing_exists() {
        let found = dev_default_sf2(
            Some(PathBuf::from("/cwd")),
            Some(PathBuf::from("/w/target/debug/neothesia")),
            |_| false,
        );
        assert_eq!(found, None);
        assert_eq!(dev_default_sf2(None, None, |_| true), None);
    }
}
