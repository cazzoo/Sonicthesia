//! Containers: scroll area, tabs, nav item, sidebar panel and page header.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::HashMap;

use neothesia_core::design::studio::{Rgba, TextStyle, motion, radius, size};

use super::anim::tween;
use super::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp, paint_button,
    paint_icon_button, with_alpha,
};
use super::display::{BADGE_H, badge_count, badge_width, nickname_avatar};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{
    Response, Visual, cancel_press, drag_claimed, interact, paint_focus_ring, pointer_over,
    pop_pointer_clip, push_pointer_clip, under_modal,
};
use super::overlay::tooltip_deferred;
use crate::gfx::{
    self, Color, KeyCode, draw_rectangle, draw_rounded_rectangle, draw_styled,
    draw_styled_ellipsized, ellipsize, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

// ------------------------------------------------------------------------ scroll area

const WHEEL_PX: f32 = 60.0;
const WHEEL_MS: u32 = 120;
const DRAG_THRESHOLD: f32 = 6.0;
const FOCUS_MARGIN: f32 = 16.0;
const FADE_H: f32 = 40.0;
const FADE_STEP: f32 = 2.0;
const BAR_W: f32 = 6.0;
const BAR_INSET: f32 = 4.0;
/// Width taken from the content when the scrollbar is needed.
pub(crate) const BAR_GUTTER: f32 = 14.0;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ScrollState {
    /// How far the content is scrolled (what the content rect is shifted by).
    pub offset: f32,
    /// The largest offset: content height minus the viewport, never negative.
    pub max: f32,
}

#[derive(Clone, Copy)]
struct Drag {
    start_y: f32,
    start_target: f32,
    active: bool,
}

#[derive(Default)]
struct Scroll {
    /// Where the offset is heading; the drawn offset tweens towards it.
    target: f32,
    /// The offset drawn last frame, to turn last frame's rects into content space.
    last_offset: f32,
    drag: Option<Drag>,
    seen: bool,
}

/// The scrollable areas of the last frame and of this one, with how deeply each is nested, so
/// the wheel over an inner area does not also scroll the area around it.
#[derive(Default)]
struct WheelAreas {
    prev: Vec<(Rect, usize)>,
    cur: Vec<(Rect, usize)>,
    depth: usize,
}

thread_local! {
    static SCROLLS: RefCell<HashMap<WidgetId, Scroll>> = RefCell::new(HashMap::new());
    static WHEEL_AREAS: RefCell<WheelAreas> = RefCell::new(WheelAreas::default());
}

/// Whether the pointer was over a scrollable area nested deeper than `depth` last frame.
fn inner_area_under(pos: (f32, f32), depth: usize) -> bool {
    WHEEL_AREAS.with_borrow(|w| {
        w.prev
            .iter()
            .any(|(r, d)| *d > depth && r.contains(pos.0, pos.1))
    })
}

pub(super) fn begin_frame() {
    SCROLLS.with_borrow_mut(|m| m.values_mut().for_each(|s| s.seen = false));
    WHEEL_AREAS.with_borrow_mut(|w| {
        w.prev = std::mem::take(&mut w.cur);
        w.depth = 0;
    });
}

/// Forget offsets of areas that were not drawn this frame.
pub(super) fn end_frame() {
    SCROLLS.with_borrow_mut(|m| m.retain(|_, s| s.seen));
}

pub(super) fn reset() {
    SCROLLS.with_borrow_mut(|m| m.clear());
    WHEEL_AREAS.with_borrow_mut(|w| *w = WheelAreas::default());
}

/// Jump the scroll area `id` to `offset` (clamped on its next draw). Unknown areas are ignored.
pub fn scroll_to(id: WidgetId, offset: f32) {
    SCROLLS.with_borrow_mut(|m| {
        if let Some(st) = m.get_mut(&id) {
            st.target = offset.max(0.0);
        }
    });
}

/// Start the scroll area `id` at `offset` when it is first drawn (clamped then). Does nothing
/// once the area exists: [`scroll_to`] moves a live one.
pub fn scroll_start_at(id: WidgetId, offset: f32) {
    SCROLLS.with_borrow_mut(|m| {
        m.entry(id).or_insert_with(|| Scroll {
            target: offset.max(0.0),
            last_offset: offset.max(0.0),
            ..Scroll::default()
        });
    });
}

/// A vertically scrolling viewport. `f` draws the content into the rect it is given: already
/// shifted by the scroll offset and `content_h` tall. It is clipped to `rect` (nesting inside
/// outer clips), and pointer input reaches its widgets only inside `rect`. An area inside
/// another one takes the wheel while the pointer is over it and it has room to scroll. The fade at the
/// edges blends into `surface`; use [`scroll_area_on`] on another background.
pub fn scroll_area(id: WidgetId, rect: Rect, content_h: f32, f: impl FnOnce(Rect)) -> ScrollState {
    scroll_area_on(id, rect, content_h, theme().surface, f)
}

/// [`scroll_area`] with the colour the edge fades blend into.
pub fn scroll_area_on(
    id: WidgetId,
    view: Rect,
    content_h: f32,
    fade: Rgba,
    f: impl FnOnce(Rect),
) -> ScrollState {
    let max = (content_h - view.h).max(0.0);
    let ptr = input::pointer();
    let hovered = pointer_over(view);
    let depth = WHEEL_AREAS.with_borrow(|w| w.depth);
    let wheel_free = !inner_area_under(ptr.pos, depth);

    let (target, dragging) = SCROLLS.with_borrow_mut(|m| {
        let st = m.entry(id).or_default();
        st.seen = true;
        st.target = st.target.clamp(0.0, max);

        if max > 0.0 {
            if drag_claimed() {
                // A child (a slider) is dragging: the press is not ours.
                st.drag = None;
            } else if ptr.pressed && hovered {
                st.drag = Some(Drag {
                    start_y: ptr.pos.1,
                    start_target: st.target,
                    active: false,
                });
            }
            if let Some(d) = &mut st.drag {
                if ptr.down && !d.active && (ptr.pos.1 - d.start_y).abs() > DRAG_THRESHOLD {
                    d.active = true;
                }
                if d.active {
                    // The press no longer belongs to the child under it.
                    cancel_press();
                    st.target = (d.start_target - (ptr.pos.1 - d.start_y)).clamp(0.0, max);
                }
            }
            if hovered && wheel_free && input::wheel().1 != 0.0 {
                st.target = (st.target - input::wheel().1 * WHEEL_PX).clamp(0.0, max);
            }
            if focus::focused_in_scope(id)
                && focus::keyboard_moved_recently()
                && let Some(r) = focus::focused_rect()
            {
                // Last frame's screen rect, in content space.
                let (top, bottom) = (
                    r.y + st.last_offset - view.y,
                    r.bottom() + st.last_offset - view.y,
                );
                if top - FOCUS_MARGIN < st.target {
                    st.target = (top - FOCUS_MARGIN).clamp(0.0, max);
                } else if bottom + FOCUS_MARGIN > st.target + view.h {
                    st.target = (bottom + FOCUS_MARGIN - view.h).clamp(0.0, max);
                }
            }
        }
        let dragging = st.drag.is_some_and(|d| d.active);
        if ptr.released || (!ptr.down && !ptr.pressed) {
            st.drag = None;
        }
        (st.target, dragging)
    });

    // A drag follows the pointer exactly; everything else eases.
    let offset = tween(
        id.with("scroll"),
        target,
        if dragging { 0 } else { WHEEL_MS },
    )
    .clamp(0.0, max);
    SCROLLS.with_borrow_mut(|m| {
        if let Some(st) = m.get_mut(&id) {
            st.last_offset = offset;
        }
    });
    let moving = (offset - target).abs() > 0.5;
    let bar = tween(
        id.with("bar"),
        if max > 0.0 && (hovered || dragging || moving) {
            1.0
        } else {
            0.0
        },
        motion::HOVER_MS,
    );

    let content_w = if max > 0.0 {
        view.w - BAR_GUTTER
    } else {
        view.w
    };
    let content = Rect::new(view.x, view.y - offset, content_w, content_h);
    gfx::push_clip(view.x, view.y, view.w, view.h);
    push_pointer_clip(view);
    focus::push_scope(id);
    WHEEL_AREAS.with_borrow_mut(|w| {
        if max > 0.0 {
            w.cur.push((view, w.depth));
        }
        w.depth += 1;
    });
    f(content);
    WHEEL_AREAS.with_borrow_mut(|w| w.depth -= 1);
    focus::pop_scope();
    pop_pointer_clip();
    // After the children, so a slider or text field that claimed or consumed a key keeps it.
    if max > 0.0 && !under_modal() && focus::focused_in_scope(id) {
        let step = view.h * 0.9;
        let mut delta: Option<f32> = None;
        if focus::consume_unclaimed(KeyCode::PageDown) {
            delta = Some(step);
        }
        if focus::consume_unclaimed(KeyCode::PageUp) {
            delta = Some(-step);
        }
        let home = focus::consume_unclaimed(KeyCode::Home);
        let end = focus::consume_unclaimed(KeyCode::End);
        SCROLLS.with_borrow_mut(|m| {
            if let Some(st) = m.get_mut(&id) {
                if let Some(d) = delta {
                    st.target = (st.target + d).clamp(0.0, max);
                }
                if home {
                    st.target = 0.0;
                }
                if end {
                    st.target = max;
                }
            }
        });
    }
    paint_scroll_chrome(view, offset, max, content_h, bar, fade);
    gfx::pop_clip();
    ScrollState { offset, max }
}

/// The edge fades and the scrollbar of a scroll area, for a given state. `bar` is the
/// scrollbar's opacity (0..=1); the fades blend into `fade`. Call it inside the area's clip.
pub fn paint_scroll_chrome(
    view: Rect,
    offset: f32,
    max: f32,
    content_h: f32,
    bar: f32,
    fade: Rgba,
) {
    if max <= 0.0 {
        return;
    }
    let bg = c(fade);
    if offset < max - 0.5 {
        paint_fade(view, bg, false);
    }
    if offset > 0.5 {
        paint_fade(view, bg, true);
    }
    if bar <= 0.0 {
        return;
    }
    let p = theme();
    let track = Rect::new(
        view.right() - BAR_INSET - BAR_W,
        view.y + 6.0,
        BAR_W,
        view.h - 12.0,
    );
    let thumb_h = (track.h * view.h / content_h).clamp(32.0_f32.min(track.h), track.h);
    let thumb_y = track.y + (track.h - thumb_h) * (offset / max).clamp(0.0, 1.0);
    draw_rounded_rectangle(
        track.x,
        track.y,
        track.w,
        track.h,
        radius::FULL,
        with_alpha(c(p.track), bar),
    );
    draw_rounded_rectangle(
        track.x,
        thumb_y,
        track.w,
        thumb_h,
        radius::FULL,
        with_alpha(c(p.text_muted), bar),
    );
}

/// A 40 px gradient from transparent to `bg` at the bottom edge (or at the top, mirrored).
fn paint_fade(view: Rect, bg: Color, top: bool) {
    let steps = (FADE_H / FADE_STEP) as usize;
    for i in 0..steps {
        let a = (i + 1) as f32 / steps as f32;
        let off = i as f32 * FADE_STEP;
        let y = if top {
            view.y + FADE_H - off - FADE_STEP
        } else {
            view.bottom() - FADE_H + off
        };
        draw_rectangle(view.x, y, view.w, FADE_STEP, with_alpha(bg, a));
    }
}

// ------------------------------------------------------------------------------ tabs

const TAB_GAP: f32 = 28.0;
const BAR_H: f32 = 3.0;

/// Where each label sits: left to right with 28 px between, labels shrunk to fit `rect`.
pub fn tab_rects(rect: Rect, labels: &[&str]) -> Vec<Rect> {
    let n = labels.len().max(1) as f32;
    let max_w = ((rect.w - TAB_GAP * (n - 1.0)) / n).max(0.0);
    let mut x = rect.x;
    labels
        .iter()
        .map(|l| {
            let w = text_width(l, TextStyle::Small).min(max_w);
            let r = Rect::new(x, rect.y, w, rect.h);
            x += w + TAB_GAP;
            r
        })
        .collect()
}

/// Tabs with the underline at `bar` = (x, width); `focused` rings the selected label.
fn paint_tabs_bar(
    rect: Rect,
    labels: &[&str],
    selected: usize,
    bar: (f32, f32),
    focused: bool,
    enabled: bool,
) {
    let p = theme();
    let a = if enabled { 1.0 } else { 0.4 };
    let rects = tab_rects(rect, labels);
    draw_rectangle(
        rect.x,
        rect.bottom() - 1.0,
        rect.w,
        1.0,
        with_alpha(c(p.border), a),
    );
    let lh = TextStyle::Small.spec().line_height;
    for (i, (label, r)) in labels.iter().zip(&rects).enumerate() {
        let col = if i == selected { p.text } else { p.text_muted };
        let y = r.y + (r.h - BAR_H - lh) / 2.0;
        draw_styled_ellipsized(label, r.x, y, r.w, TextStyle::Small, with_alpha(c(col), a));
    }
    draw_rectangle(
        bar.0,
        rect.bottom() - BAR_H,
        bar.1,
        BAR_H,
        with_alpha(c(p.accent), a),
    );
    if focused
        && enabled
        && let Some(r) = rects.get(selected)
    {
        let ring = Rect::new(r.x - 6.0, r.y + 2.0, r.w + 12.0, r.h - 4.0);
        paint_focus_ring(ring, radius::CHIP, c(p.surface));
    }
}

/// Tabs for a given selection and focus state, with the underline in place.
pub fn paint_tabs(rect: Rect, labels: &[&str], selected: usize, focused: bool) {
    let rects = tab_rects(rect, labels);
    let bar = rects.get(selected).map_or((rect.x, 0.0), |r| (r.x, r.w));
    paint_tabs_bar(rect, labels, selected, bar, focused, true);
}

/// Underline tabs. One focus stop: Left and Right (claimed) change the selection while it is
/// focused, a click selects the label nearest the pointer. The underline slides over
/// `PANEL_MS`. `clicked` in the response means the selection changed.
pub fn tabs(
    id: WidgetId,
    rect: Rect,
    labels: &[&str],
    selected: &mut usize,
    enabled: bool,
) -> Response {
    let mut res = interact(id, rect, enabled && !labels.is_empty(), true);
    if labels.is_empty() {
        return res;
    }
    let before = *selected;
    let rects = tab_rects(rect, labels);
    if res.clicked && res.hovered {
        let x = input::pointer().pos.0;
        let dist = |r: &Rect| (r.x - x).max(x - r.right()).max(0.0);
        if let Some(i) =
            (0..rects.len()).min_by(|a, b| dist(&rects[*a]).total_cmp(&dist(&rects[*b])))
        {
            *selected = i;
        }
    }
    if res.focused && !under_modal() {
        focus::claim_keys(id, &[KeyCode::Left, KeyCode::Right]);
        if focus::consume(KeyCode::Right) {
            *selected = (*selected + 1).min(labels.len() - 1);
        }
        if focus::consume(KeyCode::Left) {
            *selected = selected.saturating_sub(1);
        }
    }
    *selected = (*selected).min(labels.len() - 1);
    let r = rects[*selected];
    let bar = (
        tween(id.with("bar_x"), r.x, motion::PANEL_MS),
        tween(id.with("bar_w"), r.w, motion::PANEL_MS),
    );
    paint_tabs_bar(rect, labels, *selected, bar, res.visual.focused, enabled);
    res.clicked = *selected != before;
    res
}

// -------------------------------------------------------------------------- nav item

const NAV_PAD: f32 = 14.0;
const NAV_ICON: f32 = 22.0;
const NAV_GAP: f32 = 14.0;
/// Below this width the item is the icon-only rail.
const RAIL_MAX_W: f32 = 120.0;
const RAIL_BADGE_OVERLAP: f32 = 6.0;

pub struct NavLayout {
    /// Icon centre.
    pub icon: (f32, f32),
    /// Label x and text, ellipsized before the badge; `None` in the rail.
    pub label: Option<(f32, Cow<'static, str>)>,
    /// Badge centre, when there is a count.
    pub badge: Option<(f32, f32)>,
}

/// The narrowest a full (not rail) nav item can be and still show `label` whole.
pub fn nav_item_min_width(label: &str) -> f32 {
    2.0 * NAV_PAD + NAV_ICON + NAV_GAP + crate::gfx::text_width(label, TextStyle::BodyStrong)
}

pub fn nav_layout(rect: Rect, label: &str, badge: Option<u32>) -> NavLayout {
    let cy = rect.y + rect.h / 2.0;
    if rect.w < RAIL_MAX_W {
        let cx = rect.x + rect.w / 2.0;
        // The badge overlaps the icon's top-right corner by a few px, inside the item.
        let badge_at = badge.map(|n| {
            let w = badge_width(n);
            let left = (cx + NAV_ICON / 2.0 - RAIL_BADGE_OVERLAP).min(rect.right() - 2.0 - w);
            (left + w / 2.0, rect.y + BADGE_H / 2.0)
        });
        return NavLayout {
            icon: (cx, cy),
            label: None,
            badge: badge_at,
        };
    }
    let x = rect.x + NAV_PAD + NAV_ICON + NAV_GAP;
    let mut right = rect.right() - NAV_PAD;
    let badge_at = badge.map(|n| {
        let w = badge_width(n);
        right -= w + NAV_GAP;
        (rect.right() - NAV_PAD - w / 2.0, cy)
    });
    NavLayout {
        icon: (rect.x + NAV_PAD + NAV_ICON / 2.0, cy),
        label: Some((
            x,
            Cow::Owned(ellipsize(label, TextStyle::BodyStrong, (right - x).max(0.0)).into_owned()),
        )),
        badge: badge_at,
    }
}

/// The tooltip text of a nav item: its label, in the rail only.
pub fn nav_tooltip(rect: Rect, label: &str) -> Option<String> {
    (rect.w < RAIL_MAX_W).then(|| label.to_string())
}

/// A nav item in a given visual state (`visual.selected` is not used; pass `active`).
pub fn paint_nav_item(
    rect: Rect,
    visual: Visual,
    icon: Icon,
    label: &str,
    active: bool,
    badge: Option<u32>,
) {
    let p = theme();
    let h = if active { 1.0 } else { visual.hover };
    let bg = if active {
        c(p.accent_soft)
    } else {
        with_alpha(c(p.surface_raised), h)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, bg);
    let l = nav_layout(rect, label, badge);
    let dim = |col| {
        if visual.disabled {
            with_alpha(col, 0.4)
        } else {
            col
        }
    };
    let fg = dim(if active {
        c(p.text)
    } else {
        lerp(c(p.text_muted), c(p.text), h)
    });
    let icon_col = dim(if active { c(p.accent) } else { fg });
    draw_icon(icon, l.icon.0, l.icon.1, NAV_ICON, icon_col);
    if let Some((x, text)) = &l.label {
        let lh = TextStyle::BodyStrong.spec().line_height;
        draw_styled(
            text,
            *x,
            rect.y + (rect.h - lh) / 2.0,
            TextStyle::BodyStrong,
            fg,
        );
    }
    if let (Some(n), Some((bx, by))) = (badge, l.badge) {
        badge_count(bx, by, n);
    }
    if visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.sidebar));
    }
}

