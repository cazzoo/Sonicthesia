//! Local song keys are paths; the wire uses the song's fingerprint. Built before any
//! transaction: fingerprinting reads files and writes the cache.

use crate::coach::recorder::{DRILL_PREFIX, LESSON_PREFIX, is_song_key};
use crate::community::fingerprint::fingerprint_on;
use rusqlite::{Connection, OptionalExtension, params};
use std::collections::{BTreeMap, HashMap};
use std::path::Path;

#[derive(Debug, Default)]
pub struct SongIndex {
    sha_of: HashMap<String, String>,
    /// Library rows `(song id, path)` of each fingerprint, oldest first.
    library: BTreeMap<String, Vec<(i64, String)>>,
    /// Every existing path of each fingerprint, library paths first.
    paths: BTreeMap<String, Vec<String>>,
}

impl SongIndex {
    pub fn build(conn: &Connection) -> rusqlite::Result<Self> {
        let mut index = Self::default();
        let songs: Vec<(i64, String)> = conn
            .prepare("SELECT id, file_path FROM songs ORDER BY id")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        for (id, path) in songs {
            if let Some(sha) = index.add(conn, &path) {
                index.library.entry(sha).or_default().push((id, path));
            }
        }
        let others: Vec<String> = conn
            .prepare(
                "SELECT song_key FROM runs UNION SELECT song_key FROM track_roles
                 UNION SELECT song_key FROM song_first_play ORDER BY 1",
            )?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for path in others {
            if is_song_key(&path) {
                index.add(conn, &path);
            }
        }
        Ok(index)
    }

    /// Fingerprint `path` if the file is there.
    fn add(&mut self, conn: &Connection, path: &str) -> Option<String> {
        if let Some(sha) = self.sha_of.get(path) {
            return Some(sha.clone());
        }
        let file = Path::new(path);
        if !platform::fs::is_file(file) {
            return None;
        }
        let sha = fingerprint_on(conn, file)
            .map_err(|e| log::warn!("sync: cannot read a song: {e}"))
            .ok()?;
        self.sha_of.insert(path.to_string(), sha.clone());
        self.paths.entry(sha.clone()).or_default().push(path.into());
        Some(sha)
    }

    /// One existing path of each song.
    pub fn all_paths(&self) -> std::collections::HashMap<String, std::path::PathBuf> {
        self.paths
            .iter()
            .filter_map(|(sha, p)| Some((sha.clone(), p.first()?.into())))
            .collect()
    }

    pub fn sha(&self, path: &str) -> Option<&str> {
        self.sha_of.get(path).map(String::as_str)
    }

    /// The library rows of a song; empty when the song is not on this computer.
    pub fn library(&self, sha: &str) -> &[(i64, String)] {
        self.library.get(sha).map_or(&[], Vec::as_slice)
    }

    /// Every existing path of a song.
    pub fn paths(&self, sha: &str) -> &[String] {
        self.paths.get(sha).map_or(&[], Vec::as_slice)
    }

    /// The key of an XP event as sent: a path (which could name the user) becomes
    /// `sha:<hex>`, or `gone` when the file was never fingerprinted.
    pub fn wire_key(&self, conn: &Connection, kind: &str, key: &str) -> String {
        if !matches!(kind, "play" | "run" | "section") || key.starts_with(LESSON_PREFIX) {
            return key.to_string();
        }
        let (drill, rest) = match key.strip_prefix(DRILL_PREFIX) {
            Some(rest) => (DRILL_PREFIX, rest),
            None => ("", key),
        };
        let (path, section) = match rest.rfind('#') {
            Some(i) if kind == "section" => rest.split_at(i),
            _ => (rest, ""),
        };
        if path.starts_with("sha:") || path == "gone" {
            return key.to_string();
        }
        let cached = || -> Option<String> {
            conn.query_row(
                "SELECT sha FROM song_fingerprints WHERE path = ?1",
                params![path],
                |r| r.get(0),
            )
            .optional()
            .ok()
            .flatten()
        };
        match self.sha(path).map(String::from).or_else(cached) {
            Some(sha) => format!("{drill}sha:{sha}{section}"),
            None => format!("{drill}gone{section}"),
        }
    }

    /// The reverse of [`Self::wire_key`]: the local path where the song is here.
    pub fn local_key(&self, key: &str) -> String {
        let (drill, rest) = match key.strip_prefix(DRILL_PREFIX) {
            Some(rest) => (DRILL_PREFIX, rest),
            None => ("", key),
        };
        let Some(rest) = rest.strip_prefix("sha:") else {
            return key.to_string();
        };
        let (sha, section) = rest.split_at(rest.find('#').unwrap_or(rest.len()));
        match self.paths(sha).first() {
            Some(path) => format!("{drill}{path}{section}"),
            None => key.to_string(),
        }
    }
}
