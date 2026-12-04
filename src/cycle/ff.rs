//! `cycle ff`: the fast-forward of a Land, and nothing else.
//!
//! The work target is moved to the cycle's closing, or to a rev given,
//! by `bookmark move`'s code, whose refusal of a move backward or
//! sideways is the fast-forward check, and the cycle's bookmark is
//! deleted locally by `bookmark delete`'s. No commit is made or
//! rewritten, no file changes, and nothing is pushed: the agent `main`,
//! which every agent commit already moves, is checked at the partner and
//! never moved, and the bookmark's delete on `origin` is the push's.
//!
//! The step is [`check`], which refuses before anything moves, and
//! [`run`], so a sequence runs every step's checks first.

use std::path::{Path, PathBuf};

use log::info;

use super::{Running, record};
use crate::context::Context;
use crate::jj;

const LABEL: &str = "cycle ff";

/// `cycle ff`'s inputs: the cycle, the agent repo of a dual workspace,
/// the target, and the rev it moves to, the cycle's closing when none.
#[derive(Debug, Clone)]
pub struct FfCycle {
    pub running: Running,
    pub agent: Option<PathBuf>,
    pub dest: String,
    pub rev: Option<String>,
}

/// What [`check`] found: the commit the target moves to, the target's
/// commit now, and the cycle's bookmark to delete, none when there is
/// none.
#[derive(Debug, Clone)]
pub struct FfPlan {
    pub tip: String,
    pub at: String,
    pub source: Option<String>,
}

/// The fast-forward: [`check`], then [`run`].
pub fn ff(ctx: &mut Context, f: &FfCycle) -> Result<(), Box<dyn std::error::Error>> {
    let plan = check(f)?;
    run(ctx, f, &plan)
}

