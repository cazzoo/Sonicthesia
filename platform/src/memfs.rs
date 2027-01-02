//! A file tree held in memory, behaving like `std::fs` on Unix for the operations the
//! game uses. Plain Rust: the browser build runs on it, and `tests/memfs_vs_std.rs`
//! compares it with the real file system natively.
//!
//! There are no symbolic links and no permissions. Names must be UTF-8.
//!
//! Persistence is a seam only: [`MemFs::take_dirty`] says what changed since the last
//! call, [`MemFs::restore`] puts a saved tree back, and [`MemFs::mount`] adds a large
//! read-only file that is never saved.

use std::{
    collections::BTreeMap,
    ffi::OsString,
    io::{self, ErrorKind, Read, Seek, SeekFrom, Write},
    path::{Component, Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, OnceLock,
        atomic::{AtomicU64, Ordering},
    },
};

use crate::time::{Duration, SystemTime, UNIX_EPOCH};

/// A file cannot grow past this: memory is all there is.
const MAX_LEN: u64 = 1 << 30;

/// Never saved: scratch files, and the files the player has just picked.
const UNSAVED_DIRS: [&str; 2] = ["tmp", "inbox"];

/// One change to save. Paths are absolute, `/`-separated UTF-8.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Put {
        path: Vec<u8>,
        data: Vec<u8>,
        /// Time since the Unix epoch.
        modified: Duration,
    },
    Mkdir {
        path: Vec<u8>,
    },
    Delete {
        path: Vec<u8>,
    },
}

/// What the saved copy holds at a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stamp {
    Dir,
    File(u64),
}

#[derive(Debug)]
struct Inode {
    data: Vec<u8>,
    modified: SystemTime,
    version: u64,
    mounted: bool,
}

type FileRef = Arc<Mutex<Inode>>;

#[derive(Debug)]
struct Dir {
    children: BTreeMap<String, Node>,
    modified: SystemTime,
}

impl Dir {
    fn new() -> Self {
        Self {
            children: BTreeMap::new(),
            modified: SystemTime::now(),
        }
    }
}

#[derive(Debug)]
enum Node {
    Dir(Dir),
    File(FileRef),
}

#[derive(Debug)]
struct Tree {
    root: Dir,
    persisted: BTreeMap<String, Stamp>,
}

#[derive(Debug)]
struct State {
    tree: Mutex<Tree>,
    /// Source of file versions: never repeats, so a replaced file differs from the old one.
    versions: AtomicU64,
    /// Bumped by every change.
    generation: AtomicU64,
}

impl State {
    fn next_version(&self) -> u64 {
        self.generation.fetch_add(1, Ordering::Relaxed);
        self.versions.fetch_add(1, Ordering::Relaxed) + 1
    }

    fn touched(&self) {
        self.generation.fetch_add(1, Ordering::Relaxed);
    }
}

/// A handle on one tree; clones share it.
#[derive(Debug, Clone)]
pub struct MemFs(Arc<State>);

impl Default for MemFs {
    fn default() -> Self {
        Self::new()
    }
}

/// The tree the browser build runs on.
pub fn global() -> &'static MemFs {
    static GLOBAL: OnceLock<MemFs> = OnceLock::new();
    GLOBAL.get_or_init(MemFs::new)
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

fn error(kind: ErrorKind) -> io::Error {
    io::Error::from(kind)
}

fn bad_handle() -> io::Error {
    io::Error::other("bad file descriptor")
}

/// A path resolved as far as its last name.
struct Loc {
    /// Every folder on the way, all of which exist.
    parents: Vec<String>,
    /// `None` for the root.
    name: Option<String>,
    /// The path ended in a separator: the target must be a folder.
    must_be_dir: bool,
}

impl Loc {
    fn parts(&self) -> Vec<String> {
        self.parents.iter().chain(&self.name).cloned().collect()
    }
}

fn dir_at<'a>(root: &'a Dir, parts: &[String]) -> io::Result<&'a Dir> {
    parts
        .iter()
        .try_fold(root, |dir, name| match dir.children.get(name) {
            Some(Node::Dir(d)) => Ok(d),
            Some(Node::File(_)) => Err(error(ErrorKind::NotADirectory)),
            None => Err(error(ErrorKind::NotFound)),
        })
}

fn dir_at_mut<'a>(root: &'a mut Dir, parts: &[String]) -> io::Result<&'a mut Dir> {
    parts
        .iter()
        .try_fold(root, |dir, name| match dir.children.get_mut(name) {
            Some(Node::Dir(d)) => Ok(d),
            Some(Node::File(_)) => Err(error(ErrorKind::NotADirectory)),
            None => Err(error(ErrorKind::NotFound)),
        })
}

