//! Immediate-mode drawing and input on top of egui.
//!
//! The screens were written against a small "draw a rectangle, draw some text,
//! was the mouse pressed" API. This module provides that API on egui's painter
//! and input state, so every screen runs on egui without a rewrite.
//!
//! The app calls [`begin_frame`] at the start of each egui pass and
//! [`end_frame`] when it is done. Between the two, the free functions here
//! draw into one egui layer, in call order.
//!
//! Screens draw in a virtual 1920×1080 space ([`set_virtual_camera`]); the
//! layer scales and letterboxes it into the window. [`set_default_camera`]
//! switches back to window coordinates (egui points).

mod color;
mod input;
mod text;
mod text_style;

pub use color::*;
pub use input::*;
pub use text::*;
#[allow(unused_imports)] // consumed by the redesigned screens in later batches
pub use text_style::*;

use platform::time::Instant;
use std::cell::RefCell;

use egui::{Pos2, Rect, Shape, Stroke, pos2, vec2 as evec2};

/// Everything a screen file needs: `use crate::gfx::prelude::*;`.
pub mod prelude {
    pub use super::{
        Color, KeyCode, MouseButton, Vec2, YELLOW, clear_background, draw_line, draw_rectangle,
        draw_rectangle_lines, draw_text, draw_triangle, get_time, is_key_pressed,
        is_mouse_button_down, is_mouse_button_pressed, measure_text, mouse_wheel,
        set_default_camera,
    };
}

/// A 2D vector (only what the screens use).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

impl Vec2 {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }
}

/// The virtual canvas the screens draw on.
pub const VIRTUAL_W: f32 = 1920.0;
pub const VIRTUAL_H: f32 = 1080.0;
/// Narrowest and widest virtual canvas a flexible scene gets.
pub const MIN_FLEX_W: f32 = 1440.0;
pub const MAX_FLEX_W: f32 = 2560.0;

/// The virtual width for a flexible scene: `1080 × window aspect`, clamped to 1440..=2560.
pub fn virtual_width_for(screen_w: f32, screen_h: f32) -> f32 {
    if screen_h <= 0.0 {
        return VIRTUAL_W;
    }
    (VIRTUAL_H * screen_w / screen_h).clamp(MIN_FLEX_W, MAX_FLEX_W)
}

/// Maps drawing coordinates to egui points.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Transform {
    pub scale: f32,
    pub offset: egui::Vec2,
}

impl Transform {
    pub const IDENTITY: Transform = Transform {
        scale: 1.0,
        offset: egui::Vec2::ZERO,
    };

    /// Fit a `virtual_w` × 1080 canvas inside `screen`, centred, keeping its aspect ratio.
    pub fn fit(screen: Rect, virtual_w: f32) -> Self {
        let scale = (screen.width() / virtual_w).min(screen.height() / VIRTUAL_H);
        let offset = evec2(
            screen.min.x + (screen.width() - virtual_w * scale) / 2.0,
            screen.min.y + (screen.height() - VIRTUAL_H * scale) / 2.0,
        );
        Self { scale, offset }
    }

    /// Fit the fixed 1920×1080 canvas inside `screen`.
    pub fn letterbox(screen: Rect) -> Self {
        Self::fit(screen, VIRTUAL_W)
    }

    pub fn apply(&self, x: f32, y: f32) -> Pos2 {
        pos2(
            x * self.scale + self.offset.x,
            y * self.scale + self.offset.y,
        )
    }

    pub fn invert(&self, p: Pos2) -> (f32, f32) {
        (
            (p.x - self.offset.x) / self.scale,
            (p.y - self.offset.y) / self.scale,
        )
    }

    /// The same mapping moved by `dx`, `dy` drawing units: for screen shake, which moves
    /// what is painted but never the pointer mapping.
    pub fn shaken(&self, dx: f32, dy: f32) -> Transform {
        Transform {
            scale: self.scale,
            offset: self.offset + evec2(dx * self.scale, dy * self.scale),
        }
    }
}

struct Frame {
    painter: egui::Painter,
    screen: Rect,
    transform: Transform,
    /// This frame's virtual canvas width (1920 until [`set_virtual_camera`] says otherwise).
    virtual_w: f32,
    virtual_on: bool,
    /// Screen shake in virtual-canvas units: moves what is painted, never the pointer mapping.
    shake: (f32, f32),
    /// A horizontal paint-only shift in virtual units (page transitions); adds to the shake.
    paint_offset: f32,
    /// Shapes outside this rectangle (egui points) are cut off.
    clip: Rect,
    /// Clips saved by [`push_clip`], restored by [`pop_clip`].
    clip_stack: Vec<Rect>,
    /// The clip in force right after each [`push_clip`]: what `set_clip` and `clear_clip`
    /// fall back to, so legacy clipping inside a pushed clip stays inside it. `set_clip` is
    /// now test-only.
    clip_base: Vec<Rect>,
    /// Shapes drawn since the clip last changed.
    shapes: Vec<Shape>,
}

impl Frame {
    /// The transform shapes are painted with: shake and paint offset on top of the mapping.
    fn painted_transform(&self) -> Transform {
        self.transform
            .shaken(self.shake.0 + self.paint_offset, self.shake.1)
    }

    /// Hand the pending shapes to egui with the current clip, keeping draw order.
    fn flush(&mut self) {
        if !self.shapes.is_empty() {
            let shapes = std::mem::take(&mut self.shapes);
            self.painter.with_clip_rect(self.clip).extend(shapes);
        }
    }
}

thread_local! {
    static FRAME: RefCell<Option<Frame>> = const { RefCell::new(None) };
}

