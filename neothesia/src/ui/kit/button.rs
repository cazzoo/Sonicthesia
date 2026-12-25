//! Buttons: primary, secondary, ghost and danger, in three sizes, plus icon and play buttons.

use std::f32::consts::TAU;

use neothesia_core::design::studio::{
    Rgba, TextStyle, contrast_ratio, motion, radius, size, space,
};

use super::anim::tween;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{Response, Visual, interact, paint_focus_ring};
use crate::gfx::{
    Color, WHITE, draw_arc, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled,
    ellipsize, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, theme};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    /// Text in the accent-text tone with no background; the hover fills softly.
    Link,
    /// A Link in the info tone, for links on an info-tinted surface (the Score's lesson tip).
    InfoLink,
    Danger,
    /// A Secondary button whose label is in the danger tone: the entry point of a
    /// destructive flow that then asks to confirm.
    DangerOutline,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ButtonSize {
    Large,
    Medium,
    Small,
}

impl ButtonSize {
    pub fn height(self) -> f32 {
        match self {
            ButtonSize::Large => size::CONTROL_PRIMARY,
            ButtonSize::Medium => size::CONTROL,
            ButtonSize::Small => size::CONTROL_COMPACT,
        }
    }

    fn text_style(self) -> TextStyle {
        match self {
            ButtonSize::Small => TextStyle::Small,
            _ => TextStyle::BodyStrong,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ButtonProps<'a> {
    pub label: &'a str,
    pub kind: ButtonKind,
    pub size: ButtonSize,
    pub icon: Option<Icon>,
    /// A second line in Caption under the label; give the button a taller rect (72 px).
    pub sub_label: Option<&'a str>,
    pub loading: bool,
    pub enabled: bool,
}

impl Default for ButtonProps<'_> {
    fn default() -> Self {
        ButtonProps {
            label: "",
            kind: ButtonKind::Primary,
            size: ButtonSize::Medium,
            icon: None,
            sub_label: None,
            loading: false,
            enabled: true,
        }
    }
}

const PAD_X: f32 = 20.0;
const ICON_GAP: f32 = 10.0;
const ICON_SIZE: f32 = 20.0;
const DISABLED_ALPHA: f32 = 0.4;

/// Pressed buttons darken a little, like the mockup's `brightness(.92)`.
const PRESS_BRIGHTNESS: f32 = 0.92;

pub(crate) fn lerp(a: Color, b: Color, t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::new(
        a.r + (b.r - a.r) * t,
        a.g + (b.g - a.g) * t,
        a.b + (b.b - a.b) * t,
        a.a + (b.a - a.a) * t,
    )
}

pub(crate) fn with_alpha(col: Color, k: f32) -> Color {
    Color::new(col.r, col.g, col.b, col.a * k)
}

fn darken(col: Color, k: f32) -> Color {
    Color::new(col.r * k, col.g * k, col.b * k, col.a)
}

/// The text colour on a danger button: `on_accent`, or `bg` when that is too faint on
/// `danger` (WCAG 4.5:1).
pub fn danger_text() -> Rgba {
    let p = theme();
    if contrast_ratio(p.on_accent, p.danger) >= 4.5 {
        p.on_accent
    } else {
        p.bg
    }
}

/// Width of a button with this label and icon (or spinner).
pub fn button_width(props: &ButtonProps) -> f32 {
    let icon = if props.icon.is_some() || props.loading {
        ICON_SIZE + ICON_GAP
    } else {
        0.0
    };
    let sub = props
        .sub_label
        .map_or(0.0, |s| text_width(s, TextStyle::Caption));
    2.0 * PAD_X + icon + text_width(props.label, props.size.text_style()).max(sub)
}

#[cfg(test)]
pub(crate) fn kind_colors_for_test(kind: ButtonKind) -> (Color, Option<Color>, Color) {
    kind_colors(kind, 0.0)
}

/// Background, optional outline and foreground of a kind at `hover` (0..=1).
fn kind_colors(kind: ButtonKind, hover: f32) -> (Color, Option<Color>, Color) {
    let p = theme();
    match kind {
        ButtonKind::Primary => (
            lerp(c(p.accent), c(p.accent_hover), hover),
            None,
            c(p.on_accent),
        ),
        ButtonKind::Secondary => (
            with_alpha(c(p.surface_hover), hover),
            Some(c(p.border)),
            c(p.text),
        ),
        ButtonKind::Ghost => (with_alpha(c(p.surface_hover), hover), None, c(p.text)),
        ButtonKind::Link => (
            with_alpha(c(p.surface_hover), hover),
            None,
            c(p.accent_text),
        ),
        ButtonKind::InfoLink => (with_alpha(c(p.surface_hover), hover), None, c(p.info)),
        ButtonKind::Danger => (
            lerp(c(p.danger), WHITE, 0.2 * hover),
            None,
            c(danger_text()),
        ),
        ButtonKind::DangerOutline => (
            with_alpha(c(p.surface_hover), hover),
            Some(c(p.border)),
            c(p.danger),
        ),
    }
}

/// `rect` scaled around its centre for a press of depth `press` (0..=1).
fn pressed_rect(rect: Rect, press: f32) -> Rect {
    let k = 1.0 - (1.0 - motion::PRESS_SCALE) * press;
    rect.centered(rect.w * k, rect.h * k)
}

/// Fill, outline and focus ring of a button-like shape; returns the foreground colour and
/// the (pressed-scaled) rect to put content in.
fn paint_shape(
    rect: Rect,
    visual: Visual,
    press: f32,
    kind: ButtonKind,
    corner: f32,
) -> (Rect, Color) {
    let alpha = if visual.disabled { DISABLED_ALPHA } else { 1.0 };
    let (bg, outline, fg) = kind_colors(kind, if visual.disabled { 0.0 } else { visual.hover });
    let shade = 1.0 - (1.0 - PRESS_BRIGHTNESS) * press;
    let r = pressed_rect(rect, press);
    let bg = with_alpha(darken(bg, shade), alpha);
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, corner, bg);
    if let Some(o) = outline {
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, corner, 1.0, with_alpha(o, alpha));
    }
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, corner, c(theme().surface));
    }
    (r, with_alpha(fg, alpha))
}

