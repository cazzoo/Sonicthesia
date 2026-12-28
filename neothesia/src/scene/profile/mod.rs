//! Profile: level, streak calendar, challenges and totals.
//!
//! The page state is a pure [`data::ProfileView`], built from the progress snapshot when the
//! scene opens (and again after a swap); `render` only draws it.

pub mod data;
pub mod view;
#[cfg(test)]
pub(crate) use view::tests::text_scale_shots;

use std::time::Duration;

use chrono::Datelike;

use crate::NeothesiaEvent;
use crate::community::{Request, Response};
use crate::context::Context;
use crate::progress::engine::ProfileSnapshot;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::song_library::SongRepository;
use crate::song_library::models::RecentRun;
use crate::ui::shell::{SidebarItem, content_rect};
use data::{PageState, ProfileView};

/// Recent runs read from the database: the most the page shows.
const RUNS_LOADED: usize = 6;

/// The Song details event for a run's song, or `None` when the song is no longer in the library
/// or its file cannot be read. Reads the file, so call it from `update`, never from `render`.
fn open_run_event(repo: &impl SongRepository, path: &std::path::Path) -> Option<NeothesiaEvent> {
    let id = repo.find_song_id_by_path(path).ok()??;
    let entry = repo.get_song(id).ok()??;
    crate::scene::library::open_event(&entry)
}

/// Following needs a server in the build and an account.
fn community_enabled(ctx: &Context) -> bool {
    crate::community::server_url::server_url().is_some() && ctx.community.account.is_some()
}

/// Today's row in the calendar (Monday = 0).
fn today_weekday() -> u8 {
    chrono::Local::now().weekday().num_days_from_monday() as u8
}

pub struct ProfileScene {
    snap: Option<ProfileSnapshot>,
    nickname: Option<String>,
    community_on: bool,
    /// How many players are followed; `None` until the server answers, and when community is off.
    following: Option<u32>,
    view: Option<ProfileView>,
    swap: Option<usize>,
    community: bool,
    runs: Vec<RecentRun>,
    now: i64,
    state: PageState,
    open_run: Option<usize>,
    library: bool,
}

fn recent_runs(ctx: &Context) -> Vec<RecentRun> {
    ctx.song_library_db
        .recent_runs_all(RUNS_LOADED)
        .map_err(|e| log::warn!("Profile: could not read recent runs: {e}"))
        .unwrap_or_default()
}

impl ProfileScene {
    pub fn new(ctx: &mut Context) -> Self {
        ctx.progress_touch();
        let enabled = community_enabled(ctx);
        if enabled {
            ctx.community.submit(Request::Following);
        }
        let mut scene = Self {
            snap: ctx.progress.as_ref().map(|e| e.snapshot()),
            community_on: enabled,
            nickname: ctx.community.account.as_ref().map(|a| a.nickname.clone()),
            following: None,
            view: None,
            swap: None,
            community: false,
            runs: recent_runs(ctx),
            now: crate::progress::clock_now().0,
            state: PageState::default(),
            open_run: None,
            library: false,
        };
        scene.rebuild();
        scene
    }

    fn rebuild(&mut self) {
        self.view = self.snap.as_ref().map(|s| {
            ProfileView::build(
                s,
                self.nickname.as_deref(),
                self.following,
                today_weekday(),
                &self.runs,
                self.now,
            )
        });
    }
}

impl PlyScene for ProfileScene {
    fn on_data_changed(&mut self, ctx: &mut Context) {
        self.snap = ctx.progress.as_ref().map(|e| e.snapshot());
        self.runs = recent_runs(ctx);
        self.rebuild();
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Profile)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Profile)
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        for response in ctx.community.poll_where(Response::is_profile) {
            if let Response::FollowingList(list) = response
                && self.community_on
            {
                self.following = Some(list.len() as u32);
                self.rebuild();
            }
        }
        if self.swap.is_some() {
            ctx.fresh_progress();
        }
        if let Some(i) = self.swap.take()
            && let Some(engine) = ctx.progress.as_mut()
        {
            let now = crate::progress::clock_now().0;
            let (ok, rewards) = engine.swap_challenge(i, now);
            if ok {
                self.snap = Some(engine.snapshot());
                self.rebuild();
            }
            ctx.take_rewards(rewards);
        }
        if let Some(i) = self.open_run.take() {
            let event = self
                .runs
                .get(i)
                .and_then(|r| open_run_event(&ctx.song_library_db, &r.path));
            if event.is_none() {
                ctx.toast.show("Couldn't open this song");
            }
            return event;
        }
        if std::mem::take(&mut self.library) {
            return Some(NeothesiaEvent::ShowSongLibrary(None));
        }
        std::mem::take(&mut self.community).then_some(NeothesiaEvent::ShowCommunity)
    }

    fn render(&mut self, _ctx: &mut Context) {
        let content = content_rect();
        match &self.view {
            Some(v) => {
                let out = view::draw(v, content, &mut self.state);
                self.swap = out.swap.or(self.swap);
                self.community |= out.community;
                self.library |= out.library;
                self.open_run = out.open_run.or(self.open_run);
            }
            None => view::draw_unavailable(content),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song_library::SqliteSongRepository;
    use crate::song_library::models::SongMetadata;

    fn repo_with_song(
        dir: &tempfile::TempDir,
        file: &str,
    ) -> (SqliteSongRepository, std::path::PathBuf) {
        let repo = SqliteSongRepository::new(dir.path().join("library.db")).unwrap();
        let path = dir.path().join(file);
        let metadata = SongMetadata {
            name: "Fur Elise".into(),
            duration_secs: 8,
            track_count: 1,
            note_count: 4,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: None,
            cover_path: None,
        };
        repo.upsert_song(&metadata, &path).unwrap();
        (repo, path)
    }

    #[test]
    fn a_run_opens_song_details_for_its_song() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, path) = repo_with_song(&dir, "Fur Elise.mid");
        std::fs::write(&path, crate::scene::song_details::data::test_midi_bytes()).unwrap();
        match open_run_event(&repo, &path) {
            Some(NeothesiaEvent::ShowSongSelected { song, entry }) => {
                assert_eq!(entry.name, "Fur Elise");
                assert_eq!(song.path.as_deref(), Some(path.as_path()));
                assert_eq!(song.song_id, Some(entry.id));
            }
            _ => panic!("expected ShowSongSelected"),
        }
    }

    #[test]
    fn a_deleted_song_or_file_opens_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let (repo, path) = repo_with_song(&dir, "Fur Elise.mid");
        // In the library, but the file is gone.
        assert!(open_run_event(&repo, &path).is_none());
        // Not in the library at all.
        assert!(open_run_event(&repo, &dir.path().join("Unknown.mid")).is_none());
    }
}
