//! Calls to `gh` and the parsing of what it returns.

use std::{
    io::ErrorKind,
    path::Path,
    process::{Command, Stdio},
};

pub const REPO: &str = "cazzoo/sonicthesia";

const PR_FIELDS: &str =
    "[.number, .title, .head.ref, .base.ref, .head.sha, .draft, .head.repo.full_name]";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pr {
    pub number: u64,
    pub title: String,
    pub head_ref: String,
    pub base_ref: String,
    pub sha: String,
    pub draft: bool,
    /// Empty when the source repository no longer exists.
    pub head_repo: String,
}

impl Pr {
    /// GitHub names are case-insensitive.
    pub fn is_from_this_repo(&self) -> bool {
        self.head_repo.eq_ignore_ascii_case(REPO)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Run {
    pub id: u64,
    pub sha: String,
    pub status: String,
    pub conclusion: String,
    pub head_repo: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BuildState {
    Ready,
    Running,
    Failed,
    None,
}

impl BuildState {
    pub fn label(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Running => "running",
            Self::Failed => "failed",
            Self::None => "none",
        }
    }
}

/// Undo the escaping of jq's `@tsv`.
fn unescape(field: &str) -> String {
    let mut out = String::new();
    let mut chars = field.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

fn fields(line: &str) -> Vec<String> {
    line.split('\t').map(unescape).collect()
}

fn is_sha(text: &str) -> bool {
    text.len() == 40 && text.bytes().all(|b| b.is_ascii_hexdigit())
}

pub fn parse_pr(line: &str) -> Result<Pr, String> {
    let bad = || format!("unexpected answer from gh: {line:?}");
    let f = fields(line);
    let [number, title, head_ref, base_ref, sha, draft, head_repo] =
        <[String; 7]>::try_from(f).map_err(|_| bad())?;
    if !is_sha(&sha) {
        return Err(bad());
    }
    Ok(Pr {
        number: number.parse().map_err(|_| bad())?,
        // Titles are printed to the terminal.
        title: title.chars().filter(|c| !c.is_control()).collect(),
        head_ref,
        base_ref,
        sha,
        draft: draft == "true",
        head_repo,
    })
}

/// Open pull requests, highest number first.
pub fn parse_prs(tsv: &str) -> Result<Vec<Pr>, String> {
    let mut prs = tsv
        .lines()
        .filter(|l| !l.is_empty())
        .map(parse_pr)
        .collect::<Result<Vec<_>, _>>()?;
    prs.sort_by_key(|p| std::cmp::Reverse(p.number));
    Ok(prs)
}

pub fn parse_runs(tsv: &str) -> Vec<Run> {
    tsv.lines()
        .filter_map(|line| {
            let [id, sha, status, conclusion, head_repo] =
                <[String; 5]>::try_from(fields(line)).ok()?;
            Some(Run {
                id: id.parse().ok()?,
                sha,
                status,
                conclusion,
                head_repo,
            })
        })
        .collect()
}

pub fn build_state(runs: &[Run], sha: &str) -> BuildState {
    let mine: Vec<&Run> = runs
        .iter()
        .filter(|r| r.sha == sha && r.head_repo.eq_ignore_ascii_case(REPO))
        .collect();
    if mine.iter().any(|r| r.conclusion == "success") {
        BuildState::Ready
    } else if mine.iter().any(|r| r.status != "completed") {
        BuildState::Running
    } else if mine.iter().any(|r| r.conclusion == "failure") {
        BuildState::Failed
    } else {
        BuildState::None
    }
}

/// The pull requests `number` is stacked on, nearest first.
pub fn stack_below(prs: &[Pr], number: u64) -> Vec<u64> {
    let mut below = Vec::new();
    let mut current = prs.iter().find(|p| p.number == number);
    while let Some(pr) = current {
        current = prs.iter().find(|p| {
            p.head_ref == pr.base_ref
                && p.is_from_this_repo()
                && p.number != number
                && !below.contains(&p.number)
        });
        below.extend(current.map(|p| p.number));
    }
    below
}

/// Percent-encode a branch name for use as one path segment.
pub fn encode_segment(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn spawn_error(error: std::io::Error) -> String {
    if error.kind() == ErrorKind::NotFound {
        "gh not found. Install it from https://cli.github.com, then run `gh auth login`.".into()
    } else {
        format!("cannot run gh: {error}")
    }
}

/// Run `gh` and return its output.
fn gh(args: &[&str]) -> Result<String, String> {
    let out = Command::new("gh")
        .args(args)
        .stdin(Stdio::null())
        .output()
        .map_err(spawn_error)?;
    if !out.status.success() {
        return Err(format!(
            "gh failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

pub fn open_prs() -> Result<Vec<Pr>, String> {
    let path = format!("repos/{REPO}/pulls?state=open&per_page=100");
    let jq = format!(".[] | {PR_FIELDS} | @tsv");
    parse_prs(&gh(&["api", &path, "--jq", &jq])?)
}

pub fn pr(number: u64) -> Result<Pr, String> {
    let path = format!("repos/{REPO}/pulls/{number}");
    let jq = format!("{PR_FIELDS} | @tsv");
    parse_pr(gh(&["api", &path, "--jq", &jq])?.trim_end_matches(['\r', '\n']))
}

pub fn branch_sha(branch: &str) -> Result<String, String> {
    let path = format!("repos/{REPO}/branches/{}", encode_segment(branch));
    let out =
        gh(&["api", &path, "--jq", ".commit.sha"]).map_err(|e| format!("branch {branch}: {e}"))?;
    let sha = out.trim();
    if is_sha(sha) {
        Ok(sha.to_string())
    } else {
        Err(format!("unexpected answer from gh: {sha:?}"))
    }
}

/// The latest runs of the build workflow.
pub fn recent_runs() -> Result<Vec<Run>, String> {
    let path = format!("repos/{REPO}/actions/workflows/build.yml/runs?per_page=100");
    let jq = ".workflow_runs[] | [.id, .head_sha, .status, .conclusion, .head_repository.full_name] | @tsv";
    Ok(parse_runs(&gh(&["api", &path, "--jq", jq])?))
}

/// The newest successful build of `branch` made from this repository: (run id, commit).
pub fn latest_build(branch: &str) -> Result<Option<(u64, String)>, String> {
    let path = format!("repos/{REPO}/actions/workflows/build.yml/runs");
    let branch = format!("branch={branch}");
    // A fork can have a branch of the same name: only keep this repository's runs.
    let jq = format!(
        "[.workflow_runs[] | select((.head_repository.full_name // \"\" | ascii_downcase) == \"{}\")] \
         | .[0] // empty | [.id, .head_sha] | @tsv",
        REPO.to_ascii_lowercase()
    );
    let out = gh(&[
        "api",
        "-X",
        "GET",
        &path,
        "-f",
        &branch,
        "-f",
        "status=success",
        "-f",
        "per_page=30",
        "--jq",
        &jq,
    ])?;
    let Some(line) = out.lines().next() else {
        return Ok(None);
    };
    match line.split_once('\t') {
        Some((id, sha)) if is_sha(sha) => id
            .parse()
            .map(|id| Some((id, sha.to_string())))
            .map_err(|_| format!("unexpected answer from gh: {line:?}")),
        _ => Err(format!("unexpected answer from gh: {line:?}")),
    }
}

/// Download one artifact of a run into `dir`; gh's progress and errors go to the terminal.
pub fn download(run: u64, artifact: &str, dir: &Path) -> Result<(), String> {
    let status = Command::new("gh")
        .args(["run", "download", &run.to_string(), "--repo", REPO])
        .args(["--name", artifact, "--dir"])
        .arg(dir)
        .stdin(Stdio::null())
        .status()
        .map_err(spawn_error)?;
    if status.success() {
        Ok(())
    } else {
        Err("download failed (see above). If the CI build expired, use --build.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHA: &str = "0123456789012345678901234567890123456789";

    fn pr_line(number: u64, head: &str, base: &str) -> String {
        format!("{number}\tTitle {number}\t{head}\t{base}\t{SHA}\tfalse\tcazzoo/Sonicthesia")
    }

    #[test]
    fn tsv_lines_are_parsed_and_sorted() {
        let tsv = format!(
            "{}\n2\ta\\tb \\\\ c\u{1b}\th\tmaster\t{SHA}\ttrue\t\n",
            pr_line(1, "one", "master")
        );
        let prs = parse_prs(&tsv).unwrap();
        assert_eq!(prs.iter().map(|p| p.number).collect::<Vec<_>>(), [2, 1]);
        assert_eq!(prs[0].title, "ab \\ c");
        assert!(prs[0].draft && !prs[0].is_from_this_repo());
        assert!(!prs[1].draft && prs[1].is_from_this_repo());
        assert!(parse_pr("1\tonly\tthree").is_err());
    }

    #[test]
    fn stack_follows_bases() {
        let tsv = [
            pr_line(64, "a", "master"),
            pr_line(66, "b", "a"),
            pr_line(68, "c", "b"),
            pr_line(70, "d", "c"),
        ]
        .join("\n");
        let prs = parse_prs(&tsv).unwrap();
        assert_eq!(stack_below(&prs, 70), [68, 66, 64]);
        assert!(stack_below(&prs, 64).is_empty());
    }

    #[test]
    fn stack_stops_on_a_cycle() {
        let tsv = [
            pr_line(1, "a", "c"),
            pr_line(2, "b", "a"),
            pr_line(3, "c", "b"),
            pr_line(4, "d", "d"),
        ]
        .join("\n");
        let prs = parse_prs(&tsv).unwrap();
        assert_eq!(stack_below(&prs, 1), [3, 2]);
        assert!(stack_below(&prs, 4).is_empty());
    }

    #[test]
    fn build_state_looks_at_this_commit_from_this_repo() {
        let runs = parse_runs(&format!(
            "1\t{SHA}\tcompleted\tfailure\tcazzoo/Sonicthesia\n\
             2\t{SHA}\tin_progress\t\tcazzoo/Sonicthesia\n\
             3\tother\tcompleted\tsuccess\tcazzoo/Sonicthesia\n\
             4\t{SHA}\tcompleted\tsuccess\tsomeone/Sonicthesia"
        ));
        assert_eq!(runs.len(), 4);
        assert_eq!(build_state(&runs, SHA), BuildState::Running);
        assert_eq!(build_state(&runs[..1], SHA), BuildState::Failed);
        assert_eq!(build_state(&runs, "other"), BuildState::Ready);
        assert_eq!(build_state(&runs[3..], SHA), BuildState::None);
    }

    #[test]
    fn branch_names_become_one_path_segment() {
        assert_eq!(encode_segment("feat/a b#?"), "feat%2Fa%20b%23%3F");
    }
}