/// A sidebar item, normally 52 px tall. Narrower than 120 px it is the rail: only the icon,
/// with the label as a tooltip.
pub fn nav_item(
    id: WidgetId,
    rect: Rect,
    icon: Icon,
    label: &str,
    active: bool,
    badge: Option<u32>,
) -> Response {
    nav_item_enabled(id, rect, icon, label, active, badge, true)
}

/// [`nav_item`] that can be disabled: drawn dimmed, no hover, focus or clicks.
pub fn nav_item_enabled(
    id: WidgetId,
    rect: Rect,
    icon: Icon,
    label: &str,
    active: bool,
    badge: Option<u32>,
    enabled: bool,
) -> Response {
    let mut res = interact(id, rect, enabled, true);
    res.visual.selected = active;
    paint_nav_item(rect, res.visual, icon, label, active, badge);
    if let Some(text) = nav_tooltip(rect, label) {
        tooltip_deferred(id.with("tip"), rect, &text);
    }
    res
}

const AVATAR_D: f32 = 30.0;
const AVATAR_PAD: f32 = 16.0;
const AVATAR_GAP: f32 = 12.0;

/// Where a nav item with an avatar puts it (its centre) and the name (x and ellipsized
/// text); no name in the rail.
pub fn nav_avatar_layout(rect: Rect, name: &str) -> ((f32, f32), Option<(f32, String)>) {
    let cy = rect.y + rect.h / 2.0;
    if rect.w < RAIL_MAX_W {
        return ((rect.x + rect.w / 2.0, cy), None);
    }
    let x = rect.x + AVATAR_PAD + AVATAR_D + AVATAR_GAP;
    let room = (rect.right() - NAV_PAD - x).max(0.0);
    let text = ellipsize(name, TextStyle::BodyStrong, room).into_owned();
    ((rect.x + AVATAR_PAD + AVATAR_D / 2.0, cy), Some((x, text)))
}

