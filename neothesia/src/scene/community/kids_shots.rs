//! Pictures of "For kids" and its dialogs.
//! `COMMUNITY_PNG_DIR=/some/dir cargo test -p neothesia write_kids_community_pngs -- --ignored`

use community_proto::api::ItemSummary;
use neothesia_core::design::studio::{ThemeKind, with_text_scale};

use super::data::Tab;
use super::kids_add::AddDialog;
use super::kids_add::tests::{child, item, pack};
use super::kids_share::KidsShareForm;
use super::kids_share::tests::{ID, drafts, signed_in};
use super::kids_view::add_dialog;
use super::list::ListState;
use super::players::{PlayersState, ProfileState};
use super::view::tests::{account, props, render_png_over};
use crate::community::kids::Installed;
use crate::ui::shell::{set_content_rect, shell_layout};

fn row(id: &str, title: &str, by: &str, what: &str, age: u8, picture: &str) -> ItemSummary {
    ItemSummary {
        id: format!("{by}/{id}"),
        title: title.into(),
        subtitle: what.into(),
        uploader: by.into(),
        tags: vec![format!("age-{age}"), format!("pic-{picture}")],
        ..item(1)
    }
}

fn listed() -> ListState {
    let mut l = ListState::new();
    let five = "Course, 5 stones";
    l.kids.items = vec![
        item(1),
        row(
            "row-your-boat",
            "Row, row, row your boat",
            "tidewater88",
            "Course, 4 stones",
            4,
            "boat",
        ),
        row(
            "wake-the-farm",
            "Wake up the farm",
            "noteowl",
            "Game",
            3,
            "house",
        ),
        row(
            "tall-and-small",
            "Tall and small",
            "fermata_fox",
            "Game",
            3,
            "tree",
        ),
        row(
            "ode-to-joy",
            "Ode to Joy, first steps",
            "tidewater88",
            five,
            5,
            "heart",
        ),
    ];
    l.kids.loaded = true;
    let have = |version| Installed {
        children: vec!["nova".into()],
        lowest_version: version,
    };
    let added = l.kids.items[2].id.clone();
    l.kids.installed.insert(added, have(1));
    l.kids.items[3].version = 2;
    let update = l.kids.items[3].id.clone();
    l.kids.installed.insert(update, have(1));
    l
}

struct Shot<'a> {
    out: &'a std::path::Path,
}

impl Shot<'_> {
    #[allow(clippy::too_many_arguments)]
    fn write(
        &self,
        name: &str,
        l: &mut ListState,
        error: Option<&(String, bool)>,
        kind: ThemeKind,
        window: f32,
        scale: u16,
        dialog: &mut dyn FnMut(),
    ) {
        let signed = account();
        let content = shell_layout(window).content;
        let image = with_text_scale(scale, || {
            render_png_over(
                l,
                &mut PlayersState::new(),
                &ProfileState::default(),
                Tab::ForKids,
                &props(Some(&signed), error),
                kind,
                window,
                &mut || {
                    set_content_rect(Some(content));
                    dialog();
                },
            )
        });
        set_content_rect(None);
        let name = format!("kids-community-{name}.png");
        image.save(self.out.join(name)).expect("write png");
    }
}

#[test]
#[ignore = "writes PNGs; needs a GPU adapter"]
fn write_kids_community_pngs() {
    let out = std::env::var_os("COMMUNITY_PNG_DIR")
        .map(std::path::PathBuf::from)
        .expect("set COMMUNITY_PNG_DIR to the directory to write into");
    let shot = Shot { out: &out };
    let dark = ThemeKind::Dark;
    let light = ThemeKind::Light;
    let none = &mut || {};

    let mut l = listed();
    shot.write("list-1920", &mut l, None, dark, 1920.0, 100, none);
    shot.write("list-1440", &mut l, None, dark, 1440.0, 100, none);
    shot.write("list-1440-130", &mut l, None, dark, 1440.0, 130, none);
    shot.write("list-light-1440", &mut l, None, light, 1440.0, 100, none);
    let mut empty = ListState::new();
    empty.kids.loaded = true;
    shot.write("empty-1440", &mut empty, None, dark, 1440.0, 100, none);
    let offline = ("Can't reach the server".to_string(), true);
    let mut fresh = ListState::new();
    shot.write(
        "offline-1920",
        &mut fresh,
        Some(&offline),
        dark,
        1920.0,
        100,
        none,
    );

    let root = tempfile::tempdir().unwrap();
    let mut alone = AddDialog::new(item(1), root.path(), false);
    alone.answer(&item(1).id, Ok(Box::new(pack("Fr\u{e8}re Jacques", 5))));
    let mut loading = AddDialog::new(item(1), root.path(), false);
    shot.write(
        "add-loading-1440",
        &mut l,
        None,
        dark,
        1440.0,
        100,
        &mut || {
            add_dialog(&mut loading);
        },
    );
    let mut gone = AddDialog::new(item(1), root.path(), false);
    gone.answer(
        &item(1).id,
        Err(&crate::community::client::ClientError::BadResponse(
            "x".into(),
        )),
    );
    shot.write(
        "add-error-1440",
        &mut l,
        None,
        dark,
        1440.0,
        100,
        &mut || {
            add_dialog(&mut gone);
        },
    );
    shot.write(
        "add-no-child-1440",
        &mut l,
        None,
        dark,
        1440.0,
        100,
        &mut || {
            add_dialog(&mut alone);
        },
    );

    let nova = child(root.path(), "Nova");
    child(root.path(), "Pim");
    let mut add = AddDialog::new(item(1), root.path(), false);
    add.answer(&item(1).id, Ok(Box::new(pack("Fr\u{e8}re Jacques", 5))));
    add.chooser.toggle(&nova.id);
    let draw = &mut || {
        add_dialog(&mut add);
    };
    shot.write("add-1440", &mut l, None, dark, 1440.0, 100, draw);
    shot.write("add-1920", &mut l, None, dark, 1920.0, 100, draw);
    shot.write("add-1440-130", &mut l, None, dark, 1440.0, 130, draw);
    shot.write("add-light-1440", &mut l, None, light, 1440.0, 100, draw);

    let dir = drafts("Fr\u{e8}re Jacques");
    let mut form: KidsShareForm = signed_in(dir.path());
    form.tick();
    let draw = &mut || form.draw();
    shot.write("share-1440", &mut l, None, dark, 1440.0, 100, draw);
    shot.write("share-1920", &mut l, None, dark, 1920.0, 100, draw);
    shot.write("share-light-1440", &mut l, None, light, 1440.0, 100, draw);
    form.fail("Can't reach the server");
    let draw = &mut || form.draw();
    shot.write(
        "share-error-1440-130",
        &mut l,
        None,
        dark,
        1440.0,
        130,
        draw,
    );
    form.done(&format!("moonlit_keys/{ID}"));
    let draw = &mut || form.draw();
    shot.write("shared-1440", &mut l, None, dark, 1440.0, 100, draw);
}
