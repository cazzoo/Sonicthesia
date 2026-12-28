//! "Make something for a child": the start page, the editor and its two overlays. Drawing
//! only: it reads what the scene holds and says what was asked for as [`Act`]s. The piano and
//! the characters are the ones of kids mode.

use std::collections::HashSet;

use kids_pack::{Activity, Pack, PackKind, Picture};
use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{kind_line, shown_title};
use crate::gfx::{
    Color, draw_circle, draw_circle_lines, draw_rounded_rectangle, draw_rounded_rectangle_lines,
    draw_styled, draw_styled_ellipsized, ellipsize, text_width, wrap_lines,
};
use crate::scene::kids::art::{self, Character, Face, PhaseIcon};
use crate::scene::kids::logic::{BLACKS, CHARACTERS, Key};
use crate::scene::kids::view::{KeyColors, Keys, paint_keys};
use crate::ui::child_chooser::ChildChooser;
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::containers::{page_header, scroll_area_on};
use crate::ui::kit::display::{paint_card, paint_dashed_rect};
use crate::ui::kit::form::{FormModal, form_modal};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{Layer, interact, modal_rect, paint_focus_ring, with_layer};
use crate::ui::kit::overlay::OverlayResult;
use crate::ui::kit::stage::paint_popover_panel;
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const TITLE: &str = "Make something for a child";
pub const SUBTITLE: &str = "You play the notes, the characters do the rest.";
pub const PLAY_HINT: &str = "Play the notes on your piano, or on the keys below.";
const MADE: &str = "Already made";
const NOTHING_MADE: &str = "Nothing yet. Start with a game: it takes a minute.";
const NAMES: [&str; CHARACTERS] = ["do", "ré", "mi", "fa", "sol", "la", "si", "do"];
/// The cards of the four activities: what they are called and what happens.
const ACTIVITIES: [(Activity, &str, &str); 4] = [
    (
        Activity::Learn,
        "Learn a tune",
        "Listen, play with the light, then alone",
    ),
    (
        Activity::Light,
        "Follow the light",
        "One lit key after the other, then a dance",
    ),
    (
        Activity::Ear,
        "Who sang?",
        "A hidden note, the child finds who sang it",
    ),
    (
        Activity::Wake,
        "Wake the notes",
        "They sleep, the right key wakes them",
    ),
];

const SIDE: f32 = space::S48;
const GAP: f32 = space::S16;
const PICTURE_D: f32 = 88.0;
const STONE_D: f32 = 104.0;
const STONES_H: f32 = 136.0;
const NOTES_MIN_H: f32 = 132.0;
const DOT_D: f32 = 50.0;
const KEYS_MAX_H: f32 = 280.0;
const KEYS_MIN_H: f32 = 180.0;
/// The mockup's characters are 0.6 of kids mode's, and jump this high.
const CHARACTER_SCALE: f32 = 0.6;
pub const JUMP: f32 = 16.0;
/// The tallest character, its jump and the room above the keys.
const CHARACTERS_H: f32 = 156.0 + JUMP + 6.0;
const KEY_GAP: f32 = space::S4;
const ROW_H: f32 = 96.0;
const TILE_H: f32 = 340.0;
const GIVE_W: f32 = 640.0;
const UPDATES: &str = "Giving it again updates their copy and keeps their stars.";

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Back,
    New(PackKind),
    Open(String),
    AskDelete(String),
    OpenPicker,
    ClosePicker,
    Picture(Picture),
    /// Enter in the title field.
    TitleDone,
    Select(usize),
    AddStone,
    RemoveStone,
    MoveStone(bool),
    Activity(Activity),
    Listen,
    Undo,
    /// The mouse went down on a key of the piano.
    Press(Key),
    Give,
    ToggleChild,
    GiveNow,
    CloseGive,
    Share,
    Try,
    EndPreview,
    /// The confirm was answered.
    Answered(OverlayResult),
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("kids-editor").with(name)
}

pub fn title_id() -> WidgetId {
    id("title")
}

fn props<'a>(label: &'a str, kind: ButtonKind, icon: Option<Icon>) -> ButtonProps<'a> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Large,
        icon,
        ..ButtonProps::default()
    }
}

