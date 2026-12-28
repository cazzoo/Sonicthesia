//! Snapshot writer for kids mode, drawn offscreen from a game played to each state.
//!
//! `KIDS_PNG_DIR=$PWD/design/studio-stage/kids cargo test -p neothesia write_kids_pngs -- --ignored`
//! (an absolute path: tests run inside `neothesia/`).

use super::learn::{Mark, Marks, STONES};
use super::logic::{CHARACTERS, Game, Key, Screen, Tune};
use super::view::{self, Layout, Scenery};
use crate::scene::playing::snapshots::render_png;
use crate::virtual_resolution::vw;
use neothesia_core::design::studio::ThemeKind;

const NOW: f64 = 10.0;

struct Shot {
    name: &'static str,
    game: Game,
    /// A character drawn jumping.
    jumps: Option<usize>,
    /// A character drawn swaying.
    sways: Option<usize>,
    panel: bool,
}

fn shot(name: &'static str, screen: Screen) -> Shot {
    let mut game = Game::new(0.0, 0);
    game.go(screen, 0.0);
    Shot {
        name,
        game,
        jumps: None,
        sways: None,
        panel: false,
    }
}

fn shots() -> Vec<Shot> {
    let home = shot("home", Screen::Home);

    let mut free = shot("free", Screen::Free);
    for i in [1, 0, 2, 4, 2] {
        free.game.press(Key::White(i), 0.0);
    }
    free.game.press(Key::White(2), NOW);
    free.jumps = Some(2);

    let mut wake = shot("wake", Screen::Wake);
    for _ in 0..2 {
        let i = wake.game.target().expect("a target");
        wake.game.press(Key::White(i), 0.0);
    }
    wake.game.press(Key::White(6), NOW);
    wake.sways = Some(6);

    let shelf = shot("shelf", Screen::Shelf);

    let mut song = shot("song", Screen::Song(Tune::Star));
    for _ in 0..5 {
        let i = song.game.target().expect("a target");
        song.game.press(Key::White(i), 0.0);
    }

    let mut asleep = shot("asleep", Screen::Home);
    asleep.game.set_limit(10, 0.0);
    asleep.game.tick(600.0);

    let mut panel = shot("panel", Screen::Home);
    panel.panel = true;
    panel.game.set_marks(marks());

    let mut path = shot("path", Screen::Path);
    path.game.set_marks(marks());

    // The tall one jumps while it sings.
    let mut listen = lesson("lesson-listen", 3, NOW - 0.9);
    listen.game.tick(NOW);
    listen.jumps = Some(0);

    let mut light = lesson("lesson-light", 3, 0.0);
    light.game.tick(8.0);
    for _ in 0..3 {
        light.game.press(Key::White(0), 8.0);
    }
    light.jumps = Some(0);

    let mut solo = lesson("lesson-solo", 4, 0.0);
    solo.game.tick(8.0);
    for i in [0, 2, 1, 1, 0] {
        solo.game.press(Key::White(i), 8.0);
    }
    solo.game.tick(9.0);
    solo.game.press(Key::White(0), 9.0);
    solo.game.press(Key::White(5), NOW);
    solo.sways = Some(5);

    let mut ear = lesson("lesson-ear", 0, 0.0);
    ear.game.tick(1.0);
    ear.game.press(Key::White(0), 1.0);

    vec![
        home, free, wake, shelf, song, asleep, panel, path, listen, light, solo, ear,
    ]
}

/// Two stones alone, one with help.
fn marks() -> Marks {
    let mut marks = [Mark::NotYet; STONES];
    marks[..2].fill(Mark::Alone);
    marks[2] = Mark::Helped;
    marks
}

fn lesson(name: &'static str, stone: usize, now: f64) -> Shot {
    let mut shot = shot(name, Screen::Home);
    shot.game.set_marks([Mark::Alone; STONES]);
    shot.game.go(Screen::Lesson(stone), now);
    shot
}

