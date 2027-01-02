//! `cargo web`: builds the browser version into `target/web/` and serves it on localhost, on
//! its own or (`--community`) through the community server.

mod build;
mod clang;

use std::{
    path::{Path, PathBuf},
    process::{Command, ExitCode},
};
use web_tool::serve;

const USAGE: &str = "Usage: cargo web [--build] [--debug] [--community] [--port N]
  --build   build into target/web/ and stop
  --community  serve through a community server on this computer, to try everything
  --debug   quicker to build, bigger and slower to run
  --port N  serve on http://localhost:N (default 8080)";

#[derive(Debug, PartialEq, Eq)]
struct Args {
    serve: bool,
    community: bool,
    debug: bool,
    port: u16,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        serve: true,
        community: false,
        debug: false,
        port: 8080,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--build" => parsed.serve = false,
            "--community" => parsed.community = true,
            "--debug" => parsed.debug = true,
            "--port" => {
                parsed.port = args
                    .next()
                    .and_then(|p| p.parse().ok())
                    .ok_or("--port needs a number")?;
            }
            other => return Err(format!("unknown argument {other}")),
        }
    }
    Ok(parsed)
}

fn main() -> ExitCode {
    let args = match parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            return ExitCode::from(2);
        }
    };
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .map_or_else(PathBuf::new, Path::to_path_buf);
    let result =
        build::build(&root, args.debug).and_then(|out| match (args.serve, args.community) {
            (false, _) => Ok(()),
            (true, false) => serve::serve(&out, args.port, || {}),
            (true, true) => community(&root, &out, args.port),
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cargo web: {e}");
            ExitCode::FAILURE
        }
    }
}

/// Runs the community server of this repository with the built page, until it stops. Its
/// data is kept in `target/community-web`, unless `COMMUNITY_DATA_DIR` says otherwise.
fn community(root: &Path, page: &Path, port: u16) -> Result<(), String> {
    let cargo = std::env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let mut server = Command::new(cargo);
    server
        .current_dir(root)
        .args(["run", "-p", "community-server", "--", "serve"])
        .env("COMMUNITY_WEB_ROOT", page)
        .env("COMMUNITY_BIND", format!("127.0.0.1:{port}"));
    if std::env::var_os("COMMUNITY_DATA_DIR").is_none() {
        server.env("COMMUNITY_DATA_DIR", root.join("target/community-web"));
    }
    println!("Community server and page on http://localhost:{port} (Ctrl+C stops)");
    match server.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => Err(format!("the community server failed ({status})")),
        Err(e) => Err(format!("could not run the community server: {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Result<Args, String> {
        parse(list.iter().map(ToString::to_string))
    }

    #[test]
    fn arguments() {
        let default = args(&[]).unwrap();
        assert_eq!(
            (default.serve, default.debug, default.port),
            (true, false, 8080)
        );
        let all = args(&["--build", "--debug", "--port", "9000"]).unwrap();
        assert_eq!((all.serve, all.debug, all.port), (false, true, 9000));
        assert!(args(&["--community"]).unwrap().community);
        assert!(args(&["--port"]).is_err());
        assert!(args(&["--nope"]).is_err());
    }
}
