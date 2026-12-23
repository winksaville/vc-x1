//! `show` subcommand: for each commit in a revision range, print
//! author / committer / ids / parents / children / branches /
//! follows / precedes / description, its title beside the label / a
//! changed-files summary.
//!
//! - `ShowArgs`: the clap surface. It flattens
//!   `options_flags::common_args::CommonArgs` plus a `-f`/`--files`
//!   cap (a raw `String`, parsed at the boundary into [`FileLimit`]).
//! - `ShowParams`: clap-free. It embeds `common::CommonParams` and
//!   the parsed `FileLimit`, and is built via `TryFrom<&ShowArgs>`
//!   at the binary edge.
//! - `show(&Context, &ShowParams)`: the op, `for_each_repo`, one
//!   `show_one_commit` per commit.

use std::sync::Arc;

use chrono::Offset;
use clap::Args;
use jj_lib::backend::TreeValue;
use jj_lib::commit::Commit;
use jj_lib::object_id::ObjectId;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::workspace::Workspace;
use pollster::FutureExt;

use log::{debug, info};

use crate::common::{self, CommonParams};
use crate::context::Context;
use crate::options_flags::common_args::CommonArgs;
use crate::subcommand::SubcommandRunner;

/// Parsed file limit: None (suppress), Some(n) (cap at n), or all.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileLimit {
    /// Don't show changed files section at all.
    None,
    /// Show up to N files (with first/last split if truncated).
    Cap(usize),
    /// Show all files.
    All,
}

impl FileLimit {
    /// Parse the `--files` flag string into a `FileLimit`: `"0"` ->
    /// None, `"all"` -> All, otherwise a positive integer -> Cap(n).
    /// Called at the boundary by `ShowParams::try_from`.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s {
            "0" => Ok(FileLimit::None),
            "all" => Ok(FileLimit::All),
            _ => s
                .parse::<usize>()
                .map(FileLimit::Cap)
                .map_err(|_| format!("invalid file limit '{s}': expected number, 0, or 'all'")),
        }
    }
}

#[derive(Args, Debug)]
pub struct ShowArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    /// Max changed files: number, 0 (none), or 'all'
    #[arg(short = 'f', long = "files", default_value = "50")]
    pub files: String,
}

/// Clap-free params for `show`: `CommonParams` plus the parsed
/// `FileLimit`.
#[derive(Debug)]
pub struct ShowParams {
    pub common: CommonParams,
    pub files: FileLimit,
}

impl TryFrom<&ShowArgs> for ShowParams {
    type Error = String;

    /// Resolve clap `ShowArgs` into `ShowParams`: delegate to
    /// `CommonParams::new` for the shared fields and parse
    /// `--files` into `FileLimit` at the boundary. Fallible for two
    /// reasons (`resolve_repos` or `FileLimit::parse`), and both
    /// errors surface as `String` for uniform handling in `main`.
    fn try_from(a: &ShowArgs) -> Result<Self, String> {
        Ok(ShowParams {
            common: CommonParams::new(&a.common, "@")?,
            files: FileLimit::parse(&a.files)?,
        })
    }
}

impl SubcommandRunner for ShowArgs {
    type Params = ShowParams;

    /// Delegate to the existing `TryFrom<&ShowArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        ShowParams::try_from(self)
    }

    /// Run the existing `show` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        show(ctx, params)
    }
}

/// Print full details + a changed-files summary for each commit in
/// the resolved range.
///
/// `_ctx` is unused (show has no user-config or `--log` consumer).
/// It is present for the uniform subcommand-layer signature.
pub fn show(_ctx: &Context, params: &ShowParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("show: enter");
    let c = &params.common;

    common::for_each_repo(&c.repos, &c.header, |workspace, repo| {
        let ids = common::revset_ids(workspace, repo, &c.revset, c.limit)?;
        let at = common::working_copy_id(workspace, repo);

        let mut first = true;
        for commit_id in &ids {
            if !first {
                info!("----------------------------------------");
            }
            first = false;

            let commit = repo.store().get_commit(commit_id)?;
            let is_at = at.as_ref() == Some(commit_id);
            show_one_commit(&commit, workspace, repo, params.files, is_at)?;
        }
        Ok(())
    })?;
    debug!("show: exit");
    Ok(())
}

