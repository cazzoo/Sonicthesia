//! The release sequence of a bank swap.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynthCmd {
    ReleaseKey { channel: u8, key: u8 },
    ReleaseAll(u8),
    Mute(u8),
}

/// Commands that must run before a bank swap: release every held note, then
/// silence every channel.
pub fn swap_sequence(held: &[(u8, u8)]) -> Vec<SynthCmd> {
    let mut cmds: Vec<SynthCmd> = held
        .iter()
        .map(|&(channel, key)| SynthCmd::ReleaseKey { channel, key })
        .collect();
    for channel in 0..16u8 {
        cmds.push(SynthCmd::ReleaseAll(channel));
        cmds.push(SynthCmd::Mute(channel));
    }
    cmds
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn swap_sequence_releases_held_first() {
        let cmds = swap_sequence(&[(0, 60), (3, 64)]);
        assert_eq!(
            cmds[0],
            SynthCmd::ReleaseKey {
                channel: 0,
                key: 60
            }
        );
        assert_eq!(
            cmds[1],
            SynthCmd::ReleaseKey {
                channel: 3,
                key: 64
            }
        );
        assert!(
            cmds[2..]
                .iter()
                .all(|c| !matches!(c, SynthCmd::ReleaseKey { .. }))
        );
        for ch in 0..16u8 {
            assert!(cmds.contains(&SynthCmd::ReleaseAll(ch)));
            assert!(cmds.contains(&SynthCmd::Mute(ch)));
        }
    }

    #[test]
    fn swap_sequence_without_held_still_silences() {
        assert_eq!(swap_sequence(&[]).len(), 32);
    }
}