/// [`nav_item_enabled`] for a player: their avatar and name in place of an icon and label.
pub fn nav_item_avatar(
    id: WidgetId,
    rect: Rect,
    name: &str,
    active: bool,
    enabled: bool,
) -> Response {
    let mut res = interact(id, rect, enabled, true);
    res.visual.selected = active;
    let p = theme();
    let h = if active { 1.0 } else { res.visual.hover };
    let bg = if active {
        c(p.accent_soft)
    } else {
        with_alpha(c(p.surface_raised), h)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, bg);
    let ((cx, cy), label) = nav_avatar_layout(rect, name);
    gfx::with_opacity(if enabled { 1.0 } else { 0.4 }, || {
        nickname_avatar(cx, cy, AVATAR_D, name, None);
        if let Some((x, text)) = &label {
            let fg = if active {
                c(p.text)
            } else {
                lerp(c(p.text_muted), c(p.text), h)
            };
            let lh = TextStyle::BodyStrong.spec().line_height;
            draw_styled(text, *x, cy - lh / 2.0, TextStyle::BodyStrong, fg);
        }
    });
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.sidebar));
    }
    if label.is_none() {
        tooltip_deferred(id.with("tip"), rect, name);
    }
    res
}

/// The sidebar surface: the `sidebar` colour with a 1 px `border` on its right edge.
pub fn paint_sidebar_panel(rect: Rect) {
    let p = theme();
    draw_rectangle(rect.x, rect.y, rect.w, rect.h, c(p.sidebar));
    draw_rectangle(rect.right() - 1.0, rect.y, 1.0, rect.h, c(p.border));
}

