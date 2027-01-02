use midi_file::midly;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DeviceId(pub String);

impl std::fmt::Display for DeviceId {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        self.0.fmt(f)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Midi,
    Lumi,
    /// Notes heard through the system microphone.
    Microphone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Capabilities {
    pub lights: bool,
    pub pressure: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceInfo {
    pub id: DeviceId,
    pub name: String,
    pub kind: DeviceKind,
    pub capabilities: Capabilities,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeviceSettings {
    pub enabled: bool,
    pub game_sound: bool,
}

#[derive(Debug, Clone)]
pub enum DeviceEvent {
    Connected(DeviceInfo),
    Disconnected(DeviceId),
    Midi {
        device: DeviceId,
        channel: u8,
        message: midly::MidiMessage,
        /// When the event arrived, stamped on the input thread.
        at: platform::time::Instant,
    },
    /// Full message including F0 .. F7.
    SysEx {
        device: DeviceId,
        bytes: Vec<u8>,
    },
}

/// Strips a trailing ALSA `client:port` suffix (`\s+\d+:\d+$`) from a port name, so ids stay
/// stable when the client number changes between plugs.
pub fn normalize_port_name(name: &str) -> &str {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some((head, port)) = name.rsplit_once(':') else {
        return name;
    };
    if !digits(port) {
        return name;
    }
    let without_client = head.trim_end_matches(|c: char| c.is_ascii_digit());
    let client = &head[without_client.len()..];
    if !digits(client) || !without_client.ends_with(char::is_whitespace) {
        return name;
    }
    without_client.trim_end()
}

pub fn classify(name: &str) -> (DeviceKind, Capabilities) {
    if normalize_port_name(name).to_lowercase().contains("lumi") {
        (
            DeviceKind::Lumi,
            Capabilities {
                lights: true,
                pressure: true,
            },
        )
    } else {
        (
            DeviceKind::Midi,
            Capabilities {
                lights: false,
                pressure: false,
            },
        )
    }
}

pub fn default_settings(name: &str, legacy_input: Option<&str>) -> DeviceSettings {
    let name = normalize_port_name(name);
    let enabled = legacy_input.map(normalize_port_name) == Some(name) || !name.contains("Through");
    DeviceSettings {
        enabled,
        game_sound: true,
    }
}

/// Equality ignores the arrival time `at`, which differs for every event.
impl PartialEq for DeviceEvent {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Connected(a), Self::Connected(b)) => a == b,
            (Self::Disconnected(a), Self::Disconnected(b)) => a == b,
            (
                Self::Midi {
                    device: d1,
                    channel: c1,
                    message: m1,
                    ..
                },
                Self::Midi {
                    device: d2,
                    channel: c2,
                    message: m2,
                    ..
                },
            ) => d1 == d2 && c1 == c2 && m1 == m2,
            (
                Self::SysEx {
                    device: d1,
                    bytes: b1,
                },
                Self::SysEx {
                    device: d2,
                    bytes: b2,
                },
            ) => d1 == d2 && b1 == b2,
            _ => false,
        }
    }
}
