//! Kids games and courses on this computer: a grown-up's drafts, and the packs each child has
//! with their marks. Everything lives in `<player data folder>/kids-packs/`. A broken file is
//! skipped and logged, never stopping the others.

use crate::profiles::{ProfileStore, kids_minutes};
use crate::scene::kids::learn::Mark;
use community_proto::ids::validate_nickname;
use kids_pack::{MAX_BYTES, Pack, valid_id};
use rand_core::{OsRng, RngCore};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::{ErrorKind, Read as _, Write as _};
use std::path::{Path, PathBuf};

const DIR: &str = "kids-packs";
const DRAFTS: &str = "drafts";
const PACK_EXT: &str = ".ron";
const STATE_EXT: &str = ".state.ron";
/// Room for the marks of many stones that later updates removed.
const MAX_STATE_BYTES: usize = 256 * 1024;

/// Where a community pack came from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Origin {
    pub nick: String,
    pub id: String,
    pub version: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MarkAt {
    /// 0 not yet, 1 with help, 2 alone.
    pub mark: u8,
    /// When it was earned, in Unix seconds.
    pub at: u64,
}

impl MarkAt {
    pub fn mark(&self) -> Mark {
        match self.mark {
            0 => Mark::NotYet,
            1 => Mark::Helped,
            _ => Mark::Alone,
        }
    }
}

/// What this child did with a pack, and what a grown-up chose for it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct State {
    pub hidden: bool,
    pub origin: Option<Origin>,
    /// By stone id.
    pub marks: BTreeMap<u32, MarkAt>,
}

/// A pack a child has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Added {
    pub key: String,
    pub pack: Pack,
    pub state: State,
}

/// A child of this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Child {
    pub id: String,
    pub name: String,
    pub data_dir: PathBuf,
}

/// A new pack id: random, with no clock or name inside.
pub fn new_id() -> String {
    let mut bytes = [0u8; 16];
    OsRng.fill_bytes(&mut bytes);
    data_encoding::HEXLOWER.encode(&bytes)
}

/// The pack id inside a key, which is `<id>` or `<nick>@<id>`. Only a key that passes may
/// become part of a path. Lower case only, so that no two keys name the same file on a system
/// that ignores case; the `@` or the id's length keeps clear of names Windows reserves.
fn id_in_key(key: &str) -> Option<&str> {
    let id = match key.split_once('@') {
        Some((nick, id)) => {
            if validate_nickname(nick).ok()? != nick {
                return None;
            }
            id
        }
        None => key,
    };
    valid_id(id).then_some(id)
}

fn checked_key(key: &str) -> Result<&str, String> {
    id_in_key(key).ok_or_else(|| "not a pack key".to_string())
}

fn checked_id(id: &str) -> Result<&str, String> {
    match valid_id(id) {
        true => Ok(id),
        false => Err("not a pack id".to_string()),
    }
}

/// The key a pack is kept under. The nickname is lower-cased.
pub fn key_for(id: &str, origin: Option<&Origin>) -> Result<String, String> {
    checked_id(id)?;
    let Some(origin) = origin else {
        return Ok(id.to_string());
    };
    if origin.id != id {
        return Err("the pack is not the one that was asked for".into());
    }
    let nick = validate_nickname(&origin.nick).map_err(|_| "not a nickname".to_string())?;
    Ok(format!("{nick}@{id}"))
}