fn show_one_commit(
    commit: &Commit,
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    file_limit: FileLimit,
    is_primary: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    // Author
    let author = commit.author();
    info!(
        "Author:      {} <{}> ({})",
        author.name,
        author.email,
        format_timestamp(&author.timestamp)
    );

    // Committer
    let committer = commit.committer();
    info!(
        "Committer:   {} <{}> ({})",
        committer.name,
        committer.email,
        format_timestamp(&committer.timestamp)
    );

    // Ids
    let ids_line = ids_line(commit, &common::format_bookmarks_at(repo, commit.id()));
    if is_primary {
        info!("Ids:         {}", common::bold(&ids_line));
    } else {
        info!("Ids:         {ids_line}");
    }

    // Parents
    let root_commit_id = repo.store().root_commit_id().clone();
    for parent_id in commit.parent_ids() {
        if *parent_id == root_commit_id {
            continue;
        }
        let parent = repo.store().get_commit(parent_id)?;
        let bm = common::format_bookmarks_at(repo, parent.id());
        info!("Parent:      {}", common::format_commit_short(&parent, &bm));
    }

    // Children
    let children_ids =
        common::resolve_revset(workspace, repo, &format!("children({})", commit.id().hex()))?;
    for child_id in &children_ids {
        if *child_id == root_commit_id {
            continue;
        }
        let child = repo.store().get_commit(child_id)?;
        let bm = common::format_bookmarks_at(repo, child.id());
        info!("Child:       {}", common::format_commit_short(&child, &bm));
    }

    // Branches
    let branches_str = format_branches(commit, workspace, repo)?;
    info!("Branches:    {branches_str}");

    // Follows
    let follows = find_nearest_tag(commit, workspace, repo, true)?;
    info!("Follows:     {}", follows.as_deref().unwrap_or("")); // OK: obvious

    // Precedes
    let precedes = find_nearest_tag(commit, workspace, repo, false)?;
    info!("Precedes:    {}", precedes.as_deref().unwrap_or("")); // OK: obvious

    // Description
    for line in description_lines(commit.description()) {
        info!("{line}");
    }

    // Changed files
    if file_limit != FileLimit::None {
        print_diff(commit, repo, file_limit)?;
    }

    Ok(())
}

fn find_nearest_tag(
    commit: &Commit,
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    ancestor: bool,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let commit_hex = commit.id().hex();

    let revset_str = if ancestor {
        format!("heads(tags() & ::{})", commit_hex)
    } else {
        format!("roots(tags() & {}::)", commit_hex)
    };

    let tag_ids = common::resolve_revset(workspace, repo, &revset_str)?;
    if tag_ids.is_empty() {
        return Ok(None);
    }

    let tag_id = &tag_ids[0];
    let view = repo.view();
    for (name, local_remote) in view.tags() {
        if local_remote
            .local_target
            .adds()
            .flatten()
            .any(|id| id == tag_id)
        {
            return Ok(Some(name.as_str().to_string()));
        }
    }

    Ok(None)
}

fn format_branches(
    commit: &Commit,
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
) -> Result<String, Box<dyn std::error::Error>> {
    let commit_hex = commit.id().hex();
    let view = repo.view();
    let mut names: Vec<String> = Vec::new();

    for (name, local_remote) in view.bookmarks() {
        for bookmark_id in local_remote.local_target.adds().flatten() {
            let revset_str = format!("{} & ::{}", commit_hex, bookmark_id.hex());
            let results = common::resolve_revset(workspace, repo, &revset_str)?;
            if !results.is_empty() {
                names.push(name.as_str().to_string());
                break;
            }
        }

        for (remote_name, remote_ref) in &local_remote.remote_refs {
            if remote_name.as_str() == "git" {
                continue;
            }
            for bookmark_id in remote_ref.target.adds().flatten() {
                let revset_str = format!("{} & ::{}", commit_hex, bookmark_id.hex());
                let results = common::resolve_revset(workspace, repo, &revset_str)?;
                if !results.is_empty() {
                    names.push(format!("{}@{}", name.as_str(), remote_name.as_str()));
                    break;
                }
            }
        }
    }

    Ok(names.join(", "))
}

fn format_timestamp(ts: &jj_lib::backend::Timestamp) -> String {
    let millis = ts.timestamp.0;
    let secs = millis / 1000;
    let tz_minutes = ts.tz_offset;

    let dt = chrono::DateTime::from_timestamp(secs, 0)
        .unwrap_or_default() // OK: invalid timestamp -> epoch for display
        .with_timezone(
            // OK: invalid tz -> UTC for display
            &chrono::FixedOffset::east_opt(tz_minutes * 60).unwrap_or(chrono::Utc.fix()),
        );

    dt.format("%Y-%m-%d %H:%M:%S").to_string()
}

