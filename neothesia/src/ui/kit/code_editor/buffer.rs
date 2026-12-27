//! The text being edited: caret, selection, history and scroll. No drawing, no input.

/// A script is part of a plug-in file, which is at most this long.
pub const MAX_BYTES: usize = 64 * 1024;
const INDENT: &str = "  ";
const MAX_HISTORY: usize = 200;

/// The kind of the last edit, so that a run of the same kind is one step to undo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Typing,
    Backspace,
    Delete,
    Other,
}

#[derive(Clone, Debug)]
struct Snapshot {
    text: String,
    caret: usize,
    anchor: usize,
}

/// The text of a [`code_editor`](super::code_editor) and everything it remembers.
#[derive(Clone, Debug, Default)]
pub struct CodeEditorState {
    pub text: String,
    /// Byte offsets; `anchor == caret` when nothing is selected.
    pub(super) caret: usize,
    pub(super) anchor: usize,
    /// The column Up and Down aim for.
    goal: Option<usize>,
    undo: Vec<Snapshot>,
    redo: Vec<Snapshot>,
    /// The last edit and where it left the caret.
    last: Option<(Step, usize)>,
    pub(super) view: super::View,
}

/// Line breaks become `\n`; other control characters but Tab are dropped.
fn clean(s: &str) -> String {
    s.replace("\r\n", "\n")
        .chars()
        .map(|c| if c == '\r' { '\n' } else { c })
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
        .collect()
}

