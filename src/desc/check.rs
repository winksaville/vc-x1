//! The `desc check` subcommand: scan a revision range and check
//! each commit's `ochid:` trailer against the cross-referenced
//! repo: flagging missing, malformed, or dangling links.
//!
//! Read-only diagnostic, which exits non-zero if any commit has issues.
//! The bot's "did the ochid wiring stay consistent?" check.
//!
//! The first command under the scope rule: `-s`, `b` in a dual
//! workspace by default, says whose commits are checked, `w`, `a`, or `b` for both
//! directions, one table per side under its label, and `-R` is
//! optional and says where. `-s p` is refused, since a plain repo
//! has no other repo to check against.

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::Args;
use jj_lib::backend::CommitId;
use jj_lib::object_id::ObjectId;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::revset::RevsetResolutionError;
use jj_lib::workspace::Workspace;

use log::{debug, info};

use crate::bookmark::BOOKMARK_SCOPE_DEFAULT;
use crate::common;
use crate::context::Context;
use crate::desc_helpers::{
    DEFAULT_ID_LEN, OchidForms, OchidIssues, TitleMatch, Trailers, extract_bare_id, extract_ochids,
    find_matching_commit, is_change_id_form, ochid_forms_for, repo_url_for, validate_ochid,
};
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::SubcommandRunner;

use super::{line, sides};

#[derive(Args, Debug)]
pub struct DescCheckArgs {
    /// The commits to scan, a jj revset, as `jj log -r` takes it
    /// [default: `::@-`, the commits below the work `@`]
    #[arg(
        short,
        long,
        value_name = "REVSET",
        long_help = concat!(
            "The commits to scan, a jj revset, as `jj log -r` takes it \
             [default: `::@-`, the commits below the work `@`]\n\n\
             The language, with examples: ", env!("VC_X1_REFERENCE_BASE"), "/blob/HEAD/notes/revsets.md"),
    )]
    pub revision: Option<String>,

    /// The most commits to scan, the revset's first, the newest
    /// [default: 1, and with -r all of them]
    #[arg(short = 'n', long = "commits", value_name = "COMMITS")]
    pub limit: Option<usize>,

    /// Where: a path in the workspace, its root or either repo
    /// [default: the current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Whose commits are checked: `w|work`, `a|agent`, or
    /// `b|both`, each side against the other. `p|por` is refused,
    /// a plain repo having no other repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "agent", "both"]),
        help = format!("Whose commits are checked: `w|work`, `a|agent`, or `b|both` {BOOKMARK_SCOPE_DEFAULT}"),
        long_help = format!(
            "Whose commits are checked: `w|work`, `a|agent`, or `b|both`, each side against the \
             other. `p|por` is refused, a plain repo having no other repo {BOOKMARK_SCOPE_DEFAULT}"
        )
    )]
    pub scope: Option<RepoScope>,

    /// Path to the other repo, with `-s w` or `-s a` [default: the workspace's
    /// other side]
    #[arg(long = "other-repo", value_name = "PATH")]
    pub other_repo: Option<PathBuf>,

    /// Expected changeID length
    #[arg(long = "id-len", default_value_t = DEFAULT_ID_LEN)]
    pub id_len: usize,
}

/// Inputs to the desc check op, flat, owned, clap-free.
///
/// Mirrors `DescCheckArgs`: `--revision` / `--commits`
/// (`revision` / `limit`), `--other-repo`, `--id-len`, and `-s`
/// with `-R` resolved into `repos`, each side's label and path in
/// scope order.
#[derive(Debug)]
pub struct DescCheckParams {
    pub revision: String,
    pub limit: Option<usize>,
    pub repos: Vec<(String, PathBuf)>,
    pub other_repo: Option<PathBuf>,
    pub id_len: usize,
}

impl TryFrom<&DescCheckArgs> for DescCheckParams {
    type Error = String;

    /// Resolve `-s` and `-R` into the sides to check, labeled by
    /// their keywords, and copy the rest over. `-s p` is refused
    /// here, before anything is read.
    fn try_from(a: &DescCheckArgs) -> Result<Self, String> {
        let repos = sides(
            a.scope.as_ref(),
            a.repo.as_deref(),
            a.other_repo.is_some(),
            "desc check",
        )?;
        let (revision, limit) = common::scan_range(a.revision.as_deref(), a.limit);
        Ok(Self {
            revision,
            limit,
            repos,
            other_repo: a.other_repo.clone(),
            id_len: a.id_len,
        })
    }
}

