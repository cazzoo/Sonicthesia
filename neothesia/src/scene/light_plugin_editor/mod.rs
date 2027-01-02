//! The light plug-in editor: the set-up assistant, the "If ... then ..." rules, the code, and a
//! small song to try them. The set-up ([`setup`]), the rules' words ([`words`]), the song
//! ([`practice`]) and the edited plug-in ([`model`]) are pure; [`view`] and [`setup_view`] draw
//! them; this scene carries out what the player did, saves and drives the keyboard.

mod colours;
mod keys;
mod model;
mod practice;
mod setup;
mod setup_view;
mod view;
mod words;

use platform::time::{Duration, Instant};

use ::devices::{DeviceEvent, DeviceId, DeviceInfo, DeviceKind, DeviceSettings};
use light_plugins::{Body, LightPlugin, PluginError, Rgb, apply};
use midi_file::midly::MidiMessage;
use neothesia_core::config::Config;

use self::keys::{Keys, Source, hand_colour, left_of, preview_device};
use self::model::{Autosave, Due, Editor};
use self::practice::Practice;
use self::setup::{From, Setup, Step};
use self::view::{Action, Ask, Buttons, Tab, ViewState};
use crate::NeothesiaEvent;
use crate::community::server_url::server_url;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::gfx;
use crate::light_plugins::{LightPluginDriver, store};
use crate::scene::ply_scene::{PlyScene, SceneLayout};
use crate::ui::toast::ToastManager;

/// The connected, enabled keyboards a plug-in can light (the LUMI lights itself).
pub fn keyboards(devices: &[(DeviceInfo, DeviceSettings, bool)]) -> Vec<(DeviceId, String)> {
    devices
        .iter()
        .filter(|(i, s, connected)| i.kind == DeviceKind::Midi && s.enabled && *connected)
        .map(|(i, _, _)| (i.id.clone(), i.name.clone()))
        .collect()
}

/// The set-up assistant while it is open.
#[derive(Default)]
struct Assistant {
    setup: Setup,
    /// Opened by "New": closing it early leaves, and its result brings the starting rules.
    fresh: bool,
    /// The keys held while it is open.
    keys: Keys,
}

/// What the keyboard is shown: which one, with which plug-in, and the colour of each key.
type Shown = (DeviceId, LightPlugin, [Option<Rgb>; 128]);

/// A plug-in to give a keyboard.
type Assignment = (DeviceId, String);

pub struct LightPluginEditorScene {
    editor: Editor,
    /// The last version that passed the check: what the keyboard is shown.
    good: Option<LightPlugin>,
    /// The file's name once saved.
    key: Option<String>,
    buttons: Buttons,
    autosave: Autosave,
    view: ViewState,
    keyboards: Vec<(DeviceId, String)>,
    /// The connected LUMI keyboards: they light themselves.
    lumis: Vec<DeviceId>,
    /// The keyboard chosen with "Use on my keyboard" or by the set-up.
    picked: Option<DeviceId>,
    assistant: Option<Assistant>,
    /// The song under the tabs and the keys held on it.
    practice: Practice,
    /// Where the last key was pressed, and the keyboard the preview is on.
    last_source: Source,
    live_device: Option<DeviceId>,
    /// The keyboard shows a preview that must be stopped.
    previewing: bool,
    actions: Vec<Action>,
    /// The player asked to leave and there is nothing to save or ask.
    leaving: bool,
    started: Instant,
}

impl LightPluginEditorScene {
    /// Opens the plug-in `key`, or the set-up of a new one.
    pub fn new(ctx: &mut Context, key: Option<String>) -> Self {
        let keyboards = keyboards(&ctx.midi_input.devices());
        let loaded = key.as_deref().map(store::load);
        match loaded {
            Some(Ok(plugin)) => {
                // A community plug-in is kept under its uploader's name.
                let community = key.as_deref().is_some_and(|k| k.contains('@'));
                let buttons = if community {
                    Buttons::Community
                } else {
                    Buttons::Own
                };
                let picked = key.as_deref().and_then(|key| {
                    keyboards
                        .iter()
                        .find(|(id, _)| {
                            ctx.config
                                .light_plugins()
                                .get(&id.0)
                                .is_some_and(|k| k == key)
                        })
                        .map(|(id, _)| id.clone())
                });
                let mut scene = Self::with(Editor::open(plugin, community), key, buttons);
                scene.picked = picked;
                scene.keyboards = keyboards;
                scene
            }
            other => {
                if let Some(Err(e)) = other {
                    ctx.toast
                        .warning(format!("Could not open the plug-in: {e}"));
                }
                let mut scene = Self::with(Editor::new("", ""), None, Buttons::Own);
                scene.keyboards = keyboards;
                scene.start_setup(true);
                scene
            }
        }
    }