/// Walks `path` as the kernel would: each folder on the way must exist, `..` leaves the
/// folder just entered, and relative paths start at the root.
fn locate(tree: &Tree, path: &Path) -> io::Result<Loc> {
    if path.as_os_str().is_empty() {
        return Err(error(ErrorKind::NotFound));
    }
    let text = path
        .to_str()
        .ok_or_else(|| error(ErrorKind::InvalidInput))?;
    let mut names = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(name) => names.push(name.to_str()),
            Component::ParentDir => names.push(None),
            Component::RootDir | Component::CurDir | Component::Prefix(_) => {}
        }
    }
    let mut done: Vec<String> = Vec::new();
    let mut last: Option<String> = None;
    for name in names {
        if let Some(previous) = last.take() {
            done.push(previous);
            dir_at(&tree.root, &done)?;
        }
        match name {
            Some(name) => last = Some(name.to_string()),
            // `..` of the root is the root.
            None => {
                done.pop();
            }
        }
    }
    if last.is_none() {
        last = done.pop();
    }
    Ok(Loc {
        parents: done,
        name: last,
        must_be_dir: text.ends_with('/') || text.ends_with("/."),
    })
}

enum Found<'a> {
    Dir(&'a Dir),
    File(&'a FileRef),
}

fn lookup<'a>(tree: &'a Tree, loc: &Loc) -> io::Result<Found<'a>> {
    let parent = dir_at(&tree.root, &loc.parents)?;
    let Some(name) = &loc.name else {
        return Ok(Found::Dir(&tree.root));
    };
    match parent.children.get(name) {
        Some(Node::Dir(d)) => Ok(Found::Dir(d)),
        Some(Node::File(_)) if loc.must_be_dir => Err(error(ErrorKind::NotADirectory)),
        Some(Node::File(f)) => Ok(Found::File(f)),
        None => Err(error(ErrorKind::NotFound)),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileType {
    dir: bool,
}

impl FileType {
    pub fn is_dir(&self) -> bool {
        self.dir
    }

    pub fn is_file(&self) -> bool {
        !self.dir
    }

    pub fn is_symlink(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone)]
pub struct Metadata {
    dir: bool,
    len: u64,
    modified: SystemTime,
}

#[allow(clippy::len_without_is_empty)]
impl Metadata {
    fn of(found: &Found<'_>) -> Self {
        match found {
            Found::Dir(d) => Self {
                dir: true,
                len: 0,
                modified: d.modified,
            },
            Found::File(f) => Self::of_file(&lock(f)),
        }
    }

    fn of_file(inode: &Inode) -> Self {
        Self {
            dir: false,
            len: inode.data.len() as u64,
            modified: inode.modified,
        }
    }

    pub fn len(&self) -> u64 {
        self.len
    }

    pub fn is_dir(&self) -> bool {
        self.dir
    }

    pub fn is_file(&self) -> bool {
        !self.dir
    }

    pub fn is_symlink(&self) -> bool {
        false
    }

    pub fn file_type(&self) -> FileType {
        FileType { dir: self.dir }
    }

    pub fn modified(&self) -> io::Result<SystemTime> {
        Ok(self.modified)
    }
}

#[derive(Debug, Clone)]
pub struct DirEntry {
    path: PathBuf,
    name: String,
    metadata: Metadata,
}

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.path.clone()
    }

    pub fn file_name(&self) -> OsString {
        OsString::from(&self.name)
    }

    pub fn file_type(&self) -> io::Result<FileType> {
        Ok(self.metadata.file_type())
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        Ok(self.metadata.clone())
    }
}

/// The entries of a folder as they were when it was read, sorted by name.
#[derive(Debug)]
pub struct ReadDir(std::vec::IntoIter<DirEntry>);

impl Iterator for ReadDir {
    type Item = io::Result<DirEntry>;

    fn next(&mut self) -> Option<Self::Item> {
        self.0.next().map(Ok)
    }
}

#[derive(Debug, Clone, Default)]
pub struct OpenOptions {
    read: bool,
    write: bool,
    append: bool,
    truncate: bool,
    create: bool,
    create_new: bool,
}

impl OpenOptions {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn read(&mut self, on: bool) -> &mut Self {
        self.read = on;
        self
    }

    pub fn write(&mut self, on: bool) -> &mut Self {
        self.write = on;
        self
    }

    pub fn append(&mut self, on: bool) -> &mut Self {
        self.append = on;
        self
    }

