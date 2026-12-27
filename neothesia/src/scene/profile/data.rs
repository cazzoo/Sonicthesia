//! Profile's pure state: a [`ProfileView`] built from the progress snapshot, plus the helpers
//! that format it. Nothing here reads the clock, the database or the screen.

use crate::progress::achievements::AchGroup;
use crate::progress::engine::{AchievementView, CalendarDay, ProfileSnapshot};
use crate::progress::toasts::challenge_title;
use crate::scene::song_details::data::thousands;
use crate::song_library::models::{RecentRun, run_meta};
use crate::ui::kit::display::initials;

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
            Some((
                (slot / CAL_ROWS as i64) as u8,
                (slot % CAL_ROWS as i64) as u8,
                tone,
            ))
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
        return if frac == 0 || whole >= 100 {
            format!("{whole}k")
        } else {
            format!("{whole}.{frac}k")
        };
    }
    let tenths = n / 100_000;
    let (whole, frac) = (tenths / 10, tenths % 10);
    if frac == 0 {
        format!("{whole}M")
    } else {
        format!("{whole}.{frac}M")
    }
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
    if letters.is_empty() {
        "ME".to_string()
    } else {
        letters
    }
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
    if target == 0 {
        0.0
    } else {
        (progress as f32 / target as f32).clamp(0.0, 1.0)
    }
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

/// Which achievements the card lists.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AchFilter {
    #[default]
    All,
    Unlocked,
    Locked,
}

impl AchFilter {
    /// The segmented control's labels, in order.
    pub const LABELS: [&'static str; 3] = ["All", "Unlocked", "Locked"];

    pub fn from_index(i: usize) -> Self {
        match i {
            1 => Self::Unlocked,
            2 => Self::Locked,
            _ => Self::All,
        }
    }
}

/// The achievements to list: unlocked first (definition order), then locked ones by progress
/// fraction (highest first), then hidden locked ones. Hidden locked achievements count as
/// Locked.
pub fn ordered_achievements(list: &[AchievementView], filter: AchFilter) -> Vec<&AchievementView> {
    let fraction = |a: &AchievementView| match a.progress {
        Some((d, g)) if g > 0 => d as f32 / g as f32,
        _ => 0.0,
    };
    let unlocked = list.iter().filter(|a| a.unlocked);
    let mut visible: Vec<&AchievementView> = list
        .iter()
        .filter(|a| !a.unlocked && !a.def.hidden)
        .collect();
    visible.sort_by(|a, b| fraction(b).total_cmp(&fraction(a)));
    let hidden = list.iter().filter(|a| !a.unlocked && a.def.hidden);
    match filter {
        AchFilter::All => unlocked.chain(visible).chain(hidden).collect(),
        AchFilter::Unlocked => unlocked.collect(),
        AchFilter::Locked => visible.into_iter().chain(hidden).collect(),
    }
}

/// The tile's glyph: the `need` when it has three digits or fewer, else the group's letter
/// (a star for Skill).
pub fn glyph(need: u32, group: AchGroup) -> String {
    let n = need.to_string();
    if n.len() <= 3 {
        return n;
    }
    match group {
        AchGroup::Learning => "L",
        AchGroup::Habit => "H",
        AchGroup::Skill => "\u{2605}",
        AchGroup::Growth => "G",
        AchGroup::Explorer => "E",
    }
    .to_string()
}

/// One achievement tile.
#[derive(Clone, Debug, PartialEq)]
pub struct AchTile {
    pub glyph: String,
    pub name: String,
    pub description: String,
    pub unlocked: bool,
    /// Progress towards the goal, for a locked countable achievement.
    pub fraction: Option<f32>,
}

impl AchTile {
    pub fn of(a: &AchievementView) -> Self {
        if a.def.hidden && !a.unlocked {
            return Self {
                glyph: "?".to_string(),
                name: "???".to_string(),
                description: "Hidden \u{b7} keep playing".to_string(),
                unlocked: false,
                fraction: None,
            };
        }
        let (description, fraction) = match (a.unlocked, a.progress) {
            (false, Some((d, g))) => (
                format!("{} \u{b7} {d} / {g}", a.def.description),
                Some(challenge_fraction(d, g)),
            ),
            _ => (a.def.description.to_string(), None),
        };
        Self {
            glyph: glyph(a.def.need, a.def.group),
            name: a.def.name.to_string(),
            description,
            unlocked: a.unlocked,
            fraction,
        }
    }
}

/// What the player has set on the page itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct PageState {
    /// Index into [`AchFilter::LABELS`].
    pub filter: usize,
    pub expanded: bool,
}

