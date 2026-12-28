//! "Add": a community game or course before it is given to children. Its stones play on a
//! tap; the grown-up picks the children. The drawing is in `kids_view.rs`.

use std::path::{Path, PathBuf};

use community_proto::api::{ApiErrorCode, ItemSummary};
use kids_pack::Pack;

use super::kids_list::KidsStatus;
use crate::community::client::ClientError;
use crate::community::kids;
use crate::kids_packs;
use crate::scene::kids::{Out, white_note};
use crate::ui::child_chooser::ChildChooser;

/// From one note of a stone to the next.
const NOTE_SECS: f64 = 0.42;

/// The notes of the stone that was tapped, one after the other.
#[derive(Debug, Default)]
pub struct Tune {
    /// The stone being played.
    pub stone: Option<usize>,
    left: std::collections::VecDeque<u8>,
    sounding: Option<u8>,
    wait: f64,
}

impl Tune {
    /// Start a stone's notes, letting go of what sounds.
    pub fn start(&mut self, stone: usize, notes: &[u8]) -> Vec<Out> {
        let mut out = self.stop();
        self.left = notes.iter().map(|&n| white_note(n)).collect();
        self.stone = Some(stone);
        out.extend(self.step());
        out
    }

    fn step(&mut self) -> Vec<Out> {
        let mut out: Vec<Out> = self.sounding.take().map(Out::Off).into_iter().collect();
        match self.left.pop_front() {
            Some(note) => {
                out.push(Out::On(note));
                self.sounding = Some(note);
                self.wait = NOTE_SECS;
            }
            None => self.stone = None,
        }
        out
    }

    pub fn tick(&mut self, secs: f64) -> Vec<Out> {
        if self.stone.is_none() {
            return Vec::new();
        }
        self.wait -= secs;
        if self.wait > 0.0 {
            return Vec::new();
        }
        self.step()
    }

    /// Let go of what sounds and forget the rest.
    pub fn stop(&mut self) -> Vec<Out> {
        self.left.clear();
        self.stone = None;
        self.sounding.take().map(Out::Off).into_iter().collect()
    }
}

pub enum AddState {
    Loading,
    Failed {
        message: &'static str,
        /// Asking again may work.
        retry: bool,
    },
    Ready(Box<Pack>),
}

/// What was clicked in the dialog.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddAct {
    Add,
    Report,
    Cancel,
    Retry,
    Stone(usize),
}

pub struct AddDialog {
    pub item: ItemSummary,
    pub state: AddState,
    pub chooser: ChildChooser,
    pub tune: Tune,
    /// The uploader is this player: nothing to report.
    pub own: bool,
    status: KidsStatus,
    /// The ids of the children an update reaches.
    copies: Vec<String>,
    /// The children's data folders, by id.
    dirs: Vec<(String, PathBuf)>,
    root: PathBuf,
}

/// "Nova", "Nova and Pim", "3 children".
fn named(names: &[&str]) -> String {
    match names {
        [one] => (*one).to_string(),
        [one, two] => format!("{one} and {two}"),
        more => format!("{} children", more.len()),
    }
}

/// Why the pack could not be had, in plain words.
fn failure(error: &ClientError) -> (&'static str, bool) {
    match error {
        ClientError::Unreachable => ("Can't reach the server. Check your connection.", true),
        ClientError::Api(e) if e.code == ApiErrorCode::NotFound => (
            "This one is no longer shared. It may have been removed.",
            false,
        ),
        ClientError::Api(e) if e.code == ApiErrorCode::RateLimited => {
            ("Too many requests. Try again in a minute.", true)
        }
        ClientError::Api(_) => ("The server had a problem. Try again later.", true),
        ClientError::BadResponse(e) => {
            log::warn!("A community pack was refused: {e}");
            (
                "This file can't be used. It may be damaged, or made with a newer version of \
                 the app.",
                false,
            )
        }
    }
}

