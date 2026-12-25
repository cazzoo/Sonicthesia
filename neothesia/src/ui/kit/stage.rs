//! Pieces of the play stage: the panels floating over the notes and the toggle chip.

use neothesia_core::design::studio::shadow::FLOATING;
use neothesia_core::design::studio::{TextStyle, ThemeKind, radius};

use super::button::{hit_rect, lerp};
use super::display::popover_shadow;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    draw_circle, draw_circle_lines, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    draw_shadow, draw_styled, text_width, with_opacity,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

const CHIP_ICON: f32 = 20.0;
const CHIP_GAP: f32 = 8.0;
const CHIP_PAD: f32 = 14.0;
const CHIP_MIN_W: f32 = 100.0;
const CHIP_LABEL: TextStyle = TextStyle::Small;
const LOCKED_ALPHA: f32 = 0.4;
const LOCK_BADGE: f32 = 22.0;
/// The badge's centre sits this far inside the chip's top-right corner.
const LOCK_INSET: f32 = 6.0;

/// A panel floating over the notes: `surface`, a soft shadow, and a hairline `border` in
/// High contrast only.
pub fn paint_floating_panel(rect: Rect, radius: f32) {
    let p = theme();
    draw_shadow(rect.x, rect.y, rect.w, rect.h, radius, FLOATING);
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius, c(p.surface));
    if theme_kind() == ThemeKind::HighContrast {
        draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, radius, 1.0, c(p.border));
    }
}

/// A popover card: `surface_raised`, the popover shadow and a `border` hairline.
pub fn paint_popover_panel(rect: Rect) {
    let p = theme();
    draw_shadow(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        popover_shadow(),
    );
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        c(p.surface_raised),
    );
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        1.0,
        c(p.border),
    );
}

/// A small round lock badge centred at (`cx`, `cy`): marks a control a lesson fixes.
pub fn paint_lock_badge(cx: f32, cy: f32) {
    let p = theme();
    draw_circle(cx, cy, LOCK_BADGE / 2.0, c(p.surface));
    draw_circle_lines(cx, cy, LOCK_BADGE / 2.0, 1.0, c(p.border));
    draw_icon(Icon::Lock, cx, cy, 14.0, c(p.text_muted));
}

/// The width of a toggle chip with this label.
pub fn toggle_chip_width(label: &str) -> f32 {
    (CHIP_ICON + CHIP_GAP + text_width(label, CHIP_LABEL) + 2.0 * CHIP_PAD).max(CHIP_MIN_W)
}

/// A toggle chip (icon and label) in a given visual state: `on` tints it with the accent,
/// `locked` dims it to 40 % and adds a lock badge at the top-right corner.
pub fn paint_toggle_chip(
    rect: Rect,
    icon: Icon,
    label: &str,
    on: bool,
    locked: bool,
    visual: Visual,
) {
    let p = theme();
    let (fill, fg_icon, fg_label) = if on {
        (c(p.accent_soft), c(p.accent_text), c(p.accent_text))
    } else {
        (
            lerp(c(p.surface_raised), c(p.surface_hover), visual.hover),
            c(p.text_muted),
            c(p.text),
        )
    };
    let paint_chip = || {
        draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, fill);
        if on {
            draw_rounded_rectangle_lines(
                rect.x,
                rect.y,
                rect.w,
                rect.h,
                radius::CONTROL,
                1.0,
                c(p.accent),
            );
        }
        let cy = rect.y + rect.h / 2.0;
        draw_icon(
            icon,
            rect.x + CHIP_PAD + CHIP_ICON / 2.0,
            cy,
            CHIP_ICON,
            fg_icon,
        );
        draw_styled(
            label,
            rect.x + CHIP_PAD + CHIP_ICON + CHIP_GAP,
            cy - CHIP_LABEL.spec().line_height / 2.0,
            CHIP_LABEL,
            fg_label,
        );
    };
    if locked {
        with_opacity(LOCKED_ALPHA, paint_chip);
        paint_lock_badge(rect.right() - LOCK_INSET, rect.y + LOCK_INSET);
    } else {
        paint_chip();
    }
    if visual.focused && !locked {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
}

/// A toggle chip. `clicked` is the toggle request; a locked chip never reports one.
pub fn toggle_chip(
    id: WidgetId,
    rect: Rect,
    icon: Icon,
    label: &str,
    on: bool,
    locked: bool,
) -> Response {
    let mut res = interact(id, hit_rect(rect), true, !locked);
    if locked {
        res.clicked = false;
    }
    paint_toggle_chip(rect, icon, label, on, locked, res.visual);
    res
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;

    const CHIP: Rect = Rect::new(100.0, 100.0, 140.0, 48.0);

    fn chip_id() -> WidgetId {
        WidgetId::new("chip")
    }

    #[test]
    fn toggle_chip_width_has_a_floor_and_grows() {
        assert!(toggle_chip_width("Wait") >= 100.0);
        assert!(toggle_chip_width("Looped section playback") > toggle_chip_width("Wait"));
    }

    #[test]
    fn a_locked_toggle_chip_does_not_click() {
        let tap = |locked: bool| {
            let mut clicked = false;
            reset();
            frame(at(120.0, 120.0), || {
                toggle_chip(chip_id(), CHIP, Icon::Clock, "Wait", false, locked);
            });
            frame(press(120.0, 120.0), || {
                toggle_chip(chip_id(), CHIP, Icon::Clock, "Wait", false, locked);
            });
            frame(release(120.0, 120.0), || {
                clicked = toggle_chip(chip_id(), CHIP, Icon::Clock, "Wait", false, locked).clicked;
            });
            clicked
        };
        assert!(tap(false), "an unlocked chip clicks");
        assert!(!tap(true));
    }

    #[test]
    fn tab_skips_a_locked_toggle_chip() {
        reset();
        let other = Rect::new(260.0, 100.0, 140.0, 48.0);
        let other_id = WidgetId::new("other");
        let draw = || {
            toggle_chip(chip_id(), CHIP, Icon::Clock, "Wait", false, true);
            toggle_chip(other_id, other, Icon::Clock, "Loop", false, false);
        };
        frame(FrameInput::default(), draw);
        frame(keys(&[crate::gfx::KeyCode::Tab]), draw);
        assert_eq!(focused(), Some(other_id));
    }

    #[test]
    fn a_chip_draws_its_label() {
        reset();
        let drawn = crate::gfx::record::capture(|| {
            frame(FrameInput::default(), || {
                toggle_chip(chip_id(), CHIP, Icon::Clock, "Wait", true, false);
            });
        });
        assert!(drawn.iter().any(|d| d.text == "Wait"));
    }
}
