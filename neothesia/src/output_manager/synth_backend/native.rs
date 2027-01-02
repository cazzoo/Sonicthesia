//! The desktop's sound output: a `cpal` stream whose callback runs the synth.

use std::{
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
    },
};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};

use super::{AudioStream, Stream, SynthEvent};
use crate::sound::loader::{Reply, load_bank_checked};

pub use synth_engine::BankPayload;
#[cfg(all(feature = "oxi-synth", not(feature = "fluid-synth")))]
pub use synth_engine::OxiEngine;

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
const SAMPLES_SIZE: usize = 1410;

// The callback takes the events itself: nothing to hand over after a send.
impl AudioStream for cpal::Stream {}

/// Reads and parses a bank on the loader's thread.
pub fn load_bank(path: &Path, superseded: &dyn Fn() -> bool, reply: Reply) {
    // Checked again: a stale font is then dropped here, not by the thread that polls.
    if let Some(result) = load_bank_checked(path, superseded)
        && !superseded()
    {
        reply.send(result);
    }
}

/// Opens a stream on what is the default output device now.
pub fn open_default(rx: Receiver<SynthEvent>, failed: Arc<AtomicBool>) -> Result<Stream, String> {
    let device = cpal::default_host()
        .default_output_device()
        .ok_or("failed to find a default output device")?;
    let config = device.default_output_config().map_err(|e| e.to_string())?;
    let sample_format = config.sample_format();
    let config: cpal::StreamConfig = config.into();

    let run = match sample_format {
        cpal::SampleFormat::I8 => run::<i8>,
        cpal::SampleFormat::I16 => run::<i16>,
        cpal::SampleFormat::I24 => run::<cpal::I24>,
        cpal::SampleFormat::I32 => run::<i32>,
        cpal::SampleFormat::I64 => run::<i64>,

        cpal::SampleFormat::U8 => run::<u8>,
        cpal::SampleFormat::U16 => run::<u16>,
        cpal::SampleFormat::U24 => run::<cpal::U24>,
        cpal::SampleFormat::U32 => run::<u32>,
        cpal::SampleFormat::U64 => run::<u64>,

        cpal::SampleFormat::F32 => run::<f32>,
        cpal::SampleFormat::F64 => run::<f64>,
        other => return Err(format!("unsupported sample format '{other}'")),
    };
    Ok(Box::new(run(&device, &config, rx, failed)?))
}

fn run<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    rx: Receiver<SynthEvent>,
    failed: Arc<AtomicBool>,
) -> Result<cpal::Stream, String> {
    #[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
    let mut source = FluidSource(fluidsynth_adapter(
        config.sample_rate,
        rx,
        &crate::utils::resources::default_sf2().unwrap_or_default(),
    ));

    #[cfg(all(feature = "oxi-synth", not(feature = "fluid-synth")))]
    let mut source = OxiEngine::new(config.sample_rate as f32, synth_engine::BASE_GAIN, rx);

    let err_fn = move |err: cpal::StreamError| {
        // A dead device can report the same error without end: log it once.
        if devices::mic::ends_stream(&err) && !failed.swap(true, Ordering::Relaxed) {
            log::error!("an error occurred on stream: {err}");
        }
    };

    let channels = config.channels as usize;

    let stream = device
        .build_output_stream(
            config,
            move |output: &mut [T], _: &cpal::OutputCallbackInfo| {
                // Take every pending event once per callback; never block.
                source.drain();
                for frame in output.chunks_mut(channels) {
                    let (l, r) = source.next_frame();
                    write_frame(frame, l, r);
                }
            },
            err_fn,
            None,
        )
        .map_err(|e| e.to_string())?;
    stream.play().map_err(|e| e.to_string())?;

    Ok(stream)
}

