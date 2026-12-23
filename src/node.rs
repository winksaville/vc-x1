//! The symbol of a commit in a list, jj's own: `@` for the work `@`, `◆`
//! for a commit jj holds immutable, and `○` for any other.
//!
//! - The symbols are found for a revset's commits at once, so a list
//!   asks jj one time and not once for each line.
//! - They are characters, not colors, so a pipe and a paste keep them.
//! - Whether a commit is pushed is asked with them. jj's symbols do not
//!   say it: a draft-pushed commit is on a remote and is still `○`.

use std::collections::HashSet;
use std::sync::Arc;

use jj_lib::backend::CommitId;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::workspace::Workspace;
use pollster::FutureExt;

use crate::{common, jj};

/// What tells the commits of a list apart.
pub struct Nodes {
    at: Option<CommitId>,
    immutable: HashSet<CommitId>,
    unpushed: HashSet<CommitId>,
}

impl Nodes {
    /// The nodes of the commits in `revset`.
    pub fn of(
        workspace: &Workspace,
        repo: &Arc<ReadonlyRepo>,
        revset: &str,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let immutable =
            common::revset_ids(workspace, repo, &format!("({revset}) & immutable()"), None)?;
        let at = common::working_copy_id(workspace, repo);
        let mut unpushed = HashSet::new();
        // With no `origin` there is nowhere to push, so nothing is marked.
        if jj::remote_url(workspace.workspace_root(), "origin")?.is_some() {
            let ids = common::revset_ids(
                workspace,
                repo,
                &format!("({revset}) ~ {}", jj::PUSHED),
                None,
            )?;
            unpushed.extend(ids);
        }
        // An `@` with no change and no description has nothing to push.
        if let Some(id) = &at
            && unpushed.contains(id)
        {
            let commit = repo.store().get_commit(id)?;
            if commit.description().is_empty() && commit.is_empty(repo.index()).block_on()? {
                unpushed.remove(id);
            }
        }
        Ok(Self {
            at,
            immutable: immutable.into_iter().collect(),
            unpushed,
        })
    }

    /// Whether `id` is on this machine alone, no remote bookmark reaching
    /// it as last fetched.
    pub fn is_unpushed(&self, id: &CommitId) -> bool {
        self.unpushed.contains(id)
    }

    /// Whether `id` is the work `@`.
    pub fn is_at(&self, id: &CommitId) -> bool {
        self.at.as_ref() == Some(id)
    }

    /// The symbol of `id`. The work `@` is `@` whatever else it is, as in
    /// `jj log`.
    pub fn symbol(&self, id: &CommitId) -> &'static str {
        match (self.is_at(id), self.immutable.contains(id)) {
            (true, _) => "@",
            (false, true) => "◆",
            (false, false) => "○",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, jj_ok};

    /// The work `@`, a commit made since the push, and the root commit,
    /// which jj always holds immutable, each have their symbol.
    #[test]
    fn each_commit_has_jjs_symbol() {
        let fx = Fixture::new("node-symbols");
        jj_ok(&fx.work, &["commit", "-m", "feat: not pushed"]);
        let (workspace, repo) = common::load_repo(&fx.work).expect("loads");
        let ids = common::revset_ids(&workspace, &repo, "::@", None).expect("ids");
        let nodes = Nodes::of(&workspace, &repo, "::@").expect("nodes");
        let symbols: Vec<&str> = ids.iter().map(|id| nodes.symbol(id)).collect();
        assert_eq!(symbols[..2], ["@", "○"], "{symbols:?}");
        assert_eq!(symbols.last(), Some(&"◆"), "{symbols:?}");
        assert!(nodes.is_at(&ids[0]) && !nodes.is_at(&ids[1]));
    }

    /// Which of `::@`, newest first, are unpushed.
    fn unpushed(repo: &std::path::Path) -> Vec<bool> {
        let (workspace, repo) = common::load_repo_now(repo).expect("loads");
        let ids = common::revset_ids(&workspace, &repo, "::@", None).expect("ids");
        let nodes = Nodes::of(&workspace, &repo, "::@").expect("nodes");
        ids.iter().map(|id| nodes.is_unpushed(id)).collect()
    }

    /// A commit is unpushed until a remote bookmark reaches it, a draft's
    /// too. The work `@` is when it has a change or a description, and an
    /// empty one is not. With no `origin` none is.
    #[test]
    fn a_commit_is_unpushed_until_a_remote_bookmark_reaches_it() {
        let fx = Fixture::new("node-unpushed");
        assert!(!unpushed(&fx.work).contains(&true), "all is pushed");
        jj_ok(&fx.work, &["commit", "-m", "feat: not pushed"]);
        assert_eq!(unpushed(&fx.work)[..3], [false, true, false]);
        jj_ok(&fx.work, &["describe", "-m", "wip"]);
        assert_eq!(unpushed(&fx.work)[..3], [true, true, false]);
        jj_ok(&fx.work, &["describe", "-m", ""]);
        std::fs::write(fx.work.join("a.txt"), "a\n").expect("write");
        assert_eq!(unpushed(&fx.work)[..3], [true, true, false]);
        jj_ok(&fx.work, &["git", "push", "--named", "draft=@-"]);
        assert_eq!(unpushed(&fx.work)[..3], [true, false, false]);
        jj_ok(&fx.work, &["git", "remote", "remove", "origin"]);
        assert!(!unpushed(&fx.work).contains(&true), "nowhere to push");
    }
}
