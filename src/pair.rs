//! The pair: a dual workspace's two repos as the commands that act
//! on both see them, and the two-repo moves those commands share.
//!
//! `rung commit`, `push`, and `squash` resolve the same two paths from
//! `-s` and `-R`, whatever side the scope names, since a half still
//! needs the other repo to find or name its partner, take the same
//! `jj op` snapshots before their mutation window and restore both
//! repos from them on a failure inside it, and read the pair's
//! state the same way: the work commit's trailer, and where its
//! partner stands. The description helpers they share are in
//! `desc_helpers`.

use std::path::{Path, PathBuf};

use log::{info, warn};

use crate::desc_helpers::{Trailers, extract_bare_id, extract_ochid_from_desc, extract_ochids};
use crate::jj;
use crate::jj::{current_op_id, op_restore};
use crate::options_flags::scope::{RepoScope, Scope, Side};

/// A dual workspace's two repos, by absolute path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub work: PathBuf,
    pub agent: PathBuf,
}

/// The pair `-R`, or the cwd, is in, by its root or either repo,
/// resolved as `-s b` whatever side the caller's scope names.
pub fn resolve_pair(repo: Option<&Path>) -> Result<Pair, Box<dyn std::error::Error>> {
    let both = RepoScope::Sides(Scope(vec![Side::Work, Side::Bot]));
    let repos = crate::common::resolve_scoped_repos(&both, repo)?;
    match repos.as_slice() {
        [work, agent] => Ok(Pair {
            work: work.clone(),
            agent: agent.clone(),
        }),
        other => Err(format!("expected the pair's two repos, got {}", other.len()).into()),
    }
}

/// Refuse a conflicted repo, naming it by `label` under `who`. A commit of
/// edits set aside does not count: it may conflict once the commit under it
/// changes, and `rung next` says so when it brings them back.
pub fn refuse_conflicts(
    repo: &Path,
    who: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let set_aside = crate::cycle::aside::REVSET;
    if jj::matches(repo, &format!("conflicts() ~ {set_aside}"))? {
        return Err(format!(
            "{who}: the {label} repo '{}' has conflicts: resolve them first",
            repo.display()
        )
        .into());
    }
    Ok(())
}

/// Whether `rev` is published: an ancestor of some remote bookmark,
/// so rewriting it is a remote rewrite.
pub fn is_published(repo: &Path, rev: &str) -> Result<bool, Box<dyn std::error::Error>> {
    jj::matches(repo, &format!("({rev}) & ::remote_bookmarks()"))
}

/// The work commit of a pair: the work `@-`, its change id, the bare
/// change id its trailer names, and all its trailers. `None` when
/// `@-` carries no trailer, so is not a pair's.
#[derive(Debug, Clone)]
pub struct WorkCommit {
    pub chid: String,
    pub stamped: String,
    /// All it carries, which a rewrite keeps.
    pub trailers: Trailers,
}

/// Read the work commit of the pair, `None` when it has no trailer.
pub fn work_commit(pair: &Pair) -> Result<Option<WorkCommit>, Box<dyn std::error::Error>> {
    let desc = jj::desc_of(&pair.work, "@-")?;
    let Some(trailer) = extract_ochid_from_desc(&desc) else {
        return Ok(None);
    };
    Ok(Some(WorkCommit {
        chid: jj::chid_of(&pair.work, "@-")?,
        stamped: extract_bare_id(&trailer).to_string(),
        trailers: Trailers::of(&desc),
    }))
}

/// Where the agent half of a pair stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Partner {
    /// The agent `@-` names the work commit, the pair made at once
    /// (`rung commit -s b`): the journal in `@` folds into it. Its id.
    Committed(String),
    /// The agent `@-` names the work commit and is already published,
    /// so the journal in `@` stays out, since a fold would rewrite a
    /// published commit, and rides the next agent commit. Its id.
    Published(String),
    /// The agent `@` is the change the work commit names (`rung
    /// commit -s w`): the journal is the partner, still `@`, which
    /// `rung commit -s a` or a Land commits. Its id.
    Pending(String),
    /// Neither: the agent repo changed since the commit, so the work
    /// commit names a change that is no longer the partner.
    Changed { stamped: String, agent_at: String },
}

