//! Which bank plays when the chosen one is missing or unreadable, and how to say so.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reason {
    Missing,
    Unreadable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Plan {
    /// Load this bank as the chosen one.
    Load(PathBuf),
    /// The bundled bank plays.
    Bundled,
    /// No bank anywhere: silence, which must be explained.
    Nothing,
}

/// What is playing instead of the wanted bank.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Playing<'a> {
    Bundled,
    Bank(&'a Path),
}

/// What to play: the selected bank when it exists and has not failed, else the bundled
/// bank (unless it failed), else the first available bank that exists and has not failed.
/// `selected == bundled` gives `Bundled`.
pub fn plan(
    selected: Option<&Path>,
    exists: impl Fn(&Path) -> bool,
    bundled: Option<&Path>,
    available: &[PathBuf],
    failed: &[PathBuf],
) -> Plan {
    let usable = |p: &Path| !failed.iter().any(|f| f == p);
    let bundled = bundled.filter(|b| usable(b));
    if let Some(sel) = selected {
        if bundled == Some(sel) {
            return Plan::Bundled;
        }
        if usable(sel) && exists(sel) {
            return Plan::Load(sel.to_path_buf());
        }
    }
    if bundled.is_some() {
        return Plan::Bundled;
    }
    available
        .iter()
        .find(|p| usable(p) && exists(p))
        .map_or(Plan::Nothing, |p| Plan::Load(p.clone()))
}

fn stem(p: &Path) -> String {
    p.file_stem()
        .or_else(|| p.file_name())
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

/// The toast and status text. Names are file stems; the bundled bank is "the built-in piano".
/// `playing: None` means nothing plays.
pub fn notice_text(wanted: &Path, reason: Reason, playing: Option<Playing<'_>>) -> String {
    let Some(playing) = playing else {
        return "No piano sound: no sound bank could be loaded. Add one in Settings → Piano sound."
            .to_string();
    };
    let playing = match playing {
        Playing::Bundled => "the built-in piano".to_string(),
        Playing::Bank(p) => format!("“{}”", stem(p)),
    };
    let wanted = stem(wanted);
    match reason {
        Reason::Missing => format!("“{wanted}” was not found. Playing {playing} instead."),
        Reason::Unreadable => {
            format!("“{wanted}” could not be loaded. Playing {playing} instead.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> PathBuf {
        PathBuf::from(s)
    }

    fn only(existing: &'static [&'static str]) -> impl Fn(&Path) -> bool {
        move |path| existing.iter().any(|e| Path::new(e) == path)
    }

    #[test]
    fn the_selected_bank_plays_when_it_exists() {
        let got = plan(
            Some(Path::new("/a.sf2")),
            only(&["/a.sf2"]),
            Some(Path::new("/def.sf2")),
            &[],
            &[],
        );
        assert_eq!(got, Plan::Load(p("/a.sf2")));
    }

    #[test]
    fn a_missing_selection_falls_back_to_the_bundled_bank() {
        let got = plan(
            Some(Path::new("/a.sf2")),
            only(&[]),
            Some(Path::new("/def.sf2")),
            &[p("/b.sf2")],
            &[],
        );
        assert_eq!(got, Plan::Bundled);
    }

    #[test]
    fn without_a_bundled_bank_the_first_existing_available_one_plays() {
        let available = [p("/missing.sf2"), p("/b.sf2"), p("/c.sf2")];
        let got = plan(
            Some(Path::new("/a.sf2")),
            only(&["/b.sf2", "/c.sf2"]),
            None,
            &available,
            &[],
        );
        assert_eq!(got, Plan::Load(p("/b.sf2")));
        let got = plan(None, only(&["/b.sf2", "/c.sf2"]), None, &available, &[]);
        assert_eq!(got, Plan::Load(p("/b.sf2")));
    }

    #[test]
    fn failed_banks_are_skipped() {
        let a = p("/a.sf2");
        let got = plan(
            Some(&a),
            only(&["/a.sf2"]),
            Some(Path::new("/def.sf2")),
            &[],
            std::slice::from_ref(&a),
        );
        assert_eq!(got, Plan::Bundled);
        let failed = [p("/def.sf2")];
        let got = plan(
            None,
            only(&["/b.sf2"]),
            Some(Path::new("/def.sf2")),
            &[p("/def.sf2"), p("/b.sf2")],
            &failed,
        );
        assert_eq!(got, Plan::Load(p("/b.sf2")));
        let failed = [p("/a.sf2"), p("/b.sf2")];
        let got = plan(
            Some(Path::new("/a.sf2")),
            only(&["/a.sf2", "/b.sf2"]),
            None,
            &[p("/b.sf2")],
            &failed,
        );
        assert_eq!(got, Plan::Nothing);
    }

    #[test]
    fn selecting_the_bundled_bank_is_the_bundled_plan() {
        let got = plan(
            Some(Path::new("/def.sf2")),
            only(&["/def.sf2"]),
            Some(Path::new("/def.sf2")),
            &[],
            &[],
        );
        assert_eq!(got, Plan::Bundled);
    }

    #[test]
    fn no_bank_anywhere_is_nothing() {
        assert_eq!(plan(None, only(&[]), None, &[], &[]), Plan::Nothing);
        assert_eq!(
            plan(
                Some(Path::new("/a.sf2")),
                only(&[]),
                None,
                &[p("/b.sf2")],
                &[]
            ),
            Plan::Nothing
        );
    }

    #[test]
    fn no_selection_plays_the_bundled_bank() {
        assert_eq!(
            plan(
                None,
                only(&[]),
                Some(Path::new("/def.sf2")),
                &[p("/b.sf2")],
                &[]
            ),
            Plan::Bundled
        );
    }

    #[test]
    fn the_texts_name_what_happened_and_what_plays() {
        let wanted = Path::new("/banks/Felt Upright.sf2");
        assert_eq!(
            notice_text(wanted, Reason::Missing, Some(Playing::Bundled)),
            "“Felt Upright” was not found. Playing the built-in piano instead."
        );
        assert_eq!(
            notice_text(
                wanted,
                Reason::Unreadable,
                Some(Playing::Bank(Path::new("/x/Grand.sf2")))
            ),
            "“Felt Upright” could not be loaded. Playing “Grand” instead."
        );
        assert_eq!(
            notice_text(wanted, Reason::Missing, None),
            "No piano sound: no sound bank could be loaded. Add one in Settings → Piano sound."
        );
    }
}
