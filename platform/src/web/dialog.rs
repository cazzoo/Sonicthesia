//! The browser's file chooser, drag and drop, and downloads.
//!
//! A picked file is copied into `/inbox/`, which is never saved: the game reads it from
//! there and then discards it. Saving writes a file in `/inbox/` too, and hands it to the
//! browser as a download. There are no folders to pick.

use std::{
    cell::{Cell, RefCell},
    io,
    path::{Path, PathBuf},
};

use js_sys::{Array, Uint8Array};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use wasm_bindgen_futures::{JsFuture, spawn_local};

pub use crate::pick::{Picked, Picking, Refusal, Refused};
use crate::{memfs::global, pick::Limits};

#[wasm_bindgen(module = "/src/web/files.js")]
extern "C" {
    fn choose_files(accept: &str, multiple: bool, limits: &Array) -> js_sys::Promise;
    fn download(name: &str, data: &Uint8Array);
    fn listen_for_drops(dropped: &Closure<dyn FnMut(Array)>);
    fn set_drop_limits(limits: &JsValue);
}

const INBOX: &str = "/inbox";

thread_local! {
    static SEQUENCE: Cell<u64> = const { Cell::new(0) };
    static DROPPED: RefCell<Option<Picked>> = const { RefCell::new(None) };
    static LISTENING: Cell<bool> = const { Cell::new(false) };
    static DROP_LIMITS: Cell<Option<Limits>> = const { Cell::new(None) };
}

#[derive(Debug, Default)]
pub struct FileDialog {
    extensions: Vec<String>,
    file_name: Option<String>,
}

impl FileDialog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_filter(mut self, _name: impl Into<String>, extensions: &[impl ToString]) -> Self {
        for extension in extensions {
            let extension = format!(".{}", extension.to_string().to_lowercase());
            if !self.extensions.contains(&extension) {
                self.extensions.push(extension);
            }
        }
        self
    }

    pub fn set_file_name(mut self, name: impl Into<String>) -> Self {
        self.file_name = Some(name.into());
        self
    }

    pub fn set_directory<P: AsRef<Path>>(self, _path: P) -> Self {
        self
    }

    pub fn set_title(self, _title: impl Into<String>) -> Self {
        self
    }

    /// There are no folders in a browser: nothing offers this there.
    pub fn pick_folder(self) -> Option<PathBuf> {
        None
    }

    /// Where to write what [`finish_save`] then downloads. Nothing to ask the player.
    pub fn save_file(self) -> Option<PathBuf> {
        let name = safe_name(self.file_name.as_deref().unwrap_or("sonicthesia"));
        new_folder().ok().map(|folder| folder.join(name))
    }
}

/// Opens the chooser for one file. Call it while handling the player's click, or soon
/// after: a browser that refuses is answered by a button on the page.
pub fn ask_for_file(dialog: FileDialog, limits: Limits) -> Picking {
    ask(dialog, false, limits)
}

/// As [`ask_for_file`], for any number of files.
pub fn ask_for_files(dialog: FileDialog, limits: Limits) -> Picking {
    ask(dialog, true, limits)
}

fn ask(dialog: FileDialog, multiple: bool, limits: Limits) -> Picking {
    let picking = Picking::default();
    // Opened now, not on a later tick: the click must still count.
    let chosen = JsFuture::from(choose_files(
        &dialog.extensions.join(","),
        multiple,
        &js_limits(limits),
    ));
    let answer = picking.clone();
    spawn_local(async move {
        let picked = match chosen.await {
            Ok(entries) => take_in(&entries.unchecked_into()),
            Err(e) => {
                log::warn!("the file chooser failed: {e:?}");
                Picked::default()
            }
        };
        answer.answer(picked);
    });
    picking
}

/// Downloads the file written at a path [`FileDialog::save_file`] gave.
pub fn finish_save(path: &Path) -> io::Result<()> {
    let data = global().read(path)?;
    let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
    download(name, &Uint8Array::from(data.as_slice()));
    discard(path);
    Ok(())
}

/// Frees a picked file. Paths outside the inbox are left alone.
pub fn discard(path: &Path) {
    if !path.starts_with(INBOX) {
        return;
    }
    let _ = global().remove_file(path);
    if let Some(folder) = path.parent() {
        let _ = global().remove_dir(folder);
    }
}

/// Which files dropped on the page are read; `None` while drops are not wanted.
pub fn accept_drops(limits: Option<Limits>) {
    if !LISTENING.replace(true) {
        let dropped = Closure::<dyn FnMut(Array)>::new(|entries: Array| {
            let picked = take_in(&entries);
            DROPPED.with_borrow_mut(|all| {
                let all = all.get_or_insert_default();
                all.files.extend(picked.files);
                all.refused.extend(picked.refused);
            });
        });
        listen_for_drops(&dropped);
        // Lives as long as the page.
        dropped.forget();
    }
    if DROP_LIMITS.replace(limits) != limits {
        set_drop_limits(&limits.map_or(JsValue::NULL, |l| js_limits(l).into()));
    }
}

pub fn take_dropped() -> Option<Picked> {
    DROPPED.take()
}

fn js_limits(limits: Limits) -> Array {
    limits
        .iter()
        .map(|(extension, bytes)| Array::of2(&(*extension).into(), &(*bytes as f64).into()))
        .collect()
}

fn safe_name(name: &str) -> String {
    let name: String = name
        .chars()
        .map(|c| if c == '/' || c.is_control() { '_' } else { c })
        .collect();
    if name.is_empty() || name == "." || name == ".." {
        "file".to_string()
    } else {
        name
    }
}

/// A folder of its own in the inbox, so that names never clash.
fn new_folder() -> io::Result<PathBuf> {
    let number = SEQUENCE.get() + 1;
    SEQUENCE.set(number);
    let folder = PathBuf::from(format!("{INBOX}/{number}"));
    global().create_dir_all(&folder)?;
    Ok(folder)
}

/// `[name, bytes or null, why not]` entries, written to the inbox.
fn take_in(entries: &Array) -> Picked {
    let mut picked = Picked::default();
    for entry in entries.iter() {
        let entry: Array = entry.unchecked_into();
        let name = entry.get(0).as_string().unwrap_or_default();
        let data = entry.get(1);
        let reason = if data.is_null() {
            match entry.get(2).as_string().as_deref() {
                Some("large") => Refusal::TooLarge,
                Some("space") => Refusal::NoSpace,
                _ => Refusal::Unreadable,
            }
        } else {
            let data = data.unchecked_into::<Uint8Array>().to_vec();
            let written = new_folder().and_then(|folder| {
                let path = folder.join(safe_name(&name));
                global().write(&path, data)?;
                Ok(path)
            });
            match written {
                Ok(path) => {
                    picked.files.push(path);
                    continue;
                }
                Err(_) => Refusal::Unreadable,
            }
        };
        picked.refused.push(Refused { name, reason });
    }
    picked
}
