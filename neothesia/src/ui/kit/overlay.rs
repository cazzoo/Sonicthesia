//! Overlays: the host that owns dialogs and menus, plus select and tooltip.
//!
//! A scene owns one [`Overlays`], opens overlays from its event handling, calls
//! [`Overlays::handle_escape`] before its own Escape handling, and calls
//! [`Overlays::draw`] last in its render. Overlay rects block the page from the next
//! frame on (see `interact`), so the page ignores pointer, Enter, Space, Tab and arrows
//! while one is open. Call [`tooltip`] after the page content so it paints on top.

use std::cell::RefCell;
use std::collections::HashMap;

use neothesia_core::design::studio::shadow::Shadow;
use neothesia_core::design::studio::{Rgba, TextStyle, motion, radius, size, space};

use super::anim::tween;
use super::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, paint_button, with_alpha,
};
use super::display::{KBD_H, kbd, kbd_width, popover_shadow};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{
    Layer, Visual, cancel_press, current_layer, interact, modal_rect, paint_focus_ring,
    pointer_over, prev_modal_layer, with_layer,
};
use crate::gfx::{
    KeyCode, draw_circle, draw_line, draw_rectangle, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_shadow, draw_styled, draw_wrapped, ellipsize, text_width,
    wrap_lines,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const DIALOG_W: f32 = 520.0;
const DIALOG_PAD: f32 = 32.0;
const ICON_TILE: f32 = 52.0;
/// Opening progress at which a dialog's content starts to draw.
const CONTENT_FROM: f32 = 0.6;
const DIALOG_SCALE_FROM: f32 = 0.98;
const BODY_MAX_LINES: usize = 6;
const TITLE_MAX_LINES: usize = 2;

pub const MENU_MIN_W: f32 = 260.0;
pub const MENU_MAX_W: f32 = 420.0;
const MENU_PAD: f32 = 8.0;
const MENU_ITEM_PAD: f32 = 12.0;
const MENU_GAP: f32 = 8.0;
const SEPARATOR_H: f32 = 9.0;
const DISABLED_ALPHA: f32 = 0.4;
/// Room kept at a menu row's right end for its checkmark.
const CHECK_W: f32 = 28.0;
const DOT_W: f32 = 20.0;

pub const TOOLTIP_MAX_W: f32 = 320.0;
const TOOLTIP_PAD_X: f32 = 12.0;
const TOOLTIP_PAD_Y: f32 = 8.0;
const TOOLTIP_GAP: f32 = 12.0;
const TOOLTIP_KEY_GAP: f32 = 8.0;
const TOOLTIP_DELAY: f64 = 0.5;
const TOOLTIP_STALE: f64 = 0.5;
const TOOLTIP_LINES: usize = 3;

fn canvas() -> Rect {
    let (w, h) = crate::gfx::virtual_size();
    Rect::new(0.0, 0.0, w, h)
}

// ---------------------------------------------------------------- specs

#[derive(Clone, Debug)]
pub struct DialogSpec {
    pub title: String,
    pub body: String,
    pub primary: String,
    pub secondary: Option<String>,
    pub danger: bool,
    pub icon: Option<Icon>,
}

/// A dialog that asks before something destructive: `danger` is forced on, and it always
/// has a Cancel button, which gets the focus.
pub type ConfirmSpec = DialogSpec;

#[derive(Clone, Debug)]
pub struct MenuItem {
    pub label: String,
    pub shortcut: Option<String>,
    pub danger: bool,
    pub separator_before: bool,
    pub enabled: bool,
    /// `Some` shows a checkmark when true (a chosen option, or a ticked one in a multi-choice menu).
    pub checked: Option<bool>,
    /// A coloured dot before the label.
    pub dot: Option<Rgba>,
}

impl MenuItem {
    pub fn new(label: &str) -> Self {
        MenuItem {
            label: label.to_string(),
            shortcut: None,
            danger: false,
            separator_before: false,
            enabled: true,
            checked: None,
            dot: None,
        }
    }

    /// Show a checkmark when `on`.
    pub fn checked(mut self, on: bool) -> Self {
        self.checked = Some(on);
        self
    }

    pub fn dot(mut self, color: Rgba) -> Self {
        self.dot = Some(color);
        self
    }

    pub fn shortcut(mut self, shortcut: &str) -> Self {
        self.shortcut = Some(shortcut.to_string());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn separator(mut self) -> Self {
        self.separator_before = true;
        self
    }

    pub fn disabled(mut self) -> Self {
        self.enabled = false;
        self
    }
}

#[derive(Clone, Debug)]
pub struct MenuSpec {
    pub anchor: Rect,
    pub items: Vec<MenuItem>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum OverlayResult {
    DialogPrimary,
    DialogSecondary,
    DialogDismissed,
    MenuChose(usize),
    MenuDismissed,
}

// ---------------------------------------------------------------- dialog geometry and paint

struct DialogText {
    title: Vec<String>,
    body: Vec<String>,
    height: f32,
}

fn dialog_text(spec: &DialogSpec) -> DialogText {
    let inner_w = DIALOG_W - 2.0 * DIALOG_PAD;
    let title = wrap_lines(&spec.title, TextStyle::H2, inner_w, Some(TITLE_MAX_LINES));
    let body = wrap_lines(&spec.body, TextStyle::Body, inner_w, Some(BODY_MAX_LINES));
    let mut h = 2.0 * DIALOG_PAD + size::CONTROL;
    if spec.icon.is_some() {
        h += ICON_TILE + space::S16;
    }
    h += title.len() as f32 * TextStyle::H2.spec().line_height + space::S16;
    if !body.is_empty() {
        h += body.len() as f32 * TextStyle::Body.spec().line_height + space::S16;
    }
    h += space::S8;
    DialogText {
        title,
        body,
        height: h,
    }
}

/// The dialog panel, centred in `canvas`.
pub fn dialog_rect(canvas: Rect, spec: &DialogSpec) -> Rect {
    canvas.centered(DIALOG_W, dialog_text(spec).height)
}

fn dialog_kinds(spec: &DialogSpec) -> (ButtonKind, ButtonKind) {
    let primary = if spec.danger {
        ButtonKind::Danger
    } else {
        ButtonKind::Primary
    };
    (primary, ButtonKind::Secondary)
}

fn dialog_button_props<'a>(label: &'a str, kind: ButtonKind) -> ButtonProps<'a> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Medium,
        ..ButtonProps::default()
    }
}

/// Button rects of a dialog: the primary one is rightmost, the secondary to its left.
pub fn dialog_buttons(panel: Rect, spec: &DialogSpec) -> (Rect, Option<Rect>) {
    let (pk, sk) = dialog_kinds(spec);
    let y = panel.bottom() - DIALOG_PAD - size::CONTROL;
    let inner_w = panel.w - 2.0 * DIALOG_PAD;
    let pw = button_width(&dialog_button_props(&spec.primary, pk)).min(inner_w);
    let prim = Rect::new(panel.right() - DIALOG_PAD - pw, y, pw, size::CONTROL);
    let sec = spec.secondary.as_ref().map(|label| {
        let sw =
            button_width(&dialog_button_props(label, sk)).min((inner_w - pw - space::S12).max(0.0));
        Rect::new(prim.x - space::S12 - sw, y, sw, size::CONTROL)
    });
    (prim, sec)
}

/// The dialog panel (shadow, fill and hairline) filling `shell`, at opacity `t`.
fn paint_panel(shell: Rect, t: f32) {
    let p = theme();
    draw_shadow(shell.x, shell.y, shell.w, shell.h, radius::HERO, {
        let s = popover_shadow();
        Shadow {
            alpha: s.alpha * t,
            ..s
        }
    });
    draw_rounded_rectangle(
        shell.x,
        shell.y,
        shell.w,
        shell.h,
        radius::HERO,
        with_alpha(c(p.surface_raised), t),
    );
    draw_rounded_rectangle_lines(
        shell.x,
        shell.y,
        shell.w,
        shell.h,
        radius::HERO,
        1.0,
        with_alpha(c(p.border), t),
    );
}

/// The panel `open_dialog` draws around its content, at full opacity.
pub fn paint_dialog_panel(rect: Rect) {
    paint_panel(rect, 1.0);
}

