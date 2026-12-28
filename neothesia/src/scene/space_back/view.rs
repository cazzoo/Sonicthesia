//! Drawing of "Get your space back". Pure of `Context`, so tests drive it headless.

use neothesia_core::design::studio::{TextStyle, size, space};

use super::data::{Arrived, KEY_UNSAVED, Mark, Problem, retry_line, rows};
use crate::gfx::{KeyCode, draw_styled, draw_wrapped, text_width, wrap_lines};
use crate::ui::kit::button::{ButtonKind, ButtonProps, ButtonSize, button, button_width};
use crate::ui::kit::containers::scroll_area_on;
use crate::ui::kit::display::paint_card;
use crate::ui::kit::icon::{Icon, draw_icon};
use crate::ui::kit::settings::{SettingRow, setting_row, setting_row_control, setting_row_height};
use crate::ui::kit::text_input::{CODE_FIELD_H, TextInput, code_field, text_field};
use crate::ui::kit::{WidgetId, focus};
use crate::ui::layout::Rect;
use crate::ui::theme::{c, theme};

const COLUMN_W: f32 = 800.0;
const TOP: f32 = 44.0;
const PAD: f32 = 28.0;
const GAP: f32 = 20.0;
const ROW_GAP: f32 = 10.0;
const CHECK: f32 = 20.0;
const CODE_CHARS: usize = 9;
const RECOVERY_CHARS: usize = 60;

const HOW: &str = "On your other computer, open Settings, Community, then \u{201c}Link a \
                   device\u{201d}. Type the code it shows.";
const HOW_RECOVERY: &str = "Type the recovery code you kept when you made your account.";
const CHOSEN_HERE: &str = "Keyboard, sound and song folders are chosen on each computer, \
                           because they are different everywhere.";

fn id(name: &'static str) -> WidgetId {
    WidgetId::new("space_back").with(name)
}

/// What the page keeps between frames.
pub struct Ui {
    /// The recovery code field shows instead of the link code's.
    pub recovery: bool,
    pub link: TextInput,
    pub key: TextInput,
    /// Put the focus on the field at the next frame.
    focus_field: bool,
    /// The height the page took last frame: how far it scrolls.
    content_h: f32,
}

impl Default for Ui {
    fn default() -> Self {
        Self {
            recovery: false,
            link: TextInput::new(CODE_CHARS, "XXXX-XXXX"),
            key: TextInput::new(RECOVERY_CHARS, "Recovery code"),
            focus_field: true,
            content_h: 0.0,
        }
    }
}

impl Ui {
    /// The typed code, trimmed.
    pub fn code_text(&self) -> String {
        let field = if self.recovery { &self.key } else { &self.link };
        field.text.trim().to_string()
    }

    pub fn switch_field(&mut self) {
        self.recovery = !self.recovery;
        self.focus_field = true;
    }
}

pub enum Stage {
    /// This profile has an account already, under this nickname.
    HasAccount(String),
    Ask {
        claiming: bool,
        problem: Option<Problem>,
    },
    Done(Arrived),
}

pub struct ViewModel {
    pub first_run: bool,
    pub stage: Stage,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Claim,
    SwitchField,
    Retry,
    Back,
    StartFresh,
    OpenSettings,
    SetUpKeyboard,
    Done,
}

