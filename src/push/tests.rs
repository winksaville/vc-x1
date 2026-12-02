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
    assert!(a.positional.is_empty());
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

/// The help names `-b`'s forms and the agent label, `-r`'s label, and says
/// under `-s` that a push of both takes the work-repo's, the agent's `main` by default.
#[test]
fn the_help_shows_the_forms_and_the_sides() {
    use clap::CommandFactory;
    // The lines wrap where the terminal's width says, so the text is
    // read with its runs of white space made one space.
    let help = Cli::command().render_help().to_string();
    let help = help.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(help.contains("--bookmark <BOOKMARK>"), "{help}");
    assert!(help.contains("`<NAME>=<REV>`"), "{help}");
    assert!(help.contains("`a#<NAME>`"), "{help}");
    assert!(help.contains("`w#<NAME>` saying so"), "{help}");
    assert!(
        help.contains("the one form that moves or makes a bookmark"),
        "{help}"
    );
    assert!(help.contains("--revision <REVSET>"), "{help}");
    assert!(help.contains("`a#<REVSET>`"), "{help}");
    assert!(help.contains("`w#<REVSET>` saying so"), "{help}");
    assert!(
        help.contains("With `b` a `-b` or `-r` is the work-repo's, or the agent-repo's with `a#`, its `main` the default"),
        "{help}"
    );
}

/// A repo label opens a `-b` or a `-r`, short or long, and the rest is
/// the value whole, a revset's own colons among it.
#[test]
fn a_label_opens_a_name_or_a_revset() {
    assert_eq!(split_side("w#feat-x"), (Some(Side::Work), "feat-x"));
    assert_eq!(split_side("work#rel=@-"), (Some(Side::Work), "rel=@-"));
    assert_eq!(split_side("a#main"), (Some(Side::Bot), "main"));
    assert_eq!(split_side("agent#@-"), (Some(Side::Bot), "@-"));
    assert_eq!(split_side("w#w::@"), (Some(Side::Work), "w::@"));
    assert_eq!(split_side("a#::@"), (Some(Side::Bot), "::@"));
    assert_eq!(split_side("w#a#b"), (Some(Side::Work), "a#b"));
    assert_eq!(split_side("main"), (None, "main"));
    assert_eq!(split_side("w::@"), (None, "w::@"));
    assert_eq!(split_side("w:main"), (None, "w:main"));
    assert_eq!(split_side("wip#x"), (None, "wip#x"));
}

/// The guard on the label's mark: jj-lib parses no revset that opens
/// with a repo label, so a value that opens with one reads one way. A
/// jj-lib that gives `#` a meaning fails here, and the mark changes
/// with it.
#[test]
fn no_revset_opens_with_a_repo_label() {
    use jj_lib::revset::parse_program;
    // The parser is jj-lib's: plain revsets parse.
    for revset in ["@-", "main", "w::@", "::@", "feat-x", "a@origin"] {
        assert!(parse_program(revset).is_ok(), "{revset}");
    }
    for (label, _) in LABELS {
        for rest in ["", "@-", "main", "w::@", "::@", "feat-x", "(x)"] {
            let spec = format!("{label}{rest}");
            assert!(parse_program(&spec).is_err(), "jj-lib parses {spec}");
        }
    }
}

/// A positional is a `-b` value: any number of them, each a
/// comma-separated list, labels and `=<REV>` among them, put before the
/// `-b` values, and the help shows them.
#[test]
fn positionals_are_bookmarks() {
    let a = parse(&["test", "feat-x", "a#wip,rel=@-", "-b", "main", "w#other"]).unwrap();
    let p = a.to_params().expect("params");
    assert_eq!(
        p.bookmarks,
        ["feat-x", "a#wip", "rel=@-", "w#other", "main"]
    );
    use clap::CommandFactory;
    let help = Cli::command().render_help().to_string();
    assert!(help.contains("[BOOKMARK]..."), "{help}");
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