    fn with(editor: Editor, key: Option<String>, buttons: Buttons) -> Self {
        let checked = editor.check();
        let good = checked.is_ok().then(|| editor.plugin());
        let autosave = Autosave::new(checked.err());
        let mut view = ViewState::default();
        view.code.set_text(&editor.code_text());
        Self {
            editor,
            good,
            key,
            buttons,
            autosave,
            view,
            keyboards: Vec::new(),
            lumis: Vec::new(),
            picked: None,
            assistant: None,
            practice: Practice::default(),
            last_source: Source::Screen,
            live_device: None,
            previewing: false,
            actions: Vec::new(),
            leaving: false,
            started: Instant::now(),
        }
    }

    /// Check the plug-in as it is now; a good one becomes the version the keyboard is shown.
    fn check(&mut self) {
        let result = self.editor.check();
        if result.is_ok() {
            self.good = Some(self.editor.plugin());
        }
        self.autosave.checked(self.editor.revision(), result);
    }

    fn previewed(&self) -> Option<&LightPlugin> {
        self.good.as_ref()
    }

    /// Keep what is pending before the window closes or the profile changes, also a name still
    /// being typed.
    fn close(&mut self, toast: &mut ToastManager) {
        if let Some(name) = self.view.take_typed_name() {
            self.editor.set_name(&name);
        }
        if self.autosave.unsaved(self.editor.revision()) && self.editor.check().is_ok() {
            self.save(toast);
        }
    }

    /// Write the plug-in if it passes the check. Errors are said in a toast.
    fn save(&mut self, toast: &mut ToastManager) -> bool {
        if self.editor.read_only {
            return self.key.is_some();
        }
        self.check();
        if self.autosave.error.is_some() {
            return false;
        }
        match store::save(self.key.as_deref(), &self.editor.plugin()) {
            Ok(key) => {
                // A new plug-in takes its id from the file.
                self.editor.id = key.clone();
                self.key = Some(key);
                self.autosave.checked(self.editor.revision(), Ok(()));
                self.autosave.saved(self.editor.revision());
                true
            }
            Err(e) => {
                toast.error(format!("Could not save the plug-in: {e}"));
                // Still unsaved, so leaving asks; not tried again until the next change.
                let error = PluginError {
                    line: None,
                    message: format!("Could not save the plug-in: {e}"),
                };
                self.autosave.checked(self.editor.revision(), Err(error));
                false
            }
        }
    }

    /// The last good version, or nothing for an untouched plug-in.
    fn leave(&mut self, toast: &mut ToastManager) {
        if !self.autosave.unsaved(self.editor.revision()) || self.save(toast) {
            self.leaving = true;
        } else {
            self.view.ask(Ask::Leave);
        }
    }

    /// The saved key, for actions that need a file.
    fn saved_key(&mut self, toast: &mut ToastManager) -> Option<String> {
        let ready = if self.key.is_none() || self.autosave.unsaved(self.editor.revision()) {
            self.save(toast)
        } else {
            true
        };
        if !ready {
            toast.warning("Fix the mistake in the plug-in first");
        }
        ready.then(|| self.key.clone()).flatten()
    }

    fn use_on(&mut self, ctx: &mut Context, device: DeviceId) {
        let Some(key) = self.saved_key(&mut ctx.toast) else {
            return;
        };
        // The keyboard it is made for, unless one is already named.
        if let Some((_, name)) = self.keyboards.iter().find(|(id, _)| *id == device) {
            if self.editor.keyboard.is_empty() && !self.editor.read_only {
                self.editor.keyboard = model::clean_name(name);
                if let Err(e) = store::save(Some(&key), &self.editor.plugin()) {
                    log::warn!("Plug-in keyboard name not saved: {e}");
                }
            }
            ctx.toast.success(format!(
                "\u{201c}{}\u{201d} now lights {name}",
                self.editor.name
            ));
        }
        ctx.config.set_light_plugin(&device.0, Some(&key));
        ctx.config.save();
        self.picked = Some(device);
    }

