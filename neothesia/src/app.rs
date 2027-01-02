//! The app: pages, navigation, devices and the LUMI, run as an eframe app.

use std::time::Duration;

use crate::gfx::prelude::*;
use neothesia_core::utils::resources::{installation_data_dir, set_active_profile_dir};

// Use existing modules from crate root
use crate::NeothesiaEvent;
use crate::context::Context;
use crate::nav::{History, Route, RouteKey};
use crate::profiles::{Players, ProfileRequest};
use crate::scene::profile_picker::Picker;
use crate::scene::{
    PlyFreeplayScene, PlyPlayingScene, PlyScene, PlySongLibraryScene, PlySongSelectedScene,
    ScoreScene,
};
use crate::song::Song;
use crate::ui::toast::ToastKind;

struct Sonicthesia {
    // Fields drop in this order: the scene goes first, while the outputs it silences and the
    // player's folder it writes a draft to are still there.
    current_scene: Box<dyn PlyScene>,
    context: Context,
    event_queue: Vec<NeothesiaEvent>,
    /// Pages the player left, for Back.
    history: History<Route>,
    /// Drops microphone notes the game itself is sounding.
    mic_guard: crate::mic_filter::MicGuard,
    /// Letter keys played as notes while the setting is on.
    computer_keyboard: crate::computer_keyboard::ComputerKeyboard,
    /// A song scene is the current scene (celebrations wait while this is true).
    song_playing: bool,
    /// The page change in progress, if any.
    transition: Option<crate::ui::shell::transition::Transition>,
    /// Direction of the navigation event being handled.
    nav_direction: crate::ui::shell::transition::Direction,
    /// A scene was swapped since the last render: the global Escape skips that frame.
    scene_changed: bool,
    /// The operating system's light or dark setting, as the last frame saw it.
    system_theme: Option<egui::Theme>,
    /// The sidebar's player popover and New player form.
    switcher: crate::ui::shell::switcher::Switcher,
    /// The player is a child: the app is kids mode, and shows no grown-up notices.
    kids: bool,
    /// The song file given on the command line has been opened.
    opened_song: bool,
}

/// Where a navigation event leads: `Some(Some(page))` opens a page, `Some(None)` a screen
/// that is not a page (playing, score, lesson cards), `None` is not a navigation.
fn destination(event: &NeothesiaEvent) -> Option<Option<RouteKey>> {
    use NeothesiaEvent as E;
    Some(match event {
        E::ShowHome => Some(RouteKey::Home),
        E::ShowSongLibrary(_) => Some(RouteKey::Library),
        E::ShowSongSelected { song, .. } | E::ShowSongWithLoop { song, .. } => {
            Some(RouteKey::Song(crate::nav::song_key(song)))
        }
        E::ShowCourses => Some(RouteKey::Courses(None)),
        E::ShowCourse(id) => Some(RouteKey::Courses(Some(id.clone()))),
        E::StartPractice => Some(RouteKey::Practice),
        E::ShowProfile => Some(RouteKey::Profile),
        E::ShowCreate { .. } => Some(RouteKey::Create),
        E::ShowKidsEditor(_) => Some(RouteKey::KidsEditor),
        E::ShowCommunity
        | E::ShowKidsCommunity
        | E::ShowCommunityPlugins
        | E::ShowPlayer(_)
        | E::ShareToCommunity(_) => Some(RouteKey::Community),
        E::ShowSettings | E::ShowSettingsSection(_) => Some(RouteKey::Settings),
        E::FreePlay(_) => Some(RouteKey::FreePlay),
        E::StartSession { .. }
        | E::StartLesson { .. }
        | E::StartDrill { .. }
        | E::StartLessonRung { .. }
        | E::LessonRungDone { .. }
        | E::ShowMicCalibration
        | E::ShowLightPluginEditor { .. }
        | E::ShowGetSpaceBack
        | E::ShowScore { .. } => None,
        E::Back
        | E::ResumeFromSettings
        | E::FinishFirstRun
        | E::LeaveKids
        | E::ShowFirstRun
        | E::ShowGetSpaceBackFromSetup
        | E::ContinueFirstRun
        | E::MidiInput { .. } => return None,
    })
}

/// How this app came to be built.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Launch {
    /// At launch, with one player.
    Direct,
    /// At launch, after "Who's playing?".
    Picker,
    /// A change of player in the running window.
    Switch,
}

/// The screen a new app shows first.
#[derive(Debug, PartialEq, Eq)]
enum FirstScreen {
    Home,
    FirstRun,
    /// The page of the song file given on the command line.
    Song,
    /// Kids mode.
    Kids,
}

/// A child always starts in kids mode. Otherwise a song file skips setup on a launch straight
/// into the app (the documented CLI-song first launch). A player chosen on the picker who still
/// needs setup gets it instead of the song.
fn first_screen(
    is_kids: bool,
    has_song: bool,
    needs_first_run: bool,
    through_picker: bool,
) -> FirstScreen {
    if is_kids {
        return FirstScreen::Kids;
    }
    match (has_song, needs_first_run) {
        (true, true) if through_picker => FirstScreen::FirstRun,
        (true, _) => FirstScreen::Song,
        (false, true) => FirstScreen::FirstRun,
        (false, false) => FirstScreen::Home,
    }
}

/// The play time of the player whose data is in `dir` when they are a child. The Default
/// player, whose folder is `root`, never is.
fn child_minutes(dir: &std::path::Path, root: &std::path::Path) -> Option<u32> {
    (dir != root)
        .then(|| crate::profiles::kids_minutes(dir))
        .flatten()
}

/// What a child's own settings start with: a softer volume, the computer keyboard as a
/// piano (there is no setup to turn it on in), and setup still to run should a grown-up
/// turn kids mode off.
fn child_defaults(config: &mut neothesia_core::config::Config) {
    config.set_audio_gain(CHILD_GAIN);
    config.set_use_computer_keyboard(true);
    config.restart_setup();
}

const CHILD_GAIN: f32 = 0.7;

/// Shown once after the player list had to be rebuilt.
const REGISTRY_REPAIRED: &str =
    "The player list was damaged and has been rebuilt. Check the player names in Settings.";

const SWITCH_FAILED: &str = "Could not switch player. Check that the profile folder can be opened.";

/// What a failed change of player tells the user: what is wrong with a new name, else a
/// short message (the full error goes to the log).
fn switch_error_message(request: &ProfileRequest, error: &str) -> String {
    match request {
        ProfileRequest::Create { name, .. }
            if crate::profiles::validate_name(name.trim()).is_err() =>
        {
            format!("Could not switch player: {error}")
        }
        _ => SWITCH_FAILED.to_string(),
    }
}

/// Run `attempt` up to `tries` times, `pause` apart, until it succeeds.
fn with_retries<T>(
    tries: u32,
    pause: Duration,
    mut attempt: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    for _ in 1..tries {
        match attempt() {
            Ok(value) => return Ok(value),
            Err(e) => log::warn!("{e}; trying again"),
        }
        platform::task::sleep(pause);
    }
    attempt()
}

/// A deep link to a Settings section sets the section Settings shows.
fn apply_deep_link(event: &NeothesiaEvent, section: &mut crate::scene::settings::SettingsSection) {
    if let NeothesiaEvent::ShowSettingsSection(s) = event {
        *section = *s;
    }
}

/// The page Back leads to: the most recent history entry that is not `current`, or Home when
/// the history is empty. Home is the root, so Back from Home with nothing left stays on Home.
fn back_target(history: &mut History<Route>, current: Option<&RouteKey>) -> Route {
    history.back(current).unwrap_or(Route::Home)
}

/// Forget a paused song and where it stopped.
fn clear_resume<S>(song: &mut Option<S>, playback_time: &mut Option<f32>) {
    *song = None;
    *playback_time = None;
}

/// Back does nothing on Home: it is the history root, and its Back is hidden. Without this the
/// history would reopen an older page under it.
fn back_is_noop(current: Option<&RouteKey>) -> bool {
    matches!(current, Some(RouteKey::Home))
}

/// The output gain when leaving a page: the song volume only when a song resumes, else the
/// main volume the user set.
fn gain_on_leave(resuming: bool, audio: f32, playback: f32) -> f32 {
    if resuming { playback } else { audio }
}

/// Whether a page shows a Back arrow: never on Home, nor when there is nothing to go back to.
// Used by the shell's page header (a later 0c task).
#[allow(dead_code)]
fn shows_back(route: &Route, history_len: usize) -> bool {
    !matches!(route, Route::Home) && history_len > 0
}

/// Escape on a shell scene means Back, unless the kit overlay closed on it, a focused widget
/// claimed it, or something consumed it earlier this frame. Call inside the kit frame, after
/// the scene rendered.
pub(crate) fn escape_goes_back(
    layout: crate::scene::ply_scene::SceneLayout,
    scene_changed_this_frame: bool,
) -> bool {
    should_handle_global_escape(scene_changed_this_frame, layout)
        && crate::ui::kit::focus::consume_unclaimed(KeyCode::Escape)
}