/// A commit's change id and commit id, 12 characters each, and the
/// `bookmarks` on it. `Branches:` has every bookmark that reaches it, and
/// `Description:` has its title.
fn ids_line(commit: &Commit, bookmarks: &str) -> String {
    let commit_id: String = commit.id().hex().chars().take(12).collect();
    format!("{} {commit_id} {bookmarks}", common::format_chid(commit))
        .trim_end()
        .to_string()
}

/// The lines of a commit's description `desc`: the label with the title
/// beside it, and then the body, indented. A description with no title has
/// the label alone, and one with no body has no line after it.
fn description_lines(desc: &str) -> Vec<String> {
    let mut lines = desc.lines();
    let title = lines.next().unwrap_or_default(); // OK: no description, so no title
    let label = format!("Description: {title}");
    let body = lines.skip_while(|l| l.is_empty());
    std::iter::once(label.trim_end().to_string())
        .chain(body.map(|l| format!("    {l}")))
        .collect()
}

fn print_diff(
    commit: &Commit,
    repo: &Arc<ReadonlyRepo>,
    file_limit: FileLimit,
) -> Result<(), Box<dyn std::error::Error>> {
    let parent_tree = commit.parent_tree(repo.index()).block_on()?;
    let commit_tree = commit.tree();

    let diff_iter = common::tree_diff(&parent_tree, &commit_tree);

    let mut lines: Vec<String> = Vec::new();
    for entry in diff_iter {
        let diff = entry.values?;
        let before = diff.before.as_resolved().cloned().flatten();
        let after = diff.after.as_resolved().cloned().flatten();

        if matches!(&before, Some(TreeValue::Tree(_))) || matches!(&after, Some(TreeValue::Tree(_)))
        {
            continue;
        }

        let path_str = entry.path.as_internal_file_string().to_string();

        let line = match (before, after) {
            (None, Some(value)) => {
                format!("    Added {} {path_str}", file_type_str(&value))
            }
            (Some(_), None) => {
                format!(
                    "    Removed {} {path_str}",
                    file_type_str_from_merged(&diff.before),
                )
            }
            (Some(_), Some(value)) => {
                format!("    Modified {} {path_str}", file_type_str(&value))
            }
            (None, None) => continue,
        };
        lines.push(line);
    }

    let total = lines.len();
    let cap = match file_limit {
        FileLimit::All | FileLimit::None => 0,
        FileLimit::Cap(n) => n,
    };
    let show_all = cap == 0 || total <= cap;

    if show_all {
        info!("Changed files: {total}");
        for line in &lines {
            info!("{line}");
        }
    } else {
        info!("Changed files: {total}, showing first {cap}");
        for line in &lines[..cap] {
            info!("{line}");
        }
    }

    Ok(())
}

fn file_type_str(value: &TreeValue) -> &'static str {
    match value {
        TreeValue::File {
            executable: false, ..
        } => "regular file",
        TreeValue::File {
            executable: true, ..
        } => "executable file",
        TreeValue::Symlink(_) => "symlink",
        TreeValue::Tree(_) => "tree",
        TreeValue::GitSubmodule(_) => "git submodule",
    }
}

