//! Course page: the lesson path and the lesson panel.
//!
//! The page state is a pure [`data::CoursePage`], built when the scene opens and after a skip;
//! `render` only draws it and carries the player's choices out as flags that `update` turns
//! into changes of the selection or events.

pub mod data;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::time::Duration;

use crate::NeothesiaEvent;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::shell::{SidebarItem, content_rect};
use data::{CoursePage, UiState};
use view::Outcome;

/// What the page's outcome asks for beyond changing what is selected or open.
#[derive(Debug)]
pub enum Action {
    None,
    Event(Box<NeothesiaEvent>),
    /// Mark this lesson skipped, then show the path again.
    Skip(String),
}

/// Apply the outcome to the selection and say what else it asks for. "Polish weakest lesson"
/// only selects: the player starts it from the panel.
pub fn apply(page: &CoursePage, ui: &mut UiState, out: &Outcome) -> Action {
    if let Some(unit) = out.toggle_unit {
        ui.toggle_unit(unit);
    }
    if let Some(id) = &out.select {
        ui.select(page, id);
    }
    if out.polish
        && let Some(id) = &page.weakest
    {
        ui.select(page, id);
    }
    if out.back {
        return Action::Event(Box::new(NeothesiaEvent::ShowCourses));
    }
    if out.share {
        return Action::Event(Box::new(NeothesiaEvent::ShareToCommunity(
            ShareTarget::Course(page.course.id.clone()),
        )));
    }
    if out.community {
        return Action::Event(Box::new(NeothesiaEvent::ShowCommunity));
    }
    let Some(lesson_id) = ui.selected.clone() else {
        return Action::None;
    };
    if out.start {
        return Action::Event(Box::new(NeothesiaEvent::StartLesson {
            course_id: page.course.id.clone(),
            lesson_id,
        }));
    }
    if out.skip {
        return Action::Skip(lesson_id);
    }
    Action::None
}

/// Read the course, the player's progress and the input setup. Touches the file system and the
/// database, so call it from `new` or `update`, never from `render`.
fn load(ctx: &Context, course_id: &str) -> Option<CoursePage> {
    let course = crate::scene::courses::load_all_courses()
        .into_iter()
        .find(|c| c.id == course_id)?;
    let shareable = crate::community::share::user_courses()
        .iter()
        .any(|(c, _)| c.id == course.id);
    let progress = read_progress(ctx, &course.id);
    let mic_only = crate::scene::courses::is_mic_only(&ctx.midi_input.devices());
    Some(CoursePage::build(
        course,
        progress,
        mic_only,
        shareable,
        crate::scene::courses::today(),
    ))
}

fn read_progress(ctx: &Context, course_id: &str) -> Vec<crate::course::LessonProgress> {
    ctx.song_library_db
        .lesson_progress(course_id)
        .unwrap_or_else(|e| {
            log::warn!("Could not read lesson progress for '{course_id}': {e}");
            Vec::new()
        })
}

pub struct CourseScene {
    course_id: String,
    /// `None` when the course could not be found: the scene sends the player back.
    page: Option<CoursePage>,
    ui: UiState,
    pending: Outcome,
}

impl CourseScene {
    pub fn new(ctx: &mut Context, course_id: String) -> Self {
        ctx.lesson = None;
        ctx.practice_run = false;
        ctx.practice_size = 0;
        ctx.practice_queue.clear();
        let page = load(ctx, &course_id);
        let ui = page.as_ref().map(UiState::new).unwrap_or_default();
        Self {
            course_id,
            page,
            ui,
            pending: Outcome::default(),
        }
    }

    /// Re-read the progress; the next lesson becomes the selected one.
    fn refresh(&mut self, ctx: &Context) {
        let Some(old) = self.page.take() else { return };
        let progress = read_progress(ctx, &old.course.id);
        let page = CoursePage::build(
            old.course,
            progress,
            old.mic_only,
            old.view.shareable,
            old.today,
        );
        self.ui.selected = page.default_selection();
        self.page = Some(page);
    }
}

