//! A rung's edits set aside: `rung stop --aside` and its way back.
//!
//! - The edits are a commit of their own, a child of the cycle's last
//!   commit, with the bookmark `<CBM>.aside.<slug>`, the slug of the
//!   rung's title. It is no commit of the cycle, `OBM::CBM`.
//! - Its description is the one the work `@` had, so a body written early
//!   is kept with the edits.
//! - `TODO.md` and `zTOC.md` stay in the work `@`. The record is the
//!   cycle's and not the rung's, and conflict markers in it would stop
//!   each command that reads it.
//! - `rung next` squashes the commit into the work `@` when it starts the
//!   rung, and deletes the bookmark. Edits that conflict come back with
//!   jj's markers in them.

use std::path::Path;

use log::{info, warn};

use super::describe::Parts;
use super::{Running, marks, record};
use crate::context::Context;
use crate::jj;

/// What stands between the CBM's name and the rung's slug.
const ASIDE: &str = ".aside.";

/// The revset of every commit that is set aside, in any cycle.
pub(crate) const REVSET: &str = "bookmarks(glob:\"*.aside.*\")";

/// The bookmark for the edits of the rung titled `rung`.
fn name(cbm: &str, rung: &str) -> String {
    format!("{cbm}{ASIDE}{}", crate::check::markdown::anchor_slug(rung))
}

/// The revset of the bookmark `name`.
fn at(name: &str) -> String {
    format!("bookmarks(exact:\"{name}\")")
}

/// The bookmark that holds the edits of `rung`, `None` when nothing of it
/// is set aside.
pub(super) fn of(
    work: &Path,
    cbm: &str,
    rung: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let name = name(cbm, rung);
    Ok(jj::local_bookmark_exists(work, &name)?.then_some(name))
}

/// Whether the bookmark `name` holds edits set aside in the cycle on `cbm`.
pub(crate) fn is_of(name: &str, cbm: &str) -> bool {
    name.strip_prefix(cbm)
        .is_some_and(|rest| rest.starts_with(ASIDE))
}

/// What is set aside in the cycle on `cbm`, each a sentence that names the
/// rung and the bookmark.
pub(super) fn said(work: &Path, cbm: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    jj::local_bookmarks_at(work, REVSET)?
        .iter()
        .filter(|name| is_of(name, cbm))
        .map(|name| {
            let Parts { title, .. } = Parts::of(&jj::desc_of(work, &at(name))?);
            Ok(format!("the edits of '{title}' are set aside in '{name}'"))
        })
        .collect()
}

/// Refuse to end a cycle while edits of a rung are set aside, since they
/// would be left behind.
pub(super) fn refuse(
    work: &Path,
    cbm: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    match said(work, cbm)?.as_slice() {
        [] => Ok(()),
        kept => Err(format!(
            "{label}: {}, and the cycle would end without them: `rung next` brings them back when \
             it starts that rung, or `bookmark delete <NAME>` lets go of them, their commit left \
             where it is",
            kept.join(", and ")
        )
        .into()),
    }
}

/// Refuse a new title for the rung `old`, or a new name for the cycle's
/// bookmarks, `None` for the rung: the bookmark of what is set aside is
/// named for both, and `rung next` finds it by that name.
pub(super) fn refuse_rename(
    work: &Path,
    cbm: &str,
    old: Option<&str>,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let kept = match old {
        Some(rung) => of(work, cbm, rung)?.into_iter().collect(),
        None => said(work, cbm)?,
    };
    if kept.is_empty() {
        return Ok(());
    }
    let what = match old {
        Some(rung) => format!(
            "the edits of '{rung}' are set aside in '{}'",
            kept.join(", ")
        ),
        None => kept.join(", and "),
    };
    Err(format!(
        "{label}: {what}, a name that would no longer fit: `rung next` brings them back when it \
         starts that rung, and then it can be renamed"
    )
    .into())
}

/// Refuse to set the edits of `rung` aside, before anything is changed.
pub(super) fn check(
    r: &Running,
    cbm: &str,
    rung: &str,
    started: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let label = "rung stop --aside";
    let work = r.work.as_path();
    if !started {
        return Err(format!(
            "{label}: the rung '{rung}' is committed, so what the work @ holds is a fix of it: \
             `rung squash` folds it in"
        )
        .into());
    }
    marks::refuse_off(work, cbm, label)?;
    if jj::local_bookmarks_at(work, "@")?.contains(&cbm.to_string()) {
        return Err(format!(
            "{label}: the work @ is a commit of the cycle, so its edits are not the rung's alone: \
             `jj new {cbm}` puts a new @ above it"
        )
        .into());
    }
    crate::pair::refuse_conflicts(work, label, "work")?;
    if let Some(name) = of(work, cbm, rung)? {
        return Err(format!(
            "{label}: '{name}' holds edits of '{rung}' already, and it is not written over: `jj \
             squash --from {name} --into @ -u` puts them into the work @"
        )
        .into());
    }
    let edits = format!(
        "@ & files(~(root-file:\"{}\" | root-file:\"{}\"))",
        crate::commit::RECORD,
        record::LADDER_FILE
    );
    if !jj::matches(work, &edits)? {
        return Err(format!(
            "{label}: the work @ has no edits but the record's, so there is nothing to set aside: \
             `rung stop` alone leaves the rung"
        )
        .into());
    }
    Ok(())
}

/// Move the edits of `rung` into a commit of their own. The work `@` keeps
/// the record, and loses its description to that commit.
pub(super) fn set(
    ctx: &mut Context,
    r: &Running,
    cbm: &str,
    rung: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let name = name(cbm, rung);
    if r.dry_run {
        info!("rung stop: [dry-run] the edits are set aside, in a commit at '{name}'");
        return Ok(());
    }
    let had = jj::desc_of(&r.work, "@")?;
    let text = match had.trim().is_empty() {
        true => rung,
        false => had.as_str(),
    };
    ctx.session(&r.work)?
        .set_aside(&name, text, &[crate::commit::RECORD, record::LADDER_FILE])?;
    info!(
        "rung stop: the edits are set aside, in a commit at '{name}', on this machine alone. \
         `rung next` brings them back when it starts '{rung}'"
    );
    Ok(())
}

/// Bring the edits at the bookmark `name` back into the work `@`, and
/// delete it. The body that was set aside with them is returned, and the
/// files that conflict.
pub(super) fn bring_back(
    ctx: &mut Context,
    work: &Path,
    name: &str,
) -> Result<(String, Vec<String>), Box<dyn std::error::Error>> {
    let Parts { body, .. } = Parts::of(&jj::desc_of(work, &at(name))?);
    let session = ctx.session(work)?;
    session.squash_into(&at(name), "@")?;
    session.bookmark_delete(name)?;
    info!("rung next: the edits that '{name}' held are in the work @ again");
    let conflicts = jj::conflicted_files(work, "@")?;
    if !conflicts.is_empty() {
        warn!(
            "rung next: they conflict with what was committed since, in {}: resolve that in the \
             work @, the markers in each file showing both sides, before `rung commit`",
            conflicts.join(", ")
        );
    }
    Ok((body, conflicts))
}
