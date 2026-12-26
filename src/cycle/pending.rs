//! The description of a rung whose commit is not made yet. The work `@`
//! holds it, so `jj st` says which rung the work is.
//!
//! - It is the title, and the body when there is one. The pointer to the
//!   record and the trailers are added when the commit is made.
//! - `cycle plan start` and `rung next` write the title, `rung describe`
//!   changes both, and the commit uses the body when no `--body` is given.
//! - The title is the same as the rung's heading in `TODO.md`. A commit
//!   is refused when the two differ, since neither is known to be right.
//! - The agent `@` gets a copy, so both repos say which rung the work is.
//!   No commit reads the copy, so one that is lost or old does no harm.
//! - A body is used for its own rung alone. One that was written for
//!   another rung is refused, so it is neither lost nor misplaced.

use std::path::Path;

use log::{info, warn};

use super::describe::Parts;
use super::{opening_template, record};
use crate::context::Context;
use crate::jj;
use crate::logging::VC;

/// What the work `@` is described as.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Pending {
    pub title: String,
    pub body: String,
}

/// Read the work `@`'s description. Both parts are empty when it has none.
pub(super) fn read(work: &Path) -> Result<Pending, Box<dyn std::error::Error>> {
    let Parts { title, body, .. } = Parts::of(&jj::desc_of(work, "@")?);
    Ok(Pending { title, body })
}

/// Describe the work `@` with `title` and `body`, either one empty when
/// there is none.
pub(super) fn write(
    ctx: &mut Context,
    work: &Path,
    title: &str,
    body: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let text = match body.is_empty() {
        true => title.to_string(),
        false => format!("{title}\n\n{body}"),
    };
    ctx.session(work)?.describe("@", &text)
}

/// The title of the description that the agent `@` has of its own.
/// `None` when it has no description, or has a copy of the work `@`'s: the
/// text `was`, or any text under the title of one of the cycle's `rungs`.
pub(super) fn agents_own(
    agent: &Path,
    was: &Pending,
    rungs: &[String],
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let desc = jj::desc_of(agent, "@")?;
    if desc.trim().is_empty() {
        return Ok(None);
    }
    let on = read(agent)?;
    let commits = !crate::desc_helpers::extract_ochids(&desc).is_empty();
    let copy = !commits && (on == *was || rungs.contains(&on.title));
    Ok((!copy).then_some(on.title))
}

/// Give the agent `@` a copy of `text`, the work `@`'s description, which
/// was `was`. A description of its own is kept. A failure is a warning
/// alone, since no commit reads the copy.
pub(super) fn copy(
    ctx: &mut Context,
    agent: &Path,
    was: &Pending,
    rungs: &[String],
    text: &Pending,
    dry_run: bool,
    label: &str,
) {
    let dry = if dry_run { "[dry-run] " } else { "" };
    let mut run = || -> Result<(), Box<dyn std::error::Error>> {
        if let Some(own) = agents_own(agent, was, rungs)? {
            info!("{label}: {dry}the agent @ keeps the description it has, '{own}'");
            return Ok(());
        }
        info!("{label}: {dry}the agent @ is described the same");
        if !dry_run && read(agent)? != *text {
            write(ctx, agent, &text.title, &text.body)?;
        }
        Ok(())
    };
    if let Err(e) = run() {
        warn!("{label}: the agent @ is not described: {e}");
    }
}

/// Refuse a commit when the title on the work `@` is none of `titles`, the
/// headings the commit may be made under. No description is no refusal.
pub(super) fn check_title(work: &Path, titles: &[&str], label: &str) -> Result<(), String> {
    let on = read(work).map_err(|e| format!("{label}: {e}"))?;
    let Some(heading) = titles.first() else {
        return Ok(());
    };
    if on.title.is_empty() || titles.contains(&on.title.as_str()) {
        return Ok(());
    }
    Err(format!(
        "{label}: the work @ and {} give this commit two titles, so nothing is committed:\n  \
         on the work @:  {}\n  in {}:     {heading}\n`{VC} rung describe --title \"<the right \
         one>\"` gives both the one title",
        crate::commit::RECORD,
        on.title,
        crate::commit::RECORD
    ))
}

/// The body the user wrote on the work `@` for the opening of `cycle`.
/// `None` when there is none, or when it is the default sentence, which
/// the commit makes anew.
pub(super) fn opening_body(
    work: &Path,
    cycle: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let p = read(work)?;
    let template = opening_template(work)?;
    let default = [record::opening_stem(&p.title), cycle]
        .iter()
        .any(|title| same_words(&p.body, &template.replace("{title}", title)));
    Ok((!p.body.is_empty() && !default).then_some(p.body))
}

/// The body the user wrote on the work `@` for the rung `title`, `None`
/// when there is none. Refused when it was written for another rung.
pub(super) fn rung_body(
    work: &Path,
    title: &str,
    label: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let p = read(work)?;
    if p.body.is_empty() {
        return Ok(None);
    }
    if p.title != title {
        return Err(format!(
            "{label}: the work @ holds a body written for '{}', and this is '{title}': `rung \
             describe` corrects it, or --body gives another",
            p.title
        )
        .into());
    }
    Ok(Some(p.body))
}

/// Whether two texts are the same words, however they are wrapped.
pub(super) fn same_words(a: &str, b: &str) -> bool {
    a.split_whitespace().eq(b.split_whitespace())
}
