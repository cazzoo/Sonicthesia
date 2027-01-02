//! Command line parsing.

pub const USAGE: &str = "\
Launch the build of a pull request or branch.

  cargo try              list open pull requests and pick one
  cargo try 70           launch pull request 70
  cargo try master       launch a branch

  --build                compile here instead of downloading the CI build
  --reset                wipe that version's test data first
  --web                  serve its browser version on this computer (no compiling)
  --port N               with --web, the port (default: one per version)
  -h, --help             show this help";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Pr(u64),
    Branch(String),
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Args {
    pub target: Option<Target>,
    pub build: bool,
    pub reset: bool,
    pub web: bool,
    pub port: Option<u16>,
    pub help: bool,
}

pub fn parse_target(text: &str) -> Target {
    match text.parse() {
        Ok(number) if text.bytes().all(|b| b.is_ascii_digit()) => Target::Pr(number),
        _ => Target::Branch(text.to_string()),
    }
}

pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
    let mut out = Args::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--web" => out.web = true,
            "--port" => {
                let port = args.next().and_then(|p| p.parse().ok()).filter(|p| *p > 0);
                out.port = Some(port.ok_or("--port needs a number")?);
            }
            "--build" => out.build = true,
            "--reset" => out.reset = true,
            "-h" | "--help" => out.help = true,
            "" => return Err("empty argument".into()),
            flag if flag.starts_with('-') => {
                return Err(format!("unknown option {flag} (see --help)"));
            }
            _ if out.target.is_some() => {
                return Err("give only one pull request or branch".into());
            }
            text => out.target = Some(parse_target(text)),
        }
    }
    if out.port.is_some() && !out.web {
        return Err("--port goes with --web".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Args, String> {
        parse(args.iter().map(|s| s.to_string()))
    }

    #[test]
    fn number_is_a_pr_and_anything_else_a_branch() {
        assert_eq!(parse_target("70"), Target::Pr(70));
        for name in ["master", "70-fix", "+70", "feat/x"] {
            assert_eq!(parse_target(name), Target::Branch(name.into()));
        }
    }

    #[test]
    fn flags_and_target_in_any_order() {
        let args = parse_strs(&["--reset", "70", "--build"]).unwrap();
        assert_eq!(args.target, Some(Target::Pr(70)));
        assert!(args.build && args.reset && !args.help);
        assert_eq!(parse_strs(&[]).unwrap(), Args::default());
        let web = parse_strs(&["--web", "70", "--port", "9000"]).unwrap();
        assert!(web.web && web.port == Some(9000));
        assert_eq!(web.target, Some(Target::Pr(70)));
        assert!(parse_strs(&["-h"]).unwrap().help);
    }

    #[test]
    fn bad_flag_and_two_targets_are_refused() {
        assert!(parse_strs(&["--nope"]).unwrap_err().contains("--nope"));
        assert!(parse_strs(&["70", "master"]).is_err());
        assert!(parse_strs(&[""]).is_err());
        assert!(parse_strs(&["--port"]).is_err());
        assert!(parse_strs(&["--port", "x"]).is_err());
        assert!(parse_strs(&["--port", "70"]).unwrap_err().contains("--web"));
    }
}
