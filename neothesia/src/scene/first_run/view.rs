//! First-run's painting and widgets. Pure of `Context`: it reads a [`ViewModel`] and returns
//! the action the player chose, so tests can drive it without the app.

use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, size, space};

use super::key_test;
use super::steps::{DeviceRow, DeviceStatus, Step};
use crate::gfx::{
    KeyCode, draw_circle, draw_circle_lines, draw_line, draw_rectangle, draw_rounded_rectangle,
    draw_rounded_rectangle_lines, draw_styled, draw_wrapped, pop_clip, push_clip, text_width,
};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha,
};
use crate::ui::kit::display::{ChipTone, Leading, ListRowProps, chip, chip_width, list_row};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::interact::{interact, paint_focus_ring};
use crate::ui::kit::overlay::{Overlays, select};
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const HEADER_H: f32 = 96.0;
const FOOTER_H: f32 = 112.0;
const MAIN_PAD_X: f32 = 120.0;
const DOT: f32 = 28.0;
const STEP_LINE_W: f32 = 32.0;
const ROW_H: f32 = 80.0;
const ROW_GAP: f32 = 10.0;
/// More rows than this and the list would run into the microphone card.
const MAX_DEVICE_ROWS: usize = 4;
/// Folder rows on the Songs step, and their height (a row with a path under the title).
const MAX_FOLDER_ROWS: usize = 3;
const ROW_H_FOLDER: f32 = 64.0;
const LOGO_MARK: f32 = 32.0;

/// What the screen shows this frame.
pub struct ViewModel<'a> {
    pub step: Step,
    pub devices: &'a [DeviceRow],
    pub mic_on: bool,
    pub keyboard_on: bool,
    /// Notes held right now.
    pub lit: &'a [u8],
    /// The last note played and its velocity.
    pub last: Option<(u8, u8)>,
    /// Song folders as (title, full path).
    pub folders: &'a [(String, String)],
    /// Sound outputs to choose from, and the index of the current one.
    pub outputs: &'a [String],
    pub output_selected: usize,
}

/// What the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Next,
    Back,
    /// "Skip setup" in the top bar.
    SkipAll,
    /// "Go to Home" on the last step.
    Finish,
    SelectDevice(usize),
    ToggleMic,
    /// "Use computer keyboard": play with the letter keys.
    ToggleComputerKeyboard,
    /// "Add folder" on the Songs step: open the folder picker.
    AddFolder,
    SelectOutput(usize),
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("first_run").with(name)
}

fn props(label: &str, kind: ButtonKind, size: ButtonSize, icon: Option<Icon>) -> ButtonProps<'_> {
    ButtonProps {
        label,
        kind,
        size,
        icon,
        ..ButtonProps::default()
    }
}

/// Draw the whole screen inside `canvas` and return the player's choice, if any.
pub fn draw(vm: &ViewModel, canvas: Rect, overlays: &mut Overlays) -> Option<Action> {
    // An open menu takes Escape first; the step goes back only when none was open.
    let overlay_took_escape = overlays.handle_escape();
    let (head, rest) = canvas.split_top(HEADER_H);
    let (foot, main) = rest.split_bottom(FOOTER_H);
    let mut action = header(vm.step, head);
    action = match vm.step {
        Step::Welcome => welcome(main),
        Step::Keyboard => keyboard(vm, main),
        Step::Songs => songs(vm, main),
        Step::SoundCheck => sound_check(vm, main, overlays),
        Step::Done => done(main),
    }
    .or(action);
    action = footer(vm.step, foot).or(action);

    // Escape goes to the previous step; on Welcome it does nothing.
    if vm.step != Step::Welcome && !overlay_took_escape && focus::consume_unclaimed(KeyCode::Escape)
    {
        action = Some(Action::Back);
    }
    overlays.draw();
    action
}

// ---------------------------------------------------------------- header

