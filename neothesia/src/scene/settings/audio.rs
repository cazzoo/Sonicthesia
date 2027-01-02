//! Audio: the volumes of the built-in synth, and a note on the audio device.

use neothesia_core::design::studio::space;

use super::controls::{SLIDER_W, slider_row, stack_rows};
use super::data::{Values, midi_output, output_label};
use super::view::{Cards, Outcome, id};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::display::{ChipTone, NoticeLead, NoticeProps, notice, notice_height};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_height, settings_card, settings_card_content,
    settings_card_content_w, settings_card_height,
};
use crate::ui::layout::Rect;

const NOTICE_GAP: f32 = space::S12;
const LINK_PAD_Y: f32 = space::S8;

fn volume_row(field: Field, enabled: bool) -> SettingRow<'static> {
    let (title, help, leading) = match field {
        Field::Main => (
            "Main volume",
            "Everything the built-in synth plays.",
            Icon::Speaker,
        ),
        Field::Song => (
            "Song",
            "Notes the app plays for you, such as the other hand.",
            Icon::Music,
        ),
    };
    SettingRow {
        title,
        help: Some(help),
        leading: Some(leading),
        control_w: SLIDER_W,
        first: field == Field::Main,
        enabled,
        ..Default::default()
    }
}

fn device_row() -> SettingRow<'static> {
    SettingRow {
        title: "System default output",
        help: Some(crate::wording::here(
            "Sonicthesia plays through your computer's default output. Change it in your system settings.",
            "Sonicthesia plays through your device's default output. Change it in your system settings.",
        )),
        leading: Some(Icon::Monitor),
        first: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Field {
    Main,
    Song,
}

const FIELDS: [Field; 2] = [Field::Main, Field::Song];

fn link_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Change sound output in MIDI",
        kind: ButtonKind::Link,
        size: ButtonSize::Medium,
        ..Default::default()
    }
}

fn notice_body(output: &str) -> String {
    format!(
        "These volumes are for the built-in synth. Your sound output is {}, a MIDI output.",
        output_label(output)
    )
}

fn notice_props(body: &str) -> NoticeProps<'_> {
    NoticeProps {
        tone: ChipTone::Info,
        lead: NoticeLead::Icon(Icon::Info),
        title: None,
        body,
    }
}

/// Where everything on Audio is, for a body `rect`.
pub(super) struct Layout {
    pub cards: [Rect; 2],
    /// The MIDI-output note, when the sound goes to a MIDI port.
    pub notice: Option<Rect>,
    pub rows: [Rect; 2],
    pub link: Option<Rect>,
    pub device: Rect,
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let midi = midi_output(values.output.as_deref()).map(notice_body);
    let notice_h = midi
        .as_ref()
        .map(|b| notice_height(inner, &notice_props(b)) + NOTICE_GAP);
    let link_h = midi
        .as_ref()
        .map(|_| ButtonSize::Medium.height() + 2.0 * LINK_PAD_Y);
    let row_hs = FIELDS.map(|f| setting_row_height(&volume_row(f, true), inner));
    let device_h = setting_row_height(&device_row(), inner);

    let volume_h = notice_h.unwrap_or(0.0) + row_hs.iter().sum::<f32>() + link_h.unwrap_or(0.0);
    let mut stack = Cards::new(rect);
    let volume = stack.next(settings_card_height(volume_h));
    let device = stack.next(settings_card_height(device_h));

    let body = settings_card_content(volume);
    let device_body = settings_card_content(device);
    let rows_top = Rect::new(body.x, body.y + notice_h.unwrap_or(0.0), body.w, 0.0);
    let rows = stack_rows(rows_top, &row_hs);
    let link = link_h.map(|h| {
        let top = rows[1].bottom();
        Rect::new(
            body.x,
            top + LINK_PAD_Y,
            button_width(&link_button()),
            h - 2.0 * LINK_PAD_Y,
        )
    });
    Layout {
        cards: [volume, device],
        notice: notice_h.map(|h| Rect::new(body.x, body.y, body.w, h - NOTICE_GAP)),
        rows: [rows[0], rows[1]],
        link,
        device: Rect::new(device_body.x, device_body.y, device_body.w, device_h),
    }
}

/// The height of the two cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    let l = layout(values, Rect::new(0.0, 0.0, w, 0.0));
    l.cards[1].bottom() - l.cards[0].y
}

fn percent(v: f32) -> String {
    format!("{}%", (v * 100.0).round() as i32)
}

pub fn draw(values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(values, rect);
    let midi = midi_output(values.output.as_deref()).map(notice_body);

    settings_card(l.cards[0], "Volume");
    if let (Some(r), Some(body)) = (l.notice, &midi) {
        notice(r, &notice_props(body));
    }
    let enabled = midi.is_none();
    let gains = [values.audio_gain, values.playback_gain];
    for ((field, row), gain) in FIELDS.into_iter().zip(l.rows).zip(gains) {
        let res = slider_row(
            id("volume").with(field as u8),
            row,
            &volume_row(field, enabled),
            gain,
            0.0..=1.0,
            0.05,
            percent,
        );
        if let Some(v) = res.changed {
            out.interactions.push(match field {
                Field::Main => SettingsInteraction::AudioGainChanged(v),
                Field::Song => SettingsInteraction::PlaybackGainChanged(v),
            });
        }
    }
    if let Some(r) = l.link
        && button(id("to_midi"), r, &link_button()).clicked
    {
        out.interactions.push(SettingsInteraction::ShowSection(
            super::SettingsSection::Midi,
        ));
    }

    settings_card(l.cards[1], "Audio device");
    setting_row(id("device"), l.device, &device_row());
}
