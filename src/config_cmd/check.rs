//! The `config check` subcommand: check a workspace's config
//! files against the schema, their own links, the structural key
//! every instance config carries, and the agent-repo's remote.
//!
//! Six checks:
//!
//! - no key is set more than once, each one that is a finding naming
//!   its lines, and the other checks run on
//! - every key is one `vc-config.md` declares for that side, and a
//!   `str-list` key holds an array rather than a scalar. A table
//!   header with no key under it is checked too, as `unknown table`.
//!   When anything is unknown, the run names `config merge`, which
//!   prints the history of the keys
//! - a dual workspace's two `[repos]` registries must resolve to the
//!   same pair
//! - the file's own `[[N]]` references and `#anchor` links resolve
//!   ([`crate::markdown::check`]), and a `vc-config.md#<anchor>`
//!   link names a real key section, which is a schema lookup since
//!   build.rs derives those anchors from key paths
//! - a side's config carries `repos.work-dir`, the one `required` key
//! - the agent-repo's `origin` is the URL `clone` makes from the
//!   work-repo's `origin` and `[remote] agent-repo`, or the name
//!   derived from `repos.agent-dir` ([`agent_remote_finding`])
//!
//! Read-only, and exits non-zero when anything is found. `config
//! default` prints a config at the schema's defaults, and checking a
//! file against the schema is this verb, `config check`, the config
//! being a noun and its verbs.

use std::collections::HashMap;
use std::error::Error;
use std::path::{Path, PathBuf};

use clap::Args;
use log::{debug, info, trace, warn};

use crate::common::{bot_repo_path, find_workspace_root, reject_legacy_config, resolve_repo_path};
use crate::config_cmd::{ConfigTarget, Target, in_any, in_bot_side, in_user, in_work_side};
use crate::config_md::LoadedFile;
use crate::config_schema::{Home, schema};
use crate::context::Context;
use crate::desc_helpers::VC_CONFIG_FILE;
use crate::logging::VC;
use crate::options_flags::scope::Side;
use crate::subcommand::SubcommandRunner;

/// Clap-derived args for `config check`.
#[derive(Args, Debug)]
pub struct CheckConfigArgs {
    /// Which configs: `work`, `agent`, `both`, `user`, or `all`, or
    /// `w`, `a`, `b`, or `u` [default: config.check.scope, else work]
    #[arg(
        short = 's',
        long,
        value_name = "SCOPE",
        value_parser = crate::config_cmd::parse_config_scope,
        conflicts_with = "paths"
    )]
    pub scope: Option<crate::config_cmd::ConfigScope>,

    /// Config files by path, each checked against every home
    #[arg(value_name = "PATH", value_hint = clap::ValueHint::FilePath)]
    pub paths: Vec<std::path::PathBuf>,
}

/// Inputs to the config check op, flat, owned, clap-free: the repos'
/// configs or paths, and whether the user config is checked beside them.
pub struct CheckConfigParams {
    pub target: ConfigTarget,
    pub user: bool,
}

impl SubcommandRunner for CheckConfigArgs {
    type Params = CheckConfigParams;

    /// Resolve the target.
    fn to_params(&self) -> Result<Self::Params, String> {
        let target = Target::of(&self.scope, &self.paths);
        Ok(CheckConfigParams {
            target: target.configs,
            user: target.user,
        })
    }

    /// Run the `check_config` op.
    fn run(ctx: &mut Context, params: &Self::Params) -> Result<(), Box<dyn std::error::Error>> {
        check_config(ctx, params)
    }
}

/// Run the `config check` subcommand.
///
/// `ctx` carries the user config, whose `config.check.scope` is the
/// default scope when the workspace's config sets none
/// ([`crate::config_cmd::configured_scope`]).
pub fn check_config(
    ctx: &Context,
    params: &CheckConfigParams,
) -> Result<(), Box<dyn std::error::Error>> {
    debug!("config check: enter");
    let root = find_workspace_root();
    let target = Target {
        configs: params.target.clone(),
        user: params.user,
    }
    .resolve(crate::config_cmd::Verb::Check, ctx, root.as_deref())?;
    let c = validate(
        &CheckConfigParams {
            target: target.configs,
            user: target.user,
        },
        root.as_deref(),
    )?;
    if c.unknown > 0 {
        info!(
            "config check: an unknown key or table may have been removed or renamed, \
             `{VC} config merge` prints the history, last"
        );
    }
    // The counts are the summary's point: they separate a pass that
    // checked something from one that had nothing to check.
    info!(
        "config check summary: {} problem(s) found, {} file(s), {} key(s) and {} link(s) \
         checked, {} required key(s)",
        c.findings, c.files, c.keys, c.links, c.required
    );
    if c.findings > 0 {
        // The summary said it, so the exit is non-zero with no
        // `error:` line repeating the count.
        debug!("config check: exit with findings");
        Err(crate::subcommand::Reported.into())
    } else {
        debug!("config check: exit");
        Ok(())
    }
}

