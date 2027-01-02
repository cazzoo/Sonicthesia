//! The Library's pure data: grid geometry, count line, search debounce and card contents.
//!
//! Nothing here touches the database, the file system or the kit, so it is all unit-tested.

use std::collections::HashSet;
use std::ops::Range;
use std::path::Path;

use super::query::{
    LibraryQuery, LibrarySort, Source, SourceDirs, apply_source, source_counts, source_of,
};
use crate::song_library::{DifficultyBand, SongEntry};
use crate::ui::kit::display::ChipTone;

// ---------------------------------------------------------------- grid geometry

/// The narrowest a card gets before another column is dropped.
pub const CARD_MIN_W: f32 = 260.0;
pub const GAP_X: f32 = 24.0;
pub const GAP_Y: f32 = 28.0;
const MIN_COLS: usize = 2;
const MAX_COLS: usize = 8;

/// Columns for a grid `w` px wide: `clamp(floor((w + 24) / (260 + 24)), 2, 8)`.
pub fn grid_columns(w: f32) -> usize {
    let cols = ((w + GAP_X) / (CARD_MIN_W + GAP_X)).floor().max(0.0) as usize;
    cols.clamp(MIN_COLS, MAX_COLS)
}

/// Where the cards go in a grid `w` px wide, for `n` cards of height `card_h`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridLayout {
    pub cols: usize,
    pub card_w: f32,
    pub card_h: f32,
    pub rows: usize,
    /// Space above the first row, so a lifted card is not clipped.
    pub top: f32,
    pub content_h: f32,
}

/// Space below the last row.
const BOTTOM_PAD: f32 = 24.0;
const TOP_PAD: f32 = 4.0;

impl GridLayout {
    /// `card_h` maps a card width to its height.
    pub fn new(w: f32, n: usize, card_h: impl Fn(f32) -> f32) -> Self {
        let cols = grid_columns(w);
        let card_w = ((w - GAP_X * (cols - 1) as f32) / cols as f32).max(0.0);
        let card_h = card_h(card_w);
        let rows = n.div_ceil(cols);
        let content_h = if rows == 0 {
            0.0
        } else {
            TOP_PAD + rows as f32 * card_h + (rows - 1) as f32 * GAP_Y + BOTTOM_PAD
        };
        Self {
            cols,
            card_w,
            card_h,
            rows,
            top: TOP_PAD,
            content_h,
        }
    }

    /// The layout in a viewport `view_w` x `view_h`: the scrollbar gutter takes `gutter` px
    /// from the width when the content needs to scroll.
    pub fn fit(
        view_w: f32,
        view_h: f32,
        gutter: f32,
        n: usize,
        card_h: impl Fn(f32) -> f32 + Copy,
    ) -> Self {
        let full = Self::new(view_w, n, card_h);
        if full.content_h > view_h {
            Self::new((view_w - gutter).max(0.0), n, card_h)
        } else {
            full
        }
    }

    /// Top-left of card `i`, relative to the content origin.
    pub fn card_origin(&self, i: usize) -> (f32, f32) {
        let (row, col) = (i / self.cols, i % self.cols);
        (
            col as f32 * (self.card_w + GAP_X),
            self.top + row as f32 * (self.card_h + GAP_Y),
        )
    }

    /// The rows that touch the viewport when scrolled by `offset`, plus `overscan` rows on
    /// each side.
    pub fn visible_rows(&self, offset: f32, view_h: f32, overscan: usize) -> Range<usize> {
        if self.rows == 0 {
            return 0..0;
        }
        let pitch = self.card_h + GAP_Y;
        let first = ((offset - self.top) / pitch).floor().max(0.0) as usize;
        let last = (((offset + view_h - self.top) / pitch).ceil().max(0.0) as usize).min(self.rows);
        first.saturating_sub(overscan).min(self.rows)..(last + overscan).min(self.rows)
    }

    /// The card indices of `rows`, cut off at `n` cards.
    pub fn cards_in(&self, rows: Range<usize>, n: usize) -> Range<usize> {
        (rows.start * self.cols).min(n)..(rows.end * self.cols).min(n)
    }
}

// ---------------------------------------------------------------- the catalog and count line

/// What the whole library holds, for the source counts and the count line.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Catalog {
    /// Songs per source, in `Source::ALL` order (All, My folders, Downloads, Recordings).
    pub songs: [usize; 4],
    /// Distinct folders per source, in the same order.
    pub folders: [usize; 4],
}

fn slot(src: Source) -> usize {
    Source::ALL.iter().position(|s| *s == src).unwrap_or(0)
}

