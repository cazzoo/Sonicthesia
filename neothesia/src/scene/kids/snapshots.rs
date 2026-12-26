//! Snapshot writer for kids mode, drawn offscreen from a game played to each state.
//!
//! `KIDS_PNG_DIR=$PWD/design/studio-stage/kids cargo test -p neothesia write_kids_pngs -- --ignored`
//! (an absolute path: tests run inside `neothesia/`).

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

    vec![home, free, wake, shelf, song, asleep, panel]
}

fn render_shot(width: f32, shot: &Shot) -> image::RgbaImage {
    render_png(width, ThemeKind::Dark, 100, None, || {
        let mut lift = [0.0; CHARACTERS];
        let mut tilt = [0.0; CHARACTERS];
        if let Some(i) = shot.jumps {
            lift[i] = view::JUMP;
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
            },
            &Layout::new(vw()),
        );
        if shot.panel {
            view::panel(0.7, 10);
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
        if shot.name == "wake" {
            widths.extend([1440.0, 2560.0]);
        }
        for width in widths {
            let suffix = if width == 1920.0 {
                String::new()
            } else {
                format!("-{}", width as u32)
            };
            render_shot(width, &shot)
                .save(out.join(format!("kids-{}{suffix}.png", shot.name)))
                .unwrap();
        }
    }
}
