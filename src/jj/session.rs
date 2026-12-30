//! `RepoSession`: a working session with one repo.
//!
//! The plumbing jj's own CLI wraps around every mutation
//! (`WorkspaceCommandHelper` in jj-cli), reduced to what the facade's
//! verbs need: user-config-backed settings, the working-copy snapshot
//! cycle, and transaction finish. The reference implementation is jj
//! 0.43's `cli_util.rs`, with deviations documented on each function.
//! The name is backend-neutral on purpose: what a session holds and
//! its open -> mutate -> finish lifecycle would survive a non-jj
//! backend.
//!
//! - `RepoSession::open`: settings + workspace + repo-at-head, colocation
//!   detected.
//! - `RepoSession::snapshot`: the CLI's `maybe_snapshot`: git head/refs
//!   import around a working-copy snapshot, under the same lock file
//!   the CLI takes.
//! - `RepoSession::finish_tx`: the CLI's `finish_transaction`: git HEAD
//!   reset + ref export, op-store commit, working-copy update.
//! - The publish-path verbs (`commit`, `describe`, `bookmark_set`,
//!   `git_push_bookmark`, `git_fetch`), the repositioning verbs
//!   (`new_on`, `rebase_branch`), the recovery/collapse verbs
//!   (`restore_op`, `squash_into`), and the provisioning verbs
//!   (`add_git_remote`, `clone_fetch`, with `init_colocated` the
//!   repo-creating constructor): each snapshots, mutates in
//!   one transaction, and finishes (one op per verb, so the op log
//!   keeps the shape push re-run and manual op restore rely on).
//! - The run: every operation a session commits, the snapshot cycle's
//!   included, carries the run's record as operation attributes
//!   (`super::run`), shared by every session the process opens.
//!
//! A session lives as long as its owner wants: `Context` caches one
//! per repo for a whole invocation, the facade's one-shot wrappers
//! open one per call. Either way each verb starts with `snapshot`,
//! which reloads at the op-store head, so a cached session never
//! acts on a stale view.
//!
//! The colocated git writes (HEAD/index reset, ref export) retry on
//! lockfile contention (`retry_git_lock`): a git-aware watcher can
//! hold `.git/index.lock` at the moment we reset the index, and gix
//! gives the lock a single attempt (bugs.md #1).

use crate::logging::VC;
use std::collections::BTreeMap;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use jj_lib::commit::Commit;
use jj_lib::config::{ConfigLayer, ConfigSource, StackedConfig};
use jj_lib::default_backend_factories::{
    default_backend_factories, default_working_copy_factories,
};
use jj_lib::fileset::{self, FilesetDiagnostics, FilesetParseContext};
use jj_lib::git::{self, GitImportOptions, GitSettings};
use jj_lib::gitignore::GitIgnoreFile;
use jj_lib::lock::FileLock;
use jj_lib::matchers::NothingMatcher;
use jj_lib::object_id::ObjectId;
use jj_lib::ref_name::WorkspaceName;
use jj_lib::repo::{ReadonlyRepo, Repo};
use jj_lib::repo_path::RepoPath;
use jj_lib::revset::RevsetAliasesMap;
use jj_lib::secure_config::SecureConfig;
use jj_lib::settings::{HumanByteSize, UserSettings};
use jj_lib::transaction::Transaction;
use jj_lib::ui_path::RepoPathUiConverter;
use jj_lib::working_copy::{SnapshotOptions, UntrackedReason};
use jj_lib::workspace::{WorkingCopyFreshness, Workspace};
use log::{debug, warn};
use pollster::FutureExt;
use rand_chacha::ChaCha20Rng;

use super::run::tag_run;

/// Crate-standard boxed-error result, aliased locally for brevity.
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

/// One repo opened for mutation: workspace, repo at head, settings,
/// and whether the workspace is colocated with git.
pub struct RepoSession {
    /// The loaded workspace (owns the working copy).
    pub workspace: Workspace,
    /// The repo, loaded at (or advanced past) the op-store head.
    pub repo: Arc<ReadonlyRepo>,
    /// Settings from the user's real jj config (see `stacked_config`).
    pub settings: UserSettings,
    /// True when `.git` and the working copy are shared with git, so
    /// mutations must import from and export to the git side.
    pub colocated: bool,
}

/// A snapshot left new files untracked for being over
/// `snapshot.max-new-file-size`, the case the `jj` command reports
/// as "Refused to snapshot some files". The files under the limit
/// were snapshotted.
#[derive(Debug)]
pub struct FilesTooLarge {
    /// The workspace root of the repo the snapshot ran in.
    pub repo: PathBuf,
    /// The refused files, repo-relative, with their sizes in bytes.
    pub files: Vec<(String, u64)>,
    /// The limit the files were over, in bytes.
    pub limit: u64,
    /// True when `repo` is a workspace's agent-repo, whose files are
    /// its session transcripts, which adds the remedy of no limit.
    pub agent_repo: bool,
}

impl std::fmt::Display for FilesTooLarge {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let repo = self.repo.display();
        let largest = self.files.iter().map(|(_, size)| *size).fold(0, u64::max);
        writeln!(
            f,
            "{repo}: refused to snapshot {} new file(s) over snapshot.max-new-file-size ({}), \
             which are not in the working-copy commit. The files under the limit were \
             snapshotted.",
            self.files.len(),
            HumanByteSize(self.limit)
        )?;
        for (path, size) in &self.files {
            writeln!(f, "  {path}: {}", HumanByteSize(*size))?;
        }
        writeln!(f, "To fix this, then run the command again:")?;
        writeln!(f, "  * Add the file(s) to `.gitignore`")?;
        write!(
            f,
            "  * Run `jj -R {repo} config set --repo snapshot.max-new-file-size {largest}`\n    \
             This raises the limit for this repository only."
        )?;
        if self.agent_repo {
            write!(
                f,
                "\n  * Run `jj -R {repo} config set --repo snapshot.max-new-file-size 0`\n    \
                 This lifts the limit for this agent-repo only, whose files are its \
                 session transcripts."
            )?;
        }
        Ok(())
    }
}

impl std::error::Error for FilesTooLarge {}

/// The user's home directory, from `HOME`: what a leading `~/` in a
/// config path expands to. jj-lib takes it from its caller, so every
/// `UserSettings` is built with this one.
pub(crate) fn home_dir() -> Option<PathBuf> {
    std::env::var_os("HOME").map(PathBuf::from)
}

/// The user's config dir, `$XDG_CONFIG_HOME` or `~/.config`: where
/// jj keeps the user's config and every repo's.
fn user_config_dir() -> Option<PathBuf> {
    match std::env::var_os("XDG_CONFIG_HOME") {
        Some(x) if !x.is_empty() => Some(PathBuf::from(x)),
        _ => home_dir().map(|h| h.join(".config")),
    }
}

/// The revset aliases the jj CLI ships, from jj 0.48's
/// `config/revsets.toml`, so `immutable()` and `trunk()` mean here
/// what they mean to `jj`, and a user's `immutable_heads()` or
/// `trunk()` overrides them from a higher layer.
const CLI_REVSET_ALIASES: &str = r#"
[revset-aliases]
'trunk()' = '''
latest(
  remote_bookmarks(exact:"main", exact:"origin") |
  remote_bookmarks(exact:"master", exact:"origin") |
  remote_bookmarks(exact:"trunk", exact:"origin") |
  remote_bookmarks(exact:"main", exact:"upstream") |
  remote_bookmarks(exact:"master", exact:"upstream") |
  remote_bookmarks(exact:"trunk", exact:"upstream") |
  root()
)
'''
'builtin_immutable_heads()' = '''
trunk() | tags() | untracked_remote_bookmarks() | untracked_remote_tags()
'''
'immutable_heads()' = 'builtin_immutable_heads()'
'immutable()' = '::(immutable_heads() | root())'
'mutable()' = '~immutable()'
"#;

/// The revset aliases of `config`, every layer's `[revset-aliases]`
/// in precedence order, as the CLI's `load_revset_aliases` builds
/// them, so a user's definition replaces a default one.
fn revset_aliases(config: &StackedConfig) -> Result<RevsetAliasesMap> {
    let mut aliases = RevsetAliasesMap::new();
    for layer in config.layers() {
        let table = match layer.look_up_table("revset-aliases") {
            Ok(Some(table)) => table,
            Ok(None) => continue,
            Err(_) => return Err("config: `revset-aliases` is not a table".into()),
        };
        for (decl, item) in table.iter() {
            let definition = match item.as_table_like() {
                Some(t) => t.get("definition").and_then(|i| i.as_str()),
                None => item.as_str(),
            };
            let Some(definition) = definition else {
                return Err(format!("config: revset alias {decl:?} is not a string").into());
            };
            aliases.insert(decl, definition, None)?;
        }
    }
    Ok(aliases)
}

/// What a revset typed by the user is resolved with, so it means here
/// what it means to `jj`.
pub(crate) struct UserRevsetContext {
    /// The aliases: the ones the jj CLI ships, `trunk()` and
    /// `immutable()` among them, and the user's `[revset-aliases]`.
    pub aliases: RevsetAliasesMap,
    /// jj's `user.email`, which `mine()` compares authors with.
    pub email: String,
}

/// The [`UserRevsetContext`] of the repo whose `.jj/repo` is
/// `repo_path`, from the config [`stacked_config`] loads for it.
///
/// The repo's own config is a layer of it, and `JJ_EMAIL` overrides
/// the files, as in `jj`. A workspace's config is not loaded.
pub(crate) fn user_revset_context(repo_path: &Path) -> Result<UserRevsetContext> {
    let settings =
        UserSettings::from_config_and_home_dir(stacked_config(Some(repo_path))?, home_dir())?;
    Ok(UserRevsetContext {
        aliases: revset_aliases(settings.config())?,
        email: settings.user_email().to_string(),
    })
}

