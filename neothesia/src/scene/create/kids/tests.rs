use std::path::Path;

use community_proto::api::{ItemKind, ItemSummary};
use kids_pack::{Activity, PackKind, Picture};
use midi_file::midly::{MidiMessage, num::u7};

use super::*;
use crate::community::testutil::start_server;
use crate::community::{CommunityState, Request, Response};
use crate::profiles::ProfileStore;
use crate::scene::community::kids_add::AddDialog;
use crate::scene::community::kids_list::{KidsChip, KidsList, KidsStatus};
use crate::scene::community::kids_share::tests::share_through;
use crate::ui::kit::input::FrameInput;
use crate::ui::kit::testing::{drawn_at_scale, frame};
use crate::ui::layout::Rect;

fn scene(dir: &Path, open: Option<String>) -> KidsEditorScene {
    KidsEditorScene::with_dirs(Some(dir.into()), Some(dir.into()), open)
}

fn drafts_dir(dir: &Path) -> std::path::PathBuf {
    dir.join("kids-packs/drafts")
}

fn midi(scene: &mut KidsEditorScene, note: u8) {
    scene.handle_midi_event(
        0,
        &MidiMessage::NoteOn {
            key: u7::new(note),
            vel: u7::new(80),
        },
    );
}

fn notes(scene: &KidsEditorScene) -> Vec<u8> {
    scene.draft.as_ref().unwrap().stone().notes.clone()
}

/// A game with a title and two notes.
fn game(dir: &Path) -> KidsEditorScene {
    let mut scene = scene(dir, None);
    scene.apply(Act::New(PackKind::Game), 0.0);
    scene.title.text = "Au clair de la lune".into();
    scene.take_title(0.0);
    midi(&mut scene, 60);
    midi(&mut scene, 62);
    scene
}

const CONTENT: Rect = Rect::new(300.0, 0.0, 1620.0, 1080.0);

fn draw_with(scene: &mut KidsEditorScene, keys: &[KeyCode]) {
    let input = FrameInput {
        keys: keys.to_vec(),
        ..FrameInput::default()
    };
    frame(input, || scene.draw(CONTENT, 0.0));
    for act in std::mem::take(&mut scene.acts) {
        scene.apply(act, 0.0);
    }
}

#[test]
fn a_real_note_is_written_once_and_not_sounded_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    // Any octave: the white keys count, C above C is the small one.
    midi(&mut scene, 40);
    midi(&mut scene, 84);
    assert_eq!(notes(&scene), [0, 1, 2, 7]);
    scene.tick(0.0);
    assert!(
        scene.out.is_empty(),
        "the app already sounds it: {:?}",
        scene.out
    );
    // A note let go is not a note.
    scene.handle_midi_event(
        0,
        &MidiMessage::NoteOff {
            key: u7::new(60),
            vel: u7::new(0),
        },
    );
    assert_eq!(notes(&scene).len(), 4);
}

#[test]
fn a_click_sounds_the_key_until_the_mouse_lets_go() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.apply(Act::Press(Key::White(4)), 1.0);
    assert_eq!(notes(&scene), [0, 1, 4]);
    assert_eq!(std::mem::take(&mut scene.out), [Out::On(67)]);
    scene.release_mouse();
    assert_eq!(scene.out, [Out::Off(67)]);
}

#[test]
fn a_black_key_adds_nothing_and_says_so_once() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    midi(&mut scene, 61);
    assert_eq!(notes(&scene), [0, 1]);
    assert_eq!(scene.hint(), Some((BLACK_KEY, false)));
    midi(&mut scene, 64);
    assert_eq!(scene.hint(), None);
    midi(&mut scene, 61);
    assert_eq!(scene.hint(), None);
}

#[test]
fn the_limits_are_said_in_words() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    for _ in 0..20 {
        midi(&mut scene, 60);
    }
    assert_eq!(notes(&scene).len(), 16);
    assert_eq!(scene.hint(), Some((FULL, true)));
    scene.apply(Act::Back, 0.0);
    scene.apply(Act::New(PackKind::Course), 0.0);
    for _ in 0..12 {
        scene.apply(Act::AddStone, 0.0);
    }
    assert_eq!(scene.hint(), Some((FULL_COURSE, false)));
}

