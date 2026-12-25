//! `rung link -r w=REVSET -r a=REVSET`: link commits that exist already.
//!
//! - `w=REVSET` names work commits, and `a=REVSET` agent commits. Both are
//!   needed, since a side left out would be a guess.
//! - Every work commit named links to every agent commit named, and each
//!   of those links back. They link to nothing else: a link that one has
//!   to another commit is removed, on both sides.
//! - Each link removed is said, and so is a commit left with none.
//! - Only the trailers change. No commit is made, no text is changed, and
//!   no bookmark is moved to another commit.
//! - An `@` is refused, since `rung commit` commits it and links it.
//! - Every check is made before anything is written, and both repos are
//!   restored when a step fails.

use std::path::Path;

use log::{info, warn};

use super::{Running, known_bookmark, published_by_other};
use crate::context::Context;
use crate::desc_helpers::{Trailers, extract_bare_id, repo_url_for, with_trailers};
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
    let new_work = relinked(&pair.work, &work, &agents)?;
    let new_agents = relinked(&pair.agent, &agents, &work)?;
    if new_work.is_empty() && new_agents.is_empty() {
        info!(
            "{LABEL}: the commits named are linked to each other already, and to no other, so \
             nothing is changed"
        );
        return Ok(());
    }
    may_rewrite_work(l, &new_work)?;
    may_rewrite_agent(ctx, l, &new_agents)?;
    in_snapshots(ctx, &pair, l.running.dry_run, LABEL, |ctx, dry_run| {
        write_links(ctx, &pair.work, "work", &new_work, &pair.agent, dry_run)?;
        write_links(ctx, &pair.agent, "agent", &new_agents, &pair.work, dry_run)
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

/// A commit whose links change.
struct Relink {
    chid: String,
    desc: String,
    /// The `ochid:` values it is to have.
    ochids: Vec<String>,
    /// The changes that it names no more.
    removed: Vec<String>,
}

/// The commits of `repo` whose links change when `named` are linked to
/// `to`, which are in the other repo, and to nothing else: those of
/// `named` that name anything but `to`, and every other commit that names
/// one of `to`.
fn relinked(repo: &Path, named: &[String], to: &[String]) -> Outcome<Vec<Relink>> {
    let is_to = |ochid: &String| to.iter().any(|id| extract_bare_id(ochid) == id);
    let mut found = Vec::new();
    let mut add = |chid: &str, keep: &dyn Fn(&String) -> bool, more: &[String]| -> Outcome<()> {
        let desc = jj::desc_of(repo, chid)?;
        let old = Trailers::of(&desc).ochids;
        let (kept, removed): (Vec<_>, Vec<_>) = old.iter().cloned().partition(keep);
        let ochids = with_more(&kept, more, "");
        if ochids != old {
            found.push(Relink {
                chid: chid.to_string(),
                desc,
                ochids,
                removed,
            });
        }
        Ok(())
    };
    for chid in named {
        add(chid, &is_to, to)?;
    }
    let search: Vec<String> = to
        .iter()
        .map(|id| format!("description(substring:\"{id}\")"))
        .collect();
    let mut seen = named.to_vec();
    for cid in jj::cids_of(repo, &search.join(" | "))? {
        let chid = jj::chid_of(repo, &cid)?;
        if !seen.contains(&chid) {
            add(&chid, &|ochid| !is_to(ochid), &[])?;
            seen.push(chid);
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
fn may_rewrite_work(l: &RungLink, changed: &[Relink]) -> Outcome<()> {
    for c in changed {
        if is_history(&l.running, std::slice::from_ref(&c.chid), LABEL)? {
            return Err(format!(
                "{LABEL}: the links of the work commit {} would change, and it is reached by a \
                 remote bookmark other than the cycle's, its history published, so it is never \
                 rewritten. When that bookmark is your own draft, --bookmark <NAME> names it",
                c.chid
            )
            .into());
        }
    }
    Ok(())
}

/// Ask before the agent commits whose links change are rewritten, when one
/// is on `origin`, since the next push is then a forced one. `--yes`
/// answers, and with no terminal to ask it is refused.
fn may_rewrite_agent(ctx: &Context, l: &RungLink, changed: &[Relink]) -> Outcome<()> {
    let mut pushed = Vec::new();
    for c in changed {
        if crate::pair::is_published(&l.agent, &c.chid)? {
            pushed.push(c.chid.clone());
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

/// Give each of `commits`, which are in the `side` repo `repo`, its new
/// links to the repo `other`.
fn write_links(
    ctx: &mut Context,
    repo: &Path,
    side: &str,
    commits: &[Relink],
    other: &Path,
    dry_run: bool,
) -> Outcome<()> {
    let dry = if dry_run { "[dry-run] " } else { "" };
    let ids = |ochids: &[String]| -> String {
        let bare: Vec<&str> = ochids.iter().map(|o| extract_bare_id(o)).collect();
        bare.join(", ")
    };
    for c in commits {
        let title = c.desc.lines().next().unwrap_or_default(); // OK: no description, so no title
        let what = format!("{LABEL}: {dry}the {side} commit {} '{title}'", c.chid);
        if !c.removed.is_empty() {
            info!("{what} names {} no more", ids(&c.removed));
        }
        // The `orepo:` says which repo the links are to, so it goes with
        // the last of them.
        let orepo = match (c.ochids.is_empty(), Trailers::of(&c.desc).orepo) {
            (true, _) => {
                warn!("{what} has no link now");
                None
            }
            (false, Some(orepo)) => Some(orepo),
            (false, None) => repo_url_for(other)?,
        };
        if !c.ochids.is_empty() {
            info!("{what} names {}", ids(&c.ochids));
        }
        if !dry_run {
            let new = Trailers::new(orepo, c.ochids.clone());
            ctx.session(repo)?
                .describe(&c.chid, &with_trailers(&c.desc, &new))?;
        }
    }
    Ok(())
}
