//! The `PlyScene` trait and `SceneLayout`. The scenes live in `playing` and `free_play`.

use crate::{NeothesiaEvent, context::Context};
use std::time::Duration;

/// How a scene wants the virtual canvas laid out in the window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum SceneLayout {
    /// The fixed 1920×1080 canvas, letterboxed.
    #[default]
    Letterbox,
    /// Inside the app shell, on a flexible-width canvas.
    Shell(crate::ui::shell::SidebarItem),
    /// Full screen on a flexible-width canvas, without the shell.
    FullFlex,
    /// The play view and Free Play: flexible width, drawn Dark even when the player chose
    /// Light, at the player's text scale. Cuts in and out like the letterbox.
    Stage,
}

/// PLY-specific scene trait
pub trait PlyScene {
    /// Update the scene logic
    fn update(&mut self, ctx: &mut Context, delta: Duration) -> Option<NeothesiaEvent>;

    /// Render the scene (see `crate::gfx`).
    fn render(&mut self, ctx: &mut Context);

    /// Handle MIDI input events (for visual feedback on virtual piano)
    fn handle_midi_event(&mut self, _channel: u8, _message: &midi_file::midly::MidiMessage) {
        log::debug!("[SCENE-MIDI] Default (no-op) handler called - scene has no MIDI override");
    }

    /// Like `handle_midi_event`, with a time offset (seconds, usually <= 0) to add to the
    /// hit's timestamp. Scenes that do not score hits ignore the offset.
    fn handle_midi_event_at(
        &mut self,
        channel: u8,
        message: &midi_file::midly::MidiMessage,
        _time_offset_secs: f64,
    ) {
        self.handle_midi_event(channel, message);
    }

    /// Like `handle_midi_event_at`, with the instant the event arrived on the input thread.
    /// Scenes that do not need the arrival time keep the default.
    fn handle_midi_event_stamped(
        &mut self,
        channel: u8,
        message: &midi_file::midly::MidiMessage,
        _at: platform::time::Instant,
        time_offset_secs: f64,
        _from_mic: bool,
    ) {
        self.handle_midi_event_at(channel, message, time_offset_secs);
    }

    /// Every device event as it was received, with the device it came from, for the scenes
    /// that care which keyboard was played.
    fn handle_device_event(&mut self, _event: &devices::DeviceEvent) {}

    /// Called when the background library scan has finished
    fn on_library_updated(&mut self, _ctx: &mut Context) {}

    /// A sync of the personal space changed local data or settings: read again what the page
    /// shows. Never called during play.
    fn on_data_changed(&mut self, ctx: &mut Context) {
        self.on_library_updated(ctx);
    }

    /// The page this scene shows, for Back; `None` for screens that are not pages
    /// (playing, score, lesson cards, mic calibration).
    fn route(&self) -> Option<crate::nav::Route> {
        None
    }

    /// What the Back link should say: the name of the page Back leads to.
    fn set_back_label(&mut self, _label: &'static str) {}

    /// Song details: set the practice loop (1-based, inclusive bars) and the Practice mode.
    fn set_loop_bars(&mut self, _bars: (u32, u32)) {}

    /// Another scene is about to take this one's place.
    fn on_leave(&mut self, _ctx: &mut Context) {}

    /// The window is closing: save what the scene holds back until it is left.
    fn on_window_close(&mut self, _ctx: &mut Context) {}

    /// The player clicked the sidebar item of the page they are already on (scroll to top).
    fn on_reselect(&mut self) {}

    /// How this scene wants the virtual canvas laid out; legacy scenes keep the letterbox.
    fn layout(&self) -> SceneLayout {
        SceneLayout::Letterbox
    }

    /// Short type name, for frame-time logs.
    fn debug_name(&self) -> &'static str {
        let full = std::any::type_name::<Self>();
        full.rsplit("::").next().unwrap_or(full)
    }
}
