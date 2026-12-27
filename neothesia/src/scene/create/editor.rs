//! The editor page around the piano roll: the top bar, the toolbar and the legend. The drawing is
//! pure of `Context`: it reads an [`EditProps`] and says what the player chose in an
//! [`EditOutcome`], so tests can drive it headless. The roll itself draws in `piano_roll.rs`.

use course_model::smf::Hand;
use neothesia_core::design::studio::{TextStyle, size, space};

use super::data;
use super::piano_roll::hand_color;
use crate::create::doc::{EditDoc, Grid, MAX_BPM, MIN_BPM};
use crate::create::take::Metre;
use crate::gfx::{draw_circle, draw_line, draw_styled, draw_styled_ellipsized, text_width};
use crate::ui::kit::WidgetId;
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, icon_button,
};
use crate::ui::kit::display::{CHIP_H, ChipTone, KBD_H, chip, chip_width, kbd, kbd_width};
use crate::ui::kit::icon::Icon;
use crate::ui::kit::overlay::{
    FilterLook, FilterPick, Overlays, filter_select, filter_select_width, tooltip_deferred,
};
use crate::ui::kit::segmented::{segmented_fit, segmented_fit_pick, segmented_fit_width, stepper};
use crate::ui::kit::toggle::toggle;
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

pub const UNTITLED: &str = "Untitled take";
const HAND_LABELS: [&str; 2] = ["Left hand", "Right hand"];
const GRID_LABELS: [&str; 4] = ["1/4", "1/8", "1/16", "1/8 triplet"];
const METRE_LABELS: [&str; 4] = ["4/4", "2/4", "3/4", "6/8"];

const HEADER_GAP: f32 = 18.0;
const BAR_GAP: f32 = space::S12;
const TOOL_PAD: f32 = space::S16;
const TOOL_GAP: f32 = space::S12;
const TOOL_ROW: f32 = size::CONTROL;
const TOOL_V_PAD: f32 = 14.0;
const STEPPER_MIN_W: f32 = 188.0;
const STATUS_GAP: f32 = space::S24;
const ROLL_GAP: f32 = space::S16;
const LEGEND_BOTTOM: f32 = space::S32;
const HINT_GAP: f32 = space::S24;
const KEY_GAP: f32 = space::S8;

fn id(name: &str) -> WidgetId {
    WidgetId::new("create-edit").with(name)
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

/// What the page shows.
pub struct EditProps<'a> {
    /// "Create · draft saved 8 s ago".
    pub overline: &'a str,
    /// The take's title; empty reads "Untitled take".
    pub title: &'a str,
    pub can_undo: bool,
    pub can_redo: bool,
    pub playing: bool,
    /// There are notes to play.
    pub can_play: bool,
    /// The hand of the selected notes: none when the selection is empty or mixed.
    pub hand: Option<Hand>,
    pub has_selection: bool,
    pub grid: Grid,
    pub snap: bool,
    pub bpm: f32,
    pub metre: Metre,
    pub status: &'a str,
}

/// What the player chose this frame.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EditOutcome {
    pub back: bool,
    pub undo: bool,
    pub redo: bool,
    pub play: bool,
    pub save: bool,
    pub delete: bool,
    pub set_hand: Option<Hand>,
    pub quantize: Option<Grid>,
    pub snap: Option<bool>,
    pub tempo: Option<f32>,
    pub metre: Option<Metre>,
}

/// The hand all selected notes share; none for an empty or mixed selection.
pub fn selection_hand(doc: &EditDoc) -> Option<Hand> {
    let mut hands = doc
        .selection
        .iter()
        .filter_map(|i| doc.notes.get(*i))
        .map(|n| n.hand);
    let first = hands.next()?;
    hands.all(|h| h == first).then_some(first)
}

/// "Notes 54 · Start bar 1 · End: last note" for the toolbar.
pub fn status_of(doc: &EditDoc) -> String {
    let bar = doc.metre.beats_per_bar();
    let bar_of = |beats: f32| (beats / bar).round().max(0.0) as u32 + 1;
    data::status_line(
        doc.notes.len(),
        bar_of(doc.start_marker),
        doc.end_marker.map(bar_of),
    )
}

/// The shortcut hints under the roll: the keys and what they do. `mac` shows the Command glyphs.
pub fn legend_hints(mac: bool) -> Vec<(Vec<String>, &'static str)> {
    let cmd = if mac { "\u{2318}" } else { "Ctrl" };
    let shift = if mac { "\u{21e7}" } else { "Shift" };
    let own = |keys: &[&str]| keys.iter().map(|k| k.to_string()).collect::<Vec<_>>();
    vec![
        (own(&["Space"]), "Play"),
        (own(&["Delete"]), "Delete"),
        (vec![format!("{cmd} Z")], "Undo"),
        (vec![format!("{cmd} {shift} Z")], "Redo"),
        (own(&[cmd, "wheel"]), "Zoom"),
        (own(&[shift, "wheel"]), "Scroll time"),
    ]
}

