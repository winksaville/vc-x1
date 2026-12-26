//! `rung describe -r [SIDE=]REV`: change the text of one commit made
//! already, whatever made it, with a cycle in progress or without.
//!
//! - `w=REV` names a work commit, and `a=REV` an agent commit. A REV with
//!   no side is the work repo's.
//! - A commit made under a rung's heading is changed by [`super::describe`],
//!   since its heading and the references to it follow. Every other commit
//!   is changed here, and no file is written.
//! - The two commits of a one-to-one pair share one description, so both
//!   change, whichever is named. In any other shape the commit named
//!   changes alone.
//! - The trailers are kept, and no bookmark is moved to another commit.
//! - A commit on the cycle's branch that is no rung may be given the title
//!   of a rung not done yet, which makes it that rung's commit.
//! - Every check is made before anything is written.

use std::path::{Path, PathBuf};

use log::{info, warn};

use super::describe::{Heading, LABEL, Parts, given_body};
use super::{Running, branch_titles, cycle_bookmark, known_bookmark, marks, record, running_title};
use crate::context::Context;
use crate::desc_helpers::{Trailers, extract_bare_id};
use crate::jj;
use crate::logging::VC;
use crate::pair::Pair;

type Outcome<T> = Result<T, Box<dyn std::error::Error>>;

/// The commit that `-r` names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    /// Whether it is the agent repo's.
    pub agent: bool,
    pub rev: String,
}

impl Target {
    /// Read the value of `-r`. Only a side's name before an `=` is a side,
    /// since a revset may hold a `=` of its own.
    pub fn parse(value: &str) -> Result<Self, String> {
        let (agent, rev) = match value.split_once('=') {
            Some(("w" | "work", rev)) => (false, rev),
            Some(("a" | "agent", rev)) => (true, rev),
            _ => (false, value),
        };
        match rev.trim() {
            "" => Err(format!("{LABEL} -r '{value}': the revset is blank")),
            rev => Ok(Target {
                agent,
                rev: rev.to_string(),
            }),
        }
    }

    /// The option as the user can type it, for a message.
    fn given(&self) -> String {
        let side = if self.agent { "a=" } else { "" };
        format!("{LABEL} -r {side}{}", self.rev)
    }
}

/// Which repos are written, and the workspace's agent repo.
#[derive(Debug, Clone)]
pub(super) struct Sides {
    pub(super) work: bool,
    pub(super) agent: bool,
    pub(super) repo: Option<PathBuf>,
}

/// What `-r` found.
pub(super) enum Found {
    /// The commit made under this heading of the cycle in progress.
    Heading(Heading),
    Commit(Box<Commit>),
}

/// One commit, as it is.
struct Half {
    /// Whether it is the agent repo's.
    agent: bool,
    repo: PathBuf,
    chid: String,
    parts: Parts,
    trailers: Trailers,
}

/// What a commit's links say of a partner.
enum Partner {
    None,
    /// It is linked, and not to one commit alone. The text says how.
    Other(String),
    One(Box<Half>),
}

/// The commit named, and what may be changed of it.
pub(super) struct Commit {
    named: Half,
    partner: Partner,
    /// Whether the commit named is written, and its partner.
    writes: (bool, bool),
    /// The cycle in progress, when the work commit is on its branch or
    /// above it.
    cycle: Option<InCycle>,
    given: String,
}

/// What the cycle in progress says of a commit that is none of its rungs.
struct InCycle {
    /// Whether the cycle's bookmark reaches the commit.
    on_branch: bool,
    cbm: String,
    /// The rungs with no commit yet, less the closing, which `cycle close`
    /// makes.
    open: Vec<String>,
}

impl Half {
    fn read(repo: &Path, agent: bool, rev: &str) -> Outcome<Self> {
        let desc = jj::desc_of(repo, rev)?;
        Ok(Half {
            agent,
            repo: repo.to_path_buf(),
            chid: jj::chid_of(repo, rev)?,
            parts: Parts::of(&desc),
            trailers: Trailers::of(&desc),
        })
    }

