//! `cycle close` on a cycle that is closed and not landed: its closing is
//! given the parents of another shape.
//!
//! - The three ladder shapes are one closing commit with different
//!   parents, so a change of shape is a change of parents. The closing
//!   keeps its text and its change id, so its agent commit still names it.
//! - A target that moved is read again, so `cycle close main` takes in its
//!   new work, and another shape leaves that work out. The files are then
//!   not the ones that were tested, and the command says so.
//! - Every check is made before anything changes, and a merge that
//!   conflicts is undone.

use std::path::Path;

use log::{info, warn};

use super::{CloseCycle, Shape, known_bookmark, land_checks, marks, no_rungs, record, short};
use crate::context::Context;
use crate::jj;

/// A closed cycle whose closing may still be rewritten.
pub(super) struct Draft {
    pub bookmark: String,
    pub ends: record::Bookends,
}

/// The closed cycle `cycle`, whose record `todo` holds, checked to be a
/// draft in hand: its closing is at the work `@-`, `@` is empty, and it is
/// not landed.
pub(super) fn draft(
    c: &CloseCycle,
    cycle: &str,
    todo: &str,
    label: &str,
) -> Result<Draft, Box<dyn std::error::Error>> {
    let r = &c.rung.running;
    let work = r.work.as_path();
    let known = known_bookmark(r, label)?;
    let here = match &known {
        Some(b) => jj::local_bookmark_exists(work, b)?,
        None => false,
    };
    let Some(bookmark) = known.filter(|_| here) else {
        return Err(format!(
            "{label}: the cycle '{cycle}' `## Closed` holds has no two bookmarks that hold the \
             work @ or @-, so it is landed or gone, and a landed cycle is never rewritten: \
             `cycle plan start` opens the next one"
        )
        .into());
    };
    if !jj::local_bookmarks_at(work, "@-")?.contains(&bookmark) || !jj::is_empty(work, "@")? {
        return Err(format!(
            "{label}: the closed cycle '{cycle}' is changed from an empty work @ on its closing, \
             which its bookmark '{bookmark}' is on: `rung squash` folds the edits of @ into the \
             closing, and `jj new {bookmark}` makes an empty @ on it"
        )
        .into());
    }
    let ends = record::closed_bookends(todo).map_err(|e| format!("{label}: {e}"))?;
    let title = jj::desc_of(work, "@-")?
        .lines()
        .next()
        .unwrap_or_default() // OK: a commit with no description has no title
        .trim_end()
        .to_string();
    if title != ends.closing {
        return Err(format!(
            "{label}: the commit '{bookmark}' is on is '{title}', not the closing '{}', and only \
             a closing is changed",
            ends.closing
        )
        .into());
    }
    let own = format!("bookmarks(exact:\"{bookmark}\")");
    if jj::matches(work, &format!("@- & ::(bookmarks() ~ {own})"))? {
        return Err(format!(
            "{label}: the closing of '{cycle}' is reached by another bookmark, landed here, and a \
             landed cycle is never rewritten"
        )
        .into());
    }
    marks::check(work, &bookmark, label)?;
    Ok(Draft { bookmark, ends })
}

/// The parents of a closing, each in its part.
struct Parents {
    /// The last rung, or the opening of a cycle with no rungs.
    tip: String,
    /// The heads that `--join` joined.
    heads: Vec<String>,
}

/// Read the parents `now` of a closing. A trapezoid's first parent is the
/// opening, with a commit of the cycle after it, or a commit outside the
/// cycle. The last rung comes next, and then the heads.
fn read_parents(
    work: &Path,
    now: &[String],
    opening: &str,
) -> Result<Parents, Box<dyn std::error::Error>> {
    let in_cycle = |cid: &String| jj::matches(work, &format!("{cid} & {opening}::"));
    let first = match now {
        [first, second, ..] if in_cycle(second)? => first == opening || !in_cycle(first)?,
        _ => false,
    };
    let rest = &now[usize::from(first)..];
    match rest {
        [tip, heads @ ..] => Ok(Parents {
            tip: tip.clone(),
            heads: heads.to_vec(),
        }),
        [] => Err("the closing has no parent".into()),
    }
}

