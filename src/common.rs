use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::desc_helpers::VC_CONFIG_FILE;
use crate::jj::session::home_dir;
use crate::options_flags::common_args::CommonArgs;
use crate::options_flags::scope::{RepoScope, Scope, Side};
use crate::toml_simple;
use futures::stream::StreamExt;
use jj_lib::backend::CommitId;
use jj_lib::commit::Commit;
use jj_lib::config::StackedConfig;
use jj_lib::default_backend_factories::{
    default_backend_factories, default_working_copy_factories,
};
use jj_lib::fileset::FilesetAliasesMap;
use jj_lib::hex_util::encode_reverse_hex;
use jj_lib::matchers::EverythingMatcher;
use jj_lib::merged_tree::{MergedTree, TreeDiffEntry};
use jj_lib::object_id::ObjectId;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::revset::{
    ResolvedRevset, ResolvedRevsetExpression, RevsetAliasesMap, RevsetDiagnostics,
    RevsetExtensions, RevsetParseContext, RevsetWorkspaceContext, SymbolResolver,
};
use jj_lib::settings::UserSettings;
use jj_lib::store_factories::StoreFactories;
use jj_lib::ui_path::RepoPathUiConverter;
use jj_lib::workspace::{
    DefaultWorkspaceLoaderFactory, WorkingCopyFactories, Workspace, WorkspaceLoadError,
    WorkspaceLoaderFactory,
};
use log::{debug, error, info};
use pollster::FutureExt;

/// Result of parsing positional `..` notation.
///
/// Counts are `Some(0)` for closed sides and `None` for open sides.
/// Open sides become unlimited unless a positional count is applied later.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DotSpec {
    /// The bare revision (without `..`).
    pub rev: String,
    /// Descendant count: `None` = open, `Some(0)` = closed.
    pub desc_count: Option<usize>,
    /// Ancestor count: `None` = open, `Some(0)` = closed.
    pub anc_count: Option<usize>,
}

/// Parse a positional REV string for `..` notation.
///
/// Returns the bare revision with open/closed counts per side.
/// `None` means the side had dots (open for expansion), and
/// `Some(0)` means no dots on that side (closed).
/// Actual counts are applied later from positional args.
pub fn parse_dot_rev(rev: &str) -> DotSpec {
    if let Some(inner) = rev.strip_prefix("..").and_then(|s| s.strip_suffix("..")) {
        DotSpec {
            rev: inner.to_string(),
            desc_count: None,
            anc_count: None,
        }
    } else if let Some(inner) = rev.strip_prefix("..") {
        DotSpec {
            rev: inner.to_string(),
            desc_count: None,
            anc_count: Some(0),
        }
    } else if let Some(inner) = rev.strip_suffix("..") {
        DotSpec {
            rev: inner.to_string(),
            desc_count: Some(0),
            anc_count: None,
        }
    } else {
        DotSpec {
            rev: rev.to_string(),
            desc_count: Some(0),
            anc_count: Some(0),
        }
    }
}

/// Resolve `-r` and `-n` into a `DotSpec` ready for `collect_ids`.
///
/// Handles: dot notation parsing and count-means-total semantics
/// (subtracts 1 for anchor).
pub fn resolve_spec(rev: &str, limit: Option<usize>) -> DotSpec {
    let mut spec = parse_dot_rev(rev);

    if let Some(c) = limit {
        let n = c.saturating_sub(1);
        let both_open = spec.desc_count.is_none() && spec.anc_count.is_none();
        if both_open {
            // Split budget across both sides: ancestors get the extra
            let desc_n = n / 2;
            let anc_n = n - desc_n;
            spec.desc_count = Some(desc_n);
            spec.anc_count = Some(anc_n);
        } else {
            if spec.desc_count.is_none() {
                spec.desc_count = Some(n);
            }
            if spec.anc_count.is_none() {
                spec.anc_count = Some(n);
            }
            // bare `x 5` -> treat as `x.. 5` (ancestors)
            if spec.desc_count == Some(0) && spec.anc_count == Some(0) {
                spec.anc_count = Some(n);
            }
        }
    }

    spec
}

/// Create a directory (and parents). Logs at debug level.
pub fn mkdir_p(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    debug!("mkdir -p {}", path.display());
    std::fs::create_dir_all(path)?;
    Ok(())
}

/// Write content to a file. Logs at debug level.
pub fn write_file(path: &Path, content: &str) -> Result<(), Box<dyn std::error::Error>> {
    debug!("write {}", path.display());
    std::fs::write(path, content)?;
    Ok(())
}

/// Display a prompt, read a line from stdin, and log both together.
/// Returns the trimmed response.
///
/// The replay of prompt+answer is routed by where stdout goes:
///
/// - stdout captured (piped): replay at info, since the replay is
///   the captured transcript's only record of the exchange.
/// - stdout a terminal: replay at debug, because the terminal
///   already shows the live line (the stderr prompt plus the
///   user's keystroke echo) and an info replay prints the
///   question twice. The log file still captures debug.
pub fn prompt(msg: &str) -> Result<String, Box<dyn std::error::Error>> {
    use std::io::{IsTerminal, Write};
    eprint!("{msg}");
    std::io::stderr().flush()?;
    let mut response = String::new();
    std::io::stdin().read_line(&mut response)?;
    let trimmed = response.trim().to_string();
    if std::io::stdout().is_terminal() {
        debug!("{msg}{trimmed}");
    } else {
        info!("{msg}{trimmed}");
    }
    Ok(trimmed)
}

/// Whether stdin is a terminal.
///
/// A prompt on a non-tty stdin hangs on `read_line` rather than
/// failing, so a command that is about to ask something tests this
/// first and errors instead. It sits here with [`prompt`], since
/// every prompting command needs it.
pub fn is_stdin_tty() -> bool {
    use std::io::IsTerminal;
    std::io::stdin().is_terminal()
}

/// Lexically normalize a path: collapse `.` / `..` components
/// without touching disk. `std::fs::canonicalize` requires the
/// path to exist, and a destination init or clone is about to create
/// doesn't yet. A path that names a symlink's location this way must
/// match the one Claude Code derives from the real working directory,
/// which carries neither.
pub fn normalize_path(p: &Path) -> PathBuf {
    let mut out: Vec<std::path::Component> = Vec::new();
    for comp in p.components() {
        match comp {
            std::path::Component::ParentDir => {
                let pop = matches!(
                    out.last(),
                    Some(std::path::Component::Normal(_)) | Some(std::path::Component::CurDir)
                );
                if pop {
                    out.pop();
                } else {
                    out.push(comp);
                }
            }
            std::path::Component::CurDir => {}
            other => out.push(other),
        }
    }
    out.iter().collect()
}

/// Wrap text in ANSI bold escape codes.
pub fn bold(s: &str) -> String {
    format!("\x1b[1m{s}\x1b[0m")
}

