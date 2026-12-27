//! The launch picker's state: the cards, which one is selected and where they sit.

use crate::profiles::Players;
use crate::ui::layout::Rect;

pub const COLUMNS: usize = 4;
/// Rows shown at once; more scroll.
pub const ROWS_SHOWN: usize = 2;
pub const GAP: f32 = 24.0;
/// Up to this many players make one row of tall cards.
const TALL_UP_TO: usize = 3;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Card {
    pub id: String,
    pub name: String,
    /// "Level N", or "New" without a level. Empty for a child.
    pub detail: String,
    /// A child, who has a character in place of initials.
    pub kids: bool,
    pub last_used: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Left,
    Right,
    Up,
    Down,
}

/// What choosing a tile does.
#[derive(Debug, PartialEq, Eq)]
pub enum Choice {
    Play(String),
    NewPlayer,
}

/// The tiles: one per player, then "New player".
#[derive(Clone, Debug)]
pub struct PickerState {
    pub cards: Vec<Card>,
    pub selected: usize,
}

/// The size of a card and of the space around the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CardSize {
    pub w: f32,
    pub h: f32,
    /// Between the title and the grid.
    pub title_gap: f32,
}

impl PickerState {
    /// The last used player starts selected.
    pub fn new(players: &Players) -> Self {
        let cards: Vec<Card> = players
            .list
            .iter()
            .map(|p| Card {
                id: p.id.clone(),
                name: p.name.clone(),
                detail: match p.level {
                    _ if p.kids => String::new(),
                    Some(level) => format!("Level {level}"),
                    None => "New".into(),
                },
                kids: p.kids,
                last_used: p.id == players.active,
            })
            .collect();
        let selected = cards.iter().position(|c| c.last_used).unwrap_or(0);
        Self { cards, selected }
    }

    /// How many tiles there are, "New player" included.
    pub fn tiles(&self) -> usize {
        self.cards.len() + 1
    }

    pub fn rows(&self) -> usize {
        self.tiles().div_ceil(COLUMNS)
    }

    fn row_len(&self, row: usize) -> usize {
        (self.tiles() - row * COLUMNS).min(COLUMNS)
    }

    /// Where tile `i` sits across its row, in half columns from the left of a full row: a
    /// short row is centred.
    fn half_column(&self, i: usize) -> usize {
        let row = i / COLUMNS;
        COLUMNS - self.row_len(row) + 2 * (i % COLUMNS)
    }

    /// Left and Right walk the tiles in reading order; Up and Down go to the nearest tile of
    /// the next row, the left one of two as near.
    pub fn moved(&self, from: usize, to: Move) -> usize {
        let row = from / COLUMNS;
        let target = match to {
            Move::Left => return from.saturating_sub(1),
            Move::Right => return (from + 1).min(self.tiles() - 1),
            Move::Up if row == 0 => return from,
            Move::Up => row - 1,
            Move::Down if row + 1 >= self.rows() => return from,
            Move::Down => row + 1,
        };
        let x = self.half_column(from);
        let first = target * COLUMNS;
        (first..first + self.row_len(target))
            .min_by_key(|&i| self.half_column(i).abs_diff(x))
            .unwrap_or(from)
    }

    /// What choosing tile `i` does.
    pub fn choice(&self, i: usize) -> Choice {
        self.cards
            .get(i)
            .map_or(Choice::NewPlayer, |c| Choice::Play(c.id.clone()))
    }

    /// The cards of a grid `content_w` wide.
    pub fn card_size(&self, content_w: f32) -> CardSize {
        let (w, h, title_gap) = if self.cards.len() <= TALL_UP_TO {
            (320.0_f32, 460.0, 64.0)
        } else {
            (300.0, 344.0, 36.0)
        };
        let fit = (content_w - (COLUMNS - 1) as f32 * GAP) / COLUMNS as f32;
        CardSize {
            w: w.min(fit),
            h,
            title_gap,
        }
    }