/// A button as wide as its label, its right edge at `right`. Returns whether it was clicked.
fn button_from_right(
    name: &str,
    right: &mut f32,
    y: f32,
    props: &ButtonProps,
    acts: &mut Vec<Act>,
    act: Act,
) {
    let w = button_width(props);
    *right -= w;
    let rect = Rect::new(*right, y, w, size::CONTROL);
    if button(id(name), rect, props).clicked {
        acts.push(act);
    }
    *right -= space::S12;
}

/// A clickable surface with its own painting: true when clicked. The focus ring is drawn
/// after `paint`.
fn tile(widget: WidgetId, rect: Rect, round: f32, paint: impl FnOnce(bool)) -> bool {
    let res = interact(widget, rect, true, true);
    paint(res.hovered);
    if res.visual.focused {
        paint_focus_ring(rect, round, c(theme().bg));
    }
    res.clicked
}

fn fill(rect: Rect, round: f32, color: Color) {
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, round, color);
}

fn outline(rect: Rect, round: f32, width: f32, color: Color) {
    draw_rounded_rectangle_lines(rect.x, rect.y, rect.w, rect.h, round, width, color);
}

/// One line of text centred in `rect`.
fn centred(text: &str, rect: Rect, style: TextStyle, color: Color) {
    let text = ellipsize(text, style, rect.w);
    let x = rect.x + (rect.w - text_width(&text, style)) / 2.0;
    let y = rect.y + (rect.h - style.spec().line_height) / 2.0;
    draw_styled(&text, x, y, style, color);
}

// ------------------------------------------------------------------------------ start page

/// The start page: a game, a course, and the drafts already made.
pub fn start(content: Rect, drafts: &[Pack], shared: &HashSet<String>, acts: &mut Vec<Act>) {
    let x = content.x + SIDE;
    let w = content.w - 2.0 * SIDE;
    let head_h = TextStyle::H1.spec().line_height + TextStyle::Small.spec().line_height;
    let header = Rect::new(x, content.y + space::PAGE_TOP, w, head_h);
    if page_header(id("head"), header, TITLE, Some(SUBTITLE), true, &[]).back {
        acts.push(Act::Back);
    }
    let top = header.bottom() + space::S32;
    let view = Rect::new(content.x, top, content.w, content.bottom() - top);
    let h2 = TextStyle::H2.spec().line_height;
    let rows_h = match drafts.len() {
        0 => TextStyle::Body.spec().line_height,
        n => n as f32 * (ROW_H + space::S12),
    };
    let height = TILE_H + space::S32 + h2 + GAP + rows_h + space::S32;
    scroll_area_on(id("start"), view, height, theme().bg, |area| {
        let tile_w = (w - space::CARD_GAP) / 2.0;
        let game = Rect::new(x, area.y, tile_w, TILE_H);
        let course = Rect::new(game.right() + space::CARD_GAP, area.y, tile_w, TILE_H);
        if choice(game, PackKind::Game) {
            acts.push(Act::New(PackKind::Game));
        }
        if choice(course, PackKind::Course) {
            acts.push(Act::New(PackKind::Course));
        }
        let mut y = game.bottom() + space::S32;
        draw_styled(MADE, x, y, TextStyle::H2, c(theme().text));
        y += h2 + GAP;
        if drafts.is_empty() {
            draw_styled_ellipsized(
                NOTHING_MADE,
                x,
                y,
                w,
                TextStyle::Body,
                c(theme().text_muted),
            );
        }
        for pack in drafts {
            let shared = shared.contains(&pack.id);
            draft_row(Rect::new(x, y, w, ROW_H), pack, shared, acts);
            y += ROW_H + space::S12;
        }
    });
}

