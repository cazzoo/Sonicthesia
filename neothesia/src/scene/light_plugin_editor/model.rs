//! What the plug-in editor holds, apart from how it is drawn: the plug-in being edited, the
//! picked box, the moves between blocks and code, and when to save.

use light_plugins::{
    Blocks, Body, Dark, LightPlugin, PaletteColour, PluginError, Rule, Slot, Template, check,
    starting_rules, to_code, visible_text,
};

pub const MAX_BOXES: usize = 64;
/// Seconds without a change before the code is checked, then before it is saved.
pub const CHECK_DELAY: f64 = 0.3;
pub const SAVE_DELAY: f64 = 0.5;
pub const MAX_NAME_CHARS: usize = 60;
const NEW_NAME: &str = "New light plug-in";
const DEFAULT_NUMBER: u8 = 127;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Key,
    ColourNumber,
    Red,
    Green,
    Blue,
    Number,
}

impl Choice {
    pub const ALL: [Choice; 6] = [
        Choice::Key,
        Choice::ColourNumber,
        Choice::Red,
        Choice::Green,
        Choice::Blue,
        Choice::Number,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Choice::Key => "Key",
            Choice::ColourNumber => "Colour number",
            Choice::Red => "Red",
            Choice::Green => "Green",
            Choice::Blue => "Blue",
            Choice::Number => "Number",
        }
    }

    pub fn of(slot: Slot) -> Choice {
        match slot {
            Slot::Fixed(_) => Choice::Number,
            Slot::Key => Choice::Key,
            Slot::ColourNumber => Choice::ColourNumber,
            Slot::Red => Choice::Red,
            Slot::Green => Choice::Green,
            Slot::Blue => Choice::Blue,
        }
    }

    pub fn is_colour(self) -> bool {
        !matches!(self, Choice::Key | Choice::Number)
    }

    fn slot(self) -> Slot {
        match self {
            Choice::Key => Slot::Key,
            Choice::ColourNumber => Slot::ColourNumber,
            Choice::Red => Slot::Red,
            Choice::Green => Slot::Green,
            Choice::Blue => Slot::Blue,
            Choice::Number => Slot::Fixed(DEFAULT_NUMBER),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Blocks,
    Code,
}

/// Which message the boxes show: the one for a lit key, or its own one for a dark key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Message {
    Light,
    Dark,
}

/// What a move asked of the player before it happens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    Done,
    /// It would lose edits: ask first.
    Ask,
    /// The plug-in was written as code.
    NoBlocks,
}

#[derive(Clone, Debug)]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub keyboard: String,
    blocks: Option<Blocks>,
    /// Not edited here yet; kept so that saving does not lose them.
    rules: Vec<Rule>,
    /// The code, once it differs from what the blocks would write.
    source: Option<String>,
    mode: Mode,
    message: Message,
    pub selected: usize,
    /// `Some` for a new plug-in: the template it started from.
    pub template: Option<Template>,
    pub read_only: bool,
    /// Counts every change to the plug-in.
    revision: u64,
}

impl Editor {
    pub fn new(template: Template, name: &str, keyboard: &str) -> Self {
        let (name, keyboard) = (visible_text(name), visible_text(keyboard));
        let name = if name.trim().is_empty() {
            NEW_NAME
        } else {
            name.trim()
        };
        let mut editor = Self {
            id: "plugin".into(),
            name: name.chars().take(MAX_NAME_CHARS).collect(),
            keyboard: keyboard.chars().take(MAX_NAME_CHARS).collect(),
            blocks: None,
            rules: starting_rules(template == Template::OneColour),
            source: None,
            mode: Mode::Blocks,
            message: Message::Light,
            selected: 0,
            template: Some(template),
            read_only: false,
            revision: 0,
        };
        editor.set_blocks(template.blocks());
        editor.revision = 0;
        editor
    }

