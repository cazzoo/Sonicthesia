//! Mic calibration's painting. Pure of `Context`: it reads a [`ViewModel`] and returns the
//! action the player chose, so tests can drive it without the app.

use neothesia_core::design::studio::{TextStyle, radius, size, space};

use super::data::{Action, ActionSpec, CalStep, STEP_NAMES, actions, step_index};
use crate::gfx::{
    KeyCode, draw_circle, draw_rectangle, draw_rounded_rectangle, draw_styled, draw_wrapped,
    ellipsize, text_width, wrap_lines,
};
use crate::mic_calibration::{CLICK_COUNT, CalibrationResult, SILENCE_SECS};
use crate::scene::settings::data::{meter_level, signed_db};
use crate::ui::kit::button::{
    ButtonKind, ButtonProps, ButtonSize, button, button_width, with_alpha,
};
use crate::ui::kit::display::{
    ChipTone, KBD_H, card_section, kbd, kbd_width, keys_highlight, level_meter, tone_color,
    tone_fill,
};
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::progress::{progress_bar, spinner};
use crate::ui::kit::settings::{step_strip, step_strip_idle};
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const HEADER_H: f32 = 104.0;
const FOOTER_H: f32 = 72.0;
const COL_MAX_W: f32 = 1120.0;
const COL_TOP: f32 = 96.0;
const STRIP_W: f32 = 380.0;
const BEAT: f32 = 64.0;
const BEAT_GAP: f32 = 28.0;
const WARM_UP: usize = 2;
const TILE: f32 = 64.0;
const KEYS_W: f32 = 520.0;
const KEYS_H: f32 = 120.0;
const METER_H: f32 = 26.0;
const METER_W: f32 = 340.0;
const CARD_CHROME: f32 = 28.0 + 36.0 + 28.0;
const BODY_W: f32 = 820.0;
const KEY_COUNT: usize = 14;
/// The white key of C4 on a keyboard that starts on C3.
const C4_KEY: usize = 7;
const HEADPHONES_HELP: &str =
    "Headphones help: the microphone then hears your piano, not the clicks.";

/// What the screen shows this frame.
pub struct ViewModel<'a> {
    pub step: &'a CalStep,
    /// The input device's name, in the top bar.
    pub input: &'a str,
    pub level_db: f32,
}

/// What `draw` produced: the player's choice, and where the step's buttons are.
pub struct Drawn {
    pub action: Option<Action>,
    pub buttons: Vec<(Action, Rect)>,
}

fn id(name: &str) -> WidgetId {
    WidgetId::new("mic_calibration").with(name)
}

/// Draw the whole screen inside `canvas`.
pub fn draw(vm: &ViewModel, canvas: Rect) -> Drawn {
    let (head, rest) = canvas.split_top(HEADER_H);
    let (foot, body) = rest.split_bottom(FOOTER_H);
    let mut out = Drawn {
        action: header(vm, head),
        buttons: Vec::new(),
    };
    let col_w = (body.w - 2.0 * space::PAGE_X).clamp(0.0, COL_MAX_W);
    let col = Rect::new(
        body.x + (body.w - col_w) / 2.0,
        body.y + COL_TOP,
        col_w,
        (body.h - COL_TOP).max(0.0),
    );
    let acted = steps(vm, body, col, &mut out);
    out.action = acted.or(out.action.take());
    footer(foot);
    if focus::consume_unclaimed(KeyCode::Escape) {
        out.action = Some(Action::Cancel);
    }
    out
}

// ---------------------------------------------------------------- top bar and footer

