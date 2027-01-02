//! The Record screen: input choice, tempo, metre, metronome, count-in, and the live take.

use platform::time::{Duration, Instant};

use devices::mic::MicStatus;
use devices::{DeviceInfo, DeviceSettings, MIC_ID};
use midi_file::midly::MidiMessage;

use crate::create::doc::EditDoc;
use crate::create::metronome::{clicks_between, count_in_duration, interval_secs};
use crate::create::take::{Metre, Recorder};

/// Synth channel reserved for the metronome click.
pub const CLICK_CHANNEL: u8 = 14;
pub const CLICK_LEN: Duration = Duration::from_millis(50);
const MIC_VELOCITY: u8 = 80;
const CLICK_SLACK: Duration = Duration::from_micros(1);

pub const NO_INPUT_HINT: &str = "Connect a keyboard or set up the microphone in Settings";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Keyboard,
    Microphone,
}

/// Which inputs can record right now.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Inputs {
    pub keyboard: bool,
    pub microphone: bool,
}

impl Inputs {
    pub fn from_devices(devices: &[(DeviceInfo, DeviceSettings, bool)], mic: &MicStatus) -> Self {
        let mut out = Inputs::default();
        for (info, settings, connected) in devices {
            if !settings.enabled {
                continue;
            }
            if info.id.0 == MIC_ID {
                out.microphone = matches!(mic, MicStatus::Running);
            } else if *connected {
                out.keyboard = true;
            }
        }
        out
    }

    pub fn usable(self, input: Input) -> bool {
        match input {
            Input::Keyboard => self.keyboard,
            Input::Microphone => self.microphone,
        }
    }

    /// True when a take recording from `input` can no longer hear it: the chosen input is gone
    /// (the keyboard unplugged or disabled, the microphone stopped), whatever else is left.
    pub fn lost(self, input: Input) -> bool {
        !self.usable(input)
    }

    /// Why Record is disabled; `None` when it is not.
    pub fn blocked(self) -> Option<&'static str> {
        (!self.keyboard && !self.microphone).then_some(NO_INPUT_HINT)
    }

    /// The input to use: the wanted one when it works, else the one that does.
    pub fn pick(self, wanted: Input) -> Input {
        if self.usable(wanted) {
            wanted
        } else if self.keyboard {
            Input::Keyboard
        } else if self.microphone {
            Input::Microphone
        } else {
            wanted
        }
    }
}

/// "bar:beat" (both from 1) at `elapsed` into the take. During the count-in the bar is 0 and
/// the beat counts the count-in down from the bar's length.
pub fn bar_beat(elapsed_secs: f32, bpm: f32, metre: Metre) -> (i32, u32) {
    let per_bar = metre.beats_per_bar();
    let beats = elapsed_secs * bpm / 60.0;
    let bar = (beats / per_bar).floor();
    let beat_in_bar = beats - bar * per_bar;
    (bar as i32 + 1, beat_in_bar.floor() as u32 + 1)
}

pub fn clock(elapsed: Duration) -> String {
    let s = elapsed.as_secs();
    format!("{}:{:02}", s / 60, s % 60)
}

/// The settings before a take.
pub struct RecordSettings {
    pub input: Input,
    pub bpm: f32,
    pub metre: Metre,
    pub metronome: bool,
    pub count_in: bool,
}

impl Default for RecordSettings {
    fn default() -> Self {
        Self {
            input: Input::Keyboard,
            bpm: 100.0,
            metre: Metre::FourFour,
            metronome: true,
            count_in: true,
        }
    }
}

/// A take in progress.
pub struct Take {
    recorder: Recorder,
    input: Input,
    /// First beat after the count-in.
    start: Instant,
    last_clicks: Instant,
    click_offs: Vec<(Instant, u8)>,
    bpm: f32,
    metre: Metre,
    metronome: bool,
    count_in: bool,
}

/// What a take hands back when it stops.
pub struct Finished {
    pub notes: Result<Vec<course_model::smf::LessonNote>, crate::create::take::TakeError>,
    pub bpm: f32,
    pub metre: Metre,
}

impl Take {
    pub fn begin(s: &RecordSettings, now: Instant) -> Self {
        let count_in = if s.count_in {
            count_in_duration(s.bpm, s.metre)
        } else {
            Duration::ZERO
        };
        let start = now + count_in;
        Self {
            recorder: Recorder::new(s.bpm, s.metre, start),
            input: s.input,
            start,
            // A microsecond of slack so a click scheduled at `now` is never lost to rounding.
            last_clicks: now.checked_sub(CLICK_SLACK).unwrap_or(now),
            click_offs: Vec::new(),
            bpm: s.bpm,
            metre: s.metre,
            metronome: s.metronome,
            count_in: s.count_in,
        }
    }

    pub fn input(&self) -> Input {
        self.input
    }

