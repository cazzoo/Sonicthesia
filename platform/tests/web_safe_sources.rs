//! Keeps desktop work from breaking the browser build: shared code reaches the file system,
//! clocks, threads, dialogs and processes through this crate. A type check for wasm32 does
//! not see these: `std`'s versions compile there and fail or panic when run.
//!
//! This is a source scan and not `clippy.toml`'s `disallowed-methods`, which also rejects
//! the calls made through this crate's native re-exports of `std`.
//!
//! Code under `#[cfg(test)]` and test files are free to use `std`. A line that only ever
//! runs natively can say so with a `// native only:` comment and its reason.
#![allow(clippy::disallowed_methods, clippy::disallowed_types)]

use std::path::{Path, PathBuf};

use regex::Regex;

/// The crates the game is built from.
const CRATES: [&str; 14] = [
    "neothesia",
    "neothesia-core",
    "neothesia-ai",
    "devices",
    "midi-io",
    "midi-file",
    "lumi",
    "course-model",
    "kids-pack",
    "sheet-model",
    "light-plugins",
    "piano-layout",
    "community-proto",
    "synth-engine",
];

/// Native-only sources: the command line transcriber, and the `midir` backend.
const NATIVE_FILES: [&str; 3] = [
    "neothesia-ai/src/main.rs",
    "neothesia-ai/src/args.rs",
    "midi-io/src/native.rs",
];

const RULES: [(&str, &str); 7] = [
    (r"\bstd::fs\b", "use platform::fs"),
    (
        r"\bstd::(time::(\{[^}]*)?|\{[^;]*\btime::(\{[^}]*)?)\b(Instant|SystemTime|UNIX_EPOCH)\b",
        "use platform::time",
    ),
    (r"\bstd::\{[^;]*\bfs\b", "use platform::fs"),
    (
        r"\bthread::(spawn|Builder|sleep|scope)\b",
        "use platform::task",
    ),
    (
        r"\.(exists|try_exists|canonicalize|read_dir|symlink_metadata|is_absolute)\(|\b(Path|PathBuf)::(exists|is_file|is_dir)\b|\b([a-z_]*(path|dir|folder)|file|dest|target|p)\.(is_file|is_dir)\(\)",
        "use the functions of platform::fs: the methods of Path cannot see the browser's files",
    ),
    (
        r"\bstd::process::|\benv::temp_dir\b",
        "use platform::process or platform::fs::temp_dir",
    ),
    (
        r"\b(rfd|webbrowser)::",
        "use platform::dialog or platform::open_url",
    ),
];

fn is_test_file(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.contains("/tests/")
        || name.ends_with("tests.rs")
        || ["snapshots.rs", "testutil.rs", "kids_shots.rs"].contains(&name)
        || path.contains("/kids_add/")
        || path.contains("/kids_share/")
}

/// The source with comments, strings and `#[cfg(test)]` items blanked, line for line.
/// Lines marked `native only:` are blanked too.
fn shared_code(source: &str) -> String {
    let literals = Regex::new(r#""(\\.|[^"\\])*"|'(\\.|[^'\\])'|//.*"#).unwrap();
    let test_attribute = Regex::new(r"^#\[(cfg\((all\()?test\b|test\])").unwrap();
    let lines: Vec<&str> = source.split('\n').collect();
    let mut out = vec![String::new(); lines.len()];
    let mut i = 0;
    while i < lines.len() {
        if test_attribute.is_match(lines[i].trim()) {
            // Skip the item that follows: to its closing brace, `;` or `,`.
            let (mut depth, mut braced) = (0i32, false);
            i += 1;
            while i < lines.len() {
                let line = literals.replace_all(lines[i], "");
                let line = line.trim_end();
                if !line.trim_start().starts_with("#[") {
                    for c in line.chars() {
                        match c {
                            '{' | '(' | '[' => depth += 1,
                            '}' | ')' | ']' => depth -= 1,
                            _ => {}
                        }
                    }
                    braced |= line.contains('{');
                    if depth <= 0 && (braced || line.ends_with([';', ','])) {
                        break;
                    }
                }
                i += 1;
            }
        } else if !lines[i].contains("native only:") {
            out[i] = literals.replace_all(lines[i], "").into_owned();
        }
        i += 1;
    }
    out.join("\n")
}

fn problems(name: &str, source: &str) -> Vec<String> {
    let code = shared_code(source);
    RULES
        .iter()
        .flat_map(|(pattern, advice)| {
            Regex::new(pattern)
                .unwrap()
                .find_iter(&code)
                .map(|found| {
                    let line = code[..found.end()].matches('\n').count() + 1;
                    format!("{name}:{line}: `{}`: {advice}", found.as_str())
                })
                .collect::<Vec<_>>()
        })
        .collect()
}

fn sources(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn shared_code_goes_through_platform() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut found = Vec::new();
    for name in CRATES {
        let mut files = Vec::new();
        sources(&root.join(name).join("src"), &mut files);
        for file in files {
            let relative = file
                .strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if is_test_file(&relative) || NATIVE_FILES.contains(&relative.as_str()) {
                continue;
            }
            found.extend(problems(
                &relative,
                &std::fs::read_to_string(&file).unwrap(),
            ));
        }
    }
    assert!(found.is_empty(), "\n{}\n", found.join("\n"));
}

#[test]
fn the_scan_sees_what_it_should_and_skips_tests() {
    let bad = [
        "std::fs::read(p)",
        "use std::{\n    fs,\n    path::Path,\n};",
        "use std::time::{Duration, Instant};",
        "use std::{\n    sync::Arc,\n    time::{Duration, Instant},\n};",
        "std::thread::Builder::new()",
        "if path.exists() {",
        "if data_dir.is_dir() {",
        "rfd::FileDialog::new()",
    ];
    for source in bad {
        assert!(!problems("bad.rs", source).is_empty(), "missed: {source}");
    }
    let good = [
        "use std::time::Duration;",
        "platform::fs::exists(path)",
        "if meta.is_file() {",
        "// std::fs is not used here",
        "let s = \"std::fs\";",
        "#[cfg(test)]\nmod tests {\n    use std::fs;\n}",
        "#[cfg(test)]\nuse std::fs;",
        "std::fs::read(p) // native only: the desktop updater",
    ];
    for source in good {
        assert_eq!(
            problems("good.rs", source),
            Vec::<String>::new(),
            "{source}"
        );
    }
}