/// The packs folder of a player, or their drafts folder. `None` when it does not exist.
/// A link in its place is refused, so that nothing is written or removed somewhere else.
fn folder(data_dir: &Path, drafts: bool) -> Result<Option<PathBuf>, String> {
    let mut path = data_dir.to_path_buf();
    for name in [DIR, DRAFTS].iter().take(1 + usize::from(drafts)) {
        path.push(name);
        match platform::fs::symlink_metadata(&path) {
            Ok(meta) if meta.is_dir() => {}
            Ok(_) => return Err(format!("{} is not a folder", path.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(format!("cannot open {}: {e}", path.display())),
        }
    }
    Ok(Some(path))
}

fn create_folder(data_dir: &Path, drafts: bool) -> Result<PathBuf, String> {
    // Refuses a link before anything is created through it.
    if let Some(found) = folder(data_dir, drafts)? {
        return Ok(found);
    }
    let mut path = data_dir.join(DIR);
    if drafts {
        folder(data_dir, false)?;
        path.push(DRAFTS);
    }
    platform::fs::create_dir_all(&path)
        .map_err(|e| format!("cannot create {}: {e}", path.display()))?;
    Ok(path)
}

/// The text of a file, `None` when there is none. The outer error is one of reading, the inner
/// one a file that is not acceptable: not a plain file, too big or not text.
fn read_file(path: &Path, cap: usize) -> std::io::Result<Option<Result<String, String>>> {
    // A link is not followed, and a pipe would block.
    match platform::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_file() => {}
        Ok(_) => return Ok(Some(Err("not a plain file".into()))),
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    }
    let mut bytes = Vec::new();
    platform::fs::File::open(path)?
        .take(cap as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > cap {
        return Ok(Some(Err("the file is too big".into())));
    }
    Ok(Some(
        String::from_utf8(bytes).map_err(|_| "not a text file".into()),
    ))
}

/// Write to a temporary file, then rename it into place. A link at `path` is replaced, not
/// followed.
fn write_file(path: &Path, text: &str) -> Result<(), String> {
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("pack");
    let temp = path.with_file_name(format!(".{name}.{}.tmp", new_id()));
    let written = platform::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .and_then(|mut file| {
            file.write_all(text.as_bytes())?;
            file.sync_all()
        })
        .and_then(|()| platform::fs::rename(&temp, path));
    written.map_err(|e| {
        let _ = platform::fs::remove_file(&temp);
        format!("cannot save {}: {e}", path.display())
    })
}

fn remove_file(path: &Path) -> Result<(), String> {
    match platform::fs::remove_file(path) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(format!("cannot remove {}: {e}", path.display()))
        }
        _ => Ok(()),
    }
}

/// The names in a folder that end in `.ron`, without it.
fn ron_names(dir: &Path) -> Vec<String> {
    let entries = match platform::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) => {
            log::warn!("Could not list {}: {e}", dir.display());
            return Vec::new();
        }
    };
    entries
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .filter(|name| !name.ends_with(STATE_EXT))
        .filter_map(|name| name.strip_suffix(PACK_EXT).map(str::to_string))
        .collect()
}

/// Read a pack or draft file whose pack must have this id. `None` when there is no file.
fn read_pack(
    path: &Path,
    id: &str,
    parse: fn(&str) -> Result<Pack, String>,
) -> Result<Option<Pack>, String> {
    let text = match read_file(path, MAX_BYTES) {
        Ok(Some(text)) => text?,
        Ok(None) => return Ok(None),
        Err(e) => return Err(format!("cannot read the file: {e}")),
    };
    let pack = parse(&text)?;
    match pack.id == id {
        true => Ok(Some(pack)),
        false => Err("the id does not match the file name".into()),
    }
}

fn skipped<T>(path: &Path, read: Result<Option<T>, String>) -> Option<T> {
    read.unwrap_or_else(|e| {
        log::warn!("Skipping {}: {e}", path.display());
        None
    })
}

/// A grown-up's drafts, by title then id.
pub fn list_drafts(data_dir: &Path) -> Vec<Pack> {
    let dir = match folder(data_dir, true) {
        Ok(Some(dir)) => dir,
        Ok(None) => return Vec::new(),
        Err(e) => {
            log::warn!("Could not list the drafts: {e}");
            return Vec::new();
        }
    };
    let mut drafts: Vec<Pack> = ron_names(&dir)
        .into_iter()
        .filter(|id| valid_id(id))
        .filter_map(|id| {
            let path = dir.join(format!("{id}{PACK_EXT}"));
            skipped(&path, read_pack(&path, &id, kids_pack::parse_draft))
        })
        .collect();
    drafts.sort_by_cached_key(|p| (p.title.to_lowercase(), p.id.clone()));
    drafts
}