fn header(step: Step, row: Rect) -> Option<Action> {
    let p = theme();
    // Logo: the three bars of the mark, then the name.
    let x = row.x + space::PAGE_X;
    let y = row.y + (row.h - LOGO_MARK) / 2.0;
    let k = LOGO_MARK / 26.0;
    let bar = |bx: f32, by: f32, bw: f32, bh: f32, col| {
        draw_rounded_rectangle(x + bx * k, y + by * k, bw * k, bh * k, 1.5 * k, col);
    };
    bar(2.0, 6.0, 5.0, 18.0, c(p.accent));
    bar(10.5, 2.0, 5.0, 22.0, c(p.text));
    bar(19.0, 10.0, 5.0, 14.0, with_alpha(c(p.text), 0.55));
    let lh = TextStyle::H2.spec().line_height;
    draw_styled(
        "Sonicthesia",
        x + LOGO_MARK + 14.0,
        row.y + (row.h - lh) / 2.0,
        TextStyle::H2,
        c(p.text),
    );

    step_indicator(step, row);

    let label = "Skip setup";
    let skip = props(label, ButtonKind::Ghost, ButtonSize::Medium, None);
    let w = button_width(&skip);
    let rect = Rect::new(
        row.right() - space::PAGE_X - w,
        row.y + (row.h - size::CONTROL) / 2.0,
        w,
        size::CONTROL,
    );
    button(id("skip_all"), rect, &skip)
        .clicked
        .then_some(Action::SkipAll)
}

/// Five numbered dots with their names, joined by lines; done steps get a check.
fn step_indicator(current: Step, row: Rect) {
    let p = theme();
    let labels: Vec<f32> = Step::ALL
        .iter()
        .map(|s| {
            // Measured in the style it is drawn in: the current step's label is bolder.
            let style = if *s == current {
                TextStyle::BodyStrong
            } else {
                TextStyle::Small
            };
            text_width(s.label(), style)
        })
        .collect();
    let item_w = |i: usize| DOT + 10.0 + labels[i];
    let gap = 14.0;
    let total: f32 = (0..Step::ALL.len()).map(item_w).sum::<f32>()
        + (Step::ALL.len() - 1) as f32 * (2.0 * gap + STEP_LINE_W);
    let mut x = row.x + (row.w - total) / 2.0;
    let cy = row.y + row.h / 2.0;
    for (i, step) in Step::ALL.iter().enumerate() {
        let (cx, is_current, done) = (
            x + DOT / 2.0,
            *step == current,
            step.index() < current.index(),
        );
        if done {
            draw_circle(cx, cy, DOT / 2.0, c(p.accent));
            draw_icon(Icon::Check, cx, cy, 18.0, c(p.on_accent));
        } else {
            let ring = if is_current { c(p.accent) } else { c(p.border) };
            draw_circle_lines(cx, cy, DOT / 2.0 - 1.0, 2.0, ring);
            let n = (i + 1).to_string();
            let nw = text_width(&n, TextStyle::Caption);
            let ink = if is_current {
                c(p.accent_text)
            } else {
                c(p.text_muted)
            };
            draw_styled(&n, cx - nw / 2.0, cy - 10.0, TextStyle::Caption, ink);
        }
        let (style, ink) = if is_current {
            (TextStyle::BodyStrong, c(p.text))
        } else {
            (TextStyle::Small, c(p.text_muted))
        };
        let lh = style.spec().line_height;
        draw_styled(step.label(), x + DOT + 10.0, cy - lh / 2.0, style, ink);
        x += item_w(i);
        if i + 1 < Step::ALL.len() {
            let line = if done { c(p.accent) } else { c(p.border) };
            draw_line(x + gap, cy, x + gap + STEP_LINE_W, cy, 2.0, line);
            x += 2.0 * gap + STEP_LINE_W;
        }
    }
}

// ---------------------------------------------------------------- footer

