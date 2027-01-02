//! Community kids packs: fetching one, giving it to children, and which children have it.
//! The version a child has lives beside their pack (`kids_packs`), not in `community_items`.

use super::client::{Client, ClientError, ClientResult};
use crate::kids_packs::{self, Child, Origin};
use community_proto::api::ItemKind;
use community_proto::ids::validate_nickname;
use kids_pack::{MAX_BYTES, Pack, valid_id};
use std::path::{Path, PathBuf};

/// `<nick>/<id>`, both parts as the server writes them. Anything else never reaches an address
/// or a path.
fn split_id(server_id: &str) -> Option<(&str, &str)> {
    let (nick, id) = server_id.split_once('/')?;
    (validate_nickname(nick).ok()? == nick && valid_id(id)).then_some((nick, id))
}

/// The pack at `<nick>/<id>`: parsed, checked, and the one that was asked for.
pub async fn fetch(client: &Client, server_id: &str) -> ClientResult<Pack> {
    let bad = |m: &str| ClientError::BadResponse(m.to_string());
    let (_, id) = split_id(server_id).ok_or_else(|| bad("bad pack id"))?;
    let bytes = client.download(ItemKind::KidsPack, server_id).await?;
    read(&bytes, id).map_err(ClientError::BadResponse)
}

/// What the server sent is untrusted.
fn read(bytes: &[u8], id: &str) -> Result<Pack, String> {
    if bytes.len() > MAX_BYTES {
        return Err("the file is too big".into());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| "not a text file".to_string())?;
    let pack = kids_pack::parse(text)?;
    match pack.id == id {
        true => Ok(pack),
        false => Err("the server sent a different file than asked for".into()),
    }
}

/// Give the pack at `<nick>/<id>`, in this version, to these children (their data folders).
/// A child who has it keeps their marks.
pub fn add(
    child_dirs: &[PathBuf],
    server_id: &str,
    version: u32,
    pack: &Pack,
) -> Result<(), String> {
    let (nick, id) = split_id(server_id).ok_or("bad pack id")?;
    let origin = Origin {
        nick: nick.to_string(),
        id: id.to_string(),
        version,
    };
    for dir in child_dirs {
        kids_packs::give(dir, pack, Some(origin.clone()))?;
    }
    Ok(())
}

/// Who on this computer has a community pack.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Installed {
    /// Child ids, in the order of the player list; never empty.
    pub children: Vec<String>,
    /// The oldest version any of them has; an item of a higher version is an update.
    pub lowest_version: u32,
}

/// The children who have the pack `<nick>/<id>`, `None` when none has it. A child given it
/// by its maker on this computer (kept under `<id>`; ids are random) has it too, and is never
/// behind: the editor is where that copy is updated. `root` is the profiles' root. Reads
/// files: call it on events, not while drawing.
pub fn installed(root: &Path, server_id: &str) -> Option<Installed> {
    let (nick, id) = split_id(server_id)?;
    let key = format!("{nick}@{id}");
    let mut found: Option<Installed> = None;
    for child in kids_packs::children(root) {
        let added = kids_packs::added(&child.data_dir);
        let version = match added.iter().find(|a| a.key == key) {
            // A lost state reads as version 0, so that an update repairs it.
            Some(pack) => pack.state.origin.as_ref().map_or(0, |o| o.version),
            None if added.iter().any(|a| a.key == id) => u32::MAX,
            None => continue,
        };
        let entry = found.get_or_insert_with(|| Installed {
            children: Vec::new(),
            lowest_version: version,
        });
        entry.children.push(child.id);
        entry.lowest_version = entry.lowest_version.min(version);
    }
    found
}

/// The children who have the community copy of `<nick>/<id>`: those [`update`] reaches. A
/// copy given by its maker is not one, or it would get a second copy.
pub fn community_copies(root: &Path, server_id: &str) -> Vec<Child> {
    let Some((nick, id)) = split_id(server_id) else {
        return Vec::new();
    };
    let key = format!("{nick}@{id}");
    kids_packs::children(root)
        .into_iter()
        .filter(|c| kids_packs::added(&c.data_dir).iter().any(|a| a.key == key))
        .collect()
}

/// Replace the pack for every child who has it, keeping their marks. Returns how many.
pub fn update(root: &Path, server_id: &str, version: u32, pack: &Pack) -> Result<usize, String> {
    split_id(server_id).ok_or("bad pack id")?;
    let dirs: Vec<PathBuf> = community_copies(root, server_id)
        .into_iter()
        .map(|c| c.data_dir)
        .collect();
    add(&dirs, server_id, version, pack)?;
    Ok(dirs.len())
}
