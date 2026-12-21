//! The screens draw on a virtual 1920×1080 canvas that is scaled and
//! letterboxed into the window (see [`crate::gfx::Transform`]).

use crate::gfx::{self, Color, draw_rectangle, mouse_position, screen_height, screen_width};


/// This frame's virtual width (1920 unless the scene opted into a flexible width).
pub fn vw() -> f32 {
    gfx::virtual_size().0
}

pub fn vh() -> f32 {
    gfx::virtual_size().1
}

/// Window coordinates to virtual-canvas coordinates.
pub fn screen_to_virtual(sx: f32, sy: f32) -> (f32, f32) {
    gfx::virtual_transform().invert(egui::pos2(sx, sy))
}

/// The pointer on the virtual canvas.
pub fn vmouse() -> (f32, f32) {
    let (mx, my) = mouse_position();
    screen_to_virtual(mx, my)
}

/// Draw on the virtual canvas, `virtual_w` wide, from here on.
pub fn setup_camera(virtual_w: f32) {
    gfx::set_virtual_camera(virtual_w);
}

/// Paint the bars around the canvas black (call in window coordinates).
pub fn clear_letterbox() {
    let (sw, sh) = (screen_width(), screen_height());
    let t = gfx::virtual_transform();
    let (ox, oy) = (t.offset.x, t.offset.y);
    let black = Color::new(0.0, 0.0, 0.0, 1.0);
    if ox > 0.0 {
        draw_rectangle(0.0, 0.0, ox, sh, black);
        draw_rectangle(sw - ox, 0.0, ox, sh, black);
    }
    if oy > 0.0 {
        draw_rectangle(0.0, 0.0, sw, oy, black);
        draw_rectangle(0.0, sh - oy, sw, oy, black);
    }
}
