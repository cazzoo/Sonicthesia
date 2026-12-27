//! The keys held now, on any keyboard or on the on-screen one. The last pressed leads the
//! blocks; the last one shown stays after all are released.

use ::devices::DeviceId;
use light_plugins::Rgb;

use super::demo::{Note, key_note};

/// Where the on-screen keyboard starts when nothing has moved it: C3.
pub const WINDOW: u8 = 48;
/// The keys the on-screen keyboard shows.
pub const SPAN: u8 = 24;
/// How long the dot takes along a wire.
const PULSE_SECS: f32 = 0.25;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The on-screen keyboard.
    Screen,
    /// A keyboard, the computer's included.
    Device(DeviceId),
}

#[derive(Clone, Debug)]
pub struct Live {
    /// Oldest first.
    held: Vec<(Source, u8)>,
    last: Option<u8>,
    window: u8,
}

impl Default for Live {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            last: None,
            window: WINDOW,
        }
    }
}

impl Live {
    pub fn press(&mut self, source: Source, key: u8) {
        self.held.retain(|(s, k)| !(*s == source && *k == key));
        self.held.push((source, key));
        self.follow();
    }

    pub fn release(&mut self, source: &Source, key: u8) {
        self.held.retain(|(s, k)| !(s == source && *k == key));
        self.follow();
    }

    pub fn release_source(&mut self, source: &Source) {
        self.held.retain(|(s, _)| s != source);
        self.follow();
    }

    pub fn release_all(&mut self) {
        self.held.clear();
    }

    /// The last pressed key still held, and where it was pressed.
    pub fn lead(&self) -> Option<(&Source, u8)> {
        self.held.last().map(|(source, key)| (source, *key))
    }

    /// The key the blocks show: the lead, else the one that led last.
    pub fn shown(&self) -> Option<Note> {
        self.last.map(key_note)
    }

    /// Every held key with its colour.
    pub fn lit(&self) -> [Option<Rgb>; 128] {
        let mut lit = [None; 128];
        for (_, key) in &self.held {
            if let Some(slot) = lit.get_mut(usize::from(*key)) {
                *slot = Some(key_note(*key).colour);
            }
        }
        lit
    }

    /// The lead becomes the key shown, and stays in the window.
    fn follow(&mut self) {
        if let Some(&(_, key)) = self.held.last() {
            self.last = Some(key);
            self.window = window_for(self.window, key);
        }
    }

    /// The lowest key of the on-screen keyboard.
    pub fn window(&self) -> u8 {
        self.window
    }
}

/// The start of a window of two octaves holding `key`, moved by whole octaves from `base`.
pub fn window_for(base: u8, key: u8) -> u8 {
    let mut start = base;
    while key < start {
        start = start.saturating_sub(12);
    }
    while key >= start.saturating_add(SPAN) {
        start += 12;
    }
    start
}

/// How far the dot is along the wires `secs` after a press; `None` when there is none.
pub fn pulse(secs: f32, reduce_motion: bool) -> Option<f32> {
    let along = secs.max(0.0) / PULSE_SECS;
    (!reduce_motion && along < 1.0).then_some(along)
}

/// The keyboard pressed keys are lit on: `target`, else the one the press came from if it can
/// take a plug-in, else the only one connected.
pub fn preview_device(
    target: Option<DeviceId>,
    source: &Source,
    keyboards: &[(DeviceId, String)],
) -> Option<DeviceId> {
    let connected = |id: &DeviceId| keyboards.iter().any(|(k, _)| k == id);
    target.or_else(|| match source {
        Source::Device(id) if connected(id) => Some(id.clone()),
        _ => match keyboards {
            [(only, _)] => Some(only.clone()),
            _ => None,
        },
    })
}

