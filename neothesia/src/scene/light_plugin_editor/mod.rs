//! The light plug-in editor: the boxes of the message or their code, a test, and "Find the
//! colours". The model is pure ([`model`]); [`view`] draws it; this scene carries out what
//! the player did, saves and drives the keyboard.

mod colours;
mod demo;
mod graph;
mod live;
mod model;
mod view;

use std::time::{Duration, Instant};

use ::devices::{DeviceEvent, DeviceId, DeviceInfo, DeviceKind, DeviceSettings};
use light_plugins::{LightPlugin, PluginError, Template};
use midi_file::midly::MidiMessage;

use self::colours::{FindColours, KEYS};
use self::live::{Live, Source};
use self::model::{Autosave, Due, Editor, Move};
use self::view::{Action, Ask, Buttons, ViewState};
use crate::NeothesiaEvent;
use crate::community::share::ShareTarget;
use crate::context::Context;
use crate::gfx;
use crate::light_plugins::store;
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
    /// The keyboard chosen with "Use on my keyboard".
    picked: Option<DeviceId>,
    /// When "Play a test" was pressed.
    playing: Option<Instant>,
    /// The keys pressed now, and the one the blocks show.
    live: Live,
    /// The keyboard pressed keys are lit on; it stays in preview, dark, after they are let go.
    live_device: Option<DeviceId>,
    /// When the last key was pressed, for the dot on the wires.
    pressed_at: Option<Instant>,
    /// A LUMI is connected: it lights itself.
    lumi: bool,
    colours: Option<FindColours>,
    /// The keyboard shows a preview that must be stopped.
    previewing: bool,
    actions: Vec<Action>,
    /// The player asked to leave and there is nothing to save or ask.
    leaving: bool,
    started: Instant,
}

