//! Saves [`memfs`](crate::memfs) to IndexedDB and loads it at boot.
//!
//! The game runs on one thread and saves from a task of its own, between frames: no SQLite
//! transaction is ever open then (none outlives the function that begins it), and one save
//! takes every change at once, so the saved copy is always a consistent snapshot. A save is
//! one IndexedDB transaction. There is no save after a crash: a half finished frame may
//! have left the files half written.

use std::{cell::RefCell, rc::Rc, time::Duration};

use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use wasm_bindgen_futures::{JsFuture, spawn_local};

use super::host;
use crate::{
    flush_schedule::Schedule,
    memfs::{Change, global},
};

#[wasm_bindgen(module = "/src/web/idb.js")]
extern "C" {
    fn idb_open(blocked: &Closure<dyn FnMut()>, replaced: &Closure<dyn FnMut()>)
    -> js_sys::Promise;
    fn idb_load() -> js_sys::Promise;
    fn idb_apply(entries: &Array) -> js_sys::Promise;
}

const FULL: &str = "Browser storage is full: your latest changes are not saved. \
                    Free some space on this device.";
const FAILED: &str = "Your latest changes could not be saved. Trying again.";
const REPLACED: &str = "Sonicthesia was updated in another tab. Reload this page: changes \
                        made now are not saved.";
const BLOCKED: &str = "Waiting for another Sonicthesia tab to close.";

/// How often to look for changes.
const POLL_MS: i32 = 100;

/// Why the saved files are not there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OpenError {
    /// This browser keeps nothing (a private window, or storage turned off).
    Unavailable(String),
    /// A newer version of the game wrote them.
    Newer,
    /// They are there and cannot be read. Nothing has been changed.
    Unreadable(String),
}

#[derive(Default)]
struct Saver {
    /// `false` until the saved files were loaded, and again once another page replaced us.
    on: bool,
    schedule: Schedule,
    /// The saves under way.
    in_flight: Vec<(u64, Rc<Vec<Change>>)>,
    saves: u64,
    /// The player has been told about failing saves: once until one works again.
    told: bool,
}

thread_local! {
    static SAVER: RefCell<Saver> = RefCell::default();
    static NOTICE: RefCell<Option<&'static str>> = const { RefCell::new(None) };
}

/// A message for the player about saving, once.
pub fn take_notice() -> Option<&'static str> {
    NOTICE.take()
}

fn now_ms() -> f64 {
    js_sys::Date::now()
}

