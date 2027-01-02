//! "For which child?": the children of this computer as cards, several of which can be picked.
//! The editor's "Give to a child" and Community's "Add" share it. The state is pure; the owner
//! reads the profiles (`kids_packs::children` and `who_has`) when it opens, never in `render`.

use std::collections::BTreeSet;

use neothesia_core::design::studio::{TextStyle, radius, space};

use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized,
    draw_wrapped, wrap_lines,
};
use crate::ui::kit::WidgetId;
use crate::ui::kit::display::nickname_avatar;
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// Said in place of the cards when there is no child.
pub fn no_child() -> &'static str {
    crate::wording::here(
        "No child on this computer yet. To add one, choose New player in the \
         player switcher of the sidebar, or in Settings > Local profiles, and tick For a child.",
        "No child in this browser yet. To add one, choose New player in the \
         player switcher of the sidebar, or in Settings > Local profiles, and tick For a child.",
    )
}
pub const HAS_IT: &str = "Already has it";

const AVATAR: f32 = 52.0;
const CARD_MIN_W: f32 = 240.0;
const CARD_MIN_H: f32 = 84.0;
const GAP: f32 = space::S12;
const PAD: f32 = space::S16;

/// One child, as the cards show them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChildOption {
    pub id: String,
    pub name: String,
    /// They already have the game or course.
    pub has_it: bool,
}

/// The children and the ones picked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ChildChooser {
    children: Vec<ChildOption>,
    picked: BTreeSet<String>,
}

impl ChildChooser {
    /// Nobody is picked, except an only child.
    pub fn new(children: Vec<ChildOption>) -> Self {
        let picked = match children.as_slice() {
            [only] => BTreeSet::from([only.id.clone()]),
            _ => BTreeSet::new(),
        };
        Self { children, picked }
    }

    /// From `(id, name)` of each child and the ids of those who already have it.
    pub fn from_parts<'a>(
        children: impl IntoIterator<Item = (&'a str, &'a str)>,
        have: &[String],
    ) -> Self {
        Self::new(
            children
                .into_iter()
                .map(|(id, name)| ChildOption {
                    id: id.to_string(),
                    name: name.to_string(),
                    has_it: have.iter().any(|h| h == id),
                })
                .collect(),
        )
    }

    /// There is no child to choose.
    pub fn is_empty(&self) -> bool {
        self.children.is_empty()
    }

    pub fn children(&self) -> &[ChildOption] {
        &self.children
    }

    pub fn is_picked(&self, id: &str) -> bool {
        self.picked.contains(id)
    }

    /// Pick a child, or take the pick back.
    pub fn toggle(&mut self, id: &str) {
        if !self.picked.remove(id) && self.children.iter().any(|c| c.id == id) {
            self.picked.insert(id.to_string());
        }
    }

    /// The picked ids, in the order of the cards.
    pub fn picked(&self) -> Vec<String> {
        self.children
            .iter()
            .filter(|c| self.picked.contains(&c.id))
            .map(|c| c.id.clone())
            .collect()
    }

    /// The names of the picked children, in the order of the cards.
    pub fn picked_names(&self) -> Vec<&str> {
        self.children
            .iter()
            .filter(|c| self.picked.contains(&c.id))
            .map(|c| c.name.as_str())
            .collect()
    }

    /// The height [`ChildChooser::draw`] takes in a width of `w`.
    pub fn height(&self, w: f32) -> f32 {
        if self.is_empty() {
            let lines = wrap_lines(no_child(), TextStyle::Body, w, None).len();
            return lines as f32 * TextStyle::Body.spec().line_height;
        }
        let rows = self.children.len().div_ceil(columns(w)) as f32;
        rows * card_h() + (rows - 1.0) * GAP
    }

    /// Where the card of each child goes in `rect`.
    fn card_rects(&self, rect: Rect) -> Vec<Rect> {
        let n = columns(rect.w);
        let w = (rect.w - GAP * (n as f32 - 1.0)) / n as f32;
        (0..self.children.len())
            .map(|i| {
                Rect::new(
                    rect.x + (i % n) as f32 * (w + GAP),
                    rect.y + (i / n) as f32 * (card_h() + GAP),
                    w,
                    card_h(),
                )
            })
            .collect()
    }

    /// Draw the cards from the top of `rect` and take their clicks. Only its width and top are
    /// used; reserve [`ChildChooser::height`]. Returns whether the choice changed.
    pub fn draw(&mut self, id: WidgetId, rect: Rect) -> bool {
        let p = theme();
        if self.is_empty() {
            draw_wrapped(
                no_child(),
                rect.x,
                rect.y,
                rect.w,
                TextStyle::Body,
                c(p.text_muted),
                None,
            );
            return false;
        }
        let mut clicked = None;
        for (i, (child, card)) in self.children.iter().zip(self.card_rects(rect)).enumerate() {
            let res = interact(id.with(i), card, true, true);
            if res.clicked {
                clicked = Some(child.id.clone());
            }
            let on = self.picked.contains(&child.id);
            let fill = if res.hovered {
                p.surface_hover
            } else {
                p.surface_raised
            };
            draw_rounded_rectangle(card.x, card.y, card.w, card.h, radius::CARD, c(fill));
            let (line, color) = if on {
                (3.0, c(p.accent))
            } else {
                (1.0, c(p.border))
            };
            draw_rounded_rectangle_lines(card.x, card.y, card.w, card.h, radius::CARD, line, color);
            if res.visual.focused {
                paint_focus_ring(card, radius::CARD, c(p.surface));
            }
            nickname_avatar(
                card.x + PAD + AVATAR / 2.0,
                card.y + card.h / 2.0,
                AVATAR,
                &child.name,
                None,
            );
            paint_words(card, child, on);
        }
        match clicked {
            Some(child) => {
                self.toggle(&child);
                true
            }
            None => false,
        }
    }
}

