//! Pure view state for the Community page: what each row, state and profile reads.

use super::list::{ListState, RowStatus};
use super::players::UNKNOWN_SONG;
use crate::scoring::run_summary::group_thousands;
use community_proto::api::{Account, FeedItem, PlayerProfile};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    Songs,
    Courses,
    ForKids,
    Plugins,
    Players,
    /// Last tab.
    Space,
}

impl Tab {
    pub fn label(self) -> &'static str {
        match self {
            Tab::Songs => "Songs",
            Tab::Courses => "Courses",
            Tab::ForKids => "For kids",
            Tab::Plugins => "Light plug-ins",
            Tab::Players => "Players",
            Tab::Space => "My space",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    Download,
    Downloaded,
    Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemRowView {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub uploader: String,
    pub tags: Vec<String>,
    pub difficulty: u8,
    pub downloads: String,
    pub action: RowAction,
}

/// Tags shown on a row.
const MAX_TAGS: usize = 2;

fn downloads_label(n: u64) -> String {
    format!(
        "{} {}",
        group_thousands(n),
        if n == 1 { "download" } else { "downloads" }
    )
}

pub fn item_rows(list: &ListState) -> Vec<ItemRowView> {
    list.items
        .iter()
        .map(|item| ItemRowView {
            id: item.id.clone(),
            title: item.title.clone(),
            subtitle: item.subtitle.clone(),
            uploader: item.uploader.clone(),
            tags: item
                .tags
                .iter()
                .map(|t| t.trim())
                .filter(|t| !t.is_empty())
                .take(MAX_TAGS)
                .map(str::to_string)
                .collect(),
            difficulty: item.difficulty.clamp(1, 5),
            downloads: downloads_label(item.downloads),
            action: match list.row_status(item) {
                RowStatus::Download => RowAction::Download,
                RowStatus::Downloaded => RowAction::Downloaded,
                RowStatus::Update => RowAction::Update,
            },
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ListBody {
    Unavailable,
    Loading,
    Offline,
    Empty,
    Rows { banner: Option<String> },
}

/// What the list area shows. Offline replaces the list only when there is nothing to show;
/// any other error, or one with rows already loaded, is a banner above the rows.
pub fn list_body(
    server: bool,
    loaded: bool,
    items: usize,
    error: Option<&(String, bool)>,
) -> ListBody {
    if !server {
        return ListBody::Unavailable;
    }
    match error {
        Some((_, true)) if items == 0 => ListBody::Offline,
        Some((msg, _)) => ListBody::Rows {
            banner: Some(msg.clone()),
        },
        None if items > 0 => ListBody::Rows { banner: None },
        None if !loaded => ListBody::Loading,
        None => ListBody::Empty,
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FeedRowView {
    pub nickname: String,
    pub line: String,
    pub meta: String,
}

pub fn feed_rows(items: &[FeedItem], now: i64) -> Vec<FeedRowView> {
    items
        .iter()
        .map(|f| FeedRowView {
            nickname: f.nickname.clone(),
            line: format!(
                "{} scored {} on {}",
                f.nickname,
                group_thousands(f.score),
                f.song_title.as_deref().unwrap_or(UNKNOWN_SONG)
            ),
            meta: format!(
                "Rank #{} at the time \u{b7} {}",
                f.rank_at_time,
                relative_time(f.played_at, now)
            ),
        })
        .collect()
}

/// "just now", "5 min ago", "2 h ago", "yesterday", "3 days ago", then "Dec 3, 2026" (UTC).
pub fn relative_time(then: i64, now: i64) -> String {
    let secs = now.saturating_sub(then).max(0);
    match secs {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86_399 => format!("{} h ago", secs / 3600),
        86_400..=172_799 => "yesterday".to_string(),
        172_800..=604_799 => format!("{} days ago", secs / 86_400),
        _ => match chrono::DateTime::from_timestamp(then, 0) {
            Some(d) => d.format("%b %-d, %Y").to_string(),
            None => "a long time ago".to_string(),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BestRowView {
    pub rank: String,
    pub title: Option<String>,
    pub score: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileView {
    pub nickname: String,
    pub level: String,
    pub streak: String,
    pub followers: String,
    pub following: String,
    pub followed: bool,
    pub best: Vec<BestRowView>,
}

/// "6 players", "1 player".
pub fn players_count(n: usize) -> String {
    format!("{n} {}", if n == 1 { "player" } else { "players" })
}

/// The search query as the card shows it, in curly quotes; `None` when there is none.
pub fn quoted_query(query: &str) -> Option<String> {
    let q = query.trim();
    (!q.is_empty()).then(|| format!("\u{201c}{q}\u{201d}"))
}

/// Best songs the profile lists.
const MAX_BEST: usize = 12;

fn days(n: u32) -> String {
    format!("{n} {}", if n == 1 { "day" } else { "days" })
}

pub fn profile_view(p: &PlayerProfile) -> ProfileView {
    ProfileView {
        nickname: p.nickname.clone(),
        level: format!("Level {}", p.level),
        streak: format!(
            "Streak: {} \u{b7} best {}",
            days(p.current_streak),
            days(p.best_streak)
        ),
        followers: group_thousands(p.followers.into()),
        following: group_thousands(p.following.into()),
        followed: p.followed,
        best: p
            .best
            .iter()
            .take(MAX_BEST)
            .map(|b| BestRowView {
                rank: format!("#{}", b.rank),
                title: b.song_title.clone(),
                score: group_thousands(b.score),
            })
            .collect(),
    }
}

/// The header pill: the nickname when signed in, else "Sign in".
pub fn header_pill(account: Option<&Account>) -> (String, bool) {
    match account {
        Some(a) => (a.nickname.clone(), true),
        None => ("Sign in".to_string(), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::{BestSong, ItemKind, ItemSummary};

    const NOW: i64 = 1_800_000_000;

    fn item(id: &str, tags: &[&str], difficulty: u8, downloads: u64, version: u32) -> ItemSummary {
        ItemSummary {
            kind: ItemKind::Song,
            id: id.into(),
            title: "Clair de Lune".into(),
            subtitle: "Debussy".into(),
            difficulty,
            tags: tags.iter().map(|t| t.to_string()).collect(),
            uploader: "velvetkeys".into(),
            downloads,
            uploaded_at: 0,
            version,
        }
    }

    fn list_with(items: Vec<ItemSummary>) -> ListState {
        let mut l = ListState::new();
        l.items = items;
        l.loaded = true;
        l
    }

    #[test]
    fn tab_labels() {
        assert_eq!(Tab::Songs.label(), "Songs");
        assert_eq!(Tab::Courses.label(), "Courses");
        assert_eq!(Tab::ForKids.label(), "For kids");
        assert_eq!(Tab::Plugins.label(), "Light plug-ins");
        assert_eq!(Tab::Players.label(), "Players");
        assert_eq!(Tab::Space.label(), "My space");
    }

    #[test]
    fn tags_are_trimmed_dropped_when_empty_and_capped_at_two() {
        let l = list_with(vec![item(
            "a",
            &[" romantic ", "", "  ", "piano", "slow"],
            3,
            5,
            1,
        )]);
        assert_eq!(item_rows(&l)[0].tags, vec!["romantic", "piano"]);
    }

    #[test]
    fn download_labels_use_thousands_separators_and_singular() {
        let l = list_with(vec![
            item("a", &[], 3, 1, 1),
            item("b", &[], 3, 964, 1),
            item("c", &[], 3, 2418, 1),
            item("d", &[], 3, 0, 1),
        ]);
        let d: Vec<_> = item_rows(&l).into_iter().map(|r| r.downloads).collect();
        assert_eq!(
            d,
            [
                "1 download",
                "964 downloads",
                "2,418 downloads",
                "0 downloads"
            ]
        );
    }

    #[test]
    fn difficulty_is_clamped_to_one_to_five() {
        let l = list_with(vec![
            item("a", &[], 0, 1, 1),
            item("b", &[], 3, 1, 1),
            item("c", &[], 9, 1, 1),
        ]);
        let d: Vec<_> = item_rows(&l).into_iter().map(|r| r.difficulty).collect();
        assert_eq!(d, [1, 3, 5]);
    }

    #[test]
    fn row_action_follows_the_downloaded_version() {
        let mut l = list_with(vec![
            item("a", &[], 3, 1, 2),
            item("b", &[], 3, 1, 1),
            item("c", &[], 3, 1, 1),
        ]);
        l.mark_downloaded("a", 1);
        l.mark_downloaded("b", 1);
        let r = item_rows(&l);
        assert_eq!(r[0].action, RowAction::Update);
        assert_eq!(r[1].action, RowAction::Downloaded);
        assert_eq!(r[2].action, RowAction::Download);
        assert_eq!(
            (
                r[0].title.as_str(),
                r[0].subtitle.as_str(),
                r[0].uploader.as_str()
            ),
            ("Clair de Lune", "Debussy", "velvetkeys")
        );
    }

    #[test]
    fn list_body_branches() {
        let unreachable = ("Can't reach the server".to_string(), true);
        let other = ("Something went wrong: x".to_string(), false);
        assert_eq!(list_body(false, true, 5, None), ListBody::Unavailable);
        assert_eq!(
            list_body(false, false, 0, Some(&unreachable)),
            ListBody::Unavailable
        );
        assert_eq!(list_body(true, false, 0, None), ListBody::Loading);
        assert_eq!(list_body(true, true, 0, None), ListBody::Empty);
        assert_eq!(
            list_body(true, true, 3, None),
            ListBody::Rows { banner: None }
        );
        assert_eq!(
            list_body(true, false, 0, Some(&unreachable)),
            ListBody::Offline
        );
        assert_eq!(
            list_body(true, true, 0, Some(&unreachable)),
            ListBody::Offline
        );
        assert_eq!(
            list_body(true, true, 3, Some(&unreachable)),
            ListBody::Rows {
                banner: Some("Can't reach the server".into())
            }
        );
        assert_eq!(
            list_body(true, true, 3, Some(&other)),
            ListBody::Rows {
                banner: Some("Something went wrong: x".into())
            }
        );
        // A non-retry error with no rows is an inline banner, not the offline state.
        assert_eq!(
            list_body(true, true, 0, Some(&other)),
            ListBody::Rows {
                banner: Some("Something went wrong: x".into())
            }
        );
    }

    #[test]
    fn relative_time_boundaries() {
        let r = |ago: i64| relative_time(NOW - ago, NOW);
        assert_eq!(r(0), "just now");
        assert_eq!(r(59), "just now");
        assert_eq!(r(60), "1 min ago");
        assert_eq!(r(59 * 60 + 59), "59 min ago");
        assert_eq!(r(3600), "1 h ago");
        assert_eq!(r(23 * 3600 + 3599), "23 h ago");
        assert_eq!(r(86_400), "yesterday");
        assert_eq!(r(2 * 86_400 - 1), "yesterday");
        assert_eq!(r(2 * 86_400), "2 days ago");
        assert_eq!(r(6 * 86_400 + 86_399), "6 days ago");
        assert_eq!(
            relative_time(NOW + 500, NOW),
            "just now",
            "a clock ahead of ours is not negative"
        );
        assert_eq!(r(7 * 86_400), "Jan 8, 2027");
    }

    #[test]
    fn feed_lines_and_meta() {
        let items = [
            FeedItem {
                nickname: "velvetkeys".into(),
                song_id: "s1".into(),
                song_title: Some("Clair de Lune".into()),
                score: 96_420,
                rank_at_time: 1,
                played_at: NOW - 2 * 3600,
            },
            FeedItem {
                nickname: "noteowl".into(),
                song_id: "s2".into(),
                song_title: None,
                score: 880,
                rank_at_time: 4,
                played_at: NOW - 86_400,
            },
        ];
        let rows = feed_rows(&items, NOW);
        assert_eq!(rows[0].nickname, "velvetkeys");
        assert_eq!(rows[0].line, "velvetkeys scored 96,420 on Clair de Lune");
        assert_eq!(rows[0].meta, "Rank #1 at the time \u{b7} 2 h ago");
        assert_eq!(
            rows[1].line,
            "noteowl scored 880 on A song not on Community"
        );
        assert_eq!(rows[1].meta, "Rank #4 at the time \u{b7} yesterday");
    }

    fn profile(streak: u32, best_streak: u32, best: Vec<BestSong>) -> PlayerProfile {
        PlayerProfile {
            nickname: "noteowl".into(),
            level: 7,
            current_streak: streak,
            best_streak,
            followers: 12,
            following: 3,
            best,
            followed: true,
        }
    }

    fn best(n: usize) -> Vec<BestSong> {
        (0..n)
            .map(|i| BestSong {
                song_id: format!("s{i}"),
                song_title: Some(format!("Song {i}")),
                score: 1000 * (i as u64 + 1),
                rank: i as u32 + 1,
            })
            .collect()
    }

    #[test]
    fn profile_texts_and_singular_streak() {
        let v = profile_view(&profile(1, 1, best(2)));
        assert_eq!(v.nickname, "noteowl");
        assert_eq!(v.level, "Level 7");
        assert_eq!(v.streak, "Streak: 1 day \u{b7} best 1 day");
        assert_eq!(
            (v.followers.as_str(), v.following.as_str(), v.followed),
            ("12", "3", true)
        );
        assert_eq!(
            v.best[0],
            BestRowView {
                rank: "#1".into(),
                title: Some("Song 0".into()),
                score: "1,000".into()
            }
        );
        let v = profile_view(&profile(0, 5, vec![]));
        assert_eq!(v.streak, "Streak: 0 days \u{b7} best 5 days");
    }

    #[test]
    fn profile_best_is_capped_at_twelve_in_server_order() {
        let v = profile_view(&profile(2, 4, best(20)));
        assert_eq!(v.best.len(), 12);
        assert_eq!(v.best[11].rank, "#12");
    }

    #[test]
    fn unknown_song_has_no_title() {
        let mut b = best(1);
        b[0].song_title = None;
        assert_eq!(profile_view(&profile(1, 1, b)).best[0].title, None);
    }

    #[test]
    fn players_count_and_query_labels() {
        assert_eq!(players_count(6), "6 players");
        assert_eq!(players_count(1), "1 player");
        assert_eq!(players_count(0), "0 players");
        assert_eq!(
            quoted_query(" pedal ").as_deref(),
            Some("\u{201c}pedal\u{201d}")
        );
        assert_eq!(quoted_query("  "), None);
    }

    #[test]
    fn header_pill_reads_the_nickname_or_sign_in() {
        let a = Account {
            nickname: "noteowl".into(),
            public_key: "k".into(),
        };
        assert_eq!(header_pill(Some(&a)), ("noteowl".to_string(), true));
        assert_eq!(header_pill(None), ("Sign in".to_string(), false));
    }
}
