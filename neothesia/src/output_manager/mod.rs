pub mod midi_backend;
pub use midi_backend::{MidiBackend, MidiPortInfo};

#[cfg(feature = "synth")]
pub mod synth_backend;

#[cfg(feature = "synth")]
pub use synth_backend::SynthBackend;

use platform::time::{Duration, Instant};
use std::{
    fmt::{self, Display, Formatter},
    path::{Path, PathBuf},
};

use midi_file::midly::{MidiMessage, num::u4};

use crate::sound::fallback::Reason;
#[cfg(feature = "synth")]
use crate::sound::fallback::{self, Plan, Playing};

#[derive(Debug, Clone, Eq, PartialEq)]
pub enum OutputDescriptor {
    #[cfg(feature = "synth")]
    Synth(Option<PathBuf>),
    MidiOut(MidiPortInfo),
    DummyOutput,
}

impl OutputDescriptor {
    pub fn is_dummy(&self) -> bool {
        matches!(self, Self::DummyOutput)
    }

    pub fn is_not_dummy(&self) -> bool {
        !self.is_dummy()
    }

    pub fn is_midi(&self) -> bool {
        matches!(self, OutputDescriptor::MidiOut(_))
    }

    pub fn is_synth(&self) -> bool {
        matches!(self, OutputDescriptor::Synth(_))
    }
}

impl Display for OutputDescriptor {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            #[cfg(feature = "synth")]
            OutputDescriptor::Synth(_) => write!(f, "Buildin Synth"),
            OutputDescriptor::MidiOut(info) => write!(f, "{info}"),
            OutputDescriptor::DummyOutput => write!(f, "No Output"),
        }
    }
}

#[derive(Clone)]
pub enum OutputConnection {
    Midi(midi_backend::MidiOutputConnection),
    #[cfg(feature = "synth")]
    Synth(synth_backend::SynthOutputConnection),
    DummyOutput,
}

impl OutputConnection {
    pub fn midi_event(&self, channel: u4, msg: MidiMessage) {
        // Remember what the game sounds so the microphone does not hear itself.
        crate::mic_filter::record_output(&msg);
        self.midi_event_untracked(channel, msg);
    }

    /// Like `midi_event`, without feedback-guard bookkeeping (for microphone notes).
    pub fn midi_event_untracked(&self, channel: u4, msg: MidiMessage) {
        match self {
            OutputConnection::Midi(b) => b.midi_event(channel, msg),
            #[cfg(feature = "synth")]
            OutputConnection::Synth(b) => b.midi_event(channel, msg),
            OutputConnection::DummyOutput => {}
        }
    }
    pub fn send_sysex(&self, message: &[u8]) {
        match self {
            OutputConnection::Midi(b) => b.send_sysex(message),
            _ => {}
        }
    }
    pub fn set_gain(&self, gain: f32) {
        match self {
            #[cfg(feature = "synth")]
            OutputConnection::Synth(b) => b.set_gain(gain),
            _ => {}
        }
    }
    #[cfg(feature = "synth")]
    fn synth(&self) -> Option<&synth_backend::SynthOutputConnection> {
        match self {
            OutputConnection::Synth(b) => Some(b),
            _ => None,
        }
    }
    pub fn stop_all(&self) {
        crate::mic_filter::clear_output();
        match self {
            OutputConnection::Midi(b) => b.stop_all(),
            #[cfg(feature = "synth")]
            OutputConnection::Synth(b) => b.stop_all(),
            OutputConnection::DummyOutput => {}
        }
    }
}

pub struct OutputManager {
    #[cfg(feature = "synth")]
    synth_backend: SynthBackend,
    midi_backend: Option<MidiBackend>,

    output_connection: (OutputDescriptor, OutputConnection),

    /// Dedicated MIDI output connection used exclusively for LUMI SysEx and LED control.
    /// Separate from the audio output so the user can keep the synth for sound
    /// while still driving the LUMI LEDs.
    lumi_connection: Option<midi_backend::MidiOutputConnection>,

    /// Dedicated MIDI output connection used exclusively for keyboard input.
    /// Separate from MIDI file playback so keyboard and file gains are independent.
    keyboard_connection: Option<OutputConnection>,

    /// Runtime gain multiplier applied on top of config audio_gain
    /// This is session-only (not persisted)
    runtime_gain: f32,

    #[cfg(feature = "synth")]
    sound: SoundState,
}

/// Bank loading state shown by the Piano sound page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BankStatus {
    /// Nothing requested: the bundled bank plays.
    Idle,
    Loading(PathBuf),
    Active(PathBuf),
    /// The wanted bank can't play, so another one does (`playing: None`: the bundled bank).
    Fallback {
        wanted: PathBuf,
        reason: Reason,
        playing: Option<PathBuf>,
    },
    /// No bank could be loaded: silence.
    NoBank,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoticeKind {
    Warning,
    Error,
}

/// Something about the sound the user must be told (shown as a toast).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub kind: NoticeKind,
    pub text: String,
}

