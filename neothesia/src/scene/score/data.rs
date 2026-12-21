//! The Score page's pure state: what the hero and the timing card show, built once from the
//! run's [`ScoreData`] and the comparison with the best earlier score.

use crate::community::ranked::NotRanked;
use crate::scoring::run_summary::{VsBest, group_thousands, mmss};
use crate::scoring_data::ScoreData;

/// The pill above the grade.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Badge {
    /// A new personal best, by this many points.
    NewBest(i64),
    /// The first scored run of the song.
    FirstRun,
    /// A one-hand run: never saved as a best.
    OneHand,
    None,
}

impl Badge {
    /// The pill's text; `None` shows nothing.
    pub fn text(&self) -> Option<String> {
        match self {
            Badge::NewBest(n) => Some(format!("New personal best \u{b7} +{} pts", group_thousands(*n as u64))),
            Badge::FirstRun => Some("First run \u{2014} this is the best to beat".to_string()),
            Badge::OneHand => Some("One hand \u{b7} not saved as a best".to_string()),
            Badge::None => None,
        }
    }
}

/// Everything the hero and the Timing card draw.
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreView {
    /// Percent, 0..=100.
    pub accuracy: f32,
    pub grade: char,
    /// 0..=5.
    pub stars: u8,
    pub score: u64,
    pub best_streak: u32,
    pub hit: u32,
    pub total: u32,
    pub played_secs: f32,
    /// "Play · Both hands · 100% speed"
    pub settings: String,
    pub badge: Badge,
    /// Perfect, Great, Good, Miss.
    pub breakdown: [(&'static str, u32); 4],
    /// Mean signed timing in ms (negative: early); 0 without hits.
    pub avg_offset_ms: f32,
    pub timing_hist: [u32; 21],
    pub timeline: Vec<Option<f32>>,
}

/// Build the page state. Never divides: a run with no notes reads 0 %, grade F.
pub fn score_view(data: &ScoreData, vs_best: &VsBest) -> ScoreView {
    let one_hand = matches!(data.ranked, Some(Err(NotRanked::OneHand)));
    let badge = if one_hand {
        Badge::OneHand
    } else {
        match vs_best {
            VsBest::FirstRun if data.score > 0 => Badge::FirstRun,
            VsBest::Delta(d) if *d > 0 => Badge::NewBest(*d),
            _ => Badge::None,
        }
    };
    let accuracy = if data.total_notes == 0 || !data.accuracy.is_finite() {
        0.0
    } else {
        (data.accuracy as f32).clamp(0.0, 100.0)
    };
    ScoreView {
        accuracy,
        grade: data.grade.chars().next().unwrap_or('F'),
        stars: data.stars.min(5) as u8,
        score: data.score,
        best_streak: data.max_streak,
        hit: data.correct_notes as u32,
        total: data.total_notes as u32,
        played_secs: data.summary.played_secs,
        settings: data.summary.settings.clone(),
        badge,
        breakdown: [
            ("Perfect", data.perfect_count),
            ("Great", data.good_count),
            ("Good", data.okay_count),
            ("Miss", data.missed_notes as u32),
        ],
        avg_offset_ms: data.summary.avg_offset_ms.unwrap_or(0.0),
        timing_hist: data.summary.timing_hist,
        timeline: data.summary.timeline.clone(),
    }
}

impl ScoreView {
    /// "48,920"
    pub fn score_text(&self) -> String {
        group_thousands(self.score)
    }

    /// "397/415"
    pub fn notes_text(&self) -> String {
        format!("{}/{}", self.hit, self.total)
    }

    /// "2:58"
    pub fn played_text(&self) -> String {
        mmss(self.played_secs)
    }

    /// "92%"
    pub fn accuracy_text(&self) -> String {
        format!("{}%", self.accuracy.round() as u32)
    }

    /// The ring's fill, 0..=1.
    pub fn accuracy_fraction(&self) -> f32 {
        self.accuracy / 100.0
    }
}

/// The Timing card's right-hand note.
pub fn avg_offset_text(ms: f32) -> String {
    if ms.abs() < 3.0 {
        return "Right on time".to_string();
    }
    let n = ms.abs().round() as u32;
    if ms < 0.0 { format!("{n} ms early on average") } else { format!("{n} ms late on average") }
}

/// Bar heights (0..=1) of the 21-bin histogram, scaled to the tallest bin (floor 1).
pub fn hist_values(hist: &[u32; 21]) -> Vec<f32> {
    let max = hist.iter().copied().max().unwrap_or(0).max(1) as f32;
    hist.iter().map(|&v| v as f32 / max).collect()
}

/// The accent strength of histogram bin `i`: how near it is to the centre bin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BinTone {
    Strong,
    Soft,
    Muted,
}

pub fn bin_tone(i: usize) -> BinTone {
    match i.abs_diff(10) {
        0..=2 => BinTone::Strong,
        3..=5 => BinTone::Soft,
        _ => BinTone::Muted,
    }
}

/// Fraction below which a timeline slice reads as a trouble spot.
pub const TIMELINE_WEAK: f32 = 0.8;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::scoring::run_summary::RunSummary;

    pub(crate) fn full_run() -> ScoreData {
        let mut hist = [0u32; 21];
        hist.copy_from_slice(&[2, 3, 5, 8, 13, 20, 30, 44, 62, 88, 110, 96, 70, 48, 32, 20, 12, 7, 4, 3, 2]);
        ScoreData {
            total_notes: 415,
            correct_notes: 397,
            missed_notes: 18,
            accuracy: 92.0,
            grade: "A".into(),
            stars: 4,
            max_streak: 96,
            score: 48_920,
            perfect_count: 312,
            good_count: 64,
            okay_count: 21,
            summary: RunSummary {
                played_secs: 178.0,
                song_secs: 170.0,
                avg_offset_ms: Some(-12.0),
                timeline: vec![Some(0.98), Some(0.71), None, Some(0.9)],
                settings: "Play \u{b7} Both hands \u{b7} 100% speed".into(),
                timing_hist: hist,
            },
            ..ScoreData::default()
        }
    }

    #[test]
    fn a_full_run_maps_every_field() {
        let v = score_view(&full_run(), &VsBest::Delta(4));
        assert_eq!((v.grade, v.stars, v.score, v.best_streak), ('A', 4, 48_920, 96));
        assert_eq!((v.hit, v.total), (397, 415));
        assert_eq!(v.accuracy_text(), "92%");
        assert_eq!(v.score_text(), "48,920");
        assert_eq!(v.notes_text(), "397/415");
        assert_eq!(v.played_text(), "2:58");
        assert_eq!(v.breakdown, [("Perfect", 312), ("Great", 64), ("Good", 21), ("Miss", 18)]);
        assert_eq!(v.avg_offset_ms, -12.0);
        assert_eq!(v.timeline.len(), 4);
        assert_eq!(v.badge, Badge::NewBest(4));
        assert!((v.accuracy_fraction() - 0.92).abs() < 1e-6);
    }

    #[test]
    fn a_zero_note_run_reads_zero_percent_grade_f() {
        let data = ScoreData { accuracy: f64::NAN, ..ScoreData::default() };
        let v = score_view(&data, &VsBest::FirstRun);
        assert_eq!((v.accuracy, v.grade, v.stars, v.hit, v.total), (0.0, 'F', 0, 0, 0));
        assert_eq!(v.accuracy_text(), "0%");
        assert_eq!(v.badge, Badge::None, "a zero score is no best to beat");
        assert_eq!(avg_offset_text(v.avg_offset_ms), "Right on time");
        assert_eq!(hist_values(&v.timing_hist), vec![0.0; 21]);
    }

    #[test]
    fn a_one_hand_run_shows_the_one_hand_badge() {
        let mut data = full_run();
        data.ranked = Some(Err(NotRanked::OneHand));
        assert_eq!(score_view(&data, &VsBest::Delta(500)).badge, Badge::OneHand);
        assert_eq!(score_view(&data, &VsBest::FirstRun).badge, Badge::OneHand);
    }

    #[test]
    fn the_badge_follows_the_best() {
        let data = full_run();
        assert_eq!(score_view(&data, &VsBest::FirstRun).badge, Badge::FirstRun);
        assert_eq!(score_view(&data, &VsBest::Delta(1)).badge, Badge::NewBest(1));
        assert_eq!(score_view(&data, &VsBest::Delta(0)).badge, Badge::None);
        assert_eq!(score_view(&data, &VsBest::Delta(-9)).badge, Badge::None);
        let mut other = full_run();
        other.ranked = Some(Err(NotRanked::Disturbed));
        assert_eq!(score_view(&other, &VsBest::Delta(3)).badge, Badge::NewBest(3));
    }

    #[test]
    fn badge_copy() {
        assert_eq!(Badge::NewBest(1200).text().unwrap(), "New personal best \u{b7} +1,200 pts");
        assert_eq!(Badge::FirstRun.text().unwrap(), "First run \u{2014} this is the best to beat");
        assert_eq!(Badge::OneHand.text().unwrap(), "One hand \u{b7} not saved as a best");
        assert_eq!(Badge::None.text(), None);
    }

    #[test]
    fn the_offset_copy_reads_early_late_and_on_time() {
        assert_eq!(avg_offset_text(-12.0), "12 ms early on average");
        assert_eq!(avg_offset_text(8.0), "8 ms late on average");
        assert_eq!(avg_offset_text(1.0), "Right on time");
        assert_eq!(avg_offset_text(-2.9), "Right on time");
    }

    #[test]
    fn histogram_values_scale_to_the_tallest_bin() {
        let v = hist_values(&full_run().summary.timing_hist);
        assert_eq!(v.len(), 21);
        assert_eq!(v[10], 1.0);
        assert!((v[0] - 2.0 / 110.0).abs() < 1e-6);
    }

    #[test]
    fn bins_near_the_centre_are_strong() {
        let tones: Vec<_> = (0..21).map(bin_tone).collect();
        assert_eq!(tones[10], BinTone::Strong);
        assert_eq!(tones[8], BinTone::Strong);
        assert_eq!(tones[12], BinTone::Strong);
        assert_eq!(tones[7], BinTone::Soft);
        assert_eq!(tones[15], BinTone::Soft);
        assert_eq!(tones[5 - 5], BinTone::Muted);
        assert_eq!(tones[16], BinTone::Muted);
    }
}