    pub fn truncate(&mut self, on: bool) -> &mut Self {
        self.truncate = on;
        self
    }

    pub fn create(&mut self, on: bool) -> &mut Self {
        self.create = on;
        self
    }

    pub fn create_new(&mut self, on: bool) -> &mut Self {
        self.create_new = on;
        self
    }

    fn validate(&self) -> io::Result<()> {
        let writes = self.write || self.append;
        let no_access = !self.read && !writes;
        let creates = self.truncate || self.create || self.create_new;
        if no_access || (creates && !writes) || (self.append && self.truncate && !self.create_new) {
            return Err(error(ErrorKind::InvalidInput));
        }
        Ok(())
    }
}

#[derive(Debug)]
enum Target {
    File(FileRef),
    Dir(SystemTime),
}

/// An open file. It stays usable when its path is renamed or removed.
#[derive(Debug)]
pub struct File {
    target: Target,
    position: Mutex<u64>,
    read: bool,
    write: bool,
    append: bool,
    state: Arc<State>,
}

impl File {
    fn on(state: Arc<State>, target: Target, options: &OpenOptions) -> Self {
        Self {
            target,
            position: Mutex::new(0),
            read: options.read,
            write: options.write || options.append,
            append: options.append,
            state,
        }
    }

    fn inode(&self) -> io::Result<&FileRef> {
        match &self.target {
            Target::File(f) => Ok(f),
            Target::Dir(_) => Err(error(ErrorKind::IsADirectory)),
        }
    }

    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    /// Tells two open files apart: equal while both name the same file.
    pub(crate) fn identity(&self) -> usize {
        match &self.target {
            Target::File(f) => Arc::as_ptr(f) as usize,
            Target::Dir(_) => 0,
        }
    }

    pub fn metadata(&self) -> io::Result<Metadata> {
        Ok(match &self.target {
            Target::File(f) => Metadata::of_file(&lock(f)),
            Target::Dir(modified) => Metadata {
                dir: true,
                len: 0,
                modified: *modified,
            },
        })
    }

    pub fn set_len(&self, len: u64) -> io::Result<()> {
        if !self.write {
            return Err(error(ErrorKind::InvalidInput));
        }
        if len > MAX_LEN {
            return Err(error(ErrorKind::FileTooLarge));
        }
        let mut inode = lock(self.inode()?);
        inode.data.resize(len as usize, 0);
        inode.modified = SystemTime::now();
        inode.version = self.state.next_version();
        Ok(())
    }

    /// Nothing to do: saving happens through [`MemFs::take_dirty`].
    pub fn sync_all(&self) -> io::Result<()> {
        Ok(())
    }

    pub fn sync_data(&self) -> io::Result<()> {
        Ok(())
    }

    fn read_at_position(&self, buf: &mut [u8]) -> io::Result<usize> {
        let inode = self.inode()?;
        if !self.read {
            return Err(bad_handle());
        }
        let inode = lock(inode);
        let mut position = lock(&self.position);
        let start = (*position).min(inode.data.len() as u64) as usize;
        let n = buf.len().min(inode.data.len() - start);
        buf[..n].copy_from_slice(&inode.data[start..start + n]);
        *position += n as u64;
        Ok(n)
    }

    fn write_at_position(&self, buf: &[u8]) -> io::Result<usize> {
        if !self.write {
            return Err(bad_handle());
        }
        let mut inode = lock(self.inode()?);
        let mut position = lock(&self.position);
        if buf.is_empty() {
            return Ok(0);
        }
        if self.append {
            *position = inode.data.len() as u64;
        }
        let end = position
            .checked_add(buf.len() as u64)
            .filter(|end| *end <= MAX_LEN)
            .ok_or_else(|| error(ErrorKind::FileTooLarge))? as usize;
        if end > inode.data.len() {
            inode.data.resize(end, 0);
        }
        inode.data[*position as usize..end].copy_from_slice(buf);
        *position = end as u64;
        inode.modified = SystemTime::now();
        inode.version = self.state.next_version();
        Ok(buf.len())
    }

    fn seek_to(&self, to: SeekFrom) -> io::Result<u64> {
        // A folder has no end to seek from.
        if matches!((&self.target, to), (Target::Dir(_), SeekFrom::End(_))) {
            return Err(error(ErrorKind::InvalidInput));
        }
        let len = self.metadata()?.len();
        let mut position = lock(&self.position);
        let next = match to {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => len.checked_add_signed(n),
            SeekFrom::Current(n) => position.checked_add_signed(n),
        }
        .filter(|n| *n <= i64::MAX as u64)
        .ok_or_else(|| error(ErrorKind::InvalidInput))?;
        *position = next;
        Ok(next)
    }
}

