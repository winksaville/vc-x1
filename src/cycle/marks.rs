//! A cycle's two bookmarks, and the commits they bound.
//!
//! - CBM, the current bookmark, is the cycle's bookmark, `<name>`. It
//!   moves to each commit the cycle makes, and ends on the closing.
//! - OBM, the opening bookmark, is `<name>.opening`. It stays on the
//!   opening. The name takes a `.`, since git holds no ref `a/b` beside
//!   a ref `a`, and a title's slug has none, so an OBM is no cycle's CBM.
//! - The cycle's commits are `OBM::CBM`, both ends included. No other
//!   bookmark is read, so work set aside on a side branch, with a
//!   bookmark or without, changes nothing.
//! - The cycle in hand is the pair whose commits hold the work `@`, or
//!   else `@-`, [`find`]. No title and no nearby bookmark is searched.

use std::path::Path;

use crate::jj;
use crate::logging::VC;

/// What an OBM's name adds to its CBM's.
const OPENING: &str = ".opening";

/// The OBM's name for the cycle whose CBM is `cbm`.
pub(crate) fn obm(cbm: &str) -> String {
    format!("{cbm}{OPENING}")
}

/// Whether `name` is an OBM's.
fn is_obm(name: &str) -> bool {
    name.ends_with(OPENING)
}

/// The revset of the bookmark `name`, empty when there is none.
fn at(name: &str) -> String {
    format!("bookmarks(exact:\"{name}\")")
}

/// The revset of the cycle's opening, where the OBM of `cbm` is.
pub(crate) fn opening(cbm: &str) -> String {
    at(&obm(cbm))
}

/// The revset of the cycle's commits, `OBM::CBM`.
pub(crate) fn revset(cbm: &str) -> String {
    format!("({}::{})", at(&obm(cbm)), at(cbm))
}

/// Whether the plan of the cycle on `cbm` is the work `@`: both its
/// bookmarks are on `@`. That alone decides it, and no text is read. The
/// commit of the plan puts a new `@` above it, and `jj edit` may bring
/// `@` back, and then the plan is the work `@` again.
pub(crate) fn plan_is_work(work: &Path, cbm: &str) -> Result<bool, Box<dyn std::error::Error>> {
    jj::matches(work, &format!("@ & {} & {}", at(&obm(cbm)), at(cbm)))
}

/// Refuse a plan that is the work `@` and names an agent partner. Its pair
/// is made, and a commit of it would make a second agent commit.
pub(crate) fn refuse_paired(
    work: &Path,
    cbm: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if !plan_is_work(work, cbm)? {
        return Ok(());
    }
    let ochids = crate::desc_helpers::extract_ochids(&jj::desc_of(work, "@")?);
    let Some(ochid) = ochids.first() else {
        return Ok(());
    };
    Err(format!(
        "{label}: the work @ is the cycle's opening, and it has its agent partner already, \
         '{}': `jj new` puts a new @ above it",
        crate::desc_helpers::extract_bare_id(ochid)
    )
    .into())
}

/// The local bookmarks at `revset`, the OBMs left out: one marks where a
/// cycle opened, and is never the bookmark a commit advances, a Land
/// lands, or a cycle landed on.
pub(crate) fn others_at(
    work: &Path,
    revset: &str,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let mut names = jj::local_bookmarks_at(work, revset)?;
    names.retain(|n| !is_obm(n));
    Ok(names)
}

/// The CBMs of `work`'s pairs, each a bookmark whose OBM is there too.
pub(crate) fn cbms(work: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let all = jj::local_bookmarks_at(work, "bookmarks()")?;
    Ok(all
        .iter()
        .filter(|n| all.contains(&obm(n)))
        .cloned()
        .collect())
}

/// The CBM of the cycle in hand: the pair whose commits hold the work
/// `@`, a plan that is still `@`, or else `@-`, a cycle's last commit.
/// `None` when no pair does, and refused, naming them, when several do.
pub(crate) fn find(work: &Path, label: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let pairs = cbms(work)?;
    for at in ["@", "@-"] {
        let mut held = Vec::new();
        for cbm in &pairs {
            if jj::matches(work, &format!("{} & {at}", revset(cbm)))? {
                held.push(cbm.clone());
            }
        }
        match held.len() {
            0 => {}
            1 => return Ok(held.pop()),
            _ => {
                return Err(format!(
                    "{label}: the work {at} is in several cycles, those of {}, so which is meant \
                     is not known: name it, --bookmark <NAME>",
                    held.join(", ")
                )
                .into());
            }
        }
    }
    Ok(None)
}

