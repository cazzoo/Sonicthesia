//! The set-up assistant: press a key, say whether it lights, say which colours it shows.
//! Pure: the scene sends [`Setup::trial`] to the keyboard.

use ::devices::DeviceId;
use light_plugins::{Blocks, Dark, PaletteColour, Rgb, Slot};

use super::colours::FindColours;

/// The MIDI channels keyboards light their keys on, the likeliest first.
pub const CHANNELS: [u8; 6] = [1, 4, 3, 2, 10, 16];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    /// "Press a key on your keyboard".
    #[default]
    Press,
    /// "Is it lit?"
    Lit,
    /// "Which colour is it?"
    Colour,
    /// The plug-in is finished.
    Ready,
    /// None of the usual ways lit it.
    Recipe,
}

/// Where a key press came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum From {
    /// A keyboard a plug-in can light.
    Keyboard(DeviceId),
    Lumi,
    Screen,
    /// The computer keyboard.
    Other,
}

/// What the player answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reply {
    Yes,
    /// The key did not light.
    No,
    Colour(Option<Rgb>),
    Back,
    NeverChanges,
    Enough,
    /// After the recipe page.
    Again,
}

impl Reply {
    pub fn apply(self, setup: &mut Setup) {
        match self {
            Reply::Yes => setup.yes(),
            Reply::No => setup.no(),
            Reply::Colour(colour) => setup.answer(colour),
            Reply::Back => setup.back(),
            Reply::NeverChanges => setup.never_changes(),
            Reply::Enough => setup.enough(),
            Reply::Again => setup.again(),
        }
    }
}

#[derive(Debug, Default)]
pub struct Setup {
    step: Step,
    device: Option<DeviceId>,
    key: u8,
    way: usize,
    pub colours: FindColours,
    /// A LUMI was pressed while waiting for a keyboard.
    lumi: bool,
    /// The keyboard went away in the middle.
    unplugged: bool,
    result: Option<Blocks>,
}

impl Setup {
    pub fn step(&self) -> Step {
        self.step
    }

    pub fn device(&self) -> Option<&DeviceId> {
        self.device.as_ref()
    }

    /// The key being tried.
    pub fn key(&self) -> u8 {
        self.key
    }

    /// The way being tried, from 1.
    pub fn way(&self) -> usize {
        self.way + 1
    }

    pub fn lumi(&self) -> bool {
        self.lumi
    }

    pub fn was_unplugged(&self) -> bool {
        self.unplugged
    }

    /// The finished plug-in's way of lighting.
    pub fn result(&self) -> Option<&Blocks> {
        self.result.as_ref()
    }

    /// Which of the four progress marks is reached, from 0.
    pub fn progress(&self) -> usize {
        match self.step {
            Step::Press => 0,
            Step::Lit => 1,
            Step::Colour => 2,
            Step::Ready | Step::Recipe => 3,
        }
    }

    pub fn press(&mut self, from: From, key: u8) {
        match (self.step, from) {
            (Step::Press, From::Keyboard(device)) => {
                *self = Self {
                    step: Step::Lit,
                    device: Some(device),
                    key,
                    ..Self::default()
                };
            }
            (Step::Press, From::Lumi) => self.lumi = true,
            (Step::Lit, From::Keyboard(device)) if self.device.as_ref() == Some(&device) => {
                self.key = key;
            }
            (Step::Lit, From::Screen | From::Other) => self.key = key,
            _ => {}
        }
    }

    pub fn yes(&mut self) {
        if self.step == Step::Lit {
            self.step = Step::Colour;
            self.colours = FindColours::default();
        }
    }

    pub fn no(&mut self) {
        if self.step != Step::Lit {
            return;
        }
        if self.way + 1 < CHANNELS.len() {
            self.way += 1;
        } else {
            self.step = Step::Recipe;
        }
    }

    pub fn answer(&mut self, colour: Option<Rgb>) {
        if self.step != Step::Colour {
            return;
        }
        self.colours.answer(colour);
        if self.colours.finished() {
            self.enough();
        }
    }