// ---------------------------------------------------------------- layout

#[derive(Debug, Clone, PartialEq)]
pub struct EditorLayout {
    pub back: Rect,
    /// Where the overline and the title go.
    pub title: Rect,
    pub undo: Rect,
    pub redo: Rect,
    pub play: Rect,
    pub save: Rect,
    pub toolbar: Rect,
    pub hand: Rect,
    pub trash: Rect,
    pub quantize: Rect,
    pub snap: Rect,
    pub tempo: Rect,
    pub metre: Rect,
    pub status: Rect,
    /// The status line moved under the controls: it did not fit beside them.
    pub two_rows: bool,
    /// The roll's card: keyboard, ruler and grid.
    pub roll: Rect,
    pub legend: Rect,
}

fn header_h() -> f32 {
    TextStyle::Caption.spec().line_height + TextStyle::H1.spec().line_height
}

fn toggle_w(label: &str) -> f32 {
    52.0 + space::S12 + text_width(label, TextStyle::Small)
}

/// Wide enough for the longest tempo (240 BPM) between the two buttons at any text size.
fn stepper_w() -> f32 {
    let widest = [MIN_BPM, MAX_BPM]
        .iter()
        .map(|v| text_width(&format!("{} BPM", *v as i32), TextStyle::BodyStrong))
        .fold(0.0, f32::max);
    STEPPER_MIN_W.max(2.0 * size::CONTROL + widest + 2.0 * space::S8)
}

fn grid_w() -> f32 {
    filter_select_width("Quantize", &GRID_LABELS, FilterLook::Full)
}

pub fn editor_layout(content: Rect, status: &str) -> EditorLayout {
    let x = content.x + space::PAGE_X;
    let w = (content.w - 2.0 * space::PAGE_X).max(0.0);
    let head = Rect::new(
        x,
        content.y + space::PAGE_TOP,
        w,
        header_h().max(size::CONTROL_PRIMARY),
    );
    let cy = head.y + head.h / 2.0;

    // The buttons from the right: Save, Play (wide enough for "Pause"), Redo, Undo.
    let save_w = button_width(&props("Save", ButtonKind::Primary, ButtonSize::Large, None));
    let play_w = button_width(&props(
        "Pause",
        ButtonKind::Secondary,
        ButtonSize::Large,
        Some(Icon::Pause),
    ));
    let save = Rect::new(
        head.right() - save_w,
        cy - size::CONTROL_PRIMARY / 2.0,
        save_w,
        size::CONTROL_PRIMARY,
    );
    let play = Rect::new(
        save.x - BAR_GAP - play_w,
        save.y,
        play_w,
        size::CONTROL_PRIMARY,
    );
    let redo = Rect::new(
        play.x - BAR_GAP - size::CONTROL,
        cy - size::CONTROL / 2.0,
        size::CONTROL,
        size::CONTROL,
    );
    let undo = Rect::new(
        redo.x - space::S8 - size::CONTROL,
        redo.y,
        size::CONTROL,
        size::CONTROL,
    );
    let back = Rect::new(x, redo.y, size::CONTROL, size::CONTROL);
    let title_x = back.right() + HEADER_GAP;
    let title = Rect::new(
        title_x,
        head.y,
        (undo.x - HEADER_GAP - title_x).max(0.0),
        head.h,
    );

    // The toolbar card: the controls in one row, the status at the right when it fits. When the
    // controls do not fit one row, whole groups move to the next row and the card grows.
    let hand_w = segmented_fit_width(&HAND_LABELS, false);
    let metre_w = segmented_fit_width(&METRE_LABELS, false);
    let widths = [
        hand_w,
        size::CONTROL,
        grid_w(),
        toggle_w("Snap"),
        stepper_w(),
        metre_w,
    ];
    let inner_w = (w - 2.0 * TOOL_PAD).max(0.0);
    let mut rows = vec![Vec::new()];
    let mut row_w = 0.0;
    for (i, gw) in widths.iter().enumerate() {
        if row_w > 0.0 && row_w + TOOL_GAP + gw > inner_w {
            rows.push(Vec::new());
            row_w = 0.0;
        }
        row_w += if row_w > 0.0 { TOOL_GAP } else { 0.0 } + gw;
        rows.last_mut().expect("a row").push(i);
    }
    let status_w = text_width(status, TextStyle::Small);
    let two_rows = rows.len() > 1 || row_w + STATUS_GAP + status_w > inner_w;
    let row_h = TOOL_ROW + space::S8;
    let tool_h = 2.0 * TOOL_V_PAD
        + rows.len() as f32 * TOOL_ROW
        + (rows.len() - 1) as f32 * space::S8
        + if two_rows {
            space::S8 + TextStyle::Small.spec().line_height
        } else {
            0.0
        };
    let toolbar = Rect::new(x, head.bottom() + space::CARD_GAP, w, tool_h);
    let row_y = toolbar.y + TOOL_V_PAD;
    let mut placed = [Rect::default(); 6];
    let mut at = toolbar.x + TOOL_PAD;
    for (r, row) in rows.iter().enumerate() {
        at = toolbar.x + TOOL_PAD;
        for &i in row {
            placed[i] = Rect::new(at, row_y + r as f32 * row_h, widths[i], TOOL_ROW);
            at += widths[i] + TOOL_GAP;
        }
    }
    let [hand, trash, quantize, snap, tempo, metre] = placed;
    let status = if two_rows {
        Rect::new(
            toolbar.x + TOOL_PAD,
            row_y + rows.len() as f32 * row_h,
            inner_w,
            TextStyle::Small.spec().line_height,
        )
    } else {
        let sx = (at + STATUS_GAP - TOOL_GAP).max(toolbar.right() - TOOL_PAD - status_w);
        Rect::new(
            sx,
            row_y,
            (toolbar.right() - TOOL_PAD - sx).max(0.0),
            TOOL_ROW,
        )
    };

    let legend = Rect::new(x, content.bottom() - LEGEND_BOTTOM - CHIP_H, w, CHIP_H);
    let roll_y = toolbar.bottom() + ROLL_GAP;
    let roll = Rect::new(x, roll_y, w, (legend.y - ROLL_GAP - roll_y).max(0.0));
    EditorLayout {
        back,
        title,
        undo,
        redo,
        play,
        save,
        toolbar,
        hand,
        trash,
        quantize,
        snap,
        tempo,
        metre,
        status,
        two_rows,
        roll,
        legend,
    }
}