fn start_instant() -> Instant {
    use std::sync::OnceLock;
    static START: OnceLock<Instant> = OnceLock::new();
    *START.get_or_init(Instant::now)
}

/// Start drawing a frame into `ctx`. Call once per egui pass, before any screen code.
pub fn begin_frame(ctx: &egui::Context) {
    let screen = ctx.content_rect();
    let layer = egui::LayerId::new(egui::Order::Background, egui::Id::unique("gfx"));
    let painter = egui::Painter::new(ctx.clone(), layer, screen);
    input::capture(ctx);
    text::set_context(ctx);
    FRAME.with_borrow_mut(|f| {
        *f = Some(Frame {
            painter,
            screen,
            transform: Transform::letterbox(screen),
            virtual_w: VIRTUAL_W,
            virtual_on: false,
            shake: (0.0, 0.0),
            paint_offset: 0.0,
            clip: screen,
            clip_stack: Vec::new(),
            clip_base: Vec::new(),
            shapes: Vec::with_capacity(f.as_ref().map_or(1024, |f| f.shapes.capacity())),
        })
    });
}

/// Hand this frame's shapes to egui.
pub fn end_frame() {
    FRAME.with_borrow_mut(|f| {
        if let Some(frame) = f.as_mut() {
            frame.flush();
        }
    });
}

/// Cut off everything drawn from now on outside this rectangle (in the current
/// camera's coordinates), until [`clear_clip`]. Test-only now; scenes use [`push_clip`].
#[cfg(test)]
pub fn set_clip(x: f32, y: f32, w: f32, h: f32) {
    with_frame(|f| {
        f.flush();
        let t = if f.virtual_on {
            f.painted_transform()
        } else {
            Transform::IDENTITY
        };
        let base = f.clip_base.last().copied().unwrap_or(f.screen);
        f.clip = rect(&t, x, y, w.max(0.0), h.max(0.0)).intersect(base);
    });
}

/// Narrow the clip to `x, y, w, h` intersected with the current clip, until the matching
/// [`pop_clip`]. Unlike [`set_clip`] (now test-only) it nests, so widgets can clip without disturbing a
/// scroll area around them.
pub fn push_clip(x: f32, y: f32, w: f32, h: f32) {
    with_frame(|f| {
        f.flush();
        let t = if f.virtual_on {
            f.painted_transform()
        } else {
            Transform::IDENTITY
        };
        f.clip_stack.push(f.clip);
        f.clip = rect(&t, x, y, w.max(0.0), h.max(0.0)).intersect(f.clip);
        f.clip_base.push(f.clip);
    });
}

/// Restore the clip that was current before the last [`push_clip`].
pub fn pop_clip() {
    with_frame(|f| {
        f.flush();
        if let Some(prev) = f.clip_stack.pop() {
            f.clip = prev;
            f.clip_base.pop();
        }
    });
}

/// Stop clipping.
pub fn clear_clip() {
    with_frame(|f| {
        f.flush();
        f.clip = f.clip_base.last().copied().unwrap_or(f.screen);
    });
}

/// Draw in the virtual `virtual_w` × 1080 canvas (letterboxed into the window). Set every
/// frame, so a resized window is picked up at once.
pub fn set_virtual_camera(virtual_w: f32) {
    with_frame(|f| {
        f.virtual_w = virtual_w;
        f.transform = Transform::fit(f.screen, virtual_w);
        f.virtual_on = true;
    });
}

/// Set this frame's virtual width and pointer mapping without switching the drawing camera:
/// call early in the frame so `update` hit-testing agrees with `render`.
pub fn set_virtual_width(virtual_w: f32) {
    with_frame(|f| {
        f.virtual_w = virtual_w;
        f.transform = Transform::fit(f.screen, virtual_w);
    });
}

/// This frame's virtual canvas size.
pub fn virtual_size() -> (f32, f32) {
    let w = FRAME.with_borrow(|f| f.as_ref().map_or(VIRTUAL_W, |f| f.virtual_w));
    (w, VIRTUAL_H)
}

/// Shift everything painted from now on by `dx`, `dy` virtual px (screen shake). Reset every
/// frame; [`virtual_transform`] and so the pointer mapping stay put.
pub fn set_shake(dx: f32, dy: f32) {
    with_frame(|f| {
        f.flush();
        f.shake = (dx, dy);
    });
}

/// Shift everything painted from now on by `dx` virtual px, until [`clear_paint_offset`]
/// (page transitions). Like the shake it moves painting only, never the pointer mapping, and
/// the two add up when both are active.
pub fn set_paint_offset(dx: f32) {
    with_frame(|f| {
        f.flush();
        f.paint_offset = dx;
    });
}

/// Stop shifting what is painted.
pub fn clear_paint_offset() {
    set_paint_offset(0.0);
}

/// Draw in window coordinates (egui points).
pub fn set_default_camera() {
    with_frame(|f| f.virtual_on = false);
}

/// The virtual-canvas transform for this frame.
pub fn virtual_transform() -> Transform {
    FRAME.with_borrow(|f| f.as_ref().map_or(Transform::IDENTITY, |f| f.transform))
}

/// The window's size in egui points.
pub fn screen_size() -> egui::Vec2 {
    FRAME.with_borrow(|f| {
        f.as_ref()
            .map_or(evec2(VIRTUAL_W, VIRTUAL_H), |f| f.screen.size())
    })
}

pub fn screen_width() -> f32 {
    screen_size().x
}

pub fn screen_height() -> f32 {
    screen_size().y
}

fn with_frame(draw: impl FnOnce(&mut Frame)) {
    FRAME.with_borrow_mut(|f| {
        if let Some(frame) = f.as_mut() {
            draw(frame);
        }
    });
}

