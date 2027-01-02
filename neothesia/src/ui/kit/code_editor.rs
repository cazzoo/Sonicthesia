//! The multi-line code editor for plug-in scripts: line numbers, selection, clipboard, undo,
//! scrolling both ways and syntax colours.
//!
//! It is the kit's own widget, not egui's `TextEdit`: the screens paint one egui layer through
//! `gfx` on a scaled canvas, so an egui widget would sit above overlays and toasts and bypass
//! kit focus and pointer layers.
//!
//! While it is focused and editing it takes every key the app knows, and reports itself
//! through `focus::text_focused`. Escape stops editing (the ring stays), so Tab moves on;
//! Enter, Space or a click edits again.

mod buffer;
mod tokens;

#[allow(unused_imports)] // the limit is for the plug-in editor screen
pub use buffer::{CodeEditorState, MAX_BYTES};

use egui::Key;
use neothesia_core::design::studio::{NOTE_PALETTE, radius, text_scale};

use self::tokens::{Token, TokenKind, tokenize};
use super::button::with_alpha;
use super::focus;
use super::id::WidgetId;
use super::input::{self, ALL_KEYS};
use super::interact::{
    claim_drag, current_layer, interact, paint_focus_ring, pointer_over, prev_modal_layer,
};
use crate::gfx::{
    self, Color, EditEvent, KeyCode, code_line_xs, draw_code_line, draw_rectangle,
    draw_rounded_rectangle, draw_rounded_rectangle_lines,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, stage_theme, theme, theme_kind, with_theme};

const TEXT_SIZE: f32 = 18.0;
const LINE_H: f32 = 30.0;
const PAD_Y: f32 = 18.0;
const PAD_RIGHT: f32 = 12.0;
const GUTTER: f32 = 52.0;
const NUMBER_GAP: f32 = 16.0;
const CARET_W: f32 = 2.0;
const BLINK_S: f64 = 0.53;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CodeEditorResponse {
    /// The text changed this frame.
    pub changed: bool,
    /// The editor is taking the keyboard.
    pub focused: bool,
}

/// What the widget remembers between frames besides the text.
#[derive(Clone, Debug, Default)]
struct View {
    scroll: (f32, f32),
    editing: bool,
    had_focus: bool,
    dragging: bool,
    /// The text and size that `tokens` and `width` were made from.
    seen: (String, f32),
    tokens: Vec<Token>,
    /// The widest line.
    width: f32,
}

fn text_size() -> f32 {
    TEXT_SIZE * text_scale()
}

fn line_height() -> f32 {
    LINE_H * text_scale()
}

fn line_count(text: &str) -> usize {
    text.matches('\n').count() + 1
}

fn gutter_width(text: &str) -> f32 {
    let digits = line_count(text).to_string();
    let number = code_line_xs(&digits, text_size())[digits.len()];
    (GUTTER * text_scale()).max(number + 28.0)
}

fn text_left(rect: Rect, text: &str) -> f32 {
    rect.x + gutter_width(text)
}

/// The size of the area the text scrolls in.
fn view_size(rect: Rect, text: &str) -> (f32, f32) {
    (
        (rect.right() - PAD_RIGHT - text_left(rect, text)).max(1.0),
        (rect.h - 2.0 * PAD_Y).max(line_height()),
    )
}

/// The x of column `col` of `line`, from the start of the line.
fn col_x(line: &str, col: usize) -> f32 {
    let xs = code_line_xs(line, text_size());
    xs[col.min(xs.len() - 1)]
}

#[cfg(test)]
fn line_center(rect: Rect, line: usize) -> f32 {
    rect.y + PAD_Y + (line as f32 + 0.5) * line_height()
}

fn refresh(state: &mut CodeEditorState) {
    let size = text_size();
    if state.view.seen.1 == size && state.view.seen.0 == state.text {
        return;
    }
    state.view.tokens = tokenize(&state.text);
    state.view.width = state
        .text
        .split('\n')
        .map(|l| code_line_xs(l, size).last().copied().unwrap_or(0.0))
        .fold(0.0, f32::max);
    state.view.seen = (state.text.clone(), size);
}

