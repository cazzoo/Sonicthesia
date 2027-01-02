//! Lights every keyboard that has a plug-in, one `Runner` and `KeyLights` each. It runs during
//! songs and, for the editor, as a preview between them.

use platform::time::Instant;
use std::{
    collections::{BTreeMap, HashMap, HashSet, VecDeque},
    path::PathBuf,
};

use devices::{DeviceEvent, DeviceId, DeviceInfo, DeviceKind, DeviceSettings};
use light_plugins::{KeyEvent, KeyLights, LightPlugin, PluginError, Rgb, Runner, apply};
use neothesia_core::config::Config;

use super::store;

/// What is happening to the keys in a song; each plug-in's rules say what that lights. The
/// default is nothing happening.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LightView(pub Vec<KeyEvent>);

struct Slot {
    plugin: LightPlugin,
    /// `None` until the keyboard is there to be started, and again when it is unplugged.
    running: Option<(Runner, KeyLights)>,
    /// Stopped by an error, until the next song or another preview.
    failed: bool,
}

impl Slot {
    fn new(plugin: LightPlugin) -> Self {
        Self {
            plugin,
            running: None,
            failed: false,
        }
    }
}

#[derive(Default)]
enum Mode {
    #[default]
    Idle,
    Song,
    Preview(DeviceId, Box<[Option<Rgb>; 128]>),
}

#[derive(Default)]
pub struct LightPluginDriver {
    /// Where plug-ins are read from, when not the player's folder.
    folder: Option<PathBuf>,
    /// Connected and enabled MIDI keyboards, the only ones plug-ins may light.
    ready: HashSet<DeviceId>,
    /// Device id to plug-in key, as last synced.
    assigned: BTreeMap<String, String>,
    mode: Mode,
    slots: HashMap<DeviceId, Slot>,
    /// Messages for the next `update`.
    queue: Vec<(DeviceId, Vec<u8>)>,
    notices: VecDeque<String>,
}

fn addressed(
    id: &DeviceId,
    messages: Vec<Vec<u8>>,
) -> impl Iterator<Item = (DeviceId, Vec<u8>)> + '_ {
    messages.into_iter().map(move |m| (id.clone(), m))
}

fn notice(notices: &mut VecDeque<String>, plugin: &LightPlugin, error: &PluginError) {
    let text = format!("Light plug-in “{}” stopped. {error}", plugin.name);
    log::warn!("{text}");
    if !notices.contains(&text) {
        notices.push_back(text);
    }
}

/// Darken the keyboard's lit keys, then let the plug-in say goodbye.
fn close(
    id: &DeviceId,
    slot: &mut Slot,
    queue: &mut Vec<(DeviceId, Vec<u8>)>,
) -> Option<PluginError> {
    let (mut runner, mut lights) = slot.running.take()?;
    let mut failed = None;
    for result in [lights.clear(&mut runner), runner.stop()] {
        match result {
            Ok(messages) => queue.extend(addressed(id, messages)),
            Err(e) => failed = Some(e),
        }
    }
    failed
}

/// Start the plug-in if needed, then send what changed.
fn drive(
    id: &DeviceId,
    slot: &mut Slot,
    wanted: &[Option<Rgb>; 128],
    now: Instant,
    out: &mut Vec<(DeviceId, Vec<u8>)>,
) -> Result<(), PluginError> {
    if slot.running.is_none() {
        let runner = Runner::new(&slot.plugin)?;
        let (runner, _) = slot.running.insert((runner, KeyLights::new(now)));
        out.extend(addressed(id, runner.start()?));
    }
    if let Some((runner, lights)) = &mut slot.running {
        out.extend(addressed(id, lights.step(runner, wanted, now)?));
    }
    Ok(())
}

impl LightPluginDriver {
    pub fn new() -> Self {
        Self::default()
    }

    #[cfg(test)]
    fn with_folder(folder: PathBuf) -> Self {
        Self {
            folder: Some(folder),
            ..Self::default()
        }
    }