fn header(vm: &ViewModel, row: Rect) -> Option<Action> {
    let p = theme();
    draw_rectangle(row.x, row.bottom() - 1.0, row.w, 1.0, c(p.border));
    let cancel = ButtonProps {
        label: "Cancel",
        kind: ButtonKind::Secondary,
        size: ButtonSize::Large,
        icon: Some(Icon::Close),
        ..ButtonProps::default()
    };
    let rect = Rect::new(
        row.x + space::PAGE_X,
        row.y + (row.h - size::CONTROL_PRIMARY) / 2.0,
        button_width(&cancel),
        size::CONTROL_PRIMARY,
    );
    let cancelled = button(id("cancel"), rect, &cancel)
        .clicked
        .then_some(Action::Cancel);

    // The title and the input, centred between the Cancel button and the strip.
    let reserve = space::PAGE_X + STRIP_W + space::S24;
    let mid_w = (row.w - 2.0 * reserve).max(0.0);
    let (title_h, cap_h) = (
        TextStyle::H2.spec().line_height,
        TextStyle::Caption.spec().line_height,
    );
    let top = row.y + (row.h - title_h - 2.0 - cap_h) / 2.0;
    let centred = |text: &str, style: TextStyle, y: f32, ink| {
        let text = ellipsize(text, style, mid_w);
        let x = row.x + (row.w - text_width(&text, style)) / 2.0;
        draw_styled(&text, x, y, style, ink);
    };
    centred("Calibrate microphone", TextStyle::H2, top, c(p.text));
    centred(
        &format!("Settings \u{b7} Devices \u{b7} {}", vm.input),
        TextStyle::Caption,
        top + title_h + 2.0,
        c(p.text_muted),
    );

    // The strip and its caption, right-aligned.
    let strip_h = 8.0;
    let y = row.y + (row.h - strip_h - 8.0 - cap_h) / 2.0;
    let strip = Rect::new(row.right() - space::PAGE_X - STRIP_W, y, STRIP_W, strip_h);
    match step_index(vm.step) {
        Some(i) => {
            step_strip(strip, i, STEP_NAMES.len());
            let text = format!(
                "Step {} of {} \u{b7} {}",
                i + 1,
                STEP_NAMES.len(),
                STEP_NAMES[i]
            );
            let x = strip.right() - text_width(&text, TextStyle::Caption);
            draw_styled(
                &text,
                x,
                y + strip_h + 8.0,
                TextStyle::Caption,
                c(p.text_muted),
            );
        }
        None => step_strip_idle(strip, STEP_NAMES.len()),
    }
    cancelled
}

fn footer(row: Rect) {
    let p = theme();
    let text = "cancels. Nothing is saved until you accept the result.";
    let w = kbd_width("Esc") + space::S8 + text_width(text, TextStyle::Small);
    let x = row.x + (row.w - w) / 2.0;
    kbd((x, row.y + (row.h - KBD_H) / 2.0), "Esc");
    let lh = TextStyle::Small.spec().line_height;
    draw_styled(
        text,
        x + kbd_width("Esc") + space::S8,
        row.y + (row.h - lh) / 2.0,
        TextStyle::Small,
        c(p.text_muted),
    );
}

// ---------------------------------------------------------------- shared blocks

fn text_h(text: &str, style: TextStyle, w: f32) -> f32 {
    wrap_lines(text, style, w, None).len() as f32 * style.spec().line_height
}

/// The step's eyebrow, big title and optional copy at `y`; returns the y under them.
fn intro(col: Rect, mut y: f32, eyebrow: &str, title: &str, copy: Option<&str>) -> f32 {
    let p = theme();
    draw_styled(eyebrow, col.x, y, TextStyle::Overline, c(p.accent_text));
    y += TextStyle::Overline.spec().line_height + space::S16;
    y += draw_wrapped(
        title,
        col.x,
        y,
        col.w,
        TextStyle::Display,
        c(p.text),
        Some(2),
    ) + space::S16;
    if let Some(copy) = copy {
        y += draw_wrapped(
            copy,
            col.x,
            y,
            col.w.min(BODY_W),
            TextStyle::Body,
            c(p.text_muted),
            None,
        );
    }
    y
}

/// A rounded tile with an icon in a tone's colours.
fn icon_tile(x: f32, y: f32, d: f32, icon: Icon, tone: ChipTone) {
    draw_rounded_rectangle(x, y, d, d, radius::CONTROL, tone_fill(tone));
    draw_icon(icon, x + d / 2.0, y + d / 2.0, d * 0.5, tone_color(tone));
}

