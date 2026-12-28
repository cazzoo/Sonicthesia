//! One stone as the child will see it, for the editor: the rules and drawings of kids mode,
//! on the whole stage, with no mark saved and no play time.

use std::collections::BTreeMap;

use kids_pack::{FORMAT, Pack, PackKind, Picture, Stone};

use super::logic::{PlayPack, Screen};
use super::view::{self, Layout, Scenery};
use super::{Core, Out, hit, motions};
use crate::ui::layout::Rect;
use crate::ui::theme::reduce_motion;
use crate::virtual_resolution::vw;

/// A try-out of one stone. The scene that owns it feeds it the notes and the mouse, sounds
/// what [`Preview::frame`] returns, and draws it on a full stage with its own button at
/// [`Preview::corner`]. Call [`Preview::leave`] before dropping it, so that no note stays.
pub struct Preview {
    core: Core,
}

impl Preview {
    /// `None` for a stone that cannot be played yet (see [`Stone::problem`]).
    pub fn new(stone: &Stone, now: f64) -> Option<Self> {
        if stone.problem().is_some() || stone.notes.iter().any(|&n| n >= kids_pack::KEYS) {
            return None;
        }
        let pack = Pack {
            format: FORMAT,
            id: String::new(),
            kind: PackKind::Game,
            title: String::new(),
            age: 3,
            picture: Picture::Moon,
            stones: vec![stone.clone()],
        };
        let mut core = Core::new(now, 0);
        core.game.keep_stage();
        core.set_packs(
            vec![PlayPack::new(String::new(), &pack, &BTreeMap::new())],
            now,
        );
        core.go(Screen::PackStone { pack: 0, stone: 0 }, now);
        Some(Self { core })
    }

    /// A note of a real or computer keyboard; the app already sounds it.
    pub fn midi(&mut self, note: u8, now: f64) {
        self.core.midi(note, now);
    }

    /// The mouse button went down at `x`, `y` on the stage.
    pub fn click(&mut self, x: f32, y: f32, now: f64) {
        match hit(&Layout::new(vw()), &self.core.game, x, y) {
            // The corner belongs to the owner.
            Some(super::Target::Lock | super::Target::Home) | None => {}
            Some(target) => self.core.click(target, now),
        }
    }

    /// The mouse button came up, or the window lost focus.
    pub fn release(&mut self) {
        self.core.release_mouse();
    }

    /// Move time on. Returns the notes to start and stop (see [`super::play_sounds`]).
    #[must_use]
    pub fn frame(&mut self, now: f64) -> Vec<Out> {
        self.core.frame(now, false);
        std::mem::take(&mut self.core.out)
    }

    /// Let go of every note held. Returns what to stop.
    #[must_use]
    pub fn leave(&mut self) -> Vec<Out> {
        self.core.leave();
        std::mem::take(&mut self.core.out)
    }

    /// The stone was played to its end and the dance is over.
    pub fn finished(&self) -> bool {
        self.core.game.finished()
    }

    /// Where the owner's own button goes, as large as the home button.
    pub fn corner() -> Rect {
        Layout::new(vw()).home
    }

    /// Draw the stage over the whole canvas. Call it from `render` only.
    pub fn draw(&self, now: f64) {
        let still = reduce_motion();
        let (lift, tilt) = motions(&self.core.game, now, still);
        view::draw(
            &Scenery {
                game: &self.core.game,
                now,
                lift,
                tilt,
                hold: 0.0,
                still,
                corners: false,
            },
            &Layout::new(vw()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::kids::logic::Key;
    use crate::scene::kids::note_of;
    use kids_pack::Activity;

    fn stone(activity: Activity, notes: &[u8]) -> Stone {
        Stone {
            id: 3,
            activity,
            notes: notes.to_vec(),
        }
    }

    #[test]
    fn a_stone_with_a_problem_cannot_be_tried() {
        assert!(Preview::new(&stone(Activity::Light, &[]), 0.0).is_none());
        assert!(Preview::new(&stone(Activity::Ear, &[1, 1]), 0.0).is_none());
        assert!(Preview::new(&stone(Activity::Light, &[9]), 0.0).is_none());
    }

    #[test]
    fn playing_it_to_the_end_finishes_and_stays_on_the_stage() {
        let mut preview = Preview::new(&stone(Activity::Light, &[1, 2]), 0.0).unwrap();
        preview.midi(note_of(Key::White(1)), 0.0);
        preview.midi(note_of(Key::White(2)), 0.1);
        assert!(!preview.finished());
        let sung = preview.frame(1.0);
        assert!(sung.contains(&Out::On(60)), "the dance");
        let _ = preview.frame(10.0);
        assert!(preview.finished());
        assert_eq!(
            preview.core.game.screen(),
            Screen::PackStone { pack: 0, stone: 0 }
        );
    }

    #[test]
    fn leaving_releases_what_sounds() {
        let mut preview = Preview::new(&stone(Activity::Learn, &[0, 1]), 0.0).unwrap();
        assert_eq!(preview.frame(0.81), [Out::On(60)]);
        assert_eq!(preview.leave(), [Out::Off(60)]);
        assert_eq!(preview.leave(), []);
    }
}
