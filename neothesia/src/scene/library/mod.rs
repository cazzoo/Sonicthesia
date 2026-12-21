//! Song library and song-selected scenes.

pub mod list_page;
pub mod query;
pub mod selected_page;

use crate::{
    context::Context,
    scene::ply_scene::PlyScene,
    song_library::SongRepository,
    song::Song,
    virtual_resolution::vmouse,
    NeothesiaEvent,
};
use crate::gfx::prelude::*;
use std::time::Duration;

pub struct PlySongLibraryScene {
    page: self::list_page::SongLibraryPage,
    pending_event: Option<NeothesiaEvent>,
    /// The song list was read from the database (it may be empty).
    loaded: bool,
    /// A search typed on Home: only songs matching it are listed.
    query: Option<String>,
}

impl PlySongLibraryScene {
    pub fn new() -> Self {
        Self {
            page: self::list_page::SongLibraryPage::new(),
            pending_event: None,
            loaded: false,
            query: None,
        }
    }

    /// Start with the list narrowed to `query` (Home's search). Call before `load_songs`.
    pub fn set_query(&mut self, query: Option<String>) {
        self.query = query.filter(|q| !q.trim().is_empty());
    }

    /// Drop the search and list everything again.
    fn clear_query(&mut self, ctx: &mut Context) {
        self.query = None;
        self.load_songs(ctx);
    }

    pub fn load_songs(&mut self, ctx: &mut Context) {
        use crate::song_library::{FilterState, SortPreference};
        // Once per scene (and again after a library scan), even when the library is empty:
        // an empty library used to be re-queried, and logged, on every frame.
        self.loaded = true;
        let filter = FilterState { search_query: self.query.clone(), ..FilterState::default() };
        let sort = SortPreference::default();
        let db = &ctx.song_library_db;
        match db.list_songs(&sort, &filter) {
            Ok(entries) => {
                log::debug!("Song library: {} songs", entries.len());
                // The stats describe the whole library, not the search.
                let all = if self.query.is_some() {
                    db.list_songs(&sort, &FilterState::default()).unwrap_or_else(|e| {
                        log::warn!("Could not read the song library: {e}");
                        entries.clone()
                    })
                } else {
                    entries.clone()
                };
                self.page.filter = self.query.clone();
                self.page.load_songs(entries, all);
            }
            Err(e) => log::warn!("Could not read the song library: {e}"),
        }
    }
}

impl PlyScene for PlySongLibraryScene {
    fn on_library_updated(&mut self, ctx: &mut Context) {
        self.load_songs(ctx);
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        use crate::gfx::prelude::*;

        if !self.loaded {
            self.load_songs(ctx);
        }

        if is_key_pressed(KeyCode::Escape) {
            return Some(NeothesiaEvent::Back);
        }

        self.pending_event.take()
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Library)
    }

    fn render(&mut self, ctx: &mut Context) {
        let (mx, my) = vmouse();
        let mouse_pressed = is_mouse_button_pressed(MouseButton::Left);
        let mouse_down = is_mouse_button_down(MouseButton::Left);

        use self::list_page::SongLibraryInteraction;

        match self.page.render(mx, my, mouse_pressed, mouse_down) {
            SongLibraryInteraction::SelectSong(entry) => {
                match midi_file::MidiFile::new(&entry.file_path) {
                    Ok(midi_file) => {
                        let mut song = Song::new(midi_file);
                        song.song_id = Some(entry.id);
                        song.path = Some(entry.file_path.clone());
                        self.pending_event = Some(NeothesiaEvent::ShowSongSelected { song, entry });
                    }
                    Err(e) => {
                        log::error!("Failed to load song from {:?}: {}", entry.file_path, e);
                    }
                }
            }
            SongLibraryInteraction::Navigate(ev) => {
                self.pending_event = Some(ev);
            }
            SongLibraryInteraction::ClearFilter => self.clear_query(ctx),
            SongLibraryInteraction::None => {}
        }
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
mod query_tests {
    use super::*;

    #[test]
    fn a_blank_query_from_home_lists_everything() {
        let mut s = PlySongLibraryScene::new();
        s.set_query(Some("  ".into()));
        assert_eq!(s.query, None);
        s.set_query(Some("elise".into()));
        assert_eq!(s.query.as_deref(), Some("elise"));
        s.set_query(None);
        assert_eq!(s.query, None);
    }
}
