//! The engraved staff of a song, built away from the interface thread.
//!
//! [`SheetLayout`] is the engraving with everything the drawing needs about each item worked
//! out once: the note it belongs to, when it is over and which way a head's stem goes.
//! [`SheetLoader`] builds it on a thread of its own; a result made for hands or hidden
//! tracks that are no longer wanted is dropped.

use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};

use midi_file::{HandMap, MidiFile, MidiNote};
use sheet_model::NoteId;
use sheet_model::engrave::{Engraving, Glyph, Header, Item, Shape, engrave};

/// How far before an item a head may start and still be part of it (a stem, a flag).
const HEAD_REACH: f32 = 1.3;

/// What the drawing needs to know about one item of the engraving.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemInfo {
    /// The note a head, accidental, dot or tie belongs to, in [`SheetLayout::notes`].
    pub note: Option<u32>,
    /// The item is past once the song is here, in seconds.
    pub end_secs: f32,
    /// Which way the stem of a head goes; heads without a stem count as up.
    pub stem_up: bool,
}

pub struct SheetLayout {
    pub engraving: Engraving,
    /// 0 to 1: how well the file sits on the grid.
    pub fit: f32,
    /// The widest clefs, key and time signature of the song, in staff spaces.
    pub header_w: f32,
    /// One for each item of the engraving.
    pub info: Vec<ItemInfo>,
    pub notes: Vec<MidiNote>,
}

pub fn is_head(shape: Shape) -> bool {
    matches!(
        shape,
        Shape::Glyph(Glyph::HeadBlack | Glyph::HeadHalf | Glyph::HeadWhole)
    )
}

impl SheetLayout {
    /// Engrave `file` as `hands` play it, without the `hidden` tracks. `None` when there is
    /// nothing to write (no notes, or drums only).
    pub fn build(file: &MidiFile, hands: &HandMap, hidden: &[usize]) -> Option<Self> {
        let mut file = file.clone();
        if !hidden.is_empty() {
            file.tracks = file
                .tracks
                .iter()
                .filter(|t| !hidden.contains(&t.track_id))
                .cloned()
                .collect::<Vec<_>>()
                .into();
        }
        let sheet = sheet_model::build(&file, hands);
        let engraving = engrave(&sheet);
        if engraving.items.is_empty() || sheet.bars.is_empty() {
            return None;
        }

        let by_id: HashMap<NoteId, &MidiNote> = file
            .tracks
            .iter()
            .flat_map(|t| t.notes.iter())
            .map(|n| {
                let id = NoteId {
                    track_id: n.track_id,
                    start: n.start,
                    note: n.note,
                    channel: n.channel,
                };
                (id, n)
            })
            .collect();

        let header_w = sheet
            .bars
            .iter()
            .map(|b| (b.key, b.time_sig))
            .collect::<std::collections::HashSet<_>>()
            .into_iter()
            .map(|(key, time_sig)| {
                let header = Header {
                    key,
                    time_sig,
                    bass_top: engraving.bass_top,
                };
                header.items().1
            })
            .fold(0.0f32, f32::max);

        let mut notes: Vec<MidiNote> = Vec::new();
        let mut index: HashMap<NoteId, u32> = HashMap::new();
        let mut info: Vec<ItemInfo> = Vec::with_capacity(engraving.items.len());
        for item in &engraving.items {
            let note = item.note.and_then(|(id, _)| {
                let found = by_id.get(&id)?;
                Some(*index.entry(id).or_insert_with(|| {
                    notes.push((*found).clone());
                    notes.len() as u32 - 1
                }))
            });
            info.push(ItemInfo {
                note,
                end_secs: 0.0,
                stem_up: true,
            });
        }
        let end_of = |n: &MidiNote| (n.start + n.duration).as_secs_f32();
        for (i, item) in engraving.items.iter().enumerate() {
            info[i].end_secs = match info[i].note {
                Some(n) => end_of(&notes[n as usize]),
                // Stems, beams, flags and rests last as long as the notes under them.
                None => heads_near(&engraving.items, item)
                    .filter_map(|k| info[k].note)
                    .map(|n| end_of(&notes[n as usize]))
                    .reduce(f32::max)
                    .unwrap_or_else(|| engraving.secs_at(item.right())),
            };
            if is_head(item.shape) {
                info[i].stem_up = stem_up(&engraving.items, item);
            }
        }

        Some(Self {
            fit: sheet.fit,
            header_w,
            info,
            notes,
            engraving,
        })
    }
}