/// The big tile that starts a game or a course.
fn choice(rect: Rect, kind: PackKind) -> bool {
    let (name, help, bg) = match kind {
        PackKind::Game => ("A game", "One activity, ready in a minute", art::PINE),
        PackKind::Course => (
            "A course",
            "A path of stones, one small step at a time",
            art::BROWN,
        ),
    };
    tile(id(name), rect, radius::HERO, |hover| {
        fill(rect, radius::HERO, bg);
        if hover {
            outline(rect, radius::HERO, 3.0, art::CREAM);
        }
        let inner = rect.inset(space::S32);
        let (title_h, help_h) = (
            TextStyle::H2.spec().line_height,
            TextStyle::Body.spec().line_height,
        );
        let lines = wrap_lines(help, TextStyle::Body, inner.w, Some(2));
        let text_top = inner.bottom() - lines.len() as f32 * help_h - title_h;
        let (cx, cy) = (rect.x + rect.w / 2.0, (inner.y + text_top) / 2.0);
        match kind {
            PackKind::Game => {
                draw_circle(cx, cy, 80.0, art::note_color(3));
                let star = Rect::new(cx - 48.0, cy - 48.0, 96.0, 96.0);
                art::draw_picture(star, Picture::Star, c(theme().on_accent));
            }
            PackKind::Course => {
                for (i, dy) in [(0, 28.0), (1, -24.0), (2, 28.0)] {
                    let dx = (i as f32 - 1.0) * 128.0;
                    draw_circle(cx + dx, cy + dy, 50.0, art::note_color(i));
                }
            }
        }
        draw_styled(name, inner.x, text_top, TextStyle::H2, art::CREAM);
        for (i, line) in lines.iter().enumerate() {
            let y = text_top + title_h + i as f32 * help_h;
            draw_styled(line, inner.x, y, TextStyle::Body, art::CREAM);
        }
    })
}

fn draft_row(rect: Rect, pack: &Pack, shared: bool, acts: &mut Vec<Act>) {
    let widget = |name: &str| id(name).with(&pack.id);
    paint_card(rect, true);
    let cover = Rect::new(
        rect.x + space::S16,
        rect.y + (rect.h - 68.0) / 2.0,
        68.0,
        68.0,
    );
    art::pack_tile(cover, pack.picture, radius::CARD);
    let y = rect.y + (rect.h - size::CONTROL) / 2.0;
    let mut right = rect.right() - space::S16;
    for (name, label, kind, act) in [
        (
            "open",
            "Open",
            ButtonKind::Secondary,
            Act::Open(pack.id.clone()),
        ),
        (
            "delete",
            "Delete",
            ButtonKind::Ghost,
            Act::AskDelete(pack.id.clone()),
        ),
    ] {
        let props = props(label, kind, None);
        let w = button_width(&props);
        right -= w;
        if button(widget(name), Rect::new(right, y, w, size::CONTROL), &props).clicked {
            acts.push(act);
        }
        right -= space::S12;
    }
    let tx = cover.right() + space::S20;
    let room = (right - tx).max(0.0);
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Small.spec().line_height,
    );
    let top = rect.y + (rect.h - title_h - sub_h) / 2.0;
    let title = shown_title(pack);
    draw_styled_ellipsized(title, tx, top, room, TextStyle::BodyStrong, c(theme().text));
    let state = if shared { "shared" } else { "not shared yet" };
    draw_styled_ellipsized(
        &format!("{}, {state}", kind_line(pack)),
        tx,
        top + title_h,
        room,
        TextStyle::Small,
        c(theme().text_muted),
    );
}

// ---------------------------------------------------------------------------------- editor

/// Where the editor's parts go.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorLayout {
    pub header: Rect,
    /// `None` for a game.
    pub stones: Option<Rect>,
    pub cards: [Rect; 4],
    pub notes: Rect,
    pub keys_top: f32,
    pub whites: [Rect; CHARACTERS],
    pub blacks: [Rect; BLACKS.len()],
}

impl EditorLayout {
    pub fn new(content: Rect, course: bool) -> Self {
        let x = content.x + SIDE;
        let w = content.w - 2.0 * SIDE;
        let header = Rect::new(x, content.y + space::S24, w, size::CONTROL);
        let mut y = header.bottom() + GAP;
        let stones = course.then(|| {
            let r = Rect::new(x, y, w, STONES_H);
            y = r.bottom() + GAP;
            r
        });
        let card_w = (w - 3.0 * space::S12) / 4.0;
        let card_h = card_height(card_w);
        let cards = std::array::from_fn(|i| {
            Rect::new(x + i as f32 * (card_w + space::S12), y, card_w, card_h)
        });
        y += card_h + GAP;
        let words = TextStyle::Body.spec().line_height + TextStyle::Small.spec().line_height;
        let notes_h = NOTES_MIN_H.max(DOT_D + words + space::S24);
        let notes = Rect::new(x, y, w, notes_h);
        let bottom = content.bottom();
        let keys_h = (bottom - notes.bottom() - CHARACTERS_H).clamp(KEYS_MIN_H, KEYS_MAX_H);
        let keys_top = bottom - keys_h;
        let cell = w / CHARACTERS as f32;
        let whites = std::array::from_fn(|i| {
            let left = x + i as f32 * cell + KEY_GAP / 2.0;
            Rect::new(left, keys_top, cell - KEY_GAP, keys_h)
        });
        let blacks = std::array::from_fn(|b| {
            let centre = x + BLACKS[b].0 as f32 * cell;
            Rect::new(centre - cell / 4.0, keys_top, cell / 2.0, keys_h * 0.55)
        });
        Self {
            header,
            stones,
            cards,
            notes,
            keys_top,
            whites,
            blacks,
        }
    }