/// One shortcut hint placed in the legend: its key caps and the label after them.
#[derive(Debug, Clone, PartialEq)]
pub struct HintAt {
    pub keys: Vec<(String, Rect)>,
    /// Where the "+" between two key caps goes.
    pub plus: Option<f32>,
    pub label: (String, f32),
    pub right: f32,
}

/// The legend row: the hand chips, then the hints that fit.
#[derive(Debug, Clone, PartialEq)]
pub struct LegendLayout {
    pub right_hand: (f32, f32),
    pub left_hand: (f32, f32),
    pub divider_x: f32,
    pub hints: Vec<HintAt>,
}

pub fn legend_layout(row: Rect, mac: bool) -> LegendLayout {
    let y = row.y;
    let right_hand = (row.x, y);
    let left_hand = (
        right_hand.0 + chip_width("Right hand", true) + space::S12,
        y,
    );
    let divider_x = left_hand.0 + chip_width("Left hand", true) + space::S16;
    let mut at = divider_x + space::S16;
    let key_y = row.y + (row.h - KBD_H) / 2.0;
    let mut hints = Vec::new();
    for (keys, label) in legend_hints(mac) {
        let mut placed = Vec::new();
        let mut plus = None;
        for (i, key) in keys.iter().enumerate() {
            if i > 0 {
                plus = Some(at + KEY_GAP);
                at += KEY_GAP + text_width("+", TextStyle::Caption) + KEY_GAP;
            }
            placed.push((key.clone(), Rect::new(at, key_y, kbd_width(key), KBD_H)));
            at += kbd_width(key);
        }
        let label_x = at + KEY_GAP;
        let right = label_x + text_width(label, TextStyle::Caption);
        // A hint that would run past the row is left out, with those after it.
        if right > row.right() {
            break;
        }
        hints.push(HintAt {
            keys: placed,
            plus,
            label: (label.to_string(), label_x),
            right,
        });
        at = right + HINT_GAP;
    }
    LegendLayout {
        right_hand,
        left_hand,
        divider_x,
        hints,
    }
}

// ---------------------------------------------------------------- drawing

/// The top bar, the toolbar and the legend. The roll is drawn by the caller in `lay.roll`.
pub fn draw(overlays: &mut Overlays, p: &EditProps, lay: &EditorLayout) -> EditOutcome {
    let mut out = EditOutcome::default();
    header(p, lay, &mut out);
    toolbar(overlays, p, lay, &mut out);
    legend(lay);
    out
}

fn icon_tip(name: &str, rect: Rect, icon: Icon, label: &str, enabled: bool) -> bool {
    let res = icon_button(id(name), rect, icon, label, ButtonKind::Secondary, enabled);
    if enabled {
        tooltip_deferred(id(name).with("tip"), rect, label);
    }
    res.clicked
}