fn props(label: &'static str, kind: ButtonKind, size: ButtonSize) -> ButtonProps<'static> {
    ButtonProps {
        label,
        kind,
        size,
        ..Default::default()
    }
}

/// Draws text, or only measures it: the height it takes.
fn text(s: &str, x: f32, y: f32, w: f32, style: TextStyle, color: crate::gfx::Color) -> f32 {
    draw_wrapped(s, x, y, w, style, color, None)
}

fn text_h(s: &str, w: f32, style: TextStyle) -> f32 {
    wrap_lines(s, style, w, None).len() as f32 * style.spec().line_height
}

fn title_row<'a>(title: &'a str, help: &'a str, control_w: f32) -> SettingRow<'a> {
    SettingRow {
        title,
        help: Some(help),
        control_w,
        first: true,
        ..Default::default()
    }
}

/// A row in its own raised card, with a button at the right.
fn card_row(
    name: &'static str,
    x: f32,
    y: f32,
    w: f32,
    title: &str,
    help: &str,
    button_props: &ButtonProps,
) -> (f32, bool) {
    let row = title_row(title, help, button_width(button_props));
    let inner_w = w - 2.0 * space::S20;
    let h = setting_row_height(&row, inner_w);
    let card = Rect::new(x, y, w, h);
    paint_card(card, true);
    let inner = Rect::new(x + space::S20, y, inner_w, h);
    setting_row(id(name), inner, &row);
    let slot = setting_row_control(inner, &row);
    let bh = button_props.size.height();
    let rect = Rect::new(
        slot.right() - button_width(button_props),
        slot.y + (slot.h - bh) / 2.0,
        button_width(button_props),
        bh,
    );
    (
        h,
        button(id(name).with("button"), rect, button_props).clicked,
    )
}

fn ask_card_h(ui: &Ui, claiming: bool, problem: Option<&Problem>, inner: f32) -> f32 {
    let how = if ui.recovery { HOW_RECOVERY } else { HOW };
    let field = if ui.recovery {
        ButtonSize::Large.height()
    } else {
        CODE_FIELD_H
    };
    let error = problem.map_or(0.0, |p| {
        text_h(&p.message, inner, TextStyle::Small) + space::S8
    });
    let switch = switch_row(ui, claiming);
    PAD + TextStyle::H2.spec().line_height
        + GAP
        + text_h(how, inner, TextStyle::Body)
        + GAP
        + TextStyle::BodyStrong.spec().line_height
        + space::S8
        + field
        + error
        + GAP
        + ButtonSize::Large.height()
        + GAP
        + setting_row_height(&switch, inner)
        + PAD / 2.0
}

fn switch_props(recovery: bool, enabled: bool) -> ButtonProps<'static> {
    ButtonProps {
        enabled,
        ..props(
            if recovery {
                "Use link code"
            } else {
                "Use recovery code"
            },
            ButtonKind::Secondary,
            ButtonSize::Medium,
        )
    }
}

fn switch_row(ui: &Ui, claiming: bool) -> SettingRow<'static> {
    let (title, help) = if ui.recovery {
        ("Is the other computer at hand?", "A link code works too.")
    } else {
        (
            "No access to the other computer?",
            "Your recovery code works too.",
        )
    };
    SettingRow {
        first: false,
        ..title_row(
            title,
            help,
            button_width(&switch_props(ui.recovery, !claiming)),
        )
    }
}

