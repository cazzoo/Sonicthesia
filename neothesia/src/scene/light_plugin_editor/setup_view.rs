//! Drawing the set-up assistant: one question a page, with the keyboard under it.

use light_plugins::Rgb;
use neothesia_core::design::studio::{TextStyle, ThemeKind, radius, space};

use super::colours::COLOURS;
use super::keys::{Keys, hand_colour, key_name, left_of};
use super::setup::{Reply, Setup, Step};
use super::view::{
    Action, BUTTON_H, PAD_Y, ViewState, card, centred, column, fill, id, keyboard, large, line_h,
    outline, rgb, screen_release, text,
};
use crate::gfx::{self, KeyCode, draw_circle, draw_styled_ellipsized, text_width};
use crate::ui::kit::button::{ButtonKind, button, button_width, icon_button, lerp};
use crate::ui::kit::focus;
use crate::ui::kit::icon::Icon;
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme, theme_kind};

pub struct Props<'a> {
    pub setup: &'a Setup,
    pub keys: &'a Keys,
    /// The name of the keyboard being set up.
    pub keyboard: Option<&'a str>,
    /// A keyboard a plug-in can light is connected.
    pub connected: bool,
    /// There is a community server to search.
    pub community: bool,
}

const KEYS_H: f32 = 220.0;
const TEXT_W: f32 = 920.0;
const CELL_W: f32 = 224.0;
const CELL_H: f32 = 76.0;
const CELL_GAP: f32 = 14.0;
/// The colours found that are drawn; earlier ones are counted.
const FOUND_SHOWN: usize = 14;

/// The page's question and the line under it.
pub fn words(p: &Props) -> (String, String) {
    let key = key_name(p.setup.key());
    let (title, line): (String, String) = match p.setup.step() {
        Step::Press => (
            if p.connected {
                "Press a key on your keyboard".into()
            } else {
                "Connect your keyboard, then press a key".into()
            },
            if p.setup.lumi() {
                "The LUMI lights itself, so it does not need a plug-in.".into()
            } else if p.setup.was_unplugged() {
                "The keyboard was unplugged, so we start again.".into()
            } else {
                "Any key. We will try to light it up.".into()
            },
        ),
        Step::Lit => (
            format!("Is {key} lit up on your keyboard?"),
            format!(
                "Look at the real key, not at the screen. This is try {} of 6.",
                p.setup.way()
            ),
        ),
        Step::Colour => (
            format!("Which colour is {key} now?"),
            "Pick what you see on the real key. It then changes to the next colour.".into(),
        ),
        Step::Ready => (
            "Your keyboard is ready".into(),
            "Play: each key lights up here and on your keyboard. In a song, the notes to play \
             will light up."
                .into(),
        ),
        Step::Recipe => (
            "This keyboard needs its own recipe".into(),
            "None of the usual ways lit it. Look for one made by another player, or build it \
             with the manual of the keyboard."
                .into(),
        ),
    };
    (title, line)
}

/// The buttons under the question, left to right.
fn buttons(p: &Props) -> Vec<(&'static str, ButtonKind, Action)> {
    use ButtonKind::{Primary, Secondary};
    let reply = Action::Setup;
    match p.setup.step() {
        Step::Press => vec![("Skip", Secondary, Action::Skip)],
        Step::Lit => vec![
            ("Yes, it is lit", Primary, reply(Reply::Yes)),
            ("No light", Secondary, reply(Reply::No)),
        ],
        Step::Colour => vec![
            ("Back", Secondary, reply(Reply::Back)),
            (
                "The colour never changes",
                Secondary,
                reply(Reply::NeverChanges),
            ),
            ("No light", Secondary, reply(Reply::Colour(None))),
            ("That is enough", Primary, reply(Reply::Enough)),
        ],
        Step::Ready => vec![("Done", Primary, Action::CloseSetUp)],
        Step::Recipe => {
            let mut all = vec![
                ("Build it myself", Secondary, Action::BuildMyself),
                ("Try again", Secondary, reply(Reply::Again)),
            ];
            if p.community {
                all.insert(
                    0,
                    ("Search the community", Primary, Action::SearchCommunity),
                );
            }
            all
        }
    }
}

