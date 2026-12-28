//! A debugging picture of the engraving of a MIDI file:
//! `cargo run -p sheet-model --example engrave_svg -- in.mid out.svg font.otf [first-last]`
//! (bar numbers, inclusive).

use std::{env, fmt::Write, fs};

use midi_file::{HandMap, MidiFile};
use sheet_model::{
    Staff,
    engrave::{Item, Shape, TREBLE_TOP, engrave},
};

/// Pixels a staff space.
const S: f32 = 20.0;

fn base64(bytes: &[u8]) -> String {
    const DIGITS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let mut word = [0u8; 4];
        word[1..=chunk.len()].copy_from_slice(chunk);
        let word = u32::from_be_bytes(word);
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(char::from(DIGITS[(word >> (18 - 6 * i) & 63) as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

fn draw(svg: &mut String, item: &Item, shift: f32) {
    let colour = match item.note {
        Some((_, Staff::Treble)) => "#B36B00",
        Some((_, Staff::Bass)) => "#2B59C4",
        None => "#000",
    };
    let (x, y) = ((item.x + shift) * S, item.y * S);
    let glyph = |svg: &mut String, x: f32, y: f32, c: char, anchor: &str| {
        let _ = writeln!(
            svg,
            r#"<text x="{x}" y="{y}" fill="{colour}" text-anchor="{anchor}">&#x{:X};</text>"#,
            u32::from(c)
        );
    };
    match item.shape {
        Shape::Glyph(g) => glyph(svg, x, y, g.codepoint(), "start"),
        Shape::Line { dx, dy, width } => {
            let _ = writeln!(
                svg,
                r##"<line x1="{x}" y1="{y}" x2="{}" y2="{}" stroke="#000" stroke-width="{}"/>"##,
                x + dx * S,
                y + dy * S,
                width * S
            );
        }
        Shape::Beam { dx, dy, thick } => {
            let half = thick * S / 2.0;
            let (x1, y1) = (x + dx * S, y + dy * S);
            let _ = writeln!(
                svg,
                r#"<polygon points="{x},{} {x1},{} {x1},{} {x},{}"/>"#,
                y - half,
                y1 - half,
                y1 + half,
                y + half
            );
        }
        Shape::Tie { dx, up } => {
            let bulge = (0.25 + dx * 0.06).min(0.9) * S * if up { -1.0 } else { 1.0 };
            let (x1, third) = (x + dx * S, dx * S / 4.0);
            let _ = writeln!(
                svg,
                r#"<path fill="{colour}" d="M{x} {y}C{a} {c} {b} {c} {x1} {y}C{b} {d} {a} {d} {x} {y}Z"/>"#,
                a = x + third,
                b = x1 - third,
                c = y + bulge,
                d = y + bulge * 0.65,
            );
        }
        // U+E883, the tuplet 3, sits on its baseline.
        Shape::Triplet { dx } => {
            glyph(svg, x + dx * S / 2.0, y + 0.75 * S, '\u{E883}', "middle");
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let [midi, out, font, rest @ ..] = args.as_slice() else {
        eprintln!("usage: engrave_svg in.mid out.svg font.otf [first-last]");
        std::process::exit(2);
    };
    let file = MidiFile::new(midi).expect("MIDI file");
    let mut sheet = sheet_model::build(&file, &HandMap::detect(&file));
    if let Some((first, last)) = rest.first().and_then(|r| r.split_once('-')) {
        let first: u32 = first.parse().expect("first bar");
        let last: u32 = last.parse().expect("last bar");
        sheet.bars.retain(|b| (first..=last).contains(&b.number));
    }
    let engraving = engrave(&sheet);
    let start = sheet.bars.first().map_or(0.0, |b| b.start);
    let (header, header_width) = engraving.header(start).items();

    let width = (header_width + engraving.width + 1.0) * S;
    // Room for the treble clef, and a margin.
    let top = engraving.top.min(-1.6) - 1.0;
    let height = (engraving.bottom.max(engraving.bass_top + 4.0) + 1.0 - top) * S;
    let font = base64(&fs::read(font).expect("font file"));
    let mut svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" viewBox="0 {} {width} {height}">
<style>@font-face{{font-family:B;src:url(data:font/otf;base64,{font})}}text{{font-family:B;font-size:{}px}}</style>
<rect y="{}" width="100%" height="100%" fill="#fff"/>
"##,
        top * S,
        4.0 * S,
        top * S,
    );
    for staff in [TREBLE_TOP, engraving.bass_top] {
        for line in 0..5 {
            let y = (staff + line as f32) * S;
            let _ = writeln!(
                svg,
                r##"<line x1="10" y1="{y}" x2="{}" y2="{y}" stroke="#555" stroke-width="2"/>"##,
                (header_width + engraving.width) * S
            );
        }
    }
    let _ = writeln!(
        svg,
        r##"<line x1="10" y1="0" x2="10" y2="{}" stroke="#000" stroke-width="3"/>"##,
        (engraving.bass_top + 4.0) * S
    );
    for item in &header {
        draw(&mut svg, item, 0.0);
    }
    for item in &engraving.items {
        draw(&mut svg, item, header_width);
    }
    svg.push_str("</svg>\n");
    fs::write(out, svg).expect("write the picture");
}
