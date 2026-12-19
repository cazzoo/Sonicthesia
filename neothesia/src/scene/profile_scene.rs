//! Profile screen: level, streak, 12-week calendar, challenges, achievements and totals.

use crate::NeothesiaEvent;
use crate::context::Context;
use crate::progress::achievements::AchGroup;
use crate::progress::engine::ProfileSnapshot;
use crate::progress::toasts::challenge_title;
use crate::scene::courses::ui;
use crate::scene::ply_fonts;
use crate::scene::ply_scene::PlyScene;
use crate::ui::components::{Header, NavItem};
use crate::virtual_resolution::{vh, vmouse, vw};
use crate::gfx::prelude::*;
use neothesia_core::design::colors;
use crate::community::{Op, Request, Response};
use community_proto::api::{FeedItem, PlayerSummary};
use std::time::Duration;

const LEFT: f32 = 80.0;

pub struct ProfileScene {
    snap: Option<ProfileSnapshot>,
    scroll: f32,
    pending: Option<NeothesiaEvent>,
    header: Header,
    /// Who the player follows and what they did lately (loaded when there is an account).
    following: Vec<PlayerSummary>,
    feed: Vec<FeedItem>,
}

impl ProfileScene {
    pub fn new(ctx: &mut Context) -> Self {
        ctx.progress_touch();
        if community_enabled(ctx) {
            ctx.community.submit(Request::Following);
            ctx.community.submit(Request::Feed);
        }
        Self {
            snap: ctx.progress.as_ref().map(|e| e.snapshot()),
            scroll: 0.0,
            pending: None,
            header: Header::for_page(NavItem::Profile),
            following: Vec::new(),
            feed: Vec::new(),
        }
    }
}

/// Following and the feed need a server in the build and an account.
fn community_enabled(ctx: &Context) -> bool {
    crate::community::server_url::server_url().is_some() && ctx.community.account.is_some()
}

/// "just now", "5 min ago", "3 h ago", "2 d ago".
pub fn relative_time(now: i64, then: i64) -> String {
    let secs = (now - then).max(0);
    match secs {
        0..=59 => "just now".to_string(),
        60..=3599 => format!("{} min ago", secs / 60),
        3600..=86399 => format!("{} h ago", secs / 3600),
        _ => format!("{} d ago", secs / 86400),
    }
}

/// "<nick> beat <title> \u{2014} #<rank> \u{00b7} <time>".
pub fn feed_line(item: &FeedItem, now: i64) -> String {
    let title = item.song_title.as_deref().unwrap_or(crate::scene::community::players::UNKNOWN_SONG);
    format!(
        "{} beat {} \u{2014} #{} \u{00b7} {}",
        item.nickname,
        title,
        item.rank_at_time,
        relative_time(now, item.played_at)
    )
}

fn faded(c: (u8, u8, u8), alpha: f32) -> Color {
    let mut col = ui::rgb(c);
    col.a = alpha;
    col
}

fn bar(x: f32, y: f32, w: f32, h: f32, frac: f32, fill: (u8, u8, u8)) {
    draw_rectangle(x, y, w, h, ui::rgb(colors::SURFACE_CONTAINER_HIGHEST));
    draw_rectangle(x, y, w * frac.clamp(0.0, 1.0), h, ui::rgb(fill));
}

fn section_title(text: &str, y: f32) {
    ply_fonts::draw_headline(text, LEFT, y, 24.0, ui::rgb(colors::ON_SURFACE));
}

