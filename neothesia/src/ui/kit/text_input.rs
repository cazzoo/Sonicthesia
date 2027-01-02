//! Single-line text field and the pill-shaped search field. Typing comes from
//! `FrameInput.typed` / `backspaces`; the field types only while it has focus.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::button::{hit_rect, with_alpha};
use super::focus;
use super::icon::{Icon, draw_icon};
use super::id::WidgetId;
use super::input;
use super::interact::{
    Response, Visual, current_layer, interact, paint_focus_ring, prev_modal_layer,
};
use crate::gfx::{
    KeyCode, draw_rectangle, draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled,
    ellipsize, text_width,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, theme};

const TEXT_STYLE: TextStyle = TextStyle::Body;
const PAD_X: f32 = space::S16;
const CARET_W: f32 = 2.0;
const BLINK_S: f64 = 0.53;
const DISABLED_ALPHA: f32 = 0.4;
const CLEAR_SIZE: f32 = 32.0;

fn any_char(_: char) -> bool {
    true
}

/// The text of a field plus its limits. The widget owns no state beyond this.
#[derive(Clone, Debug)]
pub struct TextInput {
    pub text: String,
    max_chars: usize,
    placeholder: &'static str,
    allow: fn(char) -> bool,
}

impl TextInput {
    pub fn new(max_chars: usize, placeholder: &'static str) -> Self {
        TextInput {
            text: String::new(),
            max_chars,
            placeholder,
            allow: any_char,
        }
    }

    /// Only characters for which `allow` is true are accepted.
    pub fn allowing(mut self, allow: fn(char) -> bool) -> Self {
        self.allow = allow;
        self
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.text = text
            .chars()
            .filter(|ch| (self.allow)(*ch))
            .take(self.max_chars)
            .collect();
        self
    }

    /// Swap the hint (a narrow field uses a shorter one).
    pub fn set_placeholder(&mut self, placeholder: &'static str) {
        self.placeholder = placeholder;
    }

    pub fn placeholder(&self) -> &'static str {
        self.placeholder
    }

    /// Apply backspaces, then typed characters (control characters and disallowed ones are
    /// dropped, and the text never exceeds `max_chars`).
    pub fn type_in(&mut self, typed: &str, backspaces: usize) {
        for _ in 0..backspaces {
            self.text.pop();
        }
        for ch in typed.chars() {
            if self.text.chars().count() >= self.max_chars {
                break;
            }
            if !ch.is_control() && (self.allow)(ch) {
                self.text.push(ch);
            }
        }
    }
}

/// The longest tail of `text` that fits in `max_w`, so the caret end stays visible.
pub fn tail_fit(text: &str, max_w: f32) -> &str {
    let mut start = 0;
    for (i, _) in text.char_indices() {
        if text_width(&text[i..], TEXT_STYLE) <= max_w {
            start = i;
            break;
        }
        start = text.len();
    }
    &text[start..]
}

/// What a text field draws.
#[derive(Clone, Copy, Debug)]
pub struct TextFieldProps<'a> {
    pub text: &'a str,
    pub placeholder: &'a str,
    /// Draw the caret (focused and in the "on" half of the blink).
    pub caret: bool,
    pub error: Option<&'a str>,
}

fn caret_on() -> bool {
    reduce_motion() || (input::now() / BLINK_S) as i64 % 2 == 0
}

/// Draw `text` (tail-fitted) or the placeholder inside `inner`, with the caret.
fn paint_content(inner: Rect, props: &TextFieldProps, alpha: f32) {
    let p = theme();
    let top = inner.y + inner.h / 2.0 - TEXT_STYLE.spec().line_height / 2.0;
    let caret_room = CARET_W + 1.0;
    if props.text.is_empty() {
        let shown = ellipsize(props.placeholder, TEXT_STYLE, inner.w - caret_room);
        draw_styled(
            &shown,
            inner.x + caret_room,
            top,
            TEXT_STYLE,
            with_alpha(c(p.text_muted), alpha),
        );
        if props.caret {
            draw_rectangle(
                inner.x,
                top + 2.0,
                CARET_W,
                TEXT_STYLE.spec().line_height - 4.0,
                with_alpha(c(p.text), alpha),
            );
        }
        return;
    }
    let shown = tail_fit(props.text, inner.w - caret_room);
    let w = draw_styled(
        shown,
        inner.x,
        top,
        TEXT_STYLE,
        with_alpha(c(p.text), alpha),
    );
    if props.caret {
        draw_rectangle(
            inner.x + w + 1.0,
            top + 2.0,
            CARET_W,
            TEXT_STYLE.spec().line_height - 4.0,
            with_alpha(c(p.text), alpha),
        );
    }
}