    /// Save what is pending and go to the Share dialog; a broken plug-in is refused.
    fn share(&mut self, toast: &mut ToastManager) -> Option<NeothesiaEvent> {
        if !self.editor.read_only && self.editor.check().is_err() {
            toast.warning("This plug-in has a mistake. Fix it before you share it");
            return None;
        }
        let key = self.saved_key(toast)?;
        // Nothing keeps playing behind the dialog.
        self.release_keys();
        Some(NeothesiaEvent::ShareToCommunity(ShareTarget::LightPlugin(
            key,
        )))
    }

    /// Forget the held keys without moving the song, and the keyboard they were lit on.
    fn release_keys(&mut self) {
        self.practice.keys.release_all();
        self.live_device = None;
        self.last_source = Source::Screen;
        if let Some(a) = &mut self.assistant {
            a.keys.release_all();
        }
    }

    /// "Set up the lights": code written by hand is only replaced after a yes.
    fn request_setup(&mut self) {
        if self.editor.read_only {
        } else if self.editor.code_edited() {
            self.view.ask(Ask::Replace);
        } else {
            self.start_setup(false);
        }
    }

    fn start_setup(&mut self, fresh: bool) {
        self.release_keys();
        self.view.close_picker();
        self.assistant = Some(Assistant {
            fresh,
            ..Assistant::default()
        });
    }

    /// Back, Escape or "Done". A new plug-in whose set-up is not finished is left, unsaved.
    fn close_setup(&mut self) {
        let Some(a) = &self.assistant else {
            return;
        };
        if a.fresh && a.setup.step() != Step::Ready {
            self.leaving = true;
        } else {
            self.release_keys();
            self.assistant = None;
        }
    }

    /// An answer in the assistant. When it finishes the plug-in, the plug-in is saved and
    /// returned with the keyboard it was made on.
    fn answer_setup(
        &mut self,
        toast: &mut ToastManager,
        answer: impl FnOnce(&mut Setup),
    ) -> Option<Assignment> {
        let a = self.assistant.as_mut()?;
        let before = a.setup.step();
        answer(&mut a.setup);
        if before == Step::Ready || a.setup.step() != Step::Ready {
            return None;
        }
        let (fresh, device) = (a.fresh, a.setup.device()?.clone());
        let blocks = a.setup.result()?.clone();
        a.keys.release_all();
        self.editor.set_up(blocks, fresh);
        if let Some((_, name)) = self.keyboards.iter().find(|(id, _)| *id == device) {
            if self.editor.keyboard.is_empty() {
                self.editor.set_keyboard(name);
            }
            if self.editor.name == model::NEW_NAME {
                self.editor.set_name(name);
            }
        }
        self.picked = Some(device.clone());
        if !self.save(toast) {
            return None;
        }
        Some((device, self.key.clone()?))
    }

    fn handle(&mut self, ctx: &mut Context, action: Action) -> Option<NeothesiaEvent> {
        match action {
            Action::Back => self.leave(&mut ctx.toast),
            Action::LeaveAnyway => self.leaving = true,
            Action::Rename(name) => self.editor.set_name(&name),
            Action::Source(text) => self.editor.set_source(&text),
            Action::AddRule => {
                if let Some(i) = self.editor.add_rule() {
                    self.view.pick(i, words::Part::When);
                }
            }
            Action::RemoveRule(i) => self.editor.remove_rule(i),
            Action::MoveRuleUp(i) => self.editor.move_rule_up(i),
            Action::SetWord(i, word) => self.editor.set_word(i, word),
            Action::PressScreen(key) => self.press(Source::Screen, From::Screen, key),
            Action::ReleaseScreen(key) => self.release(&Source::Screen, key),
            Action::FocusLost => self.release_keys(),
            Action::SetUp => self.request_setup(),
            Action::StartSetUp => self.start_setup(false),
            Action::CloseSetUp => self.close_setup(),
            Action::Skip => {
                self.release_keys();
                self.assistant = None;
            }
            Action::BuildMyself => {
                self.release_keys();
                self.assistant = None;
                self.view.tab = Tab::Code;
            }
            Action::SearchCommunity => {
                self.close(&mut ctx.toast);
                self.stop_preview(&mut ctx.light_plugins);
                return Some(NeothesiaEvent::ShowCommunityPlugins);
            }
            Action::Setup(reply) => {
                let assigned = self.answer_setup(&mut ctx.toast, |s| reply.apply(s));
                // "Your keyboard is ready": songs light it from now on.
                if let Some((device, key)) = assigned {
                    ctx.config.set_light_plugin(&device.0, Some(&key));
                    ctx.config.save();
                }
            }
            Action::Share => return self.share(&mut ctx.toast),
            Action::UseOnKeyboard => match self.keyboards.as_slice() {
                [] => ctx.toast.warning("Connect your keyboard first"),
                [(device, _)] => {
                    let device = device.clone();
                    self.use_on(ctx, device);
                }
                several => {
                    let width = gfx::virtual_size().0;
                    self.view.choose_keyboard(several, width);
                }
            },
            Action::UseOn(device) => self.use_on(ctx, device),
            Action::MakeCopy => {
                let mut plugin = self.editor.plugin();
                plugin.name = format!("{} (copy)", plugin.name)
                    .chars()
                    .take(model::MAX_NAME_CHARS)
                    .collect();
                match store::save(None, &plugin) {
                    Ok(key) => {
                        plugin.id = key.clone();
                        self.editor = Editor::open(plugin, false);
                        self.key = Some(key);
                        self.buttons = Buttons::Own;
                        let checked = self.editor.check();
                        self.good = checked.is_ok().then(|| self.editor.plugin());
                        self.autosave = Autosave::new(checked.err());
                        self.picked = None;
                    }
                    Err(e) => ctx.toast.error(format!("Could not copy the plug-in: {e}")),
                }
            }
        }
        None
    }

