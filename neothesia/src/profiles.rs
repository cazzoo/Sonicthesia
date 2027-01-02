//! Local player profile registry and storage locations.
//!
//! The original single-player data stays at the legacy config root and becomes the
//! built-in "Default" profile. Additional profiles use isolated subdirectories.

use crate::create::store::write_atomic;
use crate::scene::kids::learn::{Mark, Marks};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use crate::song_library::SongLibraryDatabase;

const REGISTRY_FILE: &str = "profiles.tsv";
const ACTIVE_FILE: &str = "active-profile";
const DATABASE_FILE: &str = "song_library.db";
/// In a child's data folder; its text is the play time in minutes, 0 for no limit.
pub const KIDS_FILE: &str = "kids-mode";
/// In a child's data folder; one digit for each stone of the learning path.
const KIDS_MARKS_FILE: &str = "kids-learning";

/// Set when a damaged registry was rebuilt, until the app has said so.
static REPAIRED: AtomicBool = AtomicBool::new(false);

/// True once after the player list was rebuilt.
pub fn take_repair_notice() -> bool {
    REPAIRED.swap(false, Ordering::Relaxed)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub data_dir: PathBuf,
}

/// A change of player that the running app is asked to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProfileRequest {
    /// Switch to the player with this id.
    Switch(String),
    /// Create a player, a child when `kids` is set, then switch to them.
    Create { name: String, kids: bool },
}

/// One player, as lists of players show them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayerCard {
    pub id: String,
    pub name: String,
    /// `None` when the player has no progress that can be read.
    pub level: Option<u32>,
    /// A child, who plays in kids mode. Never set for Default.
    pub kids: bool,
}

/// The players on this computer and the one playing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Players {
    pub list: Vec<PlayerCard>,
    pub active: String,
}

impl Players {
    /// Read the registry under `root` and each player's level. An unreadable registry gives
    /// no players.
    pub fn read(root: &Path) -> Self {
        let store = match ProfileStore::open(root) {
            Ok(store) => store,
            Err(e) => {
                log::warn!("Could not read the local profiles: {e}");
                return Self::default();
            }
        };
        Self {
            list: store
                .profiles()
                .iter()
                .map(|p| PlayerCard {
                    id: p.id.clone(),
                    name: p.name.clone(),
                    level: level_of(&p.data_dir.join(DATABASE_FILE)),
                    kids: p.id != "default" && kids_minutes(&p.data_dir).is_some(),
                })
                .collect(),
            active: store.active().id.clone(),
        }
    }
}

/// The level stored in a player's database, opened read-only: it is never created or
/// migrated here.
fn level_of(database: &Path) -> Option<u32> {
    use rusqlite::{Connection, OpenFlags};
    let conn = Connection::open_with_flags(database, OpenFlags::SQLITE_OPEN_READ_ONLY).ok()?;
    conn.busy_timeout(std::time::Duration::from_millis(200))
        .ok()?;
    let xp = crate::progress::store::total_xp(&conn).ok()?;
    Some(crate::progress::xp::level_for(xp).0)
}

