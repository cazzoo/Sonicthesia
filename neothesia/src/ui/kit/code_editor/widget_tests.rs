use egui::Key;

use super::*;
use crate::gfx::{EditEvent, KeyCode};
use crate::ui::kit::testing::*;
use crate::ui::kit::{FrameInput, consume, focus, focused, interact, reset};

const R: Rect = Rect::new(0.0, 0.0, 600.0, 300.0);

fn id() -> WidgetId {
    WidgetId::new("code")
}

fn text(t: &str) -> FrameInput {
    FrameInput {
        edits: vec![EditEvent::Text(t.into())],
        ..FrameInput::default()
    }
}

/// A key as `gfx` reports it: in the key list (if the app knows it) and as an edit event.
fn key_with(key: Key, shift: bool, command: bool) -> FrameInput {
    let code = [
        (Key::Escape, KeyCode::Escape),
        (Key::Enter, KeyCode::Enter),
        (Key::Space, KeyCode::Space),
        (Key::Tab, KeyCode::Tab),
        (Key::ArrowLeft, KeyCode::Left),
        (Key::ArrowRight, KeyCode::Right),
        (Key::ArrowUp, KeyCode::Up),
        (Key::ArrowDown, KeyCode::Down),
        (Key::Z, KeyCode::Z),
    ]
    .into_iter()
    .find(|(k, _)| *k == key);
    FrameInput {
        keys: code.map(|c| c.1).into_iter().collect(),
        shift,
        edits: vec![EditEvent::Key {
            key,
            shift,
            command,
        }],
        ..FrameInput::default()
    }
}

fn key(k: Key) -> FrameInput {
    key_with(k, false, false)
}

fn run(input: FrameInput, s: &mut CodeEditorState) -> CodeEditorResponse {
    run_with(input, s, None, false)
}

fn run_with(
    input: FrameInput,
    s: &mut CodeEditorState,
    error: Option<usize>,
    read_only: bool,
) -> CodeEditorResponse {
    let mut out = CodeEditorResponse::default();
    frame(input, || out = code_editor(id(), R, s, error, read_only));
    out
}

/// Click at the far right of the first line: focused, caret at its end.
fn click_end_of_first_line(s: &mut CodeEditorState) {
    reset();
    run(FrameInput::default(), s);
    run(press(590.0, 30.0), s);
    run(release(590.0, 30.0), s);
}

#[test]
fn types_only_when_focused_and_reports_changes() {
    reset();
    let mut s = CodeEditorState::new("");
    assert_eq!(run(text("a"), &mut s), CodeEditorResponse::default());
    assert_eq!(s.text, "");
    click_end_of_first_line(&mut s);
    let r = run(text("let x"), &mut s);
    assert!(r.changed && r.focused);
    assert_eq!(s.text, "let x");
    let r = run(FrameInput::default(), &mut s);
    assert!(!r.changed && r.focused);
    assert!(focus::text_focused());
}

#[test]
fn shortcuts_of_the_app_do_not_see_the_keys() {
    let mut s = CodeEditorState::new("ab");
    click_end_of_first_line(&mut s);
    let other = Rect::new(0.0, 400.0, 100.0, 48.0);
    for k in [
        Key::Space,
        Key::ArrowLeft,
        Key::ArrowUp,
        Key::Z,
        Key::Enter,
        Key::Tab,
    ] {
        let mut seen = Vec::new();
        let mut clicked = false;
        frame(key(k), || {
            code_editor(id(), R, &mut s, None, false);
            clicked = interact(WidgetId::new("o"), other, true, true).clicked;
            seen = [
                KeyCode::Space,
                KeyCode::Left,
                KeyCode::Up,
                KeyCode::Z,
                KeyCode::Enter,
                KeyCode::Tab,
            ]
            .into_iter()
            .filter(|k| consume(*k))
            .collect();
        });
        assert!(seen.is_empty() && !clicked, "{k:?}: {seen:?}");
        assert_eq!(focused(), Some(id()), "{k:?} moved the focus");
    }
}

