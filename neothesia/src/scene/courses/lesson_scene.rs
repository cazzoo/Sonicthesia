//! The lesson flow around the playing scene: instruction card, between-step and offer
//! cards, and the result screen. The ladder state lives in `Context::lesson`; the cards are
//! built in `lesson_data` and drawn by `lesson_view`.

use super::lesson_data::{
    CardModel, DrillText, Finished, Identity, Leave, NextLesson, Steps, between_miss, between_pass,
    drill_result_card, instruction_card, leave_run, offers_card, result_card, top_bar,
};
use super::lesson_view::{self, Action};
use super::{
    DrillInfo, LessonPlay, LessonSession, chord_warning, hand_name, is_mic_only, lesson_tracks,
    load_all_courses, today,
};
use crate::NeothesiaEvent;
use crate::context::Context;
use crate::course::{
    Course, Ladder, LessonProgress, Offer, RungOutcome, Unit, is_unlocked, lesson_song,
    lesson_stars,
};
use crate::progress::engine::Reward;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::shell::content_rect;
use std::time::Duration;

/// What the next press of the primary button does; the card itself is `LessonScene::card`.
enum Phase {
    Instruction,
    Between,
    Offers(Vec<Offer>),
    Result,
}

pub struct LessonScene {
    phase: Phase,
    card: CardModel,
    identity: Identity,
    steps: Steps,
    /// True until the card has been drawn once, so it can set its default focus.
    entered: bool,
    /// What the player chose in `render`, handled in `update`.
    action: Option<Action>,
}

/// Leaving a lesson returns to the page it was started from (course, Today's practice, or
/// the song for a drill).
fn exit_event() -> NeothesiaEvent {
    NeothesiaEvent::Back
}

fn steps_of(s: &LessonSession) -> Steps {
    Steps {
        passed: s.passed_rungs,
        total: s.passed_rungs + s.ladder.remaining(),
    }
}

fn xp_since(ctx: &Context, mark: usize) -> u32 {
    ctx.run_rewards
        .iter()
        .skip(mark)
        .map(|r| match r {
            Reward::Xp(line) => line.xp,
            _ => 0,
        })
        .sum()
}

/// "Unit {u} · {title}" data for a lesson of `course`.
fn next_lesson(course: &Course, lesson_id: &str) -> Option<NextLesson> {
    course.units.iter().enumerate().find_map(|(u, unit)| {
        unit.lessons
            .iter()
            .find(|l| l.id == lesson_id)
            .map(|l| NextLesson {
                unit_number: u + 1,
                title: l.title.clone(),
            })
    })
}

impl LessonScene {
    fn build(ctx: &Context, phase: Phase, card: CardModel, identity: Identity) -> Self {
        let steps = ctx.lesson.as_ref().map(steps_of).unwrap_or(Steps {
            passed: 0,
            total: 1,
        });
        Self {
            phase,
            card,
            identity,
            steps,
            entered: true,
            action: None,
        }
    }

    /// Who the cards speak about, and where Back leads.
    fn identity_for(ctx: &Context, mic_only: bool) -> Option<Identity> {
        let s = ctx.lesson.as_ref()?;
        let chords = s
            .lesson()
            .is_some_and(|l| chord_warning(l, mic_only).is_some());
        let drill = s.drill.as_ref().map(|d| DrillText {
            song: d.song_title.clone(),
            first_bar: d.first_bar,
            last_bar: d.last_bar,
        });
        let leave = Leave::resolve(drill.is_some(), ctx.lesson_leave);
        Some(Identity::new(&s.course, &s.lesson_id, leave, drill, chords))
    }

    /// The instruction card for the ladder's current step.
    fn instruction(ctx: &Context, identity: &Identity) -> Option<CardModel> {
        let s = ctx.lesson.as_ref()?;
        let rung = s.ladder.current()?;
        Some(CardModel::Instruction(instruction_card(
            identity,
            rung,
            s.ladder.next(),
            steps_of(s),
        )))
    }

