//! Turns timestamped key events into a take of notes on a beat grid.

use platform::time::{Duration, Instant};

use course_model::smf::{Hand, LessonNote};
use midi_file::midly::MidiMessage;
use serde::{Deserialize, Serialize};

/// Recordings stop after this long.
pub const MAX_TAKE: Duration = Duration::from_secs(20 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metre {
    FourFour,
    TwoFour,
    ThreeFour,
    SixEight,
}

impl Metre {
    pub const ALL: [Metre; 4] = [
        Metre::FourFour,
        Metre::TwoFour,
        Metre::ThreeFour,
        Metre::SixEight,
    ];

    /// Quarter-note beats per bar.
    pub fn beats_per_bar(self) -> f32 {
        match self {
            Metre::FourFour => 4.0,
            Metre::TwoFour => 2.0,
            Metre::ThreeFour | Metre::SixEight => 3.0,
        }
    }

    pub fn clicks_per_bar(self) -> u32 {
        match self {
            Metre::FourFour => 4,
            Metre::TwoFour => 2,
            Metre::ThreeFour => 3,
            Metre::SixEight => 6,
        }
    }

    pub fn numerator(self) -> u8 {
        match self {
            Metre::FourFour => 4,
            Metre::TwoFour => 2,
            Metre::ThreeFour => 3,
            Metre::SixEight => 6,
        }
    }

    pub fn denominator(self) -> u8 {
        if self == Metre::SixEight { 8 } else { 4 }
    }

    /// "4/4", "6/8" ...
    pub fn label(self) -> String {
        format!("{}/{}", self.numerator(), self.denominator())
    }

    pub fn default_grid(self) -> super::doc::Grid {
        if self == Metre::SixEight {
            super::doc::Grid::Eighth
        } else {
            super::doc::Grid::Sixteenth
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeError {
    /// No notes were played.
    Empty,
    /// Shorter than one beat.
    TooShort,
}

/// Records one take. `start` is the first beat after the count-in.
#[derive(Debug, Clone)]
pub struct Recorder {
    bpm: f32,
    metre: Metre,
    start: Instant,
    notes: Vec<LessonNote>,
    /// pitch -> (start beat, velocity)
    held: Vec<(u8, f32, u8)>,
}

impl Recorder {
    pub fn new(bpm: f32, metre: Metre, start: Instant) -> Self {
        Self {
            bpm,
            metre,
            start,
            notes: Vec::new(),
            held: Vec::new(),
        }
    }

    pub fn metre(&self) -> Metre {
        self.metre
    }

    fn beat_at(&self, at: Instant, offset_secs: f64) -> f32 {
        let secs = match at.checked_duration_since(self.start) {
            Some(d) => d.as_secs_f64(),
            None => -self.start.duration_since(at).as_secs_f64(),
        };
        (((secs + offset_secs) * self.bpm as f64 / 60.0).max(0.0)) as f32
    }

    fn release(&mut self, pitch: u8, end: f32) {
        if let Some(i) = self.held.iter().position(|h| h.0 == pitch) {
            let (_, start, velocity) = self.held.remove(i);
            self.notes.push(LessonNote {
                hand: if pitch < 60 { Hand::Left } else { Hand::Right },
                pitch,
                start_beats: start,
                len_beats: (end - start).max(0.0),
                velocity,
            });
        }
    }

    /// `offset_secs` is added to the arrival time (negative for the microphone's latency).
    pub fn on_event(&mut self, msg: &MidiMessage, at: Instant, offset_secs: f64) {
        let beat = self.beat_at(at, offset_secs);
        match msg {
            MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                let pitch = key.as_int();
                self.release(pitch, beat);
                self.held.push((pitch, beat, vel.as_int()));
            }
            MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                self.release(key.as_int(), beat);
            }
            _ => {}
        }
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        now.saturating_duration_since(self.start)
    }

    pub fn limit_reached(&self, now: Instant) -> bool {
        self.elapsed(now) >= MAX_TAKE
    }

    /// The notes so far, held ones ending at `at`, for the draft written during a take.
    pub fn snapshot(&self, at: Instant) -> Vec<LessonNote> {
        let mut copy = self.clone();
        let end = copy.beat_at(at, 0.0);
        let held: Vec<u8> = copy.held.iter().map(|h| h.0).collect();
        for pitch in held {
            copy.release(pitch, end);
        }
        copy.notes.sort_by(|a, b| {
            a.start_beats
                .total_cmp(&b.start_beats)
                .then(a.pitch.cmp(&b.pitch))
        });
        copy.notes
    }

    /// Ends the take; notes still held end at `at`.
    pub fn stop(mut self, at: Instant) -> Result<Vec<LessonNote>, TakeError> {
        let end = self.beat_at(at, 0.0);
        let held: Vec<u8> = self.held.iter().map(|h| h.0).collect();
        for pitch in held {
            self.release(pitch, end);
        }
        if self.notes.is_empty() {
            return Err(TakeError::Empty);
        }
        if end < 1.0 {
            return Err(TakeError::TooShort);
        }
        self.notes.sort_by(|a, b| {
            a.start_beats
                .total_cmp(&b.start_beats)
                .then(a.pitch.cmp(&b.pitch))
        });
        Ok(self.notes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use midi_file::midly::num::u7;

    fn on(key: u8, vel: u8) -> MidiMessage {
        MidiMessage::NoteOn {
            key: u7::new(key),
            vel: u7::new(vel),
        }
    }
    fn off(key: u8) -> MidiMessage {
        MidiMessage::NoteOff {
            key: u7::new(key),
            vel: u7::new(0),
        }
    }
    fn secs(s: f64) -> Duration {
        Duration::from_secs_f64(s)
    }

    #[test]
    fn take_converts_instants_to_beats() {
        // 120 BPM: a 1-bar count-in of 2 s, so `start` is the first beat after it.
        let t0 = Instant::now();
        let start = t0 + secs(2.0);
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(64, 90), start + secs(0.5), 0.0);
        r.on_event(&off(64), start + secs(1.5), 0.0);
        r.on_event(&on(48, 70), start + secs(2.0), 0.0);
        r.on_event(&off(48), start + secs(2.25), 0.0);
        let notes = r.stop(start + secs(3.0)).unwrap();
        assert_eq!(notes.len(), 2);
        assert!((notes[0].start_beats - 1.0).abs() < 1e-5);
        assert!((notes[0].len_beats - 2.0).abs() < 1e-5);
        assert_eq!(notes[0].hand, Hand::Right);
        assert_eq!(notes[0].velocity, 90);
        assert!((notes[1].start_beats - 4.0).abs() < 1e-5);
        assert_eq!(notes[1].hand, Hand::Left);
    }

    #[test]
    fn snapshot_ends_held_notes_and_keeps_recording() {
        let start = Instant::now();
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(60, 80), start + secs(0.5), 0.0);
        r.on_event(&on(64, 80), start + secs(0.5), 0.0);
        r.on_event(&off(64), start + secs(1.0), 0.0);
        let snap = r.snapshot(start + secs(2.0));
        assert_eq!(snap.len(), 2);
        let held = snap.iter().find(|n| n.pitch == 60).unwrap();
        assert!((held.len_beats - 3.0).abs() < 1e-5);
        // The recorder itself is untouched.
        r.on_event(&off(60), start + secs(3.0), 0.0);
        let notes = r.stop(start + secs(3.0)).unwrap();
        assert!((notes.iter().find(|n| n.pitch == 60).unwrap().len_beats - 5.0).abs() < 1e-5);
    }

    #[test]
    fn held_notes_end_at_stop() {
        let start = Instant::now();
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(60, 80), start + secs(0.5), 0.0);
        let notes = r.stop(start + secs(2.0)).unwrap();
        assert!((notes[0].start_beats - 1.0).abs() < 1e-5);
        assert!((notes[0].len_beats - 3.0).abs() < 1e-5);
    }

    #[test]
    fn empty_and_short_takes_rejected() {
        let start = Instant::now();
        let r = Recorder::new(120.0, Metre::FourFour, start);
        assert_eq!(r.stop(start + secs(5.0)), Err(TakeError::Empty));
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(60, 80), start + secs(0.1), 0.0);
        r.on_event(&off(60), start + secs(0.2), 0.0);
        assert_eq!(r.stop(start + secs(0.4)), Err(TakeError::TooShort));
    }

    #[test]
    fn mic_offset_shifts_earlier() {
        let start = Instant::now();
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(72, 80), start + secs(1.0), -0.25);
        r.on_event(&off(72), start + secs(1.5), -0.25);
        let notes = r.stop(start + secs(3.0)).unwrap();
        assert!((notes[0].start_beats - 1.5).abs() < 1e-5);
    }

    #[test]
    fn early_notes_clamp_to_zero_and_zero_velocity_is_off() {
        let start = Instant::now() + secs(1.0);
        let mut r = Recorder::new(120.0, Metre::FourFour, start);
        r.on_event(&on(62, 80), start - secs(0.3), 0.0);
        r.on_event(&on(62, 0), start + secs(0.5), 0.0);
        let notes = r.stop(start + secs(2.0)).unwrap();
        assert_eq!(notes[0].start_beats, 0.0);
        assert!((notes[0].len_beats - 1.0).abs() < 1e-5);
    }

    #[test]
    fn limit_is_twenty_minutes() {
        let start = Instant::now();
        let r = Recorder::new(100.0, Metre::FourFour, start);
        assert!(!r.limit_reached(start + secs(1199.0)));
        assert!(r.limit_reached(start + secs(1200.0)));
    }
}