impl LightPluginEditorScene {
    /// Opens the plug-in `key`, or a new one.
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
                let device = match keyboards.as_slice() {
                    [(_, name)] => name.clone(),
                    _ => String::new(),
                };
                let editor = Editor::new(Template::SeveralColours, &device, &device);
                let mut scene = Self::with(editor, None, Buttons::Own);
                scene.keyboards = keyboards;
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
            picked: None,
            playing: None,
            live: Live::default(),
            live_device: None,
            pressed_at: None,
            lumi: false,
            colours: None,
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
                self.editor.keyboard = light_plugins::visible_text(name)
                    .chars()
                    .take(model::MAX_NAME_CHARS)
                    .collect();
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
        self.playing = None;
        self.live.release_all();
        self.live_device = None;
        self.colours = None;
        Some(NeothesiaEvent::ShareToCommunity(ShareTarget::LightPlugin(
            key,
        )))
    }

    fn take_colours(&mut self) {
        if let Some(c) = self.colours.take() {
            self.editor.use_colours(c.found());
        }
    }

    fn handle(&mut self, ctx: &mut Context, action: Action) -> Option<NeothesiaEvent> {
        let editor = &mut self.editor;
        match action {
            Action::Back => self.leave(&mut ctx.toast),
            Action::LeaveAnyway => self.leaving = true,
            Action::Rename(name) => editor.set_name(&name),
            Action::SetMode(mode) => match editor.set_mode(mode) {
                Move::Done => {}
                Move::Ask => self.view.ask(Ask::Blocks),
                Move::NoBlocks => ctx
                    .toast
                    .show("This plug-in was written as code, so it has no blocks"),
            },
            Action::BackToBlocks => editor.back_to_blocks(),
            Action::PickTemplate(t) => {
                if editor.pick_template(t) == Move::Ask {
                    self.view.ask(Ask::Template(t));
                }
            }
            Action::ApplyTemplate(t) => editor.apply_template(t),
            Action::Select(i) => editor.select(i),
            Action::Choose(choice) => editor.choose(choice),
            Action::SetNumber(n) => editor.set_number(n),
            Action::StepNumber(by) => editor.step_number(by),
            Action::AddBox => editor.add_box(),
            Action::RemoveBox => editor.remove_box(),
            Action::DarkOwn(own) => editor.set_dark_own(own),
            Action::EditMessage(message) => editor.edit_message(message),
            Action::Source(text) => editor.set_source(&text),
            Action::TogglePlay => self.toggle_play(),
            Action::FindColours => self.start_colours(),
            Action::PressScreen(key) => self.press(Source::Screen, key),
            Action::ReleaseScreen => self.live.release_source(&Source::Screen),
            Action::FocusLost => self.live.release_all(),
            Action::Answer(colour) => {
                if let Some(c) = &mut self.colours {
                    c.answer(colour);
                }
            }
            Action::AnswerBack => {
                if let Some(c) = &mut self.colours {
                    c.go_back();
                }
            }
            Action::UseColours if editor.colours_replace_message() => self.view.ask(Ask::Colours),
            Action::UseColours | Action::ReplaceWithColours => self.take_colours(),
            Action::CloseColours => self.colours = None,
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

    /// The keyboard the test and "Find the colours" play on: one that uses this plug-in, else
    /// the one picked here.
    fn target(&self, ctx: &Context) -> Option<DeviceId> {
        let uses = |id: &DeviceId| {
            self.key
                .as_ref()
                .is_some_and(|key| ctx.config.light_plugins().get(&id.0) == Some(key))
        };
        self.keyboards
            .iter()
            .find(|(id, _)| uses(id))
            .or_else(|| {
                self.keyboards
                    .iter()
                    .find(|(id, _)| self.picked.as_ref() == Some(id))
            })
            .map(|(id, _)| id.clone())
    }

    /// The keyboard "Find the colours" tries numbers on: the target, else the only one.
    fn colour_target(&self, ctx: &Context) -> Option<DeviceId> {
        live::preview_device(self.target(ctx), &Source::Screen, &self.keyboards)
    }

    fn toggle_play(&mut self) {
        self.playing = match self.playing {
            Some(_) => None,
            None => {
                // The test takes over from the player's keys.
                self.live = Live::default();
                self.live_device = None;
                Some(Instant::now())
            }
        };
    }

    fn start_colours(&mut self) {
        self.playing = None;
        self.live.release_all();
        self.live_device = None;
        self.colours = Some(FindColours::default());
    }

    /// A key went down, on a keyboard or on the screen. Ignored while finding the colours.
    fn press(&mut self, source: Source, key: u8) {
        if self.colours.is_some() {
            return;
        }
        self.playing = None;
        self.live.press(source, key);
        self.pressed_at = Some(Instant::now());
    }

    /// What the keyboard should show now, and which one. `target` is the keyboard that uses
    /// this plug-in or was picked for it.
    fn shown_on_keyboard(
        &mut self,
        target: Option<DeviceId>,
    ) -> Option<(DeviceId, LightPlugin, [Option<light_plugins::Rgb>; 128])> {
        if let Some(colours) = &self.colours {
            let mut wanted = [None; 128];
            for key in KEYS {
                wanted[usize::from(key)] = Some([0xFF; 3]);
            }
            let device = live::preview_device(target, &Source::Screen, &self.keyboards)?;
            let trial = colours.trial(&self.editor.plugin(), self.editor.blocks());
            return Some((device, trial, wanted));
        }
        let (device, wanted) = if let Some((source, _)) = self.live.lead() {
            self.live_device = live::preview_device(target, source, &self.keyboards);
            (self.live_device.clone(), self.live.lit())
        } else if let Some(since) = self.playing {
            let note = demo::note_at(since.elapsed().as_secs_f64());
            let mut wanted = [None; 128];
            wanted[usize::from(note.key)] = Some(note.colour);
            (target, wanted)
        } else {
            // Released keys go dark; the keyboard stays ready for the next press.
            let still_there = self
                .live_device
                .clone()
                .filter(|d| self.keyboards.iter().any(|(id, _)| id == d));
            (still_there, [None; 128])
        };
        Some((device?, self.previewed()?.clone(), wanted))
    }

    /// Show on the keyboard what is pressed, the test or "Find the colours", or stop doing so.
    fn drive_preview(&mut self, ctx: &mut Context) {
        let target = self.target(ctx);
        match self.shown_on_keyboard(target) {
            Some((device, plugin, wanted)) => {
                let devices = ctx.midi_input.devices();
                ctx.light_plugins.sync(&devices, &ctx.config);
                ctx.light_plugins.preview(&device, &plugin, wanted);
                self.previewing = true;
            }
            None => self.stop_preview(ctx),
        }
    }

    fn stop_preview(&mut self, ctx: &mut Context) {
        if std::mem::take(&mut self.previewing) {
            ctx.light_plugins.stop_preview();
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
        let devices = ctx.midi_input.devices();
        self.keyboards = keyboards(&devices);
        self.lumi = devices
            .iter()
            .any(|(i, s, connected)| i.kind == DeviceKind::Lumi && s.enabled && *connected);
        let mut event = None;
        for action in std::mem::take(&mut self.actions) {
            event = self.handle(ctx, action).or(event);
        }
        self.autosave(ctx);
        if self.leaving {
            self.stop_preview(ctx);
            return Some(NeothesiaEvent::Back);
        }
        self.drive_preview(ctx);
        event
    }

    fn render(&mut self, ctx: &mut Context) {
        let actions = if let Some(colours) = &self.colours {
            let connected = self.colour_target(ctx).is_some();
            view::draw_colours(&mut self.view, colours, connected)
        } else {
            let props = view::Props {
                editor: &self.editor,
                status: self.autosave.status(self.editor.revision()),
                error_line: self.autosave.error.as_ref().and_then(|e| e.line),
                playing: self
                    .playing
                    .map(|since| demo::note_at(since.elapsed().as_secs_f64())),
                buttons: self.buttons,
                live: &self.live,
                pulse: self.pressed_at.and_then(|at| {
                    live::pulse(
                        at.elapsed().as_secs_f32(),
                        crate::ui::theme::reduce_motion(),
                    )
                }),
                hint: live::hint(self.keyboards.len(), self.lumi),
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
                        self.press(source, key.as_int());
                    }
                    MidiMessage::NoteOn { key, .. } | MidiMessage::NoteOff { key, .. } => {
                        self.live.release(&source, key.as_int());
                    }
                    _ => {}
                }
            }
            DeviceEvent::Disconnected(id) => {
                self.live.release_source(&Source::Device(id.clone()));
            }
            _ => {}
        }
    }

    fn on_window_close(&mut self, ctx: &mut Context) {
        self.close(&mut ctx.toast);
        self.stop_preview(ctx);
    }
}

#[cfg(test)]
#[path = "scene_tests.rs"]
mod scene_tests;
