//! `cycle close --squash`: a cycle made one commit under its bare title.
//!
//! - With no commit on the branch, or the opening alone, it is the
//!   single-step commit [`close`] makes, `@` committed now or folded
//!   into the opening.
//! - With work rungs, the agent side is re-pointed first: each agent
//!   commit naming a rung is rewritten to name the opening, whose change
//!   id the squash keeps, so only descriptions change there and the
//!   agent-repo keeps its per-rung history. Then the opening is given
//!   every agent commit's `ochid:`, each rung is squashed into it, and
//!   the single-step fold finishes the cycle.
//! - A cycle closed and not landed is converted: its closing, a
//!   trapezoid's merge or a linear closing, is squashed in with the
//!   rungs, and the record `## Closed` holds is made a single-step's,
//!   its `#### Rungs` removed and the ladder one rung. A trapezoid whose
//!   target moved since is refused, the one commit then a tree no rung
//!   validated.
//! - With no body given, the user's editor opens on the bodies of the
//!   commits squashed, once the checks that need no text have passed.
//! - Every check is made before anything is rewritten, and a failure
//!   restores both repos.

use std::path::{Path, PathBuf};

use log::info;

use super::describe::Parts;
use super::{
    CloseCycle, PushCycle, SquashCycle, closable, close, closing_body, cycle_bookmark, land_checks,
    land_closed, marks, opening_template, pending, push, record, with_pointer,
};
use crate::context::Context;
use crate::desc_helpers::{Trailers, extract_ochids, with_trailers};
use crate::editor::{Ask, Editor};
use crate::jj;

/// `cycle close --squash`: make the cycle one commit.
pub(super) fn squash(ctx: &mut Context, s: &SquashCycle) -> Result<(), Box<dyn std::error::Error>> {
    let label = s.label;
    let c = &s.one;
    let r = &c.rung.running;
    let work = r.work.as_path();
    let path = work.join(crate::commit::RECORD);
    let todo =
        std::fs::read_to_string(&path).map_err(|e| format!("{label}: {}: {e}", path.display()))?;
    if record::cycle_title(&todo).is_err()
        && let Some(cycle) = record::closed_title(&todo)
    {
        return convert(ctx, s, &cycle, &todo);
    }
    let bookmark = cycle_bookmark(r, label)?;
    let branch = marks::revset(&bookmark);
    let cids = jj::cids_of(work, &branch)?;
    let cycle = record::cycle_title(&todo).map_err(|e| format!("{label}: {e}"))?;
    if cids.len() <= 1 {
        // A plan that is the work @ is no commit yet.
        let made = match marks::plan_is_work(work, &bookmark)? {
            true => 0,
            false => cids.len(),
        };
        // A one-off's work @ may have the body the user wrote for it.
        if lacks_body(c) && (made == 1 || pending::opening_body(work, &cycle)?.is_none()) {
            closable(c, label)?;
            return ask(ctx, s, &cycle, &cids[..made]);
        }
        close(ctx, c, label)?;
        info!("{label}: {}", outcome(made, &cycle, r.dry_run));
        return Ok(());
    }
    let ends = record::bookends(&todo).map_err(|e| format!("{label}: {e}"))?;
    refuse_not_opening(work, &cids, &ends.opening, label)?;
    if !jj::local_bookmarks_at(work, "@ | @-")?.contains(&bookmark) {
        return Err(format!(
            "{label}: the cycle's bookmark '{bookmark}' is not on the work @ or @-, and the squash \
             is made from the cycle's tip: `jj new {bookmark}` moves @ onto it"
        )
        .into());
    }
    refuse_published(work, &branch, &bookmark, label, NO_SQUASH)?;
    let commits: Vec<String> = cids
        .iter()
        .map(|cid| jj::desc_of(work, cid).map(|d| d.lines().next().unwrap_or_default().to_string()))
        .collect::<Result<_, _>>()?;
    if let Some(current) = record::current_rung(work).map_err(|e| format!("{label}: {e}"))?
        && !commits.contains(&current)
        && current != ends.closing
    {
        return Err(format!(
            "{label}: the rung '{current}' is started and is still the work @: `rung commit` commits \
             it, or `rung stop` leaves it, its edits folded in by the squash"
        )
        .into());
    }
    crate::pair::refuse_conflicts(work, label, "work")?;
    crate::commit::check_version(work, "@", c.rung.same_version, label)?;
    if let Some(l) = &c.land {
        land_checks(work, &l.dest, Some("@-"), l.agent.is_none())?;
    }
    let plan = plan_fold(work, c, &cids, s.yes, label)?;
    if lacks_body(c) {
        return ask(ctx, s, &cycle, &cids);
    }
    plan.say(label, r.dry_run);
    if r.dry_run {
        info!("{label}: [dry-run] then fold the work @ into it as '{cycle}', the record closed");
        info!("{label}: {}", outcome(cids.len(), &cycle, true));
        return Ok(());
    }
    // A rung committed for review stays `(current)` until `rung next`,
    // and the fold ends every rung's review: the marker is cleared, so
    // the closing's check finds no rung started, the one commit's ladder
    // being rewritten whole anyway.
    if record::current_rung(work)
        .map_err(|e| format!("{label}: {e}"))?
        .is_some()
    {
        let cleared =
            record::plan_ladder(work, &commits, None).map_err(|e| format!("{label}: {e}"))?;
        if let Some(edit) = cleared.edit {
            std::fs::write(&edit.path, &edit.text)
                .map_err(|e| format!("{label}: {}: {e}", edit.path.display()))?;
        }
    }
    let one = CloseCycle {
        land: None,
        rung: super::CommitRung {
            push: false,
            ..c.rung.clone()
        },
        ..c.clone()
    };
    plan.make(ctx, work, label, |ctx| close(ctx, &one, label))?;
    rebuild(work, label);
    after(ctx, c, bookmark, plan.agent)?;
    info!("{label}: {}", outcome(cids.len(), &cycle, false));
    Ok(())
}