impl Read for &File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_at_position(buf)
    }
}

impl Write for &File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_at_position(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for &File {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.seek_to(to)
    }
}

impl Read for File {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.read_at_position(buf)
    }
}

impl Write for File {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.write_at_position(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Seek for File {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        self.seek_to(to)
    }
}

#[derive(Debug, Clone)]
pub struct DirBuilder {
    recursive: bool,
}

impl Default for DirBuilder {
    fn default() -> Self {
        Self::new()
    }
}

impl DirBuilder {
    pub fn new() -> Self {
        Self { recursive: false }
    }

    pub fn recursive(&mut self, on: bool) -> &mut Self {
        self.recursive = on;
        self
    }

    pub fn create_in(&self, fs: &MemFs, path: impl AsRef<Path>) -> io::Result<()> {
        if self.recursive {
            fs.create_dir_all(path)
        } else {
            fs.create_dir(path)
        }
    }
}

impl MemFs {
    pub fn new() -> Self {
        MemFs(Arc::new(State {
            tree: Mutex::new(Tree {
                root: Dir::new(),
                persisted: BTreeMap::new(),
            }),
            versions: AtomicU64::new(0),
            generation: AtomicU64::new(0),
        }))
    }

    /// Changes with every change to the tree: when it has moved, there is something to save.
    pub fn generation(&self) -> u64 {
        self.0.generation.load(Ordering::Relaxed)
    }

    pub fn open(&self, path: impl AsRef<Path>, options: &OpenOptions) -> io::Result<File> {
        options.validate()?;
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        let writes = options.write || options.append;
        // Linux refuses to create through a trailing separator, whatever is there.
        if loc.must_be_dir && (options.create || options.create_new) {
            return Err(error(ErrorKind::IsADirectory));
        }
        match lookup(&tree, &loc) {
            Ok(_) if options.create_new => Err(error(ErrorKind::AlreadyExists)),
            Ok(Found::Dir(d)) => {
                if writes || options.create {
                    return Err(error(ErrorKind::IsADirectory));
                }
                Ok(File::on(self.0.clone(), Target::Dir(d.modified), options))
            }
            Ok(Found::File(f)) => {
                let file = f.clone();
                let mut inode = lock(&file);
                if inode.mounted && writes {
                    return Err(error(ErrorKind::PermissionDenied));
                }
                if options.truncate {
                    inode.data.clear();
                    inode.modified = SystemTime::now();
                    inode.version = self.0.next_version();
                }
                drop(inode);
                Ok(File::on(self.0.clone(), Target::File(file), options))
            }
            Err(e) if e.kind() == ErrorKind::NotFound => {
                if !(options.create || options.create_new) {
                    return Err(e);
                }
                let name = loc
                    .name
                    .clone()
                    .ok_or_else(|| error(ErrorKind::IsADirectory))?;
                let file = Arc::new(Mutex::new(Inode {
                    data: Vec::new(),
                    modified: SystemTime::now(),
                    version: self.0.next_version(),
                    mounted: false,
                }));
                let parent = dir_at_mut(&mut tree.root, &loc.parents)?;
                parent.children.insert(name, Node::File(file.clone()));
                parent.modified = SystemTime::now();
                Ok(File::on(self.0.clone(), Target::File(file), options))
            }
            Err(e) => Err(e),
        }
    }

    #[cfg_attr(not(any(target_arch = "wasm32", test)), allow(dead_code))]
    /// A file with no path, open for reading and writing: gone once dropped.
    pub(crate) fn anonymous(&self) -> File {
        let file = Arc::new(Mutex::new(Inode {
            data: Vec::new(),
            modified: SystemTime::now(),
            version: self.0.next_version(),
            mounted: false,
        }));
        let mut options = OpenOptions::new();
        options.read(true).write(true);
        File::on(self.0.clone(), Target::File(file), &options)
    }

    pub fn metadata(&self, path: impl AsRef<Path>) -> io::Result<Metadata> {
        let tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        lookup(&tree, &loc).map(|found| Metadata::of(&found))
    }

    pub fn exists(&self, path: impl AsRef<Path>) -> bool {
        self.metadata(path).is_ok()
    }

    pub fn is_file(&self, path: impl AsRef<Path>) -> bool {
        self.metadata(path).is_ok_and(|m| m.is_file())
    }

    pub fn is_dir(&self, path: impl AsRef<Path>) -> bool {
        self.metadata(path).is_ok_and(|m| m.is_dir())
    }