impl PageState {
    pub fn filter(&self) -> AchFilter {
        AchFilter::from_index(self.filter)
    }
}

/// Tiles in the achievements grid before "Show all": 3 x 3 wide, 2 x 3 in the rail layout.
pub fn ach_cap(rail: bool) -> usize {
    if rail { 6 } else { 9 }
}

/// Columns of the achievements grid.
pub fn ach_cols(rail: bool) -> usize {
    if rail { 2 } else { 3 }
}

/// How many of `len` tiles show.
pub fn ach_shown(len: usize, rail: bool, expanded: bool) -> usize {
    if expanded {
        len
    } else {
        len.min(ach_cap(rail))
    }
}

/// The expand link's label; `None` when everything already fits.
pub fn ach_toggle(len: usize, rail: bool, expanded: bool) -> Option<String> {
    if expanded {
        return Some("Show fewer".to_string());
    }
    (len > ach_cap(rail)).then(|| format!("Show all {len} \u{2192}"))
}

/// "{u} of {n}" next to the Achievements title.
pub fn ach_count_text(list: &[AchievementView]) -> String {
    format!(
        "{} of {}",
        list.iter().filter(|a| a.unlocked).count(),
        list.len()
    )
}

/// Recent runs shown: six wide, four in the rail layout.
pub fn run_cap(rail: bool) -> usize {
    if rail { 4 } else { 6 }
}

/// The empty Recent runs copy.
pub const NO_RUNS: &str = "Play a song to see it here.";

/// One row of Recent runs.
#[derive(Clone, Debug, PartialEq)]
pub struct RunRow {
    pub title: String,
    pub meta: String,
    pub stars: u8,
    /// "92%".
    pub accuracy: String,
    pub path: std::path::PathBuf,
}

pub fn run_rows(runs: &[RecentRun], now: i64) -> Vec<RunRow> {
    runs.iter()
        .map(|r| RunRow {
            title: r.title.clone(),
            meta: run_meta(r, now),
            stars: r.stars.min(5),
            accuracy: format!("{}%", (r.accuracy.clamp(0.0, 1.0) * 100.0).round() as u32),
            path: r.path.clone(),
        })
        .collect()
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
    pub achievements: Vec<AchievementView>,
    pub runs: Vec<RunRow>,
}

impl ProfileView {
    /// `weekday` is today's row (Monday = 0); `following` is `None` when community is off;
    /// `now` is the unix time the run ages are measured from.
    pub fn build(
        snap: &ProfileSnapshot,
        nickname: Option<&str>,
        following: Option<u32>,
        weekday: u8,
        runs: &[RecentRun],
        now: i64,
    ) -> Self {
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
            streak_line: streak_line(
                snap.streak.current,
                snap.streak.longest,
                snap.streak.freezes,
            ),
            challenges,
            totals: totals_tiles(&snap.totals),
            achievements: snap.achievements.clone(),
            runs: run_rows(runs, now),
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
        CalendarDay {
            day: i,
            active_secs: secs,
            counted,
        }
    }