/// True if `actual` (a config key from a loaded config file) is
/// recognized by some `schema()` entry whose homes satisfy
/// `home_pred`.
///
/// - Non-dynamic entries match by exact path equality.
/// - Dynamic entries (`key.dynamic`) match segment-wise: equal
///   segment counts, each entry segment either equal to the actual
///   segment or a `<placeholder>` matching any single segment.
fn key_known(actual: &str, home_pred: fn(&[Home]) -> bool) -> bool {
    schema().iter().any(|key| {
        if !home_pred(key.homes) {
            return false;
        }
        if !key.dynamic {
            return key.path == actual;
        }
        let entry_segs: Vec<&str> = key.path.split('.').collect();
        let actual_segs: Vec<&str> = actual.split('.').collect();
        entry_segs.len() == actual_segs.len()
            && entry_segs
                .iter()
                .zip(actual_segs.iter())
                .all(|(e, a)| e == a || (e.starts_with('<') && e.ends_with('>')))
    })
}

/// What one run looked at, beside what it found.
///
/// The counts exist so a pass says how much it covered: "all checks
/// passed" over a config with two keys reads the same as over one
/// with forty, and the same complaint as bug #9's applies, that a
/// reader cannot tell a real pass from a vacuous one.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub files: usize,
    /// Keys resolved against the schema for that side.
    pub keys: usize,
    /// The file's own references and anchors, plus its links into a
    /// key's section of the schema documentation.
    pub links: usize,
    /// Required keys confirmed present.
    pub required: usize,
    /// The findings that are an unknown key or table.
    pub unknown: usize,
    pub findings: usize,
}

impl Counts {
    /// Fold one file's counts into a run's.
    fn add(&mut self, other: &Counts) {
        self.files += other.files;
        self.keys += other.keys;
        self.links += other.links;
        self.required += other.required;
        self.unknown += other.unknown;
        self.findings += other.findings;
    }

    /// Count a finding that belongs to no file (a config that does not load, an
    /// unresolvable side).
    fn finding(&mut self) {
        self.findings += 1;
    }
}

/// Returns true if `table` is known.
///
/// A table is known if:
/// - the file sets at least one key in it (any problem with those keys
///   is reported by the key checks), or
/// - the schema has at least one key in it for this side of the
///   workspace. A `<placeholder>` segment in a schema key, such as
///   `<name>` in `account.<name>.repo.default`, matches any name.
fn table_known(table: &str, map: &HashMap<String, String>, home_pred: fn(&[Home]) -> bool) -> bool {
    let prefix = format!("{table}.");
    if map.keys().any(|k| k.starts_with(&prefix)) {
        return true;
    }
    let segs: Vec<&str> = table.split('.').collect();
    schema().iter().filter(|k| home_pred(k.homes)).any(|k| {
        let key_segs: Vec<&str> = k.path.split('.').collect();
        key_segs.len() > segs.len()
            && segs
                .iter()
                .zip(&key_segs)
                .all(|(s, e)| s == e || (e.starts_with('<') && e.ends_with('>')))
    })
}

/// Validate one config file against the schema, filtered to the
/// homes accepted at that file by `home_pred`.
///
/// - A file that needs a later `vc` than this one is one finding, and
///   nothing else in it is checked ([`crate::min_version`]).
/// - A missing file is not an error: `info!`s that it's absent and
///   returns an empty [`Counts`].
/// - A table that has no keys set and that the schema doesn't know
///   is reported as `unknown table [name]`. This catches a misspelled
///   table whose keys are all commented out ([`table_known`]).
/// - Each key not recognized by `key_known` is reported with
///   `warn!`, naming `label` and the key. Keys are checked in
///   sorted order for stable output.
/// - Each key under an old name is reported with its new one, and then
///   checked under it.
/// - A known `str-list` key whose value is not an array of quoted
///   strings is reported the same way, with the parse message.
/// - `require_structural` adds the `required` keys, which a side
///   target owes and a path target does not.
/// - Logs the file's heading, `config check: <label> <path>`, then its
///   findings and its counts, each indented under it.
/// - Returns what was checked and what was found. A load error
///   (malformed TOML) propagates as `Err`.
fn validate_file(
    path: &Path,
    label: &str,
    home_pred: fn(&[Home]) -> bool,
    require_structural: bool,
) -> Result<Counts, Box<dyn Error>> {
    if !path.exists() {
        info!("{label}: {} not found, skipping", path.display());
        return Ok(Counts::default());
    }
    // The file's heading, its findings under it and its counts last,
    // so a run over both sides says which file holds what.
    info!("config check: {label} {}", path.display());
    let LoadedFile {
        map,
        repeated,
        renamed,
    } = crate::config_md::load_file_all(path)?;
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();

    let mut counts = Counts {
        files: 1,
        ..Counts::default()
    };
    for message in &repeated {
        warn!("  {label} ({}): {message}", path.display());
        counts.findings += 1;
    }
    for rename in &renamed {
        let message = crate::config_renames::message(std::slice::from_ref(rename));
        warn!("  {label} ({}): {message}", path.display());
        counts.findings += 1;
    }
    crate::config_renames::said(path);
    if let Err(message) = crate::min_version::check(path, &map) {
        // A later vc may have given any key another meaning, so nothing
        // else this one would say of the file can be trusted.
        warn!("  {message}");
        counts.findings += 1;
        info!(
            "  {} problem(s) found, the rest of the file not checked",
            counts.findings
        );
        return Ok(counts);
    }
    for key in keys {
        counts.keys += 1;
        if !key_known(key, home_pred) {
            warn!("  {label} ({}): unknown key {key:?}", path.display());
            counts.findings += 1;
            counts.unknown += 1;
            continue;
        }
        if is_str_list(key)
            && let Err(e) = crate::toml_simple::toml_get_list(&map, key)
        {
            warn!("  {label} ({}): {e}", path.display());
            counts.findings += 1;
            continue;
        }
        if is_bool(key)
            && let Some(v) = map.get(key)
            && !matches!(v.as_str(), "true" | "false")
        {
            warn!(
                "  {label} ({}): {key} = {v:?} is not a bool (true or false, unquoted)",
                path.display()
            );
            counts.findings += 1;
            continue;
        }
        trace!("{label} ({}): {key} is known", path.display());
    }

    for table in crate::config_md::load_file_tables(path)? {
        if renamed.iter().any(|r| r.starts_with(&format!("[{table}]"))) {
            continue;
        }
        if let Some(new) = crate::config_renames::renamed_table(&table) {
            // Its keys, when set, were each reported with their new names.
            let prefix = format!("{new}.");
            if !map.keys().any(|k| k.starts_with(&prefix)) {
                warn!(
                    "  {label} ({}): [{table}] is now [{new}], change it in the file",
                    path.display()
                );
                counts.findings += 1;
            }
            continue;
        }
        if table_known(&table, &map, home_pred) {
            trace!("{label} ({}): [{table}] is known", path.display());
            continue;
        }
        warn!("  {label} ({}): unknown table [{table}]", path.display());
        counts.findings += 1;
        counts.unknown += 1;
    }

    if require_structural {
        for key in schema().iter().filter(|k| k.required && home_pred(k.homes)) {
            if map.contains_key(key.path) {
                counts.required += 1;
                trace!("{label} ({}): {} is present", path.display(), key.path);
                continue;
            }
            warn!(
                "  {label} ({}): missing {:?}, which every instance config carries",
                path.display(),
                key.path
            );
            counts.findings += 1;
        }
    }

    if !map.contains_key(crate::min_version::KEY) {
        info!(
            "  {label} ({}): no {}, so it is read as an older config. `{VC} config merge` prints it \
             with one.",
            path.display(),
            crate::min_version::KEY
        );
    }
    if let Some(msg) = agent_repo_suggestion(&map) {
        info!("  {label} ({}): {msg}", path.display());
    }
    if let Some(msg) = agent_remote_finding(path, &map) {
        warn!("  {label} ({}): {msg}", path.display());
        counts.findings += 1;
    }

    let links = validate_links(path, label)?;
    counts.links += links.links;
    counts.findings += links.findings;

    info!(
        "  {} problem(s) found, {} key(s) and {} link(s) checked, {} required key(s)",
        counts.findings, counts.keys, counts.links, counts.required
    );
    Ok(counts)
}

