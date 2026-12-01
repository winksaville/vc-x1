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
//! The command: `--bookmark` names the bookmark to send, `-r` the commit
//! whose one bookmark is sent, and with neither it is the nearest
//! bookmark at or below `@-`, in each repo of the scope. With `-s b`
//! `--bookmark` and `-r` name the work-repo's, and the agent-repo's is
//! its nearest.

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

/// The commit whose nearest bookmark push sends when none is named.
const WORK_COMMIT: &str = "@-";

/// The commits of `origin`, for a revset: what is on the remote.
const ON_ORIGIN: &str = "remote_bookmarks(remote=exact:\"origin\")";

/// CLI arguments for the `push` subcommand.
#[derive(Args, Debug)]
pub struct PushArgs {
    /// Retired: the bookmark, now `--bookmark`, or a revision, now
    /// `-r`, refused naming the one it was.
    #[arg(value_name = "RETIRED", hide = true)]
    pub retired: Option<String>,

    /// The commit whose one bookmark is sent [default: the nearest
    /// bookmark at or below `@-`]
    #[arg(short = 'r', long, value_name = "REV")]
    pub revision: Option<String>,

    /// The bookmark to send, from the commit it is on [default: the
    /// one at REV, or the nearest at or below `@-`]
    #[arg(long, value_name = "NAME")]
    pub bookmark: Option<String>,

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

    /// Pass the `--step` gates, and a forced push, without asking
    #[arg(short = 'y', long)]
    pub yes: bool,
}

/// Inputs to the push op, flat, owned, clap-free, straight over from
/// the flags.
pub struct PushParams {
    pub revision: Option<String>,
    pub bookmark: Option<String>,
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
            revision: a.revision.clone(),
            bookmark: a.bookmark.clone(),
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
    refusal("push", value, if is_bookmark { "--bookmark" } else { "-r" })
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
    /// `origin`'s is no ancestor: the push leaves its commits behind,
    /// answered yes before anything is sent.
    Forced,
}

/// A bookmark checked and ready to send.
#[derive(Debug)]
struct Checked {
    send: Send,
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
        .map(|s| check(ctx, s, opts))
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
    check_links(pair, work_bookmark, agent_bookmark, opts.cmd)?;
    push_bookmarks(
        ctx,
        &[
            Send::new(&pair.work, work_bookmark),
            Send::new(&pair.agent, agent_bookmark),
        ],
        opts,
    )
}

/// The commits `bookmark` would send: its ancestors `origin` lacks.
fn going_out(bookmark: &str) -> String {
    format!("(({ON_ORIGIN})..({bookmark})) ~ root()")
}

/// Check one bookmark before it is sent: it exists and is tracked, each
/// commit going out has a description and no conflict, and a push that
/// would be forced is warned of and answered as `opts.forced` says. A
/// dry run says a forced push would be asked about, and asks nothing.
fn check(
    ctx: &Context,
    send: &Send,
    opts: PushOpts,
) -> Result<Checked, Box<dyn std::error::Error>> {
    let (repo, name, cmd) = (send.repo.as_path(), send.bookmark.as_str(), opts.cmd);
    let at = repo.display();
    if !jj::local_bookmark_exists(repo, name)? {
        return Err(format!(
            "{cmd}: no bookmark '{name}' in {at}: a push sends a bookmark from the commit it is \
             on, and `vc-x1 bookmark create {name} <REV>` makes one"
        )
        .into());
    }
    crate::common::verify_tracking(repo, name)?;
    let out = going_out(name);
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
    let remote = format!("{name}@origin");
    let standing = if !jj::rev_exists(repo, &remote)? {
        Standing::New
    } else if jj::cid_of(repo, name)? == jj::cid_of(repo, &remote)? {
        Standing::UpToDate
    } else if let Some(why) = crate::common::forced_bookmark_push(repo, name, name)? {
        if opts.asked {
            // Warned of and answered yes before the caller's own work.
            debug!("{cmd}: the forced push of '{name}' was asked about already");
        } else {
            warn!("{cmd}: the push of '{name}' is forced, since {why}");
            if opts.dry_run {
                info!(
                    "{cmd}: [dry-run] would ask before the forced push of '{name}', unless --yes"
                );
            } else {
                crate::common::confirm_forced_push(cmd, name, &why, opts.forced, ctx.stdin_is_tty)?;
            }
        }
        Standing::Forced
    } else {
        Standing::Ahead
    };
    Ok(Checked {
        send: send.clone(),
        standing,
    })
}

