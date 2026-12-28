//! The `check agent` subcommand: read-only check that the agent
//! repo is in its expected at-rest state.
//!
//! - `main` must match `main@origin`: the bookmark only moves
//!   inside a push / squash-push run, which publishes it in the
//!   same invocation, so an at-rest mismatch means an earlier
//!   publish was lost (the 0.68.1-diagnosed silent bot-push loss went
//!   unnoticed for 8 cycles).
//! - Also verifies `main`'s remote refs are tracked.
//! - Exits non-zero on any finding and fixes nothing (decided
//!   2026-07-15: no automatic fixing), resolve with
//!   `vc-x1 squash-push -s a`.
//! - Cheap: two `jj` lookups, no cargo steps, cheap enough for
//!   routine use (reacquaint, timers, scripts).

use std::path::PathBuf;

use clap::Args;
use log::{debug, info};

use crate::context::Context;
use crate::subcommand::SubcommandRunner;

/// The bot repo's pinned bookmark: all bot-repo work publishes to
/// `main` (mirrors push's `BOT_BOOKMARK`).
const BOT_BOOKMARK: &str = "main";

/// Check the bot repo's at-rest invariant: `main` published at
/// origin (matches `main@origin`) and its remote refs tracked.
///
/// Read-only. Exits non-zero on a mismatch. Fixes nothing, resolve
/// with `vc-x1 squash-push -s a`.
#[derive(Args, Debug)]
pub struct CheckAgentArgs {
    /// Path to the agent repo [default: from repos.agent-dir, else .claude]
    #[arg(short = 'R', long)]
    pub repo: Option<PathBuf>,
}

/// Per-invocation check agent inputs: the clap-free shape the op
/// works against.
#[derive(Debug)]
pub struct CheckAgentParams {
    pub repo: PathBuf,
}

impl TryFrom<&CheckAgentArgs> for CheckAgentParams {
    type Error = String;

    /// Resolve `-R` (default: the workspace config's bot dir, else
    /// `.claude`) and canonicalize it (early, visible failure on a
    /// bad path).
    fn try_from(a: &CheckAgentArgs) -> Result<Self, String> {
        let raw = match &a.repo {
            Some(p) => p.clone(),
            None => crate::common::find_workspace_root()
                .and_then(|root| crate::common::configured_bot_dir(&root).ok().flatten())
                .unwrap_or_else(|| PathBuf::from(".claude")),
        };
        let repo = std::fs::canonicalize(&raw)
            .map_err(|e| format!("cannot resolve repo path '{}': {e}", raw.display()))?;
        Ok(CheckAgentParams { repo })
    }
}

impl SubcommandRunner for CheckAgentArgs {
    type Params = CheckAgentParams;

    /// Delegate to the `TryFrom<&CheckAgentArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        CheckAgentParams::try_from(self)
    }

    /// Run the `check agent` op (`ctx` unused: the op is fully
    /// parameterized by `Params`).
    fn run(_ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        check_agent(params)
    }
}

/// Run the `check agent` op: tracking check, then the published
/// invariant. Report the in-sync state on success.
pub fn check_agent(params: &CheckAgentParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("check agent: entry params={params:?}");
    let repo_str = params.repo.to_string_lossy();
    crate::common::verify_tracking(&params.repo, BOT_BOOKMARK)?;
    crate::common::verify_bot_published(&params.repo, BOT_BOOKMARK)?;
    info!("check agent: '{repo_str}' {BOT_BOOKMARK} is published at origin");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;
    use crate::common::{PublishState, bookmark_publish_state, verify_bot_published};
    use crate::test_helpers::{Fixture, jj_ok};
    use crate::{Cli, Commands};
    use clap::Parser;

    fn parse(args: &[&str]) -> CheckAgentArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Check(crate::check::CheckArgs {
                what: crate::check::CheckCommand::Agent(a),
            })) => a,
            _ => panic!("expected check agent"),
        }
    }

    /// Simulate a lost publish in `repo`: seal a commit and move
    /// `main` onto it without pushing.
    fn move_main_unpushed(repo: &Path) {
        std::fs::write(repo.join("lost.txt"), "lost session data\n").expect("write lost file");
        jj_ok(repo, &["commit", "-m", "lost bot commit"]);
        jj_ok(repo, &["bookmark", "set", "main", "-r", "@-"]);
    }

    #[test]
    fn no_args_defaults() {
        // `-R` absent parses to None. The default resolves at
        // params time (workspace config's bot dir, else .claude).
        let args = parse(&["vc-x1", "check", "agent"]);
        assert_eq!(args.repo, None);
    }

    #[test]
    fn long_repo_flag() {
        let args = parse(&["vc-x1", "check", "agent", "--repo", "some/dir"]);
        assert_eq!(args.repo, Some(PathBuf::from("some/dir")));
    }

    #[test]
    fn unknown_opt() {
        let err = Cli::try_parse_from(["vc-x1", "check", "agent", "--bogus"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("--bogus"));
    }

    #[test]
    fn try_from_bad_path_errors() {
        let args = CheckAgentArgs {
            repo: Some(PathBuf::from("/nonexistent/vc-x1-validate-agent")),
        };
        let err = CheckAgentParams::try_from(&args).unwrap_err();
        assert!(err.contains("cannot resolve repo path"), "got: {err}");
    }

    #[test]
    fn publish_state_in_sync_after_init() {
        let fx = Fixture::new("vb-insync");
        assert_eq!(
            bookmark_publish_state(&fx.bot, "main").unwrap(),
            PublishState::InSync
        );
    }

    #[test]
    fn publish_state_mismatch_after_unpushed_move() {
        let fx = Fixture::new("vb-mismatch");
        move_main_unpushed(&fx.bot);
        match bookmark_publish_state(&fx.bot, "main").unwrap() {
            PublishState::Mismatch { local, remote } => assert_ne!(local, remote),
            other => panic!("expected Mismatch, got {other:?}"),
        }
    }

    #[test]
    fn publish_state_never_pushed_bookmark() {
        let fx = Fixture::new("vb-never");
        jj_ok(&fx.work, &["bookmark", "create", "feature", "-r", "@-"]);
        assert_eq!(
            bookmark_publish_state(&fx.work, "feature").unwrap(),
            PublishState::NeverPushed
        );
    }

    #[test]
    fn publish_state_missing_bookmark_errors() {
        let fx = Fixture::new("vb-missing");
        let err = bookmark_publish_state(&fx.work, "no-such-bookmark")
            .unwrap_err()
            .to_string();
        assert!(err.contains("does not resolve"), "got: {err}");
    }

    #[test]
    fn check_agent_ok_on_fresh_fixture() {
        let fx = Fixture::new("vb-ok");
        let params = CheckAgentParams {
            repo: fx.bot.clone(),
        };
        check_agent(&params).expect("fresh fixture should validate");
    }

    #[test]
    fn check_agent_errors_on_unpushed_move() {
        let fx = Fixture::new("vb-err");
        move_main_unpushed(&fx.bot);
        let params = CheckAgentParams {
            repo: fx.bot.clone(),
        };
        let err = check_agent(&params).unwrap_err().to_string();
        assert!(err.contains("is not published"), "got: {err}");
        assert!(err.contains("squash-push"), "got: {err}");
    }

    #[test]
    fn verify_bot_published_never_pushed_message() {
        let fx = Fixture::new("vb-nevermsg");
        jj_ok(&fx.work, &["bookmark", "create", "feature", "-r", "@-"]);
        let err = verify_bot_published(&fx.work, "feature")
            .unwrap_err()
            .to_string();
        assert!(err.contains("never been pushed"), "got: {err}");
    }
}
