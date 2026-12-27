//! What the editor scene does with the file: saving, leaving and sharing.

use super::*;

fn scene(name: &str) -> (LightPluginEditorScene, ToastManager) {
    let editor = Editor::new(Template::SeveralColours, name, "Colour Keys 61");
    let scene = LightPluginEditorScene::with(editor, None, Buttons::Own);
    (scene, ToastManager::new())
}

/// The first byte becomes a value no message can start with.
fn break_it(scene: &mut LightPluginEditorScene) {
    scene.editor.select(0);
    scene.editor.set_number(10);
    assert!(scene.editor.check().is_err());
}

#[test]
fn a_broken_version_never_overwrites_the_good_one_and_leaving_asks() {
    let (mut s, mut toast) = scene("Scene keeps good");
    assert!(s.save(&mut toast));
    let key = s.key.clone().unwrap();
    let good = store::load(&key).unwrap();

    break_it(&mut s);
    assert!(!s.save(&mut toast));
    s.leave(&mut toast);
    assert!(!s.leaving);
    assert_eq!(s.view.asking(), Some(Ask::Leave));
    assert_eq!(store::load(&key).unwrap(), good);
    store::delete(&key).unwrap();
}

#[test]
fn leaving_saves_a_working_change_without_asking() {
    let (mut s, mut toast) = scene("Scene saves");
    assert!(s.save(&mut toast));
    let key = s.key.clone().unwrap();
    s.editor.set_name("Scene saved again");
    s.leave(&mut toast);
    assert!(s.leaving);
    assert_eq!(s.view.asking(), None);
    assert_eq!(store::load(&key).unwrap().name, "Scene saved again");
    store::delete(&key).unwrap();
}

#[test]
fn share_saves_first_and_refuses_a_broken_plug_in() {
    let (mut s, mut toast) = scene("Scene shares");
    let Some(NeothesiaEvent::ShareToCommunity(ShareTarget::LightPlugin(key))) = s.share(&mut toast)
    else {
        panic!("not shared")
    };
    assert_eq!(
        s.route().map(|r| r.key()),
        Some(crate::nav::RouteKey::LightPluginEditor(key.clone()))
    );
    s.editor.set_name("Scene shares 2");
    assert!(s.share(&mut toast).is_some());
    assert_eq!(store::load(&key).unwrap().name, "Scene shares 2");
    break_it(&mut s);
    assert!(s.share(&mut toast).is_none());
    store::delete(&key).unwrap();
}

#[test]
fn only_a_checked_version_is_previewed() {
    let (mut s, _) = scene("Scene previews");
    let good = s.editor.plugin();
    assert_eq!(s.previewed(), Some(&good));

    s.editor.set_source("fn light(key, colour) { sen");
    assert_eq!(s.previewed(), Some(&good), "half-typed code is not sent");
    s.check();
    assert_eq!(s.previewed(), Some(&good), "nor is code with a mistake");

    s.editor
        .set_source("fn light(key, colour) {}\nfn dark(key) {}");
    assert_eq!(s.previewed(), Some(&good), "not yet checked");
    s.check();
    assert_eq!(s.previewed(), Some(&s.editor.plugin()));
}

#[test]
fn closing_saves_the_name_still_being_typed() {
    let (mut s, mut toast) = scene("Scene closes");
    assert!(s.save(&mut toast));
    let key = s.key.clone().unwrap();
    s.view.type_name("Typed\u{202e} name");
    s.close(&mut toast);
    assert_eq!(store::load(&key).unwrap().name, "Typed name");
    store::delete(&key).unwrap();
}
