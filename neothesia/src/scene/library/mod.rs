//! Song library and song-selected scenes.

pub(crate) mod data;
pub mod query;
mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::time::Duration;

use crate::{
    NeothesiaEvent,
    context::Context,
    scene::ply_scene::{PlyScene, SceneLayout},
    song::Song,
    song_library::{FilterState, ScanProgress, SongEntry, SongRepository, SortPreference},
    ui::shell::{SidebarItem, content_rect, shell_layout},
};
use data::{Catalog, Debounce, filter_source};
use query::{
    LibraryQuery, LibrarySession, LibrarySort, LibraryView, SourceDirs, take_pending_source,
};
use view::{Change, LibraryUi, PageInfo};

/// The song's details event, or `None` when its file cannot be read (it may be gone since
/// the scan). Reads the file, so call it from `update`, never from `render`.
pub(crate) fn open_event(entry: &SongEntry) -> Option<NeothesiaEvent> {
    match midi_file::MidiFile::new(&entry.file_path) {
        Ok(midi_file) => {
            let mut song = Song::new(midi_file);
            song.song_id = Some(entry.id);
            song.path = Some(entry.file_path.clone());
            Some(NeothesiaEvent::ShowSongSelected {
                song,
                entry: entry.clone(),
            })
        }
        Err(e) => {
            log::warn!("Library: could not open {}: {e}", entry.file_path.display());
            None
        }
    }
}

/// The scan state to show. Until the first progress report the folder walk is still going, so
/// a running scan with no report yet shows an empty progress card rather than "empty library".
fn shown_scan(progress: Option<ScanProgress>, running: bool) -> Option<ScanProgress> {
    progress.or_else(|| {
        running.then(|| ScanProgress {
            done: 0,
            total: 0,
            folder: String::new(),
        })
    })
}

/// The entry a click opened, taken from the list as drawn. It is kept as a copy so a scan
/// that reorders the list before `update` cannot make it open another song.
fn request_open(list: &[SongEntry], index: usize) -> Option<SongEntry> {
    list.get(index).cloned()
}

/// The Library page: search, filters, sort and the song grid. The song list is read when the
/// query or the library changes (in `update`), never while drawing.
pub struct PlySongLibraryScene {
    query: LibraryQuery,
    catalog: Catalog,
    /// The songs shown: the database's answer for `query`, narrowed to its source.
    list: Vec<SongEntry>,
    dirs: Option<SourceDirs>,
    ui: LibraryUi,
    debounce: Debounce,
    /// The search text as of the last keystroke seen.
    seen_search: String,
    /// The query changed: read the list again.
    dirty: bool,
    changed: Option<Change>,
    open_request: Option<SongEntry>,
    free_play: bool,
    /// The running scan's progress, as of the last frame.
    scan: Option<ScanProgress>,
    /// Seconds since the list was last read while scanning.
    scan_refresh: f32,
    /// Songs that match the search alone; read only when the list is empty.
    without_filters: usize,
    add_folder: bool,
    community: bool,
}

/// While a scan runs the list is read again at most this often.
const SCAN_REFRESH_SECS: f32 = 1.0;

