//! Flat plain-struct input to the init op.
//!
//! `InitParams` is the clap-free shape that `pub fn init` reads
//! from. Built `From<&InitArgs>` at the binary edge (main.rs), and
//! callers without clap (tests, future TUI / library embedding)
//! construct it directly.
//!
//! Per `notes/chores/chores-09.md > ## InitParams implementation
//! (0.44.0)`: domain types pass through (`RepoSelector`,
//! `ConfigKind`, `PushRetryOptions`), and leaf clap wrappers do
//! not.

use crate::config::RepoSelector;
use crate::init::InitArgs;
use crate::options_flags::config::ConfigKind;
use crate::options_flags::push_retry::PushRetryOptions;

/// Inputs to the init op, flat, owned, clap-free.
///
/// - `target`: `--target` (URL, path, or
///   bare NAME).
/// - `name`: optional `--name` override.
/// - `account`: `--account` value (None => default account chain).
/// - `repo`: `--repo` value parsed into a `RepoSelector`.
/// - `local_remotes`: `--local-remotes`, the directory its bare remotes,
///   named by the repo, go in, in place of the `--repo` chain, the
///   inner None a bare flag, whose directory is the user config's.
/// - `por`: `-s` resolved, `true` for `por`, a plain single repo,
///   `false` (default) for dual workspace.
/// - `private`: `--private`.
/// - `dry_run`: `--dry-run`.
/// - `push_retry`: `--push-retries` / `--push-retry-delay`.
/// - `config`: resolved `--config` value (None => canned write).
/// - `adopt`: `--adopt`, convert an existing target.
/// - `upstream`: `--upstream`, the name an adopted test repo's old
///   `origin` is kept under, None removing it.
/// - `agent_dir`, `agent_repo`, `agent_suffix`: the `--agent-*`
///   flags, None meaning the default (dual only).
/// - `set`: `--from`, `--file-set`, and `--custom`, the file set
///   the work repo starts from.
/// - `create_symlink`: whether `init` should create the
///   `~/.claude/projects/` symlink for dual runs (production
///   path = true, and test fixtures suppress with false).
pub struct InitParams {
    pub target: String,
    pub name: Option<String>,
    pub account: Option<String>,
    pub repo: Option<RepoSelector>,
    pub local_remotes: Option<Option<String>>,
    pub por: bool,
    pub private: bool,
    pub dry_run: bool,
    pub push_retry: PushRetryOptions,
    pub config: Option<ConfigKind>,
    pub adopt: bool,
    pub upstream: Option<String>,
    pub no_url_trailer: bool,
    pub agent_dir: Option<String>,
    pub agent_repo: Option<String>,
    pub agent_suffix: Option<String>,
    pub set: crate::init::set::SetOptions,
    pub create_symlink: bool,
}

impl From<&InitArgs> for InitParams {
    /// Convert clap-derived `InitArgs` into the flat `InitParams`.
    ///
    /// Production path: sets `create_symlink: true`. Tests that
    /// need `create_symlink: false` construct `InitParams`
    /// directly (or post-edit the field).
    fn from(a: &InitArgs) -> Self {
        Self {
            // OK: clap requires TARGET unless the retired --target was
            // given, and `to_params` refuses that first
            target: a.target.clone().unwrap_or_default(),
            name: a.name.clone(),
            account: a.account.value.clone(),
            repo: a.repo.value.clone(),
            local_remotes: a.local_remotes.clone(),
            por: a.por.is_por(),
            private: a.provision.private.value,
            dry_run: a.provision.dry_run.value,
            push_retry: a.provision.push_retry.clone(),
            config: a.config.resolve(ConfigKind::None),
            adopt: a.adopt,
            upstream: a.upstream.clone(),
            no_url_trailer: a.no_url_trailer,
            agent_dir: a.agent_dir.clone(),
            agent_repo: a.agent_repo.clone(),
            agent_suffix: a.agent_suffix.clone(),
            set: a.set.clone(),
            create_symlink: true,
        }
    }
}
