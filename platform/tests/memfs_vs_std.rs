//! The same random script of file operations run against `std::fs` (in a temporary
//! folder) and against `memfs`, comparing every result and the trees left behind.
//! Unix only: `memfs` follows Unix.
#![cfg(unix)]
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::{
    io::{self, Read, Seek, SeekFrom, Write},
    path::{Path, PathBuf},
};

use platform::memfs::{self, MemFs};

/// SplitMix64: fixed seeds, the same script every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }

    fn flag(&mut self) -> bool {
        self.below(2) == 0
    }

    /// A relative path of one to three names, now and then with `..` or a trailing `/`.
    fn path(&mut self) -> String {
        let depth = 1 + self.below(3);
        let mut path = String::new();
        for i in 0..depth {
            if i > 0 {
                path.push('/');
                if self.below(20) == 0 {
                    path.push_str("../");
                }
            }
            path.push_str(["a", "b", "c"][self.below(3) as usize]);
        }
        if self.below(15) == 0 {
            path.push('/');
        }
        path
    }

    fn data(&mut self) -> Vec<u8> {
        let len = self.below(12) as usize;
        (0..len).map(|_| b'a' + self.below(26) as u8).collect()
    }
}

fn outcome<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(v) => format!("ok {v:?}"),
        Err(e) => format!("err {:?}", e.kind()),
    }
}

/// Only that it failed: `std` reports a bad descriptor with no stable kind.
fn handle_outcome<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(v) => format!("ok {v:?}"),
        Err(_) => "err".to_string(),
    }
}

struct Real {
    root: PathBuf,
}

impl Real {
    fn at(&self, path: &str) -> PathBuf {
        PathBuf::from(format!("{}/{path}", self.root.display()))
    }
}

fn kind_and_len(dir: bool, len: u64) -> (bool, u64) {
    (dir, if dir { 0 } else { len })
}

fn real_tree(root: &Path, prefix: &str, out: &mut Vec<String>) {
    let mut entries: Vec<_> = std::fs::read_dir(root)
        .unwrap()
        .map(|e| e.unwrap())
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let name = format!("{prefix}/{}", e.file_name().to_string_lossy());
        if e.file_type().unwrap().is_dir() {
            out.push(format!("{name}/"));
            real_tree(&e.path(), &name, out);
        } else {
            out.push(format!("{name}={:?}", std::fs::read(e.path()).unwrap()));
        }
    }
}

fn mem_tree(fs: &MemFs, dir: &str, prefix: &str, out: &mut Vec<String>) {
    for e in fs.read_dir(dir).unwrap() {
        let e = e.unwrap();
        let name = format!("{prefix}/{}", e.file_name().to_string_lossy());
        if e.file_type().unwrap().is_dir() {
            out.push(format!("{name}/"));
            mem_tree(
                fs,
                &format!("{dir}/{}", e.file_name().to_string_lossy()),
                &name,
                out,
            );
        } else {
            out.push(format!("{name}={:?}", fs.read(e.path()).unwrap()));
        }
    }
}

