//! `cycle retitle`: the cycle in progress renamed, whole. The record
//! and every reference to it are rewritten, the bookends' headings are
//! retitled, and the opening and its agent partner are re-described, so
//! the pair keeps one description. The bookmark is renamed when asked,
//! and for an unopened cycle when it is the old title's slug.
//!
//! - `-s` picks the sides. `b`, the default in a dual workspace, writes
//!   both. `w` writes the work repo alone: the record and the work
//!   opening. `a` writes the agent repo alone: the opening's partner.
//! - One side written alone leaves the pair with two titles, and
//!   vc-x1 warns, naming `-s b`. Writing the other side then ends the
//!   warning.
//! - A retitle is undone by another retitle. A pushed commit that is
//!   re-described makes the next push a forced one, and the push asks.
//! - A branch that a remote bookmark other than the cycle's reaches is
//!   published, and is never rewritten.
//!
//! A cycle's names are read from where they live, the bookends from the
//! rung headings and the bookmark by the titles it was made under, so a
//! cycle whose bookends differ from its title still runs.

use std::path::{Path, PathBuf};

use log::{info, warn};

use super::{Running, record};
use crate::context::Context;

/// `cycle retitle`'s inputs: the cycle, the new title, and the
/// bookmark's new name when it is renamed, `Some("")` for the new
/// title's slug.
#[derive(Debug)]
pub struct RetitleCycle {
    pub running: Running,
    pub title: String,
    pub rename_bookmark: Option<String>,
    /// Whether the work repo is written: the record, the bookends'
    /// headings, and the work opening. `-s a` leaves it as it is.
    pub work_side: bool,
    /// Whether the agent repo is written: the opening's agent partner.
    /// `-s w` leaves it as it is.
    pub agent_side: bool,
    /// The workspace's agent repo, `None` for a plain repo. It is read
    /// even when it is not written, to see whether the pair's titles
    /// differ.
    pub agent: Option<PathBuf>,
}

const LABEL: &str = "cycle retitle";

