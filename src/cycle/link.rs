//! `rung link -r w=REVSET -r a=REVSET`: link commits that exist already.
//!
//! - `w=REVSET` names work commits, and `a=REVSET` agent commits. Both are
//!   needed, since a side left out would be a guess.
//! - Every work commit named links to every agent commit named, and each
//!   of those links back. A link is added, and none is removed.
//! - Only the trailers change. No commit is made, no text is changed, and
//!   no bookmark is moved to another commit.
//! - An `@` is refused, since `rung commit` commits it and links it.
//! - Every check is made before anything is written, and both repos are
//!   restored when a step fails.

use std::path::Path;

use log::info;

use super::{Running, known_bookmark, published_by_other};
use crate::context::Context;
use crate::desc_helpers::{Trailers, repo_url_for, with_trailers};
use crate::jj;
use crate::pair::{Pair, Snapshots, with_more};

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// `rung link`, as its messages name it.
const LABEL: &str = "rung link";

/// The revsets that `-r` gives, one for each side.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Links {
    pub work: String,
    pub agent: String,
}

/// `rung link`'s inputs.
#[derive(Debug)]
pub struct RungLink {
    pub running: Running,
    pub agent: std::path::PathBuf,
    pub links: Links,
    /// Whether the rewrite of a pushed agent commit is answered.
    pub yes: bool,
}

impl Links {
    /// Read the values of `-r`, one for each side.
    pub fn parse(values: &[String]) -> Result<Self, String> {
        let (mut work, mut agent) = (None, None);
        for value in values {
            // A revset may hold a `=` of its own, `remote_bookmarks(remote=x)`
            // for one, so only a side's name before it is a side.
            let (side, slot, revset) = match value.split_once('=') {
                Some(("w" | "work", revset)) => ("w", &mut work, revset),
                Some(("a" | "agent", revset)) => ("a", &mut agent, revset),
                _ => {
                    return Err(format!(
                        "{LABEL} -r {value}: it does not say whose commits these are: \
                         `w=<REVSET>` is the work repo's, and `a=<REVSET>` the agent repo's"
                    ));
                }
            };
            if revset.trim().is_empty() {
                return Err(format!("{LABEL} -r {value}: the revset is blank"));
            }
            if slot.replace(revset.to_string()).is_some() {
                return Err(format!(
                    "{LABEL} -r: '{side}=' is given twice: join the revsets with ` | `"
                ));
            }
        }
        match (work, agent) {
            (Some(work), Some(agent)) => Ok(Links { work, agent }),
            (None, _) => Err(format!("{LABEL}: no work commits are named: -r w=<REVSET>")),
            (_, None) => Err(format!(
                "{LABEL}: no agent commits are named: -r a=<REVSET>"
            )),
        }
    }
}

/// Link the commits that `l` names, each work commit to each agent commit
/// and back.
pub(super) fn link(ctx: &mut Context, l: &RungLink) -> Outcome<()> {
    let pair = Pair {
        work: l.running.work.clone(),
        agent: l.agent.clone(),
    };
    crate::pair::refuse_conflicts(&pair.work, LABEL, "work")?;
    crate::pair::refuse_conflicts(&pair.agent, LABEL, "agent")?;
    let work = named(&pair.work, &l.links.work, "w")?;
    let agents = named(&pair.agent, &l.links.agent, "a")?;
    let new_work = unlinked(&pair.work, &work, &agents)?;
    let new_agents = unlinked(&pair.agent, &agents, &work)?;
    if new_work.is_empty() && new_agents.is_empty() {
        info!("{LABEL}: the commits named are linked already, so nothing is changed");
        return Ok(());
    }
    may_rewrite_work(l, &new_work)?;
    may_rewrite_agent(ctx, l, &new_agents)?;
    // The agent `@` stays the last one that a work commit names, since a
    // command that asks where the partner stands reads the last.
    let agent_at = jj::chid_of(&pair.agent, "@")?;
    let dry_run = l.running.dry_run;
    in_snapshots(ctx, &pair, dry_run, LABEL, |ctx, dry_run| {
        add_links(
            ctx,
            &pair.work,
            &new_work,
            &agents,
            &pair.agent,
            &agent_at,
            dry_run,
        )?;
        add_links(
            ctx,
            &pair.agent,
            &new_agents,
            &work,
            &pair.work,
            "",
            dry_run,
        )
    })
}

