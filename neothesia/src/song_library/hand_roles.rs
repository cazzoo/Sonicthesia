//! The hand the player gave each track of a song, saved in the song library (one library per
//! player) under the song's file path, as runs are.

use std::path::Path;
use std::sync::Arc;

use midi_file::{HandMap, MidiFile, TrackRole};
use rusqlite::{OptionalExtension, params};

use super::database::{Result, SqliteSongRepository};
use crate::song::Song;

/// One letter per track of the file, in file order.
pub const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS track_roles (
        song_key TEXT PRIMARY KEY,
        roles TEXT NOT NULL,
        changed_at INTEGER NOT NULL DEFAULT 0
    );
";

fn letter(role: TrackRole) -> char {
    match role {
        TrackRole::Right => 'R',
        TrackRole::Left => 'L',
        TrackRole::Both => 'B',
        TrackRole::Auto => 'A',
    }
}

/// `None` when a letter is unknown.
fn parse(text: &str) -> Option<Vec<TrackRole>> {
    text.chars()
        .map(|c| match c {
            'R' => Some(TrackRole::Right),
            'L' => Some(TrackRole::Left),
            'B' => Some(TrackRole::Both),
            'A' => Some(TrackRole::Auto),
            _ => None,
        })
        .collect()
}

/// The hands of `file`: the saved roles when there is one per track, else detected.
pub fn hand_map(file: &MidiFile, saved: Option<&[TrackRole]>) -> HandMap {
    match saved.filter(|r| r.len() == file.tracks.len()) {
        Some(roles) => HandMap::with_roles(file, roles),
        None => HandMap::detect(file),
    }
}

impl SqliteSongRepository {
    pub fn save_track_roles(&self, song: &Path, roles: &[TrackRole]) -> Result<()> {
        let text: String = roles.iter().map(|r| letter(*r)).collect();
        // When the player chose them (unix milliseconds): the newest choice wins across
        // computers.
        let now = chrono::Utc::now().timestamp_millis();
        self.connection()?.execute(
            "INSERT INTO track_roles (song_key, roles, changed_at) VALUES (?1, ?2, ?3)
             ON CONFLICT(song_key) DO UPDATE SET roles = ?2, changed_at = ?3",
            params![song.to_string_lossy(), text, now],
        )?;
        Ok(())
    }

    pub fn clear_track_roles(&self, song: &Path) -> Result<()> {
        self.connection()?.execute(
            "DELETE FROM track_roles WHERE song_key = ?1",
            params![song.to_string_lossy()],
        )?;
        Ok(())
    }

    /// The saved roles of the song at `song`, `None` when there are none (or on an error,
    /// which is logged: detection then applies).
    pub fn track_roles(&self, song: &Path) -> Option<Vec<TrackRole>> {
        let read = || -> Result<Option<String>> {
            Ok(self
                .connection()?
                .query_row(
                    "SELECT roles FROM track_roles WHERE song_key = ?1",
                    params![song.to_string_lossy()],
                    |r| r.get(0),
                )
                .optional()?)
        };
        match read() {
            Ok(text) => text.and_then(|t| parse(&t)),
            Err(e) => {
                log::warn!("Could not read the hands of {}: {e}", song.display());
                None
            }
        }
    }

    /// Give `song` the hands the player chose for it, else the detected ones. A song without
    /// a file keeps its own.
    pub fn apply_hand_roles(&self, song: &mut Song) {
        let Some(path) = &song.path else {
            return;
        };
        let saved = self.track_roles(path);
        song.hands = Arc::new(hand_map(&song.file, saved.as_deref()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use TrackRole::{Auto, Left, Right};

    /// A right hand, a left hand and violins.
    fn song() -> Song {
        let mut bytes = b"MThd".to_vec();
        bytes.extend([0, 0, 0, 6, 0, 1, 0, 3, 0x01, 0xE0]);
        for (channel, program, pitch) in [(0u8, 0u8, 72u8), (1, 0, 40), (2, 40, 67)] {
            let mut t = vec![0, 0xC0 | channel, program];
            t.extend([0, 0x90 | channel, pitch, 80, 0x60, 0x80 | channel, pitch, 0]);
            t.extend([0, 0xFF, 0x2F, 0]);
            bytes.extend(b"MTrk");
            bytes.extend((t.len() as u32).to_be_bytes());
            bytes.extend(t);
        }
        let mut song = Song::new(MidiFile::from_bytes("Violins", &bytes).unwrap());
        song.path = Some("/music/Violins.mid".into());
        song
    }

    #[test]
    fn saved_roles_come_back_when_the_song_is_loaded_again() {
        let dir = tempfile::tempdir().unwrap();
        let db = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let path = Path::new("/music/Violins.mid");
        assert_eq!(db.track_roles(path), None);
        db.save_track_roles(path, &[Left, Auto, Right]).unwrap();

        // A new connection, a freshly loaded song.
        let db = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let mut loaded = song();
        assert_eq!(loaded.hands.roles(), [Right, Left, Auto]);
        db.apply_hand_roles(&mut loaded);
        assert_eq!(loaded.hands.roles(), [Left, Auto, Right]);

        db.save_track_roles(path, &[Right, Right, Right]).unwrap();
        assert_eq!(db.track_roles(path), Some(vec![Right, Right, Right]));
        db.clear_track_roles(path).unwrap();
        db.apply_hand_roles(&mut loaded);
        assert_eq!(loaded.hands.roles(), [Right, Left, Auto], "reset: detected");
    }

    #[test]
    fn roles_for_another_number_of_tracks_fall_back_to_detection() {
        let dir = tempfile::tempdir().unwrap();
        let db = SqliteSongRepository::new(dir.path().join("lib.db")).unwrap();
        let mut loaded = song();
        db.save_track_roles(loaded.path.as_deref().unwrap(), &[Left, Right])
            .unwrap();
        db.apply_hand_roles(&mut loaded);
        assert_eq!(loaded.hands.roles(), [Right, Left, Auto]);
    }
}
