//! The `agent-repo` subcommand: what is done to the workspace's
//! agent repo, a noun and its verb. A bare `agent-repo` is refused, clap
//! listing it.
//!
//! - [`check`] checks that it is published.

pub mod check;

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// Act on the workspace's agent repo.
#[derive(Args, Debug)]
pub struct AgentRepoArgs {
    #[command(subcommand)]
    pub command: AgentRepoCommand,
}

/// The `agent-repo` subcommands.
#[derive(Subcommand, Debug)]
pub enum AgentRepoCommand {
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
    Check(check::AgentRepoCheckArgs),
}

impl AgentRepoArgs {
    /// Run the `agent-repo` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            AgentRepoCommand::Check(args) => args.dispatch(ctx),
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clap::error::ErrorKind;

    use crate::Cli;

    /// `agent-repo check` parses, and a bare `agent-repo` is refused.
    #[test]
    fn agent_repo_is_a_noun_and_its_verbs() {
        let cli = Cli::try_parse_from(["vc", "agent-repo", "check"]).expect("parses");
        let parsed = format!("{:?}", cli.command);
        assert!(parsed.contains("Check("), "{parsed}");
        let bare = Cli::try_parse_from(["vc", "agent-repo"]).unwrap_err();
        assert_eq!(
            bare.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    /// `check agent`, its name before 0.87.25, is gone, clap's own error
    /// answering.
    #[test]
    fn the_older_name_is_gone() {
        let e = Cli::try_parse_from(["vc", "check", "agent"]).unwrap_err();
        assert_eq!(e.kind(), ErrorKind::InvalidSubcommand, "{e}");
    }
}