fn footer(step: Step, row: Rect) -> Option<Action> {
    let p = theme();
    draw_rectangle(row.x, row.y, row.w, 1.0, c(p.border));
    let mut action = None;
    let mid = row.y + row.h / 2.0;
    let left = row.x + MAIN_PAD_X;
    let mut right = row.right() - MAIN_PAD_X;

    if step != Step::Welcome {
        let back = props(
            "Back",
            ButtonKind::Secondary,
            ButtonSize::Medium,
            Some(Icon::Back),
        );
        let w = button_width(&back);
        let rect = Rect::new(left, mid - size::CONTROL / 2.0, w, size::CONTROL);
        if button(id("back"), rect, &back).clicked {
            action = Some(Action::Back);
        }
    }

    let (label, icon, act) = if step == Step::Done {
        ("Go to Home", None, Action::Finish)
    } else {
        ("Continue", Some(Icon::ChevronRight), Action::Next)
    };
    let primary = props(label, ButtonKind::Primary, ButtonSize::Large, icon);
    let w = button_width(&primary).max(176.0);
    right -= w;
    let rect = Rect::new(
        right,
        mid - size::CONTROL_PRIMARY / 2.0,
        w,
        size::CONTROL_PRIMARY,
    );
    if button(id("next"), rect, &primary).clicked {
        action = Some(act);
    }

    if !matches!(step, Step::Welcome | Step::Done) {
        let skip = props(
            "Skip this step",
            ButtonKind::Ghost,
            ButtonSize::Medium,
            None,
        );
        let w = button_width(&skip);
        right -= space::S16 + w;
        let rect = Rect::new(right, mid - size::CONTROL / 2.0, w, size::CONTROL);
        if button(id("skip_step"), rect, &skip).clicked {
            action = Some(Action::Next);
        }
    }
    action
}

// ---------------------------------------------------------------- steps

fn overline(text: &str, x: f32, y: f32) {
    draw_styled(text, x, y, TextStyle::Overline, c(theme().accent_text));
}

/// Welcome: the title and a line of copy on the left, falling-note art on the right.
fn welcome(main: Rect) -> Option<Action> {
    let p = theme();
    let area = Rect::new(
        main.x + MAIN_PAD_X,
        main.y + 40.0,
        main.w - 2.0 * MAIN_PAD_X,
        main.h - 80.0,
    );
    let cols = area.columns(&[1.0, 1.0], 64.0);
    let text = cols[0];
    let lines = crate::gfx::wrap_lines("Let's get you playing", TextStyle::Display, text.w, Some(3))
        .len() as f32;
    let block_h = 20.0 + 20.0 + lines * 74.0 + 20.0 + 3.0 * 28.0;
    let mut y = text.y + ((text.h - block_h) / 2.0).max(0.0);
    overline("Welcome", text.x, y);
    y += 20.0 + 20.0;
    y += draw_wrapped(
        "Let's get you playing",
        text.x,
        y,
        text.w,
        TextStyle::Display,
        c(p.text),
        Some(3),
    ) + 20.0;
    draw_wrapped(
        "A few quick steps: connect your keyboard, add your songs and check the sound. It takes about two minutes.",
        text.x,
        y,
        text.w.min(640.0),
        TextStyle::Body,
        c(p.text_muted),
        Some(3),
    );
    paint_art(cols[1]);
    None
}