/// The global Escape applies to shell scenes only, and not on a frame where the scene changed:
/// a legacy scene that already took this Escape (returning Back) handed over to the new scene.
fn should_handle_global_escape(
    scene_changed_this_frame: bool,
    layout: crate::scene::ply_scene::SceneLayout,
) -> bool {
    !scene_changed_this_frame && matches!(layout, crate::scene::ply_scene::SceneLayout::Shell(_))
}

/// Run `draw` clipped to the shell's content rect and shifted `dx` px (the page slide), so a
/// sliding page never paints over the sidebar. Without a rect (scenes outside the shell) it
/// only shifts.
fn with_content_clip(content: Option<crate::ui::layout::Rect>, dx: f32, draw: impl FnOnce()) {
    if let Some(r) = content {
        // Before the offset: the clip stays on the content area while the page slides in it.
        crate::gfx::push_clip(r.x, r.y, r.w, r.h);
    }
    if dx != 0.0 {
        crate::gfx::set_paint_offset(dx);
    }
    draw();
    crate::gfx::clear_paint_offset();
    if content.is_some() {
        crate::gfx::pop_clip();
    }
}

/// A sidebar click is a reselect only when the current page is that item's own page. Song
/// details sits under Library in the sidebar but is a different page, so Library navigates.
fn sidebar_click_is_reselect(
    item: crate::ui::shell::SidebarItem,
    active: crate::ui::shell::SidebarItem,
    current: Option<&Route>,
) -> bool {
    match current {
        Some(route) => route.key() == item.route().key(),
        None => item == active,
    }
}

/// Resuming a song from Home is a navigation: remember Home so Back from the play view returns
/// to it. Resuming from Settings (a paused song) is not.
fn record_resume(history: &mut History<Route>, from: Option<Route>) {
    if matches!(from, Some(Route::Home | Route::Song(_))) {
        history.leave(from, None);
    }
}

/// The virtual width a scene with `layout` gets in a `screen_w` × `screen_h` window.
fn virtual_width_for_layout(
    layout: crate::scene::ply_scene::SceneLayout,
    screen_w: f32,
    screen_h: f32,
) -> f32 {
    match layout {
        crate::scene::ply_scene::SceneLayout::Letterbox => crate::gfx::VIRTUAL_W,
        crate::scene::ply_scene::SceneLayout::Shell(_)
        | crate::scene::ply_scene::SceneLayout::FullFlex
        | crate::scene::ply_scene::SceneLayout::Stage => {
            crate::gfx::virtual_width_for(screen_w, screen_h)
        }
    }
}

impl Sonicthesia {
    /// The app of the player whose folder is active (see `set_active_profile_dir`).
    /// A song file given on the command line opens at launch only.
    fn new(launch: Launch) -> Self {
        // Before the context exists: it may write the settings file.
        let settings_file_existed = neothesia_core::config::Config::settings_file_exists();
        let own_settings_existed =
            neothesia_core::utils::resources::settings_ron().is_some_and(platform::fs::exists);
        let child = neothesia_core::utils::resources::user_config_dir()
            .zip(installation_data_dir())
            .and_then(|(dir, root)| child_minutes(&dir, &root));
        let mut context = Context::new();
        if child.is_some() && !own_settings_existed {
            child_defaults(&mut context.config);
            context.config.save();
        }
        // A song file given on the command line opens its page (Back leads Home);
        // otherwise the app starts on Home.
        let song = if child.is_none() && launch != Launch::Switch && std::env::args().len() > 1 {
            Song::from_env(&context)
        } else {
            None
        };
        let home = Box::new(crate::scene::home::HomeScene::new(&mut context));
        let mut app = Self {
            context,
            current_scene: home,
            event_queue: Vec::new(),
            history: History::default(),
            mic_guard: Default::default(),
            computer_keyboard: Default::default(),
            song_playing: false,
            transition: None,
            nav_direction: crate::ui::shell::transition::Direction::Forward,
            scene_changed: false,
            system_theme: None,
            switcher: Default::default(),
            kids: child.is_some(),
            opened_song: false,
        };
        if dev_kit() {
            // Dev only: start on the Kit gallery instead of the Library or a song page.
            app.set_scene(Box::new(crate::scene::kit_gallery::KitGalleryScene::new()));
            return app;
        }
        let needs_first_run = app.context.config.needs_first_run(settings_file_existed);
        match (
            first_screen(
                child.is_some(),
                song.is_some(),
                needs_first_run,
                launch == Launch::Picker,
            ),
            song,
        ) {
            (FirstScreen::Kids, _) => {
                let scene =
                    crate::scene::kids::KidsScene::new(&mut app.context, child.unwrap_or_default());
                app.set_scene(Box::new(scene));
            }
            (FirstScreen::Song, Some(song)) => {
                app.opened_song = true;
                app.history.leave(Some(Route::Home), None);
                app.open(Route::Song(Box::new(song)));
            }
            (FirstScreen::FirstRun, _) => {
                // Written now, so a quit half way through shows setup again next time.
                app.context.config.set_setup_completed(false);
                app.context.config.save();
                app.set_scene(Box::new(crate::scene::first_run::FirstRunScene::new()));
            }
            _ => app.open(Route::Home),
        }
        app
    }

    /// This frame's virtual width, from the scene's layout and the live window size. Used by
    /// both `update` and `render`, so hit-testing and drawing agree.
    fn frame_virtual_w(&self) -> f32 {
        virtual_width_for_layout(
            self.current_scene.layout(),
            crate::gfx::screen_width(),
            crate::gfx::screen_height(),
        )
    }

    /// Apply the player's theme, motion and text size for this frame. `system` is the
    /// operating system's light or dark setting, when the window reports one.
    fn apply_ui_prefs(&mut self, system: Option<egui::Theme>) {
        self.system_theme = system;
        let prefs = crate::ui::theme::ui_prefs(
            &self.context.config,
            self.context.theme_env,
            self.context.reduce_motion_env,
        );
        let frame = crate::ui::theme::frame_prefs(&prefs, system, self.current_scene.layout());
        crate::ui::theme::apply_frame_prefs(frame);
    }

    /// The notes the computer keyboard played this frame.
    fn computer_keyboard_messages(&mut self) -> Vec<midi_file::midly::MidiMessage> {
        let enabled = self.context.config.use_computer_keyboard();
        let blocked = crate::ui::kit::focus::text_focused()
            || crate::gfx::command_down()
            || crate::gfx::ctrl_down();
        let (pressed, released) = crate::gfx::piano_keys(enabled && !blocked);
        self.computer_keyboard
            .frame(&pressed, &released, blocked, enabled)
    }

    /// Remember the keyboard layout that key presses revealed, saving only when it changed.
    fn learn_keyboard_layout(&mut self) {
        if let Some(layout) = crate::gfx::take_detected_layout()
            && self.context.config.set_detected_keyboard_layout(layout)
        {
            self.context.config.save();
        }
    }

