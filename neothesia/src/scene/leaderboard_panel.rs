//! Per-song leaderboard on the song page, and the score-screen rank line.

use crate::community::client::ClientError;
use crate::community::ranked::NotRanked;
use crate::community::scores::ScoreOutcome;
use crate::community::{Request, SongRef};
use crate::gfx::prelude::*;
use crate::scene::community::user_message;
use crate::scene::courses::ui;
use crate::scene::ply_fonts;
use community_proto::api::{Board, BoardEntry, Scope};
use neothesia_core::design::colors;
use std::path::PathBuf;

#[allow(dead_code)] // T8 consumes
pub const EMPTY_TEXT: &str = "No scores yet — be the first";
#[allow(dead_code)] // T8 consumes
pub const SIGN_IN_TEXT: &str = "Sign in to Community to see rankings";

#[derive(Default)]
struct Slot {
    #[allow(dead_code)] // T8 consumes
    board: Option<Board>,
    error: Option<String>,
}

#[allow(dead_code)] // T8 consumes
/// What one line of the panel shows.
#[derive(Debug, Clone, PartialEq)]
pub enum PanelRow {
    Entry { entry: BoardEntry, me: bool },
    Separator,
}

#[allow(dead_code)] // T8 consumes
pub enum PanelAction {
    /// The player picked this tab; ask the server for it.
    Scope(Scope),
}

/// State of the panel (no drawing, so it can be tested).
pub struct LeaderboardPanel {
    pub scope: Scope,
    pub signed_in: bool,
    song: PathBuf,
    all: Slot,
    following: Slot,
}

impl LeaderboardPanel {
    pub fn new(song: PathBuf, signed_in: bool) -> Self {
        Self { scope: Scope::All, signed_in, song, all: Slot::default(), following: Slot::default() }
    }

    #[allow(dead_code)] // T8 consumes
    fn slot(&self, scope: Scope) -> &Slot {
        match scope {
            Scope::All => &self.all,
            Scope::Following => &self.following,
        }
    }

    fn slot_mut(&mut self, scope: Scope) -> &mut Slot {
        match scope {
            Scope::All => &mut self.all,
            Scope::Following => &mut self.following,
        }
    }

    /// The request for the shown tab; `None` when it needs an account that is not there.
    pub fn request(&self) -> Option<Request> {
        if self.scope == Scope::Following && !self.signed_in {
            return None;
        }
        Some(Request::Board { song: SongRef::Path(self.song.clone()), scope: self.scope })
    }

    #[allow(dead_code)] // T8 consumes
    /// Switch tab; every switch asks the server again.
    pub fn select(&mut self, scope: Scope) -> Option<Request> {
        self.scope = scope;
        self.request()
    }

    pub fn apply(&mut self, song: &SongRef, scope: Scope, board: Board) {
        if *song != SongRef::Path(self.song.clone()) {
            return;
        }
        *self.slot_mut(scope) = Slot { board: Some(board), error: None };
    }

    pub fn apply_error(&mut self, song: &SongRef, scope: Scope, error: &ClientError) {
        if *song != SongRef::Path(self.song.clone()) {
            return;
        }
        let msg = user_message(error);
        self.slot_mut(scope).error = Some(msg);
    }

    #[allow(dead_code)] // T8 consumes
    /// A line instead of rows: not signed in, loading, an error or an empty board.
    pub fn message(&self) -> Option<String> {
        if self.scope == Scope::Following && !self.signed_in {
            return Some(SIGN_IN_TEXT.to_string());
        }
        let slot = self.slot(self.scope);
        match &slot.board {
            Some(b) if b.top.is_empty() => Some(EMPTY_TEXT.to_string()),
            Some(_) => None,
            None => Some(slot.error.clone().unwrap_or_else(|| "Loading...".to_string())),
        }
    }

