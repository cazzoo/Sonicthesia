//! Which runs count for the leaderboards.

use crate::common::{HandSelection, PlayMode};
use midi_file::{HandMap, MidiFile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotRanked {
    Lesson,
    FreePlay,
    Disturbed,
    SlowedDown,
    WaitMode,
    OneHand,
    HandsChanged,
    TracksChanged,
    LearnMode,
    NoHits,
}

impl NotRanked {
    pub fn label(&self) -> &'static str {
        match self {
            NotRanked::SlowedDown => "slowed down",
            NotRanked::WaitMode => "Wait mode",
            NotRanked::OneHand => "one hand only",
            NotRanked::HandsChanged => "hands changed during the song",
            NotRanked::TracksChanged => "tracks changed by you",
            NotRanked::LearnMode => "Learn mode",
            NotRanked::Disturbed => "speed changed or resumed",
            NotRanked::Lesson => "lessons are not ranked",
            NotRanked::FreePlay => "Free Play",
            NotRanked::NoHits => "no notes hit",
        }
    }
}

/// Whether the player's track roles (`hands`) give the game notes that detection gives to a
/// hand. Moving a track to the other hand, or giving a hand more tracks, leaves none out.
pub fn leaves_out_notes(file: &MidiFile, hands: &HandMap) -> bool {
    let detected = HandMap::detect(file);
    detected.roles() != hands.roles()
        && file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .any(|n| detected.hand_of(n).is_some() && hands.hand_of(n).is_none())
}

/// Learn mode plays untimed.
pub fn is_learn(mode: PlayMode) -> bool {
    mode == PlayMode::Learn
}

/// What the score screen's ranking row shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RankView {
    Hidden,
    NotRanked(&'static str),
    Pending,
    Rejected,
    Placed {
        rank: u32,
        total: u32,
        following: Option<u32>,
        new_best: bool,
    },
}

/// Same branches as the old rank line: nothing without sharing, a verdict, or the server's answer.
pub fn rank_view(
    sharing: bool,
    ranked: Option<Result<(), NotRanked>>,
    outcome: Option<&crate::community::scores::ScoreOutcome>,
) -> RankView {
    use crate::community::scores::ScoreOutcome;
    if !sharing {
        return RankView::Hidden;
    }
    match ranked {
        None => RankView::Hidden,
        Some(Err(reason)) => RankView::NotRanked(reason.label()),
        Some(Ok(())) => match outcome {
            None => RankView::Hidden,
            Some(ScoreOutcome::Pending) => RankView::Pending,
            Some(ScoreOutcome::Rejected) => RankView::Rejected,
            Some(ScoreOutcome::Sent(ack)) => RankView::Placed {
                rank: ack.rank,
                total: ack.total_players,
                following: ack.following_rank,
                new_best: ack.improved,
            },
        },
    }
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
mod rank_view_tests {
    use super::*;
    use crate::community::scores::ScoreOutcome;
    use community_proto::api::ScoreAck;

    #[test]
    fn every_branch() {
        let ack = |improved, following_rank| {
            ScoreOutcome::Sent(ScoreAck {
                improved,
                rank: 4,
                total_players: 20,
                following_rank,
            })
        };
        let ok = Some(Ok(()));
        assert_eq!(
            rank_view(true, ok, Some(&ack(true, None))),
            RankView::Placed {
                rank: 4,
                total: 20,
                following: None,
                new_best: true
            }
        );
        assert_eq!(
            rank_view(true, ok, Some(&ack(true, Some(2)))),
            RankView::Placed {
                rank: 4,
                total: 20,
                following: Some(2),
                new_best: true
            }
        );
        assert_eq!(
            rank_view(true, ok, Some(&ack(false, None))),
            RankView::Placed {
                rank: 4,
                total: 20,
                following: None,
                new_best: false
            }
        );
        assert_eq!(
            rank_view(true, ok, Some(&ScoreOutcome::Pending)),
            RankView::Pending
        );
        assert_eq!(
            rank_view(true, ok, Some(&ScoreOutcome::Rejected)),
            RankView::Rejected
        );
        assert_eq!(
            rank_view(true, Some(Err(NotRanked::SlowedDown)), None),
            RankView::NotRanked("slowed down")
        );
        assert_eq!(rank_view(true, ok, None), RankView::Hidden);
        assert_eq!(
            rank_view(false, Some(Err(NotRanked::WaitMode)), None),
            RankView::Hidden
        );
        assert_eq!(rank_view(true, None, None), RankView::Hidden);
    }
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
        assert_eq!(
            ranked(&RankInput {
                lesson: true,
                ..ok()
            }),
            Err(NotRanked::Lesson)
        );
        assert_eq!(
            ranked(&RankInput {
                free_play: true,
                ..ok()
            }),
            Err(NotRanked::FreePlay)
        );
        assert_eq!(
            ranked(&RankInput {
                learn_mode: true,
                ..ok()
            }),
            Err(NotRanked::LearnMode)
        );
        assert_eq!(
            ranked(&RankInput {
                wait_mode: true,
                ..ok()
            }),
            Err(NotRanked::WaitMode)
        );
        assert_eq!(
            ranked(&RankInput {
                disturbed: true,
                ..ok()
            }),
            Err(NotRanked::Disturbed)
        );
        assert_eq!(
            ranked(&RankInput {
                speed: 0.75,
                ..ok()
            }),
            Err(NotRanked::SlowedDown)
        );
        assert_eq!(
            ranked(&RankInput {
                speed: 0.999,
                ..ok()
            }),
            Ok(())
        );
        assert_eq!(
            ranked(&RankInput {
                hands: HandSelection::Left,
                ..ok()
            }),
            Err(NotRanked::OneHand)
        );
        assert_eq!(
            ranked(&RankInput {
                notes_hit: 0,
                ..ok()
            }),
            Err(NotRanked::NoHits)
        );
        // Check order: a lesson at half speed is a lesson first.
        assert_eq!(
            ranked(&RankInput {
                lesson: true,
                speed: 0.5,
                ..ok()
            }),
            Err(NotRanked::Lesson)
        );
        assert!(is_learn(PlayMode::Learn) && !is_learn(PlayMode::Play));
    }

    #[test]
    fn not_ranked_reason_labels() {
        use NotRanked::*;
        let all = [
            (SlowedDown, "slowed down"),
            (WaitMode, "Wait mode"),
            (OneHand, "one hand only"),
            (HandsChanged, "hands changed during the song"),
            (TracksChanged, "tracks changed by you"),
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
