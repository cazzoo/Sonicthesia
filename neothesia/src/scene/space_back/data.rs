//! What "Get your space back" shows: pure state and copy, no context and no drawing.

use crate::community::client::ClientError;
use crate::community::space::KEY_NOT_SAVED;
use crate::scene::community::user_message;
use community_proto::api::ApiErrorCode;

/// A failed claim: the line next to the field, and whether it is worth trying again as it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub message: String,
    pub retry: bool,
}

/// The plain message for a failed link or recovery code.
pub fn claim_problem(e: &ClientError, recovery: bool) -> Problem {
    let mut retry = false;
    let message = match e {
        ClientError::Unreachable => {
            retry = true;
            "Can't reach the server. Check your internet connection.".to_string()
        }
        ClientError::BadResponse(m) if m.contains("forget the account") => {
            "This profile already has an account. Forget it first.".to_string()
        }
        ClientError::BadResponse(m) if m == KEY_NOT_SAVED => {
            retry = true;
            "This computer could not save its key, so it was not signed in. Check that the disk \
             is not full, then try again."
                .to_string()
        }
        ClientError::BadResponse(_) if recovery => "That is not a recovery code".to_string(),
        ClientError::BadResponse(_) => {
            retry = true;
            "Something went wrong, please try again".to_string()
        }
        ClientError::Api(api) => match api.code {
            ApiErrorCode::LinkCodeInvalid => "That code is wrong or has expired".to_string(),
            ApiErrorCode::RateLimited => {
                retry = true;
                "Too many tries. Wait a while, then try again.".to_string()
            }
            ApiErrorCode::NotOwner => {
                "This profile already has an account. Forget it first.".to_string()
            }
            ApiErrorCode::TooLarge => {
                "That space already has 10 computers. Remove one there first.".to_string()
            }
            ApiErrorCode::NotFound => "No account was found for this recovery code".to_string(),
            ApiErrorCode::DeviceRemoved => {
                "This computer was removed from that space. Use a link code instead.".to_string()
            }
            _ => user_message(e),
        },
    };
    Problem { message, retry }
}

/// What a sync has brought so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Arrived {
    pub nickname: String,
    /// A sync has succeeded here.
    pub synced: bool,
    pub level: Option<u32>,
    /// Songs of the space: the player's own and the catalogue's, once the server has said.
    pub songs: Option<(usize, usize)>,
    /// Songs still to download.
    pub songs_left: usize,
    /// Downloads have stopped and these songs did not come.
    pub songs_missing: usize,
    /// Community courses still to download.
    pub courses_left: usize,
    /// The last sync failed.
    pub failed: bool,
    /// The songs of the space could not be read.
    pub songs_unread: bool,
    /// Linked, but this computer could not write its key.
    pub key_unsaved: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    Back,
    /// Not here yet: what to say.
    Waiting(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub title: &'static str,
    pub line: String,
    pub mark: Mark,
}

fn waiting(a: &Arrived) -> Mark {
    Mark::Waiting(
        if a.failed {
            "Waiting"
        } else {
            "Coming\u{2026}"
        }
        .to_string(),
    )
}

fn mark(here: bool, a: &Arrived) -> Mark {
    if here { Mark::Back } else { waiting(a) }
}

/// The four rows of "Welcome back".
pub fn rows(a: &Arrived) -> [Row; 4] {
    let profile = match a.level {
        Some(level) if a.synced => {
            format!("{}, level {level}, achievements, streak", a.nickname)
        }
        _ => format!("{}, achievements, streak", a.nickname),
    };
    let songs_line = match a.songs {
        Some((own, catalogue)) => {
            format!("{own} of your files and {catalogue} from the catalogue")
        }
        None => "Your MIDI songs".to_string(),
    };
    let songs_mark = if a.songs_unread {
        Mark::Waiting("Waiting".to_string())
    } else if a.synced && a.songs_left > 0 {
        Mark::Waiting(format!("{} left", a.songs_left))
    } else if a.synced && a.songs_missing > 0 {
        Mark::Waiting(format!("{} missing", a.songs_missing))
    } else {
        mark(a.synced && a.songs.is_some(), a)
    };
    [
        Row {
            title: "Your profile",
            line: profile,
            mark: mark(a.synced, a),
        },
        Row {
            title: "Your progress",
            line: "Scores, history, courses and coach".to_string(),
            mark: mark(a.synced && a.courses_left == 0, a),
        },
        Row {
            title: "Your songs",
            line: songs_line,
            mark: songs_mark,
        },
        Row {
            title: "Your preferences",
            line: "Theme, note names, colours and view".to_string(),
            mark: mark(a.synced, a),
        },
    ]
}