/// Load the user's jj configuration the way the jj CLI does.
///
/// Layers, lowest to highest: jj-lib defaults, `/etc/jj` (unix),
/// `$JJ_CONFIG` (overrides system and user paths) or the user files
/// (`~/.jjconfig.toml`, `<config dir>/jj/config.toml` + `conf.d`),
/// the repo config (`<config dir>/jj/repos/<config-id>/config.toml`,
/// named by `.jj/repo/config-id`), then `JJ_USER` / `JJ_EMAIL`
/// overrides. Deviation from the CLI: no command-line layer, no
/// workspace layer, and no `EnvBase` layer (debug / color / pager
/// knobs that only affect CLI presentation).
fn stacked_config(repo_config_path: Option<&Path>) -> Result<StackedConfig> {
    let mut config = StackedConfig::with_defaults();
    // Keys the engine reads whose defaults ship with the jj CLI's
    // config files rather than jj-lib's (values match jj 0.43).
    config.add_layer(ConfigLayer::parse(
        ConfigSource::Default,
        r#"
        [snapshot]
        auto-track = "all()"
        max-new-file-size = "1MiB"
        [git]
        auto-local-bookmark = false
        track-default-bookmark-on-clone = true
        "#,
    )?);
    config.add_layer(ConfigLayer::parse(
        ConfigSource::Default,
        CLI_REVSET_ALIASES,
    )?);
    let jj_config = std::env::var("JJ_CONFIG").ok();

    if jj_config.is_none() && cfg!(unix) {
        load_file_if_exists(&mut config, ConfigSource::System, "/etc/jj/config.toml")?;
        load_dir_if_exists(&mut config, ConfigSource::System, "/etc/jj/conf.d")?;
    }

    if let Some(paths) = &jj_config {
        for path in std::env::split_paths(paths).filter(|p| !p.as_os_str().is_empty()) {
            if path.is_dir() {
                config.load_dir(ConfigSource::User, path)?;
            } else {
                config.load_file(ConfigSource::User, path)?;
            }
        }
    } else {
        if let Some(home) = &home_dir() {
            load_file_if_exists(&mut config, ConfigSource::User, home.join(".jjconfig.toml"))?;
        }
        if let Some(dir) = &user_config_dir() {
            load_file_if_exists(&mut config, ConfigSource::User, dir.join("jj/config.toml"))?;
            load_dir_if_exists(&mut config, ConfigSource::User, dir.join("jj/conf.d"))?;
        }
    }

    if let Some(repo_path) = repo_config_path
        && let Some(dir) = user_config_dir()
    {
        load_repo_config(&mut config, repo_path, &dir)?;
    }

    let mut env = ConfigLayer::empty(ConfigSource::EnvOverrides);
    if let Ok(value) = std::env::var("JJ_USER") {
        env.set_value("user.name", value)?;
    }
    if let Ok(value) = std::env::var("JJ_EMAIL") {
        env.set_value("user.email", value)?;
    }
    if !env.is_empty() {
        config.add_layer(env);
    }
    Ok(config)
}

/// Add the config of the repo at `repo_path` (its `.jj/repo`) as the
/// repo layer, from under `config_dir`, the user's config dir.
///
/// jj keeps a repo's config there since 0.37, at
/// `jj/repos/<config-id>/config.toml`, so `jj config set --repo`
/// never writes the repo's own `.jj/repo/config.toml`.
/// `maybe_load_config` finds it the way jj does, creating nothing
/// for a repo without a `config-id`, and migrates an old-style
/// `.jj/repo/config.toml` as jj would.
fn load_repo_config(config: &mut StackedConfig, repo_path: &Path, config_dir: &Path) -> Result<()> {
    let mut rng: ChaCha20Rng = rand::make_rng();
    let loaded = SecureConfig::new_repo(repo_path.to_path_buf())
        .maybe_load_config(&mut rng, &config_dir.join("jj/repos"))?;
    for warning in &loaded.warnings {
        warn!("{}: {warning}", repo_path.display());
    }
    if let Some(file) = loaded.config_file {
        load_file_if_exists(config, ConfigSource::Repo, file)?;
    }
    Ok(())
}

/// Add one config file as a layer when it exists.
fn load_file_if_exists(
    config: &mut StackedConfig,
    source: ConfigSource,
    path: impl Into<PathBuf>,
) -> Result<()> {
    let path = path.into();
    if path.is_file() {
        config.load_file(source, path)?;
    }
    Ok(())
}

/// Add one config directory as a layer set when it exists.
fn load_dir_if_exists(
    config: &mut StackedConfig,
    source: ConfigSource,
    path: impl Into<PathBuf>,
) -> Result<()> {
    let path = path.into();
    if path.is_dir() {
        config.load_dir(source, path)?;
    }
    Ok(())
}

/// The git object-hash kind `git.object-hash` selects: "sha256"
/// opts in, anything else (including the key absent) is the "sha1"
/// default the jj CLI ships.
fn object_hash_from(settings: &UserSettings) -> gix::hash::Kind {
    match settings.get_string("git.object-hash") {
        Ok(s) if s == "sha256" => gix::hash::Kind::Sha256,
        _ => gix::hash::Kind::Sha1,
    }
}

/// True when the workspace shares its working copy with a colocated
/// git repo (jj-cli's `is_colocated_git_workspace`, minus the
/// canonicalized `.git`-symlink fallback: vc-x1 lays repos out with
/// a real `.git` directory).
fn is_colocated(workspace: &Workspace, repo: &Arc<ReadonlyRepo>) -> bool {
    let Ok(backend) = git::get_git_backend(repo.store()) else {
        return false;
    };
    let git_repo = backend.git_repo();
    let Some(git_workdir) = git_repo.workdir() else {
        return false;
    };
    if git_workdir == workspace.workspace_root() {
        return true;
    }
    let Ok(dot_git) = workspace.workspace_root().join(".git").canonicalize() else {
        return false;
    };
    git_workdir.canonicalize().ok().as_deref() == dot_git.parent()
}

/// Whether a bookmark push may be forced, a published commit rewritten.
/// The question is asked before the push, by the caller, and this is
/// its answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Force {
    /// A push that would be forced is refused, a fast-forward pushed.
    Refuse,
    /// A push that would be forced is pushed, the caller's user having
    /// said yes. A fast-forward is still a fast-forward.
    Allow,
}

impl RepoSession {
    /// Create a colocated jj+git repo at `path` and open it as a
    /// session (`jj git init --colocate` on a fresh directory,
    /// which is the only shape vc-x1 provisions).
    ///
    /// Writes the CLI's `.jj/.gitignore` (`/*`) so the colocated
    /// git side never tracks the jj store, then reopens through
    /// `open` for the standard two-phase settings load.
    pub fn init_colocated(path: &Path) -> Result<Self> {
        let settings = UserSettings::from_config_and_home_dir(stacked_config(None)?, home_dir())?;
        let (workspace, _repo) = Workspace::init_colocated_git(
            &settings,
            path,
            WorkspaceName::DEFAULT,
            object_hash_from(&settings),
        )
        .block_on()?;
        std::fs::write(
            workspace.workspace_root().join(".jj").join(".gitignore"),
            "/*\n",
        )?;
        drop(workspace);
        Self::open(path)
    }

    /// Colocate the git repo at `path` with a new jj repo and open it
    /// as a session (`jj git init --colocate` in a git repo): the jj
    /// store takes the existing `.git` as its backend, so the git
    /// history stays as it is.
    ///
    /// Writes `.jj/.gitignore` as `init_colocated` does, then the
    /// open's snapshot imports git HEAD, checking it out, snapshots
    /// the working copy, and imports the git refs as bookmarks.
    pub fn init_colocated_existing(path: &Path) -> Result<Self> {
        let settings = UserSettings::from_config_and_home_dir(stacked_config(None)?, home_dir())?;
        let (workspace, _repo) = Workspace::init_external_git(
            &settings,
            path,
            WorkspaceName::DEFAULT,
            &path.join(".git"),
        )
        .block_on()?;
        std::fs::write(
            workspace.workspace_root().join(".jj").join(".gitignore"),
            "/*\n",
        )?;
        drop(workspace);
        let mut session = Self::open(path)?;
        session.snapshot()?;
        Ok(session)
    }

    /// Open `path` for mutation: user settings, workspace, repo at
    /// the op-store head, colocation flag.
    ///
    /// A repo whose config needs a later `vc` is refused
    /// ([`crate::min_version`]).
    pub fn open(path: &Path) -> Result<Self> {
        crate::min_version::check_repo(path)?;
        // Two-phase settings: the repo config layer lives under
        // `.jj/repo`, whose location the loaded workspace knows.
        let settings = UserSettings::from_config_and_home_dir(stacked_config(None)?, home_dir())?;
        let store_factories = default_backend_factories();
        let working_copy_factories = default_working_copy_factories();
        let workspace = crate::common::load_workspace(
            &settings,
            path,
            &store_factories,
            &working_copy_factories,
        )?;
        let settings = UserSettings::from_config_and_home_dir(
            stacked_config(Some(workspace.repo_path()))?,
            home_dir(),
        )?;
        let workspace = crate::common::load_workspace(
            &settings,
            path,
            &store_factories,
            &working_copy_factories,
        )?;
        let repo = workspace.load_at_head().block_on()?;
        let colocated = is_colocated(&workspace, &repo);
        Ok(RepoSession {
            workspace,
            repo,
            settings,
            colocated,
        })
    }

    /// Take the git import/export lock the CLI takes around its
    /// import/snapshot/export cycle. `None` when not colocated.
    fn lock_git(&self) -> Result<Option<FileLock>> {
        if !self.colocated {
            return Ok(None);
        }
        let path = self.workspace.repo_path().join("git_import_export.lock");
        Ok(Some(FileLock::lock(path)?))
    }

    /// The CLI's `maybe_snapshot`: import git HEAD, snapshot the
    /// working copy, import git refs, each its own operation.
    ///
    /// Deviation from the CLI: a new file over
    /// `snapshot.max-new-file-size` is a [`FilesTooLarge`] error,
    /// where the `jj` command warns and goes on. A verb that went
    /// on would work on a working copy missing the file, and push
    /// would commit without it.
    pub fn snapshot(&mut self) -> Result<()> {
        let files = self.snapshot_with(None)?;
        if files.is_empty() {
            return Ok(());
        }
        let repo = self.workspace.workspace_root().to_path_buf();
        Err(Box::new(FilesTooLarge {
            agent_repo: crate::common::is_bot_dir(&repo),
            limit: self.max_new_file_size()?,
            repo,
            files,
        }))
    }

    /// `snapshot.max-new-file-size` in bytes, its 0 read as no
    /// limit, as the CLI reads it.
    fn max_new_file_size(&self) -> Result<u64> {
        let HumanByteSize(max) = self
            .settings
            .get_value_with("snapshot.max-new-file-size", TryInto::try_into)?;
        Ok(if max == 0 { u64::MAX } else { max })
    }

    /// `snapshot`, with the new-file size limit overridden when
    /// `max_new_file_size` is `Some`, returning the new files the
    /// limit left untracked, with their sizes.
    fn snapshot_with(&mut self, max_new_file_size: Option<u64>) -> Result<Vec<(String, u64)>> {
        let _lock = self.lock_git()?;
        // Reload at head (under the lock when colocated): sessions
        // outlive single verbs in a `Context`, and another process
        // or a spawned `jj` may have committed operations since the
        // open or the previous verb.
        self.repo = self.workspace.load_at_head().block_on()?;
        if self.colocated {
            self.import_git_head()?;
        }
        let too_large = self.snapshot_working_copy(max_new_file_size)?;
        if self.colocated {
            self.import_git_refs()?;
        }
        Ok(too_large)
    }

