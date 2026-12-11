//! `cycle retitle`: the cycle in progress renamed, its record and every
//! reference to it rewritten, its bookends' headings kept, and its
//! bookmark renamed when asked. Before the opening is committed nothing
//! carries the title, so the bookends' headings follow it, and the
//! bookmark when it is the old title's slug.
//!
//! A cycle's names are read from where they live, the bookends from the
//! rung headings and the bookmark by the titles it was made under, so a
//! retitle changes the record alone and nothing that carries the old
//! title stops resolving.

use std::path::PathBuf;

use log::info;

use super::{Running, record};
use crate::context::Context;

/// `cycle retitle`'s inputs: the cycle, the new title, and the
/// bookmark's new name when it is renamed, `Some("")` for the new
/// title's slug.
#[derive(Debug)]
pub struct RetitleCycle {
    pub running: Running,
    pub title: String,
    pub rename_bookmark: Option<String>,
    /// Re-describe the opening to the new title too, and retitle the
    /// bookends' headings with it, a rewrite of a draft's history.
    pub force: bool,
}

const LABEL: &str = "cycle retitle";

/// Retitle the cycle in progress, every check made before a file is
/// written or the bookmark renamed.
pub fn retitle(ctx: &mut Context, c: &RetitleCycle) -> Result<(), Box<dyn std::error::Error>> {
    let r = &c.running;
    let work = r.work.as_path();
    let todo_path = work.join(crate::commit::RECORD);
    let ladder_path = work.join(record::LADDER_FILE);
    let read = |p: &PathBuf| {
        std::fs::read_to_string(p).map_err(|e| format!("{LABEL}: {}: {e}", p.display()))
    };
    let todo = read(&todo_path)?;
    let old = record::cycle_title(&todo).map_err(|e| format!("{LABEL}: {e}"))?;
    let new = c.title.trim().to_string();
    if new.is_empty() {
        return Err(format!("{LABEL}: the new title is empty").into());
    }
    if new == old {
        return Err(format!("{LABEL}: the cycle is titled '{old}' already").into());
    }
    crate::commit::refuse_suffixed(&new, "cycle retitle TITLE")?;
    let slug = crate::check::markdown::anchor_slug(&new);
    if let Some(clash) = todo
        .lines()
        .filter_map(|l| l.trim_start_matches('#').strip_prefix(' '))
        .find(|h| h.trim_end() != old && crate::check::markdown::anchor_slug(h) == slug)
    {
        return Err(format!(
            "{LABEL}: {} has a heading '{clash}' whose anchor is the new title's, '#{slug}', so \
             a reference to either would be ambiguous: choose another title",
            crate::commit::RECORD
        )
        .into());
    }
    // An unopened cycle, its bookmark on the working copy with nothing
    // committed below it, is retitled whole: nothing carries the old
    // title but the record and the bookmark, so the bookends follow,
    // and the bookmark when it is the old title's slug.
    let unopened = unopened(r)?;
    let rename = match (&c.rename_bookmark, unopened) {
        (Some(to), _) => Some(to.clone()),
        (None, true)
            if super::cycle_bookmark(r, LABEL)? == crate::check::markdown::anchor_slug(&old) =>
        {
            Some(String::new())
        }
        (None, _) => None,
    };
    let bookmark = match &rename {
        None => None,
        Some(to) => {
            let from = super::cycle_bookmark(r, LABEL)?;
            let to = if to.is_empty() {
                slug.clone()
            } else {
                to.clone()
            };
            if to == from {
                return Err(
                    format!("{LABEL}: the cycle's bookmark is named '{to}' already").into(),
                );
            }
            if crate::jj::local_bookmark_exists(work, &to)? {
                return Err(format!("{LABEL}: a bookmark '{to}' is in use already").into());
            }
            Some((from, to))
        }
    };
    let rewrite = match c.force || unopened {
        true => Some(plan_force(r, &todo, &new)?),
        false => None,
    };
    let (mut new_todo, mut in_todo) = record::retitled(&todo, &old, &new);
    let ladder = read(&ladder_path)?;
    let (mut new_ladder, mut in_ladder) = record::retitled(&ladder, &old, &new);
    if let Some(f) = &rewrite {
        for (from, to) in [
            (&f.ends.opening, &f.new_ends.opening),
            (&f.ends.closing, &f.new_ends.closing),
        ] {
            let (t, n) = record::rung_retitled(&new_todo, from, to);
            (new_todo, in_todo) = (t, in_todo + n);
        }
        // The ladder made from the new headings and the commits as the
        // re-describe leaves them, before anything is written, so a
        // refusal here changes nothing.
        let commits: Vec<String> = f
            .commits
            .iter()
            .map(|t| match *t == f.ends.opening {
                true => f.new_ends.opening.clone(),
                false => t.clone(),
            })
            .collect();
        let current = f.current.as_ref().map(|c| match *c == f.ends.opening {
            true => f.new_ends.opening.clone(),
            false => c.clone(),
        });
        let rungs = record::rung_titles(&new_todo).map_err(|e| format!("{LABEL}: {e}"))?;
        let made = record::ladder_of(&new, &rungs, &commits, current.as_deref())
            .map_err(|e| format!("{LABEL}: {e}"))?;
        let ladder_text = record::written_ladder(&new_ladder, &made.lines)
            .map_err(|e| format!("{LABEL}: {e}"))?;
        in_ladder += usize::from(ladder_text != new_ladder);
        new_ladder = ladder_text;
    }
    // The record is still the cycle's after the rewrite, its bookends
    // kept, which the ladder's rewrite reads.
    let check = record::cycle_title(&new_todo).map_err(|e| format!("{LABEL}: {e}"))?;
    if check != new {
        return Err(format!(
            "{LABEL}: the rewrite left the record titled '{check}', not '{new}', so nothing is \
             written"
        )
        .into());
    }
    let dry = if r.dry_run { "[dry-run] " } else { "" };
    info!(
        "{LABEL}: {dry}'{old}' is retitled '{new}', {in_todo} reference(s) in {} and {in_ladder} \
         in {}, the bookends' headings {}",
        crate::commit::RECORD,
        record::LADDER_FILE,
        match rewrite {
            Some(_) => "retitled",
            None => "kept",
        }
    );
    if let Some((from, to)) = &bookmark {
        info!("{LABEL}: {dry}the bookmark '{from}' is renamed '{to}', locally");
    }
    if let Some(f) = &rewrite {
        match &f.opening {
            Some(_) => info!(
                "{LABEL}: {dry}the opening is re-described '{}', its trailers kept, and the \
                 bookends' headings retitled",
                f.new_ends.opening
            ),
            None => info!(
                "{LABEL}: {dry}the bookends' headings are retitled, the opening not committed yet"
            ),
        }
    }
    if r.dry_run {
        return Ok(());
    }
    if let Some(f) = &rewrite
        && let Some((cid, desc)) = &f.opening
    {
        ctx.session(work)?.describe(cid, desc)?;
    }
    std::fs::write(&todo_path, &new_todo)
        .map_err(|e| format!("{LABEL}: {}: {e}", todo_path.display()))?;
    if new_ladder != ladder {
        std::fs::write(&ladder_path, &new_ladder)
            .map_err(|e| format!("{LABEL}: {}: {e}", ladder_path.display()))?;
    }
    if let Some((from, to)) = &bookmark {
        let session = ctx.session(work)?;
        session.bookmark_set(to, from)?;
        session.bookmark_delete(from)?;
        let remote = crate::jj::remote_bookmark_targets(work, "origin")?;
        if remote.contains_key(from.as_str()) {
            info!(
                "{LABEL}: '{from}' stays on origin until deleted there, `vc-x1 bookmark delete \
                 {from}@origin --push`, a publish, and the next draft push sends '{to}'"
            );
        }
    }
    if let Some(f) = &rewrite {
        if f.opening.is_some() && f.pushed {
            info!(
                "{LABEL}: the opening is pushed, so the next draft push is a forced one, `cycle \
                 push --force`"
            );
        }
        if bookmark.is_none() {
            let name = &f.bookmark;
            info!(
                "{LABEL}: the bookmark '{name}' is no title's slug now, so it is found above the \
                 opening while the cycle runs, and a closed cycle needs --bookmark {name}: \
                 --rename-bookmark names it for the new title"
            );
        }
    }
    Ok(())
}

