//! Nothing moves over the keys: each fills up before its note, and is played when full. On
//! a large window the keyboard is lower and a visualiser stands over it.
//!
//! The visualiser is driven by the notes, never by the sound: the same moment always gives
//! the same picture.

use midi_file::MidiNote;
use neothesia_core::design::studio::text_scale;

use super::ViewFrame;
use crate::gfx::{Color, draw_circle, draw_gradient_rect, draw_rounded_rectangle_corners};
use crate::render::ply::piano_keyboard::{KeyFill, KeyFills};
use crate::scene::play_hud::layout::hud_layout;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// How long before its note a key starts to fill.
pub(super) const FILL_SECS: f32 = 1.2;
/// The opacity of a fill, from empty to full.
const FILL_ALPHA: (f32, f32) = (0.35, 0.85);

/// The visualiser's bars.
const BARS: usize = 84;
/// Its time unit, a sixteenth at a fixed tempo.
const SIXTEENTH: f32 = 0.15;
/// How long a note is still looked at, in units.
const MEMORY: f32 = 14.0;
/// Between the control pill and the visualiser.
const UNDER_PILL: f32 = 12.0;
/// What the notes the player does not play count for.
const OTHERS: f32 = 0.4;
const SPARKS: usize = 5;
/// The least height of a bar, as a share of the area.
const FLOOR: f32 = 0.012;
/// Under this level a bar is left in the plain colour.
const SILENT: f32 = 0.01;
/// The opacity of a bar's foot, as a share of its top's.
const FOOT_ALPHA: f32 = 0.35;

/// How full the key of a note starting at `start` is at `now`, after a note on the same key
/// that ended at `prev_end`: from empty to full over the last [`FILL_SECS`], or over what
/// is left of them once the key is free. `None` while nothing shows.
pub(super) fn fill_amount(now: f32, start: f32, prev_end: f32) -> Option<f32> {
    let from = prev_end.max(start - FILL_SECS).min(start);
    if now >= start || now <= from {
        return None;
    }
    Some(((now - from) / (start - from)).clamp(0.0, 1.0))
}

fn alpha(amount: f32) -> f32 {
    FILL_ALPHA.0 + (FILL_ALPHA.1 - FILL_ALPHA.0) * amount
}

/// What each key shows. A key with a note sounding stays full while it is the player's to
/// press (in Wait mode: while the song waits for it) and shows nothing of the next one.
pub(super) fn fills(frame: &ViewFrame) -> KeyFills {
    let (song, now) = (frame.song, frame.time());
    let mut sounding: [Option<&MidiNote>; 128] = [None; 128];
    let mut next: [Option<&MidiNote>; 128] = [None; 128];
    let mut ended = [f32::MIN; 128];
    // A note that ended longer ago than a fill lasts changes nothing.
    for note in song.drawn_notes_near(now - FILL_SECS, now + FILL_SECS) {
        let key = usize::from(note.note.min(127));
        let start = note.start.as_secs_f32();
        let end = start + note.duration.as_secs_f32();
        if end <= now {
            ended[key] = ended[key].max(end);
        } else if start <= now {
            // Of two sounding at once, the player's.
            if sounding[key].is_none_or(|_| song.is_bright(note)) {
                sounding[key] = Some(note);
            }
        } else if start < now + FILL_SECS && next[key].is_none_or(|n| note.start < n.start) {
            next[key] = Some(note);
        }
    }

    let fill = |note: &MidiNote, amount: f32| {
        let look = song.look_of(note);
        KeyFill {
            amount,
            alpha: alpha(amount) * song.opacity_of(note),
            colour: look.fill,
            outline: look.hollow,
        }
    };
    std::array::from_fn(|key| {
        let waited = frame.waiting.contains(&(key as u8));
        match (sounding[key], next[key]) {
            (Some(note), _) if waited || (!frame.wait_mode && song.is_bright(note)) => {
                Some(fill(note, 1.0))
            }
            (Some(_), _) => None,
            (None, Some(note)) => {
                fill_amount(now, note.start.as_secs_f32(), ended[key]).map(|a| fill(note, a))
            }
            (None, None) => None,
        }
    })
}

