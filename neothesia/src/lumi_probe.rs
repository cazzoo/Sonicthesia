//! `--lumi-probe`: a plain-text hardware diagnostic for ROLI LUMI Keys.
//!
//! Besides the light program, it asks whether the keyboard's own light settings
//! take effect, once before the program is uploaded and once after it ended.
//! Prints one `[PASS]`/`[FAIL]`/`[SKIP]` line per stage and a copy-pasteable summary. Never
//! opens a window and never writes config. Once API mode has begun, endAPIMode is always sent
//! before returning.

use devices::{
    DeviceEvent, DeviceId, DeviceInfo, DeviceKind, DeviceManager, DeviceSettings, MidirBackend,
    PortBackend,
};
use lumi::factory::{ColourMode, DEVICE_ID as FACTORY_ADDRESS};
use lumi::{DeviceMessage, HostMessage, LumiSession, SessionState, decode, encode, serial_request};
use midi_file::midly::MidiMessage;
use std::{
    collections::{BTreeSet, VecDeque},
    panic::{AssertUnwindSafe, catch_unwind},
    time::{Duration, Instant},
};

const PROMPT_TIMEOUT: Duration = Duration::from_secs(10);
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
const PING_WINDOW: Duration = Duration::from_secs(5);
const SWEEP: Duration = Duration::from_millis(3000);
const SETTLE: Duration = Duration::from_millis(800);
const LOWEST_KEY_PROMPT: &str = "Press the LOWEST key on the LUMI (waiting up to 10 s)...";

const SETTINGS_BEFORE: &str = "Settings (before the light program)";
const SETTINGS_AFTER: &str = "Settings (after the light program)";
/// Addresses tried for the light settings: the factory one the app uses, then the
/// first and the last topology index.
const SETTINGS_ADDRESSES: [u8; 3] = [FACTORY_ADDRESS, 0, 63];
const COLOUR_MODE_ITEM: u8 = 20;
const BRIGHTNESS_ITEM: u8 = 36;
const CONFIG_WAIT: Duration = Duration::from_millis(500);
const BETWEEN_SETTINGS: Duration = Duration::from_millis(100);
const RAINBOW_TIME: Duration = Duration::from_millis(1500);
const AFTER_PROGRAM: Duration = Duration::from_millis(1500);
const CHOOSE_AGAIN: &str = "Please choose your colours again in the app.";

fn address_name(address: u8) -> String {
    if address == FACTORY_ADDRESS {
        format!("{address:#04X}")
    } else {
        address.to_string()
    }
}

/// What a settings stage found; `passed` is `None` when it did not run.
#[derive(Clone, Copy, Default)]
struct Settings {
    passed: Option<bool>,
    address: Option<u8>,
}

fn settings_verdict(before: Settings, after: Settings) -> &'static str {
    match (before.passed, after.passed) {
        (Some(true), Some(true)) => "settings work before and after the light program",
        (Some(true), Some(false)) => {
            "the LUMI ignores its light settings after the light program ran"
        }
        (Some(false), Some(false)) => "the LUMI never reacted to the settings",
        (Some(false), Some(true)) => "settings work only after the light program ran",
        _ => "unknown (a settings stage did not run)",
    }
}

/// Everything the probe needs from the outside world; a test drives it with a fake backend
/// and a simulated device on a virtual clock.
pub trait ProbeIo {
    /// Waits a few milliseconds, then returns the current time and any new device events.
    fn tick(&mut self) -> (Instant, Vec<DeviceEvent>);
    /// Sends one raw MIDI message (e.g. a SysEx) to the device's paired output.
    fn send(&mut self, id: &DeviceId, bytes: &[u8]) -> Result<(), String>;
    fn input_names(&mut self) -> Result<Vec<String>, String>;
    fn output_names(&mut self) -> Result<Vec<String>, String>;
    fn devices(&mut self) -> Vec<(DeviceInfo, DeviceSettings, bool)>;
    fn print(&mut self, line: &str);
    /// Called after the final endAPIMode: give asynchronous MIDI sends time to leave the
    /// process before it exits.
    fn flush(&mut self) {}
}

/// Production I/O: midir through `DeviceManager` and the wall clock.
struct RealIo {
    mgr: DeviceManager<MidirBackend>,
    inputs: Result<Vec<String>, String>,
    outputs: Result<Vec<String>, String>,
}

impl RealIo {
    fn new() -> Self {
        let mut backend = MidirBackend::default();
        let inputs = backend.list_inputs();
        let outputs = backend.list_outputs();
        Self {
            mgr: DeviceManager::new(backend, Default::default(), None),
            inputs,
            outputs,
        }
    }
}

impl ProbeIo for RealIo {
    fn tick(&mut self) -> (Instant, Vec<DeviceEvent>) {
        std::thread::sleep(Duration::from_millis(5));
        let now = Instant::now();
        (now, self.mgr.poll(now))
    }
    fn send(&mut self, id: &DeviceId, bytes: &[u8]) -> Result<(), String> {
        self.mgr.send(id, bytes)
    }
    fn input_names(&mut self) -> Result<Vec<String>, String> {
        self.inputs.clone()
    }
    fn output_names(&mut self) -> Result<Vec<String>, String> {
        self.outputs.clone()
    }
    fn devices(&mut self) -> Vec<(DeviceInfo, DeviceSettings, bool)> {
        self.mgr.devices()
    }
    fn print(&mut self, line: &str) {
        println!("{line}");
    }
    fn flush(&mut self) {
        use std::io::Write;
        let _ = std::io::stdout().flush();
        // WinMM/CoreMIDI send SysEx asynchronously; exiting right away can drop it.
        std::thread::sleep(Duration::from_millis(200));
    }
}

/// Runs the probe against real hardware. Exit code 0 unless a stage failed.
pub fn run_probe() -> i32 {
    run_probe_with(&mut RealIo::new())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Status {
    Pass,
    Fail,
    Skip,
}

impl Status {
    fn tag(self) -> &'static str {
        match self {
            Status::Pass => "[PASS]",
            Status::Fail => "[FAIL]",
            Status::Skip => "[SKIP]",
        }
    }
}

