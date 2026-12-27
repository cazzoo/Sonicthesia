//! The screens draw on a virtual 1920×1080 canvas that is scaled and
//! letterboxed into the window (see [`crate::gfx::Transform`]).

use crate::gfx::{self, draw_rectangle, mouse_position, screen_height, screen_width};
use crate::ui::theme::{c, theme};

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

/// Fill the window with the page colour of the active theme.
pub fn clear_page() {
    gfx::clear_background(c(theme().bg));
}

/// Paint the bars around the canvas in the theme's page colour (call in window coordinates).
pub fn clear_letterbox() {
    let (sw, sh) = (screen_width(), screen_height());
    let t = gfx::virtual_transform();
    let (ox, oy) = (t.offset.x, t.offset.y);
    let bg = c(theme().bg);
    if ox > 0.0 {
        draw_rectangle(0.0, 0.0, ox, sh, bg);
        draw_rectangle(sw - ox, 0.0, ox, sh, bg);
    }
    if oy > 0.0 {
        draw_rectangle(0.0, 0.0, sw, oy, bg);
        draw_rectangle(0.0, sh - oy, sw, oy, bg);
    }
}

#[cfg(test)]
mod tests {
    use neothesia_core::design::studio::ThemeKind;

    use super::*;
    use crate::ui::theme::with_theme;

    const KINDS: [ThemeKind; 3] = [ThemeKind::Light, ThemeKind::Dark, ThemeKind::HighContrast];

    /// The filled rectangles of one headless frame in a window of `w` by `h`.
    fn fills(w: f32, h: f32, draw: impl Fn()) -> Vec<(egui::Rect, egui::Color32)> {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(w, h),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            gfx::begin_frame(ui.ctx());
            draw();
            gfx::end_frame();
        });
        out.textures_delta.clear();
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Rect(r) => Some((r.rect, r.fill)),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_page_is_cleared_with_the_theme_background() {
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1280.0, 720.0));
        for kind in KINDS {
            with_theme(kind, || {
                let got = fills(1280.0, 720.0, clear_page);
                assert_eq!(got, [(screen, c(theme().bg).to_egui())], "{kind:?}");
            });
        }
    }

    #[test]
    fn the_letterbox_bars_use_the_theme_background() {
        // Bars above and below, then left and right.
        for (w, h) in [(1920.0, 1600.0), (2400.0, 1080.0)] {
            for kind in KINDS {
                with_theme(kind, || {
                    let got = fills(w, h, || {
                        setup_camera(1920.0);
                        gfx::set_default_camera();
                        clear_letterbox();
                    });
                    assert_eq!(got.len(), 2, "{kind:?} {w}x{h}: {got:?}");
                    for (rect, fill) in got {
                        assert_eq!(fill, c(theme().bg).to_egui(), "{kind:?} {w}x{h}: {rect:?}");
                    }
                });
            }
        }
    }
}
