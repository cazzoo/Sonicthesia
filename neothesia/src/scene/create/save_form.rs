//! The Save form: a title (required), an artist, and the choice when the name is taken.

use std::path::PathBuf;

use neothesia_core::design::colors;

use crate::create::store::MAX_TEXT;
use crate::gfx::prelude::*;
use crate::scene::courses::ui::{self, rgb};
use crate::scene::ply_fonts;
use crate::ui::components::TextField;

/// What the form asks the page to do.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FormAction {
    None,
    Cancel,
    /// Save under the title's name; a taken name comes back as [`SaveForm::name_taken`].
    Save,
    /// Overwrite the file the name clashed with.
    Replace(PathBuf),
    /// Keep the other file and save under the next free name.
    SaveAsNew,
}

pub struct SaveForm {
    pub title: TextField,
    pub artist: TextField,
    /// Set after a save found the name taken: the file in the way.
    pub name_taken: Option<PathBuf>,
    /// The title `name_taken` was found for; a different title clears it.
    taken_title: String,
    pub error: Option<String>,
}

impl SaveForm {
    pub fn new(title: &str, artist: &str) -> Self {
        let mut title_field = TextField::new(MAX_TEXT, "Title").with_text(title);
        title_field.focused = title.is_empty();
        Self {
            title: title_field,
            artist: TextField::new(MAX_TEXT, "Artist (optional)").with_text(artist),
            name_taken: None,
            taken_title: String::new(),
            error: None,
        }
    }

    pub fn set_name_taken(&mut self, path: PathBuf) {
        self.taken_title = self.title.text.clone();
        self.name_taken = Some(path);
    }

    pub fn title_ok(&self) -> bool {
        !self.title.text.trim().is_empty()
    }

    pub fn artist_text(&self) -> Option<String> {
        let a = self.artist.text.trim();
        (!a.is_empty()).then(|| a.to_string())
    }

    /// True while a text box has the keyboard (page shortcuts must not fire).
    pub fn typing(&self) -> bool {
        self.title.focused || self.artist.focused
    }

    pub fn draw(&mut self, input: (f32, f32, bool)) -> FormAction {
        if self.name_taken.is_some() && self.title.text != self.taken_title {
            self.name_taken = None;
        }
        let (x, y, w, h) = (560.0, 300.0, 800.0, if self.name_taken.is_some() { 380.0 } else { 330.0 });
        draw_rectangle(0.0, 0.0, 1920.0, 1080.0, Color::new(0.0, 0.0, 0.0, 0.6));
        draw_rectangle(x, y, w, h, rgb(colors::SURFACE_CONTAINER_HIGH));
        ply_fonts::draw_headline("Save recording", x + 30.0, y + 52.0, 30.0, rgb(colors::ON_SURFACE));

        let mut action = FormAction::None;
        // A click on a field is the only way to move focus; Enter in the title moves on.
        if self.title.render(x + 30.0, y + 80.0, w - 60.0, 48.0, input) {
            self.title.focused = false;
            self.artist.focused = true;
        }
        if self.artist.render(x + 30.0, y + 144.0, w - 60.0, 48.0, input) && self.title_ok() {
            action = FormAction::Save;
        }

        let mut by = y + 214.0;
        if let Some(path) = self.name_taken.clone() {
            ply_fonts::draw_body("A recording with this name exists", x + 30.0, by + 22.0, 18.0, rgb(colors::TERTIARY));
            by += 40.0;
            if ui::button("Replace", x + 30.0, by, 180.0, 52.0, false, input) {
                action = FormAction::Replace(path);
            }
            if ui::button("Save as new", x + 226.0, by, 200.0, 52.0, true, input) {
                action = FormAction::SaveAsNew;
            }
        } else {
            if let Some(e) = &self.error {
                ply_fonts::draw_body(e, x + 30.0, by + 22.0, 16.0, rgb(colors::TERTIARY));
            } else if !self.title_ok() {
                ui::body("A title is required", x + 30.0, by + 22.0, 16.0);
            }
            by += 40.0;
            let save = ui::button("Save", x + 30.0, by, 180.0, 52.0, true, input);
            if save && self.title_ok() {
                action = FormAction::Save;
            }
        }
        if ui::button("Cancel", x + w - 210.0, by, 180.0, 52.0, false, input) {
            action = FormAction::Cancel;
        }
        action
    }
}
