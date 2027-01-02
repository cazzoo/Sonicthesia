//! `cargo web`: builds the browser version into `target/web/` and serves it on localhost.

mod build;
mod serve;

use std::{
    path::{Path, PathBuf},
    process::ExitCode,
};

const USAGE: &str = "Usage: cargo web [--build] [--debug] [--port N]
  --build   build into target/web/ and stop
  --debug   quicker to build, bigger and slower to run
  --port N  serve on http://localhost:N (default 8080)";

#[derive(Debug, PartialEq, Eq)]
struct Args {
    serve: bool,
    debug: bool,
    port: u16,
}

fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut parsed = Args {
        serve: true,
        debug: false,
        port: 8080,
    };
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--build" => parsed.serve = false,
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
    let result = build::build(&root, args.debug).and_then(|out| {
        if args.serve {
            serve::serve(&out, args.port)
        } else {
            Ok(())
        }
    });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("cargo web: {e}");
            ExitCode::FAILURE
        }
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
        assert!(args(&["--port"]).is_err());
        assert!(args(&["--nope"]).is_err());
    }
}