    #[allow(dead_code)] // T8 consumes
    /// Up to ten rows; then a separator and the player's own row when it is not among them.
    pub fn rows(&self) -> Vec<PanelRow> {
        if self.message().is_some() {
            return Vec::new();
        }
        let Some(board) = &self.slot(self.scope).board else { return Vec::new() };
        let me_name = board.me.as_ref().map(|m| m.nickname.as_str());
        let mut rows: Vec<PanelRow> = board
            .top
            .iter()
            .take(crate::community::scores::BOARD_TOP)
            .map(|e| PanelRow::Entry { entry: e.clone(), me: Some(e.nickname.as_str()) == me_name })
            .collect();
        if let Some(me) = &board.me
            && !board.top.iter().any(|e| e.nickname == me.nickname)
        {
            rows.push(PanelRow::Separator);
            rows.push(PanelRow::Entry { entry: me.clone(), me: true });
        }
        rows
    }

    #[allow(dead_code)] // T8 consumes
    pub fn total_players(&self) -> Option<u32> {
        self.slot(self.scope).board.as_ref().map(|b| b.total_players)
    }

    #[allow(dead_code)] // T8 consumes
    /// Draw the panel inside this box; returns a clicked tab.
    pub fn render(&self, x: f32, y: f32, w: f32, input: (f32, f32, bool)) -> Option<PanelAction> {
        let mut action = None;
        for (i, (label, scope)) in [("Everyone", Scope::All), ("Following", Scope::Following)].into_iter().enumerate() {
            if ui::button(label, x + i as f32 * 130.0, y, 120.0, 32.0, self.scope == scope, input) && self.scope != scope {
                action = Some(PanelAction::Scope(scope));
            }
        }
        if let Some(n) = self.total_players() {
            ui::body(&format!("{n} players"), x + w - 110.0, y + 22.0, 14.0);
        }
        let mut ry = y + 56.0;
        if let Some(msg) = self.message() {
            ui::body(&msg, x, ry, 16.0);
            return action;
        }
        for row in self.rows() {
            match row {
                PanelRow::Separator => {
                    draw_rectangle(x, ry - 10.0, w, 1.0, ui::rgb(colors::OUTLINE_VARIANT));
                    ry += 12.0;
                }
                PanelRow::Entry { entry, me } => {
                    let color = ui::rgb(if me { colors::PRIMARY } else { colors::ON_SURFACE });
                    ply_fonts::draw_body(&format!("#{}", entry.rank), x, ry, 15.0, color);
                    let nick: String = entry.nickname.chars().take(18).collect();
                    ply_fonts::draw_body(&nick, x + 50.0, ry, 15.0, color);
                    ply_fonts::draw_body(&entry.score.to_string(), x + 230.0, ry, 15.0, color);
                    ply_fonts::draw_body(&format!("{:.0} %", entry.accuracy * 100.0), x + 330.0, ry, 15.0, color);
                    ply_fonts::draw_body(&stars(entry.stars), x + 390.0, ry, 15.0, ui::rgb(colors::PRIMARY));
                    ry += 24.0;
                }
            }
        }
        action
    }
}

#[allow(dead_code)] // T8 consumes
fn stars(n: u8) -> String {
    (1..=5).map(|i| if i <= n { '\u{2605}' } else { '\u{2606}' }).collect()
}