impl PlyScene for CourseScene {
    fn on_data_changed(&mut self, ctx: &mut Context) {
        self.refresh(ctx);
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Courses {
            course: Some(self.course_id.clone()),
        })
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Learn)
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let Some(page) = &self.page else {
            return Some(NeothesiaEvent::ShowCourses);
        };
        let out = std::mem::take(&mut self.pending);
        match apply(page, &mut self.ui, &out) {
            Action::None => None,
            Action::Event(event) => Some(*event),
            Action::Skip(lesson_id) => {
                if let Err(e) = ctx.song_library_db.skip_lesson(&page.course.id, &lesson_id) {
                    log::warn!("Could not save skipped lesson: {e}");
                    ctx.toast.show("Could not skip the lesson".to_string());
                }
                self.refresh(ctx);
                None
            }
        }
    }

    fn render(&mut self, _ctx: &mut Context) {
        if let Some(page) = &self.page {
            let out = view::draw(page, &self.ui, content_rect());
            self.pending.absorb(out);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::model::{NoteSource, Unit};
    use crate::course::{Course, Hands, Lesson, LessonProgress};

    fn lesson(id: &str) -> Lesson {
        Lesson {
            id: id.into(),
            title: format!("Lesson {id}"),
            instruction: String::new(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: None,
            },
            hands: Hands::Right,
            tags: vec![],
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn page(progress: Vec<LessonProgress>) -> CoursePage {
        let course = Course {
            id: "piano".into(),
            title: "Piano from zero".into(),
            description: String::new(),
            units: vec![Unit {
                id: "u".into(),
                title: "First".into(),
                lessons: vec![lesson("a"), lesson("b"), lesson("c")],
            }],
        };
        CoursePage::build(course, progress, false, true, 100)
    }

    fn passed(id: &str, stars: u8) -> LessonProgress {
        LessonProgress {
            best_stars: stars,
            best_accuracy: 0.9,
            attempts: 1,
            ..LessonProgress::new("piano", id)
        }
    }

    fn act(page: &CoursePage, ui: &mut UiState, out: Outcome) -> Action {
        apply(page, ui, &out)
    }

    fn start_of(action: Action) -> (String, String) {
        match action {
            Action::Event(e) => match *e {
                NeothesiaEvent::StartLesson {
                    course_id,
                    lesson_id,
                } => (course_id, lesson_id),
                _ => panic!("expected StartLesson"),
            },
            _ => panic!("expected an event"),
        }
    }

    #[test]
    fn start_fires_start_lesson_with_the_selected_lesson() {
        let p = page(vec![passed("a", 2)]);
        let mut ui = UiState::new(&p);
        let (course_id, lesson_id) = start_of(act(
            &p,
            &mut ui,
            Outcome {
                start: true,
                ..Outcome::default()
            },
        ));
        assert_eq!((course_id.as_str(), lesson_id.as_str()), ("piano", "b"));

        let (_, lesson_id) = start_of(act(
            &p,
            &mut ui,
            Outcome {
                select: Some("a".into()),
                start: true,
                ..Outcome::default()
            },
        ));
        assert_eq!(lesson_id, "a");
    }

    #[test]
    fn a_locked_lesson_cannot_be_selected_or_started() {
        let p = page(vec![]);
        let mut ui = UiState::new(&p);
        let (_, lesson_id) = start_of(act(
            &p,
            &mut ui,
            Outcome {
                select: Some("c".into()),
                start: true,
                ..Outcome::default()
            },
        ));
        assert_eq!(lesson_id, "a");
    }

    #[test]
    fn polish_selects_the_weakest_lesson_and_does_not_start_it() {
        let p = page(vec![passed("a", 3), passed("b", 1), passed("c", 3)]);
        let mut ui = UiState::new(&p);
        assert!(matches!(
            act(
                &p,
                &mut ui,
                Outcome {
                    polish: true,
                    ..Outcome::default()
                }
            ),
            Action::None
        ));
        assert_eq!(ui.selected.as_deref(), Some("b"));
        assert!(ui.expanded.contains(&0));
    }

    #[test]
    fn skip_asks_to_skip_the_selected_lesson() {
        let p = page(vec![]);
        let mut ui = UiState::new(&p);
        assert!(matches!(
            act(&p, &mut ui, Outcome { skip: true, ..Outcome::default() }),
            Action::Skip(id) if id == "a"
        ));
    }

    #[test]
    fn the_other_buttons_map_to_the_events_the_old_page_sent() {
        let p = page(vec![]);
        let mut ui = UiState::new(&p);
        let event = |out: Outcome, ui: &mut UiState| match apply(&p, ui, &out) {
            Action::Event(e) => Some(*e),
            _ => None,
        };
        assert!(matches!(
            event(
                Outcome {
                    back: true,
                    ..Outcome::default()
                },
                &mut ui
            ),
            Some(NeothesiaEvent::ShowCourses)
        ));
        assert!(matches!(
            event(Outcome { share: true, ..Outcome::default() }, &mut ui),
            Some(NeothesiaEvent::ShareToCommunity(ShareTarget::Course(id))) if id == "piano"
        ));
        assert!(matches!(
            event(
                Outcome {
                    community: true,
                    ..Outcome::default()
                },
                &mut ui
            ),
            Some(NeothesiaEvent::ShowCommunity)
        ));
        assert!(event(Outcome::default(), &mut ui).is_none());
    }

    #[test]
    fn nothing_selected_starts_nothing() {
        let mut c = page(vec![]);
        c.course.units.clear();
        let p = CoursePage::build(c.course, vec![], false, false, 100);
        let mut ui = UiState::new(&p);
        assert!(matches!(
            act(
                &p,
                &mut ui,
                Outcome {
                    start: true,
                    skip: true,
                    ..Outcome::default()
                }
            ),
            Action::None
        ));
    }
}
