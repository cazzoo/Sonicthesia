//! The sidebar: logo, navigation, the keyboard card, Profile and Settings.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::{DeviceStatus, ShellLayout, SidebarHit, SidebarItem};
use crate::gfx::{
    draw_circle, draw_line, draw_rounded_rectangle, draw_styled, ellipsize, text_width, wrap_lines,
};
use crate::profiles::Players;
use crate::ui::kit::button::{ButtonKind, ButtonProps, paint_button};
use crate::ui::kit::button::{lerp, with_alpha};
use crate::ui::kit::containers::{nav_item_avatar, nav_item_enabled, paint_sidebar_panel};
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
const SWITCH: f32 = 44.0;
const SWITCH_GAP: f32 = 4.0;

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

/// The player's item and the switch button, with two players or more: side by side, or the
/// button under the avatar in the rail.
pub(crate) fn player_rects(layout: &ShellLayout) -> (Rect, Rect) {
    let base = bottom_item_rect(layout, 1);
    if layout.rail {
        let button = Rect::new(
            base.x + (base.w - SWITCH) / 2.0,
            base.bottom() - SWITCH,
            SWITCH,
            SWITCH,
        );
        let item = Rect::new(base.x, button.y - SWITCH_GAP - base.h, base.w, base.h);
        (item, button)
    } else {
        let item = Rect::new(base.x, base.y, base.w - SWITCH - SWITCH_GAP, base.h);
        let button = Rect::new(
            base.right() - SWITCH,
            base.y + (base.h - SWITCH) / 2.0,
            SWITCH,
            SWITCH,
        );
        (item, button)
    }
}

/// The switch button (tests).
#[cfg(test)]
pub(crate) fn switch_rect(layout: &ShellLayout) -> Rect {
    player_rects(layout).1
}

pub fn switch_id() -> WidgetId {
    WidgetId::new("shell").with("switch")
}

/// Two chevrons, up and down.
fn switch_button(rect: Rect, enabled: bool) -> bool {
    let p = theme();
    let res = interact(switch_id(), rect, enabled, true);
    let mut visual = res.visual;
    visual.focused = false;
    paint_button(
        rect,
        &ButtonProps {
            label: "",
            kind: ButtonKind::Ghost,
            ..ButtonProps::default()
        },
        visual,
    );
    let col = with_alpha(c(p.text), if enabled { 1.0 } else { 0.4 });
    let (cx, cy) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
    for dir in [-1.0, 1.0] {
        let (near, far) = (cy + dir * 4.0, cy + dir * 8.0);
        draw_line(cx - 4.0, near, cx, far, 2.0, col);
        draw_line(cx, far, cx + 4.0, near, 2.0, col);
    }
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.sidebar));
    }
    tooltip_deferred(switch_id().with("tip"), rect, "Switch player");
    res.clicked
}

/// Where the card's text starts, from the card's left edge: dot, glow and gap.
const CARD_TEXT_LEFT: f32 = CARD_PAD + space::S4 + DOT_GLOW + DOT + DOT_GLOW + space::S4 + 14.0;
/// The room right of the text: padding, chevron and gap.
const CARD_TEXT_RIGHT: f32 = CARD_PAD + CHEVRON + 14.0;
const CARD_MAX_LINES: usize = 2;

/// The width the card's name and detail may take.
fn card_text_w(layout: &ShellLayout) -> f32 {
    (item_w(layout) - CARD_TEXT_LEFT - CARD_TEXT_RIGHT).max(0.0)
}

/// The lines the card shows: the name in Small and the detail in Caption, each on one line when
/// it fits, else at most two. A detail made of parts breaks between its parts.
pub(super) fn device_lines(device: &DeviceStatus, text_w: f32) -> (Vec<String>, Vec<String>) {
    let name = wrap_lines(&device.name, TextStyle::Small, text_w, Some(CARD_MAX_LINES));
    let detail = if text_width(&device.detail, TextStyle::Caption) <= text_w {
        vec![device.detail.clone()]
    } else if let Some((a, b)) = device.detail.split_once(" \u{b7} ") {
        [a, b]
            .map(|part| ellipsize(part, TextStyle::Caption, text_w).into_owned())
            .to_vec()
    } else {
        wrap_lines(
            &device.detail,
            TextStyle::Caption,
            text_w,
            Some(CARD_MAX_LINES),
        )
    };
    (name, detail)
}

/// The height of the card's text lines.
fn card_text_h(name: &[String], detail: &[String]) -> f32 {
    name.len() as f32 * TextStyle::Small.spec().line_height
        + detail.len() as f32 * TextStyle::Caption.spec().line_height
}

