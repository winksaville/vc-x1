//! The commits that `rung commit`, `cycle plan commit`, `cycle close`, and
//! `cycle land` make: one per repo of a dual workspace, each stamped with
//! the other's change id. The `commit` command is retired, and this is
//! the code that was under it.
//!
//! - A pair makes both commits now. Both change ids are known before
//!   either is made, since a jj commit keeps the working copy's change
//!   id. So each trailer is written once.
//! - The work half alone, `-s w`, names the agent `@`, which stays as it
//!   is. `rung commit -s a`, the next pair, or a Land commits it.
//! - The agent half alone, `-s a`, names each work commit that waits for
//!   it, or else the work `@`.
//! - A plain repo's commit has no trailer.
//! - With an `origin`, each half also names the other's repo, by `orepo:`
//!   above its `ochid:`. Neither holds a SHA, so a later squash or rebase
//!   leaves both right.
//! - The work side's `@` must hold a change. The agent side's `@` is the
//!   session's journal, and a pair commits it as it stands.
//! - The commit advances a local bookmark, as [`Advance`] says. jj moves a
//!   bookmark with its commit through a later squash, so the advance holds
//!   through a review's fixes.
//! - Nothing reaches a remote unless `push` is set, so a fix after a review
//!   is a fold into the pair and not a remote rewrite.
//! - A failure after the first commit restores both repos from the `jj op`
//!   snapshots taken just before it.

use std::path::{Path, PathBuf};

use log::{debug, info};

use crate::context::Context;
use crate::desc_helpers::{
    Trailers, extract_bare_id, extract_ochids, repo_url_for, with_ochids, with_trailers,
    without_trailer_lines,
};
use crate::editor::{Ask, Editor};
use crate::jj;
use crate::logging::VC;
use crate::pair::{Pair, Snapshots};

/// Which local bookmark the commit advances to the work commit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Advance {
    /// The line's: the nearest below the work `@-`.
    Line,
    /// The one `--bookmark` names.
    Named(String),
    /// None, `rung commit -s p`'s.
    Off,
}

/// Inputs to the commit op, flat, owned, clap-free: the repos `-s`
/// and `-R` resolved to, and the description.
#[derive(Debug, Clone)]
pub struct CommitParams {
    /// The pair, work then agent, or the one plain repo.
    pub target: Target,
    /// The title and the body.
    pub title: Option<String>,
    pub body: Option<String>,
    /// The local bookmark advanced to the work commit.
    pub advance: Advance,
    /// Push what was committed: the flag given, else `[commit] push`.
    pub push: bool,
    /// Print the descriptions and commit nothing.
    pub dry_run: bool,
    /// Commit a work `@` that holds no change, a merge whose parents
    /// are its content, which `cycle land --merge` makes.
    pub allow_empty: bool,
    /// Commit although the version's line is unchanged, the check
    /// `[version]` in the config asks for.
    pub same_version: bool,
    /// A Land follows in the same invocation and publishes what is
    /// committed, so the commit does not say it is kept local.
    pub land_follows: bool,
    /// Who answers a push that would be forced: a stage's draft push
    /// asks, its `--yes` answering, and a plain commit's refuses.
    pub forced: crate::common::ForcedPush,
    /// The agent-repo's bookmark an agent commit advances, named by a
    /// cycle's command, which keeps the agent-repo's history on `main`.
    /// `None` is the nearest, as in the work-repo.
    pub agent_bookmark: Option<String>,
}

/// What `-s` resolved to.
#[derive(Debug, Clone)]
pub enum Target {
    /// A dual workspace's two repos, work then agent. With
    /// `agent_now` the agent commit is made too, else the agent `@`
    /// is left as `@`, the work commit's trailer naming it either
    /// way.
    Pair { pair: Pair, agent_now: bool },
    /// A plain repo with no partner.
    Por(PathBuf),
    /// The agent repo alone, an unpaired commit, the pair kept to
    /// tell whether its `@` is a work commit's pending partner.
    Agent(Pair),
}

impl Target {
    /// The repo whose commit the description is for.
    fn described(&self) -> &Path {
        match self {
            Target::Pair { pair, .. } => &pair.work,
            Target::Por(repo) => repo,
            Target::Agent(pair) => &pair.agent,
        }
    }
}

impl CommitParams {
    /// The bookmark `--bookmark` names, if one.
    fn bookmark_named(&self) -> Option<&str> {
        match &self.advance {
            Advance::Named(b) => Some(b),
            Advance::Line | Advance::Off => None,
        }
    }
}

/// The lines under the text that the user edits.
pub(crate) const EDIT_HELP: &str = "JJ: The first line is the commit's title, and the rest is its body. It needs\n\
    JJ: both. vc-x1 writes the trailers itself.\n\
    JJ: Save it to make the commit, changed or not. Empty it to commit nothing.\n\
    JJ: Lines starting with \"JJ:\" are removed.\n";

/// Commit with the title and the body given, or ask for them when either
/// is missing.
pub(crate) fn commit_or_ask(
    ctx: &mut Context,
    params: &CommitParams,
) -> Result<(), Box<dyn std::error::Error>> {
    match (&params.title, &params.body) {
        (Some(_), Some(_)) => commit(ctx, params),
        _ => ask(ctx, params),
    }
}

/// A commit with no title or no body: ask for both in the user's
/// editor, then commit. Refused with no terminal, and in a dry run.
fn ask(ctx: &mut Context, params: &CommitParams) -> Result<(), Box<dyn std::error::Error>> {
    let editor = Editor::for_command(
        ctx,
        params.target.described(),
        params.dry_run,
        "commit",
        "give --title and --body",
    )?;
    ask_in(ctx, params, &editor)
}

/// [`ask`], in `editor`. It opens on the description the commit has, its
/// trailers left out. What refuses the commit whatever its description
/// is refuses before the editor opens.
fn ask_in(
    ctx: &mut Context,
    params: &CommitParams,
    editor: &Editor,
) -> Result<(), Box<dyn std::error::Error>> {
    let repo = params.target.described();
    match &params.target {
        Target::Agent(_) => preflight(repo, "agent", true)?,
        Target::Pair { .. } | Target::Por(_) => {
            preflight(repo, "work", !params.allow_empty)?;
            check_version(repo, "@", params.same_version, "commit")?;
        }
    }
    let desc = jj::desc_of(repo, "@")?;
    let desc = without_trailer_lines(&desc).collect::<Vec<_>>().join("\n");
    let (title, body) = match desc.split_once('\n') {
        Some((title, body)) => (title, body.trim()),
        None => (desc.as_str(), ""),
    };
    let ask = Ask {
        label: "commit",
        title: params.title.as_deref().unwrap_or(title), // OK: none given, so what it has
        body: params.body.as_deref().unwrap_or(body),    // OK: none given, so what it has
        help: EDIT_HELP,
        undone: "nothing is committed",
    };
    editor.ask(&ask, |title, body| {
        if body.is_empty() {
            return Err("commit: the text has a title and no body, and a commit needs both".into());
        }
        commit(
            ctx,
            &CommitParams {
                title: Some(title),
                body: Some(crate::desc_helpers::wrap_body(&body)),
                ..params.clone()
            },
        )
    })
}