/// Read where the agent half stands for `work`. Reading the agent
/// `@` snapshots it, so a file the size limit refuses stops the
/// caller here, before any mutation.
pub fn partner(pair: &Pair, work: &WorkCommit) -> Result<Partner, Box<dyn std::error::Error>> {
    let agent_at = jj::chid_of(&pair.agent, "@")?;
    let names_work = names(&jj::desc_of(&pair.agent, "@-")?, &work.chid);
    // The agent `@` first: an agent commit made alone may name the work
    // commit too, and a fold into it would lose the change that the work
    // commit names.
    Ok(if agent_at == work.stamped {
        Partner::Pending(agent_at)
    } else if names_work && is_published(&pair.agent, "@-")? {
        Partner::Published(jj::chid_of(&pair.agent, "@-")?)
    } else if names_work {
        Partner::Committed(jj::chid_of(&pair.agent, "@-")?)
    } else {
        Partner::Changed {
            stamped: work.stamped.clone(),
            agent_at,
        }
    })
}

/// The change ids of the commits below the agent `@` whose `ochid:` names
/// the work change `work_at`, oldest first. They are the commits that
/// `-s a` made ahead of the work commit they are for.
pub fn agents_naming(
    agent: &Path,
    work_at: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let revset = format!("::@- & description(substring:\"{work_at}\")");
    let mut chids = Vec::new();
    for cid in jj::cids_of(agent, &revset)? {
        if names(&jj::desc_of(agent, &cid)?, work_at) {
            chids.push(jj::chid_of(agent, &cid)?);
        }
    }
    Ok(chids)
}

/// Whether an `ochid:` of the description `desc` names the change `id`.
pub fn names(desc: &str, id: &str) -> bool {
    extract_ochids(desc)
        .iter()
        .any(|o| extract_bare_id(o) == id)
}

/// `ochids` with `more` added, none twice, the agent `@`, `agent_at`, kept
/// last. The last one is where a work commit's pending partner is read.
pub fn with_more(ochids: &[String], more: &[String], agent_at: &str) -> Vec<String> {
    let mut all: Vec<String> = Vec::new();
    for id in ochids.iter().chain(more) {
        if !all
            .iter()
            .any(|a| extract_bare_id(a) == extract_bare_id(id))
        {
            all.push(id.clone());
        }
    }
    let (last, mut rest): (Vec<_>, Vec<_>) = all
        .into_iter()
        .partition(|o| extract_bare_id(o) == agent_at);
    rest.extend(last);
    rest
}

/// Keep the links of the agent commits that name the work change `from`,
/// which a squash has folded into the work commit `to`: each names `to`
/// in its place, and `to` names each. One in jj's `immutable()` is left as
/// it is, with a warning, since its rewrite would force a push.
pub fn follow_fold(
    ctx: &mut crate::context::Context,
    pair: &Pair,
    from: &str,
    to: &str,
    who: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let agent = pair.agent.as_path();
    let mut moved = Vec::new();
    for at in agents_naming(agent, from)? {
        if jj::mutable_cids_of(agent, &at)?.is_empty() {
            warn!(
                "{who}: the agent commit {at} is pushed and names the work change {from}, which \
                 is folded into {to} and gone, so that link names nothing"
            );
            continue;
        }
        let desc = jj::desc_of(agent, &at)?;
        let mut trailers = Trailers::of(&desc);
        trailers.ochids.retain(|o| extract_bare_id(o) != from);
        trailers.ochids = with_more(&trailers.ochids, &[to.to_string()], "");
        info!("{who}: the agent commit {at} names {to}, which {from} is folded into");
        ctx.session(agent)?
            .describe(&at, &crate::desc_helpers::with_trailers(&desc, &trailers))?;
        moved.push(at);
    }
    if moved.is_empty() {
        return Ok(());
    }
    let desc = jj::desc_of(&pair.work, to)?;
    let mut trailers = Trailers::of(&desc);
    trailers.ochids = with_more(&trailers.ochids, &moved, &jj::chid_of(agent, "@")?);
    ctx.session(&pair.work)?
        .describe(to, &crate::desc_helpers::with_trailers(&desc, &trailers))
}

/// The bookmark the cycle protocol keeps the agent-repo's history on.
/// A cycle's commands name it, as they name the cycle's bookmark in the
/// work-repo, and a commit outside a cycle takes the nearest in either repo.
pub const AGENT_BOOKMARK: &str = "main";

/// Where a cycle's push puts the agent `main` before it is sent, so
/// a command that pushes the pair has its own bookmark where the push
/// finds it, moving nothing here: the partner of the work `@-`, the
/// agent `@-`, a change id, when that commit is made, and none for a
/// work `@-` that is no pair's commit or whose partner is still the
/// agent `@`.
pub fn agent_main_partner(pair: &Pair) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let Some(work) = work_commit(pair)? else {
        return Ok(None);
    };
    Ok(match partner(pair, &work)? {
        Partner::Committed(at) | Partner::Published(at) => Some(at),
        _ => None,
    })
}