fn name_of(error: JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

/// Opens the database and loads it into the file tree. Call once, before the game starts.
pub async fn open() -> Result<(), OpenError> {
    let blocked = Closure::<dyn FnMut()>::new(|| host::banner(BLOCKED));
    let replaced = Closure::<dyn FnMut()>::new(|| {
        SAVER.with_borrow_mut(|s| s.on = false);
        host::banner(REPLACED);
    });
    let opened = JsFuture::from(idb_open(&blocked, &replaced)).await;
    // Both live as long as the page.
    blocked.forget();
    replaced.forget();
    opened.map_err(|e| match name_of(e).as_str() {
        "VersionError" => OpenError::Newer,
        name => OpenError::Unavailable(name.to_string()),
    })?;

    let unreadable = |e: JsValue| OpenError::Unreadable(name_of(e));
    let entries: Array = JsFuture::from(idb_load())
        .await
        .map_err(unreadable)?
        .unchecked_into();
    let snapshot = entries
        .iter()
        .map(|entry| {
            let entry: Array = entry.unchecked_into();
            let path = entry.get(0).as_string().unwrap_or_default().into_bytes();
            let data = entry.get(1);
            if data.is_null() {
                Change::Mkdir { path }
            } else {
                Change::Put {
                    path,
                    data: data.unchecked_into::<Uint8Array>().to_vec(),
                    modified: Duration::from_millis(entry.get(2).as_f64().unwrap_or(0.0) as u64),
                }
            }
        })
        .collect();
    global()
        .restore(snapshot)
        .map_err(|e| OpenError::Unreadable(e.to_string()))?;
    SAVER.with_borrow_mut(|s| {
        s.on = true;
        s.schedule = Schedule::new(global().generation());
    });
    Ok(())
}

fn entries(changes: &[Change]) -> Array {
    changes
        .iter()
        .map(|change| {
            let (path, data, modified) = match change {
                Change::Put {
                    path,
                    data,
                    modified,
                } => (
                    path,
                    JsValue::from(Uint8Array::from(data.as_slice())),
                    modified.as_millis() as f64,
                ),
                Change::Mkdir { path } => (path, JsValue::NULL, 0.0),
                Change::Delete { path } => (path, JsValue::UNDEFINED, 0.0),
            };
            Array::of3(
                &String::from_utf8_lossy(path).as_ref().into(),
                &data,
                &modified.into(),
            )
        })
        .collect()
}

/// Saves what changed: when it is due, or at once with `urgent` (the page is going away).
fn save(urgent: bool) {
    if host::is_dead() {
        return;
    }
    let fs = global();
    let taken = SAVER.with_borrow_mut(|s| {
        if !s.on {
            return None;
        }
        let busy = !s.in_flight.is_empty();
        let due = s.schedule.due(now_ms(), fs.generation(), busy);
        if !(urgent || due) {
            return None;
        }
        // The page cannot wait for the save under way: send its changes again with the new
        // ones, so that this transaction is complete even if that one fails. IndexedDB
        // runs them in the order they were made.
        for (_, changes) in &s.in_flight {
            fs.unsaved(changes);
        }
        let generation = fs.generation();
        let changes = fs.take_dirty();
        s.schedule.taken(generation);
        if changes.is_empty() {
            return None;
        }
        s.saves += 1;
        let changes = Rc::new(changes);
        s.in_flight.push((s.saves, changes.clone()));
        Some((s.saves, changes))
    });
    let Some((id, changes)) = taken else { return };
    // Handed over now, not on a later tick: the page may not get one.
    let done = JsFuture::from(idb_apply(&entries(&changes)));
    spawn_local(async move {
        let result = done.await;
        if host::is_dead() {
            return;
        }
        SAVER.with_borrow_mut(|s| {
            s.in_flight.retain(|(other, _)| *other != id);
            match result {
                Ok(_) => {
                    s.told = false;
                    s.schedule.succeeded();
                }
                Err(error) => {
                    let name = name_of(error);
                    log::error!("could not save: {name}");
                    if !std::mem::replace(&mut s.told, true) {
                        NOTICE.set(Some(if name == "QuotaExceededError" {
                            FULL
                        } else {
                            FAILED
                        }));
                    }
                    fs.unsaved(&changes);
                    s.schedule.failed(now_ms());
                }
            }
        });
    });
}

/// Saves as files change, and at once when the page is hidden or left. `leaving` runs first
/// when the page is being closed for good, to let the game write what it holds.
pub fn start(mut leaving: impl FnMut() + 'static) -> Result<(), JsValue> {
    let window = web_sys::window().ok_or("no window")?;
    let document = window.document().ok_or("no document")?;

    let tick = Closure::<dyn FnMut()>::new(|| save(false));
    window.set_interval_with_callback_and_timeout_and_arguments_0(
        tick.as_ref().unchecked_ref(),
        POLL_MS,
    )?;
    tick.forget();

    let hidden = Closure::<dyn FnMut()>::new({
        let document = document.clone();
        move || {
            if document.visibility_state() == web_sys::VisibilityState::Hidden {
                save(true);
            }
        }
    });
    document
        .add_event_listener_with_callback("visibilitychange", hidden.as_ref().unchecked_ref())?;
    hidden.forget();

    let left = Closure::<dyn FnMut(web_sys::PageTransitionEvent)>::new(
        move |event: web_sys::PageTransitionEvent| {
            if host::is_dead() {
                return;
            }
            // A page kept for the Back button comes back as it was.
            if !event.persisted() {
                leaving();
            }
            save(true);
        },
    );
    window.add_event_listener_with_callback("pagehide", left.as_ref().unchecked_ref())?;
    left.forget();
    Ok(())
}
