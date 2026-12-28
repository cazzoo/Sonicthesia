//! The `.lightplugin` file.

use serde::{Deserialize, Serialize};

use crate::rules::{MAX_RULES, Rule, default_rules};

pub const MAX_FILE_BYTES: usize = 64 * 1024;
const FORMAT: u32 = 1;
const MAX_NAME_CHARS: usize = 60;
const MAX_ID_CHARS: usize = 64;
const MAX_SLOTS: usize = 64;
const MAX_PALETTE: usize = 128;

pub type Rgb = [u8; 3];

/// One byte of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Slot {
    Fixed(u8),
    Key,
    ColourNumber,
    /// Red, green and blue send value / 2, to fit a MIDI data byte.
    Red,
    Green,
    Blue,
}

/// What is sent when a key goes dark. Colour slots are 0 there.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Dark {
    SameWithoutColour,
    Own(Vec<Slot>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaletteColour {
    pub number: u8,
    pub colour: Rgb,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Blocks {
    pub light: Vec<Slot>,
    pub dark: Dark,
    pub palette: Vec<PaletteColour>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Body {
    Blocks(Blocks),
    Code {
        source: String,
        /// The blocks the code was made from, if any.
        blocks: Option<Blocks>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LightPlugin {
    pub format: u32,
    pub id: String,
    pub name: String,
    /// Part of the MIDI device name it is made for; may be empty.
    pub keyboard: String,
    pub body: Body,
    /// What is lit when, the first rule that fits winning. A file without them lights the
    /// waiting notes.
    #[serde(default = "default_rules")]
    pub rules: Vec<Rule>,
}

impl LightPlugin {
    pub fn parse(text: &str) -> Result<Self, String> {
        if text.len() > MAX_FILE_BYTES {
            return Err("The file is larger than 64 KiB".into());
        }
        let plugin: Self = ron::from_str(text).map_err(|e| format!("Not a light plug-in: {e}"))?;
        plugin.validate()?;
        Ok(plugin)
    }

    fn validate(&self) -> Result<(), String> {
        if self.format != FORMAT {
            return Err(format!("Unknown file format {}", self.format));
        }
        if !valid_id(&self.id) {
            return Err("The id may hold 1 to 64 of a-z, 0-9 and -".into());
        }
        if self.name.chars().chain(self.keyboard.chars()).any(hidden) {
            return Err("A name may not hold hidden or text-direction characters".into());
        }
        if self.name.trim().is_empty() || self.name.chars().count() > MAX_NAME_CHARS {
            return Err("The name must have 1 to 60 characters".into());
        }
        if self.keyboard.chars().count() > MAX_NAME_CHARS {
            return Err("The keyboard name may have at most 60 characters".into());
        }
        if self.rules.len() > MAX_RULES {
            return Err("At most 8 rules".into());
        }
        match &self.body {
            Body::Blocks(blocks)
            | Body::Code {
                blocks: Some(blocks),
                ..
            } => blocks.validate(),
            Body::Code { blocks: None, .. } => Ok(()),
        }
    }

    pub fn to_text(&self) -> String {
        ron::ser::to_string_pretty(self, Default::default()).expect("plain data always serializes")
    }

    pub fn matches(&self, device_name: &str) -> bool {
        !self.keyboard.is_empty()
            && device_name
                .to_lowercase()
                .contains(&self.keyboard.to_lowercase())
    }

    pub fn is_code(&self) -> bool {
        matches!(self.body, Body::Code { .. })
    }
}

impl Blocks {
    fn validate(&self) -> Result<(), String> {
        let slots_ok = |slots: &[Slot]| (1..=MAX_SLOTS).contains(&slots.len());
        let dark_ok = match &self.dark {
            Dark::SameWithoutColour => true,
            Dark::Own(slots) => slots_ok(slots),
        };
        if !slots_ok(&self.light) || !dark_ok {
            return Err("A message has 1 to 64 boxes".into());
        }
        if self.palette.len() > MAX_PALETTE {
            return Err("At most 128 colours".into());
        }
        Ok(())
    }
}

/// Control characters, and the marks that turn the direction of text around: they can make a
/// name show as something else.
fn hidden(c: char) -> bool {
    c.is_control()
        || matches!(c, '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

/// `text` without the characters a name may not hold.
pub fn visible_text(text: &str) -> String {
    text.chars().filter(|&c| !hidden(c)).collect()
}

fn valid_id(id: &str) -> bool {
    (1..=MAX_ID_CHARS).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// A valid plug-in id made from `name`.
pub fn slug(name: &str) -> String {
    let lower = name.to_ascii_lowercase();
    let mut id = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    id.truncate(MAX_ID_CHARS);
    let id = id.trim_end_matches('-');
    if id.is_empty() {
        "plugin".into()
    } else {
        id.into()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Template {
    SeveralColours,
    OneColour,
    AnyColour,
}

impl Template {
    pub fn blocks(self) -> Blocks {
        use Slot::*;
        match self {
            Self::SeveralColours => Blocks {
                light: vec![Fixed(144), Key, ColourNumber],
                dark: Dark::SameWithoutColour,
                palette: [
                    [0xFF, 0x3B, 0x30],
                    [0xFF, 0xA0, 0x20],
                    [0x30, 0xD1, 0x58],
                    [0x40, 0x80, 0xFF],
                ]
                .into_iter()
                .zip(1..)
                .map(|(colour, number)| PaletteColour { number, colour })
                .collect(),
            },
            Self::OneColour => Blocks {
                light: vec![Fixed(144), Key, Fixed(127)],
                dark: Dark::Own(vec![Fixed(128), Key, Fixed(0)]),
                palette: vec![],
            },
            Self::AnyColour => Blocks {
                light: vec![Fixed(240), Fixed(125), Key, Red, Green, Blue, Fixed(247)],
                dark: Dark::SameWithoutColour,
                palette: vec![],
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin() -> LightPlugin {
        LightPlugin {
            format: 1,
            id: "my-keys".into(),
            name: "My keys".into(),
            keyboard: "Lumina".into(),
            body: Body::Blocks(Template::SeveralColours.blocks()),
            rules: default_rules(),
        }
    }

    fn parse(p: &LightPlugin) -> Result<LightPlugin, String> {
        LightPlugin::parse(&p.to_text())
    }

    #[test]
    fn round_trips() {
        let mut p = plugin();
        assert_eq!(parse(&p), Ok(p.clone()));
        assert!(!p.is_code());
        p.body = Body::Code {
            source: "fn dark(key) {}\n\"quoted\"".into(),
            blocks: Some(Template::OneColour.blocks()),
        };
        assert_eq!(parse(&p), Ok(p.clone()));
        assert!(p.is_code());
    }

    #[test]
    fn refuses_too_large_files_and_garbage() {
        let mut text = plugin().to_text();
        text.push_str(&" ".repeat(MAX_FILE_BYTES));
        assert!(LightPlugin::parse(&text).is_err());
        assert!(LightPlugin::parse("hello").is_err());
    }

    #[test]
    fn checks_format_id_name_and_keyboard() {
        let refused = |f: &dyn Fn(&mut LightPlugin)| {
            let mut p = plugin();
            f(&mut p);
            assert!(parse(&p).is_err(), "{p:?}");
        };
        let accepted = |f: &dyn Fn(&mut LightPlugin)| {
            let mut p = plugin();
            f(&mut p);
            assert!(parse(&p).is_ok(), "{p:?}");
        };
        refused(&|p| p.format = 2);
        for id in ["", "A", "a b", "../x", &"a".repeat(65)] {
            refused(&|p| p.id = id.to_string());
        }
        accepted(&|p| p.id = "a".repeat(64));
        refused(&|p| p.name = String::new());
        refused(&|p| p.name = "  ".into());
        refused(&|p| p.name = "é".repeat(61));
        accepted(&|p| p.name = "é".repeat(60));
        accepted(&|p| p.keyboard = String::new());
        refused(&|p| p.keyboard = "k".repeat(61));
    }

    #[test]
    fn refuses_control_and_text_direction_characters() {
        let bad = [
            '\n', '\t', '\0', '\u{7f}', '\u{85}', '\u{202a}', '\u{202e}', '\u{2066}', '\u{2069}',
            '\u{200e}', '\u{200f}',
        ];
        for c in bad {
            let mut p = plugin();
            p.name = format!("My{c}keys");
            assert!(parse(&p).unwrap_err().contains("hidden"), "{c:?}");
            let mut p = plugin();
            p.keyboard = format!("Lu{c}mina");
            assert!(parse(&p).unwrap_err().contains("hidden"), "{c:?}");
        }
        assert_eq!(visible_text("a\u{202e}b\nc é"), "abc é");
    }

    #[test]
    fn checks_slot_and_palette_limits_also_in_the_code_origin() {
        let bad = |edit: &dyn Fn(&mut Blocks)| {
            let mut b = Template::SeveralColours.blocks();
            edit(&mut b);
            let mut p = plugin();
            p.body = Body::Blocks(b.clone());
            let as_blocks = parse(&p).is_err();
            p.body = Body::Code {
                source: String::new(),
                blocks: Some(b),
            };
            assert_eq!(as_blocks, parse(&p).is_err());
            as_blocks
        };
        assert!(bad(&|b| b.light.clear()));
        assert!(bad(&|b| b.light = vec![Slot::Key; 65]));
        assert!(!bad(&|b| b.light = vec![Slot::Key; 64]));
        assert!(bad(&|b| b.dark = Dark::Own(vec![])));
        assert!(bad(&|b| b.dark = Dark::Own(vec![Slot::Key; 65])));
        let colour = PaletteColour {
            number: 1,
            colour: [1, 2, 3],
        };
        assert!(bad(&|b| b.palette = vec![colour; 129]));
        assert!(!bad(&|b| b.palette = vec![colour; 128]));
    }

    #[test]
    fn a_file_without_rules_lights_the_waiting_notes() {
        let old = r#"(format: 1, id: "old", name: "Old", keyboard: "",
            body: Code(source: "", blocks: None))"#;
        assert_eq!(LightPlugin::parse(old).unwrap().rules, default_rules());
    }

    #[test]
    fn eight_rules_are_accepted_and_nine_refused() {
        let mut p = plugin();
        p.rules.clear();
        assert_eq!(parse(&p), Ok(p.clone()));
        p.rules = default_rules().repeat(8);
        assert_eq!(parse(&p), Ok(p.clone()));
        p.rules = default_rules().repeat(9);
        assert!(parse(&p).is_err());
    }

    #[test]
    fn matches_part_of_a_device_name_ignoring_case() {
        let mut p = plugin();
        assert!(p.matches("LUMINA 61 MIDI 1"));
        assert!(!p.matches("Other keys"));
        p.keyboard.clear();
        assert!(!p.matches("LUMINA 61"));
    }

    #[test]
    fn slugs_are_valid_ids() {
        assert_eq!(slug("My Keys (v2)!"), "my-keys-v2");
        assert_eq!(slug("  É  "), "plugin");
        assert_eq!(slug(""), "plugin");
        assert_eq!(slug(&"abc ".repeat(40)).len(), 63);
    }

    #[test]
    fn templates() {
        use Slot::*;
        let b = Template::SeveralColours.blocks();
        assert_eq!(b.light, [Fixed(144), Key, ColourNumber]);
        assert_eq!(b.dark, Dark::SameWithoutColour);
        let palette: Vec<_> = b.palette.iter().map(|p| (p.number, p.colour)).collect();
        assert_eq!(
            palette,
            [
                (1, [0xFF, 0x3B, 0x30]),
                (2, [0xFF, 0xA0, 0x20]),
                (3, [0x30, 0xD1, 0x58]),
                (4, [0x40, 0x80, 0xFF]),
            ]
        );
        let b = Template::OneColour.blocks();
        assert_eq!(b.light, [Fixed(144), Key, Fixed(127)]);
        assert_eq!(b.dark, Dark::Own(vec![Fixed(128), Key, Fixed(0)]));
        let b = Template::AnyColour.blocks();
        assert_eq!(
            b.light,
            [Fixed(240), Fixed(125), Key, Red, Green, Blue, Fixed(247)]
        );
        assert_eq!(b.dark, Dark::SameWithoutColour);
    }
}
