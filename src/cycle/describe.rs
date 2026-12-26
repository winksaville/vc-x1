//! Changes the description of one heading of the cycle in progress: the
//! cycle's own, a bookend's, or any other rung's. The heading, every
//! reference to it, and the commit made under it are changed together.
//!
//! - A description is read as its parts: the title line, the body, the
//!   pointer to the record, and the trailers. A title is changed only
//!   where it is one of those parts, so a title that is a piece of
//!   another title is safe.
//! - The commit's agent partner is found by the links between the two:
//!   the work commit's `ochid:` names the agent commit alone, and that
//!   commit's `ochid:` names the work commit alone. The partner gets the
//!   work commit's description and keeps its own trailers.
//! - `-s` picks the sides. `b`, the default in a dual workspace, writes
//!   both. `w` writes the work repo alone: the record and the work
//!   commit. `a` writes the agent repo alone: the partner.
//! - A rung that is the work `@` has its description on the work `@`, and a
//!   copy on the agent `@`, which is then what the agent side writes. An
//!   agent `@` that has a description of its own keeps it.
//! - One side written alone leaves the pair with two descriptions, and
//!   vc-x1 warns, naming `-s b`. Writing the other side then ends the
//!   warning.
//! - A change is undone by another one. A pushed commit that is
//!   re-described makes the next push a forced one, and the push asks.
//! - A commit that a remote bookmark other than the cycle's reaches is
//!   published, and is never rewritten.

use std::path::{Path, PathBuf};

use log::{info, warn};

use super::{Running, record};
use crate::context::Context;
use crate::desc_helpers::{Trailers, extract_bare_id, with_trailers, without_trailer_lines};
use crate::logging::VC;

/// The heading to change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Heading {
    /// The cycle's own, a `### ` line. The bookends that have the
    /// default suffix follow it.
    Cycle,
    /// A rung's, a `##### ` line, by its whole title. The opening and
    /// the closing are rungs too.
    Rung(String),
}

/// The command, as its messages name it.
pub(super) const LABEL: &str = "rung describe";

/// What to change, and where.
#[derive(Debug, Clone)]
pub struct Describe {
    pub running: Running,
    pub heading: Heading,
    /// The heading's new title, `None` to keep it. It may be the title
    /// the heading has, which brings one side of a pair to the other.
    pub title: Option<String>,
    /// The commit's new body, `None` to keep it. The pointer and the
    /// trailers are not the user's to give, and are kept.
    pub body: Option<String>,
    /// The bookmark's new name when it is renamed, `Some("")` for the
    /// new title's slug. It is for the cycle's own heading alone.
    pub rename_bookmark: Option<String>,
    /// Whether the work repo is written: the record and the work commit.
    pub work_side: bool,
    /// Whether the agent repo is written: the commit's agent partner.
    pub agent_side: bool,
    /// The workspace's agent repo, `None` for a plain repo. It is read
    /// even when it is not written, to see whether the pair differs.
    pub agent: Option<PathBuf>,
}

/// The line before the heading in a pointer to the record.
fn pointer_lead() -> String {
    format!("See details in {}:", crate::commit::RECORD)
}

/// A commit's description in its parts, less the trailers vc-x1 stamps.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Parts {
    pub(super) title: String,
    pub(super) body: String,
    /// The pointer's heading line, `##### feat: x` for one. `None` when
    /// the description has no pointer.
    pub(super) heading: Option<String>,
    /// What follows the pointer: trailers that vc-x1 does not stamp.
    pub(super) rest: String,
}

impl Parts {
    /// Read the parts of `desc`.
    pub(super) fn of(desc: &str) -> Self {
        let lines: Vec<&str> = without_trailer_lines(desc).collect();
        let (title, lines) = match lines.split_first() {
            Some((title, rest)) => (title.trim_end().to_string(), rest),
            None => (String::new(), &[][..]),
        };
        let join = |lines: &[&str]| lines.join("\n").trim_matches('\n').trim_end().to_string();
        let lead = pointer_lead();
        let at = lines
            .windows(2)
            .rposition(|w| w[0].trim_end() == lead && w[1].starts_with('#'));
        match at {
            Some(at) => Parts {
                title,
                body: join(&lines[..at]),
                heading: Some(lines[at + 1].trim_end().to_string()),
                rest: join(&lines[at + 2..]),
            },
            None => Parts {
                title,
                body: join(lines),
                heading: None,
                rest: String::new(),
            },
        }
    }

