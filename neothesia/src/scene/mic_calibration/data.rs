//! Mic calibration's pure state: which step to show, what the buttons are, and what Escape does.

use crate::NeothesiaEvent;
use crate::mic_calibration::{Calibration, CalibrationResult, Phase, is_calibration_onset};
use crate::ui::kit::button::ButtonKind;
use crate::ui::kit::icon::Icon;
use devices::mic::MicStatus;
use midi_file::midly::MidiMessage;

/// The name the config stores for the output that plays nothing.
const NO_OUTPUT: &str = "No Output";

/// How long a click note sounds, in seconds.
pub const CLICK_LENGTH_SECS: f64 = 0.15;

/// The names of the four steps of the strip.
pub const STEP_NAMES: [&str; 4] = ["Get ready", "Quiet", "Timing", "Result"];

/// What the screen shows.
#[derive(Clone, Debug, PartialEq)]
pub enum CalStep {
    /// Step 1. `audible` is false when the sound output plays nothing.
    GetReady {
        audible: bool,
    },
    /// The microphone is opening.
    Starting,
    Unavailable(String),
    /// Step 2: `elapsed` seconds of the silence so far.
    Quiet {
        elapsed: f64,
    },
    /// Step 3: `fired` clicks have sounded.
    Timing {
        fired: usize,
    },
    /// Step 4.
    Result(CalibrationResult),
}

/// The step for the microphone's state and the running calibration, if any. `elapsed` is the
/// time since Start, in seconds.
pub fn cal_step(
    status: &MicStatus,
    calibration: Option<&Calibration>,
    elapsed: f64,
    audible: bool,
) -> CalStep {
    if let MicStatus::Unavailable(reason) = status {
        return CalStep::Unavailable(reason.clone());
    }
    match (calibration.map(Calibration::phase), status) {
        (None, MicStatus::Running) => CalStep::GetReady { audible },
        (None, _) => CalStep::Starting,
        (Some(Phase::Silence), _) => CalStep::Quiet { elapsed },
        (Some(Phase::Clicks { fired }), _) => CalStep::Timing { fired: *fired },
        (Some(Phase::Done(result)), _) => CalStep::Result(result.clone()),
    }
}

/// Whether the clicks can be heard on `output` (the configured output name; `None` is the default).
pub fn clicks_audible(output: Option<&str>) -> bool {
    output != Some(NO_OUTPUT)
}

/// The segment of the 4-step strip this step lights, or `None` before and outside the flow.
pub fn step_index(step: &CalStep) -> Option<usize> {
    match step {
        CalStep::GetReady { .. } => Some(0),
        CalStep::Quiet { .. } => Some(1),
        CalStep::Timing { .. } => Some(2),
        CalStep::Result(_) => Some(3),
        CalStep::Starting | CalStep::Unavailable(_) => None,
    }
}

/// What the player chose.
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Start,
    Retry,
    Accept {
        latency_ms: f32,
        noise_floor_db: f32,
    },
    /// Cancel, Escape, and "Back to Devices": back without saving.
    Cancel,
    OpenMidiSettings,
}

/// A button under the step's text.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionSpec {
    pub action: Action,
    pub label: &'static str,
    pub kind: ButtonKind,
    pub icon: Option<Icon>,
    pub enabled: bool,
}

fn spec(action: Action, label: &'static str, kind: ButtonKind, icon: Option<Icon>) -> ActionSpec {
    ActionSpec {
        action,
        label,
        kind,
        icon,
        enabled: true,
    }
}

/// The buttons of a step, left to right; the last one is the primary.
pub fn actions(step: &CalStep) -> Vec<ActionSpec> {
    use ButtonKind::{Primary, Secondary};
    match step {
        CalStep::GetReady { audible } => {
            let start = ActionSpec {
                enabled: *audible,
                ..spec(Action::Start, "Start", Primary, Some(Icon::Play))
            };
            if *audible {
                vec![start]
            } else {
                vec![
                    spec(
                        Action::OpenMidiSettings,
                        "Open MIDI settings",
                        Secondary,
                        None,
                    ),
                    start,
                ]
            }
        }
        CalStep::Result(CalibrationResult::Ok {
            latency_ms,
            noise_floor_db,
        }) => vec![
            spec(Action::Retry, "Retry", Secondary, Some(Icon::Retry)),
            spec(
                Action::Accept {
                    latency_ms: *latency_ms,
                    noise_floor_db: *noise_floor_db,
                },
                "Accept",
                Primary,
                Some(Icon::Check),
            ),
        ],
        CalStep::Result(_) => vec![spec(Action::Retry, "Retry", Primary, Some(Icon::Retry))],
        CalStep::Unavailable(_) => vec![spec(
            Action::Cancel,
            "Back to Devices",
            Primary,
            Some(Icon::Back),
        )],
        CalStep::Starting | CalStep::Quiet { .. } | CalStep::Timing { .. } => Vec::new(),
    }
}

/// The scene's state: the measurement in progress and what is waiting to run.
#[derive(Default)]
pub struct State {
    /// `None` until Start.
    pub calibration: Option<Calibration>,
    /// When Start (or Retry) was pressed, in `now_secs()`.
    pub started_at: f64,
    pub onsets: Vec<f64>,
    pub click_off_at: Option<f64>,
    pub pending: Option<Action>,
}

