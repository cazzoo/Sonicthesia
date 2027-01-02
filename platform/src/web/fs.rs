//! `std::fs` over the in-memory tree ([`crate::memfs`]). Only what the game uses.

use std::{
    io,
    path::{Path, PathBuf},
};

use crate::memfs::global;
pub use crate::memfs::{DirBuilder, DirEntry, File, FileType, Metadata, OpenOptions, ReadDir};

impl File {
    pub fn open(path: impl AsRef<Path>) -> io::Result<File> {
        global().open(path, OpenOptions::new().read(true))
    }

    pub fn create(path: impl AsRef<Path>) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        global().open(path, &options)
    }

    pub fn create_new(path: impl AsRef<Path>) -> io::Result<File> {
        let mut options = OpenOptions::new();
        options.read(true).write(true).create_new(true);
        global().open(path, &options)
    }
}

impl OpenOptions {
    pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
        global().open(path, self)
    }
}

impl DirBuilder {
    pub fn create(&self, path: impl AsRef<Path>) -> io::Result<()> {
        self.create_in(global(), path)
    }
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    global().read(path)
}

pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    global().read_to_string(path)
}

pub fn write(path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
    global().write(path, contents)
}

pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
    global().copy(from, to)
}

pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    global().rename(from, to)
}

pub fn hard_link(original: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
    global().hard_link(original, link)
}

pub fn create_dir(path: impl AsRef<Path>) -> io::Result<()> {
    global().create_dir(path)
}

pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    global().create_dir_all(path)
}

pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    global().remove_file(path)
}

pub fn remove_dir(path: impl AsRef<Path>) -> io::Result<()> {
    global().remove_dir(path)
}

pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    global().remove_dir_all(path)
}

pub fn read_dir(path: impl AsRef<Path>) -> io::Result<ReadDir> {
    global().read_dir(path)
}

pub fn metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    global().metadata(path)
}

/// There are no links: the same as [`metadata`].
pub fn symlink_metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    global().metadata(path)
}

pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    global().canonicalize(path)
}

pub fn exists(path: impl AsRef<Path>) -> bool {
    global().exists(path)
}

pub fn try_exists(path: impl AsRef<Path>) -> io::Result<bool> {
    match global().metadata(path) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}

pub fn is_file(path: impl AsRef<Path>) -> bool {
    global().is_file(path)
}

pub fn is_dir(path: impl AsRef<Path>) -> bool {
    global().is_dir(path)
}

/// `Path::is_absolute` is always false in the browser.
pub fn is_absolute(path: impl AsRef<Path>) -> bool {
    path.as_ref().has_root()
}

/// Scratch space: never saved. Made on first use.
pub fn temp_dir() -> PathBuf {
    let dir = PathBuf::from("/tmp");
    let _ = global().create_dir_all(&dir);
    dir
}