/// Whether the one commit was given no text, neither a body nor the
/// default one.
fn lacks_body(c: &CloseCycle) -> bool {
    c.rung.body.is_none() && !c.default_body
}

/// The lines under the text that the user edits.
const HELP: &str = "JJ: The first line is the cycle's title, so leave it as it is. The rest is the\n\
    JJ: body of its one commit: the problem, and then the solution. It is offered\n\
    JJ: from the bodies of the commits squashed.\n\
    JJ: vc-x1 writes the pointer to TODO.md and the trailers itself.\n\
    JJ: Save it to make the one commit, changed or not. Empty it to change\n\
    JJ: nothing. Lines starting with \"JJ:\" are removed.\n";

/// Ask in the user's editor for the body of the one commit, offering those
/// of the commits `cids`, and then squash with it. Its caller has made the
/// checks that need no text.
fn ask(
    ctx: &mut Context,
    s: &SquashCycle,
    cycle: &str,
    cids: &[String],
) -> Result<(), Box<dyn std::error::Error>> {
    let label = s.label;
    let c = &s.one;
    let r = &c.rung.running;
    let editor = Editor::for_command(
        ctx,
        &r.work,
        r.dry_run,
        label,
        "the one commit holds the work, so it gives --body, its problem and solution, or \
         --default-body for the pointer at the record",
    )?;
    let offered = offered(&r.work, cycle, cids)?;
    let ask = Ask {
        label,
        title: cycle,
        body: &offered,
        help: HELP,
        undone: "nothing is squashed",
    };
    editor.ask(&ask, |title, body| {
        if title != cycle {
            return Err(format!(
                "{label}: the text is titled '{title}', and the cycle is '{cycle}': a squash does \
                 not rename the cycle, so its title stays as it was offered"
            )
            .into());
        }
        if body.is_empty() {
            return Err(format!("{label}: the text has a title and no body").into());
        }
        let body = match body == offered {
            true => body,
            false => crate::desc_helpers::wrap_body(&body),
        };
        let mut given = s.clone();
        given.one.rung.body = Some(with_pointer(&body, cycle));
        squash(ctx, &given)
    })
}

