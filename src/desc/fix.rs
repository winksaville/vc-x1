//! The `desc fix` subcommand: scan a revision range and repair
//! each commit's `ochid:` trailers against the cross-referenced
//! repo: fixing wrong prefixes/lengths, adding missing trailers
//! (`--add-missing`), or substituting a fallback value.
//!
//! Each `ochid:` is judged and repaired by itself, [`repair`], so a
//! commit with several partners keeps every link. A commit with one
//! that cannot be repaired is an error, and none of its lines change.
//!
//! Dry-run by default, and `--no-dry-run` actually rewrites
//! descriptions via `jj describe --ignore-immutable`.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use clap::Args;
use jj_lib::object_id::ObjectId;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::workspace::Workspace;
use log::{debug, info};

use crate::bookmark::BOOKMARK_SCOPE_DEFAULT;
use crate::common;
use crate::context::Context;
use crate::desc_helpers::{
    DEFAULT_ID_LEN, OchidForms, TitleMatch, extract_bare_id, extract_ochids, find_matching_commit,
    is_url_form, ochid_forms_for, repo_url_for, resolve_full_change_id, validate_ochid,
    with_ochid_values, with_trailer,
};
use crate::options_flags::scope::{RepoScope, repo_scope_parser};
use crate::subcommand::{Reported, SubcommandRunner};

use super::{Table, line, sides};

/// Fix commit descriptions against the other repo.
#[derive(Args, Debug)]
pub struct DescFixArgs {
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

    /// Maximum number of commits to actually fix/change, of both sides
    /// together [default: all]
    #[arg(short = 'm', long = "max-fixes")]
    pub max_fixes: Option<usize>,

    /// Where: a path in the workspace, its root or either repo
    /// [default: the current directory]
    #[arg(short = 'R', long, value_name = "PATH")]
    pub repo: Option<PathBuf>,

    /// Whose commits are fixed: `w|work`, `a|agent`, or `b|both`, each
    /// side against the other. `p|por` is refused, a plain repo having
    /// no other repo
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = repo_scope_parser(&["work", "agent", "both"]),
        help = format!("Whose commits are fixed: `w|work`, `a|agent`, or `b|both` {BOOKMARK_SCOPE_DEFAULT}"),
        long_help = format!(
            "Whose commits are fixed: `w|work`, `a|agent`, or `b|both`, each side against the \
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

    /// New title for each commit whose ochid is repaired, so for a
    /// range of one commit (optional)
    #[arg(long)]
    pub title: Option<String>,

    /// Fallback ochid value for IDs not found in other repo (e.g. lost)
    #[arg(long)]
    pub fallback: Option<String>,

    /// Actually write changes [default: dry-run]
    #[arg(long = "no-dry-run")]
    pub no_dry_run: bool,

    /// Add missing orepo and ochid trailers by matching title
    #[arg(long = "add-missing")]
    pub add_missing: bool,
}

/// Inputs to the desc fix op, flat, owned, clap-free.
///
/// Mirrors `DescFixArgs`: `--revision` / `--commits` (`revision` /
/// `limit`, by `common::scan_range`), `--max-fixes`, `--other-repo`,
/// `--id-len`, `--title`, `--fallback`, `--no-dry-run`, `--add-missing`,
/// and `-s` with `-R` resolved into `repos`, each side's label and path
/// in scope order.
#[derive(Debug)]
pub struct DescFixParams {
    pub revision: String,
    pub limit: Option<usize>,
    pub max_fixes: Option<usize>,
    pub repos: Vec<(String, PathBuf)>,
    pub other_repo: Option<PathBuf>,
    pub id_len: usize,
    pub title: Option<String>,
    pub fallback: Option<String>,
    pub no_dry_run: bool,
    pub add_missing: bool,
}

impl TryFrom<&DescFixArgs> for DescFixParams {
    type Error = String;

    /// Resolve `-s` and `-R` into the sides to fix, by [`sides`], which
    /// refuses what it cannot be, and copy the rest over.
    fn try_from(a: &DescFixArgs) -> Result<Self, String> {
        let repos = sides(
            a.scope.as_ref(),
            a.repo.as_deref(),
            a.other_repo.is_some(),
            "desc fix",
        )?;
        let (revision, limit) = common::scan_range(a.revision.as_deref(), a.limit);
        Ok(Self {
            revision,
            limit,
            max_fixes: a.max_fixes,
            repos,
            other_repo: a.other_repo.clone(),
            id_len: a.id_len,
            title: a.title.clone(),
            fallback: a.fallback.clone(),
            no_dry_run: a.no_dry_run,
            add_missing: a.add_missing,
        })
    }
}

impl SubcommandRunner for DescFixArgs {
    type Params = DescFixParams;

