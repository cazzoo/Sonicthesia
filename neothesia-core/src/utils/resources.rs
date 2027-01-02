use std::{
    env,
    path::{Path, PathBuf},
    sync::RwLock,
};

/// The data folder of the player now playing; `None` until the app picks one.
static ACTIVE_PROFILE_DIR: RwLock<Option<PathBuf>> = RwLock::new(None);

/// Point every per-player path at `dir`. Change it only while nothing that reads player
/// data is running.
pub fn set_active_profile_dir(dir: Option<PathBuf>) {
    *ACTIVE_PROFILE_DIR
        .write()
        .unwrap_or_else(|e| e.into_inner()) = dir;
}

/// A per-process folder that every user file path resolves into while testing, so a test
/// never reads or writes the player's settings, library, courses, banks or key. `None` in a
/// normal build.
pub fn test_root() -> Option<&'static Path> {
    #[cfg(any(test, feature = "test-isolation"))]
    {
        static ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();
        return Some(
            ROOT.get_or_init(|| {
                let dir = platform::fs::temp_dir()
                    .join(format!("neothesia-test-{}", platform::process::id()));
                let _ = platform::fs::remove_dir_all(&dir);
                let _ = platform::fs::create_dir_all(&dir);
                log::warn!("test isolation: user files resolve into {}", dir.display());
                dir
            })
            .as_path(),
        );
    }
    #[cfg(not(any(test, feature = "test-isolation")))]
    None
}

/// Where the browser build keeps everything it saves.
#[cfg(target_arch = "wasm32")]
const WEB_DATA_DIR: &str = "/sonicthesia";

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

    #[cfg(target_arch = "wasm32")]
    return Some(PathBuf::from(WEB_DATA_DIR));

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
    choose_user_dir(test_root(), profile_config_dir(), installation_data_dir)
}