    /// Import a moved git HEAD (someone ran plain git here): check
    /// out the new head and reset the working-copy state to it.
    fn import_git_head(&mut self) -> Result<()> {
        let mut tx = self.repo.start_transaction();
        tag_run(&mut tx);
        git::import_head(
            tx.repo_mut(),
            self.workspace.workspace_name(),
            self.workspace.workspace_root(),
        )
        .block_on()?;
        if !tx.repo().has_changes() {
            return Ok(());
        }
        debug!("git HEAD moved; importing");
        let new_git_head = tx
            .repo()
            .view()
            .git_head(self.workspace.workspace_name())
            .clone();
        if let Some(new_git_head_id) = new_git_head.as_normal() {
            let name = self.workspace.workspace_name().to_owned();
            let head_commit = tx.repo().store().get_commit(new_git_head_id)?;
            let wc_commit = tx.repo_mut().check_out(name, &head_commit).block_on()?;
            let mut locked_ws = self.workspace.start_working_copy_mutation().block_on()?;
            // The git command that moved HEAD updated the files too,
            // so reset the state without touching the working copy.
            locked_ws.locked_wc().reset(&wc_commit).block_on()?;
            tx.repo_mut().rebase_descendants().block_on()?;
            self.repo = tx.commit("import git head").block_on()?;
            locked_ws.finish(self.repo.op_id().clone()).block_on()?;
        } else {
            tx.repo_mut().rebase_descendants().block_on()?;
            self.repo = tx.commit("import git head").block_on()?;
        }
        Ok(())
    }

    /// Snapshot the working copy into the wc commit if the tree
    /// changed (the CLI's `snapshot_working_copy`).
    ///
    /// Deviation: no immutable-wc-commit branch. vc-x1 never edits
    /// an immutable commit, and evaluating `immutable_heads()` needs
    /// the CLI's revset-alias machinery.
    fn snapshot_working_copy(&mut self, max_override: Option<u64>) -> Result<Vec<(String, u64)>> {
        let name = self.workspace.workspace_name().to_owned();
        let repo = self.repo.clone();

        let auto_track_pattern = self.settings.get_string("snapshot.auto-track")?;
        let mut diagnostics = FilesetDiagnostics::new();
        let root = self.workspace.workspace_root().to_path_buf();
        let path_converter = RepoPathUiConverter::Fs {
            cwd: root.clone(),
            base: root,
        };
        let fileset_aliases = jj_lib::fileset::FilesetAliasesMap::new();
        let fileset_ctx = FilesetParseContext {
            aliases_map: &fileset_aliases,
            path_converter: &path_converter,
        };
        let auto_track =
            fileset::parse(&mut diagnostics, &auto_track_pattern, &fileset_ctx)?.to_matcher();
        let max_new_file_size = match max_override {
            Some(max) => max,
            None => self.max_new_file_size()?,
        };
        let options = SnapshotOptions {
            base_ignores: self.base_ignores()?,
            progress: None,
            start_tracking_matcher: auto_track.as_ref(),
            force_tracking_matcher: &NothingMatcher,
            max_new_file_size,
        };

        let workspace_root = self.workspace.workspace_root().to_owned();
        let mut locked_ws = self.workspace.start_working_copy_mutation().block_on()?;
        let Some(wc_commit_id) = repo.view().get_wc_commit_id(&name).cloned() else {
            return Ok(Vec::new()); // Workspace deleted from the repo view.
        };
        let mut wc_commit = repo.store().get_commit(&wc_commit_id)?;
        match WorkingCopyFreshness::check_stale(locked_ws.locked_wc(), &wc_commit, &repo)
            .block_on()?
        {
            WorkingCopyFreshness::Fresh => {}
            WorkingCopyFreshness::Updated(wc_operation) => {
                self.repo = repo.reload_at(&wc_operation).block_on()?;
                let Some(id) = self.repo.view().get_wc_commit_id(&name).cloned() else {
                    return Ok(Vec::new());
                };
                wc_commit = self.repo.store().get_commit(&id)?;
            }
            stale => {
                return Err(format!(
                    "the working copy is stale ({stale:?}); run `jj workspace update-stale` \
                     in {}",
                    self.workspace.workspace_root().display()
                )
                .into());
            }
        }

        let (new_tree, stats) = locked_ws.locked_wc().snapshot(&options).block_on()?;
        let too_large = stats
            .untracked_paths
            .iter()
            .filter_map(|(path, reason)| match reason {
                UntrackedReason::FileTooLarge { size, .. } => {
                    Some((path.as_internal_file_string().to_string(), *size))
                }
                UntrackedReason::FileNotAutoTracked => None,
            })
            .collect();
        if new_tree.tree_ids_and_labels() != wc_commit.tree().tree_ids_and_labels() {
            debug!("working-copy tree changed; committing snapshot operation");
            let mut tx = self.repo.start_transaction();
            tag_run(&mut tx);
            tx.set_is_snapshot(true);
            let mut_repo = tx.repo_mut();
            let new_wc_commit = mut_repo
                .rewrite_commit(&wc_commit)
                .block_on()
                .set_tree(new_tree.clone())
                .write()
                .block_on()?;
            mut_repo.set_wc_commit(name.clone(), new_wc_commit.id().clone())?;
            mut_repo.rebase_descendants().block_on()?;
            if self.colocated {
                retry_git_lock(|| {
                    git::update_intent_to_add(
                        mut_repo.base_repo().as_ref(),
                        &workspace_root,
                        &wc_commit.tree(),
                        &new_wc_commit.tree(),
                    )
                    .block_on()?;
                    git::export_refs(mut_repo)?;
                    Ok(())
                })?;
            }
            self.repo = tx.commit("snapshot working copy").block_on()?;
        }
        locked_ws.finish(self.repo.op_id().clone()).block_on()?;
        Ok(too_large)
    }

    /// Import git refs (fetch results, refs moved by plain git) and
    /// rebase descendants of rewritten commits.
    fn import_git_refs(&mut self) -> Result<()> {
        let import_options = self.import_options()?;
        let mut tx = self.repo.start_transaction();
        tag_run(&mut tx);
        git::import_refs(tx.repo_mut(), &import_options).block_on()?;
        if !tx.repo().has_changes() {
            return Ok(());
        }
        debug!("git refs changed; importing");
        tx.repo_mut().rebase_descendants().block_on()?;
        self.finish_tx(tx, "import git refs")
    }

    /// Build `GitImportOptions` from settings.
    ///
    /// Deviation from the CLI: the per-remote auto-track map is
    /// driven by `git.auto-local-bookmark` alone, not the per-remote
    /// `remotes.<name>.auto-track-bookmarks` patterns.
    pub fn import_options(&self) -> Result<GitImportOptions> {
        let git_settings = GitSettings::from_settings(&self.settings)?;
        let auto_local_bookmark = self.settings.get_bool("git.auto-local-bookmark")?;
        let mut remote_auto_track_bookmarks = HashMap::new();
        if auto_local_bookmark {
            for remote in git::get_all_remote_names(self.repo.store())? {
                remote_auto_track_bookmarks.insert(
                    remote,
                    jj_lib::str_util::StringExpression::all().to_matcher(),
                );
            }
        }
        Ok(GitImportOptions {
            abandon_unreachable_commits: git_settings.abandon_unreachable_commits,
            record_synthetic_predecessors: git_settings.record_synthetic_predecessors,
            remote_auto_track_bookmarks,
        })
    }

    /// The gitignore chain snapshots respect: the user's global
    /// excludes file, then the git dir's `info/exclude`.
    fn base_ignores(&self) -> Result<Arc<GitIgnoreFile>> {
        let mut ignores = GitIgnoreFile::empty();
        let Ok(backend) = git::get_git_backend(self.repo.store()) else {
            return Ok(ignores);
        };
        let git_repo = backend.git_repo();
        let excludes = {
            let config = git_repo.config_snapshot();
            let home = home_dir();
            match config.string("core.excludesFile") {
                Some(value) => str::from_utf8(&value)
                    .ok()
                    .map(|s| jj_lib::file_util::expand_home_path(s, home.as_deref()))
                    .map(|p| self.workspace.workspace_root().join(p)),
                None => {
                    let config_dir = match std::env::var_os("XDG_CONFIG_HOME") {
                        Some(x) if !x.is_empty() => Some(PathBuf::from(x)),
                        _ => home.map(|h| h.join(".config")),
                    };
                    config_dir.map(|d| d.join("git").join("ignore"))
                }
            }
        };
        if let Some(path) = excludes {
            ignores = ignores.chain_with_file(RepoPath::root(), path)?;
        }
        ignores = ignores.chain_with_file(
            RepoPath::root(),
            backend.git_repo_path().join("info/exclude"),
        )?;
        Ok(ignores)
    }

    /// Start a transaction stamped with this workspace's name and
    /// this process's run.
    pub fn start_tx(&self) -> Transaction {
        let mut tx = self.repo.start_transaction();
        tag_run(&mut tx);
        tx.set_workspace_name(self.workspace.workspace_name());
        tx
    }

    /// The CLI's `finish_transaction`: reset git HEAD and export
    /// refs (colocated, retried on lockfile contention), commit the
    /// operation, update the working copy to the possibly-rewritten
    /// wc commit.
    pub fn finish_tx(&mut self, mut tx: Transaction, desc: &str) -> Result<()> {
        if !tx.repo().has_changes() {
            debug!("{desc}: nothing changed");
            return Ok(());
        }
        tx.repo_mut().rebase_descendants().block_on()?;
        let name = self.workspace.workspace_name().to_owned();
        let old_wc_commit = tx
            .base_repo()
            .view()
            .get_wc_commit_id(&name)
            .map(|id| tx.base_repo().store().get_commit(id))
            .transpose()?;
        let new_wc_commit_id = tx.repo().view().get_wc_commit_id(&name).cloned();

        if self.colocated {
            retry_git_lock(|| {
                if let Some(id) = &new_wc_commit_id {
                    let wc_commit = tx.repo().store().get_commit(id)?;
                    git::reset_head(
                        tx.repo_mut(),
                        &name,
                        self.workspace.workspace_root(),
                        (old_wc_commit.as_ref(), &wc_commit),
                    )
                    .block_on()?;
                }
                git::export_refs(tx.repo_mut())?;
                Ok(())
            })?;
        }

        self.repo = tx.commit(desc).block_on()?;

        if let Some(id) = &new_wc_commit_id {
            let new_wc_commit = self.repo.store().get_commit(id)?;
            let old_tree = old_wc_commit.as_ref().map(|c| c.tree());
            self.workspace
                .check_out(self.repo.op_id().clone(), old_tree.as_ref(), &new_wc_commit)
                .block_on()?;
        }
        Ok(())
    }

    /// The working-copy commit of this workspace.
    pub fn wc_commit(&self) -> Result<Commit> {
        let name = self.workspace.workspace_name();
        let id = self
            .repo
            .view()
            .get_wc_commit_id(name)
            .ok_or_else(|| format!("workspace {name:?} has no working-copy commit"))?;
        Ok(self.repo.store().get_commit(id)?)
    }

    /// Resolve `rev` against this session's view to exactly one
    /// commit.
    /// True when any commit of `rev` is in jj's `immutable()`, under
    /// the CLI's aliases and the user's and repo's overrides, the
    /// set `jj` refuses to rewrite without `--ignore-immutable`.
    pub fn is_immutable(&self, rev: &str) -> Result<bool> {
        let aliases = revset_aliases(self.settings.config())?;
        let ids = crate::common::resolve_revset_with(
            &self.workspace,
            &self.repo,
            &format!("({rev}) & immutable()"),
            &aliases,
        )?;
        Ok(!ids.is_empty())
    }

