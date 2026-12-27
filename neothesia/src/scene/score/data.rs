//! The Score page's pure state: what the hero and the timing card show, built once from the
//! run's [`ScoreData`] and the comparison with the best earlier score.

use crate::community::ranked::NotRanked;
use crate::scoring::run_summary::{VsBest, group_thousands, mmss};
use crate::scoring_data::ScoreData;
use crate::ui::kit::display::ChipTone;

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
            Badge::NewBest(n) => Some(format!(
                "New personal best \u{b7} +{} pts",
                group_thousands(*n as u64)
            )),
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
    } else if data.hands_switched {
        Badge::None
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
    if ms < 0.0 {
        format!("{n} ms early on average")
    } else {
        format!("{n} ms late on average")
    }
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

// ---------------------------------------------------------------- the side cards

fn technique_name(tag: &str) -> &'static str {
    match tag {
        "left_hand" => "your left hand",
        "right_hand" => "your right hand",
        "hands_together" => "playing both hands together",
        "chord" => "chords",
        "black_keys" => "the black keys",
        "leap" => "leaps",
        "big_leap" => "big leaps",
        "fast_run" => "fast runs",
        "syncopation" => "off-beat rhythms",
        "repeated_notes" => "repeated notes",
        _ => "this technique",
    }
}

/// Encouraging line for a weak technique.
pub fn technique_text(tag: &str) -> String {
    format!(
        "A little extra practice with {} will go a long way.",
        technique_name(tag)
    )
}

/// The stripe tone of a hardest-bars row: danger, accent, then muted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stripe {
    Danger,
    Accent,
    Muted,
}

/// One weak passage in the Hardest bars card.
#[derive(Clone, Debug, PartialEq)]
pub struct BarRow {
    /// "Bars 12\u{2013}16" or "Bar 9".
    pub label: String,
    /// "38% missed \u{b7} leaps".
    pub why: String,
    /// 1-based inclusive.
    pub bars: (u32, u32),
    pub stripe: Stripe,
    /// The passage a drill would work on.
    pub section: crate::coach::analysis::WeakSection,
}

/// The first technique tip with its first suggested lesson.
#[derive(Clone, Debug, PartialEq)]
pub struct Tip {
    pub text: String,
    /// (course id, lesson id, lesson title).
    pub lesson: Option<(String, String, String)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HardestView {
    pub rows: Vec<BarRow>,
    pub tip: Option<Tip>,
    /// The song's timed runs behind the rows (at most 5).
    pub timed_runs: usize,
}

/// Timed runs a song needs before weak passages can show.
pub const RUNS_FOR_BARS: usize = 3;

/// Rows shown in the Hardest bars card.
pub const MAX_BAR_ROWS: usize = 3;
/// XP lines shown in the XP card.
pub const MAX_XP_LINES: usize = 4;

/// "Bar 9" or "Bars 12\u{2013}16".
pub fn bars_label(first: u32, last: u32) -> String {
    if first == last {
        format!("Bar {first}")
    } else {
        format!("Bars {first}\u{2013}{last}")
    }
}

/// "{pct}% missed \u{b7} {main tag}".
pub fn why_text(section: &crate::coach::analysis::WeakSection) -> String {
    let pct = (section.error_rate.clamp(0.0, 1.0) * 100.0).round() as u32;
    let tag = crate::coach::analysis::tag_phrase(section.main_tags.first().copied().unwrap_or(""));
    format!("{pct}% missed \u{b7} {tag}")
}

/// The card's rows and tip from the coach advice. Empty advice gives no rows and no tip.
pub fn hardest_view(
    advice: &crate::coach::advice::Advice,
    courses: &[crate::course::Course],
) -> HardestView {
    let rows = advice
        .sections
        .iter()
        .take(MAX_BAR_ROWS)
        .enumerate()
        .map(|(i, s)| BarRow {
            label: bars_label(s.first_bar, s.last_bar),
            why: why_text(s),
            bars: (s.first_bar.min(s.last_bar), s.first_bar.max(s.last_bar)),
            section: s.clone(),
            stripe: match i {
                0 => Stripe::Danger,
                1 => Stripe::Accent,
                _ => Stripe::Muted,
            },
        })
        .collect();
    let tip = advice.techniques.first().map(|t| {
        let lesson = t.lessons.first().and_then(|(c, l)| {
            let title = courses
                .iter()
                .find(|x| &x.id == c)?
                .lesson(l)?
                .title
                .clone();
            Some((c.clone(), l.clone(), title))
        });
        Tip {
            text: technique_text(t.tag.tag),
            lesson,
        }
    });
    HardestView {
        rows,
        tip,
        timed_runs: advice.timed_runs,
    }
}

/// One line of the XP card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct XpRow {
    pub label: String,
    pub xp: u32,
    /// An achievement line takes the accent tone.
    pub accent: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct XpView {
    pub total: u32,
    pub level: Option<u32>,
    pub rows: Vec<XpRow>,
    /// Fraction of the level and "{into} of {cost} XP to level {n+1}".
    pub bar: Option<(f32, String)>,
}

pub const NO_XP_TEXT: &str = "No XP \u{2014} runs under 30 s don't count";

impl XpView {
    pub fn title(&self) -> String {
        if self.total == 0 {
            "No XP".to_string()
        } else {
            format!("+{} XP", group_thousands(self.total as u64))
        }
    }

