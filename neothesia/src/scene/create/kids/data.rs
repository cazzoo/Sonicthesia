//! The draft being made: what the editor changes, what is worth saving and what still stops
//! it from being tried, given or shared. No drawing, no `Context`.

use std::path::Path;

use kids_pack::{Activity, FORMAT, MAX_NOTES, MAX_STONES, Pack, PackKind, Picture, Problem, Stone};
use rand_core::{OsRng, RngCore};

use crate::kids_packs;

/// How long after the last change the draft is written.
pub const SAVE_AFTER_SECS: f64 = 0.8;

/// What stops a stone, in one plain sentence.
pub fn problem_text(problem: Problem) -> &'static str {
    match problem {
        Problem::Empty => "This stone has no notes yet.",
        Problem::TooLong => FULL,
        Problem::RepeatedInWake => "In Wake the notes, each note can be used only once.",
        Problem::EarNeedsTwo => "Who sang? needs two different notes.",
    }
}

pub const FULL: &str = "16 notes is the most for one stone.";
pub const NO_TITLE: &str = "Give it a title first.";

/// "Course, 5 stones" or "Game".
pub fn kind_line(pack: &Pack) -> String {
    match (pack.kind, pack.stones.len()) {
        (PackKind::Game, _) => "Game".into(),
        (PackKind::Course, 1) => "Course, 1 stone".into(),
        (PackKind::Course, n) => format!("Course, {n} stones"),
    }
}

/// The title as lists show it.
pub fn shown_title(pack: &Pack) -> &str {
    match pack.title.trim() {
        "" => "Untitled",
        title => title,
    }
}

/// Stone ids are random, so that the id of a removed stone is never given to a new one, which
/// would then wear the old stone's marks on a child's computer.
fn new_stone(taken: &[Stone]) -> Stone {
    let id = loop {
        let id = OsRng.next_u32();
        if !taken.iter().any(|s| s.id == id) {
            break id;
        }
    };
    Stone {
        id,
        activity: Activity::Learn,
        notes: Vec::new(),
    }
}

/// The semitone of each white key above its C.
const SEMITONES: [u8; 7] = [0, 2, 4, 5, 7, 9, 11];

/// What the notes played on a keyboard have told about the octave of the stone, to tell the
/// low C from the high one.
#[derive(Debug, Clone, Default)]
struct Octave {
    /// The MIDI note of the low C.
    low: Option<u8>,
    /// While it is unknown, the Cs written as the low one for now: place and MIDI note.
    cs: Vec<(usize, u8)>,
}

impl Octave {
    /// The white key a note of a white key stands for. `notes` are those written so far:
    /// a C among them is made the high one once the note shows that it was.
    fn take(&mut self, note: u8, notes: &mut [u8]) -> Option<u8> {
        let pc = note % 12;
        let white = SEMITONES.iter().position(|&s| s == pc)? as u8;
        // Outside the known octave: this note's own is taken, as if nothing was known.
        if self
            .low
            .is_some_and(|low| !(low..=low.saturating_add(12)).contains(&note))
        {
            *self = Self::default();
        }
        if let Some(low) = self.low {
            return Some(if note > low && pc == 0 { 7 } else { white });
        }
        let (low, white) = match (pc, self.cs.first()) {
            (0, Some(&(_, first))) if note == first.saturating_add(12) => (first, 7),
            (0, Some(&(_, first))) if first == note.saturating_add(12) => (note, 0),
            (0, _) => {
                self.cs.push((notes.len(), note));
                return Some(0);
            }
            _ => (note - pc, white),
        };
        for (at, c) in self.cs.drain(..) {
            if c == low.saturating_add(12)
                && let Some(written) = notes.get_mut(at)
            {
                *written = 7;
            }
        }
        self.low = Some(low);
        Some(white)
    }
}

/// Why the draft cannot be given or shared, and where.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unfinished {
    Title,
    Stone(usize, Problem),
}

#[derive(Debug, Clone)]
pub struct Draft {
    pack: Pack,
    /// The stone being edited.
    at: usize,
    /// The pack as the file holds it, `None` when there is no file.
    saved: Option<Pack>,
    /// Made here and now: it is not kept while it holds nothing.
    new: bool,
    octave: Octave,
    /// The notes and the octave before each note written on this stone, for Undo.
    history: Vec<(Vec<u8>, Octave)>,
}

impl Draft {
    pub fn new(kind: PackKind) -> Self {
        let picture = match kind {
            PackKind::Game => Picture::Star,
            PackKind::Course => Picture::Bell,
        };
        let pack = Pack {
            format: FORMAT,
            id: kids_packs::new_id(),
            kind,
            title: String::new(),
            age: 4,
            picture,
            stones: vec![new_stone(&[])],
        };
        Self {
            pack,
            at: 0,
            saved: None,
            new: true,
            octave: Octave::default(),
            history: Vec::new(),
        }
    }

