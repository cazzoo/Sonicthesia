//! A kids game or course as data: the file format and its rules, shared by the game and the
//! community server. A pack may come from a stranger, so it is size-capped before parsing and
//! validated after.

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

pub const FORMAT: u32 = 1;
/// Largest pack file, checked before parsing.
pub const MAX_BYTES: usize = 16 * 1024;
pub const MAX_STONES: usize = 8;
pub const MAX_NOTES: usize = 16;
/// The white keys from C; a note is below this.
pub const KEYS: u8 = 8;

const MAX_TITLE_CHARS: usize = 80;
const ID_CHARS: std::ops::RangeInclusive<usize> = 8..=64;
const AGES: std::ops::RangeInclusive<u8> = 3..=6;
/// The pack is nested four deep; this stops anything much deeper early.
const RECURSION_LIMIT: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PackKind {
    Game,
    Course,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Picture {
    Moon,
    Star,
    Bell,
    Boat,
    House,
    Heart,
    Fish,
    Tree,
}

impl Picture {
    pub const ALL: [Picture; 8] = [
        Picture::Moon,
        Picture::Star,
        Picture::Bell,
        Picture::Boat,
        Picture::House,
        Picture::Heart,
        Picture::Fish,
        Picture::Tree,
    ];
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Activity {
    Learn,
    Light,
    Ear,
    Wake,
}

impl Activity {
    pub const ALL: [Activity; 4] = [
        Activity::Learn,
        Activity::Light,
        Activity::Ear,
        Activity::Wake,
    ];
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stone {
    pub id: u32,
    pub activity: Activity,
    /// 0..8, the white keys from C.
    pub notes: Vec<u8>,
}

/// What stops a stone from being played, for the editor to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Empty,
    TooLong,
    /// Each sleeping character wakes once.
    RepeatedInWake,
    /// Telling who sang needs two singers.
    EarNeedsTwo,
}

impl Stone {
    pub fn problem(&self) -> Option<Problem> {
        if self.notes.is_empty() {
            return Some(Problem::Empty);
        }
        if self.notes.len() > MAX_NOTES {
            return Some(Problem::TooLong);
        }
        let different = self.notes.iter().collect::<BTreeSet<_>>().len();
        match self.activity {
            Activity::Wake if different < self.notes.len() => Some(Problem::RepeatedInWake),
            Activity::Ear if different < 2 => Some(Problem::EarNeedsTwo),
            _ => None,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pack {
    pub format: u32,
    pub id: String,
    pub kind: PackKind,
    pub title: String,
    pub age: u8,
    pub picture: Picture,
    pub stones: Vec<Stone>,
}

/// 8 to 64 characters of `[a-z0-9-]`, so an id is safe as a file name on every system.
pub fn valid_id(id: &str) -> bool {
    ID_CHARS.contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Control characters and those that show as nothing or reorder the text around them.
fn hidden_char(c: char) -> bool {
    c.is_control()
        || matches!(
            c,
            '\u{ad}'
                | '\u{34f}'
                | '\u{61c}'
                | '\u{115f}'
                | '\u{1160}'
                | '\u{17b4}'
                | '\u{17b5}'
                | '\u{180e}'
                | '\u{200b}'..='\u{200f}'
                | '\u{2028}'..='\u{202e}'
                | '\u{2060}'..='\u{206f}'
                | '\u{3164}'
                | '\u{feff}'
                | '\u{ffa0}'
                | '\u{fff9}'..='\u{fffb}'
                | '\u{e0000}'..='\u{e007f}'
        )
}

/// Whether a title may hold this character: it shows, and does not reorder the text around it.
pub fn title_char(c: char) -> bool {
    !hidden_char(c)
}

impl Pack {
    /// The rules of a finished pack, the only kind a child is given or anyone shares.
    pub fn validate(&self) -> Result<(), String> {
        self.check_draft()?;
        if self.title.is_empty() || self.title != self.title.trim() {
            return Err("the title is empty or has spaces around it".into());
        }
        let stones = match self.kind {
            PackKind::Game => 1..=1,
            PackKind::Course => 1..=MAX_STONES,
        };
        if !stones.contains(&self.stones.len()) {
            return Err("a game has 1 stone and a course 1 to 8".into());
        }
        match self.stones.iter().find_map(|s| Some((s.id, s.problem()?))) {
            Some((id, problem)) => Err(format!("stone {id} cannot be played: {problem:?}")),
            None => Ok(()),
        }
    }

    /// The bounds that hold even for an unfinished draft.
    pub fn check_draft(&self) -> Result<(), String> {
        if self.format > FORMAT {
            return Err("made with a newer version of the app".into());
        }
        if self.format != FORMAT {
            return Err("unknown file format".into());
        }
        if !valid_id(&self.id) {
            return Err("the id must be 8 to 64 characters of a-z, 0-9 and -".into());
        }
        if self.title.chars().count() > MAX_TITLE_CHARS {
            return Err("the title is longer than 80 characters".into());
        }
        if self.title.chars().any(hidden_char) {
            return Err("the title has a control or invisible character".into());
        }
        if !AGES.contains(&self.age) {
            return Err("the age must be 3 to 6".into());
        }
        let most = match self.kind {
            PackKind::Game => 1,
            PackKind::Course => MAX_STONES,
        };
        if self.stones.len() > most {
            return Err("too many stones".into());
        }
        let mut ids = BTreeSet::new();
        for stone in &self.stones {
            if !ids.insert(stone.id) {
                return Err("two stones have the same id".into());
            }
            if stone.notes.len() > MAX_NOTES {
                return Err("a stone has more than 16 notes".into());
            }
            if stone.notes.iter().any(|&n| n >= KEYS) {
                return Err("a note is not one of the 8 keys".into());
            }
        }
        Ok(())
    }
}

fn options() -> ron::Options {
    ron::Options::default().with_recursion_limit(RECURSION_LIMIT)
}

fn check_size(text: &str) -> Result<(), String> {
    match text.len() > MAX_BYTES {
        true => Err("the file is too big".into()),
        false => Ok(()),
    }
}

/// The format number alone, to tell a newer file from a broken one.
fn newer_format(text: &str) -> bool {
    #[derive(Deserialize)]
    #[serde(rename = "Pack")]
    struct Head {
        format: u32,
    }
    options()
        .from_str::<Head>(text)
        .is_ok_and(|head| head.format > FORMAT)
}

fn read(text: &str) -> Result<Pack, String> {
    check_size(text)?;
    options()
        .from_str(text)
        .map_err(|e| match newer_format(text) {
            true => "made with a newer version of the app".into(),
            false => format!("not a kids pack: {e}"),
        })
}

fn write(pack: &Pack) -> Result<String, String> {
    let text = options()
        .to_string_pretty(pack, ron::ser::PrettyConfig::default())
        .map_err(|e| format!("cannot write the pack: {e}"))?;
    check_size(&text)?;
    Ok(text)
}

/// Read a finished pack. The size is checked before anything is parsed.
pub fn parse(text: &str) -> Result<Pack, String> {
    let pack = read(text)?;
    pack.validate()?;
    Ok(pack)
}

/// The file text of a finished pack.
pub fn to_text(pack: &Pack) -> Result<String, String> {
    pack.validate()?;
    write(pack)
}

/// Read a draft, which may be unfinished but stays within [`Pack::check_draft`].
pub fn parse_draft(text: &str) -> Result<Pack, String> {
    let pack = read(text)?;
    pack.check_draft()?;
    Ok(pack)
}

/// The file text of a draft.
pub fn draft_to_text(pack: &Pack) -> Result<String, String> {
    pack.check_draft()?;
    write(pack)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stone(id: u32, activity: Activity, notes: &[u8]) -> Stone {
        Stone {
            id,
            activity,
            notes: notes.to_vec(),
        }
    }

    fn pack() -> Pack {
        Pack {
            format: FORMAT,
            id: "abcd-1234".into(),
            kind: PackKind::Course,
            title: "Au clair de la lune".into(),
            age: 4,
            picture: Picture::Moon,
            stones: vec![
                stone(1, Activity::Learn, &[0, 0, 0, 1, 2]),
                stone(2, Activity::Wake, &[0, 7]),
            ],
        }
    }

    fn refused(change: impl FnOnce(&mut Pack)) -> String {
        let mut p = pack();
        change(&mut p);
        let error = p.validate().unwrap_err();
        assert!(to_text(&p).is_err());
        // Refused on the way in too.
        if let Ok(text) = ron::to_string(&p) {
            assert!(parse(&text).is_err(), "{text}");
        }
        error
    }

    fn accepted(change: impl FnOnce(&mut Pack)) {
        let mut p = pack();
        change(&mut p);
        assert_eq!(p.validate(), Ok(()));
        assert_eq!(parse(&to_text(&p).unwrap()), Ok(p));
    }

    #[test]
    fn round_trip_every_kind_picture_and_activity() {
        for picture in Picture::ALL {
            accepted(|p| p.picture = picture);
        }
        for activity in Activity::ALL {
            accepted(|p| {
                p.kind = PackKind::Game;
                p.stones = vec![stone(u32::MAX, activity, &[0, 7])];
            });
        }
    }

    #[test]
    fn the_largest_pack_fits_the_size_cap() {
        accepted(|p| {
            p.id = "a".repeat(64);
            p.title = "\u{1F600}".repeat(80);
            p.stones = (0..8)
                .map(|i| stone(u32::MAX - i, Activity::Learn, &[7; 16]))
                .collect();
        });
    }

    #[test]
    fn format_rules() {
        assert!(refused(|p| p.format = 2).contains("newer version"));
        refused(|p| p.format = 0);
        // A newer file with things this version does not know still says so.
        let text = "(format: 7, id: \"abcd-1234\", shiny: true)";
        assert!(parse(text).unwrap_err().contains("newer version"));
    }

    #[test]
    fn id_rules() {
        accepted(|p| p.id = "a".repeat(8));
        for bad in [
            "",
            "abcdefg",
            &"a".repeat(65),
            "Abcd-1234",
            "abcd_1234",
            "../../etc",
            "abcd/1234",
            "abcd\\1234",
            "abcd.1234",
            "nick@abcd1234",
            "abcd-123é",
        ] {
            refused(|p| p.id = bad.to_string());
        }
    }

    #[test]
    fn title_rules() {
        accepted(|p| p.title = "a".to_string());
        accepted(|p| p.title = "é".repeat(80));
        for bad in [
            "",
            " x",
            "x ",
            "a\nb",
            "a\tb",
            "a\u{0}b",
            "a\u{200b}b",
            "a\u{200d}b",
            "a\u{202e}b",
            "a\u{2066}b",
            "a\u{200f}b",
            "a\u{61c}b",
            "a\u{feff}b",
            "a\u{e0041}b",
            &"a".repeat(81),
        ] {
            refused(|p| p.title = bad.to_string());
        }
    }

    #[test]
    fn age_rules() {
        for age in 3..=6 {
            accepted(|p| p.age = age);
        }
        for age in [0, 2, 7, 255] {
            refused(|p| p.age = age);
        }
    }

    #[test]
    fn stone_count_and_ids() {
        refused(|p| p.stones.clear());
        refused(|p| p.kind = PackKind::Game);
        refused(|p| p.stones = (0..9).map(|i| stone(i, Activity::Learn, &[0])).collect());
        refused(|p| p.stones[1].id = 1);
    }

    #[test]
    fn note_rules() {
        refused(|p| p.stones[0].notes.clear());
        accepted(|p| p.stones[0].notes = vec![7; 16]);
        refused(|p| p.stones[0].notes = vec![0; 17]);
        refused(|p| p.stones[0].notes = vec![8]);
        refused(|p| p.stones[0].notes = vec![255]);
        refused(|p| p.stones[1].notes = vec![0, 1, 0]);
        refused(|p| p.stones[0] = stone(1, Activity::Ear, &[3, 3]));
        accepted(|p| p.stones[0] = stone(1, Activity::Ear, &[3, 4, 3]));
    }

    #[test]
    fn problems_for_the_editor() {
        let of = |a, n: &[u8]| stone(1, a, n).problem();
        assert_eq!(of(Activity::Learn, &[]), Some(Problem::Empty));
        assert_eq!(of(Activity::Ear, &[]), Some(Problem::Empty));
        assert_eq!(of(Activity::Light, &[0; 17]), Some(Problem::TooLong));
        assert_eq!(of(Activity::Wake, &[1, 1]), Some(Problem::RepeatedInWake));
        assert_eq!(of(Activity::Ear, &[1]), Some(Problem::EarNeedsTwo));
        assert_eq!(of(Activity::Light, &[1, 1]), None);
    }

    #[test]
    fn hostile_text_is_refused_without_a_crash() {
        let good = to_text(&pack()).unwrap();
        let unknown = good.replacen("age:", "script: \"x\", age:", 1);
        assert!(parse(&unknown).is_err());
        let in_stone = good.replacen("activity:", "url: \"x\", activity:", 1);
        assert!(parse(&in_stone).is_err());
        let twice = good.replacen("age:", "age: 3, age:", 1);
        assert!(parse(&twice).is_err());
        let big = format!("{good}{}", " ".repeat(MAX_BYTES));
        assert_eq!(parse(&big), Err("the file is too big".to_string()));
        assert_eq!(parse_draft(&big), Err("the file is too big".to_string()));
        let depth = MAX_BYTES - 100;
        for text in [
            String::new(),
            "(".repeat(depth),
            "[".repeat(depth),
            format!("(stones: {}", "[".repeat(depth)),
            format!("(format: {}", "Some(".repeat(depth / 5)),
            format!("(x: {}", "[".repeat(depth)),
            "/*".repeat(depth / 2),
            format!("#![enable({}", "a".repeat(depth)),
            good[..good.len() / 2].to_string(),
        ] {
            assert!(parse(&text).is_err());
            assert!(parse_draft(&text).is_err());
        }
    }

    #[test]
    fn drafts_may_be_unfinished_but_stay_in_bounds() {
        let mut p = pack();
        p.title = String::new();
        p.stones = vec![stone(1, Activity::Ear, &[])];
        assert!(p.validate().is_err());
        assert_eq!(parse_draft(&draft_to_text(&p).unwrap()), Ok(p.clone()));
        p.stones.clear();
        assert_eq!(parse_draft(&draft_to_text(&p).unwrap()), Ok(p.clone()));
        p.stones = vec![stone(1, Activity::Learn, &[8])];
        assert!(draft_to_text(&p).is_err());
        assert!(parse_draft(&ron::to_string(&p).unwrap()).is_err());
    }
}
