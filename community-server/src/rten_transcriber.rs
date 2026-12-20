//! The real transcription model: an rten file, checked against its sha256 before it is loaded.

use crate::transcribe::Transcriber;
use community_proto::credits::TranscribedNote;
use sha2::{Digest, Sha256};
use std::path::Path;

pub struct RtenTranscriber {
    model: rten::Model,
}

impl RtenTranscriber {
    /// Read the file, refuse it unless its sha256 equals `expected_sha256`, then load it.
    pub fn load(path: &Path, expected_sha256: &str) -> Result<Self, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("cannot read the model file: {e}"))?;
        let got = data_encoding::HEXLOWER.encode(&Sha256::digest(&bytes));
        if !got.eq_ignore_ascii_case(expected_sha256.trim()) {
            return Err("the model file does not match model_sha256".to_string());
        }
        let model = rten::Model::load(bytes).map_err(|e| format!("cannot load the model: {e}"))?;
        Ok(Self { model })
    }
}

impl Transcriber for RtenTranscriber {
    fn transcribe(
        &self,
        samples: &[f32],
        progress: &mut dyn FnMut(usize, usize) -> bool,
    ) -> Result<Vec<TranscribedNote>, String> {
        neothesia_ai::transcribe_chunked(&self.model, samples, progress).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sha_mismatch_refuses_load() {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("m.rten");
        std::fs::write(&p, b"not a model").unwrap();
        let err = RtenTranscriber::load(&p, &"0".repeat(64)).err().unwrap();
        assert!(err.contains("model_sha256"), "{err}");
    }
}
