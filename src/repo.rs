//! `vc-x1 repo`: what is done to a workspace's repos as a whole, a
//! noun and its verbs as `cycle` and `rung` are. `delete` removes a
//! workspace from this machine, `rename` gives it a new name, and
//! `move` puts it in another directory.

pub mod delete;
pub mod relocate;
pub mod rename;

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::options_flags::scope::RepoScope;
use crate::subcommand::SubcommandRunner;

/// Refuse a repo command's `-s`, hidden since `b` is its one scope,
/// when it is not `b`: the command writes
/// a dual workspace whole, so a one-side scope names repos it does not
/// write alone, and `p` a plain repo, which vc-x1 reads and does not
/// write. `rename`'s side is said by CURRENT, and the message says so.
pub fn refuse_scope(verb: &str, scope: Option<&RepoScope>) -> Result<(), String> {
    let letter = match scope {
        None => return Ok(()),
        Some(RepoScope::Sides(s)) if s.is_both() => return Ok(()),
        Some(RepoScope::Sides(s)) if s.has_bot() => "a",
        Some(RepoScope::Sides(_)) => "w",
        Some(RepoScope::Por) => "p",
    };
    let why = match (letter, verb) {
        ("p", _) => "a plain repo is read by vc-x1, not written",
        (_, "rename") => {
            "the side rename renames is said by CURRENT, the workspace's root or its agent \
             directory"
        }
        _ => "its two repos go together",
    };
    Err(format!(
        "repo {verb} -s {letter}: a repo command writes a dual workspace whole, so `-s b`, the \
         default, is its one scope: {why}"
    ))
}

/// The `repo` command and its subcommand.
#[derive(Args, Debug)]
pub struct RepoArgs {
    #[command(subcommand)]
    pub command: RepoCommand,
}

/// The `repo` subcommands.
#[derive(Subcommand, Debug)]
pub enum RepoCommand {
    /// Remove a workspace from this machine
    #[command(
        long_about = "Remove a workspace from this machine: the work repo's directory, \
        the agent repo's when it is outside, and the Claude Code symlink when it points at the \
        agent repo. --local-remotes also removes the bare repos the origins are when they are \
        paths here, and a remote reached by a URL is never touched. What removes the last copy is \
        refused, changes in the work @, commits that are not pushed, and, with --local-remotes, the remotes \
        themselves, and --force deletes anyway, the refusal naming the command. \
        --only-local-remotes removes the bare repos alone and keeps the workspace. With the \
        workspace gone already, PATH where it was, either flag finds its remotes by name. Either \
        flag takes the remotes' directory, the user config's `[default] local-remotes` without \
        one, and a remote that is not in it is refused. --yes answers the \
        question and no refusal. The plan is printed first, and --dry-run prints it alone."
    )]
    Delete(delete::DeleteArgs),
    /// Give a workspace, or its agent side alone, a new name
    #[command(
        long_about = "Give a workspace, or its agent side alone, a new name. CURRENT says which: \
        the workspace's root renames the workspace, its agent following, and its agent directory \
        the agent side alone. NEW is the local name, a directory's, and the remote's is derived \
        from it unless --remote names it, NEW left off with --remote renaming the remote alone. \
        The names not given follow the work directory's name when they are it plus a suffix, and \
        are kept and listed otherwise. Both origin URLs, the config's names for them, and the \
        Claude Code symlink follow, and each URL left is recorded as a former name, which check \
        desc reads in older commits. Changes in the work @, commits not pushed, a new name taken, a name GitHub \
        would change, and an origin neither GitHub nor a bare repo here refuse it before anything \
        changes. The plan is printed first, and --dry-run prints it alone."
    )]
    Rename(rename::RenameArgs),
    /// Move a workspace to another directory, its name kept
    #[command(
        long_about = "Move a workspace into DIR, its name kept: the work repo's directory \
        with the agent repo inside it, an origin that is a relative path rewritten for the new \
        place, and the Claude Code symlink made for the new root. No remote is touched. DIR \
        missing or inside the workspace, the workspace or its Claude Code symlink there already, \
        another filesystem, and an agent repo outside the work repo refuse it before anything moves. The plan is printed first, and --dry-run \
        prints it alone."
    )]
    Move(relocate::MoveArgs),
}

impl RepoArgs {
    /// Run the subcommand asked for.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            RepoCommand::Delete(args) => args.dispatch(ctx),
            RepoCommand::Rename(args) => args.dispatch(ctx),
            RepoCommand::Move(args) => args.dispatch(ctx),
        }
    }
}
