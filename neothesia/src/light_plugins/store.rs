//! The folder of the player's light plug-ins, `<config root>/light_plugins`.
//!
//! A plug-in's local key is its file stem. Every key is checked, so a key is never a path.

use std::{
    io::Write,
    path::{Path, PathBuf},
};

use community_proto::ids::validate_nickname;
use light_plugins::{LightPlugin, MAX_FILE_BYTES, slug};

/// The folder's name under the config root.
pub const FOLDER: &str = "light_plugins";
const EXTENSION: &str = "lightplugin";
/// A nickname, `@` and an id.
const MAX_KEY_CHARS: usize = 96;
const MAX_ID_CHARS: usize = 64;

/// Resolved on every call: the active profile can change between application sessions.
pub fn folder() -> Option<PathBuf> {
    crate::utils::config_root().map(|root| root.join(FOLDER))
}

fn required_folder() -> Result<PathBuf, String> {
    folder().ok_or_else(|| "There is no folder for plug-ins".into())
}

/// Every readable plug-in as `(key, plug-in)`, by name. Broken files are logged and skipped.
pub fn list() -> Vec<(String, LightPlugin)> {
    folder().map(|dir| list_in(&dir)).unwrap_or_default()
}

pub fn load(key: &str) -> Result<LightPlugin, String> {
    load_in(&required_folder()?, key)
}

/// Write a plug-in and return its key. With `None` it is a new one: the key comes from its name,
/// never taking another plug-in's place, and becomes its id. With a key, that file is replaced.
pub fn save(key: Option<&str>, plugin: &LightPlugin) -> Result<String, String> {
    save_in(&required_folder()?, key, plugin)
}

pub fn delete(key: &str) -> Result<(), String> {
    delete_in(&required_folder()?, key)
}

/// Add a plug-in downloaded from the community, as `<nick>@<id>`; downloading it again updates it.
#[allow(dead_code)] // for the community screens and sharing to a file
pub fn install(nick: &str, text: &str) -> Result<String, String> {
    install_in(&required_folder()?, nick, text)
}

/// Add a plug-in file the player picked, as a new plug-in.
pub fn import(path: &Path) -> Result<String, String> {
    import_in(&required_folder()?, path)
}

/// Copy a plug-in to a file the player picked.
#[allow(dead_code)] // for the community screens and sharing to a file
pub fn export(key: &str, path: &Path) -> Result<(), String> {
    export_in(&required_folder()?, key, path)
}

fn valid_key(key: &str) -> bool {
    (1..=MAX_KEY_CHARS).contains(&key.len())
        && key
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'@'))
}

fn file_in(dir: &Path, key: &str) -> Result<PathBuf, String> {
    if !valid_key(key) {
        return Err("Not a plug-in name".into());
    }
    Ok(dir.join(format!("{key}.{EXTENSION}")))
}

/// Parse a file, without reading more than a plug-in may hold.
fn read(path: &Path) -> Result<LightPlugin, String> {
    use std::io::Read;
    let file = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut text = String::new();
    // One byte over the limit, so that `parse` sees a file that is too large.
    file.take(MAX_FILE_BYTES as u64 + 1)
        .read_to_string(&mut text)
        .map_err(|e| e.to_string())?;
    LightPlugin::parse(&text)
}

/// The text of a plug-in that would be read back.
fn checked_text(plugin: &LightPlugin) -> Result<String, String> {
    let text = plugin.to_text();
    LightPlugin::parse(&text)?;
    Ok(text)
}

fn list_in(dir: &Path) -> Vec<(String, LightPlugin)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for path in entries.filter_map(|e| e.ok()).map(|e| e.path()) {
        if path.extension().is_none_or(|e| e != EXTENSION) {
            continue;
        }
        let Some(key) = path
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|k| valid_key(k))
        else {
            log::warn!("Light plug-in skipped, bad file name: {}", path.display());
            continue;
        };
        match read(&path) {
            Ok(plugin) => out.push((key.to_owned(), plugin)),
            Err(e) => log::warn!("Light plug-in skipped: {}: {e}", path.display()),
        }
    }
    out.sort_by_cached_key(|(key, p)| (p.name.to_lowercase(), key.clone()));
    out
}

pub(super) fn load_in(dir: &Path, key: &str) -> Result<LightPlugin, String> {
    read(&file_in(dir, key)?)
}

/// Replace `path` in one step, so a crash never leaves half a plug-in.
fn write(path: &Path, text: &str) -> Result<(), String> {
    let part = path.with_extension("part");
    std::fs::write(&part, text)
        .and_then(|()| std::fs::rename(&part, path))
        .map_err(|e| e.to_string())
}

pub(super) fn save_in(
    dir: &Path,
    key: Option<&str>,
    plugin: &LightPlugin,
) -> Result<String, String> {
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    if let Some(key) = key {
        write(&file_in(dir, key)?, &checked_text(plugin)?)?;
        return Ok(key.to_owned());
    }
    let base = slug(&plugin.name);
    let mut plugin = plugin.clone();
    for n in 1.. {
        let suffix = if n == 1 {
            String::new()
        } else {
            format!("-{n}")
        };
        // Slugs are ASCII, so this cuts between characters.
        let kept = &base[..base.len().min(MAX_ID_CHARS - suffix.len())];
        plugin.id = format!("{kept}{suffix}");
        let text = checked_text(&plugin)?;
        match std::fs::File::create_new(file_in(dir, &plugin.id)?) {
            Ok(mut file) => {
                file.write_all(text.as_bytes()).map_err(|e| e.to_string())?;
                break;
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e.to_string()),
        }
    }
    Ok(plugin.id)
}

