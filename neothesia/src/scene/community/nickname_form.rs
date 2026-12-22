//! First account step: choose a nickname (the key is made on the player's computer).

use super::user_message;
use crate::community::Request;
use crate::community::client::ClientError;
use crate::ui::kit::text_input::TextInput;
use community_proto::api::ApiError;
use community_proto::ids::validate_nickname;

pub struct NicknameForm {
    pub nick: TextInput,
    pub error: Option<String>,
    /// The field takes focus when the dialog next draws.
    pub focus_pending: bool,
}

impl NicknameForm {
    pub fn new() -> Self {
        Self {
            nick: TextInput::new(20, "Your nickname")
                .allowing(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-'),
            error: None,
            focus_pending: true,
        }
    }

    /// The request to send, or an inline error when the nickname is not valid.
    pub fn submit(&mut self) -> Option<Request> {
        match validate_nickname(&self.nick.text) {
            Ok(_) => {
                self.error = None;
                Some(Request::CreateAccount(self.nick.text.clone()))
            }
            Err(code) => {
                self.error = Some(user_message(&ClientError::Api(ApiError {
                    code,
                    message: String::new(),
                    existing: None,
                })));
                None
            }
        }
    }

    /// Show a server error under the field; the typed text stays.
    pub fn apply_error(&mut self, e: &ClientError) {
        self.error = Some(user_message(e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ApiErrorCode;

    #[test]
    fn invalid_nickname_is_refused_locally() {
        let mut f = NicknameForm::new();
        f.nick.type_in("ab", 0);
        assert!(f.submit().is_none());
        assert!(f.error.is_some());
        f.nick.type_in("c", 0);
        assert!(matches!(f.submit(), Some(Request::CreateAccount(n)) if n == "abc"));
        assert!(f.error.is_none());
    }

    #[test]
    fn nickname_taken_keeps_the_typed_text() {
        let mut f = NicknameForm::new();
        f.nick.type_in("alice", 0);
        f.apply_error(&ClientError::Api(ApiError {
            code: ApiErrorCode::NicknameTaken,
            message: "taken".into(),
            existing: None,
        }));
        assert_eq!(f.nick.text, "alice");
        assert_eq!(f.error.as_deref(), Some("That nickname is taken"));
    }
}
