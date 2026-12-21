//! Pure state for the course page: the lesson path, unit rows and the step strip.

use crate::course::{Course, Hands, Ladder, Lesson, LessonProgress, is_unlocked};
use crate::scene::courses::hand_name;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeState {
    Done { stars: u8, best_pct: u8 },
    Skipped,
    Current,
    Open,
    Locked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NodeView {
    pub lesson_id: String,
    pub title: String,
    pub state: NodeState,
    pub meta: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnitState {
    Done,
    Current,
    Open,
    Locked,
}

#[derive(Debug, Clone, PartialEq)]
pub struct UnitView {
    pub number: usize,
    pub title: String,
    pub state: UnitState,
    pub done: usize,
    pub skipped: usize,
    pub total: usize,
    pub stars: u32,
    pub nodes: Vec<NodeView>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CourseView {
    pub id: String,
    pub title: String,
    pub done: usize,
    pub total: usize,
    pub stars: u32,
    pub max_stars: u32,
    pub units: Vec<UnitView>,
    pub current: Option<String>,
    pub finished: bool,
    pub shareable: bool,
}

fn pct(v: f32) -> u8 {
    (v * 100.0).round().clamp(0.0, 100.0) as u8
}

/// Rows of other courses or of lessons that were removed are ignored: everything is counted
/// over the course's own lessons.
pub fn course_view(course: &Course, progress: &[LessonProgress], shareable: bool) -> CourseView {
    let row = |id: &str| progress.iter().find(|p| p.course_id == course.id && p.lesson_id == id);
    let current = course
        .lessons()
        .find(|l| {
            is_unlocked(course, progress, &l.id) && !row(&l.id).is_some_and(|p| p.passed() || p.skipped)
        })
        .map(|l| l.id.clone());

    let units: Vec<UnitView> = course
        .units
        .iter()
        .enumerate()
        .map(|(i, unit)| {
            let nodes: Vec<NodeView> = unit
                .lessons
                .iter()
                .map(|l| {
                    let p = row(&l.id);
                    let state = match p {
                        Some(p) if p.passed() => {
                            NodeState::Done { stars: p.best_stars, best_pct: pct(p.best_accuracy) }
                        }
                        Some(p) if p.skipped => NodeState::Skipped,
                        _ if current.as_deref() == Some(l.id.as_str()) => NodeState::Current,
                        _ if is_unlocked(course, progress, &l.id) => NodeState::Open,
                        _ => NodeState::Locked,
                    };
                    NodeView {
                        lesson_id: l.id.clone(),
                        title: l.title.clone(),
                        state,
                        meta: format!("{} · {} BPM", hand_name(l.hands), l.bpm.round() as i64),
                    }
                })
                .collect();
            let count = |f: fn(&NodeState) -> bool| nodes.iter().filter(|n| f(&n.state)).count();
            let done = count(|s| matches!(s, NodeState::Done { .. }));
            let skipped = count(|s| matches!(s, NodeState::Skipped));
            let stars = nodes
                .iter()
                .map(|n| if let NodeState::Done { stars, .. } = n.state { stars as u32 } else { 0 })
                .sum();
            let state = if nodes.is_empty() {
                UnitState::Open
            } else if done + skipped == nodes.len() {
                UnitState::Done
            } else if nodes.iter().any(|n| n.state == NodeState::Current) {
                UnitState::Current
            } else if nodes.iter().all(|n| n.state == NodeState::Locked) {
                UnitState::Locked
            } else {
                UnitState::Open
            };
            UnitView {
                number: i + 1,
                title: unit.title.clone(),
                state,
                done,
                skipped,
                total: nodes.len(),
                stars,
                nodes,
            }
        })
        .collect();

    let total: usize = units.iter().map(|u| u.total).sum();
    let done: usize = units.iter().map(|u| u.done).sum();
    CourseView {
        id: course.id.clone(),
        title: course.title.clone(),
        done,
        total,
        stars: units.iter().map(|u| u.stars).sum(),
        max_stars: 3 * total as u32,
        finished: total > 0 && units.iter().all(|u| u.state == UnitState::Done),
        units,
        current,
        shareable,
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct StepStrip {
    pub labels: Vec<String>,
    pub caption: String,
}

/// The rungs a lesson run climbs, from the same ladder the lesson player uses.
pub fn step_strip(lesson: &Lesson, review: bool) -> StepStrip {
    let mut ladder = if review {
        Ladder::review(lesson.hands, lesson.goal)
    } else {
        Ladder::new(lesson.hands, lesson.goal)
    };
    let mut labels = Vec::new();
    // Reporting a perfect run walks the ladder; the bound guards a goal above 100 %.
    while let Some(rung) = ladder.current() {
        labels.push(if rung.learn_mode { "Learn".to_string() } else { format!("{}%", pct(rung.speed)) });
        ladder.report(1.0);
        if labels.len() >= 64 {
            break;
        }
    }
    let caption = if review {
        "A quick review: two steps at 80% and full speed.".to_string()
    } else {
        let order = if lesson.hands == Hands::Both { " Right hand, then left, then both." } else { "" };
        format!(
            "It starts slow and waits for you, then speeds up step by step.{order} Reach {}% at full speed to pass.",
            pct(lesson.goal)
        )
    };
    StepStrip { labels, caption }
}

/// The passed lesson with the fewest stars; ties go to the lowest best accuracy, then path order.
pub fn weakest_lesson(view: &CourseView, progress: &[LessonProgress]) -> Option<String> {
    let accuracy = |id: &str| {
        progress.iter().find(|p| p.course_id == view.id && p.lesson_id == id).map_or(0.0, |p| p.best_accuracy)
    };
    view.units
        .iter()
        .flat_map(|u| &u.nodes)
        .filter_map(|n| match n.state {
            NodeState::Done { stars, .. } => Some((stars, n.lesson_id.as_str())),
            _ => None,
        })
        .min_by(|(sa, a), (sb, b)| sa.cmp(sb).then(accuracy(a).total_cmp(&accuracy(b))))
        .map(|(_, id)| id.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::model::{NoteSource, Unit};

    fn lesson(id: &str, hands: Hands) -> Lesson {
        Lesson {
            id: id.into(),
            title: format!("Lesson {id}"),
            instruction: String::new(),
            source: NoteSource::Melody { right: "C4/4".into(), left: None },
            hands,
            tags: vec![],
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn course() -> Course {
        Course {
            id: "c".into(),
            title: "Piano from zero".into(),
            description: String::new(),
            units: vec![
                Unit { id: "u1".into(), title: "First".into(), lessons: vec![lesson("a", Hands::Right), lesson("b", Hands::Right)] },
                Unit { id: "u2".into(), title: "Second".into(), lessons: vec![lesson("c", Hands::Both)] },
            ],
        }
    }

    fn prog(id: &str, stars: u8, acc: f32, skipped: bool) -> LessonProgress {
        LessonProgress { best_stars: stars, best_accuracy: acc, skipped, attempts: 1, ..LessonProgress::new("c", id) }
    }

    fn states(v: &CourseView) -> Vec<NodeState> {
        v.units.iter().flat_map(|u| u.nodes.iter().map(|n| n.state)).collect()
    }

    #[test]
    fn a_fresh_course_starts_at_the_first_lesson() {
        let v = course_view(&course(), &[], false);
        assert_eq!(v.current.as_deref(), Some("a"));
        assert_eq!(states(&v), vec![NodeState::Current, NodeState::Locked, NodeState::Locked]);
        assert_eq!(v.units[0].state, UnitState::Current);
        assert_eq!(v.units[1].state, UnitState::Locked);
        assert_eq!((v.done, v.total, v.stars, v.max_stars), (0, 3, 0, 9));
        assert!(!v.finished);
    }

    #[test]
    fn a_pass_moves_the_current_lesson_and_counts_stars() {
        let v = course_view(&course(), &[prog("a", 2, 0.93, false)], false);
        assert_eq!(v.current.as_deref(), Some("b"));
        assert_eq!(states(&v)[0], NodeState::Done { stars: 2, best_pct: 93 });
        assert_eq!((v.done, v.stars, v.units[0].done, v.units[0].stars), (1, 2, 1, 2));
        assert_eq!(v.units[0].nodes[0].meta, "Right hand · 72 BPM");
    }

    #[test]
    fn a_skipped_lesson_opens_the_next_but_does_not_count_as_done() {
        let v = course_view(&course(), &[prog("a", 0, 0.0, true)], false);
        assert_eq!(states(&v), vec![NodeState::Skipped, NodeState::Current, NodeState::Locked]);
        assert_eq!((v.done, v.units[0].skipped), (0, 1));
    }

    #[test]
    fn a_finished_unit_hands_over_to_the_next_unit() {
        let p = [prog("a", 1, 0.8, false), prog("b", 3, 1.0, true)];
        let v = course_view(&course(), &p, false);
        assert_eq!(v.units[0].state, UnitState::Done);
        assert_eq!(v.units[1].state, UnitState::Current);
        assert_eq!(v.current.as_deref(), Some("c"));
    }

    #[test]
    fn a_finished_course_has_no_current_lesson() {
        let p = [prog("a", 1, 0.8, false), prog("b", 1, 0.8, false), prog("c", 3, 1.0, false)];
        let v = course_view(&course(), &p, false);
        assert!(v.finished);
        assert_eq!(v.current, None);
        assert!(v.units.iter().all(|u| u.state == UnitState::Done));
    }

    #[test]
    fn progress_rows_of_removed_lessons_are_ignored() {
        let v = course_view(&course(), &[prog("gone", 3, 1.0, false)], false);
        assert_eq!((v.done, v.stars), (0, 0));
    }

    #[test]
    fn an_empty_course_or_unit_does_not_panic() {
        let mut c = course();
        c.units[0].lessons.clear();
        let v = course_view(&c, &[], false);
        assert_eq!(v.units[0].nodes.len(), 0);
        assert_eq!(v.units[0].state, UnitState::Open);
        assert_eq!(v.current.as_deref(), Some("c"));
        c.units.clear();
        let v = course_view(&c, &[], true);
        assert!(!v.finished);
        assert_eq!((v.total, v.current, v.shareable), (0, None, true));
    }

    #[test]
    fn the_strip_for_one_hand_has_six_steps() {
        let s = step_strip(&lesson("a", Hands::Right), false);
        assert_eq!(s.labels, ["Learn", "60%", "70%", "80%", "90%", "100%"]);
        assert_eq!(
            s.caption,
            "It starts slow and waits for you, then speeds up step by step. Reach 80% at full speed to pass."
        );
    }

    #[test]
    fn the_strip_for_both_hands_lists_every_rung_and_names_the_order() {
        let s = step_strip(&lesson("c", Hands::Both), false);
        assert_eq!(s.labels.len(), 18);
        assert!(s.caption.contains("Right hand, then left, then both"));
    }

    #[test]
    fn the_strip_for_a_review_has_two_steps() {
        let s = step_strip(&lesson("a", Hands::Right), true);
        assert_eq!(s.labels, ["80%", "100%"]);
        assert_eq!(s.caption, "A quick review: two steps at 80% and full speed.");
    }

    #[test]
    fn the_weakest_lesson_has_fewest_stars_then_lowest_accuracy_then_path_order() {
        let p = [prog("a", 2, 0.9, false), prog("b", 1, 0.85, false), prog("c", 1, 0.82, false)];
        let v = course_view(&course(), &p, false);
        assert_eq!(weakest_lesson(&v, &p).as_deref(), Some("c"));
        let p = [prog("a", 1, 0.8, false), prog("b", 1, 0.8, false)];
        let v = course_view(&course(), &p, false);
        assert_eq!(weakest_lesson(&v, &p).as_deref(), Some("a"));
        assert_eq!(weakest_lesson(&course_view(&course(), &[], false), &[]), None);
    }
}