    /// The commit ids of jj's `trunk()`, the root commit it stands for
    /// when there is none left out, evaluated as `jj` does.
    pub fn trunk_ids(&self) -> Result<Vec<String>> {
        let aliases = revset_aliases(self.settings.config())?;
        let ids = crate::common::resolve_revset_with(
            &self.workspace,
            &self.repo,
            "trunk() ~ root()",
            &aliases,
        )?;
        Ok(ids.iter().map(|id| id.hex()).collect())
    }

    /// The full commit ids of `revset` less jj's `immutable()`, newest
    /// first, the aliases from the user's and the repo's config.
    pub fn mutable_ids(&self, revset: &str) -> Result<Vec<String>> {
        let aliases = revset_aliases(self.settings.config())?;
        let ids = crate::common::resolve_revset_with(
            &self.workspace,
            &self.repo,
            &format!("({revset}) ~ immutable()"),
            &aliases,
        )?;
        Ok(ids.iter().map(|id| id.hex()).collect())
    }

    fn one_commit(&self, rev: &str) -> Result<Commit> {
        let ids = crate::common::resolve_revset(&self.workspace, &self.repo, rev)?;
        match ids.as_slice() {
            [id] => Ok(self.repo.store().get_commit(id)?),
            other => Err(format!(
                "expected exactly one commit for {rev:?}, got {}",
                other.len()
            )
            .into()),
        }
    }

    /// `commit`, tracking every new file whatever its size.
    ///
    /// Returns the new files over `snapshot.max-new-file-size`, with
    /// their sizes, which a plain `commit` would have left out, so
    /// the caller can say what the lifted limit let in. For a first
    /// commit of content the user asked to adopt, where a silently
    /// missing file is the worse outcome.
    pub fn commit_any_size(&mut self, desc: &str) -> Result<Vec<(String, u64)>> {
        let too_large = self.snapshot_with(None)?;
        if !too_large.is_empty() {
            self.snapshot_with(Some(u64::MAX))?;
        }
        self.commit(desc)?;
        Ok(too_large)
    }

    /// Snapshot the working copy, then update the wc commit's
    /// description and start a new empty change on top (`jj commit`).
    pub fn commit(&mut self, desc: &str) -> Result<()> {
        self.snapshot()?;
        let wc_commit = self.wc_commit()?;
        let name = self.workspace.workspace_name().to_owned();
        let mut tx = self.start_tx();
        let new_commit = tx
            .repo_mut()
            .rewrite_commit(&wc_commit)
            .block_on()
            .set_description(complete_newline(desc))
            .write()
            .block_on()?;
        let new_wc_commit = tx
            .repo_mut()
            .new_commit(vec![new_commit.id().clone()], wc_commit.tree())
            .write()
            .block_on()?;
        tx.repo_mut().edit(name, &new_wc_commit).block_on()?;
        self.finish_tx(tx, &format!("commit {}", wc_commit.id().hex()))
    }

    /// Snapshot, then rewrite `rev`'s description and rebase its
    /// descendants (`jj describe -r <rev> -m <desc>`).
    pub fn describe(&mut self, rev: &str, desc: &str) -> Result<()> {
        self.snapshot()?;
        let commit = self.one_commit(rev)?;
        let desc = complete_newline(desc);
        if commit.description() == desc {
            return Ok(());
        }
        let mut tx = self.start_tx();
        tx.repo_mut()
            .rewrite_commit(&commit)
            .block_on()
            .set_description(desc)
            .write()
            .block_on()?;
        tx.repo_mut().rebase_descendants().block_on()?;
        self.finish_tx(tx, &format!("describe commit {}", commit.id().hex()))
    }

    /// Snapshot, then start a fresh empty working-copy commit on
    /// top of `rev` (`jj new <rev>`). The old `@` is auto-abandoned
    /// when discardable (empty, undescribed, unreferenced, a head),
    /// matching the CLI, via `MutableRepo::check_out`'s edit path.
    pub fn new_on(&mut self, rev: &str) -> Result<()> {
        self.snapshot()?;
        let target = self.one_commit(rev)?;
        let name = self.workspace.workspace_name().to_owned();
        let mut tx = self.start_tx();
        tx.repo_mut().check_out(name, &target).block_on()?;
        self.finish_tx(tx, &format!("new empty commit on {}", target.id().hex()))
    }

    /// Snapshot, then rebase the branch of `source` onto `dest`
    /// (`jj rebase -b <source> -d <dest>`): the roots of
    /// `dest..source` are rebased onto `dest`, and `finish_tx`'s
    /// `rebase_descendants` carries their descendants along, the
    /// working-copy pointer included. Conflicts are written, not
    /// refused: callers keep their post-rebase conflict checks.
    pub fn rebase_branch(&mut self, source: &str, dest: &str) -> Result<()> {
        self.snapshot()?;
        let dest_commit = self.one_commit(dest)?;
        let root_ids = crate::common::resolve_revset(
            &self.workspace,
            &self.repo,
            &format!("roots({dest}..{source})"),
        )?;
        if root_ids.is_empty() {
            debug!("rebase_branch: '{source}' is already on '{dest}', nothing to do");
            return Ok(());
        }
        let mut tx = self.start_tx();
        for id in &root_ids {
            let commit = tx.repo().store().get_commit(id)?;
            jj_lib::rewrite::rebase_commit(tx.repo_mut(), commit, vec![dest_commit.id().clone()])
                .block_on()?;
        }
        self.finish_tx(
            tx,
            &format!(
                "rebase {} commits onto {}",
                root_ids.len(),
                dest_commit.id().hex()
            ),
        )
    }

    /// Snapshot, then restore the repo to the operation named by
    /// `op_str`, id prefixes included (`jj op restore <op>`): a new
    /// operation whose view is the target's, the working copy
    /// updated to the restored wc commit.
    ///
    /// Deviation from the CLI: no `--what` portioning. The full
    /// target view is restored, which is the CLI's default. Like
    /// the CLI, `git_refs` / `git_head` stay at their *current*
    /// values: they track what the colocated git side actually
    /// holds, and restoring the old records would make the next
    /// git import resurrect exactly the commits being undone.
    pub fn restore_op(&mut self, op_str: &str) -> Result<()> {
        self.restore(op_str, false)
    }

    /// Restore as [`Self::restore_op`] does, and leave every file on disk
    /// as it is. What the files hold beyond the restored commits is then
    /// an edit in the restored `@`.
    ///
    /// The agent repo needs it, since a session writes its transcript there
    /// while a command runs, and a plain restore takes those lines back.
    pub fn restore_op_keeping_files(&mut self, op_str: &str) -> Result<()> {
        self.restore(op_str, true)
    }

    /// The two restores, `keep_files` saying which.
    fn restore(&mut self, op_str: &str, keep_files: bool) -> Result<()> {
        self.snapshot()?;
        let on_disk = self.wc_commit()?.tree();
        let target_op = jj_lib::op_walk::resolve_op_for_load(self.workspace.repo_loader(), op_str)
            .block_on()?;
        let mut new_view = target_op.view().block_on()?.store_view().clone();
        let current_view = self.repo.view().store_view();
        new_view.git_refs = current_view.git_refs.clone();
        new_view.git_heads = current_view.git_heads.clone();
        let mut tx = self.start_tx();
        tx.repo_mut().set_view(new_view);
        if keep_files {
            let name = self.workspace.workspace_name().to_owned();
            let id = tx.repo().view().get_wc_commit_id(&name).cloned();
            let id = id.ok_or("the operation has no working-copy commit")?;
            let wc = tx.repo().store().get_commit(&id)?;
            // The snapshot of these files may have made this very commit
            // less than a second ago, and jj refuses to make one twice. A
            // later committer time makes it another.
            let mut later = 0;
            loop {
                let commit = tx.repo_mut().rewrite_commit(&wc).block_on();
                let mut committer = commit.committer().clone();
                committer.timestamp.timestamp.0 += later * 1000;
                let made = commit
                    .set_tree(on_disk.clone())
                    .set_committer(committer)
                    .write()
                    .block_on();
                match made {
                    Ok(_) => break,
                    Err(e) if later == RESTORE_TRIES => return Err(e.into()),
                    Err(e) => debug!("restore: {e}, so the next second is tried"),
                }
                later += 1;
            }
        }
        self.finish_tx(
            tx,
            &format!("restore to operation {}", target_op.id().hex()),
        )
    }

    /// Snapshot, then squash all of `source`'s changes into
    /// `target`, keeping the target's description (`jj squash
    /// --from <source> --into <target> --use-destination-message`).
    /// The emptied source is abandoned, and when it was `@`,
    /// `finish_tx`'s `rebase_descendants` recreates a fresh empty
    /// working-copy commit, matching the CLI.
    pub fn squash_into(&mut self, source: &str, target: &str) -> Result<()> {
        use jj_lib::rewrite::CommitWithSelection;
        self.snapshot()?;
        let source_commit = self.one_commit(source)?;
        let target_commit = self.one_commit(target)?;
        let selection = CommitWithSelection {
            commit: source_commit.clone(),
            selected_tree: source_commit.tree(),
            parent_tree: source_commit.parent_tree(self.repo.index()).block_on()?,
        };
        let mut tx = self.start_tx();
        let Some(squashed) = jj_lib::rewrite::squash_commits(
            tx.repo_mut(),
            std::slice::from_ref(&selection),
            &target_commit,
            false,
        )
        .block_on()?
        else {
            debug!("squash_into: '{source}' has nothing to squash");
            return Ok(());
        };
        squashed
            .commit_builder
            .set_description(target_commit.description().to_owned())
            .write()
            .block_on()?;
        self.finish_tx(
            tx,
            &format!(
                "squash commit {} into {}",
                source_commit.id().hex(),
                target_commit.id().hex()
            ),
        )
    }

    /// Snapshot, then move the edits of `@` into a new commit beside it,
    /// on the same parents, with the description `desc` and the bookmark
    /// `name` (`jj split`, its second half made a sibling). `@` keeps its
    /// edits of the files `keep`, paths relative to the repo root, and
    /// loses its description.
    pub fn set_aside(&mut self, name: &str, desc: &str, keep: &[&str]) -> Result<()> {
        use jj_lib::merged_tree_builder::MergedTreeBuilder;
        use jj_lib::op_store::RefTarget;
        self.snapshot()?;
        let at = self.wc_commit()?;
        let (old, new) = (at.parent_tree(self.repo.index()).block_on()?, at.tree());
        let mut aside = MergedTreeBuilder::new(new.clone());
        let mut left = MergedTreeBuilder::new(old.clone());
        for file in keep {
            let path = RepoPath::from_internal_string(file)?;
            aside.set_or_remove_merge(path.to_owned(), old.path_value(path).block_on()?)?;
            left.set_or_remove_merge(path.to_owned(), new.path_value(path).block_on()?)?;
        }
        let aside = aside.write_tree().block_on()?;
        let left = left.write_tree().block_on()?;
        let mut tx = self.start_tx();
        let made = tx
            .repo_mut()
            .new_commit(at.parent_ids().to_vec(), aside)
            .set_description(complete_newline(desc))
            .write()
            .block_on()?;
        tx.repo_mut()
            .rewrite_commit(&at)
            .block_on()
            .set_tree(left)
            .set_description("")
            .write()
            .block_on()?;
        tx.repo_mut()
            .set_local_bookmark_target(name.as_ref(), RefTarget::normal(made.id().clone()));
        self.finish_tx(
            tx,
            &format!("set the edits of commit {} aside", at.id().hex()),
        )
    }