fn paint_spinner(cx: f32, cy: f32, color: Color) {
    let start = if reduce_motion() {
        0.0
    } else {
        TAU * ((input::now() % 0.8) / 0.8) as f32
    };
    draw_arc(cx, cy, ICON_SIZE / 2.0 - 2.0, start, TAU * 0.75, 3.0, color);
}

/// A label over a Caption line, left-aligned inside the button.
fn paint_two_lines(r: Rect, max_w: f32, fg: Color, style: TextStyle, label: &str, sub: &str) {
    let (top, bottom) = (
        style.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let y = r.y + (r.h - top - bottom) / 2.0;
    draw_styled(&ellipsize(label, style, max_w), r.x + PAD_X, y, style, fg);
    draw_styled(
        &ellipsize(sub, TextStyle::Caption, max_w),
        r.x + PAD_X,
        y + top,
        TextStyle::Caption,
        with_alpha(fg, 0.8),
    );
}

/// Float noise in `button_width` must not cost a fitting label its last letters.
const LABEL_SLACK: f32 = 0.5;

/// The label as drawn in a button `w` wide.
pub(crate) fn drawn_label<'a>(props: &ButtonProps<'a>, w: f32) -> std::borrow::Cow<'a, str> {
    let lead_w = if props.loading || props.icon.is_some() {
        ICON_SIZE + ICON_GAP
    } else {
        0.0
    };
    ellipsize(
        props.label,
        props.size.text_style(),
        (w - 2.0 * PAD_X - lead_w).max(0.0) + LABEL_SLACK,
    )
}

fn paint_with_press(rect: Rect, visual: Visual, press: f32, props: &ButtonProps) {
    let (r, fg) = paint_shape(rect, visual, press, props.kind, radius::CONTROL);
    let style = props.size.text_style();
    if let Some(sub) = props.sub_label {
        paint_two_lines(
            r,
            (rect.w - 2.0 * PAD_X).max(0.0) + LABEL_SLACK,
            fg,
            style,
            props.label,
            sub,
        );
        return;
    }
    let lead = props.loading || props.icon.is_some();
    let lead_w = if lead { ICON_SIZE + ICON_GAP } else { 0.0 };
    // Measured on the unpressed rect: the press scale must not truncate the label.
    let label = drawn_label(props, rect.w);
    let content_w = lead_w + text_width(&label, style);
    let x = r.x + (r.w - content_w) / 2.0;
    let cy = r.y + r.h / 2.0;
    if props.loading {
        paint_spinner(x + ICON_SIZE / 2.0, cy, fg);
    } else if let Some(icon) = props.icon {
        draw_icon(icon, x + ICON_SIZE / 2.0, cy, ICON_SIZE, fg);
    }
    draw_styled(
        &label,
        x + lead_w,
        cy - style.spec().line_height / 2.0,
        style,
        fg,
    );
}

