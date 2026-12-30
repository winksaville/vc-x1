//! The `desc` subcommand: what is done to commit descriptions, a noun
//! and its verbs. A bare `desc` is refused, clap listing them.
//!
//! - [`show`] prints them whole.
//! - [`check`] checks their `ochid:` trailers against the other repo.
//! - [`fix`] repairs the trailers that `check` finds wrong.

pub mod check;
pub mod fix;
pub mod show;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use log::info;

use crate::common;
use crate::context::Context;
use crate::options_flags::scope::{RepoScope, Side, side_keyword};
use crate::subcommand::SubcommandRunner;

/// Act on commit descriptions.
#[derive(Args, Debug)]
pub struct DescArgs {
    #[command(subcommand)]
    pub command: DescCommand,
}

/// The `desc` subcommands.
#[derive(Subcommand, Debug)]
pub enum DescCommand {
    /// Show full description of a commit
    Show(show::DescShowArgs),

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
        is reported and fails nothing. With more than ten\n\
        commits, those that are not ok are listed again at the end.")]
    Check(check::DescCheckArgs),

    /// Fix commit descriptions against the other repo (dry-run by default)
    #[command(long_about = "Fix commit descriptions against the other repo.\n\n\
        Default is dry-run; use --no-dry-run to write changes.\n\n\
        Output columns: STATUS  CHID  OCHID  TITLE  [DETAILS], as `desc\n\
        check` has them. OCHID is the link after the fix, once one is\n\
        written. A run with --no-dry-run prints every commit too.\n\n\
        Status labels:\n  \
          ok    : every ochid trailer is valid (no change)\n  \
          fix   : an ochid has issues, shows proposed fix (dry-run)\n  \
          fixed : each wrong ochid was rewritten (--no-dry-run)\n  \
          add   : missing ochid, match found, shows proposed addition (dry-run)\n  \
          added : missing ochid was added (--no-dry-run)\n  \
          skip  : skipped (no ochid, no match or several, or max-fixes reached)\n  \
          err   : an ID not found and no --fallback provided, or a URL that\n          \
                  names another repo. Nothing in the commit is changed\n\n\
        Exits non-zero when a commit is `err`.")]
    Fix(fix::DescFixArgs),
}

impl DescArgs {
    /// Run the `desc` verb named.
    pub fn dispatch(&self, ctx: &mut Context) -> ExitCode {
        match &self.command {
            DescCommand::Show(args) => args.dispatch(ctx),
            DescCommand::Check(args) => args.dispatch(ctx),
            DescCommand::Fix(args) => args.dispatch(ctx),
        }
    }
}

/// The sides that `cmd`, `desc check` or `desc fix`, acts on, each labeled
/// by its keyword, in scope order.
///
/// - The default is the work repo, from either side of a dual workspace.
/// - A plain repo is refused, having no other repo to link to.
/// - `--other-repo` is one side's other repo, so both sides are refused
///   when it `has_other`.
fn sides(
    scope: Option<&RepoScope>,
    repo: Option<&Path>,
    has_other: bool,
    cmd: &str,
) -> Result<Vec<(String, PathBuf)>, String> {
    let scope = common::scope_or_default_dual(scope, repo, cmd, &[Side::Work]);
    let RepoScope::Sides(sides) = &scope else {
        return Err(format!(
            "-s p: a plain repo has no other repo to check its descriptions against. {cmd} takes \
             `-s w|a|b` in a dual workspace"
        ));
    };
    if has_other && sides.0.len() > 1 {
        return Err(
            "--other-repo: it is the other repo of one side, and `-s b` is both. Give `-s w` or \
             `-s a`"
                .to_string(),
        );
    }
    let paths = common::resolve_scoped_repos(&scope, repo).map_err(|e| e.to_string())?;
    Ok(sides
        .0
        .iter()
        .zip(paths)
        .map(|(side, path)| (side_keyword(*side).to_string(), path))
        .collect())
}

/// A line of the table that `desc check` and `desc fix` print, its columns
/// padded, `end` following the title. The first column holds `fixed`.
fn line(stat: &str, chid: &str, ochid: &str, title: &str, end: &str) -> String {
    let width = common::OCHID_WIDTH;
    format!("{stat:<5} {chid:<12}  {ochid:<width$}  {title}{end}")
}