/// The name, and under it what there is to say.
fn paint_words(card: Rect, child: &ChildOption, picked: bool) {
    let p = theme();
    let x = card.x + PAD + AVATAR + PAD;
    let max_w = (card.right() - PAD - x).max(0.0);
    let name_h = TextStyle::BodyStrong.spec().line_height;
    // A picked card says so in words too, not by its edge alone.
    let note = match (child.has_it, picked) {
        (true, _) => Some(HAS_IT),
        (false, true) => Some("Chosen"),
        (false, false) => None,
    };
    let note_h = note.map_or(0.0, |_| TextStyle::Small.spec().line_height);
    let top = card.y + (card.h - name_h - note_h) / 2.0;
    draw_styled_ellipsized(&child.name, x, top, max_w, TextStyle::BodyStrong, c(p.text));
    if let Some(note) = note {
        draw_styled(note, x, top + name_h, TextStyle::Small, c(p.text_muted));
    }
}

fn columns(w: f32) -> usize {
    (((w + GAP) / (CARD_MIN_W + GAP)) as usize).clamp(1, 3)
}

fn card_h() -> f32 {
    let words =
        TextStyle::BodyStrong.spec().line_height + TextStyle::Small.spec().line_height + space::S16;
    words.max(CARD_MIN_H)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{drawn_at_scale, frame};

    fn two() -> ChildChooser {
        ChildChooser::from_parts([("a", "Nova"), ("b", "Pim")], &["b".to_string()])
    }

    #[test]
    fn several_can_be_picked_and_who_has_it_is_known() {
        let mut chooser = two();
        assert!(chooser.picked().is_empty());
        assert!(!chooser.children()[0].has_it && chooser.children()[1].has_it);
        chooser.toggle("b");
        chooser.toggle("a");
        chooser.toggle("nobody");
        assert_eq!(chooser.picked(), ["a", "b"]);
        assert_eq!(chooser.picked_names(), ["Nova", "Pim"]);
        chooser.toggle("a");
        assert_eq!(chooser.picked(), ["b"]);
    }

    #[test]
    fn an_only_child_is_picked_already() {
        let chooser = ChildChooser::from_parts([("a", "Nova")], &[]);
        assert_eq!(chooser.picked(), ["a"]);
        assert!(ChildChooser::default().is_empty());
    }

    #[test]
    fn a_click_on_a_card_picks_the_child() {
        crate::ui::kit::reset();
        let mut chooser = two();
        let rect = Rect::new(100.0, 100.0, 800.0, 100.0);
        let card = chooser.card_rects(rect)[0];
        let press = |down: bool| FrameInput {
            pointer: (card.x + 10.0, card.y + 10.0),
            primary_pressed: down,
            primary_down: down,
            primary_released: !down,
            ..FrameInput::default()
        };
        let mut changed = false;
        for down in [true, false] {
            frame(press(down), || {
                changed |= chooser.draw(WidgetId::new("t"), rect);
            });
        }
        assert!(changed);
        assert_eq!(chooser.picked(), ["a"]);
        crate::ui::kit::reset();
    }

    #[test]
    fn it_says_how_to_add_a_child_and_who_has_it() {
        let texts = |mut chooser: ChildChooser| {
            drawn_at_scale(130, || {
                chooser.draw(WidgetId::new("t"), Rect::new(0.0, 0.0, 700.0, 300.0));
            })
            .into_iter()
            .map(|d| d.text)
            .collect::<Vec<_>>()
            .join(" ")
        };
        assert!(texts(ChildChooser::default()).contains("New player"));
        let two = texts(two());
        assert!(two.contains("Nova") && two.contains(HAS_IT), "{two}");
    }

    #[test]
    fn many_children_wrap_into_rows() {
        let many = ChildChooser::from_parts([("a", "A"), ("b", "B"), ("c", "C"), ("d", "D")], &[]);
        assert_eq!(many.height(800.0), card_h() * 2.0 + GAP);
        assert!(many.height(300.0) > many.height(800.0));
    }
}