    fn side(&self) -> &'static str {
        if self.agent { "agent" } else { "work" }
    }

    /// The commit's partner in the repo `other`: the one commit it names,
    /// when that one names it and no other.
    fn partner(&self, other: &Path) -> Outcome<Partner> {
        let there = if self.agent { "work" } else { "agent" };
        let id = match self.trailers.ochids.as_slice() {
            [] => return Ok(Partner::None),
            [one] => extract_bare_id(one),
            many => {
                return Ok(Partner::Other(format!(
                    "it names {} {there} commits, which keep their descriptions",
                    many.len()
                )));
            }
        };
        let Some(chid) = jj::one_chid(other, id)? else {
            return Ok(Partner::Other(format!(
                "the {there} commit '{id}' that it names is not found, so it is changed alone"
            )));
        };
        let half = Half::read(other, !self.agent, &chid)?;
        Ok(match half.trailers.ochids.as_slice() {
            [one] if extract_bare_id(one) == self.chid => Partner::One(Box::new(half)),
            names => Partner::Other(format!(
                "the {there} commit {chid} is not paired with it alone, its `ochid:` naming {}, \
                 so it keeps its description",
                match names.len() {
                    0 => "none".to_string(),
                    1 => "another".to_string(),
                    n => n.to_string(),
                }
            )),
        })
    }
}

/// Find what `target` names, and refuse a commit that may not be
/// rewritten, before the user edits its text.
pub(super) fn find(r: &Running, target: &Target, sides: &Sides) -> Outcome<Found> {
    let given = target.given();
    let repo = match (target.agent, &sides.repo) {
        (false, _) => r.work.as_path(),
        (true, Some(agent)) => agent.as_path(),
        (true, None) => {
            return Err(format!("{given}: this is a plain repo, with no agent repo").into());
        }
    };
    let cids = jj::cids_of(repo, &target.rev).map_err(|e| format!("{given}: {e}"))?;
    let [cid] = cids.as_slice() else {
        return Err(format!(
            "{given}: it names {} commits, and one is needed",
            cids.len()
        )
        .into());
    };
    if jj::cid_of(repo, "@")? == *cid {
        // The work @ is the commit of the rung it is described for.
        if let (false, Some(rung)) = (target.agent, super::rung::waiting(r)?) {
            return Ok(Found::Heading(Heading::Rung(rung)));
        }
        return Err(format!(
            "{given}: it names @, which is not committed: `rung commit` commits it and takes its \
             text"
        )
        .into());
    }
    let named = Half::read(repo, target.agent, cid)?;
    let other = match target.agent {
        true => Some(r.work.as_path()),
        false => sides.repo.as_deref(),
    };
    let partner = match other {
        Some(other) => named.partner(other)?,
        None => Partner::None,
    };
    // The work commit of the two, which is the one a cycle knows.
    let work = match (&named, &partner) {
        (n, _) if !n.agent => Some(n),
        (_, Partner::One(p)) => Some(&**p),
        _ => None,
    };
    let cycle = match work {
        Some(work) => match in_cycle(r, work)? {
            Some(Place::Rung(title)) => return Ok(Found::Heading(Heading::Rung(title))),
            Some(Place::Stray(c)) => Some(c),
            None => None,
        },
        None => None,
    };
    let scope = |agent: bool| if agent { sides.agent } else { sides.work };
    let writes = (
        scope(named.agent),
        matches!(partner, Partner::One(_)) && scope(!named.agent),
    );
    if writes == (false, false) {
        let (is, letter) = match named.agent {
            true => ("an agent commit", "a"),
            false => ("a work commit", "w"),
        };
        return Err(format!(
            "{given}: it is {is} with no partner of its own, and -s leaves its repo out: -s \
             {letter} writes it"
        )
        .into());
    }
    let c = Commit {
        named,
        partner,
        writes,
        cycle,
        given,
    };
    for half in c.written() {
        may_rewrite(r, half, &c)?;
    }
    Ok(Found::Commit(Box::new(c)))
}

/// Where a work commit is in the cycle in progress.
enum Place {
    /// The commit made under this heading.
    Rung(String),
    /// On the cycle's branch or above it, and no rung's.
    Stray(InCycle),
}

/// The bookmark of the cycle in progress. A commit made by `jj commit` may
/// be between it and the work `@`, so the one named for the cycle's title
/// is taken there too.
fn cycles_bookmark(r: &Running) -> Outcome<String> {
    let work = r.work.as_path();
    if known_bookmark(r, LABEL)?.is_none() {
        let slug = crate::check::markdown::anchor_slug(&running_title(work, LABEL)?);
        if jj::local_bookmark_exists(work, &slug)? {
            marks::check(work, &slug, LABEL)?;
            return Ok(slug);
        }
    }
    cycle_bookmark(r, LABEL)
}