fn clamp_scroll(rect: Rect, state: &mut CodeEditorState) {
    let (w, h) = view_size(rect, &state.text);
    let max_x = (state.view.width + CARET_W - w).max(0.0);
    let max_y = (line_count(&state.text) as f32 * line_height() - h).max(0.0);
    let (x, y) = state.view.scroll;
    state.view.scroll = (x.clamp(0.0, max_x), y.clamp(0.0, max_y));
}

fn scroll_to_caret(rect: Rect, state: &mut CodeEditorState) {
    let (w, h) = view_size(rect, &state.text);
    let (line, col) = state.line_col(state.caret);
    let top = line as f32 * line_height();
    let x = col_x(state.text.split('\n').nth(line).unwrap_or(""), col);
    let (sx, sy) = &mut state.view.scroll;
    *sy = sy.min(top).max(top + line_height() - h);
    *sx = sx.min(x).max(x + CARET_W - w);
}

/// The position nearest to the pointer.
fn position_at(rect: Rect, state: &CodeEditorState, pointer: (f32, f32)) -> usize {
    let y = pointer.1 - rect.y - PAD_Y + state.view.scroll.1;
    let line = ((y / line_height()).floor().max(0.0) as usize).min(line_count(&state.text) - 1);
    let x = pointer.0 - text_left(rect, &state.text) + state.view.scroll.0;
    let xs = code_line_xs(state.text.split('\n').nth(line).unwrap_or(""), text_size());
    let col = xs
        .iter()
        .enumerate()
        .min_by(|a, b| (a.1 - x).abs().total_cmp(&(b.1 - x).abs()))
        .map_or(0, |(i, _)| i);
    state.position(line, col)
}

/// Keep the app's keys (focus moves, activation, shortcuts, Back) to the editor. A read-only
/// one leaves Tab alone.
fn take_keys(id: WidgetId, read_only: bool) {
    let keys: Vec<KeyCode> = ALL_KEYS
        .into_iter()
        .filter(|k| !(read_only && *k == KeyCode::Tab))
        .collect();
    focus::claim_keys(id, &keys);
    for key in keys {
        focus::consume(key);
    }
    focus::note_text_active();
    if !read_only {
        focus::note_typing();
    }
}

fn copy(state: &CodeEditorState) {
    if !state.selected().is_empty() {
        gfx::copy_text(state.selected().to_owned());
    }
}

/// Apply one event; `page` is the number of lines PageUp and PageDown move by.
fn apply(state: &mut CodeEditorState, event: &EditEvent, read_only: bool, page: isize) {
    match event {
        EditEvent::Text(t) if !read_only => {
            state.insert(&t.chars().filter(|c| !c.is_control()).collect::<String>());
        }
        EditEvent::Paste(t) if !read_only => state.insert(t),
        EditEvent::Text(_) | EditEvent::Paste(_) => {}
        EditEvent::Copy => copy(state),
        EditEvent::Cut => {
            copy(state);
            if !read_only && !state.selected().is_empty() {
                state.delete(false);
            }
        }
        &EditEvent::Key {
            key,
            shift,
            command,
        } => match key {
            Key::ArrowLeft => state.move_left(command, shift),
            Key::ArrowRight => state.move_right(command, shift),
            Key::ArrowUp => state.move_vertical(-1, shift),
            Key::ArrowDown => state.move_vertical(1, shift),
            Key::PageUp => state.move_vertical(-page, shift),
            Key::PageDown => state.move_vertical(page, shift),
            Key::Home if command => state.move_doc_start(shift),
            Key::End if command => state.move_doc_end(shift),
            Key::Home => state.move_line_start(shift),
            Key::End => state.move_line_end(shift),
            Key::A if command => state.select_all(),
            _ if read_only => {}
            Key::Backspace => state.backspace(command),
            Key::Delete => state.delete(command),
            Key::Enter => state.newline(),
            Key::Tab if shift => state.outdent(),
            Key::Tab => state.indent(),
            Key::Z if command && shift => {
                state.redo();
            }
            Key::Z if command => {
                state.undo();
            }
            Key::Y if command => {
                state.redo();
            }
            _ => {}
        },
    }
}

