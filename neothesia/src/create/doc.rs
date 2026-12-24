//! The edit document, its commands and undo.

use std::collections::BTreeSet;

use course_model::smf::{Hand, LessonNote};
use serde::{Deserialize, Serialize};

use super::take::Metre;

pub const MIN_LEN: f32 = 1.0 / 64.0;
pub const UNDO_CAP: usize = 200;
pub const MIN_BPM: f32 = 40.0;
pub const MAX_BPM: f32 = 240.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EditDoc {
    pub notes: Vec<LessonNote>,
    pub bpm: f32,
    pub metre: Metre,
    pub start_marker: f32,
    pub end_marker: Option<f32>,
    pub selection: BTreeSet<usize>,
}

impl Default for EditDoc {
    fn default() -> Self {
        Self {
            notes: Vec::new(),
            bpm: 100.0,
            metre: Metre::FourFour,
            start_marker: 0.0,
            end_marker: None,
            selection: BTreeSet::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Grid {
    Quarter,
    Eighth,
    Sixteenth,
    TripletEighth,
}

impl Grid {
    pub const ALL: [Grid; 4] = [
        Grid::Quarter,
        Grid::Eighth,
        Grid::Sixteenth,
        Grid::TripletEighth,
    ];

    pub fn beats(self) -> f32 {
        match self {
            Grid::Quarter => 1.0,
            Grid::Eighth => 0.5,
            Grid::Sixteenth => 0.25,
            Grid::TripletEighth => 1.0 / 3.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Command {
    Move {
        ids: Vec<usize>,
        d_beats: f32,
        d_pitch: i32,
    },
    Stretch {
        ids: Vec<usize>,
        d_len: f32,
    },
    Add(LessonNote),
    Delete(Vec<usize>),
    SetHand(Vec<usize>, Hand),
    /// An empty `ids` quantizes every note.
    Quantize {
        ids: Vec<usize>,
        grid: Grid,
    },
    SetMarkers(f32, Option<f32>),
    SetTempo(f32),
    SetMetre(Metre),
}

#[derive(Debug, Clone, Default)]
pub struct Editor {
    pub doc: EditDoc,
    undo: Vec<EditDoc>,
    redo: Vec<EditDoc>,
}

impl Editor {
    pub fn new(doc: EditDoc) -> Self {
        let mut e = Self {
            doc,
            undo: Vec::new(),
            redo: Vec::new(),
        };
        e.doc.normalize();
        e
    }

    pub fn apply(&mut self, command: Command) {
        let before = self.doc.clone();
        self.doc.run(command);
        self.doc.normalize();
        self.undo.push(before);
        if self.undo.len() > UNDO_CAP {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    pub fn undo(&mut self) -> bool {
        match self.undo.pop() {
            Some(prev) => {
                self.redo.push(std::mem::replace(&mut self.doc, prev));
                true
            }
            None => false,
        }
    }

    pub fn redo(&mut self) -> bool {
        match self.redo.pop() {
            Some(next) => {
                self.undo.push(std::mem::replace(&mut self.doc, next));
                true
            }
            None => false,
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }
}

fn quantize(value: f32, grid: f32) -> f32 {
    (value / grid).round() * grid
}

impl EditDoc {
    fn run(&mut self, command: Command) {
        match command {
            Command::Move {
                ids,
                d_beats,
                d_pitch,
            } => {
                for i in ids {
                    if let Some(n) = self.notes.get_mut(i) {
                        n.start_beats = (n.start_beats + d_beats).max(0.0);
                        n.pitch = (n.pitch as i32 + d_pitch).clamp(21, 108) as u8;
                    }
                }
            }
            Command::Stretch { ids, d_len } => {
                for i in ids {
                    if let Some(n) = self.notes.get_mut(i) {
                        n.len_beats = (n.len_beats + d_len).max(MIN_LEN);
                    }
                }
            }
            Command::Add(note) => {
                self.notes.push(note);
                self.selection = BTreeSet::from([self.notes.len() - 1]);
            }
            Command::Delete(ids) => {
                let drop: BTreeSet<usize> = ids.into_iter().collect();
                let mut i = 0;
                self.notes.retain(|_| {
                    i += 1;
                    !drop.contains(&(i - 1))
                });
                self.selection.clear();
            }
            Command::SetHand(ids, hand) => {
                for i in ids {
                    if let Some(n) = self.notes.get_mut(i) {
                        n.hand = hand;
                    }
                }
            }
            Command::Quantize { ids, grid } => {
                let g = grid.beats();
                let all = ids.is_empty();
                for (i, n) in self.notes.iter_mut().enumerate() {
                    if all || ids.contains(&i) {
                        n.start_beats = quantize(n.start_beats, g).max(0.0);
                        n.len_beats = quantize(n.len_beats, g).max(g);
                    }
                }
            }
            Command::SetMarkers(start, end) => {
                self.start_marker = start.max(0.0);
                self.end_marker = end.map(|e| e.max(self.start_marker));
            }
            Command::SetTempo(bpm) => self.bpm = bpm.clamp(MIN_BPM, MAX_BPM),
            Command::SetMetre(metre) => self.metre = metre,
        }
    }

    /// Enforces the note invariants: minimum length, pitch range, sorted order, and no
    /// same-pitch overlap (the later note shortens the earlier one). Selection follows the notes.
    pub fn normalize(&mut self) {
        let mut items: Vec<(usize, LessonNote)> = std::mem::take(&mut self.notes)
            .into_iter()
            .enumerate()
            .map(|(i, mut n)| {
                n.pitch = n.pitch.clamp(21, 108);
                n.start_beats = n.start_beats.max(0.0);
                n.len_beats = n.len_beats.max(MIN_LEN);
                (i, n)
            })
            .collect();
        items.sort_by(|a, b| {
            a.1.start_beats
                .total_cmp(&b.1.start_beats)
                .then(a.1.pitch.cmp(&b.1.pitch))
                .then(a.0.cmp(&b.0))
        });
        // Resolve overlaps per pitch: walk in start order, remember the last kept note.
        let mut keep = vec![true; items.len()];
        let mut last: std::collections::HashMap<u8, usize> = std::collections::HashMap::new();
        for i in 0..items.len() {
            let pitch = items[i].1.pitch;
            if let Some(&p) = last.get(&pitch) {
                let later_start = items[i].1.start_beats;
                let earlier = &mut items[p].1;
                if later_start < earlier.start_beats + earlier.len_beats {
                    let shortened = later_start - earlier.start_beats;
                    if shortened < MIN_LEN {
                        keep[p] = false;
                    } else {
                        earlier.len_beats = shortened;
                    }
                }
            }
            last.insert(pitch, i);
        }
        let mut new_index = std::collections::HashMap::new();
        let mut notes = Vec::with_capacity(items.len());
        for (i, (old, n)) in items.into_iter().enumerate() {
            if keep[i] {
                new_index.insert(old, notes.len());
                notes.push(n);
            }
        }
        self.selection = self
            .selection
            .iter()
            .filter_map(|old| new_index.get(old).copied())
            .collect();
        self.notes = notes;
    }

    /// Notes starting inside the markers, shifted so `start_marker` becomes beat 0 and
    /// clipped to the end marker.
    pub fn trimmed_notes(&self) -> Vec<LessonNote> {
        let start = self.start_marker;
        let end = self.end_marker.unwrap_or(f32::INFINITY);
        self.notes
            .iter()
            .filter(|n| n.start_beats >= start && n.start_beats < end)
            .map(|n| LessonNote {
                start_beats: n.start_beats - start,
                len_beats: n.len_beats.min(end - n.start_beats),
                ..n.clone()
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(pitch: u8, start: f32, len: f32) -> LessonNote {
        LessonNote {
            hand: if pitch < 60 { Hand::Left } else { Hand::Right },
            pitch,
            start_beats: start,
            len_beats: len,
            velocity: 90,
        }
    }

    fn editor() -> Editor {
        Editor::new(EditDoc {
            notes: vec![note(60, 0.0, 1.0), note(64, 1.1, 0.8), note(48, 2.3, 1.4)],
            ..EditDoc::default()
        })
    }

    fn every_command() -> Vec<Command> {
        vec![
            Command::Move {
                ids: vec![0, 1],
                d_beats: 0.5,
                d_pitch: 2,
            },
            Command::Stretch {
                ids: vec![2],
                d_len: 0.5,
            },
            Command::Add(note(72, 5.0, 1.0)),
            Command::Delete(vec![1]),
            Command::SetHand(vec![0], Hand::Left),
            Command::Quantize {
                ids: vec![],
                grid: Grid::Quarter,
            },
            Command::SetMarkers(1.0, Some(4.0)),
            Command::SetTempo(150.0),
            Command::SetMetre(Metre::SixEight),
        ]
    }

    #[test]
    fn each_command_applies() {
        let mut e = editor();
        e.apply(Command::Move {
            ids: vec![0],
            d_beats: 0.5,
            d_pitch: 2,
        });
        assert_eq!(
            (e.doc.notes[0].start_beats, e.doc.notes[0].pitch),
            (0.5, 62)
        );
        e.apply(Command::Stretch {
            ids: vec![0],
            d_len: 0.25,
        });
        assert_eq!(e.doc.notes[0].len_beats, 1.25);
        e.apply(Command::Add(note(70, 9.0, 1.0)));
        assert_eq!(e.doc.notes.len(), 4);
        assert_eq!(e.doc.selection.len(), 1);
        e.apply(Command::Delete(vec![0]));
        assert_eq!(e.doc.notes.len(), 3);
        e.apply(Command::SetHand(vec![0], Hand::Right));
        e.apply(Command::SetMarkers(1.0, Some(3.0)));
        assert_eq!((e.doc.start_marker, e.doc.end_marker), (1.0, Some(3.0)));
        e.apply(Command::SetTempo(500.0));
        assert_eq!(e.doc.bpm, MAX_BPM);
        e.apply(Command::SetMetre(Metre::ThreeFour));
        assert_eq!(e.doc.metre, Metre::ThreeFour);
        e.apply(Command::Quantize {
            ids: vec![],
            grid: Grid::Quarter,
        });
        assert!(e.doc.notes.iter().all(|n| n.start_beats.fract() == 0.0));
    }

    #[test]
    fn set_hand_changes_the_note() {
        let mut e = editor();
        e.apply(Command::SetHand(vec![0], Hand::Left));
        assert_eq!(e.doc.notes[0].hand, Hand::Left);
    }

    #[test]
    fn undo_restores_every_command() {
        for command in every_command() {
            let mut e = editor();
            let before = e.doc.clone();
            e.apply(command.clone());
            assert!(e.undo(), "{command:?}");
            assert_eq!(e.doc, before, "{command:?}");
            assert!(e.redo());
            assert!(e.undo());
            assert_eq!(e.doc, before, "{command:?}");
        }
    }

    #[test]
    fn undo_depth_at_least_100() {
        let mut e = editor();
        let start = e.doc.clone();
        for _ in 0..250 {
            e.apply(Command::Move {
                ids: vec![0],
                d_beats: 0.25,
                d_pitch: 0,
            });
        }
        let mut n = 0;
        while e.undo() {
            n += 1;
        }
        assert!(n >= 100);
        assert_eq!(n, UNDO_CAP);
        assert_ne!(e.doc, start); // beyond the cap, the oldest states are gone
    }

    #[test]
    fn quantize_grids() {
        let q = |grid, start: f32, len: f32| {
            let mut e = Editor::new(EditDoc {
                notes: vec![note(60, start, len)],
                ..EditDoc::default()
            });
            e.apply(Command::Quantize { ids: vec![], grid });
            (e.doc.notes[0].start_beats, e.doc.notes[0].len_beats)
        };
        assert_eq!(q(Grid::Quarter, 1.4, 0.9), (1.0, 1.0));
        assert_eq!(q(Grid::Eighth, 1.3, 0.6), (1.5, 0.5));
        assert_eq!(q(Grid::Sixteenth, 1.1, 0.3), (1.0, 0.25));
        let (s, l) = q(Grid::TripletEighth, 1.4, 0.3);
        assert!((s - 4.0 / 3.0).abs() < 1e-5 && (l - 1.0 / 3.0).abs() < 1e-5);
        // A tiny note keeps one grid step of length.
        assert_eq!(q(Grid::Quarter, 2.0, 0.1), (2.0, 1.0));
        // Selected notes only.
        let mut e = Editor::new(EditDoc {
            notes: vec![note(60, 0.1, 1.0), note(62, 1.1, 1.0)],
            ..EditDoc::default()
        });
        e.apply(Command::Quantize {
            ids: vec![1],
            grid: Grid::Quarter,
        });
        assert_eq!(e.doc.notes[0].start_beats, 0.1);
        assert_eq!(e.doc.notes[1].start_beats, 1.0);
    }

    #[test]
    fn same_pitch_overlap_shortens_earlier() {
        let mut e = Editor::new(EditDoc {
            notes: vec![note(60, 0.0, 2.0), note(60, 1.0, 1.0), note(62, 0.0, 2.0)],
            ..EditDoc::default()
        });
        assert_eq!(e.doc.notes[0].len_beats, 1.0);
        // Moving a note onto another of the same pitch shortens the earlier one.
        e.apply(Command::Move {
            ids: vec![2],
            d_beats: 0.0,
            d_pitch: -2,
        });
        let sixties: Vec<_> = e.doc.notes.iter().filter(|n| n.pitch == 60).collect();
        assert!(
            sixties
                .windows(2)
                .all(|w| w[0].start_beats + w[0].len_beats <= w[1].start_beats)
        );
        // Identical starts leave one note.
        let e = Editor::new(EditDoc {
            notes: vec![note(60, 1.0, 1.0), note(60, 1.0, 2.0)],
            ..EditDoc::default()
        });
        assert_eq!(e.doc.notes.len(), 1);
        assert_eq!(e.doc.notes[0].len_beats, 2.0);
    }

    #[test]
    fn tempo_change_keeps_beats() {
        let mut e = editor();
        let notes = e.doc.notes.clone();
        e.apply(Command::SetTempo(180.0));
        assert_eq!(e.doc.bpm, 180.0);
        assert_eq!(e.doc.notes, notes);
        e.apply(Command::SetTempo(10.0));
        assert_eq!(e.doc.bpm, MIN_BPM);
        assert_eq!(e.doc.notes, notes);
    }

    #[test]
    fn trimmed_notes_shift_to_zero() {
        let mut e = Editor::new(EditDoc {
            notes: vec![
                note(60, 0.0, 1.0),
                note(62, 2.0, 1.0),
                note(64, 3.5, 2.0),
                note(65, 6.0, 1.0),
            ],
            ..EditDoc::default()
        });
        e.apply(Command::SetMarkers(2.0, Some(5.0)));
        let t = e.doc.trimmed_notes();
        assert_eq!(t.len(), 2);
        assert_eq!(t[0].start_beats, 0.0);
        assert_eq!(t[1].start_beats, 1.5);
        assert_eq!(t[1].len_beats, 1.5); // clipped at the end marker
        e.apply(Command::SetMarkers(0.0, None));
        assert_eq!(e.doc.trimmed_notes().len(), 4);
    }

    #[test]
    fn doc_round_trips_through_ron() {
        let mut e = editor();
        e.apply(Command::SetMarkers(1.0, Some(3.0)));
        let text = ron::to_string(&e.doc).unwrap();
        let back: EditDoc = ron::from_str(&text).unwrap();
        assert_eq!(back, e.doc);
    }
}
