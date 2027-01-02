//! Song fingerprints: the community song id of a file's bytes, cached in the song-library
//! database so a file is read again only when its size or modified time changed.
//! Only called on the community worker thread.

use rusqlite::{Connection, OptionalExtension, params};
use std::io;
use std::path::Path;

pub const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS song_fingerprints (
    path TEXT PRIMARY KEY,
    size INTEGER NOT NULL,
    mtime INTEGER NOT NULL,
    sha TEXT NOT NULL
);";

fn other(e: rusqlite::Error) -> io::Error {
    io::Error::other(e)
}

fn mtime_of(meta: &platform::fs::Metadata) -> i64 {
    meta.modified()
        .ok()
        .and_then(|t| t.duration_since(platform::time::UNIX_EPOCH).ok())
        .map(|d| d.as_nanos() as i64)
        .unwrap_or(0)
}

pub fn song_fingerprint(db_path: &Path, path: &Path) -> io::Result<String> {
    let c = Connection::open(db_path).map_err(other)?;
    c.execute_batch(SCHEMA).map_err(other)?;
    fingerprint_on(&c, path)
}

/// [`song_fingerprint`] over an open connection to the song library.
pub fn fingerprint_on(c: &Connection, path: &Path) -> io::Result<String> {
    let meta = platform::fs::metadata(path)?;
    let (size, mtime) = (meta.len() as i64, mtime_of(&meta));
    let key = path.to_string_lossy().into_owned();
    let cached: Option<(i64, i64, String)> = c
        .query_row(
            "SELECT size, mtime, sha FROM song_fingerprints WHERE path = ?1",
            params![key],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(other)?;
    if let Some((s, m, sha)) = cached
        && s == size
        && m == mtime
    {
        return Ok(sha);
    }
    let sha = community_proto::ids::song_id(&platform::fs::read(path)?);
    c.execute(
        "INSERT INTO song_fingerprints(path, size, mtime, sha) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(path) DO UPDATE SET size = ?2, mtime = ?3, sha = ?4",
        params![key, size, mtime, sha],
    )
    .map_err(other)?;
    Ok(sha)
}

/// Local file of a song with this fingerprint, from the cache (for titles on profiles).
pub fn path_for(c: &Connection, sha: &str) -> Option<String> {
    c.query_row(
        "SELECT path FROM song_fingerprints WHERE sha = ?1 LIMIT 1",
        params![sha],
        |r| r.get(0),
    )
    .optional()
    .ok()
    .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_cached_and_recomputed_on_change() {
        let dir = tempfile::tempdir().unwrap();
        let db = dir.path().join("lib.db");
        let f = dir.path().join("a.mid");
        std::fs::write(&f, b"first").unwrap();
        let a = song_fingerprint(&db, &f).unwrap();
        assert_eq!(a, community_proto::ids::song_id(b"first"));
        // Cached: the stored hash is returned while size and mtime match, even if it was
        // tampered with in the table.
        let c = Connection::open(&db).unwrap();
        c.execute("UPDATE song_fingerprints SET sha = 'cached'", [])
            .unwrap();
        assert_eq!(song_fingerprint(&db, &f).unwrap(), "cached");
        // A change of size recomputes.
        std::fs::write(&f, b"second!").unwrap();
        let b = song_fingerprint(&db, &f).unwrap();
        assert_eq!(b, community_proto::ids::song_id(b"second!"));
        assert_ne!(a, b);
        assert_eq!(
            path_for(&c, &b).as_deref(),
            Some(f.to_string_lossy().as_ref())
        );
        assert!(song_fingerprint(&db, &dir.path().join("none.mid")).is_err());
    }
}