fn header(p: &EditProps, lay: &EditorLayout, out: &mut EditOutcome) {
    let pal = theme();
    out.back |= icon_tip("back", lay.back, Icon::Back, "Back", true);
    let t = lay.title;
    let (over, h1) = (
        TextStyle::Caption.spec().line_height,
        TextStyle::H1.spec().line_height,
    );
    let top = t.y + (t.h - over - h1) / 2.0;
    draw_styled_ellipsized(
        p.overline,
        t.x,
        top,
        t.w,
        TextStyle::Caption,
        c(pal.text_muted),
    );
    let title = if p.title.trim().is_empty() {
        UNTITLED
    } else {
        p.title
    };
    draw_styled_ellipsized(title, t.x, top + over, t.w, TextStyle::H1, c(pal.text));
    out.undo |= icon_tip("undo", lay.undo, Icon::Undo, "Undo", p.can_undo);
    out.redo |= icon_tip("redo", lay.redo, Icon::Redo, "Redo", p.can_redo);
    let (label, icon) = if p.playing {
        ("Pause", Icon::Pause)
    } else {
        ("Play", Icon::Play)
    };
    let play = ButtonProps {
        enabled: p.can_play || p.playing,
        ..props(label, ButtonKind::Secondary, ButtonSize::Large, Some(icon))
    };
    out.play |= button(id("play"), lay.play, &play).clicked;
    out.save |= button(
        id("save"),
        lay.save,
        &props("Save", ButtonKind::Primary, ButtonSize::Large, None),
    )
    .clicked;
}

fn toolbar(overlays: &mut Overlays, p: &EditProps, lay: &EditorLayout, out: &mut EditOutcome) {
    let pal = theme();
    crate::ui::kit::display::paint_card(lay.toolbar, true);

    let shown = match p.hand {
        Some(Hand::Left) => Some(0),
        Some(Hand::Right) => Some(1),
        None => None,
    };
    if let Some(k) = segmented_fit_pick(
        id("hand"),
        lay.hand,
        &HAND_LABELS,
        shown,
        false,
        p.has_selection,
    ) {
        out.set_hand = Some(if k == 0 { Hand::Left } else { Hand::Right });
    }
    out.delete |= icon_tip("delete", lay.trash, Icon::Trash, "Delete", p.has_selection);

    let at = Grid::ALL.iter().position(|g| *g == p.grid).unwrap_or(1);
    let marked: Vec<bool> = (0..GRID_LABELS.len()).map(|i| i == at).collect();
    if let Some(FilterPick::Pick(k)) = filter_select(
        id("quantize"),
        lay.quantize,
        "Quantize",
        GRID_LABELS[at],
        false,
        &GRID_LABELS,
        &marked,
        false,
        FilterLook::Full,
        overlays,
        true,
    ) {
        out.quantize = Grid::ALL.get(k).copied();
    }

    let mut snap = p.snap;
    if toggle(id("snap"), lay.snap, &mut snap, "Snap", true).clicked {
        out.snap = Some(snap);
    }

    let mut bpm = p.bpm.round() as i32;
    let step = if crate::gfx::shift_down() { 10 } else { 1 };
    if stepper(
        id("tempo"),
        lay.tempo,
        &mut bpm,
        MIN_BPM as i32..=MAX_BPM as i32,
        step,
        |v| format!("{v} BPM"),
        true,
    )
    .clicked
    {
        out.tempo = Some(bpm as f32);
    }

    let mut sel = Metre::ALL.iter().position(|m| *m == p.metre).unwrap_or(0);
    if segmented_fit(id("metre"), lay.metre, &METRE_LABELS, &mut sel, false, true).clicked
        && Metre::ALL[sel] != p.metre
    {
        out.metre = Some(Metre::ALL[sel]);
    }

    let s = lay.status;
    let top = s.y + (s.h - TextStyle::Small.spec().line_height) / 2.0;
    let shown = crate::gfx::ellipsize(p.status, TextStyle::Small, s.w);
    let x = if lay.two_rows {
        s.x
    } else {
        s.right() - text_width(&shown, TextStyle::Small)
    };
    draw_styled(&shown, x, top, TextStyle::Small, c(pal.text_muted));
}