/// Status of a single commit's ochid validation.
enum CommitStatus {
    Ok(Vec<String>),
    Lost(Vec<String>),  // an ochid marked "lost" (unrecoverable), the others valid
    None_,              // each ochid marked "none" (no counterpart)
    NeedsFixed(String), // summary of issues
    MissingNoTitle,     // no ochid, no title to match on
    MissingNoMatch,     // no ochid, no title match in other repo
    MissingAmbiguous(usize), // no ochid, multiple title matches
    MissingWithMatch(String), // no ochid, unique title match found
}

impl SubcommandRunner for DescCheckArgs {
    type Params = DescCheckParams;

    /// Delegate to the `TryFrom<&DescCheckArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        DescCheckParams::try_from(self)
    }

    /// Run the existing `desc_check` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        desc_check(ctx, params)
    }
}

/// Run the `desc check` subcommand: for each scoped side, scan
/// the resolved revision range and report each commit's ochid status
/// against the other repo, under the side's label when there is
/// more than one. Errors if any commit on any side has issues.
///
/// `ctx` is unused today (desc check reads `.vc-config.toml`,
/// not the user config, and doesn't touch the `--log` path), and it's
/// present for the uniform subcommand-layer signature.
pub fn desc_check(
    _ctx: &Context,
    params: &DescCheckParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("desc check: enter");
    let labeled = params.repos.len() > 1;
    let mut issues_total = 0;
    for (label, repo) in &params.repos {
        if labeled {
            info!("{label} ({}):", repo.display());
        }
        issues_total += validate_side(params, repo)?;
        if labeled {
            info!("");
        }
    }
    if issues_total > 0 {
        debug!("desc check: exit with issues");
        Err(format!("{issues_total} commit(s) have issues").into())
    } else {
        debug!("desc check: exit");
        Ok(())
    }
}

/// What [`link_findings`] found: what is wrong, and what is only worth
/// saying.
#[derive(Debug, Default)]
struct LinkFindings {
    wrong: Vec<String>,
    notes: Vec<String>,
}

/// The other repo as a run checks against it, read once for every commit
/// of a side. Nothing is snapshotted, so a check writes nothing to it.
struct Other {
    workspace: Workspace,
    repo: Arc<ReadonlyRepo>,
    /// The forms an `ochid:` naming it may take.
    forms: OchidForms,
    /// What an `orepo:` naming it says, `None` when it has no `origin`.
    url: Option<String>,
    /// The URLs it had before a rename, which the work config records.
    formers: Vec<String>,
    /// Its commits that are pushed, and its `@`, the pending partner,
    /// both empty unless it is the agent-repo, the only side asked.
    pushed: HashSet<CommitId>,
    at: Option<CommitId>,
}

impl Other {
    /// Read the repo at `path`, the agent-repo when `work_side`, the side
    /// that is checked against it.
    fn load(path: &Path, work_side: bool) -> Result<Self, Box<dyn std::error::Error>> {
        let (workspace, repo) = common::load_repo(path)?;
        let formers = match common::find_workspace_root_from(path) {
            Some(root) => common::configured_formers(&root, work_side)?,
            None => Vec::new(),
        };
        let (pushed, at) = match work_side {
            true => (
                common::resolve_revset(&workspace, &repo, "::remote_bookmarks()")?
                    .into_iter()
                    .collect(),
                common::working_copy_id(&workspace, &repo),
            ),
            false => (HashSet::new(), None),
        };
        Ok(Self {
            forms: ochid_forms_for(path)?,
            url: repo_url_for(path)?,
            formers,
            pushed,
            at,
            workspace,
            repo,
        })
    }

    /// The one commit that `id` names, `None` when it names none, or
    /// several, an ambiguous prefix or a divergent change.
    fn one(&self, id: &str) -> Result<Option<CommitId>, Box<dyn std::error::Error>> {
        match common::resolve_revset(&self.workspace, &self.repo, id) {
            Ok(ids) => Ok(match ids.as_slice() {
                [one] => Some(one.clone()),
                _ => None,
            }),
            Err(e) if e.downcast_ref::<RevsetResolutionError>().is_some() => Ok(None),
            Err(e) => Err(e),
        }
    }
}