/// A text field in a given visual state. Helper text for an error goes below `rect`.
pub fn paint_text_field(rect: Rect, visual: Visual, props: &TextFieldProps) {
    let p = theme();
    let a = if visual.disabled { DISABLED_ALPHA } else { 1.0 };
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(c(p.surface_raised), a),
    );
    if props.error.is_some() {
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            2.0,
            c(p.danger),
        );
    } else {
        // Keeps the field visible on a raised surface (a dialog), like the boards' 1 px border.
        draw_rounded_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            1.0,
            with_alpha(c(p.border), a),
        );
    }
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    paint_content(rect.inset_xy(PAD_X, 0.0), props, a);
    if let Some(msg) = props.error {
        let text = ellipsize(msg, TextStyle::Small, rect.w);
        draw_styled(
            &text,
            rect.x,
            rect.bottom() + space::S8,
            TextStyle::Small,
            c(p.danger),
        );
    }
}

/// Focus, typing and submit shared by both fields. Returns the response with `clicked` set
/// to "Enter was pressed". The focused field claims the keys focus or `interact` would use.
fn field_response(
    id: WidgetId,
    rect: Rect,
    input_state: &mut TextInput,
    enabled: bool,
) -> Response {
    let layer = current_layer();
    let under_modal = prev_modal_layer().is_some_and(|m| layer < m);
    let active = enabled && !under_modal && focus::is_focused(id);
    let mut enter = false;
    if active {
        focus::note_text_active();
        focus::note_typing();
        focus::claim_keys(
            id,
            &[
                KeyCode::Left,
                KeyCode::Right,
                KeyCode::Up,
                KeyCode::Down,
                KeyCode::Home,
                KeyCode::End,
                KeyCode::PageUp,
                KeyCode::PageDown,
                KeyCode::Space,
                KeyCode::Enter,
            ],
        );
        // Take Space and Enter before `interact` can turn them into a click.
        focus::consume(KeyCode::Space);
        enter = focus::consume(KeyCode::Enter);
    }
    let mut res = interact(id, rect, enabled, true);
    res.visual.disabled = !enabled;
    // A pointer click only focuses the field; "clicked" is the submit.
    res.clicked = enter;
    // Fields show the ring whenever focused, by mouse or keyboard.
    res.visual.focused = res.focused && enabled && !under_modal;
    // Typing: this frame's focus (including a click that just focused the field).
    if enabled && !under_modal && focus::is_focused(id) {
        let frame = input::input();
        input_state.type_in(&frame.typed, frame.backspaces);
    }
    res
}

/// A single-line text field. `Response.clicked` means Enter was pressed while focused.
/// Left, Right, Home, End, PageUp, PageDown, Up, Down and Space are claimed while focused
/// (the caret always sits at the end); Tab still leaves the field.
pub fn text_field(
    id: WidgetId,
    rect: Rect,
    input_state: &mut TextInput,
    error: Option<&str>,
    enabled: bool,
) -> Response {
    let res = field_response(id, hit_rect(rect), input_state, enabled);
    let props = TextFieldProps {
        text: &input_state.text,
        placeholder: input_state.placeholder,
        caret: res.focused && caret_on(),
        error,
    };
    paint_text_field(rect, res.visual, &props);
    res
}

/// The height of a [`code_field`].
pub const CODE_FIELD_H: f32 = 72.0;
const CODE_STYLE: TextStyle = TextStyle::H1;

/// A tall field with its text centred and large, for a short code read off another screen.
/// Behaves like [`text_field`].
pub fn code_field(
    id: WidgetId,
    rect: Rect,
    input_state: &mut TextInput,
    error: bool,
    enabled: bool,
) -> Response {
    let res = field_response(id, hit_rect(rect), input_state, enabled);
    let p = theme();
    let a = if res.visual.disabled {
        DISABLED_ALPHA
    } else {
        1.0
    };
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        with_alpha(c(p.surface_raised), a),
    );
    let border = if error { c(p.danger) } else { c(p.accent) };
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        2.0,
        with_alpha(border, a),
    );
    if res.visual.focused && !res.visual.disabled {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    let inner = rect.inset_xy(PAD_X, 0.0);
    let empty = input_state.text.is_empty();
    let shown = if empty {
        input_state.placeholder
    } else {
        input_state.text.as_str()
    };
    let shown = ellipsize(shown, CODE_STYLE, inner.w - CARET_W - 1.0);
    let w = text_width(&shown, CODE_STYLE);
    let line = CODE_STYLE.spec().line_height;
    let x = inner.x + (inner.w - w) / 2.0;
    let top = rect.y + (rect.h - line) / 2.0;
    let ink = if empty { p.text_muted } else { p.text };
    draw_styled(&shown, x, top, CODE_STYLE, with_alpha(c(ink), a));
    if res.focused && caret_on() {
        let cx = if empty {
            x - CARET_W - 1.0
        } else {
            x + w + 1.0
        };
        draw_rectangle(cx, top + 4.0, CARET_W, line - 8.0, with_alpha(c(p.text), a));
    }
    res
}

