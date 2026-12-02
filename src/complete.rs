//! Shell completion's value completers, the code that computes an
//! argument's candidates, through the dynamic completion
//! `clap_complete` gives vc-x1 (`source <(COMPLETE=bash vc-x1)`).
//!
//! Where vc-x1's completion comes from:
//!
//! - Subcommands and flags: clap, from the `#[derive]` structs.
//! - A fixed set of values, `-s`'s scopes among them: clap, from a
//!   `ValueEnum` or a `PossibleValuesParser` on the argument.
//! - Paths: clap, from a `value_hint` on the argument, or its type
//!   when it is a `PathBuf`.
//! - Computed values: this module, added to an argument as
//!   `add = ArgValueCompleter::new(crate::complete::<completer>)`.
//!   One kind is here, bookmark names. A second kind makes this a
//!   directory, a file per kind under `src/complete/`.
//! - `vc-x1 run`'s words: [`crate::run_cmd::forward_completion`],
//!   which asks the binary `run` would run, since the rest is `run`'s
//!   own lookup of the config, the profile, and the binary.
//! - The shell's request is answered in `main`, by
//!   `CompleteEnv::with_factory(...).complete()`, after the forward.
//!
//! An attribute stays on its argument, since it is part of the
//! argument's definition, and a completer computing values lives here.
//! The tests are `tests/cli_complete.rs`, asking the binary as a shell
//! does.
//!
//! Bookmark names:
//!
//! - Every argument that takes an existing bookmark adds
//!   [`bookmark_names`], or [`labeled_bookmark_names`] for `push`'s
//!   `-b` and `-r`, whose values may open with a repo label and a
//!   `-b`'s may hold `<NAME>=<REV>`, the `<REV>` completed too. A new
//!   name, `bookmark create`'s and `rename`'s, completes the existing
//!   ones, since a new name is often one of them edited.
//! - A completion runs before the options are parsed, so it sees no
//!   `-s` or `-R`: the workspace is the one the current directory is
//!   in, and a name with no label is the work-repo's, as a bookmark
//!   command's default scope and a push's unlabeled value are. In a
//!   plain repo it is that repo's.
//! - `clap_complete` splits a `-b` list at its commas, so the name
//!   after the last one is completed.
//! - On any error nothing is offered: a completion never prints one.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use clap_complete::engine::CompletionCandidate;

use crate::options_flags::scope::{RepoScope, Side};

/// The repos a completion reads, found from `start`: the work-repo and
/// the agent-repo of a dual workspace, or a plain repo alone.
struct Repos {
    work: PathBuf,
    agent: Option<PathBuf>,
}

/// The repos `start` is in, `None` when it is in none.
fn repos_from(start: &Path) -> Option<Repos> {
    if let Ok(pair) = crate::pair::resolve_pair(Some(start)) {
        return Some(Repos {
            work: pair.work,
            agent: Some(pair.agent),
        });
    }
    // OK: a directory in no repo completes nothing
    let plain = crate::common::resolve_scoped_repos(&RepoScope::Por, Some(start)).ok()?;
    plain
        .into_iter()
        .next()
        .map(|work| Repos { work, agent: None })
}

/// The local bookmarks of `repo` that open with `prefix`, sorted.
fn names_in(repo: &Path, prefix: &str) -> Vec<String> {
    // OK: a repo that cannot be read completes nothing
    let mut names = crate::jj::local_bookmarks_at(repo, "bookmarks()").unwrap_or_default();
    names.retain(|n| n.starts_with(prefix));
    names
}

/// The bookmark names a value that opens `current` completes to, found
/// from `start`: the work-repo's, or a plain repo's.
fn bookmark_names_from(start: &Path, current: &str) -> Vec<String> {
    match repos_from(start) {
        Some(repos) => names_in(&repos.work, current),
        None => Vec::new(),
    }
}

/// As [`bookmark_names_from`], with a repo label read first: `w#` or
/// `work#` the work-repo's names and `a#` or `agent#` the agent-repo's.
/// After an `=`, `<NAME>=<REV>`, the `<REV>` is completed from the same
/// repo's names. What was typed before the part completed, the label
/// and a `<NAME>=` among it, is kept on each name offered.
fn labeled_bookmark_names_from(start: &Path, current: &str) -> Vec<String> {
    let Some(repos) = repos_from(start) else {
        return Vec::new();
    };
    let (side, rest) = crate::push::split_side(current);
    let part = rest.split_once('=').map_or(rest, |(_, rev)| rev);
    let kept = &current[..current.len() - part.len()];
    let repo = match side {
        None | Some(Side::Work) => Some(&repos.work),
        Some(Side::Bot) => repos.agent.as_ref(),
    };
    match repo {
        Some(repo) => names_in(repo, part)
            .into_iter()
            .map(|n| format!("{kept}{n}"))
            .collect(),
        None => Vec::new(),
    }
}

/// The current directory, and the value typed so far as text.
fn context(current: &OsStr) -> Option<(PathBuf, &str)> {
    // OK: no current directory, or a value that is no text, completes
    // nothing
    let start = std::env::current_dir().ok()?;
    Some((start, current.to_str()?))
}

/// The candidates for an argument that takes a bookmark's name.
pub fn bookmark_names(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| bookmark_names_from(&start, current))
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// The candidates for `push -b` and `-r`, whose values may open with a
/// repo label.
pub fn labeled_bookmark_names(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| labeled_bookmark_names_from(&start, current))
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, jj_ok};

    /// A name with no label is the work-repo's, a label reads the repo
    /// it names and is kept on each name, a prefix narrows, and a
    /// directory in no repo offers nothing.
    #[test]
    fn bookmark_names_are_the_repos_a_label_names() {
        let fx = Fixture::new("complete-names");
        jj_ok(&fx.work, &["bookmark", "create", "wb-one", "-r", "@-"]);
        jj_ok(&fx.bot, &["bookmark", "create", "ab-one", "-r", "@-"]);

        let work = bookmark_names_from(&fx.work, "");
        assert!(work.contains(&"wb-one".to_string()), "{work:?}");
        assert!(!work.contains(&"ab-one".to_string()), "{work:?}");
        assert_eq!(bookmark_names_from(&fx.work, "wb"), ["wb-one"]);
        assert_eq!(
            bookmark_names_from(&fx.bot, "wb"),
            ["wb-one"],
            "from the agent-repo"
        );

        assert_eq!(labeled_bookmark_names_from(&fx.work, "wb"), ["wb-one"]);
        assert_eq!(labeled_bookmark_names_from(&fx.work, "w#wb"), ["w#wb-one"]);
        assert_eq!(labeled_bookmark_names_from(&fx.work, "a#ab"), ["a#ab-one"]);
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "agent#ab"),
            ["agent#ab-one"]
        );
        assert!(labeled_bookmark_names_from(&fx.work, "a#wb").is_empty());
        // After `=` the revision completes from the same repo.
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "new=wb"),
            ["new=wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "w#new=wb"),
            ["w#new=wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "a#new=ab"),
            ["a#new=ab-one"]
        );
        assert!(labeled_bookmark_names_from(&fx.work, "a#new=wb").is_empty());

        let nowhere = fx.base.join("nowhere");
        std::fs::create_dir_all(&nowhere).expect("mkdir");
        assert!(bookmark_names_from(&nowhere, "").is_empty());
    }
}