/// One stereo frame into the device's channels: a single speaker gets both sides.
fn write_frame<T: cpal::Sample + cpal::FromSample<f32>>(frame: &mut [T], l: f32, r: f32) {
    if let [mono] = frame {
        *mono = T::from_sample((l + r) * 0.5);
        return;
    }
    let stereo = [T::from_sample(l), T::from_sample(r)];
    for (id, sample) in frame.iter_mut().enumerate() {
        *sample = stereo[id % 2];
    }
}

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
trait SynthSource {
    /// Applies every pending event.
    fn drain(&mut self);
    fn next_frame(&mut self) -> (f32, f32);
}

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
struct FluidSource<F: FnMut() -> (f32, f32)>(F);

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
impl<F: FnMut() -> (f32, f32)> SynthSource for FluidSource<F> {
    fn drain(&mut self) {}
    fn next_frame(&mut self) -> (f32, f32) {
        (self.0)()
    }
}

#[cfg(all(feature = "fluid-synth", not(feature = "oxi-synth")))]
fn fluidsynth_adapter<'a>(
    sample_rate: u32,
    rx: Receiver<SynthEvent>,
    path: &std::path::Path,
) -> impl FnMut() -> (f32, f32) + 'a {
    use fluidlite::{IsSettings, Settings};

    let synth = {
        let settings = Settings::new().unwrap();

        let rate = settings.pick::<_, f64>("synth.sample-rate").unwrap();
        rate.set(sample_rate as f64);

        let synth = fluidlite::Synth::new(settings).unwrap();
        synth.sfload(path, true).unwrap();

        synth
    };

    let mut sample_clock = 0;
    let mut buff: [f32; SAMPLES_SIZE] = [0.0f32; SAMPLES_SIZE];

    move || {
        let l = buff[sample_clock];
        let r = buff[sample_clock + 1];

        sample_clock += 2;

        if sample_clock == SAMPLES_SIZE {
            let buff: &mut [f32] = buff.as_mut();
            synth.write(buff).unwrap();
            sample_clock = 0;
        }

        if let Ok(e) = rx.try_recv() {
            match e {
                SynthEvent::SetGain(_g) => {
                    // TODO
                }
                SynthEvent::SetDefaultBank(_)
                | SynthEvent::SwapBank(..)
                | SynthEvent::SelectPreset(..)
                | SynthEvent::PreviewStart(..)
                | SynthEvent::PreviewEnd
                | SynthEvent::SetTone { .. } => {}
                SynthEvent::Midi(e) => match e {
                    oxisynth::MidiEvent::NoteOn { channel, key, vel } => {
                        synth.note_on(channel as u32, key as u32, vel as u32).ok();
                    }
                    oxisynth::MidiEvent::NoteOff { channel, key } => {
                        synth.note_off(channel as u32, key as u32).ok();
                    }
                    oxisynth::MidiEvent::PitchBend { channel, value } => {
                        synth.pitch_bend(channel as u32, value as u32).ok();
                    }
                    oxisynth::MidiEvent::ProgramChange {
                        channel,
                        program_id,
                    } => {
                        synth.program_change(channel as u32, program_id as u32).ok();
                    }
                    oxisynth::MidiEvent::ChannelPressure { channel, value } => {
                        synth.channel_pressure(channel as u32, value as u32).ok();
                    }
                    oxisynth::MidiEvent::PolyphonicKeyPressure {
                        channel,
                        key,
                        value,
                    } => {
                        synth
                            .key_pressure(channel as u32, key as u32, value as u32)
                            .ok();
                    }
                    oxisynth::MidiEvent::SystemReset => {
                        synth.system_reset().ok();
                    }
                    oxisynth::MidiEvent::ControlChange {
                        channel,
                        ctrl,
                        value,
                    } => {
                        synth.cc(channel as u32, ctrl as u32, value as u32).ok();
                    }
                    // TODO: Where are those for fluidsynth?
                    oxisynth::MidiEvent::AllNotesOff { .. } => {}
                    oxisynth::MidiEvent::AllSoundOff { .. } => {}
                },
            }
        }

        (l, r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mono_device_gets_both_sides() {
        let mut mono = [0.0f32];
        write_frame(&mut mono, 0.5, -0.1);
        assert!((mono[0] - 0.2).abs() < 1e-6);
        let mut four = [0.0f32; 4];
        write_frame(&mut four, 0.5, -0.1);
        assert_eq!(four, [0.5, -0.1, 0.5, -0.1]);
    }
}