// ------------------------------------------------------------------------ page header

const HEADER_GAP: f32 = 12.0;
const HEADER_TITLE_GAP: f32 = 16.0;

pub struct HeaderLayout {
    pub back: Option<Rect>,
    /// Where the title (and subtitle) may draw: ends before the first action.
    pub title: Rect,
    pub actions: Vec<Rect>,
}

fn action_props<'a>(label: &'a str, kind: ButtonKind) -> ButtonProps<'a> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Small,
        ..ButtonProps::default()
    }
}

pub fn page_header_layout(rect: Rect, back: bool, actions: &[(&str, ButtonKind)]) -> HeaderLayout {
    let cy = rect.y + rect.h / 2.0;
    let mut left = rect.x;
    let back = back.then(|| {
        let r = Rect::new(
            rect.x,
            cy - size::HIT_MIN / 2.0,
            size::HIT_MIN,
            size::HIT_MIN,
        );
        left = r.right() + HEADER_GAP;
        r
    });
    let h = ButtonSize::Small.height();
    let mut right = rect.right();
    let mut rects: Vec<Rect> = actions
        .iter()
        .rev()
        .map(|(label, kind)| {
            let w = button_width(&action_props(label, *kind));
            right -= w;
            let r = Rect::new(right, cy - h / 2.0, w, h);
            right -= HEADER_GAP;
            r
        })
        .collect();
    rects.reverse();
    let title_right = rects
        .first()
        .map_or(rect.right(), |r| r.x - HEADER_TITLE_GAP);
    HeaderLayout {
        back,
        title: Rect::new(left, rect.y, (title_right - left).max(0.0), rect.h),
        actions: rects,
    }
}

