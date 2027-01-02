//! First-run's painting and widgets. Pure of `Context`: it reads a [`ViewModel`] and returns
//! the action the player chose, so tests can drive it without the app.

use neothesia_core::config::ComputerKeyboardLayout;
use neothesia_core::design::studio::{NOTE_PALETTE, TextStyle, radius, size, space};

use super::key_test;
use super::steps::{DeviceRow, DeviceStatus, Step};
use crate::computer_keyboard::key_labels;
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
const ROW_H_FOLDER_PAD: f32 = 8.0;
const LOGO_MARK: f32 = 32.0;
/// The least room between the wordmark, the step strip and "Skip setup".
const HEADER_GAP: f32 = 24.0;

/// What the screen shows this frame.
pub struct ViewModel<'a> {
    /// The build has a server: the welcome step offers to get a space back.
    pub space_back: bool,
    /// How the key test names notes.
    pub note_style: crate::note_style::NoteStyle,
    pub step: Step,
    pub devices: &'a [DeviceRow],
    pub mic_on: bool,
    pub keyboard_on: bool,
    /// The saved computer keyboard layout, for the letters the card names.
    pub computer_layout: ComputerKeyboardLayout,
    /// Notes held right now.
    pub lit: &'a [u8],
    /// The last note played and its velocity.
    pub last: Option<(u8, u8)>,
    /// Song folders as (title, full path).
    pub folders: &'a [(String, String)],
    /// In a browser, how many songs were added; `None` where songs come from folders.
    pub added_songs: Option<usize>,
    /// Sound outputs to choose from, and the index of the current one.
    pub outputs: &'a [String],
    pub output_selected: usize,
}

/// What the player chose.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// "Get your space back", on the welcome step.
    GetSpaceBack,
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
        Step::Welcome => welcome(main, vm.space_back),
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
    let name_x = x + LOGO_MARK + 14.0;
    draw_styled(
        "Sonicthesia",
        name_x,
        row.y + (row.h - lh) / 2.0,
        TextStyle::H2,
        c(p.text),
    );

    let label = "Skip setup";
    let skip = props(label, ButtonKind::Ghost, ButtonSize::Medium, None);
    let w = button_width(&skip);
    // The step strip lives between the wordmark and "Skip setup".
    let free = (
        name_x + text_width("Sonicthesia", TextStyle::H2) + HEADER_GAP,
        row.right() - space::PAGE_X - w - HEADER_GAP,
    );
    step_indicator(step, row, free);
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

