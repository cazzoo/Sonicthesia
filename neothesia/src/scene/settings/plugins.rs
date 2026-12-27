//! Devices > Light plug-ins: which plug-in lights each keyboard, and the player's plug-ins.

use ::devices::{DeviceId, DeviceInfo, DeviceKind, DeviceSettings};
use light_plugins::LightPlugin;
use neothesia_core::config::Config;
use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::view::{Outcome, SettingsUi, id};
use crate::gfx::{draw_rounded_rectangle, draw_styled, draw_styled_ellipsized};
use crate::settings::SettingsInteraction;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::display::{ChipTone, chip, chip_width, paint_card};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::overlay::{MenuItem, MenuSpec};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

/// What a keyboard is lit by.
#[derive(Clone, Debug, PartialEq)]
pub enum Lit {
    /// The LUMI's own driver; `ready` while it is switched on.
    BuiltIn { ready: bool },
    /// The chosen plug-in's key, if any.
    PlugIn(Option<String>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct KeyboardRow {
    pub id: DeviceId,
    pub name: String,
    pub lit: Lit,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PluginRow {
    pub key: String,
    pub name: String,
    /// The keyboard it is made for.
    pub keyboard: String,
    /// The uploader, for one from the community.
    pub by: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PluginsView {
    /// The connected keyboards.
    pub keyboards: Vec<KeyboardRow>,
    pub plugins: Vec<PluginRow>,
    /// There is a community server to get more from.
    pub get_more: bool,
}

impl PluginsView {
    pub fn read(
        config: &Config,
        devices: &[(DeviceInfo, DeviceSettings, bool)],
        plugins: &[(String, LightPlugin)],
        get_more: bool,
    ) -> Self {
        let keyboards = devices
            .iter()
            .filter(|(info, settings, connected)| {
                *connected
                    && match info.kind {
                        DeviceKind::Lumi => true,
                        DeviceKind::Midi => settings.enabled,
                        _ => false,
                    }
            })
            .map(|(info, settings, _)| KeyboardRow {
                id: info.id.clone(),
                name: info.name.clone(),
                lit: if info.kind == DeviceKind::Lumi {
                    Lit::BuiltIn {
                        ready: settings.enabled,
                    }
                } else {
                    Lit::PlugIn(
                        config
                            .light_plugins()
                            .get(&info.id.0)
                            .filter(|key| plugins.iter().any(|(k, _)| k == *key))
                            .cloned(),
                    )
                },
            })
            .collect();
        let plugins = plugins
            .iter()
            .map(|(key, p)| PluginRow {
                key: key.clone(),
                name: p.name.clone(),
                keyboard: p.keyboard.clone(),
                by: key.split_once('@').map(|(nick, _)| nick.to_string()),
            })
            .collect();
        Self {
            keyboards,
            plugins,
            get_more,
        }
    }

    fn name_of(&self, key: &str) -> Option<&str> {
        self.plugins
            .iter()
            .find(|p| p.key == key)
            .map(|p| p.name.as_str())
    }

    /// The keys the Change menu offers: those made for this keyboard first.
    pub fn offered(&self, keyboard: &str) -> Vec<String> {
        let device = keyboard.to_lowercase();
        let made_for =
            |p: &&PluginRow| !p.keyboard.is_empty() && device.contains(&p.keyboard.to_lowercase());
        let (first, rest): (Vec<_>, Vec<_>) = self.plugins.iter().partition(made_for);
        first
            .into_iter()
            .chain(rest)
            .map(|p| p.key.clone())
            .collect()
    }
}

// ---------------------------------------------------------------- layout

const HEADER_H: f32 = size::HIT_MIN;
const CARD_PAD: f32 = 28.0;
const CARD_GAP_IN: f32 = 14.0;
const TITLE_H: f32 = 32.0;
const ROW_H: f32 = 88.0;
const ROW_PAD: f32 = 20.0;
const BUTTON_H: f32 = 48.0;
const BIG_H: f32 = 56.0;
const NO_KEYBOARD: &str = "Connect a keyboard to choose how it lights up.";
const NO_PLUGIN: &str = "No plug-ins yet. Make one, or open a file.";

fn row_h() -> f32 {
    let lines = TextStyle::BodyStrong.spec().line_height + TextStyle::Small.spec().line_height;
    (lines + 28.0).max(ROW_H)
}

pub(super) struct PluginsLayout {
    pub back: Rect,
    pub cards: [Rect; 2],
    pub keyboards: Vec<Rect>,
    pub plugins: Vec<Rect>,
    /// New, Open a file and, with a server, Get more.
    pub buttons: Vec<Rect>,
}

pub(super) fn layout(view: &PluginsView, rect: Rect) -> PluginsLayout {
    let inner = rect.w - 2.0 * CARD_PAD;
    let rows = |y: f32, n: usize| -> Vec<Rect> {
        (0..n)
            .map(|i| {
                Rect::new(
                    rect.x + CARD_PAD,
                    y + i as f32 * (row_h() + CARD_GAP_IN),
                    inner,
                    row_h(),
                )
            })
            .collect()
    };
    let back = Rect::new(rect.x, rect.y, size::HIT_MIN, HEADER_H);
    let top = back.bottom() + space::S16;
    let body_top = |card_top: f32| card_top + CARD_PAD + TITLE_H + CARD_GAP_IN;
    // An empty card keeps one row for its message.
    let block = |n: usize| n.max(1) as f32 * (row_h() + CARD_GAP_IN) - CARD_GAP_IN;

    let keyboards = rows(body_top(top), view.keyboards.len());
    let first = Rect::new(
        rect.x,
        top,
        rect.w,
        CARD_PAD + TITLE_H + CARD_GAP_IN + block(view.keyboards.len()) + CARD_PAD,
    );
    let second_top = first.bottom() + space::CARD_GAP;
    let plugins = rows(body_top(second_top), view.plugins.len());
    let buttons_y = body_top(second_top) + block(view.plugins.len()) + CARD_GAP_IN + space::S8;
    let n = if view.get_more { 3 } else { 2 };
    let w = (inner - 2.0 * space::S12) / 3.0;
    let buttons = (0..n)
        .map(|i| {
            Rect::new(
                rect.x + CARD_PAD + i as f32 * (w + space::S12),
                buttons_y,
                w,
                BIG_H,
            )
        })
        .collect();
    let second = Rect::new(
        rect.x,
        second_top,
        rect.w,
        buttons_y + BIG_H + CARD_PAD - second_top,
    );
    PluginsLayout {
        back,
        cards: [first, second],
        keyboards,
        plugins,
        buttons,
    }
}

pub(super) fn height(view: &PluginsView, w: f32) -> f32 {
    layout(view, Rect::new(0.0, 0.0, w, 0.0)).cards[1].bottom()
}

// ---------------------------------------------------------------- drawing

fn secondary(label: &'static str) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        ..Default::default()
    }
}

/// The button of `width` ending at `right`, centred in `row`.
fn slot(row: Rect, right: f32, width: f32) -> Rect {
    Rect::new(
        right - width,
        row.y + (row.h - BUTTON_H) / 2.0,
        width,
        BUTTON_H,
    )
}

/// The row's fill, name and second line, the text ending before `text_right`.
fn row_text(row: Rect, name: &str, sub: &str, text_right: f32) {
    let p = theme();
    let strong = TextStyle::BodyStrong.spec().line_height;
    let small = TextStyle::Small.spec().line_height;
    let x = row.x + ROW_PAD;
    let y = row.y + (row.h - strong - small) / 2.0;
    let w = text_right - space::S16 - x;
    draw_styled_ellipsized(name, x, y, w, TextStyle::BodyStrong, c(p.text));
    draw_styled_ellipsized(sub, x, y + strong, w, TextStyle::Small, c(p.text_muted));
}

fn paint_row(row: Rect) {
    draw_rounded_rectangle(
        row.x,
        row.y,
        row.w,
        row.h,
        radius::CONTROL,
        c(theme().surface_raised),
    );
}

fn card_title(card: Rect, title: &str) {
    paint_card(card, true);
    draw_styled(
        title,
        card.x + CARD_PAD,
        card.y + CARD_PAD,
        TextStyle::H2,
        c(theme().text),
    );
}

fn empty_line(card: Rect, message: &str) {
    draw_styled_ellipsized(
        message,
        card.x + CARD_PAD,
        card.y + CARD_PAD + TITLE_H + CARD_GAP_IN + 12.0,
        card.w - 2.0 * CARD_PAD,
        TextStyle::Body,
        c(theme().text_muted),
    );
}

pub(super) fn draw(ui: &mut SettingsUi, view: &PluginsView, rect: Rect, out: &mut Outcome) {
    let p = theme();
    let l = layout(view, rect);
    if icon_button(
        id("plugins_back"),
        l.back,
        Icon::Back,
        "Back",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        out.interactions
            .push(SettingsInteraction::ShowLightPlugins(false));
    }
    let h2 = TextStyle::H2.spec().line_height;
    draw_styled(
        "Light plug-ins",
        l.back.right() + space::S12,
        l.back.y + (l.back.h - h2) / 2.0,
        TextStyle::H2,
        c(p.text),
    );

    card_title(l.cards[0], "Connected keyboards");
    if view.keyboards.is_empty() {
        empty_line(l.cards[0], NO_KEYBOARD);
    }
    for (keyboard, row) in view.keyboards.iter().zip(&l.keyboards) {
        keyboard_row(ui, view, keyboard, *row, out);
    }

    card_title(l.cards[1], "My plug-ins");
    if view.plugins.is_empty() {
        empty_line(l.cards[1], NO_PLUGIN);
    }
    for (plugin, row) in view.plugins.iter().zip(&l.plugins) {
        plugin_row(ui, plugin, *row, out);
    }
    let labels = ["New", "Open a file", "Get more"];
    for (i, r) in l.buttons.iter().enumerate() {
        let props = ButtonProps {
            label: labels[i],
            kind: if i == 0 {
                ButtonKind::Primary
            } else {
                ButtonKind::Secondary
            },
            size: ButtonSize::Large,
            ..Default::default()
        };
        if button(id("plugins_action").with(i), *r, &props).clicked {
            out.interactions.push(match i {
                0 => SettingsInteraction::LightPluginEdit(None),
                1 => SettingsInteraction::LightPluginImport,
                _ => SettingsInteraction::GetLightPlugins,
            });
        }
    }
}

fn keyboard_row(
    ui: &mut SettingsUi,
    view: &PluginsView,
    keyboard: &KeyboardRow,
    row: Rect,
    out: &mut Outcome,
) {
    paint_row(row);
    let right = row.right() - ROW_PAD;
    match &keyboard.lit {
        Lit::BuiltIn { ready } => {
            let (label, tone) = if *ready {
                ("Ready", ChipTone::Success)
            } else {
                ("Off", ChipTone::Neutral)
            };
            let w = chip_width(label, false);
            let r = chip(
                (right - w, row.y + (row.h - 30.0) / 2.0),
                label,
                tone,
                false,
            );
            row_text(row, &keyboard.name, "Lights built into Sonicthesia", r.x);
        }
        Lit::PlugIn(current) => {
            let change = secondary("Change");
            let r = slot(row, right, button_width(&change));
            let sub = match current.as_deref().and_then(|k| view.name_of(k)) {
                Some(name) => format!("Plug-in: {name}"),
                None => "No lights".to_string(),
            };
            row_text(row, &keyboard.name, &sub, r.x);
            let owner = id("plugin_change").with(&keyboard.id.0);
            if button(owner, r, &change).clicked {
                let keys = view.offered(&keyboard.name);
                let mut items = vec![MenuItem::new("No lights").checked(current.is_none())];
                items.extend(keys.iter().map(|key| {
                    MenuItem::new(view.name_of(key).unwrap_or(key))
                        .checked(current.as_ref() == Some(key))
                }));
                let active = current
                    .as_ref()
                    .and_then(|k| keys.iter().position(|o| o == k))
                    .map_or(0, |i| i + 1);
                ui.offered = keys;
                ui.overlays
                    .open_owned_menu(owner, MenuSpec { anchor: r, items }, active);
            }
            if let Some(k) = ui.overlays.take_chosen(owner) {
                let key = k.checked_sub(1).and_then(|i| ui.offered.get(i)).cloned();
                out.interactions
                    .push(SettingsInteraction::LightPluginAssign(
                        keyboard.id.clone(),
                        key,
                    ));
            }
        }
    }
}

fn plugin_row(ui: &mut SettingsUi, plugin: &PluginRow, row: Rect, out: &mut Outcome) {
    paint_row(row);
    let wid = |name: &str| id(name).with(&plugin.key);
    let mut right = row.right() - ROW_PAD;
    let own = plugin.by.is_none();
    if own {
        let share = secondary("Share");
        let r = slot(row, right, button_width(&share));
        if button(wid("plugin_share"), r, &share).clicked {
            out.interactions
                .push(SettingsInteraction::ShareLightPlugin(plugin.key.clone()));
        }
        right = r.x - space::S12;
    }
    let open = secondary(if own { "Edit" } else { "Open" });
    let r = slot(row, right, button_width(&open));
    if button(wid("plugin_open"), r, &open).clicked {
        out.interactions
            .push(SettingsInteraction::LightPluginEdit(Some(
                plugin.key.clone(),
            )));
    }
    let trash = slot(row, r.x - space::S12, BUTTON_H);
    if icon_button(
        wid("plugin_delete"),
        trash,
        Icon::Trash,
        "Delete",
        ButtonKind::Ghost,
        true,
    )
    .clicked
    {
        ui.ask_delete_plugin(&plugin.key, &plugin.name);
    }
    let sub = match &plugin.by {
        Some(nick) => format!("By {nick}, from the community"),
        None => "Made by you".to_string(),
    };
    row_text(row, &plugin.name, &sub, trash.x);
}

#[cfg(test)]
mod tests {
    use super::*;
    use light_plugins::{Body, Template};

    fn device(name: &str, kind: DeviceKind) -> (DeviceInfo, DeviceSettings, bool) {
        (
            DeviceInfo {
                id: DeviceId(name.into()),
                name: name.into(),
                kind,
                capabilities: ::devices::Capabilities {
                    lights: false,
                    pressure: false,
                },
            },
            DeviceSettings {
                enabled: true,
                game_sound: true,
            },
            true,
        )
    }

    fn plugin(name: &str, keyboard: &str) -> LightPlugin {
        LightPlugin {
            format: 1,
            id: "p".into(),
            name: name.into(),
            keyboard: keyboard.into(),
            body: Body::Blocks(Template::OneColour.blocks()),
            rules: light_plugins::default_rules(),
        }
    }

    #[test]
    fn keyboards_show_their_plug_in_and_are_offered_matching_ones_first() {
        let mut config = Config::default();
        config.set_light_plugin("Colour Keys 61", Some("mine"));
        config.set_light_plugin("Other Piano", Some("gone"));
        let devices = [
            device("LUMI Keys", DeviceKind::Lumi),
            device("Colour Keys 61", DeviceKind::Midi),
            device("Other Piano", DeviceKind::Midi),
            device("Mic", DeviceKind::Microphone),
        ];
        let plugins = [
            ("anything".to_string(), plugin("Anything", "")),
            ("lina@red".to_string(), plugin("Red Light Keys", "Red")),
            ("mine".to_string(), plugin("Mine", "colour keys")),
        ];
        let view = PluginsView::read(&config, &devices, &plugins, false);
        let lit: Vec<_> = view.keyboards.iter().map(|k| k.lit.clone()).collect();
        assert_eq!(
            lit,
            [
                Lit::BuiltIn { ready: true },
                Lit::PlugIn(Some("mine".into())),
                Lit::PlugIn(None),
            ]
        );
        assert_eq!(view.plugins[1].by.as_deref(), Some("lina"));
        assert_eq!(view.plugins[2].by, None);
        assert_eq!(
            view.offered("Colour Keys 61"),
            ["mine", "anything", "lina@red"]
        );
        assert_eq!(
            layout(&view, Rect::new(0.0, 0.0, 900.0, 0.0)).buttons.len(),
            2
        );
    }
}
