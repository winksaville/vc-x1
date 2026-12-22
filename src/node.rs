//! The symbol of a commit in a list, jj's own: `@` for the work `@`, `◆`
//! for a commit jj holds immutable, and `○` for any other.
//!
//! - The symbols are found for a revset's commits at once, so a list
//!   asks jj one time and not once for each line.
//! - They are characters, not colors, so a pipe and a paste keep them.

use std::collections::HashSet;
use std::sync::Arc;

use jj_lib::backend::CommitId;
use jj_lib::repo::ReadonlyRepo;
use jj_lib::workspace::Workspace;

use crate::common;

/// What tells the commits of a list apart.
pub struct Nodes {
    at: Option<CommitId>,
    immutable: HashSet<CommitId>,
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
        Ok(Self {
            at: common::working_copy_id(workspace, repo),
            immutable: immutable.into_iter().collect(),
        })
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
}
