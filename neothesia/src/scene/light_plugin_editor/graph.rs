//! Where the boxes of the message and the wires between them go, in the 736×620 graph.

use light_plugins::Slot;

use crate::ui::layout::Rect;

pub const WIDTH: f32 = 736.0;
pub const HEIGHT: f32 = 620.0;
pub const GAME: Rect = Rect::new(0.0, 0.0, WIDTH, 124.0);
pub const CLOSEST: Rect = Rect::new(380.0, 188.0, 356.0, 176.0);
pub const SEND: Rect = Rect::new(0.0, 428.0, WIDTH, 192.0);
/// The row of boxes inside [`SEND`].
pub const ROW: Rect = Rect::new(25.0, 489.0, 686.0, 108.0);
pub const GAP: f32 = 10.0;
/// A box never gets narrower than this: the row scrolls instead.
pub const MIN_BOX_W: f32 = 88.0;

/// [`MIN_BOX_W`] grown with the player's text size, so the labels still fit.
fn min_box_w() -> f32 {
    MIN_BOX_W * neothesia_core::design::studio::text_scale()
}
/// Where the wires leave the game's box.
pub const KEY_PORT: (f32, f32) = (48.0, 124.0);
pub const COLOUR_PORT: (f32, f32) = (558.0, 124.0);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WireKind {
    Key,
    Colour,
    Number,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wire {
    pub from: (f32, f32),
    pub to: (f32, f32),
    pub kind: WireKind,
}

#[derive(Debug, PartialEq)]
pub struct Graph {
    /// Every box, scrolled; some may lie outside [`ROW`].
    pub boxes: Vec<Rect>,
    pub wires: Vec<Wire>,
    /// The closest-colour box is there.
    pub closest: bool,
    pub scroll: f32,
    pub max_scroll: f32,
}

pub fn box_width(n: usize) -> f32 {
    let n = n.max(1) as f32;
    ((ROW.w - GAP * (n - 1.0)) / n).max(min_box_w())
}

fn max_scroll(n: usize) -> f32 {
    let n = n.max(1) as f32;
    (n * box_width(n as usize) + GAP * (n - 1.0) - ROW.w).max(0.0)
}

/// The scroll that shows box `index`, moving as little as possible from `scroll`.
pub fn scroll_to(n: usize, index: usize, scroll: f32) -> f32 {
    let w = box_width(n);
    let left = index as f32 * (w + GAP);
    scroll
        .min(left)
        .max(left + w - ROW.w)
        .clamp(0.0, max_scroll(n))
}

pub fn graph(slots: &[Slot], scroll: f32) -> Graph {
    let max_scroll = max_scroll(slots.len());
    let scroll = scroll.clamp(0.0, max_scroll);
    let w = box_width(slots.len());
    let boxes: Vec<Rect> = (0..slots.len())
        .map(|i| Rect::new(ROW.x + i as f32 * (w + GAP) - scroll, ROW.y, w, ROW.h))
        .collect();
    let closest = slots.contains(&Slot::ColourNumber);
    let mut wires = Vec::new();
    if closest {
        wires.push(Wire {
            from: COLOUR_PORT,
            to: (COLOUR_PORT.0, CLOSEST.y),
            kind: WireKind::Colour,
        });
    }
    for (slot, r) in slots.iter().zip(&boxes) {
        let x = r.x + r.w / 2.0;
        // A box scrolled out of the row has no wire.
        if x < ROW.x || x > ROW.right() {
            continue;
        }
        let (from, kind) = match slot {
            Slot::Fixed(_) => continue,
            Slot::Key => (KEY_PORT, WireKind::Key),
            Slot::ColourNumber => ((COLOUR_PORT.0, CLOSEST.bottom()), WireKind::Number),
            Slot::Red | Slot::Green | Slot::Blue => (COLOUR_PORT, WireKind::Colour),
        };
        wires.push(Wire {
            from,
            to: (x, SEND.y),
            kind,
        });
    }
    Graph {
        boxes,
        wires,
        closest,
        scroll,
        max_scroll,
    }
}

/// The wire as points: an S-curve that leaves and arrives vertically.
pub fn curve(from: (f32, f32), to: (f32, f32), steps: usize) -> Vec<(f32, f32)> {
    let mid = (from.1 + to.1) / 2.0;
    (0..=steps)
        .map(|i| {
            let t = i as f32 / steps as f32;
            let u = 1.0 - t;
            let (a, b, c, d) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
            (
                (a + b) * from.0 + (c + d) * to.0,
                a * from.1 + (b + c) * mid + d * to.1,
            )
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_mockups_three_boxes_and_wires() {
        let g = graph(&[Slot::Fixed(144), Slot::Key, Slot::ColourNumber], 0.0);
        assert_eq!(g.boxes.len(), 3);
        assert!((g.boxes[0].w - 222.0).abs() < 0.1);
        assert_eq!(g.max_scroll, 0.0);
        assert!(g.closest);
        let kinds: Vec<_> = g.wires.iter().map(|w| w.kind).collect();
        assert_eq!(kinds, [WireKind::Colour, WireKind::Key, WireKind::Number]);
        assert_eq!(g.wires[1].to.0, g.boxes[1].x + g.boxes[1].w / 2.0);
    }

    #[test]
    fn seven_boxes_fit_and_more_scroll_with_the_picked_one_in_view() {
        assert_eq!(graph(&[Slot::Red; 7], 0.0).max_scroll, 0.0);
        let slots = [Slot::Key; 64];
        let g = graph(&slots, 0.0);
        assert!(g.max_scroll > 0.0);
        assert!(g.wires.len() < 10, "only the boxes in view are wired");
        for (index, from) in [(63, 0.0), (0, g.max_scroll), (30, 0.0)] {
            let s = scroll_to(64, index, from);
            let r = graph(&slots, s).boxes[index];
            assert!(
                r.x >= ROW.x - 0.1 && r.right() <= ROW.right() + 0.1,
                "{index}"
            );
        }
    }

    #[test]
    fn a_curve_runs_from_port_to_port() {
        let points = curve((48.0, 124.0), (300.0, 428.0), 10);
        assert_eq!(points.first(), Some(&(48.0, 124.0)));
        assert_eq!(points.last(), Some(&(300.0, 428.0)));
    }
}
