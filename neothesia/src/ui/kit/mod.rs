//! The Studio Stage component kit: immediate-mode widgets on the `gfx` shim.
//!
//! Each frame runs `begin_frame()`, the screen's widget calls, then `end_frame()`; `app.rs`
//! does the bracketing around a scene's `render()`, screens only call widgets. State
//! (tweens, focus, pointer layers) is thread-local, keyed by [`WidgetId`], pruned when a
//! widget is not drawn for a frame, and forgotten by [`reset`] on a scene change.

pub mod anim;
pub mod button;
pub mod choice_grid;
pub mod code_editor;
pub mod containers;
pub mod display;
pub mod focus;
pub mod form;
pub mod gallery;
pub mod icon;
pub mod id;
pub mod images;
pub mod input;
pub mod interact;
pub mod media;
pub mod overlay;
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

/// Paint the tooltips queued so far. Call after the scene and before the toasts, so a toast
/// covers a tooltip. [`end_frame`] still paints any tooltip queued after this call.
pub fn draw_deferred_tooltips() {
    overlay::draw_deferred();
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
    pub fn texts_crossing(
        texts: &[crate::gfx::record::Drawn],
        containers: &[(&str, crate::ui::layout::Rect)],
    ) -> Vec<String> {
        const EPS: f32 = 0.6;
        let mut found = Vec::new();
        for t in texts {
            for (name, c) in containers {
                let overlaps =
                    t.x < c.right() && t.x + t.w > c.x && t.y < c.bottom() && t.y + t.h > c.y;
                let inside = t.x >= c.x - EPS
                    && t.x + t.w <= c.right() + EPS
                    && t.y >= c.y - EPS
                    && t.y + t.h <= c.bottom() + EPS;
                if overlaps && !inside {
                    found.push(format!(
                        "{:?} ({:.0},{:.0} {:.0}x{:.0}) leaves {name} ({:.0},{:.0} {:.0}x{:.0})",
                        t.text, t.x, t.y, t.w, t.h, c.x, c.y, c.w, c.h
                    ));
                }
            }
        }
        found
    }

    /// Copy the app writes with a "\u{2026}" of its own (a busy state, a placeholder, a menu item
    /// that opens a dialog). These are whole strings, not cuts.
    const COPY_WITH_ELLIPSIS: &[&str] = &[
        "Search songs, lessons\u{2026}",
        "C D E \u{2026} H",
        "Starting the microphone\u{2026}",
        "Looking for songs\u{2026}",
        "Scanning your folders\u{2026}",
        "Scanning song folders\u{2026}",
        "Reading presets\u{2026}",
        "Calibrate\u{2026}",
        "Reset settings\u{2026}",
        "Forget\u{2026}",
        "Delete\u{2026}",
        "Coming\u{2026}",
        "Delete account\u{2026}",
        "Importing\u{2026}",
        "Import\u{2026}",
        "Remove\u{2026}",
        "Saving\u{2026}",
        "Loading\u{2026}",
        "Stay quiet\u{2026}",
        "Uploading\u{2026}",
        "Preparing audio\u{2026}",
        "Reading the file\u{2026}",
        "Checking your transcription\u{2026}",
        "Looking for a keyboard\u{2026}",
        "Looking for more devices\u{2026}",
    ];

    /// Drawn texts that were cut with a "\u{2026}". A text is let through when it is one of the
    /// app's own strings that ends in "\u{2026}", or when what comes before its "\u{2026}" is the start
    /// of a string in `allowed`. `allowed` lists text the player or another player supplied
    /// (titles, names, folders, devices) that cannot fit; it never lists app copy.
    pub fn texts_cut(texts: &[crate::gfx::record::Drawn], allowed: &[&str]) -> Vec<String> {
        let lower = |s: &str| s.to_lowercase();
        texts
            .iter()
            .filter(|t| t.text.contains('\u{2026}'))
            .filter(|t| {
                let shown = lower(&t.text);
                if COPY_WITH_ELLIPSIS.iter().any(|c| lower(c) == shown) {
                    return false;
                }
                let head = shown
                    .split('\u{2026}')
                    .next()
                    .unwrap_or("")
                    .trim_end()
                    .to_string();
                !(!head.is_empty() && allowed.iter().any(|a| lower(a).starts_with(&head)))
            })
            .map(|t| {
                format!(
                    "{:?} ({:.0},{:.0} {:.0}x{:.0}) is cut",
                    t.text, t.x, t.y, t.w, t.h
                )
            })
            .collect()
    }

    /// Pairs of texts that overlap (their glyph boxes: the line box less a margin top and bottom).
    pub fn texts_overlapping(texts: &[crate::gfx::record::Drawn]) -> Vec<String> {
        let glyphs =
            |t: &crate::gfx::record::Drawn| (t.x, t.x + t.w, t.y + t.h * 0.15, t.y + t.h * 0.85);
        let mut found = Vec::new();
        for (i, a) in texts.iter().enumerate() {
            for b in &texts[i + 1..] {
                let (a0, a1, at, ab) = glyphs(a);
                let (b0, b1, bt, bb) = glyphs(b);
                if a0.max(b0) < a1.min(b1) - 1.0 && at.max(bt) < ab.min(bb) - 1.0 {
                    found.push(format!(
                        "{:?} ({:.0},{:.0}) overlaps {:?} ({:.0},{:.0})",
                        a.text, a.x, a.y, b.text, b.x, b.y
                    ));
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
