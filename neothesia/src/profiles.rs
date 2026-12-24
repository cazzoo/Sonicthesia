//! Local player profile registry and storage locations.
//!
//! The original single-player data stays at the legacy config root and becomes the
//! built-in "Default" profile. Additional profiles use isolated subdirectories.

use std::path::PathBuf;

const REGISTRY_FILE: &str = "profiles.tsv";
const ACTIVE_FILE: &str = "active-profile";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub data_dir: PathBuf,
}

#[derive(Debug)]
pub struct ProfileStore {
    root: PathBuf,
    profiles: Vec<Profile>,
    active_id: String,
}

impl ProfileStore {
    /// Open the registry, creating the default profile on first use.
    /// The default profile deliberately points at `root` to preserve existing user data.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, String> {
        let root = root.into();
        std::fs::create_dir_all(&root)
            .map_err(|e| format!("cannot create profile root {}: {e}", root.display()))?;
        let registry = root.join(REGISTRY_FILE);
        if !registry.exists() {
            std::fs::write(&registry, "default\tDefault\n")
                .map_err(|e| format!("cannot initialise profile registry: {e}"))?;
        }

        let contents = std::fs::read_to_string(&registry);
        let mut profiles = contents
            .as_deref()
            .ok()
            .and_then(|text| parse_registry(text, &root).ok())
            .unwrap_or_default();

        if profiles.is_empty() {
            // Preserve a damaged registry for diagnosis/recovery; profile directories and
            // all user data remain untouched. Recreate only the registry with Default.
            let mut backup = root.join("profiles.tsv.corrupt");
            let mut suffix = 1;
            while backup.exists() {
                backup = root.join(format!("profiles.tsv.corrupt.{suffix}"));
                suffix += 1;
            }
            if registry.exists() {
                std::fs::rename(&registry, &backup)
                    .map_err(|e| format!("cannot back up corrupt profile registry: {e}"))?;
            }
            profiles.push(Profile {
                id: "default".to_string(),
                name: "Default".to_string(),
                data_dir: root.clone(),
            });
            std::fs::write(&registry, "default\tDefault\n")
                .map_err(|e| format!("cannot restore profile registry: {e}"))?;
        }

        let active_path = root.join(ACTIVE_FILE);
        let active_id = std::fs::read_to_string(active_path)
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|id| profiles.iter().any(|p| &p.id == id))
            .unwrap_or_else(|| "default".to_string());

        Ok(Self {
            root,
            profiles,
            active_id,
        })
    }

    pub fn profiles(&self) -> &[Profile] {
        &self.profiles
    }

    pub fn active(&self) -> &Profile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_id)
            .expect("active profile is always present in the validated registry")
    }

    pub fn select(&mut self, id: &str) -> Result<(), String> {
        if !self.profiles.iter().any(|p| p.id == id) {
            return Err(format!("unknown profile: {id}"));
        }
        std::fs::write(self.root.join(ACTIVE_FILE), id)
            .map_err(|e| format!("cannot save active profile: {e}"))?;
        self.active_id = id.to_string();
        Ok(())
    }

    pub fn create(&mut self, name: &str) -> Result<&Profile, String> {
        let name = name.trim();
        validate_name(name)?;
        let base = slug(name);
        let mut id = base.clone();
        let mut suffix = 2;
        while self.profiles.iter().any(|p| p.id == id)
            || self.root.join("profiles").join(&id).exists()
        {
            id = format!("{base}-{suffix}");
            suffix += 1;
        }
        let data_dir = self.root.join("profiles").join(&id);
        std::fs::create_dir_all(&data_dir)
            .map_err(|e| format!("cannot create profile data directory: {e}"))?;
        self.profiles.push(Profile {
            id,
            name: name.to_string(),
            data_dir: data_dir.clone(),
        });
        if let Err(error) = self.save_registry() {
            self.profiles.pop();
            // The directory was created by this operation and is still empty. Remove it
            // on rollback so a failed registry write does not leave a phantom profile.
            let _ = std::fs::remove_dir(&data_dir);
            return Err(error);
        }
        Ok(self.profiles.last().expect("profile was just inserted"))
    }

    pub fn rename(&mut self, id: &str, name: &str) -> Result<(), String> {
        let name = name.trim();
        validate_name(name)?;
        let index = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| format!("unknown profile: {id}"))?;
        let previous = self.profiles[index].name.clone();
        self.profiles[index].name = name.to_string();
        if let Err(error) = self.save_registry() {
            self.profiles[index].name = previous;
            return Err(error);
        }
        Ok(())
    }

    pub fn delete(&mut self, id: &str) -> Result<(), String> {
        if id == "default" {
            return Err("the default profile cannot be deleted".into());
        }
        if id == self.active_id {
            return Err("switch to another profile before deleting this one".into());
        }
        let index = self
            .profiles
            .iter()
            .position(|p| p.id == id)
            .ok_or_else(|| format!("unknown profile: {id}"))?;
        let profile = self.profiles.remove(index);
        if let Err(error) = self.save_registry() {
            self.profiles.insert(index, profile);
            return Err(error);
        }
        // The profile directory is intentionally retained: deleting a profile must not
        // irreversibly erase a player's data without a separate, explicit data-removal flow.
        log::info!(
            "Profile '{}' removed; data retained at {}",
            profile.name,
            profile.data_dir.display()
        );
        Ok(())
    }

    fn save_registry(&self) -> Result<(), String> {
        let mut text = String::new();
        for p in &self.profiles {
            text.push_str(&format!("{}\t{}\n", p.id, p.name));
        }
        // Write in place for Windows compatibility: std::fs::rename does not replace an
        // existing destination there. Callers roll back their in-memory mutation on error.
        std::fs::write(self.root.join(REGISTRY_FILE), text)
            .map_err(|e| format!("cannot save profile registry: {e}"))
    }
}