/// A child's play time in minutes, 0 for no limit, `None` for a player who is not a child.
/// A file that cannot be read or understood gives no limit.
pub fn kids_minutes(data_dir: &Path) -> Option<u32> {
    match platform::fs::read_to_string(data_dir.join(KIDS_FILE)) {
        Ok(text) => Some(match text.trim() {
            "10" => 10,
            "20" => 20,
            _ => 0,
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => {
            log::warn!("Could not read the kids mode file: {e}");
            Some(0)
        }
    }
}

/// Mark the player of this folder as a child with this play time.
pub fn save_kids_minutes(data_dir: &Path, minutes: u32) -> Result<(), String> {
    write_small(&data_dir.join(KIDS_FILE), minutes.to_string().as_bytes())
        .map_err(|e| format!("cannot save the kids mode setting: {e}"))
}

/// A child's marks on the learning path. Missing or unreadable text means none yet.
pub fn kids_marks(data_dir: &Path) -> Marks {
    let text = match platform::fs::read_to_string(data_dir.join(KIDS_MARKS_FILE)) {
        Ok(text) => text,
        Err(e) => {
            if e.kind() != std::io::ErrorKind::NotFound {
                log::warn!("Could not read the learning file: {e}");
            }
            return Marks::default();
        }
    };
    let marks: Option<Vec<Mark>> = text
        .trim()
        .chars()
        .map(|c| match c {
            '0' => Some(Mark::NotYet),
            '1' => Some(Mark::Helped),
            '2' => Some(Mark::Alone),
            _ => None,
        })
        .collect();
    marks
        .and_then(|marks| marks.try_into().ok())
        .unwrap_or_default()
}

pub fn save_kids_marks(data_dir: &Path, marks: &Marks) -> Result<(), String> {
    let text: String = marks
        .iter()
        .map(|mark| match mark {
            Mark::NotYet => '0',
            Mark::Helped => '1',
            Mark::Alone => '2',
        })
        .collect();
    write_small(&data_dir.join(KIDS_MARKS_FILE), text.as_bytes())
        .map_err(|e| format!("cannot save the learning marks: {e}"))
}

/// Write one of this module's files atomically. A file that is there but cannot be read is
/// not replaced: what it holds was never seen.
fn write_small(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    match platform::fs::read(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => write_atomic(path, bytes),
    }
}

/// Where the app has to move to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SwitchTarget {
    pub id: String,
    pub data_dir: PathBuf,
}

/// Do everything that can fail in a change of player, while the current one still runs:
/// create the player if asked, open their data folder and database, and save the choice.
/// `running` is the player the app runs as, `None` at the launch picker.
/// `Ok(None)` when `running` already is that player. On an error nothing has changed: the
/// choice is as it was, and a player created here is removed again.
pub fn prepare(
    root: &Path,
    running: Option<&str>,
    request: &ProfileRequest,
) -> Result<Option<SwitchTarget>, String> {
    let mut store = ProfileStore::open(root)?;
    let (id, created) = match request {
        ProfileRequest::Switch(id) if Some(id.as_str()) == running => return Ok(None),
        ProfileRequest::Switch(id) => (id.clone(), false),
        ProfileRequest::Create { name, .. } => (store.create(name)?.id.clone(), true),
    };
    let data_dir = store
        .profiles()
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.data_dir.clone())
        .ok_or_else(|| format!("unknown profile: {id}"))?;
    let kids = matches!(request, ProfileRequest::Create { kids: true, .. });
    let prepared = open_data(&data_dir)
        .and_then(|()| match kids {
            true => store.set_kids(&id, true),
            false => Ok(()),
        })
        .and_then(|()| store.select(&id));
    if let Err(error) = prepared {
        if created {
            match store.delete(&id) {
                // `create` only ever takes a folder that did not exist.
                Ok(()) => {
                    let _ = platform::fs::remove_dir_all(&data_dir);
                }
                Err(e) => log::warn!("Could not undo the new profile: {e}"),
            }
        }
        return Err(error);
    }
    Ok(Some(SwitchTarget { id, data_dir }))
}

/// Make sure a player's folder and database can be opened.
fn open_data(data_dir: &Path) -> Result<(), String> {
    platform::fs::create_dir_all(data_dir)
        .map_err(|e| format!("cannot open the profile data directory: {e}"))?;
    let (_, damaged) = SongLibraryDatabase::open_or_recover(data_dir.join(DATABASE_FILE))
        .map_err(|e| format!("cannot open the profile database: {e}"))?;
    if let Some(kept) = damaged {
        crate::context::notify(&crate::context::damaged_library_notice(&kept));
    }
    Ok(())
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
    /// A registry with invalid content is rebuilt; one that cannot be read is an error and is
    /// left as it is.
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, String> {
        let root = root.into();
        platform::fs::create_dir_all(&root)
            .map_err(|e| format!("cannot create profile root {}: {e}", root.display()))?;
        let registry = root.join(REGISTRY_FILE);
        let contents = match platform::fs::read(&registry) {
            Ok(contents) => contents,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                let contents = b"default\tDefault\n".to_vec();
                write_atomic(&registry, &contents)
                    .map_err(|e| format!("cannot initialise profile registry: {e}"))?;
                contents
            }
            Err(e) => return Err(format!("cannot read profile registry: {e}")),
        };
        let parsed = String::from_utf8(contents)
            .ok()
            .filter(|text| text.lines().any(|line| !line.trim().is_empty()))
            .and_then(|text| parse_registry(&text, &root).ok());
        let profiles = match parsed {
            Some(profiles) => profiles,
            None => rebuild_registry(&root)?,
        };

        let active_path = root.join(ACTIVE_FILE);
        let active_id = platform::fs::read_to_string(active_path)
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
        write_small(&self.root.join(ACTIVE_FILE), id.as_bytes())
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
            || platform::fs::exists(self.root.join("profiles").join(&id))
        {
            id = format!("{base}-{suffix}");
            suffix += 1;
        }
        let data_dir = self.root.join("profiles").join(&id);
        platform::fs::create_dir_all(&data_dir)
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
            let _ = platform::fs::remove_dir(&data_dir);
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

    /// Turn kids mode on or off for a player. Default is always a grown-up.
    pub fn set_kids(&mut self, id: &str, on: bool) -> Result<(), String> {
        if id == "default" {
            return Err("the default profile cannot be a child".into());
        }
        let profile = self
            .profiles
            .iter()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("unknown profile: {id}"))?;
        if on {
            // A child already keeps their play time.
            match kids_minutes(&profile.data_dir) {
                Some(_) => Ok(()),
                None => save_kids_minutes(&profile.data_dir, 0),
            }
        } else {
            match platform::fs::remove_file(profile.data_dir.join(KIDS_FILE)) {
                Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
                    Err(format!("cannot turn kids mode off: {e}"))
                }
                _ => Ok(()),
            }
        }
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
        // Callers roll back their in-memory mutation on error.
        write_registry(&self.root, &self.profiles)
    }
}

