//! The `fix-desc` subcommand: scan a revision range and repair
//! each commit's `ochid:` trailer against the cross-referenced
//! repo: fixing wrong prefixes/lengths, adding missing trailers
//! (`--add-missing`), or substituting a fallback value.
//!
//! Dry-run by default; `--no-dry-run` actually rewrites
//! descriptions via `jj describe --ignore-immutable`.

use std::path::PathBuf;

use clap::Args;
use jj_lib::object_id::ObjectId;
use jj_lib::repo::Repo;
use log::{debug, info};

use crate::common;
use crate::context::Context;
use crate::desc_helpers::{
    DEFAULT_ID_LEN, OchidIssues, TitleMatch, extract_bare_id, extract_ochid_from_desc,
    find_matching_commit, fix_ochid_in_description, is_url_form, ochid_forms_for, ochid_prefix_for,
    repo_url_for, resolve_full_change_id, validate_ochid, with_trailer,
};
use crate::subcommand::SubcommandRunner;

/// Fix commit descriptions against the other repo.
#[derive(Args, Debug)]
pub struct FixDescArgs {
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

    /// Maximum number of commits to actually fix/change [default: all]
    #[arg(short = 'm', long = "max-fixes")]
    pub max_fixes: Option<usize>,

    /// Path to jj repo
    #[arg(short = 'R', long, default_value = ".")]
    pub repo: PathBuf,

    /// Path to the other repo [default: the workspace's other side]
    #[arg(long = "other-repo")]
    pub other_repo: Option<PathBuf>,

    /// Expected changeID length
    #[arg(long = "id-len", default_value_t = DEFAULT_ID_LEN)]
    pub id_len: usize,

    /// New title for each commit whose ochid is repaired, so for a
    /// range of one commit (optional)
    #[arg(long)]
    pub title: Option<String>,

    /// Fallback ochid value for IDs not found in other repo (e.g. /.claude/lost)
    #[arg(long)]
    pub fallback: Option<String>,

    /// Actually write changes [default: dry-run]
    #[arg(long = "no-dry-run")]
    pub no_dry_run: bool,

    /// Add missing orepo and ochid trailers by matching title
    #[arg(long = "add-missing")]
    pub add_missing: bool,
}

/// Inputs to the fix-desc op, flat, owned, clap-free.
///
/// Mirrors `FixDescArgs` field-for-field: `--revision` / `--commits`
/// (`revision` / `limit`, by `common::scan_range`), `--max-fixes`, `--repo`, `--other-repo`,
/// `--id-len`, `--title`, `--fallback`, `--no-dry-run`,
/// `--add-missing`.
pub struct FixDescParams {
    pub revision: String,
    pub limit: Option<usize>,
    pub max_fixes: Option<usize>,
    pub repo: PathBuf,
    pub other_repo: Option<PathBuf>,
    pub id_len: usize,
    pub title: Option<String>,
    pub fallback: Option<String>,
    pub no_dry_run: bool,
    pub add_missing: bool,
}

impl From<&FixDescArgs> for FixDescParams {
    /// Convert clap-derived `FixDescArgs` into the flat
    /// `FixDescParams` (total: nothing is refused).
    fn from(a: &FixDescArgs) -> Self {
        let (revision, limit) = common::scan_range(a.revision.as_deref(), a.limit);
        Self {
            revision,
            limit,
            max_fixes: a.max_fixes,
            repo: a.repo.clone(),
            other_repo: a.other_repo.clone(),
            id_len: a.id_len,
            title: a.title.clone(),
            fallback: a.fallback.clone(),
            no_dry_run: a.no_dry_run,
            add_missing: a.add_missing,
        }
    }
}

impl SubcommandRunner for FixDescArgs {
    type Params = FixDescParams;

    /// Delegate to the `From<&FixDescArgs>` impl above (total).
    fn to_params(&self) -> Result<Self::Params, String> {
        Ok(FixDescParams::from(self))
    }

    /// Run the existing `fix_desc` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        fix_desc(ctx, params)
    }
}

