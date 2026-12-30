//! The `todo` subcommand: what is done to a todo file, a noun and its
//! verbs. A bare `todo` is refused, clap listing them.
//!
//! - [`check`] checks its entries' numbering and indent.
//! - [`fix`] rewrites them.
//!
//! What the two share is [`crate::todo_helpers`].

pub mod check;
pub mod fix;

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// Act on a todo file.
#[derive(Args, Debug)]
pub struct TodoArgs {
    #[command(subcommand)]
    pub command: TodoCommand,
}

/// The `todo` subcommands.
#[derive(Subcommand, Debug)]
pub enum TodoCommand {
    /// Check a todo file's entry numbering and indent
    #[command(
        long_about = "Check a todo file's `## Todo` and `## Bugs` entry numbering.\n\n\
        Verifies each section is numbered 1..N in document order and\n\
        that continuation-line indent matches the number-prefix width.\n\
        Read-only; exits non-zero if any entry needs fixing: use\n\
        `todo fix` to rewrite."
    )]
    Check(check::TodoCheckArgs),

    /// Renumber a todo file's entries (dry-run by default)
    #[command(
        long_about = "Renumber a todo file's `## Todo` and `## Bugs` sections.\n\n\
        Renumbers each section 1..N in document order and normalizes\n\
        continuation-line indent to the number-prefix width. Dry-run\n\
        by default: prints each changed entry's corrected line; pass\n\
        --no-dry-run to write the file in place."
    )]
    Fix(fix::TodoFixArgs),
}

impl TodoArgs {
    /// Run the `todo` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            TodoCommand::Check(args) => args.dispatch(ctx),
            TodoCommand::Fix(args) => args.dispatch(ctx),
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clap::error::ErrorKind;

    use crate::Cli;

    /// Each verb parses by its name, and a bare `todo` is refused.
    #[test]
    fn todo_is_a_noun_and_its_verbs() {
        for (verb, expect) in [("check", "Check("), ("fix", "Fix(")] {
            let cli = Cli::try_parse_from(["vc", "todo", verb]).expect(verb);
            let parsed = format!("{:?}", cli.command);
            assert!(parsed.contains(expect), "{verb}: {parsed}");
        }
        let bare = Cli::try_parse_from(["vc", "todo"]).unwrap_err();
        assert_eq!(
            bare.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    /// `check todo` and `fix-todo`, their names before 0.87.25, are gone,
    /// clap's own error answering.
    #[test]
    fn the_older_names_are_gone() {
        for args in [&["check", "todo"][..], &["fix-todo"]] {
            let e = Cli::try_parse_from([&["vc"], args].concat()).unwrap_err();
            assert_eq!(e.kind(), ErrorKind::InvalidSubcommand, "{e}");
        }
    }
}