/// Where the work commit `work` is in the cycle in progress. `None` with
/// no cycle, and for a commit that is not above its opening.
fn in_cycle(r: &Running, work: &Half) -> Outcome<Option<Place>> {
    let repo = r.work.as_path();
    if super::rung::in_progress(repo)?.is_none() {
        return Ok(None);
    }
    let cbm = cycles_bookmark(r)?;
    let at = &work.chid;
    // The bookmarks are on the plan while it is the work `@`.
    if marks::plan_is_work(repo, &cbm)?
        || !jj::matches(
            repo,
            &format!("{at} & bookmarks(exact:\"{}\")::", marks::obm(&cbm)),
        )?
    {
        return Ok(None);
    }
    let todo = std::fs::read_to_string(repo.join(crate::commit::RECORD))?;
    let rungs = record::rung_titles(&todo).map_err(|e| format!("{LABEL}: {e}"))?;
    let ends = record::bookends(&todo).map_err(|e| format!("{LABEL}: {e}"))?;
    let on_branch = jj::matches(repo, &format!("{at} & ({})", marks::revset(&cbm)))?;
    let title = &work.parts.title;
    if on_branch && rungs.contains(title) {
        return Ok(Some(Place::Rung(title.clone())));
    }
    let done = branch_titles(repo, &cbm)?;
    let open = rungs
        .into_iter()
        .filter(|t| *t != ends.closing && !done.contains(t))
        .collect();
    Ok(Some(Place::Stray(InCycle {
        on_branch,
        cbm,
        open,
    })))
}

/// Refuse to rewrite `half` when it is published history, or the repo's
/// root commit.
fn may_rewrite(r: &Running, half: &Half, c: &Commit) -> Outcome<()> {
    let given = &c.given;
    let at = &half.chid;
    if jj::matches(&half.repo, &format!("{at} & root()"))? {
        return Err(format!("{given}: it is the repo's root commit, which has no text").into());
    }
    if half.agent || !super::link::is_history(r, std::slice::from_ref(at), LABEL)? {
        return Ok(());
    }
    let alone = match c.named.agent {
        true => ", and -s a changes the agent commit alone",
        false => "",
    };
    Err(format!(
        "{given}: the work commit {at} is reached by a remote bookmark other than the cycle's, \
         its history published, and is never rewritten{alone}. When that bookmark is your own \
         draft, --bookmark <NAME> names it"
    )
    .into())
}

impl Commit {
    /// The commits that are written.
    fn written(&self) -> Vec<&Half> {
        let mut all = Vec::new();
        if self.writes.0 {
            all.push(&self.named);
        }
        if let (Partner::One(p), true) = (&self.partner, self.writes.1) {
            all.push(p);
        }
        all
    }

    /// The title and the body it has.
    pub(super) fn text(&self) -> (&str, &str) {
        (&self.named.parts.title, &self.named.parts.body)
    }

    /// The parts the commit is to have, `None` keeping what it has.
    fn new_parts(&self, title: Option<&str>, body: Option<&str>) -> Outcome<Parts> {
        let given = &self.given;
        let old = &self.named.parts;
        let title = title.map_or(old.title.as_str(), str::trim);
        if title.is_empty() && old.title.is_empty() {
            return Err(format!("{given}: it has no title, so it needs one: --title").into());
        }
        if title.is_empty() || title.contains('\n') {
            return Err(format!("{given}: a title is one line, and not blank").into());
        }
        if body.is_some_and(|b| b.trim().is_empty()) {
            return Err(format!("{given}: the new body is blank").into());
        }
        let mut new = old.clone();
        new.title = title.to_string();
        if let Some(body) = body {
            new.body = given_body(body);
        }
        if title == old.title {
            return Ok(new);
        }
        // A title is a heading's in a cycle, so the record is asked.
        match &self.cycle {
            Some(c) if c.open.iter().any(|t| t == title) => {
                new.heading = Some(format!("##### {title}"));
            }
            Some(c) if c.on_branch => {
                let open = match c.open.is_empty() {
                    true => "none is left".to_string(),
                    false => format!("these are left:\n  {}", c.open.join("\n  ")),
                };
                return Err(format!(
                    "{given}: it is on the cycle's branch, where each title is a rung's, and \
                     '{title}' is no rung without a commit under `#### Rungs` in {}: write its \
                     heading there first, or give the title of a rung with no commit: {open}",
                    crate::commit::RECORD
                )
                .into());
            }
            _ => {}
        }
        let has_work = !self.named.agent || self.writes.1;
        if let (true, Some(heading), true) = (has_work, &old.heading, new.heading == old.heading) {
            return Err(format!(
                "{given}: its text points at the heading '{heading}' in {}, and no cycle in \
                 progress has it as a rung, so its title is kept: --body changes the body",
                crate::commit::RECORD
            )
            .into());
        }
        Ok(new)
    }

