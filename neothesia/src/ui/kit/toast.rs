//! Toasts: transient messages stacked at the bottom right of the canvas.
//!
//! [`Toasts`] owns the list. Expiry and hover-pause run inside [`Toasts::render`], on the
//! kit clock (`input().now`), so it must be called inside a kit frame.

use neothesia_core::design::studio::{TextStyle, motion, radius, space};

use super::anim::tween;
use super::button::{hit_rect, with_alpha};
use super::display::{ChipTone, popover_shadow, tone_color};
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{Layer, Visual, block_rect, interact, with_layer};
use crate::gfx::{
    draw_circle, draw_rounded_rectangle, draw_rounded_rectangle_corners,
    draw_rounded_rectangle_lines, draw_shadow, draw_styled, text_width, wrap_lines,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const TOAST_W: f32 = 420.0;
const MARGIN: f32 = 24.0;
const GAP: f32 = 12.0;
/// At most this many toasts exist. On overflow the oldest non-Error toast goes first, so an
/// Error (which stays until closed) is only dropped when every toast is an Error.
const MAX_VISIBLE: usize = 4;
const MIN_H: f32 = 64.0;
const STRIPE: f32 = 4.0;
const PAD: f32 = 16.0;
const ICON_D: f32 = 32.0;
const INNER_GAP: f32 = 12.0;
const CLOSE_SIZE: f32 = 32.0;
const CLOSE_INSET: f32 = 8.0;
const SLIDE: f32 = 12.0;
/// Seconds an Info, Success or Warning toast stays.
const LIFETIME: f64 = 4.0;
const TEXT: TextStyle = TextStyle::Small;
/// Longer messages are cut.
const TEXT_LINES: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ToastKind {
    Info,
    Success,
    Warning,
    Error,
}

fn tone(kind: ToastKind) -> ChipTone {
    match kind {
        ToastKind::Info => ChipTone::Info,
        ToastKind::Success => ChipTone::Success,
        ToastKind::Warning => ChipTone::Warning,
        ToastKind::Error => ChipTone::Danger,
    }
}

fn icon(kind: ToastKind) -> Icon {
    match kind {
        ToastKind::Info => Icon::Info,
        ToastKind::Success => Icon::Check,
        ToastKind::Warning => Icon::Warning,
        ToastKind::Error => Icon::Error,
    }
}

/// Where the parts of a toast sit inside `rect`.
struct Geometry {
    icon_cx: f32,
    text_x: f32,
    text_w: f32,
    action: Option<Rect>,
    close: Rect,
}

fn geometry(rect: Rect, action: Option<&str>) -> Geometry {
    let close = Rect::new(
        rect.right() - CLOSE_INSET - CLOSE_SIZE,
        rect.y + (rect.h - CLOSE_SIZE) / 2.0,
        CLOSE_SIZE,
        CLOSE_SIZE,
    );
    let text_x = rect.x + STRIPE + PAD + ICON_D + INNER_GAP;
    let mut right = close.x - INNER_GAP;
    let action = action.map(|label| {
        let w = text_width(label, TextStyle::BodyStrong);
        let lh = TextStyle::BodyStrong.spec().line_height;
        right -= w;
        let r = Rect::new(right, rect.y + (rect.h - lh) / 2.0, w, lh);
        right -= INNER_GAP;
        r
    });
    Geometry {
        icon_cx: rect.x + STRIPE + PAD + ICON_D / 2.0,
        text_x,
        text_w: (right - text_x).max(0.0),
        action,
        close,
    }
}

/// Text lines of a toast (at most [`TEXT_LINES`]) for a toast of this width.
fn text_lines(text: &str, action: Option<&str>) -> Vec<String> {
    let g = geometry(Rect::new(0.0, 0.0, TOAST_W, MIN_H), action);
    wrap_lines(text, TEXT, g.text_w, Some(TEXT_LINES))
}

pub fn toast_height(text: &str, action: Option<&str>) -> f32 {
    let lines = text_lines(text, action).len().max(1) as f32;
    (2.0 * PAD + lines * TEXT.spec().line_height).max(MIN_H)
}

/// Draw one toast. `visual.hover` lights the close button. The rect's height should come
/// from the text (the gallery uses the same rect for every kind).
pub fn paint_toast(rect: Rect, kind: ToastKind, text: &str, action: Option<&str>, visual: Visual) {
    paint_toast_alpha(rect, kind, text, action, visual, 1.0);
}

fn paint_toast_alpha(
    rect: Rect,
    kind: ToastKind,
    text: &str,
    action: Option<&str>,
    visual: Visual,
    alpha: f32,
) {
    let p = theme();
    let tone_col = tone_color(tone(kind));
    let r = radius::CARD;
    let mut shadow = popover_shadow();
    shadow.alpha *= alpha;
    draw_shadow(rect.x, rect.y, rect.w, rect.h, r, shadow);
    // The tone shows as a 4 px stripe on the left edge.
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        r,
        with_alpha(tone_col, alpha),
    );
    draw_rounded_rectangle_corners(
        rect.x + STRIPE,
        rect.y,
        rect.w - STRIPE,
        rect.h,
        [0.0, r, r, 0.0],
        with_alpha(c(p.surface_raised), alpha),
    );
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        r,
        1.0,
        with_alpha(c(p.border), alpha),
    );

    let g = geometry(rect, action);
    let cy = rect.y + rect.h / 2.0;
    draw_circle(
        g.icon_cx,
        cy,
        ICON_D / 2.0,
        with_alpha(tone_col, 0.14 * alpha),
    );
    draw_icon(icon(kind), g.icon_cx, cy, 20.0, with_alpha(tone_col, alpha));

    let lh = TEXT.spec().line_height;
    let lines = wrap_lines(text, TEXT, g.text_w, Some(TEXT_LINES));
    let top = cy - lines.len() as f32 * lh / 2.0;
    for (i, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            g.text_x,
            top + i as f32 * lh,
            TEXT,
            with_alpha(c(p.text), alpha),
        );
    }
    if let (Some(label), Some(ar)) = (action, g.action) {
        draw_styled(
            label,
            ar.x,
            ar.y,
            TextStyle::BodyStrong,
            with_alpha(tone_col, alpha),
        );
    }
    // The close button, drawn by hand so it fades with the toast.
    draw_rounded_rectangle(
        g.close.x,
        g.close.y,
        g.close.w,
        g.close.h,
        radius::CONTROL,
        with_alpha(c(p.surface_hover), visual.hover * alpha),
    );
    draw_icon(
        Icon::Close,
        g.close.x + g.close.w / 2.0,
        cy,
        22.0,
        with_alpha(c(p.text), alpha),
    );
}