/// Entry point: the pair, the plain commit, or the agent's alone.
pub fn commit(ctx: &mut Context, params: &CommitParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("commit: enter {params:?}");
    match &params.target {
        Target::Pair { pair, agent_now } => commit_pair(ctx, pair, *agent_now, params),
        Target::Por(repo) => commit_por(ctx, repo, params),
        Target::Agent(pair) => commit_agent(ctx, pair, params),
    }
}

/// Refuse a repo that cannot take the commit: a conflicted one, or
/// for the work side an empty `@`, since a rung changes the work
/// repo and an empty commit would carry a trailer naming nothing
/// worth reviewing.
fn preflight(
    repo: &Path,
    label: &str,
    must_change: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    crate::pair::refuse_conflicts(repo, "commit", label)?;
    if must_change && jj::is_empty(repo, "@")? {
        return Err(format!(
            "commit: nothing to commit, the {label} repo's @ is empty ('{}')",
            repo.display()
        )
        .into());
    }
    Ok(())
}

/// Refuse a work commit that leaves the version as it was, when the
/// config asks: `[version] file` names the file that holds it and
/// `[version] pattern` what its line starts with, and `rev`, the
/// commit being made, must add or remove such a line. Without the keys
/// nothing is checked, and `same_version` commits anyway, saying so.
/// The tool reads the line and never writes it, the version being the
/// project's.
pub(crate) fn check_version(
    repo: &Path,
    rev: &str,
    same_version: bool,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(repo)? else {
        return Ok(());
    };
    let key = |k: &str| crate::toml_simple::toml_get(&cfg.map, k).cloned();
    let (file, pattern) = match (key("version.file"), key("version.pattern")) {
        (None, None) => return Ok(()),
        (Some(file), Some(pattern)) => (file, pattern),
        _ => {
            return Err(format!(
                "{label}: the config has one of `[version] file` and `pattern`, and the \
                 version's check needs both"
            )
            .into());
        }
    };
    if same_version {
        info!("{label}: --same-version, so the version's line in {file} is not checked");
        return Ok(());
    }
    let bumped = jj::changed_lines(repo, rev, Path::new(&file))?
        .iter()
        .any(|line| line.starts_with(&pattern));
    if bumped {
        return Ok(());
    }
    Err(format!(
        "{label}: the commit changes no line of {file} starting `{pattern}`, the version's, and \
         a commit bumps the version: bump it, or pass --same-version to commit it as it is"
    )
    .into())
}

/// The version's file, when `rev` changes its line: the config's
/// `[version] file` and `pattern`, `None` with no `[version]`, either
/// key missing, or the line unchanged. `rung squash` warns of a fix
/// that changes it, since the review keeps the version its rung set.
pub(crate) fn version_changed(
    repo: &Path,
    rev: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(repo)? else {
        return Ok(None);
    };
    let key = |k: &str| crate::toml_simple::toml_get(&cfg.map, k).cloned();
    let (Some(file), Some(pattern)) = (key("version.file"), key("version.pattern")) else {
        return Ok(None);
    };
    let changed = jj::changed_lines(repo, rev, Path::new(&file))?
        .iter()
        .any(|line| line.starts_with(&pattern));
    Ok(changed.then_some(file))
}

/// Make the pair: both change ids read from the working copies
/// first, then the work commit with the agent's id in its trailer
/// and, with `agent_now`, the agent commit with the work's id in
/// its own. Without it the agent `@` is left as it is, its id
/// already in the work commit's trailer, for `rung commit -s a` or
/// a Land to commit. Each commit made advances its repo's bookmark,
/// pushed or not.
fn commit_pair(
    ctx: &mut Context,
    pair: &Pair,
    agent_now: bool,
    params: &CommitParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let (work, agent) = (pair.work.as_path(), pair.agent.as_path());
    preflight(work, "work", !params.allow_empty)?;
    preflight(agent, "agent", false)?;
    check_version(work, "@", params.same_version, "commit")?;
    let text = description(params)?;
    let plan = plan_bookmarks(work, params)?;
    let agent_plan = match agent_now {
        true => plan_agent_bookmark(agent, params, None)?,
        false => None,
    };
    let work_chid = jj::chid_of(work, "@")?;
    let agent_chid = jj::chid_of(agent, "@")?;
    // Each half names the other's repo by `orepo:`. Neither trailer holds a SHA, so either half may be made
    // first and neither is restamped once the other is.
    // The agent commits made alone, `-s a`, ahead of this work commit name
    // it already, so it names each of them, and the agent `@` last.
    let waiting = crate::pair::agents_naming(agent, &work_chid)?;
    let partners = crate::pair::with_more(&waiting, std::slice::from_ref(&agent_chid), "");
    let work_desc = with_trailers(&text, &Trailers::new(repo_url_for(agent)?, partners));
    // The agent commit covers the work commits below that name the agent
    // `@` already, `-s w` rungs, so each link resolves both ways.
    let mut covered = match agent_now {
        true => pending_partners(work, "@", &agent_chid)?,
        false => Vec::new(),
    };
    covered.push(work_chid.clone());
    let agent_desc = with_ochids(&text, repo_url_for(work)?, &covered);

    if params.dry_run {
        dry_run_bookmarks(&plan);
        info!(
            "commit: [dry-run] the work commit {work_chid}, in {}:\n{work_desc}",
            work.display()
        );
        if agent_now {
            info!(
                "commit: [dry-run] the agent commit {agent_chid}, in {}:\n{agent_desc}",
                agent.display()
            );
            if let Some(name) = &agent_plan {
                info!("commit: [dry-run] advance the agent '{name}' to it, locally");
            }
        } else {
            info!(
                "commit: [dry-run] the agent @ {agent_chid} is left as it is, for `rung commit -s \
                 a` or a Land"
            );
        }
        return push_after(
            ctx,
            Publish::of(pair, agent_now, agent_plan.as_deref()),
            plan.advance.as_deref(),
            params,
            true,
        );
    }
    let snapshots = Snapshots::take(pair)?;
    if agent_now {
        info!("commit agent: {} -> @- {agent_chid}", agent.display());
        if let Err(e) = ctx.session(agent)?.commit(&agent_desc) {
            snapshots.restore(pair, "commit", e.as_ref());
            return Err(e);
        }
    }
    info!("commit work: {} -> @- {work_chid}", work.display());
    if let Err(e) = ctx.session(work)?.commit(&work_desc) {
        snapshots.restore(pair, "commit", e.as_ref());
        return Err(e);
    }
    finish_bookmarks(ctx, work, &plan)?;
    if agent_now {
        // Each commit advances its repo's bookmark, with `--push` or
        // without: the work-repo's above, the agent-repo's here.
        if let Some(name) = &agent_plan {
            crate::pair::set_agent_bookmark(ctx, agent, name, &agent_chid)?;
        }
        info!(
            "commit: the pair is made, review it with `{VC} show -s b -r @- -R {}`",
            work.display()
        );
    } else {
        info!(
            "commit: the work half is made, its trailer naming the agent @ {agent_chid}, which \
             `rung commit -s a` or a Land commits. Review it with `{VC} show -r @- -R {}`",
            work.display()
        );
    }
    push_after(
        ctx,
        Publish::of(pair, agent_now, agent_plan.as_deref()),
        plan.advance.as_deref(),
        params,
        false,
    )
}

/// The cycle-record's file, at the repo's root.
pub(crate) const RECORD: &str = "TODO.md";

/// An empty `## In Progress`.
pub(crate) const NONE_IN_PROGRESS: &str = "_No cycle currently in progress._";

