//! Learn: Today's session and the course list.
//!
//! The page state is a pure [`data::LearnView`], built when the scene opens (and on "Try
//! again"); `render` only draws it and carries the player's choices out as flags that
//! `update` turns into events.

pub mod data;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::collections::HashSet;
use std::time::Duration;

use chrono::Datelike;

use crate::NeothesiaEvent;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::course::schedule::LessonKey;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::shell::{SidebarItem, content_rect};
use data::{LearnView, Standing, TodayState};
use view::{Outcome, TAB_COURSES, TAB_TODAY};

/// What a start or navigation click does: the event, and for a session the practice queue to
/// set first (the plan's steps after the first).
#[derive(Debug)]
pub struct Step {
    pub event: NeothesiaEvent,
    pub practice_queue: Option<Vec<LessonKey>>,
}

fn start_lesson(key: &LessonKey) -> NeothesiaEvent {
    NeothesiaEvent::StartLesson {
        course_id: key.0.clone(),
        lesson_id: key.1.clone(),
    }
}

/// What starting Today's state does: a session runs its first step now and queues the rest, a
/// brand-new player's first lesson runs on its own, and a finished day has nothing to start.
pub fn start_of(today: &TodayState) -> Option<Step> {
    match today {
        TodayState::FirstLesson { key, .. } => Some(Step {
            event: start_lesson(key),
            practice_queue: None,
        }),
        TodayState::Plan(items) => {
            let (first, rest) = items.split_first()?;
            Some(Step {
                event: start_lesson(&first.key),
                practice_queue: Some(rest.iter().map(|i| i.key.clone()).collect()),
            })
        }
        TodayState::Done { .. } => None,
    }
}

/// The step the page's outcome asks for, if any. The reload is handled apart.
pub fn step_of(out: &Outcome, today: Option<&TodayState>) -> Option<Step> {
    let plain = |event| {
        Some(Step {
            event,
            practice_queue: None,
        })
    };
    if out.start
        && let Some(step) = today.and_then(start_of)
    {
        return Some(step);
    }
    if let Some(id) = &out.open_course {
        return plain(NeothesiaEvent::ShowCourse(id.clone()));
    }
    if let Some(id) = &out.share {
        return plain(NeothesiaEvent::ShareToCommunity(ShareTarget::Course(
            id.clone(),
        )));
    }
    if out.community {
        return plain(NeothesiaEvent::ShowCommunity);
    }
    if out.library {
        return plain(NeothesiaEvent::ShowSongLibrary(None));
    }
    match out.tab {
        Some(TAB_TODAY) => plain(NeothesiaEvent::StartPractice),
        Some(TAB_COURSES) => plain(NeothesiaEvent::ShowCourses),
        _ => None,
    }
}

/// Monday = 0, like Profile's calendar.
fn today_weekday() -> u8 {
    chrono::Local::now().weekday().num_days_from_monday() as u8
}

/// Read everything the page shows. Touches the file system and the database, so call it from
/// `new` or `update`, never from `render`.
fn load(ctx: &Context) -> LearnView {
    let courses = crate::scene::courses::load_all_courses();
    let progress: Vec<_> = courses
        .iter()
        .flat_map(|c| {
            ctx.song_library_db
                .lesson_progress(&c.id)
                .unwrap_or_else(|e| {
                    log::warn!("Could not read lesson progress for '{}': {e}", c.id);
                    Vec::new()
                })
        })
        .collect();
    let weak_tags = crate::coach::advice::weak_tag_names(&ctx.song_library_db, &courses);
    let yours: HashSet<String> = crate::community::share::user_courses()
        .into_iter()
        .map(|(c, _)| c.id)
        .collect();
    let today = crate::scene::courses::today();
    let snapshot = ctx.progress.as_ref().map(|e| e.snapshot());
    let standing = Standing {
        progress: &progress,
        weak_tags: &weak_tags,
        today,
        practice_done: ctx
            .progress
            .as_ref()
            .is_some_and(|e| e.practice_done_today(today)),
        streak: snapshot.as_ref().map_or(0, |s| s.streak.current),
        calendar: snapshot.as_ref().map_or(&[], |s| &s.calendar),
        weekday: today_weekday(),
    };
    LearnView::build(&courses, &yours, &standing)
}

pub struct LearnScene {
    tab: usize,
    view: LearnView,
    pending: Outcome,
}