/// Bold only the first line of a multi-line string.
pub fn bold_first_line(s: &str) -> String {
    if let Some(pos) = s.find('\n') {
        format!("\x1b[1m{}\x1b[0m{}", &s[..pos], &s[pos..])
    } else {
        bold(s)
    }
}

/// Indent all lines after the first by `n` spaces.
///
/// Returns the string unchanged if `n == 0` or there is only one line.
pub fn indent_body(s: &str, n: usize) -> String {
    if n == 0 {
        return s.to_string();
    }
    let pad = " ".repeat(n);
    let mut lines = s.lines();
    let mut result = match lines.next() {
        Some(first) => first.to_string(),
        None => return String::new(),
    };
    for line in lines {
        result.push('\n');
        if !line.is_empty() {
            result.push_str(&pad);
        }
        result.push_str(line);
    }
    result
}

/// Extract the ochid trailer value from a commit description, if
/// present: the shared string-level parser over the commit's
/// description (the last trailer on a multi-ochid commit, matching
/// this function's previous reverse scan).
pub fn extract_ochid(commit: &Commit) -> Option<String> {
    crate::desc_helpers::extract_ochid_from_desc(commit.description())
}

/// Local bookmark names pointing exactly at `commit_id`, space-separated.
///
/// Returns an empty string when no local bookmark targets the commit. Remote
/// bookmarks are not included: that's a separate display concern.
pub fn format_bookmarks_at(repo: &Arc<ReadonlyRepo>, commit_id: &CommitId) -> String {
    let view = repo.view();
    let names: Vec<String> = view
        .local_bookmarks_for_commit(commit_id)
        .map(|(name, _)| name.as_str().to_string())
        .collect();
    names.join(" ")
}

/// Format: changeID ochid(padded) [bookmarks |] first-line.
///
/// ochid column is left-padded to `width` characters. If no ochid, a blank
/// placeholder of that width is used. When `bookmarks` is non-empty it is
/// inserted before the title with a `|` separator (mirroring jj's
/// `Parent commit (@-): <chid> <hash> <bookmark> | <title>` style).
pub fn format_commit_with_ochid(commit: &Commit, width: usize, bookmarks: &str) -> String {
    let change_hex = encode_reverse_hex(commit.change_id().as_bytes());
    let change_short = &change_hex[..change_hex.len().min(12)];
    let ochid = extract_ochid(commit)
        .map(|o| crate::desc_helpers::ochid_for_display(&o))
        .unwrap_or_default(); // OK: no ochid trailer -> empty string
    let first_line = commit.description().lines().next().unwrap_or(""); // OK: obvious
    let title = if first_line.is_empty() {
        "(no description set)"
    } else {
        first_line
    };
    if bookmarks.is_empty() {
        format!("{change_short}  {ochid:<width$}  {title}")
    } else {
        format!("{change_short}  {ochid:<width$}  {bookmarks} | {title}")
    }
}

/// Format: just the short changeID.
pub fn format_chid(commit: &Commit) -> String {
    let change_hex = encode_reverse_hex(commit.change_id().as_bytes());
    change_hex[..change_hex.len().min(12)].to_string()
}

/// Format: changeID commitID [bookmarks |] first-line (single line).
///
/// When `bookmarks` is non-empty it is inserted before the title with a `|`
/// separator (mirroring jj's `<chid> <hash> <bookmark> | <title>` style).
pub fn format_commit_short(commit: &Commit, bookmarks: &str) -> String {
    let change_hex = encode_reverse_hex(commit.change_id().as_bytes());
    let change_short = &change_hex[..change_hex.len().min(12)];
    let commit_hex = commit.id().hex();
    let commit_short = &commit_hex[..commit_hex.len().min(12)];
    let first_line = commit.description().lines().next().unwrap_or(""); // OK: obvious
    let title = if first_line.is_empty() {
        "(no description set)"
    } else {
        first_line
    };
    if bookmarks.is_empty() {
        format!("{change_short} {commit_short} {title}")
    } else {
        format!("{change_short} {commit_short} {bookmarks} | {title}")
    }
}

/// Format: changeID commitID [bookmarks |] first-line, then remaining description lines.
///
/// Same header rules as `format_commit_short`, body lines follow unchanged.
pub fn format_commit_full(commit: &Commit, bookmarks: &str) -> String {
    let change_hex = encode_reverse_hex(commit.change_id().as_bytes());
    let change_short = &change_hex[..change_hex.len().min(12)];
    let commit_hex = commit.id().hex();
    let commit_short = &commit_hex[..commit_hex.len().min(12)];
    let desc = commit.description();
    if desc.is_empty() {
        return if bookmarks.is_empty() {
            format!("{change_short} {commit_short} (no description set)")
        } else {
            format!("{change_short} {commit_short} {bookmarks} | (no description set)")
        };
    }
    let mut lines = desc.lines();
    let first_line = lines.next().unwrap_or(""); // OK: obvious
    let mut result = if bookmarks.is_empty() {
        format!("{change_short} {commit_short} {first_line}")
    } else {
        format!("{change_short} {commit_short} {bookmarks} | {first_line}")
    };
    for line in lines {
        result.push('\n');
        result.push_str(line);
    }
    result
}

/// Collect commit IDs for `..x..` (both directions) or any dot notation.
///
/// Returns `(commit_ids, anchor_index)`: the IDs in display order
/// (descendants closest to anchor, anchor, ancestors closest to anchor)
/// and the index of the anchor commit within the list.
///
/// - `desc_count`: `Some(n)` = n closest descendants, `None` = all, `Some(0)` = none
/// - `anc_count`: `Some(n)` = n closest ancestors, `None` = all, `Some(0)` = none
pub fn collect_ids(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    rev: &str,
    desc_count: Option<usize>,
    anc_count: Option<usize>,
) -> Result<(Vec<CommitId>, usize), Box<dyn std::error::Error>> {
    let anchor_ids = resolve_revset(workspace, repo, rev)?;
    if anchor_ids.is_empty() {
        return Err(format!("no commit found for revision '{rev}'").into());
    }
    let anchor_id = &anchor_ids[0];
    let root_commit_id = repo.store().root_commit_id().clone();

    // Descendants (closest to anchor)
    let mut desc_ids: Vec<CommitId> = Vec::new();
    if desc_count != Some(0) {
        let descendant_ids = resolve_revset(workspace, repo, &format!("{rev}::"))?;
        desc_ids = descendant_ids
            .into_iter()
            .filter(|id| *id != root_commit_id && *id != *anchor_id)
            .collect();
        if let Some(n) = desc_count {
            let start = desc_ids.len().saturating_sub(n);
            desc_ids = desc_ids[start..].to_vec();
        }
    }

    // Ancestors (closest to anchor)
    let mut anc_ids: Vec<CommitId> = Vec::new();
    if anc_count != Some(0) {
        let ancestor_ids = resolve_revset(workspace, repo, &format!("::{rev}"))?;
        let limit = anc_count.unwrap_or(usize::MAX); // OK: no --ancestors limit -> unbounded
        let mut count = 0;
        for commit_id in ancestor_ids {
            if commit_id == root_commit_id || commit_id == *anchor_id {
                continue;
            }
            anc_ids.push(commit_id);
            count += 1;
            if count >= limit {
                break;
            }
        }
    }

    let anchor_index = desc_ids.len();
    let mut result = desc_ids;
    result.push(anchor_id.clone());
    result.extend(anc_ids);
    Ok((result, anchor_index))
}

