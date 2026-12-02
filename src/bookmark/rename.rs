//! `vc-x1 bookmark rename OLD NEW`: give a local bookmark a new name
//! at the commit it is at, as `jj bookmark rename` does.
//!
//! - OLD missing, or NEW in use, is refused in every repo of the scope
//!   before any is renamed.
//! - Local by default: a published OLD stays on `origin` under its old
//!   name, and is said so. `--push` renames it there too, pushing NEW
//!   and then deleting OLD on `origin`, a publish taking its own
//!   approval, the local OLD deleted last, so a failed push leaves OLD
//!   where it was and the step it stopped at named.
//! - `-s w`, the default in a dual workspace, renames in the work repo,
//!   `-s a` in the agent repo and `-s b` in both take `--yes`, and `-s
//!   p` renames in the repo `-R` names, as it is.

use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info};

use super::{BOOKMARK_SCOPE_DEFAULT, bookmark_repos, short, snapshot_all};
use crate::context::Context;
use crate::jj;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, repo_scope_parser,
};
use crate::subcommand::SubcommandRunner;

/// What a bookmark verb's messages are named by.
const LABEL: &str = "bookmark rename";

/// Give a bookmark a new name, locally, and on `origin` with `--push`.
#[derive(Args, Debug)]
pub struct RenameArgs {
    /// The bookmark's name now
    #[arg(value_name = "OLD", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names))]
    pub old: String,

    /// Its new name, not in use
    #[arg(
        value_name = "NEW",
        add = clap_complete::engine::ArgValueCompleter::new(crate::complete::bookmark_names)
    )]
    pub new: String,

    /// Rename it on `origin` too, pushing NEW and deleting OLD there
    #[arg(long)]
    pub push: bool,

    /// Where: a path in the workspace for `-s w|a|b`, or the repo
    /// itself for `-s p`, required there [default: the current
    /// directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Which repos: `w|work`, `a|agent` or `b|both` with `--yes`, or
    /// `p|por` with `-R`, `w` the default in a dual workspace
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(ALL_REPO_SCOPES),
        help = format!(
            "Which repos: {REPO_SCOPE_FORMS}, `a` and `b` with --yes, `p` with -R \
             {BOOKMARK_SCOPE_DEFAULT}"
        )
    )]
    pub scope: Option<RepoScope>,

    /// Rename a bookmark in the agent repo, `-s a` or `-s b`
    #[arg(short = 'y', long)]
    pub yes: bool,

    /// Print the renames it would make, and change nothing
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the `bookmark rename` op, flat, owned, clap-free.
#[derive(Debug)]
pub struct RenameParams {
    pub repos: Vec<PathBuf>,
    pub old: String,
    pub new: String,
    pub push: bool,
    pub dry_run: bool,
}

impl SubcommandRunner for RenameArgs {
    type Params = RenameParams;

    /// Resolve the scope to its repos ([`bookmark_repos`]), the agent
    /// side only with `--yes`, and refuse a rename to itself.
    fn to_params(&self) -> Result<Self::Params, String> {
        if self.old == self.new {
            return Err(format!("{LABEL}: '{}' is its own name already", self.old));
        }
        Ok(RenameParams {
            repos: bookmark_repos(
                self.scope.as_ref(),
                self.repo.as_deref(),
                LABEL,
                Some(("rename a bookmark", self.yes)),
            )?,
            old: self.old.clone(),
            new: self.new.clone(),
            push: self.push,
            dry_run: self.dry_run.value,
        })
    }

    /// Run the `bookmark rename` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        rename(ctx, params)
    }
}

/// One repo's rename: the commit OLD is at, and whether OLD is on
/// `origin`.
struct Plan<'a> {
    repo: &'a Path,
    at: String,
    published: bool,
}

