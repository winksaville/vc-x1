//! The `squash` subcommand: continue a rung by squashing the working
//! copies into the pair `rung commit` made, before it is pushed.
//!
//! A review's fix is edited in the work `@` and squashed into the work
//! commit, and the journal the review wrote is squashed into the agent
//! commit, so the pair stays one rung's two commits. A squash keeps
//! the destination's change id, so both trailers stay right without
//! being touched.
//!
//! - `-s b` squashes both sides, `-s w` the work side, `-s a` the agent
//!   side, and `-s p` a plain repo's `@` into its `@-`.
//! - The agent side goes by where the partner stands. Only the first of
//!   these has anything to squash:
//!   - committed, by `rung commit -s b`, so the journal squashes into it
//!   - pending, after `rung commit -s w`, so the journal already is the
//!     partner, which `rung commit -s a` or a Land commits
//!   - changed since the commit
//! - A published side is a draft or history. A draft, a commit jj
//!   counts mutable, a cycle's bookmark pushed for a backup among them,
//!   is rewritten with a warning, the next push moving its bookmark.
//!   History is jj's `immutable()`, `main@origin`, tags, and what the
//!   user's `immutable_heads()` adds, refused without
//!   `--ignore-immutable`, as jj refuses it. A published
//!   partner with only the journal to squash is left as it is, the
//!   journal riding the next agent commit, since a squash would rewrite
//!   it. An unpublished partner, a Land's included, takes the squash, the
//!   change id the work commit's `ochid:` names surviving it.
//! - `--title` with `--body` rewrites the descriptions, keeping each
//!   trailer, the one sanctioned re-describe of a trailer-carrying
//!   commit: by this command, warned or refused as a squash is.
//! - A failure after the first mutation restores both repos from
//!   `jj op` snapshots.

pub mod push;

use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info, warn};

use crate::context::Context;
use crate::desc_helpers::{Trailers, read_bodies, repo_url_for, with_trailers};
use crate::jj;
use crate::logging::VC;
use crate::options_flags::dry_run::DryRunFlag;
use crate::options_flags::scope::SCOPE_DEFAULT;
use crate::options_flags::scope::{
    ALL_REPO_SCOPES, REPO_SCOPE_FORMS, RepoScope, Scope, repo_scope_parser,
};
use crate::pair::{
    Pair, Partner, Snapshots, WorkCommit, is_published, partner, refuse_conflicts, resolve_pair,
    work_commit,
};
use crate::subcommand::SubcommandRunner;

/// Squash the working copies into the pair, or a plain repo's `@`
/// into its `@-`, optionally rewriting the description.
#[derive(Args, Debug)]
pub struct SquashArgs {
    /// Where: a path in the workspace for `-s b|w|a`, its root or
    /// either repo, or the repo itself for `-s p` [default: the
    /// current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Which sides: `b|both`, `w|work`, `a|agent` of the
    /// pair, or `p|por` a plain repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(ALL_REPO_SCOPES),
        help = format!("Which sides: {REPO_SCOPE_FORMS} {SCOPE_DEFAULT}")
    )]
    pub scope: Option<RepoScope>,

    /// Push the bookmark at the target after the squash, publishing it, in
    /// each repo of the scope
    #[arg(long, conflicts_with_all = ["title", "body", "ignore_immutable"])]
    pub push: bool,

    /// With --push, the bookmark to push, one at the target, since none
    /// is moved [default: the one there]
    #[arg(long, value_name = "NAME", requires = "push")]
    pub bookmark: Option<String>,

    /// With --push, the commit that is squashed [default: @]
    #[arg(long, value_name = "REV", requires = "push")]
    pub from: Option<String>,

    /// With --push, the commit it is squashed into, whose bookmark is
    /// pushed [default: @-]
    #[arg(long, value_name = "REV", requires = "push")]
    pub into: Option<String>,

    /// With --push, act without asking, once the precheck has found work,
    /// a forced push included
    #[arg(short = 'y', long, requires = "push", conflicts_with = "ask")]
    pub yes: bool,

    /// With --push, ask before acting, overriding a configured squash.yes
    #[arg(long, requires = "push")]
    pub ask: bool,

    /// A new title for the pair's descriptions, with --body
    #[arg(long, value_name = "STR", requires = "body")]
    pub title: Option<String>,

    /// Repeatable, each a paragraph: a new body, or @PATH to read it
    /// from a file, with --title, wrapped at 75 columns
    #[arg(long, value_name = "STR|@PATH", requires = "title")]
    pub body: Vec<String>,

    /// Rewrite a commit in jj's `immutable()`, `main@origin` among
    /// them, which is refused without it, as `jj` refuses it
    #[arg(long)]
    pub ignore_immutable: bool,

    /// Print what it would squash and re-describe, and change nothing
    #[command(flatten)]
    pub dry_run: DryRunFlag,
}