/// The width a text line of a [`link_lines`] link of width `w` can use.
pub fn link_lines_text_w(w: f32) -> f32 {
    (w - 2.0 * PAD_X).max(0.0)
}

/// How far a [`link_lines`] link's text starts from the left edge of its box.
pub const LINK_LINES_INSET: f32 = PAD_X;

/// The height of a link of `n` lines of Small text: a compact control, or taller for more lines.
pub fn link_lines_height(n: usize) -> f32 {
    size::CONTROL_COMPACT.max(n as f32 * TextStyle::Small.spec().line_height + 2.0 * space::S4)
}

/// A link of Small text that wraps over several lines, `lines` as the caller has wrapped them to
/// [`link_lines_text_w`]. The whole `rect` is its hit area, hover fill and focus ring.
pub fn link_lines(id: WidgetId, rect: Rect, kind: ButtonKind, lines: &[String]) -> Response {
    let res = interact(id, rect, true, true);
    let press = tween(
        id.with("press"),
        res.visual.pressed as u32 as f32,
        motion::PRESS_MS,
    );
    let (r, fg) = paint_shape(rect, res.visual, press, kind, radius::CONTROL);
    let line_h = TextStyle::Small.spec().line_height;
    let y = r.y + (r.h - lines.len() as f32 * line_h) / 2.0;
    for (i, line) in lines.iter().enumerate() {
        draw_styled(
            line,
            r.x + PAD_X,
            y + i as f32 * line_h,
            TextStyle::Small,
            fg,
        );
    }
    res
}

/// Draw a button in the given visual state (the paint-only half of [`button`]).
pub fn paint_button(rect: Rect, props: &ButtonProps, visual: Visual) {
    paint_with_press(rect, visual, if visual.pressed { 1.0 } else { 0.0 }, props);
}

/// `rect` grown around its centre to at least the minimum hit area.
pub(super) fn hit_rect(rect: Rect) -> Rect {
    let (w, h) = (rect.w.max(size::HIT_MIN), rect.h.max(size::HIT_MIN));
    Rect::new(
        rect.x + (rect.w - w) / 2.0,
        rect.y + (rect.h - h) / 2.0,
        w,
        h,
    )
}

/// An interactive button. A loading or disabled button ignores clicks; a loading one keeps
/// keyboard focus, a disabled one is skipped by focus.
pub fn button(id: WidgetId, rect: Rect, props: &ButtonProps) -> Response {
    // A loading button stays registered (a focused one keeps keyboard focus) but acts dead.
    let mut res = interact(id, rect, props.enabled, true);
    res.visual.disabled = !props.enabled;
    if props.loading {
        res.clicked = false;
        res.visual.hover = 0.0;
        res.visual.pressed = false;
    }
    let press = tween(
        id.with("press"),
        res.visual.pressed as u32 as f32,
        motion::PRESS_MS,
    );
    paint_with_press(rect, res.visual, press, props);
    res
}

/// A square button with an icon. `label` names it for tooltips and screen readers. A
/// disabled one draws at 40% and ignores input.
pub fn icon_button(
    id: WidgetId,
    rect: Rect,
    icon: Icon,
    _label: &str,
    kind: ButtonKind,
    enabled: bool,
) -> Response {
    let mut res = interact(id, hit_rect(rect), enabled, true);
    res.visual.disabled = !enabled;
    let press = tween(
        id.with("press"),
        res.visual.pressed as u32 as f32,
        motion::PRESS_MS,
    );
    paint_icon_button_with_press(rect, res.visual, press, icon, kind);
    res
}

/// An icon button in a given visual state (the paint-only half of [`icon_button`]).
pub fn paint_icon_button(rect: Rect, icon: Icon, kind: ButtonKind, visual: Visual) {
    paint_icon_button_with_press(
        rect,
        visual,
        if visual.pressed { 1.0 } else { 0.0 },
        icon,
        kind,
    );
}