    pub fn canonicalize(&self, path: impl AsRef<Path>) -> io::Result<PathBuf> {
        let tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        lookup(&tree, &loc)?;
        Ok(PathBuf::from(format!("/{}", loc.parts().join("/"))))
    }

    pub fn read(&self, path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
        let mut file = self.open(path, OpenOptions::new().read(true))?;
        let mut data = Vec::new();
        file.read_to_end(&mut data)?;
        Ok(data)
    }

    pub fn read_to_string(&self, path: impl AsRef<Path>) -> io::Result<String> {
        String::from_utf8(self.read(path)?).map_err(|e| io::Error::new(ErrorKind::InvalidData, e))
    }

    pub fn write(&self, path: impl AsRef<Path>, contents: impl AsRef<[u8]>) -> io::Result<()> {
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        self.open(path, &options)?.write_all(contents.as_ref())
    }

    pub fn copy(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
        let mut source = self.open(from, OpenOptions::new().read(true))?;
        if !source.metadata()?.is_file() {
            return Err(error(ErrorKind::InvalidInput));
        }
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        let mut target = self.open(to, &options)?;
        // Read after the target is truncated, as `std` does.
        let mut data = Vec::new();
        source.read_to_end(&mut data)?;
        target.write_all(&data)?;
        Ok(data.len() as u64)
    }

    pub fn create_dir(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        let Some(name) = loc.name else {
            return Err(error(ErrorKind::AlreadyExists));
        };
        let parent = dir_at_mut(&mut tree.root, &loc.parents)?;
        if parent.children.contains_key(&name) {
            return Err(error(ErrorKind::AlreadyExists));
        }
        parent.children.insert(name, Node::Dir(Dir::new()));
        parent.modified = SystemTime::now();
        self.0.touched();
        Ok(())
    }

    pub fn create_dir_all(&self, path: impl AsRef<Path>) -> io::Result<()> {
        // The same steps as `std`, so that the same errors come out.
        let path = path.as_ref();
        if path == Path::new("") {
            return Ok(());
        }
        match self.create_dir(path) {
            Ok(()) => return Ok(()),
            Err(e) if e.kind() == ErrorKind::NotFound => {}
            Err(_) if self.is_dir(path) => return Ok(()),
            Err(e) => return Err(e),
        }
        match path.parent() {
            Some(parent) => self.create_dir_all(parent)?,
            None => return Err(io::Error::other("failed to create whole tree")),
        }
        match self.create_dir(path) {
            Ok(()) => Ok(()),
            Err(_) if self.is_dir(path) => Ok(()),
            Err(e) => Err(e),
        }
    }

    pub fn remove_file(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        if let Found::Dir(_) = lookup(&tree, &loc)? {
            return Err(error(ErrorKind::IsADirectory));
        }
        self.unlink(&mut tree, &loc)
    }

    pub fn remove_dir(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        match lookup(&tree, &loc)? {
            Found::File(_) => return Err(error(ErrorKind::NotADirectory)),
            Found::Dir(d) if !d.children.is_empty() => {
                return Err(error(ErrorKind::DirectoryNotEmpty));
            }
            Found::Dir(_) => {}
        }
        self.unlink(&mut tree, &loc)
    }

    pub fn remove_dir_all(&self, path: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path.as_ref())?;
        if let Found::File(_) = lookup(&tree, &loc)? {
            return Err(error(ErrorKind::NotADirectory));
        }
        self.unlink(&mut tree, &loc)
    }

    fn unlink(&self, tree: &mut Tree, loc: &Loc) -> io::Result<()> {
        let Some(name) = &loc.name else {
            return Err(error(ErrorKind::ResourceBusy));
        };
        let parent = dir_at_mut(&mut tree.root, &loc.parents)?;
        parent.children.remove(name);
        parent.modified = SystemTime::now();
        self.0.touched();
        Ok(())
    }

