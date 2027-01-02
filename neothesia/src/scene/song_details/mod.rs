//! Song details: a song's page, where the player chooses how to play it.
//!
//! The page's data is gathered when it opens, never per frame; `render` only draws.

pub mod data;
pub mod progress;
mod progress_card;
pub mod view;
#[cfg(test)]
pub(crate) use view::snapshot::text_scale_shots;

use std::sync::Arc;
use std::time::Duration;

use midi_file::HandMap;

use crate::NeothesiaEvent;
use crate::coach::bars::BarMap;
use crate::coach::recorder::KEEP_RUNS;
use crate::common::HandSelection;
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::leaderboard_panel::LeaderboardPanel;
use crate::scene::ply_scene::SceneLayout;
use crate::song::Song;
use crate::song_library::{SongEntry, SongRepository};
use crate::ui::shell::{SidebarItem, content_rect, shell_layout};
use community_proto::api::Scope;
use data::{
    Overflow, PlanState, SongDetailsData, TracksData, board_mode, local_runs, overflow_items,
    sync_visibility,
};
use progress::{ProgressView, progress_view};
use view::{DetailsUi, HandChange, SideData};

/// What the player asked for in `render`, carried out in `update`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pending {
    Back,
    Start,
    Resume,
    Overflow(Overflow),
    /// A Leaderboard tab was picked.
    BoardScope(Scope),
    SignIn,
    /// "Step by step" on this passage of the Progress tab.
    Drill(usize),
    /// A track's hand was changed, or all were reset.
    Hands(HandChange),
}

pub struct PlySongSelectedScene {
    song: Song,
    data: SongDetailsData,
    section: view::SectionData,
    plan: PlanState,
    pending: Option<Pending>,
    /// The Tracks and Leaderboard cards' data. The leaderboard is polled here.
    side: SideData,
    leaderboard_opened: bool,
    ui: DetailsUi,
    /// The page Back leads to, for the Back link.
    back_label: &'static str,
    overflow: Vec<Overflow>,
    /// The song's file, for the overflow actions.
    file: std::path::PathBuf,
}

/// The library entry of `song`, from the database; a plain entry built from the file when the
/// song is not in the library (opened from a path, say).
pub fn load_entry(repo: &impl SongRepository, song: &Song) -> SongEntry {
    let id = song.song_id.or_else(|| {
        song.path
            .as_deref()
            .and_then(|p| repo.find_song_id_by_path(p).ok().flatten())
    });
    id.and_then(|id| repo.get_song(id).ok().flatten())
        .unwrap_or_else(|| fallback_entry(song))
}

/// The Progress tab's data, from the song's kept runs.
fn load_progress(
    db: &crate::song_library::SongLibraryDatabase,
    song: &Song,
    bars: &BarMap,
) -> ProgressView {
    let Some(path) = &song.path else {
        return ProgressView::Locked { runs: 0 };
    };
    let runs = db
        .recent_runs(&path.to_string_lossy(), KEEP_RUNS)
        .unwrap_or_else(|e| {
            log::warn!("Could not read runs: {e}");
            Vec::new()
        });
    progress_view(&runs, bars)
}

/// Give the tracks of `song` the hands `change` asks for, at once, and keep them for the next
/// time (roles equal to the detected ones are not kept).
fn change_hands(
    db: &crate::song_library::SongLibraryDatabase,
    song: &mut Song,
    tracks: &mut TracksData,
    plan: &mut PlanState,
    change: HandChange,
) {
    let roles = match change {
        HandChange::Reset => tracks.detected.clone(),
        HandChange::Role(track_id, role) => {
            let mut roles = tracks.hands.roles().to_vec();
            let Some(slot) = roles.get_mut(track_id) else {
                return;
            };
            *slot = role;
            roles
        }
    };
    song.hands = Arc::new(HandMap::with_roles(&song.file, &roles));
    tracks.hands = song.hands.clone();
    // A hand no track is left in is not offered.
    if !song.hands.has_both_hands() {
        plan.hands = HandSelection::Both;
    }
    tracks.show_tracks_you_play(plan.hands);
    sync_visibility(&mut song.config, tracks);
    if let Some(path) = &song.path {
        let kept = if tracks.changed() {
            db.save_track_roles(path, song.hands.roles())
        } else {
            db.clear_track_roles(path)
        };
        if let Err(e) = kept {
            log::warn!("Could not keep the hands of {}: {e}", path.display());
        }
    }
}

