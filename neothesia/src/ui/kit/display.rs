//! Display components: cards, list rows, chips, badges, avatars, star ratings, empty states
//! and loading skeletons.

use std::borrow::Cow;
use std::f32::consts::{PI, TAU};

use neothesia_core::design::studio::shadow::{self, Shadow};
use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, ThemeKind, radius, size, space};

use super::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width, lerp, with_alpha};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    Color, KeyCode, Vec2, draw_circle, draw_circle_lines, draw_line, draw_rounded_rectangle,
    draw_rounded_rectangle_corners, draw_rounded_rectangle_lines, draw_shadow, draw_styled,
    draw_triangle, ellipsize, text_width, wrap_lines,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, theme, theme_kind};

const DISABLED_ALPHA: f32 = 0.4;

// ---------------------------------------------------------------- cards

/// The shadow a card gets on `kind`: only the Light theme has one.
pub fn card_shadow(kind: ThemeKind) -> Option<Shadow> {
    (kind == ThemeKind::Light).then_some(shadow::CARD_LIGHT)
}

/// The shadow of popovers, menus, dialogs and toasts: lighter on the Light theme.
pub fn popover_shadow() -> Shadow {
    if theme_kind() == ThemeKind::Light {
        shadow::POPOVER_LIGHT
    } else {
        shadow::POPOVER
    }
}

/// A `surface` card. With `elevated_light` it gets the Light theme's hairline shadow.
pub fn paint_card(rect: Rect, elevated_light: bool) {
    if elevated_light && let Some(s) = card_shadow(theme_kind()) {
        draw_shadow(rect.x, rect.y, rect.w, rect.h, radius::CARD, s);
    }
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CARD,
        c(theme().surface),
    );
}

/// A card with an overline title; returns the content rect inside the card padding.
pub fn card_section(rect: Rect, overline: &str) -> Rect {
    paint_card(rect, true);
    let inner = rect.inset(space::CARD_PAD);
    let title = ellipsize(overline, TextStyle::Overline, inner.w);
    draw_styled(
        &title,
        inner.x,
        inner.y,
        TextStyle::Overline,
        c(theme().text_muted),
    );
    inner.split_top(20.0 + space::S16).1
}

// ---------------------------------------------------------------- list row

#[derive(Clone, Copy, Debug)]
pub enum Leading {
    None,
    Icon(Icon),
    /// An initial on a tile tinted with `NOTE_PALETTE[index % 8]`.
    Initial(char, usize),
}

#[derive(Clone, Copy, Debug)]
pub struct ListRowProps<'a> {
    pub leading: Leading,
    pub title: &'a str,
    pub subtitle: Option<&'a str>,
    pub trailing: Option<&'a str>,
    pub selected: bool,
    pub enabled: bool,
}

impl Default for ListRowProps<'_> {
    fn default() -> Self {
        ListRowProps {
            leading: Leading::None,
            title: "",
            subtitle: None,
            trailing: None,
            selected: false,
            enabled: true,
        }
    }
}

pub const ROW_H: f32 = 64.0;
const ROW_PAD: f32 = 14.0;
const TILE: f32 = 44.0;
const ROW_GAP: f32 = 16.0;

/// Where the parts of a row go.
#[derive(Clone, Copy, Debug)]
pub struct RowLayout {
    pub tile: Option<Rect>,
    pub text_x: f32,
    pub text_w: f32,
    pub trail_w: f32,
}

pub fn row_layout(rect: Rect, props: &ListRowProps) -> RowLayout {
    let mut x = rect.x + ROW_PAD;
    let tile = match props.leading {
        Leading::None => None,
        _ => {
            let t = Rect::new(x, rect.y + (rect.h - TILE) / 2.0, TILE, TILE);
            x += TILE + ROW_GAP;
            Some(t)
        }
    };
    let trail_w = props
        .trailing
        .map_or(0.0, |t| text_width(t, TextStyle::BodyStrong));
    let right = rect.right() - ROW_PAD - trail_w - if trail_w > 0.0 { ROW_GAP } else { 0.0 };
    RowLayout {
        tile,
        text_x: x,
        text_w: (right - x).max(0.0),
        trail_w,
    }
}

/// The title as drawn: ellipsized to the text column.
pub fn row_title<'a>(props: &ListRowProps<'a>, text_w: f32) -> Cow<'a, str> {
    ellipsize(props.title, TextStyle::BodyStrong, text_w)
}

fn note_color(index: usize) -> Color {
    c(NOTE_PALETTE[index % NOTE_PALETTE.len()])
}

/// A row in a given visual state.
pub fn paint_list_row(rect: Rect, visual: Visual, props: &ListRowProps) {
    let p = theme();
    let alpha = if props.enabled && !visual.disabled {
        1.0
    } else {
        DISABLED_ALPHA
    };
    let hover = if alpha < 1.0 { 0.0 } else { visual.hover };
    let bg = lerp(c(p.surface_raised), c(p.surface_hover), hover);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(bg, alpha),
    );
    if props.selected {
        let r = rect.inset(0.5);
        draw_rounded_rectangle_lines(
            r.x,
            r.y,
            r.w,
            r.h,
            radius::CONTROL - 0.5,
            1.0,
            with_alpha(c(p.accent), alpha),
        );
    }
    let lay = row_layout(rect, props);
    if let Some(t) = lay.tile {
        match props.leading {
            Leading::Initial(ch, idx) => {
                let ink = note_color(idx);
                draw_rounded_rectangle(
                    t.x,
                    t.y,
                    t.w,
                    t.h,
                    10.0,
                    with_alpha(lerp(c(p.surface_raised), ink, 0.14), alpha),
                );
                let s = ch.to_string();
                let w = text_width(&s, TextStyle::H3);
                draw_styled(
                    &s,
                    t.x + (t.w - w) / 2.0,
                    t.y + (t.h - 28.0) / 2.0,
                    TextStyle::H3,
                    with_alpha(ink, alpha),
                );
            }
            Leading::Icon(icon) => {
                draw_rounded_rectangle(
                    t.x,
                    t.y,
                    t.w,
                    t.h,
                    10.0,
                    with_alpha(c(p.accent_soft), alpha),
                );
                draw_icon(
                    icon,
                    t.x + t.w / 2.0,
                    t.y + t.h / 2.0,
                    24.0,
                    with_alpha(c(p.accent_text), alpha),
                );
            }
            _ => {}
        }
    }
    let title = row_title(props, lay.text_w);
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let block = title_h + if props.subtitle.is_some() { sub_h } else { 0.0 };
    let top = rect.y + (rect.h - block) / 2.0;
    draw_styled(
        &title,
        lay.text_x,
        top,
        TextStyle::BodyStrong,
        with_alpha(c(p.text), alpha),
    );
    if let Some(sub) = props.subtitle {
        let sub = ellipsize(sub, TextStyle::Caption, lay.text_w);
        draw_styled(
            &sub,
            lay.text_x,
            top + title_h,
            TextStyle::Caption,
            with_alpha(c(p.text_muted), alpha),
        );
    }
    if let Some(t) = props.trailing {
        let x = rect.right() - ROW_PAD - lay.trail_w;
        draw_styled(
            t,
            x,
            rect.y + (rect.h - title_h) / 2.0,
            TextStyle::BodyStrong,
            with_alpha(c(p.text), alpha),
        );
    }
    if visual.focused && alpha == 1.0 {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
}

/// An interactive list row.
pub fn list_row(id: WidgetId, rect: Rect, props: &ListRowProps) -> Response {
    let mut res = interact(id, rect, props.enabled, true);
    res.visual.disabled = !props.enabled;
    res.visual.selected = props.selected;
    paint_list_row(rect, res.visual, props);
    res
}

// ---------------------------------------------------------------- chips and badges

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ChipTone {
    Neutral,
    Accent,
    Success,
    Warning,
    Danger,
    Info,
}

