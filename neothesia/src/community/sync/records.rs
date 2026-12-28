//! The body of each collection, and how two versions of it merge. Pure.
//!
//! Every merge is commutative, associative and idempotent. Fields a newer version of the app
//! added are kept in `extra`, so a push never drops them.

use neothesia_core::config::{Accidentals, KeyNames, NoteColours, NoteNaming, NoteView};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub type Extra = BTreeMap<String, Value>;

pub trait Merge: Sized {
    fn merge(a: &Self, b: &Self) -> Self;
}

/// Union of the unknown fields; of two values for one field, the greater as text.
fn join_extra(a: &Extra, b: &Extra) -> Extra {
    let mut out = a.clone();
    for (k, v) in b {
        let older = out
            .get(k)
            .is_none_or(|old| old.to_string().cmp(&v.to_string()).is_lt());
        if older {
            out.insert(k.clone(), v.clone());
        }
    }
    out
}

/// For records that never change once made (events with a random id): should two bodies ever
/// differ, every computer picks the same one.
fn pick<T: Serialize + Clone>(a: &T, b: &T) -> T {
    let text = |v: &T| serde_json::to_string(v).unwrap_or_default();
    if text(a) >= text(b) {
        a.clone()
    } else {
        b.clone()
    }
}

fn max_f64(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

fn max_opt_f64(a: Option<f64>, b: Option<f64>) -> Option<f64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(max_f64(a, b)),
        _ => a.or(b),
    }
}

fn min_opt(a: Option<i64>, b: Option<i64>) -> Option<i64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.min(b)),
        _ => a.or(b),
    }
}

/// One XP award. `key` never holds a file path: a song is `sha:<hex>`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Xp {
    pub day: i64,
    pub kind: String,
    pub key: String,
    pub xp: i64,
    pub ts: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub sha: String,
    pub score: i64,
    pub accuracy: f64,
    pub streak: i64,
    pub stars: i64,
    pub perfect: i64,
    pub good: i64,
    pub okay: i64,
    pub miss: i64,
    pub played_at: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub sha: String,
    pub started_at: i64,
    pub speed: f32,
    pub timed: bool,
    #[serde(default)]
    pub mode: Option<String>,
    #[serde(default)]
    pub hands: Option<String>,
    #[serde(default)]
    pub speed_pct: Option<i64>,
    /// See [`pack_notes`].
    pub notes: String,
    #[serde(flatten)]
    pub extra: Extra,
}

/// One note of a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PackedNote {
    pub time_s: f32,
    pub pitch: u8,
    pub left: bool,
    pub hit: bool,
    pub timing_ms: f32,
    pub wrong_near: u8,
}

const NOTE_BYTES: usize = 9;

/// Base64 of 9 bytes per note: f32 time, u8 pitch, u8 hand (bit 0) and hit (bit 1),
/// i16 timing in 0.1 ms, u8 wrong keys near. Little endian.
pub fn pack_notes(notes: &[PackedNote]) -> String {
    let mut bytes = Vec::with_capacity(notes.len() * NOTE_BYTES);
    for n in notes {
        bytes.extend(n.time_s.to_le_bytes());
        bytes.push(n.pitch);
        bytes.push(u8::from(n.left) | (u8::from(n.hit) << 1));
        // `as` saturates, and turns NaN into 0.
        bytes.extend(((n.timing_ms * 10.0).round() as i16).to_le_bytes());
        bytes.push(n.wrong_near);
    }
    data_encoding::BASE64.encode(&bytes)
}

pub fn unpack_notes(text: &str) -> Option<Vec<PackedNote>> {
    let bytes = data_encoding::BASE64.decode(text.as_bytes()).ok()?;
    if bytes.len() % NOTE_BYTES != 0 {
        return None;
    }
    Some(
        bytes
            .chunks(NOTE_BYTES)
            .map(|c| PackedNote {
                time_s: f32::from_le_bytes([c[0], c[1], c[2], c[3]]),
                pitch: c[4],
                left: c[5] & 1 != 0,
                hit: c[5] & 2 != 0,
                timing_ms: f32::from(i16::from_le_bytes([c[6], c[7]])) / 10.0,
                wrong_near: c[8],
            })
            .collect(),
    )
}

