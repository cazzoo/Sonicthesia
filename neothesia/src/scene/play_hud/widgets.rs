//! Drawing and interaction helpers shared by the play-screen controls.

use crate::gfx::{
    Color, Vec2, draw_circle, draw_circle_lines, draw_line, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_triangle,
};
use neothesia_core::design::{colors, radius};

use super::layout::Rect;
pub use super::pointer::{Interaction, Pointer, interact};

/// A design-system colour with an opacity.
pub fn token(c: (u8, u8, u8), alpha: f32) -> Color {
    let (r, g, b) = colors::to_normalized(c);
    Color::new(r, g, b, alpha.clamp(0.0, 1.0))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Play,
    /// Loudness bars, 0 to 3.
    Volume(u8),
    Muted,
    Gear,
    Restart,
    Leave,
}

fn speaker(cx: f32, cy: f32, u: f32, color: Color) {
    draw_rounded_rectangle(cx - 12.0 * u, cy - 4.0 * u, 5.0 * u, 8.0 * u, 1.0 * u, color);
    let (a, b) = (Vec2::new(cx - 7.0 * u, cy - 4.0 * u), Vec2::new(cx - 7.0 * u, cy + 4.0 * u));
    let (c, d) = (Vec2::new(cx + 1.0 * u, cy + 9.0 * u), Vec2::new(cx + 1.0 * u, cy - 9.0 * u));
    draw_triangle(a, b, c, color);
    draw_triangle(a, c, d, color);
}

/// An icon drawn from shapes inside `r` (sized for a 48 px box, scaled with `r`).
pub fn draw_icon(icon: Icon, r: Rect, color: Color) {
    let (cx, cy) = r.center();
    let u = r.w.min(r.h) / 48.0;
    let t = 2.5 * u;
    match icon {
        Icon::Play => draw_triangle(
            Vec2::new(cx - 6.0 * u, cy - 9.0 * u),
            Vec2::new(cx - 6.0 * u, cy + 9.0 * u),
            Vec2::new(cx + 10.0 * u, cy),
            color,
        ),
        Icon::Volume(level) => {
            speaker(cx - 3.0 * u, cy, u, color);
            for i in 0..level.min(3) as usize {
                let x = cx + (6.0 + 4.0 * i as f32) * u;
                let half = (3.0 + 3.0 * i as f32) * u;
                draw_line(x, cy - half, x, cy + half, 2.0 * u, color);
            }
        }
        Icon::Muted => {
            speaker(cx - 3.0 * u, cy, u, color);
            draw_line(cx + 5.0 * u, cy - 5.0 * u, cx + 13.0 * u, cy + 5.0 * u, 2.0 * u, color);
            draw_line(cx + 13.0 * u, cy - 5.0 * u, cx + 5.0 * u, cy + 5.0 * u, 2.0 * u, color);
        }
        Icon::Gear => {
            draw_circle_lines(cx, cy, 7.0 * u, 2.5 * u, color);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::FRAC_PI_4;
                let (s, c) = a.sin_cos();
                draw_line(cx + 8.0 * u * c, cy + 8.0 * u * s, cx + 11.5 * u * c, cy + 11.5 * u * s, 3.0 * u, color);
            }
        }
        Icon::Restart => {
            draw_circle_lines(cx, cy, 9.0 * u, 2.5 * u, color);
            draw_triangle(
                Vec2::new(cx - 2.0 * u, cy - 14.0 * u),
                Vec2::new(cx - 2.0 * u, cy - 4.0 * u),
                Vec2::new(cx + 6.0 * u, cy - 9.0 * u),
                color,
            );
        }
        Icon::Leave => {
            draw_rounded_rectangle_lines(cx - 12.0 * u, cy - 10.0 * u, 10.0 * u, 20.0 * u, 2.0 * u, 2.0 * u, color);
            draw_line(cx - 4.0 * u, cy, cx + 8.0 * u, cy, t, color);
            draw_triangle(
                Vec2::new(cx + 8.0 * u, cy - 5.0 * u),
                Vec2::new(cx + 8.0 * u, cy + 5.0 * u),
                Vec2::new(cx + 14.0 * u, cy),
                color,
            );
        }
    }
}

/// A control's background: surface fill, ghost border, hover and pressed tints, and for an
/// active (switched-on) control a primary border with a soft glow. `alpha` is the HUD fade.
pub fn draw_button(r: Rect, i: Interaction, active: bool, enabled: bool, alpha: f32) {
    let a = alpha * if enabled { 1.0 } else { 0.45 };
    let rad = radius::MD;
    if active {
        draw_rounded_rectangle(r.x - 4.0, r.y - 4.0, r.w + 8.0, r.h + 8.0, rad + 4.0, token(colors::PRIMARY_DIM, 0.10 * a));
    }
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, rad, token(colors::SURFACE_CONTAINER_HIGHEST, a));
    if active {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, rad, token(colors::PRIMARY, 0.16 * a));
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, rad, 1.0, token(colors::PRIMARY, a));
    } else {
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, rad, 1.0, token(colors::OUTLINE_VARIANT, 0.2 * a));
    }
    if i.pressed {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, rad, token(colors::PRIMARY, 0.18 * a));
    } else if i.hovered {
        draw_rounded_rectangle(r.x, r.y, r.w, r.h, rad, token(colors::PRIMARY, 0.10 * a));
    }
}

/// A horizontal slider on `r`. Returns the new value (0–1) while the pointer is down on it.
pub fn slider(r: Rect, value: f32, p: &Pointer, alpha: f32) -> Option<f32> {
    let v = value.clamp(0.0, 1.0);
    let cy = r.center().1;
    draw_rounded_rectangle(r.x, cy - 2.0, r.w, 4.0, 2.0, token(colors::OUTLINE_VARIANT, alpha));
    draw_rounded_rectangle(r.x, cy - 2.0, r.w * v, 4.0, 2.0, token(colors::PRIMARY, alpha));
    draw_circle(r.x + r.w * v, cy, 13.0, token(colors::PRIMARY, 0.25 * alpha));
    draw_circle(r.x + r.w * v, cy, 8.0, token(colors::PRIMARY, alpha));
    let hit = Rect::new(r.x - 12.0, r.y, r.w + 24.0, r.h);
    (p.down && hit.contains(p.x, p.y)).then(|| ((p.x - r.x) / r.w).clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::{WHITE, begin_frame, end_frame, set_virtual_camera};

    #[test]
    fn every_icon_draws_something() {
        let icons = [
            Icon::Play,
            Icon::Volume(0),
            Icon::Volume(3),
            Icon::Muted,
            Icon::Gear,
            Icon::Restart,
            Icon::Leave,
        ];
        for icon in icons {
            let ctx = egui::Context::default();
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(960.0, 540.0))),
                ..Default::default()
            };
            let mut out = ctx.run_ui(input, |ui| {
                begin_frame(ui.ctx());
                set_virtual_camera(crate::gfx::VIRTUAL_W);
                draw_icon(icon, Rect::new(0.0, 0.0, 48.0, 48.0), WHITE);
                end_frame();
            });
            out.textures_delta.clear();
            assert!(!out.shapes.is_empty(), "{icon:?} drew nothing");
        }
    }
}
