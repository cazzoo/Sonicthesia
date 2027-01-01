//! Synth, song sequencer and keyboard layout, with no FFI.

use midi_file::{Hand, HandMap, MidiFile};
use piano_layout::{KeyboardLayout, KeyboardRange, Sizing};

/// The player's own notes and the song's use different channels, so neither cuts the other.
const PLAYER_CHANNEL: u8 = 0;
const SONG_CHANNEL: u8 = 1;
const GAIN: f32 = 0.5;
const SUSTAIN_PEDAL: u8 = 64;
/// Room for the output of the largest block expected, to avoid allocating while playing.
const OUTPUT_FRAMES: usize = 4096;
/// The 61 keys drawn by the page (C2 to C7).
const FIRST_KEY: u8 = 36;
const LAST_KEY: u8 = 96;

/// One step of the sequencer. The derived order puts releases before presses in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Event {
    frame: u64,
    on: bool,
    key: u8,
    hand: u8,
    velocity: u8,
}

#[derive(Default)]
struct Song {
    events: Vec<Event>,
    /// Flat `start, end, key, hand` per note, in seconds.
    notes: Vec<f32>,
    duration: f64,
    end_frame: u64,
}

pub struct Engine {
    synth: oxisynth::Synth,
    sample_rate: f64,
    song: Song,
    position: u64,
    next_event: usize,
    playing: bool,
    heard: [bool; 2],
    /// `(key, hand)` of the song notes that are sounding.
    sounding: Vec<(u8, u8)>,
    layout: Vec<f32>,
    output: Vec<f32>,
}

/// Flat layout: neutral width, neutral height, sharp width, sharp height, then
/// `note, x, width, height, is_sharp` per key.
fn keyboard_layout() -> Vec<f32> {
    let sizing = Sizing::new(1.0, 6.0);
    let layout = KeyboardLayout::from_range(sizing, KeyboardRange::new(FIRST_KEY..=LAST_KEY));
    let mut flat = vec![
        sizing.neutral_width,
        sizing.neutral_height,
        sizing.sharp_width,
        sizing.sharp_height,
    ];
    for (note, key) in (FIRST_KEY..=LAST_KEY).zip(layout.keys.iter()) {
        flat.extend([
            f32::from(note),
            key.x(),
            key.width(),
            key.height(),
            f32::from(u8::from(key.kind().is_sharp())),
        ]);
    }
    flat
}

impl Engine {
    pub fn new(sample_rate: f32) -> Result<Self, String> {
        let mut synth = oxisynth::Synth::new(oxisynth::SynthDescriptor {
            sample_rate,
            gain: GAIN,
            ..Default::default()
        })
        .map_err(|e| e.to_string())?;
        // Same room as the desktop app's synth.
        synth.set_reverb_params(&oxisynth::ReverbParams {
            roomsize: 0.5,
            damp: 0.3,
            width: 0.8,
            level: 0.7,
        });
        synth.set_chorus_params(&oxisynth::ChorusParams {
            nr: 4,
            level: 0.55,
            speed: 0.36,
            depth: 3.6,
            mode: Default::default(),
        });
        Ok(Self {
            synth,
            sample_rate: f64::from(sample_rate),
            song: Song::default(),
            position: 0,
            next_event: 0,
            playing: false,
            heard: [true; 2],
            sounding: Vec::with_capacity(128),
            layout: keyboard_layout(),
            output: Vec::with_capacity(OUTPUT_FRAMES * 2),
        })
    }

    pub fn load_bank(&mut self, mut data: &[u8]) -> Result<(), String> {
        let font = oxisynth::SoundFont::load(&mut std::io::Cursor::new(&mut data))
            .map_err(|_| "invalid SoundFont".to_string())?;
        self.synth.add_font(font, true);
        Ok(())
    }

    fn send(&mut self, event: oxisynth::MidiEvent) {
        // The synth rejects releases of notes that already died; that is not an error here.
        let _ = self.synth.send_event(event);
    }

    pub fn note_on(&mut self, key: u8, vel: u8) {
        if key < 128 && vel > 0 {
            self.send(oxisynth::MidiEvent::NoteOn {
                channel: PLAYER_CHANNEL,
                key,
                vel: vel.min(127),
            });
        }
    }