/// A search field in a given visual state: pill shape, search icon, clear button when
/// there is text.
pub fn paint_search_field(rect: Rect, visual: Visual, props: &TextFieldProps) {
    let p = theme();
    let a = if visual.disabled { DISABLED_ALPHA } else { 1.0 };
    draw_rounded_rectangle(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::FULL,
        with_alpha(c(p.surface_raised), a),
    );
    if visual.focused && !visual.disabled {
        paint_focus_ring(rect, rect.h / 2.0, c(p.surface));
    }
    let cy = rect.y + rect.h / 2.0;
    draw_icon(
        Icon::Search,
        rect.x + PAD_X + 9.0,
        cy,
        20.0,
        with_alpha(c(p.text_muted), a),
    );
    let left = rect.x + PAD_X + 18.0 + space::S12;
    let right = rect.right()
        - if props.text.is_empty() {
            PAD_X
        } else {
            6.0 + CLEAR_SIZE + 4.0
        };
    paint_content(
        Rect::new(left, rect.y, (right - left).max(0.0), rect.h),
        props,
        a,
    );
    if !props.text.is_empty() {
        let cr = clear_rect(rect);
        let (cx, cy) = (cr.x + cr.w / 2.0, cr.y + cr.h / 2.0);
        draw_icon(Icon::Close, cx, cy, 18.0, with_alpha(c(p.text_muted), a));
    }
}

/// The narrowest search field that shows `placeholder` whole at the current text size.
pub fn search_field_width(placeholder: &str) -> f32 {
    PAD_X + 18.0 + space::S12 + CARET_W + 1.0 + text_width(placeholder, TEXT_STYLE) + PAD_X
}

fn clear_rect(rect: Rect) -> Rect {
    Rect::new(
        rect.right() - 6.0 - CLEAR_SIZE,
        rect.y + (rect.h - CLEAR_SIZE) / 2.0,
        CLEAR_SIZE,
        CLEAR_SIZE,
    )
}

/// A pill-shaped search field. The × button appears once the text is non-empty and clears it;
/// the field keeps focus. `Response.clicked` means Enter was pressed. Escape clears the text,
/// then blurs.
pub fn search_field(
    id: WidgetId,
    rect: Rect,
    input_state: &mut TextInput,
    enabled: bool,
) -> Response {
    let res = field_response(id, hit_rect(rect), input_state, enabled);
    let props = TextFieldProps {
        text: &input_state.text,
        placeholder: input_state.placeholder,
        caret: res.focused && caret_on(),
        error: None,
    };
    paint_search_field(rect, res.visual, &props);
    // Escape is the field's while focused: it clears the text, or leaves the field when
    // there is none. Either way the global Back does not fire.
    if focus::is_focused(id) {
        focus::claim_keys(id, &[crate::gfx::KeyCode::Escape]);
        if focus::consume(crate::gfx::KeyCode::Escape) {
            if input_state.text.is_empty() {
                focus::blur();
            } else {
                input_state.text.clear();
            }
        }
    }
    if !input_state.text.is_empty() {
        let r = interact(id.with("clear"), hit_rect(clear_rect(rect)), enabled, false);
        if r.clicked {
            input_state.text.clear();
            focus::focus(id);
        }
    }
    res
}

#[cfg(test)]
mod tests {
    use super::super::testing::*;
    use super::super::*;
    use super::*;

    const R: Rect = Rect::new(0.0, 0.0, 400.0, 48.0);

    fn typed(s: &str) -> FrameInput {
        FrameInput {
            typed: s.into(),
            ..FrameInput::default()
        }
    }

    fn field_frame(id: WidgetId, input: FrameInput, t: &mut TextInput) -> Response {
        let mut out = Response::default();
        frame(input, || out = text_field(id, R, t, None, true));
        out
    }