/// `cycle close` on the closed cycle `cycle`: give its closing the parents
/// of the shape `c` names.
pub(super) fn reshape(
    ctx: &mut Context,
    c: &CloseCycle,
    cycle: &str,
    todo: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = "cycle close";
    let r = &c.rung.running;
    let work = r.work.as_path();
    if record::closed_bookends(todo).is_err() && known_bookmark(r, label)?.is_some() {
        return Err(format!(
            "{label}: the closed cycle '{cycle}' is one commit, its rungs folded away, so it has \
             no other shape: `cycle land <TARGET>` lands it"
        )
        .into());
    }
    let Draft { bookmark, .. } = draft(c, cycle, todo, label)?;
    if c.rung.title.is_some() || c.rung.body.is_some() || c.dead_end {
        return Err(format!(
            "{label}: the cycle '{cycle}' is closed, and a new shape keeps the text of its \
             closing: `rung describe -r @-` changes the text, so leave out --title, --body, and \
             --dead-end"
        )
        .into());
    }
    super::squash::refuse_published(
        work,
        &marks::revset(&bookmark),
        &bookmark,
        label,
        "`cycle land <TARGET>` lands it as it is",
    )?;
    crate::pair::refuse_conflicts(work, label, "work")?;
    let land = c.land.as_ref().map(|l| l.dest.as_str());
    for target in c.shape.target().into_iter().chain(land) {
        marks::refuse_own(&bookmark, target, label)?;
    }

    let opening = jj::cid_of(work, &marks::opening(&bookmark))?;
    let now = jj::parent_cids_of(work, "@-")?;
    let Parents { tip, heads } = read_parents(work, &now, &opening)?;
    let mut parents = match &c.shape {
        Shape::Target(dest) => {
            vec![crate::land::resolve_tip(
                work,
                &format!("{label} {dest}"),
                dest,
            )?]
        }
        Shape::Opening if tip == opening => return Err(no_rungs(label).into()),
        Shape::Opening => vec![opening],
        Shape::Linear | Shape::One => Vec::new(),
    };
    let mut joined = Vec::new();
    for head in &c.heads {
        joined.push(crate::land::resolve_tip(work, label, head)?);
    }
    if let Some(dropped) = heads.iter().find(|h| !joined.contains(h)) {
        return Err(format!(
            "{label}: the closing joins the head {0} too, and the new shape would drop it: --join \
             {0} keeps it",
            short(dropped)
        )
        .into());
    }
    for cid in std::iter::once(tip.clone()).chain(joined) {
        if !parents.contains(&cid) {
            parents.push(cid);
        }
    }
    if let Some(l) = &c.land {
        // A trapezoid from the destination takes in one that moved.
        let takes_in = c.shape.target() == Some(l.dest.as_str());
        land_checks(
            work,
            &l.dest,
            (!takes_in).then_some(tip.as_str()),
            l.agent.is_none(),
        )?;
    }

    let shape = c.shape.said();
    if parents == now {
        info!("{label}: '{cycle}' is closed, {shape} already, so nothing changes");
    } else {
        let list = parents.iter().map(|p| short(p)).collect::<Vec<_>>();
        info!("{label}: the closing's parents are {}", list.join(", "));
        if r.dry_run {
            info!("{label}: [dry-run] '{cycle}' would be {shape}");
        } else {
            set(ctx, c, &bookmark, &parents, label)?;
            info!("{label}: '{cycle}' is now {shape}");
        }
    }
    if r.dry_run {
        return Ok(());
    }
    let agent = c.rung.agent.as_ref().map(|(a, _)| a.clone());
    super::squash::after(ctx, c, bookmark, agent, c.rung.forced, label)
}

/// Give the closing at the work `@-` its new `parents`, undone when the
/// merge conflicts, and say whether its files are still the ones tested.
fn set(
    ctx: &mut Context,
    c: &CloseCycle,
    bookmark: &str,
    parents: &[String],
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let work = c.rung.running.work.as_path();
    let before = jj::tree_of(work, "@-")?;
    let snapshot = crate::pair::Snapshot::take(work)?;
    let refs: Vec<&str> = parents.iter().map(String::as_str).collect();
    let made = (|| -> Result<(), Box<dyn std::error::Error>> {
        let closing = ctx.session(work)?.reparent("@-", &refs)?;
        if !jj::matches(work, &format!("{closing} & conflicts()"))? {
            return Ok(());
        }
        let way = match c.shape.target() {
            Some(target) => format!(
                "`jj rebase -b {bookmark} -d {target}` puts the cycle on '{target}', where each \
                 conflict is resolved in its rung"
            ),
            None => "the closing's own change needs the parent it has".to_string(),
        };
        Err(format!(
            "{label}: the closing as {} has conflicts, so its shape is not changed: {way}",
            c.shape.said()
        )
        .into())
    })();
    if let Err(e) = made {
        snapshot.restore(label, e.as_ref());
        return Err(e);
    }
    if jj::tree_of(work, "@-")? == before {
        info!(
            "{label}: its files are the ones that were tested. The last build names the old \
             commit, so validate again before an install"
        );
    } else {
        warn!(
            "{label}: its files are not the ones that were tested, since the target's work came \
             in or was left out: validate again before the Land"
        );
    }
    Ok(())
}