/// Inputs to the squash op, flat, owned, clap-free.
#[derive(Debug)]
pub struct SquashParams {
    pub target: Target,
    /// The new description's text, title and body joined, when one
    /// was given.
    pub text: Option<String>,
    /// Print the steps and change nothing.
    pub dry_run: bool,
    /// Rewrite a commit in jj's `immutable()`.
    pub ignore_immutable: bool,
}

/// What `-s` resolved to.
#[derive(Debug)]
pub enum Target {
    /// The pair and the sides of it to squash.
    Pair { pair: Pair, sides: Scope },
    /// A plain repo.
    Por(PathBuf),
}

impl TryFrom<&SquashArgs> for SquashParams {
    type Error = String;

    /// Resolve the scope, and read and join the description when one
    /// was given, refusing a blank one.
    fn try_from(a: &SquashArgs) -> Result<Self, String> {
        let text = match (&a.title, read_bodies(&a.body, "squash")?) {
            (Some(title), Some(body)) => {
                if title.trim().is_empty() || body.trim().is_empty() {
                    return Err("squash: --title and --body must both be non-empty".into());
                }
                Some(format!("{title}\n\n{body}"))
            }
            _ => None,
        };
        let scope = crate::common::scope_or_default(a.scope.as_ref(), a.repo.as_deref(), "squash");
        let target = match &scope {
            RepoScope::Por => {
                let repos = crate::common::resolve_scoped_repos(&scope, a.repo.as_deref())
                    .map_err(|e| e.to_string())?;
                match repos.as_slice() {
                    [repo] => Target::Por(repo.clone()),
                    other => {
                        return Err(format!(
                            "squash -s p: expected one repo, got {}",
                            other.len()
                        ));
                    }
                }
            }
            RepoScope::Sides(sides) => Target::Pair {
                pair: resolve_pair(a.repo.as_deref()).map_err(|e| e.to_string())?,
                sides: sides.clone(),
            },
        };
        Ok(SquashParams {
            target,
            text,
            dry_run: a.dry_run.value,
            ignore_immutable: a.ignore_immutable,
        })
    }
}

/// What a `squash` run does.
#[derive(Debug)]
pub enum SquashRun {
    /// Fold the working copies into the pair.
    Fold(SquashParams),
    /// `--push`: squash and push, each repo of the scope.
    Push(Vec<push::SquashPushParams>),
}

impl SubcommandRunner for SquashArgs {
    type Params = SquashRun;

    /// Delegate to [`push::params_for_args`] with `--push`, and to the
    /// `TryFrom<&SquashArgs>` impl above without it.
    fn to_params(&self) -> Result<Self::Params, String> {
        match self.push {
            true => push::params_for_args(self).map(SquashRun::Push),
            false => SquashParams::try_from(self).map(SquashRun::Fold),
        }
    }

    /// Run the `squash` op, or the `--push` one.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        match params {
            SquashRun::Fold(params) => squash(ctx, params),
            SquashRun::Push(all) => push::squash_push_all(ctx, all),
        }
    }
}

/// Entry point: the pair's sides, or the plain repo.
pub fn squash(ctx: &mut Context, params: &SquashParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("squash: enter {params:?}");
    match &params.target {
        Target::Pair { pair, sides } => squash_pair(ctx, pair, sides, params),
        Target::Por(repo) => squash_por(ctx, repo, params),
    }
}

