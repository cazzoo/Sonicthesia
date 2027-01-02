//! The synced personal space, engine side: no network, no UI. The server is reached through
//! [`SyncTransport`].
//!
//! The `sync_shadow` table mirrors the server. A sync pulls into it, [`apply`] merges it into
//! the local tables, [`outgoing`] lists what the server is missing, and [`accept`] records
//! what it took. [`sync`] runs the whole loop. Never call it during play, and reload the
//! progress engine before its next event when [`Applied::changed`] is not 0.

mod apply;
mod export;
mod index;
mod outgoing;
mod prefs;
mod records;
mod shadow;
#[cfg(test)]
mod tests;

pub use apply::{Applied, apply};
pub use outgoing::outgoing;
pub use prefs::Prefs;
#[cfg(test)]
pub use shadow::store_changes;
pub use shadow::{migrate, reset};

use community_proto::sync::{PushRecord, Record, SyncRequest, SyncResponse};
use rusqlite::Connection;
use std::path::Path;
use std::time::Duration;

/// `POST /v1/sync`.
pub trait SyncTransport {
    type Error;
    async fn exchange(&mut self, req: &SyncRequest) -> Result<SyncResponse, Self::Error>;
}

#[derive(Debug, thiserror::Error)]
pub enum SyncError<E> {
    #[error("sync: {0}")]
    Transport(E),
    #[error("sync database: {0}")]
    Database(#[from] rusqlite::Error),
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct SyncReport {
    pub applied: Applied,
    /// Records the server took.
    pub pushed: usize,
    /// Records received (changes and conflicts).
    pub pulled: usize,
    /// Preferences the app must apply: set when they differ from the ones given.
    pub prefs: Option<Prefs>,
}

/// Times the loop pushes again after conflicts before leaving the rest for the next sync.
const MAX_ROUNDS: usize = 5;
/// Server limits of one push; the byte limit leaves room for the envelope.
const PUSH_RECORDS: usize = 500;
const PUSH_BYTES: usize = 2 * 1024 * 1024 - 64 * 1024;

/// A connection to the song library for syncing. The game writes to the same database, so it
/// waits for its turn.
pub fn open(db_path: &Path) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.busy_timeout(Duration::from_secs(5))?;
    conn.pragma_update(None, "foreign_keys", "ON")?;
    Ok(conn)
}

/// The fingerprints of every song file of this computer that the library or its history
/// knows, with one path each.
pub fn local_songs(
    conn: &Connection,
) -> rusqlite::Result<std::collections::HashMap<String, std::path::PathBuf>> {
    Ok(index::SongIndex::build(conn)?.all_paths())
}

/// Every record of this computer as it would be in the space (without preferences), for
/// "Export my data".
pub fn local_records(conn: &Connection) -> rusqlite::Result<Vec<Record>> {
    shadow::fill_uids(conn)?;
    let index = index::SongIndex::build(conn)?;
    let all = export::export(conn, &index)?;
    let kept = export::newest_runs(all.iter().filter_map(|((_, id), body)| match body {
        records::Body::Run(r) => Some((r.sha.as_str(), r.started_at, id.as_str())),
        _ => None,
    }));
    Ok(all
        .iter()
        .filter(|((collection, id), _)| collection != "run" || kept.contains(id))
        .map(|((collection, id), body)| Record {
            collection: collection.clone(),
            id: id.clone(),
            rev: 0,
            body: body.to_json(),
            deleted: false,
        })
        .collect())
}

/// What the server has, as last heard.
pub fn server_records(conn: &Connection) -> rusqlite::Result<Vec<Record>> {
    Ok(shadow::all(conn)?.into_values().collect())
}

fn batches(pushes: Vec<PushRecord>) -> Vec<Vec<PushRecord>> {
    let mut out: Vec<Vec<PushRecord>> = Vec::new();
    let mut bytes = 0;
    for p in pushes {
        let size = serde_json::to_string(&p).map_or(0, |s| s.len() + 1);
        match out.last_mut() {
            Some(batch) if batch.len() < PUSH_RECORDS && bytes + size <= PUSH_BYTES => {
                batch.push(p);
                bytes += size;
            }
            _ => {
                out.push(vec![p]);
                bytes = size;
            }
        }
    }
    out
}

/// One request and everything its answer says, stored at once. Returns whether more changes
/// wait on the server.
///
/// The game goes on writing to the database while the request is on its way (in a browser on
/// the same thread), so nothing is held across it: no transaction and no statement. What is
/// recorded as the server's is what was sent, so a change made meanwhile still differs from
/// it and is pushed later.
async fn exchange<T: SyncTransport>(
    conn: &Connection,
    transport: &mut T,
    push: Vec<PushRecord>,
    report: &mut SyncReport,
) -> Result<bool, SyncError<T::Error>> {
    let req = SyncRequest {
        since: shadow::since(conn)?,
        epoch: shadow::meta(conn, "epoch")?,
        push,
    };
    let resp = transport
        .exchange(&req)
        .await
        .map_err(SyncError::Transport)?;
    let tx = shadow::write_tx(conn)?;
    shadow::accept_in(&tx, &resp.accepted, &req.push)?;
    shadow::store(&tx, &resp.conflicts)?;
    shadow::store(&tx, &resp.changes)?;
    shadow::set_meta(&tx, "since", &resp.rev.to_string())?;
    shadow::set_meta(&tx, "epoch", &resp.epoch)?;
    tx.commit()?;
    report.pushed += resp.accepted.len();
    report.pulled += resp.conflicts.len() + resp.changes.len();
    // A page that does not move forward would be asked for again for ever.
    Ok(resp.more && resp.rev > req.since)
}

fn apply_into(conn: &Connection, report: &mut SyncReport) -> rusqlite::Result<()> {
    let applied = apply(conn)?;
    report.applied.changed += applied.changed;
    report.applied.waiting = applied.waiting;
    report.applied.missing_courses = applied.missing_courses;
    Ok(())
}

/// The whole loop for `account`: pull every page, apply, push, and again after conflicts.
/// `prefs` is the app's current value, `None` to leave preferences alone. A failure leaves a
/// state the next sync carries on from.
pub async fn sync<T: SyncTransport>(
    conn: &Connection,
    account: &str,
    transport: &mut T,
    prefs: Option<&Prefs>,
) -> Result<SyncReport, SyncError<T::Error>> {
    let mut report = SyncReport::default();
    shadow::use_account(conn, account)?;
    shadow::fill_uids(conn)?;
    while exchange(conn, transport, Vec::new(), &mut report).await? {}
    for _ in 0..MAX_ROUNDS {
        apply_into(conn, &mut report)?;
        let pushes = outgoing(conn, prefs)?;
        if pushes.is_empty() {
            break;
        }
        let mut more = false;
        for batch in batches(pushes) {
            more = exchange(conn, transport, batch, &mut report).await?;
        }
        while more {
            more = exchange(conn, transport, Vec::new(), &mut report).await?;
        }
    }
    // Whatever the last answers brought.
    apply_into(conn, &mut report)?;
    if let Some(local) = prefs
        && let Some((wanted, unsent)) = prefs::current(conn, local)?
    {
        // Kept only once the server has it: until then the next sync decides the same way.
        if !unsent {
            prefs::set_base(conn, &wanted)?;
            report.prefs = (&wanted != local).then_some(wanted);
        }
    }
    Ok(report)
}