#[test]
fn escape_leaves_the_field_so_tab_moves_on() {
    let mut s = CodeEditorState::new("ab");
    reset();
    let other = WidgetId::new("o");
    let both = |input: FrameInput, s: &mut CodeEditorState| {
        let mut out = (CodeEditorResponse::default(), false);
        frame(input, || {
            out.0 = code_editor(id(), R, s, None, false);
            interact(other, Rect::new(0.0, 400.0, 100.0, 48.0), true, true);
            out.1 = consume(KeyCode::Escape);
        });
        out
    };
    both(FrameInput::default(), &mut s);
    both(press(590.0, 30.0), &mut s);
    both(release(590.0, 30.0), &mut s);
    let (r, escape_left) = both(key(Key::Escape), &mut s);
    assert!(!r.focused && !escape_left, "Escape is the editor's");
    let (r, _) = both(text("x"), &mut s);
    assert!(!r.changed);
    // Not editing: Enter goes back in, without adding a line.
    both(key(Key::Enter), &mut s);
    let (r, _) = both(FrameInput::default(), &mut s);
    assert!(r.focused);
    assert_eq!(s.text, "ab");
    both(key(Key::Escape), &mut s);
    both(key(Key::Tab), &mut s);
    both(FrameInput::default(), &mut s);
    assert_eq!(focused(), Some(other));
    assert_eq!(s.text, "ab");
}

#[test]
fn tab_types_spaces_and_focus_by_keyboard_starts_editing() {
    reset();
    let mut s = CodeEditorState::new("a");
    run(FrameInput::default(), &mut s);
    run(keys(&[KeyCode::Tab]), &mut s);
    assert!(run(FrameInput::default(), &mut s).focused);
    run(key(Key::Tab), &mut s);
    assert_eq!(s.text, "  a");
}

#[test]
fn enter_delete_select_all_undo_and_redo() {
    let mut s = CodeEditorState::new("  ab");
    click_end_of_first_line(&mut s);
    run(key(Key::Enter), &mut s);
    run(text("c"), &mut s);
    assert_eq!(s.text, "  ab\n  c");
    run(key(Key::Backspace), &mut s);
    run(key_with(Key::Z, false, true), &mut s);
    assert_eq!(s.text, "  ab\n  c");
    run(key_with(Key::Z, true, true), &mut s);
    assert_eq!(s.text, "  ab\n  ");
    run(key_with(Key::Y, false, true), &mut s);
    run(key_with(Key::A, false, true), &mut s);
    run(key(Key::Delete), &mut s);
    assert_eq!(s.text, "");
}

#[test]
fn copy_cut_and_paste() {
    let mut s = CodeEditorState::new("abc");
    click_end_of_first_line(&mut s);
    let event = |e| FrameInput {
        edits: vec![e],
        ..FrameInput::default()
    };
    crate::gfx::take_copied();
    run(event(EditEvent::Copy), &mut s);
    assert_eq!(crate::gfx::take_copied(), None, "nothing selected");
    run(key_with(Key::ArrowLeft, true, false), &mut s);
    let r = run(event(EditEvent::Copy), &mut s);
    assert!(!r.changed);
    assert_eq!(crate::gfx::take_copied().as_deref(), Some("c"));
    run(event(EditEvent::Cut), &mut s);
    assert_eq!(s.text, "ab");
    run(event(EditEvent::Paste("1\r\n2".into())), &mut s);
    assert_eq!(s.text, "ab1\n2");
}