/// The title as drawn: ellipsized to end before the actions.
pub fn header_title_text<'a>(layout: &HeaderLayout, title: &'a str) -> Cow<'a, str> {
    ellipsize(title, TextStyle::H1, layout.title.w)
}

fn paint_header_text(layout: &HeaderLayout, title: &str, subtitle: Option<&str>) {
    let p = theme();
    let t = layout.title;
    let (h1, sm) = (
        TextStyle::H1.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let block = h1 + if subtitle.is_some() { sm } else { 0.0 };
    let y = t.y + (t.h - block) / 2.0;
    draw_styled(
        &header_title_text(layout, title),
        t.x,
        y,
        TextStyle::H1,
        c(p.text),
    );
    if let Some(sub) = subtitle {
        draw_styled_ellipsized(sub, t.x, y + h1, t.w, TextStyle::Small, c(p.text_muted));
    }
}

/// A page header in its resting state, for the gallery and screenshots.
pub fn paint_page_header(
    rect: Rect,
    title: &str,
    subtitle: Option<&str>,
    back: bool,
    actions: &[(&str, ButtonKind)],
) {
    let l = page_header_layout(rect, back, actions);
    paint_header_text(&l, title, subtitle);
    if let Some(r) = l.back {
        paint_icon_button(r, Icon::Back, ButtonKind::Secondary, Visual::default());
    }
    for (r, (label, kind)) in l.actions.iter().zip(actions) {
        paint_button(*r, &action_props(label, *kind), Visual::default());
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PageHeaderResponse {
    /// The back button was clicked.
    pub back: bool,
    /// Index of the action that was clicked.
    pub action: Option<usize>,
}

/// A page header: optional back button, H1 title (with an optional subtitle) ellipsized
/// before the right-aligned actions.
pub fn page_header(
    id: WidgetId,
    rect: Rect,
    title: &str,
    subtitle: Option<&str>,
    back: bool,
    actions: &[(&str, ButtonKind)],
) -> PageHeaderResponse {
    let l = page_header_layout(rect, back, actions);
    paint_header_text(&l, title, subtitle);
    let mut out = PageHeaderResponse::default();
    if let Some(r) = l.back {
        out.back = icon_button(
            id.with("back"),
            r,
            Icon::Back,
            "Back",
            ButtonKind::Secondary,
            true,
        )
        .clicked;
    }
    for (i, (r, (label, kind))) in l.actions.iter().zip(actions).enumerate() {
        if button(id.with(("action", i)), *r, &action_props(label, *kind)).clicked {
            out.action = Some(i);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_nav_item_with_an_avatar_cuts_the_name_and_clicks() {
        use super::super::testing::*;
        let rect = Rect::new(20.0, 100.0, 212.0, 52.0);
        let long = "Alex Noa Sam Charlie Robin Camille Alex ";
        let (_, label) = super::nav_avatar_layout(rect, long);
        let (x, text) = label.unwrap();
        assert!(text.ends_with('\u{2026}'));
        assert!(x + crate::gfx::text_width(&text, TextStyle::BodyStrong) <= rect.right());
        let rail = Rect::new(16.0, 100.0, 72.0, 56.0);
        assert!(super::nav_avatar_layout(rail, long).1.is_none());

        super::super::reset();
        let id = WidgetId::new("player");
        let mut clicked = false;
        for input in [press(40.0, 120.0), release(40.0, 120.0)] {
            frame(input, || {
                clicked = super::nav_item_avatar(id, rect, long, false, true).clicked;
            });
        }
        assert!(clicked);
    }

    use std::cell::Cell;

    use super::super::interact::{interact, pop_pointer_clip, push_pointer_clip};
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::gfx::KeyCode;
    use crate::ui::theme::with_reduce_motion;

    const VIEW: Rect = Rect::new(100.0, 100.0, 400.0, 200.0);

    fn at_wheel(x: f32, y: f32, notches: f32) -> FrameInput {
        FrameInput {
            wheel: (0.0, notches),
            ..at(x, y)
        }
    }

    fn area(input: FrameInput, content_h: f32) -> ScrollState {
        let mut st = ScrollState::default();
        frame(input, || {
            st = scroll_area(WidgetId::new("sa"), VIEW, content_h, |_| {});
        });
        st
    }

    #[test]
    fn scroll_clamps_to_content() {
        with_reduce_motion(true, || {
            // Content shorter than the area: nothing to scroll.
            let st = area(at_wheel(200.0, 200.0, -5.0), 120.0);
            assert_eq!((st.offset, st.max), (0.0, 0.0));
            crate::ui::kit::reset();
            // Wheel down past the end clamps to the last row, wheel up past the start to 0.
            area(FrameInput::default(), 1000.0);
            let st = area(at_wheel(200.0, 200.0, -100.0), 1000.0);
            assert_eq!((st.offset, st.max), (800.0, 800.0));
            let st = area(at_wheel(200.0, 200.0, 100.0), 1000.0);
            assert_eq!(st.offset, 0.0);
        });
    }

    #[test]
    fn the_wheel_over_an_inner_area_does_not_scroll_the_outer_one() {
        with_reduce_motion(true, || {
            let inner = Rect::new(150.0, 150.0, 200.0, 100.0);
            let run = |input: FrameInput| {
                let mut offsets = (0.0, 0.0);
                frame(input, || {
                    let outer = scroll_area(WidgetId::new("outer"), VIEW, 1000.0, |_| {
                        offsets.1 =
                            scroll_area(WidgetId::new("inner"), inner, 400.0, |_| {}).offset;
                    });
                    offsets.0 = outer.offset;
                });
                offsets
            };
            run(FrameInput::default());
            // The first wheel frame only learns where the inner area is; its claim then holds.
            run(at(200.0, 200.0));
            assert_eq!(run(at_wheel(200.0, 200.0, -1.0)), (0.0, 60.0));
            // Beside the inner area the outer one scrolls.
            assert_eq!(run(at_wheel(450.0, 200.0, -1.0)), (60.0, 60.0));
            // An inner area with nothing to scroll leaves the wheel to the outer one.
            crate::ui::kit::reset();
            let short = |input: FrameInput| {
                let mut outer_offset = 0.0;
                frame(input, || {
                    outer_offset = scroll_area(WidgetId::new("outer"), VIEW, 1000.0, |_| {
                        scroll_area(WidgetId::new("inner"), inner, 80.0, |_| {});
                    })
                    .offset;
                });
                outer_offset
            };
            short(FrameInput::default());
            assert_eq!(short(at_wheel(200.0, 200.0, -1.0)), 60.0);
        });
    }

    #[test]
    fn wheel_scrolls_and_drag_suppresses_click() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let clicked = Cell::new(false);
            let run = |input: FrameInput| {
                let mut st = ScrollState::default();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |content| {
                        // One tall widget filling the content.
                        clicked.set(interact(WidgetId::new("row"), content, true, true).clicked);
                    });
                });
                st
            };
            run(FrameInput::default());
            // 60 px per notch, and only with the pointer over the area.
            assert_eq!(run(at_wheel(200.0, 200.0, -1.0)).offset, 60.0);
            assert_eq!(run(at_wheel(900.0, 200.0, -1.0)).offset, 60.0);
            assert_eq!(run(at_wheel(200.0, 200.0, 1.0)).offset, 0.0);
            // A tap without movement clicks the child.
            run(press(200.0, 200.0));
            run(release(200.0, 200.0));
            assert!(clicked.get());
            // A drag past 6 px scrolls and the release does not click.
            run(press(200.0, 250.0));
            run(FrameInput {
                primary_down: true,
                ..at(200.0, 245.0)
            });
            assert_eq!(
                run(FrameInput {
                    primary_down: true,
                    ..at(200.0, 245.0)
                })
                .offset,
                0.0
            );
            let st = run(FrameInput {
                primary_down: true,
                ..at(200.0, 210.0)
            });
            assert_eq!(st.offset, 40.0, "content follows the pointer");
            run(release(200.0, 210.0));
            assert!(!clicked.get(), "no click after a drag");
        });
    }

    #[test]
    fn hidden_row_under_pointer_ignores_click() {
        let clicked = Cell::new(false);
        let run = |input: FrameInput| {
            frame(input, || {
                push_pointer_clip(Rect::new(0.0, 0.0, 200.0, 100.0));
                // A row that sticks out below the viewport.
                clicked.set(
                    interact(
                        WidgetId::new("row"),
                        Rect::new(0.0, 80.0, 200.0, 50.0),
                        true,
                        true,
                    )
                    .clicked,
                );
                pop_pointer_clip();
            });
        };
        run(FrameInput::default());
        run(press(50.0, 120.0));
        run(release(50.0, 120.0));
        assert!(!clicked.get(), "the hidden part of the row ignores clicks");
        run(press(50.0, 90.0));
        run(release(50.0, 90.0));
        assert!(clicked.get(), "the visible part still clicks");
    }

    #[test]
    fn focus_into_view_scrolls() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let run = |input: FrameInput| {
                let mut st = ScrollState::default();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |content| {
                        for i in 0..20 {
                            let r =
                                Rect::new(content.x, content.y + i as f32 * 50.0, content.w, 44.0);
                            interact(WidgetId::new("row").with(i), r, true, true);
                        }
                    });
                });
                st
            };
            run(FrameInput::default());
            for _ in 0..8 {
                run(keys(&[KeyCode::Tab]));
            }
            // Row 7 (content y 350..394) is focused after the next frame and brought into view.
            let st = run(FrameInput::default());
            let (top, bottom) = (350.0, 394.0);
            assert!(st.offset <= top - 16.0 + 0.5, "{}", st.offset);
            assert!(st.offset + VIEW.h >= bottom + 16.0 - 0.5, "{}", st.offset);
            assert!(focus::focused_rect().is_some());
            // Wheel scrolling afterwards is not undone by the stale focus.
            let st = run(at_wheel(200.0, 200.0, 5.0));
            assert!(st.offset < 200.0);
        });
    }

    #[test]
    fn tabs_arrows_change_selection() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("tabs");
            let r = Rect::new(0.0, 0.0, 600.0, 44.0);
            let sel = Cell::new(0usize);
            let run = |input: FrameInput| {
                let mut s = sel.get();
                frame(input, || {
                    tabs(id, r, &["Today", "Courses", "Achievements"], &mut s, true);
                });
                sel.set(s);
            };
            run(FrameInput::default());
            run(keys(&[KeyCode::Tab]));
            assert_eq!(focused(), Some(id));
            run(keys(&[KeyCode::Right]));
            assert_eq!(sel.get(), 1);
            run(keys(&[KeyCode::Right]));
            run(keys(&[KeyCode::Right]));
            assert_eq!(sel.get(), 2, "clamped at the last tab");
            run(keys(&[KeyCode::Left]));
            assert_eq!(sel.get(), 1);
            assert_eq!(focused(), Some(id), "arrows do not move focus away");
            // A click on a label selects it.
            let rects = tab_rects(r, &["Today", "Courses", "Achievements"]);
            let x = rects[0].x + rects[0].w / 2.0;
            run(press(x, 20.0));
            run(release(x, 20.0));
            assert_eq!(sel.get(), 0);
        });
    }

    #[test]
    fn nav_item_rail_hides_label() {
        let wide = Rect::new(0.0, 0.0, 300.0, 52.0);
        let rail = Rect::new(0.0, 0.0, 104.0, 52.0);
        assert!(nav_layout(wide, "Library", None).label.is_some());
        let l = nav_layout(rail, "Library", Some(3));
        assert!(l.label.is_none());
        assert!((l.icon.0 - 52.0).abs() < 0.01, "icon centred in the rail");
        assert_eq!(nav_tooltip(wide, "Library"), None);
        assert_eq!(nav_tooltip(rail, "Library").as_deref(), Some("Library"));
        // A long label ellipsizes inside the row, before the badge.
        let long = "A very long library name that cannot fit in the sidebar row";
        let l = nav_layout(wide, long, Some(12));
        let (x, text) = l.label.unwrap();
        assert!(text.ends_with('\u{2026}'));
        assert!(
            x + crate::gfx::text_width(&text, TextStyle::BodyStrong) <= wide.right() - 14.0 - 28.0
        );
    }

    #[test]
    fn page_header_title_ellipsized_before_actions() {
        let rect = Rect::new(0.0, 0.0, 700.0, 72.0);
        let actions = [
            ("Filter", ButtonKind::Secondary),
            ("Add song", ButtonKind::Primary),
        ];
        let long = "A very long page title that has to give way to the actions";
        let l = page_header_layout(rect, true, &actions);
        assert!(l.back.is_some());
        assert_eq!(l.actions.len(), 2);
        assert!(
            l.title.right() <= l.actions[0].x,
            "title ends before the actions"
        );
        assert!(l.actions[1].right() <= rect.right() + 0.01);
        let text = header_title_text(&l, long);
        assert!(text.ends_with('\u{2026}'));
        assert!(crate::gfx::text_width(&text, TextStyle::H1) <= l.title.w + 0.01);
        // No back button: the title starts at the left edge.
        let l = page_header_layout(rect, false, &actions);
        assert!(l.back.is_none() && l.title.x == rect.x);
        // A short title is untouched.
        assert_eq!(header_title_text(&l, "Learn"), "Learn");
    }

    #[test]
    fn nested_clip_inside_scroll_area() {
        use egui::{Pos2, Rect as ERect, pos2, vec2};
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(ERect::from_min_size(Pos2::ZERO, vec2(960.0, 540.0))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            crate::gfx::begin_frame(ui.ctx());
            crate::gfx::set_virtual_camera(crate::gfx::VIRTUAL_W);
            begin_frame_with(FrameInput::default());
            let r = |c: Rect| {
                crate::gfx::draw_rectangle(c.x, c.y, c.w, c.h, crate::gfx::WHITE);
            };
            scroll_area(WidgetId::new("clip"), VIEW, VIEW.h, |_| {
                r(Rect::new(0.0, 0.0, 2000.0, 2000.0));
                // A media card clips its image to its own rect, inside the area.
                crate::gfx::push_clip(0.0, 0.0, 2000.0, 150.0);
                r(Rect::new(0.0, 0.0, 2000.0, 2000.0));
                crate::gfx::pop_clip();
                r(Rect::new(0.0, 0.0, 2000.0, 2000.0));
            });
            r(Rect::new(0.0, 0.0, 2000.0, 2000.0));
            crate::ui::kit::end_frame();
            crate::gfx::end_frame();
        });
        out.textures_delta.clear();
        let clips: Vec<ERect> = out.shapes.iter().map(|s| s.clip_rect).collect();
        // Half-size window: virtual px are halved.
        let view = ERect::from_min_max(pos2(50.0, 50.0), pos2(250.0, 150.0));
        let nested = ERect::from_min_max(pos2(50.0, 50.0), pos2(250.0, 75.0));
        assert_eq!(clips.len(), 4, "{clips:?}");
        assert_eq!(clips[0], view);
        assert_eq!(clips[1], nested, "nested clip stays inside the area");
        assert_eq!(clips[2], view, "popping restores the area clip");
        assert_eq!(
            clips[3],
            ERect::from_min_max(pos2(0.0, 0.0), pos2(960.0, 540.0))
        );
    }

    #[test]
    fn slider_inside_scroll_area_keeps_drag() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let slider_rect = Rect::new(120.0, 150.0, 300.0, 56.0);
            let t = segmented::slider_track(slider_rect);
            let (y, kx) = (t.y + t.h / 2.0, t.x + t.w / 2.0);
            let v = Cell::new(100.0_f32);
            let run = |input: FrameInput| {
                let mut st = ScrollState::default();
                let mut val = v.get();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |_| {
                        segmented::slider(
                            WidgetId::new("sl"),
                            slider_rect,
                            &mut val,
                            0.0..=200.0,
                            1.0,
                            "Volume",
                            |x| format!("{x}"),
                            true,
                        );
                    });
                });
                v.set(val);
                st
            };
            run(FrameInput::default());
            run(press(kx, y));
            let mut st = ScrollState::default();
            for i in 1..=4 {
                st = run(FrameInput {
                    primary_down: true,
                    ..at(kx + 5.0 * i as f32, y + 2.5 * i as f32)
                });
            }
            assert!(v.get() > 100.0, "slider followed the drag: {}", v.get());
            assert_eq!(st.offset, 0.0, "the area did not scroll");
        });
    }

    #[test]
    fn home_in_text_field_inside_scroll_area_keeps_offset() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let field = Rect::new(120.0, 150.0, 300.0, 56.0);
            let fid = WidgetId::new("tf");
            let text = std::cell::RefCell::new(text_input::TextInput::new(20, "x"));
            let run = |input: FrameInput| {
                let mut st = ScrollState::default();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |_| {
                        text_input::text_field(fid, field, &mut text.borrow_mut(), None, true);
                    });
                });
                st
            };
            run(FrameInput::default());
            run(press(130.0, 170.0));
            run(release(130.0, 170.0));
            let st = run(at_wheel(300.0, 200.0, -2.0));
            assert!(st.offset > 0.0, "scrolled by wheel");
            let before = st.offset;
            let st = run(keys(&[KeyCode::Home]));
            assert_eq!(st.offset, before, "Home belongs to the text field");
            let st = run(FrameInput::default());
            assert_eq!(st.offset, before);
        });
    }

    #[test]
    fn page_keys_scroll_when_no_child_claims_them() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let btn = Rect::new(120.0, 150.0, 200.0, 56.0);
            let run = |input: FrameInput| {
                let mut st = ScrollState::default();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |_| {
                        interact(WidgetId::new("b"), btn, true, true);
                    });
                });
                st
            };
            run(FrameInput::default());
            run(press(130.0, 170.0));
            run(release(130.0, 170.0));
            run(FrameInput::default());
            run(keys(&[KeyCode::PageDown]));
            let st = run(FrameInput::default());
            assert!(st.offset > 100.0, "PageDown scrolled: {}", st.offset);
            let st = run(keys(&[KeyCode::End]));
            let st = run(FrameInput::default()).max.max(st.max);
            assert_eq!(st, 800.0);
        });
    }

    #[test]
    fn page_down_under_modal_does_not_scroll() {
        with_reduce_motion(true, || {
            let id = WidgetId::new("sa");
            let btn = Rect::new(120.0, 150.0, 200.0, 56.0);
            let run = |input: FrameInput, modal: bool| {
                let mut st = ScrollState::default();
                frame(input, || {
                    st = scroll_area(id, VIEW, 1000.0, |_| {
                        interact(WidgetId::new("b"), btn, true, true);
                    });
                    if modal {
                        with_layer(Layer::Overlay, || {
                            modal_rect(Rect::new(0.0, 0.0, 960.0, 540.0))
                        });
                    }
                });
                st
            };
            run(FrameInput::default(), false);
            run(press(130.0, 170.0), false);
            run(release(130.0, 170.0), false);
            run(FrameInput::default(), true);
            run(keys(&[KeyCode::PageDown]), true);
            let st = run(FrameInput::default(), true);
            assert_eq!(st.offset, 0.0, "the page under a modal does not scroll");
        });
    }

    #[test]
    fn rail_badge_does_not_cover_icon() {
        let rail = Rect::new(0.0, 0.0, 104.0, 52.0);
        for n in [3, 12, 150] {
            let l = nav_layout(rail, "Library", Some(n));
            let w = badge_width(n);
            let (bx, by) = l.badge.unwrap();
            let b = Rect::new(bx - w / 2.0, by - BADGE_H / 2.0, w, BADGE_H);
            let icon = Rect::new(
                l.icon.0 - NAV_ICON / 2.0,
                l.icon.1 - NAV_ICON / 2.0,
                NAV_ICON,
                NAV_ICON,
            );
            let ox = (b.right().min(icon.right()) - b.x.max(icon.x)).max(0.0);
            let oy = (b.bottom().min(icon.bottom()) - b.y.max(icon.y)).max(0.0);
            assert!(
                ox * oy <= 0.25 * icon.w * icon.h,
                "n={n}: overlap {}",
                ox * oy
            );
            assert!(
                b.x >= rail.x && b.right() <= rail.right() && b.y >= rail.y,
                "n={n} inside item"
            );
        }
    }

    #[test]
    fn clipped_out_rail_item_shows_no_tooltip() {
        let rail = Rect::new(0.0, 100.0, 104.0, 52.0);
        let id = WidgetId::new("rail");
        let run = |now: f64, clip: bool| {
            let mut n = 0;
            frame(
                FrameInput {
                    now,
                    ..at(50.0, 120.0)
                },
                || {
                    if clip {
                        push_pointer_clip(Rect::new(0.0, 0.0, 104.0, 90.0));
                    }
                    nav_item(id, rail, Icon::Folder, "Library", false, None);
                    if clip {
                        pop_pointer_clip();
                    }
                    n = super::super::overlay::deferred_count();
                },
            );
            n
        };
        for t in [1.0, 1.3, 1.6] {
            assert_eq!(run(t, true), 0, "clipped out: no tooltip");
        }
        crate::ui::kit::reset();
        for t in [5.0, 5.2, 5.4] {
            assert_eq!(run(t, false), 0);
        }
        assert_eq!(
            run(5.6, false),
            1,
            "visible: queued for the end of the frame"
        );
    }

    #[test]
    fn a_queued_tooltip_is_painted_before_what_is_drawn_after_it() {
        let rail = Rect::new(0.0, 100.0, 104.0, 52.0);
        let id = WidgetId::new("rail");
        let mut order = Vec::new();
        for t in [1.0, 1.2, 1.4, 1.6] {
            order = crate::gfx::record::capture(|| {
                frame(
                    FrameInput {
                        now: t,
                        ..at(50.0, 120.0)
                    },
                    || {
                        nav_item(id, rail, Icon::Folder, "Library", false, None);
                        crate::ui::kit::draw_deferred_tooltips();
                        crate::gfx::draw_styled(
                            "Toast",
                            0.0,
                            0.0,
                            TextStyle::Body,
                            crate::gfx::WHITE,
                        );
                    },
                );
            })
            .into_iter()
            .map(|d| d.text)
            .collect();
        }
        let tip = order
            .iter()
            .rposition(|t| t == "Library")
            .expect("tooltip painted");
        let toast = order
            .iter()
            .position(|t| t == "Toast")
            .expect("toast painted");
        assert!(tip < toast, "{order:?}");
    }

    #[test]
    fn disabled_tabs_ignore_click_and_focus() {
        with_reduce_motion(true, || {
            let r = Rect::new(100.0, 100.0, 600.0, 48.0);
            let mut s = 0usize;
            let mut vis = Visual::default();
            let mut run = |input: FrameInput, s: &mut usize| {
                frame(input, || {
                    vis = tabs(
                        WidgetId::new("t"),
                        r,
                        &["Today", "Courses", "Achievements"],
                        s,
                        false,
                    )
                    .visual;
                });
            };
            run(FrameInput::default(), &mut s);
            run(press(500.0, 120.0), &mut s);
            run(release(500.0, 120.0), &mut s);
            run(keys(&[KeyCode::Tab]), &mut s);
            run(keys(&[KeyCode::Right]), &mut s);
            assert_eq!(s, 0);
            assert!(focused().is_none());
            assert!(vis.disabled);
        });
    }
}