struct Stage {
    name: &'static str,
    status: Status,
    ms: u128,
    detail: String,
}

impl Stage {
    fn line(&self) -> String {
        format!(
            "{} {} ({} ms) {}",
            self.status.tag(),
            self.name,
            self.ms,
            self.detail
        )
    }
}

fn hex(bytes: &[u8]) -> String {
    let mut s: Vec<String> = bytes.iter().take(48).map(|b| format!("{b:02X}")).collect();
    if bytes.len() > 48 {
        s.push(format!("... ({} bytes)", bytes.len()));
    }
    s.join(" ")
}

fn list(r: Result<Vec<String>, String>) -> Vec<String> {
    match r {
        Ok(v) if v.is_empty() => vec!["(none)".into()],
        Ok(v) => v.into_iter().map(|n| format!("'{n}'")).collect(),
        Err(e) => vec![format!("(listing failed: {e})")],
    }
}

fn lerp_colour(i: usize) -> [u8; 3] {
    let f = i as f32 / 23.0;
    [(255.0 * (1.0 - f)) as u8, (255.0 * f) as u8, 0]
}

struct Probe<'a, I: ProbeIo> {
    io: &'a mut I,
    id: DeviceId,
    session: LumiSession,
    now: Instant,
    notes: VecDeque<u8>,
    aborted: Option<String>,
    disconnected: bool,
    // observations
    serial: Option<String>,
    firmware: Option<String>,
    sysex_rx: u32,
    decoded_rx: u32,
    undecoded: Vec<Vec<u8>>,
    began: bool,
    t_first_ack: Option<Instant>,
    t_challenging: Option<Instant>,
    t_ready: Option<Instant>,
    /// ack_reseeds counted during the 5 s ping stage only.
    ping_reseeds: Option<u32>,
    /// Set while waiting for the replies to the settings requests.
    collecting: bool,
    /// `(item, value, min, max)` of every config update received then.
    configs: Vec<(u8, i32, i32, i32)>,
    /// Topology index bits of those replies, as received.
    reply_indices: BTreeSet<u8>,
    stages: Vec<Stage>,
}

impl<'a, I: ProbeIo> Probe<'a, I> {
    fn say(&mut self, s: &str) {
        self.io.print(s);
    }

    fn record(&mut self, name: &'static str, status: Status, since: Instant, detail: String) {
        let detail = if self.began {
            let st = self.session.stats();
            format!(
                "{detail} [session {:?}, re-uploads {}, lost {}, ack_reseeds={}]",
                self.session.state(),
                st.reuploads,
                st.lost_count,
                st.ack_reseeds
            )
        } else {
            detail
        };
        let st = Stage {
            name,
            status,
            ms: self.now.saturating_duration_since(since).as_millis(),
            detail,
        };
        let line = st.line();
        self.io.print(&line);
        self.stages.push(st);
    }

    /// One step of the main loop: clock, device events, session, outgoing SysEx.
    fn pump(&mut self) {
        let (now, events) = self.io.tick();
        self.now = now;
        let mut incoming = Vec::new();
        for ev in events {
            match ev {
                DeviceEvent::SysEx { device, bytes } if device == self.id => {
                    self.sysex_rx += 1;
                    if self.collecting && bytes.len() > 5 {
                        self.reply_indices.insert(bytes[5] & 0x3F);
                    }
                    match decode(&bytes) {
                        Some((_, _, msgs)) => {
                            self.decoded_rx += 1;
                            for m in &msgs {
                                match m {
                                    DeviceMessage::Topology { devices } => {
                                        if let Some(d) = devices.first() {
                                            self.serial.get_or_insert(d.serial.clone());
                                        }
                                    }
                                    DeviceMessage::Version { version, .. } => {
                                        self.firmware.get_or_insert(version.clone());
                                    }
                                    DeviceMessage::ConfigUpdate {
                                        item,
                                        value,
                                        min,
                                        max,
                                    } if self.collecting => {
                                        self.configs.push((*item, *value, *min, *max));
                                    }
                                    _ => {}
                                }
                            }
                        }
                        None if self.undecoded.len() < 3 => self.undecoded.push(bytes.clone()),
                        None => {}
                    }
                    incoming.push(bytes);
                }
                DeviceEvent::Midi {
                    device,
                    message: MidiMessage::NoteOn { key, .. },
                    ..
                } if device == self.id => self.notes.push_back(key.as_int()),
                DeviceEvent::Disconnected(d) if d == self.id => {
                    self.disconnected = true;
                    self.aborted.get_or_insert("the LUMI disconnected".into());
                }
                _ => {}
            }
        }
        let out = self.session.poll(now, &incoming);
        for frame in out {
            if let Err(e) = self.io.send(&self.id, &frame) {
                self.aborted.get_or_insert(format!("send failed: {e}"));
            }
        }
        if self.t_first_ack.is_none() && self.session.stats().acks > 0 {
            self.t_first_ack = Some(now);
        }
        match self.session.state() {
            SessionState::Challenging => {
                self.t_challenging.get_or_insert(now);
            }
            SessionState::Ready => {
                self.t_challenging.get_or_insert(now);
                self.t_ready.get_or_insert(now);
            }
            _ => {}
        }
    }

    fn pump_for(&mut self, d: Duration) {
        let end = self.now + d;
        while self.now < end && self.aborted.is_none() {
            self.pump();
        }
    }

    /// Waits for a key press; `None` on timeout or abort.
    fn wait_key(&mut self, timeout: Duration) -> Option<u8> {
        self.notes.clear();
        let end = self.now + timeout;
        while self.now < end && self.aborted.is_none() {
            self.pump();
            if let Some(n) = self.notes.pop_front() {
                return Some(n);
            }
        }
        None
    }

    fn is_ready(&self) -> bool {
        *self.session.state() == SessionState::Ready && self.aborted.is_none()
    }

    // ---- light settings (plain SysEx, no session involved) ----