    /// A draft read from its file. A file without a stone gets one.
    pub fn open(pack: Pack) -> Self {
        let saved = Some(pack.clone());
        let mut draft = Self {
            pack,
            at: 0,
            saved,
            new: false,
            octave: Octave::default(),
            history: Vec::new(),
        };
        if draft.pack.stones.is_empty() {
            draft.pack.stones.push(new_stone(&[]));
        }
        draft
    }

    pub fn pack(&self) -> &Pack {
        &self.pack
    }

    pub fn id(&self) -> &str {
        &self.pack.id
    }

    pub fn at(&self) -> usize {
        self.at
    }

    pub fn stone(&self) -> &Stone {
        &self.pack.stones[self.at]
    }

    fn stone_mut(&mut self) -> &mut Stone {
        &mut self.pack.stones[self.at]
    }

    pub fn select(&mut self, stone: usize) {
        let stone = stone.min(self.pack.stones.len() - 1);
        if stone != self.at {
            self.forget_octave();
        }
        self.at = stone;
    }

    /// Another stone: what its notes told about the octave does not hold for it.
    fn forget_octave(&mut self) {
        self.octave = Octave::default();
        self.history.clear();
    }

    pub fn is_course(&self) -> bool {
        self.pack.kind == PackKind::Course
    }

    /// Write a note, a white key from C: the key that was clicked. False when the stone is
    /// full.
    pub fn add_note(&mut self, white: u8) -> bool {
        if self.stone().notes.len() >= MAX_NOTES || white >= kids_pack::KEYS {
            return false;
        }
        let before = (self.stone().notes.clone(), self.octave.clone());
        self.history.push(before);
        self.stone_mut().notes.push(white);
        true
    }

    /// Write a note of a keyboard, played in any octave, and return the white key written.
    /// `None` for a black key, or when the stone is full.
    pub fn play_note(&mut self, note: u8) -> Option<u8> {
        if self.stone().notes.len() >= MAX_NOTES {
            return None;
        }
        let before = (self.stone().notes.clone(), self.octave.clone());
        let notes = &mut self.pack.stones[self.at].notes;
        let white = self.octave.take(note, notes)?;
        notes.push(white);
        self.history.push(before);
        Some(white)
    }

    /// Take the last note of this stone back.
    pub fn undo(&mut self) {
        match self.history.pop() {
            Some((notes, octave)) => {
                self.stone_mut().notes = notes;
                self.octave = octave;
            }
            // Written before this stone was opened.
            None => {
                self.stone_mut().notes.pop();
            }
        }
        if self.stone().notes.is_empty() {
            self.octave = Octave::default();
        }
    }

    pub fn set_activity(&mut self, activity: Activity) {
        self.stone_mut().activity = activity;
    }

    pub fn can_add_stone(&self) -> bool {
        self.is_course() && self.pack.stones.len() < MAX_STONES
    }

    /// A new stone at the end of the course, selected.
    pub fn add_stone(&mut self) {
        if self.can_add_stone() {
            let stone = new_stone(&self.pack.stones);
            self.pack.stones.push(stone);
            self.forget_octave();
            self.at = self.pack.stones.len() - 1;
        }
    }

    pub fn can_remove_stone(&self) -> bool {
        self.pack.stones.len() > 1
    }

    pub fn remove_stone(&mut self) {
        if self.can_remove_stone() {
            self.pack.stones.remove(self.at);
            self.forget_octave();
            self.at = self.at.saturating_sub(1);
        }
    }

    pub fn can_move(&self, forward: bool) -> bool {
        match forward {
            true => self.at + 1 < self.pack.stones.len(),
            false => self.at > 0,
        }
    }

    /// Move the selected stone one place along the path.
    pub fn move_stone(&mut self, forward: bool) {
        if self.can_move(forward) {
            let to = if forward { self.at + 1 } else { self.at - 1 };
            self.pack.stones.swap(self.at, to);
            self.forget_octave();
            self.at = to;
        }
    }

    pub fn set_title(&mut self, title: &str) {
        if self.pack.title != title {
            self.pack.title = title.to_string();
        }
    }

    pub fn set_picture(&mut self, picture: Picture) {
        self.pack.picture = picture;
    }

    /// The pack as a child is given it, or the first thing that is missing.
    pub fn finished(&self) -> Result<Pack, Unfinished> {
        let wrong = self
            .pack
            .stones
            .iter()
            .enumerate()
            .find_map(|(i, s)| Some(Unfinished::Stone(i, s.problem()?)));
        if let Some(wrong) = wrong {
            return Err(wrong);
        }
        let mut pack = self.pack.clone();
        pack.title = pack.title.trim().to_string();
        match pack.title.is_empty() {
            true => Err(Unfinished::Title),
            false => Ok(pack),
        }
    }