    fn fresh(ctx: &mut Context) -> Option<Self> {
        let mic_only = is_mic_only(&ctx.midi_input.devices());
        let identity = Self::identity_for(ctx, mic_only)?;
        let card = Self::instruction(ctx, &identity)?;
        Some(Self::build(ctx, Phase::Instruction, card, identity))
    }

    /// Start a lesson: build its ladder in the context and show the instruction card.
    /// `None` when the lesson cannot be found or rendered (the user sees a toast).
    pub fn begin(ctx: &mut Context, course_id: &str, lesson_id: &str) -> Option<Self> {
        let courses = load_all_courses();
        let Some(course) = courses.into_iter().find(|c| c.id == course_id) else {
            ctx.toast.show("Course not found".to_string());
            return None;
        };
        let Some(lesson) = course.lesson(lesson_id) else {
            ctx.toast.show("Lesson not found".to_string());
            return None;
        };
        let progress = ctx
            .song_library_db
            .lesson_progress(course_id)
            .unwrap_or_default();
        let is_review = progress
            .iter()
            .any(|p| p.lesson_id == lesson_id && p.is_due(today()));
        let ladder = if is_review {
            Ladder::review(lesson.hands, lesson.goal)
        } else {
            Ladder::new(lesson.hands, lesson.goal)
        };
        ctx.lesson = Some(LessonSession {
            course,
            lesson_id: lesson_id.to_string(),
            ladder,
            is_review,
            review_penalized: false,
            drill: None,
            passed_rungs: 0,
            last_accuracy: 0.0,
        });
        Self::fresh(ctx)
    }

    /// Start a drill on a weak passage of the song at `song_path`.
    pub fn begin_drill(
        ctx: &mut Context,
        song_path: &std::path::Path,
        section: &crate::coach::analysis::WeakSection,
    ) -> Option<Self> {
        let roles = ctx.song_library_db.track_roles(song_path);
        let lesson = crate::course::drill_lesson(song_path, section, roles);
        if let Err(e) = super::lesson_notes(&lesson, &ctx.song_library_db) {
            log::error!("Cannot drill {song_path:?}: {e}");
            ctx.toast
                .show("This passage cannot be practiced".to_string());
            return None;
        }
        let offset_secs = midi_file::MidiFile::new(song_path)
            .map(|f| {
                crate::coach::bars::BarMap::from_file(&f)
                    .bar_range_secs(section.first_bar, section.last_bar)
                    .0
            })
            .unwrap_or(0.0);
        let ladder = Ladder::new(lesson.hands, lesson.goal);
        let course = Course {
            id: "drill".into(),
            title: "Practice".into(),
            description: String::new(),
            units: vec![Unit {
                id: "drill".into(),
                title: "Practice".into(),
                lessons: vec![lesson],
            }],
        };
        let song_title = song_path
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        ctx.practice_queue.clear();
        ctx.lesson = Some(LessonSession {
            course,
            lesson_id: "drill".into(),
            ladder,
            is_review: false,
            review_penalized: false,
            drill: Some(DrillInfo {
                song_path: song_path.to_path_buf(),
                offset_secs,
                first_bar: section.first_bar,
                last_bar: section.last_bar,
                song_title,
            }),
            passed_rungs: 0,
            last_accuracy: 0.0,
        });
        Self::fresh(ctx)
    }

