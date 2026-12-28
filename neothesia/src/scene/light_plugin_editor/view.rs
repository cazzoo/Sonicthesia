//! Drawing the editor: the header, the rules or the code, and the small song to try them.
//! Reads the [`Editor`] model and reports what the player did as [`Action`]s; the scene
//! carries them out.

use ::devices::DeviceId;
use light_plugins::{Applied, MAX_RULES, Rgb, Rule, RuleColour, RuleHand, apply};
use neothesia_core::design::studio::{Rgba, TextStyle, ThemeKind, radius, space};

use super::keys::{SPAN, hand_colour, key_name};
use super::model::Editor;
use super::practice::Practice;
use super::setup::Reply;
use super::words::{Part, Word, parts};
use crate::gfx::{
    self, Color, KeyCode, draw_circle, draw_code_line, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized, draw_wrapped, ellipsize,
    text_width,
};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button, lerp,
};
use crate::ui::kit::code_editor::{CodeEditorState, code_editor};
use crate::ui::kit::containers::{scroll_area_on, scroll_start_at, scroll_to};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::interact::{interact, paint_focus_ring, pointer_over};
use crate::ui::kit::overlay::{ConfirmSpec, MenuItem, MenuSpec, OverlayResult, Overlays, tooltip};
use crate::ui::kit::segmented::segmented;
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::kit::{WidgetId, focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, stage_theme, theme, theme_kind, with_theme};

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Back,
    LeaveAnyway,
    Rename(String),
    Source(String),
    AddRule,
    RemoveRule(usize),
    MoveRuleUp(usize),
    SetWord(usize, Word),
    /// "Set up the lights".
    SetUp,
    /// Yes to replacing the code written by hand.
    StartSetUp,
    CloseSetUp,
    Setup(Reply),
    Skip,
    BuildMyself,
    SearchCommunity,
    Share,
    UseOnKeyboard,
    UseOn(DeviceId),
    MakeCopy,
    /// A key of the on-screen keyboard is held down, then let go.
    PressScreen(u8),
    ReleaseScreen(u8),
    /// The window lost focus: releases may never arrive.
    FocusLost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Leave,
    /// The set-up would replace code written by hand.
    Replace,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Rules,
    Code,
}

/// What the editor keeps between frames.
#[derive(Default)]
pub struct ViewState {
    pub overlays: Overlays,
    asking: Option<Ask>,
    pub tab: Tab,
    /// The word whose choices are open.
    picking: Option<(usize, Part)>,
    /// The rule to scroll into view, and how far the list is scrolled.
    reveal: Option<usize>,
    scroll: f32,
    pub code: CodeEditorState,
    /// The text last given to or taken from the code editor.
    synced: Option<String>,
    title: Option<TextInput>,
    /// The keyboards offered by the open "Use on my keyboard" menu.
    offered: Vec<DeviceId>,
    /// Where the on-screen keyboard was last drawn.
    pub keyboard_rect: Rect,
    /// The key of it the pointer is holding.
    screen_down: Option<u8>,
}

impl ViewState {
    /// The name in the header's field, if it is being typed; the field closes.
    pub fn take_typed_name(&mut self) -> Option<String> {
        self.title.take().map(|input| input.text)
    }

    /// Open the choices of a word.
    pub fn pick(&mut self, rule: usize, part: Part) {
        self.picking = Some((rule, part));
        self.reveal = Some(rule);
    }

    pub fn close_picker(&mut self) {
        self.picking = None;
        self.reveal = None;
    }

    pub fn ask(&mut self, ask: Ask) {
        let (title, body, primary) = match ask {
            Ask::Leave => (
                "Leave without saving your last changes?",
                "The last version that was saved is kept.",
                "Leave",
            ),
            Ask::Replace => (
                "Replace your code?",
                "Setting up the lights writes new code. Your rules are kept.",
                "Set up",
            ),
        };
        self.asking = Some(ask);
        self.overlays.open_confirm(ConfirmSpec {
            title: title.into(),
            body: body.into(),
            primary: primary.into(),
            secondary: Some("Cancel".into()),
            danger: true,
            icon: None,
        });
    }