/// The text (and dot, ring) colour of a tone.
pub fn tone_color(tone: ChipTone) -> Color {
    let p = theme();
    c(match tone {
        ChipTone::Neutral => p.text_muted,
        ChipTone::Accent => p.accent_text,
        ChipTone::Success => p.success,
        ChipTone::Warning => p.warning,
        ChipTone::Danger => p.danger,
        ChipTone::Info => p.info,
    })
}

/// The fill of a tone: a raised or soft surface, or the token at 14%.
pub fn tone_fill(tone: ChipTone) -> Color {
    let p = theme();
    match tone {
        ChipTone::Neutral => c(p.surface_raised),
        ChipTone::Accent => c(p.accent_soft),
        _ => with_alpha(tone_color(tone), 0.14),
    }
}

pub const CHIP_H: f32 = 36.0;
pub const CHIP_MAX_W: f32 = 240.0;
const CHIP_PAD: f32 = 14.0;
const DOT: f32 = 8.0;
const DOT_GAP: f32 = 8.0;

fn chip_extras(dot: bool) -> f32 {
    2.0 * CHIP_PAD + if dot { DOT + DOT_GAP } else { 0.0 }
}

/// The label as drawn, ellipsized so the chip stays within `CHIP_MAX_W`, which grows with the
/// text size so a chip's words keep their room.
pub fn chip_label(label: &str, dot: bool) -> Cow<'_, str> {
    let max = CHIP_MAX_W * neothesia_core::design::studio::text_scale();
    ellipsize(label, TextStyle::Caption, max - chip_extras(dot))
}

pub fn chip_width(label: &str, dot: bool) -> f32 {
    chip_extras(dot) + text_width(&chip_label(label, dot), TextStyle::Caption)
}

/// Draw a chip with its top-left at `origin`; returns the rect it covers.
pub fn chip(origin: (f32, f32), label: &str, tone: ChipTone, dot: bool) -> Rect {
    let rect = Rect::new(origin.0, origin.1, chip_width(label, dot), CHIP_H);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::FULL,
        tone_fill(tone),
    );
    let fg = tone_color(tone);
    let mut x = rect.x + CHIP_PAD;
    if dot {
        draw_circle(x + DOT / 2.0, rect.y + rect.h / 2.0, DOT / 2.0, fg);
        x += DOT + DOT_GAP;
    }
    draw_styled(
        &chip_label(label, dot),
        x,
        rect.y + (CHIP_H - 20.0) / 2.0,
        TextStyle::Caption,
        fg,
    );
    rect
}

/// The Sonicthesia mark (three bars) in a `size` square at `(x, y)`, on a 26-unit grid.
pub fn logo_mark(x: f32, y: f32, size: f32) {
    let p = theme();
    let k = size / 26.0;
    let bar = |bx: f32, by: f32, bw: f32, bh: f32, col| {
        draw_rounded_rectangle(x + bx * k, y + by * k, bw * k, bh * k, 1.5 * k, col);
    };
    bar(2.0, 6.0, 5.0, 18.0, c(p.accent));
    bar(10.5, 2.0, 5.0, 22.0, c(p.text));
    bar(19.0, 10.0, 5.0, 14.0, with_alpha(c(p.text), 0.55));
}

/// The height of a [`kbd`] key cap.
pub const KBD_H: f32 = 28.0;
const KBD_PAD: f32 = 8.0;

/// The width of a [`kbd`] cap for `label`.
pub fn kbd_width(label: &str) -> f32 {
    text_width(label, TextStyle::Caption) + 2.0 * KBD_PAD
}

/// A key cap ("Space", "\u{2318} Z") with its top-left at `origin`, for a shortcut legend;
/// returns the rect it covers.
pub fn kbd(origin: (f32, f32), label: &str) -> Rect {
    let rect = Rect::new(origin.0, origin.1, kbd_width(label), KBD_H);
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CHIP,
        c(p.surface_raised),
    );
    let top = rect.y + (KBD_H - TextStyle::Caption.spec().line_height) / 2.0;
    draw_styled(label, rect.x + KBD_PAD, top, TextStyle::Caption, c(p.text));
    rect
}

const PILL_DOT_LEAD: f32 = DOT + DOT_GAP;

/// The width of [`pill`] for `label`: the text and padding, capped at `max_w`.
pub fn pill_width(label: &str, dot: bool, max_w: f32) -> f32 {
    let lead = if dot { PILL_DOT_LEAD } else { 0.0 };
    (text_width(label, TextStyle::Caption) + 2.0 * CHIP_PAD + lead).min(max_w.max(0.0))
}

/// A chip with room for a whole sentence (a chip stops at `CHIP_MAX_W`); `max_w` caps it
/// and the label is ellipsized to fit. Returns the width it took.
pub fn pill(origin: (f32, f32), label: &str, tone: ChipTone, dot: bool, max_w: f32) -> f32 {
    let lead = if dot { PILL_DOT_LEAD } else { 0.0 };
    let text = ellipsize(
        label,
        TextStyle::Caption,
        (max_w - 2.0 * CHIP_PAD - lead).max(0.0),
    );
    let w = pill_width(&text, dot, max_w);
    draw_rounded_rectangle(origin.0, origin.1, w, CHIP_H, radius::FULL, tone_fill(tone));
    let fg = tone_color(tone);
    let mut x = origin.0 + CHIP_PAD;
    if dot {
        draw_circle(x + DOT / 2.0, origin.1 + CHIP_H / 2.0, DOT / 2.0, fg);
        x += lead;
    }
    draw_styled(
        &text,
        x,
        origin.1 + (CHIP_H - 20.0) / 2.0,
        TextStyle::Caption,
        fg,
    );
    w
}

/// The height of an [`icon_pill`]: a 44 px hit area.
pub const ICON_PILL_H: f32 = 44.0;
const ICON_PILL_PAD: f32 = 18.0;
const ICON_PILL_ICON: f32 = 20.0;
const ICON_PILL_GAP: f32 = 8.0;

/// The width of [`icon_pill`] for `label`, with or without its leading icon.
pub fn icon_pill_width(label: &str, icon: bool) -> f32 {
    let lead = if icon {
        ICON_PILL_ICON + ICON_PILL_GAP
    } else {
        0.0
    };
    text_width(label, TextStyle::Small) + 2.0 * ICON_PILL_PAD + lead
}

/// A 44 px pill with an optional leading icon (with its colour), drawn with its top-left at
/// `origin`. With an `id` it is a button: it brightens on hover, takes focus and shows a ring.
/// Returns its rect and the response (default for a static pill).
pub fn icon_pill(
    id: Option<WidgetId>,
    origin: (f32, f32),
    label: &str,
    icon: Option<(Icon, Color)>,
    fill: Color,
    text: Color,
) -> (Rect, Response) {
    let p = theme();
    let rect = Rect::new(
        origin.0,
        origin.1,
        icon_pill_width(label, icon.is_some()),
        ICON_PILL_H,
    );
    let res = id
        .map(|id| interact(id, rect, true, true))
        .unwrap_or_default();
    let fill = if res.hovered {
        c(p.surface_hover)
    } else {
        fill
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::FULL, fill);
    let mut x = rect.x + ICON_PILL_PAD;
    if let Some((icon, color)) = icon {
        draw_icon(
            icon,
            x + ICON_PILL_ICON / 2.0,
            rect.y + rect.h / 2.0,
            ICON_PILL_ICON,
            color,
        );
        x += ICON_PILL_ICON + ICON_PILL_GAP;
    }
    draw_styled(
        label,
        x,
        rect.y + (rect.h - 24.0) / 2.0,
        TextStyle::Small,
        text,
    );
    if res.focused {
        paint_focus_ring(rect, radius::FULL, c(p.bg));
    }
    (rect, res)
}

pub(crate) const BADGE_H: f32 = 28.0;

/// The count as shown: "99+" above 99.
pub fn badge_text(n: u32) -> String {
    if n > 99 {
        "99+".to_string()
    } else {
        n.to_string()
    }
}

pub fn badge_width(n: u32) -> f32 {
    (text_width(&badge_text(n), TextStyle::Caption) + 16.0).max(BADGE_H)
}

