//! Drawing the editor and "Find the colours". Reads the [`Editor`] model and reports what the
//! player did as [`Action`]s; the scene carries them out.

use ::devices::DeviceId;
use light_plugins::{PaletteColour, Rgb, Slot, Template, nearest};
use neothesia_core::design::studio::{NOTE_PALETTE, Rgba, TextStyle, ThemeKind, radius, space};

use super::colours::{COLOURS, FindColours};
use super::demo::{Note, key_name, resting};
use super::graph::{self, CLOSEST, GAME, Graph, SEND, WireKind};
use super::live::{Live, SPAN};
use super::model::{Choice, Editor, Message, Mode};
use crate::gfx::{
    self, Color, KeyCode, code_line_xs, draw_circle, draw_code_line, draw_line,
    draw_rounded_rectangle, draw_rounded_rectangle_lines, draw_styled, draw_styled_ellipsized,
    draw_wrapped, ellipsize, text_width,
};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::code_editor::{CodeEditorState, code_editor};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::interact::{
    interact, paint_focus_ring, pointer_over, pop_pointer_clip, push_pointer_clip,
};
use crate::ui::kit::overlay::{ConfirmSpec, MenuItem, MenuSpec, OverlayResult, Overlays};
use crate::ui::kit::segmented::segmented;
use crate::ui::kit::text_input::{TextInput, text_field};
use crate::ui::kit::{WidgetId, focus, input};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, stage_theme, theme, theme_kind, with_theme};

#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    Back,
    Rename(String),
    SetMode(Mode),
    PickTemplate(Template),
    Select(usize),
    Choose(Choice),
    SetNumber(u8),
    StepNumber(i16),
    AddBox,
    RemoveBox,
    DarkOwn(bool),
    EditMessage(Message),
    Source(String),
    TogglePlay,
    FindColours,
    Share,
    UseOnKeyboard,
    UseOn(DeviceId),
    MakeCopy,
    ApplyTemplate(Template),
    BackToBlocks,
    LeaveAnyway,
    Answer(Option<Rgb>),
    AnswerBack,
    UseColours,
    /// Yes to replacing the boxes with the ones the colours need.
    ReplaceWithColours,
    CloseColours,
    /// A key of the on-screen keyboard is held down, then let go.
    PressScreen(u8),
    ReleaseScreen,
    /// The window lost focus: releases may never arrive.
    FocusLost,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Template(Template),
    Blocks,
    Leave,
    /// The found colours would replace the player's boxes.
    Colours,
}

/// What the editor keeps between frames.
#[derive(Default)]
pub struct ViewState {
    pub overlays: Overlays,
    asking: Option<Ask>,
    pub code: CodeEditorState,
    /// The text last given to or taken from the code editor.
    synced: Option<String>,
    title: Option<TextInput>,
    number: Option<TextInput>,
    /// The number field has not been typed in since it got the focus.
    number_fresh: bool,
    /// Minus or plus held: which way, and when to step again.
    hold: Option<(i16, f64)>,
    /// How far the row of boxes is scrolled, and the box it last made room for.
    scroll: f32,
    shown: Option<(Message, usize, usize)>,
    /// The keyboards offered by the open "Use on my keyboard" menu.
    offered: Vec<DeviceId>,
    /// Where the on-screen keyboard was last drawn.
    pub keyboard_rect: Rect,
    /// The pointer is holding a key of it.
    screen_down: bool,
}

impl ViewState {
    /// The name in the header's field, if it is being typed; the field closes.
    pub fn take_typed_name(&mut self) -> Option<String> {
        self.title.take().map(|input| input.text)
    }

    pub fn ask(&mut self, ask: Ask) {
        let (title, body, primary) = match ask {
            Ask::Template(_) => (
                "Start again from this example?",
                "The changes to your boxes will be lost.",
                "Start again",
            ),
            Ask::Blocks => (
                "Go back to the blocks?",
                "Your changes to the code will be lost.",
                "Go back",
            ),
            Ask::Leave => (
                "Leave without saving your last changes?",
                "The last version that was saved is kept.",
                "Leave",
            ),
            Ask::Colours => (
                "Replace your message with three boxes?",
                "Your boxes send no colour number. They will be replaced.",
                "Replace",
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
    /// The line under the code or the boxes, and whether all is well.
    pub status: (String, bool),
    pub error_line: Option<usize>,
    /// The test's note; `None` when no test runs.
    pub playing: Option<Note>,
    pub buttons: Buttons,
    pub live: &'a Live,
    /// How far the dot is along the wires.
    pub pulse: Option<f32>,
    /// The line under "Test".
    pub hint: &'static str,
}

/// The header's buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buttons {
    Own,
    /// From the community: "Make my own copy".
    Community,
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("light-editor").with(name)
}

const PAD_X: f32 = 56.0;
const PAD_Y: f32 = 36.0;
const HEADER_H: f32 = 56.0;
const GAP: f32 = space::S24;
const MODE_W: f32 = 280.0;
const CARD_PAD: f32 = 28.0;
const TABS_H: f32 = 60.0;
const PANEL_R: f32 = 14.0;

struct Header {
    back: Rect,
    title: Rect,
    mode: Rect,
    secondary: Rect,
    primary: Rect,
}

fn large(label: &'static str, kind: ButtonKind) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind,
        size: ButtonSize::Large,
        ..Default::default()
    }
}

fn header_layout(w: f32, buttons: Buttons) -> Header {
    let back = Rect::new(PAD_X, PAD_Y, HEADER_H, HEADER_H);
    let primary_w = button_width(&large("Use on my keyboard", ButtonKind::Primary));
    let secondary_w = match buttons {
        Buttons::Own => button_width(&large("Share", ButtonKind::Secondary)),
        Buttons::Community => button_width(&large("Make my own copy", ButtonKind::Secondary)),
    };
    let primary = Rect::new(w - PAD_X - primary_w, PAD_Y, primary_w, HEADER_H);
    let secondary = Rect::new(
        primary.x - space::S16 - secondary_w,
        PAD_Y,
        secondary_w,
        HEADER_H,
    );
    let mode = Rect::new(secondary.x - space::S16 - MODE_W, PAD_Y, MODE_W, HEADER_H);
    let title_x = back.right() + space::S16;
    Header {
        back,
        title: Rect::new(title_x, PAD_Y, mode.x - space::S16 - title_x, HEADER_H),
        mode,
        secondary,
        primary,
    }
}

/// The graph card and the right column.
pub fn columns(w: f32) -> (Rect, Rect) {
    let y = PAD_Y + HEADER_H + GAP;
    let h = gfx::VIRTUAL_H - PAD_Y - y;
    let inner = w - 2.0 * PAD_X;
    let right_w = (inner - GAP - (graph::WIDTH + 2.0 * CARD_PAD)).clamp(480.0, 800.0);
    let left = Rect::new(PAD_X, y, inner - GAP - right_w, h);
    (left, Rect::new(left.right() + GAP, y, right_w, h))
}

fn card(r: Rect, corner: f32) {
    let p = theme();
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, corner, c(p.surface));
    if theme_kind() != ThemeKind::Dark {
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, corner, 1.0, c(p.border));
    }
}

