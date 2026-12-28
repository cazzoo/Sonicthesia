//! The Share form: what is uploaded, and the rights checkbox that gates it.

use crate::community::Request;
use crate::community::share::{CourseShare, ShareItem};
use crate::ui::kit::text_input::TextInput;
use community_proto::api::{ItemKind, ShareMeta};

/// Text next to the checkbox (also what `RightsRequired` shows).
pub const RIGHTS_TEXT: &str = "I have the right to share this";

enum Payload {
    Song(Vec<u8>),
    Course(CourseShare),
}

pub struct ShareForm {
    pub kind: ItemKind,
    pub title: TextInput,
    pub subtitle: TextInput,
    pub tags: TextInput,
    pub difficulty: u8,
    pub rights: bool,
    /// Songs a course brings along.
    pub song_count: usize,
    pub error: Option<String>,
    pub submitting: bool,
    /// The Title field takes focus when the dialog first draws.
    pub focus_pending: bool,
    payload: Payload,
}

impl ShareForm {
    fn base(kind: ItemKind, title: &str, subtitle: &str, sub_max: usize, payload: Payload) -> Self {
        Self {
            kind,
            title: TextInput::new(80, "Title").with_text(title),
            subtitle: TextInput::new(
                sub_max,
                match kind {
                    ItemKind::Song => "Artist",
                    ItemKind::Course | ItemKind::KidsPack => "Description",
                    ItemKind::LightPlugin => "Keyboard",
                },
            )
            .with_text(subtitle),
            tags: TextInput::new(120, "calm, waltz"),
            difficulty: 3,
            rights: false,
            song_count: 0,
            error: None,
            submitting: false,
            focus_pending: true,
            payload,
        }
    }

    pub fn for_song(bytes: Vec<u8>, meta: &ShareMeta) -> Self {
        let mut f = Self::base(
            ItemKind::Song,
            &meta.title,
            &meta.subtitle,
            80,
            Payload::Song(bytes),
        );
        f.difficulty = meta.difficulty.clamp(1, 5);
        f
    }

    pub fn for_course(title: &str, description: &str, share: CourseShare) -> Self {
        let n = share.songs.len();
        let mut f = Self::base(
            ItemKind::Course,
            title,
            description,
            200,
            Payload::Course(share),
        );
        f.song_count = n;
        f
    }

    /// The Share button works only with the rights box ticked and a title.
    pub fn can_submit(&self) -> bool {
        self.rights && !self.title.text.trim().is_empty() && !self.submitting
    }

    pub fn meta(&self) -> ShareMeta {
        let mut tags: Vec<String> = Vec::new();
        for t in self.tags.text.split(',') {
            let t: String = t.trim().chars().take(24).collect();
            if !t.is_empty() && !tags.contains(&t) {
                tags.push(t);
            }
        }
        tags.truncate(8);
        ShareMeta {
            title: self.title.text.trim().to_string(),
            subtitle: self.subtitle.text.trim().to_string(),
            difficulty: self.difficulty.clamp(1, 5),
            tags,
            rights_confirmed: self.rights,
        }
    }

    /// The upload request; `None` while the form is not ready.
    pub fn take_request(&mut self) -> Option<Request> {
        if !self.can_submit() {
            return None;
        }
        self.submitting = true;
        self.error = None;
        let item = match &self.payload {
            Payload::Song(b) => ShareItem::Song(b.clone()),
            Payload::Course(c) => ShareItem::Course(c.clone()),
        };
        Some(Request::Share {
            item,
            meta: self.meta(),
        })
    }

    pub fn info_line(&self) -> Option<String> {
        (self.kind == ItemKind::Course && self.song_count > 0).then(|| {
            let s = if self.song_count == 1 {
                "song"
            } else {
                "songs"
            };
            format!(
                "This course uses {} {s}; they will be shared too",
                self.song_count
            )
        })
    }

    pub fn heading(&self) -> &'static str {
        match self.kind {
            ItemKind::Song => "Share a song",
            ItemKind::Course => "Share a course",
            // Its own form: see `kids_share`.
            ItemKind::KidsPack => "Share a game or course",
            ItemKind::LightPlugin => "Share a light plug-in",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form() -> ShareForm {
        let meta = ShareMeta {
            title: "Tune".into(),
            subtitle: "Someone".into(),
            difficulty: 2,
            tags: vec![],
            rights_confirmed: false,
        };
        ShareForm::for_song(vec![1, 2, 3], &meta)
    }

    #[test]
    fn share_button_disabled_until_rights_ticked() {
        let mut f = form();
        assert!(!f.rights, "unchecked by default");
        assert!(!f.can_submit());
        assert!(f.take_request().is_none());
        f.rights = true;
        assert!(f.can_submit());
        assert!(matches!(f.take_request(), Some(Request::Share { .. })));
        assert!(!f.can_submit(), "not twice while sending");
    }

    #[test]
    fn needs_a_title() {
        let mut f = form();
        f.rights = true;
        f.title.text.clear();
        assert!(!f.can_submit());
    }

    #[test]
    fn meta_cleans_tags_and_carries_rights() {
        let mut f = form();
        f.tags.type_in(" easy, ,Rock,easy,a,b,c,d,e,f,g", 0);
        f.rights = true;
        let m = f.meta();
        assert_eq!(m.tags.len(), 8);
        assert_eq!(&m.tags[..2], ["easy", "Rock"]);
        assert!(m.rights_confirmed);
        assert_eq!(m.difficulty, 2);
    }

    #[test]
    fn course_form_mentions_its_songs() {
        let share = CourseShare {
            songs: vec![("a.mid".into(), "x".into()), ("b.mid".into(), "y".into())],
            ron: String::new(),
        };
        let f = ShareForm::for_course("T", "D", share);
        assert_eq!(
            f.info_line().as_deref(),
            Some("This course uses 2 songs; they will be shared too")
        );
        assert!(form().info_line().is_none());
    }
}