/// The body offered for the one commit: that of each of the commits
/// `cids`, oldest first, under its title when there are several. The
/// default sentence of an opening or a closing says nothing of the work,
/// and is left out.
fn offered(
    work: &Path,
    cycle: &str,
    cids: &[String],
) -> Result<String, Box<dyn std::error::Error>> {
    let closing = Parts::of(&format!("title\n\n{}", closing_body(work, cycle)?)).body;
    let opening = opening_template(work)?.replace("{title}", cycle);
    let mut all = Vec::new();
    for cid in cids {
        let p = Parts::of(&jj::desc_of(work, cid)?);
        let default = [&closing, &opening];
        if !p.body.is_empty() && !default.iter().any(|d| pending::same_words(&p.body, d)) {
            all.push(p);
        }
    }
    Ok(match all.as_slice() {
        [one] => one.body.clone(),
        many => many
            .iter()
            .map(|p| format!("{}\n\n{}", p.title, p.body))
            .collect::<Vec<_>>()
            .join("\n\n"),
    })
}

/// What the squash did, its last line: the `made` commits that were on the
/// branch are the one commit `title`. With none or the opening alone, the
/// work `@` is what went into it.
fn outcome(made: usize, title: &str, dry_run: bool) -> String {
    let (was, one, many) = match dry_run {
        true => ("[dry-run] ", "would be", "would be"),
        false => ("", "is now", "are now"),
    };
    match made {
        0 => format!("{was}the work @ {one} 1 commit, '{title}'"),
        1 => format!("{was}the opening and the work @ {many} 1 commit, '{title}'"),
        n => format!("{was}{n} commits {many} 1, '{title}'"),
    }
}

