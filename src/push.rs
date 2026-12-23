//! `push` subcommand: send bookmarks to `origin` from the commits they
//! are on. It makes no commit and rewrites none, and it moves no
//! bookmark, so what was in the repos when the push was asked for is
//! what goes out.
//!
//! One function does the sending, [`push_bookmarks`], and every command
//! that pushes calls it once its own work is done and its bookmarks are
//! in place. For each bookmark it checks, before anything is sent, that
//! the bookmark exists and is tracked, that each commit going out has a
//! description and no conflict, the checks `jj git push` makes and
//! jj-lib leaves to its caller, and whether the push would be forced, a
//! commit on `origin` left behind, which is warned of and answered by
//! `--yes` or a prompt.
//!
//! A push of both repos, [`push_pair`], first checks the links between
//! them, [`check_links`]: each work commit going out names, in its
//! `ochid:` trailer, agent commits that are on `origin` already or go
//! out in the same push.
//!
//! Neither repo need be clean. The agent `@` never is, since the
//! session's last lines are written after the agent's last command, and
//! they go into the next agent commit.
//!
//! The command says what to send in three ways:
//!
//! - `-b <NAME>` sends that bookmark from the commit it is on, and
//!   `-b <NAME>=<REV>` puts it on a commit first, made there when the
//!   name is new, the one way a push moves a bookmark. Repeatable, and
//!   a comma-separated list. A positional is a `-b` value, so `push
//!   feat-x rel=@-` is `push -b feat-x,rel=@-`.
//! - `-r <REVSET>` sends the bookmarks on those commits.
//! - With `-s b` each `-b` and each `-r` may open with a repo label,
//!   `w#` or `work#` the work-repo and `a#` or `agent#` the
//!   agent-repo, and one with none is the work-repo's, so nothing is
//!   looked up, or made, in a repo that was not meant. When no value
//!   names the agent-repo it sends its `main`, the cycle protocol's
//!   bookmark there, and the push says so. With one repo in the scope
//!   the scope names it, and neither takes a repo label. A push adds no
//!   other bookmark of its own: when the links need one that was not
//!   named, the refusal gives the command that names it.
//! - With neither, a bare push lists what could be sent and asks once.
//!   Offered are every tracked bookmark ahead of `origin`, and one
//!   never pushed that is at or below the working copy. One never
//!   pushed that is elsewhere, or whose push is no forward move, is
//!   listed and sent only when named.

use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info};

use crate::common::{ForcedPush, prompt};
use crate::context::Context;
use crate::cycle::marks;
use crate::desc_helpers::{extract_bare_id, extract_ochids};
use crate::jj::{self, Force};
use crate::options_flags::scope::SCOPE_DEFAULT;
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, Scope, Side, repo_scope_parser,
};
use crate::pair::{AGENT_BOOKMARK, Pair, resolve_pair};
use crate::subcommand::SubcommandRunner;

/// The commits of `origin`, for a revset: what is on the remote.
const ON_ORIGIN: &str = "remote_bookmarks(remote=exact:\"origin\")";

/// CLI arguments for the `push` subcommand.
#[derive(Args, Debug)]
pub struct PushArgs {
    /// The bookmarks to send, each as `-b` takes it, and with it:
    /// `<NAME>`, `<NAME>=<REV>`, a repo label first with `-s b`, a
    /// comma-separated list, any number of them
    #[arg(
        value_name = "BOOKMARK",
        value_delimiter = ',',
        add = clap_complete::engine::ArgValueCompleter::new(crate::complete::labeled_bookmark_names)
    )]
    pub positional: Vec<String>,

    /// Repeatable: send the bookmarks on these commits. With `-s b` a
    /// revset is the work-repo's, `w#<REVSET>` saying so, or
    /// `a#<REVSET>` the agent-repo's, and the agent-repo sends its
    /// `main` when none is
    #[arg(short = 'r', long, value_name = "REVSET", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::labeled_revisions))]
    pub revision: Vec<String>,

    /// Repeatable, or a comma-separated list as a positional is: send
    /// this bookmark from the commit it is on, `<NAME>`, or
    /// `<NAME>=<REV>` to put it on that commit first, made there when
    /// the name is new, the one form that moves or makes a bookmark.
    /// With `-s b` a bookmark is the work-repo's, `w#<NAME>` saying so,
    /// or `a#<NAME>` the agent-repo's, and the agent-repo sends its
    /// `main` when none is [default: with no bookmark and no `-r`, list
    /// what could be sent and ask]
    #[arg(
        short = 'b',
        long,
        value_name = "BOOKMARK",
        value_delimiter = ',',
        add = clap_complete::engine::ArgValueCompleter::new(crate::complete::labeled_bookmark_names)
    )]
    pub bookmark: Vec<String>,

    /// Where: a path in the workspace for `-s b|w|a`, its root or
    /// either repo, or the repo itself for `-s p` [default: the
    /// current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Which repos: `b|both` both of a workspace, `w|work` the
    /// work-repo, `a|agent` the agent-repo, `p|por` a plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(ALL_REPO_SCOPES),
        help = format!(
            "Which repos: {REPO_SCOPE_FORMS}. With `b` a `-b` or `-r` is the work-repo's, or \
             the agent-repo's with `a#`, its `main` the default, and with `w` or `a` the scope \
             names the repo {SCOPE_DEFAULT}"
        )
    )]
    pub scope: Option<RepoScope>,

    /// Pause between the work-repo's push and the agent-repo's for an
    /// interactive approval gate.
    #[arg(long)]
    pub step: bool,

    /// Say what would be sent, and send nothing.
    #[arg(long)]
    pub dry_run: bool,

    /// Answer yes: to a bare push's question, to a push or a move that
    /// is not forward, and to the `--step` gates
    #[arg(short = 'y', long)]
    pub yes: bool,
}