fn parse_registry(contents: &str, root: &std::path::Path) -> Result<Vec<Profile>, String> {
    let mut profiles = Vec::new();
    for (line_no, line) in contents.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let Some((id, name)) = line.split_once('\t') else {
            return Err(format!(
                "invalid profile registry entry on line {}",
                line_no + 1
            ));
        };
        validate_name(name.trim())
            .map_err(|_| format!("invalid profile name on line {}", line_no + 1))?;
        if !valid_id(id) {
            return Err(format!("invalid profile id on line {}", line_no + 1));
        }
        if profiles.iter().any(|p: &Profile| p.id == id) {
            return Err(format!("duplicate profile id: {id}"));
        }
        let data_dir = if id == "default" {
            root.to_path_buf()
        } else {
            root.join("profiles").join(id)
        };
        profiles.push(Profile {
            id: id.to_string(),
            name: name.to_string(),
            data_dir,
        });
    }
    if !profiles.iter().any(|p| p.id == "default") {
        profiles.insert(
            0,
            Profile {
                id: "default".to_string(),
                name: "Default".to_string(),
                data_dir: root.to_path_buf(),
            },
        );
    }
    Ok(profiles)
}

fn validate_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.chars().count() > 40 {
        return Err("profile name must contain 1 to 40 characters".into());
    }
    if name.chars().any(|c| c.is_control()) {
        return Err("profile name cannot contain control characters".into());
    }
    Ok(())
}

fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn slug(name: &str) -> String {
    let mut out = String::new();
    let mut dash = false;
    for c in name.chars().flat_map(char::to_lowercase) {
        if c.is_ascii_alphanumeric() {
            out.push(c);
            dash = false;
        } else if !dash && !out.is_empty() {
            out.push('-');
            dash = true;
        }
    }
    while out.ends_with('-') {
        out.pop();
    }
    if out.is_empty() { "player".into() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_open_keeps_legacy_data_in_default_profile() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("settings.ron"), "()").unwrap();
        let store = ProfileStore::open(dir.path()).unwrap();
        assert_eq!(store.active().id, "default");
        assert_eq!(store.active().data_dir, dir.path());
        assert!(dir.path().join("settings.ron").exists());
    }

    #[test]
    fn profiles_are_isolated_and_can_be_selected() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let p = store.create("Alice Smith").unwrap().clone();
        assert_eq!(p.id, "alice-smith");
        assert!(p.data_dir.starts_with(dir.path().join("profiles")));
        store.select(&p.id).unwrap();
        assert_eq!(store.active().id, p.id);
    }

    #[test]
    fn failed_create_rolls_back_memory_and_empty_directory() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let registry = dir.path().join(REGISTRY_FILE);
        std::fs::remove_file(&registry).unwrap();
        std::fs::create_dir(&registry).unwrap();

        assert!(store.create("Alice").is_err());
        assert_eq!(store.profiles().len(), 1);
        assert!(!dir.path().join("profiles/alice").exists());
    }

    #[test]
    fn registry_without_default_restores_legacy_default() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("profiles/alice")).unwrap();
        std::fs::write(dir.path().join(REGISTRY_FILE), "alice\tAlice\n").unwrap();
        let store = ProfileStore::open(dir.path()).unwrap();
        assert_eq!(store.active().id, "default");
        assert_eq!(store.profiles()[0].data_dir, dir.path());
        assert!(dir.path().join("profiles/alice").exists());
    }

    #[test]
    fn corrupt_registry_is_backed_up_and_default_is_restored() {
        let dir = tempfile::tempdir().unwrap();
        let registry = dir.path().join(REGISTRY_FILE);
        std::fs::write(&registry, "not-a-valid-registry").unwrap();
        std::fs::create_dir_all(dir.path().join("profiles/alice")).unwrap();

        let store = ProfileStore::open(dir.path()).unwrap();

        assert_eq!(store.active().id, "default");
        assert!(dir.path().join("profiles.tsv.corrupt").is_file());
        assert!(dir.path().join("profiles/alice").is_dir());
        assert_eq!(
            std::fs::read_to_string(&registry).unwrap(),
            "default\tDefault\n"
        );
    }

    #[test]
    fn profile_names_reject_tsv_control_characters() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        for bad in ["Alice\tAdmin", "Alice\nBob", "Alice\rBob"] {
            assert!(store.create(bad).is_err(), "{bad:?}");
        }
        let profile = store.create("Alice").unwrap().clone();
        for bad in ["Alice\tAdmin", "Alice\nBob", ""] {
            assert!(store.rename(&profile.id, bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn renamed_profile_round_trips_without_changing_its_name() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let profile = store.create("Alice").unwrap().clone();
        store.rename(&profile.id, "Alice & Bob").unwrap();
        let reopened = ProfileStore::open(dir.path()).unwrap();
        assert_eq!(
            reopened
                .profiles()
                .iter()
                .find(|p| p.id == profile.id)
                .unwrap()
                .name,
            "Alice & Bob"
        );
    }

    #[test]
    fn active_and_default_profiles_cannot_be_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        assert!(store.delete("default").is_err());
        let p = store.create("Bob").unwrap().clone();
        store.select(&p.id).unwrap();
        assert!(store.delete(&p.id).is_err());
    }
}