fn paint_icon_button_with_press(
    rect: Rect,
    visual: Visual,
    press: f32,
    icon: Icon,
    kind: ButtonKind,
) {
    let (r, fg) = paint_shape(rect, visual, press, kind, radius::CONTROL);
    draw_icon(icon, r.x + r.w / 2.0, r.y + r.h / 2.0, 22.0, fg);
}

/// A round amber play button centred at (`cx`, `cy`).
pub fn play_button(id: WidgetId, cx: f32, cy: f32, diameter: f32) -> Response {
    let rect = Rect::new(cx - diameter / 2.0, cy - diameter / 2.0, diameter, diameter);
    let res = interact(id, hit_rect(rect), true, true);
    let press = tween(
        id.with("press"),
        res.visual.pressed as u32 as f32,
        motion::PRESS_MS,
    );
    paint_play_with_press(rect, res.visual, press, false);
    res
}

/// A play button centred at (`cx`, `cy`) in a given visual state (the paint-only half of
/// [`play_button`]); it shows Pause while `playing`.
pub fn paint_play_button(cx: f32, cy: f32, diameter: f32, playing: bool, visual: Visual) {
    let rect = Rect::new(cx - diameter / 2.0, cy - diameter / 2.0, diameter, diameter);
    paint_play_with_press(
        rect,
        visual,
        if visual.pressed { 1.0 } else { 0.0 },
        playing,
    );
}