fn delete_in(dir: &Path, key: &str) -> Result<(), String> {
    std::fs::remove_file(file_in(dir, key)?).map_err(|e| e.to_string())
}

/// Whether the plug-in `id` of `nick` is in `dir`.
pub fn has_in(dir: &Path, nick: &str, id: &str) -> bool {
    file_in(dir, &format!("{nick}@{id}")).is_ok_and(|p| p.is_file())
}

pub fn install_in(dir: &Path, nick: &str, text: &str) -> Result<String, String> {
    // The server is untrusted: both parts end up in a file name. `parse` checks the id.
    let nick = validate_nickname(nick).map_err(|_| "bad uploader name".to_string())?;
    let plugin = LightPlugin::parse(text)?;
    let key = format!("{nick}@{}", plugin.id);
    std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    write(&file_in(dir, &key)?, text)?;
    Ok(key)
}

fn import_in(dir: &Path, path: &Path) -> Result<String, String> {
    save_in(dir, None, &read(path)?)
}

#[allow(dead_code)] // for the community screens and sharing to a file
fn export_in(dir: &Path, key: &str, path: &Path) -> Result<(), String> {
    let text = checked_text(&load_in(dir, key)?)?;
    std::fs::write(path, text).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use light_plugins::{Body, Template};

    fn plugin(name: &str) -> LightPlugin {
        LightPlugin {
            format: 1,
            id: "made-elsewhere".into(),
            name: name.into(),
            keyboard: "Glow".into(),
            body: Body::Blocks(Template::OneColour.blocks()),
        }
    }

    fn keys(dir: &Path) -> Vec<String> {
        list_in(dir).into_iter().map(|(key, _)| key).collect()
    }

    #[test]
    fn the_folder_is_under_the_config_root() {
        assert_eq!(
            folder(),
            crate::utils::config_root().map(|r| r.join("light_plugins"))
        );
    }

    #[test]
    fn a_new_plug_in_never_takes_anothers_place() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path().join("light_plugins");
        assert!(keys(&dir).is_empty(), "no folder yet");
        for expected in ["my-keys", "my-keys-2", "my-keys-3"] {
            assert_eq!(save_in(&dir, None, &plugin("My keys")).unwrap(), expected);
            assert_eq!(load_in(&dir, expected).unwrap().id, expected);
        }
        let long = plugin(&"a".repeat(60));
        save_in(&dir, None, &long).unwrap();
        save_in(&dir, None, &long).unwrap();
        assert_eq!(keys(&dir).len(), 5);
    }

    #[test]
    fn saving_with_a_key_replaces_that_plug_in_only_with_a_readable_one() {
        let dir = tempfile::tempdir().unwrap();
        let key = save_in(dir.path(), None, &plugin("One")).unwrap();
        let mut p = load_in(dir.path(), &key).unwrap();
        p.name = "Renamed".into();
        assert_eq!(save_in(dir.path(), Some(&key), &p), Ok(key.clone()));
        p.name = String::new();
        assert!(save_in(dir.path(), Some(&key), &p).is_err());
        assert_eq!(load_in(dir.path(), &key).unwrap().name, "Renamed");
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn the_list_is_by_name_and_skips_broken_files() {
        let dir = tempfile::tempdir().unwrap();
        save_in(dir.path(), None, &plugin("zebra")).unwrap();
        save_in(dir.path(), None, &plugin("Apple")).unwrap();
        std::fs::write(dir.path().join("broken.lightplugin"), "nonsense").unwrap();
        std::fs::write(
            dir.path().join("huge.lightplugin"),
            " ".repeat(MAX_FILE_BYTES + 2),
        )
        .unwrap();
        std::fs::write(dir.path().join("notes.txt"), "x").unwrap();
        assert_eq!(keys(dir.path()), ["apple", "zebra"]);
    }

    #[test]
    fn a_key_is_never_a_path() {
        let dir = tempfile::tempdir().unwrap();
        for key in ["", "../x", "a/b", "a\\b", ".hidden", "x.lightplugin"] {
            assert!(load_in(dir.path(), key).is_err(), "{key}");
            assert!(
                save_in(dir.path(), Some(key), &plugin("P")).is_err(),
                "{key}"
            );
            assert!(delete_in(dir.path(), key).is_err(), "{key}");
        }
    }

    #[test]
    fn a_download_is_kept_under_its_uploader_and_updated_in_place() {
        let dir = tempfile::tempdir().unwrap();
        let mut p = plugin("Shared");
        let key = install_in(dir.path(), "Some_One", &p.to_text()).unwrap();
        assert_eq!(key, "some_one@made-elsewhere");
        p.name = "Shared v2".into();
        install_in(dir.path(), "some_one", &p.to_text()).unwrap();
        assert_eq!(keys(dir.path()), [key.as_str()]);
        assert_eq!(load_in(dir.path(), &key).unwrap(), p);
        assert!(install_in(dir.path(), "../..", &p.to_text()).is_err());
        assert!(install_in(dir.path(), "some_one", "nonsense").is_err());
    }

    #[test]
    fn export_import_and_delete() {
        let dir = tempfile::tempdir().unwrap();
        let out = tempfile::tempdir().unwrap();
        let file = out.path().join("shared.lightplugin");
        let key = save_in(dir.path(), None, &plugin("Mine")).unwrap();
        export_in(dir.path(), &key, &file).unwrap();
        assert_eq!(import_in(dir.path(), &file).unwrap(), "mine-2");
        delete_in(dir.path(), &key).unwrap();
        assert_eq!(keys(dir.path()), ["mine-2"]);
        std::fs::write(&file, "nonsense").unwrap();
        assert!(import_in(dir.path(), &file).is_err());
    }
}
