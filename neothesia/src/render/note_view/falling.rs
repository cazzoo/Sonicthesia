//! Notes falling straight down to the keys.

use super::ViewFrame;

pub(super) fn render(frame: &ViewFrame) {
    let (w, h) = frame.canvas;
    frame.song.render_ply(0.0, 0.0, w, h);
}

pub(super) fn window_secs(frame: &ViewFrame) -> (f32, f32) {
    (0.0, frame.keyboard.y / frame.fall_speed())
}
