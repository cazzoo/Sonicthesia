//! The part of the My space tab that needs the app's context: keeping the view state up to
//! date and carrying out what the player chose.

use super::space::{
    CHECKOUT_OPENED, Dialog, Effect, Extra, Progress, Status, add_request, pickable, saved_ago,
    status,
};
use super::space_view::{SpaceAction, confirm_remove, dialogs};
use super::{CommunityScene, Next, Tab};
use crate::NeothesiaEvent;
use crate::community::{Request, download};
use crate::context::Context;
use crate::scene::settings::SettingsSection;
use crate::song_library::{FilterState, SongRepository, SortPreference};
use platform::time::{Duration, Instant};
use std::path::PathBuf;

/// How often the balance is read again while a checkout may be under way.
const BALANCE_EVERY: Duration = Duration::from_secs(10);

const MIDI_LIMITS: platform::pick::Limits = &[
    ("mid", midi_file::MAX_FILE_BYTES),
    ("midi", midi_file::MAX_FILE_BYTES),
];

/// What the scene keeps for the tab, besides what it draws.
#[derive(Default)]
pub(super) struct SpaceHost {
    /// The space and the devices were asked for since the tab was opened.
    pub asked: bool,
    /// What the library and the progression say has to be read again.
    pub stale: bool,
    seen_synced: Option<i64>,
    /// The song page to open.
    open: Option<PathBuf>,
    /// The file chooser, while the player is in it.
    choosing: Option<platform::dialog::Picking>,
    /// A file chosen from disk, kept here once the space has taken it.
    picked: Option<Picked>,
    pub event: Option<NeothesiaEvent>,
    last_balance: Option<Instant>,
}

struct Picked {
    bytes: Vec<u8>,
    title: String,
    composer: String,
}

impl CommunityScene {
    pub(super) fn space_effects(&mut self, ctx: &mut Context, effects: Vec<Effect>) {
        for effect in effects {
            match effect {
                Effect::Send(r) => ctx.community.submit(r),
                Effect::Toast(line) => ctx.toast.show(line),
                Effect::Open(path) => self.space_host.open = Some(path),
                Effect::Browse(url) => {
                    let line = match platform::open_url(&url) {
                        Ok(()) => CHECKOUT_OPENED,
                        Err(_) => "Could not open your browser",
                    };
                    ctx.toast.show(line.to_string());
                }
            }
        }
    }

    /// Call from `update`, after the worker's answers were applied.
    pub(super) fn space_update(&mut self, ctx: &mut Context) -> Option<NeothesiaEvent> {
        if self.tab != Tab::Space {
            return self.space_host.event.take();
        }
        let signed_in = ctx.community.account.is_some() || ctx.community.has_key;
        let synced = ctx.community.space.last_synced;
        // Ask afresh for the next account.
        self.space_host.asked &= signed_in;
        if signed_in && (!self.space_host.asked || synced != self.space_host.seen_synced) {
            self.space_host.asked = true;
            self.space_host.seen_synced = synced;
            self.space_host.stale = true;
            ctx.community.submit(Request::SpaceInfo);
            ctx.community.submit(Request::Devices);
        }
        if matches!(self.ui.space.dialog, Some(Dialog::Full { .. }))
            && self
                .space_host
                .last_balance
                .is_none_or(|t| t.elapsed() >= BALANCE_EVERY)
        {
            self.space_host.last_balance = Some(Instant::now());
            ctx.community.submit(Request::SpaceInfo);
        }
        self.take_chosen_file(ctx);
        self.keep_picked_file(ctx);

        let space = &ctx.community.space;
        let state = &mut self.ui.space;
        state.signed_in = signed_in;
        if state.info != space.info {
            state.info = space.info.clone();
            self.space_host.stale = true;
        }
        if state.local != space.local {
            state.local = space.local.clone();
            self.space_host.stale = true;
        }
        let sync_on = ctx.config.sync_space() == Some(true);
        state.sync_off = signed_in && !sync_on;
        let now_status = status(
            sync_on,
            space.syncing(),
            space.last_synced,
            space.last_error.as_ref(),
            state.offline,
        );
        state.status = Some(now_status);
        state.now = chrono::Utc::now().timestamp();
        state.downloads_left = space.downloads_left();
        state.saved_ok = now_status == Status::Saved;
        state.saved = match space.last_synced {
            Some(at) if state.saved_ok => saved_ago(at, state.now),
            _ => now_status.header().to_string(),
        };
        if std::mem::take(&mut self.space_host.stale) {
            self.read_local(ctx);
        }

        if let Some(path) = self.space_host.open.take() {
            return self.open_song(ctx, &path);
        }
        self.space_host.event.take()
    }