    /// The description these parts make, with `trailers` stamped.
    pub(super) fn text(&self, trailers: &Trailers) -> String {
        let pointer = self
            .heading
            .as_ref()
            .map(|h| format!("{}\n{h}", pointer_lead()));
        let paragraphs: Vec<&str> = [
            self.title.as_str(),
            self.body.as_str(),
            pointer.as_deref().unwrap_or_default(), // OK: no pointer, no paragraph
            self.rest.as_str(),
        ]
        .into_iter()
        .filter(|p| !p.is_empty())
        .collect();
        with_trailers(&paragraphs.join("\n\n"), trailers)
    }

    /// Whether the two say the same: the parts a pair shares, so not
    /// what follows the pointer.
    pub(super) fn says_as(&self, other: &Parts) -> bool {
        self.title == other.title && self.body == other.body && self.heading == other.heading
    }
}

/// The body of an opening under the cycle title `new`. A body that is
/// the default sentence `template` for the title `made` becomes the
/// sentence for `new`. Any other body is the user's and is kept.
fn opening_body(body: &str, template: &str, made: &str, new: &str) -> String {
    match super::pending::same_words(body, &template.replace("{title}", made)) {
        true => template.replace("{title}", new).trim_end().to_string(),
        false => body.to_string(),
    }
}

/// The body the user gave, less a pointer and trailers written in it,
/// which are the tool's.
pub(super) fn given_body(body: &str) -> String {
    Parts::of(&format!("title\n\n{}", body.trim_matches('\n'))).body
}

/// A heading and what it becomes.
struct Rename {
    /// The heading's markup, [`CYCLE`] or [`RUNG`].
    level: &'static str,
    old: String,
    new: String,
}

/// The markup of the cycle's heading.
const CYCLE: &str = "### ";

/// The markup of a rung's heading.
const RUNG: &str = "##### ";

/// The work commit made under the heading, or the work `@` when it is to
/// be that commit.
struct Subject {
    /// The commit's id, or `@`.
    cid: String,
    /// Whether it is the work `@`, its commit not made yet.
    waits: bool,
    /// The description it has, in parts, and its trailers.
    old: Parts,
    trailers: Trailers,
    /// The description it is to have. The agent partner gets it too.
    new: Parts,
    /// Whether the cycle's bookmark on `origin` reaches it, so that its
    /// rewrite makes the next draft push a forced one.
    pushed: bool,
}

/// What the agent repo holds for the work commit.
enum Linked {
    /// No partner, and nothing to say: no agent repo, or no `ochid:`.
    Nothing,
    /// An agent commit that is not the partner of this one commit alone.
    /// It keeps its description, and the text says why.
    Kept(String),
    One(Partner),
}

/// The agent partner of the work commit, or the agent `@` when the work
/// is the work `@`.
struct Partner {
    /// Whether it is the agent `@`, which holds a copy of the text.
    waits: bool,
    chid: String,
    old: Parts,
    trailers: Trailers,
    /// Whether the agent repo's `main@origin` reaches it, so that its
    /// rewrite makes the next agent push a forced one.
    pushed: bool,
}

/// What the user edits: the heading's title, and its commit's body or the
/// one the work `@` holds for it, `None` when it has neither.
pub struct Shown {
    pub title: String,
    pub body: Option<String>,
}

/// The title and the body the heading has. A commit that may not be
/// rewritten is refused here, before the user edits its text.
pub fn shown(d: &Describe) -> Result<Shown, Box<dyn std::error::Error>> {
    let label = LABEL;
    let work = d.running.work.as_path();
    let title = match &d.heading {
        Heading::Rung(title) => title.clone(),
        Heading::Cycle => {
            return Ok(Shown {
                title: super::running_title(work, label)?,
                body: None,
            });
        }
    };
    let cbm = super::cycle_bookmark(&d.running, label)?;
    let body = match commit_of(work, &cbm, &title, label)? {
        Some((_, desc)) => Some(Parts::of(&desc).body),
        None if waits(work, &cbm, &title, label)? => Some(super::pending::read(work)?.body),
        None => None,
    };
    Ok(Shown { title, body })
}

