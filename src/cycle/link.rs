//! `rung commit -r SCOPE=REVSET`: link the commits that the user names,
//! in place of the ones that `rung commit` finds.
//!
//! - `w=REVSET` names work commits, and `a=REVSET` agent commits. A scope
//!   that is not named is its repo's `@`, which is committed.
//! - Every work commit named links to every agent commit named, and each
//!   of those links back. A link is added, and none is removed.
//! - A single work commit with no link, one that `jj commit` made for
//!   example, also gets a rung's description. In a cycle its title is the
//!   current rung's, or the next one's when none is started.
//! - Any other commit named keeps its description. Only its trailers
//!   change.
//! - Every check is made before anything is written, and both repos are
//!   restored when a step fails.

use std::path::Path;

use log::info;

use super::rung::{ALONE, RungCommit, is_target};
use super::{CommitRung, cycle_bookmark, describe::Parts, marks, published_by_other};
use crate::commit::{Advance, CommitParams, Target};
use crate::context::Context;
use crate::desc_helpers::{Trailers, repo_url_for, with_trailers, wrap_body};
use crate::editor::{Ask, Editor};
use crate::jj;
use crate::pair::{Pair, Snapshots, with_more};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// The revsets `-r` gives, one for each scope at most.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    pub work: Option<String>,
    pub agent: Option<String>,
}

impl Links {
    /// Read the values of `-r`, `None` when there is none. A value with no
    /// scope is the work-repo's.
    pub fn parse(values: &[String]) -> Result<Option<Self>, String> {
        let mut links = Links {
            work: None,
            agent: None,
        };
        for value in values {
            // A revset may hold a `=` of its own, `remote_bookmarks(remote=x)`
            // for one, so only a scope's name before it is a scope.
            let (scope, revset) = match value.split_once('=') {
                Some((s @ ("w" | "work" | "a" | "agent"), revset)) => (&s[..1], revset),
                Some((s @ ("b" | "both" | "p" | "por"), _)) => {
                    return Err(format!(
                        "{ALONE} -r {value}: '{s}' is not one repo of the pair, and a revset is \
                         read in one: `w=` or `a=`"
                    ));
                }
                _ => ("w", value.as_str()),
            };
            if revset.trim().is_empty() {
                return Err(format!("{ALONE} -r {value}: the revset is blank"));
            }
            let slot = match scope {
                "a" => &mut links.agent,
                _ => &mut links.work,
            };
            if slot.replace(revset.to_string()).is_some() {
                return Err(format!(
                    "{ALONE} -r: '{scope}=' is given twice: join the revsets with ` | `"
                ));
            }
        }
        Ok((!values.is_empty()).then_some(links))
    }
}

/// What is left to do once `-r` is read.
pub(super) enum Next {
    /// Nothing: the commits are linked.
    Done,
    /// Commit as with no `-r`. The work commit names the agent commits
    /// given, or the ones it finds when there are none.
    Commit(Option<Vec<String>>),
}

/// Link the commits `links` names.
pub(super) fn link(ctx: &mut Context, rc: &RungCommit, links: &Links) -> Outcome<Next> {
    let c = &rc.rung;
    let Some((agent, true)) = &c.agent else {
        return Err(format!(
            "{ALONE} -r: it links the two repos of a dual workspace, so it takes -s b, the default"
        )
        .into());
    };
    if rc.land.is_some() || c.push {
        return Err(format!(
            "{ALONE} -r: the links stay on this machine for a look at them: `cycle push` or `cycle \
             land` sends them"
        )
        .into());
    }
    let pair = Pair {
        work: c.running.work.clone(),
        agent: agent.clone(),
    };
    crate::pair::refuse_conflicts(&pair.work, ALONE, "work")?;
    crate::pair::refuse_conflicts(&pair.agent, ALONE, "agent")?;
    let work = named(&pair.work, links.work.as_deref(), "w")?;
    let agents = named(&pair.agent, links.agent.as_deref(), "a")?;
    if let Some(agents) = &agents {
        let to = match &work {
            Some(work) => work.clone(),
            None => vec![jj::chid_of(&pair.work, "@")?],
        };
        may_rewrite_agent(ctx, &pair.agent, agents, &to, rc)?;
    }
    let Some(work) = work else {
        return Ok(Next::Commit(agents));
    };
    if let [one] = work.as_slice()
        && Trailers::of(&jj::desc_of(&pair.work, one)?)
            .ochids
            .is_empty()
    {
        by_hand(ctx, rc, &pair, one, agents)?;
        return Ok(Next::Done);
    }
    existing(ctx, c, &pair, &work, agents)?;
    Ok(Next::Done)
}