    /// "Use on my keyboard" with several keyboards: a menu under the button.
    pub fn choose_keyboard(&mut self, keyboards: &[(DeviceId, String)], canvas_w: f32) {
        self.offered = keyboards.iter().map(|(id, _)| id.clone()).collect();
        self.overlays.open_owned_menu(
            id("use"),
            MenuSpec {
                anchor: header_layout(canvas_w, Buttons::Own).primary,
                items: keyboards
                    .iter()
                    .map(|(_, name)| MenuItem::new(name))
                    .collect(),
            },
            0,
        );
    }
}

/// What the page shows besides the model.
pub struct Props<'a> {
    pub editor: &'a Editor,
    /// The line under the code, and whether all is well.
    pub status: (String, bool),
    pub error_line: Option<usize>,
    pub buttons: Buttons,
    pub practice: &'a Practice,
    /// A keyboard a plug-in can light is connected.
    pub connected: bool,
}

/// The header's buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buttons {
    Own,
    /// From the community: "Make my own copy".
    Community,
}

pub(super) fn id(name: &str) -> WidgetId {
    WidgetId::new("light-editor").with(name)
}

const PAD_X: f32 = 56.0;
pub(super) const PAD_Y: f32 = 36.0;
/// The widest the page grows; wider windows keep it centred.
const MAX_W: f32 = 1480.0;
pub(super) const HEADER_H: f32 = 72.0;
pub(super) const BUTTON_H: f32 = 56.0;
const CONTENT_Y: f32 = PAD_Y + HEADER_H + space::S20;
const TABS_W: f32 = 220.0;
const KEYS_H: f32 = 200.0;
const TRY_H: f32 = 32.0;

/// The left edge and width of the page on a canvas `w` wide.
pub(super) fn column(w: f32) -> (f32, f32) {
    let cw = (w - 2.0 * PAD_X).min(MAX_W);
    ((w - cw) / 2.0, cw)
}

/// Where the "Try it" row starts; what the tabs show ends above it.
fn try_y() -> f32 {
    gfx::VIRTUAL_H - PAD_Y - KEYS_H - space::S12 - TRY_H
}

pub(super) struct Header {
    pub back: Rect,
    pub title: Rect,
    pub tabs: Rect,
    pub set_up: Rect,
    pub secondary: Rect,
    pub primary: Rect,
}

pub(super) fn large(label: &'static str, kind: ButtonKind) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Large,
        ..Default::default()
    }
}

pub(super) fn header_layout(w: f32, buttons: Buttons) -> Header {
    let (x, cw) = column(w);
    let y = PAD_Y + (HEADER_H - BUTTON_H) / 2.0;
    let gap = space::S12;
    let width = |label| button_width(&large(label, ButtonKind::Secondary));
    let back = Rect::new(x, y, BUTTON_H, BUTTON_H);
    let primary_w = width("Use on my keyboard");
    let primary = Rect::new(x + cw - primary_w, y, primary_w, BUTTON_H);
    let before = |r: Rect, w: f32| Rect::new(r.x - gap - w, y, w, BUTTON_H);
    let secondary = before(
        primary,
        width(match buttons {
            Buttons::Own => "Share",
            Buttons::Community => "Make my own copy",
        }),
    );
    let set_up = before(secondary, width("Set up the lights"));
    // A community plug-in cannot be set up again, so its name gets the room.
    let tabs = before(
        match buttons {
            Buttons::Own => set_up,
            Buttons::Community => secondary,
        },
        TABS_W,
    );
    let title_x = back.right() + space::S16;
    Header {
        back,
        title: Rect::new(title_x, PAD_Y, tabs.x - space::S16 - title_x, HEADER_H),
        tabs,
        set_up,
        secondary,
        primary,
    }
}

pub(super) fn line_h(style: TextStyle) -> f32 {
    style.spec().line_height
}

pub(super) fn text(s: &str, x: f32, y: f32, style: TextStyle, color: Rgba) {
    draw_styled(s, x, y, style, c(color));
}

pub(super) fn centred(s: &str, r: Rect, y: f32, style: TextStyle, color: Color) {
    let s = ellipsize(s, style, r.w);
    draw_styled(
        &s,
        r.x + (r.w - text_width(&s, style)) / 2.0,
        y,
        style,
        color,
    );
}

pub(super) fn rgb(colour: Rgb) -> Color {
    Color::from_rgba(colour[0], colour[1], colour[2], 255)
}

pub(super) fn fill(r: Rect, corner: f32, color: Color) {
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, corner, color);
}

pub(super) fn outline(r: Rect, corner: f32, thickness: f32, color: Color) {
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, corner, thickness, color);
}