/// The click notes to send after a [`State::tick`].
#[derive(Debug, Default, PartialEq)]
pub struct ClickEvents {
    pub on: bool,
    pub off: bool,
}

impl State {
    /// Begin a measurement at `now`: Quiet, then the clicks.
    pub fn start(&mut self, now: f64) {
        self.calibration = Some(Calibration::new(now));
        self.started_at = now;
        self.onsets.clear();
    }

    /// Advance the run at `now`. The measurement stops when the microphone is gone, with the
    /// sounding click released and no later click played.
    pub fn tick(&mut self, now: f64, level_db: f32, mic_unavailable: bool) -> ClickEvents {
        let mut events = ClickEvents::default();
        if mic_unavailable {
            self.calibration = None;
            self.onsets.clear();
            events.off = self.click_off_at.take().is_some();
            return events;
        }
        if let Some(cal) = &mut self.calibration {
            let onsets = std::mem::take(&mut self.onsets);
            if cal.update(now, level_db, &onsets) {
                events.on = true;
                self.click_off_at = Some(now + CLICK_LENGTH_SECS);
            }
        }
        if let Some(t) = self.click_off_at
            && now >= t
        {
            self.click_off_at = None;
            events.off = true;
        }
        events
    }

    /// A note arrived at `now`. Only a C4 from the microphone is an onset: the same note from
    /// a MIDI key or the computer keyboard has no delay to measure.
    pub fn on_note(&mut self, message: &MidiMessage, from_mic: bool, now: f64) {
        if from_mic && is_calibration_onset(message) {
            self.onsets.push(now);
        }
    }
}