/// A published `@-` a run rewrites: the remote bookmarks at or above
/// it, which the next push moves, and whether it is in jj's
/// `immutable()`, history others have.
#[derive(Debug, PartialEq, Eq)]
struct Published {
    refs: Vec<(String, String)>,
    immutable: bool,
}

/// Check rewriting `@-` in `repo`: one in jj's `immutable()` is
/// refused without `ignore_immutable`, as `jj` refuses it, whatever
/// else holds it, and any other goes ahead, unpublished or a draft
/// published on a mutable bookmark. What is published is returned, for
/// the warning made once the rewrite is.
fn check_rewrite(
    repo: &Path,
    label: &str,
    ignore_immutable: bool,
) -> Result<Option<Published>, Box<dyn std::error::Error>> {
    let immutable = jj::is_immutable(repo, "@-")?;
    if immutable && !ignore_immutable {
        return Err(format!(
            "squash: the {label} @- is immutable, in jj's `immutable()`, so squashing into it or \
             re-describing it rewrites history others have. Make the change the next rung, or \
             pass --ignore-immutable to rewrite it"
        )
        .into());
    }
    if !is_published(repo, "@-")? {
        return Ok(None);
    }
    Ok(Some(Published {
        refs: jj::remote_bookmarks_at(repo, "@-::")?,
        immutable,
    }))
}

/// A commit id cut to the length the ids are shown at.
fn short(id: &str) -> String {
    id.chars()
        .take(crate::desc_helpers::DEFAULT_ID_LEN)
        .collect()
}

/// Warn, once `@-` is rewritten, which remote bookmarks a push of
/// each moves, from the commit published to the rewrite's, the change
/// id kept. A dry run says what would be rewritten.
fn say_rewritten(
    repo: &Path,
    label: &str,
    published: &Published,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    for line in rewritten(repo, label, published, dry_run)? {
        warn!("{line}");
    }
    Ok(())
}

/// The lines `say_rewritten` warns, one for each remote bookmark.
fn rewritten(
    repo: &Path,
    label: &str,
    published: &Published,
    dry_run: bool,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let chid = jj::chid_of(repo, "@-")?;
    // The work repo's `@-` and a plain repo's are the run's own, so
    // only the agent's is named.
    let at = if label == "agent" {
        "the agent repo's @-"
    } else {
        "@-"
    };
    let immutable = if published.immutable {
        " immutable,"
    } else {
        ""
    };
    let mut lines = Vec::new();
    for (name, remote) in &published.refs {
        if dry_run {
            lines.push(format!(
                "squash: [dry-run] the content of {at}, {chid},{immutable} would change and not be \
                 pushed, so pushing {name} would move {name}@{remote}"
            ));
            continue;
        }
        let from = short(&jj::cid_of(
            repo,
            &format!("remote_bookmarks(exact:\"{name}\", exact:\"{remote}\")"),
        )?);
        let to = short(&jj::cid_of(repo, &format!("bookmarks(exact:\"{name}\")"))?);
        lines.push(if to.is_empty() {
            format!(
                "squash: the content of {at}, {chid},{immutable} changed, and {name}@{remote}, at \
                 {from}, has no local bookmark to push"
            )
        } else {
            format!(
                "squash: the content of {at}, {chid},{immutable} changed and is not pushed, so \
                 pushing {name} moves {name}@{remote} from {from} to {to}"
            )
        });
    }
    Ok(lines)
}

/// What the agent side of a pair squash does, decided before any
/// mutation.
#[derive(Debug, PartialEq, Eq)]
enum AgentStep {
    /// Squash the journal into the committed partner, and re-describe
    /// it when a description was given.
    Squash,
    /// Nothing: the partner is pending, the agent `@`, or changed.
    Leave,
}

