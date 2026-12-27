use super::*;
use crate::tests::{Song, fur_elise, random_song, right};

/// Pulses of a quarter.
const Q: u32 = 480;

fn glyphs(e: &Engraving) -> impl Iterator<Item = (&Item, Glyph)> {
    e.items.iter().filter_map(|i| match i.shape {
        Shape::Glyph(g) => Some((i, g)),
        _ => None,
    })
}

fn is_head(g: Glyph) -> bool {
    matches!(g, Glyph::HeadBlack | Glyph::HeadHalf | Glyph::HeadWhole)
}

fn accidental_sign(g: Glyph) -> bool {
    matches!(
        g,
        Glyph::Flat | Glyph::Natural | Glyph::Sharp | Glyph::DoubleSharp | Glyph::DoubleFlat
    )
}

/// The lines of the given direction: (x, y, dx, dy, width).
fn lines(e: &Engraving) -> impl Iterator<Item = (&Item, f32, f32, f32)> {
    e.items.iter().filter_map(|i| match i.shape {
        Shape::Line { dx, dy, width } => Some((i, dx, dy, width)),
        _ => None,
    })
}

fn stems(e: &Engraving) -> impl Iterator<Item = (&Item, f32)> {
    lines(e)
        .filter(|l| l.3 == STEM_WIDTH && l.1 == 0.0)
        .map(|l| (l.0, l.2))
}

fn ledgers(e: &Engraving) -> usize {
    lines(e)
        .filter(|l| l.3 == LEDGER_WIDTH && l.2 == 0.0 && l.0.staff.is_some())
        .count()
}

#[test]
fn x_and_seconds_go_both_ways() {
    let mut fast = right(&[(0, Q, 60), (9 * Q, Q, 62)]);
    fast.time = vec![(0, 3, 4)];
    for sheet in [fur_elise().sheet(), random_song(2000).sheet(), fast.sheet()] {
        let engraving = engrave(&sheet);
        let end = sheet.bars.last().unwrap().end;
        let mut previous = f32::MIN;
        let mut t = -2.0f32;
        while t < end + 2.0 {
            let x = engraving.x_at(t);
            assert!(x > previous, "at {t}");
            assert!((engraving.secs_at(x) - t).abs() < 0.001, "at {t}");
            previous = x;
            t += 0.0137;
        }
    }
}

#[test]
fn a_change_of_tempo_inside_a_bar_is_followed() {
    let mut sheet = right(&[(0, Q, 60), (2 * Q, Q, 62)]).sheet();
    // Twice as slow from the second quarter on.
    sheet.bars[0].beats = vec![0.0, 0.5, 1.5, 2.5];
    sheet.bars[0].end = 3.5;
    let engraving = engrave(&sheet);
    let heads: Vec<f32> = glyphs(&engraving)
        .filter(|(_, g)| is_head(*g))
        .map(|(i, _)| i.x)
        .collect();
    assert_eq!(engraving.x_at(0.0), heads[0]);
    assert!((engraving.x_at(1.5) - heads[1]).abs() < 0.01);
}

#[test]
fn nothing_overlaps() {
    let engraving = engrave(&random_song(2000).sheet());
    for staff in [Staff::Treble, Staff::Bass] {
        let signs: Vec<_> = glyphs(&engraving)
            .filter(|(i, g)| {
                i.staff == Some(staff)
                    && (is_head(*g) || accidental_sign(*g) || matches!(g, Glyph::Dot))
            })
            .collect();
        // Above and below the origin.
        let extent = |g: Glyph| match g {
            Glyph::Flat | Glyph::DoubleFlat => (1.75, 0.7),
            Glyph::Sharp | Glyph::Natural => (1.35, 1.35),
            Glyph::Dot => (0.2, 0.2),
            _ => (0.45, 0.45),
        };
        for (n, &(a, ga)) in signs.iter().enumerate() {
            for &(b, gb) in signs[n + 1..].iter().take_while(|s| s.0.x < a.right()) {
                let dx = b.x - a.x;
                let clash = if is_head(ga) && is_head(gb) {
                    // The heads of a second share the stem.
                    dx < 1.0 && (b.y - a.y).abs() < 0.9
                } else {
                    let (up_a, down_a) = extent(ga);
                    let (up_b, down_b) = extent(gb);
                    b.x < a.right() - 0.05
                        && a.y - up_a < b.y + down_b - 0.05
                        && b.y - up_b < a.y + down_a - 0.05
                };
                assert!(
                    !clash,
                    "{ga:?} at ({}, {}) and {gb:?} at ({}, {})",
                    a.x, a.y, b.x, b.y
                );
            }
        }
    }
}

