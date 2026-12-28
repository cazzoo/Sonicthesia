use community_proto::api::{ApiError, ApiErrorCode, ItemKind};
use kids_pack::{Activity, FORMAT, Pack, PackKind, Picture, Stone};

use super::*;

pub(crate) const SERVER_ID: &str = "moonlit_keys/frere-jacques-1";

pub(crate) fn pack(title: &str, stones: usize) -> Pack {
    let tunes: [(Activity, &[u8]); 5] = [
        (Activity::Ear, &[0, 4, 4, 0]),
        (Activity::Learn, &[0, 1, 2, 0]),
        (Activity::Light, &[2, 3, 4]),
        (Activity::Learn, &[4, 5, 4, 3, 2, 0]),
        (Activity::Wake, &[0, 2, 4, 7]),
    ];
    Pack {
        format: FORMAT,
        id: "frere-jacques-1".into(),
        kind: if stones == 1 {
            PackKind::Game
        } else {
            PackKind::Course
        },
        title: title.into(),
        age: 4,
        picture: Picture::Bell,
        stones: (0..stones)
            .map(|i| Stone {
                id: i as u32 + 1,
                activity: tunes[i % 5].0,
                notes: tunes[i % 5].1.to_vec(),
            })
            .collect(),
    }
}

pub(crate) fn item(version: u32) -> ItemSummary {
    ItemSummary {
        kind: ItemKind::KidsPack,
        id: SERVER_ID.into(),
        title: "Fr\u{e8}re Jacques".into(),
        subtitle: "Course, 5 stones".into(),
        difficulty: 1,
        tags: vec!["course".into(), "age-4".into(), "pic-bell".into()],
        uploader: "moonlit_keys".into(),
        downloads: 3,
        uploaded_at: 0,
        version,
    }
}

/// A child of the computer whose profiles are under `root`.
pub(crate) fn child(root: &Path, name: &str) -> kids_packs::Child {
    let mut store = crate::profiles::ProfileStore::open(root).unwrap();
    let profile = store.create(name).unwrap();
    crate::profiles::save_kids_minutes(&profile.data_dir, 0).unwrap();
    kids_packs::children(root)
        .into_iter()
        .find(|c| c.name == name)
        .unwrap()
}

fn ready(root: &Path, version: u32) -> AddDialog {
    let mut d = AddDialog::new(item(version), root, false);
    d.answer(SERVER_ID, Ok(Box::new(pack("Fr\u{e8}re Jacques", 5))));
    d
}

#[test]
fn an_answer_for_another_pack_or_a_second_one_is_dropped() {
    let root = tempfile::tempdir().unwrap();
    let mut d = AddDialog::new(item(1), root.path(), false);
    d.answer("lina/another-pack", Ok(Box::new(pack("Row", 1))));
    assert!(matches!(d.state, AddState::Loading));
    d.answer(SERVER_ID, Err(&ClientError::Unreachable));
    assert!(matches!(d.state, AddState::Failed { retry: true, .. }));
    d.answer(SERVER_ID, Ok(Box::new(pack("Row", 1))));
    assert!(matches!(d.state, AddState::Failed { .. }));
}

#[test]
fn a_removed_or_broken_file_is_said_in_plain_words() {
    let gone = ClientError::Api(ApiError {
        code: ApiErrorCode::NotFound,
        message: "server text".into(),
        existing: None,
    });
    let (message, retry) = failure(&gone);
    assert!(message.contains("no longer shared") && !retry);
    let (message, retry) = failure(&ClientError::BadResponse("stone 1: Empty".into()));
    assert!(message.contains("can't be used") && !message.contains("Empty") && !retry);
}

#[test]
fn a_second_child_can_be_given_it_later() {
    let root = tempfile::tempdir().unwrap();
    let nova = child(root.path(), "Nova");
    let pim = child(root.path(), "Pim");
    let mut d = ready(root.path(), 1);
    assert_eq!(d.primary(), ("Choose a child".to_string(), false));
    assert!(d.confirm().is_none(), "nobody chosen");
    d.chooser.toggle(&nova.id);
    assert_eq!(d.primary(), ("Add for Nova".to_string(), true));
    assert_eq!(d.confirm(), Some(Ok("Added for Nova".to_string())));

    let mut d = ready(root.path(), 1);
    let has: Vec<bool> = d.chooser.children().iter().map(|c| c.has_it).collect();
    assert_eq!(has, [true, false]);
    d.chooser.toggle(&pim.id);
    assert_eq!(d.primary(), ("Add for Pim".to_string(), true));
    d.confirm().unwrap().unwrap();
    assert_eq!(
        ready(root.path(), 1).primary(),
        ("Added".to_string(), false)
    );
}

#[test]
fn an_update_reaches_every_child_who_has_it_and_keeps_their_marks() {
    let root = tempfile::tempdir().unwrap();
    let nova = child(root.path(), "Nova");
    let pim = child(root.path(), "Pim");
    let mut d = ready(root.path(), 1);
    d.chooser.toggle(&nova.id);
    d.confirm().unwrap().unwrap();
    let key = kids_packs::added(&nova.data_dir)[0].key.clone();
    let mark = crate::scene::kids::learn::Mark::Alone;
    kids_packs::save_mark(&nova.data_dir, &key, 2, mark, 9).unwrap();

    let mut d = ready(root.path(), 2);
    assert_eq!(d.primary(), ("Update for Nova".to_string(), true));
    assert_eq!(d.confirm(), Some(Ok("Updated for Nova".to_string())));
    let added = &kids_packs::added(&nova.data_dir)[0];
    assert_eq!(added.state.origin.as_ref().unwrap().version, 2);
    assert_eq!(added.state.marks[&2].mark(), mark);
    assert!(kids_packs::added(&pim.data_dir).is_empty());
}

#[test]
fn updated_for_names_only_the_children_who_were_updated() {
    let root = tempfile::tempdir().unwrap();
    let nova = child(root.path(), "Nova");
    let pim = child(root.path(), "Pim");
    let mut d = ready(root.path(), 1);
    d.chooser.toggle(&nova.id);
    d.confirm().unwrap().unwrap();
    // Given to Pim by its maker: not the community copy, so not updated from here.
    let own = pack("Fr\u{e8}re Jacques", 5);
    kids_packs::give(&pim.data_dir, &own, None).unwrap();

    let mut d = ready(root.path(), 2);
    assert_eq!(d.primary(), ("Update for Nova".to_string(), true));
    assert_eq!(d.confirm(), Some(Ok("Updated for Nova".to_string())));
}

#[test]
fn with_no_child_there_is_nothing_to_add() {
    let root = tempfile::tempdir().unwrap();
    let d = ready(root.path(), 1);
    assert!(d.chooser.is_empty());
    assert_eq!(d.primary(), ("Add".to_string(), false));
}

#[test]
fn a_tune_lets_go_of_every_note() {
    let mut tune = Tune::default();
    assert_eq!(tune.start(0, &[0, 7]), [Out::On(60)]);
    assert!(tune.tick(0.1).is_empty());
    assert_eq!(tune.tick(0.4), [Out::Off(60), Out::On(72)]);
    assert_eq!(tune.stop(), [Out::Off(72)]);
    assert!(tune.stop().is_empty() && tune.tick(1.0).is_empty());
    // Another stone lets go of the first one's note.
    tune.start(0, &[1]);
    assert_eq!(tune.start(1, &[2]), [Out::Off(62), Out::On(64)]);
    assert_eq!(tune.tick(0.5), [Out::Off(64)]);
    assert_eq!(tune.stone, None);
}