/// The statistics of one song.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SongStats {
    pub play_count: i64,
    #[serde(default)]
    pub best_score: Option<f64>,
    pub best_stars: i64,
    pub best_streak: i64,
    #[serde(default)]
    pub last_played: Option<i64>,
    /// The score of the run at `last_played`.
    #[serde(default)]
    pub last_score: Option<f64>,
    #[serde(default)]
    pub first_played: Option<i64>,
    /// Local day of the first and the latest play.
    #[serde(default)]
    pub first_day: Option<i64>,
    #[serde(default)]
    pub last_day: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for SongStats {
    fn merge(a: &Self, b: &Self) -> Self {
        let (last_played, last_score) = match a.last_played.cmp(&b.last_played) {
            std::cmp::Ordering::Greater => (a.last_played, a.last_score),
            std::cmp::Ordering::Less => (b.last_played, b.last_score),
            std::cmp::Ordering::Equal => (a.last_played, max_opt_f64(a.last_score, b.last_score)),
        };
        Self {
            play_count: a.play_count.max(b.play_count),
            best_score: max_opt_f64(a.best_score, b.best_score),
            best_stars: a.best_stars.max(b.best_stars),
            best_streak: a.best_streak.max(b.best_streak),
            last_played,
            last_score,
            first_played: min_opt(a.first_played, b.first_played),
            first_day: min_opt(a.first_day, b.first_day),
            last_day: a.last_day.max(b.last_day),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

/// The hands the player gave the tracks of a song: the newest choice wins.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Hands {
    pub roles: String,
    pub changed_at: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Hands {
    fn merge(a: &Self, b: &Self) -> Self {
        let newest = if (a.changed_at, &a.roles) >= (b.changed_at, &b.roles) {
            a
        } else {
            b
        };
        Self {
            roles: newest.roles.clone(),
            changed_at: newest.changed_at,
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StreakDay {
    pub day: i64,
    pub active_secs: f64,
    pub practice_done: bool,
    pub lessons: i64,
    pub new_stars: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for StreakDay {
    fn merge(a: &Self, b: &Self) -> Self {
        Self {
            day: a.day.max(b.day),
            active_secs: max_f64(a.active_secs, b.active_secs),
            practice_done: a.practice_done || b.practice_done,
            lessons: a.lessons.max(b.lessons),
            new_stars: a.new_stars.max(b.new_stars),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Streak {
    pub current: i64,
    pub longest: i64,
    pub freezes: i64,
    pub earn_counter: i64,
    #[serde(default)]
    pub last_eval_day: Option<i64>,
    #[serde(default)]
    pub max_day: Option<i64>,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Streak {
    fn merge(a: &Self, b: &Self) -> Self {
        let (current, freezes, earn_counter) = match a.last_eval_day.cmp(&b.last_eval_day) {
            std::cmp::Ordering::Greater => (a.current, a.freezes, a.earn_counter),
            std::cmp::Ordering::Less => (b.current, b.freezes, b.earn_counter),
            std::cmp::Ordering::Equal => (
                a.current.max(b.current),
                a.freezes.max(b.freezes),
                a.earn_counter.max(b.earn_counter),
            ),
        };
        Self {
            current,
            longest: a.longest.max(b.longest),
            freezes,
            earn_counter,
            last_eval_day: a.last_eval_day.max(b.last_eval_day),
            max_day: a.max_day.max(b.max_day),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Stat {
    pub value: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Stat {
    fn merge(a: &Self, b: &Self) -> Self {
        Self {
            value: a.value.max(b.value),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Achievement {
    pub unlocked_at: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Achievement {
    fn merge(a: &Self, b: &Self) -> Self {
        Self {
            unlocked_at: a.unlocked_at.min(b.unlocked_at),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Challenge {
    pub kind: String,
    pub target: i64,
    pub progress: i64,
    pub reward: i64,
    pub day: i64,
    pub weekly: bool,
    pub done: bool,
    pub swapped: bool,
    pub pos: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Challenge {
    fn merge(a: &Self, b: &Self) -> Self {
        let extra = join_extra(&a.extra, &b.extra);
        if a.day != b.day {
            let later = if a.day > b.day { a } else { b };
            return Self {
                extra,
                ..later.clone()
            };
        }
        // Two computers can generate different challenges under one id: all keep the same.
        let def = |c: &Self| (c.kind.clone(), c.target, c.reward, c.weekly, c.pos);
        let base = if def(a) >= def(b) { a } else { b };
        Self {
            progress: a.progress.max(b.progress),
            done: a.done || b.done,
            swapped: a.swapped || b.swapped,
            extra,
            ..base.clone()
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WeakTag {
    pub since: i64,
    pub notes: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for WeakTag {
    fn merge(a: &Self, b: &Self) -> Self {
        Self {
            since: a.since.min(b.since),
            notes: a.notes.max(b.notes),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lesson {
    pub course_id: String,
    pub lesson_id: String,
    pub best_stars: i64,
    pub best_accuracy: f64,
    pub attempts: i64,
    pub skipped: bool,
    pub last_day: i64,
    pub review_step: i64,
    pub due_day: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Lesson {
    fn merge(a: &Self, b: &Self) -> Self {
        let (review_step, due_day) = match a.last_day.cmp(&b.last_day) {
            std::cmp::Ordering::Greater => (a.review_step, a.due_day),
            std::cmp::Ordering::Less => (b.review_step, b.due_day),
            std::cmp::Ordering::Equal => {
                (a.review_step.max(b.review_step), a.due_day.max(b.due_day))
            }
        };
        Self {
            course_id: a.course_id.clone().max(b.course_id.clone()),
            lesson_id: a.lesson_id.clone().max(b.lesson_id.clone()),
            best_stars: a.best_stars.max(b.best_stars),
            best_accuracy: max_f64(a.best_accuracy, b.best_accuracy),
            attempts: a.attempts.max(b.attempts),
            skipped: a.skipped && b.skipped,
            last_day: a.last_day.max(b.last_day),
            review_step,
            due_day,
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

/// A downloaded community course; its id is the server's.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Course {
    pub version: i64,
    #[serde(flatten)]
    pub extra: Extra,
}

impl Merge for Course {
    fn merge(a: &Self, b: &Self) -> Self {
        Self {
            version: a.version.max(b.version),
            extra: join_extra(&a.extra, &b.extra),
        }
    }
}

/// The preferences that follow the player. Merged three ways, see [`super::prefs`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Prefs {
    pub ui_theme: String,
    pub follow_system_theme: bool,
    pub text_scale: u16,
    pub reduce_motion: bool,
    pub note_labels: bool,
    pub naming: NoteNaming,
    pub accidentals: Accidentals,
    pub key_names: KeyNames,
    pub note_colours: NoteColours,
    pub piano_theme: String,
    pub animation_speed: f32,
    #[serde(default)]
    pub library_view: Option<String>,
    #[serde(default)]
    pub library_sort: Option<String>,
    /// `None` in a record written before the note views: the computer keeps its own.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note_view: Option<NoteView>,
    #[serde(flatten)]
    pub extra: Extra,
}

macro_rules! bodies {
    ($($variant:ident($ty:ty) = $name:literal),* $(,)?) => {
        #[derive(Debug, Clone, PartialEq)]
        pub enum Body {
            $($variant($ty)),*
        }

        impl Body {
            pub fn collection(&self) -> &'static str {
                match self {
                    $(Self::$variant(_) => $name),*
                }
            }

            /// `None` for a collection this version does not know.
            pub fn parse(collection: &str, json: &str) -> Option<serde_json::Result<Self>> {
                fn read<T: DeserializeOwned>(json: &str) -> serde_json::Result<T> {
                    serde_json::from_str(json)
                }
                match collection {
                    $($name => Some(read::<$ty>(json).map(Self::$variant)),)*
                    _ => None,
                }
            }

            pub fn to_json(&self) -> String {
                // Plain structs with string keys: serialising cannot fail.
                match self {
                    $(Self::$variant(v) => serde_json::to_string(v).unwrap_or_default()),*
                }
            }
        }
    };
}

bodies!(
    Xp(Xp) = "xp",
    Score(Score) = "score",
    Run(Run) = "run",
    Song(SongStats) = "song",
    Hands(Hands) = "hands",
    StreakDay(StreakDay) = "streak_day",
    Streak(Streak) = "streak",
    Stat(Stat) = "stat",
    Achievement(Achievement) = "achievement",
    Challenge(Challenge) = "challenge",
    WeakTag(WeakTag) = "weak_tag",
    Lesson(Lesson) = "lesson",
    Course(Course) = "course",
    Prefs(Prefs) = "prefs",
);

impl Body {
    /// Records that are only ever added (and, for runs, retired), never changed.
    pub fn is_event(collection: &str) -> bool {
        matches!(collection, "xp" | "score" | "run")
    }

    /// The merge of two bodies of one collection. Preferences are merged three ways elsewhere.
    pub fn merge(a: &Self, b: &Self) -> Self {
        use Body::*;
        match (a, b) {
            (Xp(a), Xp(b)) => Xp(pick(a, b)),
            (Score(a), Score(b)) => Score(pick(a, b)),
            (Run(a), Run(b)) => Run(pick(a, b)),
            (Prefs(a), Prefs(b)) => Prefs(pick(a, b)),
            (Song(a), Song(b)) => Song(Merge::merge(a, b)),
            (Hands(a), Hands(b)) => Hands(Merge::merge(a, b)),
            (StreakDay(a), StreakDay(b)) => StreakDay(Merge::merge(a, b)),
            (Streak(a), Streak(b)) => Streak(Merge::merge(a, b)),
            (Stat(a), Stat(b)) => Stat(Merge::merge(a, b)),
            (Achievement(a), Achievement(b)) => Achievement(Merge::merge(a, b)),
            (Challenge(a), Challenge(b)) => Challenge(Merge::merge(a, b)),
            (WeakTag(a), WeakTag(b)) => WeakTag(Merge::merge(a, b)),
            (Lesson(a), Lesson(b)) => Lesson(Merge::merge(a, b)),
            (Course(a), Course(b)) => Course(Merge::merge(a, b)),
            // One collection is one variant.
            _ => a.clone(),
        }
    }
}