    fn update(&mut self, delta: Duration) {
        // Before anything reads the pointer: update-time hit-testing uses the flexible width.
        crate::gfx::set_virtual_width(self.frame_virtual_w());
        self.context.ply_input_handler.update();
        self.context.window_state.update();
        self.context.output_manager.update();
        for notice in self.context.output_manager.take_notices() {
            match notice.kind {
                crate::output_manager::NoticeKind::Warning => {
                    self.context.toast.warning(notice.text)
                }
                crate::output_manager::NoticeKind::Error => self.context.toast.error(notice.text),
            }
        }
        if crate::profiles::take_repair_notice() {
            self.context.toast.error(REGISTRY_REPAIRED);
        }
        if self.context.pump_community() && !self.in_play() {
            self.context.fresh_progress();
            self.current_scene.on_data_changed(&mut self.context);
        }

        let drops_wanted = !self.in_play() && !self.kids;
        self.context.take_in_files(drops_wanted);

        let scan_result = self.context.library_scan.as_mut().and_then(|s| s.poll());
        match scan_result {
            Some(Ok(n)) => {
                self.context.library_scan = None;
                self.current_scene.on_library_updated(&mut self.context);
                self.context.community.library_scanned();
                if !self.kids && !self.context.quiet_scan {
                    self.context.toast.show(format!("Library: {n} songs"));
                }
            }
            Some(Err(e)) => {
                self.context.library_scan = None;
                log::warn!("Song library scan failed: {e}");
                self.context.toast.show("Library scan failed".to_string());
            }
            None => {}
        }

        // A toast or overlay owns the pointer over its rect: legacy scenes must not see a
        // press there (the kit reads the raw input and still does).
        crate::ui::kit::suppress_legacy_pointer_if_blocked(crate::virtual_resolution::vmouse());

        // Before the scene reads keys: the piano letters are the keyboard's while it is on.
        let keyboard_messages = self.computer_keyboard_messages();
        self.learn_keyboard_layout();

        if let Some(event) = self.current_scene.update(&mut self.context, delta) {
            self.event_queue.push(event);
        }

        // Poll all enabled devices and route their events
        let mut events = self.context.midi_input.poll();
        // The computer keyboard routes like any other MIDI keyboard, right after the devices.
        let now = platform::time::Instant::now();
        events.extend(
            keyboard_messages
                .into_iter()
                .map(|message| devices::DeviceEvent::Midi {
                    device: devices::DeviceId(
                        crate::computer_keyboard::COMPUTER_KEYBOARD_ID.into(),
                    ),
                    channel: 0,
                    message,
                    at: now,
                }),
        );
        if !events.is_empty() {
            let mic_latency_ms = self.context.midi_input.mic_latency_ms();
            let names: std::collections::HashMap<devices::DeviceId, String> = if events
                .iter()
                .any(|e| matches!(e, devices::DeviceEvent::Disconnected(_)))
            {
                self.context
                    .midi_input
                    .devices()
                    .into_iter()
                    .map(|(info, ..)| (info.id, info.name))
                    .collect()
            } else {
                Default::default()
            };
            for (index, event) in events.iter().enumerate() {
                if matches!(event, devices::DeviceEvent::Disconnected(id) if id.0 == devices::MIC_ID)
                {
                    self.mic_guard.reset();
                }
                self.current_scene.handle_device_event(event);
                let routed = crate::device_routing::route(
                    event,
                    self.context.midi_input.settings(),
                    &names,
                    mic_latency_ms,
                );
                // Feedback guard: the microphone must not score what the game itself sounds.
                if routed.from_mic
                    && let Some((_, message)) = &routed.to_scene
                {
                    let now = crate::mic_filter::now_secs();
                    let keep = crate::mic_filter::with_sounding(|s| {
                        self.mic_guard.keep(s, message, now, mic_latency_ms)
                    });
                    if !keep {
                        continue;
                    }
                }
                if let Some((channel, message)) = routed.to_scene {
                    let at = match event {
                        devices::DeviceEvent::Midi { at, .. } => *at,
                        _ => platform::time::Instant::now(),
                    };
                    self.current_scene.handle_midi_event_stamped(
                        channel,
                        &message,
                        at,
                        routed.time_offset_secs,
                        routed.from_mic,
                    );
                }
                if let Some((channel, message)) = routed.to_synth {
                    if !routed.from_mic
                        && matches!(message, midi_file::midly::MidiMessage::NoteOn { .. })
                    {
                        // Any player key ends the preview.
                        self.context.output_manager.cancel_preview();
                    }
                    let message = if routed.from_mic {
                        message
                    } else {
                        crate::device_routing::touch_adjusted(self.context.config.touch(), message)
                    };
                    let conn = self.context.output_manager.connection();
                    if routed.from_mic {
                        conn.midi_event_untracked(channel.into(), message);
                    } else if !self.context.midi_input.was_sounded(index) {
                        conn.midi_event(channel.into(), message);
                    }
                }
                match routed.toast {
                    Some((ToastKind::Success, text)) => self.context.toast.success(text),
                    Some((ToastKind::Warning, text)) => self.context.toast.warning(text),
                    Some((_, text)) => self.context.toast.show(text),
                    None => {}
                }
                if routed.to_lumi {
                    self.context.lumi.on_device_event(event);
                    if !matches!(event, devices::DeviceEvent::SysEx { .. }) {
                        let devices = self.context.midi_input.devices();
                        self.context.light_plugins.on_device_event(event);
                        self.context
                            .light_plugins
                            .sync(&devices, &self.context.config);
                        self.context.lumi.sync(&devices);
                        self.context.lumi_excuse =
                            crate::lumi_driver::excuse_out_of_range(&devices);
                    }
                }
            }
        }
        if platform::caps().sound_keys_on_arrival {
            crate::live_play::set(
                self.context.output_manager.connection(),
                self.context.midi_input.settings(),
                self.context.config.touch(),
            );
        }
        if self.context.celebration.poll(self.song_playing) {
            self.context.lumi.celebrate(platform::time::Instant::now());
        }
        self.pump_lights();
        self.context
            .midi_input
            .persist_new_devices(&mut self.context.config);

        // Process events
        while let Some(event) = self.event_queue.pop() {
            self.handle_event(event);
        }

        // Last: a song finished this frame is saved before a sync reads it.
        let shell_page = matches!(
            self.current_scene.layout(),
            crate::scene::ply_scene::SceneLayout::Shell(_)
        );
        self.context
            .space_tick(self.in_play(), shell_page, self.kids);
    }

    /// A song, a lesson rung or Free Play is on screen.
    fn in_play(&self) -> bool {
        self.song_playing
            || self.current_scene.layout() == crate::scene::ply_scene::SceneLayout::Stage
    }

    /// Run the LUMI and plug-in drivers once and send what they produced.
    fn pump_lights(&mut self) {
        let now = platform::time::Instant::now();
        let view = match self.context.lumi_view.take() {
            Some(view) => view,
            None => self.context.lumi.celebration_view(now).unwrap_or_default(),
        };
        let out = self.context.lumi.update(now, &view);
        for (id, bytes) in out {
            if let Err(e) = self.context.midi_input.send(&id, &bytes) {
                log::debug!("[LUMI] send to {id} failed: {e}");
            }
        }
        if let Some(notice) = self.context.lumi.take_notice() {
            self.context.toast.show(notice);
        }
        let view = self.context.light_view.take().unwrap_or_default();
        for (id, bytes) in self.context.light_plugins.update(now, &view) {
            // An unplugged keyboard cannot be told anything.
            if let Err(e) = self.context.midi_input.send(&id, &bytes) {
                log::debug!("[plug-in] send to {id} failed: {e}");
            }
        }
        if let Some(notice) = self.context.light_plugins.take_notice() {
            self.context.toast.warning(notice);
        }
    }

    /// Leave API mode and darken plug-in keyboards before the app exits.
    fn shutdown(&mut self) {
        self.current_scene.on_window_close(&mut self.context);
        crate::live_play::clear();
        self.context.output_manager.connection().stop_all();
        self.context.output_manager.keyboard_connection().stop_all();
        self.context.lumi.end_song(platform::time::Instant::now());
        self.context.lumi_view = None;
        self.context.light_plugins.end_song();
        self.context.light_view = None;
        self.pump_lights();
    }

    /// Song scenes light the keyboards; every other scene releases them.
    fn sync_lumi_lifecycle(&mut self, event: &NeothesiaEvent) {
        let starts_song = matches!(
            event,
            NeothesiaEvent::StartSession { .. }
                | NeothesiaEvent::ResumeFromSettings
                | NeothesiaEvent::StartLessonRung { .. }
        );
        if matches!(event, NeothesiaEvent::MidiInput { .. }) {
            return;
        }
        self.song_playing = starts_song;
        let now = platform::time::Instant::now();
        if starts_song {
            let devices = self.context.midi_input.devices();
            self.context.lumi_excuse = crate::lumi_driver::excuse_out_of_range(&devices);
            self.context.lumi.sync(&devices);
            self.context.lumi.begin_song(now);
            self.context
                .light_plugins
                .sync(&devices, &self.context.config);
            self.context.light_plugins.begin_song();
        } else {
            self.context.lumi.end_song(now);
            self.context.light_plugins.end_song();
        }
    }

    /// Build the scene for a page.
    fn open(&mut self, route: Route) {
        let ctx = &mut self.context;
        let scene: Box<dyn PlyScene> = match route {
            Route::Home => Box::new(crate::scene::home::HomeScene::new(ctx)),
            // Reads Home's pending search once.
            Route::Library => Box::new(PlySongLibraryScene::new(ctx)),
            Route::Song(song) => Box::new(PlySongSelectedScene::new(*song, ctx)),
            Route::Courses { course: Some(id) } => {
                Box::new(crate::scene::course::CourseScene::new(ctx, id))
            }
            Route::Courses { course: None } => Box::new(crate::scene::learn::LearnScene::new(
                ctx,
                crate::scene::learn::view::TAB_COURSES,
            )),
            Route::Practice => Box::new(crate::scene::learn::LearnScene::new(
                ctx,
                crate::scene::learn::view::TAB_TODAY,
            )),
            Route::Profile => Box::new(crate::scene::ProfileScene::new(ctx)),
            Route::Create => Box::new(crate::scene::create::CreateScene::new(ctx, None)),
            Route::KidsEditor(draft) => {
                Box::new(crate::scene::create::kids::KidsEditorScene::new(draft))
            }
            Route::Community => Box::new(crate::scene::community::CommunityScene::new(ctx, None)),
            Route::Settings => Box::new(crate::scene::settings::SettingsScene::new(ctx)),
            // Reads the plug-in again: sharing may have changed its keyboard.
            Route::LightPluginEditor { key } => Box::new(
                crate::scene::light_plugin_editor::LightPluginEditorScene::new(ctx, Some(key)),
            ),
            Route::FreePlay(song) => Box::new(PlyFreeplayScene::new(song.map(|s| *s), ctx)),
        };
        let mut scene = scene;
        let key = scene.route().map(|r| r.key());
        let label = self
            .history
            .peek_back(key.as_ref())
            .map_or("Home", Route::back_label);
        scene.set_back_label(label);
        self.set_scene(scene);
    }

