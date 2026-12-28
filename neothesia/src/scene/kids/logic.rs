//! The rules of kids mode: no drawing, and time is passed in as seconds.

use std::collections::{BTreeMap, VecDeque};
use std::rc::Rc;

use kids_pack::{Activity, Pack, PackKind, Picture};

use super::learn::{Lesson, Mark, Marks, Pressed, STONES};

/// C4 to C5, the white keys.
pub const CHARACTERS: usize = 8;
pub const SEMITONES: [u8; CHARACTERS] = [0, 2, 4, 5, 7, 9, 11, 12];
pub const BASE_NOTE: u8 = 60;
const WAKE_ORDER: [usize; CHARACTERS] = [0, 2, 4, 1, 3, 5, 6, 7];
/// Black keys as (left of white key n, semitone).
pub const BLACKS: [(usize, u8); 5] = [(1, 1), (2, 3), (4, 6), (5, 8), (6, 10)];
const HIT_SECS: f64 = 0.28;
const DANCE_START: f64 = 0.7;
const BEAT: f64 = 0.26;
const DANCE_LEN: f64 = 3.2;
const DANCE_NOTES: [usize; 6] = [0, 2, 4, 7, 4, 7];
/// How many characters Free play keeps in the sky.
pub const SKY: usize = 6;
pub const HOLD_SECS: f64 = 3.0;
/// How long past the play time a tune in progress may still go on.
const GRACE_SECS: f64 = 120.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tune {
    /// Au clair de la lune.
    Moon,
    /// Mary Had a Little Lamb.
    Lamb,
    /// Twinkle, Twinkle, Little Star.
    Star,
}

impl Tune {
    /// The characters to press, in order.
    pub fn notes(self) -> &'static [usize] {
        match self {
            Self::Moon => &[0, 0, 0, 1, 2, 1, 0, 2, 1, 1, 0],
            Self::Lamb => &[2, 1, 0, 1, 2, 2, 2, 1, 1, 1, 2, 4, 4],
            Self::Star => &[0, 0, 4, 4, 5, 5, 4, 3, 3, 2, 2, 1, 1, 0],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    Home,
    Free,
    Wake,
    Shelf,
    Song(Tune),
    /// The stones of the learning path.
    Path,
    Lesson(usize),
    /// The shelf of the added games and courses.
    Packs,
    /// The stones of the course at this place on that shelf.
    PackPath(usize),
    PackStone {
        pack: usize,
        stone: usize,
    },
    Asleep,
}

/// A stone of a pack, ready to be played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayStone {
    pub id: u32,
    pub activity: Activity,
    /// Characters, in order; at least one.
    pub notes: Rc<[usize]>,
}

/// A game or a course the child has, as the game plays it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlayPack {
    pub key: String,
    pub kind: PackKind,
    pub picture: Picture,
    pub stones: Vec<PlayStone>,
    /// One for each stone.
    pub marks: Vec<Mark>,
}

impl PlayPack {
    /// `pack` is a valid one; `marks` are those kept for its stones, by stone id.
    pub fn new(key: String, pack: &Pack, marks: &BTreeMap<u32, Mark>) -> Self {
        let stones: Vec<PlayStone> = pack
            .stones
            .iter()
            .map(|s| PlayStone {
                id: s.id,
                activity: s.activity,
                notes: s.notes.iter().map(|&n| usize::from(n)).collect(),
            })
            .collect();
        let marks = stones
            .iter()
            .map(|s| marks.get(&s.id).copied().unwrap_or_default())
            .collect();
        Self {
            key,
            kind: pack.kind,
            picture: pack.picture,
            stones,
            marks,
        }
    }

    /// Every stone played alone: the pack wears a star.
    pub fn all_alone(&self) -> bool {
        self.marks.iter().all(|&m| m == Mark::Alone)
    }

    pub fn is_open(&self, stone: usize) -> bool {
        stone < self.stones.len() && (stone == 0 || self.marks[stone - 1] > Mark::NotYet)
    }

    /// The stone the character stands beside: the first without a mark, else the last.
    pub fn walker(&self) -> usize {
        let first_new = self.marks.iter().position(|&m| m == Mark::NotYet);
        first_new.unwrap_or(self.stones.len().saturating_sub(1))
    }
}

/// Packs on one page of the shelf.
pub const PACKS_PER_PAGE: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// The white key of this character.
    White(usize),
    /// An index into [`BLACKS`].
    Black(usize),
}

#[derive(Debug)]
pub struct Game {
    screen: Screen,
    awake: [bool; CHARACTERS],
    pos: usize,
    sky: VecDeque<usize>,
    hit: Option<(Key, f64)>,
    sway: Option<(usize, f64)>,
    /// When the dance began.
    dance: Option<f64>,
    /// Dance notes already handed out.
    danced: usize,
    period_start: f64,
    /// Play time in seconds.
    limit: Option<f64>,
    lesson: Option<Lesson>,
    marks: Marks,
    marks_changed: bool,
    /// The lesson is held: its clock does not count.
    paused: bool,
    /// The stone the character stands beside on the path.
    walker: usize,
    /// The low C of the octave the child plays in, once a note counted.
    low_c: Option<u8>,
    /// The packs shown on the child's shelf.
    packs: Vec<PlayPack>,
    /// The page of the shelf.
    page: usize,
    /// Marks of pack stones not yet saved: (key, stone id, mark).
    pack_marks: VecDeque<(String, u32, Mark)>,
    /// A try-out in the editor: the end of the dance goes nowhere.
    stays: bool,
    /// That dance has ended.
    finished: bool,
}

impl Game {
    /// `limit_minutes` 0 means no limit.
    pub fn new(now: f64, limit_minutes: u32) -> Self {
        Self {
            screen: Screen::Home,
            awake: [false; CHARACTERS],
            pos: 0,
            sky: VecDeque::new(),
            hit: None,
            sway: None,
            dance: None,
            danced: 0,
            period_start: now,
            limit: seconds(limit_minutes),
            lesson: None,
            marks: Marks::default(),
            marks_changed: false,
            paused: false,
            walker: 0,
            low_c: None,
            packs: Vec::new(),
            page: 0,
            pack_marks: VecDeque::new(),
            stays: false,
            finished: false,
        }
    }

    /// Stay on the stage when a stone ends, and report it through [`Game::finished`].
    pub fn keep_stage(&mut self) {
        self.stays = true;
    }

    pub fn finished(&self) -> bool {
        self.finished
    }

    pub fn packs(&self) -> &[PlayPack] {
        &self.packs
    }

    pub fn page(&self) -> usize {
        self.page
    }

    pub fn pages(&self) -> usize {
        self.packs.len().div_ceil(PACKS_PER_PAGE).max(1)
    }

    pub fn turn_page(&mut self, forward: bool) {
        self.page = if forward {
            (self.page + 1).min(self.pages() - 1)
        } else {
            self.page.saturating_sub(1)
        };
    }

