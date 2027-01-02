//! The local copies under `target/try`: worktree, executable and test data.

use std::{
    env, fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{Duration, Instant, SystemTime},
};

use crate::{args::Target, github};

pub const EXE: &str = if cfg!(windows) {
    "neothesia.exe"
} else {
    "neothesia"
};

/// The clone this tool was built from.
pub fn workspace_root() -> PathBuf {
    let manifest = Path::new(env!("CARGO_MANIFEST_DIR"));
    manifest
        .ancestors()
        .nth(2)
        .expect("the tool is two folders below the workspace root")
        .to_path_buf()
}

/// Folder name of a version. The prefix keeps any branch name from escaping `target/try`.
pub fn dir_name(target: &Target) -> String {
    match target {
        Target::Pr(number) => format!("pr-{number}"),
        Target::Branch(branch) => {
            let safe: String = branch
                .chars()
                .map(|c| match c {
                    'A'..='Z' | 'a'..='z' | '0'..='9' | '.' | '_' | '-' => c,
                    _ => '-',
                })
                .collect();
            format!("branch-{safe}")
        }
    }
}

/// The port the browser version of `name` is served on: the same every time, because a
/// browser keeps what a page saves per address, and its own for each version.
pub fn web_port(name: &str) -> u16 {
    let hash = name
        .bytes()
        .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)));
    8100 + u16::try_from(hash % 900).unwrap_or(0)
}

pub struct Version {
    root: PathBuf,
    pub src: PathBuf,
    pub bin: PathBuf,
    /// The browser version's files.
    pub web: PathBuf,
    pub data: PathBuf,
}

impl Version {
    pub fn new(root: PathBuf, name: &str) -> Self {
        let base = root.join("target").join("try").join(name);
        Self {
            src: base.join("src"),
            bin: base.join("bin"),
            web: base.join("web"),
            data: base.join("data"),
            root,
        }
    }

    pub fn exe(&self) -> PathBuf {
        self.bin.join(EXE)
    }

    /// Whether `bin` already holds the executable described by `stamp`.
    pub fn has_stamp(&self, stamp: &str) -> bool {
        self.exe().is_file()
            && fs::read_to_string(self.bin.join("version")).is_ok_and(|s| s.trim() == stamp)
    }

    fn write_stamp(&self, stamp: &str) -> Result<(), String> {
        fs::write(self.bin.join("version"), stamp).map_err(|e| format!("cannot write stamp: {e}"))
    }

    pub fn reset(&self) -> Result<(), String> {
        let gone = |r: std::io::Result<()>| match r {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(format!("cannot reset: {e}")),
            _ => Ok(()),
        };
        gone(fs::remove_dir_all(&self.data))?;
        gone(fs::remove_file(self.src.join("settings.ron")))
    }

    /// Put the source of `sha` in `src`, keeping untracked files.
    pub fn checkout(&self, sha: &str) -> Result<(), String> {
        let url = format!("https://github.com/{}.git", github::REPO);
        git(&self.root, &["fetch", "--quiet", &url, sha])?;
        git(&self.root, &["worktree", "prune"])?;
        // Without its `.git` file, git would act on the main clone instead.
        let valid = self.src.join(".git").is_file()
            && git(&self.src, &["rev-parse", "--quiet", "--verify", "HEAD"]).is_ok();
        if valid {
            return git(
                &self.src,
                &["checkout", "--quiet", "--force", "--detach", sha],
            );
        }
        if self.src.exists() {
            return Err(format!(
                "{} is damaged: delete that folder and try again",
                self.src.display()
            ));
        }
        let src = self
            .src
            .to_str()
            .ok_or("the path of the clone is not UTF-8")?;
        git(
            &self.root,
            &[
                "worktree", "add", "--quiet", "--force", "--detach", src, sha,
            ],
        )
    }

    /// Download the executable of CI run `run`, unless it is already there.
    pub fn download(&self, run: u64) -> Result<(), String> {
        let stamp = format!("run:{run}");
        if self.has_stamp(&stamp) {
            return Ok(());
        }
        self.clear_bin()?;
        println!("Downloading the CI build...");
        let artifact = if cfg!(windows) {
            "windows-artifact"
        } else {
            "ubuntu-artifact"
        };
        github::download(run, artifact, &self.bin)?;
        if cfg!(unix) {
            self.unzip()?;
        }
        if !self.exe().is_file() {
            return Err(format!("the CI build has no {EXE}; use --build"));
        }
        // Written last, so an interrupted download is done again.
        self.write_stamp(&stamp)
    }

    fn clear_bin(&self) -> Result<(), String> {
        clear(&self.bin)
    }

