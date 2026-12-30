//! `squash --push`: squash the working copy into its
//! parent, and push the bookmark there: capture a repo's trailing
//! writes and publish them in one step.
//!
//! - Moves no bookmark. The one it pushes is at the squash target
//!   before it starts, and follows the commit the squash rewrites. With
//!   none there it is refused, so no commit is landed by accident, which
//!   is `cycle land`'s to do ([`bookmark_at`]).
//! - Built for the agent repo, whose working copy accumulates session
//!   data continuously (the session tail): after a session it folds
//!   the tail into the last agent commit and publishes it, so both
//!   repos are clean. The change id of the commit folded into is kept,
//!   so the `ochid:` naming it still resolves.
//! - Asks before a push that would be forced, its target already on
//!   the bookmark's remote or the remote not below it, before changing
//!   anything, so a published commit is rewritten only by choice. The
//!   `--yes` flag answers in advance, a configured `squash.yes`
//!   never does, and without a tty and the flag it is an error
//!   ([`ForcedPush`]).
//! - Runs synchronously: preflight validations, of every repo before
//!   any is changed, then squash + push. A failure is a visible non-zero exit
//!   (the retired 0.69.0-2 predecessor delegated to a detached
//!   child that a sandboxed run silently killed: the loss
//!   diagnosed in 0.68.1).
//! - Prechecks and after-checks with one verdict: the working copy
//!   and the bookmark's publish state from `status`. A run with nothing to do prints `<label>: clean`
//!   and stops, and every other run prints the line again after the
//!   push. The after-check reports only, since the exit code is the
//!   push's.
//! - Asks before acting, when asking is on. `squash.yes` sets
//!   the default and is true, so today's behavior is what a bare run
//!   gets, `--ask` turns the prompt on, and `--yes` turns it off,
//!   since a boolean flag cannot turn a configured true back off.
//!   With the prompt on, a non-tty stdin is an error rather than a
//!   hang, and a declined prompt is an error too.
//! - Reports where the bookmark stands against `BOOKMARK@origin`,
//!   a bookmark ahead of it being the common case, a Land made locally,
//!   and a forced push being warned of.

use std::path::{Path, PathBuf};

use log::{debug, info, warn};

use crate::common::ForcedPush;
use crate::context::Context;
use crate::desc_helpers::extract_ochids;
use crate::jj;
use crate::logging::VC;
use crate::squash::SquashArgs;
use crate::status;

/// The revisions of a squash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SquashSpec {
    pub source: String,
    pub target: String,
}

/// Per-invocation squash --push inputs: the clap-free shape the op
/// works against. Built from `SquashArgs` at the binary edge
/// via `TryFrom` (fallible only on repo-path canonicalization).
#[derive(Debug)]
pub struct SquashPushParams {
    pub repo: PathBuf,
    pub squash: SquashSpec,
    pub bookmark: String,
    /// Act without asking once the precheck has found work. True is
    /// today's behavior and the built-in default, so the prompt is
    /// opt-in. Resolved from `--yes`, then `--ask`, then the repo's
    /// `squash.yes`, then the built-in.
    pub yes: bool,
    /// Print what the precheck found and the steps it would take,
    /// and change nothing.
    pub dry_run: bool,
    /// Who answers a forced push: `Yes` from the `--yes` flag itself,
    /// never the config key, else `Ask`.
    pub forced: ForcedPush,
}

/// The `yes` choice: the flags, then the config key, then the
/// built-in default.
///
/// The same order `agent-files diff` resolves its `--custom` by. A
/// boolean flag cannot turn a configured `true` back off, which is
/// why `--ask` exists rather than a `--no-yes`.
pub fn resolve_yes(yes: bool, ask: bool, key_value: Option<bool>, default: bool) -> bool {
    if yes {
        true
    } else if ask {
        false
    } else {
        key_value.unwrap_or(default)
    }
}

/// The `squash.yes` key of the config in `repo`, if any.
///
/// Read from the repo the command is pointed at rather than from the
/// workspace, so each side may answer differently and a plain repo
/// outside a workspace simply has no answer.
fn config_yes(repo: &Path) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(repo)? else {
        return Ok(None);
    };
    match crate::toml_simple::toml_get(&cfg.map, "squash.yes").map(String::as_str) {
        None => Ok(None),
        Some("true") => Ok(Some(true)),
        Some("false") => Ok(Some(false)),
        Some(other) => Err(format!(
            "squash.yes: invalid bool {other:?}: expected true or false, unquoted"
        )
        .into()),
    }
}

/// The params for one resolved repo: `--from` and `--into` defaulted
/// and `--bookmark` mapped straight over, or read from the repo when
/// absent. `repo` is already canonical, the resolver's.
fn params_for(a: &SquashArgs, repo: PathBuf) -> Result<SquashPushParams, String> {
    {
        let yes = resolve_yes(
            a.yes,
            a.ask,
            config_yes(&repo).map_err(|e| e.to_string())?,
            crate::config_schema::SQUASH_YES_DEFAULT,
        );
        let or = |given: &Option<String>, default: &str| {
            given.clone().unwrap_or_else(|| default.to_string()) // OK: absent, so the default
        };
        let squash = SquashSpec {
            source: or(&a.from, "@"),
            target: or(&a.into, "@-"),
        };
        let bookmark = match &a.bookmark {
            Some(b) => b.clone(),
            None => bookmark_at(&repo, &squash.target).map_err(|e| e.to_string())?,
        };
        Ok(SquashPushParams {
            repo,
            squash,
            bookmark,
            yes,
            dry_run: a.dry_run.value,
            forced: if a.yes {
                ForcedPush::Yes
            } else {
                ForcedPush::Ask
            },
        })
    }
}

/// One `SquashPushParams` per repo `-s` and `-R` resolve to, in
/// scope order, work before agent.
pub fn params_for_args(a: &SquashArgs) -> Result<Vec<SquashPushParams>, String> {
    let scope =
        crate::common::scope_or_default(a.scope.as_ref(), a.repo.as_deref(), "squash --push");
    crate::common::resolve_scoped_repos(&scope, a.repo.as_deref())
        .map_err(|e| e.to_string())?
        .into_iter()
        .map(|repo| params_for(a, repo))
        .collect()
}