/// The scrim over the whole canvas at opacity `t`.
fn paint_scrim_at(t: f32) {
    let area = canvas();
    draw_rectangle(
        area.x,
        area.y,
        area.w,
        area.h,
        with_alpha(c(theme().scrim), t),
    );
}

/// The `scrim` over the whole canvas, behind a modal.
pub fn paint_scrim() {
    paint_scrim_at(1.0);
}

/// The panel, icon and text of a dialog at opening progress `t` (0..=1); the buttons are
/// painted separately.
fn paint_dialog_body(panel: Rect, spec: &DialogSpec, t: f32, content: bool) {
    let p = theme();
    let k = DIALOG_SCALE_FROM + (1.0 - DIALOG_SCALE_FROM) * t;
    paint_panel(panel.centered(panel.w * k, panel.h * k), t);

    if !content {
        return;
    }
    let text = dialog_text(spec);
    let x = panel.x + DIALOG_PAD;
    let mut y = panel.y + DIALOG_PAD;
    if let Some(icon) = spec.icon {
        let tone = if spec.danger { p.danger } else { p.accent };
        draw_rounded_rectangle(
            x,
            y,
            ICON_TILE,
            ICON_TILE,
            radius::CONTROL,
            with_alpha(c(tone), 0.14 * t),
        );
        draw_icon(
            icon,
            x + ICON_TILE / 2.0,
            y + ICON_TILE / 2.0,
            26.0,
            with_alpha(c(tone), t),
        );
        y += ICON_TILE + space::S16;
    }
    let lh = TextStyle::H2.spec().line_height;
    for line in &text.title {
        draw_styled(line, x, y, TextStyle::H2, with_alpha(c(p.text), t));
        y += lh;
    }
    y += space::S16;
    let blh = TextStyle::Body.spec().line_height;
    for line in &text.body {
        draw_styled(line, x, y, TextStyle::Body, with_alpha(c(p.text_muted), t));
        y += blh;
    }
}

/// A complete dialog in the given button states, for the gallery.
pub fn paint_dialog(panel: Rect, spec: &DialogSpec, primary: Visual, secondary: Visual) {
    paint_dialog_body(panel, spec, 1.0, true);
    let (pk, sk) = dialog_kinds(spec);
    let (pr, sr) = dialog_buttons(panel, spec);
    paint_button(pr, &dialog_button_props(&spec.primary, pk), primary);
    if let (Some(r), Some(label)) = (sr, spec.secondary.as_deref()) {
        paint_button(r, &dialog_button_props(label, sk), secondary);
    }
}

// ---------------------------------------------------------------- menu geometry and paint

/// Label (ellipsized to fit a row of width `row_w`) and shortcut text of a menu item.
pub(crate) fn menu_label_text(item: &MenuItem, row_w: f32) -> (String, Option<String>) {
    let mut avail =
        row_w - 2.0 * MENU_ITEM_PAD - if item.checked.is_some() { CHECK_W } else { 0.0 };
    let shortcut = item.shortcut.as_ref().map(|s| {
        let s = ellipsize(s, TextStyle::Caption, (avail / 3.0).max(0.0)).into_owned();
        avail -= text_width(&s, TextStyle::Caption) + space::S16;
        s
    });
    let label = ellipsize(&item.label, TextStyle::Small, avail.max(0.0)).into_owned();
    (label, shortcut)
}

fn menu_content_width(items: &[MenuItem]) -> f32 {
    let widest = items
        .iter()
        .map(|i| {
            let sc = i
                .shortcut
                .as_ref()
                .map_or(0.0, |s| text_width(s, TextStyle::Caption) + space::S16);
            text_width(&i.label, TextStyle::Small)
                + sc
                + if i.checked.is_some() { CHECK_W } else { 0.0 }
                + if i.dot.is_some() { DOT_W } else { 0.0 }
        })
        .fold(0.0, f32::max);
    widest + 2.0 * MENU_ITEM_PAD + 2.0 * MENU_PAD
}

pub fn menu_height(items: &[MenuItem]) -> f32 {
    let seps = items.iter().filter(|i| i.separator_before).count();
    2.0 * MENU_PAD + items.len() as f32 * size::HIT_MIN + seps as f32 * SEPARATOR_H
}

/// Below `anchor`, or above it when it does not fit, clamped to the canvas. `min_width`
/// is the narrowest allowed (a select's menu is as wide as its field).
pub fn menu_rect(anchor: Rect, items: &[MenuItem], min_width: f32) -> Rect {
    let (vw, vh) = crate::gfx::virtual_size();
    let w = menu_content_width(items)
        .max(min_width)
        .min(MENU_MAX_W.max(min_width))
        .min(vw);
    let h = menu_height(items).min(vh);
    let below = anchor.bottom() + MENU_GAP;
    let y = if below + h <= vh {
        below
    } else {
        anchor.y - MENU_GAP - h
    };
    let x = anchor.x.clamp(0.0, vw - w);
    Rect::new(x, y.clamp(0.0, vh - h), w, h)
}

/// One 44 px row per item inside the menu padding.
pub fn menu_item_rects(menu: Rect, items: &[MenuItem]) -> Vec<Rect> {
    let mut y = menu.y + MENU_PAD;
    items
        .iter()
        .map(|i| {
            if i.separator_before {
                y += SEPARATOR_H;
            }
            let r = Rect::new(menu.x + MENU_PAD, y, menu.w - 2.0 * MENU_PAD, size::HIT_MIN);
            y += size::HIT_MIN;
            r
        })
        .collect()
}

/// An open menu with `active` highlighted.
pub fn paint_menu(rect: Rect, items: &[MenuItem], active: Option<usize>) {
    let p = theme();
    draw_shadow(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        popover_shadow(),
    );
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        c(p.surface_hover),
    );
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        1.0,
        c(p.border),
    );
    for (i, (item, row)) in items.iter().zip(menu_item_rects(rect, items)).enumerate() {
        let a = if item.enabled { 1.0 } else { DISABLED_ALPHA };
        if item.separator_before {
            let y = row.y - SEPARATOR_H / 2.0;
            draw_line(row.x, y, row.right(), y, 1.0, c(p.border));
        }
        if active == Some(i) && item.enabled {
            draw_rounded_rectangle(row.x, row.y, row.w, row.h, radius::CHIP, c(p.accent_soft));
        }
        let fg = if item.danger { p.danger } else { p.text };
        let (label, shortcut) = menu_label_text(item, row.w);
        let ty = row.y + (row.h - TextStyle::Small.spec().line_height) / 2.0;
        let mut label_x = row.x + MENU_ITEM_PAD;
        if let Some(dot) = item.dot {
            draw_circle(
                label_x + 4.5,
                row.y + row.h / 2.0,
                4.5,
                with_alpha(c(dot), a),
            );
            label_x += DOT_W;
        }
        draw_styled(&label, label_x, ty, TextStyle::Small, with_alpha(c(fg), a));
        if item.checked == Some(true) {
            draw_icon(
                Icon::Check,
                row.right() - MENU_ITEM_PAD - 10.0,
                row.y + row.h / 2.0,
                20.0,
                c(p.accent_text),
            );
        }
        if let Some(s) = shortcut {
            let sw = text_width(&s, TextStyle::Caption);
            let sy = row.y + (row.h - TextStyle::Caption.spec().line_height) / 2.0;
            draw_styled(
                &s,
                row.right()
                    - MENU_ITEM_PAD
                    - sw
                    - if item.checked.is_some() { CHECK_W } else { 0.0 },
                sy,
                TextStyle::Caption,
                with_alpha(c(p.text_muted), a),
            );
        }
    }
}

// ---------------------------------------------------------------- the host

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum DialogButton {
    Primary,
    Secondary,
}

enum Kind {
    Dialog(DialogSpec),
    Menu {
        spec: MenuSpec,
        min_width: f32,
        active: usize,
        last_ptr: (f32, f32),
    },
}

struct Open {
    serial: u64,
    kind: Kind,
    /// The widget focused when this opened; focus returns to it on close.
    restore: Option<WidgetId>,
    /// The select that opened this menu, if any.
    owner: Option<WidgetId>,
    /// No draw has happened yet: the click that opened it must not also dismiss it.
    fresh: bool,
}