/// Whether the work `@` is to be the commit of the rung `title`: the
/// opening until the plan is committed, and then the rung that is
/// current and has no commit.
fn waits(
    work: &Path,
    cbm: &str,
    title: &str,
    label: &str,
) -> Result<bool, Box<dyn std::error::Error>> {
    let commits = super::branch_titles(work, cbm)?;
    if commits.is_empty() {
        let path = work.join(crate::commit::RECORD);
        let todo = std::fs::read_to_string(&path)
            .map_err(|e| format!("{label}: {}: {e}", path.display()))?;
        let ends = record::bookends(&todo).map_err(|e| format!("{label}: {e}"))?;
        return Ok(ends.opening == title && super::marks::plan_is_work(work, cbm)?);
    }
    let current = record::current_rung(work).map_err(|e| format!("{label}: {e}"))?;
    Ok(current.as_deref() == Some(title)
        && !commits.iter().any(|c| c == title)
        && !crate::jj::local_bookmarks_at(work, "@")?
            .iter()
            .any(|b| b == cbm))
}

/// The cycle's commit titled `title`, its id and its description. `None`
/// when it is not made yet. It is refused when a remote bookmark other
/// than the cycle's reaches it or a commit above it, since a rewrite
/// changes them all.
fn commit_of(
    work: &Path,
    cbm: &str,
    title: &str,
    label: &str,
) -> Result<Option<(String, String)>, Box<dyn std::error::Error>> {
    for cid in commits(work, cbm)? {
        let desc = crate::jj::desc_of(work, &cid)?;
        if Parts::of(&desc).title == title {
            let above = format!("{cid}::bookmarks(exact:\"{cbm}\")");
            let instead = "it keeps its title and body, and a later rung can say what is corrected";
            super::squash::refuse_published(work, &above, cbm, label, instead)?;
            return Ok(Some((cid, desc)));
        }
    }
    Ok(None)
}

