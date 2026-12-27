//! The "New player" form: one name field over the page. The launch picker and the sidebar's
//! player switcher share it.

use neothesia_core::design::studio::{TextStyle, size, space};

use crate::profiles::validate_name;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, button, button_width};
use crate::ui::kit::focus;
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::layout::Rect;

const WIDTH: f32 = 520.0;
const NAME_MAX_CHARS: usize = 40;
const NAME_ERROR: &str = "Enter a name of 1 to 40 characters";

#[derive(Debug, PartialEq, Eq)]
pub enum NewPlayerAction {
    /// A valid name, trimmed.
    Create(String),
    Cancel,
}

pub struct NewPlayerDialog {
    name: TextInput,
    /// The name an error was shown for: the error stays until the text changes.
    refused: Option<String>,
    /// Not drawn yet.
    fresh: bool,
}

pub(crate) fn field_id() -> WidgetId {
    WidgetId::new("new-player").with("name")
}

pub(crate) fn create_id() -> WidgetId {
    WidgetId::new("new-player").with("create")
}

pub(crate) fn cancel_id() -> WidgetId {
    WidgetId::new("new-player").with("cancel")
}

fn body_h() -> f32 {
    size::CONTROL + space::S8 + TextStyle::Small.spec().line_height + space::S16 + size::CONTROL
}

impl NewPlayerDialog {
    pub fn new() -> Self {
        Self {
            name: TextInput::new(NAME_MAX_CHARS, "Player name"),
            refused: None,
            fresh: true,
        }
    }

    #[cfg(test)]
    pub(crate) fn text(&self) -> &str {
        &self.name.text
    }

    /// Draw the form over the page; `Some` once the player created or cancelled. Call inside
    /// the kit frame, after the page.
    pub fn draw(&mut self) -> Option<NewPlayerAction> {
        let fresh = std::mem::replace(&mut self.fresh, false);
        if fresh || focus::focused().is_none() {
            focus::focus(field_id());
        }
        let spec = FormModal {
            title: "New player".into(),
            width: WIDTH,
            dismissable: true,
        };
        let error =
            (self.refused.as_deref() == Some(self.name.text.as_str())).then_some(NAME_ERROR);
        let (mut submit, mut cancel) = (false, false);
        let response = form_modal(
            WidgetId::new("new-player"),
            &spec,
            body_h(),
            |body: Rect| {
                let field = Rect::new(body.x, body.y, body.w, size::CONTROL);
                submit = text_field(field_id(), field, &mut self.name, error, true).clicked;
                let props = |label, kind| ButtonProps {
                    label,
                    kind,
                    ..ButtonProps::default()
                };
                let create = props("Create", ButtonKind::Primary);
                let back = props("Cancel", ButtonKind::Secondary);
                let y = body.bottom() - size::CONTROL;
                let create_w = button_width(&create);
                let back_w = button_width(&back);
                let create_x = body.right() - create_w;
                let back_rect = Rect::new(create_x - space::S12 - back_w, y, back_w, size::CONTROL);
                // Tab order: Cancel, then Create.
                cancel = button(cancel_id(), back_rect, &back).clicked;
                submit |= button(
                    create_id(),
                    Rect::new(create_x, y, create_w, size::CONTROL),
                    &create,
                )
                .clicked;
            },
        );
        if fresh {
            // The key that opened the form (Space) is not part of the name.
            self.name.text.clear();
        }
        if cancel || response.dismissed {
            return Some(NewPlayerAction::Cancel);
        }
        if submit {
            let name = self.name.text.trim();
            if validate_name(name).is_ok() {
                return Some(NewPlayerAction::Create(name.to_string()));
            }
            self.refused = Some(self.name.text.clone());
        }
        None
    }
}