/// Header style between repos in multi-repo output.
#[derive(Debug, Clone)]
pub enum Header {
    /// Show `deco path deco` header per repo.
    Label(String),
    /// No header at all.
    None,
}

/// Resolve `-l` / `-L` flags into a `Header`.
///
/// `-L` (no header) takes precedence over `-l` (label decoration).
pub fn resolve_header(label: &str, suppress: bool) -> Header {
    if suppress {
        Header::None
    } else {
        Header::Label(label.to_string())
    }
}

/// Run a closure once per resolved repo, with optional header decoration between repos.
///
/// Takes an already-resolved `&[PathBuf]`: the caller is responsible
/// for any flag-driven expansion (see `resolve_repos`). Continues past
/// errors, printing them to stderr, and returns an error if any
/// repo's body failed.
pub fn for_each_repo<F>(
    repos: &[PathBuf],
    header: &Header,
    mut body: F,
) -> Result<(), Box<dyn std::error::Error>>
where
    F: FnMut(&Workspace, &Arc<ReadonlyRepo>) -> Result<(), Box<dyn std::error::Error>>,
{
    let multi = repos.len() > 1;
    let mut first = true;
    let mut errors: Vec<String> = Vec::new();

    for repo_path in repos {
        if multi {
            match header {
                Header::Label(deco) => {
                    if !first {
                        info!("");
                    }
                    info!(
                        "{}",
                        bold(&format!("{deco} {} {deco}", repo_path.display()))
                    );
                }
                Header::None => {}
            }
        }
        first = false;

        match load_repo(repo_path) {
            Ok((workspace, repo)) => {
                if let Err(e) = body(&workspace, &repo) {
                    error!("({}): {e}", repo_path.display());
                    errors.push(format!("{}: {e}", repo_path.display()));
                }
            }
            Err(e) => {
                error!("({}): {e}", repo_path.display());
                errors.push(format!("{}: {e}", repo_path.display()));
            }
        }
    }

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!("{} repo(s) had errors", errors.len()).into())
    }
}

pub fn load_repo(
    path: &Path,
) -> Result<(Workspace, Arc<ReadonlyRepo>), Box<dyn std::error::Error>> {
    let config = StackedConfig::with_defaults();
    let settings = UserSettings::from_config_and_home_dir(config, home_dir())?;
    let store_factories = default_backend_factories();
    let working_copy_factories = default_working_copy_factories();

    let workspace = load_workspace(&settings, path, &store_factories, &working_copy_factories)?;
    let repo = workspace.load_at_head().block_on()?;

    Ok((workspace, repo))
}

/// The entries `before` and `after` differ in, files only, a changed
/// directory read as its files, in path order: jj-lib's diff is a
/// stream, read here to its end one entry at a time, since every
/// caller walks it in a plain loop.
pub fn tree_diff(before: &MergedTree, after: &MergedTree) -> impl Iterator<Item = TreeDiffEntry> {
    futures::executor::block_on_stream(before.diff(after, &EverythingMatcher))
}

/// Load the workspace at `path`: jj-lib loads a workspace by a
/// loader its factory makes for the path, and the default factory
/// reads the on-disk format every workspace of ours has.
pub fn load_workspace(
    settings: &UserSettings,
    path: &Path,
    store_factories: &StoreFactories,
    working_copy_factories: &WorkingCopyFactories,
) -> Result<Workspace, WorkspaceLoadError> {
    DefaultWorkspaceLoaderFactory.create(path)?.load(
        settings,
        store_factories,
        working_copy_factories,
    )
}

/// Parse and evaluate a revset string, returning commit IDs.
pub fn resolve_revset(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    revset_str: &str,
) -> Result<Vec<CommitId>, Box<dyn std::error::Error>> {
    resolve_revset_with(workspace, repo, revset_str, &RevsetAliasesMap::new())
}

/// The commits of `revset`, a jj revset the user typed, in jj's order,
/// the newest first, as `jj log --no-graph` prints them.
///
/// - The revset is handed to jj-lib as written. It is resolved with
///   jj's aliases and the user's email, so `trunk()`, `immutable()`, and
///   `mine()` select what they select in `jj`.
/// - `limit` caps the list at its first commits, as `jj log -n` does.
///   `None` is no cap.
/// - The root commit is listed when the revset holds it, as in `jj`.
/// - An empty revset is an empty list, and a revset jj cannot parse or
///   resolve is jj's error.
pub fn revset_ids(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    revset: &str,
    limit: Option<usize>,
) -> Result<Vec<CommitId>, Box<dyn std::error::Error>> {
    let user = crate::jj::session::user_revset_context(workspace.repo_path())?;
    let resolved = resolve(workspace, repo, revset, &user.aliases, &user.email)?;
    let evaluated = resolved.evaluate()?;

    let mut commit_ids = Vec::new();
    let mut stream = evaluated.commit_change_ids();
    while limit.is_none_or(|n| commit_ids.len() < n) {
        let Some(result) = stream.next().block_on() else {
            break;
        };
        let (commit_id, _change_id) = result?;
        commit_ids.push(commit_id);
    }
    Ok(commit_ids)
}

/// The working copy's commit in `repo`, `@`, which a listing marks.
/// `None` when the workspace has none.
pub fn working_copy_id(workspace: &Workspace, repo: &Arc<ReadonlyRepo>) -> Option<CommitId> {
    repo.view()
        .get_wc_commit_id(workspace.workspace_name())
        .cloned()
}

/// `resolve_revset` with `aliases` defined, for a revset that names
/// one of jj's aliases, such as `immutable()`.
pub fn resolve_revset_with(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    revset_str: &str,
    aliases: &RevsetAliasesMap,
) -> Result<Vec<CommitId>, Box<dyn std::error::Error>> {
    let resolved = resolve(workspace, repo, revset_str, aliases, "")?;
    let revset = resolved.evaluate()?;

    let mut commit_ids = Vec::new();
    let mut stream = revset.commit_change_ids();
    while let Some(result) = stream.next().block_on() {
        let (commit_id, _change_id) = result?;
        commit_ids.push(commit_id);
    }
    Ok(commit_ids)
}