/// Run `draw` with the current transform; no-op outside a frame.
fn paint(draw: impl FnOnce(&Transform, &mut Vec<Shape>)) {
    with_frame(|f| {
        let t = if f.virtual_on {
            f.painted_transform()
        } else {
            Transform::IDENTITY
        };
        draw(&t, &mut f.shapes);
    });
}

fn rect(t: &Transform, x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_max(t.apply(x, y), t.apply(x + w, y + h))
}

pub fn clear_background(color: Color) {
    with_frame(|f| {
        f.shapes.clear();
        f.shapes
            .push(Shape::rect_filled(f.screen, 0.0, color.to_egui()));
    });
}

pub fn draw_rectangle(x: f32, y: f32, w: f32, h: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::rect_filled(
            rect(t, x, y, w, h),
            0.0,
            color.to_egui(),
        ))
    });
}

/// An outline drawn inside the rectangle, like the old API.
pub fn draw_rectangle_lines(x: f32, y: f32, w: f32, h: f32, thickness: f32, color: Color) {
    if color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::rect_stroke(
            rect(t, x, y, w, h),
            0.0,
            Stroke::new(thickness * t.scale, color.to_egui()),
            egui::StrokeKind::Inside,
        ))
    });
}

fn corner(t: &Transform, radius: f32) -> egui::CornerRadius {
    egui::CornerRadius::same((radius * t.scale).round().clamp(0.0, 255.0) as u8)
}

fn corners(t: &Transform, [nw, ne, se, sw]: [f32; 4]) -> egui::CornerRadius {
    let r = |v: f32| (v * t.scale).round().clamp(0.0, 255.0) as u8;
    egui::CornerRadius {
        nw: r(nw),
        ne: r(ne),
        se: r(se),
        sw: r(sw),
    }
}

/// A filled rectangle with rounded corners (`radius` in drawing units).
pub fn draw_rounded_rectangle(x: f32, y: f32, w: f32, h: f32, radius: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::rect_filled(
            rect(t, x, y, w, h),
            corner(t, radius),
            color.to_egui(),
        ))
    });
}

/// A filled rectangle with a radius per corner: `[top-left, top-right, bottom-right,
/// bottom-left]`, in drawing units.
pub fn draw_rounded_rectangle_corners(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radii: [f32; 4],
    color: Color,
) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::rect_filled(
            rect(t, x, y, w, h),
            corners(t, radii),
            color.to_egui(),
        ))
    });
}

/// A soft drop shadow under a rounded rectangle (black, `s.alpha` opacity).
pub fn draw_shadow(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    s: neothesia_core::design::studio::shadow::Shadow,
) {
    if w <= 0.0 || h <= 0.0 || s.alpha <= 0.0 {
        return;
    }
    paint(|t, shapes| {
        let shadow = egui::epaint::Shadow {
            offset: [0, (s.y * t.scale).round().clamp(-128.0, 127.0) as i8],
            blur: (s.blur * t.scale).round().clamp(0.0, 255.0) as u8,
            spread: 0,
            color: egui::Color32::from_black_alpha(
                (s.alpha.clamp(0.0, 1.0) * opacity() * 255.0).round() as u8,
            ),
        };
        shapes.push(
            shadow
                .as_shape(rect(t, x, y, w, h), corner(t, radius))
                .into(),
        );
    });
}

/// A texture uploaded with [`upload_image`]; dropping the last clone frees it.
#[derive(Clone)]
pub struct ImageHandle(egui::TextureHandle);

impl ImageHandle {
    pub fn size(&self) -> (u32, u32) {
        let [w, h] = self.0.resolution();
        (w as u32, h as u32)
    }
}

/// Upload straight-alpha RGBA pixels as a texture with linear filtering.
///
/// Needs the egui context of the current frame, so it returns `None` outside a gfx frame
/// (between [`begin_frame`] and [`end_frame`]) or when `rgba` is not `w * h * 4` bytes.
pub fn upload_image(name: &str, rgba: &[u8], w: u32, h: u32) -> Option<ImageHandle> {
    if w == 0 || h == 0 || rgba.len() != (w as usize) * (h as usize) * 4 {
        return None;
    }
    let mut out = None;
    with_frame(|f| {
        let image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba);
        out = Some(ImageHandle(f.painter.ctx().load_texture(
            name,
            image,
            egui::TextureOptions::LINEAR,
        )));
    });
    out
}

/// The UV rectangle (u0, v0, u1, v1) that centre-crops an `iw`x`ih` image to the aspect
/// ratio of a `w`x`h` rectangle.
pub fn cover_uv(iw: f32, ih: f32, w: f32, h: f32) -> (f32, f32, f32, f32) {
    if iw <= 0.0 || ih <= 0.0 || w <= 0.0 || h <= 0.0 {
        return (0.0, 0.0, 1.0, 1.0);
    }
    let (image_aspect, rect_aspect) = (iw / ih, w / h);
    if image_aspect > rect_aspect {
        let f = rect_aspect / image_aspect;
        ((1.0 - f) / 2.0, 0.0, (1.0 + f) / 2.0, 1.0)
    } else {
        let f = image_aspect / rect_aspect;
        (0.0, (1.0 - f) / 2.0, 1.0, (1.0 + f) / 2.0)
    }
}

/// Fill a rounded rectangle with `img`, centre-cropped to cover it. `tint` multiplies the
/// pixels (white leaves them unchanged).
#[allow(dead_code)] // the spec'd all-corners form; the media card uses the per-corner one
pub fn draw_image_cover(
    img: &ImageHandle,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    tint: Color,
) {
    draw_image_cover_corners(img, x, y, w, h, [radius; 4], tint);
}