#[cfg(feature = "synth")]
struct SoundState {
    default_loader: crate::sound::loader::BankLoader,
    bank_loader: crate::sound::loader::BankLoader,
    default_path: Option<PathBuf>,
    /// Wanted bank and preset (`None` path: the bundled bank).
    wanted: Option<(Option<PathBuf>, (u16, u16))>,
    /// Chosen bank currently loaded in the synths.
    loaded: Option<PathBuf>,
    tone: neothesia_core::config::ToneV1,
    status: BankStatus,
    preview: Option<PreviewRun>,
    /// Loads the highlighted bank for a preview (separate from the chosen bank's loader).
    preview_loader: crate::sound::loader::BankLoader,
    /// A preview waiting for its bank to load.
    preview_wait: Option<(PathBuf, (u16, u16))>,
    /// Banks found in the bundled, imported and configured folders (refreshed on sync).
    available: Vec<PathBuf>,
    /// Banks that failed to load since the last sync.
    failed: Vec<PathBuf>,
    bundled_failed: bool,
    /// The wanted bank that could not play, and why: what plays now is a fallback.
    fallback_of: Option<(PathBuf, Reason)>,
    notices: Vec<Notice>,
    recovery: Recovery,
    /// Text of the last fallback notice, so the same one is not shown again on every sync.
    last_notice: Option<String>,
}

/// Where the rebuilding of a dead sound stream stands.
#[cfg(feature = "synth")]
#[derive(Default)]
struct Recovery {
    /// Tries since the sound last worked for a while.
    attempt: u32,
    /// When to try next; `None` while the sound works.
    next: Option<Instant>,
    rebuilt: Option<Instant>,
}

/// A rebuilt stream that lasts this long starts the waits over.
#[cfg(feature = "synth")]
const STABLE: Duration = Duration::from_secs(10);

/// How long to wait before try number `attempt` (0-based) to rebuild the stream.
#[cfg(feature = "synth")]
fn retry_delay(attempt: u32) -> Duration {
    Duration::from_secs(match attempt {
        0 => 1,
        1 => 2,
        2 => 5,
        _ => 10,
    })
}

#[cfg(feature = "synth")]
const NO_SOUND: &str = "No sound: the audio device could not be opened.";
#[cfg(feature = "synth")]
const SOUND_STOPPED: &str = "The sound stopped. Trying to restart it.";

#[cfg(feature = "synth")]
const PREVIEW_TAIL_SECS: f64 = 1.0;

#[cfg(feature = "synth")]
struct PreviewRun {
    start: Instant,
    events: Vec<crate::sound::engine::PreviewEvent>,
    next: usize,
}

#[cfg(feature = "synth")]
impl SoundState {
    fn new() -> Self {
        Self {
            default_loader: Default::default(),
            bank_loader: Default::default(),
            default_path: crate::utils::resources::default_sf2()
                .filter(|p| platform::fs::exists(p)),
            wanted: None,
            loaded: None,
            tone: Default::default(),
            status: BankStatus::Idle,
            preview: None,
            preview_loader: Default::default(),
            preview_wait: None,
            available: Vec::new(),
            failed: Vec::new(),
            bundled_failed: false,
            fallback_of: None,
            notices: Vec::new(),
            recovery: Default::default(),
            last_notice: None,
        }
    }

    /// The bundled bank, unless it failed to load.
    fn usable_bundled(&self) -> Option<&Path> {
        self.default_path
            .as_deref()
            .filter(|_| !self.bundled_failed)
    }

    /// Resets the per-sync state. A bundled-bank failure stays until the bundled bank is
    /// requested again (`reload_sound`): a sync does not reload it.
    fn begin_sync(&mut self, available: Vec<PathBuf>) {
        self.available = available;
        self.failed.clear();
        if let Some(bundled) = self.default_path.clone().filter(|_| self.bundled_failed) {
            self.failed.push(bundled);
        }
        self.fallback_of = None;
    }

    /// Status while the bundled bank is the one that should play.
    fn bundled_status(&self) -> BankStatus {
        if self.usable_bundled().is_none() {
            BankStatus::NoBank
        } else if let Some((wanted, reason)) = &self.fallback_of {
            BankStatus::Fallback {
                wanted: wanted.clone(),
                reason: *reason,
                playing: None,
            }
        } else {
            BankStatus::Idle
        }
    }

    /// Queues a notice unless it repeats the last fallback notice.
    fn notify(&mut self, kind: NoticeKind, text: String) {
        if self.last_notice.as_ref() != Some(&text) {
            self.last_notice = Some(text.clone());
            self.notices.push(Notice { kind, text });
        }
    }
}

impl Default for OutputManager {
    fn default() -> Self {
        Self::new()
    }
}

impl OutputManager {
    pub fn new() -> Self {
        let midi_backend = match MidiBackend::new() {
            Ok(midi_device_manager) => Some(midi_device_manager),
            Err(e) => {
                log::error!("{e}");
                None
            }
        };

        Self {
            #[cfg(feature = "synth")]
            synth_backend: SynthBackend::new(),
            midi_backend,

            output_connection: (OutputDescriptor::DummyOutput, OutputConnection::DummyOutput),
            lumi_connection: None,
            keyboard_connection: None,

            runtime_gain: 1.0,

            #[cfg(feature = "synth")]
            sound: SoundState::new(),
        }
    }