impl Catalog {
    /// Without `dirs` (no config directory) every song is in My folders.
    pub fn from_entries(entries: &[SongEntry], dirs: Option<&SourceDirs>) -> Self {
        let mut songs = match dirs {
            Some(d) => source_counts(entries, d),
            None => [entries.len(), entries.len(), 0, 0],
        };
        songs[0] = entries.len();
        let mut sets: [HashSet<&Path>; 4] = Default::default();
        for e in entries {
            let Some(parent) = e.file_path.parent() else {
                continue;
            };
            sets[0].insert(parent);
            let src = dirs.map_or(Source::MyFolders, |d| {
                source_of(&e.file_path, &d.community, &d.recordings)
            });
            sets[slot(src)].insert(parent);
        }
        Self {
            songs,
            folders: [sets[0].len(), sets[1].len(), sets[2].len(), sets[3].len()],
        }
    }
}

/// Keep the entries from `src`. Without `dirs` everything counts as My folders.
pub fn filter_source(
    entries: Vec<SongEntry>,
    src: Source,
    dirs: Option<&SourceDirs>,
) -> Vec<SongEntry> {
    match dirs {
        Some(d) => apply_source(entries, src, d),
        None if matches!(src, Source::All | Source::MyFolders) => entries,
        None => Vec::new(),
    }
}

fn plural(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 { one } else { many }
}

/// True when the search or a filter (not the source) narrows the list.
fn narrowed(q: &LibraryQuery) -> bool {
    !q.search.trim().is_empty()
        || !q.bands.is_empty()
        || q.length.is_some()
        || q.played != crate::song_library::Played::Any
}

/// The line under the title: "243 songs in 3 folders" ("212 songs in My folders" for a source),
/// or, when narrowed, "12 of 243 songs match “bach” in My folders". `shown` is the number of songs listed; the totals count the chosen source.
pub fn count_line(catalog: &Catalog, q: &LibraryQuery, shown: usize) -> String {
    let slot = slot(q.source);
    let (total, folders) = (catalog.songs[slot], catalog.folders[slot]);
    if !narrowed(q) {
        if q.source != Source::All {
            return format!(
                "{total} {} in {}",
                plural(total, "song", "songs"),
                q.source.label()
            );
        }
        if !platform::caps().folders {
            return format!("{total} {}", plural(total, "song", "songs"));
        }
        return format!(
            "{total} {} in {folders} {}",
            plural(total, "song", "songs"),
            plural(folders, "folder", "folders")
        );
    }
    let search = q.search.trim();
    let within = if q.source == Source::All {
        String::new()
    } else {
        format!(" in {}", q.source.label())
    };
    if search.is_empty() {
        format!("{shown} of {total} songs{within}")
    } else {
        format!("{shown} of {total} songs match \u{201C}{search}\u{201D}{within}")
    }
}

/// The source segment labels with their counts: "All 243".
pub fn source_labels(catalog: &Catalog) -> [String; 4] {
    let mut out: [String; 4] = Default::default();
    for (i, src) in Source::ALL.iter().enumerate() {
        out[i] = format!("{} {}", src.label(), catalog.songs[i]);
    }
    out
}

// ---------------------------------------------------------------- filter bar compaction

/// How compact the filter bar is: each level is narrower than the one before.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Menus read "Difficulty Any" or list their values.
    L0,
    /// Menus show only their label, or "Label \u{b7} n" when active.
    L1,
    /// L1, and the source tabs drop their counts.
    L2,
    /// L2, and "Clear filters" and Sort become icon buttons.
    L3,
}

impl Level {
    pub const ALL: [Level; 4] = [Self::L0, Self::L1, Self::L2, Self::L3];
}

/// The first level whose bar (`widths_at`, gaps included) fits in `available`; the last
/// level when none does.
pub fn filter_bar_level(widths_at: impl Fn(Level) -> f32, available: f32) -> Level {
    Level::ALL
        .into_iter()
        .find(|l| widths_at(*l) <= available)
        .unwrap_or(Level::L3)
}

// ---------------------------------------------------------------- search debounce

/// How long the search waits after the last keystroke.
pub const SEARCH_DEBOUNCE_SECS: f32 = 0.15;

/// Fires once, `SEARCH_DEBOUNCE_SECS` after the last `touch`.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Debounce {
    since: Option<f32>,
}

impl Debounce {
    /// The input changed: restart the wait.
    pub fn touch(&mut self) {
        self.since = Some(0.0);
    }

    /// Advance by `dt` seconds; true on the tick the wait ends.
    pub fn tick(&mut self, dt: f32) -> bool {
        let Some(since) = self.since else {
            return false;
        };
        let since = since + dt.max(0.0);
        if since >= SEARCH_DEBOUNCE_SECS {
            self.since = None;
            true
        } else {
            self.since = Some(since);
            false
        }
    }