    pub fn is_empty(&self) -> bool {
        self.total == 0
    }
}

/// Build the XP card: up to four lines, the total of all of them, the level bar.
pub fn xp_view(
    lines: &[(String, u32)],
    achievements: &[String],
    level_bar: Option<(u32, u32, u32)>,
) -> XpView {
    let total = lines.iter().map(|(_, xp)| *xp).sum();
    let rows = lines
        .iter()
        .take(MAX_XP_LINES)
        .map(|(label, xp)| {
            let accent = label == "Achievement";
            let label = match (accent, achievements) {
                (true, [one]) => format!("Achievement \u{b7} {one}"),
                (true, many) if many.len() > 1 => format!("Achievements \u{b7} {}", many.len()),
                _ => label.clone(),
            };
            XpRow {
                label,
                xp: *xp,
                accent,
            }
        })
        .collect();
    let bar = level_bar.map(|(level, into, cost)| {
        let f = if cost == 0 {
            0.0
        } else {
            (into as f32 / cost as f32).clamp(0.0, 1.0)
        };
        (f, format!("{into} of {cost} XP to level {}", level + 1))
    });
    XpView {
        total,
        level: level_bar.map(|(l, _, _)| l),
        rows,
        bar,
    }
}

/// The ranking row's icon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RankIcon {
    Trophy,
    /// Info tone.
    Clock,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankRow {
    pub icon: RankIcon,
    /// Accent when placed, neutral when not ranked or rejected, info when pending.
    pub tone: crate::ui::kit::display::ChipTone,
    pub title: String,
    pub sub: Option<String>,
}

/// What a reason means for the player, when there is something to do about it.
fn not_ranked_hint(label: &str) -> Option<&'static str> {
    use crate::community::ranked::NotRanked as N;
    [N::LearnMode, N::WaitMode, N::SlowedDown, N::OneHand]
        .into_iter()
        .find(|r| r.label() == label)
        .map(|r| {
            if r == N::OneHand {
                "Rankings count both hands only."
            } else {
                "Play in Play mode at full speed to rank."
            }
        })
}

