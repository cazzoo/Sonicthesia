//! The scene's side of "For kids".

use kids_pack::PackKind;

use super::kids_add::tests::{SERVER_ID, item, pack};
use super::kids_list::KidsChip;
use super::*;

fn on_kids() -> CommunityScene {
    let mut scene = CommunityScene::blank();
    let requests = tab_requests(&mut scene.tab, &mut scene.list, false, Tab::ForKids);
    assert!(matches!(&requests[..], [Request::ListKidsPacks { .. }]));
    scene
}

#[test]
fn search_sort_and_pages_go_to_the_kids_list() {
    let mut scene = on_kids();
    assert!(scene.list.kids.set_chip(KidsChip::Courses));
    scene.list.kids.has_more = true;
    let requests = scene.kids_list_action(&ListAction::Next).unwrap();
    assert!(matches!(
        &requests[..],
        [Request::Info, Request::ListKidsPacks { query, filter }]
            if query.page == 1 && filter.kind == Some(PackKind::Course)
    ));
    let requests = scene.kids_list_action(&ListAction::Search).unwrap();
    assert!(matches!(
        &requests[..],
        [_, Request::ListKidsPacks { query, .. }] if query.page == 0
    ));
    assert_eq!(scene.list.page, 0, "the other list is left alone");
    scene.tab = Tab::Songs;
    assert!(scene.kids_list_action(&ListAction::Next).is_none());
}

#[test]
fn closing_the_dialog_stops_its_notes_and_a_late_file_is_dropped() {
    let root = tempfile::tempdir().unwrap();
    let mut scene = on_kids();
    let request = scene.open_add(item(1), root.path(), false);
    assert!(matches!(request, Request::FetchKidsPack(id) if id == SERVER_ID));
    let dialog = scene.kids_add.as_mut().unwrap();
    dialog.tune.start(0, &[0, 1]);
    scene.close_add();
    assert_eq!(scene.sounds, [Out::Off(60)]);
    assert!(scene.kids_add.is_none());
    // The file arrives after the dialog closed: nothing opens.
    if let Some(dialog) = &mut scene.kids_add {
        dialog.answer(SERVER_ID, Ok(Box::new(pack("Row", 1))));
    }
    assert!(scene.kids_add.is_none());
}
