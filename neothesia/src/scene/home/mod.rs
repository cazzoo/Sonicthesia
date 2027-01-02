//! Home: the start page and the root of the history.
//!
//! The page's data is gathered when it opens (and when the library changes), never per frame;
//! `render` only draws.

mod data;
mod view;
#[cfg(test)]
pub(crate) use view::snapshot::text_scale_shots;

use std::path::Path;
use std::time::Duration;

use crate::NeothesiaEvent;
use crate::common::{HandSelection, PlayMode, SessionConfig};
use crate::context::Context;
use crate::nav::Route;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::ui::shell::{SidebarItem, content_rect, shell_layout};
use data::{HomeData, HomeSources, LocalTime};
use view::{HomeAction, HomeUi};

pub struct HomeScene {
    data: HomeData,
    ui: HomeUi,
    pending: Option<HomeAction>,
}

impl HomeScene {
    pub fn new(ctx: &mut Context) -> Self {
        Self {
            data: Self::build(ctx),
            ui: HomeUi::new(),
            pending: None,
        }
    }

    fn build(ctx: &mut Context) -> HomeData {
        HomeData::build(&HomeSources::gather(ctx), &LocalTime::now())
    }
}

/// The song at `path`, loaded the way the Library loads one.
fn load_song(ctx: &Context, path: &Path) -> Option<crate::Song> {
    use crate::song_library::SongRepository;
    let file = match midi_file::MidiFile::new(path) {
        Ok(file) => file,
        Err(e) => {
            log::warn!("Home: could not open {}: {e}", path.display());
            return None;
        }
    };
    let mut song = crate::Song::new(file);
    song.path = Some(path.to_path_buf());
    ctx.song_library_db.apply_hand_roles(&mut song);
    song.song_id = ctx
        .song_library_db
        .find_song_id_by_path(path)
        .ok()
        .flatten();
    Some(song)
}

/// The song-details event for `song`. The app builds the page from the song itself, so the
/// entry only has to be well formed.
fn song_selected(song: crate::Song) -> NeothesiaEvent {
    let entry = crate::song_library::SongEntry {
        id: song.song_id.unwrap_or(0),
        file_path: song.path.clone().unwrap_or_default(),
        name: song.file.name.clone(),
        difficulty: 5,
        duration_secs: 0,
        track_count: song.file.tracks.len(),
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
    NeothesiaEvent::ShowSongSelected { song, entry }
}

/// Put the hand and mode the record was saved with back into the session, so a resumed song
/// plays the way it was left. Unknown text changes nothing.
pub(crate) fn apply_saved_session(
    session: &mut SessionConfig,
    hand: Option<&str>,
    mode: Option<&str>,
) {
    match hand.and_then(|h| h.split_whitespace().next()) {
        Some("Left") => session.hand_selection = HandSelection::Left,
        Some("Right") => session.hand_selection = HandSelection::Right,
        Some("Both") => session.hand_selection = HandSelection::Both,
        _ => {}
    }
    match mode {
        Some("Learn") => session.mode = PlayMode::Learn,
        Some("Practice") => session.mode = PlayMode::Practice,
        Some("Play") => session.mode = PlayMode::Play,
        _ => {}
    }
}

fn open_failed(ctx: &mut Context) -> Option<NeothesiaEvent> {
    ctx.toast.show("That song could not be opened.");
    None
}

/// What an action leads to. Loading a song reads a file, so it happens here on the click,
/// not in `render`.
fn event_for(ctx: &mut Context, action: HomeAction) -> Option<NeothesiaEvent> {
    match action {
        HomeAction::Resume {
            path,
            position_secs,
            hand,
            mode,
        } => {
            let Some(song) = load_song(ctx, &path) else {
                return open_failed(ctx);
            };
            apply_saved_session(&mut ctx.session, hand.as_deref(), mode.as_deref());
            // `new_resumed` keeps the song's own wait mode, so take it from the restored mode.
            let mut song = song;
            song.config.wait_mode = crate::common::PlaybackSettings::from(&ctx.session).wait_mode;
            ctx.resume_song = Some(song);
            ctx.resume_playback_time = Some(position_secs);
            ctx.resume_counted_from = None;
            Some(NeothesiaEvent::ResumeFromSettings)
        }
        HomeAction::OpenSong(path) => match load_song(ctx, &path) {
            Some(song) => Some(song_selected(song)),
            None => open_failed(ctx),
        },
        HomeAction::OpenLibrary(query) => {
            ctx.pending_library_query = query;
            Some(SidebarItem::Library.event())
        }
        HomeAction::FreePlay => Some(NeothesiaEvent::FreePlay(None)),
        HomeAction::StartPractice(queue) => {
            let mut queue = queue.into_iter();
            let (course_id, lesson_id) = queue.next()?;
            ctx.lesson = None;
            ctx.practice_run = true;
            ctx.practice_passed = false;
            ctx.practice_queue = queue.collect();
            ctx.practice_size = ctx.practice_queue.len() + 1;
            Some(NeothesiaEvent::StartLesson {
                course_id,
                lesson_id,
            })
        }
        HomeAction::ShowCourses => Some(NeothesiaEvent::ShowCourses),
        // On a computer songs come from folders, which Settings manages.
        HomeAction::AddSongs if platform::caps().folders => Some(NeothesiaEvent::ShowSettings),
        HomeAction::AddSongs => {
            ctx.add_song_source();
            None
        }
    }
}

impl PlyScene for HomeScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        let action = self.pending.take()?;
        event_for(ctx, action)
    }

    fn render(&mut self, _ctx: &mut Context) {
        let (w, _) = crate::gfx::virtual_size();
        let rail = shell_layout(w).rail;
        if let Some(action) = view::draw(&self.data, &mut self.ui, content_rect(), rail) {
            self.pending = Some(action);
        }
    }

    fn on_library_updated(&mut self, ctx: &mut Context) {
        self.data = Self::build(ctx);
    }

    fn route(&self) -> Option<Route> {
        Some(Route::Home)
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Home)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_hand_and_mode_come_back_into_the_session() {
        let mut s = SessionConfig::default();
        apply_saved_session(&mut s, Some("Left hand"), Some("Learn"));
        assert_eq!(s.hand_selection, HandSelection::Left);
        assert_eq!(s.mode, PlayMode::Learn);
        apply_saved_session(&mut s, Some("Both hands"), Some("Play"));
        assert_eq!(
            (s.hand_selection, s.mode),
            (HandSelection::Both, PlayMode::Play)
        );
        apply_saved_session(&mut s, Some("Right hand"), None);
        assert_eq!(s.hand_selection, HandSelection::Right);
        // Text it does not know changes nothing.
        apply_saved_session(&mut s, Some("Fancy"), Some("Wait mode"));
        assert_eq!(
            (s.hand_selection, s.mode),
            (HandSelection::Right, PlayMode::Play)
        );
    }
}