/// The rank line of the score screen. `None` shows nothing.
pub fn score_line(
    sharing: bool,
    ranked: Option<Result<(), NotRanked>>,
    outcome: Option<&ScoreOutcome>,
) -> Option<String> {
    if !sharing {
        return None;
    }
    match ranked? {
        Err(reason) => Some(format!("Not ranked: {}", reason.label())),
        Ok(()) => match outcome? {
            ScoreOutcome::Pending => {
                Some("Ranking will be sent when the server is reachable".to_string())
            }
            ScoreOutcome::Rejected => Some("The server did not accept this score".to_string()),
            ScoreOutcome::Sent(ack) if ack.improved => {
                let mut line = format!("New best! #{} of {}", ack.rank, ack.total_players);
                if let Some(f) = ack.following_rank {
                    line.push_str(&format!(" · #{f} among people you follow"));
                }
                Some(line)
            }
            ScoreOutcome::Sent(ack) => Some(format!("Your best stays #{} of {}", ack.rank, ack.total_players)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ScoreAck;

    fn entry(rank: u32, nick: &str, score: u64) -> BoardEntry {
        BoardEntry { rank, nickname: nick.into(), score, accuracy: 0.9, stars: 3, played_at: 0 }
    }

    fn board(n: u32, me: Option<BoardEntry>) -> Board {
        Board {
            top: (1..=n).map(|i| entry(i, &format!("p{i}"), 1000 - i as u64)).collect(),
            me,
            total_players: 40,
        }
    }

    fn panel() -> LeaderboardPanel {
        LeaderboardPanel::new(PathBuf::from("/a.mid"), true)
    }

    #[test]
    fn panel_state_tabs_and_me_row() {
        let mut p = panel();
        let song = SongRef::Path(PathBuf::from("/a.mid"));
        assert_eq!(p.message().as_deref(), Some("Loading..."));
        assert!(p.request().is_some(), "requests on open");

        // Me among the top ten: no extra row.
        p.apply(&song, Scope::All, board(10, Some(entry(3, "p3", 997))));
        assert_eq!(p.rows().len(), 10);
        assert!(matches!(&p.rows()[2], PanelRow::Entry { me: true, .. }));

        // Me outside the top: separator and own row.
        p.apply(&song, Scope::All, board(10, Some(entry(25, "me", 10))));
        let rows = p.rows();
        assert_eq!(rows.len(), 12);
        assert_eq!(rows[10], PanelRow::Separator);
        assert!(matches!(&rows[11], PanelRow::Entry { me: true, entry } if entry.rank == 25));

        // An answer for another song is dropped.
        p.apply(&SongRef::Path(PathBuf::from("/b.mid")), Scope::All, board(0, None));
        assert_eq!(p.rows().len(), 12);

        // Empty board.
        p.apply(&song, Scope::Following, board(0, None));
        assert!(p.select(Scope::Following).is_some(), "a tab switch asks again");
        assert_eq!(p.message().as_deref(), Some("No scores yet — be the first"));
        assert!(p.rows().is_empty());

        // Following without an account: the sign-in line, nothing requested; Everyone still loads.
        p.signed_in = false;
        assert_eq!(p.message().as_deref(), Some("Sign in to Community to see rankings"));
        assert!(p.select(Scope::Following).is_none());
        assert!(p.select(Scope::All).is_some());
        assert_eq!(p.rows().len(), 12);
    }

    #[test]
    fn score_line_texts() {
        let ack = |improved, following_rank| ScoreOutcome::Sent(ScoreAck {
            improved,
            rank: 4,
            total_players: 20,
            following_rank,
        });
        let ok = Some(Ok(()));
        assert_eq!(
            score_line(true, ok, Some(&ack(true, None))).as_deref(),
            Some("New best! #4 of 20")
        );
        assert_eq!(
            score_line(true, ok, Some(&ack(true, Some(2)))).as_deref(),
            Some("New best! #4 of 20 · #2 among people you follow")
        );
        assert_eq!(
            score_line(true, ok, Some(&ack(false, None))).as_deref(),
            Some("Your best stays #4 of 20")
        );
        assert_eq!(
            score_line(true, ok, Some(&ScoreOutcome::Pending)).as_deref(),
            Some("Ranking will be sent when the server is reachable")
        );
        assert_eq!(
            score_line(true, Some(Err(NotRanked::SlowedDown)), None).as_deref(),
            Some("Not ranked: slowed down")
        );
        assert_eq!(
            score_line(true, ok, None),
            None,
            "nothing until the server answered"
        );
        assert_eq!(
            score_line(false, Some(Err(NotRanked::WaitMode)), None),
            None
        );
        assert_eq!(
            score_line(true, ok, Some(&ScoreOutcome::Rejected)).as_deref(),
            Some("The server did not accept this score")
        );
        assert_eq!(score_line(true, None, None), None);
    }
}