    /// Tile `i` of a grid centred on `cx` whose first row starts at `top`.
    pub fn card_rect(&self, i: usize, size: CardSize, cx: f32, top: f32) -> Rect {
        let row = i / COLUMNS;
        let half = (size.w + GAP) / 2.0;
        let left = cx - (COLUMNS as f32 * (size.w + GAP) - GAP) / 2.0;
        Rect::new(
            left + self.half_column(i) as f32 * half,
            top + row as f32 * (size.h + GAP),
            size.w,
            size.h,
        )
    }
}

/// The scroll offset that shows the row from `top` to `top + h` in a view `view_h` tall,
/// starting from `offset`, with `margin` around the row.
pub fn show_row(offset: f32, top: f32, h: f32, view_h: f32, margin: f32) -> f32 {
    if top - margin < offset {
        (top - margin).max(0.0)
    } else if top + h + margin > offset + view_h {
        top + h + margin - view_h
    } else {
        offset
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::profiles::PlayerCard;

    pub(crate) fn players(names: &[&str], active: usize) -> Players {
        Players {
            list: names
                .iter()
                .enumerate()
                .map(|(i, n)| PlayerCard {
                    id: format!("p{i}"),
                    name: n.to_string(),
                    level: (i != 1).then_some(i as u32 + 1),
                    kids: false,
                })
                .collect(),
            active: format!("p{active}"),
        }
    }

    fn state(n: usize) -> PickerState {
        let names = vec!["Alex"; n];
        PickerState::new(&players(&names, 0))
    }

    #[test]
    fn the_last_used_player_is_selected_and_new_player_comes_last() {
        let s = PickerState::new(&players(&["Default", "Alex", "Noa"], 2));
        assert_eq!(s.selected, 2);
        assert!(s.cards[2].last_used && !s.cards[0].last_used);
        assert_eq!(s.cards[0].detail, "Level 1");
        assert_eq!(s.cards[1].detail, "New");
        assert_eq!(s.tiles(), 4);
        assert_eq!(s.choice(2), Choice::Play("p2".into()));
        assert_eq!(s.choice(3), Choice::NewPlayer);
    }

    #[test]
    fn left_and_right_walk_in_reading_order_and_stop_at_the_ends() {
        let s = state(7);
        assert_eq!(s.moved(0, Move::Left), 0);
        assert_eq!(s.moved(3, Move::Right), 4);
        assert_eq!(s.moved(4, Move::Left), 3);
        assert_eq!(s.moved(7, Move::Right), 7);
    }

    #[test]
    fn up_and_down_go_to_the_nearest_tile_also_on_a_short_last_row() {
        // 7 players: two full rows.
        let full = state(7);
        assert_eq!(full.moved(1, Move::Down), 5);
        assert_eq!(full.moved(5, Move::Up), 1);
        assert_eq!(full.moved(1, Move::Up), 1);
        assert_eq!(full.moved(5, Move::Down), 5);
        // 5 players: the last row holds 2 tiles, centred under columns 1 and 2.
        let short = state(5);
        assert_eq!(short.rows(), 2);
        for (from, to) in [(0, 4), (1, 4), (2, 5), (3, 5)] {
            assert_eq!(short.moved(from, Move::Down), to, "down from {from}");
        }
        assert_eq!(short.moved(4, Move::Up), 1);
        assert_eq!(short.moved(5, Move::Up), 2);
        // One tile alone sits between two columns: the left one.
        assert_eq!(state(4).moved(4, Move::Up), 1);
    }

    #[test]
    fn cards_are_tall_up_to_three_players_and_shrink_to_fit() {
        assert_eq!(state(3).card_size(1808.0).h, 460.0);
        assert_eq!(state(3).card_size(1808.0).w, 320.0);
        assert_eq!(state(4).card_size(1808.0).h, 344.0);
        assert_eq!(state(4).card_size(1808.0).w, 300.0);
        assert_eq!(state(2).card_size(1328.0).w, 314.0);
    }

    #[test]
    fn a_row_is_scrolled_into_view() {
        // Rows of 344 with a 24 gap in a 752 view.
        assert_eq!(show_row(0.0, 8.0, 344.0, 752.0, 8.0), 0.0);
        assert_eq!(show_row(0.0, 744.0, 344.0, 752.0, 8.0), 344.0);
        assert_eq!(show_row(344.0, 8.0, 344.0, 752.0, 8.0), 0.0);
    }
}