    /// The keyboard the song is shown on: one that uses this plug-in, else the one picked here.
    fn target(&self, ctx: &Context) -> Option<DeviceId> {
        let uses = |id: &DeviceId| {
            self.key
                .as_ref()
                .is_some_and(|key| ctx.config.light_plugins().get(&id.0) == Some(key))
        };
        let picked = |id: &DeviceId| self.picked.as_ref() == Some(id);
        self.keyboards
            .iter()
            .find(|(id, _)| picked(id))
            .or_else(|| self.keyboards.iter().find(|(id, _)| uses(id)))
            .map(|(id, _)| id.clone())
    }

    /// A key went down, on a keyboard or on the screen.
    fn press(&mut self, source: Source, from: From, key: u8) {
        match &mut self.assistant {
            Some(a) => {
                a.setup.press(from, key);
                a.keys.press(source, key, false);
            }
            None => {
                self.last_source = source.clone();
                self.practice.press(source, key);
            }
        }
    }

    fn release(&mut self, source: &Source, key: u8) {
        match &mut self.assistant {
            Some(a) => {
                a.keys.release(source, key);
            }
            None => self.practice.release(source, key),
        }
    }

    /// Where a press on `device` comes from, for the set-up.
    fn origin_of(&self, device: &DeviceId) -> From {
        if self.lumis.contains(device) {
            From::Lumi
        } else if self.keyboards.iter().any(|(id, _)| id == device) {
            From::Keyboard(device.clone())
        } else {
            From::Other
        }
    }

    fn sync_devices(&mut self, devices: &[(DeviceInfo, DeviceSettings, bool)]) {
        self.keyboards = keyboards(devices);
        self.lumis = devices
            .iter()
            .filter(|(i, s, connected)| i.kind == DeviceKind::Lumi && s.enabled && *connected)
            .map(|(i, _, _)| i.id.clone())
            .collect();
        // Switched off in the settings counts as gone, like unplugged.
        if let Some(device) = self.assistant.as_ref().and_then(|a| a.setup.device())
            && !self.keyboards.iter().any(|(id, _)| id == device)
        {
            let device = device.clone();
            self.unplug(&device);
        }
    }

    fn unplug(&mut self, device: &DeviceId) {
        let source = Source::Device(device.clone());
        self.practice.keys.release_source(&source);
        if let Some(a) = &mut self.assistant {
            a.keys.release_source(&source);
            a.setup.unplug(device);
        }
    }

    /// What the keyboard should show now, and which one. `target` is the keyboard that uses
    /// this plug-in or was picked for it.
    fn shown_on_keyboard(&mut self, target: Option<DeviceId>) -> Option<Shown> {
        let connected = |id: &DeviceId| self.keyboards.iter().any(|(k, _)| k == id);
        if let Some(a) = &self.assistant {
            let device = a.setup.device().filter(|d| connected(d))?.clone();
            let mut wanted = [None; 128];
            return match a.setup.trial() {
                Some(blocks) => {
                    wanted[usize::from(a.setup.key())] = Some([0xFF; 3]);
                    let trial = LightPlugin {
                        body: Body::Blocks(blocks),
                        rules: Vec::new(),
                        ..self.editor.plugin()
                    };
                    Some((device, trial, wanted))
                }
                None if a.setup.step() == Step::Ready => {
                    for held in a.keys.held() {
                        wanted[usize::from(held.key)] = Some(hand_colour(left_of(held.key)));
                    }
                    Some((device, self.previewed()?.clone(), wanted))
                }
                None => None,
            };
        }
        let device = preview_device(target, &self.last_source, &self.keyboards)
            .or_else(|| self.live_device.clone().filter(|d| connected(d)));
        self.live_device = device.clone();
        let wanted = apply(self.editor.rules(), &self.practice.events()).lit;
        Some((device?, self.previewed()?.clone(), wanted))
    }