    /// Delegate to the `TryFrom<&DescFixArgs>` impl above.
    fn to_params(&self) -> Result<Self::Params, String> {
        DescFixParams::try_from(self)
    }

    /// Run the existing `desc_fix` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        desc_fix(ctx, params)
    }
}

/// What becomes of one `ochid:` value.
enum Repair {
    /// It is right, or says that there is no partner to name.
    Keep,
    /// It is wrong, and `value` is what it should be.
    To { value: String, why: String },
    /// It is wrong, and what it should be is not known.
    No(String),
}

/// Judge one `ochid:` value against the other repo, `other`.
///
/// - `lost` and `none` are kept, as `desc check` accepts them.
/// - A URL naming another repo is reported and never rewritten: a renamed
///   repo would have all its history rewritten by a fix.
/// - An id that names nothing becomes `--fallback`, when one is given.
/// - A form that is valid is kept, and one that is not gives way to the
///   bare id, what a commit gets.
fn repair(
    value: &str,
    forms: &OchidForms,
    params: &DescFixParams,
    other: (&Workspace, &Arc<ReadonlyRepo>),
) -> Result<Repair, Box<dyn std::error::Error>> {
    let (workspace, repo) = other;
    let id = extract_bare_id(value);
    if id == "lost" || id == "none" {
        return Ok(Repair::Keep);
    }
    let issues = validate_ochid(value, forms, params.id_len, workspace, repo);
    if !issues.any() {
        return Ok(Repair::Keep);
    }
    let why = issues.summary();
    if issues.wrong_prefix.is_some() && is_url_form(value) {
        return Ok(Repair::No(why));
    }
    let found = match resolve_full_change_id(id, workspace, repo)? {
        Some(full) => Some(full),
        // An id with more after it than an id has may name one without it.
        None => match id.get(..params.id_len) {
            Some(start) if start != id => resolve_full_change_id(start, workspace, repo)?,
            _ => None,
        },
    };
    Ok(match (found, &params.fallback) {
        (Some(full), _) => {
            let prefix = match issues.wrong_prefix {
                Some(_) => "",
                None => &value[..value.len() - id.len()],
            };
            let id = &full[..full.len().min(params.id_len)];
            Repair::To {
                value: format!("{prefix}{id}"),
                why,
            }
        }
        (None, Some(fallback)) => Repair::To {
            value: fallback.clone(),
            why,
        },
        (None, None) => Repair::No(why),
    })
}

/// The run's last line, less its total: how many commits had each status.
/// A dry run says so first, and has commits `to fix`, since it wrote
/// nothing. The errors are first, and `ok` is last, as in `desc check`.
fn summary(dry_run: bool, fixed: usize, ok: usize, skip: usize, err: usize) -> String {
    let (start, done) = match dry_run {
        true => ("dry run, nothing written: ", "to fix"),
        false => ("", "fixed"),
    };
    format!("{start}{err} err, {fixed} {done}, {skip} skip, {ok} ok")
}

/// Run the `desc fix` subcommand: for each scoped side, scan the
/// resolved revision range and repair each commit's ochid trailers
/// against the other repo, under the side's label when there is more
/// than one, with an error when a commit could not be fixed.
///
/// `ctx` is unused today (desc fix reads `.vc-config.toml`, not the
/// user config, and doesn't touch the `--log` path), and it's present
/// for the uniform subcommand-layer signature.
pub fn desc_fix(_ctx: &Context, params: &DescFixParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("desc fix: enter");
    let labeled = params.repos.len() > 1;
    let mut fixed = 0;
    let mut errors = 0;
    for (label, repo) in &params.repos {
        if labeled {
            info!("{label} ({}):", repo.display());
        }
        errors += fix_side(params, repo, &mut fixed)?;
        if labeled {
            info!("");
        }
    }
    if errors > 0 {
        debug!("desc fix: exit with errors");
        Err(Reported.into())
    } else {
        debug!("desc fix: exit");
        Ok(())
    }
}