/// One draft, which may be unfinished.
pub fn load_draft(data_dir: &Path, id: &str) -> Result<Pack, String> {
    let name = format!("{}{PACK_EXT}", checked_id(id)?);
    let missing = || "there is no such draft".to_string();
    let path = folder(data_dir, true)?.ok_or_else(missing)?.join(name);
    read_pack(&path, id, kids_pack::parse_draft)?.ok_or_else(missing)
}

pub fn save_draft(data_dir: &Path, draft: &Pack) -> Result<(), String> {
    let text = kids_pack::draft_to_text(draft)?;
    // The id is valid, `draft_to_text` checked it.
    let dir = create_folder(data_dir, true)?;
    write_file(&dir.join(format!("{}{PACK_EXT}", draft.id)), &text)
}

pub fn delete_draft(data_dir: &Path, id: &str) -> Result<(), String> {
    let name = format!("{}{PACK_EXT}", checked_id(id)?);
    forget_shared(data_dir, id)?;
    match folder(data_dir, true)? {
        Some(dir) => remove_file(&dir.join(name)),
        None => Ok(()),
    }
}

/// The note beside a draft that was shared: its text is the nickname it was shared under.
fn shared_name(id: &str) -> Result<String, String> {
    Ok(format!("{}.shared", checked_id(id)?))
}

/// Remember that the draft was shared as `nick`, so that sharing it again says it is an update.
pub fn mark_shared(data_dir: &Path, id: &str, nick: &str) -> Result<(), String> {
    let name = shared_name(id)?;
    write_file(&create_folder(data_dir, true)?.join(name), nick)
}

/// The nickname this draft was last shared under from this computer.
pub fn shared_as(data_dir: &Path, id: &str) -> Option<String> {
    let path = folder(data_dir, true).ok()??.join(shared_name(id).ok()?);
    let nick = read_file(&path, 64).ok()??.ok()?;
    (!nick.is_empty()).then_some(nick)
}

/// The shared pack was deleted from the community.
pub fn forget_shared(data_dir: &Path, id: &str) -> Result<(), String> {
    let name = shared_name(id)?;
    match folder(data_dir, true)? {
        Some(dir) => remove_file(&dir.join(name)),
        None => Ok(()),
    }
}

/// The state beside a pack. A missing or broken file gives a fresh one; only a failure to read
/// is an error, so that marks which are there are never written over.
fn load_state(dir: &Path, key: &str) -> Result<State, String> {
    let path = dir.join(format!("{key}{STATE_EXT}"));
    let text = read_file(&path, MAX_STATE_BYTES)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let state = match text {
        None => return Ok(State::default()),
        Some(text) => text.and_then(|text| ron::from_str(&text).map_err(|e| e.to_string())),
    };
    Ok(state.unwrap_or_else(|e| {
        log::warn!("Ignoring {}: {e}", path.display());
        State::default()
    }))
}

fn save_state(dir: &Path, key: &str, state: &State) -> Result<(), String> {
    let text = ron::to_string(state).map_err(|e| format!("cannot write the pack state: {e}"))?;
    write_file(&dir.join(format!("{key}{STATE_EXT}")), &text)
}

/// The pack kept under this key, when the child has it and it can be read.
fn child_pack(dir: &Path, key: &str) -> Option<Pack> {
    let id = id_in_key(key)?;
    let path = dir.join(format!("{key}{PACK_EXT}"));
    skipped(&path, read_pack(&path, id, kids_pack::parse))
}

/// The folder of a child who has this pack.
fn folder_with(child_dir: &Path, key: &str) -> Result<PathBuf, String> {
    checked_key(key)?;
    folder(child_dir, false)?
        .filter(|dir| child_pack(dir, key).is_some())
        .ok_or_else(|| "the child does not have this pack".to_string())
}

