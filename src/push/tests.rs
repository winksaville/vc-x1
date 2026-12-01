//! Unit tests for the push module: flag parsing. The behavior is in
//! `integration_tests`, against real fixtures.

use super::*;
use crate::options_flags::scope::Side;
use clap::Parser;

#[derive(Parser)]
struct Cli {
    #[command(flatten)]
    args: PushArgs,
}

fn parse(args: &[&str]) -> Result<PushArgs, String> {
    match Cli::try_parse_from(args) {
        Ok(cli) => Ok(cli.args),
        Err(e) => Err(e.to_string()),
    }
}

/// `-s` parses, is optional, and the other flags default off.
#[test]
fn parse_defaults_and_scope_optional() {
    let a = parse(&["test", "-s", "b"]).unwrap();
    assert!(a.bookmark.is_empty());
    assert!(a.revision.is_empty());
    assert!(a.retired.is_none());
    assert!(a.repo.is_none());
    assert_eq!(
        a.scope,
        Some(RepoScope::Sides(Scope(vec![Side::Work, Side::Bot])))
    );
    assert!(!a.step);
    assert!(!a.dry_run);
    assert!(!a.yes);
    assert!(parse(&["test"]).unwrap().scope.is_none());
}

/// `-b` and `-r` are repeatable, `-b` taking a comma-separated list
/// too, each value `NAME` or `NAME=REV`, and each its own param.
#[test]
fn parse_bookmarks_and_revisions() {
    let a = parse(&[
        "test",
        "-s",
        "w",
        "-r",
        "@-",
        "-b",
        "dev,rel=abc",
        "--bookmark",
        "main",
        "-r",
        "a | b",
    ])
    .unwrap();
    let p = PushParams::from(&a);
    assert_eq!(p.revisions, ["@-", "a | b"]);
    assert_eq!(p.bookmarks, ["dev", "rel=abc", "main"]);
    let a = parse(&["test", "-s", "b", "--revision", "main"]).unwrap();
    assert_eq!(PushParams::from(&a).revisions, ["main"]);
}

/// The help shows `-b`'s value as a name, or a name and a commit.
#[test]
fn the_help_shows_a_name_or_a_name_and_a_commit() {
    use clap::CommandFactory;
    let help = Cli::command().render_help().to_string();
    assert!(help.contains("--bookmark <NAME>|<NAME>=<REV>"), "{help}");
    assert!(help.contains("--revision <REVSET>"), "{help}");
}

/// The retired positional parses, hidden, and `to_params` refuses it,
/// naming `-r` for what is no bookmark in the repo.
#[test]
fn the_retired_positional_is_refused_naming_its_flag() {
    let a = parse(&["test", "-s", "b", "@-"]).unwrap();
    assert_eq!(a.retired.as_deref(), Some("@-"));
    let err = a.to_params().err().expect("refused");
    assert!(err.contains("the positional is retired"), "{err}");
    assert!(err.contains("`-r @-`"), "{err}");
}

/// The description flags and the stage switch retired with the
/// pair are refused, as are the older resume flags.
#[test]
fn parse_rejects_retired_flags() {
    for flag in [
        "--title",
        "--body",
        "--no-squash-push",
        "--restart",
        "--status",
        "--recheck",
        "--from",
    ] {
        let err = parse(&["test", "-s", "b", flag, "x"]).unwrap_err();
        assert!(err.contains(flag), "{flag}: {err}");
    }
}

/// `--step`, `--dry-run`, `--yes`, and `-R` parse.
#[test]
fn parse_switches_and_repo() {
    let a = parse(&[
        "test",
        "-s",
        "p",
        "-R",
        "../other",
        "--step",
        "--dry-run",
        "--yes",
    ])
    .unwrap();
    assert_eq!(a.scope, Some(RepoScope::Por));
    assert_eq!(a.repo, Some(PathBuf::from("../other")));
    assert!(a.step && a.dry_run && a.yes);
}