/// An editor filling `rect`. `error_line` is tinted; it counts from 1, like the gutter.
/// A read-only editor can be scrolled, selected and copied from.
pub fn code_editor(
    id: WidgetId,
    rect: Rect,
    state: &mut CodeEditorState,
    error_line: Option<usize>,
    read_only: bool,
) -> CodeEditorResponse {
    state.sanitize();
    refresh(state);
    let under_modal = prev_modal_layer().is_some_and(|m| current_layer() < m);
    let was_focused = !under_modal && focus::is_focused(id);
    if was_focused && !state.view.had_focus {
        state.view.editing = true;
    }
    if was_focused && state.view.editing {
        take_keys(id, read_only);
    }
    let res = interact(id, rect, true, true);
    let focused = res.focused && !under_modal;

    let frame = input::input();
    let mut follow = false;
    let mut changed = false;
    let mut entered = false;
    if !focused {
        state.view.editing = false;
        state.view.dragging = false;
    } else if frame.primary_pressed && pointer_over(rect) {
        state.view.editing = true;
        state.view.dragging = true;
        let pos = position_at(rect, state, frame.pointer);
        state.set_caret(pos, frame.shift);
    } else if res.clicked && !state.view.editing {
        // Enter or Space: the key that started editing is not typed.
        state.view.editing = true;
        entered = true;
    }

    if state.view.dragging {
        if frame.primary_down {
            let pos = position_at(rect, state, frame.pointer);
            if pos != state.caret {
                state.set_caret(pos, true);
                follow = true;
            }
            claim_drag(id);
        } else {
            state.view.dragging = false;
        }
    }

    if state.view.editing {
        take_keys(id, read_only);
        if !entered && !frame.edits.is_empty() {
            let before = (state.text.clone(), state.caret, state.anchor);
            let page = ((view_size(rect, &state.text).1 / line_height()) as isize - 1).max(1);
            for event in &frame.edits {
                if matches!(
                    event,
                    EditEvent::Key {
                        key: Key::Escape,
                        ..
                    }
                ) {
                    state.view.editing = false;
                    break;
                }
                apply(state, event, read_only, page);
            }
            changed = state.text != before.0;
            follow |= changed || (state.caret, state.anchor) != (before.1, before.2);
        }
    }
    state.view.had_focus = focused;
    refresh(state);

    let (wx, wy) = frame.wheel;
    if (wx != 0.0 || wy != 0.0) && pointer_over(rect) {
        // Shift turns the wheel sideways.
        let (wx, wy) = if frame.shift && wx == 0.0 {
            (wy, 0.0)
        } else {
            (wx, wy)
        };
        state.view.scroll.0 -= wx * 2.0 * line_height();
        state.view.scroll.1 -= wy * 2.0 * line_height();
    }
    if follow {
        scroll_to_caret(rect, state);
    }
    clamp_scroll(rect, state);

    let editing = focused && state.view.editing;
    let caret = editing && (reduce_motion() || (input::now() / BLINK_S) as i64 % 2 == 0);
    paint_code_editor(rect, state, error_line, focused, caret);
    CodeEditorResponse {
        changed,
        focused: editing,
    }
}

fn token_color(kind: TokenKind) -> Color {
    let p = theme();
    match kind {
        TokenKind::Plain => c(p.text),
        TokenKind::Comment => c(p.text_muted),
        TokenKind::Str => c(NOTE_PALETTE[5]),
        TokenKind::Number => c(NOTE_PALETTE[2]),
        TokenKind::Keyword => c(NOTE_PALETTE[4]),
        TokenKind::Call => c(NOTE_PALETTE[1]),
    }
}

/// The editor as it looks, without input (the gallery). Like the play stage it stays dark in
/// the Light theme, which the syntax colours are made for.
pub fn paint_code_editor(
    rect: Rect,
    state: &mut CodeEditorState,
    error_line: Option<usize>,
    focused: bool,
    caret: bool,
) {
    state.sanitize();
    refresh(state);
    if focused {
        paint_focus_ring(rect, radius::CONTROL, c(theme().surface));
    }
    with_theme(stage_theme(theme_kind()), || {
        paint_panel(rect, state, error_line, caret);
    });
}