    pub fn rename(&self, from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let from = locate(&tree, from.as_ref())?;
        let to = locate(&tree, to.as_ref())?;
        let (Some(from_name), Some(to_name)) = (&from.name, &to.name) else {
            return Err(error(ErrorKind::ResourceBusy));
        };
        let source = lookup(&tree, &from)?;
        let (from_parts, to_parts) = (from.parts(), to.parts());
        let source_is_dir = matches!(source, Found::Dir(_));
        if !source_is_dir && to.must_be_dir {
            return Err(error(ErrorKind::NotADirectory));
        }
        if from_parts == to_parts {
            return Ok(());
        }
        if to_parts.starts_with(&from_parts) {
            return Err(error(ErrorKind::InvalidInput));
        }
        if from_parts.starts_with(&to_parts) {
            return Err(error(ErrorKind::DirectoryNotEmpty));
        }
        match dir_at(&tree.root, &to.parents)?.children.get(to_name) {
            Some(Node::Dir(d)) => {
                if !source_is_dir {
                    return Err(error(ErrorKind::IsADirectory));
                }
                if !d.children.is_empty() {
                    return Err(error(ErrorKind::DirectoryNotEmpty));
                }
            }
            Some(Node::File(target)) => {
                if source_is_dir {
                    return Err(error(ErrorKind::NotADirectory));
                }
                // Two names of one file: renaming one onto the other does nothing.
                if matches!(source, Found::File(f) if Arc::ptr_eq(f, target)) {
                    return Ok(());
                }
            }
            None => {}
        }
        let parent = dir_at_mut(&mut tree.root, &from.parents)?;
        let Some(node) = parent.children.remove(from_name) else {
            return Err(error(ErrorKind::NotFound));
        };
        parent.modified = SystemTime::now();
        let parent = dir_at_mut(&mut tree.root, &to.parents)?;
        parent.children.insert(to_name.clone(), node);
        parent.modified = SystemTime::now();
        self.0.touched();
        Ok(())
    }

    pub fn hard_link(&self, original: impl AsRef<Path>, link: impl AsRef<Path>) -> io::Result<()> {
        let mut tree = lock(&self.0.tree);
        let original = locate(&tree, original.as_ref())?;
        let source = lookup(&tree, &original);
        // The kernel looks the source up before the target's folders.
        let source = match source {
            Ok(Found::File(f)) => Ok(f.clone()),
            Ok(Found::Dir(_)) => Err(error(ErrorKind::PermissionDenied)),
            Err(e) => return Err(e),
        };
        let link = locate(&tree, link.as_ref())?;
        if lookup(&tree, &link).is_ok() {
            return Err(error(ErrorKind::AlreadyExists));
        }
        let name = link.name.ok_or_else(|| error(ErrorKind::AlreadyExists))?;
        let parent = dir_at_mut(&mut tree.root, &link.parents)?;
        if parent.children.contains_key(&name) {
            return Err(error(ErrorKind::AlreadyExists));
        }
        if link.must_be_dir {
            return Err(error(ErrorKind::NotFound));
        }
        parent.children.insert(name, Node::File(source?));
        parent.modified = SystemTime::now();
        self.0.touched();
        Ok(())
    }

    pub fn read_dir(&self, path: impl AsRef<Path>) -> io::Result<ReadDir> {
        let path = path.as_ref();
        let tree = lock(&self.0.tree);
        let loc = locate(&tree, path)?;
        let Found::Dir(dir) = lookup(&tree, &loc)? else {
            return Err(error(ErrorKind::NotADirectory));
        };
        let entries: Vec<DirEntry> = dir
            .children
            .iter()
            .map(|(name, node)| DirEntry {
                path: path.join(name),
                name: name.clone(),
                metadata: match node {
                    Node::Dir(d) => Metadata::of(&Found::Dir(d)),
                    Node::File(f) => Metadata::of(&Found::File(f)),
                },
            })
            .collect();
        Ok(ReadDir(entries.into_iter()))
    }

    // ---- persistence ----------------------------------------------------------------

