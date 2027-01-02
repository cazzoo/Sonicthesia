//! `cargo try`: launch the build of any pull request or branch.

use std::{
    io::{self, BufRead, Write},
    process::{Command, ExitCode, Stdio},
    time::Duration,
};

mod args;
mod github;
mod local;

use args::{Args, Target};
use local::Version;

fn main() -> ExitCode {
    match args::parse(std::env::args().skip(1)).and_then(run) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn prompt(question: &str) -> String {
    print!("{question}");
    let _ = io::stdout().flush();
    let mut line = String::new();
    if io::stdin().lock().read_line(&mut line).unwrap_or(0) == 0 {
        println!();
    }
    line.trim().to_string()
}

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}

fn list() -> Result<(), String> {
    let prs = github::open_prs()?;
    if prs.is_empty() {
        println!("No open pull requests.");
        return Ok(());
    }
    let runs = github::recent_runs()?;
    for pr in &prs {
        let draft = if pr.draft { " (draft)" } else { "" };
        let fork = if pr.is_from_this_repo() {
            ""
        } else {
            " (fork)"
        };
        let state = github::build_state(&runs, &pr.sha).label();
        println!("#{:<4} {state:<8} {}{draft}{fork}", pr.number, pr.title);
        let below = github::stack_below(&prs, pr.number);
        if !below.is_empty() {
            let below: Vec<String> = below.iter().map(u64::to_string).collect();
            println!("      includes {}", below.join(", "));
        }
    }
    Ok(())
}

fn run(args: Args) -> Result<i32, String> {
    if args.help {
        println!("{}", args::USAGE);
        return Ok(0);
    }
    let target = match args.target.clone() {
        Some(target) => target,
        None => {
            list()?;
            let answer = prompt("PR number (Enter to quit): ");
            if answer.is_empty() {
                return Ok(0);
            }
            match args::parse_target(&answer) {
                target @ Target::Pr(_) => target,
                Target::Branch(_) => return Err(format!("not a number: {answer}")),
            }
        }
    };

    // The branch, its newest commit and how to name it.
    let (branch, head, title) = match &target {
        Target::Pr(number) => {
            let pr = github::pr(*number)?;
            if !pr.is_from_this_repo() {
                return Err(format!(
                    "PR {number} comes from a fork, not launching someone else's program"
                ));
            }
            (pr.head_ref, pr.sha, format!("PR {number} \"{}\"", pr.title))
        }
        Target::Branch(branch) => (
            branch.clone(),
            github::branch_sha(branch)?,
            format!("branch {branch}"),
        ),
    };

    // The browser version is the same on every system: a Mac downloads it too.
    let mac = cfg!(target_os = "macos") && !args.web;
    if mac && !args.build {
        println!("CI makes no Mac build of pull requests: building here.");
    }
    let build = args.build || mac;
    let (sha, run) = if build {
        (head, None)
    } else {
        let Some((run, sha)) = github::latest_build(&branch)? else {
            return Err(format!(
                "no successful CI build for {branch}; use --build to compile it here"
            ));
        };
        if sha != head {
            println!(
                "The newest commit has no finished build yet: launching {}. --build compiles the newest.",
                short(&sha)
            );
        }
        (sha, Some(run))
    };

    let name = local::dir_name(&target);
    let version = Version::new(local::workspace_root(), &name);
    if args.web {
        let port = args.port.unwrap_or_else(|| local::web_port(&name));
        match run {
            Some(run) => version.download_web(run)?,
            None => {
                version.checkout(&sha)?;
                version.build_web(&sha)?;
            }
        }
        serve_web(&version, &title, &sha, port, args.reset)?;
        return Ok(0);
    }
    if args.reset {
        version.reset()?;
    }
    version.checkout(&sha)?;
    if cfg!(windows) && version.ignores_appdata() {
        println!("Warning: this version will use your REAL Sonicthesia data, not a test copy.");
        if !prompt("Launch anyway? [y/N] ").eq_ignore_ascii_case("y") {
            return Ok(0);
        }
    }
    match run {
        Some(run) => version.download(run)?,
        None => version.build(&sha)?,
    }

    let data = if cfg!(windows) && version.ignores_appdata() {
        "your real data"
    } else {
        "its own test data"
    };
    println!("Launching {title} at {} with {data}.", short(&sha));
    let ci_on_linux = !build && cfg!(target_os = "linux");
    let hint = "it may need a newer glibc than yours. Try --build.";
    let (code, ran) = version.launch().map_err(|e| {
        if ci_on_linux {
            format!("{e}; {hint}")
        } else {
            e
        }
    })?;
    if code != 0 && ci_on_linux && ran < Duration::from_secs(5) {
        eprintln!("The CI build stopped at once: {hint}");
    }
    Ok(code)
}

/// Serve the browser version of `version` and open it, until the process is stopped.
fn serve_web(
    version: &Version,
    title: &str,
    sha: &str,
    port: u16,
    reset: bool,
) -> Result<(), String> {
    let url = format!("http://localhost:{port}");
    println!("{title} at {}: {url}", short(sha));
    println!("Use Chrome, Edge or Firefox to play with a MIDI keyboard.");
    println!("The browser keeps your data for this address: each version has its own port.");
    if reset {
        println!(
            "--reset cannot clear what the browser keeps: clear the site data of {url} there."
        );
    }
    web_tool::serve::serve(&version.web, port, || open_browser(&url))
}

/// Best effort: the address is on screen for when this does nothing.
fn open_browser(url: &str) {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/C", "start", "", url]);
        command
    } else {
        let mut command = Command::new(if cfg!(target_os = "macos") {
            "open"
        } else {
            "xdg-open"
        });
        command.arg(url);
        command
    };
    let opened = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if !opened.is_ok_and(|s| s.success()) {
        println!("Open {url} in your browser.");
    }
}
