//! The note map in the timeline: where each hand's notes are over the whole song, one lane per
//! hand, low pitches on the left. The builder is pure; [`super::timeline`] draws the result.

use std::sync::Arc;

use midi_file::{Hand, HandMap, MidiTrack};

/// The width of a lane and the gap between the two.
pub const LANE_W: f32 = 16.0;
pub const LANE_GAP: f32 = 4.0;
/// The height of a row of the map.
pub const ROW_H: f32 = 2.0;
/// A lane is this many 1 px columns wide, and a note fills this many of them.
const COLUMNS: u32 = LANE_W as u32;
const NOTE_COLUMNS: u32 = 3;
/// A hand's notes are spread over at least this many semitones.
const MIN_RANGE: f32 = 12.0;

/// What the scene hands over for the map: the song's notes, their hands and the hands in play.
#[derive(Clone, Copy)]
pub struct MapSource<'a> {
    pub tracks: &'a [MidiTrack],
    pub hands: &'a Arc<HandMap>,
    pub active: crate::course::Hands,
}

impl MapSource<'_> {
    /// Does the player play this hand?
    pub fn plays(&self, hand: Hand) -> bool {
        match self.active {
            crate::course::Hands::Left => hand == Hand::Left,
            crate::course::Hands::Right => hand == Hand::Right,
            crate::course::Hands::Both => true,
        }
    }

    /// The hands' notes; accompaniment and drums have no hand and are left out.
    pub fn notes(&self) -> Vec<MapNote> {
        self.tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .filter_map(|n| {
                Some(MapNote {
                    hand: self.hands.hand_of(n)?,
                    pitch: n.note,
                    start: n.start.as_secs_f32(),
                    end: n.end.as_secs_f32(),
                })
            })
            .collect()
    }
}

/// A note of one hand, in song seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapNote {
    pub hand: Hand,
    pub pitch: u8,
    pub start: f32,
    pub end: f32,
}

/// A filled rectangle of a lane: columns from the lane's left, rows from the bottom (the
/// start of the song).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MapRect {
    pub hand: Hand,
    pub col: u8,
    pub width: u8,
    pub row: u32,
    pub rows: u32,
}

/// Rectangles that never overlap, so their opacity never adds up.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NoteMap {
    pub rects: Vec<MapRect>,
    /// Which lanes have notes: left, right.
    pub lanes: [bool; 2],
}

/// The x of a hand's lane from the left of the timeline.
pub fn lane_x(hand: Hand) -> f32 {
    match hand {
        Hand::Left => 0.0,
        Hand::Right => LANE_W + LANE_GAP,
    }
}

impl NoteMap {
    /// The left and right edge of the lanes shown, from the left of the timeline; both lanes
    /// when there is no note.
    pub fn extent(&self) -> (f32, f32) {
        let [left, right] = self.lanes;
        let from = if right && !left {
            lane_x(Hand::Right)
        } else {
            0.0
        };
        let to = if left && !right {
            LANE_W
        } else {
            lane_x(Hand::Right) + LANE_W
        };
        (from, to)
    }
}

/// The map of `notes` for a song of `song_len` seconds drawn `height` px high.
pub fn build(notes: &[MapNote], song_len: f32, height: f32) -> NoteMap {
    let mut map = NoteMap::default();
    let rows = (height / ROW_H).max(0.0) as usize;
    if rows == 0 || song_len <= 0.0 {
        return map;
    }
    // Rows per second: the same scale as the playhead over the whole height.
    let per_sec = height / ROW_H / song_len;
    for (lane, hand) in [Hand::Left, Hand::Right].into_iter().enumerate() {
        let mine = || {
            notes
                .iter()
                .filter(move |n| n.hand == hand && n.start < song_len)
        };
        let Some((low, high)) = mine().fold(None, |range: Option<(u8, u8)>, n| {
            let (lo, hi) = range.unwrap_or((n.pitch, n.pitch));
            Some((lo.min(n.pitch), hi.max(n.pitch)))
        }) else {
            continue;
        };
        map.lanes[lane] = true;
        let span = f32::from(high - low);
        let range = span.max(MIN_RANGE);
        let lowest = f32::from(low) - (range - span) / 2.0;
        let mut grid = vec![0u16; rows];
        for n in mine() {
            let p = ((f32::from(n.pitch) - lowest) / range).clamp(0.0, 1.0);
            let col = (p * (COLUMNS - NOTE_COLUMNS) as f32).round() as u32;
            let first = ((n.start.max(0.0) * per_sec) as usize).min(rows - 1);
            let last = ((n.end * per_sec).ceil() as usize).min(rows).max(first + 1);
            // A long note leaves its last row empty, so repeated notes stay apart.
            let filled = (last - first - 1).max(1);
            for row in &mut grid[first..first + filled] {
                *row |= ((1u16 << NOTE_COLUMNS) - 1) << col;
            }
        }
        merge(&grid, hand, &mut map.rects);
    }
    map
}

/// The runs of set bits of a row, as (first column, width).
fn runs(mask: u16) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    let mut col = 0;
    while col < COLUMNS {
        let width = (u32::from(mask) >> col).trailing_ones();
        if width > 0 {
            out.push((col as u8, width as u8));
        }
        col += width + 1;
    }
    out
}

