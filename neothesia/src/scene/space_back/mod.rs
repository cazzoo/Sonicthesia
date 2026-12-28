//! "Get your space back": a link code or a recovery code joins this computer to an account,
//! then each part of the space is shown as it arrives. Full screen, no sidebar.

mod data;
mod view;

use std::time::Duration;

use crate::NeothesiaEvent;
use crate::community::{Op, Request, Response, space::default_device_name};
use crate::context::Context;
use crate::scene::PlyScene;
use crate::scene::ply_scene::SceneLayout;
use crate::scene::settings::SettingsSection;
use crate::ui::shell::content_rect;
use data::{Arrived, Problem, claim_problem};
use view::{Action, Stage, Ui, ViewModel};

pub struct SpaceBackScene {
    /// Reached from the welcome step of first run.
    first_run: bool,
    ui: Ui,
    claiming: bool,
    problem: Option<Problem>,
    /// Set once the code was taken.
    nickname: Option<String>,
    /// The computer was linked but could not write its key.
    key_unsaved: bool,
    /// The sync whose downloads have ended and whose songs were read again.
    read_for: Option<i64>,
    /// Reading the songs failed.
    songs_unread: bool,
    /// What has arrived, worked out in `update`.
    arrived: Arrived,
    /// The songs of the space as this computer has them have not been read since.
    awaiting_songs: bool,
    pending: Option<Action>,
}

impl SpaceBackScene {
    pub fn new(ctx: &mut Context, first_run: bool) -> Self {
        // So a profile that has an account says so.
        if ctx.community.has_key && ctx.community.account.is_none() {
            ctx.community.submit(Request::RefreshAccount);
        }
        Self {
            first_run,
            ui: Ui::default(),
            claiming: false,
            problem: None,
            nickname: None,
            key_unsaved: false,
            read_for: None,
            songs_unread: false,
            arrived: Arrived::default(),
            awaiting_songs: false,
            pending: None,
        }
    }

    fn take_answers(&mut self, ctx: &mut Context) {
        for response in ctx.community.poll_where(Response::is_space) {
            match response {
                response @ (Response::Linked { .. } | Response::Recovered(_)) => {
                    let (account, key_saved) = match response {
                        Response::Linked { account, key_saved } => (account, key_saved),
                        Response::Recovered(account) => (account, true),
                        _ => unreachable!("matched above"),
                    };
                    self.key_unsaved = !key_saved;
                    self.claiming = false;
                    self.problem = None;
                    self.nickname = Some(account.nickname);
                    self.read_songs(ctx);
                }
                Response::Space { .. } => {
                    self.awaiting_songs = false;
                    self.songs_unread = false;
                }
                Response::Failed {
                    op: Op::SpaceInfo, ..
                } => self.songs_unread = true,
                Response::Failed {
                    op: Op::Link,
                    error,
                } => {
                    self.claiming = false;
                    self.problem = Some(claim_problem(&error, self.ui.recovery));
                }
                _ => {}
            }
        }
    }

    fn read_songs(&mut self, ctx: &mut Context) {
        self.awaiting_songs = true;
        ctx.community.submit(Request::SpaceInfo);
    }

    /// Read the songs again once the downloads of a sync have ended: the downloads say
    /// nothing of where the files went.
    fn follow_downloads(&mut self, ctx: &mut Context) {
        let space = &ctx.community.space;
        if space.downloads_left() > 0 {
            self.read_for = None;
        } else if space.last_synced.is_some() && self.read_for != space.last_synced {
            self.read_for = space.last_synced;
            self.read_songs(ctx);
        }
    }

    fn work_out(&self, ctx: &mut Context) -> Arrived {
        ctx.fresh_progress();
        let level = ctx.progress.as_ref().map(|e| e.snapshot().level);
        let space = &ctx.community.space;
        let synced = space.last_synced.is_some();
        let songs = space.info.as_ref().map(|i| {
            let catalogue = i.songs.iter().filter(|s| s.from_catalogue).count();
            (i.songs.len() - catalogue, catalogue)
        });
        let courses_left = space.courses_left();
        let songs_left = space.downloads_left().saturating_sub(courses_left);
        let songs_missing = match &space.info {
            Some(i) if songs_left == 0 && !self.awaiting_songs => i
                .songs
                .iter()
                .filter(|s| !space.local.contains_key(&s.id))
                .count(),
            _ => 0,
        };
        Arrived {
            nickname: self.nickname.clone().unwrap_or_default(),
            synced,
            level,
            // Until the songs are read again, they are not known to be here.
            songs: songs.filter(|_| !self.awaiting_songs || songs_left > 0),
            songs_left,
            songs_missing,
            courses_left,
            failed: !space.syncing() && space.last_error.is_some(),
            songs_unread: self.songs_unread,
            key_unsaved: self.key_unsaved,
        }
    }

    fn stage(&self, ctx: &Context) -> Stage {
        if self.nickname.is_some() {
            return Stage::Done(self.arrived.clone());
        }
        match &ctx.community.account {
            Some(a) if !self.claiming => Stage::HasAccount(a.nickname.clone()),
            _ => Stage::Ask {
                claiming: self.claiming,
                problem: self.problem.clone(),
            },
        }
    }

    fn leave(&self) -> NeothesiaEvent {
        if self.first_run {
            NeothesiaEvent::ShowFirstRun
        } else {
            NeothesiaEvent::Back
        }
    }
}

impl PlyScene for SpaceBackScene {
    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        self.take_answers(ctx);
        if self.nickname.is_some() {
            self.follow_downloads(ctx);
            self.arrived = self.work_out(ctx);
        }
        match self.pending.take()? {
            Action::Claim => {
                let code = self.ui.code_text();
                if !code.is_empty() && !self.claiming {
                    self.claiming = true;
                    self.problem = None;
                    ctx.community.submit(if self.ui.recovery {
                        Request::RestoreSpace(code)
                    } else {
                        Request::LinkClaim {
                            code,
                            name: default_device_name().to_string(),
                        }
                    });
                }
            }
            Action::SwitchField => {
                self.ui.switch_field();
                self.problem = None;
            }
            Action::Retry => {
                ctx.community.sync_now();
                self.read_songs(ctx);
            }
            Action::Back => return Some(self.leave()),
            Action::StartFresh => return Some(NeothesiaEvent::ContinueFirstRun),
            Action::OpenSettings => {
                return Some(NeothesiaEvent::ShowSettingsSection(
                    SettingsSection::Community,
                ));
            }
            Action::SetUpKeyboard => {
                return Some(if self.first_run {
                    NeothesiaEvent::ContinueFirstRun
                } else {
                    NeothesiaEvent::ShowSettingsSection(SettingsSection::Devices)
                });
            }
            Action::Done => return Some(NeothesiaEvent::Back),
        }
        None
    }

    fn render(&mut self, ctx: &mut Context) {
        let vm = ViewModel {
            first_run: self.first_run,
            stage: self.stage(ctx),
        };
        if let Some(action) = view::draw(&mut self.ui, &vm, content_rect()) {
            self.pending = Some(action);
        }
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }
}
