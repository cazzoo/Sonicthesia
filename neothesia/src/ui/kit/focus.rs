//! Keyboard focus: Tab order, spatial arrow navigation and key claiming.

use std::cell::RefCell;
use std::collections::HashMap;

use super::id::WidgetId;
use super::input;
use super::interact::Layer;
use crate::gfx::KeyCode;
use crate::ui::layout::Rect;

#[derive(Clone, Copy)]
struct Entry {
    id: WidgetId,
    rect: Rect,
    layer: Layer,
}

#[derive(Default)]
struct Focus {
    focused: Option<WidgetId>,
    keyboard: bool,
    /// Focusable widgets drawn this frame, in draw order.
    order: Vec<Entry>,
    claimed: Vec<KeyCode>,
    consumed: Vec<KeyCode>,
    frame: u64,
    /// A primary press landed on a focusable widget this frame.
    press_hit: bool,
    /// Frame of the last programmatic `focus` call; its widget may appear a frame later.
    requested_at: u64,
    /// Open scroll scopes while drawing, outermost first.
    scopes: Vec<WidgetId>,
    /// (widget, scope) pairs for widgets drawn inside a scope this frame / last frame.
    members: Vec<(WidgetId, WidgetId)>,
    prev_members: Vec<(WidgetId, WidgetId)>,
    /// Rects of the focusable widgets drawn in the previous frame.
    prev_rects: HashMap<WidgetId, Rect>,
    /// Frame in which Tab or an arrow key last moved focus.
    moved_at: Option<u64>,
    /// A text field was taking typed input in the last frame drawn.
    text_active: bool,
    /// A field was taking typed text, not only holding the keys.
    typing: bool,
}

thread_local! {
    static FOCUS: RefCell<Focus> = RefCell::new(Focus::default());
}

pub fn is_focused(id: WidgetId) -> bool {
    FOCUS.with_borrow(|f| f.focused == Some(id))
}

pub fn focused() -> Option<WidgetId> {
    FOCUS.with_borrow(|f| f.focused)
}

/// Programmatic focus, e.g. a dialog's default button. Does not turn the ring on.
pub fn focus(id: WidgetId) {
    FOCUS.with_borrow_mut(|f| {
        f.focused = Some(id);
        f.requested_at = f.frame;
        // A programmatic focus wins over the blur of a press in the same frame.
        f.press_hit = true;
    });
}

/// Whether a text field had the keyboard in the last frame drawn. A screen that still reads raw
/// keys (Space, Delete, shortcuts) outside the kit frame, in `update`, must skip them then.
pub fn text_focused() -> bool {
    FOCUS.with_borrow(|f| f.text_active)
}

/// A text field is taking typed input this frame, or an overlay owns the keyboard.
pub(crate) fn note_text_active() {
    FOCUS.with_borrow_mut(|f| f.text_active = true);
}

/// Whether a field took typed text in the last frame drawn: an on-screen keyboard belongs
/// on screen then.
pub fn typing() -> bool {
    FOCUS.with_borrow(|f| f.typing)
}

pub(crate) fn note_typing() {
    FOCUS.with_borrow_mut(|f| f.typing = true);
}

/// Drop focus (Escape in a search field).
pub fn blur() {
    FOCUS.with_borrow_mut(|f| f.focused = None);
}

/// Whether the focus ring shows: true after Tab or an arrow key, false after a click.
pub fn keyboard_mode() -> bool {
    FOCUS.with_borrow(|f| f.keyboard)
}

/// The focused widget `id` handles `keys` itself this frame, so they do not move focus.
pub fn claim_keys(id: WidgetId, keys: &[KeyCode]) {
    FOCUS.with_borrow_mut(|f| {
        if f.focused == Some(id) {
            f.claimed.extend_from_slice(keys);
        }
    });
}

/// Like [`consume`], but false when the focused widget claimed `key` for itself.
pub fn consume_unclaimed(key: KeyCode) -> bool {
    if FOCUS.with_borrow(|f| f.claimed.contains(&key)) {
        return false;
    }
    consume(key)
}

/// True once if `key` was pressed this frame and nobody consumed it yet. Valid only between
/// `kit::begin_frame` and `kit::end_frame`.
pub fn consume(key: KeyCode) -> bool {
    debug_assert!(
        input::in_frame(),
        "kit::consume() called outside begin_frame/end_frame"
    );
    if !input::key_pressed(key) {
        return false;
    }
    FOCUS.with_borrow_mut(|f| {
        if f.consumed.contains(&key) {
            false
        } else {
            f.consumed.push(key);
            true
        }
    })
}

