//! Pure state for the Learn page: Today's session, the week and the course cards.

use std::collections::HashSet;

use crate::course::schedule::LessonKey;
use crate::course::{Course, Lesson, LessonProgress, PracticePart, todays_practice};
use crate::progress::engine::CalendarDay;
use crate::scene::course::data::course_view;
use crate::scene::courses::hand_name;

pub fn part_label(part: PracticePart) -> &'static str {
    match part {
        PracticePart::WarmUp => "Warm-up",
        PracticePart::Review => "Review",
        PracticePart::New => "New",
    }
}

pub fn part_minutes(part: PracticePart) -> u8 {
    match part {
        PracticePart::WarmUp => 2,
        PracticePart::Review => 3,
        PracticePart::New => 5,
    }
}

/// `last_day` is the day of the lesson's last run, when it has been played.
pub fn why_line(
    part: PracticePart,
    lesson: &Lesson,
    weak_tags: &[String],
    course_title: &str,
    last_day: Option<i64>,
    today: i64,
) -> String {
    match part {
        PracticePart::WarmUp => match weak_tags.iter().find(|t| lesson.tags.contains(t)) {
            Some(tag) => format!("your shakiest skill: {}", tag.replace('_', " ")),
            None => "a lesson you know, to loosen up".to_string(),
        },
        PracticePart::Review => match last_day.map(|d| today - d) {
            None => "due today".to_string(),
            Some(n) if n <= 0 => "due today, last played today".to_string(),
            Some(1) => "due today, last played yesterday".to_string(),
            Some(n) => format!("due today, last played {n} days ago"),
        },
        PracticePart::New => format!("next in {course_title}"),
    }
}