/// The `[remote] agent-repo` suggestion for a config that wants one,
/// or `None` when it does not.
///
/// A suggestion rather than a finding, logged at `info!` and left
/// out of the count: absence is legal and means a name derived from
/// `repos.agent-dir` (see [`crate::url::derive_agent_repo`]), so a workspace
/// created before the key still validates clean. The nag is what
/// spreads the key, and once every workspace carries one the
/// derivation's fallback can retire.
///
/// Returns the message rather than logging it, so the gating is
/// testable without capturing the log.
///
/// - Only the work side of a dual workspace is asked: `repos.work-dir`
///   of `"."` beside a `repos.agent-dir`. The agent side's config
///   carries a `repos.agent-dir` of its own (`"."`) and is not where the
///   name belongs.
fn agent_repo_suggestion(map: &HashMap<String, String>) -> Option<String> {
    let is_dual_work_side =
        map.get("repos.work-dir").is_some_and(|v| v == ".") && map.contains_key("repos.agent-dir");
    if !is_dual_work_side || map.contains_key("remote.agent-repo") {
        return None;
    }
    Some(
        "no [remote] agent-repo, so the agent-repo's remote name is derived from repos.agent-dir. \
         Add the key to pin it."
            .to_string(),
    )
}

/// Whether `clone` would find this workspace's agent-repo: the
/// finding when it would not, `None` when it would or nothing can be
/// compared.
///
/// - Only the work side of a dual workspace is asked, as
///   [`agent_repo_suggestion`] asks it, the workspace being the
///   config's directory.
/// - Nothing is compared when the agent-repo is absent or either repo
///   has no `origin`, read from git, a read that fails included.
fn agent_remote_finding(path: &Path, map: &HashMap<String, String>) -> Option<String> {
    let is_dual_work_side =
        map.get("repos.work-dir").is_some_and(|v| v == ".") && map.contains_key("repos.agent-dir");
    if !is_dual_work_side {
        return None;
    }
    let root = path.parent()?;
    let agent_dir = PathBuf::from(map.get("repos.agent-dir")?);
    let agent_root = root.join(&agent_dir);
    if !agent_root.is_dir() {
        debug!(
            "config check: no agent-repo at {}, no remote compared",
            agent_root.display()
        );
        return None;
    }
    let origin = |repo: &Path| match crate::jj::remote_url(repo, "origin") {
        Ok(url) => url,
        Err(e) => {
            debug!("config check: no origin read at {}: {e}", repo.display());
            None
        }
    };
    let work_origin = origin(root)?;
    let agent_origin = origin(&agent_root)?;
    let finding = agent_remote_mismatch(
        &work_origin,
        &agent_origin,
        map.get("remote.agent-repo").map(String::as_str),
        &agent_dir,
    );
    if finding.is_none() {
        debug!("config check: clone would find the agent-repo, its origin {agent_origin}");
    }
    finding
}

