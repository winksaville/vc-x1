//! The `check` subcommand: every check of a workspace, a plain verb.
//!
//! - It runs `todo check`, `markdown check`, `config check`, `desc
//!   check`, and `agent-repo check`, each as it runs by itself, with its
//!   own defaults. A new check is a line in [`check`].
//! - Each runs, whatever another finds, and a line for each ends the run,
//!   so one result is not lost above the next one's lines.
//! - A check that does not apply is skipped, and its line says why.
//! - An option that makes one check look further is a flag of its own,
//!   passed to that check, `--external` for one. There is no `--all`, since
//!   further is another thing for each.
//! - They are the domain's checks, apart from the work's validation, which
//!   is the project's own (`cargo xtask validate full` here).

use std::path::PathBuf;

use clap::Args;
use log::{error, info};

use crate::agent_repo::check::AgentRepoCheckArgs;
use crate::common::{configured_bot_dir, find_workspace_root};
use crate::config_cmd::ConfigScope;
use crate::config_cmd::check::CheckConfigArgs;
use crate::context::Context;
use crate::desc::check::DescCheckArgs;
use crate::desc_helpers::DEFAULT_ID_LEN;
use crate::markdown::check::MarkdownCheckArgs;
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::{Reported, SubcommandRunner};
use crate::todo::check::{TODO_FILE, TodoCheckArgs};

/// Check the workspace.
#[derive(Args, Debug)]
pub struct CheckArgs {
    /// Which side `config check` and `desc check` look at: `w|work`,
    /// `a|agent`, or `b|both` [default: each one's own, `w`]
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "agent", "both"]),
        hide_possible_values = true
    )]
    pub scope: Option<RepoScope>,

    /// Have `markdown check` ask the other sites for the pages that the
    /// links lead to [default: no network is used]
    #[arg(long)]
    pub external: bool,
}

/// Inputs to the check op, flat, owned, clap-free.
pub struct CheckParams {
    pub scope: Option<RepoScope>,
    pub external: bool,
}

impl SubcommandRunner for CheckArgs {
    type Params = CheckParams;

    /// Copy the scope over (total).
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(CheckParams {
            scope: self.scope.clone(),
            external: self.external,
        })
    }

    /// Run the `check` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        check(ctx, params)
    }
}

/// How one check came out.
#[derive(Debug, PartialEq, Eq)]
enum Outcome {
    Ok,
    /// It found something, or could not run, and has said what.
    Failed,
    /// It does not apply, and why.
    Skipped(&'static str),
}

/// Run the check that `args` are for, under a line that names it.
fn run_one<A: SubcommandRunner>(ctx: &mut Context, name: &str, args: &A) -> Outcome {
    info!("== {name}");
    let result = match args.to_params() {
        Ok(params) => A::run(ctx, &params),
        Err(e) => Err(e.into()),
    };
    let outcome = match result {
        Ok(()) => Outcome::Ok,
        Err(e) if e.is::<Reported>() => Outcome::Failed,
        Err(e) => {
            error!("{e}");
            Outcome::Failed
        }
    };
    info!("");
    outcome
}

/// The line for each check, and the summary under them.
fn summary(outcomes: &[(&str, Outcome)]) -> Vec<String> {
    let mut lines: Vec<String> = outcomes
        .iter()
        .map(|(name, outcome)| match outcome {
            Outcome::Ok => format!("  ok       {name}"),
            Outcome::Failed => format!("  failed   {name}"),
            Outcome::Skipped(why) => format!("  skipped  {name}, {why}"),
        })
        .collect();
    let count = |want: fn(&Outcome) -> bool| outcomes.iter().filter(|(_, o)| want(o)).count();
    let failed = count(|o| *o == Outcome::Failed);
    let skipped = count(|o| matches!(o, Outcome::Skipped(_)));
    lines.push(format!(
        "check: {failed} failed, {} ok, {skipped} skipped",
        outcomes.len() - failed - skipped
    ));
    lines
}

/// Run every check of the workspace that the current directory is in, and
/// fail when any failed.
pub fn check(ctx: &mut Context, params: &CheckParams) -> Result<(), Box<dyn std::error::Error>> {
    let root = find_workspace_root()
        .ok_or("not inside a workspace: `check` looks for the `.vc-config.md` of one")?;
    // A config that cannot be read is `config check`'s to report, so the
    // others run and say what they meet.
    let dual = configured_bot_dir(&root).map_or(true, |dir| dir.is_some());
    let one_repo = "a plain repo having no other";

    let todo_file: PathBuf = root.join(TODO_FILE);
    let todo = match todo_file.is_file() {
        true => {
            let paths = vec![todo_file];
            run_one(ctx, "todo check", &TodoCheckArgs { paths })
        }
        false => Outcome::Skipped("there being no TODO.md"),
    };
    let args = MarkdownCheckArgs {
        paths: Vec::new(),
        external: params.external,
    };
    let markdown = run_one(ctx, "markdown check", &args);
    let args = CheckConfigArgs {
        scope: params.scope.as_ref().and_then(|scope| match scope {
            RepoScope::Sides(repos) => Some(ConfigScope {
                repos: repos.clone(),
                user: false,
            }),
            RepoScope::Por => None,
        }),
        paths: Vec::new(),
    };
    let config = run_one(ctx, "config check", &args);
    let desc = match dual {
        true => {
            let args = DescCheckArgs {
                revision: None,
                limit: None,
                repo: None,
                scope: params.scope.clone(),
                other_repo: None,
                id_len: DEFAULT_ID_LEN,
            };
            run_one(ctx, "desc check", &args)
        }
        false => Outcome::Skipped(one_repo),
    };
    let agent_repo = match dual {
        true => run_one(ctx, "agent-repo check", &AgentRepoCheckArgs { repo: None }),
        false => Outcome::Skipped(one_repo),
    };

    let outcomes = [
        ("todo check", todo),
        ("markdown check", markdown),
        ("config check", config),
        ("desc check", desc),
        ("agent-repo check", agent_repo),
    ];
    for line in summary(&outcomes) {
        info!("{line}");
    }
    match outcomes.iter().any(|(_, o)| *o == Outcome::Failed) {
        true => Err(Reported.into()),
        false => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;
    use crate::{Cli, Commands};

    /// `-s` takes a side or both, by either name, and a plain repo, which
    /// has no side, is refused.
    #[test]
    fn scope_is_a_side_or_both() {
        let scope = |args: &[&str]| {
            let args = [&["vc", "check"], args].concat();
            match Cli::try_parse_from(args).map(|cli| cli.command) {
                Ok(Some(Commands::Check(a))) => Ok(a.scope),
                Ok(_) => panic!("expected check"),
                Err(e) => Err(e.kind()),
            }
        };
        assert_eq!(scope(&[]), Ok(None));
        assert_eq!(scope(&["-s", "b"]), scope(&["--scope", "both"]));
        assert!(matches!(scope(&["-s", "w"]), Ok(Some(RepoScope::Sides(_)))));
    }

    /// Each check has a line, a skipped one its reason, and the counts end
    /// them.
    #[test]
    fn the_summary_has_a_line_for_each() {
        let outcomes = [
            ("a check", Outcome::Ok),
            ("b check", Outcome::Failed),
            ("c check", Outcome::Skipped("having none")),
        ];
        let want = [
            "  ok       a check",
            "  failed   b check",
            "  skipped  c check, having none",
            "check: 1 failed, 1 ok, 1 skipped",
        ];
        assert_eq!(summary(&outcomes), want);
    }
}