/// Inputs to the push op, flat, owned, clap-free, straight over from
/// the flags.
pub struct PushParams {
    /// Each `-r` as typed: a revset, and the bookmarks on its commits
    /// are pushed. When the scope is both it may open with a repo label,
    /// `w#`, `work#`, `a#`, or `agent#`, the work-repo's without one.
    pub revisions: Vec<String>,
    /// Each `-b` as typed, the commas already split: `NAME` or
    /// `NAME=REV`. When the scope is both it may open with a repo label,
    /// `w#`, `work#`, `a#`, or `agent#`, the work-repo's without one.
    pub bookmarks: Vec<String>,
    pub repo: Option<PathBuf>,
    pub scope: RepoScope,
    pub step: bool,
    pub dry_run: bool,
    pub yes: bool,
    /// Who answers a push that would be forced: `--yes`, else asked.
    /// `commit --push` and `cycle land --push` refuse one.
    pub forced: ForcedPush,
}

impl From<&PushArgs> for PushParams {
    /// The flags straight over, the positional bookmarks first among
    /// the `-b` values.
    fn from(a: &PushArgs) -> Self {
        Self {
            revisions: a.revision.clone(),
            bookmarks: a.positional.iter().chain(&a.bookmark).cloned().collect(),
            repo: a.repo.clone(),
            scope: crate::common::scope_or_default(a.scope.as_ref(), a.repo.as_deref(), "push"),
            step: a.step,
            dry_run: a.dry_run,
            yes: a.yes,
            forced: if a.yes {
                ForcedPush::Yes
            } else {
                ForcedPush::Ask
            },
        }
    }
}

impl SubcommandRunner for PushArgs {
    type Params = PushParams;

    /// Delegate to the `From<&PushArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(PushParams::from(self))
    }

    /// Run the `push` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        push(ctx, params)
    }
}

/// Whether `stdin` is attached to a terminal, for the `--step` gates.
fn is_stdin_tty() -> bool {
    crate::common::is_stdin_tty()
}

/// One bookmark to send: the repo it is in and its name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Send {
    pub repo: PathBuf,
    pub bookmark: String,
}

impl Send {
    /// The bookmark `bookmark` of `repo`.
    pub(crate) fn new(repo: &Path, bookmark: &str) -> Self {
        Self {
            repo: repo.to_path_buf(),
            bookmark: bookmark.to_string(),
        }
    }
}

/// How a caller of [`push_bookmarks`] wants it run.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PushOpts<'a> {
    /// The command's name, for its lines.
    pub cmd: &'a str,
    /// Who answers a push that would be forced.
    pub forced: ForcedPush,
    /// The caller has warned of a forced push and had a yes already,
    /// as `squash-push` does before its squash, so it is neither said
    /// nor asked again.
    pub asked: bool,
    /// Say what would be sent, and send nothing.
    pub dry_run: bool,
    /// The command suggested when a push is refused because it is not
    /// append-only and so must be forced.
    pub suggest_forced_push: Option<&'a str>,
}

/// Where a bookmark stands against `origin`'s, which says what its push
/// does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Standing {
    /// `origin` has no such bookmark: the push makes it there.
    New,
    /// Both on one commit: nothing to send.
    UpToDate,
    /// `origin`'s is an ancestor: the push moves it forward.
    Ahead,
    /// An ancestor of `origin`'s: the push moves it back, dropping the
    /// count of commits from it, and is forced.
    Behind(usize),
    /// Neither is the other's ancestor: the push drops the count of
    /// commits only `origin`'s holds, and is forced.
    Diverged(usize),
}

impl Standing {
    /// The push is no forward move, so it is forced.
    fn forced(self) -> bool {
        matches!(self, Standing::Behind(_) | Standing::Diverged(_))
    }
}

/// Where `rev`, the commit `name` is on or is to be put on, stands
/// against `name@origin`.
fn standing(repo: &Path, name: &str, rev: &str) -> Result<Standing, Box<dyn std::error::Error>> {
    let remote = format!("{name}@origin");
    if !jj::rev_exists(repo, &remote)? {
        return Ok(Standing::New);
    }
    if jj::cid_of(repo, rev)? == jj::cid_of(repo, &remote)? {
        return Ok(Standing::UpToDate);
    }
    if jj::matches(repo, &format!("{remote}::({rev})"))? {
        return Ok(Standing::Ahead);
    }
    let dropped = jj::cids_of(repo, &format!("::{remote} ~ ::({rev})"))?.len();
    Ok(if jj::matches(repo, &format!("({rev}) & ::{remote}"))? {
        Standing::Behind(dropped)
    } else {
        Standing::Diverged(dropped)
    })
}

/// `n` commits, for a line.
fn commits(n: usize) -> String {
    format!("{n} commit{}", if n == 1 { "" } else { "s" })
}

/// A bookmark `-b <NAME>=<REV>` puts on a commit before it is sent.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Place {
    /// The commit id it goes to.
    to: String,
    /// Where it is now, empty when the name is new.
    from: Vec<String>,
    /// Every commit it is on now is an ancestor of `to`, or it is new.
    forward: bool,
}

/// One bookmark of the command's selection: what is sent, and where it
/// is put first when `=<REV>` asked.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Item {
    send: Send,
    place: Option<Place>,
}

impl Item {
    /// The commit the bookmark is sent from: where it is put, else
    /// where it is.
    fn rev(&self) -> &str {
        match &self.place {
            Some(p) => &p.to,
            None => &self.send.bookmark,
        }
    }
}

/// A bookmark checked and ready to send.
#[derive(Debug)]
pub(crate) struct Checked {
    item: Item,
    standing: Standing,
    /// The bookmark on the cycle's opening, sent after its CBM, when
    /// this is one and `origin` has not the opening's where it is here.
    opening: Option<Box<Checked>>,
}