/// The body of `heading`'s section in `text`, as byte offsets: from
/// the line after the heading to the next `## ` or `# ` heading, else
/// the end. A heading inside a fenced code block is not one.
pub(crate) fn section(text: &str, heading: &str) -> Option<(usize, usize)> {
    let mut body = None;
    let mut fenced = false;
    let mut at = 0;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        if bare.starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            if body.is_none() && bare == heading {
                body = Some(at + line.len());
            } else if let Some(start) = body
                && (bare.starts_with("## ") || bare.starts_with("# "))
            {
                return Some((start, at));
            }
        }
        at += line.len();
    }
    body.map(|start| (start, text.len()))
}

/// Where in a section's body its content starts, the first line that
/// `starts` says begins it, outside fenced code: everything before it
/// is the section's intro, kept. The body's end when none does.
fn content_start(body: &str, starts: impl Fn(&str) -> bool) -> usize {
    let mut fenced = false;
    let mut at = 0;
    for line in body.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        if bare.starts_with("```") {
            fenced = !fenced;
        } else if !fenced && starts(bare) {
            return at;
        }
        at += line.len();
    }
    body.len()
}

/// `text` with the content of `heading`'s section, after its intro,
/// replaced by `content`, a blank line after it unless the file ends
/// there.
fn replace_content(
    text: &str,
    (start, end): (usize, usize),
    starts: impl Fn(&str) -> bool,
    content: &str,
) -> String {
    let from = start + content_start(&text[start..end], starts);
    let head = &text[..from];
    // A blank line before the content, whether the section has an intro
    // or the content follows its heading directly.
    let gap = if head.ends_with("\n\n") {
        ""
    } else if head.ends_with('\n') {
        "\n"
    } else {
        "\n\n"
    };
    let tail = if end == text.len() { "\n" } else { "\n\n" };
    format!("{head}{gap}{}{tail}{}", content.trim_end(), &text[end..])
}

/// The record moved within `TODO.md`, as text: the `## In Progress`
/// block, its first `###` heading to the section's end, replaces the
/// `## Closed` block, and `## In Progress` reads "_No cycle currently
/// in progress._", each section's intro kept. `None` when there is no
/// `## In Progress` or nothing is in it, and refused when a cycle is
/// in progress and there is no `## Closed`.
fn moved_record(text: &str) -> Result<Option<String>, String> {
    let entry = |l: &str| l.starts_with("### ");
    let Some(progress) = section(text, "## In Progress") else {
        return Ok(None);
    };
    let from = progress.0 + content_start(&text[progress.0..progress.1], entry);
    let block = text[from..progress.1].trim_end();
    if block.is_empty() {
        return Ok(None);
    }
    let closed = section(text, "## Closed").ok_or_else(|| {
        format!("cycle close: {RECORD} has no `## Closed` to move the cycle into")
    })?;
    // A section's content is a cycle's block or the empty marker.
    let content = |l: &str| entry(l) || l == NONE_IN_PROGRESS;
    // The later section first, so the earlier one's offsets still hold.
    Ok(Some(if closed.0 > progress.0 {
        let t = replace_content(text, closed, content, block);
        replace_content(&t, progress, content, NONE_IN_PROGRESS)
    } else {
        let t = replace_content(text, progress, content, NONE_IN_PROGRESS);
        replace_content(&t, closed, content, block)
    }))
}

/// A record move planned before anything is made: `TODO.md`'s new
/// text. `zTOC.md`'s ladder is left as it is, so the closing's tree,
/// the landmark, keeps the cycle's final ladder, and the next opening
/// replaces it.
#[derive(Debug)]
pub(crate) struct RecordMove {
    record: PathBuf,
    /// `TODO.md`'s text after the move, which `cycle close` trims for
    /// a single-step cycle.
    pub(crate) new_record: String,
}

impl RecordMove {
    /// Plan the move when the repo's `TODO.md` has a cycle in
    /// progress, reading and checking it, so a refusal comes before
    /// anything is written. Nothing to move is said and is no error.
    pub(crate) fn plan(repo: &Path) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let record = repo.join(RECORD);
        if !record.is_file() {
            info!("cycle close: no {RECORD}, so no cycle-record moves");
            return Ok(None);
        }
        let Some(new_record) = moved_record(&std::fs::read_to_string(&record)?)? else {
            info!("cycle close: nothing in progress in {RECORD}, so no cycle-record moves");
            return Ok(None);
        };
        Ok(Some(Self { record, new_record }))
    }

    /// Write the move into the working copy, so the commit carries it,
    /// or with `dry_run` say what would move.
    pub(crate) fn write(&self, dry_run: bool) -> Result<(), Box<dyn std::error::Error>> {
        let record = self.record.display();
        let tag = if dry_run {
            "cycle close: [dry-run]"
        } else {
            "cycle close:"
        };
        info!("{tag} move the In Progress block of {record} into its Closed");
        if dry_run {
            return Ok(());
        }
        std::fs::write(&self.record, &self.new_record)?;
        Ok(())
    }
}

/// What a commit's `--push` sends.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Publish {
    /// Both repos, the links between them checked: the work bookmark,
    /// and the agent bookmark the agent commit advanced, the nearest
    /// when none was.
    Pair { pair: Pair, agent: Option<String> },
    /// The work-repo alone, `rung commit -s w`, whose agent commit is not
    /// made yet.
    Work(PathBuf),
    /// A plain repo.
    Por(PathBuf),
}

impl Publish {
    /// What a pair's commit sends: both repos when the agent commit is
    /// made with it, else the work-repo alone.
    fn of(pair: &Pair, agent_now: bool, agent: Option<&str>) -> Self {
        if agent_now {
            Publish::Pair {
                pair: pair.clone(),
                agent: agent.map(str::to_string),
            }
        } else {
            Publish::Work(pair.work.clone())
        }
    }

    /// The repo the work commit is in.
    fn work(&self) -> &Path {
        match self {
            Publish::Pair { pair, .. } => &pair.work,
            Publish::Work(repo) | Publish::Por(repo) => repo,
        }
    }
}

/// Push what was committed when the commit asks, by the function
/// `vc-x1 push` sends with: the bookmark advanced, or the nearest when
/// none was, and with `dry` its dry run, so a dry run shows it too.
fn push_after(
    ctx: &mut Context,
    publish: Publish,
    bookmark: Option<&str>,
    params: &CommitParams,
    dry: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let repo = publish.work();
    if !params.push {
        if params.advance == Advance::Off {
            info!("commit: kept local, on no bookmark");
        } else if params.land_follows {
            info!("commit: kept local until the Land that follows publishes it");
        } else {
            info!("commit: kept local, `{VC} push` sends it");
        }
        return Ok(());
    }
    info!("commit: push what was committed");
    // A stage's draft push asks before a forced one, since a squash
    // into a pushed rung makes the next one forced, and a plain
    // commit's refuses, `vc-x1 push` asking for it.
    let opts = crate::push::PushOpts {
        cmd: "commit",
        forced: params.forced,
        asked: false,
        dry_run: dry,
        suggest_forced_push: None,
    };
    let nearest = |repo: &Path| crate::squash_push::current_bookmark(repo, "@-");
    let work_bookmark = match bookmark {
        Some(b) => b.to_string(),
        None => nearest(repo)?,
    };
    match &publish {
        Publish::Pair { pair, agent } => {
            let agent_bookmark = match agent {
                Some(b) => b.clone(),
                None => nearest(&pair.agent)?,
            };
            crate::push::push_pair(ctx, pair, &work_bookmark, &agent_bookmark, opts)
        }
        Publish::Work(repo) | Publish::Por(repo) => {
            crate::push::push_bookmarks(ctx, &[crate::push::Send::new(repo, &work_bookmark)], opts)
        }
    }
}

