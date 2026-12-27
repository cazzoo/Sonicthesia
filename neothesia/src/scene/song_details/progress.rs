//! The Progress tab of a song's page, as pure data: what the player's timed runs say about
//! the passages they miss most.

use crate::coach::analysis::{
    RunPoint, WeakSection, main_trouble, section_points, timed_song_runs, weak_sections,
};
use crate::coach::bars::BarMap;
use crate::coach::recorder::RunRecord;

/// Timed runs needed before anything shows.
pub const RUNS_NEEDED: usize = 3;
/// Runs shown in the chart: the newest ones, oldest first.
pub const MAX_POINTS: usize = 8;
/// The change in missed notes, in percentage points, that counts as better or worse.
const CHANGE_POINTS: i32 = 5;

/// A weak passage and how it went, run by run (oldest first).
#[derive(Clone, Debug, PartialEq)]
pub struct Passage {
    pub section: WeakSection,
    pub points: Vec<RunPoint>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ProgressView {
    /// Fewer than [`RUNS_NEEDED`] timed runs.
    Locked { runs: usize },
    /// No weak passage: the whole song, run by run.
    Clean { points: Vec<RunPoint> },
    /// Worst first, at most 3.
    Tricky { passages: Vec<Passage> },
}

impl ProgressView {
    /// The weak passages, empty unless the view is [`ProgressView::Tricky`].
    pub fn passages(&self) -> &[Passage] {
        match self {
            ProgressView::Tricky { passages } => passages,
            _ => &[],
        }
    }
}

fn newest(mut points: Vec<RunPoint>) -> Vec<RunPoint> {
    points.drain(..points.len().saturating_sub(MAX_POINTS));
    points
}

/// The view of a song's `runs` (newest first, as `recent_runs` returns them).
pub fn progress_view(runs: &[RunRecord], bars: &BarMap) -> ProgressView {
    let timed = timed_song_runs(runs);
    if timed < RUNS_NEEDED {
        return ProgressView::Locked { runs: timed };
    }
    let passages: Vec<Passage> = weak_sections(runs, bars)
        .into_iter()
        .map(|section| Passage {
            points: newest(section_points(
                runs,
                bars,
                (section.first_bar, section.last_bar),
            )),
            section,
        })
        .collect();
    if passages.is_empty() {
        ProgressView::Clean {
            points: newest(section_points(runs, bars, (1, u32::MAX))),
        }
    } else {
        ProgressView::Tricky { passages }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trend {
    Better,
    Steady,
    Worse,
}

/// The share of notes missed, in percent.
pub fn percent(point: &RunPoint) -> u32 {
    (point.error_rate.clamp(0.0, 1.0) * 100.0).round() as u32
}

/// The first shown point against the last.
pub fn trend(points: &[RunPoint]) -> Trend {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return Trend::Steady;
    };
    match percent(last) as i32 - percent(first) as i32 {
        d if d <= -CHANGE_POINTS => Trend::Better,
        d if d >= CHANGE_POINTS => Trend::Worse,
        _ => Trend::Steady,
    }
}

pub fn trend_text(points: &[RunPoint]) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return String::new();
    };
    let (a, b) = (percent(first), percent(last));
    if points.len() == 1 {
        return format!("{b}% missed");
    }
    match trend(points) {
        Trend::Better => format!("Improving: {a}% \u{2192} {b}% missed"),
        Trend::Worse => format!("{b}% missed, up from {a}%"),
        Trend::Steady => format!("Steady: around {b}% missed"),
    }
}

/// [`trend_text`] without the trailing "missed", for where the full one needs two lines; the
/// chart's caption already says what the numbers count.
pub fn trend_text_short(points: &[RunPoint]) -> String {
    let (Some(first), Some(last)) = (points.first(), points.last()) else {
        return String::new();
    };
    let (a, b) = (percent(first), percent(last));
    if points.len() == 1 {
        return format!("{b}%");
    }
    match trend(points) {
        Trend::Better => format!("Improving: {a}% \u{2192} {b}%"),
        Trend::Worse => format!("{b}%, up from {a}%"),
        Trend::Steady => format!("Steady: around {b}%"),
    }
}

/// "Mostly left-hand leaps"; empty when nothing stands out.
pub fn why_text(section: &WeakSection) -> String {
    main_trouble(section).map_or_else(String::new, |w| format!("Mostly {w}"))
}

/// "×1", "×0.75", "×0.6".
pub fn speed_text(speed: f32) -> String {
    let s = format!("{speed:.2}");
    format!("\u{d7}{}", s.trim_end_matches('0').trim_end_matches('.'))
}