impl PlyScene for ProfileScene {
    fn route(&self) -> Option<crate::nav::Route> {
        Some(crate::nav::Route::Profile)
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        for response in ctx.community.poll_where(Response::is_profile) {
            match response {
                Response::FollowingList(v) => self.following = v,
                Response::FeedItems(v) => self.feed = v,
                Response::Failed { op: Op::Players, .. } => {}
                _ => {}
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            return Some(NeothesiaEvent::Back);
        }
        self.scroll = (self.scroll - mouse_wheel().1 * 40.0).max(0.0);
        self.pending.take()
    }

    fn render(&mut self, ctx: &mut Context) {
        clear_background(ui::rgb(colors::BACKGROUND));
        self.render_content(ctx);
        // Drawn last: scrolled content passes under it.
        let (mx, my) = vmouse();
        if let Some(nav) = self
            .header
            .render(mx, my, is_mouse_button_pressed(MouseButton::Left))
            .filter(|n| *n != NavItem::Profile)
        {
            self.pending = Some(nav.event(None));
        }
    }
}

impl ProfileScene {
    fn render_content(&mut self, ctx: &mut Context) {
        let input = ui::content_input();
        let Some(snap) = self.snap.clone() else {
            ui::title("Profile", LEFT, 80.0 + ui::BELOW_HEADER);
            ui::body("Progress could not be loaded.", LEFT, 130.0 + ui::BELOW_HEADER, 18.0);
            return;
        };

        let width = vw() - 2.0 * LEFT;
        let mut y = 80.0 + ui::BELOW_HEADER - self.scroll;

        ui::title("Profile", LEFT, y);
        y += 50.0;

        // Level
        ply_fonts::draw_headline(&format!("Level {}", snap.level), LEFT, y, 30.0, ui::rgb(colors::PRIMARY));
        y += 16.0;
        bar(LEFT, y, width, 14.0, snap.xp_into_level as f32 / snap.level_cost.max(1) as f32, colors::PRIMARY);
        y += 36.0;
        ui::body(
            &format!(
                "{} XP to level {}  \u{00b7}  {} XP in total",
                snap.level_cost - snap.xp_into_level,
                snap.level + 1,
                snap.total_xp
            ),
            LEFT,
            y,
            16.0,
        );
        y += 44.0;

        // Streak
        section_title("Streak", y);
        y += 32.0;
        let s = &snap.streak;
        ui::body(
            &format!(
                "{} {} \u{00b7} longest {} \u{00b7} freezes {}/2{}",
                s.current,
                if s.current == 1 { "day" } else { "days" },
                s.longest,
                s.freezes,
                if s.today_counted { " \u{00b7} today counted" } else { "" }
            ),
            LEFT,
            y,
            18.0,
        );
        y += 24.0;

        // Calendar: 12 weeks, oldest left; shade = minutes, counted days in the accent colour.
        let cell = 18.0;
        let gap = 4.0;
        for (i, d) in snap.calendar.iter().enumerate() {
            let (col, row) = (i / 7, i % 7);
            let cx = LEFT + col as f32 * (cell + gap);
            let cy = y + row as f32 * (cell + gap);
            let color = if d.counted {
                ui::rgb(colors::PRIMARY)
            } else if d.active_secs > 0.0 {
                faded(colors::SECONDARY, (0.25 + d.active_secs / 600.0).min(0.75))
            } else {
                ui::rgb(colors::SURFACE_CONTAINER_HIGH)
            };
            draw_rectangle(cx, cy, cell, cell, color);
        }
        y += 7.0 * (cell + gap) + 30.0;

        // Challenges
        section_title("Challenges", y);
        y += 36.0;
        let now = crate::progress::clock_now().0;
        let mut swap: Option<usize> = None;
        for (i, c) in snap.daily.iter().chain(snap.weekly.iter()).enumerate() {
            let is_weekly = c.weekly;
            draw_rectangle(LEFT, y, width, 64.0, ui::rgb(colors::SURFACE_CONTAINER));
            let title = format!("{}{}", if is_weekly { "Weekly: " } else { "" }, challenge_title(c));
            ply_fonts::draw_body(&title, LEFT + 16.0, y + 26.0, 18.0, ui::rgb(colors::ON_SURFACE));
            bar(
                LEFT + 16.0,
                y + 40.0,
                width - 260.0,
                10.0,
                c.progress as f32 / c.target.max(1) as f32,
                if c.done { colors::SECONDARY } else { colors::PRIMARY },
            );
            ui::body(
                &if c.done {
                    format!("Done  +{} XP", c.reward)
                } else {
                    format!("{}/{}  +{} XP", c.progress, c.target, c.reward)
                },
                LEFT + width - 220.0,
                y + 26.0,
                16.0,
            );
            if !is_weekly && !c.done && snap.swap_available
                && ui::button("Swap", LEFT + width - 100.0, y + 20.0, 84.0, 36.0, false, input)
            {
                swap = Some(i);
            }
            y += 74.0;
        }
        y += 10.0;

        // Achievements by group
        section_title("Achievements", y);
        y += 36.0;
        let cols = 3;
        let cw = (width - 2.0 * 16.0) / cols as f32;
        for group in AchGroup::ALL {
            ui::body(group.label(), LEFT, y, 16.0);
            y += 12.0;
            let items: Vec<_> = snap.achievements.iter().filter(|a| a.def.group == group).collect();
            for (n, a) in items.iter().enumerate() {
                let (col, row) = (n % cols, n / cols);
                let x = LEFT + col as f32 * (cw + 16.0);
                let ay = y + row as f32 * 70.0;
                let secret = a.def.hidden && !a.unlocked;
                let fill = if a.unlocked { colors::SURFACE_CONTAINER_HIGHEST } else { colors::SURFACE_CONTAINER };
                draw_rectangle(x, ay, cw, 62.0, ui::rgb(fill));
                if a.unlocked {
                    draw_rectangle(x, ay, 3.0, 62.0, ui::rgb(colors::PRIMARY));
                }
                let text_color = if a.unlocked { colors::ON_SURFACE } else { colors::ON_SURFACE_VARIANT };
                ply_fonts::draw_body(
                    if secret { "???" } else { a.def.name },
                    x + 14.0,
                    ay + 24.0,
                    18.0,
                    ui::rgb(text_color),
                );
                let line = if secret {
                    "Hidden".to_string()
                } else if let (false, Some((done, goal))) = (a.unlocked, a.progress) {
                    format!("{} \u{00b7} {done}/{goal}", a.def.description)
                } else {
                    a.def.description.to_string()
                };
                ui::body(&line, x + 14.0, ay + 48.0, 13.0);
            }
            y += (items.len().div_ceil(cols)) as f32 * 70.0 + 14.0;
        }

        // Totals
        section_title("Totals", y);
        y += 32.0;
        let t = &snap.totals;
        ui::body(
            &format!(
                "{} minutes played \u{00b7} {} notes hit \u{00b7} {} lessons finished \u{00b7} {} songs played",
                t.minutes, t.notes_hit, t.lessons, t.songs
            ),
            LEFT,
            y,
            18.0,
        );
        y += 60.0;

        if community_enabled(ctx) {
            section_title("Following", y);
            y += 36.0;
            if self.following.is_empty() {
                ui::body("You are not following anyone yet. Find players under Community.", LEFT, y, 16.0);
                y += 30.0;
            }
            for (n, f) in self.following.iter().take(20).enumerate() {
                let (col, row) = (n % 6, n / 6);
                let (bx, by) = (LEFT + col as f32 * 176.0, y + row as f32 * 44.0);
                if ui::button(&f.nickname, bx, by, 166.0, 36.0, false, input) {
                    self.pending = Some(NeothesiaEvent::ShowPlayer(f.nickname.clone()));
                }
            }
            y += self.following.len().min(20).div_ceil(6) as f32 * 44.0 + 24.0;

            section_title("Recent from people you follow", y);
            y += 34.0;
            let now = chrono::Utc::now().timestamp();
            if self.feed.is_empty() {
                ui::body("Nothing new in the last two weeks.", LEFT, y, 16.0);
                y += 30.0;
            }
            for item in &self.feed {
                ply_fonts::draw_body(&feed_line(item, now), LEFT, y, 16.0, ui::rgb(colors::ON_SURFACE));
                y += 26.0;
            }
            y += 30.0;
        }

        // Allow scrolling to the bottom of the content.
        let content_h = y + self.scroll;
        self.scroll = self.scroll.min((content_h - vh() + 40.0).max(0.0));

        if let Some(i) = swap
            && let Some(engine) = ctx.progress.as_mut()
        {
            let (ok, rewards) = engine.swap_challenge(i, now);
            if ok {
                self.snap = Some(engine.snapshot());
            }
            ctx.take_rewards(rewards);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_times_and_feed_line() {
        assert_eq!(relative_time(1000, 990), "just now");
        assert_eq!(relative_time(1000, 1000 - 5 * 60), "5 min ago");
        assert_eq!(relative_time(100_000, 100_000 - 3 * 3600), "3 h ago");
        assert_eq!(relative_time(1_000_000, 1_000_000 - 2 * 86400), "2 d ago");
        let item = FeedItem {
            nickname: "ann".into(),
            song_id: "x".into(),
            song_title: Some("Tune".into()),
            score: 10,
            rank_at_time: 2,
            played_at: 1000 - 120,
        };
        assert_eq!(feed_line(&item, 1000), "ann beat Tune \u{2014} #2 \u{00b7} 2 min ago");
        let unknown = FeedItem { song_title: None, ..item };
        assert!(feed_line(&unknown, 1000).contains("A song not on Community"));
    }
}