    /// The key at this point: the black keys lie over the white ones.
    pub fn key_at(&self, x: f32, y: f32) -> Option<Key> {
        if let Some(b) = self.blacks.iter().position(|r| r.contains(x, y)) {
            return Some(Key::Black(b));
        }
        self.whites
            .iter()
            .position(|r| r.contains(x, y))
            .map(Key::White)
    }
}

/// The height of the activity cards, for their longest help in a width of `w`.
fn card_height(w: f32) -> f32 {
    let room = w - 2.0 * space::S16;
    let lines = ACTIVITIES
        .iter()
        .map(|(_, _, help)| wrap_lines(help, TextStyle::Small, room, Some(3)).len())
        .max()
        .unwrap_or(1);
    TextStyle::H3.spec().line_height
        + lines as f32 * TextStyle::Small.spec().line_height
        + space::S4
        + 2.0 * space::S16
}

/// What the editor shows.
pub struct EditorProps<'a> {
    pub pack: &'a Pack,
    pub at: usize,
    /// The sentence under the notes, and whether it says something is wrong.
    pub hint: Option<(&'a str, bool)>,
    /// The white keys held or sounding.
    pub lit: [bool; CHARACTERS],
    pub black_lit: Option<usize>,
    /// How high each character is, in px.
    pub lift: [f32; CHARACTERS],
}

pub fn editor(lay: &EditorLayout, p: &EditorProps, title: &mut TextInput, acts: &mut Vec<Act>) {
    header(lay.header, p, title, acts);
    if let Some(card) = lay.stones {
        stones(card, p, acts);
    }
    activities(lay, p, acts);
    notes(lay.notes, p, acts);
    piano(lay, p);
}

fn header(r: Rect, p: &EditorProps, title: &mut TextInput, acts: &mut Vec<Act>) {
    let back = Rect::new(r.x, r.y, size::CONTROL, size::CONTROL);
    if icon_button(
        id("back"),
        back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        acts.push(Act::Back);
    }
    let picture = Rect::new(back.right() + space::S12, r.y, size::CONTROL, size::CONTROL);
    let which = p.pack.picture;
    if tile(id("picture"), picture, radius::CONTROL, |hover| {
        art::pack_tile(picture, which, radius::CONTROL);
        if hover {
            outline(picture, radius::CONTROL, 2.0, art::CREAM);
        }
    }) {
        acts.push(Act::OpenPicker);
    }
    let mut right = r.right();
    let try_it = props("Try it", ButtonKind::Primary, Some(Icon::Play));
    button_from_right("try", &mut right, r.y, &try_it, acts, Act::Try);
    let share = props("Share", ButtonKind::Secondary, None);
    button_from_right("share", &mut right, r.y, &share, acts, Act::Share);
    let give = props("Give to a child", ButtonKind::Secondary, None);
    button_from_right("give", &mut right, r.y, &give, acts, Act::Give);
    let left = picture.right() + space::S12;
    let field = Rect::new(left, r.y, (right - left).max(0.0), size::CONTROL);
    if text_field(title_id(), field, title, None, true).clicked {
        acts.push(Act::TitleDone);
    }
}

