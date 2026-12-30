//! `desc show` subcommand: print each commit in a revision range with
//! its full description (changeID + commitID + bookmarks + title,
//! then the body), an `@` before the commit of `@`, as `show` has it.
//!
//! - `DescShowArgs`: clap surface, and flattens
//!   `options_flags::common_args::CommonArgs`.
//! - `DescShowParams`: clap-free, and embeds `common::CommonParams`. Built
//!   via `TryFrom<&DescShowArgs>` at the binary edge.
//! - `desc_show(&Context, &DescShowParams)`: the op, `for_each_repo` +
//!   `format_commit_full` + `indent_body`.

use clap::Args;
use jj_lib::repo::Repo;
use log::{debug, info};

use crate::common::{self, CommonParams};
use crate::context::Context;
use crate::options_flags::common_args::CommonArgs;
use crate::subcommand::SubcommandRunner;

/// CLI args for `desc show`: just the shared read-only commit-query args.
#[derive(Args, Debug)]
pub struct DescShowArgs {
    #[command(flatten)]
    pub common: CommonArgs,
}

/// Clap-free params for `desc show`, and embeds resolved `CommonParams`.
#[derive(Debug)]
pub struct DescShowParams {
    pub common: CommonParams,
}

impl TryFrom<&DescShowArgs> for DescShowParams {
    type Error = String;

    /// Resolve clap `DescShowArgs` into `DescShowParams` by delegating to
    /// `CommonParams::new`. `desc show` has no fields beyond
    /// `CommonArgs`.
    fn try_from(a: &DescShowArgs) -> Result<Self, String> {
        Ok(DescShowParams {
            common: CommonParams::new(&a.common, "@")?,
        })
    }
}

impl SubcommandRunner for DescShowArgs {
    type Params = DescShowParams;

    /// Delegate to the existing `TryFrom<&DescShowArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        DescShowParams::try_from(self)
    }

    /// Run the existing `desc show` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        desc_show(ctx, params)
    }
}

/// Print each commit in the resolved range with its full description.
///
/// `_ctx` is unused (desc show has no user-config or `--log` consumer).
/// It's present for the uniform subcommand-layer signature.
pub fn desc_show(
    _ctx: &Context,
    params: &DescShowParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("desc show: enter");
    let c = &params.common;
    common::for_each_repo(&c.repos, &c.header, |workspace, repo| {
        let ids = common::revset_ids(workspace, repo, &c.revset, c.limit)?;
        let at = common::working_copy_id(workspace, repo);
        for commit_id in &ids {
            let commit = repo.store().get_commit(commit_id)?;
            let bookmarks = common::format_bookmarks_at(repo, commit_id);
            let line = common::format_commit_full(&commit, &bookmarks);
            let indented = common::indent_body(&line, 4);
            let mark = if at.as_ref() == Some(commit_id) {
                "@ "
            } else {
                ""
            };
            info!("{mark}{indented}");
        }
        Ok(())
    })?;
    debug!("desc show: exit");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use clap::Parser;

    use crate::desc::{DescArgs, DescCommand};
    use crate::options_flags::common_args::CommonArgs;
    use crate::{Cli, Commands};

    fn parse(args: &[&str]) -> CommonArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Desc(DescArgs {
                command: DescCommand::Show(a),
            })) => a.common,
            _ => panic!("expected Desc"),
        }
    }

    #[test]
    fn defaults() {
        let c = parse(&["vc", "desc", "show"]);
        assert_eq!(c.revision, None);
        assert_eq!(c.repo, None);
        assert_eq!(c.scope, None);
    }

    #[test]
    fn with_revision() {
        let c = parse(&["vc", "desc", "show", "-r", "wmuxkqwu"]);
        assert_eq!(c.revision.as_deref(), Some("wmuxkqwu"));
    }

    #[test]
    fn with_repo() {
        let c = parse(&["vc", "desc", "show", "-R", "/tmp"]);
        assert_eq!(c.repo, Some(PathBuf::from("/tmp")));
    }

    #[test]
    fn with_scope_work_bot() {
        use crate::options_flags::scope::{Scope, Side};
        let c = parse(&["vc", "desc", "show", "-s", "work,agent"]);
        assert_eq!(c.scope, Some(Scope(vec![Side::Work, Side::Bot])));
    }

    #[test]
    fn with_limit() {
        let c = parse(&["vc", "desc", "show", "-n", "3"]);
        assert_eq!(c.limit, Some(3));
    }

    /// The old positionals are clap errors.
    #[test]
    fn positionals_are_errors() {
        assert!(Cli::try_parse_from(["vc", "desc", "show", "@..", "5"]).is_err());
    }

    #[test]
    fn all_opts() {
        let c = parse(&["vc", "desc", "show", "-r", "@-", "-R", ".claude", "-n", "5"]);
        assert_eq!(c.revision.as_deref(), Some("@-"));
        assert_eq!(c.repo, Some(PathBuf::from(".claude")));
        assert_eq!(c.limit, Some(5));
    }

    #[test]
    fn params_from_args_defaults() {
        // DescShowParams::try_from goes through the binary-edge resolution:
        // resolve_header + resolve_repos, and the command's default revset.
        use super::DescShowParams;
        let cli = Cli::try_parse_from(["vc", "desc", "show"]).unwrap();
        let args = match cli.command {
            Some(Commands::Desc(DescArgs {
                command: DescCommand::Show(a),
            })) => a,
            _ => panic!("expected Desc"),
        };
        let params = DescShowParams::try_from(&args).unwrap();
        // default: no flags -> repos resolves to [.]
        assert_eq!(params.common.repos, vec![PathBuf::from(".")]);
        // default revision @
        assert_eq!(params.common.revset, "@");
    }
}
