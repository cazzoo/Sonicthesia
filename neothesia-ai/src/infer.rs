use ndarray::{Array2, Array3, ArrayView1, ArrayView2, Axis, concatenate, s};
use rten::{NodeId, ValueOrView};
use rten_tensor::{prelude::*, *};

use crate::{
    FRAMES_PER_SECOND, SEGMENT_SAMPLES, SEGMENTS_PER_CHUNK, TranscribedNote, chunk_ranges,
    velocity_scaled,
};

/// Transcribe 16 kHz mono samples. The model runs on chunks of
/// `SEGMENTS_PER_CHUNK` segments; frame outputs are concatenated before note
/// detection so notes crossing a chunk boundary are not split.
/// `on_progress(done, total)` runs after each chunk; return false to stop.
pub fn transcribe_chunked(
    model: &rten::Model,
    samples_16k: &[f32],
    on_progress: &mut dyn FnMut(usize, usize) -> bool,
) -> anyhow::Result<Vec<TranscribedNote>> {
    let duration_secs = samples_16k.len() as f32 / crate::SAMPLE_RATE as f32;

    let mut padded = samples_16k.to_vec();
    let target = padded.len().div_ceil(SEGMENT_SAMPLES).max(1) * SEGMENT_SAMPLES;
    padded.resize(target, 0.0);

    let input = ArrayView2::from_shape([1, padded.len()], &padded)?;
    let frames = enframe(&input, SEGMENT_SAMPLES);
    let n_segments = frames.shape()[0];
    let ranges = chunk_ranges(n_segments, SEGMENTS_PER_CHUNK);

    let mut onset_parts = Vec::new();
    let mut offset_parts = Vec::new();
    let mut frame_parts = Vec::new();
    let mut velocity_parts = Vec::new();

    for (done, range) in ranges.iter().enumerate() {
        let chunk: Vec<f32> = frames
            .slice(s![range.clone(), ..])
            .iter()
            .copied()
            .collect();
        let input = Tensor::from_data(&[range.len(), SEGMENT_SAMPLES], chunk);
        let inputs: Vec<(NodeId, ValueOrView)> = vec![(model.input_ids()[0], input.view().into())];

        let [
            reg_onset,
            reg_offset,
            frame,
            velocity,
            _reg_pedal_onset,
            _reg_pedal_offset,
            _pedal_frame,
        ] = model.run_n::<7>(inputs, model.output_ids().try_into()?, None)?;

        onset_parts.push(to_array3(reg_onset)?);
        offset_parts.push(to_array3(reg_offset)?);
        frame_parts.push(to_array3(frame)?);
        velocity_parts.push(to_array3(velocity)?);

        if !on_progress(done + 1, ranges.len()) {
            anyhow::bail!("transcription stopped");
        }
    }

    let reg_onset = deframe(&join(&onset_parts));
    let reg_offset = deframe(&join(&offset_parts));
    let frame = deframe(&join(&frame_parts));
    let velocity = deframe(&join(&velocity_parts));

    let (onset, onset_shift) = get_binarized_output_from_regression(&reg_onset.view(), 0.3, 2);
    let (offset, offset_shift) = get_binarized_output_from_regression(&reg_offset.view(), 0.2, 4);

    let mut notes = note_detection_with_onset_offset_regress(
        frame.view(),
        onset.view(),
        onset_shift.view(),
        offset.view(),
        offset_shift.view(),
        velocity.view(),
        0.1,
    );
    // Drop notes that start in the silent padding.
    notes.retain(|n| n.start_secs < duration_secs);
    Ok(notes)
}

fn to_array3(value: rten::Value) -> anyhow::Result<Array3<f32>> {
    let t = value
        .into_tensor::<f32>()
        .ok_or_else(|| anyhow::anyhow!("model output is not f32"))?;
    let shape: [usize; 3] = t
        .shape()
        .try_into()
        .map_err(|_| anyhow::anyhow!("model output is not 3-dimensional"))?;
    Ok(Array3::from_shape_vec(shape, t.to_vec())?)
}

fn join(parts: &[Array3<f32>]) -> Array3<f32> {
    concatenate(Axis(0), &parts.iter().map(|a| a.view()).collect::<Vec<_>>()).unwrap()
}

