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
//! The command says what to send in three ways, each looked up in
//! every repo of the scope:
//!
//! - `-b <NAME>` sends that bookmark from the commit it is on, and
//!   `-b <NAME>=<REV>` puts it on a commit first, made there when the
//!   name is new, the one way a push moves a bookmark. Repeatable, and
//!   a comma-separated list.
//! - `-r <REVSET>` sends the bookmarks on those commits.
//! - With neither, a bare push lists what could be sent and asks once.
//!   Offered are every tracked bookmark ahead of `origin`, and one
//!   never pushed that is at or below the working copy. One never
//!   pushed that is elsewhere, or whose push is no forward move, is
//!   listed and sent only when named.

use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info, warn};

use crate::common::{ForcedPush, prompt};
use crate::context::Context;
use crate::desc_helpers::{extract_bare_id, extract_ochids};
use crate::jj::{self, Force};
use crate::options_flags::retired_positional::refusal;
use crate::options_flags::scope::SCOPE_DEFAULT;
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, Scope, repo_scope_parser,
};
use crate::pair::{Pair, resolve_pair};
use crate::subcommand::SubcommandRunner;

/// The commits of `origin`, for a revset: what is on the remote.
const ON_ORIGIN: &str = "remote_bookmarks(remote=exact:\"origin\")";

/// CLI arguments for the `push` subcommand.
#[derive(Args, Debug)]
pub struct PushArgs {
    /// Retired: the bookmark, now `--bookmark`, or a revision, now
    /// `-r`, refused naming the one it was.
    #[arg(value_name = "RETIRED", hide = true)]
    pub retired: Option<String>,

    /// Send the bookmarks on these commits, in each repo of the scope
    /// that has them. Repeatable
    #[arg(short = 'r', long, value_name = "REVSET")]
    pub revision: Vec<String>,

