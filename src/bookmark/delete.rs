//! `vc-x1 bookmark delete NAME`: delete one bookmark locally, and with
//! `--push` on `origin` too, the disposal a cycle's bookmark gets at
//! Land, in one invocation rather than `jj bookmark delete` and a `jj
//! git push`.
//!
//! - Local by default, as every bookmark verb is but a `--push`: a
//!   published bookmark stays on `origin`, and is said so.
//! - With `--push` the remote goes first, then the local, so a push
//!   that fails leaves the local bookmark, and a rerun finishes the job:
//!   a side already gone is no error, so `--push` on a bookmark whose
//!   local is gone deletes the remote alone.
//! - `NAME@origin --push`, jj's name for origin's bookmark, deletes it
//!   on `origin` alone and keeps the local one, and without `--push`
//!   it is refused, a delete on `origin` being a push.
//! - The commits stay: jj keeps a commit visible after its bookmark is
//!   gone, so a deletion is undone by recreating the bookmark at the
//!   commit it prints.
//! - `-s w`, the default in a dual workspace, deletes in the work repo,
//!   `-s a` in the agent repo, `-s b` in both, and `-s p` in the repo
//!   `-R` names, as it is.
//! - A failure restores the repo from a `jj op` snapshot when the
//!   remote was untouched.

use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info, warn};

use super::{BOOKMARK_SCOPE_DEFAULT, bookmark_repos};
use crate::context::Context;
use crate::jj;
use crate::logging::VC;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, repo_scope_parser,
};
use crate::subcommand::SubcommandRunner;

/// What a bookmark verb's messages are named by.
const LABEL: &str = "bookmark delete";

/// Which side of a bookmark a deletion leaves, the CLI's local delete
/// keeping the remote and the Land's cleanup choosing either.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// The local bookmark is kept, only `origin`'s deleted.
    Local,
    /// The remote bookmark is kept, only the local one deleted.
    Remote,
}

/// Delete a bookmark locally, and on `origin` with `--push`.
#[derive(Args, Debug)]
pub struct DeleteArgs {
    /// The bookmark to delete, or `NAME@origin` for origin's alone,
    /// with `--push`
    #[arg(value_name = "NAME", add = clap_complete::engine::ArgValueCompleter::new(crate::complete::delete_bookmark_names))]
    pub bookmark: String,

    /// Delete it on `origin` too, a publish
    #[arg(long)]
    pub push: bool,

    /// Where: a path in the workspace for `-s w|a|b`, or the repo
    /// itself for `-s p`, required there [default: the current
    /// directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Which repos, `w` the default in a dual workspace
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(ALL_REPO_SCOPES),
        help = format!("Which repos: {REPO_SCOPE_FORMS}, `p` with -R {BOOKMARK_SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    /// Print the deletions it would make, and change nothing
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the `bookmark delete` op, flat, owned, clap-free.
#[derive(Debug)]
pub struct DeleteBookmarkParams {
    pub repos: Vec<PathBuf>,
    pub bookmark: String,
    pub skip: Option<Keep>,
    pub dry_run: bool,
}

impl TryFrom<&DeleteArgs> for DeleteBookmarkParams {
    type Error = String;

    /// Resolve the scope to its repos
    /// ([`bookmark_repos`]), a delete without `--push` keeping the
    /// remote.
    fn try_from(a: &DeleteArgs) -> Result<Self, String> {
        // `NAME@origin` is origin's bookmark alone, as jj names it.
        let (bookmark, origin_alone) = match a.bookmark.strip_suffix("@origin") {
            Some(name) if !name.is_empty() => (name.to_string(), true),
            _ => (a.bookmark.clone(), false),
        };
        if origin_alone && !a.push {
            return Err(format!(
                "{LABEL}: '{}' is origin's '{bookmark}', and deleting it there is a push: `{LABEL} \
                 {} --push` deletes it on origin alone, keeping the local one",
                a.bookmark, a.bookmark
            ));
        }
        Ok(DeleteBookmarkParams {
            repos: bookmark_repos(a.scope.as_ref(), a.repo.as_deref(), LABEL, None)?,
            bookmark,
            skip: if origin_alone {
                Some(Keep::Local)
            } else if a.push {
                None
            } else {
                Some(Keep::Remote)
            },
            dry_run: a.dry_run.value,
        })
    }
}

impl SubcommandRunner for DeleteArgs {
    type Params = DeleteBookmarkParams;

    /// Delegate to the `TryFrom<&DeleteArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        DeleteBookmarkParams::try_from(self)
    }

    /// Run the `bookmark delete` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        debug!("{LABEL}: enter {params:?}");
        for repo in &params.repos {
            delete_bookmark(ctx, repo, &params.bookmark, params.skip, params.dry_run)?;
        }
        Ok(())
    }
}