/// Retitle the cycle in progress, every check made before a file is
/// written, a commit re-described, or the bookmark renamed.
pub fn retitle(ctx: &mut Context, c: &RetitleCycle) -> Result<(), Box<dyn std::error::Error>> {
    let r = &c.running;
    let work = r.work.as_path();
    let todo_path = work.join(crate::commit::RECORD);
    let ladder_path = work.join(record::LADDER_FILE);
    let read = |p: &PathBuf| {
        std::fs::read_to_string(p).map_err(|e| format!("{LABEL}: {}: {e}", p.display()))
    };
    let todo = read(&todo_path)?;
    let ladder = read(&ladder_path)?;
    let old = record::cycle_title(&todo).map_err(|e| format!("{LABEL}: {e}"))?;
    let new = c.title.trim().to_string();
    if new.is_empty() {
        return Err(format!("{LABEL}: the new title is empty").into());
    }
    let slug = crate::check::markdown::anchor_slug(&new);
    if let Some(clash) = todo
        .lines()
        .filter_map(|l| l.trim_start_matches('#').strip_prefix(' '))
        .find(|h| h.trim_end() != old && crate::check::markdown::anchor_slug(h) == slug)
    {
        return Err(format!(
            "{LABEL}: {} has a heading '{clash}' whose anchor is the new title's, '#{slug}', so \
             a reference to either would be ambiguous: choose another title",
            crate::commit::RECORD
        )
        .into());
    }
    if !c.work_side && c.rename_bookmark.is_some() {
        return Err(format!(
            "{LABEL} -s a: the bookmark is the work repo's, and -s a writes the agent repo \
             alone: -s b or -s w renames it"
        )
        .into());
    }
    // An unopened cycle has its bookmark on the working copy and nothing
    // committed below it. Its bookmark follows the title when it is the
    // old title's slug.
    let rename = match (&c.rename_bookmark, c.work_side && unopened(r)?) {
        (Some(to), _) => Some(to.clone()),
        (None, true)
            if super::cycle_bookmark(r, LABEL)? == crate::check::markdown::anchor_slug(&old) =>
        {
            Some(String::new())
        }
        (None, _) => None,
    };
    let bookmark = match &rename {
        None => None,
        Some(to) => {
            let from = super::cycle_bookmark(r, LABEL)?;
            let to = if to.is_empty() {
                slug.clone()
            } else {
                to.clone()
            };
            if to == from {
                return Err(
                    format!("{LABEL}: the cycle's bookmark is named '{to}' already").into(),
                );
            }
            for name in [&to, &super::marks::obm(&to)] {
                if crate::jj::local_bookmark_exists(work, name)? {
                    return Err(format!("{LABEL}: a bookmark '{name}' is in use already").into());
                }
            }
            Some((from, to))
        }
    };
    let f = plan(c, &todo, &new)?;
    // The title the cycle has may be given again. It brings a bookend's
    // heading, or one side of the opening pair, to that title.
    let same = new == old;
    if c.work_side && same && !f.changes() {
        return Err(format!(
            "{LABEL}: the cycle is titled '{old}' already, and so are its bookends and its \
             opening"
        )
        .into());
    }
    if !c.work_side && !f.changes() {
        return Err(format!(
            "{LABEL} -s a: the opening names no agent partner to re-describe '{}': it names no \
             agent commit titled as an opening, or the partner is titled so already",
            f.partner_title(&new)
        )
        .into());
    }
    // The record's new text, made before anything is written, so a
    // refusal here changes nothing. `-s a` writes no file.
    let (mut new_todo, mut in_todo) = (todo.clone(), 0);
    let (mut new_ladder, mut in_ladder) = (ladder.clone(), 0);
    if c.work_side {
        (new_todo, in_todo) = record::retitled(&todo, &old, &new);
        (new_ladder, in_ladder) = record::retitled(&ladder, &old, &new);
        for (from, to) in [
            (&f.ends.opening, &f.new_ends.opening),
            (&f.ends.closing, &f.new_ends.closing),
        ] {
            let (t, n) = record::rung_retitled(&new_todo, from, to);
            (new_todo, in_todo) = (t, in_todo + n);
        }
        // The ladder is made from the new headings and from the commits
        // as the re-describe leaves them.
        let renamed = |t: &String| match *t == f.ends.opening {
            true => f.new_ends.opening.clone(),
            false => t.clone(),
        };
        let commits: Vec<String> = f.commits.iter().map(renamed).collect();
        let current = f.current.as_ref().map(renamed);
        let rungs = record::rung_titles(&new_todo).map_err(|e| format!("{LABEL}: {e}"))?;
        let made = record::ladder_of(&new, &rungs, &commits, current.as_deref())
            .map_err(|e| format!("{LABEL}: {e}"))?;
        let ladder_text = record::written_ladder(&new_ladder, &made.lines)
            .map_err(|e| format!("{LABEL}: {e}"))?;
        in_ladder += usize::from(ladder_text != new_ladder);
        new_ladder = ladder_text;
        // The record is still the cycle's after the rewrite, which the
        // ladder's rewrite reads.
        let check = record::cycle_title(&new_todo).map_err(|e| format!("{LABEL}: {e}"))?;
        if check != new {
            return Err(format!(
                "{LABEL}: the rewrite left the record titled '{check}', not '{new}', so nothing \
                 is written"
            )
            .into());
        }
    }
    let dry = if r.dry_run { "[dry-run] " } else { "" };
    let headings = match f.ends != f.new_ends {
        true => "retitled",
        false => "kept",
    };
    match (c.work_side, same) {
        (false, _) => info!("{LABEL}: {dry}-s a writes the agent repo alone, the record kept"),
        (true, true) => info!(
            "{LABEL}: {dry}the cycle keeps its title '{new}', the bookends' headings {headings}"
        ),
        (true, false) => info!(
            "{LABEL}: {dry}'{old}' is retitled '{new}', {in_todo} reference(s) in {} and \
             {in_ladder} in {}, the bookends' headings {headings}",
            crate::commit::RECORD,
            record::LADDER_FILE,
        ),
    }
    if let Some((from, to)) = &bookmark {
        info!("{LABEL}: {dry}the bookmark '{from}' is renamed '{to}', locally");
    }
    match (&f.opening, f.committed) {
        (Some(_), _) => info!(
            "{LABEL}: {dry}the opening is re-described '{}', its trailers kept",
            f.new_ends.opening
        ),
        (None, false) if c.work_side => {
            info!("{LABEL}: {dry}the opening is not committed yet, so no commit is re-described")
        }
        _ => {}
    }
    for p in f.partners.iter().filter(|p| p.desc.is_some()) {
        info!(
            "{LABEL}: {dry}the opening's agent partner {} is re-described '{}', its trailers \
             kept{}",
            p.chid,
            p.after,
            match p.pushed {
                true => ", and it is on the agent repo's main@origin",
                false => "",
            }
        );
    }
    // The pair's titles as this retitle leaves them. They differ when
    // one side is written alone, and `-s b` writes the other.
    if f.committed {
        let opening = match c.work_side {
            true => &f.new_ends.opening,
            false => &f.ends.opening,
        };
        for p in f.partners.iter().filter(|p| p.after != *opening) {
            warn!(
                "{LABEL}: {dry}the opening pair's titles differ: the work opening is \
                 '{opening}' and its agent partner {} is '{}'. `vc-x1 cycle retitle \"{new}\" -s \
                 b` gives both the one title",
                p.chid, p.after
            );
        }
    }
    if r.dry_run {
        return Ok(());
    }
    // The agent side is written first, as `cycle squash` writes it. If
    // a later write fails, the agent repo is restored.
    let snapshot = match (&c.agent, f.partners.iter().any(|p| p.desc.is_some())) {
        (Some(agent), true) => Some(crate::pair::Snapshot::take(agent)?),
        _ => None,
    };
    let written = (|| -> Result<(), Box<dyn std::error::Error>> {
        if let Some(agent) = &c.agent {
            for p in &f.partners {
                if let Some(desc) = &p.desc {
                    ctx.session(agent)?.describe(&p.chid, desc)?;
                }
            }
        }
        if let Some((cid, desc)) = &f.opening {
            ctx.session(work)?.describe(cid, desc)?;
        }
        if new_todo != todo {
            std::fs::write(&todo_path, &new_todo)
                .map_err(|e| format!("{LABEL}: {}: {e}", todo_path.display()))?;
        }
        if new_ladder != ladder {
            std::fs::write(&ladder_path, &new_ladder)
                .map_err(|e| format!("{LABEL}: {}: {e}", ladder_path.display()))?;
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
            snapshot.restore(LABEL, e.as_ref());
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
                    "{LABEL}: '{from}' stays on origin until deleted there, `vc-x1 bookmark \
                     delete {from}@origin --push`, a publish, and the next draft push sends '{to}'"
                );
            }
        }
    }
    if f.opening.is_some() && f.pushed {
        info!(
            "{LABEL}: the opening is pushed, so the next draft push is a forced one, `cycle push \
             --force`"
        );
    }
    if f.partners.iter().any(|p| p.desc.is_some() && p.pushed) {
        info!(
            "{LABEL}: the agent partner is on the agent repo's main@origin, so the next agent \
             push is a forced one, and vc-x1 asks before it makes that push"
        );
    }
    if bookmark.is_none() && f.committed && f.ends != f.new_ends {
        info!(
            "{LABEL}: the cycle's bookmarks keep the name '{}', and --rename-bookmark names them \
             for the new title",
            f.bookmark
        );
    }
    Ok(())
}