    #[cfg(test)]
    pub fn pending(&self) -> bool {
        self.since.is_some()
    }
}

// ---------------------------------------------------------------- card contents

/// What one song card shows.
#[derive(Clone, Debug, PartialEq)]
pub struct CardData {
    pub title: String,
    /// The composer, or the name of the folder the file is in.
    pub subtitle: Option<String>,
    pub difficulty: &'static str,
    pub tone: ChipTone,
    pub length: String,
    /// "91%": the best score, when the song has been played.
    pub score: Option<String>,
    /// Never played: the cover wears a "New" badge.
    pub is_new: bool,
}

pub fn difficulty_tone(difficulty: u8) -> ChipTone {
    match DifficultyBand::of(difficulty) {
        Some(DifficultyBand::Easy) => ChipTone::Success,
        Some(DifficultyBand::Medium) => ChipTone::Accent,
        Some(DifficultyBand::Hard) => ChipTone::Danger,
        None => ChipTone::Neutral,
    }
}

/// "m:ss".
pub fn format_length(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

pub fn card_data(e: &SongEntry) -> CardData {
    let composer = e
        .composer
        .as_deref()
        .map(str::trim)
        .filter(|c| !c.is_empty());
    let subtitle = composer.map(str::to_string).or_else(|| {
        e.file_path
            .parent()
            // The folder a browser keeps added songs in tells the player nothing.
            .filter(|_| !crate::added_songs::is_added(&e.file_path))
            .and_then(Path::file_name)
            .map(|n| n.to_string_lossy().into_owned())
    });
    let score = e
        .best_score
        .filter(|s| *s > 0.0)
        .map(|s| format!("{}%", s.round().min(100.0) as u32));
    CardData {
        title: e.name.clone(),
        subtitle,
        difficulty: crate::song_library::models::difficulty_label(e.difficulty),
        tone: difficulty_tone(e.difficulty),
        length: format_length(e.duration_secs),
        is_new: e.play_count == 0 && e.best_score.is_none(),
        score,
    }
}

// ---------------------------------------------------------------- page state

/// What the page shows under the filter bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryState {
    /// A scan is running: the progress card, then the songs found so far.
    Scanning,
    /// The library holds no songs at all.
    NoFolders,
    /// Songs exist but none match the search and filters.
    NoResults,
    Songs,
}

/// Chosen in this order: scanning, empty library, no results, then the songs. `total` is the
/// whole library, `shown` the songs the query lists. An empty library whose folders hold no
/// MIDI files looks the same as one with no folders: both are fixed by adding a folder.
pub fn library_state(scanning: bool, total: usize, shown: usize) -> LibraryState {
    if scanning {
        LibraryState::Scanning
    } else if total == 0 {
        LibraryState::NoFolders
    } else if shown == 0 {
        LibraryState::NoResults
    } else {
        LibraryState::Songs
    }
}

/// The no-results line. `without` is how many songs match the search alone.
pub fn no_results_body(search: &str, without: usize) -> String {
    let search = search.trim();
    if search.is_empty() {
        return "Nothing matches these filters.".to_string();
    }
    let mut line = format!("Nothing for \u{201C}{search}\u{201D} with these filters.");
    if without > 0 {
        line.push_str(&format!(
            " {without} {} without them.",
            plural(without, "song matches", "songs match")
        ));
    }
    line
}

/// How many skeleton cards follow the songs found so far: enough to fill the first row.
pub fn skeleton_count(found: usize, columns: usize) -> usize {
    columns.saturating_sub(found)
}

// ---------------------------------------------------------------- list view

pub const LIST_ROW_H: f32 = 72.0;
pub const LIST_HEAD_H: f32 = 52.0;
pub const LIST_THUMB: f32 = 56.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    Title,
    Difficulty,
    Length,
    Best,
    LastPlayed,
    Plays,
}

impl Column {
    pub const ALL: [Column; 6] = [
        Self::Title,
        Self::Difficulty,
        Self::Length,
        Self::Best,
        Self::LastPlayed,
        Self::Plays,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Title => "Title",
            Self::Difficulty => "Difficulty",
            Self::Length => "Length",
            Self::Best => "Best",
            Self::LastPlayed => "Last played",
            Self::Plays => "Plays",
        }
    }

    /// The sort a click on the header sets.
    pub fn sort(self) -> LibrarySort {
        match self {
            Self::Title => LibrarySort::Title,
            Self::Difficulty => LibrarySort::Difficulty,
            Self::Length => LibrarySort::Length,
            Self::Best => LibrarySort::BestScore,
            Self::LastPlayed => LibrarySort::LastPlayed,
            Self::Plays => LibrarySort::MostPlayed,
        }
    }

    /// The column that carries the arrow; "Recently added" has none.
    pub fn of_sort(sort: LibrarySort) -> Option<Column> {
        Self::ALL.into_iter().find(|c| c.sort() == sort)
    }
}

