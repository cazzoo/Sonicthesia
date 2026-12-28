//! What the server is missing.

use super::export::{self, Records};
use super::index::SongIndex;
use super::prefs::{self, Prefs};
use super::records::Body;
use super::shadow;
use community_proto::sync::{PushRecord, Record};
use rusqlite::{Connection, Result, Transaction, TransactionBehavior};
use std::collections::BTreeMap;

/// Server limits of one record.
const MAX_BODY: usize = 256 * 1024;
const MAX_ID: usize = 200;

fn sendable(p: &PushRecord) -> bool {
    let id_ok =
        !p.id.is_empty() && p.id.chars().count() <= MAX_ID && !p.id.chars().any(char::is_control);
    let ok = id_ok && p.body.len() <= MAX_BODY;
    if !ok {
        log::warn!("sync: a {} record is too large to send", p.collection);
    }
    ok
}

/// The runs held by the server, plus this computer's, retired down to the newest few.
fn runs(local: &Records, server: &BTreeMap<export::Key, Record>, out: &mut Vec<PushRecord>) {
    // uid -> (sha, started_at)
    let mut all: BTreeMap<&str, (String, i64)> = BTreeMap::new();
    for ((collection, id), body) in local {
        if let Body::Run(r) = body
            && !server.contains_key(&(collection.clone(), id.clone()))
        {
            all.insert(id, (r.sha.clone(), r.started_at));
        }
    }
    let mut live: Vec<&Record> = Vec::new();
    for ((collection, id), record) in server {
        if collection == "run"
            && !record.deleted
            && let Some(Ok(Body::Run(r))) = Body::parse(collection, &record.body)
        {
            all.insert(id, (r.sha, r.started_at));
            live.push(record);
        }
    }
    let kept = export::newest_runs(all.iter().map(|(uid, (sha, at))| (sha.as_str(), *at, *uid)));
    for ((collection, id), body) in local {
        let new = !server.contains_key(&(collection.clone(), id.clone()));
        if collection == "run" && new && kept.contains(id) {
            out.push(PushRecord {
                collection: collection.clone(),
                id: id.clone(),
                base_rev: 0,
                body: body.to_json(),
                deleted: false,
            });
        }
    }
    for record in live {
        if !kept.contains(&record.id) {
            out.push(PushRecord {
                collection: record.collection.clone(),
                id: record.id.clone(),
                base_rev: record.rev,
                body: String::new(),
                deleted: true,
            });
        }
    }
}

/// Everything to push: each local record whose merge with the server's differs from the
/// server's. Deleted records stay deleted, and what cannot be read is not written over.
pub fn outgoing(conn: &Connection, local_prefs: Option<&Prefs>) -> Result<Vec<PushRecord>> {
    let index = SongIndex::build(conn)?;
    // One snapshot of the tables and the shadow.
    let tx = Transaction::new_unchecked(conn, TransactionBehavior::Deferred)?;
    let local = export::export(&tx, &index)?;
    let server = shadow::all(&tx)?;
    let mut out = Vec::new();
    for (key, body) in &local {
        let (collection, id) = key;
        if collection == "run" {
            continue;
        }
        let (base_rev, body) = match server.get(key) {
            None => (0, body.to_json()),
            Some(r) if r.deleted || Body::is_event(collection) => continue,
            Some(r) => match Body::parse(collection, &r.body) {
                Some(Ok(theirs)) => {
                    let merged = Body::merge(body, &theirs);
                    if merged == theirs {
                        continue;
                    }
                    (r.rev, merged.to_json())
                }
                _ => continue,
            },
        };
        out.push(PushRecord {
            collection: collection.clone(),
            id: id.clone(),
            base_rev,
            body,
            deleted: false,
        });
    }
    runs(&local, &server, &mut out);
    if let Some(local) = local_prefs
        && let Some((wanted, true)) = prefs::current(&tx, local)?
    {
        let key = ("prefs".to_string(), "main".to_string());
        out.push(PushRecord {
            base_rev: server.get(&key).map_or(0, |r| r.rev),
            collection: key.0,
            id: key.1,
            body: Body::Prefs(wanted).to_json(),
            deleted: false,
        });
    }
    out.retain(sendable);
    Ok(out)
}