/// What a retitle rewrites beside the record's text, planned and
/// checked before anything is written.
struct Rewrite {
    /// The bookends as their headings read, and as they will. They are
    /// the same when the work repo is not written.
    ends: record::Bookends,
    new_ends: record::Bookends,
    /// Whether the opening is committed.
    committed: bool,
    /// The opening commit and its new description. `None` before the
    /// opening is committed, when `-s a` leaves it out, and when it
    /// carries the new title already.
    opening: Option<(String, String)>,
    /// Whether the opening is on `origin`, its rewrite a forced push.
    pushed: bool,
    /// The opening's agent partners, re-described or not.
    partners: Vec<Partner>,
    bookmark: String,
    /// The titles of the branch's commits, oldest first.
    commits: Vec<String>,
    current: Option<String>,
}

/// An agent partner of the opening, and what the retitle makes of it.
struct Partner {
    /// The agent commit's change id.
    chid: String,
    /// Its new description. `None` when the agent repo is not written,
    /// and when the partner carries the new title already.
    desc: Option<String>,
    /// The title the retitle leaves it with.
    after: String,
    /// Whether the agent repo's `main@origin` reaches it, so that its
    /// rewrite makes the next agent push a forced one.
    pushed: bool,
}

impl Rewrite {
    /// Whether the rewrite changes anything: a bookend's heading, the
    /// opening, or an agent partner.
    fn changes(&self) -> bool {
        self.ends != self.new_ends
            || self.opening.is_some()
            || self.partners.iter().any(|p| p.desc.is_some())
    }

