//! "If ... then ..." rules: what is lit when. The body of a plug-in says how.

use serde::{Deserialize, Serialize};

use crate::model::Rgb;

pub const MAX_RULES: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum When {
    /// A note is waiting for the player.
    Waiting,
    Right,
    Wrong,
    /// Any press, judged or not.
    Press,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleHand {
    Any,
    Right,
    Left,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum What {
    Key,
    /// The key in every octave.
    Octaves,
    Every,
    /// Keep the key dark.
    Dark,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RuleColour {
    /// The colour of the hand the key belongs to.
    Hand,
    Fixed(Rgb),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rule {
    pub when: When,
    pub hand: RuleHand,
    pub what: What,
    pub colour: RuleColour,
}

/// What is happening to one key. A right or wrong key is also a press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyState {
    Waiting,
    Right,
    Wrong,
    /// Pressed, but neither right nor wrong.
    Pressed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyEvent {
    pub key: u8,
    pub state: KeyState,
    pub left: bool,
    /// The colour of its hand.
    pub colour: Rgb,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Applied {
    pub lit: [Option<Rgb>; 128],
    /// For each rule, whether it decided at least one key.
    pub fired: Vec<bool>,
}

/// What plug-ins did before there were rules: the waiting notes, in their hand's colour.
pub fn default_rules() -> Vec<Rule> {
    vec![Rule {
        when: When::Waiting,
        hand: RuleHand::Any,
        what: What::Key,
        colour: RuleColour::Hand,
    }]
}

/// The rules of a new plug-in. With one colour, right and wrong would look the same.
pub fn starting_rules(one_colour: bool) -> Vec<Rule> {
    let press = |when, colour| Rule {
        when,
        hand: RuleHand::Any,
        what: What::Key,
        colour: RuleColour::Fixed(colour),
    };
    let mut rules = if one_colour {
        Vec::new()
    } else {
        vec![
            press(When::Right, [0x30, 0xD1, 0x58]),
            press(When::Wrong, [0xFF, 0x3B, 0x30]),
        ]
    };
    rules.extend(default_rules());
    rules
}

impl Rule {
    fn matches(&self, event: &KeyEvent) -> bool {
        let when = match self.when {
            When::Waiting => event.state == KeyState::Waiting,
            When::Right => event.state == KeyState::Right,
            When::Wrong => event.state == KeyState::Wrong,
            When::Press => event.state != KeyState::Waiting,
        };
        let hand = match self.hand {
            RuleHand::Any => true,
            RuleHand::Right => !event.left,
            RuleHand::Left => event.left,
        };
        when && hand
    }
}

/// What every key shows. The rules are in order of priority: a key is decided by the first
/// rule that reaches it.
pub fn apply(rules: &[Rule], events: &[KeyEvent]) -> Applied {
    let mut decided = [false; 128];
    let mut lit = [None; 128];
    let mut fired = vec![false; rules.len()];
    for (rule, fired) in rules.iter().zip(&mut fired) {
        for event in events.iter().filter(|e| rule.matches(e)) {
            let colour = match (rule.what, rule.colour) {
                (What::Dark, _) => None,
                (_, RuleColour::Hand) => Some(event.colour),
                (_, RuleColour::Fixed(c)) => Some(c),
            };
            let key = usize::from(event.key);
            for k in 0..128 {
                let reached = match rule.what {
                    What::Key | What::Dark => k == key,
                    What::Octaves => k % 12 == key % 12,
                    What::Every => true,
                };
                if reached && !decided[k] {
                    decided[k] = true;
                    lit[k] = colour;
                    *fired = true;
                }
            }
        }
    }
    Applied { lit, fired }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAND: Rgb = [1, 2, 3];
    const BLUE: Rgb = [0, 0, 255];
    const RED: Rgb = [255, 0, 0];

    fn event(key: u8, state: KeyState) -> KeyEvent {
        KeyEvent {
            key,
            state,
            left: key < 60,
            colour: HAND,
        }
    }

    fn rule(when: When, hand: RuleHand, what: What, colour: RuleColour) -> Rule {
        Rule {
            when,
            hand,
            what,
            colour,
        }
    }

    fn keys(applied: &Applied) -> Vec<u8> {
        (0..128u8)
            .filter(|&k| applied.lit[usize::from(k)].is_some())
            .collect()
    }

    #[test]
    fn each_when_matches_its_states_and_press_matches_all_presses() {
        use KeyState as S;
        let all = [
            event(60, S::Waiting),
            event(61, S::Right),
            event(62, S::Wrong),
            event(63, S::Pressed),
        ];
        for (when, expected) in [
            (When::Waiting, vec![60]),
            (When::Right, vec![61]),
            (When::Wrong, vec![62]),
            (When::Press, vec![61, 62, 63]),
        ] {
            let r = rule(when, RuleHand::Any, What::Key, RuleColour::Hand);
            let applied = apply(&[r], &all);
            assert_eq!(keys(&applied), expected, "{when:?}");
            assert_eq!(applied.fired, [true]);
        }
    }

    #[test]
    fn the_hand_must_fit() {
        let events = [event(40, KeyState::Waiting), event(70, KeyState::Waiting)];
        for (hand, expected) in [
            (RuleHand::Any, vec![40, 70]),
            (RuleHand::Left, vec![40]),
            (RuleHand::Right, vec![70]),
        ] {
            let r = rule(When::Waiting, hand, What::Key, RuleColour::Hand);
            assert_eq!(keys(&apply(&[r], &events)), expected, "{hand:?}");
        }
    }

    #[test]
    fn the_higher_rule_wins_and_a_beaten_rule_has_not_fired() {
        let events = [event(60, KeyState::Waiting), event(60, KeyState::Right)];
        let right = rule(
            When::Right,
            RuleHand::Any,
            What::Key,
            RuleColour::Fixed(BLUE),
        );
        let waiting = rule(When::Waiting, RuleHand::Any, What::Key, RuleColour::Hand);
        let a = apply(&[right, waiting], &events);
        assert_eq!(a.lit[60], Some(BLUE));
        assert_eq!(a.fired, [true, false]);
        let a = apply(&[waiting, right], &events);
        assert_eq!(a.lit[60], Some(HAND));
        assert_eq!(a.fired, [true, false]);
    }

    #[test]
    fn octaves_reach_both_ends_of_the_keyboard() {
        let r = rule(
            When::Waiting,
            RuleHand::Any,
            What::Octaves,
            RuleColour::Hand,
        );
        let low = apply(&[r], &[event(0, KeyState::Waiting)]);
        assert_eq!(keys(&low), (0..=120).step_by(12).collect::<Vec<u8>>());
        let high = apply(&[r], &[event(127, KeyState::Waiting)]);
        assert_eq!(keys(&high), (7..=127).step_by(12).collect::<Vec<u8>>());
    }

    #[test]
    fn every_lights_the_whole_keyboard_except_keys_already_decided() {
        let events = [event(60, KeyState::Waiting), event(62, KeyState::Wrong)];
        let wrong = rule(
            When::Wrong,
            RuleHand::Any,
            What::Key,
            RuleColour::Fixed(RED),
        );
        let every = rule(When::Waiting, RuleHand::Any, What::Every, RuleColour::Hand);
        let a = apply(&[wrong, every], &events);
        assert_eq!(keys(&a).len(), 128);
        assert_eq!(a.lit[62], Some(RED));
        assert_eq!(a.lit[0], Some(HAND));
    }

    #[test]
    fn dark_keeps_a_lower_rule_from_lighting_the_key() {
        let events = [event(60, KeyState::Waiting)];
        let dark = rule(
            When::Waiting,
            RuleHand::Any,
            What::Dark,
            RuleColour::Fixed(RED),
        );
        let every = rule(When::Waiting, RuleHand::Any, What::Every, RuleColour::Hand);
        let a = apply(&[dark, every], &events);
        assert_eq!(a.lit[60], None);
        assert_eq!(a.lit[61], Some(HAND));
        assert_eq!(a.fired, [true, true]);
    }

    #[test]
    fn no_rules_or_no_events_light_nothing() {
        assert!(keys(&apply(&[], &[event(60, KeyState::Waiting)])).is_empty());
        let a = apply(&default_rules(), &[]);
        assert!(keys(&a).is_empty());
        assert_eq!(a.fired, [false]);
    }

    #[test]
    fn starting_rules_skip_right_and_wrong_with_one_colour() {
        assert_eq!(starting_rules(true), default_rules());
        let several = starting_rules(false);
        let whens: Vec<_> = several.iter().map(|r| r.when).collect();
        assert_eq!(whens, [When::Right, When::Wrong, When::Waiting]);
        assert_eq!(several[0].colour, RuleColour::Fixed([0x30, 0xD1, 0x58]));
        assert_eq!(several[1].colour, RuleColour::Fixed([0xFF, 0x3B, 0x30]));
        assert_eq!(several[2], default_rules()[0]);
    }
}