#[test]
fn the_draft_saves_itself_a_moment_after_a_change() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.changed = Some(5.0);
    scene.tick(5.1);
    assert!(!drafts_dir(dir.path()).exists());
    scene.tick(5.01 + SAVE_AFTER_SECS);
    let id = scene.draft.as_ref().unwrap().id().to_string();
    let saved = kids_packs::load_draft(dir.path(), &id).unwrap();
    assert_eq!(saved.title, "Au clair de la lune");
    assert_eq!(saved.stones[0].notes, [0, 1]);
}

#[test]
fn a_blank_draft_left_at_once_is_not_kept() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = scene(dir.path(), None);
    scene.apply(Act::New(PackKind::Course), 0.0);
    drop(scene);
    assert!(!drafts_dir(dir.path()).exists());
}

#[test]
fn leaving_the_scene_keeps_what_was_played() {
    let dir = tempfile::tempdir().unwrap();
    drop(game(dir.path()));
    assert_eq!(kids_packs::list_drafts(dir.path()).len(), 1);
}

#[test]
fn an_unreadable_draft_is_not_listed_and_not_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let drafts = drafts_dir(dir.path());
    std::fs::create_dir_all(&drafts).unwrap();
    let path = drafts.join("broken-draft.ron");
    std::fs::write(&path, "((((").unwrap();
    let scene = scene(dir.path(), Some("broken-draft".into()));
    assert!(scene.draft.is_none() && scene.drafts.is_empty());
    drop(scene);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "((((");
}

#[test]
fn deleting_asks_first() {
    let dir = tempfile::tempdir().unwrap();
    drop(game(dir.path()));
    let mut scene = scene(dir.path(), None);
    let id = scene.drafts[0].id.clone();
    scene.apply(Act::AskDelete(id.clone()), 0.0);
    scene.answer(OverlayResult::DialogDismissed);
    assert_eq!(scene.drafts.len(), 1);
    scene.apply(Act::AskDelete(id), 0.0);
    scene.answer(OverlayResult::DialogPrimary);
    assert!(scene.drafts.is_empty());
    assert!(kids_packs::list_drafts(dir.path()).is_empty());
}

#[test]
fn giving_needs_a_finished_pack_and_updates_keep_the_marks() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = ProfileStore::open(dir.path()).unwrap();
    let nova = store.create("Nova").unwrap().id.clone();
    store.set_kids(&nova, true).unwrap();
    let child = kids_packs::children(dir.path()).remove(0);

    let mut scene = game(dir.path());
    scene.apply(Act::Activity(Activity::Ear), 0.0);
    scene.apply(Act::Undo, 0.0);
    scene.apply(Act::Give, 0.0);
    assert!(scene.giving.is_none());
    assert_eq!(scene.hint().map(|h| h.1), Some(true));

    midi(&mut scene, 64);
    scene.title.text.clear();
    scene.take_title(0.0);
    scene.apply(Act::Give, 0.0);
    assert!(scene.giving.is_none());
    assert_eq!(scene.effects.pop(), Some(Effect::Failed(NO_TITLE.into())));

    scene.title.text = "Boat ride".into();
    scene.take_title(0.0);
    scene.apply(Act::Give, 0.0);
    scene.apply(Act::GiveNow, 0.0);
    assert_eq!(
        scene.effects.pop(),
        Some(Effect::Done("Given to Nova".into()))
    );
    let added = kids_packs::added(&child.data_dir);
    let stone = added[0].pack.stones[0].id;
    kids_packs::save_mark(
        &child.data_dir,
        &added[0].key,
        stone,
        crate::scene::kids::learn::Mark::Alone,
        7,
    )
    .unwrap();

    scene.apply(Act::Picture(Picture::Fish), 0.0);
    scene.apply(Act::Give, 0.0);
    assert!(scene.giving.as_ref().unwrap().chooser.children()[0].has_it);
    scene.apply(Act::GiveNow, 0.0);
    let again = kids_packs::added(&child.data_dir);
    assert_eq!(again.len(), 1);
    assert_eq!(again[0].pack.picture, Picture::Fish);
    assert_eq!(again[0].state.marks[&stone].mark, 2);
}