    pub fn note_off(&mut self, key: u8) {
        if key < 128 {
            self.send(oxisynth::MidiEvent::NoteOff {
                channel: PLAYER_CHANNEL,
                key,
            });
        }
    }

    pub fn pedal(&mut self, value: u8) {
        self.send(oxisynth::MidiEvent::ControlChange {
            channel: PLAYER_CHANNEL,
            ctrl: SUSTAIN_PEDAL,
            value: value.min(127),
        });
    }

    pub fn load_song(&mut self, data: &[u8]) -> Result<(), String> {
        let file = MidiFile::from_bytes("song", data)?;
        let hands = HandMap::detect(&file);
        let mut song = Song::default();
        let mut notes: Vec<_> = file.tracks.iter().flat_map(|t| t.notes.iter()).collect();
        notes.sort_by_key(|n| (n.start, n.note));
        for note in notes {
            let hand = u8::from(hands.hand_of(note) == Some(Hand::Left));
            let (start, end) = (note.start.as_secs_f64(), note.end.as_secs_f64());
            song.duration = song.duration.max(end);
            song.notes
                .extend([start as f32, end as f32, f32::from(note.note), hand.into()]);
            for (time, on) in [(start, true), (end, false)] {
                let frame = (time * self.sample_rate).round() as u64;
                song.end_frame = song.end_frame.max(frame);
                song.events.push(Event {
                    frame,
                    on,
                    key: note.note,
                    hand,
                    velocity: note.velocity,
                });
            }
        }
        song.events.sort_unstable();
        self.pause();
        self.song = song;
        self.position = 0;
        self.next_event = 0;
        Ok(())
    }

    /// Starts or resumes the song; from the beginning if it had ended.
    pub fn play(&mut self) {
        if self.position >= self.song.end_frame {
            self.seek(0.0);
        }
        self.playing = !self.song.events.is_empty();
    }

    pub fn pause(&mut self) {
        self.playing = false;
        self.release(None);
    }

    pub fn seek(&mut self, seconds: f64) {
        self.release(None);
        self.position =
            ((seconds.max(0.0) * self.sample_rate).round() as u64).min(self.song.end_frame);
        self.next_event = self
            .song
            .events
            .partition_point(|e| e.frame < self.position);
    }

    pub fn playing(&self) -> bool {
        self.playing
    }

    /// Song position in seconds.
    pub fn position(&self) -> f64 {
        self.position as f64 / self.sample_rate
    }

    pub fn duration(&self) -> f64 {
        self.song.duration
    }

    /// `hand`: 0 right, 1 left. A hand that is not heard is left to the player.
    pub fn set_hand_heard(&mut self, hand: u8, on: bool) {
        let Some(heard) = self.heard.get_mut(usize::from(hand)) else {
            return;
        };
        *heard = on;
        if !on {
            self.release(Some(hand));
        }
    }

    pub fn song_notes(&self) -> &[f32] {
        &self.song.notes
    }

    pub fn layout(&self) -> &[f32] {
        &self.layout
    }

    /// Releases the song's sounding notes, of one hand or of both.
    fn release(&mut self, hand: Option<u8>) {
        let mut i = 0;
        while i < self.sounding.len() {
            let (key, h) = self.sounding[i];
            if hand.is_none_or(|hand| hand == h) {
                self.sounding.swap_remove(i);
                self.release_key(key);
            } else {
                i += 1;
            }
        }
    }

    /// Releases a key on the song channel unless the other hand still holds it.
    fn release_key(&mut self, key: u8) {
        if !self.sounding.iter().any(|s| s.0 == key) {
            self.send(oxisynth::MidiEvent::NoteOff {
                channel: SONG_CHANNEL,
                key,
            });
        }
    }

    fn fire(&mut self, event: Event) {
        if event.on {
            if self.heard[usize::from(event.hand)] {
                self.sounding.push((event.key, event.hand));
                self.send(oxisynth::MidiEvent::NoteOn {
                    channel: SONG_CHANNEL,
                    key: event.key,
                    vel: event.velocity,
                });
            }
        } else if let Some(i) = self
            .sounding
            .iter()
            .position(|&s| s == (event.key, event.hand))
        {
            self.sounding.swap_remove(i);
            self.release_key(event.key);
        }
    }