pub(super) fn card(r: Rect, corner: f32) {
    let p = theme();
    fill(r, corner, c(p.surface));
    if theme_kind() != ThemeKind::Dark {
        outline(r, corner, 1.0, c(p.border));
    }
}

pub fn draw(state: &mut ViewState, p: &Props) -> Vec<Action> {
    let mut out = Vec::new();
    let (w, _) = gfx::virtual_size();
    state.overlays.handle_escape();
    if state
        .picking
        .is_some_and(|(i, _)| i >= p.editor.rules().len())
    {
        state.close_picker();
    }
    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, c(theme().bg));
    header(state, p, w, &mut out);
    let (x, cw) = column(w);
    let applied = apply(p.editor.rules(), &p.practice.events());
    let area = Rect::new(x, CONTENT_Y, cw, try_y() - space::S20 - CONTENT_Y);
    match state.tab {
        Tab::Rules => rules_tab(state, p, &applied, area, &mut out),
        Tab::Code => code_tab(state, p, area, &mut out),
    }
    try_it(state, p, &applied, x, cw, &mut out);
    overlays(state, &mut out);
    screen_release(state, &mut out);
    // Escape closes the choices, then leaves the name field, then the page.
    if focus::consume_unclaimed(KeyCode::Escape) {
        if state.picking.is_some() {
            state.close_picker();
        } else if state.title.take().is_none() {
            out.push(Action::Back);
        }
    }
    out
}

/// The end of a press on the on-screen keyboard, and of every press when the window is left.
pub(super) fn screen_release(state: &mut ViewState, out: &mut Vec<Action>) {
    if !input::input().primary_down
        && let Some(key) = state.screen_down.take()
    {
        out.push(Action::ReleaseScreen(key));
    }
    if input::input().focus_lost {
        out.push(Action::FocusLost);
    }
}

/// Draw the open question or menu; a "yes" becomes its action.
fn overlays(state: &mut ViewState, out: &mut Vec<Action>) {
    match state.overlays.draw() {
        Some(OverlayResult::DialogPrimary) => match state.asking.take() {
            Some(Ask::Leave) => out.push(Action::LeaveAnyway),
            Some(Ask::Replace) => out.push(Action::StartSetUp),
            None => {}
        },
        Some(OverlayResult::DialogSecondary | OverlayResult::DialogDismissed) => {
            state.asking = None;
        }
        _ => {}
    }
    if let Some(k) = state.overlays.take_chosen(id("use"))
        && let Some(device) = state.offered.get(k)
    {
        out.push(Action::UseOn(device.clone()));
    }
}

fn header(state: &mut ViewState, p: &Props, w: f32, out: &mut Vec<Action>) {
    let pal = theme();
    let h = header_layout(w, p.buttons);
    if icon_button(
        id("back"),
        h.back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        out.push(Action::Back);
    }
    title(state, p, h.title, out);

    fill(h.tabs, radius::CONTROL, c(pal.surface));
    let mut tab = usize::from(state.tab == Tab::Code);
    if segmented(id("tabs"), h.tabs, &["Rules", "Code"], &mut tab, true).clicked {
        state.tab = if tab == 1 { Tab::Code } else { Tab::Rules };
        state.close_picker();
    }
    if p.buttons == Buttons::Own {
        let set_up = large("Set up the lights", ButtonKind::Secondary);
        if button(id("set-up"), h.set_up, &set_up).clicked {
            out.push(Action::SetUp);
        }
    }
    match p.buttons {
        Buttons::Own => {
            if button(
                id("share"),
                h.secondary,
                &large("Share", ButtonKind::Secondary),
            )
            .clicked
            {
                out.push(Action::Share);
            }
        }
        Buttons::Community => {
            let props = large("Make my own copy", ButtonKind::Secondary);
            if button(id("copy"), h.secondary, &props).clicked {
                out.push(Action::MakeCopy);
            }
        }
    }
    let props = large("Use on my keyboard", ButtonKind::Primary);
    if button(id("use"), h.primary, &props).clicked {
        out.push(Action::UseOnKeyboard);
    }
}