/// The heads of the same staff under `item`, which is not one of them. Bar lines have none.
fn heads_near<'a>(items: &'a [Item], item: &'a Item) -> impl Iterator<Item = usize> + 'a {
    let from = items.partition_point(|h| h.x < item.x - HEAD_REACH);
    let to = items.partition_point(|h| h.x <= item.right() + 0.1);
    (from..to.max(from))
        .filter(move |&k| item.staff.is_some() && items[k].staff == item.staff)
        .filter(move |&k| is_head(items[k].shape))
}

/// Whether the stem that passes by `head` goes up from it.
fn stem_up(items: &[Item], head: &Item) -> bool {
    let from = items.partition_point(|s| s.x < head.x - 0.2);
    items[from..]
        .iter()
        .take_while(|s| s.x <= head.x + HEAD_REACH)
        .filter(|s| s.staff == head.staff)
        .find_map(|s| match s.shape {
            Shape::Line { dx, dy, .. }
                if dx == 0.0
                    && head.y >= s.y.min(s.y + dy) - 0.5
                    && head.y <= s.y.max(s.y + dy) + 0.5 =>
            {
                Some(dy < 0.0)
            }
            _ => None,
        })
        .unwrap_or(true)
}

/// What a layout was built for, besides the song of the scene.
struct Key {
    hands: Arc<HandMap>,
    hidden: Vec<usize>,
}

type Built = (u64, Option<SheetLayout>);

/// Builds the layouts of one song, the last wanted one winning.
pub struct SheetLoader {
    generation: u64,
    key: Option<Key>,
    ready: Option<SheetLayout>,
    /// The result of the last request has come in, even if empty.
    #[cfg(test)]
    received: bool,
    tx: Sender<Built>,
    rx: Receiver<Built>,
}

impl Default for SheetLoader {
    fn default() -> Self {
        let (tx, rx) = channel();
        Self {
            generation: 0,
            key: None,
            ready: None,
            #[cfg(test)]
            received: false,
            tx,
            rx,
        }
    }
}

impl SheetLoader {
    /// Want the layout of `file` for these hands and hidden tracks. Nothing happens when it
    /// is the one already wanted; otherwise the old one is dropped and a new one built.
    pub fn request(&mut self, file: &MidiFile, hands: &Arc<HandMap>, hidden: Vec<usize>) {
        if self
            .key
            .as_ref()
            .is_some_and(|k| Arc::ptr_eq(&k.hands, hands) && k.hidden == hidden)
        {
            return;
        }
        self.generation += 1;
        self.ready = None;
        #[cfg(test)]
        {
            self.received = false;
        }
        self.key = Some(Key {
            hands: hands.clone(),
            hidden: hidden.clone(),
        });
        let (generation, tx) = (self.generation, self.tx.clone());
        let (file, hands) = (file.clone(), hands.clone());
        let spawned = std::thread::Builder::new()
            .name("sheet-builder".into())
            .spawn(move || {
                // The scene may be gone by now: nobody then wants the result.
                let _ = tx.send((generation, SheetLayout::build(&file, &hands, &hidden)));
            });
        if let Err(e) = spawned {
            log::error!("Could not start the sheet builder: {e}");
        }
    }

    fn take(&mut self, (generation, layout): Built) -> bool {
        let wanted = generation == self.generation;
        if wanted {
            self.ready = layout;
            #[cfg(test)]
            {
                self.received = true;
            }
        }
        wanted
    }

    /// Take in what has been built. Never waits.
    pub fn poll(&mut self) {
        while let Ok(built) = self.rx.try_recv() {
            self.take(built);
        }
    }

    /// The layout asked for last, once built and when it has anything to show.
    pub fn ready(&self) -> Option<&SheetLayout> {
        self.ready.as_ref()
    }

