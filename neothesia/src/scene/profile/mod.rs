//! Profile: level, streak calendar, challenges and totals.
//!
//! The page state is a pure [`data::ProfileView`], built from the progress snapshot when the
//! scene opens (and again after a swap); `render` only draws it.

pub mod data;
pub mod view;

use std::time::Duration;

use chrono::Datelike;

use crate::NeothesiaEvent;
use crate::community::{Request, Response};
use crate::context::Context;
use crate::progress::engine::ProfileSnapshot;
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::shell::{SidebarItem, content_rect};
use data::ProfileView;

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
        };
        scene.rebuild();
        scene
    }

    fn rebuild(&mut self) {
        self.view = self
            .snap
            .as_ref()
            .map(|s| ProfileView::build(s, self.nickname.as_deref(), self.following, today_weekday()));
    }
}

impl PlyScene for ProfileScene {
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
        std::mem::take(&mut self.community).then_some(NeothesiaEvent::ShowCommunity)
    }

    fn render(&mut self, _ctx: &mut Context) {
        let content = content_rect();
        match &self.view {
            Some(v) => {
                let out = view::draw(v, content);
                self.swap = out.swap.or(self.swap);
                self.community |= out.community;
            }
            None => view::draw_unavailable(content),
        }
    }
}