    /// Whether an event from the microphone (`from_mic`) or from a keyboard is for this take.
    pub fn accepts(&self, from_mic: bool) -> bool {
        from_mic == (self.input == Input::Microphone)
    }

    /// The notes played so far as a document, for the draft; `None` while nothing was played.
    pub fn snapshot_doc(&self, now: Instant) -> Option<EditDoc> {
        let notes = self.recorder.snapshot(now);
        (!notes.is_empty()).then(|| EditDoc {
            notes,
            bpm: self.bpm,
            metre: self.metre,
            ..EditDoc::default()
        })
    }

    pub fn on_event(&mut self, msg: &MidiMessage, at: Instant, offset_secs: f64, from_mic: bool) {
        if !self.accepts(from_mic) {
            return;
        }
        let msg = match (self.input, msg) {
            (Input::Microphone, MidiMessage::NoteOn { key, vel }) if vel.as_int() > 0 => {
                MidiMessage::NoteOn {
                    key: *key,
                    vel: MIC_VELOCITY.into(),
                }
            }
            _ => *msg,
        };
        self.recorder.on_event(&msg, at, offset_secs);
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        self.recorder.elapsed(now)
    }

    pub fn limit_reached(&self, now: Instant) -> bool {
        self.recorder.limit_reached(now)
    }

    /// Metronome notes due by `now`, as `(channel, note, velocity, on)`; the caller sends
    /// them. Clicks never reach the take.
    pub fn due_clicks(&mut self, now: Instant) -> Vec<(u8, u8, u8, bool)> {
        let mut out = Vec::new();
        if self.metronome {
            for (at, accent) in
                clicks_between(self.start, self.bpm, self.metre, self.last_clicks, now)
            {
                if !self.count_in && at < self.start {
                    continue;
                }
                let (note, vel) = if accent { (96, 110) } else { (84, 70) };
                out.push((CLICK_CHANNEL, note, vel, true));
                self.click_offs.push((at + CLICK_LEN, note));
            }
        }
        self.last_clicks = now;
        let mut i = 0;
        while i < self.click_offs.len() {
            if self.click_offs[i].0 <= now {
                let (_, note) = self.click_offs.remove(i);
                out.push((CLICK_CHANNEL, note, 0, false));
            } else {
                i += 1;
            }
        }
        out
    }

    /// Note-offs for clicks still sounding.
    pub fn release_clicks(&mut self) -> Vec<(u8, u8, u8, bool)> {
        self.click_offs
            .drain(..)
            .map(|(_, n)| (CLICK_CHANNEL, n, 0, false))
            .collect()
    }

    pub fn finish(self, at: Instant) -> Finished {
        let metre = self.recorder.metre();
        Finished {
            notes: self.recorder.stop(at),
            bpm: self.bpm,
            metre,
        }
    }

    fn counting_in(&self, now: Instant) -> bool {
        now < self.start
    }

    pub fn bpm(&self) -> f32 {
        self.bpm
    }

    pub fn metre(&self) -> Metre {
        self.metre
    }

    /// `(click, clicks in the bar)` while the count-in runs, counting down: 4 of 4 first, 1 of
    /// 4 last. `None` once the take has started.
    pub fn count_in_click(&self, now: Instant) -> Option<(u32, u32)> {
        if !self.counting_in(now) {
            return None;
        }
        let of = self.metre.clicks_per_bar();
        let left = self.start.saturating_duration_since(now).as_secs_f64();
        let click = (left / interval_secs(self.bpm, self.metre)).ceil() as u32;
        Some((click.clamp(1, of), of))
    }

    /// "bar:beat" of a running take, both from 1; `None` during the count-in.
    pub fn bar_beat_at(&self, now: Instant) -> Option<(u32, u32)> {
        if self.counting_in(now) {
            return None;
        }
        let secs = now.saturating_duration_since(self.start).as_secs_f32();
        let (bar, beat) = bar_beat(secs, self.bpm, self.metre);
        Some((bar.max(1) as u32, beat))
    }

    /// The take's clock, "m:ss".
    pub fn clock_at(&self, now: Instant) -> String {
        clock(self.elapsed(now))
    }
}