/// Change the heading, every check made before a file is written, a
/// commit re-described, or the bookmark renamed.
pub fn describe(ctx: &mut Context, d: &Describe) -> Result<(), Box<dyn std::error::Error>> {
    let label = LABEL;
    let r = &d.running;
    let work = r.work.as_path();
    let todo_path = work.join(crate::commit::RECORD);
    let ladder_path = work.join(record::LADDER_FILE);
    let read = |p: &PathBuf| {
        std::fs::read_to_string(p).map_err(|e| format!("{label}: {}: {e}", p.display()))
    };
    let todo = read(&todo_path)?;
    let ladder = read(&ladder_path)?;
    let cycle = record::cycle_title(&todo).map_err(|e| format!("{label}: {e}"))?;
    let ends = record::bookends(&todo).map_err(|e| format!("{label}: {e}"))?;
    let old = match &d.heading {
        Heading::Cycle => cycle.clone(),
        Heading::Rung(title) => title.clone(),
    };
    let new = match &d.title {
        Some(title) => title.trim().to_string(),
        None => old.clone(),
    };
    if new.is_empty() || new.contains('\n') {
        return Err(format!("{label}: a title is one line, and not blank").into());
    }
    if d.body.as_ref().is_some_and(|b| b.trim().is_empty()) {
        return Err(format!("{label}: the new body is blank").into());
    }
    if d.body.is_some() && d.heading == Heading::Cycle {
        return Err(format!(
            "{label}: '{old}' is the cycle's own title, and no commit has it, so it takes no body: \
             name the rung whose body it is, the opening '{}' for one",
            ends.opening
        )
        .into());
    }
    let new_cycle = match &d.heading {
        Heading::Cycle => new.clone(),
        Heading::Rung(_) => cycle.clone(),
    };
    let renames = renames(d, &old, &new, &ends);
    refuse_clash(&todo, &renames, label)?;
    if d.rename_bookmark.is_some() && d.heading != Heading::Cycle {
        return Err(format!(
            "{label} --rename-bookmark: the bookmarks are named for the cycle, and '{old}' is a \
             rung: rename the cycle, '{cycle}'"
        )
        .into());
    }
    if !d.work_side && d.rename_bookmark.is_some() {
        return Err(format!(
            "{label} -s a: the bookmark is the work repo's, and -s a writes the agent repo \
             alone: -s b or -s w renames it"
        )
        .into());
    }
    let cbm = super::cycle_bookmark(r, label)?;
    let bookmark = plan_bookmark(d, &old, &new, &cbm)?;
    match &d.heading {
        Heading::Rung(rung) if d.work_side && old != new => {
            super::aside::refuse_rename(work, &cbm, Some(rung), label)?;
        }
        Heading::Cycle if bookmark.is_some() => {
            super::aside::refuse_rename(work, &cbm, None, label)?;
        }
        _ => {}
    }
    let subject = plan_subject(d, &renames, &ends, &new_cycle, &cbm)?;
    if d.body.is_some() && subject.is_none() {
        return Err(format!(
            "{label}: '{old}' is not started, so it has no body to change: `rung next` starts a \
             rung, and `cycle close` makes the closing"
        )
        .into());
    }
    let linked = match (&subject, &d.agent) {
        (Some(s), Some(agent)) if s.waits => {
            let rungs = record::rung_titles(&todo).map_err(|e| format!("{label}: {e}"))?;
            waiting_partner(agent, s, &rungs)?
        }
        (Some(s), Some(agent)) => find_partner(work, agent, s, d.agent_side, label)?,
        _ => Linked::Nothing,
    };
    // What is re-described on each side, `None` when that side is not
    // written or says so already.
    let work_desc = subject
        .as_ref()
        .filter(|s| d.work_side && !s.new.says_as(&s.old));
    let agent_desc = match (&linked, &subject) {
        (Linked::One(p), Some(s)) if d.agent_side && !s.new.says_as(&p.old) => Some((p, s)),
        _ => None,
    };
    if d.work_side && renames.is_empty() && work_desc.is_none() && agent_desc.is_none() {
        return Err(match &d.heading {
            Heading::Cycle => format!(
                "{label}: the cycle is titled '{old}' already, and so are its bookends and its \
                 opening"
            ),
            Heading::Rung(_) => {
                format!(
                    "{label}: the rung is titled '{old}' already, and its commit has that \
                     description"
                )
            }
        }
        .into());
    }
    if !d.work_side && agent_desc.is_none() {
        return Err(format!(
            "{label} -s a: there is no agent commit to re-describe: {}",
            match (&linked, &subject) {
                (_, None) => "the heading's commit is not made yet".to_string(),
                (Linked::Kept(why), _) => why.clone(),
                (Linked::One(p), _) => format!("the partner {} says so already", p.chid),
                (Linked::Nothing, _) => "the work commit names none in its `ochid:`".to_string(),
            }
        )
        .into());
    }

    // The record's new text, made before anything is written, so a
    // refusal here changes nothing. `-s a` writes no file.
    let (mut new_todo, mut in_todo) = (todo.clone(), 0);
    let (mut new_ladder, mut in_ladder) = (ladder.clone(), 0);
    if d.work_side {
        for n in &renames {
            let (text, count) = record::rewritten(&new_todo, n.level, &n.old, &n.new);
            (new_todo, in_todo) = (text, in_todo + count);
        }
        // The ladder is made from the new headings and from the commits
        // as the re-describe leaves them.
        let renamed = |t: &String| {
            renames
                .iter()
                .find(|n| n.level == RUNG && n.old == *t)
                .map_or_else(|| t.clone(), |n| n.new.clone())
        };
        let commits: Vec<String> = super::branch_titles(work, &cbm)?
            .iter()
            .map(renamed)
            .collect();
        let current = record::current_rung(work)
            .map_err(|e| format!("{label}: {e}"))?
            .as_ref()
            .map(renamed);
        let rungs = record::rung_titles(&new_todo).map_err(|e| format!("{label}: {e}"))?;
        let made = record::ladder_of(&new_cycle, &rungs, &commits, current.as_deref())
            .map_err(|e| format!("{label}: {e}"))?;
        // The ladder's own lines go first, since a half-renamed line does
        // not fit its grammar, and then the file's other references.
        let text =
            record::written_ladder(&ladder, &made.lines).map_err(|e| format!("{label}: {e}"))?;
        in_ladder += usize::from(text != ladder);
        new_ladder = text;
        for n in &renames {
            let (text, count) = record::rewritten(&new_ladder, n.level, &n.old, &n.new);
            (new_ladder, in_ladder) = (text, in_ladder + count);
        }
        // The record is still the cycle's after the rewrite, which the
        // ladder's rewrite reads.
        let check = record::cycle_title(&new_todo).map_err(|e| format!("{label}: {e}"))?;
        if check != new_cycle {
            return Err(format!(
                "{label}: the rewrite left the record titled '{check}', not '{new_cycle}', so \
                 nothing is written"
            )
            .into());
        }
    }

    let dry = if r.dry_run { "[dry-run] " } else { "" };
    match (d.work_side, renames.is_empty()) {
        (false, _) => info!("{label}: {dry}-s a writes the agent repo alone, the record kept"),
        (true, true) => info!("{label}: {dry}the title '{new}' is kept"),
        (true, false) => {
            for n in &renames {
                info!("{label}: {dry}'{}' is retitled '{}'", n.old, n.new);
            }
            info!(
                "{label}: {dry}{in_todo} reference(s) in {} and {in_ladder} in {} follow",
                crate::commit::RECORD,
                record::LADDER_FILE,
            );
        }
    }
    if let Some((from, to)) = &bookmark {
        info!("{label}: {dry}the bookmark '{from}' is renamed '{to}', locally");
    }
    match (&subject, work_desc) {
        (_, Some(s)) if s.waits => info!(
            "{label}: {dry}the work @ is described '{}', which its commit will use",
            s.new.title
        ),
        (_, Some(s)) => info!(
            "{label}: {dry}the work commit is re-described '{}', its trailers kept",
            s.new.title
        ),
        (None, _) if d.work_side => {
            info!("{label}: {dry}its commit is not made yet, so no commit is re-described")
        }
        _ => {}
    }
    if let Some((_, s)) = agent_desc.filter(|(p, _)| p.waits) {
        info!("{label}: {dry}the agent @ is described '{}'", s.new.title);
    } else if let Some((p, s)) = agent_desc {
        info!(
            "{label}: {dry}its agent partner {} is re-described '{}', its trailers kept{}",
            p.chid,
            s.new.title,
            match p.pushed {
                true => ", and it is on the agent repo's main@origin",
                false => "",
            }
        );
    }
    if let (Linked::Kept(why), true) = (&linked, d.agent_side) {
        info!("{label}: {dry}{why}");
    }
    // The pair as this leaves it. It differs when one side is written
    // alone, and `-s b` writes the other.
    if let (Linked::One(p), Some(s)) = (&linked, &subject) {
        let work_after = if d.work_side { &s.new } else { &s.old };
        let agent_after = if d.agent_side { &s.new } else { &p.old };
        // An agent @ with no description says nothing, so nothing differs.
        let silent = p.waits && agent_after.title.is_empty() && agent_after.body.is_empty();
        if !silent && !work_after.says_as(agent_after) {
            let differ = match work_after.title == agent_after.title {
                true => "in their bodies".to_string(),
                false => format!(
                    "the work side is '{}' and the agent side {} is '{}'",
                    work_after.title, p.chid, agent_after.title
                ),
            };
            warn!(
                "{label}: {dry}the pair's descriptions differ: {differ}. {} gives both the one \
                 description",
                again(d, &new)
            );
        }
    }
    if r.dry_run {
        return Ok(());
    }

    // The agent side is written first, as `cycle squash` writes it. If
    // a later write fails, the agent repo is restored.
    let snapshot = match (&d.agent, &agent_desc) {
        (Some(agent), Some(_)) => Some(crate::pair::Snapshot::take(agent)?),
        _ => None,
    };
    let written = (|| -> Result<(), Box<dyn std::error::Error>> {
        if let (Some(agent), Some((p, s))) = (&d.agent, &agent_desc) {
            let parts = Parts {
                rest: p.old.rest.clone(),
                ..s.new.clone()
            };
            ctx.session(agent)?
                .describe(&p.chid, &parts.text(&p.trailers))?;
        }
        if let Some(s) = work_desc {
            ctx.session(work)?
                .describe(&s.cid, &s.new.text(&s.trailers))?;
        }
        if new_todo != todo {
            std::fs::write(&todo_path, &new_todo)
                .map_err(|e| format!("{label}: {}: {e}", todo_path.display()))?;
        }
        if new_ladder != ladder {
            std::fs::write(&ladder_path, &new_ladder)
                .map_err(|e| format!("{label}: {}: {e}", ladder_path.display()))?;
        }
        if let Some((from, to)) = &bookmark {
            let session = ctx.session(work)?;
            // The OBM and the CBM together, a cycle being the two.
            for (from, to) in [
                (super::marks::obm(from), super::marks::obm(to)),
                (from.clone(), to.clone()),
            ] {
                session.bookmark_set(&to, &from)?;
                session.bookmark_delete(&from)?;
            }
        }
        Ok(())
    })();
    if let Err(e) = written {
        if let Some(snapshot) = &snapshot {
            snapshot.restore(label, e.as_ref());
        }
        return Err(e);
    }

    if let Some((from, to)) = &bookmark {
        let remote = crate::jj::remote_bookmark_targets(work, "origin")?;
        for (from, to) in [
            (from.clone(), to.clone()),
            (super::marks::obm(from), super::marks::obm(to)),
        ] {
            if remote.contains_key(&from) {
                info!(
                    "{label}: '{from}' stays on origin until deleted there, `{VC} bookmark \
                     delete {from}@origin --push`, a publish, and the next draft push sends '{to}'"
                );
            }
        }
    }
    if work_desc.is_some_and(|s| s.pushed) {
        info!(
            "{label}: the work commit is pushed, so the next draft push is a forced one, `cycle \
             push --force`"
        );
    }
    if agent_desc.is_some_and(|(p, _)| p.pushed) {
        info!(
            "{label}: the agent partner is on the agent repo's main@origin, so the next agent \
             push is a forced one, and vc-x1 asks before it makes that push"
        );
    }
    if d.heading == Heading::Cycle && bookmark.is_none() && subject.is_some() && old != new {
        info!(
            "{label}: the cycle's bookmarks keep the name '{cbm}', and --rename-bookmark names \
             them for the new title"
        );
    }
    Ok(())
}

