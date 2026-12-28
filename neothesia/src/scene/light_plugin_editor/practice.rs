//! "Try it": a small song that waits for one note at a time, as a song in wait mode does.

use light_plugins::{KeyEvent, KeyState};

use super::keys::{Keys, Source, hand_colour, key_name, left_of};

/// Ode to Joy (public domain), melody with a few low notes for the left hand.
pub const SONG: [u8; 18] = [
    64, 64, 65, 67, 48, 67, 65, 64, 62, 55, 60, 60, 62, 64, 48, 64, 62, 62,
];

#[derive(Clone, Debug, Default)]
pub struct Practice {
    at: usize,
    pub keys: Keys,
}

impl Practice {
    /// The note the song waits for.
    pub fn expected(&self) -> u8 {
        SONG[self.at]
    }

    pub fn press(&mut self, source: Source, key: u8) {
        let right = key == self.expected();
        self.keys.press(source, key, right);
    }

    /// The song moves on when the right key is let go.
    pub fn release(&mut self, source: &Source, key: u8) {
        let expected = self.expected();
        let passed = |h: &super::keys::Held| h.right && h.key == expected;
        if self.keys.release(source, key).is_some_and(|h| passed(&h)) {
            self.at = (self.at + 1) % SONG.len();
            // Whoever else still holds it has had their turn.
            let others: Vec<_> = self
                .keys
                .held()
                .iter()
                .filter(|h| passed(h))
                .cloned()
                .collect();
            for h in others {
                self.keys.release(&h.source, h.key);
                self.keys.press(h.source, h.key, false);
            }
        }
    }

    /// What is happening to the keys, as the game would tell the rules.
    pub fn events(&self) -> Vec<KeyEvent> {
        let event = |key: u8, state| KeyEvent {
            key,
            state,
            left: left_of(key),
            colour: hand_colour(left_of(key)),
        };
        self.keys
            .held()
            .iter()
            .map(|h| {
                let state = if h.right {
                    KeyState::Right
                } else {
                    KeyState::Wrong
                };
                event(h.key, state)
            })
            // The note sounds on in the song while it is played, as in the game.
            .chain(Some(event(self.expected(), KeyState::Waiting)))
            .collect()
    }

    /// What the song is doing.
    pub fn line(&self) -> String {
        format!(
            "Ode to Joy is waiting for {}. Press it, or press another key.",
            key_name(self.expected())
        )
    }

    /// What the player is doing.
    pub fn said(&self) -> String {
        match self.keys.held().last() {
            None => "A rule lights up when it is at work".into(),
            Some(h) => format!(
                "You play {}, {}",
                key_name(h.key),
                if h.right {
                    "the right note"
                } else {
                    "a wrong note"
                }
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn states(p: &Practice) -> Vec<(u8, KeyState, bool)> {
        p.events()
            .iter()
            .map(|e| (e.key, e.state, e.left))
            .collect()
    }

    #[test]
    fn it_waits_for_the_first_note() {
        let p = Practice::default();
        assert_eq!(p.expected(), 64);
        assert_eq!(states(&p), [(64, KeyState::Waiting, false)]);
        assert_eq!(
            p.line(),
            "Ode to Joy is waiting for E4. Press it, or press another key."
        );
        assert_eq!(p.said(), "A rule lights up when it is at work");
    }

    #[test]
    fn the_right_note_still_sounds_as_a_note_and_the_song_moves_on_at_release() {
        let mut p = Practice::default();
        p.press(Source::Screen, 64);
        assert_eq!(
            states(&p),
            [(64, KeyState::Right, false), (64, KeyState::Waiting, false)]
        );
        assert_eq!(p.said(), "You play E4, the right note");
        assert_eq!(p.expected(), 64, "not before it is let go");
        p.release(&Source::Screen, 64);
        assert_eq!(states(&p), [(64, KeyState::Waiting, false)]);
        // The second E, then F.
        p.press(Source::Screen, 64);
        p.release(&Source::Screen, 64);
        assert_eq!(p.expected(), 65);
    }

    #[test]
    fn a_wrong_note_does_not_move_the_song() {
        let mut p = Practice::default();
        p.press(Source::Screen, 50);
        assert_eq!(
            states(&p),
            [(50, KeyState::Wrong, true), (64, KeyState::Waiting, false)]
        );
        assert_eq!(p.said(), "You play D3, a wrong note");
        p.release(&Source::Screen, 50);
        assert_eq!(p.expected(), 64);
    }

    #[test]
    fn it_loops_and_low_notes_are_the_left_hand() {
        let mut p = Practice::default();
        for (i, &note) in SONG.iter().enumerate() {
            assert_eq!(p.expected(), note, "{i}");
            assert_eq!(states(&p)[0].2, note < 60);
            p.press(Source::Screen, note);
            p.release(&Source::Screen, note);
        }
        assert_eq!(p.expected(), SONG[0]);
    }

    #[test]
    fn one_note_is_passed_once_however_many_hold_it() {
        let mut p = Practice::default();
        let a = Source::Device(::devices::DeviceId("A".into()));
        p.press(a.clone(), 64);
        p.press(Source::Screen, 64);
        p.release(&a, 64);
        p.release(&Source::Screen, 64);
        assert_eq!(p.expected(), 64, "the second E is still waiting");
        p.press(Source::Screen, 64);
        p.release(&Source::Screen, 64);
        assert_eq!(p.expected(), 65);
    }

    #[test]
    fn keys_dropped_without_a_release_do_not_move_the_song() {
        let mut p = Practice::default();
        p.press(Source::Screen, 64);
        p.keys.release_all();
        assert_eq!(p.expected(), 64);
    }
}