impl Open {
    fn base(&self) -> WidgetId {
        WidgetId::new("kit.overlay").with(self.serial)
    }

    fn button_id(&self, which: DialogButton) -> WidgetId {
        self.base().with(match which {
            DialogButton::Primary => "primary",
            DialogButton::Secondary => "secondary",
        })
    }

    fn item_id(&self, i: usize) -> WidgetId {
        self.base().with("item").with(i)
    }

    /// Opening progress 0..=1 over `PANEL_MS`.
    fn progress(&self) -> f32 {
        let id = self.base().with("open");
        if self.fresh {
            tween(id, 0.0, motion::PANEL_MS);
        }
        tween(id, 1.0, motion::PANEL_MS)
    }
}

/// The overlays of one scene: a stack, drawn bottom to top; only the top one takes input.
#[derive(Default)]
pub struct Overlays {
    stack: Vec<Open>,
    next_serial: u64,
    /// A result from `handle_escape`, reported by the next `draw`.
    pending: Option<OverlayResult>,
    /// A select's chosen index, waiting for that select to pick it up.
    chosen: Option<(WidgetId, usize)>,
}

fn first_enabled(items: &[MenuItem]) -> usize {
    items.iter().position(|i| i.enabled).unwrap_or(0)
}

impl Overlays {
    fn push(&mut self, kind: Kind, owner: Option<WidgetId>) -> WidgetId {
        self.next_serial += 1;
        let open = Open {
            serial: self.next_serial,
            kind,
            restore: focus::focused(),
            owner,
            fresh: true,
        };
        let first = match &open.kind {
            Kind::Dialog(spec) => {
                if spec.danger && spec.secondary.is_some() {
                    open.button_id(DialogButton::Secondary)
                } else {
                    open.button_id(DialogButton::Primary)
                }
            }
            Kind::Menu { active, .. } => open.item_id(*active),
        };
        focus::focus(first);
        self.stack.push(open);
        first
    }

    pub fn open_dialog(&mut self, mut spec: DialogSpec) {
        if spec.danger {
            spec.secondary.get_or_insert_with(|| "Cancel".to_string());
        }
        self.push(Kind::Dialog(spec), None);
    }

    /// A destructive-action dialog: danger, a Cancel button, focus on Cancel.
    pub fn open_confirm(&mut self, mut spec: ConfirmSpec) {
        spec.danger = true;
        spec.secondary.get_or_insert_with(|| "Cancel".to_string());
        self.push(Kind::Dialog(spec), None);
    }

    pub fn open_menu(&mut self, spec: MenuSpec) {
        self.open_menu_for(None, spec, MENU_MIN_W);
    }

    /// Open a menu that belongs to the widget `owner` (a button drawn by the scene), with item
    /// `active` highlighted. The choice comes back from [`Overlays::take_chosen`].
    pub fn open_owned_menu(&mut self, owner: WidgetId, spec: MenuSpec, active: usize) {
        let active = active.min(spec.items.len().saturating_sub(1));
        self.open_menu_for(Some(owner), spec, MENU_MIN_W);
        if let Some(open) = self.stack.last_mut()
            && let Kind::Menu { active: at, .. } = &mut open.kind
        {
            *at = active;
            focus::focus(open.item_id(active));
        }
    }

    /// Whether `owner`'s menu is open.
    pub fn is_open_for(&self, owner: WidgetId) -> bool {
        self.stack.iter().any(|o| o.owner == Some(owner))
    }

    /// The item chosen in `owner`'s menu, once.
    pub fn take_chosen(&mut self, owner: WidgetId) -> Option<usize> {
        match self.chosen {
            Some((id, k)) if id == owner => {
                self.chosen = None;
                Some(k)
            }
            _ => None,
        }
    }

    fn open_menu_for(&mut self, owner: Option<WidgetId>, spec: MenuSpec, min_width: f32) {
        let active = first_enabled(&spec.items);
        self.push(
            Kind::Menu {
                spec,
                min_width,
                active,
                last_ptr: input::pointer().pos,
            },
            owner,
        );
    }

    pub fn is_open(&self) -> bool {
        !self.stack.is_empty()
    }

    #[cfg(test)]
    fn depth(&self) -> usize {
        self.stack.len()
    }

    /// Close the top overlay on Escape and say so; false when nothing is open, so the scene
    /// goes Back. The closed overlay's dismissal is reported by the next `draw`.
    pub fn handle_escape(&mut self) -> bool {
        if self.stack.is_empty() || !focus::consume(KeyCode::Escape) {
            return false;
        }
        if let Some(open) = self.stack.pop() {
            self.pending = match (&open.kind, open.owner) {
                (Kind::Dialog(_), _) => Some(OverlayResult::DialogDismissed),
                (Kind::Menu { .. }, None) => Some(OverlayResult::MenuDismissed),
                (Kind::Menu { .. }, Some(_)) => None,
            };
            if let Some(id) = open.restore {
                focus::focus(id);
            }
        }
        true
    }

    /// Draw every open overlay; the top one takes input. Returns what the user chose.
    pub fn draw(&mut self) -> Option<OverlayResult> {
        let mut result = self.pending.take();
        let mut stack = std::mem::take(&mut self.stack);
        let n = stack.len();
        let mut closed = false;
        with_layer(Layer::Overlay, || {
            for (i, open) in stack.iter_mut().enumerate() {
                let top = i + 1 == n;
                let r = match &open.kind {
                    Kind::Dialog(_) => draw_dialog(open, top),
                    Kind::Menu { .. } => draw_menu(open, top),
                };
                open.fresh = false;
                if let Some(r) = r {
                    closed = true;
                    match (&open.owner, r) {
                        (Some(owner), OverlayResult::MenuChose(k)) => {
                            self.chosen = Some((*owner, k))
                        }
                        (Some(_), _) => {}
                        (None, r) => result = Some(r),
                    }
                }
            }
        });
        if closed && let Some(id) = stack.pop().and_then(|open| open.restore) {
            focus::focus(id);
        }
        self.stack = stack;
        result
    }

    #[cfg(test)]
    pub(crate) fn top_button_id(&self, which: DialogButton) -> WidgetId {
        self.stack.last().unwrap().button_id(which)
    }

    #[cfg(test)]
    fn top_menu_rect(&self) -> Option<Rect> {
        match &self.stack.last()?.kind {
            Kind::Menu {
                spec, min_width, ..
            } => Some(menu_rect(spec.anchor, &spec.items, *min_width)),
            Kind::Dialog(_) => None,
        }
    }
}

fn draw_dialog(open: &mut Open, top: bool) -> Option<OverlayResult> {
    let Kind::Dialog(spec) = &open.kind else {
        return None;
    };
    let t = open.progress();
    let area = canvas();
    paint_scrim_at(t);
    modal_rect(area);
    let panel = dialog_rect(area, spec);
    let (pk, sk) = dialog_kinds(spec);
    let (pr, sr) = dialog_buttons(panel, spec);
    if !top {
        paint_dialog(panel, spec, Visual::default(), Visual::default());
        return None;
    }
    paint_dialog_body(panel, spec, t, t >= CONTENT_FROM);
    let mut result = None;
    if t < CONTENT_FROM {
        // The shell fades in first; content (and its buttons) appear once it is mostly there.
        // The buttons still take part in focus and keyboard, so Enter and Tab behave the same.
        // The pointer is ignored: a press or click on a button nobody can see yet (a fast
        // double-click on the page's "Delete") must not confirm the dialog.
        let ptr = input::pointer();
        let mut result = None;
        if interact(open.button_id(DialogButton::Primary), pr, true, true).clicked && !ptr.released
        {
            result = Some(OverlayResult::DialogPrimary);
        }
        if let Some(r) = sr
            && interact(open.button_id(DialogButton::Secondary), r, true, true).clicked
            && !ptr.released
        {
            result = Some(OverlayResult::DialogSecondary);
        }
        if ptr.pressed {
            // Its release must not click either, once the buttons have appeared.
            cancel_press();
        }
        return result;
    }
    if button(
        open.button_id(DialogButton::Primary),
        pr,
        &dialog_button_props(&spec.primary, pk),
    )
    .clicked
    {
        result = Some(OverlayResult::DialogPrimary);
    }
    if let (Some(r), Some(label)) = (sr, spec.secondary.as_deref())
        && button(
            open.button_id(DialogButton::Secondary),
            r,
            &dialog_button_props(label, sk),
        )
        .clicked
    {
        result = Some(OverlayResult::DialogSecondary);
    }
    let ptr = input::pointer();
    if result.is_none()
        && !open.fresh
        && ptr.pressed
        && !panel.contains(ptr.pos.0, ptr.pos.1)
        && !spec.danger
    {
        result = Some(OverlayResult::DialogDismissed);
    }
    result
}

