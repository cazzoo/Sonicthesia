//! Preferences. The app owns the config in memory: a sync is given the current value and
//! answers with the one to apply.

pub use super::records::Prefs;
use super::records::{Body, Extra};
use super::shadow;
use neothesia_core::config::Config;
use rusqlite::{Connection, OptionalExtension, Result};

impl Prefs {
    pub fn from_config(c: &Config) -> Self {
        Self {
            ui_theme: c.ui_theme().to_string(),
            follow_system_theme: c.follow_system_theme(),
            text_scale: c.text_scale(),
            reduce_motion: c.reduce_motion(),
            note_labels: c.note_labels(),
            naming: c.note_naming(),
            accidentals: c.accidentals(),
            key_names: c.key_names(),
            note_colours: c.note_colours(),
            piano_theme: c.piano_theme_name().to_string(),
            animation_speed: c.animation_speed(),
            library_view: c.library_view().map(String::from),
            library_sort: c.library_sort().map(String::from),
            note_view: Some(c.note_view()),
            extra: Extra::new(),
        }
    }

    /// Set the values that differ; the caller saves.
    pub fn apply_to(&self, c: &mut Config) {
        let now = Self::from_config(c);
        c.set_ui_theme(self.ui_theme.clone());
        c.set_follow_system_theme(self.follow_system_theme);
        c.set_text_scale(self.text_scale);
        c.set_reduce_motion(self.reduce_motion);
        c.set_note_labels(self.note_labels);
        c.set_note_naming(self.naming);
        c.set_accidentals(self.accidentals);
        c.set_key_names(self.key_names);
        if now.piano_theme != self.piano_theme {
            c.set_piano_theme_name(self.piano_theme.clone());
        }
        if c.note_colours() != self.note_colours {
            c.set_note_colours(self.note_colours);
        }
        c.set_animation_speed(self.animation_speed);
        c.set_library_view(self.library_view.clone());
        c.set_library_sort(self.library_sort.clone());
        if let Some(view) = self.note_view {
            c.set_note_view(view);
        }
    }

    fn known(&self) -> Self {
        Self {
            extra: Extra::new(),
            ..self.clone()
        }
    }
}

/// The three-way merge. `base` is the value last synced here, `None` before the first sync:
/// the server's then wins. Otherwise the side that changed wins, and this computer when both
/// did.
pub fn resolve(local: &Prefs, base: Option<&Prefs>, server: Option<&Prefs>) -> Prefs {
    let Some(server) = server else {
        return local.clone();
    };
    // A field an older record lacks is no change on either side.
    let filled = |p: &Prefs| Prefs {
        note_view: p.note_view.or(local.note_view),
        ..p.known()
    };
    let take_server = base.is_none_or(|base| local.known() == filled(base));
    let mut out = if take_server {
        filled(server)
    } else {
        local.clone()
    };
    out.extra = server.extra.clone();
    out
}

/// What the server has: `Ok(None)` for nothing, `Err` for a value this version cannot read,
/// which must then not be written over.
fn server(conn: &Connection) -> Result<std::result::Result<Option<Prefs>, ()>> {
    let body: Option<String> = conn
        .query_row(
            "SELECT body FROM sync_shadow
             WHERE collection = 'prefs' AND id = 'main' AND deleted = 0",
            [],
            |r| r.get(0),
        )
        .optional()?;
    Ok(match body.map(|b| Body::parse("prefs", &b)) {
        None => Ok(None),
        Some(Some(Ok(Body::Prefs(p)))) => Ok(Some(p)),
        Some(_) => {
            log::warn!("sync: unreadable preferences");
            Err(())
        }
    })
}

fn base(conn: &Connection) -> Result<Option<Prefs>> {
    Ok(shadow::meta(conn, "prefs")?.and_then(|j| serde_json::from_str(&j).ok()))
}

/// The value this computer should have, and whether it must be pushed. `None` when the
/// server's cannot be read.
pub fn current(conn: &Connection, local: &Prefs) -> Result<Option<(Prefs, bool)>> {
    let Ok(server) = server(conn)? else {
        return Ok(None);
    };
    let wanted = resolve(local, base(conn)?.as_ref(), server.as_ref());
    let push = server.as_ref() != Some(&wanted);
    Ok(Some((wanted, push)))
}

/// Remember what was synced, once the server has it.
pub fn set_base(conn: &Connection, value: &Prefs) -> Result<()> {
    shadow::set_meta(conn, "prefs", &Body::Prefs(value.clone()).to_json())
}