    /// Report a finished rung and decide which card comes next.
    pub fn after_rung(ctx: &mut Context, accuracy: f32) -> Option<Self> {
        let mic_only = is_mic_only(&ctx.midi_input.devices());
        // Who the cards speak about, before finishing may end Today's run.
        let identity = Self::identity_for(ctx, mic_only)?;
        let s = ctx.lesson.as_mut()?;
        s.last_accuracy = accuracy;
        let goal = s.lesson().map(|l| l.goal).unwrap_or(0.8);
        let rung = s.ladder.current();
        let outcome = s.ladder.report(accuracy);
        let lesson_hands = s.lesson().map(|l| l.hands);
        let missed_target = outcome == RungOutcome::Failed
            && rung
                .is_some_and(|r| !r.learn_mode && r.speed >= 1.0 && Some(r.hand) == lesson_hands);
        if missed_target && s.is_review && !s.review_penalized {
            // A review that misses the target tempo counts as 0 stars for the schedule.
            s.review_penalized = true;
            let (course_id, lesson_id) = (s.course.id.clone(), s.lesson_id.clone());
            let repo = &ctx.song_library_db;
            if let Some(mut p) = repo
                .lesson_progress(&course_id)
                .unwrap_or_default()
                .into_iter()
                .find(|p| p.lesson_id == lesson_id)
            {
                p.record_run(0, accuracy, today(), true);
                if let Err(e) = repo.save_lesson_progress(&p) {
                    log::warn!("Could not save lesson progress: {e}");
                }
            }
        }
        let s = ctx.lesson.as_mut()?;
        if outcome == RungOutcome::Passed {
            s.passed_rungs += 1;
        }
        let (phase, card) = if s.ladder.current().is_none() {
            Self::finish(ctx, &identity)
        } else if outcome == RungOutcome::Passed {
            let done = s.passed_rungs;
            let card = between_pass(
                accuracy,
                rung.is_some_and(|r| r.learn_mode),
                done,
                s.ladder.current(),
            );
            (Phase::Between, CardModel::Between(card))
        } else {
            let offers = s.ladder.offers();
            let current = s.ladder.current()?;
            if offers.is_empty() {
                (
                    Phase::Between,
                    CardModel::Between(between_miss(accuracy, goal, current, s.ladder.fails())),
                )
            } else {
                let card = offers_card(current, &offers);
                (Phase::Offers(offers), CardModel::Offers(card))
            }
        };
        Some(Self::build(ctx, phase, card, identity))
    }

    /// Save stars, accuracy and the review step; returns the result phase and its card.
    fn finish(ctx: &mut Context, identity: &Identity) -> (Phase, CardModel) {
        let Some(s) = ctx.lesson.as_ref() else {
            return (
                Phase::Instruction,
                CardModel::Result(result_card(identity, &Finished::default())),
            );
        };
        let goal = s.lesson().map(|l| l.goal).unwrap_or(0.8);
        let accuracy = s.ladder.final_accuracy().unwrap_or(s.last_accuracy);
        let stars = lesson_stars(s.ladder.final_accuracy(), goal);
        if let Some(drill) = identity.drill.as_ref() {
            // Drills earn no stars and leave lesson progress alone.
            let mut speeds = Vec::new();
            let mut walk = s.ladder.restart();
            for _ in 0..64 {
                let Some(r) = walk.current() else { break };
                if !r.learn_mode {
                    speeds.push(r.speed);
                }
                walk.report(1.0);
            }
            return (
                Phase::Result,
                CardModel::Drill(drill_result_card(drill, accuracy, &speeds)),
            );
        }
        let course_id = s.course.id.clone();
        let lesson_id = s.lesson_id.clone();
        let is_review = s.is_review && !s.review_penalized;
        let tags = s.lesson().map(|l| l.tags.clone()).unwrap_or_default();
        let repo = &ctx.song_library_db;
        let mut p = repo
            .lesson_progress(&course_id)
            .unwrap_or_default()
            .into_iter()
            .find(|p| p.lesson_id == lesson_id)
            .unwrap_or_else(|| LessonProgress::new(&course_id, &lesson_id));
        let previous_best = p.best_stars;
        let previous_accuracy = (p.attempts > 0).then_some(p.best_accuracy);
        p.record_run(stars, accuracy, today(), is_review);
        if let Err(e) = repo.save_lesson_progress(&p) {
            log::warn!("Could not save lesson progress: {e}");
        }
        // Unit / course completion: the lesson just passed for the first time and every
        // lesson of the unit / course is now passed.
        let after = repo.lesson_progress(&course_id).unwrap_or_default();
        let passed = |id: &str| after.iter().any(|q| q.lesson_id == id && q.passed());
        let newly = previous_best == 0 && stars >= 1;
        let unit = s
            .course
            .units
            .iter()
            .position(|u| u.lessons.iter().any(|l| l.id == lesson_id));
        let unit_completed =
            newly && unit.is_some_and(|u| s.course.units[u].lessons.iter().all(|l| passed(&l.id)));
        let course_completed = newly && s.course.lessons().all(|l| passed(&l.id));
        let rewards_mark = ctx.run_rewards.len();
        if stars >= 1 {
            ctx.practice_passed = true;
            ctx.progress_event(crate::progress::events::ProgressEvent::LessonFinished {
                course_id,
                lesson_id,
                stars,
                previous_best,
                is_review,
                tags,
                unit_completed,
                course_completed,
            });
        }
        let xp = xp_since(ctx, rewards_mark);
        let session = Self::finish_practice_if_last(ctx);
        let next = Self::next_target(ctx).and_then(|(course, lesson)| match ctx.lesson.as_ref() {
            Some(s) if s.course.id == course => next_lesson(&s.course, &lesson),
            _ => load_all_courses()
                .into_iter()
                .find(|c| c.id == course)
                .and_then(|c| next_lesson(&c, &lesson)),
        });
        let streak = ctx
            .progress
            .as_ref()
            .map_or(0, |e| e.snapshot().streak.current);
        let done = Finished {
            stars,
            accuracy,
            previous_best: previous_accuracy,
            unit_completed: unit_completed.then(|| unit.map_or(0, |u| u + 1)),
            course_completed,
            xp,
            streak,
            session,
            next,
        };
        (
            Phase::Result,
            CardModel::Result(result_card(identity, &done)),
        )
    }