/// Parse and resolve a revset string to its expression, the form an
/// annotator takes as its domain, without evaluating it.
///
/// The expression alone drops the repos an `at_operation()` brings
/// into context, so it is for a revset that names none.
pub fn resolve_expression(
    workspace: &Workspace,
    repo: &Arc<ReadonlyRepo>,
    revset_str: &str,
) -> Result<Arc<ResolvedRevsetExpression>, Box<dyn std::error::Error>> {
    Ok(
        resolve(workspace, repo, revset_str, &RevsetAliasesMap::new(), "")?
            .into_inner()
            .0,
    )
}

/// Parse and resolve a revset string against `repo`, with
/// `aliases_map` defined, ready to evaluate. `user_email` is the email
/// `mine()` matches, empty for a revset the tool builds, which names
/// no `mine()`.
fn resolve<'a>(
    workspace: &Workspace,
    repo: &'a Arc<ReadonlyRepo>,
    revset_str: &str,
    aliases_map: &RevsetAliasesMap,
    user_email: &str,
) -> Result<ResolvedRevset<'a>, Box<dyn std::error::Error>> {
    let fileset_aliases_map = FilesetAliasesMap::new();
    let extensions = RevsetExtensions::default();
    let workspace_root = workspace.workspace_root().to_path_buf();
    let path_converter = RepoPathUiConverter::Fs {
        cwd: workspace_root.clone(),
        base: workspace_root,
    };
    let workspace_name = workspace.workspace_name();
    let workspace_ctx = RevsetWorkspaceContext {
        path_converter: &path_converter,
        workspace_name,
    };
    // A colocated repo's `@git` refs mirror the local bookmarks, so
    // `remote_bookmarks()` leaves them out, as the jj CLI's does:
    // counted, a bookmark moved only locally reads as published.
    let default_ignored_remote = jj_lib::git::get_git_backend(repo.store())
        .is_ok()
        .then_some(jj_lib::git::REMOTE_NAME_FOR_LOCAL_GIT_REPO);
    let context = RevsetParseContext {
        aliases_map,
        local_variables: HashMap::new(),
        user_email,
        current_time: jiff::Timestamp::now().to_zoned_datetime(jiff::tz::TimeZone::UTC),
        default_ignored_remote,
        fileset_aliases_map: &fileset_aliases_map,
        extensions: &extensions,
        workspace: Some(workspace_ctx),
    };

    let mut diagnostics = RevsetDiagnostics::new();
    let expression = jj_lib::revset::parse(&mut diagnostics, revset_str, &context)?;

    let no_extensions: &[Box<dyn jj_lib::revset::SymbolResolverExtension>] = &[];
    let symbol_resolver = SymbolResolver::new(repo.as_ref(), no_extensions);
    Ok(expression
        .resolve_user_expression(repo.as_ref(), &symbol_resolver)
        .block_on()?)
}

/// Verify all remote refs for `bookmark` in `repo` are tracked.
///
/// Returns `Err` with the exact `jj bookmark track ...` remediation command if
/// any non-tracking remote ref is found. Used as a preflight by repo-modifying
/// commands (sync, push, squash-push) and as a post-condition assertion by setup
/// commands (init, clone, test-fixture).
pub fn verify_tracking(repo: &Path, bookmark: &str) -> Result<(), Box<dyn std::error::Error>> {
    if let Some(remote) = crate::jj::non_tracking_remote_of(repo, bookmark)? {
        let repo_str = repo.to_string_lossy();
        return Err(format!(
            "bookmark '{bookmark}' has non-tracking remote '{bookmark}@{remote}', \
             run `jj bookmark track {bookmark} --remote={remote} -R {repo_str}` to fix"
        )
        .into());
    }
    Ok(())
}

/// Who answers a push that would be forced, a published commit
/// rewritten.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForcedPush {
    /// The `--yes` flag: answered yes in advance.
    Yes,
    /// Asked at a terminal, refused without one.
    Ask,
    /// Refused: a Land, and a stage whose caller has already asked.
    Refuse,
}

/// Why pushing `rev` as `bookmark` would be forced: `None` when origin
/// has no `bookmark` or `rev` descends from `bookmark@origin`.
pub fn forced_bookmark_push(
    repo: &Path,
    bookmark: &str,
    rev: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let remote = format!("{bookmark}@origin");
    if !crate::jj::rev_exists(repo, &remote)? {
        return Ok(None);
    }
    if crate::jj::matches(repo, &format!("{remote}::({rev})"))? {
        return Ok(None);
    }
    Ok(Some(format!("{remote} is not an ancestor of '{rev}'")))
}

/// Answer a push of `bookmark` that would be forced, since `why`, as
/// `forced` says: `Yes` passes, `Refuse` is an error, and `Ask` prompts
/// at a terminal, an error without one or on a decline. Called before
/// anything changes, so every error leaves the repos as they were.
pub fn confirm_forced_push(
    cmd: &str,
    bookmark: &str,
    why: &str,
    forced: ForcedPush,
    stdin_is_tty: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let refused = format!("{cmd}: the push of '{bookmark}' would be forced, since {why}");
    match forced {
        ForcedPush::Yes => {
            debug!("{cmd}: --yes confirms the forced push of '{bookmark}'");
            Ok(())
        }
        ForcedPush::Refuse => Err(format!(
            "{refused}, so nothing is changed: `vc-x1 push` and `vc-x1 squash-push` ask, \
             and their --yes rewrites it"
        )
        .into()),
        ForcedPush::Ask if !stdin_is_tty => Err(format!(
            "{refused}, so nothing is changed: --yes rewrites it, or run it at a terminal to be \
             asked"
        )
        .into()),
        ForcedPush::Ask => {
            let answer = prompt(&format!(
                "{cmd}: rewrite the published '{bookmark}@origin'? [y/N] "
            ))?;
            let normalized = answer.trim().to_ascii_lowercase();
            if normalized != "y" && normalized != "yes" {
                return Err(format!(
                    "{cmd}: declined the forced push of '{bookmark}' (got {answer:?})"
                )
                .into());
            }
            Ok(())
        }
    }
}

/// At-rest publish state of a bookmark vs its `@origin` counterpart.
#[derive(Debug, PartialEq, Eq)]
pub enum PublishState {
    /// Local bookmark and `bookmark@origin` point at the same commit.
    InSync,
    /// `bookmark@origin` does not exist: never pushed.
    NeverPushed,
    /// Local and origin point at different commits (full commit ids).
    Mismatch { local: String, remote: String },
}