pub fn draw(state: &mut ViewState, p: &Props) -> Vec<Action> {
    let mut out = Vec::new();
    let (w, _) = gfx::virtual_size();
    let pal = theme();
    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, c(pal.bg));
    let (x, cw) = column(w);
    header(p, x, cw, &mut out);

    let step = p.setup.step();
    let keys_y = gfx::VIRTUAL_H - PAD_Y - KEYS_H;
    let top = PAD_Y + BUTTON_H + space::S24;
    let text_w = TEXT_W.min(cw);
    let (title, line) = words(p);
    let title_style = TextStyle::H1;
    let line_style = TextStyle::Body;
    let lines = gfx::wrap_lines(&line, line_style, text_w, Some(3));
    let pill = p
        .keyboard
        .filter(|_| matches!(step, Step::Lit | Step::Colour));
    let colours_h = if step == Step::Colour {
        2.0 * CELL_H + CELL_GAP + space::S24 + 44.0 + space::S24
    } else {
        0.0
    };
    let gap = space::S24;
    let height = pill.map_or(0.0, |_| 44.0 + gap)
        + line_h(title_style)
        + space::S12
        + lines.len() as f32 * line_h(line_style)
        + gap
        + colours_h
        + BUTTON_H;
    let mut y = top + ((keys_y - gap - top - height) / 2.0).max(0.0);
    let whole = Rect::new(x, 0.0, cw, 0.0);

    if let Some(name) = pill {
        keyboard_pill(name, x + cw / 2.0, y, text_w);
        y += 44.0 + gap;
    }
    centred(&title, whole, y, title_style, c(pal.text));
    y += line_h(title_style) + space::S12;
    for l in &lines {
        centred(l, whole, y, line_style, c(pal.text_muted));
        y += line_h(line_style);
    }
    y += gap;
    if step == Step::Colour {
        y = colours(p, x + cw / 2.0, y, &mut out);
    }
    button_row(p, x + cw / 2.0, y, &mut out);

    let mut lit = [None; 128];
    if matches!(step, Step::Lit | Step::Colour) {
        lit[usize::from(p.setup.key())] = Some([0xF2, 0xF0, 0xEC]);
    }
    for held in p.keys.held() {
        if step == Step::Ready || usize::from(held.key) != usize::from(p.setup.key()) {
            lit[usize::from(held.key)] = Some(hand_colour(left_of(held.key)));
        }
    }
    keyboard(
        state,
        Rect::new(x, keys_y, cw, KEYS_H),
        p.keys.window(),
        &lit,
        &mut out,
    );
    screen_release(state, &mut out);
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.push(Action::CloseSetUp);
    }
    out
}

/// Back, the title and the four progress marks.
fn header(p: &Props, x: f32, cw: f32, out: &mut Vec<Action>) {
    let pal = theme();
    let back = Rect::new(x, PAD_Y, BUTTON_H, BUTTON_H);
    if icon_button(
        id("setup-back"),
        back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        out.push(Action::CloseSetUp);
    }
    let style = TextStyle::H1;
    text(
        "Light my keyboard",
        back.right() + space::S16,
        PAD_Y + (BUTTON_H - line_h(style)) / 2.0,
        style,
        pal.text,
    );
    for i in 0..4 {
        let r = Rect::new(
            x + cw - 4.0 * 56.0 - 3.0 * 10.0 + i as f32 * 66.0,
            PAD_Y + (BUTTON_H - 8.0) / 2.0,
            56.0,
            8.0,
        );
        let colour = if i <= p.setup.progress() {
            pal.accent
        } else {
            pal.track
        };
        fill(r, 4.0, c(colour));
    }
}

