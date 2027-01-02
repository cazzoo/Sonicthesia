use std::io::Cursor;
use std::path::Path;

use symphonia::core::probe::Hint;
use symphonium::{ResampleQuality, SymphoniumLoader};

use crate::SAMPLE_RATE;

/// Decode any supported audio file to 16 kHz mono. Not padded.
pub fn load(path: impl AsRef<Path>) -> anyhow::Result<Vec<f32>> {
    let bytes = platform::fs::read(path.as_ref())?;
    let ext = path.as_ref().extension().and_then(|e| e.to_str());
    decode_to_16k_mono(&bytes, ext)
}

/// Decode audio bytes (WAV, MP3, ...) to 16 kHz mono. Channels are averaged.
pub fn decode_to_16k_mono(bytes: &[u8], ext_hint: Option<&str>) -> anyhow::Result<Vec<f32>> {
    let mut loader = SymphoniumLoader::new();
    let mut hint = Hint::new();
    if let Some(ext) = ext_hint {
        hint.with_extension(ext);
    }
    let source = Box::new(Cursor::new(bytes.to_vec()));
    let audio = loader
        .load_f32_from_source(
            source,
            Some(hint),
            Some(SAMPLE_RATE),
            ResampleQuality::High,
            None,
        )
        .map_err(|e| anyhow::anyhow!("could not decode audio: {e}"))?;

    let channels = audio.data.len();
    anyhow::ensure!(channels > 0, "audio has no channels");
    let frames = audio.data[0].len();
    let mut mono = vec![0.0f32; frames];
    for ch in &audio.data {
        for (m, s) in mono.iter_mut().zip(ch) {
            *m += s;
        }
    }
    let inv = 1.0 / channels as f32;
    mono.iter_mut().for_each(|m| *m *= inv);
    Ok(mono)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decode_wav_bytes_to_16k() {
        let src: Vec<f32> = (0..16_000).map(|i| (i as f32 * 0.1).sin() * 0.5).collect();
        let wav = community_proto::wav::encode_16k_mono(&src);
        let out = decode_to_16k_mono(&wav, Some("wav")).unwrap();
        assert!((out.len() as i64 - 16_000).abs() <= 2, "len {}", out.len());
        assert!((out[100] - src[100]).abs() < 1e-3);
        // no hint also works
        assert!(!decode_to_16k_mono(&wav, None).unwrap().is_empty());
        assert!(decode_to_16k_mono(b"garbage", None).is_err());
    }
}
