//! `vc bookmark`: a bookmark's verbs, a noun and its verbs as
//! `repo`, `cycle`, and `rung` are, each value a positional. `list`
//! shows them, `create` makes one, `move` points one at another commit, `rename` gives one a
//! new name, and `delete` removes one.
//!
//! - The scope defaults to `w` in either side of a dual workspace, the
//!   work repo being where a cycle's bookmarks live, the agent repo
//!   needing none, and to `p` elsewhere, `-R` naming the repo. `list`
//!   only reads, so it defaults to `b`, and it needs no `-R`.
//! - A verb that moves or renames a bookmark in the agent repo takes
//!   `--force`, since its `main` is otherwise set by the commands that
//!   commit there.
//! - Each is local, and only `--push`, on `rename` and `delete`,
//!   reaches `origin`, a publish being asked for on the line.
//! - `create`, `move`, and `rename` snapshot the working copy before
//!   resolving their target, as a `jj` command does.

pub mod create;
pub mod delete;
pub mod list;
pub mod mv;
pub mod rename;
pub(crate) mod standing;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::options_flags::scope::{RepoScope, Side};
use crate::pair::resolve_pair;
use crate::subcommand::SubcommandRunner;

/// The default a bookmark verb's `-s` help names.
pub const BOOKMARK_SCOPE_DEFAULT: &str =
    "[default: `w` in either side of a dual workspace, `p` elsewhere]";

/// The `bookmark` command and its subcommand.
#[derive(Args, Debug)]
pub struct BookmarkArgs {
    #[command(subcommand)]
    pub command: BookmarkCommand,
}

/// The `bookmark` subcommands.
#[derive(Subcommand, Debug)]
pub enum BookmarkCommand {
    /// Make a bookmark at one commit, locally
    #[command(long_about = "\
        Make a new local bookmark NAME at REV, a revset of exactly one\n\
        commit, `@` when not given, as `jj bookmark create` does. A name\n\
        in use is refused, `bookmark move` being for that. Nothing is\n\
        pushed.\n\n\
        -s is optional: `w` the work repo, its default in a dual workspace,\n\
        `a` the agent repo, `b` both, the target resolved in each and every\n\
        repo checked before any is made, and `p` the repo -R names, as it\n\
        is.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/"))]
    Create(create::CreateArgs),
    /// Delete a bookmark locally, and on origin with --push
    #[command(long_about = "\
        Delete one bookmark locally, as `jj bookmark delete` does, a\n\
        published one staying on `origin`, and said so. With --push it is\n\
        deleted on `origin` too, the disposal a cycle's bookmark gets at\n\
        Land: the remote goes first, so a failed push leaves the local\n\
        bookmark, and a side already gone is no error, so a rerun finishes\n\
        the job, and a bookmark whose local is gone has its remote deleted\n\
        alone. The commits stay, and the commit it was at is printed.\n\n\
        -s is optional: `w` the work repo, its default in a dual workspace,\n\
        `a` the agent repo, `b` both, and `p` the repo -R names, as it is.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/"))]
    Delete(delete::DeleteArgs),
    /// List bookmarks: each one's state against origin, and its role in a cycle
    #[command(long_about = "\
        List the local bookmarks, one a line: its name, the commit it is on,\n\
        its state against `origin` as last fetched or pushed, its role in a\n\
        cycle, and the commit's title. Nothing is changed.\n\n\
        \x20 vc bookmark list             # every bookmark, in both repos\n\
        \x20 vc bookmark list 'feat-*'    # those that match a glob\n\n\
        An example, of the work repo with a cycle in progress:\n\n\
        \x20 NAME            CHID          STATE    ROLE             TITLE\n\
        \x20 feat-x          zpwlmtuxyzlr  ahead 2  current cycle    feat: add x\n\
        \x20 feat-x.opening  xostmlkwsoxm  synced   current opening  feat: x (opening)\n\
        \x20 main            orxropqwzuzx  synced   trunk            feat: w (closing)\n\
        \x20 wip-y           wxymzymrxwwt  new                       wip: y, set aside\n\n\
        STATE, here against `origin`:\n\n\
        \x20 - `new`: `origin` does not have it, and a push makes it there\n\
        \x20 - `synced`: a push sends nothing\n\
        \x20 - `ahead N`: a push adds N commits\n\
        \x20 - `behind N`: a push is forced, and drops N commits from `origin`\n\
        \x20 - `diverged N`: a push is forced, and drops N commits that only\n\
        \x20   `origin` has\n\
        \x20 - `conflicted`: the bookmark is on several commits at once, and is\n\
        \x20   not pushed until `bookmark move --allow-backwards` puts it on one\n\
        \x20 - `origin only`: it is not here. --all lists these, as NAME@origin,\n\
        \x20   and `bookmark delete NAME --push` deletes one there.\n\n\
        ROLE, empty for most:\n\n\
        \x20 - `cycle` and `opening`: a cycle's two bookmarks, on its last\n\
        \x20   commit and on its opening. `current` before it marks those of the\n\
        \x20   cycle that the work @ is in.\n\
        \x20 - `aside`: edits that `rung stop --aside` set aside, for a rung of\n\
        \x20   that cycle\n\
        \x20 - `trunk`: the one `origin`'s main line is on, jj's `trunk()`\n\n\
        -s is optional: `b` both repos, its default in a dual workspace, `w`\n\
        the work repo, `a` the agent repo, and `p` a plain repo, the one -R\n\
        names or the current directory is in.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/"))]
    List(list::ListArgs),
    /// Point an existing bookmark at one commit, locally
    #[command(long_about = "\
        Point one existing local bookmark at one commit, `jj bookmark set\n\
        <NAME> -r <TARGET>`, the repositioning a bookmark needs before\n\
        it is pushed, since push sends a bookmark from the commit it is on,\n\
        unless `push -b NAME=REV` puts it on one first. Nothing is pushed.\n\n\
        NAME must exist, none being created, and TARGET is a revset of\n\
        exactly one commit, a bookmark or a rev. A move backward or\n\
        sideways is refused unless --allow-backwards, as jj refuses it, and\n\
        a bookmark already at the target is left alone.\n\n\
        -s is optional: `w` the work repo, its default in a dual workspace,\n\
        `a` the agent repo or `b` both with --force, the same name in each and\n\
        the target resolved in each, every repo checked before any moves.\n\
        `p` takes the repo from -R, required, as it is, with no workspace\n\
        checks, so careful use is yours.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/"))]
    Move(mv::MoveArgs),
    /// Give a bookmark a new name, locally, and on origin with --push
    #[command(long_about = "\
        Give the local bookmark OLD the name NEW, at the commit OLD is at,\n\
        as `jj bookmark rename` does. NEW in use, or OLD missing, is refused\n\
        before anything changes. With a cycle's bookmark the one on its\n\
        opening, OLD.opening, is renamed too, to NEW.opening.\n\n\
        A published OLD stays on `origin` under its old name unless --push,\n\
        which pushes NEW and then deletes OLD there, a publish that takes\n\
        its own approval.\n\n\
        -s is optional: `w` the work repo, its default in a dual workspace,\n\
        `a` the agent repo or `b` both with --force, every repo checked before\n\
        any is renamed, and `p` the repo -R names, as it is.",
        after_help = concat!(
            "See: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/README.md#bookmark\n\
             Bookmarks in jj: https://docs.jj-vcs.dev/latest/bookmarks/"))]
    Rename(rename::RenameArgs),
}

