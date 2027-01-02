//! Pure view state for the Create scene: the recordings list, the take counter, the editor
//! overline and status line, and the Transcribe state card. The drawing is in the views.

use platform::time::{Instant, SystemTime};
use std::path::PathBuf;

use chrono::{DateTime, Local, NaiveDate};

use super::record::{Input, Take};
use super::transcribe::TranscribePanel;
use crate::create::store::RecordingEntry;
use crate::create::transcribe::{REFUNDED, TranscribeState, cost_minutes};

/// "m:ss".
pub fn mmss(secs: u32) -> String {
    format!("{}:{:02}", secs / 60, secs % 60)
}

/// "today", "yesterday", "3 days ago", "last week", "2 weeks ago", "last month", "3 months ago".
/// A date in the future reads as today.
pub fn edited_label(modified: NaiveDate, today: NaiveDate) -> String {
    let days = (today - modified).num_days();
    match days {
        ..=0 => "today".to_string(),
        1 => "yesterday".to_string(),
        2..=6 => format!("{days} days ago"),
        7..=13 => "last week".to_string(),
        14..=29 => format!("{} weeks ago", days / 7),
        30..=59 => "last month".to_string(),
        _ => format!("{} months ago", days / 30),
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct RecordingRowView {
    pub path: PathBuf,
    pub title: String,
    /// The artist, or "No artist".
    pub subtitle: String,
    /// "No artist" is drawn muted.
    pub muted_subtitle: bool,
    pub length: String,
    /// "{bpm} BPM · {metre}"; `None` without a sidecar.
    pub tempo: Option<String>,
    /// "Edited {relative}".
    pub edited: String,
}

pub fn recording_rows(entries: &[RecordingEntry], today: NaiveDate) -> Vec<RecordingRowView> {
    entries
        .iter()
        .map(|e| {
            let modified = DateTime::<Local>::from(platform::time::to_std(e.modified)).date_naive();
            RecordingRowView {
                path: e.path.clone(),
                title: e.title.clone(),
                subtitle: e.artist.clone().unwrap_or_else(|| "No artist".to_string()),
                muted_subtitle: e.artist.is_none(),
                length: mmss(e.secs),
                tempo: e
                    .bpm
                    .zip(e.metre)
                    .map(|(bpm, m)| format!("{bpm} BPM · {}", m.label())),
                edited: format!("Edited {}", edited_label(modified, today)),
            }
        })
        .collect()
}

/// The date a file's modified time falls on, in the player's time zone.
pub fn local_date(t: SystemTime) -> NaiveDate {
    DateTime::<Local>::from(platform::time::to_std(t)).date_naive()
}

#[derive(Debug, Clone, PartialEq)]
pub enum TakeView {
    /// `beat` of `of` clicks, counting down; `chip` reads "Keyboard · 100 BPM · 4/4".
    CountIn { beat: u32, of: u32, chip: String },
    /// `chip` reads "Recording · keyboard"; `mic` is the meter fill for a microphone take.
    Recording {
        bar: u32,
        beat: u32,
        clock: String,
        mic: Option<f32>,
        chip: String,
    },
}

fn input_name(input: Input) -> &'static str {
    match input {
        Input::Keyboard => "keyboard",
        Input::Microphone => "microphone",
    }
}

impl TakeView {
    pub fn of(take: &Take, now: Instant, mic_level: Option<f32>) -> Self {
        let name = input_name(take.input());
        if let Some((beat, of)) = take.count_in_click(now) {
            let mut head = name.to_string();
            head[..1].make_ascii_uppercase();
            let chip = format!(
                "{head} · {} BPM · {}",
                take.bpm().round() as i32,
                take.metre().label()
            );
            return Self::CountIn { beat, of, chip };
        }
        let (bar, beat) = take.bar_beat_at(now).unwrap_or((1, 1));
        Self::Recording {
            bar,
            beat,
            clock: take.clock_at(now),
            mic: mic_level.filter(|_| take.input() == Input::Microphone),
            chip: format!("Recording · {name}"),
        }
    }
}

/// "Create · draft saved {n} s ago"; "Create · not saved yet" before the first draft write;
/// "Create" for a take opened from a saved file and not edited since.
pub fn editor_overline(last_draft_secs: Option<u64>, opened_clean: bool) -> String {
    match last_draft_secs {
        Some(n) => format!("Create · draft saved {n} s ago"),
        None if opened_clean => "Create".to_string(),
        None => "Create · not saved yet".to_string(),
    }
}

/// "Notes {n} · Start bar {x} · End bar {y}", or "… · End: last note" without an end marker.
pub fn status_line(notes: usize, start_bar: u32, end_bar: Option<u32>) -> String {
    let end = match end_bar {
        Some(y) => format!("End bar {y}"),
        None => "End: last note".to_string(),
    };
    format!("Notes {notes} · Start bar {start_bar} · {end}")
}

/// One card for each Transcribe state.
#[derive(Debug, Clone, PartialEq)]
pub enum TxCard {
    /// Choose Record or Import; `mic` is whether the microphone can record.
    Idle {
        mic: bool,
    },
    Recording {
        clock: String,
        level: f32,
    },
    /// A step without controls: "Preparing audio…", "Reading the file…", "Uploading…" or
    /// "Checking your transcription…".
    Busy {
        headline: String,
    },
    Waiting {
        ahead: u32,
    },
    Running {
        pct: u8,
    },
    /// Audio is ready; `balance` is in minutes, once the server has answered.
    Ready {
        file: String,
        length: String,
        cost: u32,
        balance: Option<u32>,
    },
    /// The nickname dialog was declined: "An account is needed to transcribe".
    NeedAccount,
    /// Ready, but the known balance is below the cost.
    NotEnough {
        cost: u32,
        have: u32,
    },
    /// `message` has the refund sentence removed; `refunded` says it was there.
    Failed {
        message: String,
        refunded: bool,
    },
}

pub fn tx_card(state: &TranscribeState, panel: &TranscribePanel) -> TxCard {
    if panel.needs_account() {
        return TxCard::NeedAccount;
    }
    match state {
        TranscribeState::Idle | TranscribeState::Done => TxCard::Idle {
            mic: panel.mic_ready(),
        },
        TranscribeState::Recording => TxCard::Recording {
            clock: mmss(panel.recorded_secs() as u32),
            level: panel.mic_level(),
        },
        TranscribeState::Preparing => TxCard::Busy {
            headline: if panel.importing() {
                "Reading the file…"
            } else {
                "Preparing audio…"
            }
            .to_string(),
        },
        TranscribeState::Ready { secs, .. } => {
            let cost = cost_minutes(*secs);
            match panel.balance_minutes() {
                Some(have) if have < cost => TxCard::NotEnough { cost, have },
                balance => TxCard::Ready {
                    file: panel.audio_name(),
                    length: mmss(*secs as u32),
                    cost,
                    balance,
                },
            }
        }
        TranscribeState::Uploading => TxCard::Busy {
            headline: "Uploading…".to_string(),
        },
        TranscribeState::Queued(0) => TxCard::Busy {
            headline: "Checking your transcription…".to_string(),
        },
        TranscribeState::Queued(n) => TxCard::Waiting { ahead: *n },
        TranscribeState::Running(p) => TxCard::Running { pct: *p },
        TranscribeState::Failed(text) => {
            let suffix = format!(". {REFUNDED}");
            match text.strip_suffix(&suffix) {
                Some(message) => TxCard::Failed {
                    message: message.to_string(),
                    refunded: true,
                },
                None => TxCard::Failed {
                    message: text.clone(),
                    refunded: false,
                },
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use community_proto::credits::Credits;
    use devices::mic::AudioTap;

    use super::*;
    use crate::create::take::Metre;
    use crate::scene::create::record::RecordSettings;

    fn day(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    #[test]
    fn edited_label_boundaries() {
        let today = day(2026, 12, 22);
        let at = |days: i64| edited_label(today - chrono::Duration::days(days), today);
        assert_eq!(
            edited_label(day(2026, 12, 23), today),
            "today",
            "a future date is today"
        );
        for (days, want) in [
            (0, "today"),
            (1, "yesterday"),
            (2, "2 days ago"),
            (6, "6 days ago"),
            (7, "last week"),
            (13, "last week"),
            (14, "2 weeks ago"),
            (20, "2 weeks ago"),
            (21, "3 weeks ago"),
            (29, "4 weeks ago"),
            (30, "last month"),
            (59, "last month"),
            (60, "2 months ago"),
            (365, "12 months ago"),
        ] {
            assert_eq!(at(days), want, "{days} days");
        }
    }

    fn entry(
        title: &str,
        artist: Option<&str>,
        secs: u32,
        tempo: Option<(u16, Metre)>,
    ) -> RecordingEntry {
        RecordingEntry {
            path: PathBuf::from(format!("{title}.mid")),
            title: title.to_string(),
            artist: artist.map(str::to_string),
            secs,
            bpm: tempo.map(|t| t.0),
            metre: tempo.map(|t| t.1),
            modified: SystemTime::now(),
        }
    }

    #[test]
    fn rows_read_artist_length_tempo_and_edited() {
        let today = local_date(SystemTime::now());
        let rows = recording_rows(
            &[
                entry(
                    "Ode to Joy",
                    Some("Beethoven"),
                    125,
                    Some((96, Metre::SixEight)),
                ),
                entry("Sketch", None, 9, None),
            ],
            today,
        );
        assert_eq!(rows[0].subtitle, "Beethoven");
        assert!(!rows[0].muted_subtitle);
        assert_eq!(rows[0].length, "2:05");
        assert_eq!(rows[0].tempo.as_deref(), Some("96 BPM · 6/8"));
        assert_eq!(rows[0].edited, "Edited today");
        assert_eq!(rows[1].subtitle, "No artist");
        assert!(rows[1].muted_subtitle);
        assert_eq!(rows[1].length, "0:09");
        assert_eq!(rows[1].tempo, None, "no sidecar, no tempo");
    }

    fn settings(count_in: bool, input: Input) -> RecordSettings {
        RecordSettings {
            input,
            bpm: 100.0,
            metre: Metre::FourFour,
            metronome: true,
            count_in,
        }
    }

    #[test]
    fn take_view_counts_in_and_records() {
        let t0 = Instant::now();
        let take = Take::begin(&settings(true, Input::Keyboard), t0);
        // 4 clicks of 0.6 s: 0.9 s in, 1.5 s are left, which is the third click.
        let view = TakeView::of(&take, t0 + Duration::from_millis(900), None);
        assert_eq!(
            view,
            TakeView::CountIn {
                beat: 3,
                of: 4,
                chip: "Keyboard · 100 BPM · 4/4".to_string()
            }
        );
        // The take starts 2.4 s in; 10.8 s later is beat 18 from the start: bar 5, beat 3.
        let view = TakeView::of(&take, t0 + Duration::from_millis(2400 + 10_800), Some(0.5));
        assert_eq!(
            view,
            TakeView::Recording {
                bar: 5,
                beat: 3,
                clock: "0:10".to_string(),
                mic: None,
                chip: "Recording · keyboard".to_string(),
            }
        );
        let mic = Take::begin(&settings(false, Input::Microphone), t0);
        match TakeView::of(&mic, t0 + Duration::from_secs(1), Some(0.5)) {
            TakeView::Recording {
                bar: 1,
                beat: 2,
                mic: Some(m),
                chip,
                ..
            } => {
                assert_eq!(m, 0.5);
                assert_eq!(chip, "Recording · microphone");
            }
            other => panic!("unexpected {other:?}"),
        }
    }

    #[test]
    fn overline_has_three_cases() {
        assert_eq!(
            editor_overline(Some(12), false),
            "Create · draft saved 12 s ago"
        );
        assert_eq!(editor_overline(None, false), "Create · not saved yet");
        assert_eq!(editor_overline(None, true), "Create");
    }

    #[test]
    fn status_line_with_and_without_an_end_marker() {
        assert_eq!(
            status_line(42, 1, Some(9)),
            "Notes 42 · Start bar 1 · End bar 9"
        );
        assert_eq!(
            status_line(42, 3, None),
            "Notes 42 · Start bar 3 · End: last note"
        );
    }

    fn panel() -> TranscribePanel {
        TranscribePanel::with_tap(AudioTap::new(), None)
    }

    fn credits(balance_secs: i64) -> Credits {
        Credits {
            balance_secs,
            packs: Vec::new(),
            transcription_available: true,
        }
    }

    fn ready(secs: f32) -> TranscribeState {
        TranscribeState::Ready {
            secs,
            wav: Vec::new(),
        }
    }

    #[test]
    fn every_transcribe_state_has_a_card() {
        let mut p = panel();
        p.set_for_test(None, false, true);
        let card = |s: &TranscribeState, p: &TranscribePanel| tx_card(s, p);
        assert_eq!(card(&TranscribeState::Idle, &p), TxCard::Idle { mic: true });
        assert_eq!(card(&TranscribeState::Done, &p), TxCard::Idle { mic: true });
        assert_eq!(
            card(&TranscribeState::Recording, &p),
            TxCard::Recording {
                clock: "0:00".to_string(),
                level: 0.0
            }
        );
        for (s, text) in [
            (TranscribeState::Preparing, "Preparing audio…"),
            (TranscribeState::Uploading, "Uploading…"),
            (TranscribeState::Queued(0), "Checking your transcription…"),
        ] {
            assert_eq!(
                card(&s, &p),
                TxCard::Busy {
                    headline: text.to_string()
                }
            );
        }
        assert_eq!(
            card(&TranscribeState::Queued(2), &p),
            TxCard::Waiting { ahead: 2 }
        );
        assert_eq!(
            card(&TranscribeState::Running(64), &p),
            TxCard::Running { pct: 64 }
        );
    }

    #[test]
    fn a_ready_card_knows_the_cost_and_the_balance() {
        let mut p = panel();
        // 192 s is 4 minutes. The balance is unknown until the server answers.
        assert_eq!(
            tx_card(&ready(192.0), &p),
            TxCard::Ready {
                file: "Recording".to_string(),
                length: "3:12".to_string(),
                cost: 4,
                balance: None
            }
        );
        p.set_for_test(Some(credits(42 * 60)), false, true);
        assert_eq!(
            tx_card(&ready(192.0), &p),
            TxCard::Ready {
                file: "Recording".to_string(),
                length: "3:12".to_string(),
                cost: 4,
                balance: Some(42)
            }
        );
        p.set_for_test(Some(credits(2 * 60 + 30)), false, true);
        assert_eq!(
            tx_card(&ready(192.0), &p),
            TxCard::NotEnough { cost: 4, have: 2 }
        );
        p.set_for_test(Some(credits(4 * 60)), false, true);
        assert!(matches!(
            tx_card(&ready(192.0), &p),
            TxCard::Ready {
                balance: Some(4),
                ..
            }
        ));
    }

    #[test]
    fn failures_split_off_the_refund() {
        let p = panel();
        let failed = |t: &str| tx_card(&TranscribeState::Failed(t.to_string()), &p);
        assert_eq!(
            failed(&format!("No notes were found in the audio. {REFUNDED}")),
            TxCard::Failed {
                message: "No notes were found in the audio".to_string(),
                refunded: true
            }
        );
        assert_eq!(
            failed("The server no longer has this transcription"),
            TxCard::Failed {
                message: "The server no longer has this transcription".to_string(),
                refunded: false
            }
        );
    }

    #[test]
    fn a_declined_nickname_needs_an_account() {
        let mut p = panel();
        p.set_for_test(None, true, true);
        assert_eq!(tx_card(&TranscribeState::Idle, &p), TxCard::NeedAccount);
    }
}
