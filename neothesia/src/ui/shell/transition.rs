//! The 220 ms page change: the content fades in from the background and slides 16 px in the
//! direction of travel. Only the content moves; the sidebar stays put.

use platform::time::Instant;

use neothesia_core::design::studio::motion;

use crate::scene::ply_scene::SceneLayout;
use crate::ui::kit::anim::ease_out_cubic;

/// How far the content slides in, in virtual px.
const SLIDE_PX: f32 = motion::PAGE_SLIDE;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Forward,
    Back,
}

/// A page change in progress. It holds no rect: each frame uses the live content rect.
#[derive(Clone, Copy, Debug)]
pub struct Transition {
    start: Instant,
    dir: Direction,
}

impl Transition {
    pub fn new(dir: Direction) -> Self {
        Self {
            start: Instant::now(),
            dir,
        }
    }

    /// `(dx, veil_alpha)` for now, or `None` once the transition is over.
    pub fn state(&self) -> Option<(f32, f32)> {
        let t_ms = self.start.elapsed().as_secs_f32() * 1000.0;
        if t_ms >= TRANSITION_MS {
            return None;
        }
        Some(transition_state(
            t_ms,
            self.dir,
            crate::ui::theme::reduce_motion(),
        ))
    }
}

const TRANSITION_MS: f32 = motion::PAGE_MS as f32;

/// Only a page change between two shell-or-flex scenes animates; letterboxed and stage
/// scenes cut.
pub fn should_transition(old: &SceneLayout, new: &SceneLayout) -> bool {
    let cuts = |l: &SceneLayout| matches!(l, SceneLayout::Letterbox | SceneLayout::Stage);
    !cuts(old) && !cuts(new)
}

/// `(dx, veil_alpha)` `t_ms` after the page change started.
pub fn transition_state(t_ms: f32, dir: Direction, reduce_motion: bool) -> (f32, f32) {
    if reduce_motion {
        return (0.0, 0.0);
    }
    let p = ease_out_cubic((t_ms / TRANSITION_MS).clamp(0.0, 1.0));
    let sign = match dir {
        Direction::Forward => 1.0,
        Direction::Back => -1.0,
    };
    ((1.0 - p) * SLIDE_PX * sign, 1.0 - p)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::shell::SidebarItem;

    #[test]
    fn starts_offset_and_fully_veiled() {
        assert_eq!(
            transition_state(0.0, Direction::Forward, false),
            (16.0, 1.0)
        );
    }

    #[test]
    fn ends_settled() {
        assert_eq!(
            transition_state(220.0, Direction::Forward, false),
            (0.0, 0.0)
        );
        assert_eq!(
            transition_state(500.0, Direction::Forward, false),
            (0.0, 0.0)
        );
    }

    #[test]
    fn back_slides_in_from_the_left() {
        assert_eq!(transition_state(0.0, Direction::Back, false), (-16.0, 1.0));
        let (dx, a) = transition_state(110.0, Direction::Back, false);
        assert!(dx < 0.0 && a > 0.0 && a < 1.0);
    }

    #[test]
    fn reduce_motion_is_instant() {
        assert_eq!(transition_state(0.0, Direction::Forward, true), (0.0, 0.0));
        assert_eq!(transition_state(0.0, Direction::Back, true), (0.0, 0.0));
    }

    #[test]
    fn only_non_letterbox_pairs_transition() {
        let shell = SceneLayout::Shell(SidebarItem::Home);
        assert!(should_transition(&shell, &shell));
        assert!(should_transition(&shell, &SceneLayout::FullFlex));
        assert!(should_transition(&SceneLayout::FullFlex, &shell));
        assert!(!should_transition(&SceneLayout::Letterbox, &shell));
        assert!(!should_transition(&shell, &SceneLayout::Letterbox));
        assert!(!should_transition(
            &SceneLayout::Letterbox,
            &SceneLayout::Letterbox
        ));
        // The stage cuts in and out, like the letterbox.
        assert!(!should_transition(&SceneLayout::Stage, &shell));
        assert!(!should_transition(&shell, &SceneLayout::Stage));
        assert!(!should_transition(
            &SceneLayout::Stage,
            &SceneLayout::FullFlex
        ));
    }
}
