//! One stone of a path: listen, play with the light, then without it; or only follow the
//! light; or wake the characters; or train the ear. Built-in stones and the stones of a pack
//! run on the same rules. No drawing, and time is passed in as seconds.

use std::rc::Rc;

use kids_pack::Activity;

use super::logic::Tune;

pub const STONES: usize = 6;
/// The stone where the child says who sang, the tall or the small one.
pub const EAR: usize = 0;

/// Before the first note.
const LEAD_SECS: f64 = 0.8;
/// Between two sung notes.
const NOTE_SECS: f64 = 0.52;
/// From the last sung note to the child's turn.
const TAIL_SECS: f64 = 0.9;
/// Between playing with the light and playing without it.
const PAUSE_SECS: f64 = 0.9;
/// Silence after which the light comes back.
const HELP_SECS: f64 = 4.0;
/// Ear stone: after a right answer, before the next note.
const NEXT_SECS: f64 = 1.0;
/// Ear stone: after a wrong answer, before the same note again.
const AGAIN_SECS: f64 = 0.9;

/// How well a stone is known. A mark never goes down.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Mark {
    #[default]
    NotYet,
    Helped,
    Alone,
}

pub type Marks = [Mark; STONES];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Listen,
    Light,
    Solo,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pressed {
    Ignored,
    Right,
    Wrong,
    Done,
}

/// A note to sing now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sung {
    pub character: usize,
    /// Whether the character jumps and its key lights up.
    pub shown: bool,
}

/// The characters to press on this stone, in order.
fn notes(stone: usize) -> &'static [usize] {
    const PATH: [&[usize]; STONES - 1] = [
        &[0, 7, 7, 0],
        &[0, 0, 0],
        &[0, 1, 2],
        &[0, 0, 0, 1, 2, 1],
        &[0, 2, 1, 1, 0],
    ];
    PATH.get(stone).copied().unwrap_or(Tune::Moon.notes())
}

#[derive(Debug)]
pub struct Lesson {
    activity: Activity,
    /// The characters to press, in order.
    notes: Rc<[usize]>,
    phase: Phase,
    pos: usize,
    /// When the phase began, or the last right key.
    since: f64,
    /// Notes of the Listen phase already sung.
    sung: usize,
    /// Ear stone: when the current note is to be sung.
    due: Option<f64>,
    /// The target is lit to help.
    help: bool,
    /// Help was needed at least once.
    helped: bool,
}

impl Lesson {
    /// A stone of the built-in path.
    pub fn new(stone: usize, now: f64) -> Self {
        let activity = if stone == EAR {
            Activity::Ear
        } else {
            Activity::Learn
        };
        Self::with(activity, notes(stone).into(), now)
    }

    /// `notes` are characters, and there is at least one.
    pub fn with(activity: Activity, notes: Rc<[usize]>, now: f64) -> Self {
        let one_pass = matches!(activity, Activity::Light | Activity::Wake);
        Self {
            activity,
            notes,
            // With nothing to listen to first, the key is lit from the start.
            phase: if one_pass {
                Phase::Light
            } else {
                Phase::Listen
            },
            pos: 0,
            since: now,
            sung: 0,
            due: (activity == Activity::Ear).then_some(now + LEAD_SECS),
            help: false,
            helped: false,
        }
    }

    pub fn activity(&self) -> Activity {
        self.activity
    }

    pub fn is_ear(&self) -> bool {
        self.activity == Activity::Ear
    }

    /// Whether this is one lit pass, with no listening and no playing alone.
    pub fn is_one_pass(&self) -> bool {
        matches!(self.activity, Activity::Light | Activity::Wake)
    }

