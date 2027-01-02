//! The build: cargo, `wasm-bindgen`, then the page with names that change with the content,
//! so that a new build is never mixed with a cached old one.

use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

const TARGET: &str = "wasm32-unknown-unknown";

/// What the game expects where, and where it is in the repository.
const BANK: (&str, &str) = ("default.sf2", "/app/default.sf2");
const COURSES: (&str, &str) = ("assets/courses", "/app/share/neothesia/courses");

/// A file the page downloads and hands to the game.
struct Asset {
    url: String,
    size: u64,
    path: String,
}

pub fn build(root: &Path, debug: bool) -> Result<PathBuf, String> {
    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let compiler = crate::clang::environment()?;
    let bindgen = bindgen(root, &cargo)?;
    let profile = if debug { "web-debug" } else { "web" };
    run(Command::new(&cargo)
        .current_dir(root)
        .envs(compiler.iter().map(|(name, value)| (name, value)))
        .args(["build", "--bin", "neothesia", "--target", TARGET])
        .args(["--profile", profile]))
    .map_err(|e| format!("{e}\nIs the target installed? rustup target add {TARGET}"))?;

    let target = env::var_os("CARGO_TARGET_DIR").map_or_else(|| "target".into(), PathBuf::from);
    let target = root.join(target);
    let out = target.join("web");
    let staging = target.join("web.new");
    remove(&staging)?;
    let pkg = staging.join("pkg");
    run(Command::new(&bindgen)
        .args([
            "--target",
            "web",
            "--no-typescript",
            "--out-name",
            "neothesia",
        ])
        .args(["--remove-name-section", "--remove-producers-section"])
        .arg("--out-dir")
        .arg(&pkg)
        .arg(target.join(TARGET).join(profile).join("neothesia.wasm")))?;
    // The synth runs in real time on the audio thread: always optimised.
    run(Command::new(&cargo)
        .current_dir(root)
        .args(["build", "-p", "synth-worklet", "--target", TARGET])
        .args(["--profile", "web-audio"]))?;
    let synth = pkg.join("synth.wasm");
    copy(
        &target.join(TARGET).join("web-audio/synth_worklet.wasm"),
        &synth,
    )?;
    let imports = import_count(&read(&synth)?).ok_or("synth.wasm is not a wasm module")?;
    if imports != 0 {
        return Err(format!(
            "synth.wasm has {imports} imports: a worklet can give it none"
        ));
    }
    if !debug {
        optimise(&pkg.join("neothesia_bg.wasm"))?;
        optimise(&synth)?;
    }
    for name in ["boot.js", "style.css", "synth-worklet.js", "mic-worklet.js"] {
        copy(&root.join("web").join(name), &pkg.join(name))?;
    }

    // The program's own files share one folder named after all of them.
    let mut hash = Hash::default();
    for file in files_under(&pkg)? {
        let name = file.strip_prefix(&pkg).map_err(|e| e.to_string())?;
        hash.add(name.to_string_lossy().as_bytes());
        hash.add(&read(&file)?);
    }
    let app = format!("app-{}", hash.hex());
    rename(&pkg, &staging.join(&app))?;

    // The others each have their own, so that an update does not fetch the bank again.
    let mut assets = Vec::new();
    let mut add = |source: &Path, path: String| -> Result<(), String> {
        let data = read(source)?;
        let mut hash = Hash::default();
        hash.add(&data);
        let stem = source.file_stem().unwrap_or_default().to_string_lossy();
        let extension = source.extension().unwrap_or_default().to_string_lossy();
        let url = format!("assets/{stem}-{}.{extension}", hash.hex());
        copy(source, &staging.join(&url))?;
        assets.push(Asset {
            url,
            size: data.len() as u64,
            path,
        });
        Ok(())
    };
    add(&root.join(BANK.0), BANK.1.to_string())?;
    let mut courses = files_under(&root.join(COURSES.0))?;
    courses.retain(|p| p.extension().is_some_and(|e| e == "ron"));
    for course in courses {
        let name = course.file_name().unwrap_or_default().to_string_lossy();
        add(&course, format!("{}/{name}", COURSES.1))?;
    }

    let wasm = format!("{app}/neothesia_bg.wasm");
    let synth = format!("{app}/synth.wasm");
    let boot = boot_json(
        &format!("{app}/neothesia.js"),
        (&wasm, size(&staging.join(&wasm))?),
        (&synth, size(&staging.join(&synth))?),
        (
            &format!("{app}/synth-worklet.js"),
            &format!("{app}/mic-worklet.js"),
        ),
        &assets,
    );
    let page = read(&root.join("web/index.html"))?;
    let page = String::from_utf8(page)
        .map_err(|e| e.to_string())?
        .replace("__APP__", &app)
        .replace("__BOOT__", &boot);
    write(&staging.join("index.html"), page.as_bytes())?;
    // These keep their names, and are asked for again.
    for name in [
        "manifest.webmanifest",
        "icon-192.png",
        "icon-512.png",
        // For `cargo try --web`, which serves a downloaded build.
        "headers.txt",
    ] {
        copy(&root.join("web").join(name), &staging.join(name))?;
    }
    write_service_worker(root, &staging)?;

    let compressed = compress(&staging)?;
    remove(&out)?;
    rename(&staging, &out)?;

    let total: u64 = size(&out.join(&wasm))?
        + size(&out.join(&synth))?
        + assets.iter().map(|a| a.size).sum::<u64>();
    println!("Built {}", out.display());
    println!(
        "  wasm {:.1} MB, synth {:.1} MB, everything the page loads {:.1} MB{}",
        size(&out.join(&wasm))? as f64 / 1e6,
        size(&out.join(&synth))? as f64 / 1e6,
        total as f64 / 1e6,
        if compressed {
            ", sent gzipped"
        } else {
            " (gzip not found: sent as it is)"
        }
    );
    Ok(out)
}