    /// Give the commit, and its partner, the new title and body.
    pub(super) fn change(
        &self,
        ctx: &mut Context,
        r: &Running,
        title: Option<&str>,
        body: Option<&str>,
    ) -> Outcome<()> {
        let new = self.new_parts(title, body)?;
        let changed: Vec<&Half> = self
            .written()
            .into_iter()
            .filter(|h| !new.says_as(&h.parts))
            .collect();
        if changed.is_empty() {
            return Err(format!("{}: it has that description already", self.given).into());
        }
        let dry = if r.dry_run { "[dry-run] " } else { "" };
        let mut forced = Vec::new();
        for h in &changed {
            info!(
                "{LABEL}: {dry}the {} commit {} is described '{}', its trailers kept",
                h.side(),
                h.chid,
                new.title
            );
            if on_origin(h)? {
                forced.push(h.side());
            }
        }
        if let Partner::Other(why) = &self.partner {
            info!("{LABEL}: {dry}{why}");
        }
        if let Partner::One(p) = &self.partner {
            let after = |h: &Half, written: bool| {
                if written {
                    new.clone()
                } else {
                    h.parts.clone()
                }
            };
            if !after(&self.named, self.writes.0).says_as(&after(p, self.writes.1)) {
                warn!(
                    "{LABEL}: {dry}the pair's descriptions differ now. The same change with `-s \
                     b` gives both the one description"
                );
            }
        }
        if !r.dry_run {
            self.write(ctx, &changed, &new)?;
        }
        for side in forced {
            info!(
                "{LABEL}: {dry}the {side} commit is pushed, so the next {side} push is a forced \
                 one, which asks"
            );
        }
        self.say_next(&new, dry);
        Ok(())
    }

    /// Describe each of `changed`, both repos restored when one fails.
    fn write(&self, ctx: &mut Context, changed: &[&Half], new: &Parts) -> Outcome<()> {
        let steps = |ctx: &mut Context| -> Outcome<()> {
            for h in changed {
                let parts = Parts {
                    rest: h.parts.rest.clone(),
                    ..new.clone()
                };
                ctx.session(&h.repo)?
                    .describe(&h.chid, &parts.text(&h.trailers))?;
            }
            Ok(())
        };
        let Partner::One(p) = &self.partner else {
            return steps(ctx);
        };
        let (work, agent) = match self.named.agent {
            true => (&p.repo, &self.named.repo),
            false => (&self.named.repo, &p.repo),
        };
        let pair = Pair {
            work: work.clone(),
            agent: agent.clone(),
        };
        super::link::in_snapshots(ctx, &pair, false, LABEL, |ctx, _| steps(ctx))
    }

    /// Say what makes the commit the rung whose title it was given.
    fn say_next(&self, new: &Parts, dry: &str) {
        let Some(c) = &self.cycle else { return };
        if new.title == self.named.parts.title || !c.open.contains(&new.title) {
            return;
        }
        let moved = match c.on_branch {
            true => String::new(),
            false => format!(
                "it is above the cycle's bookmark, which `{VC} bookmark move {} <REV>` moves to \
                 it, and then ",
                c.cbm
            ),
        };
        info!("{LABEL}: {dry}{moved}`{VC} cycle ladder` marks the rung done");
    }
}

/// Whether a bookmark on `origin` reaches the commit.
fn on_origin(h: &Half) -> Outcome<bool> {
    jj::matches(
        &h.repo,
        &format!("{} & ::remote_bookmarks(remote=exact:\"origin\")", h.chid),
    )
}