/// What `--force` rewrites, planned and checked before anything is.
struct ForceRewrite {
    /// The bookends as their headings read, and as they will.
    ends: record::Bookends,
    new_ends: record::Bookends,
    /// The opening commit and its new description, `None` before the
    /// opening is committed.
    opening: Option<(String, String)>,
    /// Whether the opening is on `origin`, its rewrite a forced push.
    pushed: bool,
    bookmark: String,
    /// The titles of the branch's commits, oldest first.
    commits: Vec<String>,
    current: Option<String>,
}

/// Plan `--force`: the bookends retitled, and the opening re-described,
/// the title it was made under made the new one, refused when a remote
/// bookmark other than the cycle's reaches the branch, its history
/// published.
fn plan_force(
    r: &Running,
    todo: &str,
    new: &str,
) -> Result<ForceRewrite, Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    let label = "cycle retitle --force";
    let ends = record::bookends(todo).map_err(|e| format!("{label}: {e}"))?;
    let new_ends = record::Bookends {
        opening: format!("{new} opening"),
        closing: format!("{new} closing"),
    };
    let bookmark = super::cycle_bookmark(r, label)?;
    let branch = super::branch_revset(&bookmark);
    let cids = crate::jj::cids_of(work, &format!("({branch}) ~ @"))?;
    let opening = match cids.first() {
        None => None,
        Some(cid) => {
            let desc = crate::jj::desc_of(work, cid)?;
            if desc.lines().next().map(str::trim_end) != Some(ends.opening.as_str()) {
                return Err(format!(
                    "{label}: the branch's first commit is not the opening '{}', so there is no \
                     opening to re-describe",
                    ends.opening
                )
                .into());
            }
            super::squash::refuse_published(work, &branch, &bookmark, label)?;
            let made = ends
                .opening
                .strip_suffix(" opening")
                .unwrap_or(&ends.opening); // OK: `bookends` made it end " opening"
            Some((cid.clone(), redescribed(&desc, made, new)))
        }
    };
    let pushed = match &opening {
        Some((cid, _)) => crate::jj::matches(
            work,
            &format!("{cid} & ::remote_bookmarks(exact:\"{bookmark}\")"),
        )?,
        None => false,
    };
    let current = record::current_rung(work).map_err(|e| format!("{label}: {e}"))?;
    let commits = super::branch_titles(work, &bookmark)?;
    Ok(ForceRewrite {
        ends,
        new_ends,
        opening,
        pushed,
        bookmark,
        commits,
        current,
    })
}

/// Whether the cycle is unopened: its bookmark made, by `cycle plan
/// start` on the working copy, and no commit of its branch but `@`, so
/// nothing committed or published carries its title.
fn unopened(r: &Running) -> Result<bool, Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    let Ok(bookmark) = super::cycle_bookmark(r, LABEL) else {
        return Ok(false);
    };
    let branch = super::branch_revset(&bookmark);
    Ok(crate::jj::cids_of(work, &format!("({branch}) ~ @"))?.is_empty())
}

/// The description `desc` with the title `old` made `new` in every line
/// but its trailers, which name the partner and are kept.
fn redescribed(desc: &str, old: &str, new: &str) -> String {
    let mut out = String::with_capacity(desc.len());
    for line in desc.split_inclusive('\n') {
        let trailer = ["orepo:", "ochid:"].iter().any(|t| line.starts_with(t));
        match trailer {
            true => out.push_str(line),
            false => out.push_str(&line.replace(old, new)),
        }
    }
    out
}
