//! Song details: what the page shows and the player's plan, as pure data.
//!
//! [`SongDetailsData::build`] turns a database entry, the loaded song, the resume record and
//! the bar map into the texts of the hero. [`PlanState`] is what the player chose in "How
//! you'll play" and turns into a `SessionConfig` plus an optional loop.

use std::path::PathBuf;

use crate::coach::bars::BarMap;
use crate::common::{HandSelection, PlayMode, SessionConfig};
use crate::progress::store::ResumeRecord;
use crate::scene::courses::HandFocus;
use crate::scene::leaderboard_panel::PanelRow;
use crate::scene::library::data::{card_data, difficulty_tone, format_length, relative_date};
use crate::song::{Song, SongConfig};
use crate::song_library::SongEntry;
use crate::song_library::models::HighScoreEntry;
use crate::song_library::models::difficulty_label;
use crate::ui::kit::display::ChipTone;
use crate::ui::layout::Rect;
use midi_file::{Hand, HandMap, MidiFile, TrackRole};
use std::sync::Arc;

/// The slowest and fastest speed the slider offers, in percent.
pub const SPEED_MIN: f32 = 50.0;
pub const SPEED_MAX: f32 = 150.0;
pub const SPEED_STEP: f32 = 5.0;

/// What the player chose under "How you'll play".
#[derive(Clone, Debug, PartialEq)]
pub struct PlanState {
    pub mode: PlayMode,
    pub hands: HandSelection,
    /// 1.0 is full speed. In Play mode it is always 1.0.
    pub speed: f32,
    /// The section to loop, as first and last bar (1-based, inclusive).
    pub loop_bars: Option<(u32, u32)>,
}

impl PlanState {
    /// The plan a song starts with: the mode's own defaults, both hands, no loop.
    pub fn new(mode: PlayMode) -> Self {
        let defaults = SessionConfig::for_mode(mode);
        Self {
            mode,
            hands: HandSelection::Both,
            speed: defaults.speed,
            loop_bars: None,
        }
    }

    /// Start with the hand last chosen, on a song that has both.
    pub fn keeping_hands(mut self, hands: HandSelection, has_both_hands: bool) -> Self {
        if has_both_hands {
            self.hands = hands;
        }
        self
    }

    /// Choose a mode. Play runs at full speed; leaving it brings back the speed the new mode
    /// starts at. A chosen loop stays for when the player switches back.
    pub fn set_mode(&mut self, mode: PlayMode) {
        if mode == self.mode {
            return;
        }
        if mode == PlayMode::Play {
            self.speed = 1.0;
        } else if self.mode == PlayMode::Play {
            self.speed = SessionConfig::for_mode(mode).speed;
        }
        self.mode = mode;
    }

    /// Speed in percent, as the slider shows it.
    pub fn speed_percent(&self) -> f32 {
        (self.speed * 100.0).round()
    }

    pub fn set_speed_percent(&mut self, percent: f32) {
        self.speed = (percent.clamp(SPEED_MIN, SPEED_MAX) / 100.0).clamp(0.5, 1.5);
    }

    /// Whether the speed is fixed (Play mode).
    pub fn speed_locked(&self) -> bool {
        self.mode == PlayMode::Play
    }

    /// The session to play: the mode's defaults, then the plan's hands and speed. The player's
    /// other settings (difficulty, fingering, gain) come from `base`.
    pub fn session(&self, base: &SessionConfig) -> SessionConfig {
        let mut session = SessionConfig::for_mode(self.mode);
        session.difficulty = base.difficulty;
        session.fingering_enabled = base.fingering_enabled;
        session.midi_gain = base.midi_gain;
        session.hand_selection = self.hands;
        session.speed = if self.speed_locked() { 1.0 } else { self.speed };
        session
    }

    /// Loop these bars (clamped to a song of `total` bars) and switch to Practice, where loops
    /// apply.
    pub fn set_loop(&mut self, bars: (u32, u32), total: u32) {
        let total = total.max(1);
        let a = bars.0.min(bars.1).clamp(1, total);
        let b = bars.0.max(bars.1).clamp(a, total);
        self.loop_bars = Some((a, b));
        self.set_mode(PlayMode::Practice);
    }

    /// Shift+Arrow on the strip: move the end of the section by `delta` bars. With no section
    /// yet, it starts from bar 1.
    pub fn extend_selection(&mut self, delta: i32, total: u32) {
        let total = total.max(1);
        let (a, b) = self.loop_bars.unwrap_or((1, 1));
        let a = a.clamp(1, total);
        let b = (b as i64 + delta as i64).clamp(a as i64, total as i64) as u32;
        self.loop_bars = Some((a, b));
    }

    /// The loop in seconds, `None` in Play mode or without a chosen section.
    pub fn loop_secs(&self, bars: &BarMap) -> Option<(f32, f32)> {
        if self.mode == PlayMode::Play {
            return None;
        }
        let (a, b) = self.loop_bars?;
        let (first, last) = (a.min(b).max(1), a.max(b).max(1));
        Some(bars.bar_range_secs(first, last))
    }

    /// The line under Start: "Learn · both hands · 75% · bars 9–16".
    pub fn summary(&self) -> String {
        let hands = match self.hands {
            HandSelection::Both => "both hands",
            HandSelection::Left => "left hand",
            HandSelection::Right => "right hand",
        };
        let mut parts = vec![self.mode.label().to_string(), hands.to_string()];
        if !self.speed_locked() {
            parts.push(format!("{}%", self.speed_percent() as u32));
        }
        parts.push(
            match self.loop_bars.filter(|_| self.mode != PlayMode::Play) {
                Some((a, b)) if a.min(b) != a.max(b) => {
                    format!("bars {}\u{2013}{}", a.min(b), a.max(b))
                }
                Some((a, _)) => format!("bar {a}"),
                None => "whole song".to_string(),
            },
        );
        parts.join(" \u{b7} ")
    }
}

/// The most columns the section strip draws; longer songs put several bars in one column.
pub const MAX_COLUMNS: u32 = 120;

/// The notes in each bar (bar 1 first), scaled so the busiest bar is 1.0. At least one bar,
/// so an empty song still has a strip to draw.
pub fn bar_density(file: &MidiFile, bars: &BarMap) -> Vec<f32> {
    let mut counts: Vec<u32> = vec![0];
    for track in file.tracks.iter() {
        for note in track.notes.iter() {
            let bar = bars.bar_at(note.start.as_secs_f32()).max(1) as usize;
            if counts.len() < bar {
                counts.resize(bar, 0);
            }
            counts[bar - 1] += 1;
        }
    }
    let max = counts.iter().copied().max().unwrap_or(0).max(1) as f32;
    counts.into_iter().map(|n| n as f32 / max).collect()
}

