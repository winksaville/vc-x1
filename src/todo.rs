//! The `todo` subcommand: what is done to a todo file, a noun and its
//! verb. A bare `todo` is refused, clap listing it.
//!
//! - [`check`] checks its sections and its entries.

pub mod check;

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
    /// Check a todo file's sections and entries
    #[command(long_about = "Check a todo file's sections and entries.\n\n\
        The form it checks:\n\n  \
          - the sections are there, once each and in order: Continuation\n    \
            notes, In Progress, Waiting, Todo, Ideas, Bugs, Closed, and\n    \
            References. Bugs and References may be left out\n  \
          - an entry of Todo or Ideas is a `###` heading with text under\n    \
            it, and is not numbered\n  \
          - an entry of Waiting, a `###` heading or a bullet, says\n    \
            `Waits on`\n\n\
        Read-only. It prints each issue with its line, then a summary with\n\
        the entries it counted, and exits non-zero when there is an issue.\n\
        Two entries of one title are `markdown check`'s to find.")]
    Check(check::TodoCheckArgs),
}

impl TodoArgs {
    /// Run the `todo` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            TodoCommand::Check(args) => args.dispatch(ctx),
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clap::error::ErrorKind;

    use crate::Cli;

    /// `todo check` parses, and a bare `todo` is refused.
    #[test]
    fn todo_is_a_noun_and_its_verbs() {
        let cli = Cli::try_parse_from(["vc", "todo", "check"]).expect("parses");
        let parsed = format!("{:?}", cli.command);
        assert!(parsed.contains("Check("), "{parsed}");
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
        for (args, kind) in [
            (&["check", "todo"][..], ErrorKind::UnknownArgument),
            (&["fix-todo"], ErrorKind::InvalidSubcommand),
        ] {
            let e = Cli::try_parse_from([&["vc"], args].concat()).unwrap_err();
            assert_eq!(e.kind(), kind, "{e}");
        }
    }
}