/// What gives both sides of the pair one description, after one side was
/// written alone: with the work side written, the agent side is brought
/// to it, and otherwise the change is made again on both.
fn again(d: &Describe, new: &str) -> String {
    match d.work_side {
        true => format!("`{VC} {LABEL} \"{new}\" --title \"{new}\" -s b`"),
        false => "The same change with `-s b`".to_string(),
    }
}

/// The headings that change: the one named, and with the cycle's own the
/// bookends that have the default suffix. One that keeps its title is
/// left out.
fn renames(d: &Describe, old: &str, new: &str, ends: &record::Bookends) -> Vec<Rename> {
    let rename = |level, old: &str, new: &str| Rename {
        level,
        old: old.to_string(),
        new: new.to_string(),
    };
    let all = match &d.heading {
        Heading::Rung(_) => vec![rename(RUNG, old, new)],
        Heading::Cycle => {
            let to = ends.retitled(new);
            vec![
                rename(CYCLE, old, new),
                rename(RUNG, &ends.opening, &to.opening),
                rename(RUNG, &ends.closing, &to.closing),
            ]
        }
    };
    all.into_iter().filter(|n| n.old != n.new).collect()
}

/// Refuse a new title whose anchor another heading of the record has.
fn refuse_clash(todo: &str, renames: &[Rename], label: &str) -> Result<(), String> {
    let slug_of = crate::check::markdown::anchor_slug;
    for n in renames {
        let slug = slug_of(&n.new);
        let clash = todo
            .lines()
            .filter(|l| l.starts_with('#'))
            .filter_map(|l| l.trim_start_matches('#').strip_prefix(' '))
            .map(str::trim_end)
            .find(|h| *h != n.old && slug_of(h) == slug);
        if let Some(clash) = clash {
            return Err(format!(
                "{label}: {} has a heading '{clash}' whose anchor is the new title's, '#{slug}', \
                 so a reference to either would be ambiguous: choose another title",
                crate::commit::RECORD
            ));
        }
    }
    Ok(())
}

