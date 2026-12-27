//! Decides which loaded font and (bank, program) each MIDI channel plays.

pub const DRUM_CHANNEL: u8 = 9;
pub const PREVIEW_CHANNEL: u8 = 15;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontPick {
    Chosen,
    Default,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProgramTarget {
    pub font: FontPick,
    pub bank: u32,
    pub program: u32,
}

/// Reports whether a font holds a (bank, program) preset.
pub type HasPreset = Box<dyn Fn(u16, u16) -> bool + Send>;

pub struct ChannelRouter {
    chosen: (u16, u16),
    chosen_has: HasPreset,
    default_has: HasPreset,
    /// Last ProgramChange seen per channel (`None`: the chosen preset).
    programs: [Option<u8>; 16],
}

impl ChannelRouter {
    /// `chosen_has` / `default_has` report whether the chosen / default font has a preset.
    pub fn new(chosen: (u16, u16), chosen_has: HasPreset, default_has: HasPreset) -> Self {
        Self {
            chosen,
            chosen_has,
            default_has,
            programs: [None; 16],
        }
    }

    fn chosen_target(&self) -> ProgramTarget {
        ProgramTarget {
            font: FontPick::Chosen,
            bank: self.chosen.0 as u32,
            program: self.chosen.1 as u32,
        }
    }

    /// The drum kit of the chosen font, else of the default font; with no kit
    /// anywhere the channel just plays the chosen preset.
    fn drums(&self) -> ProgramTarget {
        if (self.chosen_has)(128, 0) {
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 128,
                program: 0,
            }
        } else if (self.default_has)(128, 0) {
            ProgramTarget {
                font: FontPick::Default,
                bank: 128,
                program: 0,
            }
        } else {
            self.chosen_target()
        }
    }

    fn target_for(&self, ch: u8, program: Option<u8>) -> ProgramTarget {
        if ch == DRUM_CHANNEL {
            return self.drums();
        }
        match program {
            Some(p) if ch != PREVIEW_CHANNEL && p > 7 => {
                let font = if (self.chosen_has)(0, p as u16) {
                    FontPick::Chosen
                } else {
                    FontPick::Default
                };
                ProgramTarget {
                    font,
                    bank: 0,
                    program: p as u32,
                }
            }
            _ => self.chosen_target(),
        }
    }

    /// Current target of every channel, keeping each channel's last program.
    pub fn targets(&self) -> Vec<(u8, ProgramTarget)> {
        (0..16u8)
            .map(|ch| (ch, self.target_for(ch, self.programs[ch as usize])))
            .collect()
    }

    /// The chosen preset or its font changed: keep the programs, change what they resolve to.
    pub fn reconfigure(
        &mut self,
        chosen: (u16, u16),
        chosen_has: HasPreset,
        default_has: HasPreset,
    ) {
        self.chosen = chosen;
        self.chosen_has = chosen_has;
        self.default_has = default_has;
    }

    /// Forgets every channel's program: all channels play the chosen preset, drums on channel 9.
    pub fn reset(&mut self) -> Vec<(u8, ProgramTarget)> {
        self.programs = [None; 16];
        self.targets()
    }

    pub fn program_change(&mut self, ch: u8, program: u8) -> ProgramTarget {
        if let Some(slot) = self.programs.get_mut(ch as usize) {
            *slot = Some(program);
        }
        self.target_for(ch, Some(program))
    }
}