    /// No title and no note.
    fn is_blank(&self) -> bool {
        self.pack.title.trim().is_empty() && self.pack.stones.iter().all(|s| s.notes.is_empty())
    }

    /// Bring the file up to date: nothing is written when nothing changed, and a new draft
    /// that holds nothing leaves no file.
    pub fn save(&mut self, data_dir: &Path) -> Result<(), String> {
        if self.new && self.is_blank() {
            if self.saved.is_some() {
                kids_packs::delete_draft(data_dir, &self.pack.id)?;
                self.saved = None;
            }
        } else if self.saved.as_ref() != Some(&self.pack) {
            kids_packs::save_draft(data_dir, &self.pack)?;
            self.saved = Some(self.pack.clone());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(dir: &Path, draft: &Draft) -> std::path::PathBuf {
        dir.join(format!("kids-packs/drafts/{}.ron", draft.id()))
    }

    #[test]
    fn a_new_blank_draft_leaves_no_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut draft = Draft::new(PackKind::Course);
        draft.set_picture(Picture::Fish);
        draft.add_stone();
        draft.save(dir.path()).unwrap();
        assert!(!dir.path().join("kids-packs").exists());

        // Written once it holds something, and taken away when that is undone.
        draft.add_note(2);
        draft.save(dir.path()).unwrap();
        assert!(file(dir.path(), &draft).exists());
        draft.undo();
        draft.save(dir.path()).unwrap();
        assert!(!file(dir.path(), &draft).exists());
    }

    #[test]
    fn an_unchanged_draft_is_not_written_again_and_an_old_one_may_be_emptied() {
        let dir = tempfile::tempdir().unwrap();
        let mut draft = Draft::new(PackKind::Game);
        draft.add_note(0);
        draft.save(dir.path()).unwrap();
        let path = file(dir.path(), &draft);
        std::fs::remove_file(&path).unwrap();
        draft.save(dir.path()).unwrap();
        assert!(!path.exists(), "nothing changed, nothing written");

        let mut old = Draft::open(draft.pack().clone());
        old.save(dir.path()).unwrap();
        assert!(!path.exists());
        old.undo();
        old.save(dir.path()).unwrap();
        assert_eq!(
            kids_packs::load_draft(dir.path(), old.id()).unwrap(),
            *old.pack()
        );
    }

    #[test]
    fn the_limits_are_16_notes_and_8_stones() {
        let mut draft = Draft::new(PackKind::Course);
        for _ in 0..MAX_NOTES {
            assert!(draft.add_note(1));
        }
        assert!(!draft.add_note(1));
        assert_eq!(draft.stone().notes.len(), MAX_NOTES);
        for _ in 0..10 {
            draft.add_stone();
        }
        assert_eq!(draft.pack().stones.len(), MAX_STONES);
        assert!(!draft.can_add_stone());
        assert!(draft.pack().check_draft().is_ok(), "stone ids are unique");
        let mut game = Draft::new(PackKind::Game);
        game.add_stone();
        assert_eq!(game.pack().stones.len(), 1);
    }

    #[test]
    fn stones_move_and_go_with_their_ids() {
        let mut draft = Draft::new(PackKind::Course);
        draft.add_note(0);
        draft.add_stone();
        draft.add_note(5);
        let ids: Vec<u32> = draft.pack().stones.iter().map(|s| s.id).collect();
        draft.move_stone(false);
        assert_eq!((draft.at(), draft.stone().id), (0, ids[1]));
        assert!(!draft.can_move(false));
        draft.move_stone(true);
        assert_eq!(draft.stone().notes, [5]);
        draft.remove_stone();
        assert_eq!((draft.at(), draft.stone().id), (0, ids[0]));
        assert!(!draft.can_remove_stone());
        draft.add_stone();
        assert_ne!(draft.stone().id, ids[1], "an id is not used twice");
    }

    #[test]
    fn the_first_wrong_stone_is_named_then_the_title() {
        let mut draft = Draft::new(PackKind::Course);
        draft.add_note(0);
        draft.add_stone();
        draft.set_activity(Activity::Ear);
        draft.add_note(3);
        assert_eq!(
            draft.finished(),
            Err(Unfinished::Stone(1, Problem::EarNeedsTwo))
        );
        draft.add_note(4);
        draft.set_title("  ");
        assert_eq!(draft.finished(), Err(Unfinished::Title));
        draft.set_title(" Au clair de la lune ");
        let pack = draft.finished().unwrap();
        assert_eq!(pack.title, "Au clair de la lune");
        assert!(pack.validate().is_ok());
    }
}