fn draw_menu(open: &mut Open, top: bool) -> Option<OverlayResult> {
    let fresh = open.fresh;
    let ids: Vec<WidgetId> = match &open.kind {
        Kind::Menu { spec, .. } => (0..spec.items.len()).map(|i| open.item_id(i)).collect(),
        Kind::Dialog(_) => return None,
    };
    let Kind::Menu {
        spec,
        min_width,
        active,
        last_ptr,
    } = &mut open.kind
    else {
        return None;
    };
    // The full-canvas block keeps the page from seeing the click that dismisses the menu.
    // It has no visible scrim.
    modal_rect(canvas());
    let rect = menu_rect(spec.anchor, &spec.items, *min_width);
    let rows = menu_item_rects(rect, &spec.items);
    let n = spec.items.len();
    let ptr = input::pointer();
    let mut result = None;

    if top {
        // Up and Down walk the enabled items, wrapping.
        for (key, step) in [(KeyCode::Down, 1isize), (KeyCode::Up, -1)] {
            if focus::consume(key) && n > 0 {
                let mut k = *active;
                for _ in 0..n {
                    k = (k as isize + step).rem_euclid(n as isize) as usize;
                    if spec.items[k].enabled {
                        *active = k;
                        break;
                    }
                }
                focus::focus(ids[*active]);
            }
        }
        // Tab moved focus within the menu: follow it.
        if focus::keyboard_mode()
            && let Some(k) = ids.iter().position(|id| focus::is_focused(*id))
        {
            *active = k;
        }
        let moved = ptr.pos != *last_ptr;
        *last_ptr = ptr.pos;
        for (i, (row, id)) in rows.iter().zip(&ids).enumerate() {
            let enabled = spec.items[i].enabled;
            let res = interact(*id, *row, enabled, true);
            if res.hovered && moved && enabled {
                *active = i;
                focus::focus(*id);
            }
            if res.clicked {
                result = Some(OverlayResult::MenuChose(i));
            }
        }
        if result.is_none() && !fresh && ptr.pressed && !rect.contains(ptr.pos.0, ptr.pos.1) {
            result = Some(OverlayResult::MenuDismissed);
        }
    }
    paint_menu(rect, &spec.items, Some(*active));
    result
}

// ---------------------------------------------------------------- select

/// A closed select field in a given state; `open` highlights its border.
pub fn paint_select(rect: Rect, visual: Visual, label: &str, open: bool) {
    let p = theme();
    let a = if visual.disabled { DISABLED_ALPHA } else { 1.0 };
    let bg = super::button::lerp(c(p.surface_raised), c(p.surface_hover), visual.hover);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(bg, a),
    );
    let border = if open { c(p.accent) } else { c(p.border) };
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        1.0,
        with_alpha(border, a),
    );
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    let pad = 20.0;
    let icon_w = 20.0;
    let text = ellipsize(
        label,
        TextStyle::Body,
        (rect.w - 2.0 * pad - icon_w - space::S12).max(0.0),
    );
    let ty = rect.y + (rect.h - TextStyle::Body.spec().line_height) / 2.0;
    draw_styled(
        &text,
        rect.x + pad,
        ty,
        TextStyle::Body,
        with_alpha(c(p.text), a),
    );
    draw_icon(
        Icon::ChevronDown,
        rect.right() - pad - icon_w / 2.0,
        rect.y + rect.h / 2.0,
        icon_w,
        with_alpha(c(p.text_muted), a),
    );
}

/// A select field. Clicking it opens a menu of `options` below (or above) it; the chosen
/// index is returned once, on the frame after the menu closes. `overlays` is the scene's
/// host, drawn last in the scene's render.
pub fn select(
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    selected: usize,
    overlays: &mut Overlays,
    enabled: bool,
) -> Option<usize> {
    let res = interact(id, rect, enabled, true);
    let open = overlays.is_open_for(id);
    let label = options.get(selected).copied().unwrap_or("");
    paint_select(rect, res.visual, label, open);
    if res.clicked && !open {
        let items = options.iter().map(|o| MenuItem::new(o)).collect();
        overlays.open_menu_for(
            Some(id),
            MenuSpec {
                anchor: rect,
                items,
            },
            rect.w,
        );
        // Start on the current choice.
        if let Some(Open {
            kind: Kind::Menu { active, .. },
            ..
        }) = overlays.stack.last_mut()
        {
            *active = selected.min(options.len().saturating_sub(1));
        }
        if let Some(last) = overlays.stack.last() {
            focus::focus(last.item_id(selected.min(options.len().saturating_sub(1))));
        }
    }
    overlays.take_chosen(id)
}

// ---------------------------------------------------------------- filter select

/// What a [`filter_select`] reports.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FilterPick {
    /// Single choice: option `k` was chosen.
    Pick(usize),
    /// Multi choice: option `k` was ticked or unticked (the menu stays open).
    Toggle(usize),
    /// The trailing x was pressed: back to "Any".
    Clear,
}

const FILTER_PAD: f32 = 16.0;
const FILTER_PAD_COMPACT: f32 = 12.0;

/// How a filter select is drawn.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum FilterLook {
    #[default]
    Full,
    /// Tighter side padding, for a crowded bar.
    Compact,
    /// A square button holding only this icon.
    Icon(Icon),
}

impl FilterLook {
    fn pad(self) -> f32 {
        if self == Self::Compact {
            FILTER_PAD_COMPACT
        } else {
            FILTER_PAD
        }
    }
}
const FILTER_ICON: f32 = 18.0;

/// The width of a filter select whose value text is the widest of `values`.
pub fn filter_select_width(name: &str, values: &[&str], look: FilterLook) -> f32 {
    let widest = values
        .iter()
        .map(|v| text_width(v, TextStyle::Small))
        .fold(0.0, f32::max);
    let value = if widest > 0.0 {
        space::S8 + widest
    } else {
        0.0
    };
    2.0 * look.pad() + text_width(name, TextStyle::Small) + value + space::S8 + FILTER_ICON
}

fn filter_clear_rect(rect: Rect) -> Rect {
    let w = size::HIT_MIN.min(rect.w);
    Rect::new(
        rect.right() - w,
        rect.y + (rect.h - size::HIT_MIN) / 2.0,
        w,
        size::HIT_MIN,
    )
}

/// A closed filter select: a muted `name`, then the `value`; accent-styled with a trailing x
/// when `active`, otherwise with a chevron.
pub fn paint_filter_select(
    rect: Rect,
    visual: Visual,
    name: &str,
    value: &str,
    open: bool,
    active: bool,
    look: FilterLook,
) {
    let p = theme();
    let a = if visual.disabled { DISABLED_ALPHA } else { 1.0 };
    let base = if active {
        c(p.accent_soft)
    } else {
        c(p.surface_raised)
    };
    let bg = super::button::lerp(
        base,
        c(p.surface_hover),
        visual.hover * if active { 0.4 } else { 1.0 },
    );
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(bg, a),
    );
    let border = if active || open {
        c(p.accent_text)
    } else {
        c(p.border)
    };
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        1.0,
        with_alpha(border, a),
    );
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    if let FilterLook::Icon(icon) = look {
        draw_icon(
            icon,
            rect.x + rect.w / 2.0,
            rect.y + rect.h / 2.0,
            22.0,
            with_alpha(c(p.text_muted), a),
        );
        return;
    }
    let ty = rect.y + (rect.h - TextStyle::Small.spec().line_height) / 2.0;
    let pad = look.pad();
    let name_w = text_width(name, TextStyle::Small);
    draw_styled(
        name,
        rect.x + pad,
        ty,
        TextStyle::Small,
        with_alpha(c(p.text_muted), a),
    );
    if !value.is_empty() {
        let avail = (rect.w - 2.0 * pad - name_w - 2.0 * space::S8 - FILTER_ICON).max(0.0);
        let text = ellipsize(value, TextStyle::Small, avail);
        draw_styled(
            &text,
            rect.x + pad + name_w + space::S8,
            ty,
            TextStyle::Small,
            with_alpha(c(p.text), a),
        );
    }
    let icon = if active {
        Icon::Close
    } else {
        Icon::ChevronDown
    };
    draw_icon(
        icon,
        rect.right() - pad - FILTER_ICON / 2.0,
        rect.y + rect.h / 2.0,
        FILTER_ICON,
        with_alpha(c(p.text_muted), a),
    );
}

