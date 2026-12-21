//! First-run's step machine and the device list it shows. Pure: no gfx, no `Context`.

use std::time::Duration;

use devices::{DeviceInfo, DeviceKind, DeviceSettings};

/// How long after a note the status chip says "Receiving notes".
pub const RECEIVING_WINDOW: Duration = Duration::from_secs(2);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Welcome,
    Keyboard,
    Songs,
    SoundCheck,
    Done,
}

impl Step {
    pub const ALL: [Step; 5] = [
        Step::Welcome,
        Step::Keyboard,
        Step::Songs,
        Step::SoundCheck,
        Step::Done,
    ];

    pub fn index(self) -> usize {
        Self::ALL.iter().position(|s| *s == self).unwrap_or(0)
    }

    pub fn label(self) -> &'static str {
        match self {
            Step::Welcome => "Welcome",
            Step::Keyboard => "Keyboard",
            Step::Songs => "Songs",
            Step::SoundCheck => "Sound check",
            Step::Done => "Done",
        }
    }
}

/// What the flow asks the app to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// Setup is over (finished or skipped): mark it done, clear history, open Home.
    Finished,
}

#[derive(Clone, Copy, Debug)]
pub struct FirstRun {
    step: Step,
}

impl FirstRun {
    pub fn new() -> Self {
        Self {
            step: Step::Welcome,
        }
    }

    pub fn step(&self) -> Step {
        self.step
    }

    /// Go to the next step; the last step stays put.
    pub fn next(&mut self) {
        self.step = Step::ALL[(self.step.index() + 1).min(Step::ALL.len() - 1)];
    }

    /// Go to the previous step; Welcome stays put.
    pub fn back(&mut self) {
        self.step = Step::ALL[self.step.index().saturating_sub(1)];
    }

    pub fn skip_all(&self) -> Outcome {
        Outcome::Finished
    }
}

/// The status chip of a device row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeviceStatus {
    ReceivingNotes,
    Connected,
    NotConnected,
}

/// Status of a device given whether it is plugged in, whether it is the chosen one, and how
/// long ago a note last arrived.
pub fn device_status(
    connected: bool,
    selected: bool,
    since_last_note: Option<Duration>,
) -> DeviceStatus {
    if !connected {
        DeviceStatus::NotConnected
    } else if selected && since_last_note.is_some_and(|d| d <= RECEIVING_WINDOW) {
        DeviceStatus::ReceivingNotes
    } else {
        DeviceStatus::Connected
    }
}

/// One radio row of the Keyboard step.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceRow {
    pub index: usize,
    pub name: String,
    pub detail: &'static str,
    pub selected: bool,
    pub status: DeviceStatus,
}

/// The MIDI inputs to list: every non-microphone device, in the manager's order. The chosen
/// one is the first enabled, connected device.
pub fn device_rows(
    devices: &[(DeviceInfo, DeviceSettings, bool)],
    since_last_note: Option<Duration>,
) -> Vec<DeviceRow> {
    let midi: Vec<_> = devices
        .iter()
        .filter(|(info, _, _)| info.kind != DeviceKind::Microphone)
        .collect();
    let chosen = midi
        .iter()
        .position(|(_, s, connected)| s.enabled && *connected);
    midi.iter()
        .enumerate()
        .map(|(i, (info, _, connected))| {
            let selected = chosen == Some(i);
            DeviceRow {
                index: i,
                name: info.name.clone(),
                detail: match info.kind {
                    DeviceKind::Lumi => "LUMI keyboard",
                    _ => "MIDI keyboard",
                },
                selected,
                status: device_status(*connected, selected, since_last_note),
            }
        })
        .collect()
}

/// Whether the microphone is on: the microphone entry exists and is enabled.
pub fn mic_enabled(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> bool {
    devices
        .iter()
        .any(|(info, s, _)| info.kind == DeviceKind::Microphone && s.enabled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use devices::{Capabilities, DeviceId};

    fn dev(
        name: &str,
        kind: DeviceKind,
        enabled: bool,
        connected: bool,
    ) -> (DeviceInfo, DeviceSettings, bool) {
        (
            DeviceInfo {
                id: DeviceId(name.into()),
                name: name.into(),
                kind,
                capabilities: Capabilities {
                    lights: false,
                    pressure: false,
                },
            },
            DeviceSettings {
                enabled,
                game_sound: false,
            },
            connected,
        )
    }

    #[test]
    fn next_and_back_stop_at_the_ends() {
        let mut f = FirstRun::new();
        assert_eq!(f.step(), Step::Welcome);
        f.back();
        assert_eq!(f.step(), Step::Welcome);
        for expected in [
            Step::Keyboard,
            Step::Songs,
            Step::SoundCheck,
            Step::Done,
            Step::Done,
        ] {
            f.next();
            assert_eq!(f.step(), expected);
        }
        f.back();
        assert_eq!(f.step(), Step::SoundCheck);
    }

    #[test]
    fn skip_all_finishes_from_any_step() {
        let mut f = FirstRun::new();
        for _ in 0..5 {
            assert_eq!(f.skip_all(), Outcome::Finished);
            f.next();
        }
    }

    #[test]
    fn step_indexes_follow_the_indicator() {
        for (i, s) in Step::ALL.iter().enumerate() {
            assert_eq!(s.index(), i);
        }
        assert_eq!(Step::SoundCheck.label(), "Sound check");
    }

    #[test]
    fn status_chip_follows_the_two_second_window() {
        let s = |c, sel, d: Option<u64>| device_status(c, sel, d.map(Duration::from_millis));
        assert_eq!(s(true, true, Some(500)), DeviceStatus::ReceivingNotes);
        assert_eq!(s(true, true, Some(2000)), DeviceStatus::ReceivingNotes);
        assert_eq!(s(true, true, Some(2001)), DeviceStatus::Connected);
        assert_eq!(s(true, true, None), DeviceStatus::Connected);
        assert_eq!(s(true, false, Some(100)), DeviceStatus::Connected);
        assert_eq!(s(false, true, Some(100)), DeviceStatus::NotConnected);
    }

    #[test]
    fn rows_skip_the_microphone_and_mark_the_chosen_device() {
        let list = vec![
            dev("Microphone", DeviceKind::Microphone, true, true),
            dev("Digital Piano", DeviceKind::Midi, false, true),
            dev("Stage 61", DeviceKind::Midi, true, true),
        ];
        let rows = device_rows(&list, Some(Duration::from_millis(100)));
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].name, "Digital Piano");
        assert!(!rows[0].selected);
        assert_eq!(rows[0].status, DeviceStatus::Connected);
        assert!(rows[1].selected);
        assert_eq!(rows[1].status, DeviceStatus::ReceivingNotes);
        assert!(mic_enabled(&list));
        assert!(device_rows(&[], None).is_empty());
        assert!(!mic_enabled(&[]));
    }
}