    /// Download the browser version CI run `run` built, unless it is already there.
    pub fn download_web(&self, run: u64) -> Result<(), String> {
        let stamp = format!("run:{run}");
        if self.has_web_stamp(&stamp) {
            return Ok(());
        }
        clear(&self.web)?;
        println!("Downloading the browser version from CI...");
        github::download(run, "web", &self.web).map_err(|_| {
            "that build has no browser version (made before there was one, or expired); \
             --build compiles it here"
                .to_string()
        })?;
        self.stamp_web(&stamp)
    }

    /// Compile the browser version of `sha`, which `src` must have checked out.
    pub fn build_web(&self, sha: &str) -> Result<(), String> {
        let stamp = format!("build:{sha}");
        if self.has_web_stamp(&stamp) {
            return Ok(());
        }
        self.touch_sources()?;
        let target = self.root.join("target").join("try").join("cargo");
        println!("Building (the first build takes several minutes)...");
        cargo(&self.src, &target, &["web", "--build"])?;
        clear(&self.web)?;
        copy_tree(&target.join("web"), &self.web)?;
        self.stamp_web(&stamp)
    }

    fn has_web_stamp(&self, stamp: &str) -> bool {
        self.web.join("index.html").is_file()
            && fs::read_to_string(self.web.join("version")).is_ok_and(|s| s.trim() == stamp)
    }

    /// Written last, so an interrupted download is done again.
    fn stamp_web(&self, stamp: &str) -> Result<(), String> {
        if !self.web.join("index.html").is_file() {
            return Err("the build has no index.html".into());
        }
        fs::write(self.web.join("version"), stamp).map_err(|e| format!("cannot write stamp: {e}"))
    }

    fn unzip(&self) -> Result<(), String> {
        let zip = self.bin.join("app.zip");
        let status = Command::new("unzip")
            .args(["-o", "-q"])
            .arg(&zip)
            .arg("-d")
            .arg(&self.bin)
            .status()
            .map_err(|e| match e.kind() {
                ErrorKind::NotFound => "unzip not found: install it, or use --build".to_string(),
                _ => format!("cannot run unzip: {e}"),
            })?;
        if !status.success() {
            return Err("cannot extract the CI build".into());
        }
        fs::remove_file(&zip).map_err(|e| format!("cannot delete app.zip: {e}"))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(self.exe(), fs::Permissions::from_mode(0o755))
                .map_err(|e| format!("cannot make the build executable: {e}"))?;
        }
        Ok(())
    }

    /// Compile `sha`, which `src` must have checked out.
    pub fn build(&self, sha: &str) -> Result<(), String> {
        let stamp = format!("build:{sha}");
        if self.has_stamp(&stamp) {
            return Ok(());
        }
        // All versions share one target folder, where cargo tells sources apart by their
        // dates only: date them now so another version's build is never reused.
        self.touch_sources()?;
        let target = self.root.join("target").join("try").join("cargo");
        println!("Building (the first build takes several minutes)...");
        cargo(
            &self.src,
            &target,
            &["build", "--release", "--bin", "neothesia"],
        )?;
        self.clear_bin()?;
        fs::copy(target.join("release").join(EXE), self.exe())
            .map_err(|e| format!("cannot copy the build: {e}"))?;
        self.write_stamp(&stamp)
    }

    fn touch_sources(&self) -> Result<(), String> {
        let out = Command::new("git")
            .arg("-C")
            .arg(&self.src)
            .args(["ls-files", "-z"])
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err("git ls-files failed".into());
        }
        let now = SystemTime::now();
        for name in String::from_utf8_lossy(&out.stdout).split_terminator('\0') {
            let path = self.src.join(name);
            // Links and submodules are left alone.
            if fs::symlink_metadata(&path).is_ok_and(|m| m.is_file()) {
                fs::File::options()
                    .write(true)
                    .open(&path)
                    .and_then(|f| f.set_modified(now))
                    .map_err(|e| format!("cannot update {}: {e}", path.display()))?;
            }
        }
        Ok(())
    }

    /// Whether this version reads the player's real data on Windows whatever `APPDATA` says.
    pub fn ignores_appdata(&self) -> bool {
        let path = self.src.join("neothesia-core/src/utils/resources.rs");
        !fs::read_to_string(path).is_ok_and(|s| s.contains("installation_data_dir"))
    }

    /// Run the game on this version's own data and wait for it to close.
    /// Returns its exit code and how long it ran.
    pub fn launch(&self) -> Result<(i32, Duration), String> {
        fs::create_dir_all(&self.data).map_err(|e| format!("cannot create folder: {e}"))?;
        let mut command = Command::new(self.exe());
        command.current_dir(&self.src).stdin(Stdio::null());
        if cfg!(windows) {
            command.env("APPDATA", &self.data);
        } else if cfg!(target_os = "macos") {
            command.env("HOME", &self.data);
        } else {
            self.copy_sound_bank()?;
            command.env("XDG_CONFIG_HOME", &self.data);
        }
        // Set by `cargo run` for this tool, not for the game.
        command.env_remove("CARGO_MANIFEST_DIR");
        let start = Instant::now();
        let status = command
            .status()
            .map_err(|e| format!("cannot start the game: {e}"))?;
        Ok((status.code().unwrap_or(1), start.elapsed()))
    }

    /// The Linux build looks for its sound bank in the config folder only.
    fn copy_sound_bank(&self) -> Result<(), String> {
        let from = self.src.join("default.sf2");
        let dir = self.data.join("neothesia");
        let to = dir.join("default.sf2");
        let size = |p: &Path| fs::metadata(p).ok().map(|m| m.len());
        if size(&from).is_none() || size(&from) == size(&to) {
            return Ok(());
        }
        fs::create_dir_all(&dir)
            .and_then(|()| fs::copy(&from, &to))
            .map(drop)
            .map_err(|e| format!("cannot copy the sound bank: {e}"))
    }
}