/// The name, which turns into a text field when clicked, and what the player is doing.
fn title(state: &mut ViewState, p: &Props, rect: Rect, out: &mut Vec<Action>) {
    let pal = theme();
    let style = TextStyle::H1;
    let y = rect.y;
    // Left out rather than cut when the header is too narrow for it (large text).
    let said = p.practice.said();
    if text_width(&said, TextStyle::Small) <= rect.w {
        text(
            &said,
            rect.x,
            y + line_h(style),
            TextStyle::Small,
            pal.text_muted,
        );
    }
    let field = id("name");
    if state.title.is_none() {
        let shown = ellipsize(&p.editor.name, style, rect.w);
        let hit = Rect::new(rect.x, y, text_width(&shown, style), line_h(style));
        let res = interact(id("title"), hit, !p.editor.read_only, true);
        if res.visual.hover > 0.0 {
            fill(
                Rect::new(hit.x, hit.bottom() - 4.0, hit.w, 2.0),
                1.0,
                c(pal.text_muted),
            );
        }
        if res.visual.focused {
            paint_focus_ring(hit, radius::CHIP, c(pal.bg));
        }
        draw_styled(&shown, rect.x, y, style, c(pal.text));
        if !res.clicked {
            return;
        }
        state.title = Some(TextInput::new(60, "Name").with_text(&p.editor.name));
        focus::focus(field);
    }
    let Some(input_state) = &mut state.title else {
        return;
    };
    fill(rect, 0.0, c(pal.bg));
    let r = Rect::new(
        rect.x,
        y + (rect.h - BUTTON_H) / 2.0,
        rect.w.min(560.0),
        BUTTON_H,
    );
    let res = text_field(field, r, input_state, None, true);
    if res.clicked || !res.focused {
        out.push(Action::Rename(input_state.text.clone()));
        state.title = None;
    }
}

// ---------------------------------------------------------------- the rules

const CHIP_PAD: f32 = 14.0;
const CHIP_GAP: f32 = 8.0;
const DOT: f32 = 24.0;
const ROW_PAD: f32 = 16.0;
const ROW_LEFT: f32 = 20.0;
const ROW_GAP: f32 = 10.0;
/// The room of the up and remove buttons at the end of a row.
const TOOLS_W: f32 = 48.0 + 4.0 + 48.0 + 12.0;
pub const HELP: &str = "Tap a word to change it. If two rules fit, the one higher up wins.";
pub const EMPTY: &str = "No rules: your keyboard stays dark. Add a rule to start.";
pub const FULL: &str = "8 rules is the most. Remove one to add another.";
const READ_ONLY: &str = "Make your own copy to change these rules.";

fn chip_h() -> f32 {
    (line_h(TextStyle::BodyStrong) + 20.0).max(52.0)
}

/// The colour shown before a word, if it names one. `Hand` shows the hands' own.
fn dot_of(word: Word, hand: RuleHand) -> Option<(Rgb, Rgb)> {
    let Word::Colour(colour) = word else {
        return None;
    };
    Some(match colour {
        RuleColour::Fixed(colour) => (colour, colour),
        RuleColour::Hand => {
            let (left, right) = (hand_colour(true), hand_colour(false));
            match hand {
                RuleHand::Any => (left, right),
                RuleHand::Right => (right, right),
                RuleHand::Left => (left, left),
            }
        }
    })
}

fn chip_w(word: Word) -> f32 {
    let dot = match word {
        Word::Colour(_) => DOT + 10.0,
        _ => 0.0,
    };
    text_width(&word.label(), TextStyle::BodyStrong) + dot + 2.0 * CHIP_PAD
}

/// One thing in a rule's sentence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    If,
    Then,
    Word(Part),
}

impl Piece {
    fn link(self) -> Option<&'static str> {
        match self {
            Piece::If => Some("If"),
            Piece::Then => Some("then"),
            Piece::Word(_) => None,
        }
    }
}

/// Where the sentence of `rule` goes in a row `w` wide, from the row's corner, and the row's
/// height. A sentence that does not fit goes on a second line; "then" stays with what follows.
pub fn sentence(rule: &Rule, w: f32) -> (Vec<(Piece, Rect)>, f32) {
    let mut pieces = vec![Piece::If];
    for &part in parts(rule) {
        if part == Part::What {
            pieces.push(Piece::Then);
        }
        pieces.push(Piece::Word(part));
    }
    let width = |piece: Piece| match piece {
        Piece::Word(part) => chip_w(part.of(rule)),
        link => text_width(link.link().unwrap_or_default(), TextStyle::H3),
    };
    let end = w - TOOLS_W - ROW_PAD;
    let h = chip_h();
    let (mut x, mut y) = (ROW_LEFT, ROW_PAD);
    let mut out = Vec::new();
    for (i, &piece) in pieces.iter().enumerate() {
        let pw = width(piece);
        let mut need = pw;
        if piece == Piece::Then {
            need += CHIP_GAP + pieces.get(i + 1).map_or(0.0, |&next| width(next));
        }
        if x > ROW_LEFT && x + need > end && !matches!(out.last(), Some((Piece::Then, _))) {
            x = ROW_LEFT;
            y += h + CHIP_GAP;
        }
        out.push((piece, Rect::new(x, y, pw, h)));
        x += pw + CHIP_GAP;
    }
    (out, y + h + ROW_PAD)
}

