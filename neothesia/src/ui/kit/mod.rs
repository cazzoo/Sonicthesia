//! The Studio Stage component kit: immediate-mode widgets on the `gfx` shim.
//!
//! Each frame runs `begin_frame()`, the screen's widget calls, then `end_frame()`; `app.rs`
//! does the bracketing around a scene's `render()`, screens only call widgets. State
//! (tweens, focus, pointer layers) is thread-local, keyed by [`WidgetId`], pruned when a
//! widget is not drawn for a frame, and forgotten by [`reset`] on a scene change.

pub mod anim;
pub mod button;
pub mod containers;
pub mod display;
pub mod focus;
pub mod form;
pub mod gallery;
pub mod icon;
pub mod id;
pub mod images;
pub mod input;
pub mod media;
pub mod overlay;
pub mod interact;
pub mod progress;
pub mod segmented;
pub mod settings;
pub mod stage;
pub mod text_input;
pub mod toast;
pub mod toggle;

#[allow(unused_imports)] // consumed by the components of later tasks
pub use anim::tween;
#[allow(unused_imports)]
pub use focus::{claim_keys, consume, focus, focused, is_focused, keyboard_mode};
#[allow(unused_imports)]
pub use id::WidgetId;
#[allow(unused_imports)]
pub use input::{FrameInput, input};
#[allow(unused_imports)]
pub use interact::{
    Layer, Response, Visual, block_rect, interact, modal_rect, paint_focus_ring, with_layer,
};

/// Capture this frame's input from `gfx` and start the frame.
pub fn begin_frame() {
    begin_frame_with(input::capture());
}

/// Start a frame with the given input (tests and the gallery).
pub fn begin_frame_with(frame: FrameInput) {
    debug_assert!(
        !input::in_frame(),
        "kit::begin_frame called inside a kit frame: app.rs owns begin_frame/end_frame"
    );
    input::set(frame);
    input::set_in_frame(true);
    anim::begin_frame();
    interact::begin_frame();
    focus::begin_frame();
    segmented::grabs_begin_frame();
    containers::begin_frame();
}

/// Hide the gfx pointer buttons from legacy scenes while the pointer is over a toast or
/// overlay. Call before the scene's `update`; the kit still sees the raw input.
pub fn suppress_legacy_pointer_if_blocked(pos: (f32, f32)) {
    if interact::page_pointer_blocked(pos) {
        crate::gfx::suppress_pointer();
    }
}

/// Resolve focus keys, drop state of widgets that were not drawn, and commit the pointer
/// layers for the next frame.
pub fn end_frame() {
    overlay::draw_deferred();
    focus::end_frame(interact::prev_modal_layer());
    anim::end_frame();
    interact::end_frame();
    segmented::grabs_end_frame();
    containers::end_frame();
    input::set_in_frame(false);
}

/// Forget focus, tweens, scroll and overlays (scene change).
pub fn reset() {
    anim::reset();
    focus::reset();
    interact::reset();
    segmented::grabs_reset();
    containers::reset();
    overlay::reset();
    gallery::forget_images();
}

#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use crate::gfx::KeyCode;

    #[test]
    #[should_panic(expected = "inside a kit frame")]
    fn nested_begin_frame_is_a_bug() {
        begin_frame_with(FrameInput::default());
        begin_frame_with(FrameInput::default());
    }

    /// One kit frame: input, the widget calls in `f`, then the end of frame.
    pub fn frame(input: FrameInput, f: impl FnOnce()) {
        begin_frame_with(input);
        f();
        end_frame();
    }

    /// Every styled text drawn by `f` in one kit frame at `pct` % text size.
    pub fn drawn_at_scale(pct: u16, f: impl FnOnce()) -> Vec<crate::gfx::record::Drawn> {
        neothesia_core::design::studio::with_text_scale(pct, || {
            reset();
            let drawn = crate::gfx::record::capture(|| frame(FrameInput::default(), f));
            reset();
            drawn
        })
    }

    /// Texts that straddle the edge of one of `containers`: a text that touches a container
    /// must lie fully inside it. (Text outside every container is not checked.)
    pub fn texts_crossing(texts: &[crate::gfx::record::Drawn], containers: &[(&str, crate::ui::layout::Rect)]) -> Vec<String> {
        const EPS: f32 = 0.6;
        let mut found = Vec::new();
        for t in texts {
            for (name, c) in containers {
                let overlaps = t.x < c.right() && t.x + t.w > c.x && t.y < c.bottom() && t.y + t.h > c.y;
                let inside = t.x >= c.x - EPS && t.x + t.w <= c.right() + EPS && t.y >= c.y - EPS && t.y + t.h <= c.bottom() + EPS;
                if overlaps && !inside {
                    found.push(format!("{:?} ({:.0},{:.0} {:.0}x{:.0}) leaves {name} ({:.0},{:.0} {:.0}x{:.0})", t.text, t.x, t.y, t.w, t.h, c.x, c.y, c.w, c.h));
                }
            }
        }
        found
    }

    /// Pairs of texts that overlap (their glyph boxes: the line box less a margin top and bottom).
    pub fn texts_overlapping(texts: &[crate::gfx::record::Drawn]) -> Vec<String> {
        let glyphs = |t: &crate::gfx::record::Drawn| (t.x, t.x + t.w, t.y + t.h * 0.15, t.y + t.h * 0.85);
        let mut found = Vec::new();
        for (i, a) in texts.iter().enumerate() {
            for b in &texts[i + 1..] {
                let (a0, a1, at, ab) = glyphs(a);
                let (b0, b1, bt, bb) = glyphs(b);
                if a0.max(b0) < a1.min(b1) - 1.0 && at.max(bt) < ab.min(bb) - 1.0 {
                    found.push(format!("{:?} ({:.0},{:.0}) overlaps {:?} ({:.0},{:.0})", a.text, a.x, a.y, b.text, b.x, b.y));
                }
            }
        }
        found
    }

    /// Fail with every problem found, naming the state they were found in.
    pub fn assert_no_problems(state: &str, problems: Vec<String>) {
        assert!(problems.is_empty(), "{state}:\n  {}", problems.join("\n  "));
    }

    pub fn keys(keys: &[KeyCode]) -> FrameInput {
        FrameInput {
            keys: keys.to_vec(),
            ..FrameInput::default()
        }
    }

    pub fn shift_keys(keys: &[KeyCode]) -> FrameInput {
        FrameInput {
            shift: true,
            ..self::keys(keys)
        }
    }

    pub fn at(x: f32, y: f32) -> FrameInput {
        FrameInput {
            pointer: (x, y),
            ..FrameInput::default()
        }
    }

    pub fn press(x: f32, y: f32) -> FrameInput {
        FrameInput {
            primary_pressed: true,
            primary_down: true,
            ..at(x, y)
        }
    }

    pub fn release(x: f32, y: f32) -> FrameInput {
        FrameInput {
            primary_released: true,
            ..at(x, y)
        }
    }
}
