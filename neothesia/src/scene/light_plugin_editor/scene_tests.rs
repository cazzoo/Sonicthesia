//! What the editor scene does with the file: saving, leaving and sharing.

use ::devices::DeviceEvent;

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

fn note(device: &str, on: bool, key: u8) -> DeviceEvent {
    use midi_file::midly::MidiMessage;
    let message = if on {
        MidiMessage::NoteOn {
            key: key.into(),
            vel: 80.into(),
        }
    } else {
        MidiMessage::NoteOff {
            key: key.into(),
            vel: 0.into(),
        }
    };
    DeviceEvent::Midi {
        device: DeviceId(device.into()),
        channel: 0,
        message,
        at: Instant::now(),
    }
}

fn lead(s: &LightPluginEditorScene) -> Option<u8> {
    s.live.lead().map(|(_, key)| key)
}

fn keyboard(name: &str) -> (DeviceId, String) {
    (DeviceId(name.into()), name.into())
}

#[test]
fn a_pressed_key_stops_the_test_and_velocity_zero_releases_it() {
    let (mut s, _) = scene("Scene keys");
    s.toggle_play();
    assert!(s.playing.is_some());
    s.handle_device_event(&note("Glow 61", true, 64));
    assert!(s.playing.is_none());
    assert_eq!(lead(&s), Some(64));
    s.handle_device_event(&DeviceEvent::Midi {
        device: DeviceId("Glow 61".into()),
        channel: 0,
        message: midi_file::midly::MidiMessage::NoteOn {
            key: 64.into(),
            vel: 0.into(),
        },
        at: Instant::now(),
    });
    assert_eq!(lead(&s), None);
    assert_eq!(s.live.shown().map(|n| n.key), Some(64));
    // A new test starts from the demo note again.
    s.toggle_play();
    assert_eq!(s.live.shown(), None);
}

#[test]
fn the_microphone_is_not_a_keyboard_and_an_unplugged_one_lets_go() {
    let (mut s, _) = scene("Scene unplug");
    s.handle_device_event(&note(::devices::MIC_ID, true, 60));
    assert_eq!(lead(&s), None);
    s.handle_device_event(&note("A", true, 60));
    s.handle_device_event(&note("B", true, 62));
    s.handle_device_event(&DeviceEvent::Disconnected(DeviceId("B".into())));
    assert_eq!(lead(&s), Some(60));
}

#[test]
fn pressed_keys_are_ignored_while_the_colours_are_being_found() {
    let (mut s, _) = scene("Scene find");
    s.handle_device_event(&note("A", true, 60));
    s.start_colours();
    assert_eq!(lead(&s), None);
    s.handle_device_event(&note("A", true, 62));
    assert_eq!(lead(&s), None);
}

#[test]
fn held_keys_are_lit_on_the_keyboard_and_go_dark_when_released() {
    let (mut s, _) = scene("Scene lights");
    s.keyboards = vec![keyboard("A"), keyboard("B")];
    assert!(s.shown_on_keyboard(None).is_none());

    s.handle_device_event(&note("B", true, 60));
    s.handle_device_event(&note("B", true, 55));
    let (device, plugin, wanted) = s.shown_on_keyboard(None).unwrap();
    assert_eq!(device, DeviceId("B".into()));
    assert_eq!(plugin, s.editor.plugin());
    assert!(wanted[55].is_some() && wanted[60].is_some());
    assert_eq!(wanted.iter().flatten().count(), 2);

    // Through the last good version, on the keyboard that uses the plug-in.
    s.editor.set_source("fn light(key, colour) { sen");
    let (device, plugin, _) = s.shown_on_keyboard(Some(DeviceId("A".into()))).unwrap();
    assert_eq!(device, DeviceId("A".into()));
    assert_ne!(plugin, s.editor.plugin());

    s.handle_device_event(&note("B", false, 55));
    s.handle_device_event(&note("B", false, 60));
    let (device, _, wanted) = s.shown_on_keyboard(Some(DeviceId("A".into()))).unwrap();
    assert_eq!(device, DeviceId("A".into()), "still the same keyboard");
    assert_eq!(wanted, [None; 128]);

    // Unplugged: nothing more to tell it.
    s.keyboards = vec![keyboard("B")];
    assert!(s.shown_on_keyboard(None).is_none());
}
