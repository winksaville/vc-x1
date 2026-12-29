//! The `check` subcommand: vc-x1's own checks of a workspace, its
//! records, its commit descriptions, and its agent repo, each
//! read-only and exiting non-zero on a finding. The config's check is
//! `config check` ([`crate::config_cmd`]), its code here in
//! [`config`].
//!
//! - They are the domain's checks, apart from the work's validation,
//!   which is the project's own (`cargo xtask validate full` here).

pub mod agent;
pub mod config;
pub mod desc;
pub mod markdown;
pub mod todo;

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// Check the workspace.
#[derive(Args, Debug)]
pub struct CheckArgs {
    #[command(subcommand)]
    pub what: CheckCommand,
}

/// What `check` checks.
#[derive(Subcommand, Debug)]
pub enum CheckCommand {
    /// Check the agent repo is published (main matches main@origin)
    #[command(
        long_about = "Check the agent repo is published (main matches main@origin).\n\n\
        A mismatch means the agent repo's `main` is not published: a\n\
        commit or a Land was made here and not pushed, or origin moved.\n\
        Read-only and cheap (two jj lookups; no cargo\n\
        steps); also verifies main's remote refs are tracked. Exits\n\
        non-zero on any finding and fixes nothing: resolve with\n\
        `vc squash-push -s a`."
    )]
    Agent(agent::CheckAgentArgs),

    /// Check commit descriptions against the other repo
    #[command(long_about = "Check commit descriptions against the other repo.\n\n\
        Output columns: STATUS  CHID  OCHID  TITLE  [DETAILS]\n\n\
        CHID is the commit's change id, and OCHID the change id of the\n\
        commit it links to in the other repo. +1 says it links to one more,\n\
        the last being shown, as in `list`.\n\n\
        Status labels:\n  \
          ok   : every ochid trailer is valid\n  \
          err  : an ochid has issues (wrong prefix, wrong length, ID not found), or\n         \
          an orepo names the wrong repo\n  \
          miss : no ochid trailer; shows match from other repo if found\n  \
          lost : a trailer says `lost`, a partner known to be gone, and\n         \
          the others are valid\n  \
          none : every trailer says `none`, no partner by choice\n  \
          @    : the work `@`, which has no trailer until its commit is made\n\n\
        An ok line may end in [note: ...], an agent partner that is not\n\
        pushed for one.\n\n\
        With no -r the newest commit below the work `@` is checked, and\n\
        with -n 10 the newest ten. Exits non-zero on an `err`. A `miss`\n\
        is reported and fails nothing.")]
    Desc(desc::CheckDescArgs),

    /// Check a markdown record's links, citations, and code spans
    #[command(
        long_about = "Check that a markdown record renders and links as written.\n\n\
        Verifies every `](#slug)` link and `[N]: #slug` definition\n\
        resolves to a heading in the same file, every `[[N]]` citation\n\
        has a definition and every definition is cited, no two headings\n\
        slug to one anchor, and no code span is cut off by a line that\n\
        starts a block. Cross-file targets are skipped. Read-only, it\n\
        prints each issue, then a summary opening with their count, and\n\
        exits non-zero when there is any.\n\n\
        With no PATH, checks the work-repo's tracked `.md`, less the\n\
        paths `[check.markdown] skip` names in `.vc-config.md`. A PATH\n\
        named is checked whatever the skip says, a directory walked\n\
        for its `.md`."
    )]
    Markdown(markdown::CheckMarkdownArgs),

    /// Check todo-file entry numbering and indent
    #[command(
        long_about = "Check a todo file's `## Todo` and `## Bugs` entry numbering.\n\n\
        Verifies each section is numbered 1..N in document order and\n\
        that continuation-line indent matches the number-prefix width.\n\
        Read-only; exits non-zero if any entry needs fixing: use\n\
        `fix-todo` to rewrite."
    )]
    Todo(todo::CheckTodoArgs),
}

impl CheckArgs {
    /// Run the check named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.what {
            CheckCommand::Agent(args) => args.dispatch(ctx),
            CheckCommand::Desc(args) => args.dispatch(ctx),
            CheckCommand::Markdown(args) => args.dispatch(ctx),
            CheckCommand::Todo(args) => args.dispatch(ctx),
        }
    }
}

/// The arguments of a retired name, swallowed so its fix-it shows for
/// any invocation.
#[derive(Args, Debug)]
#[command(disable_help_flag = true)]
pub struct RetiredArgs {
    #[arg(trailing_var_arg = true, allow_hyphen_values = true, num_args = 0..)]
    pub rest: Vec<String>,
}

#[cfg(test)]
mod tests {

    /// Each check parses by its name.
    #[test]
    fn each_check_parses_by_its_name() {
        use crate::Cli;
        use clap::Parser;
        let parse = |args: &[&str]| Cli::try_parse_from(args).expect("parses").command;
        for (new, flags, expect) in [
            ("agent", &[][..], "Agent"),
            ("desc", &["-s", "b"][..], "Desc"),
            ("markdown", &[][..], "Markdown"),
            ("todo", &[][..], "Todo"),
        ] {
            let mut args = vec!["vc", "check", new];
            args.extend(flags);
            let parsed = format!("{:?}", parse(&args));
            assert!(parsed.contains(&format!("{expect}(")), "{new}: {parsed}");
        }
    }

    /// `check config`, `config check` since 0.87.7, is gone, clap's
    /// unrecognized subcommand answering.
    #[test]
    fn check_config_is_gone() {
        use crate::Cli;
        use clap::Parser;
        let e = Cli::try_parse_from(["vc", "check", "config"]).unwrap_err();
        assert_eq!(e.kind(), clap::error::ErrorKind::InvalidSubcommand, "{e}");
    }

    /// `check anchors`, `check markdown` since 0.87.1, is gone with no
    /// refusal of its own, clap's unrecognized subcommand answering.
    #[test]
    fn check_anchors_is_gone() {
        use crate::Cli;
        use clap::Parser;
        let e = Cli::try_parse_from(["vc", "check", "anchors"]).unwrap_err();
        assert_eq!(e.kind(), clap::error::ErrorKind::InvalidSubcommand, "{e}");
    }
}