/// Run the op on each repo, stopping at the first failure. Every repo is
/// checked, and every question asked, before any repo is changed, so a
/// refusal or a no for one leaves the other as it was.
pub fn squash_push_all(
    ctx: &mut Context,
    all: &[SquashPushParams],
) -> Result<(), Box<dyn std::error::Error>> {
    for params in all {
        preflight(params)?;
    }
    let mut ready = Vec::new();
    for params in all {
        if let Some(forced) = check_and_ask(ctx, params)? {
            ready.push((params, forced));
        }
    }
    for (params, forced) in ready {
        act(ctx, params, forced)?;
    }
    Ok(())
}

/// Validate inputs before mutating anything.
///
/// Catches the common failure modes up front (unresolvable
/// revsets, an ochid-dropping squash, conflicts, a missing or
/// untracked bookmark or one not at the target, an undescribed push
/// target)
/// so the run fails before the squash rewrites history.
fn preflight(params: &SquashPushParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("preflight: checking params");
    let repo = &params.repo;
    let repo_str = params.repo.to_string_lossy();
    let sq = &params.squash;
    let bookmark = &params.bookmark;

    // Verify squash revsets resolve to something, and that the squash
    // won't drop source-only ochid: trailers.
    if !jj::rev_exists(repo, &sq.source)? {
        return Err(format!("squash source '{}' does not resolve", sq.source).into());
    }
    if !jj::rev_exists(repo, &sq.target)? {
        return Err(format!("squash target '{}' does not resolve", sq.target).into());
    }
    check_squash_keeps_ochids(repo, sq)?;

    // Refuse to operate on a repo with conflicts.
    if jj::matches(repo, "conflicts()")? {
        return Err(
            format!("repo '{repo_str}' has conflicts: resolve before squash --push").into(),
        );
    }

    // Bookmark: existence, place, tracking, push-target description.
    if !jj::local_bookmark_exists(repo, bookmark)? {
        return Err(format!("bookmark '{bookmark}' does not exist").into());
    }

    if jj::cid_of(repo, bookmark)? != jj::cid_of(repo, &sq.target)? {
        return Err(not_there(
            repo,
            &sq.target,
            &format!("the bookmark '{bookmark}' is not"),
        )?
        .into());
    }
    crate::common::verify_tracking(&params.repo, bookmark)?;

    if jj::desc_of(repo, &sq.target)?.is_empty() {
        return Err(format!(
            "push target '{}' has no description: push would fail \
             (run `jj describe -r {} -R {repo_str}` first)",
            sq.target, sq.target
        )
        .into());
    }

    Ok(())
}

/// Why the push would be forced, `None` when it is a fast-forward of
/// `<bookmark>@origin`, or the bookmark has no remote yet: a fold into a
/// target already published, or a target the remote is not below.
fn forced_push(
    repo: &Path,
    sq: &SquashSpec,
    bookmark: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let remote = format!("{bookmark}@origin");
    if !jj::rev_exists(repo, &remote)? {
        return Ok(None);
    }
    let target = &sq.target;
    let folds = !jj::is_empty(repo, &sq.source)?;
    if folds && jj::matches(repo, &format!("({target}) & ::{remote}"))? {
        return Ok(Some(format!(
            "the squash target '{target}' is already on {remote}"
        )));
    }
    crate::common::forced_bookmark_push(repo, bookmark, target)
}

/// Return the `ochid:` trailer values present in `source_desc` but
/// absent from `target_desc`: the trailers a squash with
/// `--use-destination-message` would silently drop (the ochid-loss incident recorded in 0.65.1).
fn ochids_at_risk(source_desc: &str, target_desc: &str) -> Vec<String> {
    let kept = extract_ochids(target_desc);
    extract_ochids(source_desc)
        .into_iter()
        .filter(|ochid| !kept.contains(ochid))
        .collect()
}

/// Refuse a squash that would drop the source message's `ochid:`
/// trailers.
///
/// - Compares the two messages' `ochid:` trailers, and errors when the
///   source carries any the destination's message lacks:
///   `--use-destination-message` would discard them, leaving the
///   counterpart repo's cross-links dangling (recorded 0.65.1, guarded since 0.65.2).
fn check_squash_keeps_ochids(
    repo: &Path,
    sq: &SquashSpec,
) -> Result<(), Box<dyn std::error::Error>> {
    let at_risk = ochids_at_risk(
        &jj::desc_of(repo, &sq.source)?,
        &jj::desc_of(repo, &sq.target)?,
    );
    if at_risk.is_empty() {
        return Ok(());
    }
    let listed = at_risk
        .iter()
        .map(|ochid| format!("  {ochid}"))
        .collect::<Vec<_>>()
        .join("\n");
    Err(format!(
        "refusing squash {} -> {}: the squash would drop ochid: trailers\n\
         the destination's message lacks:\n\
         {listed}\n\
         merge the messages by hand (`jj describe {} -R {}`) or clear\n\
         the source's description, then retry",
        sq.source,
        sq.target,
        sq.target,
        repo.display(),
    )
    .into())
}

/// The bookmark a run pushes: the one at the squash target.
///
/// None is moved there. A literal `main` was the default once, and the
/// nearest bookmark below was after it, and each moved `main` over a
/// cycle's commits and published them, Land's step done by accident: on
/// 2026-09-17, and on 2026-12-22 in a cycle whose bookmarks were deleted.
fn bookmark_at(repo: &Path, target: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut found = crate::cycle::marks::others_at(repo, target)?;
    match found.len() {
        1 => Ok(found.remove(0)), // OK: len() == 1 checked by this arm
        0 => Err(not_there(repo, target, "no bookmark is")?.into()),
        _ => Err(format!(
            "squash --push: several bookmarks are at '{target}' in '{}': {}, so --bookmark <NAME> \
             says which to push",
            repo.display(),
            found.join(", ")
        )
        .into()),
    }
}