/// The change ids of the commits `revset` names in `repo`, oldest first.
/// `None` when there is no revset, or when it names `@` alone, which is
/// what a scope that is not named means.
fn named(repo: &Path, revset: Option<&str>, scope: &str) -> Outcome<Option<Vec<String>>> {
    let Some(revset) = revset else {
        return Ok(None);
    };
    let cids = jj::cids_of(repo, revset)
        .map_err(|e| format!("{ALONE} -r {scope}={revset}: in {}: {e}", repo.display()))?;
    let at = jj::cid_of(repo, "@")?;
    if cids.is_empty() {
        return Err(format!("{ALONE} -r {scope}={revset}: it names no commit").into());
    }
    if cids == [at.as_str()] {
        return Ok(None);
    }
    if cids.contains(&at) {
        return Err(format!(
            "{ALONE} -r {scope}={revset}: it names @ and other commits. Commit @ first, and then \
             link them"
        )
        .into());
    }
    let chids = cids.iter().map(|c| jj::chid_of(repo, c));
    Ok(Some(chids.collect::<Result<_, _>>()?))
}

/// The commits of `commits` that do not name each of `to` yet.
fn unlinked(repo: &Path, commits: &[String], to: &[String]) -> Outcome<Vec<String>> {
    let mut found = Vec::new();
    for at in commits {
        let desc = jj::desc_of(repo, at)?;
        if !to.iter().all(|id| crate::pair::names(&desc, id)) {
            found.push(at.clone());
        }
    }
    Ok(found)
}

/// Ask before the agent commits that need a link are rewritten, when one
/// is on `origin`, since the next push is then a forced one. `--yes`
/// answers, and with no terminal to ask it is refused.
fn may_rewrite_agent(
    ctx: &Context,
    agent: &Path,
    agents: &[String],
    to: &[String],
    rc: &RungCommit,
) -> Outcome<()> {
    let mut pushed = Vec::new();
    for at in unlinked(agent, agents, to)? {
        if crate::pair::is_published(agent, &at)? {
            pushed.push(at);
        }
    }
    if pushed.is_empty() {
        return Ok(());
    }
    let what = format!(
        "the agent commits {} are pushed, and their new links make the next push a forced one",
        pushed.join(", ")
    );
    if rc.yes || rc.rung.running.dry_run {
        info!("{ALONE} -r: {what}");
        return Ok(());
    }
    if !ctx.stdin_is_tty {
        return Err(format!(
            "{ALONE} -r: {what}, which asks, and stdin is not a terminal: --yes answers"
        )
        .into());
    }
    let answer = crate::common::prompt(&format!("{ALONE} -r: {what}. Rewrite them? [y/N] "))?;
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err(format!("{ALONE} -r: declined, so nothing is linked").into()),
    }
}

/// Give the work commit `at`, which has no link, a rung's description and
/// its links. Its text is what is given, else its own, else the user's
/// editor asks.
fn by_hand(
    ctx: &mut Context,
    rc: &RungCommit,
    pair: &Pair,
    at: &str,
    agents: Option<Vec<String>>,
) -> Outcome<()> {
    let own = Parts::of(&jj::desc_of(&pair.work, at)?);
    let in_cycle = super::rung::in_progress(&pair.work)?.is_some();
    // `jj commit` leaves the cycle's bookmark below the commit it makes, so
    // the bookmark is looked for from that commit.
    let mut running = rc.rung.running.clone();
    if in_cycle && super::known_bookmark(&running, ALONE)?.is_none() {
        let nearest = crate::squash_push::current_bookmark(&pair.work, at)
            .map_err(|e| format!("{ALONE} -r: {e} with --bookmark <NAME>"))?;
        running.bookmark = Some(nearest);
    }
    let rc = &RungCommit {
        rung: CommitRung {
            running,
            ..rc.rung.clone()
        },
        land: None,
        links: None,
        ..*rc
    };
    let c = &rc.rung;
    let title = match (in_cycle, &c.title) {
        (true, Some(_)) => {
            return Err(format!(
                "{ALONE} -r: a cycle is in progress, so the commit takes the current rung's \
                 title: leave --title out"
            )
            .into());
        }
        (true, None) => super::rung::current_or_next(c)?,
        (false, given) => given.clone().unwrap_or(own.title), // OK: none given, so its own
    };
    let body = c.body.clone().unwrap_or(own.body); // OK: none given, so its own
    let finish = |ctx: &mut Context, title: &str, body: &str| {
        describe_by_hand(ctx, rc, pair, at, agents, in_cycle, title, body)
    };
    if !title.is_empty() && !body.is_empty() {
        return finish(ctx, &title, &body);
    }
    let editor = Editor::for_command(
        ctx,
        &pair.work,
        c.running.dry_run,
        ALONE,
        "the commit has no body, so give --body, and --title when it has no title",
    )?;
    let ask = Ask {
        label: ALONE,
        title: &title,
        body: &body,
        help: crate::commit::EDIT_HELP,
        undone: "nothing is linked",
    };
    editor.ask(&ask, |new, body| {
        if in_cycle && new != title {
            return Err(format!(
                "{ALONE} -r: the text is titled '{new}', and the current rung is '{title}'"
            )
            .into());
        }
        if body.is_empty() {
            return Err(format!("{ALONE} -r: the text has a title and no body").into());
        }
        finish(ctx, &new, &wrap_body(&body))
    })
}