    /// The notes already played in this phase.
    pub fn played(&self) -> &[usize] {
        &self.notes[..self.pos]
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    #[cfg(test)]
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// The characters of this stone, in order.
    pub fn notes(&self) -> &[usize] {
        &self.notes
    }

    /// How many notes show as done: those sung while listening, those played otherwise.
    pub fn progress(&self) -> usize {
        if self.phase == Phase::Listen && !self.is_ear() {
            self.sung
        } else {
            self.pos
        }
    }

    /// The mark this lesson earns when it ends.
    pub fn mark(&self) -> Mark {
        if self.helped {
            Mark::Helped
        } else {
            Mark::Alone
        }
    }

    pub fn has_progress(&self) -> bool {
        self.pos > 0 || (!self.is_ear() && self.phase == Phase::Solo)
    }

    /// Whether the keys count now.
    pub fn listening_to_child(&self) -> bool {
        self.target().is_some()
    }

    /// The next note to play, lit or not.
    pub fn target(&self) -> Option<usize> {
        match self.phase {
            Phase::Listen => None,
            Phase::Light | Phase::Solo => self.notes.get(self.pos).copied(),
        }
    }

    /// The next note, when its key is to light up.
    pub fn lit_target(&self) -> Option<usize> {
        if self.is_ear() || (self.phase == Phase::Solo && !self.help) {
            return None;
        }
        self.target()
    }

    pub fn press(&mut self, i: usize, now: f64) -> Pressed {
        let Some(target) = self.target() else {
            return Pressed::Ignored;
        };
        if i != target {
            if self.is_ear() {
                self.helped = true;
                self.due = Some(now + AGAIN_SECS);
            } else if self.phase == Phase::Solo {
                self.help = true;
                self.helped = true;
            }
            return Pressed::Wrong;
        }
        self.pos += 1;
        self.since = now;
        self.help = false;
        let complete = self.pos == self.notes.len();
        if self.is_ear() {
            self.due = (!complete).then_some(now + NEXT_SECS);
            if !complete {
                self.phase = Phase::Listen;
            }
        }
        if complete && (self.phase == Phase::Solo || self.is_one_pass()) {
            Pressed::Done
        } else {
            Pressed::Right
        }
    }

    /// Move time on. Returns the notes to sing now.
    pub fn tick(&mut self, now: f64) -> Vec<Sung> {
        let notes = self.notes.clone();
        let mut out = Vec::new();
        if self.is_one_pass() {
            return out;
        }
        if self.is_ear() {
            if self.due.is_some_and(|at| now >= at) && self.pos < notes.len() {
                self.due = None;
                self.phase = Phase::Solo;
                out.push(Sung {
                    character: notes[self.pos],
                    shown: false,
                });
            }
            return out;
        }
        let waited = now - self.since;
        match self.phase {
            Phase::Listen => {
                while let Some(&character) = notes.get(self.sung)
                    && waited >= LEAD_SECS + self.sung as f64 * NOTE_SECS
                {
                    out.push(Sung {
                        character,
                        shown: true,
                    });
                    self.sung += 1;
                }
                let end = LEAD_SECS + (notes.len() - 1) as f64 * NOTE_SECS + TAIL_SECS;
                if self.sung == notes.len() && waited >= end {
                    self.start(Phase::Light, now);
                }
            }
            Phase::Light => {
                if self.pos == notes.len() && waited >= PAUSE_SECS {
                    self.start(Phase::Solo, now);
                }
            }
            Phase::Solo => {
                if self.pos < notes.len() && waited >= HELP_SECS {
                    self.help = true;
                    self.helped = true;
                }
            }
        }
        out
    }

    /// The ear button: hear it again. It is not help, and help already had stays counted.
    pub fn replay(&mut self, now: f64) {
        if self.is_one_pass() {
            return;
        }
        if self.is_ear() {
            self.due = Some(now);
        } else {
            self.start(Phase::Listen, now);
            self.sung = 0;
        }
    }

    /// Nothing went by while the lesson was held: a listening starts again from its first
    /// note, a wait starts again, and a note still to come is sung.
    pub fn resume(&mut self, now: f64) {
        if self.is_ear() {
            if self.due.is_some() {
                self.due = Some(now + LEAD_SECS);
            }
            return;
        }
        self.since = now;
        if self.phase == Phase::Listen {
            self.sung = 0;
        }
    }

    fn start(&mut self, phase: Phase, now: f64) {
        self.phase = phase;
        self.pos = 0;
        self.since = now;
        self.help = false;
    }
}