    /// Forget the history and open Home (finishing or skipping first-run).
    fn reset_to_home(&mut self) {
        self.history = History::default();
        // A paused song does not outlive setup.
        clear_resume(
            &mut self.context.resume_song,
            &mut self.context.resume_playback_time,
        );
        self.open(Route::Home);
    }

    /// Switch scenes; the kit forgets focus, tweens and overlays of the old one.
    fn set_scene(&mut self, scene: Box<dyn PlyScene>) {
        crate::ui::kit::reset();
        crate::ui::shell::set_nav_locked(false);
        self.switcher.close();
        self.current_scene.on_leave(&mut self.context);
        self.transition = crate::ui::shell::transition::should_transition(
            &self.current_scene.layout(),
            &scene.layout(),
        )
        .then(|| crate::ui::shell::transition::Transition::new(self.nav_direction));
        self.current_scene = scene;
        self.scene_changed = true;
        // The new scene may draw with another layout: the first frame must already use its
        // theme and text size.
        self.apply_ui_prefs(self.system_theme);
    }

    /// Remember the page being left; false when the event would reopen the current page.
    fn record_navigation(&mut self, event: &NeothesiaEvent) -> bool {
        let Some(to) = destination(event) else {
            return true;
        };
        let from = self.current_scene.route();
        if to.is_some() && from.as_ref().map(Route::key) == to {
            return false;
        }
        if !matches!(to, Some(RouteKey::Settings)) {
            // Leaving a paused song for anything but Settings: it will not be resumed.
            self.context.resume_song = None;
            self.context.resume_playback_time = None;
        }
        log::debug!(
            "nav: leave {:?} for {:?}",
            from.as_ref().map(Route::key),
            to
        );
        self.history.leave(from, to.as_ref());
        true
    }

    /// A lesson's Back goes to the page it was started from: the newest history entry, which
    /// `record_navigation` has just pushed.
    fn set_lesson_leave(&mut self) {
        let origin = self.history.peek_back(None);
        self.context.lesson_leave = Some(crate::scene::courses::lesson_data::Leave::from_origin(
            origin,
        ));
    }

