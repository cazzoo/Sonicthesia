//! Styled text: type styles with tracking and uppercase, ellipsis, wrapping.
//!
//! Measuring and drawing share one layout path, so widths agree.

use std::borrow::Cow;

use neothesia_core::design::studio::{TextStyle, TypeSpec};

use super::Color;
use super::text::{draw_spaced, font_for, measure_spaced};

const ELLIPSIS: &str = "\u{2026}";

fn prepare<'a>(text: &'a str, spec: &TypeSpec) -> Cow<'a, str> {
    if spec.uppercase {
        Cow::Owned(text.to_uppercase())
    } else {
        Cow::Borrowed(text)
    }
}

fn width_of(text: &str, spec: &TypeSpec) -> f32 {
    measure_spaced(
        &prepare(text, spec),
        font_for(spec.family, spec.weight),
        spec.size,
        spec.tracking_em * spec.size,
    )
    .width
}

/// Width of `text` drawn in `style`, in virtual px.
pub fn text_width(text: &str, style: TextStyle) -> f32 {
    width_of(text, &style.spec())
}

/// Draw `text` with its glyphs vertically centred in `[top, top + line_height]`.
/// Returns the drawn width.
pub fn draw_styled(text: &str, x: f32, top: f32, style: TextStyle, color: Color) -> f32 {
    let spec = style.spec();
    if text.is_empty() {
        return 0.0;
    }
    let font = font_for(spec.family, spec.weight);
    let spacing = spec.tracking_em * spec.size;
    let shown = prepare(text, &spec);
    // `offset_y` is the baseline's distance from the top of the text; the
    // font's line box is taller than the glyphs, so centre it in the line.
    let probe = measure_spaced("Hx", font, spec.size, 0.0);
    let ascent = probe.offset_y;
    let baseline = top + (spec.line_height - spec.size) / 2.0 + ascent;
    draw_spaced(&shown, x, baseline, spec.size, font, color, spacing).width
}

/// `text`, trimmed with a trailing `…` so it fits in `max_w`. Returns an empty
/// string when not even `…` fits.
pub fn ellipsize(text: &str, style: TextStyle, max_w: f32) -> Cow<'_, str> {
    ellipsize_spec(text, &style.spec(), max_w)
}

fn ellipsize_spec<'a>(text: &'a str, spec: &TypeSpec, max_w: f32) -> Cow<'a, str> {
    if max_w <= 0.0 || width_of(ELLIPSIS, spec) > max_w {
        return Cow::Borrowed("");
    }
    if width_of(text, spec) <= max_w {
        return Cow::Borrowed(text);
    }
    let bounds: Vec<usize> = text
        .char_indices()
        .map(|(i, _)| i)
        .chain(Some(text.len()))
        .collect();
    // Largest prefix (in chars) whose text plus `…` fits.
    let (mut lo, mut hi) = (0, bounds.len() - 1);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate = format!("{}{ELLIPSIS}", &text[..bounds[mid]]);
        if width_of(&candidate, spec) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    let kept = text[..bounds[lo]].trim_end();
    Cow::Owned(format!("{kept}{ELLIPSIS}"))
}

