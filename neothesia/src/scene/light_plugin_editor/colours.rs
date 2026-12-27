//! "Find the colours": one number at a time goes to the keyboard and the player says what
//! they see.

use light_plugins::{Blocks, LightPlugin, PaletteColour, Rgb, Slot, Template};

/// The keys that light while a number is tried.
pub const KEYS: [u8; 3] = [60, 64, 67];
const LAST: u8 = 127;

/// What the player can say they see. These are what a keyboard shows, not theme colours.
pub const COLOURS: [(&str, Rgb); 9] = [
    ("Red", [0xFF, 0x3B, 0x30]),
    ("Orange", [0xFF, 0xA0, 0x20]),
    ("Yellow", [0xFF, 0xE1, 0x4D]),
    ("Green", [0x30, 0xD1, 0x58]),
    ("Light blue", [0x5A, 0xD8, 0xFF]),
    ("Blue", [0x40, 0x80, 0xFF]),
    ("Purple", [0xA0, 0x70, 0xFF]),
    ("Pink", [0xFF, 0x70, 0xB0]),
    ("White", [0xFF, 0xFF, 0xFF]),
];

#[derive(Debug, Default)]
pub struct FindColours {
    /// One answer for each number from 1; `None` is "No light".
    answers: Vec<Option<Rgb>>,
}

impl FindColours {
    /// The number the keyboard shows now.
    pub fn number(&self) -> u8 {
        (self.answers.len() + 1).min(usize::from(LAST)) as u8
    }

    pub fn answer(&mut self, colour: Option<Rgb>) {
        if self.answers.len() < usize::from(LAST) {
            self.answers.push(colour);
        }
    }

    pub fn finished(&self) -> bool {
        self.answers.len() == usize::from(LAST)
    }

    pub fn go_back(&mut self) {
        self.answers.pop();
    }

    pub fn can_go_back(&self) -> bool {
        !self.answers.is_empty()
    }

    /// The numbers that lit, with what they showed.
    pub fn found(&self) -> Vec<PaletteColour> {
        self.answers
            .iter()
            .zip(1..)
            .filter_map(|(c, number)| c.map(|colour| PaletteColour { number, colour }))
            .collect()
    }

    /// The plug-in that sends the number being tried: the player's message when it sends a
    /// colour number, else the usual one.
    pub fn trial(&self, plugin: &LightPlugin, blocks: Option<&Blocks>) -> LightPlugin {
        let mut trial = blocks
            .filter(|b| b.light.contains(&Slot::ColourNumber))
            .cloned()
            .unwrap_or_else(|| Template::SeveralColours.blocks());
        trial.palette = vec![PaletteColour {
            number: self.number(),
            colour: [0xFF, 0xFF, 0xFF],
        }];
        LightPlugin {
            body: light_plugins::Body::Blocks(trial),
            ..plugin.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use light_plugins::Runner;

    #[test]
    fn answers_are_numbered_from_one_and_no_light_is_skipped() {
        let mut f = FindColours::default();
        assert_eq!(f.number(), 1);
        f.answer(Some(COLOURS[0].1));
        f.answer(None);
        f.answer(Some(COLOURS[3].1));
        assert_eq!(f.number(), 4);
        let found: Vec<_> = f.found().iter().map(|p| p.number).collect();
        assert_eq!(found, [1, 3]);
        f.go_back();
        assert_eq!((f.number(), f.found().len()), (3, 1));
    }

    #[test]
    fn it_stops_at_127() {
        let mut f = FindColours::default();
        for _ in 0..200 {
            f.answer(None);
        }
        assert!(f.finished());
        assert_eq!(f.number(), 127);
    }

    #[test]
    fn the_trial_sends_the_number_being_tried() {
        let plugin =
            crate::scene::light_plugin_editor::model::Editor::new(Template::OneColour, "A", "");
        let mut f = FindColours::default();
        f.answer(None);
        let trial = f.trial(&plugin.plugin(), plugin.blocks());
        let sent = Runner::new(&trial).unwrap().light(KEYS[0], [1, 2, 3]);
        assert_eq!(sent, Ok(vec![vec![144, 60, 2]]));
    }
}