fn ask(
    ui: &mut Ui,
    vm: &ViewModel,
    claiming: bool,
    problem: Option<&Problem>,
    col: Rect,
    y: f32,
) -> (f32, Option<Action>) {
    let pal = theme();
    let mut action = None;
    let inner = col.w - 2.0 * PAD;
    let h = ask_card_h(ui, claiming, problem, inner);
    paint_card(Rect::new(col.x, y, col.w, h), true);
    let x = col.x + PAD;
    let mut cy = y + PAD;
    draw_styled("Get your space back", x, cy, TextStyle::H2, c(pal.text));
    cy += TextStyle::H2.spec().line_height + GAP;
    let how = if ui.recovery { HOW_RECOVERY } else { HOW };
    cy += text(how, x, cy, inner, TextStyle::Body, c(pal.text)) + GAP;
    let label = if ui.recovery {
        "Recovery code"
    } else {
        "Link code"
    };
    draw_styled(label, x, cy, TextStyle::BodyStrong, c(pal.text));
    cy += TextStyle::BodyStrong.spec().line_height + space::S8;
    let field_id = id(if ui.recovery { "recovery" } else { "code" });
    if std::mem::take(&mut ui.focus_field) {
        focus::focus(field_id);
    }
    let entered = if ui.recovery {
        let rect = Rect::new(x, cy, inner, ButtonSize::Large.height());
        cy += rect.h;
        text_field(field_id, rect, &mut ui.key, None, !claiming).clicked
    } else {
        let rect = Rect::new(x, cy, inner, CODE_FIELD_H);
        cy += rect.h;
        let res = code_field(field_id, rect, &mut ui.link, problem.is_some(), !claiming);
        ui.link.text.make_ascii_uppercase();
        res.clicked
    };
    if let Some(p) = problem {
        cy += space::S8;
        cy += text(&p.message, x, cy, inner, TextStyle::Small, c(pal.danger));
    }
    cy += GAP;
    let go = ButtonProps {
        loading: claiming,
        enabled: !ui.code_text().is_empty(),
        ..props(
            if problem.is_some_and(|p| p.retry) {
                "Try again"
            } else {
                "Get my space back"
            },
            ButtonKind::Primary,
            ButtonSize::Large,
        )
    };
    let rect = Rect::new(x, cy, inner, ButtonSize::Large.height());
    if button(id("claim"), rect, &go).clicked || (entered && go.enabled) {
        action = Some(Action::Claim);
    }
    cy += rect.h + GAP;
    let row = switch_row(ui, claiming);
    let row_rect = Rect::new(x, cy, inner, setting_row_height(&row, inner));
    setting_row(id("switch_row"), row_rect, &row);
    let switch = switch_props(ui.recovery, !claiming);
    let slot = setting_row_control(row_rect, &row);
    let bh = ButtonSize::Medium.height();
    let rect = Rect::new(
        slot.right() - button_width(&switch),
        slot.y + (slot.h - bh) / 2.0,
        button_width(&switch),
        bh,
    );
    if button(id("switch"), rect, &switch).clicked {
        action = Some(Action::SwitchField);
    }
    let mut end = y + h;
    if vm.first_run {
        end += GAP + space::S4;
        let (row_h, fresh) = card_row(
            "fresh",
            col.x,
            end,
            col.w,
            "New here?",
            "Start without an account, link one later",
            &ButtonProps {
                enabled: !claiming,
                ..props("Start fresh", ButtonKind::Secondary, ButtonSize::Medium)
            },
        );
        end += row_h;
        if fresh {
            action = Some(Action::StartFresh);
        }
    }
    (end, action)
}

fn has_account(nickname: &str, col: Rect, y: f32) -> (f32, Option<Action>) {
    let pal = theme();
    let inner = col.w - 2.0 * PAD;
    let body = format!(
        "This profile already has an account, {nickname}. Forget it in Settings, Community, \
         before getting another space back."
    );
    let h = 2.0 * PAD
        + TextStyle::H2.spec().line_height
        + GAP
        + text_h(&body, inner, TextStyle::Body)
        + GAP
        + ButtonSize::Large.height();
    paint_card(Rect::new(col.x, y, col.w, h), true);
    let x = col.x + PAD;
    let mut cy = y + PAD;
    draw_styled("Get your space back", x, cy, TextStyle::H2, c(pal.text));
    cy += TextStyle::H2.spec().line_height + GAP;
    cy += text(&body, x, cy, inner, TextStyle::Body, c(pal.text)) + GAP;
    let open = props("Open Settings", ButtonKind::Primary, ButtonSize::Large);
    let rect = Rect::new(x, cy, button_width(&open), ButtonSize::Large.height());
    let action = button(id("open_settings"), rect, &open)
        .clicked
        .then_some(Action::OpenSettings);
    (y + h, action)
}

fn mark_w(mark: &Mark) -> f32 {
    match mark {
        Mark::Back => CHECK + space::S8 + text_width("Back", TextStyle::BodyStrong),
        Mark::Waiting(s) => text_width(s, TextStyle::BodyStrong),
    }
}

fn draw_mark(mark: &Mark, slot: Rect) {
    let pal = theme();
    let x = slot.right() - mark_w(mark);
    let cy = slot.y + slot.h / 2.0;
    let top = cy - TextStyle::BodyStrong.spec().line_height / 2.0;
    match mark {
        Mark::Back => {
            draw_icon(Icon::Check, x + CHECK / 2.0, cy, CHECK, c(pal.success));
            draw_styled(
                "Back",
                x + CHECK + space::S8,
                top,
                TextStyle::BodyStrong,
                c(pal.success),
            );
        }
        Mark::Waiting(s) => {
            draw_styled(s, x, top, TextStyle::BodyStrong, c(pal.text_muted));
        }
    }
}