fn keyboard_pill(name: &str, cx: f32, y: f32, max_w: f32) {
    let pal = theme();
    let style = TextStyle::BodyStrong;
    let name_w = text_width(name, style).min(max_w - 70.0);
    let r = Rect::new(cx - (name_w + 62.0) / 2.0, y, name_w + 62.0, 44.0);
    card(r, 22.0);
    draw_circle(r.x + 25.0, r.y + 22.0, 6.0, c(pal.success));
    draw_styled_ellipsized(
        name,
        r.x + 40.0,
        r.y + (r.h - line_h(style)) / 2.0,
        name_w,
        style,
        c(pal.text),
    );
}

/// The colours to choose from, and those found so far. Returns where the buttons go.
fn colours(p: &Props, cx: f32, y: f32, out: &mut Vec<Action>) -> f32 {
    let pal = theme();
    for (i, (name, colour)) in COLOURS.iter().enumerate() {
        let (row, col, in_row) = if i < 5 {
            (0.0, i, 5.0)
        } else {
            (1.0, i - 5, 4.0)
        };
        let left = cx - (in_row * CELL_W + (in_row - 1.0) * CELL_GAP) / 2.0;
        let r = Rect::new(
            left + col as f32 * (CELL_W + CELL_GAP),
            y + row * (CELL_H + CELL_GAP),
            CELL_W,
            CELL_H,
        );
        let res = interact(id("colour").with(*name), r, true, true);
        fill(
            r,
            radius::CARD,
            lerp(
                c(pal.surface_raised),
                c(pal.surface_hover),
                res.visual.hover,
            ),
        );
        outline(r, radius::CARD, 1.0, c(pal.border));
        swatch(Rect::new(r.x + 18.0, r.y + 16.0, 44.0, 44.0), *colour);
        text(
            name,
            r.x + 76.0,
            r.y + (r.h - line_h(TextStyle::BodyStrong)) / 2.0,
            TextStyle::BodyStrong,
            pal.text,
        );
        if res.visual.focused {
            paint_focus_ring(r, radius::CARD, c(pal.bg));
        }
        if res.clicked {
            out.push(Action::Setup(Reply::Colour(Some(*colour))));
        }
    }
    let y = y + 2.0 * CELL_H + CELL_GAP + space::S24;
    let found = p.setup.colours.found();
    let style = TextStyle::Body;
    let skipped = found.len().saturating_sub(FOUND_SHOWN);
    let label = match skipped {
        _ if found.is_empty() => "Found: nothing yet".to_string(),
        0 => "Found".to_string(),
        n => format!("Found ({n} more)"),
    };
    let shown = &found[skipped..];
    let w = text_width(&label, style) + shown.len() as f32 * 52.0;
    let mut x = cx - w / 2.0;
    text(
        &label,
        x,
        y + (44.0 - line_h(style)) / 2.0,
        style,
        pal.text_muted,
    );
    x += text_width(&label, style) + space::S8;
    for entry in shown {
        swatch(Rect::new(x, y, 44.0, 44.0), entry.colour);
        x += 52.0;
    }
    y + 44.0 + space::S24
}

fn swatch(r: Rect, colour: Rgb) {
    fill(r, radius::CONTROL, rgb(colour));
    if theme_kind() != ThemeKind::Dark {
        outline(r, radius::CONTROL, 1.0, c(theme().border));
    }
}

fn button_row(p: &Props, cx: f32, y: f32, out: &mut Vec<Action>) {
    let all = buttons(p);
    let widths: Vec<f32> = all
        .iter()
        .map(|(label, kind, _)| button_width(&large(label, *kind)))
        .collect();
    let total = widths.iter().sum::<f32>() + space::S16 * (all.len() as f32 - 1.0);
    let mut x = cx - total / 2.0;
    for ((label, kind, action), w) in all.into_iter().zip(widths) {
        let r = Rect::new(x, y, w, BUTTON_H);
        if button(id("setup").with(label), r, &large(label, kind)).clicked {
            out.push(action);
        }
        x += w + space::S16;
    }
}