    /// Show on the keyboard what the page shows, or stop doing so.
    fn drive_preview(
        &mut self,
        driver: &mut LightPluginDriver,
        devices: &[(DeviceInfo, DeviceSettings, bool)],
        config: &Config,
        target: Option<DeviceId>,
    ) {
        match self.shown_on_keyboard(target) {
            Some((device, plugin, wanted)) => {
                driver.sync(devices, config);
                driver.preview(&device, &plugin, wanted);
                self.previewing = true;
            }
            None => self.stop_preview(driver),
        }
    }

    fn stop_preview(&mut self, driver: &mut LightPluginDriver) {
        if std::mem::take(&mut self.previewing) {
            driver.stop_preview();
        }
    }

    fn autosave(&mut self, ctx: &mut Context) {
        let revision = self.editor.revision();
        match self
            .autosave
            .poll(revision, self.started.elapsed().as_secs_f64())
        {
            Due::Nothing => {}
            Due::Check => {
                self.check();
            }
            Due::Save => {
                self.save(&mut ctx.toast);
            }
        }
    }
}

impl PlyScene for LightPluginEditorScene {
    fn route(&self) -> Option<crate::nav::Route> {
        // A new plug-in that was never saved is not a page to come back to.
        self.key
            .clone()
            .map(|key| crate::nav::Route::LightPluginEditor { key })
    }

    fn layout(&self) -> SceneLayout {
        SceneLayout::FullFlex
    }

    fn update(&mut self, ctx: &mut Context, _delta: Duration) -> Option<NeothesiaEvent> {
        self.sync_devices(&ctx.midi_input.devices());
        let mut event = None;
        for action in std::mem::take(&mut self.actions) {
            event = self.handle(ctx, action).or(event);
        }
        self.autosave(ctx);
        if self.leaving {
            self.stop_preview(&mut ctx.light_plugins);
            return Some(NeothesiaEvent::Back);
        }
        if event.is_none() {
            let target = self.target(ctx);
            let devices = ctx.midi_input.devices();
            self.drive_preview(&mut ctx.light_plugins, &devices, &ctx.config, target);
        }
        event
    }

    fn render(&mut self, _ctx: &mut Context) {
        let actions = if let Some(a) = &self.assistant {
            let props = setup_view::Props {
                setup: &a.setup,
                keys: &a.keys,
                keyboard: a.setup.device().and_then(|d| {
                    self.keyboards
                        .iter()
                        .find(|(id, _)| id == d)
                        .map(|(_, name)| name.as_str())
                }),
                connected: !self.keyboards.is_empty(),
                community: server_url().is_some(),
            };
            setup_view::draw(&mut self.view, &props)
        } else {
            let props = view::Props {
                editor: &self.editor,
                status: self.autosave.status(self.editor.revision()),
                error_line: self.autosave.error.as_ref().and_then(|e| e.line),
                buttons: self.buttons,
                practice: &self.practice,
                connected: !self.keyboards.is_empty(),
            };
            view::draw(&mut self.view, &props)
        };
        self.actions.extend(actions);
    }

    fn handle_device_event(&mut self, event: &DeviceEvent) {
        match event {
            DeviceEvent::Midi {
                device, message, ..
            } if device.0 != ::devices::MIC_ID => {
                let source = Source::Device(device.clone());
                match *message {
                    MidiMessage::NoteOn { key, vel } if vel.as_int() > 0 => {
                        let from = self.origin_of(device);
                        self.press(source, from, key.as_int());
                    }
                    MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                        self.release(&source, key.as_int());
                    }
                    _ => {}
                }
            }
            DeviceEvent::Disconnected(id) => {
                self.keyboards.retain(|(k, _)| k != id);
                self.unplug(id);
            }
            _ => {}
        }
    }

    fn on_window_close(&mut self, ctx: &mut Context) {
        self.close(&mut ctx.toast);
        self.stop_preview(&mut ctx.light_plugins);
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod scene_tests;
