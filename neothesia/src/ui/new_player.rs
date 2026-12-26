//! The "New player" form: one name field over the page. The launch picker and the sidebar's
//! player switcher share it.

use neothesia_core::design::studio::{TextStyle, size, space};

use crate::profiles::validate_name;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{ButtonKind, ButtonProps, button, button_width};
use crate::ui::kit::focus;
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::kit::toggle::{Check, checkbox};
use crate::ui::layout::Rect;

const WIDTH: f32 = 520.0;
const NAME_MAX_CHARS: usize = 40;
const NAME_ERROR: &str = "Enter a name of 1 to 40 characters";

#[derive(Debug, PartialEq, Eq)]
pub enum NewPlayerAction {
    /// A valid name, trimmed, and whether the player is a child.
    Create {
        name: String,
        kids: bool,
    },
    Cancel,
}

pub struct NewPlayerDialog {
    name: TextInput,
    /// The name an error was shown for: the error stays until the text changes.
    refused: Option<String>,
    /// "For a child" is ticked.
    kids: Check,
    /// Not drawn yet.
    fresh: bool,
}

const FOR_A_CHILD: &str = "For a child, from age 3";

pub(crate) fn field_id() -> WidgetId {
    WidgetId::new("new-player").with("name")
}

pub(crate) fn kids_id() -> WidgetId {
    WidgetId::new("new-player").with("kids")
}

pub(crate) fn create_id() -> WidgetId {
    WidgetId::new("new-player").with("create")
}

pub(crate) fn cancel_id() -> WidgetId {
    WidgetId::new("new-player").with("cancel")
}

fn body_h() -> f32 {
    size::CONTROL
        + space::S8
        + TextStyle::Small.spec().line_height
        + space::S8
        + size::HIT_MIN
        + space::S16
        + size::CONTROL
}

impl NewPlayerDialog {
    pub fn new() -> Self {
        Self {
            name: TextInput::new(NAME_MAX_CHARS, "Player name"),
            refused: None,
            kids: Check::Off,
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
                // Under the line the name's error takes.
                let y = field.bottom() + 2.0 * space::S8 + TextStyle::Small.spec().line_height;
                let kids = Rect::new(body.x, y, body.w, size::HIT_MIN);
                checkbox(kids_id(), kids, &mut self.kids, FOR_A_CHILD, true);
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
                return Some(NewPlayerAction::Create {
                    name: name.to_string(),
                    kids: self.kids == Check::On,
                });
            }
            self.refused = Some(self.name.text.clone());
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::KeyCode;
    use crate::ui::kit::testing::*;
    use crate::ui::kit::{self, FrameInput};
    use crate::ui::theme::with_reduce_motion;

    fn run(d: &mut NewPlayerDialog, input: FrameInput) -> Option<NewPlayerAction> {
        let mut out = None;
        frame(input, || out = d.draw());
        out
    }

    fn typed(text: &str) -> FrameInput {
        FrameInput {
            typed: text.into(),
            ..FrameInput::default()
        }
    }

    #[test]
    fn the_child_box_is_reached_by_tab_and_passed_on() {
        with_reduce_motion(true, || {
            kit::reset();
            let mut d = NewPlayerDialog::new();
            run(&mut d, FrameInput::default());
            run(&mut d, typed("Nova"));
            run(&mut d, keys(&[KeyCode::Tab]));
            run(&mut d, FrameInput::default());
            assert!(focus::is_focused(kids_id()));
            assert_eq!(run(&mut d, keys(&[KeyCode::Space])), None);
            // Cancel, then Create.
            for _ in 0..2 {
                run(&mut d, keys(&[KeyCode::Tab]));
            }
            run(&mut d, FrameInput::default());
            assert!(focus::is_focused(create_id()));
            assert_eq!(
                run(&mut d, keys(&[KeyCode::Enter])),
                Some(NewPlayerAction::Create {
                    name: "Nova".into(),
                    kids: true
                })
            );
        });
    }

    #[test]
    fn the_child_label_is_whole_at_every_text_size() {
        for pct in [100, 130] {
            kit::reset();
            let mut d = NewPlayerDialog::new();
            let texts = drawn_at_scale(pct, || {
                d.draw();
            });
            assert!(texts.iter().any(|t| t.text == FOR_A_CHILD), "{pct}%");
            assert_no_problems("new player", texts_overlapping(&texts));
        }
    }
}
