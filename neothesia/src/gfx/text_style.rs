//! Styled text: type styles with tracking and uppercase, ellipsis, wrapping.
//!
//! Measuring and drawing share one layout path, so widths agree.

use std::borrow::Cow;

use neothesia_core::design::studio::{TextStyle, TypeSpec};

use super::text::{draw_spaced, font_for, measure_spaced, row_height};
use super::{Color, draw_line};
use crate::note_style::{Accidental, NoteName};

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

/// `(row_height, ascent)` of `style` in virtual px: the font's row box and the
/// baseline's distance from its top.
pub(crate) fn line_metrics(style: TextStyle) -> (f32, f32) {
    let spec = style.spec();
    let font = font_for(spec.family, spec.weight);
    let ascent = measure_spaced("Hx", font, spec.size, 0.0).offset_y;
    (row_height("Hx", font, spec.size), ascent)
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
    #[cfg(test)]
    record::push(
        &shown,
        x,
        top,
        width_of(&shown, &spec),
        spec.line_height,
        color.a * super::opacity(),
    );
    let (row_height, ascent) = line_metrics(style);
    // Centre the font's row box (not the em size) in the line.
    let baseline = top + (spec.line_height - row_height) / 2.0 + ascent;
    let drawn = draw_spaced(&shown, x, baseline, spec.size, font, color, spacing).width;
    // Without a window nothing is measured; tests get the width layout would see.
    #[cfg(test)]
    let drawn = if drawn == 0.0 {
        width_of(&shown, &spec)
    } else {
        drawn
    };
    drawn
}

// The bundled fonts have no sharp or flat sign, so note names draw them as strokes, sized
// from the text: all lengths are fractions of the font size.
pub const ACCIDENTAL_W: f32 = 0.44;
const ACCIDENTAL_GAP: f32 = 0.06;

/// Width of `name` drawn in `style` by [`draw_note_name`].
pub fn note_name_width(name: &NoteName, style: TextStyle) -> f32 {
    let letters = text_width(name.letter, style);
    match name.accidental {
        Accidental::Natural => letters,
        Accidental::Sharp | Accidental::Flat => {
            letters + style.spec().size * (ACCIDENTAL_GAP + ACCIDENTAL_W)
        }
    }
}

/// Draw `text` centred on `cx` with its baseline at `baseline_y`.
pub fn draw_styled_centred(text: &str, cx: f32, baseline_y: f32, style: TextStyle, color: Color) {
    let (row_height, ascent) = line_metrics(style);
    let top = baseline_y - ascent - (style.spec().line_height - row_height) / 2.0;
    draw_styled(text, cx - text_width(text, style) / 2.0, top, style, color);
}

/// Draw a note's name centred on `cx` with its baseline at `baseline_y`.
pub fn draw_note_name(name: &NoteName, cx: f32, baseline_y: f32, style: TextStyle, color: Color) {
    let x = cx - note_name_width(name, style) / 2.0;
    let spec = style.spec();
    let letters = text_width(name.letter, style);
    draw_styled_centred(name.letter, x + letters / 2.0, baseline_y, style, color);
    let ax = x + letters + spec.size * ACCIDENTAL_GAP;
    draw_accidental(name.accidental, ax, baseline_y, spec.size, color);
}

/// A sharp or flat sign in a box starting at `x`, standing on `baseline`.
pub fn draw_accidental(accidental: Accidental, x: f32, baseline: f32, size: f32, color: Color) {
    let at = |fx: f32, fy: f32| (x + fx * size, baseline - fy * size);
    let stroke = |a: (f32, f32), b: (f32, f32), t: f32| {
        draw_line(a.0, a.1, b.0, b.1, t * size, color);
    };
    match accidental {
        Accidental::Natural => {}
        Accidental::Sharp => {
            stroke(at(0.14, -0.06), at(0.14, 0.76), 0.085);
            stroke(at(0.31, 0.00), at(0.31, 0.82), 0.085);
            stroke(at(0.02, 0.21), at(0.43, 0.32), 0.13);
            stroke(at(0.02, 0.46), at(0.43, 0.57), 0.13);
        }
        Accidental::Flat => {
            stroke(at(0.08, 0.0), at(0.08, 0.82), 0.1);
            let bowl = [
                at(0.08, 0.36),
                at(0.22, 0.45),
                at(0.36, 0.42),
                at(0.39, 0.31),
                at(0.30, 0.18),
                at(0.08, 0.02),
            ];
            for pair in bowl.windows(2) {
                stroke(pair[0], pair[1], 0.1);
            }
        }
    }
}