fn done(vm: &ViewModel, a: &Arrived, col: Rect, y: f32) -> (f32, Option<Action>) {
    let pal = theme();
    let mut action = None;
    let inner = col.w - 2.0 * PAD;
    let list = rows(a);
    let icons = [Icon::Profile, Icon::Trophy, Icon::Music, Icon::Settings];
    let row_of = |i: usize| SettingRow {
        leading: Some(icons[i]),
        ..title_row(list[i].title, &list[i].line, mark_w(&list[i].mark))
    };
    let row_inner = inner - 2.0 * space::S16;
    let heights: Vec<f32> = (0..4)
        .map(|i| setting_row_height(&row_of(i), row_inner))
        .collect();
    let title = format!("Welcome back, {}", a.nickname);
    let retry = retry_line(a);
    let retry_h = retry.map_or(0.0, |line| {
        text_h(line, inner, TextStyle::Small) + space::S8 + ButtonSize::Medium.height() + GAP
    });
    let unsaved_h = if a.key_unsaved {
        text_h(KEY_UNSAVED, inner, TextStyle::Body) + GAP
    } else {
        0.0
    };
    let h = 2.0 * PAD
        + text_h(&title, inner, TextStyle::H2)
        + GAP
        + unsaved_h
        + heights.iter().sum::<f32>()
        + 3.0 * ROW_GAP
        + GAP
        + retry_h
        + text_h(CHOSEN_HERE, inner, TextStyle::Small)
        + GAP
        + ButtonSize::Large.height();
    paint_card(Rect::new(col.x, y, col.w, h), true);
    let x = col.x + PAD;
    let mut cy = y + PAD;
    cy += text(&title, x, cy, inner, TextStyle::H2, c(pal.text)) + GAP;
    if a.key_unsaved {
        cy += text(KEY_UNSAVED, x, cy, inner, TextStyle::Body, c(pal.danger)) + GAP;
    }
    for (i, row_h) in heights.iter().enumerate() {
        let back = Rect::new(x, cy, inner, *row_h);
        crate::gfx::draw_rounded_rectangle(
            back.x,
            back.y,
            back.w,
            back.h,
            neothesia_core::design::studio::radius::CONTROL,
            c(pal.surface_raised),
        );
        let rect = Rect::new(x + space::S16, cy, row_inner, *row_h);
        let row = row_of(i);
        setting_row(id("row").with(i), rect, &row);
        draw_mark(&list[i].mark, setting_row_control(rect, &row));
        cy += row_h + ROW_GAP;
    }
    cy += GAP - ROW_GAP;
    if let Some(line) = retry {
        cy += text(line, x, cy, inner, TextStyle::Small, c(pal.warning)) + space::S8;
        let again = props("Try again", ButtonKind::Secondary, ButtonSize::Medium);
        let rect = Rect::new(x, cy, button_width(&again), ButtonSize::Medium.height());
        if button(id("retry"), rect, &again).clicked {
            action = Some(Action::Retry);
        }
        cy += rect.h + GAP;
    }
    cy += text(
        CHOSEN_HERE,
        x,
        cy,
        inner,
        TextStyle::Small,
        c(pal.text_muted),
    ) + GAP;
    let setup = props("Set up my keyboard", ButtonKind::Primary, ButtonSize::Large);
    let rect = Rect::new(x, cy, button_width(&setup), ButtonSize::Large.height());
    if button(id("setup"), rect, &setup).clicked {
        action = Some(Action::SetUpKeyboard);
    }
    if !vm.first_run {
        let done = props("Done", ButtonKind::Secondary, ButtonSize::Large);
        let rect = Rect::new(
            rect.right() + space::S12,
            cy,
            button_width(&done),
            ButtonSize::Large.height(),
        );
        if button(id("done"), rect, &done).clicked {
            action = Some(Action::Done);
        }
    }
    (y + h, action)
}

