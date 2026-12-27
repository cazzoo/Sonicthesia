#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OctaveModel {
    #[default]
    NotesIncludeShift,
    NotesFixed,
}

/// Lowest MIDI note of the keyboard at octave 0.
pub const BASE_NOTE: i32 = 48;
pub const KEY_COUNT: usize = 24;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpcomingNote {
    pub note: u8,
    pub start: f32,
    pub end: f32,
    pub colour: [u8; 3],
}

pub struct LightInputs<'a> {
    pub now: f32,
    pub lead: f32,
    pub brightness: f32,
    pub notes: &'a [UpcomingNote],
    pub waiting_for: &'a [u8],
    pub flashes: &'a [(u8, bool, f32)],
    /// The colour of every MIDI note that has nothing else to show, lit softly; `None` leaves
    /// those keys dark.
    pub rest: Option<&'a [[u8; 3]; 128]>,
}

/// The lowest MIDI note of the keyboard at `octave`.
pub fn low_note(octave: i8, model: OctaveModel) -> i32 {
    BASE_NOTE
        + match model {
            OctaveModel::NotesIncludeShift => 12 * octave as i32,
            OctaveModel::NotesFixed => 0,
        }
}

pub fn key_for_note(note: u8, octave: i8, model: OctaveModel) -> Option<usize> {
    let k = note as i32 - low_note(octave, model);
    (0..KEY_COUNT as i32).contains(&k).then_some(k as usize)
}

/// Scale a colour by `permille`/1000 and `factor_permille`/1000, rounding to nearest.
fn scale(c: [u8; 3], permille: u32, factor_permille: u32) -> [u8; 3] {
    let f = |v: u8| ((v as u32 * permille * factor_permille + 500_000) / 1_000_000) as u8;
    [f(c[0]), f(c[1]), f(c[2])]
}

/// How much of its colour an upcoming note shows, and a key at rest.
const UPCOMING_PERMILLE: u32 = 250;
const REST_PERMILLE: u32 = 80;

/// What every MIDI note is lit with now, whatever the keyboard: `None` is dark. From low to
/// high priority: rest, upcoming, sounding, waiting, hit or miss flash.
pub fn note_lights(i: &LightInputs) -> [Option<[u8; 3]>; 128] {
    let b = (i.brightness.clamp(0.0, 1.0) * 1000.0).round() as u32;
    let mut out: [Option<[u8; 3]>; 128] =
        std::array::from_fn(|n| i.rest.map(|rest| scale(rest[n], b, REST_PERMILLE)));
    let mut full = [false; 128];

    for n in i.notes {
        let k = usize::from(n.note);
        if k >= out.len() {
            continue;
        }
        if n.start <= i.now && i.now < n.end {
            out[k] = Some(scale(n.colour, b, 1000));
            full[k] = true;
        } else if n.start > i.now && n.start <= i.now + i.lead && !full[k] {
            out[k] = Some(scale(n.colour, b, UPCOMING_PERMILLE));
        }
    }
    for &w in i.waiting_for {
        let k = usize::from(w);
        if k >= out.len() || full[k] {
            continue;
        }
        // Colour of the matching note if any, otherwise white.
        let colour = i
            .notes
            .iter()
            .find(|n| n.note == w)
            .map_or([255, 255, 255], |n| n.colour);
        out[k] = Some(scale(colour, b, 1000));
        full[k] = true;
    }
    for &(note, correct, until) in i.flashes {
        if until <= i.now {
            continue;
        }
        if let Some(slot) = out.get_mut(usize::from(note)) {
            let c = if correct { [0, 255, 0] } else { [255, 0, 0] };
            *slot = Some(scale(c, b, 1000));
        }
    }
    out
}