    fn open_song(&mut self, ctx: &mut Context, path: &std::path::Path) -> Option<NeothesiaEvent> {
        let repo = &ctx.song_library_db;
        let event = crate::song_library::results::resolve_song_id(repo, path)
            .ok()
            .and_then(|id| repo.get_song(id).ok().flatten())
            .and_then(|entry| crate::scene::library::open_event(&entry));
        match event {
            // Back returns to this tab.
            Some(_) => ctx.community.space.reopen = true,
            None => ctx.toast.show("Couldn't open that song".to_string()),
        }
        event
    }

    /// What the library and the progression know about the songs here.
    fn read_local(&mut self, ctx: &mut Context) {
        let recordings = crate::create::store::recordings_dir();
        let db = &ctx.song_library_db;
        self.ui.space.extras = self
            .ui
            .space
            .local
            .iter()
            .map(|(sha, path)| {
                let best = db
                    .find_song_id_by_path(path)
                    .ok()
                    .flatten()
                    .and_then(|id| db.get_song(id).ok().flatten())
                    .and_then(|e| e.best_score)
                    .map(|b| b.round().clamp(0.0, 100.0) as u8);
                let recording = recordings
                    .as_deref()
                    .is_some_and(|d| crate::create::store::is_recording(path, d));
                (sha.clone(), Extra { recording, best })
            })
            .collect();

        ctx.fresh_progress();
        let snapshot = ctx.progress.as_ref().map(|e| e.snapshot());
        let yours = Default::default();
        let courses_under_way = crate::scene::courses::load_all_courses()
            .iter()
            .filter(|course| {
                let progress = ctx
                    .song_library_db
                    .lesson_progress(&course.id)
                    .unwrap_or_default();
                let card = crate::scene::learn::data::course_card(course, &progress, &yours);
                card.done > 0 && card.done < card.lessons
            })
            .count();
        self.ui.space.progress = Progress {
            level: snapshot.as_ref().map_or(1, |s| s.level),
            songs_played: snapshot.as_ref().map_or(0, |s| s.totals.songs.into()),
            courses_under_way,
        };
    }

    /// A file added from disk is copied among the songs of this computer once the space has
    /// it, so it shows as here and in the library.
    fn keep_picked_file(&mut self, ctx: &mut Context) {
        let Some(picked) = &self.space_host.picked else {
            return;
        };
        let sha = community_proto::ids::song_id(&picked.bytes);
        let space = &ctx.community.space;
        if !space
            .info
            .as_ref()
            .is_some_and(|i| i.songs.iter().any(|s| s.id == sha))
        {
            return;
        }
        if !space.local.contains_key(&sha)
            && let Some(dir) = download::community_songs_dir()
        {
            let kept = download::save_song_title(&dir, &sha, &picked.title, &picked.composer)
                .and_then(|()| download::install_song_in(&dir, &picked.bytes));
            match kept {
                Ok(path) => {
                    ctx.community.space.local.insert(sha, path);
                    ctx.rescan_library();
                    ctx.quiet_scan = true;
                }
                Err(e) => log::warn!("could not keep a copy of the added song: {e}"),
            }
        }
        self.space_host.picked = None;
    }