/// A round count badge centred at (`cx`, `cy`).
pub fn badge_count(cx: f32, cy: f32, n: u32) {
    let p = theme();
    let (w, text) = (badge_width(n), badge_text(n));
    draw_rounded_rectangle(
        cx - w / 2.0,
        cy - BADGE_H / 2.0,
        w,
        BADGE_H,
        radius::FULL,
        c(p.accent),
    );
    let tw = text_width(&text, TextStyle::Caption);
    draw_styled(
        &text,
        cx - tw / 2.0,
        cy - 10.0,
        TextStyle::Caption,
        c(p.on_accent),
    );
}

/// A text badge such as "NEW" with its top-left at (`x`, `y`); returns the rect it covers.
pub fn badge_label(x: f32, y: f32, text: &str) -> Rect {
    let p = theme();
    let label = ellipsize(text, TextStyle::Caption, CHIP_MAX_W - 20.0);
    let rect = Rect::new(x, y, text_width(&label, TextStyle::Caption) + 20.0, BADGE_H);
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CHIP,
        c(p.accent_soft),
    );
    draw_styled(
        &label,
        rect.x + 10.0,
        rect.y + 4.0,
        TextStyle::Caption,
        c(p.accent_text),
    );
    rect
}

// ---------------------------------------------------------------- dashed outline

const DASH: f32 = 8.0;
const DASH_GAP: f32 = 6.0;
const CORNER_STEPS: usize = 8;

/// The points of a rounded rectangle's outline, closed (the first point again at the end).
fn rounded_outline(r: Rect, radius: f32) -> Vec<(f32, f32)> {
    let k = radius.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    let corners = [
        (r.right() - k, r.y + k, -0.5),
        (r.right() - k, r.bottom() - k, 0.0),
        (r.x + k, r.bottom() - k, 0.5),
        (r.x + k, r.y + k, 1.0),
    ];
    let mut points: Vec<(f32, f32)> = corners
        .iter()
        .flat_map(|&(cx, cy, from)| {
            (0..=CORNER_STEPS).map(move |i| {
                let a = PI * (from + 0.5 * i as f32 / CORNER_STEPS as f32);
                (cx + k * a.cos(), cy + k * a.sin())
            })
        })
        .collect();
    points.push(points[0]);
    points
}

/// A dashed rounded outline just inside `rect`: the edge of an "add one" tile.
pub fn paint_dashed_rect(rect: Rect, radius: f32, thickness: f32, color: Color) {
    let points = rounded_outline(rect.inset(thickness / 2.0), radius);
    // How far into the current dash-and-gap the walk is.
    let mut phase = 0.0_f32;
    for pair in points.windows(2) {
        let ((x0, y0), (x1, y1)) = (pair[0], pair[1]);
        let len = (x1 - x0).hypot(y1 - y0);
        let mut at = 0.0;
        while len - at > f32::EPSILON {
            let on = phase < DASH;
            let left = if on { DASH } else { DASH + DASH_GAP } - phase;
            let step = left.min(len - at);
            if on {
                let p = |d: f32| (x0 + (x1 - x0) * d / len, y0 + (y1 - y0) * d / len);
                let ((ax, ay), (bx, by)) = (p(at), p(at + step));
                draw_line(ax, ay, bx, by, thickness, color);
            }
            at += step;
            phase += step;
            if phase >= DASH + DASH_GAP - 0.001 {
                phase = 0.0;
            }
        }
    }
}

// ---------------------------------------------------------------- avatar and stars

const RING_W: f32 = 2.0;
const RING_GAP: f32 = 3.0;

/// A round avatar with initials only, centred at (`cx`, `cy`). `ring` adds a 2 px ring in the
/// tone colour, separated by a 3 px gap in the surface colour.
pub fn avatar(
    cx: f32,
    cy: f32,
    d: f32,
    initials: &str,
    palette_index: usize,
    ring: Option<ChipTone>,
) {
    let p = theme();
    let ink = note_color(palette_index);
    if let Some(tone) = ring {
        draw_circle_lines(cx, cy, d / 2.0 + RING_GAP / 2.0, RING_GAP, c(p.surface));
        draw_circle_lines(
            cx,
            cy,
            d / 2.0 + RING_GAP + RING_W / 2.0,
            RING_W,
            tone_color(tone),
        );
    }
    draw_circle(cx, cy, d / 2.0, lerp(c(p.surface_raised), ink, 0.18));
    let (style, text) = fit_initials(initials, d);
    let w = text_width(&text, style);
    draw_styled(
        &text,
        cx - w / 2.0,
        cy - style.spec().line_height / 2.0,
        style,
        ink,
    );
}

/// The share of the diameter the initials may take.
const INITIALS_FILL: f32 = 0.8;

/// The style and text drawn for `initials` in a circle of diameter `d`: the style of
/// [`initials_style`], one step smaller while the letters are too wide, then the first letter
/// alone when not even Caption fits both. Never ellipsized unless a single letter is too wide.
pub fn fit_initials(initials: &str, d: f32) -> (TextStyle, Cow<'_, str>) {
    const STEPS: [TextStyle; 4] = [
        TextStyle::Caption,
        TextStyle::BodyStrong,
        TextStyle::H2,
        TextStyle::Display,
    ];
    let room = d * INITIALS_FILL;
    let first = STEPS
        .iter()
        .position(|s| *s == initials_style(d))
        .unwrap_or(0);
    let stepped = STEPS[..=first]
        .iter()
        .rev()
        .copied()
        .find(|s| text_width(initials, *s) <= room);
    if let Some(style) = stepped {
        return (style, Cow::Borrowed(initials));
    }
    let end = initials.chars().next().map_or(0, char::len_utf8);
    (
        TextStyle::Caption,
        ellipsize(&initials[..end], TextStyle::Caption, room),
    )
}

/// The text style of the initials for a diameter: it grows with the avatar and is never
/// smaller than Caption.
pub fn initials_style(d: f32) -> TextStyle {
    match d {
        d if d <= 40.0 => TextStyle::Caption,
        d if d <= 64.0 => TextStyle::BodyStrong,
        d if d <= 100.0 => TextStyle::H2,
        _ => TextStyle::Display,
    }
}

/// Initials for an avatar: the first letters of the first two words of a nickname split at
/// `_`, `-`, `.` and spaces, else its first two letters, in capitals.
pub fn initials(nickname: &str) -> String {
    let words: Vec<&str> = nickname
        .split(['_', '-', '.', ' '])
        .filter(|w| !w.is_empty())
        .collect();
    let letters: String = match words.as_slice() {
        [] => String::new(),
        [one] => one.chars().take(2).collect(),
        [a, b, ..] => a.chars().take(1).chain(b.chars().take(1)).collect(),
    };
    letters.to_uppercase()
}

/// The note-palette index of a nickname: the sum of its bytes, so a player has the same
/// colour on every screen.
pub fn nickname_palette_index(nickname: &str) -> usize {
    nickname.bytes().map(|b| b as usize).sum()
}

/// An avatar for a player: their initials on their own palette colour.
pub fn nickname_avatar(cx: f32, cy: f32, d: f32, nickname: &str, ring: Option<ChipTone>) {
    avatar(
        cx,
        cy,
        d,
        &initials(nickname),
        nickname_palette_index(nickname),
        ring,
    );
}

fn star_points(cx: f32, cy: f32, r: f32) -> [(f32, f32); 10] {
    std::array::from_fn(|i| {
        let rr = if i % 2 == 0 { r } else { r * 0.45 };
        let a = -PI / 2.0 + i as f32 * TAU / 10.0;
        (cx + rr * a.cos(), cy + rr * a.sin())
    })
}

/// One star of `size` px centred at (`cx`, `cy`): solid `accent`, or outlined in `border`.
fn draw_star(cx: f32, cy: f32, size: f32, filled: bool, alpha: f32) {
    let p = theme();
    let pts = star_points(cx, cy + size * 0.04, size / 2.0);
    for k in 0..10 {
        let (a, b) = (pts[k], pts[(k + 1) % 10]);
        if filled {
            draw_triangle(
                Vec2::new(cx, cy),
                Vec2::new(a.0, a.1),
                Vec2::new(b.0, b.1),
                with_alpha(c(p.accent), alpha),
            );
        } else {
            draw_line(a.0, a.1, b.0, b.1, 2.0, with_alpha(c(p.border), alpha));
        }
    }
}