/// A word as a button; `on` when its choices are open or it is the chosen one.
fn word_chip(r: Rect, word: Word, hand: RuleHand, on: Option<Rgba>, hover: f32) {
    let pal = theme();
    fill(
        r,
        radius::CONTROL,
        lerp(c(pal.surface_raised), c(pal.surface_hover), hover),
    );
    match on {
        Some(colour) => outline(r.inset(1.0), radius::CONTROL, 2.0, c(colour)),
        None => outline(r.inset(0.5), radius::CONTROL, 1.0, c(pal.border)),
    }
    let style = TextStyle::BodyStrong;
    let mut x = r.x + CHIP_PAD;
    if let Some((first, second)) = dot_of(word, hand) {
        let dot = Rect::new(x, r.y + (r.h - DOT) / 2.0, DOT, DOT);
        fill(dot, radius::CHIP, rgb(first));
        if first != second {
            gfx::draw_rounded_rectangle_corners(
                dot.x + DOT / 2.0,
                dot.y,
                DOT / 2.0,
                DOT,
                [0.0, radius::CHIP, radius::CHIP, 0.0],
                rgb(second),
            );
        }
        if theme_kind() != ThemeKind::Dark {
            outline(dot, radius::CHIP, 1.0, c(pal.text_muted));
        }
        x += DOT + 10.0;
    }
    draw_styled(
        &word.label(),
        x,
        r.y + (r.h - line_h(style)) / 2.0,
        style,
        c(pal.text),
    );
}

fn rules_tab(
    state: &mut ViewState,
    p: &Props,
    applied: &Applied,
    area: Rect,
    out: &mut Vec<Action>,
) {
    let rules = p.editor.rules();
    let footer_h = match state.picking {
        Some((i, part)) => rules.get(i).map_or(BUTTON_H, |_| picker_h(part, area.w)),
        None => BUTTON_H,
    };
    let bar = 14.0;
    let rows: Vec<_> = rules.iter().map(|r| sentence(r, area.w - bar)).collect();
    let content_h = rows.iter().map(|(_, h)| h + ROW_GAP).sum::<f32>() - ROW_GAP;
    let content_h = content_h.max(0.0);
    let view_h = content_h.min(area.h - footer_h - space::S16);
    let list = id("rules");
    let view = Rect::new(area.x, area.y, area.w, view_h);
    if let Some(i) = state.reveal.take() {
        // Only as far as needed to show the whole row.
        let top: f32 = rows.iter().take(i).map(|(_, h)| h + ROW_GAP).sum();
        let bottom = top + rows.get(i).map_or(0.0, |(_, h)| *h);
        let offset = state.scroll.min(top).max(bottom - view_h).max(0.0);
        scroll_start_at(list, offset);
        scroll_to(list, offset);
    }
    if !rules.is_empty() {
        let scrolled = scroll_area_on(list, view, content_h, theme().bg, |content| {
            let mut y = content.y;
            for (i, (pieces, h)) in rows.iter().enumerate() {
                let row = Rect::new(area.x, y, area.w - bar, *h);
                rule_row(state, p, applied, i, row, pieces, out);
                y += h + ROW_GAP;
            }
        });
        state.scroll = scrolled.offset;
    }
    let y = if rules.is_empty() {
        area.y
    } else {
        view.bottom() + space::S16
    };
    let footer = Rect::new(area.x, y, area.w, footer_h);
    match state
        .picking
        .and_then(|(i, part)| Some((i, part, *rules.get(i)?)))
    {
        Some((i, part, rule)) => picker(state, i, part, &rule, footer, out),
        None => help_line(p, footer, out),
    }
}