/// [`note_lights`] on the LUMI's 24 keys at `octave`.
pub fn light_frame(i: &LightInputs, octave: i8, model: OctaveModel) -> [[u8; 3]; 24] {
    let lights = note_lights(i);
    let low = low_note(octave, model);
    std::array::from_fn(|k| {
        usize::try_from(low + k as i32)
            .ok()
            .and_then(|note| lights.get(note).copied().flatten())
            .unwrap_or([0; 3])
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use OctaveModel::*;

    fn n(note: u8, start: f32, end: f32) -> UpcomingNote {
        UpcomingNote {
            note,
            start,
            end,
            colour: [200, 100, 50],
        }
    }
    fn inp<'a>(
        now: f32,
        brightness: f32,
        notes: &'a [UpcomingNote],
        waiting_for: &'a [u8],
        flashes: &'a [(u8, bool, f32)],
    ) -> LightInputs<'a> {
        LightInputs {
            now,
            lead: 2.0,
            brightness,
            notes,
            waiting_for,
            flashes,
            rest: None,
        }
    }

    #[test]
    fn key_mapping_both_models() {
        assert_eq!(key_for_note(60, 0, NotesIncludeShift), Some(12));
        assert_eq!(key_for_note(60, 0, NotesFixed), Some(12));
        assert_eq!(key_for_note(72, 1, NotesIncludeShift), Some(12));
        assert_eq!(key_for_note(59, 1, NotesIncludeShift), None);
        assert_eq!(key_for_note(60, 1, NotesFixed), Some(12));
        assert_eq!(key_for_note(47, 0, NotesFixed), None);
        assert_eq!(key_for_note(72, 0, NotesFixed), None);
        assert_eq!(key_for_note(71, 0, NotesFixed), Some(23));
    }

    #[test]
    fn dim_then_full_then_off() {
        let notes = [n(60, 1.0, 2.0)];
        let f = |now| light_frame(&inp(now, 1.0, &notes, &[], &[]), 0, NotesIncludeShift)[12];
        assert_eq!(f(0.0), [50, 25, 13]); // 200/4, 100/4, 50/4=12.5 -> 13
        assert_eq!(f(1.0), [200, 100, 50]);
        assert_eq!(f(2.0), [0, 0, 0]);
        let far = [n(60, 5.0, 6.0)];
        assert_eq!(
            light_frame(&inp(0.0, 1.0, &far, &[], &[]), 0, NotesIncludeShift)[12],
            [0, 0, 0]
        );
    }

    #[test]
    fn flash_overrides() {
        let notes = [n(60, 0.0, 2.0)];
        let fl = [(60u8, true, 1.0f32)];
        let fr = light_frame(&inp(0.5, 1.0, &notes, &[], &fl), 0, NotesIncludeShift);
        assert_eq!(fr[12], [0, 255, 0]);
        let fl = [(60u8, false, 1.0f32)];
        let fr = light_frame(&inp(0.5, 1.0, &notes, &[], &fl), 0, NotesIncludeShift);
        assert_eq!(fr[12], [255, 0, 0]);
        let fr = light_frame(&inp(1.5, 1.0, &notes, &[], &fl), 0, NotesIncludeShift);
        assert_eq!(fr[12], [200, 100, 50]); // flash expired
    }

    #[test]
    fn brightness_scales() {
        let notes = [n(60, 0.0, 2.0)];
        let fr = light_frame(&inp(0.5, 0.5, &notes, &[], &[]), 0, NotesIncludeShift);
        assert_eq!(fr[12], [100, 50, 25]);
        let fr = light_frame(&inp(0.5, 0.0, &notes, &[], &[]), 0, NotesIncludeShift);
        assert_eq!(fr[12], [0, 0, 0]);
    }

    #[test]
    fn waiting_notes_full() {
        let notes = [n(60, 0.0, 0.1)];
        let fr = light_frame(&inp(5.0, 1.0, &notes, &[60], &[]), 0, NotesIncludeShift);
        assert_eq!(fr[12], [200, 100, 50]);
        let fr = light_frame(&inp(5.0, 1.0, &[], &[61], &[]), 0, NotesIncludeShift);
        assert_eq!(fr[13], [255, 255, 255]);
    }

    fn resting<'a>(i: LightInputs<'a>, rest: &'a [[u8; 3]; 128]) -> LightInputs<'a> {
        LightInputs {
            rest: Some(rest),
            ..i
        }
    }

    #[test]
    fn a_key_at_rest_shows_its_colour_softly_under_every_other_state() {
        let rest = [[250, 100, 0]; 128];
        let soft = [20, 8, 0]; // 8 %
        let notes = [n(60, 1.0, 2.0)];
        let at = |now, waiting: &[u8], flashes: &[(u8, bool, f32)]| {
            let i = resting(inp(now, 1.0, &notes, waiting, flashes), &rest);
            light_frame(&i, 0, NotesIncludeShift)
        };
        assert_eq!(at(-5.0, &[], &[])[12], soft);
        assert_eq!(at(0.0, &[], &[])[12], [50, 25, 13], "upcoming over rest");
        assert_eq!(at(1.0, &[], &[])[12], [200, 100, 50], "sounding over rest");
        assert_eq!(at(5.0, &[60], &[])[12], [200, 100, 50], "waiting over rest");
        assert_eq!(at(5.0, &[], &[(60, false, 6.0)])[12], [255, 0, 0]);
        // Every other key stays at rest.
        let frame = at(1.0, &[], &[]);
        assert!(frame.iter().enumerate().all(|(k, c)| k == 12 || *c == soft));
        // Brightness applies to the rest too.
        let half = resting(inp(-5.0, 0.5, &notes, &[], &[]), &rest);
        assert_eq!(light_frame(&half, 0, NotesIncludeShift)[0], [10, 4, 0]);
    }

    #[test]
    fn every_midi_note_has_its_own_light_or_none() {
        let notes = [n(21, 0.0, 2.0), n(108, 0.0, 2.0)];
        let lights = note_lights(&inp(0.5, 1.0, &notes, &[], &[]));
        assert_eq!(lights[21], Some([200, 100, 50]));
        assert_eq!(lights[108], Some([200, 100, 50]));
        assert_eq!(lights.iter().flatten().count(), 2);
    }
}
