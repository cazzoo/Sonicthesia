//! The form modal: a scrim and a centred raised panel with a title and a caller-drawn body.
//!
//! Immediate mode: the scene draws it every frame while its dialog state says it is open, so
//! forms (text fields, steppers, buttons) live in the body the closure draws.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::display::popover_shadow;
use super::focus;
use super::id::WidgetId;
use super::input;
use super::interact::{Layer, modal_rect, with_layer};
use crate::gfx::{
    KeyCode, draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_shadow,
    draw_styled, ellipsize,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const FORM_PAD: f32 = space::S32;
const TITLE_GAP: f32 = space::S16;

#[derive(Clone, Debug)]
pub struct FormModal {
    pub title: String,
    pub width: f32,
    /// Escape and a click on the scrim close it.
    pub dismissable: bool,
}

#[derive(Clone, Copy, Debug)]
pub struct FormModalResponse {
    /// Where the form goes, inside the panel padding and below the title.
    pub body: Rect,
    pub dismissed: bool,
}

fn title_h() -> f32 {
    TextStyle::H3.spec().line_height
}

/// The panel, centred in `area`, for a body `body_h` tall. It never gets wider than `area`
/// less a 32 px margin.
pub fn form_modal_rect(area: Rect, spec: &FormModal, body_h: f32) -> Rect {
    let w = spec.width.min((area.w - 2.0 * FORM_PAD).max(0.0));
    area.centered(w, 2.0 * FORM_PAD + title_h() + TITLE_GAP + body_h)
}

/// The body area of `panel`.
pub fn form_modal_body(panel: Rect, body_h: f32) -> Rect {
    Rect::new(
        panel.x + FORM_PAD,
        panel.y + FORM_PAD + title_h() + TITLE_GAP,
        (panel.w - 2.0 * FORM_PAD).max(0.0),
        body_h,
    )
}

/// The panel alone.
fn paint_panel(panel: Rect) {
    let p = theme();
    draw_shadow(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        radius::HERO,
        popover_shadow(),
    );
    draw_rounded_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        radius::HERO,
        c(p.surface_raised),
    );
    draw_rounded_rectangle_lines(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        radius::HERO,
        1.0,
        c(p.border),
    );
}

/// The panel and its title, without the scrim; also used by the gallery.
pub fn paint_form_modal(panel: Rect, title: &str) {
    paint_panel(panel);
    let p = theme();
    let title = ellipsize(title, TextStyle::H3, (panel.w - 2.0 * FORM_PAD).max(0.0));
    draw_styled(
        &title,
        panel.x + FORM_PAD,
        panel.y + FORM_PAD,
        TextStyle::H3,
        c(p.text),
    );
}

/// Draw the scrim and the panel, then call `f` with the body rect inside an overlay layer
/// that traps focus and blocks the page. The panel is centred in the shell's content rect.
/// Nothing is tweened, so `_id` is not used yet; it is part of the signature so a fade can
/// be added without touching the callers.
pub fn form_modal(
    _id: WidgetId,
    spec: &FormModal,
    body_h: f32,
    f: impl FnOnce(Rect),
) -> FormModalResponse {
    let panel = form_modal_rect(crate::ui::shell::content_rect(), spec, body_h);
    let body = form_modal_body(panel, body_h);
    let paint = || paint_form_modal(panel, &spec.title);
    modal(panel, body, spec.dismissable, paint, f)
}

/// The panel of a [`form_modal_bare`], centred in `area`.
pub fn form_modal_bare_rect(area: Rect, width: f32, body_h: f32) -> Rect {
    let w = width.min((area.w - 2.0 * FORM_PAD).max(0.0));
    area.centered(w, 2.0 * FORM_PAD + body_h)
}

/// The body area of a bare panel.
pub fn form_modal_bare_body(panel: Rect, body_h: f32) -> Rect {
    Rect::new(
        panel.x + FORM_PAD,
        panel.y + FORM_PAD,
        (panel.w - 2.0 * FORM_PAD).max(0.0),
        body_h,
    )
}

/// A form modal without a title line: the body draws its own heading (a picture beside a
/// name, a centred message).
pub fn form_modal_bare(
    _id: WidgetId,
    width: f32,
    dismissable: bool,
    body_h: f32,
    f: impl FnOnce(Rect),
) -> FormModalResponse {
    let panel = form_modal_bare_rect(crate::ui::shell::content_rect(), width, body_h);
    let body = form_modal_bare_body(panel, body_h);
    let paint = || paint_panel(panel);
    modal(panel, body, dismissable, paint, f)
}

