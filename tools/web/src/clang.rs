//! SQLite is C, compiled for wasm by clang. Apple's clang cannot; Homebrew's LLVM can.

use std::{
    env,
    ffi::OsString,
    path::{Path, PathBuf},
    process::Command,
};

const CC: &str = "CC_wasm32_unknown_unknown";
const AR: &str = "AR_wasm32_unknown_unknown";

const HINT: &str = "The browser build needs a clang that can make wasm, and Apple's cannot:
  brew install llvm
then run `cargo web` again. To use another one, set CC_wasm32_unknown_unknown and
AR_wasm32_unknown_unknown to its clang and llvm-ar.";

/// The variables the build needs on this machine, beside those already set.
pub fn environment() -> Result<Vec<(&'static str, OsString)>, String> {
    if !cfg!(target_os = "macos") || env::var_os(CC).is_some() || makes_wasm(Path::new("clang")) {
        return Ok(Vec::new());
    }
    let bin = homebrew_llvm().ok_or(HINT)?.join("bin");
    if !makes_wasm(&bin.join("clang")) {
        return Err(HINT.to_string());
    }
    println!("Using the clang of {}", bin.display());
    let mut variables = vec![(CC, bin.join("clang").into_os_string())];
    if env::var_os(AR).is_none() {
        variables.push((AR, bin.join("llvm-ar").into_os_string()));
    }
    Ok(variables)
}

fn homebrew_llvm() -> Option<PathBuf> {
    let found = Command::new("brew")
        .args(["--prefix", "llvm"])
        .output()
        .ok()?;
    let prefix = String::from_utf8(found.stdout).ok()?;
    (found.status.success() && !prefix.trim().is_empty()).then(|| PathBuf::from(prefix.trim()))
}

fn makes_wasm(clang: &Path) -> bool {
    Command::new(clang)
        .arg("--print-targets")
        .output()
        .is_ok_and(|o| lists_wasm(&String::from_utf8_lossy(&o.stdout)))
}

fn lists_wasm(targets: &str) -> bool {
    targets
        .lines()
        .any(|line| line.split_whitespace().next() == Some("wasm32"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wasm_target_is_looked_for_in_clangs_list() {
        assert!(lists_wasm(
            "  Registered Targets:\n    wasm32     - WebAssembly 32-bit\n"
        ));
        assert!(!lists_wasm(
            "  Registered Targets:\n    arm64      - ARM64\n"
        ));
    }
}