    /// Undo the last colour; with none, ask again whether the key is lit.
    pub fn back(&mut self) {
        if self.step != Step::Colour {
        } else if self.colours.can_go_back() {
            self.colours.go_back();
        } else {
            self.step = Step::Lit;
        }
    }

    pub fn never_changes(&mut self) {
        if self.step == Step::Colour {
            self.finish(Vec::new());
        }
    }

    pub fn enough(&mut self) {
        if self.step == Step::Colour {
            let found = self.colours.found();
            self.finish(found);
        }
    }

    pub fn again(&mut self) {
        if self.step == Step::Recipe {
            *self = Self::default();
        }
    }

    pub fn unplug(&mut self, device: &DeviceId) {
        if self.device.as_ref() == Some(device) && self.step != Step::Ready {
            *self = Self {
                unplugged: true,
                ..Self::default()
            };
        }
    }

    /// The blocks that light [`Self::key`] the way being asked about.
    pub fn trial(&self) -> Option<Blocks> {
        match self.step {
            Step::Lit => Some(self.blocks(Slot::Fixed(127), Vec::new())),
            Step::Colour => Some(self.blocks(Slot::Fixed(self.colours.number()), Vec::new())),
            _ => None,
        }
    }

    fn blocks(&self, value: Slot, palette: Vec<PaletteColour>) -> Blocks {
        let channel = CHANNELS[self.way];
        Blocks {
            light: vec![Slot::Fixed(143 + channel), Slot::Key, value],
            dark: Dark::Own(vec![Slot::Fixed(127 + channel), Slot::Key, Slot::Fixed(0)]),
            palette,
        }
    }

    /// With no colour found, the plug-in has one colour.
    fn finish(&mut self, palette: Vec<PaletteColour>) {
        let value = if palette.is_empty() {
            Slot::Fixed(127)
        } else {
            Slot::ColourNumber
        };
        self.result = Some(self.blocks(value, palette));
        self.step = Step::Ready;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use light_plugins::{Body, LightPlugin, Runner, default_rules};

    fn id(name: &str) -> DeviceId {
        DeviceId(name.into())
    }

    fn keyboard(name: &str) -> From {
        From::Keyboard(id(name))
    }

    /// What `blocks` send to light and then darken `key`.
    fn sent(blocks: &Blocks, key: u8) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let plugin = LightPlugin {
            format: 1,
            id: "p".into(),
            name: "p".into(),
            keyboard: String::new(),
            body: Body::Blocks(blocks.clone()),
            rules: default_rules(),
        };
        let mut runner = Runner::new(&plugin).unwrap();
        (
            runner.light(key, [255, 0, 0]).unwrap(),
            runner.dark(key).unwrap(),
        )
    }

    fn pressed() -> Setup {
        let mut s = Setup::default();
        s.press(keyboard("A"), 64);
        s
    }

    #[test]
    fn only_a_keyboard_starts_it_and_the_lumi_is_told_why() {
        let mut s = Setup::default();
        for from in [From::Screen, From::Other] {
            s.press(from, 60);
            assert_eq!(s.step(), Step::Press);
            assert!(!s.lumi());
        }
        s.press(From::Lumi, 60);
        assert!(s.lumi() && s.step() == Step::Press);
        assert_eq!(s.trial(), None);
        s.press(keyboard("A"), 64);
        assert_eq!((s.step(), s.key(), s.way()), (Step::Lit, 64, 1));
        assert_eq!(s.device(), Some(&id("A")));
        assert_eq!(s.progress(), 1);
    }

    #[test]
    fn the_six_ways_are_tried_in_order_then_the_recipe() {
        let mut s = pressed();
        for (i, channel) in CHANNELS.into_iter().enumerate() {
            assert_eq!(s.way(), i + 1);
            let (light, dark) = sent(&s.trial().unwrap(), 64);
            assert_eq!(light, [[143 + channel, 64, 127]]);
            assert_eq!(dark, [[127 + channel, 64, 0]]);
            s.no();
        }
        assert_eq!(s.step(), Step::Recipe);
        assert_eq!(s.trial(), None);
        assert_eq!(s.progress(), 3);
        s.again();
        assert_eq!((s.step(), s.way()), (Step::Press, 1));
    }

