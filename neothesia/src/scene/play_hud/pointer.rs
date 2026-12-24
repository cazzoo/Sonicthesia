//! The HUD's own pointer model: it hit-tests the layout rectangles itself, so a control
//! responds to the pointer even though the kit's widgets are not in play here.

use crate::gfx::{MouseButton, is_mouse_button_down, is_mouse_button_pressed};
use crate::ui::kit::Visual;
use crate::virtual_resolution::vmouse;

use super::layout::Rect;

/// The pointer on the virtual canvas for this frame.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    pub x: f32,
    pub y: f32,
    pub down: bool,
    pub just_pressed: bool,
}

impl Pointer {
    pub fn now() -> Pointer {
        let (x, y) = vmouse();
        Pointer {
            x,
            y,
            down: is_mouse_button_down(MouseButton::Left),
            just_pressed: is_mouse_button_pressed(MouseButton::Left),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Interaction {
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
}

/// What the pointer does to `rect`. A click is the press itself (like the old controls);
/// a disabled control ignores the pointer completely.
pub fn interact(rect: Rect, p: &Pointer, enabled: bool) -> Interaction {
    let hovered = enabled && rect.contains(p.x, p.y);
    Interaction {
        hovered,
        pressed: hovered && p.down,
        clicked: hovered && p.just_pressed,
    }
}

/// The kit's look for a control in this state, so the kit painters can draw it.
pub fn visual(i: Interaction, enabled: bool, selected: bool) -> Visual {
    Visual {
        hover: if i.hovered { 1.0 } else { 0.0 },
        pressed: i.pressed,
        focused: false,
        disabled: !enabled,
        selected,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ptr(x: f32, y: f32, down: bool, just_pressed: bool) -> Pointer {
        Pointer {
            x,
            y,
            down,
            just_pressed,
        }
    }

    #[test]
    fn interact_click_needs_press_inside_and_enabled() {
        let r = Rect::new(100.0, 100.0, 50.0, 50.0);
        let i = interact(r, &ptr(120.0, 120.0, true, true), true);
        assert!(i.hovered && i.pressed && i.clicked);
        let i = interact(r, &ptr(120.0, 120.0, true, false), true);
        assert!(
            i.hovered && i.pressed && !i.clicked,
            "holding is not a new click"
        );
        let i = interact(r, &ptr(120.0, 120.0, false, false), true);
        assert!(i.hovered && !i.pressed && !i.clicked);
        let i = interact(r, &ptr(10.0, 10.0, true, true), true);
        assert!(!i.hovered && !i.pressed && !i.clicked);
        let i = interact(r, &ptr(120.0, 120.0, true, true), false);
        assert!(
            !i.hovered && !i.pressed && !i.clicked,
            "disabled controls ignore the pointer"
        );
    }

    #[test]
    fn visual_follows_the_interaction() {
        let r = Rect::new(0.0, 0.0, 50.0, 50.0);
        let v = visual(interact(r, &ptr(10.0, 10.0, true, false), true), true, true);
        assert!(v.hover == 1.0 && v.pressed && v.selected && !v.disabled);
        let v = visual(
            interact(r, &ptr(10.0, 10.0, true, false), false),
            false,
            false,
        );
        assert!(v.hover == 0.0 && !v.pressed && v.disabled);
    }
}