    fn load(&self, key: &str) -> Result<LightPlugin, String> {
        match &self.folder {
            Some(dir) => store::load_in(dir, key),
            None => store::load(key),
        }
    }

    /// Take in the device list and each keyboard's plug-in. Changed plug-ins count from the next
    /// song.
    pub fn sync(&mut self, devices: &[(DeviceInfo, DeviceSettings, bool)], config: &Config) {
        self.ready = devices
            .iter()
            .filter(|(i, s, connected)| i.kind == DeviceKind::Midi && s.enabled && *connected)
            .map(|(i, _, _)| i.id.clone())
            .collect();
        self.assigned = config.light_plugins().clone();
        for (id, slot) in &mut self.slots {
            if !self.ready.contains(id) {
                slot.running = None;
            }
        }
    }

    /// An unplugged keyboard is forgotten at once: it may be back before the next `sync`, and
    /// must then be started again.
    pub fn on_device_event(&mut self, event: &DeviceEvent) {
        if let DeviceEvent::Disconnected(id) = event {
            self.ready.remove(id);
            self.queue.retain(|(to, _)| to != id);
            if let Some(slot) = self.slots.get_mut(id) {
                slot.running = None;
            }
        }
    }

    /// Stop whatever runs; the messages go out with the next `update`.
    fn finish(&mut self) {
        for (id, slot) in &mut self.slots {
            if let Some(error) = close(id, slot, &mut self.queue) {
                notice(&mut self.notices, &slot.plugin, &error);
            }
        }
        self.slots.clear();
        self.mode = Mode::Idle;
    }

    pub fn begin_song(&mut self) {
        self.finish();
        self.mode = Mode::Song;
        for (device, key) in &self.assigned {
            match self.load(key) {
                Ok(plugin) => {
                    self.slots
                        .insert(DeviceId(device.clone()), Slot::new(plugin));
                }
                Err(e) => log::warn!("Light plug-in {key:?} for {device:?} not loaded: {e}"),
            }
        }
    }

    /// Ends a song, or a preview: every lit key goes dark, then each plug-in's `stop`.
    pub fn end_song(&mut self) {
        self.finish();
    }

    /// Outside songs: keep showing `wanted` on `device` with `plugin` until `stop_preview`.
    /// Call again to change the keys; a changed plug-in starts over. Ignored during a song.
    pub fn preview(&mut self, device: &DeviceId, plugin: &LightPlugin, wanted: [Option<Rgb>; 128]) {
        if matches!(self.mode, Mode::Song) {
            return;
        }
        let same = matches!(&self.mode, Mode::Preview(d, _) if d == device)
            && self.slots.get(device).is_some_and(|s| s.plugin == *plugin);
        if !same {
            self.finish();
            self.slots.insert(device.clone(), Slot::new(plugin.clone()));
        }
        self.mode = Mode::Preview(device.clone(), Box::new(wanted));
    }

    pub fn stop_preview(&mut self) {
        if matches!(self.mode, Mode::Preview(..)) {
            self.finish();
        }
    }

    /// A song runs and a plug-in lights a keyboard: the scene should give a `LightView`.
    pub fn is_driving(&self) -> bool {
        matches!(self.mode, Mode::Song)
            && self
                .slots
                .iter()
                .any(|(id, slot)| !slot.failed && self.ready.contains(id))
    }

    /// A one-shot message for the toast, when a plug-in stopped.
    pub fn take_notice(&mut self) -> Option<String> {
        self.notices.pop_front()
    }