fn run(seed: u64, steps: usize) {
    let temp = tempfile::tempdir().unwrap();
    let real = Real {
        root: temp.path().canonicalize().unwrap(),
    };
    let fs = MemFs::new();
    fs.create_dir("/root").unwrap();
    let mem = |p: &str| format!("/root/{p}");
    let mut rng = Rng(seed);
    let mut handles: Vec<(std::fs::File, memfs::File)> = Vec::new();
    let mut log: Vec<String> = Vec::new();

    for step in 0..steps {
        let op = rng.below(22);
        let (p, q) = (rng.path(), rng.path());
        let data = rng.data();
        let (a, b, what) = match op {
            0 => (
                outcome(std::fs::create_dir(real.at(&p))),
                outcome(fs.create_dir(mem(&p))),
                format!("create_dir {p}"),
            ),
            1 => (
                outcome(std::fs::create_dir_all(real.at(&p))),
                outcome(fs.create_dir_all(mem(&p))),
                format!("create_dir_all {p}"),
            ),
            2 | 3 => (
                outcome(std::fs::write(real.at(&p), &data)),
                outcome(fs.write(mem(&p), &data)),
                format!("write {p}"),
            ),
            4 => (
                outcome(std::fs::read(real.at(&p))),
                outcome(fs.read(mem(&p))),
                format!("read {p}"),
            ),
            5 => (
                outcome(std::fs::remove_file(real.at(&p))),
                outcome(fs.remove_file(mem(&p))),
                format!("remove_file {p}"),
            ),
            6 => (
                outcome(std::fs::remove_dir(real.at(&p))),
                outcome(fs.remove_dir(mem(&p))),
                format!("remove_dir {p}"),
            ),
            7 => (
                outcome(std::fs::remove_dir_all(real.at(&p))),
                outcome(fs.remove_dir_all(mem(&p))),
                format!("remove_dir_all {p}"),
            ),
            8 | 9 => (
                outcome(std::fs::rename(real.at(&p), real.at(&q))),
                outcome(fs.rename(mem(&p), mem(&q))),
                format!("rename {p} {q}"),
            ),
            10 => (
                outcome(std::fs::copy(real.at(&p), real.at(&q))),
                outcome(fs.copy(mem(&p), mem(&q))),
                format!("copy {p} {q}"),
            ),
            11 => (
                outcome(std::fs::hard_link(real.at(&p), real.at(&q))),
                outcome(fs.hard_link(mem(&p), mem(&q))),
                format!("hard_link {p} {q}"),
            ),
            12 => (
                outcome(std::fs::metadata(real.at(&p)).map(|m| kind_and_len(m.is_dir(), m.len()))),
                outcome(
                    fs.metadata(mem(&p))
                        .map(|m| kind_and_len(m.is_dir(), m.len())),
                ),
                format!("metadata {p}"),
            ),
            13 => (
                outcome(std::fs::read_dir(real.at(&p)).map(|d| {
                    let mut names: Vec<_> = d.map(|e| e.unwrap().file_name()).collect();
                    names.sort();
                    names
                })),
                outcome(
                    fs.read_dir(mem(&p))
                        .map(|d| d.map(|e| e.unwrap().file_name()).collect::<Vec<_>>()),
                ),
                format!("read_dir {p}"),
            ),
            14 => (
                outcome(
                    std::fs::canonicalize(real.at(&p))
                        .map(|c| c.strip_prefix(&real.root).unwrap().to_path_buf()),
                ),
                outcome(
                    fs.canonicalize(mem(&p))
                        .map(|c| c.strip_prefix("/root").unwrap().to_path_buf()),
                ),
                format!("canonicalize {p}"),
            ),
            15 | 16 => {
                let [read, write, append, truncate, create, create_new] =
                    std::array::from_fn(|_| rng.below(3) == 0);
                let read = read || rng.flag();
                let mut r = std::fs::OpenOptions::new();
                r.read(read)
                    .write(write)
                    .append(append)
                    .truncate(truncate)
                    .create(create)
                    .create_new(create_new);
                let mut m = memfs::OpenOptions::new();
                m.read(read)
                    .write(write)
                    .append(append)
                    .truncate(truncate)
                    .create(create)
                    .create_new(create_new);
                let what = format!(
                    "open {p} r{read} w{write} a{append} t{truncate} c{create} n{create_new}"
                );
                match (r.open(real.at(&p)), fs.open(mem(&p), &m)) {
                    (Ok(x), Ok(y)) => {
                        handles.push((x, y));
                        if handles.len() > 4 {
                            handles.remove(0);
                        }
                        ("ok".into(), "ok".into(), what)
                    }
                    (x, y) => (outcome(x.map(drop)), outcome(y.map(drop)), what),
                }
            }
            17..=21 if handles.is_empty() => continue,
            op => {
                let i = rng.below(handles.len() as u64) as usize;
                let (x, y) = &mut handles[i];
                match op {
                    17 => (
                        handle_outcome(x.write_all(&data)),
                        handle_outcome(y.write_all(&data)),
                        format!("handle {i} write"),
                    ),
                    18 => {
                        let mut a = vec![0; 8];
                        let mut b = vec![0; 8];
                        (
                            handle_outcome(x.read(&mut a).map(|n| a[..n].to_vec())),
                            handle_outcome(y.read(&mut b).map(|n| b[..n].to_vec())),
                            format!("handle {i} read"),
                        )
                    }
                    // Seeking in a folder depends on the file system underneath.
                    19 if x.metadata().unwrap().is_dir() => continue,
                    19 => {
                        let n = rng.below(30) as i64 - 10;
                        let to = match rng.below(3) {
                            0 => SeekFrom::Start(n.unsigned_abs()),
                            1 => SeekFrom::Current(n),
                            _ => SeekFrom::End(n),
                        };
                        (
                            outcome(x.seek(to)),
                            outcome(y.seek(to)),
                            format!("handle {i} seek {to:?}"),
                        )
                    }
                    20 => {
                        let len = rng.below(20);
                        (
                            handle_outcome(x.set_len(len)),
                            handle_outcome(y.set_len(len)),
                            format!("handle {i} set_len {len}"),
                        )
                    }
                    _ => (
                        outcome(x.metadata().map(|m| kind_and_len(m.is_dir(), m.len()))),
                        outcome(y.metadata().map(|m| kind_and_len(m.is_dir(), m.len()))),
                        format!("handle {i} metadata"),
                    ),
                }
            }
        };
        log.push(format!("{what} -> {a}"));
        assert_eq!(
            b,
            a,
            "memfs differs from std at seed {seed}, step {step}: {what}\nlast steps:\n{}",
            log[log.len().saturating_sub(15)..].join("\n")
        );
        if step % 25 == 24 || step + 1 == steps {
            let (mut want, mut got) = (Vec::new(), Vec::new());
            real_tree(&real.root, "", &mut want);
            mem_tree(&fs, "/root", "", &mut got);
            assert_eq!(got, want, "trees differ at seed {seed}, step {step}");
        }
    }
}

#[test]
fn memfs_behaves_like_std() {
    for seed in 0..400 {
        run(seed, 600);
    }
}

#[test]
fn modification_times_move_on_writes_only() {
    let fs = MemFs::new();
    fs.write("/f", "1").unwrap();
    let first = fs.metadata("/f").unwrap().modified().unwrap();
    std::thread::sleep(std::time::Duration::from_millis(5));
    fs.read("/f").unwrap();
    fs.rename("/f", "/g").unwrap();
    assert_eq!(fs.metadata("/g").unwrap().modified().unwrap(), first);
    fs.write("/g", "2").unwrap();
    assert!(fs.metadata("/g").unwrap().modified().unwrap() > first);
}