fn write_registry(root: &Path, profiles: &[Profile]) -> Result<(), String> {
    let mut text = String::new();
    for p in profiles {
        text.push_str(&format!("{}\t{}\n", p.id, p.name));
    }
    // `platform::fs::rename` replaces an existing file on every platform, Windows too.
    write_atomic(&root.join(REGISTRY_FILE), text.as_bytes())
        .map_err(|e| format!("cannot save profile registry: {e}"))
}

/// Replace a damaged registry with Default and every player who has a folder, named by their
/// id. The damaged file is copied aside first, so it stays in place if the new one cannot be
/// written.
fn rebuild_registry(root: &Path) -> Result<Vec<Profile>, String> {
    let mut profiles = vec![Profile {
        id: "default".to_string(),
        name: "Default".to_string(),
        data_dir: root.to_path_buf(),
    }];
    let players = root.join("profiles");
    let scan = |e| format!("cannot list the profile folders: {e}");
    match platform::fs::read_dir(&players) {
        Ok(entries) => {
            for entry in entries {
                let entry = entry.map_err(scan)?;
                let data_dir = entry.path();
                let Ok(id) = entry.file_name().into_string() else {
                    continue;
                };
                if id != "default" && valid_id(&id) && platform::fs::is_dir(&data_dir) {
                    profiles.push(Profile {
                        name: id.chars().take(40).collect(),
                        id,
                        data_dir,
                    });
                }
            }
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => return Err(scan(e)),
    }
    profiles[1..].sort_by(|a, b| a.id.cmp(&b.id));

    let mut backup = root.join("profiles.tsv.corrupt");
    let mut suffix = 1;
    while platform::fs::exists(&backup) {
        backup = root.join(format!("profiles.tsv.corrupt.{suffix}"));
        suffix += 1;
    }
    platform::fs::copy(root.join(REGISTRY_FILE), &backup)
        .map_err(|e| format!("cannot back up corrupt profile registry: {e}"))?;
    write_registry(root, &profiles)?;
    log::warn!(
        "The profile registry was damaged and has been rebuilt; the old one is at {}",
        backup.display()
    );
    REPAIRED.store(true, Ordering::Relaxed);
    Ok(profiles)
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

pub(crate) fn validate_name(name: &str) -> Result<(), String> {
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
    fn corrupt_registry_is_backed_up_and_the_players_on_disk_return() {
        let dir = tempfile::tempdir().unwrap();
        let registry = dir.path().join(REGISTRY_FILE);
        std::fs::write(&registry, "not-a-valid-registry").unwrap();
        for folder in ["noa", "alice", "Not An Id", "default"] {
            std::fs::create_dir_all(dir.path().join("profiles").join(folder)).unwrap();
        }
        std::fs::write(dir.path().join("profiles/a-file"), "").unwrap();
        std::fs::write(dir.path().join(ACTIVE_FILE), "noa").unwrap();

        let store = ProfileStore::open(dir.path()).unwrap();

        assert!(take_repair_notice());
        assert_eq!(store.active().id, "noa");
        assert_eq!(
            std::fs::read_to_string(dir.path().join("profiles.tsv.corrupt")).unwrap(),
            "not-a-valid-registry"
        );
        assert_eq!(
            std::fs::read_to_string(&registry).unwrap(),
            "default\tDefault\nalice\talice\nnoa\tnoa\n"
        );
    }

    #[test]
    fn invalid_utf8_and_an_empty_registry_are_repaired() {
        for contents in [&b"default\t\xff\n"[..], b"", b"\n  \n"] {
            let dir = tempfile::tempdir().unwrap();
            std::fs::write(dir.path().join(REGISTRY_FILE), contents).unwrap();

            let store = ProfileStore::open(dir.path()).unwrap();

            assert_eq!(store.profiles().len(), 1);
            assert_eq!(
                std::fs::read(dir.path().join("profiles.tsv.corrupt")).unwrap(),
                contents
            );
        }
    }

    #[test]
    fn an_unreadable_registry_is_an_error_and_is_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        // A folder in its place: reading fails with something other than "not found".
        let registry = dir.path().join(REGISTRY_FILE);
        std::fs::create_dir(&registry).unwrap();

        assert!(ProfileStore::open(dir.path()).is_err());

        assert!(registry.is_dir());
        assert!(!dir.path().join("profiles.tsv.corrupt").exists());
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

    fn database_with_xp(dir: &Path, xp: u32) {
        let conn = rusqlite::Connection::open(dir.join(DATABASE_FILE)).unwrap();
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        crate::progress::store::ensure_schema(&conn).unwrap();
        crate::progress::store::add_xp_event(&conn, 1, "run", "song", xp, 1).unwrap();
    }

    #[test]
    fn players_are_listed_with_their_level_and_no_database_is_created() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let bare = store.create("Bare").unwrap().clone();
        let levelled = store.create("Levelled").unwrap().clone();
        rusqlite::Connection::open(bare.data_dir.join(DATABASE_FILE))
            .unwrap()
            .execute_batch("CREATE TABLE other (x)")
            .unwrap();
        database_with_xp(&levelled.data_dir, 250);
        store.select(&levelled.id).unwrap();

        let players = Players::read(dir.path());

        assert_eq!(players.active, levelled.id);
        let levels: Vec<_> = players
            .list
            .iter()
            .map(|p| (p.name.as_str(), p.level))
            .collect();
        // Default has no database, Bare has one without the progress tables.
        assert_eq!(
            levels,
            [("Default", None), ("Bare", None), ("Levelled", Some(3))]
        );
        assert!(!dir.path().join(DATABASE_FILE).exists());
        let tables: i64 = rusqlite::Connection::open(bare.data_dir.join(DATABASE_FILE))
            .unwrap()
            .query_row("SELECT COUNT(*) FROM sqlite_master", [], |r| r.get(0))
            .unwrap();
        assert_eq!(tables, 1, "reading must not migrate");
    }

    fn switch(id: &str) -> ProfileRequest {
        ProfileRequest::Switch(id.to_string())
    }

    fn new_player(name: &str) -> ProfileRequest {
        ProfileRequest::Create {
            name: name.to_string(),
            kids: false,
        }
    }

    fn new_child(name: &str) -> ProfileRequest {
        ProfileRequest::Create {
            name: name.to_string(),
            kids: true,
        }
    }

    fn selected(root: &Path) -> String {
        ProfileStore::open(root).unwrap().active().id.clone()
    }

    #[test]
    fn preparing_a_switch_opens_the_target_and_saves_the_choice() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let alice = store.create("Alice").unwrap().clone();

        let target = prepare(dir.path(), Some("default"), &switch(&alice.id)).unwrap();

        assert_eq!(
            target,
            Some(SwitchTarget {
                id: alice.id.clone(),
                data_dir: alice.data_dir.clone(),
            })
        );
        assert!(alice.data_dir.join(DATABASE_FILE).is_file());
        assert_eq!(selected(dir.path()), alice.id);
    }

    #[test]
    fn preparing_the_running_player_or_an_unknown_one_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        ProfileStore::open(dir.path()).unwrap();

        assert_eq!(
            prepare(dir.path(), Some("default"), &switch("default")),
            Ok(None)
        );
        assert!(prepare(dir.path(), Some("default"), &switch("nobody")).is_err());

        assert!(!dir.path().join(ACTIVE_FILE).exists());
        assert!(!dir.path().join(DATABASE_FILE).exists());
    }

    #[test]
    fn with_nobody_running_the_selected_player_is_prepared_too() {
        let dir = tempfile::tempdir().unwrap();
        ProfileStore::open(dir.path()).unwrap();

        let target = prepare(dir.path(), None, &switch("default")).unwrap();

        assert_eq!(target.map(|t| t.id), Some("default".to_string()));
        assert!(dir.path().join(DATABASE_FILE).is_file());
    }

    #[test]
    fn a_target_whose_database_cannot_open_is_not_selected() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let alice = store.create("Alice").unwrap().clone();
        std::fs::create_dir(alice.data_dir.join(DATABASE_FILE)).unwrap();

        assert!(prepare(dir.path(), Some("default"), &switch(&alice.id)).is_err());

        assert_eq!(selected(dir.path()), "default");
        // It existed before the request, so it stays.
        assert!(alice.data_dir.is_dir());
        assert_eq!(ProfileStore::open(dir.path()).unwrap().profiles().len(), 2);
    }

    #[test]
    fn a_target_with_a_damaged_library_is_selected_and_the_library_kept() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let alice = store.create("Alice").unwrap().clone();
        let garbage = b"not a database ".repeat(200);
        std::fs::write(alice.data_dir.join(DATABASE_FILE), &garbage).unwrap();

        prepare(dir.path(), Some("default"), &switch(&alice.id)).unwrap();

        assert_eq!(selected(dir.path()), alice.id);
        let kept = std::fs::read_dir(&alice.data_dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .find(|p| p.to_string_lossy().contains(".damaged-"))
            .unwrap();
        assert_eq!(std::fs::read(kept).unwrap(), garbage);
    }

    #[test]
    fn preparing_a_new_player_creates_and_selects_them() {
        let dir = tempfile::tempdir().unwrap();
        let request = new_player("Nova");

        let target = prepare(dir.path(), Some("default"), &request)
            .unwrap()
            .unwrap();

        assert_eq!(target.id, "nova");
        assert!(target.data_dir.join(DATABASE_FILE).is_file());
        assert!(!target.data_dir.join("settings.ron").exists());
        assert_eq!(selected(dir.path()), "nova");
    }

    #[test]
    fn a_failed_new_player_leaves_no_phantom() {
        let dir = tempfile::tempdir().unwrap();
        ProfileStore::open(dir.path()).unwrap();
        // The choice cannot be saved, after the player and their database were made.
        std::fs::create_dir(dir.path().join(ACTIVE_FILE)).unwrap();
        let request = new_player("Nova");

        assert!(prepare(dir.path(), Some("default"), &request).is_err());

        assert_eq!(ProfileStore::open(dir.path()).unwrap().profiles().len(), 1);
        assert!(!dir.path().join("profiles/nova").exists());
        let bad = new_player("  ");
        assert!(prepare(dir.path(), Some("default"), &bad).is_err());
    }

    #[test]
    fn kids_mode_round_trips_and_keeps_the_play_time() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let nova = store.create("Nova").unwrap().clone();
        assert_eq!(kids_minutes(&nova.data_dir), None);
        store.set_kids(&nova.id, false).unwrap();

        store.set_kids(&nova.id, true).unwrap();
        assert_eq!(kids_minutes(&nova.data_dir), Some(0));
        assert!(Players::read(dir.path()).list[1].kids);

        for minutes in [10, 20, 0] {
            save_kids_minutes(&nova.data_dir, minutes).unwrap();
            assert_eq!(kids_minutes(&nova.data_dir), Some(minutes));
        }
        save_kids_minutes(&nova.data_dir, 20).unwrap();
        store.set_kids(&nova.id, true).unwrap();
        assert_eq!(kids_minutes(&nova.data_dir), Some(20));

        store.set_kids(&nova.id, false).unwrap();
        assert_eq!(kids_minutes(&nova.data_dir), None);
        assert!(!Players::read(dir.path()).list[1].kids);
        assert!(store.set_kids("nobody", true).is_err());
    }

    #[test]
    fn unknown_or_unreadable_kids_text_means_no_limit() {
        let dir = tempfile::tempdir().unwrap();
        for text in ["", "15", "soon", "-1"] {
            std::fs::write(dir.path().join(KIDS_FILE), text).unwrap();
            assert_eq!(kids_minutes(dir.path()), Some(0), "{text:?}");
        }
        std::fs::remove_file(dir.path().join(KIDS_FILE)).unwrap();
        std::fs::create_dir(dir.path().join(KIDS_FILE)).unwrap();
        assert_eq!(kids_minutes(dir.path()), Some(0));
    }

    #[test]
    fn kids_marks_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(kids_marks(dir.path()), [Mark::NotYet; 6]);
        let mut marks = [Mark::NotYet; 6];
        marks[..3].copy_from_slice(&[Mark::Alone, Mark::Helped, Mark::Alone]);
        save_kids_marks(dir.path(), &marks).unwrap();
        let text = std::fs::read_to_string(dir.path().join(KIDS_MARKS_FILE)).unwrap();
        assert_eq!(text, "212000");
        assert_eq!(kids_marks(dir.path()), marks);
        assert!(save_kids_marks(&dir.path().join("gone"), &marks).is_err());
    }

    #[test]
    fn unknown_or_unreadable_marks_mean_none_yet() {
        let dir = tempfile::tempdir().unwrap();
        for text in ["", "22", "2222222", "22223x", "333333"] {
            std::fs::write(dir.path().join(KIDS_MARKS_FILE), text).unwrap();
            assert_eq!(kids_marks(dir.path()), [Mark::NotYet; 6], "{text:?}");
        }
        std::fs::remove_file(dir.path().join(KIDS_MARKS_FILE)).unwrap();
        std::fs::create_dir(dir.path().join(KIDS_MARKS_FILE)).unwrap();
        assert_eq!(kids_marks(dir.path()), [Mark::NotYet; 6]);
    }

    #[test]
    fn default_is_never_a_child() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        assert!(store.set_kids("default", true).is_err());
        assert!(store.set_kids("default", false).is_err());
        assert!(!dir.path().join(KIDS_FILE).exists());

        std::fs::write(dir.path().join(KIDS_FILE), "10").unwrap();
        assert!(!Players::read(dir.path()).list[0].kids);
    }

    #[test]
    fn preparing_a_new_child_marks_them() {
        let dir = tempfile::tempdir().unwrap();

        let target = prepare(dir.path(), Some("default"), &new_child("Nova"))
            .unwrap()
            .unwrap();

        assert_eq!(kids_minutes(&target.data_dir), Some(0));
        assert_eq!(selected(dir.path()), "nova");
    }

    #[test]
    fn a_failed_new_child_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        ProfileStore::open(dir.path()).unwrap();
        std::fs::create_dir(dir.path().join(ACTIVE_FILE)).unwrap();

        assert!(prepare(dir.path(), Some("default"), &new_child("Nova")).is_err());

        assert_eq!(ProfileStore::open(dir.path()).unwrap().profiles().len(), 1);
        assert!(!dir.path().join("profiles/nova").exists());
    }

    /// A second name for the file as it is now: a write in place changes what it shows.
    fn linked(path: &Path) -> PathBuf {
        let link = path.with_extension("before");
        std::fs::hard_link(path, &link).unwrap();
        link
    }

    #[test]
    fn the_small_files_are_replaced_not_rewritten() {
        let dir = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(dir.path()).unwrap();
        let nova = store.create("Nova").unwrap().clone();
        store.select("default").unwrap();
        save_kids_minutes(&nova.data_dir, 10).unwrap();
        save_kids_marks(&nova.data_dir, &[Mark::NotYet; 6]).unwrap();
        let files = [
            dir.path().join(REGISTRY_FILE),
            dir.path().join(ACTIVE_FILE),
            nova.data_dir.join(KIDS_FILE),
            nova.data_dir.join(KIDS_MARKS_FILE),
        ];
        let before: Vec<_> = files
            .iter()
            .map(|f| (linked(f), std::fs::read(f).unwrap()))
            .collect();

        store.rename(&nova.id, "Noa").unwrap();
        store.select(&nova.id).unwrap();
        save_kids_minutes(&nova.data_dir, 20).unwrap();
        save_kids_marks(&nova.data_dir, &[Mark::Alone; 6]).unwrap();

        for (file, (link, old)) in files.iter().zip(before) {
            assert_eq!(std::fs::read(&link).unwrap(), old, "{}", file.display());
            assert_ne!(std::fs::read(file).unwrap(), old, "{}", file.display());
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_small_file_that_cannot_be_read_is_not_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(KIDS_MARKS_FILE);
        std::os::unix::fs::symlink(&path, &path).unwrap();
        assert!(save_kids_marks(dir.path(), &[Mark::Alone; 6]).is_err());
        assert!(path.symlink_metadata().unwrap().file_type().is_symlink());
    }
}