/// How many bars share a column, and how many columns the strip draws.
pub fn bucketing(total: u32) -> (u32, u32) {
    let per = total.div_ceil(MAX_COLUMNS).max(1);
    (per, total.div_ceil(per).max(1))
}

/// One height per column: the busiest bar among the `per` bars it covers.
pub fn bucket_density(density: &[f32], per: u32) -> Vec<f32> {
    density
        .chunks(per.max(1) as usize)
        .map(|c| c.iter().copied().fold(0.0, f32::max))
        .collect()
}

/// The bars between where a drag started and where the pointer is: ordered, clamped to
/// `1..=total` and at least one bar.
pub fn drag_select(start_bar: u32, current_bar: u32, total: u32) -> (u32, u32) {
    let total = total.max(1);
    let a = start_bar.clamp(1, total);
    let b = current_bar.clamp(1, total);
    (a.min(b), a.max(b))
}

/// The first bar of the column under pointer `x` on a strip `total` bars wide (columns as
/// [`bucketing`] makes them, so what is picked is what is drawn).
pub fn bar_at_x(x: f32, strip: Rect, total: u32) -> u32 {
    let total = total.max(1);
    if strip.w <= 0.0 {
        return 1;
    }
    let (per, cols) = bucketing(total);
    let f = ((x - strip.x) / strip.w).clamp(0.0, 1.0);
    let col = ((f * cols as f32).floor() as u32).min(cols - 1);
    (col * per + 1).min(total)
}

/// The first and last column a selection of bars `sel` (1-based, inclusive) touches, using
/// the same bucketing as the bars: column `i` holds bars `i * per + 1` to `(i + 1) * per`.
pub fn selection_columns(sel: (u32, u32), total: u32) -> (u32, u32) {
    let total = total.max(1);
    let (per, cols) = bucketing(total);
    let col = |bar: u32| ((bar.clamp(1, total) - 1) / per).min(cols - 1);
    (col(sel.0.min(sel.1)), col(sel.0.max(sel.1)))
}

/// The section widened to whole columns: from the first bar of its first column to the last
/// bar of its last column. What the loop plays, the label names and the outline wraps.
pub fn snap_to_columns(sel: (u32, u32), total: u32) -> (u32, u32) {
    let total = total.max(1);
    let (per, _) = bucketing(total);
    let (first, last) = selection_columns(sel, total);
    (first * per + 1, ((last + 1) * per).min(total))
}

/// "0:22" for 22 seconds.
fn clock(secs: f32) -> String {
    let s = secs.max(0.0).round() as u32;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The label over the strip: "Bars 9\u{2013}16 \u{b7} 0:22\u{2013}0:44", or "Whole song".
pub fn section_label(selection: Option<(u32, u32)>, bars: &BarMap) -> String {
    let Some((a, b)) = selection else {
        return "Whole song".to_string();
    };
    let (first, last) = (a.min(b).max(1), a.max(b).max(1));
    let (from, to) = bars.bar_range_secs(first, last);
    let which = if first == last {
        format!("Bar {first}")
    } else {
        format!("Bars {first}\u{2013}{last}")
    };
    format!("{which} \u{b7} {}\u{2013}{}", clock(from), clock(to))
}

// ---------------------------------------------------------------- tracks

/// One row of the Tracks card.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TrackRow {
    /// Index into the song's tracks (`MidiTrack::track_id`).
    pub track_id: usize,
    /// The MIDI track name, else "Track N" (N counts the note tracks from 1).
    pub name: String,
    pub instrument: String,
    /// Whether the waterfall draws this track.
    pub visible: bool,
    /// A drum-only track: never played by the player, so it can always be hidden.
    pub drums: bool,
    /// When its first note starts, in seconds.
    pub starts_at: f32,
    /// Where it has notes, as stretches of the song from 0.0 to 1.0.
    pub spans: Vec<(f32, f32)>,
}

impl TrackRow {
    /// "Acoustic Grand Piano \u{b7} starts at 0:01"
    pub fn subtitle(&self) -> String {
        format!(
            "{} \u{b7} starts at {}",
            self.instrument,
            clock(self.starts_at)
        )
    }
}

/// The columns a track's strip is cut into.
const STRIP_COLUMNS: usize = 120;

/// The stretches of a song `length` seconds long where `notes` sound, as fractions of it.
fn note_spans(notes: &[midi_file::MidiNote], length: f32) -> Vec<(f32, f32)> {
    let length = length.max(1e-3);
    let mut used = [false; STRIP_COLUMNS];
    let column = |secs: f32| (secs / length * STRIP_COLUMNS as f32) as usize;
    for note in notes {
        let first = column(note.start.as_secs_f32()).min(STRIP_COLUMNS - 1);
        let last = column(note.end.as_secs_f32()).clamp(first, STRIP_COLUMNS - 1);
        used[first..=last].fill(true);
    }
    let mut spans = Vec::new();
    let mut from = None;
    for (i, on) in used.iter().copied().chain([false]).enumerate() {
        match (on, from) {
            (true, None) => from = Some(i),
            (false, Some(a)) => {
                let width = STRIP_COLUMNS as f32;
                spans.push((a as f32 / width, i as f32 / width));
                from = None;
            }
            _ => {}
        }
    }
    spans
}

/// The song's note tracks for the Tracks card, and who plays them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TracksData {
    pub rows: Vec<TrackRow>,
    pub hands: Arc<HandMap>,
    /// The roles detection gives, to say when the player's differ.
    pub detected: Vec<TrackRole>,
}

impl TracksData {
    pub fn new(song: &Song) -> Self {
        let (file, config) = (&song.file, &song.config);
        let length = file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .map(|n| n.end.as_secs_f32())
            .fold(0.0, f32::max);
        let rows = file
            .tracks
            .iter()
            .filter(|t| !t.notes.is_empty())
            .enumerate()
            .map(|(n, t)| TrackRow {
                track_id: t.track_id,
                name: t.name.clone().unwrap_or_else(|| format!("Track {}", n + 1)),
                instrument: midi_file::track_instrument(t).to_string(),
                visible: config
                    .tracks
                    .iter()
                    .find(|c| c.track_id == t.track_id)
                    .is_none_or(|c| c.visible),
                drums: t.has_drums && !t.has_other_than_drums,
                starts_at: t
                    .notes
                    .iter()
                    .map(|n| n.start.as_secs_f32())
                    .reduce(f32::min)
                    .unwrap_or(0.0),
                spans: note_spans(&t.notes, length),
            })
            .collect();
        Self {
            rows,
            hands: song.hands.clone(),
            detected: HandMap::detect(file).roles().to_vec(),
        }
    }

    /// Whether the player changed a track's hand.
    pub fn changed(&self) -> bool {
        self.hands.roles() != self.detected
    }

