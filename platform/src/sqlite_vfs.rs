//! A SQLite file system over [`memfs`](crate::memfs), so that databases are ordinary
//! files there: they can be copied, renamed, removed, probed and saved like any other.
//!
//! Compiled for the browser and for the native tests of this crate.
//!
//! No shared memory is offered, so WAL is not available: `PRAGMA journal_mode = WAL`
//! leaves the rollback journal in place without an error. A database that a desktop left
//! in WAL mode says so in its header: it is read as a rollback journal one, which it is
//! once its log has been folded in, and the next write records that.

use std::{
    collections::HashMap,
    ffi::{CStr, CString, c_char, c_int, c_void},
    io::{ErrorKind, Read, Seek, SeekFrom, Write},
    path::PathBuf,
    sync::{Mutex, MutexGuard},
};

use rusqlite::ffi;

use crate::{
    memfs::{File, MemFs, OpenOptions},
    time::{SystemTime, UNIX_EPOCH},
};

const MAX_PATH: c_int = 512;
const SECTOR: c_int = 4096;

/// Who holds what on one file, as SQLite's own Unix layer keeps it.
#[derive(Debug, Default, Clone, Copy)]
struct Locks {
    shared: u32,
    reserved: bool,
    pending: bool,
    exclusive: bool,
}

struct Vfs {
    fs: MemFs,
    locks: Mutex<HashMap<usize, Locks>>,
    random: Mutex<u64>,
}

struct Open {
    vfs: &'static Vfs,
    file: File,
    /// Removed on close.
    delete: Option<PathBuf>,
    /// The log beside a main database file.
    wal: Option<PathBuf>,
    level: c_int,
}

/// What SQLite allocates for each open file.
#[repr(C)]
struct Handle {
    base: ffi::sqlite3_file,
    open: *mut Open,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}

/// Registers a file system named `name` that keeps its files in `fs`. Registrations last
/// as long as the program.
pub fn register(fs: &MemFs, name: &'static CStr, make_default: bool) -> Result<(), c_int> {
    let data: &'static Vfs = Box::leak(Box::new(Vfs {
        fs: fs.clone(),
        locks: Mutex::default(),
        random: Mutex::new(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(1, |d| d.as_nanos() as u64),
        ),
    }));
    // SAFETY: a zeroed `sqlite3_vfs` is valid (all its methods are optional pointers),
    // and both it and what it points to are leaked.
    unsafe {
        let mut vfs: Box<ffi::sqlite3_vfs> = Box::new(std::mem::zeroed());
        vfs.iVersion = 2;
        vfs.szOsFile = std::mem::size_of::<Handle>() as c_int;
        vfs.mxPathname = MAX_PATH;
        vfs.zName = name.as_ptr();
        vfs.pAppData = std::ptr::from_ref(data).cast_mut().cast();
        vfs.xOpen = Some(x_open);
        vfs.xDelete = Some(x_delete);
        vfs.xAccess = Some(x_access);
        vfs.xFullPathname = Some(x_full_pathname);
        vfs.xRandomness = Some(x_randomness);
        vfs.xSleep = Some(x_sleep);
        vfs.xCurrentTime = Some(x_current_time);
        vfs.xCurrentTimeInt64 = Some(x_current_time_int64);
        vfs.xGetLastError = Some(x_get_last_error);
        match ffi::sqlite3_vfs_register(Box::leak(vfs), c_int::from(make_default)) {
            ffi::SQLITE_OK => Ok(()),
            code => Err(code),
        }
    }
}

static METHODS: ffi::sqlite3_io_methods = ffi::sqlite3_io_methods {
    iVersion: 1,
    xClose: Some(x_close),
    xRead: Some(x_read),
    xWrite: Some(x_write),
    xTruncate: Some(x_truncate),
    xSync: Some(x_sync),
    xFileSize: Some(x_file_size),
    xLock: Some(x_lock),
    xUnlock: Some(x_unlock),
    xCheckReservedLock: Some(x_check_reserved_lock),
    xFileControl: Some(x_file_control),
    xSectorSize: Some(x_sector_size),
    xDeviceCharacteristics: Some(x_device_characteristics),
    xShmMap: None,
    xShmLock: None,
    xShmBarrier: None,
    xShmUnmap: None,
    xFetch: None,
    xUnfetch: None,
};