/// A filter select, for the Library's filter bar. `marked[k]` shows option `k`'s checkmark
/// (the chosen one, or the ticked ones when `multi`). A multi-choice menu stays open while
/// options are toggled. The trailing x of an `active` filter clears it; so does Delete while
/// the select has focus.
#[allow(clippy::too_many_arguments)]
pub fn filter_select(
    id: WidgetId,
    rect: Rect,
    name: &str,
    value: &str,
    active: bool,
    options: &[&str],
    marked: &[bool],
    multi: bool,
    look: FilterLook,
    overlays: &mut Overlays,
    enabled: bool,
) -> Option<FilterPick> {
    let res = interact(id, rect, enabled, true);
    let clear = active
        && enabled
        && interact(id.with("clear"), filter_clear_rect(rect), true, false).clicked;
    let open = overlays.is_open_for(id);
    paint_filter_select(rect, res.visual, name, value, open, active, look);
    if clear || (active && res.focused && !open && focus::consume(KeyCode::Delete)) {
        return Some(FilterPick::Clear);
    }
    if res.clicked && !open {
        let first = marked.iter().position(|m| *m).unwrap_or(0);
        open_filter_menu(overlays, id, rect, options, marked, first);
    }
    match overlays.chosen {
        Some((owner, k)) if owner == id => {
            overlays.chosen = None;
            if multi {
                let mut next = marked.to_vec();
                if let Some(m) = next.get_mut(k) {
                    *m = !*m;
                }
                open_filter_menu(overlays, id, rect, options, &next, k);
                Some(FilterPick::Toggle(k))
            } else {
                Some(FilterPick::Pick(k))
            }
        }
        _ => None,
    }
}

fn open_filter_menu(
    overlays: &mut Overlays,
    id: WidgetId,
    rect: Rect,
    options: &[&str],
    marked: &[bool],
    active: usize,
) {
    let items = options
        .iter()
        .enumerate()
        .map(|(i, o)| MenuItem::new(o).checked(marked.get(i).copied().unwrap_or(false)))
        .collect();
    overlays.open_menu_for(
        Some(id),
        MenuSpec {
            anchor: rect,
            items,
        },
        rect.w,
    );
    let active = active.min(options.len().saturating_sub(1));
    if let Some(Open {
        kind: Kind::Menu { active: a, .. },
        ..
    }) = overlays.stack.last_mut()
    {
        *a = active;
    }
    if let Some(last) = overlays.stack.last() {
        focus::focus(last.item_id(active));
    }
}

// ---------------------------------------------------------------- tooltip

struct Hover {
    since: f64,
    last: f64,
}

thread_local! {
    static DEFERRED: RefCell<Vec<(Rect, String)>> = const { RefCell::new(Vec::new()) };
    static HOVERS: RefCell<HashMap<WidgetId, Hover>> = RefCell::new(HashMap::new());
}

pub(super) fn reset() {
    HOVERS.with_borrow_mut(|h| h.clear());
    DEFERRED.with_borrow_mut(|d| d.clear());
}

/// Where a tooltip for `anchor` goes: above it, or below when there is no room, clamped to
/// the canvas, at most 320 px wide and 3 lines.
pub fn tooltip_rect(anchor: Rect, text: &str) -> Rect {
    tooltip_rect_keyed(anchor, text, None)
}

/// Room a key cap takes at the right end of a tooltip: the gap and the cap.
fn tooltip_key_w(key: Option<&str>) -> f32 {
    key.map_or(0.0, |k| TOOLTIP_KEY_GAP + kbd_width(k))
}

/// [`tooltip_rect`] with room for a `key` cap after the text.
pub fn tooltip_rect_keyed(anchor: Rect, text: &str, key: Option<&str>) -> Rect {
    tooltip_rect_side(anchor, text, key, false)
}

/// [`tooltip_rect_keyed`] that prefers the side below the anchor, and goes above when there is
/// no room below.
pub fn tooltip_rect_below(anchor: Rect, text: &str, key: Option<&str>) -> Rect {
    tooltip_rect_side(anchor, text, key, true)
}

fn tooltip_rect_side(anchor: Rect, text: &str, key: Option<&str>, prefer_below: bool) -> Rect {
    let key_w = tooltip_key_w(key);
    let lines = wrap_lines(
        text,
        TextStyle::Caption,
        TOOLTIP_MAX_W - 2.0 * TOOLTIP_PAD_X - key_w,
        Some(TOOLTIP_LINES),
    );
    let widest = lines
        .iter()
        .map(|l| text_width(l, TextStyle::Caption))
        .fold(0.0, f32::max);
    let w = (widest + key_w + 2.0 * TOOLTIP_PAD_X).min(TOOLTIP_MAX_W);
    let h = lines.len() as f32 * TextStyle::Caption.spec().line_height + 2.0 * TOOLTIP_PAD_Y;
    let above = anchor.y - TOOLTIP_GAP - h;
    let below = anchor.bottom() + TOOLTIP_GAP;
    let (vw, vh) = crate::gfx::virtual_size();
    let y = if prefer_below {
        if below + h <= vh { below } else { above }
    } else if above >= 0.0 {
        above
    } else {
        below
    };
    let x = (anchor.x + (anchor.w - w) / 2.0).clamp(0.0, vw - w);
    Rect::new(x, y.clamp(0.0, vh - h), w, h)
}

/// A tooltip bubble at `rect` (from [`tooltip_rect_keyed`]): `text` colour with `bg` text,
/// and the `key` cap at the right when there is one.
pub fn paint_tooltip_at(rect: Rect, text: &str, key: Option<&str>) {
    let p = theme();
    let key_w = tooltip_key_w(key);
    draw_shadow(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CHIP,
        popover_shadow(),
    );
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CHIP, c(p.text));
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CHIP,
        1.0,
        c(p.border),
    );
    draw_wrapped(
        text,
        rect.x + TOOLTIP_PAD_X,
        rect.y + TOOLTIP_PAD_Y,
        rect.w - 2.0 * TOOLTIP_PAD_X - key_w,
        TextStyle::Caption,
        c(p.bg),
        Some(TOOLTIP_LINES),
    );
    if let Some(k) = key {
        kbd(
            (
                rect.right() - TOOLTIP_PAD_X - kbd_width(k),
                rect.y + (rect.h - KBD_H) / 2.0,
            ),
            k,
        );
    }
}

/// A tooltip drawn at once for `anchor`, with an optional `key` cap: above the anchor, or
/// below when there is no room, kept on the canvas. What [`tooltip`] draws when it is due.
pub fn paint_tooltip(anchor: Rect, text: &str, key: Option<&str>) {
    paint_tooltip_at(tooltip_rect_keyed(anchor, text, key), text, key);
}

/// [`paint_tooltip`] below the anchor (above when there is no room below): the play HUD's
/// controls sit at the top of the canvas and their tips hang under them.
pub fn paint_tooltip_below(anchor: Rect, text: &str, key: Option<&str>) {
    paint_tooltip_at(tooltip_rect_below(anchor, text, key), text, key);
}

/// Show `text` for the widget `id` drawn at `anchor`: after 500 ms of hover, or at once
/// while `id` has keyboard focus. Call it every frame, after the page content. Returns
/// whether the tooltip was drawn.
pub fn tooltip(id: WidgetId, anchor: Rect, text: &str) -> bool {
    let shown = tooltip_due(id, anchor);
    if shown {
        paint_tooltip(anchor, text, None);
    }
    shown
}

/// [`tooltip`] with the bubble below the anchor (above when there is no room below).
pub fn tooltip_below(id: WidgetId, anchor: Rect, text: &str) -> bool {
    let shown = tooltip_due(id, anchor);
    if shown {
        paint_tooltip_below(anchor, text, None);
    }
    shown
}

