use light_plugins::{RuleColour, RuleHand, What, When};
use neothesia_core::design::studio::ThemeKind;

use super::*;
use crate::scene::light_plugin_editor::keys::{Keys, Source};
use crate::scene::light_plugin_editor::setup::{From, Setup};
use crate::scene::light_plugin_editor::setup_view;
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
    buttons: Buttons,
    practice: Practice,
    tab: Tab,
    picking: Option<(usize, Part)>,
    /// The set-up assistant instead of the editor.
    setup: Option<(Setup, Keys)>,
    connected: bool,
}

fn new_editor() -> Editor {
    Editor::new("Colour Keys 61", "Colour Keys 61")
}

/// Eight rules of the longest words.
fn long_editor() -> Editor {
    let mut e = new_editor();
    while e.add_rule().is_some() {}
    for i in 0..8 {
        for word in [
            Word::When(When::Waiting),
            Word::Hand(RuleHand::Right),
            Word::What(What::Octaves),
            Word::Colour(RuleColour::Fixed([0x5A, 0xD8, 0xFF])),
        ] {
            e.set_word(i, word);
        }
    }
    e.set_word(1, Word::Colour(RuleColour::Hand));
    e.set_word(2, Word::What(What::Dark));
    e.set_name("A keyboard with a name of exactly sixty characters in all.");
    e
}

fn wrong_key() -> Practice {
    let mut p = Practice::default();
    p.press(Source::Device(DeviceId("Colour Keys 61".into())), 62);
    p
}

fn shot(name: &'static str, editor: Editor) -> Shot {
    Shot {
        name,
        editor,
        kind: ThemeKind::Dark,
        window: 1920.0,
        status: ("No mistakes. Saved.".into(), true),
        error_line: None,
        buttons: Buttons::Own,
        practice: Practice::default(),
        tab: Tab::Rules,
        picking: None,
        setup: None,
        connected: true,
    }
}

fn keyboard_from() -> From {
    From::Keyboard(DeviceId("Colour Keys 61".into()))
}

/// The assistant after `steps`, with E4 pressed on a keyboard first when `pressed`.
fn assistant(pressed: bool, steps: impl FnOnce(&mut Setup)) -> (Setup, Keys) {
    let mut setup = Setup::default();
    if pressed {
        setup.press(keyboard_from(), 64);
    }
    steps(&mut setup);
    (setup, Keys::default())
}

fn setup_shot(name: &'static str, run: (Setup, Keys)) -> Shot {
    Shot {
        setup: Some(run),
        ..shot(name, new_editor())
    }
}

fn found_colours(s: &mut Setup, n: usize) {
    s.yes();
    for i in 0..n {
        s.answer(Some(super::super::colours::COLOURS[i % 9].1));
    }
}

fn draw_shot(state: &mut ViewState, s: &Shot) -> Vec<Action> {
    state.tab = s.tab;
    if let Some((i, part)) = s.picking
        && state.picking.is_none()
    {
        state.pick(i, part);
    }
    match &s.setup {
        Some((setup, held)) => setup_view::draw(
            state,
            &setup_view::Props {
                setup,
                keys: held,
                keyboard: setup.device().map(|d| d.0.as_str()),
                connected: s.connected,
                community: true,
            },
        ),
        None => draw(
            state,
            &Props {
                editor: &s.editor,
                status: s.status.clone(),
                error_line: s.error_line,
                buttons: s.buttons,
                practice: &s.practice,
                connected: s.connected,
            },
        ),
    }
}