    pub fn outputs(&self) -> Vec<OutputDescriptor> {
        let mut outs = Vec::new();

        #[cfg(feature = "synth")]
        outs.append(&mut self.synth_backend.get_outputs());
        if let Some(midi) = &self.midi_backend {
            outs.append(&mut midi.get_outputs());
        }

        outs.push(OutputDescriptor::DummyOutput);

        outs
    }

    pub fn is_synth_output(&self) -> bool {
        self.output_connection.0.is_synth()
    }

    pub fn connect(&mut self, desc: OutputDescriptor) {
        if desc != self.output_connection.0 {
            match desc {
                #[cfg(feature = "synth")]
                OutputDescriptor::Synth(_) => {
                    log::info!("Creating dual synth connections");

                    let synth = &self.synth_backend;
                    let connections = synth
                        .new_output_connection()
                        .and_then(|main| Ok((main, synth.new_output_connection()?)));
                    match connections {
                        Ok((main, keyboard)) => {
                            self.output_connection = (desc, OutputConnection::Synth(main));
                            self.keyboard_connection = Some(OutputConnection::Synth(keyboard));
                            self.sound.recovery = Default::default();
                            self.reload_sound();
                        }
                        Err(err) => {
                            log::error!("Could not open the sound output: {err}");
                            self.sound.notices.push(Notice {
                                kind: NoticeKind::Error,
                                text: NO_SOUND.into(),
                            });
                            self.connect(OutputDescriptor::DummyOutput);
                        }
                    }
                }
                OutputDescriptor::MidiOut(ref info) => {
                    let Some(conn) = MidiBackend::new_output_connection(info) else {
                        log::warn!("Failed to create MIDI output connection");
                        return;
                    };

                    log::info!("Creating dual MIDI connections");

                    self.output_connection = (desc, OutputConnection::Midi(conn.clone()));
                    self.keyboard_connection = Some(OutputConnection::Midi(conn));
                }
                OutputDescriptor::DummyOutput => {
                    log::info!("Creating dual dummy output connections");
                    self.output_connection = (desc, OutputConnection::DummyOutput);
                    self.keyboard_connection = Some(OutputConnection::DummyOutput);
                }
            }
        }
    }

    pub fn connection(&self) -> &OutputConnection {
        &self.output_connection.1
    }

    pub fn keyboard_connection(&self) -> &OutputConnection {
        self.keyboard_connection.as_ref().unwrap_or_else(|| {
            log::warn!("Keyboard connection not initialized, falling back to main connection");
            &self.output_connection.1
        })
    }

    /// Set the gain for the keyboard connection
    pub fn set_keyboard_gain(&self, gain: f32) {
        if let Some(conn) = &self.keyboard_connection {
            conn.set_gain(gain);
        }
    }

