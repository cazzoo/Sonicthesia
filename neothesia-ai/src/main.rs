use neothesia_ai::{TranscribedNote, audio, transcribe_chunked};

mod args;

fn main() -> anyhow::Result<()> {
    let args = args::Args::get_from_env()?;

    let input = audio::load(&args.input)?;
    let model = rten::Model::load_file(&args.model)?;

    let notes = transcribe_chunked(&model, &input, &mut |done, total| {
        eprintln!("chunk {done}/{total}");
        true
    })?;

    for n in &notes {
        println!("{}: {} - {}", n.pitch, n.start_secs, n.end_secs);
    }

    create_midi_file(&notes).save(args.output)?;

    Ok(())
}

fn create_midi_file(notes: &[TranscribedNote]) -> midly::Smf<'static> {
    let ticks_per_beat = 384;
    let beats_per_second = 2;
    let ticks_per_second = ticks_per_beat * beats_per_second;
    let microseconds_per_beat = (1_000_000.0 / beats_per_second as f64) as u32;

    let mut track1 = vec![];

    let mut message_roll = vec![];

    for n in notes {
        message_roll.push((n.start_secs, n.pitch as usize, n.velocity));
        message_roll.push((n.end_secs, n.pitch as usize, 0));
    }

    message_roll.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());

    let mut previous_ticks = 0;

    let start_time = 0.0;
    for message in message_roll {
        let this_ticks = ((message.0 - start_time) * ticks_per_second as f32) as i32;

        if this_ticks >= 0 {
            let diff_ticks = this_ticks - previous_ticks;
            previous_ticks = this_ticks;

            track1.push(midly::TrackEvent {
                delta: (diff_ticks as u32).into(),
                kind: midly::TrackEventKind::Midi {
                    channel: 0.into(),
                    message: midly::MidiMessage::NoteOn {
                        key: (message.1 as u8).into(),
                        vel: message.2.into(),
                    },
                },
            });
        }
    }

    track1.push(midly::TrackEvent {
        delta: 1.into(),
        kind: midly::TrackEventKind::Meta(midly::MetaMessage::EndOfTrack),
    });

    midly::Smf {
        header: midly::Header {
            format: midly::Format::Parallel,
            timing: midly::Timing::Metrical(ticks_per_beat.into()),
        },
        tracks: vec![
            vec![
                midly::TrackEvent {
                    delta: 0.into(),
                    kind: midly::TrackEventKind::Meta(midly::MetaMessage::Tempo(
                        microseconds_per_beat.into(),
                    )),
                },
                midly::TrackEvent {
                    delta: 0.into(),
                    kind: midly::TrackEventKind::Meta(midly::MetaMessage::TimeSignature(
                        4, 2, 24, 8,
                    )),
                },
                midly::TrackEvent {
                    delta: 1.into(),
                    kind: midly::TrackEventKind::Meta(midly::MetaMessage::EndOfTrack),
                },
            ],
            track1,
        ],
    }
}