struct Toast {
    id: u64,
    kind: ToastKind,
    message: String,
    action: Option<(&'static str, &'static str)>,
    /// Set on the first rendered frame; `None` for toasts that stay until closed.
    deadline: Option<f64>,
    last_now: Option<f64>,
    /// Closed or expired: fading out, removed once the fade ends.
    closing: bool,
    /// Rendered at least once: the enter tween has been started from 0.
    shown: bool,
}

impl Toast {
    fn action_label(&self) -> Option<&'static str> {
        self.action.map(|(label, _)| label)
    }

    fn height(&self) -> f32 {
        toast_height(&self.message, self.action_label())
    }
}

/// Whether a toast without an action shows `text` whole at `pct` % text size, measured with
/// the app's fonts.
#[cfg(test)]
pub(crate) fn whole_in_a_toast(text: &str, pct: u16) -> bool {
    let ctx = egui::Context::default();
    ctx.set_fonts(crate::gfx::font_definitions());
    let mut whole = false;
    neothesia_core::design::studio::with_text_scale(pct, || {
        let mut out = ctx.run_ui(egui::RawInput::default(), |ui| {
            crate::gfx::begin_frame(ui.ctx());
            let g = geometry(Rect::new(0.0, 0.0, TOAST_W, MIN_H), None);
            whole = wrap_lines(text, TEXT, g.text_w, None) == text_lines(text, None);
            crate::gfx::end_frame();
        });
        out.textures_delta.clear();
    });
    whole
}

#[derive(Default)]
pub struct Toasts {
    list: Vec<Toast>,
    next_id: u64,
    actions: Vec<&'static str>,
    /// Alpha of each toast in the last render (tests).
    #[cfg(test)]
    last_alpha: Vec<f32>,
}

impl Toasts {
    pub fn show(&mut self, kind: ToastKind, msg: impl Into<String>) {
        self.push(kind, msg.into(), None);
    }

    pub fn show_with_action(
        &mut self,
        kind: ToastKind,
        msg: impl Into<String>,
        action_label: &'static str,
        action_key: &'static str,
    ) {
        self.push(kind, msg.into(), Some((action_label, action_key)));
    }

    /// Adds a toast; on overflow drops the oldest non-Error toast (see `MAX_VISIBLE`).
    fn push(
        &mut self,
        kind: ToastKind,
        message: String,
        action: Option<(&'static str, &'static str)>,
    ) {
        let id = self.next_id;
        self.next_id += 1;
        self.list.push(Toast {
            id,
            kind,
            message,
            action,
            deadline: None,
            last_now: None,
            closing: false,
            shown: false,
        });
        while self.list.len() > MAX_VISIBLE {
            let i = self
                .list
                .iter()
                .position(|t| t.kind != ToastKind::Error)
                .unwrap_or(0);
            self.list.remove(i);
        }
    }

