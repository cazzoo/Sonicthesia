//! The keys held now, on any keyboard or on the on-screen one, and where the on-screen
//! keyboard stands.

use ::devices::DeviceId;
use light_plugins::Rgb;
use neothesia_core::design::studio::NOTE_PALETTE;

/// The lowest key of the on-screen keyboard when nothing has moved it: C2.
pub const LOW: u8 = 36;
/// The keys it shows: C2 to C7.
pub const SPAN: u8 = 61;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Source {
    /// The on-screen keyboard.
    Screen,
    /// A keyboard, the computer's included.
    Device(DeviceId),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    pub source: Source,
    pub key: u8,
    /// It was the note the song waited for when it went down.
    pub right: bool,
}

#[derive(Clone, Debug)]
pub struct Keys {
    /// Oldest first.
    held: Vec<Held>,
    window: u8,
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            held: Vec::new(),
            window: LOW,
        }
    }
}

impl Keys {
    pub fn press(&mut self, source: Source, key: u8, right: bool) {
        self.held.retain(|h| !(h.source == source && h.key == key));
        self.held.push(Held { source, key, right });
        self.window = window_for(self.window, key);
    }

    pub fn release(&mut self, source: &Source, key: u8) -> Option<Held> {
        let at = self
            .held
            .iter()
            .position(|h| h.source == *source && h.key == key)?;
        Some(self.held.remove(at))
    }

    pub fn release_source(&mut self, source: &Source) {
        self.held.retain(|h| h.source != *source);
    }

    pub fn release_all(&mut self) {
        self.held.clear();
    }

    pub fn held(&self) -> &[Held] {
        &self.held
    }

    /// The lowest key of the on-screen keyboard.
    pub fn window(&self) -> u8 {
        self.window
    }
}

/// The start of a window of five octaves holding `key`, moved by whole octaves from `base`.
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

/// The keyboard keys are lit on: `target`, else the one the press came from if it can take a
/// plug-in, else the only one connected.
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

/// Amber for the right hand, blue for the left, as in the game.
pub fn hand_colour(left: bool) -> Rgb {
    let c = NOTE_PALETTE[usize::from(left)];
    [c.r, c.g, c.b]
}

/// Which hand a key belongs to when no note says so.
pub fn left_of(key: u8) -> bool {
    key < 60
}

pub fn key_name(key: u8) -> String {
    const NAMES: [&str; 12] = [
        "C",
        "C\u{266f}",
        "D",
        "D\u{266f}",
        "E",
        "F",
        "F\u{266f}",
        "G",
        "G\u{266f}",
        "A",
        "A\u{266f}",
        "B",
    ];
    format!(
        "{}{}",
        NAMES[usize::from(key % 12)],
        i32::from(key / 12) - 1
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn usb(name: &str) -> Source {
        Source::Device(DeviceId(name.into()))
    }

    #[test]
    fn each_source_holds_and_lets_go_of_its_own_keys() {
        let mut keys = Keys::default();
        keys.press(usb("A"), 60, true);
        keys.press(Source::Screen, 60, false);
        keys.press(usb("A"), 64, false);
        assert_eq!(
            keys.release(&Source::Screen, 60).map(|h| h.right),
            Some(false)
        );
        assert_eq!(keys.release(&Source::Screen, 60), None);
        assert_eq!(keys.held().len(), 2);
        keys.release_source(&usb("A"));
        assert!(keys.held().is_empty());
    }

    #[test]
    fn the_window_moves_by_whole_octaves_to_hold_the_key() {
        for (key, want) in [(36, 36), (96, 36), (97, 48), (35, 24), (21, 12), (127, 72)] {
            assert_eq!(window_for(LOW, key), want, "{key}");
        }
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
}
