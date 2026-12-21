//! Profile's pure state: a [`ProfileView`] built from the progress snapshot, plus the helpers
//! that format it. Nothing here reads the clock, the database or the screen.

use crate::progress::engine::{CalendarDay, ProfileSnapshot};
use crate::progress::toasts::challenge_title;
use crate::scene::song_details::data::{initials, thousands};

/// Columns of the streak calendar (12 weeks).
pub const CAL_COLS: u8 = 12;
/// Rows of the streak calendar (Monday first).
pub const CAL_ROWS: u8 = 7;
/// The freezes a player can hold.
pub const MAX_FREEZES: u8 = 2;

/// How a calendar cell is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CellTone {
    /// A day that counted towards the streak.
    Counted,
    /// Some practice, not enough to count.
    Some,
    /// No practice.
    None,
    /// Today.
    Today,
}

/// The calendar's cells as `(column, row, tone)`, oldest day first. `days` ends today and
/// `today_weekday` is today's row (Monday = 0). Today sits in the last column; the days after
/// it in that column do not exist, and days that would fall before the first column are dropped.
pub fn calendar_cells(days: &[CalendarDay], today_weekday: u8) -> Vec<(u8, u8, CellTone)> {
    let Some(last) = days.len().checked_sub(1) else {
        return Vec::new();
    };
    let weekday = today_weekday.min(CAL_ROWS - 1) as i64;
    let today_slot = (CAL_COLS as i64 - 1) * CAL_ROWS as i64 + weekday;
    days.iter()
        .enumerate()
        .filter_map(|(i, d)| {
            let slot = today_slot - (last - i) as i64;
            if slot < 0 {
                return None;
            }
            let tone = if i == last {
                CellTone::Today
            } else if d.counted {
                CellTone::Counted
            } else if d.active_secs > 0.0 {
                CellTone::Some
            } else {
                CellTone::None
            };
            Some(((slot / CAL_ROWS as i64) as u8, (slot % CAL_ROWS as i64) as u8, tone))
        })
        .collect()
}

/// A count for a tile: "1,286", and "48.2k" above 9,999 (one decimal, rounded down).
pub fn compact_count(n: u32) -> String {
    if n <= 9_999 {
        return thousands(n);
    }
    if n < 1_000_000 {
        let tenths = n / 100;
        let (whole, frac) = (tenths / 10, tenths % 10);
        return if frac == 0 || whole >= 100 { format!("{whole}k") } else { format!("{whole}.{frac}k") };
    }
    let tenths = n / 100_000;
    let (whole, frac) = (tenths / 10, tenths % 10);
    if frac == 0 { format!("{whole}M") } else { format!("{whole}.{frac}M") }
}

/// The name shown: the community nickname, else "You".
pub fn display_name(nickname: Option<&str>) -> String {
    match nickname.map(str::trim) {
        Some(n) if !n.is_empty() => n.to_string(),
        _ => "You".to_string(),
    }
}

/// The avatar's letters: the nickname's initials, else "ME".
pub fn avatar_initials(nickname: Option<&str>) -> String {
    let letters = nickname.map(initials).unwrap_or_default();
    if letters.is_empty() { "ME".to_string() } else { letters }
}

/// "{n}-day streak", hidden at 0 days.
pub fn streak_pill(current: u32) -> Option<String> {
    (current > 0).then(|| format!("{current}-day streak"))
}

/// "Following {n} \u{2192}"; `None` when community is off.
pub fn following_pill(count: Option<u32>) -> Option<String> {
    count.map(|n| format!("Following {n} \u{2192}"))
}

/// The line under the calendar.
pub fn streak_line(current: u32, longest: u32, freezes: u8) -> String {
    format!("{current} current \u{b7} {longest} longest \u{b7} {freezes}/{MAX_FREEZES} freezes")
}

/// One challenge block.
#[derive(Clone, Debug, PartialEq)]
pub struct ChallengeView {
    /// "Today" or "This week".
    pub overline: &'static str,
    pub title: String,
    pub fraction: f32,
    /// "{p} / {t}".
    pub progress: String,
    /// "+{xp} XP".
    pub reward: String,
    pub done: bool,
    /// The daily index the "Swap" link acts on; `None` when it cannot be swapped.
    pub swap: Option<usize>,
}

/// The progress fraction in 0..=1; a zero target counts as empty.
pub fn challenge_fraction(progress: u32, target: u32) -> f32 {
    if target == 0 { 0.0 } else { (progress as f32 / target as f32).clamp(0.0, 1.0) }
}