fn fill(r: Rect, corner: f32, color: Color) {
    draw_rounded_rectangle(r.x, r.y, r.w, r.h, corner, color);
}

fn outline(r: Rect, corner: f32, thickness: f32, color: Color) {
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, corner, thickness, color);
}

fn line_h(style: TextStyle) -> f32 {
    style.spec().line_height
}

fn text(s: &str, x: f32, y: f32, style: TextStyle, color: Rgba) {
    draw_styled(s, x, y, style, c(color));
}

fn centred(s: &str, r: Rect, y: f32, style: TextStyle, color: Color) {
    let s = ellipsize(s, style, r.w);
    draw_styled(
        &s,
        r.x + (r.w - text_width(&s, style)) / 2.0,
        y,
        style,
        color,
    );
}

fn rgb(colour: Rgb) -> Color {
    Color::from_rgba(colour[0], colour[1], colour[2], 255)
}

/// The colour a kind of box and its wires are drawn in.
fn ink(choice: Choice) -> Color {
    let p = theme();
    let token = match choice {
        Choice::Key => p.info,
        Choice::ColourNumber => NOTE_PALETTE[4],
        Choice::Red | Choice::Green | Choice::Blue => p.accent_text,
        Choice::Number => p.text_muted,
    };
    // The violet is too faint on a light card.
    match (choice, theme_kind()) {
        (Choice::ColourNumber, ThemeKind::Light) => {
            crate::ui::kit::button::lerp(c(token), c(p.text), 0.45)
        }
        _ => c(token),
    }
}

fn wire_ink(kind: WireKind) -> Color {
    ink(match kind {
        WireKind::Key => Choice::Key,
        WireKind::Colour => Choice::Red,
        WireKind::Number => Choice::ColourNumber,
    })
}

fn short_label(choice: Choice, many: bool) -> &'static str {
    match choice {
        Choice::ColourNumber if many => "Colour",
        Choice::ColourNumber => "Colour no.",
        other => other.label(),
    }
}

/// What a box would send for the shown note; `dark` has no colour.
fn value(slot: Slot, note: Note, palette: &[PaletteColour], dark: bool) -> u8 {
    let colour = |i: usize| if dark { 0 } else { note.colour[i] / 2 };
    match slot {
        Slot::Fixed(n) => n,
        Slot::Key => note.key,
        Slot::ColourNumber if dark => 0,
        Slot::ColourNumber => closest(note.colour, palette)
            .and_then(|i| palette.get(i))
            .map_or(0, |p| p.number),
        Slot::Red => colour(0),
        Slot::Green => colour(1),
        Slot::Blue => colour(2),
    }
}

fn closest(colour: Rgb, palette: &[PaletteColour]) -> Option<usize> {
    let known: Vec<Rgb> = palette.iter().map(|p| p.colour).collect();
    (!known.is_empty()).then(|| nearest(colour, &known))
}

pub fn draw(state: &mut ViewState, p: &Props) -> Vec<Action> {
    let mut out = Vec::new();
    let (w, _) = gfx::virtual_size();
    state.overlays.handle_escape();
    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, c(theme().bg));
    header(state, p, w, &mut out);
    let (left, right) = columns(w);
    graph_column(state, p, left, &mut out);
    right_column(state, p, right, &mut out);
    overlays(state, p, &mut out);
    if state.screen_down && !input::input().primary_down {
        state.screen_down = false;
        out.push(Action::ReleaseScreen);
    }
    focus_lost(&mut out);
    // Escape first leaves the name field.
    if focus::consume_unclaimed(KeyCode::Escape) && state.title.take().is_none() {
        out.push(Action::Back);
    }
    out
}

fn focus_lost(out: &mut Vec<Action>) {
    if input::input().focus_lost {
        out.push(Action::FocusLost);
    }
}

/// Draw the open question or menu; a "yes" becomes its action.
fn confirm(state: &mut ViewState, out: &mut Vec<Action>) {
    let result = state.overlays.draw();
    match result {
        Some(OverlayResult::DialogPrimary) => match state.asking.take() {
            Some(Ask::Template(t)) => out.push(Action::ApplyTemplate(t)),
            Some(Ask::Blocks) => out.push(Action::BackToBlocks),
            Some(Ask::Leave) => out.push(Action::LeaveAnyway),
            Some(Ask::Colours) => out.push(Action::ReplaceWithColours),
            None => {}
        },
        Some(OverlayResult::DialogSecondary | OverlayResult::DialogDismissed) => {
            state.asking = None;
        }
        _ => {}
    }
}