/// Resolve the at-rest publish state of `bookmark` in `repo`.
///
/// A mismatch is a bookmark not yet published, as a Land made
/// locally leaves `main` until it is published, or origin moved out
/// from under us.
///
/// - Read-only: two facade commit-id lookups, nothing else.
/// - Errors when the local bookmark itself does not resolve.
pub fn bookmark_publish_state(
    repo: &Path,
    bookmark: &str,
) -> Result<PublishState, Box<dyn std::error::Error>> {
    let repo_str = repo.to_string_lossy();
    let commit_id = |rev: &str| crate::jj::cid_of(repo, rev);
    let local = commit_id(bookmark)
        .map_err(|e| format!("bookmark '{bookmark}' does not resolve in '{repo_str}': {e}"))?;
    // `present(...)` maps a nonexistent remote bookmark to an empty
    // result instead of a revset error.
    let remote = commit_id(&format!("present({bookmark}@origin)"))?;
    Ok(if remote.is_empty() {
        PublishState::NeverPushed
    } else if local == remote {
        PublishState::InSync
    } else {
        PublishState::Mismatch { local, remote }
    })
}

/// Verify the bot repo's `bookmark` is published at origin.
///
/// Error-raising wrapper over [`bookmark_publish_state`], used by
/// `check agent` and push preflight. Fixes nothing (decided
/// 2026-07-15: no automatic fixing): the error names the
/// `vc-x1 squash-push` resolution and the caller stops.
pub fn verify_bot_published(
    bot_repo: &Path,
    bookmark: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    let repo_str = bot_repo.to_string_lossy();
    match bookmark_publish_state(bot_repo, bookmark)? {
        PublishState::InSync => Ok(()),
        PublishState::NeverPushed => Err(format!(
            "bot repo '{repo_str}': bookmark '{bookmark}' has never been pushed to origin, \
             publish it with `vc-x1 squash-push -s a -R {repo_str}`"
        )
        .into()),
        PublishState::Mismatch { local, remote } => Err(format!(
            "bot repo '{repo_str}': '{bookmark}' is at {} here and {} on origin, so it is not \
             published: publish it with `vc-x1 squash-push -s a -R {repo_str}`, then retry",
            &local[..local.len().min(12)],
            &remote[..remote.len().min(12)]
        )
        .into()),
    }
}

/// Resolve a `[repos]` registry value against the directory of the
/// config file that states it.
///
/// - relative value -> joined onto `cfg_dir` (the standard
///   file-relative rule).
/// - absolute value -> taken as-is (allowed but discouraged, it
///   commits one machine's layout).
pub fn resolve_repo_path(cfg_dir: &Path, value: &str) -> PathBuf {
    let p = Path::new(value);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        cfg_dir.join(p)
    }
}

/// True when `dir` is a workspace's bot repo.
///
/// Side detection is by *self-resolution*: `dir` is the bot side
/// iff its own instance config's `repos.agent-dir` resolves
/// (file-relative) back to `dir` itself: the entry that names the
/// config's own directory names the side. Paths are canonicalized so
/// relative forms and symlinked tempdirs compare correctly, and
/// anything unreadable is "not the bot side".
pub fn is_bot_dir(dir: &Path) -> bool {
    let Ok(dir) = dir.canonicalize() else {
        return false;
    };
    if let Ok(Some(cfg)) = crate::config_md::load(&dir)
        && let Some(bot) =
            toml_simple::toml_get(&cfg.map, "repos.agent-dir").filter(|v| !v.is_empty())
    {
        return resolve_repo_path(&dir, bot)
            .canonicalize()
            .is_ok_and(|p| p == dir);
    }
    false
}

/// Walk up from `start` to find the workspace root (the work repo).
///
/// The nearest ancestor with an instance config (either carrier,
/// see [`crate::config_md`]) decides: its `repos.work-dir`, resolved
/// file-relative, *is* the root: the walk finding the bot repo's
/// config first still lands on the work repo (its `work-dir` points
/// there), so the two sides need no nesting assumption. Returns
/// `None` if no config is found up to the filesystem root: the
/// caller is in a "plain old repo" (POR) with no vc-x1 workspace
/// metadata.
///
/// A config in an older form is found too, since the loader reads it
/// in today's ([`crate::config_renames`]).
pub fn find_workspace_root_from(start: &Path) -> Option<PathBuf> {
    let mut cur = start.to_path_buf();
    loop {
        match crate::config_md::load(&cur) {
            Ok(Some(cfg)) => {
                if let Some(work) = toml_simple::toml_get(&cfg.map, "repos.work-dir") {
                    let resolved = resolve_repo_path(&cur, work);
                    // OK: a declared-but-missing work dir surfaces at
                    // the resolvers' coherence checks, not here.
                    return Some(resolved.canonicalize().unwrap_or(resolved));
                }
            }
            // A present-but-unloadable config (both carriers on one
            // side, a bad fence) still marks the workspace: returning
            // `cur` lets the resolvers surface the load error instead
            // of silently degrading to POR.
            Err(_) => return Some(cur),
            Ok(None) => {}
        }
        cur = cur.parent()?.to_path_buf();
    }
}

/// Error fast on a config that fails to load (both carriers present, a
/// bad fence, a key set twice) or that has an empty `repos.work-dir`,
/// which every reader would silently misresolve.
///
/// Every resolver calls this first, so a broken config is one clear
/// error and not a workspace read wrong.
pub fn reject_legacy_config(dir: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let cfg = match crate::config_md::load(dir) {
        Ok(Some(cfg)) => cfg,
        Ok(None) => return Ok(()),
        Err(e) => return Err(e),
    };
    if toml_simple::toml_get(&cfg.map, "repos.work-dir").is_some_and(|w| w.is_empty()) {
        return Err(format!(
            "{}: repos.work-dir is empty: it must be a path \
             (relative to the config file's directory, e.g. \".\" in the \
             work repo); nothing was changed",
            cfg.path.display()
        )
        .into());
    }
    Ok(())
}

/// Cwd-anchored wrapper over [`find_workspace_root_from`].
pub fn find_workspace_root() -> Option<PathBuf> {
    let cur = std::env::current_dir().ok()?;
    find_workspace_root_from(&cur)
}

/// Resolve the workspace's default `--scope`.
///
/// Reads the workspace root's instance config's `repos.agent-dir`:
///
/// - dual workspace (non-empty `agent-dir`) -> `Scope([Work, Bot])`
/// - single-repo workspace (missing / empty `agent-dir`) ->
///   `Scope([Work])`
/// - POR (no `workspace_root`) -> `Scope([Work])`: `scope_to_repos`
///   resolves `Side::Work` to cwd's `.` when no root is given, so a
///   POR run still operates on the current directory.
pub fn default_scope(workspace_root: Option<&Path>) -> Scope {
    let Some(root) = workspace_root else {
        return Scope(vec![Side::Work]);
    };
    let cfg = match crate::config_md::load(root) {
        Ok(Some(c)) => c,
        _ => return Scope(vec![Side::Work]),
    };
    match toml_simple::toml_get(&cfg.map, "repos.agent-dir") {
        Some(v) if !v.is_empty() => Scope(vec![Side::Work, Side::Bot]),
        _ => Scope(vec![Side::Work]),
    }
}