/// Set the agent-repo's bookmark `name` at the agent commit `at`, a
/// change id, as the commit that makes an agent commit does, pushed or
/// not, so a push made later finds the pair's links reachable. True
/// when it moved.
pub fn set_agent_bookmark(
    ctx: &mut crate::context::Context,
    agent: &Path,
    name: &str,
    at: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    if jj::local_bookmark_exists(agent, name)? && jj::chid_of(agent, name)? == at {
        return Ok(false);
    }
    info!("commit: advance the agent '{name}' to the agent commit {at}, locally");
    ctx.session(agent)?.bookmark_set(name, at)?;
    Ok(true)
}

/// Restore `repo` to the operation `op`. In the agent repo the files on
/// disk are left as they are, since a session is writing its transcript
/// there, and a restore of the files would take back its last lines.
fn restore_repo(repo: &Path, op: &str) -> Result<(), Box<dyn std::error::Error>> {
    match crate::common::is_bot_dir(repo) {
        true => jj::op_restore_keeping_files(repo, op),
        false => op_restore(repo, op),
    }
}

/// One repo's `jj op` id, captured before a half's first mutation,
/// to restore that repo alone if a stage fails before its remote
/// leg. A half restores only the repo it touched, since the other
/// may have moved on, a session journal writing to it.
#[derive(Debug)]
pub struct Snapshot {
    repo: PathBuf,
    op: String,
}

impl Snapshot {
    /// Capture the repo's current op id.
    pub fn take(repo: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            repo: repo.to_path_buf(),
            op: current_op_id(repo)?,
        })
    }

    /// Restore the repo to the snapshot, best-effort, as
    /// [`Snapshots::restore`] does for both.
    pub fn restore(&self, who: &str, original: &dyn std::error::Error) {
        warn!(
            "{who}: rolling back '{}' after: {original}",
            self.repo.display()
        );
        match restore_repo(&self.repo, &self.op) {
            Ok(()) => info!(
                "{who}: restored '{}' to op {}",
                self.repo.display(),
                self.op
            ),
            Err(e) => warn!("{who}: restore of '{}' failed: {e}", self.repo.display()),
        }
    }
}

/// `jj op` ids of both repos, captured immediately before a
/// command's first mutation, to restore both from if a stage fails
/// before anything reaches a remote.
#[derive(Debug)]
pub struct Snapshots {
    pub work: String,
    pub agent: String,
}

impl Snapshots {
    /// Capture both repos' current op ids.
    pub fn take(pair: &Pair) -> Result<Self, Box<dyn std::error::Error>> {
        Ok(Self {
            work: current_op_id(&pair.work)?,
            agent: current_op_id(&pair.agent)?,
        })
    }