    /// Today's practice ends with its last part, but only pays if a part was actually passed.
    /// Returns the session's size and the XP it paid when it did.
    fn finish_practice_if_last(ctx: &mut Context) -> Option<(usize, u32)> {
        let earned = crate::progress::events::practice_earned(
            ctx.practice_run,
            ctx.practice_queue.is_empty(),
            ctx.practice_passed,
        );
        let size = ctx.practice_size.max(1);
        if ctx.practice_run && ctx.practice_queue.is_empty() {
            ctx.practice_run = false;
            ctx.practice_passed = false;
            ctx.practice_size = 0;
        }
        if !earned {
            return None;
        }
        let mark = ctx.run_rewards.len();
        ctx.progress_event(crate::progress::events::ProgressEvent::TodayPracticeFinished);
        Some((size, xp_since(ctx, mark)))
    }

    /// Event that plays the current rung.
    fn start_rung(&self, ctx: &mut Context) -> Option<NeothesiaEvent> {
        let s = ctx.lesson.as_ref()?;
        let lesson = s.lesson()?;
        let rung = s.ladder.current()?;
        let notes = match super::lesson_notes(lesson, &ctx.song_library_db) {
            Ok(n) => n,
            Err(e) => {
                log::error!("Lesson '{}' cannot be played: {e}", lesson.id);
                ctx.toast.show("This lesson cannot be played".to_string());
                return Some(exit_event());
            }
        };
        let song = match lesson_song(&lesson.title, &notes, lesson.bpm, lesson.beats_per_bar) {
            Ok(song) => song,
            Err(e) => {
                log::error!("Lesson '{}' cannot be rendered: {e}", lesson.id);
                ctx.toast.show("This lesson cannot be played".to_string());
                return Some(exit_event());
            }
        };
        let (rh_track, lh_track) = lesson_tracks(&song);
        let label = format!(
            "Rung {}/{} \u{00b7} {:.0} % speed \u{00b7} {}{}",
            s.passed_rungs + 1,
            s.passed_rungs + s.ladder.remaining(),
            rung.speed * 100.0,
            hand_name(rung.hand),
            if rung.learn_mode {
                " \u{00b7} Learn mode"
            } else {
                ""
            }
        );
        Some(NeothesiaEvent::StartLessonRung {
            song,
            play: LessonPlay {
                active: rung.hand,
                rh_track,
                lh_track,
                learn_mode: rung.learn_mode,
                speed: rung.speed,
                label,
                song_key: match &s.drill {
                    Some(d) => crate::coach::recorder::drill_key(&d.song_path.to_string_lossy()),
                    None => format!("lesson:{}/{}", s.course.id, s.lesson_id),
                },
                time_offset: s.drill.as_ref().map_or(0.0, |d| d.offset_secs),
            },
        })
    }