/// Commit the agent repo alone: its `@` with the title and body, its
/// bookmark advanced to the commit, pushed or not, as a work commit
/// advances the work-repo's, and pushed when the commit pushes.
///
/// - It names each `-s w` work commit that names the agent `@`, so each
///   link resolves both ways.
/// - With none waiting it names the work `@`, whose commit then names it.
///   jj keeps the change id when `@` is committed, so the link holds.
fn commit_agent(
    ctx: &mut Context,
    pair: &Pair,
    params: &CommitParams,
) -> Result<(), Box<dyn std::error::Error>> {
    let agent = pair.agent.as_path();
    preflight(agent, "agent", true)?;
    let text = description(params)?;
    let chid = jj::chid_of(agent, "@")?;
    let covered = pending_partners(&pair.work, "@", &chid)?;
    let (named, what) = match covered.is_empty() {
        true => {
            let at = jj::chid_of(&pair.work, "@")?;
            let what = format!("naming the work @ {at}, whose commit names it back");
            (vec![at], what)
        }
        false => {
            let what = format!("covering {} work commit(s)", covered.len());
            (covered, what)
        }
    };
    let text = with_ochids(&text, repo_url_for(&pair.work)?, &named);
    let push = params.push;
    let bookmark = plan_agent_bookmark(agent, params, params.bookmark_named())?;
    if params.dry_run {
        info!(
            "commit: [dry-run] the agent commit {chid}, in {}:\n{text}",
            agent.display()
        );
        if let Some(name) = &bookmark {
            info!("commit: [dry-run] advance the agent '{name}' to it, locally");
        }
        if push {
            info!("commit: [dry-run] then push it");
        }
        return Ok(());
    }
    let snapshot = crate::pair::Snapshot::take(agent)?;
    info!("commit agent: {} -> @- {chid}, {what}", agent.display());
    if let Err(e) = ctx.session(agent)?.commit(&text) {
        snapshot.restore("commit", e.as_ref());
        return Err(e);
    }
    if let Some(name) = &bookmark {
        crate::pair::set_agent_bookmark(ctx, agent, name, &chid)?;
    }
    if !push {
        info!("commit: kept local, `{VC} push -s a` sends it");
        return Ok(());
    }
    info!("commit: push what was committed");
    let name = match bookmark {
        Some(name) => name,
        None => crate::squash_push::current_bookmark(agent, "@-")?,
    };
    crate::push::push_bookmarks(
        ctx,
        &[crate::push::Send::new(agent, &name)],
        crate::push::PushOpts {
            cmd: "commit",
            forced: crate::common::ForcedPush::Refuse,
            asked: false,
            dry_run: false,
            suggest_forced_push: None,
        },
    )
}

/// The agent-repo's bookmark an agent commit advances, resolved before
/// anything is made: `named`, `-s a`'s `--bookmark`, which must be at
/// or below the agent `@`, else the one a cycle's command names, else
/// the nearest at or below the agent `@`, refused when there is none
/// or several, as in the work-repo. `None` with
/// [`Advance::Off`].
fn plan_agent_bookmark(
    agent: &Path,
    params: &CommitParams,
    named: Option<&str>,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    if params.advance == Advance::Off {
        return Ok(None);
    }
    if let Some(b) = named {
        let on_line = jj::local_bookmarks_at(agent, "::@ & bookmarks()")?;
        if !on_line.iter().any(|l| l == b) {
            return Err(format!(
                "commit --bookmark: '{b}' is not at or below the agent @ in {}, whose bookmarks \
                 are {}",
                agent.display(),
                if on_line.is_empty() {
                    "none".to_string()
                } else {
                    on_line.join(", ")
                }
            )
            .into());
        }
        return Ok(Some(b.to_string()));
    }
    if let Some(b) = &params.agent_bookmark {
        return Ok(Some(b.clone()));
    }
    Ok(Some(
        crate::squash_push::current_bookmark(agent, "@")
            .map_err(|e| format!("commit: the agent-repo: {e} with -s a --bookmark <NAME>"))?,
    ))
}

/// The change ids of the mutable work commits below `work_at` whose
/// `ochid:` names `agent_at`, oldest first: the work halves committed
/// alone, `-s w`, whose partner is the agent `@` a pair's commit now
/// makes, so that agent commit names each of them as well as its own.
pub(crate) fn pending_partners(
    work: &Path,
    work_at: &str,
    agent_at: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut chids = Vec::new();
    for cid in jj::mutable_cids_of(work, &format!("::({work_at}) ~ ({work_at})"))? {
        let names = extract_ochids(&jj::desc_of(work, &cid)?)
            .iter()
            .any(|ochid| extract_bare_id(ochid) == agent_at);
        if names {
            chids.push(jj::chid_of(work, &cid)?);
        }
    }
    Ok(chids)
}

/// The commit's description, its title and its body.
fn description(params: &CommitParams) -> Result<String, Box<dyn std::error::Error>> {
    match (&params.title, &params.body) {
        (Some(title), Some(body)) => Ok(format!("{title}\n\n{body}")),
        _ => Err("commit: --title and --body are required".into()),
    }
}

/// Finalize a single-step cycle's one commit in place, `cycle
/// --close`'s squash of the closing into the opening: fold the work
/// `@` into `@-` and give it `title` and `body`, its trailer kept, so
/// its change id and its partner stand. The agent `@` is left as it
/// is, what it holds going into the next agent commit. The line's
/// bookmark follows the rewrite.
pub(crate) fn finalize(
    ctx: &mut Context,
    repo: &Path,
    pair: Option<&Pair>,
    title: &str,
    body: &str,
    dry_run: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    preflight(repo, "work", false)?;
    let trailers = match pair {
        // An older commit's `ocid:` and `pcid:` give way to `orepo:`.
        Some(pair) => match crate::pair::work_commit(pair)? {
            Some(wc) => Some(Trailers {
                orepo: match wc.trailers.orepo {
                    Some(orepo) => Some(orepo),
                    None => repo_url_for(&pair.agent)?,
                },
                ..wc.trailers
            }),
            None => {
                return Err(
                    "cycle close: the work @- carries no `ochid:` trailer, so it is not a \
                     pair's commit to squash the closing into"
                        .into(),
                );
            }
        },
        None => None,
    };
    let text = format!("{title}\n\n{body}");
    let desc = match &trailers {
        Some(trailers) => with_trailers(&text, trailers),
        None => text,
    };
    let fold = !jj::is_empty(repo, "@")?;
    let chid = jj::chid_of(repo, "@-")?;
    if dry_run {
        if fold {
            info!("commit: [dry-run] fold the work @ into @- {chid}");
        }
        info!(
            "commit: [dry-run] finalize @- {chid}, in {}:\n{desc}",
            repo.display()
        );
        return Ok(());
    }
    let snapshot = crate::pair::Snapshot::take(repo)?;
    let result = (|| -> Result<(), Box<dyn std::error::Error>> {
        if fold {
            info!("commit work: @ -> @- {chid}");
            ctx.session(repo)?.squash_into("@", "@-")?;
        }
        info!("commit work: finalize @- {chid} as '{title}', its trailer kept");
        ctx.session(repo)?.describe("@-", &desc)
    })();
    if let Err(e) = result {
        snapshot.restore("commit", e.as_ref());
        return Err(e);
    }
    info!(
        "commit: the single-step cycle's one commit is finalized, the agent @ left as it is. \
         Review it with `{VC} show -r @- -R {}`",
        repo.display()
    );
    Ok(())
}

