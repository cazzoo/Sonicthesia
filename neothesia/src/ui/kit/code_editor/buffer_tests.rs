use super::*;

/// `|` is the caret; `[` ... `|` or `|` ... `]` a selection.
fn state(marked: &str) -> CodeEditorState {
    let mut text = String::new();
    let (mut caret, mut anchor) = (0, None);
    for ch in marked.chars() {
        match ch {
            '|' => caret = text.len(),
            '^' => anchor = Some(text.len()),
            _ => text.push(ch),
        }
    }
    let mut s = CodeEditorState::new(&text);
    s.caret = caret;
    s.anchor = anchor.unwrap_or(caret);
    s
}

fn shown(s: &CodeEditorState) -> String {
    let mut out = s.text.clone();
    if s.anchor != s.caret && s.anchor > s.caret {
        out.insert(s.anchor, '^');
    }
    out.insert(s.caret, '|');
    if s.anchor < s.caret {
        out.insert(s.anchor, '^');
    }
    out
}

#[test]
fn set_text_normalises_line_breaks_and_resets() {
    let mut s = state("ab|c");
    s.insert("x");
    s.set_text("a\r\nb\rc\u{0}\u{7}\td");
    assert_eq!(s.text, "a\nb\nc\td");
    assert_eq!((s.caret, s.anchor), (0, 0));
    assert!(!s.undo(), "set_text clears the history");
}

#[test]
fn text_written_directly_keeps_the_caret_valid() {
    let mut s = state("abcdef|");
    s.text = "\u{e9}\r\n".into();
    s.sanitize();
    assert_eq!(s.text, "\u{e9}\n");
    assert!(s.text.is_char_boundary(s.caret) && s.caret <= s.text.len());
    s.caret = 1;
    s.sanitize();
    assert_eq!(s.caret, 0);
}

#[test]
fn moving_by_character_word_line_and_document() {
    let mut s = state("\u{e9}|a\nbb");
    s.move_left(false, false);
    assert_eq!(shown(&s), "|\u{e9}a\nbb");
    s.move_left(false, false);
    assert_eq!(shown(&s), "|\u{e9}a\nbb");
    s.move_right(false, false);
    s.move_right(false, false);
    s.move_right(false, false);
    assert_eq!(shown(&s), "\u{e9}a\n|bb");
    s.move_line_end(false);
    assert_eq!(shown(&s), "\u{e9}a\nbb|");
    s.move_line_start(false);
    assert_eq!(shown(&s), "\u{e9}a\n|bb");
    s.move_doc_start(false);
    assert_eq!(shown(&s), "|\u{e9}a\nbb");
    s.move_doc_end(false);
    assert_eq!(shown(&s), "\u{e9}a\nbb|");

    let mut s = state("let  number = 1|");
    s.move_left(true, false);
    assert_eq!(shown(&s), "let  number = |1");
    s.move_left(true, false);
    assert_eq!(shown(&s), "let  number |= 1");
    s.move_left(true, false);
    assert_eq!(shown(&s), "let  |number = 1");
    s.move_right(true, false);
    assert_eq!(shown(&s), "let  number| = 1");
}

#[test]
fn up_and_down_remember_the_column() {
    let mut s = state("abcd|e\nx\nabcdef");
    s.move_vertical(1, false);
    assert_eq!(shown(&s), "abcde\nx|\nabcdef");
    s.move_vertical(1, false);
    assert_eq!(shown(&s), "abcde\nx\nabcd|ef");
    s.move_vertical(5, false);
    assert_eq!(shown(&s), "abcde\nx\nabcdef|");
    s.move_vertical(-9, false);
    assert_eq!(shown(&s), "abcd|e\nx\nabcdef");
    s.move_vertical(-1, false);
    assert_eq!(shown(&s), "|abcde\nx\nabcdef");
}

#[test]
fn shift_selects_and_a_plain_arrow_collapses() {
    let mut s = state("a|bcd");
    s.move_right(false, true);
    s.move_right(false, true);
    assert_eq!(s.selected(), "bc");
    s.move_left(false, false);
    assert_eq!(shown(&s), "a|bcd");
    s.move_right(false, true);
    s.move_right(false, false);
    assert_eq!(shown(&s), "ab|cd");
    s.select_all();
    assert_eq!(s.selected(), "abcd");
}

#[test]
fn typing_replaces_the_selection() {
    let mut s = state("a^bc|d");
    s.insert("X");
    assert_eq!(shown(&s), "aX|d");
}

#[test]
fn backspace_and_delete() {
    let mut s = state("\u{e9}|\u{e9}");
    s.backspace(false);
    assert_eq!(shown(&s), "|\u{e9}");
    s.backspace(false);
    s.delete(false);
    assert_eq!(shown(&s), "|");
    s.delete(false);
    let mut s = state("one two| three");
    s.backspace(true);
    assert_eq!(shown(&s), "one | three");
    s.delete(true);
    assert_eq!(shown(&s), "one |");
    let mut s = state("a^b\nc|d");
    s.delete(false);
    assert_eq!(shown(&s), "a|d");
}

#[test]
fn enter_keeps_the_indent() {
    let mut s = state("  let a;|\nx");
    s.newline();
    assert_eq!(shown(&s), "  let a;\n  |\nx");
    // Inside the indent only what is before the caret is kept.
    let mut s = state(" | x");
    s.newline();
    assert_eq!(shown(&s), " \n |x".replace("|x", "| x"));
}

#[test]
fn tab_inserts_two_spaces_and_indents_selected_lines() {
    let mut s = state("a|b");
    s.indent();
    assert_eq!(shown(&s), "a  |b");
    let mut s = state("^a\nb\n|c");
    s.indent();
    assert_eq!(
        s.text, "  a\n  b\nc",
        "a line only touched at its start stays"
    );
    assert_eq!(
        s.selected(),
        "  a\n  b\n",
        "the selection covers the indent"
    );
    s.outdent();
    assert_eq!(s.text, "a\nb\nc");
    let mut s = state("\tx|\n y");
    s.outdent();
    assert_eq!(shown(&s), "x|\n y");
}

#[test]
fn undo_and_redo_group_typing_by_word() {
    let mut s = state("|");
    for ch in "ab cd".chars() {
        s.insert(&ch.to_string());
    }
    assert!(s.undo());
    assert_eq!(shown(&s), "ab|");
    assert!(s.undo());
    assert_eq!(shown(&s), "|");
    assert!(!s.undo());
    assert!(s.redo());
    assert!(s.redo());
    assert_eq!(shown(&s), "ab cd|");
    assert!(!s.redo());
    s.undo();
    s.insert("z");
    assert!(!s.redo(), "a new edit drops the redo stack");
}

#[test]
fn moving_the_caret_breaks_a_typing_group() {
    let mut s = state("|");
    s.insert("a");
    s.insert("b");
    s.move_left(false, false);
    s.insert("c");
    s.undo();
    assert_eq!(s.text, "ab");
    let mut s = state("abc|");
    s.backspace(false);
    s.backspace(false);
    s.undo();
    assert_eq!(shown(&s), "abc|");
}

#[test]
fn the_text_is_limited_to_a_plug_in_file() {
    let mut s = state("|");
    s.insert(&"\u{e9}".repeat(MAX_BYTES));
    assert!(s.text.len() <= MAX_BYTES && !s.text.is_empty());
    let len = s.text.len();
    s.insert("a");
    s.insert("\u{e9}");
    assert!(s.text.len() <= MAX_BYTES && s.text.len() >= len);
}