fn modal(
    panel: Rect,
    body: Rect,
    dismissable: bool,
    paint: impl FnOnce(),
    f: impl FnOnce(Rect),
) -> FormModalResponse {
    let (cw, ch) = crate::gfx::virtual_size();
    let canvas = Rect::new(0.0, 0.0, cw, ch);
    let mut dismissed = false;
    with_layer(Layer::Overlay, || {
        draw_rectangle(canvas.x, canvas.y, canvas.w, canvas.h, c(theme().scrim));
        modal_rect(canvas);
        paint();
        f(body);
        // After the body, so a widget inside that wants Escape (an open menu) gets it first.
        // Always consumed, so a non-dismissable form does not let Escape fall through to Back.
        let escape = focus::consume(KeyCode::Escape);
        if dismissable {
            dismissed |= escape;
            let ptr = input::pointer();
            dismissed |= ptr.pressed && !panel.contains(ptr.pos.0, ptr.pos.1);
        }
    });
    FormModalResponse { body, dismissed }
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;
    use crate::ui::theme::with_reduce_motion;

    const PAGE_BTN: Rect = Rect::new(100.0, 100.0, 200.0, 48.0);

    fn page_id() -> WidgetId {
        WidgetId::new("page-button")
    }

    fn spec(dismissable: bool) -> FormModal {
        FormModal {
            title: "Share song".into(),
            width: 640.0,
            dismissable,
        }
    }

    /// One frame: the page button, then the modal. Returns (button clicked, dismissed).
    fn run(input: FrameInput, dismissable: bool) -> (bool, bool) {
        let mut out = (false, false);
        frame(input, || {
            out.0 = interact(page_id(), PAGE_BTN, true, true).clicked;
            out.1 = form_modal(WidgetId::new("form"), &spec(dismissable), 200.0, |_| {}).dismissed;
        });
        out
    }

    fn tap(x: f32, y: f32) -> FrameInput {
        FrameInput {
            primary_pressed: true,
            primary_released: true,
            ..at(x, y)
        }
    }

    #[test]
    fn escape_dismisses_only_when_dismissable() {
        with_reduce_motion(true, || {
            reset();
            run(FrameInput::default(), true);
            assert!(run(keys(&[KeyCode::Escape]), true).1);
            assert!(
                !run(keys(&[KeyCode::Escape]), false).1,
                "a recovery-code style form stays"
            );
            assert!(!run(FrameInput::default(), true).1);
        });
    }

    #[test]
    fn a_non_dismissable_modal_still_claims_escape() {
        with_reduce_motion(true, || {
            reset();
            run(FrameInput::default(), false);
            let (mut dismissed, mut leaked) = (true, true);
            frame(keys(&[KeyCode::Escape]), || {
                dismissed =
                    form_modal(WidgetId::new("form"), &spec(false), 200.0, |_| {}).dismissed;
                leaked = focus::consume_unclaimed(KeyCode::Escape);
            });
            assert!(!dismissed);
            assert!(!leaked, "Escape must not fall through to the shell's Back");
        });
    }

    #[test]
    fn the_page_under_the_modal_gets_no_click() {
        with_reduce_motion(true, || {
            reset();
            run(FrameInput::default(), false);
            run(FrameInput::default(), false);
            let (clicked, dismissed) = run(tap(150.0, 120.0), false);
            assert!(!clicked, "the page button under the scrim must not click");
            assert!(
                !dismissed,
                "a scrim click does nothing when not dismissable"
            );
            // A dismissable one reports the scrim click, and still blocks the page.
            reset();
            run(FrameInput::default(), true);
            run(FrameInput::default(), true);
            let (clicked, dismissed) = run(tap(150.0, 120.0), true);
            assert!(!clicked);
            assert!(dismissed);
            // A click inside the panel is not a scrim click.
            let panel = form_modal_rect(crate::ui::shell::content_rect(), &spec(true), 200.0);
            let (px, py) = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
            assert!(!run(tap(px, py), true).1);
        });
    }

    #[test]
    fn a_bare_modal_gives_its_whole_panel_to_the_body_and_closes_on_escape() {
        with_reduce_motion(true, || {
            reset();
            let panel = form_modal_bare_rect(crate::ui::shell::content_rect(), 640.0, 200.0);
            let body = form_modal_bare_body(panel, 200.0);
            assert_eq!(
                (body.y - panel.y, panel.bottom() - body.bottom()),
                (32.0, 32.0)
            );
            let mut dismissed = false;
            for input in [FrameInput::default(), keys(&[KeyCode::Escape])] {
                frame(input, || {
                    let res = form_modal_bare(WidgetId::new("bare"), 640.0, true, 200.0, |_| {});
                    dismissed = res.dismissed;
                });
            }
            assert!(dismissed);
        });
    }

    #[test]
    fn the_body_is_inside_the_panel_and_centred_in_the_content_rect() {
        let area = Rect::new(300.0, 0.0, 1620.0, 1080.0);
        crate::ui::shell::set_content_rect(Some(area));
        let s = spec(true);
        let panel = form_modal_rect(area, &s, 200.0);
        assert_eq!(panel.w, 640.0);
        assert_eq!(panel.x + panel.w / 2.0, area.x + area.w / 2.0);
        let mut body = Rect::default();
        frame(FrameInput::default(), || {
            body = form_modal(WidgetId::new("form"), &s, 200.0, |_| {}).body;
        });
        crate::ui::shell::set_content_rect(None);
        assert_eq!(body.h, 200.0);
        assert!(body.x >= panel.x + 32.0 && body.right() <= panel.right() - 32.0);
        assert!(body.y >= panel.y + 32.0 && body.bottom() <= panel.bottom() - 32.0);
        let mut seen = None;
        frame(FrameInput::default(), || {
            form_modal(WidgetId::new("form"), &s, 200.0, |b| seen = Some(b));
        });
        assert_eq!(seen.map(|b| b.h), Some(200.0), "f gets the body rect");
    }

    #[test]
    fn the_panel_never_overflows_a_narrow_area() {
        let narrow = Rect::new(0.0, 0.0, 500.0, 900.0);
        assert_eq!(form_modal_rect(narrow, &spec(true), 100.0).w, 500.0 - 64.0);
    }
}