/// Scan one side's revision range against its other repo, repair what is
/// wrong, print the table, and return how many commits could not be
/// fixed. `all_fixed` is how many the run has fixed, of every side, what
/// `--max-fixes` limits.
fn fix_side(
    params: &DescFixParams,
    repo_path: &Path,
    all_fixed: &mut usize,
) -> Result<usize, Box<dyn std::error::Error>> {
    let (workspace, repo) = common::load_repo(repo_path)?;

    // Resolve other repo: --other-repo flag, or side-aware
    // resolution from the workspace config (the work repo pairs
    // with the bot repo and vice versa). A single-repo / POR
    // workspace has no bot side, nothing to repair against, so
    // the command no-ops instead of erroring (por equalization,
    // topology from the workspace config, not a flag).
    let other_repo_path = match &params.other_repo {
        Some(p) => p.clone(),
        None => match common::other_repo_path(repo_path)? {
            Some(p) => p,
            None => {
                info!("desc fix: single-repo workspace (no bot side), nothing to fix");
                return Ok(0);
            }
        },
    };

    let (other_workspace, other_repo) = common::load_repo(&other_repo_path)?;
    let other_forms = ochid_forms_for(&other_repo_path)?;

    let ids = common::revset_ids(&workspace, &repo, &params.revision, params.limit)?;
    // An empty revset is an answer, not a fault, as in `desc check`.
    if ids.is_empty() {
        info!(
            "desc fix: the revset '{}' has no commits, nothing to fix",
            params.revision
        );
        return Ok(0);
    }

    let root_id = repo.store().root_commit_id().clone();
    let mut fixed = 0;
    let mut valid = 0;
    let mut skipped = 0;
    let mut errors = 0;
    let wc = common::working_copy_id(&workspace, &repo);

    let mut table = Table::start();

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

        let ochids = extract_ochids(desc);
        let linked = common::ochid_column(desc);
        let of = |stat: &str, end: &str| line(stat, change_short, &linked, display_title, end);

        // The working copy gets its trailers when it is committed, and a
        // cycle's command reads one written before that as a pair made.
        if ochids.is_empty() && wc.as_ref() == Some(commit_id) {
            skipped += 1;
            table.row(
                of("skip", "  [the working copy, its commit adds the trailers]"),
                Vec::new(),
            );
            continue;
        }

        if ochids.is_empty() && params.add_missing {
            // Stop if we've hit the max-fixes limit
            if let Some(max) = params.max_fixes
                && *all_fixed >= max
            {
                skipped += 1;
                table.row(of("skip", "  [max-fixes reached]"), Vec::new());
                continue;
            }
            // No ochid trailer: try to infer from the other repo
            match find_matching_commit(&commit, &other_workspace, &other_repo)? {
                TitleMatch::NoTitle => {
                    skipped += 1;
                    table.row(of("skip", ""), Vec::new());
                    continue;
                }
                TitleMatch::One(matched_id) => {
                    // What a commit gets: the repo's link and the bare id.
                    let short_matched = &matched_id[..matched_id.len().min(params.id_len)];
                    let orepo = repo_url_for(&other_repo_path)?;
                    if !params.no_dry_run {
                        let orepo = orepo.map(|url| format!("      -> orepo: {url}"));
                        let ochid = format!("      -> ochid: {short_matched}");
                        let more = orepo.into_iter().chain([ochid]).collect();
                        table.row(of("add", "  [missing]"), more);
                    } else {
                        let new_desc = with_trailer(desc, orepo, short_matched);
                        jj_describe(commit_id, &new_desc, repo_path, change_short)?;
                        let linked = common::ochid_column(&new_desc);
                        let text = line("added", change_short, &linked, display_title, "");
                        table.row(text, Vec::new());
                    }
                    fixed += 1;
                    *all_fixed += 1;
                    continue;
                }
                TitleMatch::Ambiguous(n) => {
                    skipped += 1;
                    table.row(
                        of("skip", &format!("  [{n} title matches, ambiguous]")),
                        Vec::new(),
                    );
                    continue;
                }
                TitleMatch::None => {
                    skipped += 1;
                    table.row(
                        of("skip", "  [no matching title in other repo]"),
                        Vec::new(),
                    );
                    continue;
                }
            }
        }
        if ochids.is_empty() {
            // No ochid trailer: nothing to fix
            skipped += 1;
            table.row(of("skip", "  [no ochid trailer]"), Vec::new());
            continue;
        }

        // Every `ochid:`, each by itself, and the commit reported once.
        let mut values = Vec::new();
        let mut repaired = Vec::new();
        let mut wrong = Vec::new();
        let mut unknown = false;
        for ochid in &ochids {
            match repair(ochid, &other_forms, params, (&other_workspace, &other_repo))? {
                Repair::Keep => values.push(ochid.clone()),
                Repair::To { value, why } => {
                    wrong.push(why);
                    repaired.push(value.clone());
                    values.push(value);
                }
                Repair::No(why) => {
                    wrong.push(why);
                    unknown = true;
                }
            }
        }
        let wrong = wrong.join("; ");

        if unknown {
            errors += 1;
            table.row(of("err", &format!("  [{wrong}]")), Vec::new());
            continue;
        }

        if repaired.is_empty() {
            valid += 1;
            table.row(of("ok", ""), Vec::new());
            continue;
        }

        // Stop if we've hit the max-fixes limit
        if let Some(max) = params.max_fixes
            && *all_fixed >= max
        {
            skipped += 1;
            table.row(of("skip", "  [max-fixes reached]"), Vec::new());
            continue;
        }

        let mut new_desc = with_ochid_values(desc, &values);
        if let Some(title) = &params.title {
            new_desc = match new_desc.split_once('\n') {
                Some((_, rest)) => format!("{title}\n{rest}"),
                None => title.clone(),
            };
        }

        if !params.no_dry_run {
            let more = repaired
                .iter()
                .map(|value| format!("      -> ochid: {value}"))
                .collect();
            table.row(of("fix", &format!("  [{wrong}]")), more);
        } else {
            jj_describe(commit_id, &new_desc, repo_path, change_short)?;
            let fixed_title = new_desc.lines().next().unwrap_or(""); // OK: obvious
            let linked = common::ochid_column(&new_desc);
            let end = format!("  [{wrong}]");
            let text = line("fixed", change_short, &linked, fixed_title, &end);
            table.row(text, Vec::new());
        }
        fixed += 1;
        *all_fixed += 1;
    }

    table.finish(&summary(!params.no_dry_run, fixed, valid, skipped, errors));
    Ok(errors)
}