    /// Whether `track_id` is the only track left with a hand: it cannot be given to the game,
    /// which would leave nothing to play.
    pub fn only_hand_track(&self, track_id: usize) -> bool {
        self.hands.role(track_id) != TrackRole::Auto
            && self
                .hands
                .roles()
                .iter()
                .filter(|r| **r != TrackRole::Auto)
                .count()
                == 1
    }

    /// Hands only make sense with both hands in the song; else the control is hidden.
    pub fn show_hands(&self) -> bool {
        self.hands.has_both_hands()
    }

    /// "You play" (true) or "Plays for you" (false) for a track, given the chosen hands.
    pub fn you_play(&self, track_id: usize, hands: HandSelection) -> bool {
        if self.rows.iter().any(|r| r.track_id == track_id && r.drums) {
            return false;
        }
        let focus = HandFocus::for_selection(hands, &self.hands);
        plays_track(focus.as_ref(), track_id)
    }
}

/// Does the player play some of this (non-drum) track under `focus`?
fn plays_track(focus: Option<&HandFocus>, track_id: usize) -> bool {
    let Some(focus) = focus else {
        return true;
    };
    match focus.hands.role(track_id) {
        TrackRole::Right => focus.plays(Hand::Right),
        TrackRole::Left => focus.plays(Hand::Left),
        // Both hands' notes are in there, so some are the player's whatever the choice.
        TrackRole::Both => true,
        TrackRole::Auto => false,
    }
}

impl TracksData {
    /// Only "Plays for you" tracks can be hidden: show every "You play" track again. Call it
    /// whenever the hands change, and before the toggles are copied to the song.
    pub fn show_tracks_you_play(&mut self, hands: HandSelection) {
        let focus = HandFocus::for_selection(hands, &self.hands);
        for row in &mut self.rows {
            if !row.drums && plays_track(focus.as_ref(), row.track_id) {
                row.visible = true;
            }
        }
    }
}

/// Copy the Tracks card's visibility toggles into the song's config, the one the play scene reads.
pub fn sync_visibility(config: &mut SongConfig, tracks: &TracksData) {
    for row in &tracks.rows {
        if let Some(t) = config
            .tracks
            .iter_mut()
            .find(|t| t.track_id == row.track_id)
        {
            t.visible = row.visible;
        }
    }
}

// ---------------------------------------------------------------- leaderboard

/// What the Leaderboard card shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BoardMode {
    /// A community server and an account: the ranking.
    Ranked,
    /// A community server but no account: a prompt to sign in.
    SignedOut,
    /// No server in this build: the player's own best runs.
    Local,
}

pub fn board_mode(server: bool, signed_in: bool) -> BoardMode {
    match (server, signed_in) {
        (false, _) => BoardMode::Local,
        (true, false) => BoardMode::SignedOut,
        (true, true) => BoardMode::Ranked,
    }
}

impl BoardMode {
    /// The card's title.
    pub fn title(self) -> &'static str {
        match self {
            BoardMode::Local => "Your best runs",
            _ => "Leaderboard",
        }
    }
}

/// One of the player's own runs, for the local board.
#[derive(Clone, Debug, PartialEq)]
pub struct LocalRun {
    /// "91%".
    pub percent: String,
    pub stars: u8,
    /// "Dec 18".
    pub date: String,
}

/// How many local runs the card lists.
pub const LOCAL_RUNS: usize = 3;

/// The best runs first (by accuracy), at most [`LOCAL_RUNS`].
pub fn local_runs(scores: &[HighScoreEntry]) -> Vec<LocalRun> {
    let mut sorted: Vec<&HighScoreEntry> = scores.iter().collect();
    sorted.sort_by(|a, b| b.accuracy.total_cmp(&a.accuracy));
    sorted
        .into_iter()
        .take(LOCAL_RUNS)
        .map(|s| LocalRun {
            percent: format!("{}%", s.accuracy.round().clamp(0.0, 100.0) as u32),
            stars: s.stars.min(5) as u8,
            date: s
                .played_at
                .with_timezone(&chrono::Local)
                .format("%b %-d")
                .to_string(),
        })
        .collect()
}

/// "Your best: 91% on Dec 18" (`runs` best first), `None` without runs.
pub fn best_line(runs: &[LocalRun]) -> Option<String> {
    runs.first()
        .map(|r| format!("Your best: {} on {}", r.percent, r.date))
}

/// "1,204" for 1204.
pub fn thousands(n: u32) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (i, ch) in digits.chars().enumerate() {
        if i > 0 && (digits.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// "1,204 players \u{b7} Play mode only".
pub fn players_line(n: u32) -> String {
    format!(
        "{} {} \u{b7} Play mode only",
        thousands(n),
        if n == 1 { "player" } else { "players" }
    )
}

/// The rows of a ranking cut to a `room` px tall list, an entry being `row_h` tall, a
/// separator `sep_h`, with `gap` between lines. The top of the list goes on, but the player's
/// own row (and the separator before it) is kept.
pub fn fit_rows(rows: &[PanelRow], room: f32, row_h: f32, sep_h: f32, gap: f32) -> Vec<PanelRow> {
    let height = |r: &PanelRow| {
        if *r == PanelRow::Separator {
            sep_h
        } else {
            row_h
        }
    };
    let total: f32 =
        rows.iter().map(height).sum::<f32>() + gap * rows.len().saturating_sub(1) as f32;
    if total <= room {
        return rows.to_vec();
    }
    let n = rows.len();
    let own_tail = n >= 2
        && rows[n - 2] == PanelRow::Separator
        && matches!(rows[n - 1], PanelRow::Entry { me: true, .. });
    let (head, tail) = if own_tail {
        rows.split_at(n - 2)
    } else {
        (rows, &rows[..0])
    };
    let mut used: f32 =
        tail.iter().map(height).sum::<f32>() + gap * tail.len().saturating_sub(1) as f32;
    let mut out = Vec::new();
    for r in head {
        let next = used
            + height(r)
            + if out.is_empty() && tail.is_empty() {
                0.0
            } else {
                gap
            };
        if next > room {
            break;
        }
        used = next;
        out.push(r.clone());
    }
    // No top row fits beside the own row: show the own row alone, without its separator.
    if own_tail && out.is_empty() {
        return if row_h <= room {
            tail[1..].to_vec()
        } else {
            Vec::new()
        };
    }
    out.extend_from_slice(tail);
    out
}

/// An action in the overflow menu beside Start.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overflow {
    Share,
    EditRecording,
    /// In a browser, a song the player added: asks first.
    Remove,
}

impl Overflow {
    pub fn label(self) -> &'static str {
        match self {
            Overflow::Share => "Share to Community",
            Overflow::EditRecording => "Edit recording",
            Overflow::Remove => "Remove from this browser",
        }
    }
}

