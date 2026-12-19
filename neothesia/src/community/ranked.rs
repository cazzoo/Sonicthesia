//! Which runs count for the leaderboards.

use crate::common::{HandSelection, PlayMode};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRanked {
    Lesson,
    FreePlay,
    Disturbed,
    SlowedDown,
    WaitMode,
    OneHand,
    LearnMode,
    NoHits,
}

impl NotRanked {
    pub fn label(&self) -> &'static str {
        match self {
            NotRanked::SlowedDown => "slowed down",
            NotRanked::WaitMode => "Wait mode",
            NotRanked::OneHand => "one hand only",
            NotRanked::LearnMode => "Learn mode",
            NotRanked::Disturbed => "speed changed or resumed",
            NotRanked::Lesson => "lessons are not ranked",
            NotRanked::FreePlay => "Free Play",
            NotRanked::NoHits => "no notes hit",
        }
    }
}

/// Learn mode plays untimed.
pub fn is_learn(mode: PlayMode) -> bool {
    mode == PlayMode::Learn
}

pub struct RankInput {
    pub lesson: bool,
    pub free_play: bool,
    pub wait_mode: bool,
    pub disturbed: bool,
    pub speed: f32,
    pub hands: HandSelection,
    pub learn_mode: bool,
    pub notes_hit: u32,
}

pub fn ranked(i: &RankInput) -> Result<(), NotRanked> {
    if i.lesson {
        return Err(NotRanked::Lesson);
    }
    if i.free_play {
        return Err(NotRanked::FreePlay);
    }
    if i.learn_mode {
        return Err(NotRanked::LearnMode);
    }
    if i.wait_mode {
        return Err(NotRanked::WaitMode);
    }
    if i.disturbed {
        return Err(NotRanked::Disturbed);
    }
    if i.speed < 0.999 {
        return Err(NotRanked::SlowedDown);
    }
    if i.hands != HandSelection::Both {
        return Err(NotRanked::OneHand);
    }
    if i.notes_hit < 1 {
        return Err(NotRanked::NoHits);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok() -> RankInput {
        RankInput {
            lesson: false,
            free_play: false,
            wait_mode: false,
            disturbed: false,
            speed: 1.0,
            hands: HandSelection::Both,
            learn_mode: false,
            notes_hit: 10,
        }
    }

    #[test]
    fn ranked_rules() {
        assert_eq!(ranked(&ok()), Ok(()));
        assert_eq!(ranked(&RankInput { lesson: true, ..ok() }), Err(NotRanked::Lesson));
        assert_eq!(ranked(&RankInput { free_play: true, ..ok() }), Err(NotRanked::FreePlay));
        assert_eq!(ranked(&RankInput { learn_mode: true, ..ok() }), Err(NotRanked::LearnMode));
        assert_eq!(ranked(&RankInput { wait_mode: true, ..ok() }), Err(NotRanked::WaitMode));
        assert_eq!(ranked(&RankInput { disturbed: true, ..ok() }), Err(NotRanked::Disturbed));
        assert_eq!(ranked(&RankInput { speed: 0.75, ..ok() }), Err(NotRanked::SlowedDown));
        assert_eq!(ranked(&RankInput { speed: 0.999, ..ok() }), Ok(()));
        assert_eq!(ranked(&RankInput { hands: HandSelection::Left, ..ok() }), Err(NotRanked::OneHand));
        assert_eq!(ranked(&RankInput { notes_hit: 0, ..ok() }), Err(NotRanked::NoHits));
        // Check order: a lesson at half speed is a lesson first.
        assert_eq!(ranked(&RankInput { lesson: true, speed: 0.5, ..ok() }), Err(NotRanked::Lesson));
        assert!(is_learn(PlayMode::Learn) && !is_learn(PlayMode::Play));
    }

    #[test]
    fn not_ranked_reason_labels() {
        use NotRanked::*;
        let all = [
            (SlowedDown, "slowed down"),
            (WaitMode, "Wait mode"),
            (OneHand, "one hand only"),
            (LearnMode, "Learn mode"),
            (Disturbed, "speed changed or resumed"),
            (Lesson, "lessons are not ranked"),
            (FreePlay, "Free Play"),
            (NoHits, "no notes hit"),
        ];
        for (v, l) in all {
            assert_eq!(v.label(), l);
        }
    }
}