    /// Where "Next" leads: the practice queue, else the next unlocked lesson of the course.
    fn next_target(ctx: &Context) -> Option<(String, String)> {
        if ctx.lesson.as_ref().is_some_and(|s| s.drill.is_some()) {
            return None;
        }
        if let Some(first) = ctx.practice_queue.first() {
            return Some(first.clone());
        }
        let s = ctx.lesson.as_ref()?;
        let mut lessons = s.course.lessons();
        lessons.find(|l| l.id == s.lesson_id)?;
        let next = lessons.next()?;
        let progress = ctx
            .song_library_db
            .lesson_progress(&s.course.id)
            .unwrap_or_default();
        is_unlocked(&s.course, &progress, &next.id).then(|| (s.course.id.clone(), next.id.clone()))
    }

    /// Move on after Next or Skip.
    fn go_next(ctx: &mut Context) -> NeothesiaEvent {
        match Self::next_target(ctx) {
            Some((course_id, lesson_id)) => {
                if !ctx.practice_queue.is_empty() {
                    ctx.practice_queue.remove(0);
                }
                NeothesiaEvent::StartLesson {
                    course_id,
                    lesson_id,
                }
            }
            None => exit_event(),
        }
    }

    fn skip(ctx: &mut Context) -> NeothesiaEvent {
        Self::finish_practice_if_last(ctx);
        if let Some(s) = ctx.lesson.as_ref().filter(|s| s.drill.is_none())
            && let Err(e) = ctx.song_library_db.skip_lesson(&s.course.id, &s.lesson_id)
        {
            log::warn!("Could not save skipped lesson: {e}");
        }
        Self::go_next(ctx)
    }

    /// Back leaves Today's run too: nothing is left to continue.
    fn back(ctx: &mut Context) -> NeothesiaEvent {
        leave_run(
            &mut ctx.practice_run,
            &mut ctx.practice_passed,
            &mut ctx.practice_queue,
            &mut ctx.practice_size,
        );
        exit_event()
    }

    fn retry(&self, ctx: &mut Context) -> Option<NeothesiaEvent> {
        if let Some(s) = ctx.lesson.as_mut() {
            s.ladder = s.ladder.restart();
            s.passed_rungs = 0;
            s.is_review = false;
            s.review_penalized = false;
        }
        self.start_rung(ctx)
    }

    /// Apply an offer and show the instruction for the step it leads to.
    fn offered(&mut self, ctx: &mut Context, offer: Offer) {
        if let Some(s) = ctx.lesson.as_mut() {
            s.ladder.apply(offer);
        }
        if let Some(card) = Self::instruction(ctx, &self.identity) {
            self.steps = ctx.lesson.as_ref().map(steps_of).unwrap_or(self.steps);
            self.card = card;
            self.phase = Phase::Instruction;
            self.entered = true;
        }
    }

    fn handle(&mut self, ctx: &mut Context, action: Action) -> Option<NeothesiaEvent> {
        match (action, &self.phase) {
            (Action::Back, _) => Some(Self::back(ctx)),
            (Action::Skip, Phase::Instruction) => Some(Self::skip(ctx)),
            (Action::Start, Phase::Instruction | Phase::Between) => self.start_rung(ctx),
            (Action::Retry, Phase::Result) => self.retry(ctx),
            (Action::Next, Phase::Result) => Some(Self::go_next(ctx)),
            (Action::Offer(offer), Phase::Offers(offers)) if offers.contains(&offer) => {
                self.offered(ctx, offer);
                None
            }
            _ => None,
        }
    }
}

impl PlyScene for LessonScene {
    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        if ctx.lesson.is_none() {
            return Some(exit_event());
        }
        let action = self.action.take()?;
        self.handle(ctx, action)
    }

    fn render(&mut self, _ctx: &mut Context) {
        let top = top_bar(&self.identity, self.steps);
        let out = lesson_view::draw(&top, &self.card, self.entered, content_rect());
        self.entered = false;
        if out.action.is_some() {
            self.action = out.action;
        }
    }
}
