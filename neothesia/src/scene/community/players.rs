//! The Players tab: search, follow and view a player's profile.

use crate::gfx::prelude::*;
use crate::scene::courses::ui;
use crate::scene::ply_fonts;
use crate::ui::components::TextField;
use community_proto::api::{BestSong, PlayerProfile, PlayerSummary};
use neothesia_core::design::colors;

pub const UNKNOWN_SONG: &str = "A song not on Community";

pub enum PlayersAction {
    Search(String),
    Open(String),
    Follow(String),
    Unfollow(String),
    /// Back from the profile to the results.
    CloseProfile,
    /// Back to browsing songs.
    Leave,
}

pub struct PlayersState {
    pub search: TextField,
    pub results: Vec<PlayerSummary>,
    pub loaded: bool,
    pub profile: Option<PlayerProfile>,
    pub error: Option<String>,
}

/// Title of a best song: the server's, else the local one (filled in by the worker), else a
/// placeholder.
pub fn song_title(b: &BestSong) -> String {
    b.song_title.clone().unwrap_or_else(|| UNKNOWN_SONG.to_string())
}

impl PlayersState {
    pub fn new() -> Self {
        Self {
            search: TextField::new(20, "Search players (press Enter)"),
            results: Vec::new(),
            loaded: false,
            profile: None,
            error: None,
        }
    }

    pub fn apply_results(&mut self, players: Vec<PlayerSummary>) {
        self.results = players;
        self.loaded = true;
        self.error = None;
    }

    pub fn apply_profile(&mut self, profile: PlayerProfile) {
        self.error = None;
        self.profile = Some(profile);
    }

    /// A follow or unfollow went through: update the row and the open profile.
    pub fn apply_followed(&mut self, nickname: &str, followed: bool) {
        for r in self.results.iter_mut().filter(|r| r.nickname == nickname) {
            r.followed = followed;
        }
        if let Some(p) = self.profile.as_mut().filter(|p| p.nickname == nickname)
            && p.followed != followed
        {
            p.followed = followed;
            p.followers = if followed { p.followers + 1 } else { p.followers.saturating_sub(1) };
        }
    }

    pub fn render(
        &mut self,
        left: f32,
        top: f32,
        input: (f32, f32, bool),
        signed_in: bool,
        own: Option<&str>,
    ) -> Option<PlayersAction> {
        let mut action = None;
        if ui::button("Back", left, top, 120.0, 44.0, false, input) {
            return Some(if self.profile.is_some() { PlayersAction::CloseProfile } else { PlayersAction::Leave });
        }
        if let Some(p) = self.profile.clone() {
            return self
                .render_profile(&p, left, top + 70.0, input, signed_in, own)
                .or(action);
        }
        if self.search.render(left + 140.0, top, 520.0, 44.0, input) {
            action = Some(PlayersAction::Search(self.search.text.trim().to_string()));
        }
        let mut y = top + 70.0;
        if let Some(e) = &self.error {
            ply_fonts::draw_body(e, left, y + 20.0, 20.0, ui::rgb(colors::ERROR));
            y += 40.0;
        } else if self.loaded && self.results.is_empty() {
            ui::body("No players found.", left, y + 20.0, 20.0);
        }
        for r in self.results.iter().take(20) {
            let hovered = ui::hit(input.0, input.1, left, y, 700.0, 42.0);
            let fill = if hovered { colors::SURFACE_CONTAINER_HIGH } else { colors::SURFACE_CONTAINER };
            draw_rectangle(left, y, 700.0, 42.0, ui::rgb(fill));
            ply_fonts::draw_body(&r.nickname, left + 16.0, y + 28.0, 20.0, ui::rgb(colors::ON_SURFACE));
            let label = if r.followed { "Unfollow" } else { "Follow" };
            let btn_in = if signed_in { input } else { (-1.0, -1.0, false) };
            if ui::button(label, left + 560.0, y + 3.0, 130.0, 36.0, !r.followed, btn_in) {
                action = Some(if r.followed {
                    PlayersAction::Unfollow(r.nickname.clone())
                } else {
                    PlayersAction::Follow(r.nickname.clone())
                });
            } else if hovered && input.2 && input.0 < left + 550.0 {
                action = Some(PlayersAction::Open(r.nickname.clone()));
            }
            y += 48.0;
        }
        action
    }