    /// Renders `frames` of stereo audio, planar: all left samples, then all right ones.
    /// The song's events are applied at their exact frame.
    pub fn render(&mut self, frames: usize) -> &[f32] {
        self.output.resize(frames * 2, 0.0);
        let mut done = 0;
        while done < frames {
            let mut chunk = frames - done;
            if self.playing {
                while let Some(&event) = self.song.events.get(self.next_event) {
                    if event.frame > self.position {
                        chunk = chunk.min((event.frame - self.position) as usize);
                        break;
                    }
                    self.next_event += 1;
                    self.fire(event);
                }
                if self.position >= self.song.end_frame {
                    self.playing = false;
                } else {
                    self.position += chunk as u64;
                }
            }
            for i in done..done + chunk {
                let (left, right) = self.synth.read_next();
                self.output[i] = left;
                self.output[frames + i] = right;
            }
            done += chunk;
        }
        &self.output
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::ode_to_joy;

    const RATE: f32 = 48_000.0;
    /// The silent bar before the first note.
    const LEAD_IN: f32 = 2.4;
    /// The effects never output exact zeros.
    const SILENCE: f32 = 1e-5;

    fn engine() -> Engine {
        let bank = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../default.sf2")).unwrap();
        let mut engine = Engine::new(RATE).unwrap();
        engine.load_bank(&bank).unwrap();
        engine.load_song(&ode_to_joy()).unwrap();
        engine
    }

    /// Renders `frames` in blocks of `block` and returns the left channel.
    fn run(engine: &mut Engine, frames: usize, block: usize) -> Vec<f32> {
        let mut out = Vec::with_capacity(frames);
        while out.len() < frames {
            let n = block.min(frames - out.len());
            out.extend_from_slice(&engine.render(n)[..n]);
        }
        out
    }

    fn peak(samples: &[f32]) -> f32 {
        samples.iter().fold(0.0, |p, s| p.max(s.abs()))
    }

    fn seconds(s: f32) -> usize {
        (s * RATE) as usize
    }

    /// Lets release and reverb tails die, then checks nothing is left.
    fn assert_silent(engine: &mut Engine) {
        run(engine, seconds(6.0), 128);
        let tail = peak(&run(engine, seconds(1.0), 128));
        assert!(tail < 1e-3, "still sounding: {tail}");
    }

    #[test]
    fn song_has_both_hands() {
        let engine = engine();
        let hands: Vec<f32> = engine.song_notes().chunks(4).map(|n| n[3]).collect();
        assert_eq!(hands.iter().filter(|&&h| h == 0.0).count(), 62);
        assert_eq!(hands.iter().filter(|&&h| h == 1.0).count(), 36);
        // A silent bar, then 16 bars of 4/4 at 100 BPM.
        assert!((engine.duration() - 40.8).abs() < 1e-6);
        let first = engine.song_notes()[0];
        assert!((first - LEAD_IN).abs() < 1e-6, "first note at {first}");
        // Every bar is full in both hands.
        for hand in [0.0, 1.0] {
            for bar in 0..16 {
                let start = LEAD_IN + bar as f32 * 2.4;
                assert!(
                    engine
                        .song_notes()
                        .chunks(4)
                        .any(|n| n[3] == hand && (n[0] - start).abs() < 1e-4),
                    "hand {hand} bar {bar}"
                );
            }
        }
    }

    #[test]
    fn layout_has_61_keys() {
        let engine = engine();
        let keys: Vec<&[f32]> = engine.layout()[4..].chunks(5).collect();
        assert_eq!(keys.len(), 61);
        assert_eq!((keys[0][0], keys[60][0]), (36.0, 96.0));
        assert_eq!(keys.iter().filter(|k| k[4] == 1.0).count(), 25);
    }

    #[test]
    fn a_player_note_sounds_and_stops() {
        let mut engine = engine();
        assert!(peak(&run(&mut engine, seconds(0.5), 128)) < SILENCE);
        engine.note_on(60, 100);
        let loud = peak(&run(&mut engine, 1024, 128));
        assert!(loud > 0.01, "silent: {loud}");
        engine.note_off(60);
        assert_silent(&mut engine);
    }

    #[test]
    fn a_loud_chord_over_the_song_does_not_clip() {
        let mut engine = engine();
        engine.play();
        for key in [36, 48, 60, 64, 67, 72] {
            engine.note_on(key, 127);
        }
        let p = peak(&run(&mut engine, seconds(3.0), 128));
        assert!(p < 1.0, "peak {p}");
    }

    #[test]
    fn the_song_starts_with_a_silent_bar() {
        let mut engine = playing_engine();
        assert!(peak(&run(&mut engine, seconds(LEAD_IN), 128)) < SILENCE);
        assert!(engine.sounding.is_empty());
        assert!(peak(&run(&mut engine, 1024, 128)) > 0.01);

        // Back to the start: the silent bar again.
        engine.seek(0.0);
        run(&mut engine, seconds(1.0), 128);
        assert!(engine.playing() && engine.sounding.is_empty());
    }

    #[test]
    fn the_sequencer_does_not_depend_on_the_block_size() {
        let frames = seconds(LEAD_IN + 2.0);
        let reference = run(&mut playing_engine(), frames, 128);
        for block in [1, 97, 1000, 4096] {
            assert!(
                run(&mut playing_engine(), frames, block) == reference,
                "block size {block}"
            );
        }
    }

    fn playing_engine() -> Engine {
        let mut engine = engine();
        engine.play();
        engine
    }

    #[test]
    fn the_sequencer_fires_in_the_right_frame() {
        let mut engine = playing_engine();
        // The second right-hand note starts one quarter after the silent bar.
        let frame = seconds(LEAD_IN + 0.6);
        run(&mut engine, frame, 500);
        let next = engine.next_event;
        assert_eq!(engine.song.events[next].frame, frame as u64);
        engine.render(1);
        assert!(engine.next_event > next);
    }

    #[test]
    fn a_muted_hand_plays_no_note() {
        let mut engine = playing_engine();
        engine.set_hand_heard(0, false);
        engine.set_hand_heard(1, false);
        assert!(peak(&run(&mut engine, seconds(5.0), 128)) < SILENCE);
        assert!(engine.position() > 4.9, "the song still advances");

        engine.seek(f64::from(LEAD_IN));
        engine.set_hand_heard(1, true);
        assert!(peak(&run(&mut engine, seconds(0.5), 128)) > 0.01);
        assert!(!engine.sounding.is_empty());
        assert!(engine.sounding.iter().all(|s| s.1 == 1));
        engine.set_hand_heard(1, false);
        assert!(engine.sounding.is_empty());
    }

    #[test]
    fn pause_leaves_no_stuck_note() {
        let mut engine = playing_engine();
        run(&mut engine, seconds(LEAD_IN + 1.0), 128);
        assert!(!engine.sounding.is_empty());
        engine.pause();
        let position = engine.position();
        assert!(engine.sounding.is_empty());
        assert_silent(&mut engine);
        assert_eq!(engine.position(), position);
    }

    #[test]
    fn seek_releases_and_plays_the_target_note_once() {
        let mut engine = playing_engine();
        run(&mut engine, seconds(LEAD_IN + 1.0), 128);
        engine.seek(4.8);
        assert!(engine.sounding.is_empty());
        engine.render(1);
        // Bar 2: G4 in the right hand, two notes in the left.
        let mut sounding = engine.sounding.clone();
        sounding.sort_unstable();
        assert_eq!(sounding, [(43, 1), (55, 1), (67, 0)]);
        engine.render(128);
        assert_eq!(engine.sounding.len(), 3);
        engine.pause();
        assert_silent(&mut engine);
    }

    #[test]
    fn the_song_ends_and_restarts() {
        let mut engine = playing_engine();
        run(&mut engine, seconds(41.4), 128);
        assert!(!engine.playing());
        assert!(engine.sounding.is_empty());
        assert!((engine.position() - engine.duration()).abs() < 1e-3);
        engine.play();
        assert_eq!(engine.position(), 0.0);
        assert!(engine.playing());
    }

    /// Not a check: prints the cost of rendering, for the report.
    #[test]
    #[ignore = "timing"]
    fn render_cost() {
        let mut engine = playing_engine();
        engine.pedal(127);
        for key in 36..84 {
            engine.note_on(key, 100);
        }
        let mut worst = std::time::Duration::ZERO;
        for _ in 0..2000 {
            let start = std::time::Instant::now();
            engine.render(128);
            worst = worst.max(start.elapsed());
        }
        println!("worst 128-frame block: {worst:?}");
    }
}