/// Why a run is refused for want of a bookmark at `target`, `what` saying
/// which is not there, and the ways on. The agent repo's bookmark goes
/// with its commits, so it is moved. In a work repo that may be a Land, so
/// a bookmark is made instead, or the cycle is landed.
fn not_there(repo: &Path, target: &str, what: &str) -> Result<String, Box<dyn std::error::Error>> {
    let mut msg = format!(
        "squash --push: {what} at '{target}' in '{}', and it moves none, so nothing is \
         changed",
        repo.display()
    );
    let below = current_bookmark(repo, target).ok();
    if let Some(near) = &below {
        let over = jj::cids_short_of(repo, &format!("{near}..({target})"))?.len();
        let commits = if over == 1 { "commit" } else { "commits" };
        msg.push_str(&format!(
            "\n  the nearest is '{near}', {over} {commits} below"
        ));
    }
    match below {
        Some(near) if crate::common::is_bot_dir(repo) => msg.push_str(&format!(
            "\n  to move it there: `{VC} bookmark move {near} {target} -s a --force`"
        )),
        _ => msg.push_str(&format!(
            "\n  to push the work as a draft: `{VC} bookmark create <NAME> {target}`, then \
             `{VC} squash --push` again\n  \
             to land a cycle: `{VC} cycle close <TARGET>`, then `{VC} cycle land <TARGET>`"
        )),
    }
    Ok(msg)
}

/// The bookmark of the line `target` is on, its nearest bookmarked
/// ancestor, which a commit advances.
///
/// The nearest bookmarked ancestor is "the branch you are on" in the
/// only sense jj affords, and it is right on both repos: the agent
/// side's last commit carries `main`, a cycle's ladder carries the
/// topic bookmark, and a local ladder's unbookmarked commits still
/// resolve past themselves to the topic bookmark rather than to
/// `main`.
///
/// Several candidates, and none, are errors for the caller to decide.
pub(crate) fn current_bookmark(
    repo: &Path,
    target: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    let nearest = format!("heads(::({target}) & bookmarks())");
    let mut found = crate::cycle::marks::others_at(repo, &nearest)?;
    match found.len() {
        1 => Ok(found.remove(0)), // OK: len() == 1 checked by this arm
        0 => Err(format!(
            "no bookmark on this line: nothing at or above '{target}' in '{}' carries one, \
             so name the bookmark to advance",
            repo.display()
        )
        .into()),
        _ => Err(format!(
            "several bookmarks on this line at or above '{target}' in '{}': {}, \
             so name the one to advance",
            repo.display(),
            found.join(", ")
        )
        .into()),
    }
}

/// The repo's label for a verdict line: its directory name, since
/// this command takes a path rather than a scope, and the name is
/// what tells two repos of one workspace apart.
fn label(repo: &Path) -> String {
    repo.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| repo.display().to_string())
}

/// One reading of the repo: the verdict `status` shares.
#[derive(Debug)]
struct RunState {
    verdict: status::RepoVerdict,
}

impl RunState {
    /// Nothing for this run to do: at rest and published.
    fn nothing_to_do(&self) -> bool {
        self.why().is_none()
    }

    /// Why this run has work, `None` when it has none.
    fn why(&self) -> Option<String> {
        // An empty @ has nothing to squash, described or not: a cycle
        // describes the agent @ before its work is there.
        match self.verdict.st.empty {
            true => self.verdict.publish_dirt().map(String::from),
            false => self.verdict.why(),
        }
    }

    /// The verdict line, `<label>: clean` or `<label>: dirty: <why>`.
    fn line(&self, label: &str) -> String {
        match self.why() {
            None => format!("{label}: clean"),
            Some(why) => format!("{label}: dirty: {why}"),
        }
    }
}

/// Read the repo's state: the shared verdict over the bookmark.
fn read_state(params: &SquashPushParams) -> Result<RunState, Box<dyn std::error::Error>> {
    let verdict = status::repo_verdict(&params.repo, Some(&params.bookmark))?;
    Ok(RunState { verdict })
}

/// Ask whether to act, when asking is on.
///
/// `yes` skips it, which is the default. With the prompt on, a
/// non-tty stdin (`stdin_is_tty`, from the `Context`) is an error
/// rather than a hang, the rule `push`'s step gate follows, and a
/// declined prompt is an error too, so a caller that scripted the
/// run learns it did not happen.
fn confirm(
    params: &SquashPushParams,
    state: &RunState,
    label: &str,
    stdin_is_tty: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if params.yes {
        debug!("squash --push: --yes skips the prompt");
        return Ok(());
    }
    if !stdin_is_tty {
        return Err(
            "squash --push: asking requires a tty (stdin is not interactive); add --yes to act \
             without asking"
                .into(),
        );
    }
    let answer = crate::common::prompt(&format!("{}. squash and push? [y/N] ", state.line(label)))?;
    let normalized = answer.trim().to_ascii_lowercase();
    if normalized != "y" && normalized != "yes" {
        return Err(format!("squash --push: declined (got {answer:?})").into());
    }
    Ok(())
}

/// Whether the push of a repo with work to do would be forced, which is
/// answered already.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Forced(bool);