/// The microphone tile, the level meter and its reading, on one row of `w` px.
fn meter_row(x: f32, y: f32, w: f32, level_db: f32) {
    let p = theme();
    let db = signed_db(level_db.max(-60.0));
    let db_w = text_width("\u{2212}60 dB", TextStyle::Small);
    let tile = 48.0;
    icon_tile(x, y, tile, Icon::Mic, ChipTone::Accent);
    let mx = x + tile + space::S16;
    let mw = (w - tile - 2.0 * space::S16 - db_w).clamp(0.0, METER_W);
    level_meter(
        Rect::new(mx, y + (tile - METER_H) / 2.0, mw, METER_H),
        meter_level(level_db),
    );
    let lh = TextStyle::Small.spec().line_height;
    draw_styled(
        &db,
        mx + mw + space::S16,
        y + (tile - lh) / 2.0,
        TextStyle::Small,
        c(p.text_muted),
    );
}

/// The Find C4 card: a two-octave keyboard with middle C lit. Returns the height it needs.
fn keys_card(rect: Rect, draw: bool) -> f32 {
    let p = theme();
    let caption = "Middle C, the C nearest the centre of your piano.";
    let inner_w = rect.w - 2.0 * space::CARD_PAD;
    let need = CARD_CHROME + KEYS_H + space::S16 + text_h(caption, TextStyle::Small, inner_w);
    if draw {
        let inner = card_section(Rect::new(rect.x, rect.y, rect.w, rect.h), "Find C4");
        keys_highlight(
            Rect::new(inner.x, inner.y, inner.w, KEYS_H),
            KEY_COUNT,
            C4_KEY,
            "C4",
        );
        draw_wrapped(
            caption,
            inner.x,
            inner.y + KEYS_H + space::S16,
            inner.w,
            TextStyle::Small,
            c(p.text_muted),
            None,
        );
    }
    need
}

/// The Microphone card: the level, an optional hint and the headphones advice. Returns the
/// height it needs.
fn mic_card(rect: Rect, level_db: f32, hint: Option<&str>, headphones: &str, draw: bool) -> f32 {
    let p = theme();
    let inner_w = rect.w - 2.0 * space::CARD_PAD;
    let lead = 20.0 + space::S12;
    let hint_h = hint.map_or(0.0, |h| space::S16 + text_h(h, TextStyle::Small, inner_w));
    let hp_h = text_h(headphones, TextStyle::Small, inner_w - lead).max(20.0);
    let need = CARD_CHROME + 48.0 + hint_h + space::S16 + hp_h;
    if draw {
        let inner = card_section(rect, "Microphone");
        meter_row(inner.x, inner.y, inner.w, level_db);
        if let Some(hint) = hint {
            draw_wrapped(
                hint,
                inner.x,
                inner.y + 48.0 + space::S16,
                inner.w,
                TextStyle::Small,
                c(p.text_muted),
                None,
            );
        }
        let y = inner.bottom() - hp_h;
        draw_icon(
            Icon::Headphones,
            inner.x + 10.0,
            y + TextStyle::Small.spec().line_height / 2.0,
            20.0,
            c(p.text_muted),
        );
        draw_wrapped(
            headphones,
            inner.x + lead,
            y,
            inner.w - lead,
            TextStyle::Small,
            c(p.text_muted),
            None,
        );
    }
    need
}

/// The Find C4 and Microphone cards side by side at `y`; returns the y under them.
fn cards(col: Rect, y: f32, level_db: f32, hint: Option<&str>, headphones: &str) -> f32 {
    let keys_w = (KEYS_W + 2.0 * space::CARD_PAD).min(col.w / 2.0);
    let mic_w = col.w - keys_w - space::CARD_GAP;
    let h = keys_card(Rect::new(col.x, y, keys_w, 0.0), false).max(mic_card(
        Rect::new(col.x + keys_w + space::CARD_GAP, y, mic_w, 0.0),
        level_db,
        hint,
        headphones,
        false,
    ));
    keys_card(Rect::new(col.x, y, keys_w, h), true);
    mic_card(
        Rect::new(col.x + keys_w + space::CARD_GAP, y, mic_w, h),
        level_db,
        hint,
        headphones,
        true,
    );
    y + h
}

