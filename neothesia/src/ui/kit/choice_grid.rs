//! A grid of buttons of which one is chosen, for choices too many or too long for a
//! segmented control.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::id::WidgetId;
use super::interact::{Visual, interact, paint_focus_ring};
use crate::gfx::{
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, ellipsize, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const GAP: f32 = space::S8;
const ROW_H: f32 = size::HIT_MIN;
const TEXT: TextStyle = TextStyle::Small;

/// The height of `n` buttons in `cols` columns.
pub fn choice_grid_height(n: usize, cols: usize) -> f32 {
    let rows = n.div_ceil(cols.max(1)) as f32;
    (rows * ROW_H + (rows - 1.0) * GAP).max(0.0)
}

/// The buttons of a grid `w` wide from `x, y`, row by row.
pub fn choice_grid_rects(x: f32, y: f32, w: f32, n: usize, cols: usize) -> Vec<Rect> {
    let cols = cols.max(1);
    let cell = (w - (cols - 1) as f32 * GAP) / cols as f32;
    (0..n)
        .map(|i| {
            Rect::new(
                x + (i % cols) as f32 * (cell + GAP),
                y + (i / cols) as f32 * (ROW_H + GAP),
                cell,
                ROW_H,
            )
        })
        .collect()
}

/// One button of the grid; the chosen one is on the soft accent with an accent border.
pub fn paint_choice_button(rect: Rect, label: &str, visual: Visual, selected: bool) {
    let p = theme();
    let fill = if selected {
        p.accent_soft
    } else if visual.hover > 0.5 {
        p.surface_hover
    } else {
        p.surface_raised
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, c(fill));
    let (border, width) = if selected {
        (p.accent, 2.0)
    } else {
        (p.border, 1.0)
    };
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        width,
        c(border),
    );
    let text = ellipsize(label, TEXT, (rect.w - 2.0 * space::S8).max(0.0));
    draw_styled(
        &text,
        rect.x + (rect.w - text_width(&text, TEXT)) / 2.0,
        rect.y + (rect.h - TEXT.spec().line_height) / 2.0,
        TEXT,
        c(p.text),
    );
    if visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
}

/// An interactive grid: each button is a focus stop. Returns the one picked this frame.
pub fn choice_grid(
    id: WidgetId,
    rects: &[Rect],
    labels: &[&str],
    selected: usize,
) -> Option<usize> {
    let mut picked = None;
    for (i, (rect, label)) in rects.iter().zip(labels).enumerate() {
        let res = interact(id.with(i), *rect, true, true);
        if res.clicked {
            picked = Some(i);
        }
        paint_choice_button(*rect, label, res.visual, i == selected);
    }
    picked
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;

    #[test]
    fn the_buttons_are_44_high_side_by_side_and_apart() {
        for (n, cols, rows) in [(2, 2, 1.0), (6, 2, 3.0), (5, 3, 2.0)] {
            let rects = choice_grid_rects(10.0, 20.0, 400.0, n, cols);
            assert_eq!(rects.len(), n);
            assert_eq!(
                choice_grid_height(n, cols),
                rows * 44.0 + (rows - 1.0) * GAP
            );
            for (i, a) in rects.iter().enumerate() {
                assert_eq!(a.h, 44.0);
                assert!(a.x >= 10.0 && a.right() <= 410.01);
                assert!(a.bottom() <= 20.0 + choice_grid_height(n, cols) + 0.01);
                for b in &rects[i + 1..] {
                    assert!(a.right() <= b.x || a.bottom() <= b.y || b.right() <= a.x);
                }
            }
        }
    }

    #[test]
    fn a_click_picks_its_button() {
        let rects = choice_grid_rects(0.0, 0.0, 400.0, 4, 2);
        let labels = ["One", "Two", "Three", "Four"];
        let (x, y) = (rects[3].x + 5.0, rects[3].y + 5.0);
        let mut picked = Vec::new();
        for input in [at(x, y), press(x, y), release(x, y)] {
            frame(input, || {
                picked.extend(choice_grid(WidgetId::new("grid"), &rects, &labels, 0));
            });
        }
        assert_eq!(picked, [3]);
        crate::ui::kit::reset();
    }
}