/// The half of a run that changes nothing: the precheck, then the prompt.
/// `None` when there is nothing to act on, a repo with no work or a dry
/// run, which prints its steps.
///
/// The precheck stops a run with no work: the working copy at rest and
/// the bookmark at its origin. It prints `<label>: clean`.
fn check_and_ask(
    ctx: &Context,
    params: &SquashPushParams,
) -> Result<Option<Forced>, Box<dyn std::error::Error>> {
    debug!("squash --push: check params={params:?}");
    let sq = &params.squash;
    let bookmark = &params.bookmark;

    // Report where the bookmark stands against origin before touching
    // anything. A forced push is warned of, and asked about below. A
    // bookmark ahead of origin is the common case, a Land made locally
    // and published after the session, so it is reported, not warned.
    let forced = forced_push(&params.repo, sq, bookmark)?;
    if let Some(why) = &forced {
        warn!("squash --push: the push of '{bookmark}' is forced, since {why}");
    } else {
        match crate::common::bookmark_publish_state(&params.repo, bookmark)? {
            crate::common::PublishState::InSync => {}
            crate::common::PublishState::NeverPushed => info!(
                "squash --push: '{bookmark}' has never been pushed to origin: this run will \
                 publish it"
            ),
            crate::common::PublishState::Mismatch { local, remote } => info!(
                "squash --push: '{bookmark}' is at {} here and {} on origin, below the squash \
                 target: this run will publish it",
                &local[..local.len().min(12)],
                &remote[..remote.len().min(12)]
            ),
        }
    }

    // The precheck: at rest and published is a run with no work, so it
    // says so and stops.
    let label = label(&params.repo);
    let before = read_state(params)?;
    info!("{}", before.line(&label));
    if before.nothing_to_do() {
        return Ok(None);
    }

    // A dry run stops after the precheck, which has already said what
    // it found, naming each step it would take.
    if params.dry_run {
        if jj::is_empty(&params.repo, &sq.source)? {
            info!(
                "squash --push: [dry-run] {} is empty, would skip the squash",
                sq.source
            );
        } else {
            info!(
                "squash --push: [dry-run] would squash {} -> {}",
                sq.source, sq.target
            );
        }
        if forced.is_some() {
            info!(
                "squash --push: [dry-run] would force-push '{bookmark}' to origin, asking first \
                 unless --yes"
            );
        } else {
            info!("squash --push: [dry-run] would push '{bookmark}' to origin");
        }
        return Ok(None);
    }

    // The prompt sits between the precheck and the work, so it is
    // asked only when there is something to decline, and it names
    // what the precheck found. A forced push has its own, which a
    // configured `squash.yes` does not skip.
    match &forced {
        Some(why) => crate::common::confirm_forced_push(
            "squash --push",
            bookmark,
            why,
            params.forced,
            ctx.stdin_is_tty,
        )?,
        None => confirm(params, &before, &label, ctx.stdin_is_tty)?,
    }
    Ok(Some(Forced(forced.is_some())))
}