/// [`draw_image_cover`] with a radius per corner: `[top-left, top-right, bottom-right,
/// bottom-left]`.
pub fn draw_image_cover_corners(
    img: &ImageHandle,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radii: [f32; 4],
    tint: Color,
) {
    if w <= 0.0 || h <= 0.0 || tint.a <= 0.0 {
        return;
    }
    let (iw, ih) = img.size();
    let (u0, v0, u1, v1) = cover_uv(iw as f32, ih as f32, w, h);
    let uv = Rect::from_min_max(pos2(u0, v0), pos2(u1, v1));
    paint(|t, s| {
        s.push(
            egui::epaint::RectShape::filled(rect(t, x, y, w, h), corners(t, radii), tint.to_egui())
                .with_texture(img.0.id(), uv)
                .into(),
        )
    });
}

/// A stroked circular arc with round ends. Angles in radians, 0 points right and
/// positive sweeps clockwise on screen (y grows downwards).
pub fn draw_arc(
    cx: f32,
    cy: f32,
    r: f32,
    start_rad: f32,
    sweep_rad: f32,
    thickness: f32,
    color: Color,
) {
    if r <= 0.0 || thickness <= 0.0 || sweep_rad == 0.0 || color.a <= 0.0 {
        return;
    }
    let points = arc_points(start_rad, sweep_rad)
        .into_iter()
        .map(|(c, s)| (cx + r * c, cy + r * s))
        .collect::<Vec<_>>();
    paint(|t, shapes| {
        let pts: Vec<Pos2> = points.iter().map(|&(x, y)| t.apply(x, y)).collect();
        let mut path =
            egui::epaint::PathShape::line(pts, Stroke::new(thickness * t.scale, color.to_egui()));
        path.stroke.kind = egui::StrokeKind::Middle;
        shapes.push(path.into());
        // Round ends.
        let cap = thickness * t.scale / 2.0;
        for &(x, y) in [points.first(), points.last()].into_iter().flatten() {
            shapes.push(Shape::circle_filled(t.apply(x, y), cap, color.to_egui()));
        }
    });
}

/// Unit-circle points (cos, sin) along an arc: at least 64 segments per full turn.
fn arc_points(start: f32, sweep: f32) -> Vec<(f32, f32)> {
    let segments = ((sweep.abs() / std::f32::consts::TAU) * 64.0)
        .ceil()
        .max(2.0) as usize;
    (0..=segments)
        .map(|i| {
            let a = start + sweep * i as f32 / segments as f32;
            (a.cos(), a.sin())
        })
        .collect()
}

/// A rounded outline drawn inside the rectangle.
pub fn draw_rounded_rectangle_lines(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    radius: f32,
    thickness: f32,
    color: Color,
) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::rect_stroke(
            rect(t, x, y, w, h),
            corner(t, radius),
            Stroke::new(thickness * t.scale, color.to_egui()),
            egui::StrokeKind::Inside,
        ))
    });
}

pub fn draw_circle(x: f32, y: f32, r: f32, color: Color) {
    if r <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::circle_filled(
            t.apply(x, y),
            r * t.scale,
            color.to_egui(),
        ))
    });
}

pub fn draw_circle_lines(x: f32, y: f32, r: f32, thickness: f32, color: Color) {
    if r <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::circle_stroke(
            t.apply(x, y),
            r * t.scale,
            Stroke::new(thickness * t.scale, color.to_egui()),
        ))
    });
}

pub fn draw_line(x1: f32, y1: f32, x2: f32, y2: f32, thickness: f32, color: Color) {
    if color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::line_segment(
            [t.apply(x1, y1), t.apply(x2, y2)],
            Stroke::new(thickness * t.scale, color.to_egui()),
        ))
    });
}

pub fn draw_triangle(v1: Vec2, v2: Vec2, v3: Vec2, color: Color) {
    if color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::convex_polygon(
            vec![
                t.apply(v1.x, v1.y),
                t.apply(v2.x, v2.y),
                t.apply(v3.x, v3.y),
            ],
            color.to_egui(),
            Stroke::NONE,
        ))
    });
}

/// Put `text` on the system clipboard (through egui, which the window backend serves).
pub fn copy_text(text: String) {
    #[cfg(test)]
    COPIED.with_borrow_mut(|c| *c = Some(text.clone()));
    with_frame(|f| f.painter.ctx().copy_text(text));
}

#[cfg(test)]
thread_local! {
    static COPIED: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// What [`copy_text`] last received on this thread, taken.
#[cfg(test)]
pub fn take_copied() -> Option<String> {
    COPIED.with_borrow_mut(Option::take)
}

/// A filled convex polygon, anti-aliased. Points run clockwise on screen.
pub fn draw_convex(points: &[Vec2], color: Color) {
    if points.len() < 3 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        s.push(Shape::convex_polygon(
            points.iter().map(|p| t.apply(p.x, p.y)).collect(),
            color.to_egui(),
            Stroke::NONE,
        ))
    });
}

/// A rectangle shading from `top` at its top edge to `bottom` at its bottom edge.
pub fn draw_gradient_rect(area: crate::ui::layout::Rect, top: Color, bottom: Color) {
    if area.w <= 0.0 || area.h <= 0.0 || (top.a <= 0.0 && bottom.a <= 0.0) {
        return;
    }
    paint(|t, s| {
        let r = rect(t, area.x, area.y, area.w, area.h);
        let mut mesh = egui::Mesh::default();
        let (top, bottom) = (top.to_egui(), bottom.to_egui());
        mesh.colored_vertex(r.left_top(), top);
        mesh.colored_vertex(r.right_top(), top);
        mesh.colored_vertex(r.right_bottom(), bottom);
        mesh.colored_vertex(r.left_bottom(), bottom);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        s.push(Shape::mesh(mesh));
    });
}

