//! The sidebar: logo, navigation, the keyboard card, Profile and Settings.

use std::borrow::Cow;

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::{DeviceStatus, ShellLayout, SidebarHit, SidebarItem};
use crate::gfx::{draw_circle, draw_rounded_rectangle, draw_styled, ellipsize};
use crate::ui::kit::button::{lerp, with_alpha};
use crate::ui::kit::containers::{nav_item_enabled, paint_sidebar_panel};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::overlay::tooltip_deferred;
use crate::ui::kit::{WidgetId, interact, paint_focus_ring};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const PAD_X: f32 = 20.0;
const PAD_TOP: f32 = 36.0;
const PAD_BOTTOM: f32 = 28.0;
const NAV_H: f32 = 52.0;
const NAV_GAP: f32 = 6.0;
const RAIL_ITEM_W: f32 = 72.0;
const RAIL_ITEM_H: f32 = 56.0;
const LOGO_MARK: f32 = 32.0;
const LOGO_GAP: f32 = 14.0;
const LOGO_BOTTOM: f32 = 36.0;
const CARD_H: f32 = 76.0;
const CARD_PAD: f32 = 16.0;
const CARD_GAP_BELOW: f32 = 14.0;
const DOT: f32 = 10.0;
const DOT_GLOW: f32 = 5.0;
const DOT_GLOW_ALPHA: f32 = 0.16;
const CHEVRON: f32 = 18.0;

const TOP_ITEMS: [SidebarItem; 5] = [
    SidebarItem::Home,
    SidebarItem::Library,
    SidebarItem::Learn,
    SidebarItem::Create,
    SidebarItem::Community,
];

fn icon_of(item: SidebarItem) -> Icon {
    match item {
        SidebarItem::Home => Icon::Home,
        SidebarItem::Library => Icon::Music,
        SidebarItem::Learn => Icon::Learn,
        SidebarItem::Create => Icon::Create,
        SidebarItem::Community => Icon::Community,
        SidebarItem::Profile => Icon::Profile,
        SidebarItem::Settings => Icon::Settings,
    }
}

fn item_w(layout: &ShellLayout) -> f32 {
    if layout.rail {
        RAIL_ITEM_W
    } else {
        layout.sidebar.w - 2.0 * PAD_X
    }
}

fn item_h(layout: &ShellLayout) -> f32 {
    if layout.rail { RAIL_ITEM_H } else { NAV_H }
}

fn item_x(layout: &ShellLayout) -> f32 {
    layout.sidebar.x + (layout.sidebar.w - item_w(layout)) / 2.0
}

/// Where the top items start: below the logo.
fn top_start(layout: &ShellLayout) -> f32 {
    let logo_h = if layout.rail {
        LOGO_MARK
    } else {
        TextStyle::H2.spec().line_height.max(LOGO_MARK)
    };
    layout.sidebar.y + PAD_TOP + logo_h + LOGO_BOTTOM
}

fn bottom_item_rect(layout: &ShellLayout, from_bottom: usize) -> Rect {
    let (w, h) = (item_w(layout), item_h(layout));
    let bottom = layout.sidebar.bottom() - PAD_BOTTOM - from_bottom as f32 * (h + NAV_GAP);
    Rect::new(item_x(layout), bottom - h, w, h)
}

/// The rect of a sidebar item.
pub(crate) fn item_rect(layout: &ShellLayout, item: SidebarItem) -> Rect {
    let (w, h) = (item_w(layout), item_h(layout));
    match item {
        SidebarItem::Settings => bottom_item_rect(layout, 0),
        SidebarItem::Profile => bottom_item_rect(layout, 1),
        _ => {
            let i = TOP_ITEMS.iter().position(|&t| t == item).unwrap_or(0);
            Rect::new(
                item_x(layout),
                top_start(layout) + i as f32 * (h + NAV_GAP),
                w,
                h,
            )
        }
    }
}

/// The keyboard card, above Profile.
pub(super) fn device_rect(layout: &ShellLayout) -> Rect {
    let profile = bottom_item_rect(layout, 1);
    let (w, h) = if layout.rail {
        (RAIL_ITEM_W, RAIL_ITEM_H)
    } else {
        (item_w(layout), CARD_H)
    };
    Rect::new(
        item_x(layout),
        profile.y - NAV_GAP - CARD_GAP_BELOW - h,
        w,
        h,
    )
}

/// A device name cut with an ellipsis to fit `max_w`.
pub(super) fn fit_device_name(name: &str, max_w: f32) -> Cow<'_, str> {
    ellipsize(name, TextStyle::BodyStrong, max_w)
}