/// The step's buttons left to right at `y`, with a 12 px gap.
fn button_row(col: Rect, y: f32, specs: &[ActionSpec], out: &mut Drawn) -> Option<Action> {
    let mut x = col.x;
    let mut chosen = None;
    for spec in specs {
        let large = spec.kind == ButtonKind::Primary;
        let props = ButtonProps {
            label: spec.label,
            kind: spec.kind,
            size: if large {
                ButtonSize::Large
            } else {
                ButtonSize::Medium
            },
            icon: spec.icon,
            enabled: spec.enabled,
            ..ButtonProps::default()
        };
        let (w, h) = (button_width(&props), props.size.height());
        let rect = Rect::new(x, y + (size::CONTROL_PRIMARY - h) / 2.0, w, h);
        if button(id(spec.label), rect, &props).clicked {
            chosen = Some(spec.action.clone());
        }
        out.buttons.push((spec.action.clone(), rect));
        x += w + space::S12;
    }
    chosen
}

// ---------------------------------------------------------------- steps

/// A step that says one thing: a tone tile, the title, and paragraphs under it.
fn message(
    col: Rect,
    mut y: f32,
    eyebrow: &str,
    tile: (Icon, ChipTone),
    title: &str,
    paragraphs: &[(&str, bool)],
) -> f32 {
    let p = theme();
    draw_styled(eyebrow, col.x, y, TextStyle::Overline, c(p.accent_text));
    y += TextStyle::Overline.spec().line_height + space::S24;
    icon_tile(col.x, y, TILE, tile.0, tile.1);
    y += TILE + space::S24;
    y += draw_wrapped(
        title,
        col.x,
        y,
        col.w,
        TextStyle::Display,
        c(p.text),
        Some(2),
    ) + space::S16;
    for (text, muted) in paragraphs {
        let ink = if *muted { c(p.text_muted) } else { c(p.text) };
        y += draw_wrapped(
            text,
            col.x,
            y,
            col.w.min(BODY_W),
            TextStyle::Body,
            ink,
            None,
        ) + space::S8;
    }
    y
}