/// Resolve a `Scope` to concrete repo paths.
///
/// - `Side::Work` -> `workspace_root` (or cwd's `.` when
///   `workspace_root` is None).
/// - `Side::Bot` -> the root config's `repos.agent-dir`, resolved
///   file-relative against the root.
///
/// Errors when `Side::Bot` is requested but the workspace doesn't
/// define one (POR or single-repo workspace).
pub fn scope_to_repos(
    scope: &Scope,
    workspace_root: Option<&Path>,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    if let Some(root) = workspace_root {
        reject_legacy_config(root)?;
    }
    let mut repos = Vec::new();
    for side in &scope.0 {
        match side {
            Side::Work => repos.push(
                workspace_root
                    .map(Path::to_path_buf)
                    .unwrap_or_else(|| PathBuf::from(".")),
            ),
            Side::Bot => {
                let root = workspace_root.ok_or(
                    "--scope=agent: not in a vc-x1 workspace (no instance config with a \
                     [repos] registry), drop --scope or use --scope=work",
                )?;
                let cfg = crate::config_md::load(root)?.ok_or_else(|| {
                    format!(
                        "--scope=agent: no vc-x1 config in '{}' \
                         ({} or {})",
                        root.display(),
                        crate::config_md::VC_CONFIG_MD,
                        VC_CONFIG_FILE
                    )
                })?;
                let bot = toml_simple::toml_get(&cfg.map, "repos.agent-dir")
                    .filter(|v| !v.is_empty())
                    .ok_or(
                        "--scope=agent: no bot repo configured. Add `agent-dir = \"...\"` to the \
                         [repos] registry to enable dual-repo operations",
                    )?;
                repos.push(resolve_repo_path(root, bot));
            }
        }
    }
    Ok(repos)
}

/// Resolve the repo on the *other* side of `repo`'s dual
/// workspace, or `None` when the workspace has no bot side.
///
/// The side-aware prelude for commands that scan whichever repo
/// they are pointed at (check desc / fix-desc): the workspace
/// root is found *from* `repo` rather than assumed to be it, the
/// coherence preflight runs against that root, and the answer is
/// the far side: the bot repo when `repo` sits on the work side,
/// the work repo when `repo` sits in the bot repo. The bot check
/// runs first because the bot dir nests inside the work repo, so
/// "under the root" alone cannot separate the sides. `Ok(None)`
/// means a POR / single-repo workspace, the caller's no-op case,
/// while a configured-but-broken bot side still errors via the
/// coherence preflight.
pub fn other_repo_path(repo: &Path) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    let start = repo
        .canonicalize()
        .map_err(|e| format!("other_repo_path: cannot resolve '{}' ({e})", repo.display()))?;
    let Some(root) = find_workspace_root_from(&start) else {
        return Ok(None);
    };
    match bot_repo_path(&root)? {
        Some(bot) => {
            let canon_bot = bot.canonicalize()?;
            Ok(Some(if start.starts_with(&canon_bot) {
                root
            } else {
                bot
            }))
        }
        None => Ok(None),
    }
}

/// Resolve the workspace's bot-repo path, or `None` when it has no
/// bot side.
///
/// The scope-aware resolver for callers that already hold the
/// workspace root ([`other_repo_path`] is the side-aware wrapper
/// for callers that hold an arbitrary repo path): topology comes
/// from `default_scope` (the workspace config), not a flag:
/// `Ok(None)` means a POR / single-repo workspace, the caller's
/// no-op case, while a configured-but-broken bot side still errors
/// via `scope_to_repos`.
pub fn bot_repo_path(workspace_root: &Path) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    match configured_bot_dir(workspace_root)? {
        Some(bot) => {
            verify_workspace_coherence(workspace_root, &bot)?;
            Ok(Some(bot))
        }
        None => Ok(None),
    }
}

/// The bot dir the workspace config *declares*: a pure config
/// read, no on-disk verification.
///
/// The pre-coherence half of [`bot_repo_path`], for callers that
/// resolve the dir before it exists (clone names the local clone
/// destination from the just-cloned work repo's config). `Ok(None)`
/// when the workspace declares no bot side.
pub fn configured_bot_dir(
    workspace_root: &Path,
) -> Result<Option<PathBuf>, Box<dyn std::error::Error>> {
    reject_legacy_config(workspace_root)?;
    if !default_scope(Some(workspace_root)).has_bot() {
        return Ok(None);
    }
    let repos = scope_to_repos(&Scope(vec![Side::Bot]), Some(workspace_root))?;
    match repos.as_slice() {
        [bot] => Ok(Some(bot.clone())),
        other => Err(format!(
            "configured_bot_dir: expected one repo from scope_to_repos, got {}",
            other.len()
        )
        .into()),
    }
}

/// The agent-repo's remote name the workspace config declares
/// (`[remote] agent-repo`): a pure config read, no verification.
///
/// `Ok(None)` when the key is absent, which is how a workspace
/// created before the key says so. The caller then derives the name
/// from the agent dir (see [`crate::url::derive_agent_repo`]). A
/// workspace with no config at all answers the same way, since it
/// declares nothing either.
pub fn configured_agent_repo(
    workspace_root: &Path,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(workspace_root)? else {
        return Ok(None);
    };
    Ok(crate::toml_simple::toml_get(&cfg.map, "remote.agent-repo").cloned())
}

/// The config key holding a side's former remote URLs,
/// `remote.work-former` or `remote.agent-former`.
pub fn former_key(agent: bool) -> &'static str {
    if agent {
        "remote.agent-former"
    } else {
        "remote.work-former"
    }
}

/// The former remote URLs the workspace config at `workspace_root`
/// records for one side, oldest first, in the `orepo:` form, empty when
/// it records none ([`former_key`]).
pub fn configured_formers(
    workspace_root: &Path,
    agent: bool,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let Some(cfg) = crate::config_md::load(workspace_root)? else {
        return Ok(Vec::new());
    };
    Ok(crate::toml_simple::toml_get_list(&cfg.map, former_key(agent))?.unwrap_or_default())
}

/// Resolve the bot repo of a workspace that *requires* one.
///
/// The dual-only sibling of [`bot_repo_path`] for operations that
/// make no sense without a bot side (push): `None` becomes a loud
/// error instead of a no-op signal.
pub fn require_bot_dir(workspace_root: &Path) -> Result<PathBuf, Box<dyn std::error::Error>> {
    bot_repo_path(workspace_root)?.ok_or_else(|| {
        format!(
            "{}'s config declares no bot repo (`repos.agent-dir`): \
             this operation requires a dual workspace",
            workspace_root.display()
        )
        .into()
    })
}

