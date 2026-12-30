//! The `markdown` subcommand: what is done to markdown files, a noun
//! and its verb. A bare `markdown` is refused, clap listing it.
//!
//! - [`check`] checks a file's links, citations, and code spans, the
//!   links that lead out of it by [`links`], and to other sites by
//!   [`external`].

pub mod check;
pub mod external;
pub mod links;

use std::process::ExitCode;

use clap::{Args, Subcommand};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// Act on markdown files.
#[derive(Args, Debug)]
pub struct MarkdownArgs {
    #[command(subcommand)]
    pub command: MarkdownCommand,
}

/// The `markdown` subcommands.
#[derive(Subcommand, Debug)]
pub enum MarkdownCommand {
    /// Check a markdown record's links, citations, and code spans
    #[command(
        long_about = "Check that a markdown record renders and links as written.\n\n\
        Verifies every `](#slug)` link and `[N]: #slug` definition\n\
        resolves to a heading in the same file, every `[[N]]` citation\n\
        has a definition and every definition is cited, no two headings\n\
        slug to one anchor, and no code span is cut off by a line that\n\
        starts a block. A link to another file resolves to that file,\n\
        and to a heading of it, and a URL of this repo's own files,\n\
        `blob/HEAD/`, to the file here. Read-only, it prints each issue,\n\
        then a summary opening with their count, and exits non-zero when\n\
        there is any.\n\n\
        The URLs of other sites are counted, and no network is used. With\n\
        --external each page is asked for. One that its site says is not\n\
        there, 404 or 410, is an issue, and a site that does not answer is\n\
        reported and fails nothing. A page that was there is not asked for\n\
        again for 7 days: the file `~/.cache/vc/links` keeps them, and\n\
        deleting it asks for all.\n\n\
        With no PATH, checks the work-repo's tracked `.md`, less the\n\
        paths `[check.markdown] skip` names in `.vc-config.md`. A PATH\n\
        named is checked whatever the skip says, a directory walked\n\
        for its `.md`."
    )]
    Check(check::MarkdownCheckArgs),
}

impl MarkdownArgs {
    /// Run the `markdown` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            MarkdownCommand::Check(args) => args.dispatch(ctx),
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clap::error::ErrorKind;

    use crate::Cli;

    /// `markdown check` parses, and a bare `markdown` is refused.
    #[test]
    fn markdown_is_a_noun_and_its_verbs() {
        let cli = Cli::try_parse_from(["vc", "markdown", "check"]).expect("parses");
        let parsed = format!("{:?}", cli.command);
        assert!(parsed.contains("Check("), "{parsed}");
        let bare = Cli::try_parse_from(["vc", "markdown"]).unwrap_err();
        assert_eq!(
            bare.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
    }

    /// `check markdown`, its name before 0.87.25, and the older `check
    /// anchors` are gone, clap's own error answering.
    #[test]
    fn the_older_names_are_gone() {
        for args in [&["check", "markdown"][..], &["check", "anchors"]] {
            let e = Cli::try_parse_from([&["vc"], args].concat()).unwrap_err();
            assert_eq!(e.kind(), ErrorKind::InvalidSubcommand, "{e}");
        }
    }
}