/// [`by_hand`], once the text is known: `vc-x1`'s commit of a draft, on the
/// cycle's bookmark, or the one `--bookmark` names, or the nearest.
#[allow(clippy::too_many_arguments)]
fn describe_by_hand(
    ctx: &mut Context,
    rc: &RungCommit,
    pair: &Pair,
    at: &str,
    agents: Option<Vec<String>>,
    in_cycle: bool,
    title: &str,
    body: &str,
) -> Outcome<()> {
    let c = &rc.rung;
    let work = pair.work.as_path();
    let bookmark = if in_cycle {
        cycle_bookmark(&c.running, ALONE)?
    } else if rc.bookmark {
        crate::open::bookmark_name(c.running.bookmark.as_deref(), Some(title))?
    } else {
        crate::squash_push::current_bookmark(work, at)
            .map_err(|e| format!("{ALONE} -r: {e} with --bookmark <NAME>"))?
    };
    if is_target(rc, &bookmark) {
        return Err(format!(
            "{ALONE} -r: '{bookmark}' is a target, and development is never done on one: \
             --bookmark makes one, the title's slug, or --bookmark <NAME>"
        )
        .into());
    }
    let exists = jj::local_bookmark_exists(work, &bookmark)?;
    if exists && !jj::matches(work, &format!("bookmarks(exact:\"{bookmark}\") & ::{at}"))? {
        return Err(format!(
            "{ALONE} -r: '{bookmark}' is not at or below {at}, so it is not moved there: \
             --bookmark <NAME> names another"
        )
        .into());
    }
    let body = match in_cycle {
        true => super::with_rung_pointer(body, title),
        false => body.to_string(),
    };
    let c = CommitRung {
        agent: Some((pair.agent.clone(), agents.is_none())),
        partners: agents,
        ..c.clone()
    };
    let params = CommitParams {
        advance: Advance::Off,
        rev: Some(at.to_string()),
        ..super::commit_params(&c, title.to_string(), body, bookmark.clone())
    };
    crate::commit::commit(ctx, &params)?;
    if c.running.dry_run {
        info!("{ALONE} -r: [dry-run] put '{bookmark}' on {at}, locally");
        return Ok(());
    }
    info!("{ALONE} -r: '{bookmark}' is on {at}, locally");
    ctx.session(work)?.bookmark_set(&bookmark, at)?;
    let opening = marks::obm(&bookmark);
    let marked = format!("bookmarks(exact:\"{opening}\") & ::{at}");
    if rc.bookmark && !jj::matches(work, &marked)? {
        ctx.session(work)?.bookmark_set(&opening, at)?;
    }
    Ok(())
}

/// Link work commits that keep their descriptions to `agents`, or to the
/// agent `@`, which is then committed.
fn existing(
    ctx: &mut Context,
    c: &CommitRung,
    pair: &Pair,
    work: &[String],
    agents: Option<Vec<String>>,
) -> Outcome<()> {
    let agent_at = jj::chid_of(&pair.agent, "@")?;
    let to = match &agents {
        Some(agents) => agents.clone(),
        None => vec![agent_at.clone()],
    };
    let changed = unlinked(&pair.work, work, &to)?;
    for at in &changed {
        if jj::desc_of(&pair.work, at)?.trim().is_empty() {
            return Err(format!(
                "{ALONE} -r: the work commit {at} has no description: `-r {at}` alone gives it one"
            )
            .into());
        }
    }
    if !changed.is_empty() {
        let own = match super::rung::in_progress(&pair.work)? {
            Some(_) => cycle_bookmark(&c.running, ALONE)?,
            None => marks::find(&pair.work, ALONE)?.unwrap_or_default(), // OK: no bookmark is ours
        };
        if published_by_other(&pair.work, &changed.join(" | "), &own)? {
            return Err(format!(
                "{ALONE} -r: a work commit named is reached by a remote bookmark other than the \
                 cycle's, its history published, and is never rewritten"
            )
            .into());
        }
    }
    let Some(agents) = agents else {
        return with_agent_at(ctx, c, pair, work, &agent_at);
    };
    if c.title.is_some() || c.body.is_some() {
        return Err(format!(
            "{ALONE} -r: every commit named keeps its description and only its links change: \
             leave --title and --body out"
        )
        .into());
    }
    in_snapshots(ctx, pair, c.running.dry_run, |ctx, dry_run| {
        add_links(
            ctx,
            &pair.work,
            work,
            &agents,
            &pair.agent,
            &agent_at,
            dry_run,
        )?;
        add_links(ctx, &pair.agent, &agents, work, &pair.work, "", dry_run)
    })
}