/// Dual-mode entry preflight: verify the two repos' recorded
/// topology agrees before any operation acts on it.
///
/// Checks, in order, erroring with everything known and changing
/// nothing (the dual-preflight principle, 2026-07-23):
///
/// - the bot dir exists (and is a directory).
/// - its `.vc-config.toml` loads.
/// - **resolved agreement**: each side's declared `[repos]` pair,
///   resolved file-relative and canonicalized, names the same two
///   directories (the file-relative schema makes the raw blocks
///   asymmetric by design, so agreement is checked on resolved
///   reality, not spelling).
/// - **self-identification**: each config's own directory sits at
///   its side's key (root's `work-dir`, bot's `agent-dir`): agreement
///   alone can't catch both sides naming the same wrong pair.
///
/// Mid-flight surprises stay per-operation concerns, while this
/// gates *entry* at the one topology resolver.
fn verify_workspace_coherence(root: &Path, bot: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if !bot.is_dir() {
        return Err(format!(
            "workspace incoherent: {}/.vc-config.toml declares bot repo '{}', \
             but that directory does not exist, fix the `agent-dir` value or \
             restore the directory; nothing was changed",
            root.display(),
            bot.display()
        )
        .into());
    }
    let root_cfg = crate::config_md::load(root)?.ok_or_else(|| {
        format!(
            "workspace incoherent: no vc-x1 config found in '{}'; \
             nothing was changed",
            root.display()
        )
    })?;
    let bot_cfg = match crate::config_md::load(bot) {
        Ok(Some(cfg)) => cfg,
        Ok(None) => {
            return Err(format!(
                "workspace incoherent: bot repo '{}' has no vc-x1 config \
                 ({} or {VC_CONFIG_FILE}): both sides must carry a [repos] \
                 registry naming the same directories; nothing was changed",
                bot.display(),
                crate::config_md::VC_CONFIG_MD
            )
            .into());
        }
        Err(e) => {
            return Err(format!(
                "workspace incoherent: bot repo '{}' has no readable config \
                 ({e}): both sides must carry a [repos] registry naming the \
                 same directories; nothing was changed",
                bot.display()
            )
            .into());
        }
    };
    let (root_pair, bot_pair) = (
        resolved_repos_pair(root, &root_cfg)?,
        resolved_repos_pair(bot, &bot_cfg)?,
    );
    if root_pair != bot_pair {
        return Err(format!(
            "workspace incoherent: the two sides' [repos] registries resolve to \
             different directories: they must name the same work/bot pair; \
             nothing was changed\n\
             {}: work={}, bot={}\n\
             {}: work={}, bot={}",
            root_cfg.path.display(),
            root_pair.0.display(),
            root_pair.1.display(),
            bot_cfg.path.display(),
            bot_pair.0.display(),
            bot_pair.1.display()
        )
        .into());
    }
    // Self-identification: agreement alone can't catch both sides
    // naming the same *wrong* pair: each config's own directory
    // must sit at its side's key.
    let canon_root = root.canonicalize()?;
    if root_pair.0 != canon_root {
        return Err(format!(
            "workspace incoherent: {}'s `repos.work-dir` resolves to \
             '{}', not to the workspace root itself: the work side's own entry \
             must name its own directory; nothing was changed",
            root_cfg.path.display(),
            root_pair.0.display()
        )
        .into());
    }
    let canon_bot = bot.canonicalize()?;
    if bot_pair.1 != canon_bot {
        return Err(format!(
            "workspace incoherent: {}'s `repos.agent-dir` resolves to \
             '{}', not to the bot repo itself: the bot side's own entry must \
             name its own directory; nothing was changed",
            bot_cfg.path.display(),
            bot_pair.1.display()
        )
        .into());
    }
    Ok(())
}

/// Resolve and canonicalize one side's declared `[repos]` pair.
///
/// The per-side half of the resolved-agreement check: reads
/// `repos.work-dir` / `repos.agent-dir` from `cfg` (the config loaded at
/// `cfg_dir`), resolves each file-relative, and canonicalizes:
/// a missing key or unresolvable directory is its own coherence
/// error.
fn resolved_repos_pair(
    cfg_dir: &Path,
    cfg: &crate::config_md::VcConfig,
) -> Result<(PathBuf, PathBuf), Box<dyn std::error::Error>> {
    let resolve = |key: &str| -> Result<PathBuf, Box<dyn std::error::Error>> {
        let value = toml_simple::toml_get(&cfg.map, key)
            .filter(|v| !v.is_empty())
            .ok_or_else(|| {
                format!(
                    "workspace incoherent: {} has no `{key}` in its \
                     [repos] registry: both sides must declare the work/bot pair; \
                     nothing was changed",
                    cfg.path.display()
                )
            })?;
        resolve_repo_path(cfg_dir, value)
            .canonicalize()
            .map_err(|e| {
                format!(
                    "workspace incoherent: {}'s `{key}` (\"{value}\") does \
                 not resolve to an existing directory ({e}); nothing was changed",
                    cfg.path.display()
                )
                .into()
            })
    };
    Ok((resolve("repos.work-dir")?, resolve("repos.agent-dir")?))
}

/// Resolve `CommonArgs.repo` + `CommonArgs.scope` into concrete repo paths.
///
/// The four `CommonArgs` consumers (`chid` / `desc` / `list` / `show`)
/// call this at the start of their body to translate the clap surface
/// into the `&[PathBuf]` that `for_each_repo` iterates, and `sync`
/// calls it for the same pair of flags, so no flags means `.` to all
/// five. Behavior matches
/// today's defaults plus a composing rule for the new `--scope` flag:
///
/// - neither flag -> `[.]` (today's no-arg default).
/// - `-R PATH` alone -> `[PATH]` (today's `-R <path>` behavior,
///   workspace context not consulted).
/// - `-s ROLES` alone -> resolves against `find_workspace_root()`:
///   the surrounding workspace if there is one, else POR
///   (`Side::Work` -> `.`, `Side::Bot` -> error).
/// - `-R PATH -s ROLES` -> resolves with `PATH` as the workspace root
///   (overrides `find_workspace_root`). This is the composing case:
///   e.g. `chid -R ../foo -s bot` queries `../foo/.claude`.
///
/// `--scope` is keyword-only (`work|agent|work,agent|agent,work`), and
/// path-based single-repo operation routes through `-R/--repo`.
pub fn resolve_repos(
    repo: Option<&Path>,
    scope: Option<&Scope>,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    match (repo, scope) {
        (None, None) => Ok(vec![PathBuf::from(".")]),
        (Some(p), None) => Ok(vec![p.to_path_buf()]),
        (Some(p), Some(s)) => scope_to_repos(s, Some(p)),
        (None, Some(s)) => scope_to_repos(s, find_workspace_root().as_deref()),
    }
}

/// The short scope letter a `Scope` is spelled by in the write
/// commands' errors, `w`, `a`, or `b`.
fn scope_letter(scope: &Scope) -> &'static str {
    if scope.is_both() {
        "b"
    } else if scope.has_bot() {
        "a"
    } else {
        "w"
    }
}