#[test]
fn read_only_can_select_and_copy_but_not_change() {
    let mut s = CodeEditorState::new("abc");
    reset();
    run_with(FrameInput::default(), &mut s, None, true);
    run_with(press(590.0, 30.0), &mut s, None, true);
    run_with(release(590.0, 30.0), &mut s, None, true);
    for input in [
        text("x"),
        key(Key::Enter),
        key(Key::Backspace),
        key(Key::Delete),
    ] {
        assert!(!run_with(input, &mut s, None, true).changed);
    }
    run_with(key_with(Key::A, false, true), &mut s, None, true);
    crate::gfx::take_copied();
    run_with(
        FrameInput {
            edits: vec![EditEvent::Cut],
            ..FrameInput::default()
        },
        &mut s,
        None,
        true,
    );
    assert_eq!(s.text, "abc");
    assert_eq!(crate::gfx::take_copied().as_deref(), Some("abc"));
    // Tab is not an edit here, so it moves focus as usual.
    frame(key(Key::Tab), || {
        code_editor(id(), R, &mut s, None, true);
        assert!(consume(KeyCode::Tab));
    });
}

#[test]
fn click_places_the_caret_and_drag_selects() {
    let mut s = CodeEditorState::new("abcdef\nghij");
    reset();
    run(FrameInput::default(), &mut s);
    let x = |col: usize| text_left(R, &s.text) + col_x("abcdef", col);
    let (y0, y1) = (line_center(R, 0), line_center(R, 1));
    let (x2, x4) = (x(2) + 1.0, x(4) + 1.0);
    run(press(x2, y0), &mut s);
    run(release(x2, y0), &mut s);
    assert_eq!((s.caret, s.anchor), (2, 2));
    run(press(x2, y0), &mut s);
    run(
        FrameInput {
            primary_down: true,
            ..at(x4, y1)
        },
        &mut s,
    );
    run(release(x4, y1), &mut s);
    assert_eq!(s.selected(), "cdef\nghij");
    // Shift-click extends from the anchor.
    run(
        FrameInput {
            shift: true,
            ..press(x4, y0)
        },
        &mut s,
    );
    run(release(x4, y0), &mut s);
    assert_eq!(s.selected(), "cd");
    // A press elsewhere takes the keyboard away.
    run(press(900.0, 900.0), &mut s);
    assert!(!run(FrameInput::default(), &mut s).focused);
}

#[test]
fn scrolls_to_the_caret_and_by_wheel_in_both_directions() {
    let long = "x".repeat(200);
    let mut s = CodeEditorState::new(&format!("{long}\n{}", "l\n".repeat(60)));
    click_end_of_first_line(&mut s);
    assert_eq!(s.scroll(), (0.0, 0.0));
    run(key_with(Key::End, false, true), &mut s);
    assert!(
        s.scroll().1 > 0.0 && s.scroll().0 == 0.0,
        "{:?}",
        s.scroll()
    );
    run(key_with(Key::Home, false, true), &mut s);
    run(key(Key::End), &mut s);
    assert!(
        s.scroll().0 > 0.0 && s.scroll().1 == 0.0,
        "{:?}",
        s.scroll()
    );
    let wheel = |x, y| FrameInput {
        wheel: (x, y),
        ..at(100.0, 100.0)
    };
    run(wheel(100.0, -2.0), &mut s);
    assert!(
        s.scroll().0 == 0.0 && s.scroll().1 > 0.0,
        "{:?}",
        s.scroll()
    );
    run(wheel(0.0, 1000.0), &mut s);
    assert_eq!(s.scroll(), (0.0, 0.0), "clamped");
    // PageDown moves by the visible lines.
    run(key_with(Key::Home, false, true), &mut s);
    run(key(Key::PageDown), &mut s);
    let line = s.text[..s.caret].matches('\n').count();
    assert!((5..12).contains(&line), "{line}");
    run(key(Key::PageUp), &mut s);
    assert_eq!(s.caret, 0);
}

#[test]
fn draws_any_content_and_error_line() {
    reset();
    for t in ["", "\"open\n/* \u{e9} \u{1f3b9}\t\r\n", "a\n\n"] {
        let mut s = CodeEditorState::new("");
        s.text = t.into();
        run_with(FrameInput::default(), &mut s, Some(99), false);
        run_with(FrameInput::default(), &mut s, Some(0), true);
    }
}