/// The comparison [`agent_remote_finding`] makes, apart from the
/// reads: the agent-repo URL `clone` makes from the work `origin` and
/// `agent_repo`, or the name derived from `agent_dir` without one,
/// against the agent-repo's `origin`.
///
/// - Hosted URLs are compared by [`crate::url::canonical_repo_url`],
///   so the https and ssh forms of one repo are equal, and others,
///   local paths, as written, a trailing `/` aside.
/// - A name that cannot be derived is the finding.
fn agent_remote_mismatch(
    work_origin: &str,
    agent_origin: &str,
    agent_repo: Option<&str>,
    agent_dir: &Path,
) -> Option<String> {
    let (name, from) = match agent_repo {
        Some(name) => (name.to_string(), "[remote] agent-repo"),
        None => match crate::url::derive_agent_repo(work_origin, agent_dir) {
            Ok(name) => (name, "the name derived from repos.agent-dir"),
            Err(e) => return Some(format!("clone cannot name the agent-repo: {e}")),
        },
    };
    let expected = crate::url::agent_url(work_origin, &name);
    let same = |url: &str| {
        crate::url::canonical_repo_url(url).unwrap_or_else(|| url.trim_end_matches('/').to_string())
    };
    if same(&expected) == same(agent_origin) {
        return None;
    }
    Some(format!(
        "clone would fetch the agent-repo from {expected}, by {from} `{name}`, and its origin is \
         {agent_origin}"
    ))
}

/// Check a config file's prose links: its own anchors and
/// references, and its `vc-config.md#<anchor>` links into the
/// schema documentation.
///
/// The second half is why a config file gets more than
/// `markdown check` gives any other file. Those links are
/// generated from key paths, so "does this resolve" is a schema
/// lookup rather than the markdown crawl the cross-file check
/// deliberately leaves out.
fn validate_links(path: &Path, label: &str) -> Result<Counts, Box<dyn Error>> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
    let mut counts = Counts::default();

    let report = crate::markdown::check::analyze(&text);
    for site in &report.sites {
        trace!(
            "{label} ({}):{}: {}",
            path.display(),
            site.line,
            site.detail
        );
    }
    for finding in &report.findings {
        warn!(
            "  {label} ({}):{}: {}",
            path.display(),
            finding.line,
            finding.message
        );
        counts.findings += 1;
    }
    counts.links += report.counts.anchors_checked + report.counts.refs_cited;

    // Each key's `reference` ends with the anchor build.rs derived
    // from its path, so the schema is the authority on what a
    // vc-config.md fragment may name.
    let anchors: std::collections::BTreeSet<&str> = schema()
        .iter()
        .filter_map(|k| k.reference.rsplit_once('#').map(|(_, a)| a))
        .collect();
    for (file, slug, line) in crate::markdown::check::cross_file_targets(&text) {
        if !file.ends_with("vc-config.md") {
            continue;
        }
        // A vc-config.md fragment is the one cross-file target this
        // check can resolve, so it counts as a link checked rather
        // than one skipped.
        counts.links += 1;
        if anchors.contains(slug.as_str()) {
            trace!(
                "{label} ({}):{line}: '#{slug}' names a key's section",
                path.display()
            );
            continue;
        }
        warn!(
            "  {label} ({}):{line}: '#{slug}' is not a key's section in vc-config.md",
            path.display()
        );
        counts.findings += 1;
    }

    Ok(counts)
}

/// True when the schema types `path` as a `str-list`, whose value
/// `--validate` also checks for shape (an array of quoted strings).
fn is_str_list(path: &str) -> bool {
    schema()
        .iter()
        .any(|k| k.path == path && k.kind == crate::config_schema::ValueKind::StrList)
}

/// True when the schema types `path` as a `bool`.
fn is_bool(path: &str) -> bool {
    schema()
        .iter()
        .any(|k| k.path == path && k.kind == crate::config_schema::ValueKind::Bool)
}

/// The instance config in `dir`, its keys and its repeats, or `None`
/// when there is none or it does not load, which is the caller's other
/// checks to report.
fn config_in(dir: &Path) -> Option<(PathBuf, LoadedFile)> {
    let path = crate::config_md::vc_config_path(dir).ok()??;
    let loaded = crate::config_md::load_file_all(&path).ok()?;
    Some((path, loaded))
}