    pub fn open(plugin: LightPlugin, read_only: bool) -> Self {
        let (blocks, source) = match plugin.body {
            Body::Blocks(b) => (Some(b), None),
            Body::Code { source, blocks } => (blocks, Some(source)),
        };
        let mode = if source.is_some() {
            Mode::Code
        } else {
            Mode::Blocks
        };
        Self {
            id: plugin.id,
            name: plugin.name,
            keyboard: plugin.keyboard,
            blocks,
            rules: plugin.rules,
            source,
            mode,
            message: Message::Light,
            selected: default_selection(0),
            template: None,
            read_only,
            revision: 0,
        }
        .with_default_selection()
    }

    fn with_default_selection(mut self) -> Self {
        self.selected = default_selection(self.slots().len());
        self
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    fn touch(&mut self) {
        self.revision += 1;
    }

    fn set_blocks(&mut self, blocks: Blocks) {
        let len = blocks.light.len();
        self.blocks = Some(blocks);
        self.source = None;
        self.message = Message::Light;
        self.selected = default_selection(len);
    }

    pub fn plugin(&self) -> LightPlugin {
        let body = match (&self.source, &self.blocks) {
            (Some(source), blocks) => Body::Code {
                source: source.clone(),
                blocks: blocks.clone(),
            },
            (None, Some(blocks)) => Body::Blocks(blocks.clone()),
            (None, None) => Body::Code {
                source: String::new(),
                blocks: None,
            },
        };
        LightPlugin {
            format: 1,
            id: self.id.clone(),
            name: self.name.clone(),
            keyboard: self.keyboard.clone(),
            body,
            rules: self.rules.clone(),
        }
    }

    /// Why the plug-in cannot be used as it is, if it cannot.
    pub fn check(&self) -> Result<(), PluginError> {
        let plugin = self.plugin();
        LightPlugin::parse(&plugin.to_text()).map_err(|message| PluginError {
            line: None,
            message,
        })?;
        check(&plugin)
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn message(&self) -> Message {
        self.message
    }

    pub fn blocks(&self) -> Option<&Blocks> {
        self.blocks.as_ref()
    }

    pub fn code_edited(&self) -> bool {
        self.source.is_some()
    }

    pub fn code_text(&self) -> String {
        match (&self.source, &self.blocks) {
            (Some(source), _) => source.clone(),
            (None, Some(blocks)) => to_code(blocks),
            (None, None) => String::new(),
        }
    }

    pub fn set_source(&mut self, text: &str) {
        if self.read_only || text == self.code_text() {
            return;
        }
        // Back to what the blocks write: the plug-in is blocks again.
        self.source = match &self.blocks {
            Some(blocks) if to_code(blocks) == text => None,
            _ => Some(text.to_owned()),
        };
        self.touch();
    }

    pub fn set_name(&mut self, name: &str) {
        let name = visible_text(name);
        let name: String = name.trim().chars().take(MAX_NAME_CHARS).collect();
        if !self.read_only && !name.is_empty() && name != self.name {
            self.name = name;
            self.touch();
        }
    }

    /// The boxes of the message being edited.
    pub fn slots(&self) -> &[Slot] {
        let Some(blocks) = &self.blocks else {
            return &[];
        };
        match (self.message, &blocks.dark) {
            (Message::Dark, Dark::Own(slots)) => slots,
            _ => &blocks.light,
        }
    }

    fn slots_mut(&mut self) -> Option<&mut Vec<Slot>> {
        if self.read_only {
            return None;
        }
        let blocks = self.blocks.as_mut()?;
        match (self.message, &mut blocks.dark) {
            (Message::Dark, Dark::Own(slots)) => Some(slots),
            _ => Some(&mut blocks.light),
        }
    }

    pub fn selected_slot(&self) -> Option<Slot> {
        self.slots().get(self.selected).copied()
    }

    /// What may go in a box: a dark message of its own has no colour.
    pub fn choices(&self) -> impl Iterator<Item = Choice> + use<> {
        let dark = self.message == Message::Dark;
        Choice::ALL
            .into_iter()
            .filter(move |c| !(dark && c.is_colour()))
    }

    pub fn select(&mut self, index: usize) {
        self.selected = index.min(self.slots().len().saturating_sub(1));
    }

    fn put(&mut self, slot: Slot) {
        let at = self.selected;
        if self.slots().get(at).is_none_or(|s| *s == slot) {
            return;
        }
        if let Some(slots) = self.slots_mut() {
            slots[at] = slot;
            self.touch();
        }
    }

    pub fn choose(&mut self, choice: Choice) {
        if self.selected_slot().map(Choice::of) == Some(choice)
            || !self.choices().any(|c| c == choice)
        {
            return;
        }
        self.put(choice.slot());
    }

    pub fn set_number(&mut self, number: u8) {
        if matches!(self.selected_slot(), Some(Slot::Fixed(_))) {
            self.put(Slot::Fixed(number));
        }
    }

    pub fn step_number(&mut self, by: i16) {
        if let Some(Slot::Fixed(n)) = self.selected_slot() {
            self.set_number((i16::from(n) + by).clamp(0, 255) as u8);
        }
    }

    pub fn can_add(&self) -> bool {
        !self.read_only && self.slots().len() < MAX_BOXES
    }

    pub fn can_remove(&self) -> bool {
        !self.read_only && self.slots().len() > 1
    }

    pub fn add_box(&mut self) {
        if !self.can_add() {
            return;
        }
        if let Some(slots) = self.slots_mut() {
            slots.push(Slot::Fixed(0));
            self.selected = slots.len() - 1;
            self.touch();
        }
    }

    pub fn remove_box(&mut self) {
        if !self.can_remove() {
            return;
        }
        let at = self.selected;
        if let Some(slots) = self.slots_mut()
            && at < slots.len()
        {
            slots.remove(at);
            self.selected = at.saturating_sub(1);
            self.touch();
        }
    }

    pub fn dark_is_own(&self) -> bool {
        matches!(
            self.blocks,
            Some(Blocks {
                dark: Dark::Own(_),
                ..
            })
        )
    }

    /// "The same boxes, with no colour" or "Its own message". A new own message starts as the
    /// light one without its colours, and is edited at once.
    pub fn set_dark_own(&mut self, own: bool) {
        if self.read_only || own == self.dark_is_own() {
            return;
        }
        let Some(blocks) = &mut self.blocks else {
            return;
        };
        blocks.dark = if own {
            Dark::Own(
                blocks
                    .light
                    .iter()
                    .map(|&s| match Choice::of(s).is_colour() {
                        true => Slot::Fixed(0),
                        false => s,
                    })
                    .collect(),
            )
        } else {
            Dark::SameWithoutColour
        };
        self.touch();
        self.edit_message(if own { Message::Dark } else { Message::Light });
    }

    pub fn edit_message(&mut self, message: Message) {
        if message == Message::Dark && !self.dark_is_own() {
            return;
        }
        if message != self.message {
            self.message = message;
            self.selected = default_selection(self.slots().len());
        }
    }

    /// What the dark row says.
    pub fn dark_text(&self) -> String {
        match self.blocks.as_ref().map(|b| &b.dark) {
            Some(Dark::Own(slots)) => {
                let parts: Vec<String> = slots
                    .iter()
                    .map(|&s| match s {
                        Slot::Fixed(n) => n.to_string(),
                        other => Choice::of(other).label().to_lowercase(),
                    })
                    .collect();
                format!("Its own message: {}", parts.join(", "))
            }
            _ => "The same boxes, with no colour".into(),
        }
    }

    /// Whether the plug-in differs from the template it started from.
    fn edited_since_template(&self) -> bool {
        self.template
            .is_some_and(|t| self.source.is_some() || self.blocks != Some(t.blocks()))
    }

    pub fn pick_template(&mut self, template: Template) -> Move {
        if self.template.is_none() || self.read_only || self.template == Some(template) {
            return Move::Done;
        }
        if self.edited_since_template() {
            return Move::Ask;
        }
        self.apply_template(template);
        Move::Done
    }

    pub fn apply_template(&mut self, template: Template) {
        self.template = Some(template);
        self.rules = starting_rules(template == Template::OneColour);
        self.set_blocks(template.blocks());
        self.touch();
    }

    pub fn set_mode(&mut self, mode: Mode) -> Move {
        match mode {
            Mode::Code => self.mode = Mode::Code,
            Mode::Blocks if self.blocks.is_none() => return Move::NoBlocks,
            Mode::Blocks if self.source.is_some() => return Move::Ask,
            Mode::Blocks => self.mode = Mode::Blocks,
        }
        Move::Done
    }

    /// Drop the edits to the code and go back to the blocks.
    pub fn back_to_blocks(&mut self) {
        if let (false, Some(blocks)) = (self.read_only, self.blocks.clone()) {
            self.set_blocks(blocks);
            self.mode = Mode::Blocks;
            self.touch();
        }
    }

    /// Whether taking the found colours would replace the player's boxes, which send no colour
    /// number.
    pub fn colours_replace_message(&self) -> bool {
        !self.read_only
            && self.source.is_none()
            && self
                .blocks
                .as_ref()
                .is_some_and(|b| !b.light.contains(&Slot::ColourNumber))
    }

    /// The palette from "Find the colours". A message that sends no colour number becomes the
    /// one the colours were found with.
    pub fn use_colours(&mut self, palette: Vec<PaletteColour>) {
        if self.read_only || self.source.is_some() || palette.is_empty() {
            return;
        }
        let Some(blocks) = &mut self.blocks else {
            return;
        };
        if !blocks.light.contains(&Slot::ColourNumber) {
            let template = Template::SeveralColours.blocks();
            blocks.light = template.light;
            blocks.dark = template.dark;
            self.message = Message::Light;
        }
        blocks.palette = palette;
        self.selected = default_selection(self.slots().len());
        self.touch();
    }
}

/// The last box of the three-box messages is the interesting one.
fn default_selection(len: usize) -> usize {
    len.saturating_sub(1).min(2)
}

/// When to check the code and when to write the file.
#[derive(Debug, Default)]
pub struct Autosave {
    seen: u64,
    changed_at: f64,
    checked: Option<u64>,
    saved: u64,
    pub error: Option<PluginError>,
}

/// What [`Autosave::poll`] wants done now.
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum Due {
    Nothing,
    Check,
    Save,
}

impl Autosave {
    /// An editor as opened is what is on disk.
    pub fn new(error: Option<PluginError>) -> Self {
        Self {
            checked: Some(0),
            error,
            ..Self::default()
        }
    }

    pub fn poll(&mut self, revision: u64, now: f64) -> Due {
        if revision != self.seen {
            self.seen = revision;
            self.changed_at = now;
        }
        let quiet = now - self.changed_at;
        if self.checked != Some(revision) {
            return if quiet >= CHECK_DELAY {
                Due::Check
            } else {
                Due::Nothing
            };
        }
        if self.saved != revision && self.error.is_none() && quiet >= SAVE_DELAY {
            return Due::Save;
        }
        Due::Nothing
    }

    pub fn checked(&mut self, revision: u64, result: Result<(), PluginError>) {
        self.checked = Some(revision);
        self.error = result.err();
    }

    pub fn saved(&mut self, revision: u64) {
        self.saved = revision;
    }

    /// There are changes that are not in the file.
    pub fn unsaved(&self, revision: u64) -> bool {
        self.saved != revision
    }

    /// The line under the code.
    pub fn status(&self, revision: u64) -> (String, bool) {
        match &self.error {
            Some(e) => (e.to_string(), false),
            None if self.unsaved(revision) => ("No mistakes.".into(), true),
            None => ("No mistakes. Saved.".into(), true),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn editor() -> Editor {
        Editor::new(Template::SeveralColours, "Colour Keys 61", "Colour Keys 61")
    }

    #[test]
    fn a_new_plugin_gets_the_starting_rules_of_its_template() {
        let mut e = Editor::new(Template::SeveralColours, "A", "");
        assert_eq!(e.plugin().rules, light_plugins::starting_rules(false));
        e.pick_template(Template::OneColour);
        assert_eq!(e.plugin().rules, light_plugins::starting_rules(true));
    }

    #[test]
    fn saving_keeps_the_rules_of_the_plugin() {
        let mut plugin = Editor::new(Template::OneColour, "A", "").plugin();
        plugin.rules.clear();
        let mut e = Editor::open(plugin, false);
        e.set_name("B");
        assert_eq!(e.plugin().rules, []);
    }

    #[test]
    fn a_new_plug_in_starts_from_its_template_and_the_last_box_is_picked() {
        let e = editor();
        assert_eq!(e.slots().len(), 3);
        assert_eq!(e.selected, 2);
        assert_eq!(e.revision(), 0);
        assert!(e.check().is_ok());
        assert_eq!(
            Editor::new(Template::OneColour, " ", "").name,
            "New light plug-in"
        );
    }

    #[test]
    fn templates_change_freely_until_the_boxes_are_edited() {
        let mut e = editor();
        assert_eq!(e.pick_template(Template::OneColour), Move::Done);
        assert_eq!(e.template, Some(Template::OneColour));
        e.select(0);
        e.step_number(1);
        assert_eq!(e.pick_template(Template::AnyColour), Move::Ask);
        assert_eq!(e.slots()[0], Slot::Fixed(145), "asking changes nothing");
        e.apply_template(Template::AnyColour);
        assert_eq!(e.slots().len(), 7);
        let mut opened = Editor::open(e.plugin(), false);
        assert_eq!(opened.template, None);
        assert_eq!(opened.pick_template(Template::OneColour), Move::Done);
        assert_eq!(opened.slots().len(), 7);
    }

    #[test]
    fn boxes_are_chosen_counted_and_limited() {
        let mut e = editor();
        e.select(0);
        e.step_number(200);
        assert_eq!(e.slots()[0], Slot::Fixed(255));
        e.step_number(-300);
        assert_eq!(e.slots()[0], Slot::Fixed(0));
        e.choose(Choice::Red);
        assert_eq!(e.slots()[0], Slot::Red);
        e.choose(Choice::Number);
        assert_eq!(e.slots()[0], Slot::Fixed(127));
        for _ in 0..100 {
            e.add_box();
        }
        assert_eq!(e.slots().len(), MAX_BOXES);
        assert_eq!(e.selected, MAX_BOXES - 1);
        for _ in 0..100 {
            e.remove_box();
        }
        assert_eq!(e.slots().len(), 1);
        assert_eq!(e.selected, 0);
        assert!(!e.can_remove());
    }

    #[test]
    fn an_own_dark_message_is_edited_alone_and_has_no_colour() {
        let mut e = editor();
        assert_eq!(e.dark_text(), "The same boxes, with no colour");
        e.edit_message(Message::Dark);
        assert_eq!(e.message(), Message::Light, "there is no own message yet");
        e.set_dark_own(true);
        assert_eq!(e.message(), Message::Dark);
        assert_eq!(e.slots(), [Slot::Fixed(144), Slot::Key, Slot::Fixed(0)]);
        assert_eq!(e.dark_text(), "Its own message: 144, key, 0");
        assert!(e.choices().all(|c| !c.is_colour()));
        e.choose(Choice::Green);
        assert_eq!(e.slots()[2], Slot::Fixed(0));
        e.select(0);
        e.set_number(128);
        e.edit_message(Message::Light);
        assert_eq!(e.slots()[0], Slot::Fixed(144));
        e.set_dark_own(false);
        assert_eq!(e.dark_text(), "The same boxes, with no colour");
    }

    #[test]
    fn code_drops_back_to_blocks_at_once_until_it_is_edited() {
        let mut e = editor();
        assert_eq!(e.set_mode(Mode::Code), Move::Done);
        let written = e.code_text();
        e.set_source(&written);
        assert!(!e.code_edited());
        assert_eq!(e.revision(), 0);
        assert_eq!(e.set_mode(Mode::Blocks), Move::Done);
        e.set_mode(Mode::Code);
        e.set_source(&format!("{written}// mine\n"));
        assert!(e.code_edited() && e.plugin().is_code());
        assert_eq!(e.set_mode(Mode::Blocks), Move::Ask);
        assert_eq!(e.mode(), Mode::Code);
        e.set_source(&written);
        assert!(!e.plugin().is_code(), "typed back to the blocks' code");
        e.set_source("fn light(key, colour) {}");
        e.back_to_blocks();
        assert_eq!(e.mode(), Mode::Blocks);
        assert_eq!(e.code_text(), written);
    }

    #[test]
    fn a_script_without_blocks_has_no_blocks_to_go_back_to() {
        let mut p = editor().plugin();
        p.body = Body::Code {
            source: "fn light(key, colour) {}\nfn dark(key) {}".into(),
            blocks: None,
        };
        let mut e = Editor::open(p, false);
        assert_eq!(e.mode(), Mode::Code);
        assert_eq!(e.set_mode(Mode::Blocks), Move::NoBlocks);
    }

    #[test]
    fn a_community_plug_in_cannot_be_changed() {
        let mut e = Editor::open(editor().plugin(), true);
        e.set_name("Mine");
        e.choose(Choice::Key);
        e.add_box();
        e.remove_box();
        e.set_dark_own(true);
        e.set_source("x");
        assert_eq!(e.revision(), 0);
        assert_eq!(e.name, "Colour Keys 61");
    }

    #[test]
    fn found_colours_replace_the_palette_and_bring_a_message_that_uses_them() {
        let found = vec![PaletteColour {
            number: 5,
            colour: [1, 2, 3],
        }];
        let mut e = Editor::new(Template::OneColour, "A", "");
        e.use_colours(found.clone());
        let b = e.blocks().unwrap();
        assert_eq!(b.palette, found);
        assert_eq!(b.light, Template::SeveralColours.blocks().light);
        e.use_colours(Vec::new());
        assert_eq!(e.blocks().unwrap().palette, found);
    }

    #[test]
    fn only_a_message_without_a_colour_number_is_replaced_by_the_colours() {
        assert!(!editor().colours_replace_message());
        let own = Editor::new(Template::OneColour, "A", "");
        assert!(own.colours_replace_message());
        assert!(!Editor::open(own.plugin(), true).colours_replace_message());
        assert_eq!(own.revision(), 0, "asking changes nothing");
    }

    #[test]
    fn the_code_is_checked_after_300_ms_and_saved_after_500() {
        let mut a = Autosave::new(None);
        assert_eq!(a.poll(0, 10.0), Due::Nothing);
        assert_eq!(a.poll(1, 10.0), Due::Nothing);
        assert_eq!(a.poll(1, 10.29), Due::Nothing);
        assert_eq!(a.poll(1, 10.31), Due::Check);
        a.checked(1, Ok(()));
        assert_eq!(a.status(1), ("No mistakes.".to_string(), true));
        assert_eq!(a.poll(1, 10.4), Due::Nothing);
        assert_eq!(a.poll(1, 10.51), Due::Save);
        a.saved(1);
        assert_eq!(a.status(1).0, "No mistakes. Saved.");
        assert_eq!(a.poll(1, 20.0), Due::Nothing);
    }

    #[test]
    fn a_broken_plug_in_is_not_saved_and_says_why() {
        let mut e = editor();
        e.select(0);
        e.set_number(10);
        let mut a = Autosave::new(None);
        a.poll(e.revision(), 0.0);
        assert_eq!(a.poll(e.revision(), 1.0), Due::Check);
        a.checked(e.revision(), e.check());
        assert_eq!(a.poll(e.revision(), 2.0), Due::Nothing);
        assert!(a.unsaved(e.revision()));
        assert!(!a.status(e.revision()).1);
        e.set_number(144);
        a.poll(e.revision(), 3.0);
        a.checked(e.revision(), e.check());
        assert_eq!(a.poll(e.revision(), 3.6), Due::Save);
    }
}