fn enframe(x: &ArrayView2<f32>, segment_samples: usize) -> Array2<f32> {
    // Ensure that the number of audio samples is divisible by segment_samples
    assert!(x.shape()[1].is_multiple_of(segment_samples));

    let mut batch: Vec<Array2<f32>> = Vec::new();
    let mut pointer = 0;

    let total_samples = x.shape()[1];

    // Enframe the sequence into smaller segments
    while pointer + segment_samples <= total_samples {
        let segment = x
            .slice(s![.., pointer..(pointer + segment_samples)])
            .to_owned();
        batch.push(segment);
        pointer += segment_samples / 2;
    }

    // Concatenate the segments along the first axis (the segment axis)
    concatenate(Axis(0), &batch.iter().map(|a| a.view()).collect::<Vec<_>>()).unwrap()
}

// TODO: Rewrite this madness
fn deframe(x: &Array3<f32>) -> Array2<f32> {
    // Get the shape of the input (N, segment_frames, classes_num)
    let (n_segments, segment_frames, _classes_num) = x.dim();

    // If there is only one segment, return it as is (removing the outer dimension)
    if n_segments == 1 {
        return x.index_axis(Axis(0), 0).to_owned(); // Equivalent to `x[0]` in Python
    }

    // Remove the last frame from each segment
    let x = x.slice(s![.., 0..segment_frames - 1, ..]).to_owned();

    // Ensure that segment_frames is divisible by 4
    let segment_samples = segment_frames - 1;
    assert!(segment_samples % 4 == 0);

    // Collect segments into a vector to concatenate them later
    let mut y: Vec<Array2<f32>> = Vec::new();

    // Append the first 75% of the first segment
    y.push(x.slice(s![0, 0..(segment_samples * 3 / 4), ..]).to_owned());

    // Append the middle part (25% to 75%) of the middle segments
    for i in 1..(n_segments - 1) {
        y.push(
            x.slice(s![i, (segment_samples / 4)..(segment_samples * 3 / 4), ..])
                .to_owned(),
        );
    }

    // Append the last 75% of the last segment
    y.push(
        x.slice(s![n_segments - 1, (segment_samples / 4).., ..])
            .to_owned(),
    );

    // Concatenate all parts along the first axis (frames axis)
    concatenate(Axis(0), &y.iter().map(|a| a.view()).collect::<Vec<_>>()).unwrap()
}

fn get_binarized_output_from_regression(
    reg_output: &ArrayView2<f32>,
    threshold: f32,
    neighbour: usize,
) -> (Array2<bool>, Array2<f32>) {
    let (frames_num, classes_num) = reg_output.dim();

    let mut binary_output = Array2::<bool>::default((frames_num, classes_num));
    let mut shift_output = Array2::<f32>::zeros((frames_num, classes_num));

    for k in 0..classes_num {
        let x: ArrayView1<f32> = reg_output.slice(ndarray::s![.., k]);

        for n in neighbour..(frames_num - neighbour) {
            if x[n] > threshold && is_monotonic_neighbour(&x, n, neighbour) {
                binary_output[[n, k]] = true;

                // See Section III-D in [1] for deduction.
                // [1] Q. Kong, et al., High-resolution Piano Transcription
                // with Pedals by Regressing Onsets and Offsets Times, 2020.
                let shift = if x[n - 1] > x[n + 1] {
                    (x[n + 1] - x[n - 1]) / (x[n] - x[n + 1]) / 2.0
                } else {
                    (x[n + 1] - x[n - 1]) / (x[n] - x[n - 1]) / 2.0
                };
                shift_output[[n, k]] = shift;
            }
        }
    }

    (binary_output, shift_output)
}

fn is_monotonic_neighbour(x: &ArrayView1<f32>, n: usize, neighbour: usize) -> bool {
    // Ensure the value of 'n' is within a valid range
    if n < neighbour || n + neighbour >= x.len() {
        todo!();
    }

    for i in 0..neighbour {
        if x[n - i] < x[n - i - 1] {
            return false;
        }
        if x[n + i] < x[n + i + 1] {
            return false;
        }
    }

    true
}

