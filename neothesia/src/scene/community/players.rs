//! The Players tab's state: search, following, the feed and the open profile. Pure, so the
//! tab's steps can be tested without a `Context`; the drawing is in `view.rs`.

use crate::community::Request;
use crate::ui::kit::text_input::TextInput;
use community_proto::api::{FeedItem, PlayerProfile, PlayerSummary};

pub const UNKNOWN_SONG: &str = "A song not on Community";

#[derive(Debug, Clone, PartialEq)]
pub enum PlayersAction {
    /// Enter in the search field, with the trimmed query.
    Search(String),
    /// A row was clicked: open that player's profile.
    Open(String),
    Follow(String),
    Unfollow(String),
    /// Back from the profile to the three cards.
    CloseProfile,
}

pub struct PlayersState {
    pub search: TextInput,
    pub results: Vec<PlayerSummary>,
    /// The query `results` answers.
    pub query: String,
    pub loaded: bool,
    /// `None` until the first answer.
    pub following: Option<Vec<PlayerSummary>>,
    pub feed: Option<Vec<FeedItem>>,
    pub error: Option<String>,
    /// The last Following or Feed request failed (a list that holds data keeps showing it).
    pub following_failed: bool,
    pub feed_failed: bool,
}

impl PlayersState {
    pub fn new() -> Self {
        Self {
            search: TextInput::new(20, "Search players"),
            results: Vec::new(),
            query: String::new(),
            loaded: false,
            following: None,
            feed: None,
            error: None,
            following_failed: false,
            feed_failed: false,
        }
    }

    pub fn apply_results(&mut self, query: String, players: Vec<PlayerSummary>) {
        self.results = players;
        self.query = query.trim().to_string();
        self.loaded = true;
        self.error = None;
    }

    pub fn apply_following(&mut self, players: Vec<PlayerSummary>) {
        self.following = Some(players);
        self.following_failed = false;
    }

    pub fn apply_feed(&mut self, items: Vec<FeedItem>) {
        self.feed = Some(items);
        self.feed_failed = false;
    }

    /// A request is about to go out: a list that is asked for again is loading, not failed.
    pub fn requested(&mut self, request: &Request) {
        match request {
            Request::Following => self.following_failed = false,
            Request::Feed => self.feed_failed = false,
            _ => {}
        }
    }

    /// A follow or unfollow went through: update the rows (the lists are asked for again).
    pub fn apply_followed(&mut self, nickname: &str, followed: bool) {
        let rows = self
            .results
            .iter_mut()
            .chain(self.following.iter_mut().flatten());
        for r in rows.filter(|r| r.nickname == nickname) {
            r.followed = followed;
        }
    }
}

/// The profile page on the Players tab: loading, loaded or failed.
#[derive(Default)]
pub struct ProfileState {
    /// Whose page it is; `None` while no profile is open.
    pub target: Option<String>,
    pub data: Option<PlayerProfile>,
    pub loading: bool,
    pub error: Option<String>,
}

impl ProfileState {
    /// The profile page is showing (whatever state it is in).
    pub fn is_open(&self) -> bool {
        self.target.is_some()
    }

    pub fn open(&mut self, nickname: String) {
        *self = Self {
            target: Some(nickname),
            loading: true,
            ..Self::default()
        };
    }

    pub fn close(&mut self) {
        *self = Self::default();
    }

    /// An answer is used only while that profile is still the one being loaded.
    pub fn apply(&mut self, profile: PlayerProfile) {
        if self.loading
            && self
                .target
                .as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case(&profile.nickname))
        {
            self.target = Some(profile.nickname.clone());
            self.data = Some(profile);
            self.loading = false;
        }
    }

    /// The load failed: returns false when nothing was loading (the caller says it another way).
    pub fn fail(&mut self, message: String) -> bool {
        if !self.loading {
            return false;
        }
        self.loading = false;
        self.error = Some(message);
        true
    }

    pub fn apply_followed(&mut self, nickname: &str, followed: bool) {
        if let Some(p) = self.data.as_mut().filter(|p| p.nickname == nickname)
            && p.followed != followed
        {
            p.followed = followed;
            p.followers = if followed {
                p.followers + 1
            } else {
                p.followers.saturating_sub(1)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn player(nick: &str, followed: bool) -> PlayerSummary {
        PlayerSummary {
            nickname: nick.into(),
            followed,
        }
    }

    fn profile(nick: &str) -> PlayerProfile {
        PlayerProfile {
            nickname: nick.into(),
            level: 3,
            current_streak: 1,
            best_streak: 2,
            followers: 4,
            following: 1,
            best: vec![],
            followed: false,
        }
    }

    #[test]
    fn players_follow_toggle_updates_row() {
        let mut s = PlayersState::new();
        let mut p = ProfileState::default();
        s.apply_results(
            String::new(),
            vec![player("ann", false), player("bob", true)],
        );
        s.apply_following(vec![player("bob", true)]);
        p.open("ann".into());
        p.apply(profile("ann"));
        s.apply_followed("ann", true);
        p.apply_followed("ann", true);
        assert!(s.results[0].followed && s.results[1].followed);
        let d = p.data.as_ref().unwrap();
        assert!(d.followed);
        assert_eq!(d.followers, 5);
        // The same answer twice does not count twice.
        p.apply_followed("ann", true);
        assert_eq!(p.data.as_ref().unwrap().followers, 5);
        s.apply_followed("ann", false);
        p.apply_followed("ann", false);
        assert!(!s.results[0].followed);
        assert_eq!(p.data.as_ref().unwrap().followers, 4);
        // Another player's toggle leaves this profile alone; the Following row follows too.
        s.apply_followed("bob", false);
        p.apply_followed("bob", false);
        assert!(!s.results[1].followed && !s.following.as_ref().unwrap()[0].followed);
        assert_eq!(p.data.as_ref().unwrap().followers, 4);
    }

    #[test]
    fn a_profile_answer_is_used_only_while_it_is_the_one_loading() {
        let mut p = ProfileState::default();
        assert!(!p.is_open());
        p.apply(profile("ann"));
        assert!(!p.is_open(), "nothing was asked for");
        p.open("Ann".into());
        assert!(p.is_open() && p.data.is_none() && p.loading);
        p.apply(profile("bob"));
        assert!(p.data.is_none(), "another player's answer is dropped");
        p.apply(profile("ann"));
        assert_eq!((p.target.as_deref(), p.loading), (Some("ann"), false));
        p.close();
        assert!(!p.is_open());
    }

    #[test]
    fn a_failed_load_keeps_the_page_open_with_the_message() {
        let mut p = ProfileState::default();
        assert!(!p.fail("x".into()), "nothing was loading");
        p.open("ann".into());
        assert!(p.fail("Can't reach the server".into()));
        assert!(p.is_open() && !p.loading && p.error.as_deref() == Some("Can't reach the server"));
        assert_eq!(
            p.target.as_deref(),
            Some("ann"),
            "the page still knows whose it is"
        );
        p.close();
        assert!(p.error.is_none());
    }

    #[test]
    fn the_query_of_the_results_is_trimmed() {
        let mut s = PlayersState::new();
        s.error = Some("x".into());
        s.apply_results("  pedal ".into(), vec![]);
        assert_eq!(
            (s.query.as_str(), s.loaded, s.error.is_none()),
            ("pedal", true, true)
        );
    }
}