    /// Run every frame. Returns the messages to send, each to its device. `view` is the song's,
    /// lit on each keyboard as its plug-in's rules say; a preview shows its own keys.
    pub fn update(&mut self, now: Instant, view: &LightView) -> Vec<(DeviceId, Vec<u8>)> {
        let mut out = std::mem::take(&mut self.queue);
        if matches!(self.mode, Mode::Idle) {
            return out;
        }
        for (id, slot) in &mut self.slots {
            if slot.failed || !self.ready.contains(id) {
                continue;
            }
            let wanted = match &self.mode {
                Mode::Preview(_, wanted) => **wanted,
                _ => apply(&slot.plugin.rules, &view.0).lit,
            };
            if let Err(error) = drive(id, slot, &wanted, now, &mut out) {
                // What cannot be darkened or said goodbye to now is the same error again.
                close(id, slot, &mut out);
                slot.failed = true;
                notice(&mut self.notices, &slot.plugin, &error);
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, time::Duration};

    use devices::{DeviceManager, fake::FakeBackend};
    use light_plugins::{Body, KeyState, Rule, RuleColour, RuleHand, Template, What, When};

    use super::*;

    const CODE: &str = "fn start() { send([176, 1, 1]); }\n\
         fn light(key, colour) { send([144, key, 1]); }\n\
         fn dark(key) { send([128, key, 0]); }\n\
         fn stop() { send([176, 1, 0]); }";
    const START: [u8; 3] = [176, 1, 1];
    const STOP: [u8; 3] = [176, 1, 0];

    fn plugin(name: &str, source: &str) -> LightPlugin {
        LightPlugin {
            format: 1,
            id: "p".into(),
            name: name.into(),
            keyboard: String::new(),
            body: Body::Code {
                source: source.into(),
                blocks: None,
            },
            rules: light_plugins::default_rules(),
        }
    }

    /// A song in which `keys` wait for the player.
    fn view(keys: &[u8]) -> LightView {
        LightView(
            keys.iter()
                .map(|&key| KeyEvent {
                    key,
                    state: KeyState::Waiting,
                    left: false,
                    colour: [255, 0, 0],
                })
                .collect(),
        )
    }

    /// The colours a preview asks for, with `keys` lit.
    fn colours(keys: &[u8]) -> [Option<Rgb>; 128] {
        std::array::from_fn(|k| keys.contains(&(k as u8)).then_some([255, 0, 0]))
    }

    struct Harness {
        driver: LightPluginDriver,
        manager: DeviceManager<FakeBackend>,
        backend: FakeBackend,
        config: Config,
        now: Instant,
        /// How many sent messages `sent` has already returned.
        seen: usize,
        folder: tempfile::TempDir,
    }

    impl Harness {
        fn new(ports: &[&str]) -> Self {
            let folder = tempfile::tempdir().unwrap();
            let backend = FakeBackend::new(ports);
            backend.set_outputs(ports);
            let manager = DeviceManager::new(backend.clone(), HashMap::new(), None);
            let mut h = Self {
                driver: LightPluginDriver::with_folder(folder.path().to_path_buf()),
                manager,
                backend,
                config: Config::for_tests(),
                now: Instant::now(),
                seen: 0,
                folder,
            };
            h.poll();
            h
        }

        /// Give `device` a plug-in, saved in the folder under `key`.
        fn assign(&mut self, device: &str, key: &str, p: &LightPlugin) {
            store::save_in(self.folder.path(), Some(key), p).unwrap();
            self.config.set_light_plugin(device, Some(key));
            self.sync();
        }

        fn sync(&mut self) {
            self.driver.sync(&self.manager.devices(), &self.config);
        }

        /// Look for plugged and unplugged devices, as the app does.
        fn poll(&mut self) {
            self.now += Duration::from_secs(5);
            for event in self.manager.poll(self.now) {
                self.driver.on_device_event(&event);
                self.driver.sync(&self.manager.devices(), &self.config);
            }
            self.sync();
        }

        fn update(&mut self, view: &LightView) {
            self.now += Duration::from_millis(100);
            for (id, message) in self.driver.update(self.now, view) {
                let _ = self.manager.send(&id, &message);
            }
        }

        /// The messages sent since the last call, as `(output, bytes)`.
        fn sent(&mut self) -> Vec<(usize, Vec<u8>)> {
            let all = self.backend.0.borrow().sent.lock().unwrap().clone();
            let new = all[self.seen..].to_vec();
            self.seen = all.len();
            new
        }

        fn bytes(&mut self) -> Vec<Vec<u8>> {
            self.sent().into_iter().map(|(_, m)| m).collect()
        }
    }

    fn msgs(list: &[[u8; 3]]) -> Vec<Vec<u8>> {
        list.iter().map(|m| m.to_vec()).collect()
    }

    #[test]
    fn a_song_starts_lights_and_ends_with_every_key_dark_then_stop() {
        let mut h = Harness::new(&["Glow 61"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        assert!(!h.driver.is_driving());
        h.update(&view(&[60]));
        assert!(h.bytes().is_empty(), "nothing outside a song");

        h.driver.begin_song();
        assert!(h.driver.is_driving());
        h.update(&view(&[60, 64]));
        assert_eq!(h.bytes(), msgs(&[START, [144, 60, 1], [144, 64, 1]]));
        h.update(&view(&[60, 64]));
        assert!(h.bytes().is_empty());
        // Quitting mid-song.
        h.driver.end_song();
        h.update(&LightView::default());
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0], [128, 64, 0], STOP]));
        assert!(!h.driver.is_driving());
        h.driver.end_song();
        h.update(&view(&[60]));
        assert!(h.bytes().is_empty());
        assert_eq!(h.driver.take_notice(), None);
    }