fn rule_row(
    state: &mut ViewState,
    p: &Props,
    applied: &Applied,
    i: usize,
    row: Rect,
    pieces: &[(Piece, Rect)],
    out: &mut Vec<Action>,
) {
    let pal = theme();
    let rule = p.editor.rules()[i];
    let editable = !p.editor.read_only;
    card(row, radius::CARD);
    if applied.fired.get(i) == Some(&true) {
        outline(row.inset(1.5), radius::CARD, 3.0, c(pal.accent));
    }
    for &(piece, r) in pieces {
        let r = Rect::new(row.x + r.x, row.y + r.y, r.w, r.h);
        let Piece::Word(part) = piece else {
            let style = TextStyle::H3;
            let colour = if piece == Piece::If {
                pal.info
            } else {
                pal.accent_text
            };
            text(
                piece.link().unwrap_or_default(),
                r.x,
                r.y + (r.h - line_h(style)) / 2.0,
                style,
                colour,
            );
            continue;
        };
        let wid = id("word").with(i * 4 + part as usize);
        let res = interact(wid, r, editable, true);
        let open = state.picking == Some((i, part));
        word_chip(
            r,
            part.of(&rule),
            rule.hand,
            open.then_some(pal.text),
            res.visual.hover,
        );
        if res.visual.focused {
            paint_focus_ring(r, radius::CONTROL, c(pal.surface));
        }
        if res.clicked {
            if open {
                state.close_picker();
            } else {
                state.pick(i, part);
            }
        }
    }
    if !editable {
        return;
    }
    let y = row.y + (row.h - 48.0) / 2.0;
    let remove = Rect::new(row.right() - 12.0 - 48.0, y, 48.0, 48.0);
    let up = Rect::new(remove.x - 4.0 - 48.0, y, 48.0, 48.0);
    let mut tool = |name: &str, r: Rect, icon: Icon, label: &str, action: Action| {
        let wid = id(name).with(i);
        if icon_button(wid, r, icon, label, ButtonKind::Ghost, true).clicked {
            out.push(action);
        }
        tooltip(wid, r, label);
    };
    if i > 0 {
        tool(
            "up",
            up,
            Icon::ChevronUp,
            "Move this rule up",
            Action::MoveRuleUp(i),
        );
    }
    tool(
        "remove",
        remove,
        Icon::Close,
        "Remove this rule",
        Action::RemoveRule(i),
    );
    // The rule under the open choices is another one now.
    if out
        .iter()
        .any(|a| matches!(a, Action::RemoveRule(_) | Action::MoveRuleUp(_)))
    {
        state.close_picker();
    }
}

/// The line under the rules, with "Add a rule".
fn help_line(p: &Props, r: Rect, out: &mut Vec<Action>) {
    let pal = theme();
    let count = p.editor.rules().len();
    let mut w = r.w;
    if !p.editor.read_only {
        let add = ButtonProps {
            icon: Some(Icon::Plus),
            enabled: count < MAX_RULES,
            ..large("Add a rule", ButtonKind::Secondary)
        };
        let add_w = button_width(&add);
        let at = Rect::new(r.right() - add_w, r.y, add_w, BUTTON_H);
        if button(id("add"), at, &add).clicked {
            out.push(Action::AddRule);
        }
        if count >= MAX_RULES {
            tooltip(id("add-why"), at, "A plug-in holds at most 8 rules");
        }
        w -= add_w + space::S16;
    }
    let line = if p.editor.read_only {
        READ_ONLY
    } else if count == 0 {
        EMPTY
    } else if count >= MAX_RULES {
        FULL
    } else {
        HELP
    };
    let style = TextStyle::Body;
    let lines = gfx::wrap_lines(line, style, w, Some(2)).len();
    let y = r.y + (BUTTON_H - lines as f32 * line_h(style)) / 2.0;
    draw_wrapped(line, r.x, y, w, style, c(pal.text_muted), Some(2));
}

const PICK_PAD: f32 = 20.0;

/// The choices' rects, flowing over lines in a panel `w` wide, from its corner.
pub fn option_rects(part: Part, w: f32) -> Vec<(Word, Rect)> {
    let h = chip_h();
    let (mut x, mut y) = (PICK_PAD, PICK_PAD + line_h(TextStyle::H3) + 12.0);
    part.choices()
        .into_iter()
        .map(|word| {
            let cw = chip_w(word);
            if x > PICK_PAD && x + cw > w - PICK_PAD {
                x = PICK_PAD;
                y += h + CHIP_GAP;
            }
            let r = Rect::new(x, y, cw, h);
            x += cw + CHIP_GAP;
            (word, r)
        })
        .collect()
}