    fn send_setting(&mut self, address: u8, msg: HostMessage, errors: &mut Vec<String>) {
        if let Err(e) = self.io.send(&self.id, &encode(address, &msg)) {
            let line = format!("send to address {} failed: {e}", address_name(address));
            if !errors.contains(&line) {
                errors.push(line);
            }
        }
    }

    fn set_item(&mut self, address: u8, item: u8, value: i32, errors: &mut Vec<String>) {
        self.send_setting(address, HostMessage::ConfigSet { item, value }, errors);
    }

    /// Rainbow, then night (dark keys), at each address until the user sees it.
    /// Returns the address that worked.
    fn dark_test(&mut self, addresses: &[u8], errors: &mut Vec<String>) -> Option<u8> {
        for &address in addresses {
            if self.aborted.is_some() {
                break;
            }
            self.say(&format!(
                "Settings test at address {}: the keys show a rainbow, then go dark...",
                address_name(address)
            ));
            self.set_item(address, BRIGHTNESS_ITEM, 100, errors);
            self.pump_for(BETWEEN_SETTINGS);
            let rainbow = ColourMode::Rainbow as i32;
            self.set_item(address, COLOUR_MODE_ITEM, rainbow, errors);
            self.pump_for(RAINBOW_TIME);
            let night = ColourMode::Night as i32;
            self.set_item(address, COLOUR_MODE_ITEM, night, errors);
            self.say(
                "Did the keys go from a rainbow to dark? Press the LOWEST key for yes, \
                 wait 10 s for no.",
            );
            if self.wait_key(PROMPT_TIMEOUT).is_some() {
                return Some(address);
            }
        }
        None
    }

    fn record_settings(
        &mut self,
        name: &'static str,
        since: Instant,
        address: Option<u8>,
        errors: Vec<String>,
    ) -> Settings {
        if self.disconnected {
            self.record(name, Status::Skip, since, "the LUMI disconnected".into());
            return Settings::default();
        }
        let (status, mut detail) = match address {
            Some(a) => (
                Status::Pass,
                format!("worked with address {}", address_name(a)),
            ),
            None => (
                Status::Fail,
                "the keys were never seen going from a rainbow to dark".into(),
            ),
        };
        for e in errors {
            detail = format!("{detail}; {e}");
        }
        self.record(name, status, since, detail);
        Settings {
            passed: Some(address.is_some()),
            address,
        }
    }

    /// The first value reported for `item`.
    fn reported(&self, item: u8) -> Option<(i32, i32, i32)> {
        self.configs
            .iter()
            .find(|(i, ..)| *i == item)
            .map(|&(_, value, min, max)| (value, min, max))
    }

    fn config_report(&self) -> String {
        if self.configs.is_empty() {
            return "not reported".into();
        }
        let one = |item, name| match self.reported(item) {
            Some((value, min, max)) => format!("{name} {value} ({min}..{max})"),
            None => format!("{name} not reported"),
        };
        let all: Vec<String> = self
            .configs
            .iter()
            .map(|(i, v, lo, hi)| format!("item {i} = {v} ({lo}..{hi})"))
            .collect();
        format!(
            "{}, {} [all replies: {}]",
            one(COLOUR_MODE_ITEM, "colour mode"),
            one(BRIGHTNESS_ITEM, "brightness"),
            all.join("; ")
        )
    }

    fn reply_index_report(&self) -> String {
        if self.reply_indices.is_empty() {
            return "none".into();
        }
        let all: Vec<String> = self.reply_indices.iter().map(u8::to_string).collect();
        all.join(", ")
    }

    fn settings_before(&mut self) -> Settings {
        if self.disconnected {
            return self.record_settings(SETTINGS_BEFORE, self.now, None, Vec::new());
        }
        let t0 = self.now;
        let mut errors = Vec::new();
        self.say("Reading the current light settings...");
        self.collecting = true;
        for item in [COLOUR_MODE_ITEM, BRIGHTNESS_ITEM] {
            for address in SETTINGS_ADDRESSES {
                self.send_setting(address, HostMessage::ConfigRequest { item }, &mut errors);
            }
        }
        self.pump_for(CONFIG_WAIT);
        self.collecting = false;
        let report = self.config_report();
        self.say(&format!("Light settings: {report}"));
        let address = self.dark_test(&SETTINGS_ADDRESSES, &mut errors);
        self.record_settings(SETTINGS_BEFORE, t0, address, errors)
    }