fn shots() -> Vec<Shot> {
    let broken = {
        let mut e = new_editor();
        let code = e
            .code_text()
            .replace("send([144, key, number]);", "sned([144, key, number]);");
        e.set_source(&code);
        e
    };
    let mut ready_keys = assistant(true, |s| {
        found_colours(s, 3);
        s.enough();
    });
    ready_keys
        .1
        .press(Source::Device(DeviceId("Colour Keys 61".into())), 55, false);
    let mut empty = new_editor();
    for _ in 0..3 {
        empty.remove_rule(0);
    }
    let mut community = new_editor();
    community.read_only = true;
    vec![
        shot("rules-dark", new_editor()),
        Shot {
            kind: ThemeKind::Light,
            ..shot("rules-light", new_editor())
        },
        Shot {
            window: 1440.0,
            ..shot("rules-1440-dark", new_editor())
        },
        Shot {
            picking: Some((2, Part::Colour)),
            ..shot("rules-picker-dark", new_editor())
        },
        Shot {
            practice: wrong_key(),
            ..shot("rules-wrong-key-dark", new_editor())
        },
        Shot {
            tab: Tab::Code,
            ..shot("code-dark", new_editor())
        },
        setup_shot("setup-0-press-dark", assistant(false, |_| {})),
        setup_shot("setup-1-lit-dark", assistant(true, |_| {})),
        setup_shot(
            "setup-2-colour-dark",
            assistant(true, |s| found_colours(s, 3)),
        ),
        setup_shot("setup-3-ready-dark", ready_keys),
        setup_shot(
            "setup-4-recipe-dark",
            assistant(true, |s| {
                for _ in 0..6 {
                    s.no();
                }
            }),
        ),
        // The rest are written only with LIGHT_PNG_ALL.
        Shot {
            window: 1440.0,
            ..shot("extra-long-1440", long_editor())
        },
        Shot {
            window: 1440.0,
            picking: Some((7, Part::Colour)),
            ..shot("extra-long-picker-1440", long_editor())
        },
        Shot {
            window: 2560.0,
            ..shot("extra-wide", new_editor())
        },
        Shot {
            window: 1440.0,
            picking: Some((0, Part::What)),
            ..shot("extra-picker-what-1440", new_editor())
        },
        Shot {
            window: 1440.0,
            connected: false,
            ..shot("extra-empty-1440", empty)
        },
        Shot {
            window: 1440.0,
            buttons: Buttons::Community,
            connected: false,
            ..shot("extra-community-1440", community)
        },
        Shot {
            window: 1440.0,
            tab: Tab::Code,
            status: (broken.check().unwrap_err().to_string(), false),
            error_line: broken.check().unwrap_err().line,
            ..shot("extra-code-error-1440", broken)
        },
        Shot {
            kind: ThemeKind::HighContrast,
            ..shot("extra-contrast", new_editor())
        },
        Shot {
            window: 1440.0,
            connected: false,
            ..setup_shot(
                "extra-setup-lumi-1440",
                assistant(false, |s| s.press(From::Lumi, 60)),
            )
        },
        Shot {
            window: 1440.0,
            ..setup_shot(
                "extra-setup-many-colours-1440",
                assistant(true, |s| found_colours(s, 40)),
            )
        },
        Shot {
            kind: ThemeKind::Light,
            window: 1440.0,
            ..setup_shot(
                "extra-setup-colour-light-1440",
                assistant(true, |s| found_colours(s, 0)),
            )
        },
    ]
}