/// The line under "Test". `keyboards` counts those a plug-in can light.
pub fn hint(keyboards: usize, lumi_connected: bool) -> &'static str {
    match (keyboards, lumi_connected) {
        (0, true) => {
            "The LUMI lights itself, so it does not need a plug-in. Your keys still show here."
        }
        (0, false) => "Press a key here, or connect your keyboard.",
        _ => "Press a key on your keyboard: it lights up here and there.",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb(name: &str) -> Source {
        Source::Device(DeviceId(name.into()))
    }

    fn lead_key(live: &Live) -> Option<u8> {
        live.lead().map(|(_, key)| key)
    }

    #[test]
    fn the_last_pressed_leads_and_release_gives_the_lead_back() {
        let mut live = Live::default();
        assert_eq!(live.shown(), None);
        live.press(usb("A"), 60);
        live.press(usb("A"), 64);
        live.press(usb("B"), 55);
        assert_eq!(lead_key(&live), Some(55));
        let lit = live.lit();
        assert_eq!(lit.iter().flatten().count(), 3);
        assert_eq!(lit[64], Some(key_note(64).colour));
        live.release(&usb("B"), 55);
        assert_eq!(lead_key(&live), Some(64));
        live.release(&usb("A"), 60);
        assert_eq!(lead_key(&live), Some(64));
        live.release(&usb("A"), 64);
        assert_eq!(live.lead(), None);
        assert_eq!(live.shown(), Some(key_note(64)), "the blocks keep it");
        assert_eq!(live.lit(), [None; 128], "but its lights go out");
    }

    #[test]
    fn one_source_releasing_leaves_the_others_held() {
        let mut live = Live::default();
        live.press(usb("A"), 60);
        live.press(Source::Screen, 60);
        live.release(&Source::Screen, 60);
        assert_eq!(live.lead(), Some((&usb("A"), 60)));
        live.press(usb("B"), 62);
        live.press(usb("A"), 64);
        live.release_source(&usb("A"));
        assert_eq!(lead_key(&live), Some(62));
        live.release_all();
        assert_eq!(live.lead(), None);
        assert_eq!(live.shown(), Some(key_note(62)));
    }

    #[test]
    fn amber_from_middle_c_and_blue_below() {
        assert_ne!(key_note(59).colour, key_note(60).colour);
        assert_eq!(key_note(60).colour, super::super::demo::note_at(0.0).colour);
    }

    #[test]
    fn the_window_moves_by_whole_octaves_to_hold_the_key() {
        for (base, key, want) in [
            (48, 48, 48),
            (48, 71, 48),
            (48, 72, 60),
            (48, 96, 84),
            (48, 47, 36),
            (48, 21, 12),
            (48, 0, 0),
            (48, 127, 108),
            (60, 62, 60),
        ] {
            assert_eq!(window_for(base, key), want, "{base} {key}");
        }
        let mut live = Live::default();
        live.press(usb("A"), 40);
        assert_eq!(live.window(), 36);
        live.press(usb("A"), 90);
        assert_eq!(live.window(), 72);
        live.release(&usb("A"), 90);
        assert_eq!(live.window(), 36, "the lead stays in view");
        live.release(&usb("A"), 40);
        assert_eq!(live.window(), 36);
    }

    #[test]
    fn the_dot_runs_once_for_250_ms_and_not_with_reduce_motion() {
        assert_eq!(pulse(0.0, false), Some(0.0));
        assert_eq!(pulse(0.125, false), Some(0.5));
        assert_eq!(pulse(0.25, false), None);
        assert_eq!(pulse(0.1, true), None);
    }

    #[test]
    fn lit_on_the_target_else_the_pressed_keyboard_else_the_only_one() {
        let id = |n: &str| DeviceId(n.into());
        let two = [(id("A"), "A".into()), (id("B"), "B".into())];
        let one = [(id("A"), "A".into())];
        assert_eq!(
            preview_device(Some(id("A")), &usb("B"), &two),
            Some(id("A"))
        );
        assert_eq!(preview_device(None, &usb("B"), &two), Some(id("B")));
        assert_eq!(preview_device(None, &Source::Screen, &two), None);
        assert_eq!(preview_device(None, &usb("LUMI"), &one), Some(id("A")));
        assert_eq!(preview_device(None, &Source::Screen, &[]), None);
    }

    #[test]
    fn the_line_says_what_a_press_does() {
        assert_eq!(
            hint(0, false),
            "Press a key here, or connect your keyboard."
        );
        assert_eq!(
            hint(0, true),
            "The LUMI lights itself, so it does not need a plug-in. Your keys still show here."
        );
        for (n, lumi) in [(1, false), (1, true), (2, false)] {
            assert_eq!(
                hint(n, lumi),
                "Press a key on your keyboard: it lights up here and there."
            );
        }
    }
}