/// The refusal when no pair holds the work `@` or `@-` and the user named
/// none, so what to land is not known.
pub(crate) fn no_cycle(label: &str) -> String {
    format!(
        "{label}: no cycle's two bookmarks, '<name>' and '<name>.opening', hold the work @ or @-, \
         so what to land is not known: name it, --bookmark <NAME>"
    )
}

/// The CBM on the commit `tip`, `None` when no pair's is there or
/// several are.
pub(crate) fn cbm_on(work: &Path, tip: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let on = jj::local_bookmarks_at(work, tip)?;
    let mut found = cbms(work)?;
    found.retain(|c| on.contains(c));
    Ok(match found.len() {
        1 => found.pop(),
        _ => None,
    })
}

/// Refuse a cycle its two bookmarks do not bound: no OBM, an OBM that is
/// no ancestor of the CBM, or one `trunk()` reaches, as when `jj abandon
/// --retain-bookmarks` of the opening moved it to the parent. The CBM is there, its caller
/// having found it.
pub(crate) fn check(work: &Path, cbm: &str, label: &str) -> Result<(), Box<dyn std::error::Error>> {
    let name = obm(cbm);
    if !jj::local_bookmark_exists(work, &name)? {
        return Err(format!(
            "{label}: the cycle on '{cbm}' has no bookmark '{name}', which marks its opening, so \
             its commits are not known: `{VC} bookmark create {name} {}` makes it, on the opening",
            likely_opening(work, cbm)?
        )
        .into());
    }
    if !jj::matches(work, &format!("{} & ::{}", at(&name), at(cbm)))? {
        return Err(format!(
            "{label}: '{name}', which marks the cycle's opening, is at {}, no ancestor of '{cbm}' \
             at {}: `{VC} bookmark move` puts the one that is wrong right",
            jj::cid_short_of(work, &at(&name))?,
            jj::cid_short_of(work, &at(cbm))?
        )
        .into());
    }
    match jj::trunk_of(work)? {
        Some(trunk) => refuse_reached(work, cbm, &trunk, "trunk()", label),
        None => Ok(()),
    }
}

/// Refuse a target that is one of the cycle's own two bookmarks. A target
/// is what the cycle lands on, so it is never a part of the cycle.
pub(crate) fn refuse_own(
    cbm: &str,
    target: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let what = match target {
        t if t == obm(cbm) => "marks this cycle's own opening",
        t if t == cbm => "is this cycle's own bookmark",
        _ => return Ok(()),
    };
    Err(format!(
        "{label}: '{target}' {what}, so it is no target: a target is the bookmark the cycle lands \
         on, `main` for one"
    )
    .into())
}

/// Refuse an OBM the revset `target`, named `what`, reaches: the commit
/// it marks is the target's, and no opening of a cycle not landed.
pub(crate) fn refuse_reached(
    work: &Path,
    cbm: &str,
    target: &str,
    what: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let name = obm(cbm);
    if jj::matches(work, &format!("{} & ::({target})", at(&name)))? {
        return Err(format!(
            "{label}: '{name}', which marks the cycle's opening, is at {}, a commit '{what}' \
             holds already: `{VC} bookmark move {name} <OPENING>` puts it on the opening",
            jj::cid_short_of(work, &at(&name))?
        )
        .into());
    }
    Ok(())
}

/// Refuse a CBM that is on neither the work `@` nor `@-`, before a commit
/// is made: a commit made by hand above it would be left out of the
/// cycle, and one made elsewhere would be no part of it.
pub(crate) fn refuse_off(
    work: &Path,
    cbm: &str,
    label: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    if jj::matches(work, &format!("{} & (@ | @-)", at(cbm)))? {
        return Ok(());
    }
    let way = match jj::matches(work, &format!("{} & ::@-", at(cbm)))? {
        true => format!(
            "a commit above it is not the cycle's until `{VC} bookmark move {cbm} @-` moves the \
             bookmark to it"
        ),
        false => format!("`jj new {cbm}` puts @ on the cycle's last commit"),
    };
    Err(format!("{label}: the cycle's bookmark '{cbm}' is not on the work @ or @-: {way}").into())
}

/// The short change id of the commit most likely the opening, for a
/// message to name: the first of the branch above `trunk()`. A
/// placeholder when that is no one commit, or there is no trunk.
fn likely_opening(work: &Path, cbm: &str) -> Result<String, Box<dyn std::error::Error>> {
    if let Some(trunk) = jj::trunk_of(work)?
        && let [one] = jj::cids_of(work, &format!("roots({trunk}..{})", at(cbm)))?.as_slice()
    {
        return jj::chid_of(work, one);
    }
    Ok("<OPENING>".to_string())
}