/// What the commit does to bookmarks, resolved before anything is
/// made: the bookmark advanced to the work commit.
#[derive(Debug)]
struct BookmarkPlan {
    advance: Option<String>,
}

/// Resolve the bookmark plan, refusing before anything is made: the
/// bookmark to advance, the one named, any on the work commit's line,
/// at or below it, so the cycle's bookmark follows a rung past a nearer
/// one of the user's, or the line's, the nearest, refused when there
/// are none or several, since a wrong guess moves the wrong branch.
fn plan_bookmarks(
    repo: &Path,
    params: &CommitParams,
) -> Result<BookmarkPlan, Box<dyn std::error::Error>> {
    // The work commit's line, `@` included, whose bookmark, `cycle
    // plan`'s, follows it to `@-`, so `main` below it is not the nearest.
    let advance = match &params.advance {
        Advance::Off => None,
        Advance::Named(b) => {
            let on_line = jj::local_bookmarks_at(repo, "::@ & bookmarks()")?;
            if !on_line.contains(b) {
                return Err(format!(
                    "commit --bookmark: '{b}' is not on the work commit's line in {}, at or below \
                     '@', whose bookmarks are {}",
                    repo.display(),
                    if on_line.is_empty() {
                        "none".to_string()
                    } else {
                        on_line.join(", ")
                    }
                )
                .into());
            }
            Some(b.clone())
        }
        Advance::Line => Some(
            crate::squash_push::current_bookmark(repo, "@")
                .map_err(|e| format!("commit: {e} with --bookmark <NAME>"))?,
        ),
    };
    Ok(BookmarkPlan { advance })
}

/// What the bookmark plan would do, for a dry run.
fn dry_run_bookmarks(plan: &BookmarkPlan) {
    if let Some(name) = &plan.advance {
        info!("commit: [dry-run] advance '{name}' to the work commit, locally");
    }
}

/// Carry out the bookmark plan once the commits are made, so a failed
/// commit moves no bookmark: the advance to the work commit, the work
/// `@-` now. An opening's bookmark is
/// there already, having followed its change.
fn finish_bookmarks(
    ctx: &mut Context,
    repo: &Path,
    plan: &BookmarkPlan,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(name) = &plan.advance {
        info!("commit: advance '{name}' to the work commit, locally");
        ctx.session(repo)?.bookmark_set(name, "@-")?;
    }
    Ok(())
}

/// Commit a plain repo with the description and no trailer.
fn commit_por(
    ctx: &mut Context,
    repo: &Path,
    params: &CommitParams,
) -> Result<(), Box<dyn std::error::Error>> {
    preflight(repo, "plain", !params.allow_empty)?;
    check_version(repo, "@", params.same_version, "commit")?;
    let desc = description(params)?;
    let plan = plan_bookmarks(repo, params)?;
    let chid = jj::chid_of(repo, "@")?;
    if params.dry_run {
        dry_run_bookmarks(&plan);
        info!(
            "commit: [dry-run] the commit {chid}, in {}:\n{desc}",
            repo.display()
        );
        return push_after(
            ctx,
            Publish::Por(repo.to_path_buf()),
            plan.advance.as_deref(),
            params,
            true,
        );
    }
    let snapshot = crate::pair::Snapshot::take(repo)?;
    info!("commit: {} -> @- {chid}", repo.display());
    if let Err(e) = ctx.session(repo)?.commit(&desc) {
        snapshot.restore("commit", e.as_ref());
        return Err(e);
    }
    finish_bookmarks(ctx, repo, &plan)?;
    push_after(
        ctx,
        Publish::Por(repo.to_path_buf()),
        plan.advance.as_deref(),
        params,
        false,
    )
}

