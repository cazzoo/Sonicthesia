//! General: the setup at a glance (each row opens its section), run setup again, and reset.

use neothesia_core::design::studio::radius;

use super::data::{GlanceRow, Values};
use super::view::{Cards, Outcome, SettingsUi, id};
use crate::gfx::{Color, draw_rounded_rectangle};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_control, setting_row_height, settings_card,
    settings_card_content, settings_card_content_w, settings_card_height,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const CHEVRON: f32 = 24.0;
const SETUP_HELP: &str = "Walk through your keyboard, song folders and sound check again. Nothing is changed until you choose.";
const RESET_HELP: &str = "Put every setting back to its default. Your songs, progress, devices and Community account are kept.";

fn glance_props(row: &GlanceRow, first: bool) -> SettingRow<'_> {
    SettingRow {
        title: row.title,
        help: Some(&row.value),
        leading: Some(row.icon),
        control_w: CHEVRON,
        first,
        ..Default::default()
    }
}

fn setup_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Run setup again",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Medium,
        icon: Some(Icon::Retry),
        ..Default::default()
    }
}

fn reset_button() -> ButtonProps<'static> {
    ButtonProps {
        label: "Reset settings\u{2026}",
        kind: ButtonKind::DangerOutline,
        size: ButtonSize::Medium,
        icon: Some(Icon::Retry),
        ..Default::default()
    }
}

fn setup_row(button: &ButtonProps) -> SettingRow<'static> {
    SettingRow {
        title: "Run setup again",
        help: Some(SETUP_HELP),
        control_w: button_width(button),
        first: true,
        ..Default::default()
    }
}

fn reset_row(button: &ButtonProps) -> SettingRow<'static> {
    SettingRow {
        title: "Reset settings",
        help: Some(RESET_HELP),
        control_w: button_width(button),
        first: true,
        ..Default::default()
    }
}

/// Where everything on the page is, for a body `rect` wide enough for the cards.
pub(super) struct Layout {
    /// The three cards, outer rects.
    pub cards: [Rect; 3],
    pub glance: Vec<Rect>,
    pub setup: Rect,
    pub reset: Rect,
}

/// A button in the control slot of a row, as tall as the button kind.
fn slot_button(slot: Rect, props: &ButtonProps) -> Rect {
    let h = props.size.height();
    Rect::new(slot.x, slot.y + (slot.h - h) / 2.0, slot.w, h)
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let rows: Vec<f32> = values
        .glance
        .iter()
        .enumerate()
        .map(|(i, g)| setting_row_height(&glance_props(g, i == 0), inner))
        .collect();
    let (setup_btn, reset_btn) = (setup_button(), reset_button());
    let setup_h = setting_row_height(&setup_row(&setup_btn), inner);
    let reset_h = setting_row_height(&reset_row(&reset_btn), inner);
    let mut stack = Cards::new(rect);
    let glance_card = stack.next(settings_card_height(rows.iter().sum()));
    let setup_card = stack.next(settings_card_height(setup_h));
    let reset_card = stack.next(settings_card_height(reset_h));

    let body = settings_card_content(glance_card);
    let (x, mut y) = (body.x, body.y);
    let glance = rows
        .iter()
        .map(|h| {
            let r = Rect::new(x, y, inner, *h);
            y += h;
            r
        })
        .collect();
    let button_of = |card: Rect, h: f32, props: &ButtonProps, row: SettingRow| {
        let body = settings_card_content(card);
        slot_button(
            setting_row_control(Rect::new(body.x, body.y, body.w, h), &row),
            props,
        )
    };
    Layout {
        cards: [glance_card, setup_card, reset_card],
        glance,
        setup: button_of(setup_card, setup_h, &setup_btn, setup_row(&setup_btn)),
        reset: button_of(reset_card, reset_h, &reset_btn, reset_row(&reset_btn)),
    }
}

/// The height of the three cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    let l = layout(values, Rect::new(0.0, 0.0, w, 0.0));
    l.cards[2].bottom() - l.cards[0].y
}

/// A row that opens another section: hover fill, the row, a chevron and the focus ring.
fn glance_row(row: &GlanceRow, index: usize, rect: Rect, out: &mut Outcome) {
    let p = theme();
    let res = interact(id("glance").with(row.title), rect, true, true);
    if res.visual.hover > 0.0 {
        let fill: Color = c(p.surface_hover);
        draw_rounded_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            radius::CONTROL,
            with_alpha(fill, res.visual.hover),
        );
    }
    let ctl = setting_row(
        id("glance_row").with(row.title),
        rect,
        &glance_props(row, index == 0),
    );
    draw_icon(
        Icon::ChevronRight,
        ctl.x + ctl.w / 2.0,
        ctl.y + ctl.h / 2.0,
        CHEVRON,
        c(p.text_muted),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.surface));
    }
    if res.clicked {
        out.interactions
            .push(SettingsInteraction::ShowSection(row.section));
    }
}

pub fn draw(ui: &mut SettingsUi, values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(values, rect);

    settings_card(l.cards[0], "At a glance");
    for (i, (g, r)) in values.glance.iter().zip(&l.glance).enumerate() {
        glance_row(g, i, *r, out);
    }

    let body = settings_card(l.cards[1], "Setup");
    let btn = setup_button();
    setting_row(
        id("setup_row"),
        Rect::new(body.x, body.y, body.w, body.h),
        &setup_row(&btn),
    );
    if button(id("run_setup"), l.setup, &btn).clicked {
        out.interactions.push(SettingsInteraction::RunSetup);
    }

    let body = settings_card(l.cards[2], "Reset");
    let btn = reset_button();
    setting_row(
        id("reset_row"),
        Rect::new(body.x, body.y, body.w, body.h),
        &reset_row(&btn),
    );
    if button(id("reset"), l.reset, &btn).clicked {
        ui.ask_reset();
    }
}