    /// Runs `f` even though an earlier stage gave up (no API mode, say): plain
    /// settings messages do not need it. A disconnect during `f` still stops it.
    fn despite_abort<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let earlier = self.aborted.take();
        let out = f(self);
        self.aborted = earlier.or(self.aborted.take());
        out
    }

    fn settings_after(&mut self, before: Settings) -> Settings {
        if self.disconnected {
            return self.record_settings(SETTINGS_AFTER, self.now, None, Vec::new());
        }
        self.despite_abort(|p| {
            let t0 = p.now;
            let mut errors = Vec::new();
            p.pump_for(AFTER_PROGRAM);
            let address = match before.address {
                Some(a) => p.dark_test(&[a], &mut errors),
                None => p.dark_test(&SETTINGS_ADDRESSES, &mut errors),
            };
            p.record_settings(SETTINGS_AFTER, t0, address, errors)
        })
    }

    /// Puts back the colour mode and brightness read before the test.
    fn restore_settings(&mut self) {
        if self.disconnected {
            self.say(&format!(
                "The LUMI disconnected, so its light settings were not restored. {CHOOSE_AGAIN}"
            ));
            return;
        }
        let colour = self.reported(COLOUR_MODE_ITEM).map(|c| c.0);
        let brightness = self.reported(BRIGHTNESS_ITEM).map(|b| b.0);
        let mut errors = Vec::new();
        self.despite_abort(|p| {
            for (item, value) in [
                (BRIGHTNESS_ITEM, brightness.unwrap_or(100)),
                (
                    COLOUR_MODE_ITEM,
                    colour.unwrap_or(ColourMode::Rainbow as i32),
                ),
            ] {
                for address in SETTINGS_ADDRESSES {
                    p.set_item(address, item, value, &mut errors);
                }
                p.pump_for(BETWEEN_SETTINGS);
            }
        });
        for e in errors {
            self.say(&e);
        }
        if colour.is_none() || brightness.is_none() {
            self.say(&format!(
                "The LUMI did not report its light settings: what was missing is now rainbow \
                 colours or full brightness. {CHOOSE_AGAIN}"
            ));
        }
    }

    // ---- stages ----

    fn connect(&mut self) {
        self.say("Connecting: beginning API mode, uploading the light program...");
        let t0 = self.now;
        self.session.start(t0);
        self.began = true;
        while self.aborted.is_none()
            && !matches!(
                self.session.state(),
                SessionState::Ready | SessionState::Failed(_) | SessionState::Lost
            )
            && self.now.saturating_duration_since(t0) < CONNECT_TIMEOUT
        {
            self.pump();
        }
        let state = self.session.state().clone();
        let stats = self.session.stats().clone();
        let firmware_failed = matches!(&state, SessionState::Failed(_));

        // 3: serial / topology / firmware
        let fw = self.firmware.clone().or(stats.firmware.clone());
        let detail = format!(
            "serial {}, firmware {}",
            self.serial.as_deref().unwrap_or("not reported"),
            fw.as_deref().unwrap_or("not reported")
        );
        if firmware_failed {
            self.record(
                "Serial / topology / firmware",
                Status::Fail,
                t0,
                format!("{detail}; LUMI lights need firmware 1.3 or newer"),
            );
        } else if self.serial.is_none() && fw.is_none() {
            self.record(
                "Serial / topology / firmware",
                Status::Skip,
                t0,
                "the device sent no topology or version reply (continuing anyway)".into(),
            );
        } else {
            self.record("Serial / topology / firmware", Status::Pass, t0, detail);
        }

        // 4: API mode
        match self.t_first_ack {
            Some(t) => {
                let at = self.now;
                self.now = t;
                self.record(
                    "API mode (begin)",
                    Status::Pass,
                    t0,
                    "device acknowledged beginAPIMode".into(),
                );
                self.now = at;
            }
            None => {
                self.record(
                    "API mode (begin)",
                    Status::Fail,
                    t0,
                    format!(
                        "no ACK from the device (session state: {state:?}); {}",
                        self.aborted
                            .clone()
                            .unwrap_or_else(|| "is another app (ROLI Dashboard) using it?".into())
                    ),
                );
            }
        }

        // 5: upload
        let upload_start = self.t_first_ack.unwrap_or(t0);
        if let Some(t) = self.t_challenging {
            let at = self.now;
            self.now = t;
            self.record(
                "Program upload",
                Status::Pass,
                upload_start,
                format!(
                    "{} packets, {} retransmits, {} re-uploads, lost {}x, ack_reseeds={}",
                    stats.packets_sent,
                    stats.retransmits,
                    stats.reuploads,
                    stats.lost_count,
                    stats.ack_reseeds
                ),
            );
            self.now = at;
        } else if self.t_first_ack.is_some() && !firmware_failed {
            self.record(
                "Program upload",
                Status::Fail,
                upload_start,
                format!(
                    "stalled: {} packets sent, {} retransmits, {} ACKs",
                    stats.packets_sent, stats.retransmits, stats.acks
                ),
            );
        } else {
            self.record(
                "Program upload",
                Status::Skip,
                self.now,
                "not reached".into(),
            );
        }

        // 6: challenge
        if let Some(t) = self.t_ready {
            let at = self.now;
            self.now = t;
            self.record(
                "Challenge",
                Status::Pass,
                self.t_challenging.unwrap_or(t0),
                "program echoed the challenge: the light program is running".into(),
            );
            self.now = at;
        } else if self.t_challenging.is_some() {
            self.record(
                "Challenge",
                Status::Fail,
                self.t_challenging.unwrap_or(t0),
                "the program never echoed the challenge".into(),
            );
        } else {
            self.record("Challenge", Status::Skip, self.now, "not reached".into());
        }

        // 4 (cont.): five seconds of pings
        if self.is_ready() {
            let before = self.session.stats().acks;
            let reseeds0 = self.session.stats().ack_reseeds;
            let (re0, lost0) = (
                self.session.stats().reuploads,
                self.session.stats().lost_count,
            );
            let t = self.now;
            let end = self.now + PING_WINDOW;
            let mut left_ready = false;
            while self.now < end && self.aborted.is_none() {
                self.pump();
                left_ready |= *self.session.state() != SessionState::Ready;
            }
            let got = self.session.stats().acks - before;
            self.ping_reseeds = Some(self.session.stats().ack_reseeds - reseeds0);
            let churn =
                self.session.stats().reuploads - re0 + self.session.stats().lost_count - lost0;
            let (status, note) = if left_ready || churn > 0 {
                (
                    Status::Fail,
                    "; the session left Ready during the window (re-upload or lost)",
                )
            } else if got >= 3 || self.aborted.is_some() && got > 0 {
                (Status::Pass, "")
            } else {
                (Status::Fail, "")
            };
            self.record(
                "API mode (5 s of pings)",
                status,
                t,
                format!("{got} ACKs for about 12 pings{note}"),
            );
        } else {
            self.record(
                "API mode (5 s of pings)",
                Status::Skip,
                self.now,
                "API mode not ready".into(),
            );
        }
    }

    fn skip_if_not_ready(&mut self, name: &'static str) -> bool {
        if self.is_ready() {
            return false;
        }
        let why = self
            .aborted
            .clone()
            .unwrap_or_else(|| "API mode not ready".into());
        self.record(name, Status::Skip, self.now, why);
        true
    }

    fn sweep(&mut self) {
        if self.skip_if_not_ready("Light sweep") {
            return;
        }
        let t0 = self.now;
        self.say("Light sweep: keys should light up red to green over 3 seconds...");
        while self.now.saturating_duration_since(t0) < SWEEP && self.aborted.is_none() {
            let lit =
                ((self.now.saturating_duration_since(t0).as_millis() * 24 / SWEEP.as_millis())
                    as usize
                    + 1)
                .min(24);
            let mut keys = [[0u8; 3]; 24];
            for (i, k) in keys.iter_mut().enumerate().take(lit) {
                *k = lerp_colour(i);
            }
            self.session.set_keys(keys);
            self.pump();
        }
        let mut keys = [[0u8; 3]; 24];
        for (i, k) in keys.iter_mut().enumerate() {
            *k = lerp_colour(i);
        }
        self.session.set_keys(keys);
        self.say(
            "Did keys light up from left to right? Press the LOWEST key to answer yes, \
             wait 10 s for no.",
        );
        let answer = self.wait_key(PROMPT_TIMEOUT);
        self.session.set_keys([[0; 3]; 24]);
        self.pump_for(Duration::from_millis(300));
        match answer {
            Some(n) => self.record(
                "Light sweep",
                Status::Pass,
                t0,
                format!("answered yes (note {n})"),
            ),
            None => match self.aborted.clone() {
                Some(why) => self.record("Light sweep", Status::Skip, t0, why),
                None => self.record(
                    "Light sweep",
                    Status::Fail,
                    t0,
                    "no confirmation: lights not seen? (no key pressed within 10 s)".into(),
                ),
            },
        }
    }

    /// Returns the octave verdict line for the summary.
    fn octave(&mut self) -> String {
        const NAME: &str = "Octave";
        if self.skip_if_not_ready(NAME) {
            return "octave model: unknown (stage skipped)".into();
        }
        let t0 = self.now;
        self.session.request_octave();
        self.pump_for(SETTLE);
        let reported = self.session.octave();
        let (cur, min, max) = reported.unwrap_or((0, -4, 5));
        let assumed = if reported.is_none() {
            self.say("Octave not reported by the device, assuming 0 (range -4..5).");
            "; octave not reported, assumed 0 (range -4..5)"
        } else {
            ""
        };
        self.say(&format!(
            "Octave is {cur} (range {min}..{max}). {LOWEST_KEY_PROMPT}"
        ));
        let Some(n1) = self.wait_key(PROMPT_TIMEOUT) else {
            self.record(NAME, Status::Skip, t0, "no key pressed".into());
            return "octave model: unknown (no key pressed)".into();
        };
        self.pump_for(SETTLE);
        let target = if cur < max { cur + 1 } else { cur - 1 };
        self.session.set_octave(target);
        self.pump_for(SETTLE);
        self.say(&format!("Octave changed to {target}. {LOWEST_KEY_PROMPT}"));
        let n2 = self.wait_key(PROMPT_TIMEOUT);
        self.session.set_octave(cur);
        self.pump_for(SETTLE);
        let Some(n2) = n2 else {
            self.record(NAME, Status::Skip, t0, "no key pressed".into());
            return "octave model: unknown (second prompt timed out)".into();
        };
        let diff = (n2 as i32 - n1 as i32).abs();
        let (status, verdict) = match diff {
            12 => (
                Status::Pass,
                "NotesIncludeShift (notes move by 12 with the octave)".to_string(),
            ),
            0 => (
                Status::Pass,
                "NotesFixed (notes do not change with the octave)".to_string(),
            ),
            d => (
                Status::Fail,
                format!("unexpected note difference {d} (expected 0 or 12)"),
            ),
        };
        let line = format!(
            "note {n1} at octave {cur}, note {n2} at octave {target}: {verdict}; octave restored to {cur}{assumed}"
        );
        self.record(NAME, status, t0, line);
        format!("octave model: {verdict}{assumed}")
    }

    fn finish(&mut self) {
        let t0 = self.now;
        let state = self.session.state().clone();
        let mut sent = "not needed (API mode never began)".to_string();
        if self.began {
            match state {
                SessionState::Failed(_) => {
                    // The session already sent endAPIMode when it failed.
                    sent = "sent".into();
                }
                _ => {
                    self.session.end(self.now);
                    let out = self.session.poll(self.now, &[]);
                    sent = if out.is_empty() {
                        "not needed".into()
                    } else {
                        let mut r = "sent".to_string();
                        for f in out {
                            if let Err(e) = self.io.send(&self.id, &f) {
                                r = format!("could not be sent ({e})");
                            }
                        }
                        r
                    };
                }
            }
        }
        let status = if sent.starts_with("could not") {
            Status::Fail
        } else {
            Status::Pass
        };
        self.record(
            "End",
            status,
            t0,
            format!("endAPIMode {sent}. Your LUMI should show its normal colours again."),
        );
    }
}

