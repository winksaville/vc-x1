//! `list` subcommand: list commits in a jj repo, one per line:
//! its symbol + changeID + ochid (padded) + bookmarks + `(empty)` when it
//! changes no file + title, the line of `@` bolded, under a line that
//! names the columns. A `*` after the symbol marks a commit that is not
//! pushed.
//!
//! - `ListArgs`: clap surface, and flattens
//!   `options_flags::common_args::CommonArgs` plus a `-w`/`--width`
//!   for the ochid column.
//! - `ListParams`: clap-free, and embeds `common::CommonParams` + `width`.
//!   Built via `TryFrom<&ListArgs>` at the binary edge.
//! - `list(&Context, &ListParams)`: the op, `for_each_repo` +
//!   `format_commit_with_ochid`, the symbol from `node`.

use clap::Args;
use jj_lib::repo::Repo;
use log::{debug, info, trace, warn};

use crate::common::{self, CommonParams, Header};
use crate::context::Context;
use crate::node::Nodes;
use crate::options_flags::common_args::CommonArgs;
use crate::subcommand::SubcommandRunner;

/// CLI args for `list`: the shared read-only commit-query args plus
/// the ochid column width.
#[derive(Args, Debug)]
pub struct ListArgs {
    #[command(flatten)]
    pub common: CommonArgs,

    /// ochid column width
    #[arg(short = 'w', long = "width", default_value_t = DEFAULT_OCHID_WIDTH)]
    pub width: usize,
}

const DEFAULT_OCHID_WIDTH: usize = 21;

/// Clap-free params for `list`, and embeds `CommonParams` and the ochid
/// column width.
#[derive(Debug)]
pub struct ListParams {
    pub common: CommonParams,
    pub width: usize,
}

impl TryFrom<&ListArgs> for ListParams {
    type Error = String;

    /// Resolve clap `ListArgs` into `ListParams`: delegate to
    /// `CommonParams::new` for the shared fields. Copy `width`
    /// straight over (clap-applied default already resolved).
    fn try_from(a: &ListArgs) -> Result<Self, String> {
        Ok(ListParams {
            common: CommonParams::new(&a.common, "::@")?,
            width: a.width,
        })
    }
}

impl SubcommandRunner for ListArgs {
    type Params = ListParams;

    /// Delegate to the existing `TryFrom<&ListArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        ListParams::try_from(self)
    }

    /// Run the existing `list` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        list(ctx, params)
    }
}

/// The line that names the columns, the ochid column `width` wide, saying
/// what `*` means when a line below has one.
fn columns(width: usize, marked: bool) -> String {
    let names = format!("{:<12}  {:<width$}  TITLE", "CHANGEID", "OCHID");
    match marked {
        true => format!("   {names}  (* UNPUSHED)"),
        false => format!("  {names}"),
    }
}