    /// Puts `data` at `path` as a read-only file that is never saved, creating the folders
    /// above it.
    pub fn mount(&self, path: impl AsRef<Path>, data: Vec<u8>) -> io::Result<()> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            self.create_dir_all(parent)?;
        }
        self.write(path, [])?;
        let mut tree = lock(&self.0.tree);
        let loc = locate(&tree, path)?;
        if let Found::File(f) = lookup(&tree, &loc)? {
            let mut inode = lock(f);
            inode.data = data;
            inode.mounted = true;
        }
        // The folders made for it are not news.
        let mut parts = String::new();
        for name in &loc.parents {
            parts.push('/');
            parts.push_str(name);
            tree.persisted.insert(parts.clone(), Stamp::Dir);
        }
        Ok(())
    }

    /// Everything that changed since the last call: removals first (deepest first), then
    /// folders and files, parents before children. One call's changes make a consistent
    /// snapshot and belong in one transaction.
    pub fn take_dirty(&self) -> Vec<Change> {
        let mut tree = lock(&self.0.tree);
        let mut now = BTreeMap::new();
        walk(&tree.root, "", &mut now);

        let kind = |stamp: &Stamp| matches!(stamp, Stamp::Dir);
        let mut changes: Vec<Change> = tree
            .persisted
            .iter()
            .rev()
            .filter(|(path, old)| now.get(*path).is_none_or(|(new, _)| kind(new) != kind(old)))
            .map(|(path, _)| Change::Delete {
                path: path.clone().into_bytes(),
            })
            .collect();

        let mut persisted = BTreeMap::new();
        for (path, (stamp, file)) in &now {
            let old = tree.persisted.get(path);
            match file {
                // A mounted file is never saved, and is not removed either.
                Some(f) if lock(f).mounted => {
                    if let Some(old) = old {
                        persisted.insert(path.clone(), *old);
                    }
                    continue;
                }
                Some(f) if old != Some(stamp) => {
                    let inode = lock(f);
                    changes.push(Change::Put {
                        path: path.clone().into_bytes(),
                        data: inode.data.clone(),
                        modified: inode
                            .modified
                            .duration_since(UNIX_EPOCH)
                            .unwrap_or_default(),
                    });
                }
                None if old != Some(stamp) => changes.push(Change::Mkdir {
                    path: path.clone().into_bytes(),
                }),
                _ => {}
            }
            persisted.insert(path.clone(), *stamp);
        }
        tree.persisted = persisted;
        changes
    }

    /// Saving `changes` failed: the next [`take_dirty`](Self::take_dirty) offers them again,
    /// as the tree is by then. A path removed in the meantime is offered as a removal: the
    /// saved copy may still hold an older version of it.
    pub fn unsaved(&self, changes: &[Change]) {
        let mut tree = lock(&self.0.tree);
        for change in changes {
            let (Change::Put { path, .. } | Change::Mkdir { path } | Change::Delete { path }) =
                change;
            // Version 0 is no file's: whatever is there now differs from it.
            tree.persisted
                .insert(String::from_utf8_lossy(path).into_owned(), Stamp::File(0));
        }
        self.0.touched();
    }

    /// Loads a saved tree: the `Put` and `Mkdir` entries of `snapshot`, in any order. What
    /// is loaded is not dirty.
    pub fn restore(&self, snapshot: Vec<Change>) -> io::Result<()> {
        for entry in snapshot {
            let (path, file) = match entry {
                Change::Put {
                    path,
                    data,
                    modified,
                } => (path, Some((data, modified))),
                Change::Mkdir { path } => (path, None),
                Change::Delete { .. } => continue,
            };
            let path =
                PathBuf::from(String::from_utf8(path).map_err(|_| error(ErrorKind::InvalidData))?);
            let folder = match &file {
                Some(_) => path.parent(),
                None => Some(path.as_path()),
            };
            if let Some(folder) = folder {
                self.create_dir_all(folder)?;
            }
            if let Some((data, modified)) = file {
                self.write(&path, data)?;
                let tree = lock(&self.0.tree);
                let loc = locate(&tree, &path)?;
                if let Found::File(f) = lookup(&tree, &loc)? {
                    lock(f).modified = UNIX_EPOCH + modified;
                }
            }
        }
        let mut tree = lock(&self.0.tree);
        let mut now = BTreeMap::new();
        walk(&tree.root, "", &mut now);
        tree.persisted = now
            .into_iter()
            .filter(|(_, (_, f))| !f.as_ref().is_some_and(|f| lock(f).mounted))
            .map(|(path, (stamp, _))| (path, stamp))
            .collect();
        Ok(())
    }
}