/// Delete `name` in `repo`, the remote then the local, `skip` keeping
/// one side, printing the commit it was at so the deletion can be
/// undone. A side already gone is no error, and a bookmark gone on
/// both sides is reported and left.
pub fn delete_bookmark(
    ctx: &mut Context,
    repo: &Path,
    name: &str,
    skip: Option<Keep>,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let local = jj::local_bookmark_exists(repo, name)?;
    let remote = jj::remote_bookmark_targets(repo, "origin")?
        .get(name)
        .cloned();
    let at = if local {
        Some(jj::cid_of(repo, name)?)
    } else {
        remote.clone()
    };
    let (del_remote, del_local) = (
        remote.is_some() && skip != Some(Keep::Remote),
        local && skip != Some(Keep::Local),
    );
    let kept_remote = remote.is_some() && skip == Some(Keep::Remote);
    if !del_remote && !del_local {
        if kept_remote {
            warn!(
                "{LABEL}: '{name}' is on origin alone in {}, and `--push` deletes it there",
                repo.display()
            );
        } else if skip == Some(Keep::Local) {
            warn!(
                "{LABEL}: '{name}' is not on origin in {}, so there is nothing to delete there",
                repo.display()
            );
        } else {
            warn!(
                "{LABEL}: '{name}' has nothing to delete in {}, as asked",
                repo.display()
            );
        }
        return Ok(());
    }
    let at = at.unwrap_or_default();
    let dry = if dry_run { "[dry-run] " } else { "" };
    if del_remote {
        info!("{LABEL}: {dry}delete '{name}' on origin, at {at}");
    }
    if del_local {
        info!("{LABEL}: {dry}delete '{name}' locally, at {at}");
    }
    if kept_remote {
        info!("{LABEL}: '{name}' stays on origin, and `--push` deletes it there");
    }
    if dry_run {
        return Ok(());
    }
    if del_remote {
        ctx.session(repo)?.git_push_delete_bookmark(name)?;
    }
    if del_local {
        ctx.session(repo)?.bookmark_delete(name)?;
    }
    if local && !del_local {
        info!(
            "{LABEL}: done, the local '{name}' kept, and a push of it would bring it back to origin"
        );
    } else {
        info!("{LABEL}: done, {}", bring_back(repo, name, &at));
    }
    Ok(())
}

/// Delete a cycle's two bookmarks, its CBM `cbm` and the OBM that marks
/// its opening, as [`delete_bookmark`] does each. An OBM that is on
/// neither side, or only on the side `skip` keeps, is passed over, a
/// bookmark made by hand having none.
pub fn delete_cycle(
    ctx: &mut Context,
    repo: &Path,
    cbm: &str,
    skip: Option<Keep>,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let obm = crate::cycle::marks::obm(cbm);
    let local = jj::local_bookmark_exists(repo, &obm)?;
    let remote = jj::remote_bookmark_targets(repo, "origin")?;
    let on_origin = remote.contains_key(&obm);
    let opening = (local && skip != Some(Keep::Local)) || (on_origin && skip != Some(Keep::Remote));
    // A CBM gone from both sides is what a delete that failed between
    // the two leaves, and the OBM is then what is left to delete.
    if !opening || remote.contains_key(cbm) || jj::local_bookmark_exists(repo, cbm)? {
        delete_bookmark(ctx, repo, cbm, skip, dry_run)?;
    }
    if opening {
        delete_bookmark(ctx, repo, &obm, skip, dry_run)?;
    }
    Ok(())
}