/// Keys an overlay that is drawn after the page keeps from it: the page's [`consume`] calls
/// see them as taken. Give the result to [`release_keys`] before drawing the overlay.
#[must_use]
pub fn hold_keys(keys: &[KeyCode]) -> Vec<KeyCode> {
    FOCUS.with_borrow_mut(|f| {
        let held: Vec<KeyCode> = keys
            .iter()
            .copied()
            .filter(|k| !f.consumed.contains(k))
            .collect();
        f.consumed.extend_from_slice(&held);
        held
    })
}

pub fn release_keys(held: &[KeyCode]) {
    FOCUS.with_borrow_mut(|f| f.consumed.retain(|k| !held.contains(k)));
}

pub(super) fn register(id: WidgetId, rect: Rect, layer: Layer) {
    FOCUS.with_borrow_mut(|f| {
        f.order.push(Entry { id, rect, layer });
        let scopes = std::mem::take(&mut f.scopes);
        f.members.extend(scopes.iter().map(|s| (id, *s)));
        f.scopes = scopes;
    });
}

/// Widgets registered until the matching [`pop_scope`] belong to `scope` (a scroll area).
pub(super) fn push_scope(scope: WidgetId) {
    FOCUS.with_borrow_mut(|f| f.scopes.push(scope));
}

pub(super) fn pop_scope() {
    FOCUS.with_borrow_mut(|f| {
        f.scopes.pop();
    });
}

/// The rect the focused widget was drawn at in the previous frame.
pub fn focused_rect() -> Option<Rect> {
    FOCUS.with_borrow(|f| f.focused.and_then(|id| f.prev_rects.get(&id).copied()))
}

/// Whether the focused widget was drawn inside `scope` in the previous frame.
pub(super) fn focused_in_scope(scope: WidgetId) -> bool {
    FOCUS.with_borrow(|f| {
        f.focused
            .is_some_and(|id| f.prev_members.contains(&(id, scope)))
    })
}

/// Tab or an arrow key moved focus this frame or last frame (the move resolves in
/// `end_frame`, so the new focus is first visible to widgets one frame later).
pub(super) fn keyboard_moved_recently() -> bool {
    FOCUS.with_borrow(|f| f.moved_at.is_some_and(|m| f.frame <= m + 1))
}

/// A press on a focusable widget: take focus and hide the ring.
pub(super) fn focus_by_click(id: WidgetId) {
    FOCUS.with_borrow_mut(|f| {
        f.focused = Some(id);
        f.keyboard = false;
        f.press_hit = true;
    });
}

/// A press landed on a widget that cannot take focus (a toast button): it is not a press on
/// blank space, so it must not blur the page.
pub(super) fn press_handled() {
    FOCUS.with_borrow_mut(|f| f.press_hit = true);
}

pub(super) fn begin_frame() {
    let pressed = input::pointer().pressed;
    FOCUS.with_borrow_mut(|f| {
        f.order.clear();
        f.text_active = false;
        f.typing = false;
        f.claimed.clear();
        f.consumed.clear();
        f.press_hit = false;
        f.scopes.clear();
        f.members.clear();
        f.frame += 1;
        if pressed {
            f.keyboard = false;
        }
    });
}

fn center(r: Rect) -> (f32, f32) {
    (r.x + r.w / 2.0, r.y + r.h / 2.0)
}

