use std::path::{Path, PathBuf};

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

pub struct MidiFileParser {
    /// The player's recordings folder: files in it are titled from their own metadata.
    pub recordings: Option<PathBuf>,
}

impl MidiFileParser {
    /// For the player now playing. Call it on the thread that starts the work, never on a
    /// worker: the active player can change while a worker runs.
    pub fn for_current_player() -> Self {
        Self {
            recordings: crate::create::store::recordings_dir(),
        }
    }
}

impl MidiParser for MidiFileParser {
    fn parse_metadata(
        &self,
        path: &Path,
    ) -> Result<crate::song_library::models::SongMetadata, ParseError> {
        let midi = midi_file::MidiFile::new(path).map_err(ParseError::MidiError)?;

        let recording = self
            .recordings
            .as_deref()
            .and_then(|dir| crate::create::store::library_title(path, dir));
        let recording = recording
            .map(|title| (title, None))
            .or_else(|| crate::community::download::song_title(path));
        let (name, composer) = match recording {
            Some(named) => named,
            None => match path.file_stem().and_then(|s| s.to_str()) {
                Some(stem) => crate::song_library::models::split_title_composer(stem),
                None => ("Unknown".to_string(), None),
            },
        };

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
            composer,
            cover_path: None,
        })
    }
}
