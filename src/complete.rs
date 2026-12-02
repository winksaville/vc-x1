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
//!   `CompleteEnv::with_factory(...).complete()`, after the forward,
//!   bash's by vc-x1's own [`bash::Bash`], which keeps a word bash cuts
//!   at `=` or `@` whole.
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
//! - An argument that takes a revision, `push`'s `<REV>` after an `=`
//!   and its `-r`, `bookmark create`'s `REV`, and `bookmark move`'s
//!   `TARGET`, adds origin's bookmarks once an `@` is typed, as
//!   `NAME@origin`, jj's name for the commit origin's `NAME` is at,
//!   with [`revisions`] and [`labeled_revisions`].
//! - `bookmark delete`'s name adds origin's bookmarks, with
//!   [`delete_bookmark_names`]: a name on origin alone, and once an `@`
//!   is typed `NAME@origin`, which deletes on origin alone.
//! - `clap_complete` splits a `-b` list at its commas, so the name
//!   after the last one is completed.
//! - On any error nothing is offered: a completion never prints one.

pub mod bash;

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

/// `NAME@origin` for each bookmark on `repo`'s origin that opens with
/// `prefix`, sorted.
fn origin_names_in(repo: &Path, prefix: &str) -> Vec<String> {
    // OK: a repo whose remote cannot be read offers nothing of origin's
    crate::jj::remote_bookmark_targets(repo, "origin")
        .unwrap_or_default()
        .keys()
        .map(|n| format!("{n}@origin"))
        .filter(|n| n.starts_with(prefix))
        .collect()
}

/// The revisions a value opening with `prefix` completes to in `repo`:
/// its local bookmarks, and once an `@` is typed, origin's as
/// `NAME@origin`.
fn revisions_in(repo: &Path, prefix: &str) -> Vec<String> {
    if prefix.contains('@') {
        origin_names_in(repo, prefix)
    } else {
        names_in(repo, prefix)
    }
}

/// As [`bookmark_names_from`], for an argument that takes a revision:
/// [`revisions_in`] the work-repo, or a plain repo.
fn revisions_from(start: &Path, current: &str) -> Vec<String> {
    match repos_from(start) {
        Some(repos) => revisions_in(&repos.work, current),
        None => Vec::new(),
    }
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
/// repo, as [`revisions_in`], and so is the whole value when `revision`
/// says it is one, `-r`'s. What was typed before the part completed,
/// the label and a `<NAME>=` among it, is kept on each name offered.
fn labeled_bookmark_names_from(start: &Path, current: &str, revision: bool) -> Vec<String> {
    let Some(repos) = repos_from(start) else {
        return Vec::new();
    };
    let (side, rest) = crate::push::split_side(current);
    let (part, revision) = match rest.split_once('=') {
        Some((_, rev)) => (rev, true),
        None => (rest, revision),
    };
    let kept = &current[..current.len() - part.len()];
    let repo = match side {
        None | Some(Side::Work) => Some(&repos.work),
        Some(Side::Bot) => repos.agent.as_ref(),
    };
    match repo {
        Some(repo) => if revision {
            revisions_in(repo, part)
        } else {
            names_in(repo, part)
        }
        .into_iter()
        .map(|n| format!("{kept}{n}"))
        .collect(),
        None => Vec::new(),
    }
}

/// As [`bookmark_names_from`], for `bookmark delete`, which takes
/// origin's bookmark as `NAME@origin`: with no `@` typed, the local
/// names and the names on origin alone, which `--push` deletes there,
/// and once an `@` is typed, `NAME@origin` for each name on origin.
fn delete_names_from(start: &Path, current: &str) -> Vec<String> {
    let Some(repos) = repos_from(start) else {
        return Vec::new();
    };
    if current.contains('@') {
        return origin_names_in(&repos.work, current);
    }
    // OK: a repo whose remote cannot be read offers its local names
    let on_origin = crate::jj::remote_bookmark_targets(&repos.work, "origin").unwrap_or_default();
    let mut names = names_in(&repos.work, current);
    names.extend(on_origin.into_keys().filter(|n| n.starts_with(current)));
    names.sort();
    names.dedup();
    names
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

/// The candidates for `bookmark delete`'s name: the bookmark names, and
/// `NAME@origin` for origin's alone.
pub fn delete_bookmark_names(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| delete_names_from(&start, current))
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// The candidates for an argument that takes a revision: the bookmark
/// names, and `NAME@origin` once an `@` is typed.
pub fn revisions(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| revisions_from(&start, current))
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// The candidates for `push -b` and its positionals, whose values may
/// open with a repo label and hold `<NAME>=<REV>`.
pub fn labeled_bookmark_names(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| labeled_bookmark_names_from(&start, current, false))
        .unwrap_or_default()
        .into_iter()
        .map(CompletionCandidate::new)
        .collect()
}

/// The candidates for `push -r`, a revision that may open with a repo
/// label.
pub fn labeled_revisions(current: &OsStr) -> Vec<CompletionCandidate> {
    context(current)
        .map(|(start, current)| labeled_bookmark_names_from(&start, current, true))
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

        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "wb", false),
            ["wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "w#wb", false),
            ["w#wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "a#ab", false),
            ["a#ab-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "agent#ab", false),
            ["agent#ab-one"]
        );
        assert!(labeled_bookmark_names_from(&fx.work, "a#wb", false).is_empty());
        // After `=` the revision completes from the same repo.
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "new=wb", false),
            ["new=wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "w#new=wb", false),
            ["w#new=wb-one"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "a#new=ab", false),
            ["a#new=ab-one"]
        );
        assert!(labeled_bookmark_names_from(&fx.work, "a#new=wb", false).is_empty());

        // `bookmark delete` adds origin's, as `NAME@origin` once an `@`
        // is typed, and a name on origin alone with none.
        jj_ok(&fx.work, &["git", "push", "--named", "pub-one=@-"]);
        jj_ok(&fx.work, &["git", "push", "--named", "gone-one=@-"]);
        jj_ok(&fx.work, &["bookmark", "delete", "gone-one"]);
        assert_eq!(delete_names_from(&fx.work, "pub"), ["pub-one"]);
        assert_eq!(delete_names_from(&fx.work, "gone"), ["gone-one"]);
        assert_eq!(delete_names_from(&fx.work, "pub-one@"), ["pub-one@origin"]);
        assert_eq!(
            delete_names_from(&fx.work, "gone-one@o"),
            ["gone-one@origin"]
        );
        assert!(
            delete_names_from(&fx.work, "wb-one@").is_empty(),
            "not on origin"
        );

        // A revision adds origin's once an `@` is typed: `<REV>` after
        // an `=`, and `-r`'s whole value, a name to push not.
        assert_eq!(revisions_from(&fx.work, "wb"), ["wb-one"]);
        assert_eq!(revisions_from(&fx.work, "pub-one@"), ["pub-one@origin"]);
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "w#new=pub-one@", false),
            ["w#new=pub-one@origin"]
        );
        assert_eq!(
            labeled_bookmark_names_from(&fx.work, "pub-one@", true),
            ["pub-one@origin"]
        );
        assert!(
            labeled_bookmark_names_from(&fx.work, "pub-one@", false).is_empty(),
            "a name to push is a local one"
        );

        let nowhere = fx.base.join("nowhere");
        std::fs::create_dir_all(&nowhere).expect("mkdir");
        assert!(bookmark_names_from(&nowhere, "").is_empty());
    }
}
