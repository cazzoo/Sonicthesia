//! Home's data: everything the page shows, built from plain values so it can be tested
//! without the GPU, the database or the clock.

use std::path::{Path, PathBuf};

use chrono::{Datelike, Weekday};

use crate::context::Context;
use crate::course::PracticePart;
use crate::progress::store::ResumeRecord;
use crate::song_library::SongRepository;
use crate::song_library::models::{RecentSong, SongRef};
use crate::ui::kit::images::cover_seed;

/// Recently played rows on the card.
const RECENT_ROWS: usize = 4;
/// Songs offered on a first visit.
const PICKS: usize = 3;

/// The local date and time, taken once when Home opens.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalTime {
    pub hour: u32,
    pub weekday: Weekday,
    /// "Monday, 21 December".
    pub date_label: String,
}

impl LocalTime {
    pub fn now() -> Self {
        use chrono::Timelike;
        let now = chrono::Local::now();
        Self {
            hour: now.hour(),
            weekday: now.weekday(),
            date_label: now.format("%A, %-d %B").to_string(),
        }
    }
}

/// One planned part of today's practice, resolved to a title.
#[derive(Clone, Debug, PartialEq)]
pub struct TodayItem {
    pub part: PracticePart,
    pub course_id: String,
    pub lesson_id: String,
    pub title: String,
    /// Passed with a star earlier today.
    pub done: bool,
}

/// What Home reads, gathered once when it opens (and again when the library changes).
#[derive(Clone, Debug, Default)]
pub struct HomeSources {
    /// Only a resume record whose song still exists is kept here.
    pub resume: Option<ResumeRecord>,
    pub recent: Vec<RecentSong>,
    pub shortest: Vec<SongRef>,
    /// Seconds practised on each of the last 7 days, oldest first.
    pub week_secs: [u32; 7],
    pub level: u32,
    pub xp_into_level: u32,
    pub level_cost: u32,
    pub total_xp: u64,
    pub streak: u32,
    pub today: Vec<TodayItem>,
}

/// The resume record, unless its song file is gone. Ignoring it is enough: nothing is
/// cleared from the UI thread, and a later play or finish replaces the record.
pub fn usable_resume(
    record: Option<ResumeRecord>,
    exists: impl Fn(&Path) -> bool,
) -> Option<ResumeRecord> {
    record.filter(|r| exists(&r.song_path))
}

impl HomeSources {
    pub fn gather(ctx: &mut Context) -> Self {
        let today = crate::scene::courses::today();
        let mut s = HomeSources {
            recent: ctx
                .song_library_db
                .recent_songs(RECENT_ROWS)
                .unwrap_or_default(),
            shortest: ctx
                .song_library_db
                .shortest_songs(PICKS)
                .unwrap_or_default(),
            ..Default::default()
        };
        if let Some(engine) = ctx.progress.as_ref() {
            s.resume = usable_resume(engine.load_resume(), |p| platform::fs::exists(p));
            s.week_secs = engine.week_secs(today);
            let snap = engine.snapshot();
            s.level = snap.level;
            s.xp_into_level = snap.xp_into_level;
            s.level_cost = snap.level_cost;
            s.total_xp = snap.total_xp;
            s.streak = snap.streak.current;
        }
        s.today = todays_items(ctx, today);
        s
    }
}