    /// Replace the packs, after a grown-up hid or removed one. The pack on screen is followed
    /// to its new place; when it is gone, the shelf or else the home takes over.
    pub fn set_packs(&mut self, packs: Vec<PlayPack>, now: f64) {
        let on_screen = match self.screen {
            Screen::PackPath(pack) | Screen::PackStone { pack, .. } => self.packs.get(pack),
            _ => None,
        };
        let kept = on_screen.and_then(|old| {
            let at = packs.iter().position(|p| p.key == old.key)?;
            (packs[at].stones == old.stones).then_some(at)
        });
        self.packs = packs;
        self.page = self.page.min(self.pages() - 1);
        match (self.screen, kept) {
            (Screen::PackPath(_), Some(at)) => self.screen = Screen::PackPath(at),
            (Screen::PackStone { stone, .. }, Some(at)) => {
                self.screen = Screen::PackStone { pack: at, stone };
            }
            (Screen::PackPath(_) | Screen::PackStone { .. }, None) if !self.packs.is_empty() => {
                self.go(Screen::Packs, now);
            }
            (Screen::PackPath(_) | Screen::PackStone { .. }, None) => self.go(Screen::Home, now),
            (Screen::Packs, _) if self.packs.is_empty() => self.go(Screen::Home, now),
            _ => {}
        }
    }

    /// A mark earned on a pack stone, to be saved: (key, stone id, mark).
    pub fn take_pack_mark(&mut self) -> Option<(String, u32, Mark)> {
        self.pack_marks.pop_front()
    }

    /// Where the home button, or the end of a dance, leads from `screen`.
    pub fn back_of(&self, screen: Screen) -> Screen {
        match screen {
            Screen::Lesson(_) => Screen::Path,
            Screen::PackStone { pack, .. }
                if self
                    .packs
                    .get(pack)
                    .is_some_and(|p| p.kind == PackKind::Course) =>
            {
                Screen::PackPath(pack)
            }
            Screen::PackStone { .. } | Screen::PackPath(_) => Screen::Packs,
            _ => Screen::Home,
        }
    }

    pub fn screen(&self) -> Screen {
        self.screen
    }

    pub fn is_awake(&self, i: usize) -> bool {
        self.awake[i]
    }

    /// Notes of the tune already played.
    pub fn pos(&self) -> usize {
        self.pos
    }

