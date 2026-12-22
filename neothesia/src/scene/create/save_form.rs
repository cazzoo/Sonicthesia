//! The Save form's state: a title (required), an artist, and the choice when the name is
//! taken. The dialog that draws it is in `view.rs`.

use std::path::PathBuf;

use crate::create::store::MAX_TEXT;
use crate::ui::kit::text_input::TextInput;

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
    pub title: TextInput,
    pub artist: TextInput,
    /// Set after a save found the name taken: the file in the way.
    pub name_taken: Option<PathBuf>,
    /// The title `name_taken` was found for; a different title clears it.
    taken_title: String,
    pub error: Option<String>,
    /// The title field takes the keyboard when the dialog next draws.
    pub focus_pending: bool,
}

impl SaveForm {
    pub fn new(title: &str, artist: &str) -> Self {
        Self {
            title: TextInput::new(MAX_TEXT, "Title").with_text(title),
            artist: TextInput::new(MAX_TEXT, "Artist (optional)").with_text(artist),
            name_taken: None,
            taken_title: String::new(),
            error: None,
            focus_pending: true,
        }
    }

    pub fn set_name_taken(&mut self, path: PathBuf) {
        self.taken_title = self.title.text.clone();
        self.name_taken = Some(path);
    }

    /// A different title is a different name: the clash no longer stands.
    pub fn forget_stale_clash(&mut self) {
        if self.name_taken.is_some() && self.title.text != self.taken_title {
            self.name_taken = None;
        }
    }

    pub fn title_ok(&self) -> bool {
        !self.title.text.trim().is_empty()
    }

    pub fn artist_text(&self) -> Option<String> {
        let a = self.artist.text.trim();
        (!a.is_empty()).then(|| a.to_string())
    }
}