/// The command that brings a deleted bookmark back, locally: `bookmark
/// create` in the one repo it was deleted in, `-s p` taking that repo
/// as it is, so the work repo, the agent repo, and a plain repo alike,
/// and it makes one that `origin` still tracks, which `jj bookmark
/// create` refuses.
pub(crate) fn bring_back(repo: &Path, name: &str, at: &str) -> String {
    format!(
        "`{VC} bookmark create {name} {at} -s p -R {}` would bring it back, locally",
        repo.display()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, jj_ok, test_ctx};

    /// Where `name` is, locally and on origin, as commit ids.
    fn state(repo: &Path, name: &str) -> (bool, bool) {
        (
            jj::local_bookmark_exists(repo, name).expect("local"),
            jj::remote_bookmark_targets(repo, "origin")
                .expect("remote")
                .contains_key(name),
        )
    }

    /// A published bookmark in the fixture's work repo.
    fn published(fx: &Fixture, name: &str) {
        jj_ok(&fx.work, &["git", "push", "--named", &format!("{name}=@-")]);
        assert_eq!(state(&fx.work, name), (true, true));
    }

    /// Both sides go with no side kept, one side kept leaves it, a side
    /// already gone is no error, and a dry run changes nothing.
    #[test]
    fn a_bookmark_is_deleted_locally_and_on_origin() {
        let fx = Fixture::new("bm-delete");
        published(&fx, "both");
        delete_bookmark(&mut test_ctx(), &fx.work, "both", None, true).expect("dry run");
        assert_eq!(
            state(&fx.work, "both"),
            (true, true),
            "a dry run changes nothing"
        );
        delete_bookmark(&mut test_ctx(), &fx.work, "both", None, false).expect("deleted");
        assert_eq!(state(&fx.work, "both"), (false, false));
        delete_bookmark(&mut test_ctx(), &fx.work, "both", None, false).expect("gone already");

        published(&fx, "keep-local");
        delete_bookmark(
            &mut test_ctx(),
            &fx.work,
            "keep-local",
            Some(Keep::Local),
            false,
        )
        .expect("remote deleted");
        assert_eq!(state(&fx.work, "keep-local"), (true, false));

        published(&fx, "keep-remote");
        delete_bookmark(
            &mut test_ctx(),
            &fx.work,
            "keep-remote",
            Some(Keep::Remote),
            false,
        )
        .expect("local deleted");
        assert_eq!(state(&fx.work, "keep-remote"), (false, true));
    }

    /// A bookmark deleted locally and still tracked on `origin` is
    /// brought back by the command the hint names, run as written.
    #[test]
    fn the_hint_brings_a_deleted_bookmark_back() {
        use crate::{Cli, Commands};
        use clap::Parser;
        let fx = Fixture::new("bm-delete-bring-back");
        published(&fx, "back");
        let at = jj_ok(
            &fx.work,
            &["log", "-r", "back", "--no-graph", "-T", "commit_id"],
        );
        delete_bookmark(&mut test_ctx(), &fx.work, "back", Some(Keep::Remote), false)
            .expect("local deleted");
        assert_eq!(
            state(&fx.work, "back"),
            (false, true),
            "origin still tracks it"
        );

        let hint = bring_back(&fx.work, "back", &at);
        let cmd = hint
            .split('`')
            .nth(1)
            .expect("the hint quotes a command")
            .to_string();
        let mut argv: Vec<&str> = cmd.split(' ').collect();
        assert_eq!(argv[..3], ["vc-x1", "bookmark", "create"], "{hint}");
        argv.retain(|a| !a.is_empty());
        let a = match Cli::try_parse_from(&argv) {
            Ok(Cli {
                command: Some(Commands::Bookmark(b)),
                ..
            }) => b,
            other => panic!("expected bookmark: {:?}", other.err()),
        };
        let crate::bookmark::BookmarkCommand::Create(c) = a.command else {
            panic!("expected bookmark create");
        };
        let p =
            <super::super::create::CreateArgs as SubcommandRunner>::to_params(&c).expect("params");
        super::super::create::create(&mut test_ctx(), &p).expect("brought back");
        assert_eq!(state(&fx.work, "back"), (true, true));
        assert_eq!(
            jj_ok(
                &fx.work,
                &["log", "-r", "back", "--no-graph", "-T", "commit_id"]
            ),
            at,
            "at the commit it was deleted from"
        );
    }

    /// The CLI deletes locally, and on origin with `--push`.
    #[test]
    fn the_cli_is_local_unless_push() {
        use crate::{Cli, Commands};
        use clap::Parser;
        let fx = Fixture::new("bm-delete-cli");
        let params = |argv: &[&str]| {
            let mut a = match Cli::try_parse_from(argv) {
                Ok(Cli {
                    command:
                        Some(Commands::Bookmark(crate::bookmark::BookmarkArgs {
                            command: crate::bookmark::BookmarkCommand::Delete(a),
                        })),
                    ..
                }) => a,
                other => panic!("expected bookmark delete: {other:?}"),
            };
            a.repo = Some(fx.work.clone());
            DeleteBookmarkParams::try_from(&a)
        };
        let local = params(&["vc-x1", "bookmark", "delete", "b"]).expect("local");
        assert_eq!(local.skip, Some(Keep::Remote));
        let both = params(&["vc-x1", "bookmark", "delete", "b", "--push"]).expect("both");
        assert_eq!(both.skip, None);

        published(&fx, "pub");
        let mut ctx = test_ctx();
        delete_bookmark(&mut ctx, &fx.work, "pub", local.skip, false).expect("local");
        assert_eq!(state(&fx.work, "pub"), (false, true), "origin keeps it");
        delete_bookmark(&mut ctx, &fx.work, "pub", both.skip, false).expect("--push");
        assert_eq!(
            state(&fx.work, "pub"),
            (false, false),
            "the remote alone, the local gone"
        );

        // `NAME@origin` is origin's alone: refused without `--push`, and
        // with it the local bookmark kept.
        let err = params(&["vc-x1", "bookmark", "delete", "b@origin"]).unwrap_err();
        assert!(err.contains("deleting it there is a push"), "{err}");
        assert!(err.contains("`bookmark delete b@origin --push`"), "{err}");
        let origin = params(&["vc-x1", "bookmark", "delete", "pub2@origin", "--push"])
            .expect("origin's alone");
        assert_eq!(origin.bookmark, "pub2");
        assert_eq!(origin.skip, Some(Keep::Local));
        published(&fx, "pub2");
        delete_bookmark(&mut ctx, &fx.work, &origin.bookmark, origin.skip, false)
            .expect("on origin");
        assert_eq!(state(&fx.work, "pub2"), (true, false), "the local kept");
        delete_bookmark(&mut ctx, &fx.work, &origin.bookmark, origin.skip, false)
            .expect("not on origin, nothing to do");
    }
}