/// Squash the scoped sides of the pair, refusing before any mutation
/// a work commit that is not a pair's, a conflicted side, a side on
/// jj's `immutable()` without `--ignore-immutable`, and a run with nothing to do.
fn squash_pair(
    ctx: &mut Context,
    pair: &Pair,
    sides: &Scope,
    params: &SquashParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let (text, dry_run) = (params.text.as_deref(), params.dry_run);
    let Some(work) = work_commit(pair)? else {
        return Err(format!(
            "squash: the work repo's @- carries no `ochid:` trailer, so it is not a pair's commit. \
             `{VC} rung link -r w=@- -r a=<REVSET>` makes it one"
        )
        .into());
    };
    let work_squash = sides.has_work() && !jj::is_empty(&pair.work, "@")?;
    let mut work_published = None;
    if sides.has_work() {
        refuse_conflicts(&pair.work, "squash", "work")?;
        if work_squash || text.is_some() {
            work_published = check_rewrite(&pair.work, "work", params.ignore_immutable)?;
        }
    }
    let (agent, agent_published) = if sides.has_bot() {
        agent_step(pair, &work, text, params.ignore_immutable)?
    } else {
        (AgentStep::Leave, None)
    };
    let agent_squash = agent == AgentStep::Squash && !jj::is_empty(&pair.agent, "@")?;
    let work_describe = sides.has_work() && text.is_some();
    let agent_describe = agent == AgentStep::Squash && text.is_some();
    if !(work_squash || work_describe || agent_squash || agent_describe) {
        info!("squash: nothing to squash and no description to write");
        return Ok(());
    }
    if dry_run {
        let say = |done: bool, what: &str| {
            if done {
                info!("squash: [dry-run] would {what}");
            }
        };
        say(
            work_squash,
            &format!("squash the work @ into @- {}", work.chid),
        );
        say(work_describe, "re-describe the work @-, its trailer kept");
        say(
            agent_squash,
            "squash the agent @, the journal, into the partner at @-",
        );
        say(agent_describe, "re-describe the agent @-, its trailer kept");
        say_all(pair, &work_published, &agent_published, true)?;
        return Ok(());
    }

    let folded = jj::chid_of(&pair.work, "@")?;
    let snapshots = Snapshots::take(pair)?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        if work_squash {
            info!("squash work: @ -> @- {}", work.chid);
            ctx.session(&pair.work)?.squash_into("@", "@-")?;
        }
        if let Some(text) = text
            && sides.has_work()
        {
            info!(
                "squash work: re-describe @- {}, its trailer kept",
                work.chid
            );
            ctx.session(&pair.work)?
                .describe("@-", &with_trailers(text, &work.trailers))?;
        }
        if agent_squash {
            info!("squash agent: @ -> @-, the journal into the partner");
            ctx.session(&pair.agent)?.squash_into("@", "@-")?;
        }
        if let Some(text) = text
            && agent == AgentStep::Squash
        {
            info!("squash agent: re-describe @-, its trailer kept");
            // Every trailer it carries, since it may cover several work
            // commits.
            let mut trailers = Trailers::of(&jj::desc_of(&pair.agent, "@-")?);
            if trailers.orepo.is_none() {
                trailers.orepo = repo_url_for(&pair.work)?;
            }
            ctx.session(&pair.agent)?
                .describe("@-", &with_trailers(text, &trailers))?;
        }
        if work_squash {
            crate::pair::follow_fold(ctx, pair, &folded, &work.chid, "squash")?;
        }
        Ok(())
    })();
    if let Err(e) = result {
        snapshots.restore(pair, "squash", e.as_ref());
        return Err(e);
    }
    say_all(pair, &work_published, &agent_published, false)?;
    info!(
        "squash: done, review it with `{VC} show{} -r @- -R {}`",
        if sides.has_bot() { " -s b" } else { "" },
        pair.work.display()
    );
    Ok(())
}

/// The rewrite warnings for both sides of a pair, work first.
fn say_all(
    pair: &Pair,
    work: &Option<Published>,
    agent: &Option<Published>,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(published) = work {
        say_rewritten(&pair.work, "work", published, dry_run)?;
    }
    if let Some(published) = agent {
        say_rewritten(&pair.agent, "agent", published, dry_run)?;
    }
    Ok(())
}

