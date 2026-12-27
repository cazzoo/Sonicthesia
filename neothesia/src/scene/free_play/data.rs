//! Free Play's state that needs no device: what the view asks for, and the volume popover.

use crate::NeothesiaEvent;

/// What a click on the Free Play controls asks for. The view returns them from `render`;
/// `update` applies them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    PreviousSound,
    NextSound,
    SetGain(f32),
    ToggleVolume,
    CloseVolume,
    Close,
}

#[derive(Default)]
pub struct Ui {
    pub popover_open: bool,
}

impl Ui {
    pub fn apply(&mut self, action: Action) {
        match action {
            Action::ToggleVolume => self.popover_open = !self.popover_open,
            Action::CloseVolume => self.popover_open = false,
            _ => {}
        }
    }

    /// Escape closes the volume popover first; otherwise it goes Back.
    pub fn escape(&mut self) -> Option<NeothesiaEvent> {
        if std::mem::take(&mut self.popover_open) {
            None
        } else {
            Some(NeothesiaEvent::Back)
        }
    }
}

/// The two parts of the sound pill: the bank (its overline) and the preset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SoundLabel {
    pub bank: String,
    pub preset: String,
}

pub const DEFAULT_BANK: &str = "Bundled piano";
/// Shown for the bundled bank until its preset name is read, or if it has none.
pub const DEFAULT_PRESET: &str = "Piano";
const LOADING_PRESET: &str = "Loading\u{2026}";

impl SoundLabel {
    /// `bank` is the bank file's name and `preset` its preset's name once the headers are read.
    /// No bank at all is the bundled piano.
    pub fn new(bank: Option<&str>, preset: Option<&str>) -> Self {
        match bank {
            None => Self {
                bank: DEFAULT_BANK.into(),
                preset: preset.unwrap_or(DEFAULT_PRESET).into(),
            },
            Some(bank) => Self {
                bank: bank.into(),
                preset: preset.unwrap_or(LOADING_PRESET).into(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_closes_the_popover_before_leaving() {
        let mut ui = Ui::default();
        ui.apply(Action::ToggleVolume);
        assert!(ui.popover_open);
        assert!(
            ui.escape().is_none(),
            "the first Escape only closes the popover"
        );
        assert!(!ui.popover_open);
        assert!(matches!(ui.escape(), Some(NeothesiaEvent::Back)));
    }

    #[test]
    fn the_volume_button_toggles_and_an_outside_click_closes() {
        let mut ui = Ui::default();
        ui.apply(Action::ToggleVolume);
        assert!(ui.popover_open);
        ui.apply(Action::CloseVolume);
        assert!(!ui.popover_open);
        ui.apply(Action::NextSound);
        assert!(!ui.popover_open, "other actions leave it alone");
    }

    #[test]
    fn the_default_bank_reads_bundled_piano() {
        let l = SoundLabel::new(None, None);
        assert_eq!(
            (l.bank.as_str(), l.preset.as_str()),
            ("Bundled piano", "Piano")
        );
        let named = SoundLabel::new(None, Some("Yamaha C7"));
        assert_eq!(
            (named.bank.as_str(), named.preset.as_str()),
            ("Bundled piano", "Yamaha C7")
        );
        assert_eq!(
            SoundLabel::new(Some("Salamander"), Some("Upright")).preset,
            "Upright"
        );
        assert_eq!(
            SoundLabel::new(Some("Salamander"), None).preset,
            "Loading\u{2026}"
        );
    }
}