    fn challenge(
        kind: ChallengeKind,
        target: u32,
        progress: u32,
        reward: u32,
        weekly: bool,
    ) -> Challenge {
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
            streak: StreakState {
                current: 12,
                longest: 21,
                freezes: 1,
                ..StreakState::default()
            },
            daily: vec![challenge(ChallengeKind::NoteStreak, 300, 216, 50, false)],
            weekly: Some(challenge(ChallengeKind::WeekPracticeDays, 5, 3, 150, true)),
            swap_available: true,
            achievements: achievements(),
            totals: Totals {
                minutes: 1286,
                notes_hit: 48_249,
                lessons: 34,
                songs: 27,
            },
            calendar: (0..84)
                .map(|i| day(i, if i % 3 == 0 { 0.0 } else { 900.0 }, i % 3 == 1))
                .collect(),
        }
    }

    /// The 31 definitions: the first 14 unlocked, the rest at assorted progress.
    pub fn achievements() -> Vec<AchievementView> {
        crate::progress::achievements::all_achievements()
            .iter()
            .enumerate()
            .map(|(i, def)| AchievementView {
                def,
                unlocked: i < 14,
                progress: def.goal.map(|g| (g * (i as u32 % 5) / 5, g)),
            })
            .collect()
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
            achievements: crate::progress::achievements::all_achievements()
                .iter()
                .map(|def| AchievementView {
                    def,
                    unlocked: false,
                    progress: def.goal.map(|g| (0, g)),
                })
                .collect(),
            totals: Totals::default(),
            calendar: (0..84).map(|i| day(i, 0.0, false)).collect(),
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
        let days = vec![
            day(0, 0.0, false),
            day(1, 60.0, false),
            day(2, 900.0, true),
            day(3, 0.0, true),
        ];
        let tones: Vec<CellTone> = calendar_cells(&days, 6).iter().map(|c| c.2).collect();
        assert_eq!(
            tones,
            [
                CellTone::None,
                CellTone::Some,
                CellTone::Counted,
                CellTone::Today
            ]
        );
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
        assert_eq!(
            following_pill(Some(6)).as_deref(),
            Some("Following 6 \u{2192}")
        );
    }

    #[test]
    fn the_view_has_the_mockup_s_copy() {
        let v = ProfileView::build(&snapshot(), Some("MeloMouse"), Some(6), 2, &[], 0);
        assert_eq!(v.name, "MeloMouse");
        assert_eq!(v.xp_text, "340 / 400 XP \u{b7} 2,940 in total");
        assert!((v.xp_fraction - 0.85).abs() < 1e-6);
        assert_eq!(
            v.streak_line,
            "12 current \u{b7} 21 longest \u{b7} 1/2 freezes"
        );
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
        let v = ProfileView::build(&empty_snapshot(), None, None, 0, &[], 0);
        assert_eq!(v.name, "You");
        assert_eq!(v.initials, "ME");
        assert!(v.streak_pill.is_none() && v.following_pill.is_none());
        assert!(v.challenges.is_empty());
        assert!(v.cells.len() >= 78, "empty cells, not no cells");
        assert_eq!(
            v.achievements.len(),
            crate::progress::achievements::all_achievements().len()
        );
        assert!(v.achievements.iter().all(|a| !a.unlocked));
        assert_eq!(v.xp_fraction, 0.0);
    }

    #[test]
    fn a_done_challenge_cannot_be_swapped_and_the_fraction_is_safe() {
        let mut snap = snapshot();
        snap.daily[0].progress = 300;
        snap.daily[0].done = true;
        let v = ProfileView::build(&snap, None, None, 0, &[], 0);
        assert!(v.challenges[0].done && v.challenges[0].swap.is_none());
        assert_eq!(challenge_fraction(5, 0), 0.0);
        assert_eq!(challenge_fraction(9, 3), 1.0);
    }

    fn ach(id: &str, unlocked: bool, progress: Option<(u32, u32)>) -> AchievementView {
        let def = crate::progress::achievements::all_achievements()
            .iter()
            .find(|a| a.id == id)
            .unwrap();
        AchievementView {
            def,
            unlocked,
            progress,
        }
    }

    fn ids(list: &[&AchievementView]) -> Vec<&'static str> {
        list.iter().map(|a| a.def.id).collect()
    }

    #[test]
    fn achievements_order_unlocked_then_locked_by_fraction_then_hidden() {
        let hidden = crate::progress::achievements::all_achievements()
            .iter()
            .find(|a| a.hidden)
            .unwrap()
            .id;
        let list = vec![
            ach("songs_10", false, Some((2, 10))),
            ach(hidden, false, None),
            ach("first_lesson", true, None),
            ach("songs_50", false, Some((40, 50))),
            ach("level_5", true, None),
        ];
        assert_eq!(
            ids(&ordered_achievements(&list, AchFilter::All)),
            ["first_lesson", "level_5", "songs_50", "songs_10", hidden]
        );
        assert_eq!(
            ids(&ordered_achievements(&list, AchFilter::Unlocked)),
            ["first_lesson", "level_5"]
        );
        assert_eq!(
            ids(&ordered_achievements(&list, AchFilter::Locked)),
            ["songs_50", "songs_10", hidden]
        );
        assert!(ordered_achievements(&[], AchFilter::All).is_empty());
    }

    #[test]
    fn the_glyph_is_the_need_or_the_group_letter() {
        assert_eq!(glyph(7, AchGroup::Habit), "7");
        assert_eq!(glyph(100, AchGroup::Skill), "100");
        assert_eq!(glyph(999, AchGroup::Skill), "999");
        assert_eq!(glyph(1000, AchGroup::Skill), "\u{2605}");
        assert_eq!(glyph(1000, AchGroup::Habit), "H");
        assert_eq!(glyph(5000, AchGroup::Learning), "L");
        assert_eq!(glyph(5000, AchGroup::Growth), "G");
        assert_eq!(glyph(5000, AchGroup::Explorer), "E");
    }

    #[test]
    fn tiles_show_progress_and_hide_secrets() {
        let hidden = crate::progress::achievements::all_achievements()
            .iter()
            .find(|a| a.hidden)
            .unwrap()
            .id;
        let t = AchTile::of(&ach(hidden, false, None));
        assert_eq!(
            (t.name.as_str(), t.description.as_str(), t.glyph.as_str()),
            ("???", "Hidden \u{b7} keep playing", "?")
        );
        assert_eq!(t.fraction, None);
        // A hidden achievement shows itself once unlocked.
        assert_ne!(AchTile::of(&ach(hidden, true, None)).name, "???");
        let t = AchTile::of(&ach("songs_10", false, Some((7, 10))));
        assert!(
            t.description.ends_with(" \u{b7} 7 / 10"),
            "{}",
            t.description
        );
        assert_eq!(t.fraction, Some(0.7));
        let t = AchTile::of(&ach("songs_10", true, Some((10, 10))));
        assert_eq!(t.fraction, None);
        assert!(!t.description.contains('/'));
    }

    #[test]
    fn show_all_toggles_the_grid() {
        assert_eq!((ach_cap(false), ach_cols(false)), (9, 3));
        assert_eq!((ach_cap(true), ach_cols(true)), (6, 2));
        assert_eq!(ach_shown(31, false, false), 9);
        assert_eq!(ach_shown(31, true, false), 6);
        assert_eq!(ach_shown(31, false, true), 31);
        assert_eq!(ach_shown(4, false, false), 4);
        assert_eq!(
            ach_toggle(31, false, false).as_deref(),
            Some("Show all 31 \u{2192}")
        );
        assert_eq!(ach_toggle(31, false, true).as_deref(), Some("Show fewer"));
        assert_eq!(ach_toggle(9, false, false), None);
        assert_eq!(
            ach_toggle(9, true, false).as_deref(),
            Some("Show all 9 \u{2192}")
        );
        assert_eq!(
            ach_count_text(&achievements()),
            format!("14 of {}", achievements().len())
        );
        assert_eq!(
            PageState {
                filter: 2,
                expanded: false
            }
            .filter(),
            AchFilter::Locked
        );
    }

    #[test]
    fn recent_runs_format_and_empty() {
        let run = |title: &str, accuracy: f32, stars: u8, mode: Option<&str>| RecentRun {
            title: title.to_string(),
            path: format!("/music/{title}.mid").into(),
            started_at: 1000 - 120,
            mode: mode.map(str::to_string),
            hands: None,
            speed_pct: None,
            accuracy,
            stars,
        };
        let rows = run_rows(
            &[
                run("Fur Elise", 0.924, 4, Some("play")),
                run("Canon in D", 0.0, 0, None),
            ],
            1000,
        );
        assert_eq!(rows[0].meta, "Play \u{b7} 2 min ago");
        assert_eq!((rows[0].accuracy.as_str(), rows[0].stars), ("92%", 4));
        assert_eq!(rows[1].meta, "2 min ago");
        assert_eq!(rows[1].accuracy, "0%");
        assert_eq!((run_cap(false), run_cap(true)), (6, 4));
        let v = ProfileView::build(&empty_snapshot(), None, None, 0, &[], 0);
        assert!(v.runs.is_empty());
        assert_eq!(NO_RUNS, "Play a song to see it here.");
    }
}