/// Decide the agent side from where the partner stands, refusing a
/// conflicted agent repo, and a re-describe of a partner on the
/// jj's `immutable()` without `ignore_immutable`. A published partner with only the
/// journal to squash is left as it is, the journal going into the next
/// agent commit.
fn agent_step(
    pair: &Pair,
    work: &WorkCommit,
    text: Option<&str>,
    ignore_immutable: bool,
) -> Result<(AgentStep, Option<Published>), Box<dyn std::error::Error>> {
    refuse_conflicts(&pair.agent, "squash", "agent")?;
    Ok(match partner(pair, work)? {
        Partner::Committed(_) => (AgentStep::Squash, None),
        Partner::Published(_) if text.is_some() => (
            AgentStep::Squash,
            check_rewrite(&pair.agent, "agent", ignore_immutable)?,
        ),
        Partner::Published(partner) => {
            info!(
                "squash agent: the partner at @- {partner} is published, so the journal stays in \
                 @ for the next agent commit"
            );
            (AgentStep::Leave, None)
        }
        Partner::Pending(agent_at) => {
            info!(
                "squash agent: the agent @ {agent_at} is the pending partner, \
                 which `rung commit -s a` or a Land commits"
            );
            (AgentStep::Leave, None)
        }
        Partner::Changed { stamped, agent_at } => {
            info!(
                "squash agent: the work commit names {stamped}, and the agent @ is {agent_at}: \
                 the agent repo changed since the commit, so there is no partner to squash into"
            );
            (AgentStep::Leave, None)
        }
    })
}

