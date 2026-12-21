//! Song library and song-selected scenes.

mod data;
pub mod query;
pub mod selected_page;
mod view;

use std::time::Duration;

use crate::{
    NeothesiaEvent,
    context::Context,
    scene::ply_scene::{PlyScene, SceneLayout},
    song::Song,
    song_library::{FilterState, ScanProgress, SongEntry, SongRepository, SortPreference},
    ui::shell::{SidebarItem, content_rect, shell_layout},
};
use crate::gfx::prelude::*;
use crate::virtual_resolution::vmouse;
use data::{Catalog, Debounce, filter_source};
use query::{LibraryQuery, LibrarySort, LibraryView, SourceDirs};
use view::{Change, LibraryUi, PageInfo};

/// The song's details event, or `None` when its file cannot be read (it may be gone since
/// the scan). Reads the file, so call it from `update`, never from `render`.
fn open_event(entry: &SongEntry) -> Option<NeothesiaEvent> {
    match midi_file::MidiFile::new(&entry.file_path) {
        Ok(midi_file) => {
            let mut song = Song::new(midi_file);
            song.song_id = Some(entry.id);
            song.path = Some(entry.file_path.clone());
            Some(NeothesiaEvent::ShowSongSelected { song, entry: entry.clone() })
        }
        Err(e) => {
            log::warn!("Library: could not open {}: {e}", entry.file_path.display());
            None
        }
    }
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
    open_request: Option<usize>,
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
        let search = ctx.pending_library_query.take().unwrap_or_default().trim().to_string();
        let query = LibraryQuery {
            search: search.clone(),
            sort: LibrarySort::from_id(ctx.config.library_sort()),
            view: LibraryView::from_id(ctx.config.library_view()),
            ..LibraryQuery::default()
        };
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
        ctx.config.set_library_view(Some(self.query.view.id().to_string()));
        ctx.config.set_library_sort(Some(self.query.sort.id().to_string()));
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
        let scan = ctx.library_scan_progress();
        let mut scan_tick = false;
        if scan.is_some() {
            self.scan_refresh += delta.as_secs_f32();
            if self.scan.is_none() || self.scan_refresh >= SCAN_REFRESH_SECS {
                self.scan_refresh = 0.0;
                scan_tick = true;
            }
        }
        self.scan = scan;
        if self.dirty || scan_tick {
            // A refresh the scan asked for keeps the scroll position.
            let from_player = self.dirty;
            self.refresh(ctx, scan_tick);
            if from_player {
                self.ui.scroll_top = true;
            }
        }
        if std::mem::take(&mut self.add_folder)
            && let Some(folder) = rfd::FileDialog::new().pick_folder()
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
        if let Some(i) = self.open_request.take() {
            let event = self.list.get(i).and_then(open_event);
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
            &PageInfo { scan: self.scan.clone(), without_filters: self.without_filters },
            &mut ctx.images,
            content_rect(),
            rail,
        );
        if out.changed.is_some() {
            self.changed = out.changed;
        }
        if out.open.is_some() {
            self.open_request = out.open;
        }
        self.free_play |= out.free_play;
        self.add_folder |= out.add_folder;
        self.community |= out.community;
    }
}

/// PLY Song Selected Scene
pub struct PlySongSelectedScene {
    song: Option<Song>,
    page: Option<self::selected_page::SongSelectedPage>,
    pending_event: Option<NeothesiaEvent>,
    progress_loaded: bool,
    leaderboard_opened: bool,
}

impl PlySongSelectedScene {
    pub fn new(song: Song) -> Self {
        let entry = crate::song_library::SongEntry {
            id: song.song_id.unwrap_or(0),
            file_path: std::path::PathBuf::from(&song.file.name),
            name: song.file.name.clone(),
            difficulty: 5,
            duration_secs: 300,
            track_count: song.file.tracks.len(),
            play_count: 0,
            last_score: None,
            best_score: None,
            last_played_at: None,
            created_at: chrono::Utc::now(),
            genre: Some("Classical".to_string()),
            labels: Vec::new(),
            composer: None,
            cover_path: None,
            best_stars: 0,
        };

        Self {
            song: Some(song),
            page: Some(self::selected_page::SongSelectedPage::new(entry)),
            pending_event: None,
            progress_loaded: false,
            leaderboard_opened: false,
        }
    }
}

impl PlySongSelectedScene {
    /// Open the leaderboard once, and take the worker's answers for it.
    fn update_leaderboard(&mut self, ctx: &mut Context) {
        use crate::community::Response;
        use crate::scene::leaderboard_panel::LeaderboardPanel;
        let (Some(song), Some(page)) = (&self.song, &mut self.page) else { return };
        if !self.leaderboard_opened {
            self.leaderboard_opened = true;
            if let (Some(path), true) = (&song.path, crate::community::server_url::server_url().is_some()) {
                let panel = LeaderboardPanel::new(path.clone(), ctx.community.account.is_some());
                if let Some(req) = panel.request() {
                    ctx.community.submit(req);
                }
                page.leaderboard = Some(panel);
            }
        }
        let Some(panel) = page.leaderboard.as_mut() else { return };
        panel.signed_in = ctx.community.account.is_some();
        for response in ctx.community.poll_where(Response::is_board) {
            match response {
                Response::Board { song, scope, board } => panel.apply(&song, scope, board),
                Response::BoardFailed { song, scope, error } => {
                    panel.apply_error(&song, scope, &error)
                }
                _ => {}
            }
        }
    }
}

impl PlyScene for PlySongSelectedScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        use crate::gfx::prelude::*;

        self.update_leaderboard(ctx);

        if !self.progress_loaded {
            self.progress_loaded = true;
            if let (Some(song), Some(page)) = (&self.song, &mut self.page) {
                if let Some(path) = &song.path {
                    let bars = crate::coach::bars::BarMap::from_file(&song.file);
                    page.progress = crate::coach::advice::progress_trend(
                        &ctx.song_library_db,
                        &path.to_string_lossy(),
                        &bars,
                    );
                }
            }
        }

        if is_key_pressed(KeyCode::Escape) {
            return Some(NeothesiaEvent::Back);
        }

        self.pending_event.take()
    }

    fn route(&self) -> Option<crate::nav::Route> {
        self.song.clone().map(|s| crate::nav::Route::Song(Box::new(s)))
    }

    fn render(&mut self, ctx: &mut Context) {
        if let Some(page) = &mut self.page {
            let (mx, my) = vmouse();
            let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
            let mouse_down = is_mouse_button_down(MouseButton::Left);

            use self::selected_page::SongSelectedInteraction;

            match page.render(mx, my, mouse_pressed, mouse_down) {
                SongSelectedInteraction::NavigateBack => {
                    self.pending_event = Some(NeothesiaEvent::Back);
                }
                SongSelectedInteraction::NavigateToFreePlay => {
                    self.pending_event = Some(NeothesiaEvent::FreePlay(self.song.clone()));
                }
                SongSelectedInteraction::Navigate(ev) => {
                    self.pending_event = Some(ev);
                }
                SongSelectedInteraction::ModeSelected(mode) => {
                    log::info!("Mode selected: {:?}", mode);
                }
                SongSelectedInteraction::StartSession { config } => {
                    if let Some(song) = self.song.clone() {
                        self.pending_event = Some(NeothesiaEvent::StartSession { song, config });
                    }
                }
                SongSelectedInteraction::Leaderboard(scope) => {
                    if let Some(req) = page.leaderboard.as_mut().and_then(|p| p.select(scope)) {
                        ctx.community.submit(req);
                    }
                }
                SongSelectedInteraction::None => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