fn paint_play_with_press(rect: Rect, visual: Visual, press: f32, playing: bool) {
    let (r, fg) = paint_shape(rect, visual, press, ButtonKind::Primary, rect.w / 2.0);
    if playing {
        draw_icon(Icon::Pause, r.x + r.w / 2.0, r.y + r.h / 2.0, r.w * 0.4, fg);
        return;
    }
    // The triangle's centroid sits left of its bounding box; nudge it right to look centred.
    draw_icon(
        Icon::Play,
        r.x + r.w / 2.0 + r.w * 0.04,
        r.y + r.h / 2.0,
        r.w * 0.4,
        fg,
    );
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::ui::theme::with_theme;
    use neothesia_core::design::studio::ThemeKind;

    fn props(label: &str) -> ButtonProps<'_> {
        ButtonProps {
            label,
            ..ButtonProps::default()
        }
    }

    #[test]
    fn button_and_paint_button_draw_the_same() {
        let p = ButtonProps {
            icon: Some(Icon::Play),
            sub_label: Some("Unit 1"),
            ..props("Start")
        };
        let rect = Rect::new(100.0, 100.0, 260.0, 72.0);
        reset();
        let live = crate::gfx::record::capture(|| {
            frame(FrameInput::default(), || {
                button(WidgetId::new("b"), rect, &p);
            });
        });
        let painted = crate::gfx::record::capture(|| paint_button(rect, &p, Visual::default()));
        assert!(!live.is_empty());
        let key = |d: &crate::gfx::record::Drawn| (d.text.clone(), d.x, d.y, d.w, d.h);
        assert_eq!(
            live.iter().map(key).collect::<Vec<_>>(),
            painted.iter().map(key).collect::<Vec<_>>()
        );
    }

    /// A wrapped link is one control: a press on its second line clicks it.
    #[test]
    fn a_link_of_two_lines_is_one_hit_area() {
        let rect = Rect::new(100.0, 100.0, 300.0, link_lines_height(2));
        let lines = [
            "Lesson: Leaps across".to_string(),
            "the keyboard \u{2192}".to_string(),
        ];
        let (x, y) = (rect.x + 40.0, rect.bottom() - 4.0);
        let id = WidgetId::new("l");
        reset();
        frame(FrameInput::default(), || {
            link_lines(id, rect, ButtonKind::InfoLink, &lines);
        });
        frame(press(x, y), || {
            link_lines(id, rect, ButtonKind::InfoLink, &lines);
        });
        let mut clicked = false;
        let drawn = crate::gfx::record::capture(|| {
            frame(release(x, y), || {
                clicked = link_lines(id, rect, ButtonKind::InfoLink, &lines).clicked
            });
        });
        assert!(clicked);
        assert_eq!(drawn.len(), 2);
        reset();
    }

    #[test]
    fn a_sub_label_widens_the_button_only_when_it_is_the_longer_line() {
        let base = button_width(&props("Next"));
        let long = ButtonProps {
            sub_label: Some("Unit 4 \u{b7} Left hand C position"),
            ..props("Next")
        };
        assert!(button_width(&long) > base);
        let short = ButtonProps {
            sub_label: Some("x"),
            ..props("Next")
        };
        assert_eq!(button_width(&short), base);
    }

    #[test]
    fn button_width_grows_with_label() {
        let short = button_width(&props("Go"));
        let long = button_width(&props("Resume the last song"));
        assert!(long > short);
        let with_icon = button_width(&ButtonProps {
            icon: Some(Icon::Play),
            ..props("Go")
        });
        assert_eq!(with_icon, short + ICON_SIZE + ICON_GAP);
    }

    /// A button sized by `button_width` keeps its whole label in a real window, where the
    /// drawing scale makes widths fractional.
    #[test]
    fn a_button_at_its_own_width_never_truncates_its_label() {
        use crate::gfx;
        use neothesia_core::design::studio::with_text_scale;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let labels = [
            ("Preview", Some(Icon::Play)),
            ("Stop preview", Some(Icon::Close)),
            ("Go", None),
        ];
        let mut truncated = Vec::new();
        for window_w in (960..=2560).step_by(40) {
            for pct in [100, 115, 130] {
                let raw = egui::RawInput {
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(window_w as f32, window_w as f32 * 9.0 / 16.0),
                    )),
                    ..Default::default()
                };
                with_text_scale(pct, || {
                    let mut out = ctx.run_ui(raw, |ui| {
                        gfx::begin_frame(ui.ctx());
                        gfx::set_virtual_camera(gfx::VIRTUAL_W);
                        for (label, icon) in labels {
                            let p = ButtonProps {
                                icon,
                                ..props(label)
                            };
                            let w = button_width(&p);
                            if drawn_label(&p, w) != label {
                                truncated
                                    .push(format!("{label} at {pct}% in a {window_w}px window"));
                            }
                        }
                        gfx::end_frame();
                    });
                    out.textures_delta.clear();
                });
            }
        }
        assert!(truncated.is_empty(), "{truncated:#?}");
    }

    #[test]
    fn long_label_is_ellipsized_within_rect() {
        let label = "A very long button label that cannot possibly fit";
        let style = ButtonSize::Medium.text_style();
        let rect_w = 160.0;
        let shown = ellipsize(label, style, rect_w - 2.0 * PAD_X);
        assert!(shown.ends_with('\u{2026}'));
        assert!(text_width(&shown, style) <= rect_w - 40.0);
        // With an icon the budget shrinks by the icon and its gap.
        let with_icon = ellipsize(label, style, rect_w - 2.0 * PAD_X - ICON_SIZE - ICON_GAP);
        assert!(text_width(&with_icon, style) <= rect_w - 40.0 - ICON_SIZE - ICON_GAP);
    }

    fn click_once(p: &ButtonProps) -> bool {
        let id = WidgetId::new("b");
        let r = Rect::new(0.0, 0.0, 200.0, 48.0);
        let mut clicked = false;
        frame(FrameInput::default(), || {
            button(id, r, p);
        });
        frame(press(10.0, 10.0), || {
            button(id, r, p);
        });
        frame(release(10.0, 10.0), || {
            clicked = button(id, r, p).clicked;
        });
        clicked
    }

    #[test]
    fn enabled_button_clicks() {
        assert!(click_once(&props("Go")));
    }

    #[test]
    fn loading_button_does_not_click() {
        assert!(!click_once(&ButtonProps {
            loading: true,
            ..props("Go")
        }));
    }

    #[test]
    fn disabled_button_does_not_click() {
        assert!(!click_once(&ButtonProps {
            enabled: false,
            ..props("Go")
        }));
    }

    #[test]
    fn link_kinds_use_accent_text_and_info() {
        for kind in [ThemeKind::Dark, ThemeKind::Light] {
            with_theme(kind, || {
                let p = theme();
                assert_eq!(kind_colors_for_test(ButtonKind::Link).2, c(p.accent_text));
                assert_eq!(kind_colors_for_test(ButtonKind::InfoLink).2, c(p.info));
            });
        }
    }

    #[test]
    fn the_danger_outline_is_a_secondary_with_a_danger_label() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            with_theme(kind, || {
                let p = theme();
                let (bg, outline, fg) = kind_colors_for_test(ButtonKind::DangerOutline);
                let (sec_bg, sec_outline, _) = kind_colors_for_test(ButtonKind::Secondary);
                assert_eq!((bg, outline), (sec_bg, sec_outline));
                assert_eq!(fg, c(p.danger));
                assert!(contrast_ratio(p.danger, p.surface) >= 4.5, "{kind:?}");
            });
        }
    }

    #[test]
    fn danger_text_meets_contrast_in_all_themes() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            with_theme(kind, || {
                let ratio = contrast_ratio(danger_text(), theme().danger);
                assert!(ratio >= 4.5, "{kind:?}: {ratio}");
            });
        }
    }

    fn tap_at(draw: impl Fn() -> Response, x: f32, y: f32) -> bool {
        let mut clicked = false;
        frame(FrameInput::default(), || {
            draw();
        });
        frame(press(x, y), || {
            draw();
        });
        frame(release(x, y), || clicked = draw().clicked);
        clicked
    }

    #[test]
    fn small_icon_button_has_44px_hit_area() {
        let id = WidgetId::new("ib");
        let r = Rect::new(100.0, 100.0, 32.0, 32.0);
        let draw = || icon_button(id, r, Icon::Close, "Close", ButtonKind::Ghost, true);
        // 20 px from the centre (116, 116): outside the 32 px rect, inside 44 px.
        assert!(tap_at(draw, 136.0, 116.0));
        assert!(!tap_at(draw, 116.0 + 23.0, 116.0));
    }

    #[test]
    fn small_play_button_has_44px_hit_area() {
        let id = WidgetId::new("pb");
        let draw = || play_button(id, 116.0, 116.0, 32.0);
        assert!(tap_at(draw, 136.0, 116.0));
        assert!(!tap_at(draw, 139.0, 116.0));
    }

    #[test]
    fn loading_button_ignores_enter() {
        let id = WidgetId::new("lb");
        let r = Rect::new(0.0, 0.0, 200.0, 48.0);
        let idle = props("Go");
        let busy = ButtonProps {
            loading: true,
            ..props("Go")
        };
        frame(FrameInput::default(), || {
            button(id, r, &idle);
        });
        frame(keys(&[crate::gfx::KeyCode::Tab]), || {
            button(id, r, &idle);
        });
        let mut clicked = false;
        frame(keys(&[crate::gfx::KeyCode::Enter]), || {
            clicked = button(id, r, &busy).clicked;
        });
        assert!(!clicked);
    }

    #[test]
    fn disabled_icon_button_ignores_click_and_focus() {
        let id = WidgetId::new("ibd");
        let r = Rect::new(100.0, 100.0, 44.0, 44.0);
        let draw = || icon_button(id, r, Icon::Close, "Close", ButtonKind::Ghost, false);
        assert!(!tap_at(draw, 120.0, 120.0));
        frame(keys(&[crate::gfx::KeyCode::Tab]), || {
            draw();
        });
        frame(keys(&[crate::gfx::KeyCode::Enter]), || {
            assert!(!draw().clicked);
        });
        assert!(focused().is_none());
        let mut vis = Visual::default();
        frame(FrameInput::default(), || vis = draw().visual);
        assert!(vis.disabled);
    }

    #[test]
    fn focused_button_keeps_focus_when_it_starts_loading() {
        let id = WidgetId::new("keepfocus");
        let r = Rect::new(0.0, 0.0, 200.0, 48.0);
        let idle = props("Save");
        let busy = ButtonProps {
            loading: true,
            ..props("Save")
        };
        frame(FrameInput::default(), || {
            button(id, r, &idle);
        });
        frame(keys(&[crate::gfx::KeyCode::Tab]), || {
            button(id, r, &idle);
        });
        frame(FrameInput::default(), || {
            button(id, r, &idle);
        });
        assert_eq!(focused(), Some(id));
        let mut clicked = false;
        for _ in 0..2 {
            frame(keys(&[crate::gfx::KeyCode::Enter]), || {
                clicked |= button(id, r, &busy).clicked;
            });
        }
        assert!(!clicked, "loading ignores Enter");
        assert_eq!(focused(), Some(id), "focus survives loading");
        // Loading ends: Enter works again.
        frame(keys(&[crate::gfx::KeyCode::Enter]), || {
            clicked = button(id, r, &idle).clicked;
        });
        assert!(clicked);
    }
}