fn todays_items(ctx: &Context, today: i64) -> Vec<TodayItem> {
    let courses = crate::scene::courses::load_all_courses();
    let progress: Vec<crate::course::progress::LessonProgress> = courses
        .iter()
        .flat_map(|c| {
            ctx.song_library_db
                .lesson_progress(&c.id)
                .unwrap_or_default()
        })
        .collect();
    let weak = crate::coach::advice::weak_tag_names(&ctx.song_library_db, &courses);
    crate::course::todays_practice(&courses, &progress, &weak, today)
        .into_iter()
        .filter_map(|(part, (course_id, lesson_id))| {
            let title = courses
                .iter()
                .find(|c| c.id == course_id)?
                .lesson(&lesson_id)?
                .title
                .clone();
            let done = progress.iter().any(|p| {
                p.course_id == course_id
                    && p.lesson_id == lesson_id
                    && p.last_day == today
                    && p.best_stars >= 1
            });
            Some(TodayItem {
                part,
                course_id,
                lesson_id,
                title,
                done,
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Greeting {
    Morning,
    Afternoon,
    Evening,
    Welcome,
}

impl Greeting {
    /// 05:00 to 11:59 morning, 12:00 to 17:59 afternoon, otherwise evening.
    pub fn for_hour(hour: u32) -> Self {
        match hour {
            5..=11 => Greeting::Morning,
            12..=17 => Greeting::Afternoon,
            _ => Greeting::Evening,
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Greeting::Morning => "Good morning",
            Greeting::Afternoon => "Good afternoon",
            Greeting::Evening => "Good evening",
            Greeting::Welcome => "Welcome to Sonicthesia",
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Hero {
    Continue {
        title: String,
        /// None until the library knows composers.
        composer: Option<String>,
        /// "Right hand \u{b7} Practice", as saved.
        meta: String,
        /// 0 to 1.
        progress: f32,
        /// "1:12 of 4:52".
        position_label: String,
        /// "Continue \u{b7} bar 34 of 82" (drawn upper-case).
        overline: String,
        path: PathBuf,
        position_secs: f32,
        hand: Option<String>,
        mode: Option<String>,
    },
    PickFirst(Vec<SongRef>),
    Empty,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RowState {
    Done,
    Current,
    Todo,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TodayRow {
    pub label: String,
    pub minutes: u32,
    pub state: RowState,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TodayCard {
    pub title: &'static str,
    /// "1 of 3 \u{b7} 15 min".
    pub summary: String,
    pub rows: Vec<TodayRow>,
    pub button: &'static str,
    /// The lessons the button starts, in order (course id, lesson id).
    pub queue: Vec<(String, String)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct WeekCard {
    pub minutes: [u32; 7],
    /// "M T W T F S S" from the real weekdays, ending in "Today".
    pub labels: [&'static str; 7],
    pub total_minutes: u32,
    pub empty: bool,
    pub level: u32,
    pub xp_to_go: u32,
    /// 0 to 1 through the current level.
    pub level_progress: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RecentRow {
    pub title: String,
    /// "Best 92%".
    pub subtitle: String,
    pub path: PathBuf,
    /// Index into the note palette.
    pub tint: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HomeData {
    pub greeting: Greeting,
    pub date_label: String,
    pub streak_days: u32,
    /// No XP and nothing played yet.
    pub first_visit: bool,
    pub hero: Hero,
    pub today: TodayCard,
    pub week: WeekCard,
    pub recent: Vec<RecentRow>,
}

fn part_minutes(part: PracticePart) -> u32 {
    match part {
        PracticePart::WarmUp => 2,
        PracticePart::Review => 3,
        PracticePart::New => 5,
    }
}

fn part_label(item: &TodayItem) -> String {
    match item.part {
        PracticePart::WarmUp => format!("Warm-up \u{b7} {}", item.title),
        PracticePart::Review => format!("Review \u{b7} {}", item.title),
        PracticePart::New => item.title.clone(),
    }
}

/// "4:52" for 292 seconds.
pub fn clock(secs: f32) -> String {
    let s = secs.max(0.0).round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

fn weekday_initial(w: Weekday) -> &'static str {
    match w {
        Weekday::Mon => "M",
        Weekday::Tue | Weekday::Thu => "T",
        Weekday::Wed => "W",
        Weekday::Fri => "F",
        Weekday::Sat | Weekday::Sun => "S",
    }
}

fn week_labels(today: Weekday) -> [&'static str; 7] {
    let mut out = ["Today"; 7];
    for (i, slot) in out.iter_mut().enumerate().take(6) {
        let back = 6 - i as u32;
        let idx = (today.num_days_from_monday() + 7 - back) % 7;
        *slot = weekday_initial(Weekday::try_from(idx as u8).unwrap_or(Weekday::Mon));
    }
    out
}

fn file_title(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default()
}

fn build_hero(s: &HomeSources) -> Hero {
    if let Some(r) = &s.resume {
        let title = s
            .recent
            .iter()
            .find(|song| song.path == r.song_path)
            .map(|song| song.title.clone())
            .unwrap_or_else(|| file_title(&r.song_path));
        let progress = if r.duration_secs > 0.0 {
            (r.position_secs / r.duration_secs).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let position_label = format!("{} of {}", clock(r.position_secs), clock(r.duration_secs));
        let overline = match r.bar {
            Some((cur, total)) if total > 0 => format!("Continue \u{b7} bar {cur} of {total}"),
            _ => format!("Continue \u{b7} {position_label}"),
        };
        let meta = [r.hand.as_deref(), r.mode.as_deref()]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" \u{b7} ");
        return Hero::Continue {
            title,
            composer: None,
            meta,
            progress,
            position_label,
            overline,
            path: r.song_path.clone(),
            position_secs: r.position_secs,
            hand: r.hand.clone(),
            mode: r.mode.clone(),
        };
    }
    if s.shortest.is_empty() {
        Hero::Empty
    } else {
        Hero::PickFirst(s.shortest.iter().take(PICKS).cloned().collect())
    }
}

fn build_today(s: &HomeSources, first_visit: bool) -> TodayCard {
    let total: u32 = s.today.iter().map(|i| part_minutes(i.part)).sum();
    let first_open = s.today.iter().position(|i| !i.done);
    let rows = s
        .today
        .iter()
        .enumerate()
        .map(|(i, item)| TodayRow {
            label: part_label(item),
            minutes: part_minutes(item.part),
            state: if item.done {
                RowState::Done
            } else if Some(i) == first_open {
                RowState::Current
            } else {
                RowState::Todo
            },
        })
        .collect();
    let done = s.today.iter().filter(|i| i.done).count();
    let summary = if s.today.is_empty() {
        String::new()
    } else if first_visit {
        format!("{total} min")
    } else {
        format!("{done} of {} \u{b7} {total} min", s.today.len())
    };
    TodayCard {
        title: if first_visit {
            "Your first lesson"
        } else {
            "Today's practice"
        },
        summary,
        rows,
        button: match (s.today.is_empty(), first_visit) {
            (true, _) => "Open Learn",
            (false, true) => "Start lesson 1",
            (false, false) => "Start session",
        },
        queue: s
            .today
            .iter()
            .filter(|i| !i.done)
            .map(|i| (i.course_id.clone(), i.lesson_id.clone()))
            .collect(),
    }
}

fn build_week(s: &HomeSources, now: &LocalTime) -> WeekCard {
    let minutes = s.week_secs.map(|secs| (secs as f32 / 60.0).round() as u32);
    let level_progress = if s.level_cost > 0 {
        (s.xp_into_level as f32 / s.level_cost as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };
    WeekCard {
        minutes,
        labels: week_labels(now.weekday),
        total_minutes: minutes.iter().sum(),
        empty: s.week_secs.iter().all(|&secs| secs == 0),
        level: s.level.max(1),
        xp_to_go: s.level_cost.saturating_sub(s.xp_into_level),
        level_progress,
    }
}

fn build_recent(s: &HomeSources) -> Vec<RecentRow> {
    s.recent
        .iter()
        .take(RECENT_ROWS)
        .map(|song| RecentRow {
            title: song.title.clone(),
            subtitle: match song.best_score {
                Some(score) => format!("Best {score}%"),
                None => "No score yet".to_string(),
            },
            path: song.path.clone(),
            tint: cover_seed(&song.title).0,
        })
        .collect()
}

impl HomeData {
    pub fn build(s: &HomeSources, now: &LocalTime) -> HomeData {
        let first_visit = s.total_xp == 0 && s.recent.is_empty();
        HomeData {
            greeting: if first_visit {
                Greeting::Welcome
            } else {
                Greeting::for_hour(now.hour)
            },
            date_label: now.date_label.clone(),
            streak_days: s.streak,
            first_visit,
            hero: build_hero(s),
            today: build_today(s, first_visit),
            week: build_week(s, now),
            recent: build_recent(s),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use chrono::Utc;

    pub(crate) fn at(hour: u32) -> LocalTime {
        LocalTime {
            hour,
            weekday: Weekday::Mon,
            date_label: "Monday, 21 December".into(),
        }
    }

    fn recent(title: &str, score: Option<u8>) -> RecentSong {
        RecentSong {
            title: title.into(),
            composer: None,
            path: PathBuf::from(format!("/songs/{title}.mid")),
            best_score: score,
            last_played_at: Utc::now(),
        }
    }

    fn song(title: &str, secs: u32) -> SongRef {
        SongRef {
            title: title.into(),
            path: PathBuf::from(format!("/songs/{title}.mid")),
            duration_secs: secs,
        }
    }

    fn resume() -> ResumeRecord {
        ResumeRecord {
            song_path: PathBuf::from("/songs/Clair de Lune.mid"),
            position_secs: 120.0,
            duration_secs: 292.0,
            hand: Some("Right hand".into()),
            mode: Some("Practice".into()),
            bar: Some((34, 82)),
        }
    }

    pub(crate) fn returning() -> HomeSources {
        HomeSources {
            resume: Some(resume()),
            recent: vec![
                recent("Clair de Lune", Some(95)),
                recent("Gymnop\u{e9}die No. 1", Some(92)),
                recent("Prelude in C major", Some(87)),
                recent("F\u{fc}r Elise", None),
                recent("Canon in D", Some(60)),
            ],
            shortest: vec![song("Ode to Joy", 80)],
            week_secs: [3600, 0, 600, 90, 0, 0, 1200],
            level: 7,
            xp_into_level: 660,
            level_cost: 1000,
            total_xp: 9000,
            streak: 12,
            today: vec![
                TodayItem {
                    part: PracticePart::WarmUp,
                    course_id: "c".into(),
                    lesson_id: "1".into(),
                    title: "C major scale".into(),
                    done: true,
                },
                TodayItem {
                    part: PracticePart::New,
                    course_id: "c".into(),
                    lesson_id: "6".into(),
                    title: "Left-hand chords".into(),
                    done: false,
                },
                TodayItem {
                    part: PracticePart::Review,
                    course_id: "c".into(),
                    lesson_id: "4".into(),
                    title: "bars 20-34".into(),
                    done: false,
                },
            ],
        }
    }

    pub(crate) fn first_visit() -> HomeSources {
        HomeSources {
            shortest: vec![
                song("Ode to Joy", 80),
                song("Twinkle Twinkle", 55),
                song("Minuet in G major", 105),
                song("Canon in D", 300),
            ],
            level: 1,
            level_cost: 100,
            today: ["Find middle C", "Five-finger position", "Your first melody"]
                .iter()
                .enumerate()
                .map(|(i, title)| TodayItem {
                    part: PracticePart::New,
                    course_id: "start".into(),
                    lesson_id: format!("{}", i + 1),
                    title: title.to_string(),
                    done: false,
                })
                .collect(),
            ..Default::default()
        }
    }

    #[test]
    fn full_history_continues_the_resume_song() {
        let d = HomeData::build(&returning(), &at(20));
        match d.hero {
            Hero::Continue {
                title,
                overline,
                meta,
                progress,
                position_label,
                ..
            } => {
                assert_eq!(title, "Clair de Lune");
                assert_eq!(overline, "Continue \u{b7} bar 34 of 82");
                assert_eq!(meta, "Right hand \u{b7} Practice");
                assert!((progress - 120.0 / 292.0).abs() < 1e-4);
                assert_eq!(position_label, "2:00 of 4:52");
            }
            other => panic!("expected Continue, got {other:?}"),
        }
        assert_eq!(d.greeting.text(), "Good evening");
        assert_eq!(d.streak_days, 12);
        assert!(!d.first_visit);
    }

    #[test]
    fn without_bars_the_overline_shows_the_clock() {
        let mut s = returning();
        s.resume.as_mut().unwrap().bar = None;
        let Hero::Continue { overline, .. } = HomeData::build(&s, &at(9)).hero else {
            panic!("expected Continue");
        };
        assert_eq!(overline, "Continue \u{b7} 2:00 of 4:52");
    }

    #[test]
    fn no_history_picks_three_shortest_songs() {
        let d = HomeData::build(&first_visit(), &at(9));
        let Hero::PickFirst(picks) = d.hero else {
            panic!("expected PickFirst")
        };
        assert_eq!(picks.len(), 3);
        assert!(d.first_visit);
        assert_eq!(d.greeting.text(), "Welcome to Sonicthesia");
        assert_eq!(d.today.title, "Your first lesson");
        assert!(d.week.empty);
        assert!(d.recent.is_empty());
    }

    #[test]
    fn no_songs_at_all_is_empty() {
        let d = HomeData::build(&HomeSources::default(), &at(9));
        assert_eq!(d.hero, Hero::Empty);
    }

    #[test]
    fn a_resume_record_for_a_deleted_song_is_ignored() {
        assert!(usable_resume(Some(resume()), |_| false).is_none());
        assert!(usable_resume(Some(resume()), |_| true).is_some());
        assert!(usable_resume(None, |_| true).is_none());
        // Home then falls back to the suggestions, or to the recent list when it has one.
        let mut s = returning();
        s.resume = usable_resume(s.resume.take(), |_| false);
        let d = HomeData::build(&s, &at(9));
        assert!(matches!(d.hero, Hero::PickFirst(_)));
        assert_eq!(d.recent.len(), 4);
        s.shortest.clear();
        assert_eq!(HomeData::build(&s, &at(9)).hero, Hero::Empty);
    }

    #[test]
    fn greeting_boundaries() {
        assert_eq!(Greeting::for_hour(4), Greeting::Evening);
        assert_eq!(Greeting::for_hour(5), Greeting::Morning);
        assert_eq!(Greeting::for_hour(11), Greeting::Morning);
        assert_eq!(Greeting::for_hour(12), Greeting::Afternoon);
        assert_eq!(Greeting::for_hour(17), Greeting::Afternoon);
        assert_eq!(Greeting::for_hour(18), Greeting::Evening);
        assert_eq!(Greeting::for_hour(23), Greeting::Evening);
        assert_eq!(Greeting::for_hour(0), Greeting::Evening);
    }

    #[test]
    fn the_greeting_follows_the_hour_for_returning_players() {
        let s = returning();
        assert_eq!(HomeData::build(&s, &at(4)).greeting.text(), "Good evening");
        assert_eq!(HomeData::build(&s, &at(5)).greeting.text(), "Good morning");
        assert_eq!(
            HomeData::build(&s, &at(12)).greeting.text(),
            "Good afternoon"
        );
        assert_eq!(HomeData::build(&s, &at(18)).greeting.text(), "Good evening");
    }

    #[test]
    fn week_labels_follow_the_real_weekdays() {
        // Monday: Tue Wed Thu Fri Sat Sun, then Today.
        assert_eq!(
            week_labels(Weekday::Mon),
            ["T", "W", "T", "F", "S", "S", "Today"]
        );
        assert_eq!(
            week_labels(Weekday::Sun),
            ["M", "T", "W", "T", "F", "S", "Today"]
        );
    }

    #[test]
    fn week_card_rounds_to_minutes_and_reports_the_level() {
        let w = HomeData::build(&returning(), &at(9)).week;
        assert_eq!(w.minutes, [60, 0, 10, 2, 0, 0, 20]);
        assert_eq!(w.total_minutes, 92);
        assert!(!w.empty);
        assert_eq!((w.level, w.xp_to_go), (7, 340));
        assert!((w.level_progress - 0.66).abs() < 1e-4);
    }

    #[test]
    fn today_card_marks_done_current_and_todo() {
        let t = HomeData::build(&returning(), &at(9)).today;
        assert_eq!(t.title, "Today's practice");
        assert_eq!(t.summary, "1 of 3 \u{b7} 10 min");
        let states: Vec<_> = t.rows.iter().map(|r| r.state).collect();
        assert_eq!(states, [RowState::Done, RowState::Current, RowState::Todo]);
        assert_eq!(t.rows[0].label, "Warm-up \u{b7} C major scale");
        assert_eq!(t.rows[1].label, "Left-hand chords");
        assert_eq!(t.button, "Start session");
        // Finished parts are not queued again.
        assert_eq!(
            t.queue,
            [
                ("c".to_string(), "6".to_string()),
                ("c".to_string(), "4".to_string())
            ]
        );
    }

    #[test]
    fn today_card_without_lessons_points_to_learn() {
        let t = HomeData::build(&HomeSources::default(), &at(9)).today;
        assert!(t.rows.is_empty());
        assert_eq!(t.button, "Open Learn");
    }

    #[test]
    fn recent_rows_show_the_best_score_and_cap_at_four() {
        let r = HomeData::build(&returning(), &at(9)).recent;
        assert_eq!(r.len(), 4);
        assert_eq!(r[1].title, "Gymnop\u{e9}die No. 1");
        assert_eq!(r[1].subtitle, "Best 92%");
        assert_eq!(r[3].subtitle, "No score yet");
    }

    #[test]
    fn clock_formats_minutes_and_seconds() {
        assert_eq!(clock(292.0), "4:52");
        assert_eq!(clock(5.4), "0:05");
        assert_eq!(clock(-3.0), "0:00");
    }
}
