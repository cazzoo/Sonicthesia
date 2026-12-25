//! Settings rows that carry a control in their slot: a switch, a slider with its value, a
//! select. The section modules lay the rows out; these draw the row and the control and say
//! what changed.

use std::ops::RangeInclusive;

use neothesia_core::design::studio::{TextStyle, size};

use crate::gfx::{draw_styled, text_width};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::with_alpha;
use crate::ui::kit::overlay::{Overlays, select};
use crate::ui::kit::segmented::slider;
use crate::ui::kit::settings::{SettingRow, setting_row};
use crate::ui::kit::toggle::toggle;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const TOGGLE_W: f32 = 52.0;
/// The slot of a slider row: the track, a gap and the value.
pub const SLIDER_W: f32 = 360.0;
const VALUE_W: f32 = 96.0;
const VALUE_GAP: f32 = 18.0;

/// `rects[i]` is row `i` of `heights`, stacked from the top of `content`.
pub fn stack_rows(content: Rect, heights: &[f32]) -> Vec<Rect> {
    let mut y = content.y;
    heights
        .iter()
        .map(|h| {
            let r = Rect::new(content.x, y, content.w, *h);
            y += h;
            r
        })
        .collect()
}

/// The switch inside a row's control slot, right-aligned.
pub fn toggle_rect(slot: Rect) -> Rect {
    Rect::new(slot.right() - TOGGLE_W, slot.y, TOGGLE_W, slot.h)
}

/// A row with a switch: `Some(new)` when it flipped.
pub fn toggle_row(id: WidgetId, rect: Rect, row: &SettingRow, on: bool) -> Option<bool> {
    let slot = setting_row(id, rect, row);
    let mut value = on;
    toggle(
        id.with("switch"),
        toggle_rect(slot),
        &mut value,
        "",
        row.enabled,
    )
    .clicked
    .then_some(value)
}

/// Where the track and the value go in a slider row's slot.
pub fn slider_parts(slot: Rect) -> (Rect, Rect) {
    let value = Rect::new(slot.right() - VALUE_W, slot.y, VALUE_W, slot.h);
    let track = Rect::new(
        slot.x,
        slot.y,
        (slot.w - VALUE_GAP - VALUE_W).max(0.0),
        slot.h,
    );
    (track, value)
}

/// What a slider row did this frame.
pub struct SliderOut {
    /// The new value, when it moved.
    pub changed: Option<f32>,
    /// The knob is being held, so a release is the end of a drag.
    pub held: bool,
}

/// A row with a slider and its value. `shown` formats the value the slider holds right now.
#[allow(clippy::too_many_arguments)]
pub fn slider_row(
    id: WidgetId,
    rect: Rect,
    row: &SettingRow,
    value: f32,
    range: RangeInclusive<f32>,
    step: f32,
    shown: fn(f32) -> String,
) -> SliderOut {
    let slot = setting_row(id, rect, row);
    let (track, value_rect) = slider_parts(slot);
    let mut v = value;
    let res = slider(
        id.with("slider"),
        track,
        &mut v,
        range,
        step,
        "",
        |_| String::new(),
        row.enabled,
    );
    let p = theme();
    let text = shown(v);
    let style = TextStyle::BodyStrong;
    let alpha = if row.enabled { 1.0 } else { 0.4 };
    draw_styled(
        &text,
        value_rect.right() - text_width(&text, style),
        value_rect.y + (value_rect.h - style.spec().line_height) / 2.0,
        style,
        with_alpha(c(p.text), alpha),
    );
    SliderOut {
        changed: res.clicked.then_some(v),
        held: res.visual.pressed,
    }
}

/// A row with a select `w` wide: the chosen index, once, after the menu closes.
pub fn select_row(
    overlays: &mut Overlays,
    id: WidgetId,
    rect: Rect,
    row: &SettingRow,
    options: &[&str],
    selected: usize,
) -> Option<usize> {
    let slot = setting_row(id, rect, row);
    let r = Rect::new(
        slot.x,
        slot.y + (slot.h - size::CONTROL) / 2.0,
        slot.w,
        size::CONTROL,
    );
    select(
        id.with("select"),
        r,
        options,
        selected,
        overlays,
        row.enabled,
    )
}

/// Borrowed labels of owned option names, for the kit's `select`.
pub fn as_strs(names: &[String]) -> Vec<&str> {
    names.iter().map(String::as_str).collect()
}