/// Turn equal runs of neighbouring rows into one rectangle each.
fn merge(grid: &[u16], hand: Hand, rects: &mut Vec<MapRect>) {
    // (column, width, first row) of the rectangles still growing.
    let mut open: Vec<(u8, u8, u32)> = Vec::new();
    for row in 0..=grid.len() {
        let here = runs(grid.get(row).copied().unwrap_or(0));
        open.retain(|&(col, width, from)| {
            let goes_on = here.contains(&(col, width));
            if !goes_on {
                rects.push(MapRect {
                    hand,
                    col,
                    width,
                    row: from,
                    rows: row as u32 - from,
                });
            }
            goes_on
        });
        for (col, width) in here {
            if !open.iter().any(|o| (o.0, o.1) == (col, width)) {
                open.push((col, width, row as u32));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(hand: Hand, pitch: u8, start: f32, end: f32) -> MapNote {
        MapNote {
            hand,
            pitch,
            start,
            end,
        }
    }

    fn rect(hand: Hand, col: u8, width: u8, row: u32, rows: u32) -> MapRect {
        MapRect {
            hand,
            col,
            width,
            row,
            rows,
        }
    }

    /// The cells covered, with how many rectangles cover each.
    fn cells(map: &NoteMap) -> std::collections::HashMap<(bool, u8, u32), u32> {
        let mut out = std::collections::HashMap::new();
        for r in &map.rects {
            for col in r.col..r.col + r.width {
                for row in r.row..r.row + r.rows {
                    *out.entry((r.hand == Hand::Left, col, row)).or_insert(0) += 1;
                }
            }
        }
        out
    }

    /// 100 s over 200 px: 100 rows of one second each.
    const LEN: f32 = 100.0;
    const H: f32 = 200.0;

    #[test]
    fn a_note_fills_three_columns_and_the_rows_it_spans() {
        let map = build(
            &[
                note(Hand::Right, 60, 10.0, 15.0),
                note(Hand::Right, 72, 20.0, 20.5),
            ],
            LEN,
            H,
        );
        assert_eq!(map.lanes, [false, true]);
        // Five rows leave the last empty; a note shorter than a row fills one. The lowest
        // pitch is at the left edge, the highest at the right.
        assert_eq!(
            map.rects,
            [
                rect(Hand::Right, 0, 3, 10, 4),
                rect(Hand::Right, 13, 3, 20, 1),
            ]
        );
        assert_eq!(map.extent(), (20.0, 36.0));
    }

    #[test]
    fn repeated_notes_stay_apart() {
        let notes: Vec<MapNote> = (0..3)
            .map(|i| note(Hand::Left, 48, i as f32 * 4.0, i as f32 * 4.0 + 4.0))
            .collect();
        let map = build(&notes, LEN, H);
        let rows: Vec<(u32, u32)> = map.rects.iter().map(|r| (r.row, r.rows)).collect();
        assert_eq!(rows, [(0, 3), (4, 3), (8, 3)]);
        assert_eq!(map.lanes, [true, false]);
        assert_eq!(map.extent(), (0.0, 16.0));
        // A single pitch sits in the middle of at least an octave.
        assert!(map.rects.iter().all(|r| r.col == 7));
    }

    #[test]
    fn each_hand_is_scaled_to_its_own_range() {
        let map = build(
            &[
                note(Hand::Left, 36, 0.0, 1.0),
                note(Hand::Left, 60, 2.0, 3.0),
                note(Hand::Right, 72, 0.0, 1.0),
                note(Hand::Right, 75, 2.0, 3.0),
            ],
            LEN,
            H,
        );
        let cols: Vec<(Hand, u8)> = map.rects.iter().map(|r| (r.hand, r.col)).collect();
        // Three semitones use a quarter of an octave around the middle.
        assert_eq!(
            cols,
            [
                (Hand::Left, 0),
                (Hand::Left, 13),
                (Hand::Right, 5),
                (Hand::Right, 8),
            ]
        );
        assert_eq!(map.extent(), (0.0, 36.0));
    }

    #[test]
    fn overlapping_notes_never_cover_a_cell_twice_and_the_count_is_bounded() {
        let notes: Vec<MapNote> = (0..5000)
            .map(|i| {
                let at = (i % 977) as f32 * 0.1;
                let hand = if i % 2 == 0 { Hand::Left } else { Hand::Right };
                note(hand, 36 + (i * 7 % 49) as u8, at, at + (i % 13) as f32)
            })
            .collect();
        let map = build(&notes, LEN, H);
        assert!(cells(&map).values().all(|&n| n == 1), "no overlap");
        // At most four runs a row (three filled, one empty) in each lane.
        assert!(map.rects.len() <= 2 * 100 * 4, "{}", map.rects.len());
        assert!(
            map.rects
                .iter()
                .all(|r| u32::from(r.col + r.width) <= COLUMNS && r.row + r.rows <= 100)
        );
        // More notes, a fuller lane.
        let few = build(&notes[..20], LEN, H);
        assert!(cells(&few).len() < cells(&map).len());
    }

    #[test]
    fn no_room_no_length_or_no_note_is_an_empty_map() {
        let notes = [note(Hand::Right, 60, 0.0, 1.0)];
        assert_eq!(build(&notes, LEN, 1.0), NoteMap::default());
        assert_eq!(build(&notes, 0.0, H), NoteMap::default());
        assert_eq!(build(&[], LEN, H), NoteMap::default());
        assert_eq!(NoteMap::default().extent(), (0.0, 36.0));
        // A note past the end of the song is not drawn; one ending past it stops at the top.
        let map = build(
            &[
                note(Hand::Right, 60, 120.0, 121.0),
                note(Hand::Right, 60, 99.5, 130.0),
            ],
            LEN,
            H,
        );
        assert_eq!(map.rects, [rect(Hand::Right, 7, 3, 99, 1)]);
    }
}
