//! Pointer and keyboard interaction for one widget, plus layers that block the pointer.

use std::cell::{Cell, RefCell};

use neothesia_core::design::studio::motion::HOVER_MS;

use super::anim::tween;
use super::focus;
use super::id::WidgetId;
use super::input;
use crate::gfx::{Color, KeyCode, draw_rounded_rectangle_lines};
use crate::ui::layout::Rect;
use crate::ui::theme::theme;

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct Visual {
    /// 0..=1, tweened over `HOVER_MS`.
    pub hover: f32,
    pub pressed: bool,
    /// The focus ring is visible: focused and in keyboard mode.
    pub focused: bool,
    pub disabled: bool,
    pub selected: bool,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct Response {
    pub clicked: bool,
    pub hovered: bool,
    pub focused: bool,
    pub visual: Visual,
}

/// Draw order and input priority: a higher layer owns the pointer where it has a rect.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Layer {
    Page,
    Overlay,
    Toast,
}

#[derive(Clone, Copy)]
struct Block {
    layer: Layer,
    rect: Rect,
}

struct Layers {
    current: Layer,
    /// Pointer-blocking rects registered this frame.
    blocks: Vec<Block>,
    /// The same, from the previous frame: what `interact` checks against.
    prev_blocks: Vec<Block>,
    /// Highest layer that called `modal_rect` this frame / last frame.
    modal: Option<Layer>,
    prev_modal: Option<Layer>,
}

impl Default for Layers {
    fn default() -> Self {
        Layers {
            current: Layer::Page,
            blocks: Vec::new(),
            prev_blocks: Vec::new(),
            modal: None,
            prev_modal: None,
        }
    }
}

thread_local! {
    static LAYERS: RefCell<Layers> = RefCell::new(Layers::default());
    /// The widget a primary press started on, until the button is released.
    /// (claimed this frame, claimed last frame): a child widget is dragging.
    static DRAG_CLAIM: Cell<(bool, bool)> = const { Cell::new((false, false)) };
    static PRESSED_ON: Cell<Option<WidgetId>> = const { Cell::new(None) };
    /// Nested viewports (scroll areas): the pointer only reaches widgets inside the top one.
    static POINTER_CLIPS: RefCell<Vec<Rect>> = const { RefCell::new(Vec::new()) };
}

/// While a pointer clip is on the stack, `interact` treats points outside it as misses, so a
/// widget scrolled out of a viewport gets no hover or clicks. Clips nest by intersection.
pub fn push_pointer_clip(rect: Rect) {
    POINTER_CLIPS.with_borrow_mut(|stack| {
        let rect = match stack.last() {
            Some(top) => intersect(*top, rect),
            None => rect,
        };
        stack.push(rect);
    });
}

pub fn pop_pointer_clip() {
    POINTER_CLIPS.with_borrow_mut(|stack| {
        stack.pop();
    });
}

fn intersect(a: Rect, b: Rect) -> Rect {
    let (x, y) = (a.x.max(b.x), a.y.max(b.y));
    let (r, bt) = (a.right().min(b.right()), a.bottom().min(b.bottom()));
    Rect::new(x, y, (r - x).max(0.0), (bt - y).max(0.0))
}

fn outside_pointer_clip(pos: (f32, f32)) -> bool {
    POINTER_CLIPS.with_borrow(|s| s.last().is_some_and(|c| !c.contains(pos.0, pos.1)))
}

/// A widget that captures drags (a slider) calls this each frame it is being dragged, so an
/// enclosing scroll area does not start scrolling under it.
pub fn claim_drag(_id: WidgetId) {
    DRAG_CLAIM.with(|d| d.set((true, d.get().1)));
}

/// A child claimed the drag last frame (the area runs before its children).
pub(super) fn drag_claimed() -> bool {
    DRAG_CLAIM.with(|d| d.get().1)
}

/// Forget the press in progress: its release will not click anything (a scroll drag began).
pub fn cancel_press() {
    PRESSED_ON.with(|p| p.set(None));
}

/// Whether the pointer is over `rect` for a widget on the current layer: inside the pointer
/// clip, and not under a higher layer.
pub(super) fn pointer_over(rect: Rect) -> bool {
    let pos = input::pointer().pos;
    rect.contains(pos.0, pos.1) && !outside_pointer_clip(pos) && !blocked(current_layer(), pos)
}