/// Check a commit's `orepo:` link, offline, from the other repo and what
/// it knows of its remote. Having none is not wrong, an older or
/// `--no-url-trailer` commit having none, and an older commit's `ocid:`
/// and `pcid:` are not checked, since they name SHAs a squash or a
/// squash-push may change, its `ochid:` being the link. A wrong link is
/// repaired by `vc trailers --update`.
///
/// - `orepo:` names the other repo's `origin`, or a former URL the
///   work config records for it, a rename's, which is a note.
/// - On a work commit, agent partners that are not pushed are one note,
///   naming the one or counting several.
fn link_findings(
    other: &Other,
    desc: &str,
    work_side: bool,
) -> Result<LinkFindings, Box<dyn std::error::Error>> {
    let mut found = LinkFindings::default();
    let trailers = Trailers::of(desc);
    if let Some(orepo) = &trailers.orepo
        && let Some(want) = &other.url
        && orepo != want
    {
        // A URL the other repo had before a rename is a former name,
        // recorded in the work config, and the link stands.
        let former = other.formers.contains(orepo);
        if former {
            found
                .notes
                .push(format!("orepo: names {orepo}, a former name of {want}"));
        } else {
            found
                .wrong
                .push(format!("orepo: names {orepo}, not {want}"));
        }
    }
    if work_side {
        let mut unpushed = Vec::new();
        for ochid in &trailers.ochids {
            let partner = extract_bare_id(ochid);
            if is_change_id_form(partner)
                && let Some(commit) = other.one(partner)?
                && other.at.as_ref() != Some(&commit)
                && !other.pushed.contains(&commit)
                && !unpushed.contains(&partner)
            {
                unpushed.push(partner);
            }
        }
        match unpushed.as_slice() {
            [] => {}
            [one] => found
                .notes
                .push(format!("agent commit {one} is not pushed")),
            more => found
                .notes
                .push(format!("{} agent commits are not pushed", more.len())),
        }
    }
    Ok(found)
}

/// Whether the one thing wrong with an `ochid:` is its length, an older
/// 8 or 32 character change id naming exactly one commit in `other`, which
/// is a note rather than an issue, the agent-repo's history never being
/// rewritten to the 12.
fn is_older_id(issues: &OchidIssues, other: &Other) -> Result<bool, Box<dyn std::error::Error>> {
    Ok(issues.wrong_prefix.is_none()
        && !issues.not_found
        && issues.wrong_length.is_some()
        && is_change_id_form(&issues.bare_id)
        && other.one(&issues.bare_id)?.is_some())
}

/// A commit's notes as the end of its line, `  [note: ...]`, and nothing
/// when it has none.
fn bracketed(notes: &[String]) -> String {
    match notes.is_empty() {
        true => String::new(),
        false => format!("  [note: {}]", notes.join("; ")),
    }
}