fn stones(card: Rect, p: &EditorProps, acts: &mut Vec<Act>) {
    paint_card(card, true);
    let inner = card.inset_xy(space::S24, 0.0);
    let n = p.pack.stones.len();
    let cy = card.y + card.h / 2.0;

    // Move left, move right and Remove, from the right.
    let mut right = inner.right();
    if n > 1 {
        let remove = props("Remove", ButtonKind::Secondary, None);
        button_from_right(
            "remove",
            &mut right,
            cy - size::CONTROL / 2.0,
            &remove,
            acts,
            Act::RemoveStone,
        );
        for (name, icon, label, forward, open) in [
            (
                "right",
                Icon::ChevronRight,
                "Move right",
                true,
                p.at + 1 < n,
            ),
            ("left", Icon::Back, "Move left", false, p.at > 0),
        ] {
            right -= size::CONTROL;
            let rect = Rect::new(
                right,
                cy - size::CONTROL / 2.0,
                size::CONTROL,
                size::CONTROL,
            );
            if icon_button(id(name), rect, icon, label, ButtonKind::Secondary, open).clicked {
                acts.push(Act::MoveStone(forward));
            }
            right -= space::S8;
        }
    }

    let can_add = n < kids_pack::MAX_STONES;
    let places = n + usize::from(can_add);
    let gap = space::S16;
    let room = right - space::S8 - inner.x;
    let d = ((room - gap * (places as f32 - 1.0)) / places as f32).min(STONE_D);
    let at = |i: usize| Rect::new(inner.x + i as f32 * (d + gap), cy - d / 2.0, d, d);
    for (i, stone) in p.pack.stones.iter().enumerate() {
        let r = at(i);
        let (x, r_half) = (r.x + d / 2.0, d / 2.0);
        if tile(id("stone").with(i), r, radius::FULL, |_| {
            draw_circle(x, cy, r_half, art::stone_color(i));
            art::pack_stone_icon(
                stone.activity,
                &stone.notes,
                x,
                cy,
                d * 0.65,
                c(theme().on_accent),
            );
            if i == p.at {
                draw_circle_lines(x, cy, r_half + 7.0, 5.0, c(theme().text));
            }
        }) {
            acts.push(Act::Select(i));
        }
    }
    if can_add {
        let r = at(n);
        let x = r.x + d / 2.0;
        if tile(id("add"), r, radius::FULL, |hover| {
            let ring = c(if hover {
                theme().text
            } else {
                theme().text_muted
            });
            paint_dashed_rect(r, d / 2.0, 3.0, ring);
            draw_icon(Icon::Plus, x, cy, 36.0, c(theme().text));
        }) {
            acts.push(Act::AddStone);
        }
    }
}

fn activities(lay: &EditorLayout, p: &EditorProps, acts: &mut Vec<Act>) {
    let current = p.pack.stones[p.at].activity;
    for ((activity, name, help), r) in ACTIVITIES.into_iter().zip(lay.cards) {
        let on = activity == current;
        if tile(id(name), r, radius::CARD, |hover| {
            let bg = match (on, hover) {
                (true, _) => theme().accent_soft,
                (false, true) => theme().surface_hover,
                (false, false) => theme().surface,
            };
            fill(r, radius::CARD, c(bg));
            if on {
                outline(r, radius::CARD, 3.0, c(theme().accent));
            }
            let inner = r.inset(space::S16);
            let title_h = TextStyle::H3.spec().line_height;
            activity_icon(activity, inner.x + 14.0, inner.y + title_h / 2.0);
            draw_styled_ellipsized(
                name,
                inner.x + 36.0,
                inner.y,
                inner.w - 36.0,
                TextStyle::H3,
                c(theme().text),
            );
            let line_h = TextStyle::Small.spec().line_height;
            let lines = wrap_lines(help, TextStyle::Small, inner.w, Some(3));
            for (i, line) in lines.iter().enumerate() {
                let y = inner.y + title_h + space::S4 + i as f32 * line_h;
                draw_styled(line, inner.x, y, TextStyle::Small, c(theme().text_muted));
            }
        }) {
            acts.push(Act::Activity(activity));
        }
    }
}

/// A note, a bulb, an ear or a moon, around `x`, `y`.
fn activity_icon(activity: Activity, x: f32, y: f32) {
    let color = c(theme().accent_text);
    match activity {
        Activity::Learn => draw_icon(Icon::Music, x, y, 28.0, color),
        Activity::Light => art::phase_icon_in(PhaseIcon::Bulb, x, y, 28.0, color),
        Activity::Ear => art::phase_icon_in(PhaseIcon::Ear, x, y, 28.0, color),
        Activity::Wake => {
            let moon = Rect::new(x - 14.0, y - 14.0, 28.0, 28.0);
            art::draw_picture(moon, Picture::Moon, color);
        }
    }
}