/// The change ids of the commits `revset` names in `repo`, oldest first,
/// refused when there is none, or when one is `@` or has no description.
fn named(repo: &Path, revset: &str, side: &str) -> Outcome<Vec<String>> {
    let given = format!("{LABEL} -r {side}={revset}");
    let cids =
        jj::cids_of(repo, revset).map_err(|e| format!("{given}: in {}: {e}", repo.display()))?;
    if cids.is_empty() {
        return Err(format!("{given}: it names no commit").into());
    }
    if cids.contains(&jj::cid_of(repo, "@")?) {
        return Err(format!(
            "{given}: it names @, and only commits made already are linked: `rung commit -s \
             {side}` commits @, which is then @-"
        )
        .into());
    }
    let mut chids = Vec::new();
    for cid in &cids {
        let chid = jj::chid_of(repo, cid)?;
        if jj::desc_of(repo, cid)?.trim().is_empty() {
            return Err(format!(
                "{given}: {chid} has no description, so its trailers would be all of it: give it \
                 one first"
            )
            .into());
        }
        chids.push(chid);
    }
    Ok(chids)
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

/// Whether one of the work commits `commits` is published: jj counts it
/// immutable, or a remote bookmark other than the cycle's reaches it.
pub(super) fn is_history(r: &Running, commits: &[String], label: &str) -> Outcome<bool> {
    let work = r.work.as_path();
    let own = known_bookmark(r, label)?.unwrap_or_default(); // OK: no bookmark is ours
    let mut published = published_by_other(work, &commits.join(" | "), &own)?;
    for at in commits {
        published |= jj::is_immutable(work, at)?;
    }
    Ok(published)
}

/// Refuse to rewrite the work commits `changed` when one is
/// published, [`is_history`].
fn may_rewrite_work(l: &RungLink, changed: &[String]) -> Outcome<()> {
    if changed.is_empty() {
        return Ok(());
    }
    match is_history(&l.running, changed, LABEL)? {
        true => Err(format!(
            "{LABEL} -r w={}: a work commit named is reached by a remote bookmark other than the \
             cycle's, its history published, and is never rewritten",
            l.links.work
        )
        .into()),
        false => Ok(()),
    }
}

/// Ask before the agent commits that need a link are rewritten, when one
/// is on `origin`, since the next push is then a forced one. `--yes`
/// answers, and with no terminal to ask it is refused.
fn may_rewrite_agent(ctx: &Context, l: &RungLink, changed: &[String]) -> Outcome<()> {
    let mut pushed = Vec::new();
    for at in changed {
        if crate::pair::is_published(&l.agent, at)? {
            pushed.push(at.clone());
        }
    }
    if pushed.is_empty() {
        return Ok(());
    }
    let what = format!(
        "the agent commits {} are pushed, and their new links make the next push a forced one",
        pushed.join(", ")
    );
    if l.yes || l.running.dry_run {
        info!("{LABEL}: {what}");
        return Ok(());
    }
    if !ctx.stdin_is_tty {
        return Err(format!(
            "{LABEL}: {what}, which asks, and stdin is not a terminal: --yes answers"
        )
        .into());
    }
    let answer = crate::common::prompt(&format!("{LABEL}: {what}. Rewrite them? [y/N] "))?;
    match answer.trim().to_ascii_lowercase().as_str() {
        "y" | "yes" => Ok(()),
        _ => Err(format!("{LABEL}: declined, so nothing is linked").into()),
    }
}

/// Run `steps`, and restore both repos when it fails.
pub(super) fn in_snapshots(
    ctx: &mut Context,
    pair: &Pair,
    dry_run: bool,
    label: &str,
    steps: impl FnOnce(&mut Context, bool) -> Outcome<()>,
) -> Outcome<()> {
    if dry_run {
        return steps(ctx, true);
    }
    let snapshots = Snapshots::take(pair)?;
    steps(ctx, false).inspect_err(|e| snapshots.restore(pair, label, e.as_ref()))
}

/// Make each of `commits` in `repo` name each change of `to`, which are in
/// `other`. The change `last` stays the last one that a commit names.
fn add_links(
    ctx: &mut Context,
    repo: &Path,
    commits: &[String],
    to: &[String],
    other: &Path,
    last: &str,
    dry_run: bool,
) -> Outcome<()> {
    for at in commits {
        let desc = jj::desc_of(repo, at)?;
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
            "{LABEL}: {dry}{at} '{title}' names {}",
            new.ochids.join(", ")
        );
        if !dry_run {
            ctx.session(repo)?
                .describe(at, &with_trailers(&desc, &new))?;
        }
    }
    Ok(())
}