    /// Restore both repos to the snapshots, agent first since it is
    /// the side mutated last. Best-effort: a failed restore is
    /// warned about and never shadows the original error the caller
    /// propagates, which `original` names in the first line.
    pub fn restore(&self, pair: &Pair, who: &str, original: &dyn std::error::Error) {
        warn!("{who}: rolling back both repos after: {original}");
        match restore_repo(&pair.agent, &self.agent) {
            Ok(()) => info!("{who}: restored agent repo to op {}", self.agent),
            Err(e) => warn!("{who}: agent repo restore failed: {e}"),
        }
        match restore_repo(&pair.work, &self.work) {
            Ok(()) => info!("{who}: restored work repo to op {}", self.work),
            Err(e) => warn!("{who}: work repo restore failed: {e}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, chid, cid, jj_ok};
    use std::fs;

    /// The pair resolves from either repo, and `restore` rewinds
    /// both repos' bookmarks to where the snapshots were taken.
    #[test]
    fn resolve_from_either_repo_and_restore_both() {
        let fx = Fixture::new("pair");
        let canon = |p: &PathBuf| p.canonicalize().expect("canonical");
        for start in [&fx.work, &fx.bot] {
            let pair = resolve_pair(Some(start)).expect("pair");
            assert_eq!(pair.work, canon(&fx.work), "from {start:?}");
            assert_eq!(pair.agent, canon(&fx.bot), "from {start:?}");
        }
        let pair = resolve_pair(Some(&fx.work)).expect("pair");

        let snapshots = Snapshots::take(&pair).expect("snapshots");
        let main_work_start = cid(&fx.work, "main");
        let main_bot_start = cid(&fx.bot, "main");
        for (repo, file) in [(&fx.work, "work.txt"), (&fx.bot, "session.jsonl")] {
            fs::write(repo.join(file), "x\n").expect("write");
            jj_ok(repo, &["describe", "-m", "moved"]);
            jj_ok(repo, &["bookmark", "set", "main", "-r", "@"]);
            jj_ok(repo, &["new"]);
        }
        assert_ne!(cid(&fx.work, "main"), main_work_start);
        assert_ne!(cid(&fx.bot, "main"), main_bot_start);

        let err: Box<dyn std::error::Error> = "forced for test".into();
        snapshots.restore(&pair, "test", err.as_ref());
        assert_eq!(cid(&fx.work, "main"), main_work_start);
        assert_eq!(cid(&fx.bot, "main"), main_bot_start);
    }

    /// A restore takes back no line of the agent repo's files, and does take
    /// back the work repo's, by either snapshot.
    #[test]
    fn a_restore_keeps_the_session_file() {
        let err: Box<dyn std::error::Error> = "forced for test".into();
        for both in [true, false] {
            let fx = Fixture::new("pair-keeps");
            let pair = resolve_pair(Some(&fx.work)).expect("pair");
            let (session, work) = (fx.bot.join("s.jsonl"), fx.work.join("work.txt"));
            fs::write(&session, "one\n").expect("write");
            let snapshots = Snapshots::take(&pair).expect("both");
            let one = Snapshot::take(&pair.agent).expect("one");
            fs::write(&work, "x\n").expect("write");
            fs::write(&session, "one\ntwo\n").expect("write");
            for repo in [&fx.work, &fx.bot] {
                jj_ok(repo, &["commit", "-m", "made, then undone"]);
            }
            fs::write(&session, "one\ntwo\nthree\n").expect("write");
            let made = cid(&fx.bot, "@-");
            match both {
                true => {
                    snapshots.restore(&pair, "test", err.as_ref());
                    assert!(!work.exists(), "the work repo's file is taken back");
                }
                false => one.restore("test", err.as_ref()),
            }
            assert_eq!(
                fs::read_to_string(&session).expect("read"),
                "one\ntwo\nthree\n"
            );
            assert_ne!(cid(&fx.bot, "@-"), made, "the commit is undone");
        }
    }

    /// The agent `main` goes to a committed partner and nowhere else: a
    /// pending partner, the agent `@`, names none.
    #[test]
    fn the_agent_main_goes_to_a_committed_partner() {
        let fx = Fixture::new("pair-place");
        let pair = resolve_pair(Some(&fx.work)).expect("pair");
        let agent_at = chid(&fx.bot, "@");
        let desc = format!("feat: x\n\nochid: https://example.com/o/r.agent-session#{agent_at}\n");
        jj_ok(&fx.work, &["commit", "-m", &desc]);
        assert_eq!(agent_main_partner(&pair).expect("pending"), None);

        let work_chid = chid(&fx.work, "@-");
        let desc = format!("feat: x\n\nochid: https://example.com/o/r#{work_chid}\n");
        jj_ok(&fx.bot, &["commit", "-m", &desc]);
        assert_eq!(
            agent_main_partner(&pair).expect("committed"),
            Some(chid(&fx.bot, "@-"))
        );
    }

    /// A URL-form trailer on the work `@-` names the same partner the
    /// path form does: the agent `@` while it is pending, and the
    /// agent `@-` once a URL-form trailer there names the work commit.
    #[test]
    fn a_url_form_trailer_finds_its_partner() {
        let fx = Fixture::new("pair-url");
        let pair = resolve_pair(Some(&fx.work)).expect("pair");
        let agent_at = chid(&fx.bot, "@");
        let desc = format!("feat: x\n\nochid: https://example.com/o/r.agent-session#{agent_at}\n");
        jj_ok(&fx.work, &["commit", "-m", &desc]);

        let work = work_commit(&pair).expect("read").expect("a trailer");
        assert_eq!(work.stamped, agent_at);
        assert_eq!(
            partner(&pair, &work).expect("partner"),
            Partner::Pending(agent_at.clone())
        );

        let desc = format!("feat: x\n\nochid: https://example.com/o/r#{}\n", work.chid);
        jj_ok(&fx.bot, &["commit", "-m", &desc]);
        assert_eq!(
            partner(&pair, &work).expect("partner"),
            Partner::Committed(agent_at)
        );
    }
}