/// Give a child a finished pack, or update the one they have: marks and whether it is hidden
/// are kept. Returns its key.
pub fn give(child_dir: &Path, pack: &Pack, origin: Option<Origin>) -> Result<String, String> {
    let text = kids_pack::to_text(pack)?;
    let key = key_for(&pack.id, origin.as_ref())?;
    let dir = create_folder(child_dir, false)?;
    let mut state = load_state(&dir, &key)?;
    state.origin = origin.map(|o| Origin {
        nick: o.nick.to_ascii_lowercase(),
        ..o
    });
    // The pack first: a state that names a version the pack is not would hide the update.
    write_file(&dir.join(format!("{key}{PACK_EXT}")), &text)?;
    save_state(&dir, &key, &state)?;
    Ok(key)
}

/// The key under which a child has a pack of the maker's own: their community copy
/// `<nick>@<id>` first, else `<id>`. `maker` is the nickname of this computer's account;
/// another author's pack with the same id is not the maker's, and without an account no
/// community copy is.
fn own_key(dir: &Path, id: &str, maker: Option<&str>) -> Option<String> {
    let community = maker
        .and_then(|nick| validate_nickname(nick).ok())
        .map(|nick| format!("{nick}@{id}"));
    community
        .into_iter()
        .chain([id.to_string()])
        .find(|key| child_pack(dir, key).is_some())
}

/// [`give`] by the maker. A child who has their community copy gets the pack written over
/// it, with its origin and marks left as they are.
pub fn give_own(child_dir: &Path, pack: &Pack, maker: Option<&str>) -> Result<String, String> {
    let community = folder(child_dir, false)?.and_then(|dir| {
        let key = own_key(&dir, &pack.id, maker).filter(|key| key.contains('@'))?;
        Some((dir, key))
    });
    let Some((dir, key)) = community else {
        return give(child_dir, pack, None);
    };
    let text = kids_pack::to_text(pack)?;
    write_file(&dir.join(format!("{key}{PACK_EXT}")), &text)?;
    Ok(key)
}

/// The packs a child has, hidden ones too, by title then key.
pub fn added(child_dir: &Path) -> Vec<Added> {
    let dir = match folder(child_dir, false) {
        Ok(Some(dir)) => dir,
        Ok(None) => return Vec::new(),
        Err(e) => {
            log::warn!("Could not list the added packs: {e}");
            return Vec::new();
        }
    };
    let mut added: Vec<Added> = ron_names(&dir)
        .into_iter()
        .filter_map(|key| {
            let pack = child_pack(&dir, &key)?;
            let state = load_state(&dir, &key).unwrap_or_else(|e| {
                log::warn!("{e}");
                State::default()
            });
            Some(Added { key, pack, state })
        })
        .collect();
    added.sort_by_cached_key(|a| (a.pack.title.to_lowercase(), a.key.clone()));
    added
}

pub fn set_hidden(child_dir: &Path, key: &str, hidden: bool) -> Result<(), String> {
    let dir = folder_with(child_dir, key)?;
    let mut state = load_state(&dir, key)?;
    state.hidden = hidden;
    save_state(&dir, key, &state)
}

/// Take a pack and its marks away from a child. Works on a broken one too.
pub fn remove(child_dir: &Path, key: &str) -> Result<(), String> {
    checked_key(key)?;
    let Some(dir) = folder(child_dir, false)? else {
        return Ok(());
    };
    remove_file(&dir.join(format!("{key}{PACK_EXT}")))?;
    remove_file(&dir.join(format!("{key}{STATE_EXT}")))
}

/// Keep a mark earned on a stone at `now`, in Unix seconds. A mark never goes down, and
/// keeps its date until it goes up.
pub fn save_mark(
    child_dir: &Path,
    key: &str,
    stone_id: u32,
    mark: Mark,
    now: u64,
) -> Result<(), String> {
    let dir = folder_with(child_dir, key)?;
    let mut state = load_state(&dir, key)?;
    let known = state
        .marks
        .get(&stone_id)
        .map_or(Mark::NotYet, MarkAt::mark);
    if mark <= known {
        return Ok(());
    }
    let mark = match mark {
        Mark::NotYet => 0,
        Mark::Helped => 1,
        Mark::Alone => 2,
    };
    state.marks.insert(stone_id, MarkAt { mark, at: now });
    save_state(&dir, key, &state)
}