/// True when a modal layer above the current one owned focus in the previous frame.
pub(super) fn under_modal() -> bool {
    prev_modal_layer().is_some_and(|m| current_layer() < m)
}

/// Run `f` with widgets belonging to `layer`.
pub fn with_layer<R>(layer: Layer, f: impl FnOnce() -> R) -> R {
    struct Restore(Layer);
    impl Drop for Restore {
        fn drop(&mut self) {
            LAYERS.with_borrow_mut(|l| l.current = self.0);
        }
    }
    let _restore = Restore(LAYERS.with_borrow_mut(|l| std::mem::replace(&mut l.current, layer)));
    f()
}

/// Register a pointer-blocking rect on the current layer: from the next frame on, lower
/// layers ignore the pointer inside it.
pub fn block_rect(rect: Rect) {
    LAYERS.with_borrow_mut(|l| {
        let layer = l.current;
        l.blocks.push(Block { layer, rect });
    });
}

/// Like [`block_rect`], and while it exists Tab and arrow focus stay on the widgets drawn
/// in the current layer.
pub fn modal_rect(rect: Rect) {
    block_rect(rect);
    LAYERS.with_borrow_mut(|l| {
        let layer = l.current;
        l.modal = l.modal.max(Some(layer));
    });
}

pub(super) fn current_layer() -> Layer {
    LAYERS.with_borrow(|l| l.current)
}

/// The layer that confined focus in the previous frame.
pub(super) fn prev_modal_layer() -> Option<Layer> {
    LAYERS.with_borrow(|l| l.prev_modal)
}

fn blocked(layer: Layer, pos: (f32, f32)) -> bool {
    LAYERS.with_borrow(|l| {
        l.prev_blocks
            .iter()
            .any(|b| b.layer > layer && b.rect.contains(pos.0, pos.1))
    })
}

/// True when a toast or overlay block rect from the previous frame covers `pos` (virtual
/// canvas px): the page, including legacy screens, must not see a press there.
pub fn page_pointer_blocked(pos: (f32, f32)) -> bool {
    blocked(Layer::Page, pos)
}

pub(super) fn begin_frame() {
    LAYERS.with_borrow_mut(|l| {
        l.current = Layer::Page;
        l.blocks.clear();
        l.modal = None;
    });
    POINTER_CLIPS.with_borrow_mut(|s| s.clear());
}

pub(super) fn end_frame() {
    LAYERS.with_borrow_mut(|l| {
        l.prev_blocks = std::mem::take(&mut l.blocks);
        l.prev_modal = l.modal.take();
        l.current = Layer::Page;
    });
    DRAG_CLAIM.with(|d| d.set((false, d.get().0)));
    if input::pointer().released {
        PRESSED_ON.with(|p| p.set(None));
    }
}

pub(super) fn reset() {
    LAYERS.with_borrow_mut(|l| *l = Layers::default());
    PRESSED_ON.with(|p| p.set(None));
    DRAG_CLAIM.with(|d| d.set((false, false)));
    POINTER_CLIPS.with_borrow_mut(|s| s.clear());
}

/// Pointer, focus and keyboard for one widget. `clicked` is a press and release inside
/// `rect`, or Enter / Space while the widget has focus. A disabled widget ignores all input
/// and is skipped by focus. The pointer is ignored where a higher layer covered it in the
/// previous frame.
pub fn interact(id: WidgetId, rect: Rect, enabled: bool, focusable: bool) -> Response {
    let layer = current_layer();
    let ptr = input::pointer();
    let focusable = focusable && enabled;
    if focusable {
        focus::register(id, rect, layer);
    }

    let inside = enabled && pointer_over(rect);
    if inside && ptr.pressed {
        PRESSED_ON.with(|p| p.set(Some(id)));
        if focusable {
            focus::focus_by_click(id);
        } else {
            focus::press_handled();
        }
    }
    let mut clicked = false;
    let pressed_here = PRESSED_ON.with(|p| p.get()) == Some(id);
    if ptr.released && pressed_here {
        clicked = inside;
        PRESSED_ON.with(|p| p.set(None));
    }
    let focused = focusable && focus::is_focused(id);
    // A widget under a modal layer gets no keyboard activation and shows no ring.
    let under_modal = under_modal();
    if focused && !under_modal && (focus::consume(KeyCode::Enter) || focus::consume(KeyCode::Space))
    {
        clicked = true;
    }

    let hover = tween(id.with("hover"), if inside { 1.0 } else { 0.0 }, HOVER_MS);
    let visual = Visual {
        hover,
        pressed: pressed_here && ptr.down && enabled,
        focused: focused && focus::keyboard_mode() && !under_modal,
        disabled: !enabled,
        selected: false,
    };
    Response {
        clicked,
        hovered: inside,
        focused,
        visual,
    }
}