/// The menu's items. Sharing needs a community server and a song that did not come from the
/// community; editing is for the player's own recordings.
pub fn overflow_items(community: bool, community_file: bool, own_recording: bool) -> Vec<Overflow> {
    let mut items = Vec::new();
    if community && !community_file {
        items.push(Overflow::Share);
    }
    if own_recording {
        items.push(Overflow::EditRecording);
    }
    items
}

/// The best-score line of the hero.
#[derive(Clone, Debug, PartialEq)]
pub struct ScoreLine {
    /// "88%".
    pub percent: String,
    pub stars: u8,
    /// "best \u{b7} last played 2 days ago".
    pub note: String,
}

/// Where a resumed song would pick up.
#[derive(Clone, Debug, PartialEq)]
pub struct ResumeInfo {
    pub bar: u32,
    pub position_secs: f32,
}

/// The texts and numbers of the hero.
#[derive(Clone, Debug, PartialEq)]
pub struct SongDetailsData {
    /// The composer, or the folder the file is in.
    pub overline: Option<String>,
    pub title: String,
    /// "Medium \u{b7} 5/10".
    pub difficulty: String,
    pub difficulty_tone: ChipTone,
    /// "2:54".
    pub length: String,
    /// "2 tracks".
    pub tracks: String,
    /// "Played 12 times", hidden for a song never played.
    pub played: Option<String>,
    /// `None` for a song with no score yet.
    pub score: Option<ScoreLine>,
    /// Present only when the resume record is for this song.
    pub resume: Option<ResumeInfo>,
    /// Bars in the song, for the section strip.
    pub total_bars: u32,
    pub cover_path: Option<PathBuf>,
}

/// "last played yesterday" / "last played 3 days ago" / "last played Dec 3, 2026".
fn last_played_phrase(rel: &str) -> String {
    match rel {
        "Today" | "Yesterday" | "Last week" | "Last month" => {
            format!("last played {}", rel.to_lowercase())
        }
        r => format!("last played {r}"),
    }
}

impl SongDetailsData {
    /// The page's data as of today.
    pub fn build(
        entry: &SongEntry,
        song: &Song,
        resume: Option<&ResumeRecord>,
        bars: &BarMap,
    ) -> Self {
        Self::build_on(entry, song, resume, bars, chrono::Local::now().date_naive())
    }

    /// [`build`](Self::build) with `today` given, so the dates in the texts are testable.
    pub fn build_on(
        entry: &SongEntry,
        song: &Song,
        resume: Option<&ResumeRecord>,
        bars: &BarMap,
        today: chrono::NaiveDate,
    ) -> Self {
        let card = card_data(entry);
        let band = difficulty_label(entry.difficulty);
        let difficulty = if (1..=10).contains(&entry.difficulty) {
            format!("{band} \u{b7} {}/10", entry.difficulty)
        } else {
            band.to_string()
        };
        let tracks = if entry.track_count == 1 {
            "1 track".to_string()
        } else {
            format!("{} tracks", entry.track_count)
        };
        let score = entry.best_score.filter(|s| *s > 0.0).map(|s| {
            let last = entry
                .last_played_at
                .map(|t| relative_date(t.with_timezone(&chrono::Local).date_naive(), today));
            let note = match last {
                Some(rel) => format!("best \u{b7} {}", last_played_phrase(&rel)),
                None => "best".to_string(),
            };
            ScoreLine {
                percent: format!("{}%", s.round().min(100.0) as u32),
                stars: entry.best_stars.min(5),
                note,
            }
        });
        let path = song.path.as_deref().unwrap_or(&entry.file_path);
        let resume = resume
            .filter(|r| r.song_path == path || r.song_path == entry.file_path)
            .filter(|r| r.position_secs > 0.0)
            .map(|r| ResumeInfo {
                bar: bars.bar_at(r.position_secs),
                position_secs: r.position_secs,
            });
        Self {
            overline: card.subtitle,
            title: entry.name.clone(),
            difficulty,
            difficulty_tone: difficulty_tone(entry.difficulty),
            length: format_length(entry.duration_secs),
            tracks,
            played: match entry.play_count {
                0 => None,
                1 => Some("Played 1 time".to_string()),
                n => Some(format!("Played {n} times")),
            },
            score,
            resume,
            total_bars: bars.bar_at(entry.duration_secs as f32),
            cover_path: entry.cover_path.clone(),
        }
    }
}

/// A one-track, four-bar MIDI file in 4/4 at 120 bpm (two seconds a bar).
#[cfg(test)]
pub(crate) fn test_midi_bytes() -> Vec<u8> {
    midi_bytes(None)
}