fn legend(lay: &EditorLayout) {
    let pal = theme();
    let l = legend_layout(lay.legend, cfg!(target_os = "macos"));
    for ((x, y), label, tone, hand) in [
        (l.right_hand, "Right hand", ChipTone::Accent, Hand::Right),
        (l.left_hand, "Left hand", ChipTone::Info, Hand::Left),
    ] {
        let r = chip((x, y), label, tone, true);
        // The dot is the colour the hand's notes have in the roll, in every theme.
        draw_circle(r.x + 14.0 + 4.0, r.y + r.h / 2.0, 4.5, c(hand_color(hand)));
    }
    let mid = lay.legend.y + lay.legend.h / 2.0;
    draw_line(
        l.divider_x,
        mid - 12.0,
        l.divider_x,
        mid + 12.0,
        1.0,
        c(pal.border),
    );
    let line = TextStyle::Caption.spec().line_height;
    for h in &l.hints {
        for (key, r) in &h.keys {
            kbd((r.x, r.y), key);
        }
        if let Some(x) = h.plus {
            draw_styled(
                "+",
                x,
                mid - line / 2.0,
                TextStyle::Caption,
                c(pal.text_muted),
            );
        }
        draw_styled(
            &h.label.0,
            h.label.1,
            mid - line / 2.0,
            TextStyle::Caption,
            c(pal.text_muted),
        );
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use course_model::smf::LessonNote;
    use neothesia_core::design::studio::{DARK, ThemeKind};

    use super::*;
    use crate::scene::create::piano_roll::{KEY_W, PianoRoll, RULER_H};
    use crate::ui::kit::input::FrameInput;
    use crate::ui::kit::testing::{frame, press, release};

    pub(crate) fn content(window: f32) -> Rect {
        let side = if window >= 1600.0 {
            size::SIDEBAR
        } else {
            size::SIDEBAR_RAIL
        };
        Rect::new(side, 0.0, window - side, crate::gfx::VIRTUAL_H)
    }

    /// Run `f` as two frames of a headless kit page in `kind`; the shapes of the last frame.
    pub(crate) fn headless(
        window: f32,
        kind: ThemeKind,
        mut f: impl FnMut(),
    ) -> Vec<egui::epaint::ClippedShape> {
        use crate::gfx;
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut shapes = Vec::new();
        for _ in 0..2 {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(window, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = crate::ui::theme::with_theme(kind, || {
                ctx.run_ui(raw, |egui_ui| {
                    gfx::begin_frame(egui_ui.ctx());
                    gfx::set_virtual_camera(window);
                    crate::ui::kit::begin_frame_with(FrameInput::default());
                    f();
                    crate::ui::kit::end_frame();
                    gfx::end_frame();
                })
            });
            out.textures_delta.clear();
            shapes = out.shapes;
        }
        crate::ui::kit::reset();
        shapes
    }

    fn note(hand: Hand, pitch: u8, start: f32, len: f32) -> LessonNote {
        LessonNote {
            hand,
            pitch,
            start_beats: start,
            len_beats: len,
            velocity: 90,
        }
    }

    fn doc_with_selection(hands: &[Hand], selected: &[usize]) -> EditDoc {
        EditDoc {
            notes: hands
                .iter()
                .enumerate()
                .map(|(i, h)| note(*h, 60 + i as u8, i as f32, 1.0))
                .collect(),
            selection: selected.iter().copied().collect(),
            ..EditDoc::default()
        }
    }

    fn base<'a>(status: &'a str, overline: &'a str, title: &'a str) -> EditProps<'a> {
        EditProps {
            overline,
            title,
            can_undo: true,
            can_redo: true,
            playing: false,
            can_play: true,
            hand: None,
            has_selection: true,
            grid: Grid::Eighth,
            snap: true,
            bpm: 100.0,
            metre: Metre::FourFour,
            status,
        }
    }

    /// Draw the page for one frame at `window` with `input`.
    fn run(ui: &mut Overlays, p: &EditProps, window: f32, input: FrameInput) -> EditOutcome {
        let lay = editor_layout(content(window), p.status);
        let mut out = EditOutcome::default();
        frame(input, || out = draw(ui, p, &lay));
        out
    }

    fn click_at(p: &EditProps, window: f32, pick: impl Fn(&EditorLayout) -> Rect) -> EditOutcome {
        crate::ui::kit::reset();
        let lay = editor_layout(content(window), p.status);
        let r = pick(&lay);
        let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let mut ui = Overlays::default();
        run(&mut ui, p, window, FrameInput::default());
        run(&mut ui, p, window, press(x, y));
        let out = run(&mut ui, p, window, release(x, y));
        crate::ui::kit::reset();
        out
    }

    fn status() -> String {
        "Notes 54 \u{b7} Start bar 1 \u{b7} End: last note".to_string()
    }

    #[test]
    fn the_roll_follows_the_content_rect_at_1920_and_1440() {
        for window in [1920.0_f32, 1440.0] {
            let content = content(window);
            let lay = editor_layout(content, &status());
            let mut roll = PianoRoll::new(Grid::Eighth);
            roll.set_rect(lay.roll);
            let v = roll.view;
            assert_eq!(
                (v.x - KEY_W, v.y - RULER_H),
                (lay.roll.x, lay.roll.y),
                "at {window}"
            );
            assert_eq!(
                (v.w + KEY_W, v.h + RULER_H),
                (lay.roll.w, lay.roll.h),
                "at {window}"
            );
            assert_eq!(roll.card(), lay.roll);
            // The page keeps its margins and the parts stack without touching.
            assert_eq!(lay.roll.x, content.x + space::PAGE_X);
            assert_eq!(lay.roll.right(), content.right() - space::PAGE_X);
            assert!(
                lay.toolbar.bottom() < lay.roll.y && lay.roll.bottom() < lay.legend.y,
                "at {window}"
            );
            assert!(lay.legend.bottom() <= content.bottom(), "at {window}");
            assert!(
                lay.roll.h > 500.0,
                "the roll keeps room to edit at {window}: {}",
                lay.roll.h
            );
            // Zoom and scroll survive a resize.
            roll.view.px_per_beat = 120.0;
            roll.view.scroll_beats = 3.0;
            roll.set_rect(content_card(window));
            assert_eq!(
                (roll.view.px_per_beat, roll.view.scroll_beats),
                (120.0, 3.0)
            );
        }
    }

    fn content_card(window: f32) -> Rect {
        editor_layout(content(window), &status()).roll
    }

    #[test]
    fn the_toolbar_fits_one_row_wide_and_two_on_the_rail_without_overlaps() {
        let wide = editor_layout(content(1920.0), &status());
        assert!(!wide.two_rows, "status fits beside the controls at 1920");
        for lay in [wide.clone(), editor_layout(content(1440.0), &status())] {
            let items = [
                lay.hand,
                lay.trash,
                lay.quantize,
                lay.snap,
                lay.tempo,
                lay.metre,
            ];
            for w in items.windows(2) {
                assert!(w[0].right() <= w[1].x, "{:?} overlaps {:?}", w[0], w[1]);
            }
            let last = items[items.len() - 1];
            assert!(last.right() <= lay.toolbar.right() - TOOL_PAD);
            if !lay.two_rows {
                assert!(
                    lay.status.x >= last.right(),
                    "the status stays right of the controls"
                );
            } else {
                assert!(
                    lay.status.y >= last.bottom(),
                    "the status drops under the controls"
                );
            }
            assert!(
                lay.status.right() <= lay.toolbar.right()
                    && lay.status.bottom() <= lay.toolbar.bottom()
            );
            // The top bar: back, title, undo, redo, play, save in order inside the page.
            assert!(lay.back.right() <= lay.title.x && lay.title.right() <= lay.undo.x);
            assert!(
                lay.undo.right() <= lay.redo.x
                    && lay.redo.right() <= lay.play.x
                    && lay.play.right() <= lay.save.x
            );
        }
        // A long status takes the second row even wide.
        assert!(editor_layout(content(1920.0), &"x".repeat(80)).two_rows);
    }

    #[test]
    fn the_toolbar_controls_stay_inside_the_card_at_every_text_size() {
        use neothesia_core::design::studio::with_text_scale;
        let metre_pick = |lay: &EditorLayout| {
            crate::ui::kit::segmented::segmented_fit_rects(lay.metre, &METRE_LABELS, false)[3]
        };
        for pct in [100, 115, 130] {
            with_text_scale(pct, || {
                for window in [1920.0_f32, 1440.0] {
                    for st in [status(), "x".repeat(80)] {
                        let lay = editor_layout(content(window), &st);
                        let here = format!("{pct}% at {window}");
                        let items = [
                            ("hand", lay.hand),
                            ("trash", lay.trash),
                            ("quantize", lay.quantize),
                            ("snap", lay.snap),
                            ("tempo", lay.tempo),
                            ("metre", lay.metre),
                            ("status", lay.status),
                        ];
                        for (name, r) in items {
                            assert!(
                                r.x >= lay.toolbar.x + TOOL_PAD - 0.5
                                    && r.right() <= lay.toolbar.right() - TOOL_PAD + 0.5,
                                "{name} {r:?} leaves the card {:?} at {here}",
                                lay.toolbar
                            );
                            assert!(
                                r.y >= lay.toolbar.y && r.bottom() <= lay.toolbar.bottom(),
                                "{name} {r:?} leaves the card {:?} at {here}",
                                lay.toolbar
                            );
                        }
                        for (i, (an, a)) in items.iter().enumerate() {
                            for (bn, b) in &items[i + 1..] {
                                let apart = a.right() <= b.x + 0.5
                                    || b.right() <= a.x + 0.5
                                    || a.bottom() <= b.y + 0.5
                                    || b.bottom() <= a.y + 0.5;
                                assert!(apart, "{an} {a:?} overlaps {bn} {b:?} at {here}");
                            }
                        }
                        let widest = ["40 BPM", "240 BPM"]
                            .iter()
                            .map(|v| text_width(v, TextStyle::BodyStrong))
                            .fold(0.0, f32::max);
                        assert!(
                            lay.tempo.w - 2.0 * lay.tempo.h >= widest,
                            "the tempo shows 240 BPM in full at {here}"
                        );
                        // A click on 6/8 reaches it wherever the metre sits.
                        let p = base(&st, "Create", "Ode to Joy");
                        assert_eq!(
                            click_at(&p, window, metre_pick).metre,
                            Some(Metre::SixEight),
                            "at {here}"
                        );
                    }
                }
            });
        }
    }

    #[test]
    fn the_hand_control_reflects_the_selection() {
        let l = Hand::Left;
        let r = Hand::Right;
        assert_eq!(
            selection_hand(&doc_with_selection(&[l, r], &[])),
            None,
            "nothing selected"
        );
        assert_eq!(
            selection_hand(&doc_with_selection(&[l, r], &[0, 1])),
            None,
            "mixed"
        );
        assert_eq!(
            selection_hand(&doc_with_selection(&[l, r, r], &[0])),
            Some(Hand::Left)
        );
        assert_eq!(
            selection_hand(&doc_with_selection(&[l, r, r], &[1, 2])),
            Some(Hand::Right)
        );
        assert_eq!(
            selection_hand(&doc_with_selection(&[l], &[7])),
            None,
            "a stale index selects nothing"
        );

        // A click on a hand reports it, also the one already shown.
        let st = status();
        let left = EditProps {
            hand: Some(Hand::Left),
            ..base(&st, "Create", "Ode to Joy")
        };
        let segs = crate::ui::kit::segmented::segmented_fit_rects(
            editor_layout(content(1920.0), &st).hand,
            &HAND_LABELS,
            false,
        );
        let by = |i: usize| {
            move |lay: &EditorLayout| {
                crate::ui::kit::segmented::segmented_fit_rects(lay.hand, &HAND_LABELS, false)[i]
            }
        };
        assert_eq!(segs.len(), 2);
        assert_eq!(click_at(&left, 1920.0, by(1)).set_hand, Some(Hand::Right));
        assert_eq!(click_at(&left, 1920.0, by(0)).set_hand, Some(Hand::Left));
        // With nothing selected the control is off.
        let none = EditProps {
            has_selection: false,
            ..base(&st, "Create", "Ode to Joy")
        };
        assert_eq!(click_at(&none, 1920.0, by(1)).set_hand, None);
    }

    #[test]
    fn undo_and_redo_are_off_with_nothing_to_undo_or_redo() {
        let st = status();
        let empty = EditProps {
            can_undo: false,
            can_redo: false,
            ..base(&st, "Create", "")
        };
        assert!(
            !click_at(&empty, 1920.0, |l| l.undo).undo,
            "Undo at an empty history"
        );
        assert!(!click_at(&empty, 1920.0, |l| l.redo).redo);
        let some = base(&st, "Create", "");
        assert!(click_at(&some, 1920.0, |l| l.undo).undo);
        assert!(click_at(&some, 1920.0, |l| l.redo).redo);
    }

    #[test]
    fn every_control_reports_what_it_was_asked_to_do() {
        let st = status();
        let p = base(&st, "Create", "Ode to Joy");
        assert!(click_at(&p, 1920.0, |l| l.back).back);
        assert!(click_at(&p, 1920.0, |l| l.play).play);
        assert!(click_at(&p, 1920.0, |l| l.save).save);
        assert!(click_at(&p, 1920.0, |l| l.trash).delete);
        assert_eq!(click_at(&p, 1920.0, |l| l.snap).snap, Some(false));
        let off = EditProps {
            snap: false,
            ..base(&st, "Create", "")
        };
        assert_eq!(click_at(&off, 1920.0, |l| l.snap).snap, Some(true));
        let plus = |l: &EditorLayout| {
            Rect::new(l.tempo.right() - l.tempo.h, l.tempo.y, l.tempo.h, l.tempo.h)
        };
        assert_eq!(click_at(&p, 1920.0, plus).tempo, Some(101.0));
        let m = |i: usize| {
            move |l: &EditorLayout| {
                crate::ui::kit::segmented::segmented_fit_rects(l.metre, &METRE_LABELS, false)[i]
            }
        };
        assert_eq!(click_at(&p, 1920.0, m(3)).metre, Some(Metre::SixEight));
        assert_eq!(
            click_at(&p, 1920.0, m(0)).metre,
            None,
            "the metre already shown is no change"
        );
        // Delete is off without a selection; Play is off without notes.
        let nothing = EditProps {
            has_selection: false,
            can_play: false,
            ..base(&st, "Create", "")
        };
        assert!(!click_at(&nothing, 1920.0, |l| l.trash).delete);
        assert!(!click_at(&nothing, 1920.0, |l| l.play).play);
        // While playing the button stays on to pause.
        let playing = EditProps {
            playing: true,
            can_play: false,
            ..base(&st, "Create", "")
        };
        assert!(click_at(&playing, 1920.0, |l| l.play).play);
    }

    #[test]
    fn quantize_opens_a_menu_of_the_four_grids() {
        crate::ui::kit::reset();
        let st = status();
        let p = base(&st, "Create", "");
        let lay = editor_layout(content(1920.0), &st);
        let (x, y) = (lay.quantize.x + 20.0, lay.quantize.y + lay.quantize.h / 2.0);
        let mut ui = Overlays::default();
        run(&mut ui, &p, 1920.0, FrameInput::default());
        run(&mut ui, &p, 1920.0, press(x, y));
        run(&mut ui, &p, 1920.0, release(x, y));
        assert!(ui.is_open(), "the Quantize menu is open");
        crate::ui::kit::reset();
    }

    #[test]
    fn the_status_and_titles_follow_the_document() {
        let mut doc = doc_with_selection(&[Hand::Right, Hand::Left], &[]);
        assert_eq!(
            status_of(&doc),
            "Notes 2 \u{b7} Start bar 1 \u{b7} End: last note"
        );
        doc.start_marker = 8.0;
        doc.end_marker = Some(32.0);
        assert_eq!(
            status_of(&doc),
            "Notes 2 \u{b7} Start bar 3 \u{b7} End bar 9"
        );
        assert_eq!(UNTITLED, "Untitled take");
        for (m, label) in Metre::ALL.iter().zip(METRE_LABELS) {
            assert_eq!(format!("{}/{}", m.numerator(), m.denominator()), label);
        }
        for (g, label) in Grid::ALL.iter().zip(GRID_LABELS) {
            let beats = g.beats();
            let expect = match label {
                "1/4" => 1.0,
                "1/8" => 0.5,
                "1/16" => 0.25,
                _ => 1.0 / 3.0,
            };
            assert_eq!(beats, expect);
        }
    }

    #[test]
    fn the_legend_names_the_hands_and_the_shortcuts() {
        let mac = legend_hints(true);
        let text: Vec<String> = mac
            .iter()
            .map(|(k, l)| format!("{} {l}", k.join(" + ")))
            .collect();
        assert_eq!(
            text,
            [
                "Space Play",
                "Delete Delete",
                "\u{2318} Z Undo",
                "\u{2318} \u{21e7} Z Redo",
                "\u{2318} + wheel Zoom",
                "\u{21e7} + wheel Scroll time"
            ]
        );
        assert_eq!(legend_hints(false)[2].0, vec!["Ctrl Z".to_string()]);
        let wide = legend_layout(editor_layout(content(1920.0), &status()).legend, true);
        assert_eq!(wide.hints.len(), 6, "all hints fit at 1920");
        let row = editor_layout(content(1440.0), &status()).legend;
        let narrow = legend_layout(row, true);
        assert!(
            narrow.hints.len() >= 4,
            "{} hints at 1440",
            narrow.hints.len()
        );
        for h in wide.hints.iter().chain(&narrow.hints) {
            assert!(h.keys.iter().all(|(_, r)| r.x >= row.x));
        }
        assert!(
            narrow.hints.iter().all(|h| h.right <= row.right()),
            "a hint that does not fit is left out"
        );
        for pair in narrow.hints.windows(2) {
            assert!(pair[0].right < pair[1].keys[0].1.x);
        }
    }

    #[test]
    fn the_roll_stage_is_dark_unless_the_app_is_high_contrast() {
        use crate::scene::create::piano_roll::roll_theme;
        assert_eq!(roll_theme(ThemeKind::Light), ThemeKind::Dark);
        assert_eq!(roll_theme(ThemeKind::Dark), ThemeKind::Dark);
        assert_eq!(roll_theme(ThemeKind::HighContrast), ThemeKind::HighContrast);
    }

    fn first_fill(shapes: &[egui::epaint::ClippedShape]) -> Option<egui::Color32> {
        shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(r) => Some(r.fill),
            _ => None,
        })
    }

    #[test]
    fn the_roll_paints_its_stage_with_dark_tokens_under_a_light_page() {
        let doc = doc_with_selection(&[Hand::Right, Hand::Left, Hand::Right], &[1]);
        let mut roll = PianoRoll::new(Grid::Eighth);
        roll.set_rect(content_card(1920.0));
        let stage = |kind| headless(1920.0, kind, || roll.draw(&doc, None));
        let surface = |p: &neothesia_core::design::studio::Palette| {
            crate::gfx::Color::from(p.surface).to_egui()
        };
        assert_eq!(
            first_fill(&stage(ThemeKind::Light)),
            Some(surface(&DARK)),
            "a Light page, a Dark stage"
        );
        assert_eq!(first_fill(&stage(ThemeKind::Dark)), Some(surface(&DARK)));
        let hc = surface(ThemeKind::HighContrast.palette());
        assert_eq!(first_fill(&stage(ThemeKind::HighContrast)), Some(hc));
        assert_ne!(hc, surface(&DARK));
    }

    #[test]
    fn the_page_and_the_roll_draw_at_1920_and_1440_in_every_theme() {
        let long =
            "A very long take title that goes on and on and on until it cannot fit in the top bar"
                .to_string();
        let st = status();
        let doc = doc_with_selection(&[Hand::Right, Hand::Left, Hand::Right, Hand::Left], &[0, 1]);
        for window in [1920.0_f32, 1440.0] {
            for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
                for (title, selected) in [("", false), (long.as_str(), true)] {
                    let p = EditProps {
                        has_selection: selected,
                        hand: None,
                        ..base(&st, "Create \u{b7} draft saved 8 s ago", title)
                    };
                    let lay = editor_layout(content(window), &st);
                    let mut roll = PianoRoll::new(Grid::Eighth);
                    roll.set_rect(lay.roll);
                    let mut ui = Overlays::default();
                    let shapes = headless(window, kind, || {
                        draw(&mut ui, &p, &lay);
                        roll.draw(&doc, Some(1.5));
                    });
                    assert!(
                        shapes.len() > 60,
                        "{window} {kind:?}: {} shapes",
                        shapes.len()
                    );
                }
            }
        }
    }
}