pub fn session_headline(minutes: &[u8]) -> String {
    let total: u32 = minutes.iter().map(|m| *m as u32).sum();
    match minutes.len() {
        1 => format!("One short step, about {total} minutes"),
        n => format!("{n} short steps, about {total} minutes"),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct PlanItemView {
    pub number: u8,
    pub part: PracticePart,
    pub why: String,
    pub title: String,
    pub meta: String,
    pub best_stars: Option<u8>,
    pub minutes: u8,
    pub key: LessonKey,
}

#[derive(Debug, Clone, PartialEq)]
pub enum TodayState {
    FirstLesson { key: LessonKey, title: String },
    Plan(Vec<PlanItemView>),
    Done { xp: u32, streak: u32 },
}

/// Xp the finished session awards.
const SESSION_XP: u32 = 50;

fn plan_item(
    number: u8,
    part: PracticePart,
    key: LessonKey,
    courses: &[Course],
    progress: &[LessonProgress],
    weak_tags: &[String],
    today: i64,
) -> Option<PlanItemView> {
    let course = courses.iter().find(|c| c.id == key.0)?;
    let lesson = course.lesson(&key.1)?;
    let unit = course
        .units
        .iter()
        .position(|u| u.lessons.iter().any(|l| l.id == lesson.id))?
        + 1;
    let row = progress
        .iter()
        .find(|p| p.course_id == key.0 && p.lesson_id == key.1);
    let last_day = row.filter(|p| p.attempts > 0).map(|p| p.last_day);
    let mut meta = format!(
        "Unit {unit} · {} · {} BPM",
        hand_name(lesson.hands),
        lesson.bpm.round() as i64
    );
    if part == PracticePart::New {
        meta.push_str(&format!(
            " · goal {}%",
            (lesson.goal * 100.0).round() as i64
        ));
    }
    Some(PlanItemView {
        number,
        part,
        why: why_line(part, lesson, weak_tags, &course.title, last_day, today),
        title: lesson.title.clone(),
        meta,
        best_stars: row.map(|p| p.best_stars).filter(|s| *s > 0),
        minutes: part_minutes(part),
        key,
    })
}

/// What the Today tab shows. `progress` holds the rows of every course and `done` is
/// `Engine::practice_done_today`. A brand-new player (nothing played or skipped yet) gets the
/// first lesson on its own; `None` when there is no lesson at all.
pub fn today_state(
    courses: &[Course],
    progress: &[LessonProgress],
    weak_tags: &[String],
    today: i64,
    done: bool,
    streak: u32,
) -> Option<TodayState> {
    if done {
        return Some(TodayState::Done {
            xp: SESSION_XP,
            streak,
        });
    }
    let first_lesson = || {
        courses.iter().find_map(|c| {
            c.lessons().next().map(|l| TodayState::FirstLesson {
                key: (c.id.clone(), l.id.clone()),
                title: l.title.clone(),
            })
        })
    };
    let started = progress
        .iter()
        .any(|p| p.attempts > 0 || p.best_stars > 0 || p.skipped);
    if !started {
        return first_lesson();
    }
    let items: Vec<PlanItemView> = todays_practice(courses, progress, weak_tags, today)
        .into_iter()
        .filter_map(|(part, key)| plan_item(0, part, key, courses, progress, weak_tags, today))
        .enumerate()
        .map(|(i, item)| PlanItemView {
            number: i as u8 + 1,
            ..item
        })
        .collect();
    if items.is_empty() {
        first_lesson()
    } else {
        Some(TodayState::Plan(items))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WeekCell {
    Played,
    TodayOpen,
    TodayDone,
    Missed,
    Future,
}

/// Monday first (`today_weekday` 0 = Monday). The calendar ends today, so the other days are
/// counted back from its last element; days before the history count as missed.
pub fn week_cells(days: &[CalendarDay], today_weekday: u8) -> [WeekCell; 7] {
    let today = today_weekday.min(6) as isize;
    std::array::from_fn(|i| {
        let offset = i as isize - today;
        if offset > 0 {
            return WeekCell::Future;
        }
        let counted = (days.len() as isize - 1 + offset)
            .try_into()
            .ok()
            .and_then(|idx: usize| days.get(idx))
            .is_some_and(|d| d.counted);
        match (offset == 0, counted) {
            (true, true) => WeekCell::TodayDone,
            (true, false) => WeekCell::TodayOpen,
            (false, true) => WeekCell::Played,
            (false, false) => WeekCell::Missed,
        }
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CourseTag {
    BuiltIn,
    Community,
    Yours,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CourseCardView {
    pub id: String,
    pub title: String,
    pub description: String,
    pub tag: CourseTag,
    pub units: usize,
    pub lessons: usize,
    pub done: usize,
    pub cta: &'static str,
    pub next: String,
    pub shareable: bool,
}

/// `yours` holds the ids of the courses the player made (the ones Share applies to).
pub fn course_card(
    course: &Course,
    progress: &[LessonProgress],
    yours: &HashSet<String>,
) -> CourseCardView {
    let is_yours = yours.contains(&course.id);
    let tag = if is_yours {
        CourseTag::Yours
    } else if course
        .id
        .starts_with(crate::community::local::LOCAL_ID_PREFIX)
    {
        CourseTag::Community
    } else {
        CourseTag::BuiltIn
    };
    let view = course_view(course, progress, is_yours);
    let skipped: usize = view.units.iter().map(|u| u.skipped).sum();
    let untouched = view.done == 0 && skipped == 0;
    let title_of = |id: &Option<String>| {
        id.as_deref()
            .and_then(|id| course.lesson(id))
            .map(|l| l.title.clone())
    };
    let (cta, next) = if view.finished {
        ("Replay", format!("All {} lessons done", view.total))
    } else {
        match title_of(&view.current) {
            Some(t) if untouched => ("Start", format!("First: {t}")),
            Some(t) => ("Continue", format!("Next: {t}")),
            None => (
                if untouched { "Start" } else { "Continue" },
                "No lessons yet".to_string(),
            ),
        }
    };
    CourseCardView {
        id: course.id.clone(),
        title: course.title.clone(),
        description: course.description.clone(),
        tag,
        units: course.units.len(),
        lessons: view.total,
        done: view.done,
        cta,
        next,
        shareable: is_yours,
    }
}

/// The course the Today tab's "Your course" card shows: the first one in progress, else the
/// first.
pub fn your_course_index(cards: &[CourseCardView]) -> Option<usize> {
    let in_progress = cards.iter().position(|c| c.done > 0 && c.cta != "Replay");
    in_progress.or((!cards.is_empty()).then_some(0))
}

/// "Next up · Unit {n} · {unit}" and the title of the lesson the course continues with;
/// `None` when the course is finished or empty.
pub fn next_up(course: &Course, progress: &[LessonProgress]) -> Option<(String, String)> {
    let current = course_view(course, progress, false).current?;
    let unit = course
        .units
        .iter()
        .position(|u| u.lessons.iter().any(|l| l.id == current))?;
    let lesson = course.lesson(&current)?;
    Some((
        format!("Next up · Unit {} · {}", unit + 1, course.units[unit].title),
        lesson.title.clone(),
    ))
}

pub const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// The "Your course" card on Today: a course card and where it continues.
#[derive(Debug, Clone, PartialEq)]
pub struct YourCourse {
    /// Index into [`LearnView::cards`].
    pub card: usize,
    /// "Next up · Unit n · title" and the lesson's title; `None` when the course is finished.
    pub next_up: Option<(String, String)>,
}

/// Everything the Learn page draws; built when the scene opens, never in `render`.
#[derive(Debug, Clone, PartialEq)]
pub struct LearnView {
    /// `None` when there is no course at all.
    pub today: Option<TodayState>,
    pub weekday: u8,
    pub week: [WeekCell; 7],
    pub streak: u32,
    pub cards: Vec<CourseCardView>,
    pub your: Option<YourCourse>,
}

/// What the player's progress says, apart from the courses.
pub struct Standing<'a> {
    /// The rows of every course.
    pub progress: &'a [LessonProgress],
    pub weak_tags: &'a [String],
    pub today: i64,
    pub practice_done: bool,
    pub streak: u32,
    pub calendar: &'a [CalendarDay],
    /// Monday = 0.
    pub weekday: u8,
}

impl LearnView {
    pub fn build(courses: &[Course], yours: &HashSet<String>, s: &Standing) -> Self {
        let cards: Vec<CourseCardView> = courses
            .iter()
            .map(|c| course_card(c, s.progress, yours))
            .collect();
        let your = your_course_index(&cards).map(|card| YourCourse {
            card,
            next_up: next_up(&courses[card], s.progress),
        });
        Self {
            today: today_state(
                courses,
                s.progress,
                s.weak_tags,
                s.today,
                s.practice_done,
                s.streak,
            ),
            weekday: s.weekday.min(6),
            week: week_cells(s.calendar, s.weekday),
            streak: s.streak,
            cards,
            your,
        }
    }

    /// The Your course card's data.
    pub fn your_card(&self) -> Option<(&CourseCardView, &YourCourse)> {
        self.your.as_ref().map(|y| (&self.cards[y.card], y))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::model::{Hands, Lesson, NoteSource, Unit};

    fn lesson(id: &str, tags: &[&str]) -> Lesson {
        Lesson {
            id: id.into(),
            title: format!("Lesson {id}"),
            instruction: String::new(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: None,
            },
            hands: Hands::Right,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn course(id: &str) -> Course {
        Course {
            id: id.into(),
            title: "Piano from zero".into(),
            description: "Start here".into(),
            units: vec![Unit {
                id: "u".into(),
                title: "U".into(),
                lessons: vec![
                    lesson("a", &["right_hand"]),
                    lesson("b", &["rest"]),
                    lesson("c", &[]),
                ],
            }],
        }
    }

    fn prog(id: &str, stars: u8, last_day: i64, due_day: i64) -> LessonProgress {
        LessonProgress {
            best_stars: stars,
            best_accuracy: 0.9,
            attempts: 1,
            last_day,
            due_day,
            ..LessonProgress::new("piano", id)
        }
    }

    #[test]
    fn parts_have_labels_and_minutes() {
        assert_eq!(part_label(PracticePart::WarmUp), "Warm-up");
        assert_eq!(part_label(PracticePart::Review), "Review");
        assert_eq!(part_label(PracticePart::New), "New");
        assert_eq!(
            [
                PracticePart::WarmUp,
                PracticePart::Review,
                PracticePart::New
            ]
            .map(part_minutes),
            [2, 3, 5]
        );
    }

    #[test]
    fn why_lines_explain_each_part() {
        let l = lesson("a", &["right_hand", "rest"]);
        let weak = vec!["rest".to_string()];
        assert_eq!(
            why_line(PracticePart::WarmUp, &l, &weak, "Piano", Some(8), 10),
            "your shakiest skill: rest"
        );
        let weak = vec!["leap".to_string(), "right_hand".to_string()];
        assert_eq!(
            why_line(PracticePart::WarmUp, &l, &weak, "Piano", None, 10),
            "your shakiest skill: right hand"
        );
        assert_eq!(
            why_line(PracticePart::WarmUp, &l, &[], "Piano", None, 10),
            "a lesson you know, to loosen up"
        );
        assert_eq!(
            why_line(PracticePart::Review, &l, &[], "Piano", Some(7), 10),
            "due today, last played 3 days ago"
        );
        assert_eq!(
            why_line(PracticePart::Review, &l, &[], "Piano", Some(9), 10),
            "due today, last played yesterday"
        );
        assert_eq!(
            why_line(PracticePart::Review, &l, &[], "Piano", None, 10),
            "due today"
        );
        assert_eq!(
            why_line(PracticePart::New, &l, &[], "Piano from zero", None, 10),
            "next in Piano from zero"
        );
    }

    #[test]
    fn the_headline_sums_the_minutes() {
        assert_eq!(
            session_headline(&[2, 3, 5]),
            "3 short steps, about 10 minutes"
        );
        assert_eq!(session_headline(&[5]), "One short step, about 5 minutes");
    }

    #[test]
    fn a_brand_new_player_gets_the_first_lesson() {
        let s = today_state(&[course("piano")], &[], &[], 10, false, 0);
        assert_eq!(
            s,
            Some(TodayState::FirstLesson {
                key: ("piano".into(), "a".into()),
                title: "Lesson a".into()
            })
        );
    }

    #[test]
    fn a_player_who_only_skipped_falls_back_to_the_first_lesson_not_an_empty_plan() {
        let skipped: Vec<_> = ["a", "b", "c"]
            .iter()
            .map(|id| LessonProgress {
                skipped: true,
                ..LessonProgress::new("piano", id)
            })
            .collect();
        let s = today_state(&[course("piano")], &skipped, &[], 10, false, 0);
        assert!(matches!(s, Some(TodayState::FirstLesson { .. })));
    }

    #[test]
    fn a_starter_with_one_pass_gets_a_new_step_with_its_meta() {
        let p = [prog("a", 1, 9, 30)];
        let Some(TodayState::Plan(items)) = today_state(&[course("piano")], &p, &[], 10, false, 0)
        else {
            panic!()
        };
        let new = items.iter().find(|i| i.part == PracticePart::New).unwrap();
        assert_eq!(new.key, ("piano".to_string(), "b".to_string()));
        assert_eq!(new.meta, "Unit 1 · Right hand · 72 BPM · goal 80%");
        assert_eq!(new.why, "next in Piano from zero");
        assert_eq!((new.minutes, new.best_stars), (5, None));
    }

    #[test]
    fn the_session_has_three_numbered_steps_with_best_stars() {
        let p = [prog("a", 2, 7, 10), prog("b", 1, 9, 20)];
        let Some(TodayState::Plan(items)) =
            today_state(&[course("piano")], &p, &["right_hand".into()], 10, false, 4)
        else {
            panic!()
        };
        let parts: Vec<_> = items.iter().map(|i| (i.number, i.part)).collect();
        assert_eq!(
            parts,
            [
                (1, PracticePart::WarmUp),
                (2, PracticePart::Review),
                (3, PracticePart::New)
            ]
        );
        assert_eq!(items[1].best_stars, Some(2));
        assert_eq!(items[2].best_stars, None);
        assert_eq!(items[1].why, "due today, last played 3 days ago");
    }

    #[test]
    fn done_wins_over_the_plan_and_an_empty_library_has_no_state() {
        let p = [prog("a", 2, 7, 10)];
        assert_eq!(
            today_state(&[course("piano")], &p, &[], 10, true, 4),
            Some(TodayState::Done { xp: 50, streak: 4 })
        );
        assert_eq!(today_state(&[], &[], &[], 10, false, 0), None);
    }

    #[test]
    fn a_finished_library_still_plans_a_warm_up_and_a_course_without_lessons_has_no_state() {
        let p = [
            prog("a", 3, 9, 30),
            prog("b", 3, 9, 30),
            prog("c", 3, 9, 30),
        ];
        let s = today_state(&[course("piano")], &p, &[], 10, false, 0);
        assert!(matches!(s, Some(TodayState::Plan(_))));
        let s = today_state(
            &[Course {
                units: vec![],
                ..course("piano")
            }],
            &[],
            &[],
            10,
            false,
            0,
        );
        assert_eq!(s, None);
    }

    fn cal(counted: &[bool]) -> Vec<CalendarDay> {
        counted
            .iter()
            .enumerate()
            .map(|(i, c)| CalendarDay {
                day: i as i64,
                active_secs: 0.0,
                counted: *c,
            })
            .collect()
    }

    #[test]
    fn the_week_runs_monday_to_sunday_across_a_week_boundary() {
        // Today is Wednesday (2). Monday and Tuesday were Played and Missed; the rest is ahead.
        let days = cal(&[true, true, true, false, false]);
        assert_eq!(
            week_cells(&days, 2),
            [
                WeekCell::Played,
                WeekCell::Missed,
                WeekCell::TodayOpen,
                WeekCell::Future,
                WeekCell::Future,
                WeekCell::Future,
                WeekCell::Future
            ]
        );
        // On a Sunday the whole week is behind.
        let days = cal(&[false, true, true, true, true, true, true, true]);
        let w = week_cells(&days, 6);
        assert_eq!(w[0], WeekCell::Played);
        assert_eq!(w[6], WeekCell::TodayDone);
    }

    #[test]
    fn days_before_the_history_count_as_missed() {
        let w = week_cells(&cal(&[false]), 3);
        assert_eq!(w[0], WeekCell::Missed);
        assert_eq!(w[3], WeekCell::TodayOpen);
    }

    #[test]
    fn cards_tell_where_you_are_in_a_course() {
        let yours: HashSet<String> = HashSet::new();
        let fresh = course_card(&course("piano"), &[], &yours);
        assert_eq!(
            (fresh.cta, fresh.next.as_str()),
            ("Start", "First: Lesson a")
        );
        assert_eq!(
            (fresh.units, fresh.lessons, fresh.done, fresh.tag),
            (1, 3, 0, CourseTag::BuiltIn)
        );
        let part = course_card(&course("piano"), &[prog("a", 1, 9, 10)], &yours);
        assert_eq!(
            (part.cta, part.next.as_str(), part.done),
            ("Continue", "Next: Lesson b", 1)
        );
        let all = [
            prog("a", 1, 9, 10),
            prog("b", 1, 9, 10),
            prog("c", 1, 9, 10),
        ];
        let fin = course_card(&course("piano"), &all, &yours);
        assert_eq!(
            (fin.cta, fin.next.as_str()),
            ("Replay", "All 3 lessons done")
        );
        let skipped = LessonProgress {
            skipped: true,
            ..LessonProgress::new("piano", "a")
        };
        assert_eq!(
            course_card(&course("piano"), &[skipped], &yours).cta,
            "Continue"
        );
    }

    #[test]
    fn the_view_ties_the_pieces_together() {
        let p = [prog("a", 1, 9, 30)];
        let days = cal(&[true, false, false]);
        let s = Standing {
            progress: &p,
            weak_tags: &[],
            today: 10,
            practice_done: false,
            streak: 3,
            calendar: &days,
            weekday: 2,
        };
        let v = LearnView::build(&[course("piano")], &HashSet::new(), &s);
        assert!(matches!(v.today, Some(TodayState::Plan(_))));
        assert_eq!((v.weekday, v.streak, v.cards.len()), (2, 3, 1));
        assert_eq!(v.week[2], WeekCell::TodayOpen);
        let (card, your) = v.your_card().unwrap();
        assert_eq!(
            (card.id.as_str(), your.next_up.as_ref().unwrap().1.as_str()),
            ("piano", "Lesson b")
        );
        let none = LearnView::build(&[], &HashSet::new(), &s);
        assert!(none.today.is_none() && none.your_card().is_none());
    }

    #[test]
    fn your_course_is_the_first_one_in_progress_else_the_first() {
        let yours = HashSet::new();
        let fresh = course_card(&course("a"), &[], &yours);
        let mut started = course_card(&course("b"), &[prog("a", 1, 9, 10)], &yours);
        started.done = 1;
        let mut finished = course_card(&course("c"), &[], &yours);
        finished.cta = "Replay";
        finished.done = 3;
        assert_eq!(
            your_course_index(&[fresh.clone(), started.clone()]),
            Some(1)
        );
        assert_eq!(
            your_course_index(&[finished.clone(), fresh.clone(), started]),
            Some(2)
        );
        assert_eq!(your_course_index(&[fresh, finished]), Some(0));
        assert_eq!(your_course_index(&[]), None);
    }

    #[test]
    fn next_up_names_the_unit_and_the_lesson() {
        let p = [prog("a", 1, 9, 10), prog("b", 1, 9, 10)];
        let up = next_up(&course("piano"), &p).unwrap();
        assert_eq!(
            up,
            ("Next up · Unit 1 · U".to_string(), "Lesson c".to_string())
        );
        let all = [
            prog("a", 1, 9, 10),
            prog("b", 1, 9, 10),
            prog("c", 1, 9, 10),
        ];
        assert_eq!(next_up(&course("piano"), &all), None);
    }

    #[test]
    fn tags_tell_built_in_community_and_yours_apart() {
        let mut yours = HashSet::new();
        yours.insert("mine".to_string());
        yours.insert("community.abc".to_string());
        let c = |id| course_card(&course(id), &[], &yours);
        assert_eq!(c("piano").tag, CourseTag::BuiltIn);
        assert_eq!(c("community.xyz").tag, CourseTag::Community);
        assert_eq!(c("mine").tag, CourseTag::Yours);
        assert_eq!(c("community.abc").tag, CourseTag::Yours);
        assert!(c("mine").shareable && !c("piano").shareable && !c("community.xyz").shareable);
    }
}