/// The player's choice from the step's body, if any.
fn steps(vm: &ViewModel, body: Rect, col: Rect, out: &mut Drawn) -> Option<Action> {
    let p = theme();
    let gap = space::S40;
    let eyebrow = |k: usize| format!("Step {} \u{b7} {}", k + 1, STEP_NAMES[k]);
    let list = actions(vm.step);
    match vm.step {
        CalStep::Starting => {
            let cx = body.x + body.w / 2.0;
            let top = body.y + body.h / 2.0 - 120.0;
            spinner(cx, top + TILE / 2.0, TILE, ChipTone::Accent);
            let centred = |text: &str, style: TextStyle, y: f32, ink| {
                draw_styled(text, cx - text_width(text, style) / 2.0, y, style, ink);
            };
            centred(
                "Starting the microphone\u{2026}",
                TextStyle::H1,
                top + TILE + space::S24,
                c(p.text),
            );
            centred(
                "Calibration starts as soon as it is ready.",
                TextStyle::Body,
                top + TILE + space::S24 + TextStyle::H1.spec().line_height + space::S12,
                c(p.text_muted),
            );
            None
        }
        CalStep::Unavailable(reason) => {
            let y = message(
                col,
                col.y,
                "Calibrate microphone",
                (Icon::Mic, ChipTone::Danger),
                "Microphone unavailable",
                &[
                    (reason, false),
                    (
                        "Connect a microphone or pick another input in Devices, then try again.",
                        true,
                    ),
                ],
            );
            button_row(col, y + gap, &list, out)
        }
        CalStep::GetReady { audible: false } => {
            let y = message(
                col,
                col.y,
                &eyebrow(0),
                (Icon::SpeakerOff, ChipTone::Warning),
                "You won\u{2019}t hear the clicks",
                &[(
                    "Sound output is set to No output. Choose Built-in synth or a MIDI output in MIDI settings, then start.",
                    true,
                )],
            );
            button_row(col, y + gap, &list, out)
        }
        CalStep::GetReady { audible: true } => {
            let y = intro(
                col,
                col.y,
                &eyebrow(0),
                "Let\u{2019}s time your microphone",
                Some(
                    "Sonicthesia plays 8 clicks. Play C4 on each one, and it measures how late the microphone hears you.",
                ),
            );
            let y = cards(
                col,
                y + gap,
                vm.level_db,
                None,
                "Use headphones, so the microphone hears your piano and not the clicks.",
            );
            button_row(col, y + gap, &list, out)
        }
        CalStep::Quiet { elapsed } => {
            let y = intro(
                col,
                col.y,
                &eyebrow(1),
                "Stay quiet\u{2026}",
                Some("Listening to the room for 2 seconds, to learn its noise."),
            );
            let y = y + space::S24;
            let elapsed = elapsed.clamp(0.0, SILENCE_SECS);
            progress_bar(
                Rect::new(col.x, y, col.w.min(BODY_W), 6.0),
                (elapsed / SILENCE_SECS) as f32,
                ChipTone::Accent,
                None,
                None,
            );
            let caption = format!("{elapsed:.1} s of {SILENCE_SECS:.0} s");
            draw_styled(
                &caption,
                col.x,
                y + 6.0 + space::S8,
                TextStyle::Caption,
                c(p.text_muted),
            );
            let y = y + 6.0 + space::S8 + TextStyle::Caption.spec().line_height + gap;
            let w = (KEYS_W + 2.0 * space::CARD_PAD).min(col.w);
            let rect = Rect::new(col.x, y, w, 0.0);
            let h = mic_card(rect, vm.level_db, None, HEADPHONES_HELP, false);
            mic_card(
                Rect::new(rect.x, rect.y, rect.w, h),
                vm.level_db,
                None,
                HEADPHONES_HELP,
                true,
            );
            None
        }
        CalStep::Timing { fired } => {
            let y = intro(
                col,
                col.y,
                &eyebrow(2),
                "Play C4 on every click",
                Some(
                    "Eight clicks, one per beat. The first two are a warm-up. Play middle C right on each click.",
                ),
            );
            let y = beats(col, y + space::S24, *fired);
            cards(
                col,
                y + gap,
                vm.level_db,
                Some(
                    "The bar jumps when it hears your note. Nothing moves? Raise Sensitivity in Devices.",
                ),
                HEADPHONES_HELP,
            );
            None
        }
        CalStep::Result(CalibrationResult::Ok {
            latency_ms,
            noise_floor_db,
        }) => {
            let mut y = col.y;
            draw_styled(&eyebrow(3), col.x, y, TextStyle::Overline, c(p.accent_text));
            y += TextStyle::Overline.spec().line_height + space::S24;
            icon_tile(col.x, y, TILE, Icon::Check, ChipTone::Success);
            let lh = TextStyle::Display.spec().line_height;
            draw_styled(
                "All set",
                col.x + TILE + space::S24,
                y + (TILE - lh) / 2.0,
                TextStyle::Display,
                c(p.text),
            );
            y += TILE + space::S32;
            let stats =
                Rect::new(col.x, y, col.w.min(BODY_W), 0.0).columns(&[1.0, 1.0], space::S16);
            let value_h = TextStyle::H1.spec().line_height;
            let label_h = TextStyle::Caption.spec().line_height;
            let h = space::S16 * 2.0 + label_h + value_h;
            for (r, (label, value)) in stats.into_iter().zip([
                ("Delay", format!("{latency_ms:.0} ms")),
                ("Room noise", signed_db(*noise_floor_db)),
            ]) {
                draw_rounded_rectangle(r.x, y, r.w, h, radius::CONTROL, c(p.surface_raised));
                draw_styled(
                    label,
                    r.x + space::S16,
                    y + space::S16,
                    TextStyle::Caption,
                    c(p.text_muted),
                );
                draw_styled(
                    &value,
                    r.x + space::S16,
                    y + space::S16 + label_h,
                    TextStyle::H1,
                    c(p.text),
                );
            }
            y += h + space::S16;
            y += draw_wrapped(
                "Accept to use them when the microphone scores your playing.",
                col.x,
                y,
                col.w.min(BODY_W),
                TextStyle::Body,
                c(p.text_muted),
                None,
            );
            button_row(col, y + gap, &list, out)
        }
        CalStep::Result(failure) => {
            let (title, copy) = match failure {
                CalibrationResult::TooInconsistent => (
                    failure.failure_message().unwrap_or_default(),
                    "Your notes landed too far apart from each other to measure. Play right on each click, not before it.",
                ),
                _ => (
                    failure.failure_message().unwrap_or_default(),
                    "It heard fewer than 5 of the 6 timed clicks. Play C4 firmly, and check the bar moves when you play.",
                ),
            };
            let y = message(
                col,
                col.y,
                &eyebrow(3),
                (Icon::Warning, ChipTone::Warning),
                title,
                &[(copy, true)],
            );
            button_row(col, y + gap, &list, out)
        }
    }
}