/// A note as the visualiser takes it.
#[derive(Clone, Copy, Debug, PartialEq)]
struct VNote {
    start: f32,
    secs: f32,
    pitch: u8,
    /// The middle of its key, from the left of the keyboard.
    x: f32,
    strength: f32,
    colour: [u8; 3],
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bar {
    /// Shares of the area's height.
    height: f32,
    alpha: f32,
    /// The colour of the note that weighs most here; `None` when nothing does.
    colour: Option<[u8; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spark {
    /// From the left of the keyboard.
    x: f32,
    /// A share of the area's height from its top.
    y: f32,
    r: f32,
    alpha: f32,
    colour: [u8; 3],
}

/// A number from 0 to 1 that only depends on the note and the spark.
fn hash(start: f32, pitch: u8, spark: usize) -> f32 {
    let r =
        (start / SIXTEENTH * 12.9 + f32::from(pitch) * 7.7 + spark as f32 * 41.3).sin() * 43758.5;
    r - r.floor()
}

/// The bars and sparks at `now`, over a keyboard `width` wide with white keys `key_w` wide.
/// `wobble` is the clock of the bars' trembling; without one (reduced motion) the bars hold
/// still and there are no sparks.
fn visualise(
    notes: impl Iterator<Item = VNote>,
    now: f32,
    wobble: Option<f32>,
    width: f32,
    key_w: f32,
) -> (Vec<Bar>, Vec<Spark>) {
    let bar_w = width / BARS as f32;
    let key_w = key_w.max(1.0);
    let mut sum = [0.0f32; BARS];
    let mut most = [(0.0f32, [0u8; 3]); BARS];
    let mut sparks = Vec::new();
    for n in notes {
        // Seconds into units: since the note started, and its length.
        let since = (now - n.start) / SIXTEENTH;
        let length = n.secs / SIXTEENTH;
        if since <= 0.0 || since >= length + MEMORY {
            continue;
        }
        let held = since.min(length);
        let age = (since - length).max(0.0);
        let a = (held * 5.0).min(1.0) * (-age * 0.34).exp() * n.strength;
        for (i, (sum, most)) in sum.iter_mut().zip(&mut most).enumerate() {
            let d = ((i as f32 + 0.5) * bar_w - n.x) / key_w;
            let e = a * ((-d * d / 1.1).exp() + 0.3 * (-d * d / 16.0).exp());
            *sum += e;
            if e > most.0 {
                *most = (e, n.colour);
            }
        }
        if wobble.is_none() {
            continue;
        }
        for j in 0..SPARKS {
            let u = hash(n.start, n.pitch, j);
            let life = since / (4.0 + u * 9.0 + j as f32);
            if life > 0.0 && life < 1.0 {
                sparks.push(Spark {
                    x: n.x
                        + (u - 0.5) * key_w * 3.0 * life
                        + (life * 5.0 + j as f32).sin() * key_w * 0.3,
                    y: 1.0 - life * (0.5 + u * 0.5),
                    r: (key_w * 0.07).max(1.1) * (1.0 + u),
                    alpha: (1.0 - life) * 0.9 * n.strength,
                    colour: n.colour,
                });
            }
        }
    }
    let t = wobble.map(|secs| secs / SIXTEENTH);
    let bars = (0..BARS)
        .map(|i| {
            let both = sum[i];
            let v = 1.0 - (-both * 1.05).exp();
            let k = i as f32;
            let (wob, idle) = t.map_or((0.82, 0.02), |t| {
                (
                    0.82 + 0.18 * (t * 2.6 + k * 1.7).sin() * (t * 1.1 + k * 0.6).cos(),
                    0.02 + 0.014 * (t * 0.9 + k * 0.35).sin(),
                )
            });
            Bar {
                height: (idle + v * 0.84 * wob).clamp(FLOOR, 1.0),
                alpha: 0.3 + 0.7 * (v * 1.5).min(1.0),
                colour: (both >= SILENT).then_some(most[i].1),
            }
        })
        .collect();
    (bars, sparks)
}

/// The width of a white key of the keyboard.
fn white_width(frame: &ViewFrame) -> f32 {
    frame
        .keys
        .iter()
        .find(|k| !k.sharp)
        .map_or(frame.keyboard.w / 52.0, |k| k.w)
}

/// The room over the keys `kb`, down from the control pill at this text scale.
fn visualiser_area(kb: Rect, (w, h): (f32, f32), text_scale: f32) -> Rect {
    let top = hud_layout(w, h, h, text_scale).pill.bottom() + UNDER_PILL;
    Rect::new(kb.x, top, kb.w, (kb.y - top).max(0.0))
}

fn draw_visualiser(frame: &ViewFrame) {
    let (kb, song, now) = (frame.keyboard, frame.song, frame.time());
    let area = visualiser_area(kb, frame.canvas, text_scale());
    // Only what still shows is looked up.
    let memory = MEMORY * SIXTEENTH;
    let notes = song.drawn_notes_near(now - memory, now).filter_map(|n| {
        let (start, secs) = (n.start.as_secs_f32(), n.duration.as_secs_f32());
        if start >= now || now >= start + secs + memory {
            return None;
        }
        let key = frame.key(n.note)?;
        let own = song.is_bright(n) && song.hand_of(n).is_some();
        Some(VNote {
            start,
            secs,
            pitch: n.note,
            x: key.x + key.w / 2.0 - kb.x,
            strength: if own { 1.0 } else { OTHERS },
            colour: song.look_of(n).fill,
        })
    });
    let wobble = (!frame.reduce_motion).then_some(frame.wobble_secs);
    let (bars, sparks) = visualise(notes, now, wobble, kb.w, white_width(frame));

    let bar_w = kb.w / BARS as f32;
    let plain = c(theme().border);
    let colour_of = |[r, g, b]: [u8; 3]| Color::from_rgba(r, g, b, 255);
    for (i, bar) in bars.iter().enumerate() {
        let h = area.h * bar.height;
        let (x, w) = (area.x + i as f32 * bar_w + bar_w * 0.16, bar_w * 0.68);
        let top = area.bottom() - h;
        let colour = bar.colour.map_or(plain, colour_of);
        // Brighter towards the top of the area, wherever the bar ends.
        let at = |y: f32| {
            let down = ((y - (area.y + area.h * 0.12)) / (area.h * 0.88).max(1.0)).clamp(0.0, 1.0);
            let shade = bar.colour.map_or(1.0, |_| 1.0 - (1.0 - FOOT_ALPHA) * down);
            Color {
                a: bar.alpha * shade,
                ..colour
            }
        };
        let cap = (w / 2.0).min(h);
        let (body, bottom) = (top + cap, area.bottom() - 1.0);
        draw_rounded_rectangle_corners(x, top, w, cap, [cap, cap, 0.0, 0.0], at(top));
        draw_gradient_rect(Rect::new(x, body, w, bottom - body), at(body), at(bottom));
    }
    for s in sparks {
        let colour = colour_of(s.colour);
        draw_circle(
            area.x + s.x,
            area.y + area.h * s.y,
            s.r,
            Color {
                a: s.alpha,
                ..colour
            },
        );
    }
}

pub(super) fn render(frame: &ViewFrame) {
    if frame.large {
        draw_visualiser(frame);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::coach::bars::BarMap;
    use crate::render::ply::PlyWaterfallRenderer;
    use crate::render::ply::piano_keyboard::PianoKeyboardRenderer;
    use neothesia_core::config::Config;

    fn v(start: f32, secs: f32, pitch: u8, x: f32, strength: f32) -> VNote {
        VNote {
            start,
            secs,
            pitch,
            x,
            strength,
            colour: [pitch, 0, 0],
        }
    }

    /// One track of notes `(pitch, start tick, length)`, 480 ticks to a quarter of 0.5 s.
    fn renderer(notes: &[(u8, u32, u32)]) -> PlyWaterfallRenderer {
        let mut events: Vec<(u32, bool, u8)> = Vec::new();
        for &(pitch, start, len) in notes {
            events.push((start, true, pitch));
            events.push((start + len, false, pitch));
        }
        events.sort_by_key(|e| (e.0, e.1));
        let mut t = Vec::new();
        let mut at = 0;
        for (tick, on, pitch) in events {
            let mut v = tick - at;
            let mut delta = vec![(v & 0x7F) as u8];
            while v > 0x7F {
                v >>= 7;
                delta.insert(0, (v & 0x7F) as u8 | 0x80);
            }
            t.extend(delta);
            t.extend([if on { 0x90 } else { 0x80 }, pitch, 80]);
            at = tick;
        }
        t.extend([0, 0xFF, 0x2F, 0]);
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xE0]);
        bytes.extend(b"MTrk");
        bytes.extend((t.len() as u32).to_be_bytes());
        bytes.extend(t);
        let file = midi_file::MidiFile::from_bytes("Keys", &bytes).unwrap();
        let config = Config::for_tests();
        let mut song = PlyWaterfallRenderer::new();
        song.initialize(&file.tracks, &[], &[], &config, &layout());
        song
    }

    fn layout() -> piano_layout::KeyboardLayout {
        piano_layout::KeyboardLayout::from_range(
            piano_layout::Sizing::new(40.0, 120.0),
            piano_layout::KeyboardRange::new(Config::for_tests().piano_range()),
        )
    }

    fn fills_at(
        song: &mut PlyWaterfallRenderer,
        time: f32,
        wait_mode: bool,
        waiting: &[u8],
    ) -> KeyFills {
        song.update(time);
        fills(&ViewFrame {
            song,
            canvas: (1920.0, 1080.0),
            keyboard: Rect::new(48.0, 671.0, 1824.0, 389.0),
            keys: &[],
            bars: &BarMap::from_file(&midi_file::MidiFile::from_bytes("e", EMPTY).unwrap()),
            sheet: None,
            reduce_motion: false,
            range: None,
            large: true,
            waiting,
            wait_mode,
            wobble_secs: time,
        })
    }

    const EMPTY: &[u8] = b"MThd\0\0\0\x06\0\x01\0\x01\x01\xE0MTrk\0\0\0\x04\0\xFF\x2F\0";

    #[test]
    fn a_key_stays_full_until_the_player_presses_it() {
        // The player's C from 2 s to 3 s, and the game's E at the same time.
        let mut song = renderer(&[(60, 1920, 960), (64, 1920, 960)]);
        song.set_dimmed_notes(Some(Box::new(|n: &MidiNote| n.note == 64)));
        let mut keys = PianoKeyboardRenderer::new(layout(), &Config::for_tests());

        // Coming: partly full, the key at rest.
        let coming = fills_at(&mut song, 1.4, false, &[])[60];
        let (anim, fill) = keys.key_look(60, coming);
        assert_eq!(anim, 0.0);
        assert!(fill.is_some_and(|f| (f.amount - 0.5).abs() < 0.01));

        // Sounding, the game playing both, not pressed: the player's stays full, the
        // accompaniment is pressed.
        keys.handle_song_note(60, 80);
        keys.handle_song_note(64, 80);
        let now = fills_at(&mut song, 2.5, false, &[]);
        let (anim, fill) = keys.key_look(60, now[60]);
        assert_eq!(anim, 0.0);
        assert_eq!(fill.map(|f| f.amount), Some(1.0));
        assert_eq!(now[64], None);
        assert_eq!(keys.key_look(64, now[64]), (1.0, None));

        // Awaited, in Wait mode with both hands: the same.
        let waited = fills_at(&mut song, 2.001, true, &[60]);
        let (anim, fill) = keys.key_look(60, waited[60]);
        assert_eq!((anim, fill.map(|f| f.amount)), (0.0, Some(1.0)));

        // Pressed by the player, on MIDI: the key looks pressed.
        keys.handle_note_event(60, 90);
        assert_eq!(keys.key_look(60, now[60]), (1.0, None));
        // The game letting go does not lift the player's key.
        keys.handle_song_note(60, 0);
        assert_eq!(keys.key_look(60, None), (1.0, None));
    }

    #[test]
    fn a_long_held_note_is_still_found_far_from_its_start() {
        // A note held for a minute under a row of short ones.
        let mut notes = vec![(40u8, 0u32, 57_600u32)];
        notes.extend((0..100).map(|i| (60 + (i % 5) as u8, i * 480, 240)));
        let mut song = renderer(&notes);
        let filled = fills_at(&mut song, 45.0, false, &[]);
        assert_eq!(filled[40].map(|f| f.amount), Some(1.0));
        assert!(song.drawn_notes_near(45.0, 45.0).any(|n| n.note == 40));
        // Without it, the search starts close to the time asked for.
        let song = renderer(&notes[1..]);
        let near = song.drawn_notes_near(45.0, 46.2).count();
        assert!((2..=4).contains(&near), "{near}");
    }

    #[test]
    fn the_pitches_follow_the_hidden_tracks() {
        let mut song = renderer(&[(40, 0, 480), (90, 480, 480)]);
        assert_eq!(song.pitch_range(), Some((40, 90)));
        song.set_hidden_tracks(vec![0]);
        assert_eq!(song.pitch_range(), None);
    }

    #[test]
    fn the_visualiser_starts_under_the_control_pill() {
        let kb = Rect::new(36.0, 671.0, 1368.0, 389.0);
        for (w, scale) in [(1440.0, 1.3), (1440.0, 1.0), (1920.0, 1.0), (2560.0, 1.15)] {
            let area = visualiser_area(kb, (w, 1080.0), scale);
            let pill = hud_layout(w, 1080.0, 1080.0, scale).pill;
            assert!(area.y >= pill.bottom(), "{w} {scale}: {}", area.y);
            assert_eq!(area.bottom(), kb.y);
        }
        assert_eq!(visualiser_area(kb, (1920.0, 1080.0), 1.0).y, 184.0);
    }

    #[test]
    fn a_key_fills_over_the_last_second_and_a_bit() {
        let none = f32::MIN;
        assert_eq!(fill_amount(0.0, 5.0, none), None);
        assert_eq!(fill_amount(3.8, 5.0, none), None, "not yet");
        assert!((fill_amount(4.4, 5.0, none).unwrap() - 0.5).abs() < 1e-5);
        assert!(fill_amount(4.999, 5.0, none).unwrap() > 0.99);
        assert_eq!(fill_amount(5.0, 5.0, none), None, "it sounds");
        assert_eq!(alpha(0.0), 0.35);
        assert_eq!(alpha(1.0), 0.85);
    }

    #[test]
    fn a_repeated_note_empties_and_fills_again() {
        // The note before ended 0.2 s ahead of this one.
        assert_eq!(fill_amount(4.8, 5.0, 4.8), None);
        assert!((fill_amount(4.9, 5.0, 4.8).unwrap() - 0.5).abs() < 1e-4);
        // Long before, it changes nothing.
        assert_eq!(fill_amount(4.4, 5.0, 1.0), fill_amount(4.4, 5.0, f32::MIN));
        // Touching or overlapping notes never give a strange amount.
        assert_eq!(fill_amount(4.9, 5.0, 5.0), None);
        assert_eq!(fill_amount(4.9, 5.0, 6.0), None);
    }

    fn song() -> [VNote; 3] {
        [
            v(0.0, 0.5, 60, 700.0, 1.0),
            v(0.3, 2.0, 40, 250.0, 0.4),
            v(9.0, 1.0, 72, 1100.0, 1.0),
        ]
    }

    #[test]
    fn the_same_moment_gives_the_same_picture() {
        let at = |now, wobble| visualise(song().into_iter(), now, wobble, 1824.0, 35.0);
        assert_eq!(at(0.6, Some(0.6)), at(0.6, Some(0.6)));
        assert_ne!(at(0.6, Some(0.6)).0, at(0.6, Some(1.6)).0, "it wobbles");
        // Held time: the levels stay, only the wobble goes on.
        assert_eq!(at(0.6, Some(1.6)).1, at(0.6, Some(0.6)).1);
    }

    #[test]
    fn bars_and_sparks_stay_in_bounds() {
        for now in [-3.0, 0.0, 0.01, 0.6, 2.0, 5.0, 9.4, 1.0e5] {
            for wobble in [None, Some(now), Some(now + 12.3)] {
                let (bars, sparks) = visualise(song().into_iter(), now, wobble, 1824.0, 35.0);
                assert_eq!(bars.len(), BARS);
                for b in &bars {
                    assert!((FLOOR..=1.0).contains(&b.height), "{now}: {}", b.height);
                    assert!((0.3..=1.0).contains(&b.alpha), "{now}: {}", b.alpha);
                }
                assert!(sparks.len() <= SPARKS * 3);
                for s in &sparks {
                    assert!((0.0..=1.0).contains(&s.y), "{now}: {}", s.y);
                    assert!((0.0..=1.0).contains(&s.alpha) && s.r > 0.0 && s.x.is_finite());
                }
                if wobble.is_none() {
                    assert!(sparks.is_empty());
                }
            }
        }
    }

    #[test]
    fn a_bar_takes_the_colour_of_the_strongest_note_and_the_players_weigh_more() {
        let notes = [v(0.0, 2.0, 60, 500.0, 1.0), v(0.0, 2.0, 62, 1300.0, 0.4)];
        let (bars, _) = visualise(notes.into_iter(), 1.0, None, 1824.0, 35.0);
        let at = |x: f32| bars[(x / (1824.0 / BARS as f32)) as usize];
        assert_eq!(at(500.0).colour, Some([60, 0, 0]));
        assert_eq!(at(1300.0).colour, Some([62, 0, 0]));
        assert!(at(500.0).height > at(1300.0).height);
        assert_eq!(at(1800.0).colour, None);
    }

    #[test]
    fn no_notes_and_one_note_draw_nothing_odd() {
        let (bars, sparks) = visualise(std::iter::empty(), 0.0, Some(0.0), 0.0, 0.0);
        assert_eq!((bars.len(), sparks.len()), (BARS, 0));
        assert!(
            bars.iter()
                .all(|b| b.height.is_finite() && b.colour.is_none())
        );
        let one = [v(0.0, 0.0, 60, 0.0, 1.0)];
        let (bars, _) = visualise(one.into_iter(), 0.05, Some(0.05), 0.0, 0.0);
        assert!(bars.iter().all(|b| b.height.is_finite()));
    }
}