/// Triangles sharing edges, with no anti-aliasing so no seam shows between them. For a
/// concave shape; smooth its outline with lines of the same colour.
pub fn draw_triangles(points: &[Vec2], triangles: &[[u32; 3]], color: Color) {
    if color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        let fill = color.to_egui();
        let mut mesh = egui::Mesh::default();
        for p in points {
            mesh.colored_vertex(t.apply(p.x, p.y), fill);
        }
        for &[a, b, c] in triangles {
            mesh.add_triangle(a, b, c);
        }
        s.push(Shape::mesh(mesh));
    });
}

/// [`draw_gradient_rect`] from the left edge to the right one.
pub fn draw_gradient_rect_across(area: crate::ui::layout::Rect, left: Color, right: Color) {
    if area.w <= 0.0 || area.h <= 0.0 || (left.a <= 0.0 && right.a <= 0.0) {
        return;
    }
    paint(|t, s| {
        let r = rect(t, area.x, area.y, area.w, area.h);
        let mut mesh = egui::Mesh::default();
        let (left, right) = (left.to_egui(), right.to_egui());
        mesh.colored_vertex(r.left_top(), left);
        mesh.colored_vertex(r.right_top(), right);
        mesh.colored_vertex(r.right_bottom(), right);
        mesh.colored_vertex(r.left_bottom(), left);
        mesh.add_triangle(0, 1, 2);
        mesh.add_triangle(0, 2, 3);
        s.push(Shape::mesh(mesh));
    });
}

/// A line through `points`, `thickness` wide.
pub fn draw_polyline(points: &[Vec2], thickness: f32, color: Color) {
    if points.len() < 2 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        let points = points.iter().map(|p| t.apply(p.x, p.y)).collect();
        let stroke = Stroke::new(thickness * t.scale, color.to_egui());
        s.push(egui::epaint::PathShape::line(points, stroke).into());
    });
}

/// Every corner of a convex polygon moved `by` px inwards (outwards when negative), along
/// both its edges.
fn inset_convex(points: &[Vec2], by: f32) -> Vec<Vec2> {
    let n = points.len();
    // Which way the corners go round.
    let turn: f32 = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            a.x * b.y - b.x * a.y
        })
        .sum::<f32>()
        .signum();
    let normal = |a: Vec2, b: Vec2| {
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = dx.hypot(dy).max(1e-6);
        Vec2::new(-dy / len * turn, dx / len * turn)
    };
    (0..n)
        .map(|i| {
            let p = points[i];
            let before = normal(points[(i + n - 1) % n], p);
            let after = normal(p, points[(i + 1) % n]);
            // Very sharp corners are cut short instead of running away.
            let k = by / (1.0 + before.x * after.x + before.y * after.y).max(0.25);
            Vec2::new(
                p.x + (before.x + after.x) * k,
                p.y + (before.y + after.y) * k,
            )
        })
        .collect()
}

/// A mesh of the polygon grown or shrunk by each distance (inwards when positive) in its
/// colour, joined ring to ring; the innermost ring is filled when `fill` is set.
fn draw_rings(points: &[Vec2], rings: &[(f32, egui::Color32)], fill: bool, t: &Transform) -> Shape {
    let mut mesh = egui::Mesh::default();
    for &(by, colour) in rings {
        for p in inset_convex(points, by) {
            mesh.colored_vertex(t.apply(p.x, p.y), colour);
        }
    }
    let n = points.len() as u32;
    for ring in 0..rings.len() as u32 - 1 {
        for i in 0..n {
            let (a, b) = (ring * n + i, ring * n + (i + 1) % n);
            mesh.add_triangle(a, b, b + n);
            mesh.add_triangle(a, b + n, a + n);
        }
    }
    if fill {
        let last = (rings.len() as u32 - 1) * n;
        for i in 1..n - 1 {
            mesh.add_triangle(last, last + i, last + i + 1);
        }
    }
    Shape::mesh(mesh)
}

/// [`draw_convex`] for thin and sharp-cornered shapes: its soft edge never runs out into a
/// spike past a corner.
pub fn draw_convex_soft(points: &[Vec2], color: Color) {
    if points.len() < 3 || color.a <= 0.0 {
        return;
    }
    paint(|t, s| {
        // Half a physical px of feathering on each side of the edge.
        let soft = 0.5 / t.scale;
        let rings = [(-soft, egui::Color32::TRANSPARENT), (soft, color.to_egui())];
        s.push(draw_rings(points, &rings, true, t));
    });
}

/// The border of a convex polygon, `width` wide and wholly inside it, with soft edges and
/// no spikes at the corners. The width is cut where the polygon is too small for it.
pub fn draw_convex_ring(points: &[Vec2], width: f32, color: Color) {
    let n = points.len();
    if n < 3 || color.a <= 0.0 {
        return;
    }
    let shortest = (0..n)
        .map(|i| {
            let (a, b) = (points[i], points[(i + 1) % n]);
            (b.x - a.x).hypot(b.y - a.y)
        })
        .fold(f32::INFINITY, f32::min);
    let width = width.min(shortest * 0.4);
    paint(|t, s| {
        let soft = 0.5 / t.scale;
        let solid = color.to_egui();
        let clear = egui::Color32::TRANSPARENT;
        let rings = [
            (-soft, clear),
            (soft, solid),
            (width - soft, solid),
            (width + soft, clear),
        ];
        s.push(draw_rings(points, &rings, false, t));
    });
}