    /// The title an agent partner is given under the cycle title `new`,
    /// in the opening's own form.
    fn partner_title(&self, new: &str) -> String {
        self.ends.retitled(new).opening
    }
}

/// Plan the rewrite: the bookends retitled, the opening re-described,
/// the title it was made under made the new one, and its agent partners
/// re-described with it.
///
/// - Refused when a remote bookmark other than the cycle's reaches the
///   branch. That history is published.
/// - The work repo's part is planned when `c.work_side` says so. `-s a`
///   keeps the bookends' headings and the work opening.
/// - The agent partners are read whenever there is an agent repo, and
///   re-described when `c.agent_side` says so.
fn plan(c: &RetitleCycle, todo: &str, new: &str) -> Result<Rewrite, Box<dyn std::error::Error>> {
    let r = &c.running;
    let work = r.work.as_path();
    let ends = record::bookends(todo).map_err(|e| format!("{LABEL}: {e}"))?;
    let new_ends = match c.work_side {
        true => ends.retitled(new),
        false => ends.clone(),
    };
    let bookmark = super::cycle_bookmark(r, LABEL)?;
    let branch = super::marks::revset(&bookmark);
    let cids = crate::jj::cids_of(work, &format!("({branch}) ~ @"))?;
    let mut opening = None;
    let mut partners = Vec::new();
    if let Some(cid) = cids.first() {
        let desc = crate::jj::desc_of(work, cid)?;
        if desc.lines().next().map(str::trim_end) != Some(ends.opening.as_str()) {
            return Err(format!(
                "{LABEL}: the branch's first commit is not the opening '{}', so there is no \
                 opening to re-describe",
                ends.opening
            )
            .into());
        }
        super::squash::refuse_published(work, &branch, &bookmark, LABEL)?;
        if c.work_side {
            let to = match ends.opening_made() {
                Some(made) => redescribed(&desc, made, new),
                None => pointed(&desc, new),
            };
            if to != desc {
                opening = Some((cid.clone(), to));
            }
        }
        if let Some(agent) = &c.agent {
            partners = plan_partners(
                agent,
                &desc,
                new,
                ends.opening_made().is_some(),
                c.agent_side,
            )?;
        }
    }
    let pushed = match &opening {
        Some((cid, _)) => crate::jj::matches(
            work,
            &format!("{cid} & ::remote_bookmarks(exact:\"{bookmark}\")"),
        )?,
        None => false,
    };
    let current = record::current_rung(work).map_err(|e| format!("{LABEL}: {e}"))?;
    let commits = super::branch_titles(work, &bookmark)?;
    Ok(Rewrite {
        ends,
        new_ends,
        committed: !cids.is_empty(),
        opening,
        pushed,
        partners,
        bookmark,
        commits,
        current,
    })
}

