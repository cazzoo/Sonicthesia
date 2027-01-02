//! This computer's signing key, stored in the config directory in the same base32 form as a
//! recovery code. The account's recovery code is another key, and is never stored.

use community_proto::auth::Identity;
use std::io;
use std::path::{Path, PathBuf};

/// `<dir>/community_key`.
pub fn key_path_in(dir: &Path) -> PathBuf {
    dir.join("community_key")
}

/// `<config dir>/neothesia/community_key`.
#[cfg(test)]
pub fn key_path() -> Option<PathBuf> {
    crate::utils::config_root().map(|d| key_path_in(&d))
}

pub fn load_at(path: &Path) -> Option<Identity> {
    read_at(path)
        .map_err(|e| log::warn!("could not read the community key: {e}"))
        .ok()
        .flatten()
}

/// The stored key, `None` when there is no file. A file that is there but holds no key is an
/// `InvalidData` error; one that cannot be read is any other error.
pub fn read_at(path: &Path) -> io::Result<Option<Identity>> {
    let bytes = match platform::fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    std::str::from_utf8(&bytes)
        .ok()
        .and_then(|text| Identity::from_recovery_code(text.trim()).ok())
        .map(Some)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "not a recovery code"))
}

/// Save the key, owner-only. A file that holds anything else is copied aside first, and one
/// that cannot be read is not replaced.
pub fn save_at(path: &Path, id: &Identity) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        platform::fs::create_dir_all(parent)?;
    }
    let code = id.recovery_code();
    match platform::fs::read(path) {
        Ok(old) if old.trim_ascii() == code.as_bytes() => {}
        Ok(old) => copy_aside(path, &old)?,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(e),
    }
    crate::create::store::write_atomic_private(path, code.as_bytes())
}

/// Whether [`save_at`] can be expected to work, without touching the key file.
pub fn check_writable(path: &Path) -> io::Result<()> {
    match platform::fs::read(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
        _ => {}
    }
    let parent = path.parent().ok_or_else(|| io::Error::other("no folder"))?;
    platform::fs::create_dir_all(parent)?;
    let probe = path.with_extension("probe");
    crate::create::store::write_atomic_private(&probe, b"")?;
    platform::fs::remove_file(probe)
}

/// Keep `bytes` under the first free `<name>.bak`, `.bak-2`, ... beside `path`.
fn copy_aside(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let base = path.file_name().unwrap_or_default().to_string_lossy();
    for n in 1..1000 {
        let backup = path.with_file_name(match n {
            1 => format!("{base}.bak"),
            n => format!("{base}.bak-{n}"),
        });
        if platform::fs::read(&backup).is_ok_and(|old| old == bytes) {
            return Ok(());
        }
        if platform::fs::symlink_metadata(&backup).is_err() {
            return crate::create::store::write_atomic_private(&backup, bytes);
        }
    }
    Err(io::Error::other("no free backup name"))
}

pub fn forget_at(path: &Path) -> io::Result<()> {
    match platform::fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// `Identity` is not `Clone`; round-trip through the recovery code.
pub fn duplicate(id: &Identity) -> Identity {
    Identity::from_recovery_code(&id.recovery_code()).expect("own recovery code parses")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keystore_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = key_path_in(dir.path());
        assert!(load_at(&path).is_none());
        let id = Identity::generate();
        save_at(&path, &id).unwrap();
        assert_eq!(load_at(&path).unwrap().public_hex(), id.public_hex());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        forget_at(&path).unwrap();
        assert!(load_at(&path).is_none());
        forget_at(&path).unwrap();
    }

    #[test]
    fn saving_keeps_whatever_the_key_file_held() {
        let dir = tempfile::tempdir().unwrap();
        let path = key_path_in(dir.path());
        std::fs::write(&path, "damaged").unwrap();
        assert!(load_at(&path).is_none());
        assert_eq!(
            read_at(&path).err().unwrap().kind(),
            io::ErrorKind::InvalidData
        );
        let first = Identity::generate();
        save_at(&path, &first).unwrap();
        save_at(&path, &first).unwrap();
        // The file is replaced, never rewritten in place.
        let link = dir.path().join("before");
        std::fs::hard_link(&path, &link).unwrap();
        let second = Identity::generate();
        save_at(&path, &second).unwrap();
        assert_eq!(
            std::fs::read_to_string(link).unwrap(),
            first.recovery_code()
        );

        let backup = |name: &str| std::fs::read_to_string(dir.path().join(name)).unwrap();
        assert_eq!(backup("community_key.bak"), "damaged");
        assert_eq!(backup("community_key.bak-2"), first.recovery_code());
        assert!(!dir.path().join("community_key.bak-3").exists());
        assert_eq!(load_at(&path).unwrap().public_hex(), second.public_hex());
    }

    #[cfg(unix)]
    #[test]
    fn a_key_file_that_cannot_be_read_is_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = key_path_in(dir.path());
        std::os::unix::fs::symlink(&path, &path).unwrap();
        assert!(save_at(&path, &Identity::generate()).is_err());
        assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
    }
}