/// Resolve a command's `-s`, given or defaulted, and optional `-R` into the
/// repos it acts on, in scope order ([`RepoScope`]). `-R` is only
/// ever where, and the cwd without it. The write commands' resolver,
/// and every repo command's once the sweep reaches it.
///
/// - `Sides`: the start is anywhere in a dual workspace, its root
///   or either repo, and the sides come from the root's config as
///   [`scope_to_repos`] resolves them. Outside a workspace it is an
///   error naming `-s p`.
/// - `Por`: the start is the repo itself, which must be no side of
///   a dual workspace: a plain commit on a side is an unpaired
///   commit, which is what `-s` exists to prevent, so
///   the error names the side and the scope to use. A repo under a
///   workspace's tree that is neither side is plain.
pub fn resolve_scoped_repos(
    scope: &RepoScope,
    repo: Option<&Path>,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let start = match repo {
        Some(p) => p
            .canonicalize()
            .map_err(|e| format!("-R '{}': {e}", p.display()))?,
        None => std::env::current_dir()?,
    };
    match scope {
        RepoScope::Sides(sides) => {
            let root = find_workspace_root_from(&start).ok_or_else(|| {
                format!(
                    "-s {}: '{}' is not in a vc-x1 workspace (no {} with a [repos] registry \
                     up the tree). A plain repo is `-s p`",
                    scope_letter(sides),
                    start.display(),
                    crate::config_md::VC_CONFIG_MD
                )
            })?;
            scope_to_repos(sides, Some(&root))
        }
        RepoScope::Por => {
            if let Some(root) = find_workspace_root_from(&start) {
                reject_legacy_config(&root)?;
                // A side only when the config declares an agent: a
                // single-repo workspace, a work config with no
                // `repos.agent-dir`, is a plain repo for `p`.
                let bot = configured_bot_dir(&root)?;
                let is_bot = bot
                    .as_ref()
                    .and_then(|b| b.canonicalize().ok())
                    .is_some_and(|b| b == start);
                let side = if start == root && bot.is_some() {
                    Some(("work", "w"))
                } else if is_bot {
                    Some(("agent", "a"))
                } else {
                    None
                };
                if let Some((side, letter)) = side {
                    return Err(format!(
                        "-s p: '{}' is the {side} side of the dual workspace at '{}': \
                         use `-s {letter}`, or `-s b` for both sides",
                        start.display(),
                        root.display()
                    )
                    .into());
                }
            }
            Ok(vec![start])
        }
    }
}

/// The scope a command takes when `-s` is not given: `b` when it runs
/// in either side of a dual workspace, and `p` anywhere else, a plain
/// repo, a single-repo workspace, or a repo nested in a workspace's
/// tree that is neither side, so a default never reaches past the repo
/// the command is run in. The start is `-R`'s path, else the cwd.
///
/// A start that cannot be read defaults to `p`, and the resolver
/// behind the command reports the path.
///
/// `dual` is the sides a dual workspace defaults to, `b` for most, and
/// `w` for `merge`, which offers no `b`, and `bookmark`'s verbs, the
/// work repo being where a cycle's bookmarks live.
pub fn default_repo_scope(repo: Option<&Path>, dual: &[Side]) -> RepoScope {
    let start = match repo {
        Some(p) => p.canonicalize().ok(),
        None => std::env::current_dir().ok(),
    };
    let Some(start) = start else {
        return RepoScope::Por;
    };
    let Some(root) = find_workspace_root_from(&start) else {
        return RepoScope::Por;
    };
    let Ok(Some(bot)) = configured_bot_dir(&root) else {
        return RepoScope::Por;
    };
    // The repo the start is in, the nearest directory up holding a
    // `.jj` or `.git`, is the side the command acts from.
    let Some(enclosing) = start
        .ancestors()
        .find(|d| d.join(".jj").exists() || d.join(".git").exists())
    else {
        return RepoScope::Por;
    };
    let same = |p: &Path| p.canonicalize().is_ok_and(|p| p == enclosing);
    if same(&root) || same(&bot) {
        RepoScope::Sides(Scope(dual.to_vec()))
    } else {
        RepoScope::Por
    }
}

/// The scope `-s` names, or the default when it is not given
/// ([`default_repo_scope`]), the default said by `info!` under the
/// command's name so a default is never silent.
pub fn scope_or_default(given: Option<&RepoScope>, repo: Option<&Path>, cmd: &str) -> RepoScope {
    scope_or_default_dual(given, repo, cmd, &[Side::Work, Side::Bot])
}

/// [`scope_or_default`] with the sides a dual workspace defaults to
/// given ([`default_repo_scope`]).
pub fn scope_or_default_dual(
    given: Option<&RepoScope>,
    repo: Option<&Path>,
    cmd: &str,
    dual: &[Side],
) -> RepoScope {
    if let Some(s) = given {
        return s.clone();
    }
    let s = default_repo_scope(repo, dual);
    let letter = match &s {
        RepoScope::Sides(sides) => scope_letter(sides),
        RepoScope::Por => "p",
    };
    info!("{cmd}: -s {letter}, the default");
    s
}

/// Resolved shared params for the read-only commit-query subcommands
/// (`chid` / `desc` / `list` / `show`). Built once at the binary edge
/// from `CommonArgs` via `TryFrom`, and each subcommand's `XxxParams`
/// embeds this.
///
/// - `revset`: the jj revset `-r` gave, as written, or the command's
///   default.
/// - `limit`: `-n`, the most commits printed, `None` for all.
/// - `header`: resolved inter-repo `Header` (label vs none).
/// - `repos`: resolved repo paths (`-R` + `-s` -> `Vec<PathBuf>`).
#[derive(Debug)]
pub struct CommonParams {
    pub revset: String,
    pub limit: Option<usize>,
    pub header: Header,
    pub repos: Vec<PathBuf>,
}

impl CommonParams {
    /// Resolve clap `CommonArgs` into clap-free `CommonParams`: run
    /// `resolve_header` / `resolve_repos` at the binary edge.
    ///
    /// `default_revset` is the revset used when `-r` is not given:
    /// `::@` for `list`, so `list -n 4` is `@` and three ancestors, and
    /// `@` for the commands that print one commit. Fallible because
    /// `resolve_repos` can fail (workspace lookup, path issues).
    pub fn new(a: &CommonArgs, default_revset: &str) -> Result<Self, String> {
        let header = resolve_header(&a.label, a.no_label);
        let repos = a.resolve_repos().map_err(|e| e.to_string())?;
        Ok(CommonParams {
            revset: a
                .revision
                .clone()
                .unwrap_or_else(|| default_revset.to_string()),
            limit: a.limit,
            header,
            repos,
        })
    }
}

#[cfg(test)]
mod tests;