#[test]
fn trying_it_takes_the_whole_stage_and_the_notes_do_not_write() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.apply(Act::Activity(Activity::Light), 0.0);
    assert!(matches!(scene.layout(), SceneLayout::Shell(_)));
    scene.apply(Act::Try, 0.0);
    assert!(matches!(scene.layout(), SceneLayout::Stage));
    midi(&mut scene, 60);
    assert_eq!(notes(&scene), [0, 1]);
    scene.apply(Act::EndPreview, 0.0);
    assert!(matches!(scene.layout(), SceneLayout::Shell(_)));
}

#[test]
fn listening_sings_each_note_and_lets_it_go() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.apply(Act::Listen, 0.0);
    for step in 0..4 {
        scene.tick(f64::from(step) * LISTEN_SECS);
    }
    assert_eq!(
        scene.out,
        [Out::On(60), Out::Off(60), Out::On(62), Out::Off(62)]
    );
    assert!(scene.listen.is_none());
    scene.out.clear();
    scene.apply(Act::Listen, 0.0);
    scene.tick(0.0);
    scene.apply(Act::Back, 0.0);
    assert_eq!(scene.out, [Out::On(60), Out::Off(60)]);
}

#[test]
fn escape_closes_the_picker_then_the_preview_then_goes_back() {
    crate::ui::kit::reset();
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.apply(Act::OpenPicker, 0.0);
    midi(&mut scene, 64);
    assert_eq!(notes(&scene), [0, 1], "nothing is written under the picker");
    draw_with(&mut scene, &[KeyCode::Escape]);
    assert!(!scene.picking && scene.draft.is_some());

    scene.apply(Act::Try, 0.0);
    draw_with(&mut scene, &[KeyCode::Escape]);
    assert!(scene.preview.is_none() && scene.draft.is_some());

    draw_with(&mut scene, &[KeyCode::Escape]);
    assert!(scene.draft.is_none());
    assert_eq!(scene.drafts.len(), 1);
    crate::ui::kit::reset();
}

#[test]
fn the_buttons_stay_whole_at_130() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    let texts: Vec<String> = drawn_at_scale(130, || scene.draw(CONTENT, 0.0))
        .into_iter()
        .map(|d| d.text)
        .collect();
    for label in ["Give to a child", "Share", "Try it", "Listen", "Undo"] {
        assert!(texts.iter().any(|t| t == label), "{label}: {texts:?}");
    }
}

#[test]
fn share_asks_for_the_form_only_for_a_finished_saved_pack() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.title.text.clear();
    scene.take_title(0.0);
    scene.apply(Act::Share, 0.0);
    assert_eq!(scene.effects, [Effect::Failed(NO_TITLE.into())]);
    scene.effects.clear();

    scene.title.text = "Boat ride".into();
    scene.take_title(0.0);
    scene.apply(Act::Share, 0.0);
    let id = scene.draft.as_ref().unwrap().id().to_string();
    assert_eq!(scene.effects, [Effect::Share(id.clone())]);
    let saved = kids_packs::load_draft(dir.path(), &id).unwrap();
    assert_eq!(saved.title, "Boat ride", "the form reads the file");
}

#[test]
fn what_the_share_form_wrote_is_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut scene = game(dir.path());
    scene.save();
    let id = scene.draft.as_ref().unwrap().id().to_string();
    let mut written = kids_packs::load_draft(dir.path(), &id).unwrap();
    written.title = "A better title".into();
    written.age = 6;
    kids_packs::save_draft(dir.path(), &written).unwrap();

    assert!(scene.share_ended(KidsShareEnd::Closed).is_none());
    assert_eq!(scene.title.text, "A better title");
    assert_eq!(scene.draft.as_ref().unwrap().pack(), &written);
    // Leaving must not put the old title back.
    let event = scene.share_ended(KidsShareEnd::SeeInCommunity);
    assert!(matches!(event, Some(NeothesiaEvent::ShowKidsCommunity)));
    drop(scene);
    assert_eq!(kids_packs::load_draft(dir.path(), &id).unwrap(), written);
}

