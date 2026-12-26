//! The rules of kids mode: no drawing, and time is passed in as seconds.

use std::collections::VecDeque;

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
    Asleep,
}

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

    /// Change screen, forgetting all progress.
    pub fn go(&mut self, screen: Screen, _now: f64) {
        self.screen = screen;
        self.awake = [false; CHARACTERS];
        self.pos = 0;
        self.sky.clear();
        self.hit = None;
        self.sway = None;
        self.dance = None;
        self.danced = 0;
    }

    /// The character to press next.
    pub fn target(&self) -> Option<usize> {
        if self.dancing() {
            return None;
        }
        match self.screen {
            Screen::Wake => WAKE_ORDER.into_iter().find(|&i| !self.awake[i]),
            Screen::Song(tune) => tune.notes().get(self.pos).copied(),
            _ => None,
        }
    }

    /// The key a MIDI note stands for, in any octave. A C is whichever C is asked for.
    pub fn key_for(&self, note: u8) -> Key {
        let pc = note % 12;
        if let Some(black) = BLACKS.iter().position(|&(_, semitone)| semitone == pc) {
            return Key::Black(black);
        }
        if pc == 0 {
            return Key::White(match self.target() {
                Some(c @ (0 | 7)) => c,
                _ if note >= BASE_NOTE + 12 => 7,
                _ => 0,
            });
        }
        let white = SEMITONES.iter().position(|&semitone| semitone == pc);
        Key::White(white.expect("every pitch class is a black or a white key"))
    }

    pub fn press(&mut self, key: Key, now: f64) {
        if self.dancing() || matches!(self.screen, Screen::Home | Screen::Shelf | Screen::Asleep) {
            return;
        }
        let white = match key {
            Key::White(i) if self.screen != Screen::Free => i,
            _ => {
                self.hit = Some((key, now));
                if let Key::White(i) = key {
                    self.sky.push_front(i);
                    self.sky.truncate(SKY);
                }
                return;
            }
        };
        if self.target() != Some(white) {
            self.sway = Some((white, now));
            return;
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
    }

    /// Move time on. Returns the characters whose note the dance must sound now.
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
            if t >= DANCE_LEN {
                match self.screen {
                    Screen::Song(_) => self.go(Screen::Shelf, now),
                    screen => self.go(screen, now),
                }
            }
        }
        if let Some(limit) = self.limit
            && self.screen != Screen::Asleep
        {
            let over = now - self.period_start - limit;
            let busy = self.dancing()
                || (self.screen == Screen::Wake && self.awake.contains(&true))
                || (matches!(self.screen, Screen::Song(_)) && self.pos > 0);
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

    #[test]
    fn a_c_in_any_octave_is_the_c_asked_for() {
        let mut g = game(Screen::Wake);
        assert_eq!(g.target(), Some(0));
        for note in [36, 60, 72, 96] {
            assert_eq!(g.key_for(note), Key::White(0), "{note}");
        }
        while g.target() != Some(7) {
            press_target(&mut g, 0.0);
        }
        for note in [36, 60, 72] {
            assert_eq!(g.key_for(note), Key::White(7), "{note}");
        }
        // With no C asked for, the octave decides.
        let g = game(Screen::Free);
        assert_eq!(g.key_for(48), Key::White(0));
        assert_eq!(g.key_for(72), Key::White(7));
        assert_eq!(g.key_for(40), Key::White(2));
        assert_eq!(g.key_for(61), Key::Black(0));
        assert_eq!(g.key_for(94), Key::Black(4));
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
}