fn picker_h(part: Part, w: f32) -> f32 {
    option_rects(part, w)
        .last()
        .map_or(0.0, |(_, r)| r.bottom() + PICK_PAD)
}

fn picker(
    state: &mut ViewState,
    i: usize,
    part: Part,
    rule: &Rule,
    r: Rect,
    out: &mut Vec<Action>,
) {
    let pal = theme();
    card(r, radius::CARD);
    text(
        part.ask(),
        r.x + PICK_PAD,
        r.y + PICK_PAD,
        TextStyle::H3,
        pal.text,
    );
    let current = part.of(rule);
    for (k, (word, at)) in option_rects(part, r.w).into_iter().enumerate() {
        let at = Rect::new(r.x + at.x, r.y + at.y, at.w, at.h);
        let res = interact(id("option").with(k), at, true, true);
        let chosen = (word == current).then_some(pal.accent);
        word_chip(at, word, rule.hand, chosen, res.visual.hover);
        if res.visual.focused {
            paint_focus_ring(at, radius::CONTROL, c(pal.surface));
        }
        if res.clicked {
            out.push(Action::SetWord(i, word));
            state.close_picker();
            focus::focus(id("word").with(i * 4 + part as usize));
        }
    }
}

// ---------------------------------------------------------------- the code

pub const CODE_LINE: &str =
    "This code sends the lights to your keyboard. The rules decide which keys light up.";
const WORDS_W: f32 = 420.0;

const WORDS: [(&str, &str); 4] = [
    ("send([\u{2026}])", "Send a message"),
    ("nearest(colour, list)", "Closest colour"),
    ("colour.red .green .blue", "0 to 255"),
    ("fn start() \u{b7} fn stop()", "Around a song"),
];

fn words_panel(r: Rect) {
    let pal = theme();
    let row = 28.0;
    let small = line_h(TextStyle::Small);
    let h = 20.0 + 28.0 + WORDS.len() as f32 * (row + small + 12.0) + 20.0;
    card(Rect::new(r.x, r.y, r.w, h.min(r.h)), radius::CARD);
    text(
        "Words you can use",
        r.x + 20.0,
        r.y + 20.0,
        TextStyle::BodyStrong,
        pal.text,
    );
    for (i, (word, what)) in WORDS.iter().enumerate() {
        let y = r.y + 20.0 + 28.0 + 12.0 + i as f32 * (row + small + 12.0);
        draw_code_line(&[(word, c(pal.info))], r.x + 20.0, y, row, 18.0);
        draw_styled_ellipsized(
            what,
            r.x + 20.0,
            y + row,
            r.w - 40.0,
            TextStyle::Small,
            c(pal.text_muted),
        );
    }
}

/// A dot and a line of text, two lines at most.
fn status_line(r: Rect, (message, ok): &(String, bool)) {
    let pal = theme();
    let tone = c(if *ok { pal.success } else { pal.danger });
    let style = TextStyle::BodyStrong;
    draw_circle(r.x + 6.0, r.y + line_h(style) / 2.0, 6.0, tone);
    draw_wrapped(message, r.x + 24.0, r.y, r.w - 24.0, style, tone, Some(2));
}

fn code_tab(state: &mut ViewState, p: &Props, area: Rect, out: &mut Vec<Action>) {
    let pal = theme();
    let used = draw_wrapped(
        CODE_LINE,
        area.x,
        area.y,
        area.w,
        TextStyle::Body,
        c(pal.text_muted),
        Some(2),
    );
    let y = area.y + used.max(line_h(TextStyle::Body)) + space::S12;
    let status_h = 2.0 * line_h(TextStyle::BodyStrong);
    let editor_w = area.w - WORDS_W - space::S24;
    let status = Rect::new(area.x, area.bottom() - status_h, editor_w, status_h);
    let r = Rect::new(area.x, y, editor_w, status.y - space::S12 - y);
    let source = p.editor.code_text();
    if state.synced.as_ref() != Some(&source) {
        state.code.set_text(&source);
        state.synced = Some(source);
    }
    let res = code_editor(
        id("code"),
        r,
        &mut state.code,
        p.error_line,
        p.editor.read_only,
    );
    if res.changed {
        state.synced = Some(state.code.text.clone());
        out.push(Action::Source(state.code.text.clone()));
    }
    status_line(status, &p.status);
    words_panel(Rect::new(
        r.right() + space::S24,
        y,
        WORDS_W,
        area.bottom() - y,
    ));
}