/// `of` stars in a row from (`x`, `y`) (top-left), each `size` px with a 4 px gap, `filled`
/// of them in `accent`, the rest outlined in `border`.
pub fn star_rating(x: f32, y: f32, size: f32, filled: u8, of: u8) {
    for i in 0..of {
        let cx = x + size / 2.0 + i as f32 * (size + space::S4);
        let cy = y + size / 2.0;
        draw_star(cx, cy, size, i < filled, 1.0);
    }
}

const PICKER_STAR: f32 = 28.0;

/// The hit cell of each star of a picker in `rect`: at least 44 px wide.
fn picker_cells(rect: Rect, of: u8) -> Vec<Rect> {
    let w = (rect.w / of.max(1) as f32).max(size::HIT_MIN);
    (0..of)
        .map(|i| Rect::new(rect.x + i as f32 * w, rect.y, w, rect.h))
        .collect()
}

/// An interactive rating of `of` stars; `value` is 0 (unrated) to `of`. A click sets the value
/// and, while focused, Left and Right change it (clamped to 1..=`of`). `clicked` in the
/// response means the value changed.
pub fn star_picker(id: WidgetId, rect: Rect, value: &mut u8, of: u8, enabled: bool) -> Response {
    let p = theme();
    let before = *value;
    *value = (*value).min(of);
    let mut group = interact(id, rect, enabled, true);
    group.clicked = false;
    if group.focused {
        focus::claim_keys(id, &[KeyCode::Left, KeyCode::Right]);
        if focus::consume(KeyCode::Left) {
            *value = value.saturating_sub(1).max(1);
        }
        if focus::consume(KeyCode::Right) {
            *value = (*value + 1).min(of);
        }
    }
    let mut hovered_star = None;
    for (i, cell) in picker_cells(rect, of).into_iter().enumerate() {
        let res = interact(id.with(i), cell, enabled, false);
        if res.clicked {
            *value = i as u8 + 1;
            focus::focus(id);
        }
        if res.hovered {
            hovered_star = Some(i as u8 + 1);
        }
    }
    let shown = hovered_star.unwrap_or(*value);
    let alpha = if enabled { 1.0 } else { DISABLED_ALPHA };
    for (i, cell) in picker_cells(rect, of).into_iter().enumerate() {
        draw_star(
            cell.x + cell.w / 2.0,
            cell.y + cell.h / 2.0,
            PICKER_STAR,
            (i as u8) < shown,
            alpha,
        );
    }
    if group.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface_raised));
    }
    group.clicked = *value != before;
    group
}

pub const METER_SEGMENTS: usize = 20;

/// The colour of one meter segment.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MeterTone {
    Success,
    Warning,
    Danger,
    Track,
}

/// The 20 segments of a level meter: lit ones are `success` up to 55 % of the width,
/// `warning` up to 70 % and `danger` above; the rest are `track`. `level` is 0..=1.
pub fn level_segments(level: f32) -> [MeterTone; METER_SEGMENTS] {
    let level = if level.is_nan() {
        0.0
    } else {
        level.clamp(0.0, 1.0)
    };
    let lit = (level * METER_SEGMENTS as f32).round() as usize;
    std::array::from_fn(|i| {
        // Percent of the width at the end of this segment.
        let top = (i + 1) * 100 / METER_SEGMENTS;
        match () {
            _ if i >= lit => MeterTone::Track,
            _ if top <= 55 => MeterTone::Success,
            _ if top <= 70 => MeterTone::Warning,
            _ => MeterTone::Danger,
        }
    })
}

/// A segmented level meter filling `rect` (20 segments, 3 px apart). `level` is 0..=1.
pub fn level_meter(rect: Rect, level: f32) {
    let p = theme();
    let gap = 3.0;
    let w = ((rect.w - gap * (METER_SEGMENTS - 1) as f32) / METER_SEGMENTS as f32).max(1.0);
    for (i, tone) in level_segments(level).into_iter().enumerate() {
        let color = match tone {
            MeterTone::Success => c(p.success),
            MeterTone::Warning => c(p.warning),
            MeterTone::Danger => c(p.danger),
            MeterTone::Track => c(p.track),
        };
        draw_rounded_rectangle(rect.x + i as f32 * (w + gap), rect.y, w, rect.h, 3.0, color);
    }
}

// ---------------------------------------------------------------- empty state

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub struct EmptyStateResponse {
    pub primary: bool,
    pub secondary: bool,
}

const EMPTY_ICON_TILE: f32 = 72.0;
const BODY_MAX_W: f32 = 420.0;
const BTN_GAP: f32 = 12.0;

/// The title's height and the body's line pitch: the fixed values, or the line height of the
/// text size in force when that is larger.
fn empty_title_h() -> f32 {
    32.0f32.max(TextStyle::H2.spec().line_height)
}

fn empty_body_pitch() -> f32 {
    28.0f32.max(TextStyle::Body.spec().line_height)
}

struct EmptyLayout {
    tile_y: f32,
    title_y: f32,
    body_y: f32,
    body: Vec<String>,
    primary: Option<Rect>,
    secondary: Option<Rect>,
}

fn empty_layout(
    rect: Rect,
    title: &str,
    body: &str,
    primary: Option<&str>,
    secondary: Option<&str>,
) -> EmptyLayout {
    let lines = wrap_lines(body, TextStyle::Body, BODY_MAX_W.min(rect.w), None);
    let _ = title;
    let btn = |l: &str| {
        button_width(&ButtonProps {
            label: l,
            size: ButtonSize::Medium,
            ..ButtonProps::default()
        })
    };
    let ws = [primary.map(btn), secondary.map(btn)];
    let has_btn = ws.iter().any(Option::is_some);
    let btn_h = ButtonSize::Medium.height();
    let total = EMPTY_ICON_TILE
        + 20.0
        + empty_title_h()
        + 14.0
        + lines.len() as f32 * empty_body_pitch()
        + if has_btn { 20.0 + btn_h } else { 0.0 };
    let top = rect.y + ((rect.h - total) / 2.0).max(0.0);
    let body_y = top + EMPTY_ICON_TILE + 20.0 + empty_title_h() + 14.0;
    let by = body_y + lines.len() as f32 * empty_body_pitch() + 20.0;
    let row_w: f32 = ws.iter().flatten().sum::<f32>()
        + if ws.iter().all(Option::is_some) {
            BTN_GAP
        } else {
            0.0
        };
    let mut x = rect.x + (rect.w - row_w) / 2.0;
    let mut place = |w: Option<f32>| {
        w.map(|w| {
            let r = Rect::new(x, by, w, btn_h);
            x += w + BTN_GAP;
            r
        })
    };
    let (pr, sr) = (place(ws[0]), place(ws[1]));
    EmptyLayout {
        tile_y: top,
        title_y: top + EMPTY_ICON_TILE + 20.0,
        body_y,
        body: lines,
        primary: pr,
        secondary: sr,
    }
}

/// The height of an empty state's centred group: tile, title, body and the button row.
pub fn empty_state_height(width: f32, body: &str, has_buttons: bool) -> f32 {
    let lines = wrap_lines(body, TextStyle::Body, BODY_MAX_W.min(width), None);
    EMPTY_ICON_TILE
        + 20.0
        + empty_title_h()
        + 14.0
        + lines.len() as f32 * empty_body_pitch()
        + if has_buttons {
            20.0 + ButtonSize::Medium.height()
        } else {
            0.0
        }
}

