mod file;
mod hands;
pub mod playback;
pub mod program_track;
pub mod tempo_track;
mod track;

pub use file::*;
pub use hands::*;
pub use midly;
pub use playback::*;
pub use track::*;

pub static INSTRUMENT_NAMES: [&str; 128] = [
    "Acoustic Grand Piano",
    "Bright Acoustic Piano",
    "Electric Grand Piano",
    "Honky-tonk Piano",
    "Electric Piano 1",
    "Electric Piano 2",
    "Harpsichord",
    "Clavi",
    "Celesta",
    "Glockenspiel",
    "Music Box",
    "Vibraphone",
    "Marimba",
    "Xylophone",
    "Tubular Bells",
    "Dulcimer",
    "Drawbar Organ",
    "Percussive Organ",
    "Rock Organ",
    "Church Organ",
    "Reed Organ",
    "Accordion",
    "Harmonica",
    "Tango Accordion",
    "Acoustic Guitar (nylon)",
    "Acoustic Guitar (steel)",
    "Electric Guitar (jazz)",
    "Electric Guitar (clean)",
    "Electric Guitar (muted)",
    "Overdriven Guitar",
    "Distortion Guitar",
    "Guitar harmonics",
    "Acoustic Bass",
    "Electric Bass (finger)",
    "Electric Bass (pick)",
    "Fretless Bass",
    "Slap Bass 1",
    "Slap Bass 2",
    "Synth Bass 1",
    "Synth Bass 2",
    "Violin",
    "Viola",
    "Cello",
    "Contrabass",
    "Tremolo Strings",
    "Pizzicato Strings",
    "Orchestral Harp",
    "Timpani",
    "String Ensemble 1",
    "String Ensemble 2",
    "SynthStrings 1",
    "SynthStrings 2",
    "Choir Aahs",
    "Voice Oohs",
    "Synth Voice",
    "Orchestra Hit",
    "Trumpet",
    "Trombone",
    "Tuba",
    "Muted Trumpet",
    "French Horn",
    "Brass Section",
    "SynthBrass 1",
    "SynthBrass 2",
    "Soprano Sax",
    "Alto Sax",
    "Tenor Sax",
    "Baritone Sax",
    "Oboe",
    "English Horn",
    "Bassoon",
    "Clarinet",
    "Piccolo",
    "Flute",
    "Recorder",
    "Pan Flute",
    "Blown Bottle",
    "Shakuhachi",
    "Whistle",
    "Ocarina",
    "Lead 1 (square)",
    "Lead 2 (sawtooth)",
    "Lead 3 (calliope)",
    "Lead 4 (chiff)",
    "Lead 5 (charang)",
    "Lead 6 (voice)",
    "Lead 7 (fifths)",
    "Lead 8 (bass + lead)",
    "Pad 1 (new age)",
    "Pad 2 (warm)",
    "Pad 3 (polysynth)",
    "Pad 4 (choir)",
    "Pad 5 (bowed)",
    "Pad 6 (metallic)",
    "Pad 7 (halo)",
    "Pad 8 (sweep)",
    "FX 1 (rain)",
    "FX 2 (soundtrack)",
    "FX 3 (crystal)",
    "FX 4 (atmosphere)",
    "FX 5 (brightness)",
    "FX 6 (goblins)",
    "FX 7 (echoes)",
    "FX 8 (sci-fi)",
    "Sitar",
    "Banjo",
    "Shamisen",
    "Koto",
    "Kalimba",
    "Bag pipe",
    "Fiddle",
    "Shanai",
    "Tinkle Bell",
    "Agogo",
    "Steel Drums",
    "Woodblock",
    "Taiko Drum",
    "Melodic Tom",
    "Synth Drum",
    "Reverse Cymbal",
    "Guitar Fret Noise",
    "Breath Noise",
    "Seashore",
    "Bird Tweet",
    "Telephone Ring",
    "Helicopter",
    "Applause",
    "Gunshot",
];

/// The General MIDI name of `program` (0-127; larger values read as 127).
pub fn gm_program_name(program: u8) -> &'static str {
    INSTRUMENT_NAMES[program.min(127) as usize]
}

/// What a track plays: "Drums" for the drum channel (channel 10, index 9), else the General
/// MIDI name of the track's first program change on the channel of its first note (piano when
/// it never changes program).
pub fn track_instrument(track: &MidiTrack) -> &'static str {
    let Some(first) = track.notes.first() else {
        return gm_program_name(0);
    };
    if first.channel == 9 {
        return "Drums";
    }
    let program = track
        .programs
        .iter()
        .find(|p| p.channel == first.channel)
        .map_or(0, |p| p.program);
    gm_program_name(program)
}