/// The notes of the stone as coloured dots, the hint, Listen and Undo.
fn notes(card: Rect, p: &EditorProps, acts: &mut Vec<Act>) {
    paint_card(card, true);
    let inner = card.inset_xy(space::S24, 0.0);
    let notes = &p.pack.stones[p.at].notes;
    let y = card.y + (card.h - size::CONTROL) / 2.0;
    let mut right = inner.right();
    for (name, label, act) in [
        ("undo", "Undo", Act::Undo),
        ("listen", "Listen", Act::Listen),
    ] {
        let mut props = props(label, ButtonKind::Secondary, None);
        props.enabled = !notes.is_empty();
        button_from_right(name, &mut right, y, &props, acts, act);
    }
    let room = (right - space::S8 - inner.x).max(0.0);
    let hint_h = p.hint.map_or(0.0, |_| TextStyle::Small.spec().line_height);
    let gap = if p.hint.is_some() { space::S8 } else { 0.0 };
    let d = ((room - space::S8 * (kids_pack::MAX_NOTES as f32 - 1.0))
        / kids_pack::MAX_NOTES as f32)
        .min(DOT_D);
    let row_h = if notes.is_empty() {
        TextStyle::Body.spec().line_height
    } else {
        d
    };
    let top = card.y + (card.h - row_h - gap - hint_h) / 2.0;
    if notes.is_empty() {
        draw_styled_ellipsized(
            PLAY_HINT,
            inner.x,
            top,
            room,
            TextStyle::Body,
            c(theme().text_muted),
        );
    }
    for (i, &note) in notes.iter().enumerate() {
        let note = usize::from(note);
        let r = Rect::new(inner.x + i as f32 * (d + space::S8), top, d, d);
        draw_circle(r.x + d / 2.0, r.y + d / 2.0, d / 2.0, art::note_color(note));
        name_in(NAMES[note], r);
    }
    if let Some((text, wrong)) = p.hint {
        let color = if wrong {
            theme().accent_text
        } else {
            theme().text_muted
        };
        let y = top + row_h + gap;
        draw_styled_ellipsized(text, inner.x, y, room, TextStyle::Small, c(color));
    }
}

/// A note's name on its coloured disc, left out when the disc is too small for it.
fn name_in(name: &str, disc: Rect) {
    let style = TextStyle::Caption;
    if text_width(name, style) <= disc.w - 4.0 {
        centred(name, disc, style, c(theme().on_accent));
    }
}

/// The characters on their keys, each key with its name.
fn piano(lay: &EditorLayout, p: &EditorProps) {
    let cell = lay.whites[0].w + KEY_GAP;
    let above = lay.keys_top - lay.notes.bottom() - 6.0 - JUMP;
    let scale = CHARACTER_SCALE
        .min(cell * 0.6 / art::BODY_W)
        .min(CHARACTER_SCALE * above / 156.0);
    for (i, key) in lay.whites.iter().enumerate() {
        // The mockup's heights, from the tall C down to the small one.
        let tall = (156.0 - 9.0 * i as f32) / CHARACTER_SCALE;
        art::character(&Character {
            scale,
            tall,
            face: Face {
                awake: true,
                singing: p.lift[i] > 0.0,
            },
            ..Character::standing(
                i,
                key.x + key.w / 2.0,
                lay.keys_top - 6.0 - p.lift[i],
                c(theme().bg),
            )
        });
    }
    let dot_d = DOT_D.min(cell * 0.5);
    let dot_y = lay.whites[0].bottom() - dot_d;
    let keys = Keys {
        whites: &lay.whites,
        blacks: &lay.blacks,
        colors: KeyColors {
            white: art::CREAM,
            black: art::EBONY,
            black_lit: art::EBONY_LIT,
        },
        radius: radius::CARD,
        black_radius: radius::CONTROL,
        dot_d,
        dot_y,
        target: None,
        breath: 0.0,
    };
    paint_keys(&keys, |key| match key {
        Key::White(i) => p.lit[i],
        Key::Black(b) => p.black_lit == Some(b),
    });
    for (i, key) in lay.whites.iter().enumerate() {
        let x = key.x + (key.w - dot_d) / 2.0;
        name_in(NAMES[i], Rect::new(x, dot_y - dot_d / 2.0, dot_d, dot_d));
    }
}

// -------------------------------------------------------------------------------- overlays

/// Where the picture picker opens: under the picture button.
pub fn picker_rect(lay: &EditorLayout) -> Rect {
    let (pad, gap) = (space::S20, space::S12);
    Rect::new(
        lay.header.x + size::CONTROL + space::S12,
        lay.header.bottom() + space::S12,
        4.0 * PICTURE_D + 3.0 * gap + 2.0 * pad,
        2.0 * PICTURE_D + gap + 2.0 * pad,
    )
}