fn note_detection_with_onset_offset_regress(
    frame: ArrayView2<f32>,
    onset: ArrayView2<bool>,
    onset_shift: ArrayView2<f32>,
    offset: ArrayView2<bool>,
    offset_shift: ArrayView2<f32>,
    velocity: ArrayView2<f32>,
    frame_threshold: f32,
) -> Vec<TranscribedNote> {
    let classes_num = frame.dim().1;

    let mut notes = Vec::new();
    for piano_note in 0..classes_num {
        let res = note_detection_with_onset_offset_regress_inner(
            frame.slice(ndarray::s![.., piano_note]),
            onset.slice(ndarray::s![.., piano_note]),
            onset_shift.slice(ndarray::s![.., piano_note]),
            offset.slice(ndarray::s![.., piano_note]),
            offset_shift.slice(ndarray::s![.., piano_note]),
            frame_threshold,
        );

        for (bgn, fin, bgn_shift, fin_shift) in res {
            let onset_time = (bgn as f32 + bgn_shift) / FRAMES_PER_SECOND;
            let offset_time = (fin as f32 + fin_shift) / FRAMES_PER_SECOND;

            // 21 is the first note in 88 keys layout
            let pitch = (piano_note + 21) as u8;
            let vel = velocity
                .get([bgn.min(velocity.dim().0 - 1), piano_note])
                .copied()
                .unwrap_or(0.0);

            notes.push(TranscribedNote {
                pitch,
                start_secs: onset_time.max(0.0),
                end_secs: offset_time.max(onset_time.max(0.0)),
                velocity: velocity_scaled(vel),
            });
        }
    }

    notes.sort_by(|a, b| {
        a.start_secs
            .total_cmp(&b.start_secs)
            .then(a.pitch.cmp(&b.pitch))
    });
    notes
}

fn note_detection_with_onset_offset_regress_inner(
    frame: ArrayView1<f32>,
    onset: ArrayView1<bool>,
    onset_shift: ArrayView1<f32>,
    offset: ArrayView1<bool>,
    offset_shift: ArrayView1<f32>,
    frame_threshold: f32,
) -> Vec<(usize, usize, f32, f32)> {
    let iter = frame
        .into_iter()
        .zip(onset)
        .zip(onset_shift)
        .zip(offset)
        .zip(offset_shift)
        .enumerate()
        // God forgive my sins
        .map(|(id, ((((a, b), c), d), e))| (id, a, b, c, d, e));

    let mut output_tuples = Vec::new();
    let mut bgn: Option<(usize, f32)> = None;
    let mut frame_disappear: Option<(usize, f32)> = None;
    let mut offset_occur: Option<(usize, f32)> = None;

    let len = onset.shape()[0];

    for (i, frame, onset, onset_shift, offset, offset_shift) in iter {
        if *onset {
            // Onset detected
            if let Some((bgn, bgn_offset)) = bgn {
                // Consecutive onsets. E.g., pedal is not released, but two
                // consecutive notes being played.
                let fin = i.saturating_sub(1);
                output_tuples.push((bgn, fin, bgn_offset, 0.0));

                frame_disappear = None;
                offset_occur = None;
            }

            bgn = Some((i, *onset_shift));
        }

        if let Some((bgn_time, bgn_shift)) = bgn
            && i > bgn_time
        {
            // If onset found, then search offset

            if *frame <= frame_threshold && frame_disappear.is_none() {
                // Frame disappear detected
                frame_disappear = Some((i, *offset_shift));
            }

            if *offset && offset_occur.is_none() {
                // Offset detected
                offset_occur = Some((i, *offset_shift));
            }

            if let Some((frame_disappear_time, frame_disappear_shift)) = frame_disappear {
                let (fin, fin_shift) = match offset_occur {
                    Some((offset_occur, shift))
                        if offset_occur - bgn_time > frame_disappear_time - offset_occur =>
                    {
                        // bgn --------- offset_occur --- frame_disappear
                        (offset_occur, shift)
                    }
                    _ => {
                        // bgn --- offset_occur --------- frame_disappear
                        (frame_disappear_time, frame_disappear_shift)
                    }
                };
                output_tuples.push((bgn_time, fin, bgn_shift, fin_shift));

                bgn = None;
                frame_disappear = None;
                offset_occur = None;
            }

            if let Some((bgn_time, bgn_shift)) = bgn
                && (i - bgn_time >= 600 || i == len - 1)
            {
                // Offset not detected
                let fin = i;
                output_tuples.push((bgn_time, fin, bgn_shift, *offset_shift));

                bgn = None;
                frame_disappear = None;
                offset_occur = None;
            }
        }
    }

    output_tuples.sort_by_key(|v| v.0);

    output_tuples
}