/// An empty folder at `dir`.
fn clear(dir: &Path) -> Result<(), String> {
    match fs::remove_dir_all(dir) {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            return Err(format!("cannot replace the old build: {e}"));
        }
        _ => {}
    }
    fs::create_dir_all(dir).map_err(|e| format!("cannot create folder: {e}"))
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    let failed = |e: std::io::Error| format!("cannot copy the build: {e}");
    fs::create_dir_all(to).map_err(failed)?;
    for entry in fs::read_dir(from).map_err(failed)? {
        let entry = entry.map_err(failed)?;
        let target = to.join(entry.file_name());
        if entry.file_type().map_err(failed)?.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), target).map_err(failed)?;
        }
    }
    Ok(())
}

/// Run cargo on the sources in `src`.
fn cargo(src: &Path, target: &Path, args: &[&str]) -> Result<(), String> {
    let status = Command::new("cargo")
        .args(args)
        .current_dir(src)
        .env("CARGO_TARGET_DIR", target)
        // Let the version pick its own toolchain.
        .env_remove("RUSTUP_TOOLCHAIN")
        .status()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("build failed (see above)".into())
    }
}

fn git(dir: &Path, args: &[&str]) -> Result<(), String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .map_err(|e| match e.kind() {
            ErrorKind::NotFound => "git not found".to_string(),
            _ => format!("cannot run git: {e}"),
        })?;
    if out.status.success() {
        Ok(())
    } else {
        Err(format!(
            "git {} failed: {}",
            args[0],
            String::from_utf8_lossy(&out.stderr).trim()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_are_safe() {
        assert_eq!(dir_name(&Target::Pr(70)), "pr-70");
        let branch = |b: &str| dir_name(&Target::Branch(b.into()));
        assert_eq!(branch("feat/x y:z"), "branch-feat-x-y-z");
        assert_eq!(branch(".."), "branch-..");
        assert_eq!(branch("../../etc"), "branch-..-..-etc");
        assert_eq!(branch("..\\..\\x"), "branch-..-..-x");
        for name in ["..", "../..", "/etc", "C:\\x", "é"] {
            let path = PathBuf::from(branch(name));
            assert_eq!(path.components().count(), 1);
            assert!(matches!(
                path.components().next(),
                Some(std::path::Component::Normal(_))
            ));
        }
    }

    #[test]
    fn each_version_has_one_port_of_its_own() {
        assert_eq!(web_port("pr-70"), web_port("pr-70"));
        assert_ne!(web_port("pr-70"), web_port("pr-71"));
        for name in ["pr-1", "branch-master", "branch-feat-x"] {
            assert!((8100..9000).contains(&web_port(name)));
        }
    }

    #[test]
    fn stamp_needs_the_executable_and_the_same_version() {
        let root = env::temp_dir().join(format!("try-pr-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let version = Version::new(root.clone(), "pr-1");
        version.clear_bin().unwrap();
        version.write_stamp("run:1").unwrap();
        assert!(!version.has_stamp("run:1"), "no executable");
        fs::write(version.exe(), "x").unwrap();
        assert!(version.has_stamp("run:1"));
        assert!(!version.has_stamp("run:2"));
        assert!(!version.has_stamp("build:1"));
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reset_removes_only_the_data_and_settings() {
        let root = env::temp_dir().join(format!("try-pr-reset-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let version = Version::new(root.clone(), "pr-1");
        version.reset().unwrap();
        fs::create_dir_all(version.data.join("neothesia")).unwrap();
        fs::create_dir_all(&version.src).unwrap();
        fs::write(version.src.join("settings.ron"), "x").unwrap();
        fs::write(version.src.join("keep"), "x").unwrap();
        version.reset().unwrap();
        assert!(!version.data.exists() && !version.src.join("settings.ron").exists());
        assert!(version.src.join("keep").exists());
        fs::remove_dir_all(root).unwrap();
    }
}