/// The preset to select for (bank, program) in a font holding `presets`: the
/// request itself, else (0, 0), else the lowest preset. `None`: the font is empty.
pub fn resolve_preset(
    presets: &std::collections::HashSet<(u16, u16)>,
    bank: u32,
    program: u32,
) -> Option<(u32, u8)> {
    let has = |b: u32, p: u32| matches!((u16::try_from(b), u16::try_from(p)), (Ok(b), Ok(p)) if presets.contains(&(b, p)));
    if has(bank, program) {
        return Some((bank, program as u8));
    }
    if has(0, 0) {
        return Some((0, 0));
    }
    presets.iter().min().map(|&(b, p)| (b as u32, p as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The default font has every preset.
    fn router(has: impl Fn(u16, u16) -> bool + Send + 'static) -> ChannelRouter {
        ChannelRouter::new((8, 2), Box::new(has), Box::new(|_, _| true))
    }

    #[test]
    fn router_initial_all_chosen_except_drums() {
        let mut r = router(|b, _| b != 128);
        let init = r.reset();
        assert_eq!(init.len(), 16);
        for (ch, t) in init {
            if ch == 9 {
                assert_eq!((t.font, t.bank), (FontPick::Default, 128));
            } else {
                assert_eq!(
                    t,
                    ProgramTarget {
                        font: FontPick::Chosen,
                        bank: 8,
                        program: 2
                    }
                );
            }
        }
        let mut r = router(|_, _| true);
        let drums = r.reset()[9].1;
        assert_eq!(drums.font, FontPick::Chosen);
    }

    #[test]
    fn router_piano_program_goes_chosen() {
        let mut r = router(|_, _| false);
        for p in 0..=7u8 {
            let t = r.program_change(0, p);
            assert_eq!(
                t,
                ProgramTarget {
                    font: FontPick::Chosen,
                    bank: 8,
                    program: 2
                }
            );
        }
    }

    #[test]
    fn router_violin_from_chosen_if_present() {
        let mut r = router(|b, p| (b, p) == (0, 40));
        let t = r.program_change(3, 40);
        assert_eq!(
            t,
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 0,
                program: 40
            }
        );
    }

    #[test]
    fn router_violin_falls_back_default() {
        let mut r = router(|_, _| false);
        let t = r.program_change(3, 40);
        assert_eq!(
            t,
            ProgramTarget {
                font: FontPick::Default,
                bank: 0,
                program: 40
            }
        );
    }

    #[test]
    fn router_drums_channel_fixed() {
        let mut r = router(|_, _| false);
        for p in [0u8, 40, 127] {
            let t = r.program_change(9, p);
            assert_eq!((t.bank, t.program, t.font), (128, 0, FontPick::Default));
        }
        // Preview channel always the chosen preset.
        let t = r.program_change(15, 40);
        assert_eq!(
            t,
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 8,
                program: 2
            }
        );
    }

    #[test]
    fn router_keeps_programs_across_reconfigure() {
        let mut r = router(|_, p| p == 40);
        r.program_change(3, 40);
        r.program_change(4, 41); // not in the chosen font
        r.reconfigure((0, 1), Box::new(|_, _| false), Box::new(|_, _| true));
        let t = r.targets();
        assert_eq!(
            t[3].1,
            ProgramTarget {
                font: FontPick::Default,
                bank: 0,
                program: 40
            }
        );
        assert_eq!(
            t[4].1,
            ProgramTarget {
                font: FontPick::Default,
                bank: 0,
                program: 41
            }
        );
        assert_eq!(
            t[0].1,
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 0,
                program: 1
            }
        );
        // A reset forgets them.
        let t = r.reset();
        assert_eq!(
            t[3].1,
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 0,
                program: 1
            }
        );
    }

    #[test]
    fn router_no_drum_kit_anywhere_plays_the_chosen_preset() {
        let mut r =
            ChannelRouter::new((0, 0), Box::new(|b, _| b != 128), Box::new(|b, _| b != 128));
        for p in [0u8, 40] {
            let t = r.program_change(9, p);
            assert_eq!(
                t,
                ProgramTarget {
                    font: FontPick::Chosen,
                    bank: 0,
                    program: 0
                }
            );
        }
        assert_eq!(
            r.reset()[9].1,
            ProgramTarget {
                font: FontPick::Chosen,
                bank: 0,
                program: 0
            }
        );
    }

    #[test]
    fn router_drum_kit_only_in_default() {
        let mut r = ChannelRouter::new((0, 0), Box::new(|b, _| b != 128), Box::new(|_, _| true));
        let t = r.program_change(9, 0);
        assert_eq!(
            t,
            ProgramTarget {
                font: FontPick::Default,
                bank: 128,
                program: 0
            }
        );
    }

    #[test]
    fn resolve_preset_prefers_the_request_then_zero_then_lowest() {
        let set: std::collections::HashSet<(u16, u16)> = [(0, 0), (3, 4)].into_iter().collect();
        assert_eq!(resolve_preset(&set, 3, 4), Some((3, 4)));
        assert_eq!(resolve_preset(&set, 128, 0), Some((0, 0)));
        let set: std::collections::HashSet<(u16, u16)> = [(2, 5), (1, 9)].into_iter().collect();
        assert_eq!(resolve_preset(&set, 0, 0), Some((1, 9)));
        assert_eq!(resolve_preset(&Default::default(), 0, 0), None);
    }
}
