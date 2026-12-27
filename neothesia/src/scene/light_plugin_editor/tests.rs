use neothesia_core::design::studio::ThemeKind;

use super::*;
use crate::scene::light_plugin_editor::live::{Live, Source, hint};
use crate::ui::kit::input::FrameInput;
use crate::ui::kit::testing::{
    assert_no_problems, at, drawn_at_scale, frame, keys, press, release,
};

struct Shot {
    name: &'static str,
    editor: Editor,
    kind: ThemeKind,
    window: f32,
    status: (String, bool),
    error_line: Option<usize>,
    playing: Option<Note>,
    colours: Option<FindColours>,
    buttons: Buttons,
    live: Live,
    pulse: Option<f32>,
    hint: &'static str,
}

/// G3 held on a keyboard, then E4.
fn pressed() -> Live {
    let mut live = Live::default();
    let device = Source::Device(DeviceId("Colour Keys 61".into()));
    live.press(device.clone(), 55);
    live.press(device, 64);
    live
}

fn new_editor() -> Editor {
    Editor::new(Template::SeveralColours, "Colour Keys 61", "Colour Keys 61")
}

fn opened(template: Template) -> Editor {
    Editor::open(
        Editor::new(template, "Colour Keys 61", "Colour Keys 61").plugin(),
        false,
    )
}

fn shot(name: &'static str, editor: Editor) -> Shot {
    Shot {
        name,
        editor,
        kind: ThemeKind::Dark,
        window: 1920.0,
        status: ("No mistakes. Saved.".into(), true),
        error_line: None,
        playing: Some(resting()),
        colours: None,
        buttons: Buttons::Own,
        live: Live::default(),
        pulse: None,
        hint: hint(1, false),
    }
}

fn draw_shot(state: &mut ViewState, s: &Shot) -> Vec<Action> {
    match &s.colours {
        Some(colours) => draw_colours(state, colours, true),
        None => draw(
            state,
            &Props {
                editor: &s.editor,
                status: s.status.clone(),
                error_line: s.error_line,
                playing: s.playing,
                buttons: s.buttons,
                live: &s.live,
                pulse: s.pulse,
                hint: s.hint,
            },
        ),
    }
}

fn code_editor_model() -> Editor {
    let mut e = new_editor();
    e.set_mode(Mode::Code);
    e
}

fn shots() -> Vec<Shot> {
    let broken = {
        let mut e = code_editor_model();
        let code = e
            .code_text()
            .replace("send([144, key, number]);", "sned([144, key, number]);");
        e.set_source(&code);
        e
    };
    let many = {
        let mut e = opened(Template::AnyColour);
        for _ in 0..5 {
            e.add_box();
        }
        e.select(2);
        e
    };
    let own_dark = {
        let mut e = opened(Template::OneColour);
        e.edit_message(Message::Dark);
        e.select(0);
        e
    };
    let mut any = opened(Template::AnyColour);
    any.select(3);
    let mut colours = FindColours::default();
    colours.answer(Some([0xFF, 0x3B, 0x30]));
    colours.answer(Some([0xFF, 0xA0, 0x20]));
    let mut community = opened(Template::SeveralColours);
    community.read_only = true;
    let mut fixed = opened(Template::SeveralColours);
    fixed.select(0);
    vec![
        shot("editor-blocks-dark", new_editor()),
        Shot {
            kind: ThemeKind::Light,
            ..shot("editor-blocks-light", new_editor())
        },
        Shot {
            live: pressed(),
            pulse: Some(0.5),
            playing: None,
            ..shot("editor-live-key-dark", new_editor())
        },
        shot("editor-code-dark", code_editor_model()),
        Shot {
            status: (broken.check().unwrap_err().to_string(), false),
            error_line: broken.check().unwrap_err().line,
            playing: None,
            ..shot("editor-code-error-dark", broken)
        },
        shot("editor-any-colour-dark", any.clone()),
        Shot {
            window: 1440.0,
            ..shot("editor-1440-dark", new_editor())
        },
        Shot {
            colours: Some(colours),
            ..shot("find-colours-dark", new_editor())
        },
        // Only checked for cut text, not written out.
        Shot {
            window: 1440.0,
            ..shot("extra-any-1440", any.clone())
        },
        Shot {
            window: 2560.0,
            ..shot("extra-wide", any)
        },
        Shot {
            window: 1440.0,
            ..shot("extra-code-1440", code_editor_model())
        },
        Shot {
            window: 1440.0,
            ..shot("extra-many-boxes", many)
        },
        Shot {
            window: 1440.0,
            ..shot("extra-own-dark", own_dark)
        },
        Shot {
            window: 1440.0,
            live: pressed(),
            playing: None,
            hint: hint(0, true),
            ..shot("extra-lumi-code-1440", code_editor_model())
        },
        Shot {
            window: 1440.0,
            hint: hint(0, true),
            ..shot("extra-lumi-own-dark", {
                let mut e = opened(Template::OneColour);
                e.edit_message(Message::Dark);
                e
            })
        },
        Shot {
            buttons: Buttons::Community,
            window: 1440.0,
            ..shot("extra-community", community)
        },
        Shot {
            kind: ThemeKind::HighContrast,
            ..shot("extra-number-contrast", fixed)
        },
    ]
}