/// Said when the computer was linked but could not write its key.
pub const KEY_UNSAVED: &str = "This computer could not save its key. You are linked until you \
                               close the app; after that, link it again.";

/// The line above the retry button, when something will not arrive on its own.
pub fn retry_line(a: &Arrived) -> Option<&'static str> {
    if a.failed && !a.synced {
        Some("Can't reach the server. Your space will come once it can be reached.")
    } else if a.songs_unread {
        Some("Your songs could not be read yet.")
    } else if a.synced && a.songs_left == 0 && a.songs_missing > 0 {
        Some("Some songs did not download.")
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use community_proto::api::ApiError;

    fn api(code: ApiErrorCode) -> ClientError {
        ClientError::Api(ApiError {
            code,
            message: String::new(),
            existing: None,
        })
    }

    #[test]
    fn a_failed_code_says_why_in_plain_words() {
        let p = claim_problem(&api(ApiErrorCode::LinkCodeInvalid), false);
        assert_eq!(p.message, "That code is wrong or has expired");
        assert!(!p.retry);
        assert!(claim_problem(&ClientError::Unreachable, false).retry);
        assert!(claim_problem(&api(ApiErrorCode::RateLimited), false).retry);
        assert_eq!(
            claim_problem(&ClientError::BadResponse("bad char".into()), true).message,
            "That is not a recovery code"
        );
        for code in [ApiErrorCode::TooLarge, ApiErrorCode::NotOwner] {
            let m = claim_problem(&api(code), false).message;
            assert!(
                !m.split(' ').any(|w| w == "file") && !m.contains("TooLarge"),
                "{m}"
            );
        }
    }

    fn marks(a: &Arrived) -> [Mark; 4] {
        rows(a).map(|r| r.mark)
    }

    #[test]
    fn a_row_says_back_only_once_its_part_is_here() {
        let mut a = Arrived {
            nickname: "moonlit_keys".into(),
            songs: Some((18, 9)),
            ..Default::default()
        };
        assert!(
            marks(&a).iter().all(|m| *m != Mark::Back),
            "before the sync"
        );
        a.synced = true;
        a.level = Some(12);
        a.songs_left = 3;
        a.courses_left = 1;
        assert_eq!(
            marks(&a),
            [
                Mark::Back,
                Mark::Waiting("Coming\u{2026}".into()),
                Mark::Waiting("3 left".into()),
                Mark::Back
            ]
        );
        assert_eq!(
            rows(&a)[0].line,
            "moonlit_keys, level 12, achievements, streak"
        );
        a.songs_left = 0;
        a.courses_left = 0;
        assert!(marks(&a).iter().all(|m| *m == Mark::Back));
        assert_eq!(
            rows(&a)[2].line,
            "18 of your files and 9 from the catalogue"
        );
        a.songs_missing = 2;
        assert_eq!(marks(&a)[2], Mark::Waiting("2 missing".into()));
        assert!(retry_line(&a).is_some());
    }

    #[test]
    fn offline_offers_a_retry() {
        let a = Arrived {
            failed: true,
            ..Default::default()
        };
        assert!(retry_line(&a).is_some());
        let unread = Arrived {
            synced: true,
            songs_unread: true,
            ..Default::default()
        };
        assert!(retry_line(&unread).is_some());
        assert_eq!(marks(&a)[0], Mark::Waiting("Waiting".into()));
    }
}
