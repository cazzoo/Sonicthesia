//! What the editor scene does: rules on a press, the set-up, saving, leaving and the preview.

use ::devices::{Capabilities, DeviceEvent};
use light_plugins::{RuleHand, Template, starting_rules};

use super::words::{Part, Word};
use super::*;
use crate::light_plugins::LightView;

const GREEN: Rgb = [0x30, 0xD1, 0x58];
const RED: Rgb = [0xFF, 0x3B, 0x30];

fn keyboard(name: &str) -> (DeviceId, String) {
    (DeviceId(name.into()), name.into())
}

/// An editor with the keyboard "A" connected.
fn scene(name: &str) -> (LightPluginEditorScene, ToastManager) {
    let editor = Editor::new(name, "Colour Keys 61");
    let mut scene = LightPluginEditorScene::with(editor, None, Buttons::Own);
    scene.keyboards = vec![keyboard("A")];
    (scene, ToastManager::new())
}

/// What "New" opens.
fn new_scene() -> (LightPluginEditorScene, ToastManager) {
    let mut scene = LightPluginEditorScene::with(Editor::new("", ""), None, Buttons::Own);
    scene.keyboards = vec![keyboard("A")];
    scene.start_setup(true);
    (scene, ToastManager::new())
}

fn note(device: &str, on: bool, key: u8) -> DeviceEvent {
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

fn wanted(s: &mut LightPluginEditorScene) -> [Option<Rgb>; 128] {
    s.shown_on_keyboard(None).expect("a keyboard is shown").2
}

fn lit_keys(wanted: &[Option<Rgb>; 128]) -> Vec<usize> {
    (0..128).filter(|&k| wanted[k].is_some()).collect()
}

fn assistant(s: &LightPluginEditorScene) -> &Setup {
    &s.assistant.as_ref().expect("the assistant is open").setup
}

fn answer(
    s: &mut LightPluginEditorScene,
    toast: &mut ToastManager,
    reply: setup::Reply,
) -> Option<Assignment> {
    s.answer_setup(toast, |setup| reply.apply(setup))
}

#[test]
fn a_device_press_lights_the_key_and_its_rule() {
    let (mut s, _) = scene("Scene rule");
    assert_eq!(lit_keys(&wanted(&mut s)), [64], "the song waits");
    s.handle_device_event(&note("A", true, 64));
    let applied = apply(s.editor.rules(), &s.practice.events());
    assert_eq!(wanted(&mut s)[64], Some(GREEN));
    assert_eq!(applied.fired, [true, false, false]);
    s.handle_device_event(&note("A", false, 64));
    assert_eq!(wanted(&mut s)[64], Some(hand_colour(false)));
}

#[test]
fn a_wrong_key_is_red_and_the_song_stays() {
    let (mut s, _) = scene("Scene wrong");
    s.handle_device_event(&note("A", true, 50));
    let shown = wanted(&mut s);
    assert_eq!(shown[50], Some(RED));
    assert_eq!(shown[64], Some(hand_colour(false)));
    s.handle_device_event(&note("A", false, 50));
    assert_eq!(lit_keys(&wanted(&mut s)), [64]);
}

#[test]
fn a_rule_changed_in_the_editor_changes_what_the_keyboard_shows() {
    let (mut s, _) = scene("Scene changes a rule");
    s.editor.set_word(2, Word::Hand(RuleHand::Left));
    assert_eq!(lit_keys(&wanted(&mut s)), Vec::<usize>::new());
    s.view.pick(0, Part::When);
    assert_eq!(s.view.picking(), Some((0, Part::When)));
}

#[test]
fn the_set_up_goes_from_the_first_press_to_a_finished_plug_in() {
    let (mut s, mut toast) = new_scene();
    assert!(s.shown_on_keyboard(None).is_none());
    s.handle_device_event(&note("A", true, 64));
    s.handle_device_event(&note("A", false, 64));
    assert_eq!(assistant(&s).step(), Step::Lit);
    let (device, trial, shown) = s.shown_on_keyboard(None).unwrap();
    assert_eq!(device, DeviceId("A".into()));
    assert_eq!(lit_keys(&shown), [64]);
    assert!(trial.rules.is_empty());

    assert_eq!(answer(&mut s, &mut toast, setup::Reply::No), None);
    let (_, second, _) = s.shown_on_keyboard(None).unwrap();
    assert_ne!(second, trial, "the next way, so the last one is darkened");
    answer(&mut s, &mut toast, setup::Reply::Yes);
    answer(&mut s, &mut toast, setup::Reply::Colour(Some(GREEN)));
    assert!(s.key.is_none(), "nothing is saved on the way");
    let (device, key) = answer(&mut s, &mut toast, setup::Reply::Enough).expect("finished");
    assert_eq!(device, DeviceId("A".into()));
    let saved = store::load(&key).unwrap();
    assert_eq!((saved.name.as_str(), saved.keyboard.as_str()), ("A", "A"));
    assert_eq!(saved.rules, starting_rules(false));
    assert_eq!(s.picked, Some(DeviceId("A".into())));
    assert_eq!(assistant(&s).step(), Step::Ready);

    // Every key pressed now lights, with the finished plug-in.
    s.handle_device_event(&note("A", true, 40));
    let (_, plugin, shown) = s.shown_on_keyboard(None).unwrap();
    assert_eq!((plugin.body, plugin.rules), (saved.body, saved.rules));
    assert_eq!(lit_keys(&shown), [40]);
    s.close_setup();
    assert!(s.assistant.is_none() && !s.leaving, "Done opens the rules");
    assert_eq!(lit_keys(&wanted(&mut s)), [64]);
    store::delete(&key).unwrap();
}

#[test]
fn closing_the_set_up_of_a_new_plug_in_saves_nothing() {
    let (mut s, mut toast) = new_scene();
    s.handle_device_event(&note("A", true, 60));
    answer(&mut s, &mut toast, setup::Reply::Yes);
    s.close_setup();
    assert!(s.leaving);
    s.close(&mut toast);
    assert!(s.key.is_none());
    assert_eq!(s.route().map(|r| r.key()), None);
}

#[test]
fn closing_a_second_set_up_leaves_the_plug_in_as_it_was() {
    let (mut s, mut toast) = scene("Scene keeps plug-in");
    assert!(s.save(&mut toast));
    let key = s.key.clone().unwrap();
    let before = store::load(&key).unwrap();
    s.request_setup();
    s.handle_device_event(&note("A", true, 60));
    answer(&mut s, &mut toast, setup::Reply::Yes);
    s.close_setup();
    assert!(s.assistant.is_none() && !s.leaving);
    s.close(&mut toast);
    assert_eq!(store::load(&key).unwrap(), before);
    store::delete(&key).unwrap();
}

#[test]
fn a_second_set_up_keeps_the_players_rules() {
    let (mut s, mut toast) = scene("Scene keeps rules");
    s.editor.remove_rule(0);
    let rules = s.editor.rules().to_vec();
    s.request_setup();
    s.handle_device_event(&note("A", true, 60));
    answer(&mut s, &mut toast, setup::Reply::Yes);
    let (_, key) = answer(&mut s, &mut toast, setup::Reply::NeverChanges).unwrap();
    let saved = store::load(&key).unwrap();
    assert_eq!(saved.rules, rules);
    assert_ne!(saved.body, Body::Blocks(Template::SeveralColours.blocks()));
    store::delete(&key).unwrap();
}

#[test]
fn code_written_by_hand_is_only_replaced_after_the_question() {
    let (mut s, _) = scene("Scene asks");
    s.editor
        .set_source("fn light(key, colour) {}\nfn dark(key) {}");
    s.request_setup();
    assert!(s.assistant.is_none());
    assert_eq!(s.view.asking(), Some(Ask::Replace));
    assert!(s.editor.code_edited());
    // Yes.
    s.start_setup(false);
    assert!(s.assistant.is_some());
    assert!(s.editor.code_edited(), "not before the set-up is finished");
}

#[test]
fn a_keyboard_unplugged_during_the_set_up_starts_it_over() {
    let (mut s, _) = new_scene();
    s.handle_device_event(&note("A", true, 60));
    assert!(s.shown_on_keyboard(None).is_some());
    s.handle_device_event(&DeviceEvent::Disconnected(DeviceId("A".into())));
    assert_eq!(assistant(&s).step(), Step::Press);
    assert!(assistant(&s).was_unplugged());
    assert!(s.shown_on_keyboard(None).is_none());
    assert!(s.assistant.as_ref().unwrap().keys.held().is_empty());
}

#[test]
fn a_lumi_press_is_explained() {
    let (mut s, _) = new_scene();
    s.lumis = vec![DeviceId("LUMI".into())];
    s.handle_device_event(&note("LUMI", true, 60));
    assert!(assistant(&s).lumi());
    assert_eq!(assistant(&s).step(), Step::Press);
    // The microphone is not a keyboard.
    s.handle_device_event(&note(::devices::MIC_ID, true, 60));
    assert_eq!(assistant(&s).step(), Step::Press);
}

fn device(name: &str) -> (DeviceInfo, DeviceSettings, bool) {
    (
        DeviceInfo {
            id: DeviceId(name.into()),
            name: name.into(),
            kind: DeviceKind::Midi,
            capabilities: Capabilities {
                lights: false,
                pressure: false,
            },
        },
        DeviceSettings {
            enabled: true,
            game_sound: true,
        },
        true,
    )
}

#[test]
fn keys_let_go_and_the_preview_stops_on_leaving() {
    let (mut s, mut toast) = scene("Scene stops");
    let devices = [device("A")];
    let config = Config::default();
    let mut driver = LightPluginDriver::new();
    let send =
        |driver: &mut LightPluginDriver| driver.update(Instant::now(), &LightView::default());
    s.sync_devices(&devices);

    s.handle_device_event(&note("A", true, 64));
    s.drive_preview(&mut driver, &devices, &config, None);
    let a = DeviceId("A".into());
    assert_eq!(send(&mut driver), [(a.clone(), vec![144, 64, 3])]);

    s.release_keys();
    assert!(s.practice.keys.held().is_empty());
    assert_eq!(s.practice.expected(), 64, "dropped, not played");

    s.leave(&mut toast);
    assert!(s.leaving);
    s.stop_preview(&mut driver);
    assert!(!s.previewing);
    assert_eq!(send(&mut driver), [(a, vec![144, 64, 0])]);
}

#[test]
fn a_broken_version_never_overwrites_the_good_one_and_leaving_asks() {
    let (mut s, mut toast) = scene("Scene keeps good");
    assert!(s.save(&mut toast));
    let key = s.key.clone().unwrap();
    let good = store::load(&key).unwrap();

    s.editor.set_source("fn light(key, colour) { sen");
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
    s.editor.set_source("fn light(key, colour) { sen");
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