impl PlySongLibraryScene {
    /// Opens with Home's pending search, if any, and the saved view and sort.
    pub fn new(ctx: &mut Context) -> Self {
        let pending = ctx.pending_library_query.take();
        let pending_source = take_pending_source(&mut ctx.pending_library_source);
        let base = LibraryQuery {
            sort: LibrarySort::from_id(ctx.config.library_sort()),
            view: LibraryView::from_id(ctx.config.library_view()),
            ..LibraryQuery::default()
        };
        // Home's search wins; otherwise Back from a song restores this run's search, filters
        // and scroll.
        let (mut query, mut restore_scroll) = match (pending, ctx.library_session.as_ref()) {
            (Some(q), _) => (
                LibraryQuery {
                    search: q.trim().to_string(),
                    ..base
                },
                None,
            ),
            (None, Some(session)) => (session.restore_into(base), Some(session.scroll)),
            (None, None) => (base, None),
        };
        // A source picked on another page shows that source from the top.
        if let Some(source) = pending_source {
            query.source = source;
            restore_scroll = None;
        }
        let search = query.search.clone();
        let mut scene = Self {
            query,
            catalog: Catalog::default(),
            list: Vec::new(),
            dirs: SourceDirs::current(),
            ui: LibraryUi::new(&search),
            debounce: Debounce::default(),
            seen_search: search,
            dirty: false,
            changed: None,
            open_request: None,
            free_play: false,
            scan: None,
            scan_refresh: 0.0,
            without_filters: 0,
            add_folder: false,
            community: false,
        };
        scene.ui.restore_scroll = restore_scroll;
        scene.refresh(ctx, true);
        scene
    }

    /// Read the song list for the current query; with `catalog`, the whole library too (its
    /// counts feed the source tabs and the count line). When the list comes back empty for a
    /// filtered query, one more query counts the songs that match the search alone.
    fn refresh(&mut self, ctx: &mut Context, catalog: bool) {
        let db = &ctx.song_library_db;
        if catalog {
            match db.list_songs(&SortPreference::default(), &FilterState::default()) {
                Ok(all) => self.catalog = Catalog::from_entries(&all, self.dirs.as_ref()),
                Err(e) => log::warn!("Could not read the song library: {e}"),
            }
        }
        let (sort, filter) = self.query.to_db();
        match db.list_songs(&sort, &filter) {
            Ok(entries) => {
                self.list = filter_source(entries, self.query.source, self.dirs.as_ref());
                log::debug!("Song library: {} songs listed", self.list.len());
            }
            Err(e) => log::warn!("Could not read the song library: {e}"),
        }
        // "N songs match without the filters": one more query, only when nothing matched.
        self.without_filters = 0;
        if self.list.is_empty() && self.query.is_filtered() && self.catalog.songs[0] > 0 {
            let (sort, filter) = self.query.search_only().to_db();
            match db.list_songs(&sort, &filter) {
                Ok(entries) => self.without_filters = entries.len(),
                Err(e) => log::warn!("Could not read the song library: {e}"),
            }
        }
        self.dirty = false;
    }

    /// Remember the view and sort for next time.
    fn save_preferences(&self, ctx: &mut Context) {
        ctx.config
            .set_library_view(Some(self.query.view.id().to_string()));
        ctx.config
            .set_library_sort(Some(self.query.sort.id().to_string()));
        ctx.config.save();
    }
}

impl PlyScene for PlySongLibraryScene {
    fn on_library_updated(&mut self, ctx: &mut Context) {
        self.refresh(ctx, true);
    }

