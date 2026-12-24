//! Minimal 16 kHz mono 16-bit PCM WAV codec. No I/O.

pub const SAMPLE_RATE: u32 = 16_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WavError {
    NotWav,
    WrongFormat,
    NoData,
}

impl std::fmt::Display for WavError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            WavError::NotWav => "not a WAV file",
            WavError::WrongFormat => "WAV must be 16 kHz mono 16-bit PCM",
            WavError::NoData => "WAV has no audio data",
        })
    }
}

impl std::error::Error for WavError {}

/// Encode samples (clamped to -1..1) as a 16 kHz mono 16-bit PCM WAV.
pub fn encode_16k_mono(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // mono
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let v = (s.clamp(-1.0, 1.0) * 32767.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// Decode a 16 kHz mono PCM16 WAV. The data length is what is really in the
/// file, never what the header claims.
pub fn decode_16k_mono(bytes: &[u8]) -> Result<Vec<f32>, WavError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(WavError::NotWav);
    }
    let mut pos = 12;
    let mut fmt_ok = false;
    while pos + 8 <= bytes.len() {
        let id = &bytes[pos..pos + 4];
        let claimed = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        let start = pos + 8;
        let avail = bytes.len() - start;
        if id == b"fmt " {
            let len = claimed.min(avail);
            if len < 16 {
                return Err(WavError::WrongFormat);
            }
            let f = &bytes[start..start + 16];
            let tag = u16::from_le_bytes([f[0], f[1]]);
            let channels = u16::from_le_bytes([f[2], f[3]]);
            let rate = u32::from_le_bytes([f[4], f[5], f[6], f[7]]);
            let bits = u16::from_le_bytes([f[14], f[15]]);
            if tag != 1 || channels != 1 || rate != SAMPLE_RATE || bits != 16 {
                return Err(WavError::WrongFormat);
            }
            fmt_ok = true;
        } else if id == b"data" {
            if !fmt_ok {
                return Err(WavError::WrongFormat);
            }
            let len = claimed.min(avail) & !1;
            if len == 0 {
                return Err(WavError::NoData);
            }
            return Ok(bytes[start..start + len]
                .chunks_exact(2)
                .map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0)
                .collect());
        }
        // Chunks are word aligned.
        pos = start.saturating_add(claimed).saturating_add(claimed & 1);
    }
    Err(if fmt_ok {
        WavError::NoData
    } else {
        WavError::WrongFormat
    })
}

pub fn duration_secs(samples: &[f32]) -> f32 {
    samples.len() as f32 / SAMPLE_RATE as f32
}

/// Peak level in dBFS; silence gives `f32::NEG_INFINITY`.
pub fn peak_dbfs(samples: &[f32]) -> f32 {
    let peak = samples.iter().fold(0.0f32, |m, s| m.max(s.abs()));
    if peak <= 0.0 {
        f32::NEG_INFINITY
    } else {
        20.0 * peak.log10()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(n: usize) -> Vec<f32> {
        (0..n).map(|i| (i as f32 * 0.05).sin() * 0.5).collect()
    }

    #[test]
    fn wav_round_trip() {
        let s = tone(1600);
        let back = decode_16k_mono(&encode_16k_mono(&s)).unwrap();
        assert_eq!(back.len(), s.len());
        for (a, b) in s.iter().zip(&back) {
            assert!((a - b).abs() < 1e-3);
        }
        assert!((duration_secs(&back) - 0.1).abs() < 1e-6);
    }

    #[test]
    fn wav_rejects_wrong_format() {
        assert_eq!(decode_16k_mono(b"hello"), Err(WavError::NotWav));
        let mut w = encode_16k_mono(&tone(100));
        w[24..28].copy_from_slice(&44_100u32.to_le_bytes()); // rate
        assert_eq!(decode_16k_mono(&w), Err(WavError::WrongFormat));
        let mut w = encode_16k_mono(&tone(100));
        w[22] = 2; // stereo
        assert_eq!(decode_16k_mono(&w), Err(WavError::WrongFormat));
        let mut w = encode_16k_mono(&tone(100));
        w[34] = 8; // bits
        assert_eq!(decode_16k_mono(&w), Err(WavError::WrongFormat));
        let w = encode_16k_mono(&[]);
        assert_eq!(decode_16k_mono(&w), Err(WavError::NoData));
    }

    #[test]
    fn wav_duration_from_data_not_header_claims() {
        let mut w = encode_16k_mono(&tone(16_000));
        // Header claims an hour of audio (and a huge RIFF size).
        w[40..44].copy_from_slice(&(16_000u32 * 2 * 3600).to_le_bytes());
        w[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
        let s = decode_16k_mono(&w).unwrap();
        assert!((duration_secs(&s) - 1.0).abs() < 1e-6);
        // Header claims less than the file holds: only the claim is read.
        let mut w = encode_16k_mono(&tone(16_000));
        w[40..44].copy_from_slice(&200u32.to_le_bytes());
        assert_eq!(decode_16k_mono(&w).unwrap().len(), 100);
    }

    #[test]
    fn peak_dbfs_silence() {
        assert_eq!(peak_dbfs(&[0.0; 100]), f32::NEG_INFINITY);
        assert_eq!(peak_dbfs(&[]), f32::NEG_INFINITY);
        assert!((peak_dbfs(&[0.0, -1.0]) - 0.0).abs() < 1e-6);
        assert!(peak_dbfs(&[0.001]) < -50.0);
    }
}