    /// Wait for the layout asked for last.
    #[cfg(test)]
    pub fn wait(&mut self) {
        if self.key.is_none() || self.received {
            return;
        }
        let timeout = std::time::Duration::from_secs(60);
        while let Ok(built) = self.rx.recv_timeout(timeout) {
            if self.take(built) {
                return;
            }
        }
        panic!("the sheet was not built");
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    /// A one-track file: `(start, length, pitch)` in quarters of 480 pulses, on `channel`.
    pub fn file(notes: &[(u32, u32, u8)], channel: u8) -> MidiFile {
        let mut events: Vec<(u32, bool, u8)> = Vec::new();
        for &(start, len, pitch) in notes {
            events.push((start * 480, true, pitch));
            events.push(((start + len) * 480, false, pitch));
        }
        events.sort_by_key(|e| (e.0, e.1));
        let mut track = Vec::new();
        let mut at = 0;
        for (tick, on, pitch) in events {
            let mut v = tick - at;
            let mut delta = vec![(v & 0x7F) as u8];
            while v > 0x7F {
                v >>= 7;
                delta.insert(0, ((v & 0x7F) as u8) | 0x80);
            }
            track.extend(delta);
            track.extend([if on { 0x90 } else { 0x80 } | channel, pitch, 80]);
            at = tick;
        }
        track.extend([0, 0xFF, 0x2F, 0]);
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xE0]);
        bytes.extend(b"MTrk");
        bytes.extend((track.len() as u32).to_be_bytes());
        bytes.extend(track);
        MidiFile::from_bytes("Test", &bytes).expect("a valid file")
    }

    fn build(f: &MidiFile) -> Option<SheetLayout> {
        SheetLayout::build(f, &HandMap::detect(f), &[])
    }

    #[test]
    fn an_empty_song_and_a_drums_only_song_have_no_sheet() {
        assert!(build(&file(&[], 0)).is_none());
        assert!(build(&file(&[(0, 1, 36), (1, 1, 38)], 9)).is_none());
    }

    #[test]
    fn one_note_gives_a_head_with_its_note_and_its_stem() {
        let layout = build(&file(&[(0, 1, 72)], 0)).expect("a sheet");
        assert_eq!(layout.info.len(), layout.engraving.items.len());
        let heads: Vec<(&Item, &ItemInfo)> = layout
            .engraving
            .items
            .iter()
            .zip(&layout.info)
            .filter(|(item, _)| is_head(item.shape))
            .collect();
        assert_eq!(heads.len(), 1);
        let (_, info) = heads[0];
        assert_eq!(layout.notes[info.note.unwrap() as usize].note, 72);
        assert_eq!(info.end_secs, 0.5);
        // C5 is above the middle line: the stem goes down.
        assert!(!info.stem_up);
        assert!(layout.header_w > 4.0);
    }

    #[test]
    fn a_stem_lasts_as_long_as_its_head_and_a_low_note_has_it_up() {
        let layout = build(&file(&[(0, 2, 64), (2, 2, 60)], 0)).expect("a sheet");
        let mut stems = 0;
        for (item, info) in layout.engraving.items.iter().zip(&layout.info) {
            if is_head(item.shape) {
                assert!(info.stem_up);
            }
            if let Shape::Line { dx: 0.0, dy, .. } = item.shape
                && item.staff.is_some()
                && dy < 0.0
            {
                stems += 1;
                assert!([1.0, 2.0].contains(&info.end_secs), "{}", info.end_secs);
            }
        }
        assert_eq!(stems, 2);
    }

    #[test]
    fn hidden_tracks_are_left_out() {
        let f = file(&[(0, 1, 72)], 0);
        assert!(SheetLayout::build(&f, &HandMap::detect(&f), &[0]).is_none());
    }

    #[test]
    fn a_result_for_hands_no_longer_wanted_is_dropped() {
        let f = file(&[(0, 1, 72)], 0);
        let (first, second) = (Arc::new(HandMap::detect(&f)), Arc::new(HandMap::detect(&f)));
        let mut loader = SheetLoader::default();
        loader.request(&f, &first, Vec::new());
        let old = loader.generation;
        loader.request(&f, &second, Vec::new());
        assert!(!loader.take((old, build(&f))), "an old generation");
        assert!(loader.ready().is_none());
        loader.wait();
        assert!(loader.ready().is_some());
        // The same wish again keeps what is there.
        loader.request(&f, &second, Vec::new());
        assert!(loader.ready().is_some());
        // Other hidden tracks: the old sheet goes at once.
        loader.request(&f, &second, vec![0]);
        assert!(loader.ready().is_none());
        loader.wait();
        assert!(loader.ready().is_none(), "nothing left to write");
    }

    #[test]
    fn waiting_after_the_result_was_polled_returns_at_once() {
        let f = file(&[(0, 1, 72)], 0);
        let hands = Arc::new(HandMap::detect(&f));
        let mut loader = SheetLoader::default();
        loader.request(&f, &hands, Vec::new());
        let start = std::time::Instant::now();
        while loader.ready().is_none() {
            assert!(
                start.elapsed() < std::time::Duration::from_secs(10),
                "the sheet was never polled in"
            );
            loader.poll();
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        let waited = std::time::Instant::now();
        loader.wait();
        assert!(
            waited.elapsed() < std::time::Duration::from_secs(5),
            "wait blocked on a result already taken in"
        );
        assert!(loader.ready().is_some());
    }
}
