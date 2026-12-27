//! What the full-screen lesson cards say. Pure of `Context`: every card is a plain value built
//! from the lesson and the ladder, so the copy and its thresholds are unit-tested here and
//! the view only draws them.

use super::hand_name;
use crate::course::ladder::{SPEED_FLOOR, STAR2, STAR3, TRIES_BEFORE_OFFERS};
use crate::course::{Course, Hands, Offer, Rung};

/// A fraction as a whole percent, 0 to 100.
pub fn pct(v: f32) -> u32 {
    if v.is_finite() {
        (v * 100.0).round().clamp(0.0, 100.0) as u32
    } else {
        0
    }
}

/// Where Back goes; it names the page in the button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leave {
    Course,
    Learn,
    Song,
    Home,
    Back,
}

impl Leave {
    /// The page it was started from; with none, a drill names its song.
    pub fn resolve(drill: bool, origin: Option<Leave>) -> Self {
        origin.unwrap_or(if drill { Leave::Song } else { Leave::Back })
    }

    /// The button for the page Back really returns to: the page the run was started from.
    pub fn from_origin(origin: Option<&crate::nav::Route>) -> Self {
        use crate::nav::Route;
        match origin {
            Some(Route::Courses { course: Some(_) }) => Leave::Course,
            Some(Route::Courses { course: None } | Route::Practice) => Leave::Learn,
            Some(Route::Home) => Leave::Home,
            Some(Route::Song(_)) => Leave::Song,
            _ => Leave::Back,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Leave::Course => "Back to course",
            Leave::Learn => "Back to Learn",
            Leave::Song => "Back to song",
            Leave::Home => "Back to Home",
            Leave::Back => "Back",
        }
    }
}

/// The passage a drill works on.
#[derive(Clone, Debug, PartialEq)]
pub struct DrillText {
    pub song: String,
    pub first_bar: u32,
    pub last_bar: u32,
}

impl DrillText {
    /// "Bars 9–12", or "Bar 9" for one bar.
    pub fn bars(&self) -> String {
        if self.first_bar == self.last_bar {
            format!("Bar {}", self.first_bar)
        } else {
            format!("Bars {}\u{2013}{}", self.first_bar, self.last_bar)
        }
    }
}

/// What stays the same for the whole run of one lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct Identity {
    pub leave: Leave,
    /// The course (a drill: the song).
    pub title: String,
    /// "Unit 2 · Lesson 3" (a drill: its bars).
    pub sub: String,
    pub lesson_title: String,
    pub instruction: String,
    pub unit_number: usize,
    pub hands: Hands,
    pub goal: f32,
    pub chords_on_mic: bool,
    pub drill: Option<DrillText>,
}

impl Identity {
    pub fn new(
        course: &Course,
        lesson_id: &str,
        leave: Leave,
        drill: Option<DrillText>,
        chords_on_mic: bool,
    ) -> Self {
        let (mut unit_number, mut lesson_number) = (0, 0);
        for (u, unit) in course.units.iter().enumerate() {
            if let Some(i) = unit.lessons.iter().position(|l| l.id == lesson_id) {
                (unit_number, lesson_number) = (u + 1, i + 1);
            }
        }
        let lesson = course.lesson(lesson_id);
        let (title, sub, unit_number) = match &drill {
            Some(d) => (d.song.clone(), d.bars(), 0),
            None => (
                course.title.clone(),
                format!("Unit {unit_number} \u{b7} Lesson {lesson_number}"),
                unit_number,
            ),
        };
        Self {
            leave,
            title,
            sub,
            lesson_title: lesson.map(|l| l.title.clone()).unwrap_or_default(),
            instruction: lesson.map(|l| l.instruction.clone()).unwrap_or_default(),
            unit_number,
            hands: lesson.map_or(Hands::Right, |l| l.hands),
            goal: lesson.map_or(0.8, |l| l.goal),
            chords_on_mic,
            drill,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Done,
    Current,
    Rest,
}

/// Where the player is on the ladder: steps passed and steps in all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Steps {
    pub passed: usize,
    pub total: usize,
}

impl Steps {
    pub fn cells(&self) -> Vec<Cell> {
        (0..self.total)
            .map(|i| match i.cmp(&self.passed) {
                std::cmp::Ordering::Less => Cell::Done,
                std::cmp::Ordering::Equal => Cell::Current,
                std::cmp::Ordering::Greater => Cell::Rest,
            })
            .collect()
    }