/// The params of a commit of `scope`, `w`, `a`, `b`, or `p`, in the
/// workspace of `repo`, for a test.
#[cfg(test)]
pub(crate) fn params_for(scope: &str, repo: &Path, title: &str, body: &str) -> CommitParams {
    let pair = || crate::pair::resolve_pair(Some(repo)).expect("a pair");
    CommitParams {
        target: match scope {
            "p" => Target::Por(repo.to_path_buf()),
            "a" => Target::Agent(pair()),
            _ => Target::Pair {
                pair: pair(),
                agent_now: scope == "b",
            },
        },
        title: Some(title.to_string()),
        body: Some(body.to_string()),
        advance: Advance::Line,
        push: false,
        dry_run: false,
        allow_empty: false,
        same_version: false,
        land_follows: false,
        forced: crate::common::ForcedPush::Refuse,
        agent_bookmark: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, FixturePor, chid, description, jj_ok, test_ctx};
    use std::fs;

    /// The commit that `-s SCOPE` names in `repo`'s workspace, titled and
    /// bodied, with every other option at its default.
    fn args(scope: &str, repo: &Path) -> CommitParams {
        params_for(
            scope,
            repo,
            "feat: a rung",
            "The problem.\n\n* A facet.\n  - Its solution.",
        )
    }

    fn commit_id(repo: &Path, rev: &str) -> String {
        jj_ok(repo, &["log", "-r", rev, "--no-graph", "-T", "commit_id"])
    }

    /// A commit of `scope` with no title and no body, `script` a shell
    /// command that edits the text, `$1` its file.
    fn commit_ask(scope: &str, repo: &Path, script: &str) -> Result<(), String> {
        let params = CommitParams {
            title: None,
            body: None,
            ..args(scope, repo)
        };
        let mut ctx = test_ctx();
        ctx.stdin_is_tty = true;
        ctx.editor =
            Some(Editor::from_words(&["sh", "-c", script, "sh"]).map_err(|e| e.to_string())?);
        commit_or_ask(&mut ctx, &params).map_err(|e| e.to_string())
    }

    /// The editor opens on what `@` is described as. An empty text commits
    /// nothing, a title alone is refused and kept, and the text saved is
    /// both commits' description.
    #[test]
    fn commit_asks_in_the_editor() {
        let fx = Fixture::new("commit-ask");
        let before = chid(&fx.work, "@");
        let err = commit_ask("b", &fx.work, "echo opened >&2; exit 1").unwrap_err();
        assert!(err.contains("nothing to commit"), "before it opens: {err}");

        std::fs::write(fx.work.join("a.txt"), "a\n").expect("write");
        jj_ok(&fx.work, &["describe", "-m", "feat: by hand"]);
        let seen = fx.base.join("seen");
        let empty = format!("cp \"$1\" '{}'; : > \"$1\"", seen.display());
        commit_ask("b", &fx.work, &empty).expect("emptied");
        assert_eq!(chid(&fx.work, "@"), before, "nothing is committed");
        let seen = std::fs::read_to_string(&seen).expect("seen");
        assert!(seen.starts_with("feat: by hand\n\nJJ: "), "{seen}");

        let err = commit_ask("b", &fx.work, "true").unwrap_err();
        let (why, file) = err
            .split_once("\nThe edited text is in ")
            .expect("its file");
        assert!(why.contains("no body"), "{why}");
        std::fs::remove_file(file).expect("ours");
        assert_eq!(chid(&fx.work, "@"), before);

        let write = "printf 'feat: asked\\n\\nWhy.\\n' > \"$1\"";
        commit_ask("b", &fx.work, write).expect("committed");
        assert_eq!(chid(&fx.work, "@-"), before);
        for repo in [&fx.work, &fx.bot] {
            let desc = description(repo, "@-");
            assert!(desc.starts_with("feat: asked\n\nWhy.\n\norepo: "), "{desc}");
        }
    }

    /// A text saved as it is makes the commit, the agent repo's alone
    /// too. With no terminal it is refused.
    #[test]
    fn a_description_saved_as_it_is_commits() {
        let fx = Fixture::new("commit-ask-kept");
        std::fs::write(fx.bot.join("j.jsonl"), "{}\n").expect("write");
        jj_ok(&fx.bot, &["describe", "-m", "docs: journal\n\nWhy."]);
        commit_ask("a", &fx.work, "true").expect("the agent's alone");
        let desc = description(&fx.bot, "@-");
        assert!(desc.starts_with("docs: journal\n\nWhy.\n\n"), "{desc}");

        std::fs::write(fx.work.join("a.txt"), "a\n").expect("write");
        for dry_run in [false, true] {
            let params = CommitParams {
                title: None,
                dry_run,
                ..args("b", &fx.work)
            };
            let err = commit_or_ask(&mut test_ctx(), &params)
                .unwrap_err()
                .to_string();
            assert!(err.contains("give --title and --body"), "{err}");
        }
    }

    /// `-s a` commits the agent repo alone, naming the work `@`, and
    /// pushes its `main` when the commit pushes, the work repo untouched.
    #[test]
    fn the_agent_repo_is_committed_alone() {
        let fx = Fixture::new("commit-agent");
        fs::write(fx.bot.join("notes.md"), "a fix-up\n").expect("write");
        let agent_at = chid(&fx.bot, "@");
        let work_at = chid(&fx.work, "@");
        let mut a = args("a", &fx.work);
        a.push = true;
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the agent commit is made");

        assert_eq!(chid(&fx.bot, "@-"), agent_at);
        let desc = description(&fx.bot, "@-");
        assert!(desc.starts_with("feat: a rung\n\n"), "{desc}");
        assert_eq!(Trailers::of(&desc).ochids, std::slice::from_ref(&work_at));
        assert_eq!(
            chid(&fx.bot, "main@origin"),
            agent_at,
            "the agent main is pushed"
        );
        assert_eq!(chid(&fx.work, "@"), work_at, "the work repo is untouched");
    }

    /// `-s a` advances the agent-repo's bookmark to the commit it
    /// makes with no `--push`, as `-s w` advances the work-repo's: the
    /// nearest, so a bookmark the user made above `main` is the one
    /// moved, a name given another, and `Advance::Off` none.
    #[test]
    fn an_agent_commit_advances_the_nearest_bookmark_unpushed() {
        let fx = Fixture::new("commit-agent-advance");
        let origin = commit_id(&fx.bot, "main@origin");
        let agent_commit = |fx: &Fixture, edit: &dyn Fn(&mut CommitParams)| {
            fs::write(fx.bot.join("notes.md"), chid(&fx.bot, "@")).expect("write");
            let at = chid(&fx.bot, "@");
            let mut a = args("a", &fx.work);
            edit(&mut a);
            let params = a.clone();
            commit(&mut test_ctx(), &params).expect("the agent commit is made");
            at
        };

        let at = agent_commit(&fx, &|_| {});
        assert_eq!(chid(&fx.bot, "main"), at, "main, the nearest, is advanced");
        assert_eq!(commit_id(&fx.bot, "main@origin"), origin, "and not pushed");

        let kept = agent_commit(&fx, &|a| a.advance = Advance::Off);
        assert_eq!(chid(&fx.bot, "main"), at, "Off moves none");

        jj_ok(&fx.bot, &["bookmark", "create", "marker", "-r", "@-"]);
        let above = agent_commit(&fx, &|_| {});
        assert_eq!(chid(&fx.bot, "marker"), above, "the nearest is the marker");
        assert_eq!(chid(&fx.bot, "main"), at, "so main is left behind");
        assert_ne!(kept, above);

        let named = agent_commit(&fx, &|a| a.advance = Advance::Named("main".to_string()));
        assert_eq!(chid(&fx.bot, "main"), named, "--bookmark names it");
        assert_eq!(chid(&fx.bot, "marker"), above);
    }

    /// A commit stays local by default, and `--push` publishes the pair, its bookmark advanced and
    /// published and the agent `main` with it.
    #[test]
    fn a_commit_stays_local_unless_push_asks() {
        let fx = Fixture::new("commit-push");
        jj_ok(&fx.work, &["bookmark", "create", "topic", "-r", "@-"]);
        jj_ok(&fx.work, &["bookmark", "delete", "main"]);
        let remote = |name: &str| -> Option<String> {
            jj::remote_bookmark_targets(&fx.work, "origin")
                .expect("remote")
                .get(name)
                .cloned()
        };
        let mut a = args("b", &fx.work);
        a.advance = Advance::Named("topic".to_string());

        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("kept local");
        assert_eq!(remote("topic"), None, "the default publishes nothing");

        fs::write(fx.work.join("two.txt"), "two\n").expect("write");
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("kept local");
        assert_eq!(remote("topic"), None, "a second is kept too");

        fs::write(fx.work.join("three.txt"), "three\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":2}\n").expect("write");
        a.push = true;
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("pushed");
        assert_eq!(
            remote("topic"),
            Some(commit_id(&fx.work, "@-")),
            "--push publishes"
        );
        assert_eq!(
            chid(&fx.bot, "main@origin"),
            chid(&fx.bot, "@-"),
            "with the agent main"
        );
    }

    /// `-s b` makes the pair: each commit keeps its working copy's
    /// change id, carries the title and body, and names the other
    /// in its trailer, so the pair passes check desc in both
    /// directions with nothing pushed.
    /// A pair's commit after a `-s w` work half commits the agent `@`
    /// the half names, so its agent commit names the half too, oldest
    /// first, each link resolving both ways with no Land to make it.
    #[test]
    fn a_pair_covers_the_work_halves_naming_its_agent_at() {
        let fx = Fixture::new("commit-pair-covers");
        let agent_at = chid(&fx.bot, "@");
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        let mut a = args("w", &fx.work);
        a.title = Some("feat: a work half".into());
        commit(&mut test_ctx(), &a.clone()).expect("the work half is made");
        let half = chid(&fx.work, "@-");
        assert_eq!(chid(&fx.bot, "@"), agent_at, "the agent @ is left");

        fs::write(fx.work.join("closing.txt"), "work\n").expect("write");
        let params = args("b", &fx.work);
        commit(&mut test_ctx(), &params).expect("the pair is made");

        let closing = chid(&fx.work, "@-");
        assert_eq!(chid(&fx.bot, "@-"), agent_at);
        assert_eq!(
            Trailers::of(&description(&fx.bot, "@-")).ochids,
            [half, closing],
            "the agent commit names the work half and its own, oldest first"
        );
    }

    #[test]
    fn both_makes_the_pair_with_trailers_naming_each_other() {
        let fx = Fixture::new("commit-pair");
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let work_at = chid(&fx.work, "@");
        let agent_at = chid(&fx.bot, "@");

        let params = args("b", &fx.bot);
        commit(&mut test_ctx(), &params).expect("the pair is made");

        assert_eq!(
            chid(&fx.work, "@-"),
            work_at,
            "the work commit keeps @'s change id"
        );
        assert_eq!(
            chid(&fx.bot, "@-"),
            agent_at,
            "the agent commit keeps @'s change id"
        );
        assert_eq!(
            chid(&fx.bot, "main"),
            agent_at,
            "the agent main is placed on the agent commit, with no push"
        );
        let work_desc = description(&fx.work, "@-");
        let agent_desc = description(&fx.bot, "@-");
        assert!(
            work_desc.starts_with("feat: a rung\n\nThe problem."),
            "{work_desc}"
        );
        assert!(
            Trailers::of(&work_desc).ochids == [agent_at.clone()]
                && Trailers::of(&work_desc).orepo.is_some(),
            "{work_desc}"
        );
        assert!(
            agent_desc
                .trim_end()
                .ends_with(&format!("ochid: {work_at}")),
            "{agent_desc}"
        );
        assert_eq!(
            jj_ok(&fx.work, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "true"
        );

        let check = crate::check::desc::CheckDescParams {
            revision: "@-".to_string(),
            limit: None,
            repos: vec![
                ("work".to_string(), fx.work.clone()),
                ("agent".to_string(), fx.bot.clone()),
            ],
            other_repo: None,
            id_len: crate::desc_helpers::DEFAULT_ID_LEN,
        };
        crate::check::desc::check_desc(&test_ctx(), &check).expect("the pair validates");

        // The line's bookmark advanced to the work commit, locally,
        // and origin's is still the commit below the pair.
        assert_eq!(chid(&fx.work, "main"), chid(&fx.work, "@-"));
        assert_eq!(chid(&fx.work, "main@origin"), chid(&fx.work, "@--"));
    }

    /// Point a fixture's two repos at hosted URLs, nothing pushed.
    fn set_hosted_origins(fx: &Fixture) {
        for (repo, url) in [
            (&fx.work, "https://github.com/o/r.git"),
            (&fx.bot, "git@github.com:o/r.agent-session.git"),
        ] {
            crate::test_helpers::git_ok(repo, &["remote", "set-url", "origin", url]);
        }
    }

    /// With hosted origins `-s w` stamps `orepo:` and the bare `ochid:`,
    /// final before the agent commit is made, leaving the agent repo alone.
    #[test]
    fn work_stamps_a_bare_ochid_and_links() {
        let fx = Fixture::new("commit-url-w");
        set_hosted_origins(&fx);
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        let agent_at = chid(&fx.bot, "@");

        let params = args("w", &fx.bot);
        commit(&mut test_ctx(), &params).expect("the work half is made");

        assert!(
            description(&fx.work, "@-").trim_end().ends_with(&format!(
                "\n\norepo: https://github.com/o/r.agent-session\nochid: {agent_at}"
            )),
            "{}",
            description(&fx.work, "@-")
        );
    }

    /// `-s b` makes both halves, each naming the other's repo by `orepo:`
    /// above its `ochid:`, no SHA in either.
    #[test]
    fn both_names_each_others_repo() {
        let fx = Fixture::new("commit-url-b");
        set_hosted_origins(&fx);
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let work_at = chid(&fx.work, "@");
        let agent_at = chid(&fx.bot, "@");

        let params = args("b", &fx.bot);
        commit(&mut test_ctx(), &params).expect("the pair is made");

        let work_desc = description(&fx.work, "@-");
        assert!(
            work_desc.trim_end().ends_with(&format!(
                "\n\norepo: https://github.com/o/r.agent-session\nochid: {agent_at}"
            )),
            "{work_desc}"
        );
        let agent_desc = description(&fx.bot, "@-");
        assert!(
            agent_desc.trim_end().ends_with(&format!(
                "\n\norepo: https://github.com/o/r\nochid: {work_at}"
            )),
            "{agent_desc}"
        );
    }

    /// `-s w` makes the work half now, its trailer naming the agent
    /// `@` all the same, and leaves the agent `@` as it was, to be
    /// committed as the partner.
    #[test]
    fn work_makes_the_half() {
        let fx = Fixture::new("commit-work-half");
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let work_at = chid(&fx.work, "@");
        let agent_at = chid(&fx.bot, "@");

        let mut a = args("w", &fx.work);
        a.body = Some("A half.\n\n* A facet.\n  - Its solution.\n".to_string());
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the work half is made");

        assert_eq!(chid(&fx.work, "@-"), work_at);
        let work_desc = description(&fx.work, "@-");
        assert!(
            work_desc.starts_with("feat: a rung\n\nA half."),
            "{work_desc}"
        );
        assert!(
            Trailers::of(&work_desc).ochids == [agent_at.clone()]
                && Trailers::of(&work_desc).orepo.is_some(),
            "{work_desc}"
        );
        assert_eq!(chid(&fx.bot, "@"), agent_at, "the agent @ is left as it is");
        assert_eq!(
            jj_ok(&fx.bot, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "false"
        );
    }

    /// A dry run reads and prints, and commits nothing in either repo.
    #[test]
    fn a_dry_run_commits_nothing() {
        let fx = Fixture::new("commit-dry-run");
        fs::write(fx.work.join("rung.txt"), "work\n").expect("write");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let (work_at, agent_at) = (chid(&fx.work, "@"), chid(&fx.bot, "@"));
        let mut a = args("b", &fx.work);
        a.dry_run = true;
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("dry run");
        assert_eq!(
            chid(&fx.work, "@"),
            work_at,
            "the work @ is still the change"
        );
        assert_eq!(
            chid(&fx.bot, "@"),
            agent_at,
            "the agent @ is still the change"
        );
        assert_eq!(
            jj_ok(&fx.work, &["log", "-r", "@", "--no-graph", "-T", "empty"]),
            "false"
        );
    }

    /// An empty work `@` is nothing to commit, and the agent repo is
    /// left as it was.
    #[test]
    fn an_empty_work_at_is_refused_before_anything_is_committed() {
        let fx = Fixture::new("commit-empty");
        fs::write(fx.bot.join("session.jsonl"), "{\"line\":1}\n").expect("write");
        let agent_at = chid(&fx.bot, "@");
        let params = args("b", &fx.work);
        let err = commit(&mut test_ctx(), &params)
            .expect_err("nothing to commit")
            .to_string();
        assert!(err.contains("nothing to commit"), "{err}");
        assert_eq!(chid(&fx.bot, "@"), agent_at, "the agent @ is untouched");
    }

    /// The bookmark `vc-x1 open` makes on the work `@`, as a test makes
    /// it, so the opening takes it.
    fn open_bookmark(fx: &Fixture, name: &str) {
        jj_ok(&fx.work, &["bookmark", "create", name, "-r", "@"]);
    }

    /// The line's bookmark advances to the work commit locally, and
    /// stays advanced through a squash into it, while origin's is
    /// untouched. `Advance::Off` leaves it, a name given is any on
    /// the line, nearest or not, one off the line is refused, and a
    /// line with several nearest is refused before anything is
    /// committed.
    #[test]
    fn the_lines_bookmark_advances_unless_told_otherwise() {
        let fx = Fixture::new("commit-advance");
        let start = commit_id(&fx.work, "main");
        jj_ok(&fx.work, &["bookmark", "create", "topic", "-r", "@-"]);
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        let mut a = args("w", &fx.work);

        // Two bookmarks on the line, `main` and `topic`, and none named.
        let work_at = chid(&fx.work, "@");
        let params = a.clone();
        let err = commit(&mut test_ctx(), &params)
            .expect_err("ambiguous")
            .to_string();
        assert!(
            err.contains("several bookmarks") && err.contains("--bookmark"),
            "{err}"
        );
        assert_eq!(chid(&fx.work, "@"), work_at, "nothing was committed");
        a.advance = Advance::Named("elsewhere".to_string());
        jj_ok(
            &fx.work,
            &["new", "--no-edit", "root()", "-m", "a side line"],
        );
        jj_ok(
            &fx.work,
            &[
                "bookmark",
                "create",
                "elsewhere",
                "-r",
                "description(substring:\"a side line\")",
            ],
        );
        let params = a.clone();
        let err = commit(&mut test_ctx(), &params)
            .expect_err("not on the line")
            .to_string();
        assert!(err.contains("not on the work commit's line"), "{err}");
        assert!(
            err.contains("main, topic") || err.contains("topic, main"),
            "{err}"
        );
        assert_eq!(chid(&fx.work, "@"), work_at, "nothing was committed");

        a.advance = Advance::Named("topic".to_string());
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the commit is made");
        let one = commit_id(&fx.work, "@-");
        assert_eq!(commit_id(&fx.work, "topic"), one, "topic advanced");
        assert_eq!(commit_id(&fx.work, "main"), start, "main is left");
        assert!(
            !crate::pair::is_published(&fx.work, "topic").expect("published"),
            "a bookmark moved only locally publishes nothing"
        );

        // `main` sits below `topic` now, not the nearest, and is still
        // the line's to name.
        fs::write(fx.work.join("main.txt"), "main\n").expect("write");
        a.advance = Advance::Named("main".to_string());
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the commit is made");
        assert_eq!(
            commit_id(&fx.work, "main"),
            commit_id(&fx.work, "@-"),
            "main, below the nearest, advanced"
        );
        assert_eq!(commit_id(&fx.work, "topic"), one, "topic is left");
        jj_ok(
            &fx.work,
            &["bookmark", "set", "main", "-r", &start, "--allow-backwards"],
        );

        // The line is `topic` alone now, so it advances by default,
        // and a review fix squashed in keeps it on the commit.
        fs::write(fx.work.join("two.txt"), "two\n").expect("write");
        a.advance = Advance::Line;
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the commit is made");
        let two = chid(&fx.work, "@-");
        fs::write(fx.work.join("fix.txt"), "fix\n").expect("write");
        jj_ok(&fx.work, &["squash"]);
        assert_eq!(chid(&fx.work, "topic"), two, "topic follows the rewrite");
        assert!(jj_ok(&fx.work, &["file", "list", "-r", "topic"]).contains("fix.txt"));

        fs::write(fx.work.join("three.txt"), "three\n").expect("write");
        a.advance = Advance::Off;
        let params = a.clone();
        commit(&mut test_ctx(), &params).expect("the commit is made");
        assert_eq!(chid(&fx.work, "topic"), two, "Off leaves it");
    }

    /// A plain commit on a branch `vc-x1 open` made, its bookmark on
    /// `@` and `main` on `@-`, keeps the cycle's bookmark on the commit
    /// and leaves `main`, the bookmark on `@` being the line's nearest.
    #[test]
    fn a_plain_commit_on_an_opened_branch_leaves_main() {
        let fx = Fixture::new("commit-opened-plain");
        let start = commit_id(&fx.work, "main");
        open_bookmark(&fx, "feat-x");
        fs::write(fx.work.join("one.txt"), "one\n").expect("write");
        let at = chid(&fx.work, "@");
        let params = args("w", &fx.work);
        commit(&mut test_ctx(), &params).expect("the commit is made");
        assert_eq!(chid(&fx.work, "@-"), at, "@ was committed");
        assert_eq!(chid(&fx.work, "feat-x"), at, "feat-x is on the commit");
        assert_eq!(commit_id(&fx.work, "main"), start, "main is left");
    }

    /// A `TODO.md` in the Todo format, a cycle in progress whose block
    /// holds a fenced `## ` line, and an older cycle closed.
    const RECORD_TEXT: &str = "# Todo\n\n## Continuation notes\n\n_None._\n\n\
                               ## In Progress\n\nIntro.\n\n### feat: a cycle\n\nThe record.\n\n\
                               ```\n## not a heading\n```\n\n- [r][1]\n\n\
                               ## Todo\n\n### A todo\n\n\
                               ## Closed\n\nClosed intro.\n\n### feat: an older cycle\n\nOld.\n\n\
                               # References\n\n[1]: #r\n";

    /// The move takes the In Progress block, fenced lines and all, into
    /// `## Closed` in place of the older cycle, and resets `## In
    /// Progress`, each intro and the references kept. Nothing in
    /// progress, or no `## In Progress`, moves nothing, and a cycle
    /// with no `## Closed` is refused.
    #[test]
    fn the_record_moves_as_text() {
        let moved = moved_record(RECORD_TEXT).expect("moved").expect("a cycle");
        assert_eq!(
            moved,
            "# Todo\n\n## Continuation notes\n\n_None._\n\n\
             ## In Progress\n\nIntro.\n\n_No cycle currently in progress._\n\n\
             ## Todo\n\n### A todo\n\n\
             ## Closed\n\nClosed intro.\n\n### feat: a cycle\n\nThe record.\n\n\
             ```\n## not a heading\n```\n\n- [r][1]\n\n\
             # References\n\n[1]: #r\n"
        );
        assert_eq!(moved_record(&moved), Ok(None), "nothing in progress");
        assert_eq!(
            moved_record("# Todo\n\n## Todo\n"),
            Ok(None),
            "no In Progress"
        );
        let err = moved_record("## In Progress\n\n### feat: a cycle\n").unwrap_err();
        assert!(err.contains("no `## Closed`"), "{err}");
        // A `## Closed` with no intro, the file's last line, still gets a
        // blank line between its heading and the block.
        let bare = "## In Progress\n\n### feat: a cycle\n\nThe record.\n\n## Closed\n";
        assert_eq!(
            moved_record(bare).expect("moved").expect("a cycle"),
            "## In Progress\n\n_No cycle currently in progress._\n\n## Closed\n\n\
             ### feat: a cycle\n\nThe record.\n"
        );
    }

    /// `-s p` commits a plain repo with the description and no
    /// trailer.
    #[test]
    fn por_commits_without_a_trailer() {
        let fx = FixturePor::new("commit-por");
        fs::write(fx.work.join("plain.txt"), "plain\n").expect("write");
        let params = args("p", &fx.work);
        commit(&mut test_ctx(), &params).expect("the plain commit is made");
        let desc = description(&fx.work, "@-");
        assert!(desc.starts_with("feat: a rung\n\nThe problem."), "{desc}");
        assert!(!desc.contains("ochid:"), "{desc}");
    }
}