/// The tracks that carry the two hands, as (right, left) indices into `file.tracks`: the two
/// note tracks (drum-only tracks do not count) with the most notes, the one with the higher
/// mean pitch being the right hand. `None` with fewer than two note tracks.
pub fn hand_tracks(file: &MidiFile) -> Option<(usize, usize)> {
    let mut found: Vec<(usize, usize, f32)> = file
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, t)| !t.notes.is_empty() && !(t.has_drums && !t.has_other_than_drums))
        .map(|(i, t)| {
            let sum: u32 = t.notes.iter().map(|n| n.note as u32).sum();
            (i, t.notes.len(), sum as f32 / t.notes.len() as f32)
        })
        .collect();
    if found.len() < 2 {
        return None;
    }
    // Most notes first; the earlier track wins a tie.
    found.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let (a, b) = (found[0], found[1]);
    Some(if b.2 > a.2 { (b.0, a.0) } else { (a.0, b.0) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A format-1 file with one track per entry: (name, notes as pitches).
    fn fixture(tracks: &[(Option<&str>, &[u8])]) -> MidiFile {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, tracks.len() as u8, 0x01, 0xE0]);
        for (name, pitches) in tracks {
            let mut t: Vec<u8> = Vec::new();
            if let Some(n) = name {
                t.extend([0, 0xFF, 0x03, n.len() as u8]);
                t.extend(n.as_bytes());
            }
            for p in pitches.iter() {
                t.extend([0, 0x90, *p, 80, 0x60, 0x80, *p, 0]);
            }
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        MidiFile::from_bytes("t", &bytes).unwrap()
    }

    #[test]
    fn track_names_are_read_and_trimmed() {
        let f = fixture(&[
            (Some("  Melody "), &[60]),
            (None, &[48]),
            (Some("   "), &[50]),
        ]);
        assert_eq!(f.tracks[0].name.as_deref(), Some("Melody"));
        assert_eq!(f.tracks[1].name, None);
        assert_eq!(f.tracks[2].name, None, "a blank name is no name");
    }

    #[test]
    fn a_track_name_that_is_not_utf8_is_read_lossily() {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 1, 0x01, 0xE0]);
        let t: Vec<u8> = vec![0, 0xFF, 0x03, 3, b'A', 0xFF, b'B', 0, 0xFF, 0x2F, 0];
        bytes.extend(b"MTrk");
        bytes.extend((t.len() as u32).to_be_bytes());
        bytes.extend(t);
        let f = MidiFile::from_bytes("t", &bytes).unwrap();
        assert_eq!(f.tracks[0].name.as_deref(), Some("A\u{fffd}B"));
    }

    #[test]
    fn general_midi_names() {
        assert_eq!(gm_program_name(0), "Acoustic Grand Piano");
        assert_eq!(gm_program_name(127), "Gunshot");
        assert_eq!(gm_program_name(200), "Gunshot");
    }

    #[test]
    fn instrument_of_a_track() {
        let f = fixture(&[(None, &[60])]);
        assert_eq!(track_instrument(&f.tracks[0]), "Acoustic Grand Piano");
    }

    #[test]
    fn hand_tracks_with_one_two_and_three_tracks() {
        // One note track (and an empty conductor track): no hands.
        let one = fixture(&[(None, &[]), (None, &[60, 62])]);
        assert_eq!(hand_tracks(&one), None);
        // Two: the higher mean pitch is the right hand, whatever the order.
        let two = fixture(&[(None, &[40, 43, 45]), (None, &[72, 74, 76])]);
        assert_eq!(hand_tracks(&two), Some((1, 0)));
        let two_rev = fixture(&[(None, &[72, 74, 76]), (None, &[40, 43, 45])]);
        assert_eq!(hand_tracks(&two_rev), Some((0, 1)));
        // Three: the two busiest tracks win.
        let three = fixture(&[
            (None, &[90]),
            (None, &[40, 43, 45, 47]),
            (None, &[72, 74, 76]),
        ]);
        assert_eq!(hand_tracks(&three), Some((2, 1)));
    }

    #[test]
    fn load() {
        let _midi = MidiFile::new("../test.mid").unwrap();
    }
}