    /// Click the field to focus it.
    fn focus_field(id: WidgetId, t: &mut TextInput) {
        field_frame(id, FrameInput::default(), t);
        field_frame(id, press(10.0, 10.0), t);
        field_frame(id, release(10.0, 10.0), t);
    }

    #[test]
    fn a_code_field_types_when_focused_and_submits_on_enter() {
        reset();
        let id = WidgetId::new("code");
        let mut t = TextInput::new(9, "XXXX-XXXX");
        let rect = Rect::new(0.0, 0.0, 400.0, CODE_FIELD_H);
        let mut run = |input: FrameInput, t: &mut TextInput| {
            let mut out = Response::default();
            frame(input, || out = code_field(id, rect, t, false, true));
            out
        };
        run(FrameInput::default(), &mut t);
        run(press(10.0, 10.0), &mut t);
        run(release(10.0, 10.0), &mut t);
        run(typed("K7MQ-3XPDZZ"), &mut t);
        assert_eq!(t.text, "K7MQ-3XPD", "no longer than a code");
        assert!(run(keys(&[KeyCode::Enter]), &mut t).clicked);
    }

    #[test]
    fn typing_only_when_focused() {
        reset();
        let id = WidgetId::new("f");
        let mut t = TextInput::new(20, "");
        field_frame(id, typed("abc"), &mut t);
        assert_eq!(t.text, "", "unfocused field ignores typing");
        focus_field(id, &mut t);
        field_frame(id, typed("abc"), &mut t);
        assert_eq!(t.text, "abc");
        field_frame(
            id,
            FrameInput {
                backspaces: 1,
                ..FrameInput::default()
            },
            &mut t,
        );
        assert_eq!(t.text, "ab");
    }

    #[test]
    fn a_screen_can_tell_that_a_text_field_has_the_keyboard() {
        reset();
        let id = WidgetId::new("f");
        let mut t = TextInput::new(20, "");
        field_frame(id, FrameInput::default(), &mut t);
        assert!(!focus::text_focused(), "a field nobody focused");
        focus_field(id, &mut t);
        assert!(focus::text_focused());
        // The page stopped drawing the field: the next frame no longer reports it.
        frame(FrameInput::default(), || {});
        assert!(!focus::text_focused());
    }

    #[test]
    fn max_chars_and_allow_filter() {
        reset();
        let id = WidgetId::new("f");
        let mut t = TextInput::new(4, "").allowing(|ch| ch.is_ascii_digit());
        focus_field(id, &mut t);
        field_frame(id, typed("1a2b3c4d5"), &mut t);
        assert_eq!(t.text, "1234");
    }

    #[test]
    fn space_types_in_field_not_activate() {
        reset();
        let id = WidgetId::new("f");
        let other = WidgetId::new("other");
        let mut t = TextInput::new(20, "");
        let rect2 = Rect::new(0.0, 100.0, 100.0, 48.0);
        let mut both = |input: FrameInput, t: &mut TextInput| {
            let mut c = (false, false);
            frame(input, || {
                c.0 = text_field(id, R, t, None, true).clicked;
                c.1 = super::super::interact(other, rect2, true, true).clicked;
            });
            c
        };
        both(FrameInput::default(), &mut t);
        both(press(10.0, 10.0), &mut t);
        both(release(10.0, 10.0), &mut t);
        let (field_clicked, other_clicked) = both(
            FrameInput {
                keys: vec![KeyCode::Space],
                typed: " ".into(),
                ..FrameInput::default()
            },
            &mut t,
        );
        assert_eq!(t.text, " ");
        assert!(!field_clicked && !other_clicked);
        assert_eq!(focused(), Some(id), "Space and arrows did not move focus");
        both(
            keys(&[KeyCode::Right, KeyCode::Home, KeyCode::PageDown]),
            &mut t,
        );
        assert_eq!(focused(), Some(id));
        let (enter, _) = both(keys(&[KeyCode::Enter]), &mut t);
        assert!(enter, "Enter submits");
        both(keys(&[KeyCode::Tab]), &mut t);
        both(FrameInput::default(), &mut t);
        assert_eq!(focused(), Some(other), "Tab leaves the field");
    }

    #[test]
    fn clear_button_empties_search() {
        reset();
        let id = WidgetId::new("s");
        let rect = Rect::new(0.0, 0.0, 400.0, 44.0);
        let mut t = TextInput::new(20, "Search").with_text("piano");
        let mut f = |input: FrameInput, t: &mut TextInput| {
            frame(input, || {
                search_field(id, rect, t, true);
            });
        };
        f(FrameInput::default(), &mut t);
        // The clear button sits at the right end.
        let (x, y) = (rect.right() - 6.0 - CLEAR_SIZE / 2.0, 22.0);
        f(press(x, y), &mut t);
        f(release(x, y), &mut t);
        assert_eq!(t.text, "");
        assert_eq!(focused(), Some(id), "the search field keeps focus");
    }