/// The same sixteen quarter notes, optionally with a time signature (`n`/`2^d` as `(n, d)`
/// where `d` is the power of two the MIDI event stores).
#[cfg(test)]
pub(crate) fn midi_bytes(sig: Option<(u8, u8)>) -> Vec<u8> {
    let mut track: Vec<u8> = vec![0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20];
    if let Some((n, d)) = sig {
        track.extend([0, 0xFF, 0x58, 4, n, d, 24, 8]);
    }
    for i in 0..16u8 {
        track.extend([0, 0x90, 60 + i % 5, 80]);
        // 480 ticks: a variable-length quantity of two bytes.
        track.extend([0x83, 0x60, 0x80, 60 + i % 5, 0]);
    }
    track.extend([0, 0xFF, 0x2F, 0]);
    let mut bytes = b"MThd".to_vec();
    bytes.extend([0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0]);
    bytes.extend(b"MTrk");
    bytes.extend((track.len() as u32).to_be_bytes());
    bytes.extend(track);
    bytes
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn song() -> Song {
        let file = midi_file::MidiFile::from_bytes("Fur Elise", &test_midi_bytes()).unwrap();
        let mut song = Song::new(file);
        song.path = Some("/music/Fur Elise.mid".into());
        song
    }

    /// The hands of a song with a right and a left track.
    pub fn two_hand_map() -> Arc<HandMap> {
        rows_of(&[(None, &[72]), (None, &[40])]).hands
    }

    /// A right hand, a left hand and violins.
    pub fn violin_file() -> MidiFile {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 3, 0x01, 0xE0]);
        for (channel, program, pitch) in [(0u8, 0u8, 72u8), (1, 0, 40), (2, 40, 67)] {
            let mut t = vec![0, 0xC0 | channel, program];
            t.extend([0, 0x90 | channel, pitch, 80, 0x60, 0x80 | channel, pitch, 0]);
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        MidiFile::from_bytes("Violins", &bytes).unwrap()
    }

    pub fn entry() -> SongEntry {
        SongEntry {
            id: 7,
            file_path: "/music/Beethoven/Fur Elise.mid".into(),
            name: "F\u{fc}r Elise".into(),
            difficulty: 5,
            duration_secs: 174,
            track_count: 2,
            play_count: 12,
            last_score: Some(80.0),
            best_score: Some(88.0),
            last_played_at: Some(chrono::Utc::now() - chrono::Duration::days(2)),
            created_at: chrono::Utc::now(),
            genre: None,
            labels: Vec::new(),
            composer: Some("Ludwig van Beethoven".into()),
            cover_path: None,
            best_stars: 4,
        }
    }

    fn bars() -> BarMap {
        BarMap::from_file(&song().file)
    }

    fn record(path: &str, pos: f32) -> ResumeRecord {
        ResumeRecord {
            song_path: path.into(),
            position_secs: pos,
            duration_secs: 8.0,
            hand: None,
            mode: None,
            bar: None,
        }
    }

    fn density_of(sig: Option<(u8, u8)>) -> Vec<f32> {
        let file = midi_file::MidiFile::from_bytes("t", &midi_bytes(sig)).unwrap();
        bar_density(&file, &BarMap::from_file(&file))
    }

    #[test]
    fn density_defaults_to_four_four() {
        assert_eq!(density_of(None), vec![1.0; 4]);
    }

    #[test]
    fn density_follows_a_three_four_signature() {
        // Sixteen quarters in 3/4: five full bars and a bar with one note.
        let d = density_of(Some((3, 2)));
        assert_eq!(d.len(), 6);
        assert!(d[..5].iter().all(|v| *v == 1.0));
        assert!((d[5] - 1.0 / 3.0).abs() < 1e-6);
    }

    #[test]
    fn an_empty_song_has_one_empty_bar() {
        let mut track: Vec<u8> = vec![0, 0xFF, 0x2F, 0];
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 0, 0, 1, 0x01, 0xE0]);
        bytes.extend(b"MTrk");
        bytes.extend((track.len() as u32).to_be_bytes());
        bytes.append(&mut track);
        let file = midi_file::MidiFile::from_bytes("t", &bytes).unwrap();
        assert_eq!(bar_density(&file, &BarMap::from_file(&file)), vec![0.0]);
    }

    #[test]
    fn drag_select_orders_and_clamps() {
        assert_eq!(drag_select(9, 4, 48), (4, 9));
        assert_eq!(drag_select(4, 9, 48), (4, 9));
        assert_eq!(drag_select(0, 99, 48), (1, 48));
        assert_eq!(drag_select(7, 7, 48), (7, 7), "at least one bar");
        assert_eq!(drag_select(5, 9, 0), (1, 1));
    }

    #[test]
    fn bar_at_x_at_the_edges() {
        let strip = Rect::new(100.0, 0.0, 480.0, 50.0);
        assert_eq!(bar_at_x(100.0, strip, 48), 1);
        assert_eq!(bar_at_x(-50.0, strip, 48), 1);
        assert_eq!(bar_at_x(579.9, strip, 48), 48);
        assert_eq!(bar_at_x(580.0, strip, 48), 48);
        assert_eq!(bar_at_x(900.0, strip, 48), 48);
        assert_eq!(bar_at_x(110.0, strip, 48), 2);
        assert_eq!(bar_at_x(100.0, Rect::new(0.0, 0.0, 0.0, 0.0), 48), 1);
    }

    #[test]
    fn long_songs_bucket_bars_into_at_most_120_columns() {
        assert_eq!(bucketing(48), (1, 48));
        assert_eq!(bucketing(120), (1, 120));
        assert_eq!(bucketing(121), (2, 61));
        assert_eq!(bucketing(300), (3, 100));
        let density: Vec<f32> = (0..300).map(|i| if i == 4 { 1.0 } else { 0.1 }).collect();
        let cols = bucket_density(&density, 3);
        assert_eq!(cols.len(), 100);
        assert_eq!(cols[1], 1.0, "the busiest bar of bars 4 to 6 shows");
        assert_eq!(cols[0], 0.1);
    }

    #[test]
    fn selection_columns_use_the_bars_bucketing() {
        // 121 bars at two a column: 61 columns, the last holding bar 121 alone.
        assert_eq!(bucketing(121), (2, 61));
        assert_eq!(selection_columns((1, 2), 121), (0, 0));
        assert_eq!(selection_columns((3, 4), 121), (1, 1));
        assert_eq!(selection_columns((120, 121), 121), (59, 60));
        assert_eq!(selection_columns((121, 121), 121), (60, 60));
        assert_eq!(selection_columns((1, 121), 121), (0, 60));
        assert_eq!(selection_columns((9, 4), 121), (1, 4), "either order");
        // Even division and short songs: a column is a bar.
        assert_eq!(selection_columns((9, 16), 48), (8, 15));
        assert_eq!(selection_columns((5, 5), 1), (0, 0));
        // Every bar sits in the column the bars drawing puts it in.
        for total in [1, 7, 120, 121, 239, 300] {
            let (per, cols) = bucketing(total);
            for bar in 1..=total {
                let (c, _) = selection_columns((bar, bar), total);
                assert!(
                    c < cols && c * per < bar && bar <= (c + 1) * per,
                    "bar {bar} of {total} in column {c}"
                );
            }
        }
    }

    #[test]
    fn a_selection_covers_whole_columns_and_the_loop_agrees() {
        // 121 bars at two a column.
        assert_eq!(snap_to_columns((4, 5), 121), (3, 6));
        assert_eq!(snap_to_columns((3, 6), 121), (3, 6));
        assert_eq!(snap_to_columns((1, 1), 121), (1, 2));
        assert_eq!(
            snap_to_columns((121, 121), 121),
            (121, 121),
            "the last column holds one bar"
        );
        assert_eq!(snap_to_columns((120, 121), 121), (119, 121));
        assert_eq!(
            snap_to_columns((9, 16), 48),
            (9, 16),
            "one bar a column: unchanged"
        );
        // The loop, the label and the outline all read the snapped bars.
        let bars = BarMap::from_file(&song().file);
        let snapped = snap_to_columns((4, 5), 121);
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.loop_bars = Some(snapped);
        assert_eq!(plan.loop_secs(&bars), Some(bars.bar_range_secs(3, 6)));
        assert!(section_label(plan.loop_bars, &bars).starts_with("Bars 3\u{2013}6"));
        assert_eq!(selection_columns(snapped, 121), (1, 2));
    }

    #[test]
    fn the_pointer_picks_the_column_it_is_over() {
        let strip = Rect::new(0.0, 0.0, 610.0, 50.0);
        // 61 columns of 10 px: x = 605 is the last column, which starts at bar 121.
        assert_eq!(bar_at_x(605.0, strip, 121), 121);
        assert_eq!(
            bar_at_x(15.0, strip, 121),
            3,
            "the second column starts at bar 3"
        );
        assert_eq!(bar_at_x(0.0, strip, 121), 1);
    }

    fn rows_of(names: &[(Option<&str>, &[u8])]) -> TracksData {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, names.len() as u8, 0x01, 0xE0]);
        for (name, pitches) in names {
            let mut t: Vec<u8> = Vec::new();
            if let Some(n) = name {
                t.extend([0, 0xFF, 0x03, n.len() as u8]);
                t.extend(n.as_bytes());
            }
            for p in pitches.iter() {
                t.extend([0, 0x90, *p, 80, 0x60, 0x80, *p, 0]);
            }
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        let song = Song::new(MidiFile::from_bytes("t", &bytes).unwrap());
        TracksData::new(&song)
    }

    #[test]
    fn track_rows_name_the_note_tracks_and_skip_empty_ones() {
        let t = rows_of(&[(None, &[]), (Some("Melody"), &[72, 74]), (None, &[40, 43])]);
        assert_eq!(t.rows.len(), 2, "the empty conductor track has no row");
        assert_eq!(t.rows[0].name, "Melody");
        assert_eq!(t.rows[1].name, "Track 2", "the second note track");
        assert_eq!(t.rows[0].instrument, "Acoustic Grand Piano");
        assert!(t.rows.iter().all(|r| r.visible));
        assert_eq!((t.rows[0].track_id, t.rows[1].track_id), (1, 2));
    }

    #[test]
    fn the_visibility_toggles_reach_the_song_config() {
        let mut song = song();
        let mut t = TracksData::new(&song);
        assert!(song.config.tracks[0].visible);
        t.rows[0].visible = false;
        sync_visibility(&mut song.config, &t);
        assert!(!song.config.tracks[0].visible);
        t.rows[0].visible = true;
        sync_visibility(&mut song.config, &t);
        assert!(song.config.tracks[0].visible);
    }

    #[test]
    fn a_row_says_when_its_track_starts_and_where_it_plays() {
        let note = |start: u64, end: u64| midi_file::MidiNote {
            start: std::time::Duration::from_secs(start),
            end: std::time::Duration::from_secs(end),
            duration: std::time::Duration::from_secs(end - start),
            note: 60,
            velocity: 80,
            channel: 0,
            track_id: 0,
            track_color_id: 0,
        };
        assert_eq!(
            note_spans(&[note(0, 30), note(60, 120)], 120.0),
            vec![(0.0, 31.0 / 120.0), (0.5, 1.0)]
        );
        assert!(note_spans(&[], 120.0).is_empty());
        let row = TrackRow {
            instrument: "Violin".into(),
            starts_at: 62.0,
            ..Default::default()
        };
        assert_eq!(row.subtitle(), "Violin \u{b7} starts at 1:02");
    }

    #[test]
    fn hands_are_hidden_without_two_note_tracks() {
        assert!(!rows_of(&[(None, &[60])]).show_hands());
        assert!(!rows_of(&[(None, &[]), (None, &[60, 62])]).show_hands());
        assert!(rows_of(&[(None, &[72]), (None, &[40])]).show_hands());
    }

    #[test]
    fn the_chip_follows_the_hands() {
        let t = rows_of(&[(None, &[72, 74]), (None, &[40, 43]), (None, &[60])]);
        // Track 0 is the right hand (higher mean pitch); the third piano voice joins it.
        let (rh, lh) = (0, 1);
        assert_eq!(t.hands.role(rh), TrackRole::Right);
        assert_eq!(t.hands.role(lh), TrackRole::Left);
        assert!(t.you_play(rh, HandSelection::Both) && t.you_play(lh, HandSelection::Both));
        assert!(t.you_play(rh, HandSelection::Right));
        assert!(!t.you_play(lh, HandSelection::Right));
        assert!(t.you_play(lh, HandSelection::Left));
        assert!(!t.you_play(rh, HandSelection::Left));
        assert!(t.you_play(2, HandSelection::Right));
        assert!(!t.you_play(2, HandSelection::Left));
        // Without both hands a chosen hand changes nothing.
        let one = rows_of(&[(None, &[60])]);
        assert!(one.you_play(0, HandSelection::Left));
    }

    #[test]
    fn an_accompaniment_plays_for_you_and_may_be_hidden() {
        // The piano pair, then violins on their own channel.
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 3, 0x01, 0xE0]);
        for (channel, program, pitch) in [(0u8, 0u8, 72u8), (1, 0, 40), (2, 40, 67)] {
            let mut t = vec![0, 0xC0 | channel, program];
            t.extend([0, 0x90 | channel, pitch, 80, 0x60, 0x80 | channel, pitch, 0]);
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        let song = Song::new(MidiFile::from_bytes("t", &bytes).unwrap());
        let mut t = TracksData::new(&song);
        assert!(t.show_hands());
        for hands in [
            HandSelection::Both,
            HandSelection::Right,
            HandSelection::Left,
        ] {
            assert!(!t.you_play(2, hands), "the violins play for you");
        }
        t.rows[2].visible = false;
        t.show_tracks_you_play(HandSelection::Both);
        assert!(!t.rows[2].visible);
    }

    #[test]
    fn only_tracks_that_play_for_you_stay_hidden() {
        let mut t = rows_of(&[(None, &[72, 74]), (None, &[40, 43])]);
        let (rh, lh) = (0, 1);
        let set = |t: &mut TracksData, id: usize, v: bool| {
            t.rows
                .iter_mut()
                .find(|r| r.track_id == id)
                .unwrap()
                .visible = v
        };
        let vis =
            |t: &TracksData, id: usize| t.rows.iter().find(|r| r.track_id == id).unwrap().visible;
        // Right hand only: the left track plays for you and may stay hidden, the right may not.
        set(&mut t, lh, false);
        set(&mut t, rh, false);
        t.show_tracks_you_play(HandSelection::Right);
        assert!(vis(&t, rh), "a You play track is shown again");
        assert!(!vis(&t, lh), "a Plays for you track stays hidden");
        // Hands change to Left: the left track is now yours, so it comes back.
        t.show_tracks_you_play(HandSelection::Left);
        assert!(vis(&t, lh));
        // Both hands: nothing can be hidden.
        set(&mut t, rh, false);
        t.show_tracks_you_play(HandSelection::Both);
        assert!(t.rows.iter().all(|r| r.visible));
    }

    #[test]
    fn board_mode_selection() {
        assert_eq!(board_mode(false, false), BoardMode::Local);
        assert_eq!(board_mode(false, true), BoardMode::Local);
        assert_eq!(board_mode(true, false), BoardMode::SignedOut);
        assert_eq!(board_mode(true, true), BoardMode::Ranked);
        assert_eq!(BoardMode::Local.title(), "Your best runs");
        assert_eq!(BoardMode::Ranked.title(), "Leaderboard");
    }

    fn score(accuracy: f64, stars: u32, days_ago: i64) -> HighScoreEntry {
        HighScoreEntry {
            id: 1,
            song_id: 7,
            score: 1000,
            accuracy,
            streak: 10,
            stars,
            perfect_count: 0,
            good_count: 0,
            okay_count: 0,
            miss_count: 0,
            played_at: chrono::Utc::now() - chrono::Duration::days(days_ago),
        }
    }

    #[test]
    fn local_runs_are_the_best_three() {
        let runs = local_runs(&[
            score(70.0, 2, 5),
            score(91.4, 4, 3),
            score(85.0, 3, 2),
            score(60.0, 1, 1),
        ]);
        let pct: Vec<&str> = runs.iter().map(|r| r.percent.as_str()).collect();
        assert_eq!(pct, ["91%", "85%", "70%"]);
        assert_eq!(runs[0].stars, 4);
        assert!(best_line(&runs).unwrap().starts_with("Your best: 91% on "));
        assert!(local_runs(&[]).is_empty());
        assert_eq!(best_line(&[]), None);
    }

    #[test]
    fn a_cut_ranking_keeps_the_players_own_row() {
        use community_proto::api::BoardEntry;
        let entry = |rank: u32, me: bool| PanelRow::Entry {
            entry: BoardEntry {
                rank,
                nickname: format!("p{rank}"),
                score: 1,
                accuracy: 0.9,
                stars: 3,
                played_at: 0,
            },
            me,
        };
        let mut rows: Vec<PanelRow> = (1..=10).map(|r| entry(r, false)).collect();
        rows.push(PanelRow::Separator);
        rows.push(entry(25, true));
        // Entries 48 tall, separators 16, 8 between: all twelve lines need 10*48+16+48+11*8.
        let all = 10.0 * 48.0 + 16.0 + 48.0 + 11.0 * 8.0;
        assert_eq!(fit_rows(&rows, all, 48.0, 16.0, 8.0).len(), 12);
        // Room for three entries, the separator and the own row: 3*48 + 16 + 48 + 4*8.
        let cut = fit_rows(&rows, 3.0 * 48.0 + 16.0 + 48.0 + 4.0 * 8.0, 48.0, 16.0, 8.0);
        assert_eq!(cut.len(), 5);
        assert_eq!(cut[3], PanelRow::Separator);
        assert_eq!(cut[4], entry(25, true));
        assert_eq!(cut[2], entry(3, false));
        // Room only for the own row: just that.
        assert_eq!(
            fit_rows(&rows, 50.0, 48.0, 16.0, 8.0),
            vec![entry(25, true)]
        );
        assert_eq!(
            fit_rows(&rows, 100.0, 48.0, 16.0, 8.0),
            vec![entry(25, true)]
        );
        // Without an own row at the end the list is cut plainly.
        let top: Vec<PanelRow> = (1..=10).map(|r| entry(r, r == 3)).collect();
        assert_eq!(
            fit_rows(&top, 4.0 * 48.0 + 3.0 * 8.0, 48.0, 16.0, 8.0),
            top[..4].to_vec()
        );
        assert!(fit_rows(&rows, 0.0, 48.0, 16.0, 8.0).is_empty());
        // The mockup's list (three entries and the own row, no separator) fits as it is.
        let short = vec![
            entry(1, false),
            entry(2, false),
            entry(3, false),
            entry(14, true),
        ];
        assert_eq!(
            fit_rows(&short, 4.0 * 48.0 + 3.0 * 8.0, 48.0, 16.0, 8.0),
            short
        );
    }

    #[test]
    fn avatar_initials_and_counts() {
        assert_eq!(thousands(1204), "1,204");
        assert_eq!(thousands(40), "40");
        assert_eq!(thousands(1_000_000), "1,000,000");
        assert_eq!(players_line(1204), "1,204 players \u{b7} Play mode only");
        assert_eq!(players_line(1), "1 player \u{b7} Play mode only");
    }

    #[test]
    fn the_label_names_the_bars_and_times() {
        let bars = bars();
        assert_eq!(section_label(None, &bars), "Whole song");
        // Two seconds a bar: bars 2-3 are 0:02 to 0:06.
        assert_eq!(
            section_label(Some((2, 3)), &bars),
            "Bars 2\u{2013}3 \u{b7} 0:02\u{2013}0:06"
        );
        assert_eq!(
            section_label(Some((3, 2)), &bars),
            "Bars 2\u{2013}3 \u{b7} 0:02\u{2013}0:06"
        );
        assert_eq!(
            section_label(Some((1, 1)), &bars),
            "Bar 1 \u{b7} 0:00\u{2013}0:02"
        );
    }

    #[test]
    fn set_loop_clamps_to_the_song_and_switches_to_practice() {
        let mut plan = PlanState::new(PlayMode::Play);
        plan.set_loop((12, 16), 40);
        assert_eq!(
            (plan.loop_bars, plan.mode),
            (Some((12, 16)), PlayMode::Practice)
        );
        plan.set_loop((38, 99), 40);
        assert_eq!(plan.loop_bars, Some((38, 40)));
        plan.set_loop((0, 0), 40);
        assert_eq!(plan.loop_bars, Some((1, 1)));
        plan.set_loop((9, 3), 40);
        assert_eq!(
            plan.loop_bars,
            Some((3, 9)),
            "a reversed range is put in order"
        );
        plan.set_loop((50, 60), 40);
        assert_eq!(plan.loop_bars, Some((40, 40)));
    }

    #[test]
    fn shift_arrows_extend_from_the_first_bar() {
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.extend_selection(-1, 10);
        assert_eq!(plan.loop_bars, Some((1, 1)));
        plan.extend_selection(1, 10);
        plan.extend_selection(1, 10);
        assert_eq!(plan.loop_bars, Some((1, 3)));
        plan.extend_selection(-5, 10);
        assert_eq!(plan.loop_bars, Some((1, 1)));
        plan.loop_bars = Some((4, 9));
        plan.extend_selection(5, 10);
        assert_eq!(plan.loop_bars, Some((4, 10)));
    }

    #[test]
    fn the_hand_last_chosen_is_kept_on_a_song_with_both() {
        let plan = |both| {
            PlanState::new(PlayMode::Practice)
                .keeping_hands(HandSelection::Left, both)
                .hands
        };
        assert_eq!(plan(true), HandSelection::Left);
        assert_eq!(plan(false), HandSelection::Both);
    }

    #[test]
    fn session_for_each_mode() {
        let base = SessionConfig::default();
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.hands = HandSelection::Left;
        let s = plan.session(&base);
        assert_eq!(s.mode, PlayMode::Learn);
        assert_eq!(s.hand_selection, HandSelection::Left);
        assert_eq!(s.speed, 0.75);
        plan.set_speed_percent(60.0);
        assert_eq!(plan.session(&base).speed, 0.6);
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.session(&base).mode, PlayMode::Practice);
        assert_eq!(plan.session(&base).speed, 0.6);
        plan.set_mode(PlayMode::Play);
        let s = plan.session(&base);
        assert_eq!((s.mode, s.speed), (PlayMode::Play, 1.0));
        assert_eq!(
            s.hand_selection,
            HandSelection::Left,
            "Play keeps the chosen hand"
        );
        assert!(plan.speed_locked());
    }

    #[test]
    fn leaving_play_restores_the_new_modes_speed() {
        let mut plan = PlanState::new(PlayMode::Practice);
        plan.set_mode(PlayMode::Play);
        plan.set_mode(PlayMode::Learn);
        assert_eq!(plan.speed, 0.75);
        plan.set_mode(PlayMode::Play);
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.speed, 1.0);
    }

    #[test]
    fn speed_is_clamped_to_the_slider_range() {
        let mut plan = PlanState::new(PlayMode::Practice);
        plan.set_speed_percent(10.0);
        assert_eq!(plan.speed, 0.5);
        plan.set_speed_percent(400.0);
        assert_eq!(plan.speed, 1.5);
    }

    #[test]
    fn loop_secs_follow_the_bars_and_vanish_in_play() {
        let bars = bars();
        let mut plan = PlanState::new(PlayMode::Learn);
        plan.loop_bars = Some((2, 3));
        // 120 bpm in 4/4: two seconds a bar.
        let (a, b) = plan.loop_secs(&bars).unwrap();
        assert!((a - 2.0).abs() < 0.01 && (b - 6.0).abs() < 0.01, "{a} {b}");
        // Picked right to left, the same section.
        plan.loop_bars = Some((3, 2));
        assert_eq!(plan.loop_secs(&bars), Some((a, b)));
        plan.set_mode(PlayMode::Play);
        assert_eq!(plan.loop_secs(&bars), None);
        // The loop is kept for when the player switches back.
        plan.set_mode(PlayMode::Practice);
        assert_eq!(plan.loop_secs(&bars), Some((a, b)));
    }

    #[test]
    fn summary_captions() {
        let mut plan = PlanState::new(PlayMode::Learn);
        assert_eq!(
            plan.summary(),
            "Learn \u{b7} both hands \u{b7} 75% \u{b7} whole song"
        );
        plan.loop_bars = Some((9, 16));
        assert_eq!(
            plan.summary(),
            "Learn \u{b7} both hands \u{b7} 75% \u{b7} bars 9\u{2013}16"
        );
        plan.loop_bars = Some((4, 4));
        assert!(plan.summary().ends_with("bar 4"));
        plan.loop_bars = Some((9, 16));
        plan.hands = HandSelection::Right;
        plan.set_mode(PlayMode::Play);
        assert_eq!(plan.summary(), "Play \u{b7} right hand \u{b7} whole song");
        plan.set_mode(PlayMode::Practice);
        plan.hands = HandSelection::Left;
        assert_eq!(
            plan.summary(),
            "Practice \u{b7} left hand \u{b7} 100% \u{b7} bars 9\u{2013}16"
        );
    }

    #[test]
    fn hero_texts() {
        let e = entry();
        let today = chrono::Local::now().date_naive();
        let d = SongDetailsData::build_on(&e, &song(), None, &bars(), today);
        assert_eq!(d.overline.as_deref(), Some("Ludwig van Beethoven"));
        assert_eq!(d.title, "F\u{fc}r Elise");
        assert_eq!(d.difficulty, "Medium \u{b7} 5/10");
        assert_eq!(d.length, "2:54");
        assert_eq!(d.tracks, "2 tracks");
        assert_eq!(d.played.as_deref(), Some("Played 12 times"));
        let score = d.score.unwrap();
        assert_eq!(score.percent, "88%");
        assert_eq!(score.stars, 4);
        assert_eq!(score.note, "best \u{b7} last played 2 days ago");
        assert!(d.resume.is_none());
    }

    #[test]
    fn a_new_song_has_no_score_and_no_played_chip() {
        let mut e = entry();
        e.play_count = 0;
        e.best_score = None;
        e.last_played_at = None;
        e.composer = None;
        e.track_count = 1;
        let d = SongDetailsData::build_on(
            &e,
            &song(),
            None,
            &bars(),
            chrono::Local::now().date_naive(),
        );
        assert!(d.played.is_none() && d.score.is_none());
        assert_eq!(d.tracks, "1 track");
        // No composer: the folder the file is in.
        assert_eq!(d.overline.as_deref(), Some("Beethoven"));
        e.play_count = 1;
        let d = SongDetailsData::build_on(
            &e,
            &song(),
            None,
            &bars(),
            chrono::Local::now().date_naive(),
        );
        assert_eq!(d.played.as_deref(), Some("Played 1 time"));
    }

    #[test]
    fn resume_shows_only_for_the_same_song() {
        let e = entry();
        let today = chrono::Local::now().date_naive();
        let mine = record("/music/Fur Elise.mid", 5.0);
        let d = SongDetailsData::build_on(&e, &song(), Some(&mine), &bars(), today);
        assert_eq!(
            d.resume,
            Some(ResumeInfo {
                bar: 3,
                position_secs: 5.0
            })
        );
        let other = record("/music/Canon.mid", 5.0);
        assert!(
            SongDetailsData::build_on(&e, &song(), Some(&other), &bars(), today)
                .resume
                .is_none()
        );
        let at_start = record("/music/Fur Elise.mid", 0.0);
        assert!(
            SongDetailsData::build_on(&e, &song(), Some(&at_start), &bars(), today)
                .resume
                .is_none()
        );
    }

    #[test]
    fn overflow_item_visibility() {
        use Overflow::{EditRecording, Share};
        assert_eq!(overflow_items(true, false, false), vec![Share]);
        assert_eq!(
            overflow_items(true, false, true),
            vec![Share, EditRecording]
        );
        // A downloaded community song is not offered for sharing again.
        assert!(overflow_items(true, true, false).is_empty());
        // No community server: no sharing.
        assert_eq!(overflow_items(false, false, true), vec![EditRecording]);
        assert!(overflow_items(false, false, false).is_empty());
    }

    #[test]
    fn last_played_phrases() {
        assert_eq!(last_played_phrase("Yesterday"), "last played yesterday");
        assert_eq!(last_played_phrase("3 days ago"), "last played 3 days ago");
        assert_eq!(last_played_phrase("Dec 3, 2026"), "last played Dec 3, 2026");
    }
}