/// The event that drills passage `i` of the Progress tab.
fn drill_event(song: &Song, progress: &ProgressView, i: usize) -> Option<NeothesiaEvent> {
    Some(NeothesiaEvent::StartDrill {
        // Passages only exist for a song with a file.
        song_path: song.path.clone()?,
        section: progress.passages().get(i)?.section.clone(),
    })
}

fn fallback_entry(song: &Song) -> SongEntry {
    let seconds = song
        .file
        .tracks
        .iter()
        .filter_map(|t| t.notes.last())
        .map(|n| (n.start + n.duration).as_secs_f32())
        .fold(0.0_f32, f32::max);
    SongEntry {
        id: song.song_id.unwrap_or(0),
        file_path: song.path.clone().unwrap_or_default(),
        name: song.file.name.clone(),
        difficulty: 0,
        duration_secs: seconds.round() as u32,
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
    }
}

impl PlySongSelectedScene {
    pub fn new(mut song: Song, ctx: &mut Context) -> Self {
        // Every way to this page passes here: the player's own hands apply.
        ctx.song_library_db.apply_hand_roles(&mut song);
        let entry = load_entry(&ctx.song_library_db, &song);
        let bars = BarMap::from_file(&song.file);
        let resume = ctx.progress.as_ref().and_then(|e| e.load_resume());
        let data = SongDetailsData::build(&entry, &song, resume.as_ref(), &bars);
        let section = view::SectionData::new(&song.file, bars);
        let file = entry.file_path.clone();
        // The player's own best runs, read once for the local board and the signed-out line.
        let scores = if entry.id > 0 {
            ctx.song_library_db
                .get_high_scores(entry.id, 20)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        let side = SideData {
            tracks: TracksData::new(&song),
            board_mode: board_mode(
                crate::community::server_url::server_url().is_some(),
                ctx.community.account.is_some(),
            ),
            runs: local_runs(&scores),
            panel: None,
            progress: load_progress(&ctx.song_library_db, &song, &section.bars),
        };
        let own = crate::create::store::recordings_dir()
            .is_some_and(|dir| crate::create::store::is_recording(&file, &dir));
        let mut overflow = overflow_items(
            crate::community::server_url::server_url().is_some(),
            // A private song of the space is the player's own, wherever its file is.
            crate::community::local::is_community_file(&file)
                && !ctx.community.space.is_private_song(&file),
            own,
        );
        if crate::added_songs::is_added(&file) {
            overflow.push(Overflow::Remove);
        }
        let song_has_both_hands = song.hands.has_both_hands();
        Self {
            song,
            data,
            section,
            plan: PlanState::new(ctx.session.mode)
                .keeping_hands(ctx.session.hand_selection, song_has_both_hands),
            pending: None,
            side,
            leaderboard_opened: false,
            ui: DetailsUi::default(),
            back_label: "Library",
            overflow,
            file,
        }
    }

    /// Open the leaderboard once, and take the worker's answers for it.
    fn update_leaderboard(&mut self, ctx: &mut Context) {
        use crate::community::Response;
        if !self.leaderboard_opened {
            self.leaderboard_opened = true;
            if let (Some(path), true) = (
                &self.song.path,
                crate::community::server_url::server_url().is_some(),
            ) {
                let panel = LeaderboardPanel::new(path.clone(), ctx.community.account.is_some());
                if let Some(req) = panel.request() {
                    ctx.community.submit(req);
                }
                self.side.panel = Some(panel);
            }
        }
        self.side.board_mode = board_mode(
            crate::community::server_url::server_url().is_some(),
            ctx.community.account.is_some(),
        );
        let Some(panel) = self.side.panel.as_mut() else {
            return;
        };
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

    /// Resume where the record left off, in the hand and mode it was saved with.
    fn resume_event(&self, ctx: &mut Context) -> Option<NeothesiaEvent> {
        let info = self.data.resume.as_ref()?;
        let record = ctx.progress.as_ref().and_then(|e| e.load_resume());
        let (hand, mode) = record
            .as_ref()
            .map_or((None, None), |r| (r.hand.clone(), r.mode.clone()));
        crate::scene::home::apply_saved_session(&mut ctx.session, hand.as_deref(), mode.as_deref());
        let mut song = self.song.clone();
        // `new_resumed` keeps the song's own wait mode, so take it from the restored mode.
        song.config.wait_mode = crate::common::PlaybackSettings::from(&ctx.session).wait_mode;
        ctx.resume_song = Some(song);
        ctx.resume_playback_time = Some(info.position_secs);
        ctx.resume_counted_from = None;
        Some(NeothesiaEvent::ResumeFromSettings)
    }
}

impl PlyScene for PlySongSelectedScene {
    /// The scores, runs and resume point a sync may have brought.
    fn on_data_changed(&mut self, ctx: &mut Context) {
        let entry = load_entry(&ctx.song_library_db, &self.song);
        let resume = ctx.progress.as_ref().and_then(|e| e.load_resume());
        self.data = SongDetailsData::build(&entry, &self.song, resume.as_ref(), &self.section.bars);
        let scores = if entry.id > 0 {
            ctx.song_library_db
                .get_high_scores(entry.id, 20)
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        self.side.runs = local_runs(&scores);
        self.side.progress = load_progress(&ctx.song_library_db, &self.song, &self.section.bars);
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        self.update_leaderboard(ctx);
        // The visibility toggles of the Tracks card go to the song that gets played.
        self.side.tracks.show_tracks_you_play(self.plan.hands);
        sync_visibility(&mut self.song.config, &self.side.tracks);
        match self.pending.take()? {
            Pending::Back => Some(NeothesiaEvent::Back),
            Pending::Start => Some(NeothesiaEvent::StartSession {
                song: self.song.clone(),
                config: self.plan.session(&ctx.session),
                loop_secs: self.plan.loop_secs(&self.section.bars),
            }),
            Pending::Resume => self.resume_event(ctx),
            Pending::BoardScope(scope) => {
                if let Some(req) = self.side.panel.as_mut().and_then(|p| p.select(scope)) {
                    ctx.community.submit(req);
                }
                None
            }
            Pending::SignIn => Some(NeothesiaEvent::ShowCommunity),
            Pending::Drill(i) => drill_event(&self.song, &self.side.progress, i),
            Pending::Hands(change) => {
                change_hands(
                    &ctx.song_library_db,
                    &mut self.song,
                    &mut self.side.tracks,
                    &mut self.plan,
                    change,
                );
                None
            }
            Pending::Overflow(Overflow::Share) => Some(NeothesiaEvent::ShareToCommunity(
                crate::community::share::ShareTarget::Song(self.file.clone()),
            )),
            Pending::Overflow(Overflow::EditRecording) => Some(NeothesiaEvent::ShowCreate {
                open: Some(self.file.clone()),
            }),
            Pending::Overflow(Overflow::Remove) => match ctx.remove_added_song(&self.file) {
                Ok(()) => {
                    ctx.toast.show("Song removed".to_string());
                    Some(NeothesiaEvent::Back)
                }
                Err(e) => {
                    ctx.toast.error(format!("Couldn't remove the song: {e}"));
                    None
                }
            },
        }
    }

    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Song(Box::new(self.song.clone())))
    }

    fn set_back_label(&mut self, label: &'static str) {
        self.back_label = label;
    }

    fn set_loop_bars(&mut self, bars: (u32, u32)) {
        self.plan.set_loop(bars, self.section.total());
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::Shell(SidebarItem::Library)
    }

    fn render(&mut self, ctx: &mut Context) {
        let (w, _) = crate::gfx::virtual_size();
        let rail = shell_layout(w).rail;
        let summary = self.plan.summary();
        let out = view::draw(
            &mut self.ui,
            &self.data,
            &mut self.plan,
            &self.section,
            &summary,
            self.back_label,
            &self.overflow,
            &mut ctx.images,
            content_rect(),
            rail,
            &mut self.side,
        );
        if let Some(scope) = out.board_scope {
            self.pending = Some(Pending::BoardScope(scope));
        } else if out.sign_in {
            self.pending = Some(Pending::SignIn);
        } else if let Some(change) = out.hands {
            self.pending = Some(Pending::Hands(change));
        } else if let Some(i) = out.drill {
            self.pending = Some(Pending::Drill(i));
        } else if let Some(item) = out.overflow {
            self.pending = Some(Pending::Overflow(item));
        } else if out.back {
            self.pending = Some(Pending::Back);
        } else if out.resume {
            self.pending = Some(Pending::Resume);
        } else if out.start {
            self.pending = Some(Pending::Start);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::song_details::data::tests::{entry, song};
    use crate::song_library::SqliteSongRepository;
    use crate::song_library::models::SongMetadata;

    fn repo() -> (tempfile::TempDir, SqliteSongRepository) {
        let dir = tempfile::tempdir().unwrap();
        let repo = SqliteSongRepository::new(dir.path().join("library.db")).unwrap();
        (dir, repo)
    }

    fn metadata() -> SongMetadata {
        SongMetadata {
            name: "Prelude in C major".into(),
            duration_secs: 140,
            track_count: 2,
            note_count: 400,
            tempo_changes: 1,
            genre: None,
            labels: Vec::new(),
            composer: Some("Johann Sebastian Bach".into()),
            cover_path: None,
        }
    }

    #[test]
    fn the_entry_comes_from_the_database_by_id_or_path() {
        let (_dir, repo) = repo();
        let path = std::path::Path::new("/music/Prelude in C major.mid");
        let id = repo.upsert_song(&metadata(), path).unwrap();

        let mut by_path = song();
        by_path.path = Some(path.to_path_buf());
        let e = load_entry(&repo, &by_path);
        assert_eq!(
            (e.id, e.name.as_str(), e.duration_secs),
            (id, "Prelude in C major", 140)
        );
        assert_eq!(e.composer.as_deref(), Some("Johann Sebastian Bach"));

        let mut by_id = song();
        by_id.song_id = Some(id);
        by_id.path = None;
        assert_eq!(load_entry(&repo, &by_id).name, "Prelude in C major");
    }

    #[test]
    fn the_drill_event_names_the_song_and_the_passage() {
        let (_dir, repo) = repo();
        let mut s = song();
        let bars = BarMap::from_file(&s.file);
        s.path = None;
        assert_eq!(
            load_progress(&repo, &s, &bars),
            ProgressView::Locked { runs: 0 }
        );
        s.path = Some("/music/t.mid".into());
        let view = view::tests::tricky(3);
        assert!(matches!(
            drill_event(&s, &view, 1),
            Some(NeothesiaEvent::StartDrill { song_path, section })
                if song_path == std::path::Path::new("/music/t.mid") && section.first_bar == 24
        ));
        assert!(drill_event(&s, &view, 3).is_none());
    }

    #[test]
    fn a_changed_hand_applies_at_once_is_kept_and_can_be_reset() {
        use midi_file::TrackRole::{Auto, Left, Right};
        let (dir, repo) = repo();
        let mut s = song();
        s.file = data::tests::violin_file();
        s.hands = Arc::new(HandMap::detect(&s.file));
        s.path = Some("/music/Violins.mid".into());
        let mut tracks = TracksData::new(&s);
        let mut plan = PlanState::new(crate::common::PlayMode::Learn);
        plan.hands = HandSelection::Left;
        assert!(!tracks.changed());

        let change = |s: &mut Song, tracks: &mut TracksData, plan: &mut PlanState, c| {
            change_hands(&repo, s, tracks, plan, c)
        };
        // The violins become the left hand.
        change(&mut s, &mut tracks, &mut plan, HandChange::Role(2, Left));
        assert_eq!(s.hands.roles(), [Right, Left, Left]);
        assert!(tracks.changed() && tracks.hands == s.hands);
        assert_eq!(plan.hands, HandSelection::Left, "still both hands");

        // Loading the song again gives the same hands.
        let again = SqliteSongRepository::new(dir.path().join("library.db")).unwrap();
        let mut loaded = s.clone();
        loaded.hands = Arc::new(HandMap::detect(&loaded.file));
        again.apply_hand_roles(&mut loaded);
        assert_eq!(loaded.hands.roles(), [Right, Left, Left]);

        // Without a left hand, no hand is chosen.
        change(&mut s, &mut tracks, &mut plan, HandChange::Role(1, Auto));
        change(&mut s, &mut tracks, &mut plan, HandChange::Role(2, Auto));
        assert!(!tracks.show_hands());
        assert_eq!(plan.hands, HandSelection::Both);
        assert!(tracks.only_hand_track(0) && !tracks.only_hand_track(1));

        change(&mut s, &mut tracks, &mut plan, HandChange::Reset);
        assert_eq!(s.hands.roles(), [Right, Left, Auto]);
        assert!(!tracks.changed());
        assert_eq!(repo.track_roles(s.path.as_deref().unwrap()), None);
    }

    #[test]
    fn a_song_outside_the_library_gets_a_plain_entry() {
        let (_dir, repo) = repo();
        let s = song();
        let e = load_entry(&repo, &s);
        assert_eq!(e.id, 0);
        assert_eq!(e.name, s.file.name);
        assert_eq!(e.track_count, s.file.tracks.len());
        assert!(e.duration_secs > 0);
        assert_eq!(e.play_count, 0);
        // The fixture entry is not what a missing song falls back to.
        assert_ne!(e.name, entry().name);
    }
}