/// Rename OLD to NEW in each repo of the scope, every repo checked
/// first, and with `push` on `origin` where OLD is published.
pub fn rename(ctx: &mut Context, params: &RenameParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("{LABEL}: enter {params:?}");
    let (old, new) = (&params.old, &params.new);
    snapshot_all(ctx, &params.repos)?;
    let mut plans = Vec::with_capacity(params.repos.len());
    for repo in &params.repos {
        if !jj::local_bookmark_exists(repo, old)? {
            return Err(format!(
                "{LABEL}: '{old}' is no local bookmark in {}",
                repo.display()
            )
            .into());
        }
        if jj::local_bookmark_exists(repo, new)? {
            return Err(format!("{LABEL}: '{new}' is in use in {}", repo.display()).into());
        }
        plans.push(Plan {
            repo,
            at: jj::cid_of(repo, old)?,
            published: jj::remote_bookmark_targets(repo, "origin")?.contains_key(old.as_str()),
        });
    }
    let dry = if params.dry_run { "[dry-run] " } else { "" };
    for p in &plans {
        let on_origin = p.published && params.push;
        info!(
            "{LABEL}: {dry}rename '{old}' to '{new}' at {}, {}, in {}",
            short(&p.at),
            if on_origin {
                "locally and on origin"
            } else {
                "locally"
            },
            p.repo.display()
        );
        if p.published && !params.push {
            info!(
                "{LABEL}: '{old}' stays on origin under its old name in {}, `--push` renaming it \
                 there",
                p.repo.display()
            );
        }
        if params.dry_run {
            continue;
        }
        let session = ctx.session(p.repo)?;
        session.bookmark_set(new, &p.at)?;
        if on_origin {
            session.git_push_bookmark(new, jj::Force::Refuse).map_err(|e| {
                format!(
                    "{LABEL}: pushing '{new}' failed in {}, '{old}' kept locally and on origin: {e}",
                    p.repo.display()
                )
            })?;
            session.git_push_delete_bookmark(old).map_err(|e| {
                format!(
                    "{LABEL}: '{new}' is pushed, and deleting '{old}' on origin failed in {}, \
                     '{old}' kept locally: {e}",
                    p.repo.display()
                )
            })?;
        }
        session.bookmark_delete(old)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, jj_ok, test_ctx};

    fn params(repos: &[&Path], old: &str, new: &str, push: bool) -> RenameParams {
        RenameParams {
            repos: repos.iter().map(|r| r.to_path_buf()).collect(),
            old: old.to_string(),
            new: new.to_string(),
            push,
            dry_run: false,
        }
    }

    /// Where `name` is, locally and on origin.
    fn state(repo: &Path, name: &str) -> (bool, bool) {
        (
            jj::local_bookmark_exists(repo, name).expect("local"),
            jj::remote_bookmark_targets(repo, "origin")
                .expect("remote")
                .contains_key(name),
        )
    }

    /// A local rename keeps the commit, OLD missing and NEW in use are
    /// refused, and a published OLD stays on origin without `--push`
    /// and is renamed there with it.
    #[test]
    fn a_bookmark_is_renamed_locally_and_on_origin_with_push() {
        let fx = Fixture::new("bm-rename");
        let w = fx.work.as_path();
        jj_ok(w, &["bookmark", "create", "one", "-r", "@-"]);
        let at = jj::cid_of(w, "one").unwrap();

        let mut dry = params(&[w], "one", "two", false);
        dry.dry_run = true;
        rename(&mut test_ctx(), &dry).expect("dry run");
        assert_eq!(state(w, "one"), (true, false));

        rename(&mut test_ctx(), &params(&[w], "one", "two", false)).expect("local");
        assert_eq!(state(w, "one"), (false, false));
        assert_eq!(jj::cid_of(w, "two").unwrap(), at);
        let err = rename(&mut test_ctx(), &params(&[w], "one", "three", false)).unwrap_err();
        assert!(err.to_string().contains("no local bookmark"), "{err}");
        let err = rename(&mut test_ctx(), &params(&[w], "two", "main", false)).unwrap_err();
        assert!(err.to_string().contains("in use"), "{err}");

        jj_ok(w, &["git", "push", "--named", "early=@-"]);
        rename(&mut test_ctx(), &params(&[w], "early", "kept", false)).expect("local only");
        assert_eq!(state(w, "kept"), (true, false));
        assert!(state(w, "early").1, "the old name stays on origin");

        jj_ok(w, &["git", "push", "--named", "pub=@-"]);
        rename(&mut test_ctx(), &params(&[w], "pub", "moved", true)).expect("with --push");
        assert_eq!(state(w, "pub"), (false, false));
        assert_eq!(state(w, "moved"), (true, true));
    }

    /// Working-copy edits jj has not seen are snapshotted before OLD
    /// resolves, so a bookmark on `@` is renamed at the `@` holding
    /// them, not left beside it on the `@` they supersede.
    #[test]
    fn the_working_copy_is_snapshotted_first() {
        let fx = Fixture::new("bm-rename-snap");
        let w = fx.work.as_path();
        jj_ok(w, &["bookmark", "create", "one", "-r", "@"]);
        std::fs::write(w.join("unseen.txt"), "unseen").expect("write");
        rename(&mut test_ctx(), &params(&[w], "one", "two", false)).expect("renamed");
        let at = jj_ok(w, &["log", "-r", "@", "--no-graph", "-T", "commit_id"]);
        assert_eq!(jj::cid_of(w, "two").unwrap(), at);
    }
}
