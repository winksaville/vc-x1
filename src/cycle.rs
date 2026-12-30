//! The `cycle` subcommand: a cycle's stages, each a subcommand of its
//! own, beside [`rung`]'s acts. The bookmark is [`crate::open`]'s to
//! make, the commits [`crate::commit`]'s, and the Land
//! [`crate::land`]'s, none of which is a command of its own for a
//! cycle.
//!
//! - `plan` opens a cycle: the bookmark first, on the work `@`, as
//!   [`crate::open`] makes it, then the cycle's record, the edits
//!   [`record`] plans. Everything is planned and checked before
//!   anything is made, so a refusal leaves the workspace as it was.
//! - `ladder` makes `zTOC.md`'s ladder from the rung headings in
//!   `TODO.md`, each `(done)` computed from the commits on the cycle's
//!   branch and a `(current)` kept, so a rung is written once and no
//!   marker is typed. [`rung`] starts a rung and commits it.
//! - `close` and `land` make the closing and the Land, by `rung commit`'s
//!   and `land`'s own code, `close --land` chaining the two, and `push`
//!   publishes. `status` reads where the cycle stands.
//! - The record is the agent-files' shape and not the work's, so the
//!   tool writes it without knowing the work. The version is the
//!   project's, and no stage bumps it, `rung next --ver` running the
//!   project's own bump.

pub(crate) mod aside;
mod ask;
pub(crate) mod describe;
pub(crate) mod ff;
pub(crate) mod link;
pub(crate) mod marks;
mod pending;
pub(crate) mod record;
mod reshape;
pub(crate) mod reword;
pub(crate) mod rung;
mod squash;

use std::path::PathBuf;

use clap::{Args, Subcommand};
use log::{debug, info, warn};

use crate::context::Context;
use crate::jj;
use crate::logging::VC;
use crate::open::OpenParams;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::SCOPE_DEFAULT;
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::SubcommandRunner;

/// Run a cycle's stages.
#[derive(Args, Debug)]
pub struct CycleArgs {
    #[command(subcommand)]
    pub command: CycleCommand,
}

/// The end of each stage's help: where to read more.
const MORE: &str = concat!(
    "See: ",
    env!("VC_X1_REFERENCE_BASE"),
    "/blob/HEAD/README.md#cycle\n\
     Examples: ",
    env!("VC_X1_REFERENCE_BASE"),
    "/blob/HEAD/README.md#cycle-examples\n\
     Recipes: ",
    env!("VC_X1_REFERENCE_BASE"),
    "/blob/HEAD/AGENTS.md#recipes"
);

/// The `cycle` subcommands, its stages.
#[derive(Subcommand, Debug)]
pub enum CycleCommand {
    /// Plan a cycle: `start` makes the bookmark and the record, `commit` commits the plan
    #[command(long_about = "\
        Plan a cycle, in two steps:\n\n\
        \x20 - `start` makes the cycle's bookmarks and its record in TODO.md. You\n\
        \x20   then write the plan there, with a heading for each rung.\n\
        \x20 - `commit` commits the plan, the cycle's opening.\n\n\
        After it:\n\n\
        \x20 - `rung next` and `rung commit` run each rung, and `cycle close` ends\n\
        \x20   the cycle\n\
        \x20 - for a one-off, do the work after `start`, and `cycle squash` makes\n\
        \x20   it the cycle's one commit", after_help = MORE)]
    Plan(PlanArgs),

    /// Make zTOC.md's ladder from the rung headings in TODO.md
    #[command(long_about = "\
        Make the ladder in zTOC.md from the rung headings in TODO.md, so that a\n\
        rung is written once. Run it after you change the headings.\n\n\
        The headings are the `##### ` ones under `#### Rungs` of the cycle in\n\
        progress. The first is the opening, and the last the closing.\n\n\
        Each rung is a line, in the order of the headings:\n\n\
        \x20 - `(done)`, with its number: a commit of the cycle has its title\n\
        \x20 - `(current)`: `rung next` started it, and the next is not started\n\
        \x20 - its link alone: not started\n\n\
        A cycle of one commit is one line with no link.\n\n\
        Refused, with nothing changed:\n\n\
        \x20 - a commit of the cycle has a title that is no rung's\n\
        \x20 - a rung is written twice, or has the cycle's own title\n\
        \x20 - there is one heading alone, so no closing\n\
        \x20 - a heading with too few `#` ends the list of rungs early\n\
        \x20 - the ladder in zTOC.md has a line that is no rung\n\n\
        A done rung below one that is not done is a warning.", after_help = MORE)]
    Ladder(Where),

    /// Say where the cycle stands, changing nothing
    #[command(long_about = "\
        Say where the cycle stands. It changes nothing.\n\n\
        \x20 - the title, and the bookmark and if it is on the work @\n\
        \x20 - how many commits the cycle has, and how many are not pushed\n\
        \x20 - the ladder, and a note when that of zTOC.md differs\n\
        \x20 - the command that comes next\n\n\
        What another command would refuse is said here too.", after_help = MORE)]
    Status(Where),

    /// Close the cycle: a trapezoid on TARGET, --linear, or --squash one commit
    #[command(long_about = "\
        Close the cycle: make its last commit, the closing, in the shape you\n\
        pick.\n\n\
        \x20 vc cycle close main       # a trapezoid from `main`\n\
        \x20 vc cycle close            # a trapezoid from the opening\n\
        \x20 vc cycle close --linear   # no merge\n\
        \x20 vc cycle close --squash   # one commit\n\n\
        Run the acceptance check first. The last line names the shape made:\n\n\
        \x20 cycle close: 'feat: y' is closed, a trapezoid from 'main'\n\n\
        The shapes:\n\n\
        \x20 - a trapezoid from a target: the closing is a merge of the target,\n\
        \x20   where it is now, and the last rung. `git log --first-parent` then\n\
        \x20   shows one commit for each cycle.\n\
        \x20 - a trapezoid from the opening: for when you have picked no target.\n\
        \x20   The cycle needs a rung.\n\
        \x20 - linear: the closing is a plain commit on the last rung\n\
        \x20 - one commit: see `cycle squash --help`\n\n\
        Run it again, from an empty @ on the closing, to change the shape of a\n\
        closed cycle until it lands:\n\n\
        \x20 - the closing keeps its text and its change id, so its partner still\n\
        \x20   names it\n\
        \x20 - `cycle close main` takes in the work of a `main` that moved, and\n\
        \x20   another shape leaves it out. Then validate again.\n\
        \x20 - one commit has no other shape, since its rungs are gone\n\n\
        What goes into the closing:\n\n\
        \x20 - what the work @ holds\n\
        \x20 - the record, moved to `## Closed` in TODO.md, and the ladder, every\n\
        \x20   rung done\n\
        \x20 - its title: --title, or the last heading under `#### Rungs`\n\
        \x20 - its body: --body, or the one on the work @, or `[closing] body` of\n\
        \x20   the config\n\n\
        In the same command:\n\n\
        \x20 - --land lands it, on TARGET, or on the one that --land names\n\
        \x20 - --push publishes the target with --land, and without it the cycle's\n\
        \x20   bookmark, a draft\n\n\
        Refused, with nothing changed:\n\n\
        \x20 - a rung is started and not committed, or the opening is not made\n\
        \x20 - edits of a rung are set aside, by `rung stop --aside`\n\
        \x20 - a TARGET that is one of the cycle's own two bookmarks\n\
        \x20 - the version is the one before, when the config has `[version]`.\n\
        \x20   --same-version allows it.\n\
        \x20 - on a closed cycle: a merge that conflicts, a head of --join that\n\
        \x20   the new shape would drop, and a cycle that is landed\n\n\
        -s is `b`, both repos, its default in a dual workspace, `w`, the work\n\
        repo alone, or `p`, a plain repo. `w` is refused with --squash and\n\
        --land.", after_help = MORE)]
    Close(CloseArgs),

    /// Land the closed cycle on TARGET
    #[command(long_about = "\
        Land a closed cycle on TARGET: the target moves forward to the cycle's\n\
        last commit.\n\n\
        \x20 vc cycle land main            # on this machine alone\n\
        \x20 vc cycle land main --push     # and publish it\n\
        \x20 vc cycle land main --dry-run  # say what it would do\n\n\
        What it does:\n\n\
        \x20 - commits the agent @ first, when a commit of the cycle has no agent\n\
        \x20   partner yet\n\
        \x20 - moves the target forward, and never backward or sideways\n\
        \x20 - deletes the cycle's two bookmarks. --skip keeps them, here, on\n\
        \x20   origin, or both.\n\
        \x20 - with --push, publishes the target, and deletes the cycle's\n\
        \x20   bookmarks on origin\n\n\
        When the target moved after the cycle started, it is refused. The ways\n\
        on:\n\n\
        \x20 - `cycle close <TARGET>` takes the target's new work into the closing.\n\
        \x20   Validate it, and land again.\n\
        \x20 - --merge makes a merge commit and lands that. No test ran on it. Its\n\
        \x20   text is --title and --body, and a merge that conflicts is undone.\n\n\
        Refused too:\n\n\
        \x20 - a cycle that is still in progress\n\
        \x20 - a target that is behind origin's, which `vc sync` brings up to\n\
        \x20   date, that has diverged from it, or that origin does not have\n\n\
        -s is `b`, both repos, its default in a dual workspace, or `p`, a\n\
        plain repo.", after_help = MORE)]
    Land(LandArgs),

    /// Fast-forward TARGET to the closed cycle, and delete its bookmark locally
    #[command(long_about = "\
        Move TARGET forward to a closed cycle, and delete the cycle's bookmarks\n\
        here. It is the middle step of `cycle land`, for when you want each\n\
        step on its own.\n\n\
        \x20 vc cycle ff main         # to the cycle's closing\n\
        \x20 vc cycle ff main <REV>   # to another commit\n\n\
        It makes no commit and pushes nothing. `cycle push` publishes the\n\
        target, and deletes the cycle's bookmarks on origin, when they are\n\
        named for the cycle's title.\n\n\
        Refused, with nothing moved:\n\n\
        \x20 - a cycle in progress, when no REV is given\n\
        \x20 - a TARGET that moved after the cycle started. `cycle close <TARGET>`\n\
        \x20   takes its new work into the closing.\n\
        \x20 - a commit with conflicts among those the target would move over\n\
        \x20 - with -s b, an agent `main` that is behind the partner of REV\n\n\
        -s is `b`, both repos, its default in a dual workspace, or `p`, a\n\
        plain repo.", after_help = MORE)]
    Ff(FfArgs),

    /// Make the cycle one commit, under its bare title
    #[command(long_about = "\
        Squash a cycle into one commit, and close it if it is still open.\n\
        `cycle close --squash` does the same.\n\n\
        \x20 vc cycle squash                      # your editor asks for the body\n\
        \x20 vc cycle squash --body \"The problem.\" --body \"Solution: the fix.\"\n\
        \x20 vc cycle squash --dry-run --body x   # say what it would do\n\n\
        Its last line says what was done:\n\n\
        \x20 cycle squash: 3 commits are now 1, 'feat: y'\n\n\
        What goes into the one commit, by where the cycle is:\n\n\
        \x20 - with rungs: the opening, every rung, and the work @\n\
        \x20 - closed and not landed: the same, and the closing. Run it from an\n\
        \x20   empty @ on the closing.\n\
        \x20 - with no commit yet, a one-off: the work @\n\n\
        The body is the first of these that there is:\n\n\
        \x20 - --body, each a paragraph, or @PATH to read one from a file\n\
        \x20 - --default-body, a pointer at the record alone\n\
        \x20 - for a one-off, the body on the work @\n\
        \x20 - what you save in your editor, which opens on the bodies of the\n\
        \x20   rungs. An emptied text changes nothing.\n\n\
        The links are kept. The one commit has the opening's change id, and\n\
        each agent commit that named a rung names it instead. Only the\n\
        descriptions of the agent commits change, not their number.\n\n\
        After it:\n\n\
        \x20 - validate and install again, since the last build was made from a\n\
        \x20   commit that is gone\n\
        \x20 - `cycle land <TARGET>` lands it. Nothing is pushed by the squash,\n\
        \x20   and if a rung was pushed, the next draft push is a forced one.\n\n\
        Refused, with nothing changed:\n\n\
        \x20 - a rung is started and not committed\n\
        \x20 - a remote bookmark other than the cycle's reaches one of its work\n\
        \x20   commits, its history published\n\
        \x20 - an agent commit to rewrite is on main@origin. --force rewrites it,\n\
        \x20   and the next agent push is then a forced one.\n\
        \x20 - it was closed as a trapezoid, and the target had moved after the\n\
        \x20   opening: `cycle close` leaves the target's work out first\n\n\
        -s is `b`, both repos, its default in a dual workspace, or `p`, a\n\
        plain repo.", after_help = MORE)]
    Squash(SquashArgs),

    /// Publish what the cycle's state calls for
    #[command(long_about = "\
        Push what the cycle has ready, by where the cycle is:\n\n\
        \x20 - in progress, or closed and not landed: the cycle's two bookmarks, a\n\
        \x20   draft\n\
        \x20 - landed here: the target, and the cycle's bookmarks on origin are\n\
        \x20   deleted, when they are named for the cycle's title\n\
        \x20 - nothing to push: it says so\n\n\
        Every check is made before anything is sent. A push is forced when it\n\
        drops commits that origin has, as after a pushed rung is rewritten:\n\n\
        \x20 - a draft's: it asks you, and --yes answers\n\
        \x20 - the agent `main`'s, sent with a target: the same\n\
        \x20 - a target's: refused always\n\n\
        When the work repo's push is made and the agent repo's fails, it says\n\
        what is left and the command that sends it.\n\n\
        -s is `b`, both repos, its default in a dual workspace, or `p`, a\n\
        plain repo.", after_help = MORE)]
    Push(PushArgs),
}

/// Where, and the cycle's bookmark when it is not found, the arguments
/// every stage and every rung act shares.
#[derive(Args, Debug)]
pub struct Where {
    /// The cycle's bookmark, in place of that of the cycle whose commits
    /// hold the work `@` or `@-`. For `cycle plan start`, the name of the
    /// new one [default: the title's slug]. Bare, for `rung commit` with
    /// no cycle in progress, the title's slug, made or moved for it
    #[arg(
        long,
        value_name = "NAME",
        num_args = 0..=1,
        default_missing_value = "",
        add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names)
    )]
    pub bookmark: Option<String>,

    /// Where: a path in the workspace, its root or either repo, or a
    /// plain repo [default: the current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Say what would be done, and do none of it
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// The refusal of a `--bookmark` with no name where only a name will do.
const BARE_BOOKMARK: &str = "--bookmark: a bare --bookmark is for `rung commit` with no cycle in \
     progress, the title's slug: name the bookmark, --bookmark <NAME>";

impl Where {
    /// The cycle this names, and the agent repo of a dual workspace.
    pub(crate) fn running(&self) -> Result<(Running, Option<PathBuf>), String> {
        if self.bookmark.as_deref() == Some("") {
            return Err(BARE_BOOKMARK.into());
        }
        self.running_bare()
    }

    /// As [`Where::running`], a bare `--bookmark` taken as none, for the
    /// one act that reads it, `rung commit` with no cycle in progress.
    pub(crate) fn running_bare(&self) -> Result<(Running, Option<PathBuf>), String> {
        let (work, agent) = resolve_repos(self.repo.as_deref())?;
        Ok((
            Running {
                work,
                bookmark: self.bookmark.clone().filter(|b| !b.is_empty()),
                dry_run: self.dry_run.value,
            },
            agent,
        ))
    }

    /// The one repo that `-R`, or the current directory, is in, for
    /// `rung commit -s p`: a side of a dual workspace too, and `true` when
    /// it is one. A bare `--bookmark` is taken as none.
    pub(crate) fn one_repo(&self) -> Result<(Running, bool), String> {
        let start = match &self.repo {
            Some(p) => p
                .canonicalize()
                .map_err(|e| format!("-R '{}': {e}", p.display()))?,
            None => std::env::current_dir().map_err(|e| e.to_string())?,
        };
        let work = start
            .ancestors()
            .find(|d| d.join(".jj").is_dir())
            .ok_or_else(|| format!("-s p: '{}' is in no jj repo", start.display()))?
            .to_path_buf();
        let is_side = crate::pair::resolve_pair(Some(&work))
            .is_ok_and(|pair| pair.work == work || pair.agent == work);
        Ok((
            Running {
                work,
                bookmark: self.bookmark.clone().filter(|b| !b.is_empty()),
                dry_run: self.dry_run.value,
            },
            is_side,
        ))
    }
}

/// Which repos a stage that writes takes, `b` by default in a dual workspace.
#[derive(Args, Debug)]
pub struct Scope {
    /// Which repos: `b|both` a dual workspace's pair, `w|work`
    /// the work half with the agent half left to push, and `p|por` a
    /// plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "both", "por"]),
        help = format!(
            "Which repos: `b|both` or `p|por`, and `w|work` for a `cycle close` with no --squash \
             and no --land {SCOPE_DEFAULT}"
        )
    )]
    pub scope: Option<RepoScope>,
}

/// `cycle plan`'s arguments.
#[derive(Args, Debug)]
pub struct PlanArgs {
    #[command(subcommand)]
    pub command: PlanCommand,
}

/// The `cycle plan` subcommands.
#[derive(Subcommand, Debug)]
pub enum PlanCommand {
    /// Start a plan: make its two bookmarks on the work `@`, then write its record
    #[command(long_about = "\
        Start a cycle: make its two bookmarks on the work @, and its record.\n\n\
        \x20 vc cycle plan start                      # your editor asks\n\
        \x20 vc cycle plan start --title \"feat: y\"\n\
        \x20 vc cycle plan start --title \"feat: y\" --ver 1.2.0-0\n\n\
        The bookmarks, kept local:\n\n\
        \x20 - <name>, from the title or --bookmark, moves to each commit that the\n\
        \x20   cycle makes\n\
        \x20 - <name>.opening stays on the opening\n\n\
        The record:\n\n\
        \x20 - in TODO.md, what `## Closed` holds is deleted, and the `## Todo`\n\
        \x20   entry of that title is moved to `## In Progress`. With no such\n\
        \x20   entry you get an empty record.\n\
        \x20 - in zTOC.md, the ladder is the opening and the closing\n\
        \x20 - either file is made when it is not there\n\n\
        The work @ gets the opening's title and --body, so `jj st` shows the\n\
        cycle. `rung describe` changes them. --ver sets the version last, by\n\
        the config's `[version] bump`.\n\n\
        With no --title, your editor asks for the title and the body, and\n\
        offers the first `## Todo` entry. An emptied text starts nothing.\n\n\
        Refused, with nothing changed: a cycle in progress, and a name in use.\n\n\
        --no-record makes the two bookmarks alone, and so does --bookmark with\n\
        no --title. Of the other `cycle` commands, only `land` and `ff` take\n\
        such a branch.\n\n\
        -s says whose @ gets the text: `b`, both repos, its default in a dual\n\
        workspace, `w`, the work repo alone, or `p`, a plain repo. Nothing is\n\
        committed or pushed.", after_help = MORE)]
    Start(PlanStartArgs),

    /// Commit the plan: the ladder made from its headings, then the opening committed
    #[command(long_about = "\
        Commit the plan, the cycle's opening.\n\n\
        \x20 vc cycle plan commit\n\
        \x20 vc cycle plan commit --push   # and push the cycle, a draft\n\n\
        \x20 - The ladder in zTOC.md is made from the rung headings, as `cycle\n\
        \x20   ladder` does, with the opening `(current)` until `rung next`.\n\
        \x20 - The title is the first heading under `#### Rungs`.\n\
        \x20 - The body is --body, or the one on the work @, or `[opening] body`\n\
        \x20   of the config.\n\n\
        Refused when the opening is made already.\n\n\
        -s is `b`, both repos, its default in a dual workspace, `w`, the work\n\
        repo alone, or `p`, a plain repo.", after_help = MORE)]
    Commit(PlanCommitArgs),
}

/// `cycle plan start`'s arguments.
#[derive(Args, Debug)]
pub struct PlanStartArgs {
    /// The bare cycle title, a Conventional Commit: the bookmark is its
    /// slug, and the record is written under it [default: asked for in
    /// your editor, the first `## Todo` entry's offered]
    #[arg(long, value_name = "STR")]
    pub title: Option<String>,

    /// Repeatable, a paragraph each or @PATH for a file: the opening's
    /// body, wrapped at 75 columns [default: the one on the work `@`, else
    /// `[opening] body`]
    #[arg(
        long,
        value_name = "STR|@PATH",
        requires = "title",
        conflicts_with = "no_record"
    )]
    pub body: Vec<String>,

    /// Make the two bookmarks alone and write no record
    #[arg(long)]
    pub no_record: bool,

    /// Which repos' @ is described: `b|both` a dual workspace's two,
    /// `w|work` the work repo's alone, and `p|por` a plain repo's
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        conflicts_with = "no_record",
        value_parser = repo_scope_parser(&["work", "both", "por"]),
        help = format!("Whose @ is described: `w|work`, `b|both`, or `p|por` {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    /// The opening's version, set by the config's `[version] bump` once
    /// the record is written [default: the version left as it is]
    #[arg(long, value_name = "VERSION")]
    pub ver: Option<String>,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle plan commit`'s arguments.
#[derive(Args, Debug)]
pub struct PlanCommitArgs {
    /// Which repos: `b|both` a dual workspace's pair,
    /// `w|work` the work half with the agent half left to push, and
    /// `p|por` a plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "both", "por"]),
        help = format!("Which repos: `w|work`, `b|both`, or `p|por` {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    /// Repeatable, each a paragraph: the opening's body, or @PATH to
    /// read it from a file, wrapped at 75 columns [default: the one on the
    /// work `@`, else `[opening] body`]
    #[arg(long, value_name = "STR|@PATH")]
    pub body: Vec<String>,

    /// Publish the cycle's bookmark once committed, a draft push
    #[arg(long)]
    pub push: bool,

    /// Commit although the version's line is unchanged
    #[arg(long)]
    pub same_version: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle close`'s arguments.
#[derive(Args, Debug)]
pub struct CloseArgs {
    /// The target, the trapezoid's first parent, read where it is now
    /// [default: the cycle's opening is the first parent]
    #[arg(value_name = "TARGET", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names))]
    pub target: Option<String>,

    /// Make the cycle one commit: its rungs, and a closing already made,
    /// squashed into the opening
    #[arg(long, conflicts_with_all = ["target", "linear", "join", "dead_end", "title"])]
    pub squash: bool,

    /// Make the closing a plain commit on the ladder, no merge
    #[arg(long, conflicts_with = "target")]
    pub linear: bool,

    /// Repeatable, or a comma-separated list: other heads joined, each a
    /// parent of the closing after @'s own
    #[arg(long, value_name = "REV", value_delimiter = ',')]
    pub join: Vec<String>,

    #[command(flatten)]
    pub scope: Scope,

    /// The closing's title [default: the last heading under `#### Rungs`
    /// on a ladder]
    #[arg(long, value_name = "STR")]
    pub title: Option<String>,

    /// Repeatable, each a paragraph: the commit's body, the problem and
    /// its solution, or @PATH to read it from a file, wrapped at 75
    /// columns [default: for a ladder's closing the one on the work `@`,
    /// else `[closing] body`, and with --squash your editor asks]
    #[arg(long, value_name = "STR|@PATH")]
    pub body: Vec<String>,

    /// With --squash, give the one commit the default body, `[closing]
    /// body`, a pointer at the record, in place of --body
    #[arg(long, conflicts_with = "body")]
    pub default_body: bool,

    /// With --squash alone: rewrite agent commits that are on
    /// `main@origin`, which is refused without it. The next agent push is
    /// then a forced one
    #[arg(long)]
    pub force: bool,

    /// With --push and no --land: answer yes when it asks about a forced
    /// push of the draft, as after a pushed rung is rewritten
    #[arg(long)]
    pub yes: bool,

    /// Close the cycle as a dead end: its closing's title ending
    /// " (dead-end closing)"
    #[arg(long)]
    pub dead_end: bool,

    /// Land the closing in the same invocation, as `cycle land` does:
    /// bare, on TARGET
    #[arg(
        long,
        value_name = "TARGET",
        num_args = 0..=1,
        default_missing_value = "",
        help_heading = "Land"
    )]
    pub land: Option<String>,

    /// With `--land`, which side of the cycle's bookmark is kept:
    /// `local`, `remote`, or `both`, none deleted
    #[arg(
        long,
        value_enum,
        value_name = "SIDE",
        requires = "land",
        help_heading = "Land"
    )]
    pub skip: Option<crate::land::Skip>,

    /// With `--land`, also delete the bookmarks on the commits strictly
    /// between the target and the cycle's last commit
    #[arg(long, requires = "land", help_heading = "Land")]
    pub delete_intermediate_bookmarks: bool,

    /// Publish: the cycle's bookmark, a draft push, or with `--land`
    /// the target. A draft push that fails leaves the cycle closed, and
    /// `cycle push` sends it
    #[arg(long)]
    pub push: bool,

    /// Commit although the version's line is unchanged
    #[arg(long)]
    pub same_version: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle land`'s arguments.
#[derive(Args, Debug)]
pub struct LandArgs {
    /// The target, the bookmark the cycle lands on
    #[arg(value_name = "TARGET", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names))]
    pub target: String,

    #[command(flatten)]
    pub scope: Scope,

    /// Join a target that moved by a merge commit, the target its first
    /// parent and the cycle's last commit its second, made and then
    /// landed, a tree no rung validated [default: a target that moved is
    /// refused]
    #[arg(long)]
    pub merge: bool,

    /// With `--merge`, the merge commit's title
    #[arg(long, value_name = "STR", requires = "merge")]
    pub title: Option<String>,

    /// Repeatable, each a paragraph: with `--merge`, the merge commit's
    /// body, or @PATH to read it from a file, wrapped at 75 columns
    #[arg(long, value_name = "STR|@PATH", requires = "merge")]
    pub body: Vec<String>,

    /// Which side of the cycle's bookmark is kept: `local`, `remote`, or
    /// `both`, none deleted
    #[arg(long, value_enum, value_name = "SIDE")]
    pub skip: Option<crate::land::Skip>,

    /// Also delete the bookmarks on the commits strictly between the
    /// target and the cycle's last commit, a stack of cycles landing
    /// together [default: named as merged and kept]
    #[arg(long)]
    pub delete_intermediate_bookmarks: bool,

    /// Publish the target, and delete the cycle's bookmark on origin
    #[arg(long)]
    pub push: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle ff`'s arguments.
#[derive(Args, Debug)]
pub struct FfArgs {
    /// The target, the bookmark fast-forwarded
    #[arg(value_name = "TARGET", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names))]
    pub target: String,

    /// The commit the target moves to, a revset of one [default: the
    /// closed cycle's closing]
    #[arg(value_name = "REV")]
    pub rev: Option<String>,

    #[command(flatten)]
    pub scope: Scope,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle squash`'s arguments.
#[derive(Args, Debug)]
pub struct SquashArgs {
    #[command(flatten)]
    pub scope: Scope,

    /// Repeatable, each a paragraph: the one commit's body, the problem
    /// and its solution, or @PATH to read it from a file, wrapped at 75
    /// columns [default: your editor asks]
    #[arg(long, value_name = "STR|@PATH")]
    pub body: Vec<String>,

    /// Give the one commit the default body, `[closing] body`, a pointer
    /// at the record, in place of --body
    #[arg(long, conflicts_with = "body")]
    pub default_body: bool,

    /// Rewrite agent commits that are on `main@origin`, which is refused
    /// without it. The next agent push is then a forced one
    #[arg(long)]
    pub force: bool,

    /// Commit although the version's line is unchanged
    #[arg(long)]
    pub same_version: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle push`'s arguments.
#[derive(Args, Debug)]
pub struct PushArgs {
    #[command(flatten)]
    pub scope: Scope,

    /// Answer yes when it asks about a forced push, one that drops commits
    /// from origin: a draft's, as after a pushed rung is rewritten, or the
    /// agent `main`'s. A target's push is never forced
    #[arg(long)]
    pub yes: bool,

    #[command(flatten)]
    pub at: Where,
}

/// `cycle plan`'s inputs: the bookmark's, as [`crate::open::open`]
/// takes them, and the title the record is written under, `None` when
/// no record is.
#[derive(Debug)]
pub struct OpenCycle {
    pub open: OpenParams,
    pub record: Option<String>,
    /// The opening's body, `None` for the one the work `@` has or the
    /// default.
    pub body: Option<String>,
    /// The agent repo whose `@` gets a copy of the work `@`'s
    /// description, `None` for `-s w` and for a plain repo.
    pub copy_to: Option<PathBuf>,
    /// Whether the plan ends saying what comes next, a plan of its own
    /// and not one a commit follows in the same invocation.
    pub hint: bool,
    /// The opening's version, set once the record is written.
    pub ver: Option<String>,
}

/// The cycle a stage after `cycle plan` works on: its work repo and
/// the bookmark named, the title's slug when none is.
#[derive(Debug, Clone)]
pub struct Running {
    pub work: PathBuf,
    pub bookmark: Option<String>,
    pub dry_run: bool,
}

/// A rung's commit's inputs, `rung commit`'s and `cycle close`'s: the
/// cycle, the repos the commit is made in, and the title and body
/// given.
#[derive(Debug, Clone)]
pub struct CommitRung {
    pub running: Running,
    /// The agent repo, and whether its commit is made now, `None` for
    /// a plain repo.
    pub agent: Option<(PathBuf, bool)>,
    pub title: Option<String>,
    pub body: Option<String>,
    pub push: bool,
    pub same_version: bool,
    /// Who answers a draft push that would be forced, a pushed rung
    /// rewritten: asked, `--yes` answering, and refused where the push
    /// is no draft's.
    pub forced: crate::common::ForcedPush,
}

/// The shape a cycle is closed in. The first three are one closing commit,
/// each with other parents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shape {
    /// A trapezoid from the target: the target, and the last rung.
    Target(String),
    /// A trapezoid from the opening: the opening, and the last rung.
    Opening,
    /// No merge: the last rung.
    Linear,
    /// The cycle made one commit.
    One,
}

impl Shape {
    /// The target of a trapezoid that has one.
    fn target(&self) -> Option<&str> {
        match self {
            Shape::Target(t) => Some(t),
            _ => None,
        }
    }

    /// The shape as a message says it.
    fn said(&self) -> String {
        match self {
            Shape::Target(t) => format!("a trapezoid from '{t}'"),
            Shape::Opening => "a trapezoid from its opening".to_string(),
            Shape::Linear => "linear".to_string(),
            Shape::One => "one commit".to_string(),
        }
    }
}

/// `cycle close`'s inputs: the commit's, as a rung's, and the
/// closing's shape.
#[derive(Debug, Clone)]
pub struct CloseCycle {
    pub rung: CommitRung,
    /// The other heads joined, each a revision of one commit.
    pub heads: Vec<String>,
    pub shape: Shape,
    pub default_body: bool,
    pub dead_end: bool,
    /// The Land that follows the closing, in the same invocation.
    pub land: Option<LandCycle>,
}

/// `cycle close --squash`'s inputs: the single-step commit it ends in,
/// and whether agent commits `main@origin` reaches may be rewritten.
#[derive(Debug, Clone)]
pub struct SquashCycle {
    pub one: CloseCycle,
    pub force: bool,
    /// The command asked for, `cycle squash` or `cycle close --squash`,
    /// which the squash's lines name.
    pub label: &'static str,
}

/// `cycle land`'s inputs: the cycle's work repo, the agent repo of a
/// dual workspace, and the target.
#[derive(Debug, Clone)]
pub struct LandCycle {
    pub running: Running,
    pub agent: Option<PathBuf>,
    pub dest: String,
    pub merge: bool,
    pub skip: Option<crate::land::Skip>,
    pub delete_intermediate: bool,
    pub push: bool,
    /// The merge commit's title and body, when given.
    pub title: Option<String>,
    pub body: Option<String>,
}

/// `cycle push`'s inputs: the cycle and the repos a push publishes.
#[derive(Debug)]
pub struct PushCycle {
    pub running: Running,
    pub agent: Option<PathBuf>,
    /// Who answers a draft's push that would be forced, and the agent
    /// `main`'s with a target's: asked, `--yes` answering, and refused
    /// by a Land's publish. A target's own push is never forced.
    pub forced: crate::common::ForcedPush,
}

/// Inputs to the cycle op, flat, owned, clap-free, a stage each.
#[derive(Debug)]
pub enum CycleParams {
    Open(OpenCycle),
    Ask(ask::AskCycle),
    PlanCommit(CommitRung),
    Ladder(Running),
    Close(CloseCycle),
    Squash(SquashCycle),
    Land(LandCycle),
    Ff(ff::FfCycle),
    Status(Running),
    Push(PushCycle),
}

/// The work repo and, in a dual workspace, the agent repo that `-R`
/// names, a plain repo having no agent.
fn resolve_repos(repo: Option<&std::path::Path>) -> Result<(PathBuf, Option<PathBuf>), String> {
    match crate::pair::resolve_pair(repo) {
        Ok(pair) => Ok((pair.work, Some(pair.agent))),
        Err(_) => {
            let repos = crate::common::resolve_scoped_repos(&RepoScope::Por, repo)
                .map_err(|e| e.to_string())?;
            match repos.as_slice() {
                [repo] => Ok((repo.clone(), None)),
                other => Err(format!("cycle: expected one repo, got {}", other.len())),
            }
        }
    }
}

/// A stage's `-s`, or its default when not given: `b` where there is
/// an agent repo and `p` where there is none, said by `info!` so a
/// default is never silent.
fn stage_scope(scope: Option<&RepoScope>, agent: Option<&PathBuf>, label: &str) -> RepoScope {
    if let Some(s) = scope {
        return s.clone();
    }
    if agent.is_some() {
        info!("{label}: -s b, the default");
        use crate::options_flags::scope::{Scope as Sides, Side};
        RepoScope::Sides(Sides(vec![Side::Work, Side::Bot]))
    } else {
        info!("{label}: -s p, the default");
        RepoScope::Por
    }
}

/// The agent repo a commit is made beside, and whether its commit is
/// made now, by `-s`, its default [`stage_scope`]'s: refused when it
/// asks for a pair where there is none or a plain commit where there
/// is one.
fn commit_scope(
    scope: Option<&RepoScope>,
    agent: Option<PathBuf>,
    label: &str,
) -> Result<Option<(PathBuf, bool)>, String> {
    let scope = stage_scope(scope, agent.as_ref(), label);
    match (&scope, agent) {
        (RepoScope::Por, None) => Ok(None),
        (RepoScope::Por, Some(_)) => Err(format!(
            "{label} -s p: this is a dual workspace, whose rung is a pair: -s b or -s w"
        )),
        (RepoScope::Sides(_), None) => Err(format!(
            "{label}: this is a plain repo, with no agent repo to pair with: -s p"
        )),
        (RepoScope::Sides(sides), Some(agent)) => Ok(Some((agent, sides.is_both()))),
    }
}

/// The agent repo whose `@` is described with the work `@`, by `-s`:
/// `None` for `-s w` and for a plain repo.
fn copy_scope(
    scope: Option<&RepoScope>,
    agent: Option<PathBuf>,
    label: &str,
) -> Result<Option<PathBuf>, String> {
    if matches!(scope, Some(RepoScope::Sides(s)) if !s.has_work()) {
        return Err(format!(
            "{label} -s a: the work @ is described first, and the agent @ gets a copy: -s b or \
             -s w"
        ));
    }
    Ok(commit_scope(scope, agent, label)?.and_then(|(agent, both)| both.then_some(agent)))
}

/// The agent repo a publishing stage takes, by `-s`: the work half
/// alone is refused, since it would publish trailers naming agent
/// commits not yet published.
fn publish_scope(
    scope: Option<&RepoScope>,
    agent: Option<PathBuf>,
    label: &str,
) -> Result<Option<PathBuf>, String> {
    let scope = stage_scope(scope, agent.as_ref(), label);
    if matches!(&scope, RepoScope::Sides(s) if !s.is_both()) {
        return Err(format!(
            "{label} -s w: the work half alone would publish trailers naming agent commits its \
             agent half may not have published: -s b"
        ));
    }
    Ok(commit_scope(Some(&scope), agent, label)?.map(|(a, _)| a))
}

/// The sides `rung describe` writes, by `-s`, its default
/// [`stage_scope`]'s: whether the work repo is one, whether the agent
/// repo is one, and the workspace's agent repo. Refused when it asks
/// for a side the workspace does not have.
pub(crate) fn describe_scope(
    scope: Option<&RepoScope>,
    agent: Option<PathBuf>,
    label: &str,
) -> Result<(bool, bool, Option<PathBuf>), String> {
    let scope = stage_scope(scope, agent.as_ref(), label);
    match (&scope, agent) {
        (RepoScope::Por, None) => Ok((true, false, None)),
        (RepoScope::Por, Some(_)) => Err(format!(
            "{label} -s p: this is a dual workspace, whose commits are pairs: -s b, -s w, or -s a"
        )),
        (RepoScope::Sides(_), None) => Err(format!(
            "{label}: this is a plain repo, with no agent repo to pair with: -s p"
        )),
        (RepoScope::Sides(sides), Some(agent)) => {
            Ok((sides.has_work(), sides.has_bot(), Some(agent)))
        }
    }
}

/// A rung's commit's params, `rung commit`'s and `cycle close`'s alike,
/// the body read and neither the title nor the body blank, and a draft
/// push that would be forced asked about, `yes` answering it.
#[allow(clippy::too_many_arguments)]
fn rung_params(
    running: Running,
    agent: Option<PathBuf>,
    scope: Option<&RepoScope>,
    title: Option<&str>,
    body: &[String],
    push: bool,
    same_version: bool,
    yes: bool,
    label: &str,
) -> Result<CommitRung, String> {
    let body = crate::desc_helpers::read_bodies(body, label)?;
    if title.is_some_and(|t| t.trim().is_empty())
        || body.as_deref().is_some_and(|b| b.trim().is_empty())
    {
        return Err(format!("{label}: a --title or --body given is not blank"));
    }
    Ok(CommitRung {
        agent: commit_scope(scope, agent, label)?,
        running,
        title: title.map(|t| t.trim().to_string()),
        body,
        push,
        same_version,
        forced: if yes {
            crate::common::ForcedPush::Yes
        } else {
            crate::common::ForcedPush::Ask
        },
    })
}

/// `cycle plan`'s params, a subcommand's.
fn plan_params(a: &PlanArgs) -> Result<CycleParams, String> {
    match &a.command {
        PlanCommand::Start(s) => plan_start_params(s),
        PlanCommand::Commit(c) => {
            let (running, agent) = c.at.running()?;
            Ok(CycleParams::PlanCommit(rung_params(
                running,
                agent,
                c.scope.as_ref(),
                None,
                &c.body,
                c.push,
                c.same_version,
                // The opening is the cycle's first push, so none is
                // forced, and an ask answers what a terminal can.
                false,
                "cycle plan commit",
            )?))
        }
    }
}

/// `cycle plan start`'s params.
fn plan_start_params(a: &PlanStartArgs) -> Result<CycleParams, String> {
    let (running, agent) = a.at.running()?;
    if a.ver.as_deref().is_some_and(|v| v.trim().is_empty()) {
        return Err("cycle plan start: --ver is blank".into());
    }
    let ver = a.ver.as_deref().map(|v| v.trim().to_string());
    match (&a.title, &a.at.bookmark) {
        (None, None) if a.no_record => {
            return Err("cycle plan start: --title or --bookmark names the bookmark".into());
        }
        (None, None) => {
            return Ok(CycleParams::Ask(ask::AskCycle {
                copy_to: copy_scope(a.scope.as_ref(), agent.clone(), "cycle plan start")?,
                work: running.work,
                agent,
                ver,
                dry_run: running.dry_run,
            }));
        }
        (None, Some(_)) if a.scope.is_some() => {
            return Err(
                "cycle plan start: -s picks whose @ is described, and with --bookmark and no \
                 --title none is"
                    .into(),
            );
        }
        _ => {}
    }
    let bookmark = crate::open::bookmark_name(a.at.bookmark.as_deref(), a.title.as_deref())?;
    // With no record nothing is described, so a scope picks nothing.
    let copy_to = match a.title.is_some() && !a.no_record {
        true => copy_scope(a.scope.as_ref(), agent.clone(), "cycle plan start")?,
        false => None,
    };
    Ok(CycleParams::Open(OpenCycle {
        copy_to,
        open: OpenParams {
            work: running.work,
            agent,
            bookmark,
            dry_run: running.dry_run,
            label: "cycle plan",
        },
        record: match (&a.title, a.no_record) {
            (Some(t), false) => Some(t.trim().to_string()),
            _ => None,
        },
        body: crate::desc_helpers::read_bodies(&a.body, "cycle plan start")?,
        hint: true,
        ver,
    }))
}

/// `cycle close`'s params, its Land's with them when `--land` chains
/// one. The shape is a trapezoid, from TARGET or with none from the
/// opening, unless `--linear` or `--squash` says otherwise.
fn close_params(a: &CloseArgs) -> Result<CycleParams, String> {
    let label = if a.squash {
        "cycle close --squash"
    } else {
        "cycle close"
    };
    // clap counts a flag at its default as present, so `requires` cannot
    // say these need --squash.
    for (given, flag) in [(a.default_body, "--default-body"), (a.force, "--force")] {
        if given && !a.squash {
            return Err(format!(
                "cycle close {flag}: it is the one commit's, and needs --squash"
            ));
        }
    }
    if a.yes && (!a.push || a.land.is_some()) {
        return Err(format!(
            "{label} --yes: it answers a forced draft push, so it takes --push, and no --land, \
             whose push is never forced"
        ));
    }
    if a.squash && matches!(a.scope.scope.as_ref(), Some(RepoScope::Sides(s)) if !s.is_both()) {
        return Err(format!(
            "{label} -s w: the agent side is re-pointed with the work side: -s b, or -s p for a \
             plain repo"
        ));
    }
    let (running, agent) = a.at.running()?;
    let land = match a.land.as_deref() {
        Some(dest) => {
            let dest = match (dest, &a.target) {
                ("", Some(t)) => t.clone(),
                ("", None) => {
                    return Err(format!(
                        "{label} --land: a bare --land lands on the TARGET of `cycle close \
                         <TARGET>`, and none is given: --land <TARGET>"
                    ));
                }
                (d, _) => d.to_string(),
            };
            Some(LandCycle {
                agent: publish_scope(
                    a.scope.scope.as_ref(),
                    agent.clone(),
                    &format!("{label} --land"),
                )?,
                running: running.clone(),
                dest,
                merge: false,
                skip: a.skip,
                delete_intermediate: a.delete_intermediate_bookmarks,
                push: a.push,
                title: None,
                body: None,
            })
        }
        None => None,
    };
    let rung = rung_params(
        running,
        agent,
        a.scope.scope.as_ref(),
        a.title.as_deref(),
        &a.body,
        // With a Land the push is the Land's, the target's.
        a.push && land.is_none(),
        a.same_version,
        a.yes,
        label,
    )?;
    let close = CloseCycle {
        rung,
        heads: a.join.clone(),
        shape: match &a.target {
            _ if a.squash => Shape::One,
            _ if a.linear => Shape::Linear,
            Some(target) => Shape::Target(target.clone()),
            None => Shape::Opening,
        },
        default_body: a.default_body,
        dead_end: a.dead_end,
        land,
    };
    Ok(if a.squash {
        CycleParams::Squash(SquashCycle {
            one: close,
            force: a.force,
            label,
        })
    } else {
        CycleParams::Close(close)
    })
}

/// `cycle land`'s params.
/// `cycle squash`'s params: `cycle close --squash`'s, with no Land or
/// push, which are steps of their own.
fn squash_params(a: &SquashArgs) -> Result<CycleParams, String> {
    let label = "cycle squash";
    if matches!(a.scope.scope.as_ref(), Some(RepoScope::Sides(s)) if !s.is_both()) {
        return Err(format!(
            "{label} -s w: the agent side is re-pointed with the work side: -s b, or -s p for a \
             plain repo"
        ));
    }
    let (running, agent) = a.at.running()?;
    let rung = rung_params(
        running,
        agent,
        a.scope.scope.as_ref(),
        None,
        &a.body,
        false,
        a.same_version,
        false,
        label,
    )?;
    Ok(CycleParams::Squash(SquashCycle {
        one: CloseCycle {
            rung,
            heads: Vec::new(),
            shape: Shape::One,
            default_body: a.default_body,
            dead_end: false,
            land: None,
        },
        force: a.force,
        label,
    }))
}

fn land_params(a: &LandArgs) -> Result<CycleParams, String> {
    let (running, agent) = a.at.running()?;
    let body = crate::desc_helpers::read_bodies(&a.body, "cycle land")?;
    Ok(CycleParams::Land(LandCycle {
        agent: publish_scope(a.scope.scope.as_ref(), agent, "cycle land")?,
        running,
        dest: a.target.clone(),
        merge: a.merge,
        skip: a.skip,
        delete_intermediate: a.delete_intermediate_bookmarks,
        push: a.push,
        title: a.title.clone(),
        body,
    }))
}

impl TryFrom<&CycleArgs> for CycleParams {
    type Error = String;

    /// Resolve the workspace and the stage asked for.
    fn try_from(a: &CycleArgs) -> Result<Self, String> {
        match &a.command {
            CycleCommand::Plan(p) => plan_params(p),
            CycleCommand::Ladder(w) => Ok(CycleParams::Ladder(w.running()?.0)),
            CycleCommand::Status(w) => Ok(CycleParams::Status(w.running()?.0)),
            CycleCommand::Close(c) => close_params(c),
            CycleCommand::Land(l) => land_params(l),
            CycleCommand::Squash(s) => squash_params(s),
            CycleCommand::Ff(f) => {
                let (running, agent) = f.at.running()?;
                Ok(CycleParams::Ff(ff::FfCycle {
                    agent: publish_scope(f.scope.scope.as_ref(), agent, "cycle ff")?,
                    running,
                    dest: f.target.clone(),
                    rev: f.rev.clone(),
                }))
            }
            CycleCommand::Push(p) => {
                let (running, agent) = p.at.running()?;
                Ok(CycleParams::Push(PushCycle {
                    agent: publish_scope(p.scope.scope.as_ref(), agent, "cycle push")?,
                    running,
                    forced: if p.yes {
                        crate::common::ForcedPush::Yes
                    } else {
                        crate::common::ForcedPush::Ask
                    },
                }))
            }
        }
    }
}

impl SubcommandRunner for CycleArgs {
    type Params = CycleParams;

    /// Delegate to the `TryFrom<&CycleArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        CycleParams::try_from(self)
    }

    /// Run the `cycle` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        cycle(ctx, params)
    }
}

/// Entry point: the stage asked for.
pub fn cycle(ctx: &mut Context, params: &CycleParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("cycle: enter {params:?}");
    match params {
        CycleParams::Open(o) => open(ctx, o),
        CycleParams::Ask(a) => ask::ask(ctx, a),
        CycleParams::PlanCommit(c) => plan_commit(ctx, c),
        CycleParams::Ladder(r) => ladder(r),
        CycleParams::Close(c) => close_or_reshape(ctx, c),
        CycleParams::Squash(c) => squash::squash(ctx, c),
        CycleParams::Land(l) => land(ctx, l),
        CycleParams::Ff(f) => ff::ff(ctx, f),
        CycleParams::Push(p) => push(ctx, p),
        CycleParams::Status(r) => {
            for line in status(r)? {
                info!("{line}");
            }
            Ok(())
        }
    }
}

/// The opening's body when none is given: `[opening] body` in the
/// config, its `{title}` the cycle title, else a sentence naming the
/// cycle, then the pointer to its record, [`with_pointer`].
fn opening_body(repo: &std::path::Path, cycle: &str) -> Result<String, Box<dyn std::error::Error>> {
    let body = opening_template(repo)?;
    Ok(with_pointer(&body.replace("{title}", cycle), cycle))
}

/// The opening's default sentence, `{title}` where the cycle title goes.
fn opening_template(repo: &std::path::Path) -> Result<String, Box<dyn std::error::Error>> {
    let configured = crate::config_md::load(repo)?
        .and_then(|cfg| crate::toml_simple::toml_get(&cfg.map, "opening.body").cloned());
    Ok(match configured {
        Some(body) => body,
        None => "Opens the cycle \"{title}\".".to_string(),
    })
}

/// A bookend's body with the pointer to the cycle's record, its own
/// paragraph, two lines, the second the cycle's heading exactly as
/// written in the record, so a search finds it at any commit.
fn with_pointer(body: &str, cycle: &str) -> String {
    format!(
        "{}\n\nSee details in {}:\n### {cycle}",
        body.trim_end(),
        crate::commit::RECORD
    )
}

/// A work rung's body with the pointer to its record, `See details in
/// TODO.md:` and the rung's heading, added as its own paragraph when the
/// body does not end with the heading already.
fn with_rung_pointer(body: &str, title: &str) -> String {
    let heading = format!("##### {title}");
    let body = body.trim_end();
    if body.ends_with(&heading) {
        return body.to_string();
    }
    format!(
        "{body}\n\nSee details in {}:\n{heading}",
        crate::commit::RECORD
    )
}

/// The params of the commit a stage makes, `crate::commit`'s: the pair
/// or the plain repo, the description, and the cycle's bookmark the
/// one advanced.
fn commit_params(
    c: &CommitRung,
    title: String,
    body: String,
    bookmark: String,
) -> crate::commit::CommitParams {
    let target = match &c.agent {
        Some((agent, agent_now)) => crate::commit::Target::Pair {
            pair: crate::pair::Pair {
                work: c.running.work.clone(),
                agent: agent.clone(),
            },
            agent_now: *agent_now,
        },
        None => crate::commit::Target::Por(c.running.work.clone()),
    };
    crate::commit::CommitParams {
        target,
        title: Some(title),
        body: Some(body),
        advance: crate::commit::Advance::Named(bookmark),
        push: c.push,
        dry_run: c.running.dry_run,
        allow_empty: false,
        same_version: c.same_version,
        land_follows: false,
        forced: c.forced,
        // A cycle's command names the agent-repo's bookmark, as it
        // names the cycle's in the work-repo.
        agent_bookmark: Some(crate::pair::AGENT_BOOKMARK.to_string()),
    }
}

/// `rung commit`, `label` naming it in what it says:
/// commit the working copies as a rung of the cycle in
/// progress. The cycle's first commit is its opening, titled and
/// bodied by default, and any other is a work rung, whose title is a
/// rung heading that has no commit. The ladder is rewritten first, the
/// rung done, so the commit carries it, and the cycle's bookmark is
/// the one advanced. Every check is made before the ladder is written.
fn commit_rung(
    ctx: &mut Context,
    c: &CommitRung,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let r = &c.running;
    let work = r.work.as_path();
    let bookmark = cycle_bookmark(r, label)?;
    marks::refuse_off(work, &bookmark, label)?;
    let commits = branch_titles(work, &bookmark)?;
    let path = work.join(crate::commit::RECORD);
    let todo =
        std::fs::read_to_string(&path).map_err(|e| format!("{label}: {}: {e}", path.display()))?;
    let cycle = record::cycle_title(&todo).map_err(|e| format!("{label}: {e}"))?;
    let rungs = record::rung_titles(&todo).map_err(|e| format!("{label}: {e}"))?;
    let record::Bookends { opening, closing } =
        record::Bookends::of(&rungs).map_err(|e| format!("{label}: {e}"))?;
    let first = commits.is_empty();
    let title = match (&c.title, first) {
        (None, true) => opening.clone(),
        (Some(t), true) if *t == opening => opening.clone(),
        (Some(t), true) => {
            return Err(format!(
                "{label}: the cycle's first commit is its opening, \
                 '{opening}', and not '{t}': leave --title out"
            )
            .into());
        }
        (None, false) => {
            return Err(format!(
                "{label}: the opening is committed, so this is a work rung, which gives \
                 --title, a heading under `#### Rungs`, and --body"
            )
            .into());
        }
        (Some(t), false) => t.clone(),
    };
    if title == closing {
        return Err(format!(
            "{label}: '{title}' is the cycle's closing, which `cycle close` makes"
        )
        .into());
    }
    if commits.contains(&title) {
        return Err(format!(
            "{label}: the rung '{title}' has its commit already: `{VC} squash` continues it"
        )
        .into());
    }
    if !rungs.contains(&title) {
        return Err(format!(
            "{label}: '{title}' is no rung of the cycle, a `##### ` heading under `#### \
             Rungs` in {}: write its heading first",
            crate::commit::RECORD
        )
        .into());
    }
    pending::check_title(work, &[&title], label)?;
    refuse_work(work, c.same_version, label)?;
    let body = match (&c.body, first) {
        (Some(b), true) => b.clone(),
        (Some(b), false) => with_rung_pointer(b, &title),
        (None, true) => match pending::opening_body(work, &cycle)? {
            Some(b) => with_pointer(&b, &cycle),
            None => opening_body(work, &cycle)?,
        },
        (None, false) => match pending::rung_body(work, &title, label)? {
            Some(b) => with_rung_pointer(&b, &title),
            None => return ask_rung(ctx, c, &title, label),
        },
    };
    let mut with = commits.clone();
    with.push(title.clone());
    // A commit is the rung's review, not its end, so the ladder it
    // carries keeps the rung current: `rung next`, after the approval,
    // marks it done and the next current, the commit approved left as
    // tested.
    let plan = record::plan_ladder(work, &with, Some(title.as_str()))
        .map_err(|e| format!("{label}: {e}"))?;
    for finding in &plan.ladder.findings {
        warn!("{label}: {finding}");
    }
    info!(
        "{label}: {} '{title}' on '{bookmark}'",
        if first { "the opening" } else { "the rung" }
    );
    let params = commit_params(c, title, body, bookmark);
    let Some(edit) = plan.edit.as_ref().filter(|_| !r.dry_run) else {
        if plan.edit.is_some() {
            info!(
                "{label}: [dry-run] rewrite the ladder in {}, the rung done",
                record::LADDER_FILE
            );
        }
        return crate::commit::commit(ctx, &params);
    };
    // The ladder is written before the commit, which carries it, and
    // put back as it was when the commit is not made.
    let old = std::fs::read_to_string(&edit.path)?;
    std::fs::write(&edit.path, &edit.text)?;
    info!(
        "{label}: the ladder in {} is rewritten, the rung done",
        record::LADDER_FILE
    );
    crate::commit::commit(ctx, &params).inspect_err(|_| {
        if let Err(e) = std::fs::write(&edit.path, &old) {
            warn!(
                "{label}: the ladder in {} was not put back: {e}",
                edit.path.display()
            );
        }
    })
}

/// Refuse a work `@` that no description would make a commit of: one in
/// conflict, an empty one, and one whose version is not bumped when the
/// config asks for it.
fn refuse_work(
    work: &std::path::Path,
    same_version: bool,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    crate::pair::refuse_conflicts(work, label, "work")?;
    if jj::is_empty(work, "@")? {
        return Err(format!(
            "{label}: nothing to commit, the work repo's @ is empty ('{}')",
            work.display()
        )
        .into());
    }
    crate::commit::check_version(work, "@", same_version, label)
}

/// The lines under a rung's text in the editor.
const RUNG_HELP: &str = "JJ: The first line is the rung's title, which is its heading, so leave it\n\
    JJ: as it is. The rest is the body: the problem, and then the solution.\n\
    JJ: vc-x1 writes the pointer to TODO.md and the trailers itself.\n\
    JJ: Save it to make the commit. Empty it to commit nothing.\n\
    JJ: Lines starting with \"JJ:\" are removed.\n";

/// Ask in the user's editor for the body of the rung `title`, which has
/// none, and then commit the rung. The title is the heading's, so one
/// changed in the editor is refused.
fn ask_rung(
    ctx: &mut Context,
    c: &CommitRung,
    title: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let editor = crate::editor::Editor::for_command(
        ctx,
        &c.running.work,
        c.running.dry_run,
        label,
        "a work rung gives --body, its problem and solution, or `rung describe` writes it on the \
         work @ first",
    )?;
    let ask = crate::editor::Ask {
        label,
        title,
        body: "",
        help: RUNG_HELP,
        undone: "nothing is committed",
    };
    editor.ask(&ask, |new, body| {
        if new != title {
            return Err(format!(
                "{label}: the text is titled '{new}', and the rung's heading is '{title}': `rung \
                 describe --title` changes both"
            )
            .into());
        }
        if body.is_empty() {
            return Err(format!("{label}: the text has a title and no body").into());
        }
        let c = CommitRung {
            body: Some(crate::desc_helpers::wrap_body(&body)),
            ..c.clone()
        };
        commit_rung(ctx, &c, label)
    })
}

/// Whether `bookmark` is a cycle's whose plan is the work `@`,
/// [`marks::plan_is_work`].
pub(crate) fn plan_is_work(
    repo: &std::path::Path,
    bookmark: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    marks::plan_is_work(repo, bookmark)
}

/// The titles of the commits on the cycle's branch in `repo`, oldest
/// first: `OBM::CBM`, `bookmark` the CBM, [`marks::revset`], less a plan
/// that is the work `@`, [`plan_is_work`], and a working copy with no
/// description.
pub(crate) fn branch_titles(
    repo: &std::path::Path,
    bookmark: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut titles = Vec::new();
    if marks::plan_is_work(repo, bookmark)? {
        return Ok(titles);
    }
    for cid in jj::cids_of(repo, &marks::revset(bookmark))? {
        let desc = jj::desc_of(repo, &cid)?;
        let title = desc.lines().next().unwrap_or_default().trim_end();
        if !title.is_empty() {
            titles.push(title.to_string());
        }
    }
    Ok(titles)
}

/// The CBM of the cycle in progress in `r`'s workspace, as
/// [`known_bookmark`] finds it, refused when there is none or its OBM
/// does not bound the cycle, [`marks::check`]. The refusal reads the
/// name `cycle plan start` gives, the title's slug, so it says which
/// bookmark of the pair is missing or where `@` should be.
pub(crate) fn cycle_bookmark(
    r: &Running,
    label: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    let title = running_title(work, label)?;
    if let Some(name) = known_bookmark(r, label)? {
        if !jj::local_bookmark_exists(work, &name)? {
            return Err(format!(
                "{label}: the cycle's bookmark '{name}' is not in {}: name it, --bookmark <NAME>",
                work.display()
            )
            .into());
        }
        marks::check(work, &name, label)?;
        marks::refuse_paired(work, &name, label)?;
        return Ok(name);
    }
    let slug = crate::markdown::check::anchor_slug(&title);
    if jj::local_bookmark_exists(work, &slug)? {
        marks::check(work, &slug, label)?;
        marks::refuse_off(work, &slug, label)?;
    }
    Err(format!(
        "{label}: no cycle's two bookmarks, '<name>' and '<name>.opening', hold the work @ or @- \
         in {}: name the cycle's, --bookmark <NAME>",
        work.display()
    )
    .into())
}

/// The title of the cycle in progress in `work`'s record.
fn running_title(work: &std::path::Path, label: &str) -> Result<String, String> {
    let path = work.join(crate::commit::RECORD);
    let todo =
        std::fs::read_to_string(&path).map_err(|e| format!("{label}: {}: {e}", path.display()))?;
    record::cycle_title(&todo).map_err(|e| format!("{label}: {e}"))
}

/// The CBM `r` names, else the one of the cycle in hand, [`marks::find`].
pub(crate) fn known_bookmark(
    r: &Running,
    label: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    match &r.bookmark {
        Some(name) => Ok(Some(name.clone())),
        None => marks::find(&r.work, label),
    }
}

/// Whether a bookmark on `origin` other than `bookmark` and its OBM
/// reaches a commit of `revset`, its history published. Each is tested
/// by name, since a revset's difference is of commits, and one at the same commit as
/// `bookmark@origin` would be subtracted with it.
pub(crate) fn published_by_other(
    work: &std::path::Path,
    revset: &str,
    bookmark: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let own = marks::obm(bookmark);
    for (name, at) in jj::remote_bookmark_targets(work, "origin")? {
        if name != bookmark && name != own && jj::matches(work, &format!("({revset}) & ::{at}"))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `cycle ladder`: make the ladder from the rung headings and the cycle's
/// commits, and write it, or with a dry run print it. A rung marked
/// `(current)` keeps its marker, and none is made, `rung next` being
/// what starts a rung. `TODO.md` is the ladder's source, so a cycle
/// whose bookmark is not made yet has its ladder too, no rung done,
/// refused when the ladder there has a rung done, which a missing
/// bookmark would lose.
fn ladder(r: &Running) -> Result<(), Box<dyn std::error::Error>> {
    let label = "cycle ladder";
    let title = running_title(&r.work, label)?;
    let slug = crate::markdown::check::anchor_slug(&title);
    // The name the refusals give, and whether there is a cycle to read.
    let known = known_bookmark(r, label)?;
    let name = known.as_ref().unwrap_or(&slug); // OK: with no pair, the name `plan start` gives
    let commits = if jj::local_bookmark_exists(&r.work, name)? {
        branch_titles(&r.work, &cycle_bookmark(r, label)?)?
    } else {
        let path = r.work.join(record::LADDER_FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("cycle ladder: {}: {e}", path.display()))?;
        // A rung is current only after the plan's commit, `rung next`
        // refusing before it, so a current rung says commits exist too.
        if record::has_done(&text) || record::current_of(&text).is_some() {
            return Err(format!(
                "cycle ladder: the cycle's bookmark '{name}' is not in {}, and the ladder \
                 in {} has a rung done or current, which a ladder made without the cycle's \
                 commits would lose: name the bookmark, --bookmark <NAME>",
                r.work.display(),
                record::LADDER_FILE
            )
            .into());
        }
        info!("cycle ladder: no bookmark '{name}' yet, so no rung is done");
        Vec::new()
    };
    let current = record::current_rung(&r.work).map_err(|e| format!("cycle ladder: {e}"))?;
    let plan = record::plan_ladder(&r.work, &commits, current.as_deref())
        .map_err(|e| format!("cycle ladder: {e}"))?;
    for line in &plan.ladder.lines {
        info!("{line}");
    }
    for finding in &plan.ladder.findings {
        warn!("cycle ladder: {finding}");
    }
    match (&plan.edit, r.dry_run) {
        (None, _) => info!(
            "cycle ladder: the ladder in {} is as the rungs make it",
            record::LADDER_FILE
        ),
        (Some(_), true) => info!(
            "cycle ladder: [dry-run] write the ladder into {}",
            record::LADDER_FILE
        ),
        (Some(edit), false) => {
            std::fs::write(&edit.path, &edit.text)
                .map_err(|e| format!("cycle ladder: {}: {e}", edit.path.display()))?;
            info!(
                "cycle ladder: the ladder is written into {}",
                record::LADDER_FILE
            );
        }
    }
    Ok(())
}

/// Whether `title` is a Conventional Commit, `<type>: <desc>` or
/// `<type>(<scope>): <desc>`.
pub(crate) fn is_conventional(title: &str) -> bool {
    title.split_once(": ").is_some_and(|(kind, desc)| {
        let kind = kind.strip_suffix('!').unwrap_or(kind);
        let (kind, scope) = match kind.split_once('(') {
            Some((k, rest)) => (k, rest.strip_suffix(')')),
            None => (kind, Some("x")),
        };
        !kind.is_empty()
            && kind.chars().all(|c| c.is_ascii_lowercase())
            && scope.is_some_and(|s| !s.is_empty())
            && !desc.trim().is_empty()
    })
}

/// What is wrong with `title` as a cycle title, a line each: one that
/// is no Conventional Commit, `<type>: <desc>` or `<type>(<scope>):
/// <desc>`, and one over 50 characters, the bookends then longer still.
/// Empty when it is right.
pub(crate) fn title_problems(title: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if !is_conventional(title) {
        problems.push(format!(
            "'{title}' is no Conventional Commit, `<type>: <desc>`, `feat: x` for one"
        ));
    }
    let n = title.chars().count();
    if n > 50 {
        problems.push(format!(
            "'{title}' is {n} characters, over the 50 a title keeps to, its bookends longer still"
        ));
    }
    problems
}

/// `cycle plan start`: plan the record, make the bookmark, then write
/// the record, so a record that cannot be written makes no bookmark,
/// and a name in use writes no record, and with `--ver` set the
/// opening's version last.
fn open(ctx: &mut Context, o: &OpenCycle) -> Result<(), Box<dyn std::error::Error>> {
    let label = "cycle plan start --ver";
    let dry_run = o.open.dry_run;
    if let Some(title) = &o.record {
        for problem in title_problems(title) {
            warn!("cycle plan: {problem}, and every commit of the cycle carries it");
        }
    }
    // The bump's config is checked with the plan's other refusals, so a
    // `--ver` that cannot run makes nothing.
    if let Some(ver) = &o.ver {
        rung::bump_words(&o.open.work, ver, label)?;
    }
    let plan = match &o.record {
        Some(title) => {
            record::plan_open(&o.open.work, title).map_err(|e| format!("cycle plan: {e}"))?
        }
        None => {
            info!("cycle plan: no record is written, the bookmark being made alone");
            record::OpenRecord::default()
        }
    };
    let described = match &o.record {
        Some(_) => Some(plan_description(o, &plan)?),
        None => None,
    };
    crate::open::open(ctx, &o.open)?;
    let tag = if dry_run {
        "cycle plan: [dry-run]"
    } else {
        "cycle plan:"
    };
    for line in &plan.did {
        info!("{tag} {line}");
    }
    if let Some(p) = &described {
        info!("{tag} the work @ is described '{}'", p.title);
    }
    let was = pending::read(&o.open.work)?;
    if dry_run {
        if let (Some(p), Some(agent)) = (&described, &o.copy_to) {
            let rungs = std::slice::from_ref(&p.title);
            pending::copy(ctx, agent, &was, rungs, p, true, "cycle plan");
        }
        if let Some(ver) = &o.ver {
            rung::bump(&o.open.work, ver, true, label)?;
        }
        return Ok(());
    }
    // The files as they were, `None` for one the plan makes, put back
    // when the bump fails after them.
    let before: Vec<(PathBuf, Option<String>)> = plan
        .edits
        .iter()
        .map(|e| (e.path.clone(), std::fs::read_to_string(&e.path).ok()))
        .collect();
    for edit in &plan.edits {
        std::fs::write(&edit.path, &edit.text)
            .map_err(|e| format!("cycle plan: {}: {e}", edit.path.display()))?;
    }
    if let Some(ver) = &o.ver
        && let Err(e) = rung::bump(&o.open.work, ver, false, label)
    {
        for (path, text) in &before {
            let undone = match text {
                Some(text) => std::fs::write(path, text),
                None => std::fs::remove_file(path),
            };
            if let Err(w) = undone {
                warn!("{label}: {} was not put back: {w}", path.display());
            }
        }
        for name in [marks::obm(&o.open.bookmark), o.open.bookmark.clone()] {
            if let Err(d) = ctx.session(&o.open.work)?.bookmark_delete(&name) {
                warn!("{label}: the bookmark '{name}' was not deleted: {d}");
            }
        }
        return Err(format!("{e}, so the plan is undone, the record and the bookmarks").into());
    }
    if let Some(p) = &described {
        pending::write(ctx, &o.open.work, &p.title, &p.body)?;
        if let Some(agent) = &o.copy_to {
            let rungs = std::slice::from_ref(&p.title);
            pending::copy(ctx, agent, &was, rungs, p, false, "cycle plan");
        }
    }
    if o.hint && !plan.edits.is_empty() {
        info!(
            "cycle plan: the record is written in the work @: plan the cycle in it, \
             then `cycle plan commit -s <SCOPE>` commits the plan, the opening"
        );
    }
    Ok(())
}

/// Refuse to start a cycle on an `@` that is a pair's commit.
fn refuse_pair_at(work: &std::path::Path) -> Result<(), Box<dyn std::error::Error>> {
    if crate::desc_helpers::extract_ochids(&jj::desc_of(work, "@")?).is_empty() {
        return Ok(());
    }
    Err(
        "cycle plan: the work @ is a commit that names its agent partner, and a cycle starts on \
         new work: `jj new` makes a new @ on it"
            .into(),
    )
}

/// The description `cycle plan start` gives the work `@`: the opening's
/// title, and the body given, else the one `@` has, else the default.
/// Refused when `@` is a pair's commit, which `jj edit` can make it.
fn plan_description(
    o: &OpenCycle,
    plan: &record::OpenRecord,
) -> Result<pending::Pending, Box<dyn std::error::Error>> {
    let work = o.open.work.as_path();
    refuse_pair_at(work)?;
    let todo = plan
        .edits
        .iter()
        .find(|e| e.path.ends_with(crate::commit::RECORD))
        .map(|e| e.text.as_str())
        .ok_or("cycle plan: the plan writes no record")?;
    let cycle = record::cycle_title(todo).map_err(|e| format!("cycle plan: {e}"))?;
    let title = record::bookends(todo)
        .map_err(|e| format!("cycle plan: {e}"))?
        .opening;
    let on = pending::read(work)?;
    let body = match (&o.body, on.body.is_empty()) {
        (Some(body), _) => body.trim_end().to_string(),
        (None, false) => on.body,
        (None, true) => opening_template(work)?
            .replace("{title}", &cycle)
            .trim_end()
            .to_string(),
    };
    Ok(pending::Pending { title, body })
}

/// `cycle plan commit`: commit the plan, the cycle's opening, the
/// ladder made from the headings and rewritten into the commit by
/// [`commit_rung`]. Refused when the branch has a commit already, and
/// on a plan of the one heading, which has no opening.
fn plan_commit(ctx: &mut Context, c: &CommitRung) -> Result<(), Box<dyn std::error::Error>> {
    let label = "cycle plan commit";
    let r = &c.running;
    let bookmark = cycle_bookmark(r, label)?;
    let commits = branch_titles(&r.work, &bookmark)?;
    if let Some(first) = commits.first() {
        return Err(format!(
            "{label}: the opening is made already, '{first}': `rung next` starts the next rung"
        )
        .into());
    }
    commit_rung(ctx, c, label)
}

/// A closing's body when none is given: `[closing] body` in the
/// config, its `{title}` the cycle title, else a sentence naming the
/// cycle, then the pointer to its record, [`with_pointer`].
fn closing_body(repo: &std::path::Path, cycle: &str) -> Result<String, Box<dyn std::error::Error>> {
    let configured = crate::config_md::load(repo)?
        .and_then(|cfg| crate::toml_simple::toml_get(&cfg.map, "closing.body").cloned());
    let body = match configured {
        Some(body) => body,
        None => "Closes the cycle \"{title}\".".to_string(),
    };
    Ok(with_pointer(&body.replace("{title}", cycle), cycle))
}

/// The closing commit's parents when they are not the work `@`'s own:
/// the target or the opening first for a trapezoid, then the parents `@`
/// has, then each other head listed, none twice. `None` for a linear
/// closing of `@`'s line alone, which reparents nothing.
fn closing_parents(
    work: &std::path::Path,
    c: &CloseCycle,
    bookmark: &str,
) -> Result<Option<Vec<String>>, Box<dyn std::error::Error>> {
    let label = "cycle close";
    let own = jj::parent_cids_of(work, "@")?;
    let mut parents: Vec<String> = Vec::new();
    match &c.shape {
        Shape::Target(dest) => {
            let cid = crate::land::resolve_tip(work, &format!("{label} {dest}"), dest)?;
            info!(
                "{label}: a trapezoid, '{dest}' at {} its first parent",
                short(&cid)
            );
            parents.push(cid);
        }
        Shape::Opening => {
            let cid = jj::cid_of(work, &marks::opening(bookmark))?;
            info!(
                "{label}: a trapezoid, the cycle's opening at {} its first parent",
                short(&cid)
            );
            parents.push(cid);
        }
        Shape::Linear | Shape::One => {}
    }
    for cid in &own {
        if !parents.contains(cid) {
            parents.push(cid.clone());
        }
    }
    for head in &c.heads {
        if jj::matches(work, &format!("({head}) & @"))? {
            continue;
        }
        let cid = crate::land::resolve_tip(work, label, head)?;
        if !parents.contains(&cid) {
            info!("{label}: '{head}' at {} is joined, a parent", short(&cid));
            parents.push(cid);
        }
    }
    Ok((parents != own).then_some(parents))
}

/// A commit id cut to the length the ids are shown at.
fn short(id: &str) -> String {
    id.chars()
        .take(crate::desc_helpers::DEFAULT_ID_LEN)
        .collect()
}
/// What a closing is made from, once [`closable`] has checked it.
struct Closable {
    bookmark: String,
    /// The titles of the commits on the cycle's branch.
    commits: Vec<String>,
    todo: String,
    cycle: String,
    ends: record::Bookends,
}

/// The refusal of a trapezoid from the opening of a cycle with no rungs.
fn no_rungs(label: &str) -> String {
    format!(
        "{label}: the cycle has no rung, so a trapezoid from its opening would have the opening as \
         both parents: `cycle close <TARGET>` makes a trapezoid from a target, --linear no merge, \
         and --squash one commit"
    )
}

/// The checks of a closing that need no text, so that a command can make
/// them before it asks for one.
fn closable(c: &CloseCycle, label: &str) -> Result<Closable, Box<dyn std::error::Error>> {
    let r = &c.rung.running;
    let work = r.work.as_path();
    let bookmark = cycle_bookmark(r, label)?;
    let commits = branch_titles(work, &bookmark)?;
    let path = work.join(crate::commit::RECORD);
    let todo =
        std::fs::read_to_string(&path).map_err(|e| format!("{label}: {}: {e}", path.display()))?;
    let cycle = record::cycle_title(&todo).map_err(|e| format!("{label}: {e}"))?;
    let ends = record::bookends(&todo).map_err(|e| format!("{label}: {e}"))?;
    if !jj::local_bookmarks_at(work, "@ | @-")?.contains(&bookmark) {
        return Err(format!(
            "{label}: the cycle's bookmark '{bookmark}' is not on the work @ or @-, and a \
             closing is made from the cycle's tip: `jj new {bookmark}` moves @ onto it"
        )
        .into());
    }
    // A rung started and still the work `@` holds the closing back, but for
    // the closing itself, and for a single-step cycle's opening or its
    // one rung, which its one commit is.
    if let Some(current) = record::current_rung(work).map_err(|e| format!("{label}: {e}"))?
        && !commits.contains(&current)
        && current != ends.closing
        && !(c.shape == Shape::One && current == ends.opening)
    {
        return Err(format!(
            "{label}: the rung '{current}' is started and is still the work @: `rung commit` \
             commits it, or `rung stop` leaves it"
        )
        .into());
    }
    crate::pair::refuse_conflicts(work, label, "work")?;
    aside::refuse(work, &bookmark, label)?;
    let land = c.land.as_ref().map(|l| l.dest.as_str());
    for target in c.shape.target().into_iter().chain(land) {
        marks::refuse_own(&bookmark, target, label)?;
        if jj::local_bookmark_exists(work, target)? {
            let at = jj::cid_of(work, target)?;
            marks::refuse_reached(work, &bookmark, &at, target, label)?;
        }
    }
    if let Some(l) = &c.land {
        // The Land's own checks, before the closing is made: a
        // trapezoid onto the destination joins one that moved.
        let joined = c.shape.target() == Some(l.dest.as_str());
        land_checks(work, &l.dest, (!joined).then_some("@-"), l.agent.is_none())?;
    }
    // The shape is named, and the branch's commit count checks it: one
    // commit fits either, the opening, and the name decides.
    match (c.shape == Shape::One, commits.len()) {
        (true, n) if n >= 2 => {
            return Err(format!(
                "{label}: the branch has {n} commits, a ladder, and the one commit takes its \
                 rungs squashed into the opening first, as `cycle close --squash` does"
            )
            .into());
        }
        (false, 0) => {
            return Err(format!(
                "{label}: the branch has no commit, so there is no opening for a closing to \
                 follow: `rung commit` makes the opening first, or `cycle close --squash` commits the \
                 work @ as the cycle's one commit"
            )
            .into());
        }
        (false, 1) if c.shape == Shape::Opening => return Err(no_rungs(label).into()),
        _ => {}
    }
    crate::commit::check_version(work, "@", c.rung.same_version, label)?;
    Ok(Closable {
        bookmark,
        commits,
        todo,
        cycle,
        ends,
    })
}

/// `cycle close`, by where the cycle is: one in progress is closed, and
/// one closed already, whose record `## Closed` holds, gets the shape
/// named.
fn close_or_reshape(ctx: &mut Context, c: &CloseCycle) -> Result<(), Box<dyn std::error::Error>> {
    let path = c.rung.running.work.join(crate::commit::RECORD);
    if let Ok(todo) = std::fs::read_to_string(&path)
        && record::cycle_title(&todo).is_err()
        && let Some(cycle) = record::closed_title(&todo)
    {
        return reshape::reshape(ctx, c, &cycle, &todo);
    }
    close(ctx, c, "cycle close")
}

/// `cycle close`: close the cycle in progress from the work `@`, a
/// ladder's closing commit, a merge but for [`Shape::Linear`]. With
/// [`Shape::One`], `close --squash`'s and a single-step's one
/// rung's, the cycle is one commit instead: made now from `@` with no
/// commit on the branch, or the opening with `@` folded in, under the
/// bare cycle title. The ladder is rewritten, every rung done, and the
/// record moved to `## Closed`, both in the commit. Every check is made
/// before a file is written.
fn close(ctx: &mut Context, c: &CloseCycle, label: &str) -> Result<(), Box<dyn std::error::Error>> {
    let Closable {
        bookmark,
        commits,
        todo,
        cycle,
        ends,
    } = closable(c, label)?;
    let r = &c.rung.running;
    let work = r.work.as_path();
    let single = c.shape == Shape::One;
    let closing = ends.closing.clone();
    let title = match (&c.rung.title, single, c.dead_end) {
        (Some(t), ..) => t.clone(),
        (None, true, _) => cycle.clone(),
        (None, false, true) => ends.dead_end(),
        (None, false, false) => closing.clone(),
    };
    // A one-off's work @ has the opening's title, and its commit the
    // cycle's. A dead end stops at any rung, so its @ may have that one's.
    if single && commits.is_empty() {
        pending::check_title(work, &[&ends.opening, &cycle], label)?;
    } else if !single && !c.dead_end {
        pending::check_title(work, &[&closing], label)?;
    }
    let body = match (&c.rung.body, single && !c.default_body) {
        (Some(b), _) => b.clone(),
        // A one-off's work @ was described as the opening, and is now
        // the one commit, so the body the user wrote there is its own.
        (None, true) => match commits.is_empty() {
            true => pending::opening_body(work, &cycle)?,
            false => None,
        }
        .map(|b| with_pointer(&b, &cycle))
        .ok_or_else(|| {
            format!(
                "{label}: the cycle's one commit holds the work, so it gives --body, its \
                 problem and solution, or --default-body for the pointer at the record"
            )
        })?,
        (None, false) if single => closing_body(work, &cycle)?,
        (None, false) => match pending::rung_body(work, &closing, label)? {
            Some(b) => with_pointer(&b, &cycle),
            None => closing_body(work, &cycle)?,
        },
    };
    let parents = match single {
        true if !c.heads.is_empty() => {
            return Err(format!(
                "{label}: the cycle's one commit joins nothing, so it takes no head and no \
                 TARGET: `cycle close <TARGET>` makes a closing commit that can"
            )
            .into());
        }
        true => None,
        false => closing_parents(work, c, &bookmark)?,
    };
    // The ladder as the closing leaves it: one unlinked rung for a
    // single-step cycle, else every rung done, the closing among them.
    let done = if single {
        vec![cycle.clone()]
    } else {
        let mut done = commits.clone();
        done.push(closing);
        done
    };
    let ladder = record::plan_ladder(work, &done, None).map_err(|e| format!("{label}: {e}"))?;
    let mut moved = crate::commit::RecordMove::plan(work)?;
    // A single-step cycle's one commit has no rungs, so the block goes to
    // `## Closed` without its `#### Rungs`, which the ladder read above.
    if single && let Some(m) = moved.as_mut() {
        m.new_record = record::without_closed_rungs(&m.new_record);
    }
    let bookmark_of_closing = bookmark.clone();
    // Said once every check has passed, so it is never about a closing
    // that a refusal then stops.
    let unwritten = record::unwritten_items(&todo);
    if !unwritten.is_empty() {
        warn!(
            "{label}: the record's {} still read `_To write._`, and the closing moves it to \
             `## Closed` as it is",
            unwritten.join(", ")
        );
    }
    let fold = single && commits.len() == 1;
    info!(
        "{label}: {} on '{bookmark}', '{title}'",
        match (single, fold) {
            (true, true) => "a single-step cycle, its closing squashed into its one commit",
            (true, false) => "a single-step cycle, its one commit made now from the work @",
            (false, _) => "a ladder, its closing commit made from the work @",
        }
    );
    let pair = c.rung.agent.as_ref().map(|(agent, _)| crate::pair::Pair {
        work: r.work.clone(),
        agent: agent.clone(),
    });
    if r.dry_run {
        if ladder.edit.is_some() {
            info!(
                "{label}: [dry-run] rewrite the ladder in {}, every rung done",
                record::LADDER_FILE
            );
        }
        if let Some(m) = &moved {
            m.write(true)?;
        }
        if let Some(parents) = &parents {
            info!(
                "{label}: [dry-run] the closing's parents are {}",
                parents
                    .iter()
                    .map(|p| short(p))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        if fold {
            crate::commit::finalize(ctx, work, pair.as_ref(), &title, &body, true)?;
        } else {
            // A dry run writes no record, so the work @ may hold nothing.
            let mut params = commit_params(&c.rung, title, body, bookmark);
            params.allow_empty = true;
            params.land_follows = c.land.is_some();
            crate::commit::commit(ctx, &params)?;
        }
        if let Some(l) = &c.land {
            info!(
                "cycle land: [dry-run] land the closing on '{}'{}, and delete the cycle's \
                 bookmark",
                l.dest,
                if l.push { " and publish it" } else { "" }
            );
        }
        return Ok(());
    }
    let forced = answer_forced(ctx, &c.rung, &bookmark, c.land.is_some(), label)?;
    // The files as they were, put back when the closing is not made.
    let mut written: Vec<(PathBuf, String)> = Vec::new();
    for file in [crate::commit::RECORD, record::LADDER_FILE] {
        let path = work.join(file);
        if path.is_file() {
            written.push((path.clone(), std::fs::read_to_string(&path)?));
        }
    }
    let snapshot = crate::pair::Snapshot::take(work)?;
    let made = (|| -> Result<(), Box<dyn std::error::Error>> {
        if let Some(edit) = &ladder.edit {
            std::fs::write(&edit.path, &edit.text)?;
            info!(
                "{label}: the ladder in {} is rewritten, every rung done",
                record::LADDER_FILE
            );
        }
        if let Some(m) = &moved {
            m.write(false)?;
        }
        if fold {
            return crate::commit::finalize(ctx, work, pair.as_ref(), &title, &body, false);
        }
        if let Some(parents) = &parents {
            crate::merge::set_parents(ctx, work, "@", parents, label)?;
        }
        let mut params = commit_params(&c.rung, title, body, bookmark);
        // The push is a step of its own, after the closing is made in both
        // repos, so one that fails undoes nothing.
        params.push = false;
        params.land_follows = c.land.is_some() || c.rung.push;
        crate::commit::commit(ctx, &params)
    })();
    if let Err(e) = &made {
        snapshot.restore(label, e.as_ref());
        for (path, text) in &written {
            if let Err(w) = std::fs::write(path, text) {
                warn!("{label}: {} was not put back: {w}", path.display());
            }
        }
    }
    made?;
    if !single {
        info!("{label}: '{cycle}' is closed, {}", c.shape.said());
    }
    let agent = c.rung.agent.clone().filter(|(_, now)| *now);
    squash::after(
        ctx,
        c,
        bookmark_of_closing,
        agent.map(|(a, _)| a),
        forced,
        label,
    )
}

/// The checks a Land makes of its destination, made before a closing
/// that a Land follows: `dest` is a local bookmark where its `origin`
/// is or only ahead of it, and `tip`, when given, descends from it,
/// each refusal naming the ways on.
fn land_checks(
    work: &std::path::Path,
    dest: &str,
    tip: Option<&str>,
    plain: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if !jj::local_bookmark_exists(work, dest)? {
        return Err(
            format!("cycle land: '{dest}' is not a local bookmark, and a Land moves one").into(),
        );
    }
    let at = jj::cid_of(work, dest)?;
    crate::land::check_origin(work, "cycle land", dest, &at, plain)?;
    if let Some(tip) = tip
        && !jj::matches(work, &format!("{at} & ::({tip})"))?
    {
        return Err(moved(dest, &at).into());
    }
    Ok(())
}

/// The refusal of a destination that moved, naming the ways on.
fn moved(dest: &str, at: &str) -> String {
    format!(
        "cycle land: the cycle does not descend from '{dest}' at {}, which moved after the \
         cycle forked, and a Land only fast-forwards. The ways on:\n\
         \x20 - a merge at the Land, `cycle land {dest} --merge`, a commit no rung validated\n\
         \x20 - a trapezoid from '{dest}' where it is now, `cycle close {dest}`, which a \
         closed cycle takes too, then validated again\n\
         \x20 - a rebase, `jj rebase -b <cycle's bookmark> -d {dest}`, every rung then validated \
         again\n\
         \x20 - or your own",
        short(at)
    )
}

/// `cycle land`: land the closed cycle on the destination, or, when
/// it is landed here already and its publish was not made, a push that
/// failed, finish it: the cycle's bookmark deleted, and with `--push`
/// the target published, so a re-run of `cycle land --push` is the way
/// on, as the refusal used to say it was not.
fn land(ctx: &mut Context, l: &LandCycle) -> Result<(), Box<dyn std::error::Error>> {
    match landed_here(l)? {
        Some((cycle, source)) => finish_land(ctx, l, &cycle, source),
        None => land_closed(ctx, l, None),
    }
}

/// A Land made here and not published: the closed cycle's title, and
/// its bookmark when it still stands.
type LandedHere = (String, Option<String>);

/// The cycle landed on the target here and not published: the closed
/// cycle's title, and its bookmark when it still stands, the Land having
/// stopped before deleting it. `None` when the target is where `origin`
/// has it, or holds no Land of the closed cycle, the Land then made as
/// any is.
fn landed_here(l: &LandCycle) -> Result<Option<LandedHere>, Box<dyn std::error::Error>> {
    let work = l.running.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let Ok(todo) = std::fs::read_to_string(&path) else {
        return Ok(None);
    };
    if record::cycle_title(&todo).is_ok() {
        return Ok(None);
    }
    let Some(cycle) = record::closed_title(&todo) else {
        return Ok(None);
    };
    if !jj::local_bookmark_exists(work, &l.dest)? {
        return Ok(None);
    }
    let at = jj::cid_of(work, &l.dest)?;
    let remote = jj::remote_bookmark_targets(work, "origin")?;
    if remote.get(&l.dest) == Some(&at) {
        return Ok(None);
    }
    if let Some(source) = known_bookmark(&l.running, "cycle land")?
        && jj::local_bookmark_exists(work, &source)?
    {
        return Ok((jj::cid_of(work, &source)? == at).then_some((cycle, Some(source))));
    }
    Ok(landed_bookmarks(work, &record::landmarks(&todo))?
        .contains(&l.dest)
        .then_some((cycle, None)))
}

/// Finish a Land made here whose publish was not: the cycle's bookmark,
/// when it stands, deleted locally as the Land would have, `--skip`
/// keeping it, then with `--push` the target published by `cycle push`.
fn finish_land(
    ctx: &mut Context,
    l: &LandCycle,
    cycle: &str,
    source: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = l.running.work.as_path();
    info!(
        "cycle land: '{cycle}' is landed on '{}' here already, and not published, so the Land is \
         finished",
        l.dest
    );
    if let Some(source) = &source
        && l.skip.is_none()
    {
        crate::bookmark::delete::delete_cycle(
            ctx,
            work,
            source,
            Some(crate::bookmark::delete::Keep::Remote),
            l.running.dry_run,
        )?;
    }
    if l.push {
        return push(
            ctx,
            &PushCycle {
                running: l.running.clone(),
                agent: l.agent.clone(),
                // A Land's publish forces nothing.
                forced: crate::common::ForcedPush::Refuse,
            },
        );
    }
    info!(
        "cycle land: `{VC} cycle push -s {}` publishes it",
        if l.agent.is_some() { "b" } else { "p" }
    );
    Ok(())
}

/// Land the cycle whose last commit is made, its bookmark the one
/// given, else `--bookmark`'s, else that of the cycle in hand,
/// [`marks::find`]. A cycle still in progress is refused, a destination that moved is refused
/// naming the ways on, and `--merge` joins it by a merge commit first.
/// The Land itself is [`crate::land::land`].
fn land_closed(
    ctx: &mut Context,
    l: &LandCycle,
    closed: Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = l.running.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let todo = match path.is_file() {
        true => Some(std::fs::read_to_string(&path)?),
        false => None,
    };
    if let Some(running) = todo.as_deref().and_then(|t| record::cycle_title(t).ok()) {
        return Err(format!(
            "cycle land: the cycle '{running}' is in progress in {}, and a Land is of a cycle \
             closed: `cycle close` first, or `cycle close --land {}`",
            crate::commit::RECORD,
            l.dest
        )
        .into());
    }
    let cycle = todo.as_deref().and_then(record::closed_title);
    let source = match closed.or_else(|| l.running.bookmark.clone()) {
        Some(named) => named,
        None => marks::find(work, "cycle land")?.ok_or_else(|| marks::no_cycle("cycle land"))?,
    };
    marks::refuse_own(&source, &l.dest, "cycle land")?;
    land_checks(work, &l.dest, None, l.agent.is_none())?;
    let dest_at = jj::cid_of(work, &l.dest)?;
    let descends = jj::matches(work, &format!("{dest_at} & ::({source})"))?;
    match (descends, l.merge) {
        (true, true) => info!(
            "cycle land: '{}' has not moved, so the Land is a fast-forward and no merge is made",
            l.dest
        ),
        (true, false) => {}
        (false, false) => return Err(moved(&l.dest, &dest_at).into()),
        (false, true) => land_merge(ctx, l, &source, &dest_at, cycle.as_deref())?,
    }
    let scope = match &l.agent {
        Some(_) => RepoScope::Sides(crate::options_flags::scope::Scope(vec![
            crate::options_flags::scope::Side::Work,
            crate::options_flags::scope::Side::Bot,
        ])),
        None => RepoScope::Por,
    };
    crate::land::land(
        ctx,
        &crate::land::LandParams {
            repo: l.running.work.clone(),
            scope,
            source,
            onto: l.dest.clone(),
            skip: l.skip,
            delete_intermediate: l.delete_intermediate,
            push: l.push,
            dry_run: l.running.dry_run,
        },
    )
}

/// `--merge`: join a destination that moved, the merge of it and the
/// cycle's last commit committed from an empty work `@` on that commit,
/// the cycle's bookmark advanced to it. A conflicted merge is undone
/// and refused, the resolving being by hand.
fn land_merge(
    ctx: &mut Context,
    l: &LandCycle,
    source: &str,
    dest_at: &str,
    cycle: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = l.running.work.as_path();
    let label = "cycle land --merge";
    let tip = crate::land::resolve_tip(work, label, source)?;
    if !jj::matches(work, &format!("{tip} & @-"))? || !jj::is_empty(work, "@")? {
        return Err(format!(
            "{label}: the merge is made from an empty work @ on the cycle's last commit, \
             '{source}': `jj new {source}` puts it there"
        )
        .into());
    }
    let named = cycle.map_or_else(|| format!("'{source}'"), |c| format!("the cycle \"{c}\""));
    let title = match (&l.title, cycle) {
        (Some(t), _) => t.clone(),
        (None, Some(c)) => format!("{c} merge"),
        (None, None) => format!("chore: merge {source} into {}", l.dest),
    };
    let body = match &l.body {
        Some(b) => b.clone(),
        None => format!(
            "Merges {named} into '{}', which moved after the cycle forked. See details in {}.",
            l.dest,
            crate::commit::RECORD
        ),
    };
    info!(
        "{label}: '{}' moved, so '{title}' merges it at {} and '{source}' at {}",
        l.dest,
        short(dest_at),
        short(&tip)
    );
    if l.running.dry_run {
        return Ok(());
    }
    let rung = CommitRung {
        running: Running {
            work: l.running.work.clone(),
            bookmark: Some(source.to_string()),
            dry_run: false,
        },
        agent: l.agent.clone().map(|a| (a, true)),
        title: None,
        body: None,
        push: false,
        // A merge at the Land is no rung, and bumps nothing.
        same_version: true,
        // Its push is the Land's, of a target, which never forces.
        forced: crate::common::ForcedPush::Refuse,
    };
    let snapshot = crate::pair::Snapshot::take(work)?;
    let made = (|| -> Result<(), Box<dyn std::error::Error>> {
        crate::merge::set_parents(ctx, work, "@", &[dest_at.to_string(), tip.clone()], label)?;
        if jj::matches(work, "@ & conflicts()")? {
            return Err(format!(
                "{label}: the merge of '{}' and '{source}' is conflicted, so it is not made: \
                 `jj new {} {source}` makes it for you to resolve, then `cycle land {}`",
                l.dest, l.dest, l.dest
            )
            .into());
        }
        let mut params = commit_params(&rung, title, body, source.to_string());
        params.allow_empty = true;
        crate::commit::commit(ctx, &params)
    })();
    if let Err(e) = &made {
        snapshot.restore(label, e.as_ref());
    }
    made
}

/// Ask about a closing's draft push that would be forced, in either repo,
/// before the closing is made, and return who answers the push then.
///
/// A closing is undone in the work repo alone. The agent repo is not
/// restored, since that would put back the files of a session that is still
/// writing them. So a no has to come before the agent commit is made.
fn answer_forced(
    ctx: &Context,
    c: &CommitRung,
    bookmark: &str,
    lands: bool,
    label: &str,
) -> Result<crate::common::ForcedPush, Box<dyn std::error::Error>> {
    if !c.push || lands {
        return Ok(c.forced);
    }
    let mut sends = vec![(c.running.work.as_path(), bookmark)];
    if let Some((agent, true)) = &c.agent {
        sends.push((agent.as_path(), crate::pair::AGENT_BOOKMARK));
    }
    let mut forced = c.forced;
    for (repo, name) in sends {
        // The closing is made of `@`, so it descends from what `@` does.
        if let Some(why) = crate::common::forced_bookmark_push(repo, name, "@")? {
            crate::common::confirm_forced_push(label, name, &why, c.forced, ctx.stdin_is_tty)?;
            forced = crate::common::ForcedPush::Yes;
        }
    }
    Ok(forced)
}

/// The bookmarks a closed cycle landed on, named and quoted: those at
/// or after its landmark, the commit titled with one of `titles`, as
/// [`landed_bookmarks`] finds them. `None` when no bookmark holds it.
fn landed_on(
    work: &std::path::Path,
    titles: &[String],
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let on = landed_bookmarks(work, titles)?;
    Ok((!on.is_empty()).then(|| {
        on.iter()
            .map(|b| format!("'{b}'"))
            .collect::<Vec<_>>()
            .join(", ")
    }))
}

/// The local bookmarks at or after a closed cycle's landmark, the commit
/// titled with one of `titles`, [`record::landmarks`]' for the record,
/// the newest such commit a bookmark holds. Empty when none does.
fn landed_bookmarks(
    work: &std::path::Path,
    titles: &[String],
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    if titles.is_empty() {
        return Ok(Vec::new());
    }
    let any = titles
        .iter()
        .map(|t| {
            let escaped = t.replace('\\', "\\\\").replace('"', "\\\"");
            format!("description(substring:\"{escaped}\")")
        })
        .collect::<Vec<_>>()
        .join(" | ");
    let candidates = jj::cids_of(work, &format!("::bookmarks() & ({any})"))?;
    for cid in candidates.iter().rev() {
        let desc = jj::desc_of(work, cid)?;
        if !titles
            .iter()
            .any(|t| desc.lines().next() == Some(t.as_str()))
        {
            continue;
        }
        let on = marks::others_at(work, &format!("bookmarks() & {cid}::"))?;
        if !on.is_empty() {
            return Ok(on);
        }
    }
    Ok(Vec::new())
}

/// `cycle push`: publish what the cycle's state calls for, every check
/// made by [`push_check`] before [`push_run`] sends anything.
fn push(ctx: &mut Context, p: &PushCycle) -> Result<(), Box<dyn std::error::Error>> {
    let plan = push_check(ctx, p)?;
    push_run(ctx, p, &plan)
}

/// What `cycle push` publishes, found by [`push_check`] with every
/// refusal made and every forced push answered, nothing sent yet.
#[derive(Debug)]
pub struct PushPlan {
    /// Why the push does what it does, said when it runs.
    said: String,
    /// The bookmark's push checked, none when nothing is published.
    publish: Option<Checks>,
    /// The cycle's bookmark, still on `origin` after its Land, to
    /// delete there.
    stale: Option<String>,
}

/// A checked push: of both repos, or of a plain repo's bookmark.
#[derive(Debug)]
enum Checks {
    Pair(Box<crate::push::PairPlan>),
    One(Vec<crate::push::Checked>),
}

/// The checks of `cycle push`, nothing sent. A cycle in progress, or
/// closed and not landed, is a draft, and its bookmark is pushed. A
/// cycle landed here publishes the target its landmark is on, the one
/// such bookmark not where its `origin` is, and its own bookmark is
/// deleted on `origin` when it is there. Nothing to publish is said, and
/// no error.
pub fn push_check(ctx: &Context, p: &PushCycle) -> Result<PushPlan, Box<dyn std::error::Error>> {
    let label = "cycle push";
    let r = &p.running;
    let work = r.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let todo = std::fs::read_to_string(&path).map_err(|e| {
        format!(
            "{label}: {}: {e}, and the cycle is read from its record: `{VC} push` publishes \
             a bookmark named",
            path.display()
        )
    })?;
    let remote = jj::remote_bookmark_targets(work, "origin")?;
    // A draft: a cycle in progress, or one closed whose bookmark stands.
    let draft = match record::cycle_title(&todo) {
        Ok(_) => Some(cycle_bookmark(r, "cycle push")?),
        Err(_) => match record::closed_title(&todo) {
            None => None,
            Some(_) => known_bookmark(r, label)?,
        }
        .filter(|b| jj::local_bookmark_exists(work, b).unwrap_or(false)),
    };
    if let Some(bookmark) = draft {
        let mut said =
            format!("{label}: the cycle is a draft, so its bookmark '{bookmark}' is pushed");
        for kept in aside::said(work, &bookmark)? {
            said.push_str(&format!("\n{label}: {kept}, which is not pushed"));
        }
        return Ok(PushPlan {
            said,
            publish: Some(push_checks(ctx, p, &bookmark, true)?),
            stale: None,
        });
    }
    let Some(cycle) = record::closed_title(&todo) else {
        return Ok(PushPlan {
            said: format!(
                "{label}: no cycle in progress or closed in {}, so nothing is published",
                path.display()
            ),
            publish: None,
            stale: None,
        });
    };
    let landed = landed_bookmarks(work, &record::landmarks(&todo))?;
    if landed.is_empty() {
        return Err(format!(
            "{label}: the cycle '{cycle}' is closed and its bookmark gone, and no bookmark holds \
             its landmark, so there is no target to publish"
        )
        .into());
    }
    let ahead: Vec<&String> = landed
        .iter()
        .filter(|b| {
            let local = jj::cid_of(work, b).ok();
            remote.get(b.as_str()) != local.as_ref()
        })
        .collect();
    let slug = crate::markdown::check::anchor_slug(&cycle);
    let stale = [&slug, &marks::obm(&slug)]
        .iter()
        .any(|b| remote.contains_key(b.as_str()))
        .then_some(slug);
    let (said, publish) = match ahead.as_slice() {
        [] => (
            format!(
                "{label}: '{cycle}' is landed on {} and published",
                landed
                    .iter()
                    .map(|b| format!("'{b}'"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
            None,
        ),
        [target] => (
            format!("{label}: '{cycle}' is landed on '{target}' here, so '{target}' is published"),
            Some(push_checks(ctx, p, target, false)?),
        ),
        several => {
            return Err(format!(
                "{label}: '{cycle}' is landed on several bookmarks not yet published, {}, so \
                 which is the target is not known: `{VC} push -s {} -r <target>` publishes one",
                several
                    .iter()
                    .map(|b| format!("'{b}'"))
                    .collect::<Vec<_>>()
                    .join(", "),
                if p.agent.is_some() { "w" } else { "p" }
            )
            .into());
        }
    };
    let said = match (&publish, &stale) {
        (None, None) => format!("{said}, so nothing is published"),
        _ => said,
    };
    Ok(PushPlan {
        said,
        publish,
        stale,
    })
}

/// The checks of the push of `name`, a draft's bookmark or a target,
/// with the agent `main` in a dual workspace. The stage places what it
/// sends: the agent `main` goes to the partner of the work `@-` when
/// `name` is there, for a pair made before a commit placed it. A
/// draft's push that would be forced is answered as `p.forced` says, a
/// target's is refused, and the agent `main`'s is answered as
/// `p.forced` says either way.
fn push_checks(
    ctx: &Context,
    p: &PushCycle,
    name: &str,
    draft: bool,
) -> Result<Checks, Box<dyn std::error::Error>> {
    let r = &p.running;
    let work = r.work.as_path();
    let opts = crate::push::PushOpts {
        cmd: "cycle push",
        forced: match draft {
            true => p.forced,
            false => crate::common::ForcedPush::Refuse,
        },
        asked: false,
        dry_run: r.dry_run,
        suggest_forced_push: None,
    };
    let scope = if p.agent.is_some() { "b" } else { "p" };
    let draft_with = format!("`{VC} cycle push -s {scope} --yes` pushes it, if you approve");
    // A target's own push is never forced, so its refusal names nothing.
    let opts = crate::push::PushOpts {
        suggest_forced_push: draft.then_some(draft_with.as_str()),
        ..opts
    };
    let Some(agent) = &p.agent else {
        return Ok(Checks::One(crate::push::check_bookmarks(
            ctx,
            &[crate::push::Send::new(work, name)],
            opts,
        )?));
    };
    let pair = crate::pair::Pair {
        work: r.work.clone(),
        agent: agent.clone(),
    };
    let at_head = jj::local_bookmarks_at(work, "@-")?
        .iter()
        .any(|b| b == name);
    let to = match at_head {
        true => crate::pair::agent_main_partner(&pair)?,
        false => None,
    };
    let agent_with =
        format!("`{VC} cycle push -s b --yes` pushes it, the agent main forced, if you approve");
    let agent_opts = crate::push::PushOpts {
        forced: p.forced,
        suggest_forced_push: Some(&agent_with),
        ..opts
    };
    Ok(Checks::Pair(Box::new(crate::push::check_pair(
        ctx,
        &pair,
        name,
        None,
        crate::pair::AGENT_BOOKMARK,
        to.as_deref(),
        opts,
        agent_opts,
    )?)))
}

/// `cycle push`'s sends, [`push_check`] made: the bookmark's push, then
/// the cycle's bookmark deleted on `origin` when the plan holds it.
pub fn push_run(
    ctx: &mut Context,
    p: &PushCycle,
    plan: &PushPlan,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = "cycle push";
    let r = &p.running;
    info!("{}", plan.said);
    let opts = crate::push::PushOpts {
        cmd: label,
        forced: p.forced,
        asked: false,
        dry_run: r.dry_run,
        suggest_forced_push: None,
    };
    match &plan.publish {
        Some(Checks::Pair(c)) => crate::push::send_pair(ctx, c, opts)?,
        Some(Checks::One(c)) => crate::push::send_checked(ctx, c, opts)?,
        None => {}
    }
    if let Some(slug) = &plan.stale {
        info!(
            "{label}: the cycle's bookmarks are still on origin, '{slug}' for one, and are deleted \
             there"
        );
        crate::bookmark::delete::delete_cycle(
            ctx,
            r.work.as_path(),
            slug,
            Some(crate::bookmark::delete::Keep::Local),
            r.dry_run,
        )
        .map_err(|e| {
            format!(
                "{e}\n{label}: what was to be published is, and '{slug}' or its opening's is \
                 left on origin: `{VC} {label}` again deletes it there"
            )
        })?;
    }
    Ok(())
}

/// `cycle status`: where the cycle stands, a line each, read from the
/// record, the ladder, and the branch, nothing changed. What another
/// stage would refuse is said here and refuses nothing.
fn status(r: &Running) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    let mut out = Vec::new();
    let path = work.join(crate::commit::RECORD);
    if !path.is_file() {
        out.push(format!(
            "no {} in {}, so there is no cycle-record to read",
            crate::commit::RECORD,
            work.display()
        ));
        return Ok(out);
    }
    let todo = std::fs::read_to_string(&path)?;
    let Ok(cycle) = record::cycle_title(&todo) else {
        out.push("cycle: none in progress".to_string());
        let closed = record::closed_title(&todo);
        let cbm = known_bookmark(r, "cycle status")?;
        match (closed, cbm) {
            (Some(c), Some(cbm)) if jj::local_bookmark_exists(work, &cbm)? => {
                out.push(format!(
                    "closed: '{c}', its bookmark '{cbm}' not yet landed"
                ));
                out.push(
                    "next: `cycle land <TARGET> -s <SCOPE>` lands it, or `cycle close` changes \
                     its shape"
                        .to_string(),
                );
            }
            (Some(c), _) => {
                out.push(match landed_on(work, &record::landmarks(&todo))? {
                    Some(on) => format!("closed: '{c}', landed on {on}"),
                    None => {
                        format!("closed: '{c}', its bookmark gone and its commits on no bookmark")
                    }
                });
                let remote = jj::remote_bookmark_targets(work, "origin")?;
                let unpublished: Vec<String> = landed_bookmarks(work, &record::landmarks(&todo))?
                    .into_iter()
                    .filter(|b| remote.get(b.as_str()) != jj::cid_of(work, b).ok().as_ref())
                    .collect();
                out.push(match unpublished.as_slice() {
                    [] => "next: `cycle plan start --title \"<title>\"` opens one".to_string(),
                    names => format!(
                        "next: `cycle push -s <SCOPE>` publishes {}, landed here and not on \
                         origin",
                        names
                            .iter()
                            .map(|b| format!("'{b}'"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ),
                });
            }
            _ => out.push("next: `cycle plan start --title \"<title>\"` opens one".to_string()),
        }
        return Ok(out);
    };
    out.push(format!("cycle: {cycle}"));
    let bookmark = match cycle_bookmark(r, "cycle status") {
        Ok(b) => b,
        Err(e) => {
            out.push(format!("bookmark: not found: {e}"));
            return Ok(out);
        }
    };
    let place = match jj::local_bookmarks_at(work, "@")?.contains(&bookmark) {
        true => "on the work @, nothing committed",
        false if jj::local_bookmarks_at(work, "@-")?.contains(&bookmark) => "on the work @-",
        false => "not on the work @ or @-",
    };
    out.push(format!("bookmark: {bookmark}, {place}"));
    if let Err(e) = marks::refuse_off(work, &bookmark, "note") {
        out.push(e.to_string());
    }
    let commits = branch_titles(work, &bookmark)?;
    let branch = marks::revset(&bookmark);
    let local = match commits.is_empty() {
        true => 0,
        false => jj::cids_of(work, &format!("{branch} ~ ::remote_bookmarks()"))?
            .iter()
            .filter(|cid| jj::desc_of(work, cid).is_ok_and(|d| !d.trim().is_empty()))
            .count(),
    };
    out.push(format!(
        "commits: {} on the branch, {local} not pushed",
        commits.len()
    ));
    out.push(format!(
        "work @: {}",
        if jj::is_empty(work, "@")? {
            "empty"
        } else {
            "holds changes"
        }
    ));
    out.extend(
        aside::said(work, &bookmark)?
            .iter()
            .map(|kept| format!("aside: {kept}")),
    );
    let current = record::current_rung(work).ok().flatten();
    let rungs = record::rung_titles(&todo).and_then(|rungs| {
        let ladder = record::ladder_of(&cycle, &rungs, &commits, current.as_deref())?;
        Ok((rungs, ladder))
    });
    let (rungs, ladder) = match rungs {
        Ok(made) => made,
        Err(e) => {
            out.push(format!("ladder: not made: {e}"));
            return Ok(out);
        }
    };
    out.push("ladder:".to_string());
    // The titles alone: a link is for `zTOC.md`, where an editor follows
    // it, and in a terminal only doubles the line.
    out.extend(
        ladder
            .lines
            .iter()
            .map(|l| format!("  {}", record::unlinked(l))),
    );
    out.extend(ladder.findings.iter().map(|f| format!("note: {f}")));
    let file = work.join(record::LADDER_FILE);
    if file.is_file()
        && record::written_ladder(&std::fs::read_to_string(&file)?, &ladder.lines)
            .is_ok_and(|new| std::fs::read_to_string(&file).is_ok_and(|old| old != new))
    {
        out.push(format!(
            "note: the ladder in {} differs, and `cycle ladder` writes this one",
            record::LADDER_FILE
        ));
    }
    // Read from the headings, as every stage reads it, so a retitled
    // cycle's closing is known by the name its heading keeps.
    let closing = record::Bookends::of(&rungs).ok().map(|b| b.closing);
    // A committed rung still marked is under review until `rung next`,
    // the ladder having dropped a marker a later commit makes stale.
    if let Some(c) = current.as_ref().filter(|c| {
        commits.contains(c)
            && ladder
                .lines
                .iter()
                .any(|l| l.contains(" (current) ") && record::unlinked(l).ends_with(c.as_str()))
    }) {
        out.push(match local {
            0 => format!(
                "review: '{c}' is approved and pushed, and `rung next` marks it done and starts \
                 the next"
            ),
            _ => format!(
                "review: '{c}' is under review, its commit not pushed: `rung squash -s <SCOPE>` \
                 folds a fix into it, and `cycle push -s <SCOPE>`, the draft push, approves it"
            ),
        });
    }
    let started = current.filter(|c| rungs.contains(c) && !commits.contains(c));
    let next = rungs.iter().find(|r| !commits.contains(r));
    out.push(match (&started, commits.len(), next) {
        (Some(c), ..) if Some(c) == closing.as_ref() => format!(
            "next: '{c}' is started: `cycle close <TARGET> -s <SCOPE>` makes it a trapezoid from \
             the target, with no TARGET one from the opening, `--linear` a plain closing, or \
             `cycle close --squash -s <SCOPE> --body ...` makes the cycle one commit"
        ),
        (Some(c), 0, _) => format!(
            "next: '{c}' is started: `cycle plan commit -s <SCOPE>` commits the plan, the opening"
        ),
        (Some(c), ..) => {
            format!("next: '{c}' is started: `rung commit -s <SCOPE> --body ...` commits it")
        }
        (None, 0, _) => "next: `cycle plan commit -s <SCOPE>` commits the plan, the opening, or \
                         `cycle close --squash -s <SCOPE> --body ...` commits the work @ as the \
                         cycle's one commit"
            .to_string(),
        (None, _, Some(c)) if Some(c) == closing.as_ref() => format!(
            "next: `rung next` starts '{c}', or `cycle close --squash -s <SCOPE> --body ...` \
             makes the cycle one commit"
        ),
        (None, _, Some(c)) => format!("next: `rung next` starts '{c}'"),
        (None, _, None) => "next: every rung is done".to_string(),
    });
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::record::tests::{TODO, ZTOC};
    use super::*;
    use crate::test_helpers::{Fixture, description, jj_ok, test_ctx};
    use crate::{Cli, Commands};
    use clap::Parser;
    use std::fs;
    use std::path::Path;

    fn parse(args: &[&str]) -> Result<CycleArgs, String> {
        match Cli::try_parse_from(args) {
            Ok(Cli {
                command: Some(Commands::Cycle(a)),
                ..
            }) => Ok(a),
            Ok(_) => panic!("expected Cycle"),
            Err(e) => Err(e.to_string()),
        }
    }

    /// The params of `vc cycle <args>` in `repo`, `-s b` added for a
    /// stage that requires a scope when the test names none.
    fn params(repo: &Path, args: &[&str]) -> Result<CycleParams, String> {
        let mut all = vec!["vc", "cycle"];
        all.extend_from_slice(args);
        let scoped = ["close", "squash", "land", "ff"];
        if args.first().is_some_and(|a| scoped.contains(a)) && !args.contains(&"-s") {
            all.extend_from_slice(&["-s", "b"]);
        }
        if !args.is_empty() {
            all.extend_from_slice(&["-R", repo.to_str().expect("a utf-8 path")]);
        }
        CycleParams::try_from(&parse(&all)?)
    }

    fn run(repo: &Path, args: &[&str]) -> Result<(), String> {
        cycle(&mut test_ctx(), &params(repo, args)?).map_err(|e| e.to_string())
    }

    /// Commit `@` as a rung by the code `rung commit` runs, `--title`
    /// given as `rung commit` gives the current rung's, so a test names
    /// the rung without starting it, and `-s b` added when no `-s` is.
    fn commit(repo: &Path, args: &[&str]) -> Result<(), String> {
        let mut title = None;
        let mut all = vec!["vc", "rung", "commit"];
        let mut it = args.iter();
        while let Some(a) = it.next() {
            match *a {
                "--title" => title = it.next().map(|t| t.to_string()),
                a => all.push(a),
            }
        }
        if !args.contains(&"-s") {
            all.extend_from_slice(&["-s", "b"]);
        }
        all.extend_from_slice(&["-R", repo.to_str().expect("a utf-8 path")]);
        let a = match Cli::try_parse_from(all) {
            Ok(Cli {
                command: Some(Commands::Rung(a)),
                ..
            }) => a,
            Ok(_) => panic!("expected Rung"),
            Err(e) => return Err(e.to_string()),
        };
        let rung::RungParams::Commit(mut c) = rung::RungParams::try_from(&a)? else {
            panic!("expected rung commit");
        };
        c.rung.title = title;
        commit_rung(&mut test_ctx(), &c.rung, "rung commit").map_err(|e| e.to_string())
    }

    /// Run `vc rung <args>` in `repo`.
    fn rung(repo: &Path, args: &[&str]) -> Result<(), String> {
        let mut all = vec!["vc", "rung"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["-R", repo.to_str().expect("a utf-8 path")]);
        let a = match Cli::try_parse_from(all) {
            Ok(Cli {
                command: Some(Commands::Rung(a)),
                ..
            }) => a,
            Ok(_) => panic!("expected Rung"),
            Err(e) => return Err(e.to_string()),
        };
        let p = rung::RungParams::try_from(&a)?;
        <rung::RungArgs as SubcommandRunner>::run(&mut test_ctx(), &p).map_err(|e| e.to_string())
    }

    /// [`rung`] at a terminal, whose editor is the shell command `script`
    /// that edits the text, `$1` its file.
    fn rung_at_terminal(repo: &Path, args: &[&str], script: &str) -> Result<(), String> {
        let mut all = vec!["vc", "rung"];
        all.extend_from_slice(args);
        all.extend_from_slice(&["-R", repo.to_str().expect("a utf-8 path")]);
        let cli = Cli::try_parse_from(all).map_err(|e| e.to_string())?;
        let Some(Commands::Rung(a)) = cli.command else {
            panic!("expected Rung");
        };
        let p = rung::RungParams::try_from(&a)?;
        let mut ctx = test_ctx();
        ctx.stdin_is_tty = true;
        let words = ["sh", "-c", script, "sh"];
        ctx.editor = Some(crate::editor::Editor::from_words(&words).expect("an editor"));
        <rung::RungArgs as SubcommandRunner>::run(&mut ctx, &p).map_err(|e| e.to_string())
    }

    /// The path of the edited text that the refusal `err` names, and what
    /// it says before that.
    fn kept(err: &str) -> (&str, &str) {
        err.split_once("\nThe edited text is in ")
            .expect("its file")
    }

    /// With no cycle in progress and no text, `rung commit` asks for it in
    /// the editor, `@`'s description offered, and a bare `--bookmark` is
    /// named by the title saved. An emptied text commits nothing, and what
    /// refuses any commit refuses before the editor opens.
    #[test]
    fn rung_commit_without_a_cycle_asks_in_the_editor() {
        let fx = Fixture::new("alone-ask");
        let bare = ["commit", "-s", "b", "--bookmark"];
        let opened = "echo opened >&2; exit 1";
        let err = rung_at_terminal(&fx.work, &bare, opened).unwrap_err();
        assert!(err.contains("empty") && !err.contains("editor"), "{err}");

        fs::write(fx.work.join("abc.txt"), "abc\n").expect("write");
        jj_ok(&fx.work, &["describe", "-m", "feat: by hand"]);
        let err = rung_at_terminal(&fx.work, &bare[..3], opened).unwrap_err();
        assert!(err.contains("'main', a target"), "{err}");

        let seen = fx.base.join("seen");
        let empty = format!("cp \"$1\" '{}'; : >\"$1\"", seen.display());
        rung_at_terminal(&fx.work, &bare, &empty).expect("emptied");
        let offered = fs::read_to_string(&seen).expect("seen");
        assert!(offered.starts_with("feat: by hand\n\nJJ: "), "{offered}");
        assert_eq!(bookmarks_at(&fx.work), "", "nothing is made");

        let err = rung_at_terminal(&fx.work, &bare, "true").unwrap_err();
        let (why, file) = kept(&err);
        assert!(why.contains("no body"), "{why}");
        fs::remove_file(file).expect("ours");
        assert_eq!(bookmarks_at(&fx.work), "", "nothing is made");

        let write = "printf 'feat: asked\\n\\nWhy.\\n' >\"$1\"";
        rung_at_terminal(&fx.work, &bare, write).expect("committed");
        for repo in [&fx.work, &fx.bot] {
            let desc = description(repo, "@-");
            assert!(desc.starts_with("feat: asked\n\nWhy.\n\norepo: "), "{desc}");
        }
        assert_eq!(cid(&fx.work, "feat-asked"), cid(&fx.work, "@-"));

        // What is given is offered, and what is not is asked for.
        fs::write(fx.work.join("def.txt"), "def\n").expect("write");
        let titled = ["commit", "-s", "b", "--title", "feat: given"];
        rung_at_terminal(&fx.work, &titled, "printf 'How.\\n' >>\"$1\"").expect("a body added");
        assert!(description(&fx.work, "@-").starts_with("feat: given\n\nHow.\n"));
    }

    /// Make a commit of each scope `mix` names, in order, on the bookmark
    /// `topic`, and return each side's new commits, oldest first.
    fn mixed(fx: &Fixture, mix: &[&str]) -> (Vec<String>, Vec<String>) {
        for (n, scope) in mix.iter().enumerate() {
            fs::write(fx.work.join(format!("{n}.txt")), "x\n").expect("write");
            fs::write(fx.bot.join(format!("{n}.jsonl")), "{}\n").expect("write");
            let title = format!("feat: {scope} {n}");
            let mut all = vec!["commit", "-s", scope, "--title", &title, "--body", "Why."];
            if *scope != "a" {
                all.extend(["--bookmark", "topic"]);
            }
            rung(&fx.work, &all).unwrap_or_else(|e| panic!("{mix:?} at {n}: {e}"));
        }
        let made = |repo: &Path| {
            let cids = jj::cids_of(repo, "main@origin..@-").expect("commits");
            let chids = cids.iter().map(|c| jj::chid_of(repo, c).expect("a change"));
            chids.collect()
        };
        (made(&fx.work), made(&fx.bot))
    }

    /// The changes each of `commits` names, by its place in `others`.
    fn links(repo: &Path, commits: &[String], others: &[String]) -> Vec<Vec<usize>> {
        let named = |c: &String| {
            let ochids = crate::desc_helpers::extract_ochids(&description(repo, c));
            let place = |o: &String| others.iter().position(|x| x == o);
            ochids
                .iter()
                .map(|o| place(o).expect("one made here"))
                .collect()
        };
        commits.iter().map(named).collect()
    }

    /// `desc check` over what is not on `origin`, both sides.
    fn check_links(fx: &Fixture) -> Result<(), String> {
        let check = crate::desc::check::DescCheckParams {
            revision: "main@origin..@-".to_string(),
            limit: None,
            repos: vec![
                ("work".to_string(), fx.work.clone()),
                ("agent".to_string(), fx.bot.clone()),
            ],
            other_repo: None,
            id_len: crate::desc_helpers::DEFAULT_ID_LEN,
        };
        crate::desc::check::desc_check(&test_ctx(), &check).map_err(|e| e.to_string())
    }

    /// Any mix of `-s w`, `-s a`, and `-s b` is linked both ways, with no
    /// option: 1:1, N:1, 1:M, and N:M. Each list is the places of the
    /// commits named on the other side.
    #[test]
    fn rung_commit_links_every_shape() {
        type Links<'a> = &'a [&'a [usize]];
        let shapes: [(&str, &[&str], Links, Links); 5] = [
            ("1-1", &["b", "b"], &[&[0], &[1]], &[&[0], &[1]]),
            ("n-1", &["w", "w", "a"], &[&[0], &[0]], &[&[0, 1]]),
            ("n-1-b", &["w", "b"], &[&[0], &[0]], &[&[0, 1]]),
            ("1-m", &["a", "a", "b"], &[&[0, 1, 2]], &[&[0], &[0], &[0]]),
            (
                "n-m",
                &["a", "w", "w", "a"],
                &[&[0, 1], &[1]],
                &[&[0], &[0, 1]],
            ),
        ];
        for (tag, mix, work_names, agent_names) in shapes {
            let fx = Fixture::new(&format!("links-{tag}"));
            let (work, agent) = mixed(&fx, mix);
            assert_eq!(links(&fx.work, &work, &agent), work_names, "{tag}: work");
            assert_eq!(links(&fx.bot, &agent, &work), agent_names, "{tag}: agent");
            check_links(&fx).unwrap_or_else(|e| panic!("{tag}: {e}"));
        }
    }

    /// `n` commits on each side with no links, as `jj commit` makes them.
    fn unlinked(tag: &str, n: usize) -> Fixture {
        let fx = Fixture::new(tag);
        for repo in [&fx.work, &fx.bot] {
            for i in 0..n {
                fs::write(repo.join(format!("{i}.md")), "x\n").expect("write");
                jj_ok(
                    repo,
                    &["commit", "-m", &format!("feat: by hand {i}\n\nWhy.")],
                );
            }
        }
        fx
    }

    /// The changes on a side that `origin` does not have, oldest first.
    fn made(repo: &Path) -> Vec<String> {
        let cids = jj::cids_of(repo, "main@origin..@-").expect("commits");
        let chids = cids.iter().map(|c| jj::chid_of(repo, c).expect("a change"));
        chids.collect()
    }

    /// `rung link` makes each shape from commits that exist already, their
    /// text kept and no bookmark moved, and a second run changes nothing.
    /// A dry run writes nothing.
    #[test]
    fn rung_link_links_the_commits_named() {
        for (tag, w, a) in [
            ("1-1", "@-", "@-"),
            ("n-1", "@--::@-", "@-"),
            ("1-m", "@-", "@--::@-"),
            ("n-m", "@--::@-", "@--::@-"),
        ] {
            let fx = unlinked(&format!("chosen-{tag}"), 2);
            let (w, a) = (format!("w={w}"), format!("agent={a}"));
            let named = ["link", "-r", &w, "-r", &a];
            jj_ok(&fx.work, &["bookmark", "create", "topic", "-r", "@--"]);
            let topic = jj::chid_of(&fx.work, "topic").expect("a change");
            let before = (cid(&fx.work, "@-"), cid(&fx.bot, "@-"));
            rung(&fx.work, &[&named[..], &["--dry-run"]].concat()).expect("a dry run");
            assert_eq!((cid(&fx.work, "@-"), cid(&fx.bot, "@-")), before, "{tag}");

            rung(&fx.work, &named).unwrap_or_else(|e| panic!("{tag}: {e}"));
            let (work, agent) = (made(&fx.work), made(&fx.bot));
            let count = |v: Vec<Vec<usize>>| v.iter().filter(|l| !l.is_empty()).count();
            let from_work = links(&fx.work, &work, &agent);
            let from_agent = links(&fx.bot, &agent, &work);
            let n = |r: &str| if r.ends_with("@--::@-") { 2 } else { 1 };
            assert_eq!(count(from_work.clone()), n(&w), "{tag}: {from_work:?}");
            assert_eq!(count(from_agent.clone()), n(&a), "{tag}: {from_agent:?}");
            for (i, l) in from_work.iter().enumerate() {
                assert!(
                    l.iter().all(|j| from_agent[*j].contains(&i)),
                    "{tag}: both ways"
                );
                assert!(l.is_empty() || l.len() == n(&a), "{tag}: {from_work:?}");
            }
            let desc = untrailered(&description(&fx.work, "@-"));
            assert_eq!(desc.trim_end(), "feat: by hand 1\n\nWhy.");
            let after = (cid(&fx.work, "@-"), cid(&fx.bot, "@-"));
            assert_eq!(jj::chid_of(&fx.work, "topic").expect("a change"), topic);
            rung(&fx.work, &named).expect("again");
            assert_eq!(
                (cid(&fx.work, "@-"), cid(&fx.bot, "@-")),
                after,
                "{tag}: no change"
            );
        }
    }

    /// The commits named link to each other alone: the same command swaps
    /// the partners of two pairs, and it mends a 2:2. A commit not named
    /// loses its link to one that is, and its `orepo:` with the last one.
    #[test]
    fn rung_link_replaces_the_links() {
        let fx = unlinked("link-replace", 2);
        let link = |w: &str, a: &str| {
            let (w, a) = (format!("w={w}"), format!("a={a}"));
            rung(&fx.work, &["link", "-r", &w, "-r", &a]).expect("linked");
        };
        let names = || {
            let (work, agent) = (made(&fx.work), made(&fx.bot));
            (
                links(&fx.work, &work, &agent),
                links(&fx.bot, &agent, &work),
            )
        };
        let one = |i: usize| vec![i];
        link("@--", "@--");
        link("@-", "@-");
        assert_eq!(names(), (vec![one(0), one(1)], vec![one(0), one(1)]));

        link("@-", "@--");
        assert_eq!(names(), (vec![vec![], one(0)], vec![one(1), vec![]]));
        for (repo, rev) in [(&fx.work, "@--"), (&fx.bot, "@-")] {
            assert!(!description(repo, rev).contains("orepo:"), "{rev}");
        }
        link("@--", "@-");
        let swapped = (vec![one(1), one(0)], vec![one(1), one(0)]);
        assert_eq!(names(), swapped);
        check_links(&fx).expect("two pairs");

        link("@--::@-", "@--::@-");
        assert_eq!(names().0.concat().len(), 4, "a 2:2");
        link("@-", "@--");
        assert_eq!(names(), swapped, "one command mends it");
        check_links(&fx).expect("two pairs");
    }

    /// A published work commit that is not named is refused too, when a
    /// link to it would be removed, and nothing is changed.
    #[test]
    fn rung_link_keeps_the_links_of_published_work() {
        let fx = unlinked("link-published", 2);
        rung(&fx.work, &["link", "-r", "w=@--", "-r", "a=@--"]).expect("a pair");
        jj_ok(&fx.work, &["bookmark", "create", "topic", "-r", "@--"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "topic"]);
        let before = (cid(&fx.work, "@-"), cid(&fx.bot, "@-"));
        let named = ["link", "-r", "w=@-", "-r", "a=@--"];
        let err = rung(&fx.work, &named).unwrap_err();
        assert!(err.contains("never rewritten"), "{err}");
        assert_eq!((cid(&fx.work, "@-"), cid(&fx.bot, "@-")), before);
        rung(&fx.work, &[&named[..], &["--bookmark", "topic"]].concat()).expect("our draft");
        assert!(!description(&fx.work, "@--").contains("ochid:"));
        check_links(&fx).expect("the links left go both ways");
    }

    /// A commit made by `jj commit` in a cycle is above the cycle's
    /// bookmark, and it is linked there.
    #[test]
    fn rung_link_links_a_commit_above_the_cycles_bookmark() {
        let fx = planned("link-above");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        for repo in [&fx.work, &fx.bot] {
            fs::write(repo.join("by-hand.txt"), "x\n").expect("write");
            jj_ok(repo, &["commit", "-m", "feat: by hand\n\nWhy."]);
        }
        rung(&fx.work, &["link", "-r", "w=@-", "-r", "a=@-"]).expect("linked");
        check_links(&fx).expect("a pair");
    }

    /// `rung link` is refused where it can do no good, with nothing
    /// changed, and an agent commit that is pushed is rewritten only with
    /// `--yes`.
    #[test]
    fn rung_link_refuses_what_it_cannot_link() {
        let fx = unlinked("link-refused", 2);
        for (words, says) in [
            (&["link"][..], "required"),
            (&["link", "-r", "w=@-"], "no agent commits are named"),
            (&["link", "-r", "a=@-"], "no work commits are named"),
            (&["link", "-r", "@-", "-r", "a=@-"], "whose commits"),
            (&["link", "-r", "b=@-"], "whose commits"),
            (&["link", "-r", "w=", "-r", "a=@-"], "blank"),
            (&["link", "-r", "w=@-", "-r", "work=@--"], "given twice"),
            (&["link", "-r", "w=@-", "-r", "a=none()"], "names no commit"),
            (
                &["link", "-r", "w=@-::@", "-r", "a=@-"],
                "`rung commit -s w`",
            ),
            (&["link", "-r", "w=@-", "-r", "a=@"], "`rung commit -s a`"),
            (
                &["link", "-r", "w=main::@-", "-r", "a=@-"],
                "never rewritten",
            ),
            (&["commit", "-r", "@-"], "unexpected argument"),
        ] {
            let err = rung(&fx.work, words).unwrap_err();
            assert!(err.contains(says), "{words:?}: {err}");
        }
        // `main@origin` is history whatever bookmark is named as the cycle's.
        let named = [
            "link",
            "-r",
            "w=main::@-",
            "-r",
            "a=@-",
            "--bookmark",
            "main",
        ];
        let err = rung(&fx.work, &named).unwrap_err();
        assert!(err.contains("never rewritten"), "{err}");

        let of = |repo: &Path| (cid(repo, "@-"), cid(repo, "@--"));
        jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
        jj_ok(&fx.bot, &["git", "push", "--bookmark", "main"]);
        let before = (of(&fx.work), of(&fx.bot));
        let named = ["link", "-r", "w=@--::@-", "-r", "a=@--::@-"];
        let err = rung(&fx.work, &named).unwrap_err();
        assert!(err.contains("--yes answers"), "{err}");
        assert_eq!((of(&fx.work), of(&fx.bot)), before, "nothing is linked");
        rung(&fx.work, &[&named[..], &["--yes"]].concat()).expect("rewritten");
        assert!(description(&fx.bot, "main").contains("ochid"));
    }

    /// A commit with no description is refused, on either side, since its
    /// trailers would be all of it.
    #[test]
    fn rung_link_refuses_a_commit_with_no_description() {
        for side in ["w", "a"] {
            let fx = unlinked(&format!("link-bare-{side}"), 1);
            let repo = if side == "w" { &fx.work } else { &fx.bot };
            jj_ok(repo, &["describe", "-r", "@-", "-m", ""]);
            let err = rung(&fx.work, &["link", "-r", "w=@-", "-r", "a=@-"]).unwrap_err();
            assert!(err.contains("has no description"), "{side}: {err}");
        }
    }

    /// `rung describe -r` with no cycle in progress changes the commit named,
    /// in either repo, its trailers kept. The two of a pair change together,
    /// `-s` picks one, and a dry run writes nothing.
    #[test]
    fn describe_changes_any_commit() {
        let fx = unlinked("describe-any", 2);
        let d = |args: &[&str]| rung(&fx.work, &[&["describe"], args].concat());
        let both = |rev: &str| (description(&fx.work, rev), description(&fx.bot, rev));
        d(&["-r", "@--", "--title", "feat: alone"]).expect("the work commit");
        d(&["-r", "a=@--", "--body", "Agent why."]).expect("the agent commit");
        let (work, agent) = both("@--");
        assert_eq!(work.trim_end(), "feat: alone\n\nWhy.");
        assert_eq!(agent.trim_end(), "feat: by hand 0\n\nAgent why.");

        rung(&fx.work, &["link", "-r", "w=@-", "-r", "a=@-"]).expect("a pair");
        let before = both("@-");
        d(&["-r", "a=@-", "--title", "feat: dry", "--dry-run"]).expect("a dry run");
        assert_eq!(both("@-"), before);
        for (named, title) in [("w=@-", "feat: by work"), ("agent=@-", "feat: by agent")] {
            d(&["-r", named, "--title", title]).expect("the pair");
            let (work, agent) = both("@-");
            assert!(work.starts_with(&format!("{title}\n\nWhy.\n")), "{work}");
            assert_eq!(untrailered(&work), untrailered(&agent));
        }
        check_links(&fx).expect("the links are kept");
        d(&["-r", "@-", "--title", "feat: one side", "-s", "a"]).expect("one side");
        assert_eq!(title_of(&fx.work, "@-"), "feat: by agent");
        assert_eq!(title_of(&fx.bot, "@-"), "feat: one side");
    }

    /// In a shape that is not 1:1, only the commit named changes.
    #[test]
    fn describe_changes_one_commit_of_many() {
        let fx = unlinked("describe-many", 2);
        let all = ["link", "-r", "w=@--::@-", "-r", "a=@--::@-"];
        rung(&fx.work, &all).expect("n:m");
        let kept = (description(&fx.work, "@-"), description(&fx.bot, "@-"));
        let text = ["describe", "-r", "w=@--", "--title", "feat: only"];
        rung(&fx.work, &text).expect("described");
        assert_eq!(title_of(&fx.work, "@--"), "feat: only");
        assert_eq!(title_of(&fx.bot, "@--"), "feat: by hand 0");
        assert_eq!(
            kept,
            (description(&fx.work, "@-"), description(&fx.bot, "@-"))
        );
        check_links(&fx).expect("the links are kept");
        let err = rung(&fx.work, &[&text[..], &["-s", "a"]].concat()).unwrap_err();
        assert!(err.contains("-s w writes it"), "{err}");
    }

    /// With no text given, the editor has the commit's own, and a commit
    /// with no description is given one.
    #[test]
    fn describe_any_commit_opens_an_editor() {
        let fx = unlinked("describe-any-editor", 1);
        let named = ["describe", "-r", "a=@-"];
        let seen = fx.base.join("seen");
        let look = format!("cp \"$1\" '{}'", seen.display());
        rung_at_terminal(&fx.work, &named, &look).expect("unchanged");
        let shown = fs::read_to_string(&seen).expect("seen");
        assert!(
            shown.starts_with("feat: by hand 0\n\nWhy.\n\nJJ: "),
            "{shown}"
        );
        jj_ok(&fx.bot, &["describe", "-r", "@-", "-m", ""]);
        let err = rung(&fx.work, &[&named[..], &["--body", "b"]].concat()).unwrap_err();
        assert!(err.contains("needs one: --title"), "{err}");
        let write = "printf 'feat: asked\n\nHow.\n' >\"$1\"";
        rung_at_terminal(&fx.work, &named, write).expect("edited");
        assert_eq!(description(&fx.bot, "@-").trim_end(), "feat: asked\n\nHow.");
    }

    /// `rung describe -r` is refused, with nothing changed, where the
    /// commit may not be rewritten or the change says nothing. A draft of
    /// the user's own is named by `--bookmark`.
    #[test]
    fn describe_refuses_what_it_cannot_change() {
        let fx = unlinked("describe-refused", 2);
        let of = |repo: &Path| (cid(repo, "@-"), cid(repo, "@--"));
        let before = (of(&fx.work), of(&fx.bot));
        for (rev, says) in [
            ("main", "never rewritten"),
            ("w=", "blank"),
            ("none()", "names 0 commits"),
            ("a=@--::@-", "names 2 commits"),
            ("@", "`rung commit`"),
            ("a=@", "`rung commit`"),
            ("a=root()", "root commit"),
        ] {
            let err = rung(&fx.work, &["describe", "-r", rev, "--title", "feat: n"]).unwrap_err();
            assert!(err.contains(says), "{rev}: {err}");
        }
        for (args, says) in [
            (&["--title", " "][..], "not blank"),
            (&["--body", " "], "blank"),
            (&["--title", "feat: by hand 1"], "already"),
            (&["--title", "feat: n", "--rename-bookmark"], "the cycle"),
        ] {
            let err = rung(&fx.work, &[&["describe", "-r", "@-"], args].concat()).unwrap_err();
            assert!(err.contains(says), "{args:?}: {err}");
        }
        assert_eq!((of(&fx.work), of(&fx.bot)), before);

        jj_ok(&fx.work, &["bookmark", "create", "topic", "-r", "@-"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "topic"]);
        let text = ["describe", "-r", "@-", "--title", "feat: n"];
        let err = rung(&fx.work, &text).unwrap_err();
        assert!(err.contains("--bookmark <NAME> names it"), "{err}");
        rung(&fx.work, &[&text[..], &["--bookmark", "topic"]].concat()).expect("our draft");
        assert_eq!(title_of(&fx.work, "topic"), "feat: n");
    }

    /// A commit made by `jj commit` in a cycle is made a rung by the title
    /// of one with no commit. On the cycle's branch any other title is
    /// refused, and a rung named by its agent commit is changed as a rung.
    #[test]
    fn describe_makes_a_stray_commit_a_rung() {
        let fx = planned("describe-stray");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        fs::write(fx.work.join("by-hand.txt"), "x\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "by hand\n\nWhy."]);
        let titled = |t: &str| rung(&fx.work, &["describe", "-r", "@-", "--title", t]);
        titled("feat: aside").expect("above the bookmark a title is free");
        run_move(&fx, "@-");
        let err = titled("feat: no such").unwrap_err();
        assert!(err.contains("these are left:\n  feat: one rung"), "{err}");
        let body = ["describe", "-r", "@-", "--body", "A new why."];
        rung(&fx.work, &body).expect("a body alone");
        titled("feat: one rung").expect("the rung's title");
        assert_eq!(
            description(&fx.work, "@-").trim_end(),
            "feat: one rung\n\nA new why.\n\nSee details in TODO.md:\n##### feat: one rung"
        );
        run(&fx.work, &["ladder"]).expect("the ladder");
        assert!(ladder_lines(&fx.work)[1].contains("(done) [feat: one rung]"));

        let opening = format!("a={}", partner_at(&fx, "@--"));
        let named = ["describe", "-r", &opening, "--title", "docs: the plan"];
        rung(&fx.work, &named).expect("the opening, by its agent commit");
        assert_eq!(title_of(&fx.work, "@--"), "docs: the plan");
        assert!(ladder_lines(&fx.work)[0].contains("[docs: the plan]"));
    }

    /// Move the cycle's bookmark in the work repo to `rev`.
    fn run_move(fx: &Fixture, rev: &str) {
        jj_ok(&fx.work, &["bookmark", "set", "feat-a-cycle", "-r", rev]);
    }

    /// `-s a` in a cycle is no rung: it takes its own title, the ladder is
    /// as it was, and it goes onto the agent `main`. A `--bookmark` or a
    /// `--land` is refused, and so is no text with no terminal.
    #[test]
    fn an_agent_commit_in_a_cycle_is_no_rung() {
        let fx = planned("agent-alone");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        let ladder = ladder_lines(&fx.work);
        fs::write(fx.bot.join("j.jsonl"), "{}\n").expect("write");
        let text = [
            "commit",
            "-s",
            "a",
            "--title",
            "docs: so far",
            "--body",
            "Why.",
        ];
        let err = rung(&fx.work, &[&text[..], &["--bookmark", "x"]].concat()).unwrap_err();
        assert!(err.contains("no --bookmark"), "{err}");
        let err = rung(&fx.work, &text[..3]).unwrap_err();
        assert!(err.contains("give --title and --body"), "{err}");
        rung(&fx.work, &text).expect("the agent half alone");
        assert_eq!(title_of(&fx.bot, "main"), "docs: so far");
        assert_eq!(ladder_lines(&fx.work), ladder);

        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "Why."]).expect("the rung");
        let named = crate::desc_helpers::extract_ochids(&description(&fx.work, "@-"));
        assert_eq!(named.len(), 2, "both agent commits: {named:?}");
        check_links(&fx).expect("linked both ways");
    }

    /// A squash folds the work `@` away, and an agent commit that names it
    /// then names the commit it is folded into: a rung's, and the one that
    /// `cycle close --squash` makes.
    #[test]
    fn a_squash_keeps_an_agent_commits_link() {
        let fx = planned("agent-alone-squash");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "Why."]).expect("the rung");
        let reviewed = jj::chid_of(&fx.work, "@-").expect("a change");
        for n in ["1", "2"] {
            fs::write(fx.work.join("work.txt"), n).expect("a fix");
            fs::write(fx.bot.join(n), n).expect("the journal");
            rung(
                &fx.work,
                &["commit", "-s", "a", "--title", "docs: x", "--body", "y"],
            )
            .expect("mid-review");
            if n == "1" {
                rung(&fx.work, &["squash", "-s", "w"]).expect("folded");
                assert_eq!(jj::chid_of(&fx.work, "@-").expect("a change"), reviewed);
                check_links(&fx).expect("re-pointed by the fold");
            }
        }
        run(&fx.work, &["close", "--squash", "--body", "All of it."]).expect("one commit");
        check_links(&fx).expect("re-pointed by the close");
        let named = crate::desc_helpers::extract_ochids(&description(&fx.work, "@-"));
        assert_eq!(named.len(), 4, "every agent commit: {named:?}");
    }

    /// `rung commit -s p` leaves what `jj commit` would: the description
    /// alone, no bookmark moved, and the other repo of a dual workspace as
    /// it was. A subdirectory finds its repo, and what needs a bookmark is
    /// refused without one.
    #[test]
    fn rung_commit_of_one_repo_is_jj_commit() {
        let fx = Fixture::new("plain-side");
        let sub = fx.work.join("sub");
        fs::create_dir_all(&sub).expect("a directory");
        fs::write(sub.join("a.txt"), "a\n").expect("write");
        fs::write(fx.bot.join("j.jsonl"), "{}\n").expect("write");
        let plain = ["commit", "-s", "p", "--title", "feat: x", "--body", "Why."];
        for more in [&["--push"][..], &["--land", "main"]] {
            let err = rung(&fx.work, &[&plain[..], more].concat()).unwrap_err();
            assert!(err.contains("-s p"), "{err}");
        }
        for (at, repo, other) in [(&sub, &fx.work, &fx.bot), (&fx.bot, &fx.bot, &fx.work)] {
            let (main, there) = (cid(repo, "main"), cid(other, "@-"));
            rung(at, &plain).expect("committed");
            assert_eq!(description(repo, "@-").trim_end(), "feat: x\n\nWhy.");
            assert_eq!(cid(repo, "main"), main, "no bookmark moved");
            assert_eq!(
                jj_ok(repo, &["log", "-r", "@-", "--no-graph", "-T", "bookmarks"]),
                ""
            );
            assert_eq!(cid(other, "@-"), there, "the other repo is as it was");
        }

        fs::write(fx.work.join("b.txt"), "b\n").expect("write");
        rung(&fx.work, &[&plain[..], &["--bookmark", "wip"]].concat()).expect("on a bookmark");
        assert_eq!(cid(&fx.work, "wip"), cid(&fx.work, "@-"));
        assert!(!description(&fx.work, "@-").contains("ochid:"));
    }

    /// During a cycle `-s p` commits a side's `@` as no rung, the ladder
    /// as it was, and in a plain repo it commits the current rung.
    #[test]
    fn rung_commit_of_one_repo_during_a_cycle() {
        let fx = planned("plain-in-cycle");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        fs::write(fx.work.join("a.txt"), "a\n").expect("write");
        let ladder = ladder_lines(&fx.work);
        let plain = ["commit", "-s", "p", "--title", "wip: x", "--body", "Why."];
        rung(&fx.work, &plain).expect("a local save");
        assert_eq!(title_of(&fx.work, "@-"), "wip: x");
        assert_eq!(ladder_lines(&fx.work), ladder);
        assert_eq!(
            title_of(&fx.work, "feat-a-cycle"),
            "feat: a cycle (opening)"
        );

        let por = crate::test_helpers::FixturePor::new("plain-in-cycle-por");
        fs::write(por.work.join("TODO.md"), TODO).expect("write");
        fs::write(por.work.join("zTOC.md"), ZTOC).expect("write");
        run(&por.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        let err = rung(&por.work, &plain).unwrap_err();
        assert!(err.contains("is in progress"), "{err}");
    }

    /// In a cycle `rung commit` asks for the body that `@` lacks, the
    /// rung's title offered. A changed title is refused, the text kept,
    /// and a body on `@` opens no editor.
    #[test]
    fn a_rung_with_no_body_asks_in_the_editor() {
        let fx = planned("rung-ask");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        let commit = ["commit", "-s", "b"];
        let opened = "echo opened >&2; exit 1";
        let err = rung_at_terminal(&fx.work, &commit, "true; exit 1").unwrap_err();
        assert!(
            err.contains("editor"),
            "zTOC.md is changed, so it opens: {err}"
        );
        fs::remove_file(err.rsplit(' ').next().expect("a path")).expect("ours");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let err =
            rung_at_terminal(&fx.work, &["commit", "-s", "b", "--bookmark"], opened).unwrap_err();
        assert!(err.contains("name the bookmark"), "{err}");

        let err = rung_at_terminal(&fx.work, &commit, "sed -i '1s/one/a new/' \"$1\"").unwrap_err();
        let (why, file) = kept(&err);
        assert!(why.contains("rung describe --title"), "{why}");
        fs::remove_file(file).expect("ours");
        rung_at_terminal(&fx.work, &commit, ": >\"$1\"").expect("emptied");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");

        rung_at_terminal(&fx.work, &commit, "sed -i '2s/^/\\nWhy.\\n/' \"$1\"").expect("asked");
        assert_eq!(
            untrailered(&description(&fx.work, "@-")).trim_end(),
            "feat: one rung\n\nWhy.\n\nSee details in TODO.md:\n##### feat: one rung"
        );

        let fx = planned("rung-ask-not");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        rung(&fx.work, &["describe", "--body", "On it."]).expect("described");
        rung_at_terminal(&fx.work, &commit, opened).expect("no editor");
        assert!(description(&fx.work, "@-").contains("\n\nOn it.\n"));
    }

    /// Rename the cycle in progress by `rung describe`, `args` the new
    /// title and any options after it.
    fn rename(repo: &Path, args: &[&str]) -> Result<(), String> {
        let todo = fs::read_to_string(repo.join("TODO.md")).expect("read TODO.md");
        let cycle = record::cycle_title(&todo)?;
        let mut all = vec!["describe", cycle.as_str(), "--title"];
        all.extend_from_slice(args);
        rung(repo, &all)
    }

    /// The ladder lines of the working copy's `zTOC.md`, the bullets
    /// under `## Ladder`.
    fn ladder_lines(repo: &Path) -> Vec<String> {
        fs::read_to_string(repo.join("zTOC.md"))
            .expect("read zTOC.md")
            .lines()
            .skip_while(|l| *l != "## Ladder")
            .skip(1)
            .take_while(|l| !l.starts_with("## "))
            .filter(|l| l.starts_with("- "))
            .map(String::from)
            .collect()
    }

    /// The local bookmarks on the work `@`.
    fn bookmarks_at(repo: &Path) -> String {
        jj_ok(
            repo,
            &["log", "-r", "@", "--no-graph", "-T", "local_bookmarks"],
        )
    }

    fn write_record(fx: &Fixture) {
        fs::write(fx.work.join("TODO.md"), TODO).expect("write");
        fs::write(fx.work.join("zTOC.md"), ZTOC).expect("write");
    }

    /// A stage is required, each a subcommand, the plan's options are
    /// its own, and it needs a name, a title. A title ending as a
    /// bookend does is taken as it is.
    #[test]
    fn a_stage_is_required() {
        let err = parse(&["vc", "cycle"]).unwrap_err();
        assert!(err.contains("plan") && err.contains("close"), "{err}");
        let err = parse(&["vc", "cycle", "--no-record"]).unwrap_err();
        assert!(err.contains("--no-record"), "{err}");
        let err = parse(&["vc", "cycle", "--open"]).unwrap_err();
        assert!(err.contains("--open"), "the stage flags are gone: {err}");
        let fx = Fixture::new("cycle-stage");
        for args in [&["plan", "start"][..], &["plan", "start", "--dry-run"]] {
            let err = run(&fx.work, args).expect_err("no terminal, and no dry editor");
            assert!(
                err.contains("--title") && err.contains("--bookmark"),
                "{err}"
            );
        }
        let err = params(&fx.work, &["plan", "start", "--no-record"]).unwrap_err();
        assert!(err.contains("names the bookmark"), "{err}");
        let err = params(&fx.work, &["plan", "start", "--bookmark", "b", "-s", "b"]).unwrap_err();
        assert!(err.contains("-s picks"), "{err}");
        let CycleParams::Open(o) =
            params(&fx.work, &["plan", "start", "--title", "feat: x (opening)"]).expect("params")
        else {
            panic!("expected Open");
        };
        assert_eq!(o.record.as_deref(), Some("feat: x (opening)"));
        assert_eq!(o.open.bookmark, "feat-x-opening");
    }

    /// `cycle plan` makes the bookmark on the work `@` and writes the
    /// record into the working copy, nothing committed, and a dry run
    /// does neither.
    #[test]
    fn open_makes_the_bookmark_and_the_record() {
        let fx = Fixture::new("cycle-open");
        write_record(&fx);
        run(
            &fx.work,
            &["plan", "start", "--title", "feat: a cycle", "--dry-run"],
        )
        .expect("a dry run");
        assert_eq!(bookmarks_at(&fx.work), "", "a dry run makes none");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);

        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        assert_eq!(bookmarks_at(&fx.work), "feat-a-cycle feat-a-cycle.opening");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(todo.contains("## In Progress\n\nThe record's home.\n\n### feat: a cycle\n"));
        assert!(!todo.contains("chore: the last cycle"), "{todo}");
        let ztoc = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();
        assert!(
            ztoc.contains(
                "- [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "{ztoc}"
        );
        assert_eq!(
            jj_ok(&fx.work, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "false",
            "the record is in the working copy"
        );
    }

    /// A cycle in progress is refused before the bookmark is made, and
    /// a name in use before the record is written.
    #[test]
    fn open_refuses_before_anything_is_made() {
        let fx = Fixture::new("cycle-open-refused");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        let err = run(&fx.work, &["plan", "start", "--title", "fix: another"]).unwrap_err();
        assert!(err.contains("in progress"), "{err}");
        assert_eq!(
            bookmarks_at(&fx.work),
            "feat-a-cycle feat-a-cycle.opening",
            "no second pair"
        );

        let fx = Fixture::new("cycle-open-in-use");
        write_record(&fx);
        jj_ok(
            &fx.work,
            &["bookmark", "create", "feat-a-cycle", "-r", "main"],
        );
        let err = run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).unwrap_err();
        assert!(err.contains("exists"), "{err}");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);
    }

    /// A fresh workspace's record is `init`'s skeletons, which a plan
    /// writes the cycle into, and a workspace without them, made before
    /// `init` wrote them, gets them from the plan, a dry run writing
    /// none. `--no-record` and a bookmark with no title get the bookmark
    /// alone.
    #[test]
    fn open_makes_the_bookmark_alone() {
        let fx = Fixture::new("cycle-open-alone");
        let skeleton = |name: &str| fs::read_to_string(fx.work.join(name)).unwrap();
        assert_eq!(skeleton("TODO.md"), record::TODO_SKELETON, "init's");
        assert_eq!(skeleton("zTOC.md"), record::LADDER_SKELETON, "init's");
        run(
            &fx.work,
            &["plan", "start", "--title", "feat: a cycle", "--no-record"],
        )
        .expect("alone");
        assert_eq!(bookmarks_at(&fx.work), "feat-a-cycle feat-a-cycle.opening");
        assert_eq!(
            skeleton("TODO.md"),
            record::TODO_SKELETON,
            "--no-record writes none"
        );

        let fx = Fixture::new("cycle-open-skeleton");
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("planned");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(
            todo.contains("## In Progress\n\n### feat: a cycle\n")
                && todo.contains("##### feat: a cycle (opening)")
                && todo.contains("## Todo\n\n## Ideas\n"),
            "{todo}"
        );
        let ztoc = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();
        assert!(
            ztoc.contains(
                "## Ladder\n\n- [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "{ztoc}"
        );
        run(&fx.work, &["ladder"]).expect("the skeleton's record is a cycle's");

        let fx = Fixture::new("cycle-open-neither");
        fs::remove_file(fx.work.join("TODO.md")).expect("remove init's");
        fs::remove_file(fx.work.join("zTOC.md")).expect("remove init's");
        run(
            &fx.work,
            &["plan", "start", "--title", "feat: a cycle", "--dry-run"],
        )
        .expect("a dry run");
        assert!(!fx.work.join("TODO.md").exists(), "a dry run writes none");
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("planned");
        assert!(
            fs::read_to_string(fx.work.join("TODO.md"))
                .unwrap()
                .contains("### feat: a cycle\n"),
            "the skeleton is made, the record in it"
        );

        let fx = Fixture::new("cycle-open-one-missing");
        fs::write(fx.work.join("TODO.md"), TODO).expect("write");
        fs::remove_file(fx.work.join("zTOC.md")).expect("remove init's");
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("planned");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(
            todo.contains("The record's home."),
            "the file there is kept: {todo}"
        );
        assert!(
            fs::read_to_string(fx.work.join("zTOC.md"))
                .unwrap()
                .contains("- [feat: a cycle (opening)]"),
            "the missing one is made"
        );

        let fx = Fixture::new("cycle-open-no-record");
        write_record(&fx);
        run(
            &fx.work,
            &["plan", "start", "--title", "feat: a cycle", "--no-record"],
        )
        .expect("opened");
        assert_eq!(bookmarks_at(&fx.work), "feat-a-cycle feat-a-cycle.opening");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);

        let fx = Fixture::new("cycle-open-named");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--bookmark", "mine"]).expect("opened");
        assert_eq!(bookmarks_at(&fx.work), "mine mine.opening");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);
    }

    /// `cycle ladder` makes the ladder from the rung headings, a commit of
    /// a rung's title making it done, and a commit that is no rung's is
    /// refused, the ladder left as it was.
    #[test]
    fn ladder_is_made_from_the_headings_and_the_commits() {
        let fx = Fixture::new("cycle-ladder");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let planned = todo.replace(
            "##### feat: a cycle (closing)",
            "##### feat: one rung\n\nIts intent.\n\n##### feat: a cycle (closing)",
        );
        fs::write(fx.work.join("TODO.md"), planned).expect("write");
        let ladder = || fs::read_to_string(fx.work.join("zTOC.md")).unwrap();

        run(&fx.work, &["ladder", "--dry-run"]).expect("a dry run");
        assert!(
            !ladder().contains("feat: one rung"),
            "a dry run writes none"
        );
        run(&fx.work, &["ladder"]).expect("made");
        assert!(
            ladder().contains(
                "- [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - [feat: one rung](TODO.md#feat-one-rung)\n\
                 - [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "{}",
            ladder()
        );

        jj_ok(&fx.work, &["commit", "-m", "feat: a cycle (opening)"]);
        run(&fx.work, &["ladder"]).expect("made");
        assert!(
            ladder().contains(
                "- 0 (done) [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - [feat: one rung](TODO.md#feat-one-rung)\n"
            ),
            "{}",
            ladder()
        );

        let before = ladder();
        jj_ok(&fx.work, &["commit", "-m", "wip: not a rung"]);
        jj_ok(
            &fx.work,
            &["bookmark", "move", "feat-a-cycle", "--to", "@-"],
        );
        let err = run(&fx.work, &["ladder"]).unwrap_err();
        assert!(err.contains("'wip: not a rung'"), "{err}");
        assert_eq!(ladder(), before);
    }

    /// `cycle ladder` reads the cycle in progress, so it takes no title, and
    /// once a rung is done needs the cycle's bookmarks: a pair renamed is
    /// found by the commits it holds, and with none it is refused.
    #[test]
    fn ladder_needs_the_cycle_and_its_bookmark() {
        let fx = Fixture::new("cycle-ladder-needs");
        write_record(&fx);
        let err = params(&fx.work, &["ladder", "--title", "feat: x"]).unwrap_err();
        assert!(err.contains("unexpected argument '--title'"), "{err}");
        let err = run(&fx.work, &["ladder"]).unwrap_err();
        assert!(err.contains("no cycle in progress"), "{err}");

        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        commit(&fx.work, &[]).expect("the opening");
        jj_ok(&fx.work, &["bookmark", "rename", "feat-a-cycle", "mine"]);
        jj_ok(
            &fx.work,
            &["bookmark", "rename", "feat-a-cycle.opening", "mine.opening"],
        );
        run(&fx.work, &["ladder"]).expect("the pair that holds @-, whatever its name");
        jj_ok(&fx.work, &["bookmark", "create", "other", "-r", "@-"]);
        run(&fx.work, &["ladder"]).expect("a bookmark with no OBM is no cycle's");
        jj_ok(&fx.work, &["bookmark", "delete", "mine", "mine.opening"]);
        let err = run(&fx.work, &["ladder"]).unwrap_err();
        assert!(
            err.contains("'feat-a-cycle'") && err.contains("--bookmark"),
            "{err}"
        );
        jj_ok(&fx.work, &["bookmark", "create", "mine", "-r", "@-"]);
        jj_ok(
            &fx.work,
            &["bookmark", "create", "mine.opening", "-r", "@-"],
        );
        run(&fx.work, &["ladder", "--bookmark", "mine"]).expect("made");
    }

    /// A file's text at a revision.
    fn file_at(repo: &Path, rev: &str, file: &str) -> String {
        jj_ok(
            repo,
            &["file", "show", "-r", rev, &format!("root:\"{file}\"")],
        )
    }

    /// An opened cycle with one work rung planned, its edits in `@`.
    fn planned(tag: &str) -> Fixture {
        let fx = Fixture::new(tag);
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let planned = todo.replace(
            "##### feat: a cycle (closing)",
            "##### feat: one rung\n\nIts intent.\n\n##### feat: a cycle (closing)",
        );
        fs::write(fx.work.join("TODO.md"), planned).expect("write");
        fx
    }

    /// The cycle's first commit is its opening, titled and bodied by
    /// default, the ladder in it showing it current, under review,
    /// the cycle's bookmark on it, and the pair stamped.
    #[test]
    fn the_first_commit_is_the_opening() {
        let fx = planned("cycle-commit-opening");
        commit(&fx.work, &["--dry-run"]).expect("a dry run");
        assert_eq!(
            bookmarks_at(&fx.work),
            "feat-a-cycle feat-a-cycle.opening",
            "nothing committed"
        );
        assert!(
            !fs::read_to_string(fx.work.join("zTOC.md"))
                .unwrap()
                .contains("(done) [feat: a cycle (opening)]"),
            "a dry run writes no ladder"
        );

        commit(&fx.work, &[]).expect("the opening");
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with(
                "feat: a cycle (opening)\n\nOpens the cycle \"feat: a cycle\".\n\nSee details in \
                 TODO.md:\n### feat: a cycle\n"
            ),
            "{desc}"
        );
        assert!(desc.contains("ochid: "), "{desc}");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-a-cycle feat-a-cycle.opening"
        );
        assert!(
            file_at(&fx.work, "@-", "zTOC.md").contains(
                "- 0 (current) [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - [feat: one rung](TODO.md#feat-one-rung)\n\
                 - [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "the commit carries the ladder, the opening current while it is reviewed"
        );
        assert!(
            description(&fx.bot, "@-").starts_with("feat: a cycle (opening)\n"),
            "the agent half is made too"
        );
    }

    /// A work rung gives its title, a rung heading, and its body, one
    /// `--body` a paragraph, the pointer to its record added, and the
    /// ladder in its commit shows it done.
    #[test]
    fn a_work_rung_is_committed_under_its_heading() {
        let fx = planned("cycle-commit-rung");
        commit(&fx.work, &[]).expect("the opening");
        // A bookmark of the user's beside the agent `main`, which a
        // plain commit could not choose between.
        jj_ok(&fx.bot, &["bookmark", "create", "marker", "-r", "@-"]);
        let marker = crate::test_helpers::chid(&fx.bot, "marker");
        fs::write(fx.work.join("work.txt"), "the rung's work\n").expect("write");
        let rung = [
            "--title",
            "feat: one rung",
            "--body",
            "Why.",
            "--body",
            "Solution: how.",
        ];
        commit(&fx.work, &rung).expect("the rung");
        assert_eq!(
            crate::test_helpers::chid(&fx.bot, "main"),
            crate::test_helpers::chid(&fx.bot, "@-"),
            "a cycle's command names the agent main, and advances it unpushed"
        );
        assert_eq!(
            crate::test_helpers::chid(&fx.bot, "marker"),
            marker,
            "the user's is left"
        );
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with(
                "feat: one rung\n\nWhy.\n\nSolution: how.\n\nSee details in TODO.md:\n##### \
                 feat: one rung\n"
            ),
            "{desc}"
        );
        assert!(
            file_at(&fx.work, "@-", "zTOC.md").contains(
                "- 0 (done) [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)\n\
                 - 1 (current) [feat: one rung](TODO.md#feat-one-rung)\n\
                 - [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "the commit carries the ladder, the rung current while it is reviewed"
        );
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-a-cycle",
            "the cycle's bookmark is the one advanced"
        );
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "main", "--no-graph", "-T", "description"]
            ),
            jj_ok(
                &fx.work,
                &[
                    "log",
                    "-r",
                    "main@origin",
                    "--no-graph",
                    "-T",
                    "description"
                ]
            ),
            "main is left where it was"
        );
    }

    /// Refused before anything is made, the ladder as it was: a first
    /// commit under another title, a work rung with no title or body, a
    /// title that is no rung's, one committed already, the closing's,
    /// and an empty working copy.
    #[test]
    fn a_commit_that_is_no_rungs_is_refused() {
        let fx = planned("cycle-commit-refused");
        let rung = ["--title", "feat: one rung", "--body", "b"];
        let err = commit(&fx.work, &rung).unwrap_err();
        assert!(err.contains("its opening"), "{err}");
        commit(&fx.work, &[]).expect("the opening");
        let ladder = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();

        let err = commit(&fx.work, &rung).unwrap_err();
        assert!(err.contains("nothing to commit"), "{err}");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let err = commit(&fx.work, &[]).unwrap_err();
        assert!(err.contains("a work rung"), "{err}");
        let err = commit(&fx.work, &["--title", "feat: one rung"]).unwrap_err();
        assert!(err.contains("--body"), "{err}");
        let err = commit(&fx.work, &["--title", "feat: unplanned", "--body", "b"]).unwrap_err();
        assert!(err.contains("no rung of the cycle"), "{err}");
        let err = commit(
            &fx.work,
            &["--title", "feat: a cycle (closing)", "--body", "b"],
        )
        .unwrap_err();
        assert!(err.contains("cycle close"), "{err}");
        let err = commit(
            &fx.work,
            &["--title", "feat: a cycle (opening)", "--body", "b"],
        )
        .unwrap_err();
        assert!(err.contains("its commit already"), "{err}");
        assert_eq!(fs::read_to_string(fx.work.join("zTOC.md")).unwrap(), ladder);
        assert_eq!(
            description(&fx.work, "@-").lines().next(),
            Some("feat: a cycle (opening)")
        );
    }

    /// `-s` is optional with the stages that write commits and taken
    /// by no other, it is checked against the workspace, `w` makes the
    /// work half alone, and a plain repo's commit carries no trailer.
    #[test]
    fn the_scope_is_optional_and_fits_the_workspace() {
        for stage in [vec!["close"], vec!["land", "main"], vec!["push"]] {
            let mut argv = vec!["vc", "cycle"];
            argv.extend(&stage);
            parse(&argv).unwrap_or_else(|e| panic!("{stage:?}: -s is optional: {e}"));
        }
        let err = commit(Path::new("."), &["-s"]).unwrap_err();
        assert!(err.contains("--scope"), "rung commit: {err}");
        for stage in ["ladder", "status"] {
            parse(&["vc", "cycle", stage]).expect("no scope needed");
        }
        let fx = planned("cycle-commit-scope");
        let err = params(&fx.work, &["status", "-s", "b"]).unwrap_err();
        assert!(err.contains("unexpected argument '-s'"), "{err}");
        let err = params(&fx.work, &["land", "main", "-s", "p"]).unwrap_err();
        assert!(err.contains("dual workspace"), "{err}");
        let err = params(&fx.work, &["plan", "commit", "-s", "p"]).unwrap_err();
        assert!(err.contains("dual workspace"), "{err}");
        let agent_at = jj_ok(
            &fx.bot,
            &["log", "-r", "@", "--no-graph", "-T", "change_id.short(12)"],
        );
        commit(&fx.work, &["-s", "w"]).expect("the work half");
        assert!(description(&fx.work, "@-").contains(&format!("ochid: {agent_at}")));
        assert_eq!(
            jj_ok(
                &fx.bot,
                &["log", "-r", "@", "--no-graph", "-T", "change_id.short(12)"]
            ),
            agent_at,
            "the agent @ is left as it is"
        );

        let por = crate::test_helpers::FixturePor::new("cycle-commit-por");
        fs::write(por.work.join("TODO.md"), TODO).expect("write");
        fs::write(por.work.join("zTOC.md"), ZTOC).expect("write");
        let err = commit(&por.work, &["-s", "b"]).unwrap_err();
        assert!(err.contains("plain repo"), "{err}");
        run(&por.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        commit(&por.work, &["-s", "p"]).expect("the opening");
        let desc = description(&por.work, "@-");
        assert!(desc.starts_with("feat: a cycle (opening)\n"), "{desc}");
        assert!(!desc.contains("ochid:"), "{desc}");
    }

    /// The commit ids of a revision's parents, in order.
    fn parents(repo: &Path, rev: &str) -> Vec<String> {
        jj_ok(
            repo,
            &[
                "log",
                "-r",
                rev,
                "--no-graph",
                "-T",
                "parents.map(|p| p.commit_id()).join(\" \")",
            ],
        )
        .split_whitespace()
        .map(str::to_string)
        .collect()
    }

    fn title_of(repo: &Path, rev: &str) -> String {
        description(repo, rev)
            .lines()
            .next()
            .unwrap_or_default()
            .to_string()
    }

    /// The titles of the commits above `main`, oldest first.
    fn above_main(repo: &Path) -> Vec<String> {
        jj_ok(
            repo,
            &[
                "log",
                "-r",
                "main..@-",
                "--no-graph",
                "--reversed",
                "-T",
                "description.first_line() ++ \"\\n\"",
            ],
        )
        .lines()
        .map(str::to_string)
        .collect()
    }

    /// The record is moved and the ladder is one unlinked rung, in the
    /// commit `rev`.
    fn assert_closed_single(repo: &Path, rev: &str) {
        let todo = file_at(repo, rev, "TODO.md");
        let closed = &todo[todo.find("## Closed").expect("closed")..];
        assert!(
            !closed.contains("#### Rungs"),
            "a single step has no rungs: {closed}"
        );
        assert!(todo.contains("_No cycle currently in progress._"), "{todo}");
        assert!(
            todo.contains("## Closed\n\nThe last cycle's record.\n\n### feat: a cycle\n"),
            "{todo}"
        );
        assert!(
            file_at(repo, rev, "zTOC.md").contains("## Ladder\n\n- 0 (done) feat: a cycle\n\n")
        );
    }

    /// A branch with nothing committed closes as one commit made from
    /// the work `@`, under the bare cycle title, its body required.
    #[test]
    fn a_cycle_with_no_commit_closes_as_one_commit() {
        let fx = Fixture::new("cycle-close-none");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        fs::write(fx.work.join("work.txt"), "the work\n").expect("write");
        let err = run(&fx.work, &["close", "--squash"]).unwrap_err();
        assert!(
            err.contains("--body") && err.contains("--default-body"),
            "{err}"
        );
        let err = run(&fx.work, &["close", "main", "--squash", "--body", "b"]).unwrap_err();
        assert!(
            err.contains("cannot be used with"),
            "the one commit joins nothing: {err}"
        );
        run(
            &fx.work,
            &[
                "close",
                "--squash",
                "--body",
                "Why.\n\nSolution: how.",
                "--dry-run",
            ],
        )
        .expect("a dry run");
        assert!(above_main(&fx.work).is_empty(), "a dry run commits nothing");

        run(
            &fx.work,
            &["close", "--squash", "--body", "Why.\n\nSolution: how."],
        )
        .expect("closed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert!(
            description(&fx.work, "@-").contains("Solution: how.\n\n"),
            "the body, then trailers"
        );
        assert_closed_single(&fx.work, "@-");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-a-cycle feat-a-cycle.opening"
        );
        assert!(
            title_of(&fx.bot, "@-") == "feat: a cycle",
            "the agent half is made"
        );
    }

    /// A branch of one commit, the opening, closes into it: the work
    /// `@` folded in, the title losing " opening", the trailer kept.
    #[test]
    fn a_cycle_of_one_commit_closes_into_it() {
        let fx = Fixture::new("cycle-close-one");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        commit(&fx.work, &[]).expect("the opening");
        let opening = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "change_id.short(12)"],
        );
        let trailer = |d: String| {
            d.lines()
                .find(|l| l.starts_with("ochid:"))
                .map(str::to_string)
        };
        let stamped = trailer(description(&fx.work, "@-"));
        fs::write(fx.work.join("work.txt"), "the work\n").expect("write");

        run(&fx.work, &["close", "--squash", "--default-body"]).expect("closed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "change_id.short(12)"]
            ),
            opening,
            "the opening's change is the one kept"
        );
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with("feat: a cycle\n\nCloses the cycle \"feat: a cycle\"."),
            "{desc}"
        );
        assert_eq!(trailer(desc), stamped, "its trailer is kept");
        assert_eq!(
            file_at(&fx.work, "@-", "work.txt"),
            "the work",
            "the work @ is folded in"
        );
        assert_closed_single(&fx.work, "@-");
    }

    /// A ladder closes with its own commit, linear by default, titled
    /// and bodied by default, the record moved and every rung done.
    #[test]
    fn a_ladder_closes_with_a_closing_commit() {
        let fx = planned("cycle-close-ladder");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        let tip = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        jj_ok(&fx.work, &["new", "feat-a-cycle-"]);
        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(err.contains("not on the work @ or @-"), "{err}");
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);

        run(&fx.work, &["close", "--linear"]).expect("closed");
        assert_eq!(
            above_main(&fx.work),
            [
                "feat: a cycle (opening)",
                "feat: one rung",
                "feat: a cycle (closing)"
            ]
        );
        assert_eq!(
            parents(&fx.work, "@-"),
            [tip],
            "linear, the ladder's tip its one parent"
        );
        let desc = description(&fx.work, "@-");
        assert!(
            desc.contains(
                "Closes the cycle \"feat: a cycle\".\n\nSee details in TODO.md:\n### feat: a cycle\n"
            ),
            "{desc}"
        );
        let todo = file_at(&fx.work, "@-", "TODO.md");
        assert!(todo.contains("_No cycle currently in progress._"), "{todo}");
        assert!(
            todo.contains("## Closed\n\nThe last cycle's record.\n\n### feat: a cycle\n"),
            "{todo}"
        );
        assert!(
            file_at(&fx.work, "@-", "zTOC.md").contains(
                "- 1 (done) [feat: one rung](TODO.md#feat-one-rung)\n\
                 - 2 (done) [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)\n"
            ),
            "every rung is done"
        );
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-a-cycle"
        );
    }

    /// A trapezoid, the default, makes the target the closing's first
    /// parent, and a head `--join` lists is another, after the ladder's
    /// tip.
    #[test]
    fn a_trapezoid_joins_the_destination_and_the_heads_listed() {
        let fx = planned("cycle-close-trapezoid");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        let tip = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        let main = jj_ok(
            &fx.work,
            &["log", "-r", "main", "--no-graph", "-T", "commit_id"],
        );
        // Another line off main, joined as a head.
        jj_ok(&fx.work, &["new", "main", "-m", "feat: another line"]);
        fs::write(fx.work.join("side.txt"), "side\n").expect("write");
        let side = jj_ok(
            &fx.work,
            &["log", "-r", "@", "--no-graph", "-T", "commit_id"],
        );
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
        let side = jj_ok(
            &fx.work,
            &["log", "-r", &side, "--no-graph", "-T", "commit_id"],
        );

        run(&fx.work, &["close", "main", "--join", &side]).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        assert_eq!(parents(&fx.work, "@-"), [main, tip, side]);
        assert_eq!(
            file_at(&fx.work, "@-", "side.txt"),
            "side",
            "the head's tree is merged"
        );
        assert_eq!(file_at(&fx.work, "@-", "work.txt"), "work");
    }

    /// With no TARGET the closing's first parent is the opening, and it
    /// lands on the target `--land` names. A bare `--land` has none, and a
    /// cycle with no rung has one parent and not two.
    #[test]
    fn a_bare_close_is_a_trapezoid_from_the_opening() {
        let err = params(&laddered("cycle-bare-land").work, &["close", "--land"]).unwrap_err();
        assert!(err.contains("none is given: --land <TARGET>"), "{err}");

        let fx = planned("cycle-bare-no-rung");
        commit(&fx.work, &[]).expect("the opening");
        let err = run(&fx.work, &["close"]).unwrap_err();
        assert!(
            err.contains("has no rung") && err.contains("--linear"),
            "{err}"
        );

        let fx = laddered("cycle-bare-close");
        let opening = cid(&fx.work, "feat-a-cycle.opening");
        let tip = cid(&fx.work, "@-");
        run(&fx.work, &["close", "--land", "main"]).expect("closed and landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle (closing)");
        assert_eq!(parents(&fx.work, "main"), [opening, tip]);
    }

    /// A cycle closed from its opening is squashed as any closed one is,
    /// though its first parent is a commit of the cycle.
    #[test]
    fn a_draft_closed_from_its_opening_squashes_into_one_commit() {
        let fx = laddered("cycle-bare-squash");
        let opening = jj::chid_of(&fx.work, "feat-a-cycle.opening").expect("the opening");
        run(&fx.work, &["close"]).expect("closed");
        run(&fx.work, &["close", "--squash", "--body", "b"]).expect("squashed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(
            jj::chid_of(&fx.work, "@-").expect("the commit"),
            opening,
            "the opening's change id is kept"
        );
        assert_eq!(parents(&fx.work, "@-"), [cid(&fx.work, "main")]);
    }

    /// The change id, the text, and the agent partner's text of a closing,
    /// which a new shape keeps.
    fn closing_kept(fx: &Fixture) -> [String; 3] {
        [
            jj::chid_of(&fx.work, "@-").expect("the closing"),
            description(&fx.work, "@-"),
            description(&fx.bot, "main"),
        ]
    }

    /// A closed cycle takes each ladder shape from each other one: the
    /// parents change, and the text, the change id, and the partner stay.
    /// The shape it has already changes nothing, nor does a dry run.
    #[test]
    fn a_closed_cycle_takes_each_shape_from_each_other() {
        let fx = laddered("cycle-reshape");
        let [main, opening, tip] = ["main", "feat-a-cycle.opening", "@-"].map(|r| cid(&fx.work, r));
        run(&fx.work, &["close", "main"]).expect("closed");
        let kept = closing_kept(&fx);
        let target = (vec!["close", "main"], vec![main, tip.clone()]);
        let bare = (vec!["close"], vec![opening, tip.clone()]);
        let linear = (vec!["close", "--linear"], vec![tip]);
        for (args, want) in [&bare, &linear, &target, &linear, &bare, &target] {
            let before = parents(&fx.work, "@-");
            let mut dry = args.clone();
            dry.push("--dry-run");
            run(&fx.work, &dry).expect("a dry run");
            assert_eq!(parents(&fx.work, "@-"), before, "{dry:?} changes nothing");
            run(&fx.work, args).unwrap_or_else(|e| panic!("{args:?}: {e}"));
            assert_eq!(&parents(&fx.work, "@-"), want, "{args:?}");
            assert_eq!(closing_kept(&fx), kept, "{args:?}");
            assert_eq!(
                cid(&fx.work, "feat-a-cycle"),
                cid(&fx.work, "@-"),
                "{args:?}: the bookmark follows"
            );
        }
        let (at, commits) = (cid(&fx.work, "@-"), all_commits(&fx.work));
        run(&fx.work, &["close", "main"]).expect("that shape already");
        assert_eq!(cid(&fx.work, "@-"), at, "nothing changed");
        assert_eq!(all_commits(&fx.work), commits);
    }

    /// Commit `file` on `main` as someone else's work, and put the work `@`
    /// back on the cycle.
    fn main_moves(fx: &Fixture, file: &str) {
        jj_ok(&fx.work, &["new", "main", "-m", "feat: someone else's"]);
        fs::write(fx.work.join(file), "theirs\n").expect("write");
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "main"]);
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
    }

    /// A target that moved after the close is taken in by naming it again,
    /// and then the Land works. Another shape leaves its work out, and then
    /// the squash works.
    #[test]
    fn a_new_shape_takes_a_moved_target_in_or_leaves_it_out() {
        let fx = laddered("cycle-reshape-moved");
        run(&fx.work, &["close"]).expect("closed");
        main_moves(&fx, "other.txt");
        let err = run(&fx.work, &["land", "main"]).unwrap_err();
        assert!(
            err.contains("`cycle close main`") && !err.contains("abandon"),
            "{err}"
        );
        run(&fx.work, &["close", "main"]).expect("taken in");
        assert_eq!(parents(&fx.work, "@-")[0], cid(&fx.work, "main"));
        assert_eq!(file_at(&fx.work, "@-", "other.txt"), "theirs");
        assert!(fx.work.join("other.txt").is_file(), "in the working copy");

        let err = run(&fx.work, &["close", "--squash", "--body", "b"]).unwrap_err();
        assert!(err.contains("`cycle close` leaves the"), "{err}");
        run(&fx.work, &["close"]).expect("left out");
        assert!(!fx.work.join("other.txt").exists(), "out again");
        run(&fx.work, &["close", "main", "--land"]).expect("taken in and landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle (closing)");
        assert_eq!(file_at(&fx.work, "main", "other.txt"), "theirs");
    }

    /// What a new shape refuses, with nothing changed: a merge that
    /// conflicts, a text, a joined head it would drop, an edit in `@`, a
    /// cycle of one commit, and a landed one.
    #[test]
    fn a_new_shape_refuses_and_changes_nothing() {
        let fx = laddered("cycle-reshape-refused");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        main_moves(&fx, "work.txt");
        let before = (cid(&fx.work, "@-"), bookmark_list(&fx.work));
        let refused = |args: &[&str], want: &str| {
            let err = run(&fx.work, args).unwrap_err();
            assert!(err.contains(want), "{args:?}: {err}");
            assert_eq!(
                (cid(&fx.work, "@-"), bookmark_list(&fx.work)),
                before,
                "{args:?}: nothing changed"
            );
        };
        refused(&["close", "main"], "has conflicts");
        assert_eq!(
            fs::read_to_string(fx.work.join("work.txt")).expect("read"),
            file_at(&fx.work, "@-", "work.txt") + "\n",
            "the working copy is as it was"
        );
        for text in [["--title", "t"], ["--body", "b"]] {
            refused(&["close", text[0], text[1]], "rung describe -r @-");
        }
        refused(&["close", "--dead-end"], "rung describe -r @-");
        fs::write(fx.work.join("edit.txt"), "x\n").expect("write");
        refused(&["close"], "`rung squash` folds the edits");
        fs::remove_file(fx.work.join("edit.txt")).expect("remove");

        jj_ok(&fx.work, &["new", "main-", "-m", "feat: a head"]);
        fs::write(fx.work.join("side.txt"), "side\n").expect("write");
        jj_ok(&fx.work, &["bookmark", "create", "side", "-r", "@"]);
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
        run(&fx.work, &["close", "--join", "side"]).expect("the head joined");
        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(err.contains("would drop it"), "{err}");
        run(&fx.work, &["close", "--linear", "--join", "side"]).expect("the head kept");
        assert_eq!(parents(&fx.work, "@-")[1], cid(&fx.work, "side"));

        let fx = laddered("cycle-reshape-one");
        run(&fx.work, &["close", "--squash", "--body", "b"]).expect("one commit");
        let err = run(&fx.work, &["close", "main"]).unwrap_err();
        assert!(err.contains("has no other shape"), "{err}");
        run(&fx.work, &["land", "main"]).expect("landed");
        let err = run(&fx.work, &["close", "main"]).unwrap_err();
        assert!(err.contains("landed or gone"), "{err}");
    }

    /// The cycle's own two bookmarks are no target, of a closing, a Land,
    /// or a fast-forward, and the refusal says which one was named.
    #[test]
    fn a_cycles_own_bookmarks_are_no_target() {
        let fx = laddered("cycle-own-target");
        let own = "marks this cycle's own opening";
        let opening = "feat-a-cycle.opening";
        let before = bookmark_list(&fx.work);
        for args in [
            vec!["close", opening],
            vec!["close", "--linear", "--land", opening],
        ] {
            let err = run(&fx.work, &args).unwrap_err();
            assert!(err.contains(own), "{args:?}: {err}");
        }
        let err = run(&fx.work, &["close", "feat-a-cycle"]).unwrap_err();
        assert!(err.contains("is this cycle's own bookmark"), "{err}");
        assert_eq!(bookmark_list(&fx.work), before, "nothing moved");

        run(&fx.work, &["close", "--linear"]).expect("closed");
        for args in [["land", opening], ["ff", opening]] {
            let err = run(&fx.work, &args).unwrap_err();
            assert!(err.contains(own), "{args:?}: {err}");
        }
    }

    /// A dead end is always a closing commit, titled so, and a branch
    /// with no commit has none to close.
    #[test]
    fn a_dead_end_is_a_closing_commit() {
        let fx = planned("cycle-close-dead-end");
        let err = run(&fx.work, &["close", "--linear", "--dead-end"]).unwrap_err();
        assert!(err.contains("no commit"), "{err}");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "kept\n").expect("write");
        run(&fx.work, &["close", "--linear", "--dead-end"]).expect("closed");
        assert_eq!(
            above_main(&fx.work),
            [
                "feat: a cycle (opening)",
                "feat: a cycle (dead-end closing)"
            ]
        );
    }

    /// A cycle whose title was changed in the record by hand keeps its
    /// closing's heading, and `cycle status` knows it for the closing
    /// and not a work rung.
    #[test]
    fn status_knows_a_retitled_cycles_closing() {
        let fx = laddered("cycle-status-retitled");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace("### feat: a cycle\n", "### feat: renamed\n"),
        )
        .expect("write");
        let CycleParams::Status(r) = params(&fx.work, &["status"]).expect("params") else {
            panic!("expected Status");
        };
        let s = super::status(&r).expect("status").join("\n");
        assert!(
            s.contains("`rung next` starts 'feat: a cycle (closing)', or `cycle close --squash"),
            "{s}"
        );
    }

    /// A cycle opened under the bare form, its headings ending
    /// " opening" and " closing", is committed, its status names its
    /// closing, retitled in its own form, and closed, as a
    /// ladder and as a dead end.
    #[test]
    fn a_cycle_in_the_bare_form_runs_to_its_close() {
        for (tag, dead_end, closing) in [
            ("cycle-bare-ladder", false, "feat: renamed closing"),
            (
                "cycle-bare-dead-end",
                true,
                "feat: renamed dead-end closing",
            ),
        ] {
            let fx = planned(tag);
            let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
            fs::write(
                fx.work.join("TODO.md"),
                todo.replace(" (opening)", " opening")
                    .replace(" (closing)", " closing"),
            )
            .expect("write");
            rung(&fx.work, &["describe", "--title", "feat: a cycle opening"]).expect("on @ too");
            commit(&fx.work, &[]).expect("the opening");
            assert_eq!(above_main(&fx.work), ["feat: a cycle opening"]);
            rename(&fx.work, &["feat: renamed"]).expect("retitled");
            assert_eq!(above_main(&fx.work), ["feat: renamed opening"]);
            fs::write(fx.work.join("work.txt"), "kept\n").expect("write");
            let mut args = vec!["close", "--linear"];
            if dead_end {
                args.push("--dead-end");
            }
            run(&fx.work, &args).expect("closed");
            assert_eq!(title_of(&fx.work, "@-"), closing);
        }
    }

    /// A title is not checked, and a bookend's suffix is always
    /// appended to it. So a title may end in the word "opening", or in
    /// a suffix itself, which is then written twice. Each cycle here is
    /// retitled before its opening, committed, and closed, as a ladder
    /// or as a dead end.
    #[test]
    fn a_title_ending_as_a_bookend_does_runs_to_its_close() {
        for (tag, title, dead_end, opening, closing) in [
            (
                "cycle-word-opening",
                "feat: a cycle's opening",
                false,
                "feat: a cycle's opening (opening)",
                "feat: a cycle's opening (closing)",
            ),
            (
                "cycle-word-closing",
                "feat: a dead-end closing",
                true,
                "feat: a dead-end closing (opening)",
                "feat: a dead-end closing (dead-end closing)",
            ),
            (
                "cycle-suffix-opening",
                "feat: x (opening)",
                false,
                "feat: x (opening) (opening)",
                "feat: x (opening) (closing)",
            ),
            (
                "cycle-suffix-closing",
                "(closing)",
                true,
                "(closing) (opening)",
                "(closing) (dead-end closing)",
            ),
        ] {
            let fx = planned(tag);
            rename(&fx.work, &[title]).expect("retitled");
            commit(&fx.work, &[]).expect("the opening");
            assert_eq!(above_main(&fx.work), [opening]);
            fs::write(fx.work.join("work.txt"), "kept\n").expect("write");
            let mut args = vec!["close", "--linear"];
            if dead_end {
                args.push("--dead-end");
            }
            run(&fx.work, &args).expect("closed");
            assert_eq!(title_of(&fx.work, "@-"), closing);
        }
    }

    /// A cycle retitled after its opening is committed closes and
    /// lands with no flag: the bookends read from the rung headings, so
    /// the closing carries the name its heading keeps, a dead end takes
    /// the same stem, and the bookmark is found under the title it was
    /// made with, before the close and after it.
    #[test]
    fn a_retitled_cycle_closes_and_lands_under_its_headings() {
        let fx = laddered("cycle-close-retitled");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace("### feat: a cycle\n", "### feat: a renamed cycle\n"),
        )
        .expect("write");
        run(&fx.work, &["ladder"]).expect("the ladder fits");
        run(&fx.work, &["close", "--linear", "--dead-end", "--dry-run"]).expect("a dead end fits");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        assert_eq!(
            above_main(&fx.work),
            [
                "feat: a cycle (opening)",
                "feat: one rung",
                "feat: a cycle (closing)"
            ]
        );
        let todo = file_at(&fx.work, "@-", "TODO.md");
        assert!(todo.contains("### feat: a renamed cycle\n"), "{todo}");
        assert_eq!(
            record::landmarks(&todo),
            [
                "feat: a renamed cycle",
                "feat: a cycle (dead-end closing)",
                "feat: a cycle (closing)"
            ]
        );
        let closing = cid(&fx.work, "@-");
        run(&fx.work, &["land", "main"]).expect("landed");
        assert_eq!(cid(&fx.work, "main"), closing);
        assert!(
            !jj_ok(&fx.work, &["bookmark", "list"]).contains("feat-a-cycle"),
            "the cycle's bookmark, found under its first title, is deleted"
        );
    }

    /// The opening's agent partner, the agent commit its `ochid:` names.
    fn partner(fx: &Fixture) -> String {
        let named = crate::desc_helpers::extract_ochids(&description(&fx.work, "@-"));
        assert_eq!(named.len(), 1, "the opening names one agent commit");
        named[0].clone()
    }

    /// A description less its trailers, which differ in a pair.
    fn untrailered(desc: &str) -> String {
        desc.lines()
            .filter(|l| !l.starts_with("ochid:") && !l.starts_with("orepo:"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `rung describe` of the cycle re-describes the opening and its agent partner
    /// alike, a partner already pushed too. Each commit keeps its
    /// trailers and its change id, and `--dry-run` re-describes neither.
    /// The same title is refused once the pair carries it.
    #[test]
    fn retitle_re_describes_the_pair() {
        let fx = planned("cycle-retitle-pair");
        commit(&fx.work, &[]).expect("the opening");
        run(&fx.work, &["push", "-s", "b"]).expect("the draft pushed");
        let (opening, agent) = (crate::test_helpers::chid(&fx.work, "@-"), partner(&fx));
        let ochids = |repo: &Path, rev: &str| {
            crate::desc_helpers::extract_ochids(&description(repo, rev)).join(",")
        };
        let (names_agent, names_work) = (ochids(&fx.work, "@-"), ochids(&fx.bot, &agent));

        rename(&fx.work, &["feat: newer", "--dry-run"]).expect("a dry run");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");
        assert_eq!(title_of(&fx.bot, &agent), "feat: a cycle (opening)");

        rename(&fx.work, &["feat: newer"]).expect("retitled");
        assert_eq!(title_of(&fx.work, "@-"), "feat: newer (opening)");
        assert_eq!(
            title_of(&fx.bot, &agent),
            "feat: newer (opening)",
            "the agent partner is re-described too"
        );
        assert_eq!(
            untrailered(&description(&fx.work, "@-")),
            untrailered(&description(&fx.bot, &agent)),
            "the pair carries one description"
        );
        assert_eq!(crate::test_helpers::chid(&fx.work, "@-"), opening);
        assert_eq!(ochids(&fx.work, "@-"), names_agent, "the work trailers");
        assert_eq!(ochids(&fx.bot, &agent), names_work, "the agent trailers");
        run(&fx.work, &["ladder"]).expect("the ladder fits");
        let err = rename(&fx.work, &["feat: newer"]).unwrap_err();
        assert!(err.contains("already"), "{err}");

        // A retitle is undone by another.
        rename(&fx.work, &["feat: a cycle"]).expect("retitled back");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");
        assert_eq!(title_of(&fx.bot, &agent), "feat: a cycle (opening)");
    }

    /// A title is replaced only where it is whole. A body the user wrote
    /// is kept, one that has the title inside a longer title among them.
    /// The agent partner is found by the links, whatever its title is,
    /// and an agent commit that names more than this one commit is kept.
    #[test]
    fn a_retitle_replaces_whole_titles_and_follows_the_links() {
        let own = "Why, as in feat: a cycles of more.";
        let fx = planned("cycle-retitle-whole");
        run(&fx.work, &["plan", "commit", "-s", "b", "--body", own]).expect("the opening");
        let agent = partner(&fx);
        let desc = description(&fx.bot, &agent);
        let stray = desc.replacen("feat: a cycle (opening)", "docs: another title", 1);
        jj_ok(&fx.bot, &["describe", "-r", &agent, "-m", &stray]);
        rename(&fx.work, &["feat: newer"]).expect("retitled");
        for (repo, rev) in [(&fx.work, "@-"), (&fx.bot, agent.as_str())] {
            assert_eq!(title_of(repo, rev), "feat: newer (opening)");
            assert!(description(repo, rev).contains(own), "the body is kept");
        }

        let covers = format!(
            "{}\nochid: zzzzzzzzzzzz",
            description(&fx.bot, &agent).trim_end()
        );
        jj_ok(&fx.bot, &["describe", "-r", &agent, "-m", &covers]);
        rename(&fx.work, &["feat: newest"]).expect("retitled");
        assert_eq!(title_of(&fx.work, "@-"), "feat: newest (opening)");
        assert_eq!(title_of(&fx.bot, &agent), "feat: newer (opening)", "kept");
    }

    /// `-s w` writes the work repo alone and `-s a` the agent repo
    /// alone, in either order, and `-s b` under the same title writes
    /// the side that is behind. `-s a` is refused when the partner
    /// carries the title, and with `--rename-bookmark`.
    #[test]
    fn retitle_takes_a_side() {
        let fx = planned("cycle-retitle-side");
        commit(&fx.work, &[]).expect("the opening");
        let agent = partner(&fx);
        let titles = || (title_of(&fx.work, "@-"), title_of(&fx.bot, &agent));
        let pair = |w: &str, a: &str| (w.to_string(), a.to_string());

        rename(&fx.work, &["feat: second", "-s", "w"]).expect("the work side");
        assert_eq!(
            titles(),
            pair("feat: second (opening)", "feat: a cycle (opening)")
        );
        rename(&fx.work, &["feat: second", "-s", "a"]).expect("the agent side");
        assert_eq!(
            titles(),
            pair("feat: second (opening)", "feat: second (opening)")
        );
        assert_eq!(
            untrailered(&description(&fx.work, "@-")),
            untrailered(&description(&fx.bot, &agent)),
        );
        let err = rename(&fx.work, &["feat: second", "-s", "a"]).unwrap_err();
        assert!(err.contains("-s a") && err.contains("already"), "{err}");

        // The agent side first: the record and the work opening are kept.
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        rename(&fx.work, &["feat: third", "-s", "a"]).expect("the agent side first");
        assert_eq!(
            titles(),
            pair("feat: second (opening)", "feat: third (opening)")
        );
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            todo,
            "-s a writes no file"
        );
        rename(&fx.work, &["feat: third", "-s", "w"]).expect("then the work side");
        assert_eq!(
            titles(),
            pair("feat: third (opening)", "feat: third (opening)")
        );

        // One side written by accident is put right by -s b.
        rename(&fx.work, &["feat: fourth", "-s", "w"]).expect("the work side");
        rename(&fx.work, &["feat: fourth", "-s", "b"]).expect("both");
        assert_eq!(
            titles(),
            pair("feat: fourth (opening)", "feat: fourth (opening)")
        );
        run(&fx.work, &["ladder"]).expect("the ladder fits");

        let err = rename(&fx.work, &["feat: fifth", "-s", "a", "--rename-bookmark"]).unwrap_err();
        assert!(err.contains("-s a") && err.contains("bookmark"), "{err}");
    }

    /// `rung describe` of the cycle rewrites the record and its references, and
    /// retitles the bookends' headings, so the cycle closes and lands
    /// under the new title. It renames the bookmark when asked. What
    /// would be ambiguous or unchanged is refused, writing nothing.
    #[test]
    fn retitle_renames_the_cycle_and_its_references() {
        let fx = laddered("cycle-retitle");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace(
                "Its intent.",
                "Its intent, for **feat: a cycle**, [here](TODO.md#feat-a-cycle).",
            ),
        )
        .expect("write");
        let before = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        for (title, says) in [
            ("feat: a cycle", "titled 'feat: a cycle' already"),
            ("feat: one rung", "whose anchor is the new title's"),
        ] {
            let err = rename(&fx.work, &[title]).unwrap_err();
            assert!(err.contains(says), "{title}: {err}");
        }
        rename(&fx.work, &["feat: renamed", "--dry-run"]).expect("a dry run");
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            before,
            "nothing written"
        );

        rename(&fx.work, &["feat: renamed", "--rename-bookmark"]).expect("retitled");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(todo.contains("### feat: renamed\n"), "{todo}");
        assert!(
            todo.contains("Its intent, for **feat: renamed**, [here](TODO.md#feat-renamed)."),
            "{todo}"
        );
        assert!(todo.contains("##### feat: renamed (opening)\n"), "{todo}");
        let bookmarks = jj_ok(&fx.work, &["bookmark", "list"]);
        assert!(
            bookmarks.contains("feat-renamed") && !bookmarks.contains("feat-a-cycle:"),
            "{bookmarks}"
        );
        run(&fx.work, &["close", "--linear"]).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: renamed (closing)");
        run(&fx.work, &["land", "main"]).expect("landed");
    }

    /// A cycle retitled after `plan start` and before `plan commit`, so
    /// unopened, is retitled whole with no flag: the record, both bookend
    /// headings, the ladder, and the bookmark, the old title's slug, all
    /// follow, and the opening is then made under the new title. A
    /// bookmark named otherwise is kept, the headings following still.
    #[test]
    fn an_unopened_cycles_retitle_takes_its_bookends() {
        let fx = planned("cycle-retitle-unopened");
        rename(&fx.work, &["feat: renamed"]).expect("retitled");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(
            todo.contains("### feat: renamed\n")
                && todo.contains("##### feat: renamed (opening)\n")
                && todo.contains("##### feat: renamed (closing)\n")
                && !todo.contains("feat: a cycle"),
            "{todo}"
        );
        let bookmarks = jj_ok(&fx.work, &["bookmark", "list"]);
        assert!(
            bookmarks.contains("feat-renamed") && !bookmarks.contains("feat-a-cycle"),
            "{bookmarks}"
        );
        run(&fx.work, &["ladder"]).expect("the ladder fits");
        commit(&fx.work, &[]).expect("the opening");
        assert_eq!(above_main(&fx.work), ["feat: renamed (opening)"]);
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-renamed feat-renamed.opening"
        );

        let named = Fixture::new("cycle-retitle-named");
        write_record(&named);
        run(
            &named.work,
            &[
                "plan",
                "start",
                "--title",
                "feat: a cycle",
                "--bookmark",
                "topic",
            ],
        )
        .expect("opened on its own bookmark");
        rename(&named.work, &["feat: renamed", "--bookmark", "topic"])
            .expect("retitled, its bookmark named as every stage names it");
        let todo = fs::read_to_string(named.work.join("TODO.md")).unwrap();
        assert!(todo.contains("##### feat: renamed (opening)\n"), "{todo}");
        let bookmarks = jj_ok(&named.work, &["bookmark", "list"]);
        assert!(
            bookmarks.contains("topic") && !bookmarks.contains("feat-renamed"),
            "a bookmark not the title's slug is kept: {bookmarks}"
        );
    }

    /// `rung describe` of the cycle re-describes the pushed opening to the new title,
    /// its trailers kept, and retitles the bookends' headings, so the
    /// cycle closes under the new title. The draft push is then a forced
    /// one, and the bookmark, no title's slug now, is found above the
    /// opening.
    #[test]
    fn retitle_re_describes_the_bookends() {
        let fx = planned("cycle-retitle-force");
        commit(&fx.work, &["--push"]).expect("the opening, pushed");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        let trailers = |rev: &str| -> Vec<String> {
            description(&fx.work, rev)
                .lines()
                .filter(|l| l.starts_with("ochid:") || l.starts_with("orepo:"))
                .map(String::from)
                .collect()
        };
        let before = trailers("@--");
        assert!(!before.is_empty(), "the opening is stamped");
        let pushed = cid(&fx.work, "feat-a-cycle@origin");

        // Published by another bookmark on origin: refused, nothing changed.
        jj_ok(&fx.work, &["bookmark", "create", "other", "-r", "@--"]);
        jj_ok(&fx.work, &["bookmark", "track", "other@origin"]);
        jj_ok(&fx.work, &["git", "push", "-b", "other"]);
        jj_ok(&fx.work, &["bookmark", "delete", "other"]);
        let todo_before = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let err = rename(&fx.work, &["feat: renamed"]).unwrap_err();
        assert!(
            err.contains("published")
                && err.contains("a later rung can say")
                && !err.contains("cycle close"),
            "{err}"
        );
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            todo_before
        );
        assert_eq!(title_of(&fx.work, "@--"), "feat: a cycle (opening)");
        jj_ok(&fx.work, &["git", "push", "--deleted"]);

        rename(&fx.work, &["feat: renamed"]).expect("retitled");
        assert_eq!(
            above_main(&fx.work),
            ["feat: renamed (opening)", "feat: one rung"],
            "the opening re-described, the rung rebased onto it"
        );
        let desc = description(&fx.work, "@--");
        assert!(
            desc.contains("Opens the cycle \"feat: renamed\".")
                && desc.contains("### feat: renamed\n"),
            "{desc}"
        );
        assert_eq!(trailers("@--"), before, "the trailers kept");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(
            todo.contains("##### feat: renamed (opening)\n")
                && todo.contains("##### feat: renamed (closing)\n"),
            "{todo}"
        );
        assert_eq!(
            ladder_lines(&fx.work)[0],
            "- 0 (done) [feat: renamed (opening)](TODO.md#feat-renamed-opening)"
        );
        let err = run(&fx.work, &["push", "-s", "b"]).unwrap_err();
        assert!(err.contains("would be forced"), "{err}");
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            pushed,
            "origin kept it"
        );

        run(&fx.work, &["close", "--linear"]).expect("closed, the bookmark found");
        assert_eq!(title_of(&fx.work, "@-"), "feat: renamed (closing)");
    }

    /// A cycle whose bookmark is named at `plan start`, no title's slug,
    /// finds it above its opening with no flag once the opening is made.
    #[test]
    fn a_named_bookmark_is_found_above_the_opening() {
        let fx = Fixture::new("cycle-bookmark-named");
        write_record(&fx);
        run(
            &fx.work,
            &[
                "plan",
                "start",
                "--title",
                "feat: a cycle",
                "--bookmark",
                "topic",
            ],
        )
        .expect("opened");
        commit(&fx.work, &["--bookmark", "topic"]).expect("the opening");
        run(&fx.work, &["ladder"]).expect("the bookmark is found");
        let ladder = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();
        assert!(
            ladder.contains("- 0 (current) [feat: a cycle (opening)]"),
            "the opening is committed and under review: {ladder}"
        );
    }

    fn cid(repo: &Path, rev: &str) -> String {
        jj_ok(repo, &["log", "-r", rev, "--no-graph", "-T", "commit_id"])
    }

    /// A ladder of one work rung, its two commits made, `@` on its tip.
    fn laddered(tag: &str) -> Fixture {
        let fx = planned(tag);
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        fx
    }

    /// `cycle close --land` lands the closing it makes: the destination is
    /// fast-forwarded to it and the cycle's bookmark deleted, and a dry
    /// run makes neither.
    #[test]
    fn close_and_land_chain() {
        let fx = laddered("cycle-land-chain");
        let main = cid(&fx.work, "main");
        run(
            &fx.work,
            &["close", "--linear", "--land", "main", "--dry-run"],
        )
        .expect("a dry run");
        assert_eq!(cid(&fx.work, "main"), main, "a dry run lands nothing");
        assert_eq!(
            title_of(&fx.work, "@-"),
            "feat: one rung",
            "and closes nothing"
        );

        run(&fx.work, &["close", "--linear", "--land", "main"]).expect("closed and landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle (closing)");
        assert_eq!(cid(&fx.work, "main"), cid(&fx.work, "@-"));
        assert_eq!(
            jj_ok(
                &fx.work,
                &[
                    "log",
                    "-r",
                    "@-",
                    "--no-graph",
                    "-T",
                    "local_bookmarks.map(|b| b.name())"
                ]
            ),
            "main",
            "the cycle's bookmark is deleted"
        );
        assert_ne!(
            cid(&fx.work, "main@origin"),
            cid(&fx.work, "main"),
            "nothing is pushed"
        );
    }

    /// A single-step cycle closes and lands in one invocation, and
    /// `--push` publishes the destination.
    #[test]
    fn a_single_step_cycle_closes_lands_and_publishes() {
        let fx = Fixture::new("cycle-land-single");
        write_record(&fx);
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        fs::write(fx.work.join("work.txt"), "the work\n").expect("write");
        run(
            &fx.work,
            &[
                "close", "--squash", "--body", "Why.", "--land", "main", "--push",
            ],
        )
        .expect("landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle");
        assert_eq!(
            cid(&fx.work, "main@origin"),
            cid(&fx.work, "main"),
            "published"
        );
        assert_eq!(
            cid(&fx.bot, "main@origin"),
            cid(&fx.bot, "main"),
            "the agent repo too"
        );
    }

    /// Commits of a cycle that match no rung stop neither `rung stop` nor
    /// the `cycle close --squash` that names it.
    #[test]
    fn a_cycle_with_stray_commits_stops_its_rung_and_closes() {
        let fx = planned("cycle-stray");
        run(&fx.work, &["ladder"]).expect("laddered");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the plan committed");
        rung(&fx.work, &["next"]).expect("the work rung started");
        fs::write(fx.work.join("abc.txt"), "abc\n").expect("write");
        for repo in [&fx.work, &fx.bot] {
            crate::test_helpers::jj_ok(repo, &["commit", "-m", "a stray commit"]);
        }
        crate::test_helpers::jj_ok(&fx.work, &["bookmark", "set", "feat-a-cycle", "-r", "@-"]);
        let close = ["close", "--squash", "-s", "b", "--body", "Why."];
        let err = run(&fx.work, &close).unwrap_err();
        assert!(err.contains("`rung stop` leaves it"), "{err}");
        rung(&fx.work, &["stop"]).expect("stopped all the same");
        assert!(
            !ladder_lines(&fx.work)
                .iter()
                .any(|l| l.contains("(current)"))
        );
        run(&fx.work, &close).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle");
        assert_eq!(file_at(&fx.work, "@-", "abc.txt"), "abc");
    }

    /// `cycle land` alone lands a cycle already closed, found by the title
    /// `## Closed` holds, and a cycle in progress is refused.
    #[test]
    fn land_is_of_a_cycle_closed() {
        let fx = laddered("cycle-land-closed");
        let err = run(&fx.work, &["land", "main"]).unwrap_err();
        assert!(
            err.contains("in progress") && err.contains("cycle close"),
            "{err}"
        );
        let err = params(&fx.work, &["land", "main", "--title", "t"]).unwrap_err();
        assert!(err.contains("--merge"), "{err}");
        let err = params(&fx.work, &["land", "main", "-s", "w"]).unwrap_err();
        assert!(err.contains("-s w") && err.contains("-s b"), "{err}");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        let err = run(&fx.work, &["land", "trunk"]).unwrap_err();
        assert!(err.contains("not a local bookmark"), "{err}");
        run(&fx.work, &["land", "main"]).expect("landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle (closing)");
    }

    /// A destination that moved is refused naming the ways on, and
    /// `--merge` joins it by a merge commit, which is what lands.
    #[test]
    fn a_destination_that_moved_is_refused_or_merged() {
        let fx = laddered("cycle-land-moved");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        let closing = cid(&fx.work, "@-");
        // The destination moves on origin, and is synced here.
        jj_ok(&fx.work, &["new", "main", "-m", "feat: someone else's"]);
        fs::write(fx.work.join("other.txt"), "theirs\n").expect("write");
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "main"]);
        let main = cid(&fx.work, "main");
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);

        let err = run(&fx.work, &["land", "main"]).unwrap_err();
        assert!(
            err.contains("moved") && err.contains("--merge") && err.contains("jj rebase"),
            "{err}"
        );
        assert_eq!(cid(&fx.work, "main"), main, "nothing moved");

        run(&fx.work, &["land", "main", "--merge"]).expect("merged and landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle merge");
        assert_eq!(parents(&fx.work, "main"), [main, closing]);
        assert_eq!(file_at(&fx.work, "main", "other.txt"), "theirs");
        assert_eq!(file_at(&fx.work, "main", "work.txt"), "work");
        assert!(
            description(&fx.work, "main").contains("ochid: "),
            "a pair's commit"
        );
    }

    /// A rung is started by `rung next`, its marker the working copy's
    /// alone, left by `rung stop`, and ended by `rung commit`, whose
    /// commit marks it done and none current. A started work rung holds
    /// back the closing, and the closing is `cycle close`'s.
    #[test]
    fn a_rung_is_started_stopped_and_committed() {
        let fx = planned("cycle-rung");
        run(&fx.work, &["ladder"]).expect("laddered");
        let err = rung(&fx.work, &["commit", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("no rung is current") && err.contains("rung next"),
            "{err}"
        );
        let err = rung(&fx.work, &["stop"]).unwrap_err();
        assert!(err.contains("no rung is current"), "{err}");

        let err = rung(&fx.work, &["next"]).unwrap_err();
        assert!(
            err.contains("cycle plan commit"),
            "the opening is the plan's: {err}"
        );
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the plan committed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");
        let committed = file_at(&fx.work, "@-", "zTOC.md");
        assert!(
            committed.contains("- 0 (current) [feat: a cycle (opening)]"),
            "the opening is current while it is reviewed: {committed}"
        );
        let err = run(&fx.work, &["plan", "commit", "-s", "b"]).unwrap_err();
        assert!(err.contains("made already"), "{err}");

        rung(&fx.work, &["next"]).expect("the work rung started");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- 1 (current) [feat: one rung](TODO.md#feat-one-rung)"
        );
        let err = rung(&fx.work, &["next"]).unwrap_err();
        assert!(err.contains("'feat: one rung' is started"), "{err}");
        run(&fx.work, &["ladder"]).expect("laddered again");
        assert!(
            ladder_lines(&fx.work)[1].contains("(current)"),
            "the ladder keeps it"
        );
        rung(&fx.work, &["stop"]).expect("stopped");
        assert!(
            !ladder_lines(&fx.work)
                .iter()
                .any(|l| l.contains("(current)"))
        );
        rung(&fx.work, &["next"]).expect("the work rung started again");
        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(err.contains("'feat: one rung' is started"), "{err}");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let err = rung(&fx.work, &["commit", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("no terminal") && err.contains("a work rung gives --body"),
            "{err}"
        );
        rung(&fx.work, &["commit", "-s", "b", "--body", "Why.\n\nHow."]).expect("the rung");
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung");

        rung(&fx.work, &["next"]).expect("the closing started");
        let err = rung(&fx.work, &["commit", "-s", "b"]).unwrap_err();
        assert!(err.contains("cycle close"), "{err}");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        let closed = file_at(&fx.work, "@-", "zTOC.md");
        assert!(!closed.contains("(current)"), "{closed}");
    }

    /// A current rung's heading retitled keeps its `(current)` marker,
    /// carried to the new heading, so `rung commit` commits it under the
    /// new title. A committed rung retitled is refused, naming the
    /// re-describe, and done once its commit carries the new heading.
    #[test]
    fn a_retitled_rung_keeps_its_marker() {
        let fx = planned("cycle-rung-retitled");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the plan committed");
        rung(&fx.work, &["next"]).expect("the work rung started");
        let retitle = |from: &str, to: &str| {
            let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
            fs::write(
                fx.work.join("TODO.md"),
                todo.replace(&format!("##### {from}\n"), &format!("##### {to}\n")),
            )
            .expect("write");
        };
        retitle("feat: one rung", "feat: a rung renamed");
        run(&fx.work, &["ladder"]).expect("laddered");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- 1 (current) [feat: a rung renamed](TODO.md#feat-a-rung-renamed)"
        );
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let given = ["commit", "-s", "b", "--body", "Why.\n\nHow."];
        let err = rung(&fx.work, &given).unwrap_err();
        assert!(err.contains("two titles"), "{err}");
        rung(&fx.work, &["describe", "--title", "feat: a rung renamed"]).expect("on @ too");
        rung(&fx.work, &given).expect("the rung");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a rung renamed");

        retitle("feat: a rung renamed", "feat: a rung renamed again");
        let err = run(&fx.work, &["ladder"]).unwrap_err();
        assert!(
            err.contains("'feat: a rung renamed'") && err.contains("--title --body"),
            "{err}"
        );
        jj_ok(
            &fx.work,
            &["describe", "-r", "@-", "-m", "feat: a rung renamed again"],
        );
        run(&fx.work, &["ladder"]).expect("laddered");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- 1 (current) [feat: a rung renamed again](TODO.md#feat-a-rung-renamed-again)",
            "committed and under review"
        );
    }

    /// A ladder whose first rung's title is a piece of its second's, the
    /// opening and both rungs committed and pushed, the record naming the
    /// first rung in three places.
    fn two_rungs(tag: &str) -> Fixture {
        let fx = planned(tag);
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).expect("read").replace(
            "##### feat: a cycle (closing)",
            "##### feat: one rung more\n\nAfter **feat: one\nrung**, [it](#feat-one-rung), not \
             **feat: one rung more**.\n\n##### feat: a cycle (closing)",
        );
        fs::write(&path, todo).expect("write");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        for (file, body) in [("1.txt", "First."), ("2.txt", "As feat: one rung did.")] {
            rung(&fx.work, &["next"]).expect("started");
            fs::write(fx.work.join(file), "x\n").expect("write");
            rung(&fx.work, &["commit", "-s", "b", "--body", body]).expect("committed");
        }
        run(&fx.work, &["push", "-s", "b"]).expect("pushed");
        fx
    }

    /// The agent partner of the work commit `rev`.
    fn partner_at(fx: &Fixture, rev: &str) -> String {
        crate::desc_helpers::extract_ochids(&description(&fx.work, rev)).remove(0)
    }

    /// `rung describe --title` renames a committed rung below the tip:
    /// the heading, its references, its ladder line, and both commits of
    /// its pair. A rung whose title has the old one in it is as it was.
    /// The next draft push is refused as a forced one.
    #[test]
    fn describe_renames_a_committed_rung() {
        let fx = two_rungs("rung-describe-title");
        let (first, second) = (partner_at(&fx, "@--"), partner_at(&fx, "@-"));
        let kept = (description(&fx.work, "@-"), description(&fx.bot, &second));
        rung(
            &fx.work,
            &["describe", "feat: one rung", "--title", "feat: first"],
        )
        .expect("renamed");
        for (repo, rev) in [(&fx.work, "@--"), (&fx.bot, first.as_str())] {
            let desc = description(repo, rev);
            assert!(
                desc.starts_with("feat: first\n\nFirst.\n")
                    && desc.contains("TODO.md:\n##### feat: first\n")
                    && desc.contains("\nochid: "),
                "{desc}"
            );
        }
        assert_eq!(
            kept,
            (description(&fx.work, "@-"), description(&fx.bot, &second)),
            "the longer title's pair is kept, body and all"
        );
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(
            todo.contains("##### feat: first\n")
                && todo.contains("After\n**feat: first**, [it](#feat-first), not")
                && todo.contains("##### feat: one rung more\n")
                && todo.contains("**feat: one rung more**"),
            "{todo}"
        );
        assert_eq!(
            ladder_lines(&fx.work)[1..3],
            [
                "- 1 (done) [feat: first](TODO.md#feat-first)",
                "- 2 (current) [feat: one rung more](TODO.md#feat-one-rung-more)"
            ]
        );
        let err = run(&fx.work, &["push", "-s", "b"]).unwrap_err();
        assert!(err.contains("would be forced"), "{err}");
        run(&fx.work, &["close", "main"]).expect("the cycle still closes");
        run(&fx.work, &["land", "main"]).expect("and lands");
    }

    /// `rung describe --body` replaces the body of a commit below the tip
    /// and of its agent partner, the title, the pointer, and the trailers
    /// kept, and with `--title` changes both at once. It is refused where
    /// there is no commit.
    #[test]
    fn describe_changes_a_body() {
        let fx = two_rungs("rung-describe-body");
        let agent = partner_at(&fx, "@--");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let trailers = |repo: &Path, rev: &str| -> Vec<String> {
            let desc = description(repo, rev);
            desc.lines()
                .filter(|l| l.starts_with("ochid:") || l.starts_with("orepo:"))
                .map(String::from)
                .collect()
        };
        let before = (trailers(&fx.work, "@--"), trailers(&fx.bot, &agent));
        let d = |args: &[&str]| rung(&fx.work, args);
        d(&[
            "describe", "-r", "@--", "--body", "New why.", "--body", "New how.",
        ])
        .expect("bodied");
        for (repo, rev) in [(&fx.work, "@--"), (&fx.bot, agent.as_str())] {
            assert_eq!(
                untrailered(&description(repo, rev)).trim_end(),
                "feat: one rung\n\nNew why.\n\nNew how.\n\nSee details in TODO.md:\n##### feat: \
                 one rung"
            );
        }
        assert_eq!(
            before,
            (trailers(&fx.work, "@--"), trailers(&fx.bot, &agent))
        );
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            todo,
            "the record is kept"
        );
        assert!(description(&fx.work, "@-").contains("As feat: one rung did."));

        d(&["describe", "-r", "@--", "--body", "Agent.", "-s", "a"]).expect("one side");
        assert!(description(&fx.work, "@--").contains("New why."));
        d(&[
            "describe",
            "feat: one rung",
            "--body",
            "Both.",
            "--title",
            "feat: t",
        ])
        .expect("both");
        for (repo, rev) in [(&fx.work, "@--"), (&fx.bot, agent.as_str())] {
            let desc = description(repo, rev);
            assert!(
                desc.starts_with("feat: t\n\nBoth.\n\nSee details in TODO.md:\n##### feat: t\n"),
                "{desc}"
            );
        }

        for (args, says) in [
            (&["(closing)", "--body", "b"][..], "is not started"),
            (
                &["feat: a cycle", "--body", "b"][..],
                "the cycle's own title",
            ),
            (&["feat: t", "--body", " "][..], "body is blank"),
            (&["feat: t", "--title", " "][..], "not blank"),
        ] {
            let mut all = vec!["describe"];
            all.extend_from_slice(args);
            let err = d(&all).unwrap_err();
            assert!(err.contains(says), "{args:?}: {err}");
        }
        d(&["describe", "(opening)", "--body", "The plan."]).expect("the opening");
        assert!(
            description(&fx.work, "@---")
                .contains("(opening)\n\nThe plan.\n\nSee details in TODO.md:\n### feat: a cycle\n")
        );
        run(&fx.work, &["ladder"]).expect("the ladder fits");
    }

    /// With neither `--title` nor `--body` the editor opens on both, less
    /// the pointer and the trailers, and what is saved goes to the pair.
    /// Text left as it was, or emptied, changes nothing, and refused text
    /// is kept in its file.
    #[test]
    fn describe_opens_an_editor() {
        let fx = two_rungs("rung-describe-editor");
        let agent = partner_at(&fx, "@--");
        let seen = fx.work.join("../seen.txt");
        let edit = |heading: &str, script: &str| {
            let script = format!("cp \"$1\" '{}'; {script}", seen.display());
            rung::edit_with(&fx.work, heading, &["sh", "-c", &script, "sh"])
        };
        let before = description(&fx.work, "@--");
        edit("feat: one rung", "true").expect("unchanged");
        let shown = fs::read_to_string(&seen).expect("what the editor saw");
        assert!(
            shown.starts_with("feat: one rung\n\nFirst.\n\nJJ: ")
                && !shown.contains("ochid:")
                && !shown.contains("#####"),
            "{shown}"
        );
        edit("feat: one rung", ": >\"$1\"").expect("emptied");
        assert_eq!(description(&fx.work, "@--"), before);

        edit(
            "feat: one rung",
            "printf 'feat: t\\n\\nNew.\\n\\nJJ: no\\n' >\"$1\"",
        )
        .expect("edited");
        for (repo, rev) in [(&fx.work, "@--"), (&fx.bot, agent.as_str())] {
            let desc = description(repo, rev);
            assert!(
                desc.starts_with("feat: t\n\nNew.\n\nSee details in TODO.md:\n##### feat: t\n")
                    && desc.contains("\nochid: "),
                "{desc}"
            );
        }

        let err = edit("feat: t", "printf 'feat: t\\n' >\"$1\"").unwrap_err();
        assert!(err.contains("body is blank"), "{err}");
        let kept = err.rsplit(' ').next().expect("a path");
        assert_eq!(fs::read_to_string(kept).expect("kept"), "feat: t\n");
        fs::remove_file(kept).expect("delete");
        for (heading, why) in [
            ("feat: a cycle", "no commit has it"),
            ("(closing)", "not started"),
        ] {
            edit(heading, "true").expect("unchanged");
            let shown = fs::read_to_string(&seen).expect("what the editor saw");
            assert!(
                shown.contains("a title alone") && shown.contains(why),
                "{shown}"
            );
            assert!(!shown.contains("the rest is the body"), "{shown}");
        }
        // A body written there is refused, and no option is named that
        // the user did not type.
        let err = edit("feat: a cycle", "printf 'feat: a cycle\\n\\nB.\\n' >\"$1\"").unwrap_err();
        assert!(
            err.contains("no commit has it") && !err.contains("--body"),
            "{err}"
        );
        fs::remove_file(err.rsplit(' ').next().expect("a path")).expect("delete");
        edit("(closing)", "sed -i 's/^feat: a cycle/docs: the/' \"$1\"").expect("still the work @");
        run(&fx.work, &["ladder"]).expect("the ladder fits");
        assert!(ladder_lines(&fx.work)[3].contains("[docs: the (closing)]"));
    }

    /// `cycle plan start` describes the work `@` at once, with the
    /// opening's title and the default body. It is the work `@` still, so
    /// nothing counts it and no push sends it, and the plan's commit has
    /// the description it always had.
    #[test]
    fn plan_start_describes_the_work() {
        let fx = Fixture::new("cycle-described");
        let start = ["plan", "start", "--title", "feat: a cycle"];
        let mut dry = start.to_vec();
        dry.push("--dry-run");
        run(&fx.work, &dry).expect("a dry run");
        assert_eq!(
            description(&fx.work, "@"),
            "",
            "a dry run describes nothing"
        );
        run(&fx.work, &start).expect("started");
        let text = "feat: a cycle (opening)\n\nOpens the cycle \"feat: a cycle\".";
        assert_eq!(description(&fx.work, "@").trim_end(), text);
        assert!(branch_titles(&fx.work, "feat-a-cycle").unwrap().is_empty());
        let status = status(&Running {
            work: fx.work.clone(),
            bookmark: None,
            dry_run: false,
        })
        .expect("status")
        .join("\n");
        assert!(
            status.contains("commits: 0 on the branch, 0 not pushed"),
            "{status}"
        );

        let err = run(&fx.work, &["push", "-s", "b"]).unwrap_err();
        assert!(err.contains("is the work @"), "{err}");
        let opts = crate::push::PushOpts {
            cmd: "push",
            forced: crate::common::ForcedPush::Refuse,
            asked: false,
            dry_run: false,
            suggest_forced_push: None,
        };
        let send = crate::push::Send::new(&fx.work, "feat-a-cycle");
        let err = crate::push::check_bookmarks(&test_ctx(), &[send], opts)
            .unwrap_err()
            .to_string();
        assert!(err.contains("is the work @"), "`push` too: {err}");

        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("committed");
        assert_eq!(
            untrailered(&description(&fx.work, "@-")).trim_end(),
            format!("{text}\n\nSee details in TODO.md:\n### feat: a cycle")
        );
        assert_eq!(description(&fx.work, "@"), "", "the next @ has none");
        run(&fx.work, &["push", "-s", "b"]).expect("and is pushed");
    }

    /// The body given to `plan start`, or edited by `rung describe` with
    /// no heading given, is the opening's, and `plan commit --body` wins
    /// over it. A text already on `@` is kept as the body.
    #[test]
    fn the_openings_body_waits_on_the_work() {
        let opening = |fx: &Fixture| untrailered(&description(&fx.work, "@-"));
        let start = ["plan", "start", "--title", "feat: a cycle"];
        let with = |more: &[&'static str]| [&start[..], more].concat();

        let fx = Fixture::new("cycle-described-body");
        run(&fx.work, &with(&["--body", "Why.", "--body", "How."])).expect("started");
        assert_eq!(
            description(&fx.work, "@").trim_end(),
            "feat: a cycle (opening)\n\nWhy.\n\nHow."
        );
        rung(&fx.work, &["describe", "--body", "Better."]).expect("the opening is meant");
        rung(&fx.work, &["describe", "-r", "@", "--body", "Best."]).expect("and by -r");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("committed");
        assert_eq!(
            opening(&fx).trim_end(),
            "feat: a cycle (opening)\n\nBest.\n\nSee details in TODO.md:\n### feat: a cycle"
        );

        let fx = Fixture::new("cycle-described-wins");
        run(&fx.work, &with(&["--body", "Why."])).expect("started");
        run(&fx.work, &["plan", "commit", "-s", "b", "--body", "Given."]).expect("committed");
        assert!(opening(&fx).contains("\n\nGiven."), "{}", opening(&fx));

        let fx = Fixture::new("cycle-described-kept");
        jj_ok(&fx.work, &["describe", "-m", "wip\n\nMy notes."]);
        run(&fx.work, &start).expect("started");
        assert_eq!(
            description(&fx.work, "@").trim_end(),
            "feat: a cycle (opening)\n\nMy notes."
        );

        for args in [
            &["plan", "start", "--bookmark", "b", "--body", "x"][..],
            &with(&["--no-record", "--body", "x"])[..],
            &["plan", "start", "feat: a cycle"][..],
        ] {
            assert!(params(&fx.work, args).is_err(), "{args:?}");
        }
    }

    /// A cycle renamed before its commit takes the work `@` with it, the
    /// default body too. A heading edited by hand is refused until the
    /// two titles are one.
    #[test]
    fn a_plan_renamed_is_described_anew() {
        let fx = planned("cycle-described-renamed");
        rename(&fx.work, &["feat: b"]).expect("renamed");
        assert_eq!(
            description(&fx.work, "@").trim_end(),
            "feat: b (opening)\n\nOpens the cycle \"feat: b\"."
        );
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).unwrap();
        fs::write(&path, todo.replace("feat: b", "feat: c")).expect("edited by hand");
        let commit = ["plan", "commit", "-s", "b", "--bookmark", "feat-b"];
        let err = run(&fx.work, &commit).unwrap_err();
        for part in [
            "feat: b (opening)",
            "feat: c (opening)",
            "rung describe --title",
        ] {
            assert!(err.contains(part), "{part}: {err}");
        }
        let fix = [
            "describe",
            "--bookmark",
            "feat-b",
            "--title",
            "feat: c (opening)",
        ];
        rung(&fx.work, &fix).expect("the heading's title is right");
        assert_eq!(description(&fx.bot, "@"), description(&fx.work, "@"));
        run(&fx.work, &commit).expect("committed");
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with("feat: c (opening)\n\nOpens the cycle \"feat: c\".")
                && !desc.contains("feat: b"),
            "{desc}"
        );
    }

    /// `rung next` titles the work `@`, `rung describe` gives it a body,
    /// and `rung commit` needs no `--body` then. `rung stop` takes the
    /// title off, and keeps a body, which no other rung is started on.
    #[test]
    fn a_rungs_body_waits_on_the_work() {
        let fx = planned("rung-described");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        let at = || description(&fx.work, "@").trim_end().to_string();
        let d = |args: &[&str]| rung(&fx.work, args);
        d(&["next"]).expect("started");
        assert_eq!(at(), "feat: one rung");
        let err = d(&["commit", "-s", "b"]).unwrap_err();
        assert!(err.contains("rung describe"), "{err}");
        d(&["stop"]).expect("stopped");
        assert_eq!(at(), "", "a title alone goes");

        d(&["next"]).expect("started");
        d(&["describe", "--title", "feat: first", "--body", "Why."]).expect("both");
        assert_eq!(at(), "feat: first\n\nWhy.");
        d(&["stop"]).expect("stopped");
        assert_eq!(at(), "feat: first\n\nWhy.", "the body is kept");
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).unwrap();
        fs::write(
            &path,
            todo.replace(
                "##### feat: first\n",
                "##### fix: before\n\nX.\n\n##### feat: first\n",
            ),
        )
        .expect("inserted");
        let err = d(&["next"]).unwrap_err();
        assert!(err.contains("described 'feat: first'"), "{err}");
        assert!(
            !ladder_lines(&fx.work)
                .iter()
                .any(|l| l.contains("(current) [fix"))
        );
        fs::write(&path, &todo).expect("taken out");
        d(&["next"]).expect("its own rung");
        assert_eq!(at(), "feat: first\n\nWhy.");

        fs::write(fx.work.join("1.txt"), "1\n").expect("write");
        d(&["commit", "-s", "b"]).expect("with the body on @");
        for (repo, rev) in [
            (&fx.work, "@-".to_string()),
            (&fx.bot, partner_at(&fx, "@-")),
        ] {
            assert_eq!(
                untrailered(&description(repo, &rev)).trim_end(),
                "feat: first\n\nWhy.\n\nSee details in TODO.md:\n##### feat: first"
            );
        }

        d(&["next"]).expect("the closing");
        d(&["describe", "--body", "All done."]).expect("its body");
        run(&fx.work, &["close", "main"]).expect("closed");
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with(
                "feat: a cycle (closing)\n\nAll done.\n\nSee details in TODO.md:\n### "
            ),
            "{desc}"
        );
    }

    /// A body on `@` written for another rung is not used, and is named.
    #[test]
    fn a_body_for_another_rung_is_refused() {
        let fx = planned("rung-described-other");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        fs::write(fx.work.join("1.txt"), "1\n").expect("write");
        jj_ok(&fx.work, &["describe", "-m", "feat: other\n\nIts body."]);
        let err = rung(&fx.work, &["commit", "-s", "b"]).unwrap_err();
        assert!(err.contains("on the work @:  feat: other"), "{err}");
        assert!(description(&fx.work, "@").contains("Its body."));
        let given = ["commit", "-s", "b", "--body", "Given."];
        rung(&fx.work, &given).expect_err("a body settles no title");
        rung(&fx.work, &["describe", "--title", "feat: one rung"]).expect("settled");
        rung(&fx.work, &given).expect("--body wins over the body on @");
        assert!(description(&fx.work, "@-").contains("Given."));
    }

    /// The agent `@` has a copy of the work `@`'s description, made by
    /// each command that writes it, and none with `-s w`. No commit reads
    /// the copy.
    #[test]
    fn the_agent_working_copy_is_described_alike() {
        let fx = Fixture::new("cycle-copied");
        let both = |text: &str| {
            for repo in [&fx.work, &fx.bot] {
                assert_eq!(
                    description(repo, "@").trim_end(),
                    text,
                    "{}",
                    repo.display()
                );
            }
        };
        let start = [
            "plan",
            "start",
            "--title",
            "feat: a cycle",
            "--body",
            "Why.",
        ];
        run(&fx.work, &[&start[..], &["--dry-run"]].concat()).expect("a dry run");
        both("");
        run(&fx.work, &start).expect("started");
        both("feat: a cycle (opening)\n\nWhy.");
        rung(&fx.work, &["describe", "--body", "Better."]).expect("both sides");
        both("feat: a cycle (opening)\n\nBetter.");
        rung(&fx.work, &["describe", "-s", "a", "--body", "Old."]).expect("the copy alone");
        assert!(description(&fx.bot, "@").contains("Old."));
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).unwrap();
        let closing = "##### feat: a cycle (closing)";
        let rungs = format!("##### feat: one rung\n\nIts intent.\n\n{closing}");
        fs::write(&path, todo.replace(closing, &rungs)).expect("write");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("committed");
        for (repo, rev) in [
            (&fx.work, "@-".to_string()),
            (&fx.bot, partner_at(&fx, "@-")),
        ] {
            let desc = description(repo, &rev);
            assert!(desc.contains("Better.") && !desc.contains("Old."), "{desc}");
        }
        both("");

        rung(&fx.work, &["next"]).expect("started");
        both("feat: one rung");
        rung(&fx.work, &["stop"]).expect("stopped");
        both("");
        rung(&fx.work, &["next", "-s", "w"]).expect("the work side alone");
        assert_eq!(description(&fx.work, "@").trim_end(), "feat: one rung");
        assert_eq!(description(&fx.bot, "@"), "");
        rung(&fx.work, &["describe", "--title", "feat: first"]).expect("both again");
        both("feat: first");

        fs::write(fx.work.join("1.txt"), "1\n").expect("write");
        rung(&fx.work, &["commit", "-s", "w", "--body", "b"]).expect("the work half");
        assert_eq!(description(&fx.bot, "@").trim_end(), "feat: first", "kept");
        rung(&fx.work, &["next"]).expect("the closing");
        both("feat: a cycle (closing)");
    }

    /// A description the agent `@` has of its own is never replaced, and
    /// `plan start -s w` leaves the agent `@` alone.
    #[test]
    fn the_agents_own_description_is_kept() {
        let fx = Fixture::new("cycle-copied-own");
        jj_ok(&fx.bot, &["describe", "-m", "my own words"]);
        let own = || assert_eq!(description(&fx.bot, "@").trim_end(), "my own words");
        run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).expect("started");
        own();
        rung(&fx.work, &["describe", "--body", "Why."]).expect("the work side");
        own();
        let err = rung(&fx.work, &["describe", "-s", "a", "--body", "x"]).unwrap_err();
        assert!(err.contains("keeps the description it has"), "{err}");

        let fx = Fixture::new("cycle-copied-work");
        let start = ["plan", "start", "--title", "feat: a cycle"];
        run(&fx.work, &[&start[..], &["-s", "w"]].concat()).expect("started");
        assert_eq!(description(&fx.bot, "@"), "");
        for bad in [&["-s", "a"][..], &["-s", "p"], &["--no-record", "-s", "b"]] {
            assert!(
                params(&fx.work, &[&start[..], bad].concat()).is_err(),
                "{bad:?}"
            );
        }
    }

    /// `jj edit` of the opening makes it the work `@` again. In a dual
    /// workspace its pair is made, so each command refuses and names `jj
    /// new`, which puts all as it was. No second agent commit is made.
    #[test]
    fn an_opening_edited_again_is_refused_as_paired() {
        let fx = planned("cycle-edit-opening");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        let state = || (cid(&fx.work, "feat-a-cycle"), cid(&fx.bot, "main"));
        let before = state();
        jj_ok(&fx.work, &["edit", "@-"]);
        for args in [
            &["plan", "commit", "-s", "b"][..],
            &["close", "--squash", "--body", "b"],
            &["push", "-s", "b"],
        ] {
            let err = run(&fx.work, args).unwrap_err();
            assert!(
                err.contains("partner already") && err.contains("jj new"),
                "{args:?}: {err}"
            );
        }
        for args in [&["next"][..], &["describe", "--body", "b"]] {
            let err = rung(&fx.work, args).unwrap_err();
            assert!(err.contains("partner already"), "{args:?}: {err}");
        }
        assert_eq!(before, state(), "nothing is changed");
        jj_ok(&fx.work, &["new"]);
        rung(&fx.work, &["next"]).expect("the next rung starts");
    }

    /// In a plain repo there is no partner to make twice, so an opening
    /// edited again is committed again as the one change it is.
    #[test]
    fn a_plain_opening_edited_again_is_the_same_change() {
        let por = crate::test_helpers::FixturePor::new("cycle-edit-opening-por");
        fs::write(por.work.join("TODO.md"), TODO).expect("write");
        fs::write(por.work.join("zTOC.md"), ZTOC).expect("write");
        run(&por.work, &["plan", "start", "--title", "feat: a cycle"]).expect("opened");
        rung(&por.work, &["describe", "--body", "Why."]).expect("on @");
        run(&por.work, &["plan", "commit", "-s", "p"]).expect("the opening");
        let chid = crate::test_helpers::chid(&por.work, "@-");
        let desc = description(&por.work, "@-");
        jj_ok(&por.work, &["edit", "@-"]);
        run(&por.work, &["plan", "commit", "-s", "p"]).expect("and again");
        assert_eq!(chid, crate::test_helpers::chid(&por.work, "@-"));
        assert_eq!(
            desc,
            description(&por.work, "@-"),
            "one pointer, the body kept"
        );
        assert_eq!(bookmarks_at(&por.work), "", "both are below @");
        assert_eq!(branch_titles(&por.work, "feat-a-cycle").unwrap().len(), 1);
    }

    /// A one-off's one commit takes the body the user wrote on `@`, under
    /// the cycle's own title, and the default body is refused.
    #[test]
    fn a_one_off_uses_the_body_on_the_work() {
        let fx = planned("one-off-described");
        fs::write(fx.work.join("1.txt"), "1\n").expect("write");
        let err = run(&fx.work, &["close", "--squash"]).unwrap_err();
        assert!(err.contains("gives --body"), "{err}");
        rung(&fx.work, &["describe", "--body", "Why and how."]).expect("described");
        run(&fx.work, &["close", "--squash"]).expect("closed");
        assert_eq!(
            untrailered(&description(&fx.work, "@-")).trim_end(),
            "feat: a cycle\n\nWhy and how.\n\nSee details in TODO.md:\n### feat: a cycle"
        );
    }

    /// `plan start` with no title, `script` a shell command that edits the
    /// text, `$1` its file.
    fn plan_ask(repo: &Path, script: &str) -> Result<(), String> {
        let CycleParams::Ask(a) = params(repo, &["plan", "start"])? else {
            panic!("expected Ask");
        };
        let editor = crate::editor::Editor::from_words(&["sh", "-c", script, "sh"]).unwrap();
        ask::ask_in(&mut test_ctx(), &a, &editor).map_err(|e| e.to_string())
    }

    /// The editor offers the first Todo's title and the default body. A
    /// text saved as it is starts that cycle, and its entry moves.
    #[test]
    fn plan_start_asks_in_the_editor() {
        let fx = Fixture::new("cycle-ask");
        write_record(&fx);
        let first = record::first_todo(TODO).expect("an entry");
        let copy = fx.base.join("offered");
        plan_ask(
            &fx.work,
            &format!("cp \"$1\" '{}'; : > \"$1\"", copy.display()),
        )
        .expect("emptied");
        let offered = fs::read_to_string(&copy).unwrap();
        assert!(
            offered.starts_with(&format!("{first}\n\nOpens the cycle \"{first}\".\n\nJJ: ")),
            "{offered}"
        );
        assert_eq!(bookmarks_at(&fx.work), "", "an empty text starts nothing");
        assert_eq!(description(&fx.work, "@"), "");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);

        plan_ask(&fx.work, "true").expect("saved as it is");
        for repo in [&fx.work, &fx.bot] {
            assert_eq!(
                description(repo, "@").trim_end(),
                format!("{first} (opening)\n\nOpens the cycle \"{first}\".")
            );
        }
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert_ne!(record::first_todo(&todo), Some(first), "the entry moved");
        let err = plan_ask(&fx.work, "echo opened >&2; exit 1").unwrap_err();
        assert!(!err.contains("editor"), "refused before it opens: {err}");
    }

    /// The default body follows a changed title, a changed body is the
    /// user's, and a start refused after the edit keeps the text.
    #[test]
    fn a_title_changed_in_the_editor_is_the_cycles() {
        let fx = Fixture::new("cycle-ask-changed");
        write_record(&fx);
        let err = plan_ask(&fx.work, "sed -i '1s/.*/!!!/' \"$1\"").unwrap_err();
        let (_, file) = err.split_once("The edited text is in ").expect("its file");
        assert!(fs::read_to_string(file).unwrap().starts_with("!!!\n"));
        fs::remove_file(file).expect("ours");
        assert_eq!(bookmarks_at(&fx.work), "");
        plan_ask(&fx.work, "sed -i '1s/.*/fix: other/' \"$1\"").expect("another title");
        assert_eq!(bookmarks_at(&fx.work), "fix-other fix-other.opening");
        assert_eq!(
            description(&fx.work, "@").trim_end(),
            "fix: other (opening)\n\nOpens the cycle \"fix: other\"."
        );

        let fx = Fixture::new("cycle-ask-body");
        plan_ask(&fx.work, "printf 'fix: new\\n\\nWhy.\\n' > \"$1\"").expect("no Todo at all");
        assert_eq!(
            description(&fx.work, "@").trim_end(),
            "fix: new (opening)\n\nWhy."
        );
    }

    /// `plan start` on a pair's commit, where `jj edit` puts `@`, is
    /// refused, the commit's description kept.
    #[test]
    fn plan_start_keeps_a_pairs_description() {
        let fx = Fixture::new("cycle-described-pair");
        jj_ok(
            &fx.work,
            &["describe", "-m", "feat: x\n\nochid: abcdefghijkl"],
        );
        let err = run(&fx.work, &["plan", "start", "--title", "feat: a cycle"]).unwrap_err();
        assert!(err.contains("names its agent partner"), "{err}");
        assert_eq!(bookmarks_at(&fx.work), "");
        assert!(description(&fx.work, "@").starts_with("feat: x\n"));
    }

    /// `cycle retitle` is gone, and no alias answers for it.
    #[test]
    fn cycle_retitle_is_no_command() {
        let err = run(Path::new("."), &["retitle", "feat: b"]).unwrap_err();
        assert!(err.contains("unrecognized subcommand 'retitle'"), "{err}");
    }

    /// The heading is found by a piece of its title, an exact match
    /// first, by its commit, or as the current rung, and what names none
    /// or several is refused, changing nothing.
    #[test]
    fn describe_finds_its_heading() {
        let fx = two_rungs("rung-describe-find");
        let before = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        for (args, says) in [
            (&["one rung"][..], "feat: one rung\n  feat: one rung more"),
            (&["a cycle"][..], "in 3 titles in TODO.md"),
            (&["no such"][..], "no heading of the cycle has 'no such'"),
            (&["-r", "main"][..], "never rewritten"),
            (&["-r", "@--::@-"][..], "names 2 commits"),
            (&["-r", "@"][..], "`rung commit`"),
            (
                &["feat: one rung more", "-r", "@-"][..],
                "cannot be used with",
            ),
            (&["rung more", "--rename-bookmark"][..], "is a rung"),
        ] {
            let mut all = vec!["describe"];
            all.extend_from_slice(args);
            all.extend_from_slice(&["--title", "feat: new"]);
            let err = rung(&fx.work, &all).unwrap_err();
            assert!(err.contains(says), "{args:?}: {err}");
        }
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            before,
            "nothing written"
        );
        let titles = || above_main(&fx.work);
        rung(&fx.work, &["describe", "--title", "feat: now"]).expect("the current rung");
        rung(
            &fx.work,
            &["describe", "-r", "@--", "--title", "feat: by rev"],
        )
        .expect("by commit");
        rung(
            &fx.work,
            &["describe", "(open", "--title", "docs: the plan"],
        )
        .expect("by a piece");
        assert_eq!(titles(), ["docs: the plan", "feat: by rev", "feat: now"]);
        rung(
            &fx.work,
            &["describe", "feat: a cycle", "--title", "feat: b"],
        )
        .expect("the cycle");
        assert_eq!(
            titles(),
            ["docs: the plan", "feat: by rev", "feat: now"],
            "the opening has no suffix now, so it keeps its title"
        );
        let opening = description(&fx.work, "@---");
        assert!(
            opening.contains("Opens the cycle \"feat: b\".") && opening.contains("### feat: b\n"),
            "{opening}"
        );
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        assert!(todo.contains("##### feat: b (closing)\n"), "{todo}");
    }

    /// A rung started and still the work `@` is renamed in the record alone,
    /// and keeps its marker.
    #[test]
    fn describe_renames_a_rung_not_committed() {
        let fx = planned("rung-describe-started");
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        rung(&fx.work, &["describe", "--title", "feat: other"]).expect("renamed");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- 1 (current) [feat: other](TODO.md#feat-other)"
        );
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");
    }

    /// One side alone is warned about by the command that ends it, and
    /// that command, run as printed, gives the pair one description.
    #[test]
    fn describe_takes_a_side() {
        let fx = two_rungs("rung-describe-side");
        let agent = partner_at(&fx, "@-");
        let d = |args: &[&str]| rung(&fx.work, args);
        d(&["describe", "--title", "feat: w", "-s", "w"]).expect("the work side");
        assert_eq!(title_of(&fx.bot, &agent), "feat: one rung more");
        d(&["describe", "feat: w", "--title", "feat: w", "-s", "b"]).expect("both");
        assert_eq!(title_of(&fx.bot, &agent), "feat: w");
        d(&["describe", "--title", "feat: x", "-s", "a"]).expect("the agent side");
        assert_eq!(title_of(&fx.work, "@-"), "feat: w");
        d(&["describe", "feat: w", "--title", "feat: x", "-s", "b"]).expect("both");
        assert_eq!(title_of(&fx.work, "@-"), "feat: x");
        assert_eq!(
            untrailered(&description(&fx.work, "@-")),
            untrailered(&description(&fx.bot, &agent))
        );
        let err = d(&["describe", "--title", "feat: x"]).unwrap_err();
        assert!(err.contains("titled 'feat: x' already"), "{err}");
    }

    /// `TODO.md` is the ladder's source: with the cycle's bookmark not
    /// made, the ladder is made with no rung done, and refused when the
    /// ladder there has one done, which it would lose.
    #[test]
    fn the_ladder_needs_no_bookmark_before_a_commit() {
        let fx = planned("cycle-ladder-no-bookmark");
        jj_ok(&fx.work, &["bookmark", "delete", "feat-a-cycle"]);
        run(&fx.work, &["ladder"]).expect("laddered without the bookmark");
        assert_eq!(
            ladder_lines(&fx.work),
            [
                "- [feat: a cycle (opening)](TODO.md#feat-a-cycle-opening)",
                "- [feat: one rung](TODO.md#feat-one-rung)",
                "- [feat: a cycle (closing)](TODO.md#feat-a-cycle-closing)",
            ]
        );
        let ztoc = fx.work.join("zTOC.md");
        let done = fs::read_to_string(&ztoc).expect("read").replace(
            "- [feat: a cycle (opening)]",
            "- 0 (done) [feat: a cycle (opening)]",
        );
        fs::write(&ztoc, &done).expect("write");
        let err = run(&fx.work, &["ladder"]).unwrap_err();
        assert!(
            err.contains("has a rung done") && err.contains("--bookmark"),
            "{err}"
        );
        assert_eq!(
            fs::read_to_string(&ztoc).expect("read"),
            done,
            "nothing written"
        );
    }

    /// A cycle whose bookends have no suffix runs from its plan to its
    /// Land, and a retitle keeps both headings and the opening's title,
    /// the record's pointer in the opening's body taking the new one.
    #[test]
    fn a_cycle_without_suffixes_runs_to_its_land() {
        let fx = planned("cycle-no-suffix");
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).expect("read");
        fs::write(
            &path,
            todo.replace("##### feat: a cycle (opening)", "##### docs: the plan")
                .replace("##### feat: a cycle (closing)", "##### docs: wrap up"),
        )
        .expect("write");
        rung(&fx.work, &["describe", "--title", "docs: the plan"]).expect("on @ too");
        commit(&fx.work, &[]).expect("the opening");
        assert_eq!(title_of(&fx.work, "@-"), "docs: the plan");
        rename(&fx.work, &["feat: b cycle"]).expect("retitled");
        for repo in [&fx.work, &fx.bot] {
            let desc = jj::desc_of(repo, "@-").expect("desc");
            assert!(
                desc.starts_with("docs: the plan\n") && desc.contains("### feat: b cycle"),
                "{desc}"
            );
            assert!(!desc.contains("feat: a cycle"), "{desc}");
        }
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        run(&fx.work, &["close", "main"]).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "docs: wrap up");
        run(&fx.work, &["land", "main", "--push"]).expect("landed");
        assert_eq!(cid(&fx.work, "main"), cid(&fx.work, "main@origin"));
    }

    /// A one-off is `cycle plan start`, the work, and `cycle close
    /// --squash`, the plan never committed: a ladder's closing has no
    /// opening to follow.
    #[test]
    fn a_one_off_squashes_after_plan_start() {
        let fx = planned("cycle-rung-single");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(
            err.contains("no opening") && err.contains("cycle close --squash"),
            "{err}"
        );
        run(&fx.work, &["close", "--squash", "--body", "Why.\n\nHow."]).expect("closed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle");
        let closed = file_at(&fx.work, "@-", "zTOC.md");
        assert!(closed.contains("- 0 (done) feat: a cycle"), "{closed}");
        assert!(!closed.contains("(current)"), "{closed}");
    }

    #[test]
    /// `rung next` before the plan's commit is refused, a bare `--ver`
    /// included, naming `cycle plan commit` and the one commit by `cycle
    /// close --squash`, nothing changed.
    fn rung_next_before_the_plan_is_refused() {
        let fx = planned("cycle-rung-next-plan");
        let ladder = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();
        for args in [vec!["next"], vec!["next", "--ver", "1.0.0"]] {
            let err = rung(&fx.work, &args).unwrap_err();
            assert!(
                err.contains("cycle plan commit") && err.contains("cycle close --squash"),
                "{args:?}: {err}"
            );
        }
        assert_eq!(
            fs::read_to_string(fx.work.join("zTOC.md")).unwrap(),
            ladder,
            "nothing changed"
        );
    }

    /// With no cycle in progress, `rung commit --title` commits the work
    /// `@` verbatim, the record untouched: the first of a run on the
    /// bookmark a bare `--bookmark` makes, the title's slug, the next
    /// advancing it with no flag, and `cycle land` lands the run once.
    /// Refused: an empty `@`, no flag with `main` on `@-`, no `--body`
    /// with no terminal, and `--title` while a cycle is in progress.
    #[test]
    fn rung_commit_without_a_cycle_iterates_on_one_bookmark() {
        let fx = Fixture::new("cycle-alone");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let alone = ["commit", "-s", "b", "--title", "feat: create abc"];
        let mut with_body = alone.to_vec();
        with_body.extend(["--body", "Why.\n\nSolution: how."]);
        let err = rung(&fx.work, &with_body).unwrap_err();
        assert!(err.contains("empty"), "{err}");
        assert_eq!(bookmarks_at(&fx.work), "", "nothing made");

        fs::write(fx.work.join("abc.txt"), "abc\n").expect("write");
        let err = rung(&fx.work, &with_body).unwrap_err();
        assert!(
            err.contains("'main', a target") && err.contains("--bookmark"),
            "{err}"
        );
        for no_text in [&alone[..], &alone[..3]] {
            let err = rung(&fx.work, &[no_text, &["--bookmark"]].concat()).unwrap_err();
            assert!(err.contains("give --title and --body"), "{err}");
        }
        assert_eq!(bookmarks_at(&fx.work), "", "still nothing made");
        let mut first = with_body.clone();
        first.push("--bookmark");
        rung(&fx.work, &first).expect("committed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: create abc");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-create-abc feat-create-abc.opening"
        );
        assert!(
            description(&fx.bot, "@-").starts_with("feat: create abc\n"),
            "the agent half is made too"
        );

        fs::write(fx.work.join("def.txt"), "def\n").expect("write");
        rung(
            &fx.work,
            &[
                "commit",
                "-s",
                "b",
                "--title",
                "feat: create def",
                "--body",
                "b",
            ],
        )
        .expect("the run's second");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "local_bookmarks"]
            ),
            "feat-create-abc",
            "the bookmark advanced"
        );
        assert_eq!(
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
            todo,
            "the record is untouched"
        );
        run(&fx.work, &["land", "main"]).expect("landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: create def");
        assert_eq!(title_of(&fx.work, "main-"), "feat: create abc");

        let fx = planned("cycle-alone-in-progress");
        let err = rung(
            &fx.work,
            &["commit", "-s", "b", "--title", "feat: x", "--body", "b"],
        )
        .unwrap_err();
        assert!(err.contains("is in progress"), "{err}");
        let err = rung(&fx.work, &["commit", "-s", "b", "--record"]).unwrap_err();
        assert!(
            err.contains("unexpected argument"),
            "--record is gone: {err}"
        );
    }

    /// `--bookmark NAME` is moved forward when it is behind `@-`, said.
    /// Sideways it asks, refused with no terminal and moved by `--yes`.
    /// `main` is never taken, whatever its place.
    #[test]
    fn rung_commit_bookmark_moves_by_direction() {
        let fx = Fixture::new("cycle-alone-move");
        let commit_as = |title: &str, file: &str, extra: &[&str]| {
            fs::write(fx.work.join(file), "x\n").expect("write");
            let mut args = vec!["commit", "-s", "b", "--title", title, "--body", "b"];
            args.extend_from_slice(extra);
            rung(&fx.work, &args)
        };
        // `old` behind @-: one commit on main, then `old` left below it.
        commit_as("feat: one", "one.txt", &["--bookmark", "old"]).expect("one");
        jj_ok(
            &fx.work,
            &["bookmark", "set", "old", "-r", "main", "--allow-backwards"],
        );
        commit_as("feat: two", "two.txt", &["--bookmark", "old"]).expect("moved forward");
        assert_eq!(
            jj_ok(
                &fx.work,
                &[
                    "log",
                    "-r",
                    "old",
                    "--no-graph",
                    "-T",
                    "description.first_line()"
                ]
            ),
            "feat: two",
            "the bookmark moved forward and advanced"
        );

        // `side` on another line: asked, refused without a terminal.
        jj_ok(&fx.work, &["bookmark", "set", "side", "-r", "main"]);
        jj_ok(&fx.work, &["new", "main", "-m", "a side line"]);
        fs::write(fx.work.join("side.txt"), "side\n").expect("write");
        jj_ok(&fx.work, &["bookmark", "set", "side", "-r", "@"]);
        jj_ok(&fx.work, &["new", "old"]);
        let err = commit_as("feat: three", "three.txt", &["--bookmark", "side"]).unwrap_err();
        assert!(err.contains("--yes"), "{err}");
        commit_as("feat: three", "three.txt", &["--bookmark", "side", "--yes"]).expect("moved");
        assert_eq!(
            jj_ok(
                &fx.work,
                &[
                    "log",
                    "-r",
                    "side",
                    "--no-graph",
                    "-T",
                    "description.first_line()"
                ]
            ),
            "feat: three"
        );

        let err = commit_as("feat: four", "four.txt", &["--bookmark", "main"]).unwrap_err();
        assert!(err.contains("a target"), "{err}");
    }

    /// `cycle plan start --ver` sets the opening's version by the
    /// config's bump once the record is written, and `cycle plan commit`
    /// commits the plan.
    #[test]
    fn plan_start_sets_the_version_and_plan_commit_commits_it() {
        let fx = Fixture::new("cycle-plan-ver");
        write_record(&fx);
        let path = fx.work.join(".vc-config.md");
        let mut cfg = fs::read_to_string(&path).expect("read the config");
        cfg.push_str(
            "\n```toml\n[version]\nfile = \"VERSION.md\"\npattern = 'version = '\nbump = \
             \"sh bump.sh {ver}\"\n```\n",
        );
        fs::write(&path, cfg).expect("write the config");
        fs::write(
            fx.work.join("bump.sh"),
            "printf 'version = \"%s\"\\n' \"$1\" > VERSION.md\n",
        )
        .expect("write");
        run(
            &fx.work,
            &[
                "plan",
                "start",
                "--title",
                "feat: a cycle",
                "--ver",
                "1.0.0-0",
            ],
        )
        .expect("planned");
        assert_eq!(
            fs::read_to_string(fx.work.join("VERSION.md")).unwrap(),
            "version = \"1.0.0-0\"\n"
        );
        run(&fx.work, &["plan", "commit", "-s", "b"]).expect("the plan committed");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (opening)");
    }

    /// `cycle plan start --ver` is all or nothing: with no `[version]
    /// bump` it is refused before anything is made, and a bump command
    /// that fails puts the record back and deletes the bookmark.
    #[test]
    fn plan_start_ver_makes_nothing_when_the_bump_cannot_run() {
        let fx = Fixture::new("cycle-plan-ver-none");
        write_record(&fx);
        let start = [
            "plan",
            "start",
            "--title",
            "feat: a cycle",
            "--ver",
            "1.0.0",
        ];
        let err = run(&fx.work, &start).unwrap_err();
        assert!(
            err.starts_with("cycle plan start --ver: the config has no `[version] bump`"),
            "{err}"
        );
        assert_eq!(bookmarks_at(&fx.work), "", "no bookmark");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);

        let fx = Fixture::new("cycle-plan-ver-fails");
        write_record(&fx);
        let path = fx.work.join(".vc-config.md");
        let mut cfg = fs::read_to_string(&path).expect("read the config");
        cfg.push_str("\n```toml\n[version]\nbump = \"false {ver}\"\n```\n");
        fs::write(&path, cfg).expect("write the config");
        let err = run(&fx.work, &start).unwrap_err();
        assert!(
            err.contains("`false 1.0.0` failed") && err.contains("the plan is undone"),
            "{err}"
        );
        assert_eq!(bookmarks_at(&fx.work), "", "the bookmark deleted");
        assert_eq!(fs::read_to_string(fx.work.join("TODO.md")).unwrap(), TODO);
        assert_eq!(fs::read_to_string(fx.work.join("zTOC.md")).unwrap(), ZTOC);
    }

    /// `--ver` without `[version] bump` in the config is refused, and no
    /// rung is marked.
    #[test]
    fn rung_next_ver_needs_the_configs_bump() {
        let fx = planned("cycle-rung-ver");
        commit(&fx.work, &[]).expect("the plan");
        let err = rung(&fx.work, &["next", "--ver", "1.2.3-1"]).unwrap_err();
        assert!(err.contains("no `[version] bump`"), "{err}");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- [feat: one rung](TODO.md#feat-one-rung)",
            "no rung is marked"
        );
    }

    /// `cycle status` says where the cycle stands at each stage, and
    /// changes nothing.
    #[test]
    fn status_says_where_the_cycle_stands() {
        let fx = Fixture::new("cycle-status");
        let status = |fx: &Fixture| match params(&fx.work, &["status"]).expect("params") {
            CycleParams::Status(r) => super::status(&r).expect("status").join("\n"),
            _ => panic!("expected Status"),
        };
        fs::remove_file(fx.work.join("TODO.md")).expect("remove init's");
        assert!(status(&fx).contains("no TODO.md"), "{}", status(&fx));
        write_record(&fx);
        let s = status(&fx);
        assert!(
            s.contains("cycle: none in progress") && s.contains("cycle plan"),
            "{s}"
        );

        let fx = planned("cycle-status-planned");
        let s = status(&fx);
        assert!(s.contains("cycle: feat: a cycle\n"), "{s}");
        assert!(
            s.contains("bookmark: feat-a-cycle, on the work @, nothing committed"),
            "{s}"
        );
        assert!(s.contains("commits: 0 on the branch, 0 not pushed"), "{s}");
        assert!(s.contains("note: the ladder in zTOC.md differs"), "{s}");
        assert!(
            s.contains("next: `cycle plan commit -s <SCOPE>` commits the plan"),
            "{s}"
        );

        commit(&fx.work, &[]).expect("the opening");
        let s = status(&fx);
        assert!(s.contains("commits: 1 on the branch, 1 not pushed"), "{s}");
        assert!(s.contains("  - feat: one rung\n"), "{s}");
        assert!(
            s.contains("  - 0 (current) feat: a cycle (opening)\n"),
            "{s}"
        );
        assert!(
            s.contains("review: 'feat: a cycle (opening)' is under review"),
            "{s}"
        );
        assert!(s.contains("work @: empty"), "{s}");
        assert!(!s.contains("differs"), "{s}");
        assert!(
            s.contains("next: `rung next` starts 'feat: one rung'"),
            "{s}"
        );

        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        let s = status(&fx);
        assert!(
            s.contains("next: `rung next` starts 'feat: a cycle (closing)'"),
            "{s}"
        );
        assert!(
            s.contains("review: 'feat: one rung' is under review") && s.contains("rung squash"),
            "{s}"
        );
        // A commit made by hand is above the CBM, and is not the cycle's
        // until the CBM is on it.
        jj_ok(&fx.work, &["commit", "-m", "wip: by hand"]);
        let s = status(&fx);
        assert!(
            s.contains("not on the work @ or @-")
                && s.contains("`vc bookmark move feat-a-cycle @-`"),
            "{s}"
        );
        jj_ok(
            &fx.work,
            &["bookmark", "move", "feat-a-cycle", "--to", "@-"],
        );
        let s = status(&fx);
        assert!(
            s.contains("ladder: not made") && s.contains("'wip: by hand'"),
            "{s}"
        );
        jj_ok(&fx.work, &["abandon", "--retain-bookmarks", "@-"]);

        // Work set aside: a second bookmark on a child of the cycle's last
        // commit. Every commit of the cycle is an ancestor of it, and they
        // are still the cycle's.
        jj_ok(&fx.work, &["new", "feat-a-cycle", "-m", "wip: set aside"]);
        jj_ok(&fx.work, &["bookmark", "create", "aside", "-r", "@"]);
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
        let s = status(&fx);
        assert!(s.contains("commits: 2 on the branch, 2 not pushed"), "{s}");
        assert!(
            s.contains("next: `rung next` starts 'feat: a cycle (closing)'"),
            "{s}"
        );

        run(&fx.work, &["close", "--linear"]).expect("closed");
        let s = status(&fx);
        assert!(
            s.contains("closed: 'feat: a cycle'") && s.contains("cycle land"),
            "{s}"
        );
        run(&fx.work, &["land", "main"]).expect("landed");
        let s = status(&fx);
        assert!(
            s.contains("closed: 'feat: a cycle', landed on 'main'"),
            "{s}"
        );
        assert!(
            s.contains("next: `cycle push -s <SCOPE>` publishes 'main'"),
            "{s}"
        );
    }

    /// Work set aside on a child of one of the cycle's commits, with a
    /// bookmark, and the cycle then committing again: every commit is
    /// still the cycle's, counted, laddered, closed, and landed, and the
    /// bookmark set aside is left.
    #[test]
    fn work_set_aside_mid_cycle_changes_no_count() {
        let fx = planned("cycle-aside");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace(
                "##### feat: a cycle (closing)",
                "##### feat: two rung\n\nIts intent.\n\n##### feat: a cycle (closing)",
            ),
        )
        .expect("write");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("one.txt"), "1\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("rung one");
        jj_ok(&fx.work, &["new", "feat-a-cycle", "-m", "wip: parked"]);
        jj_ok(&fx.work, &["bookmark", "create", "parked", "-r", "@"]);
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
        fs::write(fx.work.join("two.txt"), "2\n").expect("write");
        commit(&fx.work, &["--title", "feat: two rung", "--body", "b"]).expect("rung two");
        assert_eq!(
            branch_titles(&fx.work, "feat-a-cycle").expect("titles"),
            [
                "feat: a cycle (opening)",
                "feat: one rung",
                "feat: two rung"
            ]
        );
        run(&fx.work, &["close", "main", "--land"]).expect("closed and landed");
        assert_eq!(title_of(&fx.work, "main"), "feat: a cycle (closing)");
        let left = jj::local_bookmarks_at(&fx.work, "bookmarks()").expect("bookmarks");
        assert_eq!(left, ["main", "parked"], "the pair is deleted");
    }

    /// A cycle with two work rungs, `feat: one rung` started, and a bump
    /// that writes `VERSION.md`, at 1.0.0-1. `one.txt` is changed, and
    /// `new.txt` is new.
    fn half_done(tag: &str) -> Fixture {
        let fx = planned(tag);
        let path = fx.work.join(".vc-config.md");
        let mut cfg = fs::read_to_string(&path).expect("read the config");
        cfg.push_str("\n```toml\n[version]\nbump = \"sh bump.sh {ver}\"\n```\n");
        fs::write(&path, cfg).expect("write the config");
        let bump = "[ \"$1\" != bad ] && printf '%s\\n' \"$1\" > VERSION.md\n";
        fs::write(fx.work.join("bump.sh"), bump).expect("write");
        fs::write(fx.work.join("one.txt"), "1\n").expect("write");
        fs::write(fx.work.join("VERSION.md"), "1.0.0-0\n").expect("write");
        commit(&fx.work, &[]).expect("the opening");
        rung(&fx.work, &["next", "--ver", "1.0.0-1"]).expect("started");
        fs::write(fx.work.join("one.txt"), "1 and more\n").expect("write");
        fs::write(fx.work.join("new.txt"), "new\n").expect("write");
        fx
    }

    const ASIDE: &str = "feat-a-cycle.aside.feat-one-rung";

    /// Write the heading of a rung `fix: first` above `feat: one rung`.
    fn insert_first(fx: &Fixture) {
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).expect("read").replace(
            "##### feat: one rung\n",
            "##### fix: first\n\nIt cannot wait.\n\n##### feat: one rung\n",
        );
        fs::write(&path, todo).expect("write");
    }

    /// The files that the commit `rev` changes, their names alone.
    fn changed(repo: &Path, rev: &str) -> String {
        jj_ok(repo, &["diff", "-r", rev, "--name-only"])
            .lines()
            .filter_map(|l| l.rsplit('/').next())
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `rung stop --aside` moves the edits, a new file, the version, and the
    /// body into a commit of its own, and leaves the record in the work
    /// `@`, a heading written before the stop too. `rung next` brings them
    /// back after the rung made in between, and then sets the version.
    #[test]
    fn a_rung_is_set_aside_and_brought_back() {
        let fx = half_done("rung-aside");
        let read = |f: &str| fs::read_to_string(fx.work.join(f)).expect("read");
        rung(&fx.work, &["describe", "--body", "Written early."]).expect("a body");
        insert_first(&fx);
        let (tip, before) = (cid(&fx.work, "@-"), changed(&fx.work, "@"));
        rung(&fx.work, &["stop", "--aside", "--dry-run"]).expect("a dry run");
        assert_eq!(changed(&fx.work, "@"), before, "a dry run changes nothing");

        rung(&fx.work, &["stop", "--aside"]).expect("set aside");
        assert_eq!(
            changed(&fx.work, "@"),
            "TODO.md\nzTOC.md",
            "the record stays"
        );
        assert_eq!(changed(&fx.work, ASIDE), "VERSION.md\nnew.txt\none.txt");
        assert_eq!(cid(&fx.work, &format!("{ASIDE}-")), tip);
        assert_eq!(title_of(&fx.work, ASIDE), "feat: one rung");
        assert_eq!(title_of(&fx.work, "@"), "", "its text went with the edits");
        let agent = fx.work.join(".agent-session");
        assert_eq!(title_of(&agent, "@"), "", "and the agent @'s copy is gone");
        assert_eq!(
            (read("one.txt"), fx.work.join("new.txt").exists()),
            ("1\n".into(), false)
        );
        assert_eq!(commit_count(&fx), 1, "it is no commit of the cycle");

        rung(&fx.work, &["next", "--ver", "1.0.0-1"]).expect("the inserted rung");
        fs::write(fx.work.join("first.txt"), "first\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("committed");
        assert_eq!(title_of(&fx.work, "@-"), "fix: first");

        rung(&fx.work, &["next", "--ver", "1.0.0-2"]).expect("the edits are back");
        assert_eq!(
            (read("one.txt"), read("new.txt")),
            ("1 and more\n".into(), "new\n".into())
        );
        assert_eq!(read("VERSION.md"), "1.0.0-2\n");
        assert_eq!(title_of(&fx.work, "@"), "feat: one rung");
        assert!(!bookmark_list(&fx.work).contains(".aside."));
        rung(&fx.work, &["commit", "-s", "b"]).expect("the body is used");
        let said = jj::desc_of(&fx.work, "@-").expect("read");
        assert!(said.contains("Written early."), "{said}");
        run(&fx.work, &["close", "main", "--land"]).expect("closed and landed");
    }

    /// The cycle's count of commits.
    fn commit_count(fx: &Fixture) -> usize {
        branch_titles(&fx.work, "feat-a-cycle")
            .expect("titles")
            .len()
    }

    /// Edits that conflict with the rung made in between come back with
    /// markers, the rung started, the version left for the user to set, and
    /// the commit refused until they are resolved.
    #[test]
    fn edits_set_aside_may_come_back_with_a_conflict() {
        let fx = half_done("rung-aside-conflict");
        rung(&fx.work, &["stop", "--aside"]).expect("set aside");
        insert_first(&fx);
        rung(&fx.work, &["next", "--ver", "1.0.0-1"]).expect("the inserted rung");
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("committed");
        rung(&fx.work, &["next", "--ver", "1.0.0-2"]).expect("started");
        let one = fs::read_to_string(fx.work.join("one.txt")).expect("read");
        assert!(
            one.contains("<<<<<<<") && one.contains("1 and more"),
            "{one}"
        );
        assert_eq!(
            jj::conflicted_files(&fx.work, "@").expect("read"),
            ["one.txt"]
        );
        assert!(ladder_lines(&fx.work)[2].contains("(current)"));
        let err = rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).unwrap_err();
        assert!(err.contains("has conflicts"), "{err}");
        fs::write(fx.work.join("one.txt"), "one and more\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("resolved");
    }

    /// While edits are set aside, `cycle status` and `cycle push` say so, and
    /// what would leave them behind is refused with nothing changed: the
    /// closing in each shape, and a new name for the rung or the bookmarks.
    #[test]
    fn what_is_set_aside_is_said_and_kept() {
        let fx = half_done("rung-aside-said");
        let status = || {
            let CycleParams::Status(r) = params(&fx.work, &["status"]).expect("params") else {
                panic!("expected status");
            };
            super::status(&r).expect("status").join("\n")
        };
        assert!(!status().contains("aside:"), "{}", status());
        rung(&fx.work, &["stop", "--aside"]).expect("set aside");
        let kept = format!("the edits of 'feat: one rung' are set aside in '{ASIDE}'");
        assert!(status().contains(&format!("aside: {kept}")), "{}", status());
        let CycleParams::Push(p) = params(&fx.work, &["push", "-s", "b"]).expect("params") else {
            panic!("expected push");
        };
        let plan = push_check(&test_ctx(), &p).expect("checked");
        assert!(
            plan.said.contains(&format!("{kept}, which is not pushed")),
            "{}",
            plan.said
        );

        let before = (
            all_commits(&fx.work),
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
        );
        for args in [
            &["close", "main"][..],
            &["close", "--linear"],
            &["close", "main", "--dead-end"],
            &["close", "--squash", "--body", "b"],
            &["squash", "--body", "b"],
        ] {
            let err = run(&fx.work, args).unwrap_err();
            assert!(
                err.contains(&kept) && err.contains("bookmark delete"),
                "{args:?}: {err}"
            );
        }
        for args in [
            &["describe", "feat: one rung", "--title", "feat: other"][..],
            &[
                "describe",
                "feat: a cycle",
                "--title",
                "feat: b",
                "--rename-bookmark",
            ],
        ] {
            let err = rung(&fx.work, args).unwrap_err();
            assert!(err.contains("no longer fit"), "{args:?}: {err}");
        }
        let after = (
            all_commits(&fx.work),
            fs::read_to_string(fx.work.join("TODO.md")).unwrap(),
        );
        assert_eq!(before, after, "nothing is changed");
        rung(
            &fx.work,
            &["describe", "feat: a cycle", "--title", "feat: b"],
        )
        .expect("the title");
        rung(&fx.work, &["next"]).expect("back, the bookmarks keeping their names");
    }

    /// The commit set aside follows the commit under it. A conflict that
    /// gives it stops no command.
    #[test]
    fn a_conflict_in_what_is_set_aside_stops_nothing() {
        let fx = half_done("rung-aside-rebased");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("rung one");
        let path = fx.work.join("TODO.md");
        let todo = fs::read_to_string(&path).expect("read").replace(
            "##### feat: a cycle (closing)",
            "##### feat: two\n\nIt.\n\n##### feat: a cycle (closing)",
        );
        fs::write(&path, todo).expect("write");
        rung(&fx.work, &["next"]).expect("a second rung");
        fs::write(fx.work.join("one.txt"), "later\n").expect("write");
        rung(&fx.work, &["stop", "--aside"]).expect("set aside");
        fs::write(fx.work.join("one.txt"), "a fix\n").expect("write");
        jj_ok(&fx.work, &["squash", "-u"]);
        assert!(jj::matches(&fx.work, "conflicts()").expect("read"));
        crate::pair::refuse_conflicts(&fx.work, "a test", "work").expect("not counted");
    }

    /// `--aside` with nothing to set aside, or for a rung committed, or on
    /// top of what is there, is refused, and `rung next` puts all back when
    /// the bump fails.
    #[test]
    fn setting_aside_refuses_and_changes_nothing() {
        let fx = planned("rung-aside-none");
        commit(&fx.work, &[]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        let ladder = ladder_lines(&fx.work);
        let err = rung(&fx.work, &["stop", "--aside"]).unwrap_err();
        assert!(err.contains("no edits but the record's"), "{err}");
        assert_eq!(ladder_lines(&fx.work), ladder, "the rung is still current");
        fs::write(fx.work.join("one.txt"), "1\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("committed");
        fs::write(fx.work.join("one.txt"), "a fix\n").expect("write");
        let err = rung(&fx.work, &["stop", "--aside"]).unwrap_err();
        assert!(err.contains("`rung squash` folds it in"), "{err}");

        let fx = half_done("rung-aside-refused");
        rung(&fx.work, &["stop", "--aside"]).expect("set aside");
        let kept = cid(&fx.work, ASIDE);
        let err = rung(&fx.work, &["next", "--ver", "bad"]).unwrap_err();
        assert!(err.contains("so no rung is marked"), "{err}");
        assert_eq!(cid(&fx.work, ASIDE), kept, "still set aside");
        assert_eq!(fs::read_to_string(fx.work.join("one.txt")).unwrap(), "1\n");
        // jj makes no commit twice, and a second try in the same second as the
        // first would be the same commit.
        fs::write(fx.work.join("two.txt"), "2\n").expect("write");
        rung(&fx.work, &["next"]).expect("back again");
        jj_ok(&fx.work, &["bookmark", "create", ASIDE, "-r", "@-"]);
        let err = rung(&fx.work, &["stop", "--aside"]).unwrap_err();
        assert!(
            err.contains("holds edits of 'feat: one rung' already"),
            "{err}"
        );
    }

    /// `OBM::CBM` on a graph with a merge: `r3` merges `r2` and `r4`,
    /// both children of `r1`, so both are the cycle's, and `r5`, a child
    /// of `r4` nothing merges, is not, with a bookmark on it or without.
    #[test]
    fn a_cycles_commits_are_the_paths_from_obm_to_cbm() {
        let fx = Fixture::new("cycle-marks-graph");
        let make = |parents: &[&str], name: &str| {
            let mut args = vec!["new"];
            args.extend_from_slice(parents);
            args.extend_from_slice(&["-m", name]);
            jj_ok(&fx.work, &args);
            cid(&fx.work, "@")
        };
        let opening = make(&["main"], "opening");
        let r1 = make(&[&opening], "r1");
        let r2 = make(&[&r1], "r2");
        let r4 = make(&[&r1], "r4");
        let r5 = make(&[&r4], "r5");
        let r3 = make(&[&r2, &r4], "r3");
        let mark = |name: &str, at: &str| {
            jj_ok(&fx.work, &["bookmark", "create", name, "-r", at]);
        };
        mark("c.opening", &opening);
        mark("c", &r3);
        let titles = || {
            let mut titles = branch_titles(&fx.work, "c").expect("titles");
            titles.sort();
            titles
        };
        let want = ["opening", "r1", "r2", "r3", "r4"];
        assert_eq!(titles(), want);
        mark("parked", &r5);
        assert_eq!(titles(), want, "a bookmark on r5 changes nothing");
    }

    /// The cycle in hand is the pair that holds the work `@`, or else
    /// `@-`, whatever its name and whatever else is bookmarked. A single
    /// bookmark is no pair, a pair elsewhere is not in hand, and two
    /// pairs that fit are refused with their names.
    #[test]
    fn the_cycle_in_hand_is_the_pair_that_holds_the_work_at() {
        let fx = Fixture::new("cycle-in-hand");
        let find = || marks::find(&fx.work, "x").map_err(|e| e.to_string());
        let mark = |name: &str, at: &str| {
            jj_ok(&fx.work, &["bookmark", "create", name, "-r", at]);
        };
        mark("alone", "@");
        assert_eq!(find().expect("none"), None, "one bookmark is no pair");
        mark("topic", "@");
        mark("topic.opening", "@");
        assert_eq!(find().expect("one").as_deref(), Some("topic"), "on @");
        jj_ok(&fx.work, &["commit", "-m", "the opening"]);
        assert_eq!(find().expect("one").as_deref(), Some("topic"), "on @-");
        jj_ok(&fx.work, &["new", "topic", "-m", "parked"]);
        mark("parked", "@");
        mark("parked.opening", "@");
        assert_eq!(find().expect("one").as_deref(), Some("parked"), "@ first");
        jj_ok(&fx.work, &["new", "main"]);
        assert_eq!(find().expect("none"), None, "neither is in hand");
        jj_ok(&fx.work, &["new", "topic"]);
        mark("other", "topic");
        mark("other.opening", "topic");
        let err = find().unwrap_err();
        assert!(
            err.contains("other, topic") && err.contains("--bookmark <NAME>"),
            "{err}"
        );
    }

    /// A cycle its two bookmarks do not bound is refused: no OBM, naming
    /// the command that makes it, which run repairs the cycle, an OBM off
    /// the CBM's line, and one the target holds.
    #[test]
    fn a_cycle_without_its_obm_is_refused() {
        let fx = laddered("cycle-no-obm");
        let ladder = || run(&fx.work, &["ladder"]);
        ladder().expect("bounded");
        let opening = jj::chid_of(&fx.work, "feat-a-cycle.opening").expect("the opening");
        jj_ok(&fx.work, &["bookmark", "delete", "feat-a-cycle.opening"]);
        let err = ladder().unwrap_err();
        let make = format!("vc bookmark create feat-a-cycle.opening {opening}");
        assert!(err.contains(&make), "{err}");
        let set = |at: &str| {
            jj_ok(
                &fx.work,
                &[
                    "bookmark",
                    "set",
                    "feat-a-cycle.opening",
                    "-r",
                    at,
                    "--allow-backwards",
                ],
            );
        };
        set("main");
        let err = ladder().unwrap_err();
        assert!(err.contains("holds already"), "{err}");
        set("@");
        let err = ladder().unwrap_err();
        assert!(err.contains("no ancestor"), "{err}");
        set(&opening);
        ladder().expect("repaired");
    }

    /// Set the work config's `[version]` check on `VERSION.md`.
    fn set_version_check(fx: &Fixture) {
        let path = fx.work.join(".vc-config.md");
        let mut cfg = fs::read_to_string(&path).expect("read the config");
        cfg.push_str("\n```toml\n[version]\nfile = \"VERSION.md\"\npattern = 'version = '\n```\n");
        fs::write(&path, cfg).expect("write the config");
    }

    /// With `[version]` in the config a commit that changes no line of
    /// the version's file starting with the pattern is refused before
    /// anything is written, `--same-version` commits anyway, and the
    /// tool never writes the line.
    #[test]
    fn a_commit_with_the_version_unchanged_is_refused() {
        let fx = planned("cycle-version");
        set_version_check(&fx);
        fs::write(
            fx.work.join("VERSION.md"),
            "name = \"x\"\nversion = \"1.0.0-0\"\n",
        )
        .expect("write");
        commit(&fx.work, &[]).expect("the opening sets the version");
        let ladder = fs::read_to_string(fx.work.join("zTOC.md")).unwrap();

        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let rung = ["--title", "feat: one rung", "--body", "b"];
        let err = commit(&fx.work, &rung).unwrap_err();
        assert!(
            err.contains("VERSION.md") && err.contains("--same-version"),
            "{err}"
        );
        assert_eq!(fs::read_to_string(fx.work.join("zTOC.md")).unwrap(), ladder);
        // A line that only holds the pattern is not the version's.
        fs::write(
            fx.work.join("VERSION.md"),
            "name = \"y\"\nversion = \"1.0.0-0\"\ndep = { version = \"2\" }\n",
        )
        .expect("write");
        assert!(
            commit(&fx.work, &rung).is_err(),
            "the version's line is as it was"
        );

        fs::write(
            fx.work.join("VERSION.md"),
            "name = \"y\"\nversion = \"1.0.0-1\"\n",
        )
        .expect("write");
        commit(&fx.work, &rung).expect("the version is bumped");
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung");

        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(err.contains("--same-version"), "{err}");
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung", "nothing closed");
        run(&fx.work, &["close", "--linear", "--same-version"]).expect("closed as it is");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        assert_eq!(
            file_at(&fx.work, "@-", "VERSION.md"),
            "name = \"y\"\nversion = \"1.0.0-1\"",
            "the tool never writes the version"
        );
    }

    /// A target only ahead of its `origin` is landed on, and one not
    /// where its `origin` is otherwise names the way on by how the two
    /// stand: behind is a sync, diverged neither.
    #[test]
    fn a_target_off_its_origin_names_the_way_on() {
        let fx = Fixture::new("cycle-land-off-origin");
        let checks = |fx: &Fixture| {
            land_checks(&fx.work, "main", None, false)
                .unwrap_err()
                .to_string()
        };
        let base = jj_ok(
            &fx.work,
            &["log", "-r", "main", "--no-graph", "-T", "commit_id"],
        );
        // Ahead: a commit on main, not pushed.
        fs::write(fx.work.join("ahead.txt"), "ahead\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "ahead"]);
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@-"]);
        // The work @- elsewhere, as in a workspace whose cycle is on top.
        jj_ok(&fx.work, &["new", "main"]);
        fs::write(fx.work.join("other.txt"), "other\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "other"]);
        land_checks(&fx.work, "main", None, false).expect("main only ahead of origin lands");
        // Published where @- is not the target.
        crate::push::push(
            &mut test_ctx(),
            &crate::push::PushParams {
                revisions: vec!["w#main".to_string(), "a#main".to_string()],
                bookmarks: Vec::new(),
                repo: Some(fx.work.clone()),
                scope: RepoScope::Sides(crate::options_flags::scope::Scope(vec![
                    crate::options_flags::scope::Side::Work,
                    crate::options_flags::scope::Side::Bot,
                ])),
                step: false,
                dry_run: false,
                yes: true,
                forced: crate::common::ForcedPush::Refuse,
            },
        )
        .expect("the push named publishes main");
        land_checks(&fx.work, "main", None, false).expect("main is where origin is");
        // Behind: main set back to where it was.
        jj_ok(
            &fx.work,
            &["bookmark", "set", "main", "-r", &base, "--allow-backwards"],
        );
        let err = checks(&fx);
        assert!(
            err.contains("behind") && err.contains("vc sync -s b"),
            "{err}"
        );
        // Diverged: a commit of its own beside the published one.
        jj_ok(&fx.work, &["new", &base]);
        fs::write(fx.work.join("mine.txt"), "mine\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "mine"]);
        jj_ok(
            &fx.work,
            &["bookmark", "set", "main", "-r", "@-", "--allow-backwards"],
        );
        let err = checks(&fx);
        assert!(
            err.contains("diverged") && !err.contains("vc push"),
            "{err}"
        );
        // Absent: a target of the work-repo alone, so its push is `-s w`.
        jj_ok(&fx.work, &["bookmark", "create", "local-only", "-r", "@-"]);
        let err = land_checks(&fx.work, "local-only", None, false)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("not on origin") && err.contains("`vc push -s w -r local-only`"),
            "{err}"
        );
    }

    /// A Land with no cycle-record finds the one other bookmark, and with
    /// several names `--bookmark`, the flag `cycle land` has.
    #[test]
    fn several_bookmarks_name_the_flag_cycle_has() {
        let fx = Fixture::new("cycle-land-several");
        for name in ["one", "two"] {
            jj_ok(&fx.work, &["new", "main"]);
            fs::write(fx.work.join(format!("{name}.txt")), "x\n").expect("write");
            jj_ok(&fx.work, &["commit", "-m", name]);
            jj_ok(&fx.work, &["bookmark", "create", name, "-r", "@-"]);
        }
        let err = run(&fx.work, &["land", "main"]).unwrap_err();
        assert!(
            err.starts_with("cycle land:") && err.contains("--bookmark <NAME>"),
            "{err}"
        );
        assert!(!err.contains("--source"), "{err}");
        run(&fx.work, &["land", "main", "--bookmark", "two"]).expect("landed");
        assert_eq!(title_of(&fx.work, "main"), "two");
    }

    /// `cycle close` is a trapezoid by default, from its target or its
    /// opening, or `--linear` or `--squash`: the old shape flags are errors,
    /// `--squash` beside a trapezoid's, a dead end's, or a heading's flag
    /// too, `--default-body` needs `--squash`, and a ladder's closing is
    /// refused with no opening, naming `--squash`. Over the opening
    /// alone it is the closing, its own commit above it.
    #[test]
    fn close_is_a_ladders_closing() {
        let fx = planned("cycle-close-shape");
        for gone in ["--single-step", "--multi-step", "--trapezoid"] {
            let err = parse(&["vc", "cycle", "close", "-s", "b", gone]).unwrap_err();
            assert!(err.contains("unexpected argument"), "{gone}: {err}");
        }
        for clash in [
            vec!["close", "--squash", "--body", "b", "--dead-end"],
            vec!["close", "main", "--squash", "--body", "b"],
            vec!["close", "main", "--linear"],
        ] {
            let err = params(&fx.work, &clash).unwrap_err();
            assert!(err.contains("cannot be used with"), "{clash:?}: {err}");
        }
        let err = params(&fx.work, &["close", "--linear", "--default-body"]).unwrap_err();
        assert!(err.contains("--squash"), "{err}");
        let err = params(&fx.work, &["close", "--linear", "--land"]).unwrap_err();
        assert!(err.contains("a bare --land lands on the TARGET"), "{err}");
        let err = params(&fx.work, &["close", "--squash", "-s", "w", "--body", "b"]).unwrap_err();
        assert!(err.contains("-s b"), "{err}");

        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        let err = run(&fx.work, &["close", "--linear"]).unwrap_err();
        assert!(
            err.contains("no opening") && err.contains("cycle close --squash"),
            "{err}"
        );

        // One commit, the opening: the closing is its own commit above it.
        commit(&fx.work, &[]).expect("the opening");
        let opening = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        fs::write(fx.work.join("more.txt"), "more\n").expect("write");
        run(&fx.work, &["close", "--linear", "--dry-run"]).expect("a dry run");
        assert_eq!(
            title_of(&fx.work, "@-"),
            "feat: a cycle (opening)",
            "nothing made"
        );
        // The ladder check refuses a closing over an unmade work rung, so
        // this plan's ladder is the bookends alone.
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        let bookends = todo.replace("##### feat: one rung\n\nIts intent.\n\n", "");
        fs::write(fx.work.join("TODO.md"), bookends).expect("write");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        assert_eq!(
            above_main(&fx.work),
            ["feat: a cycle (opening)", "feat: a cycle (closing)"],
            "the opening kept, the closing its own commit"
        );
        assert_eq!(parents(&fx.work, "@-"), [opening]);
    }

    /// `cycle close --squash` makes a ladder one commit: the rungs squashed into
    /// the opening, whose change id is kept, under the bare title, the
    /// record closed in it, and the agent side re-pointed, each agent
    /// commit naming the one work commit and it naming every one.
    #[test]
    fn a_ladder_squashes_into_one_commit() {
        let fx = planned("cycle-squash");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        let opening = jj_ok(
            &fx.work,
            &[
                "log",
                "-r",
                "@--",
                "--no-graph",
                "-T",
                "change_id.short(12)",
            ],
        );
        let agents: Vec<String> = ["@--", "@-"]
            .iter()
            .flat_map(|rev| crate::desc_helpers::extract_ochids(&description(&fx.work, rev)))
            .collect();
        assert_eq!(agents.len(), 2, "{agents:?}");

        run(
            &fx.work,
            &[
                "close",
                "--squash",
                "--body",
                "Why.\n\nSolution: how.",
                "--dry-run",
            ],
        )
        .expect("a dry run");
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung", "nothing made");

        run(
            &fx.work,
            &["close", "--squash", "--body", "Why.\n\nSolution: how."],
        )
        .expect("squashed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "change_id.short(12)"]
            ),
            opening,
            "the opening's change id is kept"
        );
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with("feat: a cycle\n\nWhy.\n\nSolution: how.\n"),
            "{desc}"
        );
        assert_eq!(crate::desc_helpers::extract_ochids(&desc), agents, "{desc}");
        for agent in &agents {
            let named = crate::desc_helpers::extract_ochids(&description(&fx.bot, agent));
            assert_eq!(named, [opening.as_str()], "{agent} re-pointed");
        }
        let todo = file_at(&fx.work, "@-", "TODO.md");
        assert!(
            todo.contains("_No cycle currently in progress._") && !todo.contains("#### Rungs"),
            "{todo}"
        );
        assert!(file_at(&fx.work, "@-", "zTOC.md").contains("- 0 (done) feat: a cycle"));
        assert!(
            fx.work.join("work.txt").is_file(),
            "the rung's work is in it"
        );
    }

    /// `close --squash` on a cycle closed and not landed converts it: the
    /// trapezoid's closing squashed in with the rung, the opening's change
    /// id kept, every agent commit re-pointed to it, the closing's among
    /// them, and the closed record a single-step's. A target that moved
    /// since is refused, nothing rewritten.
    #[test]
    fn a_closed_draft_squashes_into_one_commit() {
        let fx = planned("cycle-squash-closed");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        run(&fx.work, &["close", "main"]).expect("closed as a trapezoid");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        let opening = jj_ok(
            &fx.work,
            &[
                "log",
                "-r",
                "roots(main..@-)",
                "--no-graph",
                "-T",
                "change_id.short(12)",
            ],
        );
        let agents: Vec<String> = jj_ok(
            &fx.work,
            &[
                "log",
                "-r",
                "main..@-",
                "--no-graph",
                "-T",
                "commit_id ++ \"\\n\"",
            ],
        )
        .lines()
        .flat_map(|cid| crate::desc_helpers::extract_ochids(&description(&fx.work, cid)))
        .collect();
        assert_eq!(
            agents.len(),
            3,
            "the opening's, the rung's, the closing's: {agents:?}"
        );

        run(
            &fx.work,
            &["close", "--squash", "--body", "Why.\n\nHow.", "--dry-run"],
        )
        .expect("a dry run");
        assert_eq!(
            title_of(&fx.work, "@-"),
            "feat: a cycle (closing)",
            "nothing made"
        );

        run(&fx.work, &["close", "--squash", "--body", "Why.\n\nHow."]).expect("converted");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(parents(&fx.work, "@-").len(), 1, "no merge left");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "change_id.short(12)"]
            ),
            opening,
            "the opening's change id is kept"
        );
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with("feat: a cycle\n\nWhy.\n\nHow.\n"),
            "{desc}"
        );
        let mut named = crate::desc_helpers::extract_ochids(&desc);
        named.sort();
        let mut expected = agents.clone();
        expected.sort();
        assert_eq!(named, expected, "{desc}");
        for agent in &agents {
            let points = crate::desc_helpers::extract_ochids(&description(&fx.bot, agent));
            assert_eq!(points, [opening.as_str()], "{agent} re-pointed");
        }
        let todo = file_at(&fx.work, "@-", "TODO.md");
        assert!(
            todo.contains("### feat: a cycle") && !todo.contains("#### Rungs"),
            "{todo}"
        );
        let ladder = file_at(&fx.work, "@-", "zTOC.md");
        assert!(ladder.contains("- 0 (done) feat: a cycle\n"), "{ladder}");
        assert!(!ladder.contains("opening"), "{ladder}");
        assert_eq!(
            jj_ok(
                &fx.work,
                &[
                    "log",
                    "-r",
                    "feat-a-cycle",
                    "--no-graph",
                    "-T",
                    "change_id.short(12)"
                ]
            ),
            opening,
            "the bookmark is on the one commit"
        );
        assert!(jj::is_empty(&fx.work, "@").expect("@"), "@ empty on it");
    }

    /// A trapezoid whose target moved after the cycle opened is not
    /// converted, the one commit then a tree no rung validated.
    #[test]
    fn a_closed_draft_on_a_moved_target_is_not_converted() {
        let fx = planned("cycle-squash-moved");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        jj_ok(&fx.work, &["new", "main", "-m", "moved"]);
        fs::write(fx.work.join("moved.txt"), "moved\n").expect("write");
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@"]);
        jj_ok(&fx.work, &["new", "feat-a-cycle"]);
        run(&fx.work, &["close", "main"]).expect("closed onto the moved main");
        let closing = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        let err = run(&fx.work, &["close", "--squash", "--body", "b"]).unwrap_err();
        assert!(err.contains("moved after the cycle opened"), "{err}");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "commit_id"]
            ),
            closing,
            "nothing rewritten"
        );
    }

    /// Every commit id in `repo`, sorted, so a test sees one made or
    /// rewritten.
    fn all_commits(repo: &Path) -> Vec<String> {
        let mut ids: Vec<String> = jj_ok(
            repo,
            &[
                "log",
                "-r",
                "all()",
                "--no-graph",
                "-T",
                "commit_id ++ \"\\n\"",
            ],
        )
        .lines()
        .map(String::from)
        .collect();
        ids.sort();
        ids
    }

    /// The local bookmarks of `repo` and where each is, so a test sees
    /// one moved.
    fn bookmark_list(repo: &Path) -> String {
        jj_ok(repo, &["bookmark", "list", "--all"])
    }

    /// `cycle ff` moves the target to the closing and deletes the
    /// cycle's bookmark locally, and nothing else: no commit made or
    /// rewritten in either repo, the agent repo's bookmarks, `@`, and
    /// origin as they were, for a trapezoid, a linear closing, and a
    /// squashed cycle. A dry run moves nothing.
    #[test]
    fn ff_moves_the_target_and_deletes_the_bookmark_alone() {
        for (tag, close) in [
            ("cycle-ff-trapezoid", vec!["close", "main"]),
            ("cycle-ff-linear", vec!["close", "--linear"]),
            (
                "cycle-ff-squash",
                vec!["close", "--squash", "--body", "Why."],
            ),
        ] {
            let fx = laddered(tag);
            run(&fx.work, &close).expect("closed");
            let closing = cid(&fx.work, "feat-a-cycle");
            let (work, agent) = (all_commits(&fx.work), all_commits(&fx.bot));
            let agent_bookmarks = bookmark_list(&fx.bot);
            let (at, origin) = (cid(&fx.work, "@"), cid(&fx.work, "main@origin"));

            run(&fx.work, &["ff", "main", "--dry-run"]).expect("a dry run");
            assert_ne!(
                cid(&fx.work, "main"),
                closing,
                "{tag}: a dry run moves nothing"
            );
            assert!(
                jj::local_bookmark_exists(&fx.work, "feat-a-cycle").expect("bookmarks"),
                "{tag}: and deletes nothing"
            );

            run(&fx.work, &["ff", "main"]).expect("fast-forwarded");
            assert_eq!(cid(&fx.work, "main"), closing, "{tag}: main at the closing");
            assert!(
                !jj::local_bookmark_exists(&fx.work, "feat-a-cycle").expect("bookmarks"),
                "{tag}: the cycle's bookmark deleted"
            );
            assert_eq!(all_commits(&fx.work), work, "{tag}: no work commit made");
            assert_eq!(all_commits(&fx.bot), agent, "{tag}: no agent commit made");
            assert_eq!(
                bookmark_list(&fx.bot),
                agent_bookmarks,
                "{tag}: agent unmoved"
            );
            assert_eq!(cid(&fx.work, "@"), at, "{tag}: @ left where it was");
            assert_eq!(
                cid(&fx.work, "main@origin"),
                origin,
                "{tag}: nothing pushed"
            );
        }
    }

    /// `cycle ff` is of a closing: a cycle in progress is refused, and it
    /// takes no flag for another step.
    #[test]
    fn ff_is_of_a_closed_cycle_and_takes_no_step_flag() {
        let fx = laddered("cycle-ff-in-progress");
        let main = cid(&fx.work, "main");
        let err = run(&fx.work, &["ff", "main"]).unwrap_err();
        assert!(
            err.contains("in progress") && err.contains("cycle close main"),
            "{err}"
        );
        assert_eq!(cid(&fx.work, "main"), main, "nothing moved");
        let err = params(&fx.work, &["ff", "main", "--push"]).unwrap_err();
        assert!(err.contains("--push"), "{err}");
    }

    /// A target that moved after the cycle forked is refused before
    /// anything moves, naming the closing made again, since a
    /// fast-forward makes no commit.
    #[test]
    fn ff_refuses_a_target_that_moved() {
        let fx = laddered("cycle-ff-moved");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        let closing = cid(&fx.work, "feat-a-cycle");
        jj_ok(&fx.work, &["new", "main", "-m", "elsewhere"]);
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@"]);
        let main = cid(&fx.work, "main");
        let err = run(&fx.work, &["ff", "main", "--bookmark", "feat-a-cycle"]).unwrap_err();
        assert!(
            err.contains("moved") && err.contains("cycle close main"),
            "{err}"
        );
        assert!(!err.contains("--merge"), "no merge is offered: {err}");
        assert_eq!(cid(&fx.work, "main"), main, "the target not moved");
        assert_eq!(cid(&fx.work, "feat-a-cycle"), closing, "the bookmark kept");
    }

    /// An agent main behind the closing's partner is refused, naming the
    /// fix, and neither it nor the work target is moved.
    #[test]
    fn ff_refuses_an_agent_main_behind_the_partner() {
        let fx = laddered("cycle-ff-agent-behind");
        run(&fx.work, &["close", "main"]).expect("closed");
        jj_ok(
            &fx.bot,
            &[
                "bookmark",
                "set",
                "main",
                "-r",
                "main-",
                "--allow-backwards",
            ],
        );
        let (main, agent_main) = (cid(&fx.work, "main"), cid(&fx.bot, "main"));
        let err = run(&fx.work, &["ff", "main"]).unwrap_err();
        assert!(
            err.contains("agent main") && err.contains("bookmark move -s a"),
            "{err}"
        );
        assert_eq!(cid(&fx.work, "main"), main, "the target not moved");
        assert_eq!(cid(&fx.bot, "main"), agent_main, "the agent main not moved");
    }

    /// With a rev given, `cycle ff` moves the target to it and deletes
    /// the bookmark on it, no cycle needed.
    #[test]
    fn ff_moves_the_target_to_a_rev_given() {
        let fx = laddered("cycle-ff-rev");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        let rung = cid(&fx.work, "feat-a-cycle-");
        run(&fx.work, &["ff", "main", "feat-a-cycle-"]).expect("fast-forwarded");
        assert_eq!(cid(&fx.work, "main"), rung, "main at the rev");
        assert!(
            jj::local_bookmark_exists(&fx.work, "feat-a-cycle").expect("bookmarks"),
            "the bookmark above the rev kept, none being on it"
        );
    }

    /// A Land made here whose publish was not made, as a push that
    /// failed leaves it, the target ahead of origin and the cycle's
    /// bookmark still on it, is finished by `cycle land --push` again:
    /// the bookmark deleted and the target published, where it used to be
    /// refused as a target with commits not yet published.
    #[test]
    fn a_land_whose_push_failed_is_finished_by_a_rerun() {
        let fx = planned("cycle-land-rerun");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        run(&fx.work, &["close", "main"]).expect("closed");
        let opening = cid(&fx.work, "feat-a-cycle.opening");
        run(&fx.work, &["land", "main"]).expect("landed here");
        jj_ok(&fx.work, &["bookmark", "set", "feat-a-cycle", "-r", "main"]);
        jj_ok(
            &fx.work,
            &["bookmark", "set", "feat-a-cycle.opening", "-r", &opening],
        );
        let landed = jj_ok(
            &fx.work,
            &["log", "-r", "main", "--no-graph", "-T", "commit_id"],
        );
        assert_ne!(
            jj_ok(
                &fx.work,
                &["log", "-r", "main@origin", "--no-graph", "-T", "commit_id"]
            ),
            landed,
            "not published yet"
        );

        run(&fx.work, &["land", "main", "--push"]).expect("finished");
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "main@origin", "--no-graph", "-T", "commit_id"]
            ),
            landed,
            "the target is published"
        );
        assert!(
            !jj::local_bookmark_exists(&fx.work, "feat-a-cycle").expect("bookmarks"),
            "the cycle's bookmark is deleted"
        );
        assert!(
            !jj::local_bookmark_exists(&fx.work, "feat-a-cycle.opening").expect("bookmarks"),
            "and the one on its opening"
        );
        run(&fx.work, &["land", "main", "--push"]).unwrap_err();
    }

    /// A second cycle lands on a target the first's Land left ahead of
    /// origin, with no push between, origin unmoved, and one `cycle
    /// push` then publishes both, a fast-forward.
    #[test]
    fn a_second_land_stacks_on_one_not_yet_published() {
        let fx = planned("cycle-land-stacked");
        let published = cid(&fx.work, "main@origin");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        run(&fx.work, &["close", "main"]).expect("closed");
        run(&fx.work, &["land", "main"]).expect("the first landed here");
        let first = cid(&fx.work, "main");
        assert_ne!(first, published, "the first not published");

        run(&fx.work, &["plan", "start", "--title", "feat: b cycle"]).expect("the second opened");
        commit(&fx.work, &[]).expect("the second's opening");
        run(&fx.work, &["close", "--linear"]).expect("the second closed");
        let second = cid(&fx.work, "@-");
        run(&fx.work, &["land", "main"]).expect("the second landed on a main ahead of origin");
        assert_eq!(
            cid(&fx.work, "main"),
            second,
            "main at the second's closing"
        );
        assert_eq!(cid(&fx.work, "main@origin"), published, "origin unmoved");
        assert!(
            jj::matches(&fx.work, &format!("{first} & ::{second}")).expect("revset"),
            "the second on top of the first"
        );

        run(&fx.work, &["push", "-s", "b"]).expect("one push publishes both");
        assert_eq!(
            cid(&fx.work, "main@origin"),
            second,
            "origin fast-forwarded"
        );
    }

    /// An agent commit `main@origin` reaches is rewritten only with
    /// `--force`, nothing rewritten without it. `--yes`, which answers a
    /// question, does not get past the refusal.
    #[test]
    fn squash_rewrites_a_published_agent_commit_only_with_force() {
        let fx = planned("cycle-squash-force");
        commit(&fx.work, &[]).expect("the opening");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        commit(&fx.work, &["--title", "feat: one rung", "--body", "b"]).expect("the rung");
        run(&fx.work, &["push", "-s", "b"]).expect("the draft pushed");
        let body = ["close", "--squash", "--body", "Why.\n\nSolution: how."];
        let answered = [&body[..], &["--push", "--yes"]].concat();
        for args in [&body[..], &answered[..]] {
            let err = run(&fx.work, args).unwrap_err();
            assert!(
                err.contains("main@origin") && err.contains("--force"),
                "{args:?}: {err}"
            );
        }
        assert_eq!(
            title_of(&fx.work, "@-"),
            "feat: one rung",
            "nothing rewritten"
        );
        let forced = [&body[..], &["--force"]].concat();
        run(&fx.work, &forced).expect("squashed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
    }

    /// `rung squash` folds a fix into the current rung's review commit,
    /// the pair's two halves, the rung kept current, and refuses, with
    /// nothing changed, a rung with no review commit, an `@-` that is
    /// not it, and a rung pushed.
    #[test]
    fn rung_squash_folds_a_fix_into_the_review_commit() {
        let fx = planned("cycle-rung-squash");
        commit(&fx.work, &[]).expect("the opening");
        rung(&fx.work, &["next"]).expect("the rung started");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("no review commit yet") && err.contains("rung commit"),
            "{err}"
        );

        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("the review commit");
        let (work_at, agent_at) = (
            crate::test_helpers::chid(&fx.work, "@-"),
            crate::test_helpers::chid(&fx.bot, "@-"),
        );
        fs::write(fx.work.join("work.txt"), "work, fixed\n").expect("write");
        fs::write(fx.bot.join("journal.txt"), "the review\n").expect("write");
        rung(&fx.work, &["squash", "-s", "b"]).expect("folded");
        assert_eq!(file_at(&fx.work, "@-", "work.txt"), "work, fixed");
        assert_eq!(file_at(&fx.bot, "@-", "journal.txt"), "the review");
        assert_eq!(
            (
                crate::test_helpers::chid(&fx.work, "@-"),
                crate::test_helpers::chid(&fx.bot, "@-")
            ),
            (work_at, agent_at),
            "both change ids kept, so the trailers hold"
        );
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung");
        assert_eq!(
            ladder_lines(&fx.work)[1],
            "- 1 (current) [feat: one rung](TODO.md#feat-one-rung)",
            "the rung stays current while it is reviewed"
        );

        jj_ok(&fx.work, &["commit", "-m", "wip: by hand"]);
        fs::write(fx.work.join("work.txt"), "work, again\n").expect("write");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("not on the work @ or @-") && err.contains("bookmark move"),
            "{err}"
        );
        assert_eq!(title_of(&fx.work, "@-"), "wip: by hand", "nothing folded");
        jj_ok(&fx.work, &["abandon", "@-"]);

        run(&fx.work, &["push", "-s", "b"]).expect("approved, the draft pushed");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("on origin") && err.contains("approved and pushed"),
            "{err}"
        );
        assert_eq!(file_at(&fx.work, "@-", "work.txt"), "work, fixed");
    }

    /// `rung squash` on a closed draft folds into its closing, a rung as
    /// the opening is, the pair's two halves and their change ids kept,
    /// and refuses, nothing changed, an `@-` that is not the closing, a
    /// closing pushed, and a cycle landed.
    #[test]
    fn rung_squash_folds_into_a_closed_drafts_closing() {
        let fx = planned("cycle-rung-squash-closed");
        commit(&fx.work, &[]).expect("the opening");
        rung(&fx.work, &["next"]).expect("the rung started");
        fs::write(fx.work.join("work.txt"), "work\n").expect("write");
        rung(&fx.work, &["commit", "-s", "b", "--body", "b"]).expect("the rung");
        run(&fx.work, &["close", "main"]).expect("closed as a trapezoid");
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        let (work_at, agent_at) = (
            crate::test_helpers::chid(&fx.work, "@-"),
            crate::test_helpers::chid(&fx.bot, "@-"),
        );

        fs::write(
            fx.work.join("closing.txt"),
            "a fix the closing's review found\n",
        )
        .expect("write");
        fs::write(fx.bot.join("journal.txt"), "the closing's review\n").expect("write");
        rung(&fx.work, &["squash", "-s", "b"]).expect("folded into the closing");
        assert_eq!(
            file_at(&fx.work, "@-", "closing.txt"),
            "a fix the closing's review found"
        );
        assert_eq!(
            file_at(&fx.bot, "@-", "journal.txt"),
            "the closing's review"
        );
        assert_eq!(
            (
                crate::test_helpers::chid(&fx.work, "@-"),
                crate::test_helpers::chid(&fx.bot, "@-")
            ),
            (work_at, agent_at),
            "both change ids kept, so the trailers hold"
        );
        assert_eq!(title_of(&fx.work, "@-"), "feat: a cycle (closing)");
        assert_eq!(parents(&fx.work, "@-").len(), 2, "still a trapezoid");

        jj_ok(&fx.work, &["commit", "-m", "wip: by hand"]);
        fs::write(fx.work.join("closing.txt"), "again\n").expect("write");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("'wip: by hand'") && err.contains("not the closing"),
            "{err}"
        );
        assert_eq!(title_of(&fx.work, "@-"), "wip: by hand", "nothing folded");
        jj_ok(&fx.work, &["abandon", "@-"]);
        jj_ok(&fx.work, &["restore"]);

        run(&fx.work, &["push", "-s", "b"]).expect("the closed draft pushed");
        fs::write(fx.work.join("closing.txt"), "after the push\n").expect("write");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("on origin") && err.contains("vc squash"),
            "{err}"
        );
        jj_ok(&fx.work, &["restore"]);

        run(&fx.work, &["land", "main"]).expect("landed here");
        fs::write(fx.work.join("closing.txt"), "after the land\n").expect("write");
        let err = rung(&fx.work, &["squash", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("landed") && err.contains("next opening"),
            "{err}"
        );
        assert_eq!(
            file_at(&fx.work, "@-", "closing.txt"),
            "a fix the closing's review found",
            "the landed closing untouched"
        );
    }

    /// `cycle push` publishes what the cycle's state calls for: the
    /// draft's bookmark, then the target it landed on here with the
    /// draft's bookmark deleted on origin, then nothing.
    #[test]
    fn push_publishes_what_the_state_calls_for() {
        let fx = planned("cycle-push-stage");
        let on_origin = |name: &str| {
            jj::remote_bookmark_targets(&fx.work, "origin")
                .expect("remote")
                .contains_key(name)
        };
        params(&fx.work, &["push"]).expect("-s b, the default");
        let err = params(&fx.work, &["push", "-s", "w"]).unwrap_err();
        assert!(err.contains("-s b"), "{err}");
        let err = params(&fx.work, &["push", "-s", "b", "--title", "t"]).unwrap_err();
        assert!(err.contains("unexpected argument '--title'"), "{err}");

        commit(&fx.work, &[]).expect("the opening");
        run(&fx.work, &["push", "-s", "b"]).expect("the draft pushed");
        assert!(on_origin("feat-a-cycle"), "the draft's bookmark");
        assert_eq!(
            cid(&fx.work, "feat-a-cycle.opening@origin"),
            cid(&fx.work, "feat-a-cycle.opening"),
            "and the one on its opening"
        );

        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace("##### feat: one rung\n\nIts intent.\n\n", ""),
        )
        .expect("write");
        run(&fx.work, &["close", "--linear"]).expect("closed");
        run(&fx.work, &["push", "-s", "b"]).expect("the closed draft pushed");
        run(&fx.work, &["land", "main"]).expect("landed here");
        assert_ne!(
            cid(&fx.work, "main"),
            cid(&fx.work, "main@origin"),
            "not yet published"
        );
        assert!(
            on_origin("feat-a-cycle"),
            "the draft's bookmark still on origin"
        );

        run(&fx.work, &["push", "-s", "b"]).expect("the target published");
        assert_eq!(cid(&fx.work, "main"), cid(&fx.work, "main@origin"));
        assert!(
            !on_origin("feat-a-cycle"),
            "the draft's bookmark deleted on origin"
        );
        assert!(
            !on_origin("feat-a-cycle.opening"),
            "and the one on its opening"
        );
        run(&fx.work, &["push", "-s", "b"]).expect("nothing left, no error");

        // A delete that failed between the two leaves the opening's.
        jj_ok(
            &fx.work,
            &["git", "push", "--named", "feat-a-cycle.opening=main"],
        );
        jj_ok(&fx.work, &["bookmark", "forget", "feat-a-cycle.opening"]);
        jj_ok(&fx.work, &["git", "fetch"]);
        assert!(on_origin("feat-a-cycle.opening"), "left there");
        run(&fx.work, &["push", "-s", "b"]).expect("the one left deleted");
        assert!(!on_origin("feat-a-cycle.opening"), "deleted");
    }

    /// A rung's draft push that would be forced, a pushed rung squashed
    /// into, is asked about rather than refused: without a terminal it
    /// is an error naming `--yes`, origin keeping what it had, and the
    /// next rung's `--push --yes` rewrites the cycle's bookmark.
    #[test]
    fn a_forced_draft_push_is_asked_about() {
        let fx = planned("cycle-push-forced");
        let todo = fs::read_to_string(fx.work.join("TODO.md")).unwrap();
        fs::write(
            fx.work.join("TODO.md"),
            todo.replace(
                "##### feat: a cycle (closing)",
                "##### feat: two\n\nIts intent.\n\n##### feat: three\n\nIts intent.\n\n\
                 ##### feat: a cycle (closing)",
            ),
        )
        .expect("write");
        commit(&fx.work, &["--push"]).expect("the opening, pushed");
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        commit(
            &fx.work,
            &["--title", "feat: one rung", "--body", "b", "--push"],
        )
        .expect("a rung, pushed");
        let pushed = cid(&fx.work, "feat-a-cycle@origin");
        assert_eq!(pushed, cid(&fx.work, "@-"), "the draft is on origin");

        fs::write(fx.work.join("one.txt"), "one, fixed\n").expect("write");
        jj_ok(&fx.work, &["squash"]);
        assert_ne!(cid(&fx.work, "@-"), pushed, "the pushed rung rewritten");

        fs::write(fx.work.join("two.txt"), "two\n").expect("write");
        let err = commit(&fx.work, &["--title", "feat: two", "--body", "b", "--push"]).unwrap_err();
        assert!(
            err.contains("would be forced") && err.contains("--yes"),
            "asked, and with no terminal an error naming --yes: {err}"
        );
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            pushed,
            "origin kept it"
        );

        fs::write(fx.work.join("three.txt"), "three\n").expect("write");
        commit(
            &fx.work,
            &["--title", "feat: three", "--body", "b", "--push", "--yes"],
        )
        .expect("--yes rewrites it");
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            cid(&fx.work, "@-"),
            "the cycle's bookmark rewritten on origin"
        );
    }

    /// `cycle push` asks before a draft push that would be forced, a
    /// pushed rung squashed into, so without a terminal it is refused
    /// naming `--yes`, and `--yes` sends it. Its checks send nothing, and
    /// an agent push that fails after the work-repo's says what went and
    /// what was left, with the command that sends the rest.
    #[test]
    fn cycle_push_checks_first_and_says_what_it_left() {
        let fx = planned("cycle-push-yes");
        commit(&fx.work, &["--push"]).expect("the opening, pushed");
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        commit(
            &fx.work,
            &["--title", "feat: one rung", "--body", "b", "--push"],
        )
        .expect("a rung, pushed");
        let pushed = cid(&fx.work, "feat-a-cycle@origin");
        fs::write(fx.work.join("one.txt"), "one, fixed\n").expect("write");
        jj_ok(&fx.work, &["squash"]);

        let err = run(&fx.work, &["push", "-s", "b"]).unwrap_err();
        assert!(
            err.contains("would be forced") && err.contains("`vc cycle push -s b --yes` pushes it"),
            "{err}"
        );
        assert_eq!(cid(&fx.work, "feat-a-cycle@origin"), pushed, "nothing sent");

        let Ok(CycleParams::Push(p)) = params(&fx.work, &["push", "-s", "b", "--yes"]) else {
            panic!("cycle push --yes parses");
        };
        push_check(&test_ctx(), &p).expect("checked, answered by --yes");
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            pushed,
            "the check sends nothing"
        );

        // An agent commit to send, and its remote gone after the check.
        fs::write(fx.bot.join("session.txt"), "lines\n").expect("write");
        jj_ok(&fx.bot, &["commit", "-m", "session"]);
        jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
        let plan = push_check(&test_ctx(), &p).expect("checked again");
        let url = jj_ok(&fx.bot, &["git", "remote", "list"]);
        let url = url
            .split_whitespace()
            .nth(1)
            .expect("origin's url")
            .to_string();
        jj_ok(
            &fx.bot,
            &["git", "remote", "set-url", "origin", "/no/such/remote.git"],
        );
        let err = push_run(&mut test_ctx(), &p, &plan)
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("'feat-a-cycle' is pushed and the agent 'main' is not")
                && err.contains("`vc push -s a main` pushes it"),
            "{err}"
        );
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            cid(&fx.work, "feat-a-cycle"),
            "the work-repo's went"
        );

        jj_ok(&fx.bot, &["git", "remote", "set-url", "origin", &url]);
        run(&fx.work, &["push", "-s", "b"]).expect("the rest sent, nothing forced now");
        assert_eq!(cid(&fx.bot, "main@origin"), cid(&fx.bot, "main"));
    }

    /// `cycle close --push` asks before a forced draft push, and `--yes`
    /// answers in every shape. Where nothing asks, `--yes` is refused.
    #[test]
    fn close_takes_yes_for_a_forced_draft_push() {
        let fx = planned("cycle-close-yes");
        commit(&fx.work, &["--push"]).expect("the opening, pushed");
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        commit(
            &fx.work,
            &["--title", "feat: one rung", "--body", "b", "--push"],
        )
        .expect("a rung, pushed");
        let pushed = cid(&fx.work, "feat-a-cycle@origin");
        fs::write(fx.work.join("one.txt"), "one, fixed\n").expect("write");
        jj_ok(&fx.work, &["squash"]);

        for args in [
            &["close", "main", "--yes"][..],
            &["close", "main", "--land", "--push", "--yes"],
        ] {
            let err = run(&fx.work, args).unwrap_err();
            assert!(err.contains("it takes --push, and no --land"), "{err}");
        }
        let before = (cid(&fx.work, "@-"), cid(&fx.bot, "@-"));
        let close = ["close", "main", "--push"];
        let err = run(&fx.work, &close).unwrap_err();
        assert!(
            err.contains("would be forced") && err.contains("--yes"),
            "{err}"
        );
        assert_eq!(cid(&fx.work, "feat-a-cycle@origin"), pushed, "nothing sent");
        assert_eq!(
            before,
            (cid(&fx.work, "@-"), cid(&fx.bot, "@-")),
            "no closing is made in either repo"
        );

        // A push that fails leaves the closing in both repos, and `cycle
        // push` sends it.
        let url = |repo: &Path| {
            let list = jj_ok(repo, &["git", "remote", "list"]);
            list.split_whitespace().nth(1).expect("a url").to_string()
        };
        let good = url(&fx.work);
        let set_url = |u: &str| jj_ok(&fx.work, &["git", "remote", "set-url", "origin", u]);
        set_url("/no/such/remote.git");
        let err = run(&fx.work, &[&close[..], &["--yes"]].concat()).unwrap_err();
        assert!(
            err.contains("the cycle is closed all the same")
                && err.contains("`vc cycle push -s b` sends it"),
            "{err}"
        );
        for repo in [&fx.work, &fx.bot] {
            assert_eq!(title_of(repo, "@-"), "feat: a cycle (closing)");
        }
        assert_eq!(cid(&fx.bot, "main"), cid(&fx.bot, "@-"), "the agent main");
        set_url(&good);
        run(&fx.work, &["push", "-s", "b", "--yes"]).expect("sent");
        assert_eq!(
            cid(&fx.work, "feat-a-cycle@origin"),
            cid(&fx.work, "feat-a-cycle"),
            "the closing is on origin"
        );
    }

    /// A closing that fails after the agent commit is made is undone in both
    /// repos, and the agent repo's files keep every line.
    #[test]
    fn a_failed_closing_is_undone_in_both_repos() {
        let fx = laddered("cycle-close-fails");
        let session = fx.bot.join("session.jsonl");
        fs::write(&session, "one\ntwo\n").expect("write");
        let before = (
            cid(&fx.work, "@-"),
            cid(&fx.bot, "@-"),
            cid(&fx.bot, "main"),
        );
        // The agent half is made first. The work repo's half then moves
        // git's HEAD, which is locked, as another git may lock it.
        let lock = fx.work.join(".git/HEAD.lock");
        fs::write(&lock, "").expect("locked");
        let made = run(&fx.work, &["close", "--linear"]);
        fs::remove_file(&lock).expect("unlocked");
        let err = made.expect_err("the work half cannot be made");
        assert!(err.contains("HEAD"), "{err}");
        let ops = jj_ok(
            &fx.bot,
            &[
                "op",
                "log",
                "--no-graph",
                "-n",
                "4",
                "-T",
                "description ++ '\n'",
            ],
        );
        assert!(
            ops.contains("restore to operation") && ops.contains("commit "),
            "the agent half was made and undone: {ops}"
        );
        assert_eq!(
            before,
            (
                cid(&fx.work, "@-"),
                cid(&fx.bot, "@-"),
                cid(&fx.bot, "main")
            )
        );
        assert_eq!(fs::read_to_string(&session).expect("read"), "one\ntwo\n");
        run(&fx.work, &["close", "--linear"]).expect("closed by the next try");
        for repo in [&fx.work, &fx.bot] {
            assert_eq!(title_of(repo, "@-"), "feat: a cycle (closing)");
        }
    }

    /// `cycle close --squash` needs the one commit's body, or the pointer, and
    /// a ladder's closing has its own.
    #[test]
    fn squash_needs_a_body() {
        let fx = laddered("cycle-close-lacks");
        params(&fx.work, &["close", "--linear"]).expect("a ladder's closing has a body");
        let before = above_main(&fx.work);
        for stage in [&["close", "--squash"][..], &["squash"][..]] {
            let err = run(&fx.work, stage).unwrap_err();
            assert!(
                err.contains("--body") && err.contains("--default-body"),
                "{stage:?}: {err}"
            );
        }
        assert_eq!(above_main(&fx.work), before, "nothing is squashed");
        params(&fx.work, &["close", "--squash", "--default-body"]).expect("the pointer");
        let err = params(
            &fx.work,
            &["close", "--squash", "--body", "b", "--default-body"],
        )
        .unwrap_err();
        assert!(err.contains("cannot be used with"), "{err}");
    }

    /// Run `vc cycle <args>` at a terminal, whose editor is the shell
    /// command `script`, `$1` the file it edits.
    fn run_at_terminal(repo: &Path, args: &[&str], script: &str) -> Result<(), String> {
        let mut ctx = test_ctx();
        ctx.stdin_is_tty = true;
        let words = ["sh", "-c", script, "sh"];
        ctx.editor = Some(crate::editor::Editor::from_words(&words).expect("an editor"));
        cycle(&mut ctx, &params(repo, args)?).map_err(|e| e.to_string())
    }

    /// The help of each stage ends with where to read more.
    #[test]
    fn each_stages_help_links_to_more() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let noun = cli.find_subcommand("cycle").expect("cycle");
        let plan = noun.find_subcommand("plan").expect("plan");
        for cmd in noun.get_subcommands().chain(plan.get_subcommands()) {
            let more = cmd.get_after_help().map(|h| h.to_string());
            assert_eq!(more.as_deref(), Some(MORE), "{}", cmd.get_name());
        }
    }

    /// The help of `cycle` and of each stage is in short parts: a paragraph
    /// or an item of a list is four lines at most, and a line is 75 columns.
    #[test]
    fn each_stages_help_is_in_short_parts() {
        use clap::CommandFactory;
        let cli = Cli::command();
        let noun = cli.find_subcommand("cycle").expect("cycle");
        let plan = noun.find_subcommand("plan").expect("plan");
        let all = std::iter::once(noun).chain(noun.get_subcommands());
        for cmd in all.chain(plan.get_subcommands()) {
            let name = cmd.get_name();
            let help = cmd.get_long_about().expect("a long help").to_string();
            let mut part = 0;
            for line in help.lines() {
                assert!(line.len() <= 75, "{name}: over 75 columns: {line}");
                part = match line.trim_start() {
                    "" => 0,
                    l if l.starts_with("- ") || l.starts_with("vc ") => 1,
                    _ => part + 1,
                };
                assert!(part <= 4, "{name}: a part over four lines, at: {line}");
            }
        }
    }

    /// With no body a squash opens the editor on the rungs' bodies, each
    /// under its title, in a ladder and in a closed cycle alike. An emptied
    /// text, one with a new title, and one with no body change nothing.
    #[test]
    fn a_squash_asks_for_its_text() {
        for closed in [false, true] {
            let fx = two_rungs(&format!("squash-asks-{closed}"));
            if closed {
                run(&fx.work, &["close", "main"]).expect("closed");
            }
            let seen = fx.base.join("seen");
            let look = format!("cp \"$1\" '{}'; ", seen.display());
            let squash = |script: &str| {
                run_at_terminal(
                    &fx.work,
                    &["close", "--squash", "--force"],
                    &format!("{look}{script}"),
                )
            };
            let before = above_main(&fx.work);
            squash(": >\"$1\"").expect("emptied");
            let offered = fs::read_to_string(&seen).expect("seen");
            assert!(
                offered.starts_with(
                    "feat: a cycle\n\nfeat: one rung\n\nFirst.\n\nfeat: one rung more\n\nAs feat: \
                     one rung did.\n\nJJ: "
                ),
                "{offered}"
            );
            for (script, says) in [
                ("printf 'feat: b\\n\\nWhy.\\n' >\"$1\"", "does not rename"),
                ("printf 'feat: a cycle\\n' >\"$1\"", "no body"),
            ] {
                let err = squash(script).unwrap_err();
                let (why, file) = kept(&err);
                assert!(why.contains(says), "{why}");
                fs::remove_file(file).expect("ours");
            }
            assert_eq!(above_main(&fx.work), before, "nothing is squashed");

            squash("printf 'feat: a cycle\\n\\nAsked.\\n' >\"$1\"").expect("squashed");
            assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
            let desc = description(&fx.work, "@-");
            let text = "feat: a cycle\n\nAsked.\n\nSee details in TODO.md:\n### feat: a cycle\n\n";
            assert!(desc.starts_with(text), "{desc}");
        }
    }

    /// One rung's body is offered as it is, and saved unchanged it is the
    /// commit's. A one-off asks too, unless its work `@` has a body, and
    /// what refuses any closing refuses before the editor opens.
    #[test]
    fn a_squash_of_one_rung_or_none_asks_too() {
        let fx = laddered("squash-asks-one");
        run_at_terminal(&fx.work, &["squash"], "true").expect("squashed");
        let desc = description(&fx.work, "@-");
        assert!(
            desc.starts_with("feat: a cycle\n\nb\n\nSee details"),
            "{desc}"
        );

        let opened = "echo opened >&2; exit 1";
        let fx = planned("squash-asks-none");
        let write = "printf 'feat: a cycle\\n\\nOne off.\\n' >\"$1\"";
        run_at_terminal(&fx.work, &["squash"], write).expect("the one-off");
        assert!(description(&fx.work, "@-").starts_with("feat: a cycle\n\nOne off.\n\nSee"));

        let fx = planned("squash-asks-refused");
        commit(&fx.work, &[]).expect("the opening");
        rung(&fx.work, &["next"]).expect("started");
        let err = run_at_terminal(&fx.work, &["squash"], opened).unwrap_err();
        assert!(
            err.contains("is started") && !err.contains("editor"),
            "{err}"
        );
    }

    /// `cycle squash` is the stage `cycle close --squash` runs: a ladder
    /// made one commit under the bare title, the opening's change id
    /// kept, and a closed draft converted the same way, nothing pushed.
    #[test]
    fn cycle_squash_makes_the_cycle_one_commit() {
        let fx = laddered("cycle-squash-stage");
        let opening = jj_ok(
            &fx.work,
            &[
                "log",
                "-r",
                "@--",
                "--no-graph",
                "-T",
                "change_id.short(12)",
            ],
        );
        let pushed = cid(&fx.work, "main@origin");
        run(&fx.work, &["squash", "--body", "Why.", "--dry-run"]).expect("a dry run");
        assert_eq!(title_of(&fx.work, "@-"), "feat: one rung", "nothing made");
        run(&fx.work, &["squash", "--body", "Why."]).expect("squashed");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "@-", "--no-graph", "-T", "change_id.short(12)"]
            ),
            opening,
            "the opening's change id is kept"
        );
        assert_eq!(cid(&fx.work, "main@origin"), pushed, "nothing pushed");

        let fx = laddered("cycle-squash-stage-closed");
        run(&fx.work, &["close", "main"]).expect("closed as a trapezoid");
        run(&fx.work, &["squash", "--default-body"]).expect("converted");
        assert_eq!(above_main(&fx.work), ["feat: a cycle"]);
        assert_eq!(parents(&fx.work, "@-").len(), 1, "no merge left");
    }

    /// `cycle squash` takes the pointer in place of a body. It takes both
    /// repos or a plain one, and no flag for another step.
    #[test]
    fn cycle_squash_takes_no_step_flag() {
        let fx = planned("cycle-squash-stage-args");
        params(&fx.work, &["squash", "--default-body"]).expect("the pointer");
        let err = params(&fx.work, &["squash", "--body", "b", "-s", "w"]).unwrap_err();
        assert!(err.contains("-s w") && err.contains("-s b"), "{err}");
        for flag in [&["--push"][..], &["--land", "main"], &["--linear"]] {
            let mut args = vec!["squash", "--body", "b"];
            args.extend_from_slice(flag);
            let err = params(&fx.work, &args).unwrap_err();
            assert!(err.contains(flag[0]), "{err}");
        }
    }

    /// A cycle title is a Conventional Commit of 50 characters at most,
    /// and each fault is named.
    #[test]
    fn a_title_is_checked() {
        assert!(title_problems("feat: x").is_empty());
        assert!(title_problems("fix(push)!: name -r").is_empty());
        let p = title_problems("Feat y to check TODO.md updating");
        assert_eq!(p.len(), 1, "{p:?}");
        assert!(p[0].contains("Conventional Commit"), "{p:?}");
        assert_eq!(title_problems("feat: ").len(), 1);
        assert_eq!(title_problems("FEAT: x").len(), 1);
        let long = "feat: a title that runs on well past the fifty it keeps to";
        let p = title_problems(long);
        assert!(p.len() == 1 && p[0].contains("over the 50"), "{p:?}");
    }
}