/// Send one checked bookmark, or say there is nothing to send.
fn send(
    ctx: &mut Context,
    checked: &Checked,
    opts: PushOpts,
) -> Result<(), Box<dyn std::error::Error>> {
    let (repo, name, cmd) = (
        checked.send.repo.as_path(),
        checked.send.bookmark.as_str(),
        opts.cmd,
    );
    let at = repo.display();
    let dry = if opts.dry_run { "[dry-run] " } else { "" };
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
/// each work commit `work_bookmark` would send names, in its `ochid:`
/// trailer, agent commits that are on `origin` already or that
/// `agent_bookmark` sends with it. Refused otherwise, each fault named
/// with what mends it, before anything is sent. A work commit with no
/// trailer names none, so it passes. No bookmark is named here, `main`
/// among them.
pub(crate) fn check_links(
    pair: &Pair,
    work_bookmark: &str,
    agent_bookmark: &str,
    cmd: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if !jj::local_bookmark_exists(&pair.work, work_bookmark)?
        || !jj::local_bookmark_exists(&pair.agent, agent_bookmark)?
    {
        // A missing bookmark is `check`'s to refuse, by name.
        return Ok(());
    }
    let agent = pair.agent.as_path();
    let mut faults = Vec::new();
    for cid in jj::cids_of(&pair.work, &going_out(work_bookmark))? {
        let work = jj::cid_short_of(&pair.work, &cid)?;
        for ochid in extract_ochids(&jj::desc_of(&pair.work, &cid)?) {
            let id = extract_bare_id(&ochid);
            // OK: an id that does not resolve reads as one not there
            if !jj::rev_exists(agent, id).unwrap_or(false) {
                faults.push(format!(
                    "the work commit {work} names the agent change {id}, which is not in the \
                     agent-repo"
                ));
            } else if jj::matches(
                agent,
                &format!("({id}) & (::({agent_bookmark}) | ::({ON_ORIGIN}))"),
            )? {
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
                         bookmark, so no push sends it: `vc-x1 bookmark move {agent_bookmark} \
                         {id}` in the agent-repo puts '{agent_bookmark}' on it"
                    )
                } else {
                    format!(
                        "the work commit {work} names the agent commit {id}, which is on {} and \
                         not on '{agent_bookmark}', the agent bookmark this push sends",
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

/// Entry point for the `push` subcommand: resolve `-s` and `-R`, the
/// bookmark of each repo, and send them.
pub fn push(ctx: &mut Context, params: &PushParams) -> Result<(), Box<dyn std::error::Error>> {
    match &params.scope {
        RepoScope::Por => {
            let repos = crate::common::resolve_scoped_repos(&params.scope, params.repo.as_deref())?;
            let [repo] = repos.as_slice() else {
                return Err(format!("push -s p: expected one repo, got {}", repos.len()).into());
            };
            let bookmark = bookmark_for(repo, params)?;
            push_bookmarks(ctx, &[Send::new(repo, &bookmark)], opts(params))
        }
        RepoScope::Sides(sides) => {
            let pair = resolve_pair(params.repo.as_deref())?;
            push_in(ctx, &pair, sides, params)
        }
    }
}

/// How the command runs [`push_bookmarks`].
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
/// integration tests pass a fixture's pair. Everything is checked, the
/// links of both repos among it, before anything is sent.
pub(crate) fn push_in(
    ctx: &mut Context,
    pair: &Pair,
    sides: &Scope,
    params: &PushParams,
) -> Result<(), Box<dyn std::error::Error>> {
    // The dual-mode preflight: both repos' recorded topology agrees.
    crate::common::require_bot_dir(&pair.work)?;
    let opts = opts(params);
    let mut sends = Vec::new();
    if sides.has_work() {
        sends.push(Send::new(&pair.work, &bookmark_for(&pair.work, params)?));
    }
    if sides.is_both() {
        // `--bookmark` and `-r` are the work-repo's, so the agent-repo's
        // is its nearest.
        let agent = crate::squash_push::current_bookmark(&pair.agent, WORK_COMMIT)?;
        check_links(pair, &sends[0].bookmark, &agent, opts.cmd)?;
        sends.push(Send::new(&pair.agent, &agent));
    } else if sides.has_bot() {
        sends.push(Send::new(&pair.agent, &bookmark_for(&pair.agent, params)?));
    }
    let checked = sends
        .iter()
        .map(|s| check(ctx, s, opts))
        .collect::<Result<Vec<_>, _>>()?;
    for (i, c) in checked.iter().enumerate() {
        if i > 0 && !params.dry_run {
            step_gate(params, "the work-repo's push", "the agent-repo's push")?;
        }
        send(ctx, c, opts)?;
    }
    Ok(())
}

/// The bookmark of `repo` the command sends: the one `--bookmark`
/// names, which must be there, and at `-r` when both are given, else
/// the one bookmark at `-r`, else the nearest at or below `@-`. Push
/// makes no bookmark and moves none, so a name not there is refused.
fn bookmark_for(repo: &Path, params: &PushParams) -> Result<String, Box<dyn std::error::Error>> {
    let at = repo.display();
    let at_rev = match &params.revision {
        Some(rev) => {
            let cids = jj::cids_of(repo, rev)?;
            let [cid] = cids.as_slice() else {
                return Err(format!(
                    "push: -r '{rev}' resolves to {} commits in {at}, and it names one",
                    cids.len()
                )
                .into());
            };
            Some((rev, jj::local_bookmarks_at(repo, cid)?))
        }
        None => None,
    };
    match (&params.bookmark, at_rev) {
        (Some(name), at_rev) => {
            if !jj::local_bookmark_exists(repo, name)? {
                // OK: a failed lookup only loses the hint
                if jj::rev_exists(repo, name).unwrap_or(false) {
                    return Err(format!(
                        "push: '{name}' is a revision, not a bookmark name: `-r {name}` names \
                         the commit whose bookmark is sent, and `--bookmark` the bookmark"
                    )
                    .into());
                }
                return Err(format!(
                    "push: no bookmark '{name}' in {at}: a push sends a bookmark from the commit \
                     it is on, and `vc-x1 bookmark create {name} <REV>` makes one"
                )
                .into());
            }
            if let Some((rev, there)) = at_rev
                && !there.contains(name)
            {
                return Err(format!(
                    "push: bookmark '{name}' is not at -r '{rev}' in {at}: a push sends a \
                     bookmark from the commit it is on, and `vc-x1 bookmark move` moves one"
                )
                .into());
            }
            Ok(name.clone())
        }
        (None, Some((rev, there))) => match there.as_slice() {
            [one] => Ok(one.clone()),
            [] => Err(format!(
                "push: -r '{rev}' carries no bookmark in {at}, so there is none to send: \
                 `vc-x1 bookmark create <NAME> {rev}` makes one"
            )
            .into()),
            many => Err(format!(
                "push: -r '{rev}' carries several bookmarks in {at}: {}, so name the one with \
                 --bookmark",
                many.join(", ")
            )
            .into()),
        },
        (None, None) => crate::squash_push::current_bookmark(repo, WORK_COMMIT),
    }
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
