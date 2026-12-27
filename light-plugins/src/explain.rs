//! Rhai's errors in plain words, with the line of the script.

use rhai::{EvalAltResult, ParseError, Position};

use crate::PluginError;

/// The functions we give to scripts.
const OURS: [&str; 2] = ["send", "nearest"];
const MAX_TYPO: usize = 2;
/// Names longer than this are cut in messages and get no suggestion: comparing them is slow.
const MAX_NAME_CHARS: usize = 40;

pub(crate) fn parse_error(e: ParseError) -> PluginError {
    PluginError {
        line: e.position().line(),
        message: e.err_type().to_string(),
    }
}

/// `own` are the script's function names, for suggestions.
pub(crate) fn explain(mut e: EvalAltResult, own: &[&str]) -> PluginError {
    // The line that failed is the innermost one, not where the outer call was made.
    while let EvalAltResult::ErrorInFunctionCall(.., inner, _) = e {
        e = *inner;
    }
    let line = e.position().line();
    let message = match &e {
        EvalAltResult::ErrorTooManyOperations(..) | EvalAltResult::ErrorTerminated(..) => {
            "This takes too long. Is there a loop that never ends?".into()
        }
        EvalAltResult::ErrorTooManyVariables(..) => "This makes too many variables".into(),
        EvalAltResult::ErrorStackOverflow(..) => "A function calls itself too many times".into(),
        EvalAltResult::ErrorDataTooLarge(..) => {
            "This makes a list or a text that is too big".into()
        }
        EvalAltResult::ErrorFunctionNotFound(signature, _) => unknown(signature, own),
        EvalAltResult::ErrorRuntime(text, _) => text.to_string(),
        _ => {
            e.set_position(Position::NONE);
            e.to_string()
        }
    };
    PluginError { line, message }
}

/// `signature` is like `sned (array)`.
fn unknown(signature: &str, own: &[&str]) -> String {
    let name = signature.split([' ', '(']).next().unwrap_or(signature);
    if name.chars().count() > MAX_NAME_CHARS {
        let start: String = name.chars().take(MAX_NAME_CHARS).collect();
        return format!("“{start}…” does not exist.");
    }
    let known = || {
        let short = |n: &&str| n.chars().count() <= MAX_NAME_CHARS;
        OURS.iter().chain(own).copied().filter(short)
    };
    if !name.starts_with(|c: char| c.is_alphabetic() || c == '_')
        || known().any(|candidate| candidate == name)
    {
        return format!("“{name}” cannot be used with these values");
    }
    let suggestion = known()
        .map(|candidate| (distance(name, candidate), candidate))
        .filter(|&(d, _)| d <= MAX_TYPO)
        .min_by_key(|&(d, _)| d);
    match suggestion {
        Some((_, close)) => format!("“{name}” does not exist. Did you mean “{close}”?"),
        None => format!("“{name}” does not exist."),
    }
}

/// Edit distance.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &cb) in b.iter().enumerate() {
            let replace = diagonal + usize::from(ca != cb);
            diagonal = row[j + 1];
            row[j + 1] = replace.min(row[j] + 1).min(row[j + 1] + 1);
        }
    }
    row[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edit_distance() {
        assert_eq!(distance("sned", "send"), 2);
        assert_eq!(distance("sen", "send"), 1);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("nearest", "nearest"), 0);
    }
}