// ---------------------------------------------------------------- the keyboard

fn try_it(
    state: &mut ViewState,
    p: &Props,
    applied: &Applied,
    x: f32,
    cw: f32,
    out: &mut Vec<Action>,
) {
    let pal = theme();
    let y = try_y();
    let style = TextStyle::H2;
    text("Try it", x, y, style, pal.text);
    let mut right = x + cw;
    if !p.connected {
        const NONE: &str = "No keyboard connected";
        let w = text_width(NONE, TextStyle::Small);
        right -= w;
        text(NONE, right, y + 6.0, TextStyle::Small, pal.text_muted);
        right -= space::S16;
    }
    let lx = x + text_width("Try it", style) + space::S16;
    draw_styled_ellipsized(
        &p.practice.line(),
        lx,
        y + 3.0,
        right - lx,
        TextStyle::Body,
        c(pal.text_muted),
    );
    let r = Rect::new(x, y + TRY_H + space::S12, cw, KEYS_H);
    keyboard(state, r, p.practice.keys.window(), &applied.lit, out);
}

/// Room under the keys for the names of the Cs.
const NAMES_H: f32 = 28.0;

/// The five octaves from `base`: where each key is, the white ones first.
pub fn key_rects(r: Rect, base: u8) -> Vec<(u8, Rect)> {
    let kw = (r.w - 20.0) / 36.0;
    let keys_h = r.h - 10.0 - NAMES_H;
    let mut out = Vec::new();
    for black in [false, true] {
        for key in base..base.saturating_add(SPAN).min(128) {
            let pc = usize::from(key % 12);
            if matches!(pc, 1 | 3 | 6 | 8 | 10) != black {
                continue;
            }
            let index = usize::from(key - base) / 12 * 7 + [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6][pc];
            let rect = if black {
                let bw = kw * 0.62;
                Rect::new(
                    r.x + 10.0 + (index as f32 + 1.0) * kw - bw / 2.0,
                    r.y + 10.0,
                    bw,
                    keys_h * 0.6,
                )
            } else {
                Rect::new(r.x + 11.0 + index as f32 * kw, r.y + 10.0, kw - 2.0, keys_h)
            };
            out.push((key, rect));
        }
    }
    out
}

/// The keyboard with `lit` keys; a click plays one. Dark in every theme but high contrast, as
/// a keyboard is.
pub(super) fn keyboard(
    state: &mut ViewState,
    r: Rect,
    base: u8,
    lit: &[Option<Rgb>; 128],
    out: &mut Vec<Action>,
) {
    let keys = key_rects(r, base);
    state.keyboard_rect = r;
    if input::input().primary_pressed
        && state.screen_down.is_none()
        && !state.overlays.is_open()
        && let Some(&(key, _)) = keys.iter().rev().find(|(_, k)| pointer_over(*k))
    {
        state.screen_down = Some(key);
        out.push(Action::PressScreen(key));
    }
    with_theme(stage_theme(theme_kind()), || {
        let pal = theme();
        let white = lerp(c(pal.border), c(pal.text_muted), 0.15);
        fill(r, radius::CONTROL, c(pal.bg));
        for &(key, key_rect) in &keys {
            let black = matches!(key % 12, 1 | 3 | 6 | 8 | 10);
            let colour = match lit[usize::from(key)] {
                Some(lit) => rgb(lit),
                None if black => c(pal.surface),
                None => white,
            };
            gfx::draw_rounded_rectangle_corners(
                key_rect.x,
                key_rect.y,
                key_rect.w,
                key_rect.h,
                [0.0, 0.0, 6.0, 6.0],
                colour,
            );
            if key % 12 == 0 {
                centred(
                    &key_name(key),
                    Rect::new(key_rect.x - 6.0, 0.0, key_rect.w + 12.0, 0.0),
                    key_rect.bottom() + 3.0,
                    TextStyle::Caption,
                    c(pal.text_muted),
                );
            }
        }
    });
}

#[cfg(test)]
impl ViewState {
    pub fn asking(&self) -> Option<Ask> {
        self.asking
    }

    pub fn picking(&self) -> Option<(usize, Part)> {
        self.picking
    }

    pub fn type_name(&mut self, name: &str) {
        self.title = Some(TextInput::new(60, "Name").with_text(name));
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