/// The rects of the primary and secondary buttons of an empty state (tests, tooling).
pub fn empty_button_rects(
    rect: Rect,
    title: &str,
    body: &str,
    primary: Option<&str>,
    secondary: Option<&str>,
) -> (Rect, Option<Rect>) {
    let l = empty_layout(rect, title, body, primary, secondary);
    match (l.primary, l.secondary) {
        (Some(p), s) => (p, s),
        (None, Some(s)) => (s, None),
        (None, None) => (Rect::new(rect.x, rect.y, 0.0, 0.0), None),
    }
}

/// Centred icon tile, title, wrapped body (at most 420 px wide) and up to two buttons.
pub fn empty_state(
    id: WidgetId,
    rect: Rect,
    icon: Icon,
    title: &str,
    body: &str,
    primary: Option<&str>,
    secondary: Option<&str>,
) -> EmptyStateResponse {
    let p = theme();
    let l = empty_layout(rect, title, body, primary, secondary);
    let cx = rect.x + rect.w / 2.0;
    draw_rounded_rectangle(
        cx - EMPTY_ICON_TILE / 2.0,
        l.tile_y,
        EMPTY_ICON_TILE,
        EMPTY_ICON_TILE,
        20.0,
        c(p.accent_soft),
    );
    draw_icon(
        icon,
        cx,
        l.tile_y + EMPTY_ICON_TILE / 2.0,
        34.0,
        c(p.accent_text),
    );
    let t = ellipsize(title, TextStyle::H2, rect.w);
    draw_styled(
        &t,
        cx - text_width(&t, TextStyle::H2) / 2.0,
        l.title_y,
        TextStyle::H2,
        c(p.text),
    );
    for (i, line) in l.body.iter().enumerate() {
        let w = text_width(line, TextStyle::Body);
        draw_styled(
            line,
            cx - w / 2.0,
            l.body_y + i as f32 * empty_body_pitch(),
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    let mut out = EmptyStateResponse::default();
    if let (Some(label), Some(r)) = (primary, l.primary) {
        let props = ButtonProps {
            label,
            kind: ButtonKind::Primary,
            ..ButtonProps::default()
        };
        out.primary = button(id.with("primary"), r, &props).clicked;
    }
    if let (Some(label), Some(r)) = (secondary, l.secondary) {
        let props = ButtonProps {
            label,
            kind: ButtonKind::Secondary,
            ..ButtonProps::default()
        };
        out.secondary = button(id.with("secondary"), r, &props).clicked;
    }
    out
}

// ---------------------------------------------------------------- notice

/// What a [`notice`] shows before its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoticeLead {
    Icon(Icon),
    /// A busy ring, for something that is starting.
    Spinner,
}

#[derive(Clone, Copy, Debug)]
pub struct NoticeProps<'a> {
    pub tone: ChipTone,
    pub lead: NoticeLead,
    pub title: Option<&'a str>,
    pub body: &'a str,
}

const NOTICE_PAD_X: f32 = 16.0;
const NOTICE_PAD_Y: f32 = 14.0;
const NOTICE_LEAD: f32 = 22.0;
const NOTICE_GAP: f32 = 12.0;

fn notice_text_w(w: f32) -> f32 {
    (w - 2.0 * NOTICE_PAD_X - NOTICE_LEAD - NOTICE_GAP).max(0.0)
}

fn notice_title_h(props: &NoticeProps) -> f32 {
    props
        .title
        .map_or(0.0, |_| TextStyle::BodyStrong.spec().line_height)
}

/// The height of a notice `w` wide: the title and the wrapped body between the padding.
pub fn notice_height(w: f32, props: &NoticeProps) -> f32 {
    let lines = wrap_lines(props.body, TextStyle::Small, notice_text_w(w), None).len() as f32;
    2.0 * NOTICE_PAD_Y + notice_title_h(props) + lines * TextStyle::Small.spec().line_height
}

/// A tinted, rounded message inside a page: an icon or spinner, an optional title and a
/// wrapped body. The text takes the tone's colour; a Neutral notice is a raised surface with
/// normal text.
pub fn notice(rect: Rect, props: &NoticeProps) {
    let p = theme();
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        tone_fill(props.tone),
    );
    let fg = if props.tone == ChipTone::Neutral {
        c(p.text)
    } else {
        tone_color(props.tone)
    };
    let first_line = if props.title.is_some() {
        TextStyle::BodyStrong
    } else {
        TextStyle::Small
    };
    let cx = rect.x + NOTICE_PAD_X + NOTICE_LEAD / 2.0;
    let cy = rect.y + NOTICE_PAD_Y + first_line.spec().line_height / 2.0;
    match props.lead {
        NoticeLead::Icon(icon) => draw_icon(icon, cx, cy, 20.0, fg),
        NoticeLead::Spinner => super::progress::spinner(cx, cy, NOTICE_LEAD, ChipTone::Accent),
    }
    let text_x = rect.x + NOTICE_PAD_X + NOTICE_LEAD + NOTICE_GAP;
    let text_w = notice_text_w(rect.w);
    let mut y = rect.y + NOTICE_PAD_Y;
    if let Some(title) = props.title {
        let title = ellipsize(title, TextStyle::BodyStrong, text_w);
        draw_styled(&title, text_x, y, TextStyle::BodyStrong, fg);
        y += notice_title_h(props);
    }
    crate::gfx::draw_wrapped(props.body, text_x, y, text_w, TextStyle::Small, fg, None);
}

// ---------------------------------------------------------------- key stripes

const STRIPE_KEYS: usize = 24;
const STRIPE_PAD: f32 = 24.0;
const STRIPE_GAP: f32 = 4.0;
const STRIPE_H: f32 = 84.0;
const STRIPE_FRAC: f32 = 0.47;
const STRIPE_RADIUS: f32 = 5.0;
const STRIPE_ALPHA: f32 = 0.6;

/// The tinted fill behind [`key_stripes`]: the raised surface with `tone` at 18%.
pub fn art_fill(tone: ChipTone) -> Color {
    lerp(c(theme().surface_raised), tone_color(tone), 0.18)
}

/// The keys of [`key_stripes`] in `rect` (the band): `(key, is_black)`, bottom-anchored, at most
/// 84 px tall and 47% of a shorter band.
pub fn key_stripe_rects(rect: Rect) -> Vec<(Rect, bool)> {
    let pad = STRIPE_PAD.min(rect.w / 4.0);
    let w = ((rect.w - 2.0 * pad - (STRIPE_KEYS - 1) as f32 * STRIPE_GAP) / STRIPE_KEYS as f32)
        .max(0.0);
    let h = (rect.h * STRIPE_FRAC).min(STRIPE_H);
    (0..STRIPE_KEYS)
        .map(|i| {
            let x = rect.x + pad + i as f32 * (w + STRIPE_GAP);
            (
                Rect::new(x, rect.bottom() - h, w, h),
                [1, 3, 6, 8, 10].contains(&(i % 12)),
            )
        })
        .collect()
}

/// Course art: a row of piano-key stripes along the bottom of `rect`, tinted by `tone`. The
/// caller paints the band itself (see [`art_fill`]) and clips its corners.
pub fn key_stripes(rect: Rect, tone: ChipTone) {
    let p = theme();
    let (white, black) = if theme_kind() == ThemeKind::Light {
        (p.surface, p.text)
    } else {
        (p.text, p.bg)
    };
    let tint = tone_color(tone);
    let white = with_alpha(lerp(c(white), tint, 0.12), STRIPE_ALPHA);
    let black = with_alpha(lerp(c(black), tint, 0.2), STRIPE_ALPHA);
    for (key, is_black) in key_stripe_rects(rect) {
        let r = STRIPE_RADIUS;
        draw_rounded_rectangle_corners(
            key.x,
            key.y,
            key.w,
            key.h,
            [0.0, 0.0, r, r],
            if is_black { black } else { white },
        );
    }
}

// ---------------------------------------------------------------- keys highlight

/// A black key sits after these white keys of an octave (C, D, F, G, A).
const HIGHLIGHT_BLACK_AFTER: [usize; 5] = [0, 1, 3, 4, 5];
const HIGHLIGHT_BLACK_W: f32 = 0.6;
const HIGHLIGHT_BLACK_H: f32 = 0.62;
const HIGHLIGHT_KEY_RADIUS: f32 = 6.0;
const HIGHLIGHT_BLACK_RADIUS: f32 = 4.0;