impl LearnScene {
    pub fn new(ctx: &mut Context, tab: usize) -> Self {
        ctx.lesson = None;
        ctx.practice_run = false;
        ctx.practice_size = 0;
        ctx.practice_queue.clear();
        ctx.progress_touch();
        Self {
            tab,
            view: load(ctx),
            pending: Outcome::default(),
        }
    }
}

impl PlyScene for LearnScene {
    fn on_data_changed(&mut self, ctx: &mut Context) {
        self.view = load(ctx);
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(if self.tab == TAB_COURSES {
            crate::nav::Route::Courses { course: None }
        } else {
            crate::nav::Route::Practice
        })
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Learn)
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let out = std::mem::take(&mut self.pending);
        if out.reload {
            self.view = load(ctx);
            return None;
        }
        let step = step_of(&out, self.view.today.as_ref())?;
        if let Some(queue) = step.practice_queue {
            ctx.practice_size = queue.len() + 1;
            ctx.practice_queue = queue;
            ctx.practice_run = true;
            ctx.practice_passed = false;
        }
        Some(step.event)
    }

    fn render(&mut self, _ctx: &mut Context) {
        let out = view::draw(&self.view, self.tab, content_rect());
        self.pending.absorb(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::learn::view::tests::plan_item;

    fn key(id: &str) -> LessonKey {
        ("piano".to_string(), id.to_string())
    }

    fn is_start(event: &NeothesiaEvent, id: &str) -> bool {
        matches!(event, NeothesiaEvent::StartLesson { course_id, lesson_id } if course_id == "piano" && lesson_id == id)
    }

    #[test]
    fn a_session_starts_its_first_step_and_queues_the_rest() {
        let today = TodayState::Plan(vec![
            plan_item(1, "a"),
            plan_item(2, "b"),
            plan_item(3, "c"),
        ]);
        let step = start_of(&today).unwrap();
        assert!(is_start(&step.event, "a"), "{:?}", step.event);
        assert_eq!(step.practice_queue, Some(vec![key("b"), key("c")]));
        let one = TodayState::Plan(vec![plan_item(1, "a")]);
        assert_eq!(start_of(&one).unwrap().practice_queue, Some(vec![]));
    }

    #[test]
    fn the_first_lesson_runs_alone_and_a_done_day_has_nothing_to_start() {
        let first = TodayState::FirstLesson {
            key: key("find-c"),
            title: "Find middle C".into(),
        };
        let step = start_of(&first).unwrap();
        assert!(is_start(&step.event, "find-c"), "{:?}", step.event);
        assert_eq!(step.practice_queue, None);
        assert!(start_of(&TodayState::Done { xp: 50, streak: 3 }).is_none());
        assert!(start_of(&TodayState::Plan(vec![])).is_none());
    }

    #[test]
    fn the_outcome_maps_to_the_events_the_old_pages_sent() {
        let today = TodayState::Plan(vec![plan_item(1, "a"), plan_item(2, "b")]);
        let ask = |out: Outcome| step_of(&out, Some(&today)).map(|s| s.event);
        assert!(is_start(
            &ask(Outcome {
                start: true,
                ..Outcome::default()
            })
            .unwrap(),
            "a"
        ));
        assert!(matches!(
            ask(Outcome { open_course: Some("piano".into()), ..Outcome::default() }),
            Some(NeothesiaEvent::ShowCourse(id)) if id == "piano"
        ));
        assert!(matches!(
            ask(Outcome { share: Some("mine".into()), ..Outcome::default() }),
            Some(NeothesiaEvent::ShareToCommunity(ShareTarget::Course(id))) if id == "mine"
        ));
        assert!(matches!(
            ask(Outcome {
                community: true,
                ..Outcome::default()
            }),
            Some(NeothesiaEvent::ShowCommunity)
        ));
        assert!(matches!(
            ask(Outcome {
                library: true,
                ..Outcome::default()
            }),
            Some(NeothesiaEvent::ShowSongLibrary(None))
        ));
        assert!(matches!(
            ask(Outcome {
                tab: Some(TAB_TODAY),
                ..Outcome::default()
            }),
            Some(NeothesiaEvent::StartPractice)
        ));
        assert!(matches!(
            ask(Outcome {
                tab: Some(TAB_COURSES),
                ..Outcome::default()
            }),
            Some(NeothesiaEvent::ShowCourses)
        ));
        assert!(ask(Outcome::default()).is_none());
        // Start with nothing to start does nothing.
        assert!(
            step_of(
                &Outcome {
                    start: true,
                    ..Outcome::default()
                },
                None
            )
            .is_none()
        );
    }
}