#[test]
fn no_editor_text_is_cut_or_overlaps() {
    use crate::ui::kit::testing::{texts_cut, texts_overlapping};
    let mut problems = Vec::new();
    for s in shots() {
        for pct in [100, 130] {
            let mut state = ViewState::default();
            let texts = crate::ui::theme::with_theme(s.kind, || {
                drawn_at_scale(pct, || {
                    crate::gfx::set_virtual_width(s.window);
                    draw_shot(&mut state, &s);
                })
            });
            for p in texts_cut(&texts, &[])
                .into_iter()
                .chain(texts_overlapping(&texts))
            {
                problems.push(format!("{} at {pct}%: {p}", s.name));
            }
        }
    }
    crate::gfx::set_virtual_width(1920.0);
    assert_no_problems("Light plug-in editor", problems);
}

fn run(state: &mut ViewState, s: &Shot, input: FrameInput) -> Vec<Action> {
    let mut out = Vec::new();
    crate::gfx::set_virtual_width(s.window);
    frame(input, || out = draw_shot(state, s));
    out
}

fn click(s: &Shot, x: f32, y: f32) -> Vec<Action> {
    crate::ui::kit::reset();
    let mut state = ViewState::default();
    let out = [at(x, y), press(x, y), release(x, y)]
        .into_iter()
        .flat_map(|input| run(&mut state, s, input))
        .collect();
    crate::ui::kit::reset();
    out
}

#[test]
fn boxes_back_and_escape_report_what_was_done() {
    let s = shot("", new_editor());
    let (left, _) = columns(1920.0);
    let x = left.x + (left.w - graph::WIDTH) / 2.0;
    // Below the template tabs.
    let y = left.y + CARD_PAD + TABS_H + GAP;
    let boxes = graph::graph(s.editor.slots(), 0.0).boxes;
    assert_eq!(
        click(&s, x + boxes[0].x + 20.0, y + boxes[0].y + 20.0),
        [Action::Select(0)]
    );
    assert_eq!(click(&s, PAD_X + 20.0, PAD_Y + 20.0), [Action::Back]);
    crate::ui::kit::reset();
    let mut state = ViewState::default();
    assert_eq!(
        run(&mut state, &s, keys(&[crate::gfx::KeyCode::Escape])),
        [Action::Back]
    );
    // An open question takes Escape first.
    state.ask(Ask::Leave);
    assert!(run(&mut state, &s, keys(&[crate::gfx::KeyCode::Escape])).is_empty());
    crate::ui::kit::reset();
}

#[test]
fn a_click_on_the_screen_keyboard_holds_the_key_until_the_button_is_let_go() {
    crate::ui::kit::reset();
    let s = shot("", new_editor());
    let mut state = ViewState::default();
    run(&mut state, &s, FrameInput::default());
    let r = state.keyboard_rect;
    // Low on the first white key, below the black ones.
    let (x, y) = (r.x + 14.0, r.y + r.h * 0.7);
    let down = run(&mut state, &s, press(x, y));
    assert_eq!(down, [Action::PressScreen(48)]);
    assert_eq!(run(&mut state, &s, release(x, y)), [Action::ReleaseScreen]);
    let lost = FrameInput {
        focus_lost: true,
        ..Default::default()
    };
    assert_eq!(run(&mut state, &s, lost), [Action::FocusLost]);
    crate::ui::kit::reset();
}

/// The page, drawn offscreen.
fn render_png(s: &Shot) -> image::RgbaImage {
    use crate::gfx;
    crate::ui::kit::reset();
    crate::ui::theme::set_reduce_motion(true);
    let mut state = ViewState::default();
    let window = s.window;
    let image = crate::ui::theme::with_theme(s.kind, || {
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(window, gfx::VIRTUAL_H))
            .with_pixels_per_point(1.0)
            .wgpu()
            .build_ui(|egui_ui| {
                let ctx = egui_ui.ctx().clone();
                ctx.set_fonts(gfx::font_definitions());
                gfx::begin_frame(&ctx);
                gfx::set_virtual_camera(window);
                crate::ui::kit::begin_frame_with(FrameInput::default());
                draw_shot(&mut state, s);
                crate::ui::kit::end_frame();
                gfx::end_frame();
            });
        harness.run();
        harness.render().expect("offscreen render")
    });
    crate::ui::theme::set_reduce_motion(false);
    crate::ui::kit::reset();
    image
}

/// `LIGHT_PNG_DIR=$PWD/design/studio-stage/light-plugins cargo test -p neothesia write_light_editor_pngs -- --ignored`
#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_light_editor_pngs() {
    let out = std::env::var_os("LIGHT_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set LIGHT_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    let all = std::env::var_os("LIGHT_PNG_ALL").is_some();
    for s in shots() {
        if all || !s.name.starts_with("extra") {
            render_png(&s)
                .save(out.join(format!("{}.png", s.name)))
                .unwrap();
        }
    }
}
