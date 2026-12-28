//! The rules in words, and the changes the player can make to them.

use light_plugins::{MAX_RULES, Rgb, Rule, RuleColour, RuleHand, What, When};

use super::colours::COLOURS;

/// The word of a rule being changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    When,
    Hand,
    What,
    Colour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Word {
    When(When),
    Hand(RuleHand),
    What(What),
    Colour(RuleColour),
}

/// The colour a new rule lights in.
const NEW_COLOUR: Rgb = [0x40, 0x80, 0xFF];

impl Part {
    /// The question over its choices.
    pub fn ask(self) -> &'static str {
        match self {
            Part::When => "If what happens?",
            Part::Hand => "With which hand?",
            Part::What => "Then what should the keyboard do?",
            Part::Colour => "In which colour?",
        }
    }

    pub fn choices(self) -> Vec<Word> {
        match self {
            Part::When => [When::Waiting, When::Right, When::Wrong, When::Press]
                .map(Word::When)
                .to_vec(),
            Part::Hand => [RuleHand::Any, RuleHand::Right, RuleHand::Left]
                .map(Word::Hand)
                .to_vec(),
            Part::What => [What::Key, What::Octaves, What::Every, What::Dark]
                .map(Word::What)
                .to_vec(),
            Part::Colour => std::iter::once(RuleColour::Hand)
                .chain(COLOURS.iter().map(|(_, c)| RuleColour::Fixed(*c)))
                .map(Word::Colour)
                .collect(),
        }
    }

    pub fn of(self, rule: &Rule) -> Word {
        match self {
            Part::When => Word::When(rule.when),
            Part::Hand => Word::Hand(rule.hand),
            Part::What => Word::What(rule.what),
            Part::Colour => Word::Colour(rule.colour),
        }
    }
}

impl Word {
    pub fn label(self) -> String {
        let fixed = match self {
            Word::When(When::Waiting) => "a note is waiting for me",
            Word::When(When::Right) => "I play the right note",
            Word::When(When::Wrong) => "I play a wrong note",
            Word::When(When::Press) => "I press any key",
            Word::Hand(RuleHand::Any) => "any hand",
            Word::Hand(RuleHand::Right) => "right hand",
            Word::Hand(RuleHand::Left) => "left hand",
            Word::What(What::Key) => "light that key",
            Word::What(What::Octaves) => "light it in every octave",
            Word::What(What::Every) => "light every key",
            Word::What(What::Dark) => "keep it dark",
            Word::Colour(RuleColour::Hand) => "in its hand colour",
            Word::Colour(RuleColour::Fixed(colour)) => {
                return match COLOURS.iter().find(|(_, c)| *c == colour) {
                    Some((name, _)) => format!("in {}", name.to_lowercase()),
                    None => "in a custom colour".into(),
                };
            }
        };
        fixed.into()
    }
}

/// The words a rule shows: "keep it dark" has no colour.
pub fn parts(rule: &Rule) -> &'static [Part] {
    if rule.what == What::Dark {
        &[Part::When, Part::Hand, Part::What]
    } else {
        &[Part::When, Part::Hand, Part::What, Part::Colour]
    }
}

/// Add "I press any key: light that key, in blue" at the end; `None` when there are 8.
pub fn add(rules: &mut Vec<Rule>) -> Option<usize> {
    if rules.len() >= MAX_RULES {
        return None;
    }
    rules.push(Rule {
        when: When::Press,
        hand: RuleHand::Any,
        what: What::Key,
        colour: RuleColour::Fixed(NEW_COLOUR),
    });
    Some(rules.len() - 1)
}

pub fn remove(rules: &mut Vec<Rule>, i: usize) -> bool {
    let there = i < rules.len();
    if there {
        rules.remove(i);
    }
    there
}

pub fn move_up(rules: &mut [Rule], i: usize) -> bool {
    let can = i > 0 && i < rules.len();
    if can {
        rules.swap(i - 1, i);
    }
    can
}

/// Put `word` in rule `i`; false when nothing changed.
pub fn set(rules: &mut [Rule], i: usize, word: Word) -> bool {
    let Some(rule) = rules.get_mut(i) else {
        return false;
    };
    let before = *rule;
    match word {
        Word::When(when) => rule.when = when,
        Word::Hand(hand) => rule.hand = hand,
        Word::What(what) => rule.what = what,
        Word::Colour(colour) => rule.colour = colour,
    }
    *rule != before
}

#[cfg(test)]
mod tests {
    use super::*;
    use light_plugins::{default_rules, starting_rules};

    fn labels(part: Part) -> Vec<String> {
        part.choices().into_iter().map(Word::label).collect()
    }

    #[test]
    fn the_words_are_those_of_the_approved_design() {
        assert_eq!(
            labels(Part::When),
            [
                "a note is waiting for me",
                "I play the right note",
                "I play a wrong note",
                "I press any key"
            ]
        );
        assert_eq!(labels(Part::Hand), ["any hand", "right hand", "left hand"]);
        assert_eq!(
            labels(Part::What),
            [
                "light that key",
                "light it in every octave",
                "light every key",
                "keep it dark"
            ]
        );
        assert_eq!(
            labels(Part::Colour),
            [
                "in its hand colour",
                "in red",
                "in orange",
                "in yellow",
                "in green",
                "in light blue",
                "in blue",
                "in purple",
                "in pink",
                "in white"
            ]
        );
        assert_eq!(
            Word::Colour(RuleColour::Fixed([1, 2, 3])).label(),
            "in a custom colour"
        );
    }

    #[test]
    fn keep_it_dark_has_no_colour_word() {
        let mut rules = default_rules();
        assert_eq!(parts(&rules[0]).len(), 4);
        assert!(set(&mut rules, 0, Word::What(What::Dark)));
        assert_eq!(parts(&rules[0]), [Part::When, Part::Hand, Part::What]);
    }

    #[test]
    fn a_new_rule_is_a_press_in_blue_and_there_are_at_most_8() {
        let mut rules = Vec::new();
        assert_eq!(add(&mut rules), Some(0));
        let words: Vec<_> = parts(&rules[0])
            .iter()
            .map(|p| p.of(&rules[0]).label())
            .collect();
        assert_eq!(
            words,
            ["I press any key", "any hand", "light that key", "in blue"]
        );
        for _ in 1..8 {
            add(&mut rules);
        }
        assert_eq!(add(&mut rules), None);
        assert_eq!(rules.len(), 8);
    }

    #[test]
    fn rules_move_up_leave_and_take_words() {
        let mut rules = starting_rules(false);
        let first = rules[0];
        assert!(!move_up(&mut rules, 0));
        assert!(!move_up(&mut rules, 9));
        assert!(move_up(&mut rules, 1));
        assert_eq!(rules[1], first);
        assert!(remove(&mut rules, 0));
        assert!(!remove(&mut rules, 2));
        assert_eq!(rules.len(), 2);
        assert!(set(&mut rules, 0, Word::Hand(RuleHand::Left)));
        assert!(!set(&mut rules, 0, Word::Hand(RuleHand::Left)));
        assert!(!set(&mut rules, 5, Word::When(When::Wrong)));
        assert_eq!(rules[0].hand, RuleHand::Left);
    }
}