/// Nearest widget centre inside a 45 degree cone from `from` towards `key`.
fn spatial_next(entries: &[Entry], from: Entry, key: KeyCode) -> Option<WidgetId> {
    let (cx, cy) = center(from.rect);
    entries
        .iter()
        .filter(|e| e.id != from.id)
        .filter_map(|e| {
            let (x, y) = center(e.rect);
            let (dx, dy) = (x - cx, y - cy);
            let (along, across) = match key {
                KeyCode::Right => (dx, dy),
                KeyCode::Left => (-dx, dy),
                KeyCode::Down => (dy, dx),
                _ => (-dy, dx),
            };
            (along > 0.0 && across.abs() <= along).then_some((e.id, dx * dx + dy * dy))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// Apply Tab and arrow keys to this frame's focus order, then drop focus on a widget that
/// was not drawn. `modal` is the layer that confined focus in the previous frame.
pub(super) fn end_frame(modal: Option<Layer>) {
    let shift = input::shift();
    let key = |k: KeyCode| input::key_pressed(k);
    let pressed = input::pointer().pressed;
    FOCUS.with_borrow_mut(|f| {
        let free =
            |f: &Focus, k: KeyCode| key(k) && !f.claimed.contains(&k) && !f.consumed.contains(&k);
        let cands: Vec<Entry> = f
            .order
            .iter()
            .copied()
            .filter(|e| modal.is_none_or(|m| e.layer == m))
            .collect();
        let before = f.focused;
        let current = f
            .focused
            .and_then(|id| cands.iter().position(|e| e.id == id));
        let n = cands.len();

        if free(f, KeyCode::Tab) {
            f.keyboard = true;
            if n > 0 {
                let next = match (current, shift) {
                    (Some(i), false) => (i + 1) % n,
                    (Some(i), true) => (i + n - 1) % n,
                    (None, false) => 0,
                    (None, true) => n - 1,
                };
                f.focused = Some(cands[next].id);
            }
        } else if let Some(arrow) = [KeyCode::Left, KeyCode::Right, KeyCode::Up, KeyCode::Down]
            .into_iter()
            .find(|k| free(f, *k))
        {
            f.keyboard = true;
            match current {
                Some(i) => {
                    if let Some(id) = spatial_next(&cands, cands[i], arrow) {
                        f.focused = Some(id);
                    }
                }
                None => f.focused = cands.first().map(|e| e.id),
            }
        }

        if f.keyboard && f.focused != before && f.focused.is_some() {
            f.moved_at = Some(f.frame);
        }

        // A press that hit no focusable widget blurs, like a browser.
        if pressed && !f.press_hit {
            f.focused = None;
        }
        let drawn = f
            .focused
            .is_some_and(|id| f.order.iter().any(|e| e.id == id));
        // A programmatic `focus` may name a widget that first appears next frame.
        if !drawn && f.frame > f.requested_at + 1 {
            f.focused = None;
        }
        f.prev_rects = f.order.iter().map(|e| (e.id, e.rect)).collect();
        f.prev_members = std::mem::take(&mut f.members);
    });
}

pub(super) fn reset() {
    FOCUS.with_borrow_mut(|f| {
        let frame = f.frame;
        *f = Focus::default();
        f.frame = frame;
    });
}

#[cfg(test)]
mod tests {
    use super::super::interact::interact;
    use super::super::testing::*;
    use super::super::*;
    use crate::gfx::KeyCode;
    use crate::ui::layout::Rect;

    fn ids() -> [WidgetId; 3] {
        [WidgetId::new("a"), WidgetId::new("b"), WidgetId::new("c")]
    }

    fn row() -> [Rect; 3] {
        [0, 1, 2].map(|i| Rect::new(i as f32 * 100.0, 0.0, 80.0, 40.0))
    }

    /// Draw a, b, c in a row.
    fn draw_row(input: FrameInput) {
        let ids = ids();
        let rects = row();
        frame(input, || {
            for (id, r) in ids.iter().zip(rects) {
                interact(*id, r, true, true);
            }
        });
    }

    #[test]
    fn tab_moves_through_widgets_in_draw_order() {
        let [a, b, c] = ids();
        draw_row(FrameInput::default());
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(a));
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(b));
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(c));
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(a));
        draw_row(shift_keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(c));
    }

    #[test]
    fn hover_never_moves_focus() {
        let [a, ..] = ids();
        draw_row(FrameInput::default());
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(a));
        draw_row(at(150.0, 20.0));
        draw_row(at(150.0, 20.0));
        assert_eq!(focused(), Some(a));
    }

    #[test]
    fn tab_after_click_continues_from_clicked_widget() {
        let [_, b, c] = ids();
        draw_row(FrameInput::default());
        draw_row(press(150.0, 20.0));
        assert_eq!(focused(), Some(b));
        assert!(!keyboard_mode());
        draw_row(release(150.0, 20.0));
        draw_row(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(c));
    }

    #[test]
    fn arrow_keys_move_spatially() {
        let tl = WidgetId::new("tl");
        let tr = WidgetId::new("tr");
        let bl = WidgetId::new("bl");
        let br = WidgetId::new("br");
        let grid = |input: FrameInput| {
            frame(input, || {
                interact(tl, Rect::new(0.0, 0.0, 80.0, 40.0), true, true);
                interact(tr, Rect::new(100.0, 0.0, 80.0, 40.0), true, true);
                interact(bl, Rect::new(0.0, 60.0, 80.0, 40.0), true, true);
                interact(br, Rect::new(100.0, 60.0, 80.0, 40.0), true, true);
            })
        };
        grid(FrameInput::default());
        grid(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(tl));
        grid(keys(&[KeyCode::Right]));
        assert_eq!(focused(), Some(tr));
        grid(keys(&[KeyCode::Left]));
        assert_eq!(focused(), Some(tl));
        grid(keys(&[KeyCode::Down]));
        assert_eq!(focused(), Some(bl));
        grid(keys(&[KeyCode::Right]));
        assert_eq!(focused(), Some(br));
        // Nothing above-left of the top-left widget, or left of it.
        grid(keys(&[KeyCode::Up]));
        grid(keys(&[KeyCode::Left]));
        grid(keys(&[KeyCode::Left]));
        assert_eq!(focused(), Some(tl));
        grid(keys(&[KeyCode::Up]));
        assert_eq!(focused(), Some(tl));
        grid(keys(&[KeyCode::Left]));
        assert_eq!(focused(), Some(tl));
    }

    #[test]
    fn claimed_keys_do_not_navigate() {
        let [a, b, c] = ids();
        let rects = row();
        let run = |input: FrameInput| {
            let mut consumed = false;
            frame(input, || {
                claim_keys(a, &[KeyCode::Left, KeyCode::Right]);
                interact(a, rects[0], true, true);
                interact(b, rects[1], true, true);
                interact(c, rects[2], true, true);
                consumed = consume(KeyCode::Right);
                assert!(!consume(KeyCode::Right), "consumed only once");
            });
            consumed
        };
        run(FrameInput::default());
        run(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(a));
        assert!(run(keys(&[KeyCode::Right])));
        assert_eq!(focused(), Some(a));
    }

    #[test]
    fn held_keys_are_hidden_until_released() {
        use super::{hold_keys, release_keys};
        frame(keys(&[KeyCode::Enter, KeyCode::Escape]), || {
            assert!(consume(KeyCode::Escape));
            let held = hold_keys(&[KeyCode::Enter, KeyCode::Escape]);
            assert_eq!(held, [KeyCode::Enter]);
            assert!(!consume(KeyCode::Enter));
            release_keys(&held);
            assert!(consume(KeyCode::Enter));
            assert!(!consume(KeyCode::Escape), "it was taken before the hold");
        });
    }

    #[test]
    fn unseen_ids_are_pruned() {
        let [a, b, _] = ids();
        let tween_id = a.with("t");
        let draw = |input: FrameInput, with_a: bool| {
            frame(input, || {
                if with_a {
                    interact(a, Rect::new(0.0, 0.0, 80.0, 40.0), true, true);
                    tween(tween_id, 1.0, 100);
                }
                interact(b, Rect::new(100.0, 0.0, 80.0, 40.0), true, true);
            })
        };
        draw(FrameInput::default(), true);
        draw(keys(&[KeyCode::Tab]), true);
        assert_eq!(focused(), Some(a));
        assert!(super::super::anim::has(tween_id));
        draw(FrameInput::default(), false);
        assert_eq!(focused(), None);
        assert!(!super::super::anim::has(tween_id));
    }

    #[test]
    fn reset_forgets_focus() {
        draw_row(FrameInput::default());
        draw_row(keys(&[KeyCode::Tab]));
        assert!(focused().is_some());
        reset();
        assert_eq!(focused(), None);
        assert!(!keyboard_mode());
    }

    #[test]
    fn modal_layer_confines_tab() {
        let [a, b, c] = ids();
        let rects = row();
        let draw = |input: FrameInput| {
            frame(input, || {
                interact(a, rects[0], true, true);
                interact(b, rects[1], true, true);
                with_layer(Layer::Overlay, || {
                    modal_rect(Rect::new(0.0, 100.0, 300.0, 100.0));
                    interact(c, rects[2], true, true);
                });
            })
        };
        draw(FrameInput::default());
        // The modal rect exists from the previous frame on.
        draw(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(c));
        draw(keys(&[KeyCode::Tab]));
        assert_eq!(focused(), Some(c));
        draw(keys(&[KeyCode::Left]));
        assert_eq!(focused(), Some(c));
    }
}