#[test]
fn stems_and_beams_of_fur_elise() {
    let sheet = fur_elise().sheet();
    let engraving = engrave(&sheet);
    let beams: Vec<(&Item, f32)> = engraving
        .items
        .iter()
        .filter_map(|i| match i.shape {
            Shape::Beam { dy, .. } => Some((i, dy)),
            _ => None,
        })
        .collect();
    assert!(!beams.is_empty());
    for (_, dy) in stems(&engraving) {
        assert!(dy.abs() >= BEAMED_STEM - STEM_FOOT - 0.001, "{dy}");
        // The longest: E2 beamed with the G sharp above it.
        assert!(dy.abs() < 8.0, "{dy}");
    }
    for &(beam, dy) in &beams {
        assert!(dy.abs() <= BEAM_RISE + 0.001);
        // Every stem under the beam points to it.
        let Shape::Beam { dx, .. } = beam.shape else {
            unreachable!()
        };
        let under: Vec<_> = stems(&engraving)
            .filter(|(s, _)| {
                s.staff == beam.staff && s.x >= beam.x - 0.01 && s.x <= beam.x + dx + 0.01
            })
            .collect();
        assert!(!under.is_empty());
        assert!(under.iter().all(|s| (s.1 < 0.0) == (under[0].1 < 0.0)));
    }
    // The six sixteenths of bar 1, around the upper half of the treble staff: stems down.
    let bar = &sheet.bars[1];
    let turn: Vec<_> = stems(&engraving)
        .filter(|(s, _)| {
            let t = engraving.secs_at(s.x);
            s.staff == Some(Staff::Treble) && t > bar.start - 0.01 && t < bar.end - 0.01
        })
        .collect();
    assert_eq!(turn.len(), 6);
    assert!(turn.iter().all(|s| s.1 > 0.0));
    // In the bass, A2 to A3 leans upwards: stems down. E2 to G sharp 3: stems up.
    for (number, down) in [(2, true), (3, false)] {
        let bar = &sheet.bars[number];
        let bass: Vec<_> = stems(&engraving)
            .filter(|(s, _)| {
                let t = engraving.secs_at(s.x);
                s.staff == Some(Staff::Bass) && t > bar.start - 0.05 && t < bar.end - 0.05
            })
            .collect();
        assert_eq!(bass.len(), 3, "bar {number}");
        assert!(bass.iter().all(|s| (s.1 > 0.0) == down), "bar {number}");
    }
}

#[test]
fn ledger_lines() {
    let count = |pitch: u8, left: bool| {
        let mut song = Song::default();
        let notes = vec![(0, Q, pitch)];
        if left {
            song.left = notes;
        } else {
            song.right = notes;
        }
        ledgers(&engrave(&song.sheet()))
    };
    assert_eq!(count(40, true), 1); // E2
    assert_eq!(count(36, true), 2); // C2
    assert_eq!(count(60, false), 1); // C4 above
    assert_eq!(count(60, true), 1); // C4 below
    assert_eq!(count(84, false), 2); // C6
    assert_eq!(count(64, false), 0); // E4
}

#[test]
fn a_doubled_pitch_has_one_head() {
    let mut sheet = right(&[(0, Q, 60)]).sheet();
    let event = &mut sheet.bars[0].staves[0][0];
    let mut double = event.heads[0].clone();
    double.id.track_id += 1;
    event.heads.push(double);
    let engraving = engrave(&sheet);
    let heads: Vec<_> = glyphs(&engraving).filter(|(_, g)| is_head(*g)).collect();
    assert_eq!(heads.len(), 1);
    assert_eq!(heads[0].0.note.unwrap().0.track_id, 1);
}