/// Five numbered dots with their names, joined by lines; done steps get a check. `free` is the
/// span of the row the strip may use; when the names do not fit in it (large text on a narrow
/// window) only the current step keeps its name.
fn step_indicator(current: Step, row: Rect, free: (f32, f32)) {
    let p = theme();
    let label_w = |s: &Step| {
        // Measured in the style it is drawn in: the current step's label is bolder.
        let style = if *s == current {
            TextStyle::BodyStrong
        } else {
            TextStyle::Small
        };
        text_width(s.label(), style)
    };
    let gap = 14.0;
    let joints = (Step::ALL.len() - 1) as f32 * (2.0 * gap + STEP_LINE_W);
    let total_with = |named: &dyn Fn(&Step) -> bool| -> f32 {
        Step::ALL
            .iter()
            .map(|s| DOT + if named(s) { 10.0 + label_w(s) } else { 0.0 })
            .sum::<f32>()
            + joints
    };
    let all_named = total_with(&|_| true) <= free.1 - free.0;
    let named = |s: &Step| all_named || *s == current;
    let item_w = |i: usize| {
        DOT + if named(&Step::ALL[i]) {
            10.0 + label_w(&Step::ALL[i])
        } else {
            0.0
        }
    };
    let total = total_with(&named);
    let centred = row.x + (row.w - total) / 2.0;
    let mut x = centred.min(free.1 - total).max(free.0);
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
        if named(step) {
            let (style, ink) = if is_current {
                (TextStyle::BodyStrong, c(p.text))
            } else {
                (TextStyle::Small, c(p.text_muted))
            };
            let lh = style.spec().line_height;
            draw_styled(step.label(), x + DOT + 10.0, cy - lh / 2.0, style, ink);
        }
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
fn welcome(main: Rect, space_back: bool) -> Option<Action> {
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
    let entry_h = if space_back {
        space::S24 + ButtonSize::Medium.height()
    } else {
        0.0
    };
    let block_h = 20.0 + 20.0 + lines * 74.0 + 20.0 + 3.0 * 28.0 + entry_h;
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
    y += draw_wrapped(
        "A few quick steps: connect your keyboard, add your songs and check the sound. It takes about two minutes.",
        text.x,
        y,
        text.w.min(640.0),
        TextStyle::Body,
        c(p.text_muted),
        Some(3),
    );
    paint_art(cols[1]);
    if !space_back {
        return None;
    }
    let props = props(
        "Get your space back",
        ButtonKind::Secondary,
        ButtonSize::Medium,
        Some(Icon::Download),
    );
    let rect = Rect::new(
        text.x,
        y + space::S24,
        button_width(&props),
        ButtonSize::Medium.height(),
    );
    button(id("space_back"), rect, &props)
        .clicked
        .then_some(Action::GetSpaceBack)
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

/// A folder row is as tall as its two lines need, and never under `ROW_H_FOLDER`.
fn folder_row_h() -> f32 {
    let lines = TextStyle::BodyStrong.spec().line_height + TextStyle::Caption.spec().line_height;
    ROW_H_FOLDER.max(lines + ROW_H_FOLDER_PAD)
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
        crate::wording::words().setup_songs_intro,
    );
    for (i, (title, path)) in vm.folders.iter().take(MAX_FOLDER_ROWS).enumerate() {
        let rect = Rect::new(left.x, y, left.w, folder_row_h());
        let props = ListRowProps {
            leading: Leading::Icon(Icon::Folder),
            title,
            subtitle: Some(path),
            ..ListRowProps::default()
        };
        list_row(id("folder").with(i), rect, &props);
        y += folder_row_h() + ROW_GAP;
    }
    if vm.folders.len() > MAX_FOLDER_ROWS {
        let more = format!("and {} more", vm.folders.len() - MAX_FOLDER_ROWS);
        draw_styled(&more, left.x, y, TextStyle::Small, c(p.text_muted));
        y += 24.0 + ROW_GAP;
    }
    if vm.folders.is_empty() {
        let none = match vm.added_songs {
            None => "No folders added yet".to_string(),
            Some(0) => "No songs added yet".to_string(),
            Some(1) => "1 song added".to_string(),
            Some(n) => format!("{n} songs added"),
        };
        draw_styled(&none, left.x, y, TextStyle::Small, c(p.text_muted));
        y += 24.0 + 12.0;
    }
    let add = props(
        crate::wording::words().setup_songs_button,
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
    let icon = crate::wording::words().source_icon;
    draw_icon(icon, cx, cy - 60.0, 56.0, c(p.accent_text));
    let note = crate::wording::words().setup_songs_note;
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
    y += TextStyle::Display.spec().line_height + 12.0;
    let body = "Pick a song or start free play from Home.";
    let bw = text_width(body, TextStyle::Body);
    draw_styled(body, cx - bw / 2.0, y, TextStyle::Body, c(p.text_muted));
    None
}

const KEYBOARD_TITLE: &str = "Connect your keyboard";
const KEYBOARD_BODY: &str = "Plug in a USB or Bluetooth MIDI keyboard. It shows up here as soon as it's connected. Press any key to check it works.";

fn keyboard_body() -> &'static str {
    crate::midi_input::access_hint().unwrap_or(KEYBOARD_BODY)
}

/// This step stacks the most; when its title at Display size would push the last card out of
/// the column (large text), the title is set in H1, which keeps it whole on one line.
fn keyboard_title_style(vm: &ViewModel, left: Rect) -> TextStyle {
    let height = |title: TextStyle| {
        let title_lines =
            crate::gfx::wrap_lines(KEYBOARD_TITLE, title, left.w, Some(2)).len() as f32;
        let body_lines =
            crate::gfx::wrap_lines(keyboard_body(), TextStyle::Body, left.w.min(680.0), Some(3))
                .len() as f32;
        let rows = vm.devices.len().min(MAX_DEVICE_ROWS) as f32;
        (20.0 + 20.0)
            + title_lines * title.spec().line_height
            + 20.0
            + body_lines * TextStyle::Body.spec().line_height
            + 12.0
            + rows * (ROW_H + ROW_GAP)
            + (64.0 + 12.0 + ROW_GAP)
            + (24.0 + 12.0)
            + 2.0 * ROW_H
            + ROW_GAP
    };
    if height(TextStyle::Display) <= left.h {
        TextStyle::Display
    } else {
        TextStyle::H1
    }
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
    let title_style = keyboard_title_style(vm, left);
    y += draw_wrapped(
        KEYBOARD_TITLE,
        left.x,
        y,
        left.w,
        title_style,
        c(p.text),
        Some(2),
    ) + 20.0;
    y += draw_wrapped(
        keyboard_body(),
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
        vm.computer_layout,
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
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = rect.y + (rect.h - title_h - sub_h) / 2.0;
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
        top + title_h,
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
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = rect.y + (rect.h - title_h - sub_h) / 2.0;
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
        top + title_h,
        (rect.right() - 16.0 - x).max(0.0),
        TextStyle::Caption,
        c(p.text_muted),
    );
    if res.visual.focused {
        paint_focus_ring(rect, radius::CONTROL, c(p.bg));
    }
    res.clicked
}

fn keyboard_card(on: bool, layout: ComputerKeyboardLayout, rect: Rect) -> bool {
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
    let (title_h, sub_h) = (
        TextStyle::BodyStrong.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = rect.y + (rect.h - title_h - sub_h) / 2.0;
    let x = rect.x + 22.0 + 26.0 + 16.0;
    draw_styled(
        "Use computer keyboard",
        x,
        top,
        TextStyle::BodyStrong,
        c(p.text),
    );
    let sub = if on {
        let (piano, _) = key_labels(layout);
        format!("On \u{b7} {} to {} play C to C", piano[0], piano[12])
    } else {
        "Play with the letter keys".to_string()
    };
    crate::gfx::draw_styled_ellipsized(
        &sub,
        x,
        top + title_h,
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
    let title = (
        text_width("Play any key", TextStyle::H3),
        TextStyle::H3.spec().line_height,
    );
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
    key_test::paint(inner, &vm.note_style, vm.lit, vm.last, title);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::kit::reset;
    use crate::ui::kit::testing::{
        assert_no_problems, at, drawn_at_scale, frame, press, release, texts_crossing, texts_cut,
        texts_overlapping,
    };

    fn devices() -> Vec<DeviceRow> {
        vec![
            DeviceRow {
                index: 0,
                name: "Digital Piano".into(),
                detail: "MIDI keyboard",
                selected: true,
                status: DeviceStatus::ReceivingNotes,
            },
            DeviceRow {
                index: 1,
                name: "Stage 61".into(),
                detail: "MIDI keyboard",
                selected: false,
                status: DeviceStatus::Connected,
            },
        ]
    }

    /// The text of the computer keyboard card at step 2.
    fn keyboard_card_text(layout: ComputerKeyboardLayout, on: bool) -> Vec<String> {
        let (devices, folders, outputs) = (devices(), Vec::new(), Vec::new());
        let vm = ViewModel {
            space_back: true,
            step: Step::Keyboard,
            devices: &devices,
            mic_on: false,
            keyboard_on: on,
            computer_layout: layout,
            note_style: Default::default(),
            lit: &[],
            last: None,
            folders: &folders,
            added_songs: None,
            outputs: &outputs,
            output_selected: 0,
        };
        let canvas = Rect::new(0.0, 0.0, 1920.0, crate::gfx::VIRTUAL_H);
        drawn_at_scale(100, || {
            draw(&vm, canvas, &mut Overlays::default());
        })
        .into_iter()
        .map(|t| t.text)
        .filter(|t| t.starts_with("On \u{b7}") || t.starts_with("Play with the letter"))
        .collect()
    }

    #[test]
    fn the_keyboard_card_names_the_first_and_last_letter_of_the_saved_layout() {
        use ComputerKeyboardLayout::{Azerty, Qwerty, Qwertz};
        assert_eq!(
            keyboard_card_text(Qwerty, true),
            ["On \u{b7} A to K play C to C"]
        );
        assert_eq!(
            keyboard_card_text(Azerty, true),
            ["On \u{b7} Q to K play C to C"]
        );
        assert_eq!(
            keyboard_card_text(Qwertz, true),
            ["On \u{b7} A to K play C to C"]
        );
        // Off, the card names no letters.
        assert_eq!(
            keyboard_card_text(Azerty, false),
            ["Play with the letter keys"]
        );
    }

    #[test]
    fn the_keyboard_card_follows_the_detected_layout_while_matching_and_the_manual_choice_otherwise()
     {
        use neothesia_core::config::{ComputerKeyboardChoice, Config};
        let mut config = Config::for_tests();
        let first = |config: &Config| keyboard_card_text(config.computer_keyboard_layout(), true);
        // Nothing detected yet: QWERTY letters.
        assert_eq!(first(&config), ["On \u{b7} A to K play C to C"]);
        config.set_detected_keyboard_layout(ComputerKeyboardLayout::Azerty);
        assert_eq!(first(&config), ["On \u{b7} Q to K play C to C"]);
        config.set_computer_keyboard_choice(ComputerKeyboardChoice::Manual(
            ComputerKeyboardLayout::Qwertz,
        ));
        assert_eq!(first(&config), ["On \u{b7} A to K play C to C"]);
    }

    /// At every text size no text is cut or overlaps another, and the header and footer keep their own text.
    #[test]
    fn first_run_text_stays_clear_at_every_text_size() {
        let (devices, lit) = (devices(), [60u8, 64]);
        let folders = vec![("Hymns".to_string(), "/home/player/Songs/Hymns".to_string())];
        let outputs = vec!["Buildin Synth".to_string(), "No Output".to_string()];
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for step in Step::ALL {
                    for played in [None, Some((60, 82))] {
                        let vm = ViewModel {
                            space_back: true,
                            step,
                            devices: &devices,
                            mic_on: false,
                            keyboard_on: false,
                            computer_layout: ComputerKeyboardLayout::Qwerty,
                            note_style: Default::default(),
                            lit: &lit,
                            last: played,
                            folders: &folders,
                            added_songs: None,
                            outputs: &outputs,
                            output_selected: 0,
                        };
                        let canvas = Rect::new(0.0, 0.0, w, crate::gfx::VIRTUAL_H);
                        let texts = drawn_at_scale(pct, || {
                            draw(&vm, canvas, &mut Overlays::default());
                        });
                        let (head, rest) = canvas.split_top(HEADER_H);
                        let (foot, _) = rest.split_bottom(FOOTER_H);
                        let boxes = [("header", head), ("footer", foot)];
                        let state = format!("{step:?} at {pct}% and {w}");
                        // Folder, output and device names come from the machine.
                        let allowed = [
                            "/home/player/Songs/Hymns",
                            "Hymns",
                            "Digital Piano",
                            "Stage 61",
                        ];
                        let found = texts_crossing(&texts, &boxes)
                            .into_iter()
                            .chain(texts_overlapping(&texts))
                            .chain(texts_cut(&texts, &allowed));
                        for p in found {
                            problems.push(format!("{state}: {p}"));
                        }
                    }
                }
            }
        }
        assert_no_problems("First-run", problems);
    }

    fn songs_vm<'a>(folders: &'a [(String, String)], devices: &'a [DeviceRow]) -> ViewModel<'a> {
        ViewModel {
            space_back: true,
            step: Step::Songs,
            devices,
            mic_on: false,
            keyboard_on: false,
            computer_layout: ComputerKeyboardLayout::Qwerty,
            note_style: Default::default(),
            lit: &[],
            last: None,
            folders,
            added_songs: None,
            outputs: &[],
            output_selected: 0,
        }
    }

    /// The line boxes of a folder's name and path, and of the Done headline and its line, do not overlap.
    #[test]
    fn lines_stacked_in_a_row_or_a_headline_keep_clear_of_each_other() {
        let (devices, folders) = (
            devices(),
            vec![("Hymns".to_string(), "/home/player/Songs/Hymns".to_string())],
        );
        let canvas = Rect::new(0.0, 0.0, 1440.0, crate::gfx::VIRTUAL_H);
        for pct in [100, 115, 130] {
            let songs = drawn_at_scale(pct, || {
                draw(
                    &songs_vm(&folders, &devices),
                    canvas,
                    &mut Overlays::default(),
                );
            });
            let done = drawn_at_scale(pct, || {
                draw(
                    &ViewModel {
                        space_back: true,
                        step: Step::Done,
                        ..songs_vm(&folders, &devices)
                    },
                    canvas,
                    &mut Overlays::default(),
                );
            });
            for (texts, upper, lower) in [
                (&songs, "Hymns", "/home/player/Songs/Hymns"),
                (
                    &done,
                    "You're all set",
                    "Pick a song or start free play from Home.",
                ),
            ] {
                let find = |t: &str| {
                    texts
                        .iter()
                        .find(|d| d.text == t)
                        .unwrap_or_else(|| panic!("{t:?} not drawn at {pct}%"))
                };
                let (a, b) = (find(upper), find(lower));
                assert!(
                    a.y + a.h <= b.y + 0.5,
                    "{upper:?} ({}) runs into {lower:?} ({}) at {pct}%",
                    a.y + a.h,
                    b.y
                );
            }
        }
    }

    /// At 130 % the folder rows grow and "Add folder" moves down; a click on it still lands.
    #[test]
    fn add_folder_is_clickable_after_the_rows_grow_at_130() {
        let (devices, folders) = (
            devices(),
            vec![
                ("Hymns".to_string(), "/a/Hymns".to_string()),
                ("Folk".to_string(), "/a/Folk".to_string()),
            ],
        );
        let canvas = Rect::new(0.0, 0.0, 1440.0, crate::gfx::VIRTUAL_H);
        let vm = songs_vm(&folders, &devices);
        neothesia_core::design::studio::with_text_scale(130, || {
            let label = drawn_at_scale(130, || {
                draw(&vm, canvas, &mut Overlays::default());
            })
            .into_iter()
            .find(|d| d.text == "Add folder")
            .expect("the Add folder label is drawn");
            let (x, y) = (label.x + label.w / 2.0, label.y + label.h / 2.0);
            let mut actions = Vec::new();
            for input in [at(x, y), press(x, y), release(x, y)] {
                frame(input, || {
                    actions.push(draw(&vm, canvas, &mut Overlays::default()))
                });
            }
            reset();
            assert!(actions.contains(&Some(Action::AddFolder)));
        });
    }
}