fn profile_config_dir() -> Option<PathBuf> {
    ACTIVE_PROFILE_DIR
        .read()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The test root wins over the active profile, which wins over the installation folder.
fn choose_user_dir(
    test_root: Option<&Path>,
    active: Option<PathBuf>,
    installation: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    match test_root {
        Some(root) => Some(root.to_path_buf()),
        None => active.or_else(installation),
    }
}

/// Where the settings file is: in the test root, else the active profile's (`legacy` for the
/// default profile, whose folder is the installation one), else `platform_default`.
fn choose_settings_path(
    test_root: Option<&Path>,
    active: Option<&Path>,
    installation: Option<&Path>,
    legacy: Option<&Path>,
    platform_default: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    match (test_root, active) {
        (Some(root), _) => Some(root.join("settings.ron")),
        (None, Some(dir)) => Some(profile_settings_path(dir, installation, legacy)),
        (None, None) => platform_default(),
    }
}

/// Resolve a profile's settings file, preserving a legacy path for the default profile
/// when a platform historically stored settings separately from its other user data.
fn profile_settings_path(
    profile_dir: &Path,
    installation_dir: Option<&Path>,
    legacy_path: Option<&Path>,
) -> PathBuf {
    if Some(profile_dir) == installation_dir
        && let Some(path) = legacy_path
    {
        return path.to_path_buf();
    }
    profile_dir.join("settings.ron")
}

pub fn default_sf2() -> Option<PathBuf> {
    #[cfg(all(target_family = "unix", not(target_os = "macos")))]
    {
        if let Some(path) = installation_data_dir().map(|p| p.join("default.sf2"))
            && platform::fs::exists(&path)
        {
            return Some(path);
        }

        // <prefix>/bin/neothesia -> <prefix>/share/neothesia/default.sf2
        if let Some(path) = std::env::current_exe().ok().and_then(|exe_path| {
            exe_path
                .parent()
                .and_then(|path| path.parent())
                .map(|pfx_path| pfx_path.join("share").join("neothesia").join("default.sf2"))
        }) && platform::fs::exists(&path)
        {
            return Some(path);
        }

        let flatpak = PathBuf::from("/app/share/neothesia/default.sf2");
        if platform::fs::exists(&flatpak) {
            Some(flatpak)
        } else {
            None
        }
    }

    #[cfg(target_os = "windows")]
    return Some(PathBuf::from("./default.sf2"));

    // The page mounts the bundled bank here.
    #[cfg(target_arch = "wasm32")]
    return Some(PathBuf::from("/app/default.sf2")).filter(|p| platform::fs::exists(p));

    #[cfg(target_os = "macos")]
    return bundled_resource_path("default", "sf2")
        .map(PathBuf::from)
        .or_else(|| {
            dev_default_sf2(env::current_dir().ok(), env::current_exe().ok(), |p| {
                platform::fs::exists(p)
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
    // Windows historically stores settings.ron in the working directory, while the other
    // user data lives under %APPDATA%/neothesia. Default keeps that legacy location;
    // additional profiles store settings alongside their own data.
    #[cfg(target_os = "windows")]
    let legacy = Some(Path::new("./settings.ron"));
    #[cfg(not(target_os = "windows"))]
    let legacy: Option<&Path> = None;

    choose_settings_path(
        test_root(),
        profile_config_dir().as_deref(),
        installation_data_dir().as_deref(),
        legacy,
        platform_settings_ron,
    )
}

/// The settings file when no profile is active.
fn platform_settings_ron() -> Option<PathBuf> {
    #[cfg(all(target_family = "unix", not(target_os = "macos")))]
    return installation_data_dir().map(|p| p.join("settings.ron"));

    #[cfg(target_os = "windows")]
    return Some(PathBuf::from("./settings.ron"));

    #[cfg(target_os = "macos")]
    return macos_settings_ron(home());

    #[cfg(target_arch = "wasm32")]
    return installation_data_dir().map(|p| p.join("settings.ron"));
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
    fn the_user_folder_is_the_test_root_then_the_active_profile_then_the_installation() {
        let install = || Some(PathBuf::from("/data/neothesia"));
        let alice = PathBuf::from("/data/neothesia/profiles/alice");
        assert_eq!(
            choose_user_dir(Some(Path::new("/test")), Some(alice.clone()), install),
            Some(PathBuf::from("/test"))
        );
        assert_eq!(
            choose_user_dir(None, Some(alice.clone()), install),
            Some(alice)
        );
        assert_eq!(choose_user_dir(None, None, install), install());
    }

    #[test]
    fn the_settings_file_follows_the_active_profile_and_keeps_the_windows_default_path() {
        let install = Path::new("/data/neothesia");
        let alice = install.join("profiles/alice");
        let legacy = Some(Path::new("./settings.ron"));
        let choose = |test, active, legacy| {
            choose_settings_path(test, active, Some(install), legacy, || {
                Some(PathBuf::from("/platform/settings.ron"))
            })
        };
        assert_eq!(
            choose(Some(Path::new("/test")), Some(&*alice), legacy),
            Some(PathBuf::from("/test/settings.ron"))
        );
        // Windows: Default keeps the file in the working folder, others have their own.
        assert_eq!(
            choose(None, Some(install), legacy),
            Some(PathBuf::from("./settings.ron"))
        );
        assert_eq!(
            choose(None, Some(&*alice), legacy),
            Some(alice.join("settings.ron"))
        );
        // Elsewhere Default's file is in its own folder.
        assert_eq!(
            choose(None, Some(install), None),
            Some(install.join("settings.ron"))
        );
        assert_eq!(
            choose(None, None, legacy),
            Some(PathBuf::from("/platform/settings.ron"))
        );
    }

    #[test]
    fn the_active_profile_is_set_and_cleared_at_run_time_and_never_escapes_the_test_root() {
        set_active_profile_dir(Some(PathBuf::from("/data/neothesia/profiles/bob")));
        assert_eq!(
            profile_config_dir(),
            Some(PathBuf::from("/data/neothesia/profiles/bob"))
        );
        assert_eq!(user_config_dir().as_deref(), test_root());
        set_active_profile_dir(None);
        assert_eq!(profile_config_dir(), None);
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