/// The ranking row for a [`RankView`]; `None` hides it.
pub fn rank_row(view: &crate::community::ranked::RankView) -> Option<RankRow> {
    use crate::community::ranked::RankView as R;
    match view {
        R::Hidden => None,
        R::Placed {
            rank,
            total,
            following,
            new_best,
        } => Some(RankRow {
            icon: RankIcon::Trophy,
            tone: ChipTone::Accent,
            title: format!(
                "#{} of {}{}",
                group_thousands(*rank as u64),
                group_thousands(*total as u64),
                if *new_best { " \u{b7} new best" } else { "" }
            ),
            sub: following.map(|f| format!("#{f} among people you follow")),
        }),
        R::NotRanked(label) => Some(RankRow {
            icon: RankIcon::Trophy,
            tone: ChipTone::Neutral,
            title: format!("Not ranked \u{b7} {label}"),
            sub: not_ranked_hint(label).map(str::to_string),
        }),
        R::Pending => Some(RankRow {
            icon: RankIcon::Clock,
            tone: ChipTone::Info,
            title: "Ranking pending".to_string(),
            sub: Some("Sent when the server is reachable.".to_string()),
        }),
        R::Rejected => Some(RankRow {
            icon: RankIcon::Trophy,
            tone: ChipTone::Neutral,
            title: "The server did not accept this score".to_string(),
            sub: None,
        }),
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StreakRow {
    pub title: String,
    pub sub: String,
}

/// The streak row; hidden at 0 days.
pub fn streak_row(days: u32, freezes: u8) -> Option<StreakRow> {
    if days == 0 {
        return None;
    }
    let sub = match freezes {
        0 => "Today counts".to_string(),
        1 => "Today counts \u{b7} 1 freeze saved".to_string(),
        n => format!("Today counts \u{b7} {n} freezes saved"),
    };
    Some(StreakRow {
        title: format!("{days}-day streak"),
        sub,
    })
}

/// Everything the second and third cards draw.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SideCards {
    pub hardest: HardestView,
    pub xp: XpView,
    pub rank: Option<RankRow>,
    pub streak: Option<StreakRow>,
}

/// Fraction below which a timeline slice reads as a trouble spot.
pub const TIMELINE_WEAK: f32 = 0.8;

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::scoring::run_summary::RunSummary;

    pub(crate) fn full_run() -> ScoreData {
        let mut hist = [0u32; 21];
        hist.copy_from_slice(&[
            2, 3, 5, 8, 13, 20, 30, 44, 62, 88, 110, 96, 70, 48, 32, 20, 12, 7, 4, 3, 2,
        ]);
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
                timeline: [
                    0.98, 0.97, 0.95, 0.93, 0.71, 0.66, 0.9, 0.96, 0.94, 0.88, 0.97, 0.99,
                ]
                .map(Some)
                .to_vec(),
                settings: "Play \u{b7} Both hands \u{b7} 100% speed".into(),
                timing_hist: hist,
            },
            ..ScoreData::default()
        }
    }

    #[test]
    fn a_full_run_maps_every_field() {
        let v = score_view(&full_run(), &VsBest::Delta(4));
        assert_eq!(
            (v.grade, v.stars, v.score, v.best_streak),
            ('A', 4, 48_920, 96)
        );
        assert_eq!((v.hit, v.total), (397, 415));
        assert_eq!(v.accuracy_text(), "92%");
        assert_eq!(v.score_text(), "48,920");
        assert_eq!(v.notes_text(), "397/415");
        assert_eq!(v.played_text(), "2:58");
        assert_eq!(
            v.breakdown,
            [("Perfect", 312), ("Great", 64), ("Good", 21), ("Miss", 18)]
        );
        assert_eq!(v.avg_offset_ms, -12.0);
        assert_eq!(v.timeline.len(), 12);
        assert_eq!(v.badge, Badge::NewBest(4));
        assert!((v.accuracy_fraction() - 0.92).abs() < 1e-6);
    }

    #[test]
    fn a_zero_note_run_reads_zero_percent_grade_f() {
        let data = ScoreData {
            accuracy: f64::NAN,
            ..ScoreData::default()
        };
        let v = score_view(&data, &VsBest::FirstRun);
        assert_eq!(
            (v.accuracy, v.grade, v.stars, v.hit, v.total),
            (0.0, 'F', 0, 0, 0)
        );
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
    fn a_run_with_a_hand_switch_claims_no_best() {
        let mut data = full_run();
        data.hands_switched = true;
        data.ranked = Some(Err(NotRanked::HandsChanged));
        assert_eq!(score_view(&data, &VsBest::Delta(500)).badge, Badge::None);
        assert_eq!(score_view(&data, &VsBest::FirstRun).badge, Badge::None);
    }

    #[test]
    fn the_badge_follows_the_best() {
        let data = full_run();
        assert_eq!(score_view(&data, &VsBest::FirstRun).badge, Badge::FirstRun);
        assert_eq!(
            score_view(&data, &VsBest::Delta(1)).badge,
            Badge::NewBest(1)
        );
        assert_eq!(score_view(&data, &VsBest::Delta(0)).badge, Badge::None);
        assert_eq!(score_view(&data, &VsBest::Delta(-9)).badge, Badge::None);
        let mut other = full_run();
        other.ranked = Some(Err(NotRanked::Disturbed));
        assert_eq!(
            score_view(&other, &VsBest::Delta(3)).badge,
            Badge::NewBest(3)
        );
    }

    #[test]
    fn badge_copy() {
        assert_eq!(
            Badge::NewBest(1200).text().unwrap(),
            "New personal best \u{b7} +1,200 pts"
        );
        assert_eq!(
            Badge::FirstRun.text().unwrap(),
            "First run \u{2014} this is the best to beat"
        );
        assert_eq!(
            Badge::OneHand.text().unwrap(),
            "One hand \u{b7} not saved as a best"
        );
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

    #[test]
    fn bar_labels_for_one_bar_and_a_range() {
        assert_eq!(bars_label(9, 9), "Bar 9");
        assert_eq!(bars_label(12, 16), "Bars 12\u{2013}16");
    }

    fn section(
        a: u32,
        b: u32,
        rate: f32,
        tags: Vec<&'static str>,
    ) -> crate::coach::analysis::WeakSection {
        crate::coach::analysis::WeakSection {
            first_bar: a,
            last_bar: b,
            error_rate: rate,
            main_tags: tags,
            mostly_hand: None,
        }
    }

    #[test]
    fn a_weak_row_reads_percent_and_main_tag() {
        assert_eq!(
            why_text(&section(12, 16, 0.382, vec!["leap", "chord"])),
            "38% missed \u{b7} leaps"
        );
        assert_eq!(
            why_text(&section(3, 3, 0.5, vec![])),
            "50% missed \u{b7} tricky passages"
        );
    }

    #[test]
    fn hardest_rows_cap_at_three_with_the_stripe_order() {
        let advice = crate::coach::advice::Advice {
            sections: (1..=5)
                .map(|i| section(i, i + 1, 0.3, vec!["leap"]))
                .collect(),
            techniques: vec![],
            timed_runs: 4,
        };
        let v = hardest_view(&advice, &[]);
        assert_eq!(v.rows.len(), 3);
        assert_eq!(v.timed_runs, 4);
        assert_eq!(v.rows[1].section, advice.sections[1]);
        assert_eq!(
            v.rows.iter().map(|r| r.stripe).collect::<Vec<_>>(),
            [Stripe::Danger, Stripe::Accent, Stripe::Muted]
        );
        assert_eq!(v.rows[0].bars, (1, 2));
        assert!(v.tip.is_none());
    }

    #[test]
    fn no_advice_means_no_rows_and_no_tip() {
        let v = hardest_view(&crate::coach::advice::Advice::default(), &[]);
        assert!(v.rows.is_empty() && v.tip.is_none());
    }

    #[test]
    fn the_tip_takes_the_first_technique() {
        let advice = crate::coach::advice::Advice {
            sections: vec![],
            techniques: vec![crate::coach::advice::TechniqueAdvice {
                tag: crate::coach::analysis::WeakTag {
                    tag: "leap",
                    error_rate: 0.4,
                    notes: 20,
                },
                lessons: vec![("no-such-course".into(), "l1".into())],
            }],
            timed_runs: 3,
        };
        let v = hardest_view(&advice, &[]);
        let tip = v.tip.unwrap();
        assert_eq!(
            tip.text,
            "A little extra practice with leaps will go a long way."
        );
        assert_eq!(
            tip.lesson, None,
            "a lesson that cannot be found shows no link"
        );
    }

    #[test]
    fn the_xp_card_sums_caps_and_captions() {
        let lines: Vec<(String, u32)> = vec![
            ("Play time".into(), 18),
            ("Notes hit".into(), 19),
            ("First play of the day".into(), 25),
            ("Achievement".into(), 100),
            ("Review".into(), 10),
        ];
        let v = xp_view(&lines, &["In the Zone".to_string()], Some((7, 340, 400)));
        assert_eq!(v.total, 172);
        assert_eq!(v.title(), "+172 XP");
        assert_eq!(v.rows.len(), 4);
        assert_eq!(
            v.rows[3],
            XpRow {
                label: "Achievement \u{b7} In the Zone".into(),
                xp: 100,
                accent: true
            }
        );
        assert!(!v.rows[0].accent);
        assert_eq!(v.level, Some(7));
        let (f, cap) = v.bar.unwrap();
        assert!((f - 0.85).abs() < 1e-6);
        assert_eq!(cap, "340 of 400 XP to level 8");
    }

    #[test]
    fn the_xp_card_with_nothing_earned_is_empty() {
        let v = xp_view(&[], &[], None);
        assert!(v.is_empty());
        assert_eq!(v.title(), "No XP");
        assert_eq!(NO_XP_TEXT, "No XP \u{2014} runs under 30 s don't count");
        assert!(v.bar.is_none() && v.level.is_none());
        assert_eq!(
            xp_view(&[], &[], Some((1, 0, 0))).bar.unwrap().0,
            0.0,
            "no division by zero"
        );
    }

    #[test]
    fn the_ranking_row_for_every_rank_view() {
        use crate::community::ranked::RankView as R;
        let placed = rank_row(&R::Placed {
            rank: 14,
            total: 1204,
            following: Some(3),
            new_best: true,
        })
        .unwrap();
        assert_eq!(placed.title, "#14 of 1,204 \u{b7} new best");
        assert_eq!(placed.sub.as_deref(), Some("#3 among people you follow"));
        assert_eq!(placed.icon, RankIcon::Trophy);
        let plain = rank_row(&R::Placed {
            rank: 4,
            total: 20,
            following: None,
            new_best: false,
        })
        .unwrap();
        assert_eq!((plain.title.as_str(), plain.sub), ("#4 of 20", None));
        let one = rank_row(&R::NotRanked("one hand only")).unwrap();
        assert_eq!(one.title, "Not ranked \u{b7} one hand only");
        assert_eq!(one.sub.as_deref(), Some("Rankings count both hands only."));
        for label in ["Learn mode", "Wait mode", "slowed down"] {
            let r = rank_row(&R::NotRanked(label)).unwrap();
            assert_eq!(
                r.sub.as_deref(),
                Some("Play in Play mode at full speed to rank."),
                "{label}"
            );
        }
        assert_eq!(rank_row(&R::NotRanked("Free Play")).unwrap().sub, None);
        let pending = rank_row(&R::Pending).unwrap();
        assert_eq!(
            (pending.icon, pending.title.as_str()),
            (RankIcon::Clock, "Ranking pending")
        );
        assert_eq!(
            pending.sub.as_deref(),
            Some("Sent when the server is reachable.")
        );
        assert_eq!(
            rank_row(&R::Rejected).unwrap().title,
            "The server did not accept this score"
        );
        assert_eq!(rank_row(&R::Hidden), None);
        assert_eq!(placed.tone, ChipTone::Accent);
        assert_eq!(one.tone, ChipTone::Neutral);
        assert_eq!(pending.tone, ChipTone::Info);
    }

    #[test]
    fn the_streak_row_for_zero_one_and_two_freezes() {
        assert_eq!(streak_row(0, 2), None);
        let s = streak_row(12, 0).unwrap();
        assert_eq!(
            (s.title.as_str(), s.sub.as_str()),
            ("12-day streak", "Today counts")
        );
        assert_eq!(
            streak_row(12, 1).unwrap().sub,
            "Today counts \u{b7} 1 freeze saved"
        );
        assert_eq!(
            streak_row(12, 2).unwrap().sub,
            "Today counts \u{b7} 2 freezes saved"
        );
    }
}