impl BookmarkArgs {
    /// Run the subcommand asked for.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            BookmarkCommand::Create(args) => args.dispatch(ctx),
            BookmarkCommand::Delete(args) => args.dispatch(ctx),
            BookmarkCommand::List(args) => args.dispatch(ctx),
            BookmarkCommand::Move(args) => args.dispatch(ctx),
            BookmarkCommand::Rename(args) => args.dispatch(ctx),
        }
    }
}

/// The repos a bookmark verb acts in, by `-s`, its default `w` in
/// either side of a dual workspace and `p` elsewhere: `-R` as it is for
/// `p`, required there, and the pair's sides for `w|a|b`, the agent
/// side only with `force` when `guard` names why it takes it.
pub fn bookmark_repos(
    scope: Option<&RepoScope>,
    repo: Option<&std::path::Path>,
    label: &str,
    guard: Option<(&str, bool)>,
) -> Result<Vec<PathBuf>, String> {
    let scope = crate::common::scope_or_default_dual(scope, repo, label, &[Side::Work]);
    match &scope {
        RepoScope::Por => match repo {
            Some(repo) => Ok(vec![repo.to_path_buf()]),
            None => Err(format!(
                "{label} -s p: -R is required, the repo to act in, taken as it is with no \
                 workspace checks"
            )),
        },
        RepoScope::Sides(sides) => {
            if let Some((why, force)) = guard
                && sides.has_bot()
                && !force
            {
                return Err(format!(
                    "{label}: -s a and -s b {why} in the agent repo, whose `main` is otherwise \
                     set by the commands that commit there. Pass --force to do it"
                ));
            }
            let pair = resolve_pair(repo).map_err(|e| e.to_string())?;
            Ok(sides
                .0
                .iter()
                .map(|side| match side {
                    Side::Work => pair.work.clone(),
                    Side::Bot => pair.agent.clone(),
                })
                .collect())
        }
    }
}

/// Snapshot each of `repos`' working copies, so a target resolved after
/// reads `@` as jj commits the edits, not the `@` they supersede, which
/// a bookmark set there would leave beside its rewrite, divergent.
pub fn snapshot_all(
    ctx: &mut Context,
    repos: &[PathBuf],
) -> Result<(), Box<dyn std::error::Error>> {
    for repo in repos {
        ctx.session(repo)?.snapshot()?;
    }
    Ok(())
}

/// The 12-character form of a commit id.
pub fn short(id: &str) -> String {
    id[..id.len().min(12)].to_string()
}