/// Like [`tooltip`], but the bubble is painted at the end of the frame (`draw_deferred`),
/// above everything drawn after this call. Use it from widgets that draw inside lists.
pub fn tooltip_deferred(id: WidgetId, anchor: Rect, text: &str) -> bool {
    let shown = tooltip_due(id, anchor);
    if shown {
        DEFERRED.with_borrow_mut(|d| d.push((anchor, text.to_string())));
    }
    shown
}

/// Paint and clear the tooltips queued by [`tooltip_deferred`] this frame.
pub(super) fn draw_deferred() {
    for (anchor, text) in DEFERRED.with_borrow_mut(std::mem::take) {
        paint_tooltip(anchor, &text, None);
    }
}

#[cfg(test)]
pub(super) fn deferred_count() -> usize {
    DEFERRED.with_borrow(|d| d.len())
}

/// Whether the tooltip of `id` is due: hovered for 500 ms (inside the pointer clip), or
/// keyboard focus.
fn tooltip_due(id: WidgetId, anchor: Rect) -> bool {
    let now = input::now();
    let under_modal = prev_modal_layer().is_some_and(|m| current_layer() < m);
    let hovered = !under_modal && pointer_over(anchor);
    let waited = HOVERS.with_borrow_mut(|map| {
        if !hovered {
            map.remove(&id);
            return false;
        }
        let e = map.entry(id).or_insert(Hover {
            since: now,
            last: now,
        });
        if now - e.last > TOOLTIP_STALE {
            e.since = now;
        }
        e.last = now;
        now - e.since >= TOOLTIP_DELAY
    });
    let by_keyboard = !under_modal && focus::is_focused(id) && focus::keyboard_mode();
    waited || by_keyboard
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::gfx::{VIRTUAL_H, VIRTUAL_W};
    use crate::ui::layout::Rect;
    use crate::ui::theme::with_reduce_motion;

    const PAGE_BTN: Rect = Rect::new(100.0, 100.0, 200.0, 48.0);

    fn page_id() -> WidgetId {
        WidgetId::new("page-button")
    }

    fn timed(mut input: FrameInput, now: f64) -> FrameInput {
        input.now = now;
        input
    }

    fn tap(x: f32, y: f32) -> FrameInput {
        FrameInput {
            primary_pressed: true,
            primary_released: true,
            ..at(x, y)
        }
    }

    /// One frame: a page button, then the overlays. Returns (page clicked, overlay result).
    fn run(ov: &mut Overlays, input: FrameInput) -> (bool, Option<OverlayResult>) {
        let (mut clicked, mut res) = (false, None);
        frame(input, || {
            clicked = button::button(
                page_id(),
                PAGE_BTN,
                &button::ButtonProps {
                    label: "Page",
                    ..Default::default()
                },
            )
            .clicked;
            res = ov.draw();
        });
        (clicked, res)
    }

    fn dialog(danger: bool) -> DialogSpec {
        DialogSpec {
            title: "Remove it?".into(),
            body: "This cannot be undone.".into(),
            primary: "Remove".into(),
            secondary: Some("Cancel".into()),
            danger,
            icon: None,
        }
    }

    fn items(n: usize) -> Vec<MenuItem> {
        (0..n)
            .map(|i| MenuItem::new(&format!("Item {i}")))
            .collect()
    }

    #[test]
    fn dialog_blocks_page_pointer_and_tab() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            run(&mut ov, FrameInput::default());
            ov.open_dialog(dialog(true));
            run(&mut ov, FrameInput::default());
            run(&mut ov, FrameInput::default());
            let (clicked, _) = run(&mut ov, tap(150.0, 120.0));
            assert!(!clicked, "the page button under the scrim must not click");
            for _ in 0..6 {
                run(&mut ov, keys(&[crate::gfx::KeyCode::Tab]));
                run(&mut ov, FrameInput::default());
                assert_ne!(focused(), Some(page_id()));
            }
        });
    }

    #[test]
    fn escape_closes_top_overlay_only_and_restores_focus() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            run(&mut ov, FrameInput::default());
            focus(page_id());
            run(&mut ov, FrameInput::default());
            ov.open_dialog(dialog(false));
            run(&mut ov, FrameInput::default());
            ov.open_menu(MenuSpec {
                anchor: Rect::new(800.0, 300.0, 100.0, 48.0),
                items: items(3),
            });
            run(&mut ov, FrameInput::default());
            let mut closed = false;
            frame(keys(&[crate::gfx::KeyCode::Escape]), || {
                closed = ov.handle_escape();
                ov.draw();
            });
            assert!(closed);
            assert!(ov.is_open(), "the dialog under the menu stays");
            assert_eq!(ov.depth(), 1);
            run(&mut ov, FrameInput::default());
            frame(keys(&[crate::gfx::KeyCode::Escape]), || {
                assert!(ov.handle_escape());
                ov.draw();
            });
            assert!(!ov.is_open());
            run(&mut ov, FrameInput::default());
            assert_eq!(focused(), Some(page_id()));
            frame(keys(&[crate::gfx::KeyCode::Escape]), || {
                assert!(!ov.handle_escape(), "nothing open: the scene goes Back");
            });
        });
    }

    #[test]
    fn confirm_focuses_safe_choice() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            ov.open_confirm(DialogSpec {
                secondary: None,
                ..dialog(false)
            });
            run(&mut ov, FrameInput::default());
            let id = ov.top_button_id(DialogButton::Secondary);
            assert_eq!(focused(), Some(id), "confirm always has a Cancel");

            let mut plain = Overlays::default();
            plain.open_dialog(dialog(false));
            run(&mut plain, FrameInput::default());
            assert_eq!(focused(), Some(plain.top_button_id(DialogButton::Primary)));
        });
    }

    #[test]
    fn danger_dialog_ignores_scrim_click() {
        with_reduce_motion(true, || {
            let mut danger = Overlays::default();
            danger.open_confirm(dialog(true));
            run(&mut danger, FrameInput::default());
            run(&mut danger, FrameInput::default());
            let (_, res) = run(&mut danger, tap(5.0, 5.0));
            assert_eq!(res, None);
            assert!(danger.is_open());

            let mut plain = Overlays::default();
            plain.open_dialog(dialog(false));
            run(&mut plain, FrameInput::default());
            run(&mut plain, FrameInput::default());
            let (_, res) = run(&mut plain, tap(5.0, 5.0));
            assert_eq!(res, Some(OverlayResult::DialogDismissed));
            assert!(!plain.is_open());
        });
    }

    #[test]
    fn dialog_buttons_report_their_choice() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            ov.open_dialog(dialog(false));
            run(&mut ov, FrameInput::default());
            run(&mut ov, FrameInput::default());
            let panel = dialog_rect(canvas(), &dialog(false));
            let (_, sec) = dialog_buttons(panel, &dialog(false));
            let sec = sec.unwrap();
            let (x, y) = (sec.x + 10.0, sec.y + 10.0);
            run(&mut ov, press(x, y));
            let (_, res) = run(&mut ov, release(x, y));
            assert_eq!(res, Some(OverlayResult::DialogSecondary));
        });
    }

    #[test]
    fn menu_flips_above_near_bottom() {
        let anchor = Rect::new(400.0, 1000.0, 200.0, 48.0);
        let items = items(5);
        let r = menu_rect(anchor, &items, MENU_MIN_W);
        assert!(r.bottom() <= anchor.y, "flipped above: {r:?}");
        let low = menu_rect(Rect::new(400.0, 100.0, 200.0, 48.0), &items, MENU_MIN_W);
        assert!(low.y >= 148.0, "below the anchor when it fits");
    }

    #[test]
    fn menu_clamped_inside_canvas_horizontally() {
        let items = items(3);
        for x in [-50.0, 1900.0] {
            let r = menu_rect(Rect::new(x, 200.0, 100.0, 48.0), &items, MENU_MIN_W);
            assert!(r.x >= 0.0 && r.right() <= VIRTUAL_W, "{r:?}");
            assert!(r.y >= 0.0 && r.bottom() <= VIRTUAL_H, "{r:?}");
        }
    }

    #[test]
    fn menu_outside_click_dismisses_without_passthrough() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            run(&mut ov, FrameInput::default());
            ov.open_menu(MenuSpec {
                anchor: Rect::new(1200.0, 300.0, 100.0, 48.0),
                items: items(3),
            });
            run(&mut ov, FrameInput::default());
            run(&mut ov, FrameInput::default());
            // Press on the page button, which lies outside the menu.
            let (c1, res) = run(&mut ov, press(150.0, 120.0));
            assert_eq!(res, Some(OverlayResult::MenuDismissed));
            assert!(!c1);
            assert!(!ov.is_open());
            // The release lands on the page button a frame later: still no click.
            let (c2, _) = run(&mut ov, release(150.0, 120.0));
            assert!(!c2, "the dismissing click must not reach the page");
        });
    }

    #[test]
    fn menu_enter_chooses_the_active_item() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            ov.open_menu(MenuSpec {
                anchor: Rect::new(1200.0, 300.0, 100.0, 48.0),
                items: items(4),
            });
            run(&mut ov, FrameInput::default());
            run(&mut ov, keys(&[crate::gfx::KeyCode::Down]));
            run(&mut ov, FrameInput::default());
            let (_, res) = run(&mut ov, keys(&[crate::gfx::KeyCode::Enter]));
            assert_eq!(res, Some(OverlayResult::MenuChose(1)));
        });
    }

    #[test]
    fn select_returns_chosen_index() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            let id = WidgetId::new("sel");
            let field = Rect::new(1000.0, 200.0, 400.0, 48.0);
            let opts = ["A", "B", "C"];
            let mut out = None;
            let mut step = |ov: &mut Overlays, input: FrameInput| {
                frame(input, || {
                    out = select(id, field, &opts, 0, ov, true);
                    ov.draw();
                });
                out
            };
            step(&mut ov, FrameInput::default());
            step(&mut ov, press(1100.0, 220.0));
            step(&mut ov, release(1100.0, 220.0));
            assert!(ov.is_open(), "clicking the field opens its menu");
            step(&mut ov, FrameInput::default());
            let menu = ov.top_menu_rect().unwrap();
            assert_eq!(menu.w, field.w, "a select's menu is as wide as the field");
            let r = menu_item_rects(menu, &items(3))[2];
            let (x, y) = (r.x + 20.0, r.y + 10.0);
            step(&mut ov, press(x, y));
            step(&mut ov, release(x, y));
            let got = step(&mut ov, FrameInput::default());
            assert_eq!(got, Some(2));
            assert!(!ov.is_open());
            assert_eq!(step(&mut ov, FrameInput::default()), None, "reported once");
        });
    }

    #[test]
    fn multi_filter_select_toggles_and_stays_open() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            let id = WidgetId::new("filt");
            let field = Rect::new(1000.0, 200.0, 300.0, 48.0);
            let opts = ["Easy", "Medium", "Hard"];
            let mut marked = vec![false; 3];
            let mut got = None;
            let mut step = |ov: &mut Overlays, input: FrameInput, marked: &mut Vec<bool>| {
                frame(input, || {
                    got = filter_select(
                        id,
                        field,
                        "Difficulty",
                        "Any",
                        marked.iter().any(|m| *m),
                        &opts,
                        marked,
                        true,
                        FilterLook::Full,
                        ov,
                        true,
                    );
                    if let Some(FilterPick::Toggle(k)) = got {
                        marked[k] = !marked[k];
                    }
                    ov.draw();
                });
                got
            };
            step(&mut ov, FrameInput::default(), &mut marked);
            step(&mut ov, press(1100.0, 220.0), &mut marked);
            step(&mut ov, release(1100.0, 220.0), &mut marked);
            assert!(ov.is_open());
            step(&mut ov, FrameInput::default(), &mut marked);
            let menu = ov.top_menu_rect().unwrap();
            let r = menu_item_rects(menu, &items(3))[1];
            let (x, y) = (r.x + 20.0, r.y + 10.0);
            step(&mut ov, press(x, y), &mut marked);
            step(&mut ov, release(x, y), &mut marked);
            let got = step(&mut ov, FrameInput::default(), &mut marked);
            assert_eq!(got, Some(FilterPick::Toggle(1)));
            assert_eq!(marked, vec![false, true, false]);
            step(&mut ov, FrameInput::default(), &mut marked);
            assert!(
                ov.is_open(),
                "a multi-choice menu stays open while options are toggled"
            );
        });
    }

    #[test]
    fn active_filter_select_clears_with_its_x() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            let id = WidgetId::new("filt2");
            let field = Rect::new(1000.0, 200.0, 300.0, 48.0);
            let mut got = None;
            let mut step = |ov: &mut Overlays, input: FrameInput, active: bool| {
                frame(input, || {
                    got = filter_select(
                        id,
                        field,
                        "Length",
                        "Over 5 min",
                        active,
                        &["Any", "Over 5 min"],
                        &[false, true],
                        false,
                        FilterLook::Full,
                        ov,
                        true,
                    );
                    ov.draw();
                });
                got
            };
            step(&mut ov, FrameInput::default(), true);
            let (x, y) = (field.right() - 20.0, field.y + 24.0);
            step(&mut ov, press(x, y), true);
            assert_eq!(step(&mut ov, release(x, y), true), Some(FilterPick::Clear));
            assert!(!ov.is_open(), "the x clears; it does not open the menu");
            // Inactive: the same spot opens the menu.
            step(&mut ov, press(x, y), false);
            step(&mut ov, release(x, y), false);
            assert!(ov.is_open());
        });
    }

    #[test]
    fn tooltip_after_500ms_hover_or_on_focus() {
        let id = WidgetId::new("tip");
        let anchor = Rect::new(500.0, 500.0, 48.0, 48.0);
        let shown = |input: FrameInput| {
            let mut s = false;
            frame(input, || s = tooltip(id, anchor, "Loop this section"));
            s
        };
        assert!(!shown(timed(at(510.0, 510.0), 10.0)));
        assert!(!shown(timed(at(510.0, 510.0), 10.2)));
        assert!(!shown(timed(at(510.0, 510.0), 10.4)));
        assert!(shown(timed(at(510.0, 510.0), 10.55)));
        assert!(!shown(timed(at(0.0, 0.0), 10.6)), "leaving hides it");
        assert!(!shown(timed(at(510.0, 510.0), 10.7)), "hover restarts");

        // Keyboard focus shows it at once.
        crate::ui::kit::reset();
        let w = |input: FrameInput| {
            frame(input, || {
                interact(id, anchor, true, true);
            });
        };
        w(FrameInput::default());
        w(keys(&[crate::gfx::KeyCode::Tab]));
        assert!(shown(timed(FrameInput::default(), 20.0)));
    }

    #[test]
    fn tooltip_stays_on_canvas() {
        let anchor = Rect::new(VIRTUAL_W - 48.0, 1000.0, 48.0, 48.0);
        let drawn = crate::gfx::record::capture(|| {
            paint_tooltip(anchor, "Loop this section of the song", Some("Shift L"));
        });
        assert!(
            drawn.iter().any(|d| d.text == "Shift L"),
            "the key cap is drawn"
        );
        for d in &drawn {
            assert!(d.x >= 0.0 && d.x + d.w <= VIRTUAL_W, "{d:?}");
        }
        let r = tooltip_rect_keyed(anchor, "Loop this section of the song", Some("Shift L"));
        assert!(r.right() <= VIRTUAL_W && r.bottom() <= VIRTUAL_H);
    }

    #[test]
    fn tooltip_below_draws_under_its_anchor_after_the_hover_delay() {
        let id = WidgetId::new("tip-below");
        let anchor = Rect::new(500.0, 100.0, 44.0, 44.0);
        let mut drawn = Vec::new();
        for now in [10.0, 10.2, 10.4, 10.55] {
            drawn = crate::gfx::record::capture(|| {
                frame(timed(at(510.0, 110.0), now), || {
                    tooltip_below(id, anchor, "Next sound");
                });
            });
        }
        let text = drawn
            .iter()
            .find(|d| d.text == "Next sound")
            .expect("shown after 500 ms");
        assert!(text.y >= anchor.bottom(), "under the anchor: {text:?}");
    }

    #[test]
    fn a_tooltip_below_hangs_under_its_anchor_and_stays_on_canvas() {
        let anchor = Rect::new(500.0, 100.0, 100.0, 44.0);
        let r = tooltip_rect_below(anchor, "Wait for my notes", Some("W"));
        assert!(r.y >= anchor.bottom(), "below the anchor: {r:?}");
        let drawn = crate::gfx::record::capture(|| {
            paint_tooltip_below(anchor, "Wait for my notes", Some("W"))
        });
        assert!(drawn.iter().any(|d| d.text == "W"), "the key cap is drawn");
        // No room below: it goes above, and an edge anchor is clamped into the canvas.
        let low = Rect::new(VIRTUAL_W - 48.0, VIRTUAL_H - 48.0, 48.0, 48.0);
        let r = tooltip_rect_below(low, "Settings", None);
        assert!(
            r.bottom() <= low.y && r.right() <= VIRTUAL_W && r.x >= 0.0,
            "{r:?}"
        );
    }

    #[test]
    fn tooltip_stays_inside_canvas_and_wraps() {
        let long = "Loop this section of the song and keep playing it until you stop it again, \
                    whatever happens, for as long as you like, over and over and over again";
        for anchor in [
            Rect::new(0.0, 0.0, 48.0, 48.0),
            Rect::new(1900.0, 1050.0, 48.0, 48.0),
        ] {
            let r = tooltip_rect(anchor, long);
            assert!(r.x >= 0.0 && r.y >= 0.0 && r.right() <= VIRTUAL_W && r.bottom() <= VIRTUAL_H);
            assert!(r.w <= TOOLTIP_MAX_W);
        }
        let above = tooltip_rect(Rect::new(500.0, 500.0, 48.0, 48.0), "Hi");
        assert!(above.bottom() <= 500.0, "above when there is room");
        let below = tooltip_rect(Rect::new(500.0, 0.0, 48.0, 48.0), "Hi");
        assert!(below.y >= 48.0, "below when there is none above");
    }

    #[test]
    fn menu_long_labels_ellipsized() {
        use crate::gfx::text_width;
        use neothesia_core::design::studio::TextStyle;
        let long = "An extremely long menu label that can never fit in any menu we draw at all";
        let item = MenuItem::new(long).shortcut("Ctrl+Shift+K");
        let list = vec![item.clone()];
        let r = menu_rect(Rect::new(100.0, 100.0, 100.0, 48.0), &list, MENU_MIN_W);
        assert!(r.w <= MENU_MAX_W, "menu width is capped: {}", r.w);
        let row = menu_item_rects(r, &list)[0];
        let (label, _) = menu_label_text(&item, row.w);
        assert!(label.ends_with('\u{2026}'), "{label}");
        let avail =
            row.w - 2.0 * MENU_ITEM_PAD - text_width("Ctrl+Shift+K", TextStyle::Caption) - 16.0;
        assert!(text_width(&label, TextStyle::Small) <= avail + 0.5);
    }

    #[test]
    fn outside_press_dismissal_restores_focus_to_opener() {
        with_reduce_motion(true, || {
            // Menu.
            let mut ov = Overlays::default();
            run(&mut ov, FrameInput::default());
            focus(page_id());
            run(&mut ov, FrameInput::default());
            ov.open_menu(MenuSpec {
                anchor: Rect::new(1200.0, 300.0, 100.0, 48.0),
                items: items(3),
            });
            run(&mut ov, FrameInput::default());
            run(&mut ov, FrameInput::default());
            let (_, res) = run(&mut ov, press(600.0, 700.0));
            assert_eq!(res, Some(OverlayResult::MenuDismissed));
            assert_eq!(focused(), Some(page_id()));
            run(&mut ov, release(600.0, 700.0));
            assert_eq!(focused(), Some(page_id()));

            // Non-danger dialog, scrim press.
            crate::ui::kit::reset();
            let mut ov = Overlays::default();
            run(&mut ov, FrameInput::default());
            focus(page_id());
            run(&mut ov, FrameInput::default());
            ov.open_dialog(dialog(false));
            run(&mut ov, FrameInput::default());
            run(&mut ov, FrameInput::default());
            let (_, res) = run(&mut ov, press(5.0, 5.0));
            assert_eq!(res, Some(OverlayResult::DialogDismissed));
            assert_eq!(focused(), Some(page_id()));
        });
    }

    #[test]
    fn danger_dialog_without_secondary_gets_cancel_and_focuses_it() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            ov.open_dialog(DialogSpec {
                secondary: None,
                ..dialog(true)
            });
            run(&mut ov, FrameInput::default());
            assert_eq!(focused(), Some(ov.top_button_id(DialogButton::Secondary)));
        });
    }

    #[test]
    fn focus_and_enter_work_during_the_open_tween() {
        with_reduce_motion(false, || {
            let mut ov = Overlays::default();
            ov.open_confirm(dialog(true));
            let cancel = ov.top_button_id(DialogButton::Secondary);
            let mut now = 100.0;
            for _ in 0..6 {
                run(&mut ov, timed(FrameInput::default(), now));
                assert_eq!(focused(), Some(cancel));
                now += 0.04;
            }
            assert!(now - 100.0 > 0.18);
            // Enter mid-tween.
            let mut ov = Overlays::default();
            ov.open_confirm(dialog(true));
            run(&mut ov, timed(FrameInput::default(), 200.0));
            run(&mut ov, timed(FrameInput::default(), 200.02));
            let (_, res) = run(&mut ov, timed(keys(&[crate::gfx::KeyCode::Enter]), 200.04));
            assert_eq!(res, Some(OverlayResult::DialogSecondary));
        });
    }

    #[test]
    fn disabled_select_does_not_open_or_take_focus() {
        with_reduce_motion(true, || {
            let mut ov = Overlays::default();
            let id = WidgetId::new("sel-off");
            let field = Rect::new(1000.0, 200.0, 400.0, 48.0);
            let mut step = |ov: &mut Overlays, input: FrameInput| {
                frame(input, || {
                    select(id, field, &["A", "B"], 0, ov, false);
                    ov.draw();
                });
            };
            step(&mut ov, FrameInput::default());
            step(&mut ov, press(1100.0, 220.0));
            step(&mut ov, release(1100.0, 220.0));
            step(&mut ov, keys(&[crate::gfx::KeyCode::Tab]));
            step(&mut ov, keys(&[crate::gfx::KeyCode::Enter]));
            assert!(!ov.is_open());
            assert!(focused().is_none());
        });
    }

    #[test]
    fn dialog_buttons_ignore_pointer_until_content_is_drawn() {
        with_reduce_motion(false, || {
            let mut ov = Overlays::default();
            ov.open_dialog(dialog(false));
            let panel = dialog_rect(canvas(), &dialog(false));
            let (pr, sec) = dialog_buttons(panel, &dialog(false));
            let sec = sec.unwrap();
            let (x, y) = (sec.x + 10.0, sec.y + 10.0);
            let _ = pr;
            run(&mut ov, timed(FrameInput::default(), 300.0));
            run(&mut ov, timed(FrameInput::default(), 300.01));
            // A tap on the invisible Cancel button, and a press whose release comes later.
            let (_, res) = run(&mut ov, timed(tap(x, y), 300.02));
            assert_eq!(res, None);
            run(&mut ov, timed(press(x, y), 300.03));
            let (_, res) = run(&mut ov, timed(release(x, y), 300.5));
            assert_eq!(
                res, None,
                "a press from before the content showed does not click"
            );
            assert!(ov.is_open());
            // Once drawn, the pointer works.
            run(&mut ov, timed(press(x, y), 300.6));
            let (_, res) = run(&mut ov, timed(release(x, y), 300.7));
            assert_eq!(res, Some(OverlayResult::DialogSecondary));
        });
    }

    #[test]
    fn dialog_keyboard_works_during_open_tween() {
        with_reduce_motion(false, || {
            let mut ov = Overlays::default();
            ov.open_dialog(dialog(false));
            run(&mut ov, timed(FrameInput::default(), 400.0));
            run(&mut ov, timed(FrameInput::default(), 400.01));
            let (_, res) = run(&mut ov, timed(keys(&[crate::gfx::KeyCode::Enter]), 400.02));
            assert_eq!(res, Some(OverlayResult::DialogPrimary));
        });
    }
}