/// The keys of [`keys_highlight`] in `rect`: `n` white keys starting on a C, then the black
/// keys over them, as `(key, is_black)`. A 1 px frame is left around the keys.
pub fn keys_highlight_rects(rect: Rect, n: usize) -> Vec<(Rect, bool)> {
    if n == 0 {
        return Vec::new();
    }
    let inner = rect.inset(1.0);
    let kw = inner.w / n as f32;
    let mut keys: Vec<(Rect, bool)> = (0..n)
        .map(|i| {
            (
                Rect::new(inner.x + i as f32 * kw, inner.y, kw, inner.h),
                false,
            )
        })
        .collect();
    let bw = kw * HIGHLIGHT_BLACK_W;
    for i in (0..n.saturating_sub(1)).filter(|i| HIGHLIGHT_BLACK_AFTER.contains(&(i % 7))) {
        let cx = inner.x + (i + 1) as f32 * kw;
        keys.push((
            Rect::new(cx - bw / 2.0, inner.y, bw, inner.h * HIGHLIGHT_BLACK_H),
            true,
        ));
    }
    keys
}

/// A piano keyboard of `n` white keys starting on a C, with white key `lit` (0-based) in the
/// accent and `label` on it: "where is C4".
pub fn keys_highlight(rect: Rect, n: usize, lit: usize, label: &str) {
    let p = theme();
    let (white, black) = if theme_kind() == ThemeKind::Light {
        (p.surface, p.text)
    } else {
        (p.text, p.bg)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, 10.0, c(p.border));
    for (i, (key, is_black)) in keys_highlight_rects(rect, n).into_iter().enumerate() {
        let r = if is_black {
            HIGHLIGHT_BLACK_RADIUS
        } else {
            HIGHLIGHT_KEY_RADIUS
        };
        let fill = if is_black {
            c(black)
        } else if i == lit {
            c(p.accent)
        } else {
            c(white)
        };
        let w = if is_black {
            key.w
        } else {
            (key.w - 1.0).max(0.0)
        };
        draw_rounded_rectangle_corners(key.x, key.y, w, key.h, [0.0, 0.0, r, r], fill);
    }
    if let Some((key, _)) = keys_highlight_rects(rect, n).get(lit).filter(|_| lit < n) {
        let style = TextStyle::Caption;
        let x = key.x + (key.w - text_width(label, style)) / 2.0;
        draw_styled(
            label,
            x,
            key.bottom() - 8.0 - style.spec().line_height,
            style,
            c(p.on_accent),
        );
    }
}

// ---------------------------------------------------------------- skeleton

/// Skeleton opacity at `now` seconds: 0.55..=1.0, once per second; 1.0 when reduce motion is on.
pub fn skeleton_alpha(now: f64) -> f32 {
    if reduce_motion() {
        return 1.0;
    }
    0.775 + 0.225 * (TAU * now.rem_euclid(1.0) as f32).cos()
}

