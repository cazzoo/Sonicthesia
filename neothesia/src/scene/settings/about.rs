//! About: the version, the licences, the project page and where the settings are kept.

use neothesia_core::design::studio::{TextStyle, radius, space};

use super::data::{FONT_LICENCE_URL, LICENCE_URL, PROJECT_URL, Values};
use super::view::{Cards, Outcome, id};
use crate::gfx::{draw_rounded_rectangle, draw_styled, ellipsize};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::display::{CHIP_H, ChipTone, chip, chip_width, logo_mark, paint_card};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::settings::{
    SettingRow, setting_row, setting_row_control, setting_row_height, settings_card,
    settings_card_content, settings_card_content_w, settings_card_height,
};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const HERO_PAD: f32 = space::CARD_PAD;
const LOGO_BOX: f32 = 88.0;
const LOGO_MARK: f32 = 52.0;
const HERO_GAP: f32 = space::S24;
/// The link buttons reach into the card padding so their label lines up with the card's edge.
const LINK_PAD: f32 = 20.0;
const TAGLINE: &str = "A piano learning app. Forked from Neothesia.";

fn version() -> String {
    format!("Version {}", env!("CARGO_PKG_VERSION"))
}

fn hero_h() -> f32 {
    2.0 * HERO_PAD + LOGO_BOX
}

fn link(label: &'static str, icon: Option<Icon>) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind: ButtonKind::Link,
        size: ButtonSize::Medium,
        icon,
        ..Default::default()
    }
}

/// A row with an optional link on the right.
struct LinkRow {
    title: &'static str,
    help: String,
    link: Option<(ButtonProps<'static>, &'static str)>,
}

impl LinkRow {
    fn props(&self, first: bool) -> SettingRow<'_> {
        SettingRow {
            title: self.title,
            help: Some(&self.help),
            control_w: self
                .link
                .as_ref()
                .map_or(0.0, |(b, _)| (button_width(b) - LINK_PAD).max(0.0)),
            first,
            ..Default::default()
        }
    }
}

fn licence_rows() -> Vec<LinkRow> {
    vec![
        LinkRow {
            title: "Sonicthesia",
            help: "GNU General Public License, version 3".into(),
            link: Some((link("View licence", None), LICENCE_URL)),
        },
        LinkRow {
            title: "Sora, Inter and JetBrains Mono fonts",
            help: "SIL Open Font License 1.1".into(),
            link: Some((link("View licence", None), FONT_LICENCE_URL)),
        },
        LinkRow {
            title: "Bundled piano sound",
            help: "default.sf2".into(),
            link: None,
        },
    ]
}

fn support_rows(values: &Values) -> Vec<LinkRow> {
    let mut rows = vec![
        LinkRow {
            title: "Project page",
            help: "Source code, issues and releases.".into(),
            link: Some((
                link(
                    crate::wording::here("Open in browser", "Open"),
                    Some(Icon::External),
                ),
                PROJECT_URL,
            )),
        },
        LinkRow {
            title: "Settings file",
            help: values.settings_file.clone(),
            link: None,
        },
    ];
    // A browser keeps the settings itself: there is no file to go and find.
    if !platform::caps().folders {
        rows.pop();
    }
    rows
}

fn rows_height(rows: &[LinkRow], inner: f32) -> f32 {
    rows.iter()
        .enumerate()
        .map(|(i, r)| setting_row_height(&r.props(i == 0), inner))
        .sum()
}

/// Where everything on About is, for a body `rect`.
pub(super) struct Layout {
    pub hero: Rect,
    pub cards: [Rect; 2],
    /// The rows of both cards, with their link buttons.
    pub rows: Vec<(Rect, Option<Rect>)>,
}

pub(super) fn layout(values: &Values, rect: Rect) -> Layout {
    let inner = settings_card_content_w(rect.w);
    let (licences, support) = (licence_rows(), support_rows(values));
    let mut stack = Cards::new(rect);
    let hero = stack.next(hero_h());
    let cards = [
        stack.next(settings_card_height(rows_height(&licences, inner))),
        stack.next(settings_card_height(rows_height(&support, inner))),
    ];
    let mut rows = Vec::new();
    for (card, list) in cards.iter().zip([&licences, &support]) {
        let body = settings_card_content(*card);
        let mut y = body.y;
        for (i, row) in list.iter().enumerate() {
            let props = row.props(i == 0);
            let h = setting_row_height(&props, body.w);
            let row_rect = Rect::new(body.x, y, body.w, h);
            let slot = setting_row_control(row_rect, &props);
            let link = row.link.as_ref().map(|(btn, _)| {
                let bh = btn.size.height();
                Rect::new(
                    slot.right() + LINK_PAD - button_width(btn),
                    slot.y + (slot.h - bh) / 2.0,
                    button_width(btn),
                    bh,
                )
            });
            rows.push((row_rect, link));
            y += h;
        }
    }
    Layout { hero, cards, rows }
}

/// The height of the hero and the two cards at width `w`.
pub fn height(values: &Values, w: f32) -> f32 {
    let l = layout(values, Rect::new(0.0, 0.0, w, 0.0));
    l.cards[1].bottom() - l.hero.y
}

pub fn draw(values: &Values, rect: Rect, out: &mut Outcome) {
    let l = layout(values, rect);
    let (licences, support) = (licence_rows(), support_rows(values));
    let pal = theme();

    paint_card(l.hero, true);
    let hero = l.hero;
    let logo = Rect::new(hero.x + HERO_PAD, hero.y + HERO_PAD, LOGO_BOX, LOGO_BOX);
    draw_rounded_rectangle(
        logo.x,
        logo.y,
        logo.w,
        logo.h,
        radius::HERO - 2.0,
        c(pal.surface_raised),
    );
    logo_mark(
        logo.x + (LOGO_BOX - LOGO_MARK) / 2.0,
        logo.y + (LOGO_BOX - LOGO_MARK) / 2.0,
        LOGO_MARK,
    );
    let tag = version();
    let chip_w = chip_width(&tag, false);
    let chip_x = hero.right() - HERO_PAD - chip_w;
    chip(
        (chip_x, hero.y + (hero.h - CHIP_H) / 2.0),
        &tag,
        ChipTone::Neutral,
        false,
    );
    let text_x = logo.right() + HERO_GAP;
    let (title_h, line_h) = (
        TextStyle::H1.spec().line_height,
        TextStyle::Body.spec().line_height,
    );
    let top = hero.y + (hero.h - title_h - line_h) / 2.0;
    draw_styled("Sonicthesia", text_x, top, TextStyle::H1, c(pal.text));
    let tagline = ellipsize(
        TAGLINE,
        TextStyle::Body,
        (chip_x - HERO_GAP - text_x).max(0.0),
    );
    draw_styled(
        &tagline,
        text_x,
        top + title_h,
        TextStyle::Body,
        c(pal.text_muted),
    );

    settings_card(l.cards[0], "Licences");
    settings_card(l.cards[1], "Support");
    let mut placed = l.rows.iter();
    for list in [&licences, &support] {
        for (i, row) in list.iter().enumerate() {
            let Some((rect, link)) = placed.next() else {
                return;
            };
            setting_row(id("about_row").with(row.title), *rect, &row.props(i == 0));
            if let (Some((btn, url)), Some(r)) = (&row.link, link)
                && button(id("link").with(row.title), *r, btn).clicked
            {
                out.interactions.push(SettingsInteraction::OpenUrl(url));
            }
        }
    }
}