/// Scan one side's revision range against its other repo and print
/// the table, returning how many commits have issues. A side with
/// no other repo, a single-repo workspace, prints a notice and
/// counts nothing.
fn validate_side(
    params: &DescCheckParams,
    repo_path: &Path,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (workspace, repo) = common::load_repo(repo_path)?;

    // Resolve other repo: --other-repo flag, or side-aware
    // resolution from the workspace config (the work repo pairs
    // with the bot repo and vice versa). A single-repo / POR
    // workspace has no bot side: nothing to validate against, so
    // the command no-ops instead of erroring (por equalization,
    // topology from the workspace config, not a flag).
    let other_repo_path = match &params.other_repo {
        Some(p) => p.clone(),
        None => match common::other_repo_path(repo_path)? {
            Some(p) => p,
            None => {
                info!("desc check: single-repo workspace (no bot side), nothing to validate");
                return Ok(0);
            }
        },
    };

    let work_side = !common::is_bot_dir(repo_path);
    let other = Other::load(&other_repo_path, work_side)?;

    let ids = common::revset_ids(&workspace, &repo, &params.revision, params.limit)?;
    // An empty revset is an answer, not a fault: `main..@-` is empty in
    // a repo whose `main` is at `@-`, as the agent-repo's is. A name jj
    // cannot resolve was refused above, by jj.
    if ids.is_empty() {
        info!(
            "desc check: the revset '{}' has no commits, nothing to validate",
            params.revision
        );
        return Ok(0);
    }

    let root_id = repo.store().root_commit_id().clone();
    let mut valid = 0;
    let mut lost = 0;
    let mut none = 0;
    let mut issues_count = 0;
    let mut missing = 0;
    let mut work = 0;
    let wc = common::working_copy_id(&workspace, &repo);

    let col_header = line("STAT", "CHID", "OCHID", "TITLE", "");
    info!("{col_header}");

    for commit_id in &ids {
        if *commit_id == root_id {
            continue;
        }
        let commit = repo.store().get_commit(commit_id)?;
        let desc = commit.description();
        let change_hex = jj_lib::hex_util::encode_reverse_hex(commit.change_id().as_bytes());
        let change_short = &change_hex[..change_hex.len().min(12)];
        let first_line = desc.lines().next().unwrap_or(""); // OK: obvious
        let display_title = if first_line.is_empty() {
            "(no description set)"
        } else {
            first_line
        };

        let ochids = common::ochid_column(desc);
        let say = |stat: &str, end: &str| {
            info!("{}", line(stat, change_short, &ochids, display_title, end));
        };

        let values = extract_ochids(desc);

        if values.is_empty() && wc.as_ref() == Some(commit_id) {
            work += 1;
            say("@", "  [the working copy, no trailer yet]");
            continue;
        }

        let status = if !values.is_empty() {
            // Every `ochid:`, whatever the last one is, since a Land's agent
            // commit has several and one of them may be `lost`.
            let named: Vec<&String> = values
                .iter()
                .filter(|value| !matches!(extract_bare_id(value), "lost" | "none"))
                .collect();
            let lost = values.iter().any(|value| extract_bare_id(value) == "lost");
            let mut wrong = Vec::new();
            let mut notes = Vec::new();
            for value in &named {
                let issues = validate_ochid(
                    value,
                    &other.forms,
                    params.id_len,
                    &other.workspace,
                    &other.repo,
                );
                if is_older_id(&issues, &other)? {
                    notes.push(format!(
                        "ochid: {value} is an older {}-character id, naming one commit",
                        issues.bare_id.len()
                    ));
                } else if issues.any() {
                    wrong.push(issues.summary());
                }
            }
            if !named.is_empty() {
                let links = link_findings(&other, desc, work_side)?;
                wrong.extend(links.wrong);
                wrong.dedup();
                notes.extend(links.notes);
            }
            if !wrong.is_empty() {
                CommitStatus::NeedsFixed(wrong.join("; "))
            } else if lost {
                CommitStatus::Lost(notes)
            } else if named.is_empty() {
                CommitStatus::None_
            } else {
                CommitStatus::Ok(notes)
            }
        } else {
            match find_matching_commit(&commit, &other.workspace, &other.repo)? {
                TitleMatch::NoTitle => CommitStatus::MissingNoTitle,
                TitleMatch::One(id) => {
                    let short_id = &id[..id.len().min(params.id_len)];
                    CommitStatus::MissingWithMatch(short_id.to_string())
                }
                TitleMatch::Ambiguous(n) => CommitStatus::MissingAmbiguous(n),
                TitleMatch::None => CommitStatus::MissingNoMatch,
            }
        };

        match status {
            CommitStatus::Ok(notes) => {
                valid += 1;
                say("ok", &bracketed(&notes));
            }
            CommitStatus::Lost(notes) => {
                lost += 1;
                say("lost", &bracketed(&notes));
            }
            CommitStatus::None_ => {
                none += 1;
                say("none", "");
            }
            CommitStatus::NeedsFixed(summary) => {
                issues_count += 1;
                say("err", &format!("  [{summary}]"));
            }
            CommitStatus::MissingWithMatch(ochid) => {
                missing += 1;
                say("miss", &format!("  [match: {ochid}]"));
            }
            CommitStatus::MissingNoTitle => {
                missing += 1;
                say("miss", "");
            }
            CommitStatus::MissingAmbiguous(n) => {
                missing += 1;
                say("miss", &format!("  [{n} title matches, ambiguous]"));
            }
            CommitStatus::MissingNoMatch => {
                missing += 1;
                say("miss", "  [no matching title in other repo]");
            }
        }
    }

    // What is listed, so not jj's root commit, which has no description.
    let total = valid + lost + none + issues_count + missing + work;
    if total > 10 {
        info!("{col_header}");
    }
    info!("");
    info!(
        "{valid} valid, {lost} lost, {none} none, {issues_count} issues, {missing} missing{} \
         (of {total} total)",
        if work > 0 { ", 1 working copy" } else { "" }
    );
    Ok(issues_count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::options_flags::scope::{Scope, Side};
    use crate::test_helpers::{Fixture, FixturePor, chid, git_ok, jj_ok};
    use crate::{Cli, Commands};
    use clap::Parser;
    use std::fs;

    fn parse(args: &[&str]) -> Result<DescCheckArgs, String> {
        match Cli::try_parse_from(args) {
            Ok(Cli {
                command:
                    Some(Commands::Desc(crate::desc::DescArgs {
                        command: crate::desc::DescCommand::Check(a),
                    })),
                ..
            }) => Ok(a),
            Ok(_) => panic!("expected desc check"),
            Err(e) => Err(e.to_string()),
        }
    }

    /// `-s` is optional, and `-s p` is refused at params time with
    /// the reason: a plain repo has nothing to check against.
    #[test]
    fn scope_is_optional_and_por_is_refused() {
        let a = parse(&["vc", "desc", "check"]).expect("-s is optional");
        assert!(a.scope.is_none());
        let fx = FixturePor::new("vdesc-por-refused");
        let mut a = parse(&["vc", "desc", "check", "-s", "p"]).expect("parses");
        a.repo = Some(fx.work.clone());
        let err = DescCheckParams::try_from(&a).unwrap_err();
        assert!(err.starts_with("-s p:"), "{err}");
        assert!(err.contains("`-s w|a|b`"), "{err}");
    }

    /// With no `-r` the newest commit below `@` is scanned, `-n` more of
    /// them, and with `-r` all of the revset.
    #[test]
    fn the_scan_starts_at_the_newest_commit() {
        let fx = Fixture::new("vdesc-range");
        let range = |args: &[&str]| {
            let mut a = parse(&[&["vc", "desc", "check"], args].concat()).expect("parses");
            a.repo = Some(fx.work.clone());
            let p = DescCheckParams::try_from(&a).expect("params");
            (p.revision, p.limit)
        };
        assert_eq!(range(&[]), ("::@-".to_string(), Some(1)));
        assert_eq!(range(&["-n", "10"]), ("::@-".to_string(), Some(10)));
        assert_eq!(range(&["-r", "::@"]), ("::@".to_string(), None));
        assert_eq!(range(&["-r", "x", "-n", "3"]), ("x".to_string(), Some(3)));
    }

    /// `-s b` from either repo is both sides in work-then-agent
    /// order, labeled by their keywords, and `-s a` the agent side
    /// alone. A fresh workspace's commits pass in both directions.
    #[test]
    fn both_sides_are_labeled_and_a_fresh_workspace_passes() {
        let fx = Fixture::new("vdesc-both");
        let ctx = Context::load().expect("load user config");
        let mut a = parse(&["vc", "desc", "check", "-r", "@-", "-s", "b"]).expect("parses");
        a.repo = Some(fx.bot.clone());
        let params = DescCheckParams::try_from(&a).expect("params");
        let labels: Vec<&str> = params.repos.iter().map(|(l, _)| l.as_str()).collect();
        assert_eq!(labels, ["work", "agent"]);
        assert_eq!(params.repos[1].1, fx.bot.canonicalize().expect("canonical"));
        desc_check(&ctx, &params).expect("a fresh workspace's trailers are valid");

        a.scope = Some(RepoScope::Sides(Scope(vec![Side::Bot])));
        let params = DescCheckParams::try_from(&a).expect("params");
        assert_eq!(params.repos.len(), 1);
        assert_eq!(params.repos[0].0, "agent");
    }

    /// What [`link_findings`] finds in `desc`, the agent-repo read anew.
    fn findings(fx: &Fixture, desc: &str, work_side: bool) -> LinkFindings {
        let other = Other::load(&fx.bot, work_side).expect("loaded");
        link_findings(&other, desc, work_side).expect("checked")
    }

    /// Check the links of a work commit described with `trailers` below a
    /// title and return what is wrong with them.
    fn links(fx: &Fixture, trailers: &str) -> Vec<String> {
        let desc = format!("feat: x\n\n{trailers}\n");
        findings(fx, &desc, true).wrong
    }

    /// `orepo:` is checked against the other repo's `origin`, and an older
    /// commit's `ocid:` and `pcid:` are not checked at all, whatever SHAs
    /// they name, the `ochid:` being the link.
    #[test]
    fn links_are_checked_against_the_repos() {
        let fx = Fixture::new("vdesc-links");
        let agent = crate::desc_helpers::repo_url_for(&fx.bot)
            .expect("url")
            .expect("url");
        let at = chid(&fx.bot, "@");

        let good = [
            format!("orepo: {agent}\nochid: {at}"),
            format!("ochid: {at}"),
            format!("ochid: {at}\nocid: {agent}/commit/xxxx\npcid: https://h/o/x/commit/1234"),
            format!("ochid: {at}\nocid: nonsense"),
        ];
        for trailers in &good {
            assert_eq!(links(&fx, trailers), Vec::<String>::new(), "{trailers}");
        }

        let wrong = links(&fx, &format!("orepo: https://h/o/x\nochid: {at}"));
        assert!(
            wrong.iter().any(|w| w.contains("names https://h/o/x")),
            "{wrong:?}"
        );
    }

    /// An `orepo:` naming a URL the work config records as the agent
    /// repo's former name, a rename's, is a note, not a wrong link.
    #[test]
    fn a_former_name_is_a_note() {
        let fx = Fixture::new("vdesc-former");
        let at = chid(&fx.bot, "@");
        let old = "https://github.com/o/old.agent-session";
        let desc = format!("feat: x\n\norepo: {old}\nochid: {at}\n");
        assert_eq!(links(&fx, &format!("orepo: {old}\nochid: {at}")).len(), 1);
        crate::repo::rename::append_config_list(&fx.work, "remote.agent-former", old)
            .expect("recorded");
        let found = findings(&fx, &desc, true);
        assert_eq!(found.wrong, Vec::<String>::new());
        assert!(
            found.notes.iter().any(|n| n.contains("a former name")),
            "{:?}",
            found.notes
        );
    }

    /// An agent commit not yet on a remote is a note, nothing being wrong,
    /// and the agent side, whose partners are work commits, gets none.
    #[test]
    fn an_unpushed_agent_commit_is_a_note() {
        let fx = Fixture::new("vdesc-note");
        fs::write(fx.bot.join("journal.jsonl"), "{}\n").expect("write");
        jj_ok(&fx.bot, &["commit", "-m", "journal"]);
        let agent = crate::desc_helpers::repo_url_for(&fx.bot)
            .expect("url")
            .expect("url");
        let made = chid(&fx.bot, "@-");
        let desc = format!("feat: x\n\norepo: {agent}\nochid: {made}");
        let found = findings(&fx, &desc, true);
        assert_eq!(found.wrong, Vec::<String>::new());
        assert_eq!(
            bracketed(&found.notes),
            format!("  [note: agent commit {made} is not pushed]")
        );
        assert_eq!(bracketed(&[]), "");

        // A squashed cycle's commit has several, and they are counted.
        fs::write(fx.bot.join("journal.jsonl"), "{}\n{}\n").expect("write");
        jj_ok(&fx.bot, &["commit", "-m", "more journal"]);
        let several = format!("{desc}\nochid: {}", chid(&fx.bot, "@-"));
        let found = findings(&fx, &several, true);
        assert_eq!(found.notes, ["2 agent commits are not pushed"]);

        let agent_side = findings(&fx, &desc, false);
        assert_eq!(agent_side.notes, Vec::<String>::new());
    }

    /// The columns line up, whatever a commit links to, and the link's
    /// text is the one that `list` has.
    #[test]
    fn the_links_have_a_column() {
        let two = "feat: x\n\nochid: qqqqqqqqqqqq\nochid: pppppppppppp\n";
        let ochids = common::ochid_column(two);
        assert_eq!(ochids, "pppppppppppp +1");
        assert_eq!(common::ochid_column("feat: x\n"), "");
        let lines = [
            line("STAT", "CHID", "OCHID", "TITLE", ""),
            line("ok", "zzzzzzzzzzzz", &ochids, "feat: x", "  [note: n]"),
            line("miss", "yyyyyyyyyyyy", "", "feat: y", ""),
        ];
        assert_eq!(
            lines,
            [
                "STAT  CHID          OCHID                  TITLE",
                "ok    zzzzzzzzzzzz  pppppppppppp +1        feat: x  [note: n]",
                "miss  yyyyyyyyyyyy                         feat: y",
            ]
        );
    }

    /// Every `ochid:` is checked, not only the last, and a wrong link is
    /// an issue the run fails on.
    #[test]
    fn every_ochid_is_checked_and_a_wrong_link_fails_the_run() {
        let fx = Fixture::new("vdesc-all");
        let ctx = Context::load().expect("load user config");
        let work_at = chid(&fx.work, "@-");
        let parse_params = |scope: &str, repo: &Path| {
            let mut a = parse(&["vc", "desc", "check", "-r", "@", "-s", scope]).expect("parses");
            a.repo = Some(repo.to_path_buf());
            DescCheckParams::try_from(&a).expect("params")
        };
        let describe = |desc: &str| jj_ok(&fx.bot, &["describe", "-m", desc]);
        describe(&format!("feat: x\n\nochid: {work_at}\nochid: {work_at}\n"));
        desc_check(&ctx, &parse_params("a", &fx.bot)).expect("both resolve");
        describe(&format!(
            "feat: x\n\nochid: zzzzzzzzzzzk\nochid: {work_at}\n"
        ));
        desc_check(&ctx, &parse_params("a", &fx.bot)).expect_err("the first does not");

        let at = chid(&fx.bot, "@");
        let desc = format!("feat: x\n\norepo: file:///no/such/repo\nochid: {at}\n");
        jj_ok(&fx.work, &["describe", "-m", &desc]);
        desc_check(&ctx, &parse_params("w", &fx.work)).expect_err("a wrong orepo");
        let desc = format!("feat: x\n\nochid: {at}\npcid: file:///no/such/commit/abc\n");
        jj_ok(&fx.work, &["describe", "-m", &desc]);
        desc_check(&ctx, &parse_params("w", &fx.work)).expect("an older pcid is not checked");
    }

    /// An older 8 or 32 character id naming one commit is a note, on
    /// either side, and one naming none is still an issue.
    #[test]
    fn an_older_id_that_resolves_is_a_note() {
        let fx = Fixture::new("vdesc-older-id");
        let ctx = Context::load().expect("load user config");
        let parse_params = |scope: &str, repo: &Path| {
            let mut a = parse(&["vc", "desc", "check", "-r", "@", "-s", scope]).expect("parses");
            a.repo = Some(repo.to_path_buf());
            DescCheckParams::try_from(&a).expect("params")
        };
        let work_at = chid(&fx.work, "@-");
        let full = jj_ok(
            &fx.work,
            &["log", "-r", "@-", "--no-graph", "-T", "change_id"],
        );
        for id in [&work_at[..8], full.trim()] {
            jj_ok(
                &fx.bot,
                &["describe", "-m", &format!("feat: x\n\nochid: {id}\n")],
            );
            desc_check(&ctx, &parse_params("a", &fx.bot)).expect(id);
        }
        jj_ok(&fx.bot, &["describe", "-m", "feat: x\n\nochid: zzzzzzzk\n"]);
        desc_check(&ctx, &parse_params("a", &fx.bot)).expect_err("names nothing");

        let agent_at = chid(&fx.bot, "@");
        let desc = format!("feat: x\n\nochid: /.claude/{}\n", &agent_at[..8]);
        jj_ok(&fx.work, &["describe", "-m", &desc]);
        desc_check(&ctx, &parse_params("w", &fx.work)).expect("the work side too");
    }

    /// A URL-form trailer passes when its ID resolves in the other
    /// repo and fails when it does not. With a hosted `origin` there,
    /// its URL must name that repo too, and with none it is not checked.
    #[test]
    fn a_url_form_trailer_is_valid_when_it_names_the_repo_and_its_id_resolves() {
        let fx = Fixture::new("vdesc-url");
        let ctx = Context::load().expect("load user config");
        let mut a = parse(&["vc", "desc", "check", "-r", "@", "-s", "w"]).expect("parses");
        a.repo = Some(fx.work.clone());
        let params = DescCheckParams::try_from(&a).expect("params");
        let url = "https://example.com/o/r.agent-session";
        let agent_at = chid(&fx.bot, "@");
        let describe = |value: &str| {
            let desc = format!("feat: x\n\nochid: {value}\n");
            jj_ok(&fx.work, &["describe", "-m", &desc]);
        };

        describe(&format!("{url}#{agent_at}"));
        desc_check(&ctx, &params).expect("a local origin: the ID alone is checked");

        describe(&format!("{url}#zzzzzzzzzzzk"));
        desc_check(&ctx, &params).expect_err("the ID resolves to nothing");

        git_ok(
            &fx.bot,
            &["remote", "set-url", "origin", &format!("{url}.git")],
        );
        describe(&format!("{url}#{agent_at}"));
        desc_check(&ctx, &params).expect("it names the repo, canonically");

        describe(&format!("https://example.com/o/other#{agent_at}"));
        desc_check(&ctx, &params).expect_err("it names another repo");

        describe(&format!("/.claude/{agent_at}"));
        desc_check(&ctx, &params).expect("the published label stays valid");
    }

    /// With no URL to stamp the path form names the directory, and it
    /// is valid beside the published label.
    #[test]
    fn the_path_form_names_the_directory() {
        let fx = Fixture::new("vdesc-path");
        let ctx = Context::load().expect("load user config");
        let mut a = parse(&["vc", "desc", "check", "-r", "@", "-s", "w"]).expect("parses");
        a.repo = Some(fx.work.clone());
        let params = DescCheckParams::try_from(&a).expect("params");
        let dir = fx
            .bot
            .file_name()
            .and_then(|n| n.to_str())
            .expect("a directory name");
        let desc = format!("feat: x\n\nochid: /{dir}/{}\n", chid(&fx.bot, "@"));
        jj_ok(&fx.work, &["describe", "-m", &desc]);
        desc_check(&ctx, &params).expect("the directory's own name");
    }

    /// A bad link is an issue though the last line is `lost` or `none`,
    /// and a commit whose other links are right passes.
    #[test]
    fn a_marker_hides_no_wrong_link() {
        let fx = Fixture::new("vdesc-marker");
        let ctx = Context::load().expect("load user config");
        let mut a = parse(&["vc", "desc", "check", "-r", "@", "-s", "w"]).expect("parses");
        a.repo = Some(fx.work.clone());
        let params = DescCheckParams::try_from(&a).expect("params");
        let at = chid(&fx.bot, "@");
        let check = |trailers: &str| {
            let desc = format!("feat: x\n\n{trailers}\n");
            jj_ok(&fx.work, &["describe", "-m", &desc]);
            desc_check(&ctx, &params)
        };
        for marker in ["lost", "none"] {
            check(&format!("ochid: {marker}")).expect(marker);
            check(&format!("ochid: {at}\nochid: {marker}")).expect("the link is right");
            check(&format!("ochid: zzzzzzzzzzzk\nochid: {marker}")).expect_err("it is not");
            check(&format!("ochid: {marker}\nochid: zzzzzzzzzzzk")).expect_err("nor below");
        }
    }

    /// `--other-repo` is one side's, so both sides are refused, and either
    /// one is taken, the work side by default.
    #[test]
    fn another_repo_is_for_one_side() {
        let fx = Fixture::new("vdesc-other");
        let params = |scope: &[&str]| {
            let args = [&["vc", "desc", "check", "--other-repo", "x"], scope].concat();
            let mut a = parse(&args).expect("parses");
            a.repo = Some(fx.work.clone());
            DescCheckParams::try_from(&a)
        };
        let refused = params(&["-s", "b"]).expect_err("two sides");
        assert!(
            refused.contains("`-s w`") && refused.contains("`-s a`"),
            "{refused}"
        );
        for (scope, label) in [
            (&[][..], "work"),
            (&["-s", "w"], "work"),
            (&["-s", "a"], "agent"),
        ] {
            let repos = params(scope).expect("one side").repos;
            assert_eq!(repos.len(), 1);
            assert_eq!(repos[0].0, label);
        }
    }

    /// A check of the work side writes nothing to the agent-repo, though a
    /// session's file there has changed since its last snapshot.
    #[test]
    fn a_check_writes_no_operation() {
        let fx = Fixture::new("vdesc-no-write");
        let ctx = Context::load().expect("load user config");
        let mut a = parse(&["vc", "desc", "check", "-r", "@-"]).expect("parses");
        a.repo = Some(fx.work.clone());
        let params = DescCheckParams::try_from(&a).expect("params");
        fs::write(fx.bot.join("journal.jsonl"), "{}\n").expect("write");
        let ops = || {
            let args = ["op", "log", "--no-graph", "-T", "id.short() ++ \"\\n\""];
            jj_ok(&fx.bot, &[&args[..], &["--ignore-working-copy"]].concat())
        };
        let before = ops();
        desc_check(&ctx, &params).expect("a fresh workspace's trailers are valid");
        assert_eq!(ops(), before);
    }
}