#[test]
fn a_second_sits_on_both_sides_of_the_stem() {
    for (low, high, up) in [(65, 67, true), (76, 77, false)] {
        let engraving = engrave(&right(&[(0, Q, low), (0, Q, high)]).sheet());
        let heads: Vec<_> = glyphs(&engraving).filter(|(_, g)| is_head(*g)).collect();
        let at = |pitch: u8| {
            heads
                .iter()
                .find(|h| h.0.note.unwrap().0.note == pitch)
                .unwrap()
                .0
                .x
        };
        // The upper head is on the right, whichever way the stem goes.
        assert!(at(high) > at(low));
        assert_eq!(stems(&engraving).next().unwrap().1 < 0.0, up);
    }
}

#[test]
fn the_heads_of_a_cluster_stay_apart() {
    // C, C sharp and D.
    let engraving = engrave(&right(&[(0, Q, 72), (0, Q, 73), (0, Q, 74)]).sheet());
    let heads: Vec<&Item> = glyphs(&engraving)
        .filter(|(_, g)| is_head(*g))
        .map(|h| h.0)
        .collect();
    assert_eq!(heads.len(), 3);
    for (i, a) in heads.iter().enumerate() {
        for b in &heads[i + 1..] {
            assert!((a.x - b.x).abs() > 1.0 || (a.y - b.y).abs() > 0.9);
        }
    }
}

#[test]
fn a_tie_crosses_the_bar_line() {
    let engraving = engrave(&right(&[(3 * Q, 2 * Q, 72)]).sheet());
    let tie = engraving
        .items
        .iter()
        .find(|i| matches!(i.shape, Shape::Tie { .. }))
        .unwrap();
    let bar = lines(&engraving).find(|l| l.0.staff.is_none()).unwrap().0;
    assert!(tie.x < bar.x && tie.right() > bar.x);
    // C5 has its stem down: the tie goes above.
    assert!(matches!(tie.shape, Shape::Tie { up: true, .. }));
}

#[test]
fn the_header_follows_the_song() {
    let mut song = right(&[(0, 4 * Q, 65), (4 * Q, 3 * Q, 67)]);
    song.keys = vec![(0, -1, false), (4 * Q, 2, false)];
    song.time = vec![(0, 4, 4), (4 * Q, 3, 4)];
    let engraving = engrave(&song.sheet());
    let first = engraving.header(0.0);
    assert_eq!((first.key, first.time_sig), (-1, (4, 4)));
    let second = engraving.header(2.0);
    assert_eq!((second.key, second.time_sig), (2, (3, 4)));
    assert_eq!(engraving.header(-1.0), first);
    // The change is written in the staff: a natural for the flat, two sharps, the digits.
    let count = |g: Glyph| glyphs(&engraving).filter(|i| i.1 == g).count();
    assert_eq!(
        (
            count(Glyph::Natural),
            count(Glyph::Sharp),
            count(Glyph::Digit(3))
        ),
        (2, 4, 2)
    );
    let (items, width) = second.items();
    assert!(items.iter().all(|i| i.right() <= width));
}

#[test]
fn items_between_misses_nothing() {
    let engraving = engrave(&random_song(2000).sheet());
    let width = engraving.width;
    let mut x = -10.0;
    while x < width + 10.0 {
        for span in [0.0, 1.0, 40.0] {
            let touches = |i: &&Item| i.x <= x + span && i.right() >= x;
            let found: Vec<_> = engraving
                .items_between(x, x + span)
                .iter()
                .filter(touches)
                .collect();
            let all: Vec<_> = engraving.items.iter().filter(touches).collect();
            assert_eq!(found, all, "{x} {span}");
        }
        x += 7.3;
    }
    assert!(engraving.items_between(width + 100.0, width).is_empty());
}

#[test]
fn an_empty_sheet_is_empty() {
    let engraving = engrave(&Song::default().sheet());
    assert!(engraving.items.is_empty());
    assert_eq!(engraving.width, 0.0);
    assert_eq!(engraving.x_at(3.0), 3.0);
    assert_eq!(engraving.secs_at(3.0), 3.0);
}