    /// Open a dedicated MIDI output connection to the LUMI device.
    /// Matches by port name (the LUMI appears with identical names on input and output).
    /// This is independent of the main audio output connection.
    /// Returns `true` if a LUMI connection was successfully established, `false` otherwise.
    pub fn connect_lumi_by_port_name(&mut self, port_name: &str) -> bool {
        log::info!(
            "Attempting to connect LUMI SysEx output for input port: '{}'",
            port_name
        );
        let Some(backend) = &self.midi_backend else {
            log::error!("No MIDI backend available!");
            return false;
        };
        let outputs = backend.get_outputs();

        log::debug!(
            "Available MIDI outputs: {}",
            outputs
                .iter()
                .map(|o| o.to_string())
                .collect::<Vec<_>>()
                .join(", ")
        );

        // Only connect to LUMI output if the selected INPUT is actually a LUMI device.
        // Must contain "LUMI" in port name (case-insensitive) to be considered LUMI hardware.
        let port_name_lower = port_name.to_lowercase();
        if !port_name_lower.contains("lumi") {
            log::info!(
                "Selected input '{}' is not a LUMI device, disconnecting LUMI connection",
                port_name
            );
            self.disconnect_lumi();
            return false;
        }

        // The LUMI port name on input and output might differ slightly; try exact match first,
        // then substring match (e.g. "LUMI Keys" appears in both directions).
        let found = outputs
            .iter()
            .find(|o| o.to_string() == port_name)
            .or_else(|| {
                log::debug!("No exact match, trying substring match for '{}'", port_name);
                outputs.iter().find(|o| {
                    let n = o.to_string().to_lowercase();
                    // Both input AND output must contain "lumi" for a valid match
                    let matches = n.contains("lumi");
                    if matches {
                        log::debug!("LUMI substring match: '{}' matches '{}'", n, port_name);
                    }
                    matches
                })
            });

        if let Some(OutputDescriptor::MidiOut(info)) = found {
            log::info!("Found LUMI output port: {}", info);
            match MidiBackend::new_output_connection(info) {
                Some(conn) => {
                    self.lumi_connection = Some(conn);
                    log::info!("LUMI SysEx output connected: {}", info);
                    return true;
                }
                None => {
                    log::error!("Failed to connect to LUMI SysEx output: {}", info);
                    return false;
                }
            }
        } else {
            log::warn!(
                "LUMI SysEx output not found for input port: '{}'",
                port_name
            );
            log::warn!(
                "Available outputs: {}",
                outputs
                    .iter()
                    .map(|o| o.to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            return false;
        }
    }

    pub fn disconnect_lumi(&mut self) {
        self.lumi_connection = None;
    }

    /// Check if a dedicated LUMI connection is active
    pub fn has_lumi_connection(&self) -> bool {
        self.lumi_connection.is_some()
    }

    /// Returns the connection to use for LUMI SysEx.
    /// Prefers the dedicated LUMI connection; falls back to the main output if it is a MIDI port.
    pub fn lumi_connection(&self) -> OutputConnection {
        if let Some(ref c) = self.lumi_connection {
            log::debug!("Using dedicated LUMI connection");
            return OutputConnection::Midi(c.clone());
        }
        // Fallback: main output if it happens to be MIDI
        log::warn!("No dedicated LUMI connection, falling back to main output");
        self.output_connection.1.clone()
    }

    #[cfg(feature = "synth")]
    fn synth_connections(&self) -> Vec<&synth_backend::SynthOutputConnection> {
        let mut conns = vec![self.output_connection.1.synth()];
        conns.push(self.keyboard_connection.as_ref().and_then(|c| c.synth()));
        conns.into_iter().flatten().collect()
    }

    /// New connections start empty: load the bundled bank, then the wanted one.
    #[cfg(feature = "synth")]
    fn reload_sound(&mut self) {
        self.sound.loaded = None;
        self.cancel_preview();
        match self.sound.default_path.clone() {
            Some(path) => {
                self.sound.bundled_failed = false;
                self.sound.failed.retain(|p| *p != path);
                self.sound.default_loader.request(path);
            }
            None => log::warn!("No bundled sound bank found"),
        }
        let tone = self.sound.tone;
        self.apply_tone(&tone);
        if let Some((path, preset)) = self.sound.wanted.clone() {
            self.want_bank(path, preset);
        }
    }

    /// What should sound: the bank `path` (`None`: bundled) with `preset`, plus its tone.
    /// Parsing happens on a worker; the old bank keeps playing until the new one is ready.
    #[cfg(feature = "synth")]
    pub fn set_sound(
        &mut self,
        path: Option<PathBuf>,
        preset: (u16, u16),
        tone: &neothesia_core::config::ToneV1,
    ) {
        self.sound.tone = *tone;
        self.sound.wanted = Some((path.clone(), preset));
        self.apply_tone(tone);
        self.want_bank(path, preset);
    }

    /// Applies the saved bank selection and its tone. A missing or unreadable bank falls
    /// back to the bundled bank, else to any available bank, and says so (the saved
    /// selection is never changed, so the next start tries it again).
    #[cfg(feature = "synth")]
    pub fn sync_from_config(&mut self, config: &neothesia_core::config::Config) {
        let sel = config.bank_selection();
        let available = crate::sound::bank::list_banks(
            self.sound.default_path.as_deref(),
            &crate::sound::bank::imported_dir(),
            config.synth_config.soundfont_folders(),
        )
        .into_iter()
        .map(|e| e.path)
        .collect();
        self.sound.begin_sync(available);

        let missing = sel
            .filter(|s| !platform::fs::exists(&s.path))
            .map(|s| s.path.clone());
        let plan = fallback::plan(
            sel.map(|s| s.path.as_path()),
            |p| platform::fs::exists(p),
            self.sound.usable_bundled(),
            &self.sound.available,
            &[],
        );
        if let Some(wanted) = &missing {
            self.sound.fallback_of = Some((wanted.clone(), Reason::Missing));
        }
        // The chosen bank plays (it may be the bundled one): its preset applies.
        let chosen = sel.filter(|s| match &plan {
            Plan::Load(p) => *p == s.path,
            Plan::Bundled => missing.is_none(),
            Plan::Nothing => false,
        });
        let (path, preset, tone) = match (&plan, chosen, sel) {
            (_, Some(sel), _) => (
                Some(sel.path.clone()),
                (sel.bank, sel.program),
                config.tone_for(&sel.path),
            ),
            (Plan::Load(p), _, _) => (Some(p.clone()), (0, 0), config.tone_for(p)),
            (_, _, Some(sel)) => (None, (0, 0), config.tone_for(&sel.path)),
            _ => (None, (0, 0), Default::default()),
        };
        self.set_sound(path, preset, &tone);
        match plan {
            Plan::Bundled => {
                if let Some(wanted) = missing {
                    let text =
                        fallback::notice_text(&wanted, Reason::Missing, Some(Playing::Bundled));
                    self.sound.notify(NoticeKind::Warning, text);
                }
            }
            Plan::Nothing => self.report_no_bank(),
            Plan::Load(_) => {}
        }
        if self.sound.fallback_of.is_none() && self.sound.status != BankStatus::NoBank {
            self.sound.last_notice = None;
        }
    }

    /// Nothing can play: say so in the status and with an error toast.
    #[cfg(feature = "synth")]
    fn report_no_bank(&mut self) {
        self.sound.status = BankStatus::NoBank;
        let text = fallback::notice_text(Path::new(""), Reason::Missing, None);
        self.sound.notify(NoticeKind::Error, text);
    }

    /// Hands over the notices queued since the last call.
    #[cfg(feature = "synth")]
    pub fn take_notices(&mut self) -> Vec<Notice> {
        std::mem::take(&mut self.sound.notices)
    }

    #[cfg(not(feature = "synth"))]
    pub fn take_notices(&mut self) -> Vec<Notice> {
        Vec::new()
    }

    #[cfg(feature = "synth")]
    fn want_bank(&mut self, path: Option<PathBuf>, preset: (u16, u16)) {
        self.sound.wanted = Some((path.clone(), preset));
        if !matches!(self.output_connection.1, OutputConnection::Synth(_)) {
            return;
        }
        let path = path.filter(|p| Some(p) != self.sound.default_path.as_ref());
        match path {
            None => {
                // The bundled bank is the chosen one.
                self.sound.bank_loader.cancel();
                self.stop_synth_notes();
                for c in self.synth_connections() {
                    c.swap_bank(None, preset);
                }
                self.sound.loaded = None;
                self.sound.status = self.sound.bundled_status();
            }
            Some(path) if self.sound.loaded.as_ref() == Some(&path) => {
                self.stop_synth_notes();
                if let Some(c) = self.output_connection.1.synth() {
                    c.select_preset(preset);
                }
                if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
                    c.select_preset(preset);
                }
                self.settle(path);
            }
            Some(path) => {
                self.sound.status = BankStatus::Loading(path.clone());
                self.sound.bank_loader.request(path);
            }
        }
    }

    #[cfg(feature = "synth")]
    fn stop_synth_notes(&mut self) {
        self.cancel_preview();
        for c in self.synth_connections() {
            c.stop_all();
        }
        crate::mic_filter::clear_output();
    }

    /// Sends a parsed bank to both connections (held notes are released first).
    #[cfg(feature = "synth")]
    pub fn apply_bank(&mut self, bank: crate::sound::loader::LoadedBank, preset: (u16, u16)) {
        self.stop_synth_notes();
        let crate::sound::loader::LoadedBank {
            path,
            song,
            keyboard,
        } = bank;
        if let Some(c) = self.output_connection.1.synth() {
            c.swap_bank(Some(song), preset);
        }
        if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
            c.swap_bank(Some(keyboard), preset);
        }
        self.sound.loaded = Some(path.clone());
        self.settle(path);
    }

