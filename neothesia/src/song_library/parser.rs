use std::path::Path;

#[derive(Debug, thiserror::Error)]
pub enum ParseError {
    #[error("MIDI file error: {0}")]
    MidiError(String),
    #[error("IO error: {0}")]
    IoError(#[from] std::io::Error),
    #[error("Invalid MIDI file: {0}")]
    InvalidMidi(String),
}

pub trait MidiParser: Send + Sync {
    fn parse_metadata(
        &self,
        path: &Path,
    ) -> Result<crate::song_library::models::SongMetadata, ParseError>;
}

pub struct MidiFileParser;

impl MidiParser for MidiFileParser {
    fn parse_metadata(
        &self,
        path: &Path,
    ) -> Result<crate::song_library::models::SongMetadata, ParseError> {
        let midi = midi_file::MidiFile::new(path).map_err(ParseError::MidiError)?;

        let name = crate::create::store::recordings_dir()
            .and_then(|dir| crate::create::store::library_title(path, &dir))
            .or_else(|| path.file_stem().and_then(|s| s.to_str()).map(str::to_string))
            .unwrap_or_else(|| "Unknown".to_string());

        let duration_secs = midi.measures.last().map(|d| d.as_secs()).unwrap_or(0) as u32;

        let track_count = midi.tracks.len();
        let note_count = midi.tracks.iter().map(|t| t.notes.len()).sum();
        let tempo_changes = midi.tempo_track.len();

        Ok(crate::song_library::models::SongMetadata {
            name,
            duration_secs,
            track_count,
            note_count,
            tempo_changes,
            genre: None,
            labels: Vec::new(),
        })
    }
}