    fn update(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent> {
        // Typing re-queries once the player pauses; every other change at once.
        if self.ui.search.text != self.seen_search {
            self.seen_search = self.ui.search.text.clone();
            self.debounce.touch();
        }
        if self.debounce.tick(delta.as_secs_f32()) {
            self.query.search = self.ui.search.text.clone();
            self.dirty = true;
        }
        if let Some(change) = self.changed.take() {
            if matches!(change, Change::Sort | Change::View) {
                self.save_preferences(ctx);
            }
            if self.query.search.is_empty() && self.ui.search.text.is_empty() {
                // "Clear filters" emptied the search: nothing is waiting on a keystroke.
                self.seen_search.clear();
                self.debounce = Debounce::default();
            }
            // The view switch only changes how the list is drawn.
            if change != Change::View {
                self.dirty = true;
            }
        }
        // A scan adds songs as it goes: read them again once a second, and at once for the
        // first report.
        let progress = ctx.library_scan_progress();
        let mut scan_tick = false;
        if progress.is_some() {
            self.scan_refresh += delta.as_secs_f32();
            if self.scan.is_none() || self.scan_refresh >= SCAN_REFRESH_SECS {
                self.scan_refresh = 0.0;
                scan_tick = true;
            }
        }
        self.scan = shown_scan(progress, ctx.library_scan.is_some());
        if self.dirty || scan_tick {
            // A refresh the scan asked for keeps the scroll position.
            let from_player = self.dirty;
            self.refresh(ctx, scan_tick);
            if from_player {
                self.ui.scroll_top = true;
            }
        }
        if std::mem::take(&mut self.add_folder)
            && let Some(folder) = platform::dialog::FileDialog::new().pick_folder()
        {
            log::info!("Library: selected song directory {folder:?}");
            ctx.config.add_song_directory(folder);
            ctx.config.save();
            ctx.rescan_library();
        }
        if std::mem::take(&mut self.community) {
            return Some(NeothesiaEvent::ShowCommunity);
        }
        if std::mem::take(&mut self.free_play) {
            return Some(NeothesiaEvent::FreePlay(None));
        }
        if let Some(entry) = self.open_request.take() {
            let event = open_event(&entry);
            if event.is_none() {
                ctx.toast.show("Couldn't open this song");
            }
            return event;
        }
        None
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Library)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Library)
    }

    fn on_reselect(&mut self) {
        self.ui.scroll_top = true;
    }

    fn render(&mut self, ctx: &mut Context) {
        let (w, _) = crate::gfx::virtual_size();
        let rail = shell_layout(w).rail;
        let out = view::draw(
            &mut self.ui,
            &mut self.query,
            &self.catalog,
            &self.list,
            &PageInfo {
                scan: self.scan.clone(),
                without_filters: self.without_filters,
            },
            &mut ctx.images,
            content_rect(),
            rail,
        );
        if out.changed.is_some() {
            self.changed = out.changed;
        }
        if let Some(i) = out.open {
            self.open_request = request_open(&self.list, i);
        }
        ctx.library_session = Some(LibrarySession::capture(&self.query, self.ui.scroll));
        self.free_play |= out.free_play;
        self.add_folder |= out.add_folder;
        self.community |= out.community;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: i64, path: &str) -> SongEntry {
        SongEntry {
            id,
            file_path: path.into(),
            name: "Ode to Joy".into(),
            difficulty: 3,
            duration_secs: 80,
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

    #[test]
    fn a_click_keeps_its_song_when_the_list_reorders() {
        let mut list = vec![
            entry(1, "/a/Ode to Joy.mid"),
            entry(2, "/a/Greensleeves.mid"),
        ];
        let clicked = request_open(&list, 1).unwrap();
        // A scan reorders the list before update runs.
        list.reverse();
        assert_eq!(clicked.id, 2);
        assert_eq!(list[1].id, 1, "the same index now names another song");
        assert_eq!(
            clicked.file_path,
            std::path::PathBuf::from("/a/Greensleeves.mid")
        );
        assert!(request_open(&list, 9).is_none());
    }

    #[test]
    fn a_running_scan_with_no_report_shows_the_scanning_state() {
        use data::{LibraryState, library_state};
        let shown = shown_scan(None, true);
        assert!(shown.is_some());
        assert_eq!(library_state(shown.is_some(), 0, 0), LibraryState::Scanning);
        assert!(shown_scan(None, false).is_none());
        let real = ScanProgress {
            done: 2,
            total: 9,
            folder: "Folk".into(),
        };
        assert_eq!(shown_scan(Some(real.clone()), true), Some(real));
    }

    #[test]
    fn opening_a_missing_file_gives_no_event() {
        let entry = SongEntry {
            id: 1,
            file_path: "/definitely/not/here/Ode to Joy.mid".into(),
            name: "Ode to Joy".into(),
            difficulty: 3,
            duration_secs: 80,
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
        };
        // The scene turns this into the "Couldn't open this song" toast and stays put.
        assert!(open_event(&entry).is_none());
    }
}
