//! The Library's filter, search and sort state, and how it maps to the song database.

use std::path::{Path, PathBuf};

use crate::song_library::{
    DifficultyBand, FilterState, LengthBucket, Played, SongEntry, SortPreference,
};

/// Where a song file lives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Source {
    #[default]
    All,
    MyFolders,
    Downloads,
    Recordings,
}

/// Read a pending source once: it is gone after this call.
pub fn take_pending_source(slot: &mut Option<Source>) -> Option<Source> {
    slot.take()
}

impl Source {
    pub const ALL: [Source; 4] = [
        Self::All,
        Self::MyFolders,
        Self::Downloads,
        Self::Recordings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::All => "All",
            Self::MyFolders if platform::caps().folders => "My folders",
            Self::MyFolders => "My songs",
            Self::Downloads => "Downloads",
            Self::Recordings => "Recordings",
        }
    }

    fn index(self) -> usize {
        match self {
            Self::All => 0,
            Self::MyFolders => 1,
            Self::Downloads => 2,
            Self::Recordings => 3,
        }
    }
}

/// The two managed folders that decide a song's source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceDirs {
    pub community: PathBuf,
    pub recordings: PathBuf,
}

impl SourceDirs {
    /// The real folders, `None` when the platform has no config directory.
    pub fn current() -> Option<Self> {
        Some(Self::canonical(
            crate::community::download::community_songs_dir()?,
            crate::create::store::recordings_dir()?,
        ))
    }

    /// The scanner stores canonical paths, so the folders are compared the same way. A folder
    /// that does not exist yet keeps its raw path.
    pub fn canonical(community: PathBuf, recordings: PathBuf) -> Self {
        let canon = |p: PathBuf| platform::fs::canonicalize(&p).unwrap_or(p);
        Self {
            community: canon(community),
            recordings: canon(recordings),
        }
    }
}

