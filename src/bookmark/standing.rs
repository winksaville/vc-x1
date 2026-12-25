//! Where a bookmark stands against `origin`'s, which says what its push
//! does. `push` acts by it and `bookmark list` shows it, so the two
//! always agree.
//!
//! `origin` is as last fetched or pushed. Nothing here asks it.

use std::path::Path;
use std::sync::Arc;

use jj_lib::object_id::ObjectId;
use jj_lib::ref_name::{RefName, RemoteName};
use jj_lib::repo::ReadonlyRepo;
use jj_lib::workspace::Workspace;

use crate::{common, jj};

/// Where a bookmark stands against `origin`'s.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Standing {
    /// `origin` has no such bookmark: the push makes it there.
    New,
    /// Both on one commit: nothing to send.
    UpToDate,
    /// `origin`'s is an ancestor: the push moves it forward, adding the
    /// count of commits to it.
    Ahead(usize),
    /// An ancestor of `origin`'s: the push moves it back, dropping the
    /// count of commits from it, and is forced.
    Behind(usize),
    /// Neither is the other's ancestor: the push drops the count of
    /// commits only `origin`'s holds, and is forced.
    Diverged(usize),
}

impl Standing {
    /// The push is no forward move, so it is forced.
    pub(crate) fn forced(self) -> bool {
        matches!(self, Standing::Behind(_) | Standing::Diverged(_))
    }
}

/// Where `rev`, the commit `name` is on or is to be put on, stands
/// against `name@origin`.
pub(crate) fn standing(
    repo: &Path,
    name: &str,
    rev: &str,
) -> Result<Standing, Box<dyn std::error::Error>> {
    let at = jj::cid_of(repo, rev)?;
    let (workspace, repo) = common::load_repo(repo)?;
    standing_in(&workspace, &repo, name, &at)
}

/// [`standing`] in a repo that is loaded, `at` a full commit id.
pub(crate) fn standing_in(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    name: &str,
    at: &str,
) -> Result<Standing, Box<dyn std::error::Error>> {
    let symbol = RefName::new(name).to_remote_symbol(RemoteName::new("origin"));
    let target = &repo.view().get_remote_bookmark(symbol).target;
    if target.is_absent() {
        return Ok(Standing::New);
    }
    let Some(remote) = target.as_normal().map(|id| id.hex()) else {
        return Err(format!("'{name}@origin' is conflicted, on several commits at once").into());
    };
    if remote == at {
        return Ok(Standing::UpToDate);
    }
    let only = |held: &str, by: &str| -> Result<usize, Box<dyn std::error::Error>> {
        Ok(common::resolve_revset(workspace, repo, &format!("{by}..{held}"))?.len())
    };
    let (adds, drops) = (only(at, &remote)?, only(&remote, at)?);
    Ok(match (adds, drops) {
        (_, 0) => Standing::Ahead(adds),
        (0, _) => Standing::Behind(drops),
        _ => Standing::Diverged(drops),
    })
}