/// Send each bookmark to `origin` from the commit it is on, every one
/// checked, and a forced push answered, before any is sent. It makes no
/// commit, rewrites none, and moves no bookmark.
pub(crate) fn push_bookmarks(
    ctx: &mut Context,
    sends: &[Send],
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    let checked = check_bookmarks(ctx, sends, opts)?;
    send_checked(ctx, &checked, opts)
}

/// Check each bookmark before any is sent, a forced push answered as
/// `opts` says: [`push_bookmarks`]'s first half.
pub(crate) fn check_bookmarks(
    ctx: &Context,
    sends: &[Send],
    opts: PushOpts,
) -> Result<Vec<Checked>, Box<dyn std::error::Error>> {
    sends
        .iter()
        .map(|s| {
            check_cycle(
                ctx,
                &Item {
                    send: s.clone(),
                    place: None,
                },
                opts,
            )
        })
        .collect()
}

/// Send the bookmarks [`check_bookmarks`] checked, in order.
pub(crate) fn send_checked(
    ctx: &mut Context,
    checked: &[Checked],
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    for c in checked {
        send(ctx, c, opts)?;
    }
    Ok(())
}

/// A push of both repos: [`check_pair`], then [`send_pair`], each
/// repo's forced push answered as `opts` says.
pub(crate) fn push_pair(
    ctx: &mut Context,
    pair: &Pair,
    work_bookmark: &str,
    agent_bookmark: &str,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    let plan = check_pair(
        ctx,
        pair,
        work_bookmark,
        None,
        agent_bookmark,
        None,
        opts,
        opts,
    )?;
    send_pair(ctx, &plan, opts)
}

/// A push of both repos checked, every forced push answered and nothing
/// sent: [`check_pair`]'s, sent by [`send_pair`].
#[derive(Debug)]
pub(crate) struct PairPlan {
    work: Checked,
    agent: Checked,
}

/// Check a push of both repos before anything is sent: the links
/// between them, then the work bookmark and the agent bookmark, each
/// sent from the commit it is on, or put on the commit `*_to` names
/// first, a forced push answered as its repo's opts say.
#[allow(clippy::too_many_arguments)]
pub(crate) fn check_pair(
    ctx: &Context,
    pair: &Pair,
    work_bookmark: &str,
    work_to: Option<&str>,
    agent_bookmark: &str,
    agent_to: Option<&str>,
    work_opts: PushOpts,
    agent_opts: PushOpts,
) -> Result<PairPlan, Box<dyn std::error::Error>> {
    let work = item(&pair.work, work_bookmark, work_to)?;
    let agent = item(&pair.agent, agent_bookmark, agent_to)?;
    // A missing bookmark is `check`'s to refuse, by name.
    if (work.place.is_some() || jj::local_bookmark_exists(&pair.work, work_bookmark)?)
        && (agent.place.is_some() || jj::local_bookmark_exists(&pair.agent, agent_bookmark)?)
    {
        check_links(
            pair,
            &[work.rev().to_string()],
            &[agent.rev().to_string()],
            work_opts.cmd,
            None,
        )?;
    }
    Ok(PairPlan {
        work: check_cycle(ctx, &work, work_opts)?,
        agent: check(ctx, &agent, agent_opts)?,
    })
}

/// Send a push of both repos [`check_pair`] checked, the work-repo
/// first, since it is the shared one and so the push likely refused. An
/// agent push that fails after it says what went, what was left, and
/// the command that sends the rest.
pub(crate) fn send_pair(
    ctx: &mut Context,
    plan: &PairPlan,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    send(ctx, &plan.work, opts)?;
    send(ctx, &plan.agent, opts).map_err(|e| {
        let work = &plan.work.item.send.bookmark;
        let agent = &plan.agent.item.send.bookmark;
        format!(
            "{e}\n{}: '{work}' is {} and the agent '{agent}' is not: `vc-x1 push -s a {agent}{}` \
             pushes it",
            opts.cmd,
            match plan.work.standing {
                Standing::UpToDate => "on origin already",
                _ => "pushed",
            },
            if plan.agent.standing.forced() {
                " --yes"
            } else {
                ""
            }
        )
        .into()
    })
}

/// The bookmark `name` of `repo` to send: from the commit it is on, or
/// put on the commit `to` names first, a placement where it already is
/// none.
fn item(repo: &Path, name: &str, to: Option<&str>) -> Result<Item, Box<dyn std::error::Error>> {
    let place = match to {
        Some(to) => place(repo, name, &jj::cid_of(repo, to)?)?,
        None => None,
    };
    Ok(Item {
        send: Send::new(repo, name),
        place,
    })
}

/// Where the bookmark `name` of `repo` is put to land on the commit
/// `to`: none when it is there already, else from where it is, forward
/// when it is new there or every commit it is on is an ancestor of `to`.
fn place(repo: &Path, name: &str, to: &str) -> Result<Option<Place>, Box<dyn std::error::Error>> {
    let here = format!("bookmarks(exact:{name:?})");
    let from = match jj::local_bookmark_exists(repo, name)? {
        true => jj::cids_of(repo, &here)?,
        false => Vec::new(),
    };
    if from.as_slice() == [to.to_string()] {
        return Ok(None);
    }
    Ok(Some(Place {
        forward: from.is_empty() || !jj::matches(repo, &format!("{here} ~ ::{to}"))?,
        to: to.to_string(),
        from,
    }))
}

/// The commits `revs` would send: their ancestors `origin` lacks.
fn going_out(revs: &[&str]) -> String {
    format!("(({ON_ORIGIN})..({})) ~ root()", revs.join(" | "))
}