/// Check a workspace whose configs set a key more than once, or `None`
/// when neither does.
///
/// Every loader refuses such a config, so the coherence check, which
/// loads both, would stop at the first and leave the other unread. Each
/// file is checked alone here instead, so one run reports every
/// finding but the two sides' agreement, which waits for both to load.
///
/// - The walk to the root stops at a config that does not load, so
///   `root` may be the agent side, whose `repos.work-dir` names the work
///   side.
/// - The work side's repeats are reported whatever the scope, since
///   every command reads that file.
fn validate_repeated(root: &Path, sides: &[Side]) -> Result<Option<Counts>, Box<dyn Error>> {
    let Some((mut dir, mut work)) = config_in(root).map(|c| (root.to_path_buf(), c)) else {
        return Ok(None);
    };
    if let Some(named) = work.1.map.get("repos.work-dir") {
        let named = resolve_repo_path(root, named);
        let elsewhere = match (named.canonicalize(), root.canonicalize()) {
            (Ok(named), Ok(root)) => named != root,
            _ => false,
        };
        if elsewhere && let Some(config) = config_in(&named) {
            (dir, work) = (named, config);
        }
    }
    let (work_path, work) = work;
    let agent = work
        .map
        .get("repos.agent-dir")
        .filter(|v| !v.is_empty() && sides.contains(&Side::Bot))
        .and_then(|v| config_in(&resolve_repo_path(&dir, v)));
    let agent_repeats = agent
        .as_ref()
        .is_some_and(|(_, loaded)| !loaded.repeated.is_empty());
    if work.repeated.is_empty() && !agent_repeats {
        return Ok(None);
    }

    let mut counts = Counts::default();
    if sides.contains(&Side::Work) || !work.repeated.is_empty() {
        counts.add(&validate_file(
            &work_path,
            "work config",
            in_work_side,
            true,
        )?);
    }
    if let Some((path, _)) = agent {
        counts.add(&validate_file(&path, "agent config", in_bot_side, true)?);
    }
    Ok(Some(counts))
}

/// Validate the target's config file(s), returning the total count
/// of problems found (unknown keys, legacy/grammar rejections,
/// workspace-coherence failures).
///
/// - Keyword targets resolve against `root`. Outside a workspace
///   there is nothing to check (info + `Ok(0)`).
/// - The bot side resolves via `bot_repo_path`, which runs the
///   dual-preflight coherence check (bot dir exists, both configs
///   load, resolved `[repos]` agreement), its failure is
///   reported as a finding, not a hard error, so the work-side
///   report still lands.
/// - A key set more than once stops neither side's check
///   ([`validate_repeated`]).
/// - A path target carries no side information, so it validates
///   against the whole schema (any home's keys accepted).
fn validate(params: &CheckConfigParams, root: Option<&Path>) -> Result<Counts, Box<dyn Error>> {
    let mut counts = validate_configs(&params.target, root)?;
    if params.user {
        // The user config holds no `[repos]`, so nothing is required,
        // and its keys are the user home's alone.
        let path = crate::config::config_path()?;
        counts.add(&validate_file(&path, "user config", in_user, false)?);
    }
    Ok(counts)
}