/// Rewrite a commit's description through the facade, which applies
/// no immutability check, so it behaves as `jj describe
/// --ignore-immutable`.
fn jj_describe(
    commit_id: &jj_lib::backend::CommitId,
    new_desc: &str,
    repo_path: &std::path::Path,
    _change_short: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    crate::jj::describe(repo_path, &commit_id.hex(), new_desc)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{Fixture, FixturePor, chid, description, git_ok, jj_ok};

    /// A POR workspace has no bot side: desc fix no-ops with
    /// `Ok(())` instead of erroring (por equalization).
    #[test]
    fn por_workspace_noops() {
        let fx = FixturePor::new("fdesc-por-noop");
        let ctx = Context::load().expect("load user config");
        let params = DescFixParams {
            revision: "@".to_string(),
            limit: None,
            max_fixes: None,
            repos: vec![("work".to_string(), fx.work.clone())],
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: false,
            add_missing: false,
        };
        desc_fix(&ctx, &params).expect("por workspace should no-op, not error");
    }

    /// A commit that is right is `ok` and not skipped, and only a run that
    /// writes says `fixed`.
    #[test]
    fn the_summary_counts_each_status_by_its_name() {
        assert_eq!(
            summary(true, 1, 5, 2, 0),
            "dry run, nothing written: 0 err, 1 to fix, 2 skip, 5 ok"
        );
        assert_eq!(summary(false, 1, 5, 2, 3), "3 err, 1 fixed, 2 skip, 5 ok");
    }

    /// A URL naming another repo is an error, written or dry-run, and
    /// the description stays as it was.
    #[test]
    fn a_wrong_url_is_reported_and_never_rewritten() {
        let fx = Fixture::new("fdesc-wrong-url");
        let ctx = Context::load().expect("load user config");
        git_ok(
            &fx.bot,
            &[
                "remote",
                "set-url",
                "origin",
                "https://example.com/o/r.agent-session.git",
            ],
        );
        let desc = format!(
            "feat: x\n\nochid: https://example.com/o/other#{}\n",
            chid(&fx.bot, "@")
        );
        jj_ok(&fx.work, &["describe", "-m", &desc]);
        let params = DescFixParams {
            revision: "@".to_string(),
            limit: None,
            max_fixes: None,
            repos: vec![("work".to_string(), fx.work.clone())],
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: true,
            add_missing: false,
        };
        desc_fix(&ctx, &params).expect_err("a wrong URL is an error");
        assert_eq!(description(&fx.work, "@").trim_end(), desc.trim_end());
    }

    /// The working copy gets no trailer, though the other repo's has its
    /// title, as a cycle leaves the two. Below `@` the commit gets one.
    #[test]
    fn the_working_copy_gets_no_trailer() {
        let fx = Fixture::new("fdesc-working-copy");
        let ctx = Context::load().expect("load user config");
        for repo in [&fx.work, &fx.bot] {
            jj_ok(repo, &["describe", "-m", "feat: x"]);
        }
        let params = |revision: &str| DescFixParams {
            revision: revision.to_string(),
            limit: None,
            max_fixes: None,
            repos: vec![("work".to_string(), fx.work.clone())],
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: true,
            add_missing: true,
        };
        desc_fix(&ctx, &params("@")).expect("skipped");
        assert_eq!(description(&fx.work, "@").trim_end(), "feat: x");
        jj_ok(&fx.work, &["new"]);
        desc_fix(&ctx, &params("@-")).expect("added");
        let agent = repo_url_for(&fx.bot).expect("url").expect("url");
        assert_eq!(
            description(&fx.work, "@-").trim_end(),
            format!("feat: x\n\norepo: {agent}\nochid: {}", chid(&fx.bot, "@")),
            "what a commit gets"
        );
    }

    /// Run desc fix, writing, over the work commit `@` described with
    /// `trailers` below a title, and return the result and what the commit
    /// has below its title then.
    fn repaired(fx: &Fixture, trailers: &str, fallback: Option<&str>) -> (bool, String) {
        jj_ok(
            &fx.work,
            &["describe", "-m", &format!("feat: x\n\n{trailers}\n")],
        );
        let ctx = Context::load().expect("load user config");
        let params = DescFixParams {
            revision: "@".to_string(),
            limit: None,
            max_fixes: None,
            repos: vec![("work".to_string(), fx.work.clone())],
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: fallback.map(str::to_string),
            no_dry_run: true,
            add_missing: false,
        };
        let ok = desc_fix(&ctx, &params).is_ok();
        let desc = description(&fx.work, "@");
        let (_, below) = desc.trim_end().split_once("\n\n").expect("a body");
        (ok, below.to_string())
    }

    /// Two agent commits' change ids, each a partner to name.
    fn partners(fx: &Fixture) -> (String, String) {
        jj_ok(&fx.bot, &["new"]);
        (chid(&fx.bot, "@-"), chid(&fx.bot, "@"))
    }

    /// Each short id becomes its own partner's, and a right one above it
    /// stays, so a repair loses no link.
    #[test]
    fn each_ochid_is_repaired_as_its_own() {
        let fx = Fixture::new("fdesc-each");
        let (a, b) = partners(&fx);
        let both = format!("ochid: {a}\nochid: {b}");
        for trailers in [
            format!("ochid: {}\nochid: {}", &a[..8], &b[..8]),
            format!("ochid: {a}\nochid: {}", &b[..8]),
            format!("ochid: /wrong/{a}\nochid: {b}"),
            format!("ochid: {a}zzzz\nochid: {b}"),
            both.clone(),
        ] {
            assert_eq!(repaired(&fx, &trailers, None), (true, both.clone()));
        }
        let old = format!("ochid: /.claude/{a}\nochid: /.claude/{}", &b[..8]);
        let want = format!("ochid: /.claude/{a}\nochid: /.claude/{b}");
        assert_eq!(repaired(&fx, &old, None), (true, want), "a valid form");
    }

    /// One that names nothing is an error wherever it is, and then the
    /// commit is left whole, a repairable line too. A fallback replaces it
    /// alone.
    #[test]
    fn an_ochid_that_names_nothing_is_an_error_or_the_fallback() {
        let fx = Fixture::new("fdesc-nothing");
        let (a, b) = partners(&fx);
        let short = &b[..8];
        for trailers in [
            format!("ochid: zzzzzzzzzzzk\nochid: {b}"),
            format!("ochid: {a}\nochid: zzzzzzzzzzzk"),
            format!("ochid: zzzzzzzzzzzk\nochid: {short}"),
        ] {
            assert_eq!(repaired(&fx, &trailers, None), (false, trailers.clone()));
        }
        assert_eq!(
            repaired(
                &fx,
                &format!("ochid: {a}\nochid: zzzzzzzzzzzk"),
                Some("lost")
            ),
            (true, format!("ochid: {a}\nochid: lost"))
        );
    }

    /// `lost`, `none`, and an indented `ochid:`, which is no trailer, are
    /// left as they are, beside a line that is repaired too.
    #[test]
    fn a_marker_and_a_quoted_ochid_are_left() {
        let fx = Fixture::new("fdesc-left");
        let (a, b) = partners(&fx);
        for kept in ["ochid: lost", "ochid: none", "ochid: /.claude/lost"] {
            assert_eq!(repaired(&fx, kept, None), (true, kept.to_string()));
            assert_eq!(repaired(&fx, kept, Some("x")), (true, kept.to_string()));
        }
        let body = |id: &str| {
            format!(
                "Quoted:\n\n    ochid: {}\n\nochid: lost\nochid: {id}",
                &a[..8]
            )
        };
        assert_eq!(repaired(&fx, &body(&b[..8]), None), (true, body(&b)));
    }

    /// Parse the `desc fix` arguments `args`, run in the repo at `repo`.
    fn parsed(repo: &Path, args: &[&str]) -> Result<DescFixParams, String> {
        use crate::desc::{DescArgs, DescCommand};
        use clap::Parser;
        let cli = crate::Cli::try_parse_from([&["vc", "desc", "fix"], args].concat());
        let Some(crate::Commands::Desc(DescArgs {
            command: DescCommand::Fix(mut a),
        })) = cli.expect("parses").command
        else {
            panic!("expected desc fix");
        };
        a.repo = Some(repo.to_path_buf());
        DescFixParams::try_from(&a)
    }

    /// The default is the work repo, from either side, and `-s` takes
    /// what `desc check`'s does.
    #[test]
    fn the_scope_is_work_by_default() {
        let fx = Fixture::new("fdesc-scope");
        let labels = |repo: &Path, args: &[&str]| -> Vec<String> {
            let params = parsed(repo, args).expect("params");
            params.repos.into_iter().map(|(label, _)| label).collect()
        };
        for repo in [&fx.work, &fx.bot] {
            assert_eq!(labels(repo, &[]), ["work"]);
            assert_eq!(labels(repo, &["-s", "a"]), ["agent"]);
            assert_eq!(labels(repo, &["-s", "b"]), ["work", "agent"]);
        }
        let err = parsed(&fx.work, &["-s", "b", "--other-repo", "x"]).unwrap_err();
        assert!(err.starts_with("--other-repo:"), "{err}");
        let por = FixturePor::new("fdesc-scope-por");
        let err = parsed(&por.work, &["-s", "p"]).unwrap_err();
        assert!(err.contains("desc fix takes `-s w|a|b`"), "{err}");
    }

    /// `-s b` repairs each side against the other, and `--max-fixes` is
    /// for the two together.
    #[test]
    fn both_sides_are_fixed_within_one_limit() {
        let fx = Fixture::new("fdesc-both");
        let ctx = Context::load().expect("load user config");
        let (work_at, agent_at) = (chid(&fx.work, "@"), chid(&fx.bot, "@"));
        let short = |repo: &Path, id: &str| {
            let desc = format!("feat: x\n\nochid: {}\n", &id[..8]);
            jj_ok(repo, &["describe", "-m", &desc]);
        };
        let run = |args: &[&str]| {
            short(&fx.work, &agent_at);
            short(&fx.bot, &work_at);
            let args = [&["-r", "@", "--no-dry-run", "-s", "b"], args].concat();
            desc_fix(&ctx, &parsed(&fx.work, &args).expect("params")).expect("fixed");
            let has = |repo: &Path, id: &str| description(repo, "@").contains(id);
            (has(&fx.work, &agent_at), has(&fx.bot, &work_at))
        };
        assert_eq!(run(&[]), (true, true));
        assert_eq!(run(&["-m", "1"]), (true, false));
    }
}