/// Ask a yes-or-no `question`, as `forced` says: `Yes` passes, `Refuse`
/// is an error, and `Ask` prompts at a terminal, an error without one or
/// on a no. `refused` says what is not done, and a refusal names
/// `suggest_forced_push` when given, the command that makes the push, else
/// `--yes`. Called before anything changes, so every error leaves the
/// repos as they were.
fn ask(
    ctx: &Context,
    cmd: &str,
    question: &str,
    refused: &str,
    forced: ForcedPush,
    suggest_forced_push: Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
    match forced {
        ForcedPush::Yes => Ok(()),
        ForcedPush::Refuse => Err(match suggest_forced_push {
            Some(with) => format!("{cmd}: {refused}, so nothing is changed: {with}"),
            None => format!("{cmd}: {refused}, so nothing is changed"),
        }
        .into()),
        ForcedPush::Ask if !ctx.stdin_is_tty => Err(match suggest_forced_push {
            Some(with) => format!("{cmd}: {refused}, so nothing is changed: {with}"),
            None => format!(
                "{cmd}: {refused}, so nothing is changed: --yes answers yes, or run it at a \
                 terminal to be asked"
            ),
        }
        .into()),
        ForcedPush::Ask => {
            let answer = prompt(&format!("{cmd}: {question} [y/N] "))?;
            let normalized = answer.trim().to_ascii_lowercase();
            if normalized != "y" && normalized != "yes" {
                return Err(
                    format!("{cmd}: declined (got {answer:?}), so nothing is changed").into(),
                );
            }
            Ok(())
        }
    }
}

/// Check one bookmark as [`check`] does, and with it the bookmark on
/// its opening when it is a cycle's, so the two are sent together. A yes
/// to a forced push of the first answers for the second too, since
/// rewriting an opening rewrites all above it.
fn check_cycle(
    ctx: &Context,
    item: &Item,
    opts: PushOpts,
) -> Result<Checked, Box<dyn std::error::Error>> {
    let mut checked = check(ctx, item, opts)?;
    let repo = item.send.repo.as_path();
    let obm = marks::obm(&item.send.bookmark);
    if jj::local_bookmark_exists(repo, &obm)? {
        let opts = PushOpts {
            asked: opts.asked || checked.standing.forced(),
            ..opts
        };
        let opening = check(
            ctx,
            &Item {
                send: Send::new(repo, &obm),
                place: None,
            },
            opts,
        )?;
        if opening.standing != Standing::UpToDate {
            checked.opening = Some(Box::new(opening));
        }
    }
    Ok(checked)
}

/// Check one bookmark before it is sent: it exists, or is to be put on
/// a commit, and is tracked, each commit going out has a description
/// and no conflict, and a push that would be forced, or a bookmark put
/// where it does not move forward, is warned of and answered as
/// `opts.forced` says, the two in one question. A dry run says it
/// would ask, and asks nothing.
fn check(
    ctx: &Context,
    item: &Item,
    opts: PushOpts,
) -> Result<Checked, Box<dyn std::error::Error>> {
    let (repo, name, cmd) = (
        item.send.repo.as_path(),
        item.send.bookmark.as_str(),
        opts.cmd,
    );
    let at = repo.display();
    if item.place.is_none() && !jj::local_bookmark_exists(repo, name)? {
        return Err(format!(
            "{cmd}: no bookmark '{name}' in {at}: a push sends a bookmark from the commit it is \
             on, and `vc-x1 push -b {name}=<REV>` puts it on one first"
        )
        .into());
    }
    // Its description is there from the start, so the check for one below
    // does not hold it back.
    if item.place.is_none() && crate::cycle::plan_is_work(repo, name)? {
        return Err(format!(
            "{cmd}: '{name}' in {at} is a cycle's plan and is the work @, which changes with \
             every file saved, so nothing is sent: `cycle plan commit -s <SCOPE>` puts a new @ \
             above it, or `jj new` when it has its trailers"
        )
        .into());
    }
    crate::common::verify_tracking(repo, name)?;
    let rev = item.rev();
    let out = going_out(&[rev]);
    for (fault, revset) in [
        (
            "no description",
            format!("({out}) & description(exact:\"\")"),
        ),
        ("a conflict", format!("({out}) & conflicts()")),
    ] {
        let bad = jj::cids_short_of(repo, &revset)?;
        if !bad.is_empty() {
            return Err(format!(
                "{cmd}: '{name}' in {at} would send {} with {fault}, and nothing is sent: {}",
                if bad.len() == 1 {
                    "a commit".to_string()
                } else {
                    format!("{} commits", bad.len())
                },
                bad.join(", ")
            )
            .into());
        }
    }
    let standing = standing(repo, name, rev)?;
    let backward = item.place.as_ref().is_some_and(|p| !p.forward);
    if opts.asked {
        // Warned of and answered yes before the caller's own work.
        debug!("{cmd}: the forced push of '{name}' was asked about already");
    } else if standing.forced() || backward {
        // What the push would lose, each said of the bookmark: the
        // question puts "it" before each, a refusal its name.
        let mut why = Vec::new();
        if let Some(p) = item.place.as_ref().filter(|p| !p.forward) {
            let from = p.from.join(" | ");
            let left = jj::cids_of(repo, &format!("::({from}) ~ ::{}", p.to))?.len();
            let back = p.from.len() == 1 && jj::matches(repo, &format!("{} & ::({from})", p.to))?;
            why.push(format!(
                "would move {} from {} to {}, leaving {} behind it",
                if back { "back" } else { "sideways" },
                shorts(&p.from),
                short(&p.to),
                commits(left)
            ));
        }
        match standing {
            Standing::Behind(n) => why.push(format!(
                "is behind origin, and the push would drop {} from {name}@origin",
                commits(n)
            )),
            Standing::Diverged(n) => why.push(format!(
                "has diverged from origin, and the push would drop {} only {name}@origin holds",
                commits(n)
            )),
            _ => {}
        }
        let said = why
            .iter()
            .map(|w| format!("'{name}' {w}"))
            .collect::<Vec<_>>()
            .join(", and ");
        let refused = format!(
            "the push of '{name}' in {at} {}, since {said}",
            if standing.forced() {
                "would be forced, not a forward move"
            } else {
                "is not a forward move"
            }
        );
        if opts.dry_run {
            match opts.suggest_forced_push {
                Some(with) => info!(
                    "{cmd}: [dry-run] would ask before the push of '{name}', since {said}: {with}"
                ),
                None => info!(
                    "{cmd}: [dry-run] would ask before the push of '{name}', since {said}, \
                     unless --yes"
                ),
            }
        } else {
            ask(
                ctx,
                cmd,
                &format!("push '{name}' although it {}?", why.join(", and it ")),
                &refused,
                opts.forced,
                opts.suggest_forced_push,
            )?;
        }
    }
    Ok(Checked {
        item: item.clone(),
        standing,
        opening: None,
    })
}