#[test]
fn no_editor_text_is_cut_or_overlaps() {
    use crate::ui::kit::testing::{texts_cut, texts_overlapping};
    // The name is the player's and is cut to fit the header.
    const ALLOWED: [&str; 2] = [
        "A keyboard with a name of exactly sixty characters in all.",
        "Colour Keys 61",
    ];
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
            // Rows scrolled out of the list are clipped, and so is the text under them.
            if s.name.starts_with("extra-long") {
                continue;
            }
            for p in texts_cut(&texts, &ALLOWED)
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

#[test]
fn the_longest_rules_stay_inside_their_row() {
    use crate::ui::kit::testing::drawn_at_scale;
    let e = long_editor();
    for pct in [100, 130] {
        drawn_at_scale(pct, || {
            for (i, rule) in e.rules().iter().enumerate() {
                let w = column(1440.0).1 - 14.0;
                let (pieces, h) = sentence(rule, w);
                for (piece, r) in pieces {
                    assert!(
                        r.right() <= w - 120.0 && r.bottom() <= h,
                        "rule {i} at {pct}%: {piece:?} {r:?} in {w}x{h}"
                    );
                }
            }
        });
    }
}

fn run(state: &mut ViewState, s: &Shot, input: FrameInput) -> Vec<Action> {
    let mut out = Vec::new();
    crate::gfx::set_virtual_width(s.window);
    frame(input, || out = draw_shot(state, s));
    out
}

fn click_on(state: &mut ViewState, s: &Shot, r: Rect) -> Vec<Action> {
    let (x, y) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
    [at(x, y), press(x, y), release(x, y)]
        .into_iter()
        .flat_map(|input| run(state, s, input))
        .collect()
}

fn click(s: &Shot, r: Rect) -> Vec<Action> {
    crate::ui::kit::reset();
    let mut state = ViewState::default();
    let out = click_on(&mut state, s, r);
    crate::ui::kit::reset();
    out
}

/// Where a word of the first rule is on a 1920 canvas.
fn word_rect(e: &Editor, part: Part) -> Rect {
    let (x, cw) = column(1920.0);
    let (pieces, _) = sentence(&e.rules()[0], cw - 14.0);
    let (_, r) = pieces
        .into_iter()
        .find(|(p, _)| *p == Piece::Word(part))
        .unwrap();
    Rect::new(x + r.x, CONTENT_Y + r.y, r.w, r.h)
}

#[test]
fn a_word_opens_its_choices_and_a_choice_is_reported() {
    crate::ui::kit::reset();
    crate::ui::theme::set_reduce_motion(true);
    let s = shot("", new_editor());
    let mut state = ViewState::default();
    assert!(click_on(&mut state, &s, word_rect(&s.editor, Part::When)).is_empty());
    assert_eq!(state.picking(), Some((0, Part::When)));
    run(&mut state, &s, FrameInput::default());

    // The choices sit under the three rows.
    let (x, cw) = column(1920.0);
    let rows: f32 = s
        .editor
        .rules()
        .iter()
        .map(|r| sentence(r, cw - 14.0).1 + 10.0)
        .sum();
    let top = CONTENT_Y + rows - 10.0 + 16.0;
    let (word, r) = option_rects(Part::When, cw)[2];
    let r = Rect::new(x + r.x, top + r.y, r.w, r.h);
    assert_eq!(click_on(&mut state, &s, r), [Action::SetWord(0, word)]);
    assert_eq!(state.picking(), None);
    crate::ui::theme::set_reduce_motion(false);
    crate::ui::kit::reset();
}

#[test]
fn escape_closes_the_choices_before_it_leaves() {
    crate::ui::kit::reset();
    let s = shot("", new_editor());
    let mut state = ViewState::default();
    state.pick(0, Part::Hand);
    assert!(run(&mut state, &s, keys(&[KeyCode::Escape])).is_empty());
    assert_eq!(state.picking(), None);
    assert_eq!(
        run(&mut state, &s, keys(&[KeyCode::Escape])),
        [Action::Back]
    );
    // An open question takes Escape first.
    state.ask(Ask::Leave);
    assert!(run(&mut state, &s, keys(&[KeyCode::Escape])).is_empty());
    crate::ui::kit::reset();
}

#[test]
fn the_header_reports_back_and_set_up() {
    let s = shot("", new_editor());
    let h = header_layout(1920.0, Buttons::Own);
    assert_eq!(click(&s, h.back), [Action::Back]);
    assert_eq!(click(&s, h.set_up), [Action::SetUp]);
    let community = Shot {
        buttons: Buttons::Community,
        editor: {
            let mut e = new_editor();
            e.read_only = true;
            e
        },
        ..shot("", new_editor())
    };
    assert!(click(&community, word_rect(&community.editor, Part::When)).is_empty());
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
    assert_eq!(down, [Action::PressScreen(36)]);
    assert_eq!(
        run(&mut state, &s, release(x, y)),
        [Action::ReleaseScreen(36)]
    );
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