/// Plan the opening's agent partners: each agent commit that the
/// opening's `ochid:` names and whose title is an opening's, or with no
/// suffix on the opening, `suffixed` false, the opening's own. vc-x1
/// re-describes a partner as it re-describes the opening: the title the
/// partner carries becomes `new`, and its trailers are kept.
///
/// - With `write` false no partner is re-described. Each is still
///   listed, so the caller sees a pair whose titles differ.
/// - An agent commit with another title is no partner. It is an agent
///   commit that covers several work commits, and it keeps its title.
/// - A partner that `main@origin` reaches is planned too, and marked.
///   The push that follows is the one that asks.
/// - An agent commit that is named and not found is refused when the
///   agent repo is written, and passed over when it is only read.
fn plan_partners(
    agent: &Path,
    opening_desc: &str,
    new: &str,
    suffixed: bool,
    write: bool,
) -> Result<Vec<Partner>, Box<dyn std::error::Error>> {
    let opening_title = opening_desc.lines().next().map(str::trim_end);
    let mut partners = Vec::new();
    for id in crate::desc_helpers::extract_ochids(opening_desc) {
        let Some(chid) = crate::jj::one_chid(agent, &id)? else {
            if !write {
                continue;
            }
            return Err(format!(
                "{LABEL}: the agent commit '{id}' the opening names is not in {}: -s w writes \
                 the work repo alone",
                agent.display()
            )
            .into());
        };
        let desc = crate::jj::desc_of(agent, &chid)?;
        let title = desc.lines().next().map(str::trim_end);
        let Some(title) = title else {
            continue;
        };
        let stem = match suffixed {
            true => record::opening_stem(title).filter(|stem| !stem.is_empty()),
            false => None,
        };
        let to = match stem {
            Some(stem) => redescribed(&desc, stem, new),
            None if !suffixed && Some(title) == opening_title => pointed(&desc, new),
            None => continue,
        };
        let pushed = crate::jj::matches(
            agent,
            &format!("{chid} & ::remote_bookmarks(exact:\"main\", exact:\"origin\")"),
        )?;
        partners.push(match write {
            true => Partner {
                chid,
                after: to.lines().next().unwrap_or_default().trim_end().to_string(), // OK: `to` has the title `desc` had
                desc: (to != desc).then_some(to),
                pushed,
            },
            false => Partner {
                chid,
                after: title.to_string(),
                desc: None,
                pushed,
            },
        });
    }
    Ok(partners)
}

/// Whether the cycle is unopened: its bookmark made, by `cycle plan
/// start` on the working copy, and no commit of its branch but `@`, so
/// nothing committed or published carries its title.
fn unopened(r: &Running) -> Result<bool, Box<dyn std::error::Error>> {
    let work = r.work.as_path();
    let Ok(bookmark) = super::cycle_bookmark(r, LABEL) else {
        return Ok(false);
    };
    let branch = super::marks::revset(&bookmark);
    Ok(crate::jj::cids_of(work, &format!("({branch}) ~ @"))?.is_empty())
}

/// The description `desc` of an opening with no suffix, whose title is
/// its own and kept: the cycle title its record pointer gives, a
/// `### ` line, made `new` in every line below the first.
fn pointed(desc: &str, new: &str) -> String {
    let made = desc.lines().find_map(|l| l.strip_prefix("### "));
    match (made.map(str::trim_end), desc.split_once('\n')) {
        (Some(made), Some((title, rest))) if !made.is_empty() => {
            format!("{title}\n{}", redescribed(rest, made, new))
        }
        _ => desc.to_string(),
    }
}

/// The description `desc` with the title `old` made `new` in every line
/// but its trailers, which name the partner and are kept.
fn redescribed(desc: &str, old: &str, new: &str) -> String {
    let mut out = String::with_capacity(desc.len());
    for line in desc.split_inclusive('\n') {
        let trailer = ["orepo:", "ochid:"].iter().any(|t| line.starts_with(t));
        match trailer {
            true => out.push_str(line),
            false => out.push_str(&line.replace(old, new)),
        }
    }
    out
}