/// The bookmark's old name and its new one, when it is renamed: as
/// `rename_bookmark` asks, or for a cycle not yet opened whose bookmark
/// is the old title's slug.
fn plan_bookmark(
    d: &Describe,
    old: &str,
    new: &str,
    cbm: &str,
) -> Result<Option<(String, String)>, Box<dyn std::error::Error>> {
    let label = LABEL;
    let work = d.running.work.as_path();
    let slug_of = crate::check::markdown::anchor_slug;
    let to = match &d.rename_bookmark {
        Some(to) if !to.is_empty() => to.clone(),
        Some(_) => slug_of(new),
        None => {
            let follows = d.heading == Heading::Cycle
                && d.work_side
                && old != new
                && cbm == slug_of(old)
                && commits(work, cbm)?.is_empty();
            match follows {
                true => slug_of(new),
                false => return Ok(None),
            }
        }
    };
    if to == cbm {
        return Err(format!("{label}: the cycle's bookmark is named '{to}' already").into());
    }
    for name in [&to, &super::marks::obm(&to)] {
        if crate::jj::local_bookmark_exists(work, name)? {
            return Err(format!("{label}: a bookmark '{name}' is in use already").into());
        }
    }
    Ok(Some((cbm.to_string(), to)))
}

/// The cycle's commits, oldest first, less the working copy.
fn commits(work: &Path, cbm: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let branch = super::marks::revset(cbm);
    crate::jj::cids_of(work, &format!("({branch}) ~ @"))
}