/// Validate the repos' configs or the paths `target` names, as
/// [`validate`] describes, the user config aside.
fn validate_configs(target: &ConfigTarget, root: Option<&Path>) -> Result<Counts, Box<dyn Error>> {
    let mut counts = Counts::default();
    match target {
        ConfigTarget::Scope(scope) if scope.0.is_empty() => {}
        ConfigTarget::Scope(scope) => {
            let Some(root) = root else {
                info!("not inside a workspace: nothing to validate");
                return Ok(counts);
            };
            if let Some(counts) = validate_repeated(root, &scope.0)? {
                return Ok(counts);
            }
            if let Err(e) = reject_legacy_config(root) {
                // One finding, reported once: the other checks would
                // each stop at the same error.
                warn!("{e}");
                counts.finding();
                return Ok(counts);
            }
            for side in &scope.0 {
                match side {
                    Side::Work => match crate::config_md::vc_config_path(root) {
                        Ok(Some(path)) => {
                            counts.add(&validate_file(&path, "work config", in_work_side, true)?);
                        }
                        Ok(None) => {
                            counts.add(&validate_file(
                                &root.join(VC_CONFIG_FILE),
                                "work config",
                                in_work_side,
                                true,
                            )?);
                        }
                        Err(e) => {
                            warn!("{e}");
                            counts.finding();
                        }
                    },
                    Side::Bot => match bot_repo_path(root) {
                        Ok(Some(bot)) => match crate::config_md::vc_config_path(&bot) {
                            Ok(Some(path)) => {
                                counts.add(&validate_file(
                                    &path,
                                    "agent config",
                                    in_bot_side,
                                    true,
                                )?);
                            }
                            Ok(None) => {
                                counts.add(&validate_file(
                                    &bot.join(VC_CONFIG_FILE),
                                    "agent config",
                                    in_bot_side,
                                    true,
                                )?);
                            }
                            Err(e) => {
                                warn!("{e}");
                                counts.finding();
                            }
                        },
                        Ok(None) => info!("agent config: no agent repo configured, skipping"),
                        Err(e) => {
                            warn!("{e}");
                            counts.finding();
                        }
                    },
                }
            }
        }
        ConfigTarget::Default => {
            return Err("config check: the default scope is not resolved".into());
        }
        ConfigTarget::Paths(paths) => {
            // No structural requirement: a path target carries no
            // side information and may be the user config, which
            // has no `[repos]` to be missing.
            for path in paths {
                // A path typed is one meant: missing, it is a finding,
                // where a side's absent file is a skip.
                if !path.exists() {
                    warn!(
                        "config file {}: not found, `-s` names a side",
                        path.display()
                    );
                    counts.finding();
                    continue;
                }
                counts.add(&validate_file(
                    path.as_path(),
                    "config file",
                    in_any,
                    false,
                )?);
            }
        }
    }
    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config_md::VC_CONFIG_MD;
    use crate::options_flags::scope::Scope;
    use crate::test_helpers::{Fixture, FixturePor};

    /// Append TOML to a markdown config file, as its own fence.
    ///
    /// The carrier concatenates every `toml` fence in document
    /// order, so a trailing fence adds keys exactly as a trailing
    /// table did when the carrier was one TOML file.
    fn append(path: &Path, extra: &str) {
        let mut text = std::fs::read_to_string(path).expect("read config");
        text.push_str("\n```toml\n");
        text.push_str(extra.trim_start_matches('\n'));
        text.push_str("```\n");
        std::fs::write(path, text).expect("write config");
    }

    /// Write one config file into a fresh temp dir and hand back
    /// its path, for the checks that need a file rather than a
    /// whole workspace.
    fn config_file(tag: &str, body: &str) -> PathBuf {
        let dir = crate::test_helpers::unique_base(tag);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        let path = dir.join(VC_CONFIG_MD);
        std::fs::write(&path, body).expect("write config");
        path
    }

    /// The shape this cycle inherited: citations with no
    /// definitions, and a reference into a key section the agent
    /// rename killed. Both passed `--validate` before this check.
    const INHERITED: &str = "\
# vc-x1 config file

The two repos
- work [[1]]
- bot [[2]]
```toml
[repos]
work-dir = \".\"
agent-dir = \".claude\"
```

The session
- items [[3]]
```toml
[agent-session]
items = \"user\"
```

# References

[1]: vc-config.md#reposwork-dir
[2]: vc-config.md#reposbot
";

    /// The inherited file's five defects, found rather than passed
    /// over: one uncited citation and one dead key section.
    #[test]
    fn validate_reports_the_inherited_links() {
        let path = config_file("config-links-inherited", INHERITED);
        let findings = validate_file(&path, "config", in_any, false)
            .expect("validate")
            .findings;
        assert_eq!(
            findings, 2,
            "the [[3]] with no definition, and #reposbot naming no key"
        );
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    /// A `vc-config.md` fragment is checked against the schema
    /// rather than by crawling the file, since build.rs derives
    /// those anchors from the key paths.
    #[test]
    fn validate_resolves_key_sections_against_the_schema() {
        let good = INHERITED
            .replace("#reposbot", "#reposagent-dir")
            .replace("- items [[3]]\n", "- items\n");
        let path = config_file("config-links-good", &good);
        let findings = validate_file(&path, "config", in_any, false)
            .expect("validate")
            .findings;
        assert_eq!(findings, 0, "every link now resolves");
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    /// A removed key or table is reported as unknown, as any other is,
    /// and each one is counted, which makes the run name the command
    /// that prints the history. A file with none counts none.
    #[test]
    fn unknown_names_are_counted() {
        let body = "# c\n\n```toml\n[repos]\nwork-dir = \".\"\n\
                    [validate]\nfull = [\"cargo test\"]\n[agent-files.diff]\n```\n";
        let path = config_file("config-unknown-counted", body);
        let counts = validate_file(&path, "work config", in_work_side, true).expect("validate");
        assert_eq!((counts.findings, counts.unknown), (2, 2));
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
        let path = config_file(
            "config-none-unknown",
            "# c\n\n```toml\n[repos]\nwork-dir = \".\"\n```\n",
        );
        let counts = validate_file(&path, "work config", in_work_side, true).expect("validate");
        assert_eq!((counts.findings, counts.unknown), (0, 0));
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    /// `repos.work-dir` is the one key every instance config carries,
    /// so its absence is a finding for a side target.
    #[test]
    fn validate_reports_a_missing_required_key() {
        let body = "# c\n\n```toml\n[repos]\nagent-dir = \".claude\"\n```\n";
        let path = config_file("config-required-missing", body);
        let findings = validate_file(&path, "work config", in_work_side, true)
            .expect("validate")
            .findings;
        assert_eq!(findings, 1, "repos.work-dir is missing");
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    /// A path target carries no side information and may be the
    /// user config, which has no `[repos]`, so the structural
    /// requirement does not apply to it.
    #[test]
    fn a_path_target_is_not_required_to_be_an_instance_config() {
        let body = "# c\n\n```toml\n[agent-session]\ncol-width = 68\n```\n";
        let path = config_file("config-required-path", body);
        let findings = validate_file(&path, "config file", in_any, false)
            .expect("validate")
            .findings;
        assert_eq!(findings, 0);
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    #[test]
    fn validate_dual_workspace_clean() {
        let fx = Fixture::new("config-validate-clean");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 0);
    }

    /// Keys set more than once on both sides, two in the work config,
    /// are each a finding in one run, both files read and the other
    /// checks still made, from either side's directory.
    #[test]
    fn validate_reports_every_repeated_key_on_both_sides() {
        let fx = Fixture::new("config-validate-repeated");
        append(
            &fx.work.join(VC_CONFIG_MD),
            "\n[agent-session]\ncol-width = 68\ncol-width = 50\nresult-lines = 1\n\
             result-lines = 2\n[bogus]\nk = 1\n",
        );
        append(
            &fx.bot.join(VC_CONFIG_MD),
            "\n[repos]\nwork-dir = \"..\"\nagent-dir = \".\"\n",
        );
        let check = |sides: Vec<Side>, root: &Path| {
            let target = ConfigTarget::Scope(Scope(sides));
            let c = validate(
                &CheckConfigParams {
                    target,
                    user: false,
                },
                Some(root),
            )
            .expect("validate");
            (c.files, c.findings)
        };
        let both = vec![Side::Work, Side::Bot];
        assert_eq!(check(both.clone(), &fx.work), (2, 5));
        assert_eq!(check(both, &fx.bot), (2, 5), "from the agent side");
        assert_eq!(check(vec![Side::Work], &fx.work), (1, 3));
        assert_eq!(check(vec![Side::Bot], &fx.work), (2, 5));
    }

    /// The agent side's repeats alone are its own finding, not a
    /// workspace called incoherent, and the work side is still checked.
    #[test]
    fn validate_reports_the_agent_sides_repeated_key() {
        let fx = Fixture::new("config-validate-repeated-agent");
        append(&fx.bot.join(VC_CONFIG_MD), "\n[repos]\nwork-dir = \"..\"\n");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let c = validate(&params, Some(&fx.work)).expect("validate");
        assert_eq!((c.files, c.findings), (2, 1));
    }

    #[test]
    fn validate_flags_unknown_key() {
        let fx = Fixture::new("config-validate-unknown");
        append(
            &fx.work.join(VC_CONFIG_MD),
            "\n[bogus-section]\nkey = \"v\"\n",
        );
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 1);
    }

    /// An unknown table is reported once, whether it has commented-out
    /// keys or none. These are not reported as tables: a table with an
    /// unknown key (the key is reported instead), a known table, a known
    /// table that is empty, and a table matching a placeholder.
    #[test]
    fn validate_reports_unknown_tables() {
        let body = "# c\n\n```toml\n[repos]\nwork-dir = \".\"\n\
                    [agent-sesion]\n# items = \"user\"\n\
                    [xyz]\n\
                    [bogus]\nname = 1\n\
                    [xtask]\n\
                    [config.show]\n# scope = \"work\"\n```\n";
        let path = config_file("config-unknown-tables", body);
        let counts = validate_file(&path, "work config", in_work_side, true).expect("validate");
        assert_eq!(
            counts.findings, 3,
            "[agent-sesion] and [xyz], and bogus.name as an unknown key alone"
        );
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));

        let map = HashMap::new();
        assert!(table_known("account.home.repo", &map, in_user));
        assert!(table_known("account.home", &map, in_user));
        assert!(!table_known("account.home.other", &map, in_user));
        assert!(table_known("xtask", &map, in_work_side));
        assert!(
            !table_known("xtask", &map, in_bot_side),
            "a work-side table on the agent side"
        );
    }

    /// The removed `[family]` is unknown keys, one finding each, as any
    /// key the schema does not hold is.
    #[test]
    fn validate_flags_family_as_unknown_keys() {
        let fx = Fixture::new("config-validate-family");
        append(
            &fx.work.join(VC_CONFIG_MD),
            "\n[family]\nmember = \"x\"\ntemplate = \"../t\"\n",
        );
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 2, "family.member and family.template");
    }

    /// A `bool` key holding anything but a bare true or false is a
    /// finding by shape.
    #[test]
    fn validate_bad_bool() {
        let fx = Fixture::new("config-validate-bad-bool");
        append(
            &fx.work.join(VC_CONFIG_MD),
            "\n[squash-push]\nyes = \"yes\"\n",
        );
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 1, "only the quoted yes is a finding");
    }

    #[test]
    fn validate_flags_incoherent_workspace_blocks() {
        // Diverge the bot side's [repos] registry (its bot entry
        // resolves to a different dir): the bot-side resolution
        // runs the dual-preflight coherence check, which must
        // surface as a finding (not a hard error) so the
        // work-side report still lands.
        let fx = Fixture::new("config-validate-incoherent");
        std::fs::create_dir_all(fx.work.join("other")).expect("mkdir other");
        std::fs::write(
            fx.bot.join(VC_CONFIG_FILE),
            "[repos]\nwork-dir = \"..\"\nagent-dir = \"../other\"\n",
        )
        .expect("rewrite bot config");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 1);
    }

    /// A `[workspace]` config is read as `[repos]`, and that is its one
    /// finding: its keys are not reported again as unknown.
    #[test]
    fn validate_reads_a_workspace_table() {
        let ts = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let root = std::env::temp_dir().join(format!("vc-x1-config-workspace-{ts}"));
        std::fs::create_dir_all(&root).expect("mkdir");
        std::fs::write(root.join(VC_CONFIG_FILE), "[workspace]\npath = \"/\"\n")
            .expect("write the config");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let counts = validate(&params, Some(&root)).expect("validate");
        assert_eq!((counts.findings, counts.unknown), (1, 0));
        std::fs::remove_dir_all(&root).ok();
    }

    /// A renamed table whose keys are all commented out is named with its
    /// new name, not reported as unknown.
    #[test]
    fn validate_names_a_renamed_table() {
        let body =
            "# c\n\n```toml\n[repos]\nwork-dir = \".\"\n[bot-session]\n# items = \"x\"\n```\n";
        let path = config_file("config-renamed-table", body);
        let counts = validate_file(&path, "work config", in_work_side, true).expect("validate");
        assert_eq!((counts.findings, counts.unknown), (1, 0));
        let _ = std::fs::remove_dir_all(path.parent().expect("temp dir"));
    }

    #[test]
    fn validate_single_repo_skips_bot_side() {
        let fx = FixturePor::new("config-validate-por");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 0);
    }

    #[test]
    fn validate_outside_workspace_is_clean() {
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work, Side::Bot])),
            user: false,
        };
        let findings = validate(&params, None).expect("validate").findings;
        assert_eq!(findings, 0);
    }

    /// A path that is not there is a finding, never a skip, and the
    /// paths after it are checked.
    #[test]
    fn a_missing_path_is_a_finding() {
        let fx = Fixture::new("config-validate-missing");
        let path = fx.work.join(VC_CONFIG_MD);
        let params = CheckConfigParams {
            target: ConfigTarget::Paths(vec![fx.work.join("nosuch.md"), path]),
            user: false,
        };
        let c = validate(&params, Some(&fx.work)).expect("validate");
        assert_eq!((c.findings, c.files), (1, 1));
    }

    #[test]
    fn validate_explicit_path_target() {
        let fx = Fixture::new("config-validate-path");
        let path = fx.work.join(VC_CONFIG_MD);
        append(&path, "\n[bogus-section]\nkey = \"v\"\n");
        let params = CheckConfigParams {
            target: ConfigTarget::Paths(vec![path]),
            user: false,
        };
        let findings = validate(&params, Some(&fx.work))
            .expect("validate")
            .findings;
        assert_eq!(findings, 1);
    }

    /// The suggestion is for the work side of a dual workspace that
    /// has no `[remote] agent-repo`, and for nothing else.
    #[test]
    fn the_agent_repo_suggestion_is_gated() {
        let map = |pairs: &[(&str, &str)]| -> HashMap<String, String> {
            pairs
                .iter()
                .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
                .collect()
        };

        let work_side = map(&[("repos.work-dir", "."), ("repos.agent-dir", ".claude")]);
        assert!(agent_repo_suggestion(&work_side).is_some());

        let already_pinned = map(&[
            ("repos.work-dir", "."),
            ("repos.agent-dir", ".claude"),
            ("remote.agent-repo", "ws.claude"),
        ]);
        assert!(agent_repo_suggestion(&already_pinned).is_none());

        // The agent side declares `agent-dir = "."`, and the name is not
        // its to carry.
        let agent_side = map(&[("repos.work-dir", ".."), ("repos.agent-dir", ".")]);
        assert!(agent_repo_suggestion(&agent_side).is_none());

        let single_repo = map(&[("repos.work-dir", ".")]);
        assert!(agent_repo_suggestion(&single_repo).is_none());
    }

    /// The URL `clone` makes against the agent-repo's `origin`: equal,
    /// https and ssh forms of one repo included, local paths as
    /// written, and the name `[remote] agent-repo` gives or the one
    /// derived from `repos.agent-dir`.
    #[test]
    fn agent_remote_mismatch_compares_what_clone_would_fetch() {
        let dot = Path::new(".agent-session");
        let gh = "https://github.com/o/ws";
        assert_eq!(
            agent_remote_mismatch(gh, "https://github.com/o/ws.agent-session", None, dot),
            None
        );
        assert_eq!(
            agent_remote_mismatch(gh, "git@github.com:o/ws.agent-session.git", None, dot),
            None,
            "the ssh form of one repo is equal"
        );
        assert_eq!(
            agent_remote_mismatch(gh, "https://github.com/o/ws.claude", Some("ws.claude"), dot),
            None,
            "the key wins over the derived name"
        );
        assert_eq!(
            agent_remote_mismatch("/r/ws.git", "/r/ws.agent-session.git/", None, dot),
            None,
            "local paths, a trailing / aside"
        );
        let other_owner =
            agent_remote_mismatch(gh, "https://github.com/x/ws.agent-session", None, dot)
                .expect("another owner is a finding");
        assert!(
            other_owner.contains("https://github.com/o/ws.agent-session")
                && other_owner.contains("the name derived from repos.agent-dir"),
            "{other_owner}"
        );
        let wrong_key = agent_remote_mismatch(
            gh,
            "https://github.com/o/ws.agent-session",
            Some("ws.c"),
            dot,
        )
        .expect("a wrong key is a finding");
        assert!(
            wrong_key.contains("[remote] agent-repo `ws.c`"),
            "{wrong_key}"
        );
        assert!(
            agent_remote_mismatch(gh, "https://github.com/o/x", None, Path::new(".."))
                .expect("no name is a finding")
                .contains("cannot name the agent-repo")
        );
    }

    /// A dual workspace is compared by its repos' own `origin`s: the
    /// fixture's agree, an agent `origin` moved is a finding, and an
    /// agent-repo with no `origin` is not compared.
    #[test]
    fn validate_compares_the_agent_repo_remote() {
        let fx = Fixture::new("config-validate-agent-remote");
        let params = CheckConfigParams {
            target: ConfigTarget::Scope(Scope(vec![Side::Work])),
            user: false,
        };
        let findings = |fx: &Fixture| {
            validate(&params, Some(&fx.work))
                .expect("validate")
                .findings
        };
        assert_eq!(findings(&fx), 0);
        crate::jj::git_remote_set_url(
            &fx.bot,
            "origin",
            &fx.base.join("elsewhere.git").to_string_lossy(),
        )
        .expect("set the agent origin");
        assert_eq!(findings(&fx), 1);
        crate::jj::git_remote_remove(&fx.bot, "origin").expect("remove the agent origin");
        assert_eq!(findings(&fx), 0);
    }
}