    /// Snapshot, then give `rev` the `parents`, in order, keeping its
    /// own change, description, and change id, and rebase its
    /// descendants (`jj rebase -r <rev> -o <p1> -o <p2> ...`). The new
    /// tree is the merge of the new parents with `rev`'s own diff
    /// applied, so a commit given several ladders' tips carries every
    /// ladder's changes, and one given a single parent takes its own
    /// change there. Returns `rev`'s new commit id.
    pub fn reparent(&mut self, rev: &str, parents: &[&str]) -> Result<String> {
        self.snapshot()?;
        let commit = self.one_commit(rev)?;
        let mut ids = Vec::with_capacity(parents.len());
        for p in parents {
            ids.push(self.one_commit(p)?.id().clone());
        }
        let mut tx = self.start_tx();
        let rebased =
            jj_lib::rewrite::rebase_commit(tx.repo_mut(), commit.clone(), ids).block_on()?;
        tx.repo_mut().rebase_descendants().block_on()?;
        let new_id = rebased.id().hex();
        self.finish_tx(tx, &format!("reparent commit {}", commit.id().hex()))?;
        Ok(new_id)
    }

    /// Snapshot, then point local bookmark `name` at `rev`
    /// (`jj bookmark set <name> -r <rev>`).
    pub fn bookmark_set(&mut self, name: &str, rev: &str) -> Result<()> {
        use jj_lib::op_store::RefTarget;
        self.snapshot()?;
        let commit = self.one_commit(rev)?;
        let mut tx = self.start_tx();
        tx.repo_mut()
            .set_local_bookmark_target(name.as_ref(), RefTarget::normal(commit.id().clone()));
        self.finish_tx(
            tx,
            &format!("point bookmark {} to commit {}", name, commit.id().hex()),
        )
    }

    /// Snapshot, then delete local bookmark `name`
    /// (`jj bookmark delete <name>`), its remote refs left as they
    /// are. Absent already is no error.
    pub fn bookmark_delete(&mut self, name: &str) -> Result<()> {
        use jj_lib::op_store::RefTarget;
        self.snapshot()?;
        let mut tx = self.start_tx();
        tx.repo_mut()
            .set_local_bookmark_target(name.as_ref(), RefTarget::absent());
        self.finish_tx(tx, &format!("delete bookmark {name}"))
    }

    /// `origin` as a refused push's message names it, by the URL pushes
    /// go to.
    fn push_origin(&self) -> PushOrigin {
        let url = gix::open(self.workspace.workspace_root())
            .ok()
            .and_then(|git| {
                let remote = git.find_remote("origin").ok()?;
                Some(
                    remote
                        .url(gix::remote::Direction::Push)?
                        .to_bstring()
                        .to_string(),
                )
            });
        PushOrigin::of(url.as_deref())
    }

    /// Snapshot, then delete bookmark `name` on `origin`, a push of
    /// its absence with a lease against the last-seen remote position
    /// (`jj git push --bookmark <name>` after a local delete). A
    /// bookmark absent on `origin` already is no error.
    pub fn git_push_delete_bookmark(&mut self, name: &str) -> Result<()> {
        use jj_lib::git::{GitPushOptions, GitPushRefTargets, GitSettings};
        use jj_lib::merge::Diff;
        use jj_lib::ref_name::{RefNameBuf, RemoteName};

        self.snapshot()?;
        let remote_name = RemoteName::new("origin");
        let ref_name: RefNameBuf = name.into();
        let before = self
            .repo
            .view()
            .get_remote_bookmark(ref_name.to_remote_symbol(remote_name))
            .target
            .as_normal()
            .cloned();
        if before.is_none() {
            return Ok(()); // Absent on origin already.
        }
        let ref_updates = GitPushRefTargets {
            bookmarks: vec![(
                ref_name.clone(),
                Diff {
                    before,
                    after: None,
                },
            )],
            tags: vec![],
        };
        let git_settings = GitSettings::from_settings(&self.settings)?;
        let mut remote = RemoteSays::default();
        let mut tx = self.start_tx();
        let stats = git::push_refs(
            tx.repo_mut(),
            git_settings.to_subprocess_options(),
            remote_name,
            &ref_updates,
            &mut remote,
            &GitPushOptions::default(),
        )?;
        if !stats.all_ok() {
            return Err(
                push_refusal("delete", name, &self.push_origin(), &stats, &remote.0).into(),
            );
        }
        self.finish_tx(tx, &format!("delete bookmark {name} on git remote origin"))
    }

    /// Snapshot, then push local bookmark `name` to `origin`
    /// (`jj git push --bookmark <name>`). With [`Force::Refuse`] a push
    /// that would be forced, `name@origin` not an ancestor of the local
    /// `name`, is refused.
    ///
    /// jj-lib forces every push, with a lease against the last-seen
    /// remote position, so without this check a bookmark moved sideways
    /// or back rewrites what origin published. [`Force::Allow`] is for a
    /// caller that asked and was answered yes, and the lease holds
    /// either way.
    ///
    /// Deviation from the CLI: no conflicted / no-description /
    /// private preflights on the pushed commits. The push callers
    /// validate the commit they publish before calling.
    pub fn git_push_bookmark(&mut self, name: &str, force: Force) -> Result<()> {
        use jj_lib::git::{GitPushOptions, GitPushRefTargets, GitSettings};
        use jj_lib::merge::Diff;
        use jj_lib::ref_name::{RefNameBuf, RemoteName};

        self.snapshot()?;
        let remote_name = RemoteName::new("origin");
        let ref_name: RefNameBuf = name.into();
        let local = self
            .repo
            .view()
            .get_local_bookmark(&ref_name)
            .as_normal()
            .cloned()
            .ok_or_else(|| format!("bookmark '{name}' is absent or conflicted"))?;
        let remote_ref = self
            .repo
            .view()
            .get_remote_bookmark(ref_name.to_remote_symbol(remote_name));
        let before = remote_ref.target.as_normal().cloned();
        if before.as_ref() == Some(&local) {
            return Ok(()); // Already in sync, matching `jj git push` "Nothing changed".
        }
        if force == Force::Refuse
            && let Some(published) = &before
            && !self
                .repo
                .index()
                .is_ancestor(published, &local)
                .block_on()?
        {
            return Err(format!(
                "the push of '{name}' would be forced, since {name}@origin is not an ancestor \
                 of the local '{name}', so it is refused"
            )
            .into());
        }
        let ref_updates = GitPushRefTargets {
            bookmarks: vec![(
                ref_name.clone(),
                Diff {
                    before,
                    after: Some(local),
                },
            )],
            tags: vec![],
        };
        let git_settings = GitSettings::from_settings(&self.settings)?;
        let mut remote = RemoteSays::default();
        let mut tx = self.start_tx();
        let stats = git::push_refs(
            tx.repo_mut(),
            git_settings.to_subprocess_options(),
            remote_name,
            &ref_updates,
            &mut remote,
            &GitPushOptions::default(),
        )?;
        if !stats.all_ok() {
            return Err(push_refusal("push", name, &self.push_origin(), &stats, &remote.0).into());
        }
        self.finish_tx(tx, &format!("push bookmark {name} to git remote origin"))
    }

    /// Snapshot, then fetch all branches from `remote` and import
    /// the results (`jj git fetch --remote <remote>`). Returns one
    /// line per changed remote bookmark, empty when the fetch
    /// changed nothing.
    ///
    /// Deviation from the CLI: the branch expression is always "all
    /// branches" rather than the remote's configured fetch refspecs,
    /// which is what a standard `origin` resolves to anyway.
    pub fn git_fetch(&mut self, remote: &str) -> Result<Vec<String>> {
        use jj_lib::git::{GitFetch, GitFetchRefExpression, GitSettings};
        use jj_lib::ref_name::RemoteName;
        use jj_lib::str_util::StringExpression;

        self.snapshot()?;
        let remote = RemoteName::new(remote);
        let expression = GitFetchRefExpression {
            bookmark: StringExpression::all(),
            tag: StringExpression::none(),
        };
        let git_settings = GitSettings::from_settings(&self.settings)?;
        let import_options = self.import_options()?;
        let mut tx = self.start_tx();
        let mut fetch = GitFetch::new(
            tx.repo_mut(),
            git_settings.to_subprocess_options(),
            &import_options,
        )?;
        fetch.fetch(remote, &expression, &mut DebugCallback, None)?;
        let stats = fetch.import_refs().block_on()?;
        drop(fetch);
        let lines: Vec<String> = stats
            .changed_remote_bookmarks
            .iter()
            .map(|update| format!("bookmark {} updated", update.symbol))
            .collect();
        if !tx.repo().has_changes() {
            return Ok(lines);
        }
        tx.repo_mut().rebase_descendants().block_on()?;
        self.finish_tx(tx, &format!("fetch from git remote {}", remote.as_str()))?;
        Ok(lines)
    }

    /// A `git` command on this repo's git store: the executable
    /// jj's own fetch uses (`git.executable-path`), so it takes the
    /// same config and credentials, pointed at the store by
    /// `--git-dir`, which serves a colocated repo and one that keeps
    /// its store under `.jj` alike. `GIT_TERMINAL_PROMPT=0` makes a
    /// missing credential an error rather than a prompt nobody
    /// answers.
    ///
    /// The one spawn of git in vc-x1, the sixth entry of the
    /// register in `clippy.toml`: jj-lib keeps its git subprocess
    /// layer to itself and builds gix without a network client, so
    /// asking a remote without fetching from it has to be ours,
    /// until jj-lib offers the query. Two callers, `ls_remote_heads`
    /// and `download`, and neither moves a ref.
    fn git_command(&self) -> Result<std::process::Command> {
        use jj_lib::git::GitSettings;
        let backend = git::get_git_backend(self.repo.store())?;
        let exe = GitSettings::from_settings(&self.settings)?.executable_path;
        // Register entry 6 (clippy.toml): sync's remote look. jj-lib
        // has no query for where a remote's bookmarks are, and the
        // entry closes when it offers one.
        #[allow(clippy::disallowed_methods)]
        let mut cmd = std::process::Command::new(&exe);
        cmd.arg("--git-dir")
            .arg(backend.git_repo_path())
            .env("GIT_TERMINAL_PROMPT", "0")
            .stdin(std::process::Stdio::null());
        Ok(cmd)
    }

