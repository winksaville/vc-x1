//! `cycle retitle`: the cycle in progress renamed, its record and every
//! reference to it rewritten, its bookends' headings kept, and its
//! bookmark renamed when asked.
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
    let slug = crate::check::anchors::anchor_slug(&new);
    if let Some(clash) = todo
        .lines()
        .filter_map(|l| l.trim_start_matches('#').strip_prefix(' '))
        .find(|h| h.trim_end() != old && crate::check::anchors::anchor_slug(h) == slug)
    {
        return Err(format!(
            "{LABEL}: {} has a heading '{clash}' whose anchor is the new title's, '#{slug}', so \
             a reference to either would be ambiguous: choose another title",
            crate::commit::RECORD
        )
        .into());
    }
    let bookmark = match &c.rename_bookmark {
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
    let (new_todo, in_todo) = record::retitled(&todo, &old, &new);
    let ladder = read(&ladder_path)?;
    let (new_ladder, in_ladder) = record::retitled(&ladder, &old, &new);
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
         in {}, the bookends' headings kept",
        crate::commit::RECORD,
        record::LADDER_FILE
    );
    if let Some((from, to)) = &bookmark {
        info!("{LABEL}: {dry}the bookmark '{from}' is renamed '{to}', locally");
    }
    if r.dry_run {
        return Ok(());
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
    Ok(())
}