/// The half of a run that changes the repo: squash + push, then the
/// after-check.
///
/// - With an empty source but work still to do, skips the squash
///   and still pushes.
/// - The after-check prints the state the run left and never fails,
///   so the exit code is the push's ([`RunState`]).
fn act(
    ctx: &mut Context,
    params: &SquashPushParams,
    Forced(forced): Forced,
) -> Result<(), Box<dyn std::error::Error>> {
    let sq = &params.squash;
    let bookmark = &params.bookmark;

    // Empty-source handling: nothing to squash, but the precheck
    // found work, so the push still runs.
    if jj::is_empty(&params.repo, &sq.source)? {
        info!(
            "squash --push: {} is empty, skipping squash, still pushing",
            sq.source
        );
    } else {
        info!("squash --push: squashing {} -> {}...", sq.source, sq.target);
        ctx.session(&params.repo)?
            .squash_into(&sq.source, &sq.target)?;
    }

    // The squash took the bookmark with it, jj moving one with the commit
    // it is on. The squash is this command's own work, and the sending is
    // `push_bookmarks`'s. A forced push was warned of
    // and asked about above, before the squash, so here it is answered
    // and not said again, and one that turns forced only now is
    // refused.
    crate::push::push_bookmarks(
        ctx,
        &[crate::push::Send::new(&params.repo, bookmark)],
        crate::push::PushOpts {
            cmd: "squash --push",
            forced: if forced {
                ForcedPush::Yes
            } else {
                ForcedPush::Refuse
            },
            asked: forced,
            dry_run: false,
            suggest_forced_push: None,
        },
    )?;

    info!("squash --push: done");

    // The after-check reports and never fails. The agent repo's
    // transcript grows while the push runs, so a correct push often
    // reads dirty a moment later, and the exit code says whether the
    // push completed rather than what this read found.
    info!("{}", read_state(params)?.line(&label(&params.repo)));
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;
    use crate::options_flags::scope::{RepoScope, Scope, Side};
    use crate::{Cli, Commands};
    use clap::Parser;

    /// Run the op on one repo.
    fn squash_push(
        ctx: &mut Context,
        params: &SquashPushParams,
    ) -> Result<(), Box<dyn std::error::Error>> {
        squash_push_all(ctx, std::slice::from_ref(params))
    }

    fn parse(args: &[&str]) -> SquashArgs {
        let cli = Cli::try_parse_from(args).unwrap();
        match cli.command {
            Some(Commands::Squash(a)) => a,
            _ => panic!("expected Squash"),
        }
    }

    fn parse_err(args: &[&str]) -> String {
        Cli::try_parse_from(args).unwrap_err().to_string()
    }

    fn squash_at() -> SquashSpec {
        SquashSpec {
            source: "@".to_string(),
            target: "@-".to_string(),
        }
    }

    /// No bookmark given parses as none, the resolution being the
    /// repo's own answer rather than a literal clap can supply, and
    /// no `-R` is the cwd.
    #[test]
    fn no_args_defaults() {
        let args = parse(&["vc", "squash", "--push", "-s", "a"]);
        assert_eq!(args.bookmark, None);
        assert_eq!(args.repo, None);
        assert_eq!((args.from, args.into), (None, None));
        assert_eq!(args.scope, Some(RepoScope::Sides(Scope(vec![Side::Bot]))));
    }

    /// Without `-s` the parse succeeds, the scope left to the default.
    #[test]
    fn without_scope_parses() {
        assert_eq!(parse(&["vc", "squash", "--push"]).scope, None);
        assert_eq!(
            parse(&["vc", "squash", "--push", "-R", ".claude"]).scope,
            None
        );
    }

    /// The bookmark is `--bookmark`, and a positional is an error.
    #[test]
    fn bookmark_flag_and_a_positional_is_an_error() {
        let args = parse(&[
            "vc",
            "squash",
            "--push",
            "--bookmark",
            "dev-0.14.0",
            "-s",
            "w",
        ]);
        assert_eq!(args.bookmark.as_deref(), Some("dev-0.14.0"));
        assert_eq!(args.repo, None);
        let err = parse_err(&["vc", "squash", "--push", "dev-0.14.0", "-s", "w"]);
        assert!(err.contains("unexpected argument"), "{err}");
    }

    #[test]
    fn all_opts() {
        let cli = Cli::try_parse_from([
            "vc",
            "--log",
            "/tmp/test.log",
            "squash",
            "--push",
            "--bookmark",
            "dev-0.14.0",
            "-R",
            ".claude",
            "-s",
            "p",
            "--from",
            "@",
            "--into",
            "@-",
        ])
        .unwrap();
        assert_eq!(cli.log, Some(PathBuf::from("/tmp/test.log")));
        if let Some(Commands::Squash(args)) = cli.command {
            assert_eq!(args.bookmark.as_deref(), Some("dev-0.14.0"));
            assert_eq!(args.repo, Some(PathBuf::from(".claude")));
            assert_eq!(args.scope, Some(RepoScope::Por));
            assert_eq!(args.from.as_deref(), Some("@"));
            assert_eq!(args.into.as_deref(), Some("@-"));
        } else {
            panic!("expected Squash");
        }
    }

    #[test]
    fn long_repo_flag() {
        let args = parse(&["vc", "squash", "--push", "--repo", ".claude", "-s", "a"]);
        assert_eq!(args.repo, Some(PathBuf::from(".claude")));
    }

    /// What only a push takes is refused without `--push`, and what only a
    /// fold into the pair takes is refused with it.
    #[test]
    fn push_and_the_fold_each_have_their_own_flags() {
        for args in [
            &["--bookmark", "x"][..],
            &["--from", "@"],
            &["--into", "@-"],
            &["--ask"],
            &["--yes"],
        ] {
            let args = [&["vc", "squash"], args].concat();
            assert!(parse_err(&args).contains("--push"), "{args:?}");
        }
        for args in [
            &["--title", "a", "--body", "b"][..],
            &["--ignore-immutable"],
        ] {
            let args = [&["vc", "squash", "--push"], args].concat();
            assert!(parse_err(&args).contains("cannot be used with"), "{args:?}");
        }
    }

    /// `squash-push`, its name before 0.87.25, is gone, clap's own error
    /// answering.
    #[test]
    fn the_older_name_is_gone() {
        let e = Cli::try_parse_from(["vc", "squash-push", "-s", "a"]).unwrap_err();
        assert_eq!(e.kind(), clap::error::ErrorKind::InvalidSubcommand, "{e}");
    }

    #[test]
    fn gone_flags_rejected() {
        for flag in ["--detach", "--delay", "--exec", "--squash"] {
            let err = parse_err(&["vc", "squash", "--push", flag, "-s", "a"]);
            assert!(err.contains(flag), "flag {flag}: {err}");
        }
    }

    #[test]
    fn unknown_opt() {
        let err = parse_err(&["vc", "squash", "--push", "--bogus", "-s", "a"]);
        assert!(err.contains("--bogus"));
    }

    #[test]
    fn try_from_canonicalizes_and_defaults() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-try-from");
        let mut args = parse(&["vc", "squash", "--push", "-s", "a"]);
        args.repo = Some(fx.work.clone());
        let all = params_for_args(&args).expect("params");
        let [params] = all.as_slice() else {
            panic!("-s a is one repo, got {}", all.len());
        };
        assert_eq!(
            params.repo,
            std::fs::canonicalize(&fx.bot).expect("canonical")
        );
        assert_eq!(params.squash, squash_at());
        // The agent side's last commit carries `main`, so the line's
        // bookmark is `main` and the old literal default's answer is
        // reached by reading the repo instead of assuming it.
        assert_eq!(params.bookmark, "main");
    }

    /// `-s b` from the work repo is both repos, work first, and
    /// `-s p` on either side is refused naming the side, so a
    /// squash --push never acts on half a workspace by accident.
    #[test]
    fn the_scope_resolves_the_pair_and_refuses_por_on_a_side() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-scope");
        let mut args = parse(&["vc", "squash", "--push", "-s", "b"]);
        args.repo = Some(fx.work.clone());
        let repos: Vec<PathBuf> = params_for_args(&args)
            .expect("params")
            .into_iter()
            .map(|p| p.repo)
            .collect();
        let canon = |p: &PathBuf| p.canonicalize().expect("canonical");
        assert_eq!(repos, vec![canon(&fx.work), canon(&fx.bot)]);

        args.scope = Some(RepoScope::Por);
        args.repo = Some(fx.bot.clone());
        let err = params_for_args(&args).expect_err("por on the agent side");
        assert!(
            err.contains("the agent side") && err.contains("`-s a`"),
            "{err}"
        );
    }

    /// The default bookmark is the line's, not a literal: on a work
    /// repo whose cycle runs on a topic bookmark it resolves to that
    /// bookmark and never to `main`, which is the bug that landed a
    /// cycle early on 2026-09-17.
    #[test]
    fn the_default_bookmark_is_the_line_not_main() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-line-bookmark");
        assert_eq!(current_bookmark(&fx.work, "@-").expect("on main"), "main");

        // Open a topic bookmark the way a cycle does, and commit on
        // it, leaving `main` behind.
        jj_ok(&fx.work, &["git", "push", "--named", "topic=@-"]);
        std::fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "a rung"]);
        jj_ok(&fx.work, &["bookmark", "set", "topic", "-r", "@-"]);
        assert_eq!(current_bookmark(&fx.work, "@-").expect("on topic"), "topic");

        // A local ladder's unbookmarked commits still resolve past
        // themselves to the topic bookmark rather than to `main`.
        jj_ok(&fx.work, &["new"]);
        std::fs::write(fx.work.join("ladder.txt"), "scratch\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "a local ladder commit"]);
        assert_eq!(
            current_bookmark(&fx.work, "@-").expect("on ladder"),
            "topic"
        );
    }

    /// Several candidates and none are decided by the caller, since a
    /// wrong guess publishes something.
    #[test]
    fn an_ambiguous_or_absent_line_is_refused() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-line-ambiguous");
        jj_ok(&fx.work, &["bookmark", "create", "second", "-r", "@-"]);
        let err = current_bookmark(&fx.work, "@-")
            .expect_err("two bookmarks on one commit")
            .to_string();
        assert!(err.contains("several bookmarks"), "{err}");
        assert!(err.contains("main") && err.contains("second"), "{err}");

        let err = current_bookmark(&fx.work, "root()")
            .expect_err("nothing bookmarked at or above root")
            .to_string();
        assert!(err.contains("no bookmark on this line"), "{err}");
    }

    /// A lost publish (`main` moved without a push) is healed by a
    /// bare squash --push run: it reports the mismatch and publishes,
    /// leaving `main == main@origin`.
    #[test]
    fn squash_push_publishes_unpushed_bookmark_move() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-heal");
        std::fs::write(fx.bot.join("lost.txt"), "lost session data\n").expect("write lost file");
        jj_ok(&fx.bot, &["commit", "-m", "lost bot commit"]);
        jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);

        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        squash_push(&mut crate::test_helpers::test_ctx(), &params)
            .expect("squash --push should publish the lost commit");

        let cid = |rev: &str| {
            jj_ok(
                &fx.bot,
                &["log", "-r", rev, "--no-graph", "-T", "commit_id"],
            )
        };
        assert_eq!(cid("main"), cid("main@origin"), "main should be published");
    }

    /// The precheck: a repo at rest, published, and with its
    /// bookmark already at the squash target has no work, so the
    /// run says `<label>: clean` and pushes nothing.
    #[test]
    fn precheck_stops_a_run_with_no_work() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-precheck-clean");
        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        let state = read_state(&params).expect("read state");
        assert!(state.nothing_to_do(), "{state:?}");
        assert_eq!(state.line("bot"), "bot: clean");

        let op_before = jj_ok(&fx.bot, &["op", "log", "--no-graph", "-T", "id", "-n", "1"]);
        squash_push(&mut crate::test_helpers::test_ctx(), &params).expect("clean run");
        assert_eq!(
            jj_ok(&fx.bot, &["op", "log", "--no-graph", "-T", "id", "-n", "1"]),
            op_before,
            "a clean run touches nothing"
        );
    }

    /// A cycle whose bookmarks are gone leaves `main` the nearest, and a
    /// run does not move it over the cycle's commits: it is refused, the
    /// edit still in `@`, whether `main` is named or not. A bookmark made
    /// at `@-` is pushed, and `main` stays.
    #[test]
    fn main_is_not_moved_over_commits_never_landed() {
        use crate::test_helpers::{Fixture, cid, jj_ok};

        let fx = Fixture::new("sp-never-lands");
        for n in ["one", "two"] {
            std::fs::write(fx.work.join(n), n).expect("write");
            jj_ok(&fx.work, &["commit", "-m", n]);
        }
        std::fs::write(fx.work.join("tail.txt"), "an edit\n").expect("write");
        let main_before = cid(&fx.work, "main");
        let mut args = parse(&["vc", "squash", "--push", "-s", "b"]);
        args.repo = Some(fx.work.clone());
        let err = params_for_args(&args).expect_err("no bookmark at @-");
        for part in [
            "no bookmark is at '@-'",
            "'main', 2 commits below",
            "bookmark create <NAME> @-",
            "cycle land <TARGET>",
        ] {
            assert!(err.contains(part), "{part} is not said: {err}");
        }

        args.bookmark = Some("main".to_string());
        let mut ctx = crate::test_helpers::test_ctx();
        let named = params_for_args(&args).expect("a named bookmark is checked by the run");
        let err = squash_push_all(&mut ctx, &named)
            .expect_err("main is not at @-")
            .to_string();
        assert!(err.contains("'main' is not at '@-'"), "{err}");
        assert_eq!(cid(&fx.work, "main"), main_before, "main did not move");
        assert_eq!(cid(&fx.work, "main@origin"), main_before);
        assert!(
            !jj::is_empty(&fx.work, "@").expect("read"),
            "the edit stays"
        );

        jj_ok(&fx.work, &["git", "push", "--named", "draft=@-"]);
        args.scope = Some(RepoScope::Sides(Scope(vec![Side::Work])));
        args.bookmark = None;
        args.yes = true;
        let params = params_for_args(&args).expect("draft is at @-");
        assert_eq!(params[0].bookmark, "draft");
        squash_push_all(&mut ctx, &params).expect("pushed");
        assert_eq!(cid(&fx.work, "draft"), cid(&fx.work, "@-"));
        assert_eq!(cid(&fx.work, "draft"), cid(&fx.work, "draft@origin"));
        assert_eq!(cid(&fx.work, "main"), main_before, "main did not move");
    }

    /// With `-s b` a refusal in the agent repo leaves the work repo as it
    /// was, though the work repo is first.
    #[test]
    fn both_repos_are_checked_before_either_is_changed() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-both-checked");
        std::fs::write(fx.bot.join("journal.txt"), "data\n").expect("write");
        jj_ok(&fx.bot, &["commit", "-m", "main has not reached this"]);
        std::fs::write(fx.work.join("tail.txt"), "an edit\n").expect("write");
        let mut args = parse(&["vc", "squash", "--push", "-s", "b", "--yes"]);
        args.repo = Some(fx.work.clone());
        let err = params_for_args(&args).expect_err("the agent main is behind");
        assert!(
            err.contains("bookmark move main @- -s a --force"),
            "the agent repo's way on: {err}"
        );
        args.bookmark = Some("main".to_string());
        let named = params_for_args(&args).expect("a named bookmark is checked by the run");
        squash_push_all(&mut crate::test_helpers::test_ctx(), &named).expect_err("refused");
        assert!(
            !jj::is_empty(&fx.work, "@").expect("read"),
            "the edit stays"
        );
    }

    /// With `-s b` a question about the agent repo comes before the work
    /// repo is changed, so with no terminal to ask at neither repo is.
    #[test]
    fn both_repos_are_asked_about_before_either_is_changed() {
        use crate::test_helpers::{Fixture, cid, jj_ok};

        let fx = Fixture::new("sp-both-asked");
        // The work repo has a commit to send, a push that is not forced.
        std::fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "feat: one"]);
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@-"]);
        std::fs::write(fx.work.join("tail.txt"), "an edit\n").expect("write");
        // The agent repo has a tail to fold into a published commit.
        std::fs::write(fx.bot.join("tail.txt"), "session tail\n").expect("write");
        let at =
            || [&fx.work, &fx.bot].map(|r| (cid(r, "@"), cid(r, "main"), cid(r, "main@origin")));
        let before = at();

        let mut args = parse(&["vc", "squash", "--push", "-s", "b"]);
        args.repo = Some(fx.work.clone());
        let ctx = &mut crate::test_helpers::test_ctx();
        let err = squash_push_all(ctx, &params_for_args(&args).expect("params"))
            .expect_err("asked with no terminal")
            .to_string();
        assert!(
            err.contains("would be forced") && err.contains("--yes"),
            "{err}"
        );
        assert_eq!(before, at(), "neither repo is changed or pushed");

        args.yes = true;
        squash_push_all(ctx, &params_for_args(&args).expect("params")).expect("answered");
        for repo in [&fx.work, &fx.bot] {
            assert_eq!(cid(repo, "main"), cid(repo, "main@origin"));
            assert!(jj::is_empty(repo, "@").expect("read"), "the tail is folded");
        }
    }

    /// An empty `@` that is only described, as a cycle leaves the agent
    /// `@`, is nothing to do, and its description is kept.
    #[test]
    fn an_empty_described_working_copy_is_nothing_to_do() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-described-wc");
        jj_ok(&fx.bot, &["describe", "-m", "feat: a rung"]);
        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Refuse,
        };
        assert!(read_state(&params).expect("state").nothing_to_do());
        let at = |rev| jj::cid_of(&fx.bot, rev).expect("cid");
        let before = (at("@"), at("main"), at("main@origin"));
        squash_push(&mut crate::test_helpers::test_ctx(), &params).expect("nothing to do");
        assert_eq!(before, (at("@"), at("main"), at("main@origin")));
    }

    /// A dirty working copy is named by the line the precheck and
    /// the after-check share.
    #[test]
    fn a_dirty_working_copy_is_named_then_left_clean() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-dirty-wc");
        land_locally(&fx);
        std::fs::write(fx.bot.join("tail.txt"), "session tail\n").expect("write");

        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        let before = read_state(&params).expect("read state");
        assert_eq!(
            before.line("bot"),
            "bot: dirty: @ has changes, bookmark not at origin"
        );

        squash_push(&mut crate::test_helpers::test_ctx(), &params).expect("squash and push");
        let cid = |rev: &str| {
            jj_ok(
                &fx.bot,
                &["log", "-r", rev, "--no-graph", "-T", "commit_id"],
            )
        };
        assert_eq!(cid("main"), cid("main@origin"));
        assert!(read_state(&params).expect("after").nothing_to_do());
    }

    /// An agent commit made and not yet pushed, as a local Land leaves
    /// one: the tail folds into it and the push is a fast-forward.
    fn land_locally(fx: &crate::test_helpers::Fixture) {
        std::fs::write(fx.bot.join("land.txt"), "the Land's journal\n").expect("write");
        crate::test_helpers::jj_ok(&fx.bot, &["commit", "-m", "chore: a Land's agent commit"]);
        crate::test_helpers::jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
    }

    /// A fold into a commit already on the remote would force the push,
    /// so it asks first, and with no tty to ask it is refused with
    /// nothing changed, a configured `yes` not answering. A stage told
    /// to refuse refuses, and the `--yes` flag does it.
    #[test]
    fn a_forced_push_asks_and_yes_answers() {
        use crate::test_helpers::{Fixture, cid, jj_ok};

        let fx = Fixture::new("sp-forced");
        std::fs::write(fx.bot.join("tail.txt"), "session tail\n").expect("write");
        let main_before = cid(&fx.bot, "main");
        let mut params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        let err = squash_push(&mut crate::test_helpers::test_ctx(), &params)
            .expect_err("refused")
            .to_string();
        assert!(
            err.contains("would be forced") && err.contains("--yes"),
            "{err}"
        );
        assert_eq!(cid(&fx.bot, "main"), main_before, "main did not move");
        assert_eq!(
            jj_ok(&fx.bot, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "false",
            "the tail is still in @"
        );

        params.forced = ForcedPush::Refuse;
        let err = squash_push(&mut crate::test_helpers::test_ctx(), &params)
            .expect_err("a caller told to refuse refuses")
            .to_string();
        assert!(err.contains("would be forced"), "{err}");
        assert_eq!(cid(&fx.bot, "main"), main_before, "main did not move");

        params.forced = ForcedPush::Yes;
        squash_push(&mut crate::test_helpers::test_ctx(), &params).expect("forced");
        assert_ne!(cid(&fx.bot, "main"), main_before, "main was rewritten");
        assert_eq!(cid(&fx.bot, "main"), cid(&fx.bot, "main@origin"));
    }

    /// Flag, then key, then default, in that order, and `-y` with
    /// `--ask` is refused so the two cannot disagree.
    #[test]
    fn yes_resolution_order() {
        assert!(resolve_yes(true, false, Some(false), false));
        assert!(!resolve_yes(false, true, Some(true), true));
        assert!(resolve_yes(false, false, Some(true), false));
        assert!(!resolve_yes(false, false, Some(false), true));
        assert!(resolve_yes(false, false, None, true));
        assert!(!resolve_yes(false, false, None, false));
        assert!(Cli::try_parse_from(["vc", "squash", "--push", "-y", "--ask", "-s", "a"]).is_err());
        let a = parse(&["vc", "squash", "--push", "--yes", "-s", "a"]);
        assert!(a.yes && !a.ask);
        let a = parse(&["vc", "squash", "--push", "--ask", "-s", "a"]);
        assert!(a.ask && !a.yes);
    }

    /// The built-in default is to act without asking, so today's
    /// behavior is what a bare invocation still gets.
    ///
    /// The params are built against a fixture rather than the
    /// developer's checkout. `try_from` resolves the line's bookmark
    /// now, and a checkout with a cycle in flight carries both `main`
    /// and the cycle's bookmark on one line, an ambiguity the answer
    /// this test asks for does not depend on. Its sibling
    /// `try_from_canonicalizes_and_defaults` moved onto a fixture for
    /// the same reason (0.84.10) and this one was missed.
    #[test]
    fn the_default_is_to_act_without_asking() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-default-yes");
        let args = parse(&["vc", "squash", "--push", "-s", "a"]);
        let params = params_for(&args, fx.bot.canonicalize().expect("canonical")).expect("params");
        assert!(params.yes, "a bare run does not prompt");
    }

    /// A repo's own config answers, and a malformed value is an
    /// error naming the key rather than a silent default.
    #[test]
    fn the_repo_config_answers_and_a_bad_value_errors() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-config-yes");
        let cfg = fx.bot.join(crate::config_md::VC_CONFIG_MD);
        let base = std::fs::read_to_string(&cfg).unwrap_or_default();

        let with_key = |v: &str| format!("{base}\n```toml\n[squash]\nyes = {v}\n```\n");
        std::fs::write(&cfg, with_key("false")).expect("write config");
        assert_eq!(config_yes(&fx.bot).expect("read"), Some(false));

        std::fs::write(&cfg, with_key("\"no\"")).expect("write config");
        let err = config_yes(&fx.bot).expect_err("bad bool").to_string();
        assert!(err.contains("squash.yes"), "{err}");
        assert!(err.contains("\"no\""), "{err}");

        std::fs::write(&cfg, base).expect("restore config");
        assert_eq!(config_yes(&fx.bot).expect("read"), None);
    }

    /// A dry run reads the state, says what it found and would do,
    /// and changes nothing: the tail stays in `@` and `main` stays
    /// where it was.
    #[test]
    fn a_dry_run_changes_nothing() {
        use crate::test_helpers::{Fixture, cid};

        let fx = Fixture::new("sp-dry-run");
        land_locally(&fx);
        std::fs::write(fx.bot.join("tail.txt"), "session tail\n").expect("write");
        let main_before = cid(&fx.bot, "main");
        let mut args = parse(&["vc", "squash", "--push", "-s", "a", "--dry-run"]);
        args.repo = Some(fx.work.clone());
        assert!(args.dry_run.value);
        let all = params_for_args(&args).expect("params");
        squash_push(&mut crate::test_helpers::test_ctx(), &all[0]).expect("dry run");
        assert_eq!(cid(&fx.bot, "main"), main_before, "main did not move");
        assert_eq!(
            crate::test_helpers::jj_ok(&fx.bot, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "false",
            "the tail is still in @"
        );
    }

    /// With asking on and no tty, the run errors rather than
    /// hanging on `read_line`, the rule push's step gate follows.
    #[test]
    fn asking_without_a_tty_errors_rather_than_hangs() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-ask-no-tty");
        land_locally(&fx);
        std::fs::write(fx.bot.join("tail.txt"), "session tail\n").expect("write");
        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: false,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        let state = read_state(&params).expect("read state");
        // The test states no tty rather than inheriting `cargo
        // test`'s stdin, which is a terminal when run from one.
        let err = confirm(&params, &state, "bot", false)
            .expect_err("no tty and asking")
            .to_string();
        assert!(err.contains("requires a tty"), "{err}");
        assert!(err.contains("--yes"), "{err}");

        // And the whole run refuses for the same reason, before it
        // has touched anything.
        let err = squash_push(&mut crate::test_helpers::test_ctx(), &params)
            .expect_err("run refuses")
            .to_string();
        assert!(err.contains("requires a tty"), "{err}");
    }

    /// A clean run never reaches the prompt, so asking is on and the
    /// run still succeeds without a tty.
    #[test]
    fn a_clean_run_never_asks() {
        use crate::test_helpers::Fixture;

        let fx = Fixture::new("sp-clean-no-ask");
        let params = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: false,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        squash_push(&mut crate::test_helpers::test_ctx(), &params)
            .expect("nothing to decline, so nothing is asked");
    }

    /// A run with nothing to do does nothing: no squash, no bookmark
    /// moved, nothing sent, and no operation recorded.
    #[test]
    fn a_run_with_no_work_touches_nothing() {
        use crate::test_helpers::{Fixture, jj_ok};

        let fx = Fixture::new("sp-stage-noop");
        let stage = SquashPushParams {
            repo: fx.bot.clone(),
            squash: squash_at(),
            bookmark: "main".to_string(),
            yes: true,
            dry_run: false,
            forced: ForcedPush::Ask,
        };
        assert!(read_state(&stage).expect("state").nothing_to_do());

        let op = || jj_ok(&fx.bot, &["op", "log", "--no-graph", "-T", "id", "-n", "1"]);
        let before = op();
        squash_push(&mut crate::test_helpers::test_ctx(), &stage).expect("nothing to do");
        assert_eq!(before, op(), "a run with no work touches nothing");
    }

    /// The label is the repo's directory name, since the command
    /// takes a path rather than a scope.
    #[test]
    fn label_is_the_directory_name() {
        assert_eq!(label(Path::new("/a/b/.agent-session")), ".agent-session");
        assert_eq!(label(Path::new("/a/b/work")), "work");
    }

    #[test]
    fn ochids_at_risk_detects_source_only() {
        let source = "journal\n\nochid: /aaa\nochid: /bbb\n";
        let target = "previous journal\n\nochid: /aaa\n";
        assert_eq!(ochids_at_risk(source, target), vec!["/bbb"]);
    }

    #[test]
    fn ochids_at_risk_empty_cases() {
        // Undescribed source (the normal squash --push snapshot) is safe.
        assert!(ochids_at_risk("", "prev\n\nochid: /aaa\n").is_empty());
        // Source trailers all present in the destination are safe.
        let both = "msg\n\nochid: /aaa\n";
        assert!(ochids_at_risk(both, both).is_empty());
        // Source without trailers is safe regardless of destination.
        assert!(ochids_at_risk("described, no trailers\n", "prev\n").is_empty());
    }
}