    /// Send this bookmark from the commit it is on, in each repo of the
    /// scope that has it. With `=<REV>` it is put on that commit first,
    /// made there when the name is new. Repeatable, and a
    /// comma-separated list [default: with no `-b` and no `-r`, list
    /// what could be sent and ask]
    // Clap puts one pair of brackets round a value name and cannot end
    // one in `]`, so `<NAME>[=<REV>]` is not to be had. The name closes
    // and reopens them, and the help reads `<NAME>|<NAME>=<REV>`.
    #[arg(
        short = 'b',
        long,
        value_name = "NAME>|<NAME>=<REV",
        value_delimiter = ','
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
        help = format!("Which repos: {REPO_SCOPE_FORMS} {SCOPE_DEFAULT}")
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
    /// Each `-r`, a revset whose bookmarks are sent.
    pub revisions: Vec<String>,
    /// Each `-b`, `NAME` or `NAME=REV`, the commas already split.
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
    /// The flags straight over; the retired positional is
    /// `to_params`'s to refuse.
    fn from(a: &PushArgs) -> Self {
        Self {
            revisions: a.revision.clone(),
            bookmarks: a.bookmark.clone(),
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

    /// Refuse the retired positional, else delegate to the
    /// `From<&PushArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        if let Some(value) = &self.retired {
            return Err(retired_refusal(self.repo.as_deref(), value));
        }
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

/// The refusal for the retired positional: `--bookmark` when `value`
/// is a bookmark in the repo push runs in, which is what it meant, else
/// `-r`, a revision being the other thing it could be.
fn retired_refusal(repo: Option<&Path>, value: &str) -> String {
    let repo = repo.unwrap_or(Path::new(".")); // OK: no -R is the current directory
    // OK: a failed lookup only loses the hint, so it reads as no bookmark
    let is_bookmark = jj::local_bookmark_exists(repo, value).unwrap_or(false);
    refusal("push", value, if is_bookmark { "-b" } else { "-r" })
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
    /// `origin`'s is no ancestor: the push leaves its commits behind.
    Forced,
}

/// Where `rev`, the commit `name` is on or is to be put on, stands
/// against `name@origin`.
fn standing(repo: &Path, name: &str, rev: &str) -> Result<Standing, Box<dyn std::error::Error>> {
    let remote = format!("{name}@origin");
    Ok(if !jj::rev_exists(repo, &remote)? {
        Standing::New
    } else if jj::cid_of(repo, rev)? == jj::cid_of(repo, &remote)? {
        Standing::UpToDate
    } else if crate::common::forced_bookmark_push(repo, name, rev)?.is_some() {
        Standing::Forced
    } else {
        Standing::Ahead
    })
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
struct Checked {
    item: Item,
    standing: Standing,
}

/// Send each bookmark to `origin` from the commit it is on, every one
/// checked, and a forced push answered, before any is sent. It makes no
/// commit, rewrites none, and moves no bookmark.
pub(crate) fn push_bookmarks(
    ctx: &mut Context,
    sends: &[Send],
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    let checked = sends
        .iter()
        .map(|s| {
            check(
                ctx,
                &Item {
                    send: s.clone(),
                    place: None,
                },
                opts,
            )
        })
        .collect::<Result<Vec<_>, _>>()?;
    for c in &checked {
        send(ctx, c, opts)?;
    }
    Ok(())
}

/// A push of both repos: the links between them checked, then the work
/// bookmark and the agent bookmark sent, the work-repo first, since it
/// is the shared one and so the push likely refused.
pub(crate) fn push_pair(
    ctx: &mut Context,
    pair: &Pair,
    work_bookmark: &str,
    agent_bookmark: &str,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    // A missing bookmark is `check`'s to refuse, by name.
    if jj::local_bookmark_exists(&pair.work, work_bookmark)?
        && jj::local_bookmark_exists(&pair.agent, agent_bookmark)?
    {
        check_links(
            pair,
            &[work_bookmark.to_string()],
            &[agent_bookmark.to_string()],
            opts.cmd,
        )?;
    }
    push_bookmarks(
        ctx,
        &[
            Send::new(&pair.work, work_bookmark),
            Send::new(&pair.agent, agent_bookmark),
        ],
        opts,
    )
}

/// The commits `revs` would send: their ancestors `origin` lacks.
fn going_out(revs: &[&str]) -> String {
    format!("(({ON_ORIGIN})..({})) ~ root()", revs.join(" | "))
}

/// Ask a yes-or-no `question`, as `forced` says: `Yes` passes, `Refuse`
/// is an error, and `Ask` prompts at a terminal, an error without one
/// or on a no. `refused` says what is not done. Called before anything
/// changes, so every error leaves the repos as they were.
fn ask(
    ctx: &Context,
    cmd: &str,
    question: &str,
    refused: &str,
    forced: ForcedPush,
) -> Result<(), Box<dyn std::error::Error>> {
    match forced {
        ForcedPush::Yes => Ok(()),
        ForcedPush::Refuse => Err(format!("{cmd}: {refused}, so nothing is changed").into()),
        ForcedPush::Ask if !ctx.stdin_is_tty => Err(format!(
            "{cmd}: {refused}, so nothing is changed: --yes answers yes, or run it at a \
             terminal to be asked"
        )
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
    } else if standing == Standing::Forced || backward {
        let mut why = Vec::new();
        if let Some(p) = item.place.as_ref().filter(|p| !p.forward) {
            why.push(format!(
                "'{name}' is at {} in {at}, which is no ancestor of {}, where it would be put",
                shorts(&p.from),
                short(&p.to)
            ));
        }
        if standing == Standing::Forced {
            why.push(format!(
                "{name}@origin is no ancestor of the commit sent, so the push is forced"
            ));
        }
        let why = why.join(", and ");
        warn!("{cmd}: the push of '{name}' is not a forward move, since {why}");
        if opts.dry_run {
            info!("{cmd}: [dry-run] would ask before the push of '{name}', unless --yes");
        } else {
            ask(
                ctx,
                cmd,
                &format!("push '{name}' although it is not a forward move?"),
                &format!("the push of '{name}' would be forced, not a forward move, since {why}"),
                opts.forced,
            )?;
        }
    }
    Ok(Checked {
        item: item.clone(),
        standing,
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

/// Send one checked bookmark, put on its commit first when `=<REV>`
/// asked, or say there is nothing to send.
fn send(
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
        Standing::Forced => {
            info!("{cmd}: {dry}push '{name}' to origin from {at}, forced");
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
pub(crate) fn check_links(
    pair: &Pair,
    work_revs: &[String],
    agent_revs: &[String],
    cmd: &str,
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
                     agent-repo's working copy, not committed yet: `vc-x1 commit -s a --covers \
                     <REVSET>` commits it"
                ));
            } else {
                let on = jj::local_bookmarks_at(agent, &format!("bookmarks() & ({id})::"))?;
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
            push_repos(ctx, std::slice::from_ref(repo), None, params)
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
        repos.push(pair.work.clone());
    }
    if sides.has_bot() {
        repos.push(pair.agent.clone());
    }
    push_repos(ctx, &repos, sides.is_both().then_some(pair), params)
}

/// The command over the repos of its scope, the work-repo first, with
/// the `pair` when both are in it. Everything is checked, the links of
/// both repos among it, and every question answered, before a bookmark
/// is put anywhere or sent.
fn push_repos(
    ctx: &mut Context,
    repos: &[PathBuf],
    pair: Option<&Pair>,
    params: &PushParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let opts = opts(params);
    let named = !params.bookmarks.is_empty() || !params.revisions.is_empty();
    let items = if named {
        select(repos, params)?
    } else {
        offer(repos)?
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
        check_links(pair, &revs(&pair.work), &revs(&pair.agent), opts.cmd)?;
    }
    let checked = items
        .iter()
        .map(|i| check(ctx, i, opts))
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

/// What `-b` and `-r` name, in the repos of the scope, the work-repo's
/// first. Each is looked up in every repo: a name or a revset one repo
/// lacks is said and skipped there, and one no repo has is refused, so
/// a mistyped one never passes.
fn select(repos: &[PathBuf], params: &PushParams) -> Result<Vec<Item>, Box<dyn std::error::Error>> {
    let mut found: Vec<Item> = Vec::new();
    let mut add = |item: Item| {
        match found.iter_mut().find(|f| f.send == item.send) {
            // The same bookmark named twice: a placement wins.
            Some(f) if item.place.is_some() => *f = item,
            Some(_) => {}
            None => found.push(item),
        }
    };
    let among = |repos: &[PathBuf]| {
        repos
            .iter()
            .map(|r| r.display().to_string())
            .collect::<Vec<_>>()
            .join(" or ")
    };
    for spec in &params.bookmarks {
        let (name, rev) = match spec.split_once('=') {
            Some((name, rev)) => (name.trim(), Some(rev.trim())),
            None => (spec.trim(), None),
        };
        if name.is_empty() || rev.is_some_and(str::is_empty) {
            return Err(format!(
                "push: -b '{spec}' is not `<NAME>` or `<NAME>=<REV>`: a part is empty"
            )
            .into());
        }
        let mut any = false;
        for repo in repos {
            let at = repo.display();
            let Some(rev) = rev else {
                if jj::local_bookmark_exists(repo, name)? {
                    any = true;
                    add(Item {
                        send: Send::new(repo, name),
                        place: None,
                    });
                } else if repos.len() > 1 {
                    info!("push: no bookmark '{name}' in {at}, so none is sent from there");
                }
                continue;
            };
            // OK: a revision one repo lacks reads as none there
            let cids = jj::cids_of(repo, rev).unwrap_or_default();
            let to = match cids.as_slice() {
                [one] => one.clone(),
                [] => {
                    if repos.len() > 1 {
                        info!(
                            "push: '{rev}' names no commit in {at}, so '{name}' is not put there"
                        );
                    }
                    continue;
                }
                many => {
                    return Err(format!(
                        "push: -b '{spec}': '{rev}' names {} commits in {at}, and a bookmark is \
                         put on one",
                        many.len()
                    )
                    .into());
                }
            };
            any = true;
            let here = format!("bookmarks(exact:{name:?})");
            let from = match jj::local_bookmark_exists(repo, name)? {
                true => jj::cids_of(repo, &here)?,
                false => Vec::new(),
            };
            let place = if from.as_slice() == [to.clone()] {
                // Already there, so it is sent as it stands.
                None
            } else {
                Some(Place {
                    forward: from.is_empty() || !jj::matches(repo, &format!("{here} ~ ::{to}"))?,
                    to,
                    from,
                })
            };
            add(Item {
                send: Send::new(repo, name),
                place,
            });
        }
        if !any {
            return Err(match rev {
                Some(rev) => format!(
                    "push: -b '{spec}': '{rev}' names no commit in {}, so there is nowhere to \
                     put '{name}'",
                    among(repos)
                ),
                // OK: a failed lookup only loses the hint
                None if repos
                    .iter()
                    .any(|r| jj::rev_exists(r, name).unwrap_or(false)) =>
                {
                    format!(
                        "push: '{name}' is a revision, not a bookmark name: `-r {name}` sends the \
                         bookmarks on a commit, and `-b <NAME>={name}` puts one there first"
                    )
                }
                None => format!(
                    "push: no bookmark '{name}' in {}: `-b {name}=<REV>` puts it on a commit and \
                     sends it",
                    among(repos)
                ),
            }
            .into());
        }
    }
    for revset in &params.revisions {
        let (mut commits, mut any) = (false, false);
        for repo in repos {
            // OK: a revset one repo cannot resolve reads as none there
            if jj::cids_of(repo, revset).unwrap_or_default().is_empty() {
                continue;
            }
            commits = true;
            for name in jj::local_bookmarks_at(repo, &format!("({revset})"))? {
                any = true;
                add(Item {
                    send: Send::new(repo, &name),
                    place: None,
                });
            }
        }
        if !commits {
            return Err(format!("push: -r '{revset}' names no commit in {}", among(repos)).into());
        }
        if !any {
            return Err(format!(
                "push: -r '{revset}' carries no bookmark in {}, so there is none to send: `-b \
                 <NAME>={revset}` puts one there and sends it",
                among(repos)
            )
            .into());
        }
    }
    // The work-repo's first, as the repos are ordered.
    let mut items = Vec::with_capacity(found.len());
    for repo in repos {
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
            let count = |n: usize| format!("{n} commit{}", if n == 1 { "" } else { "s" });
            match standing(repo, &name, &name)? {
                Standing::UpToDate => continue,
                Standing::Ahead if jj::has_tracked_remote(repo, &name, "origin")? => {
                    info!("push:   '{name}' is ahead of origin by {}", count(ahead()?));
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
                        count(ahead()?)
                    );
                    items.push(Item {
                        send: Send::new(repo, &name),
                        place: None,
                    });
                }
                Standing::New => info!(
                    "push:   not offered: '{name}' was never pushed and is not below the working \
                     copy, {} to send: name it with `-b {name}`",
                    count(ahead()?)
                ),
                Standing::Ahead => {
                    info!("push:   not offered: '{name}' is not tracked: name it with `-b {name}`")
                }
                Standing::Forced => info!(
                    "push:   not offered: the push of '{name}' is no forward move, {name}@origin \
                     being no ancestor of it: name it with `-b {name}`"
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
