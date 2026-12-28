//! What the plug-in editor holds, apart from how it is drawn: the plug-in being edited, the
//! changes to it, and when to save.

use light_plugins::{
    Blocks, Body, LightPlugin, PluginError, Rule, Slot, Template, check, starting_rules, to_code,
    visible_text,
};

use super::words::{self, Word};

/// Seconds without a change before the code is checked, then before it is saved.
pub const CHECK_DELAY: f64 = 0.3;
pub const SAVE_DELAY: f64 = 0.5;
pub const MAX_NAME_CHARS: usize = 60;
pub const NEW_NAME: &str = "New light plug-in";

/// `text` as a name may hold it.
pub fn clean_name(text: &str) -> String {
    visible_text(text)
        .trim()
        .chars()
        .take(MAX_NAME_CHARS)
        .collect()
}

#[derive(Clone, Debug)]
pub struct Editor {
    pub id: String,
    pub name: String,
    pub keyboard: String,
    /// How the keyboard is lit: the set-up's blocks, or code.
    body: Body,
    /// What is lit when.
    rules: Vec<Rule>,
    pub read_only: bool,
    /// Counts every change to the plug-in.
    revision: u64,
}

impl Editor {
    /// A plug-in that lights a keyboard with several colours, until the set-up says otherwise.
    pub fn new(name: &str, keyboard: &str) -> Self {
        let name = clean_name(name);
        Self {
            id: "plugin".into(),
            name: if name.is_empty() {
                NEW_NAME.into()
            } else {
                name
            },
            keyboard: clean_name(keyboard),
            body: Body::Blocks(Template::SeveralColours.blocks()),
            rules: starting_rules(false),
            read_only: false,
            revision: 0,
        }
    }

    pub fn open(plugin: LightPlugin, read_only: bool) -> Self {
        Self {
            id: plugin.id,
            name: plugin.name,
            keyboard: plugin.keyboard,
            body: plugin.body,
            rules: plugin.rules,
            read_only,
            revision: 0,
        }
    }

    pub fn revision(&self) -> u64 {
        self.revision
    }

    fn touch(&mut self) {
        self.revision += 1;
    }