/// Convert the cycle `## Closed` holds, closed and not landed, to one
/// commit: its closing squashed in with the rungs, then the record made
/// a single-step's and the commit finalized under the bare title.
fn convert(
    ctx: &mut Context,
    s: &SquashCycle,
    cycle: &str,
    todo: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = s.label;
    let c = &s.one;
    let r = &c.rung.running;
    let work = r.work.as_path();
    let known = super::known_bookmark(r, label)?;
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
            "{label}: the closed cycle '{cycle}' is converted from an empty work @ on its \
             closing, which its bookmark '{bookmark}' is on: `jj new {bookmark}`"
        )
        .into());
    }
    let ends = record::closed_bookends(todo).map_err(|e| format!("{label}: {e}"))?;
    let closing = ends.closing.clone();
    let title = jj::desc_of(work, "@-")?
        .lines()
        .next()
        .unwrap_or_default() // OK: a commit with no description has no title
        .trim_end()
        .to_string();
    if title != closing {
        return Err(format!(
            "{label}: the commit '{bookmark}' is on is '{title}', not the closing '{closing}', \
             and only a closing is converted"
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
    let branch = marks::revset(&bookmark);
    let cids = jj::cids_of(work, &branch)?;
    refuse_not_opening(work, &cids, &ends.opening, label)?;
    refuse_published(work, &branch, &bookmark, label, NO_SQUASH)?;
    let parents = jj::parent_cids_of(work, "@-")?;
    if parents.len() > 2 {
        return Err(format!(
            "{label}: the closing of '{cycle}' joins {} heads, and only a trapezoid's or a linear \
             closing is converted",
            parents.len()
        )
        .into());
    }
    if parents.len() == 2
        && parents[0] != cids[0]
        && !jj::matches(work, &format!("{} & ::({}-)", parents[0], cids[0]))?
    {
        return Err(format!(
            "{label}: the trapezoid's target, its first parent {}, moved after the cycle opened, \
             and the one commit would be a tree no rung validated: land it as it is, or `jj \
             rebase -b {bookmark} -d <target>` and close again",
            super::short(&parents[0])
        )
        .into());
    }
    crate::pair::refuse_conflicts(work, label, "work")?;
    if let Some(l) = &c.land {
        land_checks(work, &l.dest, Some(cids[0].as_str()), l.agent.is_none())?;
    }
    let new_todo = record::without_closed_rungs(todo);
    let ladder_path = work.join(record::LADDER_FILE);
    let old_ladder = std::fs::read_to_string(&ladder_path)
        .map_err(|e| format!("{label}: {}: {e}", ladder_path.display()))?;
    let new_ladder = record::written_ladder(&old_ladder, &[format!("- 0 (done) {cycle}")])
        .map_err(|e| format!("{label}: {e}"))?;
    let plan = plan_fold(work, c, &cids, s.yes, label)?;
    if lacks_body(c) {
        return ask(ctx, s, cycle, &cids);
    }
    let body = match &c.rung.body {
        Some(b) => b.clone(),
        None => closing_body(work, cycle)?,
    };
    info!(
        "{label}: the closed cycle '{cycle}' converted to one commit, its closing among the rungs"
    );
    plan.say(label, r.dry_run);
    if r.dry_run {
        info!(
            "{label}: [dry-run] then the record made a single-step's, without `#### Rungs`, the \
             ladder one rung, and the opening finalized as '{cycle}'"
        );
        info!("{label}: {}", outcome(cids.len(), cycle, true));
        return Ok(());
    }
    let opening = plan.opening.clone();
    let pair = c.rung.agent.as_ref().map(|(agent, _)| crate::pair::Pair {
        work: r.work.clone(),
        agent: agent.clone(),
    });
    plan.make(ctx, work, label, |ctx| {
        // The closing's children, `@` among them, sit on its parents once
        // it is squashed in, so `@` is made again on the one commit.
        ctx.session(work)?.new_on(&opening)?;
        ctx.session(work)?.bookmark_set(&bookmark, "@-")?;
        std::fs::write(work.join(crate::commit::RECORD), &new_todo)?;
        std::fs::write(&ladder_path, &new_ladder)?;
        info!("{label}: the record is a single-step's, and the ladder one rung");
        crate::commit::finalize(ctx, work, pair.as_ref(), cycle, &body, false)
    })?;
    rebuild(work, label);
    after(ctx, c, bookmark, plan.agent)?;
    info!("{label}: {}", outcome(cids.len(), cycle, false));
    Ok(())
}

/// Refuse a branch whose first commit is not the cycle's opening, the
/// title `opening`, the first heading under `#### Rungs`.
fn refuse_not_opening(
    work: &Path,
    cids: &[String],
    opening: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let first = match cids.first() {
        Some(cid) => jj::desc_of(work, cid)?,
        None => String::new(),
    };
    if first.lines().next().map(str::trim_end) != Some(opening) {
        return Err(format!(
            "{label}: the branch's first commit is not the cycle's opening, '{opening}', so there \
             is no commit to squash the rungs into"
        )
        .into());
    }
    Ok(())
}

/// What a squash refused by [`refuse_published`] can do instead.
const NO_SQUASH: &str = "`cycle close <TARGET>` makes the ladder's closing";

/// Refuse a branch a remote bookmark other than the cycle's reaches, its
/// history published. `instead` says what the user can do instead.
pub(super) fn refuse_published(
    work: &Path,
    branch: &str,
    bookmark: &str,
    label: &str,
    instead: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if super::published_by_other(work, branch, bookmark)? {
        return Err(format!(
            "{label}: a commit of the branch is reached by a remote bookmark other than \
             '{bookmark}', its history published, and is never rewritten: {instead}"
        )
        .into());
    }
    Ok(())
}

/// The fold planned: the opening every commit after it is squashed into,
/// with its new description, and the agent commits re-pointed to it.
struct Fold {
    opening: String,
    opening_desc: String,
    rungs: Vec<String>,
    repoints: Vec<(String, String)>,
    agent: Option<PathBuf>,
}

/// Plan the fold of the commits `cids`, oldest first, into the first,
/// the agent commits they name re-pointed to it, refusing an agent
/// commit `main@origin` reaches without `yes`.
fn plan_fold(
    work: &Path,
    c: &CloseCycle,
    cids: &[String],
    yes: bool,
    label: &str,
) -> Result<Fold, Box<dyn std::error::Error>> {
    let chids = cids
        .iter()
        .map(|cid| jj::chid_of(work, cid))
        .collect::<Result<Vec<_>, _>>()?;
    // The agent commits the cycle's work commits name, in order, once.
    let mut named: Vec<String> = Vec::new();
    for cid in cids {
        for id in extract_ochids(&jj::desc_of(work, cid)?) {
            if !named.contains(&id) {
                named.push(id);
            }
        }
    }
    let opening = chids[0].clone();
    let rungs = chids[1..].to_vec();
    let agent = c.rung.agent.as_ref().map(|(a, _)| a.clone());
    // The work @ is folded in too, so an agent commit that names it, made
    // alone by `-s a`, is re-pointed as a rung's is.
    let mut folded = rungs.clone();
    if let Some(agent) = &agent {
        let at = jj::chid_of(work, "@")?;
        if !chids.contains(&at) {
            let waiting = crate::pair::agents_naming(agent, &at)?;
            named = crate::pair::with_more(&named, &waiting, &jj::chid_of(agent, "@")?);
            folded.push(at);
        }
    }
    let is_rung = |id: &str| {
        folded
            .iter()
            .any(|r| r.starts_with(id) || id.starts_with(r))
    };
    let mut repoints: Vec<(String, String)> = Vec::new();
    if let Some(agent) = &agent {
        for id in &named {
            let Some(achid) = jj::one_chid(agent, id)? else {
                return Err(format!(
                    "{label}: the agent commit '{id}' a work commit names is not in {}",
                    agent.display()
                )
                .into());
            };
            let desc = jj::desc_of(agent, &achid)?;
            // The agent @, its trailers the push's to write.
            if desc.trim().is_empty() {
                continue;
            }
            let t = Trailers::of(&desc);
            let mut ochids: Vec<String> = Vec::new();
            for o in &t.ochids {
                let o = if is_rung(o) {
                    opening.clone()
                } else {
                    o.clone()
                };
                if !ochids.contains(&o) {
                    ochids.push(o);
                }
            }
            if ochids == t.ochids {
                continue;
            }
            if !yes && jj::matches(agent, &format!("({achid}) & ::main@origin"))? {
                return Err(format!(
                    "{label}: the agent commit {achid} is on the agent repo's main@origin, and \
                     its rewrite makes the next agent push a forced one: --yes rewrites it"
                )
                .into());
            }
            repoints.push((achid, with_trailers(&desc, &Trailers { ochids, ..t })));
        }
    }
    let opening_desc = jj::desc_of(work, &opening)?;
    let ot = Trailers::of(&opening_desc);
    let opening_desc = match &agent {
        Some(_) => with_trailers(
            &opening_desc,
            &Trailers {
                ochids: named,
                ..ot
            },
        ),
        None => opening_desc,
    };
    Ok(Fold {
        opening,
        opening_desc,
        rungs,
        repoints,
        agent,
    })
}

impl Fold {
    /// Say what the fold does, each step under a dry run.
    fn say(&self, label: &str, dry_run: bool) {
        info!(
            "{label}: {} commit{} squashed into the opening {}, {} agent commit{} re-pointed to it",
            self.rungs.len(),
            if self.rungs.len() == 1 { "" } else { "s" },
            self.opening,
            self.repoints.len(),
            if self.repoints.len() == 1 { "" } else { "s" },
        );
        if dry_run {
            for (achid, _) in &self.repoints {
                info!(
                    "{label}: [dry-run] re-point the agent commit {achid} to {}",
                    self.opening
                );
            }
            for rung in &self.rungs {
                info!(
                    "{label}: [dry-run] squash {rung} into the opening {}",
                    self.opening
                );
            }
        }
    }

    /// Make the fold, the agent side first, then `finish`, restoring both
    /// repos on a failure.
    fn make(
        &self,
        ctx: &mut Context,
        work: &Path,
        label: &str,
        finish: impl FnOnce(&mut Context) -> Result<(), Box<dyn std::error::Error>>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let agent_snapshot = match &self.agent {
            Some(a) => Some(crate::pair::Snapshot::take(a)?),
            None => None,
        };
        let work_snapshot = crate::pair::Snapshot::take(work)?;
        let made = (|| -> Result<(), Box<dyn std::error::Error>> {
            if let Some(agent) = &self.agent {
                for (achid, desc) in &self.repoints {
                    info!(
                        "{label}: re-point the agent commit {achid} to {}",
                        self.opening
                    );
                    ctx.session(agent)?.describe(achid, desc)?;
                }
            }
            ctx.session(work)?
                .describe(&self.opening, &self.opening_desc)?;
            for rung in &self.rungs {
                info!("{label}: squash {rung} into the opening {}", self.opening);
                ctx.session(work)?.squash_into(rung, &self.opening)?;
            }
            finish(ctx)
        })();
        if let Err(e) = &made {
            work_snapshot.restore(label, e.as_ref());
            if let Some(snapshot) = &agent_snapshot {
                snapshot.restore(label, e.as_ref());
            }
        }
        made
    }
}

/// The validate and install to run again after a squash: the build
/// validated and installed was made from a change the squash folded
/// away, so its version names a commit no longer on the branch. The
/// project's own tasks where the workspace carries xtask, else said
/// plainly, since the artifact is the project's.
fn rebuild(work: &Path, label: &str) {
    match work.join("xtask").join("Cargo.toml").is_file() {
        true => info!(
            "{label}: the build was made from a change the squash folded away: run `cargo xtask \
             validate`, then `cargo xtask install`, again"
        ),
        false => info!(
            "{label}: the build was made from a change the squash folded away: validate and \
             install again"
        ),
    }
}

/// The Land or the draft push the squash chains, once it is made.
fn after(
    ctx: &mut Context,
    c: &CloseCycle,
    bookmark: String,
    agent: Option<PathBuf>,
) -> Result<(), Box<dyn std::error::Error>> {
    match &c.land {
        Some(l) => land_closed(ctx, l, Some(bookmark)),
        None if c.rung.push => push(
            ctx,
            &PushCycle {
                running: c.rung.running.clone(),
                agent,
                // The squash rewrote pushed rungs, so its draft push is
                // forced, asked about as the stage's --yes says.
                forced: c.rung.forced,
            },
        ),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The last line counts the commits, and names the work `@` when it is
    /// what went into the one commit.
    #[test]
    fn the_outcome_is_said_in_a_line() {
        let said = |n, dry| outcome(n, "feat: y", dry);
        assert_eq!(said(3, false), "3 commits are now 1, 'feat: y'");
        assert_eq!(said(3, true), "[dry-run] 3 commits would be 1, 'feat: y'");
        assert_eq!(
            said(1, false),
            "the opening and the work @ are now 1 commit, 'feat: y'"
        );
        assert_eq!(said(0, false), "the work @ is now 1 commit, 'feat: y'");
        assert_eq!(
            said(0, true),
            "[dry-run] the work @ would be 1 commit, 'feat: y'"
        );
    }
}