fn body(ui: &mut Ui, vm: &ViewModel, col: Rect) -> (f32, Option<Action>) {
    let pal = theme();
    let mut y = col.y;
    let mut action = None;
    // The done page leaves by its own buttons.
    if !matches!(vm.stage, Stage::Done(_)) {
        let back = ButtonProps {
            icon: Some(Icon::Back),
            ..props("Back", ButtonKind::Ghost, ButtonSize::Medium)
        };
        let rect = Rect::new(col.x, y, button_width(&back), size::CONTROL);
        if button(id("back"), rect, &back).clicked {
            action = Some(Action::Back);
        }
        y += size::CONTROL + space::S12;
    }
    y += text(
        "Welcome to Sonicthesia",
        col.x,
        y,
        col.w,
        TextStyle::H1,
        c(pal.text),
    ) + space::S24;
    let (end, chosen) = match &vm.stage {
        Stage::HasAccount(nickname) => has_account(nickname, col, y),
        Stage::Ask { claiming, problem } => ask(ui, vm, *claiming, problem.as_ref(), col, y),
        Stage::Done(a) => done(vm, a, col, y),
    };
    (end, chosen.or(action))
}

/// Draw the page in `area`; returns what the player chose.
pub fn draw(ui: &mut Ui, vm: &ViewModel, area: Rect) -> Option<Action> {
    let pal = theme();
    crate::gfx::draw_rectangle(area.x, area.y, area.w, area.h, c(pal.bg));
    let w = COLUMN_W.min(area.w - 2.0 * space::S40);
    let x = area.x + (area.w - w) / 2.0;
    let content_h = ui.content_h.max(area.h);
    let mut action = None;
    let mut used = 0.0;
    scroll_area_on(id("page"), area, content_h, pal.bg, |origin| {
        let col = Rect::new(x, origin.y + TOP, w, 0.0);
        let (end, chosen) = body(ui, vm, col);
        used = end - origin.y + TOP;
        action = chosen;
    });
    ui.content_h = used;
    // Last, so a field that claimed Escape keeps it.
    if focus::consume_unclaimed(KeyCode::Escape) {
        action = Some(if matches!(vm.stage, Stage::Done(_)) && !vm.first_run {
            Action::Done
        } else {
            Action::Back
        });
    }
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx;
    use crate::ui::kit::{self, FrameInput};
    use neothesia_core::design::studio::ThemeKind;

    fn arrived() -> Arrived {
        Arrived {
            nickname: "moonlit_keys".into(),
            synced: true,
            level: Some(12),
            songs: Some((18, 9)),
            ..Default::default()
        }
    }

    fn model(first_run: bool, stage: Stage) -> ViewModel {
        ViewModel { first_run, stage }
    }

    fn states() -> Vec<(&'static str, bool, ViewModel)> {
        let ask = |claiming, problem: Option<&str>| Stage::Ask {
            claiming,
            problem: problem.map(|m| Problem {
                message: m.into(),
                retry: true,
            }),
        };
        let mut waiting = arrived();
        waiting.songs_left = 12;
        waiting.courses_left = 1;
        let failed = Arrived {
            failed: true,
            synced: false,
            ..arrived()
        };
        vec![
            ("ask", false, model(true, ask(false, None))),
            ("recovery", true, model(false, ask(false, None))),
            (
                "error",
                false,
                model(
                    false,
                    ask(
                        false,
                        Some("Can't reach the server. Check your internet connection."),
                    ),
                ),
            ),
            ("claiming", false, model(true, ask(true, None))),
            (
                "has account",
                false,
                model(false, Stage::HasAccount("moonlit_keys".into())),
            ),
            ("done", false, model(false, Stage::Done(arrived()))),
            ("done first run", false, model(true, Stage::Done(arrived()))),
            ("waiting", false, model(true, Stage::Done(waiting))),
            ("failed", false, model(false, Stage::Done(failed))),
            (
                "key not saved",
                false,
                model(
                    false,
                    Stage::Done(Arrived {
                        key_unsaved: true,
                        ..arrived()
                    }),
                ),
            ),
        ]
    }

    fn ui_for(recovery: bool, code: &str) -> Ui {
        let mut ui = Ui {
            recovery,
            ..Default::default()
        };
        ui.link.text = code.into();
        ui
    }

    #[test]
    fn every_state_keeps_its_text_whole_at_every_size() {
        use crate::ui::kit::testing::{
            assert_no_problems, drawn_at_scale, texts_cut, texts_overlapping,
        };
        let mut problems = Vec::new();
        for pct in [100, 115, 130] {
            for window in [1920.0, 1440.0] {
                for (name, recovery, vm) in states() {
                    let mut ui = ui_for(recovery, "K7MQ-3XPD");
                    let texts = drawn_at_scale(pct, || {
                        draw(&mut ui, &vm, Rect::new(0.0, 0.0, window, gfx::VIRTUAL_H));
                    });
                    for p in texts_cut(&texts, &[])
                        .into_iter()
                        .chain(texts_overlapping(&texts))
                    {
                        problems.push(format!("{name} at {window} / {pct}%: {p}"));
                    }
                }
            }
        }
        assert_no_problems("Get your space back", problems);
    }

    /// One frame of the page with `input`; `None` when nothing was chosen.
    fn frame(ui: &mut Ui, vm: &ViewModel, input: FrameInput) -> Option<Action> {
        let ctx = egui::Context::default();
        ctx.set_fonts(gfx::font_definitions());
        let mut out = None;
        let raw = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1440.0, gfx::VIRTUAL_H),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(raw, |egui_ui| {
            gfx::begin_frame(egui_ui.ctx());
            gfx::set_virtual_camera(1440.0);
            kit::begin_frame_with(input.clone());
            out = draw(ui, vm, Rect::new(0.0, 0.0, 1440.0, gfx::VIRTUAL_H));
            kit::end_frame();
            gfx::end_frame();
        });
        output.textures_delta.clear();
        out
    }

    #[test]
    fn the_keyboard_alone_types_a_code_and_leaves() {
        kit::reset();
        let vm = model(
            false,
            Stage::Ask {
                claiming: false,
                problem: None,
            },
        );
        let mut ui = Ui::default();
        frame(&mut ui, &vm, FrameInput::default());
        frame(&mut ui, &vm, FrameInput::default());
        let typed = FrameInput {
            typed: "k7mq-3xpd".into(),
            ..Default::default()
        };
        frame(&mut ui, &vm, typed);
        assert_eq!(ui.code_text(), "K7MQ-3XPD", "the field has the focus");
        let enter = crate::ui::kit::testing::keys(&[KeyCode::Enter]);
        assert_eq!(frame(&mut ui, &vm, enter), Some(Action::Claim));
        let esc = crate::ui::kit::testing::keys(&[KeyCode::Escape]);
        assert_eq!(frame(&mut ui, &vm, esc), Some(Action::Back));
        kit::reset();
    }

    fn render_png(ui: &mut Ui, vm: &ViewModel, kind: ThemeKind) -> image::RgbaImage {
        kit::reset();
        crate::ui::theme::set_reduce_motion(true);
        let window = 1920.0;
        let image = crate::ui::theme::with_theme(kind, || {
            let mut harness = egui_kittest::Harness::builder()
                .with_size(egui::vec2(window, gfx::VIRTUAL_H))
                .with_pixels_per_point(1.0)
                .wgpu()
                .build_ui(|egui_ui| {
                    let ctx = egui_ui.ctx().clone();
                    ctx.set_fonts(gfx::font_definitions());
                    gfx::begin_frame(&ctx);
                    gfx::set_virtual_camera(window);
                    kit::begin_frame_with(FrameInput::default());
                    draw(ui, vm, Rect::new(0.0, 0.0, window, gfx::VIRTUAL_H));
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

    /// `COMMUNITY_PNG_DIR=$PWD/design/studio-stage/4 cargo test -p neothesia write_space_back_pngs -- --ignored`
    #[test]
    #[ignore = "writes PNGs; needs a GPU adapter"]
    fn write_space_back_pngs() {
        let out = std::env::var_os("COMMUNITY_PNG_DIR")
            .map(std::path::PathBuf::from)
            .expect("set COMMUNITY_PNG_DIR to the directory to write into");
        std::fs::create_dir_all(&out).unwrap();
        let ask = || {
            model(
                true,
                Stage::Ask {
                    claiming: false,
                    problem: None,
                },
            )
        };
        for (name, kind, vm) in [
            ("space-back-code-dark.png", ThemeKind::Dark, ask()),
            ("space-back-code-light.png", ThemeKind::Light, ask()),
            (
                "space-back-done-dark.png",
                ThemeKind::Dark,
                model(true, Stage::Done(arrived())),
            ),
        ] {
            let mut ui = ui_for(false, "K7MQ-3XPD");
            render_png(&mut ui, &vm, kind).save(out.join(name)).unwrap();
        }
    }
}