/// List commits in the resolved range with the ochid column. `-L`, no
/// label, drops the line that names the columns too, and the `*`, for a
/// script.
///
/// `_ctx` is unused (list has no user-config or `--log` consumer).
/// It's present for the uniform subcommand-layer signature.
pub fn list(_ctx: &Context, params: &ListParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("list: enter");
    let c = &params.common;
    trace!("list: revset={} limit={:?}", c.revset, c.limit);

    common::for_each_repo(&c.repos, &c.header, |workspace, repo| {
        let ids = common::revset_ids(workspace, repo, &c.revset, c.limit)?;
        debug!("list: {} commits", ids.len());

        if ids.is_empty() {
            warn!("list: the revset '{}' has no commits", c.revset);
            return Ok(());
        }
        let nodes = Nodes::of(workspace, repo, &c.revset)?;
        let labeled = matches!(c.header, Header::Label(_));
        let marked = labeled && ids.iter().any(|id| nodes.is_unpushed(id));
        if labeled {
            info!("{}", columns(params.width, marked));
        }

        for commit_id in &ids {
            let commit = repo.store().get_commit(commit_id)?;
            let bookmarks = common::format_bookmarks_at(repo, commit_id);
            let line = common::format_commit_with_ochid(repo, &commit, params.width, &bookmarks)?;
            let mark = match (marked, nodes.is_unpushed(commit_id)) {
                (true, true) => "*",
                (true, false) => " ",
                (false, _) => "",
            };
            let line = format!("{}{mark} {line}", nodes.symbol(commit_id));
            if nodes.is_at(commit_id) {
                info!("{}", common::bold(&line));
            } else {
                info!("{line}");
            }
        }
        Ok(())
    })?;
    debug!("list: exit");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;

    use crate::{Cli, Commands};

    fn parse(args: &[&str]) -> super::ListArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::List(a)) => a,
            _ => panic!("expected List"),
        }
    }

    #[test]
    fn defaults() {
        let args = parse(&["vc-x1", "list"]);
        assert_eq!(args.common.revision, None);
        assert_eq!(args.common.repo, None);
        assert_eq!(args.common.scope, None);
        assert!(args.common.limit.is_none());
        assert_eq!(args.width, super::DEFAULT_OCHID_WIDTH);
    }

    #[test]
    fn with_revision() {
        let args = parse(&["vc-x1", "list", "-r", "@-"]);
        assert_eq!(args.common.revision.as_deref(), Some("@-"));
    }

    #[test]
    fn with_repo() {
        let args = parse(&["vc-x1", "list", "-R", "/some/path"]);
        assert_eq!(args.common.repo, Some(PathBuf::from("/some/path")));
    }

    #[test]
    fn with_scope_bot() {
        use crate::options_flags::scope::{Scope, Side};
        let args = parse(&["vc-x1", "list", "-s", "agent"]);
        assert_eq!(args.common.scope, Some(Scope(vec![Side::Bot])));
    }

    #[test]
    fn with_limit() {
        let args = parse(&["vc-x1", "list", "-n", "5"]);
        assert_eq!(args.common.limit, Some(5));
    }

    #[test]
    fn all_opts() {
        let args = parse(&["vc-x1", "list", "-r", "all()", "-R", ".claude", "-n", "10"]);
        assert_eq!(args.common.revision.as_deref(), Some("all()"));
        assert_eq!(args.common.repo, Some(PathBuf::from(".claude")));
        assert_eq!(args.common.limit, Some(10));
    }

    /// The old positionals are clap errors.
    #[test]
    fn positionals_are_errors() {
        assert!(Cli::try_parse_from(["vc-x1", "list", "main..@", "5"]).is_err());
    }

    /// The names start where their columns do.
    #[test]
    fn the_columns_are_named_where_they_start() {
        assert_eq!(
            super::columns(14, false),
            "  CHANGEID      OCHID           TITLE"
        );
        assert_eq!(
            super::columns(14, true),
            "   CHANGEID      OCHID           TITLE  (* UNPUSHED)"
        );
    }

    #[test]
    fn custom_width() {
        let args = parse(&["vc-x1", "list", "-w", "30"]);
        assert_eq!(args.width, 30);
    }

    #[test]
    fn params_from_args_defaults() {
        // ListParams::try_from goes through the binary-edge resolution
        // and copies `width` straight over from the clap default.
        use super::{DEFAULT_OCHID_WIDTH, ListParams};
        let args = parse(&["vc-x1", "list"]);
        let params = ListParams::try_from(&args).unwrap();
        assert_eq!(params.common.repos, vec![PathBuf::from(".")]);
        assert_eq!(params.common.revset, "::@");
        assert_eq!(params.width, DEFAULT_OCHID_WIDTH);
    }

    #[test]
    fn params_from_args_with_width() {
        use super::ListParams;
        let args = parse(&["vc-x1", "list", "-w", "30"]);
        let params = ListParams::try_from(&args).unwrap();
        assert_eq!(params.width, 30);
    }
}