/// The work commit made under the heading, or the work `@` that is to be
/// it, and the description it is to have. `None` when it is neither.
///
/// Refused when the cycle's first commit is not the opening its heading
/// names, and as [`commit_of`] refuses.
fn plan_subject(
    d: &Describe,
    renames: &[Rename],
    ends: &record::Bookends,
    new_cycle: &str,
    cbm: &str,
) -> Result<Option<Subject>, Box<dyn std::error::Error>> {
    let label = LABEL;
    let work = d.running.work.as_path();
    let was = match &d.heading {
        Heading::Cycle => &ends.opening,
        Heading::Rung(title) => title,
    };
    let found = commit_of(work, cbm, was, label)?;
    let first = commits(work, cbm)?.into_iter().next();
    if d.heading == Heading::Cycle && found.as_ref().map(|(cid, _)| cid) != first.as_ref() {
        return Err(format!(
            "{label}: the branch's first commit is not the opening '{was}', so there is no \
             opening to re-describe"
        )
        .into());
    }
    let (cid, desc, waits) = match found {
        Some((cid, desc)) => (cid, desc, false),
        None if waits(work, cbm, was, label)? => {
            ("@".to_string(), crate::jj::desc_of(work, "@")?, true)
        }
        None => return Ok(None),
    };
    let old = Parts::of(&desc);
    let title = renames
        .iter()
        .find(|n| n.level == RUNG && n.old == *was)
        .map_or_else(|| was.clone(), |n| n.new.clone());
    let heading = match *was == ends.opening || *was == ends.closing {
        true => format!("{CYCLE}{new_cycle}"),
        false => format!("{RUNG}{title}"),
    };
    // The default body names the cycle title the opening was made under,
    // which its pointer gives, and on the work `@` its title.
    let made = match waits {
        true => Some(record::opening_stem(&old.title)),
        false => old.heading.as_ref().and_then(|h| h.strip_prefix(CYCLE)),
    };
    let given = d.body.as_ref().map(|b| given_body(b));
    let body = match (&given, made) {
        (Some(body), _) => body.clone(),
        (None, Some(made)) if *was == ends.opening => {
            let template = super::opening_template(work)?;
            opening_body(&old.body, &template, made, new_cycle)
        }
        _ => old.body.clone(),
    };
    let new = Parts {
        title,
        body,
        // The commit adds the pointer to what the work `@` holds.
        heading: (!waits && (given.is_some() || old.heading.is_some())).then_some(heading),
        rest: old.rest.clone(),
    };
    let pushed = crate::jj::matches(
        work,
        &format!("{cid} & ::remote_bookmarks(exact:\"{cbm}\")"),
    )?;
    Ok(Some(Subject {
        cid,
        waits,
        trailers: Trailers::of(&desc),
        old,
        new,
        pushed,
    }))
}

/// The agent `@` as the partner of the work `@`, neither with a trailer yet.
/// It is kept when it has a description of its own.
fn waiting_partner(
    agent: &Path,
    s: &Subject,
    rungs: &[String],
) -> Result<Linked, Box<dyn std::error::Error>> {
    let was = super::pending::Pending {
        title: s.old.title.clone(),
        body: s.old.body.clone(),
    };
    if let Some(own) = super::pending::agents_own(agent, &was, rungs)? {
        return Ok(Linked::Kept(format!(
            "the agent @ keeps the description it has, '{own}'"
        )));
    }
    let desc = crate::jj::desc_of(agent, "@")?;
    Ok(Linked::One(Partner {
        waits: true,
        chid: crate::jj::chid_of(agent, "@")?,
        old: Parts::of(&desc),
        trailers: Trailers::of(&desc),
        pushed: false,
    }))
}