/// The x offsets and widths of the list's columns, from the left edge of the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ListCols {
    pub thumb_x: f32,
    pub title_x: f32,
    pub title_w: f32,
    pub diff_x: f32,
    pub len_x: f32,
    pub best_x: f32,
    pub last_x: f32,
    pub plays_x: f32,
    pub play_x: f32,
    /// The Length and Last played columns, padding included.
    pub len_w: f32,
    pub last_w: f32,
}

pub const COL_PAD: f32 = 16.0;
pub const COL_DIFF_W: f32 = 120.0;
pub const COL_LEN_W: f32 = 90.0;
pub const COL_BEST_W: f32 = 172.0;
/// Star size in the Best column, and the gap between the score text and the stars.
pub const BEST_STAR: f32 = 12.0;
pub const BEST_STAR_GAP: f32 = 10.0;
pub const COL_LAST_W: f32 = 140.0;
pub const COL_PLAYS_W: f32 = 80.0;
pub const PLAY_BTN: f32 = 44.0;

/// The title column takes what the fixed columns leave.
#[cfg(test)]
pub fn list_cols(w: f32) -> ListCols {
    list_cols_fit(w, COL_LEN_W, COL_LAST_W)
}

/// `list_cols` with the Length and Last played columns `len_w` and `last_w` wide (at least their
/// usual width); the title column gives up the room.
pub fn list_cols_fit(w: f32, len_w: f32, last_w: f32) -> ListCols {
    let (len_w, last_w) = (len_w.max(COL_LEN_W), last_w.max(COL_LAST_W));
    let title_x = COL_PAD + LIST_THUMB + COL_PAD;
    let play_x = w - COL_PAD - PLAY_BTN;
    let plays_x = play_x - 8.0 - COL_PLAYS_W;
    let last_x = plays_x - last_w;
    let best_x = last_x - COL_BEST_W;
    let len_x = best_x - len_w;
    let diff_x = len_x - COL_DIFF_W;
    ListCols {
        thumb_x: COL_PAD,
        title_x,
        title_w: (diff_x - COL_PAD - title_x).max(0.0),
        diff_x,
        len_x,
        best_x,
        last_x,
        plays_x,
        play_x,
        len_w,
        last_w,
    }
}

/// "Today", "Yesterday", "3 days ago", "Last week", "2 weeks ago", "Last month", then the
/// date.
pub fn relative_date(then: chrono::NaiveDate, today: chrono::NaiveDate) -> String {
    let days = (today - then).num_days();
    match days {
        i64::MIN..=0 => "Today".to_string(),
        1 => "Yesterday".to_string(),
        2..=6 => format!("{days} days ago"),
        7..=13 => "Last week".to_string(),
        14..=29 => format!("{} weeks ago", days / 7),
        30..=59 => "Last month".to_string(),
        _ => then.format("%b %-d, %Y").to_string(),
    }
}

/// What one list row shows.
#[derive(Clone, Debug, PartialEq)]
pub struct RowData {
    pub title: String,
    pub subtitle: Option<String>,
    pub difficulty: &'static str,
    pub tone: ChipTone,
    pub length: String,
    /// "91%", "New" for a song never played, else "\u{2014}".
    pub best: String,
    pub stars: u8,
    pub is_new: bool,
    pub last_played: String,
    pub plays: String,
}

pub fn row_data(e: &SongEntry, today: chrono::NaiveDate) -> RowData {
    let card = card_data(e);
    let best = if card.is_new {
        "New".to_string()
    } else {
        card.score.clone().unwrap_or_else(|| DASH.to_string())
    };
    let last_played = e
        .last_played_at
        .map(|t| relative_date(t.with_timezone(&chrono::Local).date_naive(), today))
        .unwrap_or_else(|| DASH.to_string());
    RowData {
        title: card.title,
        subtitle: card.subtitle,
        difficulty: card.difficulty,
        tone: card.tone,
        length: card.length,
        stars: if card.score.is_some() {
            e.best_stars.min(5)
        } else {
            0
        },
        is_new: card.is_new,
        best,
        last_played,
        plays: if e.play_count == 0 {
            DASH.to_string()
        } else {
            e.play_count.to_string()
        },
    }
}