    /// "Step 3 of 18".
    pub fn caption(&self) -> String {
        format!(
            "Step {} of {}",
            (self.passed + 1).min(self.total.max(1)),
            self.total.max(1)
        )
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct TopBar {
    pub leave: Leave,
    pub title: String,
    pub sub: String,
    pub cells: Vec<Cell>,
    pub caption: String,
}

pub fn top_bar(id: &Identity, steps: Steps) -> TopBar {
    TopBar {
        leave: id.leave,
        title: id.title.clone(),
        sub: id.sub.clone(),
        cells: steps.cells(),
        caption: steps.caption(),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FactKind {
    Hand,
    Speed,
    Goal,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub kind: FactKind,
    pub label: &'static str,
    pub value: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Warning {
    pub title: &'static str,
    pub body: &'static str,
}

#[derive(Clone, Debug, PartialEq)]
pub struct InstructionCard {
    pub overline: String,
    pub headline: String,
    pub body: String,
    pub facts: Vec<Fact>,
    pub next_line: String,
    pub warning: Option<Warning>,
    pub start_label: &'static str,
    pub can_skip: bool,
}

/// "Learn mode" or "70% speed".
pub fn rung_label(r: Rung) -> String {
    if r.learn_mode {
        "Learn mode".to_string()
    } else {
        format!("{}% speed", pct(r.speed))
    }
}

/// "80% speed, right hand".
pub fn next_step(r: Rung) -> String {
    format!("{}, {}", rung_label(r), hand_name(r.hand).to_lowercase())
}

pub fn instruction_card(
    id: &Identity,
    rung: Rung,
    next: Option<Rung>,
    steps: Steps,
) -> InstructionCard {
    let goal = pct(id.goal);
    let finish = format!("You need {goal}% at full speed to finish the lesson.");
    let next_line = match next {
        Some(n) => format!("Next: {}. {finish}", next_step(n)),
        None => format!("This is the last step. {finish}"),
    };
    let (speed, to_pass) = if rung.learn_mode {
        (
            "Waits for each note".to_string(),
            "Play it through once".to_string(),
        )
    } else {
        (
            format!("{}% speed", pct(rung.speed)),
            format!("{goal}% of notes"),
        )
    };
    InstructionCard {
        overline: format!("Step {} \u{b7} {}", steps.passed + 1, rung_label(rung)),
        headline: id.lesson_title.clone(),
        body: id.instruction.clone(),
        facts: vec![
            Fact { kind: FactKind::Hand, label: "Hand", value: hand_name(rung.hand).to_string() },
            Fact { kind: FactKind::Speed, label: "Speed", value: speed },
            Fact { kind: FactKind::Goal, label: "To pass", value: to_pass },
        ],
        next_line,
        warning: id.chords_on_mic.then_some(Warning {
            title: "Chords need a keyboard",
            body: "The microphone hears one note at a time, so chord steps may not count. Skip this lesson or play anyway.",
        }),
        start_label: if id.chords_on_mic { "Play anyway" } else { "Start playing" },
        can_skip: id.drill.is_none(),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BetweenCard {
    pub overline: &'static str,
    pub passed: bool,
    pub percent: u32,
    pub headline: String,
    pub sub: String,
    pub caption: Option<String>,
    pub primary: &'static str,
}

/// After a passed step; `next` is the step that comes now, `done` the number passed.
pub fn between_pass(
    accuracy: f32,
    was_learn: bool,
    done: usize,
    next: Option<Rung>,
) -> BetweenCard {
    BetweenCard {
        overline: "Between steps \u{b7} passed",
        passed: true,
        percent: pct(accuracy),
        headline: if was_learn {
            "Nice, you played it through."
        } else {
            "Nice, that's in time."
        }
        .to_string(),
        sub: match next {
            Some(n) => format!("Step {done} done. Next: {}.", next_step(n)),
            None => format!("Step {done} done."),
        },
        caption: None,
        primary: "Continue",
    }
}

/// After a missed step; `fails` counts the misses in a row.
pub fn between_miss(accuracy: f32, goal: f32, rung: Rung, fails: u32) -> BetweenCard {
    let close = pct(accuracy) + 10 >= pct(goal);
    let aim = pct(goal);
    BetweenCard {
        overline: "Between steps \u{b7} not yet",
        passed: false,
        percent: pct(accuracy),
        headline: if close {
            format!("Close. Aim for {aim}%.")
        } else {
            format!("Not yet. Aim for {aim}%.")
        },
        sub: if rung.learn_mode {
            "Same step again in Learn mode.".to_string()
        } else {
            format!("Same step again at {}% speed.", pct(rung.speed))
        },
        caption: Some(format!(
            "Try {fails} of {TRIES_BEFORE_OFFERS} before we suggest changes"
        )),
        primary: "Try again",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    SlowDown,
    OneHand,
    LearnMode,
    Again,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OfferTile {
    pub offer: Offer,
    pub glyph: Glyph,
    pub title: &'static str,
    pub desc: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct OffersCard {
    pub overline: &'static str,
    pub headline: &'static str,
    pub tiles: Vec<OfferTile>,
    pub hint: &'static str,
}

pub fn offers_card(rung: Rung, offers: &[Offer]) -> OffersCard {
    let tiles = offers
        .iter()
        .map(|&offer| match offer {
            Offer::SlowDown => OfferTile {
                offer,
                glyph: Glyph::SlowDown,
                title: "Slow down",
                desc: format!(
                    "{}% speed for this step",
                    pct((rung.speed - 0.1).max(SPEED_FLOOR))
                ),
            },
            Offer::OneHand => OfferTile {
                offer,
                glyph: Glyph::OneHand,
                title: "One hand at a time",
                desc: "Right, then left, then both".to_string(),
            },
            Offer::LearnMode => OfferTile {
                offer,
                glyph: Glyph::LearnMode,
                title: "Learn mode",
                desc: "The song waits for each note".to_string(),
            },
            Offer::KeepTrying => OfferTile {
                offer,
                glyph: Glyph::Again,
                title: "Keep trying",
                desc: "Same step, same speed".to_string(),
            },
        })
        .collect();
    OffersCard {
        overline: "After three misses",
        headline: "Want to change something?",
        tiles,
        hint: "Arrows to choose \u{b7} Enter to confirm",
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct NextLesson {
    pub unit_number: usize,
    pub title: String,
}

/// Everything a finished lesson run reports.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Finished {
    pub stars: u8,
    pub accuracy: f32,
    /// The best accuracy before this run, if the lesson was played.
    pub previous_best: Option<f32>,
    pub unit_completed: Option<usize>,
    pub course_completed: bool,
    pub xp: u32,
    pub streak: u32,
    /// Today's practice ended here: its size and the XP it paid.
    pub session: Option<(usize, u32)>,
    pub next: Option<NextLesson>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PillKind {
    Plain,
    Flame,
    Muted,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PillModel {
    pub label: String,
    pub kind: PillKind,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ResultCard {
    pub overline: &'static str,
    pub chip: Option<String>,
    pub stars: u8,
    pub star_caption: String,
    pub percent: String,
    pub percent_sub: Option<String>,
    pub pills: Vec<PillModel>,
    /// "Unit 4 · Left hand C position", under "Next lesson".
    pub next: Option<String>,
}

pub fn result_card(id: &Identity, done: &Finished) -> ResultCard {
    let star_caption = match done.stars {
        0 => format!("1 star at {}%", pct(id.goal)),
        1 => format!("2 stars at {}%", pct(STAR2)),
        2 => format!("3 stars at {}%", pct(STAR3)),
        _ => "Top marks".to_string(),
    };
    let improved = done
        .previous_best
        .is_some_and(|p| done.accuracy > p + 0.0005);
    let mut pills = Vec::new();
    if done.xp > 0 {
        pills.push(PillModel {
            label: format!("+{} XP", done.xp),
            kind: PillKind::Plain,
        });
    }
    if done.streak > 0 {
        pills.push(PillModel {
            label: format!("{}-day streak", done.streak),
            kind: PillKind::Flame,
        });
    }
    if let Some((size, xp)) = done.session {
        let label = if xp > 0 {
            format!("Session {size} of {size} done \u{b7} +{xp} XP")
        } else {
            format!("Session {size} of {size} done")
        };
        pills.push(PillModel {
            label,
            kind: PillKind::Muted,
        });
    }
    ResultCard {
        overline: if done.stars == 0 {
            "Not passed yet"
        } else {
            "Lesson complete"
        },
        chip: if done.course_completed {
            Some("Course complete".to_string())
        } else {
            done.unit_completed.map(|u| format!("Unit {u} complete"))
        },
        stars: done.stars,
        star_caption,
        percent: format!("{}%", pct(done.accuracy)),
        percent_sub: improved.then(|| format!("{} \u{b7} new best", id.lesson_title)),
        pills,
        next: done
            .next
            .as_ref()
            .map(|n| format!("Unit {} \u{b7} {}", n.unit_number, n.title)),
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct DrillResultCard {
    pub percent: String,
    pub bars: String,
    pub sub: &'static str,
    pub steps_done: String,
}

/// `speeds` are the tempo fractions of the steps the drill climbed.
pub fn drill_result_card(drill: &DrillText, accuracy: f32, speeds: &[f32]) -> DrillResultCard {
    let mut steps: Vec<u32> = speeds.iter().map(|&s| pct(s)).collect();
    steps.sort_unstable();
    steps.dedup();
    let list = steps
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(" \u{b7} ");
    DrillResultCard {
        percent: format!("{}%", pct(accuracy)),
        bars: format!("{} \u{b7} {}", drill.bars(), drill.song),
        sub: "Every pass makes this passage easier.",
        steps_done: if list.is_empty() {
            list
        } else {
            format!("{list}%")
        },
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum CardModel {
    Instruction(InstructionCard),
    Between(BetweenCard),
    Offers(OffersCard),
    Result(ResultCard),
    Drill(DrillResultCard),
}

impl CardModel {
    /// The words a card leads with.
    #[cfg(test)]
    pub fn headline(&self) -> String {
        match self {
            CardModel::Instruction(c) => c.headline.clone(),
            CardModel::Between(c) => c.headline.clone(),
            CardModel::Offers(c) => c.headline.to_string(),
            CardModel::Result(c) => c.percent.clone(),
            CardModel::Drill(c) => c.percent.clone(),
        }
    }
}

/// Where the Today run stands after Back: nothing to continue.
pub fn leave_run(
    run: &mut bool,
    passed: &mut bool,
    queue: &mut Vec<(String, String)>,
    size: &mut usize,
) {
    *run = false;
    *passed = false;
    queue.clear();
    *size = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::model::{NoteSource, Unit};
    use crate::course::{Ladder, Lesson};

    fn lesson(id: &str, title: &str, hands: Hands, tags: &[&str]) -> Lesson {
        Lesson {
            id: id.into(),
            title: title.into(),
            instruction: "Press the key just left of the two black keys.".into(),
            source: NoteSource::Melody {
                right: "C4/4".into(),
                left: Some("C3/4".into()),
            },
            hands,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            bpm: 72.0,
            beats_per_bar: 4,
            goal: 0.8,
        }
    }

    fn course() -> Course {
        Course {
            id: "piano".into(),
            title: "Piano from zero".into(),
            description: String::new(),
            units: vec![
                Unit {
                    id: "u1".into(),
                    title: "First notes".into(),
                    lessons: vec![
                        lesson("find-c", "Find middle C", Hands::Right, &[]),
                        lesson("hot-cross", "Hot cross buns", Hands::Both, &["chord"]),
                    ],
                },
                Unit {
                    id: "u2".into(),
                    title: "Rhythm".into(),
                    lessons: vec![lesson("steady", "Steady beat", Hands::Left, &[])],
                },
            ],
        }
    }

    fn identity(lesson_id: &str) -> Identity {
        Identity::new(&course(), lesson_id, Leave::Course, None, false)
    }

    fn rung(hand: Hands, learn: bool, speed: f32) -> Rung {
        Rung {
            hand,
            learn_mode: learn,
            speed,
        }
    }

    #[test]
    fn identity_names_the_course_unit_and_lesson() {
        let id = identity("hot-cross");
        assert_eq!(id.title, "Piano from zero");
        assert_eq!(id.sub, "Unit 1 \u{b7} Lesson 2");
        assert_eq!(id.lesson_title, "Hot cross buns");
        assert_eq!(id.unit_number, 1);
        assert_eq!(identity("steady").sub, "Unit 2 \u{b7} Lesson 1");
    }

    #[test]
    fn a_drill_is_named_by_its_song_and_bars() {
        let d = DrillText {
            song: "F\u{fc}r Elise".into(),
            first_bar: 9,
            last_bar: 12,
        };
        let id = Identity::new(&course(), "find-c", Leave::Song, Some(d.clone()), false);
        assert_eq!(
            (id.title.as_str(), id.sub.as_str()),
            ("F\u{fc}r Elise", "Bars 9\u{2013}12")
        );
        assert_eq!(
            DrillText {
                first_bar: 9,
                last_bar: 9,
                ..d
            }
            .bars(),
            "Bar 9"
        );
    }

    #[test]
    fn back_names_the_page_it_leads_to() {
        assert_eq!(Leave::Course.label(), "Back to course");
        assert_eq!(Leave::Learn.label(), "Back to Learn");
        assert_eq!(Leave::Song.label(), "Back to song");
        assert_eq!(Leave::Home.label(), "Back to Home");
        assert_eq!(Leave::Back.label(), "Back");
    }

    #[test]
    fn a_run_goes_back_to_the_page_it_was_started_from() {
        assert_eq!(Leave::resolve(true, Some(Leave::Home)), Leave::Home);
        assert_eq!(Leave::resolve(true, Some(Leave::Song)), Leave::Song);
        assert_eq!(Leave::resolve(true, None), Leave::Song);
        assert_eq!(Leave::resolve(false, Some(Leave::Home)), Leave::Home);
        assert_eq!(Leave::resolve(false, None), Leave::Back);
    }

    #[test]
    fn back_names_the_page_the_lesson_was_started_from() {
        use crate::nav::Route;
        assert_eq!(Leave::from_origin(Some(&Route::Practice)), Leave::Learn);
        assert_eq!(
            Leave::from_origin(Some(&Route::Courses { course: None })),
            Leave::Learn
        );
        assert_eq!(
            Leave::from_origin(Some(&Route::Courses {
                course: Some("piano".into())
            })),
            Leave::Course
        );
        assert_eq!(Leave::from_origin(Some(&Route::Home)), Leave::Home);
        assert_eq!(Leave::from_origin(Some(&Route::Library)), Leave::Back);
        assert_eq!(Leave::from_origin(None), Leave::Back);
        let file =
            midi_file::MidiFile::from_bytes("t", &crate::course::smf::render_smf(&[], 120.0, 4))
                .unwrap();
        let song = Route::Song(Box::new(crate::Song::new(file)));
        assert_eq!(Leave::from_origin(Some(&song)), Leave::Song);
    }

    #[test]
    fn the_step_strip_marks_done_current_and_rest() {
        let s = Steps {
            passed: 2,
            total: 5,
        };
        assert_eq!(
            s.cells(),
            vec![
                Cell::Done,
                Cell::Done,
                Cell::Current,
                Cell::Rest,
                Cell::Rest
            ]
        );
        assert_eq!(s.caption(), "Step 3 of 5");
    }

    #[test]
    fn two_hands_count_every_rung_of_the_ladder() {
        let l = Ladder::new(Hands::Both, 0.8);
        let s = Steps {
            passed: 0,
            total: l.remaining(),
        };
        assert_eq!(s.total, 18);
        assert_eq!(s.cells().len(), 18);
        assert_eq!(s.caption(), "Step 1 of 18");
        let late = Steps {
            passed: 17,
            total: 18,
        };
        assert_eq!(late.caption(), "Step 18 of 18");
        assert_eq!(late.cells().last(), Some(&Cell::Current));
    }

    #[test]
    fn the_top_bar_carries_the_identity_and_the_strip() {
        let bar = top_bar(
            &identity("find-c"),
            Steps {
                passed: 1,
                total: 6,
            },
        );
        assert_eq!(bar.leave, Leave::Course);
        assert_eq!(
            (bar.title.as_str(), bar.sub.as_str()),
            ("Piano from zero", "Unit 1 \u{b7} Lesson 1")
        );
        assert_eq!(bar.caption, "Step 2 of 6");
        assert_eq!(bar.cells[1], Cell::Current);
    }

    #[test]
    fn rungs_read_as_learn_mode_or_a_speed() {
        assert_eq!(rung_label(rung(Hands::Right, true, 0.6)), "Learn mode");
        assert_eq!(rung_label(rung(Hands::Right, false, 0.7)), "70% speed");
        assert_eq!(
            next_step(rung(Hands::Right, false, 0.8)),
            "80% speed, right hand"
        );
        assert_eq!(
            next_step(rung(Hands::Both, true, 0.6)),
            "Learn mode, both hands"
        );
        assert_eq!(
            next_step(rung(Hands::Left, false, 1.0)),
            "100% speed, left hand"
        );
    }

    #[test]
    fn the_instruction_card_for_a_learn_step() {
        let id = identity("find-c");
        let next = rung(Hands::Right, false, 0.6);
        let c = instruction_card(
            &id,
            rung(Hands::Right, true, 0.6),
            Some(next),
            Steps {
                passed: 0,
                total: 6,
            },
        );
        assert_eq!(c.overline, "Step 1 \u{b7} Learn mode");
        assert_eq!(c.headline, "Find middle C");
        assert_eq!(c.body, id.instruction);
        let facts: Vec<_> = c
            .facts
            .iter()
            .map(|f| (f.label, f.value.as_str()))
            .collect();
        assert_eq!(
            facts,
            vec![
                ("Hand", "Right hand"),
                ("Speed", "Waits for each note"),
                ("To pass", "Play it through once")
            ]
        );
        assert_eq!(
            c.next_line,
            "Next: 60% speed, right hand. You need 80% at full speed to finish the lesson."
        );
        assert_eq!(
            (c.start_label, c.can_skip, c.warning.is_none()),
            ("Start playing", true, true)
        );
    }

    #[test]
    fn the_instruction_card_for_a_timed_step() {
        let id = identity("find-c");
        let c = instruction_card(
            &id,
            rung(Hands::Right, false, 0.7),
            Some(rung(Hands::Right, false, 0.8)),
            Steps {
                passed: 2,
                total: 6,
            },
        );
        assert_eq!(c.overline, "Step 3 \u{b7} 70% speed");
        assert_eq!(c.facts[1].value, "70% speed");
        assert_eq!(c.facts[2].value, "80% of notes");
    }

    #[test]
    fn the_last_step_has_no_next_step() {
        let id = identity("find-c");
        let c = instruction_card(
            &id,
            rung(Hands::Right, false, 1.0),
            None,
            Steps {
                passed: 5,
                total: 6,
            },
        );
        assert_eq!(
            c.next_line,
            "This is the last step. You need 80% at full speed to finish the lesson."
        );
    }

    #[test]
    fn a_chord_lesson_on_the_microphone_warns_and_offers_play_anyway() {
        let id = Identity::new(&course(), "hot-cross", Leave::Course, None, true);
        let c = instruction_card(
            &id,
            rung(Hands::Right, true, 0.6),
            None,
            Steps {
                passed: 0,
                total: 18,
            },
        );
        assert_eq!(
            c.warning.as_ref().map(|w| w.title),
            Some("Chords need a keyboard")
        );
        assert_eq!(c.start_label, "Play anyway");
        assert!(c.can_skip);
    }

    #[test]
    fn a_drill_cannot_be_skipped() {
        let d = DrillText {
            song: "F\u{fc}r Elise".into(),
            first_bar: 9,
            last_bar: 12,
        };
        let id = Identity::new(&course(), "find-c", Leave::Song, Some(d), false);
        let c = instruction_card(
            &id,
            rung(Hands::Right, false, 0.6),
            None,
            Steps {
                passed: 0,
                total: 3,
            },
        );
        assert!(!c.can_skip);
    }

    #[test]
    fn a_passed_step_says_what_comes_next() {
        let c = between_pass(0.86, false, 3, Some(rung(Hands::Right, false, 0.8)));
        assert!(c.passed);
        assert_eq!(c.percent, 86);
        assert_eq!(c.headline, "Nice, that's in time.");
        assert_eq!(c.sub, "Step 3 done. Next: 80% speed, right hand.");
        assert_eq!((c.primary, c.caption), ("Continue", None));
        assert_eq!(
            between_pass(1.0, true, 1, None).headline,
            "Nice, you played it through."
        );
    }

    #[test]
    fn a_miss_within_ten_points_is_close() {
        let r = rung(Hands::Right, false, 0.8);
        let at = |acc: f32| between_miss(acc, 0.8, r, 1).headline;
        assert_eq!(at(0.79), "Close. Aim for 80%.");
        assert_eq!(at(0.70), "Close. Aim for 80%.");
        assert_eq!(at(0.69), "Not yet. Aim for 80%.");
        assert_eq!(at(0.2), "Not yet. Aim for 80%.");
    }

    #[test]
    fn a_miss_repeats_the_step_and_counts_the_tries() {
        let c = between_miss(0.74, 0.8, rung(Hands::Right, false, 0.8), 2);
        assert!(!c.passed);
        assert_eq!(c.percent, 74);
        assert_eq!(c.sub, "Same step again at 80% speed.");
        assert_eq!(
            c.caption.as_deref(),
            Some("Try 2 of 3 before we suggest changes")
        );
        assert_eq!(c.primary, "Try again");
        assert_eq!(TRIES_BEFORE_OFFERS, 3);
    }

    #[test]
    fn offers_describe_each_choice_and_keep_trying_comes_last() {
        let all = [
            Offer::SlowDown,
            Offer::OneHand,
            Offer::LearnMode,
            Offer::KeepTrying,
        ];
        let c = offers_card(rung(Hands::Both, false, 0.8), &all);
        assert_eq!(
            (c.overline, c.headline),
            ("After three misses", "Want to change something?")
        );
        let tiles: Vec<_> = c.tiles.iter().map(|t| (t.title, t.desc.as_str())).collect();
        assert_eq!(
            tiles,
            vec![
                ("Slow down", "70% speed for this step"),
                ("One hand at a time", "Right, then left, then both"),
                ("Learn mode", "The song waits for each note"),
                ("Keep trying", "Same step, same speed"),
            ]
        );
        assert_eq!(c.hint, "Arrows to choose \u{b7} Enter to confirm");
    }

    #[test]
    fn only_the_offers_the_ladder_gives_are_shown() {
        let c = offers_card(rung(Hands::Right, true, 0.6), &[Offer::KeepTrying]);
        assert_eq!(c.tiles.len(), 1);
        assert_eq!(c.tiles[0].offer, Offer::KeepTrying);
    }

    fn finished() -> Finished {
        Finished {
            stars: 2,
            accuracy: 0.92,
            previous_best: Some(0.85),
            unit_completed: None,
            course_completed: false,
            xp: 40,
            streak: 12,
            session: None,
            next: Some(NextLesson {
                unit_number: 4,
                title: "Left hand C position".into(),
            }),
        }
    }

    #[test]
    fn a_result_reports_stars_percent_and_a_new_best() {
        let c = result_card(&identity("steady"), &finished());
        assert_eq!(c.overline, "Lesson complete");
        assert_eq!((c.stars, c.percent.as_str()), (2, "92%"));
        assert_eq!(
            c.percent_sub.as_deref(),
            Some("Steady beat \u{b7} new best")
        );
        assert_eq!(
            c.next.as_deref(),
            Some("Unit 4 \u{b7} Left hand C position")
        );
        assert_eq!(c.chip, None);
    }

    #[test]
    fn no_new_best_on_the_first_run_or_a_lower_score() {
        let id = identity("steady");
        let mut f = finished();
        f.previous_best = None;
        assert_eq!(result_card(&id, &f).percent_sub, None);
        f.previous_best = Some(0.95);
        assert_eq!(result_card(&id, &f).percent_sub, None);
    }

    #[test]
    fn the_next_star_names_its_threshold() {
        let id = identity("steady");
        let cap = |stars: u8| {
            let mut f = finished();
            f.stars = stars;
            result_card(&id, &f).star_caption
        };
        assert_eq!(cap(0), "1 star at 80%");
        assert_eq!(cap(1), "2 stars at 90%");
        assert_eq!(cap(2), "3 stars at 97%");
        assert_eq!(cap(3), "Top marks");
        assert_eq!((STAR2, STAR3), (0.9, 0.97));
    }

    #[test]
    fn no_stars_is_not_passed_yet() {
        let mut f = finished();
        f.stars = 0;
        f.accuracy = 0.55;
        assert_eq!(
            result_card(&identity("steady"), &f).overline,
            "Not passed yet"
        );
    }

    #[test]
    fn finishing_a_unit_or_the_course_earns_a_chip() {
        let id = identity("steady");
        let mut f = finished();
        f.unit_completed = Some(3);
        assert_eq!(
            result_card(&id, &f).chip.as_deref(),
            Some("Unit 3 complete")
        );
        f.course_completed = true;
        assert_eq!(
            result_card(&id, &f).chip.as_deref(),
            Some("Course complete")
        );
    }

    #[test]
    fn the_pills_show_xp_streak_and_the_session_once() {
        let id = identity("steady");
        let mut f = finished();
        f.session = Some((3, 50));
        let pills: Vec<_> = result_card(&id, &f)
            .pills
            .iter()
            .map(|p| (p.label.clone(), p.kind))
            .collect();
        assert_eq!(
            pills,
            vec![
                ("+40 XP".to_string(), PillKind::Plain),
                ("12-day streak".to_string(), PillKind::Flame),
                (
                    "Session 3 of 3 done \u{b7} +50 XP".to_string(),
                    PillKind::Muted
                ),
            ]
        );
        f.session = Some((3, 0));
        let last = result_card(&id, &f).pills.pop().unwrap();
        assert_eq!(last.label, "Session 3 of 3 done");
        f.xp = 0;
        f.streak = 0;
        f.session = None;
        assert!(result_card(&id, &f).pills.is_empty());
    }

    #[test]
    fn no_next_target_means_no_next_lesson_line() {
        let mut f = finished();
        f.next = None;
        assert_eq!(result_card(&identity("steady"), &f).next, None);
    }

    #[test]
    fn the_drill_result_names_the_passage_and_the_steps_climbed() {
        let d = DrillText {
            song: "F\u{fc}r Elise".into(),
            first_bar: 9,
            last_bar: 12,
        };
        let c = drill_result_card(&d, 0.88, &[0.6, 0.7, 0.8, 0.9, 1.0]);
        assert_eq!(c.percent, "88%");
        assert_eq!(c.bars, "Bars 9\u{2013}12 \u{b7} F\u{fc}r Elise");
        assert_eq!(c.sub, "Every pass makes this passage easier.");
        assert_eq!(c.steps_done, "60 \u{b7} 70 \u{b7} 80 \u{b7} 90 \u{b7} 100%");
        assert_eq!(
            drill_result_card(&d, 0.88, &[0.6, 0.6, 0.7]).steps_done,
            "60 \u{b7} 70%"
        );
    }

    #[test]
    fn every_card_has_a_headline() {
        let id = identity("find-c");
        let r = rung(Hands::Right, false, 0.7);
        let cards = [
            CardModel::Instruction(instruction_card(
                &id,
                r,
                None,
                Steps {
                    passed: 0,
                    total: 3,
                },
            )),
            CardModel::Between(between_pass(0.9, false, 1, Some(r))),
            CardModel::Offers(offers_card(r, &[Offer::KeepTrying])),
            CardModel::Result(result_card(&id, &finished())),
        ];
        for c in cards {
            assert!(!c.headline().is_empty());
        }
    }

    #[test]
    fn leaving_a_run_clears_what_it_left_behind() {
        let (mut run, mut passed, mut size) = (true, true, 3);
        let mut queue = vec![("piano".to_string(), "steady".to_string())];
        leave_run(&mut run, &mut passed, &mut queue, &mut size);
        assert!(!run && !passed && queue.is_empty() && size == 0);
    }
}
