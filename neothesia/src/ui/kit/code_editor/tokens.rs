//! A tiny colouring tokenizer for plug-in scripts. It never fails: whatever the input, the
//! tokens are contiguous, lie on character boundaries and cover the whole text.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Comment,
    Str,
    Number,
    Keyword,
    /// A name followed by `(`.
    Call,
}

/// Bytes `start..end` of the text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Token {
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}

const KEYWORDS: [&str; 13] = [
    "fn", "let", "const", "if", "else", "for", "in", "while", "loop", "return", "break",
    "continue", "switch",
];

/// The end of a quoted run that starts at `from` with `quote`: after the closing quote, or
/// where it gives up (the end of the line, or of the text for a back quote).
fn quoted_end(bytes: &[u8], from: usize, quote: u8) -> usize {
    let mut i = from + 1;
    while i < bytes.len() {
        match bytes[i] {
            b if b == quote => return i + 1,
            b'\n' if quote != b'`' => return i,
            // An escape keeps the next byte; a line break still ends the string.
            b'\\' if quote != b'`' && bytes.get(i + 1).is_some_and(|b| *b != b'\n') => i += 1,
            _ => {}
        }
        i += 1;
    }
    bytes.len()
}

/// The end of the block comment that opens at `from`; comments nest.
fn block_comment_end(bytes: &[u8], from: usize) -> usize {
    let (mut i, mut depth) = (from, 0);
    while i < bytes.len() {
        match (bytes[i], bytes.get(i + 1)) {
            (b'/', Some(b'*')) => {
                depth += 1;
                i += 2;
            }
            (b'*', Some(b'/')) => {
                depth -= 1;
                i += 2;
                if depth == 0 {
                    return i;
                }
            }
            _ => i += 1,
        }
    }
    bytes.len()
}

pub fn tokenize(text: &str) -> Vec<Token> {
    let bytes = text.as_bytes();
    let mut out: Vec<Token> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        // `i` is always on a character boundary.
        let Some(ch) = text[i..].chars().next() else {
            break;
        };
        let run = |more: fn(char) -> bool| {
            start
                + text[start..]
                    .find(|c: char| !more(c))
                    .unwrap_or(text.len() - start)
        };
        let kind = match (ch, bytes.get(i + 1)) {
            ('/', Some(b'/')) => {
                i = text[i..].find('\n').map_or(text.len(), |n| i + n);
                TokenKind::Comment
            }
            ('/', Some(b'*')) => {
                i = block_comment_end(bytes, i);
                TokenKind::Comment
            }
            ('"' | '\'' | '`', _) => {
                i = quoted_end(bytes, i, bytes[i]);
                TokenKind::Str
            }
            ('0'..='9', _) => {
                i = run(|c| c.is_alphanumeric() || c == '_');
                // A decimal point, but not the `..` of a range.
                if bytes.get(i) == Some(&b'.') && bytes.get(i + 1).is_some_and(u8::is_ascii_digit) {
                    i += 1;
                    while bytes
                        .get(i)
                        .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
                    {
                        i += 1;
                    }
                }
                TokenKind::Number
            }
            (c, _) if c.is_alphabetic() || c == '_' => {
                i = run(|c| c.is_alphanumeric() || c == '_');
                let word = &text[start..i];
                if KEYWORDS.contains(&word) || word == "true" || word == "false" {
                    TokenKind::Keyword
                } else if text[i..].trim_start_matches([' ', '\t']).starts_with('(') {
                    TokenKind::Call
                } else {
                    TokenKind::Plain
                }
            }
            (c, _) => {
                i += c.len_utf8();
                TokenKind::Plain
            }
        };
        match out.last_mut() {
            Some(last) if last.kind == TokenKind::Plain && kind == TokenKind::Plain => last.end = i,
            _ => out.push(Token {
                start,
                end: i,
                kind,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::TokenKind::*;
    use super::*;

    fn parts(text: &str) -> Vec<(&str, TokenKind)> {
        tokenize(text)
            .iter()
            .filter(|t| t.kind != Plain)
            .map(|t| (&text[t.start..t.end], t.kind))
            .collect()
    }

    fn covers(text: &str) {
        let mut at = 0;
        for t in tokenize(text) {
            assert_eq!(t.start, at, "{text:?}");
            assert!(t.end > t.start && text.is_char_boundary(t.end), "{text:?}");
            at = t.end;
        }
        assert_eq!(at, text.len(), "{text:?}");
    }

    #[test]
    fn comments_strings_numbers_keywords_and_calls() {
        assert_eq!(
            parts("let n = nearest(colour, [\"#FF3B30\"]) + 1; // one"),
            [
                ("let", Keyword),
                ("nearest", Call),
                ("\"#FF3B30\"", Str),
                ("1", Number),
                ("// one", Comment),
            ]
        );
        assert_eq!(
            parts("fn light (key) {\n  if (key > 0x7F) { send([144, 2.5]) }\n}"),
            [
                ("fn", Keyword),
                ("light", Call),
                ("if", Keyword),
                ("0x7F", Number),
                ("send", Call),
                ("144", Number),
                ("2.5", Number),
            ]
        );
    }

    #[test]
    fn digits_inside_names_and_ranges_are_not_numbers() {
        assert_eq!(parts("x1 = a2b; 1..5"), [("1", Number), ("5", Number)]);
        assert_eq!(parts("letter fnord"), []);
    }

    #[test]
    fn block_comments_and_back_quoted_strings_span_lines() {
        assert_eq!(
            parts("a /* x /* y */\nz */ b `one\ntwo` 3"),
            [
                ("/* x /* y */\nz */", Comment),
                ("`one\ntwo`", Str),
                ("3", Number)
            ]
        );
    }

    #[test]
    fn unterminated_input_stops_at_the_line_or_the_end() {
        assert_eq!(parts("\"abc\nlet"), [("\"abc", Str), ("let", Keyword)]);
        assert_eq!(
            parts("'a' 'x\n1"),
            [("'a'", Str), ("'x", Str), ("1", Number)]
        );
        assert_eq!(parts("/* open\n1"), [("/* open\n1", Comment)]);
        assert_eq!(parts("`open\n1"), [("`open\n1", Str)]);
        assert_eq!(parts("\"a\\\"b\" 2"), [("\"a\\\"b\"", Str), ("2", Number)]);
    }

    #[test]
    fn any_input_is_covered() {
        for text in [
            "",
            "\"\\",
            "'\\",
            "/",
            "/*",
            "\u{e9} = \"\u{fc}\" // \u{6f22}\u{5b57} \u{1f3b9}\r\n\tlet \u{e9}2 = 1.",
            "\t\r\n\0\u{7}",
            "\u{1f600}(\"\u{1f600}\\\u{1f600}",
        ] {
            covers(text);
        }
        // Every mix of the awkward characters.
        let alphabet = [
            '"', '\'', '`', '/', '*', '\\', '\n', '\r', '\u{e9}', '1', '.', '(', 'a',
        ];
        let mut seed = 12345u32;
        for _ in 0..2000 {
            let text: String = (0..12)
                .map(|_| {
                    seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
                    alphabet[(seed >> 16) as usize % alphabet.len()]
                })
                .collect();
            covers(&text);
        }
    }
}