fn file_type_str_from_merged(merged: &jj_lib::merge::Merge<Option<TreeValue>>) -> &'static str {
    if let Some(Some(value)) = merged.as_resolved() {
        file_type_str(value)
    } else {
        "file"
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;

    use crate::{Cli, Commands};

    fn parse(args: &[&str]) -> super::ShowArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Show(a)) => a,
            _ => panic!("expected Show"),
        }
    }

    /// The title is beside the label and the body under it, and what a
    /// description lacks adds nothing.
    #[test]
    fn the_title_is_beside_the_description_label() {
        for (desc, lines) in [
            ("", &["Description:"][..]),
            ("feat: a\n", &["Description: feat: a"]),
            (
                "feat: a\n\nWhy.\n\nHow.\n",
                &["Description: feat: a", "    Why.", "    ", "    How."],
            ),
        ] {
            assert_eq!(super::description_lines(desc), lines);
        }
    }

    /// `Ids:` has the change id, the commit id, and the bookmarks on the
    /// commit, and no title.
    #[test]
    fn the_ids_line_has_no_title() {
        let fx = crate::test_helpers::Fixture::new("show-ids");
        let (_, repo) = crate::common::load_repo(&fx.work).expect("loads");
        let id = crate::jj::cid_of(&fx.work, "@-").expect("a commit");
        let id = jj_lib::backend::CommitId::try_from_hex(&id).expect("an id");
        let commit = jj_lib::repo::Repo::store(&*repo)
            .get_commit(&id)
            .expect("a commit");
        let ids = [
            crate::jj::chid_of(&fx.work, "@-").expect("a change"),
            crate::jj::cid_short_of(&fx.work, "@-").expect("an id"),
        ];
        assert_eq!(super::ids_line(&commit, ""), ids.join(" "));
        let on = crate::common::format_bookmarks_at(&repo, commit.id());
        assert_eq!(on, "main");
        assert_eq!(
            super::ids_line(&commit, &on),
            format!("{} main", ids.join(" "))
        );
    }

    #[test]
    fn defaults() {
        let args = parse(&["vc-x1", "show"]);
        assert_eq!(args.common.revision, None);
        assert_eq!(args.common.repo, None);
        assert_eq!(args.common.scope, None);
        assert_eq!(args.files, "50");
        assert_eq!(args.common.limit, None);
    }

    #[test]
    fn with_revision() {
        let args = parse(&["vc-x1", "show", "-r", "@-"]);
        assert_eq!(args.common.revision.as_deref(), Some("@-"));
    }

    #[test]
    fn with_repo() {
        let args = parse(&["vc-x1", "show", "-R", ".claude"]);
        assert_eq!(args.common.repo, Some(PathBuf::from(".claude")));
    }

    #[test]
    fn with_scope_work() {
        use crate::options_flags::scope::{Scope, Side};
        let args = parse(&["vc-x1", "show", "-s", "work"]);
        assert_eq!(args.common.scope, Some(Scope(vec![Side::Work])));
    }

    /// The old positional is a clap error.
    #[test]
    fn positional_is_an_error() {
        assert!(Cli::try_parse_from(["vc-x1", "show", "@-"]).is_err());
    }

    #[test]
    fn with_file_limit_flag() {
        let args = parse(&["vc-x1", "show", "-f", "0"]);
        assert_eq!(args.files, "0");
    }

    #[test]
    fn with_file_limit_all() {
        let args = parse(&["vc-x1", "show", "-f", "all"]);
        assert_eq!(args.files, "all");
    }

    #[test]
    fn with_commit_limit() {
        let args = parse(&["vc-x1", "show", "-n", "5"]);
        assert_eq!(args.common.limit, Some(5));
    }

    #[test]
    fn all_opts() {
        let args = parse(&[
            "vc-x1", "show", "-r", "@--", "-R", "/tmp", "-f", "100", "-n", "3",
        ]);
        assert_eq!(args.common.revision.as_deref(), Some("@--"));
        assert_eq!(args.common.repo, Some(PathBuf::from("/tmp")));
        assert_eq!(args.files, "100");
        assert_eq!(args.common.limit, Some(3));
    }

    #[test]
    fn params_from_args_defaults() {
        // ShowParams::try_from goes through the binary-edge resolution
        // and parses --files into a FileLimit. Default "50" -> Cap(50).
        use super::{FileLimit, ShowParams};
        let args = parse(&["vc-x1", "show"]);
        let params = ShowParams::try_from(&args).unwrap();
        assert_eq!(params.common.repos, vec![PathBuf::from(".")]);
        assert_eq!(params.common.revset, "@");
        assert_eq!(params.files, FileLimit::Cap(50));
    }

    #[test]
    fn params_from_args_files_variants() {
        use super::{FileLimit, ShowParams};
        let args = parse(&["vc-x1", "show", "-f", "0"]);
        assert_eq!(ShowParams::try_from(&args).unwrap().files, FileLimit::None);
        let args = parse(&["vc-x1", "show", "-f", "all"]);
        assert_eq!(ShowParams::try_from(&args).unwrap().files, FileLimit::All);
        let args = parse(&["vc-x1", "show", "-f", "5"]);
        assert_eq!(
            ShowParams::try_from(&args).unwrap().files,
            FileLimit::Cap(5)
        );
    }

    #[test]
    fn params_from_args_files_invalid() {
        // FileLimit::parse error surfaces through ShowParams::try_from.
        use super::ShowParams;
        let args = parse(&["vc-x1", "show", "-f", "bogus"]);
        let err = ShowParams::try_from(&args).unwrap_err();
        assert!(err.contains("invalid file limit"), "got: {err}");
    }
}