    /// The action keys pressed since the last call.
    pub fn take_actions(&mut self) -> Vec<&'static str> {
        std::mem::take(&mut self.actions)
    }

    pub fn len(&self) -> usize {
        self.list.len()
    }

    /// Rects in list order (oldest first): the newest sits at the bottom.
    fn rects(&self) -> Vec<Rect> {
        let (vw, vh) = crate::gfx::virtual_size();
        let mut bottom = vh - MARGIN;
        let mut out = vec![Rect::new(0.0, 0.0, 0.0, 0.0); self.list.len()];
        for (i, t) in self.list.iter().enumerate().rev() {
            let h = t.height();
            out[i] = Rect::new(vw - MARGIN - TOAST_W, bottom - h, TOAST_W, h);
            bottom -= h + GAP;
        }
        out
    }

    /// Expire toasts and pause the timer of hovered ones.
    fn step_time(&mut self) {
        let now = input::input().now;
        let (px, py) = input::input().pointer;
        let rects = self.rects();
        for (t, r) in self.list.iter_mut().zip(&rects) {
            if t.closing {
                continue;
            }
            let dt = now - t.last_now.unwrap_or(now);
            t.last_now = Some(now);
            let deadline = match (t.kind, t.deadline) {
                (ToastKind::Error, _) => None,
                (_, None) => Some(now + LIFETIME),
                (_, Some(d)) if r.contains(px, py) => Some(d + dt),
                (_, d) => d,
            };
            t.deadline = deadline;
        }
        for t in &mut self.list {
            if t.deadline.is_some_and(|d| now >= d) {
                t.closing = true;
            }
        }
    }

    /// Expire, then draw and run the toasts. Call inside the kit frame, after the scene.
    /// A toast fades and slides in from alpha 0 and fades out when closed or expired (it is
    /// removed once the fade ends). Its block rect only takes effect from the next frame, so a
    /// press on its footprint on the first (invisible) frame still reaches the page.
    pub fn render(&mut self) {
        self.step_time();
        if self.list.is_empty() {
            return;
        }
        let rects = self.rects();
        let mut remove: Vec<u64> = Vec::new();
        let mut closed: Vec<u64> = Vec::new();
        let mut fired: Vec<&'static str> = Vec::new();
        #[cfg(test)]
        self.last_alpha.clear();
        with_layer(Layer::Toast, || {
            for (t, rect) in self.list.iter_mut().zip(&rects) {
                let key = WidgetId::new("kit-toast").with(t.id);
                let id = key.with("in");
                // Like `Open::progress`: the first frame starts from 0.
                if !t.shown {
                    t.shown = true;
                    tween(id, 0.0, motion::PANEL_MS);
                }
                let t_in = tween(id, if t.closing { 0.0 } else { 1.0 }, motion::PANEL_MS);
                #[cfg(test)]
                self.last_alpha.push(t_in);
                if t.closing {
                    if t_in <= 0.001 {
                        remove.push(t.id);
                    } else {
                        let shown =
                            Rect::new(rect.x, rect.y + SLIDE * (1.0 - t_in), rect.w, rect.h);
                        paint_toast_alpha(
                            shown,
                            t.kind,
                            &t.message,
                            t.action_label(),
                            Visual::default(),
                            t_in,
                        );
                    }
                    continue;
                }
                block_rect(*rect);
                let shown = Rect::new(rect.x, rect.y + SLIDE * (1.0 - t_in), rect.w, rect.h);
                let g = geometry(shown, t.action_label());
                let close = interact(key.with("close"), hit_rect(g.close), true, false);
                let mut act = None;
                if let Some(ar) = g.action {
                    let res = interact(key.with("action"), grow(ar), true, false);
                    if res.clicked {
                        act = t.action.map(|(_, k)| k);
                    }
                }
                paint_toast_alpha(
                    shown,
                    t.kind,
                    &t.message,
                    t.action_label(),
                    close.visual,
                    t_in,
                );
                if close.clicked {
                    closed.push(t.id);
                }
                if let Some(k) = act {
                    fired.push(k);
                    closed.push(t.id);
                }
            }
        });
        self.actions.extend(fired);
        for t in &mut self.list {
            if closed.contains(&t.id) {
                t.closing = true;
                // With reduce motion there is no fade: gone at once.
                if crate::ui::theme::reduce_motion() {
                    remove.push(t.id);
                }
            }
        }
        self.list.retain(|t| !remove.contains(&t.id));
    }

    #[cfg(test)]
    fn messages(&self) -> Vec<&str> {
        self.list.iter().map(|t| t.message.as_str()).collect()
    }

    #[cfg(test)]
    fn action_rect(&self, i: usize) -> Option<Rect> {
        let t = &self.list[i];
        geometry(self.rects()[i], t.action_label()).action.map(grow)
    }

    #[cfg(test)]
    fn close_rect(&self, i: usize) -> Option<Rect> {
        let t = &self.list[i];
        Some(hit_rect(geometry(self.rects()[i], t.action_label()).close))
    }
}