    /// `path` plays as the chosen bank, or as the fallback for a wanted one that could not.
    #[cfg(feature = "synth")]
    fn settle(&mut self, path: PathBuf) {
        let Some((wanted, reason)) = self.sound.fallback_of.clone() else {
            self.sound.status = BankStatus::Active(path);
            return;
        };
        let text = fallback::notice_text(&wanted, reason, Some(Playing::Bank(&path)));
        self.sound.notify(NoticeKind::Warning, text);
        self.sound.status = BankStatus::Fallback {
            wanted,
            reason,
            playing: Some(path),
        };
    }

    /// The bank that should play now could not be loaded: move on to the next candidate.
    #[cfg(feature = "synth")]
    fn fall_back(&mut self, failed: Option<PathBuf>, e: &str) {
        let wanted_path = failed.clone().or_else(|| self.sound.default_path.clone());
        let preset = (0, 0);
        if let Some(p) = failed {
            self.sound.failed.push(p);
        }
        let (wanted, reason) = self
            .sound
            .fallback_of
            .clone()
            .unwrap_or_else(|| (wanted_path.unwrap_or_default(), Reason::Unreadable));
        log::warn!("Sound bank {wanted:?} unavailable ({e}), looking for another");
        self.sound.fallback_of = Some((wanted.clone(), reason));
        let plan = fallback::plan(
            None,
            |p| platform::fs::exists(p),
            self.sound.usable_bundled(),
            &self.sound.available,
            &self.sound.failed,
        );
        match plan {
            Plan::Bundled => {
                self.want_bank(None, preset);
                let text = fallback::notice_text(&wanted, reason, Some(Playing::Bundled));
                self.sound.notify(NoticeKind::Warning, text);
            }
            Plan::Load(c) => self.want_bank(Some(c), preset),
            Plan::Nothing => {
                self.want_bank(None, preset);
                self.report_no_bank();
            }
        }
    }

    /// Room, tuning and volume go to every channel of both connections.
    #[cfg(feature = "synth")]
    pub fn apply_tone(&mut self, tone: &neothesia_core::config::ToneV1) {
        use crate::sound::tone::{reverb_for, trim_gain, tuning_table};
        self.sound.tone = *tone;
        for c in self.synth_connections() {
            c.set_tone(
                reverb_for(tone.room),
                tuning_table(tone.a4_hz),
                trim_gain(tone.trim_db),
            );
        }
    }

    #[cfg(feature = "synth")]
    pub fn bank_status(&self) -> &BankStatus {
        &self.sound.status
    }