    /// The characters in the sky, newest first.
    pub fn sky(&self) -> impl Iterator<Item = usize> + '_ {
        self.sky.iter().copied()
    }

    pub fn dancing(&self) -> bool {
        self.dance.is_some()
    }

    pub fn lesson(&self) -> Option<&Lesson> {
        self.lesson.as_ref()
    }

    pub fn marks(&self) -> Marks {
        self.marks
    }

    /// The marks saved for this child.
    pub fn set_marks(&mut self, marks: Marks) {
        self.marks = marks;
        let first_new = marks.iter().position(|&m| m == Mark::NotYet);
        self.walker = first_new.unwrap_or(STONES - 1);
    }

    /// The marks, once after they change, to be saved.
    pub fn take_marks_changed(&mut self) -> Option<Marks> {
        std::mem::take(&mut self.marks_changed).then_some(self.marks)
    }

    pub fn walker(&self) -> usize {
        self.walker
    }

    pub fn is_open(&self, stone: usize) -> bool {
        stone < STONES && (stone == 0 || self.marks[stone - 1] > Mark::NotYet)
    }

    /// Change screen, forgetting all progress. A closed stone cannot be gone to, nor a
    /// pack that is not there.
    pub fn go(&mut self, screen: Screen, now: f64) {
        let lesson = match screen {
            Screen::Lesson(stone) if !self.is_open(stone) => return,
            Screen::Lesson(stone) => Some(Lesson::new(stone, now)),
            Screen::Packs if self.packs.is_empty() => return,
            Screen::PackPath(pack) if pack >= self.packs.len() => return,
            Screen::PackStone { pack, stone } => {
                let Some(found) = self.packs.get(pack).filter(|p| p.is_open(stone)) else {
                    return;
                };
                let found = &found.stones[stone];
                Some(Lesson::with(found.activity, found.notes.clone(), now))
            }
            _ => None,
        };
        self.lesson = lesson;
        self.screen = screen;
        self.awake = [false; CHARACTERS];
        self.pos = 0;
        self.sky.clear();
        self.hit = None;
        self.sway = None;
        self.dance = None;
        self.danced = 0;
        self.low_c = None;
    }

    /// The character to press next.
    pub fn target(&self) -> Option<usize> {
        if self.dancing() {
            return None;
        }
        match self.screen {
            Screen::Wake => WAKE_ORDER.into_iter().find(|&i| !self.awake[i]),
            Screen::Song(tune) => tune.notes().get(self.pos).copied(),
            Screen::Lesson(_) | Screen::PackStone { .. } => {
                self.lesson.as_ref().and_then(Lesson::lit_target)
            }
            _ => None,
        }
    }

    /// Hear the lesson again.
    pub fn replay(&mut self, now: f64) {
        if !self.dancing()
            && let Some(lesson) = &mut self.lesson
        {
            lesson.replay(now);
            self.hit = None;
            self.sway = None;
        }
    }

    /// Hold the lesson: nothing is sung and no wait is counted.
    pub fn pause(&mut self) {
        self.paused = true;
    }

    pub fn resume(&mut self, now: f64) {
        if std::mem::take(&mut self.paused)
            && let Some(lesson) = &mut self.lesson
        {
            lesson.resume(now);
        }
    }

    /// The note asked for next, if any: on the ear stone none, since there the octave tells.
    fn asked(&self) -> Option<usize> {
        match &self.lesson {
            Some(lesson) if lesson.is_ear() => None,
            Some(lesson) => lesson.target(),
            None => self.target(),
        }
    }

    /// Whether the next note asked for is the C of character 0.
    fn asks_low_c(&self) -> bool {
        self.asked() == Some(0)
    }

    /// The key a MIDI note stands for. Black and other white keys are the same in any
    /// octave. A C is the tall one (0) or the small one (7): the first C counts as
    /// character 0 when a game asks for it, otherwise the C in the octave the child plays
    /// in decides, and a C from the octave above is the small one. On a pack's ear stone
    /// with only one of the two Cs among its notes (or neither), any C is that one (or the
    /// tall one).
    pub fn key_for(&self, note: u8) -> Key {
        let pc = note % 12;
        if let Some(black) = BLACKS.iter().position(|&(_, semitone)| semitone == pc) {
            return Key::Black(black);
        }
        if pc == 0 {
            if matches!(self.screen, Screen::PackStone { .. })
                && let Some(lesson) = self.lesson.as_ref().filter(|l| l.is_ear())
            {
                if !lesson.notes().contains(&7) {
                    return Key::White(0);
                }
                if !lesson.notes().contains(&0) {
                    return Key::White(7);
                }
            }
            let high = match self.low_c {
                Some(low) => note > low,
                // The first C asked for may be played in any octave, so it is the tall one.
                None if self.asks_low_c() => false,
                None => note >= BASE_NOTE + 12,
            };
            return Key::White(if high { 7 } else { 0 });
        }
        let white = SEMITONES.iter().position(|&semitone| semitone == pc);
        Key::White(white.expect("every pitch class is a black or a white key"))
    }

    /// Press a MIDI note in whatever octave it was played. A note that counts moves the
    /// octave the child plays in (see [`Game::key_for`]); mouse clicks use [`Game::press`]
    /// and do not.
    pub fn press_note(&mut self, note: u8, now: f64) {
        let key = self.key_for(note);
        if !self.press(key, now) {
            return;
        }
        // Key::White(7) comes from a C an octave up, or from any C where a stone has no
        // other: see `key_for`.
        let low = match key {
            Key::White(7) => note.saturating_sub(12),
            _ => note - note % 12,
        };
        // Kept while the note is inside it, both Cs included.
        if !self.low_c.is_some_and(|c| (c..=c + 12).contains(&note)) {
            self.low_c = Some(low);
        }
    }

    /// Press a key. Returns whether the note counted: true in free play (any key), and in
    /// wake, song and lesson for the right white key; false for everything else.
    pub fn press(&mut self, key: Key, now: f64) -> bool {
        if self.dancing()
            || matches!(
                self.screen,
                Screen::Home
                    | Screen::Shelf
                    | Screen::Path
                    | Screen::Packs
                    | Screen::PackPath(_)
                    | Screen::Asleep
            )
        {
            return false;
        }
        if matches!(self.screen, Screen::Lesson(_) | Screen::PackStone { .. }) {
            return self.press_lesson(key, now);
        }
        let white = match key {
            Key::White(i) if self.screen != Screen::Free => i,
            _ => {
                self.hit = Some((key, now));
                if let Key::White(i) = key {
                    self.sky.push_front(i);
                    self.sky.truncate(SKY);
                }
                return self.screen == Screen::Free;
            }
        };
        if self.target() != Some(white) {
            self.sway = Some((white, now));
            return false;
        }
        self.hit = Some((key, now));
        let done = match self.screen {
            Screen::Song(tune) => {
                self.pos += 1;
                self.pos == tune.notes().len()
            }
            _ => {
                self.awake[white] = true;
                self.awake.iter().all(|&a| a)
            }
        };
        if done {
            self.dance = Some(now);
            self.danced = 0;
        }
        true
    }

    fn press_lesson(&mut self, key: Key, now: f64) -> bool {
        let Some(lesson) = &mut self.lesson else {
            return false;
        };
        let Key::White(white) = key else {
            if lesson.listening_to_child() {
                self.hit = Some((key, now));
            }
            return false;
        };
        match lesson.press(white, now) {
            Pressed::Ignored => false,
            Pressed::Wrong => {
                self.sway = Some((white, now));
                false
            }
            Pressed::Right => {
                self.hit = Some((key, now));
                true
            }
            Pressed::Done => {
                let earned = lesson.mark();
                self.keep_mark(earned);
                self.hit = Some((key, now));
                self.dance = Some(now);
                self.danced = 0;
                true
            }
        }
    }

    /// Keep the mark of the stone on screen.
    fn keep_mark(&mut self, earned: Mark) {
        match self.screen {
            Screen::Lesson(stone) => {
                let mark = self.marks[stone].max(earned);
                self.marks_changed |= mark != self.marks[stone];
                self.marks[stone] = mark;
                self.walker = (stone + 1).min(STONES - 1);
            }
            Screen::PackStone { pack, stone } => {
                let Some(pack) = self.packs.get_mut(pack) else {
                    return;
                };
                if earned > pack.marks[stone] {
                    pack.marks[stone] = earned;
                    let id = pack.stones[stone].id;
                    self.pack_marks.push_back((pack.key.clone(), id, earned));
                }
            }
            _ => {}
        }
    }

    /// Move time on. Returns the characters whose note must sound now: the dance's or the
    /// lesson's.
    pub fn tick(&mut self, now: f64) -> Vec<usize> {
        let mut notes = Vec::new();
        if let Some(start) = self.dance {
            let t = now - start;
            while let Some(&note) = DANCE_NOTES.get(self.danced)
                && t >= DANCE_START + self.danced as f64 * BEAT
            {
                notes.push(note);
                self.danced += 1;
            }
            if t >= DANCE_LEN && self.stays {
                self.dance = None;
                self.finished = true;
            } else if t >= DANCE_LEN {
                match self.screen {
                    Screen::Song(_) => self.go(Screen::Shelf, now),
                    screen @ (Screen::Lesson(_) | Screen::PackStone { .. }) => {
                        self.go(self.back_of(screen), now);
                    }
                    screen => self.go(screen, now),
                }
            }
        }
        if !self.paused
            && let Some(lesson) = &mut self.lesson
        {
            for sung in lesson.tick(now) {
                notes.push(sung.character);
                // A hidden note must not be told by anything that is seen.
                self.sway = None;
                self.hit = sung.shown.then_some((Key::White(sung.character), now));
            }
        }
        if let Some(limit) = self.limit
            && self.screen != Screen::Asleep
        {
            let over = now - self.period_start - limit;
            let busy = self.dancing()
                || (self.screen == Screen::Wake && self.awake.contains(&true))
                || (matches!(self.screen, Screen::Song(_)) && self.pos > 0)
                || self.lesson.as_ref().is_some_and(Lesson::has_progress);
            if over >= 0.0 && (!busy || over >= GRACE_SECS) {
                self.go(Screen::Asleep, now);
                notes.clear();
            }
        }
        notes
    }

    /// Whether this key shows as just pressed.
    pub fn lit(&self, key: Key, now: f64) -> bool {
        matches!(self.hit, Some((k, at)) if k == key && now - at < HIT_SECS)
    }

    pub fn jumping(&self, i: usize, now: f64) -> bool {
        let dancing = self.dance.is_some_and(|start| {
            let t = now - start - DANCE_START;
            let beat = ((t / BEAT) as usize).min(DANCE_NOTES.len() - 1);
            t >= 0.0 && i % 2 == beat % 2
        });
        dancing || self.lit(Key::White(i), now)
    }

    pub fn swaying(&self, i: usize, now: f64) -> bool {
        matches!(self.sway, Some((k, at)) if k == i && now - at < HIT_SECS)
    }

    /// Start a new play period, waking a game that fell asleep.
    pub fn restart_period(&mut self, now: f64) {
        self.period_start = now;
        if self.screen == Screen::Asleep {
            self.go(Screen::Home, now);
        }
    }

    pub fn set_limit(&mut self, minutes: u32, now: f64) {
        self.limit = seconds(minutes);
        self.restart_period(now);
    }
}

fn seconds(minutes: u32) -> Option<f64> {
    (minutes > 0).then(|| f64::from(minutes) * 60.0)
}

/// A press that only counts when held for [`HOLD_SECS`].
#[derive(Debug, Default)]
pub struct Hold {
    since: Option<f64>,
    fired: bool,
}