/// "Bars 12–16" or "Bar 24".
pub fn passage_label(section: &WeakSection) -> String {
    if section.first_bar == section.last_bar {
        format!("Bar {}", section.first_bar)
    } else {
        format!("Bars {}\u{2013}{}", section.first_bar, section.last_bar)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coach::recorder::{NoteOutcome, NoteRecord};
    use crate::course::smf::Hand;

    fn bars() -> BarMap {
        BarMap::new(480, &[], &[]) // 4/4 at 120 BPM: a bar is 2 s
    }

    /// Eight bars of four notes; bar 3 misses `bad` notes.
    fn run(bad: u32, speed: f32) -> RunRecord {
        let notes = (0..8u32)
            .flat_map(|b| (0..4u32).map(move |i| (b, i)))
            .map(|(b, i)| NoteRecord {
                time_s: b as f32 * 2.0 + i as f32 * 0.5,
                pitch: 60,
                hand: Hand::Left,
                outcome: if b == 2 && i < bad {
                    NoteOutcome::Miss
                } else {
                    NoteOutcome::Hit { timing_ms: 0.0 }
                },
                wrong_near: 0,
            })
            .collect();
        RunRecord {
            song_key: "s".into(),
            started_at: 0,
            speed,
            timed: true,
            notes,
        }
    }

    fn points(rates: &[u32]) -> Vec<RunPoint> {
        rates
            .iter()
            .map(|r| RunPoint {
                error_rate: *r as f32 / 100.0,
                speed: 1.0,
            })
            .collect()
    }

    #[test]
    fn locked_under_three_timed_runs() {
        for n in 0..3 {
            let mut runs: Vec<_> = (0..n).map(|_| run(4, 1.0)).collect();
            let mut untimed = run(4, 1.0);
            untimed.timed = false;
            runs.push(untimed);
            assert_eq!(
                progress_view(&runs, &bars()),
                ProgressView::Locked { runs: n }
            );
        }
    }

    #[test]
    fn three_clean_runs_show_the_whole_song() {
        let runs = [run(0, 1.0), run(0, 0.75), run(0, 0.5)];
        let ProgressView::Clean { points } = progress_view(&runs, &bars()) else {
            panic!("clean");
        };
        // Oldest first.
        assert_eq!(
            points.iter().map(|p| p.speed).collect::<Vec<_>>(),
            [0.5, 0.75, 1.0]
        );
    }

    #[test]
    fn a_weak_passage_keeps_the_newest_eight_runs_oldest_first() {
        // Newest first: the newest has speed 1.0, and only 8 of the 10 show.
        let runs: Vec<_> = (0..10).map(|i| run(3, 1.0 - i as f32 * 0.05)).collect();
        let view = progress_view(&runs, &bars());
        let passages = view.passages();
        assert_eq!(passages.len(), 1);
        assert_eq!(passages[0].section.first_bar, 3);
        let speeds: Vec<f32> = passages[0].points.iter().map(|p| p.speed).collect();
        assert_eq!(speeds.len(), MAX_POINTS);
        assert!(speeds.windows(2).all(|w| w[0] < w[1]));
        assert_eq!(speeds[7], 1.0);
    }

    #[test]
    fn trends_and_their_texts() {
        let better = points(&[55, 40, 28]);
        assert_eq!(trend(&better), Trend::Better);
        assert_eq!(trend_text(&better), "Improving: 55% \u{2192} 28% missed");
        let worse = points(&[20, 28]);
        assert_eq!(trend(&worse), Trend::Worse);
        assert_eq!(trend_text(&worse), "28% missed, up from 20%");
        let steady = points(&[34, 30]);
        assert_eq!(trend(&steady), Trend::Steady);
        assert_eq!(trend_text(&steady), "Steady: around 30% missed");
        assert_eq!(trend(&points(&[35, 30])), Trend::Better);
        assert_eq!(trend(&points(&[30, 35])), Trend::Worse);
        assert_eq!(trend_text(&points(&[30])), "30% missed");
        assert_eq!(trend_text_short(&better), "Improving: 55% \u{2192} 28%");
        assert_eq!(trend_text_short(&worse), "28%, up from 20%");
        assert_eq!(trend_text_short(&steady), "Steady: around 30%");
        assert_eq!(trend_text_short(&points(&[30])), "30%");
        assert_eq!(trend_text_short(&[]), "");
    }

    #[test]
    fn why_and_speed_texts() {
        let mut s = WeakSection {
            first_bar: 1,
            last_bar: 1,
            error_rate: 0.5,
            main_tags: vec!["leap"],
            mostly_hand: Some(Hand::Left),
        };
        assert_eq!(why_text(&s), "Mostly left-hand leaps");
        (s.main_tags, s.mostly_hand) = (Vec::new(), None);
        assert_eq!(why_text(&s), "");
        assert_eq!(speed_text(1.0), "\u{d7}1");
        assert_eq!(speed_text(0.75), "\u{d7}0.75");
        assert_eq!(speed_text(0.6), "\u{d7}0.6");
        assert_eq!(speed_text(1.5), "\u{d7}1.5");
    }
}