/// Run the `fix-desc` subcommand: scan the resolved revision range
/// and repair each commit's ochid trailer against the other repo;
/// errors if any commit could not be fixed.
///
/// `ctx` is unused today (fix-desc reads `.vc-config.toml`, not the
/// user config, and doesn't touch the `--log` path); it's present
/// for the uniform subcommand-layer signature.
pub fn fix_desc(_ctx: &Context, params: &FixDescParams) -> Result<(), Box<dyn std::error::Error>> {
    debug!("fix-desc: enter");
    let (workspace, repo) = common::load_repo(&params.repo)?;

    // Resolve other repo: --other-repo flag, or side-aware
    // resolution from the workspace config (the work repo pairs
    // with the bot repo and vice versa). A single-repo / POR
    // workspace has no bot side, nothing to repair against, so
    // the command no-ops instead of erroring (por equalization;
    // topology from the workspace config, not a flag).
    let other_repo_path = match &params.other_repo {
        Some(p) => p.clone(),
        None => match common::other_repo_path(&params.repo)? {
            Some(p) => p,
            None => {
                info!("fix-desc: single-repo workspace (no bot side), nothing to fix");
                return Ok(());
            }
        },
    };

    let (other_workspace, other_repo) = common::load_repo(&other_repo_path)?;
    let other_prefix = ochid_prefix_for(&other_repo_path)?;
    let other_forms = ochid_forms_for(&other_repo_path)?;

    let ids = common::revset_ids(&workspace, &repo, &params.revision, params.limit)?;
    // An empty revset is an answer, not a fault, as in `check desc`.
    if ids.is_empty() {
        info!(
            "fix-desc: the revset '{}' has no commits, nothing to fix",
            params.revision
        );
        return Ok(());
    }

    let root_id = repo.store().root_commit_id().clone();
    let mut fixed = 0;
    let mut skipped = 0;
    let mut errors = 0;
    let wc = common::working_copy_id(&workspace, &repo);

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

        // Extract current ochid value
        let current_ochid = common::extract_ochid(&commit);

        // The working copy gets its trailers when it is committed, and a
        // cycle's command reads one written before that as a pair made.
        if current_ochid.is_none() && wc.as_ref() == Some(commit_id) {
            skipped += 1;
            info!(
                "skip {change_short}  {display_title}  (the working copy, its commit adds the \
                 trailers)"
            );
            continue;
        }

        // Validate current ochid
        let issues = if let Some(ref ochid_val) = current_ochid {
            validate_ochid(
                ochid_val,
                &other_forms,
                params.id_len,
                &other_workspace,
                &other_repo,
            )
        } else if params.add_missing {
            // Stop if we've hit the max-fixes limit
            if let Some(max) = params.max_fixes
                && fixed >= max
            {
                skipped += 1;
                if !params.no_dry_run {
                    info!("skip {change_short}  {display_title}  (max-fixes reached)");
                }
                continue;
            }
            // No ochid trailer: try to infer from the other repo
            match find_matching_commit(&commit, &other_workspace, &other_repo)? {
                TitleMatch::NoTitle => {
                    skipped += 1;
                    if !params.no_dry_run {
                        info!("skip {change_short}  {display_title}");
                    }
                    continue;
                }
                TitleMatch::One(matched_id) => {
                    // What a commit gets: the repo's link and the bare id.
                    let short_matched = &matched_id[..matched_id.len().min(params.id_len)];
                    let orepo = repo_url_for(&other_repo_path)?;
                    if !params.no_dry_run {
                        info!("add  {change_short}  {display_title}  [missing]");
                        if let Some(orepo) = &orepo {
                            info!("     -> orepo: {orepo}");
                        }
                        info!("     -> ochid: {short_matched}");
                    } else {
                        let new_desc = with_trailer(desc, orepo, short_matched);
                        jj_describe(commit_id, &new_desc, &params.repo, change_short)?;
                        info!("added {change_short}  {display_title}");
                    }
                    fixed += 1;
                    continue;
                }
                TitleMatch::Ambiguous(n) => {
                    skipped += 1;
                    if !params.no_dry_run {
                        info!(
                            "skip {change_short}  {display_title}  ({n} title matches, ambiguous)"
                        );
                    }
                    continue;
                }
                TitleMatch::None => {
                    skipped += 1;
                    if !params.no_dry_run {
                        info!(
                            "skip {change_short}  {display_title}  (no matching title in \
                             other repo)"
                        );
                    }
                    continue;
                }
            }
        } else {
            // No ochid trailer: nothing to fix
            skipped += 1;
            if !params.no_dry_run {
                info!("skip {change_short}  {display_title}  (no ochid trailer)");
            }
            continue;
        };

        if !issues.any() {
            skipped += 1;
            if !params.no_dry_run {
                info!("ok   {change_short}  {display_title}");
            }
            continue;
        }

        // Stop if we've hit the max-fixes limit
        if let Some(max) = params.max_fixes
            && fixed >= max
        {
            skipped += 1;
            if !params.no_dry_run {
                info!("skip {change_short}  {display_title}  (max-fixes reached)");
            }
            continue;
        }

        // A URL naming another repo is reported and never rewritten: a
        // renamed repo would have all its history rewritten by a fix.
        if issues.wrong_prefix.is_some() && current_ochid.as_deref().is_some_and(is_url_form) {
            errors += 1;
            info!(
                "err  {change_short}  {display_title}  ({})",
                issues.summary()
            );
            continue;
        }

        // Resolve the full change ID from the other repo when length is wrong
        let resolved_id = if issues.wrong_length.is_some() {
            let ochid_val = current_ochid.as_deref().unwrap_or(""); // OK: obvious
            let bare_id = extract_bare_id(ochid_val);
            resolve_full_change_id(bare_id, &other_workspace, &other_repo)?
        } else {
            None
        };

        // Build the fixed description
        let mut new_desc = fix_ochid_in_description(
            desc,
            &other_prefix,
            params.id_len,
            params.title.as_deref(),
            resolved_id.as_deref(),
        );

        // Re-extract the fixed ochid value for post-validation
        let mut fixed_ochid = extract_ochid_from_desc(&new_desc);

        let post_issues = if let Some(ref v) = fixed_ochid {
            validate_ochid(
                v,
                &other_forms,
                params.id_len,
                &other_workspace,
                &other_repo,
            )
        } else {
            OchidIssues {
                wrong_prefix: None,
                wrong_length: None,
                not_found: true,
                bare_id: String::new(),
            }
        };

        if post_issues.not_found {
            if let Some(ref fallback) = params.fallback {
                // Replace the ochid line with the fallback value
                let mut fb_lines: Vec<String> = new_desc.lines().map(|l| l.to_string()).collect();
                for line in &mut fb_lines {
                    if line.trim().starts_with("ochid:") {
                        *line = format!("ochid: {fallback}");
                    }
                }
                let fb_desc = if new_desc.ends_with('\n') {
                    format!("{}\n", fb_lines.join("\n"))
                } else {
                    fb_lines.join("\n")
                };
                new_desc = fb_desc;
                fixed_ochid = Some(fallback.clone());
            } else {
                errors += 1;
                info!(
                    "err  {change_short}  {display_title}  (ID not found, ochid: {})",
                    // OK: "?" placeholder when ochid unresolved
                    fixed_ochid.as_deref().unwrap_or("?")
                );
                continue;
            }
        }

        if !params.no_dry_run {
            info!(
                "fix  {change_short}  {display_title}  [{}]",
                issues.summary()
            );
            if let Some(ref v) = fixed_ochid {
                info!("     -> ochid: {v}");
            }
        } else {
            jj_describe(commit_id, &new_desc, &params.repo, change_short)?;
            let fixed_title = new_desc.lines().next().unwrap_or(""); // OK: obvious
            info!("fixed {change_short}  {fixed_title}");
        }
        fixed += 1;
    }

    info!("");
    info!(
        "{fixed} fixed, {skipped} skipped, {errors} errors (of {} total)",
        ids.len()
    );
    if errors > 0 {
        debug!("fix-desc: exit with errors");
        Err(format!("{errors} commit(s) could not be fixed").into())
    } else {
        debug!("fix-desc: exit");
        Ok(())
    }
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

    /// A POR workspace has no bot side: fix-desc no-ops with
    /// `Ok(())` instead of erroring (por equalization).
    #[test]
    fn por_workspace_noops() {
        let fx = FixturePor::new("fdesc-por-noop");
        let ctx = Context::load().expect("load user config");
        let params = FixDescParams {
            revision: "@".to_string(),
            limit: None,
            max_fixes: None,
            repo: fx.work.clone(),
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: false,
            add_missing: false,
        };
        fix_desc(&ctx, &params).expect("por workspace should no-op, not error");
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
        let params = FixDescParams {
            revision: "@".to_string(),
            limit: None,
            max_fixes: None,
            repo: fx.work.clone(),
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: true,
            add_missing: false,
        };
        fix_desc(&ctx, &params).expect_err("a wrong URL is an error");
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
        let params = |revision: &str| FixDescParams {
            revision: revision.to_string(),
            limit: None,
            max_fixes: None,
            repo: fx.work.clone(),
            other_repo: None,
            id_len: DEFAULT_ID_LEN,
            title: None,
            fallback: None,
            no_dry_run: true,
            add_missing: true,
        };
        fix_desc(&ctx, &params("@")).expect("skipped");
        assert_eq!(description(&fx.work, "@").trim_end(), "feat: x");
        jj_ok(&fx.work, &["new"]);
        fix_desc(&ctx, &params("@-")).expect("added");
        let agent = repo_url_for(&fx.bot).expect("url").expect("url");
        assert_eq!(
            description(&fx.work, "@-").trim_end(),
            format!("feat: x\n\norepo: {agent}\nochid: {}", chid(&fx.bot, "@")),
            "what a commit gets"
        );
    }
}