    /// Plays the preview phrase of `preset` from the bank at `path` on channel 15.
    /// The saved selection does not change. A bank that is not the active one is loaded
    /// in the background and added to the synth for the preview only.
    #[cfg(feature = "synth")]
    pub fn preview(&mut self, path: PathBuf, preset: (u16, u16)) {
        if self
            .keyboard_connection
            .as_ref()
            .and_then(|c| c.synth())
            .is_none()
        {
            return;
        }
        self.cancel_preview();
        let active = self
            .sound
            .loaded
            .clone()
            .or_else(|| self.sound.default_path.clone());
        match crate::sound::engine::preview_target(&path, preset, active.as_deref()) {
            crate::sound::engine::PreviewTarget::Active(preset) => {
                if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
                    c.start_preview(None, preset);
                }
                self.begin_preview_run();
            }
            crate::sound::engine::PreviewTarget::Load(path, preset) => {
                self.sound.preview_wait = Some((path.clone(), preset));
                self.sound.preview_loader.request(path);
            }
        }
    }

    #[cfg(feature = "synth")]
    fn begin_preview_run(&mut self) {
        self.sound.preview = Some(PreviewRun {
            start: Instant::now(),
            events: crate::sound::engine::preview_schedule(),
            next: 0,
        });
    }

    #[cfg(feature = "synth")]
    pub fn is_previewing(&self) -> bool {
        self.sound.preview.is_some() || self.sound.preview_wait.is_some()
    }

    /// A key played by the user (mouse or on-screen): applies the bank's Touch and ends
    /// any running preview, like a key from a MIDI device.
    pub fn play_player_note(
        &mut self,
        touch: neothesia_core::config::TouchV1,
        channel: u8,
        message: MidiMessage,
    ) {
        #[cfg(feature = "synth")]
        if matches!(message, MidiMessage::NoteOn { .. }) {
            self.cancel_preview();
        }
        let message = crate::device_routing::touch_adjusted(touch, message);
        self.connection().midi_event(channel.into(), message);
    }

    pub fn stop_preview(&self) {
        #[cfg(feature = "synth")]
        if self.sound.preview.is_some()
            && let Some(c) = self.keyboard_connection.as_ref()
        {
            c.midi_event_untracked(
                crate::sound::router::PREVIEW_CHANNEL.into(),
                MidiMessage::Controller {
                    controller: 123.into(),
                    value: 0.into(),
                },
            );
        }
    }

    /// Ends the preview run (call after `stop_preview`, or when a key is played).
    #[cfg(feature = "synth")]
    pub fn cancel_preview(&mut self) {
        self.stop_preview();
        self.sound.preview_wait = None;
        self.sound.preview_loader.cancel();
        if self.sound.preview.take().is_some() {
            self.end_synth_preview();
        }
    }

    /// Drops the temporary preview bank and restores channel 15.
    #[cfg(feature = "synth")]
    fn end_synth_preview(&self) {
        if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
            c.end_preview();
        }
    }

    /// Drives background loads and the preview schedule; call once per frame.
    pub fn update(&mut self) {
        #[cfg(feature = "synth")]
        {
            self.recover(Instant::now());
            self.poll_loads();
            self.tick_preview(Instant::now());
        }
    }

    /// Rebuilds the synth's streams on the default device after one of them died, waiting
    /// longer after each failed try. Until then events are dropped.
    #[cfg(feature = "synth")]
    fn recover(&mut self, now: Instant) {
        let connections: Vec<_> = self.synth_connections().into_iter().cloned().collect();
        if connections.is_empty() {
            return;
        }
        let recovery = &self.sound.recovery;
        match recovery.next {
            None if connections.iter().any(|c| c.failed()) => {
                let lasted = recovery
                    .rebuilt
                    .is_none_or(|t| now.duration_since(t) >= STABLE);
                let attempt = if lasted { 0 } else { recovery.attempt + 1 };
                self.cancel_preview();
                connections.iter().for_each(|c| c.close());
                crate::mic_filter::clear_output();
                if attempt == 0 {
                    self.sound.notices.push(Notice {
                        kind: NoticeKind::Warning,
                        text: SOUND_STOPPED.into(),
                    });
                }
                self.sound.recovery.attempt = attempt;
                self.sound.recovery.next = Some(now + retry_delay(attempt));
            }
            Some(at) if now >= at => {
                let opened = connections
                    .iter()
                    .try_for_each(|c| c.reopen(&self.synth_backend));
                match opened {
                    Ok(()) => {
                        self.sound.recovery.next = None;
                        self.sound.recovery.rebuilt = Some(now);
                        // Bank, preset and tone; each connection kept its own volume.
                        self.reload_sound();
                    }
                    Err(err) => {
                        log::warn!("Could not reopen the sound output: {err}");
                        connections.iter().for_each(|c| c.close());
                        let attempt = self.sound.recovery.attempt.saturating_add(1);
                        self.sound.recovery.attempt = attempt;
                        self.sound.recovery.next = Some(now + retry_delay(attempt));
                    }
                }
            }
            _ => {}
        }
    }

    #[cfg(feature = "synth")]
    fn poll_loads(&mut self) {
        if let Some((path, result)) = self.sound.default_loader.poll() {
            match result {
                Ok(bank) => {
                    if let Some(c) = self.output_connection.1.synth() {
                        c.set_default_bank(bank.song);
                    }
                    if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
                        c.set_default_bank(bank.keyboard);
                    }
                }
                Err(e) => {
                    log::error!("Could not load {path:?}: {e}");
                    self.sound.bundled_failed = true;
                    self.sound.failed.push(path);
                    if matches!(self.sound.wanted, Some((None, _))) {
                        self.fall_back(None, &e);
                    }
                }
            }
        }
        if let Some((path, result)) = self.sound.preview_loader.poll() {
            match (result, self.sound.preview_wait.take()) {
                (Ok(bank), Some((want, preset))) if want == path => {
                    if let Some(c) = self.keyboard_connection.as_ref().and_then(|c| c.synth()) {
                        c.start_preview(Some(bank.keyboard), preset);
                    }
                    self.begin_preview_run();
                }
                (Err(e), Some((want, _))) if want == path => {
                    log::error!("Could not load {path:?} for preview: {e}");
                }
                (_, other) => self.sound.preview_wait = other,
            }
        }
        if let Some((path, result)) = self.sound.bank_loader.poll() {
            let preset = match &self.sound.wanted {
                Some((Some(p), preset)) if *p == path => Some(*preset),
                _ => None,
            };
            match (result, preset) {
                (Ok(bank), Some(preset)) => self.apply_bank(bank, preset),
                (Err(e), wanted) => {
                    log::error!("Could not load {path:?}: {e}");
                    if wanted.is_some() {
                        self.fall_back(Some(path), &e);
                    }
                }
                _ => {}
            }
        }
    }

    #[cfg(feature = "synth")]
    fn tick_preview(&mut self, now: Instant) {
        let Some(run) = self.sound.preview.as_mut() else {
            return;
        };
        let elapsed = now.duration_since(run.start).as_secs_f64();
        let mut due = Vec::new();
        while let Some(ev) = run.events.get(run.next) {
            if ev.at_secs > elapsed {
                break;
            }
            due.push(*ev);
            run.next += 1;
        }
        // Let the last notes ring out before the temporary bank goes away.
        let tail = run.events.last().map_or(0.0, |e| e.at_secs) + PREVIEW_TAIL_SECS;
        let done = run.next >= run.events.len() && elapsed >= tail;
        if let Some(conn) = self.keyboard_connection.as_ref() {
            for ev in due {
                let msg = if ev.vel == 0 {
                    MidiMessage::NoteOff {
                        key: ev.key.into(),
                        vel: 0.into(),
                    }
                } else {
                    MidiMessage::NoteOn {
                        key: ev.key.into(),
                        vel: ev.vel.into(),
                    }
                };
                conn.midi_event_untracked(ev.channel.into(), msg);
            }
        }
        if done {
            self.sound.preview = None;
            self.end_synth_preview();
        }
    }

    pub fn set_runtime_gain(&mut self, gain: f32) {
        self.runtime_gain = gain.clamp(0.0, 2.0);
    }

    pub fn runtime_gain(&self) -> f32 {
        self.runtime_gain
    }
}