/// The keyboard card, above Profile. It grows upward when its text needs more than `CARD_H`.
#[cfg(test)]
pub(super) fn device_rect(layout: &ShellLayout, device: &DeviceStatus) -> Rect {
    device_rect_above(layout, device, bottom_item_rect(layout, 1).y)
}

/// The keyboard card ending above `below`, the top of the profile block.
pub(super) fn device_rect_above(layout: &ShellLayout, device: &DeviceStatus, below: f32) -> Rect {
    let (w, h) = if layout.rail {
        (RAIL_ITEM_W, RAIL_ITEM_H)
    } else {
        let (name, detail) = device_lines(device, card_text_w(layout));
        (
            item_w(layout),
            CARD_H.max(card_text_h(&name, &detail) + 2.0 * CARD_PAD),
        )
    };
    Rect::new(item_x(layout), below - NAV_GAP - CARD_GAP_BELOW - h, w, h)
}

/// The wordmark must end `PAD_X` before the sidebar's edge. When it would not, the space
/// before the mark and the gap after it shrink (down to `S8`), then the style steps down.
/// Returns `(leading space, gap, style)`.
fn logo_metrics(layout: &ShellLayout) -> (f32, f32, TextStyle) {
    let room = layout.sidebar.w - 2.0 * PAD_X;
    let mut last = (space::S16, LOGO_GAP, TextStyle::H3);
    for style in [TextStyle::H2, TextStyle::H3] {
        let need = space::S16 + LOGO_MARK + LOGO_GAP + text_width("Sonicthesia", style);
        let deficit = (need - room).max(0.0);
        let from_gap = deficit.min(LOGO_GAP - space::S8);
        let from_lead = (deficit - from_gap).min(space::S16 - space::S8);
        last = (space::S16 - from_lead, LOGO_GAP - from_gap, style);
        if deficit - from_gap - from_lead <= 0.0 {
            break;
        }
    }
    last
}

/// The right edge of the wordmark (tests).
#[cfg(test)]
pub(super) fn logo_right(layout: &ShellLayout) -> f32 {
    let (lead, gap, style) = logo_metrics(layout);
    layout.sidebar.x + PAD_X + lead + LOGO_MARK + gap + text_width("Sonicthesia", style)
}

fn paint_logo(layout: &ShellLayout) {
    let p = theme();
    let (lead, gap, style) = logo_metrics(layout);
    let x = layout.sidebar.x
        + if layout.rail {
            (layout.sidebar.w - LOGO_MARK) / 2.0
        } else {
            PAD_X + lead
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
        let lh = style.spec().line_height;
        draw_styled(
            "Sonicthesia",
            x + LOGO_MARK + gap,
            y + (LOGO_MARK - lh) / 2.0,
            style,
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

fn device_card(layout: &ShellLayout, rect: Rect, device: &DeviceStatus, enabled: bool) -> bool {
    let p = theme();
    let id = WidgetId::new("shell").with("device");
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
        let text_x = rect.x + CARD_TEXT_LEFT;
        let (name, detail) = device_lines(device, card_text_w(layout));
        let (nh, dh) = (
            TextStyle::Small.spec().line_height,
            TextStyle::Caption.spec().line_height,
        );
        let mut top = cy - card_text_h(&name, &detail) / 2.0;
        for line in &name {
            draw_styled(line, text_x, top, TextStyle::Small, c(p.text));
            top += nh;
        }
        for line in &detail {
            draw_styled(line, text_x, top, TextStyle::Caption, c(p.text_muted));
            top += dh;
        }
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
///
/// With two `players` or more the Profile item shows who plays, with a switch button.
pub fn sidebar(
    layout: &ShellLayout,
    active: SidebarItem,
    device: &DeviceStatus,
    players: &Players,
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
    let playing = (players.list.len() > 1)
        .then(|| players.list.iter().find(|p| p.id == players.active))
        .flatten();
    let block_top = playing.map_or_else(
        || bottom_item_rect(layout, 1).y,
        |_| player_rects(layout).0.y,
    );
    let card = device_rect_above(layout, device, block_top);
    if device_card(layout, card, device, enabled) {
        clicked = Some(SidebarHit::DeviceCard);
    }
    match playing {
        None => clicked = item(SidebarItem::Profile).or(clicked),
        Some(player) => {
            let (rect, button) = player_rects(layout);
            let id = WidgetId::new("shell")
                .with("nav")
                .with(SidebarItem::Profile.label());
            let on = active == SidebarItem::Profile;
            if nav_item_avatar(id, rect, &player.name, on, enabled).clicked {
                clicked = Some(SidebarHit::Item(SidebarItem::Profile));
            }
            if switch_button(button, enabled) {
                clicked = Some(SidebarHit::SwitchPlayer);
            }
        }
    }
    clicked = item(SidebarItem::Settings).or(clicked);
    clicked
}
