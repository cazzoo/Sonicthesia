//! Blocks written out as the script that sends the same bytes.

use crate::model::{Blocks, Dark, PaletteColour, Slot};

const COLUMNS: usize = 60;

pub fn to_code(b: &Blocks) -> String {
    let numbered = b.light.contains(&Slot::ColourNumber) && !b.palette.is_empty();
    let mut light = String::new();
    if numbered {
        light += &number_lines(&b.palette);
    }
    let number = if numbered { "number" } else { "0" };
    light += &send_line(b.light.iter().map(|&slot| match slot {
        Slot::Fixed(n) => n.to_string(),
        Slot::Key => "key".into(),
        Slot::ColourNumber => number.into(),
        Slot::Red => "colour.red / 2".into(),
        Slot::Green => "colour.green / 2".into(),
        Slot::Blue => "colour.blue / 2".into(),
    }));
    let dark_slots = match &b.dark {
        Dark::SameWithoutColour => &b.light,
        Dark::Own(slots) => slots,
    };
    let dark = send_line(dark_slots.iter().map(|&slot| match slot {
        Slot::Fixed(n) => n.to_string(),
        Slot::Key => "key".into(),
        Slot::ColourNumber | Slot::Red | Slot::Green | Slot::Blue => "0".into(),
    }));
    format!(
        "// A key lights up\nfn light(key, colour) {{\n{light}}}\n\n\
         // A key goes dark\nfn dark(key) {{\n{dark}}}\n"
    )
}

fn number_lines(palette: &[PaletteColour]) -> String {
    let known = palette.iter().map(|p| {
        let [r, g, b] = p.colour;
        format!("\"#{r:02X}{g:02X}{b:02X}\"")
    });
    let mut out = list_line("let known = ", known, ";");
    if palette
        .iter()
        .zip(1..)
        .all(|(p, n): (_, usize)| usize::from(p.number) == n)
    {
        out += "  let number = nearest(colour, known) + 1;\n";
    } else {
        let numbers = palette.iter().map(|p| p.number.to_string());
        out += &list_line("let numbers = ", numbers, ";");
        out += "  let number = numbers[nearest(colour, known)];\n";
    }
    out
}

fn send_line(items: impl Iterator<Item = String>) -> String {
    list_line("send(", items, ");")
}

/// `  {before}[a, b]{after}`, spread over several lines when it is too wide.
fn list_line(before: &str, items: impl Iterator<Item = String>, after: &str) -> String {
    let items: Vec<String> = items.collect();
    let one = format!("  {before}[{}]{after}", items.join(", "));
    if one.len() <= COLUMNS {
        return one + "\n";
    }
    let mut out = format!("  {before}[\n");
    let mut line = String::new();
    for (i, item) in items.iter().enumerate() {
        let comma = if i + 1 < items.len() { "," } else { "" };
        if !line.is_empty() && line.len() + 1 + item.len() + comma.len() > COLUMNS {
            out += &line;
            out += "\n";
            line.clear();
        }
        line += if line.is_empty() { "    " } else { " " };
        line += item;
        line += comma;
    }
    out += line.as_str();
    out += format!("\n  ]{after}\n").as_str();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Template;

    #[test]
    fn several_colours_reads_like_the_mockup() {
        assert_eq!(
            to_code(&Template::SeveralColours.blocks()),
            r##"// A key lights up
fn light(key, colour) {
  let known = ["#FF3B30", "#FFA020", "#30D158", "#4080FF"];
  let number = nearest(colour, known) + 1;
  send([144, key, number]);
}

// A key goes dark
fn dark(key) {
  send([144, key, 0]);
}
"##
        );
    }

    #[test]
    fn any_colour_halves_the_channels_and_zeroes_them_when_dark() {
        let code = to_code(&Template::AnyColour.blocks());
        assert!(!code.contains("known"));
        assert!(code.contains("colour.red / 2"));
        assert!(code.contains("send([240, 125, key, 0, 0, 0, 247]);"));
    }

    #[test]
    fn own_dark_message() {
        let code = to_code(&Template::OneColour.blocks());
        assert!(code.contains("fn light(key, colour) {\n  send([144, key, 127]);\n}"));
        assert!(code.contains("fn dark(key) {\n  send([128, key, 0]);\n}"));
    }

    #[test]
    fn other_palette_numbers_are_listed() {
        let mut b = Template::SeveralColours.blocks();
        b.palette[0].number = 7;
        let code = to_code(&b);
        assert!(code.contains("let numbers = [7, 2, 3, 4];"));
        assert!(code.contains("let number = numbers[nearest(colour, known)];"));
    }

    #[test]
    fn colour_number_without_colours_sends_zero() {
        let mut b = Template::SeveralColours.blocks();
        b.palette.clear();
        let code = to_code(&b);
        assert!(!code.contains("nearest"));
        assert!(code.contains("send([144, key, 0]);\n}\n\n// A key goes dark"));
    }

    #[test]
    fn long_lists_are_wrapped() {
        let mut b = Template::SeveralColours.blocks();
        b.palette = (0..128)
            .map(|i| PaletteColour {
                number: 127 - i,
                colour: [i, i, i],
            })
            .collect();
        b.light = vec![Slot::Red; 64];
        b.light[0] = Slot::ColourNumber;
        b.dark = Dark::Own(vec![Slot::Key; 64]);
        let code = to_code(&b);
        for line in code.lines() {
            assert!(line.len() <= COLUMNS, "{line}");
        }
        assert!(code.contains("  let known = [\n    \"#000000\", "));
        assert!(code.contains("\n  ];\n"));
        assert!(code.contains("\n  ]);\n"));
    }
}