/// Every refusal of the fast-forward, made before anything moves: the
/// cycle closed when no rev is given, the target a local bookmark and an
/// ancestor of the rev, no conflicted commit in the range moved, and in a
/// dual workspace the agent `main` at the rev's partner or above it.
pub fn check(f: &FfCycle) -> Result<FfPlan, Box<dyn std::error::Error>> {
    let work = f.running.work.as_path();
    let dest = f.dest.as_str();
    if !jj::local_bookmark_exists(work, dest)? {
        return Err(format!(
            "{LABEL}: '{dest}' is not a local bookmark in {}, and a fast-forward moves one",
            work.display()
        )
        .into());
    }
    let (tip, source) = match &f.rev {
        Some(rev) => {
            let tip = crate::land::resolve_tip(work, LABEL, rev)?;
            let source = match &f.running.bookmark {
                Some(named) => Some(named.clone()),
                None => crate::land::cycle_bookmark(work, LABEL, "--bookmark", rev, dest, &tip)?,
            };
            (tip, source)
        }
        None => {
            let source = closed_source(f)?;
            (
                crate::land::resolve_tip(work, LABEL, &source)?,
                Some(source),
            )
        }
    };
    if source.as_deref() == Some(dest) {
        return Err(format!(
            "{LABEL}: the cycle's bookmark and the target are both '{dest}', and a fast-forward \
             moves the one onto the other: name the cycle's, --bookmark <NAME>"
        )
        .into());
    }
    let at = jj::cid_of(work, dest)?;
    if !jj::matches(work, &format!("{at} & ::{tip}"))? {
        return Err(moved(dest, &at).into());
    }
    let conflicted = jj::cids_of(work, &format!("({at}..{tip}) & conflicts()"))?;
    if !conflicted.is_empty() {
        return Err(format!(
            "{LABEL}: the commits '{dest}' would move over hold conflicts, {}, and a \
             fast-forward carries them onto it: resolve them first",
            conflicted
                .iter()
                .map(|c| short(c))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .into());
    }
    if let Some(agent) = &f.agent {
        check_agent_main(work, agent, &tip)?;
    }
    Ok(FfPlan { tip, at, source })
}

/// The fast-forward, checked already by [`check`]: the target moved to
/// the tip by `bookmark move`'s code, then the cycle's bookmark deleted
/// locally by `bookmark delete`'s, its `origin` side left to the push.
pub fn run(ctx: &mut Context, f: &FfCycle, p: &FfPlan) -> Result<(), Box<dyn std::error::Error>> {
    let work = f.running.work.as_path();
    let dry = f.running.dry_run;
    if p.at == p.tip {
        info!(
            "{LABEL}: '{}' is at {} already, so nothing moves",
            f.dest,
            short(&p.tip)
        );
    } else {
        info!(
            "{LABEL}: fast-forward '{}' from {} to {}, locally",
            f.dest,
            short(&p.at),
            short(&p.tip)
        );
        crate::bookmark::mv::move_bookmark(
            ctx,
            &crate::bookmark::mv::MoveBookmarkParams {
                repos: vec![work.to_path_buf()],
                bookmark: f.dest.clone(),
                target: p.tip.clone(),
                allow_backwards: false,
                dry_run: dry,
            },
        )?;
    }
    if let Some(source) = &p.source {
        crate::bookmark::delete::delete_bookmark(
            ctx,
            work,
            source,
            Some(crate::bookmark::delete::Keep::Remote),
            dry,
        )?;
    }
    info!(
        "{LABEL}: done, locally: `vc-x1 cycle push -s {}` publishes '{}'",
        if f.agent.is_some() { "b" } else { "p" },
        f.dest
    );
    Ok(())
}

/// The cycle's bookmark when no rev is given: a cycle in progress is
/// refused, since a fast-forward is of a closing, and the bookmark is
/// `--bookmark`'s, else the slug of the title `## Closed` holds, else the
/// one local bookmark besides the target.
fn closed_source(f: &FfCycle) -> Result<String, Box<dyn std::error::Error>> {
    let work = f.running.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let todo = match path.is_file() {
        true => Some(std::fs::read_to_string(&path)?),
        false => None,
    };
    if let Some(running) = todo.as_deref().and_then(|t| record::cycle_title(t).ok()) {
        return Err(format!(
            "{LABEL}: the cycle '{running}' is in progress in {}, and a fast-forward is of a \
             closing: `cycle close {}` first",
            crate::commit::RECORD,
            f.dest
        )
        .into());
    }
    if let Some(named) = &f.running.bookmark {
        return Ok(named.clone());
    }
    if let Some(slug) = todo
        .as_deref()
        .and_then(record::closed_title)
        .map(|t| crate::check::anchors::anchor_slug(&t))
        && jj::local_bookmark_exists(work, &slug)?
    {
        return Ok(slug);
    }
    crate::land::default_source(work, &f.dest)
}

/// The agent `main` at the partner of `tip`, the agent commit its
/// `ochid:` trailers name, or above it. Every agent commit moves the
/// agent `main`, so one behind the partner is a fault to put right, and
/// it is refused, naming the fix, never moved.
fn check_agent_main(
    work: &Path,
    agent: &Path,
    tip: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let named: Vec<String> = crate::desc_helpers::extract_ochids(&jj::desc_of(work, tip)?)
        .iter()
        .map(|o| crate::desc_helpers::extract_bare_id(o).to_string())
        .collect();
    if named.is_empty() {
        return Err(format!(
            "{LABEL}: {} names no agent commit, so the agent repo's side of it is not known: \
             `vc-x1 commit -s a --covers {}` makes one",
            short(tip),
            short(tip)
        )
        .into());
    }
    let heads = jj::cids_of(agent, &format!("heads({})", named.join(" | "))).map_err(|e| {
        format!(
            "{LABEL}: the agent commits {} names, {}, do not resolve in {}: {e}",
            short(tip),
            named.join(", "),
            agent.display()
        )
    })?;
    let [partner] = heads.as_slice() else {
        return Err(format!(
            "{LABEL}: the agent commits {} names, {}, are not one line, so which is the partner \
             is not known",
            short(tip),
            named.join(", ")
        )
        .into());
    };
    let main = jj::cid_of(agent, "main")?;
    if jj::matches(agent, &format!("{partner} & ::{main}"))? {
        return Ok(());
    }
    Err(format!(
        "{LABEL}: the agent main is at {}, behind the partner {} of {}, and a fast-forward \
         moves the work target alone: `vc-x1 bookmark move -s a --yes main {}` puts it there, \
         when it descends from where it is",
        short(&main),
        short(partner),
        short(tip),
        short(partner)
    )
    .into())
}

/// The refusal of a target that moved: a fast-forward makes no commit,
/// so the way on is the closing made again onto it.
fn moved(dest: &str, at: &str) -> String {
    format!(
        "{LABEL}: the closing does not descend from '{dest}' at {}, which moved after the cycle \
         forked, and a fast-forward makes no commit: make the closing again onto it, `cycle \
         close {dest}`, after `jj abandon` of the one made, the merged tree then validated",
        short(at)
    )
}

/// A commit id cut to the length the ids are shown at.
fn short(id: &str) -> String {
    id.chars()
        .take(crate::desc_helpers::DEFAULT_ID_LEN)
        .collect()
}