    fn render_profile(
        &self,
        p: &PlayerProfile,
        left: f32,
        top: f32,
        input: (f32, f32, bool),
        signed_in: bool,
        own: Option<&str>,
    ) -> Option<PlayersAction> {
        let mut action = None;
        ply_fonts::draw_headline(&p.nickname, left, top + 20.0, 32.0, ui::rgb(colors::PRIMARY));
        let label = if p.followed { "Unfollow" } else { "Follow" };
        let btn_in = if signed_in {
            input
        } else {
            (-1.0, -1.0, false)
        };
        // No Follow button on your own profile.
        if own != Some(p.nickname.as_str())
            && ui::button(
                label,
                left + 420.0,
                top - 6.0,
                150.0,
                44.0,
                !p.followed,
                btn_in,
            )
        {
            action = Some(if p.followed {
                PlayersAction::Unfollow(p.nickname.clone())
            } else {
                PlayersAction::Follow(p.nickname.clone())
            });
        }
        let mut y = top + 64.0;
        ui::body(&format!("Level {}", p.level), left, y, 20.0);
        y += 32.0;
        ui::body(
            &format!("Streak: {} days \u{00b7} best {} days", p.current_streak, p.best_streak),
            left,
            y,
            20.0,
        );
        y += 32.0;
        ui::body(&format!("{} followers \u{00b7} following {}", p.followers, p.following), left, y, 20.0);
        y += 52.0;
        ply_fonts::draw_headline("Best songs", left, y, 24.0, ui::rgb(colors::ON_SURFACE));
        y += 36.0;
        if p.best.is_empty() {
            ui::body("No scores yet.", left, y, 18.0);
        }
        for b in &p.best {
            ply_fonts::draw_body(&song_title(b), left, y, 18.0, ui::rgb(colors::ON_SURFACE));
            ui::body(&format!("#{} \u{00b7} {} points", b.rank, b.score), left + 520.0, y, 18.0);
            y += 30.0;
        }
        action
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(nick: &str, followed: bool) -> PlayerSummary {
        PlayerSummary { nickname: nick.into(), followed }
    }

    #[test]
    fn players_follow_toggle_updates_row() {
        let mut s = PlayersState::new();
        s.apply_results(vec![player("ann", false), player("bob", true)]);
        s.apply_profile(PlayerProfile {
            nickname: "ann".into(),
            level: 3,
            current_streak: 1,
            best_streak: 2,
            followers: 4,
            following: 1,
            best: vec![],
            followed: false,
        });
        s.apply_followed("ann", true);
        assert!(s.results[0].followed && s.results[1].followed);
        let p = s.profile.as_ref().unwrap();
        assert!(p.followed);
        assert_eq!(p.followers, 5);
        // The same answer twice does not count twice.
        s.apply_followed("ann", true);
        assert_eq!(s.profile.as_ref().unwrap().followers, 5);
        s.apply_followed("ann", false);
        assert!(!s.results[0].followed);
        assert_eq!(s.profile.as_ref().unwrap().followers, 4);
        // Another player's toggle leaves this profile alone.
        s.apply_followed("bob", false);
        assert!(!s.results[1].followed && s.profile.as_ref().unwrap().followers == 4);
    }

    #[test]
    fn best_song_title_falls_back() {
        let b = |t: Option<&str>| BestSong { song_id: "x".into(), song_title: t.map(String::from), score: 1, rank: 2 };
        assert_eq!(song_title(&b(Some("Tune"))), "Tune");
        assert_eq!(song_title(&b(None)), "A song not on Community");
    }
}