fn paint_panel(rect: Rect, state: &CodeEditorState, error_line: Option<usize>, caret: bool) {
    let p = theme();
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, c(p.bg));
    draw_rounded_rectangle_lines(
        rect.x,
        rect.y,
        rect.w,
        rect.h,
        radius::CONTROL,
        1.0,
        c(p.border),
    );
    let (size, line_h) = (text_size(), line_height());
    let (sx, sy) = state.view.scroll;
    let left = text_left(rect, &state.text);
    let (view_w, view_h) = view_size(rect, &state.text);
    let selection = state.caret.min(state.anchor)..state.caret.max(state.anchor);
    gfx::push_clip(rect.x + 1.0, rect.y + 1.0, rect.w - 2.0, rect.h - 2.0);
    let mut start = 0;
    for (i, line) in state.text.split('\n').enumerate() {
        let end = start + line.len();
        let this = start;
        start = end + 1;
        let y = rect.y + PAD_Y + i as f32 * line_h - sy;
        if y + line_h <= rect.y {
            continue;
        }
        if y >= rect.bottom() {
            break;
        }
        let error = error_line == Some(i + 1);
        if error {
            draw_rectangle(
                rect.x + 1.0,
                y,
                rect.w - 2.0,
                line_h,
                with_alpha(c(p.danger), 0.2),
            );
        }
        let number = (i + 1).to_string();
        let number_w = code_line_xs(&number, size)[number.len()];
        let number_color = if error { p.danger } else { p.text_muted };
        draw_code_line(
            &[(&number, c(number_color))],
            left - NUMBER_GAP - number_w,
            y,
            line_h,
            size,
        );

        gfx::push_clip(left - 2.0, y, view_w + CARET_W + 2.0, line_h);
        let xs = code_line_xs(line, size);
        let x_of = |pos: usize| {
            let col = line[..pos - this].chars().count();
            left - sx + xs[col.min(xs.len() - 1)]
        };
        if selection.start <= end && selection.end > this && !selection.is_empty() {
            let from = x_of(selection.start.max(this));
            let mut to = x_of(selection.end.min(end));
            if selection.end > end {
                // The line break is selected too.
                to += size / 2.0;
            }
            draw_rectangle(from, y, to - from, line_h, with_alpha(c(p.accent), 0.3));
        }
        let first = state.view.tokens.partition_point(|t| t.end <= this);
        let spans: Vec<(&str, Color)> = state.view.tokens[first..]
            .iter()
            .take_while(|t| t.start < end)
            .map(|t| {
                (
                    &state.text[t.start.max(this)..t.end.min(end)],
                    token_color(t.kind),
                )
            })
            .collect();
        draw_code_line(&spans, left - sx, y, line_h, size);
        if caret && (this..=end).contains(&state.caret) {
            draw_rectangle(x_of(state.caret), y + 4.0, CARET_W, line_h - 8.0, c(p.text));
        }
        gfx::pop_clip();
    }
    // Thin bars that show where the view is; they are not dragged.
    let thumb = with_alpha(c(p.text_muted), 0.45);
    let total_h = line_count(&state.text) as f32 * line_h;
    if total_h > view_h {
        let track = rect.h - 16.0;
        let h = (track * view_h / total_h).max(24.0);
        let y = rect.y + 8.0 + (track - h) * sy / (total_h - view_h);
        draw_rounded_rectangle(rect.right() - 8.0, y, 4.0, h, 2.0, thumb);
    }
    let total_w = state.view.width + CARET_W;
    if total_w > view_w {
        let w = (view_w * view_w / total_w).max(24.0);
        let x = left + (view_w - w) * sx / (total_w - view_w);
        draw_rounded_rectangle(x, rect.bottom() - 8.0, w, 4.0, 2.0, thumb);
    }
    gfx::pop_clip();
}

#[cfg(test)]
#[path = "code_editor/widget_tests.rs"]
mod tests;