    pub fn plugin(&self) -> LightPlugin {
        LightPlugin {
            format: 1,
            id: self.id.clone(),
            name: self.name.clone(),
            keyboard: self.keyboard.clone(),
            body: self.body.clone(),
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

    /// The code was written by hand.
    pub fn code_edited(&self) -> bool {
        matches!(self.body, Body::Code { .. })
    }

    pub fn code_text(&self) -> String {
        match &self.body {
            Body::Code { source, .. } => source.clone(),
            Body::Blocks(blocks) => to_code(blocks),
        }
    }

    pub fn set_source(&mut self, text: &str) {
        if self.read_only || text == self.code_text() {
            return;
        }
        let blocks = match &self.body {
            Body::Blocks(blocks) => Some(blocks.clone()),
            Body::Code { blocks, .. } => blocks.clone(),
        };
        // Typed back to what the set-up wrote: not edited by hand any more.
        self.body = match blocks {
            Some(blocks) if to_code(&blocks) == text => Body::Blocks(blocks),
            blocks => Body::Code {
                source: text.to_owned(),
                blocks,
            },
        };
        self.touch();
    }

    pub fn set_name(&mut self, name: &str) {
        let name = clean_name(name);
        if !self.read_only && !name.is_empty() && name != self.name {
            self.name = name;
            self.touch();
        }
    }

    /// The keyboard it is made for.
    pub fn set_keyboard(&mut self, name: &str) {
        let name = clean_name(name);
        if !self.read_only && name != self.keyboard {
            self.keyboard = name;
            self.touch();
        }
    }

    /// Take the set-up's way of lighting. A new plug-in also gets the rules that suit it; after
    /// that the rules are the player's.
    pub fn set_up(&mut self, blocks: Blocks, starting: bool) {
        if self.read_only {
            return;
        }
        if starting {
            self.rules = starting_rules(!blocks.light.contains(&Slot::ColourNumber));
        }
        self.body = Body::Blocks(blocks);
        self.touch();
    }

    pub fn rules(&self) -> &[Rule] {
        &self.rules
    }

    pub fn add_rule(&mut self) -> Option<usize> {
        if self.read_only {
            return None;
        }
        let added = words::add(&mut self.rules);
        if added.is_some() {
            self.touch();
        }
        added
    }

    pub fn remove_rule(&mut self, i: usize) {
        if !self.read_only && words::remove(&mut self.rules, i) {
            self.touch();
        }
    }

    pub fn move_rule_up(&mut self, i: usize) {
        if !self.read_only && words::move_up(&mut self.rules, i) {
            self.touch();
        }
    }

    pub fn set_word(&mut self, i: usize, word: Word) {
        if !self.read_only && words::set(&mut self.rules, i, word) {
            self.touch();
        }
    }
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
    use light_plugins::{RuleHand, default_rules};

    fn editor() -> Editor {
        Editor::new("Colour Keys 61", "Colour Keys 61")
    }

    fn one_colour() -> Blocks {
        Template::OneColour.blocks()
    }

    #[test]
    fn a_new_plug_in_lights_in_several_colours_with_the_starting_rules() {
        let e = editor();
        assert_eq!(e.rules(), starting_rules(false));
        assert_eq!(e.revision(), 0);
        assert!(!e.code_edited());
        assert!(e.check().is_ok());
        assert_eq!(Editor::new(" ", "").name, "New light plug-in");
    }

    #[test]
    fn the_first_set_up_brings_rules_and_a_later_one_keeps_them() {
        let mut e = editor();
        e.set_up(one_colour(), true);
        assert_eq!(e.rules(), default_rules());
        e.set_word(0, Word::Hand(RuleHand::Left));
        e.set_up(Template::SeveralColours.blocks(), false);
        assert_eq!(e.rules().len(), 1);
        assert_eq!(e.rules()[0].hand, RuleHand::Left);
        assert_eq!(
            e.plugin().body,
            Body::Blocks(Template::SeveralColours.blocks())
        );
    }

    #[test]
    fn a_set_up_replaces_code_written_by_hand() {
        let mut e = editor();
        e.set_source("fn light(key, colour) {}\nfn dark(key) {}");
        assert!(e.code_edited());
        e.set_up(one_colour(), false);
        assert!(!e.code_edited());
    }

    #[test]
    fn code_is_hand_written_until_it_is_typed_back() {
        let mut e = editor();
        let written = e.code_text();
        e.set_source(&written);
        assert_eq!(e.revision(), 0);
        e.set_source(&format!("{written}// mine\n"));
        assert!(e.code_edited() && e.plugin().is_code());
        e.set_source(&written);
        assert!(!e.plugin().is_code());
    }

    #[test]
    fn saving_keeps_the_rules_of_the_plugin() {
        let mut plugin = editor().plugin();
        plugin.rules.clear();
        let mut e = Editor::open(plugin, false);
        e.set_name("B");
        assert_eq!(e.plugin().rules, []);
    }

    #[test]
    fn every_change_to_the_rules_counts_and_nothing_else() {
        let mut e = editor();
        e.move_rule_up(0);
        e.remove_rule(9);
        assert_eq!(e.revision(), 0);
        e.move_rule_up(1);
        e.remove_rule(0);
        assert_eq!(e.add_rule(), Some(2));
        assert_eq!(e.revision(), 3);
    }

    #[test]
    fn a_community_plug_in_cannot_be_changed() {
        let mut e = Editor::open(editor().plugin(), true);
        e.set_name("Mine");
        e.add_rule();
        e.remove_rule(0);
        e.move_rule_up(1);
        e.set_word(0, Word::Hand(RuleHand::Left));
        e.set_source("x");
        e.set_up(one_colour(), true);
        assert_eq!(e.revision(), 0);
        assert_eq!(e.plugin(), editor().plugin());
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
        let good = e.code_text();
        e.set_source("fn light(key, colour) { sen");
        let mut a = Autosave::new(None);
        a.poll(e.revision(), 0.0);
        assert_eq!(a.poll(e.revision(), 1.0), Due::Check);
        a.checked(e.revision(), e.check());
        assert_eq!(a.poll(e.revision(), 2.0), Due::Nothing);
        assert!(a.unsaved(e.revision()));
        assert!(!a.status(e.revision()).1);
        e.set_source(&good);
        a.poll(e.revision(), 3.0);
        a.checked(e.revision(), e.check());
        assert_eq!(a.poll(e.revision(), 3.6), Due::Save);
    }
}