fn overlays(state: &mut ViewState, p: &Props, out: &mut Vec<Action>) {
    confirm(state, out);
    if let Some(k) = state.overlays.take_chosen(id("use"))
        && let Some(device) = state.offered.get(k)
    {
        out.push(Action::UseOn(device.clone()));
    }
    if let Some(k) = state.overlays.take_chosen(id("dark-change"))
        && !p.editor.read_only
    {
        out.push(Action::DarkOwn(k == 1));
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

    fill(h.mode, radius::CONTROL, c(pal.surface));
    let mut mode = usize::from(p.editor.mode() == Mode::Code);
    if segmented(id("mode"), h.mode, &["Blocks", "Code"], &mut mode, true).clicked {
        out.push(Action::SetMode(if mode == 1 {
            Mode::Code
        } else {
            Mode::Blocks
        }));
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

/// The name, which turns into a text field when clicked.
fn title(state: &mut ViewState, p: &Props, rect: Rect, out: &mut Vec<Action>) {
    let pal = theme();
    let style = TextStyle::H1;
    let y = rect.y + (rect.h - line_h(style)) / 2.0;
    let field = id("name");
    if state.title.is_none() {
        let shown = ellipsize(&p.editor.name, style, rect.w);
        let hit = Rect::new(rect.x, rect.y, text_width(&shown, style), rect.h);
        let res = interact(id("title"), hit, !p.editor.read_only, true);
        if res.visual.hover > 0.0 {
            fill(
                Rect::new(hit.x, y + line_h(style), hit.w, 2.0),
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
    let r = Rect::new(rect.x, rect.y, rect.w.min(560.0), rect.h);
    let res = text_field(field, r, input_state, None, true);
    if res.clicked || !res.focused {
        out.push(Action::Rename(input_state.text.clone()));
        state.title = None;
    }
}

fn graph_column(state: &mut ViewState, p: &Props, left: Rect, out: &mut Vec<Action>) {
    card(left, radius::CARD);
    let x = left.x + (left.w - graph::WIDTH) / 2.0;
    let mut y = left.y + CARD_PAD;
    if let Some(template) = p.editor.template
        && !p.editor.read_only
    {
        const ALL: [Template; 3] = [
            Template::SeveralColours,
            Template::OneColour,
            Template::AnyColour,
        ];
        let r = Rect::new(x, y, graph::WIDTH, TABS_H);
        fill(r, radius::CONTROL, c(theme().surface_raised));
        let mut at = ALL.iter().position(|t| *t == template).unwrap_or(0);
        let labels = ["Several colours", "One colour", "Any colour"];
        if segmented(id("templates"), r, &labels, &mut at, true).clicked {
            out.push(Action::PickTemplate(ALL[at]));
        }
        y += TABS_H + GAP;
    }
    match p.editor.mode() {
        Mode::Blocks => {
            blocks_graph(state, p, x, y, out);
            if !p.status.1 {
                status_line(
                    Rect::new(x, y + graph::HEIGHT + space::S16, graph::WIDTH, 28.0),
                    &p.status,
                );
            }
        }
        Mode::Code => {
            let bottom = left.bottom() - CARD_PAD;
            let status = Rect::new(x, bottom - 56.0, graph::WIDTH, 56.0);
            let r = Rect::new(x, y, graph::WIDTH, status.y - space::S16 - y);
            let text = p.editor.code_text();
            if state.synced.as_ref() != Some(&text) {
                state.code.set_text(&text);
                state.synced = Some(text);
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
        }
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

fn node_box(r: Rect, title: &str) {
    let pal = theme();
    fill(r, radius::CARD, c(pal.surface_raised));
    outline(r, radius::CARD, 1.0, c(pal.border));
    text(title, r.x + 25.0, r.y + 18.0, TextStyle::H3, pal.text);
}

/// A wire; `live` while a key is pressed: brighter and thicker.
fn draw_wire(from: (f32, f32), to: (f32, f32), color: Color, live: bool) {
    let (color, width) = if live {
        (
            crate::ui::kit::button::lerp(color, c(theme().text), 0.4),
            7.0,
        )
    } else {
        (color, 5.0)
    };
    if from.0 == to.0 {
        draw_line(from.0, from.1, to.0, to.1, width, color);
        return;
    }
    let points = graph::curve(from, to, 40);
    for pair in points.windows(2) {
        draw_line(pair[0].0, pair[0].1, pair[1].0, pair[1].1, width, color);
    }
    for (x, y) in points {
        draw_circle(x, y, width * 0.44, color);
    }
}

fn port((x, y): (f32, f32), color: Color) {
    draw_circle(x, y, 9.0, c(theme().surface));
    draw_circle(x, y, 6.0, color);
}

fn blocks_graph(state: &mut ViewState, p: &Props, x: f32, y: f32, out: &mut Vec<Action>) {
    let pal = theme();
    let editor = p.editor;
    let at = |r: Rect| Rect::new(r.x + x, r.y + y, r.w, r.h);
    let slots = editor.slots();
    let dark = editor.message() == Message::Dark;
    let note = p.playing.or_else(|| p.live.shown()).unwrap_or_else(resting);
    let palette = editor.blocks().map_or(&[][..], |b| &b.palette);

    // Keep the picked box in view when it changes; the wheel moves freely.
    let shown = (editor.message(), editor.selected, slots.len());
    if state.shown != Some(shown) {
        state.scroll = graph::scroll_to(slots.len(), editor.selected, state.scroll);
        state.shown = Some(shown);
    }
    let send = at(SEND);
    let wheel = input::input().wheel;
    if pointer_over(send) {
        let step = if wheel.0 != 0.0 { wheel.0 } else { wheel.1 };
        state.scroll -= step * 60.0;
    }
    let g: Graph = graph::graph(slots, state.scroll);
    state.scroll = g.scroll;
    let shift = |(px, py): (f32, f32)| (px + x, py + y);

    let live = p.live.lead().is_some();
    for wire in &g.wires {
        draw_wire(shift(wire.from), shift(wire.to), wire_ink(wire.kind), live);
    }

    // The game's box.
    let game = at(GAME);
    let title = if dark {
        "The game darkens a key"
    } else {
        "The game lights a key"
    };
    node_box(game, title);
    let row_y = game.y + 18.0 + 28.0 + 10.0;
    let style = TextStyle::BodyStrong;
    let mut cx = game.x + 25.0;
    draw_styled("Key", cx, row_y, style, ink(Choice::Key));
    cx += text_width("Key", style) + space::S12;
    text(&key_name(note.key), cx, row_y, style, pal.text);
    if !dark {
        let col = game.x + 378.0;
        draw_styled("Colour", col, row_y, style, ink(Choice::Red));
        let swatch = Rect::new(
            col + text_width("Colour", style) + space::S12,
            row_y,
            52.0,
            28.0,
        );
        fill(swatch, radius::CHIP, rgb(note.colour));
    }

    if g.closest && !dark {
        closest_box(at(CLOSEST), note, palette);
    }

    // The message.
    node_box(send, "Send to the keyboard");
    send_header(state, &g, send, slots.len(), editor.selected);
    let row = at(graph::ROW);
    gfx::push_clip(row.x - 4.0, row.y - 4.0, row.w + 8.0, row.h + 8.0);
    push_pointer_clip(row);
    let many = slots.len() > 5;
    for (i, (slot, r)) in slots.iter().zip(&g.boxes).enumerate() {
        let r = at(*r);
        if r.right() < row.x || r.x > row.right() {
            continue;
        }
        let choice = Choice::of(*slot);
        let selected = i == editor.selected;
        let res = interact(id("slot").with(i), r, true, true);
        let fill_token = if selected {
            pal.accent_soft
        } else {
            pal.surface
        };
        fill(r, radius::CONTROL, c(fill_token));
        if res.visual.hover > 0.0 && !selected {
            fill(
                r,
                radius::CONTROL,
                crate::ui::kit::button::with_alpha(c(pal.surface_hover), res.visual.hover),
            );
        }
        outline(
            r.inset(1.5),
            radius::CONTROL,
            3.0,
            c(if selected { pal.accent } else { pal.border }),
        );
        let top = r.y + (r.h - 24.0 - 4.0 - 30.0) / 2.0;
        let inner = r.inset_xy(6.0, 0.0);
        centred(
            short_label(choice, many),
            inner,
            top,
            TextStyle::Small,
            ink(choice),
        );
        let number = value(*slot, note, palette, dark).to_string();
        centred(&number, inner, top + 28.0, TextStyle::H3, c(pal.text));
        if res.visual.focused {
            paint_focus_ring(r, radius::CONTROL, c(pal.surface_raised));
        }
        if res.clicked {
            out.push(Action::Select(i));
        }
    }
    pop_pointer_clip();
    gfx::pop_clip();

    // Ports last, over the boxes' edges.
    if !dark {
        port(shift(graph::COLOUR_PORT), wire_ink(WireKind::Colour));
    }
    port(shift(graph::KEY_PORT), wire_ink(WireKind::Key));
    if g.closest && !dark {
        port(
            shift((graph::COLOUR_PORT.0, CLOSEST.y)),
            wire_ink(WireKind::Colour),
        );
        port(
            shift((graph::COLOUR_PORT.0, CLOSEST.bottom())),
            wire_ink(WireKind::Number),
        );
    }
    for wire in &g.wires {
        if wire.to.1 == SEND.y {
            port(shift(wire.to), wire_ink(wire.kind));
        }
    }
    if let Some(along) = p.pulse {
        for wire in &g.wires {
            let points = graph::curve(wire.from, wire.to, 100);
            let at = (along.clamp(0.0, 1.0) * (points.len() - 1) as f32).round() as usize;
            let (px, py) = shift(points[at]);
            draw_circle(px, py, 10.0, c(pal.text));
            draw_circle(px, py, 5.0, wire_ink(wire.kind));
        }
    }
}

/// The hint at the right of "Send to the keyboard", or the arrows when the boxes overflow.
fn send_header(state: &mut ViewState, g: &Graph, send: Rect, n: usize, selected: usize) {
    let pal = theme();
    let right = send.right() - 25.0;
    let y = send.y + 18.0;
    if g.max_scroll <= 0.0 {
        let hint = "Tap a box to change it";
        let style = TextStyle::Small;
        text(
            hint,
            right - text_width(hint, style),
            y + 2.0,
            style,
            pal.text_muted,
        );
        return;
    }
    let size = 44.0;
    let next = Rect::new(right - size, y - 8.0, size, size);
    let prev = Rect::new(next.x - size - space::S8, next.y, size, size);
    let step = graph::box_width(n) * 3.0;
    let can = |r: Rect, name: &str, icon: Icon, on: bool| {
        icon_button(id(name), r, icon, name, ButtonKind::Secondary, on).clicked
    };
    if can(prev, "Earlier boxes", Icon::Back, g.scroll > 0.0) {
        state.scroll -= step;
    }
    if can(
        next,
        "Later boxes",
        Icon::ChevronRight,
        g.scroll < g.max_scroll,
    ) {
        state.scroll += step;
    }
    let label = format!("Box {} of {n}", selected + 1);
    let style = TextStyle::Small;
    text(
        &label,
        prev.x - space::S12 - text_width(&label, style),
        y + 2.0,
        style,
        pal.text_muted,
    );
}

/// The palette: four large swatches, or up to two rows of small ones.
fn closest_box(r: Rect, note: Note, palette: &[PaletteColour]) {
    let pal = theme();
    node_box(r, "Closest colour");
    let chosen = closest(note.colour, palette);
    let inner = Rect::new(r.x + 24.0, r.y + 58.0, r.w - 48.0, r.h - 70.0);
    let few = palette.len() <= 4;
    let (cols, gap, sh) = if few { (4, 10.0, 52.0) } else { (8, 6.0, 28.0) };
    let sw = (inner.w - gap * (cols as f32 - 1.0)) / cols as f32;
    let room = 2 * cols;
    // The chosen colour is always among those drawn.
    let start = match chosen {
        Some(i) if i >= room => i + 1 - room,
        _ => 0,
    };
    for (k, entry) in palette.iter().enumerate().skip(start).take(room) {
        let at = k - start;
        let cell = Rect::new(
            inner.x + (at % cols) as f32 * (sw + gap),
            inner.y + (at / cols) as f32 * (sh + 24.0),
            sw,
            sh,
        );
        let selected = chosen == Some(k);
        fill(cell, 10.0, rgb(entry.colour));
        if theme_kind() != ThemeKind::Dark {
            outline(cell, 10.0, 1.0, c(pal.border));
        }
        if selected {
            outline(cell.inset(-4.0), 13.0, 3.0, ink(Choice::ColourNumber));
        }
        let style = if few {
            TextStyle::BodyStrong
        } else {
            TextStyle::Caption
        };
        centred(
            &entry.number.to_string(),
            Rect::new(cell.x - 4.0, 0.0, cell.w + 8.0, 0.0),
            cell.bottom() + if few { 6.0 } else { 3.0 },
            style,
            c(if selected { pal.text } else { pal.text_muted }),
        );
    }
    if palette.is_empty() {
        text(
            "No colours yet",
            inner.x,
            inner.y + 12.0,
            TextStyle::Small,
            pal.text_muted,
        );
    }
}

const CHIP_GAP: f32 = 10.0;

/// The chips' rects, flowing over lines `w` wide, from `(x, y)`.
fn chip_rects(choices: &[Choice], x: f32, y: f32, w: f32) -> Vec<Rect> {
    let (mut cx, mut cy) = (x, y);
    choices
        .iter()
        .map(|choice| {
            let cw = text_width(choice.label(), TextStyle::Small) + 36.0;
            if cx > x && cx + cw > x + w {
                cx = x;
                cy += 48.0 + CHIP_GAP;
            }
            let r = Rect::new(cx, cy, cw, 48.0);
            cx += cw + CHIP_GAP;
            r
        })
        .collect()
}

fn box_panel(
    state: &mut ViewState,
    p: &Props,
    x: f32,
    y: f32,
    w: f32,
    out: &mut Vec<Action>,
) -> f32 {
    let pal = theme();
    let editor = p.editor;
    let editable = !editor.read_only;
    let choices: Vec<Choice> = editor.choices().collect();
    let inner = w - 40.0;
    let chips = chip_rects(&choices, x + 20.0, y + 18.0 + 28.0 + 14.0, inner);
    let chips_bottom = chips.last().map_or(y, |r| r.bottom());
    let mut row = Rect::new(x + 20.0, chips_bottom + 14.0, inner, 48.0);
    let number = matches!(editor.selected_slot(), Some(Slot::Fixed(_)));
    let medium = |label: &'static str, enabled: bool| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        enabled,
        ..Default::default()
    };
    let remove = medium("Remove", editor.can_remove());
    let add = medium("Add a box", editor.can_add());
    let (remove_w, add_w) = (button_width(&remove), button_width(&add));
    let number_top = row.y;
    // Too narrow for the number and the buttons: they go on their own line.
    if number && NUMBER_W + space::S16 + add_w + space::S12 + remove_w > inner {
        row.y += row.h + space::S12;
    }
    let panel = Rect::new(x, y, w, row.bottom() + 18.0 - y);
    card(panel, PANEL_R);
    text(
        "What goes in this box",
        x + 20.0,
        y + 18.0,
        TextStyle::BodyStrong,
        pal.text,
    );
    let current = editor.selected_slot().map(Choice::of);
    for (choice, r) in choices.iter().zip(chips) {
        let on = current == Some(*choice);
        let res = interact(id("choice").with(choice.label()), r, editable, true);
        if on || res.visual.hover > 0.0 {
            let alpha = if on { 1.0 } else { res.visual.hover };
            fill(
                r,
                radius::CONTROL,
                crate::ui::kit::button::with_alpha(c(pal.surface_hover), alpha),
            );
        }
        outline(
            r.inset(1.0),
            radius::CONTROL,
            2.0,
            if on { ink(*choice) } else { c(pal.border) },
        );
        centred(
            choice.label(),
            r,
            r.y + (r.h - line_h(TextStyle::Small)) / 2.0,
            TextStyle::Small,
            ink(*choice),
        );
        if res.visual.focused {
            paint_focus_ring(r, radius::CONTROL, c(pal.surface));
        }
        if res.clicked && !on {
            out.push(Action::Choose(*choice));
        }
    }

    if let Some(Slot::Fixed(n)) = editor.selected_slot() {
        number_row(
            state,
            n,
            editable,
            Rect::new(row.x, number_top, row.w, row.h),
            out,
        );
    } else {
        state.number = None;
        state.hold = None;
    }
    let remove_r = Rect::new(row.right() - remove_w, row.y, remove_w, row.h);
    let add_r = Rect::new(remove_r.x - space::S12 - add_w, row.y, add_w, row.h);
    if button(id("add"), add_r, &add).clicked {
        out.push(Action::AddBox);
    }
    if button(id("remove"), remove_r, &remove).clicked {
        out.push(Action::RemoveBox);
    }
    panel.bottom()
}

const NUMBER_W: f32 = 48.0 + 12.0 + 84.0 + 12.0 + 48.0;

/// Minus, the number (which can be typed) and plus. Holding minus or plus repeats.
fn number_row(state: &mut ViewState, n: u8, editable: bool, row: Rect, out: &mut Vec<Action>) {
    let frame = input::input();
    let minus = Rect::new(row.x, row.y, 48.0, 48.0);
    let field = Rect::new(minus.right() + space::S12, row.y, 84.0, 48.0);
    let plus = Rect::new(field.right() + space::S12, row.y, 48.0, 48.0);
    if !frame.primary_down {
        state.hold = None;
    }
    for (name, r, icon, by) in [
        ("Lower", minus, Icon::Minus, -1),
        ("Higher", plus, Icon::Plus, 1),
    ] {
        let res = icon_button(id(name), r, icon, name, ButtonKind::Secondary, editable);
        if !editable {
            continue;
        }
        if frame.primary_pressed && pointer_over(r) {
            out.push(Action::StepNumber(by));
            state.hold = Some((by, frame.now + 0.4));
        } else if let Some((held, next)) = state.hold
            && held == by
            && pointer_over(r)
            && frame.now >= next
        {
            out.push(Action::StepNumber(by));
            state.hold = Some((by, frame.now + 0.08));
        } else if res.clicked && !frame.primary_released {
            // Enter or Space.
            out.push(Action::StepNumber(by));
        }
    }

    let field_id = id("number");
    let typed_in = state
        .number
        .get_or_insert_with(|| TextInput::new(3, "0").allowing(|c| c.is_ascii_digit()));
    if focus::is_focused(field_id) {
        if state.number_fresh && (!frame.typed.is_empty() || frame.backspaces > 0) {
            typed_in.text.clear();
            state.number_fresh = false;
        }
    } else {
        typed_in.text = n.to_string();
        state.number_fresh = true;
    }
    let before = typed_in.text.clone();
    text_field(field_id, field, typed_in, None, editable);
    if typed_in.text != before
        && let Ok(v) = typed_in.text.parse::<u32>()
    {
        let v = v.min(255);
        typed_in.text = v.to_string();
        out.push(Action::SetNumber(v as u8));
    }
}

fn dark_panel(
    state: &mut ViewState,
    p: &Props,
    x: f32,
    y: f32,
    w: f32,
    out: &mut Vec<Action>,
) -> f32 {
    let pal = theme();
    let editor = p.editor;
    let medium = |label: &'static str| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        ..Default::default()
    };
    let editing = editor.message() == Message::Dark;
    let change = ButtonProps {
        enabled: !editor.read_only,
        ..medium("Change")
    };
    let other = editor
        .dark_is_own()
        .then(|| medium(if editing { "Lit keys" } else { "Dark boxes" }));
    let change_w = button_width(&change);
    let other_w = other.map_or(0.0, |b| button_width(&b) + space::S12);
    const TITLE: &str = "When the key goes dark";
    let beside = w - 40.0 - change_w - other_w - space::S16;
    // Buttons that leave no room for the title go under the text.
    let below = beside < text_width(TITLE, TextStyle::BodyStrong);
    let text_w = if below { w - 40.0 } else { beside };
    let detail = editor.dark_text();
    let lines = gfx::wrap_lines(&detail, TextStyle::Small, text_w, Some(2));
    let small = line_h(TextStyle::Small);
    let words = 28.0 + lines.len().max(1) as f32 * small;
    let h = if below {
        14.0 + words + space::S12 + 48.0 + 14.0
    } else {
        (14.0 + words + 14.0).max(80.0)
    };
    let r = Rect::new(x, y, w, h);
    card(r, PANEL_R);
    draw_styled_ellipsized(
        TITLE,
        x + 20.0,
        y + 14.0,
        text_w,
        TextStyle::BodyStrong,
        c(pal.text),
    );
    for (i, line) in lines.iter().enumerate() {
        text(
            line,
            x + 20.0,
            y + 14.0 + 28.0 + i as f32 * small,
            TextStyle::Small,
            pal.text_muted,
        );
    }
    let buttons_y = if below {
        r.bottom() - 14.0 - 48.0
    } else {
        r.y + (r.h - 48.0) / 2.0
    };
    let change_r = Rect::new(r.right() - 20.0 - change_w, buttons_y, change_w, 48.0);
    let owner = id("dark-change");
    if button(owner, change_r, &change).clicked {
        let own = editor.dark_is_own();
        state.overlays.open_owned_menu(
            owner,
            MenuSpec {
                anchor: change_r,
                items: vec![
                    MenuItem::new("The same boxes, with no colour").checked(!own),
                    MenuItem::new("Its own message").checked(own),
                ],
            },
            usize::from(own),
        );
    }
    if let Some(other) = other {
        let width = button_width(&other);
        let br = Rect::new(change_r.x - space::S12 - width, change_r.y, width, 48.0);
        if button(id("dark-boxes"), br, &other).clicked {
            out.push(Action::EditMessage(if editing {
                Message::Light
            } else {
                Message::Dark
            }));
        }
    }
    r.bottom()
}

const WORDS: [(&str, &str); 4] = [
    ("send([\u{2026}])", "Send a message to the keyboard"),
    ("nearest(colour, list)", "The closest colour in a list"),
    ("colour.red .green .blue", "From 0 to 255"),
    ("fn start() \u{b7} fn stop()", "Before and after a song"),
];

fn words_panel(x: f32, y: f32, w: f32) -> f32 {
    let pal = theme();
    let word_w = WORDS
        .iter()
        .map(|(word, _)| code_line_xs(word, 18.0).last().copied().unwrap_or(0.0))
        .fold(0.0, f32::max)
        + space::S16;
    let desc_w = w - 40.0 - word_w;
    let row = 28.0;
    let h = 18.0 + 28.0 + WORDS.len() as f32 * (row + 12.0) + 18.0;
    card(Rect::new(x, y, w, h), PANEL_R);
    text(
        "Words you can use",
        x + 20.0,
        y + 18.0,
        TextStyle::BodyStrong,
        pal.text,
    );
    for (i, (word, what)) in WORDS.iter().enumerate() {
        let ry = y + 18.0 + 28.0 + 12.0 + i as f32 * (row + 12.0);
        draw_code_line(&[(word, c(pal.info))], x + 20.0, ry, row, 18.0);
        draw_styled_ellipsized(
            what,
            x + 20.0 + word_w,
            ry + 2.0,
            desc_w,
            TextStyle::Small,
            c(pal.text_muted),
        );
    }
    y + h
}

fn right_column(state: &mut ViewState, p: &Props, col: Rect, out: &mut Vec<Action>) {
    let mut y = col.y;
    match p.editor.mode() {
        Mode::Blocks => {
            y = box_panel(state, p, col.x, y, col.w, out) + GAP;
            y = dark_panel(state, p, col.x, y, col.w, out) + GAP;
        }
        Mode::Code => y = words_panel(col.x, y, col.w) + GAP,
    }
    test_card(state, p, Rect::new(col.x, y, col.w, col.bottom() - y), out);
}

fn test_card(state: &mut ViewState, p: &Props, r: Rect, out: &mut Vec<Action>) {
    let pal = theme();
    card(r, radius::CARD);
    let x = r.x + CARD_PAD;
    let y = r.y + CARD_PAD;
    let w = r.w - 2.0 * CARD_PAD;
    text("Test", x, y + 8.0, TextStyle::H2, pal.text);
    let play = ButtonProps {
        label: if p.playing.is_some() {
            "Stop"
        } else {
            "Play a test"
        },
        ..Default::default()
    };
    let play_w = button_width(&play);
    let play_r = Rect::new(x + w - play_w, y, play_w, 48.0);
    if button(id("play"), play_r, &play).clicked {
        out.push(Action::TogglePlay);
    }
    let find = ButtonProps {
        label: "Find the colours",
        kind: ButtonKind::Secondary,
        enabled: !p.editor.read_only && !p.editor.code_edited(),
        ..Default::default()
    };
    let find_w = button_width(&find);
    let find_r = Rect::new(play_r.x - space::S12 - find_w, y, find_w, 48.0);
    if button(id("find"), find_r, &find).clicked {
        out.push(Action::FindColours);
    }
    let hint_y = y + 48.0 + space::S12;
    let lines = gfx::wrap_lines(p.hint, TextStyle::Small, w, Some(2));
    let small = line_h(TextStyle::Small);
    for (i, line) in lines.iter().enumerate() {
        let ly = hint_y + i as f32 * small;
        text(line, x, ly, TextStyle::Small, pal.text_muted);
    }
    let kb_y = hint_y + lines.len() as f32 * small + space::S12;
    let kb_h = (r.bottom() - CARD_PAD - kb_y).min(260.0);
    if kb_h > 60.0 {
        keyboard(state, Rect::new(x, kb_y, w, kb_h), p, out);
    }
}

/// Room under the keys for the names of the Cs.
const NAMES_H: f32 = 28.0;

/// The two octaves from `base`: where each key is, the white ones first.
fn key_rects(r: Rect, base: u8) -> Vec<(u8, Rect)> {
    let kw = (r.w - 20.0) / 14.0;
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

/// Two octaves, the pressed keys or the test's key lit; a click plays one. Dark in every theme
/// but high contrast, as a keyboard is.
fn keyboard(state: &mut ViewState, r: Rect, p: &Props, out: &mut Vec<Action>) {
    let test = p
        .playing
        .filter(|_| p.editor.mode() == Mode::Code || p.editor.slots().contains(&Slot::Key));
    let held = p.live.lit();
    let keys = key_rects(r, p.live.window());
    state.keyboard_rect = r;
    if input::input().primary_pressed
        && let Some(&(key, _)) = keys.iter().rev().find(|(_, k)| pointer_over(*k))
    {
        state.screen_down = true;
        out.push(Action::PressScreen(key));
    }
    with_theme(stage_theme(theme_kind()), || {
        let pal = theme();
        let white = crate::ui::kit::button::lerp(c(pal.border), c(pal.text_muted), 0.15);
        fill(r, radius::CONTROL, c(pal.bg));
        for &(key, key_rect) in &keys {
            let black = matches!(key % 12, 1 | 3 | 6 | 8 | 10);
            let lit =
                held[usize::from(key)].or_else(|| test.filter(|n| n.key == key).map(|n| n.colour));
            let colour = match lit {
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

/// "Find the colours", over the whole editor.
pub fn draw_colours(
    state: &mut ViewState,
    colours: &FindColours,
    keyboard_connected: bool,
) -> Vec<Action> {
    let mut out = Vec::new();
    let (w, _) = gfx::virtual_size();
    state.overlays.handle_escape();
    let pal = theme();
    gfx::draw_rectangle(0.0, 0.0, w, gfx::VIRTUAL_H, c(pal.bg));
    let cw = 736.0;
    let x = (w - cw) / 2.0;
    let back = Rect::new(x, PAD_Y, HEADER_H, HEADER_H);
    if icon_button(
        id("colours-back"),
        back,
        Icon::Back,
        "Back",
        ButtonKind::Secondary,
        true,
    )
    .clicked
    {
        out.push(Action::CloseColours);
    }
    text(
        "Find the colours",
        back.right() + space::S16,
        PAD_Y + 6.0,
        TextStyle::H1,
        pal.text,
    );

    let top = PAD_Y + HEADER_H + GAP;
    let ask = Rect::new(x, top, cw, 520.0);
    card(ask, radius::CARD);
    let ix = x + CARD_PAD;
    let iw = cw - 2.0 * CARD_PAD;
    let tile = Rect::new(ix, top + CARD_PAD, 88.0, 88.0);
    fill(tile, radius::CARD, c(pal.accent_soft));
    let number = colours.number().to_string();
    centred(
        &number,
        tile,
        tile.y + (tile.h - line_h(TextStyle::H1)) / 2.0,
        TextStyle::H1,
        c(pal.accent_text),
    );
    let tx = tile.right() + 20.0;
    text(
        "Which colour do you see?",
        tx,
        tile.y + 14.0,
        TextStyle::H2,
        pal.text,
    );
    let subtitle = if colours.finished() {
        "Every number has been tried.".to_string()
    } else if keyboard_connected {
        format!("Your keyboard is now showing number {number}.")
    } else {
        "No keyboard is connected. Fill it in from the manual.".to_string()
    };
    text(
        &subtitle,
        tx,
        tile.y + 50.0,
        TextStyle::Small,
        pal.text_muted,
    );

    let grid_y = tile.bottom() + 22.0;
    let cell_w = (iw - 24.0) / 3.0;
    for (i, (name, colour)) in COLOURS.iter().enumerate() {
        let r = Rect::new(
            ix + (i % 3) as f32 * (cell_w + 12.0),
            grid_y + (i / 3) as f32 * 96.0,
            cell_w,
            84.0,
        );
        let res = interact(id("colour").with(*name), r, !colours.finished(), true);
        fill(
            r,
            PANEL_R,
            crate::ui::kit::button::lerp(
                c(pal.surface_raised),
                c(pal.surface_hover),
                res.visual.hover,
            ),
        );
        outline(r, PANEL_R, 1.0, c(pal.border));
        let swatch = Rect::new(r.x + 18.0, r.y + 22.0, 40.0, 40.0);
        fill(swatch, 10.0, rgb(*colour));
        if theme_kind() != ThemeKind::Dark {
            outline(swatch, 10.0, 1.0, c(pal.border));
        }
        text(
            name,
            swatch.right() + 14.0,
            r.y + 28.0,
            TextStyle::BodyStrong,
            pal.text,
        );
        if res.visual.focused {
            paint_focus_ring(r, PANEL_R, c(pal.surface));
        }
        if res.clicked {
            out.push(Action::Answer(Some(*colour)));
        }
    }
    let by = grid_y + 3.0 * 96.0 - 12.0 + 22.0;
    let secondary = |label: &'static str, enabled: bool| ButtonProps {
        label,
        kind: ButtonKind::Secondary,
        size: ButtonSize::Large,
        enabled,
        ..Default::default()
    };
    let none = secondary("No light", !colours.finished());
    let none_r = Rect::new(ix, by, button_width(&none), 56.0);
    if button(id("no-light"), none_r, &none).clicked {
        out.push(Action::Answer(None));
    }
    let undo = secondary("Go back", colours.can_go_back());
    let undo_r = Rect::new(none_r.right() + space::S12, by, button_width(&undo), 56.0);
    if button(id("go-back"), undo_r, &undo).clicked {
        out.push(Action::AnswerBack);
    }

    let found = colours.found();
    let so_far = Rect::new(x, ask.bottom() + GAP, cw, 232.0);
    card(so_far, radius::CARD);
    text(
        "Found so far",
        ix,
        so_far.y + CARD_PAD,
        TextStyle::H2,
        pal.text,
    );
    let chip_w = 104.0;
    let fits = ((iw + 12.0) / (chip_w + 12.0)) as usize;
    let chips_y = so_far.y + CARD_PAD + 32.0 + 16.0;
    for (i, entry) in found[found.len().saturating_sub(fits)..].iter().enumerate() {
        let r = Rect::new(ix + i as f32 * (chip_w + 12.0), chips_y, chip_w, 56.0);
        fill(r, radius::CONTROL, c(pal.surface_raised));
        let swatch = Rect::new(r.x + 10.0, r.y + 10.0, 36.0, 36.0);
        fill(swatch, 9.0, rgb(entry.colour));
        if theme_kind() != ThemeKind::Dark {
            outline(swatch, 9.0, 1.0, c(pal.border));
        }
        text(
            &entry.number.to_string(),
            swatch.right() + 10.0,
            r.y + 14.0,
            TextStyle::BodyStrong,
            pal.text,
        );
    }
    if found.is_empty() {
        text(
            "Nothing yet",
            ix,
            chips_y + 14.0,
            TextStyle::Body,
            pal.text_muted,
        );
    }
    let use_props = ButtonProps {
        label: "Use these colours",
        size: ButtonSize::Large,
        enabled: !found.is_empty(),
        ..Default::default()
    };
    let use_r = Rect::new(ix, chips_y + 56.0 + 16.0, button_width(&use_props), 56.0);
    if button(id("use-colours"), use_r, &use_props).clicked {
        out.push(Action::UseColours);
    }
    confirm(state, &mut out);
    focus_lost(&mut out);
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.push(Action::CloseColours);
    }
    out
}

#[cfg(test)]
impl ViewState {
    pub fn type_name(&mut self, name: &str) {
        self.title = Some(TextInput::new(60, "Name").with_text(name));
    }

    pub fn asking(&self) -> Option<Ask> {
        self.asking
    }
}

#[cfg(test)]
#[path = "tests.rs"]
pub(crate) mod tests;