/// More commits than this, and the header and the lines that are not `ok`
/// are printed again below the table, its top being off the screen.
const LONG: usize = 10;

/// The table that `desc check` and `desc fix` print, a line at a time, and
/// what its end repeats.
struct Table {
    total: usize,
    not_ok: Vec<String>,
}

impl Table {
    /// Print the header, over no lines yet.
    fn start() -> Self {
        info!("{}", Self::header());
        Self {
            total: 0,
            not_ok: Vec::new(),
        }
    }

    /// The columns' names.
    fn header() -> String {
        line("STAT", "CHID", "OCHID", "TITLE", "")
    }

    /// Print a commit's line, made by [`line`], and any `more` lines under
    /// it. One whose status is `ok`, or the `@` of a working copy, is not
    /// repeated.
    fn row(&mut self, line: String, more: Vec<String>) {
        self.total += 1;
        let ok = line.starts_with("ok ") || line.starts_with("@ ");
        for text in std::iter::once(line).chain(more) {
            info!("{text}");
            if !ok {
                self.not_ok.push(text);
            }
        }
    }

    /// What is printed below the lines: in a long table, the header again,
    /// and then the lines that are not `ok`, when some are.
    fn end(&self) -> Vec<String> {
        let mut end = Vec::new();
        if self.total > LONG {
            end.push(Self::header());
            if !self.not_ok.is_empty() {
                end.push(String::new());
                end.push("not ok:".to_string());
                end.extend(self.not_ok.iter().cloned());
            }
        }
        end.push(String::new());
        end
    }

    /// Print the end, and `summary` as the last line.
    fn finish(&self, summary: &str) {
        for text in self.end() {
            info!("{text}");
        }
        info!("{summary} (of {} total)", self.total);
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use clap::error::ErrorKind;

    use super::{LONG, Table, line};
    use crate::Cli;

    /// Each verb parses by its name, and a bare `desc` is refused with
    /// them listed.
    #[test]
    fn desc_is_a_noun_and_its_verbs() {
        for (verb, expect) in [("show", "Show("), ("check", "Check("), ("fix", "Fix(")] {
            let cli = Cli::try_parse_from(["vc", "desc", verb]).expect(verb);
            let parsed = format!("{:?}", cli.command);
            assert!(parsed.contains(expect), "{verb}: {parsed}");
        }
        let bare = Cli::try_parse_from(["vc", "desc"]).unwrap_err();
        assert_eq!(
            bare.kind(),
            ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
        );
        let help = bare.to_string();
        for verb in ["show", "check", "fix"] {
            assert!(help.contains(verb), "{help}");
        }
    }

    /// `check desc`, `fix-desc`, and `desc` with no verb, their names
    /// before 0.87.23, are gone, clap's own error answering.
    #[test]
    fn the_older_names_are_gone() {
        for (args, kind) in [
            (&["check", "desc"][..], ErrorKind::UnknownArgument),
            (&["fix-desc"], ErrorKind::InvalidSubcommand),
        ] {
            let e = Cli::try_parse_from([&["vc"], args].concat()).unwrap_err();
            assert_eq!(e.kind(), kind, "{e}");
        }
        assert!(Cli::try_parse_from(["vc", "desc", "-r", "@-"]).is_err());
    }

    /// A long table repeats its header and each line that is not `ok`, with
    /// what is under it, and a short one repeats nothing.
    #[test]
    fn a_long_table_repeats_what_is_not_ok() {
        let mut table = Table::start();
        let of = |stat: &str| line(stat, "zzzzzzzzzzzz", "", "feat: x", "");
        table.row(of("fix"), vec!["      -> ochid: y".to_string()]);
        table.row(of("@"), Vec::new());
        while table.total < LONG {
            table.row(of("ok"), Vec::new());
        }
        assert_eq!(table.end(), [""]);
        table.row(of("none"), Vec::new());
        let want = [
            Table::header(),
            String::new(),
            "not ok:".to_string(),
            of("fix"),
            "      -> ochid: y".to_string(),
            of("none"),
            String::new(),
        ];
        assert_eq!(table.end(), want);
    }
}