fn paint_logo(layout: &ShellLayout) {
    let p = theme();
    let x = layout.sidebar.x
        + if layout.rail {
            (layout.sidebar.w - LOGO_MARK) / 2.0
        } else {
            PAD_X + space::S16
        };
    let y = layout.sidebar.y + PAD_TOP;
    // Three bars of the mark, on a 26-unit grid.
    let k = LOGO_MARK / 26.0;
    let bar = |bx: f32, by: f32, bw: f32, bh: f32, col| {
        draw_rounded_rectangle(x + bx * k, y + by * k, bw * k, bh * k, 1.5 * k, col);
    };
    bar(2.0, 6.0, 5.0, 18.0, c(p.accent));
    bar(10.5, 2.0, 5.0, 22.0, c(p.text));
    bar(19.0, 10.0, 5.0, 14.0, with_alpha(c(p.text), 0.55));
    if !layout.rail {
        let lh = TextStyle::H2.spec().line_height;
        draw_styled(
            "Sonicthesia",
            x + LOGO_MARK + LOGO_GAP,
            y + (LOGO_MARK - lh) / 2.0,
            TextStyle::H2,
            c(p.text),
        );
    }
}

fn paint_dot(cx: f32, cy: f32, connected: bool) {
    let p = theme();
    let col = if connected {
        c(p.success)
    } else {
        c(p.text_muted)
    };
    if connected {
        draw_circle(
            cx,
            cy,
            DOT / 2.0 + DOT_GLOW,
            with_alpha(col, DOT_GLOW_ALPHA),
        );
    }
    draw_circle(cx, cy, DOT / 2.0, col);
}

fn device_card(layout: &ShellLayout, device: &DeviceStatus, enabled: bool) -> bool {
    let p = theme();
    let id = WidgetId::new("shell").with("device");
    let rect = device_rect(layout);
    let res = interact(id, rect, enabled, true);
    let bg = lerp(c(p.surface), c(p.surface_hover), res.visual.hover);
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CARD, bg);
    if layout.rail {
        draw_icon(
            Icon::Music,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0,
            22.0,
            c(p.text_muted),
        );
        // The status dot sits on the icon's top-right corner.
        paint_dot(rect.right() - 14.0, rect.y + 14.0, device.connected);
        tooltip_deferred(
            id.with("tip"),
            rect,
            &format!("{} \u{b7} {}", device.name, device.detail),
        );
    } else {
        let dot_cx = rect.x + CARD_PAD + space::S4 + DOT_GLOW + DOT / 2.0;
        let cy = rect.y + rect.h / 2.0;
        paint_dot(dot_cx, cy, device.connected);
        let text_x = dot_cx + DOT / 2.0 + DOT_GLOW + space::S4 + 14.0;
        let text_right = rect.right() - CARD_PAD - CHEVRON - 14.0;
        let name = fit_device_name(&device.name, (text_right - text_x).max(0.0));
        let (nh, dh) = (
            TextStyle::Small.spec().line_height,
            TextStyle::Caption.spec().line_height,
        );
        let top = cy - (nh + dh) / 2.0;
        draw_styled(&name, text_x, top, TextStyle::Small, c(p.text));
        let detail = ellipsize(
            &device.detail,
            TextStyle::Caption,
            (text_right - text_x).max(0.0),
        );
        draw_styled(
            &detail,
            text_x,
            top + nh,
            TextStyle::Caption,
            c(p.text_muted),
        );
        draw_icon(
            Icon::ChevronRight,
            rect.right() - CARD_PAD - CHEVRON / 2.0,
            cy,
            CHEVRON,
            c(p.text_muted),
        );
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius::CARD, c(p.sidebar));
    }
    res.clicked
}

/// Draw the sidebar. Returns the item that was clicked this frame (the active one included, so
/// the caller can scroll to top); a click on the keyboard card is reported apart, since it opens
/// Settings on Devices. While the nav is locked the items draw disabled and nothing is returned.
pub fn sidebar(
    layout: &ShellLayout,
    active: SidebarItem,
    device: &DeviceStatus,
) -> Option<SidebarHit> {
    paint_sidebar_panel(layout.sidebar);
    paint_logo(layout);
    let enabled = !super::nav_locked();
    let item = |it: SidebarItem| {
        let id = WidgetId::new("shell").with("nav").with(it.label());
        nav_item_enabled(
            id,
            item_rect(layout, it),
            icon_of(it),
            it.label(),
            it == active,
            None,
            enabled,
        )
        .clicked
        .then_some(SidebarHit::Item(it))
    };
    let mut clicked = None;
    for it in TOP_ITEMS {
        clicked = item(it).or(clicked);
    }
    if device_card(layout, device, enabled) {
        clicked = Some(SidebarHit::DeviceCard);
    }
    clicked = item(SidebarItem::Profile).or(clicked);
    clicked = item(SidebarItem::Settings).or(clicked);
    clicked
}