    #[test]
    fn click_focused_field_shows_ring() {
        reset();
        let id = WidgetId::new("f");
        let mut t = TextInput::new(20, "");
        field_frame(id, FrameInput::default(), &mut t);
        field_frame(id, press(10.0, 10.0), &mut t);
        let r = field_frame(id, release(10.0, 10.0), &mut t);
        assert!(!keyboard_mode());
        assert!(r.visual.focused, "text field ring after a click");

        reset();
        let sid = WidgetId::new("s");
        let rect = Rect::new(0.0, 0.0, 400.0, 44.0);
        let mut f = |input: FrameInput, t: &mut TextInput| {
            let mut out = Response::default();
            frame(input, || out = search_field(sid, rect, t, true));
            out
        };
        f(FrameInput::default(), &mut t);
        f(press(10.0, 10.0), &mut t);
        let r = f(release(10.0, 10.0), &mut t);
        assert!(r.visual.focused, "search field ring after a click");
    }

    #[test]
    fn type_in_edge_cases() {
        let mut t = TextInput::new(2, "");
        t.type_in("\u{e9}\u{e9}\u{e9}", 0);
        assert_eq!(t.text.chars().count(), 2);
        let mut e = TextInput::new(5, "");
        e.type_in("", 3);
        assert_eq!(e.text, "");
        let w = TextInput::new(3, "").with_text("abcdef");
        assert_eq!(w.text, "abc");
    }

    #[test]
    fn long_text_scrolls_to_caret() {
        let text = "a very long song folder name that overflows the field";
        let max_w = 300.0;
        let shown = tail_fit(text, max_w);
        assert!(text.ends_with(shown) && shown.len() < text.len());
        assert!(text_width(shown, TEXT_STYLE) <= max_w);
        assert_eq!(tail_fit("short", max_w), "short");
        assert_eq!(tail_fit("anything", 0.0), "");
    }

    #[test]
    fn disabled_fields_ignore_click_typing_and_focus() {
        crate::ui::theme::with_reduce_motion(true, || {
            let mut a = TextInput::new(20, "a");
            let mut b = TextInput::new(20, "b");
            let (fa, fb) = (WidgetId::new("fa"), WidgetId::new("fb"));
            let rb = Rect::new(0.0, 100.0, 400.0, 48.0);
            let mut vis = (Visual::default(), Visual::default());
            let mut run = |input: FrameInput, a: &mut TextInput, b: &mut TextInput| {
                frame(input, || {
                    vis.0 = text_field(fa, R, a, None, false).visual;
                    vis.1 = search_field(fb, rb, b, false).visual;
                });
            };
            run(FrameInput::default(), &mut a, &mut b);
            for (x, y) in [(50.0, 24.0), (50.0, 124.0)] {
                run(press(x, y), &mut a, &mut b);
                run(release(x, y), &mut a, &mut b);
                run(
                    FrameInput {
                        typed: "x".into(),
                        ..at(x, y)
                    },
                    &mut a,
                    &mut b,
                );
            }
            run(keys(&[crate::gfx::KeyCode::Tab]), &mut a, &mut b);
            run(
                FrameInput {
                    typed: "y".into(),
                    ..FrameInput::default()
                },
                &mut a,
                &mut b,
            );
            assert!(a.text.is_empty() && b.text.is_empty());
            assert!(focused().is_none());
            assert!(vis.0.disabled && vis.1.disabled);
        });
    }

    #[test]
    fn escape_in_a_focused_search_field_clears_then_blurs() {
        use crate::gfx::KeyCode;
        reset();
        let id = WidgetId::new("s");
        let mut t = TextInput::new(20, "");
        t.text = "elise".into();
        let run = |input: FrameInput, t: &mut TextInput| {
            frame(input, || {
                search_field(id, R, t, true);
            });
        };
        run(FrameInput::default(), &mut t);
        focus::focus(id);
        run(FrameInput::default(), &mut t);
        run(keys(&[KeyCode::Escape]), &mut t);
        assert_eq!(t.text, "");
        assert_eq!(focused(), Some(id), "first Escape clears and keeps focus");
        run(keys(&[KeyCode::Escape]), &mut t);
        assert_eq!(focused(), None, "second Escape blurs");
    }
}