    pub(super) fn space_action(&mut self, ctx: &mut Context, action: SpaceAction) {
        let state = &mut self.ui.space;
        let mut effects = Vec::new();
        match action {
            SpaceAction::Segment(catalogue) => {
                state.catalogue = catalogue;
                state.removing = false;
            }
            SpaceAction::Add => {
                if state.is_full() {
                    self.space_host.last_balance = Some(Instant::now());
                    effects = state.open_full();
                } else {
                    let entries = ctx
                        .song_library_db
                        .list_songs(&SortPreference::default(), &FilterState::default())
                        .unwrap_or_else(|e| {
                            log::warn!("Could not read the song library: {e}");
                            Vec::new()
                        });
                    state.dialog = Some(Dialog::add(pickable(&entries, &state.local)));
                }
            }
            SpaceAction::Open(sha) => effects.extend(state.open_song(sha)),
            SpaceAction::Download(sha) => {
                effects.extend(state.download(sha, false).map(Effect::Send))
            }
            SpaceAction::AskRemove(sha) => confirm_remove(state, &mut self.ui.overlays, sha),
            SpaceAction::Remove(sha) => effects.push(Effect::Send(Request::SpaceRemove(sha))),
            SpaceAction::Done => state.removing = false,
            SpaceAction::TurnOn => {
                ctx.config.set_sync_space(Some(true));
                ctx.config.save();
                ctx.community.sync_now();
            }
            SpaceAction::CreateAccount => self.request_account_then(ctx, Next::SignIn),
            SpaceAction::GetSpaceBack => {
                self.space_host.event = Some(NeothesiaEvent::ShowGetSpaceBack)
            }
            SpaceAction::LinkDevice => {
                self.space_host.event = Some(NeothesiaEvent::ShowSettingsSection(
                    SettingsSection::Community,
                ))
            }
            SpaceAction::Retry => {
                self.space_host.asked = false;
                state.error = None;
                ctx.community.sync_now();
            }
            SpaceAction::BuyPlaces => effects.extend(state.buy().map(Effect::Send)),
            SpaceAction::Choose => {
                state.dialog = None;
                state.removing = true;
                state.catalogue = false;
            }
            SpaceAction::NotNow | SpaceAction::CloseDialog => state.dialog = None,
            SpaceAction::BuyCredits => match state.packs() {
                [only] => effects.push(Effect::Send(Request::Checkout(only.id.clone()))),
                _ => {
                    if let Some(Dialog::Full { packs_open }) = &mut state.dialog {
                        *packs_open = !*packs_open;
                    }
                }
            },
            SpaceAction::Pack(id) => effects.push(Effect::Send(Request::Checkout(id))),
            SpaceAction::Pick(i) => {
                if let Some(Dialog::Add { songs, .. }) = &state.dialog
                    && let Some(song) = songs.get(i)
                {
                    effects.push(Effect::Send(add_request(
                        song.path.clone(),
                        &song.title,
                        &song.composer,
                    )));
                    effects.push(Effect::Toast("Adding to your space\u{2026}".to_string()));
                    state.dialog = None;
                }
            }
            SpaceAction::ChooseFile => self.choose_file(ctx),
        }
        self.space_effects(ctx, effects);
    }

    fn choose_file(&mut self, ctx: &mut Context) {
        let dialog = platform::dialog::FileDialog::new().add_filter("MIDI file", &["mid", "midi"]);
        self.space_host.choosing = Some(platform::dialog::ask_for_file(dialog, MIDI_LIMITS));
        self.take_chosen_file(ctx);
    }

    /// Sends the chosen file to the space, once there is one.
    fn take_chosen_file(&mut self, ctx: &mut Context) {
        let Some(picked) = self.space_host.choosing.as_ref().and_then(|p| p.poll()) else {
            return;
        };
        self.space_host.choosing = None;
        if !picked.refused.is_empty() {
            ctx.toast.show("Couldn't read the file".to_string());
        }
        let Some(path) = picked.files.into_iter().next() else {
            return;
        };
        let bytes = match platform::fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => {
                ctx.toast.show(format!("Couldn't read the file: {e}"));
                return;
            }
        };
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let (title, composer) = crate::song_library::models::split_title_composer(stem);
        let composer = composer.unwrap_or_default();
        ctx.community.submit(add_request(path, &title, &composer));
        ctx.toast.show("Adding to your space\u{2026}".to_string());
        self.space_host.picked = Some(Picked {
            bytes,
            title,
            composer,
        });
        self.ui.space.dialog = None;
    }

    /// The tab's dialogs; call after the page is drawn.
    pub(super) fn space_dialogs(&mut self, ctx: &mut Context) {
        if self.tab == Tab::Space
            && let Some(action) = dialogs(&mut self.ui.space)
        {
            self.space_action(ctx, action);
        }
    }
}