/// `sw.js`, with the list of what this build is made of and a name that changes with it.
fn write_service_worker(root: &Path, out: &Path) -> Result<(), String> {
    let mut files = vec!["./".to_string()];
    // The page names every other file by its content: its hash stands for the build.
    let mut hash = Hash::default();
    for file in files_under(out)? {
        let name = file.strip_prefix(out).map_err(|e| e.to_string())?;
        let name = name.to_string_lossy().replace('\\', "/");
        if name != "headers.txt" {
            if name != "index.html" {
                files.push(name);
            }
            hash.add(&read(&file)?);
        }
    }
    let script = read(&root.join("web/sw.js"))?;
    let list: Vec<String> = files.iter().map(|f| quoted(f)).collect();
    let script = String::from_utf8(script)
        .map_err(|e| e.to_string())?
        .replace("__VERSION__", &hash.hex())
        .replace("__FILES__", &format!("[{}]", list.join(",")));
    write(&out.join("sw.js"), script.as_bytes())
}

/// The `wasm-bindgen` command of exactly the version the program is built with.
fn bindgen(root: &Path, cargo: &std::ffi::OsStr) -> Result<PathBuf, String> {
    let lock = read(&root.join("Cargo.lock"))?;
    let version = locked_version(&String::from_utf8_lossy(&lock), "wasm-bindgen")
        .ok_or("wasm-bindgen is not in Cargo.lock")?;
    let tools = root.join("target/web-tools");
    let own = tools
        .join("bin")
        .join(format!("wasm-bindgen{}", env::consts::EXE_SUFFIX));
    let wanted = format!("wasm-bindgen {version}");
    let is_wanted = |program: &Path| {
        Command::new(program)
            .arg("--version")
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).trim() == wanted)
    };
    if let Some(found) = [own.clone(), PathBuf::from("wasm-bindgen")]
        .into_iter()
        .find(|p| is_wanted(p))
    {
        return Ok(found);
    }
    println!("Installing {wanted} into target/web-tools (once, a few minutes)...");
    run(Command::new(cargo)
        .current_dir(root)
        .args([
            "install",
            "wasm-bindgen-cli",
            "--version",
            &version,
            "--locked",
        ])
        .arg("--root")
        .arg(&tools))
    .map_err(|e| {
        format!(
            "{e}\nInstall it yourself: cargo install wasm-bindgen-cli --version {version} --locked"
        )
    })?;
    Ok(own)
}

fn locked_version(lock: &str, name: &str) -> Option<String> {
    let mut lines = lock.lines();
    let wanted = format!("name = \"{name}\"");
    lines.find(|l| *l == wanted)?;
    let version = lines.next()?.strip_prefix("version = \"")?;
    Some(version.strip_suffix('"')?.to_string())
}

/// `wasm-opt`, when there is one, makes the download smaller. Without it the build is fine.
fn optimise(wasm: &Path) -> Result<(), String> {
    if Command::new("wasm-opt").arg("--version").output().is_err() {
        return Ok(());
    }
    let smaller = wasm.with_extension("opt");
    let done = run(Command::new("wasm-opt")
        .args(["-Os", "--all-features"])
        .arg(wasm)
        .arg("-o")
        .arg(&smaller));
    match done {
        Ok(()) => rename(&smaller, wasm),
        Err(e) => {
            eprintln!("wasm-opt skipped: {e}");
            Ok(())
        }
    }
}

