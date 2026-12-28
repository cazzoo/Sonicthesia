//! Snapshot writer for the maker of games and courses.
//!
//! `KIDS_SHARING_PNG_DIR=$PWD/design/studio-stage/kids-sharing cargo test -p neothesia write_kids_editor_pngs -- --ignored`
//! (an absolute path: tests run inside `neothesia/`).

use std::path::Path;

use kids_pack::{Activity, PackKind, Picture};
use neothesia_core::design::studio::ThemeKind;

use super::*;
use crate::profiles::ProfileStore;
use crate::scene::playing::snapshots::render_png;

type Stone = (Activity, &'static [u8]);

const COURSE: &[Stone] = &[
    (Activity::Ear, &[0, 4, 4, 0]),
    (Activity::Learn, &[0, 1, 2, 0]),
    (Activity::Learn, &[2, 3, 4]),
    (Activity::Learn, &[4, 5, 4, 3, 2, 0]),
    (Activity::Light, &[0, 1, 2, 0, 0, 1, 2, 0]),
];
const LONG: &[Stone] = &[
    (Activity::Ear, &[0, 7]),
    (Activity::Learn, &[0, 0, 0, 1, 2]),
    (Activity::Light, &[2, 1, 1, 0]),
    (Activity::Wake, &[0, 2, 4]),
    (Activity::Learn, &[4, 5, 4, 3, 2, 0]),
    (Activity::Light, &[7, 6, 5, 4]),
    (Activity::Ear, &[2, 4, 2, 4]),
    (
        Activity::Learn,
        &[0, 1, 2, 3, 4, 5, 6, 7, 6, 5, 4, 3, 2, 1, 0, 0],
    ),
];

fn scene(dir: &Path) -> KidsEditorScene {
    KidsEditorScene::with_dirs(Some(dir.into()), Some(dir.into()), None)
}

fn make(
    scene: &mut KidsEditorScene,
    kind: PackKind,
    title: &str,
    picture: Picture,
    stones: &[Stone],
) {
    scene.apply(Act::New(kind), 0.0);
    scene.title.text = title.into();
    scene.take_title(0.0);
    scene.apply(Act::Picture(picture), 0.0);
    for (i, &(activity, notes)) in stones.iter().enumerate() {
        if i > 0 {
            scene.apply(Act::AddStone, 0.0);
        }
        scene.apply(Act::Activity(activity), 0.0);
        let draft = scene.draft.as_mut().unwrap();
        for &note in notes {
            draft.add_note(note);
        }
    }
}

fn course(scene: &mut KidsEditorScene) {
    make(
        scene,
        PackKind::Course,
        "Frère Jacques",
        Picture::Bell,
        COURSE,
    );
    scene.apply(Act::Select(1), 0.0);
}

/// Three drafts for the start page.
fn drafts(scene: &mut KidsEditorScene) {
    course(scene);
    scene.apply(Act::Back, 0.0);
    make(
        scene,
        PackKind::Game,
        "My little star",
        Picture::Star,
        &[(Activity::Wake, &[0, 4])],
    );
    scene.apply(Act::Back, 0.0);
}

fn children(dir: &Path) {
    let mut store = ProfileStore::open(dir).unwrap();
    for name in ["Nova", "Pim"] {
        let id = store.create(name).unwrap().id.clone();
        store.set_kids(&id, true).unwrap();
    }
}

fn state(name: &str, dir: &Path) -> KidsEditorScene {
    if name.starts_with("give") && name != "give-no-child" {
        children(dir);
    }
    let mut scene = scene(dir);
    match name {
        "start" => drafts(&mut scene),
        "start-empty" => {}
        "game-empty" => make(&mut scene, PackKind::Game, "", Picture::Star, &[]),
        "course" => course(&mut scene),
        "course-full" => make(
            &mut scene,
            PackKind::Course,
            "Twinkle, twinkle, little star",
            Picture::Moon,
            LONG,
        ),
        "picker" => {
            course(&mut scene);
            scene.apply(Act::OpenPicker, 0.0);
        }
        "problem" => {
            make(
                &mut scene,
                PackKind::Game,
                "Wake up the farm",
                Picture::House,
                &[(Activity::Wake, &[0, 2, 0])],
            );
        }
        "give" => {
            course(&mut scene);
            // Nova has it already.
            scene.apply(Act::Give, 0.0);
            scene
                .giving
                .as_mut()
                .unwrap()
                .chooser
                .toggle(&kids_packs::children(dir)[0].id);
            scene.apply(Act::GiveNow, 0.0);
            scene.apply(Act::Give, 0.0);
            let chooser = &mut scene.giving.as_mut().unwrap().chooser;
            for child in kids_packs::children(dir) {
                chooser.toggle(&child.id);
            }
        }
        "give-no-child" => {
            course(&mut scene);
            scene.apply(Act::Give, 0.0);
        }
        "try" => {
            course(&mut scene);
            scene.apply(Act::Try, 0.0);
            scene.tick(0.0);
            scene.tick(0.81);
        }
        "delete" => {
            drafts(&mut scene);
            let id = scene.drafts[0].id.clone();
            scene.apply(Act::AskDelete(id), 0.0);
        }
        other => panic!("no such state: {other}"),
    }
    scene
}

fn render(name: &str, width: f32, pct: u16) -> image::RgbaImage {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = state(name, dir.path());
    let shell = crate::ui::shell::shell_layout(width);
    let device = crate::ui::shell::DeviceStatus {
        name: "Digital Piano".into(),
        detail: "USB MIDI \u{b7} ready".into(),
        connected: true,
    };
    let now = if name == "try" { 0.9 } else { 100.0 };
    let image = render_png(width, ThemeKind::Dark, pct, None, || {
        let canvas = crate::ui::layout::Rect::new(0.0, 0.0, width, 1080.0);
        if scene.preview.is_some() {
            scene.draw(canvas, now);
            return;
        }
        let bg: crate::gfx::Color = crate::ui::theme::theme().bg.into();
        crate::gfx::draw_rectangle(0.0, 0.0, width, 1080.0, bg);
        crate::ui::shell::set_content_rect(Some(shell.content));
        crate::ui::shell::sidebar(&shell, SidebarItem::Create, &device, &Default::default());
        scene.draw(shell.content, now);
    });
    crate::ui::shell::set_content_rect(None);
    image
}

#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_kids_editor_pngs() {
    let out = std::env::var_os("KIDS_SHARING_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set KIDS_SHARING_PNG_DIR to the directory to write into");
    std::fs::create_dir_all(&out).unwrap();
    let save = |name: &str, width: f32, pct: u16| {
        let suffix = if pct == 100 { "" } else { "-130" };
        render(name, width, pct)
            .save(out.join(format!("kids-editor-{name}-{}{suffix}.png", width as u32)))
            .unwrap();
    };
    // 1920 for every state; the narrow and wide canvases and 130 % text where they bite.
    for name in [
        "start",
        "game-empty",
        "course",
        "course-full",
        "picker",
        "problem",
        "give",
        "give-no-child",
        "try",
    ] {
        save(name, 1920.0, 100);
    }
    save("course", 1440.0, 100);
    save("course-full", 1440.0, 130);
    save("start", 1440.0, 130);
    save("give", 1440.0, 130);
    save("course", 2560.0, 100);
}