/// A loading row: a tile and two text bars. `widths` are fractions (0..=1) of the text column.
pub fn skeleton_row(rect: Rect, widths: (f32, f32)) {
    let p = theme();
    let a = skeleton_alpha(input::now());
    let tile = Rect::new(rect.x, rect.y + (rect.h - TILE) / 2.0, TILE, TILE);
    draw_rounded_rectangle(
        tile.x,
        tile.y,
        tile.w,
        tile.h,
        10.0,
        with_alpha(c(p.surface_hover), a),
    );
    let x = tile.right() + ROW_GAP;
    let w = (rect.right() - x).max(0.0);
    let y = rect.y + (rect.h - (16.0 + 8.0 + 12.0)) / 2.0;
    draw_rounded_rectangle(
        x,
        y,
        w * widths.0.clamp(0.0, 1.0),
        16.0,
        6.0,
        with_alpha(c(p.surface_hover), a),
    );
    draw_rounded_rectangle(
        x,
        y + 24.0,
        w * widths.1.clamp(0.0, 1.0),
        12.0,
        6.0,
        with_alpha(c(p.surface_raised), a),
    );
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::*;
    use crate::gfx::{KeyCode, text_width};
    use crate::ui::kit::FrameInput;
    use crate::ui::layout::Rect;
    use crate::ui::theme::{with_reduce_motion, with_theme};
    use neothesia_core::design::studio::{TextStyle, ThemeKind, shadow};

    /// The bounds of the shapes `draw` paints in a headless frame (1:1 at the virtual width).
    fn painted(kind: ThemeKind, draw: impl Fn()) -> Vec<egui::Rect> {
        use crate::gfx;
        crate::ui::kit::reset();
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H),
            )),
            ..Default::default()
        };
        let mut out = with_theme(kind, || {
            ctx.run_ui(raw, |ui| {
                gfx::begin_frame(ui.ctx());
                gfx::set_virtual_camera(gfx::VIRTUAL_W);
                crate::ui::kit::begin_frame_with(FrameInput::default());
                draw();
                crate::ui::kit::end_frame();
                gfx::end_frame();
            })
        });
        crate::ui::kit::reset();
        out.textures_delta.clear();
        out.shapes
            .iter()
            .map(|s| s.shape.visual_bounding_rect())
            .collect()
    }

    #[test]
    fn the_logo_mark_is_three_bars_inside_its_square_and_scales_with_the_size() {
        let (x, y) = (100.0, 60.0);
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            let heights: Vec<f32> = [26.0, 52.0]
                .into_iter()
                .map(|size| {
                    let bars = painted(kind, || logo_mark(x, y, size));
                    assert_eq!(bars.len(), 3, "{kind:?} {size}");
                    for b in &bars {
                        assert!(
                            b.min.x >= x - 0.5
                                && b.max.x <= x + size + 0.5
                                && b.min.y >= y - 0.5
                                && b.max.y <= y + size + 0.5,
                            "{kind:?} {size}: {b:?} leaves the square"
                        );
                    }
                    bars.iter().map(|b| b.height()).fold(0.0, f32::max)
                })
                .collect();
            assert!(
                (heights[1] / heights[0] - 2.0).abs() < 0.05,
                "{kind:?}: {heights:?}"
            );
        }
    }

    #[test]
    fn a_key_cap_is_as_wide_as_its_label_and_as_tall_as_a_line() {
        let r = kbd((10.0, 20.0), "Space");
        assert_eq!((r.x, r.y, r.h), (10.0, 20.0, KBD_H));
        assert_eq!(r.w, kbd_width("Space"));
        assert!(kbd_width("\u{2318} \u{21e7} Z") > kbd_width("Z"));
        assert!(KBD_H >= TextStyle::Caption.spec().line_height);
    }

    #[test]
    fn a_notice_grows_with_its_title_and_wrapped_body_and_paints_inside_its_rect() {
        let short = NoticeProps {
            tone: ChipTone::Info,
            lead: NoticeLead::Icon(Icon::Info),
            title: None,
            body: "One line.",
        };
        let long = NoticeProps {
            body: "A much longer message that has to wrap onto several lines in a narrow notice, again and again.",
            ..short
        };
        let titled = NoticeProps {
            title: Some("Microphone unavailable"),
            ..short
        };
        let line = TextStyle::Small.spec().line_height;
        assert_eq!(notice_height(600.0, &short), 28.0 + line);
        assert!(notice_height(300.0, &long) >= notice_height(300.0, &short) + 2.0 * line);
        assert_eq!(
            notice_height(600.0, &titled),
            notice_height(600.0, &short) + TextStyle::BodyStrong.spec().line_height
        );
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for props in [
                short,
                long,
                titled,
                NoticeProps {
                    lead: NoticeLead::Spinner,
                    tone: ChipTone::Neutral,
                    ..short
                },
            ] {
                let r = Rect::new(40.0, 30.0, 300.0, notice_height(300.0, &props));
                let shapes = painted(kind, || notice(r, &props));
                assert!(
                    shapes.len() >= 3,
                    "{kind:?}: a tinted panel, a lead and text"
                );
                for s in &shapes {
                    assert!(
                        s.min.x >= r.x - 1.0
                            && s.max.x <= r.right() + 1.0
                            && s.min.y >= r.y - 1.0
                            && s.max.y <= r.bottom() + 1.0,
                        "{kind:?}: {s:?} leaves {r:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn icon_pill_is_44px_and_the_icon_widens_it() {
        assert!(ICON_PILL_H >= 44.0);
        let w = icon_pill_width("12-day streak", false);
        assert_eq!(icon_pill_width("12-day streak", true), w + 28.0);
        let p = crate::ui::theme::theme();
        let mut rect = Rect::new(0.0, 0.0, 0.0, 0.0);
        let mut clicked = false;
        let run = |input, rect: &mut Rect, clicked: &mut bool| {
            frame(input, || {
                let (r, res) = icon_pill(
                    Some(WidgetId::new("t").with("pill")),
                    (10.0, 10.0),
                    "Following 6",
                    None,
                    c(p.surface_raised),
                    c(p.text),
                );
                *rect = r;
                *clicked |= res.clicked;
            });
        };
        crate::ui::kit::reset();
        run(press(20.0, 30.0), &mut rect, &mut clicked);
        run(release(20.0, 30.0), &mut rect, &mut clicked);
        assert!(clicked);
        assert_eq!(
            (rect.h, rect.w),
            (ICON_PILL_H, icon_pill_width("Following 6", false))
        );
        crate::ui::kit::reset();
    }

    #[test]
    fn pill_is_uncapped_until_max_w() {
        let text = "New personal best \u{b7} +4 pts and a good deal more besides";
        assert!(pill_width(text, true, 1000.0) > CHIP_MAX_W);
        assert_eq!(pill_width(text, true, 300.0), 300.0);
        assert!(pill_width("OK", false, 300.0) < pill_width("OK", true, 300.0));
    }

    #[test]
    fn chip_long_label_ellipsized_and_width_capped() {
        let long = "A very long chip label that goes on and on and on and on and on";
        let w = chip_width(long, true);
        assert!(w <= CHIP_MAX_W, "{w}");
        let shown = chip_label(long, true);
        assert!(shown.ends_with('\u{2026}'));
        assert!(chip_width("OK", false) < chip_width("OK", true));
        assert!(chip_width("OK", false) < 100.0);
    }

    #[test]
    fn badge_caps_at_99_plus() {
        assert_eq!(badge_text(3), "3");
        assert_eq!(badge_text(99), "99");
        assert_eq!(badge_text(100), "99+");
        assert_eq!(badge_text(4000), "99+");
        assert!(badge_width(100) >= badge_width(3));
        assert!(badge_width(3) >= 28.0);
    }

    #[test]
    fn list_row_title_ellipsized() {
        let rect = Rect::new(0.0, 0.0, 420.0, 64.0);
        let props = ListRowProps {
            title: "Prelude in C major, BWV 846 \u{2014} The Well-Tempered Clavier",
            trailing: Some("87 %"),
            leading: Leading::Initial('P', 1),
            ..ListRowProps::default()
        };
        let lay = row_layout(rect, &props);
        let shown = row_title(&props, lay.text_w);
        assert!(shown.ends_with('\u{2026}'));
        assert!(text_width(&shown, TextStyle::BodyStrong) <= lay.text_w);
        assert!(lay.text_x + lay.text_w <= rect.right());
    }

    #[test]
    fn empty_state_buttons_report_clicks() {
        let id = WidgetId::new("empty");
        let r = Rect::new(0.0, 0.0, 800.0, 500.0);
        let draw = || {
            empty_state(
                id,
                r,
                Icon::Folder,
                "No songs yet",
                "Add a folder.",
                Some("Add folder"),
                Some("Use included songs"),
            )
        };
        let (pb, sb) = empty_button_rects(
            r,
            "No songs yet",
            "Add a folder.",
            Some("Add folder"),
            Some("Use included songs"),
        );
        let (px, py) = (pb.x + 5.0, pb.y + 5.0);
        let (sx, sy) = (sb.unwrap().x + 5.0, sb.unwrap().y + 5.0);
        let mut got = EmptyStateResponse::default();
        frame(at(px, py), || {
            draw();
        });
        frame(press(px, py), || {
            draw();
        });
        frame(release(px, py), || got = draw());
        assert!(got.primary && !got.secondary);
        frame(at(sx, sy), || {
            draw();
        });
        frame(press(sx, sy), || {
            draw();
        });
        frame(release(sx, sy), || got = draw());
        assert!(got.secondary && !got.primary);
    }

    #[test]
    fn empty_state_text_does_not_overlap_at_any_text_size() {
        let r = Rect::new(0.0, 0.0, 700.0, 520.0);
        let body = "Add a folder with MIDI files, or use the songs that come with the app, and they will show up here.";
        for pct in [100, 115, 130] {
            let texts = drawn_at_scale(pct, || {
                empty_state(
                    WidgetId::new("e"),
                    r,
                    Icon::Folder,
                    "No songs yet",
                    body,
                    Some("Add folder"),
                    Some("Use included songs"),
                );
            });
            assert_no_problems(&format!("{pct}%"), texts_overlapping(&texts));
            assert_no_problems(&format!("{pct}%"), texts_cut(&texts, &[]));
            let title = texts.iter().find(|t| t.text == "No songs yet").unwrap();
            let first = texts
                .iter()
                .find(|t| body.starts_with(t.text.as_str()))
                .unwrap();
            assert!(
                first.y >= title.y + title.h - 0.6,
                "{pct}%: body starts inside the title"
            );
            assert_no_problems(
                &format!("{pct}%"),
                texts_crossing(&texts, &[("empty state", r)]),
            );
        }
    }

    #[test]
    fn card_shadow_only_on_light() {
        assert_eq!(card_shadow(ThemeKind::Light), Some(shadow::CARD_LIGHT));
        assert_eq!(card_shadow(ThemeKind::Dark), None);
        assert_eq!(card_shadow(ThemeKind::HighContrast), None);
        with_theme(ThemeKind::Light, || {
            paint_card(Rect::new(0.0, 0.0, 100.0, 80.0), true)
        });
    }

    #[test]
    fn skeleton_pulses_unless_reduce_motion() {
        assert!((skeleton_alpha(0.0) - 1.0).abs() < 1e-3);
        assert!((skeleton_alpha(0.5) - 0.55).abs() < 1e-3);
        with_reduce_motion(true, || assert_eq!(skeleton_alpha(0.5), 1.0));
    }

    #[test]
    fn keys_highlight_has_two_octaves_of_white_and_black_keys() {
        let rect = Rect::new(10.0, 20.0, 522.0, 120.0);
        let keys = keys_highlight_rects(rect, 14);
        assert_eq!(keys.iter().filter(|(_, black)| !*black).count(), 14);
        assert_eq!(keys.iter().filter(|(_, black)| *black).count(), 10);
        let (kw, black_h) = (keys[0].0.w, keys[0].0.h * 0.62);
        for (k, is_black) in &keys {
            assert!(k.x >= rect.x && k.right() <= rect.right() && k.bottom() <= rect.bottom());
            assert_eq!(*is_black, k.h < keys[0].0.h);
        }
        // The first black key is centred on the line between C and D, and is 62 % tall.
        let first_black = keys.iter().find(|(_, b)| *b).unwrap().0;
        assert!((first_black.x + first_black.w / 2.0 - (keys[1].0.x)).abs() < 0.01);
        assert!((first_black.h - black_h).abs() < 0.01 && (first_black.w - kw * 0.6).abs() < 0.01);
        assert!(keys_highlight_rects(rect, 0).is_empty());
        // Drawing, with the lit key out of range or not, never panics.
        keys_highlight(rect, 14, 7, "C4");
        keys_highlight(rect, 14, 99, "C4");
    }

    #[test]
    fn key_stripes_are_24_keys_inside_the_band() {
        let band = Rect::new(10.0, 20.0, 400.0, 180.0);
        let keys = key_stripe_rects(band);
        assert_eq!(keys.len(), 24);
        assert_eq!(keys.iter().filter(|(_, black)| *black).count(), 10);
        for (k, _) in &keys {
            assert!(
                k.x >= band.x + 24.0 - 0.01 && k.right() <= band.right() - 24.0 + 0.01,
                "{k:?}"
            );
            assert_eq!((k.h, k.bottom()), (84.0, band.bottom()));
        }
        assert!(
            keys.windows(2)
                .all(|w| (w[1].0.x - w[0].0.right() - 4.0).abs() < 0.01)
        );
        // A short band scales the keys down (56 px on a 120 px band).
        assert!((key_stripe_rects(Rect::new(0.0, 0.0, 400.0, 120.0))[0].0.h - 56.4).abs() < 0.01);
        // Drawing needs no frame to be a no-op and never panics.
        key_stripes(band, ChipTone::Info);
    }

    #[test]
    fn tone_colors_follow_tokens() {
        use crate::ui::theme::{c, theme};
        assert_eq!(tone_color(ChipTone::Success), c(theme().success));
        assert_eq!(tone_color(ChipTone::Accent), c(theme().accent_text));
        assert_eq!(tone_color(ChipTone::Neutral), c(theme().text_muted));
    }

    #[test]
    fn a_dashed_outline_is_closed_and_stays_inside_its_rect() {
        let r = Rect::new(10.0, 20.0, 300.0, 200.0);
        let points = super::rounded_outline(r, 24.0);
        assert_eq!(points.first(), points.last());
        for (x, y) in points {
            assert!(x >= r.x - 0.01 && x <= r.right() + 0.01);
            assert!(y >= r.y - 0.01 && y <= r.bottom() + 0.01);
        }
        // Drawing it ends (the walk advances along every side and corner).
        super::paint_dashed_rect(r, 24.0, 2.0, crate::gfx::WHITE);
    }

    #[test]
    fn initials_of_nicknames() {
        assert_eq!(initials("PianoFox"), "PI");
        assert_eq!(initials("moonlit_keys"), "MK");
        assert_eq!(initials("a"), "A");
        assert_eq!(initials(""), "");
    }

    #[test]
    fn initials_grow_with_the_avatar_and_fit_two_letters() {
        let size = |d: f32| initials_style(d).spec().size;
        let diameters = [
            28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 64.0, 84.0, 100.0, 104.0, 144.0,
        ];
        let mut last = 0.0;
        for d in diameters {
            assert!(
                size(d) >= TextStyle::Caption.spec().size,
                "{d}: never below Caption"
            );
            assert!(size(d) >= last, "{d}: grows with the diameter");
            last = size(d);
        }
        assert_eq!(initials_style(40.0), TextStyle::Caption);
        assert_eq!(initials_style(48.0), TextStyle::BodyStrong);
        assert_eq!(initials_style(84.0), TextStyle::H2);
        assert_eq!(initials_style(144.0), TextStyle::Display);
        // Two letters stay whole at the sizes the app draws, never below Caption.
        for (d, text) in [
            (32.0, "MK"),
            (36.0, "VE"),
            (40.0, "MK"),
            (44.0, "MK"),
            (48.0, "MW"),
            (84.0, "MW"),
            (104.0, "VE"),
            (144.0, "VE"),
        ] {
            let (style, shown) = fit_initials(text, d);
            assert_eq!(shown, text, "{d}: {text} stays whole");
            assert!(style.spec().size >= TextStyle::Caption.spec().size);
            assert!(style.spec().size <= initials_style(d).spec().size);
        }
        // The nominal style is used when it fits.
        assert_eq!(fit_initials("VE", 144.0).0, TextStyle::Display);
        assert_eq!(fit_initials("VE", 40.0).0, TextStyle::Caption);
        // Too narrow even for Caption: the first letter alone, never "…".
        assert_eq!(
            fit_initials("WWWW", 32.0),
            (TextStyle::Caption, Cow::Borrowed("W"))
        );
    }

    #[test]
    fn initials_never_show_an_ellipsis_at_any_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        for pct in [100, 115, 130] {
            with_text_scale(pct, || {
                for d in [28.0, 32.0, 36.0, 40.0, 44.0, 48.0, 84.0, 104.0, 144.0] {
                    for text in ["WM", "MW", "VE", "MK"] {
                        let (_, shown) = fit_initials(text, d);
                        assert!(
                            !shown.contains('\u{2026}'),
                            "{pct}% d={d}: {text} shows {shown}"
                        );
                        assert!(
                            text.starts_with(&*shown),
                            "{pct}% d={d}: {shown} is not the start of {text}"
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn nickname_palette_index_is_the_byte_sum() {
        assert_eq!(nickname_palette_index("PianoFox"), 804);
        assert_eq!(nickname_palette_index(""), 0);
        assert_eq!(
            nickname_palette_index("PianoFox"),
            nickname_palette_index("PianoFox")
        );
    }

    fn picker_run(input: FrameInput, value: &mut u8, of: u8) -> Response {
        let mut res = Response::default();
        frame(input, || {
            res = star_picker(
                WidgetId::new("t").with("stars"),
                Rect::new(100.0, 100.0, 44.0 * of as f32, 44.0),
                value,
                of,
                true,
            );
        });
        res
    }

    #[test]
    fn star_picker_click_sets_the_value() {
        crate::ui::kit::reset();
        let mut v = 0u8;
        picker_run(FrameInput::default(), &mut v, 5);
        // Star 3 spans x 188..232.
        picker_run(press(210.0, 120.0), &mut v, 5);
        let res = picker_run(release(210.0, 120.0), &mut v, 5);
        assert_eq!(v, 3);
        assert!(res.clicked, "the value changed");
        crate::ui::kit::reset();
    }

    #[test]
    fn star_picker_arrows_clamp_and_need_focus() {
        crate::ui::kit::reset();
        let id = WidgetId::new("t").with("stars");
        let mut v = 5u8;
        picker_run(FrameInput::default(), &mut v, 5);
        picker_run(keys(&[KeyCode::Right]), &mut v, 5);
        assert_eq!(v, 5, "unfocused: no change");
        crate::ui::kit::focus(id);
        picker_run(FrameInput::default(), &mut v, 5);
        picker_run(keys(&[KeyCode::Right]), &mut v, 5);
        assert_eq!(v, 5, "Right from 5 stays 5");
        picker_run(keys(&[KeyCode::Left]), &mut v, 5);
        assert_eq!(v, 4);
        v = 1;
        picker_run(keys(&[KeyCode::Left]), &mut v, 5);
        assert_eq!(v, 1, "Left from 1 stays 1");
        crate::ui::kit::reset();
    }

    #[test]
    fn star_picker_stars_are_at_least_44px_wide() {
        let cells = picker_cells(Rect::new(0.0, 0.0, 100.0, 44.0), 5);
        assert!(cells.iter().all(|r| r.w >= 44.0));
        let wide = picker_cells(Rect::new(0.0, 0.0, 500.0, 44.0), 5);
        assert_eq!(wide[0].w, 100.0);
    }

    #[test]
    fn level_segments_colour_by_threshold() {
        use MeterTone::*;
        let at_half = level_segments(0.5);
        assert!(at_half[..10].iter().all(|t| *t == Success));
        assert!(at_half[10..].iter().all(|t| *t == Track));
        let loud = level_segments(0.8);
        assert!(loud[..11].iter().all(|t| *t == Success), "up to 55 %");
        assert!(loud[11..14].iter().all(|t| *t == Warning), "up to 70 %");
        assert!(loud[14..16].iter().all(|t| *t == Danger), "lit above 70 %");
        assert!(loud[16..].iter().all(|t| *t == Track));
        assert!(level_segments(0.0).iter().all(|t| *t == Track));
        assert!(
            level_segments(2.0).iter().all(|t| *t != Track),
            "clamped to 1"
        );
        assert!(level_segments(f32::NAN).iter().all(|t| *t == Track));
    }
}