/// Escape and Cancel: back, saving nothing. A queued Accept is dropped.
pub fn on_escape(state: &mut State) -> Option<NeothesiaEvent> {
    state.pending = None;
    Some(NeothesiaEvent::Back)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::NeothesiaEvent;
    use crate::mic_calibration::{Calibration, CalibrationResult, SILENCE_SECS};
    use devices::mic::MicStatus;

    fn running() -> MicStatus {
        MicStatus::Running
    }

    #[test]
    fn an_opening_microphone_shows_starting_until_it_runs() {
        assert_eq!(
            cal_step(&MicStatus::Off, None, 0.0, true),
            CalStep::Starting
        );
        assert_eq!(
            cal_step(&MicStatus::Starting, None, 0.0, true),
            CalStep::Starting
        );
        assert_eq!(
            cal_step(&running(), None, 0.0, true),
            CalStep::GetReady { audible: true }
        );
        assert_eq!(
            cal_step(&running(), None, 0.0, false),
            CalStep::GetReady { audible: false }
        );
    }

    #[test]
    fn an_unavailable_microphone_shows_its_reason() {
        let status = MicStatus::Unavailable("no input device".into());
        assert_eq!(
            cal_step(&status, None, 0.0, true),
            CalStep::Unavailable("no input device".into())
        );
    }

    #[test]
    fn a_running_calibration_follows_its_phase() {
        let mut cal = Calibration::new(0.0);
        assert_eq!(
            cal_step(&running(), Some(&cal), 1.2, true),
            CalStep::Quiet { elapsed: 1.2 }
        );
        // After the silence and the lead-in the first click fires.
        assert!(cal.update(SILENCE_SECS + 1.0, -60.0, &[]));
        assert_eq!(
            cal_step(&running(), Some(&cal), 3.0, true),
            CalStep::Timing { fired: 1 }
        );
        // The audible flag is only for Get ready.
        assert_eq!(
            cal_step(&running(), Some(&cal), 3.0, false),
            CalStep::Timing { fired: 1 }
        );
    }

    #[test]
    fn a_finished_calibration_is_its_result() {
        let mut cal = Calibration::new(0.0);
        for i in 0..200 {
            cal.update(i as f64 * 0.1, -60.0, &[]);
        }
        let step = cal_step(&running(), Some(&cal), 20.0, true);
        assert_eq!(step, CalStep::Result(CalibrationResult::NoNotes));
    }

    #[test]
    fn clicks_are_audible_unless_the_output_is_none() {
        assert!(!clicks_audible(Some("No Output")));
        assert!(clicks_audible(Some("Buildin Synth")));
        assert!(clicks_audible(Some("Digital Piano Out")));
        assert!(clicks_audible(None));
    }

    #[test]
    fn the_strip_has_four_steps_and_none_while_starting_or_unavailable() {
        let ok = CalibrationResult::Ok {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        };
        assert_eq!(step_index(&CalStep::GetReady { audible: true }), Some(0));
        assert_eq!(step_index(&CalStep::Quiet { elapsed: 0.0 }), Some(1));
        assert_eq!(step_index(&CalStep::Timing { fired: 3 }), Some(2));
        assert_eq!(step_index(&CalStep::Result(ok)), Some(3));
        assert_eq!(
            step_index(&CalStep::Result(CalibrationResult::TooInconsistent)),
            Some(3)
        );
        assert_eq!(step_index(&CalStep::Starting), None);
        assert_eq!(step_index(&CalStep::Unavailable("x".into())), None);
    }

    #[test]
    fn start_is_disabled_when_the_clicks_are_not_audible() {
        let start = |audible| {
            actions(&CalStep::GetReady { audible })
                .into_iter()
                .find(|a| a.action == Action::Start)
                .map(|a| a.enabled)
        };
        assert_eq!(start(true), Some(true));
        assert_eq!(start(false), Some(false));
        let open_midi = |audible| {
            actions(&CalStep::GetReady { audible })
                .iter()
                .any(|a| a.action == Action::OpenMidiSettings)
        };
        assert!(!open_midi(true) && open_midi(false));
    }

    #[test]
    fn a_result_offers_accept_only_when_calibrated() {
        let ok = CalibrationResult::Ok {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        };
        let accept = Action::Accept {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        };
        let good: Vec<_> = actions(&CalStep::Result(ok))
            .into_iter()
            .map(|a| a.action)
            .collect();
        assert_eq!(good, vec![Action::Retry, accept]);
        let bad: Vec<_> = actions(&CalStep::Result(CalibrationResult::NoNotes))
            .into_iter()
            .map(|a| a.action)
            .collect();
        assert_eq!(bad, vec![Action::Retry]);
        let gone: Vec<_> = actions(&CalStep::Unavailable("x".into()))
            .into_iter()
            .map(|a| a.action)
            .collect();
        assert_eq!(gone, vec![Action::Cancel]);
    }

    #[test]
    fn start_and_retry_begin_a_fresh_calibration_from_quiet() {
        let mut state = State::default();
        assert!(state.calibration.is_none());
        state.start(5.0);
        assert_eq!(
            state.calibration.as_ref().map(|c| c.phase().clone()),
            Some(crate::mic_calibration::Phase::Silence)
        );
        assert_eq!(state.started_at, 5.0);
        state.onsets.push(6.0);
        state.start(9.0);
        assert!(state.onsets.is_empty());
        assert_eq!(state.started_at, 9.0);
    }

    #[test]
    fn losing_the_microphone_stops_the_run_and_releases_the_click() {
        let mut state = State::default();
        state.start(0.0);
        // Long after the quiet part: the first click is due.
        let first = state.tick(1000.0, -60.0, false);
        assert_eq!(
            first,
            ClickEvents {
                on: true,
                off: false
            }
        );
        assert!(state.click_off_at.is_some());
        let gone = state.tick(1000.05, -60.0, true);
        assert_eq!(
            gone,
            ClickEvents {
                on: false,
                off: true
            }
        );
        assert!(state.calibration.is_none() && state.click_off_at.is_none());
        // No later click, also when the microphone comes back.
        assert_eq!(state.tick(1001.0, -60.0, true), ClickEvents::default());
        assert_eq!(state.tick(1002.0, -60.0, false), ClickEvents::default());
    }

    #[test]
    fn a_click_note_ends_after_its_length() {
        let mut state = State::default();
        state.start(0.0);
        assert!(state.tick(1000.0, -60.0, false).on);
        assert_eq!(
            state.tick(1000.0 + CLICK_LENGTH_SECS / 2.0, -60.0, false),
            ClickEvents::default()
        );
        assert!(state.tick(1000.0 + CLICK_LENGTH_SECS, -60.0, false).off);
    }

    #[test]
    fn only_a_microphone_c4_counts_as_an_onset() {
        use midi_file::midly::num::u7;
        let note_on = |key: u8, vel: u8| MidiMessage::NoteOn {
            key: u7::new(key),
            vel: u7::new(vel),
        };
        let mut state = State::default();
        // A MIDI key or the computer keyboard playing C4 has no delay to measure.
        state.on_note(&note_on(60, 100), false, 1.0);
        assert!(state.onsets.is_empty());
        state.on_note(&note_on(60, 90), true, 2.0);
        assert_eq!(state.onsets, [2.0]);
        // From the microphone, only C4 sounding counts.
        state.on_note(&note_on(62, 90), true, 3.0);
        state.on_note(&note_on(60, 0), true, 4.0);
        assert_eq!(state.onsets, [2.0]);
    }

    #[test]
    fn escape_goes_back_without_accepting_at_every_step() {
        let ok = CalibrationResult::Ok {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        };
        let steps = [
            CalStep::Starting,
            CalStep::Unavailable("x".into()),
            CalStep::GetReady { audible: true },
            CalStep::Quiet { elapsed: 1.0 },
            CalStep::Timing { fired: 4 },
            CalStep::Result(ok),
            CalStep::Result(CalibrationResult::NoNotes),
        ];
        for step in steps {
            let mut state = State::default();
            // An accept that was queued when Escape arrives is dropped, not performed.
            state.pending = Some(Action::Accept {
                latency_ms: 38.0,
                noise_floor_db: -52.0,
            });
            let event = on_escape(&mut state);
            assert!(matches!(event, Some(NeothesiaEvent::Back)), "{step:?}");
            assert!(state.pending.is_none(), "{step:?} left an action to run");
        }
    }
}