/// Meter fill (0 to 1) for a microphone level in dBFS.
pub fn mic_meter(db: f32) -> f32 {
    ((db + 60.0) / 60.0).clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use devices::{Capabilities, DeviceId, DeviceKind};

    fn info(id: &str) -> DeviceInfo {
        DeviceInfo {
            id: DeviceId(id.to_string()),
            name: id.to_string(),
            kind: DeviceKind::Midi,
            capabilities: Capabilities {
                lights: false,
                pressure: false,
            },
        }
    }

    fn on(enabled: bool) -> DeviceSettings {
        DeviceSettings {
            enabled,
            game_sound: true,
        }
    }

    #[test]
    fn record_disabled_without_inputs() {
        let none = Inputs::from_devices(&[], &MicStatus::Off);
        assert_eq!(none.blocked(), Some(NO_INPUT_HINT));
        // A disconnected or disabled keyboard does not count.
        let off = [
            (info("kbd"), on(true), false),
            (info("kbd2"), on(false), true),
        ];
        assert_eq!(
            Inputs::from_devices(&off, &MicStatus::Off).blocked(),
            Some(NO_INPUT_HINT)
        );
        // A running, enabled keyboard does.
        let kbd = [(info("kbd"), on(true), true)];
        let inputs = Inputs::from_devices(&kbd, &MicStatus::Off);
        assert_eq!(inputs.blocked(), None);
        assert!(inputs.usable(Input::Keyboard) && !inputs.usable(Input::Microphone));
        // The microphone counts only when it is enabled and running.
        let mic = [(info(MIC_ID), on(true), true)];
        assert_eq!(
            Inputs::from_devices(&mic, &MicStatus::Starting).blocked(),
            Some(NO_INPUT_HINT)
        );
        let inputs = Inputs::from_devices(&mic, &MicStatus::Running);
        assert_eq!(inputs.blocked(), None);
        assert_eq!(inputs.pick(Input::Keyboard), Input::Microphone);
        let mic_off = [(info(MIC_ID), on(false), true)];
        assert!(
            Inputs::from_devices(&mic_off, &MicStatus::Running)
                .blocked()
                .is_some()
        );
    }

    #[test]
    fn bar_beat_and_clock() {
        assert_eq!(bar_beat(0.0, 120.0, Metre::FourFour), (1, 1));
        assert_eq!(bar_beat(2.0, 120.0, Metre::FourFour), (2, 1));
        assert_eq!(bar_beat(2.6, 120.0, Metre::FourFour), (2, 2));
        assert_eq!(bar_beat(1.6, 120.0, Metre::ThreeFour), (2, 1));
        assert_eq!(clock(Duration::from_secs(75)), "1:15");
        assert_eq!(mic_meter(-120.0), 0.0);
        assert_eq!(mic_meter(0.0), 1.0);
    }

    #[test]
    fn the_count_in_accent_is_never_lost() {
        for bpm in 40..=240 {
            for metre in Metre::ALL {
                let t0 = Instant::now();
                let s = RecordSettings {
                    bpm: bpm as f32,
                    metre,
                    ..RecordSettings::default()
                };
                let mut take = Take::begin(&s, t0);
                let first = take.due_clicks(t0 + Duration::from_millis(1));
                assert_eq!(first, vec![(14, 96, 110, true)], "{bpm} BPM {metre:?}");
            }
        }
    }

    #[test]
    fn only_the_chosen_input_is_recorded() {
        use midi_file::midly::num::u7;
        let on = MidiMessage::NoteOn {
            key: u7::new(60),
            vel: u7::new(100),
        };
        let t0 = Instant::now();
        let play = |input, from_mic| {
            let s = RecordSettings {
                input,
                count_in: false,
                ..RecordSettings::default()
            };
            let mut take = Take::begin(&s, t0);
            take.on_event(&on, t0 + Duration::from_millis(500), 0.0, from_mic);
            take.snapshot_doc(t0 + Duration::from_secs(2))
                .map(|d| d.notes[0].velocity)
        };
        assert_eq!(
            play(Input::Keyboard, false),
            Some(100),
            "keyboard velocity is kept"
        );
        assert_eq!(
            play(Input::Keyboard, true),
            None,
            "mic notes are ignored on Keyboard"
        );
        assert_eq!(
            play(Input::Microphone, true),
            Some(80),
            "mic notes get the fixed velocity"
        );
        assert_eq!(
            play(Input::Microphone, false),
            None,
            "keyboard notes are ignored on Microphone"
        );
    }

    #[test]
    fn the_take_stops_when_its_own_input_goes() {
        let mic_only = Inputs {
            keyboard: false,
            microphone: true,
        };
        let kbd_only = Inputs {
            keyboard: true,
            microphone: false,
        };
        assert!(
            mic_only.lost(Input::Keyboard),
            "keyboard unplugged, mic still running"
        );
        assert!(kbd_only.lost(Input::Microphone));
        assert!(!mic_only.lost(Input::Microphone) && !kbd_only.lost(Input::Keyboard));
    }

    #[test]
    fn take_clicks_are_not_recorded_and_stop_after_50ms() {
        let t0 = Instant::now();
        let mut take = Take::begin(&RecordSettings::default(), t0);
        let first = take.due_clicks(t0 + Duration::from_millis(10));
        assert_eq!(
            first,
            vec![(14, 96, 110, true)],
            "the count-in starts on an accent"
        );
        let later = take.due_clicks(t0 + Duration::from_millis(70));
        assert_eq!(later, vec![(14, 96, 0, false)]);
        let Finished { notes, .. } = take.finish(t0 + Duration::from_secs(5));
        assert_eq!(notes, Err(crate::create::take::TakeError::Empty));
    }
}