unsafe fn vfs_data(vfs: *mut ffi::sqlite3_vfs) -> &'static Vfs {
    // SAFETY: `pAppData` is the leaked `Vfs` set by `register`.
    unsafe { &*(*vfs).pAppData.cast::<Vfs>() }
}

unsafe fn open_file<'a>(file: *mut ffi::sqlite3_file) -> &'a mut Open {
    // SAFETY: SQLite only calls the methods of a file that `x_open` filled in, until
    // `x_close`, and never from two places at once for one file.
    unsafe { &mut *(*file.cast::<Handle>()).open }
}

unsafe fn path_of(name: *const c_char) -> Option<PathBuf> {
    // SAFETY: SQLite passes NUL-terminated names.
    let name = unsafe { CStr::from_ptr(name) }.to_str().ok()?;
    Some(PathBuf::from(name))
}

unsafe extern "C" fn x_open(
    vfs: *mut ffi::sqlite3_vfs,
    name: *const c_char,
    file: *mut ffi::sqlite3_file,
    flags: c_int,
    out_flags: *mut c_int,
) -> c_int {
    // SAFETY: `file` points to `szOsFile` bytes; a null `pMethods` tells SQLite not to
    // close it if we fail.
    unsafe {
        (*file).pMethods = std::ptr::null();
        let vfs = vfs_data(vfs);
        let (opened, delete, wal) = if name.is_null() {
            (vfs.fs.anonymous(), None, None)
        } else {
            let Some(path) = path_of(name) else {
                return ffi::SQLITE_CANTOPEN;
            };
            let write = flags & ffi::SQLITE_OPEN_READWRITE != 0;
            let mut options = OpenOptions::new();
            options
                .read(true)
                .write(write)
                .create(write && flags & ffi::SQLITE_OPEN_CREATE != 0)
                .create_new(write && flags & ffi::SQLITE_OPEN_EXCLUSIVE != 0);
            let opened = match vfs.fs.open(&path, &options) {
                Ok(f) if f.metadata().is_ok_and(|m| m.is_file()) => f,
                _ => return ffi::SQLITE_CANTOPEN,
            };
            let wal = (flags & ffi::SQLITE_OPEN_MAIN_DB != 0).then(|| {
                let mut wal = path.clone().into_os_string();
                wal.push("-wal");
                PathBuf::from(wal)
            });
            let delete = (flags & ffi::SQLITE_OPEN_DELETEONCLOSE != 0).then_some(path);
            (opened, delete, wal)
        };
        let open = Box::new(Open {
            vfs,
            file: opened,
            delete,
            wal,
            level: ffi::SQLITE_LOCK_NONE,
        });
        let handle = file.cast::<Handle>();
        (*handle).open = Box::into_raw(open);
        (*handle).base.pMethods = &METHODS;
        if !out_flags.is_null() {
            *out_flags = flags;
        }
        ffi::SQLITE_OK
    }
}