    #[test]
    fn another_key_is_tried_instead_from_the_target_or_the_screen() {
        let mut s = pressed();
        s.press(keyboard("B"), 70);
        assert_eq!(s.key(), 64, "not the keyboard being set up");
        s.press(keyboard("A"), 67);
        assert_eq!(s.key(), 67);
        s.press(From::Screen, 62);
        assert_eq!(s.key(), 62);
        s.yes();
        s.press(keyboard("A"), 40);
        assert_eq!(s.key(), 62, "the colours are asked about one key");
    }

    #[test]
    fn colours_are_numbered_and_no_light_skips_a_number() {
        let mut s = pressed();
        s.no();
        s.yes();
        assert_eq!((s.step(), s.progress()), (Step::Colour, 2));
        let (light, _) = sent(&s.trial().unwrap(), 64);
        assert_eq!(light, [[147, 64, 1]], "the channel that lit");
        s.answer(Some([1, 2, 3]));
        s.answer(None);
        assert_eq!(sent(&s.trial().unwrap(), 64).0, [[147, 64, 3]]);
        s.answer(Some([4, 5, 6]));
        s.back();
        assert_eq!(sent(&s.trial().unwrap(), 64).0, [[147, 64, 3]]);
        s.answer(Some([4, 5, 6]));
        s.enough();
        assert_eq!((s.step(), s.progress()), (Step::Ready, 3));
        let blocks = s.result().unwrap();
        assert_eq!(
            blocks.light,
            [Slot::Fixed(147), Slot::Key, Slot::ColourNumber]
        );
        assert_eq!(
            blocks.dark,
            Dark::Own(vec![Slot::Fixed(131), Slot::Key, Slot::Fixed(0)])
        );
        let palette: Vec<_> = blocks
            .palette
            .iter()
            .map(|p| (p.number, p.colour))
            .collect();
        assert_eq!(palette, [(1, [1, 2, 3]), (3, [4, 5, 6])]);
    }

    #[test]
    fn a_colour_that_never_changes_and_none_found_make_one_colour() {
        for never in [true, false] {
            let mut s = pressed();
            s.yes();
            if never {
                s.answer(Some([1, 2, 3]));
                s.never_changes();
            } else {
                s.answer(None);
                s.enough();
            }
            let blocks = s.result().unwrap();
            assert_eq!(
                blocks.light,
                [Slot::Fixed(144), Slot::Key, Slot::Fixed(127)]
            );
            assert!(blocks.palette.is_empty());
        }
    }

    #[test]
    fn after_127_numbers_it_is_finished() {
        let mut s = pressed();
        s.yes();
        for _ in 0..126 {
            s.answer(None);
        }
        assert_eq!(s.step(), Step::Colour);
        s.answer(Some([1, 2, 3]));
        assert_eq!(s.step(), Step::Ready);
        assert_eq!(s.result().unwrap().palette[0].number, 127);
    }

    #[test]
    fn back_with_no_colour_yet_asks_about_the_light_again() {
        let mut s = pressed();
        s.no();
        s.yes();
        s.back();
        assert_eq!((s.step(), s.way()), (Step::Lit, 2));
    }

    #[test]
    fn unplugging_the_keyboard_starts_over_unless_it_is_finished() {
        let mut s = pressed();
        s.unplug(&id("B"));
        assert_eq!(s.step(), Step::Lit);
        s.yes();
        s.answer(Some([1, 2, 3]));
        s.unplug(&id("A"));
        assert!(s.was_unplugged());
        assert_eq!((s.step(), s.device()), (Step::Press, None));
        s.press(keyboard("A"), 60);
        assert!(!s.was_unplugged());
        s.yes();
        assert_eq!(s.colours.number(), 1, "old answers are gone");
        s.never_changes();
        s.unplug(&id("A"));
        assert_eq!(s.step(), Step::Ready);
        assert!(s.result().is_some());
    }

    #[test]
    fn answers_outside_their_step_do_nothing() {
        let mut s = Setup::default();
        s.yes();
        s.no();
        s.answer(None);
        s.back();
        s.never_changes();
        s.enough();
        assert_eq!((s.step(), s.result()), (Step::Press, None));
    }
}