    fn handle_event(&mut self, event: NeothesiaEvent) {
        // Before the repeat check: a deep link on the open Settings page still switches section.
        apply_deep_link(&event, &mut self.context.settings_section);
        if !self.record_navigation(&event) {
            return;
        }
        self.nav_direction = if matches!(event, NeothesiaEvent::Back) {
            crate::ui::shell::transition::Direction::Back
        } else {
            crate::ui::shell::transition::Direction::Forward
        };
        self.sync_lumi_lifecycle(&event);
        if matches!(
            event,
            NeothesiaEvent::ShowScore { .. } | NeothesiaEvent::LessonRungDone { .. }
        ) {
            self.context.community.song_finished();
        }
        if !matches!(
            event,
            NeothesiaEvent::MidiInput { .. } | NeothesiaEvent::LeaveKids
        ) {
            // Day rollover: streak evaluation and new daily challenges.
            self.context.progress_touch();
        }
        match event {
            NeothesiaEvent::StartSession {
                song,
                config,
                loop_secs,
            } => {
                self.context.run_rewards.clear();
                log::info!("🎯 EVENT: StartSession '{}'", song.file.name);
                self.context.resume_playback_time = None;
                self.context.session = config;
                let mut scene = PlyPlayingScene::new(song, &self.context.session);
                scene.set_hands(self.context.session.hand_selection);
                if let Some((start, end)) = loop_secs {
                    scene.set_loop(start, end);
                }
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::FreePlay(song) => {
                log::info!(
                    "🎯 EVENT: FreePlay with song: {:?}",
                    song.as_ref().map(|s| &s.file.name)
                );
                self.open(Route::FreePlay(song.map(Box::new)));
            }
            NeothesiaEvent::Back
                if back_is_noop(self.current_scene.route().map(|r| r.key()).as_ref()) => {}
            NeothesiaEvent::Back => {
                // Back from a song or lesson: the song's own gain no longer applies.
                let gain = gain_on_leave(
                    false,
                    self.context.config.audio_gain(),
                    self.context.config.playback_gain(),
                );
                self.context.output_manager.connection().set_gain(gain);
                let current = self.current_scene.route().map(|r| r.key());
                let route = back_target(&mut self.history, current.as_ref());
                log::debug!("nav: back from {:?} to {:?}", current, route.key());
                if current != Some(route.key()) {
                    self.open(route);
                }
            }
            NeothesiaEvent::ShowHome => self.open(Route::Home),
            // The app is replaced by the picker between two frames.
            NeothesiaEvent::LeaveKids => self.context.leave_kids = true,
            NeothesiaEvent::FinishFirstRun => {
                self.context.config.set_setup_completed(true);
                self.context.config.save();
                self.reset_to_home();
            }
            NeothesiaEvent::ShowFirstRun => {
                self.context.config.restart_setup();
                self.context.config.save();
                self.set_scene(Box::new(crate::scene::first_run::FirstRunScene::new()));
            }
            NeothesiaEvent::ShowSettings | NeothesiaEvent::ShowSettingsSection(_) => {
                self.open(Route::Settings)
            }
            NeothesiaEvent::ShowCourses => self.open(Route::Courses { course: None }),
            NeothesiaEvent::ShowCourse(id) => self.open(Route::Courses { course: Some(id) }),
            NeothesiaEvent::StartPractice => self.open(Route::Practice),
            NeothesiaEvent::StartLesson {
                course_id,
                lesson_id,
            } => {
                self.set_lesson_leave();
                match crate::scene::courses::LessonScene::begin(
                    &mut self.context,
                    &course_id,
                    &lesson_id,
                ) {
                    Some(scene) => self.set_scene(Box::new(scene)),
                    None => self.event_queue.push(NeothesiaEvent::Back),
                }
            }
            NeothesiaEvent::StartDrill { song_path, section } => {
                self.set_lesson_leave();
                match crate::scene::courses::LessonScene::begin_drill(
                    &mut self.context,
                    &song_path,
                    &section,
                ) {
                    Some(scene) => self.set_scene(Box::new(scene)),
                    None => self.event_queue.push(NeothesiaEvent::Back),
                }
            }
            NeothesiaEvent::StartLessonRung { song, play } => {
                self.context.resume_playback_time = None;
                self.set_scene(Box::new(PlyPlayingScene::new_lesson(song, play)));
            }
            NeothesiaEvent::LessonRungDone { accuracy } => {
                match crate::scene::courses::LessonScene::after_rung(&mut self.context, accuracy) {
                    Some(scene) => self.set_scene(Box::new(scene)),
                    None => self.event_queue.push(NeothesiaEvent::Back),
                }
            }
            NeothesiaEvent::ShowProfile => self.open(Route::Profile),
            NeothesiaEvent::ShowCreate { open: None } => self.open(Route::Create),
            NeothesiaEvent::ShowCreate { open: Some(path) } => {
                let scene = crate::scene::create::CreateScene::new(&mut self.context, Some(path));
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowKidsEditor(draft) => self.open(Route::KidsEditor(draft)),
            NeothesiaEvent::ShowCommunity => self.open(Route::Community),
            NeothesiaEvent::ShowKidsCommunity => {
                let scene = crate::scene::community::CommunityScene::for_kids(&mut self.context);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowGetSpaceBack => {
                let scene = crate::scene::space_back::SpaceBackScene::new(&mut self.context, false);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowGetSpaceBackFromSetup => {
                let scene = crate::scene::space_back::SpaceBackScene::new(&mut self.context, true);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ContinueFirstRun => {
                let scene = crate::scene::first_run::FirstRunScene::at_keyboard();
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowCommunityPlugins => {
                let scene = crate::scene::community::CommunityScene::for_plugins(&mut self.context);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowPlayer(nick) => {
                let scene =
                    crate::scene::community::CommunityScene::for_player(&mut self.context, nick);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShareToCommunity(target) => {
                let scene =
                    crate::scene::community::CommunityScene::new(&mut self.context, Some(target));
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowLightPluginEditor { key } => {
                let scene = crate::scene::light_plugin_editor::LightPluginEditorScene::new(
                    &mut self.context,
                    key,
                );
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ShowMicCalibration => {
                let scene = crate::scene::MicCalibrationScene::new(&self.context);
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::ResumeFromSettings => {
                record_resume(&mut self.history, self.current_scene.route());
                // Return directly to playing scene with resume state
                if let (Some(song), Some(resume_time)) = (
                    self.context.resume_song.take(),
                    self.context.resume_playback_time.take(),
                ) {
                    let gain = gain_on_leave(
                        true,
                        self.context.config.audio_gain(),
                        self.context.config.playback_gain(),
                    );
                    self.context.output_manager.connection().set_gain(gain);
                    log::info!(
                        "🎯 EVENT: ResumeFromSettings to play at {:.1}s",
                        resume_time
                    );
                    let mut scene =
                        PlyPlayingScene::new_resumed(song, resume_time, &self.context.session);
                    scene.set_hands(self.context.session.hand_selection);
                    scene.restore_hands_switched(self.context.resume_counted_from.take());
                    self.set_scene(Box::new(scene));
                } else {
                    // Settings was not opened from a paused song: plain Back.
                    self.event_queue.push(NeothesiaEvent::Back);
                }
            }
            NeothesiaEvent::ShowSongLibrary(_) => self.open(Route::Library),
            NeothesiaEvent::ShowSongSelected { song, entry: _ } => {
                self.open(Route::Song(Box::new(song)));
            }
            NeothesiaEvent::ShowSongWithLoop { song, bars } => {
                self.open(Route::Song(Box::new(song)));
                self.current_scene.set_loop_bars(bars);
            }
            NeothesiaEvent::ShowScore { song, score_data } => {
                self.context.resume_playback_time = None;
                let repo = &self.context.song_library_db;
                let id = match (song.song_id, song.path.as_deref()) {
                    (Some(id), _) => Some(id),
                    (None, Some(path)) => crate::song_library::results::resolve_song_id(repo, path)
                        .map_err(|e| log::warn!("Could not resolve song in library: {e}"))
                        .ok(),
                    (None, None) => {
                        log::info!("Song has no file path; score not saved");
                        None
                    }
                };
                // Read the best earlier score before this run is saved.
                let previous_best = id
                    .and_then(|id| {
                        crate::song_library::SongRepository::get_best_score(repo, id)
                            .ok()
                            .flatten()
                    })
                    .map(|best| best.score);
                let saves = crate::song_library::results::counts_as_high_score(
                    self.context.session.hand_selection,
                );
                // A one-hand run still counts as a play; only the high score is skipped.
                if let Some((id, Err(e))) = id.map(|id| {
                    (
                        id,
                        crate::song_library::results::record_result(repo, id, &score_data, saves),
                    )
                }) {
                    log::warn!("Failed to save score for song {id}: {e}");
                }
                let mut scene = ScoreScene::new(song, score_data);
                scene.set_previous_best(previous_best);
                scene.set_progress(
                    std::mem::take(&mut self.context.run_rewards),
                    self.context.progress.as_ref().map(|e| e.snapshot()),
                );
                self.set_scene(Box::new(scene));
            }
            NeothesiaEvent::MidiInput { channel, message } => {
                self.current_scene.handle_midi_event(channel, &message);
            }
        }
    }

    fn render(&mut self) {
        let width = self.frame_virtual_w();
        canvas_frame(width, || self.draw_page(width));
    }

    /// The sidebar, the page, and what goes over them.
    fn draw_page(&mut self, width: f32) {
        use crate::ui::kit::focus;
        use crate::ui::shell::switcher::{OWNED_KEYS, SwitcherAction};
        // Inside the gfx frame: texture uploads need its egui context.
        self.context.images.poll();
        let layout = self.current_scene.layout();
        let mut shell = None;
        if let crate::scene::ply_scene::SceneLayout::Shell(active) = layout {
            let parts = crate::ui::shell::shell_layout(width);
            shell = Some(parts);
            crate::ui::shell::set_content_rect(Some(parts.content));
            let device = crate::ui::shell::device_status(&self.context.midi_input.devices());
            match crate::ui::shell::sidebar(&parts, active, &device, &self.context.players) {
                Some(crate::ui::shell::SidebarHit::Item(item)) => {
                    if sidebar_click_is_reselect(item, active, self.current_scene.route().as_ref())
                    {
                        self.current_scene.on_reselect();
                    } else {
                        self.event_queue.push(item.event());
                    }
                }
                Some(crate::ui::shell::SidebarHit::DeviceCard) => {
                    self.event_queue.push(NeothesiaEvent::ShowSettingsSection(
                        crate::scene::settings::SettingsSection::Devices,
                    ));
                }
                Some(crate::ui::shell::SidebarHit::SwitchPlayer) => {
                    self.switcher.open(&self.context.players);
                }
                None => {}
            }
        } else {
            crate::ui::shell::set_content_rect(None);
            self.switcher.close();
        }
        // The switcher is drawn after the page: its keys are kept from the page until then.
        let held = self
            .switcher
            .is_open()
            .then(|| focus::hold_keys(&OWNED_KEYS));
        // The offset wraps the scene alone, so the sidebar, toasts and overlays never move.
        let slide = self.transition.as_ref().and_then(|t| t.state());
        if slide.is_none() {
            self.transition = None;
        }
        let content = matches!(layout, crate::scene::ply_scene::SceneLayout::Shell(_))
            .then(crate::ui::shell::content_rect);
        let scene = &mut self.current_scene;
        let context = &mut self.context;
        with_content_clip(content, slide.map_or(0.0, |(dx, _)| dx), || {
            scene.render(context)
        });
        if let Some((_, alpha)) = slide {
            // The live content rect, so a resize mid-transition is picked up at once.
            let r = crate::ui::shell::content_rect();
            let mut bg: crate::gfx::Color = crate::ui::theme::theme().bg.into();
            bg.a = alpha;
            crate::gfx::draw_rectangle(r.x, r.y, r.w, r.h, bg);
        }
        let scene_changed = std::mem::take(&mut self.scene_changed);
        if escape_goes_back(self.current_scene.layout(), scene_changed) {
            self.event_queue.push(NeothesiaEvent::Back);
        }
        // A scene that returned between set_clip and clear_clip must not clip what follows.
        crate::gfx::clear_clip();
        // Tooltips go under the switcher and the toasts.
        crate::ui::kit::draw_deferred_tooltips();
        if let Some(held) = held {
            focus::release_keys(&held);
        }
        if let Some(parts) = shell {
            let opener = crate::ui::shell::switch_id();
            match self.switcher.draw(&parts, &self.context.players, opener) {
                Some(SwitcherAction::Switch(id)) => {
                    self.context.profile_request = Some(ProfileRequest::Switch(id));
                }
                Some(SwitcherAction::Create { name, kids }) => {
                    self.context.profile_request = Some(ProfileRequest::Create { name, kids });
                }
                Some(SwitcherAction::Manage) => {
                    self.event_queue.push(NeothesiaEvent::ShowSettingsSection(
                        crate::scene::settings::SettingsSection::Profiles,
                    ));
                }
                None => {}
            }
        }
        show_start_up_notices(&mut self.context.toast, self.kids);
        self.context.toast.render();
        let now = get_time();
        if let Some(toast) = self.context.progress_toasts.update(now).cloned() {
            crate::progress::toasts::draw(&toast, now);
        }
    }
}

/// One frame on a virtual canvas `width` wide: the kit frame around `draw`, then the bars
/// around the canvas.
fn canvas_frame(width: f32, draw: impl FnOnce()) {
    crate::virtual_resolution::clear_page();
    crate::virtual_resolution::setup_camera(width);
    crate::ui::kit::begin_frame();
    draw();
    crate::ui::kit::end_frame();
    set_default_camera();
    crate::virtual_resolution::clear_letterbox();
}

const NO_CONFIG_FOLDER: &str = "Sonicthesia cannot find a folder for your files. Set the \
                                HOME (or APPDATA) variable and start it again.";
const PLAYERS_NOT_LOADED: &str = "The player list could not be loaded. Playing as Default.";

/// Point every per-player path at the player chosen last. Call before the first
/// [`Sonicthesia`] is built.
fn activate_selected_profile() {
    let Some(root) = installation_data_dir() else {
        log::error!("{NO_CONFIG_FOLDER}");
        eprintln!("{NO_CONFIG_FOLDER}");
        platform::process::exit(1);
    };
    set_active_profile_dir(Some(selected_profile_dir(&root)));
}

/// The folder of the player chosen last; Default's, with a notice, when the list of players
/// cannot be loaded or rebuilt.
fn selected_profile_dir(root: &std::path::Path) -> std::path::PathBuf {
    // A passing read error at launch must not stop the app.
    let profiles = with_retries(3, Duration::from_millis(200), || {
        crate::profiles::ProfileStore::open(root)
    });
    match profiles {
        Ok(profiles) => profiles.active().data_dir.clone(),
        Err(e) => {
            log::error!("could not load local profiles: {e}");
            crate::context::notify(PLAYERS_NOT_LOADED);
            root.to_path_buf()
        }
    }
}

/// The messages queued while saved data was read, as toasts that stay until closed. A child's
/// screen is not the place for them: they wait.
fn show_start_up_notices(toast: &mut crate::ui::toast::ToastManager, kids: bool) {
    if let Some(notice) = platform::storage::take_notice() {
        crate::context::notify(notice);
    }
    if !kids {
        for notice in crate::context::take_notices() {
            toast.error(notice);
        }
    }
}

/// Whether the app starts on "Who's playing?". The dev gallery never does.
fn starts_on_picker(players: usize, dev_kit: bool) -> bool {
    players > 1 && !dev_kit
}

/// The first screen. The active profile folder must be set.
fn launch_stage() -> Stage {
    let players = installation_data_dir()
        .map(|root| Players::read(&root))
        .unwrap_or_default();
    if starts_on_picker(players.list.len(), dev_kit()) {
        Stage::Picking(Box::new(Picker::new(&players)))
    } else {
        Stage::Running(Box::new(Sonicthesia::new(Launch::Direct)))
    }
}

/// `SONICTHESIA_DEV_KIT=1`: start on the Kit gallery.
fn dev_kit() -> bool {
    std::env::var("SONICTHESIA_DEV_KIT").as_deref() == Ok("1")
}

/// What the window is showing.
enum Stage {
    /// Choosing a player at launch: no app yet.
    Picking(Box<Picker>),
    Running(Box<Sonicthesia>),
    /// Between two players: the old app is gone and the new one is not built yet.
    Swapping,
}

/// Runs [`Sonicthesia`] inside eframe and keeps the frame statistics.
struct EguiApp {
    app: Stage,
    stats: crate::frame_stats::FrameStats,
    log_every: Option<f64>,
    last_log: f64,
    last_frame: platform::time::Instant,
    shut_down: bool,
    /// Some app of this run opened the command-line song.
    song_opened: bool,
}

impl EguiApp {
    fn frame(&mut self, cpu: Duration) {
        let app = match &mut self.app {
            Stage::Running(app) => app,
            Stage::Picking(picker) => {
                let width = crate::gfx::virtual_width_for(
                    crate::gfx::screen_width(),
                    crate::gfx::screen_height(),
                );
                canvas_frame(width, || picker.render(width));
                return;
            }
            Stage::Swapping => return,
        };
        let delta = self.last_frame.elapsed();
        self.last_frame = platform::time::Instant::now();

        if is_key_pressed(KeyCode::F3) {
            self.stats.visible = !self.stats.visible;
        }

        let t0 = platform::time::Instant::now();
        app.update(delta);
        let t1 = platform::time::Instant::now();
        app.render();
        self.stats.draw();
        let t2 = platform::time::Instant::now();
        self.stats.push(crate::frame_stats::Frame {
            total: delta,
            update: t1 - t0,
            render: t2 - t1,
            cpu,
        });

        if let Some(every) = self.log_every
            && get_time() - self.last_log >= every
        {
            self.last_log = get_time();
            eprintln!(
                "[FRAME] t={:.0}s scene={} {} rss={}MB",
                self.last_log,
                app.current_scene.debug_name(),
                self.stats.label(),
                crate::frame_stats::rss_mb().map_or("?".into(), |m| format!("{m:.0}"))
            );
        }
    }

    /// Carry out a change of player, between two frames. The whole app is replaced (or
    /// built, from the picker); the window, fonts, logger and frame statistics stay.
    fn switch_profile_if_requested(&mut self) {
        let (request, running) = match &mut self.app {
            Stage::Running(app) => (
                app.context.profile_request.take(),
                Some(app.context.players.active.as_str()),
            ),
            Stage::Picking(picker) => (picker.request.take(), None),
            Stage::Swapping => return,
        };
        let Some(request) = request else {
            return;
        };
        let prepared = installation_data_dir()
            .ok_or_else(|| "could not resolve the Sonicthesia config directory".to_string())
            .and_then(|root| crate::profiles::prepare(&root, running, &request));
        let target = match prepared {
            Ok(Some(target)) => target,
            Ok(None) => return,
            Err(e) => {
                log::warn!("Could not switch player: {e}");
                let message = switch_error_message(&request, &e);
                match &mut self.app {
                    Stage::Running(app) => app.context.toast.error(message),
                    Stage::Picking(picker) => picker.toast.error(message),
                    Stage::Swapping => {}
                }
                return;
            }
        };
        log::info!("Switching to profile {}", target.id);
        // A song given on the command line opens once, after a choice on the picker.
        let at_launch = matches!(self.app, Stage::Picking(_)) && !self.song_opened;
        self.drop_app();
        set_active_profile_dir(Some(target.data_dir));
        let launch = if at_launch {
            Launch::Picker
        } else {
            Launch::Switch
        };
        let app = Sonicthesia::new(launch);
        self.song_opened |= app.opened_song;
        self.app = Stage::Running(Box::new(app));
        self.shut_down = false;
        self.last_frame = platform::time::Instant::now();
    }

    /// Shut the running app down and drop it, leaving [`Stage::Swapping`]. It is dropped
    /// before anything else is built: MIDI ports, audio and the microphone are exclusive,
    /// and the old settings and draft are saved to the old folder.
    fn drop_app(&mut self) {
        self.shutdown();
        self.app = Stage::Swapping;
        platform::dialog::accept_drops(None);
        crate::mic_filter::clear_output();
        crate::ui::kit::reset();
        crate::ui::shell::set_nav_locked(false);
    }

    /// After a grown-up closed kids mode: back to "Who's playing?", between two frames. The
    /// child's folder stays the active one, as at a launch where they played last.
    fn leave_kids_if_requested(&mut self) {
        if !matches!(&self.app, Stage::Running(app) if app.context.leave_kids) {
            return;
        }
        self.drop_app();
        // Unreadable players still give the picker, with "New player" alone.
        let players = installation_data_dir()
            .map(|root| Players::read(&root))
            .unwrap_or_default();
        self.app = Stage::Picking(Box::new(Picker::new(&players)));
        // The next app must be shut down too.
        self.shut_down = false;
    }

    /// Leave LUMI API mode once, however the app ends.
    fn shutdown(&mut self) {
        if let Stage::Running(app) = &mut self.app
            && !std::mem::replace(&mut self.shut_down, true)
        {
            app.shutdown();
        }
    }
}

impl eframe::App for EguiApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        crate::gfx::begin_frame(&ctx);
        // CPU time of the previous frame, egui's own work included.
        let cpu = Duration::from_secs_f32(frame.info().cpu_usage.unwrap_or(0.0));
        match &mut self.app {
            Stage::Running(app) => app.apply_ui_prefs(ctx.system_theme()),
            Stage::Picking(picker) => {
                crate::ui::theme::apply_frame_prefs(picker.frame_prefs(ctx.system_theme()));
            }
            Stage::Swapping => {}
        }
        self.frame(cpu);
        crate::gfx::end_frame();
        if platform::caps().soft_keyboard && crate::ui::kit::focus::typing() {
            ask_for_keyboard(&ctx);
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            self.shutdown();
        } else {
            self.leave_kids_if_requested();
            self.switch_profile_if_requested();
        }
        // The game animates every frame; vsync paces it.
        ctx.request_repaint();
    }

    #[cfg(target_arch = "wasm32")]
    fn as_any_mut(&mut self) -> Option<&mut dyn std::any::Any> {
        Some(self)
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.shutdown();
    }
}

/// Tells the browser that text is wanted, so that a phone shows its keyboard. The desktop
/// app does not ask: it would turn its input methods on.
fn ask_for_keyboard(ctx: &egui::Context) {
    let rect = egui::Rect::from_center_size(ctx.content_rect().center(), egui::vec2(1.0, 20.0));
    ctx.output_mut(|o| {
        o.ime = Some(egui::output::IMEOutput {
            purpose: egui::IMEPurpose::Normal,
            rect,
            cursor_rect: rect,
            should_interrupt_composition: false,
        });
    });
}

/// OpenGL by default; `SONICTHESIA_RENDERER=wgpu` uses wgpu (Vulkan, Metal, DX12).
#[cfg(not(target_arch = "wasm32"))]
fn renderer() -> eframe::Renderer {
    match std::env::var("SONICTHESIA_RENDERER").as_deref() {
        Ok("wgpu") => eframe::Renderer::Wgpu,
        _ => eframe::Renderer::Glow,
    }
}

pub fn main() {
    // Warnings and errors only by default; RUST_LOG (e.g. RUST_LOG=info) still overrides.
    platform::init_logging();

    crate::lumi_driver::panic_hook::install();

    run_window();
}

/// The app as `eframe` starts it, in a window or on a page.
fn create_app(cc: &eframe::CreationContext<'_>) -> EguiApp {
    cc.egui_ctx.set_fonts(crate::gfx::font_definitions());
    activate_selected_profile();
    let app = launch_stage();
    let song_opened = matches!(&app, Stage::Running(app) if app.opened_song);
    EguiApp {
        app,
        song_opened,
        stats: crate::frame_stats::FrameStats::default(),
        log_every: crate::frame_stats::log_interval_from_env(),
        last_log: get_time(),
        last_frame: platform::time::Instant::now(),
        shut_down: false,
    }
}

/// In a browser the page decides when to start: see [`web`].
#[cfg(target_arch = "wasm32")]
fn run_window() {}

#[cfg(not(target_arch = "wasm32"))]
fn run_window() {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Neothesia")
            .with_inner_size([1280.0, 720.0])
            .with_min_inner_size([640.0, 360.0]),
        renderer: renderer(),
        ..Default::default()
    };

    let result = eframe::run_native(
        "Neothesia",
        options,
        Box::new(|cc| Ok(Box::new(create_app(cc)))),
    );
    if let Err(e) = result {
        log::error!("The window could not be opened: {e}");
        eprintln!("The window could not be opened: {e}");
        platform::process::exit(1);
    }
}

#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(test)]
mod tests {
    #[test]
    fn the_picker_opens_with_two_players_or_more() {
        assert!(!super::starts_on_picker(0, false));
        assert!(!super::starts_on_picker(1, false));
        assert!(super::starts_on_picker(2, false));
        assert!(!super::starts_on_picker(2, true));
    }

    #[test]
    fn a_song_file_skips_setup_only_without_the_picker() {
        use super::FirstScreen::{FirstRun, Home, Kids, Song};
        for (has_song, needs_setup, through_picker, screen) in [
            (false, false, false, Home),
            (false, false, true, Home),
            (false, true, false, FirstRun),
            (false, true, true, FirstRun),
            (true, false, false, Song),
            (true, false, true, Song),
            (true, true, false, Song),
            (true, true, true, FirstRun),
        ] {
            assert_eq!(
                super::first_screen(false, has_song, needs_setup, through_picker),
                screen,
                "song {has_song}, setup {needs_setup}, picker {through_picker}"
            );
            assert_eq!(
                super::first_screen(true, has_song, needs_setup, through_picker),
                Kids,
                "a child: song {has_song}, setup {needs_setup}, picker {through_picker}"
            );
        }
    }

    #[test]
    fn a_child_is_read_from_their_folder_and_default_never_is_one() {
        let root = tempfile::tempdir().unwrap();
        let child = root.path().join("child");
        std::fs::create_dir(&child).unwrap();
        assert_eq!(super::child_minutes(&child, root.path()), None);
        crate::profiles::save_kids_minutes(&child, 20).unwrap();
        crate::profiles::save_kids_minutes(root.path(), 10).unwrap();
        assert_eq!(super::child_minutes(&child, root.path()), Some(20));
        assert_eq!(super::child_minutes(root.path(), root.path()), None);
    }

    #[test]
    fn a_child_starts_softer_with_the_computer_keyboard_and_setup_still_to_run() {
        let mut config = neothesia_core::config::Config::for_tests();
        super::child_defaults(&mut config);
        assert_eq!(config.audio_gain(), 0.7);
        assert!(config.use_computer_keyboard());
        assert!(config.needs_first_run(true));
    }

    #[test]
    fn a_failed_switch_keeps_only_the_name_error_in_full() {
        use super::{ProfileRequest, SWITCH_FAILED, switch_error_message};
        let io = "cannot open the profile database: disk I/O error";
        let switch = ProfileRequest::Switch("nova".into());
        assert_eq!(switch_error_message(&switch, io), SWITCH_FAILED);
        let create = ProfileRequest::Create {
            name: "Nova".into(),
            kids: false,
        };
        assert_eq!(switch_error_message(&create, io), SWITCH_FAILED);
        let blank = ProfileRequest::Create {
            name: "  ".into(),
            kids: false,
        };
        let name = "profile name must contain 1 to 40 characters";
        assert!(switch_error_message(&blank, name).ends_with(name));
    }

    #[test]
    fn a_passing_error_is_retried_and_a_lasting_one_returned() {
        let run = |failures: u32| {
            let mut calls = 0;
            let result = super::with_retries(3, std::time::Duration::ZERO, || {
                calls += 1;
                if calls > failures {
                    Ok(())
                } else {
                    Err("busy".to_string())
                }
            });
            (result.is_ok(), calls)
        };
        assert_eq!(run(0), (true, 1));
        assert_eq!(run(2), (true, 3));
        assert_eq!(run(9), (false, 3));
    }

    #[test]
    fn an_unloadable_player_list_starts_on_default_with_a_notice() {
        let dir = tempfile::tempdir().unwrap();
        // A folder where the registry should be: it cannot be read or rebuilt.
        std::fs::create_dir(dir.path().join("profiles.tsv")).unwrap();

        assert_eq!(super::selected_profile_dir(dir.path()), dir.path());
        assert!(crate::context::has_notice(super::PLAYERS_NOT_LOADED));
        for pct in [100, 115, 130] {
            assert!(crate::ui::kit::toast::whole_in_a_toast(
                super::PLAYERS_NOT_LOADED,
                pct
            ));
        }
    }

    #[test]
    fn the_player_list_messages_fit_their_toast() {
        use crate::ui::kit::toast::whole_in_a_toast;
        let name = "Could not switch player: profile name cannot contain control characters";
        for message in [super::REGISTRY_REPAIRED, super::SWITCH_FAILED, name] {
            for pct in [100, 130] {
                assert!(whole_in_a_toast(message, pct), "{pct}%: {message}");
            }
        }
    }

    #[test]
    fn leaving_keeps_the_main_volume_unless_a_song_resumes() {
        assert_eq!(super::gain_on_leave(false, 0.4, 1.0), 0.4);
        assert_eq!(super::gain_on_leave(true, 0.4, 0.8), 0.8);
    }

    #[test]
    fn update_and_render_use_the_same_virtual_mapping() {
        use crate::gfx::{Transform, virtual_width_for};
        use crate::scene::ply_scene::SceneLayout;
        use crate::ui::shell::SidebarItem;
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(2400.0, 1080.0));
        let layout = SceneLayout::Shell(SidebarItem::Home);
        // The same helper feeds update (set_virtual_width) and render (set_camera).
        let w_update = super::virtual_width_for_layout(layout, 2400.0, 1080.0);
        let w_render = super::virtual_width_for_layout(layout, 2400.0, 1080.0);
        assert_eq!(w_update, w_render);
        assert_eq!(w_update, virtual_width_for(2400.0, 1080.0));
        assert_ne!(w_update, 1920.0);
        let (tu, tr) = (
            Transform::fit(screen, w_update),
            Transform::fit(screen, w_render),
        );
        let p = egui::pos2(1234.0, 567.0);
        assert_eq!(tu.invert(p), tr.invert(p));
        // Letterbox scenes stay on 1920.
        assert_eq!(
            super::virtual_width_for_layout(SceneLayout::Letterbox, 2400.0, 1080.0),
            1920.0
        );
        // The stage fills the window, within the flexible range.
        assert_eq!(
            super::virtual_width_for_layout(SceneLayout::Stage, 2400.0, 1080.0),
            2400.0
        );
        assert_eq!(
            super::virtual_width_for_layout(SceneLayout::Stage, 1080.0, 1080.0),
            1440.0
        );
    }

    /// Shapes (with their clip rects) from drawing a huge rectangle through `with_content_clip`.
    fn clips_of_a_page_slide(content: Option<crate::ui::layout::Rect>, dx: f32) -> Vec<egui::Rect> {
        use crate::gfx;
        let ctx = egui::Context::default();
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(gfx::VIRTUAL_W, gfx::VIRTUAL_H),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            gfx::begin_frame(ui.ctx());
            gfx::set_virtual_camera(gfx::VIRTUAL_W);
            super::with_content_clip(content, dx, || {
                gfx::draw_rectangle(0.0, 0.0, 2000.0, 2000.0, gfx::WHITE);
            });
            gfx::end_frame();
        });
        out.textures_delta.clear();
        out.shapes
            .iter()
            .map(|s| s.clip_rect)
            .filter(|r| r.width() > 0.0 && r.height() > 0.0)
            .collect()
    }

    #[test]
    fn a_sliding_page_never_paints_over_the_sidebar() {
        use crate::ui::layout::Rect;
        let content = Rect::new(300.0, 0.0, 1620.0, 1080.0);
        // Back slides the page in from the left (dx < 0): without the clip it reaches the sidebar.
        let free = clips_of_a_page_slide(None, -16.0);
        assert!(
            !free.is_empty() && free.iter().any(|r| r.min.x < 300.0),
            "control: {free:?}"
        );
        for dx in [-16.0, 16.0, 0.0] {
            let clips = clips_of_a_page_slide(Some(content), dx);
            assert!(!clips.is_empty());
            for r in clips {
                assert!(r.min.x >= 300.0 - 0.01, "dx {dx}: {r:?}");
            }
        }
    }

    #[test]
    fn sidebar_library_on_song_details_navigates() {
        use crate::ui::shell::SidebarItem as S;
        let song = Route::Song(Box::new(crate::Song::new(
            midi_file::MidiFile::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid")).unwrap(),
        )));
        assert!(!super::sidebar_click_is_reselect(
            S::Library,
            S::Library,
            Some(&song)
        ));
        assert!(super::sidebar_click_is_reselect(
            S::Library,
            S::Library,
            Some(&Route::Library)
        ));
        assert!(!super::sidebar_click_is_reselect(
            S::Library,
            S::Home,
            Some(&Route::Home)
        ));
        assert!(super::sidebar_click_is_reselect(
            S::Home,
            S::Home,
            Some(&Route::Home)
        ));
    }

    #[test]
    fn show_song_with_loop_records_history_and_sets_a_clamped_practice_loop() {
        let song = crate::Song::new(
            midi_file::MidiFile::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid")).unwrap(),
        );
        let key = RouteKey::Song(crate::nav::song_key(&song));
        let bars = crate::coach::bars::BarMap::from_file(&song.file);
        let section = crate::scene::song_details::view::SectionData::new(&song.file, bars);
        let event = E::ShowSongWithLoop {
            song,
            bars: (2, 9999),
        };
        // Navigation: Song details, with the page being left recorded.
        let to = destination(&event).expect("a navigation").expect("a page");
        assert_eq!(to, key);
        let mut h: History<Route> = History::default();
        h.leave(Some(Route::Home), Some(&to));
        assert!(
            matches!(h.peek_back(Some(&key)), Some(Route::Home)),
            "Home was recorded"
        );
        // The loop the scene applies (`set_loop_bars` forwards to `PlanState::set_loop`).
        let mut plan =
            crate::scene::song_details::data::PlanState::new(crate::common::PlayMode::Play);
        plan.set_loop((2, 9999), section.total());
        assert_eq!(
            plan.loop_bars,
            Some((2.min(section.total()), section.total())),
            "clamped to the last bar"
        );
        assert_eq!(plan.mode, crate::common::PlayMode::Practice);
    }

    #[test]
    fn resuming_from_song_details_records_the_song() {
        let mut h: History<Route> = History::default();
        let song = Route::Song(Box::new(crate::Song::new(
            midi_file::MidiFile::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid")).unwrap(),
        )));
        super::record_resume(&mut h, Some(song));
        assert!(matches!(h.back(None), Some(Route::Song(_))));
    }

    #[test]
    fn resuming_from_home_records_home_so_back_returns_to_it() {
        let mut h: History<Route> = History::default();
        super::record_resume(&mut h, Some(Route::Settings));
        super::record_resume(&mut h, None);
        assert!(matches!(back_target(&mut h, None), Route::Home));
        h.back(None);
        super::record_resume(&mut h, Some(Route::Home));
        // Back from the play view (no page) must find Home in the history.
        assert!(matches!(h.back(None), Some(Route::Home)));
    }

    use super::{
        back_is_noop, back_target, destination, escape_goes_back, should_handle_global_escape,
        shows_back,
    };
    use crate::NeothesiaEvent as E;
    use crate::gfx::KeyCode;
    use crate::nav::{History, Route};
    use crate::scene::ply_scene::SceneLayout;
    use crate::ui::kit::{self, FrameInput, WidgetId};
    use crate::ui::shell::SidebarItem;

    fn esc() -> FrameInput {
        FrameInput {
            keys: vec![KeyCode::Escape],
            ..FrameInput::default()
        }
    }

    #[test]
    fn back_from_empty_history_goes_home() {
        let mut h: History<Route> = History::default();
        assert!(matches!(back_target(&mut h, None), Route::Home));
        assert!(matches!(
            back_target(&mut h, Some(&RouteKey::Library)),
            Route::Home
        ));
        h.leave(Some(Route::Library), None);
        assert!(matches!(
            back_target(&mut h, Some(&RouteKey::Settings)),
            Route::Library
        ));
    }

    #[test]
    fn back_on_home_is_a_noop_even_with_history() {
        // Library -> Home: Back from Home must not reopen the Library.
        let mut h: History<Route> = History::default();
        h.leave(Some(Route::Library), Some(&RouteKey::Home));
        assert!(back_is_noop(Some(&RouteKey::Home)));
        assert!(!back_is_noop(Some(&RouteKey::Library)));
        assert!(!back_is_noop(None));
        // The history still holds the Library, but Home never consults it.
        assert!(matches!(
            back_target(&mut h, Some(&RouteKey::Settings)),
            Route::Library
        ));
    }

    #[test]
    fn global_escape_skips_the_frame_a_scene_changed() {
        let shell = SceneLayout::Shell(SidebarItem::Home);
        assert!(should_handle_global_escape(false, shell));
        assert!(!should_handle_global_escape(true, shell));
        assert!(!should_handle_global_escape(false, SceneLayout::Letterbox));
        assert!(!should_handle_global_escape(false, SceneLayout::Stage));
        // The kit key stays unconsumed on a skipped frame.
        kit::begin_frame_with(esc());
        assert!(!escape_goes_back(shell, true));
        assert!(escape_goes_back(shell, false));
        kit::end_frame();
    }

    #[test]
    fn clearing_the_resume_state_drops_both_fields() {
        let (mut song, mut time) = (Some("Ode to Joy"), Some(12.5_f32));
        super::clear_resume(&mut song, &mut time);
        assert!(song.is_none() && time.is_none());
    }

    #[test]
    fn home_never_shows_back() {
        assert!(!shows_back(&Route::Home, 3));
        assert!(!shows_back(&Route::Library, 0));
        assert!(shows_back(&Route::Library, 1));
    }

    #[test]
    fn show_home_is_a_page() {
        assert_eq!(destination(&E::ShowHome), Some(Some(RouteKey::Home)));
    }

    #[test]
    fn escape_goes_back_only_on_shell_scenes() {
        let shell = SceneLayout::Shell(SidebarItem::Home);
        let mut got = [false; 4];
        kit::begin_frame_with(esc());
        got[0] = escape_goes_back(SceneLayout::Letterbox, false);
        got[1] = escape_goes_back(SceneLayout::FullFlex, false);
        got[2] = escape_goes_back(shell, false);
        got[3] = escape_goes_back(SceneLayout::Stage, false);
        kit::end_frame();
        assert_eq!(got, [false, false, true, false]);
    }

    #[test]
    fn escape_ignored_when_consumed_or_claimed() {
        let shell = SceneLayout::Shell(SidebarItem::Home);
        // An overlay (or anything) consumed it first.
        kit::begin_frame_with(esc());
        assert!(kit::consume(KeyCode::Escape));
        assert!(!escape_goes_back(shell, false));
        kit::end_frame();
        // A focused widget claimed it.
        let id = WidgetId::new("field");
        kit::focus(id);
        kit::begin_frame_with(esc());
        kit::claim_keys(id, &[KeyCode::Escape]);
        assert!(!escape_goes_back(shell, false));
        kit::end_frame();
        kit::reset();
        // No key pressed: nothing.
        kit::begin_frame_with(FrameInput::default());
        assert!(!escape_goes_back(shell, false));
        kit::end_frame();
    }
    use crate::nav::RouteKey;

    #[test]
    fn pages_and_screens() {
        let song = crate::Song::new(
            midi_file::MidiFile::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../test.mid")).unwrap(),
        );
        let key = RouteKey::Song(crate::nav::song_key(&song));
        assert_eq!(
            destination(&E::ShowSongWithLoop { song, bars: (3, 5) }),
            Some(Some(key)),
            "opens Song details, recorded in history"
        );
        assert_eq!(
            destination(&E::ShowCourses),
            Some(Some(RouteKey::Courses(None)))
        );
        assert_eq!(
            destination(&E::ShowCourse("piano".into())),
            Some(Some(RouteKey::Courses(Some("piano".into()))))
        );
        assert_eq!(
            destination(&E::ShowSongLibrary(None)),
            Some(Some(RouteKey::Library))
        );
        assert_eq!(
            destination(&E::StartPractice),
            Some(Some(RouteKey::Practice))
        );
        assert_eq!(
            destination(&E::ShowCreate { open: None }),
            Some(Some(RouteKey::Create))
        );
        assert_eq!(
            destination(&E::ShowMicCalibration),
            Some(None),
            "not a page"
        );
        assert_eq!(
            destination(&E::LessonRungDone { accuracy: 1.0 }),
            Some(None)
        );
        assert_eq!(
            destination(&E::Back),
            None,
            "Back is resolved by the history"
        );
        assert_eq!(destination(&E::ResumeFromSettings), None);
    }

    #[test]
    fn a_settings_deep_link_sets_the_section_and_opens_the_settings_page() {
        use crate::scene::settings::SettingsSection;
        let mut section = SettingsSection::General;
        super::apply_deep_link(
            &E::ShowSettingsSection(SettingsSection::Devices),
            &mut section,
        );
        assert_eq!(section, SettingsSection::Devices);
        assert_eq!(
            destination(&E::ShowSettingsSection(SettingsSection::Devices)),
            Some(Some(RouteKey::Settings))
        );
        // Plain Settings opens the remembered section, and other events leave it alone.
        super::apply_deep_link(&E::ShowSettings, &mut section);
        super::apply_deep_link(&E::ShowHome, &mut section);
        assert_eq!(section, SettingsSection::Devices);
        assert_eq!(
            destination(&E::ShowSettings),
            Some(Some(RouteKey::Settings))
        );
    }
}