/// Never returns `Source::All`: a file is under the recordings folder, the community folder,
/// or is one of the player's own.
pub fn source_of(path: &Path, community: &Path, recordings: &Path) -> Source {
    if path.starts_with(recordings) {
        Source::Recordings
    } else if path.starts_with(community) {
        Source::Downloads
    } else {
        Source::MyFolders
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibrarySort {
    #[default]
    Recent,
    Title,
    LastPlayed,
    MostPlayed,
    Difficulty,
    BestScore,
    Length,
}

impl LibrarySort {
    /// In menu order.
    pub const ALL: [LibrarySort; 7] = [
        Self::Recent,
        Self::Title,
        Self::LastPlayed,
        Self::MostPlayed,
        Self::Difficulty,
        Self::BestScore,
        Self::Length,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Recent => "Recently added",
            Self::Title => "Title A\u{2013}Z",
            Self::LastPlayed => "Last played",
            Self::MostPlayed => "Most played",
            Self::Difficulty => "Difficulty",
            Self::BestScore => "Best score",
            Self::Length => "Length",
        }
    }

    /// The id saved in settings.
    pub fn id(self) -> &'static str {
        match self {
            Self::Recent => "recent",
            Self::Title => "title",
            Self::LastPlayed => "last_played",
            Self::MostPlayed => "most_played",
            Self::Difficulty => "difficulty",
            Self::BestScore => "best_score",
            Self::Length => "length",
        }
    }

    /// Unknown or missing ids give Recently added.
    pub fn from_id(id: Option<&str>) -> Self {
        Self::ALL
            .into_iter()
            .find(|s| Some(s.id()) == id)
            .unwrap_or_default()
    }

    pub fn to_db(self) -> SortPreference {
        match self {
            Self::Recent => SortPreference::CreatedDesc,
            Self::Title => SortPreference::NameAsc,
            Self::LastPlayed => SortPreference::LastPlayedDesc,
            Self::MostPlayed => SortPreference::PlayCountDesc,
            Self::Difficulty => SortPreference::DifficultyAsc,
            Self::BestScore => SortPreference::BestScoreDesc,
            Self::Length => SortPreference::DurationAsc,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LibraryView {
    #[default]
    Grid,
    List,
}

impl LibraryView {
    pub fn id(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::List => "list",
        }
    }

    /// Unknown or missing ids give Grid.
    pub fn from_id(id: Option<&str>) -> Self {
        if id == Some("list") {
            Self::List
        } else {
            Self::Grid
        }
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct LibraryQuery {
    pub search: String,
    pub source: Source,
    pub bands: Vec<DifficultyBand>,
    pub length: Option<LengthBucket>,
    pub played: Played,
    pub sort: LibrarySort,
    pub view: LibraryView,
}

/// What the Library keeps for the session so Back from a song lands on the same list: the
/// search and filters (not the sort and view, which are saved in settings) and the scroll
/// offset. Never written to disk.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct LibrarySession {
    pub query: LibraryQuery,
    pub scroll: f32,
}

impl LibrarySession {
    /// Remember `query`'s search and filters; the sort and view are left at their defaults.
    pub fn capture(query: &LibraryQuery, scroll: f32) -> Self {
        Self {
            query: LibraryQuery {
                sort: LibrarySort::default(),
                view: LibraryView::default(),
                ..query.clone()
            },
            scroll,
        }
    }

    /// The remembered search and filters laid over `base` (which keeps its sort and view).
    pub fn restore_into(&self, base: LibraryQuery) -> LibraryQuery {
        LibraryQuery {
            sort: base.sort,
            view: base.view,
            ..self.query.clone()
        }
    }
}

impl LibraryQuery {
    /// The database sort and filter. The source is not part of it (see `apply_source`).
    pub fn to_db(&self) -> (SortPreference, FilterState) {
        let search = self.search.trim();
        let filter = FilterState {
            difficulty_bands: self.bands.clone(),
            length: self.length,
            played: self.played,
            search_query: (!search.is_empty()).then(|| search.to_string()),
            ..FilterState::default()
        };
        (self.sort.to_db(), filter)
    }

    /// The same search with every filter, the source included, cleared: what "without them"
    /// counts in the no-results message.
    pub fn search_only(&self) -> LibraryQuery {
        LibraryQuery {
            search: self.search.clone(),
            sort: self.sort,
            view: self.view,
            ..LibraryQuery::default()
        }
    }

    /// True when anything other than sort or view narrows the list.
    pub fn is_filtered(&self) -> bool {
        !self.search.trim().is_empty()
            || self.source != Source::All
            || !self.bands.is_empty()
            || self.length.is_some()
            || self.played != Played::Any
    }
}

/// Keep the entries from `src` (`All` keeps everything), in their order.
pub fn apply_source(entries: Vec<SongEntry>, src: Source, dirs: &SourceDirs) -> Vec<SongEntry> {
    if src == Source::All {
        return entries;
    }
    entries
        .into_iter()
        .filter(|e| source_of(&e.file_path, &dirs.community, &dirs.recordings) == src)
        .collect()
}

/// Entry counts per source, indexed in `Source::ALL` order (All, My folders, Downloads,
/// Recordings).
pub fn source_counts(entries: &[SongEntry], dirs: &SourceDirs) -> [usize; 4] {
    let mut counts = [entries.len(), 0, 0, 0];
    for e in entries {
        counts[source_of(&e.file_path, &dirs.community, &dirs.recordings).index()] += 1;
    }
    counts
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs() -> SourceDirs {
        SourceDirs {
            community: "/cfg/community/songs".into(),
            recordings: "/cfg/recordings".into(),
        }
    }

    #[test]
    fn a_pending_source_is_read_once() {
        let mut slot = Some(Source::Recordings);
        assert_eq!(take_pending_source(&mut slot), Some(Source::Recordings));
        assert_eq!(slot, None);
        assert_eq!(take_pending_source(&mut slot), None);
    }

    fn entry(path: &str) -> SongEntry {
        SongEntry {
            id: 1,
            file_path: path.into(),
            name: "Ode to Joy".into(),
            difficulty: 3,
            duration_secs: 100,
            track_count: 1,
            play_count: 0,
            last_score: None,
            best_score: None,
            last_played_at: None,
            created_at: chrono::Utc::now(),
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
            best_stars: 0,
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_config_dir_still_matches_canonical_song_paths() {
        let tmp = tempfile::tempdir().unwrap();
        let real = tmp.path().join("real");
        std::fs::create_dir_all(real.join("community/songs")).unwrap();
        std::fs::create_dir_all(real.join("recordings")).unwrap();
        let link = tmp.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let song = real.join("community/songs/a.mid");
        std::fs::write(&song, b"x").unwrap();
        let rec = real.join("recordings/r.mid");
        std::fs::write(&rec, b"x").unwrap();
        // The config says `link/...`; the scanner stored canonical paths.
        let d = SourceDirs::canonical(link.join("community/songs"), link.join("recordings"));
        let canon = |p: &Path| std::fs::canonicalize(p).unwrap();
        assert_eq!(
            source_of(&canon(&song), &d.community, &d.recordings),
            Source::Downloads
        );
        assert_eq!(
            source_of(&canon(&rec), &d.community, &d.recordings),
            Source::Recordings
        );
        // A folder that is missing keeps its raw path.
        let missing = SourceDirs::canonical(link.join("nope"), link.join("nada"));
        assert_eq!(missing.community, link.join("nope"));
    }

    #[test]
    fn session_keeps_search_and_filters_but_not_sort_and_view() {
        let q = LibraryQuery {
            search: "bach".into(),
            source: Source::Downloads,
            bands: vec![DifficultyBand::Hard],
            sort: LibrarySort::Title,
            view: LibraryView::List,
            ..LibraryQuery::default()
        };
        let s = LibrarySession::capture(&q, 420.0);
        assert_eq!(s.scroll, 420.0);
        assert_eq!(s.query.sort, LibrarySort::default());
        let base = LibraryQuery {
            sort: LibrarySort::Length,
            view: LibraryView::Grid,
            ..LibraryQuery::default()
        };
        let back = s.restore_into(base);
        assert_eq!(back.search, "bach");
        assert_eq!(back.source, Source::Downloads);
        assert_eq!(back.bands, vec![DifficultyBand::Hard]);
        assert_eq!(back.sort, LibrarySort::Length);
        assert_eq!(back.view, LibraryView::Grid);
    }

    #[test]
    fn source_of_each_folder() {
        let d = dirs();
        assert_eq!(
            source_of(
                Path::new("/cfg/community/songs/a.mid"),
                &d.community,
                &d.recordings
            ),
            Source::Downloads
        );
        assert_eq!(
            source_of(
                Path::new("/cfg/recordings/r.mid"),
                &d.community,
                &d.recordings
            ),
            Source::Recordings
        );
        assert_eq!(
            source_of(
                Path::new("/home/me/Music/b.mid"),
                &d.community,
                &d.recordings
            ),
            Source::MyFolders
        );
        // A sibling that merely shares a prefix is not inside the folder.
        assert_eq!(
            source_of(
                Path::new("/cfg/recordings2/x.mid"),
                &d.community,
                &d.recordings
            ),
            Source::MyFolders
        );
    }

    #[test]
    fn counts_and_apply_source() {
        let d = dirs();
        let all = vec![
            entry("/cfg/community/songs/a.mid"),
            entry("/cfg/community/songs/b.mid"),
            entry("/cfg/recordings/r.mid"),
            entry("/home/me/c.mid"),
        ];
        assert_eq!(source_counts(&all, &d), [4, 1, 2, 1]);
        assert_eq!(apply_source(all.clone(), Source::All, &d).len(), 4);
        let dl = apply_source(all.clone(), Source::Downloads, &d);
        assert_eq!(dl.len(), 2);
        assert!(
            dl.iter()
                .all(|e| e.file_path.starts_with("/cfg/community/songs"))
        );
        assert_eq!(apply_source(all, Source::MyFolders, &d).len(), 1);
    }

    #[test]
    fn is_filtered_ignores_sort_and_view() {
        let mut q = LibraryQuery::default();
        assert!(!q.is_filtered());
        q.sort = LibrarySort::Title;
        q.view = LibraryView::List;
        assert!(!q.is_filtered());
        q.search = "  ".into();
        assert!(!q.is_filtered());
        q.search = "ode".into();
        assert!(q.is_filtered());
        q.search.clear();
        q.source = Source::Downloads;
        assert!(q.is_filtered());
        q.source = Source::All;
        q.bands = vec![DifficultyBand::Easy];
        assert!(q.is_filtered());
        q.bands.clear();
        q.length = Some(LengthBucket::Over5);
        assert!(q.is_filtered());
        q.length = None;
        q.played = Played::NotYet;
        assert!(q.is_filtered());
    }

    #[test]
    fn search_only_keeps_the_search_and_drops_the_filters() {
        let q = LibraryQuery {
            search: "bach".into(),
            source: Source::Downloads,
            bands: vec![DifficultyBand::Hard],
            length: Some(LengthBucket::Under2),
            played: Played::Played,
            sort: LibrarySort::Title,
            ..LibraryQuery::default()
        };
        let only = q.search_only();
        assert_eq!(only.search, "bach");
        assert_eq!(only.sort, LibrarySort::Title);
        assert_eq!(only.source, Source::All);
        assert!(only.bands.is_empty() && only.length.is_none() && only.played == Played::Any);
    }

    #[test]
    fn to_db_maps_fields_and_trims_search() {
        let q = LibraryQuery {
            search: " ode ".into(),
            bands: vec![DifficultyBand::Easy, DifficultyBand::Hard],
            length: Some(LengthBucket::Under2),
            played: Played::Played,
            sort: LibrarySort::Length,
            ..LibraryQuery::default()
        };
        let (sort, f) = q.to_db();
        assert!(matches!(sort, SortPreference::DurationAsc));
        assert_eq!(f.search_query.as_deref(), Some("ode"));
        assert_eq!(
            f.difficulty_bands,
            vec![DifficultyBand::Easy, DifficultyBand::Hard]
        );
        assert_eq!(f.length, Some(LengthBucket::Under2));
        assert_eq!(f.played, Played::Played);
        assert_eq!(LibraryQuery::default().to_db().1.search_query, None);
    }

    #[test]
    fn sort_and_view_ids_round_trip_and_fall_back() {
        assert_eq!(LibrarySort::ALL.len(), 7);
        for s in LibrarySort::ALL {
            assert_eq!(LibrarySort::from_id(Some(s.id())), s);
        }
        assert_eq!(LibrarySort::from_id(Some("nonsense")), LibrarySort::Recent);
        assert_eq!(LibrarySort::from_id(None), LibrarySort::Recent);
        assert_eq!(LibraryView::from_id(Some("list")), LibraryView::List);
        assert_eq!(LibraryView::from_id(Some("grid")), LibraryView::Grid);
        assert_eq!(LibraryView::from_id(Some("x")), LibraryView::Grid);
        assert_eq!(LibraryView::from_id(None), LibraryView::Grid);
        let labels: Vec<_> = LibrarySort::ALL.iter().map(|s| s.label()).collect();
        assert_eq!(
            labels,
            [
                "Recently added",
                "Title A\u{2013}Z",
                "Last played",
                "Most played",
                "Difficulty",
                "Best score",
                "Length"
            ]
        );
    }
}
