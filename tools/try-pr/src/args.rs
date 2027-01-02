//! Command line parsing.

pub const USAGE: &str = "\
Launch the build of a pull request or branch.

  cargo try              list open pull requests and pick one
  cargo try 70           launch pull request 70
  cargo try master       launch a branch
  cargo try 70 -- ARGS   give ARGS to the launched app (e.g. --lumi-probe)

  --build                compile here instead of downloading the CI build
  --reset                wipe that version's test data first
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
    pub help: bool,
    /// Everything after `--`, for the launched app.
    pub app_args: Vec<String>,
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
            "--" => out.app_args.extend(args.by_ref()),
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
        assert!(parse_strs(&["-h"]).unwrap().help);
    }

    #[test]
    fn everything_after_two_dashes_goes_to_the_app() {
        let args = parse_strs(&["70", "--reset", "--", "--lumi-probe", "-h", "--", "x"]).unwrap();
        assert_eq!(args.target, Some(Target::Pr(70)));
        assert!(args.reset && !args.help);
        assert_eq!(args.app_args, ["--lumi-probe", "-h", "--", "x"]);
        let args = parse_strs(&["--", "master"]).unwrap();
        assert_eq!(args.target, None);
        assert_eq!(args.app_args, ["master"]);
        assert!(parse_strs(&["70", "--"]).unwrap().app_args.is_empty());
    }

    #[test]
    fn bad_flag_and_two_targets_are_refused() {
        assert!(parse_strs(&["--nope"]).unwrap_err().contains("--nope"));
        assert!(parse_strs(&["70", "master"]).is_err());
        assert!(parse_strs(&[""]).is_err());
    }
}