/// Commit the agent `@` as the partner of the work commits `work`, each
/// of which then names it. Its text is what is given, else the user's
/// editor asks, the last work commit's offered.
fn with_agent_at(
    ctx: &mut Context,
    c: &CommitRung,
    pair: &Pair,
    work: &[String],
    agent_at: &str,
) -> Outcome<()> {
    if jj::is_empty(&pair.agent, "@")? {
        return Err(format!(
            "{ALONE} -r: the agent @ is empty, so there is nothing to commit: `a=<REVSET>` names \
             agent commits"
        )
        .into());
    }
    // A work commit that names the agent @ already is linked back too.
    let waiting = crate::commit::pending_partners(&pair.work, "@", agent_at)?;
    let covers = with_more(work, &waiting, "").join(" | ");
    let finish = |ctx: &mut Context, title: String, body: String| {
        let params = CommitParams {
            target: Target::Agent(pair.clone()),
            advance: Advance::Line,
            covers: Some(covers),
            ..super::commit_params(c, title, body, String::new())
        };
        in_snapshots(ctx, pair, c.running.dry_run, |ctx, dry_run| {
            let to = [agent_at.to_string()];
            add_links(ctx, &pair.work, work, &to, &pair.agent, agent_at, dry_run)?;
            if dry_run {
                info!(
                    "{ALONE} -r: [dry-run] commit the agent @ {agent_at} as '{}', naming each",
                    params.title.as_deref().unwrap_or_default() // OK: given above
                );
                return Ok(());
            }
            crate::commit::commit(ctx, &params)
        })
    };
    if let (Some(title), Some(body)) = (&c.title, &c.body) {
        return finish(ctx, title.clone(), body.clone());
    }
    let editor = Editor::for_command(
        ctx,
        &pair.agent,
        c.running.dry_run,
        ALONE,
        "the agent @ is committed, so give --title and --body",
    )?;
    let last = match work.last() {
        Some(at) => Parts::of(&jj::desc_of(&pair.work, at)?),
        None => Parts::of(""),
    };
    let ask = Ask {
        label: ALONE,
        title: c.title.as_deref().unwrap_or(&last.title), // OK: none given, so one is offered
        body: c.body.as_deref().unwrap_or(&last.body),    // OK: none given, so one is offered
        help: crate::commit::EDIT_HELP,
        undone: "nothing is linked",
    };
    editor.ask(&ask, |title, body| match body.is_empty() {
        true => Err(format!("{ALONE} -r: the text has a title and no body").into()),
        false => finish(ctx, title, wrap_body(&body)),
    })
}

/// Run `steps`, and restore both repos when it fails.
fn in_snapshots(
    ctx: &mut Context,
    pair: &Pair,
    dry_run: bool,
    steps: impl FnOnce(&mut Context, bool) -> Outcome<()>,
) -> Outcome<()> {
    if dry_run {
        return steps(ctx, true);
    }
    let snapshots = Snapshots::take(pair)?;
    steps(ctx, false).inspect_err(|e| snapshots.restore(pair, ALONE, e.as_ref()))
}

/// Make each of `commits` in `repo` name each change of `to`, which are in
/// `other`. The change `last` stays the last one that a commit names.
pub(crate) fn add_links(
    ctx: &mut Context,
    repo: &Path,
    commits: &[String],
    to: &[String],
    other: &Path,
    last: &str,
    dry_run: bool,
) -> Outcome<()> {
    for at in unlinked(repo, commits, to)? {
        let desc = jj::desc_of(repo, &at)?;
        let old = Trailers::of(&desc);
        let new = Trailers {
            ochids: with_more(&old.ochids, to, last),
            orepo: match old.orepo {
                Some(orepo) => Some(orepo),
                None => repo_url_for(other)?,
            },
        };
        let title = desc.lines().next().unwrap_or_default(); // OK: no description, so no title
        let dry = if dry_run { "[dry-run] " } else { "" };
        info!(
            "{ALONE}: {dry}{at} '{title}' names {}",
            new.ochids.join(", ")
        );
        if !dry_run {
            ctx.session(repo)?
                .describe(&at, &with_trailers(&desc, &new))?;
        }
    }
    Ok(())
}