/// Decorative falling notes over a row of keys, the same every time.
fn paint_art(rect: Rect) {
    let p = theme();
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::HERO, c(p.surface));
    let pad = 40.0;
    let n = 14usize;
    let keys_h = 96.0;
    let lanes = Rect::new(
        rect.x + pad,
        rect.y + pad,
        rect.w - 2.0 * pad,
        rect.h - 2.0 * pad - keys_h,
    );
    let gap = 8.0;
    let lane_w = (lanes.w - gap * (n as f32 - 1.0)) / n as f32;
    push_clip(lanes.x, lanes.y, lanes.w, lanes.h);
    for i in 0..n {
        let h = 60.0 + ((i * 53) % 110) as f32;
        let top = 10.0 + ((i * 89) % 180) as f32;
        let lit = (i * 5 + 2) % 14 < 4;
        let col = c(NOTE_PALETTE[i % 4]);
        let x = lanes.x + i as f32 * (lane_w + gap);
        draw_rounded_rectangle(
            x,
            lanes.y + top,
            lane_w,
            h,
            7.0,
            with_alpha(col, if lit { 1.0 } else { 0.5 }),
        );
    }
    pop_clip();
    let key_w = (lanes.w - 3.0 * (n as f32 - 1.0)) / n as f32;
    for i in 0..n {
        let lit = (i * 5 + 2) % 14 < 4;
        let col = if lit {
            c(NOTE_PALETTE[i % 4])
        } else {
            c(p.text)
        };
        let x = lanes.x + i as f32 * (key_w + 3.0);
        crate::gfx::draw_rounded_rectangle_corners(
            x,
            rect.bottom() - pad - keys_h,
            key_w,
            keys_h,
            [0.0, 0.0, 7.0, 7.0],
            col,
        );
    }
}

/// The left column and the right panel both Songs and Sound check use.
fn two_columns(main: Rect) -> (Rect, Rect) {
    let area = Rect::new(
        main.x + MAIN_PAD_X,
        main.y + 40.0,
        main.w - 2.0 * MAIN_PAD_X,
        main.h - 40.0 - 40.0,
    );
    let left_w = (area.w * 0.5).clamp(560.0, 820.0).min(area.w);
    let (left, rest) = area.split_left(left_w);
    let panel = Rect::new(rest.x + 64.0, rest.y, (rest.w - 64.0).max(0.0), rest.h);
    (left, panel)
}

/// Overline, title and a line of copy; returns the y below them.
fn step_intro(left: Rect, overline_text: &str, title: &str, body: &str) -> f32 {
    let p = theme();
    let mut y = left.y;
    overline(overline_text, left.x, y);
    y += 20.0 + 20.0;
    y += draw_wrapped(
        title,
        left.x,
        y,
        left.w,
        TextStyle::Display,
        c(p.text),
        Some(2),
    ) + 20.0;
    y + draw_wrapped(
        body,
        left.x,
        y,
        left.w.min(680.0),
        TextStyle::Body,
        c(p.text_muted),
        Some(3),
    ) + 24.0
}