/// Largest prefix of `word` (at least one char) that fits `max_w`.
fn fitting_prefix(word: &str, spec: &TypeSpec, max_w: f32) -> usize {
    let bounds: Vec<usize> = word
        .char_indices()
        .map(|(i, _)| i)
        .skip(1)
        .chain(Some(word.len()))
        .collect();
    let (mut lo, mut hi) = (0, bounds.len() - 1);
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        if width_of(&word[..bounds[mid]], spec) <= max_w {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    bounds[lo]
}

/// Greedy wrap on whitespace; words wider than `max_w` break at characters.
/// When `max_lines` cuts text off, the last kept line is ellipsized.
pub fn wrap_lines(
    text: &str,
    style: TextStyle,
    max_w: f32,
    max_lines: Option<usize>,
) -> Vec<String> {
    let spec = style.spec();
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let mut rest = word;
        loop {
            let joined = if current.is_empty() {
                rest.to_owned()
            } else {
                format!("{current} {rest}")
            };
            if width_of(&joined, &spec) <= max_w {
                current = joined;
                break;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                continue;
            }
            // A lone word too wide for a line: break it.
            let cut = fitting_prefix(rest, &spec, max_w);
            lines.push(rest[..cut].to_owned());
            rest = &rest[cut..];
            if rest.is_empty() {
                break;
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }

    if let Some(max) = max_lines
        && lines.len() > max
    {
        lines.truncate(max);
        if let Some(last) = lines.last_mut() {
            // Re-add the cut-off tail so the ellipsis marks where text ends.
            let with_more = format!("{last}{ELLIPSIS}");
            *last = if width_of(&with_more, &spec) <= max_w {
                with_more
            } else {
                ellipsize_spec(&with_more, &spec, max_w).into_owned()
            };
        }
    }
    lines
}

/// Draw wrapped text; returns the height used (`lines * line_height`).
pub fn draw_wrapped(
    text: &str,
    x: f32,
    top: f32,
    max_w: f32,
    style: TextStyle,
    color: Color,
    max_lines: Option<usize>,
) -> f32 {
    let line_height = style.spec().line_height;
    let lines = wrap_lines(text, style, max_w, max_lines);
    for (i, line) in lines.iter().enumerate() {
        draw_styled(line, x, top + i as f32 * line_height, style, color);
    }
    lines.len() as f32 * line_height
}

/// Draw one line of text, ellipsized to `max_w`. Returns the drawn width.
pub fn draw_styled_ellipsized(
    text: &str,
    x: f32,
    top: f32,
    max_w: f32,
    style: TextStyle,
    color: Color,
) -> f32 {
    draw_styled(&ellipsize(text, style, max_w), x, top, style, color)
}

#[cfg(test)]
mod tests {
    use super::*;
    use TextStyle::{Body, Overline};

    const COPY: &str =
        "Connect your keyboard with a USB cable, then press any key to check it works.";

    #[test]
    fn ellipsize_keeps_fitting_text() {
        assert_eq!(ellipsize("Canon in D", Body, 1000.0), "Canon in D");
    }

    #[test]
    fn ellipsize_trims_and_fits() {
        let r = ellipsize(
            "Gymnop\u{e9}die No. 1 \u{2014} Lent et douloureux",
            Body,
            200.0,
        );
        assert!(r.ends_with('\u{2026}'), "{r}");
        assert!(text_width(&r, Body) <= 200.0);
    }

    #[test]
    fn ellipsize_degenerate_widths() {
        for w in [0.0, -5.0, text_width("\u{2026}", Body) - 1.0] {
            assert_eq!(ellipsize("Canon in D", Body, w), "", "{w}");
        }
        let cjk = "\u{591c}\u{66f2}".repeat(4);
        let r = ellipsize(&cjk, Body, 60.0);
        assert!(r.ends_with('\u{2026}'), "{r}");
    }

    #[test]
    fn wrap_respects_width() {
        let lines = wrap_lines(COPY, Body, 300.0, None);
        assert!(lines.len() > 1);
        for l in &lines {
            assert!(text_width(l, Body) <= 300.0, "{l}");
        }
    }

    #[test]
    fn wrap_breaks_long_words() {
        let path = "/home/user/Music/Songs/very_long_folder_name/another/file.mid";
        let lines = wrap_lines(path, Body, 200.0, None);
        assert!(lines.len() > 1);
        for l in &lines {
            assert!(text_width(l, Body) <= 200.0, "{l}");
        }
        assert_eq!(lines.join(""), path);
    }

    #[test]
    fn wrap_max_lines_ellipsizes() {
        let lines = wrap_lines(COPY, Body, 200.0, Some(2));
        assert_eq!(lines.len(), 2);
        assert!(lines[1].ends_with('\u{2026}'), "{lines:?}");
        assert!(text_width(&lines[1], Body) <= 200.0);
    }

    #[test]
    fn uppercase_style_measures_uppercase() {
        assert_eq!(
            text_width("continue", Overline),
            text_width("CONTINUE", Overline)
        );
    }
}