/// Every path under `dir` that is saved, sorted by the map.
fn walk(dir: &Dir, prefix: &str, out: &mut BTreeMap<String, (Stamp, Option<FileRef>)>) {
    for (name, node) in &dir.children {
        if prefix.is_empty() && UNSAVED_DIRS.contains(&name.as_str()) {
            continue;
        }
        let path = format!("{prefix}/{name}");
        match node {
            Node::Dir(d) => {
                walk(d, &path, out);
                out.insert(path, (Stamp::Dir, None));
            }
            Node::File(f) => {
                let version = lock(f).version;
                out.insert(path, (Stamp::File(version), Some(f.clone())));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(path: &str, data: &[u8], changes: &[Change]) -> bool {
        changes.iter().any(|c| {
            matches!(c, Change::Put { path: p, data: d, .. } if p == path.as_bytes() && d == data)
        })
    }

    fn delete(path: &str) -> Change {
        Change::Delete {
            path: path.as_bytes().to_vec(),
        }
    }

    fn mkdir(path: &str) -> Change {
        Change::Mkdir {
            path: path.as_bytes().to_vec(),
        }
    }

    #[test]
    fn dirty_follows_writes_renames_and_removals() {
        let fs = MemFs::new();
        fs.create_dir_all("/a/b").unwrap();
        fs.write("/a/b/f", "one").unwrap();
        let changes = fs.take_dirty();
        assert_eq!(changes[..2], [mkdir("/a"), mkdir("/a/b")]);
        assert!(put("/a/b/f", b"one", &changes));
        assert!(fs.take_dirty().is_empty());

        fs.rename("/a/b", "/a/c").unwrap();
        let changes = fs.take_dirty();
        assert_eq!(changes[..2], [delete("/a/b/f"), delete("/a/b")]);
        assert!(put("/a/c/f", b"one", &changes));

        fs.remove_dir_all("/a").unwrap();
        assert_eq!(
            fs.take_dirty(),
            [delete("/a/c/f"), delete("/a/c"), delete("/a")]
        );
    }

    #[test]
    fn a_file_made_and_removed_between_two_saves_is_never_seen() {
        let fs = MemFs::new();
        fs.write("/journal", "x").unwrap();
        fs.remove_file("/journal").unwrap();
        assert!(fs.take_dirty().is_empty());
    }

    #[test]
    fn a_write_through_an_open_handle_and_a_hard_link_dirties_both_names() {
        let fs = MemFs::new();
        fs.write("/f", "one").unwrap();
        fs.hard_link("/f", "/g").unwrap();
        fs.take_dirty();
        let mut f = fs.open("/f", OpenOptions::new().append(true)).unwrap();
        f.write_all(b"!").unwrap();
        let changes = fs.take_dirty();
        assert!(put("/f", b"one!", &changes));
        assert!(put("/g", b"one!", &changes));
    }

    #[test]
    fn mounted_files_and_scratch_files_are_never_saved() {
        let fs = MemFs::new();
        fs.mount("/app/default.sf2", vec![1, 2, 3]).unwrap();
        fs.create_dir("/tmp").unwrap();
        fs.write("/tmp/scratch", "x").unwrap();
        fs.create_dir("/inbox").unwrap();
        fs.write("/inbox/picked.mid", "x").unwrap();
        assert!(fs.take_dirty().is_empty());
        assert_eq!(fs.read("/app/default.sf2").unwrap(), [1, 2, 3]);
        assert_eq!(
            fs.write("/app/default.sf2", "x").unwrap_err().kind(),
            ErrorKind::PermissionDenied
        );
    }

    #[test]
    fn a_restored_tree_is_the_saved_one_and_not_dirty() {
        let fs = MemFs::new();
        fs.create_dir_all("/a/empty").unwrap();
        fs.write("/a/f", "data").unwrap();
        let modified = fs.metadata("/a/f").unwrap().modified().unwrap();
        let saved = fs.take_dirty();

        let back = MemFs::new();
        back.restore(saved).unwrap();
        assert!(back.is_dir("/a/empty"));
        assert_eq!(back.read("/a/f").unwrap(), b"data");
        assert_eq!(back.metadata("/a/f").unwrap().modified().unwrap(), modified);
        assert!(back.take_dirty().is_empty());
    }

    #[test]
    fn a_failed_save_is_offered_again() {
        let fs = MemFs::new();
        fs.write("/old", "1").unwrap();
        fs.take_dirty();
        fs.remove_file("/old").unwrap();
        fs.write("/new", "2").unwrap();
        let first = fs.take_dirty();
        fs.unsaved(&first);
        assert_eq!(fs.take_dirty(), first);
    }

    #[test]
    fn a_file_removed_while_its_save_was_failing_is_removed_from_the_saved_copy() {
        let fs = MemFs::new();
        fs.write("/f", "one").unwrap();
        fs.take_dirty();
        fs.write("/f", "two").unwrap();
        fs.create_dir("/d").unwrap();
        let failed = fs.take_dirty();
        fs.remove_file("/f").unwrap();
        fs.remove_dir("/d").unwrap();
        fs.unsaved(&failed);
        assert_eq!(fs.take_dirty(), [delete("/f"), delete("/d")]);
        assert!(fs.take_dirty().is_empty());
    }

    #[test]
    fn the_generation_moves_with_every_change() {
        let fs = MemFs::new();
        let mut last = fs.generation();
        let mut moved = |fs: &MemFs| {
            let now = fs.generation();
            let moved = now != last;
            last = now;
            moved
        };
        fs.create_dir("/d").unwrap();
        assert!(moved(&fs));
        fs.write("/d/f", "x").unwrap();
        assert!(moved(&fs));
        fs.read("/d/f").unwrap();
        assert!(!moved(&fs));
        fs.remove_file("/d/f").unwrap();
        assert!(moved(&fs));
    }
}