/// A soft coloured glow around a rounded rectangle.
pub fn draw_glow([x, y, w, h]: [f32; 4], radius: f32, blur: f32, spread: f32, color: Color) {
    if w <= 0.0 || h <= 0.0 || color.a <= 0.0 {
        return;
    }
    paint(|t, shapes| {
        let glow = egui::epaint::Shadow {
            offset: [0, 0],
            blur: (blur * t.scale).round().clamp(0.0, 255.0) as u8,
            spread: (spread * t.scale).round().clamp(0.0, 255.0) as u8,
            color: color.to_egui(),
        };
        shapes.push(glow.as_shape(rect(t, x, y, w, h), corner(t, radius)).into());
    });
}

/// Seconds since the app started.
pub fn get_time() -> f64 {
    start_instant().elapsed().as_secs_f64()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_polygon_is_inset_by_the_same_width_on_every_side_in_either_direction() {
        let square = [
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
        ];
        let mut back = square;
        back.reverse();
        for points in [square, back] {
            for (p, inner) in points.iter().zip(inset_convex(&points, 2.0)) {
                assert!((inner.x - p.x.clamp(2.0, 8.0)).abs() < 1e-4);
                assert!((inner.y - p.y.clamp(2.0, 8.0)).abs() < 1e-4);
            }
        }
        // A needle-like corner does not shoot off.
        let needle = [
            Vec2::new(0.0, 0.0),
            Vec2::new(100.0, 1.0),
            Vec2::new(100.0, -1.0),
        ];
        assert!(inset_convex(&needle, 2.0)[0].x.abs() < 20.0);
    }

    #[test]
    fn letterbox_fits_and_centres() {
        let t = Transform::letterbox(Rect::from_min_size(Pos2::ZERO, evec2(1280.0, 720.0)));
        assert!((t.scale - 2.0 / 3.0).abs() < 1e-6);
        assert_eq!(t.offset, egui::Vec2::ZERO);

        // A taller window gets bars above and below.
        let t = Transform::letterbox(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 1080.0)));
        assert!((t.scale - 0.5).abs() < 1e-6);
        assert_eq!(t.offset, evec2(0.0, (1080.0 - 540.0) / 2.0));
        let p = t.apply(1920.0, 1080.0);
        assert_eq!(p, pos2(960.0, 810.0));
        assert_eq!(t.invert(p), (1920.0, 1080.0));
    }

    #[test]
    fn virtual_width_clamps_to_flex_range() {
        assert_eq!(virtual_width_for(1920.0, 1080.0), 1920.0);
        assert_eq!(virtual_width_for(1440.0, 1080.0), 1440.0);
        assert_eq!(virtual_width_for(2560.0, 1080.0), 2560.0);
        assert_eq!(virtual_width_for(1000.0, 1000.0), 1440.0);
        assert_eq!(virtual_width_for(4000.0, 1000.0), 2560.0);
    }

    #[test]
    fn fit_centres_and_round_trips_for_wide_and_boxy_windows() {
        // 21:9 window, flexible width 2520 fills it exactly.
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(2520.0, 1080.0));
        let w = virtual_width_for(screen.width(), screen.height());
        let t = Transform::fit(screen, w);
        assert!((t.scale - 1.0).abs() < 1e-6);
        assert_eq!(t.offset, egui::Vec2::ZERO);
        // 4:3 window: clamps to 1440 and pillarboxes nothing wider than needed.
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(1024.0, 768.0));
        let w = virtual_width_for(screen.width(), screen.height());
        assert!((w - 1440.0).abs() < 1.0);
        let t = Transform::fit(screen, w);
        let p = t.apply(w, 1080.0);
        assert!(p.x <= 1024.5 && p.y <= 768.5);
        // A very wide window is pillarboxed: the canvas is centred.
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(4000.0, 1000.0));
        let t = Transform::fit(screen, 2560.0);
        assert!(t.offset.x > 0.0);
        assert!((t.offset.x * 2.0 + 2560.0 * t.scale - 4000.0).abs() < 1e-3);
        for (x, y) in [(0.0, 0.0), (100.0, 50.0), (2560.0, 1080.0)] {
            let (rx, ry) = t.invert(t.apply(x, y));
            assert!((rx - x).abs() < 1e-3 && (ry - y).abs() < 1e-3);
        }
    }

    #[test]
    fn fit_round_trips_exact_4_3_and_shake_keeps_mapping() {
        let pts = [(0.0, 0.0), (100.0, 50.0), (1440.0, 1080.0), (2000.0, 900.0)];
        for (sw, sh) in [(2520.0, 1080.0), (1024.0, 768.0), (4000.0, 1000.0)] {
            let screen = Rect::from_min_size(Pos2::ZERO, evec2(sw, sh));
            let t = Transform::fit(screen, virtual_width_for(sw, sh));
            for (x, y) in pts {
                let (rx, ry) = t.invert(t.apply(x, y));
                assert!((rx - x).abs() < 1e-3 && (ry - y).abs() < 1e-3, "{sw}x{sh}");
            }
        }
        // 4:3: width clamps to 1440; height limits the scale; centred horizontally.
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(1024.0, 768.0));
        let t = Transform::fit(screen, 1440.0);
        let scale = 768.0 / 1080.0;
        assert!((t.scale - scale).abs() < 1e-6);
        assert!((t.offset.x - (1024.0 - 1440.0 * scale) / 2.0).abs() < 1e-3);
        assert!(t.offset.y.abs() < 1e-3);
        // Shake moves paint only: same scale, offset shifted by exactly the shake.
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(2560.0, 1080.0));
        let t = Transform::fit(screen, 2560.0);
        let s = t.shaken(0.0, 0.0);
        assert_eq!((s.scale, s.offset), (t.scale, t.offset));
        let s = t.shaken(4.0, -2.0);
        assert_eq!(s.scale, t.scale);
        assert_eq!(s.offset, t.offset + evec2(4.0 * t.scale, -2.0 * t.scale));
    }

    #[test]
    fn set_virtual_width_updates_pointer_mapping_without_camera() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(2160.0, 1080.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            let before = virtual_transform();
            set_virtual_width(2160.0);
            assert_eq!(virtual_size(), (2160.0, VIRTUAL_H));
            assert_eq!(
                virtual_transform(),
                Transform::fit(ui.ctx().content_rect(), 2160.0)
            );
            assert_ne!(before, virtual_transform());
            end_frame();
        });
        out.textures_delta.clear();
    }

    #[test]
    fn virtual_camera_sets_this_frames_size() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(2000.0, 1000.0))),
            ..Default::default()
        };
        let mut seen = (0.0, 0.0);
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            assert_eq!(virtual_size(), (VIRTUAL_W, VIRTUAL_H));
            set_virtual_camera(virtual_width_for(2000.0, 1000.0));
            seen = virtual_size();
            end_frame();
        });
        out.textures_delta.clear();
        assert_eq!(seen, (2160.0, 1080.0));
    }

    #[test]
    fn clipping_applies_to_shapes_drawn_inside_it_only() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            draw_rectangle(0.0, 0.0, 100.0, 100.0, WHITE);
            set_clip(0.0, 200.0, 1920.0, 400.0);
            draw_rectangle(0.0, 0.0, 100.0, 1000.0, WHITE);
            clear_clip();
            draw_rectangle(0.0, 0.0, 50.0, 50.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let clips: Vec<Rect> = out
            .shapes
            .iter()
            .filter(|s| matches!(s.shape, Shape::Rect(_)))
            .map(|s| s.clip_rect)
            .collect();
        let screen = Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0));
        // Virtual 1920×1080 at half size: the clip is y 100..300 in points.
        let clipped = Rect::from_min_max(pos2(0.0, 100.0), pos2(960.0, 300.0));
        assert_eq!(clips, vec![screen, clipped, screen]);
    }

    #[test]
    fn polygons_and_gradients_follow_the_transform_and_the_clip() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            push_clip(0.0, 0.0, 200.0, 200.0);
            set_paint_offset(20.0);
            draw_convex(
                &[
                    Vec2::new(0.0, 0.0),
                    Vec2::new(100.0, 0.0),
                    Vec2::new(100.0, 100.0),
                ],
                WHITE,
            );
            draw_gradient_rect(
                crate::ui::layout::Rect::new(0.0, 0.0, 100.0, 40.0),
                WHITE,
                Color::new(1.0, 1.0, 1.0, 0.0),
            );
            clear_paint_offset();
            pop_clip();
            end_frame();
        });
        out.textures_delta.clear();
        assert_eq!(out.shapes.len(), 2);
        // Half-size window: 20 virtual px of paint offset is 10 points.
        for shape in &out.shapes {
            let bounds = shape.shape.visual_bounding_rect();
            assert!((bounds.min.x - 10.0).abs() < 1.0, "{bounds:?}");
            assert!((bounds.max.x - 60.0).abs() < 1.0, "{bounds:?}");
            // The clip was set before the offset, so it stays put.
            assert_eq!(shape.clip_rect.max, pos2(100.0, 100.0));
        }
    }

    #[test]
    fn drawing_outside_a_frame_is_a_no_op() {
        draw_rectangle(0.0, 0.0, 10.0, 10.0, WHITE);
        draw_text("hi", 0.0, 0.0, 20.0, WHITE);
        assert_eq!(screen_width(), VIRTUAL_W);
    }

    #[test]
    fn shaken_moves_drawing_not_input() {
        let t = Transform::letterbox(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0)));
        let s = t.shaken(3.0, -2.0);
        assert_eq!(s.scale, t.scale);
        let moved = s.apply(10.0, 10.0);
        let expected = t.apply(13.0, 8.0);
        assert!((moved.x - expected.x).abs() < 1e-4 && (moved.y - expected.y).abs() < 1e-4);
        // The unshaken transform still maps the same point as before.
        assert_eq!(t.invert(t.apply(10.0, 10.0)), (10.0, 10.0));
    }

    #[test]
    fn set_shake_moves_painting_but_not_the_pointer_mapping() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut mapping = (Transform::IDENTITY, Transform::IDENTITY);
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            mapping.0 = virtual_transform();
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            set_shake(8.0, -4.0);
            mapping.1 = virtual_transform();
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        assert_eq!(
            mapping.0, mapping.1,
            "input mapping must not move with the shake"
        );
        let rects: Vec<Rect> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some(r.rect),
                _ => None,
            })
            .collect();
        assert_eq!(rects.len(), 2);
        // Half-size window: 8 virtual px right is 4 points, 4 up is 2 points.
        assert!((rects[1].min.x - rects[0].min.x - 4.0).abs() < 0.01);
        assert!((rects[1].min.y - rects[0].min.y + 2.0).abs() < 0.01);
    }

    #[test]
    fn paint_offset_composes_with_shake_and_leaves_the_mapping_alone() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut mapping = (Transform::IDENTITY, Transform::IDENTITY);
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            mapping.0 = virtual_transform();
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            set_paint_offset(16.0);
            mapping.1 = virtual_transform();
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            set_shake(8.0, 0.0);
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            clear_paint_offset();
            set_shake(0.0, 0.0);
            draw_rectangle(100.0, 100.0, 50.0, 50.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        assert_eq!(mapping.0, mapping.1);
        let xs: Vec<f32> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some(r.rect.min.x),
                _ => None,
            })
            .collect();
        assert_eq!(xs.len(), 4);
        // Half-size window: 16 virtual px is 8 points; shake 8 adds 4 more.
        assert!((xs[1] - xs[0] - 8.0).abs() < 0.01);
        assert!((xs[2] - xs[0] - 12.0).abs() < 0.01);
        assert!((xs[3] - xs[0]).abs() < 0.01);
    }

    #[test]
    fn push_clip_nests_and_pop_restores() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            set_clip(0.0, 0.0, 400.0, 400.0);
            push_clip(100.0, 100.0, 1000.0, 100.0);
            draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            pop_clip();
            draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let clips: Vec<Rect> = out.shapes.iter().map(|s| s.clip_rect).collect();
        // Half-size window: virtual px are halved.
        assert_eq!(
            clips[0],
            Rect::from_min_max(pos2(50.0, 50.0), pos2(200.0, 100.0))
        );
        assert_eq!(
            clips[1],
            Rect::from_min_max(pos2(0.0, 0.0), pos2(200.0, 200.0))
        );
    }

    #[test]
    fn legacy_clip_calls_stay_inside_a_pushed_clip() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            push_clip(100.0, 100.0, 200.0, 200.0);
            set_clip(0.0, 0.0, 2000.0, 2000.0);
            draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            clear_clip();
            draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            pop_clip();
            draw_rectangle(0.0, 0.0, 2000.0, 2000.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let clips: Vec<Rect> = out.shapes.iter().map(|s| s.clip_rect).collect();
        let pushed = Rect::from_min_max(pos2(50.0, 50.0), pos2(150.0, 150.0));
        assert_eq!(clips[0], pushed, "set_clip intersects with the pushed clip");
        assert_eq!(clips[1], pushed, "clear_clip restores the pushed clip");
        assert_eq!(
            clips[2],
            Rect::from_min_max(pos2(0.0, 0.0), pos2(960.0, 540.0))
        );
    }

    #[test]
    fn cover_uv_centre_crops_to_the_rect_aspect() {
        // A wide image into a square: the middle half of the width.
        let (u0, v0, u1, v1) = cover_uv(200.0, 100.0, 50.0, 50.0);
        assert_eq!((v0, v1), (0.0, 1.0));
        assert!((u0 - 0.25).abs() < 1e-6 && (u1 - 0.75).abs() < 1e-6);
        // A tall image into a wide rect: the middle of the height.
        let (u0, v0, u1, v1) = cover_uv(100.0, 200.0, 100.0, 50.0);
        assert_eq!((u0, u1), (0.0, 1.0));
        assert!((v0 - 0.375).abs() < 1e-6 && (v1 - 0.625).abs() < 1e-6);
        assert_eq!(cover_uv(100.0, 100.0, 10.0, 10.0), (0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    fn upload_outside_a_frame_is_none_and_a_cover_is_a_textured_rect() {
        assert!(upload_image("x", &[0; 16], 2, 2).is_none());
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            assert!(upload_image("bad", &[0; 3], 2, 2).is_none());
            let img = upload_image("t", &[255; 16], 2, 2).expect("uploaded");
            assert_eq!(img.size(), (2, 2));
            draw_image_cover(&img, 0.0, 0.0, 100.0, 50.0, 10.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let textured = out.shapes.iter().any(|s| {
            matches!(&s.shape, Shape::Rect(r) if r.brush.is_some() && r.corner_radius == egui::CornerRadius::same(5))
        });
        assert!(textured);
    }

    #[test]
    fn rounded_rectangle_draws_a_rect_with_corner_radius() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            draw_rounded_rectangle(0.0, 0.0, 100.0, 100.0, 10.0, WHITE);
            draw_rounded_rectangle_lines(0.0, 0.0, 100.0, 100.0, 10.0, 2.0, WHITE);
            draw_rounded_rectangle(0.0, 0.0, 0.0, 100.0, 10.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let rects: Vec<&egui::epaint::RectShape> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some(r),
                _ => None,
            })
            .collect();
        // Filled + outline; the zero-width one is skipped.
        assert_eq!(rects.len(), 2);
        // Half-size window: 10 virtual px is 5 points.
        assert_eq!(rects[0].corner_radius, egui::CornerRadius::same(5));
        assert_eq!(rects[1].corner_radius, egui::CornerRadius::same(5));
    }
}

#[cfg(test)]
mod shape_tests {
    use super::*;

    #[test]
    fn full_turn_arc_has_at_least_64_segments() {
        let pts = arc_points(0.0, std::f32::consts::TAU);
        assert!(pts.len() > 64, "{}", pts.len());
        assert_eq!(pts[0], (1.0, 0.0));
    }

    #[test]
    fn quarter_arc_ends_at_bottom() {
        let pts = arc_points(0.0, std::f32::consts::FRAC_PI_2);
        let (c, s) = *pts.last().unwrap();
        assert!(c.abs() < 1e-5 && (s - 1.0).abs() < 1e-5);
    }

    #[test]
    fn opacity_multiplies_and_nests() {
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, evec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            begin_frame(ui.ctx());
            set_virtual_camera(VIRTUAL_W);
            with_opacity(0.5, || {
                draw_rectangle(0.0, 0.0, 10.0, 10.0, WHITE);
                with_opacity(0.5, || draw_rectangle(20.0, 0.0, 10.0, 10.0, WHITE));
                draw_circle(50.0, 5.0, 5.0, WHITE);
            });
            draw_rectangle(80.0, 0.0, 10.0, 10.0, WHITE);
            end_frame();
        });
        out.textures_delta.clear();
        let alphas: Vec<u8> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r) => Some(r.fill.a()),
                Shape::Circle(c) => Some(c.fill.a()),
                _ => None,
            })
            .collect();
        assert_eq!(alphas, vec![128, 64, 128, 255]);
        assert_eq!(opacity(), 1.0);
    }
}
