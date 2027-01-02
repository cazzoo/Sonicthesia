//! Sounding a keyboard's keys as they arrive.
//!
//! The app reads its devices once a frame. The desktop stays that way. In a browser a
//! frame is up to 16 ms of delay that can be heard, so there a key sounds from the
//! input's own callback: same routing and Touch as the frame loop, which still scores it
//! and does not sound it again.

use std::{cell::RefCell, collections::HashMap};

use devices::{DeviceEvent, DeviceId, DeviceSettings, parse_channel_message};
use neothesia_core::config::TouchV1;

use crate::output_manager::OutputConnection;

struct Live {
    output: OutputConnection,
    settings: HashMap<DeviceId, DeviceSettings>,
    touch: TouchV1,
}

thread_local! {
    static LIVE: RefCell<Option<Live>> = const { RefCell::new(None) };
}

/// What a key would sound through now. Only for the synth: other outputs stay with the
/// frame loop (a MIDI connection's copies silence it when they are dropped).
pub fn set(
    output: &OutputConnection,
    settings: &HashMap<DeviceId, DeviceSettings>,
    touch: TouchV1,
) {
    let live = match output {
        #[cfg(feature = "synth")]
        OutputConnection::Synth(_) => Some(Live {
            output: output.clone(),
            settings: settings.clone(),
            touch,
        }),
        _ => None,
    };
    LIVE.set(live);
}

pub fn clear() {
    LIVE.set(None);
}

/// A [`devices::LiveTap`]: `true` when the message needs no sound from the frame loop.
pub fn tap(device: &DeviceId, bytes: &[u8]) -> bool {
    let Some((channel, message)) = parse_channel_message(bytes) else {
        return false;
    };
    LIVE.with_borrow(|live| {
        let Some(live) = live else { return false };
        let event = DeviceEvent::Midi {
            device: device.clone(),
            channel,
            message,
            at: platform::time::Instant::now(),
        };
        let routed = crate::device_routing::route(&event, &live.settings, &HashMap::new(), 0.0);
        if let Some((channel, message)) = routed.to_synth {
            let message = crate::device_routing::touch_adjusted(live.touch, message);
            live.output.midi_event(channel.into(), message);
        }
        true
    })
}

#[cfg(all(test, feature = "oxi-synth"))]
mod tests {
    use super::*;
    use crate::output_manager::{SynthBackend, synth_backend::SynthEvent};
    use std::{rc::Rc, sync::mpsc::Receiver};

    fn synth() -> (OutputConnection, Rc<RefCell<Option<Receiver<SynthEvent>>>>) {
        let far: Rc<RefCell<Option<Receiver<SynthEvent>>>> = Default::default();
        let keep = far.clone();
        let backend = SynthBackend::with_opener(Rc::new(move |rx, _| {
            *keep.borrow_mut() = Some(rx);
            Ok(Box::new(()))
        }));
        let conn = backend.new_output_connection().unwrap();
        (OutputConnection::Synth(conn), far)
    }

    fn velocities(rx: &Receiver<SynthEvent>) -> Vec<u8> {
        rx.try_iter()
            .filter_map(|e| match e {
                SynthEvent::Midi(oxisynth::MidiEvent::NoteOn { vel, .. }) => Some(vel),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_key_sounds_on_arrival_by_the_frame_loops_rules() {
        let (conn, far) = synth();
        let piano = DeviceId("P".into());
        let mut settings = HashMap::new();
        assert!(!tap(&piano, &[0x90, 60, 40]), "nothing to play through yet");
        set(&conn, &settings, TouchV1::Fixed);
        assert!(tap(&piano, &[0x90, 60, 40]));
        assert!(
            tap(&piano, &[0xC0, 40]),
            "a program change is never sounded"
        );
        assert!(!tap(&piano, &[0xF0, 0x7E, 0xF7]));
        let rx = far.borrow();
        let rx = rx.as_ref().unwrap();
        assert_eq!(velocities(rx), [90], "with the Touch setting");
        assert_eq!(rx.try_iter().count(), 0);

        settings.insert(
            piano.clone(),
            DeviceSettings {
                enabled: true,
                game_sound: false,
            },
        );
        set(&conn, &settings, TouchV1::Normal);
        assert!(tap(&piano, &[0x90, 60, 40]), "muted is decided here too");
        assert_eq!(velocities(rx), [] as [u8; 0]);

        set(&OutputConnection::DummyOutput, &settings, TouchV1::Normal);
        assert!(!tap(&piano, &[0x90, 60, 40]));
        clear();
    }
}