/// The agent partner of the work commit `s`, by the links both ways.
///
/// - The work commit names one agent commit, and that commit names the
///   work commit and no other. In any other shape the agent commit has a
///   description of its own, so it is kept.
/// - An agent commit that is named and not found is refused when the
///   agent repo is written, and passed over when it is only read.
fn find_partner(
    work: &Path,
    agent: &Path,
    s: &Subject,
    write: bool,
    label: &str,
) -> Result<Linked, Box<dyn std::error::Error>> {
    let id = match s.trailers.ochids.as_slice() {
        [] => return Ok(Linked::Nothing),
        [one] => extract_bare_id(one),
        many => {
            return Ok(Linked::Kept(format!(
                "the work commit names {} agent commits, which keep their descriptions",
                many.len()
            )));
        }
    };
    let Some(chid) = crate::jj::one_chid(agent, id)? else {
        if write {
            return Err(format!(
                "{label}: the agent commit '{id}' the work commit names is not in {}: -s w writes \
                 the work repo alone",
                agent.display()
            )
            .into());
        }
        return Ok(Linked::Nothing);
    };
    let desc = crate::jj::desc_of(agent, &chid)?;
    let trailers = Trailers::of(&desc);
    let at = crate::jj::chid_of(work, &s.cid)?;
    let names = match trailers.ochids.as_slice() {
        [one] if extract_bare_id(one) == at => None,
        [] => Some("no work commit".to_string()),
        [_] => Some("another work commit".to_string()),
        many => Some(format!("{} work commits", many.len())),
    };
    if let Some(names) = names {
        return Ok(Linked::Kept(format!(
            "the agent commit {chid} names {names}, so it keeps its description"
        )));
    }
    let pushed = crate::jj::matches(
        agent,
        &format!("{chid} & ::remote_bookmarks(exact:\"main\", exact:\"origin\")"),
    )?;
    Ok(Linked::One(Partner {
        waits: false,
        chid,
        old: Parts::of(&desc),
        trailers,
        pushed,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    const DESC: &str = "feat: one\n\nWhy, as feat: one and more says.\n\nSolution: how.\n\n\
                        See details in TODO.md:\n##### feat: one\n\norepo: https://x/y\n\
                        ochid: abc\n";

    /// A description is its parts and back, and a trailer of another
    /// kind is kept after the pointer.
    #[test]
    fn a_description_is_its_parts() {
        let p = Parts::of(DESC);
        assert_eq!(p.title, "feat: one");
        assert_eq!(p.body, "Why, as feat: one and more says.\n\nSolution: how.");
        assert_eq!(p.heading.as_deref(), Some("##### feat: one"));
        assert_eq!(p.text(&Trailers::of(DESC)), DESC.trim_end());

        let other = DESC.replace("orepo:", "Co-Authored-By: A <a@b>\n\norepo:");
        let p = Parts::of(&other);
        assert_eq!(p.rest, "Co-Authored-By: A <a@b>");
        let text = p.text(&Trailers::of(&other));
        assert!(
            text.contains("ochid: abc") && text.contains("Co-Authored-By: A <a@b>"),
            "{text}"
        );
        let bare = Parts::of("feat: bare");
        assert_eq!(bare.text(&Trailers::default()), "feat: bare");
    }

    /// The opening's default sentence takes the new title, wrapped or
    /// not, and a body the user wrote is kept.
    #[test]
    fn a_default_body_follows_and_a_users_is_kept() {
        let t = "Opens the cycle \"{title}\".";
        assert_eq!(
            opening_body("Opens the\ncycle \"feat: a\".", t, "feat: a", "feat: b"),
            "Opens the cycle \"feat: b\"."
        );
        let own = "The plan of feat: a, and of feat: a longer one.";
        assert_eq!(opening_body(own, t, "feat: a", "feat: b"), own);
        let given = "Why.\n\nSee details in TODO.md:\n##### feat: x\n\nochid: abc\n";
        assert_eq!(given_body(given), "Why.");
    }
}