/// A `.gz` beside each file worth it, for the server to send. `false` without `gzip`.
fn compress(dir: &Path) -> Result<bool, String> {
    for file in files_under(dir)? {
        if size(&file)? < 1024 {
            continue;
        }
        let done = Command::new("gzip")
            .args(["-9", "-n", "-k", "-f"])
            .arg(&file)
            .status();
        if !done.is_ok_and(|s| s.success()) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// How many things a wasm module asks of its host.
fn import_count(wasm: &[u8]) -> Option<u64> {
    let mut at = wasm.strip_prefix(b"\0asm\x01\0\0\0")?;
    let leb = |at: &mut &[u8]| {
        let mut value = 0u64;
        for shift in (0..64).step_by(7) {
            let (&byte, rest) = at.split_first()?;
            *at = rest;
            value |= u64::from(byte & 0x7f) << shift;
            if byte < 0x80 {
                return Some(value);
            }
        }
        None
    };
    while let Some((&section, rest)) = at.split_first() {
        at = rest;
        let size = usize::try_from(leb(&mut at)?).ok()?;
        if section == 2 {
            return leb(&mut at);
        }
        at = at.get(size..)?;
    }
    Some(0)
}

fn boot_json(
    js: &str,
    (wasm, wasm_size): (&str, u64),
    (synth, synth_size): (&str, u64),
    (worklet, mic_worklet): (&str, &str),
    assets: &[Asset],
) -> String {
    let files: Vec<String> = assets
        .iter()
        .map(|a| {
            format!(
                "{{\"url\":{},\"size\":{},\"path\":{}}}",
                quoted(&a.url),
                a.size,
                quoted(&a.path)
            )
        })
        .collect();
    format!(
        "{{\"js\":{},\"wasm\":{{\"url\":{},\"size\":{wasm_size}}},\"synth\":{{\"url\":{},\"size\":{synth_size}}},\"worklet\":{},\"micWorklet\":{},\"files\":[{}]}}",
        quoted(js),
        quoted(wasm),
        quoted(synth),
        quoted(worklet),
        quoted(mic_worklet),
        files.join(",")
    )
}

/// A JSON string that is also safe inside a `<script>` element.
fn quoted(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c < ' ' || c == '<' => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// FNV-1a: tells two builds apart, nothing more.
struct Hash(u64);

impl Default for Hash {
    fn default() -> Self {
        Self(0xcbf2_9ce4_8422_2325)
    }
}

impl Hash {
    fn add(&mut self, data: &[u8]) {
        for byte in data {
            self.0 = (self.0 ^ u64::from(*byte)).wrapping_mul(0x100_0000_01b3);
        }
    }

    fn hex(&self) -> String {
        format!("{:016x}", self.0)
    }
}

fn run(command: &mut Command) -> Result<(), String> {
    let name = command.get_program().to_string_lossy().into_owned();
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("{name} failed ({status})")),
        Err(e) => Err(format!("could not run {name}: {e}")),
    }
}

fn failed(path: &Path) -> impl FnOnce(std::io::Error) -> String + '_ {
    move |e| format!("{}: {e}", path.display())
}

fn read(path: &Path) -> Result<Vec<u8>, String> {
    fs::read(path).map_err(failed(path))
}

fn write(path: &Path, data: &[u8]) -> Result<(), String> {
    fs::write(path, data).map_err(failed(path))
}

fn size(path: &Path) -> Result<u64, String> {
    fs::metadata(path).map(|m| m.len()).map_err(failed(path))
}

fn rename(from: &Path, to: &Path) -> Result<(), String> {
    fs::rename(from, to).map_err(failed(from))
}

fn copy(from: &Path, to: &Path) -> Result<(), String> {
    if let Some(dir) = to.parent() {
        fs::create_dir_all(dir).map_err(failed(dir))?;
    }
    fs::copy(from, to).map(drop).map_err(failed(from))
}

fn remove(dir: &Path) -> Result<(), String> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(failed(dir)(e)),
        _ => Ok(()),
    }
}

/// Every file under `dir`, sorted.
fn files_under(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).map_err(failed(dir))? {
        let path = entry.map_err(failed(dir))?.path();
        if path.is_dir() {
            found.extend(files_under(&path)?);
        } else {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_the_locked_one() {
        let lock = "[[package]]\nname = \"wasm-bindgen-futures\"\nversion = \"0.4.0\"\n\n\
                    [[package]]\nname = \"wasm-bindgen\"\nversion = \"0.2.9\"\n";
        assert_eq!(
            locked_version(lock, "wasm-bindgen").as_deref(),
            Some("0.2.9")
        );
        assert_eq!(locked_version(lock, "eframe"), None);
    }

    #[test]
    fn names_change_with_the_content() {
        let of = |data: &[u8]| {
            let mut hash = Hash::default();
            hash.add(data);
            hash.hex()
        };
        assert_eq!(of(b"a"), of(b"a"));
        assert_ne!(of(b"a"), of(b"b"));
    }

    #[test]
    fn imports_are_counted() {
        let header = b"\0asm\x01\0\0\0";
        assert_eq!(import_count(header), Some(0));
        // A type section of one byte, then an import section holding two entries.
        let module = [&header[..], &[1, 1, 0, 2, 1, 2]].concat();
        assert_eq!(import_count(&module), Some(2));
        assert_eq!(import_count(b"not wasm"), None);
    }

    #[test]
    fn the_boot_list_cannot_end_its_script_element() {
        assert_eq!(quoted("a\"</script>"), "\"a\\\"\\u003c/script>\"");
    }
}
