//! Where every play-screen control sits, as plain rectangles on the 1920×1080 canvas.
//! The same rectangle draws a control and hit-tests it.

use crate::ui::kit;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    /// Edges count as inside.
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.right() && y >= self.y && y <= self.bottom()
    }

    #[cfg(test)]
    pub fn inset(&self, d: f32) -> Rect {
        Rect::new(self.x + d, self.y + d, self.w - 2.0 * d, self.h - 2.0 * d)
    }

    /// The same rectangle for the kit's painters.
    pub fn kit(&self) -> crate::ui::layout::Rect {
        crate::ui::layout::Rect::new(self.x, self.y, self.w, self.h)
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }

    /// Strict overlap: rectangles that only touch do not intersect.
    #[cfg(test)]
    pub fn intersects(&self, o: &Rect) -> bool {
        self.x < o.right() && o.x < self.right() && self.y < o.bottom() && o.y < self.bottom()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct HudLayout {
    pub score_card: Rect,
    /// Where the song title and subtitle are centred.
    pub title_area: Rect,
    pub pill: Rect,
    pub speed_minus: Rect,
    pub speed_value: Rect,
    pub speed_plus: Rect,
    pub play: Rect,
    pub wait: Rect,
    pub looped: Rect,
    pub volume: Rect,
    pub settings: Rect,
    pub close: Rect,
    /// The Hands control under the score card: left, both, right.
    pub hands: [Rect; 3],
    /// The hit area of the vertical timeline (the drawn track is a thin line in its middle).
    pub timeline_track: Rect,
    pub popover_anchor_volume: Rect,
    pub popover_anchor_settings: Rect,
}

/// `keyboard_top` is the top edge of the on-screen keyboard; the timeline ends 44 px above it,
/// which leaves room for the elapsed time label. `text_scale` is the active text scale
/// (1.0, 1.15 or 1.3): the score card, the pill and the title grow with it.
pub fn hud_layout(canvas_w: f32, canvas_h: f32, keyboard_top: f32, text_scale: f32) -> HudLayout {
    const MARGIN: f32 = 40.0;
    const PAD: f32 = 16.0;
    const GROUP_GAP: f32 = 44.0;
    const CHIP_GAP: f32 = 28.0;
    const ITEM: f32 = 44.0;
    const PLAY: f32 = 56.0;
    const CARD_PAD: f32 = 22.0;
    const CARD_ROW_GAP: f32 = 12.0;
    const CARD_CONTENT: f32 = 112.0;
    const CARD_W: f32 = 280.0;
    const SPEED_W: f32 = 84.0;
    const TIMELINE_GAP: f32 = 110.0;
    const TIMELINE_W: f32 = 40.0;
    const TITLE_ROWS: f32 = 56.0;
    const HANDS_GAP: f32 = 12.0;
    const HANDS_W: f32 = 156.0;
    const HANDS_H: f32 = 48.0;
    let s = text_scale;

    // The card holds an overline, the score (H1), then an overline and a value (28 px): the
    // line heights grow with the text scale, the padding and the row gap do not.
    let score_card = Rect::new(
        MARGIN,
        MARGIN,
        CARD_W * s,
        2.0 * CARD_PAD + CARD_ROW_GAP + CARD_CONTENT * s,
    );
    let close = Rect::new(canvas_w - MARGIN - 48.0, MARGIN, 48.0, 48.0);

    // The title is centred on the canvas, between the score card and the close button.
    let cx = canvas_w / 2.0;
    let half = (cx - (score_card.right() + 24.0))
        .min(close.x - 24.0 - cx)
        .max(0.0);
    let title_area = Rect::new(cx - half, 28.0, 2.0 * half, TITLE_ROWS * s);

    let wait_w = kit::stage::toggle_chip_width("Wait");
    let loop_w = kit::stage::toggle_chip_width("Loop");
    let speed_w = SPEED_W * s;
    let pill_h = 16.0 + 48.0 * s;
    let total = PAD
        + ITEM
        + speed_w
        + ITEM
        + GROUP_GAP
        + PLAY
        + GROUP_GAP
        + wait_w
        + CHIP_GAP
        + loop_w
        + GROUP_GAP
        + ITEM
        + CHIP_GAP
        + ITEM
        + PAD;
    let mut pill_y = 108.0 + 40.0 * (s - 1.0);
    // A large text scale on a narrow canvas: the pill would run under the score card, so it
    // drops below the card.
    if (canvas_w - total) / 2.0 < score_card.right() + 24.0 {
        pill_y = pill_y.max(score_card.bottom() + 16.0);
    }
    let pill = Rect::new((canvas_w - total) / 2.0, pill_y, total, pill_h);

    let mut x = pill.x + PAD;
    let mut take = |w: f32, h: f32, gap_after: f32| {
        let r = Rect::new(x, pill_y + (pill_h - h) / 2.0, w, h);
        x += w + gap_after;
        r
    };
    let speed_minus = take(ITEM, ITEM, 0.0);
    let speed_value = take(speed_w, ITEM.max(48.0 * s), 0.0);
    let speed_plus = take(ITEM, ITEM, GROUP_GAP);
    let play = take(PLAY, PLAY, GROUP_GAP);
    let wait = take(wait_w, ITEM, CHIP_GAP);
    let looped = take(loop_w, ITEM, GROUP_GAP);
    let volume = take(ITEM, ITEM, CHIP_GAP);
    let settings = take(ITEM, ITEM, 0.0);

    let part = HANDS_W * s / 3.0;
    let hands = [0.0, 1.0, 2.0].map(|i| {
        Rect::new(
            MARGIN + i * part,
            score_card.bottom() + HANDS_GAP,
            part,
            HANDS_H * s,
        )
    });

    // Clear of the Hands control and the time label above the track at every text scale.
    let top = score_card.bottom() + TIMELINE_GAP;
    let bottom = (keyboard_top - 44.0).min(canvas_h);
    let timeline_track = Rect::new(MARGIN, top, TIMELINE_W, (bottom - top).max(0.0));

    HudLayout {
        score_card,
        title_area,
        pill,
        speed_minus,
        speed_value,
        speed_plus,
        play,
        wait,
        looped,
        volume,
        settings,
        close,
        hands,
        timeline_track,
        popover_anchor_volume: volume,
        popover_anchor_settings: settings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn controls(l: &HudLayout) -> Vec<(&'static str, Rect)> {
        vec![
            ("speed_minus", l.speed_minus),
            ("speed_value", l.speed_value),
            ("speed_plus", l.speed_plus),
            ("play", l.play),
            ("wait", l.wait),
            ("looped", l.looped),
            ("volume", l.volume),
            ("settings", l.settings),
            ("close", l.close),
            ("hand_left", l.hands[0]),
            ("hand_both", l.hands[1]),
            ("hand_right", l.hands[2]),
            ("timeline_track", l.timeline_track),
        ]
    }

    #[test]
    fn layout_controls_are_big_enough_and_inside() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        for (name, r) in controls(&l) {
            // The timeline is a strip: its handles grab within 14 px.
            let min = if name == "timeline_track" { 40.0 } else { 44.0 };
            assert!(r.w >= min && r.h >= min, "{name} is {}x{}", r.w, r.h);
            assert!(
                r.x >= 0.0 && r.y >= 0.0 && r.right() <= 1920.0 && r.bottom() <= 1080.0,
                "{name} leaves the canvas: {r:?}"
            );
        }
    }

    #[test]
    fn layout_controls_do_not_overlap() {
        let l = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        let mut all = controls(&l);
        all.push(("score_card", l.score_card));
        all.push(("title_area", l.title_area));
        for (i, (a_name, a)) in all.iter().enumerate() {
            for (b_name, b) in all.iter().skip(i + 1) {
                assert!(!a.intersects(b), "{a_name} overlaps {b_name}");
            }
        }
        for (name, r) in [
            ("score_card", l.score_card),
            ("close", l.close),
            ("title_area", l.title_area),
        ] {
            assert!(!l.pill.intersects(&r), "pill overlaps {name}");
        }
        // The pill is centred and every pill control sits inside it.
        assert!((l.pill.center().0 - 960.0).abs() < 0.5);
        for (name, r) in [
            ("speed_minus", l.speed_minus),
            ("settings", l.settings),
            ("play", l.play),
        ] {
            assert!(
                r.x >= l.pill.x && r.right() <= l.pill.right(),
                "{name} outside the pill"
            );
        }
        // The timeline stops 44 px above the keys, for the elapsed time label.
        assert_eq!(l.timeline_track.bottom(), 800.0);
    }

    #[test]
    fn hud_layout_holds_at_every_width() {
        for w in [1440.0, 1920.0, 2560.0] {
            let l = hud_layout(w, 1080.0, 844.0, 1.0);
            let mut all = controls(&l);
            all.push(("score_card", l.score_card));
            all.push(("title_area", l.title_area));
            all.push(("pill", l.pill));
            for (name, r) in &all {
                assert!(
                    r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= 1080.0,
                    "{name} leaves the {w} canvas: {r:?}"
                );
            }
            // The pill holds the controls, so it is left out of the pairwise check.
            let flat: Vec<_> = all.iter().filter(|(n, _)| *n != "pill").collect();
            for (i, (a_name, a)) in flat.iter().enumerate() {
                for (b_name, b) in flat.iter().skip(i + 1) {
                    assert!(!a.intersects(b), "{a_name} overlaps {b_name} at {w}");
                }
            }
            for (name, r) in [("score_card", l.score_card), ("close", l.close)] {
                assert!(!l.pill.intersects(&r), "pill overlaps {name} at {w}");
            }
            assert!((l.pill.center().0 - w / 2.0).abs() < 0.5);
            assert!(l.timeline_track.bottom() <= 800.0);
            for (name, r) in [
                ("speed_minus", l.speed_minus),
                ("speed_plus", l.speed_plus),
                ("play", l.play),
                ("wait", l.wait),
                ("looped", l.looped),
                ("volume", l.volume),
                ("settings", l.settings),
                ("close", l.close),
                ("hand_left", l.hands[0]),
                ("hand_both", l.hands[1]),
                ("hand_right", l.hands[2]),
            ] {
                assert!(
                    r.w >= 44.0 && r.h >= 44.0,
                    "{name} is {}x{} at {w}",
                    r.w,
                    r.h
                );
            }
        }
    }

    #[test]
    fn hud_layout_grows_with_text_scale() {
        use neothesia_core::design::studio::with_text_scale;
        let base = hud_layout(1920.0, 1080.0, 844.0, 1.0);
        assert_eq!(base.score_card.w, 280.0);
        assert_eq!(base.score_card.h, 168.0);
        assert_eq!(base.pill.y, 108.0);
        assert_eq!(base.speed_value.w, 84.0);
        with_text_scale(130, || {
            let big = hud_layout(1920.0, 1080.0, 844.0, 1.3);
            assert!(
                (big.score_card.w - 364.0).abs() < 0.01,
                "{}",
                big.score_card.w
            );
            assert!((big.pill.y - 120.0).abs() < 0.01, "{}", big.pill.y);
            assert!(big.score_card.h > base.score_card.h);
            assert!(
                big.pill.w > base.pill.w,
                "the chips and the speed value grow"
            );
        });
    }

    #[test]
    fn hud_layout_holds_at_every_text_scale_and_width() {
        use neothesia_core::design::studio::with_text_scale;
        for pct in [100u16, 115, 130] {
            with_text_scale(pct, || {
                for w in [1440.0, 1920.0, 2560.0] {
                    let l = hud_layout(w, 1080.0, 844.0, pct as f32 / 100.0);
                    let mut all = controls(&l);
                    all.push(("score_card", l.score_card));
                    all.push(("title_area", l.title_area));
                    all.push(("pill", l.pill));
                    for (name, r) in &all {
                        assert!(
                            r.x >= 0.0 && r.y >= 0.0 && r.right() <= w && r.bottom() <= 1080.0,
                            "{name} leaves the {w} canvas at {pct}%: {r:?}"
                        );
                    }
                    let flat: Vec<_> = all.iter().filter(|(n, _)| *n != "pill").collect();
                    for (i, (a_name, a)) in flat.iter().enumerate() {
                        for (b_name, b) in flat.iter().skip(i + 1) {
                            assert!(
                                !a.intersects(b),
                                "{a_name} overlaps {b_name} at {w} and {pct}%"
                            );
                        }
                    }
                    for (name, r) in [
                        ("score_card", l.score_card),
                        ("close", l.close),
                        ("timeline", l.timeline_track),
                    ] {
                        assert!(
                            !l.pill.intersects(&r),
                            "pill overlaps {name} at {w} and {pct}%"
                        );
                    }
                    assert!(l.title_area.w > 0.0, "the title has room at {w} and {pct}%");
                    assert!(
                        (l.title_area.center().0 - w / 2.0).abs() < 0.5,
                        "the title is centred"
                    );
                }
            });
        }
    }

    #[test]
    fn the_hands_control_sits_under_the_score_card_above_the_time_label() {
        use neothesia_core::design::studio::{TextStyle, with_text_scale};
        for (pct, w) in [
            (100u16, 1440.0),
            (115, 1920.0),
            (130, 1440.0),
            (130, 2560.0),
        ] {
            with_text_scale(pct, || {
                let s = pct as f32 / 100.0;
                let l = hud_layout(w, 1080.0, 844.0, s);
                let [left, _, right] = l.hands;
                assert_eq!((left.x, left.y), (40.0, l.score_card.bottom() + 12.0));
                assert!((right.right() - left.x - 156.0 * s).abs() < 0.01);
                assert!((left.h - 48.0 * s).abs() < 0.01);
                // The remaining time sits 6 px above the track.
                let label_top = l.timeline_track.y - 6.0 - TextStyle::Caption.spec().line_height;
                assert!(
                    left.bottom() < label_top,
                    "{pct}%: {left:?} and {label_top}"
                );
                for part in l.hands {
                    assert!(!part.intersects(&l.pill), "the pill at {w} and {pct}%");
                }
            });
        }
    }

    #[test]
    fn rect_contains_edges() {
        let r = Rect::new(10.0, 20.0, 30.0, 40.0);
        assert!(r.contains(10.0, 20.0));
        assert!(r.contains(40.0, 60.0));
        assert!(!r.contains(9.9, 30.0));
        assert!(!r.contains(20.0, 60.1));
        assert_eq!(r.center(), (25.0, 40.0));
        assert_eq!(r.inset(5.0), Rect::new(15.0, 25.0, 20.0, 30.0));
        assert!(
            !r.intersects(&Rect::new(40.0, 20.0, 10.0, 10.0)),
            "touching is not overlapping"
        );
        assert!(r.intersects(&Rect::new(39.0, 20.0, 10.0, 10.0)));
    }
}