/// A commit id, shortened for a line.
fn short(cid: &str) -> &str {
    &cid[..cid.len().min(12)]
}

/// Commit ids, shortened and joined.
fn shorts(cids: &[String]) -> String {
    cids.iter().map(|c| short(c)).collect::<Vec<_>>().join(", ")
}

/// Send one checked bookmark, then the one on its cycle's opening when
/// it was checked with it.
fn send(
    ctx: &mut Context,
    checked: &Checked,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    send_one(ctx, checked, opts)?;
    match &checked.opening {
        Some(opening) => send_one(ctx, opening, opts),
        None => Ok(()),
    }
}

/// Send one checked bookmark, put on its commit first when `=<REV>`
/// asked, or say there is nothing to send.
fn send_one(
    ctx: &mut Context,
    checked: &Checked,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    let (repo, name, cmd) = (
        checked.item.send.repo.as_path(),
        checked.item.send.bookmark.as_str(),
        opts.cmd,
    );
    let at = repo.display();
    let dry = if opts.dry_run { "[dry-run] " } else { "" };
    if let Some(p) = &checked.item.place {
        if p.from.is_empty() {
            info!(
                "{cmd}: {dry}make '{name}' at {}, locally, in {at}",
                short(&p.to)
            );
        } else {
            info!(
                "{cmd}: {dry}move '{name}' from {} to {}, locally, in {at}",
                shorts(&p.from),
                short(&p.to)
            );
        }
        if !opts.dry_run {
            ctx.session(repo)?.bookmark_set(name, &p.to)?;
        }
    }
    let force = match checked.standing {
        Standing::UpToDate => {
            info!("{cmd}: {dry}'{name}' is up to date with origin in {at}, nothing to send");
            return Ok(());
        }
        Standing::New => {
            info!("{cmd}: {dry}push '{name}' to origin, new there, from {at}");
            Force::Refuse
        }
        Standing::Ahead => {
            info!("{cmd}: {dry}push '{name}' to origin from {at}");
            Force::Refuse
        }
        Standing::Behind(n) | Standing::Diverged(n) => {
            info!(
                "{cmd}: {dry}push '{name}' to origin from {at}, forced, dropping {} from origin",
                commits(n)
            );
            Force::Allow
        }
    };
    if opts.dry_run {
        return Ok(());
    }
    ctx.session(repo)?.git_push_bookmark(name, force)
}