unsafe extern "C" fn x_close(file: *mut ffi::sqlite3_file) -> c_int {
    // SAFETY: the box made by `x_open`, given back once.
    unsafe {
        x_unlock(file, ffi::SQLITE_LOCK_NONE);
        let open = Box::from_raw((*file.cast::<Handle>()).open);
        if let Some(path) = &open.delete {
            let _ = open.vfs.fs.remove_file(path);
        }
    }
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_read(
    file: *mut ffi::sqlite3_file,
    buffer: *mut c_void,
    amount: c_int,
    offset: ffi::sqlite3_int64,
) -> c_int {
    // SAFETY: `buffer` holds `amount` bytes.
    let (open, buffer) = unsafe {
        (
            open_file(file),
            std::slice::from_raw_parts_mut(buffer.cast::<u8>(), amount as usize),
        )
    };
    let mut filled = 0;
    let result = open
        .file
        .seek(SeekFrom::Start(offset as u64))
        .and_then(|_| {
            while filled < buffer.len() {
                match open.file.read(&mut buffer[filled..])? {
                    0 => break,
                    n => filled += n,
                }
            }
            Ok(())
        });
    if result.is_err() {
        return ffi::SQLITE_IOERR_READ;
    }
    leave_wal_mode(open, offset, &mut buffer[..filled]);
    if filled < buffer.len() {
        buffer[filled..].fill(0);
        return ffi::SQLITE_IOERR_SHORT_READ;
    }
    ffi::SQLITE_OK
}

/// The header's write and read versions: 2 asks for WAL, which this file system cannot do.
/// A log with anything in it holds changes the file does not have: then say nothing else,
/// and let SQLite fail rather than lose them.
fn leave_wal_mode(open: &Open, offset: ffi::sqlite3_int64, read: &mut [u8]) {
    let Some(wal) = &open.wal else { return };
    let versions = (18..20).filter_map(|at| usize::try_from(at - offset).ok());
    let asks_for_wal = versions.clone().any(|i| read.get(i) == Some(&2));
    if !asks_for_wal || open.vfs.fs.metadata(wal).is_ok_and(|m| m.len() > 0) {
        return;
    }
    for i in versions {
        if let Some(byte @ 2) = read.get_mut(i) {
            *byte = 1;
        }
    }
}

unsafe extern "C" fn x_write(
    file: *mut ffi::sqlite3_file,
    buffer: *const c_void,
    amount: c_int,
    offset: ffi::sqlite3_int64,
) -> c_int {
    // SAFETY: `buffer` holds `amount` bytes.
    let (open, buffer) = unsafe {
        (
            open_file(file),
            std::slice::from_raw_parts(buffer.cast::<u8>(), amount as usize),
        )
    };
    let result = open
        .file
        .seek(SeekFrom::Start(offset as u64))
        .and_then(|_| open.file.write_all(buffer));
    match result {
        Ok(()) => ffi::SQLITE_OK,
        Err(e) if e.kind() == ErrorKind::FileTooLarge => ffi::SQLITE_FULL,
        Err(_) => ffi::SQLITE_IOERR_WRITE,
    }
}

unsafe extern "C" fn x_truncate(file: *mut ffi::sqlite3_file, size: ffi::sqlite3_int64) -> c_int {
    // SAFETY: see `open_file`.
    match unsafe { open_file(file) }.file.set_len(size as u64) {
        Ok(()) => ffi::SQLITE_OK,
        Err(_) => ffi::SQLITE_IOERR_TRUNCATE,
    }
}

unsafe extern "C" fn x_sync(_file: *mut ffi::sqlite3_file, _flags: c_int) -> c_int {
    // Saving happens between transactions, from `MemFs::take_dirty`.
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_file_size(
    file: *mut ffi::sqlite3_file,
    size: *mut ffi::sqlite3_int64,
) -> c_int {
    // SAFETY: `size` is SQLite's out parameter.
    unsafe {
        match open_file(file).file.metadata() {
            Ok(m) => {
                *size = m.len() as ffi::sqlite3_int64;
                ffi::SQLITE_OK
            }
            Err(_) => ffi::SQLITE_IOERR_FSTAT,
        }
    }
}

unsafe extern "C" fn x_lock(file: *mut ffi::sqlite3_file, level: c_int) -> c_int {
    // SAFETY: see `open_file`.
    let open = unsafe { open_file(file) };
    if level <= open.level {
        return ffi::SQLITE_OK;
    }
    let mut all = lock(&open.vfs.locks);
    let locks = all.entry(open.file.identity()).or_default();
    match level {
        ffi::SQLITE_LOCK_SHARED => {
            if locks.pending || locks.exclusive {
                return ffi::SQLITE_BUSY;
            }
            locks.shared += 1;
        }
        ffi::SQLITE_LOCK_RESERVED => {
            if locks.reserved || locks.pending || locks.exclusive {
                return ffi::SQLITE_BUSY;
            }
            locks.reserved = true;
        }
        _ => {
            if open.level < ffi::SQLITE_LOCK_PENDING {
                let other_writer = locks.pending
                    || locks.exclusive
                    || (locks.reserved && open.level < ffi::SQLITE_LOCK_RESERVED);
                if other_writer {
                    return ffi::SQLITE_BUSY;
                }
                locks.pending = true;
                open.level = ffi::SQLITE_LOCK_PENDING;
            }
            // Readers other than us must leave first; no new one can come meanwhile.
            if locks.shared > 1 {
                return ffi::SQLITE_BUSY;
            }
            locks.exclusive = true;
        }
    }
    open.level = level;
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_unlock(file: *mut ffi::sqlite3_file, level: c_int) -> c_int {
    // SAFETY: see `open_file`.
    let open = unsafe { open_file(file) };
    if level >= open.level {
        return ffi::SQLITE_OK;
    }
    let key = open.file.identity();
    let mut all = lock(&open.vfs.locks);
    let locks = all.entry(key).or_default();
    if open.level > ffi::SQLITE_LOCK_SHARED {
        // Only one handle at a time gets past SHARED, and it is this one.
        locks.reserved = false;
        locks.pending = false;
        locks.exclusive = false;
    }
    if level == ffi::SQLITE_LOCK_NONE {
        locks.shared = locks.shared.saturating_sub(1);
        if locks.shared == 0 && !locks.reserved && !locks.pending && !locks.exclusive {
            all.remove(&key);
        }
    }
    open.level = level;
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_check_reserved_lock(file: *mut ffi::sqlite3_file, out: *mut c_int) -> c_int {
    // SAFETY: `out` is SQLite's out parameter.
    unsafe {
        let open = open_file(file);
        let held = lock(&open.vfs.locks)
            .get(&open.file.identity())
            .is_some_and(|l| l.reserved || l.pending || l.exclusive);
        *out = c_int::from(held);
    }
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_file_control(
    _file: *mut ffi::sqlite3_file,
    _op: c_int,
    _arg: *mut c_void,
) -> c_int {
    ffi::SQLITE_NOTFOUND
}

unsafe extern "C" fn x_sector_size(_file: *mut ffi::sqlite3_file) -> c_int {
    SECTOR
}

unsafe extern "C" fn x_device_characteristics(_file: *mut ffi::sqlite3_file) -> c_int {
    0
}

unsafe extern "C" fn x_delete(
    vfs: *mut ffi::sqlite3_vfs,
    name: *const c_char,
    _sync_dir: c_int,
) -> c_int {
    // SAFETY: SQLite passes our vfs and a name.
    let (vfs, path) = unsafe { (vfs_data(vfs), path_of(name)) };
    let Some(path) = path else {
        return ffi::SQLITE_IOERR_DELETE;
    };
    match vfs.fs.remove_file(path) {
        Ok(()) => ffi::SQLITE_OK,
        Err(e) if e.kind() == ErrorKind::NotFound => ffi::SQLITE_IOERR_DELETE_NOENT,
        Err(_) => ffi::SQLITE_IOERR_DELETE,
    }
}

unsafe extern "C" fn x_access(
    vfs: *mut ffi::sqlite3_vfs,
    name: *const c_char,
    _flags: c_int,
    out: *mut c_int,
) -> c_int {
    // SAFETY: SQLite passes our vfs, a name and an out parameter.
    unsafe {
        let exists = path_of(name).is_some_and(|p| vfs_data(vfs).fs.exists(p));
        *out = c_int::from(exists);
    }
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_full_pathname(
    _vfs: *mut ffi::sqlite3_vfs,
    name: *const c_char,
    size: c_int,
    out: *mut c_char,
) -> c_int {
    // SAFETY: `name` is NUL-terminated and `out` holds `size` bytes.
    unsafe {
        let name = CStr::from_ptr(name).to_bytes();
        let mut full = Vec::with_capacity(name.len() + 1);
        if name.first() != Some(&b'/') {
            full.push(b'/');
        }
        full.extend_from_slice(name);
        let Ok(full) = CString::new(full) else {
            return ffi::SQLITE_CANTOPEN;
        };
        let bytes = full.as_bytes_with_nul();
        if bytes.len() > size as usize {
            return ffi::SQLITE_CANTOPEN;
        }
        std::ptr::copy_nonoverlapping(bytes.as_ptr().cast(), out, bytes.len());
    }
    ffi::SQLITE_OK
}

/// Names of temporary files and journal checks: nothing secret hangs on it.
unsafe extern "C" fn x_randomness(
    vfs: *mut ffi::sqlite3_vfs,
    size: c_int,
    out: *mut c_char,
) -> c_int {
    // SAFETY: `out` holds `size` bytes.
    let (vfs, out) = unsafe {
        (
            vfs_data(vfs),
            std::slice::from_raw_parts_mut(out.cast::<u8>(), size as usize),
        )
    };
    let mut state = lock(&vfs.random);
    for byte in out {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        *byte = (z ^ (z >> 31)) as u8;
    }
    size
}

unsafe extern "C" fn x_sleep(_vfs: *mut ffi::sqlite3_vfs, microseconds: c_int) -> c_int {
    // One thread: whoever holds a lock cannot let go while we wait, so do not wait.
    // Reporting the time as slept makes a busy timeout run out at once.
    microseconds
}

/// Milliseconds since the Julian epoch.
fn julian_ms() -> i64 {
    let unix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    unix + 210_866_760_000_000
}

unsafe extern "C" fn x_current_time(_vfs: *mut ffi::sqlite3_vfs, out: *mut f64) -> c_int {
    // SAFETY: SQLite's out parameter.
    unsafe { *out = julian_ms() as f64 / 86_400_000.0 };
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_current_time_int64(
    _vfs: *mut ffi::sqlite3_vfs,
    out: *mut ffi::sqlite3_int64,
) -> c_int {
    // SAFETY: SQLite's out parameter.
    unsafe { *out = julian_ms() };
    ffi::SQLITE_OK
}

unsafe extern "C" fn x_get_last_error(
    _vfs: *mut ffi::sqlite3_vfs,
    _size: c_int,
    _out: *mut c_char,
) -> c_int {
    0
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::{Connection, OpenFlags};
    use std::sync::Once;

    const NAME: &CStr = c"memfs-test";

    fn fs() -> MemFs {
        static ONCE: Once = Once::new();
        let fs = crate::memfs::global();
        ONCE.call_once(|| register(fs, NAME, false).unwrap());
        fs.clone()
    }

    fn open(path: &str) -> Connection {
        Connection::open_with_flags_and_vfs(path, OpenFlags::default(), NAME).unwrap()
    }

    fn count(db: &Connection) -> i64 {
        db.query_row("SELECT count(*) FROM t", [], |r| r.get(0))
            .unwrap()
    }

    fn folder(name: &str) -> String {
        let dir = format!("/vfs/{name}");
        fs().create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_database_is_an_ordinary_file() {
        let dir = folder("ordinary");
        let path = format!("{dir}/a.db");
        let db = open(&path);
        db.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1), (2);")
            .unwrap();
        drop(db);
        let fs = fs();
        assert!(fs.read(&path).unwrap().starts_with(b"SQLite format 3\0"));
        // No journal is left behind.
        assert_eq!(fs.read_dir(&dir).unwrap().count(), 1);

        let copy = format!("{dir}/b.db");
        fs.copy(&path, &copy).unwrap();
        fs.rename(&path, format!("{dir}/c.db")).unwrap();
        assert_eq!(count(&open(&copy)), 2);
        assert_eq!(count(&open(&format!("{dir}/c.db"))), 2);
        let missing =
            Connection::open_with_flags_and_vfs(&path, OpenFlags::SQLITE_OPEN_READ_ONLY, NAME);
        assert!(missing.is_err());
        assert!(!fs.exists(&path));
    }

    #[test]
    fn wal_degrades_to_the_rollback_journal() {
        let db = open(&format!("{}/a.db", folder("wal")));
        db.pragma_update(None, "journal_mode", "WAL").unwrap();
        let mode: String = db
            .pragma_query_value(None, "journal_mode", |r| r.get(0))
            .unwrap();
        assert_eq!(mode, "delete");
        db.execute_batch("CREATE TABLE t(x)").unwrap();
    }

    /// A database as a desktop leaves it: in WAL mode, its log folded in and removed.
    fn desktop_database() -> Vec<u8> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("desktop.db");
        let db = Connection::open(&path).unwrap();
        db.pragma_update(None, "journal_mode", "WAL").unwrap();
        db.execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (1), (2);")
            .unwrap();
        drop(db);
        std::fs::read(path).unwrap()
    }

    #[test]
    fn a_database_from_a_desktop_in_wal_mode_opens() {
        let bytes = desktop_database();
        assert_eq!(bytes[18..20], [2, 2]);
        let dir = folder("from-desktop");
        let (path, read_only) = (format!("{dir}/a.db"), format!("{dir}/b.db"));
        fs().write(&path, &bytes).unwrap();
        fs().write(&read_only, &bytes).unwrap();

        let db = open(&path);
        db.pragma_update(None, "journal_mode", "WAL").unwrap();
        assert_eq!(count(&db), 2);
        db.execute_batch("INSERT INTO t VALUES (3)").unwrap();
        drop(db);
        assert_eq!(fs().read(&path).unwrap()[18..20], [1, 1]);
        assert_eq!(count(&open(&path)), 3);

        let flags = OpenFlags::SQLITE_OPEN_READ_ONLY;
        let db = Connection::open_with_flags_and_vfs(&read_only, flags, NAME).unwrap();
        assert_eq!(count(&db), 2);
        assert_eq!(fs().read(&read_only).unwrap(), bytes);
    }

    #[test]
    fn a_database_with_changes_left_in_its_log_is_not_opened_without_them() {
        let path = format!("{}/a.db", folder("left-in-wal"));
        fs().write(&path, desktop_database()).unwrap();
        fs().write(format!("{path}-wal"), b"not folded in").unwrap();
        let db = open(&path);
        assert!(
            db.query_row("SELECT count(*) FROM t", [], |_| Ok(()))
                .is_err()
        );
    }

    #[test]
    fn a_rolled_back_transaction_and_a_vacuum_keep_the_data() {
        let dir = folder("rollback");
        let db = open(&format!("{dir}/a.db"));
        db.execute_batch("CREATE TABLE t(x)").unwrap();
        let fill = "WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n \
                    WHERE i < 2000) INSERT INTO t SELECT randomblob(500) FROM n";
        db.execute_batch(fill).unwrap();
        // A small cache makes the journal and the database reach the files mid-way.
        db.pragma_update(None, "cache_size", 5).unwrap();
        db.execute_batch("BEGIN; DELETE FROM t; ROLLBACK").unwrap();
        assert_eq!(count(&db), 2000);
        db.execute_batch("DELETE FROM t WHERE rowid > 10; VACUUM")
            .unwrap();
        assert_eq!(count(&db), 10);
        let check: String = db
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))
            .unwrap();
        assert_eq!(check, "ok");
        assert_eq!(fs().read_dir(&dir).unwrap().count(), 1);
    }

    #[test]
    fn two_connections_take_turns() {
        let path = format!("{}/a.db", folder("locks"));
        let (a, b) = (open(&path), open(&path));
        a.execute_batch("CREATE TABLE t(x)").unwrap();
        a.execute_batch("BEGIN IMMEDIATE; INSERT INTO t VALUES (1)")
            .unwrap();
        // The other reads what was committed, and cannot write.
        assert_eq!(count(&b), 0);
        assert!(b.execute_batch("INSERT INTO t VALUES (2)").is_err());
        a.execute_batch("COMMIT").unwrap();
        b.execute_batch("INSERT INTO t VALUES (2)").unwrap();
        assert_eq!(count(&a), 2);
        // A reader holds off a commit, not for ever.
        b.execute_batch("BEGIN; SELECT * FROM t").unwrap();
        a.execute_batch("BEGIN; INSERT INTO t VALUES (3)").unwrap();
        assert!(a.execute_batch("COMMIT").is_err());
        b.execute_batch("COMMIT").unwrap();
        a.execute_batch("COMMIT").unwrap();
        assert_eq!(count(&b), 3);
    }

    #[test]
    fn a_busy_timeout_runs_out_instead_of_waiting() {
        let path = format!("{}/a.db", folder("busy"));
        let (a, b) = (open(&path), open(&path));
        a.execute_batch("CREATE TABLE t(x); BEGIN EXCLUSIVE")
            .unwrap();
        b.busy_timeout(std::time::Duration::from_secs(600)).unwrap();
        let started = crate::time::Instant::now();
        assert!(b.execute_batch("INSERT INTO t VALUES (1)").is_err());
        assert!(started.elapsed().as_secs() < 30);
    }

    #[test]
    fn a_temporary_table_and_a_sort_too_big_for_memory_work() {
        let db = open(&format!("{}/a.db", folder("temp")));
        db.execute_batch(
            "PRAGMA temp_store = FILE; PRAGMA cache_size = 5;
             CREATE TEMP TABLE t(x);
             WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 5000)
             INSERT INTO t SELECT randomblob(200) FROM n;",
        )
        .unwrap();
        let mut sorted = db.prepare("SELECT x FROM t ORDER BY x").unwrap();
        assert_eq!(sorted.query_map([], |_| Ok(())).unwrap().count(), 5000);
    }
}