fn render_shot(width: f32, pct: u16, shot: &Shot) -> image::RgbaImage {
    render_png(width, ThemeKind::Dark, pct, None, || {
        let mut lift = [0.0; CHARACTERS];
        let mut tilt = [0.0; CHARACTERS];
        if let Some(i) = shot.jumps {
            lift[i] = view::jump_height(shot.game.screen());
        }
        if let Some(i) = shot.sways {
            tilt[i] = view::SWAY;
        }
        view::draw(
            &Scenery {
                game: &shot.game,
                now: NOW,
                lift,
                tilt,
                hold: if shot.name == "asleep" { 0.4 } else { 0.0 },
                still: true,
                corners: true,
            },
            &Layout::new(vw()),
        );
        if shot.panel {
            let rows = rows(&shot.game);
            if matches!(shot.name, "panel-added" | "panel-remove") {
                let scroll = WidgetId::new("kids-panel").with("scroll");
                scroll_start_at(scroll, 10_000.0);
            }
            let confirm = (shot.name == "panel-remove").then(|| rows[1].key.clone());
            view::panel(
                0.7,
                10,
                shot.game.marks(),
                view::PanelPacks {
                    child: Some("Zoé"),
                    rows: &rows,
                    confirm: confirm.as_deref(),
                },
            );
        }
    })
}

#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_kids_pngs() {
    let out = std::env::var_os("KIDS_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set KIDS_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    for shot in shots() {
        let mut widths = vec![1920.0];
        if ["wake", "home", "path"].contains(&shot.name) {
            widths.extend([1440.0, 2560.0]);
        }
        for width in widths {
            let suffix = if width == 1920.0 {
                String::new()
            } else {
                format!("-{}", width as u32)
            };
            render_shot(width, 100, &shot)
                .save(out.join(format!("kids-{}{suffix}.png", shot.name)))
                .unwrap();
        }
        if shot.name == "panel" {
            render_shot(1920.0, 130, &shot)
                .save(out.join("kids-panel-130.png"))
                .unwrap();
        }
    }
}

// ------------------------------------------------------------- added games and courses

use super::logic::PlayPack;
use crate::ui::kit::WidgetId;
use crate::ui::kit::containers::scroll_start_at;
use kids_pack::{Activity, PackKind, Picture};

type Stones = &'static [(Activity, &'static [usize])];

const FIVE: Stones = &[
    (Activity::Ear, &[0, 4, 4, 0]),
    (Activity::Learn, &[0, 1, 2, 0]),
    (Activity::Learn, &[2, 3, 4]),
    (Activity::Wake, &[4, 5, 3]),
    (Activity::Light, &[0, 1, 2, 0, 2, 3, 4]),
];
const EIGHT: Stones = &[
    (Activity::Ear, &[0, 7]),
    (Activity::Learn, &[0, 0, 0, 1, 2]),
    (Activity::Light, &[2, 1, 1, 0]),
    (Activity::Wake, &[0, 2, 4]),
    (Activity::Learn, &[4, 5, 4, 3, 2, 0]),
    (Activity::Light, &[7, 6, 5, 4]),
    (Activity::Ear, &[2, 4, 2, 4]),
    (Activity::Learn, &[0, 1, 2, 3, 4, 5, 6, 7]),
];

fn pack(key: &str, kind: PackKind, picture: Picture, stones: Stones, alone: usize) -> PlayPack {
    PlayPack {
        key: key.into(),
        kind,
        picture,
        stones: stones
            .iter()
            .enumerate()
            .map(|(i, &(activity, notes))| super::logic::PlayStone {
                id: i as u32,
                activity,
                notes: notes.into(),
            })
            .collect(),
        marks: (0..stones.len())
            .map(|i| if i < alone { Mark::Alone } else { Mark::NotYet })
            .collect(),
    }
}

const TITLES: [&str; 8] = [
    "Frère Jacques",
    "Row, row, row your boat",
    "Wake up the farm",
    "Tall and small",
    "Twinkle, twinkle, little star",
    "Au clair de la lune",
    "Mary had a little lamb",
    "London Bridge",
];

/// The first `n` of the fixture's packs.
fn packs(n: usize) -> Vec<PlayPack> {
    let pictures = [
        Picture::Bell,
        Picture::Boat,
        Picture::House,
        Picture::Tree,
        Picture::Star,
        Picture::Moon,
        Picture::Heart,
        Picture::Fish,
    ];
    let one: Stones = &[(Activity::Wake, &[0, 2, 4])];
    (0..n)
        .map(|i| {
            let (kind, stones) = match i {
                0 | 1 => (PackKind::Course, FIVE),
                _ => (PackKind::Game, one),
            };
            let alone = match i {
                0 => 2,
                2 => 1,
                _ => 0,
            };
            pack(TITLES[i], kind, pictures[i], stones, alone)
        })
        .collect()
}