/// Check the links a push of both repos must leave whole on `origin`:
/// each work commit `work_revs` would send names, in its `ochid:`
/// trailer, agent commits that are on `origin` already or that
/// `agent_revs` send with it. Each is a bookmark, or the commit one is
/// to be put on. Refused otherwise, each fault named with what mends
/// it, before anything is sent. A work commit with no trailer names
/// none, so it passes. No bookmark is named here, `main` among them.
/// `mend`, given an agent bookmark the push does not send, is the
/// command that sends it too, said once after the faults.
pub(crate) fn check_links(
    pair: &Pair,
    work_revs: &[String],
    agent_revs: &[String],
    cmd: &str,
    mend: Option<&dyn Fn(&str) -> String>,
) -> Result<(), Box<dyn std::error::Error>> {
    if work_revs.is_empty() {
        return Ok(());
    }
    let agent = pair.agent.as_path();
    let reached = match agent_revs {
        [] => format!("::({ON_ORIGIN})"),
        revs => format!("::({}) | ::({ON_ORIGIN})", revs.join(" | ")),
    };
    let mut faults = Vec::new();
    // The first agent bookmark a fault names, for the mend.
    let mut unsent: Option<String> = None;
    let work_refs = work_revs.iter().map(String::as_str).collect::<Vec<_>>();
    for cid in jj::cids_of(&pair.work, &going_out(&work_refs))? {
        let work = jj::cid_short_of(&pair.work, &cid)?;
        for ochid in extract_ochids(&jj::desc_of(&pair.work, &cid)?) {
            let id = extract_bare_id(&ochid);
            // OK: an id that does not resolve reads as one not there
            if !jj::rev_exists(agent, id).unwrap_or(false) {
                faults.push(format!(
                    "the work commit {work} names the agent change {id}, which is not in the \
                     agent-repo"
                ));
            } else if jj::matches(agent, &format!("({id}) & ({reached})"))? {
                debug!("{cmd}: the work commit {work} names {id}, which goes out or is out");
            } else if jj::matches(agent, &format!("({id}) & @"))? {
                faults.push(format!(
                    "the work commit {work} names the agent change {id}, which is the \
                     agent-repo's `@`, and a push sends what is below it: `vc-x1 commit -s a \
                     --covers <REVSET>` commits it"
                ));
            } else {
                let on = jj::local_bookmarks_at(agent, &format!("bookmarks() & ({id})::"))?;
                if unsent.is_none() {
                    unsent = on.first().cloned();
                }
                faults.push(if on.is_empty() {
                    format!(
                        "the work commit {work} names the agent commit {id}, which is on no \
                         bookmark, so no push sends it: `vc-x1 bookmark move <NAME> {id}` in the \
                         agent-repo puts one on it"
                    )
                } else {
                    format!(
                        "the work commit {work} names the agent commit {id}, which is on {} in \
                         the agent-repo, a bookmark this push does not send",
                        on.iter()
                            .map(|b| format!("'{b}'"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    )
                });
            }
        }
    }
    if faults.is_empty() {
        return Ok(());
    }
    if let (Some(mend), Some(name)) = (mend, &unsent) {
        faults.push(format!("`{}` sends '{name}' too", mend(name)));
    }
    Err(format!(
        "{cmd}: the push of both repos would leave a link broken on origin, so nothing is \
         sent:\n  {}",
        faults.join("\n  ")
    )
    .into())
}

/// Entry point for the `push` subcommand: resolve `-s` and `-R`, and
/// send what was named, or list what could be sent and ask.
pub fn push(ctx: &mut Context, params: &PushParams) -> Result<(), Box<dyn std::error::Error>> {
    match &params.scope {
        RepoScope::Por => {
            let repos = crate::common::resolve_scoped_repos(&params.scope, params.repo.as_deref())?;
            let [repo] = repos.as_slice() else {
                return Err(format!("push -s p: expected one repo, got {}", repos.len()).into());
            };
            push_repos(ctx, &[(None, repo.clone())], None, params)
        }
        RepoScope::Sides(sides) => {
            let pair = resolve_pair(params.repo.as_deref())?;
            push_in(ctx, &pair, sides, params)
        }
    }
}

/// How the command runs its checks and its sends.
fn opts(params: &PushParams) -> PushOpts<'static> {
    PushOpts {
        cmd: "push",
        forced: params.forced,
        asked: false,
        dry_run: params.dry_run,
        suggest_forced_push: None,
    }
}

/// `push` on a dual workspace, parameterized on the pair and the sides
/// to send. CLI dispatch resolves these from `-s` and `-R`, and
/// integration tests pass a fixture's pair.
pub(crate) fn push_in(
    ctx: &mut Context,
    pair: &Pair,
    sides: &Scope,
    params: &PushParams,
) -> Result<(), Box<dyn std::error::Error>> {
    // The dual-mode preflight: both repos' recorded topology agrees.
    crate::common::require_bot_dir(&pair.work)?;
    let mut repos = Vec::new();
    if sides.has_work() {
        repos.push((Some(Side::Work), pair.work.clone()));
    }
    if sides.has_bot() {
        repos.push((Some(Side::Bot), pair.agent.clone()));
    }
    push_repos(ctx, &repos, sides.is_both().then_some(pair), params)
}

/// The command over the repos of its scope, each with its side, none
/// for a plain repo, the work-repo first, with the `pair` when both are
/// in it. Everything is checked, the links of
/// both repos among it, and every question answered, before a bookmark
/// is put anywhere or sent.
fn push_repos(
    ctx: &mut Context,
    repos: &[(Option<Side>, PathBuf)],
    pair: Option<&Pair>,
    params: &PushParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = opts(params);
    let named = !params.bookmarks.is_empty() || !params.revisions.is_empty();
    let items = if named {
        select(repos, params)?
    } else {
        offer(&repos.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>())?
    };
    if items.is_empty() {
        // A bare push with nothing to offer has said so.
        return Ok(());
    }
    if let Some(pair) = pair {
        let revs = |repo: &Path| {
            items
                .iter()
                .filter(|i| i.send.repo == repo)
                .map(|i| i.rev().to_string())
                .collect::<Vec<_>>()
        };
        // What was typed, with the agent bookmark the links need.
        let retyped = |name: &str| {
            let mut bookmarks = params.bookmarks.clone();
            bookmarks.push(format!("a#{name}"));
            let mut cmd = format!("vc-x1 push -b {}", bookmarks.join(","));
            for r in &params.revisions {
                cmd.push_str(&format!(" -r {r}"));
            }
            cmd
        };
        check_links(
            pair,
            &revs(&pair.work),
            &revs(&pair.agent),
            opts.cmd,
            named.then_some(&retyped),
        )?;
    }
    let checked = items
        .iter()
        .map(|i| {
            let opening = marks::obm(&i.send.bookmark);
            // One named or offered itself is checked and sent as itself.
            let itself = |o: &Item| o.send.repo == i.send.repo && o.send.bookmark == opening;
            match items.iter().any(itself) {
                true => check(ctx, i, opts),
                false => check_cycle(ctx, i, opts),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    if !named {
        let n = checked.len();
        let these = if n == 1 {
            "this bookmark".to_string()
        } else {
            format!("these {n} bookmarks")
        };
        if params.dry_run {
            info!("push: [dry-run] would ask before sending {these}, unless --yes");
        } else if params.yes {
            debug!("push: --yes sends what is offered");
        } else if !ctx.stdin_is_tty {
            return Err(format!(
                "push: nothing is sent: with no terminal to ask at, `-b <NAME>` names what to \
                 send, and --yes sends {these}"
            )
            .into());
        } else {
            let answer = prompt(&format!("push: send {these} to origin? [y/N] "))?;
            let normalized = answer.trim().to_ascii_lowercase();
            if normalized != "y" && normalized != "yes" {
                return Err(format!("push: declined (got {answer:?}), so nothing is sent").into());
            }
        }
    }
    let mut last: Option<&Path> = None;
    for c in &checked {
        let repo = c.item.send.repo.as_path();
        if last.is_some_and(|l| l != repo) && !params.dry_run {
            step_gate(params, "the work-repo's push", "the agent-repo's push")?;
        }
        last = Some(repo);
        send(ctx, c, opts)?;
    }
    Ok(())
}

/// The repo labels, each with the side it names: `w#` or `work#` the
/// work-repo and `a#` or `agent#` the agent-repo.
///
/// The mark is `#` because jj's revset grammar refuses it outside
/// quotes, so no revset opens with a label and a value reads one way.
/// The test **no_revset_opens_with_a_repo_label** asks jj-lib, so a
/// jj-lib that gives `#` a meaning fails validation.
const LABELS: [(&str, Side); 4] = [
    ("work#", Side::Work),
    ("agent#", Side::Bot),
    ("w#", Side::Work),
    ("a#", Side::Bot),
];

/// Split the repo label off the front of a `-b` or a `-r` value, and
/// return the label's side with the rest, or no side and the whole
/// value.
pub(crate) fn split_side(spec: &str) -> (Option<Side>, &str) {
    for (label, side) in LABELS {
        if let Some(rest) = spec.strip_prefix(label) {
            return (Some(side), rest);
        }
    }
    (None, spec)
}

/// The repo of the scope a `-b` or a `-r` means, and the option's value
/// with its label taken off. With both repos in the scope a value with
/// no label is the work-repo's, and with one, or a plain repo, a label
/// is refused, since the scope names the repo.
fn sided<'a, 'b>(
    repos: &'a [(Option<Side>, PathBuf)],
    flag: &str,
    spec: &'b str,
) -> Result<(&'a Path, &'b str), Box<dyn std::error::Error>> {
    let (side, rest) = split_side(spec);
    match (repos, side) {
        ([(_, repo)], None) => Ok((repo, spec)),
        ([(None, _)], Some(_)) => Err(format!(
            "push: {flag} '{spec}' opens with a repo label, and a plain repo has none: `{flag} \
             {rest}`"
        )
        .into()),
        ([(Some(scope), _)], Some(side)) if *scope == side => Err(format!(
            "push: {flag} '{spec}' opens with a repo label, which only `-s b` takes: `-s {}` \
             names the repo, so `{flag} {rest}`",
            crate::options_flags::scope::side_keyword(side)
        )
        .into()),
        ([(Some(scope), _)], Some(side)) => Err(format!(
            "push: {flag} '{spec}' names the {}-repo, which `-s {}` leaves out: `-s {} {flag} \
             {rest}` sends from it, or `-s b` from both",
            crate::options_flags::scope::side_keyword(side),
            crate::options_flags::scope::side_keyword(*scope),
            crate::options_flags::scope::side_keyword(side),
        )
        .into()),
        (_, side) => match repos
            .iter()
            .find(|(s, _)| *s == Some(side.unwrap_or(Side::Work)))
        {
            Some((_, repo)) => Ok((repo, rest)),
            None => Err(format!("push: {flag} '{spec}': the scope has no such repo").into()),
        },
    }
}

/// What `-b` and `-r` name, the work-repo's first. Each is looked up in
/// one repo: the one its side names, or the scope's one repo. A name or
/// a revset that repo lacks is refused, so a mistyped one never passes.
fn select(
    repos: &[(Option<Side>, PathBuf)],
    params: &PushParams,
) -> Result<Vec<Item>, Box<dyn std::error::Error>> {
    let mut found: Vec<Item> = Vec::new();
    let mut add = |item: Item| {
        match found.iter_mut().find(|f| f.send == item.send) {
            // The same bookmark named twice: a placement wins.
            Some(f) if item.place.is_some() => *f = item,
            Some(_) => {}
            None => found.push(item),
        }
    };
    for spec in &params.bookmarks {
        let spec = spec.trim();
        let (repo, sideless) = sided(repos, "-b", spec)?;
        let at = repo.display();
        // The side as it was typed, for a message's command.
        let side = &spec[..spec.len() - sideless.len()];
        let (name, rev) = match sideless.split_once('=') {
            Some((name, rev)) => (name.trim(), Some(rev.trim())),
            None => (sideless.trim(), None),
        };
        if name.is_empty() || rev.is_some_and(str::is_empty) {
            return Err(format!(
                "push: -b '{spec}' is not `<NAME>` or `<NAME>=<REV>`: a part is empty"
            )
            .into());
        }
        let Some(rev) = rev else {
            if !jj::local_bookmark_exists(repo, name)? {
                // OK: a failed lookup only loses the hint
                return Err(if jj::rev_exists(repo, name).unwrap_or(false) {
                    format!(
                        "push: '{name}' is a revision in {at}, not a bookmark name: `-r {spec}` \
                         sends the bookmarks on a commit, and `-b {side}<NAME>={name}` puts one \
                         there first"
                    )
                } else {
                    format!(
                        "push: no bookmark '{name}' in {at}: `-b {spec}=<REV>` puts it on a \
                         commit and sends it"
                    )
                }
                .into());
            }
            add(Item {
                send: Send::new(repo, name),
                place: None,
            });
            continue;
        };
        // OK: a revision the repo lacks reads as none there
        let cids = jj::cids_of(repo, rev).unwrap_or_default();
        let to = match cids.as_slice() {
            [one] => one.clone(),
            [] => {
                return Err(format!(
                    "push: -b '{spec}': '{rev}' names no commit in {at}, so there is nowhere to \
                     put '{name}'"
                )
                .into());
            }
            many => {
                return Err(format!(
                    "push: -b '{spec}': '{rev}' names {} commits in {at}, and a bookmark is put \
                     on one",
                    many.len()
                )
                .into());
            }
        };
        // Already there, it is sent as it stands.
        let place = place(repo, name, &to)?;
        add(Item {
            send: Send::new(repo, name),
            place,
        });
    }
    for spec in &params.revisions {
        let spec = spec.trim();
        let (repo, revset) = sided(repos, "-r", spec)?;
        let at = repo.display();
        let side = &spec[..spec.len() - revset.len()];
        // OK: a revset the repo cannot resolve reads as none there
        if jj::cids_of(repo, revset).unwrap_or_default().is_empty() {
            return Err(format!("push: -r '{spec}' names no commit in {at}").into());
        }
        let names = jj::local_bookmarks_at(repo, &format!("({revset})"))?;
        if names.is_empty() {
            return Err(format!(
                "push: -r '{spec}' carries no bookmark in {at}, so there is none to send: `-b \
                 {side}<NAME>={revset}` puts one there and sends it"
            )
            .into());
        }
        for name in names {
            add(Item {
                send: Send::new(repo, &name),
                place: None,
            });
        }
    }
    // The work-repo's first, as the repos are ordered.
    // With both repos, the agent-repo sends its `main` when no value
    // named it, as every cycle command does.
    if let [_, _] = repos
        && let Some((_, agent)) = repos.iter().find(|(s, _)| *s == Some(Side::Bot))
        && !found.iter().any(|f| &f.send.repo == agent)
    {
        info!("push: a#{AGENT_BOOKMARK}, the agent-repo's default");
        found.push(Item {
            send: Send::new(agent, AGENT_BOOKMARK),
            place: None,
        });
    }
    let mut items = Vec::with_capacity(found.len());
    for (_, repo) in repos {
        items.extend(found.iter().filter(|f| &f.send.repo == repo).cloned());
    }
    Ok(items)
}

/// A bare push: list, for each repo, what could be sent, and return
/// what is offered: every tracked bookmark ahead of `origin`, and a
/// bookmark never pushed that is at or below the working copy, said
/// to be new there. A bookmark never pushed that is elsewhere, and one
/// whose push is no forward move, is listed as not offered, sent only
/// when named, so one yes never sends what was set aside nor leaves
/// `origin`'s commits behind. Nothing to offer is said.
fn offer(repos: &[PathBuf]) -> Result<Vec<Item>, Box<dyn std::error::Error>> {
    let mut items = Vec::new();
    for repo in repos {
        info!("push: in {}:", repo.display());
        let mut lines = 0;
        for name in jj::local_bookmarks_at(repo, "bookmarks()")? {
            let ahead = || -> Result<usize, Box<dyn std::error::Error>> {
                Ok(jj::cids_of(repo, &going_out(&[&name]))?.len())
            };
            match standing(repo, &name, &name)? {
                Standing::UpToDate => continue,
                Standing::Ahead if jj::has_tracked_remote(repo, &name, "origin")? => {
                    info!(
                        "push:   '{name}' is ahead of origin by {}",
                        commits(ahead()?)
                    );
                    items.push(Item {
                        send: Send::new(repo, &name),
                        place: None,
                    });
                }
                // A new name at or below the working copy is the one being
                // worked on, a cycle's. One elsewhere is parked, code set
                // aside among it, and is sent only when named.
                Standing::New
                    if jj::matches(repo, &format!("bookmarks(exact:{name:?}) & ::@"))? =>
                {
                    info!(
                        "push:   '{name}' is new on origin, {} to send",
                        commits(ahead()?)
                    );
                    items.push(Item {
                        send: Send::new(repo, &name),
                        place: None,
                    });
                }
                Standing::New => info!(
                    "push:   not offered: '{name}' was never pushed and is not below the working \
                     copy, {} to send: name it with `-b {name}`",
                    commits(ahead()?)
                ),
                Standing::Ahead => {
                    info!("push:   not offered: '{name}' is not tracked: name it with `-b {name}`")
                }
                Standing::Behind(n) => info!(
                    "push:   not offered: '{name}' is behind origin by {}, and its push would \
                     drop them: name it with `-b {name}`",
                    commits(n)
                ),
                Standing::Diverged(n) => info!(
                    "push:   not offered: '{name}' has diverged from origin, {} to send and {} \
                     only on origin, which its push would drop: name it with `-b {name}`",
                    commits(ahead()?),
                    commits(n)
                ),
            }
            lines += 1;
        }
        let loose = jj::cids_of(repo, "(::@- ~ ::bookmarks()) ~ root()")?.len();
        if loose > 0 {
            info!(
                "push:   {loose} commit{} below the working copy {} on no bookmark, so no push \
                 sends {}",
                if loose == 1 { "" } else { "s" },
                if loose == 1 { "is" } else { "are" },
                if loose == 1 { "it" } else { "them" }
            );
            lines += 1;
        }
        if lines == 0 {
            info!("push:   every bookmark is up to date with origin");
        }
    }
    if items.is_empty() {
        info!("push: nothing is offered, so nothing is sent");
    }
    Ok(items)
}

/// `--step`: pause between stages so the user can inspect the repos
/// before the next one runs. `--yes` passes the gates, and a non-tty
/// without it is an error rather than a hang.
fn step_gate(
    params: &PushParams,
    done: &str,
    next: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if !params.step {
        return Ok(());
    }
    if params.yes {
        debug!("push step: --yes skips step gate between {done} and {next}");
        return Ok(());
    }
    if !is_stdin_tty() {
        return Err("push: --step requires a tty (stdin is not interactive); \
                    add --yes to bypass step gates in non-interactive contexts"
            .into());
    }
    let answer = prompt(&format!(
        "push step: {done} done. Continue to {next}? [y/N] "
    ))?;
    let normalized = answer.trim().to_ascii_lowercase();
    if normalized != "y" && normalized != "yes" {
        return Err(format!("push: step gate declined after {done} (got {answer:?})").into());
    }
    Ok(())
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod integration_tests;