    /// Run `git_command` with `args`, returning its stdout, or an
    /// error naming `what` with git's stderr.
    fn run_git(&self, what: &str, args: &[&str]) -> Result<String> {
        let output = self
            .git_command()?
            .args(args)
            .output()
            .map_err(|e| format!("{what}: could not run git: {e}"))?;
        if !output.status.success() {
            return Err(format!(
                "{what} failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            )
            .into());
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }

    /// The commit each of git remote `remote`'s bookmarks is on,
    /// by name, asked of the remote itself (`git ls-remote --heads
    /// <remote>`).
    ///
    /// A look, not a fetch: no object is downloaded and nothing in
    /// the repo changes, the remote-tracking refs included, and
    /// there is no snapshot.
    pub fn ls_remote_heads(&self, remote: &str) -> Result<BTreeMap<String, String>> {
        const HEADS: &str = "refs/heads/";
        let what = format!("git ls-remote {remote}");
        let stdout = self.run_git(&what, &["ls-remote", "--heads", "--", remote])?;
        Ok(stdout
            .lines()
            .filter_map(|line| {
                let (id, name) = line.split_once('\t')?;
                Some((name.strip_prefix(HEADS)?.to_string(), id.to_string()))
            })
            .collect())
    }

    /// Download the commits `remote`'s `bookmarks` are on into the
    /// git store, moving no ref (`git fetch --refmap= --no-tags
    /// --no-write-fetch-head <remote> refs/heads/<b>...`).
    ///
    /// `--refmap=` is what keeps it a download: without it git also
    /// updates `refs/remotes/<remote>/<b>` as a side effect, and jj
    /// imports that at its next snapshot as a fetch. With no ref
    /// moved jj sees nothing, and the objects are the ones a fetch
    /// would bring anyway. They make ancestry askable (see
    /// `is_ancestor`).
    pub fn download(&self, remote: &str, bookmarks: &[String]) -> Result<()> {
        if bookmarks.is_empty() {
            return Ok(());
        }
        let refs: Vec<String> = bookmarks
            .iter()
            .map(|b| format!("refs/heads/{b}"))
            .collect();
        let mut args = vec![
            "fetch",
            "--quiet",
            "--refmap=",
            "--no-tags",
            "--no-write-fetch-head",
            "--",
            remote,
        ];
        args.extend(refs.iter().map(String::as_str));
        self.run_git(&format!("git fetch {remote} (download only)"), &args)?;
        Ok(())
    }

    /// True when git commit `ancestor` is `descendant` or one of its
    /// ancestors, asked of the git store by a history walk (gix's
    /// `rev_walk`).
    ///
    /// For commits jj has not imported, which is what `download`
    /// brings: jj's index does not hold them, so a revset cannot
    /// ask. The store is opened afresh so objects a git child just
    /// wrote are seen.
    pub fn is_ancestor(&self, ancestor: &str, descendant: &str) -> Result<bool> {
        let backend = git::get_git_backend(self.repo.store())?;
        let git_repo = gix::open(backend.git_repo_path())?;
        let ancestor = gix::ObjectId::from_hex(ancestor.as_bytes())?;
        let descendant = gix::ObjectId::from_hex(descendant.as_bytes())?;
        for info in git_repo.rev_walk([descendant]).all()? {
            if info?.id == ancestor {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The commit each of `remote`'s bookmarks was on at the last
    /// fetch, by name: the remote-tracking refs, `<b>@<remote>`. A
    /// conflicted one is left out.
    pub fn remote_bookmark_targets(&self, remote: &str) -> BTreeMap<String, String> {
        self.repo
            .view()
            .remote_bookmarks(jj_lib::ref_name::RemoteName::new(remote))
            .filter_map(|(name, remote_ref)| {
                let id = remote_ref.target.as_normal()?;
                Some((name.as_str().to_string(), id.hex()))
            })
            .collect()
    }

    /// Snapshot, then register git remote `name` at `url`
    /// (`jj git remote add <name> <url>`).
    ///
    /// The remote lands in `.git/config` immediately and in the
    /// view via jj-lib's `ensure_remote`. gix caches the config it
    /// opened with, so a later network verb on this repo must run
    /// on a *reopened* session, the same reason the CLI reloads
    /// its workspace after configuring a remote.
    pub fn add_git_remote(&mut self, name: &str, url: &str) -> Result<()> {
        use jj_lib::ref_name::RemoteName;
        self.snapshot()?;
        let mut tx = self.start_tx();
        git::add_remote(tx.repo_mut(), RemoteName::new(name), url, None)?;
        self.finish_tx(tx, &format!("add git remote {name}"))
    }

    /// Point git remote `name` at `url`, its remote bookmarks kept
    /// (`jj git remote set-url <name> <url>`). A config edit alone,
    /// so no snapshot and no operation.
    pub fn set_git_remote_url(&self, name: &str, url: &str) -> Result<()> {
        use jj_lib::ref_name::RemoteName;
        git::set_remote_urls(self.repo.store(), RemoteName::new(name), Some(url), None)?;
        Ok(())
    }

    /// Remove git remote `name` and its remote bookmarks (`jj git
    /// remote remove <name>`).
    pub fn remove_git_remote(&mut self, name: &str) -> Result<()> {
        use jj_lib::ref_name::RemoteName;
        self.snapshot()?;
        let mut tx = self.start_tx();
        git::remove_remote(tx.repo_mut(), RemoteName::new(name))?;
        self.finish_tx(tx, &format!("remove git remote {name}"))
    }

    /// Rename git remote `old` to `new`, its remote bookmarks with it
    /// (`jj git remote rename <old> <new>`).
    pub fn rename_git_remote(&mut self, old: &str, new: &str) -> Result<()> {
        use jj_lib::ref_name::RemoteName;
        self.snapshot()?;
        let mut tx = self.start_tx();
        git::rename_remote(tx.repo_mut(), RemoteName::new(old), RemoteName::new(new))?;
        self.finish_tx(tx, &format!("rename git remote {old} to {new}"))
    }

    /// Fetch everything from `remote` into a freshly initialized
    /// repo, import, and track its default bookmark (the fetch
    /// half of `jj git clone`, run by `jj::git_clone_colocated`).
    /// Returns the remote's default branch name when it reports
    /// one. The network legs (fetch, default-branch query) are
    /// jj-lib's own `git` children.
    ///
    /// Deviation from the CLI: no `--branch` / `--depth`
    /// narrowing, so every bookmark and tag is fetched and the
    /// CLI's unmatched-pattern warnings have nothing to warn
    /// about.
    pub fn clone_fetch(&mut self, remote: &str) -> Result<Option<String>> {
        use jj_lib::git::{GitFetch, GitFetchRefExpression, GitSettings};
        use jj_lib::ref_name::RemoteName;
        use jj_lib::str_util::StringExpression;

        self.snapshot()?;
        let remote = RemoteName::new(remote);
        let expression = GitFetchRefExpression {
            bookmark: StringExpression::all(),
            tag: StringExpression::all(),
        };
        let git_settings = GitSettings::from_settings(&self.settings)?;
        let import_options = GitImportOptions {
            // A clone imports the remote's whole history, so
            // synthetic predecessors would be pure overhead (the
            // CLI skips them on clone too).
            record_synthetic_predecessors: false,
            ..self.import_options()?
        };
        let track_default = self
            .settings
            .get_bool("git.track-default-bookmark-on-clone")?;
        let mut tx = self.start_tx();
        let default_branch = {
            let mut fetch = GitFetch::new(
                tx.repo_mut(),
                git_settings.to_subprocess_options(),
                &import_options,
            )?;
            fetch.fetch(remote, &expression, &mut DebugCallback, None)?;
            fetch.import_refs().block_on()?;
            fetch.get_default_branch(remote)?
        };
        if let Some(name) = &default_branch {
            let symbol = name.to_remote_symbol(remote);
            if track_default && tx.repo().view().get_remote_bookmark(symbol).is_present() {
                tx.repo_mut().track_remote_bookmark(symbol).block_on()?;
            }
        }
        tx.repo_mut().rebase_descendants().block_on()?;
        self.finish_tx(tx, "fetch from git remote into empty repo")?;
        Ok(default_branch.map(|n| n.as_str().to_string()))
    }
}

/// Attempts per lock-contended git write. The doubling backoff
/// starting at `LOCK_RETRY_START` waits 25 + 50 + 100 + 200 ms,
/// about 375 ms in total, before the last try.
const LOCK_RETRY_ATTEMPTS: u32 = 5;

/// How many later seconds a restore that keeps the files tries, for a
/// commit that is not one already made.
const RESTORE_TRIES: i64 = 5;

/// First backoff delay. Each subsequent retry doubles it.
const LOCK_RETRY_START: Duration = Duration::from_millis(25);

/// True when `e` is, or wraps anywhere in its source chain, a git
/// lockfile-acquisition failure: the transient "could not acquire
/// lock for '.git/index'" class of bugs.md #1.
///
/// gix reports a held lockfile as an error it classifies retryable
/// over the `io::Error` of kind `AlreadyExists` that creating the
/// lockfile returned, and both are asked for. Classification is by
/// class and I/O kind, never by message substring. The narrow pair
/// is the point: it can only be produced by a local lockfile grab,
/// so never-retryable failures (a missing git binary via
/// `GitSubprocessError::SpawnInPath`, an old git via
/// `UnsupportedGitOption`, a remote rejection) classify false
/// without being named, and so does what else gix calls retryable
/// (a transport or pack error), where a broader "retry git errors"
/// rule would retry them too.
///
/// The classification lives on the gix error itself, which a walk
/// of `source()` does not always reach (see `git_payload`), so each
/// error of the chain is asked for the gix error it holds.
fn is_lock_contention(e: &(dyn std::error::Error + 'static)) -> bool {
    let mut cur = Some(e);
    while let Some(err) = cur {
        if git_payload(err).is_some_and(is_held_lockfile) {
            return true;
        }
        cur = err.source();
    }
    is_held_lockfile(e)
}

/// The git error a jj-lib error of the retried writes holds in its
/// `Git` variant: `reset_head` and `update_intent_to_add` return
/// `GitResetHeadError`, `export_refs` returns `GitExportError`.
///
/// Those variants are `#[error(transparent)]`, so their `source()`
/// is the payload's own source and skips the payload, and the
/// payload is the gix error that carries the classification.
fn git_payload<'a>(
    err: &'a (dyn std::error::Error + 'static),
) -> Option<&'a (dyn std::error::Error + 'static)> {
    if let Some(git::GitResetHeadError::Git(payload)) = err.downcast_ref() {
        return Some(payload);
    }
    if let Some(git::GitExportError::Git(payload)) = err.downcast_ref() {
        return Some(payload);
    }
    None
}

/// True when gix classifies `e`, or an error under it, retryable
/// over an `io::Error` of kind `AlreadyExists`.
fn is_held_lockfile(e: &(dyn std::error::Error + 'static)) -> bool {
    gix::error::classify(e).any(|c| {
        c.class() == gix::error::Class::Retryable
            && c.io_kind() == Some(std::io::ErrorKind::AlreadyExists)
    })
}

/// Run `f`, retrying on git lockfile contention with a short
/// doubling backoff: the home of the bugs.md #1 fix (gix
/// gives the lock one attempt, so the retry loop is ours to own).
///
/// Callers wrap only git writes that precede the transaction
/// commit, so a retried closure never doubles an op-store write.
fn retry_git_lock<T>(mut f: impl FnMut() -> Result<T>) -> Result<T> {
    let mut delay = LOCK_RETRY_START;
    for attempt in 1..LOCK_RETRY_ATTEMPTS {
        match f() {
            Err(e) if is_lock_contention(e.as_ref()) => {
                debug!("git lockfile contended (attempt {attempt}): {e}; retrying in {delay:?}");
                std::thread::sleep(delay);
                delay *= 2;
            }
            other => return other,
        }
    }
    f()
}

/// `desc` with the trailing newline jj normalizes descriptions to.
fn complete_newline(desc: &str) -> String {
    if desc.is_empty() || desc.ends_with('\n') {
        desc.to_string()
    } else {
        format!("{desc}\n")
    }
}

/// Callback for jj-lib's git subprocess: no progress requests,
/// sideband chatter forwarded to `debug!` (the same place `run`
/// put spawned jj's stderr).
struct DebugCallback;

impl git::GitSubprocessCallback for DebugCallback {
    /// Progress reporting is not requested.
    fn needs_progress(&self) -> bool {
        false
    }

    /// Ignore progress events (never requested).
    fn progress(&mut self, _progress: &git::GitProgress) -> std::io::Result<()> {
        Ok(())
    }

    /// Log local git messages at debug, like spawned-jj stderr was.
    fn local_sideband(
        &mut self,
        message: &[u8],
        _term: Option<git::GitSidebandLineTerminator>,
    ) -> std::io::Result<()> {
        debug!("git: {}", String::from_utf8_lossy(message));
        Ok(())
    }

    /// Log remote sideband messages at debug.
    fn remote_sideband(
        &mut self,
        message: &[u8],
        _term: Option<git::GitSidebandLineTerminator>,
    ) -> std::io::Result<()> {
        debug!("remote: {}", String::from_utf8_lossy(message));
        Ok(())
    }
}

/// A push's callback: [`DebugCallback`], keeping what the remote says,
/// since a hook's or a host's own words are the reason it refused.
#[derive(Default)]
struct RemoteSays(Vec<String>);

impl git::GitSubprocessCallback for RemoteSays {
    /// Progress reporting is not requested.
    fn needs_progress(&self) -> bool {
        false
    }

    /// Ignore progress events (never requested).
    fn progress(&mut self, _progress: &git::GitProgress) -> std::io::Result<()> {
        Ok(())
    }

    /// Log local git messages at debug.
    fn local_sideband(
        &mut self,
        message: &[u8],
        term: Option<git::GitSidebandLineTerminator>,
    ) -> std::io::Result<()> {
        DebugCallback.local_sideband(message, term)
    }

    /// Log remote sideband messages at debug, and keep each that is not
    /// blank.
    fn remote_sideband(
        &mut self,
        message: &[u8],
        term: Option<git::GitSidebandLineTerminator>,
    ) -> std::io::Result<()> {
        let line = String::from_utf8_lossy(message).trim().to_string();
        if !line.is_empty() {
            self.0.push(line);
        }
        DebugCallback.remote_sideband(message, term)
    }
}

/// `origin` as a message names it.
struct PushOrigin {
    /// `origin (<url>)`, a hosted one without its credentials, and bare
    /// when the URL is neither hosted nor a path.
    shown: String,
    /// True when it is a directory on this machine.
    local: bool,
}

impl PushOrigin {
    /// The origin at `url`. A path is local, and so is `file://`, where
    /// a `:` before the first `/` is git's `host:path`.
    fn of(url: Option<&str>) -> Self {
        let url = url.unwrap_or_default(); // OK: no URL is shown as a bare origin
        let first = url.split('/').next().unwrap_or_default(); // OK: split always yields one
        let local = url.starts_with("file://") || (!url.is_empty() && !first.contains(':'));
        let at = if local {
            Some(url.to_string())
        } else {
            crate::url::canonical_repo_url(url)
        };
        Self {
            shown: at.map_or_else(|| "origin".to_string(), |at| format!("origin ({at})")),
            local,
        }
    }
}

/// The message for a push of one bookmark that did not go through:
/// what was asked, `push` or `delete` of `name`, where, the reason git
/// gives, what the remote `said`, and what to do where that is known.
///
/// - A ref in `rejected` failed its lease: the remote's bookmark is not
///   where the last fetch saw it.
/// - "unpacker error" is git's word for a remote that could not write
///   the objects.
fn push_refusal(
    verb: &str,
    name: &str,
    origin: &PushOrigin,
    stats: &git::GitPushStats,
    said: &[String],
) -> String {
    let at = &origin.shown;
    let reason = |refs: &[(jj_lib::ref_name::GitRefNameBuf, Option<String>)]| {
        refs.first()
            .and_then(|(_, reason)| reason.clone())
            .unwrap_or_else(|| "no reason given".to_string()) // OK: git may give none
    };
    if stats.remote_rejected.is_empty() {
        return format!(
            "the {verb} of '{name}' was not made, since '{name}' on {at} is not where the \
             last fetch saw it ({}): run `{VC} sync`, then look again before another {verb}",
            reason(&stats.rejected)
        );
    }
    let why = reason(&stats.remote_rejected);
    let mut message = format!("{at} refused the {verb} of '{name}': {why}");
    if why.contains("unpacker error") {
        message.push_str(", the remote could not write the objects");
        if origin.local {
            message.push_str(
                ", likely its directory's permissions, or a sandbox that keeps this command \
                 from writing there",
            );
        }
    }
    for line in said {
        message.push_str(&format!("\n  remote: {line}"));
    }
    message
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::jj::run::{self, ARGS_KEY};

    /// A gix error classified `class` over an `io::Error` of `kind`,
    /// under a message, built the way gix-lock builds its own.
    fn classified(class: gix::error::Class, kind: std::io::ErrorKind) -> gix::Error {
        use gix::error::{ClassificationMarker, ErrorExt, message};
        ClassificationMarker::with_source(class, std::io::Error::from(kind)).and_raise(message(
            "The lock for resource '/tmp/x/.git/index' could not be obtained",
        ))
    }

    /// The gix lock error, the shape the index write produces when
    /// another process holds `.git/index.lock`.
    fn lock_error() -> gix::Error {
        classified(
            gix::error::Class::Retryable,
            std::io::ErrorKind::AlreadyExists,
        )
    }

    /// Test wrapper whose `source()` exposes the wrapped error, the
    /// way jj-lib's thiserror enums do. (`io::Error` is no stand-in
    /// here: its `source()` skips the custom payload and forwards
    /// the payload's own source.)
    #[derive(Debug)]
    struct Wrap(gix::Error);

    impl std::fmt::Display for Wrap {
        /// Outer-context stand-in message.
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "outer context")
        }
    }

    impl std::error::Error for Wrap {
        /// Expose the wrapped lock error as the source.
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            Some(&self.0)
        }
    }

    /// One refused ref, as a push's stats hold it.
    fn refused(reason: Option<&str>) -> Vec<(jj_lib::ref_name::GitRefNameBuf, Option<String>)> {
        vec![("refs/heads/main".into(), reason.map(str::to_string))]
    }

    /// `origin` is named by its URL, a hosted one canonical and so
    /// without credentials, and only a path is local.
    #[test]
    fn a_push_origin_is_named_by_its_url() {
        for (url, shown, local) in [
            (Some("/r/p.git"), "origin (/r/p.git)", true),
            (Some("remotes/p.git"), "origin (remotes/p.git)", true),
            (Some("file:///r/p.git"), "origin (file:///r/p.git)", true),
            (
                Some("https://me:secret@host.com/o/p.git"),
                "origin (https://host.com/o/p)",
                false,
            ),
            (
                Some("git@host.com:o/p.git"),
                "origin (https://host.com/o/p)",
                false,
            ),
            (Some("host.com:o/p.git"), "origin", false),
            (None, "origin", false),
        ] {
            let origin = PushOrigin::of(url);
            assert_eq!(
                (origin.shown.as_str(), origin.local),
                (shown, local),
                "{url:?}"
            );
        }
    }

    /// The error message for a refused push: a failed lease says to run
    /// sync, an unpacker error gives the likely cause for a local remote
    /// alone, and what the remote said follows the reason.
    #[test]
    fn a_refused_push_has_a_plain_message() {
        let local = PushOrigin::of(Some("/r/p.git"));
        let hosted = PushOrigin::of(Some("https://host.com/o/p"));
        let remote = |reason| git::GitPushStats {
            remote_rejected: refused(reason),
            ..Default::default()
        };

        let unpack = remote(Some("unpacker error"));
        let m = push_refusal("push", "main", &local, &unpack, &[]);
        assert!(
            m.starts_with("origin (/r/p.git) refused the push of 'main': unpacker error, "),
            "{m}"
        );
        assert!(m.contains("permissions") && m.contains("sandbox"), "{m}");
        let m = push_refusal("push", "main", &hosted, &unpack, &[]);
        assert!(
            m.contains("could not write") && !m.contains("sandbox"),
            "{m}"
        );

        let hook = remote(Some("pre-receive hook declined"));
        let m = push_refusal("delete", "main", &hosted, &hook, &["not today".to_string()]);
        assert_eq!(
            m,
            "origin (https://host.com/o/p) refused the delete of 'main': pre-receive hook \
             declined\n  remote: not today"
        );
        let m = push_refusal("push", "main", &hosted, &remote(None), &[]);
        assert!(m.ends_with("no reason given"), "{m}");

        let moved = git::GitPushStats {
            rejected: refused(Some("stale info")),
            ..Default::default()
        };
        let m = push_refusal("push", "main", &local, &moved, &[]);
        assert!(m.contains("(stale info)") && m.contains("vc sync"), "{m}");
    }

    /// The lock error classifies as contention directly and from
    /// anywhere down a source chain (jj-lib hands it to us wrapped).
    #[test]
    fn lock_contention_found_through_source_chain() {
        assert!(is_lock_contention(&lock_error()));
        assert!(is_lock_contention(&Wrap(lock_error())));
    }

    /// Non-lock errors never classify as contention, io errors (the
    /// missing-git-binary shape) included.
    #[test]
    fn other_errors_are_not_lock_contention() {
        let plain: Box<dyn std::error::Error> = "no lock involved".into();
        assert!(!is_lock_contention(plain.as_ref()));
        let io = std::io::Error::new(std::io::ErrorKind::NotFound, "no git binary");
        assert!(!is_lock_contention(&io));
    }

    /// A lockfile gix-lock itself finds held classifies as
    /// contention, so `lock_error` cannot drift from the real shape
    /// unnoticed.
    #[test]
    fn held_gix_lock_is_lock_contention() {
        let dir = std::env::temp_dir().join(format!("vc-x1-lock-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let resource = dir.join("index");
        let fail = gix::lock::acquire::Fail::Immediately;
        let held = gix::lock::File::acquire_to_update_resource(&resource, fail, None, 0);
        assert!(held.is_ok());
        let Err(err) = gix::lock::File::acquire_to_update_resource(&resource, fail, None, 0) else {
            panic!("a held lockfile was acquired twice");
        };
        assert!(is_lock_contention(&err));
        drop(held);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Neither half alone is contention: an error gix calls
    /// retryable for another reason, and an `AlreadyExists` it does
    /// not call retryable.
    #[test]
    fn half_a_lock_error_is_not_lock_contention() {
        use gix::error::Class;
        use std::io::ErrorKind;
        assert!(!is_lock_contention(&classified(
            Class::Retryable,
            ErrorKind::ConnectionReset
        )));
        assert!(!is_lock_contention(&classified(
            Class::Validation,
            ErrorKind::AlreadyExists
        )));
        let io = std::io::Error::from(ErrorKind::AlreadyExists);
        assert!(!is_lock_contention(&io));
    }

    /// Contention retries until the closure succeeds. The attempt
    /// count is visible to the closure.
    #[test]
    fn retry_git_lock_retries_contention() {
        let mut calls = 0;
        let got = retry_git_lock(|| {
            calls += 1;
            if calls < 3 {
                Err(Box::new(lock_error()) as Box<dyn std::error::Error>)
            } else {
                Ok(7)
            }
        });
        assert_eq!(got.unwrap(), 7);
        assert_eq!(calls, 3);
    }

    /// A non-contention error returns on the first attempt: the
    /// retry loop must not spin on failures that cannot heal.
    #[test]
    fn retry_git_lock_passes_other_errors_through() {
        let mut calls = 0;
        let got: Result<()> = retry_git_lock(|| {
            calls += 1;
            Err("permanent failure".into())
        });
        assert!(got.is_err());
        assert_eq!(calls, 1);
    }

    /// Contention that never clears is reported after the attempt
    /// budget, not looped forever.
    #[test]
    fn retry_git_lock_gives_up_after_budget() {
        let mut calls = 0;
        let got: Result<()> = retry_git_lock(|| {
            calls += 1;
            Err(Box::new(lock_error()) as Box<dyn std::error::Error>)
        });
        assert!(got.is_err());
        assert_eq!(calls, LOCK_RETRY_ATTEMPTS);
    }

    /// A temp dir holding a stand-in `.jj/repo` and a user config dir,
    /// so the repo config's lookup never touches the user's.
    fn repo_and_config_dir(tag: &str) -> (PathBuf, PathBuf, PathBuf) {
        let base = crate::test_helpers::unique_base(tag);
        let repo = base.join("repo/.jj/repo");
        std::fs::create_dir_all(&repo).expect("create the stand-in .jj/repo");
        (base.clone(), repo, base.join("config"))
    }

    #[test]
    fn repo_config_is_read_where_jj_keeps_it() {
        let (base, repo, config_dir) = repo_and_config_dir("repo-config");
        // What `jj config set --repo` does: mint the repo's entry
        // under the user's config dir and write its config.toml.
        let mut rng: ChaCha20Rng = rand::make_rng();
        let file = SecureConfig::new_repo(repo.clone())
            .load_config(&mut rng, &config_dir.join("jj/repos"))
            .expect("mint the repo's entry")
            .config_file
            .expect("the entry's config file");
        std::fs::write(&file, "[snapshot]\nmax-new-file-size = \"1KiB\"\n").expect("write it");

        let mut config = StackedConfig::with_defaults();
        load_repo_config(&mut config, &repo, &config_dir).expect("load the repo config");
        let settings = UserSettings::from_config_and_home_dir(config, None).expect("settings");
        let HumanByteSize(max) = settings
            .get_value_with("snapshot.max-new-file-size", TryInto::try_into)
            .expect("the repo's limit");
        assert_eq!(max, 1024);
        std::fs::remove_dir_all(&base).ok();
    }

    #[test]
    fn repo_config_lookup_creates_nothing_for_a_repo_without_one() {
        let (base, repo, config_dir) = repo_and_config_dir("repo-config-none");
        let mut config = StackedConfig::with_defaults();
        load_repo_config(&mut config, &repo, &config_dir).expect("load the repo config");
        assert!(!repo.join("config-id").exists(), "a config-id was minted");
        assert!(!config_dir.exists(), "the user's config dir was written");
        std::fs::remove_dir_all(&base).ok();
    }

    /// `repo` opened with `snapshot.max-new-file-size` at 1 KiB, set
    /// in-process at the top layer, as `jj --config` sets one, so the
    /// user's own limit has no say and no config file is written. Its
    /// working copy gets a new 2 KiB `big.bin` beside a small file.
    fn session_with_a_file_over_the_limit(repo: &Path) -> RepoSession {
        std::fs::write(repo.join("big.bin"), vec![0u8; 2048]).expect("write big.bin");
        std::fs::write(repo.join("small.txt"), "fits").expect("write small.txt");
        let mut ses = RepoSession::open(repo).expect("open the repo");
        let mut config = ses.settings.config().clone();
        config.add_layer(
            ConfigLayer::parse(
                ConfigSource::CommandArg,
                "snapshot.max-new-file-size = \"1KiB\"",
            )
            .expect("parse the limit"),
        );
        ses.settings =
            UserSettings::from_config_and_home_dir(config, home_dir()).expect("settings");
        ses
    }

    /// The files in `rev`'s tree, read without snapshotting, so the
    /// `jj` command's own limit leaves the working copy alone.
    fn files_at(repo: &Path, rev: &str) -> String {
        crate::test_helpers::jj_ok(repo, &["file", "list", "-r", rev, "--ignore-working-copy"])
    }

    #[test]
    fn snapshot_fails_on_a_new_file_over_the_limit() {
        let fx = crate::test_helpers::Fixture::new("snapshot-too-large");
        let mut ses = session_with_a_file_over_the_limit(&fx.work);

        let err = ses
            .snapshot()
            .expect_err("a refused file fails the snapshot");
        let too_large = err
            .downcast_ref::<FilesTooLarge>()
            .expect("a FilesTooLarge");
        assert_eq!(too_large.files, vec![("big.bin".to_string(), 2048)]);
        assert_eq!(too_large.limit, 1024);
        assert!(!too_large.agent_repo);
        let msg = err.to_string();
        assert!(msg.contains("  big.bin: 2.0KiB"), "{msg}");
        assert!(msg.contains("snapshot.max-new-file-size 2048"), "{msg}");
        assert!(!msg.contains("snapshot.max-new-file-size 0"), "{msg}");

        // The file under the limit was snapshotted, and the refused
        // one is refused again by the next snapshot.
        let listed = files_at(&fx.work, "@");
        assert!(listed.contains("small.txt"), "{listed}");
        assert!(!listed.contains("big.bin"), "{listed}");
        assert!(ses.snapshot().is_err(), "the next snapshot fails again");
    }

    #[test]
    fn snapshot_in_an_agent_repo_names_no_limit_as_a_remedy() {
        let fx = crate::test_helpers::Fixture::new("snapshot-too-large-agent");
        let mut ses = session_with_a_file_over_the_limit(&fx.bot);

        let err = ses
            .snapshot()
            .expect_err("a refused file fails the snapshot");
        let too_large = err
            .downcast_ref::<FilesTooLarge>()
            .expect("a FilesTooLarge");
        assert!(too_large.agent_repo);
        let msg = err.to_string();
        assert!(msg.contains("snapshot.max-new-file-size 0"), "{msg}");
    }

    #[test]
    fn commit_any_size_still_takes_a_file_over_the_limit() {
        let fx = crate::test_helpers::Fixture::new("snapshot-any-size");
        let mut ses = session_with_a_file_over_the_limit(&fx.work);

        let let_in = ses
            .commit_any_size("adopt")
            .expect("commit_any_size succeeds");
        assert_eq!(let_in, vec![("big.bin".to_string(), 2048)]);
        let listed = files_at(&fx.work, "@-");
        assert!(listed.contains("big.bin"), "{listed}");
    }

    /// `repo`'s operations after `since`, newest first, each its
    /// description's first line and its attributes, read by `jj`.
    fn ops_after(repo: &Path, since: &str) -> Vec<(String, String)> {
        let template =
            r#"id ++ "\n" ++ description.first_line() ++ "\n" ++ attributes ++ "\n@@\n""#;
        let log = op_log(repo, template);
        let mut ops = Vec::new();
        for record in log.split("@@") {
            let mut lines = record.trim().lines();
            let id = lines.next().unwrap_or_default(); // OK: a record has an id line
            if id == since {
                return ops;
            }
            let desc = lines.next().unwrap_or_default().to_string(); // OK: checked by the caller
            ops.push((desc, lines.collect::<Vec<_>>().join("\n")));
        }
        panic!("{since} is not in the op log:\n{log}");
    }

    /// `jj op log` in `repo` with `template`, the working copy left
    /// alone so `jj` commits no operation of its own.
    fn op_log(repo: &Path, template: &str) -> String {
        crate::test_helpers::jj_ok(
            repo,
            &[
                "op",
                "log",
                "--no-graph",
                "--ignore-working-copy",
                "-T",
                template,
            ],
        )
    }

    /// Every operation a session commits carries the run, from each
    /// place a transaction starts: the snapshot, the git refs import,
    /// a verb's `start_tx`, and the git HEAD import.
    #[test]
    fn every_operation_carries_the_run() {
        let fx = crate::test_helpers::Fixture::new("run-attributes");
        let since = op_log(&fx.work, r#"id ++ "\n""#)
            .lines()
            .next()
            .expect("the op log's head")
            .to_string();
        std::fs::write(fx.work.join("new.txt"), "new\n").expect("write new.txt");
        crate::test_helpers::git_ok(&fx.work, &["branch", "from-git"]);
        let mut ses = RepoSession::open(&fx.work).expect("open the repo");
        ses.commit("feat: new").expect("commit");
        crate::test_helpers::git_ok(&fx.work, &["checkout", "-q", "--detach", "HEAD~"]);
        ses.snapshot().expect("snapshot");

        let ops = ops_after(&fx.work, &since);
        let descs: Vec<&str> = ops.iter().map(|(d, _)| d.as_str()).collect();
        for want in [
            "snapshot working copy",
            "import git refs",
            "commit ",
            "import git head",
        ] {
            assert!(
                descs.iter().any(|d| d.starts_with(want)),
                "no {want:?} operation: {descs:?}"
            );
        }
        let want = format!("{ARGS_KEY}: {}", run::run().args);
        for (desc, attributes) in &ops {
            assert_eq!(attributes, &want, "{desc}");
        }
    }
}
