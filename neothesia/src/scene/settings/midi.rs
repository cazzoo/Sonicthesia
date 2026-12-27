//! MIDI: where the notes go, how key pressure shapes the sound, and the piano range.

use super::controls::{
    SLIDER_W, TOGGLE_W, as_strs, select_row, slider_row, stack_rows, toggle_row,
};
use super::data::{RANGE_PRESETS, Values, output_options, range_caption, range_preset};
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::gfx::{draw_styled, text_width};
use crate::settings::SettingsInteraction;
use neothesia_core::design::studio::{TextStyle, space};

use crate::ui::kit::segmented::segmented_fit_pick;
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_control, setting_row_height, settings_card,
    settings_card_content, settings_card_content_w, settings_card_height,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const OUTPUT_HELP: &str = "Built-in synth plays the sound chosen in Piano sound. A MIDI output sends your notes to another instrument or app.";
const SELECT_W: f32 = 340.0;
const SEGMENT_W: f32 = 260.0;
const CAPTION_GAP: f32 = space::S8;

fn output_row() -> SettingRow<'static> {
    SettingRow {
        title: "Sound output",
        help: Some(OUTPUT_HELP),
        control_w: SELECT_W,
        first: true,
        ..Default::default()
    }
}

fn pressure_row() -> SettingRow<'static> {
    SettingRow {
        title: "Pressure controls volume",
        help: Some("Play louder by pressing harder. Off plays every note at the same volume."),
        control_w: TOGGLE_W,
        first: true,
        ..Default::default()
    }
}

fn base_row(enabled: bool) -> SettingRow<'static> {
    SettingRow {
        title: "Base volume",
        help: Some("The volume of the softest note."),
        control_w: SLIDER_W,
        enabled,
        ..Default::default()
    }
}

fn sensitivity_row(enabled: bool) -> SettingRow<'static> {
    SettingRow {
        title: "Pressure sensitivity",
        help: Some("How much harder presses add."),
        control_w: SLIDER_W,
        enabled,
        ..Default::default()
    }
}

fn range_row() -> SettingRow<'static> {
    SettingRow {
        title: "Keys shown",
        help: Some("Match your piano, so the falling notes line up with your keys."),
        control_w: SEGMENT_W,
        first: true,
        ..Default::default()
    }
}

fn caption_h() -> f32 {
    CAPTION_GAP + TextStyle::Caption.spec().line_height
}

/// Where everything on MIDI is, for a body `rect`.
pub(super) struct Layout {
    pub cards: [Rect; 3],
    pub output: Rect,
    pub pressure: Rect,
    pub base: Rect,
    pub sensitivity: Rect,
    pub range: Rect,
    /// The segmented control of the range row.
    pub segments: Rect,
    pub caption: Rect,
}

pub(super) fn layout(rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let heights = [
        setting_row_height(&output_row(), inner),
        setting_row_height(&pressure_row(), inner),
        setting_row_height(&base_row(true), inner),
        setting_row_height(&sensitivity_row(true), inner),
        setting_row_height(&range_row(), inner),
    ];
    let mut stack = Cards::new(rect);
    let output_card = stack.next(settings_card_height(heights[0]));
    let pressure_card = stack.next(settings_card_height(heights[1] + heights[2] + heights[3]));
    let range_card = stack.next(settings_card_height(heights[4] + caption_h()));

    let output = stack_rows(settings_card_content(output_card), &heights[..1])[0];
    let pressure = stack_rows(settings_card_content(pressure_card), &heights[1..4]);
    let range = stack_rows(settings_card_content(range_card), &heights[4..])[0];
    let slot = setting_row_control(range, &range_row());
    Layout {
        cards: [output_card, pressure_card, range_card],
        output,
        pressure: pressure[0],
        base: pressure[1],
        sensitivity: pressure[2],
        range,
        segments: slot,
        caption: Rect::new(
            slot.x,
            range.bottom() + CAPTION_GAP,
            slot.w,
            TextStyle::Caption.spec().line_height,
        ),
    }
}

/// The height of the three cards at width `w`.
pub fn height(w: f32) -> f32 {
    let l = layout(Rect::new(0.0, 0.0, w, 0.0));
    l.cards[2].bottom() - l.cards[0].y
}

fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(rect);

    settings_card(l.cards[0], "Output");
    let (labels, selected) = output_options(&values.outputs, values.output.as_deref());
    if let Some(i) = select_row(
        &mut ui.overlays,
        id("output"),
        l.output,
        &output_row(),
        &as_strs(&labels),
        selected,
    ) && let Some(stored) = values.outputs.get(i)
    {
        out.interactions
            .push(SettingsInteraction::OutputDeviceSelected(stored.clone()));
    }

    settings_card(l.cards[1], "Key pressure");
    if let Some(on) = toggle_row(
        id("pressure"),
        l.pressure,
        &pressure_row(),
        values.velocity_enabled,
    ) {
        out.interactions
            .push(SettingsInteraction::VelocityEnabledToggled(on));
    }
    let on = values.velocity_enabled;
    if let Some(v) = slider_row(
        id("base_volume"),
        l.base,
        &base_row(on),
        values.velocity_min,
        0.0..=1.0,
        0.05,
        percent,
    )
    .changed
    {
        out.interactions
            .push(SettingsInteraction::VelocityMinChanged(v));
    }
    let sensitivity = slider_row(
        id("sensitivity"),
        l.sensitivity,
        &sensitivity_row(on),
        values.pressure_sensitivity,
        0.0..=2.0,
        0.05,
        percent,
    );
    if let Some(v) = sensitivity.changed {
        out.interactions
            .push(SettingsInteraction::PressureSensitivityChanged(v));
    }

    settings_card(l.cards[2], "Piano range");
    setting_row(id("range_row"), l.range, &range_row());
    let range = values.piano_range.0..=values.piano_range.1;
    let current = range_preset(range.clone());
    let labels = RANGE_PRESETS.map(|p| p.2);
    if let Some(i) = segmented_fit_pick(id("range"), l.segments, &labels, current, false, true)
        && current != Some(i)
    {
        let (lo, hi, _) = RANGE_PRESETS[i];
        out.interactions
            .push(SettingsInteraction::PianoRangeChanged(lo, hi));
    }
    let caption = range_caption(&range, &values.note_style);
    draw_styled(
        &caption,
        l.caption.right() - text_width(&caption, TextStyle::Caption),
        l.caption.y,
        TextStyle::Caption,
        c(theme().text_muted),
    );
}