    #[test]
    fn each_keyboard_lights_what_its_own_rules_say() {
        let mut h = Harness::new(&["Glow 61", "Plain 49"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        let mut wrong = plugin("Q", CODE);
        wrong.rules = vec![Rule {
            when: When::Wrong,
            hand: RuleHand::Any,
            what: What::Key,
            colour: RuleColour::Hand,
        }];
        h.assign("Plain 49", "q", &wrong);
        h.driver.begin_song();
        let mut song = view(&[60]);
        song.0.push(KeyEvent {
            key: 62,
            state: KeyState::Wrong,
            ..song.0[0]
        });
        h.update(&song);
        let mut sent = h.sent();
        sent.retain(|(_, m)| m[0] == 144);
        sent.sort();
        assert_eq!(sent, [(0, vec![144, 60, 1]), (1, vec![144, 62, 1])]);
    }

    #[test]
    fn with_no_view_the_keys_go_dark() {
        let mut h = Harness::new(&["Glow 61"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        h.driver.begin_song();
        h.update(&view(&[60]));
        h.bytes();
        h.update(&LightView::default());
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0]]));
    }

    #[test]
    fn a_new_song_first_ends_the_one_before() {
        let mut h = Harness::new(&["Glow 61"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        h.driver.begin_song();
        h.update(&view(&[60]));
        h.bytes();
        h.driver.begin_song();
        h.update(&view(&[62]));
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0], STOP, START, [144, 62, 1]]));
    }

    #[test]
    fn only_enabled_keyboards_that_are_not_a_lumi_are_lit() {
        let mut h = Harness::new(&["LUMI Keys", "Glow 61", "Plain 49"]);
        h.assign("LUMI Keys", "p", &plugin("P", CODE));
        h.assign("Glow 61", "p", &plugin("P", CODE));
        h.assign("No such keyboard", "p", &plugin("P", CODE));
        let off = DeviceSettings {
            enabled: false,
            game_sound: true,
        };
        h.manager.set_settings(&DeviceId("Glow 61".into()), off);
        h.poll();
        h.driver.begin_song();
        assert!(!h.driver.is_driving());
        h.update(&view(&[60]));
        assert!(h.bytes().is_empty());
    }

    #[test]
    fn an_unplugged_keyboard_is_dropped_quietly_and_started_again_when_back() {
        let mut h = Harness::new(&["Glow 61"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        h.driver.begin_song();
        h.update(&view(&[60]));
        h.bytes();
        h.backend.set_ports(&[]);
        h.poll();
        assert!(!h.driver.is_driving());
        h.update(&view(&[62]));
        assert!(h.bytes().is_empty());
        assert_eq!(h.driver.take_notice(), None);
        h.backend.set_ports(&["Glow 61"]);
        h.poll();
        assert!(h.driver.is_driving());
        h.update(&view(&[62]));
        assert_eq!(h.bytes(), msgs(&[START, [144, 62, 1]]));
    }

    #[test]
    fn another_plug_in_counts_from_the_next_song() {
        let mut h = Harness::new(&["Glow 61"]);
        h.assign("Glow 61", "p", &plugin("P", CODE));
        h.driver.begin_song();
        h.update(&view(&[]));
        h.bytes();
        let mut other = plugin("Other", "");
        other.body = Body::Blocks(Template::OneColour.blocks());
        h.assign("Glow 61", "other", &other);
        h.update(&view(&[60]));
        assert_eq!(h.bytes(), msgs(&[[144, 60, 1]]));
        h.driver.end_song();
        h.driver.begin_song();
        h.update(&view(&[60]));
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0], STOP, [144, 60, 127]]));
    }

    #[test]
    fn an_error_darkens_and_stops_that_keyboard_with_one_notice() {
        let mut h = Harness::new(&["Glow 61", "Plain 49"]);
        let bad = "fn start() {}\n\
                   fn light(key, colour) { if key == 62 { sned(); } send([144, key, 1]); }\n\
                   fn dark(key) { send([128, key, 0]); }\n\
                   fn stop() { send([176, 1, 0]); }";
        h.assign("Glow 61", "bad", &plugin("X", bad));
        h.assign("Plain 49", "p", &plugin("P", CODE));
        h.driver.begin_song();
        h.update(&view(&[60]));
        h.sent();
        h.update(&view(&[60, 62]));
        let mut sent = h.sent();
        sent.sort();
        assert_eq!(
            sent,
            [
                (0, vec![128, 60, 0]),
                (0, STOP.to_vec()),
                (1, vec![144, 62, 1])
            ]
        );
        let text = h.driver.take_notice().unwrap();
        assert!(
            text.starts_with("Light plug-in “X” stopped. Line 2: "),
            "{text}"
        );
        h.update(&view(&[62]));
        assert_eq!(h.sent(), [(1, vec![128, 60, 0])]);
        assert_eq!(h.driver.take_notice(), None);
        assert!(h.driver.is_driving(), "the other keyboard goes on");
        // The next song tries again.
        h.driver.begin_song();
        h.update(&view(&[62]));
        assert!(h.driver.take_notice().is_some());
    }

    #[test]
    fn a_preview_shows_its_keys_until_stopped() {
        let mut h = Harness::new(&["Glow 61"]);
        let id = DeviceId("Glow 61".into());
        let p = plugin("P", CODE);
        h.driver.preview(&id, &p, colours(&[60]));
        // The song's view does not apply.
        h.update(&view(&[10]));
        assert_eq!(h.bytes(), msgs(&[START, [144, 60, 1]]));
        assert!(!h.driver.is_driving());
        h.driver.preview(&id, &p, colours(&[64]));
        h.update(&LightView::default());
        assert_eq!(h.bytes(), msgs(&[[144, 64, 1], [128, 60, 0]]));
        h.driver.stop_preview();
        h.update(&LightView::default());
        assert_eq!(h.bytes(), msgs(&[[128, 64, 0], STOP]));
        h.update(&view(&[60]));
        assert!(h.bytes().is_empty());
    }

    #[test]
    fn a_changed_preview_starts_over_and_a_song_takes_its_place() {
        let mut h = Harness::new(&["Glow 61"]);
        let id = DeviceId("Glow 61".into());
        h.driver.preview(&id, &plugin("P", CODE), colours(&[60]));
        h.update(&LightView::default());
        h.bytes();
        let mut second = plugin("Colour 2", "");
        let mut blocks = Template::OneColour.blocks();
        blocks.light[2] = light_plugins::Slot::Fixed(2);
        second.body = Body::Blocks(blocks);
        h.driver.preview(&id, &second, colours(&[60]));
        h.update(&LightView::default());
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0], STOP, [144, 60, 2]]));
        h.driver.begin_song();
        h.driver.preview(&id, &second, colours(&[61]));
        h.driver.stop_preview();
        h.update(&view(&[62]));
        assert_eq!(h.bytes(), msgs(&[[128, 60, 0]]));
    }
}
