//! Hit feedback: labels that float up from the key you played and the streak number's pulse.

use std::collections::VecDeque;

use crate::gfx::{draw_styled, text_width, with_opacity};
use crate::scoring::TimingQuality;
use crate::ui::kit::stage::paint_floating_panel;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, reduce_motion, theme};
use neothesia_core::design::studio::{Rgba, TextStyle, radius, space};

use super::logic::{LABEL_LIFE_SECS, label_pose, streak_pulse};

/// Between a label and its anchor.
pub const LABEL_GAP: f32 = 28.0;
/// Labels alive at once; a burst of hits drops the oldest.
const MAX_LABELS: usize = 8;

/// The word and theme colour a hit of this quality gets.
pub fn style_for(quality: TimingQuality) -> (&'static str, Rgba) {
    let pal = theme();
    match quality {
        TimingQuality::Perfect => ("PERFECT", pal.accent_text),
        TimingQuality::Good => ("GOOD", pal.info),
        TimingQuality::Okay => ("OKAY", pal.text_muted),
        TimingQuality::Miss => ("MISS", pal.danger),
    }
}

struct Label {
    quality: TimingQuality,
    anchor: (f32, f32),
    age: f32,
}

/// Room round a label on its panel.
const PANEL_PAD: (f32, f32) = (space::S8, space::S4);

/// The panel behind a label `width` wide, centred on `x`, its line starting at `top`.
fn panel_of(x: f32, top: f32, width: f32) -> Rect {
    let (px, py) = PANEL_PAD;
    let line = TextStyle::H2.spec().line_height;
    Rect::new(
        x - width / 2.0 - px,
        top - py,
        width + 2.0 * px,
        line + 2.0 * py,
    )
}

pub struct Feedback {
    labels: VecDeque<Label>,
    /// Seconds since the streak last grew.
    streak_since: f32,
    last_streak: u32,
}

impl Default for Feedback {
    fn default() -> Self {
        // Start settled: no pulse until the streak actually grows.
        Feedback {
            labels: VecDeque::new(),
            streak_since: f32::MAX,
            last_streak: 0,
        }
    }
}

impl Feedback {
    /// A hit of `quality` on the key whose label anchor is `anchor`.
    pub fn push_hit(&mut self, quality: TimingQuality, anchor: (f32, f32)) {
        if self.labels.len() == MAX_LABELS {
            self.labels.pop_front();
        }
        self.labels.push_back(Label {
            quality,
            anchor,
            age: 0.0,
        });
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.labels.len()
    }

    #[cfg(test)]
    fn first_anchor_x(&self) -> Option<f32> {
        self.labels.front().map(|l| l.anchor.0)
    }

    /// Tell it the current streak; a bigger one makes the number pop.
    pub fn note_streak(&mut self, streak: u32) {
        if streak > self.last_streak {
            self.streak_since = 0.0;
        }
        self.last_streak = streak;
    }

    /// Scale of the streak number right now (1.0 at rest).
    pub fn streak_scale(&self) -> f32 {
        streak_pulse(self.streak_since, reduce_motion())
    }

    pub fn update(&mut self, dt: f32) {
        self.streak_since = (self.streak_since + dt).min(1000.0);
        for l in &mut self.labels {
            l.age += dt;
        }
        self.labels.retain(|l| l.age < LABEL_LIFE_SECS);
    }

    /// Draw the labels; `backed` puts each on a panel, to be read over the notes.
    pub fn render(&self, backed: bool) {
        for l in &self.labels {
            // The token styles have fixed sizes, so the pose's pop-in scale is not used.
            let (rise, alpha, _) = label_pose(l.age, reduce_motion());
            let (text, color) = style_for(l.quality);
            let (x, bottom) = (l.anchor.0, l.anchor.1 - LABEL_GAP - rise);
            let top = bottom - TextStyle::H2.spec().line_height;
            let width = text_width(text, TextStyle::H2);
            with_opacity(alpha, || {
                if backed {
                    paint_floating_panel(panel_of(x, top, width), radius::CONTROL);
                }
                draw_styled(text, x - width / 2.0, top, TextStyle::H2, c(color));
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scoring::TimingQuality;

    #[test]
    fn feedback_drops_expired_labels() {
        let mut f = Feedback::default();
        f.push_hit(TimingQuality::Perfect, (500.0, 800.0));
        assert_eq!(f.len(), 1);
        f.update(LABEL_LIFE_SECS * 0.5);
        assert_eq!(f.len(), 1, "still floating");
        f.update(LABEL_LIFE_SECS * 0.5 + 0.1);
        assert_eq!(f.len(), 0);
    }

    #[test]
    fn feedback_keeps_at_most_eight_labels() {
        let mut f = Feedback::default();
        for i in 0..10 {
            f.push_hit(TimingQuality::Good, (i as f32 * 10.0, 800.0));
        }
        assert_eq!(f.len(), 8);
        // The oldest two were dropped, so the first label left is the third push.
        assert_eq!(f.first_anchor_x(), Some(20.0));
    }

    #[test]
    fn streak_pulse_restarts_only_when_the_streak_grows() {
        let mut f = Feedback::default();
        assert_eq!(f.streak_scale(), 1.0, "at rest");
        f.note_streak(1);
        assert!(f.streak_scale() > 1.2, "a bigger streak pops");
        f.update(0.5);
        assert_eq!(f.streak_scale(), 1.0);
        f.note_streak(1);
        assert_eq!(f.streak_scale(), 1.0, "same streak does not pulse again");
        f.note_streak(0);
        f.note_streak(1);
        assert!(
            f.streak_scale() > 1.2,
            "a streak that broke and restarted pops"
        );
    }

    #[test]
    fn a_labels_panel_holds_it_with_room_around() {
        let line = TextStyle::H2.spec().line_height;
        let panel = panel_of(400.0, 500.0, 100.0);
        assert!(panel.x < 350.0 && panel.right() > 450.0);
        assert!(panel.y < 500.0 && panel.bottom() > 500.0 + line);
        assert_eq!(panel.x + panel.w / 2.0, 400.0);
    }

    #[test]
    fn each_quality_has_its_own_word_and_colour() {
        let pal = theme();
        assert_eq!(
            style_for(TimingQuality::Perfect),
            ("PERFECT", pal.accent_text)
        );
        assert_eq!(style_for(TimingQuality::Good), ("GOOD", pal.info));
        assert_eq!(style_for(TimingQuality::Okay), ("OKAY", pal.text_muted));
        assert_eq!(style_for(TimingQuality::Miss), ("MISS", pal.danger));
    }
}