const WARM_UP_LABEL: &str = "warm-up";

/// The gap between beats: the label under each warm-up beat keeps S8 from its neighbour.
fn beat_gap() -> f32 {
    BEAT_GAP.max(text_width(WARM_UP_LABEL, TextStyle::Caption) + space::S8 - BEAT)
}

/// The eight beats with their count at `y`; returns the y under them.
fn beats(col: Rect, y: f32, fired: usize) -> f32 {
    let p = theme();
    let cap_h = TextStyle::Caption.spec().line_height;
    let gap = beat_gap();
    for i in 0..CLICK_COUNT {
        let cx = col.x + BEAT / 2.0 + i as f32 * (BEAT + gap);
        let cy = y + BEAT / 2.0;
        if i < fired {
            let (fill, ink) = if i < WARM_UP {
                (p.surface_raised, p.text_muted)
            } else {
                (p.accent, p.on_accent)
            };
            draw_circle(cx, cy, BEAT / 2.0, c(fill));
            draw_icon(Icon::Check, cx, cy, 24.0, c(ink));
        } else if i == fired {
            draw_circle(cx, cy, BEAT / 2.0 + 10.0, with_alpha(c(p.accent), 0.18));
            draw_circle(cx, cy, BEAT / 2.0 + 3.0, c(p.accent));
            draw_circle(cx, cy, BEAT / 2.0, c(p.surface));
            let n = (i + 1).to_string();
            let style = TextStyle::BodyStrong;
            draw_styled(
                &n,
                cx - text_width(&n, style) / 2.0,
                cy - style.spec().line_height / 2.0,
                style,
                c(p.accent_text),
            );
        } else {
            draw_circle(cx, cy, BEAT / 2.0, c(p.border));
            draw_circle(cx, cy, BEAT / 2.0 - 2.0, c(p.surface));
            let n = (i + 1).to_string();
            let style = TextStyle::BodyStrong;
            draw_styled(
                &n,
                cx - text_width(&n, style) / 2.0,
                cy - style.spec().line_height / 2.0,
                style,
                c(p.text_muted),
            );
        }
        if i < WARM_UP {
            let label = WARM_UP_LABEL;
            draw_styled(
                label,
                cx - text_width(label, TextStyle::Caption) / 2.0,
                y + BEAT + space::S8 + 2.0,
                TextStyle::Caption,
                c(p.text_muted),
            );
        }
    }
    // The count: "5 / 8 clicks".
    let x = col.x + CLICK_COUNT as f32 * BEAT + (CLICK_COUNT - 1) as f32 * gap + space::S40;
    let count = fired.min(CLICK_COUNT).to_string();
    let (big, small) = (TextStyle::Display.spec(), TextStyle::H1.spec());
    draw_styled(&count, x, y - 4.0, TextStyle::Display, c(p.text));
    let nx = x + text_width(&count, TextStyle::Display) + space::S8;
    draw_styled(
        &format!("/ {CLICK_COUNT}"),
        nx,
        y - 4.0 + big.line_height - small.line_height - 6.0,
        TextStyle::H1,
        c(p.text_muted),
    );
    draw_styled(
        "clicks",
        x,
        y - 4.0 + big.line_height,
        TextStyle::Small,
        c(p.text_muted),
    );
    y + BEAT + space::S8 + cap_h + space::S8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use neothesia_core::design::studio::ThemeKind;

    fn ok() -> CalibrationResult {
        CalibrationResult::Ok {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        }
    }

    fn every_step() -> Vec<CalStep> {
        vec![
            CalStep::Starting,
            CalStep::Unavailable("no input device".into()),
            CalStep::GetReady { audible: true },
            CalStep::GetReady { audible: false },
            CalStep::Quiet { elapsed: 1.2 },
            CalStep::Timing { fired: 0 },
            CalStep::Timing { fired: 5 },
            CalStep::Timing { fired: 8 },
            CalStep::Result(ok()),
            CalStep::Result(CalibrationResult::NoNotes),
            CalStep::Result(CalibrationResult::TooInconsistent),
        ]
    }

    /// Runs `inputs` as consecutive kit frames on `step` at `w` wide, and returns what each drew.
    fn run(step: &CalStep, w: f32, inputs: Vec<FrameInput>) -> Vec<Drawn> {
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let vm = ViewModel {
            step,
            input: "System default",
            level_db: -14.0,
        };
        let mut drawn = Vec::new();
        // The first pass only loads fonts.
        for input in std::iter::once(FrameInput::default()).chain(inputs) {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(w, gfx::VIRTUAL_H),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| {
                gfx::begin_frame(ui.ctx());
                gfx::set_virtual_camera(w);
                kit::begin_frame_with(input.clone());
                drawn.push(draw(&vm, Rect::new(0.0, 0.0, w, gfx::VIRTUAL_H)));
                kit::end_frame();
                gfx::end_frame();
            });
            out.textures_delta.clear();
        }
        drawn.remove(0);
        drawn
    }

    #[test]
    fn every_step_draws_in_every_theme_at_both_widths() {
        for kind in [ThemeKind::Dark, ThemeKind::Light, ThemeKind::HighContrast] {
            for w in [1920.0, 1440.0] {
                for step in every_step() {
                    kit::reset();
                    let drawn = crate::ui::theme::with_theme(kind, || {
                        run(&step, w, vec![FrameInput::default()])
                    });
                    assert!(
                        drawn[0].action.is_none(),
                        "{step:?} in {kind:?} at {w} acted by itself"
                    );
                    // Every button of the step is on screen.
                    for (action, rect) in &drawn[0].buttons {
                        assert!(
                            rect.x >= 0.0
                                && rect.right() <= w
                                && rect.y >= 0.0
                                && rect.bottom() <= gfx::VIRTUAL_H,
                            "{action:?} of {step:?} at {w}: {rect:?}"
                        );
                    }
                    assert_eq!(drawn[0].buttons.len(), actions(&step).len(), "{step:?}");
                }
            }
        }
        kit::reset();
    }

    #[test]
    fn escape_cancels_at_every_step() {
        for step in every_step() {
            kit::reset();
            let drawn = run(&step, 1920.0, vec![kit::testing::keys(&[KeyCode::Escape])]);
            assert_eq!(drawn[0].action, Some(Action::Cancel), "{step:?}");
        }
        kit::reset();
    }

    /// The action of clicking the button of `which` on `step`, if it fires.
    fn click(step: &CalStep, which: &Action) -> Option<Action> {
        kit::reset();
        let rect = run(step, 1920.0, vec![FrameInput::default()])[0]
            .buttons
            .iter()
            .find(|(a, _)| a == which)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("no {which:?} on {step:?}"));
        kit::reset();
        let (x, y) = (rect.x + rect.w / 2.0, rect.y + rect.h / 2.0);
        let frames = vec![
            FrameInput::default(),
            kit::testing::at(x, y),
            kit::testing::press(x, y),
            kit::testing::release(x, y),
        ];
        let action = run(step, 1920.0, frames).into_iter().find_map(|d| d.action);
        kit::reset();
        action
    }

    #[test]
    fn start_fires_only_when_the_clicks_are_audible() {
        assert_eq!(
            click(&CalStep::GetReady { audible: true }, &Action::Start),
            Some(Action::Start)
        );
        assert_eq!(
            click(&CalStep::GetReady { audible: false }, &Action::Start),
            None
        );
        assert_eq!(
            click(
                &CalStep::GetReady { audible: false },
                &Action::OpenMidiSettings
            ),
            Some(Action::OpenMidiSettings)
        );
    }

    #[test]
    fn a_result_buttons_retry_and_accept() {
        let accept = Action::Accept {
            latency_ms: 38.0,
            noise_floor_db: -52.0,
        };
        assert_eq!(
            click(&CalStep::Result(ok()), &Action::Retry),
            Some(Action::Retry)
        );
        assert_eq!(click(&CalStep::Result(ok()), &accept), Some(accept));
        assert_eq!(
            click(&CalStep::Unavailable("x".into()), &Action::Cancel),
            Some(Action::Cancel)
        );
    }
    /// The page drawn offscreen at 1920 wide, with the full-screen page colour behind it.
    /// At every text size the two "warm-up" labels keep a gap apart, and no text is cut or overlaps.
    #[test]
    fn beat_labels_keep_apart_and_no_text_is_cut_at_any_text_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for w in [1920.0, 1440.0] {
                for step in every_step() {
                    let vm = ViewModel {
                        step: &step,
                        input: "System default",
                        level_db: -14.0,
                    };
                    let texts = drawn_at_scale(pct, || {
                        draw(&vm, Rect::new(0.0, 0.0, w, gfx::VIRTUAL_H));
                    });
                    let state = format!("{step:?} at {pct}% and {w}");
                    for p in texts_cut(&texts, &[])
                        .into_iter()
                        .chain(texts_overlapping(&texts))
                    {
                        problems.push(format!("{state}: {p}"));
                    }
                    let labels: Vec<_> = texts.iter().filter(|t| t.text == "warm-up").collect();
                    if let [a, b] = labels[..] {
                        if b.x - (a.x + a.w) < space::S8 - 0.5 {
                            problems.push(format!(
                                "{state}: the warm-up labels are {:.1} apart",
                                b.x - (a.x + a.w)
                            ));
                        }
                    }
                }
            }
        }
        assert_no_problems("Mic calibration", problems);
    }

    fn render_png(step: &CalStep, level_db: f32, kind: ThemeKind) -> image::RgbaImage {
        kit::reset();
        crate::ui::theme::set_reduce_motion(true);
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|ui| {
                    let ctx = ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(gfx::VIRTUAL_W);
                    kit::begin_frame_with(FrameInput::default());
                    let bg: gfx::Color = theme().bg.into();
                    gfx::draw_rectangle(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H, bg);
                    let vm = ViewModel {
                        step,
                        input: "System default",
                        level_db,
                    };
                    draw(&vm, Rect::new(0.0, 0.0, gfx::VIRTUAL_W, gfx::VIRTUAL_H));
                    kit::end_frame();
                    gfx::end_frame();
                });
            harness.run();
            harness.render().expect("offscreen render")
        });
        crate::ui::theme::set_reduce_motion(false);
        kit::reset();
        image
    }

    /// `MIC_PNG_DIR=$PWD/design/studio-stage/5 cargo test -p neothesia write_mic_pngs -- --ignored`
    /// (an absolute path: tests run inside `neothesia/`).
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_mic_pngs() {
        let out = std::env::var_os("MIC_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set MIC_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let shots = [
            (
                "mic-timing-dark.png",
                CalStep::Timing { fired: 5 },
                -14.0,
                ThemeKind::Dark,
            ),
            (
                "mic-get-ready-light.png",
                CalStep::GetReady { audible: true },
                -34.0,
                ThemeKind::Light,
            ),
            (
                "mic-result-light.png",
                CalStep::Result(ok()),
                -52.0,
                ThemeKind::Light,
            ),
            (
                "mic-no-output-light.png",
                CalStep::GetReady { audible: false },
                -34.0,
                ThemeKind::Light,
            ),
            (
                "mic-unavailable-light.png",
                CalStep::Unavailable("no input device".into()),
                -60.0,
                ThemeKind::Light,
            ),
        ];
        for (name, step, level, kind) in shots {
            render_png(&step, level, kind).save(out.join(name)).unwrap();
        }
    }
}