/// What the Totals card shows: (value, label) for minutes, notes, lessons and songs.
pub fn totals_tiles(t: &crate::progress::engine::Totals) -> [(String, &'static str); 4] {
    [
        (thousands(t.minutes), "minutes played"),
        (compact_count(t.notes_hit), "notes hit"),
        (thousands(t.lessons), "lessons finished"),
        (thousands(t.songs), "songs played"),
    ]
}

/// Everything the page draws.
#[derive(Clone, Debug, PartialEq)]
pub struct ProfileView {
    pub name: String,
    pub initials: String,
    pub level: u32,
    pub xp_fraction: f32,
    /// "{into} / {cost} XP \u{b7} {total} in total".
    pub xp_text: String,
    pub streak_pill: Option<String>,
    pub following_pill: Option<String>,
    pub cells: Vec<(u8, u8, CellTone)>,
    pub streak_line: String,
    pub challenges: Vec<ChallengeView>,
    pub totals: [(String, &'static str); 4],
}

impl ProfileView {
    /// `weekday` is today's row (Monday = 0); `following` is `None` when community is off.
    pub fn build(snap: &ProfileSnapshot, nickname: Option<&str>, following: Option<u32>, weekday: u8) -> Self {
        let mut challenges: Vec<ChallengeView> = snap
            .daily
            .iter()
            .enumerate()
            .map(|(i, c)| ChallengeView {
                overline: "Today",
                title: challenge_title(c),
                fraction: challenge_fraction(c.progress, c.target),
                progress: format!("{} / {}", c.progress.min(c.target), c.target),
                reward: format!("+{} XP", c.reward),
                done: c.done,
                swap: (snap.swap_available && !c.done).then_some(i),
            })
            .collect();
        if let Some(c) = &snap.weekly {
            challenges.push(ChallengeView {
                overline: "This week",
                title: challenge_title(c),
                fraction: challenge_fraction(c.progress, c.target),
                progress: format!("{} / {}", c.progress.min(c.target), c.target),
                reward: format!("+{} XP", c.reward),
                done: c.done,
                swap: None,
            });
        }
        Self {
            name: display_name(nickname),
            initials: avatar_initials(nickname),
            level: snap.level,
            xp_fraction: challenge_fraction(snap.xp_into_level, snap.level_cost),
            xp_text: format!(
                "{} / {} XP \u{b7} {} in total",
                thousands(snap.xp_into_level),
                thousands(snap.level_cost),
                thousands_u64(snap.total_xp)
            ),
            streak_pill: streak_pill(snap.streak.current),
            following_pill: following_pill(following),
            cells: calendar_cells(&snap.calendar, weekday),
            streak_line: streak_line(snap.streak.current, snap.streak.longest, snap.streak.freezes),
            challenges,
            totals: totals_tiles(&snap.totals),
        }
    }
}

fn thousands_u64(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::progress::challenges::{Challenge, ChallengeKind};
    use crate::progress::engine::Totals;
    use crate::progress::streak::StreakState;

    pub fn day(i: i64, secs: f32, counted: bool) -> CalendarDay {
        CalendarDay { day: i, active_secs: secs, counted }
    }

    fn challenge(kind: ChallengeKind, target: u32, progress: u32, reward: u32, weekly: bool) -> Challenge {
        Challenge {
            id: "c".into(),
            kind,
            target,
            progress,
            reward,
            day: 0,
            weekly,
            done: progress >= target,
            swapped: false,
        }
    }

    /// The mockup's player: level 7, a 12-day streak, two challenges, MeloMouse.
    pub fn snapshot() -> ProfileSnapshot {
        ProfileSnapshot {
            level: 7,
            xp_into_level: 340,
            level_cost: 400,
            total_xp: 2940,
            streak: StreakState { current: 12, longest: 21, freezes: 1, ..StreakState::default() },
            daily: vec![challenge(ChallengeKind::NoteStreak, 300, 216, 50, false)],
            weekly: Some(challenge(ChallengeKind::WeekPracticeDays, 5, 3, 150, true)),
            swap_available: true,
            achievements: Vec::new(),
            totals: Totals { minutes: 1286, notes_hit: 48_249, lessons: 34, songs: 27 },
            calendar: (0..84).map(|i| day(i, if i % 3 == 0 { 0.0 } else { 900.0 }, i % 3 == 1)).collect(),
        }
    }

    /// A brand-new player: nothing yet.
    pub fn empty_snapshot() -> ProfileSnapshot {
        ProfileSnapshot {
            level: 1,
            xp_into_level: 0,
            level_cost: 100,
            total_xp: 0,
            streak: StreakState::default(),
            daily: Vec::new(),
            weekly: None,
            swap_available: false,
            achievements: Vec::new(),
            totals: Totals::default(),
            calendar: Vec::new(),
        }
    }

    #[test]
    fn a_full_calendar_fills_twelve_columns_ending_today() {
        let days: Vec<CalendarDay> = (0..84).map(|i| day(i, 0.0, false)).collect();
        // Wednesday.
        let cells = calendar_cells(&days, 2);
        let (col, row, tone) = *cells.last().unwrap();
        assert_eq!((col, row, tone), (11, 2, CellTone::Today));
        // Nothing after today in the last column.
        assert!(cells.iter().all(|&(c, r, _)| c < 11 || r <= 2));
        assert!(cells.iter().all(|&(c, r, _)| c < CAL_COLS && r < CAL_ROWS));
        // The 4 oldest days fall before the first column.
        assert_eq!(cells.len(), 80);
        // Cells are unique.
        let mut spots: Vec<_> = cells.iter().map(|c| (c.0, c.1)).collect();
        spots.sort();
        spots.dedup();
        assert_eq!(spots.len(), cells.len());
        // The day before today is the cell above it.
        assert_eq!(cells[cells.len() - 2].0, 11);
        assert_eq!(cells[cells.len() - 2].1, 1);
    }

    #[test]
    fn a_sunday_calendar_keeps_every_day() {
        let days: Vec<CalendarDay> = (0..84).map(|i| day(i, 0.0, false)).collect();
        assert_eq!(calendar_cells(&days, 6).len(), 84);
    }

    #[test]
    fn calendar_tones() {
        let days = vec![day(0, 0.0, false), day(1, 60.0, false), day(2, 900.0, true), day(3, 0.0, true)];
        let tones: Vec<CellTone> = calendar_cells(&days, 6).iter().map(|c| c.2).collect();
        assert_eq!(tones, [CellTone::None, CellTone::Some, CellTone::Counted, CellTone::Today]);
    }

    #[test]
    fn an_empty_calendar_has_no_cells() {
        assert!(calendar_cells(&[], 3).is_empty());
    }

    #[test]
    fn compact_numbers() {
        assert_eq!(compact_count(0), "0");
        assert_eq!(compact_count(1286), "1,286");
        assert_eq!(compact_count(9_999), "9,999");
        assert_eq!(compact_count(10_000), "10k");
        assert_eq!(compact_count(48_249), "48.2k");
        assert_eq!(compact_count(123_456), "123k");
        assert_eq!(compact_count(1_250_000), "1.2M");
    }

    #[test]
    fn the_header_name_falls_back() {
        assert_eq!(display_name(Some("MeloMouse")), "MeloMouse");
        assert_eq!(display_name(Some("  ")), "You");
        assert_eq!(display_name(None), "You");
        assert_eq!(avatar_initials(Some("MeloMouse")), "ME");
        assert_eq!(avatar_initials(Some("piano_fox")), "PF");
        assert_eq!(avatar_initials(None), "ME");
        assert_eq!(avatar_initials(Some("")), "ME");
    }

    #[test]
    fn the_streak_pill_hides_at_zero() {
        assert_eq!(streak_pill(0), None);
        assert_eq!(streak_pill(1).as_deref(), Some("1-day streak"));
        assert_eq!(streak_pill(12).as_deref(), Some("12-day streak"));
        assert_eq!(following_pill(None), None);
        assert_eq!(following_pill(Some(6)).as_deref(), Some("Following 6 \u{2192}"));
    }

    #[test]
    fn the_view_has_the_mockup_s_copy() {
        let v = ProfileView::build(&snapshot(), Some("MeloMouse"), Some(6), 2);
        assert_eq!(v.name, "MeloMouse");
        assert_eq!(v.xp_text, "340 / 400 XP \u{b7} 2,940 in total");
        assert!((v.xp_fraction - 0.85).abs() < 1e-6);
        assert_eq!(v.streak_line, "12 current \u{b7} 21 longest \u{b7} 1/2 freezes");
        assert_eq!(v.challenges.len(), 2);
        assert_eq!(v.challenges[0].overline, "Today");
        assert_eq!(v.challenges[0].progress, "216 / 300");
        assert_eq!(v.challenges[0].reward, "+50 XP");
        assert_eq!(v.challenges[0].swap, Some(0));
        assert_eq!(v.challenges[1].overline, "This week");
        assert_eq!(v.challenges[1].swap, None);
        assert_eq!(v.totals[1].0, "48.2k");
        assert_eq!(v.totals[0], ("1,286".to_string(), "minutes played"));
    }

    #[test]
    fn a_new_player_builds_without_panicking() {
        let v = ProfileView::build(&empty_snapshot(), None, None, 0);
        assert_eq!(v.name, "You");
        assert_eq!(v.initials, "ME");
        assert!(v.streak_pill.is_none() && v.following_pill.is_none());
        assert!(v.cells.is_empty() && v.challenges.is_empty());
        assert_eq!(v.xp_fraction, 0.0);
    }

    #[test]
    fn a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe() {
        let mut snap = snapshot();
        snap.daily[0].progress = 300;
        snap.daily[0].done = true;
        let v = ProfileView::build(&snap, None, None, 0);
        assert!(v.challenges[0].done && v.challenges[0].swap.is_none());
        assert_eq!(challenge_fraction(5, 0), 0.0);
        assert_eq!(challenge_fraction(9, 3), 1.0);
    }
}