const DASH: &str = "\u{2014}";

fn fold(c: char) -> char {
    c.to_lowercase().next().unwrap_or(c)
}

/// Byte ranges of `text` that match `query`, ignoring case, left to right without overlap.
/// An empty (or blank) query matches nothing.
pub fn highlight_ranges(text: &str, query: &str) -> Vec<Range<usize>> {
    let q: Vec<char> = query.trim().chars().map(fold).collect();
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut out = Vec::new();
    if q.is_empty() {
        return out;
    }
    let mut i = 0;
    while i + q.len() <= chars.len() {
        if (0..q.len()).all(|k| fold(chars[i + k].1) == q[k]) {
            let end = chars.get(i + q.len()).map_or(text.len(), |c| c.0);
            out.push(chars[i].0..end);
            i += q.len();
        } else {
            i += 1;
        }
    }
    out
}

// ---------------------------------------------------------------- tests

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::song_library::{LengthBucket, Played};

    /// A fixture entry with a public-domain title.
    pub fn entry(i: usize, path: &str) -> SongEntry {
        const TITLES: [&str; 6] = [
            "Ode to Joy",
            "Greensleeves",
            "Minuet in G major",
            "Canon in D",
            "Prelude in C major",
            "Maple Leaf Rag",
        ];
        SongEntry {
            id: i as i64 + 1,
            file_path: path.into(),
            name: format!("{} {}", TITLES[i % TITLES.len()], i),
            difficulty: (i % 10) as u8 + 1,
            duration_secs: 60 + (i as u32 * 37) % 400,
            track_count: 2,
            play_count: (i % 3) as u32,
            last_score: None,
            best_score: (!i.is_multiple_of(3)).then_some(60.0 + (i % 40) as f32),
            last_played_at: None,
            created_at: chrono::Utc::now(),
            genre: None,
            labels: Vec::new(),
            composer: i.is_multiple_of(2).then(|| "Traditional".to_string()),
            cover_path: None,
            best_stars: 0,
        }
    }

    fn dirs() -> SourceDirs {
        SourceDirs {
            community: "/cfg/community/songs".into(),
            recordings: "/cfg/recordings".into(),
        }
    }

    #[test]
    fn columns_follow_the_formula() {
        assert_eq!(grid_columns(1224.0), 4);
        assert_eq!(grid_columns(1508.0), 5);
        assert_eq!(grid_columns(2148.0), 7);
        // Clamped to 2..=8.
        assert_eq!(grid_columns(100.0), 2);
        assert_eq!(grid_columns(0.0), 2);
        assert_eq!(grid_columns(5000.0), 8);
    }

    fn layout(w: f32, n: usize) -> GridLayout {
        GridLayout::new(w, n, |cw| cw / 1.6 + 120.0)
    }

    #[test]
    fn layout_fills_the_width_and_counts_rows() {
        let l = layout(1508.0, 12);
        assert_eq!((l.cols, l.rows), (5, 3));
        let total = l.cols as f32 * l.card_w + (l.cols - 1) as f32 * GAP_X;
        assert!((total - 1508.0).abs() < 0.01);
        assert_eq!(layout(1508.0, 0).content_h, 0.0);
        assert_eq!(layout(1508.0, 0).rows, 0);
        // The first card is at the origin column; the sixth starts the second row.
        assert_eq!(l.card_origin(0), (0.0, l.top));
        let (x, y) = l.card_origin(5);
        assert_eq!(x, 0.0);
        assert!((y - (l.top + l.card_h + GAP_Y)).abs() < 0.01);
    }

    #[test]
    fn fit_gives_the_scrollbar_gutter_only_when_scrolling() {
        let card_h = |cw: f32| cw / 1.6 + 120.0;
        let short = GridLayout::fit(1508.0, 800.0, 14.0, 5, card_h);
        assert_eq!(short.card_w, GridLayout::new(1508.0, 5, card_h).card_w);
        let long = GridLayout::fit(1508.0, 800.0, 14.0, 500, card_h);
        assert_eq!(long.card_w, GridLayout::new(1494.0, 500, card_h).card_w);
    }

    #[test]
    fn visible_rows_follow_the_scroll_offset() {
        let l = layout(1508.0, 5000); // 1000 rows
        let pitch = l.card_h + GAP_Y;
        let top = l.visible_rows(0.0, 800.0, 0);
        assert_eq!(top.start, 0);
        assert!(top.end >= 2 && top.end <= 4, "{top:?}");
        // Scrolled 10 rows down: the window moves with it.
        let mid = l.visible_rows(10.0 * pitch, 800.0, 0);
        assert_eq!(mid.start, 9, "row 9 still shows its bottom edge");
        assert!(mid.end > mid.start && mid.end <= 14, "{mid:?}");
        // Overscan widens it by a row each side, clamped to the grid.
        let wide = l.visible_rows(10.0 * pitch, 800.0, 1);
        assert_eq!((wide.start, wide.end), (mid.start - 1, mid.end + 1));
        assert_eq!(l.visible_rows(0.0, 800.0, 1).start, 0);
        let end = l.visible_rows(1.0e9, 800.0, 1);
        assert_eq!(end.end, 1000);
        // Nothing at all.
        assert_eq!(layout(1508.0, 0).visible_rows(0.0, 800.0, 1), 0..0);
    }

    #[test]
    fn cards_in_rows_stop_at_the_last_card() {
        let l = layout(1508.0, 12);
        assert_eq!(l.cards_in(0..2, 12), 0..10);
        assert_eq!(l.cards_in(2..3, 12), 10..12);
        assert_eq!(l.cards_in(3..9, 12), 12..12);
    }

    #[test]
    fn five_thousand_songs_only_show_a_screenful() {
        let l = layout(1508.0, 5000);
        let rows = l.visible_rows(3000.0, 900.0, 0);
        let shown = l.cards_in(rows, 5000);
        assert!(shown.len() <= 5 * 4, "{shown:?}");
    }

    fn catalog() -> Catalog {
        let all = vec![
            entry(0, "/music/a/one.mid"),
            entry(1, "/music/b/two.mid"),
            entry(2, "/cfg/community/songs/three.mid"),
            entry(3, "/cfg/recordings/four.mid"),
        ];
        Catalog::from_entries(&all, Some(&dirs()))
    }

    #[test]
    fn catalog_counts_songs_and_folders_per_source() {
        let c = catalog();
        assert_eq!(c.songs, [4, 2, 1, 1]);
        assert_eq!(c.folders, [4, 2, 1, 1]);
    }

    #[test]
    fn catalog_without_dirs_puts_everything_in_my_folders() {
        let all = vec![entry(0, "/music/a/one.mid"), entry(1, "/music/a/two.mid")];
        let c = Catalog::from_entries(&all, None);
        assert_eq!(c.songs, [2, 2, 0, 0]);
        assert_eq!(c.folders, [1, 1, 0, 0]);
        assert_eq!(filter_source(all.clone(), Source::MyFolders, None).len(), 2);
        assert_eq!(filter_source(all.clone(), Source::All, None).len(), 2);
        assert!(filter_source(all, Source::Downloads, None).is_empty());
    }

    #[test]
    fn count_line_unfiltered_and_filtered() {
        let c = catalog();
        let mut q = LibraryQuery::default();
        assert_eq!(count_line(&c, &q, 4), "4 songs in 4 folders");
        q.source = Source::Downloads;
        assert_eq!(count_line(&c, &q, 1), "1 song in Downloads");
        q.source = Source::All;
        q.search = "  bach ".into();
        assert_eq!(
            count_line(&c, &q, 2),
            "2 of 4 songs match \u{201C}bach\u{201D}"
        );
        q.search.clear();
        q.length = Some(LengthBucket::Over5);
        assert_eq!(count_line(&c, &q, 1), "1 of 4 songs");
        q.length = None;
        q.played = Played::NotYet;
        assert_eq!(count_line(&c, &q, 3), "3 of 4 songs");
        // Songs counts use the source-filtered list.
        q.source = Source::MyFolders;
        assert_eq!(count_line(&c, &q, 1), "1 of 2 songs in My folders");
        q.search = "bach".into();
        assert_eq!(
            count_line(&c, &q, 1),
            "1 of 2 songs match \u{201C}bach\u{201D} in My folders"
        );
    }

    #[test]
    fn count_line_of_an_empty_library() {
        assert_eq!(
            count_line(&Catalog::default(), &LibraryQuery::default(), 0),
            "0 songs in 0 folders"
        );
    }

    #[test]
    fn source_labels_carry_counts() {
        let l = source_labels(&catalog());
        assert_eq!(l, ["All 4", "My folders 2", "Downloads 1", "Recordings 1"]);
    }

    #[test]
    fn the_first_level_that_fits_wins() {
        let w = |l: Level| match l {
            Level::L0 => 1600.0,
            Level::L1 => 1400.0,
            Level::L2 => 1200.0,
            Level::L3 => 1000.0,
        };
        assert_eq!(filter_bar_level(w, 2000.0), Level::L0);
        assert_eq!(filter_bar_level(w, 1500.0), Level::L1);
        assert_eq!(filter_bar_level(w, 1200.0), Level::L2);
        assert_eq!(filter_bar_level(w, 1100.0), Level::L3);
        assert_eq!(
            filter_bar_level(w, 10.0),
            Level::L3,
            "the last level is the fallback"
        );
    }

    #[test]
    fn debounce_fires_once_after_150ms_of_quiet() {
        let mut d = Debounce::default();
        assert!(!d.tick(1.0), "nothing pending");
        d.touch();
        assert!(!d.tick(0.1));
        // Another keystroke restarts the wait.
        d.touch();
        assert!(!d.tick(0.1));
        assert!(d.pending());
        assert!(d.tick(0.06));
        assert!(!d.pending());
        assert!(!d.tick(1.0), "fires once");
    }

    #[test]
    fn card_shows_composer_else_folder() {
        let mut e = entry(0, "/music/Folk/greensleeves.mid");
        e.composer = Some(" Traditional ".into());
        assert_eq!(card_data(&e).subtitle.as_deref(), Some("Traditional"));
        e.composer = None;
        assert_eq!(card_data(&e).subtitle.as_deref(), Some("Folk"));
        e.composer = Some("  ".into());
        assert_eq!(card_data(&e).subtitle.as_deref(), Some("Folk"));
        e.file_path = "x.mid".into();
        assert_eq!(card_data(&e).subtitle, None);
    }

    #[test]
    fn card_difficulty_length_and_score() {
        let mut e = entry(0, "/m/a.mid");
        e.difficulty = 2;
        e.duration_secs = 125;
        e.best_score = Some(90.6);
        e.play_count = 3;
        let c = card_data(&e);
        assert_eq!((c.difficulty, c.tone), ("Easy", ChipTone::Success));
        assert_eq!(c.length, "2:05");
        assert_eq!(c.score.as_deref(), Some("91%"));
        assert!(!c.is_new);
        e.difficulty = 5;
        assert_eq!(card_data(&e).tone, ChipTone::Accent);
        e.difficulty = 9;
        assert_eq!(card_data(&e).tone, ChipTone::Danger);
        e.difficulty = 0;
        assert_eq!(card_data(&e).tone, ChipTone::Neutral);
    }

    #[test]
    fn a_never_played_song_is_new_and_has_no_score() {
        let mut e = entry(0, "/m/a.mid");
        e.play_count = 0;
        e.best_score = None;
        let c = card_data(&e);
        assert!(c.is_new);
        assert_eq!(c.score, None);
        assert_eq!(format_length(0), "0:00");
        assert_eq!(format_length(3600), "60:00");
    }

    #[test]
    fn state_order_is_scanning_then_empty_then_no_results_then_songs() {
        use LibraryState::*;
        for (scanning, total, shown, want) in [
            (true, 0, 0, Scanning),
            (true, 10, 0, Scanning),
            (true, 10, 5, Scanning),
            (false, 0, 0, NoFolders),
            (false, 10, 0, NoResults),
            (false, 10, 3, Songs),
        ] {
            assert_eq!(
                library_state(scanning, total, shown),
                want,
                "{scanning} {total} {shown}"
            );
        }
    }

    #[test]
    fn skeletons_fill_the_first_row() {
        assert_eq!(skeleton_count(0, 5), 5);
        assert_eq!(skeleton_count(2, 5), 3);
        assert_eq!(skeleton_count(5, 5), 0);
        assert_eq!(skeleton_count(40, 5), 0);
    }

    #[test]
    fn no_results_copy() {
        assert_eq!(no_results_body("", 0), "Nothing matches these filters.");
        assert_eq!(
            no_results_body(" nocturne in b ", 3),
            "Nothing for \u{201C}nocturne in b\u{201D} with these filters. 3 songs match without them."
        );
        assert!(no_results_body("x", 1).ends_with("1 song matches without them."));
        assert_eq!(
            no_results_body("x", 0),
            "Nothing for \u{201C}x\u{201D} with these filters."
        );
    }

    fn d(y: i32, m: u32, day: u32) -> chrono::NaiveDate {
        chrono::NaiveDate::from_ymd_opt(y, m, day).unwrap()
    }

    #[test]
    fn relative_dates_at_every_boundary() {
        let today = d(2026, 12, 21);
        let ago = |n: i64| relative_date(today - chrono::Duration::days(n), today);
        assert_eq!(ago(-3), "Today");
        assert_eq!(ago(0), "Today");
        assert_eq!(ago(1), "Yesterday");
        assert_eq!(ago(2), "2 days ago");
        assert_eq!(ago(6), "6 days ago");
        assert_eq!(ago(7), "Last week");
        assert_eq!(ago(13), "Last week");
        assert_eq!(ago(14), "2 weeks ago");
        assert_eq!(ago(20), "2 weeks ago");
        assert_eq!(ago(21), "3 weeks ago");
        assert_eq!(ago(29), "4 weeks ago");
        assert_eq!(ago(30), "Last month");
        assert_eq!(ago(59), "Last month");
        assert_eq!(ago(60), "Oct 22, 2026");
        assert_eq!(relative_date(d(2025, 3, 4), today), "Mar 4, 2025");
    }

    #[test]
    fn highlight_ignores_case_and_handles_multibyte() {
        assert_eq!(
            highlight_ranges("Johann Sebastian Bach", "bach"),
            vec![17..21]
        );
        assert_eq!(
            highlight_ranges("Bach and bach", " BACH "),
            vec![0..4, 9..13]
        );
        // "é" is two bytes: the range is in bytes of the original text.
        let t = "Gymnop\u{e9}die No. 1";
        let r = highlight_ranges(t, "\u{c9}die");
        assert_eq!(r.len(), 1);
        assert_eq!(&t[r[0].clone()], "\u{e9}die");
        assert_eq!(highlight_ranges(t, "gymnop"), vec![0..6]);
        assert_eq!(highlight_ranges(t, "1"), vec![t.len() - 1..t.len()]);
        assert!(highlight_ranges(t, "").is_empty());
        assert!(highlight_ranges(t, "   ").is_empty());
        assert!(highlight_ranges(t, "zzz").is_empty());
        assert!(highlight_ranges("ab", "abc").is_empty());
    }

    #[test]
    fn headers_map_to_sorts_and_back() {
        assert_eq!(Column::Title.sort(), LibrarySort::Title);
        assert_eq!(Column::Difficulty.sort(), LibrarySort::Difficulty);
        assert_eq!(Column::Length.sort(), LibrarySort::Length);
        assert_eq!(Column::Best.sort(), LibrarySort::BestScore);
        assert_eq!(Column::LastPlayed.sort(), LibrarySort::LastPlayed);
        assert_eq!(Column::Plays.sort(), LibrarySort::MostPlayed);
        for c in Column::ALL {
            assert_eq!(Column::of_sort(c.sort()), Some(c));
        }
        assert_eq!(Column::of_sort(LibrarySort::Recent), None);
        let labels: Vec<_> = Column::ALL.iter().map(|c| c.label()).collect();
        assert_eq!(
            labels,
            [
                "Title",
                "Difficulty",
                "Length",
                "Best",
                "Last played",
                "Plays"
            ]
        );
    }

    #[test]
    fn list_columns_do_not_overlap_and_leave_the_title_room() {
        for w in [1210.0, 1494.0, 2000.0] {
            let c = list_cols(w);
            assert!(c.title_x + c.title_w + COL_PAD <= c.diff_x + 0.01, "{w}");
            assert!(c.title_w >= 300.0, "{w}: {}", c.title_w);
            assert!(c.diff_x + COL_DIFF_W <= c.len_x + 0.01);
            assert!(c.len_x + COL_LEN_W <= c.best_x + 0.01);
            assert!(c.best_x + COL_BEST_W <= c.last_x + 0.01);
            assert!(c.last_x + COL_LAST_W <= c.plays_x + 0.01);
            assert!(c.plays_x + COL_PLAYS_W <= c.play_x + 0.01);
            assert!(c.play_x + PLAY_BTN <= w);
        }
    }

    #[test]
    fn an_unplayed_song_is_new_with_dashes_and_a_played_one_has_its_numbers() {
        let today = d(2026, 12, 21);
        let mut e = entry(0, "/music/a/s.mid");
        e.play_count = 0;
        e.best_score = None;
        e.last_played_at = None;
        let r = row_data(&e, today);
        assert_eq!(
            (r.best.as_str(), r.last_played.as_str(), r.plays.as_str()),
            ("New", "\u{2014}", "\u{2014}")
        );
        assert!(r.is_new);
        assert_eq!(r.stars, 0);
        e.play_count = 9;
        e.best_score = Some(91.0);
        e.best_stars = 4;
        e.last_played_at = Some(chrono::Utc::now());
        let r = row_data(&e, chrono::Local::now().date_naive());
        assert_eq!(
            (r.best.as_str(), r.last_played.as_str(), r.plays.as_str()),
            ("91%", "Today", "9")
        );
        assert_eq!(r.stars, 4);
        assert!(!r.is_new);
        // Played, but never scored: a dash, not "New".
        e.best_score = None;
        assert_eq!(row_data(&e, today).best, "\u{2014}");
    }
}