impl AddDialog {
    /// Reads the children and what they have: on a click, not while drawing. `root` is the
    /// profiles'.
    pub fn new(item: ItemSummary, root: &Path, own: bool) -> Self {
        let mut dialog = Self {
            item,
            state: AddState::Loading,
            chooser: ChildChooser::default(),
            tune: Tune::default(),
            own,
            status: KidsStatus::Add,
            copies: Vec::new(),
            dirs: Vec::new(),
            root: root.to_path_buf(),
        };
        dialog.read_children();
        dialog
    }

    fn read_children(&mut self) {
        let installed = kids::installed(&self.root, &self.item.id);
        self.status = match &installed {
            None => KidsStatus::Add,
            Some(i) if i.lowest_version < self.item.version => KidsStatus::Update,
            Some(_) => KidsStatus::Added,
        };
        self.copies = kids::community_copies(&self.root, &self.item.id)
            .into_iter()
            .map(|c| c.id)
            .collect();
        let have = installed.map(|i| i.children).unwrap_or_default();
        let children = kids_packs::children(&self.root);
        self.chooser = ChildChooser::from_parts(
            children.iter().map(|c| (c.id.as_str(), c.name.as_str())),
            &have,
        );
        self.dirs = children.into_iter().map(|c| (c.id, c.data_dir)).collect();
    }

    /// The file arrived, or did not. An answer for another pack, or a second one, is dropped.
    pub fn answer(&mut self, id: &str, result: Result<Box<Pack>, &ClientError>) {
        if id != self.item.id || !matches!(self.state, AddState::Loading) {
            return;
        }
        self.state = match result {
            Ok(pack) => AddState::Ready(pack),
            Err(error) => {
                let (message, retry) = failure(error);
                AddState::Failed { message, retry }
            }
        };
    }

    /// The picked children who do not have it yet.
    fn new_children(&self) -> Vec<&str> {
        self.chooser
            .children()
            .iter()
            .filter(|c| !c.has_it && self.chooser.is_picked(&c.id))
            .map(|c| c.id.as_str())
            .collect()
    }

    /// The main button's words, and whether it does anything.
    pub fn primary(&self) -> (String, bool) {
        let children = self.chooser.children();
        if self.status == KidsStatus::Update {
            let names: Vec<&str> = children
                .iter()
                // The ones updated, and the picked ones who get it now.
                .filter(|c| {
                    self.copies.contains(&c.id) || (!c.has_it && self.chooser.is_picked(&c.id))
                })
                .map(|c| c.name.as_str())
                .collect();
            return (format!("Update for {}", named(&names)), true);
        }
        if children.is_empty() {
            return ("Add".to_string(), false);
        }
        let new = self.new_children();
        if new.is_empty() {
            let all = children.iter().all(|c| c.has_it);
            let label = if all { "Added" } else { "Choose a child" };
            return (label.to_string(), false);
        }
        let names: Vec<&str> = children
            .iter()
            .filter(|c| new.contains(&c.id.as_str()))
            .map(|c| c.name.as_str())
            .collect();
        (format!("Add for {}", named(&names)), true)
    }

    /// Write the pack for the children. Returns the line that says what was done.
    pub fn confirm(&mut self) -> Option<Result<String, String>> {
        let (label, enabled) = self.primary();
        let AddState::Ready(pack) = &self.state else {
            return None;
        };
        if !enabled {
            return None;
        }
        let new: Vec<PathBuf> = {
            let ids = self.new_children();
            self.dirs
                .iter()
                .filter(|(id, _)| ids.contains(&id.as_str()))
                .map(|(_, dir)| dir.clone())
                .collect()
        };
        let update = self.status == KidsStatus::Update;
        let version = self.item.version;
        let done = if update {
            kids::update(&self.root, &self.item.id, version, pack).map(|_| ())
        } else {
            Ok(())
        }
        .and_then(|()| kids::add(&new, &self.item.id, version, pack));
        let said = match label.split_once(" for ") {
            Some(("Update", who)) => format!("Updated for {who}"),
            Some((_, who)) => format!("Added for {who}"),
            None => label,
        };
        Some(done.map(|()| said).map_err(|e| {
            log::warn!("Could not add the pack: {e}");
            "Could not save it for the child. Check the disk and try again.".to_string()
        }))
    }
}

#[cfg(test)]
pub(crate) mod tests;