/// Squash a plain repo's `@` into its `@-`, re-describing it when a
/// description was given.
fn squash_por(
    ctx: &mut Context,
    repo: &Path,
    params: &SquashParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let (text, dry_run) = (params.text.as_deref(), params.dry_run);
    refuse_conflicts(repo, "squash", "plain")?;
    let squash = !jj::is_empty(repo, "@")?;
    if !squash && text.is_none() {
        info!("squash: nothing to squash and no description to write");
        return Ok(());
    }
    let published = check_rewrite(repo, "plain", params.ignore_immutable)?;
    if dry_run {
        info!(
            "squash: [dry-run] would{} {} in {}",
            if squash { " squash @ into @-" } else { "" },
            if text.is_some() {
                "and re-describe @-"
            } else {
                ""
            },
            repo.display()
        );
        if let Some(published) = &published {
            say_rewritten(repo, "plain", published, true)?;
        }
        return Ok(());
    }
    if squash {
        info!("squash: @ -> @- in {}", repo.display());
        ctx.session(repo)?.squash_into("@", "@-")?;
    }
    if let Some(text) = text {
        info!("squash: re-describe @- in {}", repo.display());
        ctx.session(repo)?.describe("@-", text)?;
    }
    if let Some(published) = &published {
        say_rewritten(repo, "plain", published, false)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::commit::{CommitParams, Target as CommitTarget, commit};
    use crate::options_flags::scope::Side;
    use crate::test_helpers::{Fixture, FixturePor, chid, description, jj_ok, test_ctx};
    use crate::{Cli, Commands};
    use clap::Parser;
    use std::fs;

    fn parse(args: &[&str]) -> Result<SquashArgs, String> {
        match Cli::try_parse_from(args) {
            Ok(Cli {
                command: Some(Commands::Squash(a)),
                ..
            }) => Ok(a),
            Ok(_) => panic!("expected Squash"),
            Err(e) => Err(e.to_string()),
        }
    }

    fn pair(fx: &Fixture) -> Pair {
        Pair {
            work: fx.work.clone(),
            agent: fx.bot.clone(),
        }
    }

    fn both() -> Scope {
        Scope(vec![Side::Work, Side::Bot])
    }

    fn is_empty(repo: &Path, rev: &str) -> bool {
        jj_ok(repo, &["log", "-r", rev, "--no-graph", "-T", "empty"]) == "true"
    }

    fn files(repo: &Path, rev: &str) -> String {
        jj_ok(repo, &["file", "list", "-r", rev])
    }

    /// Make a pair the way a rung does, `-s b` or `-s w`.
    fn make_pair(fx: &Fixture, agent_now: bool) {
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let params = CommitParams {
            target: CommitTarget::Pair {
                pair: pair(fx),
                agent_now,
            },
            title: Some("feat: a rung".to_string()),
            body: Some("The problem.".to_string()),
            advance: crate::commit::Advance::Line,
            push: false,
            dry_run: false,
            allow_empty: false,
            same_version: false,
            land_follows: false,
            forced: crate::common::ForcedPush::Refuse,
            agent_bookmark: None,
        };
        commit(&mut test_ctx(), &params).expect("the pair is made");
    }

    fn run(fx: &Fixture, sides: Scope, text: Option<&str>) -> Result<(), String> {
        run_with(fx, sides, text, false)
    }

    fn run_with(
        fx: &Fixture,
        sides: Scope,
        text: Option<&str>,
        ignore_immutable: bool,
    ) -> Result<(), String> {
        let params = SquashParams {
            target: Target::Pair {
                pair: pair(fx),
                sides,
            },
            text: text.map(str::to_string),
            dry_run: false,
            ignore_immutable,
        };
        squash(&mut test_ctx(), &params).map_err(|e| e.to_string())
    }

    /// `-s` is optional, and `--title` and `--body` come together.
    #[test]
    fn scope_is_optional_and_the_description_comes_whole() {
        parse(&["vc", "squash"]).expect("-s is optional");
        let err = parse(&["vc", "squash", "-s", "b", "--title", "t"]).unwrap_err();
        assert!(err.contains("--body"), "{err}");
        let err = parse(&["vc", "squash", "-s", "b", "--body", "b"]).unwrap_err();
        assert!(err.contains("--title"), "{err}");
    }

    /// A pair made at once: a fix and a journal tail squash into their
    /// sides, each commit keeping its change id and trailer.
    #[test]
    fn both_squashes_each_side_into_its_commit() {
        let fx = Fixture::new("squash-both");
        make_pair(&fx, true);
        let (work_id, agent_id) = (chid(&fx.work, "@-"), chid(&fx.bot, "@-"));
        let (work_desc, agent_desc) = (description(&fx.work, "@-"), description(&fx.bot, "@-"));
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");
        fs::write(fx.bot.join("tail.jsonl"), "{\"line\":2}\n").expect("write");

        run(&fx, both(), None).expect("squash");

        assert_eq!(chid(&fx.work, "@-"), work_id);
        assert_eq!(chid(&fx.bot, "@-"), agent_id);
        assert!(files(&fx.work, "@-").contains("fix.txt"));
        assert!(files(&fx.bot, "@-").contains("tail.jsonl"));
        assert_eq!(description(&fx.work, "@-"), work_desc);
        assert_eq!(description(&fx.bot, "@-"), agent_desc);
        assert!(is_empty(&fx.work, "@") && is_empty(&fx.bot, "@"));
    }

    /// A linked pair not yet published: the fix squashes into the work
    /// commit and the journal into the agent commit, its change id, the
    /// one the work commit's `ochid:` names, kept.
    #[test]
    fn a_linked_partner_takes_the_journal() {
        let fx = Fixture::new("squash-linked");
        make_pair(&fx, true);
        let agent_id = chid(&fx.bot, "@-");
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");
        fs::write(fx.bot.join("tail.jsonl"), "{\"line\":2}\n").expect("write");

        run(&fx, both(), None).expect("squash");

        assert!(files(&fx.work, "@-").contains("fix.txt"));
        assert_eq!(chid(&fx.bot, "@-"), agent_id);
        assert!(files(&fx.bot, "@-").contains("tail.jsonl"));
        assert!(is_empty(&fx.bot, "@"), "the journal squashed");
    }

    /// A published partner keeps its SHA: the journal stays in `@` for the
    /// next agent commit, since a squash would rewrite a published commit.
    #[test]
    fn a_published_partner_keeps_its_sha() {
        let fx = Fixture::new("squash-published");
        make_pair(&fx, true);
        jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
        jj_ok(&fx.bot, &["git", "push", "--bookmark", "main"]);
        let sha = jj::cid_of(&fx.bot, "@-").expect("cid");
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");
        fs::write(fx.bot.join("tail.jsonl"), "{\"line\":2}\n").expect("write");

        run(&fx, both(), None).expect("squash");

        assert!(files(&fx.work, "@-").contains("fix.txt"));
        assert_eq!(jj::cid_of(&fx.bot, "@-").expect("cid"), sha);
        assert!(!is_empty(&fx.bot, "@"), "the journal stays in @");
    }

    /// A pair made in two steps: the fix squashes into the work commit
    /// and the pending partner, the journal, stays the agent `@`.
    #[test]
    fn a_pending_partner_stays_the_agent_at() {
        let fx = Fixture::new("squash-pending");
        make_pair(&fx, false);
        let agent_at = chid(&fx.bot, "@");
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");

        run(&fx, both(), None).expect("squash");

        assert!(files(&fx.work, "@-").contains("fix.txt"));
        assert_eq!(
            chid(&fx.bot, "@"),
            agent_at,
            "the pending partner is untouched"
        );
        assert!(!is_empty(&fx.bot, "@"));
    }

    /// A description rewrite keeps both trailers, so the pair still
    /// validates in both directions.
    #[test]
    fn a_new_description_keeps_the_trailers() {
        let fx = Fixture::new("squash-describe");
        make_pair(&fx, true);
        let (work_id, agent_id) = (chid(&fx.work, "@-"), chid(&fx.bot, "@-"));

        run(
            &fx,
            both(),
            Some("feat: a better title\n\nA clearer problem."),
        )
        .expect("squash");

        let work_desc = description(&fx.work, "@-");
        let agent_desc = description(&fx.bot, "@-");
        assert!(
            work_desc.starts_with("feat: a better title\n\nA clearer problem."),
            "{work_desc}"
        );
        assert!(
            work_desc
                .trim_end()
                .ends_with(&format!("ochid: {agent_id}")),
            "{work_desc}"
        );
        assert!(
            agent_desc.starts_with("feat: a better title"),
            "{agent_desc}"
        );
        assert!(
            agent_desc
                .trim_end()
                .ends_with(&format!("ochid: {work_id}")),
            "{agent_desc}"
        );

        let check = crate::desc::check::DescCheckParams {
            revision: "@-".to_string(),
            limit: None,
            repos: vec![
                ("work".to_string(), fx.work.clone()),
                ("agent".to_string(), fx.bot.clone()),
            ],
            other_repo: None,
            id_len: crate::desc_helpers::DEFAULT_ID_LEN,
        };
        crate::desc::check::desc_check(&test_ctx(), &check).expect("both directions valid");
    }

    /// A work commit published on a topic bookmark is a draft: the fix
    /// squashes into it with a warning, its change id and trailer kept,
    /// and the bookmark's remote still at the commit before the squash.
    #[test]
    fn a_draft_is_squashed_into() {
        let fx = Fixture::new("squash-draft");
        make_pair(&fx, true);
        jj_ok(&fx.work, &["bookmark", "set", "topic", "-r", "@-"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "topic"]);
        let (id, desc) = (chid(&fx.work, "@-"), description(&fx.work, "@-"));
        fs::write(fx.work.join("fix.txt"), "after the push\n").expect("write");

        let published = check_rewrite(&fx.work, "work", false).expect("a draft goes ahead");
        let published = published.expect("published");
        assert_eq!(
            published,
            Published {
                refs: vec![("topic".to_string(), "origin".to_string())],
                immutable: false,
            }
        );
        let from = short(&jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        ));

        run(&fx, Scope(vec![Side::Work]), None).expect("squash a draft");

        let to = short(&jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        ));
        assert_ne!(from, to);
        let lines = rewritten(&fx.work, "work", &published, false).expect("lines");
        assert_eq!(
            lines,
            [format!(
                "squash: the content of @-, {id}, changed and is not pushed, so pushing topic \
                 moves topic@origin from {from} to {to}"
            )]
        );
        assert_eq!(chid(&fx.work, "@-"), id);
        assert_eq!(description(&fx.work, "@-"), desc);
        assert!(files(&fx.work, "@-").contains("fix.txt"));
        assert!(!files(&fx.work, "topic@origin").contains("fix.txt"));
        assert!(is_empty(&fx.work, "@"));
    }

    /// A work commit in jj's `immutable()`, on `main@origin`, is
    /// refused before anything moves, and squashed into with
    /// `--ignore-immutable`. A work commit with no trailer is not a
    /// pair's.
    #[test]
    fn immutable_takes_the_override_and_an_unpaired_commit_is_refused() {
        let fx = Fixture::new("squash-published");
        make_pair(&fx, true);
        jj_ok(&fx.work, &["bookmark", "set", "main", "-r", "@-"]);
        jj_ok(&fx.work, &["git", "push", "--bookmark", "main"]);
        fs::write(fx.work.join("fix.txt"), "too late\n").expect("write");
        let err = run(&fx, both(), None).unwrap_err();
        assert!(
            err.contains("is immutable") && err.contains("--ignore-immutable"),
            "{err}"
        );
        assert!(!is_empty(&fx.work, "@"), "nothing squashed");
        let published = check_rewrite(&fx.work, "work", true).expect("the override goes ahead");
        assert!(published.is_some_and(|p| p.immutable), "immutable");
        run_with(&fx, both(), None, true).expect("squash --ignore-immutable");
        assert!(files(&fx.work, "@-").contains("fix.txt"));

        let fx = Fixture::new("squash-unpaired");
        fs::write(fx.work.join("hand.txt"), "by hand\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "feat: by hand"]);
        let err = run(&fx, both(), None).unwrap_err();
        assert!(err.contains("no `ochid:` trailer"), "{err}");
    }

    /// A published partner with only the journal to squash is left as
    /// it is, the journal in the agent `@`, and the work side squashes.
    #[test]
    fn a_published_partner_is_left_as_it_is() {
        let fx = Fixture::new("squash-partner-published");
        make_pair(&fx, true);
        jj_ok(&fx.bot, &["bookmark", "set", "main", "-r", "@-"]);
        jj_ok(&fx.bot, &["git", "push", "--bookmark", "main"]);
        let partner = jj_ok(
            &fx.bot,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");
        fs::write(fx.bot.join("tail.jsonl"), "{\"line\":2}\n").expect("write");

        run(&fx, both(), None).expect("squash");

        assert!(files(&fx.work, "@-").contains("fix.txt"));
        let after = jj_ok(
            &fx.bot,
            &["log", "-r", "@-", "--no-graph", "-T", "commit_id"],
        );
        assert_eq!(after, partner, "the partner is untouched");
        assert!(!is_empty(&fx.bot, "@"), "the journal is push's");
    }

    /// A dry run decides and prints, and squashes nothing.
    #[test]
    fn a_dry_run_squashes_nothing() {
        let fx = Fixture::new("squash-dry-run");
        make_pair(&fx, true);
        fs::write(fx.work.join("fix.txt"), "a review fix\n").expect("write");
        let params = SquashParams {
            target: Target::Pair {
                pair: pair(&fx),
                sides: both(),
            },
            text: Some("feat: x\n\nY.".to_string()),
            dry_run: true,
            ignore_immutable: false,
        };
        squash(&mut test_ctx(), &params).expect("dry run");
        assert!(!is_empty(&fx.work, "@"), "the fix is still in @");
        assert!(description(&fx.work, "@-").starts_with("feat: a rung"));
    }

    /// `-s p` squashes a plain repo's `@` and re-describes its `@-`.
    #[test]
    fn por_squashes_and_re_describes() {
        let fx = FixturePor::new("squash-por");
        fs::write(fx.work.join("a.txt"), "a\n").expect("write");
        jj_ok(&fx.work, &["commit", "-m", "feat: plain"]);
        let id = chid(&fx.work, "@-");
        fs::write(fx.work.join("b.txt"), "b\n").expect("write");
        let params = SquashParams {
            target: Target::Por(fx.work.clone()),
            text: Some("feat: plainer\n\nA body.".to_string()),
            dry_run: false,
            ignore_immutable: false,
        };
        squash(&mut test_ctx(), &params).expect("squash -s p");
        assert_eq!(chid(&fx.work, "@-"), id);
        assert!(files(&fx.work, "@-").contains("b.txt"));
        assert!(description(&fx.work, "@-").starts_with("feat: plainer"));
        assert!(is_empty(&fx.work, "@"));
    }
}