/// The longest start of `s` that is at most `max` bytes.
fn head(s: &str, max: usize) -> &str {
    let mut n = max.min(s.len());
    while !s.is_char_boundary(n) {
        n -= 1;
    }
    &s[..n]
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Class {
    Space,
    Word,
    Other,
}

fn class(c: char) -> Class {
    if c.is_whitespace() {
        Class::Space
    } else if c.is_alphanumeric() || c == '_' {
        Class::Word
    } else {
        Class::Other
    }
}

impl CodeEditorState {
    pub fn new(text: &str) -> Self {
        let mut s = Self::default();
        s.set_text(text);
        s
    }

    /// Replace the whole text: caret and scroll at the start, no history.
    pub fn set_text(&mut self, text: &str) {
        let text = clean(text);
        *self = CodeEditorState {
            text: head(&text, MAX_BYTES).to_owned(),
            ..Self::default()
        };
    }

    /// `text` is public: keep it clean and the caret on a character of it.
    pub(super) fn sanitize(&mut self) {
        if self
            .text
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
        {
            self.text = clean(&self.text);
        }
        for pos in [&mut self.caret, &mut self.anchor] {
            *pos = head(&self.text, *pos).len();
        }
    }

    pub(super) fn scroll(&self) -> (f32, f32) {
        self.view.scroll
    }

    fn selection(&self) -> std::ops::Range<usize> {
        self.caret.min(self.anchor)..self.caret.max(self.anchor)
    }

    pub fn selected(&self) -> &str {
        &self.text[self.selection()]
    }

    fn line_start(&self, pos: usize) -> usize {
        self.text[..pos].rfind('\n').map_or(0, |i| i + 1)
    }

    fn line_end(&self, pos: usize) -> usize {
        self.text[pos..]
            .find('\n')
            .map_or(self.text.len(), |i| pos + i)
    }

    /// `(line, column in characters)` of a position.
    pub(super) fn line_col(&self, pos: usize) -> (usize, usize) {
        let start = self.line_start(pos);
        (
            self.text[..start].matches('\n').count(),
            self.text[start..pos].chars().count(),
        )
    }

    /// The position of `col` on `line`, both clamped to the text.
    pub(super) fn position(&self, line: usize, col: usize) -> usize {
        let mut start = 0;
        for _ in 0..line {
            match self.text[start..].find('\n') {
                Some(i) => start += i + 1,
                None => break,
            }
        }
        let line = &self.text[start..self.line_end(start)];
        start + line.char_indices().nth(col).map_or(line.len(), |(i, _)| i)
    }

    /// Put the caret at `pos`, keeping the anchor when selecting.
    pub(super) fn set_caret(&mut self, pos: usize, select: bool) {
        self.caret = pos;
        if !select {
            self.anchor = pos;
        }
        self.goal = None;
        self.last = None;
    }

    /// Select the bytes from `anchor` to `caret` (the gallery).
    pub(in crate::ui::kit) fn select(&mut self, anchor: usize, caret: usize) {
        self.anchor = anchor;
        self.caret = caret;
        self.sanitize();
    }

    pub(super) fn select_all(&mut self) {
        self.set_caret(0, false);
        self.set_caret(self.text.len(), true);
    }

    fn prev_pos(&self, pos: usize, word: bool) -> usize {
        let mut before = self.text[..pos].char_indices().rev().peekable();
        let Some((mut at, first)) = before.next() else {
            return 0;
        };
        if !word {
            return at;
        }
        let mut kind = class(first);
        for (i, c) in before {
            if class(c) != kind {
                if kind != Class::Space {
                    break;
                }
                kind = class(c);
            }
            at = i;
        }
        at
    }

    fn next_pos(&self, pos: usize, word: bool) -> usize {
        let mut after = self.text[pos..].chars();
        let Some(first) = after.next() else {
            return self.text.len();
        };
        let mut at = pos + first.len_utf8();
        if !word {
            return at;
        }
        let mut kind = class(first);
        for c in after {
            if class(c) != kind {
                if kind != Class::Space {
                    break;
                }
                kind = class(c);
            }
            at += c.len_utf8();
        }
        at
    }

    pub(super) fn move_left(&mut self, word: bool, select: bool) {
        let pos = if !select && self.caret != self.anchor {
            self.selection().start
        } else {
            self.prev_pos(self.caret, word)
        };
        self.set_caret(pos, select);
    }

    pub(super) fn move_right(&mut self, word: bool, select: bool) {
        let pos = if !select && self.caret != self.anchor {
            self.selection().end
        } else {
            self.next_pos(self.caret, word)
        };
        self.set_caret(pos, select);
    }

    /// Down by `lines` (up when negative). Past the first or last line: to the text's end.
    pub(super) fn move_vertical(&mut self, lines: isize, select: bool) {
        let (line, col) = self.line_col(self.caret);
        let goal = self.goal.unwrap_or(col);
        let last = self.text.matches('\n').count() as isize;
        let target = line as isize + lines;
        let pos = if target < 0 && line == 0 {
            0
        } else if target > last && line as isize == last {
            self.text.len()
        } else {
            self.position(target.clamp(0, last) as usize, goal)
        };
        self.set_caret(pos, select);
        self.goal = Some(goal);
    }

    pub(super) fn move_line_start(&mut self, select: bool) {
        self.set_caret(self.line_start(self.caret), select);
    }

    pub(super) fn move_line_end(&mut self, select: bool) {
        self.set_caret(self.line_end(self.caret), select);
    }

    pub(super) fn move_doc_start(&mut self, select: bool) {
        self.set_caret(0, select);
    }

    pub(super) fn move_doc_end(&mut self, select: bool) {
        self.set_caret(self.text.len(), select);
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            text: self.text.clone(),
            caret: self.caret,
            anchor: self.anchor,
        }
    }

    /// Remember the text before an edit, unless it continues the last one.
    fn record(&mut self, step: Step) {
        let continues = step != Step::Other
            && self.last == Some((step, self.caret))
            && self.anchor == self.caret;
        if !continues {
            self.undo.push(self.snapshot());
            if self.undo.len() > MAX_HISTORY {
                self.undo.remove(0);
            }
        }
        self.redo.clear();
    }

    /// Replace `range` and leave the caret after the new text.
    fn replace(&mut self, range: std::ops::Range<usize>, with: &str, step: Step) {
        self.record(step);
        let end = range.start + with.len();
        self.text.replace_range(range, with);
        self.caret = end;
        self.anchor = end;
        self.goal = None;
        self.last = Some((step, end));
    }

    /// Type or paste `s` over the selection, as much of it as the size limit allows.
    pub(super) fn insert(&mut self, s: &str) {
        let s = clean(s);
        let range = self.selection();
        let room = MAX_BYTES.saturating_sub(self.text.len() - range.len());
        let s = head(&s, room);
        if s.is_empty() {
            return;
        }
        let mut chars = s.chars();
        let step = match (chars.next(), chars.next()) {
            (Some(c), None) if c != '\n' => Step::Typing,
            _ => Step::Other,
        };
        // A space after a word starts a new step.
        if step == Step::Typing
            && s.trim().is_empty()
            && !self.text[..range.start].ends_with(char::is_whitespace)
        {
            self.last = None;
        }
        self.replace(range, s, step);
    }

    pub(super) fn backspace(&mut self, word: bool) {
        let mut range = self.selection();
        let mut step = Step::Other;
        if range.is_empty() {
            range.start = self.prev_pos(range.end, word);
            if !word {
                step = Step::Backspace;
            }
        }
        if !range.is_empty() {
            self.replace(range, "", step);
        }
    }

    pub(super) fn delete(&mut self, word: bool) {
        let mut range = self.selection();
        let mut step = Step::Other;
        if range.is_empty() {
            range.end = self.next_pos(range.start, word);
            if !word {
                step = Step::Delete;
            }
        }
        if !range.is_empty() {
            self.replace(range, "", step);
        }
    }

    /// A new line with the indent of the current one.
    pub(super) fn newline(&mut self) {
        let start = self.selection().start;
        let line = &self.text[self.line_start(start)..start];
        let indent = &line[..line.len() - line.trim_start_matches([' ', '\t']).len()];
        let s = format!("\n{indent}");
        self.insert(&s);
    }

    /// The starts of the lines the selection touches.
    fn selected_lines(&self) -> Vec<usize> {
        let range = self.selection();
        let mut at = self.line_start(range.start);
        let mut out = vec![at];
        while let Some(i) = self.text[at..].find('\n') {
            at += i + 1;
            if at >= range.end {
                break;
            }
            out.push(at);
        }
        out
    }

    /// Two spaces at the caret, or before every line of a selection over several lines.
    pub(super) fn indent(&mut self) {
        if !self.selected().contains('\n') {
            return self.insert(INDENT);
        }
        let lines = self.selected_lines();
        if self.text.len() + lines.len() * INDENT.len() > MAX_BYTES {
            return;
        }
        self.record(Step::Other);
        let start = self.selection().start;
        for &at in lines.iter().rev() {
            self.text.insert_str(at, INDENT);
            for pos in [&mut self.caret, &mut self.anchor] {
                // A selection that starts at a line start keeps covering it.
                if *pos > at || (*pos == at && *pos != start) {
                    *pos += INDENT.len();
                }
            }
        }
        self.last = None;
    }

    /// Take up to two spaces (or one tab) off the front of the current or selected lines.
    pub(super) fn outdent(&mut self) {
        let cuts: Vec<(usize, usize)> = self
            .selected_lines()
            .into_iter()
            .filter_map(|at| {
                let line = &self.text[at..];
                let n = if line.starts_with('\t') {
                    1
                } else {
                    line.bytes()
                        .take(INDENT.len())
                        .take_while(|b| *b == b' ')
                        .count()
                };
                (n > 0).then_some((at, n))
            })
            .collect();
        if cuts.is_empty() {
            return;
        }
        self.record(Step::Other);
        for &(at, n) in cuts.iter().rev() {
            self.text.replace_range(at..at + n, "");
            for pos in [&mut self.caret, &mut self.anchor] {
                if *pos > at {
                    *pos -= n.min(*pos - at);
                }
            }
        }
        self.last = None;
    }

    fn restore(&mut self, s: Snapshot) {
        self.text = s.text;
        self.caret = s.caret;
        self.anchor = s.anchor;
        self.goal = None;
        self.last = None;
    }

    pub(super) fn undo(&mut self) -> bool {
        let Some(s) = self.undo.pop() else {
            return false;
        };
        self.redo.push(self.snapshot());
        self.restore(s);
        true
    }

    pub(super) fn redo(&mut self) -> bool {
        let Some(s) = self.redo.pop() else {
            return false;
        };
        self.undo.push(self.snapshot());
        self.restore(s);
        true
    }
}

#[cfg(test)]
#[path = "buffer_tests.rs"]
mod tests;