/// Records every styled text drawn, so layout tests can check where text lands without a GPU.
#[cfg(test)]
pub(crate) mod record {
    use std::cell::RefCell;

    /// A text drawn in a type style: its line box in virtual px.
    #[derive(Clone, Debug)]
    pub struct Drawn {
        pub text: String,
        pub x: f32,
        pub y: f32,
        pub w: f32,
        pub h: f32,
        /// The colour's alpha with the active opacity applied.
        pub alpha: f32,
    }

    thread_local! {
        static LOG: RefCell<Option<Vec<Drawn>>> = const { RefCell::new(None) };
    }

    pub(super) fn push(text: &str, x: f32, y: f32, w: f32, h: f32, alpha: f32) {
        LOG.with_borrow_mut(|log| {
            if let Some(log) = log {
                log.push(Drawn {
                    text: text.to_owned(),
                    x,
                    y,
                    w,
                    h,
                    alpha,
                });
            }
        });
    }

    /// Run `f` and return what it drew.
    pub fn capture(f: impl FnOnce()) -> Vec<Drawn> {
        LOG.with_borrow_mut(|log| *log = Some(Vec::new()));
        f();
        LOG.with_borrow_mut(|log| log.take()).unwrap_or_default()
    }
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

/// Greedy-wrap one paragraph (no newlines) onto `lines`; empty gives one empty line.
fn wrap_paragraph(text: &str, spec: &TypeSpec, max_w: f32, lines: &mut Vec<String>) {
    let mut current = String::new();

    for word in text.split_whitespace() {
        let mut rest = word;
        loop {
            let joined = if current.is_empty() {
                rest.to_owned()
            } else {
                format!("{current} {rest}")
            };
            if width_of(&joined, spec) <= max_w {
                current = joined;
                break;
            }
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
                continue;
            }
            // A lone word too wide for a line: break it.
            let cut = fitting_prefix(rest, spec, max_w);
            lines.push(rest[..cut].to_owned());
            rest = &rest[cut..];
            if rest.is_empty() {
                break;
            }
        }
    }
    if !current.is_empty() {
        lines.push(current);
    } else if text.split_whitespace().next().is_none() {
        lines.push(String::new());
    }
}