/// The children of this computer, in the order of the player list.
pub fn children(root: &Path) -> Vec<Child> {
    let store = match ProfileStore::open(root) {
        Ok(store) => store,
        Err(e) => {
            log::warn!("Could not read the local profiles: {e}");
            return Vec::new();
        }
    };
    store
        .profiles()
        .iter()
        .filter(|p| p.id != "default" && kids_minutes(&p.data_dir).is_some())
        .map(|p| Child {
            id: p.id.clone(),
            name: p.name.clone(),
            data_dir: p.data_dir.clone(),
        })
        .collect()
}

/// The ids of the children who have this pack of the maker's own (see [`give_own`]).
pub fn who_has(root: &Path, id: &str, maker: Option<&str>) -> Vec<String> {
    children(root)
        .into_iter()
        .filter(|child| {
            matches!(folder(&child.data_dir, false), Ok(Some(dir)) if own_key(&dir, id, maker).is_some())
        })
        .map(|child| child.id)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use kids_pack::{Activity, FORMAT, PackKind, Picture, Stone};

    fn pack(id: &str, title: &str) -> Pack {
        Pack {
            format: FORMAT,
            id: id.into(),
            kind: PackKind::Course,
            title: title.into(),
            age: 4,
            picture: Picture::Boat,
            stones: vec![Stone {
                id: 1,
                activity: Activity::Light,
                notes: vec![0, 1],
            }],
        }
    }

    fn origin(nick: &str, id: &str, version: u32) -> Origin {
        Origin {
            nick: nick.into(),
            id: id.into(),
            version,
        }
    }

    fn marks(dir: &Path, key: &str) -> Vec<(u32, u8, u64)> {
        let added = added(dir).into_iter().find(|a| a.key == key).unwrap();
        added
            .state
            .marks
            .iter()
            .map(|(&id, m)| (id, m.mark, m.at))
            .collect()
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn new_ids_are_valid_and_differ() {
        let (a, b) = (new_id(), new_id());
        assert!(valid_id(&a) && valid_id(&b));
        assert_ne!(a, b);
    }

    #[test]
    fn drafts_round_trip_unfinished_and_are_deleted() {
        let dir = tempfile::tempdir().unwrap();
        assert!(list_drafts(dir.path()).is_empty());
        assert!(load_draft(dir.path(), "draft-000").is_err());
        assert_eq!(delete_draft(dir.path(), "draft-000"), Ok(()));

        let mut unfinished = pack("draft-bbb", "");
        unfinished.stones[0].notes.clear();
        let other = pack("draft-aaa", "Frere Jacques");
        save_draft(dir.path(), &unfinished).unwrap();
        save_draft(dir.path(), &other).unwrap();

        assert_eq!(load_draft(dir.path(), "draft-bbb"), Ok(unfinished.clone()));
        assert_eq!(list_drafts(dir.path()), [unfinished, other.clone()]);
        delete_draft(dir.path(), "draft-bbb").unwrap();
        assert_eq!(list_drafts(dir.path()), [other]);
        assert_eq!(
            files(&dir.path().join("kids-packs/drafts")),
            ["draft-aaa.ron"]
        );
        // Drafts are nobody's added packs.
        assert!(added(dir.path()).is_empty());
    }

    #[test]
    fn broken_drafts_are_skipped() {
        let dir = tempfile::tempdir().unwrap();
        let good = pack("draft-aaa", "Good");
        save_draft(dir.path(), &good).unwrap();
        let drafts = dir.path().join("kids-packs/drafts");
        std::fs::write(drafts.join("garbage-1.ron"), "((((").unwrap();
        std::fs::write(drafts.join("too-big-1.ron"), " ".repeat(MAX_BYTES + 1)).unwrap();
        std::fs::write(drafts.join("binary-12.ron"), [0xff, 0xfe]).unwrap();
        std::fs::create_dir(drafts.join("folder-12.ron")).unwrap();
        let text = kids_pack::to_text(&good).unwrap();
        std::fs::write(drafts.join("wrong-name.ron"), text).unwrap();

        assert_eq!(list_drafts(dir.path()), [good]);
        for id in [
            "garbage-1",
            "too-big-1",
            "binary-12",
            "folder-12",
            "wrong-name",
        ] {
            assert!(load_draft(dir.path(), id).is_err(), "{id}");
        }
    }

    #[test]
    fn a_given_pack_is_listed_by_title_then_key() {
        let dir = tempfile::tempdir().unwrap();
        assert!(added(dir.path()).is_empty());
        let b = pack("bbbbbbbb", "boat");
        let a = pack("aaaaaaaa", "Star");
        assert_eq!(give(dir.path(), &a, None).unwrap(), "aaaaaaaa");
        assert_eq!(give(dir.path(), &b, None).unwrap(), "bbbbbbbb");
        let from = Some(origin("Lina", "bbbbbbbb", 3));
        assert_eq!(give(dir.path(), &b, from).unwrap(), "lina@bbbbbbbb");

        let list = added(dir.path());
        let keys: Vec<_> = list.iter().map(|a| a.key.as_str()).collect();
        assert_eq!(keys, ["bbbbbbbb", "lina@bbbbbbbb", "aaaaaaaa"]);
        assert_eq!(list[0].pack, b);
        assert_eq!(list[0].state, State::default());
        assert_eq!(list[1].state.origin, Some(origin("lina", "bbbbbbbb", 3)));
    }

    #[test]
    fn hostile_packs_origins_and_keys_write_nothing() {
        let outer = tempfile::tempdir().unwrap();
        let dir = outer.path().join("child");
        std::fs::create_dir(&dir).unwrap();
        let good = pack("aaaaaaaa", "Good");

        assert!(give(&dir, &pack("../../aaaaa", "Good"), None).is_err());
        assert!(give(&dir, &pack("aaaaaaaa", ""), None).is_err());
        for nick in [
            "", "ab", "../x", "a/b", "a\\b", "a.b", "a@b", "con:", "a b c",
        ] {
            let from = Some(origin(nick, "aaaaaaaa", 1));
            assert!(give(&dir, &good, from).is_err(), "{nick}");
        }
        // Not the pack that was asked for.
        assert!(give(&dir, &good, Some(origin("lina", "bbbbbbbb", 1))).is_err());
        for key in [
            "",
            "..",
            "con",
            "../aaaaaaaa",
            "AAAAAAAA",
            "Lina@aaaaaaaa",
            "lina@../aaaaa",
            "../@aaaaaaaa",
            "a@b@aaaaaaaa",
            "aaaaaaaa.state",
        ] {
            assert!(remove(&dir, key).is_err(), "{key}");
            assert!(set_hidden(&dir, key, true).is_err(), "{key}");
            assert!(save_mark(&dir, key, 1, Mark::Alone, 1).is_err(), "{key}");
        }
        assert!(save_draft(&dir, &pack("../../aaaaa", "x")).is_err());
        assert!(delete_draft(&dir, "../../aaaaa").is_err());
        assert!(files(&dir).is_empty());
        assert_eq!(files(outer.path()), ["child"]);
    }

    #[test]
    fn windows_device_nicknames_are_safe_keys() {
        let dir = tempfile::tempdir().unwrap();
        for nick in ["con", "nul", "com1", "lpt9"] {
            let from = Some(origin(nick, "aaaaaaaa", 1));
            let key = give(dir.path(), &pack("aaaaaaaa", "x"), from).unwrap();
            // Reserved names count up to the first dot, which includes the id here.
            assert_eq!(key, format!("{nick}@aaaaaaaa"));
        }
        assert_eq!(added(dir.path()).len(), 4);
    }

    #[test]
    fn broken_packs_are_skipped_and_can_be_removed() {
        let dir = tempfile::tempdir().unwrap();
        let key = give(dir.path(), &pack("aaaaaaaa", "Good"), None).unwrap();
        let packs = dir.path().join("kids-packs");
        let good = std::fs::read_to_string(packs.join("aaaaaaaa.ron")).unwrap();
        std::fs::write(packs.join("garbage-1.ron"), "not ron").unwrap();
        std::fs::write(packs.join("too-big-1.ron"), " ".repeat(MAX_BYTES + 1)).unwrap();
        std::fs::write(packs.join("other-name.ron"), &good).unwrap();
        std::fs::write(packs.join("Upper-Case.ron"), &good).unwrap();
        std::fs::write(packs.join("notes.txt"), "").unwrap();
        std::fs::create_dir(packs.join("folder-12.ron")).unwrap();

        let keys: Vec<_> = added(dir.path()).into_iter().map(|a| a.key).collect();
        assert_eq!(keys, [key]);
        assert!(save_mark(dir.path(), "garbage-1", 1, Mark::Alone, 1).is_err());
        remove(dir.path(), "garbage-1").unwrap();
        assert!(!packs.join("garbage-1.ron").exists());
    }

    #[test]
    fn marks_never_go_down_and_keep_their_date() {
        let dir = tempfile::tempdir().unwrap();
        let key = give(dir.path(), &pack("aaaaaaaa", "x"), None).unwrap();

        save_mark(dir.path(), &key, 1, Mark::NotYet, 5).unwrap();
        assert!(marks(dir.path(), &key).is_empty());
        save_mark(dir.path(), &key, 1, Mark::Helped, 10).unwrap();
        save_mark(dir.path(), &key, 1, Mark::Helped, 20).unwrap();
        assert_eq!(marks(dir.path(), &key), [(1, 1, 10)]);
        save_mark(dir.path(), &key, 1, Mark::Alone, 30).unwrap();
        save_mark(dir.path(), &key, 1, Mark::Helped, 40).unwrap();
        save_mark(dir.path(), &key, 1, Mark::NotYet, 50).unwrap();
        assert_eq!(marks(dir.path(), &key), [(1, 2, 30)]);
    }

    #[test]
    fn a_broken_state_hides_nothing_else_and_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let key = give(dir.path(), &pack("aaaaaaaa", "x"), None).unwrap();
        let state = dir.path().join("kids-packs/aaaaaaaa.state.ron");
        std::fs::write(&state, "broken(").unwrap();

        assert_eq!(added(dir.path())[0].state, State::default());
        save_mark(dir.path(), &key, 1, Mark::Alone, 7).unwrap();
        assert_eq!(marks(dir.path(), &key), [(1, 2, 7)]);
    }

    #[test]
    fn giving_again_keeps_the_state() {
        let dir = tempfile::tempdir().unwrap();
        let from = |v| Some(origin("lina", "aaaaaaaa", v));
        let key = give(dir.path(), &pack("aaaaaaaa", "Old"), from(1)).unwrap();
        save_mark(dir.path(), &key, 1, Mark::Alone, 9).unwrap();
        set_hidden(dir.path(), &key, true).unwrap();

        let mut new = pack("aaaaaaaa", "New");
        new.stones[0].id = 2;
        assert_eq!(give(dir.path(), &new, from(2)).unwrap(), key);

        let list = added(dir.path());
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].pack, new);
        assert!(list[0].state.hidden);
        assert_eq!(list[0].state.origin, from(2));
        // The stone is gone, its mark stays.
        assert_eq!(marks(dir.path(), &key), [(1, 2, 9)]);
    }

    #[test]
    fn hidden_and_removed() {
        let dir = tempfile::tempdir().unwrap();
        let key = give(dir.path(), &pack("aaaaaaaa", "x"), None).unwrap();
        set_hidden(dir.path(), &key, true).unwrap();
        assert!(added(dir.path())[0].state.hidden);
        set_hidden(dir.path(), &key, false).unwrap();
        assert!(!added(dir.path())[0].state.hidden);
        save_mark(dir.path(), &key, 1, Mark::Alone, 1).unwrap();

        remove(dir.path(), &key).unwrap();

        assert!(added(dir.path()).is_empty());
        assert!(files(&dir.path().join("kids-packs")).is_empty());
        assert_eq!(remove(dir.path(), &key), Ok(()));
        assert!(set_hidden(dir.path(), &key, true).is_err());
        assert!(save_mark(dir.path(), &key, 1, Mark::Alone, 1).is_err());
        // A pack added again starts fresh.
        give(dir.path(), &pack("aaaaaaaa", "x"), None).unwrap();
        assert!(marks(dir.path(), &key).is_empty());
    }

    #[test]
    fn two_children_are_independent() {
        let root = tempfile::tempdir().unwrap();
        let mut store = ProfileStore::open(root.path()).unwrap();
        let mut create = |name: &str| store.create(name).unwrap().id.clone();
        let (nova, pim) = (create("Nova"), create("Pim"));
        create("Grown");
        store.set_kids(&nova, true).unwrap();
        store.set_kids(&pim, true).unwrap();

        let kids = children(root.path());
        let names: Vec<_> = kids.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["Nova", "Pim"]);
        let (a, b) = (&kids[0].data_dir, &kids[1].data_dir);
        let shared = pack("aaaaaaaa", "x");
        let key = give(a, &shared, None).unwrap();
        assert_eq!(
            who_has(root.path(), &key, None),
            std::slice::from_ref(&nova)
        );
        give(b, &shared, None).unwrap();
        assert_eq!(who_has(root.path(), &key, None), [nova, pim.clone()]);

        save_mark(a, &key, 1, Mark::Alone, 3).unwrap();
        set_hidden(a, &key, true).unwrap();
        assert!(marks(b, &key).is_empty());
        assert!(!added(b)[0].state.hidden);
        remove(a, &key).unwrap();
        assert_eq!(who_has(root.path(), &key, None), [pim]);
        assert!(who_has(root.path(), "../etc", None).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn links_are_not_followed_out_of_the_folder() {
        use std::os::unix::fs::symlink;
        let outside = tempfile::tempdir().unwrap();
        let target = outside.path().join("target");
        std::fs::write(&target, "untouched").unwrap();
        let dir = tempfile::tempdir().unwrap();
        let good = pack("aaaaaaaa", "x");
        let key = give(dir.path(), &good, None).unwrap();
        let packs = dir.path().join("kids-packs");

        // Links in place of the files are replaced, not written through.
        for name in ["aaaaaaaa.ron", "aaaaaaaa.state.ron"] {
            std::fs::remove_file(packs.join(name)).unwrap();
            symlink(&target, packs.join(name)).unwrap();
        }
        assert!(added(dir.path()).is_empty());
        give(dir.path(), &good, None).unwrap();
        save_mark(dir.path(), &key, 1, Mark::Alone, 1).unwrap();
        remove(dir.path(), &key).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "untouched");

        // A link in place of a folder is refused.
        let other = tempfile::tempdir().unwrap();
        symlink(outside.path(), other.path().join("kids-packs")).unwrap();
        assert!(give(other.path(), &good, None).is_err());
        assert!(save_draft(other.path(), &good).is_err());
        assert!(remove(other.path(), &key).is_err());
        symlink(outside.path(), packs.join("drafts")).unwrap();
        assert!(save_draft(dir.path(), &good).is_err());
        assert!(delete_draft(dir.path(), "aaaaaaaa").is_err());
        assert!(list_drafts(dir.path()).is_empty());
        assert_eq!(files(outside.path()), ["target"]);
    }

    #[test]
    fn a_shared_draft_is_remembered_until_it_is_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let id = new_id();
        assert_eq!(shared_as(dir.path(), &id), None);
        mark_shared(dir.path(), &id, "noteowl").unwrap();
        assert_eq!(shared_as(dir.path(), &id).as_deref(), Some("noteowl"));
        assert!(list_drafts(dir.path()).is_empty());
        forget_shared(dir.path(), &id).unwrap();
        assert_eq!(shared_as(dir.path(), &id), None);
        mark_shared(dir.path(), &id, "noteowl").unwrap();
        delete_draft(dir.path(), &id).unwrap();
        assert_eq!(shared_as(dir.path(), &id), None);
        assert!(mark_shared(dir.path(), "../x", "noteowl").is_err());
    }
}