/// The action link grown to a comfortable hit area.
fn grow(r: Rect) -> Rect {
    hit_rect(r.inset(-space::S8))
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::gfx::{VIRTUAL_H, VIRTUAL_W};
    use crate::ui::layout::Rect;
    use crate::ui::theme::with_reduce_motion;

    fn at_time(mut input: FrameInput, now: f64) -> FrameInput {
        input.now = now;
        input
    }

    fn run(t: &mut Toasts, input: FrameInput) {
        frame(input, || t.render());
    }

    /// Bottom-right corner area of the newest (bottom) toast.
    fn bottom_toast_point() -> (f32, f32) {
        (VIRTUAL_W - 24.0 - 100.0, VIRTUAL_H - 24.0 - 10.0)
    }

    #[test]
    fn stack_anchors_to_this_frames_virtual_width() {
        let mut t = Toasts::default();
        t.show(ToastKind::Info, "hello");
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(2560.0, 1080.0),
            )),
            ..Default::default()
        };
        let mut rects = Vec::new();
        let mut out = ctx.run_ui(input, |ui| {
            crate::gfx::begin_frame(ui.ctx());
            crate::gfx::set_virtual_camera(2560.0);
            rects = t.rects();
            crate::gfx::end_frame();
        });
        out.textures_delta.clear();
        assert_eq!(rects[0].right(), 2560.0 - MARGIN);
    }

    #[test]
    fn info_expires_after_4s_error_persists() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            t.show(ToastKind::Info, "hello");
            t.show(ToastKind::Error, "broken");
            run(&mut t, at_time(at(0.0, 0.0), 10.0));
            assert_eq!(t.len(), 2);
            run(&mut t, at_time(at(0.0, 0.0), 13.9));
            assert_eq!(t.len(), 2);
            run(&mut t, at_time(at(0.0, 0.0), 14.1));
            assert_eq!(t.len(), 1);
            run(&mut t, at_time(at(0.0, 0.0), 500.0));
            assert_eq!(t.len(), 1);
        });
    }

    #[test]
    fn hover_pauses_expiry() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            t.show(ToastKind::Success, "saved");
            run(&mut t, at_time(at(0.0, 0.0), 10.0));
            let (x, y) = bottom_toast_point();
            // Hover for 10 s: it must still be there.
            run(&mut t, at_time(at(x, y), 11.0));
            run(&mut t, at_time(at(x, y), 21.0));
            assert_eq!(t.len(), 1);
            // Leave: the whole hovered span was paused, so the 4 s run on from t = 21.
            run(&mut t, at_time(at(0.0, 0.0), 21.5));
            run(&mut t, at_time(at(0.0, 0.0), 24.9));
            assert_eq!(t.len(), 1);
            run(&mut t, at_time(at(0.0, 0.0), 25.1));
            assert_eq!(t.len(), 0);
        });
    }

    #[test]
    fn at_most_four_visible() {
        let mut t = Toasts::default();
        for i in 0..6 {
            t.show(ToastKind::Error, format!("m{i}"));
        }
        assert_eq!(t.len(), 4);
        assert_eq!(t.messages(), vec!["m2", "m3", "m4", "m5"]);
    }

    #[test]
    fn overflow_drops_oldest_non_error_first() {
        let mut t = Toasts::default();
        t.show(ToastKind::Error, "e0");
        t.show(ToastKind::Info, "i1");
        t.show(ToastKind::Success, "s2");
        t.show(ToastKind::Error, "e3");
        t.show(ToastKind::Warning, "w4");
        assert_eq!(t.messages(), vec!["e0", "s2", "e3", "w4"]);
        t.show(ToastKind::Info, "i5");
        assert_eq!(t.messages(), vec!["e0", "e3", "w4", "i5"]);
    }

    #[test]
    fn toast_blocks_page_clicks_once_visible() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            let (x, y) = bottom_toast_point();
            let page = Rect::new(x - 50.0, y - 50.0, 100.0, 100.0);
            let id = WidgetId::new("page-under-toast");
            let mut clicks = 0;
            let mut tap = |t: &mut Toasts, now: f64, clicks: &mut i32| {
                let inp = FrameInput {
                    primary_pressed: true,
                    primary_released: true,
                    ..at(x, y)
                };
                frame(at_time(inp, now), || {
                    if super::super::interact(id, page, true, false).clicked {
                        *clicks += 1;
                    }
                    t.render();
                });
            };
            t.show(ToastKind::Error, "broken");
            tap(&mut t, 1.0, &mut clicks);
            assert_eq!(clicks, 1, "first frame: the page still gets the press");
            tap(&mut t, 1.2, &mut clicks);
            assert_eq!(clicks, 1, "later frames: the toast blocks the page");
        });
    }

    #[test]
    fn toast_fades_in_from_zero_and_out_on_expiry() {
        with_reduce_motion(false, || {
            let mut t = Toasts::default();
            t.show(ToastKind::Info, "hello");
            run(&mut t, at_time(at(0.0, 0.0), 10.0));
            assert!(
                t.last_alpha[0] < 0.01,
                "first frame starts at 0: {}",
                t.last_alpha[0]
            );
            run(&mut t, at_time(at(0.0, 0.0), 10.09));
            assert!(t.last_alpha[0] > 0.01 && t.last_alpha[0] < 1.0);
            run(&mut t, at_time(at(0.0, 0.0), 10.5));
            assert!((t.last_alpha[0] - 1.0).abs() < 1e-4);
            // Expiry starts a fade-out instead of removing at once.
            run(&mut t, at_time(at(0.0, 0.0), 14.1));
            assert_eq!(t.len(), 1);
            run(&mut t, at_time(at(0.0, 0.0), 14.19));
            assert_eq!(t.len(), 1);
            assert!(t.last_alpha[0] < 1.0 && t.last_alpha[0] > 0.0);
            run(&mut t, at_time(at(0.0, 0.0), 14.6));
            assert_eq!(t.len(), 0);
        });
    }

    #[test]
    fn closing_toast_fades_out_and_stops_blocking() {
        with_reduce_motion(false, || {
            let mut t = Toasts::default();
            t.show(ToastKind::Error, "broken");
            run(&mut t, at_time(at(0.0, 0.0), 1.0));
            run(&mut t, at_time(at(0.0, 0.0), 2.0));
            let r = t.close_rect(0).expect("close rect");
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            run(&mut t, at_time(press(x, y), 2.1));
            run(&mut t, at_time(release(x, y), 2.2));
            run(&mut t, at_time(at(0.0, 0.0), 2.28));
            run(&mut t, at_time(at(0.0, 0.0), 2.36));
            assert_eq!(t.len(), 1, "still fading");
            assert!(t.last_alpha[0] < 1.0 && t.last_alpha[0] > 0.0);
            run(&mut t, at_time(at(0.0, 0.0), 2.6));
            assert_eq!(t.len(), 0);
        });
    }

    #[test]
    fn action_click_reported_once() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            t.show_with_action(ToastKind::Success, "Saved", "Undo", "undo-save");
            run(&mut t, at_time(at(0.0, 0.0), 1.0));
            let r = t.action_rect(0).expect("action rect");
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            run(&mut t, at_time(press(x, y), 1.1));
            run(&mut t, at_time(release(x, y), 1.2));
            assert_eq!(t.take_actions(), vec!["undo-save"]);
            assert!(t.take_actions().is_empty());
            assert_eq!(t.len(), 0);
        });
    }

    #[test]
    fn close_removes_toast() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            t.show(ToastKind::Error, "broken");
            run(&mut t, at_time(at(0.0, 0.0), 1.0));
            let r = t.close_rect(0).expect("close rect");
            let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
            run(&mut t, at_time(press(x, y), 1.1));
            run(&mut t, at_time(release(x, y), 1.2));
            assert_eq!(t.len(), 0);
            assert!(t.take_actions().is_empty());
        });
    }

    #[test]
    fn toasts_never_take_tab_focus() {
        with_reduce_motion(true, || {
            let mut t = Toasts::default();
            t.show_with_action(ToastKind::Error, "broken", "Details", "d");
            run(&mut t, at_time(at(0.0, 0.0), 1.0));
            run(&mut t, at_time(keys(&[crate::gfx::KeyCode::Tab]), 1.1));
            run(&mut t, at_time(at(0.0, 0.0), 1.2));
            assert!(focused().is_none());
        });
    }
}