/// Greedy wrap on whitespace and explicit newlines; words wider than `max_w` break at characters.
/// When `max_lines` cuts text off, the last kept line is ellipsized.
pub fn wrap_lines(
    text: &str,
    style: TextStyle,
    max_w: f32,
    max_lines: Option<usize>,
) -> Vec<String> {
    let spec = style.spec();
    let mut lines: Vec<String> = Vec::new();
    if text.is_empty() {
        return lines;
    }
    for paragraph in text.split('\n') {
        wrap_paragraph(paragraph, &spec, max_w, &mut lines);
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

/// The lines of `text` in at most `max_lines` lines of `max_w`, or `None` when it would be cut.
pub fn wrap_whole(
    text: &str,
    style: TextStyle,
    max_w: f32,
    max_lines: usize,
) -> Option<Vec<String>> {
    let lines = wrap_lines(text, style, max_w, None);
    let fits =
        lines.len() <= max_lines && lines.iter().all(|l| text_width(l, style) <= max_w + 0.01);
    fits.then_some(lines)
}

/// `text` split at " · " into its parts, shortened from the end until `fits` accepts it.
/// The first part is kept even when nothing fits.
pub fn drop_parts(text: &str, fits: impl Fn(&str) -> bool) -> String {
    let parts: Vec<&str> = text.split(" \u{b7} ").collect();
    for n in (1..=parts.len()).rev() {
        let s = parts[..n].join(" \u{b7} ");
        if n == 1 || fits(&s) {
            return s;
        }
    }
    String::new()
}

/// `text` split at " \u{b7} " into at most `max_lines` lines of `max_w`. Parts stay whole; a line
/// break takes the place of its dot. What does not fit the last line is ellipsized.
pub fn wrap_parts(text: &str, style: TextStyle, max_w: f32, max_lines: usize) -> Vec<String> {
    const SEP: &str = " \u{b7} ";
    let mut lines: Vec<String> = Vec::new();
    for part in text.split(SEP) {
        match lines.last_mut() {
            Some(last) if text_width(&format!("{last}{SEP}{part}"), style) <= max_w => {
                last.push_str(SEP);
                last.push_str(part);
            }
            _ => lines.push(part.to_string()),
        }
    }
    if lines.len() > max_lines.max(1) {
        let rest = lines.split_off(max_lines.max(1) - 1).join(SEP);
        lines.push(rest);
    }
    lines
        .into_iter()
        .map(|l| ellipsize(&l, style, max_w).into_owned())
        .collect()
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

    const ALL_STYLES: [TextStyle; 9] = [
        TextStyle::Display,
        TextStyle::H1,
        TextStyle::H2,
        TextStyle::H3,
        TextStyle::Body,
        TextStyle::BodyStrong,
        TextStyle::Small,
        TextStyle::Caption,
        TextStyle::Overline,
    ];

    const COPY: &str =
        "Connect your keyboard with a USB cable, then press any key to check it works.";

    #[test]
    fn wrap_parts_breaks_between_parts_and_keeps_them_whole() {
        let text = "12 current \u{b7} 21 longest \u{b7} 1/2 freezes";
        let all = text_width(text, Body);
        assert_eq!(wrap_parts(text, Body, all + 1.0, 2), vec![text.to_string()]);
        let two = wrap_parts(text, Body, all - 20.0, 2);
        assert_eq!(
            two,
            vec![
                "12 current \u{b7} 21 longest".to_string(),
                "1/2 freezes".to_string()
            ]
        );
        let three = wrap_parts(text, Body, text_width("12 current", Body) + 1.0, 3);
        assert_eq!(three.len(), 3);
        // Out of lines: the rest joins the last line and is cut there.
        let cut = wrap_parts(text, Body, text_width("12 current", Body) + 1.0, 2);
        assert_eq!(cut.len(), 2);
        assert!(cut[1].ends_with(ELLIPSIS), "{cut:?}");
    }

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
    fn wrap_keeps_explicit_newlines() {
        assert_eq!(
            wrap_lines("Line one\nLine two", Body, 1000.0, None),
            ["Line one", "Line two"]
        );
        assert_eq!(wrap_lines("a\n\nb", Body, 1000.0, None), ["a", "", "b"]);
        assert_eq!(wrap_lines("a\nb\nc", Body, 1000.0, Some(2)).len(), 2);
    }

    #[test]
    fn wrap_max_lines_zero() {
        assert!(wrap_lines(COPY, Body, 200.0, Some(0)).is_empty());
    }

    #[test]
    fn tracking_widens_text() {
        let spec = Overline.spec();
        assert!(spec.tracking_em > 0.0);
        let flat = TypeSpec {
            tracking_em: 0.0,
            ..spec
        };
        assert!(width_of("ABC", &spec) > width_of("ABC", &flat));
    }

    #[test]
    fn row_box_is_centred_in_line() {
        for style in ALL_STYLES {
            let spec = style.spec();
            let (row_height, ascent) = line_metrics(style);
            assert!(
                row_height > 0.0 && ascent > 0.0 && ascent <= row_height,
                "{style:?}"
            );
            // draw_styled places the baseline here; the row box spans baseline - ascent ..
            let top = 0.0;
            let baseline = top + (spec.line_height - row_height) / 2.0 + ascent;
            let row_top = baseline - ascent;
            let row_bottom = row_top + row_height;
            let above = row_top - top;
            let below = (top + spec.line_height) - row_bottom;
            assert!(
                (above - below).abs() <= 0.5,
                "{style:?}: {above} vs {below}"
            );
        }
    }

    #[test]
    fn uppercase_style_measures_uppercase() {
        assert_eq!(
            text_width("continue", Overline),
            text_width("CONTINUE", Overline)
        );
    }
}