#[cfg(all(test, feature = "synth"))]
mod tests {
    use super::*;
    use std::{
        cell::{Cell, RefCell},
        rc::Rc,
        sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
            mpsc::{Receiver, TryRecvError},
        },
    };
    use synth_backend::SynthEvent;

    #[test]
    fn without_a_usable_bundled_bank_the_status_is_no_bank() {
        let mut s = SoundState::new();
        s.default_path = Some(PathBuf::from("/app/default.sf2"));
        assert_eq!(s.bundled_status(), BankStatus::Idle);
        s.fallback_of = Some((PathBuf::from("/x/Gone.sf2"), Reason::Missing));
        assert_eq!(
            s.bundled_status(),
            BankStatus::Fallback {
                wanted: PathBuf::from("/x/Gone.sf2"),
                reason: Reason::Missing,
                playing: None
            }
        );
        s.bundled_failed = true;
        assert_eq!(s.bundled_status(), BankStatus::NoBank);
        s.bundled_failed = false;
        s.default_path = None;
        assert_eq!(s.bundled_status(), BankStatus::NoBank);
    }

    #[test]
    fn a_sync_keeps_the_bundled_bank_failure() {
        let mut s = SoundState::new();
        s.default_path = Some(PathBuf::from("/app/default.sf2"));
        s.bundled_failed = true;
        s.begin_sync(vec![PathBuf::from("/x/Other.sf2")]);
        assert_eq!(s.usable_bundled(), None);
        assert_eq!(s.bundled_status(), BankStatus::NoBank);
        assert_eq!(s.available, vec![PathBuf::from("/x/Other.sf2")]);
        assert!(s.fallback_of.is_none());
    }

    /// A synth backend with no device: it keeps the far end of every stream it "opened".
    #[derive(Default)]
    struct FakeAudio {
        broken: Cell<bool>,
        tries: Cell<usize>,
        streams: RefCell<Vec<(Receiver<SynthEvent>, Arc<AtomicBool>)>>,
    }

    fn manager_with(audio: &Rc<FakeAudio>) -> OutputManager {
        let audio = audio.clone();
        let mut manager = OutputManager::new();
        manager.synth_backend = SynthBackend::with_opener(Rc::new(move |rx, failed| {
            audio.tries.set(audio.tries.get() + 1);
            if audio.broken.get() {
                return Err("no device".into());
            }
            audio.streams.borrow_mut().push((rx, failed));
            Ok(Box::new(()))
        }));
        manager
    }

    fn gains(rx: &Receiver<SynthEvent>) -> Vec<f32> {
        rx.try_iter()
            .filter_map(|e| match e {
                SynthEvent::SetGain(g) => Some(g),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_synth_that_cannot_open_falls_back_to_no_output_and_says_so() {
        let audio = Rc::new(FakeAudio::default());
        audio.broken.set(true);
        let mut manager = manager_with(&audio);
        manager.connect(OutputDescriptor::Synth(None));
        assert_eq!(manager.output_connection.0, OutputDescriptor::DummyOutput);
        assert!(matches!(
            manager.keyboard_connection(),
            OutputConnection::DummyOutput
        ));
        assert_eq!(
            manager.take_notices(),
            vec![Notice {
                kind: NoticeKind::Error,
                text: NO_SOUND.into()
            }]
        );
        // Choosing it again tries the device again.
        audio.broken.set(false);
        manager.connect(OutputDescriptor::Synth(None));
        assert!(manager.is_synth_output());
        // A working output is given up too when the new one cannot open.
        audio.broken.set(true);
        manager.connect(OutputDescriptor::Synth(Some("Other.sf2".into())));
        assert_eq!(manager.output_connection.0, OutputDescriptor::DummyOutput);
    }

    #[test]
    fn a_dead_stream_is_rebuilt_after_growing_waits() {
        let audio = Rc::new(FakeAudio::default());
        let mut manager = manager_with(&audio);
        manager.connect(OutputDescriptor::Synth(None));
        manager.connection().set_gain(0.7);
        manager.set_keyboard_gain(0.4);
        // A scene holds on to its connection across the rebuild.
        let held = manager.connection().clone();
        let t0 = Instant::now();
        manager.recover(t0);
        assert_eq!(audio.tries.get(), 2, "nothing died yet");

        audio.streams.borrow()[0].1.store(true, Ordering::Relaxed);
        audio.broken.set(true);
        manager.recover(t0);
        assert_eq!(manager.take_notices()[0].text, SOUND_STOPPED);
        // Both streams are gone, so nothing can pile up.
        held.stop_all();
        for (rx, _) in audio.streams.borrow().iter() {
            rx.try_iter().for_each(drop);
            assert_eq!(rx.try_recv().err(), Some(TryRecvError::Disconnected));
        }

        let mut at = t0;
        for (i, wait) in [1, 2, 5, 10, 10].into_iter().enumerate() {
            at += Duration::from_secs(wait);
            manager.recover(at - Duration::from_millis(1));
            assert_eq!(audio.tries.get(), 2 + i, "try {i} came early");
            manager.recover(at);
            assert_eq!(audio.tries.get(), 3 + i, "try {i} is due");
        }

        audio.broken.set(false);
        manager.recover(at + Duration::from_secs(10));
        let streams = audio.streams.borrow();
        assert_eq!(streams.len(), 4);
        assert_eq!(gains(&streams[2].0), [0.7]);
        assert_eq!(gains(&streams[3].0), [0.4]);
        held.set_gain(0.9);
        assert_eq!(gains(&streams[2].0), [0.9]);
        assert!(manager.take_notices().is_empty(), "told once");
    }

    #[test]
    fn a_stream_that_dies_again_at_once_keeps_waiting_longer() {
        let audio = Rc::new(FakeAudio::default());
        let mut manager = manager_with(&audio);
        manager.connect(OutputDescriptor::Synth(None));
        let die = || {
            let streams = audio.streams.borrow();
            streams.last().unwrap().1.store(true, Ordering::Relaxed);
        };
        let t0 = Instant::now();
        die();
        manager.recover(t0);
        let t1 = t0 + retry_delay(0);
        manager.recover(t1);
        die();
        manager.recover(t1);
        assert_eq!(manager.sound.recovery.next, Some(t1 + retry_delay(1)));
        let t2 = t1 + retry_delay(1);
        manager.recover(t2);
        die();
        manager.recover(t2 + STABLE);
        assert_eq!(
            manager.sound.recovery.next,
            Some(t2 + STABLE + retry_delay(0))
        );
    }

    #[test]
    fn the_sound_messages_fit_their_toast() {
        use crate::ui::kit::toast::whole_in_a_toast;
        for pct in [100, 130] {
            for message in [NO_SOUND, SOUND_STOPPED] {
                assert!(whole_in_a_toast(message, pct), "{pct}%: {message}");
            }
        }
    }

    #[test]
    fn the_same_notice_is_not_queued_twice() {
        let mut s = SoundState::new();
        s.notify(NoticeKind::Warning, "a".into());
        s.notify(NoticeKind::Warning, "a".into());
        s.notify(NoticeKind::Error, "b".into());
        assert_eq!(s.notices.len(), 2);
        assert_eq!(
            s.notices[1],
            Notice {
                kind: NoticeKind::Error,
                text: "b".into()
            }
        );
    }
}