/// The eight pictures, over the page.
pub fn picker(lay: &EditorLayout, current: Picture, acts: &mut Vec<Act>) {
    let panel = picker_rect(lay);
    let (cw, ch) = crate::gfx::virtual_size();
    with_layer(Layer::Overlay, || {
        modal_rect(Rect::new(0.0, 0.0, cw, ch));
        paint_popover_panel(panel);
        for (i, which) in Picture::ALL.into_iter().enumerate() {
            let step = PICTURE_D + space::S12;
            let r = Rect::new(
                panel.x + space::S20 + (i % 4) as f32 * step,
                panel.y + space::S20 + (i / 4) as f32 * step,
                PICTURE_D,
                PICTURE_D,
            );
            if tile(id("choose").with(i), r, radius::CARD, |hover| {
                let bg = if hover {
                    theme().surface_hover
                } else {
                    theme().track
                };
                fill(r, radius::CARD, c(bg));
                if which == current {
                    outline(r, radius::CARD, 3.0, c(theme().accent));
                }
                art::draw_picture(r.inset(space::S16), which, c(theme().text));
            }) {
                acts.push(Act::Picture(which));
            }
        }
    });
}

/// "Give to a child": who, and who has it already.
pub fn give(chooser: &mut ChildChooser, acts: &mut Vec<Act>) {
    let inner_w = GIVE_W - 2.0 * space::S32;
    let line = TextStyle::Small.spec().line_height;
    let update = chooser
        .children()
        .iter()
        .any(|child| child.has_it && chooser.is_picked(&child.id));
    let note = if update {
        wrap_lines(UPDATES, TextStyle::Small, inner_w, None)
    } else {
        Vec::new()
    };
    let note_h = if update {
        note.len() as f32 * line + space::S12
    } else {
        0.0
    };
    let chooser_h = chooser.height(inner_w);
    let body_h = chooser_h + note_h + space::S24 + size::CONTROL;
    let spec = FormModal {
        title: "Give to a child".into(),
        width: GIVE_W,
        dismissable: true,
    };
    let response = form_modal(id("give-dialog"), &spec, body_h, |body| {
        let area = Rect::new(body.x, body.y, body.w, chooser_h);
        if chooser.draw(id("children"), area) {
            acts.push(Act::ToggleChild);
        }
        for (i, text) in note.iter().enumerate() {
            let y = area.bottom() + space::S12 + i as f32 * line;
            draw_styled(text, body.x, y, TextStyle::Small, c(theme().text_muted));
        }
        let y = body.bottom() - size::CONTROL;
        let names = chooser.picked_names();
        let label = match names.as_slice() {
            [] => "Choose a child".to_string(),
            [one] => format!("Give to {one}"),
            many => format!("Give to {} children", many.len()),
        };
        let label = ellipsize(&label, TextStyle::BodyStrong, inner_w / 2.0);
        let mut x = body.x;
        if !chooser.is_empty() {
            let mut give = props(&label, ButtonKind::Primary, None);
            give.enabled = !names.is_empty();
            let w = button_width(&give);
            if button(id("give-now"), Rect::new(x, y, w, size::CONTROL), &give).clicked {
                acts.push(Act::GiveNow);
            }
            x += w + space::S12;
        }
        let close = if chooser.is_empty() {
            "Close"
        } else {
            "Cancel"
        };
        let close = props(close, ButtonKind::Secondary, None);
        let w = button_width(&close);
        if button(id("give-close"), Rect::new(x, y, w, size::CONTROL), &close).clicked {
            acts.push(Act::CloseGive);
        }
    });
    if response.dismissed {
        acts.push(Act::CloseGive);
    }
}

/// The try-out's own button, where kids mode has its home button.
pub fn edit_button(corner: Rect, acts: &mut Vec<Act>) {
    if button(id("edit"), edit_rect(corner), &edit_props()).clicked {
        acts.push(Act::EndPreview);
    }
}

fn edit_props() -> ButtonProps<'static> {
    props("Edit", ButtonKind::Secondary, Some(Icon::Back))
}

pub fn edit_rect(corner: Rect) -> Rect {
    Rect::new(
        corner.x,
        corner.y,
        button_width(&edit_props()),
        size::CONTROL,
    )
}