/// Songs: the folders already added, "Add folder", and a note on what happens next.
fn songs(vm: &ViewModel, main: Rect) -> Option<Action> {
    let p = theme();
    let (left, panel) = two_columns(main);
    let mut action = None;
    let mut y = step_intro(
        left,
        "Step 3 of 5",
        "Add your songs",
        "Choose a folder that holds your MIDI files. They show up in your Library. You can skip this and add songs later.",
    );
    for (i, (title, path)) in vm.folders.iter().take(MAX_FOLDER_ROWS).enumerate() {
        let rect = Rect::new(left.x, y, left.w, ROW_H_FOLDER);
        let props = ListRowProps {
            leading: Leading::Icon(Icon::Folder),
            title,
            subtitle: Some(path),
            ..ListRowProps::default()
        };
        list_row(id("folder").with(i), rect, &props);
        y += ROW_H_FOLDER + ROW_GAP;
    }
    if vm.folders.len() > MAX_FOLDER_ROWS {
        let more = format!("and {} more", vm.folders.len() - MAX_FOLDER_ROWS);
        draw_styled(&more, left.x, y, TextStyle::Small, c(p.text_muted));
        y += 24.0 + ROW_GAP;
    }
    if vm.folders.is_empty() {
        draw_styled(
            "No folders added yet",
            left.x,
            y,
            TextStyle::Small,
            c(p.text_muted),
        );
        y += 24.0 + 12.0;
    }
    let add = props(
        "Add folder",
        ButtonKind::Secondary,
        ButtonSize::Large,
        Some(Icon::Plus),
    );
    let w = button_width(&add);
    let rect = Rect::new(left.x, y, w, size::CONTROL_PRIMARY);
    if button(id("add_folder"), rect, &add).clicked {
        action = Some(Action::AddFolder);
    }

    // Right: what to expect.
    draw_rounded_rectangle(
        panel.x,
        panel.y,
        panel.w,
        panel.h,
        radius::HERO,
        c(p.surface),
    );
    let (cx, cy) = (panel.x + panel.w / 2.0, panel.y + panel.h / 2.0);
    draw_circle(cx, cy - 60.0, 56.0, c(p.surface_raised));
    draw_icon(Icon::Folder, cx, cy - 60.0, 56.0, c(p.accent_text));
    let note = "Any .mid file in a folder you add joins your Library.";
    let lines = crate::gfx::wrap_lines(note, TextStyle::Body, (panel.w - 96.0).max(0.0), Some(3));
    let lh = TextStyle::Body.spec().line_height;
    for (i, line) in lines.iter().enumerate() {
        let w = text_width(line, TextStyle::Body);
        draw_styled(
            line,
            cx - w / 2.0,
            cy + 20.0 + i as f32 * lh,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    action
}

/// Sound check: choose the output, then play a note and see and hear it.
fn sound_check(vm: &ViewModel, main: Rect, overlays: &mut Overlays) -> Option<Action> {
    let p = theme();
    let (left, panel) = two_columns(main);
    let mut action = None;
    let mut y = step_intro(
        left,
        "Step 4 of 5",
        "Check your sound",
        "Play a note: you should see it light up and hear it.",
    );
    draw_styled("Sound output", left.x, y, TextStyle::Small, c(p.text_muted));
    y += 24.0 + 8.0;
    let rect = Rect::new(left.x, y, left.w.min(520.0), size::CONTROL);
    let options: Vec<&str> = vm.outputs.iter().map(String::as_str).collect();
    if let Some(i) = select(
        id("output"),
        rect,
        &options,
        vm.output_selected,
        overlays,
        !options.is_empty(),
    ) {
        action = Some(Action::SelectOutput(i));
    }
    key_panel(vm, panel);
    action
}

fn done(main: Rect) -> Option<Action> {
    let p = theme();
    let (cx, mut y) = (main.x + main.w / 2.0, main.y + main.h / 2.0 - 150.0);
    draw_circle(cx, y + 48.0, 48.0, c(p.accent));
    draw_icon(Icon::Check, cx, y + 48.0, 48.0, c(p.on_accent));
    y += 96.0 + 28.0;
    let title = "You're all set";
    let tw = text_width(title, TextStyle::Display);
    draw_styled(title, cx - tw / 2.0, y, TextStyle::Display, c(p.text));
    y += 74.0 + 12.0;
    let body = "Pick a song or start free play from Home.";
    let bw = text_width(body, TextStyle::Body);
    draw_styled(body, cx - bw / 2.0, y, TextStyle::Body, c(p.text_muted));
    None
}

fn keyboard(vm: &ViewModel, main: Rect) -> Option<Action> {
    let p = theme();
    let area = Rect::new(
        main.x + MAIN_PAD_X,
        main.y + 40.0,
        main.w - 2.0 * MAIN_PAD_X,
        main.h - 40.0 - 40.0,
    );
    let left_w = (area.w * 0.5).clamp(560.0, 820.0).min(area.w);
    let (left, rest) = area.split_left(left_w);
    let panel = rest.inset_xy(0.0, 0.0);
    let panel = Rect::new(panel.x + 64.0, panel.y, (panel.w - 64.0).max(0.0), panel.h);

    let mut action = None;
    let mut y = left.y;
    overline("Step 2 of 5", left.x, y);
    y += 20.0 + 20.0;
    y += draw_wrapped(
        "Connect your keyboard",
        left.x,
        y,
        left.w,
        TextStyle::Display,
        c(p.text),
        Some(2),
    ) + 20.0;
    y += draw_wrapped(
        "Plug in a USB or Bluetooth MIDI keyboard. It shows up here as soon as it's connected. Press any key to check it works.",
        left.x,
        y,
        left.w.min(680.0),
        TextStyle::Body,
        c(p.text_muted),
        Some(3),
    ) + 12.0;

    for row in vm.devices.iter().take(MAX_DEVICE_ROWS) {
        let rect = Rect::new(left.x, y, left.w, ROW_H);
        if device_row(row, rect) {
            action = Some(Action::SelectDevice(row.index));
        }
        y += ROW_H + ROW_GAP;
    }
    looking_row(Rect::new(left.x, y, left.w, 64.0), vm.devices.is_empty());
    y += 64.0 + 12.0 + ROW_GAP;

    draw_styled(
        "No MIDI keyboard?",
        left.x,
        y,
        TextStyle::Small,
        c(p.text_muted),
    );
    y += 24.0 + 12.0;
    if mic_card(vm.mic_on, Rect::new(left.x, y, left.w.min(420.0), ROW_H)) {
        action = Some(Action::ToggleMic);
    }
    y += ROW_H + ROW_GAP;
    if keyboard_card(
        vm.keyboard_on,
        Rect::new(left.x, y, left.w.min(420.0), ROW_H),
    ) {
        action = Some(Action::ToggleComputerKeyboard);
    }

    key_panel(vm, panel);
    action
}

fn device_row(row: &DeviceRow, rect: Rect) -> bool {
    let p = theme();
    let res = interact(id("device").with(row.index), rect, true, true);
    let fill = if res.visual.hover > 0.0 {
        c(p.surface_hover)
    } else {
        c(p.surface_raised)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, fill);
    if row.selected {
        let r = rect.inset(1.0);
        draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CONTROL - 1.0, 2.0, c(p.accent));
    }
    let (cx, cy) = (rect.x + 22.0 + 12.0, rect.y + rect.h / 2.0);
    draw_circle_lines(
        cx,
        cy,
        11.0,
        2.0,
        if row.selected {
            c(p.accent)
        } else {
            c(p.border)
        },
    );
    if row.selected {
        draw_circle(cx, cy, 6.0, c(p.accent));
    }
    let (label, tone, dot) = match row.status {
        DeviceStatus::ReceivingNotes => ("Receiving notes", ChipTone::Success, true),
        DeviceStatus::Connected => ("Connected", ChipTone::Neutral, false),
        DeviceStatus::NotConnected => ("Not connected", ChipTone::Neutral, false),
    };
    let chip_w = chip_width(label, dot);
    let text_x = cx + 12.0 + 18.0;
    let text_w = (rect.right() - 22.0 - chip_w - 16.0 - text_x).max(0.0);
    let top = rect.y + (rect.h - 28.0 - 20.0) / 2.0;
    crate::gfx::draw_styled_ellipsized(
        &row.name,
        text_x,
        top,
        text_w,
        TextStyle::BodyStrong,
        c(p.text),
    );
    draw_styled(
        row.detail,
        text_x,
        top + 28.0,
        TextStyle::Caption,
        c(p.text_muted),
    );
    chip(
        (
            rect.right() - 22.0 - chip_w,
            cy - crate::ui::kit::display::CHIP_H / 2.0,
        ),
        label,
        tone,
        dot,
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

fn looking_row(rect: Rect, empty: bool) {
    let p = theme();
    draw_rounded_rectangle_lines(
        rect.x + 0.5,
        rect.y + 0.5,
        rect.w - 1.0,
        rect.h - 1.0,
        radius::CONTROL,
        1.0,
        c(p.border),
    );
    draw_icon(
        Icon::Search,
        rect.x + 34.0,
        rect.y + rect.h / 2.0,
        22.0,
        c(p.text_muted),
    );
    let text = if empty {
        "Looking for a keyboard\u{2026}"
    } else {
        "Looking for more devices\u{2026}"
    };
    draw_styled(
        text,
        rect.x + 34.0 + 11.0 + 16.0,
        rect.y + (rect.h - 24.0) / 2.0,
        TextStyle::Small,
        c(p.text_muted),
    );
}

fn mic_card(on: bool, rect: Rect) -> bool {
    let p = theme();
    let res = interact(id("mic"), rect, true, true);
    let fill = if res.visual.hover > 0.0 {
        c(p.surface_hover)
    } else {
        c(p.surface_raised)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, fill);
    let r = rect.inset(0.5);
    let (ring, thick) = if on {
        (c(p.accent), 2.0)
    } else {
        (c(p.border), 1.0)
    };
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CONTROL - 0.5, thick, ring);
    // The kit has no microphone glyph: a note stands for sound in.
    draw_icon(
        Icon::Music,
        rect.x + 22.0 + 13.0,
        rect.y + rect.h / 2.0,
        26.0,
        c(p.text),
    );
    let top = rect.y + (rect.h - 28.0 - 20.0) / 2.0;
    let x = rect.x + 22.0 + 26.0 + 16.0;
    draw_styled("Use microphone", x, top, TextStyle::BodyStrong, c(p.text));
    let sub = if on {
        "On \u{b7} calibrate later in Settings"
    } else {
        "For acoustic pianos"
    };
    crate::gfx::draw_styled_ellipsized(
        sub,
        x,
        top + 28.0,
        (rect.right() - 16.0 - x).max(0.0),
        TextStyle::Caption,
        c(p.text_muted),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

fn keyboard_card(on: bool, rect: Rect) -> bool {
    let p = theme();
    let res = interact(id("computer_keyboard"), rect, true, true);
    let fill = if res.visual.hover > 0.0 {
        c(p.surface_hover)
    } else {
        c(p.surface_raised)
    };
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::CONTROL, fill);
    let r = rect.inset(0.5);
    let (ring, thick) = if on {
        (c(p.accent), 2.0)
    } else {
        (c(p.border), 1.0)
    };
    draw_rounded_rectangle_lines(r.x, r.y, r.w, r.h, radius::CONTROL - 0.5, thick, ring);
    draw_icon(
        Icon::Music,
        rect.x + 22.0 + 13.0,
        rect.y + rect.h / 2.0,
        26.0,
        c(p.text),
    );
    let top = rect.y + (rect.h - 28.0 - 20.0) / 2.0;
    let x = rect.x + 22.0 + 26.0 + 16.0;
    draw_styled(
        "Use computer keyboard",
        x,
        top,
        TextStyle::BodyStrong,
        c(p.text),
    );
    let sub = if on {
        "On \u{b7} A to K play C to C"
    } else {
        "Play with the letter keys"
    };
    crate::gfx::draw_styled_ellipsized(
        sub,
        x,
        top + 28.0,
        (rect.right() - 16.0 - x).max(0.0),
        TextStyle::Caption,
        c(p.text_muted),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

fn key_panel(vm: &ViewModel, rect: Rect) {
    let p = theme();
    draw_rounded_rectangle(rect.x, rect.y, rect.w, rect.h, radius::HERO, c(p.surface));
    let inner = Rect::new(
        rect.x + 40.0,
        rect.y + 36.0,
        (rect.w - 80.0).max(0.0),
        (rect.h - 36.0 - 40.0).max(0.0),
    );
    draw_styled("Play any key", inner.x, inner.y, TextStyle::H3, c(p.text));
    if vm.last.is_none() {
        let hint = "Press a key on your keyboard";
        let w = text_width(hint, TextStyle::Body);
        draw_styled(
            hint,
            inner.x + (inner.w - w) / 2.0,
            inner.y + (inner.h - 160.0) / 2.0,
            TextStyle::Body,
            c(p.text_muted),
        );
    }
    key_test::paint(inner, vm.lit, vm.last);
}