fn with_packs(name: &'static str, packs: Vec<PlayPack>, screen: Screen) -> Shot {
    let mut shot = shot(name, Screen::Home);
    shot.game.set_packs(packs, 0.0);
    shot.game.go(screen, 0.0);
    shot
}

/// A game of one stone, on its stage.
fn stage(name: &'static str, stones: Stones) -> Shot {
    let one = vec![pack("a", PackKind::Game, Picture::Bell, stones, 0)];
    with_packs(name, one, Screen::PackStone { pack: 0, stone: 0 })
}

fn sharing_shots() -> Vec<Shot> {
    let home = with_packs("home", packs(4), Screen::Home);
    let shelf = with_packs("shelf", packs(4), Screen::Packs);
    let full = with_packs("shelf-7", packs(7), Screen::Packs);
    let mut second = with_packs("shelf-7-page-2", packs(7), Screen::Packs);
    second.game.turn_page(true);
    let course = |stones, alone| vec![pack("a", PackKind::Course, Picture::Bell, stones, alone)];
    let five = with_packs("path", course(FIVE, 2), Screen::PackPath(0));
    let eight = with_packs("path-8", course(EIGHT, 7), Screen::PackPath(0));
    let one = with_packs("path-1", course(&FIVE[..1], 0), Screen::PackPath(0));

    let tune: Stones = &[(Activity::Learn, &[0, 1, 2, 0])];
    let mut listen = stage("listen", tune);
    listen.game.tick(0.81);
    listen.jumps = Some(0);
    let mut light = stage("learn-light", tune);
    light.game.tick(8.0);
    let mut solo = stage("solo", tune);
    solo.game.tick(8.0);
    for note in [0, 1, 2, 0] {
        solo.game.press(Key::White(note), 8.0);
    }
    solo.game.tick(9.0);
    solo.game.press(Key::White(0), 9.0);
    let follow: Stones = &[(
        Activity::Light,
        &[0, 2, 4, 2, 0, 2, 4, 5, 4, 2, 0, 1, 2, 1, 0, 7],
    )];
    let mut lit = stage("light", follow);
    lit.game.press(Key::White(0), 0.0);
    lit.game.press(Key::White(2), 0.0);
    let mut wake = stage("wake", &[(Activity::Wake, &[0, 2, 4, 7])]);
    wake.game.press(Key::White(0), 0.0);
    wake.game.press(Key::White(2), 0.0);
    let mut ear = stage("ear", &[(Activity::Ear, &[0, 4, 4, 0])]);
    ear.game.tick(1.0);

    let mut panel = with_packs("panel", packs(4), Screen::PackPath(0));
    panel.panel = true;
    panel.game.set_marks(marks());
    let mut listed = with_packs("panel-added", packs(4), Screen::Home);
    listed.panel = true;
    listed.game.set_marks(marks());
    let mut confirm = with_packs("panel-remove", packs(4), Screen::Home);
    confirm.panel = true;

    vec![
        home, shelf, full, second, five, eight, one, listen, light, solo, lit, wake, ear, panel,
        listed, confirm,
    ]
}

/// The panel's lines for the fixture, the last pack hidden.
fn rows(game: &Game) -> Vec<view::PanelRow> {
    game.packs()
        .iter()
        .enumerate()
        .map(|(i, p)| view::PanelRow {
            key: p.key.clone(),
            title: p.key.clone(),
            picture: p.picture,
            status: view::pack_status(p.kind, &p.marks),
            hidden: i == 3,
        })
        .collect()
}

#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_kids_sharing_pngs() {
    let out = std::env::var_os("KIDS_SHARING_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set KIDS_SHARING_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    for shot in sharing_shots() {
        let panel = shot.panel;
        // The wide screen only changes the margins: a few states show it.
        let wide = ["home", "shelf-7", "path-8"].contains(&shot.name);
        let widths: &[f32] = if wide {
            &[1440.0, 1920.0, 2560.0]
        } else {
            &[1440.0, 1920.0]
        };
        for &width in widths {
            let mut scales = vec![100];
            if panel {
                scales.push(130);
            }
            for pct in scales {
                let suffix = if pct == 100 { "" } else { "-130" };
                render_shot(width, pct, &shot)
                    .save(out.join(format!(
                        "kids-packs-{}-{}{suffix}.png",
                        shot.name, width as u32
                    )))
                    .unwrap();
            }
        }
    }
}