fn summary(
    p: &mut Probe<'_, impl ProbeIo>,
    extra: &[String],
    inputs: &[String],
    outputs: &[String],
) -> i32 {
    let mut lines = vec!["----- copy from here -----".to_string()];
    lines.push(format!(
        "Neothesia {} on {}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    ));
    lines.push(format!("inputs: {}", inputs.join(", ")));
    lines.push(format!("outputs: {}", outputs.join(", ")));
    if !p.id.0.is_empty() {
        lines.push(format!("device id: {}", p.id));
    }
    lines.extend(extra.iter().cloned());
    lines.push(format!(
        "SysEx received: {} ({} decoded)",
        p.sysex_rx, p.decoded_rx
    ));
    for u in &p.undecoded {
        lines.push(format!("undecoded SysEx: {}", hex(u)));
    }
    {
        let st = p.session.stats();
        lines.push(format!(
            "session: final state {:?}, re-uploads {}, lost {}, ack_reseeds={}, ACKs {}, aborted: {}",
            p.session.state(),
            st.reuploads,
            st.lost_count,
            st.ack_reseeds,
            st.acks,
            p.aborted.as_deref().unwrap_or("no")
        ));
    }
    let advances = p.ping_reseeds.is_some_and(|n| n > 0);
    lines.push(format!(
        "ack counter advances on pings: {}",
        if advances { "yes" } else { "no" }
    ));
    for s in &p.stages {
        lines.push(s.line());
    }
    lines.push("----- to here -----".into());
    for l in &lines {
        p.io.print(l);
    }
    if p.stages.iter().any(|s| s.status == Status::Fail) {
        1
    } else {
        0
    }
}

pub fn run_probe_with<I: ProbeIo>(io: &mut I) -> i32 {
    let os = std::env::consts::OS;
    let version = env!("CARGO_PKG_VERSION");
    io.print("Neothesia LUMI probe");
    io.print(&format!("[PASS] Environment: {os}, Neothesia {version}"));

    let inputs = list(io.input_names());
    let outputs = list(io.output_names());
    io.print("MIDI inputs:");
    for i in &inputs {
        io.print(&format!("  {i}"));
    }
    io.print("MIDI outputs:");
    for o in &outputs {
        io.print(&format!("  {o}"));
    }

    // Let the device manager scan and open the ports.
    let mut p = Probe {
        id: DeviceId(String::new()),
        session: LumiSession::new(0),
        now: Instant::now(),
        notes: VecDeque::new(),
        aborted: None,
        disconnected: false,
        serial: None,
        firmware: None,
        sysex_rx: 0,
        decoded_rx: 0,
        undecoded: Vec::new(),
        began: false,
        t_first_ack: None,
        t_challenging: None,
        t_ready: None,
        ping_reseeds: None,
        collecting: false,
        configs: Vec::new(),
        reply_indices: BTreeSet::new(),
        stages: vec![Stage {
            name: "Environment",
            status: Status::Pass,
            ms: 0,
            detail: format!("{os}, Neothesia {version}"),
        }],
        io,
    };
    let t0 = p.now;
    let (now, _) = p.io.tick();
    p.now = now;
    let t0 = t0.min(now);
    let mut found: Option<(DeviceInfo, bool)> = None;
    let scan_end = now + Duration::from_secs(2);
    while p.now < scan_end {
        let devs = p.io.devices();
        found = devs
            .iter()
            .find(|(i, _, _)| i.kind == DeviceKind::Lumi)
            .map(|(i, _, c)| (i.clone(), *c));
        if matches!(found, Some((_, true))) {
            break;
        }
        let (now, _) = p.io.tick();
        p.now = now;
    }
    let candidates: Vec<String> =
        p.io.devices()
            .iter()
            .filter(|(i, _, _)| i.kind == DeviceKind::Lumi)
            .map(|(i, _, c)| format!("'{}' ({})", i.id, if *c { "open" } else { "not opened" }))
            .collect();

    let Some((info, connected)) = found else {
        p.record(
            "Ports",
            Status::Fail,
            t0,
            "no input port with LUMI in its name".into(),
        );
        if inputs.iter().any(|i| i.starts_with("(listing failed")) {
            p.say("The system MIDI service could not be opened (see the listing errors above).");
        }
        p.say("No LUMI found. Is it connected (USB) or paired (Bluetooth)?");
        return summary(&mut p, &[], &inputs, &outputs).max(1);
    };
    p.id = info.id.clone();
    if !connected {
        p.record(
            "Ports",
            Status::Fail,
            t0,
            format!(
                "LUMI input found ({}) but it could not be opened; close other apps using it \
                 (ROLI Dashboard, DAWs)",
                candidates.join(", ")
            ),
        );
        return summary(&mut p, &[], &inputs, &outputs).max(1);
    }

    // Paired output: sending the read-only serial request proves the output opens.
    let id = p.id.clone();
    match p.io.send(&id, &serial_request()) {
        Ok(()) => {
            let extra = if candidates.len() > 1 {
                format!("; only the first is probed ({})", candidates.join(", "))
            } else {
                String::new()
            };
            p.record(
                "Ports",
                Status::Pass,
                t0,
                format!("LUMI input '{id}' open, paired output found{extra}"),
            );
        }
        Err(e) => {
            p.record(
                "Ports",
                Status::Fail,
                t0,
                format!("LUMI input '{id}' open but no matching output port ({e})"),
            );
            return summary(&mut p, &[], &inputs, &outputs).max(1);
        }
    }

    // A panic in a stage must still end API mode (the LUMI would stay in program mode).
    let mut before = Settings::default();
    let staged = catch_unwind(AssertUnwindSafe(|| {
        before = p.settings_before();
        p.connect();
        p.sweep();
        p.octave()
    }));
    let octave_line = match staged {
        Ok(l) => l,
        Err(_) => {
            let now = p.now;
            p.aborted.get_or_insert("the probe panicked".into());
            p.record(
                "Probe",
                Status::Fail,
                now,
                "internal error (panic); ending API mode".into(),
            );
            "octave model: unknown (probe panicked)".into()
        }
    };
    p.finish();
    let after = match catch_unwind(AssertUnwindSafe(|| p.settings_after(before))) {
        Ok(s) => s,
        Err(_) => {
            let now = p.now;
            p.record(
                "Probe",
                Status::Fail,
                now,
                "internal error (panic) in the last settings test".into(),
            );
            Settings::default()
        }
    };
    p.restore_settings();
    p.io.flush();
    let extra = vec![
        format!("serial: {}", p.serial.as_deref().unwrap_or("not reported")),
        format!(
            "firmware: {}",
            p.firmware.as_deref().unwrap_or("not reported")
        ),
        octave_line,
        format!("settings verdict: {}", settings_verdict(before, after)),
        format!("reported config: {}", p.config_report()),
        format!("config reply topology indices: {}", p.reply_index_report()),
    ];
    summary(&mut p, &extra, &inputs, &outputs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use devices::fake::FakeBackend;
    use lumi::sim::{LightSettings, Rx, SimDevice};

    struct TestIo {
        mgr: DeviceManager<FakeBackend>,
        fake: FakeBackend,
        sim: Option<SimDevice>,
        now: Instant,
        out: Vec<String>,
        press_at: Option<Instant>,
        presses: bool,
        panic_on: Option<&'static str>,
        flushed: bool,
        seen_dark: u32,
        unplug_on: Option<&'static str>,
        unplugged: bool,
    }

    impl TestIo {
        fn new(ports: &[&str], with_sim: bool, presses: bool) -> Self {
            let fake = FakeBackend::new(ports);
            fake.set_outputs(ports);
            let now = Instant::now();
            Self {
                mgr: DeviceManager::new(fake.clone(), Default::default(), None),
                fake,
                sim: with_sim.then(|| SimDevice::new(now)),
                now,
                out: Vec::new(),
                press_at: None,
                presses,
                panic_on: None,
                flushed: false,
                seen_dark: 0,
                unplug_on: None,
                unplugged: false,
            }
        }
        fn text(&self) -> String {
            self.out.join("\n")
        }
    }

    impl ProbeIo for TestIo {
        fn tick(&mut self) -> (Instant, Vec<DeviceEvent>) {
            self.now += Duration::from_millis(5);
            // Makes sure ports are open before injecting.
            let mut events = self.mgr.poll(self.now);
            if let Some(sim) = &mut self.sim
                && !self.unplugged
            {
                for f in sim.drain(self.now) {
                    self.fake.send_physical(0, &f);
                }
            }
            if self.press_at.is_some_and(|t| t <= self.now) {
                self.press_at = None;
                let oct = self.sim.as_ref().map_or(0, |s| s.octave);
                let note = (48 + 12 * oct) as u8;
                self.fake.send_physical(0, &[0x90, note, 100]);
            }
            events.extend(self.mgr.poll(self.now));
            (self.now, events)
        }
        fn send(&mut self, id: &DeviceId, bytes: &[u8]) -> Result<(), String> {
            self.mgr.send(id, bytes)?;
            if let Some(sim) = &mut self.sim {
                sim.receive(self.now, &[bytes.to_vec()]);
            }
            Ok(())
        }
        fn input_names(&mut self) -> Result<Vec<String>, String> {
            Ok(self.fake.0.borrow().ports.clone())
        }
        fn output_names(&mut self) -> Result<Vec<String>, String> {
            Ok(self.fake.0.borrow().outputs.clone())
        }
        fn devices(&mut self) -> Vec<(DeviceInfo, DeviceSettings, bool)> {
            self.mgr.devices()
        }
        fn flush(&mut self) {
            self.flushed = true;
        }
        fn print(&mut self, line: &str) {
            if self.panic_on.is_some_and(|p| line.contains(p)) {
                self.panic_on = None;
                panic!("injected test panic");
            }
            if self.unplug_on.is_some_and(|p| line.contains(p)) {
                self.unplug_on = None;
                self.unplugged = true;
                self.press_at = None;
                self.fake.set_ports(&[]);
            }
            // The settings question is answered "yes" only if the keys went dark.
            let asked = if line.contains("from a rainbow to dark") {
                let dark = self.sim.as_ref().map_or(0, |s| s.darkened);
                std::mem::replace(&mut self.seen_dark, dark) < dark
            } else {
                line.contains("Press the LOWEST key")
            };
            if asked && self.presses && !self.unplugged {
                self.press_at = Some(self.now + Duration::from_millis(200));
            }
            self.out.push(line.to_string());
        }
    }

    fn ends(io: &TestIo) -> usize {
        io.sim.as_ref().unwrap().count(|r| *r == Rx::End)
    }

    #[test]
    fn probe_no_lumi_exits_1() {
        let mut io = TestIo::new(&["Piano"], false, false);
        assert_eq!(run_probe_with(&mut io), 1);
        let t = io.text();
        assert!(t.contains("No LUMI found"), "{t}");
        assert!(t.contains("----- copy from here -----"));
        assert!(io.fake.0.borrow().sent.lock().unwrap().is_empty());
    }

    #[test]
    fn probe_happy_path_with_sim() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, true);
        let code = run_probe_with(&mut io);
        let t = io.text();
        assert_eq!(code, 0, "{t}");
        assert!(!t.contains("[FAIL]") && !t.contains("[SKIP]"), "{t}");
        assert!(t.contains("re-uploads 0, lost 0"), "{t}");
        assert!(
            t.contains("session: final state Ended, re-uploads 0"),
            "{t}"
        );
        assert!(io.flushed, "flush after final endAPIMode");
        for stage in [
            "Environment",
            "Ports",
            "Settings (before the light program)",
            "Settings (after the light program)",
            "Serial / topology / firmware",
            "API mode (begin)",
            "API mode (5 s of pings)",
            "Program upload",
            "Challenge",
            "Light sweep",
            "Octave",
            "End",
        ] {
            assert!(t.contains(&format!("[PASS] {stage}")), "{stage}\n{t}");
        }
        assert!(t.contains("NotesIncludeShift"), "{t}");
        assert!(t.contains("firmware 1.3.9"), "{t}");
        assert!(t.contains("Your LUMI should show its normal colours again."));
        // One endAPIMode from the handshake reset and exactly one closing endAPIMode, last.
        let sim = io.sim.as_ref().unwrap();
        assert_eq!(ends(&io), 2, "{t}");
        let last_cmd = sim
            .log
            .iter()
            .map(|(_, r)| r)
            .rfind(|r| !matches!(r, Rx::Ping | Rx::Other | Rx::ConfigSet(20 | 36, _)));
        assert_eq!(last_cmd, Some(&Rx::End));
        assert_eq!(sim.octave, 0, "octave restored");
    }

    fn probe(setup: impl FnOnce(&mut SimDevice)) -> (i32, TestIo) {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, true);
        setup(io.sim.as_mut().unwrap());
        let code = run_probe_with(&mut io);
        (code, io)
    }

    fn dark_sets(io: &TestIo) -> usize {
        io.sim
            .as_ref()
            .unwrap()
            .count(|r| *r == Rx::ConfigSet(20, 3))
    }

    #[test]
    fn settings_work_before_and_after_and_are_restored() {
        let (code, io) = probe(|s| {
            s.colour_mode = 1;
            s.brightness = 70;
        });
        let t = io.text();
        assert_eq!(code, 0, "{t}");
        assert!(
            t.contains("settings verdict: settings work before and after the light program"),
            "{t}"
        );
        assert!(
            t.contains("colour mode 1 (0..3), brightness 70 (0..100)"),
            "{t}"
        );
        assert!(t.contains("config reply topology indices: 0"), "{t}");
        assert!(t.contains("worked with address 0x37"), "{t}");
        assert_eq!(dark_sets(&io), 2, "one address each time\n{t}");
        let sim = io.sim.as_ref().unwrap();
        assert_eq!((sim.colour_mode, sim.brightness), (1, 70), "restored");
        assert!(!t.contains("choose your colours again"), "{t}");
        // Before the light program nothing but plain settings messages is sent.
        let first = sim.log.iter().find_map(|(_, r)| match r {
            Rx::ConfigRequest(20 | 36) | Rx::ConfigSet(20 | 36, _) => None,
            r => Some(r.clone()),
        });
        assert_eq!(first, Some(Rx::Topology), "the handshake comes first");
    }

    #[test]
    fn settings_the_lumi_never_reacts_to() {
        let (code, io) = probe(|s| s.light_settings = LightSettings::Ignored);
        let t = io.text();
        assert_eq!(code, 1, "{t}");
        assert!(
            t.contains("[FAIL] Settings (before the light program)"),
            "{t}"
        );
        assert!(
            t.contains("[FAIL] Settings (after the light program)"),
            "{t}"
        );
        assert!(t.contains("the LUMI never reacted to the settings"), "{t}");
        assert_eq!(dark_sets(&io), 6, "all three addresses, twice\n{t}");
    }

    #[test]
    fn settings_ignored_after_the_light_program() {
        let (code, io) = probe(|s| s.light_settings = LightSettings::UntilProgramRan);
        let t = io.text();
        assert_eq!(code, 1, "{t}");
        assert!(
            t.contains("[PASS] Settings (before the light program)"),
            "{t}"
        );
        assert!(
            t.contains("[FAIL] Settings (after the light program)"),
            "{t}"
        );
        assert!(
            t.contains("the LUMI ignores its light settings after the light program ran"),
            "{t}"
        );
    }

    #[test]
    fn settings_find_the_address_the_lumi_listens_to() {
        let (code, io) = probe(|s| s.light_address = Some(63));
        let t = io.text();
        assert_eq!(code, 0, "{t}");
        assert!(t.contains("worked with address 63"), "{t}");
        // 0x37 and 0 before, then 63; after, 63 straight away.
        assert_eq!(dark_sets(&io), 4, "{t}");
    }

    #[test]
    fn unreported_settings_are_reset_and_said_so() {
        let (code, io) = probe(|s| {
            s.report_light_config = false;
            s.brightness = 70;
        });
        let t = io.text();
        assert_eq!(code, 0, "{t}");
        assert!(t.contains("reported config: not reported"), "{t}");
        assert!(t.contains("config reply topology indices: none"), "{t}");
        assert!(t.contains("choose your colours again in the app"), "{t}");
        let sim = io.sim.as_ref().unwrap();
        assert_eq!((sim.colour_mode, sim.brightness), (0, 100));
    }

    #[test]
    fn settings_after_stage_is_skipped_when_the_lumi_disconnects() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, true);
        io.unplug_on = Some("Light sweep:");
        // endAPIMode cannot reach an unplugged keyboard: that stage fails.
        assert_eq!(run_probe_with(&mut io), 1);
        let t = io.text();
        assert!(
            t.contains("[SKIP] Settings (after the light program)"),
            "{t}"
        );
        assert!(t.contains("settings verdict: unknown"), "{t}");
        assert!(t.contains("choose your colours again in the app"), "{t}");
    }

    #[test]
    fn prompt_timeouts_fail_sweep_and_skip_octave() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, false);
        let code = run_probe_with(&mut io);
        let t = io.text();
        assert_eq!(code, 1, "{t}");
        assert!(t.contains("[FAIL] Light sweep"), "{t}");
        assert!(t.contains("no confirmation: lights not seen?"), "{t}");
        assert!(t.contains("[SKIP] Octave"), "{t}");
        assert_eq!(ends(&io), 2);
    }

    #[test]
    fn octave_runs_assuming_zero_when_unreported() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, true);
        io.sim.as_mut().unwrap().report_octave = false;
        let code = run_probe_with(&mut io);
        let t = io.text();
        assert_eq!(code, 0, "{t}");
        assert!(t.contains("[PASS] Octave"), "{t}");
        assert!(t.contains("octave not reported, assumed 0"), "{t}");
        assert!(t.contains("NotesIncludeShift"), "{t}");
        assert_eq!(io.sim.as_ref().unwrap().octave, 0, "octave restored");
    }

    #[test]
    fn panic_in_a_stage_still_ends_api_mode() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, true);
        io.panic_on = Some("Light sweep:");
        let code = run_probe_with(&mut io);
        let t = io.text();
        assert_eq!(code, 1, "{t}");
        assert!(t.contains("[FAIL] Probe"), "{t}");
        assert_eq!(ends(&io), 2, "{t}");
        assert!(io.flushed);
    }

    #[test]
    fn old_firmware_fails_but_ends_api_mode() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, false);
        io.sim.as_mut().unwrap().version = Some("1.2.0".into());
        assert_eq!(run_probe_with(&mut io), 1);
        let t = io.text();
        assert!(t.contains("[FAIL] Serial / topology / firmware"), "{t}");
        assert!(t.contains("[SKIP] Light sweep"), "{t}");
        assert_eq!(ends(&io), 2, "{t}");
        // Still informative without API mode.
        assert!(
            t.contains("[FAIL] Settings (after the light program)"),
            "{t}"
        );
    }

    #[test]
    fn silent_device_fails_api_mode_and_still_sends_end() {
        let mut io = TestIo::new(&["LUMI Keys BLOCK"], true, false);
        io.sim.as_mut().unwrap().silent = true;
        assert_eq!(run_probe_with(&mut io), 1);
        let t = io.text();
        assert!(t.contains("[FAIL] API mode (begin)"), "{t}");
        assert!(t.contains("endAPIMode sent"), "{t}");
        assert_eq!(ends(&io), 2, "{t}");
    }
}
