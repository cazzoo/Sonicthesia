//! Piano transcription: model-free audio decoding (always built) and chunked
//! model inference (behind the `inference` feature).

pub mod audio;
#[cfg(feature = "inference")]
mod infer;

pub use community_proto::credits::TranscribedNote;
#[cfg(feature = "inference")]
pub use infer::transcribe_chunked;

pub const FRAMES_PER_SECOND: f32 = 100.0;
pub const SAMPLE_RATE: u32 = 16000;
pub const SEGMENT_SAMPLES: usize = SAMPLE_RATE as usize * 10;
/// Segments run through the model at once.
pub const SEGMENTS_PER_CHUNK: usize = 6;

/// Split `n_segments` into consecutive ranges of at most `per_chunk`.
pub fn chunk_ranges(n_segments: usize, per_chunk: usize) -> Vec<std::ops::Range<usize>> {
    let per_chunk = per_chunk.max(1);
    (0..n_segments)
        .step_by(per_chunk)
        .map(|s| s..(s + per_chunk).min(n_segments))
        .collect()
}

/// Scale a model velocity output (0..1) to a MIDI velocity in 1..=127.
pub fn velocity_scaled(v: f32) -> u8 {
    if !v.is_finite() {
        return 1;
    }
    ((v * 128.0).round() as i32).clamp(1, 127) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunk_ranges_cover_all_segments() {
        assert!(chunk_ranges(0, 6).is_empty());
        assert_eq!(chunk_ranges(5, 6), vec![0..5]);
        assert_eq!(chunk_ranges(12, 6), vec![0..6, 6..12]);
        assert_eq!(chunk_ranges(13, 6), vec![0..6, 6..12, 12..13]);
        for n in 0..50 {
            let r = chunk_ranges(n, 6);
            assert_eq!(r.iter().map(|c| c.len()).sum::<usize>(), n);
            assert!(r.windows(2).all(|w| w[0].end == w[1].start));
        }
    }

    #[test]
    fn velocity_scaled() {
        assert_eq!(super::velocity_scaled(0.0), 1);
        assert_eq!(super::velocity_scaled(-3.0), 1);
        assert_eq!(super::velocity_scaled(0.5), 64);
        assert_eq!(super::velocity_scaled(1.0), 127);
        assert_eq!(super::velocity_scaled(9.0), 127);
        assert_eq!(super::velocity_scaled(f32::NAN), 1);
    }
}