#[test]
fn the_start_page_says_which_were_shared_and_deleting_forgets_it() {
    crate::ui::kit::reset();
    let dir = tempfile::tempdir().unwrap();
    drop(game(dir.path()));
    let mut scene = scene(dir.path(), None);
    let id = scene.drafts[0].id.clone();
    let texts = |scene: &mut KidsEditorScene| -> Vec<String> {
        drawn_at_scale(100, || scene.draw(CONTENT, 0.0))
            .into_iter()
            .map(|d| d.text)
            .collect()
    };
    assert!(
        texts(&mut scene)
            .iter()
            .any(|t| t == "Game, not shared yet")
    );
    kids_packs::mark_shared(dir.path(), &id, "ann").unwrap();
    scene.list_drafts();
    assert!(texts(&mut scene).iter().any(|t| t == "Game, shared"));

    scene.apply(Act::AskDelete(id.clone()), 0.0);
    scene.answer(OverlayResult::DialogPrimary);
    assert_eq!(kids_packs::shared_as(dir.path(), &id), None);
    assert_eq!(
        std::fs::read_dir(drafts_dir(dir.path())).unwrap().count(),
        0
    );
    crate::ui::kit::reset();
}

/// One state of the client, pumped until an answer satisfies `pick`.
fn answer<T>(st: &mut CommunityState, request: Request, pick: impl Fn(Response) -> Option<T>) -> T {
    st.submit(request);
    let start = std::time::Instant::now();
    loop {
        assert!(start.elapsed().as_secs() < 15, "timed out");
        st.pump();
        if let Some(found) = st.poll().into_iter().find_map(&pick) {
            return found;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// The community's "For kids" tab, asked for these, as this computer shows it.
fn listed(st: &mut CommunityState, root: &Path, chip: KidsChip, search: &str) -> KidsList {
    let mut list = KidsList::new();
    list.set_chip(chip);
    list.search.text = search.into();
    let request = list.request();
    let (query, filter, page) = answer(st, request, |r| match r {
        Response::KidsListed {
            query,
            filter,
            page,
        } => Some((query, filter, page)),
        _ => None,
    });
    assert!(list.apply_page(&query, filter, page));
    list.read_installed(root);
    list
}

fn add_dialog(st: &mut CommunityState, root: &Path, item: &ItemSummary) -> AddDialog {
    let mut dialog = AddDialog::new(item.clone(), root, false);
    let (id, pack) = answer(st, Request::FetchKidsPack(item.id.clone()), |r| match r {
        Response::KidsPack { id, pack } => Some((id, pack)),
        _ => None,
    });
    dialog.answer(&id, Ok(pack));
    dialog
}

#[test]
fn made_shared_added_played_updated_and_deleted() {
    let server = start_server(|_| {});
    let grown_up = tempfile::tempdir().unwrap();
    let dir = grown_up.path();
    let mut st = CommunityState::new(
        Some(server.url.as_str()),
        dir.join("library.db"),
        Some(dir.to_path_buf()),
    );

    // A course of two stones, played on a real keyboard.
    let mut scene = scene(dir, None);
    scene.apply(Act::New(PackKind::Course), 0.0);
    scene.title.text = "Au clair de la lune".into();
    scene.take_title(0.0);
    for note in [60, 60, 62] {
        midi(&mut scene, note);
    }
    scene.apply(Act::AddStone, 0.0);
    scene.apply(Act::Activity(Activity::Light), 0.0);
    midi(&mut scene, 64);
    scene.save();
    let id = scene.draft.as_ref().unwrap().id().to_string();

    share_through(&mut st, dir, &id, "moonlit_keys", 4);
    scene.share_ended(KidsShareEnd::Closed);
    assert_eq!(scene.draft.as_ref().unwrap().pack().age, 4);

    // Listed, with the filters.
    let other = tempfile::tempdir().unwrap();
    let root = other.path();
    let nova = {
        let mut store = ProfileStore::open(root).unwrap();
        let id = store.create("Nova").unwrap().id.clone();
        store.set_kids(&id, true).unwrap();
        kids_packs::children(root).remove(0)
    };
    for (chip, search, found) in [
        (KidsChip::All, "", 1),
        (KidsChip::Courses, "clair", 1),
        (KidsChip::Age4, "", 1),
        (KidsChip::Games, "", 0),
        (KidsChip::Age5, "", 0),
        (KidsChip::All, "nothing like it", 0),
    ] {
        let list = listed(&mut st, root, chip, search);
        assert_eq!(list.items.len(), found, "{chip:?} {search}");
    }
    let item = listed(&mut st, root, KidsChip::All, "").items.remove(0);
    assert_eq!(
        (item.version, item.subtitle.as_str()),
        (1, "Course, 2 stones")
    );

    // Fetched and added for a child, who plays the first stone.
    let mut dialog = add_dialog(&mut st, root, &item);
    // The only child is already chosen.
    assert_eq!(dialog.confirm(), Some(Ok("Added for Nova".into())));
    let added = kids_packs::added(&nova.data_dir).remove(0);
    let stone = added.pack.stones[0].id;
    let alone = crate::scene::kids::learn::Mark::Alone;
    kids_packs::save_mark(&nova.data_dir, &added.key, stone, alone, 7).unwrap();

    // Changed and shared again.
    midi(&mut scene, 65);
    scene.save();
    share_through(&mut st, dir, &id, "moonlit_keys", 4);
    scene.share_ended(KidsShareEnd::Closed);

    let list = listed(&mut st, root, KidsChip::All, "");
    let newer = list.items[0].clone();
    assert_eq!(newer.version, 2);
    assert_eq!(list.status(&newer), KidsStatus::Update);
    let mut dialog = add_dialog(&mut st, root, &newer);
    assert_eq!(dialog.confirm(), Some(Ok("Updated for Nova".into())));
    let updated = kids_packs::added(&nova.data_dir).remove(0);
    assert_eq!(updated.pack.stones[1].notes, [2, 3]);
    assert_eq!(updated.state.marks[&stone].mark(), alone);
    assert_eq!(updated.state.origin.unwrap().version, 2);
    let list = listed(&mut st, root, KidsChip::All, "");
    assert_eq!(list.status(&newer), KidsStatus::Added);

    // The owner takes it down; the child keeps their copy.
    let request = Request::DeleteItem {
        kind: ItemKind::KidsPack,
        id: newer.id.clone(),
    };
    answer(&mut st, request, |r| match r {
        Response::ItemDeleted { id, .. } => Some(id),
        _ => None,
    });
    assert!(listed(&mut st, root, KidsChip::All, "").items.is_empty());
    assert_eq!(kids_packs::added(&nova.data_dir).len(), 1);
}

#[test]
fn a_child_given_it_from_the_editor_is_not_offered_it_again() {
    let root = tempfile::tempdir().unwrap();
    let mut store = ProfileStore::open(root.path()).unwrap();
    let nova = store.create("Nova").unwrap().id.clone();
    store.set_kids(&nova, true).unwrap();
    let mut scene = game(root.path());
    scene.apply(Act::Give, 0.0);
    scene.apply(Act::GiveNow, 0.0);
    let pack = scene.draft.as_ref().unwrap().finished().unwrap();
    let server_id = format!("moonlit_keys/{}", pack.id);

    let installed = crate::community::kids::installed(root.path(), &server_id).unwrap();
    assert_eq!(installed.children, std::slice::from_ref(&nova));
    assert!(installed.lowest_version > 1000, "never an update");
    assert_eq!(
        crate::community::kids::update(root.path(), &server_id, 2, &pack),
        Ok(0)
    );
    let child = kids_packs::children(root.path()).remove(0);
    assert_eq!(kids_packs::added(&child.data_dir).len(), 1);
}