impl Hold {
    /// True once per hold, when it has lasted long enough.
    pub fn update(&mut self, down: bool, now: f64) -> bool {
        if !down {
            *self = Self::default();
            return false;
        }
        let since = *self.since.get_or_insert(now);
        let fires = !self.fired && now - since >= HOLD_SECS;
        self.fired |= fires;
        fires
    }

    /// How much of the hold is done, from 0 to 1.
    pub fn fraction(&self, now: f64) -> f32 {
        self.since.map_or(0.0, |since| {
            ((now - since) / HOLD_SECS).clamp(0.0, 1.0) as f32
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::learn::Phase;
    use super::*;

    const TUNES: [Tune; 3] = [Tune::Moon, Tune::Lamb, Tune::Star];

    fn game(screen: Screen) -> Game {
        let mut game = Game::new(0.0, 0);
        game.go(screen, 0.0);
        game
    }

    fn press_target(game: &mut Game, now: f64) {
        let target = game.target().expect("a target");
        game.press(Key::White(target), now);
    }

    #[test]
    fn each_tune_can_be_completed_and_returns_to_the_shelf() {
        for tune in TUNES {
            let mut g = game(Screen::Song(tune));
            for _ in tune.notes() {
                press_target(&mut g, 1.0);
            }
            assert!(g.dancing(), "{tune:?}");
            assert_eq!(g.target(), None);
            g.tick(1.0 + DANCE_LEN);
            assert_eq!(g.screen(), Screen::Shelf);
        }
    }

    #[test]
    fn a_wrong_key_sways_and_neither_advances_nor_resets() {
        let mut g = game(Screen::Song(Tune::Moon));
        press_target(&mut g, 0.0);
        g.press(Key::White(5), 1.0);
        assert_eq!(g.pos(), 1);
        assert!(g.swaying(5, 1.1) && !g.jumping(5, 1.1));
        assert!(!g.swaying(5, 1.0 + HIT_SECS));

        let mut g = game(Screen::Wake);
        press_target(&mut g, 0.0);
        g.press(Key::White(7), 1.0);
        assert!(g.is_awake(0) && !g.is_awake(7));
        assert_eq!(g.target(), Some(2));
    }

    /// The character lit by the last press, if any.
    fn lit_character(g: &Game, now: f64) -> Option<usize> {
        (0..CHARACTERS).find(|&i| g.lit(Key::White(i), now))
    }

    #[test]
    fn in_free_play_the_octave_of_the_notes_played_tells_the_c_apart() {
        let cases: [(&[u8], &[usize]); 6] = [
            (&[60, 72], &[0, 7]),
            (&[48, 60], &[0, 7]),
            (&[48, 60, 72, 60], &[0, 7, 7, 0]),
            (&[72, 60, 48], &[7, 0, 0]),
            (&[36, 48], &[0, 7]),
            (&[48, 62, 60], &[0, 1, 0]),
        ];
        for (notes, lit) in cases {
            let mut g = game(Screen::Free);
            for (i, (&note, &want)) in notes.iter().zip(lit).enumerate() {
                let now = i as f64;
                g.press_note(note, now);
                assert_eq!(lit_character(&g, now), Some(want), "{notes:?} at {i}");
            }
        }
    }

    #[test]
    fn keys_other_than_c_are_the_same_in_any_octave() {
        let g = game(Screen::Free);
        assert_eq!(g.key_for(40), Key::White(2));
        assert_eq!(g.key_for(61), Key::Black(0));
        assert_eq!(g.key_for(94), Key::Black(4));
    }

    #[test]
    fn a_song_takes_the_low_c_in_any_octave_and_the_one_above_is_the_small_one() {
        for low in [36, 48, 60, 72, 84] {
            let mut g = game(Screen::Song(Tune::Moon));
            g.press_note(low, 0.0);
            assert_eq!(g.pos(), 1, "{low}");
            assert!(g.lit(Key::White(0), 0.0), "{low}");

            g.press_note(low + 12, 1.0);
            assert_eq!(g.pos(), 1, "{low}");
            assert!(g.swaying(7, 1.0) && !g.swaying(0, 1.0), "{low}");

            g.press_note(low, 2.0);
            assert_eq!(g.pos(), 2, "{low}");
        }
    }

    #[test]
    fn waking_everyone_works_in_the_octave_the_child_plays_in() {
        for low in [36, 48, 60, 72] {
            let mut g = game(Screen::Wake);
            for i in WAKE_ORDER {
                g.press_note(low + SEMITONES[i], 0.0);
            }
            assert!((0..CHARACTERS).all(|i| g.is_awake(i)), "{low}");
            assert!(g.dancing(), "{low}");
        }

        // Before character 7 wakes, the low C sways 0 and wakes nobody new.
        let mut g = game(Screen::Wake);
        for i in WAKE_ORDER.into_iter().take(7) {
            g.press_note(60 + SEMITONES[i], 0.0);
        }
        let awake_before = (0..CHARACTERS).filter(|&i| g.is_awake(i)).count();
        g.press_note(60, 1.0);
        assert!(g.swaying(0, 1.0));
        assert_eq!(
            (0..CHARACTERS).filter(|&i| g.is_awake(i)).count(),
            awake_before
        );
        assert!(!g.is_awake(7) && !g.dancing());
    }

    #[test]
    fn a_wrong_note_does_not_move_the_octave() {
        let mut g = game(Screen::Song(Tune::Moon));
        g.press_note(50, 0.0);
        assert_eq!(g.pos(), 0);
        g.press_note(60, 1.0);
        assert_eq!(g.pos(), 1);
    }

    #[test]
    fn the_octave_is_forgotten_when_the_screen_changes() {
        let mut g = game(Screen::Free);
        g.press_note(48, 0.0);
        g.go(Screen::Song(Tune::Moon), 0.0);
        g.press_note(60, 0.0);
        assert_eq!(g.pos(), 1);
    }

    #[test]
    fn black_keys_light_up_but_never_advance() {
        for screen in [Screen::Free, Screen::Wake, Screen::Song(Tune::Moon)] {
            let mut g = game(screen);
            let target = g.target();
            g.press(Key::Black(2), 1.0);
            assert!(g.lit(Key::Black(2), 1.0), "{screen:?}");
            assert_eq!((g.target(), g.pos()), (target, 0));
            assert_eq!(g.sky().count(), 0);
        }
    }

    #[test]
    fn free_play_keeps_the_newest_characters_in_the_sky() {
        let mut g = game(Screen::Free);
        for i in 0..CHARACTERS {
            g.press(Key::White(i), 0.0);
        }
        assert_eq!(g.sky().collect::<Vec<_>>(), [7, 6, 5, 4, 3, 2]);
    }

    #[test]
    fn waking_everyone_makes_them_dance_then_sleep_again() {
        let mut g = game(Screen::Wake);
        for _ in 0..CHARACTERS {
            press_target(&mut g, 0.0);
        }
        assert!(g.dancing());
        assert!(g.jumping(0, DANCE_START + 0.01) && !g.jumping(1, DANCE_START + 0.01));
        assert!(g.jumping(1, DANCE_START + BEAT + 0.01));
        g.press(Key::Black(0), 1.0);
        assert!(!g.lit(Key::Black(0), 1.0), "no input while dancing");
        g.tick(DANCE_LEN);
        assert!(!g.dancing());
        assert_eq!(g.screen(), Screen::Wake);
        assert!((0..CHARACTERS).all(|i| !g.is_awake(i)));
    }

    #[test]
    fn dance_notes_sound_once_each_even_after_long_frames() {
        let mut g = game(Screen::Wake);
        for _ in 0..CHARACTERS {
            press_target(&mut g, 10.0);
        }
        assert!(g.tick(10.5).is_empty());
        assert_eq!(g.tick(10.0 + DANCE_START + 0.01), [0]);
        assert!(g.tick(10.0 + DANCE_START + 0.02).is_empty());
        assert_eq!(g.tick(10.0 + DANCE_START + 2.0 * BEAT + 0.01), [2, 4]);
        assert_eq!(g.tick(10.0 + DANCE_LEN + 1.0), [7, 4, 7]);
        assert!(!g.dancing());
        assert!(g.tick(20.0).is_empty());
    }

    #[test]
    fn sleep_waits_for_the_tune_but_not_beyond_the_grace() {
        let mut g = Game::new(0.0, 10);
        g.go(Screen::Song(Tune::Moon), 0.0);
        press_target(&mut g, 599.0);
        g.tick(600.0 + GRACE_SECS - 1.0);
        assert_eq!(g.screen(), Screen::Song(Tune::Moon));
        g.tick(600.0 + GRACE_SECS);
        assert_eq!(g.screen(), Screen::Asleep);
        g.press(Key::White(0), 800.0);
        assert!(!g.lit(Key::White(0), 800.0));

        g.restart_period(1000.0);
        assert_eq!(g.screen(), Screen::Home);
        g.tick(1599.0);
        assert_eq!(g.screen(), Screen::Home);
        g.tick(1600.0);
        assert_eq!(g.screen(), Screen::Asleep);
    }

    #[test]
    fn a_tune_that_ends_after_the_play_time_is_followed_by_sleep() {
        let mut g = Game::new(0.0, 10);
        g.go(Screen::Wake, 0.0);
        for _ in 0..CHARACTERS {
            press_target(&mut g, 601.0);
        }
        g.tick(602.0);
        assert!(g.dancing());
        g.tick(601.0 + DANCE_LEN);
        assert_eq!(g.screen(), Screen::Asleep);
    }

    #[test]
    fn no_limit_never_sleeps_and_a_new_limit_restarts_the_period() {
        let mut g = Game::new(0.0, 0);
        g.tick(1e9);
        assert_eq!(g.screen(), Screen::Home);
        g.set_limit(20, 1e9);
        g.tick(1e9 + 1199.0);
        assert_eq!(g.screen(), Screen::Home);
        g.tick(1e9 + 1200.0);
        assert_eq!(g.screen(), Screen::Asleep);
        g.set_limit(0, 2e9);
        assert_eq!(g.screen(), Screen::Home);
    }

    #[test]
    fn a_hold_fires_once_and_not_when_released_early() {
        let mut hold = Hold::default();
        assert!(!hold.update(true, 0.0));
        assert_eq!(hold.fraction(1.5), 0.5);
        assert!(!hold.update(false, 2.0));
        assert_eq!(hold.fraction(2.0), 0.0);
        assert!(!hold.update(true, 2.5));
        assert!(!hold.update(true, 5.0));
        assert!(hold.update(true, 5.5));
        assert!(!hold.update(true, 20.0));
        assert!(!hold.update(false, 21.0));
        assert!(!hold.update(true, 22.0));
        assert!(hold.update(true, 25.0));
    }

    #[test]
    fn a_held_lesson_sings_nothing_and_counts_no_wait() {
        // Listening starts again from its first note.
        let mut g = lesson(2);
        assert_eq!(g.tick(0.81), [0]);
        g.pause();
        assert!(g.tick(30.0).is_empty());
        g.resume(30.0);
        assert!(g.tick(30.7).is_empty());
        assert_eq!(g.tick(30.81), [0]);
        assert_eq!(g.tick(31.33), [1]);

        // With the light off, the four seconds start again.
        let mut now = 31.33;
        to_solo(&mut g, &mut now);
        g.pause();
        g.tick(now + 60.0);
        g.resume(now + 60.0);
        g.tick(now + 63.9);
        assert_eq!(g.target(), None);
        g.tick(now + 64.0);
        assert_eq!(g.target(), Some(0));

        // The ear stone sings the note that was due.
        let mut g = lesson(0);
        g.pause();
        assert!(g.tick(5.0).is_empty());
        g.resume(5.0);
        assert!(g.tick(5.7).is_empty());
        assert_eq!(g.tick(5.81), [0]);
        // With none due, nothing is sung.
        g.pause();
        g.resume(9.0);
        assert!(g.tick(60.0).is_empty());
    }

    /// Every stone open.
    fn lesson(stone: usize) -> Game {
        let mut game = Game::new(0.0, 0);
        game.set_marks([Mark::Alone; STONES]);
        game.go(Screen::Lesson(stone), 0.0);
        game
    }

    fn phase(g: &Game) -> Phase {
        g.lesson().expect("a lesson").phase()
    }

    fn played(g: &Game) -> usize {
        g.lesson().expect("a lesson").pos()
    }

    fn asked(g: &Game) -> Option<usize> {
        g.lesson().and_then(Lesson::target)
    }

    /// Tick in small steps until the keys count.
    fn wait_turn(g: &mut Game, now: &mut f64) -> Vec<usize> {
        let mut sung = Vec::new();
        while asked(g).is_none() {
            *now += 0.1;
            assert!(*now < 1000.0);
            sung.extend(g.tick(*now));
        }
        sung
    }

    /// Play the right keys until the stone ends, waiting for each turn.
    fn finish(g: &mut Game, now: &mut f64) {
        while !g.dancing() {
            wait_turn(g, now);
            let note = asked(g).expect("a note");
            g.press(Key::White(note), *now);
        }
    }

    /// Play the Light part and stop at the start of Solo.
    fn to_solo(g: &mut Game, now: &mut f64) {
        wait_turn(g, now);
        while phase(g) == Phase::Light {
            match asked(g) {
                Some(note) => {
                    g.press(Key::White(note), *now);
                }
                None => {
                    *now += 0.1;
                    g.tick(*now);
                }
            }
        }
        assert_eq!(phase(g), Phase::Solo);
    }

    #[test]
    fn every_stone_alone_earns_a_star_and_opens_the_next() {
        let mut g = Game::new(0.0, 0);
        g.go(Screen::Path, 0.0);
        let mut now = 0.0;
        let mut marks = [Mark::NotYet; STONES];
        for stone in 0..STONES {
            assert_eq!(g.walker(), stone);
            g.go(Screen::Lesson(stone), now);
            finish(&mut g, &mut now);
            marks[stone] = Mark::Alone;
            assert_eq!(g.take_marks_changed(), Some(marks), "{stone}");
            assert_eq!(g.take_marks_changed(), None);
            assert_eq!(g.walker(), (stone + 1).min(STONES - 1));
            now += DANCE_LEN + 0.1;
            g.tick(now);
            assert_eq!(g.screen(), Screen::Path);
            assert!(g.lesson().is_none());
        }
    }

    #[test]
    fn every_stone_with_help_earns_a_plain_mark_and_still_opens_the_next() {
        let mut g = Game::new(0.0, 0);
        let mut now = 0.0;
        let mut marks = [Mark::NotYet; STONES];
        for stone in 0..STONES {
            assert!(!g.is_open(stone + 1));
            g.go(Screen::Lesson(stone), now);
            if stone == 0 {
                wait_turn(&mut g, &mut now);
            } else {
                to_solo(&mut g, &mut now);
            }
            g.press(Key::White(5), now);
            finish(&mut g, &mut now);
            marks[stone] = Mark::Helped;
            assert_eq!(g.take_marks_changed(), Some(marks), "{stone}");
        }
        assert!((0..STONES).all(|stone| g.is_open(stone)));
    }

    #[test]
    fn closed_stones_do_nothing() {
        let mut g = Game::new(0.0, 0);
        g.go(Screen::Path, 0.0);
        for stone in [1, 5, STONES] {
            g.go(Screen::Lesson(stone), 0.0);
            assert_eq!(g.screen(), Screen::Path, "{stone}");
            assert!(g.lesson().is_none());
        }
        g.press(Key::White(0), 0.0);
        assert!(!g.lit(Key::White(0), 0.0));
    }

    #[test]
    fn the_walker_stands_at_the_first_stone_without_a_mark() {
        let mut g = Game::new(0.0, 0);
        let mut marks = [Mark::NotYet; STONES];
        marks[..2].fill(Mark::Helped);
        g.set_marks(marks);
        assert_eq!(g.walker(), 2);
        g.set_marks([Mark::Alone; STONES]);
        assert_eq!(g.walker(), STONES - 1);
    }

    #[test]
    fn marks_never_go_down() {
        let mut g = lesson(1);
        let mut now = 0.0;
        to_solo(&mut g, &mut now);
        g.press(Key::White(5), now);
        finish(&mut g, &mut now);
        assert_eq!(g.marks()[1], Mark::Alone);
        assert_eq!(g.take_marks_changed(), None);
    }

    #[test]
    fn the_light_comes_back_after_a_wait_or_a_wrong_key_and_goes_after_the_right_one() {
        let mut g = lesson(2);
        let mut now = 0.0;
        to_solo(&mut g, &mut now);
        assert_eq!(g.target(), None);
        g.tick(now + 3.9);
        assert_eq!(g.target(), None);
        g.tick(now + 4.0);
        assert_eq!(g.target(), Some(0));
        g.press(Key::White(0), now + 5.0);
        assert_eq!(g.target(), None);

        g.press(Key::White(6), now + 5.5);
        assert!(g.swaying(6, now + 5.6));
        assert_eq!((g.target(), played(&g)), (Some(1), 1));
        g.press(Key::White(1), now + 6.0);
        assert_eq!(g.target(), None);
        g.tick(now + 9.9);
        assert_eq!(g.target(), None);
        g.tick(now + 10.0);
        assert_eq!(g.target(), Some(2));
    }

    #[test]
    fn with_the_light_on_nothing_counts_as_help() {
        let mut g = lesson(2);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        assert_eq!((phase(&g), g.target()), (Phase::Light, Some(0)));
        g.press(Key::White(5), now);
        now += 30.0;
        g.tick(now);
        assert_eq!(phase(&g), Phase::Light);
        to_solo(&mut g, &mut now);
        assert_eq!(g.target(), None);
        assert_eq!(g.lesson().map(Lesson::mark), Some(Mark::Alone));
    }

    #[test]
    fn the_pause_after_the_light_ignores_keys() {
        let mut g = lesson(1);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        for _ in 0..3 {
            g.press(Key::White(0), now);
        }
        g.press(Key::White(5), now + 0.5);
        assert!(!g.swaying(5, now + 0.5));
        g.tick(now + 0.89);
        assert_eq!(phase(&g), Phase::Light);
        g.tick(now + 0.91);
        assert_eq!((phase(&g), played(&g)), (Phase::Solo, 0));
    }

    #[test]
    fn a_lesson_sings_in_time_and_ignores_keys_meanwhile() {
        let mut g = lesson(2);
        assert!(g.tick(0.79).is_empty());
        assert_eq!(g.tick(0.81), [0]);
        assert!(g.jumping(0, 0.82) && g.lit(Key::White(0), 0.82));
        g.press(Key::White(0), 0.9);
        g.press(Key::White(5), 0.9);
        g.press(Key::Black(0), 0.9);
        assert!(!g.swaying(5, 0.9) && !g.lit(Key::Black(0), 0.9));
        assert_eq!(g.tick(1.33), [1]);
        assert_eq!(g.tick(1.85), [2]);
        g.tick(2.73);
        assert_eq!(phase(&g), Phase::Listen);
        g.tick(2.75);
        assert_eq!((phase(&g), played(&g)), (Phase::Light, 0));
    }

    #[test]
    fn lesson_notes_sound_once_each_even_after_a_long_frame() {
        let mut g = lesson(5);
        assert_eq!(g.tick(60.0), Tune::Moon.notes());
        assert!(g.tick(61.0).is_empty());
        assert_eq!(phase(&g), Phase::Light);
    }

    #[test]
    fn the_hidden_note_never_shows() {
        let mut g = lesson(0);
        let mut now = 0.0;
        for note in [0, 7, 7, 0] {
            // A key still lit or a character still swaying does not overlap the note.
            assert_eq!(wait_turn(&mut g, &mut now), [note]);
            for i in 0..CHARACTERS {
                assert!(!g.jumping(i, now) && !g.swaying(i, now));
                assert!(!g.lit(Key::White(i), now));
            }
            assert_eq!(g.target(), None);
            g.press(Key::White(3), now);
            assert_eq!(g.target(), None);
            assert_eq!(g.tick(now + 0.91), [note]);
            assert!(!g.swaying(3, now + 0.91));
            now += 1.0;
            g.tick(now + 30.0);
            assert_eq!(g.target(), None);
            g.press(Key::White(note), now);
        }
        assert!(g.dancing());
    }

    #[test]
    fn the_ear_stone_waits_before_each_note() {
        let mut g = lesson(0);
        g.press(Key::White(3), 0.5);
        assert!(!g.swaying(3, 0.5));
        assert!(g.tick(0.79).is_empty());
        assert_eq!(g.tick(0.8), [0]);
        g.press(Key::White(0), 2.0);
        g.press(Key::White(7), 2.1);
        assert_eq!(played(&g), 1);
        assert!(g.tick(2.99).is_empty());
        assert_eq!(g.tick(3.0), [7]);
        // A right answer before the note is sung again still counts.
        g.press(Key::White(0), 4.0);
        g.press(Key::White(7), 4.5);
        assert_eq!(played(&g), 2);
        assert!(g.tick(4.9).is_empty());
        assert_eq!(g.tick(5.5), [7]);
    }

    #[test]
    fn a_c_tells_low_from_high_on_the_ear_stone_and_the_first_c_asked_for_is_any_octave() {
        let mut g = lesson(0);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        for note in [36, 48, 60] {
            assert_eq!(g.key_for(note), Key::White(0), "{note}");
        }
        for note in [72, 84] {
            assert_eq!(g.key_for(note), Key::White(7), "{note}");
        }
        let mut g = lesson(1);
        let mut now = 0.0;
        to_solo(&mut g, &mut now);
        assert_eq!(g.target(), None);
        for note in [36, 60, 72, 96] {
            assert_eq!(g.key_for(note), Key::White(0), "{note}");
        }
    }

    #[test]
    fn on_the_ear_stone_the_low_c_then_the_small_one_both_count() {
        let mut g = lesson(0);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        g.press_note(48, now);
        assert_eq!(played(&g), 1);
        wait_turn(&mut g, &mut now);
        g.press_note(60, now);
        assert_eq!(played(&g), 2);
    }

    #[test]
    fn replay_goes_back_to_listening_and_keeps_the_help_had() {
        // While listening.
        let mut g = lesson(2);
        assert_eq!(g.tick(0.81), [0]);
        g.replay(1.0);
        assert!(!g.lit(Key::White(0), 1.0));
        assert!(g.tick(1.7).is_empty());
        assert_eq!(g.tick(1.81), [0]);
        // With the light.
        let mut now = 1.81;
        wait_turn(&mut g, &mut now);
        g.press(Key::White(0), now);
        g.replay(now);
        assert_eq!((phase(&g), played(&g)), (Phase::Listen, 0));
        assert_eq!(g.lesson().map(Lesson::mark), Some(Mark::Alone));
        // Without it, after help.
        to_solo(&mut g, &mut now);
        g.press(Key::White(5), now);
        g.replay(now);
        assert_eq!(phase(&g), Phase::Listen);
        to_solo(&mut g, &mut now);
        assert_eq!(g.target(), None);
        assert_eq!(g.lesson().map(Lesson::mark), Some(Mark::Helped));
        // On the ear stone, the same note again.
        let mut g = lesson(0);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        g.press(Key::White(0), now);
        wait_turn(&mut g, &mut now);
        g.replay(now);
        assert_eq!(g.tick(now), [7]);
        assert_eq!(played(&g), 1);
        assert_eq!(g.lesson().map(Lesson::mark), Some(Mark::Alone));
    }

    #[test]
    fn leaving_mid_lesson_keeps_the_marks_and_forgets_the_lesson() {
        let mut g = Game::new(0.0, 0);
        let mut marks = [Mark::NotYet; STONES];
        marks[0] = Mark::Alone;
        g.set_marks(marks);
        g.go(Screen::Lesson(1), 0.0);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        g.press(Key::White(0), now);
        g.go(Screen::Path, now);
        assert!(g.lesson().is_none());
        assert_eq!((g.marks(), g.walker()), (marks, 1));
        assert_eq!(g.take_marks_changed(), None);
        g.go(Screen::Lesson(1), now);
        assert_eq!((phase(&g), played(&g)), (Phase::Listen, 0));
    }

    #[test]
    fn sleep_waits_for_a_lesson_with_progress_but_not_beyond_the_grace() {
        let mut g = Game::new(0.0, 10);
        g.go(Screen::Lesson(0), 599.0);
        g.tick(599.9);
        g.tick(600.0);
        assert_eq!(g.screen(), Screen::Asleep, "nothing played yet");
        assert!(g.lesson().is_none());

        let mut g = Game::new(0.0, 10);
        g.go(Screen::Lesson(0), 590.0);
        let mut now = 590.0;
        wait_turn(&mut g, &mut now);
        g.press(Key::White(0), now);
        g.tick(600.0 + GRACE_SECS - 1.0);
        assert_eq!(g.screen(), Screen::Lesson(0));
        assert!(g.tick(600.0 + GRACE_SECS).is_empty());
        assert_eq!(g.screen(), Screen::Asleep);
        assert!(g.lesson().is_none());
    }

    fn pack(kind: PackKind, stones: &[(Activity, &[u8])]) -> Pack {
        Pack {
            format: kids_pack::FORMAT,
            id: "abcd-1234".into(),
            kind,
            title: "Au clair de la lune".into(),
            age: 4,
            picture: Picture::Moon,
            stones: stones
                .iter()
                .enumerate()
                .map(|(i, &(activity, notes))| kids_pack::Stone {
                    id: 10 + i as u32,
                    activity,
                    notes: notes.to_vec(),
                })
                .collect(),
        }
    }

    fn play_pack(key: &str, kind: PackKind, stones: &[(Activity, &[u8])]) -> PlayPack {
        PlayPack::new(key.into(), &pack(kind, stones), &BTreeMap::new())
    }

    /// A game on the first stone of a single pack.
    fn on_stone(activity: Activity, notes: &[u8]) -> Game {
        let mut g = Game::new(0.0, 0);
        g.set_packs(
            vec![play_pack("aaaaaaaa", PackKind::Game, &[(activity, notes)])],
            0.0,
        );
        g.go(Screen::PackStone { pack: 0, stone: 0 }, 0.0);
        g
    }

    #[test]
    fn a_light_stone_is_one_lit_pass_and_earns_a_star() {
        let mut g = on_stone(Activity::Light, &[2, 4, 2]);
        assert!(g.tick(5.0).is_empty(), "nothing is sung first");
        assert_eq!(g.target(), Some(2));
        g.press(Key::White(5), 0.0);
        assert!(g.swaying(5, 0.1));
        g.tick(60.0);
        assert_eq!(g.target(), Some(2), "the light stays");
        for note in [2, 4, 2] {
            assert_eq!(g.target(), Some(note));
            g.press(Key::White(note), 1.0);
        }
        assert!(g.dancing());
        assert_eq!(
            g.take_pack_mark(),
            Some(("aaaaaaaa".into(), 10, Mark::Alone))
        );
        assert_eq!(g.take_pack_mark(), None);
        g.tick(1.0 + DANCE_LEN);
        assert_eq!(g.screen(), Screen::Packs);
        assert!(g.packs()[0].all_alone());
    }

    #[test]
    fn a_wake_stone_wakes_each_character_it_plays() {
        let mut g = on_stone(Activity::Wake, &[4, 0, 7]);
        assert_eq!(g.lesson().map(Lesson::played), Some(&[][..]));
        g.press(Key::White(4), 0.0);
        assert_eq!(g.lesson().map(Lesson::played), Some(&[4][..]));
        assert_eq!(g.target(), Some(0), "the low C is lit");
        // The light asks for the low C first, so a C in any octave is the tall one.
        assert_eq!(g.key_for(84), Key::White(0));
        g.press_note(48, 0.0);
        g.press_note(60, 0.0);
        assert!(g.dancing());
    }

    #[test]
    fn a_pack_ear_stone_with_one_c_takes_any_c_for_it() {
        for (notes, want) in [(&[0, 2][..], 0), (&[7, 2], 7), (&[2, 4], 0)] {
            let g = on_stone(Activity::Ear, notes);
            for note in [0, 36, 60, 72, 96] {
                assert_eq!(g.key_for(note), Key::White(want), "{notes:?} {note}");
            }
        }
        // Both Cs on the stone: the octave tells them apart, as on the built-in one.
        let g = on_stone(Activity::Ear, &[0, 7]);
        assert_eq!(g.key_for(72), Key::White(7));
        assert_eq!(lesson(0).key_for(72), Key::White(7));
        let mut g = on_stone(Activity::Ear, &[7, 2]);
        let mut now = 0.0;
        wait_turn(&mut g, &mut now);
        g.press_note(0, now);
        assert_eq!(played(&g), 1);
    }

    #[test]
    fn a_pack_learn_stone_listens_lights_then_hides() {
        let mut g = on_stone(Activity::Learn, &[0, 1]);
        let mut now = 0.0;
        assert_eq!(wait_turn(&mut g, &mut now), [0, 1]);
        to_solo(&mut g, &mut now);
        assert_eq!(g.target(), None);
        finish(&mut g, &mut now);
        assert_eq!(
            g.take_pack_mark(),
            Some(("aaaaaaaa".into(), 10, Mark::Alone))
        );
    }

    #[test]
    fn a_pack_ear_stone_hides_the_note_and_remembers_help() {
        let mut g = on_stone(Activity::Ear, &[2, 4]);
        let mut now = 0.0;
        assert_eq!(wait_turn(&mut g, &mut now), [2]);
        assert_eq!(g.target(), None);
        g.press(Key::White(5), now);
        finish(&mut g, &mut now);
        assert_eq!(
            g.take_pack_mark(),
            Some(("aaaaaaaa".into(), 10, Mark::Helped))
        );
    }

    #[test]
    fn a_course_opens_stone_by_stone_and_keeps_the_better_mark() {
        let stones: &[(Activity, &[u8])] = &[(Activity::Light, &[1]), (Activity::Light, &[2])];
        let mut marks = BTreeMap::new();
        let course = PlayPack::new("aaaaaaaa".into(), &pack(PackKind::Course, stones), &marks);
        let mut g = Game::new(0.0, 0);
        g.set_packs(vec![course], 0.0);
        g.go(Screen::PackPath(0), 0.0);
        g.go(Screen::PackStone { pack: 0, stone: 1 }, 0.0);
        assert_eq!(g.screen(), Screen::PackPath(0), "closed");
        assert_eq!(g.packs()[0].walker(), 0);
        g.go(Screen::PackStone { pack: 0, stone: 0 }, 0.0);
        press_target(&mut g, 0.0);
        g.tick(DANCE_LEN);
        assert_eq!(g.screen(), Screen::PackPath(0), "back to the path");
        assert_eq!(g.packs()[0].walker(), 1);
        assert!(g.packs()[0].is_open(1) && !g.packs()[0].all_alone());
        // Played again, the mark it has is not saved twice.
        assert!(g.take_pack_mark().is_some());
        g.go(Screen::PackStone { pack: 0, stone: 0 }, 9.0);
        press_target(&mut g, 9.0);
        assert_eq!(g.take_pack_mark(), None);

        marks.insert(10, Mark::Alone);
        marks.insert(99, Mark::Alone);
        let again = PlayPack::new("aaaaaaaa".into(), &pack(PackKind::Course, stones), &marks);
        assert_eq!(again.marks, [Mark::Alone, Mark::NotYet]);
    }

    #[test]
    fn packs_that_are_not_there_cannot_be_gone_to() {
        let mut g = Game::new(0.0, 0);
        for screen in [
            Screen::Packs,
            Screen::PackPath(0),
            Screen::PackStone { pack: 0, stone: 0 },
        ] {
            g.go(screen, 0.0);
            assert_eq!(g.screen(), Screen::Home, "{screen:?}");
        }
    }

    #[test]
    fn a_pack_taken_away_leaves_its_screen_and_the_others_are_followed() {
        let stones: &[(Activity, &[u8])] = &[(Activity::Light, &[1, 2])];
        let a = play_pack("aaaaaaaa", PackKind::Course, stones);
        let b = play_pack("bbbbbbbb", PackKind::Course, stones);
        let mut g = Game::new(0.0, 0);
        g.set_packs(vec![a.clone(), b.clone()], 0.0);
        g.go(Screen::PackStone { pack: 1, stone: 0 }, 0.0);
        press_target(&mut g, 0.0);
        g.set_packs(vec![b.clone()], 1.0);
        assert_eq!(g.screen(), Screen::PackStone { pack: 0, stone: 0 });
        assert_eq!(g.lesson().map(Lesson::pos), Some(1), "still playing");
        g.set_packs(vec![a], 2.0);
        assert_eq!(g.screen(), Screen::Packs);
        assert!(g.lesson().is_none());
        g.set_packs(Vec::new(), 3.0);
        assert_eq!(g.screen(), Screen::Home);
        g.set_packs(vec![b], 4.0);
        g.go(Screen::PackPath(0), 4.0);
        g.set_packs(Vec::new(), 5.0);
        assert_eq!(g.screen(), Screen::Home);
    }

    #[test]
    fn the_shelf_has_pages_of_six() {
        let stones: &[(Activity, &[u8])] = &[(Activity::Light, &[1])];
        let packs: Vec<PlayPack> = (0..7)
            .map(|i| play_pack(&format!("pack-{i:04}"), PackKind::Game, stones))
            .collect();
        let mut g = Game::new(0.0, 0);
        g.set_packs(packs.clone(), 0.0);
        assert_eq!((g.pages(), g.page()), (2, 0));
        g.turn_page(false);
        g.turn_page(true);
        g.turn_page(true);
        assert_eq!(g.page(), 1);
        g.set_packs(packs[..6].to_vec(), 0.0);
        assert_eq!((g.pages(), g.page()), (1, 0));
    }

    #[test]
    fn sleep_waits_for_a_pack_stone_with_progress() {
        let mut g = Game::new(0.0, 10);
        g.set_packs(
            vec![play_pack(
                "aaaaaaaa",
                PackKind::Game,
                &[(Activity::Wake, &[1, 2])],
            )],
            0.0,
        );
        g.go(Screen::PackStone { pack: 0, stone: 0 }, 599.0);
        press_target(&mut g, 599.0);
        g.tick(600.0 + GRACE_SECS - 1.0);
        assert_eq!(g.screen(), Screen::PackStone { pack: 0, stone: 0 });
        g.tick(600.0 + GRACE_SECS);
        assert_eq!(g.screen(), Screen::Asleep);
    }
}