/// The keyboard focus ring: 2 px of `focus_ring`, with a 2 px gap in `gap_color` between it
/// and `rect` (pass the surface the widget sits on). Drawn outside `rect`.
pub fn paint_focus_ring(rect: Rect, radius: f32, gap_color: Color) {
    let gap = rect.inset(-2.0);
    draw_rounded_rectangle_lines(gap.x, gap.y, gap.w, gap.h, radius + 2.0, 2.0, gap_color);
    let ring = rect.inset(-4.0);
    draw_rounded_rectangle_lines(
        ring.x,
        ring.y,
        ring.w,
        ring.h,
        radius + 4.0,
        2.0,
        crate::ui::theme::c(theme().focus_ring),
    );
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use crate::gfx::KeyCode;
    use crate::ui::layout::Rect;

    const R: Rect = Rect::new(0.0, 0.0, 100.0, 50.0);

    fn one(input: FrameInput, enabled: bool) -> Response {
        let mut out = Response::default();
        frame(input, || {
            out = interact(WidgetId::new("w"), R, enabled, true);
        });
        out
    }

    #[test]
    fn page_pointer_blocked_under_previous_frame_toast_block() {
        frame(at(0.0, 0.0), || {
            with_layer(Layer::Toast, || {
                block_rect(Rect::new(100.0, 100.0, 50.0, 50.0))
            });
            // Registered this frame: takes effect next frame.
            assert!(!super::page_pointer_blocked((120.0, 120.0)));
        });
        assert!(super::page_pointer_blocked((120.0, 120.0)));
        assert!(!super::page_pointer_blocked((10.0, 10.0)));
        // A page-layer block does not block the page.
        frame(at(0.0, 0.0), || block_rect(Rect::new(0.0, 0.0, 5.0, 5.0)));
        assert!(!super::page_pointer_blocked((2.0, 2.0)));
        reset();
    }

    #[test]
    fn press_on_non_focusable_widget_keeps_page_focus() {
        let (page, toast) = (WidgetId::new("page"), WidgetId::new("toast-x"));
        let (pr, tr) = (
            Rect::new(0.0, 0.0, 100.0, 48.0),
            Rect::new(200.0, 0.0, 100.0, 48.0),
        );
        let draw = || {
            interact(page, pr, true, true);
            interact(toast, tr, true, false);
        };
        frame(press(10.0, 10.0), draw);
        assert_eq!(focused(), Some(page));
        frame(press(210.0, 10.0), draw);
        assert_eq!(
            focused(),
            Some(page),
            "a toast button press does not blur the page"
        );
        frame(press(500.0, 500.0), draw);
        assert_eq!(focused(), None, "blank space still blurs");
    }

    #[test]
    fn focus_ring_only_after_keyboard() {
        let w = WidgetId::new("w");
        one(FrameInput::default(), true);
        let r = one(keys(&[KeyCode::Tab]), true);
        assert_eq!(focused(), Some(w));
        assert!(!r.visual.focused, "the ring shows from the frame after");
        let r = one(FrameInput::default(), true);
        assert!(r.visual.focused && r.focused);
        let r = one(press(10.0, 10.0), true);
        assert!(!r.visual.focused);
        assert_eq!(focused(), Some(w), "a press on the widget keeps focus");
    }

    #[test]
    fn press_on_blank_clears_focus() {
        let w = WidgetId::new("w");
        one(FrameInput::default(), true);
        one(keys(&[KeyCode::Tab]), true);
        assert_eq!(focused(), Some(w));
        let r = one(press(500.0, 500.0), true);
        assert_eq!(focused(), None);
        assert!(!r.visual.focused);
    }

    #[test]
    fn single_frame_tap_clicks_and_clears_latch() {
        let tap = FrameInput {
            primary_pressed: true,
            primary_released: true,
            primary_down: false,
            ..at(10.0, 10.0)
        };
        one(FrameInput::default(), true);
        assert!(one(tap, true).clicked);
        // Press on blank space, release over the widget: no click.
        one(press(500.0, 500.0), true);
        assert!(!one(release(10.0, 10.0), true).clicked);
    }

    #[test]
    fn widget_under_modal_ignores_enter_and_shows_no_ring() {
        let w = WidgetId::new("w");
        let draw = |input: FrameInput| {
            let mut out = Response::default();
            frame(input, || {
                out = interact(w, R, true, true);
                with_layer(Layer::Overlay, || {
                    modal_rect(Rect::new(0.0, 100.0, 50.0, 50.0))
                });
            });
            out
        };
        draw(FrameInput::default());
        draw(keys(&[KeyCode::Tab]));
        // The modal rect exists from the previous frame on; focus the page button anyway.
        focus(w);
        let r = draw(keys(&[KeyCode::Enter]));
        assert!(!r.clicked);
        assert!(!r.visual.focused);
    }

    #[test]
    fn enter_and_space_click_focused_widget() {
        let (w, other) = (WidgetId::new("w"), WidgetId::new("other"));
        let run = |input: FrameInput| {
            let (mut a, mut b) = (false, false);
            frame(input, || {
                a = interact(w, R, true, true).clicked;
                b = interact(other, Rect::new(200.0, 0.0, 100.0, 50.0), true, true).clicked;
            });
            (a, b)
        };
        run(FrameInput::default());
        run(keys(&[KeyCode::Tab]));
        assert_eq!(run(keys(&[KeyCode::Enter])), (true, false));
        assert_eq!(run(keys(&[KeyCode::Space])), (true, false));
        assert_eq!(run(FrameInput::default()), (false, false));
    }

    #[test]
    fn click_is_press_and_release_inside() {
        assert!(!one(press(10.0, 10.0), true).clicked);
        assert!(one(press(10.0, 10.0), true).visual.pressed);
        assert!(!one(release(500.0, 10.0), true).clicked);
        // Pressed and released inside.
        one(press(10.0, 10.0), true);
        assert!(one(release(20.0, 10.0), true).clicked);
        // A release with no press on the widget is not a click.
        assert!(!one(release(20.0, 10.0), true).clicked);
    }

    #[test]
    fn disabled_widget_ignores_pointer_and_focus() {
        let (a, b) = (WidgetId::new("a"), WidgetId::new("b"));
        let run = |input: FrameInput| {
            let mut out = Response::default();
            frame(input, || {
                out = interact(a, R, false, true);
                interact(b, Rect::new(200.0, 0.0, 100.0, 50.0), true, true);
            });
            out
        };
        run(FrameInput::default());
        let r = run(press(10.0, 10.0));
        assert!(!r.hovered && !r.visual.pressed && r.visual.disabled);
        assert!(!run(release(10.0, 10.0)).clicked);
        assert_eq!(focused(), None);
        run(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(b));
    }

    #[test]
    fn higher_layer_blocks_pointer_below() {
        let w = WidgetId::new("w");
        let draw = |input: FrameInput| {
            let mut out = Response::default();
            frame(input, || {
                out = interact(w, R, true, true);
                with_layer(Layer::Overlay, || {
                    block_rect(Rect::new(0.0, 0.0, 60.0, 60.0))
                });
            });
            out
        };
        draw(FrameInput::default());
        let r = draw(press(10.0, 10.0));
        assert!(!r.hovered);
        assert!(!draw(release(10.0, 10.0)).clicked);
        assert_eq!(focused(), None);
        // Outside the blocking rect the widget still works.
        assert!(draw(at(80.0, 10.0)).hovered);
    }

    #[test]
    fn tween_reaches_target_and_snaps_with_reduce_motion() {
        let id = WidgetId::new("t");
        let at_time = |t: f64, target: f32| {
            let mut v = 0.0;
            frame(
                FrameInput {
                    now: t,
                    ..FrameInput::default()
                },
                || v = tween(id, target, 100),
            );
            v
        };
        crate::ui::theme::with_reduce_motion(false, || {
            assert_eq!(at_time(0.0, 0.0), 0.0);
            let start = at_time(1.0, 1.0);
            assert!(start < 0.01, "starts at the old value, got {start}");
            let mid = at_time(1.05, 1.0);
            assert!(mid > 0.5 && mid < 1.0, "mid-tween, got {mid}");
            assert_eq!(at_time(1.2, 1.0), 1.0);
        });
        crate::ui::theme::with_reduce_motion(true, || {
            assert_eq!(at_time(2.0, 0.0), 0.0);
            assert_eq!(at_time(2.0, 1.0), 1.0);
        });
    }
}
